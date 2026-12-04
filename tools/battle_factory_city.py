#!/usr/bin/env python3
"""Generates the urban demo battle `data/battles/factory_city/urban_clash.toml`.

German Wehrmacht forces (player 0, you) hold the western and central districts
of Fabrikstadt — the Monumental Station Hall, West Rail Yards, North-West Ruins,
Rathausplatz (City Church), and South-West Quarter — while Soviet Red Army forces
(player 1, passive computer) hold the North Great Factory Works, Roundhouse,
East Harbor Quays, South Works, and South-East Silos across the curving canals.

    python3 tools/battle_factory_city.py
    just battle factory_city/urban_clash

Every unit is placed on an obstacle-free, dry urban street, plaza, courtyard,
or quay spot using exact 2D oriented bounding boxes from `objects.csv` and
`data/catalog/neutral.toml`, turned toward the opposing front line at t = 0.
"""

import ast
import csv
import math
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MAP = ROOT / "data/maps/factory_city"
SKETCH = ROOT / "data/map_sketches/factory_city.toml"
CATALOG_NEUTRAL = ROOT / "data/catalog/neutral.toml"
OUT = ROOT / "data/battles/factory_city/urban_clash.toml"

CELL_M = 1024.0 / 16.0  # 64.0 m per plan square (A-P = 0..16, 1-16 = 0..16)


def g(col: float, row: float) -> tuple[float, float]:
    """Convert 16x16 Fabrikstadt plan grid coordinate to world meters."""
    return (round((col - 8.0) * CELL_M, 1), round((row - 8.0) * CELL_M, 1))


def seg_dist(px: float, py: float, ax: float, ay: float, bx: float, by: float) -> float:
    dx, dy = bx - ax, by - ay
    l2 = dx * dx + dy * dy
    if l2 < 1e-9:
        return math.hypot(px - ax, py - ay)
    t = max(0.0, min(1.0, ((px - ax) * dx + (py - ay) * dy) / l2))
    return math.hypot(px - (ax + t * dx), py - (ay + t * dy))


def load_catalog_half_dims() -> dict[str, tuple[float, float]]:
    dims: dict[str, tuple[float, float]] = {}
    if CATALOG_NEUTRAL.exists():
        for blk in CATALOG_NEUTRAL.read_text(encoding="utf-8").split("[[unit]]")[1:]:
            id_m = re.search(r'^id\s*=\s*"([^"]+)"', blk, re.M)
            lm = re.search(r"^length_mm\s*=\s*(\d+)", blk, re.M)
            wm = re.search(r"^width_mm\s*=\s*(\d+)", blk, re.M)
            if id_m and lm and wm:
                dims[id_m.group(1)] = (int(lm.group(1)) / 2000.0, int(wm.group(1)) / 2000.0)
    return dims


HALF_DIMS = load_catalog_half_dims()

# Canal polylines with per-vertex widths parsed directly from factory_city.toml
CANALS: list[list[tuple[float, float, float]]] = []
_sk_text = SKETCH.read_text(encoding="utf-8")
for _blk in _sk_text.split("[[river]]")[1:]:
    _blk = _blk.split("\n[[")[0]
    _pm = re.search(r"^points_m\s*=\s*(\[.*\])", _blk, re.M)
    _wm = re.search(r"^widths_m\s*=\s*(\[.*\])", _blk, re.M)
    if _pm:
        pts = ast.literal_eval(_pm.group(1))
        ws = ast.literal_eval(_wm.group(1)) if _wm else [40.0] * len(pts)
        CANALS.append([(float(p[0]), float(p[1]), float(w)) for p, w in zip(pts, ws)])

# Non-blocking decorative/passable ground objects
PASSABLE_KINDS = {
    "env_rail_track",
    "env_rubble_patch",
    "env_bush_urban",
    "env_pipe_bridge",
    "env_quay_wall",
}

# Solid obstacles as (x, y, heading_deg, half_l, half_w, is_bridge)
OBSTACLES: list[tuple[float, float, float, float, float]] = []
with open(MAP / "objects.csv", encoding="utf-8") as f:
    rows = [line for line in f if not line.startswith("#")]
