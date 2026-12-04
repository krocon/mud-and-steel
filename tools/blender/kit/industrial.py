"""Industrial city buildings and harbor/rail landmarks around 1944 (prompts 155, 156):

- `roundhouse`: semicircular brick locomotive roundhouse with recessed turntable pit
- `station_vault`: grand arched brick-and-iron vaulted railway station hall
- `works_tower`: tall dark-brick and steel industrial hoist/coal tower
- `factory_hall`: modular brick industrial hall with pitched/sawtooth skylight roof
- `city_hall_tower`: brick town hall with central clock tower and spire
- `crane_harbor`: ochre steel portal jib crane for harbor quays
- `freighter`: coastal steel cargo freighter for harbor basins
- `silo`: six-cylinder concrete/steel silo battery with top conveyor headhouse
- `tank_storage`: cylindrical steel oil/fuel storage tank with conical roof and bund
- `freight_wagon`: static railway boxcar, coal hopper car, and loaded flatcar

Building types, not copies of named real works. Length runs along Y, width along X,
height along Z, base at z = 0. Damage uses broken cuts and rubble piles like
kit/city_landmarks.py.
"""

import math

from mathutils import Vector

from .city_landmarks import LATTICE_DARK, SASH, _beam, _dial, _glass, _holes, _lattice, _pyramid
from .env import env_part, rng
from .landmarks import _cut, _rubble

BRICK = 3       # Stone kind 3: brick
CONCRETE = 2    # Stone kind 2: concrete
ASHLAR = 1      # Stone kind 1: dressed stone
SLATE = 1       # Roof kind 1: dark slate
GALV = 2        # Metal kind 2: galvanized steel
RUST = 1        # Metal kind 1: rust
DARK_METAL = 3  # Metal kind 3: dark iron
STEEL = 0       # Metal kind 0: steel
LIME_PL = 0     # Plaster kind 0: warm lime/sandstone plaster
WHITE_PL = 2    # Plaster kind 2: whitewash
OCHRE_PL = 3    # Plaster kind 3: ochre


def _quad_wall(mb, a, b, z0, z1, mat="Stone", kind=BRICK):
    """Outward-facing vertical quad from 2D point a to b (counter-clockwise looking from above)."""
    mb.style(kind=kind)
    pts = [(a[0], a[1], z0), (b[0], b[1], z0), (b[0], b[1], z1), (a[0], a[1], z1)]
    mb.face(mb.verts(pts), mat)


def _rubble_ring(mb, r, cx, cy, rx, ry, n, mat="Stone", kind=BRICK):
    mb.style(kind=kind)
    for _ in range(n):
        ang = r.uniform(0.0, 2.0 * math.pi)
        rad = math.sqrt(r.uniform(0.15, 1.0))
        x = cx + math.cos(ang) * rx * rad
        y = cy + math.sin(ang) * ry * rad
        mb.blob((x, y, 0.0), (r.uniform(1.4, 3.6), r.uniform(1.4, 3.6), r.uniform(0.8, 2.1)),
                mat, seg=6, rings=3, rng=r, rough=0.32, flat_bottom=0.0, smooth=False)


# -- 1. Roundhouse (Ringlokschuppen with turntable) ------------------------------------


@env_part("roundhouse")
def roundhouse(model, name, p, box):
    """Semicircular 13-stall brick locomotive roundhouse around a masonry turntable pit
    (prompts 156, 261): bold radial standing-seam roof ribs, slim glazed skylight band,
    13 conical-capped smoke jacks, warm red-brick outer bays with pilasters & windows,
    half-open wooden bay doors, riveted turntable bridge with glazed operator's cab &
    13 crisp steel radial tracks on sleepers."""
    r = rng(p.get("seed", 1561))
    dmg = p.get("damage", 0)
    model.group(name)
    walls = model.mb(f"{name}_Walls", parent=name)
    roof = model.mb(f"{name}_Roof", parent=name) if dmg < 2 else None
    floor = model.mb(f"{name}_Floor", parent=name)

    hw, hl, H = box.hw, box.hl, box.height
    r_out = hw
    r_in = r_out * 0.50
    arc_cy = hl - r_out
    pit_r = min(r_in * 0.54, max(10.0, arc_cy + hl - 1.2))
    segs = 13  # 13 radial locomotive bays matching fabrikstadt.webp
    arc_pad = math.radians(6.0)
    a_start = -arc_pad
    a_span = math.pi + 2.0 * arc_pad
    wall_h = H * 0.62
    ridge_h = H * 0.85
    r_mid = (r_in + r_out) * 0.52

    # Circular ashlar-lined turntable pit + dark pit floor + raised coping ring
    pit_segs = 24
    rim_outer = pit_r + 1.15
    rim_top_z = 0.40
    floor.style(kind=ASHLAR)
    floor.cylinder((0.0, arc_cy, 0.0), (0.0, arc_cy, rim_top_z), rim_outer, rim_outer, seg=pit_segs, mat="Stone")
    floor.style(kind=DARK_METAL)
    floor.cylinder((0.0, arc_cy, rim_top_z - 0.14), (0.0, arc_cy, rim_top_z + 0.04),
                   pit_r, pit_r, seg=pit_segs, mat="Metal")
    # Small radial track apron stubs reaching -hl so ground footprint matches box.length cleanly
    for k_out in (-2, -1, 0, 1, 2):
        ang_out = -math.pi * 0.5 + k_out * 0.24
        ca, sa = math.cos(ang_out), math.sin(ang_out)
        t_end = (arc_cy + hl) / max(0.35, -sa)
        t0 = rim_outer
        t1 = min(t_end, rim_outer + max(2.0, arc_cy + hl - rim_outer))
        if t1 > t0 + 0.6:
            tm = 0.5 * (t0 + t1)
            tl = t1 - t0
            floor.style(kind=2)
            floor.oriented_box((ca * tm, arc_cy + sa * tm, 0.12),
                               (ca, sa, 0.0), (-sa, ca, 0.0), (tl, 2.5, 0.24), "Ground")
            floor.style(kind=GALV)
            for roff in (-0.72, 0.72):
                floor.oriented_box((ca * tm - sa * roff, arc_cy + sa * tm + ca * roff, 0.28),
                                   (ca, sa, 0.0), (-sa, ca, 0.0), (tl, 0.16, 0.14), "Metal")

    # Riveted steel turntable girder bridge + rails + glazed operator's cabin at one end
    tt_ang = 0.34 if dmg == 0 else (0.55 if dmg == 1 else 0.78)
    tt_dir = (math.cos(tt_ang), math.sin(tt_ang), 0.0)
    tt_side = (-math.sin(tt_ang), math.cos(tt_ang), 0.0)
    floor.style(kind=DARK_METAL)
    floor.oriented_box((0.0, arc_cy, rim_top_z + 0.35), tt_dir, tt_side, (pit_r * 1.94, 3.4, 0.72), "Metal")
    floor.style(kind=RUST)
    for s in (-1.0, 1.0):
        off = (tt_side[0] * s * 1.48, tt_side[1] * s * 1.48, 0.0)
        floor.oriented_box((off[0], arc_cy + off[1], rim_top_z + 0.92), tt_dir, tt_side,
                           (pit_r * 1.90, 0.22, 0.76), "Metal")
    floor.style(kind=GALV)
    for s in (-0.72, 0.72):
        off = (tt_side[0] * s, tt_side[1] * s, 0.0)
        floor.oriented_box((off[0], arc_cy + off[1], rim_top_z + 0.78), tt_dir, tt_side,
                           (pit_r * 1.92, 0.14, 0.12), "Metal")
    # Turntable operator's hut on one side of the bridge
    if dmg < 2:
        cab_r = pit_r * 0.55
        cab_x = tt_dir[0] * cab_r + tt_side[0] * 2.15
        cab_y = arc_cy + tt_dir[1] * cab_r + tt_side[1] * 2.15
        floor.style(kind=DARK_METAL)
        floor.oriented_box((cab_x, cab_y, rim_top_z + 1.65), tt_dir, tt_side, (2.4, 1.6, 2.2), "Metal")
        floor.style(kind=0)
        floor.oriented_box((cab_x, cab_y, rim_top_z + 2.05), tt_dir, tt_side, (2.48, 1.68, 0.72), "Glass")

    # 13 crisp radial approach tracks (dark cinder ballast + GALV steel rails) into every stall
    for k in range(segs):
        ang = a_start + a_span * (k + 0.5) / segs
        ca, sa = math.cos(ang), math.sin(ang)
        d_vec = (ca, sa, 0.0)
        s_vec = (-sa, ca, 0.0)
        t_mid = (rim_outer + r_in) * 0.5
        t_len = max(2.0, r_in - rim_outer)
        floor.style(kind=2)
        floor.oriented_box((ca * t_mid, arc_cy + sa * t_mid, 0.14),
                           d_vec, s_vec, (t_len, 2.4, 0.28), "Ground")
        floor.style(kind=GALV)
        for rail_off in (-0.72, 0.72):
            floor.oriented_box((ca * t_mid - sa * rail_off, arc_cy + sa * t_mid + ca * rail_off, 0.30),
                               d_vec, s_vec, (t_len, 0.15, 0.14), "Metal")

    # Curved 13-stall brick roundhouse bays
    for k in range(segs):
        a0 = a_start + a_span * k / segs
        a1 = a_start + a_span * (k + 1) / segs
        am = 0.5 * (a0 + a1)
        broken = (dmg == 1 and k in (3, 4, 9)) or (dmg == 2 and k not in (0, 6, 12))
        bay_h = wall_h * (0.44 if dmg == 2 else (0.72 if broken else 1.0))

        o0 = (r_out * math.cos(a0), arc_cy + r_out * math.sin(a0))
        o1 = (r_out * math.cos(a1), arc_cy + r_out * math.sin(a1))
        i0 = (r_in * math.cos(a0), arc_cy + r_in * math.sin(a0))
        i1 = (r_in * math.cos(a1), arc_cy + r_in * math.sin(a1))
        m0 = (r_mid * math.cos(a0), arc_cy + r_mid * math.sin(a0))
        m1 = (r_mid * math.cos(a1), arc_cy + r_mid * math.sin(a1))

        # Outer brick wall + sandstone plinth + brick pilaster + tall multi-pane window
        ow_dx, ow_dy = o1[0] - o0[0], o1[1] - o0[1]
        ow_len = math.hypot(ow_dx, ow_dy)
        ow_cx, ow_cy = 0.5 * (o0[0] + o1[0]), 0.5 * (o0[1] + o1[1])
        walls.style(kind=BRICK)
        walls.oriented_box((ow_cx, ow_cy, bay_h * 0.5),
                           (ow_dx, ow_dy, 0.0), (math.cos(am), math.sin(am), 0.0),
                           (ow_len + 0.45, 1.05, bay_h), "Stone")
        walls.oriented_box((o0[0], o0[1], bay_h * 0.5),
                           (math.cos(a0), math.sin(a0), 0.0), (-math.sin(a0), math.cos(a0), 0.0),
                           (1.45, 1.0, bay_h), "Stone")
        if k == segs - 1:
            walls.oriented_box((o1[0], o1[1], bay_h * 0.5),
                               (math.cos(a1), math.sin(a1), 0.0), (-math.sin(a1), math.cos(a1), 0.0),
                               (1.45, 1.0, bay_h), "Stone")
        if dmg < 2 and not broken:
            nx, ny = math.cos(am), math.sin(am)
            tx, ty = -ny, nx
            _glass(walls, (ow_cx + nx * 0.56, ow_cy + ny * 0.56), (nx, ny), (tx, ty),
                   ow_len * 0.60, 1.6, bay_h - 1.1)

        # Inner facade: brick piers, lintel, deep locomotive bay & occasional ajar wooden door leaves
        iw_dx, iw_dy = i1[0] - i0[0], i1[1] - i0[1]
        iw_len = math.hypot(iw_dx, iw_dy)
        iw_cx, iw_cy = 0.5 * (i0[0] + i1[0]), 0.5 * (i0[1] + i1[1])
        walls.style(kind=BRICK)
        walls.oriented_box((i0[0], i0[1], bay_h * 0.5),
                           (math.cos(a0), math.sin(a0), 0.0), (-math.sin(a0), math.cos(a0), 0.0),
                           (1.25, 1.15, bay_h), "Stone")
        if k == segs - 1:
            walls.oriented_box((i1[0], i1[1], bay_h * 0.5),
                               (math.cos(a1), math.sin(a1), 0.0), (-math.sin(a1), math.cos(a1), 0.0),
                               (1.25, 1.15, bay_h), "Stone")
        if dmg < 2:
            door_h = bay_h * 0.74
            walls.oriented_box((iw_cx, iw_cy, door_h + (bay_h - door_h) * 0.5),
                               (iw_dx, iw_dy, 0.0), (-math.cos(am), -math.sin(am), 0.0),
                               (iw_len + 0.2, 0.95, bay_h - door_h), "Stone")
            walls.style(kind=3)
            walls.oriented_box((iw_cx + math.cos(am) * 0.45, iw_cy + math.sin(am) * 0.45, door_h * 0.5),
                               (iw_dx, iw_dy, 0.0), (-math.cos(am), -math.sin(am), 0.0),
                               (iw_len * 0.74, 0.25, door_h), "Wood")
            if dmg == 0 and k in (2, 5, 8, 10):
                # Half-open timber bay door leaf angled out toward the turntable
                walls.style(kind=2)
                da = am + 0.42
                walls.oriented_box((i0[0] - math.cos(da) * 1.1, i0[1] - math.sin(da) * 1.1, door_h * 0.48),
                                   (-math.cos(da), -math.sin(da), 0.0), (math.sin(da), -math.cos(da), 0.0),
                                   (1.9, 0.16, door_h * 0.94), "Wood")

        # End brick gable walls at k=0 and k=segs-1
        if k == 0:
            ex, ey = 0.5 * (i0[0] + o0[0]), 0.5 * (i0[1] + o0[1])
            walls.style(kind=BRICK)
            walls.oriented_box((ex, ey, bay_h * 0.5),
                               (o0[0] - i0[0], o0[1] - i0[1], 0.0), (-math.sin(a0), math.cos(a0), 0.0),
                               (r_out - r_in, 1.1, bay_h), "Stone")
        if k == segs - 1:
            ex, ey = 0.5 * (i1[0] + o1[0]), 0.5 * (i1[1] + o1[1])
            walls.style(kind=BRICK)
            walls.oriented_box((ex, ey, bay_h * 0.5),
                               (o1[0] - i1[0], o1[1] - i1[1], 0.0), (-math.sin(a1), math.cos(a1), 0.0),
                               (r_out - r_in, 1.1, bay_h), "Stone")

        # Bay concrete floor sector
        floor.style(kind=CONCRETE)
        floor.face(floor.verts([(i0[0], i0[1], 0.14), (o0[0], o0[1], 0.14),
                                (o1[0], o1[1], 0.14), (i1[0], i1[1], 0.14)]), "Stone")

        # Pitched weathered slate/zinc roof + BOLD RADIAL STANDING-SEAM RIBS + slim glazed skylight + smoke jack!
        if dmg == 0 or (dmg == 1 and not broken):
            roof.style(kind=SLATE)
            roof.face(roof.verts([(o0[0], o0[1], wall_h), (o1[0], o1[1], wall_h),
                                  (m1[0], m1[1], ridge_h), (m0[0], m0[1], ridge_h)]), "Roof")
            roof.face(roof.verts([(m0[0], m0[1], ridge_h), (m1[0], m1[1], ridge_h),
                                  (i1[0], i1[1], wall_h), (i0[0], i0[1], wall_h)]), "Roof")
            # Prominent radial roof rib along every stall joint (fan signature from fabrikstadt.webp!)
            roof.style(kind=DARK_METAL)
            _beam(roof, (o0[0], o0[1], wall_h + 0.18), (m0[0], m0[1], ridge_h + 0.22), 0.42, "Metal")
            _beam(roof, (m0[0], m0[1], ridge_h + 0.22), (i0[0], i0[1], wall_h + 0.18), 0.42, "Metal")
            if k == segs - 1:
                _beam(roof, (o1[0], o1[1], wall_h + 0.18), (m1[0], m1[1], ridge_h + 0.22), 0.42, "Metal")
                _beam(roof, (m1[0], m1[1], ridge_h + 0.22), (i1[0], i1[1], wall_h + 0.18), 0.42, "Metal")
            # Slim dark-framed glazed clerestory skylight band (replaces chunky white boxes!)
            sm_cx, sm_cy = r_mid * math.cos(am), arc_cy + r_mid * math.sin(am)
            sk_len = math.hypot(m1[0] - m0[0], m1[1] - m0[1])
            roof.style(kind=0)
            roof.oriented_box((sm_cx, sm_cy, ridge_h + 0.45),
                              (m1[0] - m0[0], m1[1] - m0[1], 0.0), (math.cos(am), math.sin(am), 0.0),
                              (sk_len * 0.88, 2.6, 0.85), "Glass")
            roof.style(kind=SLATE)
            roof.oriented_box((sm_cx, sm_cy, ridge_h + 0.96),
                              (m1[0] - m0[0], m1[1] - m0[1], 0.0), (math.cos(am), math.sin(am), 0.0),
                              (sk_len * 0.94, 3.1, 0.24), "Roof")
            # Slender cylindrical smoke jack with conical hood per stall reaching H
            vr = r_in + (r_out - r_in) * 0.27
            vx, vy = vr * math.cos(am), arc_cy + vr * math.sin(am)
            roof.style(kind=DARK_METAL)
            roof.cylinder((vx, vy, wall_h + 0.5), (vx, vy, H - 0.32), 0.46, 0.36, seg=6, mat="Metal")
            roof.cylinder((vx, vy, H - 0.32), (vx, vy, H), 0.62, 0.12, seg=6, mat="Metal")
        elif dmg == 1 and broken:
            # Exposed radial roof truss rib over collapsed bay
            roof.style(kind=DARK_METAL)
            _beam(roof, (o0[0], o0[1], wall_h + 0.1), (m0[0], m0[1], ridge_h - 0.8), 0.38, "Metal")

    if dmg > 0:
        deb = model.mb(f"{name}_Debris", parent=name)
        _rubble_ring(deb, r, 0.0, arc_cy + r_mid * 0.4, r_out * 0.65, r_out * 0.35,
                     10 if dmg == 1 else 22, "Stone", BRICK)


# -- 2. Grand Vaulted Station Hall (West Bahnhofshalle, Prompt 260) --------------------


@env_part("station_vault")
def station_vault(model, name, p, box):
    """Grand arched sandstone-and-iron train station hall (prompts 156, 260):
    warm sandstone-ochre triumphal arched end gables & stepped corner pylons,
    radial-mullion glazed curtain wall over 4 dark track portals, 12-segment ribbed
    zinc-slate barrel vault with glazed ridge monitor, pilastered track-front arcade
    (-X) and lower parallel brick-and-slate rear annex wing (+X)."""
    r = rng(p.get("seed", 1562))
    dmg = p.get("damage", 0)
    model.group(name)
    walls = model.mb(f"{name}_Walls", parent=name)
    roof = model.mb(f"{name}_Roof", parent=name)
    floor = model.mb(f"{name}_Floor", parent=name)

    hw, hl, H = box.hw, box.hl, box.height
    # Reserve +X strip (~12 m) for the parallel lower rear brick concourse annex matching fabrikstadt.webp!
    annex_w = min(12.0, hw * 0.38)
    vault_x0 = -hw
    vault_x1 = hw - annex_w
    vault_cx = 0.5 * (vault_x0 + vault_x1)
    vault_hw = 0.5 * (vault_x1 - vault_x0)
    wall_h = H * 0.42
    vault_h = H * 0.905
    monitor_h = H
    bays = 12
    bay_len = box.length / bays

    # Platform floor
    floor.style(kind=CONCRETE)
    floor.box((0.0, 0.0, 0.20), (box.width - 0.5, box.length - 0.5, 0.40), "Stone")

    # Warm sandstone-ochre pilastered track-front side wall (-X) & inner vault spine wall
    for k in range(bays):
        y0 = -hl + k * bay_len
        ym = y0 + bay_len * 0.5
        broken = (dmg == 1 and k in (4, 5)) or (dmg == 2 and k in (1, 2, 4, 5, 7, 8, 10))
        bh = wall_h * (0.42 if (dmg == 2 and broken) else (0.72 if broken else 1.0))
        # Track-front wall (-X): monumental sandstone ashlar arcade with heavy pilasters & 2-tier tall windows
        walls.style(kind=ASHLAR)
        walls.box((vault_x0 + 0.90, ym, bh * 0.5), (1.6, bay_len - 0.08, bh), "Stone")
        walls.box((vault_x0 + 0.45, y0 + 0.55, bh * 0.5), (1.0, 1.55, bh), "Stone")
        if dmg < 2 and not broken:
            _glass(walls, (vault_x0 + 0.06, ym), (-1.0, 0.0), (0.0, -1.0), bay_len * 0.62, 1.8, bh * 0.48)
            _glass(walls, (vault_x0 + 0.06, ym), (-1.0, 0.0), (0.0, -1.0), bay_len * 0.62, bh * 0.58, bh - 1.4)
        # Vault spine wall at vault_x1 (brick)
        walls.style(kind=BRICK)
        walls.box((vault_x1 - 0.6, ym, bh * 0.5), (1.2, bay_len - 0.08, bh), "Stone")
    walls.style(kind=ASHLAR)
    walls.box((vault_x0 + 0.45, hl - 0.55, wall_h * 0.5), (1.0, 1.55, wall_h), "Stone")
    # Sandstone eave cornice & mid-string course along track front
    walls.box((vault_x0 + 0.72, 0.0, wall_h - 0.35), (1.7, box.length - 0.2, 0.72), "Stone")
    walls.box((vault_x0 + 0.65, 0.0, wall_h * 0.53), (1.5, box.length - 0.2, 0.50), "Stone")

    # Parallel lower brick-and-slate rear concourse annex wing along +X (vault_x1 .. +hw)
    annex_h = wall_h * 0.84
    annex_ridge = annex_h + 3.8
    annex_cx = 0.5 * (vault_x1 + hw)
    walls.style(kind=BRICK)
    walls.box((hw - 0.65, 0.0, annex_h * 0.5), (1.2, box.length - 0.4, annex_h), "Stone")
    walls.style(kind=ASHLAR)
    walls.box((hw - 0.60, 0.0, annex_h - 0.28), (1.35, box.length - 0.2, 0.56), "Stone")
    walls.style(kind=BRICK)
    for sy in (-1.0, 1.0):
        walls.box((annex_cx, sy * (hl - 0.65), annex_h * 0.5), (annex_w, 1.2, annex_h), "Stone")
    if dmg < 2:
        for k in range(bays):
            ym = -hl + (k + 0.5) * bay_len
            _glass(walls, (hw - 0.02, ym), (1.0, 0.0), (0.0, 1.0), bay_len * 0.56, 2.0, annex_h * 0.48)
            _glass(walls, (hw - 0.02, ym), (1.0, 0.0), (0.0, 1.0), bay_len * 0.56, annex_h * 0.58, annex_h - 1.5)
        roof.style(kind=SLATE)
        roof.face(roof.verts([(hw, -hl, annex_h), (hw, hl, annex_h),
                              (annex_cx, hl, annex_ridge), (annex_cx, -hl, annex_ridge)]), "Roof")
        roof.face(roof.verts([(annex_cx, -hl, annex_ridge), (annex_cx, hl, annex_ridge),
                              (vault_x1, hl, annex_h), (vault_x1, -hl, annex_h)]), "Roof")

    # Barrel vault roof arch profile across vault_x0 .. vault_x1
    arch_pts = 12
    arch_r_z = vault_h - wall_h

    def arch_xz(t):
        ang = math.pi * t
        return vault_cx + vault_hw * math.cos(ang), wall_h + arch_r_z * math.sin(ang)

    for k in range(bays):
        y0 = -hl + k * bay_len
        y1 = y0 + bay_len
        hole = (dmg == 1 and k in (4, 5)) or (dmg == 2 and k not in (0, 11))
        # Heavy structural dark-steel exterior arch rib at every bay boundary
        if dmg < 2 or k in (0, 2, 5, 7, 9, 11):
            roof.style(kind=DARK_METAL)
            for j in range(arch_pts):
                ax, az = arch_xz(j / arch_pts)
                bx, bz = arch_xz((j + 1) / arch_pts)
                _beam(roof, (ax, y0, az + 0.28), (bx, y0, bz + 0.28), 0.80, "Metal")
        if hole:
            continue
        for j in range(arch_pts):
            ax, az = arch_xz(j / arch_pts)
            bx, bz = arch_xz((j + 1) / arch_pts)
            # Full monumental ribbed iron-and-glass barrel vault (`j = 1..10`) with silvery zinc gutter eaves (`0, 11`)!
            if 1 <= j <= arch_pts - 2 and dmg < 2:
                roof.style(kind=0)
                roof.face(roof.verts([(ax, y0, az), (ax, y1, az), (bx, y1, bz), (bx, y0, bz)]), "Glass")
            else:
                roof.style(kind=SLATE)
                roof.face(roof.verts([(ax, y0, az), (ax, y1, az), (bx, y1, bz), (bx, y0, bz)]), "Roof")
        # Elevated glazed skylight ridge monitor (dark steel frame + glass + silvery zinc cap reaching exact H!)
        mon_w = vault_hw * 0.36
        roof.style(kind=0)
        roof.box((vault_cx, (y0 + y1) * 0.5, vault_h + (monitor_h - vault_h) * 0.44),
                 (mon_w, bay_len - 0.16, (monitor_h - vault_h) * 0.82), "Glass")
        roof.style(kind=SLATE)
        roof.box((vault_cx, (y0 + y1) * 0.5, monitor_h - 0.24), (mon_w + 1.2, bay_len, 0.48), "Roof")

    # Longitudinal dark-steel vault purlin glazing bars running full length across the glass barrel vault!
    if dmg == 0:
        roof.style(kind=DARK_METAL)
        for t_p in (1 / arch_pts, 3 / arch_pts, 5 / arch_pts, 7 / arch_pts, 9 / arch_pts, 11 / arch_pts):
            px_p, pz_p = arch_xz(t_p)
            roof.box((px_p, 0.0, pz_p + 0.24), (0.46, box.length - 1.2, 0.46), "Metal")

    # Monumental WARM SANDSTONE-OCHRE triumphal arch end gables at -hl and +hl!
    for sy in (-1.0, 1.0):
        y = sy * (hl - 0.95)
        # Massive stepped sandstone corner turret pylons flanking the great vault arch
        for sx in (-1.0, 1.0):
            px = vault_cx + sx * (vault_hw - 3.1)
            walls.style(kind=ASHLAR)
            walls.box((px, y, wall_h * 0.82), (6.0, 2.0, wall_h * 1.64), "Stone")
            walls.box((px, y, wall_h * 1.68), (6.5, 2.2, 1.15), "Stone")
            walls.box((px, y, wall_h * 1.92), (4.6, 1.8, 2.2), "Stone")
            if dmg < 2:
                roof.style(kind=SLATE)
                _pyramid(roof, px, y, 2.5, wall_h * 2.05, wall_h * 2.28, "Roof", half_y=1.0)
        # Bold curved sandstone triumphal arch rim wrapping the vault top!
        walls.style(kind=ASHLAR)
        for j in range(arch_pts):
            ax, az = arch_xz(j / arch_pts)
            bx, bz = arch_xz((j + 1) / arch_pts)
            _beam(walls, (ax, y, az + 0.35), (bx, y, bz + 0.35), 2.15, "Stone")
        # Framed station gable clock medallion mounted right at the arch crown!
        if dmg < 2:
            _dial(walls, (vault_cx, sy * (hl - 0.05), vault_h - 0.8), (0, int(sy)), 2.2)
        # Huge glazed semicircular curtain wall + radial iron mullions + 5 arched track portals
        if dmg < 2:
            _glass(walls, (vault_cx, sy * (hl - 0.14)), (0.0, sy), (-sy, 0.0),
                   vault_hw * 1.46, wall_h * 0.62, vault_h - 1.5)
            walls.style(kind=DARK_METAL)
            for frac in (-0.60, -0.36, -0.12, 0.12, 0.36, 0.60):
                mx = vault_cx + frac * vault_hw
                mz = wall_h + arch_r_z * math.sqrt(max(0.0, 1.0 - frac * frac))
                walls.box((mx, sy * (hl - 0.08), (wall_h * 0.62 + mz) * 0.5),
                          (0.50, 0.40, mz - wall_h * 0.62), "Metal")
            walls.box((vault_cx, sy * (hl - 0.08), wall_h), (vault_hw * 1.56, 0.55, 0.85), "Metal")
            walls.box((vault_cx, sy * (hl - 0.08), wall_h + arch_r_z * 0.46), (vault_hw * 1.38, 0.45, 0.55), "Metal")
        # Sandstone ground piers separating 5 grand dark track portals
        walls.style(kind=ASHLAR)
        for frac in (-0.44, -0.15, 0.15, 0.44):
            walls.box((vault_cx + frac * vault_hw, y, wall_h * 0.32), (1.8, 1.8, wall_h * 0.64), "Stone")
        walls.style(kind=3)
        walls.box((vault_cx, sy * (hl - 1.15), wall_h * 0.30), (vault_hw * 1.42, 0.45, wall_h * 0.60), "Wood")

    if dmg > 0:
        deb = model.mb(f"{name}_Debris", parent=name)
        _rubble_ring(deb, r, vault_cx, 0.0, vault_hw * 0.85, hl * 0.72, 10 if dmg == 1 else 22, "Stone", ASHLAR)


