#!/usr/bin/env python3
"""Generates the Hollywood combined-arms bridgehead battle on `factory_city`:
`data/trailer/factory_city_bridges.toml`.

Scenario brief:
- Soviet Red Army (owner 1, passive) defends ALL eastern bridgeheads with:
    * EXACTLY 5 tanks (2x T-34-85, 2x T-34-76, 1x IS-2)
    * EXACTLY 5 anti-tank guns (5x ZiS-3, camouflaged in ambush kill zones)
    * Machine-gun nests (5x DZOT log-and-earth MG bunkers, 6x Maxim HMG teams,
      4x DP-28 MG teams) + 9 rifle squads + 4 AT-rifle teams tucked in ruins
      and overlooking buildings on the eastern bank.
- German Wehrmacht (owner 0) advances smartly on ALL 7 canal bridges with:
    * EXACTLY 10 tanks (2x Tiger I, 3x Panther G, 3x Panzer IV H, 2x StuG III G)
    * 8 mortars (4x 120 mm GrW 42 heavy + 4x 81 mm medium mortars) firing HE
      and smoke preparation before the crossing
    * 23 infantry squads/teams (13x rifle squads marching in realistic columns
      and hugging brick walls under fire, 5x MG42 overwatch teams, 3x engineers,
      2x flamethrowers).

Usage:
    python3 tools/gen_factory_city_bridges.py
"""

from __future__ import annotations

import ast
import csv
import math
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MAP = ROOT / "data/maps/factory_city"
SKETCH = ROOT / "data/map_sketches/factory_city.toml"
CATALOG_NEUTRAL = ROOT / "data/catalog/neutral.toml"
OUT = ROOT / "data/trailer/factory_city_bridges.toml"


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
            if seg_dist(x, y, ax, ay, bx, by) < 0.5 * max(aw, bw) + pad:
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
        if abs(dx * fx + dy * fy) < hl + r + 1.2 and abs(dx * rx + dy * ry) < hw + r + 1.2:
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
    raise SystemExit(f"no free spot near ({x:.1f}, {y:.1f})")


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
    stage: tuple[float, float] | None = None,
    stage_order: str = "move",
    cross: tuple[float, float] | None = None,
    cross_order: str = "advance",
    push: tuple[float, float] | None = None,
    radius: float = 4.6,
    camo: bool = False,
    hold_fire: bool = False,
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
        "stage": (round(stage[0]), round(stage[1])) if stage else None,
        "stage_order": stage_order,
        "cross": (round(cross[0]), round(cross[1])) if cross else None,
        "cross_order": cross_order,
        "push": (round(push[0]), round(push[1])) if push else None,
        "camo": camo,
        "hold_fire": hold_fire,
    }
    UNITS.append(u)
    return u


# =============================================================================
# GERMAN WEHRMACHT (owner = 0) — 10 TANKS, 8 MORTARS, 23 INFANTRY UNITS
# Advancing smartly on ALL 7 canal bridges:
#   B1 North Stone   (-163.2, -436.5)  W -> E
#   B2 North Steel   (-204.2, -229.1)  W -> E  (Hero focal bridge #1)
#   B3 Central Stone ( -58.2, -137.6) SW -> NE (Hero focal bridge #2)
#   B4 Harbor Pier   ( 195.8,  -17.3) SW -> NE
#   B5 South Steel   (-126.7,  133.1)  W -> E  (Hero focal bridge #3)
#   B6 South Stone   (-129.3,  335.4)  W -> E
#   B7 Far South     ( -51.8,  459.5)  W -> E
# =============================================================================

# --- EXACTLY 10 GERMAN TANKS -------------------------------------------------
# B1 North Stone (1 tank): Panzer IV H breaches across B1
add(0, "b1_tank", "de_pz4_h", (-260, -438), (-120, -436),
    stage=(-218, -436), stage_order="move", cross=(-115, -436), cross_order="move", push=(-65, -420), radius=4.8)

# B2 North Steel Arch (3 tanks): Tiger I + Pz IV H breach the steel arch; Panther G overwatches then follows!
add(0, "b2_tank", "de_tiger1_e", (-288, -214), (-145, -244),
    stage=(-244, -220), stage_order="move", cross=(-148, -242), cross_order="move", push=(-85, -248), radius=5.2)
add(0, "b2_tank", "de_pz4_h", (-270, -238), (-145, -244),
    stage=(-248, -232), stage_order="move", cross=(-140, -228), cross_order="move", push=(-95, -212), radius=4.8)
