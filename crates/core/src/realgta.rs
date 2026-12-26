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
use crate::txd::{decode_texture, parse_txd, TxdDecodeError};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

pub const IMG_SECTOR_BYTES: u64 = 2048;
const MAX_DFF_BYTES: u64 = 16 * 1024 * 1024;
const MAX_TXD_BYTES: u64 = 16 * 1024 * 1024;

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
    pub txd_name: Option<String>,
    pub texture_name: Option<String>,
    pub color: [u8; 4],
    pub vertices: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub triangles: Vec<[u32; 3]>,
    /// Stage 64: per-material triangle groups (multi-material DFF).
    #[serde(default)]
    pub materials: Vec<RealGtaMaterial>,
    /// Stage 64: optional prelit vertex colours (BGRA8 from the DFF geometry).
    #[serde(default)]
    pub vertex_colors: Vec<[u8; 4]>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RealGtaMaterial {
    pub color: [u8; 4],
    pub texture_name: Option<String>,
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
    let mut model_txd: HashMap<String, String> = HashMap::new();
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
                    let key = object.model.to_ascii_lowercase();
                    if !object.txd.trim().is_empty() {
                        model_txd.insert(key.clone(), object.txd.to_ascii_lowercase());
                    }
                    model_names.insert(key);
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
        let triangles: Vec<[u32; 3]> = geometry
            .triangles
            .iter()
            .map(|tri| {
                [
                    tri.indices[0] as u32,
                    tri.indices[1] as u32,
                    tri.indices[2] as u32,
                ]
            })
            .collect();
        // Group triangles per DFF material so multi-material meshes keep their
        // own textures/colours (stage 64). Fall back to one default group.
        let mut materials: Vec<RealGtaMaterial> = if geometry.materials.is_empty() {
            vec![RealGtaMaterial {
                color,
                texture_name: texture_name.clone(),
                triangles: triangles.clone(),
            }]
        } else {
            geometry
                .materials
                .iter()
                .map(|m| RealGtaMaterial {
                    color: m.color,
                    texture_name: m.texture_name.clone(),
                    triangles: Vec::new(),
                })
                .collect()
        };
        for (tri, group) in geometry.triangles.iter().zip(triangles.iter()) {
            let idx = if materials.len() == 1 {
                0
            } else {
                tri.material_index as usize
            };
            if let Some(slot) = materials.get_mut(idx) {
                slot.triangles.push(*group);
            }
        }
        materials.retain(|m| !m.triangles.is_empty());
        models.push(RealGtaModel {
            name: model_name.clone(),
            txd_name: model_txd.get(&model_name).cloned(),
            texture_name,
            color,
            vertices: geometry.vertices,
            normals: geometry.normals,
            uvs: geometry.uvs,
            triangles,
            materials,
            vertex_colors: geometry.colors,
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadedGtaTexture {
    pub txd: String,
    pub name: String,
    pub width: u16,
    pub height: u16,
    pub format: u32,
    pub has_alpha: bool,
    pub levels: usize,
    /// Base mip level, RGBA8 row-major.
    pub rgba: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextureLoadError {
    InvalidName(&'static str),
    NotFound(String),
    InvalidTxd(String),
    Decode(TxdDecodeError),
}

impl std::fmt::Display for TextureLoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidName(message) => write!(f, "invalid texture name: {message}"),
            Self::NotFound(message) => write!(f, "texture not found: {message}"),
            Self::InvalidTxd(message) => write!(f, "invalid TXD: {message}"),
            Self::Decode(error) => write!(f, "texture decode failed: {error}"),
        }
    }
}

impl std::error::Error for TextureLoadError {}

fn normalize_asset_name(raw: &str, ext: &str) -> Result<String, TextureLoadError> {
    let mut name = raw.trim().to_ascii_lowercase();
    if let Some(stripped) = name.strip_suffix(ext) {
        name = stripped.to_string();
    }
    if name.is_empty() {
        return Err(TextureLoadError::InvalidName("empty name"));
    }
    if name.len() > 64
        || !name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return Err(TextureLoadError::InvalidName(
            "only letters, digits, _ and - are allowed",
        ));
    }
    Ok(name)
}

fn normalize_texture_name(raw: &str) -> Result<String, TextureLoadError> {
    let name = raw.trim().to_ascii_lowercase();
    if name.is_empty() {
        return Err(TextureLoadError::InvalidName("empty texture name"));
    }
    if name.len() > 64
        || name == "."
        || name == ".."
        || !name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.')
    {
        return Err(TextureLoadError::InvalidName(
            "invalid characters in texture name",
        ));
    }
    Ok(name)
}

fn read_img_entry_bounded(
    img_path: &Path,
    entry: &crate::realmap::ImgEntry,
    max_bytes: u64,
) -> Option<Vec<u8>> {
    let mut file = File::open(img_path).ok()?;
    let file_len = file.metadata().ok()?.len();
    let offset = entry.offset_sectors as u64 * IMG_SECTOR_BYTES;
    let length = entry.size_sectors as u64 * IMG_SECTOR_BYTES;
    if length == 0 || length > max_bytes || offset.saturating_add(length) > file_len {
        return None;
    }
    let mut bytes = vec![0u8; length as usize];
    file.seek(SeekFrom::Start(offset)).ok()?;
    file.read_exact(&mut bytes).ok()?;
    Some(bytes)
}

fn trim_txd_bytes(bytes: &[u8]) -> &[u8] {
    if bytes.len() >= 12 {
        let declared = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]) as usize;
        if declared >= 12 && declared <= bytes.len() {
            return &bytes[..declared];
        }
    }
    bytes
}