# -- 3. Industrial Works Tower (North Great Factory centerpiece, Prompt 258) -----------


@env_part("works_tower")
def works_tower(model, name, p, box):
    """Massive dark-brick and steel industrial hoist/coal tower (prompts 156, 258):
    sooty dark-brick core wrapped in a bold exterior dark-iron steel skeleton
    (corner columns, horizontal tie girders & X-cross bracing on all 4 facades),
    recessed industrial glazing, projecting eaves cornice, dark slate hipped roof,
    louvered ventilator lantern and twin steel exhaust stacks."""
    r = rng(p.get("seed", 1563))
    dmg = p.get("damage", 0)
    model.group(name)
    walls = model.mb(f"{name}_Walls", parent=name)
    roof = model.mb(f"{name}_Roof", parent=name) if dmg == 0 else None

    hw, hl, H = box.hw, box.hl, box.height
    shaft_h = H * 0.66
    head_h = H * 0.86
    sw, sl = hw * 0.84, hl * 0.84

    # Heavy concrete base plinth & dark-brick tower core
    walls.style(kind=CONCRETE)
    walls.box((0.0, 0.0, 1.5), (box.width, box.length, 3.0), "Stone")
    walls.style(kind=BRICK)
    walls.box((0.0, 0.0, 3.0 + (shaft_h - 3.0) * 0.5), (2 * sw, 2 * sl, shaft_h - 3.0), "Stone")

    # Bold exterior DARK_METAL structural steel frame: 4 corner stanchions, horizontal tie
    # girders at 4 levels, and diagonal X-bracing bays on all 4 facades!
    walls.style(kind=DARK_METAL)
    frame_w, frame_l = sw + 0.55, sl + 0.55
    for sx in (-1.0, 1.0):
        for sy in (-1.0, 1.0):
            walls.box((sx * frame_w, sy * frame_l, shaft_h * 0.5), (0.95, 0.95, shaft_h), "Metal")
    levels = [3.2, shaft_h * 0.36, shaft_h * 0.68, shaft_h - 0.3]
    for zc in levels:
        walls.box((0.0, 0.0, zc), (2 * frame_w + 0.4, 2 * frame_l + 0.4, 0.65), "Metal")
    # Exterior X-braces on lower & upper shaft panels
    for z0, z1 in ((levels[0], levels[1]), (levels[2], levels[3])):
        for sy in (-1.0, 1.0):
            y = sy * frame_l
            _beam(walls, (-frame_w, y, z0), (frame_w, y, z1), 0.32, "Metal")
            _beam(walls, (frame_w, y, z0), (-frame_w, y, z1), 0.32, "Metal")
        for sx in (-1.0, 1.0):
            x = sx * frame_w
            _beam(walls, (x, -frame_l, z0), (x, frame_l, z1), 0.32, "Metal")
            _beam(walls, (x, frame_l, z0), (x, -frame_l, z1), 0.32, "Metal")

    # Tall industrial multi-pane glazing strips on all 4 facades
    for side_n, side_t, dist_f, half_span in (
        ((0, 1), (1, 0), sl + 0.08, sw * 0.64),
        ((0, -1), (-1, 0), sl + 0.08, sw * 0.64),
        ((1, 0), (0, -1), sw + 0.08, sl * 0.64),
        ((-1, 0), (0, 1), sw + 0.08, sl * 0.64),
    ):
        for col in (-0.54, 0.0, 0.54):
            cx = side_n[0] * dist_f + side_t[0] * col * half_span
            cy = side_n[1] * dist_f + side_t[1] * col * half_span
            _glass(walls, (cx, cy), side_n, side_t, half_span * 0.34, 4.5, shaft_h - 2.2)

    # Projecting steel catwalk gallery & cantilevered hoist penthouse
    walls.style(kind=DARK_METAL)
    walls.box((0.0, 0.0, shaft_h + 0.55), (box.width, box.length, 1.1), "Metal")
    walls.style(kind=BRICK)
    walls.box((0.0, 0.0, shaft_h + 1.1 + (head_h - shaft_h - 1.1) * 0.5),
              (box.width * 0.92, box.length * 0.92, head_h - shaft_h - 1.1), "Stone")
    walls.style(kind=DARK_METAL)
    for sx in (-1.0, 1.0):
        for sy in (-1.0, 1.0):
            walls.box((sx * hw * 0.94, sy * hl * 0.94, (shaft_h + head_h) * 0.5),
                      (0.85, 0.85, head_h - shaft_h), "Metal")
    for side_n, side_t, dist_f, span in (
        ((0, 1), (1, 0), hl * 0.92 + 0.06, hw * 1.44),
        ((0, -1), (-1, 0), hl * 0.92 + 0.06, hw * 1.44),
        ((1, 0), (0, -1), hw * 0.92 + 0.06, hl * 1.44),
        ((-1, 0), (0, 1), hw * 0.92 + 0.06, hl * 1.44),
    ):
        _glass(walls, (side_n[0] * dist_f, side_n[1] * dist_f), side_n, side_t, span, shaft_h + 2.4, head_h - 1.2)

    # Dark slate hipped roof + stepped louvered ventilator cupola + twin iron stacks
    if dmg == 0:
        roof.style(kind=SLATE)
        _pyramid(roof, 0.0, 0.0, hw * 0.98, head_h, head_h + (H - head_h) * 0.46, "Roof", half_y=hl * 0.98)
        cup_z0 = head_h + (H - head_h) * 0.30
        cup_z1 = H - 1.6
        roof.style(kind=DARK_METAL)
        roof.box((0.0, 0.0, (cup_z0 + cup_z1) * 0.5), (hw * 0.56, hl * 0.56, cup_z1 - cup_z0), "Metal")
        roof.style(kind=SLATE)
        _pyramid(roof, 0.0, 0.0, hw * 0.64, cup_z1, H, "Roof", half_y=hl * 0.64)
        # Twin industrial roof vent stacks flanking the cupola
        roof.style(kind=DARK_METAL)
        for sx in (-1.0, 1.0):
            roof.cylinder((sx * hw * 0.68, 0.0, head_h + 0.5), (sx * hw * 0.68, 0.0, H - 1.2),
                          0.65, 0.55, seg=8, mat="Metal")

    if dmg > 0:
        cut_z = H * (0.74 if dmg == 1 else 0.38)
        _cut(walls, 0, cut_z, (0.12, -0.08))
        deb = model.mb(f"{name}_Debris", parent=name)
        _rubble_ring(deb, r, 0.0, 0.0, hw * 1.0, hl * 1.0, 8 if dmg == 1 else 16, "Stone", BRICK)


# -- 4. Modular Brick Factory Hall (Shedhalle / Industriehalle, Prompt 258) ------------


@env_part("factory_hall")
def factory_hall(model, name, p, box):
    """Modular European warm-brick industrial factory hall (prompts 155, 156, 258):
    brick walls with prominent pilasters & stepped gable parapets (Ortgang), tall
    multi-pane factory windows, gable freight doors, pitched slate roof with dark-framed
    glazed clerestory monitor & roof vents, and exposed dark steel trusses when damaged."""
    r = rng(p.get("seed", 1564))
    dmg = p.get("damage", 0)
    sawtooth = bool(p.get("sawtooth", False))
    model.group(name)
    walls = model.mb(f"{name}_Walls", parent=name)
    roof = model.mb(f"{name}_Roof", parent=name) if dmg < 2 else None
    floor = model.mb(f"{name}_Floor", parent=name)

    hw, hl, H = box.hw, box.hl, box.height
    eave_h = H * (0.62 if not sawtooth else 0.70)
    ridge_h = H * (0.86 if not sawtooth else 1.0)
    bays = max(4, int(round(box.length / 7.5)))
    bay_len = box.length / bays

    # Concrete floor
    floor.style(kind=CONCRETE)
    floor.box((0.0, 0.0, 0.15), (box.width - 0.4, box.length - 0.4, 0.30), "Stone")

    # Dressed-stone plinth & warm brick main walls
    walls.style(kind=ASHLAR)
    walls.box((0.0, 0.0, 0.55), (box.width, box.length, 1.1), "Stone")
    walls.style(kind=BRICK)
    walls.box((0.0, 0.0, 1.1 + (eave_h - 1.1) * 0.5), (box.width - 0.25, box.length - 0.25, eave_h - 1.1), "Stone")
    # Prominent rhythmic brick wall pilasters & tall multi-pane factory windows
    for sx in (-1.0, 1.0):
        for k in range(bays + 1):
            y = -hl + k * bay_len
            walls.style(kind=BRICK)
            walls.box((sx * (hw - 0.08), y, eave_h * 0.5), (0.72, 1.0, eave_h), "Stone")
            if k < bays:
                ym = y + bay_len * 0.5
                _glass(walls, (sx * (hw - 0.05), ym), (sx, 0.0), (0.0, sx), bay_len * 0.64, 1.9, eave_h - 1.3)
    # Sandstone eave string course
    walls.style(kind=ASHLAR)
    walls.box((0.0, 0.0, eave_h - 0.22), (box.width + 0.45, box.length + 0.45, 0.46), "Stone")

    # End gables with stepped brick parapet walls (Ortgang) & arched freight portals
    for sy in (-1.0, 1.0):
        walls.style(kind=3)
        walls.box((0.0, sy * (hl - 0.05), 2.8), (5.2, 0.3, 5.6), "Wood")
        _glass(walls, (0.0, sy * (hl - 0.05)), (0.0, sy), (-sy, 0.0), box.width * 0.58, 6.2, eave_h - 1.1)
        if not sawtooth:
            y = sy * (hl - 0.25)
            walls.style(kind=BRICK)
            pts = [(-hw, y, eave_h), (hw, y, eave_h), (0.0, y, ridge_h + 0.45)]
            if sy < 0:
                pts = list(reversed(pts))
            walls.face(walls.verts(pts), "Stone")
            # Raised brick gable parapet walls & sandstone coping crest
            for sx in (-1.0, 1.0):
                _beam(walls, (sx * hw, sy * (hl - 0.2), eave_h + 0.2),
                      (0.0, sy * (hl - 0.2), ridge_h + 0.55), 0.72, "Stone")

    # Pitched dark-slate roof with dark-framed glazed clerestory skylight monitor & vents
    if dmg < 2:
        if dmg == 0:
            roof.style(kind=SLATE)
            roof.face(roof.verts([(hw, -hl, eave_h), (hw, hl, eave_h), (0.0, hl, ridge_h), (0.0, -hl, ridge_h)]), "Roof")
            roof.face(roof.verts([(-hw, hl, eave_h), (-hw, -hl, eave_h), (0.0, -hl, ridge_h), (0.0, hl, ridge_h)]), "Roof")
            mon_w = box.width * 0.28
            mon_l = box.length * 0.78
            roof.style(kind=DARK_METAL)
            roof.box((0.0, 0.0, ridge_h + (H - ridge_h) * 0.42), (mon_w, mon_l, (H - ridge_h) * 0.84), "Metal")
            for sx in (-1.0, 1.0):
                _glass(roof, (sx * (mon_w * 0.5 + 0.04), 0.0), (sx, 0.0), (0.0, sx), mon_l * 0.90,
                       ridge_h + 0.2, H - 0.55)
            roof.style(kind=SLATE)
            roof.box((0.0, 0.0, H - 0.22), (mon_w + 1.0, mon_l + 0.6, 0.44), "Roof")
            # Small dark iron roof ventilator cowls
            roof.style(kind=DARK_METAL)
            for vy in (-hl * 0.65, 0.0, hl * 0.65):
                roof.cylinder((0.0, vy, H - 0.25), (0.0, vy, H), 0.45, 0.35, seg=6, mat="Metal")
        else:
            # Damaged: roof intact at ends, blasted open in middle bay revealing dark steel trusses!
            for y0, y1 in ((-hl, -hl * 0.22), (hl * 0.28, hl)):
                roof.style(kind=SLATE)
                roof.face(roof.verts([(hw, y0, eave_h), (hw, y1, eave_h), (0.0, y1, ridge_h), (0.0, y0, ridge_h)]), "Roof")
                roof.face(roof.verts([(-hw, y1, eave_h), (-hw, y0, eave_h), (0.0, y0, ridge_h), (0.0, y1, ridge_h)]), "Roof")
            roof.style(kind=DARK_METAL)
            for ty in (-hl * 0.14, 0.04 * hl, hl * 0.20):
                _beam(roof, (-hw, ty, eave_h), (0.0, ty, ridge_h), 0.32, "Metal")
                _beam(roof, (hw, ty, eave_h), (0.0, ty, ridge_h), 0.32, "Metal")
                _beam(roof, (-hw, ty, eave_h), (hw, ty, eave_h), 0.26, "Metal")

    if dmg > 0:
        cut_z = H * (0.76 if dmg == 1 else 0.36)
        _cut(walls, 0, cut_z, (0.09, 0.11))
        deb = model.mb(f"{name}_Debris", parent=name)
        _rubble_ring(deb, r, 0.0, 0.0, hw * 0.9, hl * 0.9, 8 if dmg == 1 else 18, "Stone", BRICK)


# -- 5. Town Hall with Central Clock Tower (Rathaus am Marktplatz, Prompt 262) ---------


@env_part("city_hall_tower")
def city_hall_tower(model, name, p, box):
    """Imposing European basilican brick-and-sandstone city church & hall with
    soaring 64 m sandstone bell/clock spire (prompts 156, 262):
    tall buttressed nave with clerestory lancets, lower flanked side aisles with
    lean-to slate roofs, monumental gabled plaza transept portal (+X) with circular
    rose window, stepped sandstone end gables, and a towering multi-tier sandstone
    clock-and-belfry tower crowned by 4 corner pinnacles and an octagonal needle spire."""
    r = rng(p.get("seed", 1565))
    dmg = p.get("damage", 0)
    model.group(name)
    walls = model.mb(f"{name}_Walls", parent=name)
    roof = model.mb(f"{name}_Roof", parent=name) if dmg < 2 else None
    tower = model.mb(f"{name}_Tower", parent=name)

    hw, hl, H = box.hw, box.hl, box.height
    nave_hw = hw * 0.64       # ~8.3 m half-width -> 16.6 m lofty central nave
    aisle_hw = hw - 0.4       # ~12.6 m -> 25.2 m full basilican footprint
    aisle_h = 9.8
    aisle_top = 12.8
    eave_h = 17.8
    ridge_h = 26.8
    tw = 5.4                  # bold 10.8 m square sandstone bell/clock tower!

    # 1. Stepped sandstone plinth & lower basilican side aisles (z = 0 .. aisle_h)
    walls.style(kind=ASHLAR)
    walls.box((0.0, 0.0, 1.2), (box.width - 0.2, box.length - 0.2, 2.4), "Stone")
    walls.style(kind=BRICK)
    walls.box((0.0, 0.0, 2.4 + (aisle_h - 2.4) * 0.5),
              (aisle_hw * 2.0, box.length - 1.6, aisle_h - 2.4), "Stone")
    walls.style(kind=ASHLAR)
    walls.box((0.0, 0.0, aisle_h - 0.28), (aisle_hw * 2.0 + 0.5, box.length - 1.2, 0.56), "Stone")

    # 2. Lofty central brick-and-sandstone nave clerestory (z = aisle_h .. eave_h)
    walls.style(kind=BRICK)
    walls.box((0.0, 0.0, eave_h * 0.5), (nave_hw * 2.0, box.length - 0.6, eave_h), "Stone")
    walls.style(kind=ASHLAR)
    # Sandstone eaves cornice & vertical corner buttresses at +/-Y nave ends
    walls.box((0.0, 0.0, eave_h - 0.35), (nave_hw * 2.0 + 0.7, box.length - 0.1, 0.70), "Stone")
    for sx in (-1.0, 1.0):
        for sy in (-1.0, 1.0):
            walls.box((sx * (nave_hw + 0.2), sy * (hl - 0.6), eave_h * 0.52), (1.7, 1.7, eave_h * 1.04), "Stone")
            walls.box((sx * (aisle_hw - 0.1), sy * (hl - 1.3), aisle_h * 0.5), (1.5, 1.5, aisle_h), "Stone")

    # 3. Monumental projecting gabled plaza transept (+X) & rear transept (-X)
    tran_l = 16.0
    walls.style(kind=ASHLAR)
    walls.box((0.0, 0.0, eave_h * 0.5), (box.width - 0.3, tran_l, eave_h), "Stone")
    # Triangular sandstone gable peaks on both transept ends (+X, -X) and nave ends (-Y, +Y)
    for sx in (-1.0, 1.0):
        gx = sx * (hw - 0.55)
        walls.style(kind=ASHLAR)
        for step_i in range(4):
            fz0 = eave_h + step_i * (ridge_h - eave_h) / 4.0
            fz1 = eave_h + (step_i + 1) * (ridge_h - eave_h) / 4.0
            fw = tran_l * (1.0 - (step_i + 0.35) / 4.2)
            walls.box((gx, 0.0, 0.5 * (fz0 + fz1)), (1.1, fw, fz1 - fz0), "Stone")
    for sy in (-1.0, 1.0):
        gy = sy * (hl - 0.55)
        walls.style(kind=ASHLAR)
        for step_i in range(4):
            fz0 = eave_h + step_i * (ridge_h - eave_h) / 4.0
            fz1 = eave_h + (step_i + 1) * (ridge_h - eave_h) / 4.0
            fw = nave_hw * 2.0 * (1.0 - (step_i + 0.35) / 4.2)
            walls.box((0.0, gy, 0.5 * (fz0 + fz1)), (fw, 1.1, fz1 - fz0), "Stone")
        # Tall triple Gothic lancet choir/west windows on both end facades!
        if dmg < 2:
            for wx_f, wh_hi in ((-0.46, eave_h - 1.8), (0.0, eave_h + 1.8), (0.46, eave_h - 1.8)):
                _glass(walls, (wx_f * nave_hw, sy * (hl - 0.04)), (0.0, sy), (-sy, 0.0), 2.1, 4.2, wh_hi)

    # 4. Rhythm of stepped sandstone buttresses & tall Gothic windows along 8 bays!
    bays = 8
    bay_step = (box.length - 4.0) / bays
    for sx in (-1.0, 1.0):
        for k in range(bays + 1):
            yb = -hl + 2.0 + k * bay_step
            if abs(yb) < tran_l * 0.5 + 0.4:
                continue
            walls.style(kind=ASHLAR)
            # Lower aisle buttress + stepped upper clerestory pilaster
            walls.box((sx * (aisle_hw + 0.15), yb, aisle_h * 0.5), (1.1, 1.15, aisle_h), "Stone")
            walls.box((sx * (nave_hw + 0.25), yb, (aisle_top + eave_h) * 0.5), (0.95, 1.1, eave_h - aisle_top), "Stone")
        for k in range(bays):
            ym = -hl + 2.0 + (k + 0.5) * bay_step
            if abs(ym) < tran_l * 0.5 + 0.6:
                continue
            if dmg < 2:
                # Aisle lancet window + tall upper clerestory stained window
                _glass(walls, (sx * (aisle_hw + 0.02), ym), (sx, 0.0), (0.0, sx), 2.1, 3.2, aisle_h - 1.4)
                _glass(walls, (sx * (nave_hw + 0.02), ym), (sx, 0.0), (0.0, sx), 2.3, aisle_top + 0.5, eave_h - 1.2)
                walls.style(kind=ASHLAR)
                walls.box((sx * (nave_hw + 0.10), ym, eave_h - 0.9), (0.35, 2.7, 0.42), "Stone")

    # 5. Grand Recessed Plaza Entrance Portal & Circular Rose Window on +X Transept!
    walls.style(kind=3)
    walls.box((hw - 0.12, 0.0, 3.6), (0.45, 5.2, 7.2), "Wood")
    walls.style(kind=ASHLAR)
    for py_s in (-3.1, 3.1):
        walls.box((hw - 0.05, py_s, 4.0), (1.2, 1.2, 8.0), "Stone")
    walls.box((hw - 0.05, 0.0, 7.8), (1.2, 7.4, 1.1), "Stone")
    if dmg < 2:
        # Large dark-glazed rose window medallion over the main square entrance!
        walls.style(kind=ASHLAR)
        walls.cylinder((hw - 0.28, 0.0, 13.8), (hw + 0.04, 0.0, 13.8), 3.3, 3.3, seg=12, mat="Stone")
        walls.style(kind=0)
        walls.cylinder((hw - 0.10, 0.0, 13.8), (hw + 0.12, 0.0, 13.8), 2.65, 2.65, seg=12, mat="Glass")

    # 6. Steep dark-slate cruciform nave, transept & side-aisle lean-to roofs!
    if dmg < 2:
        roof.style(kind=SLATE)
        # Main nave pitched roof
        roof.face(roof.verts([(nave_hw, -hl, eave_h), (nave_hw, hl, eave_h), (0.0, hl, ridge_h), (0.0, -hl, ridge_h)]), "Roof")
        roof.face(roof.verts([(-nave_hw, hl, eave_h), (-nave_hw, -hl, eave_h), (0.0, -hl, ridge_h), (0.0, hl, ridge_h)]), "Roof")
        # Cross transept pitched roof
        thl = tran_l * 0.5
        roof.face(roof.verts([(-hw, thl, eave_h), (hw, thl, eave_h), (hw, 0.0, ridge_h - 0.3), (-hw, 0.0, ridge_h - 0.3)]), "Roof")
        roof.face(roof.verts([(hw, -thl, eave_h), (-hw, -thl, eave_h), (-hw, 0.0, ridge_h - 0.3), (hw, 0.0, ridge_h - 0.3)]), "Roof")
        # Side-aisle lean-to roofs (north & south of transept, on both +/-X flanks)
        for sx in (-1.0, 1.0):
            for y0, y1 in ((-hl + 0.8, -thl), (thl, hl - 0.8)):
                if sx > 0:
                    roof.face(roof.verts([(aisle_hw + 0.2, y0, aisle_h), (aisle_hw + 0.2, y1, aisle_h),
                                          (nave_hw, y1, aisle_top), (nave_hw, y0, aisle_top)]), "Roof")
                else:
                    roof.face(roof.verts([(-aisle_hw - 0.2, y1, aisle_h), (-aisle_hw - 0.2, y0, aisle_h),
                                          (-nave_hw, y0, aisle_top), (-nave_hw, y1, aisle_top)]), "Roof")
        # Decorative iron ridge cresting & gable crosses
        roof.style(kind=DARK_METAL)
        roof.box((0.0, 0.0, ridge_h + 0.25), (0.28, box.length - 1.5, 0.55), "Metal")
        for sy in (-1.0, 1.0):
            roof.box((0.0, sy * (hl - 0.55), ridge_h + 1.4), (0.28, 0.28, 2.8), "Metal")
            roof.box((0.0, sy * (hl - 0.55), ridge_h + 2.0), (1.3, 0.24, 0.24), "Metal")

    # 7. SOARING 64 m MONUMENTAL PALE-SANDSTONE BELL & CLOCK TOWER (central crossing!)
    t_shaft = 34.5
    t_clock = 41.5
    t_belfry = 48.5
    tower.style(kind=ASHLAR)
    tower.box((0.0, 0.0, t_shaft * 0.5), (2 * tw, 2 * tw, t_shaft), "Stone")
    # Bold stepped sandstone corner buttresses running up the tower shaft
    for sx in (-1.0, 1.0):
        for sy in (-1.0, 1.0):
            tower.box((sx * (tw + 0.25), sy * (tw + 0.25), t_shaft * 0.44), (1.85, 1.85, t_shaft * 0.88), "Stone")
            tower.box((sx * (tw + 0.15), sy * (tw + 0.15), (t_shaft * 0.88 + t_clock) * 0.5),
                      (1.35, 1.35, t_clock - t_shaft * 0.88), "Stone")
    # Horizontal sandstone string courses on tower shaft
    for zc in (23.0, 29.0, t_shaft):
        tower.box((0.0, 0.0, zc), (2 * tw + 1.1, 2 * tw + 1.1, 0.72), "Stone")
    # Tall paired Gothic lancet sound openings on upper shaft (z = 24 .. 33 m)
    tower.style(kind=3)
    for dn in ((1, 0), (-1, 0), (0, 1), (0, -1)):
        for off in (-1.8, 1.8):
            lx = dn[0] * (tw + 0.06) + (0.0 if dn[0] else off)
            ly = dn[1] * (tw + 0.06) + (0.0 if dn[1] else off)
            tower.box((lx, ly, 29.0), (0.22 if dn[0] else 1.5, 0.22 if dn[1] else 1.5, 7.6), "Wood")

    # Monumental Clock Stage (z = 34.5 .. 41.5 m) with 4 bold framed clock dials (`_dial`)
    tower.style(kind=ASHLAR)
    tower.box((0.0, 0.0, (t_shaft + t_clock) * 0.5), (2 * tw + 0.65, 2 * tw + 0.65, t_clock - t_shaft), "Stone")
    dial_z = (t_shaft + t_clock) * 0.5
    for dn in ((1, 0), (-1, 0), (0, 1), (0, -1)):
        _dial(tower, (dn[0] * (tw + 0.40), dn[1] * (tw + 0.40), dial_z), dn, 2.45)

    # Ornate Corbelled Stone Gallery + 4 Corner Pinnacle Spirelets framing the Belfry Lantern!
    tower.style(kind=ASHLAR)
    tower.box((0.0, 0.0, t_clock + 0.55), (2 * tw + 1.65, 2 * tw + 1.65, 1.10), "Stone")
    for sx in (-1.0, 1.0):
        for sy in (-1.0, 1.0):
            px_p, py_p = sx * (tw + 0.15), sy * (tw + 0.15)
            tower.style(kind=ASHLAR)
            tower.box((px_p, py_p, t_clock + 3.2), (1.7, 1.7, 4.4), "Stone")
            tower.style(kind=SLATE)
            _pyramid(tower, px_p, py_p, 1.05, t_clock + 5.4, t_clock + 9.2, "Roof")

    # Recessed Gothic Belfry Lantern Stage (z = 42.1 .. 48.5 m) with dark acoustic louvres
    bw = tw * 0.78
    tower.style(kind=ASHLAR)
    tower.box((0.0, 0.0, (t_clock + 1.1 + t_belfry) * 0.5), (2 * bw, 2 * bw, t_belfry - t_clock - 1.1), "Stone")
    tower.box((0.0, 0.0, t_belfry - 0.3), (2 * bw + 0.8, 2 * bw + 0.8, 0.65), "Stone")
    tower.style(kind=3)
    for dn in ((1, 0), (-1, 0), (0, 1), (0, -1)):
        for off in (-1.35, 1.35):
            lx = dn[0] * (bw + 0.06) + (0.0 if dn[0] else off)
            ly = dn[1] * (bw + 0.06) + (0.0 if dn[1] else off)
            tower.box((lx, ly, (t_clock + 1.4 + t_belfry) * 0.5),
                      (0.18 if dn[0] else 1.25, 0.18 if dn[1] else 1.25, 4.4), "Wood")

    # Soaring Steep Octagonal Dark-Slate Needle Spire + Tall Iron Finial Cross reaching exact H = 64 m!
    tower.style(kind=SLATE)
    tower.cylinder((0.0, 0.0, t_belfry), (0.0, 0.0, H - 3.2), bw * 1.15, 0.25, seg=8, mat="Roof")
    tower.style(kind=DARK_METAL)
    tower.cylinder((0.0, 0.0, H - 3.4), (0.0, 0.0, H), 0.22, 0.06, seg=6, mat="Metal")
    tower.box((0.0, 0.0, H - 1.5), (2.2, 0.26, 0.28), "Metal")
    tower.box((0.0, 0.0, H - 1.5), (0.26, 2.2, 0.28), "Metal")

    if dmg > 0:
        cut_z = 32.0 if dmg == 1 else 13.0
        _cut(walls, 0, cut_z, (0.10, -0.07))
        if dmg == 1:
            _cut(roof, 0, cut_z, (0.10, -0.07))
        _cut(tower, 0, cut_z + (9.0 if dmg == 1 else 3.0), (0.10, -0.07))
        deb = model.mb(f"{name}_Debris", parent=name)
        _rubble_ring(deb, r, 0.0, 0.0, hw * 0.9, hl * 0.85, 8 if dmg == 1 else 16, "Stone", ASHLAR)


