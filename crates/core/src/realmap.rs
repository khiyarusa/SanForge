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
