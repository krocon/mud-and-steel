"""Hochrhein & Weser historic town buildings around 1944 (prompts 160, 162):

- `round_fort`: Munot-style circular stone fortress ring (50 m diam) with crenellated
  top platform, conical-roofed round watchtower, and dry-moat gate bridge
- `house_oriel`: 4-storey painted/plastered Hochrhein old-town house with projecting
  oriel bay window and steep hoist dormer
- `town_gate`: fortified stone town gate tower with vehicle arch passage, clock & spire
- `water_castle`: compact turreted stone castle on a river basin rock
- `house_gable_stone`: Weser Renaissance stone hall house with stepped/scroll gable
- `minster`: Romanesque-Gothic minster church with octagonal crossing tower & west tower
- `wall_tower`: medieval circular town wall tower with conical tile roof
- `river_mill`: multi-storey brick/plaster river mill building beside a weir
- `river_steamer`: 1944 river paddle steamer / passenger boat moored at a landing

Building types, not copies of named real buildings. Length along Y, width along X,
height along Z, base at z = 0.
"""

import math

from .city_landmarks import SASH, _dial, _glass
from .env import env_part, rng

FIELDSTONE = 0
ASHLAR = 1
CONCRETE = 2
BRICK = 3
TILE = 0
SLATE = 1
COPPER = 3
LIME_PL = 0
WHITE_PL = 2
OCHRE_PL = 3
DARK_METAL = 3
WOOD_WEATHERED = 0
WOOD_DARK = 2


def _gable_roof(mb, hw, hl, z0, z1, mat="Roof", y0=None, y1=None):
    """Pitched gable roof along Y from y0..y1 (default -hl..+hl), width -hw..+hw, eave z0, ridge z1."""
    ya = -hl if y0 is None else y0
    yb = hl if y1 is None else y1
    v = mb.verts([
        (-hw, ya, z0), (hw, ya, z0), (0.0, ya, z1),
        (-hw, yb, z0), (hw, yb, z0), (0.0, yb, z1),
    ])
    mb.face([v[0], v[1], v[2]], mat)            # -Y gable
    mb.face([v[4], v[3], v[5]], mat)            # +Y gable
    mb.face([v[0], v[2], v[5], v[3]], mat)      # -X slope
    mb.face([v[1], v[4], v[5], v[2]], mat)      # +X slope
    mb.face([v[0], v[3], v[4], v[1]], mat)      # soffit bottom


def _rubble(mb, r, cx, cy, rx, ry, n, mat="Stone", kind=ASHLAR, max_s=1.8):
    mb.style(kind=kind)
    for _ in range(n):
        ang = r.uniform(0.0, 2.0 * math.pi)
        rad = math.sqrt(r.uniform(0.1, 1.0))
        x = cx + math.cos(ang) * rx * rad
        y = cy + math.sin(ang) * ry * rad
        mb.blob((x, y, 0.0), (r.uniform(0.7, max_s), r.uniform(0.7, max_s), r.uniform(0.5, min(1.5, max_s))),
                mat, seg=6, rings=3, rng=r, rough=0.30, flat_bottom=0.0, smooth=False)


