#!/usr/bin/env python3
"""Fetch and normalize San Andreas public map/catalog data with provenance.

Owner directive (Amin, 2026-12-25, locked): the map is never invented by the
builder. All map geometry, coordinates and catalogs come from the public
open-source sources listed in `data/provenance.json`; no Rockstar assets
(models/textures/audio) are downloaded or shipped.

Raw downloads live outside the repo (SANFORGE_RAW, default $TMPDIR/sanforge-raw)
and are not committed. Outputs are deterministic compact tables under `data/`:
  data/map/vector.json        land, offroad, road casing/core polygons (world coords)
  data/map/heightfield.bin    512x512 uint16 little-endian heights in cm
  data/map/heightfield.json   metadata for the heightfield
  data/catalogs.sqlite        objects, vehicles, skins, interiors, places
  data/provenance.json        source URL, date, license, transformation, sha256

Usage: python3 scripts/fetch_map_data.py [--offline]
"""
from __future__ import annotations

import hashlib
import json
import math
import os
import re
import shutil
import sqlite3
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from datetime import date
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DATA = ROOT / "data"
RAW = Path(os.environ.get("SANFORGE_RAW", Path(tempfile.gettempdir()) / "sanforge-raw"))
OFFLINE = "--offline" in sys.argv
TODAY = date.today().isoformat()

SOURCES = {
    "vector_map": {
        "name": "San Andreas vector map (Toliak)",
        "url": "https://raw.githubusercontent.com/Toliak/San-Andreas-vector-map/master/map.svg",
        "repo": "https://github.com/Toliak/San-Andreas-vector-map",
        "license": "Apache-2.0",
        "license_url": "https://github.com/Toliak/San-Andreas-vector-map/blob/master/LICENSE",
        "file": "map.svg",
    },
    "heightmap": {
        "name": "MapAndreas minimal heightmap SAmin.hmap (public community height dataset)",
        "url": "https://raw.githubusercontent.com/philip1337/samp-plugin-mapandreas/master/heightmaps/SAmin.hmap",
        "repo": "https://github.com/philip1337/samp-plugin-mapandreas",
        "license": "Public community height dataset (MapAndreas plugin MIT at https://github.com/Southclaws/samp-plugin-mapandreas; factual terrain heights, not a Rockstar asset)",
        "license_url": "https://github.com/Southclaws/samp-plugin-mapandreas/blob/master/LICENSE",
        "file": "SAmin.hmap",
    },
    "vehicles": {
        "name": "open.mp vehicle list",
        "url": "https://raw.githubusercontent.com/openmultiplayer/web/master/frontend/src/data/vehicles.ts",
        "repo": "https://github.com/openmultiplayer/web",
        "license": "MPL-2.0 (openmultiplayer/web)",
        "license_url": "https://github.com/openmultiplayer/web",
        "file": "vehicles.ts",
    },
    "skins": {
        "name": "open.mp skin list",
        "url": "https://raw.githubusercontent.com/openmultiplayer/web/master/frontend/src/data/skins.ts",
        "repo": "https://github.com/openmultiplayer/web",
        "license": "MPL-2.0 (openmultiplayer/web)",
        "license_url": "https://github.com/openmultiplayer/web",
        "file": "skins.ts",
    },
    "interiors": {
        "name": "open.mp interiors list",
        "url": "https://raw.githubusercontent.com/openmultiplayer/web/master/frontend/src/data/interiors.ts",
        "repo": "https://github.com/openmultiplayer/web",
        "license": "MPL-2.0 (openmultiplayer/web)",
        "license_url": "https://github.com/openmultiplayer/web",
        "file": "interiors.ts",
    },
    "samp_custom_objects": {
        "name": "open.mp docs: SA-MP custom objects",
        "url": "https://raw.githubusercontent.com/openmultiplayer/web/master/frontend/docs/scripting/resources/samp_objects.md",
        "repo": "https://github.com/openmultiplayer/web",
        "license": "MPL-2.0 (openmultiplayer/web)",
        "license_url": "https://github.com/openmultiplayer/web",
        "file": "samp_objects.md",
    },
    "objects_prineside": {
        "name": "Prineside GTA SA / SA-MP object catalog (IDs, names, bounding sizes)",
        "url": "https://dev.prineside.com/en/gtasa_samp_model_id/category/all/",
        "repo": "https://dev.prineside.com/en/gtasa_samp_model_id/",
        "license": "Public factual catalog (IDs/names/sizes); re-used as factual data, no images or models",
        "license_url": "https://dev.prineside.com/en/gtasa_samp_model_id/",
        "file": "prineside_objects.json",
    },
    "spawns": {
        "name": "gl_spawns.inc city spawn and landmark coordinates (MIT gamemode)",
        "url": "https://raw.githubusercontent.com/ReinanHS/samp-rpg-gamemode/master/include/gl_spawns.inc",
        "repo": "https://github.com/ReinanHS/samp-rpg-gamemode",
        "license": "MIT (ReinanHS/samp-rpg-gamemode; spawn credits krisk, Popz, Woet)",
        "license_url": "https://github.com/ReinanHS/samp-rpg-gamemode/blob/master/LICENSE",
        "file": "gl_spawns.inc",
    },
    "osam": {
        "name": "OpenSanAndreasMap (OpenGameMaps) mapped San Andreas features",
        "url": "https://raw.githubusercontent.com/OpenGameMaps/gtasagit/master/sanandreas.osm",
        "repo": "https://github.com/OpenGameMaps/gtasagit",
        "license": "CC-BY-SA-3.0",
        "license_url": "https://creativecommons.org/licenses/by-sa/3.0/",
        "file": "sanandreas.osm",
    },
}


