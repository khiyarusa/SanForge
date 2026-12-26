//! Minimal read-only collision (COL) bounds parser for the user's own GTA
//! installation (stage 32). Parses the documented header layout of COL1–COL4
//! files: magic, file size, 22-byte name, model id, bounding box, BSP center
//! and radius. The rest of the collision mesh is not interpreted or shipped.

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ColBounds {
    pub version: String,
    pub model_id: u16,
    pub name: String,
    pub min: [f32; 3],
    pub max: [f32; 3],
    pub center: [f32; 3],
    pub radius: f32,
}

pub fn parse_col_bounds(data: &[u8]) -> Result<ColBounds, String> {
    if data.len() < 64 {
        return Err("فایل COL کوچک‌تر از هدر معتبره.".into());
    }
    let magic = std::str::from_utf8(&data[0..4]).map_err(|_| "هدر COL خوانده نشد.")?;
    if !matches!(magic, "COL1" | "COL2" | "COL3" | "COL4") {
        return Err("امضای فایل COL با COL1 تا COL4 نمی‌خونه.".into());
    }
    let declared = u32::from_le_bytes([data[4], data[5], data[6], data[7]]) as usize;
    if declared < 60 || declared > data.len() {
        return Err("اندازهٔ اعلام‌شدهٔ COL با فایل نمی‌خونه.".into());
    }
    let name_bytes = &data[8..30];
    let name_end = name_bytes
        .iter()
        .position(|b| *b == 0)
        .unwrap_or(name_bytes.len());
    let name = String::from_utf8_lossy(&name_bytes[..name_end])
        .trim()
        .to_string();
    let model_id = u16::from_le_bytes([data[30], data[31]]);
    let read_f = |off: usize| -> f32 {
        f32::from_le_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]])
    };
    let min = [read_f(32), read_f(36), read_f(40)];
    let max = [read_f(44), read_f(48), read_f(52)];
    let center = [read_f(56), read_f(60), read_f(64)];
    let radius = read_f(68);
    if min
        .iter()
        .chain(max.iter())
        .chain(center.iter())
        .any(|v| !v.is_finite())
        || !radius.is_finite()
    {
        return Err("مقادیر COL نامعتبر یا غیرمتناهی هستن.".into());
    }
    if min[0] > max[0] || min[1] > max[1] || min[2] > max[2] {
        return Err("کادر محدودکنندهٔ COL نامعتبره.".into());
    }
    if radius < 0.0 || radius > 10_000.0 {
        return Err("شعاع COL خارج محدوده‌ست.".into());
    }
    Ok(ColBounds {
        version: magic.to_string(),
        model_id,
        name,
        min,
        max,
        center,
        radius,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn synthetic_col(magic: &str, min: [f32; 3], max: [f32; 3]) -> Vec<u8> {
        let mut v = vec![0u8; 80];
        v[0..4].copy_from_slice(magic.as_bytes());
        v[4..8].copy_from_slice(&(80u32).to_le_bytes());
        let name = b"test_col";
        v[8..8 + name.len()].copy_from_slice(name);
        v[30..32].copy_from_slice(&100u16.to_le_bytes());
        for (i, val) in min.iter().chain(max.iter()).enumerate() {
            let off = 32 + i * 4;
            v[off..off + 4].copy_from_slice(&val.to_le_bytes());
        }
        let center = [
            (min[0] + max[0]) / 2.0,
            (min[1] + max[1]) / 2.0,
            (min[2] + max[2]) / 2.0,
        ];
        for (i, val) in center.iter().enumerate() {
            let off = 56 + i * 4;
            v[off..off + 4].copy_from_slice(&val.to_le_bytes());
        }
        v[68..72].copy_from_slice(&12.5f32.to_le_bytes());
        v
    }

    #[test]
    fn parses_col1_to_col4_bounds() {
        for magic in ["COL1", "COL2", "COL3", "COL4"] {
            let data = synthetic_col(magic, [-1.0, -2.0, 0.0], [3.0, 4.0, 5.0]);
            let b = parse_col_bounds(&data).unwrap();
            assert_eq!(b.version, magic);
            assert_eq!(b.model_id, 100);
            assert_eq!(b.name, "test_col");
            assert_eq!(b.max, [3.0, 4.0, 5.0]);
            assert_eq!(b.radius, 12.5);
        }
    }

    #[test]
    fn rejects_hostile_or_truncated_col() {
        assert!(parse_col_bounds(&[0u8; 10]).is_err());
        let mut bad = synthetic_col("COL2", [0.0, 0.0, 0.0], [1.0, 1.0, 1.0]);
        bad[0] = b'X';
        assert!(parse_col_bounds(&bad).is_err());
        let mut bad2 = synthetic_col("COL2", [5.0, 0.0, 0.0], [1.0, 1.0, 1.0]);
        assert!(parse_col_bounds(&bad2).is_err());
        bad2[4..8].copy_from_slice(&9999u32.to_le_bytes());
        assert!(parse_col_bounds(&bad2).is_err());
        // Every truncated prefix must fail without panicking.
        let full = synthetic_col("COL3", [-1.0, -1.0, -1.0], [1.0, 1.0, 1.0]);
        for n in 0..full.len() {
            let _ = parse_col_bounds(&full[..n]);
        }
    }
}