for row in csv.DictReader(rows):
    kind = row["kind"]
    if kind in PASSABLE_KINDS:
        continue
    x = int(row["x_mm"]) / 1000.0
    y = int(row["y_mm"]) / 1000.0
    hdg = float(row["heading_deg"])
    if kind.startswith("env_tree"):
        hl, hw = 4.2, 4.2
    elif kind == "env_flag_camp":
        hl, hw = 2.5, 2.5
    elif kind.startswith("env_bridge_"):
        # Keep initial spawn points off bridge decks so units cross cleanly on orders
        hl, hw = HALF_DIMS.get(kind, (30.0, 7.0))
        hl += 4.0
        hw += 2.0
    else:
        hl, hw = HALF_DIMS.get(kind, (8.0, 6.0))
    OBSTACLES.append((x, y, hdg, hl, hw))

PLACED: list[tuple[float, float, float]] = []  # (x, y, radius)


def near_canal(x: float, y: float, pad: float) -> bool:
    for canal in CANALS:
        for i in range(len(canal) - 1):
            ax, ay, aw = canal[i]
            bx, by, bw = canal[i + 1]
            d = seg_dist(x, y, ax, ay, bx, by)
            if d < 0.5 * max(aw, bw) + pad:
                return True
    return False


def hits_obstacle(x: float, y: float, r: float) -> bool:
    for ox, oy, hdg, hl, hw in OBSTACLES:
        # Fast bounding-circle rejection
        max_r = math.hypot(hl, hw) + r + 1.5
        dx, dy = x - ox, y - oy
        if dx * dx + dy * dy > max_r * max_r:
            continue
        rad = math.radians(hdg)
        fx, fy = math.sin(rad), -math.cos(rad)
        rx, ry = math.cos(rad), math.sin(rad)
        u = abs(dx * fx + dy * fy)
        v = abs(dx * rx + dy * ry)
        if u < hl + r + 1.2 and v < hw + r + 1.2:
            return True
    return False


def blocked(x: float, y: float, r: float) -> bool:
    if not (-488.0 < x < 488.0 and -488.0 < y < 488.0):
        return True
    if near_canal(x, y, pad=r + 5.0):
        return True
    if hits_obstacle(x, y, r):
        return True
    for px, py, pr in PLACED:
        if math.hypot(x - px, y - py) < r + pr + 1.5:
            return True
    return False


def free_spot(x: float, y: float, r: float) -> tuple[int, int]:
    """Find nearest clear dry urban spot to (x, y) on expanding rings."""
    for ring in range(0, 65, 2):
        steps = max(1, ring * 4)
        for k in range(steps):
            a = 2.0 * math.pi * k / steps
            px = round(x + ring * math.cos(a))
            py = round(y + ring * math.sin(a))
            if not blocked(px, py, r):
                PLACED.append((px, py, r))
                return (px, py)
    raise SystemExit(f"no free urban spot near ({x:.1f}, {y:.1f})")


UNITS: list[dict] = []
COUNTERS: dict[str, int] = {}
SPAWNS: dict[str, tuple[int, int]] = {}


def place_marker(name: str, xy: tuple[float, float]) -> str:
    SPAWNS[name] = (round(xy[0]), round(xy[1]))
    return name


def add_unit(
    owner: int,
    role: str,
    unit: str,
    col: float,
    row: float,
    face_col: float,
    face_row: float,
    advance_to: tuple[float, float] | None = None,
    radius: float = 4.6,
) -> dict:
    key = f"{'de' if owner == 0 else 'su'}_{role}"
    COUNTERS[key] = COUNTERS.get(key, 0) + 1
    name = f"{key}_{COUNTERS[key]:02d}"
    tx, ty = g(col, row)
    px, py = free_spot(tx, ty, radius)
    fx, fy = g(face_col, face_row)
    u = {
        "name": name,
        "owner": owner,
        "role": role,
        "unit": unit,
        "pos": (px, py),
        "face": (fx, fy),
        "advance": g(*advance_to) if advance_to is not None else None,
    }
    UNITS.append(u)
    return u


# ==============================================================================
# GERMAN WEHRMACHT (Player 0): West, North-West & Central Quarter (Rathausplatz)
# ==============================================================================