# -- 6. Portal Harbor Crane & Heavy South-Quay Gantry Crane (Prompts 156, 264) ---------


@env_part("crane_harbor")
def crane_harbor(model, name, p, box):
    """Industrial ochre-yellow harbor quay crane (prompts 155, 156, 264):
    `variant` = 'jib' (four-legged steel-lattice portal luffing jib crane in rich
                 industrial mustard-ochre with glazed pulpit cab, rear counterweight,
                 A-frame gantry, diagonal lattice boom, stay cables & hanging hook) or
                'gantry' (heavy boxy South Quay portal bridge/hammerhead crane for O9
                 with 4-leg splayed portal, overhead box truss girder & traveling hoist)."""
    r = rng(p.get("seed", 1566))
    dmg = p.get("damage", 0)
    variant = p.get("variant", "jib")
    model.group(name)
    walls = model.mb(f"{name}_Walls", parent=name)

    hw, hl, H = box.hw, box.hl, box.height

    if variant == "gantry":
        # Heavy South Quay boxy gantry/bridge crane (O9 in fabrikstadt.webp, 16 x 22 x 22 m)
        px = hw * 0.86
        py = hl * 0.56
        girder_z0 = H * 0.62
        girder_z1 = H * 0.84
        # 4 wide-splayed riveted steel portal legs + bogies on quay rails
        for sx in (-1.0, 1.0):
            walls.style(kind=DARK_METAL)
            walls.box((sx * px, 0.0, 0.55), (1.35, py * 2.15, 1.10), "Metal")
            for sy in (-1.0, 1.0):
                walls.style(kind=RUST)
                _beam(walls, (sx * px, sy * py, 0.9), (sx * px * 0.78, sy * py * 0.78, girder_z0), 0.78, "Metal")
            # Side portal lattice X-bracing between fore and aft legs
            _lattice(walls, [
                (sx * px, -py, 1.2), (sx * px, py, 1.2),
                (sx * px * 0.78, py * 0.78, girder_z0), (sx * px * 0.78, -py * 0.78, girder_z0),
            ], 2, 2, kind=0, dark=False)
        # Cross portal tie girders high enough for trucks & trains underneath (z = 8.2 m)
        walls.style(kind=DARK_METAL)
        for sy in (-1.0, 1.0):
            _beam(walls, (-px * 0.86, sy * py * 0.86, 8.2), (px * 0.86, sy * py * 0.86, 8.2), 0.55, "Metal")
        # Massive overhead horizontal boxed lattice gantry boom (-hl .. +hl)
        bw = px * 1.48
        walls.style(kind=OCHRE_PL)
        for sx in (-1.0, 1.0):
            walls.box((sx * (bw * 0.5), 0.0, girder_z0), (0.55, box.length, 0.65), "Plaster")
            walls.box((sx * (bw * 0.5), 0.0, girder_z1), (0.50, box.length, 0.58), "Plaster")
            _lattice(walls, [
                (sx * (bw * 0.5), -hl, girder_z0), (sx * (bw * 0.5), hl, girder_z0),
                (sx * (bw * 0.5), hl, girder_z1), (sx * (bw * 0.5), -hl, girder_z1),
            ], 8, 1, kind=0, dark=False)
        # Cross ties along top & bottom of box girder
        walls.style(kind=DARK_METAL)
        for iy in range(-3, 4):
            gy = iy * (box.length / 7.0)
            walls.box((0.0, gy, girder_z0), (bw, 0.42, 0.48), "Metal")
            walls.box((0.0, gy, girder_z1), (bw, 0.42, 0.44), "Metal")
        # Elevated ochre machinery house & glazed control cab atop gantry reaching H
        walls.style(kind=OCHRE_PL)
        walls.box((0.0, -hl * 0.12, 0.5 * (girder_z1 + H - 0.35)), (bw * 0.68, 7.6, H - girder_z1 - 0.35), "Plaster")
        walls.style(kind=SLATE)
        walls.box((0.0, -hl * 0.12, H - 0.22), (bw * 0.74, 8.0, 0.44), "Roof")
        _glass(walls, (0.0, -hl * 0.12 + 3.82), (0.0, 1.0), (1.0, 0.0), bw * 0.52, girder_z1 + 0.6, H - 0.75)
        # Traveling hoist trolley + dangling cable & cargo hook out over the quay (+Y)
        walls.style(kind=DARK_METAL)
        walls.box((0.0, hl * 0.56, girder_z0 - 0.65), (3.4, 3.6, 1.3), "Metal")
        _beam(walls, (0.0, hl * 0.56, girder_z0 - 1.2), (0.0, hl * 0.56, 6.2), 0.14, "Metal")
        walls.box((0.0, hl * 0.56, 5.8), (0.95, 0.95, 1.15), "Metal")
        return

    # Standard Portalkran / Wippkran (10 x 18 x 28 m)
    px, py = hw * 0.84, hl * 0.44
    deck_z = 8.8

    if dmg == 2:
        # Collapsed ochre crane boom and twisted portal on the quay (inside intact bounds!)
        walls.style(kind=DARK_METAL)
        for sx in (-1.0, 1.0):
            for sy in (-1.0, 1.0):
                walls.box((sx * px, sy * py, 0.65), (1.1, 1.1, 1.3), "Metal")
        walls.style(kind=OCHRE_PL)
        walls.oriented_box((0.0, 0.0, 1.65), (0.28, 0.96, 0.04), (0.96, -0.28, 0.0), (5.2, 3.8, 3.0), "Plaster")
        walls.style(kind=RUST)
        _beam(walls, (-1.2, -hl * 0.72, 1.3), (1.2, hl * 0.78, 2.4), 0.72, "Metal")
        deb = model.mb(f"{name}_Debris", parent=name)
        deb.style(kind=RUST)
        for _ in range(5):
            deb.blob((r.uniform(-hw * 0.45, hw * 0.45), r.uniform(-hl * 0.45, hl * 0.45), 0.0),
                     (r.uniform(0.6, 1.1), r.uniform(0.6, 1.1), r.uniform(0.4, 0.9)),
                     "Metal", seg=6, rings=2, rng=r, rough=0.3, flat_bottom=0.0, smooth=False)
        return

    # 4 Splayed dark-steel & rust-ochre portal legs + rail bogies + cross portal arches
    for sx in (-1.0, 1.0):
        walls.style(kind=DARK_METAL)
        for sy in (-1.0, 1.0):
            walls.box((sx * px, sy * py, 0.55), (1.25, 2.35, 1.10), "Metal")
            walls.style(kind=RUST)
            _beam(walls, (sx * px, sy * py, 0.9), (sx * px * 0.68, sy * py * 0.68, deck_z), 0.72, "Metal")
            walls.style(kind=DARK_METAL)
        _beam(walls, (sx * px, -py, 1.05), (sx * px, py, 1.05), 0.46, "Metal")
        # Side portal lattice infill (ochre-rust truss panel)
        _lattice(walls, [
            (sx * px, -py, 1.2), (sx * px, py, 1.2),
            (sx * px * 0.68, py * 0.68, deck_z), (sx * px * 0.68, -py * 0.68, deck_z),
        ], 2, 2, kind=0, dark=False)
    # High portal cross girders leaving clear road/rail lane underneath
    walls.style(kind=DARK_METAL)
    for sy in (-1.0, 1.0):
        _beam(walls, (-px * 0.75, sy * py * 0.75, deck_z - 1.8), (px * 0.75, sy * py * 0.75, deck_z - 1.8), 0.42, "Metal")
    # Portal slewing platform + safety guardrail + cylindrical slewing pedestal
    walls.box((0.0, 0.0, deck_z), (px * 1.58, py * 1.58, 0.95), "Metal")
    for sx in (-1.0, 1.0):
        walls.box((sx * (px * 0.78), 0.0, deck_z + 1.05), (0.09, py * 1.56, 0.10), "Metal")
        walls.box((0.0, sx * (py * 0.78), deck_z + 1.05), (px * 1.56, 0.09, 0.10), "Metal")
    walls.cylinder((0.0, 0.0, deck_z + 0.45), (0.0, 0.0, deck_z + 2.15), 2.0, 1.8, seg=10, mat="Metal")

    # Rich industrial ochre-yellow machinery house + rear counterweight + glazed operator pulpit
    cab_z0 = deck_z + 2.15
    cab_z1 = cab_z0 + 4.45
    walls.style(kind=OCHRE_PL)
    walls.box((0.0, -0.6, (cab_z0 + cab_z1) * 0.5), (4.8, 6.6, cab_z1 - cab_z0), "Plaster")
    # Projecting glazed operator control pulpit at front (+Y)
    walls.box((0.0, 3.1, cab_z0 + 2.3), (3.4, 1.4, 3.0), "Plaster")
    _glass(walls, (0.0, 3.84), (0.0, 1.0), (1.0, 0.0), 3.0, cab_z0 + 1.3, cab_z1 - 0.45)
    for sx in (-1.0, 1.0):
        _glass(walls, (sx * 1.74, 3.1), (sx, 0.0), (0.0, sx), 1.15, cab_z0 + 1.3, cab_z1 - 0.45)
    # Heavy rounded rear counterweight ballast block (-Y)
    walls.style(kind=DARK_METAL)
    walls.box((0.0, -4.35, cab_z0 + 1.75), (4.6, 1.6, 3.3), "Metal")
    walls.style(kind=SLATE)
    walls.box((0.0, -0.6, cab_z1 + 0.16), (5.0, 6.9, 0.32), "Roof")

    # Tall ochre-yellow A-frame apex gantry atop machinery house
    apex_z = cab_z1 + 5.6
    walls.style(kind=OCHRE_PL)
    for sx in (-1.5, 1.5):
        _beam(walls, (sx, -2.6, cab_z1), (sx * 0.58, -0.4, apex_z), 0.44, "Plaster")
        _beam(walls, (sx, 1.9, cab_z1), (sx * 0.58, -0.4, apex_z), 0.44, "Plaster")
    _beam(walls, (-1.05, -0.4, apex_z), (1.05, -0.4, apex_z), 0.48, "Plaster")

    # Long steeply angled ochre-yellow lattice jib boom reaching +hl and exact H (28 m!)
    tip_y = hl * (0.94 if dmg == 0 else 0.68)
    tip_z = H if dmg == 0 else H * 0.60
    boom_base_y = 2.4
    boom_base_z = cab_z0 + 1.9
    for sx in (-1.0, 1.0):
        bx0 = sx * 1.20
        bx1 = sx * 0.46
        walls.style(kind=OCHRE_PL)
        _beam(walls, (bx0, boom_base_y, boom_base_z), (bx1, tip_y, tip_z), 0.38, "Plaster")
        _beam(walls, (bx0, boom_base_y, boom_base_z + 1.65), (bx1, tip_y, tip_z - 0.95), 0.34, "Plaster")
        _lattice(walls, [
            (bx0, boom_base_y, boom_base_z),
            (bx1, tip_y, tip_z - 0.95),
            (bx1, tip_y, tip_z),
            (bx0, boom_base_y, boom_base_z + 1.65),
        ], 11, 1, kind=0, dark=False)
    # Cross spreader struts + head sheave pulley
    walls.style(kind=DARK_METAL)
    walls.cylinder((-0.55, tip_y, tip_z - 0.45), (0.55, tip_y, tip_z - 0.45), 0.55, 0.55, seg=8, mat="Metal")
    # Twin luffing stay cables (apex -> tip) + counterweight tie + vertical hoist line & hook block
    for sx in (-0.55, 0.55):
        _beam(walls, (sx, -0.4, apex_z), (sx * 0.85, tip_y, tip_z - 0.15), 0.16, "Metal")
        _beam(walls, (sx, -0.4, apex_z), (sx * 0.85, -4.2, cab_z0 + 2.2), 0.18, "Metal")
    if dmg == 0:
        _beam(walls, (0.0, tip_y, tip_z - 0.45), (0.0, tip_y, deck_z + 1.2), 0.15, "Metal")
        walls.box((0.0, tip_y, deck_z + 0.9), (0.85, 0.85, 1.10), "Metal")


# -- 7. Coastal Cargo Freighter (Frachter im Osthafen, Prompts 156, 265) ---------------


@env_part("freighter")
def freighter(model, name, p, box):
    """1930s/40s European three-island steel coastal cargo freighter (prompts 156, 265):
    sleek 10-station dark anthracite-steel hull with sharp raked bow & cruiser stern,
    distinct red waterline boot-topping, raised forecastle & poop with windlass and
    bulwarks, 3 ribbed cargo hatches with deck crates, 3-tier warm-cream bridge house
    with dark wheelhouse window strip, 2 white lifeboats in curved davits, raked funnel
    with red shipping band, twin ochre masts & angled cargo derricks (one swung toward quay)."""
    r = rng(p.get("seed", 1567))
    dmg = p.get("damage", 0)
    model.group(name)
    walls = model.mb(f"{name}_Walls", parent=name)
    deck = model.mb(f"{name}_Deck", parent=name)

    hw, hl, H = box.hw, box.hl, box.height
    hull_h = 5.8
    # 10 sleek lofted hull stations along Y (-hl stern .. +hl sharp raked bow)
    stations = [
        (-1.00, 0.12, 0.24, 0.95),
        (-0.92, 0.52, 0.66, 0.50),
        (-0.78, 0.82, 0.90, 0.15),
        (-0.62, 0.96, 0.99, 0.00),
        (-0.30, 1.00, 1.00, 0.00),
        ( 0.30, 1.00, 1.00, 0.00),
        ( 0.60, 0.92, 0.96, 0.05),
        ( 0.78, 0.66, 0.76, 0.35),
        ( 0.91, 0.30, 0.42, 0.85),
        ( 1.00, 0.02, 0.05, 1.55),
    ]
    rings_low = []
    rings_hi = []
    wl_z = 2.0
    for fy, wb, wt, sheer in stations:
        y = fy * hl
        z_top = hull_h + sheer
        rings_low.append([
            (-hw * wb * 0.90, y, 0.0),
            ( hw * wb * 0.90, y, 0.0),
            ( hw * wt, y, wl_z),
            (-hw * wt, y, wl_z),
        ])
        rings_hi.append([
            (-hw * wt, y, wl_z),
            ( hw * wt, y, wl_z),
            ( hw * wt, y, z_top),
            (-hw * wt, y, z_top),
        ])
    walls.style(kind=1)  # oxblood/warning-red anti-fouling boot-topping waterline
    walls.loft(rings_low, "Paint")
    walls.style(kind=DARK_METAL)
    walls.loft(rings_hi, "Metal")

    # Raised bulwark side rails along forward & aft well decks + white inner trim
    walls.style(kind=DARK_METAL)
    for sx in (-1.0, 1.0):
        for wy0, wy1 in ((hl * 0.14, hl * 0.68), (-hl * 0.68, -hl * 0.28)):
            walls.box((sx * (hw * 0.97), 0.5 * (wy0 + wy1), hull_h + 0.58), (0.28, wy1 - wy0, 1.15), "Metal")
    # Anchor hawse pipes at bow
    walls.style(kind=GALV)
    for sx in (-1.0, 1.0):
        walls.box((sx * (hw * 0.34), hl * 0.90, hull_h - 0.6), (0.45, 0.9, 0.7), "Metal")

    # Warm planked weather deck + raised Forecastle (+Y) & Poop (-Y) decks with anchor windlass
    deck.style(kind=0)
    deck.box((0.0, 0.0, hull_h + 0.06), (hw * 1.88, hl * 1.50, 0.24), "Wood")
    # Forecastle deck (+Y)
    walls.style(kind=DARK_METAL)
    walls.box((0.0, hl * 0.79, hull_h + 1.25), (hw * 1.24, hl * 0.20, 2.35), "Metal")
    deck.style(kind=0)
    deck.box((0.0, hl * 0.79, hull_h + 2.46), (hw * 1.20, hl * 0.19, 0.18), "Wood")
    # Anchor windlass & twin mooring bollards on forecastle
    deck.style(kind=DARK_METAL)
    deck.box((0.0, hl * 0.80, hull_h + 3.05), (2.4, 1.6, 1.05), "Metal")
    # Poop deck (-Y) + aft steering house
    walls.style(kind=DARK_METAL)
    walls.box((0.0, -hl * 0.79, hull_h + 1.05), (hw * 1.44, hl * 0.20, 2.00), "Metal")
    deck.style(kind=WHITE_PL)
    deck.box((0.0, -hl * 0.78, hull_h + 2.95), (hw * 0.82, 5.2, 1.8), "Plaster")

    # 3 Detailed cargo hatches (2 forward, 1 aft) with dark steel coamings, canvas covers & deck crates
    for idx_h, (hy, hlen) in enumerate(((hl * 0.52, 11.5), (hl * 0.26, 12.2), (-hl * 0.48, 12.8))):
        deck.style(kind=DARK_METAL)
        deck.box((0.0, hy, hull_h + 0.78), (hw * 1.18, hlen, 1.38), "Metal")
        if dmg < 2:
            deck.style(kind=0)
            deck.box((0.0, hy, hull_h + 1.56), (hw * 1.10, hlen - 0.5, 0.36), "Canvas")
            # Hatch tarpaulin ribs
            deck.style(kind=DARK_METAL)
            for rb in (-0.34, 0.0, 0.34):
                deck.box((0.0, hy + rb * hlen, hull_h + 1.76), (hw * 1.12, 0.22, 0.10), "Metal")
            # Stacked wooden deck cargo crates beside hatch coamings
            deck.style(kind=1)
            deck.box((hw * 0.72, hy - 1.2, hull_h + 0.82), (1.8, 2.8, 1.35), "Wood")
            if idx_h == 1:
                deck.box((-hw * 0.72, hy + 1.0, hull_h + 0.72), (1.6, 2.4, 1.15), "Wood")

    # 3-Tier warm-cream midships bridge superstructure (slightly aft of center)
    sup_y = -hl * 0.08
    sup_h1 = hull_h + 3.2
    sup_h2 = sup_h1 + 2.8
    sup_h3 = sup_h2 + 2.5
    walls.style(kind=WHITE_PL)
    # Tier 1: main accommodation deckhouse
    walls.box((0.0, sup_y, 0.5 * (hull_h + sup_h1)), (hw * 1.82, 22.0, sup_h1 - hull_h), "Plaster")
    # Tier 2: boat deck house + white railing rim
    walls.box((0.0, sup_y + 0.8, 0.5 * (sup_h1 + sup_h2)), (hw * 1.48, 15.2, sup_h2 - sup_h1), "Plaster")
    # Tier 3: wheelhouse + projecting port/starboard bridge wings + monkey island roof
    walls.box((0.0, sup_y + 3.2, 0.5 * (sup_h2 + sup_h3)), (hw * 1.78, 5.4, sup_h3 - sup_h2), "Plaster")
    walls.box((0.0, sup_y + 3.0, sup_h3 + 0.25), (hw * 1.84, 5.8, 0.35), "Plaster")
    # Crisp dark bridge wheelhouse windows facing forward (+Y) & sides
    _glass(walls, (0.0, sup_y + 5.94), (0.0, 1.0), (1.0, 0.0), hw * 1.38, sup_h2 + 0.85, sup_h3 - 0.35)
    for sx in (-1.0, 1.0):
        _glass(walls, (sx * (hw * 0.90), sup_y + 3.2), (sx, 0.0), (0.0, sx), 3.6, sup_h2 + 0.85, sup_h3 - 0.35)
        # Side deckhouse porthole strips
        _glass(walls, (sx * (hw * 0.92), sup_y), (sx, 0.0), (0.0, sx), 16.0, hull_h + 1.3, hull_h + 2.3)

    # 2 Sculpted white lifeboats hanging in curved dark steel davits on boat deck!
    for sx in (-1.0, 1.0):
        bx = sx * (hw * 0.86)
        by = sup_y - 2.6
        bz = sup_h1 + 1.25
        deck.style(kind=WHITE_PL)
        deck.box((bx, by, bz), (1.75, 5.8, 1.20), "Plaster")
        deck.style(kind=0)
        deck.box((bx, by, bz + 0.65), (1.62, 5.4, 0.22), "Canvas")
        deck.style(kind=DARK_METAL)
        for dy in (-2.5, 2.5):
            _beam(deck, (sx * (hw * 0.74), by + dy, sup_h1), (bx + sx * 0.15, by + dy, bz + 1.25), 0.18, "Metal")

    # Slightly aft-raked classic cargo steamer funnel (dark steel + bold red company band!)
    fun_y = sup_y - 3.6
    rake_y = -0.65
    walls.style(kind=DARK_METAL)
    walls.cylinder((0.0, fun_y, sup_h2 - 0.2), (0.0, fun_y + rake_y * 0.4, sup_h3 + 1.4),
                   2.05, 1.92, seg=14, mat="Metal", smooth=True)
    walls.style(kind=1)  # Bright red shipping company band
    walls.cylinder((0.0, fun_y + rake_y * 0.4, sup_h3 + 1.4), (0.0, fun_y + rake_y * 0.78, sup_h3 + 4.0),
                   1.92, 1.78, seg=14, mat="Paint", smooth=True)
    walls.style(kind=DARK_METAL)
    walls.cylinder((0.0, fun_y + rake_y * 0.78, sup_h3 + 4.0), (0.0, fun_y + rake_y, sup_h3 + 5.7),
                   1.78, 1.72, seg=14, mat="Metal", smooth=True)
    # Small twin cowl ventilators beside funnel
    walls.style(kind=WHITE_PL)
    for sx in (-2.8, 2.8):
        walls.cylinder((sx, fun_y + 1.6, sup_h2), (sx, fun_y + 1.6, sup_h2 + 2.4), 0.42, 0.48, seg=8, mat="Plaster")

    # Fore & aft steel cargo masts + crosstrees + 4 angled cargo derricks + stay cables (reach exact H)
    if dmg < 2:
        for mi, (my, d_dir) in enumerate(((hl * 0.39, 1.0), (-hl * 0.34, -1.0))):
            mast_top = H if dmg == 0 else H * 0.70
            walls.style(kind=OCHRE_PL)
            walls.cylinder((0.0, my, hull_h), (0.0, my, mast_top), 0.54, 0.24, seg=10, mat="Plaster", smooth=True)
            # Mast winch house base & upper crosstree yardarm
            walls.box((0.0, my, hull_h + 1.4), (3.4, 2.8, 2.6), "Plaster")
            walls.box((0.0, my, mast_top - 4.2), (6.2, 0.36, 0.36), "Plaster")
            # Twin angled derrick booms (forward starboard boom swung slightly outward as if unloading!)
            for sx in (-1.35, 1.35):
                out_x = sx * (2.65 if (mi == 0 and sx > 0 and dmg == 0) else 1.35)
                boom_end = (out_x, my + d_dir * 10.5, hull_h + (10.2 if dmg == 0 else 6.8))
                _beam(walls, (sx, my, hull_h + 2.6), boom_end, 0.30, "Plaster")
                # Topping lift stay cable from mast crosstree to derrick tip
                walls.style(kind=DARK_METAL)
                _beam(walls, (sx * 0.5, my, mast_top - 4.2), boom_end, 0.10, "Metal")
                walls.style(kind=OCHRE_PL)
            # Standing shroud stays to deck edge
            walls.style(kind=DARK_METAL)
            for sx in (-1.0, 1.0):
                _beam(walls, (0.0, my, mast_top - 4.2), (sx * hw * 0.88, my, hull_h + 0.6), 0.09, "Metal")

    if dmg > 0:
        _cut(walls, 0, sup_h2 + 2.2 if dmg == 1 else hull_h + 2.8, (0.09, -0.06))
        # Subtle list/heel around Y axis for Damaged (~5 deg) & Ruin (~11 deg), kept inside intact width!
        heel = math.radians(5.0 if dmg == 1 else 10.0)
        ch, sh = math.cos(heel), math.sin(heel)
        sink = 0.45 if dmg == 1 else 1.25
        for mb_part in (walls, deck):
            for v in mb_part.bm.verts:
                x0, z0 = v.co.x, v.co.z
                nx = x0 * ch - z0 * sh
                nz = max(0.0, x0 * sh + z0 * ch - sink)
                v.co.x = max(-hw * 0.99, min(hw * 0.99, nx))
                v.co.z = nz


# -- 8. Two-Tier Concrete Silo Battery with Steel Conveyor Truss (Prompts 156, 266) ----


@env_part("silo")
def silo(model, name, p, box):
    """Two-tier staggered concrete industrial silo battery (prompts 155, 156, 266):
    4 lower front weathered-concrete cylinders (~18.5 m) backed by 3 taller rear main
    cylinders (~23.2 m), crowned by an open dark-steel lattice conveyor truss headframe,
    angled tubular chutes down to the front tier & exterior steel access ladder."""
    r = rng(p.get("seed", 1568))
    dmg = p.get("damage", 0)
    model.group(name)
    walls = model.mb(f"{name}_Walls", parent=name)
    roof = model.mb(f"{name}_Roof", parent=name) if dmg < 2 else None

    hw, hl, H = box.hw, box.hl, box.height
    plinth_h = 1.5
    low_h = H * 0.66   # ~18.5 m front lower silo bank
    tall_h = H * 0.82  # ~23.0 m rear tall silo bank

    # Heavy weathered concrete foundation slab
    walls.style(kind=CONCRETE)
    walls.box((0.0, 0.0, plinth_h * 0.5), (box.width, box.length, plinth_h), "Stone")

    # 3 Rear tall main concrete cylinders along +X column
    rad_tall = min(hw * 0.48, hl / 3.05) * 0.96
    cx_tall = hw - rad_tall - 0.15
    tall_ys = (-rad_tall * 2.04, 0.0, rad_tall * 2.04)
    for iy, cy in enumerate(tall_ys):
        ch = tall_h
        if dmg == 1 and iy == 0:
            ch = tall_h * 0.68
        elif dmg == 2:
            ch = tall_h * r.uniform(0.30, 0.54)
        walls.style(kind=CONCRETE)
        walls.cylinder((cx_tall, cy, plinth_h), (cx_tall, cy, ch), rad_tall, rad_tall,
                       seg=14, mat="Stone", smooth=True)
        # Formwork ring & dark weathered rain collar near crown
        walls.style(kind=DARK_METAL)
        for zb in (ch * 0.36, ch * 0.72, ch - 0.45):
            if zb > plinth_h + 1.0:
                walls.cylinder((cx_tall, cy, zb), (cx_tall, cy, zb + 0.30),
                               rad_tall + 0.07, rad_tall + 0.07, seg=14, mat="Metal")

    # 4 Lower front concrete cylinders along -X column (compact staggered height matching ref_se.png!)
    rad_low = min(hw * 0.46, hl / 4.05) * 0.96
    cx_low = -hw + rad_low + 0.25
    low_ys = [(-1.5 + k) * (rad_low * 2.02) for k in range(4)]
    for iy, cy in enumerate(low_ys):
        ch = low_h
        if dmg == 1 and iy == 2:
            ch = low_h * 0.58
        elif dmg == 2:
            ch = low_h * r.uniform(0.24, 0.48)
        walls.style(kind=CONCRETE)
        walls.cylinder((cx_low, cy, plinth_h), (cx_low, cy, ch), rad_low, rad_low,
                       seg=12, mat="Stone", smooth=True)
        walls.style(kind=DARK_METAL)
        walls.cylinder((cx_low, cy, ch - 0.35), (cx_low, cy, ch),
                       rad_low + 0.06, rad_low + 0.06, seg=12, mat="Metal")
        # Circular loading hatch dome on intact front silo caps
        if dmg == 0 or (dmg == 1 and iy != 2):
            walls.cylinder((cx_low, cy, ch), (cx_low, cy, ch + 0.55), 1.15, 1.05, seg=8, mat="Metal")

    # Open dark-steel lattice conveyor headframe atop the tall tier + angled chutes to front silos!
    if dmg < 2:
        gal_z0 = tall_h
        gal_z1 = H - 0.45
        gal_w = rad_tall * 1.18
        gal_l = rad_tall * 5.6
        # Dark steel truss gallery frame reaching H
        roof.style(kind=DARK_METAL)
        for sx in (-1.0, 1.0):
            gx = cx_tall + sx * (gal_w * 0.5)
            roof.box((gx, 0.0, gal_z0 + 0.2), (0.28, gal_l, 0.36), "Metal")
            roof.box((gx, 0.0, gal_z1), (0.28, gal_l, 0.36), "Metal")
            _lattice(roof, [
                (gx, -gal_l * 0.5, gal_z0 + 0.2), (gx, gal_l * 0.5, gal_z0 + 0.2),
                (gx, gal_l * 0.5, gal_z1), (gx, -gal_l * 0.5, gal_z1),
            ], 6, 1, kind=0, dark=True)
        # Galvanized conveyor penthouse core & pitched cap reaching exact H
        roof.style(kind=GALV)
        roof.box((cx_tall, 0.0, 0.5 * (gal_z0 + gal_z1)), (gal_w * 0.78, gal_l * 0.92, gal_z1 - gal_z0), "Metal")
        roof.style(kind=SLATE)
        roof.box((cx_tall, 0.0, H - 0.22), (gal_w * 1.12, gal_l + 0.4, 0.44), "Roof")
        # Angled tubular steel conveyor chutes sloping down from tall headframe to front lower silos!
        roof.style(kind=DARK_METAL)
        for cy in (low_ys[0], low_ys[1], low_ys[2], low_ys[3]):
            _beam(roof, (cx_tall - gal_w * 0.45, max(-gal_l * 0.44, min(gal_l * 0.44, cy)), gal_z0 + 1.4),
                  (cx_low, cy, low_h + 0.45), 0.44, "Metal")
        # Front catwalk connecting the 4 lower silos + exterior steel cage ladder
        roof.box((cx_low, 0.0, low_h + 0.22), (1.1, rad_low * 6.8, 0.22), "Metal")
        roof.box((cx_tall + rad_tall + 0.18, 0.0, 0.5 * (plinth_h + tall_h)), (0.36, 0.65, tall_h - plinth_h), "Metal")

    if dmg > 0:
        deb = model.mb(f"{name}_Debris", parent=name)
        deb.style(kind=CONCRETE)
        for _ in range(7 if dmg == 1 else 14):
            deb.blob((r.uniform(-hw * 0.72, hw * 0.72), r.uniform(-hl * 0.72, hl * 0.72), 0.0),
                     (r.uniform(0.9, 1.8), r.uniform(0.9, 1.8), r.uniform(0.6, 1.6)),
                     "Stone", seg=6, rings=2, rng=r, rough=0.32, flat_bottom=0.0, smooth=False)