add(0, "b2_tank", "de_panther_g", (-318, -222), (-145, -244),
    stage=(-268, -218), stage_order="move", cross=(-166, -246), cross_order="advance", push=(-72, -268), radius=5.0)

# B3 Central Stone Bridge (2 tanks): Tiger I breaches the stone bridge; Panther G supports & crosses!
add(0, "b3_tank", "de_tiger1_e", (-134, -84), (-20, -166),
    stage=(-96, -110), stage_order="move", cross=(-22, -166), cross_order="move", push=(20, -205), radius=5.2)
add(0, "b3_tank", "de_panther_g", (-162, -72), (-20, -166),
    stage=(-112, -98), stage_order="move", cross=(-12, -176), cross_order="move", push=(-15, -225), radius=5.0)

# B4 Harbor Pier Bridge (1 tank): StuG III G pushes onto the harbor pier!
add(0, "b4_tank", "de_stug3_g", (122, 58), (230, -55),
    stage=(156, 22), stage_order="move", cross=(226, -52), cross_order="move", push=(260, -105), radius=4.6)

# B5 South Steel Arch (2 tanks): Panther G + Panzer IV H breach the south steel arch!
add(0, "b5_tank", "de_panther_g", (-216, 152), (-72, 122),
    stage=(-172, 142), stage_order="move", cross=(-76, 122), cross_order="move", push=(-22, 108), radius=5.0)
add(0, "b5_tank", "de_pz4_h", (-242, 144), (-72, 122),
    stage=(-188, 146), stage_order="move", cross=(-72, 134), cross_order="move", push=(-15, 138), radius=4.8)

# B6 South Stone Bridge (1 tank): StuG III G breaches B6!
add(0, "b6_tank", "de_stug3_g", (-220, 358), (-75, 320),
    stage=(-176, 350), stage_order="move", cross=(-82, 322), cross_order="move", push=(-25, 315), radius=4.6)

# --- GERMAN INFANTRY: 13 RIFLE SQUADS (march in 2-file/1-file columns along
#     western streets, hug brick house walls under fire, storm ALL 7 bridges!)
# B1 North Stone (1 squad)
add(0, "b1_inf", "de_inf_rifle_squad", (-288, -448), (-120, -436),
    stage=(-215, -438), stage_order="move", cross=(-118, -440), cross_order="move", push=(-75, -435), radius=3.4)

# B2 North Steel Arch (3 squads — staged along curved approach streets for Hollywood column shots!)
add(0, "b2_inf", "de_inf_rifle_squad", (-318, -194), (-205, -228),
    stage=(-246, -214), stage_order="move", cross=(-152, -238), cross_order="move", push=(-108, -245), radius=3.4)
add(0, "b2_inf", "de_inf_rifle_squad", (-334, -206), (-205, -228),
    stage=(-256, -224), stage_order="move", cross=(-162, -252), cross_order="move", push=(-118, -264), radius=3.4)
add(0, "b2_inf", "de_inf_rifle_squad", (-298, -258), (-205, -228),
    stage=(-244, -238), stage_order="move", cross=(-148, -228), cross_order="move", push=(-98, -220), radius=3.4)

# B3 Central Stone Bridge (3 squads — advancing past Rathausplatz & brick blocks!)
add(0, "b3_inf", "de_inf_rifle_squad", (-164, -52), (-58, -138),
    stage=(-102, -104), stage_order="move", cross=(-26, -162), cross_order="move", push=(4, -182), radius=3.4)
add(0, "b3_inf", "de_inf_rifle_squad", (-112, -52), (-58, -138),
    stage=(-86, -112), stage_order="move", cross=(-16, -158), cross_order="move", push=(16, -172), radius=3.4)
add(0, "b3_inf", "de_inf_rifle_squad", (-182, -88), (-58, -138),
    stage=(-110, -110), stage_order="move", cross=(-34, -170), cross_order="move", push=(-25, -210), radius=3.4)

# B4 Harbor Pier (1 squad)
add(0, "b4_inf", "de_inf_rifle_squad", (98, 76), (225, -50),
    stage=(154, 24), stage_order="move", cross=(228, -56), cross_order="move", push=(252, -92), radius=3.4)

# B5 South Steel Arch (2 squads)
add(0, "b5_inf", "de_inf_rifle_squad", (-248, 166), (-126, 133),
    stage=(-170, 140), stage_order="move", cross=(-78, 120), cross_order="move", push=(-35, 110), radius=3.4)