# 1. North-West Sector (Red Camp B2 -> Bridge 1 E1 & Upper Steel Bridge 2 E4)
de_nw_tanks = [
    ("de_panther_g",   3.10, 1.55,  6.5, 1.4, (7.6, 2.2)),   # Approaching North Bridge 1
    ("de_pz4_h",       3.85, 1.28,  6.5, 1.3, (7.8, 1.8)),   # Lead Panzer at Bridge 1 west end
    ("de_stug3_g",     2.65, 2.15,  5.5, 1.5, (6.8, 2.5)),   # Support behind Bridge 1
    ("de_panther_g",   3.30, 4.55,  6.5, 4.3, (7.2, 4.5)),   # Approaching Upper Steel Bridge 2
    ("de_pz4_h",       3.95, 4.48,  6.5, 4.3, (7.5, 4.7)),   # Lead Panzer at Bridge 2 west end
    ("de_stug3_g",     2.40, 4.75,  5.5, 4.4, (6.4, 4.3)),   # Assault gun on NW boulevard
    ("de_sdkfz251_1",  2.20, 2.05,  5.5, 1.4, (6.0, 2.0)),   # Panzergrenadier halftrack NW
    ("de_sdkfz222",    2.95, 3.65,  5.5, 4.2, (6.0, 4.2)),   # Armored recon car NW
]
for u, c, r, fc, fr, adv in de_nw_tanks:
    add_unit(0, "nw_armor", u, c, r, fc, fr, adv, radius=4.8)

de_nw_inf = [
    ("de_inf_rifle_squad",  4.25, 1.35, 6.5, 1.3, (6.8, 1.6)),
    ("de_inf_engineer",     4.05, 1.55, 6.5, 1.4, (6.6, 1.9)),
    ("de_inf_mg42_team",    3.75, 1.80, 6.5, 1.6, None),
    ("de_inf_rifle_squad",  4.15, 4.35, 6.5, 4.3, (6.4, 4.2)),
    ("de_inf_flamethrower", 4.10, 4.60, 6.5, 4.3, (6.3, 4.4)),
    ("de_inf_at",           3.65, 4.70, 6.5, 4.3, (5.8, 4.5)),
    ("de_inf_rifle_squad",  2.60, 3.35, 5.5, 3.6, (5.6, 4.2)),
    ("de_inf_mg42_team",    3.25, 3.10, 5.5, 3.3, None),
    ("de_pak40",            3.55, 1.48, 6.8, 1.3, None),
    ("de_pak40",            3.45, 4.25, 6.8, 4.3, None),
]
for u, c, r, fc, fr, adv in de_nw_inf:
    add_unit(0, "nw_inf", u, c, r, fc, fr, adv, radius=3.4)

# 2. Central Sector (Rathausplatz / City Church, Central Bridge 3 & Harbor Bridge 4 West)
de_center_armor = [
    ("de_tiger1_e",     7.85, 7.65, 11.2, 7.6, (10.2, 8.6)),  # Heavy Tiger I holding Rathausplatz!
    ("de_tiger1_e",     7.55, 7.95,  8.5, 5.2, (8.4, 4.8)),   # Second Tiger I on Rathausplatz south
    ("de_sturmpanzer4", 8.20, 7.55, 11.4, 7.8, (10.5, 8.2)),  # Brummbär urban assault gun on plaza!
    ("de_pz4_h",        6.45, 6.42,  8.2, 5.2, (8.2, 5.1)),   # Panzer IV at Central Stone Bridge 3
    ("de_stug3_g",      6.32, 7.15,  8.2, 5.2, (8.0, 5.3)),   # StuG III supporting Bridge 3
    ("de_pz4_h",        9.35, 8.95, 11.8, 7.2, (11.5, 7.3)),  # Panzer IV facing Harbor Pier Bridge 4
    ("de_stug3_g",      8.65, 9.25, 11.6, 7.6, (11.2, 7.8)),  # StuG III on Rathausplatz-Harbor avenue
    ("de_pz4_h",        5.35, 6.88,  8.0, 6.5, (7.6, 7.2)),   # Reserve Panzer in Central Ruins
    ("de_sdkfz251_1",   7.90, 8.15, 11.2, 7.8, (9.8, 8.6)),   # Halftrack on Rathausplatz
    ("de_sdkfz251_1",   6.25, 8.35,  9.5, 8.8, (8.8, 9.2)),   # Halftrack on central spine
]
for u, c, r, fc, fr, adv in de_center_armor:
    add_unit(0, "center_armor", u, c, r, fc, fr, adv, radius=4.8)