# -- 9. Riveted Cylindrical Industrial Storage Tank (Prompts 156, 266) -----------------


@env_part("tank_storage")
def tank_storage(model, name, p, box):
    """Riveted pale-silver/steel cylindrical industrial fuel/oil storage tank
    (prompts 155, 156, 266): low concrete bund ring, horizontal riveted plate
    seams, shallow conical steel roof with 8 radial structural ribs, central
    breather vent dome, perimeter safety railing, angled exterior steel stair
    flight & inlet pipe flange. Scales cleanly for Intact, Small & Tall sizes."""
    r = rng(p.get("seed", 1569))
    dmg = p.get("damage", 0)
    model.group(name)
    walls = model.mb(f"{name}_Walls", parent=name)

    rad = min(box.hw, box.hl)
    tank_r = rad * 0.84
    H = box.height
    bund_h = 0.85
    wall_h = H * 0.80
    roof_peak = H - 0.65

    # Low concrete containment bund ring around tank base
    walls.style(kind=CONCRETE)
    walls.cylinder((0.0, 0.0, 0.0), (0.0, 0.0, bund_h), rad, rad * 0.98, seg=18, mat="Stone")

    if dmg == 2:
        # Burnt collapsed steel tank shell inside bund ring
        walls.style(kind=DARK_METAL)
        walls.cylinder((0.0, 0.0, bund_h), (0.0, 0.0, 2.8), tank_r, tank_r * 0.92, seg=14, mat="Metal")
        deb = model.mb(f"{name}_Debris", parent=name)
        deb.style(kind=DARK_METAL)
        for _ in range(7):
            ang = r.uniform(0.0, 2.0 * math.pi)
            d = r.uniform(0.4, tank_r * 0.68)
            deb.blob((math.cos(ang) * d, math.sin(ang) * d, bund_h * 0.5),
                     (r.uniform(0.7, 1.4), r.uniform(0.7, 1.4), r.uniform(0.5, 1.2)),
                     "Metal", seg=6, rings=2, rng=r, rough=0.35, flat_bottom=0.0, smooth=False)
        return

    # Main pale-silver/off-white riveted steel drum
    walls.style(kind=2 if dmg == 0 else 0)  # Paint off-white (intact) / grey (damaged)
    walls.cylinder((0.0, 0.0, bund_h), (0.0, 0.0, wall_h), tank_r, tank_r, seg=20, mat="Paint", smooth=True)
    # Horizontal riveted steel course bands + subtle rust base ring
    walls.style(kind=RUST)
    walls.cylinder((0.0, 0.0, bund_h), (0.0, 0.0, bund_h + 0.35), tank_r + 0.06, tank_r + 0.06, seg=20, mat="Metal")
    walls.style(kind=DARK_METAL)
    for f in (0.28, 0.54, 0.78, 0.98):
        zb = bund_h + (wall_h - bund_h) * f
        walls.cylinder((0.0, 0.0, zb - 0.08), (0.0, 0.0, zb + 0.08), tank_r + 0.06, tank_r + 0.06, seg=20, mat="Metal")

    # Shallow conical galvanized roof + 8 crisp radial ribs + central vent dome reaching exact H!
    walls.style(kind=GALV)
    walls.cylinder((0.0, 0.0, wall_h), (0.0, 0.0, roof_peak), tank_r + 0.16, 0.65, seg=20, mat="Metal", smooth=True)
    walls.style(kind=DARK_METAL)
    for k in range(8):
        ang = 2.0 * math.pi * k / 8.0
        ca, sa = math.cos(ang), math.sin(ang)
        _beam(walls, (ca * (tank_r + 0.10), sa * (tank_r + 0.10), wall_h + 0.06),
              (ca * 0.65, sa * 0.65, roof_peak + 0.04), 0.15, "Metal")
    # Central top vent breather dome reaching exact H
    walls.cylinder((0.0, 0.0, roof_peak - 0.10), (0.0, 0.0, H - 0.15), 0.78, 0.72, seg=10, mat="Metal")
    walls.cylinder((0.0, 0.0, H - 0.18), (0.0, 0.0, H), 0.92, 0.65, seg=10, mat="Metal")
    # Roof perimeter handrail (ring + stanchions)
    if dmg == 0:
        rail_r = tank_r - 0.15
        for k in range(12):
            a0 = 2.0 * math.pi * k / 12.0
            a1 = 2.0 * math.pi * (k + 1) / 12.0
            p0 = (math.cos(a0) * rail_r, math.sin(a0) * rail_r, wall_h + 0.95)
            p1 = (math.cos(a1) * rail_r, math.sin(a1) * rail_r, wall_h + 0.95)
            _beam(walls, p0, p1, 0.08, "Metal")
            walls.box((p0[0], p0[1], wall_h + 0.48), (0.08, 0.08, 0.96), "Metal")
    # Exterior curving/angled steel stair flight wrapping up the tank wall + inlet pipe flange
    stair_r = tank_r + 0.42
    for s_i in range(4):
        a0 = -0.35 + s_i * 0.34
        a1 = a0 + 0.34
        z0 = bund_h + (wall_h - bund_h) * (s_i / 4.0)
        z1 = bund_h + (wall_h - bund_h) * ((s_i + 1) / 4.0)
        _beam(walls, (math.cos(a0) * stair_r, math.sin(a0) * stair_r, z0),
              (math.cos(a1) * stair_r, math.sin(a1) * stair_r, z1), 0.32, "Metal")
    # Ground-level horizontal inlet pipe stub & valve box
    walls.style(kind=RUST)
    walls.cylinder((-tank_r - 0.05, 0.0, bund_h + 0.55), (-rad + 0.15, 0.0, bund_h + 0.55),
                   0.30, 0.30, seg=8, mat="Metal")
    if dmg == 1:
        _cut(walls, 0, wall_h * 0.88, (0.14, -0.08))


# -- 10. Static Railway Freight Wagons & Locomotive (Prompt 155/156/253) ---------------


def _extrude_y(mb, profile_xz, y0, y1, mat, smooth=False):
    """Extrude a 2D (x, z) cross-section profile along Y from y0 to y1."""
    back = mb.verts([(x, y0, z) for x, z in profile_xz])
    front = mb.verts([(x, y1, z) for x, z in profile_xz])
    n = len(profile_xz)
    faces = [mb.face(back, mat, False), mb.face(list(reversed(front)), mat, False)]
    for i in range(n):
        j = (i + 1) % n
        faces.append(mb.face([back[i], back[j], front[j], front[i]], mat, smooth))
    return mb._shell(faces, 0.0)


def _wagon_chassis(mb, width, length, deck_z, wheel_mat="Metal", wheel_kind=DARK_METAL,
                   axles=(-0.32, 0.32), wheel_r=0.48):
    """Standard-gauge (1435 mm -> +/-0.72 m) railway underframe, wheels, axle boxes & 4 buffers."""
    hl = length * 0.5
    body_l = length - 1.04
    # Main longitudinal steel chassis frame + cross sills
    mb.style(kind=DARK_METAL)
    mb.box((0.0, 0.0, deck_z - 0.16), (width * 0.84, body_l, 0.28), "Metal")
    for sx in (-1.0, 1.0):
        mb.box((sx * (width * 0.44), 0.0, deck_z - 0.24), (0.14, body_l, 0.32), "Metal")
    # Buffer beams at both ends
    for sy in (-1.0, 1.0):
        mb.box((0.0, sy * (body_l * 0.5 + 0.06), deck_z - 0.14), (width * 0.90, 0.14, 0.36), "Metal")
    # Wheels on exact standard gauge (+/-0.72 m) touching z = 0
    mb.style(kind=wheel_kind)
    for ay in axles:
        wy = ay * body_l
        for sx in (-1.0, 1.0):
            mb.cylinder((sx * 0.65, wy, wheel_r), (sx * 0.80, wy, wheel_r),
                        wheel_r, wheel_r, seg=8, mat=wheel_mat)
        # Axle bar
        mb.style(kind=DARK_METAL)
        mb.cylinder((-0.72, wy, wheel_r), (0.72, wy, wheel_r), 0.10, 0.10, seg=6, mat="Metal")
        mb.style(kind=wheel_kind)
    # 4 End buffers (spanning full box.length)
    mb.style(kind=DARK_METAL)
    for sy in (-1.0, 1.0):
        for sx in (-0.86, 0.86):
            mb.cylinder((sx, sy * (body_l * 0.5 + 0.10), deck_z - 0.10),
                        (sx, sy * (hl - 0.08), deck_z - 0.10), 0.12, 0.10, seg=6, mat="Metal")
            mb.box((sx, sy * (hl - 0.04), deck_z - 0.10), (0.34, 0.08, 0.30), "Metal")
    return body_l


@env_part("freight_wagon")
def freight_wagon(model, name, p, box):
    """Static WW2 European railway freight wagon (prompts 155, 156, 253):
    `kind` = 'box' (oxblood-red G-Wagen boxcar with curved roof & bracing),
             'box_yellow' (ochre-yellow boxcar matching fabrikstadt.webp trains),
             'hopper' (ribbed steel open coal gondola with heaped coal load),
             'flat' (weathered timber flatcar with crates, logs & tarped cargo)."""
    r = rng(p.get("seed", 1570))
    dmg = p.get("damage", 0)
    kind = p.get("kind", "box")
    model.group(name)
    walls = model.mb(f"{name}_Walls", parent=name)

    hw, hl, H = box.hw, box.hl, box.height
    deck_z = 1.16
    body_l = _wagon_chassis(walls, box.width, box.length, deck_z)

    if dmg == 2:
        # Burnt/twisted steel frame wreck staying inside intact footprint
        walls.style(kind=RUST)
        walls.oriented_box((0.0, 0.0, deck_z + 0.42), (0.04, 0.999, 0.03), (0.999, -0.04, 0.0),
                           (body_l * 0.86, box.width * 0.76, 0.82), "Metal")
        walls.style(kind=DARK_METAL)
        for ry in (-body_l * 0.30, 0.0, body_l * 0.30):
            walls.box((0.0, ry, deck_z + 0.75), (box.width * 0.84, 0.18, 0.72), "Metal")
        return

    if kind in ("box", "box_yellow"):
        body_top = H - 0.56
        body_h = body_top - deck_z
        body_w = box.width - 0.18  # leaves room for overhanging eaves & sliding door
        # Main wooden boxcar body: Paint kind=3 (oxblood-red) or Plaster kind=3 + surface yellow (ochre-yellow)
        if kind == "box_yellow" and dmg == 0:
            walls.style(kind=OCHRE_PL)
            body_mat = "Plaster"
        elif dmg == 0:
            walls.style(kind=3)  # Paint kind 3: warm oxblood/rust brown
            body_mat = "Paint"
        else:
            walls.style(kind=2)  # Wood kind 2: dark weathered/charred plank
            body_mat = "Wood"
        walls.box((0.0, 0.0, deck_z + body_h * 0.5), (body_w, body_l - 0.16, body_h), body_mat)

        # Exterior vertical frame stanchions & horizontal belt rail along both sides
        walls.style(kind=DARK_METAL)
        for sx in (-1.0, 1.0):
            x_rib = sx * (body_w * 0.5 + 0.03)
            for ry in (-0.46, -0.28, -0.13, 0.13, 0.28, 0.46):
                walls.box((x_rib, ry * (body_l - 0.16), deck_z + body_h * 0.5), (0.07, 0.11, body_h), "Metal")
            # Sliding freight door panel + top/bottom guide rails
            door_x = sx * (body_w * 0.5 + 0.05)
            walls.box((door_x, 0.0, body_top - 0.08), (0.09, 3.6, 0.10), "Metal")
            walls.box((door_x, 0.0, deck_z + 0.06), (0.09, 3.6, 0.10), "Metal")
            if dmg == 0:
                walls.style(kind=OCHRE_PL if kind == "box_yellow" else 3)
                walls.box((sx * (body_w * 0.5 + 0.04), 0.0, deck_z + body_h * 0.5),
                          (0.08, 2.1, body_h - 0.22), body_mat)
                walls.style(kind=DARK_METAL)
            else:
                # Blown-ajar skewed sliding door on damaged boxcar
                walls.oriented_box((sx * (body_w * 0.5 + 0.08), 0.65, deck_z + body_h * 0.46),
                                   (0.08, 0.99, 0.10), (0.99, -0.08, 0.0),
                                   (2.0, 0.09, body_h - 0.30), "Metal")
            # Upper end ventilation louvres
            for vy in (-0.37, 0.37):
                walls.box((x_rib, vy * (body_l - 0.16), body_top - 0.42), (0.07, 0.92, 0.38), "Metal")

        # True 5-segment curved arched roof (Roof SLATE), overhanging body & ends
        roof_y0 = -(body_l * 0.5 + 0.16)
        roof_y1 = body_l * 0.5 + 0.16
        roof_hw = hw
        arch_pts = []
        segs = 6
        for i in range(segs + 1):
            t = -1.0 + 2.0 * i / segs
            rx = t * roof_hw
            rz = body_top + (H - body_top) * (1.0 - t * t * 0.92)
            arch_pts.append((rx, rz))
        # Build arched roof lofted along Y (upper & lower profile for crisp thickness)
        prof_top = [(x, z) for (x, z) in arch_pts]
        prof_bot = [(x * 0.98, z - 0.14) for (x, z) in reversed(arch_pts)]
        walls.style(kind=SLATE)
        if dmg == 0:
            _extrude_y(walls, prof_top + prof_bot, roof_y0, roof_y1, "Roof")
        else:
            # Damaged: roof intact at ends, blasted open in the middle bay
            _extrude_y(walls, prof_top + prof_bot, roof_y0, -1.1, "Roof")
            _extrude_y(walls, prof_top + prof_bot, 1.3, roof_y1, "Roof")
            walls.style(kind=3)
            walls.box((0.0, 0.1, body_top - 0.2), (body_w * 0.78, 2.2, 0.2), "Wood")

    elif kind == "hopper":
        wall_t = 0.20
        body_h = H - deck_z - 0.18
        cab_end = body_l * 0.5 - 0.75  # leaves 0.75 m brake platform at -Y end
        hop_y0 = -cab_end
        hop_y1 = body_l * 0.5
        hop_l = hop_y1 - hop_y0
        hop_cy = 0.5 * (hop_y0 + hop_y1)
        walls.style(kind=RUST if dmg == 0 else DARK_METAL)
        # Open-top steel gondola walls
        for sx in (-1.0, 1.0):
            walls.box((sx * (hw - wall_t * 0.5), hop_cy, deck_z + body_h * 0.5), (wall_t, hop_l, body_h), "Metal")
        for ey in (hop_y0 + wall_t * 0.5, hop_y1 - wall_t * 0.5):
            walls.box((0.0, ey, deck_z + body_h * 0.5), (box.width, wall_t, body_h), "Metal")
        # Exterior vertical side-stiffener ribs & top rim angle iron
        walls.style(kind=DARK_METAL)
        for sx in (-1.0, 1.0):
            walls.box((sx * (hw - 0.08), hop_cy, deck_z + body_h + 0.04), (0.24, hop_l + 0.04, 0.10), "Metal")
            for k in range(6):
                ry = hop_y0 + 0.45 + k * (hop_l - 0.9) / 5.0
                walls.box((sx * (hw + 0.01), ry, deck_z + body_h * 0.5), (0.10, 0.12, body_h), "Metal")
        # Brake platform railing at -Y end
        walls.box((0.0, -body_l * 0.5 + 0.06, deck_z + 0.65), (box.width * 0.82, 0.08, 0.95), "Metal")
        # Sculpted dark coal mound peaking up to H
        walls.style(kind=3)  # Wood charred: deep coal black
        coal_w = box.width - 0.44
        coal_top = H if dmg == 0 else deck_z + body_h * 0.55
        coal_prof = [
            (-coal_w * 0.5, deck_z + 0.25),
            (-coal_w * 0.46, deck_z + body_h * 0.86),
            (-coal_w * 0.18, coal_top),
            (coal_w * 0.18, coal_top - 0.05),
            (coal_w * 0.46, deck_z + body_h * 0.84),
            (coal_w * 0.5, deck_z + 0.25),
        ]
        _extrude_y(walls, coal_prof, hop_y0 + 0.28, hop_y1 - 0.28, "Wood")

    else:  # flatcar with crates, stacked logs & strapped tarpaulin bundle
        walls.style(kind=0)
        walls.box((0.0, 0.0, deck_z + 0.12), (box.width, body_l, 0.24), "Wood")
        # Low drop-sides & steel side stakes
        walls.style(kind=2)
        for sx in (-1.0, 1.0):
            walls.box((sx * (hw - 0.06), 0.0, deck_z + 0.36), (0.10, body_l - 0.12, 0.28), "Wood")
        stake_h = max(0.7, H - deck_z - 0.20)
        walls.style(kind=DARK_METAL)
        for sx in (-1.0, 1.0):
            for sy in (-0.42, -0.21, 0.0, 0.21, 0.42):
                walls.box((sx * (hw - 0.06), sy * body_l, deck_z + 0.12 + stake_h * 0.5),
                          (0.11, 0.11, stake_h), "Metal")
        # Cargo: stacked timber logs (-Y), wooden supply crates (mid), tarpaulin bundle (+Y)
        load_z = deck_z + 0.24
        load_h = H - load_z
        walls.style(kind=0)
        for lx, lz in ((-0.52, 0.24), (0.0, 0.24), (0.52, 0.24), (-0.26, 0.68), (0.26, 0.68)):
            walls.cylinder((lx, -body_l * 0.44, load_z + lz),
                           (lx, -body_l * 0.04, load_z + lz), 0.23, 0.22, seg=7, mat="Bark")
        walls.style(kind=1)
        walls.box((-0.45, body_l * 0.10, load_z + load_h * 0.45), (1.15, 1.45, load_h * 0.90), "Wood")
        walls.box((0.55, body_l * 0.12, load_z + load_h * 0.34), (0.95, 1.25, load_h * 0.68), "Wood")
        walls.style(kind=0)
        walls.box((0.0, body_l * 0.34, load_z + load_h * 0.50), (box.width * 0.78, 2.65, load_h), "Canvas")
        if dmg == 1:
            walls.style(kind=3)
            walls.box((0.0, 0.0, load_z + 0.3), (box.width * 0.6, 2.0, 0.4), "Wood")

    if dmg == 1 and kind != "box":
        _cut(walls, 0, H * 0.80, (0.08, 0.12))


# -- 10b. Railway Tank Car (Kesselwagen, Prompt 253) -----------------------------------


@env_part("wagon_tank")
def wagon_tank(model, name, p, box):
    """European cylindrical steel railway fuel/chemical tank car (prompt 253):
    standard-gauge chassis, saddle cradles, horizontal cylindrical tank with
    domed ends, top expansion manway dome, catwalk, side ladder & brake platform."""
    _ = p.get("seed", 2531)
    dmg = p.get("damage", 0)
    model.group(name)
    walls = model.mb(f"{name}_Walls", parent=name)

    hw, hl, H = box.hw, box.hl, box.height
    deck_z = 1.15
    body_l = _wagon_chassis(walls, box.width, box.length, deck_z)

    if dmg == 2:
        # Blown-out blackened tank cylinder & twisted steel chassis
        walls.style(kind=DARK_METAL)
        walls.cylinder((0.0, -body_l * 0.38, deck_z + 0.62), (0.0, body_l * 0.38, deck_z + 0.55),
                       0.85, 0.78, seg=10, mat="Metal")
        walls.style(kind=RUST)
        walls.oriented_box((0.0, 0.2, deck_z + 0.75), (0.12, 0.99, 0.06), (0.99, -0.12, 0.0),
                           (body_l * 0.55, 1.8, 0.85), "Metal")
        return

    tank_r = min(hw * 0.84, (H - deck_z - 0.65) * 0.52)
    tank_cz = deck_z + 0.28 + tank_r
    tank_l = body_l - 1.35
    tank_cy = 0.28  # slight +Y shift leaving brake platform at -Y

    # Twin timber/steel cradle saddles supporting the boiler
    walls.style(kind=DARK_METAL)
    for sy in (-tank_l * 0.32, tank_l * 0.32):
        walls.box((0.0, tank_cy + sy, deck_z + 0.36), (tank_r * 1.65, 0.55, 0.72), "Metal")

    # Main horizontal cylindrical steel tank (smooth STEEL intact, DARK_METAL damaged)
    walls.style(kind=STEEL if dmg == 0 else DARK_METAL)
    y0, y1 = tank_cy - tank_l * 0.44, tank_cy + tank_l * 0.44
    walls.cylinder((0.0, y0, tank_cz), (0.0, y1, tank_cz), tank_r, tank_r, seg=14, mat="Metal", smooth=True)
    # Tapered domed end caps
    walls.cylinder((0.0, y0 - 0.42, tank_cz), (0.0, y0, tank_cz), tank_r * 0.58, tank_r, seg=14, mat="Metal", smooth=True)
    walls.cylinder((0.0, y1, tank_cz), (0.0, y1 + 0.42, tank_cz), tank_r, tank_r * 0.58, seg=14, mat="Metal", smooth=True)

    # Three dark iron mounting bands around tank
    walls.style(kind=DARK_METAL)
    for by in (tank_cy - tank_l * 0.32, tank_cy, tank_cy + tank_l * 0.32):
        walls.cylinder((0.0, by - 0.07, tank_cz), (0.0, by + 0.07, tank_cz),
                       tank_r + 0.04, tank_r + 0.04, seg=14, mat="Metal")

    # Top expansion dome reaching H + catwalk + side steel ladder + end brake railing
    dome_r = 0.58
    dome_top = H if dmg == 0 else H - 0.22
    walls.style(kind=STEEL if dmg == 0 else RUST)
    walls.cylinder((0.0, tank_cy, tank_cz + tank_r - 0.22), (0.0, tank_cy, dome_top),
                   dome_r, dome_r * 0.94, seg=10, mat="Metal", smooth=True)
    # Catwalk alongside dome & side ladder
    walls.style(kind=DARK_METAL)
    walls.box((0.0, tank_cy, tank_cz + tank_r + 0.08), (1.15, tank_l * 0.62, 0.08), "Metal")
    for sx in (-1.0, 1.0):
        walls.box((sx * (tank_r + 0.08), tank_cy, (deck_z + tank_cz + tank_r) * 0.5),
                  (0.08, 0.45, tank_cz + tank_r - deck_z), "Metal")
    # Brake platform guard rail at -Y end
    walls.box((0.0, -body_l * 0.5 + 0.08, deck_z + 0.68), (box.width * 0.82, 0.08, 1.0), "Metal")
    if dmg == 1:
        _cut(walls, 0, H * 0.85, (0.12, -0.09))


# -- 10c. European Steam Shunting / Freight Locomotive with Tender (Prompt 253) --------


@env_part("locomotive")
def locomotive(model, name, p, box):
    """Static WW2 European steam freight/shunting locomotive + 3-axle coal tender
    (prompt 253): iconic crimson-red chassis & coupled driving wheels, dark-iron
    cylindrical boiler with flared smokestack & steam/sand domes, enclosed cab
    and coupled coal tender. Oriented facing +Y."""
    _ = p.get("seed", 2532)
    dmg = p.get("damage", 0)
    model.group(name)
    walls = model.mb(f"{name}_Walls", parent=name)

    hw, hl, H = box.hw, box.hl, box.height
    loco_y0, loco_y1 = -1.35, hl - 0.52
    tend_y0, tend_y1 = -hl + 0.52, -1.75
    loco_l = loco_y1 - loco_y0
    tend_l = tend_y1 - tend_y0
    loco_cy = 0.5 * (loco_y0 + loco_y1)
    tend_cy = 0.5 * (tend_y0 + tend_y1)
    deck_z = 1.25

    # Red steel locomotive & tender frames + buffer beams (Paint kind 1 = classic DRG red)
    frame_mat = "Paint" if dmg == 0 else "Metal"
    frame_kind = 1 if dmg == 0 else RUST
    walls.style(kind=frame_kind)
    walls.box((0.0, loco_cy, deck_z - 0.22), (box.width * 0.80, loco_l, 0.44), frame_mat)
    walls.box((0.0, tend_cy, deck_z - 0.20), (box.width * 0.82, tend_l, 0.36), frame_mat)
    # Front & rear buffer beams + 4 iron buffers spanning full length (-hl .. +hl)
    walls.box((0.0, loco_y1 + 0.06, deck_z - 0.16), (box.width * 0.94, 0.16, 0.44), frame_mat)
    walls.box((0.0, tend_y0 - 0.06, deck_z - 0.16), (box.width * 0.92, 0.16, 0.40), frame_mat)
    walls.style(kind=DARK_METAL)
    for sy, by in ((1.0, loco_y1 + 0.12), (-1.0, tend_y0 - 0.12)):
        for sx in (-0.88, 0.88):
            walls.cylinder((sx, by, deck_z - 0.14), (sx, sy * (hl - 0.08), deck_z - 0.14),
                           0.12, 0.10, seg=6, mat="Metal")
            walls.box((sx, sy * (hl - 0.04), deck_z - 0.14), (0.34, 0.08, 0.32), "Metal")
    # Coupling bar between engine & tender
    walls.box((0.0, -1.55, deck_z - 0.18), (0.45, 0.65, 0.24), "Metal")

    # 4 pairs of coupled red driving wheels (loco) + 3 pairs of tender wheels at +/-0.72 m
    drv_r = 0.64
    walls.style(kind=frame_kind)
    for ky in (0.65, 2.25, 3.85, 5.45):
        for sx in (-1.0, 1.0):
            walls.cylinder((sx * 0.64, ky, drv_r), (sx * 0.80, ky, drv_r), drv_r, drv_r, seg=12, mat=frame_mat)
    # Side connecting rods + steam cylinders at front
    walls.style(kind=STEEL)
    for sx in (-1.0, 1.0):
        walls.box((sx * 0.92, 3.15, drv_r), (0.10, 5.2, 0.14), "Metal")
        walls.style(kind=DARK_METAL)
        walls.cylinder((sx * 1.12, 6.20, drv_r + 0.05), (sx * 1.12, 7.35, drv_r + 0.05),
                       0.34, 0.34, seg=8, mat="Metal")
        walls.style(kind=STEEL)
    # Tender wheels (3 axles, r = 0.48 m)
    walls.style(kind=frame_kind)
    for ty in (tend_y0 + 1.05, tend_cy, tend_y1 - 1.05):
        for sx in (-1.0, 1.0):
            walls.cylinder((sx * 0.64, ty, 0.48), (sx * 0.80, ty, 0.48), 0.48, 0.48, seg=8, mat=frame_mat)

    if dmg == 2:
        # Derailment / burnt-out locomotive shell wreck
        walls.style(kind=DARK_METAL)
        walls.cylinder((0.0, 0.2, deck_z + 0.85), (0.0, 6.6, deck_z + 0.72), 0.88, 0.80, seg=10, mat="Metal")
        walls.style(kind=RUST)
        walls.box((0.0, tend_cy, deck_z + 0.55), (box.width * 0.84, tend_l * 0.88, 0.95), "Metal")
        return

    # Side running boards + splashers
    walls.style(kind=DARK_METAL)
    walls.box((0.0, loco_cy + 0.2, deck_z + 0.08), (box.width * 0.94, loco_l - 0.15, 0.12), "Metal")
    # Horizontal cylindrical iron boiler + front smokebox
    boiler_r = 0.96
    boiler_cz = deck_z + 0.18 + boiler_r
    boiler_y0, boiler_y1 = 0.95, loco_y1 - 0.55
    walls.cylinder((0.0, boiler_y0, boiler_cz), (0.0, boiler_y1, boiler_cz),
                   boiler_r, boiler_r, seg=14, mat="Metal", smooth=True)
    # Front smokebox door + headlamps
    walls.cylinder((0.0, boiler_y1, boiler_cz), (0.0, boiler_y1 + 0.24, boiler_cz),
                   boiler_r * 0.78, boiler_r * 0.52, seg=12, mat="Metal")
    for sx in (-0.95, 0.95):
        walls.box((sx, loco_y1 - 0.15, deck_z + 0.32), (0.28, 0.28, 0.34), "Metal")
    # Tall flared smokestack (reaching H = 4.30 m!), steam dome & sand dome along boiler top
    stack_y = boiler_y1 - 0.85
    walls.cylinder((0.0, stack_y, boiler_cz + boiler_r - 0.18), (0.0, stack_y, H - 0.12),
                   0.28, 0.24, seg=10, mat="Metal")
    walls.cylinder((0.0, stack_y, H - 0.16), (0.0, stack_y, H), 0.26, 0.36, seg=10, mat="Metal")
    # Steam dome & sand dome
    walls.cylinder((0.0, 4.35, boiler_cz + boiler_r - 0.15), (0.0, 4.35, boiler_cz + boiler_r + 0.72),
                   0.42, 0.36, seg=10, mat="Metal", smooth=True)
    walls.cylinder((0.0, 2.75, boiler_cz + boiler_r - 0.15), (0.0, 2.75, boiler_cz + boiler_r + 0.62),
                   0.40, 0.34, seg=10, mat="Metal", smooth=True)

    # Enclosed engineer's cab (loco_y0 .. boiler_y0) with arched roof & side windows
    cab_y0, cab_y1 = loco_y0 + 0.05, boiler_y0 + 0.15
    cab_cy = 0.5 * (cab_y0 + cab_y1)
    cab_l = cab_y1 - cab_y0
    cab_h = H - 0.42 - deck_z
    walls.style(kind=DARK_METAL)
    walls.box((0.0, cab_cy, deck_z + cab_h * 0.5), (box.width * 0.94, cab_l, cab_h), "Metal")
    # Arched cab roof
    walls.style(kind=SLATE)
    walls.box((0.0, cab_cy, H - 0.32), (box.width, cab_l + 0.35, 0.22), "Roof")
    walls.box((0.0, cab_cy, H - 0.16), (box.width * 0.72, cab_l + 0.30, 0.18), "Roof")
    # Side cab windows (Glass slot)
    if dmg == 0:
        walls.style(kind=0)
        for sx in (-1.0, 1.0):
            walls.box((sx * (box.width * 0.47 + 0.02), cab_cy, deck_z + cab_h * 0.68),
                      (0.06, cab_l * 0.62, 0.78), "Glass")

    # Coupled 3-axle Coal Tender body + flared coping + heaped black coal mound
    tend_h = 1.85
    walls.style(kind=DARK_METAL)
    walls.box((0.0, tend_cy, deck_z + tend_h * 0.5), (box.width * 0.90, tend_l - 0.12, tend_h), "Metal")
    walls.box((0.0, tend_cy, deck_z + tend_h + 0.08), (box.width * 0.96, tend_l, 0.16), "Metal")
    # Heaped coal mound in tender
    walls.style(kind=3)
    coal_prof = [
        (-box.width * 0.40, deck_z + tend_h - 0.1),
        (-box.width * 0.22, deck_z + tend_h + 0.58),
        (box.width * 0.22, deck_z + tend_h + 0.54),
        (box.width * 0.40, deck_z + tend_h - 0.1),
    ]
    _extrude_y(walls, coal_prof, tend_y0 + 0.45, tend_y1 - 0.25, "Wood")

    if dmg == 1:
        _cut(walls, 0, H * 0.84, (0.10, -0.08))


