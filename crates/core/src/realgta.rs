//! Read-only extraction of real map geometry from the user's own GTA folder.
//!
//! Nothing is written into the GTA folder, the repo or the output directory.
//! Data is returned in memory only; DFF geometry is parsed from the IMG archive
//! on demand using [`crate::renderware::parse_dff`].

use crate::realmap::{
    parse_binary_ipl, parse_gta_dat, parse_ide, parse_ipl, quat_to_euler_deg,
    read_img_directory_header, resolve_gta_path, validate_gta_folder, GtaFolderReport, IdeObject,
    IplInstance,
};
use crate::renderware::parse_dff;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

pub const IMG_SECTOR_BYTES: u64 = 2048;
const MAX_DFF_BYTES: u64 = 16 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RealGtaMap {
    pub source: String,
    pub read_only: bool,
    pub root: String,
    pub report: GtaFolderReport,
    pub ide_objects: usize,
    pub ipl_instances: usize,
    pub used_models: usize,
    pub skipped_models: usize,
    pub models: Vec<RealGtaModel>,
    pub instances: Vec<RealGtaInstance>,
    pub instances_total: usize,
    pub instances_truncated: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RealGtaModel {
    pub name: String,
    pub texture_name: Option<String>,
    pub color: [u8; 4],
    pub vertices: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub triangles: Vec<[u32; 3]>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RealGtaInstance {
    pub model: String,
    pub pos: [f32; 3],
    pub quat: [f32; 4],
    pub rot_deg: [f32; 3],
    pub interior: i32,
    pub lod: i32,
}

/// Reads the user's GTA installation (read-only), parses referenced IDE/IPL
/// files, and extracts up to `max_models` DFF geometries and `max_instances`
/// placements from `models/gta3.img`. No files are written anywhere.
pub fn load_gta_map(
    root: &Path,
    max_instances: usize,
    max_models: usize,
) -> Result<RealGtaMap, String> {
    let report = validate_gta_folder(root);
    if !report.valid {
        return Err(format!(
            "invalid GTA folder: {}",
            report.problems.join("; ")
        ));
    }
    let gta_dat_path = resolve_gta_path(root, "data/gta.dat")
        .ok_or_else(|| "data/gta.dat not found".to_string())?;
    let gta_dat_text = std::fs::read_to_string(&gta_dat_path)
        .map_err(|e| format!("failed to read data/gta.dat: {e}"))?;

    let mut ide_by_id: HashMap<i32, IdeObject> = HashMap::new();
    let mut ipl_instances: Vec<IplInstance> = Vec::new();
    let mut model_names: HashSet<String> = HashSet::new();

    for entry in parse_gta_dat(&gta_dat_text) {
        let kind = entry.kind.to_ascii_lowercase();
        let Some(path) = resolve_gta_path(root, &entry.path) else {
            continue;
        };
        if kind == "ide" {
            if let Ok(text) = std::fs::read_to_string(&path) {
                for object in parse_ide(&text) {
                    model_names.insert(object.model.to_ascii_lowercase());
                    ide_by_id.insert(object.id, object);
                }
            }
        } else if kind == "ipl" {
            let Ok(bytes) = std::fs::read(&path) else {
                continue;
            };
            if bytes.starts_with(b"bnry") {
                if let Ok(instances) = parse_binary_ipl(&bytes) {
                    for mut instance in instances {
                        if instance.model.is_empty() {
                            if let Some(object) = ide_by_id.get(&instance.id) {
                                instance.model = object.model.clone();
                            }
                        }
                        if !instance.model.is_empty() {
                            model_names.insert(instance.model.to_ascii_lowercase());
                        }
                        ipl_instances.push(instance);
                    }
                }
            } else {
                let text = String::from_utf8_lossy(&bytes);
                for instance in parse_ipl(&text) {
                    model_names.insert(instance.model.to_ascii_lowercase());
                    ipl_instances.push(instance);
                }
            }
        }
    }

    let used_models: HashSet<String> = ipl_instances
        .iter()
        .map(|instance| instance.model.to_ascii_lowercase())
        .filter(|name| !name.is_empty() && model_names.contains(name))
        .collect();

    let img_path = resolve_gta_path(root, "models/gta3.img")
        .ok_or_else(|| "models/gta3.img not found".to_string())?;
    let entries = read_img_directory_header(&img_path)?;
    let mut image_entries = HashMap::new();
    for entry in entries {
        image_entries.insert(entry.name.to_ascii_lowercase(), entry);
    }
    let mut file = File::open(&img_path).map_err(|e| format!("open gta3.img: {e}"))?;
    let file_len = file.metadata().map(|m| m.len()).unwrap_or(0);

    let mut model_list: Vec<String> = used_models.iter().cloned().collect();
    model_list.sort();
    let mut models = Vec::new();
    let mut renderable: HashSet<String> = HashSet::new();
    let mut skipped_models = 0usize;

    for model_name in model_list {
        if models.len() >= max_models {
            break;
        }
        let entry_name = format!("{model_name}.dff");
        let Some(entry) = image_entries.get(&entry_name) else {
            continue;
        };
        let offset = entry.offset_sectors as u64 * IMG_SECTOR_BYTES;
        let length = entry.size_sectors as u64 * IMG_SECTOR_BYTES;
        if length == 0 || length > MAX_DFF_BYTES || offset.saturating_add(length) > file_len {
            skipped_models += 1;
            continue;
        }
        let mut bytes = vec![0u8; length as usize];
        if file.seek(SeekFrom::Start(offset)).is_err() || file.read_exact(&mut bytes).is_err() {
            skipped_models += 1;
            continue;
        }
        // IMG entries are sector-padded; trim to the clump's declared size.
        let dff_bytes = if bytes.len() >= 12 {
            let declared = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]) as usize;
            if declared >= 12 && declared <= bytes.len() {
                &bytes[..declared]
            } else {
                &bytes[..]
            }
        } else {
            &bytes[..]
        };
        let Ok(dff) = parse_dff(dff_bytes) else {
            skipped_models += 1;
            continue;
        };
        let Some(geometry) = dff
            .geometries
            .into_iter()
            .find(|g| !g.vertices.is_empty() && !g.triangles.is_empty())
        else {
            skipped_models += 1;
            continue;
        };
        let texture_name = geometry
            .materials
            .iter()
            .find_map(|material| material.texture_name.clone());
        let color = geometry
            .materials
            .first()
            .map(|material| material.color)
            .unwrap_or([190, 198, 208, 255]);
        let triangles = geometry
            .triangles
            .into_iter()
            .map(|tri| {
                [
                    tri.indices[0] as u32,
                    tri.indices[1] as u32,
                    tri.indices[2] as u32,
                ]
            })
            .collect();
        models.push(RealGtaModel {
            name: model_name.clone(),
            texture_name,
            color,
            vertices: geometry.vertices,
            normals: geometry.normals,
            uvs: geometry.uvs,
            triangles,
        });
        renderable.insert(model_name);
    }

    let ipl_instance_count = ipl_instances.len();
    let mut instances = Vec::new();
    let mut instances_total = 0usize;
    for ipl in ipl_instances {
        let model = ipl.model.to_ascii_lowercase();
        if !renderable.contains(&model) {
            continue;
        }
        instances_total += 1;
        if instances.len() >= max_instances {
            continue;
        }
        instances.push(RealGtaInstance {
            model,
            pos: ipl.pos,
            quat: ipl.quat,
            rot_deg: quat_to_euler_deg(ipl.quat),
            interior: ipl.interior,
            lod: ipl.lod,
        });
    }

    Ok(RealGtaMap {
        source: "user-gta-folder-read-only".to_string(),
        read_only: true,
        root: root.display().to_string(),
        report,
        ide_objects: ide_by_id.len(),
        ipl_instances: ipl_instance_count,
        used_models: used_models.len(),
        skipped_models,
        models,
        instances,
        instances_total,
        instances_truncated: instances_total > max_instances,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::renderware::{
        CHUNK_CLUMP, CHUNK_FRAME, CHUNK_FRAME_LIST, CHUNK_GEOMETRY, CHUNK_GEOMETRY_LIST,
        CHUNK_HEADER_LEN, CHUNK_STRUCT, GEOMETRY_FLAG_NORMALS, GEOMETRY_FLAG_TEXCOORDS,
    };

    fn chunk(kind: u32, payload: &[u8]) -> Vec<u8> {
        let mut out = kind.to_le_bytes().to_vec();
        out.extend(((CHUNK_HEADER_LEN + payload.len()) as u32).to_le_bytes());
        out.extend(0x36003u32.to_le_bytes());
        out.extend(payload);
        out
    }

    fn push_f32s(out: &mut Vec<u8>, values: &[f32]) {
        values.iter().for_each(|v| out.extend(v.to_le_bytes()));
    }

    fn triangle_dff() -> Vec<u8> {
        let flags = GEOMETRY_FLAG_NORMALS | GEOMETRY_FLAG_TEXCOORDS;
        let mut gs = Vec::new();
        [flags, 1, 3, 1]
            .iter()
            .for_each(|v| gs.extend(v.to_le_bytes()));
        push_f32s(&mut gs, &[0., 0., 0., 100., 0., 0., 0., 100., 0.]);
        push_f32s(&mut gs, &[0., 0., 1., 0., 0., 1., 0., 0., 1.]);
        push_f32s(&mut gs, &[0., 0., 1., 0., 0., 1.]);
        [0u16, 1, 2, 0]
            .iter()
            .for_each(|v| gs.extend(v.to_le_bytes()));
        let mut ms = Vec::new();
        push_f32s(&mut ms, &[0.5, 0.5, 0.5]);
        ms.extend([120, 140, 160, 255]);
        ms.extend(0xFFFF_FFFFu32.to_le_bytes());
        let material = chunk(crate::renderware::CHUNK_MATERIAL, &chunk(CHUNK_STRUCT, &ms));
        let mut ml = 1u32.to_le_bytes().to_vec();
        ml.extend(material);
        let mut geometry = chunk(CHUNK_STRUCT, &gs);
        geometry.extend(chunk(crate::renderware::CHUNK_MATERIAL_LIST, &ml));
        let mut gl = 1u32.to_le_bytes().to_vec();
        gl.extend(chunk(CHUNK_GEOMETRY, &geometry));
        let mut frames = 1u32.to_le_bytes().to_vec();
        push_f32s(
            &mut frames,
            &[1., 0., 0., 0., 1., 0., 0., 0., 1., 0., 0., 0.],
        );
        frames.extend(0xFFFF_FFFFu32.to_le_bytes());
        frames.extend(chunk(CHUNK_FRAME, b"tri\0"));
        let mut clump = chunk(CHUNK_FRAME_LIST, &frames);
        clump.extend(chunk(CHUNK_GEOMETRY_LIST, &gl));
        chunk(CHUNK_CLUMP, &clump)
    }

    fn build_ver2(entries: &[(&str, u32, u16, u16)]) -> Vec<u8> {
        let mut out = b"VER2".to_vec();
        out.extend((entries.len() as u32).to_le_bytes());
        for (name, offset, size, streaming) in entries {
            out.extend(offset.to_le_bytes());
            out.extend(size.to_le_bytes());
            out.extend(streaming.to_le_bytes());
            let mut name_buf = [0u8; 24];
            let bytes = name.as_bytes();
            let n = bytes.len().min(24);
            name_buf[..n].copy_from_slice(&bytes[..n]);
            out.extend(name_buf);
        }
        out
    }

    fn temp_dir(tag: &str) -> std::path::PathBuf {
        let base = std::env::var("TMPDIR")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|_| std::env::temp_dir());
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = base.join(format!(
            "sanforge-realgta-{tag}-{}-{nanos}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[test]
    fn loads_read_only_real_map_from_synthetic_gta_folder() {
        let root = temp_dir("valid");
        std::fs::create_dir_all(root.join("data/maps")).expect("mkdir data");
        std::fs::create_dir_all(root.join("models")).expect("mkdir models");
        std::fs::write(
            root.join("data/gta.dat"),
            "IDE data/maps/fixture.ide\nIPL data/maps/fixture.ipl\n",
        )
        .expect("write gta.dat");
        std::fs::write(
            root.join("data/maps/fixture.ide"),
            "objs\n100, fixture_triangle, fixture_txd, 100, 0\nend\n",
        )
        .expect("write ide");
        std::fs::write(
            root.join("data/maps/fixture.ipl"),
            "inst\n100, fixture_triangle, 0, 10, 20, 30, 0, 0, 0, 1, -1\nend\n",
        )
        .expect("write ipl");

        let dff = triangle_dff();
        assert!(dff.len() <= IMG_SECTOR_BYTES as usize);
        let mut img = build_ver2(&[("fixture_triangle.dff", 1, 1, 0)]);
        img.resize(IMG_SECTOR_BYTES as usize, 0);
        img.extend_from_slice(&dff);
        img.resize((IMG_SECTOR_BYTES * 2) as usize, 0);
        std::fs::write(root.join("models/gta3.img"), img).expect("write img");

        let map = load_gta_map(&root, 100, 10).expect("load map");
        assert!(map.read_only);
        assert_eq!(map.source, "user-gta-folder-read-only");
        assert_eq!(map.ide_objects, 1);
        assert_eq!(map.ipl_instances, 1);
        assert_eq!(map.models.len(), 1);
        assert_eq!(map.models[0].name, "fixture_triangle");
        assert_eq!(map.models[0].vertices.len(), 3);
        assert_eq!(map.models[0].triangles, vec![[0, 1, 2]]);
        assert_eq!(map.models[0].color, [120, 140, 160, 255]);
        assert_eq!(map.instances.len(), 1);
        assert_eq!(map.instances[0].model, "fixture_triangle");
        assert_eq!(map.instances[0].pos, [10.0, 20.0, 30.0]);
        assert_eq!(map.instances[0].rot_deg, [0.0, 0.0, 0.0]);
        assert!(!map.instances_truncated);
        let entries: Vec<_> = std::fs::read_dir(&root)
            .expect("list root")
            .flatten()
            .collect();
        assert_eq!(entries.len(), 2, "loader must not write into GTA folder");
        let _ = std::fs::remove_dir_all(&root);
    }
}