de_center_inf = [
    ("de_inf_command",      7.65, 7.55, 10.5, 7.5, None),
    ("de_inf_rifle_squad",  6.70, 6.20,  8.4, 5.0, (8.1, 5.1)),  # Bridge 3 assault squad
    ("de_inf_engineer",     6.48, 6.65,  8.4, 5.0, (7.8, 5.3)),
    ("de_inf_hmg_team",     6.88, 6.65,  8.8, 5.6, None),
    ("de_inf_rifle_squad",  8.15, 7.25, 10.8, 7.4, (9.8, 8.5)),  # Rathausplatz north-east edge
    ("de_inf_rifle_squad",  8.40, 7.85, 11.4, 7.8, (10.6, 8.1)), # Pushing toward Harbor Bridge 4
    ("de_inf_rifle_squad",  9.70, 8.75, 11.8, 7.1, (11.6, 7.0)), # Bridge 4 west bridgehead
    ("de_inf_engineer",     9.45, 9.15, 11.8, 7.4, (11.2, 7.5)),
    ("de_inf_flamethrower", 9.20, 8.75, 11.6, 7.6, (10.9, 8.0)),
    ("de_inf_hmg_team",     8.95, 8.45, 11.8, 7.8, None),
    ("de_inf_mg42_team",    7.55, 8.40, 10.5, 9.0, None),
    ("de_inf_at",           8.35, 8.20, 11.4, 7.8, (9.6, 8.8)),
    ("de_inf_at",           6.25, 7.65,  8.6, 5.8, (7.2, 6.2)),
    ("de_inf_sniper",       7.15, 7.45, 10.8, 7.5, None),
    ("de_inf_rifle_squad",  5.55, 7.45,  8.2, 7.5, (7.8, 7.8)),
    ("de_inf_rifle_squad",  4.65, 6.55,  7.6, 6.5, (6.8, 6.9)),
    ("de_pak40",            6.55, 6.82,  8.2, 5.1, None),        # Covering Central Stone Bridge 3
    ("de_pak40",            9.05, 9.20, 11.8, 7.3, None),        # Covering Harbor Pier Bridge 4
]
for u, c, r, fc, fr, adv in de_center_inf:
    add_unit(0, "center_inf", u, c, r, fc, fr, adv, radius=3.4)

# 3. South-West Sector (SW Green Camp B14, Tank Farm & Bridges 5 / 6 West)
de_sw_armor = [
    ("de_panther_g",   4.65, 10.28,  7.8,  9.9, (7.4, 10.0)),  # Facing Lower Steel Bridge 5
    ("de_pz4_h",       3.75, 10.22,  7.8,  9.9, (7.1, 10.2)),
    ("de_jgdpz38t",    4.95, 13.52,  8.2, 12.6, (7.4, 12.8)),  # Hetzer facing South-Mid Bridge 6
    ("de_pz4_h",       4.10, 13.72,  8.2, 12.6, (7.6, 12.5)),
    ("de_jgdpz38t",    2.95, 10.55,  6.5, 10.1, (6.2, 10.1)),
    ("de_sdkfz222",    2.65, 13.85,  6.5, 13.2, (5.5, 13.4)),
]
for u, c, r, fc, fr, adv in de_sw_armor:
    add_unit(0, "sw_armor", u, c, r, fc, fr, adv, radius=4.8)

de_sw_inf = [
    ("de_inf_rifle_squad",   5.15, 10.18, 7.8, 10.0, (7.2, 10.0)),
    ("de_inf_rifle_squad",   4.90, 10.50, 7.8, 10.2, (7.0, 10.4)),
    ("de_inf_mg42_team",     4.55, 10.65, 7.8, 10.2, None),
    ("de_inf_rifle_squad",   5.20, 13.42, 8.2, 12.6, (7.2, 12.9)),
    ("de_inf_rifle_squad",   4.45, 13.65, 8.2, 12.8, (6.9, 13.1)),
    ("de_inf_mg42_team",     4.75, 13.25, 8.0, 12.6, None),
    ("de_inf_at",            5.05, 13.78, 8.2, 12.8, (6.8, 13.2)),
    ("de_inf_mortar_medium", 3.25, 10.90, 8.0, 10.8, None),
    ("de_inf_mortar_medium", 3.15, 13.45, 8.5, 12.6, None),
]
for u, c, r, fc, fr, adv in de_sw_inf:
    add_unit(0, "sw_inf", u, c, r, fc, fr, adv, radius=3.4)