@env_part("round_fort")
def round_fort(model, name, p, box):
    """Munot-style circular stone fortress ring (50 m diam) with top platform & round tower."""
    r = rng(p.get("seed", 1601))
    dmg = p.get("damage", 0)
    model.group(name)
    walls = model.mb(f"{name}_Walls", parent=name)
    roof = model.mb(f"{name}_Roof", parent=name) if dmg < 2 else None
    rad = min(box.hw, box.hl)
    H = box.height
    ring_h = H * (0.44 if dmg == 0 else 0.36 if dmg == 1 else 0.22)

    # Massive battered circular fortress bastion drum
    walls.style(kind=ASHLAR)
    walls.cylinder((0.0, 0.0, 0.0), (0.0, 0.0, ring_h), rad, rad * 0.95, seg=20, mat="Stone")
    # Parapet rim with merlons around the open gun/infantry platform
    merlons = 16 if dmg == 0 else 10 if dmg == 1 else 5
    for i in range(merlons):
        a = 2.0 * math.pi * i / 16.0
        mx = math.cos(a) * rad * 0.88
        my = math.sin(a) * rad * 0.88
        walls.box((mx, my, ring_h + 0.9), (2.4, 2.4, 1.8), "Stone")

    # Tall circular watchtower on the rim (+Y edge) with conical tiled roof
    tx, ty = 0.0, rad * 0.72
    t_rad = 4.6
    t_h = H * (0.76 if dmg == 0 else 0.62 if dmg == 1 else 0.34)
    walls.cylinder((tx, ty, ring_h * 0.8), (tx, ty, t_h), t_rad, t_rad * 0.94, seg=12, mat="Stone", smooth=True)
    if dmg < 2:
        roof.style(kind=TILE)
        roof.cylinder((tx, ty, t_h), (tx, ty, H), t_rad * 1.12, 0.25, seg=12, mat="Roof", smooth=True)

    # Gatehouse & entry ramp buttress on -Y side
    walls.box((0.0, -rad * 0.96, ring_h * 0.38), (8.0, 5.5, ring_h * 0.76), "Stone")
    if dmg >= 1:
        _rubble(walls, r, rad * 0.25, -rad * 0.2, rad * 0.55, rad * 0.55, 8 if dmg == 1 else 16)


@env_part("house_oriel")
def house_oriel(model, name, p, box):
    """4-storey painted/plastered Hochrhein old-town house with projecting oriel bay & steep roof."""
    r = rng(p.get("seed", 1602))
    dmg = p.get("damage", 0)
    tone = p.get("tone", OCHRE_PL)
    model.group(name)
    walls = model.mb(f"{name}_Walls", parent=name)
    roof = model.mb(f"{name}_Roof", parent=name) if dmg < 2 else None
    hw, hl, H = box.hw, box.hl, box.height
    eave = H * (0.64 if dmg == 0 else 0.52 if dmg == 1 else 0.30)

    # Stone ground storey + painted upper storeys
    walls.style(kind=ASHLAR)
    walls.box((0.0, 0.0, 1.8), (box.width, box.length, 3.6), "Stone")
    walls.style(kind=tone)
    walls.box((0.0, 0.0, 3.6 + (eave - 3.6) * 0.5), (box.width, box.length, max(0.8, eave - 3.6)), "Plaster")

    # Projecting bay window / oriel on -Y street facade (levels 2–3)
    if dmg < 2:
        walls.style(kind=ASHLAR)
        walls.box((0.0, -hl - 0.65, 3.6 + (eave - 4.2) * 0.52), (3.1, 1.4, max(1.6, eave - 4.6)), "Stone")
        z_oriel = 3.6 + (eave - 4.2) * 0.55
        _glass(walls, (0.0, -hl - 1.38), (0.0, -1.0), (1.0, 0.0), 1.8, z_oriel - 0.8, z_oriel + 0.8, code=SASH)
        # Steep gable clay-tile roof + hoist dormer
        roof.style(kind=TILE)
        roof_h = H - eave
        _gable_roof(roof, hw + 0.25, hl + 0.25, eave, H)
        roof.box((0.0, -hl * 0.55, eave + roof_h * 0.45), (2.2, 2.4, 2.2), "Roof")
    if dmg >= 1:
        _rubble(walls, r, 0.0, 0.0, hw * 0.85, hl * 0.85, 5 if dmg == 1 else 10)