# -- 11. Medium Red-Brick Factory Chimney (52 m) ---------------------------------------


@env_part("chimney_brick")
def chimney_brick(model, name, p, box):
    """Medium tapering round red-brick factory chimney (prompts 155, 156, 258):
    heavy square brick plinth with blind recessed arch panels & sandstone cornice,
    tapering round brick shaft bound by dark iron tension hoops, soot-blackened
    upper neck, corbelled crown & Debris fall band."""
    from .city_landmarks import _band

    r = rng(p.get("seed", 1573))
    dmg = p.get("damage", 0)
    model.group(name)
    if p.get("debris", False):
        _band(model, name, box, r, "Stone", BRICK, 7, 0.0, round_shaft=True)
        return
    mb = model.mb(f"{name}_Walls", parent=name)
    H = box.height
    S = min(box.hw, box.hl)
    base_top = min(7.4, H * 0.145)
    r0, r1 = S * 0.78, S * 0.44
    mb.style(kind=BRICK)
    mb.box((0.0, 0.0, 0.55), (2 * S, 2 * S, 1.1), "Stone")
    mb.box((0.0, 0.0, base_top * 0.5), (2 * S - 0.55, 2 * S - 0.55, base_top), "Stone")
    # Dark blind arch / flue recess panels on the 4 square base faces
    mb.style(kind=0)
    bw = S - 0.27
    for dn in ((1, 0), (-1, 0), (0, 1), (0, -1)):
        mb.box((dn[0] * (bw + 0.03), dn[1] * (bw + 0.03), base_top * 0.46),
               (0.10 if dn[0] else S * 0.82, 0.10 if dn[1] else S * 0.82, base_top * 0.62), "Stone")
    mb.style(kind=ASHLAR)
    mb.box((0.0, 0.0, base_top + 0.28), (2 * S - 0.08, 2 * S - 0.08, 0.56), "Stone")
    mb.style(kind=BRICK)
    crown = H - 2.6

    def rad(z):
        return r0 + (r1 - r0) * (z - base_top) / max(1.0, crown - base_top)

    mb.cylinder((0.0, 0.0, base_top + 0.55), (0.0, 0.0, crown), rad(base_top + 0.55), r1,
                seg=18, mat="Stone", cap0=False, cap1=False, smooth=True)
    # Dark wrought-iron tension hoops banding the shaft
    mb.style(kind=DARK_METAL)
    for zb in range(int(base_top) + 9, int(crown) - 3, 10):
        mb.cylinder((0.0, 0.0, zb), (0.0, 0.0, zb + 0.45), rad(zb) + 0.11, rad(zb + 0.45) + 0.11,
                    seg=18, mat="Metal", smooth=True)
    # Soot-blackened upper collar leading into corbelled brick crown (dark wrought iron/soot)
    soot_z = crown - min(6.0, (crown - base_top) * 0.14)
    mb.style(kind=DARK_METAL)
    mb.cylinder((0.0, 0.0, soot_z), (0.0, 0.0, crown), rad(soot_z) + 0.05, r1 + 0.05,
                seg=18, mat="Metal", cap0=False, cap1=False, smooth=True)
    mb.style(kind=BRICK)
    mb.cylinder((0.0, 0.0, crown), (0.0, 0.0, crown + 0.95), r1, r1 + 0.38, seg=18, mat="Stone", cap0=False, cap1=False)
    mb.cylinder((0.0, 0.0, crown + 0.95), (0.0, 0.0, H), r1 + 0.38, r1 + 0.34, seg=18, mat="Stone", cap0=False, cap1=False)
    # Soot-black interior & dark iron crown collar
    mb.style(kind=3)
    mb.cylinder((0.0, 0.0, H - 1.5), (0.0, 0.0, H - 0.02), r1 + 0.05, r1 + 0.05, seg=18, mat="Wood", cap0=True, cap1=False)
    mb.style(kind=DARK_METAL)
    mb.cylinder((0.0, 0.0, H - 0.32), (0.0, 0.0, H), r1 + 0.45, r1 + 0.45, seg=18, mat="Metal", cap0=False, cap1=True)
    if dmg > 0:
        _cut(mb, 0, H * (0.64 if dmg == 1 else 0.24), (0.14, -0.09))
        deb = model.mb(f"{name}_Debris", parent=name)
        deb.style(kind=BRICK)
        for _ in range(4 if dmg == 1 else 7):
            ang = r.uniform(0.0, 2.0 * math.pi)
            d = r.uniform(0.2, S * 0.55)
            deb.blob((math.cos(ang) * d, math.sin(ang) * d, 0.0),
                     (r.uniform(0.7, 1.3), r.uniform(0.7, 1.3), r.uniform(0.5, 1.2)),
                     "Stone", seg=6, rings=2, rng=r, rough=0.3, flat_bottom=0.0, smooth=False)


# -- 12. Standard-Gauge Railway Track, Crossings, Buffers & Switches (156, 253) --------


@env_part("rail_track")
def rail_track(model, name, p, box):
    """Modular European standard-gauge (1435 mm) railway track system (prompts 156, 253):
    `kind`: 'straight' (trapezoidal cinder ballast, creosote sleepers, two-tier steel rails),
            'crossing' (flush paved stone/timber level crossing for roads),
            'buffer' (heavy riveted steel buffer stop at stub track ends),
            'switch_l' / 'switch_r' (turnout frog & diverging rails)."""
    _ = p.get("seed", 1560)
    kind = p.get("kind", "straight")
    mb = model.mb(name)
    hw, hl, H = box.hw, box.hl, box.height

    if kind == "buffer":
        ballast_h = 0.09
        tie_h = 0.06
        rail_z = ballast_h + tie_h + 0.045
        # Sloped trapezoidal ballast bed (full width x length, z = 0..0.09)
        mb.style(kind=2)  # Ground kind 2: dark cinder/gravel ballast
        _extrude_y(mb, [(-hw, 0.0), (hw, 0.0), (hw * 0.80, ballast_h), (-hw * 0.80, ballast_h)],
                   -hl, hl, "Ground")
        # 4 sleepers
        mb.style(kind=3)
        for i in range(4):
            ty = -hl + (i + 0.5) * (box.length / 4.0)
            mb.box((0.0, ty, ballast_h + tie_h * 0.5), (min(box.width * 0.86, 2.40), 0.22, tie_h), "Wood")
        # Stub rails running from -hl up into buffer stop
        mb.style(kind=GALV)
        for sx in (-0.72, 0.72):
            mb.box((sx, -hl * 0.15, rail_z), (0.14, box.length * 0.85, 0.09), "Metal")
        # Heavy riveted steel A-frame buffer stop rising to H = 1.35 m
        mb.style(kind=DARK_METAL)
        front_y = -0.35
        back_y = hl - 0.25
        beam_z = 1.06
        for sx in (-0.74, 0.74):
            # Front inclined legs from (-hl+0.35, 0.18) up to (front_y, beam_z)
            _beam(mb, (sx, -hl + 0.35, 0.18), (sx, front_y, beam_z), 0.17, "Metal")
            # Rear compression braces from (front_y, beam_z) back to (back_y, 0.16)
            _beam(mb, (sx, front_y, beam_z), (sx, back_y, 0.16), 0.18, "Metal")
            # Vertical post at front_y reaching top cap H
            mb.box((sx, front_y, (0.16 + H) * 0.5), (0.16, 0.16, H - 0.16), "Metal")
        # Heavy cross-beam timber buffer plank + twin red-painted buffer stop plates
        mb.style(kind=0)
        mb.box((0.0, front_y - 0.10, beam_z), (2.25, 0.22, 0.34), "Wood")
        mb.style(kind=1)  # Paint red stop target
        for sx in (-0.82, 0.82):
            mb.box((sx, front_y - 0.24, beam_z), (0.34, 0.08, 0.32), "Paint")
        # Top warning plate bar at H
        mb.style(kind=2)  # Paint white/red stop target board
        mb.box((0.0, front_y - 0.02, H - 0.12), (1.10, 0.10, 0.24), "Paint")
        return

    ballast_h = H * 0.38
    tie_h = H * 0.25
    rail_h = H - ballast_h - tie_h

    if kind == "crossing":
        # Flush paved concrete/stone road apron + timber inner flangeway + recessed rails
        mb.style(kind=CONCRETE)
        _extrude_y(mb, [(-hw, 0.0), (hw, 0.0), (hw * 0.94, ballast_h + tie_h + 0.03),
                        (-hw * 0.94, ballast_h + tie_h + 0.03)], -hl, hl, "Stone")
        mb.style(kind=2)  # Dark timber crossing planks between the rails
        mb.box((0.0, 0.0, ballast_h + tie_h + 0.02), (1.28, box.length - 0.06, 0.06), "Wood")
        rail_z = ballast_h + tie_h + rail_h * 0.5
        mb.style(kind=GALV)
        for sx in (-0.72, 0.72):
            mb.box((sx, 0.0, rail_z), (0.14, box.length, rail_h), "Metal")
        return

    if kind in ("switch_l", "switch_r"):
        sign = -1.0 if kind == "switch_l" else 1.0
        # Wide trapezoidal ballast bed covering straight + diverging branch
        mb.style(kind=2)
        _extrude_y(mb, [(-hw, 0.0), (hw, 0.0), (hw * 0.86, ballast_h), (-hw * 0.86, ballast_h)],
                   -hl, hl, "Ground")
        # Long turnout sleepers spanning across the diverging rails
        tie_count = max(6, int(round(box.length / 0.78)))
        tie_step = box.length / tie_count
        tie_z = ballast_h + tie_h * 0.5
        mb.style(kind=3)
        for i in range(tie_count):
            t = (i + 0.5) / tie_count
            ty = -hl + t * box.length
            tw = 2.40 + t * (box.width - 2.65)
            tcx = sign * t * 0.68
            mb.box((tcx, ty, tie_z), (tw, 0.22, tie_h), "Wood")
        # Main straight rails at +/-0.72 m + diverging rails curving 1.35 m toward `sign`
        rail_z = ballast_h + tie_h + rail_h * 0.5
        mb.style(kind=GALV)
        for sx in (-0.72, 0.72):
            mb.box((sx, 0.0, rail_z), (0.14, box.length, rail_h), "Metal")
        # Diverging rails in 3 smooth chords from -hl to +hl
        div_shift = sign * 1.35
        for sx in (-0.72, 0.72):
            for seg_i in range(3):
                t0, t1 = seg_i / 3.0, (seg_i + 1) / 3.0
                y0, y1 = -hl + t0 * box.length, -hl + t1 * box.length
                x0, x1 = sx + div_shift * (t0 * t0), sx + div_shift * (t1 * t1)
                dx, dy = x1 - x0, y1 - y0
                seg_l = math.hypot(dx, dy)
                mb.oriented_box((0.5 * (x0 + x1), 0.5 * (y0 + y1), rail_z),
                                (dx / seg_l, dy / seg_l, 0.0), (dy / seg_l, -dx / seg_l, 0.0),
                                (seg_l + 0.05, 0.14, rail_h), "Metal")
        return

    # Straight standard-gauge track: trapezoidal ballast bed, creosote sleepers, two-tier steel rails
    mb.style(kind=2)  # Ground kind 2: dark cinder/gravel ballast
    _extrude_y(mb, [(-hw, 0.0), (hw, 0.0), (hw * 0.78, ballast_h), (-hw * 0.78, ballast_h)],
               -hl, hl, "Ground")
    tie_count = max(4, int(round(box.length / 0.72)))
    tie_step = box.length / tie_count
    tie_w = min(box.width * 0.85, 2.38)
    tie_z = ballast_h + tie_h * 0.5
    mb.style(kind=3)  # Wood kind 3: dark creosote sleepers
    for i in range(tie_count):
        ty = -hl + (i + 0.5) * tie_step
        mb.box((0.0, ty, tie_z), (tie_w, 0.22, tie_h), "Wood")
    # Two-tier twin steel rails: dark iron web base + bright glinting steel railhead
    web_h = rail_h * 0.48
    head_h = rail_h - web_h
    web_z = ballast_h + tie_h + web_h * 0.5
    head_z = ballast_h + tie_h + web_h + head_h * 0.5
    for sx in (-0.72, 0.72):
        mb.style(kind=DARK_METAL)
        mb.box((sx, 0.0, web_z), (0.18, box.length, web_h), "Metal")
        mb.style(kind=GALV)
        mb.box((sx, 0.0, head_z), (0.13, box.length, head_h), "Metal")


# -- 13. Modular 3D Masonry Canal & Harbor Quay Wall (Prompt 252) ----------------------


@env_part("quay_wall")
def quay_wall(model, name, p, box):
    """Modular European dressed-stone canal & harbor quay wall (prompt 252):
    extends `embed` m (default 4.2 m) below bank ground (z = 0) down past the
    canal bed to completely mask 2 m terrain height stair-steps along curved and
    diagonal waterways. +X faces the water, -X embeds into the bank.
    `variant`: 'plain' (Intact/Short), 'pier' (timber fenders + double bollards),
               'stairs' (recessed landing stairs down toward the waterline)."""
    _ = p.get("seed", 2520)
    variant = p.get("variant", "plain")
    embed = float(p.get("embed", 4.5))
    mb = model.mb(name)
    hw, hl, H = box.hw, box.hl, box.height
    coping_z0 = 0.06
    coping_z1 = 0.26
    # Water face sits at +hw (+2.8 m on 5.6 m wall), backed by a solid masonry
    # wall core from -1.2..+2.66 m extending 4.5 m down past the canal bed so
    # curved joints never show gaps underneath; a gently feathered stone coping
    # apron spans -hw..+hw smoothly onto the bank ground.
    wall_x_in = -1.20
    wall_x_out = hw - 0.14
    wet_z1 = -1.65

    def _bollard(x, y):
        mb.style(kind=DARK_METAL)
        mb.cylinder((x, y, coping_z1), (x, y, coping_z1 + 0.08), 0.24, 0.22, seg=8, mat="Metal")
        mb.cylinder((x, y, coping_z1 + 0.08), (x, y, H - 0.08), 0.15, 0.14, seg=8, mat="Metal")
        mb.cylinder((x, y, H - 0.08), (x, y, H), 0.19, 0.17, seg=8, mat="Metal")

    # Wide dressed-stone quay coping apron feathering smoothly from +0.02 m on land (-hw)
    # up to a flat +0.26 m coping plateau across [-1.40..+hw] covering every 2 m bank cell.
    coping_prof = [
        (-hw, 0.02),
        (-1.40, coping_z1),
        (hw, coping_z1),
        (hw, coping_z0),
        (-hw, -0.15),
    ]

    if variant == "stairs":
        gap = 2.6
        for ya, yb in ((-hl, -gap), (gap, hl)):
            cy = 0.5 * (ya + yb)
            sl = yb - ya
            mb.style(kind=0)  # weathered darker masonry vertical wall
            mb.box((0.5 * (wall_x_in + wall_x_out), cy, 0.5 * (-embed + coping_z0)),
                   (wall_x_out - wall_x_in, sl, coping_z0 + embed), "Stone")
            mb.style(kind=0)
            mb.box((wall_x_out + 0.04, cy, 0.5 * (-embed + wet_z1)),
                   (0.10, sl, wet_z1 + embed), "Stone")
            mb.style(kind=ASHLAR)
            _extrude_y(mb, coping_prof, ya, yb, "Stone")
        # Back retaining wall behind stair alcove
        alcove_x = hw - 1.35
        mb.style(kind=0)
        mb.box((0.5 * (wall_x_in + alcove_x), 0.0, 0.5 * (-embed + coping_z0)),
               (alcove_x - wall_x_in, 2.0 * gap, coping_z0 + embed), "Stone")
        mb.style(kind=ASHLAR)
        _extrude_y(mb, [(-hw, 0.02), (-1.40, coping_z1), (alcove_x + 0.05, coping_z1),
                        (alcove_x + 0.05, coping_z0), (-hw, -0.15)], -gap, gap, "Stone")
        steps = 6
        step_l = (2.0 * gap) / steps
        for s_i in range(steps):
            sy0 = -gap + s_i * step_l
            sy1 = sy0 + step_l
            sz_top = 0.20 - s_i * 0.24
            mb.style(kind=ASHLAR if sz_top > -0.6 else 0)
            mb.box((0.5 * (alcove_x + wall_x_out), 0.5 * (sy0 + sy1), 0.5 * (-embed + sz_top)),
                   (wall_x_out - alcove_x, step_l + 0.02, sz_top + embed), "Stone")
        mb.style(kind=DARK_METAL)
        for py in (-gap, 0.0, gap):
            mb.box((alcove_x - 0.05, py, 0.5 * (coping_z1 + H)), (0.08, 0.08, H - coping_z1), "Metal")
        mb.box((alcove_x - 0.05, 0.0, H - 0.04), (0.07, 2.0 * gap + 0.08, 0.07), "Metal")
        _bollard(hw - 0.42, -hl + 1.8)
    else:
        # Weathered darker masonry vertical wall plunging into the water + warm ashlar coping on top
        mb.style(kind=0)
        mb.box((0.5 * (wall_x_in + wall_x_out), 0.0, 0.5 * (-embed + coping_z0)),
               (wall_x_out - wall_x_in, box.length, coping_z0 + embed), "Stone")
        mb.style(kind=0)
        mb.box((wall_x_out + 0.04, 0.0, 0.5 * (-embed + wet_z1)),
               (0.10, box.length, wet_z1 + embed), "Stone")
        mb.style(kind=ASHLAR)
        _extrude_y(mb, coping_prof, -hl, hl, "Stone")

        if variant == "pier":
            mb.style(kind=2)
            for fy in (-hl * 0.52, hl * 0.52):
                mb.box((hw - 0.08, fy, 0.5 * (-embed + coping_z1 - 0.02)),
                       (0.16, 0.36, coping_z1 - 0.02 + embed), "Wood")
            mb.box((hw - 0.11, 0.0, -0.35), (0.12, box.length - 0.2, 0.28), "Wood")
            for by in (-hl * 0.50, hl * 0.50):
                _bollard(hw - 0.42, by - 0.38)
                _bollard(hw - 0.42, by + 0.38)
        else:
            if box.length >= 9.0:
                for by in (-hl * 0.5, hl * 0.5):
                    _bollard(hw - 0.42, by)
            else:
                _bollard(hw - 0.42, 0.0)

    model.part_props[name] = {"env_embed_m": embed}


# -- 14. Elevated Factory Pipe Bridge & Conveyor Gallery (Prompt 258) ------------------


@env_part("pipe_bridge")
def pipe_bridge(model, name, p, box):
    """Elevated steel factory pipe rack & enclosed conveyor gallery spanning a
    factory yard (prompt 258): 6.2 m clear vehicle underpass between twin end
    steel trestles, dual riveted steam/gas mains alongside a ribbed galvanized
    conveyor corridor with dark slate roof cap and lattice side catwalk."""
    r = rng(p.get("seed", 2581))
    dmg = p.get("damage", 0)
    model.group(name)
    walls = model.mb(f"{name}_Walls", parent=name)

    hw, hl, H = box.hw, box.hl, box.height
    clear_z = 6.2
    deck_z = 6.45
    trestle_y = hl - 1.35

    if dmg == 2:
        # Collapsed steel pipe bridge & twisted gallery resting on the yard
        walls.style(kind=DARK_METAL)
        for sy in (-1.0, 1.0):
            for sx in (-1.0, 1.0):
                walls.box((sx * (hw - 0.55), sy * trestle_y, 0.9), (0.65, 0.65, 1.8), "Metal")
        walls.style(kind=GALV)
        walls.oriented_box((-0.4, -2.5, 1.1), (0.04, 0.999, 0.04), (0.999, -0.04, 0.0),
                           (hl * 1.25, 1.7, 1.5), "Metal")
        walls.style(kind=RUST)
        walls.cylinder((0.8, -hl * 0.78, 0.52), (1.1, hl * 0.72, 0.48), 0.44, 0.42, seg=8, mat="Metal")
        deb = model.mb(f"{name}_Debris", parent=name)
        deb.style(kind=DARK_METAL)
        for _ in range(6):
            deb.blob((r.uniform(-hw * 0.45, hw * 0.45), r.uniform(-hl * 0.65, hl * 0.65), 0.0),
                     (r.uniform(0.45, 0.78), r.uniform(0.6, 1.2), r.uniform(0.35, 0.85)),
                     "Metal", seg=6, rings=2, rng=r, rough=0.3, flat_bottom=0.0, smooth=False)
        return

    # Twin steel A-frame trestle towers at -trestle_y and +trestle_y (vehicles pass underneath)
    for sy in (-1.0, 1.0):
        ty = sy * trestle_y
        walls.style(kind=CONCRETE)
        for sx in (-1.0, 1.0):
            walls.box((sx * (hw - 0.42), ty, 0.35), (0.84, 1.15, 0.70), "Stone")
        walls.style(kind=DARK_METAL)
        for sx in (-1.0, 1.0):
            _beam(walls, (sx * (hw - 0.42), ty, 0.65), (sx * (hw - 0.58), ty, deck_z), 0.34, "Metal")
        # Horizontal tie beams & X-brace across each trestle bent
        _beam(walls, (-(hw - 0.48), ty, 3.4), (hw - 0.48, ty, 3.4), 0.24, "Metal")
        _beam(walls, (-(hw - 0.56), ty, deck_z), (hw - 0.56, ty, deck_z), 0.34, "Metal")
        _beam(walls, (-(hw - 0.44), ty, 0.75), (hw - 0.48, ty, 3.4), 0.16, "Metal")
        _beam(walls, (hw - 0.44, ty, 0.75), (-(hw - 0.48), ty, 3.4), 0.16, "Metal")
        _beam(walls, (-(hw - 0.48), ty, 3.4), (hw - 0.56, ty, deck_z), 0.16, "Metal")
        _beam(walls, (hw - 0.48, ty, 3.4), (-(hw - 0.56), ty, deck_z), 0.16, "Metal")
        # Diagonal knee braces under span
        for sx in (-1.0, 1.0):
            _beam(walls, (sx * (hw - 0.52), ty, 3.8),
                  (sx * (hw - 0.58), ty - sy * 3.2, deck_z), 0.24, "Metal")

    # Main longitudinal steel truss girders supporting the gallery & steam mains (-hl .. +hl)
    walls.style(kind=DARK_METAL)
    for sx in (-1.0, 1.0):
        gx = sx * (hw - 0.45)
        walls.box((gx, 0.0, clear_z + 0.18), (0.24, box.length, 0.36), "Metal")
        walls.box((gx, 0.0, H - 0.78), (0.20, box.length, 0.24), "Metal")
        _lattice(walls, [
            (gx, -hl, clear_z + 0.25),
            (gx, hl, clear_z + 0.25),
            (gx, hl, H - 0.80),
            (gx, -hl, H - 0.80),
        ], 10, 1, kind=0, dark=True)
    # Transverse floor cross-beams every 4 m
    for iy in range(-3, 4):
        cy = iy * (box.length / 7.0)
        walls.box((0.0, cy, clear_z + 0.20), (box.width - 0.75, 0.22, 0.28), "Metal")

    # Enclosed corrugated conveyor gallery on -X side (x = -1.55 .. +0.35, z = 6.45 .. 9.0)
    gal_cx = -0.58
    gal_w = 1.92
    gal_z0 = deck_z
    gal_z1 = H - 0.48
    if dmg == 0:
        walls.style(kind=GALV)
        walls.box((gal_cx, 0.0, 0.5 * (gal_z0 + gal_z1)), (gal_w, box.length, gal_z1 - gal_z0), "Metal")
        # Pitched dark slate roof cap reaching exact H
        walls.style(kind=SLATE)
        roof_prof = [
            (gal_cx - gal_w * 0.56, gal_z1 - 0.05),
            (gal_cx, H),
            (gal_cx + gal_w * 0.56, gal_z1 - 0.05),
            (gal_cx + gal_w * 0.52, gal_z1 - 0.20),
            (gal_cx - gal_w * 0.52, gal_z1 - 0.20),
        ]
        _extrude_y(walls, roof_prof, -hl, hl, "Roof")
        # Small horizontal factory strip windows on gallery outer wall
        for wy in (-hl * 0.64, -hl * 0.22, hl * 0.22, hl * 0.64):
            _glass(walls, (gal_cx - gal_w * 0.5 - 0.02, wy), (-1.0, 0.0), (0.0, -1.0),
                   2.6, gal_z0 + 1.05, gal_z1 - 0.55)
    else:
        # Damaged: center bay torn open, ends intact
        walls.style(kind=GALV)
        for ya, yb in ((-hl, -2.6), (3.0, hl)):
            walls.box((gal_cx, 0.5 * (ya + yb), 0.5 * (gal_z0 + gal_z1)),
                      (gal_w, yb - ya, gal_z1 - gal_z0), "Metal")
            walls.style(kind=SLATE)
            walls.box((gal_cx, 0.5 * (ya + yb), gal_z1 + 0.18), (gal_w + 0.16, yb - ya, 0.36), "Roof")
            walls.style(kind=GALV)

    # Twin riveted industrial steam/gas pipes running alongside gallery on +X side
    pipe_x = 1.08
    if dmg == 0:
        walls.style(kind=RUST)
        walls.cylinder((pipe_x, -hl, deck_z + 0.72), (pipe_x, hl, deck_z + 0.72),
                       0.44, 0.44, seg=10, mat="Metal", smooth=True)
        walls.style(kind=DARK_METAL)
        walls.cylinder((pipe_x, -hl, deck_z + 1.92), (pipe_x, hl, deck_z + 1.92),
                       0.36, 0.36, seg=10, mat="Metal", smooth=True)
        # Flanged pipe clamping collars every 4.5 m
        for iy in range(-3, 4):
            cy = iy * 4.2
            walls.cylinder((pipe_x, cy - 0.10, deck_z + 0.72), (pipe_x, cy + 0.10, deck_z + 0.72),
                           0.52, 0.52, seg=10, mat="Metal")
            walls.cylinder((pipe_x, cy - 0.10, deck_z + 1.92), (pipe_x, cy + 0.10, deck_z + 1.92),
                           0.44, 0.44, seg=10, mat="Metal")
    else:
        # Slumped broken upper steam main
        walls.style(kind=RUST)
        walls.cylinder((pipe_x, -hl, deck_z + 0.72), (pipe_x, -1.2, deck_z + 0.55), 0.44, 0.44, seg=10, mat="Metal")
        walls.cylinder((pipe_x, 1.8, deck_z + 0.45), (pipe_x, hl, deck_z + 0.72), 0.44, 0.44, seg=10, mat="Metal")
        walls.style(kind=DARK_METAL)
        walls.cylinder((pipe_x, -hl, deck_z + 1.92), (pipe_x, -3.5, deck_z + 1.65), 0.36, 0.36, seg=10, mat="Metal")
        deb = model.mb(f"{name}_Debris", parent=name)
        deb.style(kind=DARK_METAL)
        for _ in range(4):
            deb.blob((r.uniform(-hw * 0.45, hw * 0.45), r.uniform(-3.5, 3.5), 0.0),
                     (r.uniform(0.45, 0.75), r.uniform(0.55, 1.1), r.uniform(0.35, 0.8)),
                     "Metal", seg=6, rings=2, rng=r, rough=0.3, flat_bottom=0.0, smooth=False)