# 4. German Rear Fire Support & Staging (Station Apron, NW & SW Camps)
de_arty = [
    ("de_pzwerfer42", 2.05, 1.80, 10.0, 2.6, None),   # NW Red Camp rocket artillery
    ("de_wespe",      1.85, 2.25,  9.5, 2.8, None),
    ("de_grw42",      3.15, 6.20,  9.5, 4.5, None),   # Station Hall apron heavy mortar
    ("de_grw42",      3.45, 6.65, 11.5, 7.5, None),
    ("de_pzwerfer42", 1.90, 13.75, 9.5, 12.5, None),  # SW Green Camp rocket artillery
    ("de_wespe",      2.35, 13.55, 9.5, 12.5, None),
    ("de_opel_blitz", 1.65, 1.55,  5.0, 1.8, None),
    ("de_opel_blitz", 1.60, 13.95, 5.0, 13.5, None),
]
for u, c, r, fc, fr, adv in de_arty:
    add_unit(0, "arty", u, c, r, fc, fr, adv, radius=4.8)


# ==============================================================================
# SOVIET RED ARMY (Player 1): North Works, Roundhouse, East Harbor & South Works
# ==============================================================================

# 1. North Works Stronghold (North Factory Yards, Bridge 1 East & Bridge 3 North)
su_north_armor = [
    ("su_is2",         8.95, 2.75, 5.5, 1.6, (6.5, 1.6)),   # Heavy IS-2 at North Works Star 1!
    ("su_is2",         8.55, 2.95, 6.8, 5.5, (7.4, 5.4)),   # Second IS-2 covering Central Bridge 3
    ("su_isu152",      9.35, 2.85, 6.5, 4.2, (7.6, 4.5)),   # Heavy ISU-152 assault gun!
    ("su_t34_85_1944", 6.65, 1.25, 4.5, 1.2, (4.8, 1.3)),   # T-34/85 defending North Bridge 1
    ("su_t34_76_1943", 6.55, 2.05, 4.5, 1.5, (5.2, 1.6)),
    ("su_t34_85_1944", 6.45, 4.25, 4.2, 4.4, (4.4, 4.5)),   # T-34/85 defending Upper Steel Bridge 2
    ("su_t34_76_1943", 7.35, 4.75, 5.0, 4.5, (5.5, 4.5)),
    ("su_t34_85_1944", 7.85, 5.35, 6.5, 6.5, (6.9, 6.2)),   # T-34/85 defending Central Stone Bridge 3
    ("su_t34_76_1943", 8.45, 5.15, 6.5, 6.5, (7.2, 6.0)),
]
for u, c, r, fc, fr, adv in su_north_armor:
    add_unit(1, "north_armor", u, c, r, fc, fr, adv, radius=4.8)

su_north_inf = [
    ("su_inf_rifle_squad",  6.35, 1.15, 4.2, 1.2, (5.2, 1.2)),
    ("su_inf_engineer",     6.80, 1.55, 4.5, 1.3, (5.5, 1.4)),
    ("su_inf_hmg_team",     6.75, 2.35, 4.8, 2.0, None),
    ("su_inf_rifle_squad",  6.15, 4.18, 4.0, 4.4, (4.8, 4.4)),
    ("su_inf_at",           6.70, 4.38, 4.2, 4.4, (5.4, 4.4)),
    ("su_inf_rifle_squad",  7.75, 5.55, 6.4, 6.5, (6.8, 6.3)),  # Bridge 3 north bridgehead
    ("su_inf_flamethrower", 8.05, 5.45, 6.4, 6.5, (7.1, 6.2)),
    ("su_inf_hmg_team",     8.25, 5.05, 6.8, 6.2, None),
    ("su_inf_rifle_squad",  8.75, 2.60, 6.0, 2.4, (7.4, 2.8)),
    ("su_inf_rifle_squad",  9.25, 3.05, 7.2, 4.6, (8.2, 4.6)),
    ("su_inf_mg_team",      9.45, 2.55, 6.5, 2.6, None),
    ("su_inf_at",           8.60, 3.25, 6.8, 4.8, (7.8, 4.6)),
    ("su_inf_rifle_squad", 10.65, 4.10, 7.5, 4.8, (9.0, 4.8)),
    ("su_inf_mg_team",      7.65, 3.15, 5.5, 2.6, None),
    ("su_zis3",             6.95, 1.35, 4.2, 1.2, None),        # Covering Bridge 1
    ("su_zis3",             8.15, 5.18, 6.4, 6.5, None),        # Covering Bridge 3
]
for u, c, r, fc, fr, adv in su_north_inf:
    add_unit(1, "north_inf", u, c, r, fc, fr, adv, radius=3.4)

