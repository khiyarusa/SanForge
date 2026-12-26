//! Map data extracted from public sources (stage 02) and embedded in the core.
//!
//! All geometry/coordinates/catalogs come from the datasets recorded in
//! `data/provenance.json`; nothing here is hand-invented map data.

use rusqlite::Connection;
use std::path::PathBuf;
use std::sync::OnceLock;

/// 512x512 uint16 little-endian heights in centimetres over [-3000, 3000].
static HEIGHTFIELD_BYTES: &[u8] = include_bytes!("../../../data/map/heightfield.bin");
static HEIGHTFIELD_META: &str = include_str!("../../../data/map/heightfield.json");
static LANDMASK_BYTES: &[u8] = include_bytes!("../../../data/map/landmask.bin");
static VECTOR_JSON: &str = include_str!("../../../data/map/vector.json");
static PLACEMENTS_JSON: &str = include_str!("../../../data/map/placements.json");
static PROVENANCE_JSON: &str = include_str!("../../../data/provenance.json");
static CATALOG_SQLITE: &[u8] = include_bytes!("../../../data/catalogs.sqlite");

pub const HF_SIZE: usize = 512;
pub const HF_MIN: f32 = -3000.0;
pub const HF_MAX: f32 = 3000.0;
pub const LANDMASK_SIZE: usize = 256;
/// Must match the palette order in `src/lib/map/geometry.ts`.
pub const LANDUSE_MASK_SIZE: usize = 256;
pub const LANDUSE_ORDER: [&str; 6] = [
    "sand",
    "forest",
    "grass",
    "residential",
    "industrial",
    "farm",
];

#[derive(serde::Deserialize)]
struct LandusePlacement {
    kind: String,
    pts: Vec<[f64; 2]>,
}

#[derive(serde::Deserialize)]
struct PlacementsLanduse {
    #[serde(default)]
    landuse: Vec<LandusePlacement>,
}

fn point_in_poly(x: f64, y: f64, pts: &[[f64; 2]]) -> bool {
    if pts.len() < 3 {
        return false;
    }
    let mut inside = false;
    let mut j = pts.len() - 1;
    for i in 0..pts.len() {
        let (xi, yi) = (pts[i][0], pts[i][1]);
        let (xj, yj) = (pts[j][0], pts[j][1]);
        let crosses = (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi;
        if crosses {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// Rasterizes the real mapped OSAM landuse polygons (CC-BY-SA-3.0, from
/// `data/map/placements.json`) into a 256x256 tint grid. This used to run in
/// the webview with Canvas2D; stage 67 moved it into the Rust core.
pub fn rasterize_landuse_mask() -> Vec<u8> {
    let mut cells = vec![0u8; LANDUSE_MASK_SIZE * LANDUSE_MASK_SIZE];
    let parsed: PlacementsLanduse = match serde_json::from_str(PLACEMENTS_JSON) {
        Ok(p) => p,
        Err(_) => return cells,
    };
    for area in &parsed.landuse {
        let Some(idx) = LANDUSE_ORDER.iter().position(|k| *k == area.kind) else {
            continue;
        };
        if area.pts.len() < 3 {
            continue;
        }
        let mut min_x = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_y = f64::NEG_INFINITY;
        for p in &area.pts {
            min_x = min_x.min(p[0]);
            max_x = max_x.max(p[0]);
            min_y = min_y.min(p[1]);
            max_y = max_y.max(p[1]);
        }
        let to_cell = |v: f64| ((v + 3000.0) / 6000.0) * LANDUSE_MASK_SIZE as f64;
        let ix0 = to_cell(min_x).floor().max(0.0) as usize;
        let ix1 = (to_cell(max_x).ceil() as usize).min(LANDUSE_MASK_SIZE - 1);
        // Canvas y axis goes top-down: py = ((3000 - y) / 6000) * size.
        let iy_of = |y: f64| ((3000.0 - y) / 6000.0) * LANDUSE_MASK_SIZE as f64;
        let iy0 = iy_of(max_y).floor().max(0.0) as usize;
        let iy1 = (iy_of(min_y).ceil() as usize).min(LANDUSE_MASK_SIZE - 1);
        for iy in iy0..=iy1.min(LANDUSE_MASK_SIZE - 1) {
            let world_y = 3000.0 - ((iy as f64 + 0.5) / LANDUSE_MASK_SIZE as f64) * 6000.0;
            for ix in ix0..=ix1.min(LANDUSE_MASK_SIZE - 1) {
                let world_x = ((ix as f64 + 0.5) / LANDUSE_MASK_SIZE as f64) * 6000.0 - 3000.0;
                if point_in_poly(world_x, world_y, &area.pts) {
                    cells[iy * LANDUSE_MASK_SIZE + ix] = idx as u8 + 1;
                }
            }
        }
    }
    cells
}

/// Cached landuse tint grid served at `/api/map/landuse-mask.bin`.
pub fn landuse_mask_bytes() -> &'static [u8] {
    static MASK: OnceLock<Vec<u8>> = OnceLock::new();
    MASK.get_or_init(rasterize_landuse_mask)
}

pub fn vector_json() -> &'static str {
    VECTOR_JSON
}

/// Real mapped San Andreas building footprints, trees and landuse polygons
/// extracted from OpenSanAndreasMap (CC-BY-SA-3.0) — see data/provenance.json.
pub fn placements_json() -> &'static str {
    PLACEMENTS_JSON
}

pub fn heightfield_bytes() -> &'static [u8] {
    HEIGHTFIELD_BYTES
}

