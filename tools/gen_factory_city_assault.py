#!/usr/bin/env python3
"""Generates the cinematic urban assault trailer scene `data/trailer/factory_city_assault.toml`.

Narrative:
- Soviet Red Army (owner 1, passive computer) occupies Factory City: infantry
  garrison key buildings (City Hall, brick blocks, quay warehouses, factory
  halls), outnumbered tanks defend major intersections and bridges, and only a
  few guns (2 ZiS-3 AT guns + 1 PM-38 mortar) support the defense.
- German Wehrmacht (owner 0) penetrates into the city in overwhelming force
  from the west, northwest, and southwest: heavy & medium tank spearheads
  (Tiger I, Panther G, Panzer IV H, StuG III G, Hetzer, halftracks) seize the
  bridges and crossroads, 2 Sturmtigers shell Soviet strongpoints with 380 mm
  rockets, Nebelwerfer & Wespe artillery pound the defenses, and German
  infantry storm and occupy buildings.

Usage:
    python3 tools/gen_factory_city_assault.py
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
OUT = ROOT / "data/trailer/factory_city_assault.toml"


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

PASSABLE_KINDS = {
    "env_rail_track",
    "env_rubble_patch",
    "env_bush_urban",
    "env_pipe_bridge",
    "env_quay_wall",
}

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
        hl, hw = HALF_DIMS.get(kind, (30.0, 7.0))
        hl += 4.0
        hw += 2.0
    else:
        hl, hw = HALF_DIMS.get(kind, (8.0, 6.0))
    OBSTACLES.append((x, y, hdg, hl, hw))

PLACED: list[tuple[float, float, float]] = []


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
        if math.hypot(x - px, y - py) < r + pr + 1.6:
            return True
    return False


def free_spot(x: float, y: float, r: float) -> tuple[int, int]:
    for ring in range(0, 70, 2):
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


def marker(name: str, xy: tuple[float, float]) -> str:
    SPAWNS[name] = (round(xy[0]), round(xy[1]))
    return name


def add(
    owner: int,
    role: str,
    unit: str,
    pos: tuple[float, float],
    face: tuple[float, float],
    wave1: tuple[float, float] | None = None,
    wave2: tuple[float, float] | None = None,
    radius: float = 4.6,
) -> dict:
    key = f"{'de' if owner == 0 else 'su'}_{role}"
    COUNTERS[key] = COUNTERS.get(key, 0) + 1
    name = f"{key}_{COUNTERS[key]:02d}"
    px, py = free_spot(pos[0], pos[1], radius)
    u = {
        "name": name,
        "owner": owner,
        "role": role,
        "unit": unit,
        "pos": (px, py),
        "face": (round(face[0]), round(face[1])),
        "wave1": (round(wave1[0]), round(wave1[1])) if wave1 else None,
        "wave2": (round(wave2[0]), round(wave2[1])) if wave2 else None,
    }
    UNITS.append(u)
    return u


# =============================================================================
# GERMAN WEHRMACHT (owner = 0) — OVERWHELMING ASSAULT FORCE PENETRATING CITY
# =============================================================================

# --- 2 STURMTIGERS (center-west avenue & NW bridge approach) -----------------
# Index 0: rolls into central avenue and shells City Hall (-28.8, -49.9) & brick block (-85.8, -98.6)
add(0, "sturmtiger", "de_sturmtiger", (-178, -50), (-40, -55), radius=5.4)
# Index 1: west of northern steel arch bridge, shells quay warehouse (-129.3, -305.9) across the canal
add(0, "sturmtiger", "de_sturmtiger", (-240, -252), (-129, -306), radius=5.4)

# --- CENTRAL ARMORED SPEARHEAD (Station -> Rathausplatz -> Central Bridge) ---
add(0, "center_armor", "de_tiger1_e", (-172, -30), (-30, -45), wave1=(-68, -42), wave2=(-25, -165), radius=5.2)
add(0, "center_armor", "de_tiger1_e", (-185, -75), (-40, -60), wave1=(-78, -68), wave2=(-45, -175), radius=5.2)
add(0, "center_armor", "de_tiger1_e", (-162, 12), (-25, -25), wave1=(-55, -18), wave2=(35, -35), radius=5.2)
add(0, "center_armor", "de_panther_g", (-210, -25), (-35, -40), wave1=(-95, -48), wave2=(15, -155), radius=5.0)
add(0, "center_armor", "de_panther_g", (-215, -88), (-45, -75), wave1=(-112, -88), wave2=(-50, -195), radius=5.0)
add(0, "center_armor", "de_pz4_h", (-150, -52), (-30, -50), wave1=(-48, -50), wave2=(60, -20), radius=4.8)
add(0, "center_armor", "de_pz4_h", (-168, -96), (-60, -110), wave1=(-95, -118), wave2=(-32, -182), radius=4.8)
add(0, "center_armor", "de_pz4_h", (-235, -12), (-30, -30), wave1=(-110, -25), wave2=(85, 5), radius=4.8)
add(0, "center_armor", "de_stug3_g", (-192, 22), (-40, -15), wave1=(-88, 12), wave2=(40, 22), radius=4.6)
add(0, "center_armor", "de_stug3_g", (-230, -65), (-45, -60), wave1=(-120, -62), wave2=(10, -55), radius=4.6)
add(0, "center_armor", "de_jgdpz38t", (-248, -32), (-50, -45), wave1=(-135, -35), wave2=(-15, -20), radius=4.4)
add(0, "center_armor", "de_sdkfz251_1", (-228, 8), (-40, -20), wave1=(-118, -5), wave2=(-20, -30), radius=4.4)
add(0, "center_armor", "de_sdkfz251_1", (-258, -58), (-55, -55), wave1=(-142, -52), wave2=(-50, -70), radius=4.4)
add(0, "center_armor", "de_sdkfz222", (-145, -10), (-25, -30), wave1=(-38, -22), wave2=(110, -10), radius=4.2)

# --- NORTH-WEST ARMORED SPEARHEAD (across Steel Bridge North -204, -229) -----
add(0, "nw_armor", "de_panther_g", (-242, -234), (-140, -210), wave1=(-138, -215), wave2=(-45, -210), radius=5.0)
add(0, "nw_armor", "de_panther_g", (-260, -220), (-140, -210), wave1=(-150, -205), wave2=(-10, -220), radius=5.0)
add(0, "nw_armor", "de_pz4_h", (-282, -236), (-150, -215), wave1=(-165, -220), wave2=(-65, -245), radius=4.8)
add(0, "nw_armor", "de_pz4_h", (-295, -255), (-155, -220), wave1=(-172, -232), wave2=(-85, -270), radius=4.8)
add(0, "nw_armor", "de_stug3_g", (-275, -278), (-145, -235), wave1=(-158, -242), wave2=(-55, -280), radius=4.6)
add(0, "nw_armor", "de_sdkfz251_1", (-310, -235), (-165, -220), wave1=(-182, -225), wave2=(-105, -230), radius=4.4)
add(0, "nw_armor", "de_sdkfz222", (-248, -206), (-135, -200), wave1=(-122, -198), wave2=(-20, -185), radius=4.2)
# Far-north bridge flankers (-163, -436)
add(0, "nw_armor", "de_pz4_h", (-212, -435), (-80, -420), wave1=(-105, -425), wave2=(-35, -365), radius=4.8)
add(0, "nw_armor", "de_stug3_g", (-235, -428), (-85, -420), wave1=(-118, -418), wave2=(-55, -350), radius=4.6)

# --- SOUTH-WEST ARMORED SPEARHEAD (across Steel Bridge South -127, 133) ------
add(0, "sw_armor", "de_panther_g", (-168, 134), (-55, 118), wave1=(-65, 118), wave2=(15, 65), radius=5.0)
add(0, "sw_armor", "de_pz4_h", (-188, 142), (-60, 120), wave1=(-78, 126), wave2=(45, 85), radius=4.8)
add(0, "sw_armor", "de_pz4_h", (-205, 126), (-60, 118), wave1=(-88, 115), wave2=(-15, 45), radius=4.8)
add(0, "sw_armor", "de_stug3_g", (-222, 138), (-65, 120), wave1=(-98, 130), wave2=(85, 55), radius=4.6)
add(0, "sw_armor", "de_jgdpz38t", (-182, 112), (-60, 110), wave1=(-72, 102), wave2=(125, 25), radius=4.4)
add(0, "sw_armor", "de_sdkfz251_1", (-238, 132), (-70, 120), wave1=(-105, 124), wave2=(-5, 75), radius=4.4)

# --- GERMAN INFANTRY (occupying NW brick blocks + storming center & bridges) -
# Indices 0..2 of de_inf_rifle_squad are placed right beside the NW brick blocks
# so trailer_shots.gd garrisons them into (-263.7, -350.7), (-297.6, -318.7), (-331.5, -286.7)!
add(0, "nw_garrison", "de_inf_rifle_squad", (-268, -334), (-140, -290), radius=3.4)
add(0, "nw_garrison", "de_inf_rifle_squad", (-302, -302), (-150, -270), radius=3.4)
add(0, "nw_garrison", "de_inf_rifle_squad", (-326, -270), (-160, -250), radius=3.4)
# Index 3 of de_inf_rifle_squad: near Station Vault (-367.4, -78.1) -> garrisons station!
add(0, "station_garrison", "de_inf_rifle_squad", (-342, -74), (-120, -60), radius=3.4)
# Assault rifle squads (indices 4..11): push into Rathausplatz, bridges, and forward houses!
add(0, "center_inf", "de_inf_rifle_squad", (-138, -72), (-30, -55), wave1=(-72, -82), wave2=(-35, -62), radius=3.4)
add(0, "center_inf", "de_inf_rifle_squad", (-142, -34), (-25, -45), wave1=(-48, -42), wave2=(-10, -48), radius=3.4)
add(0, "center_inf", "de_inf_rifle_squad", (-158, 4), (-25, -20), wave1=(-58, -12), wave2=(20, -25), radius=3.4)
add(0, "nw_inf", "de_inf_rifle_squad", (-232, -246), (-130, -220), wave1=(-142, -230), wave2=(-75, -245), radius=3.4)
add(0, "nw_inf", "de_inf_rifle_squad", (-238, -214), (-130, -210), wave1=(-135, -205), wave2=(-45, -215), radius=3.4)
add(0, "sw_inf", "de_inf_rifle_squad", (-162, 122), (-55, 118), wave1=(-74, 118), wave2=(-15, 65), radius=3.4)
add(0, "sw_inf", "de_inf_rifle_squad", (-172, 148), (-55, 125), wave1=(-72, 135), wave2=(35, 95), radius=3.4)
add(0, "center_inf", "de_inf_rifle_squad", (-198, -42), (-35, -50), wave1=(-88, -50), wave2=(-25, -145), radius=3.4)

# German engineers, flamethrowers, MG42 teams, Panzerschreck, command
add(0, "center_inf", "de_inf_engineer", (-148, -82), (-50, -90), wave1=(-80, -92), wave2=(-38, -110), radius=3.4)
add(0, "nw_inf", "de_inf_engineer", (-252, -228), (-135, -215), wave1=(-148, -218), wave2=(-65, -235), radius=3.4)
add(0, "center_inf", "de_inf_flamethrower", (-134, -48), (-30, -50), wave1=(-55, -52), wave2=(-20, -55), radius=3.4)
add(0, "sw_inf", "de_inf_flamethrower", (-166, 138), (-55, 122), wave1=(-78, 124), wave2=(-20, 40), radius=3.4)
add(0, "nw_garrison", "de_inf_mg42_team", (-255, -342), (-135, -295), radius=3.2)
add(0, "center_inf", "de_inf_mg42_team", (-156, -62), (-30, -55), wave1=(-85, -62), wave2=(-40, -68), radius=3.2)
add(0, "center_inf", "de_inf_mg42_team", (-165, -18), (-25, -35), wave1=(-78, -22), wave2=(-15, -32), radius=3.2)
add(0, "nw_inf", "de_inf_mg42_team", (-246, -242), (-130, -220), wave1=(-155, -228), wave2=(-90, -235), radius=3.2)
add(0, "sw_inf", "de_inf_mg42_team", (-178, 130), (-55, 120), wave1=(-86, 122), wave2=(-30, 82), radius=3.2)
add(0, "center_inf", "de_inf_at", (-152, -22), (-25, -35), wave1=(-66, -32), wave2=(-15, -105), radius=3.2)
add(0, "nw_inf", "de_inf_at", (-244, -222), (-135, -210), wave1=(-140, -212), wave2=(-55, -220), radius=3.2)
add(0, "sw_inf", "de_inf_at", (-176, 146), (-55, 125), wave1=(-82, 132), wave2=(15, 78), radius=3.2)
add(0, "center_inf", "de_inf_command", (-206, -55), (-35, -50), wave1=(-110, -55), wave2=(-40, -55), radius=3.2)

# --- GERMAN ARTILLERY & AT SUPPORT (strong fire superiority) -----------------
add(0, "arty", "de_pzwerfer42", (-368, -210), (20, -160), radius=4.8)
add(0, "arty", "de_pzwerfer42", (-385, -195), (20, -160), radius=4.8)
add(0, "arty", "de_wespe", (-380, 155), (40, 20), radius=4.8)
add(0, "arty", "de_wespe", (-398, 172), (40, 20), radius=4.8)
add(0, "arty", "de_grw42", (-335, -155), (-20, -100), radius=4.0)
add(0, "arty", "de_grw42", (-320, 85), (10, -20), radius=4.0)
add(0, "arty", "de_inf_mortar_medium", (-285, -120), (-30, -70), radius=3.6)
add(0, "arty", "de_inf_mortar_medium", (-275, 65), (-20, 40), radius=3.6)
add(0, "at_gun", "de_pak40", (-235, -218), (-130, -210), radius=4.2)
add(0, "at_gun", "de_pak40", (-178, -68), (-35, -60), radius=4.2)


# =============================================================================
# SOVIET RED ARMY (owner = 1) — OCCUPYING THE CITY (OUTNUMBERED, FEW GUNS)
# =============================================================================

# --- SOVIET INFANTRY GARRISONING BUILDINGS (ordered into houses at t = 0.5 s) -
# Indices 0..5 of su_inf_rifle_squad -> 6 key buildings across the city!
# 0: City Hall (-28.8, -49.9)
add(1, "garrison", "su_inf_rifle_squad", (-16, -42), (-160, -55), radius=3.4)
# 1: Central brick block (-85.8, -98.6) right beside the central stone bridge!
add(1, "garrison", "su_inf_rifle_squad", (-88, -82), (-180, -65), radius=3.4)
# 2: Quay warehouse (-129.3, -305.9) overlooking northern steel arch bridge!
add(1, "garrison", "su_inf_rifle_squad", (-136, -290), (-220, -235), radius=3.4)
# 3: North Works factory hall (-25.6, -261.1) overlooking central canal!
add(1, "garrison", "su_inf_rifle_squad", (-34, -248), (-150, -180), radius=3.4)
# 4: North Works warehouse (24.3, -233.6)
add(1, "garrison", "su_inf_rifle_squad", (16, -222), (-100, -150), radius=3.4)
# 5: Damaged factory hall (76.8, -206.1)
add(1, "garrison", "su_inf_rifle_squad", (68, -195), (-60, -120), radius=3.4)

# Soviet MG teams garrisoning City Hall & brick block (indices 0..1 of su_inf_mg_team)
add(1, "garrison_mg", "su_inf_mg_team", (-24, -36), (-160, -50), radius=3.2)
add(1, "garrison_mg", "su_inf_mg_team", (-74, -92), (-180, -70), radius=3.2)

# Street / bridgehead defending Soviet infantry (in open cover / rubble)
add(1, "def_inf", "su_inf_rifle_squad", (-138, -225), (-220, -230), radius=3.4)
add(1, "def_inf", "su_inf_rifle_squad", (-44, -15), (-160, -30), radius=3.4)
add(1, "def_inf", "su_inf_rifle_squad", (-68, 122), (-160, 132), radius=3.4)
add(1, "def_inf", "su_inf_rifle_squad", (140, -18), (-20, -35), wave2=(35, -30), radius=3.4)
add(1, "def_inf", "su_inf_hmg_team", (-118, -218), (-220, -230), radius=3.2)
add(1, "def_inf", "su_inf_hmg_team", (-12, -22), (-150, -40), radius=3.2)
add(1, "def_inf", "su_inf_at", (-56, -152), (-110, -120), radius=3.2)
add(1, "def_inf", "su_inf_at", (-58, 114), (-160, 130), radius=3.2)
add(1, "def_inf", "su_inf_at", (-128, -208), (-220, -230), radius=3.2)

# --- SOVIET ARMOR (outnumbered: 10 tanks holding bridges & intersections) ----
# Rathausplatz & central crossroads defenders
add(1, "def_armor", "su_t34_85_1944", (-8, -38), (-160, -50), radius=4.8)
add(1, "def_armor", "su_t34_76_1943", (-45, -18), (-165, -45), radius=4.8)
add(1, "def_armor", "su_is2", (28, -58), (-140, -55), wave2=(-25, -48), radius=5.2)
# Central stone bridge north head (-58, -138)
add(1, "def_armor", "su_t34_85_1944", (-35, -162), (-85, -110), radius=4.8)
# Northern steel bridge east head (-204, -229)
add(1, "def_armor", "su_t34_76_1943", (-125, -222), (-215, -230), radius=4.8)
add(1, "def_armor", "su_su85", (-95, -232), (-210, -230), radius=4.8)
# Southern steel bridge east crossroads (-127, 133)
add(1, "def_armor", "su_t34_76_1943", (-62, 128), (-155, 134), radius=4.8)
add(1, "def_armor", "su_kv1s", (-32, 108), (-145, 130), radius=5.0)
# Reserve / Harbor counterattack pair
add(1, "res_armor", "su_t34_85_1944", (155, -28), (-20, -40), wave2=(35, -32), radius=4.8)
add(1, "res_armor", "su_is2", (95, -230), (-60, -180), wave2=(-28, -180), radius=5.2)

# --- ONLY A FEW SOVIET GUNS (2 ZiS-3 AT guns + 1 PM-38 mortar = 3 total) -----
add(1, "su_gun", "su_zis3", (-18, -66), (-160, -55), radius=4.0)
add(1, "su_gun", "su_zis3", (-108, -214), (-220, -230), radius=4.0)
add(1, "su_arty", "su_pm38", (82, -262), (-120, -100), radius=3.8)


# =============================================================================
# TRIGGERS & ACTIONS
# =============================================================================
def face_actions() -> list[dict]:
    acts = []
    for u in UNITS:
        px, py = u["pos"]
        fx, fy = u["face"]
        dx, dy = fx - px, fy - py
        d = math.hypot(dx, dy)
        if d < 1e-3:
            continue
        tx = round(px + (dx / d) * 2.5)
        ty = round(py + (dy / d) * 2.5)
        sp = marker(f"face_{u['name']}", (tx, ty))
        acts.append({"do": "order", "group": u["name"], "to": sp, "order": "move"})
    return acts


def wave_actions(owner: int, roles: tuple[str, ...], field: str) -> list[dict]:
    acts = []
    for u in UNITS:
        if u["owner"] == owner and u["role"] in roles and u[field] is not None:
            sp = marker(f"{field}_{u['name']}", u[field])
            acts.append({"do": "order", "group": u["name"], "to": sp, "order": "advance"})
    return acts


def de_barrage(tag: str, targets: list[tuple[float, float]]) -> list[dict]:
    acts = []
    guns = [u for u in UNITS if u["owner"] == 0 and u["role"] == "arty"]
    for i, u in enumerate(guns):
        sp = marker(f"bar_{tag}_{u['name']}", targets[i % len(targets)])
        acts.append({"do": "barrage", "group": u["name"], "at": sp, "radius_m": 22, "salvos": 2})
    return acts


def su_barrage(tag: str, target: tuple[float, float]) -> list[dict]:
    acts = []
    for u in UNITS:
        if u["owner"] == 1 and u["role"] == "su_arty":
            sp = marker(f"bar_{tag}_{u['name']}", target)
            acts.append({"do": "barrage", "group": u["name"], "at": sp, "radius_m": 20, "salvos": 2})
    return acts


# Sturmtiger shelling targets (Soviet-occupied brick block, City Hall, quay warehouse)
st_target_block = marker("st_target_block", (-85.8, -98.6))
st_target_hall = marker("st_target_hall", (-28.8, -49.9))
st_target_quay = marker("st_target_quay", (-129.3, -305.9))
st_target_factory = marker("st_target_factory", (-25.6, -261.1))

triggers = [
    (
        "deploy",
        0,
        "Factory City: Soviet troops hold the city as German forces launch an overwhelming assault.",
        face_actions(),
    ),
    (
        "opening_barrage",
        2,
        "German Nebelwerfer and Wespe artillery open fire on Soviet strongpoints!",
        de_barrage("w1", [(-32, -52), (-86, -98), (-128, -225), (-26, -258), (-55, 122)])
        + su_barrage("su1", (-170, -48)),
    ),
    (
        "sturmtiger_salvo_1",
        2,
        "German Sturmtigers target Soviet-held buildings with 380 mm rockets!",
        [
            {"do": "shell", "group": "de_sturmtiger_01", "at": st_target_hall, "radius_m": 40},
            {"do": "shell", "group": "de_sturmtiger_02", "at": st_target_quay, "radius_m": 45},
        ],
    ),
    (
        "armor_penetration",
        5,
        "German armored spearheads storm the bridges and city intersections!",
        wave_actions(0, ("center_armor", "nw_armor", "sw_armor"), "wave1"),
    ),
    (
        "infantry_assault",
        10,
        "German infantry and engineers advance into the city streets behind the tanks!",
        wave_actions(0, ("center_inf", "nw_inf", "sw_inf"), "wave1"),
    ),
    (
        "second_push",
        24,
        "German tanks push across the central bridge toward the North Works; Soviet reserves counterattack!",
        wave_actions(0, ("center_armor", "nw_armor", "sw_armor"), "wave2")
        + wave_actions(1, ("def_armor", "res_armor", "def_inf"), "wave2"),
    ),
    (
        "sturmtiger_salvo_2",
        32,
        "Sturmtigers shift fire onto City Hall and the North Works factory halls!",
        [
            {"do": "shell", "group": "de_sturmtiger_01", "at": st_target_hall, "radius_m": 45},
            {"do": "shell", "group": "de_sturmtiger_02", "at": st_target_factory, "radius_m": 55},
        ]
        + de_barrage("w2", [(-25, -255), (24, -230), (76, -205), (-28, -50)]),
    ),
    (
        "infantry_mopup",
        36,
        "German infantry clear the central blocks and bridgeheads!",
        wave_actions(0, ("center_inf", "nw_inf", "sw_inf"), "wave2"),
    ),
]


def toml_val(v) -> str:
    if isinstance(v, str):
        return f'"{v}"'
    if isinstance(v, bool):
        return "true" if v else "false"
    return str(v)


def main() -> None:
    counts: dict[int, dict[str, int]] = {0: {}, 1: {}}
    for u in UNITS:
        counts[u["owner"]][u["unit"]] = counts[u["owner"]].get(u["unit"], 0) + 1

    lines = [
        "# Cinematic urban assault on `factory_city` (trailer scene).",
        "# Generated by `python3 tools/gen_factory_city_assault.py`.",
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
        'title = "Factory City Assault"',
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
            body = ", ".join(f"{k} = {toml_val(v)}" for k, v in a.items())
            lines.append(f"  {{ {body} }},")
        lines += ["]", ""]

    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\n".join(lines).rstrip() + "\n", encoding="utf-8")
    de_n = sum(counts[0].values())
    su_n = sum(counts[1].values())
    print(f"wrote {OUT.relative_to(ROOT)}: {len(UNITS)} units ({de_n} DE vs {su_n} SU), {len(SPAWNS)} waypoints, {len(triggers)} triggers")
    # Print unit indices for garrisonable squads so trailer_shots.gd can target them accurately
    for owner, prefix in ((0, "de_inf_rifle_squad"), (0, "de_inf_mg42_team"), (1, "su_inf_rifle_squad"), (1, "su_inf_mg_team")):
        matching = [u for u in UNITS if u["owner"] == owner and u["unit"] == prefix]
        print(f"  owner={owner} {prefix}:")
        for idx, u in enumerate(matching):
            print(f"    [{idx}] {u['name']} at {u['pos']}")


if __name__ == "__main__":
    main()