fn read_txd_asset(root: &Path, txd: &str) -> Result<Vec<u8>, TextureLoadError> {
    // 1) gta3.img entry (read-only, bounded)
    if let Some(img_path) = resolve_gta_path(root, "models/gta3.img") {
        if let Ok(entries) = read_img_directory_header(&img_path) {
            let target = format!("{txd}.txd");
            if let Some(entry) = entries
                .iter()
                .find(|entry| entry.name.eq_ignore_ascii_case(&target))
            {
                if let Some(bytes) = read_img_entry_bounded(&img_path, entry, MAX_TXD_BYTES) {
                    return Ok(trim_txd_bytes(&bytes).to_vec());
                }
                return Err(TextureLoadError::InvalidTxd(
                    "TXD entry is out of bounds or too large".to_string(),
                ));
            }
        }
    }
    // 2) loose TXD files under models/ (read-only, bounded)
    for rel in [format!("models/txd/{txd}.txd"), format!("models/{txd}.txd")] {
        if let Some(path) = resolve_gta_path(root, &rel) {
            let meta = std::fs::metadata(&path)
                .map_err(|e| TextureLoadError::InvalidTxd(format!("cannot stat TXD file: {e}")))?;
            if !meta.is_file() || meta.len() > MAX_TXD_BYTES {
                return Err(TextureLoadError::InvalidTxd(
                    "TXD file is too large".to_string(),
                ));
            }
            let bytes = std::fs::read(&path).map_err(|e| {
                TextureLoadError::InvalidTxd(format!("failed to read TXD file: {e}"))
            })?;
            return Ok(bytes);
        }
    }
    Err(TextureLoadError::NotFound(format!(
        "TXD '{txd}.txd' not found in gta3.img or models/txd"
    )))
}

/// Loads one texture from a TXD in the user's GTA folder, read-only, and
/// decodes its base mip level to RGBA8. Nothing is written into the GTA folder.
pub fn load_gta_texture(
    root: &Path,
    txd_name: &str,
    texture_name: &str,
) -> Result<LoadedGtaTexture, TextureLoadError> {
    load_gta_texture_level(root, txd_name, texture_name, 0)
}

