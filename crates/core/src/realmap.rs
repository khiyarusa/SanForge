//! Real map asset parsers (gta.dat, IDE, IPL) and quaternion/Euler helpers.
//!
//! This module parses data from the user's own GTA installation (read-only).
//! No game assets or extracted datasets are embedded in the repository; tests
//! use synthetic fixture strings built in code.

use serde::{Deserialize, Serialize};

/// One non-comment entry from `data/gta.dat`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GtaDatEntry {
    pub kind: String,
    pub path: String,
}

/// Parse `gta.dat` lines such as `IDE data\maps\LA\LAe.IDE`.
///
/// Blank lines and `#` comments are skipped, and backslashes in paths are
/// normalized to forward slashes.
pub fn parse_gta_dat(text: &str) -> Vec<GtaDatEntry> {
    let mut out = Vec::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.split_whitespace();
        let Some(kind) = parts.next() else {
            continue;
        };
        let path: Vec<&str> = parts.collect();
        if path.is_empty() {
            continue;
        }
        let path = path.join(" ").replace('\\', "/");
        out.push(GtaDatEntry {
            kind: kind.to_string(),
            path,
        });
    }
    out
}

/// One object definition from an IDE `objs` section.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IdeObject {
    pub id: i32,
    pub model: String,
    pub txd: String,
    pub draw_distance: f32,
    pub flags: i32,
}

/// Parse IDE `objs` and `tobj` sections.
///
/// `tobj` lines have extra time-on/time-off fields after flags; only the first
/// five fields are stored. Other sections and comments are ignored.
pub fn parse_ide(text: &str) -> Vec<IdeObject> {
    let mut out = Vec::new();
    let mut section: Option<String> = None;

    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with("//") {
            continue;
        }
        let lower = line.to_ascii_lowercase();
        if lower == "end" {
            section = None;
            continue;
        }
        if lower == "objs" || lower == "tobj" {
            section = Some(lower);
            continue;
        }

        let is_objs = section.as_deref() == Some("objs");
        let is_tobj = section.as_deref() == Some("tobj");
        if !is_objs && !is_tobj {
            continue;
        }

        let fields: Vec<&str> = line
            .split(|c: char| c == ',' || c.is_whitespace())
            .filter(|s| !s.is_empty())
            .collect();
        if fields.len() < 5 {
            continue;
        }

        let Ok(id) = fields[0].parse::<i32>() else {
            continue;
        };
        let Ok(draw_distance) = fields[3].parse::<f32>() else {
            continue;
        };
        let Ok(flags) = fields[4].parse::<i32>() else {
            continue;
        };
        out.push(IdeObject {
            id,
            model: fields[1].to_string(),
            txd: fields[2].to_string(),
            draw_distance,
            flags,
        });
    }

    out
}

/// One placed instance from an IPL `inst` section.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IplInstance {
    pub id: i32,
    pub model: String,
    pub interior: i32,
    pub pos: [f32; 3],
    pub quat: [f32; 4],
    pub lod: i32,
}

/// Parse IPL `inst` section lines.
///
/// Format: `id, model, interior, x, y, z, qx, qy, qz, qw, lod`.
/// When only 10 fields are present, `lod` defaults to `-1`.
pub fn parse_ipl(text: &str) -> Vec<IplInstance> {
    let mut out = Vec::new();
    let mut in_inst = false;

    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with("//") {
            continue;
        }
        let lower = line.to_ascii_lowercase();
        if !in_inst {
            if lower == "inst" {
                in_inst = true;
            }
            continue;
        }
        if lower == "end" {
            in_inst = false;
            continue;
        }

        let fields: Vec<&str> = line
            .split(|c: char| c == ',' || c.is_whitespace())
            .filter(|s| !s.is_empty())
            .collect();
        if fields.len() < 10 {
            continue;
        }

        let Ok(id) = fields[0].parse::<i32>() else {
            continue;
        };
        let Ok(interior) = fields[2].parse::<i32>() else {
            continue;
        };
        let Ok(x) = fields[3].parse::<f32>() else {
            continue;
        };
        let Ok(y) = fields[4].parse::<f32>() else {
            continue;
        };
        let Ok(z) = fields[5].parse::<f32>() else {
            continue;
        };
        let Ok(qx) = fields[6].parse::<f32>() else {
            continue;
        };
        let Ok(qy) = fields[7].parse::<f32>() else {
            continue;
        };
        let Ok(qz) = fields[8].parse::<f32>() else {
            continue;
        };
        let Ok(qw) = fields[9].parse::<f32>() else {
            continue;
        };
        let lod = if fields.len() >= 11 {
            fields[10].parse::<i32>().unwrap_or(-1)
        } else {
            -1
        };

        out.push(IplInstance {
            id,
            model: fields[1].to_string(),
            interior,
            pos: [x, y, z],
            quat: [qx, qy, qz, qw],
            lod,
        });
    }

    out
}

