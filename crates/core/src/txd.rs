//! RenderWare TXD texture dictionary parser and raster decoder.
//!
//! Extracts texture metadata and raw raster slices (one slice per mip level),
//! then decodes supported raster formats to RGBA8: DXT1/DXT3/DXT5, uncompressed
//! BGRA/RGBA/BGR/RGB and paletted PAL8/PAL4. Unknown chunks are skipped by size;
//! truncation is rejected. Unsupported formats return a typed error and never
//! produce garbage pixels.

use crate::renderware::{child_chunks, read_chunk, RwError, CHUNK_STRUCT};
use std::fmt;

pub const CHUNK_TXD_DICTIONARY: u32 = 0x16;
pub const CHUNK_TXD_TEXTURE: u32 = 0x15;
pub const CHUNK_RASTER: u32 = 0x04;
const TEXTURE_STRUCT_LEN: usize = 76;
const RASTER_HEADER_LEN: usize = 14;

/// RenderWare/GTA SA raster format codes.
/// DXT1/3/5 use the SA PC compression codes; BGRA8/BGR8 are the real SA
/// uncompressed layouts, RGBA8/RGB8 cover the generic RW 32/24-bit codes.
pub const FORMAT_DXT1: u32 = 0x0100;
pub const FORMAT_DXT3: u32 = 0x0200;
pub const FORMAT_DXT5: u32 = 0x0300;
pub const FORMAT_BGRA8: u32 = 0x0500;
pub const FORMAT_BGR8: u32 = 0x0600;
pub const FORMAT_RGB8: u32 = 0x0800;
pub const FORMAT_RGBA8: u32 = 0x0900;
/// Paletted formats (RW extension flags PAL8/PAL4 over LUM8).
/// Fixture/data convention: RGBA palette first (256*4 bytes for PAL8,
/// 16*4 bytes for PAL4), then indices (1 byte per pixel for PAL8, packed low
/// nibble first for PAL4).
pub const FORMAT_PAL8: u32 = 0x2400;
pub const FORMAT_PAL4: u32 = 0x4400;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TxdDecodeError {
    /// Format code is not supported by this decoder.
    UnsupportedFormat(u32),
    /// `expected`, `actual` data bytes for the declared dimensions.
    TruncatedData {
        expected: usize,
        actual: usize,
    },
    /// `expected`, `actual` data bytes (longer than required or bad layout).
    DataSizeMismatch {
        expected: usize,
        actual: usize,
    },
    ZeroDimensions,
    Invalid(&'static str),
}

impl fmt::Display for TxdDecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedFormat(format) => {
                write!(f, "unsupported raster format 0x{format:04x}")
            }
            Self::TruncatedData { expected, actual } => {
                write!(
                    f,
                    "raster data truncated: need {expected} bytes, got {actual}"
                )
            }
            Self::DataSizeMismatch { expected, actual } => {
                write!(
                    f,
                    "raster data size mismatch: need {expected} bytes, got {actual}"
                )
            }
            Self::ZeroDimensions => write!(f, "raster has zero width or height"),
            Self::Invalid(message) => write!(f, "invalid raster: {message}"),
        }
    }
}

