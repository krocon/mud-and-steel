"""Riviera & Mediterranean coastal landmark buildings around 1944 (prompt 157):

- `mole`: dressed-stone harbor breakwater mole with seaward parapet & bollards
- `harbor_light`: cylindrical stone mole lighthouse with green copper dome lantern
- `boat_riviera`: 1944 Riviera wooden fishing boat, harbor launch, classic sailboat, beached hull
- `casino`: Belle Epoque stone casino with twin copper-domed turrets & seaward terrace
- `grand_hotel`: 5-storey Belle Epoque Riviera grand hotel with mansard roof & cupolas
- `cliff_museum`: monumental limestone cliff museum with deep battered rock plinth
- `stairs`: stepped Mediterranean stone hillside staircase (infantry only, blocks = large)
- `retaining_wall`: battered dressed-stone terrace retaining wall with parapet (3 / 6 / 9 m)

Building types, not copies of named real buildings. Length along Y, width along X,
height along Z, base at z = 0.
"""

import math

from .city_landmarks import SASH, _beam, _glass
from .env import env_part, rng

ASHLAR = 1      # Stone kind 1: dressed limestone/ashlar
CONCRETE = 2    # Stone kind 2: concrete
BRICK = 3       # Stone kind 3: brick
TILE = 0        # Roof kind 0: clay tile
SLATE = 1       # Roof kind 1: slate
COPPER = 3      # Roof kind 3: verdigris green copper (with [surface] copper = true)
LIME_PL = 0     # Plaster kind 0: warm cream/limestone plaster
WHITE_PL = 2    # Plaster kind 2: white plaster
OCHRE_PL = 3    # Plaster kind 3: Riviera ochre plaster
DARK_METAL = 3  # Metal kind 3: wrought iron / dark steel
WOOD_WEATHERED = 0
WOOD_DARK = 2


def _rubble_pile(mb, r, cx, cy, rx, ry, n, mat="Stone", kind=ASHLAR, max_s=1.8):
    mb.style(kind=kind)
    for _ in range(n):
        ang = r.uniform(0.0, 2.0 * math.pi)
        rad = math.sqrt(r.uniform(0.1, 1.0))
        x = cx + math.cos(ang) * rx * rad
        y = cy + math.sin(ang) * ry * rad
        mb.blob((x, y, 0.0), (r.uniform(0.7, max_s), r.uniform(0.7, max_s), r.uniform(0.5, min(1.5, max_s))),
                mat, seg=6, rings=3, rng=r, rough=0.30, flat_bottom=0.0, smooth=False)


def _window_band(mb, x_face, y0, y1, z_mid, h, cols, sign_x, mat="Glass"):
    span = y1 - y0
    if cols < 1 or span < 2.0:
        return
    step = span / cols
    w = min(step * 0.48, 1.6)
    for i in range(cols):
        cy = y0 + (i + 0.5) * step
        _glass(mb, (x_face + sign_x * 0.04, cy), (sign_x, 0.0),
               (0.0, 1.0), w, z_mid - h * 0.5, z_mid + h * 0.5, code=SASH)


@env_part("mole")
def mole(model, name, p, box):
    """Dressed-stone harbor breakwater mole with seaward parapet and mooring bollards."""
    r = rng(p.get("seed", 1571))
    dmg = p.get("damage", 0)
    embed = float(p.get("embed", 3.5))
    model.group(name)
    walls = model.mb(f"{name}_Walls", parent=name)
    hw, hl, H = box.hw, box.hl, box.height
    deck_z = H * 0.52

    # Main masonry mole body extending below waterline to hide terrain steps
    walls.style(kind=ASHLAR)
    body_h = deck_z + embed
    walls.box((0.0, 0.0, deck_z - body_h * 0.5), (box.width, box.length, body_h), "Stone")

    # Seaward (+X) masonry wave parapet wall
    para_h = (H - deck_z) * (1.0 if dmg == 0 else 0.72 if dmg == 1 else 0.35)
    if para_h > 0.3:
        walls.box((hw - 0.75, 0.0, deck_z + para_h * 0.5), (1.4, box.length, para_h), "Stone")
        # Coping cap along intact parapet
        if dmg == 0:
            walls.style(kind=CONCRETE)
            walls.box((hw - 0.75, 0.0, deck_z + para_h + 0.14), (1.65, box.length, 0.28), "Stone")

    # Mooring bollards along harbor (-X) edge
    walls.style(kind=DARK_METAL)
    for y in (-hl * 0.65, 0.0, hl * 0.65):
        walls.cylinder((-hw + 0.85, y, deck_z), (-hw + 0.85, y, deck_z + 0.72),
                       0.26, 0.30, seg=8, mat="Metal")

    if dmg >= 1:
        _rubble_pile(walls, r, 0.5, 0.0, hw * 0.6, hl * 0.6, 5 if dmg == 1 else 10)
    model.part_props[name] = {"env_embed_m": embed}