/// Convert a quaternion `[x, y, z, w]` to Euler angles `[roll_x, pitch_y, yaw_z]`
/// in degrees using ZYX (yaw, pitch, roll) composition.
///
/// A zero quaternion returns `[0, 0, 0]`. Pitch is clamped against gimbal lock.
pub fn quat_to_euler_deg(q: [f32; 4]) -> [f32; 3] {
    let len = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if !len.is_finite() || len <= 1e-12 {
        return [0.0, 0.0, 0.0];
    }
    let x = q[0] / len;
    let y = q[1] / len;
    let z = q[2] / len;
    let w = q[3] / len;

    // Rotation matrix entries for R = Rz(yaw) * Ry(pitch) * Rx(roll).
    let r00 = 1.0 - 2.0 * (y * y + z * z);
    let r01 = 2.0 * (x * y - w * z);
    let r10 = 2.0 * (x * y + w * z);
    let r11 = 1.0 - 2.0 * (x * x + z * z);
    let r20 = 2.0 * (x * z - w * y);
    let r21 = 2.0 * (y * z + w * x);
    let r22 = 1.0 - 2.0 * (x * x + y * y);

    let sin_pitch = (-r20).clamp(-1.0, 1.0);
    let pitch = sin_pitch.asin();

    let (roll, yaw) = if sin_pitch.abs() > 0.999_999 {
        // Gimbal lock: collapse yaw to zero and fold the remaining rotation
        // into roll so the result stays finite and deterministic.
        (r01.atan2(r11), 0.0)
    } else {
        (r21.atan2(r22), r10.atan2(r00))
    };

    [roll.to_degrees(), pitch.to_degrees(), yaw.to_degrees()]
}

/// Convert Euler angles `[roll_x, pitch_y, yaw_z]` in degrees to a quaternion
/// `[x, y, z, w]`, inverse of [`quat_to_euler_deg`] in its non-singular range.
pub fn euler_deg_to_quat(e: [f32; 3]) -> [f32; 4] {
    let half_r = (e[0] * 0.5).to_radians();
    let half_p = (e[1] * 0.5).to_radians();
    let half_y = (e[2] * 0.5).to_radians();

    let cr = half_r.cos();
    let sr = half_r.sin();
    let cp = half_p.cos();
    let sp = half_p.sin();
    let cy = half_y.cos();
    let sy = half_y.sin();

    let w = cr * cp * cy + sr * sp * sy;
    let x = sr * cp * cy - cr * sp * sy;
    let y = cr * sp * cy + sr * cp * sy;
    let z = cr * cp * sy - sr * sp * cy;

    [x, y, z, w]
}

/// Summary counts for parsed map assets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RealMapCounts {
    pub ide_objects: usize,
    pub ipl_instances: usize,
    pub lod_instances: usize,
}