pub fn heightfield_meta_json() -> &'static str {
    HEIGHTFIELD_META
}

pub fn landmask_bytes() -> &'static [u8] {
    LANDMASK_BYTES
}

/// True when the point lies on land according to the extracted coastline mask.
pub fn is_land(x: f32, y: f32) -> bool {
    if !x.is_finite()
        || !y.is_finite()
        || !(HF_MIN..=HF_MAX).contains(&x)
        || !(HF_MIN..=HF_MAX).contains(&y)
    {
        return false;
    }
    let ix = (((x - HF_MIN) / (HF_MAX - HF_MIN)) * (LANDMASK_SIZE - 1) as f32).round() as usize;
    let iy = (((y - HF_MIN) / (HF_MAX - HF_MIN)) * (LANDMASK_SIZE - 1) as f32).round() as usize;
    let ix = ix.min(LANDMASK_SIZE - 1);
    let iy = iy.min(LANDMASK_SIZE - 1);
    LANDMASK_BYTES[iy * LANDMASK_SIZE + ix] > 127
}

pub fn provenance_json() -> &'static str {
    PROVENANCE_JSON
}

fn hf_value(ix: usize, iy: usize) -> f32 {
    let off = (iy * HF_SIZE + ix) * 2;
    let cm = u16::from_le_bytes([HEIGHTFIELD_BYTES[off], HEIGHTFIELD_BYTES[off + 1]]);
    cm as f32 / 100.0
}

/// Bilinear terrain height lookup at a GTA world X/Y coordinate.
/// Returns `None` outside the locked world bounds or for non-finite input.
pub fn height_at(x: f32, y: f32) -> Option<f32> {
    if !x.is_finite()
        || !y.is_finite()
        || !(HF_MIN..=HF_MAX).contains(&x)
        || !(HF_MIN..=HF_MAX).contains(&y)
    {
        return None;
    }
    let fx = (x - HF_MIN) / (HF_MAX - HF_MIN) * (HF_SIZE - 1) as f32;
    let fy = (y - HF_MIN) / (HF_MAX - HF_MIN) * (HF_SIZE - 1) as f32;
    let x0 = (fx.floor() as usize).min(HF_SIZE - 1);
    let y0 = (fy.floor() as usize).min(HF_SIZE - 1);
    let x1 = (x0 + 1).min(HF_SIZE - 1);
    let y1 = (y0 + 1).min(HF_SIZE - 1);
    let tx = fx - x0 as f32;
    let ty = fy - y0 as f32;
    let h00 = hf_value(x0, y0);
    let h10 = hf_value(x1, y0);
    let h01 = hf_value(x0, y1);
    let h11 = hf_value(x1, y1);
    let top = h00 + (h10 - h00) * tx;
    let bottom = h01 + (h11 - h01) * tx;
    Some(top + (bottom - top) * ty)
}

/// Highest point in the heightfield (used for the Mount Chiliad landmark).
pub fn highest_point() -> (f32, f32, f32) {
    let mut best = (-1.0f32, 0.0f32, 0.0f32, 0.0f32);
    for iy in 0..HF_SIZE {
        let y = HF_MIN + iy as f32 * (HF_MAX - HF_MIN) / (HF_SIZE - 1) as f32;
        for ix in 0..HF_SIZE {
            let x = HF_MIN + ix as f32 * (HF_MAX - HF_MIN) / (HF_SIZE - 1) as f32;
            let h = hf_value(ix, iy);
            if h > best.0 {
                best = (h, x, y, h);
            }
        }
    }
    (best.1, best.2, best.3)
}