@env_part("harbor_light")
def harbor_light(model, name, p, box):
    """Cylindrical masonry harbor mole lighthouse with gallery and green copper dome."""
    r = rng(p.get("seed", 1572))
    dmg = p.get("damage", 0)
    model.group(name)
    walls = model.mb(f"{name}_Walls", parent=name)
    roof = model.mb(f"{name}_Roof", parent=name) if dmg < 2 else None
    rad = min(box.hw, box.hl)
    H = box.height

    # Octagonal stone base plinth
    walls.style(kind=ASHLAR)
    walls.cylinder((0.0, 0.0, 0.0), (0.0, 0.0, 3.2), rad, rad * 0.94, seg=8, mat="Stone")

    shaft_h = H * (0.76 if dmg == 0 else 0.62 if dmg == 1 else 0.38)
    walls.style(kind=WHITE_PL)
    walls.cylinder((0.0, 0.0, 3.2), (0.0, 0.0, shaft_h), rad * 0.82, rad * 0.64,
                   seg=12, mat="Plaster", smooth=True)

    if dmg < 2:
        # Stone gallery collar + dark metal railing ring
        walls.style(kind=ASHLAR)
        walls.cylinder((0.0, 0.0, shaft_h), (0.0, 0.0, shaft_h + 0.65),
                       rad * 0.86, rad * 0.88, seg=12, mat="Stone")
        lan_z0 = shaft_h + 0.65
        lan_z1 = lan_z0 + (H - lan_z0) * 0.52
        # Glazed lantern room + green copper dome
        roof.style(kind=DARK_METAL)
        roof.cylinder((0.0, 0.0, lan_z0), (0.0, 0.0, lan_z1),
                      rad * 0.54, rad * 0.54, seg=10, mat="Glass", smooth=True)
        roof.style(kind=COPPER)
        roof.cylinder((0.0, 0.0, lan_z1), (0.0, 0.0, H - 0.6),
                      rad * 0.58, rad * 0.12, seg=10, mat="Roof", smooth=True)
        roof.cylinder((0.0, 0.0, H - 0.6), (0.0, 0.0, H), 0.14, 0.04, seg=6, mat="Roof")
    else:
        _rubble_pile(walls, r, 0.0, 0.0, rad * 0.48, rad * 0.48, 7, max_s=1.2)