/// Count parsed IDE objects, IPL instances, and instances with an LOD link.
pub fn counts(ide_objects: &[IdeObject], ipl_instances: &[IplInstance]) -> RealMapCounts {
    RealMapCounts {
        ide_objects: ide_objects.len(),
        ipl_instances: ipl_instances.len(),
        lod_instances: ipl_instances.iter().filter(|i| i.lod >= 0).count(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GTA_DAT_FIXTURE: &str = r#"
# synthetic gta.dat fixture
IMG MODELS\GTA3.IMG
IDE DATA\MAPS\LA\LAe.IDE
IPL DATA\MAPS\LA\LAe.ipl

SPLASH DATA\MAPS\GEN\SPLASH.IPL
"#;

    const IDE_FIXTURE: &str = r#"
# synthetic IDE fixture
objs
100, fixture_box, fixture_txd, 299.5, 0
101, fixture_pole, fixture_txd2, 150, 16

end

tobj
200, fixture_tree, fixture_tree_txd, 80.25, 32, 6, 22
201, fixture_sign, fixture_sign_txd, 50, 16, 8, 20

end

anim
300, fixture_anim, fixture_anim_txd, 10, 0
end
"#;

    const IPL_FIXTURE: &str = r#"
# synthetic IPL fixture
inst
10, fixture_house, 0, 100.0, 200.5, 20.0, 0.0, 0.0, 0.0, 1.0, 0
11, fixture_road, 0, -10.5, 4.0, 3.0, 0.0, 0.0, 0.0, 1.0
12, fixture_lod, 0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, -1
end

pick
999, fixture_pick, 0, 0, 0, 0
end
"#;

    #[test]
    fn parses_gta_dat_entries() {
        let entries = parse_gta_dat(GTA_DAT_FIXTURE);
        assert_eq!(
            entries,
            vec![
                GtaDatEntry {
                    kind: "IMG".into(),
                    path: "MODELS/GTA3.IMG".into(),
                },
                GtaDatEntry {
                    kind: "IDE".into(),
                    path: "DATA/MAPS/LA/LAe.IDE".into(),
                },
                GtaDatEntry {
                    kind: "IPL".into(),
                    path: "DATA/MAPS/LA/LAe.ipl".into(),
                },
                GtaDatEntry {
                    kind: "SPLASH".into(),
                    path: "DATA/MAPS/GEN/SPLASH.IPL".into(),
                },
            ]
        );
    }

    #[test]
    fn parses_ide_objs_and_tobj() {
        let objects = parse_ide(IDE_FIXTURE);
        assert_eq!(objects.len(), 4);
        assert_eq!(
            objects[0],
            IdeObject {
                id: 100,
                model: "fixture_box".into(),
                txd: "fixture_txd".into(),
                draw_distance: 299.5,
                flags: 0,
            }
        );
        assert_eq!(
            objects[1],
            IdeObject {
                id: 101,
                model: "fixture_pole".into(),
                txd: "fixture_txd2".into(),
                draw_distance: 150.0,
                flags: 16,
            }
        );
        assert_eq!(
            objects[2],
            IdeObject {
                id: 200,
                model: "fixture_tree".into(),
                txd: "fixture_tree_txd".into(),
                draw_distance: 80.25,
                flags: 32,
            }
        );
        assert_eq!(
            objects[3],
            IdeObject {
                id: 201,
                model: "fixture_sign".into(),
                txd: "fixture_sign_txd".into(),
                draw_distance: 50.0,
                flags: 16,
            }
        );
    }

    #[test]
    fn parses_ipl_with_and_without_lod() {
        let instances = parse_ipl(IPL_FIXTURE);
        assert_eq!(instances.len(), 3);
        assert_eq!(
            instances[0],
            IplInstance {
                id: 10,
                model: "fixture_house".into(),
                interior: 0,
                pos: [100.0, 200.5, 20.0],
                quat: [0.0, 0.0, 0.0, 1.0],
                lod: 0,
            }
        );
        assert_eq!(
            instances[1],
            IplInstance {
                id: 11,
                model: "fixture_road".into(),
                interior: 0,
                pos: [-10.5, 4.0, 3.0],
                quat: [0.0, 0.0, 0.0, 1.0],
                lod: -1,
            }
        );
        assert_eq!(instances[2].lod, -1);
    }

    #[test]
    fn identity_quaternion_gives_zero_euler() {
        let e = quat_to_euler_deg([0.0, 0.0, 0.0, 1.0]);
        assert!(e.iter().all(|v| v.abs() < 1e-5), "euler={e:?}");
    }

    #[test]
    fn zero_quaternion_returns_zero_euler() {
        assert_eq!(quat_to_euler_deg([0.0, 0.0, 0.0, 0.0]), [0.0, 0.0, 0.0]);
    }

    #[test]
    fn quat_euler_quat_round_trip() {
        let cases = [
            [0.0, 0.0, 0.0],
            [30.0, 0.0, 0.0],
            [-45.0, 0.0, 0.0],
            [0.0, 35.0, 0.0],
            [0.0, -25.0, 0.0],
            [0.0, 0.0, 60.0],
            [0.0, 0.0, -120.0],
            [20.0, -30.0, 40.0],
            [-15.0, 25.0, -70.0],
        ];
        for euler_in in cases {
            let q1 = euler_deg_to_quat(euler_in);
            let euler_out = quat_to_euler_deg(q1);
            let q2 = euler_deg_to_quat(euler_out);
            for i in 0..4 {
                assert!(
                    (q1[i] - q2[i]).abs() < 1e-3,
                    "euler_in={euler_in:?} euler_out={euler_out:?} q1={q1:?} q2={q2:?}"
                );
            }
        }
    }

    #[test]
    fn counts_ide_ipl_and_lod_instances() {
        let ids = parse_ide(IDE_FIXTURE);
        let ipls = parse_ipl(IPL_FIXTURE);
        let c = counts(&ids, &ipls);
        assert_eq!(
            c,
            RealMapCounts {
                ide_objects: 4,
                ipl_instances: 3,
                lod_instances: 1,
            }
        );
    }
}

// map-fix2 chunk2: IMG VER2 + binary IPL + GTA folder validation

use std::io::Read;
use std::path::{Path, PathBuf};

/// One directory entry from a GTA IMG archive (VER2 directory).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImgEntry {
    pub name: String,
    pub offset_sectors: u32,
    pub size_sectors: u32,
    pub streaming_size_sectors: u32,
}

/// Parse the VER2 IMG directory at the start of an archive.
///
/// Layout: 4-byte magic `VER2`, u32 LE entry count, then 32-byte entries:
/// u32 LE offset, u16 LE size, u16 LE streaming size, 24-byte NUL-padded name.
/// The archive payload is not read here.
pub fn parse_img_directory(data: &[u8]) -> Result<Vec<ImgEntry>, String> {
    const HEADER_LEN: usize = 8;
    const ENTRY_LEN: usize = 32;

    if data.len() < HEADER_LEN {
        return Err(format!(
            "IMG directory truncated: need at least {HEADER_LEN} bytes, got {}",
            data.len()
        ));
    }
    if &data[0..4] != b"VER2" {
        return Err("bad IMG magic: expected VER2".to_string());
    }
    let count = u32::from_le_bytes(
        data[4..8]
            .try_into()
            .map_err(|_| "missing IMG entry count".to_string())?,
    ) as usize;
    let total = HEADER_LEN
        .checked_add(
            count
                .checked_mul(ENTRY_LEN)
                .ok_or_else(|| "IMG entry count overflow".to_string())?,
        )
        .ok_or_else(|| "IMG directory size overflow".to_string())?;
    if data.len() < total {
        return Err(format!(
            "IMG directory truncated: {count} entries need {total} bytes, got {}",
            data.len()
        ));
    }

    let mut entries = Vec::with_capacity(count);
    for chunk in data[HEADER_LEN..total].as_chunks::<ENTRY_LEN>().0 {
        let offset_sectors = u32::from_le_bytes(
            chunk[0..4]
                .try_into()
                .map_err(|_| "truncated IMG entry offset".to_string())?,
        );
        let size_sectors = u16::from_le_bytes(
            chunk[4..6]
                .try_into()
                .map_err(|_| "truncated IMG entry size".to_string())?,
        ) as u32;
        let streaming_size_sectors = u16::from_le_bytes(
            chunk[6..8]
                .try_into()
                .map_err(|_| "truncated IMG entry streaming size".to_string())?,
        ) as u32;
        let raw_name = &chunk[8..32];
        let name_end = raw_name
            .iter()
            .position(|&b| b == 0)
            .unwrap_or(raw_name.len());
        let name = String::from_utf8_lossy(&raw_name[..name_end]).into_owned();
        entries.push(ImgEntry {
            name,
            offset_sectors,
            size_sectors,
            streaming_size_sectors,
        });
    }
    Ok(entries)
}

/// Parse a binary stream IPL (`bnry`).
///
/// Header: 76 bytes total (`bnry` magic + 18 u32 fields, with the instance
/// count at offset 4). Each record is 40 bytes: position 3xf32, quaternion
/// 4xf32 (x, y, z, w), model id i32, interior i32, lod i32. Instances use an
/// empty model name because binary IPLs reference models by id.
pub fn parse_binary_ipl(data: &[u8]) -> Result<Vec<IplInstance>, String> {
    const HEADER_LEN: usize = 76;
    const RECORD_LEN: usize = 40;

    if data.len() < HEADER_LEN {
        return Err(format!(
            "binary IPL truncated: need at least {HEADER_LEN} bytes, got {}",
            data.len()
        ));
    }
    if &data[0..4] != b"bnry" {
        return Err("bad binary IPL magic: expected bnry".to_string());
    }
    let count = u32::from_le_bytes(
        data[4..8]
            .try_into()
            .map_err(|_| "missing binary IPL instance count".to_string())?,
    ) as usize;
    let total = HEADER_LEN
        .checked_add(
            count
                .checked_mul(RECORD_LEN)
                .ok_or_else(|| "binary IPL instance count overflow".to_string())?,
        )
        .ok_or_else(|| "binary IPL size overflow".to_string())?;
    if data.len() < total {
        return Err(format!(
            "binary IPL truncated: {count} records need {total} bytes, got {}",
            data.len()
        ));
    }

    let mut out = Vec::with_capacity(count);
    for chunk in data[HEADER_LEN..total].as_chunks::<RECORD_LEN>().0 {
        let mut pos = [0.0f32; 3];
        for (i, slot) in pos.iter_mut().enumerate() {
            let off = i * 4;
            *slot = f32::from_le_bytes(
                chunk[off..off + 4]
                    .try_into()
                    .map_err(|_| "truncated IPL position".to_string())?,
            );
        }
        let mut quat = [0.0f32; 4];
        for (i, slot) in quat.iter_mut().enumerate() {
            let off = 12 + i * 4;
            *slot = f32::from_le_bytes(
                chunk[off..off + 4]
                    .try_into()
                    .map_err(|_| "truncated IPL quaternion".to_string())?,
            );
        }
        let id = i32::from_le_bytes(
            chunk[28..32]
                .try_into()
                .map_err(|_| "truncated IPL model id".to_string())?,
        );
        let interior = i32::from_le_bytes(
            chunk[32..36]
                .try_into()
                .map_err(|_| "truncated IPL interior".to_string())?,
        );
        let lod = i32::from_le_bytes(
            chunk[36..40]
                .try_into()
                .map_err(|_| "truncated IPL lod".to_string())?,
        );
        out.push(IplInstance {
            id,
            model: String::new(),
            interior,
            pos,
            quat,
            lod,
        });
    }
    Ok(out)
}

/// Report from validating a user's GTA installation folder (read-only).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GtaFolderReport {
    pub root: String,
    pub has_gta_dat: bool,
    pub has_gta3_img: bool,
    pub ide_files: usize,
    pub ipl_files: usize,
    pub img_entries: usize,
    pub valid: bool,
    pub problems: Vec<String>,
}