impl std::error::Error for TxdDecodeError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedRaster {
    pub width: u16,
    pub height: u16,
    pub rgba: Vec<u8>,
    pub has_alpha: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedTexture {
    pub name: String,
    pub format: u32,
    pub has_alpha: bool,
    pub levels: Vec<(u8, DecodedRaster)>,
}

impl DecodedTexture {
    /// Base level (level 0 if present, otherwise the first/lowest level).
    pub fn base(&self) -> Option<&DecodedRaster> {
        self.levels
            .iter()
            .find(|(level, _)| *level == 0)
            .or_else(|| self.levels.first())
            .map(|(_, raster)| raster)
    }
}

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

/// Classifies decoded RGBA8 pixels into an alpha handling mode for the renderer:
/// `opaque` (no transparency), `cutout` (mostly binary alpha for trees/fences)
/// or `blend` (substantial mid-alpha for glass/smoke). Stage 64.
pub fn classify_alpha_mode(rgba: &[u8]) -> &'static str {
    let mut opaque = 0usize;
    let mut cut = 0usize;
    let mut blend = 0usize;
    for px in rgba.as_chunks::<4>().0 {
        let a = px[3];
        if a >= 250 {
            opaque += 1;
        } else if a <= 8 {
            cut += 1;
        } else {
            blend += 1;
        }
    }
    if cut == 0 && blend == 0 {
        return "opaque";
    }
    let total = opaque + cut + blend;
    if total > 0 && blend * 4 > total {
        "blend"
    } else {
        "cutout"
    }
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

/// Decodes every raster slice (mip level) of a texture to RGBA8, sorted by
/// mip level. Fails with a typed error on any unsupported/truncated slice.
pub fn decode_texture(texture: &TxdTexture) -> Result<DecodedTexture, TxdDecodeError> {
    if texture.raster_slices.is_empty() {
        return Err(TxdDecodeError::Invalid("texture has no raster slices"));
    }
    let mut slices: Vec<&RasterSlice> = texture.raster_slices.iter().collect();
    slices.sort_by_key(|slice| slice.level);
    let mut levels = Vec::with_capacity(slices.len());
    let mut any_alpha = texture.has_alpha;
    for slice in slices {
        let decoded = decode_raster_slice(slice)?;
        any_alpha |= decoded.has_alpha;
        levels.push((slice.level, decoded));
    }
    Ok(DecodedTexture {
        name: texture.name.clone(),
        format: texture.raster_slices[0].format,
        has_alpha: any_alpha,
        levels,
    })
}

/// Decodes a single raster slice to RGBA8 (row-major, top-left origin).
pub fn decode_raster_slice(slice: &RasterSlice) -> Result<DecodedRaster, TxdDecodeError> {
    if slice.width == 0 || slice.height == 0 {
        return Err(TxdDecodeError::ZeroDimensions);
    }
    let width = slice.width as usize;
    let height = slice.height as usize;
    let data = slice.data.as_slice();
    let rgba = match slice.format {
        FORMAT_DXT1 => decode_dxt1(data, width, height)?,
        FORMAT_DXT3 => decode_dxt3(data, width, height)?,
        FORMAT_DXT5 => decode_dxt5(data, width, height)?,
        FORMAT_BGRA8 => decode_uncompressed(data, width, height, 4, [2, 1, 0, 3])?,
        FORMAT_RGBA8 => decode_uncompressed(data, width, height, 4, [0, 1, 2, 3])?,
        FORMAT_BGR8 => decode_uncompressed(data, width, height, 3, [2, 1, 0, 255])?,
        FORMAT_RGB8 => decode_uncompressed(data, width, height, 3, [0, 1, 2, 255])?,
        FORMAT_PAL8 => decode_pal8(data, width, height)?,
        FORMAT_PAL4 => decode_pal4(data, width, height)?,
        other => return Err(TxdDecodeError::UnsupportedFormat(other)),
    };
    let has_alpha = rgba.as_chunks::<4>().0.iter().any(|px| px[3] != 255);
    Ok(DecodedRaster {
        width: slice.width,
        height: slice.height,
        rgba,
        has_alpha,
    })
}

fn check_size(data: &[u8], expected: usize) -> Result<(), TxdDecodeError> {
    if data.len() < expected {
        return Err(TxdDecodeError::TruncatedData {
            expected,
            actual: data.len(),
        });
    }
    if data.len() != expected {
        return Err(TxdDecodeError::DataSizeMismatch {
            expected,
            actual: data.len(),
        });
    }
    Ok(())
}

fn decode_uncompressed(
    data: &[u8],
    width: usize,
    height: usize,
    bytes_per_pixel: usize,
    order: [u8; 4],
) -> Result<Vec<u8>, TxdDecodeError> {
    let expected = width
        .checked_mul(height)
        .and_then(|px| px.checked_mul(bytes_per_pixel))
        .ok_or(TxdDecodeError::Invalid("dimension overflow"))?;
    check_size(data, expected)?;
    let mut out = Vec::with_capacity(width * height * 4);
    for pixel in data.chunks_exact(bytes_per_pixel) {
        for &channel in &order {
            out.push(if (channel as usize) < bytes_per_pixel {
                pixel[channel as usize]
            } else {
                channel
            });
        }
    }
    Ok(out)
}

fn rgb565(value: u16) -> [u8; 3] {
    let r = ((value >> 11) & 0x1f) as u8;
    let g = ((value >> 5) & 0x3f) as u8;
    let b = (value & 0x1f) as u8;
    [
        (r << 3) | (r >> 2),
        (g << 2) | (g >> 4),
        (b << 3) | (b >> 2),
    ]
}

fn dxt_color_palette(c0: u16, c1: u16, allow_transparent: bool) -> [[u8; 4]; 4] {
    let a = rgb565(c0);
    let b = rgb565(c1);
    let mut palette = [[0u8; 4]; 4];
    palette[0] = [a[0], a[1], a[2], 255];
    palette[1] = [b[0], b[1], b[2], 255];
    if c0 > c1 || !allow_transparent {
        for ch in 0..3 {
            palette[2][ch] = ((2 * a[ch] as u16 + b[ch] as u16) / 3) as u8;
            palette[3][ch] = ((a[ch] as u16 + 2 * b[ch] as u16) / 3) as u8;
        }
        palette[2][3] = 255;
        palette[3][3] = 255;
    } else {
        let mut mid = [0u8; 4];
        for ch in 0..3 {
            mid[ch] = ((a[ch] as u16 + b[ch] as u16) / 2) as u8;
        }
        mid[3] = 255;
        palette[2] = mid;
        palette[3] = [0, 0, 0, 0];
    }
    palette
}

fn write_block(
    out: &mut [u8],
    out_width: usize,
    out_height: usize,
    bx: usize,
    by: usize,
    palette: &[[u8; 4]; 4],
    indices: u32,
) {
    for py in 0..4 {
        let y = by * 4 + py;
        if y >= out_height {
            continue;
        }
        for px in 0..4 {
            let x = bx * 4 + px;
            if x >= out_width {
                continue;
            }
            let selector = ((indices >> (2 * (py * 4 + px))) & 3) as usize;
            let color = palette[selector];
            let offset = (y * out_width + x) * 4;
            out[offset..offset + 4].copy_from_slice(&color);
        }
    }
}

fn block_count(width: usize, height: usize) -> (usize, usize) {
    (width.div_ceil(4), height.div_ceil(4))
}

fn decode_dxt1(data: &[u8], width: usize, height: usize) -> Result<Vec<u8>, TxdDecodeError> {
    let (blocks_x, blocks_y) = block_count(width, height);
    let blocks = blocks_x
        .checked_mul(blocks_y)
        .ok_or(TxdDecodeError::Invalid("dimension overflow"))?;
    let expected = blocks
        .checked_mul(8)
        .ok_or(TxdDecodeError::Invalid("dimension overflow"))?;
    check_size(data, expected)?;
    let mut out = vec![0u8; width * height * 4];
    for by in 0..blocks_y {
        for bx in 0..blocks_x {
            let offset = (by * blocks_x + bx) * 8;
            let block = &data[offset..offset + 8];
            let c0 = u16::from_le_bytes([block[0], block[1]]);
            let c1 = u16::from_le_bytes([block[2], block[3]]);
            let palette = dxt_color_palette(c0, c1, true);
            let indices = u32::from_le_bytes([block[4], block[5], block[6], block[7]]);
            write_block(&mut out, width, height, bx, by, &palette, indices);
        }
    }
    Ok(out)
}

fn decode_dxt3(data: &[u8], width: usize, height: usize) -> Result<Vec<u8>, TxdDecodeError> {
    let (blocks_x, blocks_y) = block_count(width, height);
    let blocks = blocks_x
        .checked_mul(blocks_y)
        .ok_or(TxdDecodeError::Invalid("dimension overflow"))?;
    let expected = blocks
        .checked_mul(16)
        .ok_or(TxdDecodeError::Invalid("dimension overflow"))?;
    check_size(data, expected)?;
    let mut out = vec![0u8; width * height * 4];
    for by in 0..blocks_y {
        for bx in 0..blocks_x {
            let offset = (by * blocks_x + bx) * 16;
            let block = &data[offset..offset + 16];
            let c0 = u16::from_le_bytes([block[8], block[9]]);
            let c1 = u16::from_le_bytes([block[10], block[11]]);
            let palette = dxt_color_palette(c0, c1, false);
            let indices = u32::from_le_bytes([block[12], block[13], block[14], block[15]]);
            write_block(&mut out, width, height, bx, by, &palette, indices);
            for py in 0..4 {
                let y = by * 4 + py;
                if y >= height {
                    continue;
                }
                for px in 0..4 {
                    let x = bx * 4 + px;
                    if x >= width {
                        continue;
                    }
                    let pixel = py * 4 + px;
                    let nibble = (block[pixel / 2] >> ((pixel % 2) * 4)) & 0x0f;
                    let alpha = nibble * 17;
                    let pos = (y * width + x) * 4 + 3;
                    out[pos] = alpha;
                }
            }
        }
    }
    Ok(out)
}

fn dxt5_alpha_palette(a0: u8, a1: u8) -> [u8; 8] {
    let mut palette = [0u8; 8];
    palette[0] = a0;
    palette[1] = a1;
    if a0 > a1 {
        for (i, slot) in palette.iter_mut().enumerate().skip(2) {
            let num = (8 - i) as u16 * a0 as u16 + (i - 1) as u16 * a1 as u16;
            *slot = (num / 7) as u8;
        }
    } else {
        for (i, slot) in palette.iter_mut().enumerate().take(6).skip(2) {
            let num = (6 - i) as u16 * a0 as u16 + (i - 1) as u16 * a1 as u16;
            *slot = (num / 5) as u8;
        }
        palette[6] = 0;
        palette[7] = 255;
    }
    palette
}

fn decode_dxt5(data: &[u8], width: usize, height: usize) -> Result<Vec<u8>, TxdDecodeError> {
    let (blocks_x, blocks_y) = block_count(width, height);
    let blocks = blocks_x
        .checked_mul(blocks_y)
        .ok_or(TxdDecodeError::Invalid("dimension overflow"))?;
    let expected = blocks
        .checked_mul(16)
        .ok_or(TxdDecodeError::Invalid("dimension overflow"))?;
    check_size(data, expected)?;
    let mut out = vec![0u8; width * height * 4];
    for by in 0..blocks_y {
        for bx in 0..blocks_x {
            let offset = (by * blocks_x + bx) * 16;
            let block = &data[offset..offset + 16];
            let color_palette = dxt_color_palette(
                u16::from_le_bytes([block[8], block[9]]),
                u16::from_le_bytes([block[10], block[11]]),
                false,
            );
            let indices = u32::from_le_bytes([block[12], block[13], block[14], block[15]]);
            write_block(&mut out, width, height, bx, by, &color_palette, indices);
            let alpha_palette = dxt5_alpha_palette(block[0], block[1]);
            let mut alpha_bits = 0u64;
            for (i, &byte) in block[2..8].iter().enumerate() {
                alpha_bits |= (byte as u64) << (i * 8);
            }
            for py in 0..4 {
                let y = by * 4 + py;
                if y >= height {
                    continue;
                }
                for px in 0..4 {
                    let x = bx * 4 + px;
                    if x >= width {
                        continue;
                    }
                    let pixel = py * 4 + px;
                    let idx = ((alpha_bits >> (3 * pixel)) & 7) as usize;
                    let pos = (y * width + x) * 4 + 3;
                    out[pos] = alpha_palette[idx];
                }
            }
        }
    }
    Ok(out)
}

fn decode_pal8(data: &[u8], width: usize, height: usize) -> Result<Vec<u8>, TxdDecodeError> {
    const PALETTE_BYTES: usize = 256 * 4;
    let pixels = width
        .checked_mul(height)
        .ok_or(TxdDecodeError::Invalid("dimension overflow"))?;
    let expected = PALETTE_BYTES
        .checked_add(pixels)
        .ok_or(TxdDecodeError::Invalid("dimension overflow"))?;
    check_size(data, expected)?;
    let palette = &data[..PALETTE_BYTES];
    let indices = &data[PALETTE_BYTES..];
    let mut out = Vec::with_capacity(pixels * 4);
    for &index in indices {
        let offset = index as usize * 4;
        out.extend_from_slice(&palette[offset..offset + 4]);
    }
    Ok(out)
}

fn decode_pal4(data: &[u8], width: usize, height: usize) -> Result<Vec<u8>, TxdDecodeError> {
    const PALETTE_BYTES: usize = 16 * 4;
    let pixels = width
        .checked_mul(height)
        .ok_or(TxdDecodeError::Invalid("dimension overflow"))?;
    let packed = pixels.div_ceil(2);
    let expected = PALETTE_BYTES
        .checked_add(packed)
        .ok_or(TxdDecodeError::Invalid("dimension overflow"))?;
    check_size(data, expected)?;
    let palette = &data[..PALETTE_BYTES];
    let indices = &data[PALETTE_BYTES..];
    let mut out = Vec::with_capacity(pixels * 4);
    for pixel in 0..pixels {
        let byte = indices[pixel / 2];
        let index = if pixel % 2 == 0 {
            byte & 0x0f
        } else {
            byte >> 4
        } as usize;
        let offset = index * 4;
        out.extend_from_slice(&palette[offset..offset + 4]);
    }
    Ok(out)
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

    fn slice(format: u32, width: u16, height: u16, data: Vec<u8>) -> RasterSlice {
        RasterSlice {
            format,
            width,
            height,
            level: 0,
            depth: 32,
            data,
        }
    }

    fn px(raster: &DecodedRaster, x: usize, y: usize) -> [u8; 4] {
        let w = raster.width as usize;
        let i = (y * w + x) * 4;
        [
            raster.rgba[i],
            raster.rgba[i + 1],
            raster.rgba[i + 2],
            raster.rgba[i + 3],
        ]
    }

    fn dxt_block(c0: u16, c1: u16, selectors: [u32; 16]) -> [u8; 8] {
        let mut block = [0u8; 8];
        block[0..2].copy_from_slice(&c0.to_le_bytes());
        block[2..4].copy_from_slice(&c1.to_le_bytes());
        let mut bits = 0u32;
        for (i, sel) in selectors.iter().enumerate() {
            bits |= (*sel & 3) << (2 * i);
        }
        block[4..8].copy_from_slice(&bits.to_le_bytes());
        block
    }

    #[test]
    fn decodes_dxt1_four_color_and_transparent_modes() {
        let selectors = [0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3];
        let block = dxt_block(0xf800, 0x001f, selectors);
        let decoded = decode_raster_slice(&slice(FORMAT_DXT1, 4, 4, block.to_vec())).expect("dxt1");
        assert_eq!(px(&decoded, 0, 0), [255, 0, 0, 255]);
        assert_eq!(px(&decoded, 0, 1), [0, 0, 255, 255]);
        assert_eq!(px(&decoded, 0, 2), [170, 0, 85, 255]);
        assert_eq!(px(&decoded, 0, 3), [85, 0, 170, 255]);
        assert!(!decoded.has_alpha);

        let block = dxt_block(0x0000, 0xffff, [3; 16]);
        let decoded = decode_raster_slice(&slice(FORMAT_DXT1, 4, 4, block.to_vec())).expect("dxt1");
        assert_eq!(px(&decoded, 0, 0), [0, 0, 0, 0]);
        assert!(decoded.has_alpha);

        // Non-multiple-of-4 dimensions are clipped, never out of bounds.
        let selectors = [0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3];
        let block = dxt_block(0xf800, 0x001f, selectors);
        let decoded = decode_raster_slice(&slice(FORMAT_DXT1, 2, 3, block.to_vec())).expect("dxt1");
        assert_eq!(decoded.rgba.len(), 2 * 3 * 4);
        assert_eq!(px(&decoded, 1, 2), [0, 0, 255, 255]);
    }

    #[test]
    fn decodes_dxt3_explicit_alpha_always_four_color() {
        let block = dxt_block(0xf800, 0x07e0, [0; 16]);
        let mut dxt3 = [0u8; 16];
        dxt3[0] = 0x21; // pixel 0 = 1 (17), pixel 1 = 2 (34), rest 0
        dxt3[8..16].copy_from_slice(&block);
        let decoded = decode_raster_slice(&slice(FORMAT_DXT3, 4, 4, dxt3.to_vec())).expect("dxt3");
        assert_eq!(px(&decoded, 0, 0), [255, 0, 0, 17]);
        assert_eq!(px(&decoded, 1, 0), [255, 0, 0, 34]);
        assert_eq!(px(&decoded, 2, 0), [255, 0, 0, 0]);
        assert!(decoded.has_alpha);

        let block = dxt_block(0x0000, 0xffff, [3; 16]);
        let mut dxt3 = [0xffu8; 16];
        dxt3[8..16].copy_from_slice(&block);
        let decoded = decode_raster_slice(&slice(FORMAT_DXT3, 4, 4, dxt3.to_vec())).expect("dxt3");
        assert_eq!(px(&decoded, 0, 0), [170, 170, 170, 255]);
    }

    #[test]
    fn decodes_dxt5_alpha_palettes_and_color() {
        // a0 > a1: 8-value alpha palette; selectors 0,1,2,7 for pixels 0..3.
        let mut alpha_bits = 0u64;
        for (i, sel) in [0u64, 1, 2, 7].iter().enumerate() {
            alpha_bits |= sel << (3 * i);
        }
        let mut dxt5 = [0u8; 16];
        dxt5[0] = 255;
        dxt5[1] = 0;
        for i in 0..6 {
            dxt5[2 + i] = ((alpha_bits >> (8 * i)) & 0xff) as u8;
        }
        let color = dxt_block(
            0xf800,
            0x001f,
            [0, 1, 2, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        );
        dxt5[8..16].copy_from_slice(&color);
        let decoded = decode_raster_slice(&slice(FORMAT_DXT5, 4, 4, dxt5.to_vec())).expect("dxt5");
        assert_eq!(px(&decoded, 0, 0), [255, 0, 0, 255]);
        assert_eq!(px(&decoded, 1, 0), [0, 0, 255, 0]);
        assert_eq!(px(&decoded, 2, 0), [170, 0, 85, 218]);
        assert_eq!(px(&decoded, 3, 0), [85, 0, 170, 36]);
        assert!(decoded.has_alpha);

        // a0 <= a1: 6-value palette plus 0 and 255.
        let mut dxt5 = [0u8; 16];
        dxt5[0] = 10;
        dxt5[1] = 20;
        let mut alpha_bits = 0u64;
        for (i, sel) in [2u64, 3, 4, 5, 6, 7].iter().enumerate() {
            alpha_bits |= sel << (3 * i);
        }
        for i in 0..6 {
            dxt5[2 + i] = ((alpha_bits >> (8 * i)) & 0xff) as u8;
        }
        let decoded = decode_raster_slice(&slice(FORMAT_DXT5, 4, 4, dxt5.to_vec())).expect("dxt5");
        let alphas: Vec<u8> = (0..4).map(|x| px(&decoded, x, 0)[3]).collect();
        assert_eq!(alphas, vec![12, 14, 16, 18]);
        let decoded2 = {
            let mut dxt5 = [0u8; 16];
            dxt5[0] = 10;
            dxt5[1] = 20;
            let alpha_bits = 6u64 | (7u64 << 3);
            for i in 0..6 {
                dxt5[2 + i] = ((alpha_bits >> (8 * i)) & 0xff) as u8;
            }
            decode_raster_slice(&slice(FORMAT_DXT5, 4, 4, dxt5.to_vec())).expect("dxt5")
        };
        assert_eq!(px(&decoded2, 0, 0)[3], 0);
        assert_eq!(px(&decoded2, 1, 0)[3], 255);
    }

    #[test]
    fn decodes_uncompressed_bgra_rgba_bgr_rgb() {
        let bgra =
            decode_raster_slice(&slice(FORMAT_BGRA8, 1, 1, vec![10, 20, 30, 40])).expect("bgra");
        assert_eq!(px(&bgra, 0, 0), [30, 20, 10, 40]);
        let rgba =
            decode_raster_slice(&slice(FORMAT_RGBA8, 1, 1, vec![10, 20, 30, 40])).expect("rgba");
        assert_eq!(px(&rgba, 0, 0), [10, 20, 30, 40]);
        let bgr = decode_raster_slice(&slice(FORMAT_BGR8, 1, 1, vec![10, 20, 30])).expect("bgr");
        assert_eq!(px(&bgr, 0, 0), [30, 20, 10, 255]);
        let rgb = decode_raster_slice(&slice(FORMAT_RGB8, 1, 1, vec![10, 20, 30])).expect("rgb");
        assert_eq!(px(&rgb, 0, 0), [10, 20, 30, 255]);
    }

    #[test]
    fn decodes_pal8_and_pal4() {
        let mut pal8 = vec![0u8; 256 * 4];
        pal8[0..4].copy_from_slice(&[1, 2, 3, 4]);
        pal8[5 * 4..5 * 4 + 4].copy_from_slice(&[9, 8, 7, 6]);
        pal8.extend_from_slice(&[0, 5]);
        let decoded = decode_raster_slice(&slice(FORMAT_PAL8, 2, 1, pal8)).expect("pal8");
        assert_eq!(px(&decoded, 0, 0), [1, 2, 3, 4]);
        assert_eq!(px(&decoded, 1, 0), [9, 8, 7, 6]);
        assert!(decoded.has_alpha);

        let mut pal4 = vec![0u8; 16 * 4];
        pal4[0..4].copy_from_slice(&[11, 22, 33, 255]);
        pal4[4..8].copy_from_slice(&[44, 55, 66, 128]);
        pal4[8..12].copy_from_slice(&[77, 88, 99, 0]);
        pal4.extend_from_slice(&[0x10, 0x02]); // indices 0,1,2
        let decoded = decode_raster_slice(&slice(FORMAT_PAL4, 3, 1, pal4)).expect("pal4");
        assert_eq!(px(&decoded, 0, 0), [11, 22, 33, 255]);
        assert_eq!(px(&decoded, 1, 0), [44, 55, 66, 128]);
        assert_eq!(px(&decoded, 2, 0), [77, 88, 99, 0]);
    }

    #[test]
    fn classifies_alpha_modes() {
        let opaque = [255u8; 16];
        assert_eq!(classify_alpha_mode(&opaque), "opaque");
        let mut cutout = opaque;
        cutout[3] = 0;
        cutout[7] = 0;
        assert_eq!(classify_alpha_mode(&cutout), "cutout");
        let mut blend = opaque;
        for i in 0..4 {
            blend[i * 4 + 3] = 128;
        }
        assert_eq!(classify_alpha_mode(&blend), "blend");
        // Empty input never panics.
        assert_eq!(classify_alpha_mode(&[]), "opaque");
    }

    #[test]
    fn decodes_all_mip_levels_sorted_and_preserves_alpha() {
        let mut texture = TxdTexture {
            name: "fixture".into(),
            has_alpha: false,
            ..TxdTexture::default()
        };
        let mut level1 = slice(FORMAT_RGBA8, 1, 1, vec![1, 2, 3, 4]);
        level1.level = 1;
        let mut level0 = slice(
            FORMAT_RGBA8,
            2,
            2,
            vec![
                10, 20, 30, 40, 10, 20, 30, 40, 10, 20, 30, 40, 10, 20, 30, 40,
            ],
        );
        level0.level = 0;
        texture.raster_slices = vec![level1, level0];
        let decoded = decode_texture(&texture).expect("decode");
        assert_eq!(decoded.levels.len(), 2);
        assert_eq!(decoded.levels[0].0, 0);
        assert_eq!(decoded.levels[1].0, 1);
        assert_eq!(decoded.base().expect("base").width, 2);
        assert!(decoded.has_alpha);
    }

    #[test]
    fn rejects_unsupported_truncated_and_hostile_rasters() {
        let bad = decode_raster_slice(&slice(0x7777, 1, 1, vec![0; 4]));
        assert_eq!(bad, Err(TxdDecodeError::UnsupportedFormat(0x7777)));
        let zero = decode_raster_slice(&slice(FORMAT_RGBA8, 0, 1, vec![]));
        assert_eq!(zero, Err(TxdDecodeError::ZeroDimensions));

        let fixtures: Vec<RasterSlice> = vec![
            slice(
                FORMAT_DXT1,
                4,
                4,
                dxt_block(0xf800, 0x001f, [0; 16]).to_vec(),
            ),
            slice(FORMAT_DXT3, 4, 4, vec![0; 16]),
            slice(FORMAT_DXT5, 4, 4, vec![0; 16]),
            slice(FORMAT_BGRA8, 2, 2, vec![0; 16]),
            slice(FORMAT_RGBA8, 2, 2, vec![0; 16]),
            slice(FORMAT_BGR8, 2, 2, vec![0; 12]),
            slice(FORMAT_RGB8, 2, 2, vec![0; 12]),
            slice(FORMAT_PAL8, 1, 1, vec![0; 256 * 4 + 1]),
            slice(FORMAT_PAL4, 1, 1, vec![0; 16 * 4 + 1]),
        ];
        for fixture in fixtures {
            for cut in 0..fixture.data.len() {
                let mut truncated = fixture.clone();
                truncated.data.truncate(cut);
                assert!(
                    matches!(
                        decode_raster_slice(&truncated),
                        Err(TxdDecodeError::TruncatedData { .. })
                    ),
                    "format 0x{:x} cut {cut}",
                    fixture.format
                );
            }
            let mut oversized = fixture.clone();
            oversized.data.push(0);
            assert!(
                matches!(
                    decode_raster_slice(&oversized),
                    Err(TxdDecodeError::DataSizeMismatch { .. })
                ),
                "format 0x{:x} oversized",
                fixture.format
            );
        }
    }

    proptest::proptest! {
        #![proptest_config(proptest::prelude::ProptestConfig::with_cases(64))]
        #[test]
        fn hostile_raster_bytes_never_panic(
            format in proptest::prelude::prop::sample::select(vec![
                FORMAT_DXT1, FORMAT_DXT3, FORMAT_DXT5, FORMAT_BGRA8, FORMAT_RGBA8,
                FORMAT_BGR8, FORMAT_RGB8, FORMAT_PAL8, FORMAT_PAL4, 0x7777,
            ]),
            width in 0u16..=12,
            height in 0u16..=12,
            data in proptest::prelude::prop::collection::vec(proptest::prelude::any::<u8>(), 0..600),
        ) {
            let result = decode_raster_slice(&slice(format, width, height, data));
            if let Ok(decoded) = result {
                proptest::prop_assert_eq!(decoded.rgba.len(), width as usize * height as usize * 4);
                let alpha_any = decoded.rgba.as_chunks::<4>().0.iter().any(|p| p[3] != 255);
                proptest::prop_assert_eq!(decoded.has_alpha, alpha_any);
            }
        }
    }
}