# -- 15. South Works Boiler House with Integrated Twin/Single Chimneys (Prompt 259) ----


@env_part("factory_boiler")
def factory_boiler(model, name, p, box):
    """Compact two-storey red-brick industrial boiler house / South Works factory
    with integrated twin (or single) soot-crowned brick chimneys rising directly
    from the hall roof (prompt 259): rhythmic brick pilasters, arched industrial
    windows, dark slate pitched roof with skylight monitor, stepped gable parapet
    and heavy brick smokestacks reaching H (~28 m)."""
    r = rng(p.get("seed", 2591))
    dmg = p.get("damage", 0)
    variant = p.get("variant", "twin")
    model.group(name)
    walls = model.mb(f"{name}_Walls", parent=name)
    roof = model.mb(f"{name}_Roof", parent=name) if dmg < 2 else None

    hw, hl, H = box.hw, box.hl, box.height
    eave_h = 10.6
    ridge_h = 14.4
    mon_h = 15.8

    # Masonry plinth + 2-storey red-brick boiler hall body
    walls.style(kind=ASHLAR)
    walls.box((0.0, 0.0, 0.55), (box.width, box.length, 1.10), "Stone")
    walls.style(kind=BRICK)
    walls.box((0.0, 0.0, 1.1 + (eave_h - 1.1) * 0.5),
              (box.width - 0.25, box.length - 0.25, eave_h - 1.1), "Stone")
    # Corbelled brick cornice & horizontal belt course
    walls.box((0.0, 0.0, 5.8), (box.width + 0.16, box.length + 0.16, 0.36), "Stone")
    walls.style(kind=ASHLAR)
    walls.box((0.0, 0.0, eave_h - 0.24), (box.width + 0.42, box.length + 0.42, 0.48), "Stone")

    # Stepped brick gable walls + parapet coping at +/-Y ends
    walls.style(kind=BRICK)
    for sy in (-1.0, 1.0):
        gy = sy * (hl - 0.32)
        g_prof = [(-hw, eave_h), (hw, eave_h), (0.0, ridge_h + 0.55)]
        _extrude_y(walls, g_prof, gy - 0.32, gy + 0.32, "Stone")
        # Loading portal & upper rose/arched gable windows
        walls.style(kind=3)
        walls.box((0.0, sy * (hl - 0.08), 2.5), (4.4, 0.22, 4.6), "Wood")
        _glass(walls, (0.0, sy * (hl - 0.04)), (0.0, sy), (sy, 0.0), 4.8, 6.8, 10.0)
        for gx in (-hw * 0.58, hw * 0.58):
            _glass(walls, (gx, sy * (hl - 0.04)), (0.0, sy), (sy, 0.0), 2.4, 2.2, 5.2)
            _glass(walls, (gx, sy * (hl - 0.04)), (0.0, sy), (sy, 0.0), 2.4, 6.6, 9.6)
        walls.style(kind=BRICK)

    # Rhythmic brick pilasters & tall twin-tier industrial windows along +/-X flanks
    bays = 7
    step = (box.length - 2.4) / bays
    for sx in (-1.0, 1.0):
        for k in range(bays + 1):
            py = -hl + 1.2 + k * step
            walls.style(kind=BRICK)
            walls.box((sx * (hw - 0.05), py, eave_h * 0.5), (0.58, 0.72, eave_h), "Stone")
            if k < bays:
                wy = py + step * 0.5
                _glass(walls, (sx * (hw - 0.06), wy), (sx, 0.0), (0.0, sx), 2.5, 2.0, 5.2)
                _glass(walls, (sx * (hw - 0.06), wy), (sx, 0.0), (0.0, sx), 2.5, 6.5, 9.6)
                walls.style(kind=ASHLAR)
                walls.box((sx * (hw - 0.02), wy, 5.35), (0.28, 2.75, 0.28), "Stone")
                walls.box((sx * (hw - 0.02), wy, 9.75), (0.28, 2.75, 0.28), "Stone")

    # Pitched dark slate roof + glazed clerestory skylight monitor
    if dmg < 2:
        roof.style(kind=SLATE)
        if dmg == 0:
            roof.face(roof.verts([(hw, -hl, eave_h), (hw, hl, eave_h), (0.0, hl, ridge_h), (0.0, -hl, ridge_h)]), "Roof")
            roof.face(roof.verts([(-hw, hl, eave_h), (-hw, -hl, eave_h), (0.0, -hl, ridge_h), (0.0, hl, ridge_h)]), "Roof")
            mon_w, mon_l = 5.4, box.length * 0.68
            roof.style(kind=DARK_METAL)
            roof.box((0.0, 0.0, ridge_h + 0.55), (mon_w, mon_l, 1.25), "Metal")
            for sx in (-1.0, 1.0):
                _glass(roof, (sx * (mon_w * 0.5 + 0.02), 0.0), (sx, 0.0), (0.0, sx),
                       mon_l - 1.0, ridge_h + 0.08, ridge_h + 1.05)
            roof.style(kind=SLATE)
            mon_prof = [(-mon_w * 0.56, ridge_h + 1.15), (0.0, mon_h), (mon_w * 0.56, ridge_h + 1.15),
                        (mon_w * 0.52, ridge_h + 1.02), (-mon_w * 0.52, ridge_h + 1.02)]
            _extrude_y(roof, mon_prof, -mon_l * 0.52, mon_l * 0.52, "Roof")
        else:
            # Damaged: roof blasted open in middle, exposing dark iron roof trusses
            for y0, y1 in ((-hl, -hl * 0.18), (hl * 0.30, hl)):
                roof.style(kind=SLATE)
                roof.face(roof.verts([(hw, y0, eave_h), (hw, y1, eave_h), (0.0, y1, ridge_h), (0.0, y0, ridge_h)]), "Roof")
                roof.face(roof.verts([(-hw, y1, eave_h), (-hw, y0, eave_h), (0.0, y0, ridge_h), (0.0, y1, ridge_h)]), "Roof")
            roof.style(kind=DARK_METAL)
            for ty in (-hl * 0.08, hl * 0.08, hl * 0.22):
                _beam(roof, (-hw, ty, eave_h), (0.0, ty, ridge_h), 0.32, "Metal")
                _beam(roof, (hw, ty, eave_h), (0.0, ty, ridge_h), 0.32, "Metal")
                _beam(roof, (-hw, ty, eave_h), (hw, ty, eave_h), 0.26, "Metal")

    # Integrated brick boiler chimneys rising out of the hall (twin or single!)
    if variant == "single":
        stacks = [(-hw * 0.42, -hl * 0.36, H)]
    else:
        stacks = [(-hw * 0.42, -hl * 0.38, H), (-hw * 0.42, hl * 0.38, H - 1.2)]

    for si, (cx, cy, top_z) in enumerate(stacks):
        if dmg == 1 and si == 1:
            top_z = 19.5
        elif dmg == 2:
            if si == 1:
                continue
            top_z = 12.2
        r_bot, r_top = 2.05, 1.28
        base_z = eave_h - 0.5
        # Square brick flue collar piercing roof
        walls.style(kind=BRICK)
        walls.box((cx, cy, (base_z + 13.4) * 0.5), (4.6, 4.6, 13.4 - base_z), "Stone")
        walls.style(kind=ASHLAR)
        walls.box((cx, cy, 13.55), (4.9, 4.9, 0.45), "Stone")
        if top_z > 14.0:
            crown_z = top_z - 1.6
            # Tapering red-brick stack shaft
            walls.style(kind=BRICK)
            walls.cylinder((cx, cy, 13.7), (cx, cy, crown_z), r_bot, r_top,
                           seg=14, mat="Stone", cap0=False, cap1=False, smooth=True)
            # Dark iron tension hoops
            walls.style(kind=DARK_METAL)
            for zb in (16.8, 20.4, 24.0):
                if zb < crown_z - 1.0:
                    f = (zb - 13.7) / max(1.0, crown_z - 13.7)
                    rb = r_bot + (r_top - r_bot) * f + 0.08
                    walls.cylinder((cx, cy, zb), (cx, cy, zb + 0.35), rb, rb, seg=14, mat="Metal")
            # Soot-blackened upper collar + corbelled crown (only if stack intact)
            if dmg == 0 or (dmg == 1 and si == 0):
                soot_z = max(15.0, crown_z - 2.4)
                f_s = (soot_z - 13.7) / max(1.0, crown_z - 13.7)
                walls.style(kind=DARK_METAL)
                walls.cylinder((cx, cy, soot_z), (cx, cy, crown_z),
                               r_bot + (r_top - r_bot) * f_s + 0.05, r_top + 0.05,
                               seg=14, mat="Metal", cap0=False, cap1=False, smooth=True)
                walls.style(kind=BRICK)
                walls.cylinder((cx, cy, crown_z), (cx, cy, top_z - 0.25),
                               r_top, r_top + 0.28, seg=14, mat="Stone", cap0=False, cap1=False)
                walls.style(kind=DARK_METAL)
                walls.cylinder((cx, cy, top_z - 0.28), (cx, cy, top_z),
                               r_top + 0.34, r_top + 0.34, seg=14, mat="Metal", cap0=False, cap1=True)

    if dmg > 0:
        if dmg == 2:
            _cut(walls, 0, 7.8, (0.09, -0.10))
        deb = model.mb(f"{name}_Debris", parent=name)
        _rubble_ring(deb, r, 0.0, 0.0, hw * 0.88, hl * 0.88, 9 if dmg == 1 else 18, "Stone", BRICK)


# -- 16. Slender Brick & Open-Steel Industrial Hoist Towers (Prompt 259) ---------------


@env_part("industrial_tower")
def industrial_tower(model, name, p, box):
    """Slender urban industrial accent tower (9 x 9 x 26 m, prompt 259):
    `style` = 'brick' (slender red-brick hose/signal/water tower with corner
               pilasters, tall arched windows, corbelled sandstone gallery &
               steep slate hipped roof) or
              'gantry' (open dark-rust steel lattice hoist/loader tower with
               4 battered legs, X-braced bays, elevated sheave platform,
               exterior ladder & compact base winch shed)."""
    r = rng(p.get("seed", 2592))
    dmg = p.get("damage", 0)
    style = p.get("style", "brick")
    model.group(name)
    walls = model.mb(f"{name}_Walls", parent=name)

    hw, hl, H = box.hw, box.hl, box.height
    S = min(hw, hl)  # 4.5 m

    if style == "gantry":
        # Open dark-rust steel lattice hoist/loader tower (N10, N14, G12)
        base_r = S - 0.25
        top_r = S * 0.56
        plat_z = H - 5.2
        head_z = H - 1.4

        # 4 concrete footing pedestals touching z = 0 across full footprint
        walls.style(kind=CONCRETE)
        for sx in (-1.0, 1.0):
            for sy in (-1.0, 1.0):
                walls.box((sx * base_r, sy * base_r, 0.55), (1.1, 1.1, 1.1), "Stone")
        # Compact brick/corrugated winch motor house tucked inside base
        walls.style(kind=BRICK)
        walls.box((0.0, 0.0, 2.2), (base_r * 1.18, base_r * 1.18, 4.4), "Stone")
        walls.style(kind=SLATE)
        walls.box((0.0, 0.0, 4.55), (base_r * 1.26, base_r * 1.26, 0.35), "Roof")

        # 4 battered dark-rust steel corner legs up to top hoist platform
        tiers = [1.0, 6.2, 11.4, 16.4, plat_z]
        def _rad_at(z):
            t = max(0.0, min(1.0, (z - 1.0) / max(1.0, plat_z - 1.0)))
            return base_r + (top_r - base_r) * t

        walls.style(kind=RUST)
        for sx in (-1.0, 1.0):
            for sy in (-1.0, 1.0):
                _beam(walls, (sx * base_r, sy * base_r, 1.0),
                      (sx * top_r, sy * top_r, plat_z), 0.36, "Metal")
        # Horizontal girth beams & lattice X-bracing on all 4 sides
        for i in range(len(tiers) - 1):
            z0, z1 = tiers[i], tiers[i + 1]
            r0, r1 = _rad_at(z0), _rad_at(z1)
            walls.style(kind=DARK_METAL)
            for sx in (-1.0, 1.0):
                _beam(walls, (sx * r1, -r1, z1), (sx * r1, r1, z1), 0.26, "Metal")
                _beam(walls, (-r1, sx * r1, z1), (r1, sx * r1, z1), 0.26, "Metal")
            # Lattice bracing panels on all 4 bays
            for pts in (
                [(-r0, r0, z0), (r0, r0, z0), (r1, r1, z1), (-r1, r1, z1)],
                [(r0, -r0, z0), (-r0, -r0, z0), (-r1, -r1, z1), (r1, -r1, z1)],
                [(r0, r0, z0), (r0, -r0, z0), (r1, -r1, z1), (r1, r1, z1)],
                [(-r0, -r0, z0), (-r0, r0, z0), (-r1, r1, z1), (-r1, -r1, z1)],
            ):
                _lattice(walls, pts, 1, 1, kind=0, dark=True)

        # Cantilevered upper service deck + guardrail + overhead pulley headframe
        walls.style(kind=DARK_METAL)
        pw = top_r * 2.48
        walls.box((0.0, 0.0, plat_z + 0.18), (pw, pw, 0.36), "Metal")
        for sx in (-1.0, 1.0):
            walls.box((sx * (pw * 0.5 - 0.06), 0.0, plat_z + 0.95), (0.10, pw, 0.12), "Metal")
            walls.box((0.0, sx * (pw * 0.5 - 0.06), plat_z + 0.95), (pw, 0.10, 0.12), "Metal")
        # Hoist A-frame headhouse & twin cable sheave wheels reaching exact H
        walls.style(kind=RUST)
        for sx in (-top_r * 0.72, top_r * 0.72):
            _beam(walls, (sx, -top_r * 0.85, plat_z + 0.3), (sx, 0.0, head_z), 0.30, "Metal")
            _beam(walls, (sx, top_r * 0.85, plat_z + 0.3), (sx, 0.0, head_z), 0.30, "Metal")
        _beam(walls, (-top_r * 0.85, 0.0, head_z), (top_r * 0.85, 0.0, head_z), 0.32, "Metal")
        # Twin hoist sheave wheels + weather hood cap reaching H
        walls.style(kind=DARK_METAL)
        for sx in (-0.85, 0.85):
            walls.cylinder((sx - 0.14, 0.0, head_z - 0.4), (sx + 0.14, 0.0, head_z - 0.4),
                           1.15, 1.15, seg=10, mat="Metal")
        walls.style(kind=SLATE)
        walls.box((0.0, 0.0, H - 0.18), (top_r * 1.9, 2.8, 0.36), "Roof")
        # Exterior vertical caged steel ladder along +X face
        walls.style(kind=DARK_METAL)
        _beam(walls, (base_r + 0.18, 0.35, 1.0), (top_r + 0.18, 0.35, plat_z), 0.12, "Metal")
        _beam(walls, (base_r + 0.18, -0.35, 1.0), (top_r + 0.18, -0.35, plat_z), 0.12, "Metal")
        return

    # Style 'brick': slender square red-brick industrial signal/hose/water tower
    roof = model.mb(f"{name}_Roof", parent=name) if dmg < 2 else None
    plinth_h = 2.6
    shaft_top = 18.8
    gal_top = 21.8
    shaft_r = S * 0.78

    # Heavy sandstone & brick base plinth
    walls.style(kind=ASHLAR)
    walls.box((0.0, 0.0, 0.7), (2 * S, 2 * S, 1.4), "Stone")
    walls.style(kind=BRICK)
    walls.box((0.0, 0.0, 1.4 + (plinth_h - 1.4) * 0.5), (2 * S - 0.45, 2 * S - 0.45, plinth_h - 1.4), "Stone")
    walls.style(kind=ASHLAR)
    walls.box((0.0, 0.0, plinth_h + 0.2), (2 * S - 0.18, 2 * S - 0.18, 0.40), "Stone")

    # Slender brick shaft with protruding corner pilasters & string courses
    walls.style(kind=BRICK)
    walls.box((0.0, 0.0, (plinth_h + shaft_top) * 0.5), (2 * shaft_r, 2 * shaft_r, shaft_top - plinth_h), "Stone")
    for sx in (-1.0, 1.0):
        for sy in (-1.0, 1.0):
            walls.box((sx * (shaft_r - 0.15), sy * (shaft_r - 0.15), (plinth_h + shaft_top) * 0.5),
                      (0.85, 0.85, shaft_top - plinth_h), "Stone")
    walls.style(kind=ASHLAR)
    for zc in (8.2, 13.6):
        walls.box((0.0, 0.0, zc), (2 * shaft_r + 0.35, 2 * shaft_r + 0.35, 0.38), "Stone")
    # Tall narrow arched windows on all 4 shaft faces
    for dn in ((1, 0), (-1, 0), (0, 1), (0, -1)):
        tx, ty = -dn[1], dn[0]
        cx, cy = dn[0] * (shaft_r + 0.02), dn[1] * (shaft_r + 0.02)
        for z0, z1 in ((4.2, 7.2), (9.6, 12.6), (14.8, 17.6)):
            _glass(walls, (cx, cy), dn, (tx, ty), 1.55, z0, z1)
    # Dark arched base doorway on +X
    walls.style(kind=3)
    walls.box((S - 0.18, 0.0, 1.55), (0.20, 1.8, 2.7), "Wood")

    # Projecting upper brick & sandstone corbelled gallery stage (18.8 .. 21.8 m)
    gal_r = S * 0.90
    walls.style(kind=ASHLAR)
    walls.box((0.0, 0.0, shaft_top + 0.38), (2 * gal_r + 0.25, 2 * gal_r + 0.25, 0.76), "Stone")
    walls.style(kind=BRICK)
    walls.box((0.0, 0.0, (shaft_top + 0.76 + gal_top) * 0.5),
              (2 * gal_r, 2 * gal_r, gal_top - shaft_top - 0.76), "Stone")
    for dn in ((1, 0), (-1, 0), (0, 1), (0, -1)):
        tx, ty = -dn[1], dn[0]
        cx, cy = dn[0] * (gal_r + 0.02), dn[1] * (gal_r + 0.02)
        for u in (-1.35, 1.35):
            _glass(walls, (cx + tx * u, cy + ty * u), dn, (tx, ty), 1.05, shaft_top + 1.15, gal_top - 0.45)

    # Steep dark-slate pyramidal roof + metal lightning finial reaching exact H
    if dmg < 2:
        roof.style(kind=SLATE)
        _pyramid(roof, 0.0, 0.0, gal_r + 0.32, gal_top, H - 1.2, "Roof")
        roof.style(kind=DARK_METAL)
        roof.cylinder((0.0, 0.0, H - 1.3), (0.0, 0.0, H), 0.14, 0.04, seg=6, mat="Metal")

    if dmg > 0:
        cut_z = 16.5 if dmg == 1 else 7.2
        _cut(walls, 0, cut_z, (0.14, -0.10))
        if dmg == 1:
            _cut(roof, 0, cut_z, (0.14, -0.10))
        deb = model.mb(f"{name}_Debris", parent=name)
        deb.style(kind=BRICK)
        for _ in range(6 if dmg == 1 else 10):
            ang = r.uniform(0.0, 2.0 * math.pi)
            d = r.uniform(0.3, S * 0.56)
            deb.blob((math.cos(ang) * d, math.sin(ang) * d, 0.0),
                     (r.uniform(0.7, 1.25), r.uniform(0.7, 1.25), r.uniform(0.5, 1.3)),
                     "Stone", seg=6, rings=2, rng=r, rough=0.3, flat_bottom=0.0, smooth=False)


# -- 17. Harbor Quay Cargo Shed (`env_harbor_shed`, Prompt 263) ------------------------


@env_part("harbor_shed")
def harbor_shed(model, name, p, box):
    """Single-storey broad European harbor quay warehouse (prompt 263):
    weathered pale blue-grey corrugated zinc/galvanized pitched roof with raised
    standing ribs & glazed roof skylight strips, warm sandstone/plaster masonry
    walls with pilasters, wide sliding cargo doors under a cantilevered steel
    loading canopy, concrete loading apron & optional flat-roofed side office annex."""
    r = rng(p.get("seed", 2631))
    dmg = p.get("damage", 0)
    compact = p.get("compact", False)
    model.group(name)
    walls = model.mb(f"{name}_Walls", parent=name)
    roof = model.mb(f"{name}_Roof", parent=name) if dmg < 2 else None

    hw, hl, H = box.hw, box.hl, box.height
    annex_w = 0.0 if compact else 4.2
    shed_x0 = -hw
    shed_x1 = hw - annex_w
    shed_cx = 0.5 * (shed_x0 + shed_x1)
    shed_w = shed_x1 - shed_x0
    shed_hw = shed_w * 0.5
    eave_h = 6.6 if not compact else 6.2
    ridge_h = H

    # Concrete loading dock apron & masonry plinth
    walls.style(kind=CONCRETE)
    walls.box((shed_cx, 0.0, 0.45), (shed_w, box.length, 0.90), "Stone")
    # Warm sandstone-ochre plastered masonry main walls
    walls.style(kind=LIME_PL)
    walls.box((shed_cx, 0.0, 0.9 + (eave_h - 0.9) * 0.5),
              (shed_w - 0.4, box.length - 0.3, eave_h - 0.9), "Plaster")
    # Gable triangles in plaster + sandstone coping
    for sy in (-1.0, 1.0):
        gy = sy * (hl - 0.25)
        g_prof = [(shed_x0 + 0.2, eave_h), (shed_x1 - 0.2, eave_h), (shed_cx, ridge_h - 0.25)]
        _extrude_y(walls, g_prof, gy - 0.22, gy + 0.22, "Plaster")
        # End wagon/truck sliding cargo portal
        walls.style(kind=DARK_METAL)
        walls.box((shed_cx, sy * (hl - 0.12), 2.55), (5.2, 0.24, 4.4), "Metal")
        walls.style(kind=LIME_PL)

    # Rhythmic sandstone pilasters, wide sliding cargo doors & high clerestory windows on quay flanks
    bays = 4 if not compact else 3
    step = (box.length - 2.4) / bays
    for sx in (-1.0, 1.0):
        wx = shed_x0 + 0.18 if sx < 0 else shed_x1 - 0.18
        for k in range(bays + 1):
            py = -hl + 1.2 + k * step
            walls.style(kind=ASHLAR)
            walls.box((wx, py, eave_h * 0.5), (0.55, 0.72, eave_h), "Stone")
            if k < bays:
                wy = py + step * 0.5
                # Wide recessed dark sliding freight door on quay side (-X) & opposite
                if sx < 0 or compact:
                    walls.style(kind=DARK_METAL)
                    walls.box((wx + sx * 0.04, wy, 2.55), (0.18, 4.4, 4.3), "Metal")
                    walls.box((wx + sx * 0.12, wy, 4.78), (0.20, 5.2, 0.16), "Metal")
                # Clerestory strip window above door
                _glass(walls, (wx + sx * 0.04, wy), (sx, 0.0), (0.0, sx), step * 0.62, 5.15, eave_h - 0.35)
        # Cantilevered corrugated steel loading canopy on quay face (-X)
        if sx < 0 and dmg < 2:
            walls.style(kind=GALV)
            walls.box((shed_x0 - 0.45, 0.0, 4.95), (1.35, box.length - 1.2, 0.16), "Metal")
            walls.style(kind=DARK_METAL)
            for k in range(bays + 1):
                py = -hl + 1.2 + k * step
                _beam(walls, (shed_x0 + 0.1, py, 3.85), (shed_x0 - 1.0, py, 4.90), 0.14, "Metal")

    # Optional flat-roofed side office / customs annex wing along +X (matching South Quay M10!)
    if annex_w > 0.5:
        ax = shed_x1 + annex_w * 0.5
        ah = 4.6
        walls.style(kind=ASHLAR)
        walls.box((ax, 0.0, 0.45), (annex_w, box.length * 0.76, 0.90), "Stone")
        walls.style(kind=LIME_PL)
        walls.box((ax, 0.0, 0.9 + (ah - 0.9) * 0.5), (annex_w - 0.15, box.length * 0.75, ah - 0.9), "Plaster")
        walls.style(kind=SLATE)
        walls.box((ax, 0.0, ah + 0.15), (annex_w + 0.1, box.length * 0.77, 0.32), "Roof")
        for k in range(4):
            wy = -hl * 0.56 + k * (hl * 1.12 / 3.0)
            _glass(walls, (hw - 0.06, wy), (1.0, 0.0), (0.0, 1.0), 2.8, 1.6, 3.6)

    # Bright weathered blue-grey corrugated zinc/galvanized pitched roof + skylight bands + ribs!
    if dmg < 2:
        if dmg == 0:
            roof.style(kind=GALV)
            roof.face(roof.verts([(shed_x1, -hl, eave_h), (shed_x1, hl, eave_h),
                                  (shed_cx, hl, ridge_h), (shed_cx, -hl, ridge_h)]), "Metal")
            roof.face(roof.verts([(shed_x0, hl, eave_h), (shed_x0, -hl, eave_h),
                                  (shed_cx, -hl, ridge_h), (shed_cx, hl, ridge_h)]), "Metal")
            # Standing roof seam ribs every bay for unmistakable harbor-shed texture
            roof.style(kind=DARK_METAL)
            for k in range(bays * 2 + 1):
                ry = -hl + 0.5 + k * ((box.length - 1.0) / (bays * 2))
                _beam(roof, (shed_x0, ry, eave_h + 0.06), (shed_cx, ry, ridge_h + 0.04), 0.16, "Metal")
                _beam(roof, (shed_x1, ry, eave_h + 0.06), (shed_cx, ry, ridge_h + 0.04), 0.16, "Metal")
            # Long glazed skylight strip bands flush on both roof slopes
            for sx in (-1.0, 1.0):
                t0, t1 = 0.28, 0.68
                x0 = shed_cx + sx * shed_hw * t0
                x1 = shed_cx + sx * shed_hw * t1
                z0 = ridge_h - (ridge_h - eave_h) * t0 + 0.08
                z1 = ridge_h - (ridge_h - eave_h) * t1 + 0.08
                pts = [(x0, -hl * 0.78, z0), (x1, -hl * 0.78, z1),
                       (x1, hl * 0.78, z1), (x0, hl * 0.78, z0)]
                if sx < 0:
                    pts = list(reversed(pts))
                roof.style(kind=0)
                roof.face(roof.verts(pts), "Glass")
            # Ridge cap
            roof.style(kind=DARK_METAL)
            roof.box((shed_cx, 0.0, ridge_h - 0.06), (0.42, box.length, 0.18), "Metal")
        else:
            # Damaged: middle corrugated roof blown away exposing dark steel trusses!
            for y0, y1 in ((-hl, -hl * 0.20), (hl * 0.28, hl)):
                roof.style(kind=GALV)
                roof.face(roof.verts([(shed_x1, y0, eave_h), (shed_x1, y1, eave_h),
                                      (shed_cx, y1, ridge_h), (shed_cx, y0, ridge_h)]), "Metal")
                roof.face(roof.verts([(shed_x0, y1, eave_h), (shed_x0, y0, eave_h),
                                      (shed_cx, y0, ridge_h), (shed_cx, y1, ridge_h)]), "Metal")
            roof.style(kind=DARK_METAL)
            for ty in (-hl * 0.10, hl * 0.06, hl * 0.20):
                _beam(roof, (shed_x0, ty, eave_h), (shed_cx, ty, ridge_h), 0.28, "Metal")
                _beam(roof, (shed_x1, ty, eave_h), (shed_cx, ty, ridge_h), 0.28, "Metal")
                _beam(roof, (shed_x0, ty, eave_h), (shed_x1, ty, eave_h), 0.24, "Metal")

    if dmg > 0:
        _cut(walls, 0, eave_h * (0.85 if dmg == 1 else 0.48), (0.08, -0.09))
        deb = model.mb(f"{name}_Debris", parent=name)
        deb.style(kind=ASHLAR)
        for _ in range(7 if dmg == 1 else 14):
            deb.blob((r.uniform(-hw * 0.72, hw * 0.72), r.uniform(-hl * 0.75, hl * 0.75), 0.0),
                     (r.uniform(0.9, 1.8), r.uniform(0.9, 1.8), r.uniform(0.5, 1.4)),
                     "Stone", seg=6, rings=2, rng=r, rough=0.35, flat_bottom=0.0, smooth=False)


