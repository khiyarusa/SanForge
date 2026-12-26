//! RenderWare TXD texture dictionary parser.
//!
//! Extracts texture metadata and raw raster slices (one slice per mip level).
//! Unknown chunks are skipped by size; truncation is rejected.

use crate::renderware::{child_chunks, read_chunk, RwError, CHUNK_STRUCT};

pub const CHUNK_TXD_DICTIONARY: u32 = 0x16;
pub const CHUNK_TXD_TEXTURE: u32 = 0x15;
pub const CHUNK_RASTER: u32 = 0x04;
const TEXTURE_STRUCT_LEN: usize = 76;
const RASTER_HEADER_LEN: usize = 14;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TxdDictionary {
    pub device_id: u16,
    pub textures: Vec<TxdTexture>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TxdTexture {
    pub name: String,
    pub mask_name: Option<String>,
    pub version: u32,
    pub filter_flags: u32,
    pub wrap_u: u8,
    pub wrap_v: u8,
    pub filter_mode: u8,
    pub has_alpha: bool,
    pub raster_slices: Vec<RasterSlice>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RasterSlice {
    pub format: u32,
    pub width: u16,
    pub height: u16,
    pub level: u8,
    pub depth: u8,
    pub data: Vec<u8>,
}

pub fn parse_txd(data: &[u8]) -> Result<TxdDictionary, RwError> {
    let (header, payload) = read_chunk(data, 0)?;
    if header.chunk_type != CHUNK_TXD_DICTIONARY {
        return Err(RwError::Unexpected(CHUNK_TXD_DICTIONARY, header.chunk_type));
    }
    if header.size as usize != data.len() {
        return Err(RwError::Invalid("dictionary size does not match input"));
    }
    let mut device_id = 0;
    let mut declared_count = None;
    let mut textures = Vec::new();
    for (child, body) in child_chunks(payload)? {
        match child.chunk_type {
            CHUNK_STRUCT => {
                if body.len() < 4 {
                    return Err(RwError::Truncated(0, 4, body.len()));
                }
                declared_count = Some(u16::from_le_bytes([body[0], body[1]]));
                device_id = u16::from_le_bytes([body[2], body[3]]);
            }
            CHUNK_TXD_TEXTURE => textures.push(parse_texture(body)?),
            _ => {}
        }
    }
    let count = declared_count.ok_or(RwError::Invalid("missing dictionary struct"))?;
    if textures.len() != count as usize {
        return Err(RwError::Invalid("texture count mismatch"));
    }
    Ok(TxdDictionary {
        device_id,
        textures,
    })
}

fn parse_texture(payload: &[u8]) -> Result<TxdTexture, RwError> {
    let mut texture = TxdTexture::default();
    let mut has_struct = false;
    for (child, body) in child_chunks(payload)? {
        match child.chunk_type {
            CHUNK_STRUCT => {
                parse_texture_struct(body, &mut texture)?;
                has_struct = true;
            }
            CHUNK_RASTER => texture.raster_slices.push(parse_raster_slice(body)?),
            _ => {}
        }
    }
    if !has_struct {
        return Err(RwError::Invalid("missing texture struct"));
    }
    Ok(texture)
}

fn parse_texture_struct(body: &[u8], texture: &mut TxdTexture) -> Result<(), RwError> {
    if body.len() < TEXTURE_STRUCT_LEN {
        return Err(RwError::Truncated(0, TEXTURE_STRUCT_LEN, body.len()));
    }
    texture.version = u32_at(body, 0);
    texture.filter_flags = u32_at(body, 4);
    texture.wrap_u = body[8];
    texture.wrap_v = body[9];
    texture.filter_mode = body[10];
    texture.has_alpha = body[11] & 1 != 0;
    texture.name = fixed_string(&body[12..44]);
    let mask = fixed_string(&body[44..76]);
    texture.mask_name = (!mask.is_empty()).then_some(mask);
    Ok(())
}

fn parse_raster_slice(body: &[u8]) -> Result<RasterSlice, RwError> {
    if body.len() < RASTER_HEADER_LEN {
        return Err(RwError::Truncated(0, RASTER_HEADER_LEN, body.len()));
    }
    let data_len = u32_at(body, 10) as usize;
    let end = RASTER_HEADER_LEN
        .checked_add(data_len)
        .ok_or(RwError::Invalid("raster length overflow"))?;
    if end > body.len() {
        return Err(RwError::Truncated(
            RASTER_HEADER_LEN,
            data_len,
            body.len() - RASTER_HEADER_LEN,
        ));
    }
    if end != body.len() {
        return Err(RwError::Invalid("trailing bytes in raster slice"));
    }
    Ok(RasterSlice {
        format: u32_at(body, 0),
        width: u16::from_le_bytes([body[4], body[5]]),
        height: u16::from_le_bytes([body[6], body[7]]),
        level: body[8],
        depth: body[9],
        data: body[RASTER_HEADER_LEN..end].to_vec(),
    })
}

fn u32_at(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ])
}