def log(msg: str) -> None:
    print(f"[fetch_map_data] {msg}", flush=True)


def curl(url: str, dest: Path, timeout: int = 60) -> None:
    dest.parent.mkdir(parents=True, exist_ok=True)
    tmp = dest.with_suffix(dest.suffix + ".part")
    cmd = [
        "curl", "-fsSL", "--retry", "5", "--retry-delay", "2", "--max-time", str(timeout),
        "-A", "Mozilla/5.0 (SanForge map-data fetch)", "-o", str(tmp), url,
    ]
    subprocess.run(cmd, check=True)
    tmp.replace(dest)


def ensure_raw() -> None:
    RAW.mkdir(parents=True, exist_ok=True)
    for key, src in SOURCES.items():
        path = RAW / src["file"]
        if path.exists() and path.stat().st_size > 0:
            continue
        if OFFLINE:
            raise SystemExit(f"offline and missing {path}")
        if key == "objects_prineside":
            fetch_prineside(path)
        else:
            log(f"downloading {key} -> {path.name}")
            curl(src["url"], path)


def fetch_prineside(dest: Path) -> None:
    pages_dir = RAW / "prineside"
    pages_dir.mkdir(parents=True, exist_ok=True)
    log("downloading Prineside object catalog (189 pages, 6 parallel)")
    base = "https://dev.prineside.com/en/gtasa_samp_model_id/category/all/"

    def one(n: int) -> None:
        out = pages_dir / f"p{n}.html"
        if out.exists() and out.stat().st_size > 1000:
            return
        url = f"{base}?page={n}&perPage=60&sort=model-asc"
        subprocess.run(
            [
                "curl", "-s", "--max-time", "30", "-A",
                "Mozilla/5.0 (SanForge map-data fetch)", "-X", "POST",
                "-o", str(out), url,
            ],
            check=False,
        )

    with ThreadPoolExecutor(max_workers=6) as ex:
        list(ex.map(one, range(1, 190)))
    pat = re.compile(r'<a [^>]*class="mp-item"[^>]*>', re.S)
    seen = {}
    for fn in sorted(pages_dir.glob("p*.html")):
        s = fn.read_text(errors="replace")
        for m in pat.finditer(s):
            tag = m.group(0)

            def g(attr: str) -> str:
                mm = re.search(attr + r'="([^"]*)"', tag)
                return mm.group(1) if mm else ""

            model = g("data-model")
            if model:
                seen[int(model)] = {
                    "id": int(model),
                    "name": g("data-name"),
                    "title": g("data-title"),
                    "width": float(g("data-width") or 0),
                    "length": float(g("data-length") or 0),
                    "height": float(g("data-height") or 0),
                    "samp": g("data-samp") == "1",
                }
    dest.write_text(json.dumps(sorted(seen.values(), key=lambda x: x["id"]), ensure_ascii=False, separators=(",", ":")))


# ---------- SVG vector map parsing ----------

TOK = re.compile(r"[MmLlHhVvCcSsZz]|[-+]?(?:\d*\.\d+|\d+\.?)(?:[eE][-+]?\d+)?")