# 2. East Harbor & Roundhouse Sector (North Quay, Freighter Berth, South Quay & Bridge 4 East)
su_harbor_armor = [
    ("su_t34_85_1944", 11.75, 6.88,  9.5, 8.6, (9.8, 8.6)),   # T-34/85 at Harbor Pier Bridge 4 north quay!
    ("su_kv1s",        12.25, 7.05,  9.5, 8.6, (10.4, 8.2)),  # Heavy KV-1S on North Harbor Quay!
    ("su_t34_85_1944", 13.15, 7.25, 10.5, 8.2, (11.6, 7.2)),  # T-34/85 beside freighter berth!
    ("su_su85",        11.65, 8.55,  8.2, 7.8, (9.5, 8.8)),   # SU-85 on South Harbor Quay!
    ("su_t34_85_1944", 12.25, 8.72,  8.5, 8.2, (9.9, 8.9)),   # T-34/85 at Harbor Star 3!
    ("su_su85",        13.25, 9.15, 10.0, 8.5, (11.5, 8.7)),
    ("su_ba64b",       14.25, 7.55, 11.0, 7.4, (12.4, 7.2)),  # Armored car on east quay
    ("su_m3a1_scout",  10.85, 6.72,  8.0, 7.5, (10.2, 7.2)),
    ("su_m3a1_scout",  12.65, 5.95,  9.5, 5.5, (11.0, 6.0)),
]
for u, c, r, fc, fr, adv in su_harbor_armor:
    add_unit(1, "harbor_armor", u, c, r, fc, fr, adv, radius=4.8)

su_harbor_inf = [
    ("su_inf_command",     12.45, 7.25,  9.5, 8.5, None),
    ("su_inf_rifle_squad", 11.55, 7.12,  9.5, 8.8, (10.2, 8.5)), # Harbor Bridge 4 north guard
    ("su_inf_rifle_squad", 12.65, 7.32,  9.8, 8.2, (11.4, 7.4)), # North quay freighter guard
    ("su_inf_hmg_team",    12.05, 7.22,  9.5, 8.6, None),
    ("su_inf_rifle_squad", 10.65, 8.45,  8.2, 7.8, (9.2, 8.8)),  # South quay west guard
    ("su_inf_rifle_squad", 12.15, 8.85,  8.8, 8.4, (10.2, 8.8)), # Harbor Star 3 garrison
    ("su_inf_rifle_squad", 13.45, 9.25, 10.2, 8.8, (11.8, 8.8)),
    ("su_inf_mg_team",     11.45, 8.75,  8.5, 8.2, None),
    ("su_inf_mg_team",     13.75, 7.45, 10.5, 7.8, None),
    ("su_inf_at",          11.85, 6.75,  9.5, 8.6, (10.8, 7.6)),
    ("su_inf_at",          11.25, 8.65,  8.2, 8.2, (9.6, 8.9)),
    ("su_inf_sniper",      11.95, 8.45,  8.0, 7.8, None),
    ("su_zis3",            12.10, 6.85,  9.5, 8.6, None),        # Harbor Bridge 4 AT gun
    ("su_zis3",            11.75, 8.95,  8.2, 8.2, None),        # South Quay AT gun
]
for u, c, r, fc, fr, adv in su_harbor_inf:
    add_unit(1, "harbor_inf", u, c, r, fc, fr, adv, radius=3.4)

# 3. South Works & South-East Sector (Star 4, South Factory Yards & Bridges 5 / 6 East)
su_south_armor = [
    ("su_is2",         8.65, 12.40, 5.5, 12.8, (6.8, 12.9)),  # Heavy IS-2 at South Works Star 4!
    ("su_t34_85_1944", 7.15,  9.95, 4.5, 10.2, (5.2, 10.2)),  # Defending Lower Steel Bridge 5
    ("su_t34_76_1943", 7.75, 10.45, 5.0, 10.2, (5.6, 10.1)),
    ("su_t34_85_1944", 7.05, 12.95, 4.5, 13.5, (5.1, 13.4)),  # Defending South-Mid Bridge 6
    ("su_t34_76_1943", 8.25, 12.60, 5.5, 13.2, (6.4, 13.1)),
    ("su_t34_76_1943", 8.65, 14.90, 5.5, 15.2, (6.5, 15.2)),  # Guarding South-Edge Bridge 7
    ("su_su76m",       9.35, 11.45, 6.5, 10.5, (7.6, 10.6)),
    ("su_su76m",      10.65, 13.45, 7.5, 12.5, (8.8, 12.5)),
]
for u, c, r, fc, fr, adv in su_south_armor:
    add_unit(1, "south_armor", u, c, r, fc, fr, adv, radius=4.8)

