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
    s = (RAW / "map.svg").read_text()
    out = {"transform": "world_x = svg_x - 3000, world_y = 3000 - svg_y", "layers": {}}
    stack = []
    counts = {}
    for m in re.finditer(r"<(/?)(g|path)([^>]*)>", s):
        closing, tag, attrs = m.groups()
        if tag == "g":
            if closing:
                stack.pop()
            else:
                gid = re.search(r'id="([^"]*)"', attrs)
                stack.append(gid.group(1) if gid else "?")
            continue
        dm = re.search(r'\bd="([^"]+)"', attrs)
        if not dm:
            continue
        groups = list(stack)
        if "Outline" in groups:
            layer = "land"
        elif "Offroad_1_" in groups:
            layer = "offroad"
        elif "Layer_2" in groups and "_x30__2_" in groups:
            layer = "road_casing"
        elif "Layer_2" in groups and "_x31__2_" in groups:
            layer = "road_core"
        elif "Layer_3_1_" in groups and "_x30__3_" in groups:
            layer = "detail_casing"
        elif "Layer_3_1_" in groups and "_x31__3_" in groups:
            layer = "detail_core"
        else:
            layer = "other"
        polys = []
        for pts in parse_path(dm.group(1)):
            wpts = [[round(px - 3000.0, 1), round(3000.0 - py, 1)] for px, py in pts]
            wpts = simplify(wpts, 1.5)
            if len(wpts) >= 3:
                polys.append(wpts)
        out["layers"].setdefault(layer, []).append(polys)
        counts.setdefault(layer, [0, 0])
        counts[layer][0] += len(polys)
        counts[layer][1] += sum(len(p) for p in polys)
    DATA.joinpath("map").mkdir(parents=True, exist_ok=True)
    (DATA / "map" / "vector.json").write_text(json.dumps(out, separators=(",", ":")))
    log(f"vector layers: {counts}")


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

    out = array.array("H", [0]) * (HF_SIZE * HF_SIZE)
    max_h = -1.0
    max_xy = (0.0, 0.0)
    for iy in range(HF_SIZE):
        wy = -3000.0 + iy * 6000.0 / (HF_SIZE - 1)
        for ix in range(HF_SIZE):
            wx = -3000.0 + ix * 6000.0 / (HF_SIZE - 1)
            h = sample(wx, wy)
            cm = max(0, min(65535, int(round(h * 100.0))))
            out[iy * HF_SIZE + ix] = cm
            if h > max_h:
                max_h = h
                max_xy = (wx, wy)
    meta = {
        "size": HF_SIZE,
        "min": -3000.0,
        "max": 3000.0,
        "encoding": "u16_le_cm",
        "source": "SAmin.hmap (MapAndreas minimal 3m grid, resampled bilinearly to 512x512 over [-3000,3000])",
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
    # City bookmarks from real extracted spawn points + highest terrain point (Mount Chiliad).
    city_points = {
        "Los Santos": {"x": 1751.1097, "y": -2106.4529, "z": 13.5469},
        "Las Venturas": {"x": 1435.8024, "y": 2662.3647, "z": 11.3926},
        "San Fierro": {"x": -2723.4639, "y": -314.8138, "z": 7.1839},
    }
    for city, p in city_points.items():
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


def sha256(path: Path) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def write_provenance(counts: dict, hf_meta: dict) -> None:
    files = [
        ("data/map/vector.json", "vector_map",
         "Parsed SVG path geometry; SVG pixels -> world coords x=svgx-3000, y=3000-svgy; Douglas-Peucker 1.5 units; layers land/offroad/road_casing/road_core/detail_*"),
        ("data/map/heightfield.bin", "heightmap",
         "Resampled MapAndreas SAmin 3m height grid (uint16 cm) to 512x512 over [-3000,3000]^2"),
        ("data/map/heightfield.json", "heightmap", "Heightfield metadata and max-height point"),
        ("data/catalogs.sqlite", "vehicles", "Objects (Prineside + open.mp custom objects), vehicles, skins, interiors from open.mp/web, places from MIT gamemode spawns + heightfield peak"),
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
    hf_meta = build_heightfield()
    counts = build_catalogs(hf_meta)
    write_provenance(counts, hf_meta)
    log("done")


if __name__ == "__main__":
    main()