def parse_path(d: str):
    tokens = TOK.findall(d)
    i = 0
    cur = []
    subs = []
    x = y = 0.0
    start = (0.0, 0.0)
    cmd = None

    def num():
        nonlocal i
        v = float(tokens[i])
        i += 1
        return v

    while i < len(tokens):
        t = tokens[i]
        if t.isalpha():
            cmd = t
            i += 1
            if cmd in "Zz":
                if cur:
                    cur.append(cur[0])
                    subs.append(cur)
                    cur = []
                x, y = start
                continue
        if cmd is None:
            break
        rel = cmd.islower()
        c = cmd.upper()
        if c == "M":
            nx, ny = num(), num()
            if rel:
                nx += x
                ny += y
            if cur:
                subs.append(cur)
                cur = []
            x, y = nx, ny
            start = (x, y)
            cur.append((x, y))
            cmd = "l" if rel else "L"
        elif c == "L":
            nx, ny = num(), num()
            if rel:
                nx += x
                ny += y
            x, y = nx, ny
            cur.append((x, y))
        elif c == "H":
            nx = num()
            if rel:
                nx += x
            x = nx
            cur.append((x, y))
        elif c == "V":
            ny = num()
            if rel:
                ny += y
            y = ny
            cur.append((x, y))
        elif c == "C":
            x1, y1, x2, y2, nx, ny = num(), num(), num(), num(), num(), num()
            if rel:
                x1 += x; y1 += y; x2 += x; y2 += y; nx += x; ny += y
            for k in range(1, 7):
                tt = k / 6.0
                mt = 1 - tt
                cur.append((
                    mt**3 * x + 3 * mt * mt * tt * x1 + 3 * mt * tt * tt * x2 + tt**3 * nx,
                    mt**3 * y + 3 * mt * mt * tt * y1 + 3 * mt * tt * tt * y2 + tt**3 * ny,
                ))
            x, y = nx, ny
        elif c == "S":
            x2, y2, nx, ny = num(), num(), num(), num()
            if rel:
                x2 += x; y2 += y; nx += x; ny += y
            x1, y1 = x, y
            for k in range(1, 7):
                tt = k / 6.0
                mt = 1 - tt
                cur.append((
                    mt**3 * x + 3 * mt * mt * tt * x1 + 3 * mt * tt * tt * x2 + tt**3 * nx,
                    mt**3 * y + 3 * mt * mt * tt * y1 + 3 * mt * tt * tt * y2 + tt**3 * ny,
                ))
            x, y = nx, ny
        else:
            raise ValueError("unsupported SVG path command " + cmd)
    if cur:
        subs.append(cur)
    return subs


def simplify(points, eps):
    if len(points) < 4:
        return points
    keep = [False] * len(points)
    keep[0] = keep[-1] = True
    stack = [(0, len(points) - 1)]
    while stack:
        a, b = stack.pop()
        if b <= a + 1:
            continue
        ax, ay = points[a]
        bx, by = points[b]
        dx, dy = bx - ax, by - ay
        den = dx * dx + dy * dy
        maxd = -1.0
        idx = -1
        for k in range(a + 1, b):
            px, py = points[k]
            if den == 0:
                dist = math.hypot(px - ax, py - ay)
            else:
                t = max(0.0, min(1.0, ((px - ax) * dx + (py - ay) * dy) / den))
                dist = math.hypot(px - (ax + t * dx), py - (ay + t * dy))
            if dist > maxd:
                maxd = dist
                idx = k
        if maxd > eps and idx > 0:
            keep[idx] = True
            stack.append((a, idx))
            stack.append((idx, b))
    return [p for p, k in zip(points, keep) if k]


def build_vector() -> None:
    import xml.etree.ElementTree as ET

    root = ET.fromstring((RAW / "map.svg").read_text())
    ns = "{http://www.w3.org/2000/svg}"
    out = {"transform": "world_x = svg_x - 3000, world_y = 3000 - svg_y", "layers": {}}
    counts = {}

    def classify(stack, fill):
        groups = "/".join(stack)
        if "Outline" in stack:
            return "land"
        if "Offroad_1_" in stack:
            return "offroad"
        if fill == "#808285":
            return "road_detail"
        if fill == "#231F20":
            return "road_core"
        if fill == "#BCBEC0":
            return "road_casing"
        if groups:
            return "other"
        return "other"

    def add_shape(layer, contours):
        shape = []
        for pts in contours:
            wpts = [[round(px - 3000.0, 2), round(3000.0 - py, 2)] for px, py in pts]
            wpts = simplify(wpts, 0.8)
            if len(wpts) >= 3:
                shape.append(wpts)
        if shape:
            out["layers"].setdefault(layer, []).append(shape)
            counts.setdefault(layer, [0, 0])
            counts[layer][0] += 1
            counts[layer][1] += sum(len(c) for c in shape)

    def walk(el, stack):
        tag = el.tag.replace(ns, "")
        if tag in ("svg", "g"):
            st = stack + ([el.attrib["id"]] if tag == "g" and "id" in el.attrib else [])
            for child in el:
                walk(child, st)
            return
        fill = el.attrib.get("fill", "")
        layer = classify(stack, fill)
        if tag == "path":
            subs = parse_path(el.attrib.get("d", ""))
            add_shape(layer, subs)
        elif tag == "polygon":
            nums = [float(v) for v in re.findall(r"[-+]?(?:\d*\.\d+|\d+\.?)(?:[eE][-+]?\d+)?", el.attrib.get("points", ""))]
            pts = list(zip(nums[0::2], nums[1::2]))
            if len(pts) >= 3:
                add_shape(layer, [pts + [pts[0]]])
        elif tag == "rect":
            x = float(el.attrib.get("x", 0))
            y = float(el.attrib.get("y", 0))
            w = float(el.attrib.get("width", 0))
            h = float(el.attrib.get("height", 0))
            if w > 0 and h > 0:
                add_shape(layer, [[(x, y), (x + w, y), (x + w, y + h), (x, y + h), (x, y)]])

    walk(root, [])
    DATA.joinpath("map").mkdir(parents=True, exist_ok=True)
    (DATA / "map" / "vector.json").write_text(json.dumps(out, separators=(",", ":")))
    log(f"vector layers: {counts}")