add(0, "b5_inf", "de_inf_rifle_squad", (-234, 124), (-126, 133),
    stage=(-168, 130), stage_order="move", cross=(-82, 136), cross_order="move", push=(-38, 145), radius=3.4)

# B6 South Stone Bridge (2 squads)
add(0, "b6_inf", "de_inf_rifle_squad", (-254, 370), (-129, 335),
    stage=(-172, 348), stage_order="move", cross=(-84, 320), cross_order="move", push=(-40, 310), radius=3.4)
add(0, "b6_inf", "de_inf_rifle_squad", (-240, 338), (-129, 335),
    stage=(-174, 340), stage_order="move", cross=(-80, 336), cross_order="move", push=(-42, 345), radius=3.4)

# B7 Far South Steel Girder Bridge (1 squad — infantry flanking crossing!)
add(0, "b7_inf", "de_inf_rifle_squad", (-162, 492), (-52, 460),
    stage=(-98, 474), stage_order="move", cross=(-8, 444), cross_order="move", push=(25, 420), radius=3.4)

# --- GERMAN MG42 OVERWATCH (5 teams) + ENGINEERS (3) + FLAMETHROWERS (2) -----
# MG42 #0 -> garrisoned in env_block_brick_b (-85.8, -98.6) overlooking B3!
add(0, "mg_overwatch", "de_inf_mg42_team", (-82, -88), (-30, -168), radius=3.2)
# MG42 #1 -> garrisoned in env_warehouse (-231.7, -453.1) overlooking B1!
add(0, "mg_overwatch", "de_inf_mg42_team", (-224, -445), (-115, -436), radius=3.2)
# MG42 #2 -> western brick ruin overlooking B2 North Steel Arch!
add(0, "mg_overwatch", "de_inf_mg42_team", (-238, -196), (-148, -242), radius=3.2)
# MG42 #3 -> western ruin overlooking B5 South Steel Arch!
add(0, "mg_overwatch", "de_inf_mg42_team", (-164, 102), (-74, 124), radius=3.2)
# MG42 #4 -> western ruin overlooking B6 South Stone!
add(0, "mg_overwatch", "de_inf_mg42_team", (-178, 378), (-80, 330), radius=3.2)

# Assault pioneers & flamethrowers clearing Soviet DZOT bunkers on B2, B3, B5!
add(0, "b2_inf", "de_inf_flamethrower", (-268, -228), (-148, -242),
    stage=(-240, -224), stage_order="move", cross=(-154, -244), cross_order="advance", push=(-118, -248), radius=3.2)
add(0, "b3_inf", "de_inf_flamethrower", (-128, -96), (-30, -168),
    stage=(-92, -112), stage_order="move", cross=(-28, -168), cross_order="advance", push=(-15, -195), radius=3.2)
add(0, "b2_inf", "de_inf_engineer", (-282, -206), (-148, -242),
    stage=(-242, -218), stage_order="move", cross=(-146, -234), cross_order="advance", push=(-102, -236), radius=3.2)
add(0, "b3_inf", "de_inf_engineer", (-146, -98), (-30, -168),
    stage=(-96, -114), stage_order="move", cross=(-22, -162), cross_order="advance", push=(6, -188), radius=3.2)
add(0, "b5_inf", "de_inf_engineer", (-206, 148), (-76, 126),
    stage=(-166, 138), stage_order="move", cross=(-76, 126), cross_order="advance", push=(-35, 122), radius=3.2)

# --- GERMAN MORTAR BATTERIES (4x 120 mm GrW 42 + 4x 81 mm Medium Mortars) ----
# Sheltered west-bank firing positions covering ALL 7 bridgeheads!
add(0, "heavy_mortar", "de_grw42", (-358, -278), (-148, -244), radius=3.8)
add(0, "heavy_mortar", "de_grw42", (-342, -264), (-118, -432), radius=3.8)
add(0, "heavy_mortar", "de_grw42", (-246, -24), (-30, -168), radius=3.8)
add(0, "heavy_mortar", "de_grw42", (-295, 225), (-76, 126), radius=3.8)

# 81 mm medium mortars (indices 0..1 fire SMOKE on B2 & B3 via trailer_shots.gd;
# indices 2..3 fire HE suppression on B5 & B6!)
add(0, "med_mortar", "de_inf_mortar_medium", (-310, -172), (-150, -242), radius=3.4)
add(0, "med_mortar", "de_inf_mortar_medium", (-172, -16), (-28, -166), radius=3.4)
add(0, "med_mortar", "de_inf_mortar_medium", (-248, 198), (-76, 126), radius=3.4)
add(0, "med_mortar", "de_inf_mortar_medium", (-245, 392), (-78, 330), radius=3.4)


