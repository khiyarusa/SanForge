# 03 — San Andreas map data: legal extraction

## The rule

**Owner directive (Amin, 2026-12-25, locked): the game map is NOT invented
or hand-authored by the building agent (DeepSeek).** San Andreas map data and
coordinates must be **downloaded and extracted from open-source gamemodes and
public open sources**. The builder downloads those sources, extracts the
factual data (coordinates, placements, catalogs), and records the source and
license of every dataset. Inventing map geometry, coordinates, or placements
from the model's own imagination is forbidden. The only original geometry
allowed is the stylized *rendering* of that extracted data (terrain, blocks,
roads drawn from real coordinates) — never invented locations.

**No Rockstar assets are distributed.** No models (DFF), no textures (TXD), no
audio, no extracted game files in the repo, the installer, or exports. What
SanForge ships is *data about* the map — coordinates, placements, names — from
public sources, plus its own original low-poly/stylized representation. A
real-asset mode reads the user's own GTA installation on their machine and
never uploads or redistributes anything.

## What the editor needs

- Terrain heightfield and water level for ground snap and relief rendering.
- Road network and city block layout for the stylized map to read as San Andreas.
- Landmark/place coordinates: cities, neighborhoods, interiors entrances,
  hospitals, police stations, garages, shops, spawn points.
- Object catalog: ~15,702 object IDs with names/categories (public catalogs).
- Vehicle catalog: 212 models; skin catalog: IDs 0–311.
- Interior list with coordinates and interior IDs.
- Height (Z) lookup for any X/Y — the single most-used editor query.

## Public sources (record provenance per dataset)

- Public object/vehicle/skin catalogs: samp.directory and Prineside object
  catalogs (IDs, names, categories, preview metadata — not Rockstar files).
- open.mp / SA-MP documentation and wiki mirrors for limits, interiors,
  default spawn/class data.
- Sample/open-source gamemodes and filterscripts for real-world placement data
  (shops, houses, job points) — only from projects whose license permits reuse,
  recorded per file; coordinates are facts, code is not copied without license.
- Community map-data projects that publish placement/coordinate datasets;
  license checked and recorded in `07-tools-versions-licenses.md` before use.
- GTA modding format references for the *user-install* reader: IPL/IDE/DFF/TXD/
  COL/IMG format documentation; rwfury and rw-parser as reference
  implementations to learn formats from (license respected; no code copied
  unless license allows and attribution is kept).

Every imported dataset gets a provenance record: source URL, date fetched,
license, transformation applied. No provenance = not shipped.

## Two map modes

### 1. Built-in stylized map (default, ships with the tool)

- Original geometry generated from coordinate data: heightfield terrain,
  extruded city blocks, road ribbons, water plane, landmark markers, trees/
  props as instanced stylized shapes. It must look alive and unmistakably
  San Andreas (shape of the island, three cities, Mount Chiliad, desert,
  bridges) without using Rockstar meshes or textures.
- LOD + instancing + frustum culling for weak PCs; the whole island visible
  from high altitude, detail streaming as you descend.

### 2. Real-asset mode (user's own GTA install)

- User points SanForge at their GTA San Andreas folder. The Rust importer reads
  IMG archives, IDE/IPL placement files, DFF models and TXD textures locally,
  converts to editor meshes with LOD, caches locally. Nothing leaves the
  machine; cache is excluded from exports and from any sharing feature.
- IPL placements store quaternion rotation; Pawn wants Euler degrees. The
  converter handles quaternion→Euler with property tests (round-trip within
  tolerance, gimbal cases documented).
- If the install is missing/incomplete, the tool falls back to the stylized map
  with a friendly Persian explanation — never a crash, never a demand to
  download game files.

## Coordinate system facts (locked)

- World X/Y range: **-3000 … +3000**. Validation rejects placements outside
  (with a clear message), codegen never emits out-of-range coordinates.
- Z is height; ground snap uses heightfield (built-in) or collision/placement
  data (real mode). Water level ≈ 0; underwater placements warn.
- Interiors live at high Z / separate interior IDs; editor shows interior
  scenes as separate spaces linked to their entrance markers.

## Extraction pipeline (build-time, in repo)

1. Fetch scripts per source (pinned URL + checksum), run manually by the
   builder, outputs committed as compact data tables with provenance file.
2. Normalization: IDs, names (EN + Persian aliases for common things),
   categories, bounding sizes where public.
3. Validation: counts match known catalogs (~15,702 objects, 212 vehicles,
   skins 0–311), no duplicate IDs, coordinates in range.
4. The pipeline is documented so it can be re-run; fetched raw dumps with
   unclear licenses are not committed, only the derived factual tables with
   provenance.