/// Loads one specific mip level (0 = base) of a texture decoded from the
/// user's GTA folder. Missing level falls back to the base level.
pub fn load_gta_texture_level(
    root: &Path,
    txd_name: &str,
    texture_name: &str,
    level: u8,
) -> Result<LoadedGtaTexture, TextureLoadError> {
    let txd = normalize_asset_name(txd_name, ".txd")?;
    let texture = normalize_texture_name(texture_name)?;
    let bytes = read_txd_asset(root, &txd)?;
    let dictionary = parse_txd(&bytes)
        .map_err(|e| TextureLoadError::InvalidTxd(format!("TXD parse failed: {e:?}")))?;
    let Some(tex) = dictionary
        .textures
        .iter()
        .find(|tex| tex.name.eq_ignore_ascii_case(&texture))
    else {
        return Err(TextureLoadError::NotFound(format!(
            "texture '{texture}' not found in '{txd}.txd'"
        )));
    };
    let decoded = decode_texture(tex).map_err(TextureLoadError::Decode)?;
    let chosen = decoded
        .levels
        .iter()
        .find(|(l, _)| *l == level)
        .map(|(_, raster)| raster)
        .or_else(|| decoded.base());
    let Some(base) = chosen else {
        return Err(TextureLoadError::Decode(TxdDecodeError::Invalid(
            "decoded texture has no mip levels",
        )));
    };
    Ok(LoadedGtaTexture {
        txd,
        name: tex.name.clone(),
        width: base.width,
        height: base.height,
        format: decoded.format,
        has_alpha: decoded.has_alpha,
        levels: decoded.levels.len(),
        rgba: base.rgba.clone(),
    })
}

const CACHE_MAGIC: &[u8; 4] = b"SFX1";

fn encode_texture_cache(texture: &LoadedGtaTexture) -> Vec<u8> {
    let txd = texture.txd.as_bytes();
    let name = texture.name.as_bytes();
    let mut out = Vec::with_capacity(24 + txd.len() + name.len() + texture.rgba.len());
    out.extend_from_slice(CACHE_MAGIC);
    out.extend((txd.len() as u16).to_le_bytes());
    out.extend((name.len() as u16).to_le_bytes());
    out.extend(texture.width.to_le_bytes());
    out.extend(texture.height.to_le_bytes());
    out.extend(texture.format.to_le_bytes());
    out.push(u8::from(texture.has_alpha));
    out.push(texture.levels.min(255) as u8);
    out.extend_from_slice(txd);
    out.extend_from_slice(name);
    out.extend_from_slice(&texture.rgba);
    out
}

fn decode_texture_cache(bytes: &[u8], txd: &str, name: &str) -> Option<LoadedGtaTexture> {
    if bytes.len() < 18 || &bytes[0..4] != CACHE_MAGIC {
        return None;
    }
    let txd_len = u16::from_le_bytes([bytes[4], bytes[5]]) as usize;
    let name_len = u16::from_le_bytes([bytes[6], bytes[7]]) as usize;
    let width = u16::from_le_bytes([bytes[8], bytes[9]]);
    let height = u16::from_le_bytes([bytes[10], bytes[11]]);
    let format = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]);
    let has_alpha = bytes[16] != 0;
    let levels = bytes[17] as usize;
    let header_end = 18usize.checked_add(txd_len)?.checked_add(name_len)?;
    if bytes.len() < header_end {
        return None;
    }
    let cached_txd = std::str::from_utf8(&bytes[18..18 + txd_len]).ok()?;
    let cached_name = std::str::from_utf8(&bytes[18 + txd_len..header_end]).ok()?;
    if !cached_txd.eq_ignore_ascii_case(txd) || !cached_name.eq_ignore_ascii_case(name) {
        return None;
    }
    let rgba = bytes[header_end..].to_vec();
    let expected = width as usize * height as usize * 4;
    if rgba.len() != expected {
        return None;
    }
    Some(LoadedGtaTexture {
        txd: cached_txd.to_string(),
        name: cached_name.to_string(),
        width,
        height,
        format,
        has_alpha,
        levels,
        rgba,
    })
}