# =============================================================================
# SOVIET RED ARMY (owner = 1) — GUARDING ALL EASTERN BRIDGEHEADS
# EXACTLY 5 TANKS + 5 ANTI-TANK GUNS + MG NESTS (DZOT + MAXIM + DP-28) & INFANTRY
# =============================================================================

# --- EXACTLY 5 SOVIET TANKS (camouflaged hull-down behind eastern ruins!) ----
add(1, "su_tank", "su_t34_76_1943", (-98, -434), (-220, -436), radius=4.8, camo=True)     # B1 North Stone
add(1, "su_tank", "su_t34_85_1944", (-134, -242), (-250, -220), radius=4.8, camo=True)    # B2 North Steel Arch
add(1, "su_tank", "su_is2", (-16, -184), (-110, -102), radius=5.2, camo=True)             # B3 Central Stone
add(1, "su_tank", "su_t34_85_1944", (-62, 120), (-180, 144), radius=4.8, camo=True)       # B5 South Steel Arch
add(1, "su_tank", "su_t34_76_1943", (-66, 324), (-180, 350), radius=4.8, camo=True)       # B6 South Stone

# --- EXACTLY 5 SOVIET ANTI-TANK GUNS (5x ZiS-3, camouflaged enfilading bridges)
add(1, "su_atgun", "su_zis3", (-116, -422), (-220, -436), radius=4.0, camo=True)          # B1 North Stone
add(1, "su_atgun", "su_zis3", (-146, -258), (-250, -220), radius=4.0, camo=True)          # B2 North Steel Arch
add(1, "su_atgun", "su_zis3", (-40, -172), (-105, -106), radius=4.0, camo=True)           # B3 Central Stone
add(1, "su_atgun", "su_zis3", (-78, 138), (-180, 144), radius=4.0, camo=True)             # B5 South Steel Arch
add(1, "su_atgun", "su_zis3", (-80, 342), (-180, 350), radius=4.0, camo=True)             # B6 South Stone

# --- SOVIET MG NESTS: 5x DZOT LOG-AND-EARTH BUNKERS (Maschinengewehrnester!) -
add(1, "su_bunker", "su_bunker_dzot", (-122, -444), (-220, -436), radius=4.2)             # B1 North Stone
add(1, "su_bunker", "su_bunker_dzot", (-162, -238), (-250, -220), radius=4.2)             # B2 North Steel Arch
add(1, "su_bunker", "su_bunker_dzot", (-22, -162), (-105, -106), radius=4.2)              # B3 Central Stone
add(1, "su_bunker", "su_bunker_dzot", (-86, 118), (-180, 144), radius=4.2)                # B5 South Steel Arch
add(1, "su_bunker", "su_bunker_dzot", (-86, 318), (-180, 350), radius=4.2)                # B6 South Stone

# --- SOVIET MAXIM HMG NESTS (6x) & DP-28 MG TEAMS (4x) -----------------------
add(1, "su_mg", "su_inf_hmg_team", (-112, -408), (-220, -436), radius=3.2)                # B1 flank ruin
add(1, "su_mg", "su_inf_hmg_team", (-172, -264), (-250, -220), radius=3.2)                # B2 north ruin crossfire
add(1, "su_mg", "su_inf_hmg_team", (-56, -186), (-105, -106), radius=3.2)                 # B3 west-flank ruin
add(1, "su_mg", "su_inf_hmg_team", (222, -52), (150, 24), radius=3.2)                     # B4 Harbor Pier crane
add(1, "su_mg", "su_inf_hmg_team", (-96, 94), (-180, 144), radius=3.2)                    # B5 north brick ruin
add(1, "su_mg", "su_inf_hmg_team", (-16, 438), (-105, 474), radius=3.2)                   # B7 Far South bridgehead

# DP-28 MG teams (indices 0..1 garrison Quay Warehouse & North Works Hall; 2..3 cover ruins!)
add(1, "su_mg_gar", "su_inf_mg_team", (-134, -292), (-230, -230), radius=3.2)             # -> Quay Warehouse (-129.3, -305.9)
add(1, "su_mg_gar", "su_inf_mg_team", (-32, -248), (-80, -135), radius=3.2)               # -> North Works Hall (-25.6, -261.1)
add(1, "su_mg", "su_inf_mg_team", (-144, -224), (-245, -220), radius=3.2)                 # B2 south ruin crossfire
add(1, "su_mg", "su_inf_mg_team", (-66, 152), (-175, 144), radius=3.2)                    # B5 south brick ruin