fn catalog_path() -> Result<&'static PathBuf, String> {
    static PATH: OnceLock<Result<PathBuf, String>> = OnceLock::new();
    let res = PATH.get_or_init(|| {
        // Prefer repo/app data dir if present; otherwise materialize the embedded
        // SQLite database once into the temp dir.
        for candidate in [
            PathBuf::from("data/catalogs.sqlite"),
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/catalogs.sqlite"),
        ] {
            if candidate.is_file() {
                return Ok(candidate);
            }
        }
        let dir = std::env::temp_dir();
        let path = dir.join(format!(
            "sanforge-catalogs-{}.sqlite",
            env!("CARGO_PKG_VERSION")
        ));
        let needs_write = match std::fs::metadata(&path) {
            Ok(m) => m.len() as usize != CATALOG_SQLITE.len(),
            Err(_) => true,
        };
        if needs_write {
            let tmp = path.with_extension("sqlite.tmp");
            std::fs::write(&tmp, CATALOG_SQLITE)
                .map_err(|e| format!("نوشتن فهرست‌ها در پوشهٔ موقت نشد: {e}"))?;
            std::fs::rename(&tmp, &path)
                .map_err(|e| format!("نوشتن فهرست‌ها در پوشهٔ موقت نشد: {e}"))?;
        }
        Ok(path)
    });
    match res {
        Ok(p) => Ok(p),
        Err(e) => Err(e.clone()),
    }
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct CatalogCounts {
    pub objects: i64,
    pub vehicles: i64,
    pub skins: i64,
    pub interiors: i64,
    pub places: i64,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct SearchHit {
    pub kind: String,
    pub id: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub length: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub x: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub y: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub z: Option<f64>,
}

pub struct Catalog {
    conn: Connection,
}

/// Expands common Persian search words into English catalog terms / kinds so
/// search-to-place works in both Persian and English (names stay factual).
fn expand_query(query: &str, kind: &str) -> (String, String) {
    let mut kind_out = kind.trim().to_string();
    let q = query.trim().to_lowercase();
    let aliases: &[(&str, &str, &str)] = &[
        ("ماشین", "vehicle", ""),
        ("خودرو", "vehicle", ""),
        ("ماشین‌ها", "vehicle", ""),
        ("آبجکت", "object", ""),
        ("شیء", "object", ""),
        ("درخت", "object", "tree"),
        ("درخت‌ها", "object", "tree"),
        ("دیوار", "object", "wall"),
        ("خانه", "object", "house"),
        ("چراغ", "object", "light"),
        ("نور", "object", "light"),
        ("ستون", "object", "pole"),
        ("نیمکت", "object", "bench"),
        ("نرده", "object", "fence"),
        ("فنس", "object", "fence"),
        ("سنگ", "object", "rock"),
        ("پلیس", "vehicle", "police"),
        ("آمبولانس", "vehicle", "ambulance"),
        ("تاکسی", "vehicle", "taxi"),
        ("اتوبوس", "vehicle", "bus"),
        ("موتور", "vehicle", "Bikes"),
        ("هلیکوپتر", "vehicle", "Helicopters"),
        ("قایق", "vehicle", "Boats"),
        ("کامیون", "vehicle", "truck"),
        ("اسکین", "skin", ""),
        ("مکان", "place", ""),
    ];
    for (fa, k, en) in aliases {
        if q.contains(fa) {
            if kind_out.is_empty() || kind_out == "all" {
                kind_out = (*k).to_string();
            }
            return ((*en).to_string(), kind_out);
        }
    }
    (query.trim().to_string(), kind_out)
}

impl Catalog {
    pub fn open() -> Result<Self, String> {
        let path = catalog_path()?;
        let conn = Connection::open(path).map_err(|e| format!("باز کردن فهرست‌ها نشد: {e}"))?;
        Ok(Self { conn })
    }

    pub fn counts(&self) -> Result<CatalogCounts, String> {
        let one = |table: &str| -> Result<i64, String> {
            self.conn
                .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0))
                .map_err(|e| format!("شمارش {table} نشد: {e}"))
        };
        Ok(CatalogCounts {
            objects: one("objects")?,
            vehicles: one("vehicles")?,
            skins: one("skins")?,
            interiors: one("interiors")?,
            places: one("places")?,
        })
    }

    /// Search objects/vehicles/skins/places by ID or name (case-insensitive
    /// substring), with Persian alias expansion (e.g. «درخت» → tree).
    pub fn search(&self, query: &str, kind: &str, limit: usize) -> Result<Vec<SearchHit>, String> {
        let (expanded, kind) = expand_query(query, kind);
        let kind = kind.as_str();
        let q = expanded.trim().to_string();
        let like = format!("%{}%", q.replace(['%', '_'], ""));
        let limit = limit.clamp(1, 200) as i64;
        let as_id = if q.is_empty() {
            None
        } else {
            q.parse::<i64>().ok()
        };
        let mut hits = Vec::new();
        if kind.is_empty() || kind == "all" || kind == "object" || kind == "objects" {
            let mut stmt = self
                .conn
                .prepare(
                    "SELECT id, name, width, length, height FROM objects
                     WHERE (?1 IS NOT NULL AND id = ?1) OR (name LIKE ?3 COLLATE NOCASE)
                     ORDER BY (id = ?1) DESC, id ASC LIMIT ?4",
                )
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map(rusqlite::params![as_id, q, like, limit], |r| {
                    Ok(SearchHit {
                        kind: "object".into(),
                        id: r.get::<_, i64>(0)?.to_string(),
                        name: r.get(1)?,
                        category: Some("آبجکت".into()),
                        width: r.get(2)?,
                        length: r.get(3)?,
                        height: r.get(4)?,
                        x: None,
                        y: None,
                        z: None,
                    })
                })
                .map_err(|e| e.to_string())?;
            for row in rows {
                hits.push(row.map_err(|e| e.to_string())?);
            }
        }
        if kind.is_empty() || kind == "all" || kind == "vehicle" || kind == "vehicles" {
            let mut stmt = self
                .conn
                .prepare(
                    "SELECT id, name, category FROM vehicles
                     WHERE (?1 IS NOT NULL AND id = ?1) OR (name LIKE ?3 COLLATE NOCASE) OR (category LIKE ?3 COLLATE NOCASE)
                     ORDER BY (id = ?1) DESC, id ASC LIMIT ?4",
                )
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map(rusqlite::params![as_id, q, like, limit], |r| {
                    Ok(SearchHit {
                        kind: "vehicle".into(),
                        id: r.get::<_, i64>(0)?.to_string(),
                        name: r.get(1)?,
                        category: r.get(2)?,
                        width: None,
                        length: None,
                        height: None,
                        x: None,
                        y: None,
                        z: None,
                    })
                })
                .map_err(|e| e.to_string())?;
            for row in rows {
                hits.push(row.map_err(|e| e.to_string())?);
            }
        }
        if kind.is_empty() || kind == "all" || kind == "skin" || kind == "skins" {
            let mut stmt = self
                .conn
                .prepare(
                    "SELECT id, name, location FROM skins
                     WHERE (?1 IS NOT NULL AND id = ?1) OR (name LIKE ?3 COLLATE NOCASE)
                     ORDER BY (id = ?1) DESC, id ASC LIMIT ?4",
                )
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map(rusqlite::params![as_id, q, like, limit], |r| {
                    Ok(SearchHit {
                        kind: "skin".into(),
                        id: r.get::<_, i64>(0)?.to_string(),
                        name: r.get(1)?,
                        category: r.get(2)?,
                        width: None,
                        length: None,
                        height: None,
                        x: None,
                        y: None,
                        z: None,
                    })
                })
                .map_err(|e| e.to_string())?;
            for row in rows {
                hits.push(row.map_err(|e| e.to_string())?);
            }
        }
        if !q.is_empty()
            && (kind.is_empty() || kind == "all" || kind == "place" || kind == "places")
        {
            let mut stmt = self
                .conn
                .prepare(
                    "SELECT id, name, category, city, x, y, z FROM places
                     WHERE name LIKE ?2 COLLATE NOCASE
                     ORDER BY name ASC LIMIT ?3",
                )
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map(rusqlite::params![q, like, limit], |r| {
                    Ok(SearchHit {
                        kind: "place".into(),
                        id: r.get(0)?,
                        name: r.get(1)?,
                        category: r.get(2)?,
                        width: None,
                        length: None,
                        height: None,
                        x: Some(r.get(4)?),
                        y: Some(r.get(5)?),
                        z: Some(r.get(6)?),
                    })
                })
                .map_err(|e| e.to_string())?;
            for row in rows {
                hits.push(row.map_err(|e| e.to_string())?);
            }
        }
        let ql = q.to_lowercase();
        hits.sort_by_key(|h| {
            let name = h.name.to_lowercase();
            if !ql.is_empty() && h.id == q {
                0
            } else if !ql.is_empty() && name == ql {
                1
            } else if !ql.is_empty() && name.starts_with(&ql) {
                2
            } else if !ql.is_empty() && name.contains(&ql) {
                3
            } else {
                4
            }
        });
        hits.truncate(limit as usize);
        Ok(hits)
    }

    /// Category browser data: curated object groups + real vehicle categories
    /// with counts and the first few preview hits (stage 11).
    pub fn categories_json(&self) -> Result<String, String> {
        let mut out: Vec<serde_json::Value> = Vec::new();
        let groups: &[(&str, &str, &str)] = &[
            ("trees", "درخت‌ها و گیاه‌ها", "tree"),
            ("walls", "دیوار و نرده", "wall"),
            ("houses", "خانه و ساختمان", "house"),
            ("lights", "چراغ و روشنایی", "light"),
            ("fences", "فنس و حصار", "fence"),
            ("benches", "نیمکت و صندلی", "bench"),
            ("rocks", "سنگ و صخره", "rock"),
        ];
        for (id, label_fa, query) in groups {
            let like = format!("%{query}%");
            let count: i64 = self
                .conn
                .query_row(
                    "SELECT COUNT(*) FROM objects WHERE name LIKE ?1 COLLATE NOCASE",
                    rusqlite::params![like],
                    |r| r.get(0),
                )
                .map_err(|e| e.to_string())?;
            if count == 0 {
                continue;
            }
            let preview = self.search(query, "object", 4)?;
            out.push(serde_json::json!({
                "id": format!("objects.{id}"),
                "label_fa": label_fa,
                "kind": "object",
                "query": query,
                "count": count,
                "preview": preview,
            }));
        }
        let mut stmt = self
            .conn
            .prepare("SELECT category, COUNT(*) FROM vehicles GROUP BY category ORDER BY COUNT(*) DESC, category ASC")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))
            .map_err(|e| e.to_string())?;
        let vehicle_cats: Vec<(String, i64)> = rows.filter_map(|r| r.ok()).collect();
        for (cat, count) in vehicle_cats {
            let mut stmt = self
                .conn
                .prepare(
                    "SELECT id, name, category FROM vehicles WHERE category = ?1 ORDER BY id ASC LIMIT 4",
                )
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map(rusqlite::params![cat], |r| {
                    Ok(SearchHit {
                        kind: "vehicle".into(),
                        id: r.get::<_, i64>(0)?.to_string(),
                        name: r.get(1)?,
                        category: Some(r.get(2)?),
                        width: None,
                        length: None,
                        height: None,
                        x: None,
                        y: None,
                        z: None,
                    })
                })
                .map_err(|e| e.to_string())?;
            let preview: Vec<SearchHit> = rows.filter_map(|r| r.ok()).collect();
            out.push(serde_json::json!({
                "id": format!("vehicles.{}", cat.to_lowercase().replace(' ', "_")),
                "label_fa": cat,
                "kind": "vehicle",
                "query": cat,
                "count": count,
                "preview": preview,
            }));
        }
        Ok(serde_json::to_string(&out).unwrap_or_else(|_| "[]".into()))
    }

    pub fn places_json(&self) -> Result<String, String> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, name, category, city, x, y, z, rot FROM places ORDER BY CASE category WHEN 'city' THEN 0 WHEN 'landmark' THEN 1 ELSE 2 END, name ASC")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok(serde_json::json!({
                    "id": r.get::<_, String>(0)?,
                    "name": r.get::<_, String>(1)?,
                    "category": r.get::<_, String>(2)?,
                    "city": r.get::<_, String>(3)?,
                    "x": r.get::<_, f64>(4)?,
                    "y": r.get::<_, f64>(5)?,
                    "z": r.get::<_, f64>(6)?,
                    "rot": r.get::<_, f64>(7)?,
                }))
            })
            .map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| e.to_string())?);
        }
        Ok(serde_json::to_string(&out).unwrap_or_else(|_| "[]".into()))
    }

    pub fn interiors_json(&self) -> Result<String, String> {
        let mut stmt = self
            .conn
            .prepare("SELECT name, interior, x, y, z, category FROM interiors ORDER BY interior ASC, name ASC")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok(serde_json::json!({
                    "name": r.get::<_, String>(0)?,
                    "interior": r.get::<_, i64>(1)?,
                    "x": r.get::<_, f64>(2)?,
                    "y": r.get::<_, f64>(3)?,
                    "z": r.get::<_, f64>(4)?,
                    "category": r.get::<_, String>(5)?,
                }))
            })
            .map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| e.to_string())?);
        }
        Ok(serde_json::to_string(&out).unwrap_or_else(|_| "[]".into()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn height_lookup_known_places_and_bounds() {
        let ls = height_at(1500.0, -1700.0).unwrap();
        assert!((8.0..20.0).contains(&ls), "LS height {ls}");
        let sf = height_at(-2000.0, 500.0).unwrap();
        assert!((25.0..45.0).contains(&sf), "SF height {sf}");
        let chiliad = height_at(-2436.4, -1614.5).unwrap();
        assert!(chiliad > 480.0, "Chiliad height {chiliad}");
        assert!(height_at(-3000.0, 3000.0).is_some());
        assert!(height_at(3000.0, -3000.0).is_some());
        assert!(height_at(3000.01, 0.0).is_none());
        assert!(height_at(0.0, -3000.01).is_none());
        assert!(height_at(f32::NAN, 0.0).is_none());
        let (_, _, peak) = highest_point();
        assert!(peak > 500.0);
    }

    #[test]
    fn catalog_counts_and_search() {
        let cat = Catalog::open().unwrap();
        let counts = cat.counts().unwrap();
        assert_eq!(counts.vehicles, 212);
        assert_eq!(counts.skins, 311);
        assert!(counts.interiors >= 100);
        assert!(counts.places >= 100);
        assert!(counts.objects > 11_000, "objects {}", counts.objects);

        let v = cat.search("infernus", "vehicle", 5).unwrap();
        assert_eq!(v[0].id, "411");
        let by_id = cat.search("411", "vehicle", 5).unwrap();
        assert!(by_id.iter().any(|h| h.name == "Infernus"));
        let objects = cat.search("tree", "object", 10).unwrap();
        assert!(!objects.is_empty());
        let persian = cat.search("درخت", "all", 10).unwrap();
        assert!(!persian.is_empty());
        assert!(persian.iter().all(|h| h.kind == "object"));
        let cars = cat.search("ماشین", "all", 10).unwrap();
        assert!(!cars.is_empty());
        assert!(cars.iter().all(|h| h.kind == "vehicle"));
        let places = cat.search("Los Santos", "place", 10).unwrap();
        assert!(places.iter().any(|p| p.name == "Los Santos"));
    }

    #[test]
    fn vector_and_provenance_are_present() {
        assert!(VECTOR_JSON.contains("road_core"));
        assert!(VECTOR_JSON.contains("land"));
        assert!(PLACEMENTS_JSON.contains("\"buildings\""));
        assert!(PLACEMENTS_JSON.contains("\"trees\""));
        let parsed: serde_json::Value = serde_json::from_str(PLACEMENTS_JSON).unwrap();
        assert_eq!(parsed["buildings"].as_array().unwrap().len(), 263);
        assert_eq!(parsed["trees"].as_array().unwrap().len(), 14);
        assert!(PROVENANCE_JSON.contains("Toliak"));
        assert!(PROVENANCE_JSON.contains("OpenSanAndreasMap"));
        assert_eq!(HEIGHTFIELD_BYTES.len(), HF_SIZE * HF_SIZE * 2);
        assert_eq!(LANDMASK_BYTES.len(), LANDMASK_SIZE * LANDMASK_SIZE);
        assert!(is_land(1500.0, -1700.0), "Los Santos is land");
        assert!(is_land(-2436.4, -1614.5), "Mount Chiliad is land");
        assert!(!is_land(-500.0, -2950.0), "southern ocean is water");
        assert!(
            !is_land(-2950.0, 2950.0),
            "north-west ocean corner is water"
        );
    }
}
