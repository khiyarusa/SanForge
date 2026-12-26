//! Minimal RenderWare 3 chunk reader and DFF (clump) parser.
//!
//! Extracts plain data: frame names, geometry vertices/normals/UVs, triangle
//! indices, and material colour + texture names. Unknown chunks are skipped by
//! declared size; truncation and bad sizes are always rejected.

pub const CHUNK_HEADER_LEN: usize = 12;
pub const CHUNK_CLUMP: u32 = 0x10;
pub const CHUNK_FRAME_LIST: u32 = 0x0E;
pub const CHUNK_GEOMETRY_LIST: u32 = 0x1A;
pub const CHUNK_GEOMETRY: u32 = 0x0F;
pub const CHUNK_STRUCT: u32 = 0x01;
pub const CHUNK_STRING: u32 = 0x02;
pub const CHUNK_FRAME: u32 = 0x03;
pub const CHUNK_TEXTURE: u32 = 0x06;
pub const CHUNK_MATERIAL: u32 = 0x07;
pub const CHUNK_MATERIAL_LIST: u32 = 0x08;
pub const GEOMETRY_FLAG_NORMALS: u32 = 0x40;
pub const GEOMETRY_FLAG_TEXCOORDS: u32 = 0x80;
/// Prelit vertex colours (BGRA8 per vertex), read after normals before UVs.
pub const GEOMETRY_FLAG_PRELIT: u32 = 0x08;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RwError {
    /// `offset`, `needed`, `available`.
    Truncated(usize, usize, usize),
    /// `offset`, chunk type, declared size.
    InvalidChunkSize(usize, u32, u32),
    /// Expected chunk type, found chunk type.
    Unexpected(u32, u32),
    Invalid(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChunkHeader {
    pub chunk_type: u32,
    pub size: u32,
    pub library_version: u32,
}

pub fn parse_chunk_header(data: &[u8]) -> Result<ChunkHeader, RwError> {
    read_chunk(data, 0).map(|(header, _)| header)
}

pub(crate) fn read_chunk(data: &[u8], offset: usize) -> Result<(ChunkHeader, &[u8]), RwError> {
    let available = data.len().saturating_sub(offset);
    if available < CHUNK_HEADER_LEN {
        return Err(RwError::Truncated(offset, CHUNK_HEADER_LEN, available));
    }
    let chunk_type = u32_at(data, offset)?;
    let size = u32_at(data, offset + 4)?;
    let library_version = u32_at(data, offset + 8)?;
    if (size as usize) < CHUNK_HEADER_LEN {
        return Err(RwError::InvalidChunkSize(offset, chunk_type, size));
    }
    let end = offset
        .checked_add(size as usize)
        .ok_or(RwError::Invalid("chunk end overflow"))?;
    if end > data.len() {
        let body = offset + CHUNK_HEADER_LEN;
        let avail = data.len().saturating_sub(body);
        return Err(RwError::Truncated(
            body,
            size as usize - CHUNK_HEADER_LEN,
            avail,
        ));
    }
    let header = ChunkHeader {
        chunk_type,
        size,
        library_version,
    };
    Ok((header, &data[offset + CHUNK_HEADER_LEN..end]))
}

fn u32_at(data: &[u8], offset: usize) -> Result<u32, RwError> {
    let end = offset.saturating_add(4);
    if end > data.len() {
        return Err(RwError::Truncated(
            offset,
            4,
            data.len().saturating_sub(offset),
        ));
    }
    let b = &data[offset..end];
    Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

pub(crate) fn child_chunks(payload: &[u8]) -> Result<Vec<(ChunkHeader, &[u8])>, RwError> {
    let mut chunks = Vec::new();
    let mut offset = 0;
    while offset < payload.len() {
        let (header, body) = read_chunk(payload, offset)?;
        chunks.push((header, body));
        offset += header.size as usize;
    }
    Ok(chunks)
}

struct Cursor<'a> {
    data: &'a [u8],
    off: usize,
}

impl<'a> Cursor<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, off: 0 }
    }

    fn left(&self) -> usize {
        self.data.len() - self.off
    }

    fn take(&mut self, len: usize) -> Result<&'a [u8], RwError> {
        if self.left() < len {
            return Err(RwError::Truncated(self.off, len, self.left()));
        }
        let start = self.off;
        self.off += len;
        Ok(&self.data[start..self.off])
    }

    fn u16(&mut self) -> Result<u16, RwError> {
        let b = self.take(2)?;
        Ok(u16::from_le_bytes([b[0], b[1]]))
    }

    fn u32(&mut self) -> Result<u32, RwError> {
        let b = self.take(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn f32s<const N: usize>(&mut self) -> Result<[f32; N], RwError> {
        let mut out = [0.0; N];
        for value in &mut out {
            *value = f32::from_bits(self.u32()?);
        }
        Ok(out)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DffModel {
    pub frames: Vec<Frame>,
    pub geometries: Vec<Geometry>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Frame {
    pub name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Geometry {
    pub flags: u32,
    pub vertices: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    /// Prelit vertex colours when `GEOMETRY_FLAG_PRELIT` is set.
    pub colors: Vec<[u8; 4]>,
    pub uvs: Vec<[f32; 2]>,
    pub triangles: Vec<Triangle>,
    pub materials: Vec<Material>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Triangle {
    pub indices: [u16; 3],
    pub material_index: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Material {
    pub color: [u8; 4],
    pub texture_name: Option<String>,
}

pub fn parse_dff(data: &[u8]) -> Result<DffModel, RwError> {
    let (header, payload) = read_chunk(data, 0)?;
    if header.chunk_type != CHUNK_CLUMP {
        return Err(RwError::Unexpected(CHUNK_CLUMP, header.chunk_type));
    }
    if header.size as usize != data.len() {
        return Err(RwError::Invalid("clump size does not match input"));
    }
    let mut frames = Vec::new();
    let mut geometries = Vec::new();
    for (child, body) in child_chunks(payload)? {
        match child.chunk_type {
            CHUNK_FRAME_LIST => frames = parse_frame_list(body)?,
            CHUNK_GEOMETRY_LIST => {
                geometries = parse_counted_list(body, CHUNK_GEOMETRY, parse_geometry)?;
            }
            _ => {}
        }
    }
    Ok(DffModel { frames, geometries })
}

fn read_cstr(bytes: &[u8]) -> Option<String> {
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    (end > 0).then(|| String::from_utf8_lossy(&bytes[..end]).into_owned())
}

fn parse_frame_list(payload: &[u8]) -> Result<Vec<Frame>, RwError> {
    let mut cursor = Cursor::new(payload);
    let count = cursor.u32()? as usize;
    let mut frames = Vec::new();
    for _ in 0..count {
        cursor.take(52)?; // 3x4 transform matrix + parent frame index
        let mut name = None;
        let rest = &cursor.data[cursor.off..];
        if rest.len() >= CHUNK_HEADER_LEN && u32_at(rest, 0)? == CHUNK_FRAME {
            let (header, body) = read_chunk(rest, 0)?;
            cursor.off += header.size as usize;
            name = read_cstr(body);
        }
        frames.push(Frame { name });
    }
    if cursor.left() != 0 {
        return Err(RwError::Invalid("trailing bytes in frame list"));
    }
    Ok(frames)
}

fn parse_counted_list<T>(
    payload: &[u8],
    item_type: u32,
    parse: fn(&[u8]) -> Result<T, RwError>,
) -> Result<Vec<T>, RwError> {
    let count = u32_at(payload, 0)? as usize;
    let mut items = Vec::new();
    for (child, body) in child_chunks(&payload[4..])? {
        if child.chunk_type == item_type {
            items.push(parse(body)?);
        }
    }
    if items.len() != count {
        return Err(RwError::Invalid("list count mismatch"));
    }
    Ok(items)
}

fn parse_geometry(payload: &[u8]) -> Result<Geometry, RwError> {
    let mut geometry = Geometry::default();
    for (child, body) in child_chunks(payload)? {
        match child.chunk_type {
            CHUNK_STRUCT => parse_geometry_struct(body, &mut geometry)?,
            CHUNK_MATERIAL_LIST => {
                geometry.materials = parse_counted_list(body, CHUNK_MATERIAL, parse_material)?;
            }
            _ => {}
        }
    }
    if !geometry.materials.is_empty()
        && geometry
            .triangles
            .iter()
            .any(|t| t.material_index as usize >= geometry.materials.len())
    {
        return Err(RwError::Invalid("triangle material index out of range"));
    }
    Ok(geometry)
}

fn parse_geometry_struct(payload: &[u8], geometry: &mut Geometry) -> Result<(), RwError> {
    let mut cursor = Cursor::new(payload);
    let flags = cursor.u32()?;
    let num_triangles = cursor.u32()? as usize;
    let num_vertices = cursor.u32()? as usize;
    if cursor.u32()? == 0 {
        return Err(RwError::Invalid("geometry has zero morph targets"));
    }
    if num_vertices > u16::MAX as usize {
        return Err(RwError::Invalid("too many vertices for u16 indices"));
    }
    geometry.flags = flags;
    geometry.vertices = read_f32_rows::<3>(&mut cursor, num_vertices)?;
    if flags & GEOMETRY_FLAG_NORMALS != 0 {
        geometry.normals = read_f32_rows::<3>(&mut cursor, num_vertices)?;
    }
    if flags & GEOMETRY_FLAG_PRELIT != 0 {
        let mut colors = Vec::with_capacity(num_vertices.min(1_000_000));
        for _ in 0..num_vertices {
            let b = cursor.take(4)?;
            colors.push([b[0], b[1], b[2], b[3]]);
        }
        geometry.colors = colors;
    }
    if flags & GEOMETRY_FLAG_TEXCOORDS != 0 {
        geometry.uvs = read_f32_rows::<2>(&mut cursor, num_vertices)?;
    }
    let mut triangles = Vec::with_capacity(num_triangles.min(1_000_000));
    for _ in 0..num_triangles {
        let a = cursor.u16()?;
        let b = cursor.u16()?;
        let c = cursor.u16()?;
        let material_index = cursor.u16()?;
        if [a, b, c]
            .iter()
            .any(|&index| index as usize >= num_vertices)
        {
            return Err(RwError::Invalid("triangle index out of range"));
        }
        triangles.push(Triangle {
            indices: [a, b, c],
            material_index,
        });
    }
    geometry.triangles = triangles;
    if cursor.left() != 0 {
        return Err(RwError::Invalid("trailing bytes in geometry struct"));
    }
    Ok(())
}

fn read_f32_rows<const N: usize>(
    cursor: &mut Cursor<'_>,
    count: usize,
) -> Result<Vec<[f32; N]>, RwError> {
    let mut values = Vec::with_capacity(count.min(1_000_000));
    for _ in 0..count {
        values.push(cursor.f32s::<N>()?);
    }
    Ok(values)
}

fn parse_material(payload: &[u8]) -> Result<Material, RwError> {
    let mut color = [0u8; 4];
    let mut texture_name = None;
    for (child, body) in child_chunks(payload)? {
        match child.chunk_type {
            CHUNK_STRUCT => {
                let mut cursor = Cursor::new(body);
                cursor.take(12)?; // ambient, specular, diffuse
                color.copy_from_slice(cursor.take(4)?);
                cursor.u32()?; // textured flag
            }
            CHUNK_TEXTURE if texture_name.is_none() => {
                for (tex_child, tex_body) in child_chunks(body)? {
                    if tex_child.chunk_type == CHUNK_STRING && texture_name.is_none() {
                        texture_name = read_cstr(tex_body);
                    }
                }
            }
            _ => {}
        }
    }
    Ok(Material {
        color,
        texture_name,
    })
}

#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;

    fn chunk(kind: u32, payload: &[u8]) -> Vec<u8> {
        let mut out = kind.to_le_bytes().to_vec();
        out.extend(((CHUNK_HEADER_LEN + payload.len()) as u32).to_le_bytes());
        out.extend(0x36003u32.to_le_bytes());
        out.extend(payload);
        out
    }

    fn f32s(out: &mut Vec<u8>, values: &[f32]) {
        values.iter().for_each(|v| out.extend(v.to_le_bytes()));
    }

    fn synthetic_dff() -> Vec<u8> {
        let flags = GEOMETRY_FLAG_NORMALS | GEOMETRY_FLAG_TEXCOORDS;
        let mut gs = Vec::new();
        [flags, 1, 3, 1].iter().for_each(|v| gs.extend(v.to_le_bytes()));
        f32s(&mut gs, &[0., 0., 0., 1., 0., 0., 0., 1., 0.]);
        f32s(&mut gs, &[0., 0., 1., 0., 0., 1., 0., 0., 1.]);
        f32s(&mut gs, &[0., 0., 1., 0., 0., 1.]);
        [0u16, 1, 2, 0].iter().for_each(|v| gs.extend(v.to_le_bytes()));
        let mut ms = Vec::new();
        f32s(&mut ms, &[0.2, 0.3, 0.4]);
        ms.extend([10, 20, 30, 255]);
        ms.extend(0xFFFF_FFFFu32.to_le_bytes());
        let tex = chunk(CHUNK_TEXTURE, &chunk(CHUNK_STRING, b"test.png\0"));
        let mat = chunk(CHUNK_MATERIAL, &[chunk(CHUNK_STRUCT, &ms), tex].concat());
        let mut ml = 1u32.to_le_bytes().to_vec();
        ml.extend(mat);
        let mut geom = chunk(CHUNK_STRUCT, &gs);
        geom.extend(chunk(CHUNK_MATERIAL_LIST, &ml));
        let mut gl = 1u32.to_le_bytes().to_vec();
        gl.extend(chunk(CHUNK_GEOMETRY, &geom));
        let mut frames = 1u32.to_le_bytes().to_vec();
        f32s(&mut frames, &[1., 0., 0., 0., 1., 0., 0., 0., 1., 0., 0., 0.]);
        frames.extend(0xFFFF_FFFFu32.to_le_bytes());
        frames.extend(chunk(CHUNK_FRAME, b"root\0"));
        let mut clump = chunk(CHUNK_FRAME_LIST, &frames);
        clump.extend(chunk(0xDEAD_BEEF, &[1, 2, 3, 4]));
        clump.extend(chunk(CHUNK_GEOMETRY_LIST, &gl));
        chunk(CHUNK_CLUMP, &clump)
    }

    #[test]
    fn parses_one_triangle_dff() {
        let dff = synthetic_dff();
        let header = parse_chunk_header(&dff).expect("header");
        assert_eq!((header.chunk_type, header.size as usize), (CHUNK_CLUMP, dff.len()));
        assert_eq!(header.library_version, 0x36003);
        let model = parse_dff(&dff).expect("dff");
        assert_eq!(model.frames.len(), 1);
        assert_eq!(model.frames[0].name.as_deref(), Some("root"));
        let g = &model.geometries[0];
        assert_eq!((g.vertices.len(), g.normals.len(), g.uvs.len()), (3, 3, 3));
        assert_eq!(g.triangles, vec![Triangle { indices: [0, 1, 2], material_index: 0 }]);
        assert_eq!(g.materials[0].color, [10, 20, 30, 255]);
        assert_eq!(g.materials[0].texture_name.as_deref(), Some("test.png"));
    }

    #[test]
    fn rejects_truncated_dff() {
        let dff = synthetic_dff();
        for cut in [1, 5, 12, dff.len() / 2] {
            assert!(parse_dff(&dff[..dff.len() - cut]).is_err(), "cut {cut}");
        }
        assert!(parse_chunk_header(&dff[..8]).is_err());
    }

    #[test]
    fn parses_multi_material_and_prelit_colors() {
        // 4 vertices, 2 triangles with material index 0 and 1, prelit BGRA colors.
        let flags = GEOMETRY_FLAG_NORMALS | GEOMETRY_FLAG_TEXCOORDS | GEOMETRY_FLAG_PRELIT;
        let mut gs = Vec::new();
        [flags, 2, 4, 1].iter().for_each(|v| gs.extend(v.to_le_bytes()));
        f32s(&mut gs, &[0., 0., 0., 1., 0., 0., 1., 1., 0., 0., 1., 0.]);
        f32s(&mut gs, &[0., 0., 1., 0., 0., 1., 0., 0., 1., 0., 0., 1.]);
        gs.extend([10, 20, 30, 255, 40, 50, 60, 255, 70, 80, 90, 255, 100, 110, 120, 255]);
        f32s(&mut gs, &[0., 0., 1., 0., 1., 1., 0., 1.]);
        [0u16, 1, 2, 0, 0, 2, 3, 1]
            .iter()
            .for_each(|v| gs.extend(v.to_le_bytes()));
        let mat = |name: &[u8], color: [u8; 4]| {
            let mut ms = Vec::new();
            f32s(&mut ms, &[0.2, 0.2, 0.2]);
            ms.extend(color);
            ms.extend(0xFFFF_FFFFu32.to_le_bytes());
            let tex = chunk(CHUNK_TEXTURE, &chunk(CHUNK_STRING, &[name, &[0]].concat()));
            chunk(CHUNK_MATERIAL, &[chunk(CHUNK_STRUCT, &ms), tex].concat())
        };
        let mut ml = 2u32.to_le_bytes().to_vec();
        ml.extend(mat(b"wall", [10, 20, 30, 255]));
        ml.extend(mat(b"sign", [200, 210, 220, 255]));
        let mut geom = chunk(CHUNK_STRUCT, &gs);
        geom.extend(chunk(CHUNK_MATERIAL_LIST, &ml));
        let mut gl = 1u32.to_le_bytes().to_vec();
        gl.extend(chunk(CHUNK_GEOMETRY, &geom));
        let mut frames = 1u32.to_le_bytes().to_vec();
        f32s(&mut frames, &[1., 0., 0., 0., 1., 0., 0., 0., 1., 0., 0., 0.]);
        frames.extend(0xFFFF_FFFFu32.to_le_bytes());
        frames.extend(chunk(CHUNK_FRAME, b"multi\0"));
        let mut clump = chunk(CHUNK_FRAME_LIST, &frames);
        clump.extend(chunk(CHUNK_GEOMETRY_LIST, &gl));
        let dff = chunk(CHUNK_CLUMP, &clump);
        let model = parse_dff(&dff).expect("multi-material dff");
        let g = &model.geometries[0];
        assert_eq!(g.materials.len(), 2);
        assert_eq!(g.materials[0].texture_name.as_deref(), Some("wall"));
        assert_eq!(g.materials[1].texture_name.as_deref(), Some("sign"));
        assert_eq!(g.colors.len(), 4);
        assert_eq!(g.colors[1], [40, 50, 60, 255]);
        assert_eq!(g.triangles[1].material_index, 1);
        // Out-of-range material index must be rejected.
        let mut bad = gs.clone();
        let last = bad.len() - 2;
        bad[last..last + 2].copy_from_slice(&9u16.to_le_bytes());
        let mut geom_bad = chunk(CHUNK_STRUCT, &bad);
        geom_bad.extend(chunk(CHUNK_MATERIAL_LIST, &ml));
        let mut gl_bad = 1u32.to_le_bytes().to_vec();
        gl_bad.extend(chunk(CHUNK_GEOMETRY, &geom_bad));
        let mut clump_bad = chunk(CHUNK_FRAME_LIST, &frames);
        clump_bad.extend(chunk(CHUNK_GEOMETRY_LIST, &gl_bad));
        let bad_dff = chunk(CHUNK_CLUMP, &clump_bad);
        assert!(matches!(parse_dff(&bad_dff), Err(RwError::Invalid(_))));
    }

    #[test]
    fn rejects_bad_sizes_and_trailing_bytes() {
        let mut dff = synthetic_dff();
        dff[4..8].copy_from_slice(&4u32.to_le_bytes());
        assert!(matches!(parse_dff(&dff), Err(RwError::InvalidChunkSize(..))));
        let mut dff = synthetic_dff();
        dff.push(0);
        assert!(parse_dff(&dff).is_err());
    }
}