@env_part("town_gate")
def town_gate(model, name, p, box):
    """Fortified stone town gate tower with vehicle arch passage, clock dial & steep spire."""
    r = rng(p.get("seed", 1603))
    dmg = p.get("damage", 0)
    model.group(name)
    walls = model.mb(f"{name}_Walls", parent=name)
    roof = model.mb(f"{name}_Roof", parent=name) if dmg < 2 else None
    hw, hl, H = box.hw, box.hl, box.height
    arch_w = 5.4
    arch_h = 5.6
    pier_w = max(2.2, (box.width - arch_w) * 0.5)
    shaft_h = H * (0.64 if dmg == 0 else 0.50 if dmg == 1 else 0.30)

    walls.style(kind=ASHLAR)
    # Two massive stone side piers flanking the open vehicle passage along Y
    for sx in (-1.0, 1.0):
        px = sx * (arch_w * 0.5 + pier_w * 0.5)
        walls.box((px, 0.0, arch_h * 0.5), (pier_w, box.length, arch_h), "Stone")
    # Upper gatehouse tower spanning over the arch
    if shaft_h > arch_h + 0.5:
        walls.box((0.0, 0.0, arch_h + (shaft_h - arch_h) * 0.5),
                  (box.width, box.length, shaft_h - arch_h), "Stone")
    if dmg < 2:
        # Clock dial on both facades
        for sy in (-1.0, 1.0):
            _dial(walls, (0.0, sy * (hl + 0.08), shaft_h - 2.4), (0.0, sy), 1.35)
        # Steep tiled hip roof & cupola spire (kept inside both hw and hl)
        roof.style(kind=TILE)
        roof_rad = min(hw, hl) * 0.98
        roof.cylinder((0.0, 0.0, shaft_h), (0.0, 0.0, H - 3.5), roof_rad, roof_rad * 0.30, seg=4, mat="Roof")
        roof.style(kind=COPPER)
        roof.cylinder((0.0, 0.0, H - 3.5), (0.0, 0.0, H), 1.4, 0.15, seg=8, mat="Roof", smooth=True)
    if dmg >= 1:
        _rubble(walls, r, 0.0, 0.0, hw * 0.45, hl * 0.40, 5 if dmg == 1 else 9, max_s=1.2)


@env_part("water_castle")
def water_castle(model, name, p, box):
    """Compact turreted stone castle on a river basin rock (Schloesschen)."""
    r = rng(p.get("seed", 1604))
    dmg = p.get("damage", 0)
    embed = float(p.get("embed", 3.5))
    model.group(name)
    walls = model.mb(f"{name}_Walls", parent=name)
    roof = model.mb(f"{name}_Roof", parent=name) if dmg < 2 else None
    hw, hl, H = box.hw, box.hl, box.height
    eave = H * (0.60 if dmg == 0 else 0.48 if dmg == 1 else 0.28)

    # Rock-anchored stone foundation plinth (exact bottom at -embed, top at +1.4)
    walls.style(kind=FIELDSTONE)
    plinth_h = 1.4 + embed
    walls.box((0.0, 0.0, 1.4 - plinth_h * 0.5), (box.width, box.length, plinth_h), "Stone")
    # Main keep block
    walls.style(kind=LIME_PL)
    walls.box((0.0, 0.0, 1.4 + (eave - 1.4) * 0.5), (box.width * 0.88, box.length * 0.88, max(1.0, eave - 1.4)), "Plaster")
    # Corner stair turret kept cleanly inside plinth bounds so XY stays centered on origin
    walls.style(kind=ASHLAR)
    tx, ty = hw * 0.62, hl * 0.62
    walls.cylinder((tx, ty, 1.2), (tx, ty, eave * 1.12), 1.9, 1.8, seg=8, mat="Stone")
    if dmg < 2:
        roof.style(kind=TILE)
        _gable_roof(roof, hw * 0.90, hl * 0.90, eave, H)
        roof.cylinder((tx, ty, eave * 1.12), (tx, ty, H * 0.96), 2.1, 0.15, seg=8, mat="Roof")
    if dmg >= 1:
        _rubble(walls, r, 0.0, 0.0, hw * 0.45, hl * 0.45, 5 if dmg == 1 else 10, max_s=1.2)
    model.part_props[name] = {"env_embed_m": embed}