@env_part("boat_riviera")
def boat_riviera(model, name, p, box):
    """1944 Mediterranean wooden fishing boat, harbor launch, sailboat, or beached hull."""
    _ = p.get("seed", 1573)
    style = p.get("boat_style", "fishing")
    model.group(name)
    hull = model.mb(f"{name}_Deck", parent=name)
    hw, hl, H = box.hw, box.hl, box.height

    # Tapered wooden hull (keel -> deck) using prism/box segments
    hull.style(kind=WOOD_DARK if style == "beached" else WOOD_WEATHERED)
    hull_z = 1.35
    hull.box((0.0, -hl * 0.10, hull_z * 0.5), (box.width * 0.92, box.length * 0.66, hull_z), "Wood")
    # Pointed bow (+Y)
    hull.cylinder((0.0, hl * 0.45, 0.0), (0.0, hl * 0.45, hull_z), hw * 0.65, hw * 0.85, seg=6, mat="Wood")
    # Painted hull band & gunwale trim
    hull.style(kind=WHITE_PL if style != "fishing" else OCHRE_PL)
    hull.box((0.0, -hl * 0.06, hull_z + 0.16), (box.width * 0.88, box.length * 0.64, 0.32), "Plaster")

    if style == "fishing":
        # Small wooden wheelhouse + short wooden mast
        hull.style(kind=WHITE_PL)
        hull.box((0.0, -hl * 0.25, hull_z + 0.95), (box.width * 0.55, box.length * 0.24, 1.4), "Plaster")
        hull.style(kind=WOOD_WEATHERED)
        hull.cylinder((0.0, hl * 0.12, hull_z), (0.0, hl * 0.12, H), 0.11, 0.06, seg=6, mat="Wood")
    elif style == "launch":
        # Low varnished cabin deckhouse + brass/dark funnel
        hull.style(kind=WOOD_DARK)
        hull.box((0.0, -hl * 0.05, hull_z + 0.72), (box.width * 0.62, box.length * 0.42, 1.1), "Wood")
        hull.style(kind=DARK_METAL)
        hull.cylinder((0.0, -hl * 0.22, hull_z + 1.25), (0.0, -hl * 0.22, H * 0.85), 0.22, 0.20, seg=8, mat="Metal")
    elif style == "sail":
        # Tall wooden mast + furled canvas boom (1940s classic gaff sailboat)
        hull.style(kind=WOOD_WEATHERED)
        hull.cylinder((0.0, hl * 0.06, hull_z), (0.0, hl * 0.06, H), 0.12, 0.05, seg=6, mat="Wood")
        hull.box((0.0, -hl * 0.22, hull_z + 0.85), (0.28, box.length * 0.46, 0.32), "Canvas")
    else:
        # Beached hull on timber cradle props
        hull.style(kind=WOOD_DARK)
        for y in (-hl * 0.30, hl * 0.22):
            hull.box((0.0, y, 0.22), (box.width * 0.72, 0.35, 0.44), "Wood")


@env_part("casino")
def casino(model, name, p, box):
    """Belle Epoque Riviera casino pavilion with twin copper-domed turrets & balustrade terrace."""
    r = rng(p.get("seed", 1574))
    dmg = p.get("damage", 0)
    model.group(name)
    walls = model.mb(f"{name}_Walls", parent=name)
    roof = model.mb(f"{name}_Roof", parent=name) if dmg < 2 else None
    hw, hl, H = box.hw, box.hl, box.height
    plinth_h = 2.4
    wall_h = H * (0.58 if dmg == 0 else 0.48 if dmg == 1 else 0.30)

    # Grand terrace plinth & entry steps
    walls.style(kind=ASHLAR)
    walls.box((0.0, 0.0, plinth_h * 0.5), (box.width, box.length, plinth_h), "Stone")
    walls.box((0.0, -hl - 1.2, plinth_h * 0.35), (box.width * 0.42, 2.4, plinth_h * 0.7), "Stone")

    # Main cream-stone Belle Epoque hall block
    walls.style(kind=LIME_PL)
    walls.box((0.0, 0.0, plinth_h + wall_h * 0.5), (box.width * 0.88, box.length * 0.82, wall_h), "Plaster")
    # Central projecting portico on -Y entrance side
    walls.style(kind=ASHLAR)
    walls.box((0.0, -hl * 0.44, plinth_h + wall_h * 0.52), (box.width * 0.34, 3.2, wall_h * 1.04), "Stone")

    # Windows on east/west flanks
    if dmg < 2:
        for sx in (-1.0, 1.0):
            _window_band(walls, sx * hw * 0.88, -hl * 0.36, hl * 0.36, plinth_h + wall_h * 0.32, 2.8, 5, sx)
            _window_band(walls, sx * hw * 0.88, -hl * 0.36, hl * 0.36, plinth_h + wall_h * 0.72, 2.4, 5, sx)

    # Twin Belle Epoque corner turrets on the entrance facade
    for sx in (-1.0, 1.0):
        tx, ty = sx * hw * 0.38, -hl * 0.36
        th = wall_h * (1.28 if dmg == 0 else 1.08 if dmg == 1 else 0.55)
        walls.style(kind=ASHLAR)
        walls.box((tx, ty, plinth_h + th * 0.5), (5.4, 5.4, th), "Stone")
        if dmg == 0 or (dmg == 1 and sx > 0):
            roof.style(kind=COPPER)
            roof.cylinder((tx, ty, plinth_h + th), (tx, ty, H), 2.75, 0.35, seg=10, mat="Roof", smooth=True)

    if dmg < 2:
        # Green copper hipped atrium roof & central lantern ridge
        roof.style(kind=COPPER)
        roof.box((0.0, 0.0, plinth_h + wall_h + 1.8), (box.width * 0.90, box.length * 0.84, 3.6), "Roof")
        roof.box((0.0, 0.0, plinth_h + wall_h + 4.4), (box.width * 0.52, box.length * 0.54, 2.2), "Roof")
    if dmg >= 1:
        _rubble_pile(walls, r, -hw * 0.15, 0.0, hw * 0.7, hl * 0.7, 7 if dmg == 1 else 16)