# --- SOVIET RIFLE SQUADS (9x) & PTRD AT TEAMS (4x) IN RUINS & BUILDINGS ------
# Indices 0..1 garrison Quay Warehouse (-129.3, -305.9) & North Works Hall (-25.6, -261.1)
add(1, "su_gar", "su_inf_rifle_squad", (-138, -296), (-230, -230), radius=3.4)
add(1, "su_gar", "su_inf_rifle_squad", (-20, -248), (-75, -135), radius=3.4)
# Bridgehead rubble/wall defenders across ALL 7 bridges:
add(1, "su_inf", "su_inf_rifle_squad", (-108, -448), (-220, -436), radius=3.4)            # B1
add(1, "su_inf", "su_inf_rifle_squad", (-156, -252), (-245, -222), radius=3.4)            # B2 north ruin
add(1, "su_inf", "su_inf_rifle_squad", (-136, -228), (-245, -222), radius=3.4)            # B2 east ruin
add(1, "su_inf", "su_inf_rifle_squad", (-30, -184), (-100, -108), radius=3.4)             # B3 central ruin
add(1, "su_inf", "su_inf_rifle_squad", (236, -64), (150, 24), radius=3.4)                 # B4 Harbor Pier
add(1, "su_inf", "su_inf_rifle_squad", (-72, 102), (-175, 142), radius=3.4)               # B5 South Steel Arch
add(1, "su_inf", "su_inf_rifle_squad", (-72, 304), (-175, 348), radius=3.4)               # B6 South Stone

# PTRD anti-tank rifle teams ambushing bridge exits
add(1, "su_at", "su_inf_at", (-168, -256), (-240, -222), radius=3.2)                      # B2
add(1, "su_at", "su_inf_at", (-6, -162), (-95, -110), radius=3.2)                         # B3
add(1, "su_at", "su_inf_at", (-70, 162), (-170, 142), radius=3.2)                         # B5
add(1, "su_at", "su_inf_at", (-18, 422), (-98, 474), radius=3.2)                          # B7


# =============================================================================
# TACTICAL CHOREOGRAPHY (TRIGGERS & ACTIONS)
# =============================================================================
def face_actions() -> list[dict]:
    acts = []
    for u in UNITS:
        if u["unit"] == "su_bunker_dzot":
            continue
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
        if u["camo"]:
            acts.append({"do": "camouflage", "group": u["name"], "on": True})
    return acts


def order_phase(owner: int, field: str, order_key: str | None = None, roles: tuple[str, ...] | None = None) -> list[dict]:
    acts = []
    for u in UNITS:
        if u["owner"] != owner or u[field] is None:
            continue
        if roles is not None and u["role"] not in roles:
            continue
        sp = marker(f"{field}_{u['name']}", u[field])
        ord_mode = u[order_key] if order_key else "advance"
        acts.append({"do": "order", "group": u["name"], "to": sp, "order": ord_mode})
    return acts


def mortar_barrage(tag: str, targets: list[tuple[str, tuple[float, float], int, int]]) -> list[dict]:
    acts = []
    for grp, xy, rad, salvos in targets:
        sp = marker(f"bar_{tag}_{grp}", xy)
        acts.append({"do": "barrage", "group": grp, "at": sp, "radius_m": rad, "salvos": salvos})
    return acts