/// Resolve a path under `root`, trying exact components first and then a
/// case-insensitive directory walk. Never escapes `root`.
pub(crate) fn resolve_gta_path(root: &Path, rel: &str) -> Option<PathBuf> {
    let normalized = rel.replace('\\', "/");
    let relative = normalized.trim_start_matches('/');
    if relative.is_empty() {
        return None;
    }
    let direct = root.join(relative);
    if direct.is_file() {
        return Some(direct);
    }

    let mut current = root.to_path_buf();
    for component in relative.split('/').filter(|c| !c.is_empty() && *c != ".") {
        if component == ".." {
            return None;
        }
        let next = current.join(component);
        if next.is_file() || next.is_dir() {
            current = next;
            continue;
        }
        let entries = std::fs::read_dir(&current).ok()?;
        let mut found = None;
        for entry in entries.flatten() {
            if entry
                .file_name()
                .to_string_lossy()
                .eq_ignore_ascii_case(component)
            {
                found = Some(entry.path());
                break;
            }
        }
        current = found?;
    }
    if current.is_file() {
        Some(current)
    } else {
        None
    }
}

/// Read only the IMG header/directory prefix (8 + count*32 bytes), never the
/// full archive, and parse the entries.
pub(crate) fn read_img_directory_header(path: &Path) -> Result<Vec<ImgEntry>, String> {
    let mut file = std::fs::File::open(path).map_err(|e| format!("failed to open IMG: {e}"))?;
    let mut header = [0u8; 8];
    file.read_exact(&mut header)
        .map_err(|_| "IMG file too short for directory header".to_string())?;
    if &header[0..4] != b"VER2" {
        return Err("bad IMG magic: expected VER2".to_string());
    }
    let count = u32::from_le_bytes(
        header[4..8]
            .try_into()
            .map_err(|_| "missing IMG entry count".to_string())?,
    ) as usize;
    let total = 8usize
        .checked_add(
            count
                .checked_mul(32)
                .ok_or_else(|| "IMG entry count overflow".to_string())?,
        )
        .ok_or_else(|| "IMG directory size overflow".to_string())?;
    let mut buffer = vec![0u8; total];
    buffer[0..8].copy_from_slice(&header);
    file.read_exact(&mut buffer[8..])
        .map_err(|_| "IMG directory truncated".to_string())?;
    parse_img_directory(&buffer)
}