@env_part("grand_hotel")
def grand_hotel(model, name, p, box):
    """5-storey Belle Epoque Riviera grand hotel with central projection & mansard cupolas."""
    r = rng(p.get("seed", 1575))
    dmg = p.get("damage", 0)
    model.group(name)
    walls = model.mb(f"{name}_Walls", parent=name)
    roof = model.mb(f"{name}_Roof", parent=name) if dmg < 2 else None
    hw, hl, H = box.hw, box.hl, box.height
    wall_h = H * (0.76 if dmg == 0 else 0.62 if dmg == 1 else 0.34)

    # Ground-floor dressed limestone arcade base
    walls.style(kind=ASHLAR)
    walls.box((0.0, 0.0, 1.9), (box.width, box.length, 3.8), "Stone")
    # Upper ochre/cream plaster storeys
    walls.style(kind=OCHRE_PL)
    walls.box((0.0, 0.0, 3.8 + (wall_h - 3.8) * 0.5), (box.width * 0.96, box.length * 0.96, max(1.0, wall_h - 3.8)), "Plaster")
    # Central projecting avant-corps bay
    walls.style(kind=LIME_PL)
    walls.box((0.0, 0.0, wall_h * 0.52), (box.width * 1.02, box.length * 0.28, wall_h * 1.04), "Plaster")

    if dmg < 2:
        # Three window tiers along both long faces
        for sx in (-1.0, 1.0):
            for zf in (0.34, 0.56, 0.78):
                _window_band(walls, sx * hw * 0.96, -hl * 0.44, hl * 0.44, wall_h * zf, 2.1, 8, sx)
        # Slate mansard roof + twin corner cupolas + central dome
        roof.style(kind=SLATE)
        roof.box((0.0, 0.0, wall_h + (H - wall_h) * 0.42), (box.width * 0.94, box.length * 0.94, (H - wall_h) * 0.84), "Roof")
        roof.style(kind=COPPER)
        for sy in (-hl * 0.42, 0.0, hl * 0.42):
            roof.cylinder((0.0, sy, wall_h + (H - wall_h) * 0.6), (0.0, sy, H), 2.8, 0.35, seg=8, mat="Roof", smooth=True)
    if dmg >= 1:
        _rubble_pile(walls, r, 0.0, hl * 0.1, hw * 0.9, hl * 0.8, 8 if dmg == 1 else 16)