triggers = [
    (
        "deploy",
        0,
        "Factory City: 5 sowjetische Panzer, 5 Pak und MG-Nester halten alle Brückenköpfe im Osten.",
        face_actions(),
    ),
    (
        "infantry_approach",
        1,
        "Deutsche Infanterie rückt in Marschkolonnen durch die westlichen Straßenzüge auf alle Brücken vor.",
        order_phase(0, "stage", "stage_order", ("b1_inf", "b2_inf", "b3_inf", "b4_inf", "b5_inf", "b6_inf", "b7_inf")),
    ),
    (
        "mortar_prep",
        2,
        "Deutsche 120-mm- und 81-mm-Mörser eröffnen das Vorbereitungsfeuer auf die Brückenköpfe!",
        mortar_barrage("prep", [
            ("de_heavy_mortar_01", (-152, -248), 18, 3),  # B2 DZOT + ZiS-3
            ("de_heavy_mortar_02", (-118, -434), 18, 3),  # B1 DZOT + ZiS-3
            ("de_heavy_mortar_03", (-32, -168),  18, 3),  # B3 DZOT + ZiS-3
            ("de_heavy_mortar_04", (-80, 128),   18, 3),  # B5 DZOT + ZiS-3
            ("de_med_mortar_03",   (-80, 122),   16, 3),  # B5 MG nests
            ("de_med_mortar_04",   (-82, 330),   16, 3),  # B6 bridgehead
        ]),
    ),
    (
        "armor_roll_up",
        3,
        "10 deutsche Panzer rollen in Feuerstellungen vor alle Brücken!",
        order_phase(0, "stage", "stage_order", ("b1_tank", "b2_tank", "b3_tank", "b4_tank", "b5_tank", "b6_tank")),
    ),
    (
        "bridge_assault_armor",
        9,
        "Unter Mörserfeuer und Nebel stürmen die Panzer über alle Brücken!",
        order_phase(0, "cross", "cross_order", ("b1_tank", "b2_tank", "b3_tank", "b4_tank", "b5_tank", "b6_tank")),
    ),
    (
        "bridge_assault_infantry",
        11,
        "Grenadiere, Pioniere und Flammenwerfer folgen im Schutz der Panzer über alle 7 Brücken!",
        order_phase(0, "cross", "cross_order", ("b1_inf", "b2_inf", "b3_inf", "b4_inf", "b5_inf", "b6_inf", "b7_inf")),
    ),
    (
        "mortar_shift_deep",
        19,
        "Mörser verlegen das Feuer in die Tiefe der östlichen Brückenköpfe!",
        mortar_barrage("deep", [
            ("de_heavy_mortar_01", (-134, -242), 20, 3),  # B2 T-34-85 & ruins
            ("de_heavy_mortar_02", (-98, -434),  20, 3),  # B1 T-34-76
            ("de_heavy_mortar_03", (-16, -184),  20, 3),  # B3 IS-2
            ("de_heavy_mortar_04", (-62, 120),   20, 3),  # B5 T-34-85
            ("de_med_mortar_03",   (-66, 324),   18, 3),  # B6 T-34-76
            ("de_med_mortar_04",   (-16, 438),   18, 3),  # B7 Maxim nest
        ]),
    ),
    (
        "bridgehead_breakout",
        24,
        "Durchbruch auf dem Ostufer!",
        order_phase(0, "push", None, ("b1_tank", "b2_tank", "b3_tank", "b4_tank", "b5_tank", "b6_tank",
                                      "b1_inf", "b2_inf", "b3_inf", "b4_inf", "b5_inf", "b6_inf", "b7_inf")),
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

    # Sanity-check exact requested counts!
    de_tanks = sum(counts[0].get(k, 0) for k in ("de_tiger1_e", "de_panther_g", "de_pz4_h", "de_stug3_g"))
    su_tanks = sum(counts[1].get(k, 0) for k in ("su_t34_85_1944", "su_t34_76_1943", "su_is2"))
    su_at = counts[1].get("su_zis3", 0)
    assert de_tanks == 10, f"expected 10 German tanks, got {de_tanks}"
    assert su_tanks == 5, f"expected 5 Soviet tanks, got {su_tanks}"
    assert su_at == 5, f"expected 5 Soviet AT guns, got {su_at}"

    lines = [
        "# Hollywood bridgehead assault demo on `factory_city` (trailer scene).",
        "# Generated by `python3 tools/gen_factory_city_bridges.py`.",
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
        'title = "Factory City Bridgeheads"',
        "player = 0",
        "economy = true",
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
        ]
        if u["hold_fire"]:
            lines.append("hold_fire = true")
        lines.append("")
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
    print(f"wrote {OUT.relative_to(ROOT)}: {len(UNITS)} units (DE: {de_tanks} tanks + {sum(counts[0].values()) - de_tanks} inf/mortars | SU: {su_tanks} tanks + {su_at} AT guns + {sum(counts[1].values()) - su_tanks - su_at} MG nests/inf)")
    for owner, prefix in ((0, "de_inf_mg42_team"), (0, "de_inf_mortar_medium"), (1, "su_inf_rifle_squad"), (1, "su_inf_mg_team")):
        matching = [u for u in UNITS if u["owner"] == owner and u["unit"] == prefix]
        print(f"  owner={owner} {prefix}:")
        for idx, u in enumerate(matching):
            print(f"    [{idx}] {u['name']} at {u['pos']}")


if __name__ == "__main__":
    main()