# -- 18. Brick Rail Freight Shed (`env_freight_shed`, Prompt 263) ----------------------


@env_part("freight_shed")
def freight_shed(model, name, p, box):
    """Long dark red-brick European railway freight & workshop shed (prompt 263):
    rhythmic brick pilasters, arched gable workshop doors, raised timber rail
    loading platform & cantilevered canopy along +X, dark anthracite slate pitched
    roof with iron ridge ventilators and a stout brick stove chimney reaching H."""
    r = rng(p.get("seed", 2632))
    dmg = p.get("damage", 0)
    model.group(name)
    walls = model.mb(f"{name}_Walls", parent=name)
    roof = model.mb(f"{name}_Roof", parent=name) if dmg < 2 else None

    hw, hl, H = box.hw, box.hl, box.height
    plat_w = 2.6  # raised timber loading dock along +X rail flank
    shed_x0 = -hw
    shed_x1 = hw - plat_w
    shed_cx = 0.5 * (shed_x0 + shed_x1)
    shed_w = shed_x1 - shed_x0
    eave_h = 6.4
    ridge_h = H - 1.0  # ridge 10.0 m; brick stove chimney rises to exact H (11.0 m)

    # Raised timber loading dock platform along +X rail side
    walls.style(kind=ASHLAR)
    walls.box((shed_x1 + plat_w * 0.5, 0.0, 0.55), (plat_w, box.length - 0.8, 1.10), "Stone")
    walls.style(kind=0)
    walls.box((shed_x1 + plat_w * 0.5, 0.0, 1.18), (plat_w + 0.08, box.length - 0.6, 0.18), "Wood")
    # Brick shed body + masonry base plinth + cornice
    walls.style(kind=ASHLAR)
    walls.box((shed_cx, 0.0, 0.55), (shed_w, box.length, 1.10), "Stone")
    walls.style(kind=BRICK)
    walls.box((shed_cx, 0.0, 1.1 + (eave_h - 1.1) * 0.5),
              (shed_w - 0.25, box.length - 0.25, eave_h - 1.1), "Stone")
    walls.style(kind=ASHLAR)
    walls.box((shed_cx, 0.0, eave_h - 0.22), (shed_w + 0.25, box.length + 0.25, 0.42), "Stone")

    # Stepped red-brick end gables & big arched workshop portals at +/-Y
    walls.style(kind=BRICK)
    for sy in (-1.0, 1.0):
        gy = sy * (hl - 0.28)
        g_prof = [(shed_x0, eave_h), (shed_x1, eave_h), (shed_cx, ridge_h + 0.35)]
        _extrude_y(walls, g_prof, gy - 0.28, gy + 0.28, "Stone")
        walls.style(kind=2)
        walls.box((shed_cx, sy * (hl - 0.06), 2.65), (4.6, 0.22, 4.6), "Wood")
        _glass(walls, (shed_cx, sy * (hl - 0.04)), (0.0, sy), (sy, 0.0), 3.4, eave_h + 0.6, ridge_h - 1.1)
        walls.style(kind=BRICK)

    # Rhythmic pilasters, loading bay doors (+X) & narrow workshop windows (-X)
    bays = 6
    step = (box.length - 2.2) / bays
    for sx in (-1.0, 1.0):
        wx = shed_x0 + 0.08 if sx < 0 else shed_x1 - 0.08
        for k in range(bays + 1):
            py = -hl + 1.1 + k * step
            walls.style(kind=BRICK)
            walls.box((wx, py, eave_h * 0.5), (0.52, 0.68, eave_h), "Stone")
            if k < bays:
                wy = py + step * 0.5
                if sx > 0 and k in (1, 3, 4):
                    walls.style(kind=2)
                    walls.box((wx + 0.06, wy, 3.05), (0.18, 3.2, 3.7), "Wood")
                else:
                    _glass(walls, (wx + sx * 0.06, wy), (sx, 0.0), (0.0, sx), 2.4, 2.2, 5.1)

    # Dark anthracite slate pitched roof, cantilevered platform canopy, vents & brick chimney!
    if dmg < 2:
        roof.style(kind=SLATE)
        if dmg == 0:
            roof.face(roof.verts([(shed_x1, -hl, eave_h), (shed_x1, hl, eave_h),
                                  (shed_cx, hl, ridge_h), (shed_cx, -hl, ridge_h)]), "Roof")
            roof.face(roof.verts([(shed_x0, hl, eave_h), (shed_x0, -hl, eave_h),
                                  (shed_cx, -hl, ridge_h), (shed_cx, hl, ridge_h)]), "Roof")
            # Overhanging slate loading canopy over +X platform
            roof.face(roof.verts([(shed_x1, -hl + 0.4, eave_h - 0.5), (shed_x1, hl - 0.4, eave_h - 0.5),
                                  (hw, hl - 0.4, eave_h - 1.35), (hw, -hl + 0.4, eave_h - 1.35)]), "Roof")
            roof.style(kind=DARK_METAL)
            for k in range(bays + 1):
                py = -hl + 1.1 + k * step
                _beam(roof, (shed_x1, py, eave_h - 2.2), (hw - 0.15, py, eave_h - 1.35), 0.14, "Metal")
            # 4 iron ridge ventilators + stout brick stove chimney reaching exact H
            for vy in (-hl * 0.62, -hl * 0.22, hl * 0.22, hl * 0.62):
                roof.cylinder((shed_cx, vy, ridge_h - 0.15), (shed_cx, vy, ridge_h + 0.65),
                              0.42, 0.34, seg=6, mat="Metal")
            walls.style(kind=BRICK)
            walls.box((shed_cx - 1.6, -hl * 0.42, 0.5 * (eave_h + H)), (1.45, 1.45, H - eave_h), "Stone")
            walls.style(kind=DARK_METAL)
            walls.box((shed_cx - 1.6, -hl * 0.42, H - 0.12), (1.62, 1.62, 0.24), "Metal")
        else:
            for y0, y1 in ((-hl, -hl * 0.18), (hl * 0.26, hl)):
                roof.face(roof.verts([(shed_x1, y0, eave_h), (shed_x1, y1, eave_h),
                                      (shed_cx, y1, ridge_h), (shed_cx, y0, ridge_h)]), "Roof")
                roof.face(roof.verts([(shed_x0, y1, eave_h), (shed_x0, y0, eave_h),
                                      (shed_cx, y0, ridge_h), (shed_cx, y1, ridge_h)]), "Roof")
            roof.style(kind=DARK_METAL)
            for ty in (-hl * 0.08, hl * 0.08, hl * 0.20):
                _beam(roof, (shed_x0, ty, eave_h), (shed_cx, ty, ridge_h), 0.26, "Metal")
                _beam(roof, (shed_x1, ty, eave_h), (shed_cx, ty, ridge_h), 0.26, "Metal")

    if dmg > 0:
        _cut(walls, 0, eave_h * (0.86 if dmg == 1 else 0.44), (-0.09, 0.08))
        deb = model.mb(f"{name}_Debris", parent=name)
        deb.style(kind=BRICK)
        for _ in range(7 if dmg == 1 else 14):
            deb.blob((r.uniform(-hw * 0.72, hw * 0.72), r.uniform(-hl * 0.75, hl * 0.75), 0.0),
                     (r.uniform(0.8, 1.7), r.uniform(0.8, 1.7), r.uniform(0.5, 1.4)),
                     "Stone", seg=6, rings=2, rng=r, rough=0.35, flat_bottom=0.0, smooth=False)


# -- 19. Industrial City Townhouse & Dramatic Jagged 2-3 Storey Ruin (Prompt 267) ------


@env_part("ruin_industrial")
def ruin_industrial(model, name, p, box):
    """Ornate 4-to-5-storey European Gründerzeit urban townhouse & dramatic jagged
    hollow ruin block (22 x 14 x 18.6-21.4 m, prompt 267):
    Three bespoke European architectural facade styles (`style` param):
    - `risalit` (`env_ruin_industrial_a`, red brick + warm sandstone): projecting
      central risalit (Mittelrisalit) with sandstone pediment gable (Zwerchgiebel),
      corner quoins, shopfront ground floor + grand arched portal, 2nd-floor
      wrought-iron balcony, 3D window sills & pediment lintels, steep hipped slate
      roof with dormers & twin capped chimneys.
    - `mansard` (`env_ruin_industrial_b`, warm ochre plaster + spalling brick):
      grand 5-storey Parisian/Berlin boulevard tenement with twin full-width
      corbelled wrought-iron balconies (2nd & 4th floor), fluted facade pilasters,
      shopfronts & arched doorway, steep two-tier slate mansard roof with 4
      sandstone-framed pedimented dormers per side & iron ridge cresting.
    - `stepped` (`env_ruin_industrial_c`, dark brick + weathered grey stone):
      Hanseatic/North-European industrial merchant block with iconic 5-step
      crow-step gables (Treppengiebel) at both ends, full-height vertical brick
      pilaster ribs (Lisenen), arched merchant hoist gable dormer with iron hoist
      beam, Juliet balcony & heavy stone window hoods."""
    r = rng(p.get("seed", 2671))
    dmg = p.get("damage", 0)
    style = p.get("style", "risalit")
    wall_mat = p.get("wall_mat", "Stone")
    wall_kind = p.get("wall_kind", BRICK)
    model.group(name)
    walls = model.mb(f"{name}_Walls", parent=name)

    SHOP = 103.0
    hw, hl, H = box.hw, box.hl, box.height
    # Inset main wall face by 0.65 m along X so balconies, risalit, pilasters & cornices
    # project vividly in 3D while staying cleanly inside [-hw, +hw] x [-hl, +hl]!
    hw_b = hw - 0.65
    hl_b = hl - 0.30
    w_b = hw_b * 2.0
    l_b = hl_b * 2.0

    eave_h = (H - 5.2) if style == "mansard" else max(10.0, H - 4.7)
    ridge_h = H - 0.75
    n_upper = max(3, int(round((eave_h - 3.7) / 3.1)))
    upper_step = (eave_h - 4.0) / n_upper
    win_bands = [(0.75, 3.15)]
    spandrels = [(0.0, 1.30)]
    sills = [1.30]
    for fi in range(n_upper):
        fz_base = 3.70 + fi * upper_step
        spandrels.append((fz_base - 0.28, fz_base + 0.62))
        sills.append(fz_base + 0.62)
        win_bands.append((fz_base + 0.52, min(eave_h - 0.65, fz_base + upper_step - 0.58)))

    def _add_balcony(sx, y_center, span_y, z_floor, depth=0.62):
        """Corbelled sandstone balcony deck + crisp dark wrought-iron railing."""
        bx = sx * (hw_b + depth * 0.5)
        walls.style(kind=ASHLAR)
        walls.box((bx, y_center, z_floor), (depth, span_y, 0.28), "Stone")
        # Rhythmic stone corbel brackets under balcony slab
        n_corb = max(2, int(round(span_y / 2.6)) + 1)
        for ci in range(n_corb):
            cy = y_center - span_y * 0.44 + ci * (span_y * 0.88 / max(1, n_corb - 1))
            walls.box((sx * (hw_b + depth * 0.36), cy, z_floor - 0.28), (depth * 0.68, 0.26, 0.36), "Stone")
        # Wrought-iron balustrade: dark metal outer rail, top handrail & end returns
        rail_h = 0.96
        rx_out = sx * (hw_b + depth - 0.06)
        walls.style(kind=DARK_METAL)
        walls.box((rx_out, y_center, z_floor + 0.14 + rail_h * 0.5), (0.09, span_y, rail_h), "Metal")
        walls.box((rx_out, y_center, z_floor + 0.14 + rail_h), (0.14, span_y + 0.08, 0.10), "Metal")
        for sy_e in (-1.0, 1.0):
            walls.box((bx, y_center + sy_e * (span_y * 0.5 - 0.05), z_floor + 0.14 + rail_h * 0.5),
                      (depth, 0.09, rail_h), "Metal")

    def _add_stepped_gable(mb_target, sy, z_base, z_peak, half_w_base, mat_body, kind_body):
        """Iconic 5-step Hanseatic/Flemish crow-step gable (Treppengiebel) with stone caps."""
        gy = sy * (hl_b - 0.36)
        steps = 5
        dh = (z_peak - z_base) / steps
        for si in range(steps):
            z0 = z_base + si * dh
            z1 = z0 + dh
            sw = half_w_base * 2.0 * (1.0 - si / (steps + 0.35))
            mb_target.style(kind=kind_body)
            mb_target.box((0.0, gy, 0.5 * (z0 + z1)), (sw, 0.72, dh + 0.04), mat_body)
            mb_target.style(kind=ASHLAR)
            mb_target.box((0.0, gy, z1 + 0.08), (sw + 0.24, 0.92, 0.20), "Stone")
        # Iron finial at peak
        mb_target.style(kind=DARK_METAL)
        mb_target.cylinder((0.0, gy, z_peak), (0.0, gy, min(H, z_peak + 1.15)), 0.11, 0.04, seg=6, mat="Metal")

    if dmg == 2:
        # DRAMATIC 4-TO-5 STOREY ORNATE JAGGED HOLLOW FACADE RUIN SHELL!
        t = 0.80
        def _pierced_wall(x0, y0, x1, y1, bay_heights, nx, ny):
            nb = len(bay_heights)
            dx, dy = (x1 - x0) / nb, (y1 - y0) / nb
            seg_len = math.hypot(dx, dy)
            ux, uy = dx / seg_len, dy / seg_len
            for i, bh in enumerate(bay_heights):
                bx0, by0 = x0 + i * dx, y0 + i * dy
                bx1, by1 = bx0 + dx, by0 + dy
                mx, my = 0.5 * (bx0 + bx1), 0.5 * (by0 + by1)
                pier_w = seg_len * 0.34
                walls.style(kind=wall_kind)
                for p_off in (-seg_len * 0.33, seg_len * 0.33):
                    walls.oriented_box((mx + ux * p_off, my + uy * p_off, bh * 0.5),
                                       (ux, uy, 0.0), (nx, ny, 0.0), (pier_w, t, bh), wall_mat)
                for z0, z1 in spandrels:
                    if bh > z0 + 0.4:
                        zt = min(bh, z1)
                        walls.oriented_box((mx, my, 0.5 * (z0 + zt)),
                                           (ux, uy, 0.0), (nx, ny, 0.0), (seg_len + 0.04, t, zt - z0), wall_mat)
                # Protruding sandstone window sills & lintel hoods right on the ruined shell!
                walls.style(kind=ASHLAR)
                for zs in sills:
                    if bh > zs + 0.65:
                        walls.oriented_box((mx + nx * 0.12, my + ny * 0.12, zs),
                                           (ux, uy, 0.0), (nx, ny, 0.0), (seg_len * 0.62, t + 0.24, 0.24), "Stone")
                    if bh > zs + 2.55:
                        walls.oriented_box((mx + nx * 0.14, my + ny * 0.14, zs + 2.30),
                                           (ux, uy, 0.0), (nx, ny, 0.0), (seg_len * 0.68, t + 0.28, 0.28), "Stone")

        _pierced_wall(-hw_b + t * 0.5, -hl_b + t * 0.5, -hw_b + t * 0.5, hl_b - t * 0.5,
                      [eave_h * f for f in (0.98, 0.86, 0.64, 0.42, 0.30)], -1.0, 0.0)
        _pierced_wall(hw_b - t * 0.5, -hl_b + t * 0.5, hw_b - t * 0.5, hl_b - t * 0.5,
                      [eave_h * f for f in (1.03, 0.94, 0.76, 0.54, 0.68)], 1.0, 0.0)
        _pierced_wall(-hw_b + t * 0.5, -hl_b + t * 0.5, hw_b - t * 0.5, -hl_b + t * 0.5,
                      [eave_h * f for f in (1.00, 1.12, 1.04)], 0.0, -1.0)
        _pierced_wall(-hw_b + t * 0.5, hl_b - t * 0.5, hw_b - t * 0.5, hl_b - t * 0.5,
                      [eave_h * f for f in (0.28, 0.38, 0.64)], 0.0, 1.0)

        # Surviving ornate corner sandstone quoins, ground belt & broken balcony stub!
        walls.style(kind=ASHLAR)
        for sx, sy, ch in ((-1, -1, eave_h * 0.98), (1, -1, eave_h * 1.02), (1, 1, eave_h * 0.66), (-1, 1, eave_h * 0.28)):
            walls.box((sx * (hw_b + 0.04), sy * (hl_b + 0.04), ch * 0.5), (0.95, 0.95, ch), "Stone")
        walls.box((hw_b + 0.06, -hl_b * 0.25, 3.68), (0.36, l_b * 0.68, 0.38), "Stone")
        if style in ("risalit", "mansard"):
            _add_balcony(1.0, -hl_b * 0.32, 6.2, 3.72, depth=0.58)
        if style == "stepped":
            _add_stepped_gable(walls, -1.0, eave_h, min(H - 0.5, eave_h + 3.6), hw_b, wall_mat, wall_kind)

        # Burnt multi-storey interior partition wall & towering brick chimney breast
        walls.style(kind=BRICK)
        walls.box((0.0, -hl_b * 0.18, eave_h * 0.36), (w_b - 2.0, 0.58, eave_h * 0.72), "Stone")
        walls.box((hw_b * 0.28, -hl_b * 0.18, eave_h * 0.52), (1.7, 1.5, eave_h * 1.04), "Stone")

        # Charred collapsed floor joists & angled fallen roof trusses (`Wood kind=3`)
        walls.style(kind=3)
        for ry in (-hl_b * 0.72, -hl_b * 0.48, -hl_b * 0.28, hl_b * 0.10, hl_b * 0.42):
            _beam(walls, (-hw_b + 0.85, ry, eave_h * 0.66 if ry < 0 else eave_h * 0.32),
                  (hw_b - 0.85, ry + 0.6, eave_h * 0.34 if ry < 0 else eave_h * 0.50), 0.32, "Wood")
        _beam(walls, (-hw_b * 0.4, -hl_b + 0.85, eave_h * 0.98), (-hw_b * 0.2, -hl_b * 0.35, eave_h * 0.32), 0.30, "Wood")
        _beam(walls, (hw_b * 0.4, -hl_b + 0.85, eave_h * 1.00), (hw_b * 0.25, -hl_b * 0.25, eave_h * 0.36), 0.30, "Wood")
        _beam(walls, (0.0, -hl_b + 0.85, eave_h * 1.08), (-0.4, -hl_b * 0.42, eave_h * 0.40), 0.34, "Wood")

        # Rich multi-tone ochre-sandstone & brick rubble cones inside the hollow ruin shell
        deb = model.mb(f"{name}_Debris", parent=name)
        for idx_r in range(14):
            rx = r.uniform(-hw_b * 0.68, hw_b * 0.68)
            ry = r.uniform(-hl_b * 0.68, hl_b * 0.68)
            deb.style(kind=ASHLAR if (idx_r % 2 == 0) else BRICK)
            h_cone = r.uniform(1.8, 4.2) if abs(ry) < hl_b * 0.45 else r.uniform(1.0, 2.6)
            deb.blob((rx, ry, 0.0), (r.uniform(1.8, 3.0), r.uniform(2.0, 3.4), h_cone),
                     "Stone", seg=7, rings=2, rng=r, rough=0.38, flat_bottom=0.0, smooth=False)
        deb.style(kind=3)
        for _ in range(5):
            px, py = r.uniform(-hw_b * 0.55, hw_b * 0.55), r.uniform(-hl_b * 0.55, hl_b * 0.55)
            _beam(deb, (px - 1.2, py - 0.8, 1.6), (px + 1.4, py + 0.9, 3.0), 0.24, "Wood")
        return

    # INTACT or DAMAGED ORNATE 4-TO-5 STOREY EUROPEAN GRÜNDERZEIT TOWNHOUSE
    roof = model.mb(f"{name}_Roof", parent=name)
    # 1. Rusticated Sandstone Ground Floor Base + Upper Masonry Body (solid on Intact, hollow shell on Damaged!)
    if dmg == 1:
        wt = 0.80
        walls.style(kind=ASHLAR)
        walls.box((0.0, 0.0, 1.85), (w_b, l_b, 3.70), "Stone")
        walls.style(kind=wall_kind)
        h_up = eave_h - 3.70
        cz_up = 3.70 + h_up * 0.5
        for sx in (-1.0, 1.0):
            walls.box((sx * (hw_b - wt * 0.5), 0.0, cz_up), (wt, l_b, h_up), wall_mat)
        for sy in (-1.0, 1.0):
            walls.box((0.0, sy * (hl_b - wt * 0.5), cz_up), (w_b, wt, h_up), wall_mat)
        walls.style(kind=3)
        walls.box((0.0, 0.0, eave_h - 3.3), (w_b - 1.6, l_b - 1.6, 0.35), "Wood")
        walls.style(kind=BRICK)
        walls.box((0.0, 0.2, eave_h - 1.9), (w_b - 1.8, 0.45, 2.8), "Stone")
    else:
        walls.style(kind=ASHLAR)
        walls.box((0.0, 0.0, 1.85), (w_b, l_b, 3.70), "Stone")
        walls.style(kind=wall_kind)
        walls.box((0.0, 0.0, 3.70 + (eave_h - 3.70) * 0.5), (w_b - 0.16, l_b - 0.16, eave_h - 3.70), wall_mat)

    # 2. Architectural Relief: Corner Sandstone Quoins, Belt Cornices, Projecting Risalit & Pilasters!
    walls.style(kind=ASHLAR)
    # Base plinth skirt, ground-floor belt course, mid-storey molding & bold corbelled eaves cornice
    walls.box((0.0, 0.0, 0.45), (w_b + 0.28, l_b + 0.24, 0.90), "Stone")
    walls.box((0.0, 0.0, 3.72), (w_b + 0.42, l_b + 0.34, 0.42), "Stone")
    walls.box((0.0, 0.0, 3.72 + upper_step * 2.0), (w_b + 0.32, l_b + 0.26, 0.30), "Stone")
    if dmg == 0:
        walls.box((0.0, 0.0, eave_h - 0.26), (w_b + 0.68, l_b + 0.52, 0.54), "Stone")
        walls.box((0.0, 0.0, eave_h - 0.64), (w_b + 0.42, l_b + 0.32, 0.26), "Stone")
    # 4 vertical corner sandstone quoin piers running full facade height!
    for sx in (-1.0, 1.0):
        for sy in (-1.0, 1.0):
            walls.box((sx * (hw_b + 0.04), sy * (hl_b + 0.02), eave_h * 0.5), (0.90, 0.90, eave_h), "Stone")

    # Projecting Central Risalit (`Mittelrisalit`) on `risalit` style!
    ris_w = 7.4
    ris_proj = 0.42 if style == "risalit" else 0.0
    if style == "risalit":
        for sx in (-1.0, 1.0):
            walls.style(kind=ASHLAR)
            walls.box((sx * (hw_b + ris_proj * 0.5), 0.0, 1.85), (ris_proj, ris_w, 3.70), "Stone")
            walls.style(kind=wall_kind)
            walls.box((sx * (hw_b + ris_proj * 0.5), 0.0, 3.70 + (eave_h - 3.70) * 0.5),
                      (ris_proj, ris_w - 0.12, eave_h - 3.70), wall_mat)
            walls.style(kind=ASHLAR)
            for py_r in (-ris_w * 0.5 + 0.35, ris_w * 0.5 - 0.35):
                walls.box((sx * (hw_b + ris_proj + 0.06), py_r, eave_h * 0.5), (0.42, 0.72, eave_h), "Stone")
            # Triangular stepped sandstone pediment (`Zwerchgiebel`) crowning the central risalit!
            if dmg == 0:
                for gi in range(3):
                    gz0 = eave_h + gi * 0.92
                    gw = (ris_w + 0.3) * (1.0 - gi * 0.28)
                    walls.box((sx * (hw_b + ris_proj * 0.5), 0.0, gz0 + 0.46), (0.65, gw, 0.94), "Stone")

    # Full-height vertical brick/stone pilaster ribs (`Lisenen`) on `stepped` & `mansard` styles!
    n_bays = 6
    bay_span = (l_b - 2.4) / n_bays
    if style in ("stepped", "mansard"):
        for sx in (-1.0, 1.0):
            for bi in range(n_bays + 1):
                py_p = -hl_b + 1.2 + bi * bay_span
                walls.style(kind=ASHLAR if (style == "mansard" or bi in (0, 2, 4, 6)) else wall_kind)
                walls.box((sx * (hw_b + 0.14), py_p, eave_h * 0.5),
                          (0.36, 0.54 if style == "stepped" else 0.42, eave_h),
                          "Stone" if (style == "mansard" or bi in (0, 2, 4, 6)) else wall_mat)

    # 3. Ground-Floor European Shopfronts (`SHOP`), Grand Recessed Portal & 4-5 Storeys of Framed Windows!
    top_band_z0 = win_bands[-1][0] - 0.2
    for sx in (-1.0, 1.0):
        for k in range(n_bays):
            wy = -hl_b + 1.2 + (k + 0.5) * bay_span
            on_ris = (style == "risalit" and abs(wy) < ris_w * 0.48)
            face_x = sx * (hw_b + (ris_proj if on_ris else 0.0))
            # Ground floor: grand recessed dark oak carriage portal in center bay, European `SHOP` displays in others!
            if k == 2:
                walls.style(kind=3)
                walls.box((face_x - sx * 0.04, wy, 1.65), (0.28, 2.0, 3.30), "Wood")
                walls.style(kind=ASHLAR)
                for jp in (-1.12, 1.12):
                    walls.box((face_x + sx * 0.12, wy + jp, 1.75), (0.34, 0.36, 3.50), "Stone")
                walls.box((face_x + sx * 0.16, wy, 3.38), (0.42, 2.75, 0.42), "Stone")
            else:
                _glass(walls, (face_x + sx * 0.05, wy), (sx, 0.0), (0.0, sx), bay_span * 0.68, 0.72, 3.18, code=SHOP)
            # Upper storeys: multi-pane `SASH` windows + 3D projecting sandstone sills & classical lintel hoods!
            for fi, (z0, z1) in enumerate(win_bands[1:], start=1):
                if dmg == 1 and k in (2, 3) and z0 >= top_band_z0:
                    walls.style(kind=3)
                    walls.box((face_x + sx * 0.04, wy, 0.5 * (z0 + z1)), (0.16, 1.55, z1 - z0), "Wood")
                else:
                    _glass(walls, (face_x + sx * 0.05, wy), (sx, 0.0), (0.0, sx), 1.58, z0, z1, code=SASH)
                walls.style(kind=ASHLAR)
                # Protruding window sill
                walls.box((face_x + sx * 0.12, wy, z0 - 0.10), (0.28, 1.88, 0.20), "Stone")
                # Classical projecting lintel hood (extra-bold pediment hood on 2nd-floor Beletage!)
                hood_d = 0.36 if fi == 1 else 0.24
                hood_h = 0.32 if fi == 1 else 0.22
                walls.box((face_x + sx * (hood_d * 0.5), wy, z1 + hood_h * 0.5), (hood_d, 2.04, hood_h), "Stone")

    # End gable facades (+/-Y): 3 bays of framed sash windows + sills & lintels
    for sy in (-1.0, 1.0):
        for k in range(3):
            wx = -hw_b + 2.1 + k * ((w_b - 4.2) / 2.0)
            for z0, z1 in win_bands:
                _glass(walls, (wx, sy * (hl_b + 0.04)), (0.0, sy), (sy, 0.0), 1.55, z0, z1, code=SASH)
                walls.style(kind=ASHLAR)
                walls.box((wx, sy * (hl_b + 0.10), z0 - 0.10), (1.82, 0.24, 0.18), "Stone")
                walls.box((wx, sy * (hl_b + 0.11), z1 + 0.12), (1.92, 0.26, 0.22), "Stone")

    # 4. Wrought-Iron Street Balconies (`risalit`: 2nd floor center; `mansard`: full-width 2nd & 4th; `stepped`: Juliet!)
    bal_z1 = win_bands[1][0] - 0.20
    if style == "risalit":
        for sx in (-1.0, 1.0):
            _add_balcony(sx, 0.0, ris_w + 0.3, bal_z1, depth=0.62)
    elif style == "mansard":
        bal_z3 = win_bands[min(3, len(win_bands) - 1)][0] - 0.20
        for sx in (-1.0, 1.0):
            _add_balcony(sx, 0.0, l_b - 1.6, bal_z1, depth=0.62)
            _add_balcony(sx, 0.0, l_b - 1.6, bal_z3, depth=0.58)
    else:
        for sx in (-1.0, 1.0):
            _add_balcony(sx, 0.0, 4.6, bal_z1, depth=0.54)

    # 5. Bespoke Roof Architecture (`risalit` hip + dormers, `mansard` 2-tier slate + 4 dormers, `stepped` crow-step gables!)
    roof.style(kind=SLATE)
    if dmg == 0:
        if style == "mansard":
            # Classic steep 2-tier Parisian mansard roof!
            m_in = 1.65
            m_h = eave_h + 3.45
            d_h = H - 0.85
            # Steep lower mansard slopes (4 sides)
            roof.face(roof.verts([(hw_b + 0.2, -hl_b - 0.15, eave_h), (hw_b + 0.2, hl_b + 0.15, eave_h),
                                  (hw_b - m_in, hl_b - m_in, m_h), (hw_b - m_in, -hl_b + m_in, m_h)]), "Roof")
            roof.face(roof.verts([(-hw_b - 0.2, hl_b + 0.15, eave_h), (-hw_b - 0.2, -hl_b - 0.15, eave_h),
                                  (-hw_b + m_in, -hl_b + m_in, m_h), (-hw_b + m_in, hl_b - m_in, m_h)]), "Roof")
            roof.face(roof.verts([(-hw_b - 0.2, -hl_b - 0.15, eave_h), (hw_b + 0.2, -hl_b - 0.15, eave_h),
                                  (hw_b - m_in, -hl_b + m_in, m_h), (-hw_b + m_in, -hl_b + m_in, m_h)]), "Roof")
            roof.face(roof.verts([(hw_b + 0.2, hl_b + 0.15, eave_h), (-hw_b - 0.2, hl_b + 0.15, eave_h),
                                  (-hw_b + m_in, hl_b - m_in, m_h), (hw_b - m_in, hl_b - m_in, m_h)]), "Roof")
            # Low-pitched upper slate/zinc deck
            roof.face(roof.verts([(hw_b - m_in, -hl_b + m_in, m_h), (hw_b - m_in, hl_b - m_in, m_h),
                                  (0.0, hl_b - m_in - 1.5, d_h), (0.0, -hl_b + m_in + 1.5, d_h)]), "Roof")
            roof.face(roof.verts([(-hw_b + m_in, hl_b - m_in, m_h), (-hw_b + m_in, -hl_b + m_in, m_h),
                                  (0.0, -hl_b + m_in + 1.5, d_h), (0.0, hl_b - m_in - 1.5, d_h)]), "Roof")
            roof.face(roof.verts([(-hw_b + m_in, -hl_b + m_in, m_h), (hw_b - m_in, -hl_b + m_in, m_h),
                                  (0.0, -hl_b + m_in + 1.5, d_h)]), "Roof")
            roof.face(roof.verts([(hw_b - m_in, hl_b - m_in, m_h), (-hw_b + m_in, hl_b - m_in, m_h),
                                  (0.0, hl_b - m_in - 1.5, d_h)]), "Roof")
            # 4 ornate sandstone-framed mansard dormers with real glazed windows per street side!
            for sx in (-1.0, 1.0):
                for dy in (-hl_b * 0.66, -hl_b * 0.22, hl_b * 0.22, hl_b * 0.66):
                    dx_d = sx * (hw_b - 0.85)
                    roof.style(kind=ASHLAR)
                    roof.box((dx_d, dy, eave_h + 1.45), (1.45, 1.95, 2.25), "Stone")
                    _glass(roof, (dx_d + sx * 0.75, dy), (sx, 0.0), (0.0, sx), 1.25, eave_h + 0.65, eave_h + 2.20, code=SASH)
                    roof.style(kind=SLATE)
                    _pyramid(roof, dx_d, dy, 0.88, eave_h + 2.55, eave_h + 3.55, "Roof", half_y=1.10)
            # Decorative dark-iron roof cresting + 3 capped brick/sandstone chimneys reaching exact H!
            roof.style(kind=DARK_METAL)
            roof.box((0.0, 0.0, d_h + 0.22), (0.18, l_b - 2 * m_in - 3.0, 0.45), "Metal")
            for cy in (-hl_b * 0.56, 0.0, hl_b * 0.56):
                walls.style(kind=BRICK)
                walls.box((0.0, cy, 0.5 * (d_h - 0.8 + H - 0.22)), (1.35, 1.35, H - d_h + 0.58), "Stone")
                walls.style(kind=ASHLAR)
                walls.box((0.0, cy, H - 0.11), (1.58, 1.58, 0.22), "Stone")
        elif style == "stepped":
            # Steep pitched slate gable roof framed by iconic 5-step crow-step gables (`Treppengiebel`)!
            roof.face(roof.verts([(hw_b + 0.2, -hl_b, eave_h), (hw_b + 0.2, hl_b, eave_h),
                                  (0.0, hl_b, ridge_h), (0.0, -hl_b, ridge_h)]), "Roof")
            roof.face(roof.verts([(-hw_b - 0.2, hl_b, eave_h), (-hw_b - 0.2, -hl_b, eave_h),
                                  (0.0, -hl_b, ridge_h), (0.0, hl_b, ridge_h)]), "Roof")
            for sy in (-1.0, 1.0):
                _add_stepped_gable(walls, sy, eave_h, ridge_h + 0.5, hw_b + 0.15, wall_mat, wall_kind)
            # Central merchant hoist gable dormers (`Ladeluke`) with projecting iron hoist beam on +/-X!
            for sx in (-1.0, 1.0):
                dx_d = sx * (hw_b * 0.56)
                walls.style(kind=wall_kind)
                walls.box((dx_d, 0.0, eave_h + 1.65), (2.2, 2.8, 2.9), wall_mat)
                walls.style(kind=3)
                walls.box((dx_d + sx * 1.12, 0.0, eave_h + 1.45), (0.14, 1.65, 2.2), "Wood")
                roof.style(kind=SLATE)
                _pyramid(roof, dx_d, 0.0, 1.3, eave_h + 3.1, eave_h + 4.2, "Roof", half_y=1.6)
                walls.style(kind=DARK_METAL)
                _beam(walls, (dx_d, 0.0, eave_h + 2.85), (sx * (hw_b + 0.55), 0.0, eave_h + 2.85), 0.18, "Metal")
            # Twin stone-capped dark-brick chimneys reaching exact H!
            for cy in (-hl_b * 0.45, hl_b * 0.45):
                walls.style(kind=BRICK)
                walls.box((0.0, cy, 0.5 * (ridge_h - 1.0 + H - 0.22)), (1.42, 1.42, H - ridge_h + 0.78), "Stone")
                walls.style(kind=ASHLAR)
                walls.box((0.0, cy, H - 0.11), (1.66, 1.66, 0.22), "Stone")
        else:
            # `risalit`: Steep hipped slate roof + 4 ornate dormers + twin stone-capped brick chimneys!
            roof.face(roof.verts([(hw_b + 0.2, -hl_b - 0.15, eave_h), (hw_b + 0.2, hl_b + 0.15, eave_h),
                                  (0.0, hl_b - 3.0, ridge_h), (0.0, -hl_b + 3.0, ridge_h)]), "Roof")
            roof.face(roof.verts([(-hw_b - 0.2, hl_b + 0.15, eave_h), (-hw_b - 0.2, -hl_b - 0.15, eave_h),
                                  (0.0, -hl_b + 3.0, ridge_h), (0.0, hl_b - 3.0, ridge_h)]), "Roof")
            roof.face(roof.verts([(-hw_b - 0.2, -hl_b - 0.15, eave_h), (hw_b + 0.2, -hl_b - 0.15, eave_h),
                                  (0.0, -hl_b + 3.0, ridge_h)]), "Roof")
            roof.face(roof.verts([(hw_b + 0.2, hl_b + 0.15, eave_h), (-hw_b - 0.2, hl_b + 0.15, eave_h),
                                  (0.0, hl_b - 3.0, ridge_h)]), "Roof")
            for sx in (-1.0, 1.0):
                for dy in (-hl_b * 0.58, hl_b * 0.58):
                    dx_d = sx * (hw_b * 0.54)
                    roof.style(kind=ASHLAR)
                    roof.box((dx_d, dy, eave_h + 1.35), (1.85, 1.95, 1.90), "Stone")
                    _glass(roof, (dx_d + sx * 0.94, dy), (sx, 0.0), (0.0, sx), 1.15, eave_h + 0.65, eave_h + 2.00, code=SASH)
                    roof.style(kind=SLATE)
                    _pyramid(roof, dx_d, dy, 1.05, eave_h + 2.30, eave_h + 3.40, "Roof", half_y=1.10)
            roof.style(kind=DARK_METAL)
            roof.box((0.0, 0.0, ridge_h + 0.18), (0.20, l_b - 6.0, 0.36), "Metal")
            for cy in (-hl_b * 0.46, hl_b * 0.46):
                walls.style(kind=BRICK)
                walls.box((0.0, cy, 0.5 * (ridge_h - 1.0 + H - 0.22)), (1.42, 1.42, H - ridge_h + 0.78), "Stone")
                walls.style(kind=ASHLAR)
                walls.box((0.0, cy, H - 0.11), (1.66, 1.66, 0.22), "Stone")
    else:
        # Damaged: standing end roof + intact ornate front facades, middle blasted open with charred rafters!
        roof.face(roof.verts([(hw_b + 0.15, -hl_b, eave_h), (hw_b + 0.15, -hl_b * 0.22, eave_h),
                              (0.0, -hl_b * 0.22, ridge_h), (0.0, -hl_b + 3.0, ridge_h)]), "Roof")
        roof.face(roof.verts([(-hw_b - 0.15, -hl_b * 0.22, eave_h), (-hw_b - 0.15, -hl_b, eave_h),
                              (0.0, -hl_b + 3.0, ridge_h), (0.0, -hl_b * 0.22, ridge_h)]), "Roof")
        roof.face(roof.verts([(-hw_b - 0.15, -hl_b, eave_h), (hw_b + 0.15, -hl_b, eave_h),
                              (0.0, -hl_b + 3.0, ridge_h)]), "Roof")
        if style == "stepped":
            _add_stepped_gable(walls, -1.0, eave_h, ridge_h + 0.4, hw_b + 0.15, wall_mat, wall_kind)
        roof.style(kind=3)
        _beam(roof, (0.0, -hl_b * 0.22, ridge_h), (0.0, hl_b * 0.65, ridge_h - 0.6), 0.28, "Wood")
        for ry in (-hl_b * 0.08, hl_b * 0.14, hl_b * 0.36, hl_b * 0.58):
            _beam(roof, (-hw_b + 0.2, ry, eave_h), (0.0, ry, ridge_h - 0.3), 0.26, "Wood")
            _beam(roof, (hw_b - 0.2, ry, eave_h), (0.0, ry, ridge_h - 0.5 if ry > 0 else ridge_h - 0.3), 0.26, "Wood")
        _cut(walls, 0, eave_h - 0.5, (0.08, 0.12))
        deb = model.mb(f"{name}_Debris", parent=name)
        for k_d in range(6):
            deb.style(kind=ASHLAR if (k_d % 2 == 0) else BRICK)
            deb.blob((r.uniform(-hw_b * 0.65, hw_b * 0.65), r.uniform(0.0, hl_b * 0.68), 0.0),
                     (r.uniform(1.0, 2.0), r.uniform(1.0, 2.2), r.uniform(0.8, 1.8)),
                     "Stone", seg=6, rings=2, rng=r, rough=0.35, flat_bottom=0.0, smooth=False)