@env_part("house_gable_stone")
def house_gable_stone(model, name, p, box):
    """Weser Renaissance stone hall house with high stepped/scroll gable & bay dormers."""
    r = rng(p.get("seed", 1621))
    dmg = p.get("damage", 0)
    model.group(name)
    walls = model.mb(f"{name}_Walls", parent=name)
    roof = model.mb(f"{name}_Roof", parent=name) if dmg < 2 else None
    hw, hl, H = box.hw, box.hl, box.height
    eave = H * (0.56 if dmg == 0 else 0.45 if dmg == 1 else 0.25)

    walls.style(kind=ASHLAR)
    walls.box((0.0, 0.0, eave * 0.5), (box.width, box.length, eave), "Stone")
    if dmg < 2:
        # High pitched tile roof + stepped Renaissance gable walls at both ends
        roof_h = H - eave
        roof.style(kind=TILE)
        _gable_roof(roof, hw + 0.25, hl + 0.1, eave, H)
        # Stepped stone gable tiers on -Y and +Y facades
        walls.style(kind=ASHLAR)
        for sy in (-hl, hl):
            for step in range(4):
                frac = 1.0 - step * 0.22
                z = eave + (step + 0.5) * (roof_h / 4.2)
                walls.box((0.0, sy, z), (box.width * frac, 0.55, roof_h / 4.0 + 0.2), "Stone")
        # Row of Renaissance wall-dormers along the long facade
        n_dormers = max(2, int(box.length // 11.0))
        for i in range(n_dormers):
            dy = -hl * 0.72 + (1.44 * hl) * (i + 0.5) / n_dormers
            walls.box((hw + 0.15, dy, eave + 1.8), (1.1, 3.2, 3.6), "Stone")
            roof.box((hw + 0.15, dy, eave + 4.1), (1.4, 3.5, 1.3), "Roof")
    if dmg >= 1:
        _rubble(walls, r, 0.0, 0.0, hw * 0.9, hl * 0.85, 6 if dmg == 1 else 14)


@env_part("minster")
def minster(model, name, p, box):
    """Romanesque-Gothic minster church with octagonal crossing tower & tall west tower."""
    r = rng(p.get("seed", 1622))
    dmg = p.get("damage", 0)
    model.group(name)
    walls = model.mb(f"{name}_Walls", parent=name)
    roof = model.mb(f"{name}_Roof", parent=name) if dmg < 2 else None
    hw, hl, H = box.hw, box.hl, box.height
    nave_h = H * (0.40 if dmg == 0 else 0.32 if dmg == 1 else 0.18)

    walls.style(kind=ASHLAR)
    # Nave + transept cross
    walls.box((0.0, 0.0, nave_h * 0.5), (box.width * 0.62, box.length * 0.88, nave_h), "Stone")
    walls.box((0.0, hl * 0.16, nave_h * 0.48), (box.width, box.length * 0.24, nave_h * 0.96), "Stone")
    # Semi-circular apse (+Y choir)
    walls.cylinder((0.0, hl * 0.46, 0.0), (0.0, hl * 0.46, nave_h * 0.86), hw * 0.46, hw * 0.46, seg=10, mat="Stone")
    # Tall square west tower (-Y)
    wt_h = H * (0.72 if dmg == 0 else 0.56 if dmg == 1 else 0.30)
    walls.box((0.0, -hl * 0.40, wt_h * 0.5), (hw * 0.72, hw * 0.72, wt_h), "Stone")
    # Octagonal crossing tower over transept (+Y)
    ct_h = H * (0.64 if dmg == 0 else 0.50 if dmg == 1 else 0.25)
    walls.cylinder((0.0, hl * 0.16, nave_h * 0.8), (0.0, hl * 0.16, ct_h), hw * 0.38, hw * 0.36, seg=8, mat="Stone")

    if dmg < 2:
        roof.style(kind=SLATE)
        _gable_roof(roof, hw * 0.66, hl * 0.90, nave_h, nave_h + 6.2)
        roof.style(kind=COPPER)
        roof.cylinder((0.0, -hl * 0.40, wt_h), (0.0, -hl * 0.40, H), hw * 0.44, 0.18, seg=8, mat="Roof", smooth=True)
        roof.cylinder((0.0, hl * 0.16, ct_h), (0.0, hl * 0.16, H * 0.88), hw * 0.42, 0.20, seg=8, mat="Roof", smooth=True)
    if dmg >= 1:
        _rubble(walls, r, 0.0, -hl * 0.1, hw * 0.9, hl * 0.7, 8 if dmg == 1 else 16)


@env_part("wall_tower")
def wall_tower(model, name, p, box):
    """Medieval circular town wall tower with conical tile roof."""
    r = rng(p.get("seed", 1623))
    dmg = p.get("damage", 0)
    model.group(name)
    walls = model.mb(f"{name}_Walls", parent=name)
    roof = model.mb(f"{name}_Roof", parent=name) if dmg < 2 else None
    rad = min(box.hw, box.hl)
    H = box.height
    shaft_h = H * (0.68 if dmg == 0 else 0.54 if dmg == 1 else 0.32)

    walls.style(kind=ASHLAR)
    walls.cylinder((0.0, 0.0, 0.0), (0.0, 0.0, shaft_h), rad, rad * 0.92, seg=12, mat="Stone", smooth=True)
    if dmg < 2:
        roof.style(kind=TILE)
        roof.cylinder((0.0, 0.0, shaft_h), (0.0, 0.0, H), rad * 1.12, 0.20, seg=12, mat="Roof", smooth=True)
    if dmg >= 1:
        _rubble(walls, r, 0.0, 0.0, rad * 0.48, rad * 0.48, 5 if dmg == 1 else 9, max_s=1.2)


@env_part("river_mill")
def river_mill(model, name, p, box):
    """Multi-storey brick/plaster river mill building beside a weir with undershot wheel housing."""
    r = rng(p.get("seed", 1624))
    dmg = p.get("damage", 0)
    model.group(name)
    walls = model.mb(f"{name}_Walls", parent=name)
    roof = model.mb(f"{name}_Roof", parent=name) if dmg < 2 else None
    hw, hl, H = box.hw, box.hl, box.height
    eave = H * (0.66 if dmg == 0 else 0.54 if dmg == 1 else 0.30)

    # Dressed stone river foundation + 4-storey brick mill body
    walls.style(kind=ASHLAR)
    walls.box((0.0, 0.0, 1.8), (box.width, box.length, 3.6), "Stone")
    walls.style(kind=BRICK)
    walls.box((0.0, 0.0, 3.6 + (eave - 3.6) * 0.5), (box.width * 0.96, box.length * 0.96, max(1.0, eave - 3.6)), "Stone")
    # Timber waterwheel drum along the +X river face
    walls.style(kind=WOOD_DARK)
    walls.cylinder((hw + 0.45, 0.0, 2.2), (hw + 1.45, 0.0, 2.2), 2.1, 2.1, seg=10, mat="Wood")

    if dmg < 2:
        roof.style(kind=TILE)
        _gable_roof(roof, hw + 0.3, hl + 0.2, eave, H)
        # Hoist gable dormer facing the river
        roof.box((hw * 0.5, 0.0, eave + (H - eave) * 0.45), (3.5, 4.4, 3.2), "Roof")
    if dmg >= 1:
        _rubble(walls, r, 0.0, 0.0, hw * 0.9, hl * 0.85, 7 if dmg == 1 else 14)


@env_part("river_steamer")
def river_steamer(model, name, p, box):
    """1944 river paddle steamer / excursion boat moored at a landing (scenery, floating)."""
    _ = p.get("seed", 1625)
    model.group(name)
    hull = model.mb(f"{name}_Deck", parent=name)
    hw, hl, H = box.hw, box.hl, box.height

    # Slender white/dark river hull
    hull.style(kind=DARK_METAL)
    hull.box((0.0, 0.0, 0.8), (box.width * 0.82, box.length * 0.78, 1.6), "Metal")
    hull.cylinder((0.0, hl * 0.42, 0.0), (0.0, hl * 0.42, 1.6), hw * 0.55, hw * 0.72, seg=6, mat="Metal")
    hull.cylinder((0.0, -hl * 0.42, 0.0), (0.0, -hl * 0.42, 1.6), hw * 0.60, hw * 0.72, seg=6, mat="Metal")
    # White passenger promenade deckhouse + side paddlewheel boxes
    hull.style(kind=WHITE_PL)
    hull.box((0.0, 0.0, 2.55), (box.width * 0.72, box.length * 0.62, 1.9), "Plaster")
    for sx in (-1.0, 1.0):
        hull.box((sx * hw * 0.86, 0.0, 2.0), (1.3, 5.2, 2.4), "Plaster")
    # Sun awning deck + tall black-and-ochre smokestack
    hull.style(kind=WOOD_WEATHERED)
    hull.box((0.0, 0.0, 3.6), (box.width * 0.76, box.length * 0.64, 0.22), "Wood")
    hull.style(kind=DARK_METAL)
    hull.cylinder((0.0, hl * 0.08, 3.6), (0.0, hl * 0.08, H), 0.58, 0.52, seg=10, mat="Metal", smooth=True)