@env_part("cliff_museum")
def cliff_museum(model, name, p, box):
    """Monumental limestone museum rising on a deep battered rock cliff plinth."""
    r = rng(p.get("seed", 1576))
    dmg = p.get("damage", 0)
    embed = float(p.get("embed", 14.0))
    model.group(name)
    walls = model.mb(f"{name}_Walls", parent=name)
    roof = model.mb(f"{name}_Roof", parent=name) if dmg < 2 else None
    hw, hl, H = box.hw, box.hl, box.height
    top_h = H * (0.48 if dmg == 0 else 0.38 if dmg == 1 else 0.22)

    # Massive cliff-anchored limestone plinth extending 14 m down into the sea cliff
    walls.style(kind=ASHLAR)
    plinth_h = embed + H * 0.32
    walls.box((0.0, 0.0, H * 0.32 - plinth_h * 0.5), (box.width, box.length, plinth_h), "Stone")
    # Upper colonnaded museum hall & central pedimented pavilion
    walls.style(kind=WHITE_PL)
    walls.box((0.0, 0.0, H * 0.32 + top_h * 0.5), (box.width * 0.92, box.length * 0.94, top_h), "Plaster")
    walls.style(kind=ASHLAR)
    walls.box((0.0, 0.0, H * 0.32 + top_h * 0.56), (box.width * 0.98, box.length * 0.30, top_h * 1.12), "Stone")

    if dmg < 2:
        for sx in (-1.0, 1.0):
            _window_band(walls, sx * hw * 0.92, -hl * 0.43, hl * 0.43, H * 0.32 + top_h * 0.5, 3.2, 7, sx)
        roof.style(kind=TILE)
        roof.box((0.0, 0.0, H * 0.32 + top_h + 1.4), (box.width * 0.94, box.length * 0.96, 2.8), "Roof")
    if dmg >= 1:
        _rubble_pile(walls, r, 0.0, 0.0, hw * 0.8, hl * 0.8, 7 if dmg == 1 else 14)
    model.part_props[name] = {"env_embed_m": embed}


@env_part("stairs")
def stairs(model, name, p, box):
    """Stepped Mediterranean stone hillside staircase with masonry side parapets (infantry only)."""
    r = rng(p.get("seed", 1577))
    dmg = p.get("damage", 0)
    model.group(name)
    walls = model.mb(f"{name}_Walls", parent=name)
    hw, hl, H = box.hw, box.hl, box.height
    steps = 10
    step_l = box.length / steps
    parapet_h = 0.85 if dmg == 0 else 0.50 if dmg == 1 else 0.25
    step_h = (H - 0.85) / steps

    walls.style(kind=ASHLAR)
    for i in range(steps):
        y = -hl + (i + 0.5) * step_l
        zh = (i + 1) * step_h
        walls.box((0.0, y, zh * 0.5), (box.width * 0.82, step_l + 0.04, zh), "Stone")
    # Low side parapet walls flanking the steps (capped at H)
    for sx in (-1.0, 1.0):
        px = sx * (hw - 0.35)
        for i in range(steps):
            y = -hl + (i + 0.5) * step_l
            zh = min(H, (i + 1) * step_h + parapet_h)
            walls.box((px, y, zh * 0.5), (0.65, step_l + 0.04, zh), "Stone")
    if dmg >= 1:
        _rubble_pile(walls, r, 0.0, 0.0, hw * 0.45, hl * 0.45, 4 if dmg == 1 else 7, max_s=1.1)


@env_part("retaining_wall")
def retaining_wall(model, name, p, box):
    """Battered dressed-stone hillside retaining wall with top road parapet (H3/H6/H9)."""
    _ = p.get("seed", 1578)
    embed = float(p.get("embed", 2.0))
    model.group(name)
    walls = model.mb(f"{name}_Walls", parent=name)
    hw, hl, H = box.hw, box.hl, box.height

    walls.style(kind=ASHLAR)
    total_h = H + embed
    walls.box((0.0, 0.0, H - total_h * 0.5), (box.width, box.length, total_h), "Stone")
    # Buttress pilasters along downhill face (+X)
    for y in (-hl * 0.66, 0.0, hl * 0.66):
        walls.box((hw + 0.28, y, (H - 0.6) * 0.5), (0.65, 1.4, H - 0.6), "Stone")
    # Top parapet & stone coping
    walls.box((hw - 0.35, 0.0, H + 0.55), (0.72, box.length, 1.1), "Stone")
    walls.style(kind=CONCRETE)
    walls.box((hw - 0.35, 0.0, H + 1.16), (0.88, box.length, 0.18), "Stone")
    model.part_props[name] = {"env_embed_m": embed}