fn cache_file_path(cache_dir: &Path, root: &Path, txd: &str, texture: &str) -> PathBuf {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in root.to_string_lossy().as_bytes() {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    cache_dir.join(format!("{txd}__{texture}-{hash:016x}.sfx"))
}

/// Loads a texture through a local disk cache that lives outside the repo and
/// outside the user's GTA folder. Returns `(texture, served_from_cache)`.
/// Cache read/write failures are non-fatal. Never writes into `root`.
pub fn load_gta_texture_cached(
    root: &Path,
    txd_name: &str,
    texture_name: &str,
    cache_dir: &Path,
) -> Result<(LoadedGtaTexture, bool), TextureLoadError> {
    let txd = normalize_asset_name(txd_name, ".txd")?;
    let texture = normalize_texture_name(texture_name)?;
    let cache_path = cache_file_path(cache_dir, root, &txd, &texture);
    if let Ok(bytes) = std::fs::read(&cache_path) {
        if let Some(loaded) = decode_texture_cache(&bytes, &txd, &texture) {
            return Ok((loaded, true));
        }
    }
    let loaded = load_gta_texture(root, &txd, &texture)?;
    let blob = encode_texture_cache(&loaded);
    if std::fs::create_dir_all(cache_dir).is_ok() {
        let tmp = cache_path.with_extension("tmp");
        if std::fs::write(&tmp, &blob).is_ok() {
            let _ = std::fs::rename(&tmp, &cache_path);
        }
    }
    Ok((loaded, false))
}

/// Reads a COL file's bounds from the user's GTA folder read-only (no writes).
pub fn read_gta_col_bounds(root: &Path, name: &str) -> Result<crate::col::ColBounds, String> {
    let clean =
        normalize_asset_name(name, "col").map_err(|e| format!("نام فایل COL نامعتبره: {e}"))?;
    for rel in [
        format!("models/collision/{clean}.col"),
        format!("models/{clean}.col"),
        format!("data/maps/{clean}.col"),
    ] {
        if let Some(path) = resolve_gta_path(root, &rel) {
            let data = std::fs::read(&path).map_err(|e| format!("خواندن COL نشد: {e}"))?;
            return crate::col::parse_col_bounds(&data);
        }
    }
    Err("فایل COL در پوشهٔ GTA پیدا نشد.".into())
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
        assert_eq!(map.models[0].txd_name.as_deref(), Some("fixture_txd"));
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

    fn txd_dictionary(textures: &[(&str, u32, u16, u16, Vec<u8>)]) -> Vec<u8> {
        let mut dict_struct = Vec::new();
        dict_struct.extend((textures.len() as u16).to_le_bytes());
        dict_struct.extend(0u16.to_le_bytes());
        let mut dict_body = chunk(CHUNK_STRUCT, &dict_struct);
        for (name, format, width, height, data) in textures {
            let mut meta = vec![0u8; 76];
            meta[0..4].copy_from_slice(&1u32.to_le_bytes());
            meta[4..8].copy_from_slice(&0x42u32.to_le_bytes());
            meta[8..12].copy_from_slice(&[1, 1, 1, 1]);
            let nb = name.as_bytes();
            meta[12..12 + nb.len()].copy_from_slice(nb);
            let mut texture_body = chunk(CHUNK_STRUCT, &meta);
            let mut raster_body = Vec::new();
            raster_body.extend(format.to_le_bytes());
            raster_body.extend(width.to_le_bytes());
            raster_body.extend(height.to_le_bytes());
            raster_body.extend([0u8, 32u8]);
            raster_body.extend((data.len() as u32).to_le_bytes());
            raster_body.extend_from_slice(data);
            texture_body.extend(chunk(crate::txd::CHUNK_RASTER, &raster_body));
            dict_body.extend(chunk(crate::txd::CHUNK_TXD_TEXTURE, &texture_body));
        }
        chunk(crate::txd::CHUNK_TXD_DICTIONARY, &dict_body)
    }

    #[test]
    fn loads_multi_material_vertex_colors_and_mip_levels() {
        let root = temp_dir("multi");
        std::fs::create_dir_all(root.join("data/maps")).expect("mkdir data");
        std::fs::create_dir_all(root.join("models")).expect("mkdir models");
        std::fs::write(
            root.join("data/gta.dat"),
            "IDE data/maps/fixture.ide\nIPL data/maps/fixture.ipl\n",
        )
        .expect("write gta.dat");
        std::fs::write(
            root.join("data/maps/fixture.ide"),
            "objs\n100, fixture_multi, fixture_txd, 100, 0\nend\n",
        )
        .expect("write ide");
        std::fs::write(
            root.join("data/maps/fixture.ipl"),
            "inst\n100, fixture_multi, 0, 10, 20, 30, 0, 0, 0, 1, -1\nend\n",
        )
        .expect("write ipl");
        // Synthetic multi-material DFF: 4 verts, 2 tris, materials wall+sign, prelit colors.
        let flags = GEOMETRY_FLAG_NORMALS
            | GEOMETRY_FLAG_TEXCOORDS
            | crate::renderware::GEOMETRY_FLAG_PRELIT;
        let mut gs = Vec::new();
        [flags, 2, 4, 1]
            .iter()
            .for_each(|v| gs.extend(v.to_le_bytes()));
        push_f32s(
            &mut gs,
            &[0., 0., 0., 100., 0., 0., 100., 100., 0., 0., 100., 0.],
        );
        push_f32s(&mut gs, &[0., 0., 1., 0., 0., 1., 0., 0., 1., 0., 0., 1.]);
        gs.extend([
            10, 20, 30, 255, 40, 50, 60, 255, 70, 80, 90, 255, 100, 110, 120, 255,
        ]);
        push_f32s(&mut gs, &[0., 0., 1., 0., 1., 1., 0., 1.]);
        [0u16, 1, 2, 0, 0, 2, 3, 1]
            .iter()
            .for_each(|v| gs.extend(v.to_le_bytes()));
        let mat = |name: &str, color: [u8; 4]| {
            let mut ms = Vec::new();
            push_f32s(&mut ms, &[0.2, 0.2, 0.2]);
            ms.extend(color);
            ms.extend(0xFFFF_FFFFu32.to_le_bytes());
            let tex = chunk(
                crate::renderware::CHUNK_TEXTURE,
                &chunk(
                    crate::renderware::CHUNK_STRING,
                    &[name.as_bytes(), &[0]].concat(),
                ),
            );
            chunk(
                crate::renderware::CHUNK_MATERIAL,
                &[chunk(crate::renderware::CHUNK_STRUCT, &ms), tex].concat(),
            )
        };
        let mut ml = 2u32.to_le_bytes().to_vec();
        ml.extend(mat("wall", [10, 20, 30, 255]));
        ml.extend(mat("sign", [200, 210, 220, 255]));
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
        frames.extend(chunk(CHUNK_FRAME, b"multi\0"));
        let mut clump = chunk(CHUNK_FRAME_LIST, &frames);
        clump.extend(chunk(CHUNK_GEOMETRY_LIST, &gl));
        let dff = chunk(CHUNK_CLUMP, &clump);
        // TXD with 2 mip levels (base 2x2, mip 1x1).
        let tex_rgba = vec![
            10, 20, 30, 255, 40, 50, 60, 255, 70, 80, 90, 255, 100, 110, 120, 255,
        ];
        let mip_rgba = vec![50, 60, 70, 255];
        let mut texture_body = chunk(CHUNK_STRUCT, &{
            let mut meta = vec![0u8; 76];
            meta[0..4].copy_from_slice(&1u32.to_le_bytes());
            meta[4..8].copy_from_slice(&0x42u32.to_le_bytes());
            meta[8..12].copy_from_slice(&[1, 1, 1, 1]);
            meta[12..16].copy_from_slice(b"sign");
            meta
        });
        for (level, w, h, data) in [(0u8, 2u16, 2u16, &tex_rgba), (1u8, 1u16, 1u16, &mip_rgba)] {
            let mut rb = Vec::new();
            rb.extend(crate::txd::FORMAT_RGBA8.to_le_bytes());
            rb.extend(w.to_le_bytes());
            rb.extend(h.to_le_bytes());
            rb.extend([level, 32]);
            rb.extend((data.len() as u32).to_le_bytes());
            rb.extend_from_slice(data);
            texture_body.extend(chunk(crate::txd::CHUNK_RASTER, &rb));
        }
        let mut dict = 1u16.to_le_bytes().to_vec();
        dict.extend(0u16.to_le_bytes());
        let mut dict_body = chunk(CHUNK_STRUCT, &dict);
        dict_body.extend(chunk(crate::txd::CHUNK_TXD_TEXTURE, &texture_body));
        let txd = chunk(crate::txd::CHUNK_TXD_DICTIONARY, &dict_body);
        let mut img = build_ver2(&[("fixture_multi.dff", 1, 1, 0), ("fixture_txd.txd", 2, 1, 0)]);
        img.resize(IMG_SECTOR_BYTES as usize, 0);
        img.extend_from_slice(&dff);
        img.resize((IMG_SECTOR_BYTES * 2) as usize, 0);
        img.extend_from_slice(&txd);
        img.resize((IMG_SECTOR_BYTES * 3) as usize, 0);
        std::fs::write(root.join("models/gta3.img"), img).expect("write img");
        let map = load_gta_map(&root, 10, 10).expect("load map");
        let model = &map.models[0];
        assert_eq!(model.materials.len(), 2);
        assert_eq!(model.materials[0].texture_name.as_deref(), Some("wall"));
        assert_eq!(model.materials[0].triangles.len(), 1);
        assert_eq!(model.materials[1].texture_name.as_deref(), Some("sign"));
        assert_eq!(model.materials[1].triangles.len(), 1);
        assert_eq!(model.vertex_colors.len(), 4);
        assert_eq!(model.vertex_colors[1], [40, 50, 60, 255]);
        let base = load_gta_texture(&root, "fixture_txd", "sign").expect("base");
        assert_eq!((base.width, base.height, base.levels), (2, 2, 2));
        assert_eq!(crate::txd::classify_alpha_mode(&base.rgba), "opaque");
        let mip = load_gta_texture_level(&root, "fixture_txd", "sign", 1).expect("mip");
        assert_eq!((mip.width, mip.height), (1, 1));
        assert_eq!(mip.rgba, mip_rgba);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn loads_and_caches_txd_texture_read_only() {
        let root = temp_dir("tex");
        let cache = temp_dir("texcache");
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
        let rgba = vec![1, 2, 3, 4, 5, 6, 7, 255, 9, 10, 11, 12, 13, 14, 15, 16];
        let txd = txd_dictionary(&[
            ("checker", crate::txd::FORMAT_RGBA8, 2, 2, rgba.clone()),
            ("weird", 0x7777, 1, 1, vec![0; 4]),
        ]);
        let mut img = build_ver2(&[
            ("fixture_triangle.dff", 1, 1, 0),
            ("fixture_txd.txd", 2, 1, 0),
        ]);
        img.resize(IMG_SECTOR_BYTES as usize, 0);
        img.extend_from_slice(&dff);
        img.resize((IMG_SECTOR_BYTES * 2) as usize, 0);
        img.extend_from_slice(&txd);
        img.resize((IMG_SECTOR_BYTES * 3) as usize, 0);
        std::fs::write(root.join("models/gta3.img"), img).expect("write img");

        let map = load_gta_map(&root, 10, 10).expect("load map");
        assert_eq!(map.models[0].txd_name.as_deref(), Some("fixture_txd"));

        let (loaded, cached) =
            load_gta_texture_cached(&root, "fixture_txd", "checker", &cache).expect("texture");
        assert!(!cached);
        assert_eq!((loaded.width, loaded.height), (2, 2));
        assert_eq!(loaded.rgba, rgba);
        assert_eq!(loaded.levels, 1);
        assert!(loaded.has_alpha);
        assert!(
            !cache.starts_with(&root),
            "cache must be outside GTA folder"
        );

        let (loaded2, cached2) =
            load_gta_texture_cached(&root, "fixture_txd.txd", "CHECKER", &cache).expect("cached");
        assert!(cached2);
        assert_eq!(loaded2, loaded);

        let missing = load_gta_texture(&root, "fixture_txd", "nope");
        assert!(matches!(missing, Err(TextureLoadError::NotFound(_))));
        assert!(matches!(
            load_gta_texture(&root, "../fixture_txd", "checker"),
            Err(TextureLoadError::InvalidName(_))
        ));
        assert!(matches!(
            load_gta_texture(&root, "fixture_txd", "../checker"),
            Err(TextureLoadError::InvalidName(_))
        ));
        let unsupported = load_gta_texture(&root, "fixture_txd", "weird");
        assert!(matches!(
            unsupported,
            Err(TextureLoadError::Decode(
                crate::txd::TxdDecodeError::UnsupportedFormat(0x7777)
            ))
        ));

        let root_entries: Vec<_> = walk_files(&root);
        assert_eq!(root_entries.len(), 4, "no files written into GTA folder");
        let _ = std::fs::remove_dir_all(&root);
        let _ = std::fs::remove_dir_all(&cache);
    }

    fn walk_files(root: &Path) -> Vec<PathBuf> {
        let mut out = Vec::new();
        let Ok(entries) = std::fs::read_dir(root) else {
            return out;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                out.extend(walk_files(&path));
            } else {
                out.push(path);
            }
        }
        out
    }
}