# -- 20. Staging Camp Flagpole (`env_flag_camp`, Prompt 268) ---------------------------


@env_part("flag_camp")
def flag_camp(model, name, p, box):
    """Tall urban staging-camp flagpole on a circular stone plinth (prompt 268):
    waving single-color bunting banner (`color_idx`: 0 Red, 1 Blue, 2 Green, 3 Yellow)
    encoded via `Canvas` UV.x = 200 + color_idx for crisp unmistakable camp markers."""
    _ = p.get("seed", 2681)
    color_idx = int(p.get("color_idx", 0))
    mb = model.mb(name)
    H = box.height
    S = min(box.hw, box.hl)

    # Stepped circular dressed-stone plinth touching z = 0 across footprint
    mb.style(kind=ASHLAR)
    mb.cylinder((0.0, 0.0, 0.0), (0.0, 0.0, 0.65), S, S * 0.88, seg=12, mat="Stone")
    mb.cylinder((0.0, 0.0, 0.65), (0.0, 0.0, 1.25), S * 0.62, S * 0.50, seg=12, mat="Stone")
    # Tall tapered dark-steel mast + gilded brass/ochre finial ball at exact H
    mb.style(kind=DARK_METAL)
    mb.cylinder((0.0, 0.0, 1.20), (0.0, 0.0, H - 0.35), 0.18, 0.08, seg=8, mat="Metal")
    mb.style(kind=OCHRE_PL)
    mb.cylinder((0.0, 0.0, H - 0.38), (0.0, 0.0, H), 0.24, 0.14, seg=8, mat="Plaster")

    # Gently waving double-sided camp banner cloth flying along +Y from mast at (0, 0)
    # With `center = "ground"`, mast & circular plinth stay at exact (0, 0) while the
    # bold 9 m x 5.6 m banner reads unmistakably even from high oblique overview!
    fly_len = max(1.4, box.length - S - 0.10)
    z_top = H - 0.70
    z_bot = z_top - min(5.6, H * 0.24)
    u_code = 200.0 + color_idx
    mb.style(kind=0)
    segs = 6
    prev_t = (0.0, 0.10, z_top)
    prev_b = (0.0, 0.10, z_bot)
    for i in range(1, segs + 1):
        f = i / segs
        fy = 0.10 + f * fly_len
        fx = math.sin(f * math.pi * 2.0) * 0.38 * f
        droop = 0.24 * (f * f)
        cur_t = (fx, fy, z_top - droop)
        cur_b = (fx, fy, z_bot - droop * 1.15)
        u0 = u_code + 0.05 + 0.85 * ((i - 1) / segs)
        u1 = u_code + 0.05 + 0.85 * f
        # Front & back faces so the flag is bright and crisp from every camera angle!
        mb.quad_uv([prev_b, cur_b, cur_t, prev_t], [(u0, 1.0), (u1, 1.0), (u1, 0.0), (u0, 0.0)],
                   "Canvas", smooth=True)
        mb.quad_uv([cur_b, prev_b, prev_t, cur_t], [(u1, 1.0), (u0, 1.0), (u0, 0.0), (u1, 0.0)],
                   "Canvas", smooth=True)
        prev_t, prev_b = cur_t, cur_b


# -- 21. Corrugated Semicircular Nissen / Quonset Hut (`env_quonset_hut`, Prompt 268) --


@env_part("quonset_hut")
def quonset_hut(model, name, p, box):
    """Authentic 1940s corrugated galvanized steel Nissen / Quonset camp hut
    (14.0 x 6.4 x 4.0 m, prompt 268): semicircular corrugated barrel vault
    (`Metal kind=GALV`), recessed timber/brick end walls with door & twin windows,
    curved structural ribs & small iron stovepipe chimney reaching H."""
    r = rng(p.get("seed", 2681))
    dmg = p.get("damage", 0)
    model.group(name)
    walls = model.mb(f"{name}_Walls", parent=name)

    hw, hl, H = box.hw, box.hl, box.height
    arch_h = H - 0.55  # 3.45 m vault crown; iron stovepipe rises to exact H (4.0 m)

    if dmg == 2:
        # Collapsed crushed corrugated sheet arch & burnt timber floor inside footprint
        walls.style(kind=CONCRETE)
        walls.box((0.0, 0.0, 0.14), (box.width, box.length, 0.28), "Stone")
        walls.style(kind=RUST)
        walls.oriented_box((0.0, -1.5, 0.72), (0.05, 0.998, 0.04), (0.998, -0.05, 0.0),
                           (box.length * 0.72, box.width * 0.82, 1.15), "Metal")
        deb = model.mb(f"{name}_Debris", parent=name)
        deb.style(kind=DARK_METAL)
        for _ in range(5):
            deb.blob((r.uniform(-hw * 0.55, hw * 0.55), r.uniform(-hl * 0.65, hl * 0.65), 0.0),
                     (r.uniform(0.6, 1.2), r.uniform(0.7, 1.4), r.uniform(0.4, 0.9)),
                     "Metal", seg=6, rings=2, rng=r, rough=0.35, flat_bottom=0.0, smooth=False)
        return

    # Concrete floor pad
    walls.style(kind=CONCRETE)
    walls.box((0.0, 0.0, 0.14), (box.width, box.length, 0.28), "Stone")

    # Semicircular corrugated barrel profile (10 segments over 180 deg)
    segs = 10
    outer_pts = []
    inner_pts = []
    for i in range(segs + 1):
        ang = math.pi * (1.0 - i / segs)
        cx = math.cos(ang) * hw
        cz = 0.24 + math.sin(ang) * (arch_h - 0.24)
        outer_pts.append((cx, cz))
        inner_pts.append((cx * 0.93, max(0.24, cz - 0.16)))
    arch_prof = outer_pts + list(reversed(inner_pts))

    walls.style(kind=GALV if dmg == 0 else RUST)
    if dmg == 0:
        _extrude_y(walls, arch_prof, -hl, hl, "Metal", smooth=True)
        # Exterior dark structural hoop ribs along barrel
        walls.style(kind=DARK_METAL)
        for ry in (-hl * 0.66, -hl * 0.22, hl * 0.22, hl * 0.66):
            _extrude_y(walls, [(x * 1.015, z + 0.03) for x, z in outer_pts] +
                       [(x * 0.98, max(0.24, z - 0.04)) for x, z in reversed(outer_pts)],
                       ry - 0.08, ry + 0.08, "Metal")
    else:
        # Damaged: middle sheets torn off exposing dark steel arch ribs
        _extrude_y(walls, arch_prof, -hl, -hl * 0.18, "Metal", smooth=True)
        _extrude_y(walls, arch_prof, hl * 0.34, hl, "Metal", smooth=True)
        walls.style(kind=DARK_METAL)
        for ry in (0.0, hl * 0.18):
            _extrude_y(walls, [(x * 1.01, z) for x, z in outer_pts] +
                       [(x * 0.95, max(0.24, z - 0.12)) for x, z in reversed(outer_pts)],
                       ry - 0.09, ry + 0.09, "Metal")

    # Recessed timber/olive-wood end bulkheads with central door & twin small windows
    for sy in (-1.0, 1.0):
        ey = sy * (hl - 0.35)
        walls.style(kind=2)
        _extrude_y(walls, outer_pts, ey - 0.12, ey + 0.12, "Wood")
        walls.style(kind=3)
        walls.box((0.0, ey + sy * 0.14, 1.25), (1.15, 0.10, 2.05), "Wood")
        for wx in (-1.55, 1.55):
            _glass(walls, (wx, ey + sy * 0.15), (0.0, sy), (sy, 0.0), 0.95, 1.15, 2.05)

    # Small iron stovepipe chimney reaching exact H = 4.0 m
    if dmg == 0:
        walls.style(kind=DARK_METAL)
        walls.cylinder((0.8, hl * 0.45, arch_h - 0.35), (0.8, hl * 0.45, H), 0.14, 0.13, seg=8, mat="Metal")
        walls.cylinder((0.8, hl * 0.45, H - 0.08), (0.8, hl * 0.45, H), 0.24, 0.16, seg=8, mat="Metal")


# -- 22. Harbor Quay Cargo Clusters (`env_harbor_cargo`, Prompt 268) -------------------


@env_part("harbor_cargo")
def harbor_cargo(model, name, p, box):
    """Dense harbor quay & staging-camp cargo prop cluster (8.0 x 5.0 x 2.6 m,
    prompt 268) in 3 distinct variants:
    - `crates`: tiered wooden supply crates on pallets, canvas tarp & cable reel;
    - `barrels`: battery of upright & horizontal metal oil drums under canvas cover;
    - `timber`: stacked timber logs, steel I-beams & a small wheeled quay handcart."""
    _ = p.get("seed", 2686)
    variant = p.get("variant", "crates")
    mb = model.mb(name)
    hw, hl, H = box.hw, box.hl, box.height

    # Low timber pallet/dunnage base touching z = 0 cleanly across footprint
    mb.style(kind=0)
    mb.box((0.0, 0.0, 0.08), (box.width * 0.94, box.length * 0.94, 0.16), "Wood")

    if variant == "barrels":
        # Upright & horizontal metal oil drums + tarped pallet stack
        for row_i, by in enumerate((-hl * 0.56, -hl * 0.20, hl * 0.18)):
            for col_i, bx in enumerate((-hw * 0.62, -hw * 0.22, hw * 0.18)):
                mb.style(kind=DARK_METAL if (row_i + col_i) % 2 == 0 else RUST)
                mb.cylinder((bx, by, 0.16), (bx, by, 1.18), 0.34, 0.34, seg=10, mat="Metal")
        # Second tier drums stacked in center
        mb.style(kind=GALV)
        for bx in (-hw * 0.42, 0.0):
            mb.cylinder((bx, -hl * 0.38, 1.18), (bx, -hl * 0.38, 2.18), 0.33, 0.33, seg=10, mat="Metal")
        # Horizontal drums cradled on right side
        mb.style(kind=RUST)
        for bz in (0.52, 1.18):
            mb.cylinder((hw * 0.48, hl * 0.15, bz), (hw * 0.48, hl * 0.78, bz), 0.34, 0.34, seg=10, mat="Metal")
        # Tarped supply crate pile peaking to H
        mb.style(kind=0)
        mb.box((-hw * 0.18, hl * 0.60, 0.16 + (H - 0.16) * 0.5), (2.4, 2.2, H - 0.16), "Canvas")
        return

    if variant == "timber":
        # Stacked debarked timber logs on left (-X)
        mb.style(kind=0)
        for lz, xs in ((0.42, (-hw * 0.66, -hw * 0.32, 0.02)), (0.94, (-hw * 0.50, -hw * 0.16)), (1.44, (-hw * 0.33,))):
            for lx in xs:
                mb.cylinder((lx, -hl * 0.88, lz), (lx, hl * 0.82, lz), 0.28, 0.26, seg=8, mat="Bark")
        # Stacked rusted steel girders + small wheeled harbor quay cart (+X)
        mb.style(kind=RUST)
        for gz in (0.36, 0.72):
            mb.box((hw * 0.46, -hl * 0.32, gz), (1.35, hl * 1.12, 0.28), "Metal")
        # Quay handcart loaded with crate peaking to H
        mb.style(kind=DARK_METAL)
        for sx in (hw * 0.22, hw * 0.76):
            for sy in (hl * 0.25, hl * 0.72):
                mb.cylinder((sx - 0.06, sy, 0.36), (sx + 0.06, sy, 0.36), 0.36, 0.36, seg=8, mat="Metal")
        mb.style(kind=2)
        mb.box((hw * 0.49, hl * 0.48, 0.72), (1.35, 2.2, 0.18), "Wood")
        mb.style(kind=1)
        mb.box((hw * 0.49, hl * 0.48, 0.81 + (H - 0.81) * 0.5), (1.15, 1.85, H - 0.81), "Wood")
        return

    # Default 'crates': tiered wooden shipping crates, tarpaulin bundle & big wooden cable drum!
    mb.style(kind=1)
    mb.box((-hw * 0.38, -hl * 0.44, 0.88), (2.1, 2.4, 1.44), "Wood")
    mb.box(( hw * 0.34, -hl * 0.32, 0.76), (1.8, 2.2, 1.20), "Wood")
    mb.style(kind=0)
    mb.box((-hw * 0.32, -hl * 0.42, 1.60 + (H - 1.60) * 0.5), (1.45, 1.65, H - 1.60), "Wood")
    # Canvas-wrapped freight bale at +Y
    mb.box((-hw * 0.25, hl * 0.42, 0.98), (2.2, 2.6, 1.64), "Canvas")
    # Big wooden industrial cable reel standing upright on +X/+Y
    mb.style(kind=2)
    mb.cylinder((hw * 0.46, hl * 0.45, 0.98), (hw * 0.82, hl * 0.45, 0.98), 0.88, 0.88, seg=12, mat="Wood")
    mb.style(kind=DARK_METAL)
    mb.cylinder((hw * 0.52, hl * 0.45, 0.98), (hw * 0.76, hl * 0.45, 0.98), 0.68, 0.68, seg=10, mat="Metal")


# -- 23. Sprawling 3D Urban Rubble & Debris Carpet (`env_rubble_patch`) ----------------


@env_part("rubble_patch")
def rubble_patch(model, name, p, box):
    """Low gritty angular 3D masonry, dark stone & charred-timber rubble carpet
    (14 x 10 x 1.1 m, blocks = none) spilling organically from ruined city blocks."""
    r = rng(p.get("seed", 2690))
    variant = p.get("variant", "brick")
    mb = model.mb(name)
    hw, hl, H = box.hw, box.hl, box.height

    # Flat gritty scree base slabs + angular broken masonry blocks (crisp, not puffy!)
    primary = BRICK if variant == "brick" else (0 if variant == "charred" else CONCRETE)
    secondary = ASHLAR if variant == "ochre" else (BRICK if variant == "charred" else 0)
    for cx, cy, sx, sy, sz, kind in [
        ( 0.0,        0.0,       hw * 1.15, hl * 1.15, H * 0.42, primary),
        (-hw * 0.38, -hl * 0.34, hw * 0.85, hl * 0.78, H * 0.52, secondary),
        ( hw * 0.36,  hl * 0.32, hw * 0.82, hl * 0.82, H * 0.48, CONCRETE),
        (-hw * 0.44,  hl * 0.42, hw * 0.65, hl * 0.62, H * 0.34, primary),
        ( hw * 0.42, -hl * 0.44, hw * 0.68, hl * 0.64, H * 0.36, 0),
    ]:
        mb.style(kind=kind)
        mb.blob((cx, cy, 0.0), (sx * 0.65, sy * 0.65, sz), "Stone", seg=6, rings=2, rng=r,
                rough=0.45, flat_bottom=0.0, smooth=False)

    # 12 crisp angular tumbled masonry wall chunks & stone blocks scattered across full footprint
    for k in range(12):
        ang = r.uniform(0.0, math.pi)
        tilt = r.uniform(-0.22, 0.22)
        bx = r.uniform(-hw * 0.82, hw * 0.82)
        by = r.uniform(-hl * 0.82, hl * 0.82)
        w_b = r.uniform(0.85, 2.2)
        d_b = r.uniform(0.45, 1.05)
        h_b = r.uniform(0.32, H * 0.88 if k < 3 else H * 0.56)
        mb.style(kind=(primary if k % 3 == 0 else (secondary if k % 3 == 1 else 0)))
        ca, sa = math.cos(ang), math.sin(ang)
        mb.oriented_box((bx, by, h_b * 0.44), (ca, sa, tilt), (-sa, ca, 0.0), (w_b, d_b, h_b), "Stone")

    # Charred fallen wooden floor joists & broken roof rafters (`Wood kind=3`)!
    mb.style(kind=3)
    for i in range(6 if variant == "charred" else 4):
        ang = r.uniform(0.0, math.pi)
        bx, by = r.uniform(-hw * 0.55, hw * 0.55), r.uniform(-hl * 0.55, hl * 0.55)
        bl = r.uniform(2.4, 4.4)
        dx, dy = math.cos(ang) * bl * 0.5, math.sin(ang) * bl * 0.5
        _beam(mb, (bx - dx, by - dy, 0.14), (bx + dx, by + dy, r.uniform(0.55, H)), 0.22, "Wood")