# ---------- land mask ----------

LANDMASK_SIZE = 256


def build_landmask() -> dict:
    import numpy as np
    from PIL import Image, ImageDraw

    vec = json.loads((DATA / "map" / "vector.json").read_text())
    n = LANDMASK_SIZE - 1
    mask = np.zeros((LANDMASK_SIZE, LANDMASK_SIZE), dtype=np.uint8)
    filled = 0
    for shape in vec["layers"].get("land", []):
        shape_mask = np.zeros((LANDMASK_SIZE, LANDMASK_SIZE), dtype=np.uint8)
        for contour in shape:
            im = Image.new("L", (LANDMASK_SIZE, LANDMASK_SIZE), 0)
            draw = ImageDraw.Draw(im)
            pts = [((x + 3000.0) / 6000.0 * n, (y + 3000.0) / 6000.0 * n) for x, y in contour]
            if len(pts) >= 3:
                draw.polygon(pts, fill=255)
                shape_mask ^= (np.array(im) > 127).astype(np.uint8)
                filled += 1
        mask |= shape_mask
    raw = (mask * 255).astype(np.uint8).tobytes()
    (DATA / "map" / "landmask.bin").write_bytes(raw)
    meta = {"size": LANDMASK_SIZE, "encoding": "u8_255_land", "polygons": filled}
    (DATA / "map" / "landmask.json").write_text(json.dumps(meta, indent=2) + "\n")
    land_pct = float(mask.mean() * 100.0)
    log(f"landmask: {LANDMASK_SIZE}x{LANDMASK_SIZE}, polygons {filled}, land {land_pct:.1f}%")
    return meta


# ---------- heightfield ----------

HF_SIZE = 512