su_south_inf = [
    ("su_inf_rifle_squad",   6.95, 10.15, 4.5, 10.2, (5.4, 10.2)),
    ("su_inf_rifle_squad",   6.90, 13.15, 4.5, 13.5, (5.3, 13.4)),
    ("su_inf_engineer",      7.45, 12.80, 4.8, 13.4, (6.0, 13.2)),
    ("su_inf_rifle_squad",   8.45, 12.20, 6.0, 11.5, (7.2, 11.6)),
    ("su_inf_rifle_squad",   8.90, 12.55, 6.2, 12.8, (7.4, 12.8)),
    ("su_inf_rifle_squad",   8.25, 14.75, 5.8, 15.2, (6.6, 15.1)),
    ("su_inf_mg_team",       7.35, 10.35, 4.8, 10.2, None),
    ("su_inf_mg_team",       7.35, 13.45, 4.8, 13.4, None),
    ("su_inf_at",            7.55, 11.45, 5.0, 10.5, (6.6, 10.6)),
    ("su_inf_at",            8.45, 12.90, 5.5, 13.2, (7.0, 13.1)),
    ("su_inf_mortar_medium", 10.25, 12.40, 6.0, 11.5, None),
    ("su_inf_mortar_medium", 11.85, 13.30, 7.0, 13.0, None),
    ("su_zis3",              7.45,  9.85, 4.5, 10.2, None),   # Covering Bridge 5
    ("su_zis3",              7.40, 12.95, 4.5, 13.5, None),   # Covering Bridge 6
]
for u, c, r, fc, fr, adv in su_south_inf:
    add_unit(1, "south_inf", u, c, r, fc, fr, adv, radius=3.4)

# 4. Soviet Rear Artillery & Staging (NE Blue Camp O2, Roundhouse Fringe & SE Yellow Camp O14)
su_arty = [
    ("su_bm13", 14.35,  1.85, 7.5,  7.5, None),   # NE Blue Camp Katyusha
    ("su_m30",  14.10,  2.25, 7.5,  7.5, None),
    ("su_pm38", 13.35,  3.15, 7.0,  5.5, None),
    ("su_bm13", 14.35, 13.65, 7.5,  8.5, None),   # SE Yellow Camp Katyusha
    ("su_m30",  14.05, 13.35, 7.5,  8.5, None),
    ("su_pm38", 12.85, 13.15, 7.0, 11.5, None),
    ("su_zis5", 14.55,  1.55, 11.0, 2.2, None),
    ("su_zis5", 14.55, 13.95, 11.0, 13.2, None),
]
for u, c, r, fc, fr, adv in su_arty:
    add_unit(1, "arty", u, c, r, fc, fr, adv, radius=4.8)


# ==============================================================================
# SCRIPTED TRIGGERS: Facing at t=0, artillery opening, bridge assaults
# ==============================================================================
def face_actions() -> list[dict]:
    acts = []
    for u in UNITS:
        px, py = u["pos"]
        fx, fy = u["face"]
        dx, dy = fx - px, fy - py
        dist = max(1e-3, math.hypot(dx, dy))
        tx = round(px + (dx / dist) * 2.5)
        ty = round(py + (dy / dist) * 2.5)
        sp = place_marker(f"face_{u['name']}", (tx, ty))
        acts.append({"do": "order", "group": u["name"], "to": sp, "order": "move"})
    return acts


def advance_actions(owner: int, roles: tuple[str, ...]) -> list[dict]:
    acts = []
    for u in UNITS:
        if u["owner"] == owner and u["role"] in roles and u["advance"] is not None:
            sp = place_marker(f"adv_{u['name']}", u["advance"])
            acts.append({"do": "order", "group": u["name"], "to": sp, "order": "advance"})
    return acts