fn fixed_string(bytes: &[u8]) -> String {
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    String::from_utf8_lossy(&bytes[..end]).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::renderware::CHUNK_HEADER_LEN;

    fn chunk(kind: u32, payload: &[u8]) -> Vec<u8> {
        let mut out = kind.to_le_bytes().to_vec();
        out.extend(((CHUNK_HEADER_LEN + payload.len()) as u32).to_le_bytes());
        out.extend(0x36003u32.to_le_bytes());
        out.extend(payload);
        out
    }

    fn raster(level: u8, depth: u8, width: u16, height: u16, format: u32, data: &[u8]) -> Vec<u8> {
        let mut body = Vec::new();
        body.extend(format.to_le_bytes());
        body.extend(width.to_le_bytes());
        body.extend(height.to_le_bytes());
        body.extend([level, depth]);
        body.extend((data.len() as u32).to_le_bytes());
        body.extend(data);
        chunk(CHUNK_RASTER, &body)
    }

    fn synthetic_txd() -> Vec<u8> {
        let mut meta = vec![0u8; TEXTURE_STRUCT_LEN];
        meta[0..4].copy_from_slice(&7u32.to_le_bytes());
        meta[4..8].copy_from_slice(&0x42u32.to_le_bytes());
        meta[8..12].copy_from_slice(&[1, 2, 3, 1]);
        meta[12..20].copy_from_slice(b"road.txd");
        meta[44..49].copy_from_slice(b"mask\0");

        let mut texture_body = chunk(CHUNK_STRUCT, &meta);
        texture_body.extend(chunk(0xBEEF, &[9, 9]));
        texture_body.extend(raster(0, 32, 2, 2, 0x1234, &[1, 2, 3, 4]));
        texture_body.extend(raster(1, 32, 1, 1, 0x1234, &[5, 6, 7, 8]));
        let texture = chunk(CHUNK_TXD_TEXTURE, &texture_body);

        let mut dict_body = chunk(CHUNK_STRUCT, &[1, 0, 0, 0]); // count = 1, device id = 0
        dict_body.extend(chunk(0xCAFE, &[7]));
        dict_body.extend(texture);
        chunk(CHUNK_TXD_DICTIONARY, &dict_body)
    }

    #[test]
    fn parses_metadata_and_raster_slices() {
        let txd = parse_txd(&synthetic_txd()).expect("txd");
        assert_eq!(txd.device_id, 0);
        assert_eq!(txd.textures.len(), 1);
        let tex = &txd.textures[0];
        assert_eq!(tex.name, "road.txd");
        assert_eq!(tex.mask_name.as_deref(), Some("mask"));
        assert_eq!((tex.version, tex.filter_flags), (7, 0x42));
        assert_eq!(
            (tex.wrap_u, tex.wrap_v, tex.filter_mode, tex.has_alpha),
            (1, 2, 3, true)
        );
        assert_eq!(tex.raster_slices.len(), 2);
        let base = &tex.raster_slices[0];
        assert_eq!(
            (base.format, base.width, base.height, base.level, base.depth),
            (0x1234, 2, 2, 0, 32)
        );
        assert_eq!(base.data, vec![1, 2, 3, 4]);
        let mip = &tex.raster_slices[1];
        assert_eq!((mip.level, mip.width, mip.height), (1, 1, 1));
        assert_eq!(mip.data, vec![5, 6, 7, 8]);
    }

    #[test]
    fn rejects_truncated_or_inconsistent_txd() {
        let txd = synthetic_txd();
        for cut in [1, 5, 12, 30, txd.len() / 2] {
            assert!(parse_txd(&txd[..txd.len() - cut]).is_err(), "cut {cut}");
        }
        let mut wrong_count = txd.clone();
        wrong_count[24] = 2; // dictionary struct texture count
        assert!(parse_txd(&wrong_count).is_err());
        let mut bad_size = txd;
        bad_size[4..8].copy_from_slice(&4u32.to_le_bytes());
        assert!(matches!(
            parse_txd(&bad_size),
            Err(RwError::InvalidChunkSize(..))
        ));
    }
}