/// Validate a GTA folder (read-only): `data/gta.dat`, referenced IDE/IPL
/// files, and the `models/gta3.img` VER2 directory. Never writes into the
/// user's folder.
pub fn validate_gta_folder(root: &Path) -> GtaFolderReport {
    let mut report = GtaFolderReport {
        root: root.display().to_string(),
        has_gta_dat: false,
        has_gta3_img: false,
        ide_files: 0,
        ipl_files: 0,
        img_entries: 0,
        valid: false,
        problems: Vec::new(),
    };

    let mut gta_dat_parsed = false;
    match resolve_gta_path(root, "data/gta.dat") {
        None => report.problems.push("data/gta.dat not found".to_string()),
        Some(path) => {
            report.has_gta_dat = true;
            match std::fs::read_to_string(&path) {
                Ok(text) => {
                    gta_dat_parsed = true;
                    for entry in parse_gta_dat(&text) {
                        if entry.kind.eq_ignore_ascii_case("IDE")
                            && resolve_gta_path(root, &entry.path).is_some()
                        {
                            report.ide_files += 1;
                        } else if entry.kind.eq_ignore_ascii_case("IPL")
                            && resolve_gta_path(root, &entry.path).is_some()
                        {
                            report.ipl_files += 1;
                        }
                    }
                }
                Err(err) => report
                    .problems
                    .push(format!("failed to read data/gta.dat: {err}")),
            }
        }
    }

    let mut img_parsed = false;
    match resolve_gta_path(root, "models/gta3.img") {
        None => report
            .problems
            .push("models/gta3.img not found".to_string()),
        Some(path) => {
            report.has_gta3_img = true;
            match read_img_directory_header(&path) {
                Ok(entries) => {
                    img_parsed = true;
                    report.img_entries = entries.len();
                }
                Err(err) => report
                    .problems
                    .push(format!("invalid models/gta3.img: {err}")),
            }
        }
    }

    report.valid = gta_dat_parsed && img_parsed;
    report
}