def barrage_actions() -> list[dict]:
    de_targets = [g(8.9, 2.7), g(11.9, 7.0), g(12.2, 8.7), g(8.7, 12.4)]
    su_targets = [g(7.8, 7.7), g(6.5, 6.4), g(4.2, 4.4), g(4.8, 10.3)]
    acts = []
    de_guns = [u for u in UNITS if u["owner"] == 0 and u["unit"] in ("de_pzwerfer42", "de_wespe", "de_grw42", "de_inf_mortar_medium")]
    su_guns = [u for u in UNITS if u["owner"] == 1 and u["unit"] in ("su_bm13", "su_m30", "su_pm38", "su_inf_mortar_medium")]
    for i, u in enumerate(de_guns):
        sp = place_marker(f"bar_{u['name']}", de_targets[i % len(de_targets)])
        acts.append({"do": "barrage", "group": u["name"], "at": sp, "radius_m": 22, "salvos": 2})
    for i, u in enumerate(su_guns):
        sp = place_marker(f"bar_{u['name']}", su_targets[i % len(su_targets)])
        acts.append({"do": "barrage", "group": u["name"], "at": sp, "radius_m": 22, "salvos": 2})
    return acts


triggers = [
    (
        "deploy",
        0,
        "Battle for Factory City: German forces face the Red Army across the canals!",
        [{"do": "camera", "at": place_marker("cam_start", g(8.4, 7.6))}] + face_actions(),
    ),
    (
        "opening_fire",
        6,
        "Artillery and rocket launchers open fire across the canals!",
        barrage_actions(),
    ),
    (
        "bridge_assault",
        16,
        "Armor and infantry storm the canal bridges and harbor quays!",
        advance_actions(0, ("nw_armor", "center_armor", "sw_armor"))
        + advance_actions(1, ("north_armor", "harbor_armor", "south_armor")),
    ),
    (
        "street_fight",
        28,
        "Infantry and engineers advance through the ruins and factory yards!",
        advance_actions(0, ("nw_inf", "center_inf", "sw_inf"))
        + advance_actions(1, ("north_inf", "harbor_inf", "south_inf")),
    ),
]


def toml_value(v) -> str:
    if isinstance(v, str):
        return '"' + v + '"'
    if isinstance(v, bool):
        return "true" if v else "false"
    return str(v)


def main() -> None:
    counts: dict[int, dict[str, int]] = {0: {}, 1: {}}
    for u in UNITS:
        counts[u["owner"]][u["unit"]] = counts[u["owner"]].get(u["unit"], 0) + 1

    lines = [
        "# Urban demo battle on `factory_city`: German Wehrmacht (player 0, west &",
        "# Rathausplatz) vs. Soviet Red Army (player 1, north works, harbor & south works).",
        "#",
        "#   just battle factory_city/urban_clash",
        "#",
        "# GENERATED by `python3 tools/battle_factory_city.py`; change that script,",
        "# not this file. Format: docs/MISSIONS.md.",
        "#",
    ]
    for owner, label in ((0, "German"), (1, "Soviet")):
        total = sum(counts[owner].values())
        lines.append(f"# {label} units ({total} total):")
        for uid, n in sorted(counts[owner].items()):
            lines.append(f"#   {n:3d} {uid}")
    lines += [
        "",
        "[mission]",
        'title = "Battle: Factory City"',
        "player = 0",
        "elimination = false",
        "",
        "[[computer]]",
        "player = 1",
        'difficulty = "passive"',
        "",
    ]
    for u in UNITS:
        lines += [
            "[[group]]",
            f'name = "{u["name"]}"',
            f"owner = {u['owner']}",
            f'unit = "{u["unit"]}"',
            f"position_m = [{u['pos'][0]}, {u['pos'][1]}]",
            "",
        ]
    for name, (x, y) in SPAWNS.items():
        lines += [
            "[[spawn]]",
            f'name = "{name}"',
            f"position_m = [{x}, {y}]",
            "",
        ]
    for tid, delay_s, text, actions in triggers:
        lines += [
            "[[trigger]]",
            f'id = "{tid}"',
            'when = "time"',
            f"delay_s = {delay_s}",
            "actions = [",
        ]
        if text:
            lines.append(f'  {{ do = "text", text = "{text}" }},')
        for a in actions:
            body = ", ".join(f"{k} = {toml_value(v)}" for k, v in a.items())
            lines.append(f"  {{ {body} }},")
        lines += ["]", ""]

    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\n".join(lines).rstrip() + "\n", encoding="utf-8")
    de_n = sum(counts[0].values())
    su_n = sum(counts[1].values())
    print(f"wrote {OUT.relative_to(ROOT)}: {len(UNITS)} units ({de_n} DE vs {su_n} SU), {len(SPAWNS)} waypoints, {len(triggers)} triggers")


if __name__ == "__main__":
    main()