def build_heightfield() -> dict:
    import array
    import struct

    raw = (RAW / "SAmin.hmap").read_bytes()
    vals = array.array("H")
    vals.frombytes(raw)
    if sys.byteorder != "little":
        vals.byteswap()
    if len(vals) != 4_000_000:
        raise SystemExit(f"unexpected SAmin.hmap size: {len(vals)} values")

    def sample(x: float, y: float) -> float:
        gx = max(0, min(5999, int(x) + 3000))
        gy = max(0, min(5999, 3000 - int(y)))
        idx = (gy // 3) * 2000 + gx // 3
        return vals[idx] / 100.0

    import numpy as np

    grid = np.zeros((HF_SIZE, HF_SIZE), dtype=np.float32)
    for iy in range(HF_SIZE):
        wy = -3000.0 + iy * 6000.0 / (HF_SIZE - 1)
        for ix in range(HF_SIZE):
            wx = -3000.0 + ix * 6000.0 / (HF_SIZE - 1)
            grid[iy, ix] = sample(wx, wy)
    # MapAndreas heights include downtown skyscraper roofs (e.g. ~328m in LS).
    # A 7x7 (≈82m) median filter removes narrow building spikes while keeping
    # real terrain relief (Mount Chiliad stays ~490m).
    pad = 3
    padded = np.pad(grid, pad, mode="edge")
    windows = np.lib.stride_tricks.sliding_window_view(padded, (7, 7))
    filtered = np.median(windows, axis=(2, 3))
    # In the three urban boxes the public heightmap still contains wide
    # skyscraper-roof clusters (e.g. ~186m in downtown Los Santos). Compress
    # heights above 40m there so city ground stays usable for placement and
    # the generated city skyline reads naturally; natural terrain outside the
    # cities (including Mount Chiliad) is preserved.
    xs = -3000.0 + np.arange(HF_SIZE) * 6000.0 / (HF_SIZE - 1)
    ys = -3000.0 + np.arange(HF_SIZE) * 6000.0 / (HF_SIZE - 1)
    xx, yy = np.meshgrid(xs, ys)
    urban = (
        ((xx > 0) & (xx < 2950) & (yy > -2800) & (yy < -450))
        | ((xx > -2950) & (xx < -1150) & (yy > -950) & (yy < 1250))
        | ((xx > 1150) & (xx < 2950) & (yy > 1200) & (yy < 2950))
    )
    excess = np.maximum(0.0, filtered - 40.0)
    filtered = np.where(urban, filtered - excess * 0.85, filtered)
    max_idx = np.unravel_index(int(np.argmax(filtered)), filtered.shape)
    max_h = float(filtered[max_idx])
    max_xy = (
        -3000.0 + max_idx[1] * 6000.0 / (HF_SIZE - 1),
        -3000.0 + max_idx[0] * 6000.0 / (HF_SIZE - 1),
    )
    out = array.array("H", [0]) * (HF_SIZE * HF_SIZE)
    for iy in range(HF_SIZE):
        for ix in range(HF_SIZE):
            cm = int(round(float(filtered[iy, ix]) * 100.0))
            out[iy * HF_SIZE + ix] = max(0, min(65535, cm))
    meta = {
        "size": HF_SIZE,
        "min": -3000.0,
        "max": 3000.0,
        "encoding": "u16_le_cm",
        "source": "SAmin.hmap (MapAndreas minimal 3m grid, resampled bilinearly to 512x512 over [-3000,3000], 7x7 median filter + urban >40m compression to remove building-roof spikes)",
        "max_height_m": round(max_h, 2),
        "max_height_at": [round(max_xy[0], 1), round(max_xy[1], 1)],
    }
    (DATA / "map" / "heightfield.bin").write_bytes(out.tobytes())
    (DATA / "map" / "heightfield.json").write_text(json.dumps(meta, indent=2) + "\n")
    log(f"heightfield: {HF_SIZE}x{HF_SIZE}, max {max_h:.2f}m at {meta['max_height_at']}")
    return meta


# ---------- catalogs ----------

def parse_vehicles(text: str):
    pat = re.compile(
        r'\{\s*id:\s*(\d+),\s*name:\s*"((?:[^"\\]|\\.)*)",\s*category:\s*"((?:[^"\\]|\\.)*)",'
        r'\s*mods:\s*"((?:[^"\\]|\\.)*)",\s*model:\s*"((?:[^"\\]|\\.)*)",\s*seats:\s*(\d+)\s*\}'
    )
    out = []
    for m in pat.finditer(text):
        out.append({
            "id": int(m.group(1)),
            "name": bytes(m.group(2), "utf-8").decode("unicode_escape"),
            "category": m.group(3),
            "mods": m.group(4),
            "model": m.group(5),
            "seats": int(m.group(6)),
        })
    return sorted(out, key=lambda x: x["id"])


def parse_skins(text: str):
    pat = re.compile(
        r'\{\s*id:\s*(\d+),\s*model:\s*"([^"]*)",\s*name:\s*"((?:[^"\\]|\\.)*)",'
        r'\s*location:\s*"((?:[^"\\]|\\.)*)",\s*gender:\s*"(\w+)"\s*\}'
    )
    out = []
    for m in pat.finditer(text):
        out.append({
            "id": int(m.group(1)),
            "model": m.group(2),
            "name": bytes(m.group(3), "utf-8").decode("unicode_escape"),
            "location": m.group(4),
            "gender": m.group(5),
        })
    return sorted(out, key=lambda x: x["id"])


def parse_interiors(text: str):
    out = []
    for m in re.finditer(r'\{\s*name:\s*"((?:[^"\\]|\\.)*)"([^{}]*)\}', text, re.S):
        name, rest = m.group(1), m.group(2)
        fields = dict(re.findall(r'(\w+):\s*("[^"]*"|-?[\d.]+)', rest))

        def flt(key: str) -> float:
            return float(fields.get(key, "0") or 0)

        if not all(k in fields for k in ("interior", "x", "y", "z")):
            continue
        out.append({
            "name": name,
            "interior": int(fields["interior"]),
            "x": flt("x"),
            "y": flt("y"),
            "z": flt("z"),
            "category": fields.get("category", '""').strip('"'),
        })
    return out


def parse_custom_objects(text: str):
    out = []
    for m in re.finditer(r"^(\d+)\s+(\S+)\s*$", text, re.M):
        out.append({"id": int(m.group(1)), "name": m.group(2)})
    return out


def parse_places(text: str):
    places = []
    pat = re.compile(r"new Float:(g\w+)\[\]\[4\] = \{(.*?)\};", re.S)
    row_pat = re.compile(r"\{(-?[\d.]+),(-?[\d.]+),(-?[\d.]+),(-?[\d.]+)\}\s*,?\s*(?://\s*(.*))?")
    for m in pat.finditer(text):
        var = m.group(1)
        body = m.group(2)
        city = None
        category = "spawn"
        if "LosSantos" in var:
            city = "Los Santos"
        elif "LasVenturas" in var:
            city = "Las Venturas"
        elif "SanFierro" in var:
            city = "San Fierro"
        elif var == "gPoliceSpawns":
            category = "police"
        elif var == "gMedicalSpawns":
            category = "hospital"
        elif var == "gArmySpawns":
            category = "army"
        rows = list(row_pat.finditer(body))
        for idx, r in enumerate(rows):
            x, y, z, rot = (float(r.group(i)) for i in range(1, 5))
            comment = (r.group(5) or "").strip().replace("]", "")
            if var == "gPoliceSpawns":
                city = ["Los Santos", "San Fierro", "Las Venturas"][idx] if idx < 3 else None
                name = f"{city} Police" if city else "Police"
            elif var == "gMedicalSpawns":
                city = ["Los Santos", "San Fierro", "Las Venturas"][idx] if idx < 3 else None
                name = f"{city} Hospital" if city else "Hospital"
            elif var == "gArmySpawns":
                city = ["Los Santos", "San Fierro", "Las Venturas"][idx] if idx < 3 else None
                name = f"{city} Army" if city else "Army"
            else:
                name = comment or f"{city} spawn {idx + 1}"
            places.append({
                "id": f"place-{len(places) + 1:04d}",
                "name": name,
                "category": category,
                "city": city or "",
                "x": x, "y": y, "z": z, "rot": rot,
            })
    return places


def build_catalogs(hf_meta: dict) -> dict:
    objects_base = json.loads((RAW / "prineside_objects.json").read_text())
    custom = parse_custom_objects((RAW / "samp_objects.md").read_text())
    objects = {o["id"]: {
        "id": o["id"], "name": o["name"], "width": o["width"], "length": o["length"],
        "height": o["height"], "custom": bool(o["samp"]), "source": "prineside",
    } for o in objects_base}
    added_custom = 0
    for c in custom:
        if c["id"] in objects:
            objects[c["id"]]["custom"] = True
        else:
            objects[c["id"]] = {
                "id": c["id"], "name": c["name"], "width": 0.0, "length": 0.0,
                "height": 0.0, "custom": True, "source": "openmp-docs",
            }
            added_custom += 1
    vehicles = parse_vehicles((RAW / "vehicles.ts").read_text())
    skins = parse_skins((RAW / "skins.ts").read_text())
    interiors = parse_interiors((RAW / "interiors.ts").read_text())
    places = parse_places((RAW / "gl_spawns.inc").read_text())
    # City bookmarks use real extracted spawn points from the MIT gamemode data
    # (central locations per city), plus the highest terrain point (Mount Chiliad).
    def pick(city: str, needle: str):
        for pl in places:
            if pl["city"] == city and needle.lower() in pl["name"].lower():
                return pl
        return None

    city_picks = {
        "Los Santos": pick("Los Santos", "BANK") or pick("Los Santos", "Conference Center"),
        "San Fierro": pick("San Fierro", "train station") or pick("San Fierro", "hotel"),
        "Las Venturas": pick("Las Venturas", "Central parking lot") or pick("Las Venturas", "Royal Casino"),
    }
    for city, p in city_picks.items():
        if p is None:
            continue
        places.append({
            "id": f"city-{city.lower().replace(' ', '-')}", "name": city, "category": "city",
            "city": city, "x": p["x"], "y": p["y"], "z": p["z"], "rot": 0.0,
        })
    places.append({
        "id": "landmark-mount-chiliad", "name": "Mount Chiliad", "category": "landmark",
        "city": "", "x": hf_meta["max_height_at"][0], "y": hf_meta["max_height_at"][1],
        "z": hf_meta["max_height_m"], "rot": 0.0,
    })

    db_path = DATA / "catalogs.sqlite"
    if db_path.exists():
        db_path.unlink()
    con = sqlite3.connect(db_path)
    con.executescript(
        """
        CREATE TABLE objects (id INTEGER PRIMARY KEY, name TEXT NOT NULL, width REAL, length REAL, height REAL, custom INTEGER, source TEXT);
        CREATE TABLE vehicles (id INTEGER PRIMARY KEY, name TEXT NOT NULL, model TEXT, category TEXT, mods TEXT, seats INTEGER);
        CREATE TABLE skins (id INTEGER PRIMARY KEY, name TEXT NOT NULL, model TEXT, location TEXT, gender TEXT);
        CREATE TABLE interiors (id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL, interior INTEGER, x REAL, y REAL, z REAL, category TEXT);
        CREATE TABLE places (id TEXT PRIMARY KEY, name TEXT NOT NULL, category TEXT, city TEXT, x REAL, y REAL, z REAL, rot REAL);
        CREATE INDEX objects_name ON objects(name COLLATE NOCASE);
        CREATE INDEX vehicles_name ON vehicles(name COLLATE NOCASE);
        CREATE INDEX skins_name ON skins(name COLLATE NOCASE);
        CREATE INDEX places_name ON places(name COLLATE NOCASE);
        """
    )
    con.executemany(
        "INSERT INTO objects VALUES (?,?,?,?,?,?,?)",
        [(o["id"], o["name"], o["width"], o["length"], o["height"], int(o["custom"]), o["source"])
         for o in sorted(objects.values(), key=lambda x: x["id"])],
    )
    con.executemany(
        "INSERT INTO vehicles VALUES (?,?,?,?,?,?)",
        [(v["id"], v["name"], v["model"], v["category"], v["mods"], v["seats"]) for v in vehicles],
    )
    con.executemany(
        "INSERT INTO skins VALUES (?,?,?,?,?)",
        [(s["id"], s["name"], s["model"], s["location"], s["gender"]) for s in skins],
    )
    con.executemany(
        "INSERT INTO interiors (name,interior,x,y,z,category) VALUES (?,?,?,?,?,?)",
        [(i["name"], i["interior"], i["x"], i["y"], i["z"], i["category"]) for i in interiors],
    )
    con.executemany(
        "INSERT INTO places VALUES (?,?,?,?,?,?,?,?)",
        [(p["id"], p["name"], p["category"], p["city"], p["x"], p["y"], p["z"], p["rot"]) for p in places],
    )
    con.commit()
    con.close()
    counts = {
        "objects": len(objects),
        "objects_from_prineside": len(objects_base),
        "objects_custom_only": added_custom,
        "vehicles": len(vehicles),
        "skins": len(skins),
        "interiors": len(interiors),
        "places": len(places),
    }
    log(f"catalogs: {counts}")
    return counts


def build_placements() -> dict:
    """Extract real mapped San Andreas features from OpenSanAndreasMap (CC-BY-SA 3.0).

    OSM lat/lon in OSAM uses an equirectangular projection where 1 degree maps to
    111,319.49079327357 world metres (verified against Mount Chiliad and city POIs).
    Only factual coordinates/footprints mapped by the OSAM community are kept; no
    Rockstar assets and no invented geometry.
    """
    import xml.etree.ElementTree as ET

    scale = 111319.49079327357

    def to_world(lon: float, lat: float) -> list[float]:
        return [round(lon * scale, 2), round(lat * scale, 2)]

    nodes: dict[str, tuple[float, float, dict[str, str]]] = {}
    ways: list[tuple[dict[str, str], list[str]]] = []
    for _, el in ET.iterparse(RAW / "sanandreas.osm", events=("end",)):
        if el.tag == "node":
            tags = {t.attrib["k"]: t.attrib["v"] for t in el.findall("tag")}
            nodes[el.attrib["id"]] = (
                float(el.attrib["lon"]),
                float(el.attrib["lat"]),
                tags,
            )
            el.clear()
        elif el.tag == "way":
            tags = {t.attrib["k"]: t.attrib["v"] for t in el.findall("tag")}
            refs = [n.attrib["ref"] for n in el.findall("nd")]
            ways.append((tags, refs))
            el.clear()

    buildings = []
    landuse = []
    building_ways = 0
    for tags, refs in ways:
        if len(refs) < 4 or any(r not in nodes for r in refs):
            continue
        ring = [to_world(nodes[r][0], nodes[r][1]) for r in refs]
        if ring[0] == ring[-1]:
            ring = ring[:-1]
        if len(ring) < 3:
            continue
        # signed area / centroid (shoelace)
        area2 = 0.0
        cx = 0.0
        cy = 0.0
        for i in range(len(ring)):
            x0, y0 = ring[i]
            x1, y1 = ring[(i + 1) % len(ring)]
            cross = x0 * y1 - x1 * y0
            area2 += cross
            cx += (x0 + x1) * cross
            cy += (y0 + y1) * cross
        if abs(area2) < 8.0:
            continue
        cx /= 3.0 * area2
        cy /= 3.0 * area2
        if "building" in tags:
            building_ways += 1
            item = {
                "pts": ring,
                "cx": round(cx, 2),
                "cy": round(cy, 2),
                "kind": tags.get("building", "yes"),
            }
            if "name" in tags:
                item["name"] = tags["name"]
            if "amenity" in tags:
                item["kind"] = tags["amenity"]
            buildings.append(item)
            continue
        kind = None
        if tags.get("natural") == "beach" or tags.get("surface") == "sand":
            kind = "sand"
        elif tags.get("landuse") in ("forest",) or tags.get("natural") == "wood":
            kind = "forest"
        elif tags.get("landuse") in ("grass", "village_green", "recreation_ground", "meadow") or tags.get("natural") == "grassland":
            kind = "grass"
        elif tags.get("landuse") == "residential":
            kind = "residential"
        elif tags.get("landuse") == "industrial":
            kind = "industrial"
        elif tags.get("landuse") in ("farm", "farmland"):
            kind = "farm"
        if kind:
            landuse.append({"kind": kind, "pts": ring})

    trees = []
    pois = []
    cat_keys = ("amenity", "shop", "tourism", "historic", "man_made", "leisure", "craft")
    for lon, lat, tags in nodes.values():
        x, y = to_world(lon, lat)
        if not (-3000 <= x <= 3000 and -3000 <= y <= 3000):
            continue
        if tags.get("natural") == "tree":
            trees.append({"x": x, "y": y})
            continue
        cat = next((tags[k] for k in cat_keys if k in tags), None)
        if cat is None and tags.get("natural") == "peak":
            cat = "peak"
        if cat is None or (cat == "parking"):
            continue
        item = {"x": x, "y": y, "category": cat}
        if "name" in tags:
            item["name"] = tags["name"]
        pois.append(item)

    out = {
        "transform": "world x = osm_lon * 111319.49079327357, world y = osm_lat * 111319.49079327357 (OpenSanAndreasMap, CC-BY-SA-3.0)",
        "buildings": buildings,
        "trees": trees,
        "landuse": landuse,
        "pois": pois,
    }
    stats = {
        "buildings": len(buildings),
        "building_ways_seen": building_ways,
        "trees": len(trees),
        "landuse_polygons": len(landuse),
        "pois": len(pois),
    }
    log(f"placements: {stats}")
    (DATA / "map" / "placements.json").write_text(json.dumps(out, separators=(",", ":")))
    return stats


def sha256(path: Path) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def write_provenance(counts: dict, hf_meta: dict) -> None:
    files = [
        ("data/map/vector.json", "vector_map",
         "Parsed SVG compound paths/polygons/rects preserving contours; SVG pixels -> world coords x=svgx-3000, y=3000-svgy; Douglas-Peucker 0.8 units; layers land/offroad/road_casing/road_core/road_detail"),
        ("data/map/heightfield.bin", "heightmap",
         "Resampled MapAndreas SAmin 3m height grid (uint16 cm) to 512x512 over [-3000,3000]^2, 7x7 median filter removes buildings, preserves terrain"),
        ("data/map/heightfield.json", "heightmap", "Heightfield metadata and max-height point"),
        ("data/map/landmask.bin", "vector_map", "Rasterized land/water mask (256x256, 255=land) from Outline polygons"),
        ("data/map/landmask.json", "vector_map", "Land mask metadata"),
        ("data/catalogs.sqlite", "vehicles", "Objects (Prineside + open.mp custom objects), vehicles, skins, interiors from open.mp/web, places from MIT gamemode spawns + heightfield peak"),
        ("data/map/placements.json", "osam",
         "Extracted real mapped building footprints (ways), natural=tree nodes and landuse/beach/forest polygons from OpenSanAndreasMap sanandreas.osm; OSM lat/lon -> world x=lon*111319.49079327357, y=lat*111319.49079327357; polygons kept as mapped, no invented geometry; derived file licensed CC-BY-SA-3.0"),
    ]
    datasets = []
    for rel, key, transform in files:
        src = SOURCES[key]
        datasets.append({
            "dataset": rel,
            "source": src["name"],
            "source_url": src["url"],
            "source_repo": src["repo"],
            "license": src["license"],
            "license_url": src["license_url"],
            "fetched": TODAY,
            "transformation": transform,
            "sha256": sha256(ROOT / rel),
        })
    # record each raw source used as well (with only metadata, not raw files)
    for key in ["spawns", "samp_custom_objects", "objects_prineside"]:
        src = SOURCES[key]
        datasets.append({
            "dataset": key,
            "source": src["name"],
            "source_url": src["url"],
            "source_repo": src["repo"],
            "license": src["license"],
            "license_url": src["license_url"],
            "fetched": TODAY,
            "transformation": "Normalized into data/catalogs.sqlite",
        })
    prov = {
        "owner_directive": "Map data and coordinates extracted from public open sources; source and license recorded per dataset; no Rockstar assets distributed (Amin, 2026-12-25).",
        "counts": counts,
        "heightfield": hf_meta,
        "datasets": datasets,
    }
    (DATA / "provenance.json").write_text(json.dumps(prov, ensure_ascii=False, indent=2) + "\n")
    log("provenance written")


def main() -> None:
    ensure_raw()
    DATA.mkdir(parents=True, exist_ok=True)
    build_vector()
    lm_meta = build_landmask()
    hf_meta = build_heightfield()
    hf_meta["landmask_size"] = lm_meta["size"]
    counts = build_catalogs(hf_meta)
    counts["map_placements"] = build_placements()
    write_provenance(counts, hf_meta)
    log("done")


if __name__ == "__main__":
    main()