/// Alias for [`counts`] matching the map-fix2 naming.
pub fn real_map_counts_from(
    ide_objects: &[IdeObject],
    ipl_instances: &[IplInstance],
) -> RealMapCounts {
    counts(ide_objects, ipl_instances)
}

#[cfg(test)]
mod chunk2_tests {
    use super::*;

    fn build_ver2(entries: &[(&str, u32, u16, u16)]) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(b"VER2");
        out.extend_from_slice(&(entries.len() as u32).to_le_bytes());
        for (name, offset, size, streaming) in entries {
            out.extend_from_slice(&offset.to_le_bytes());
            out.extend_from_slice(&size.to_le_bytes());
            out.extend_from_slice(&streaming.to_le_bytes());
            let mut name_buf = [0u8; 24];
            let bytes = name.as_bytes();
            let n = bytes.len().min(24);
            name_buf[..n].copy_from_slice(&bytes[..n]);
            out.extend_from_slice(&name_buf);
        }
        out
    }

    type BnryRecord = ([f32; 3], [f32; 4], i32, i32, i32);

    fn build_bnry(records: &[BnryRecord]) -> Vec<u8> {
        let mut out = vec![0u8; 76];
        out[0..4].copy_from_slice(b"bnry");
        out[4..8].copy_from_slice(&(records.len() as u32).to_le_bytes());
        for (pos, quat, id, interior, lod) in records {
            for v in pos {
                out.extend_from_slice(&v.to_le_bytes());
            }
            for v in quat {
                out.extend_from_slice(&v.to_le_bytes());
            }
            out.extend_from_slice(&id.to_le_bytes());
            out.extend_from_slice(&interior.to_le_bytes());
            out.extend_from_slice(&lod.to_le_bytes());
        }
        out
    }

    #[test]
    fn parses_ver2_img_directory() {
        let data = build_ver2(&[("fixture_a.dff", 12, 34, 0), ("fixture_b.txd", 1000, 7, 3)]);
        let entries = parse_img_directory(&data).expect("valid VER2");
        assert_eq!(
            entries,
            vec![
                ImgEntry {
                    name: "fixture_a.dff".into(),
                    offset_sectors: 12,
                    size_sectors: 34,
                    streaming_size_sectors: 0,
                },
                ImgEntry {
                    name: "fixture_b.txd".into(),
                    offset_sectors: 1000,
                    size_sectors: 7,
                    streaming_size_sectors: 3,
                },
            ]
        );
    }

    #[test]
    fn rejects_bad_or_truncated_ver2() {
        let mut bad_magic = build_ver2(&[("fixture.dff", 1, 2, 0)]);
        bad_magic[0] = b'X';
        assert!(parse_img_directory(&bad_magic).is_err());

        let mut truncated = build_ver2(&[("fixture.dff", 1, 2, 0)]);
        truncated.truncate(truncated.len() - 1);
        assert!(parse_img_directory(&truncated).is_err());

        assert!(parse_img_directory(&[]).is_err());
        assert!(parse_img_directory(b"VER2").is_err());
    }

    #[test]
    fn parses_binary_ipl_with_lods_and_quat_round_trip() {
        let euler_in = [15.0, -25.0, 40.0];
        let quat_in = euler_deg_to_quat(euler_in);
        let data = build_bnry(&[
            ([100.0, 200.5, 20.0], [0.0, 0.0, 0.0, 1.0], 1337, 0, -1),
            ([-10.5, 4.0, 3.0], quat_in, 2448, 1, 0),
        ]);
        let instances = parse_binary_ipl(&data).expect("valid bnry");
        assert_eq!(instances.len(), 2);
        assert_eq!(instances[0].id, 1337);
        assert_eq!(instances[0].model, "");
        assert_eq!(instances[0].interior, 0);
        assert_eq!(instances[0].pos, [100.0, 200.5, 20.0]);
        assert_eq!(instances[0].quat, [0.0, 0.0, 0.0, 1.0]);
        assert_eq!(instances[0].lod, -1);

        assert_eq!(instances[1].id, 2448);
        assert_eq!(instances[1].model, "");
        assert_eq!(instances[1].interior, 1);
        assert_eq!(instances[1].pos, [-10.5, 4.0, 3.0]);
        assert_eq!(instances[1].lod, 0);
        for i in 0..4 {
            assert!((instances[1].quat[i] - quat_in[i]).abs() < 1e-6);
        }
        let euler_out = quat_to_euler_deg(instances[1].quat);
        let quat_out = euler_deg_to_quat(euler_out);
        let dot: f32 = (0..4).map(|i| quat_in[i] * quat_out[i]).sum();
        assert!(dot.abs() > 0.9999, "quat round trip dot={dot}");
    }

    #[test]
    fn rejects_bad_or_truncated_bnry() {
        let mut bad_magic = build_bnry(&[([0.0; 3], [0.0, 0.0, 0.0, 1.0], 1, 0, -1)]);
        bad_magic[0] = b'X';
        assert!(parse_binary_ipl(&bad_magic).is_err());

        let mut truncated = build_bnry(&[([0.0; 3], [0.0, 0.0, 0.0, 1.0], 1, 0, -1)]);
        truncated.truncate(truncated.len() - 4);
        assert!(parse_binary_ipl(&truncated).is_err());

        assert!(parse_binary_ipl(&[]).is_err());
        assert!(parse_binary_ipl(b"bnry").is_err());
    }

    fn unique_temp_dir(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock before epoch")
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "sanforge-realmap-{tag}-{}-{nanos}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[test]
    fn validates_synthetic_gta_folder_and_rejects_empty_one() {
        let root = unique_temp_dir("valid");
        std::fs::create_dir_all(root.join("data/maps")).expect("mkdir data");
        std::fs::create_dir_all(root.join("models")).expect("mkdir models");
        std::fs::write(
            root.join("data/gta.dat"),
            "# synthetic\ngta.dat\nIDE data/maps/fixture.ide\nIPL data/maps/fixture.ipl\n",
        )
        .expect("write gta.dat");
        std::fs::write(
            root.join("data/maps/fixture.ide"),
            "objs\n100, fixture_box, fixture_txd, 100, 0\nend\n",
        )
        .expect("write ide");
        std::fs::write(
            root.join("data/maps/fixture.ipl"),
            "inst\n10, fixture_box, 0, 0, 0, 0, 0, 0, 0, 1, -1\nend\n",
        )
        .expect("write ipl");
        std::fs::write(
            root.join("models/gta3.img"),
            build_ver2(&[("fixture_a.dff", 4, 8, 0), ("fixture_b.txd", 12, 5, 0)]),
        )
        .expect("write img");

        let report = validate_gta_folder(&root);
        assert!(report.valid, "problems={:?}", report.problems);
        assert!(report.has_gta_dat);
        assert!(report.has_gta3_img);
        assert_eq!(report.ide_files, 1);
        assert_eq!(report.ipl_files, 1);
        assert_eq!(report.img_entries, 2);
        assert!(report.problems.is_empty());
        assert_eq!(report.root, root.display().to_string());

        let empty = unique_temp_dir("empty");
        let empty_report = validate_gta_folder(&empty);
        assert!(!empty_report.valid);
        assert!(!empty_report.has_gta_dat);
        assert!(!empty_report.has_gta3_img);
        assert!(!empty_report.problems.is_empty());

        let _ = std::fs::remove_dir_all(&root);
        let _ = std::fs::remove_dir_all(&empty);
    }

    #[test]
    fn real_map_counts_from_reuses_counts() {
        let ide = vec![IdeObject {
            id: 1,
            model: "fixture".into(),
            txd: "fixture_txd".into(),
            draw_distance: 100.0,
            flags: 0,
        }];
        let ipl = vec![
            IplInstance {
                id: 1,
                model: "fixture".into(),
                interior: 0,
                pos: [0.0, 0.0, 0.0],
                quat: [0.0, 0.0, 0.0, 1.0],
                lod: -1,
            },
            IplInstance {
                id: 2,
                model: "fixture".into(),
                interior: 0,
                pos: [0.0, 0.0, 0.0],
                quat: [0.0, 0.0, 0.0, 1.0],
                lod: 1,
            },
        ];
        assert_eq!(
            real_map_counts_from(&ide, &ipl),
            RealMapCounts {
                ide_objects: 1,
                ipl_instances: 2,
                lod_instances: 1,
            }
        );
        assert_eq!(real_map_counts_from(&ide, &ipl), counts(&ide, &ipl));
    }
}
