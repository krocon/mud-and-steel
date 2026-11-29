"""Buildings of a town in an alpine valley around 1944 (prompt 141): the
twin-tower baroque town church (tower, nave with the crossing dome, choir
as pieces that take damage on their own), the intact mountain fortress
used as barracks (curtain wall with a roofed wall walk, round tower, gate
building), an airfield (hangar with sliding doors, the control building of
the 1930s), the railway (station building, platform canopy, engine shed,
signal box) and a masonry arch viaduct in pieces of 20 m. The fortress hall
and chapel are `house` and `church` blueprints, the alpine town houses
`city_house` blueprints (kit/city.py: `arcade`, `hip_dormers`).

Building types, not copies: no real church, fortress, airfield or station
is reproduced; sizes are judgement values after the types named in
data/catalog/neutral.toml. Length runs along Y, width along X, the street
or front side is +X unless a docstring says otherwise.

Damage is cut the cheap way of kit/landmarks.py (bmesh bisect of
everything above a broken plane, shell holes, rubble at the foot). The
cathedral towers fall (prompt 137 rule) and have a `Debris` variant like
the clock tower. Green copper (helms, the dome) is Roof kind 3 with the
blueprint's `[surface] copper = 1` (env_surface.gdshaderinc `roof_copper`).
"""

import math

from mathutils import Vector

from .buildings import House, Opening
from .buildings import house as _house
from .city_landmarks import _band, _dial, _glass, _holes
from .env import Box, env_part, rng
from .landmarks import _cut
from .spa_town import _dark, _heap, _merge, _shift, _sub

SASH, SHOP = 102.0, 103.0
COPPER = 3  # Roof kind drawn as copper with [surface] copper = 1


# -- helpers ----------------------------------------------------------------------------


def _quad(mb, pts, mat, normal, uvs=None):
    """A quad (or polygon) facing `normal`."""
    a, b, c = Vector(pts[0]), Vector(pts[1]), Vector(pts[2])
    if (b - a).cross(c - a).dot(Vector(normal)) < 0:
        pts = list(reversed(pts))
        uvs = list(reversed(uvs)) if uvs else None
    if uvs:
        return mb.quad_uv([Vector(p) for p in pts], uvs, mat, smooth=False)
    return mb.face(mb.verts(pts), mat)


def _window(mb, c, n, t, w, z0, z1, arched=True, code=SASH):
    """A window on the wall plane through c (2D) facing n: a sash quad
    and, when `arched`, a round head of glass over it."""
    n3 = Vector((n[0], n[1], 0.0))
    t3 = Vector((t[0], t[1], 0.0))
    base = Vector((c[0], c[1], 0.0)) + n3 * 0.03
    zs = z1 - (w / 2 if arched else 0.0)
    a, b = base - t3 * (w / 2), base + t3 * (w / 2)
    mb.style(kind=0)
    _quad(mb, [(a.x, a.y, z0), (b.x, b.y, z0), (b.x, b.y, zs), (a.x, a.y, zs)], "Glass", n3,
          [(code + 0.001, 0.0), (code + 0.999, 0.0), (code + 0.999, 1.0), (code + 0.001, 1.0)])
    if arched:
        seg = 4
        ring = []
        for k in range(seg + 1):
            ang = math.pi * k / seg
            q = base + t3 * (math.cos(ang) * w / 2)
            ring.append((q.x, q.y, zs + math.sin(ang) * w / 2))
        mid = (base.x, base.y, zs)
        for k in range(seg):
            _quad(mb, [mid, ring[k], ring[k + 1]], "Glass", n3)


def _square_faces(S):
    """(center 2D, normal 2D, tangent 2D, half width) of a square of half side S."""
    return [((nx * S, ny * S), (nx, ny), (-ny, nx), S) for nx, ny in ((1, 0), (-1, 0), (0, 1), (0, -1))]


def _saddle(rf, wm, x0, x1, y0, y1, ze, zr, axis="y", over=0.5, wall="Plaster", wall_kind=0, roof_kind=0,
            gables=(True, True)):
    """A saddle roof over x0..x1, y0..y1: ridge along `axis` at the middle,
    eaves at `ze` (`over` beyond the walls), ridge at `zr`, gable
    triangles in the walls (`gables`: the -end, +end)."""
    rf.style(kind=roof_kind)
    if axis == "y":
        xm = (x0 + x1) / 2
        for xe, s in ((x0 - over, -1), (x1 + over, 1)):
            dz = (zr - ze) * over / ((x1 - x0) / 2)
            pts = [(xe, y0 - over, ze - dz), (xe, y1 + over, ze - dz), (xm, y1 + over, zr), (xm, y0 - over, zr)]
            _quad(rf, pts, "Roof", (s * (zr - ze), 0.0, (x1 - x0) / 2))
            # the underside, so the roof is solid from below
            _quad(rf, [(p[0], p[1], p[2] - 0.2) for p in pts], "Roof", (-s * (zr - ze), 0.0, -(x1 - x0) / 2))
        wm.style(kind=wall_kind)
        for y, s, on in ((y0, -1, gables[0]), (y1, 1, gables[1])):
            if on:
                _quad(wm, [(x0, y, ze), (x1, y, ze), (xm, y, zr - 0.15)], wall, (0, s, 0))
    else:
        ym = (y0 + y1) / 2
        for ye, s in ((y0 - over, -1), (y1 + over, 1)):
            dz = (zr - ze) * over / ((y1 - y0) / 2)
            pts = [(x0 - over, ye, ze - dz), (x1 + over, ye, ze - dz), (x1 + over, ym, zr), (x0 - over, ym, zr)]
            _quad(rf, pts, "Roof", (0.0, s * (zr - ze), (y1 - y0) / 2))
            _quad(rf, [(p[0], p[1], p[2] - 0.2) for p in pts], "Roof", (0.0, -s * (zr - ze), -(y1 - y0) / 2))
        wm.style(kind=wall_kind)
        for x, s, on in ((x0, -1, gables[0]), (x1, 1, gables[1])):
            if on:
                _quad(wm, [(x, y0, ze), (x, y1, ze), (x, ym, zr - 0.15)], wall, (s, 0, 0))


def _hip(rf, x0, x1, y0, y1, ze, zr, over=0.5, roof_kind=0):
    """A hip roof over x0..x1, y0..y1 (ridge along the longer side)."""
    rf.style(kind=roof_kind)
    xa, xb, ya, yb = x0 - over, x1 + over, y0 - over, y1 + over
    hw, hl = (xb - xa) / 2, (yb - ya) / 2
    cx, cy = (xa + xb) / 2, (ya + yb) / 2
    if hl >= hw:
        r0, r1 = (cx, ya + hw, zr), (cx, yb - hw, zr)
    else:
        r0, r1 = (xa + hl, cy, zr), (xb - hl, cy, zr)
    c = [(xa, ya, ze), (xb, ya, ze), (xb, yb, ze), (xa, yb, ze)]
    if hl >= hw:
        faces = [([c[0], c[1], r0], (0, -1, 1)), ([c[1], c[2], r1, r0], (1, 0, 1)),
                 ([c[2], c[3], r1], (0, 1, 1)), ([c[3], c[0], r0, r1], (-1, 0, 1))]
    else:
        faces = [([c[0], c[1], r1, r0], (0, -1, 1)), ([c[1], c[2], r1], (1, 0, 1)),
                 ([c[2], c[3], r0, r1], (0, 1, 1)), ([c[3], c[0], r0], (-1, 0, 1))]
    for pts, nrm in faces:
        _quad(rf, pts, "Roof", nrm)
        _quad(rf, [(p[0], p[1], p[2] - 0.2) for p in pts], "Roof", (-nrm[0], -nrm[1], -nrm[2]))


def _box_walls(mb, x0, x1, y0, y1, z0, z1, mat, kind, t=0.4):
    """Four walls of a box (thickness t, inside the outline)."""
    mb.style(kind=kind)
    mb.box(((x0 + x1) / 2, y0 + t / 2, (z0 + z1) / 2), (x1 - x0, t, z1 - z0), mat)
    mb.box(((x0 + x1) / 2, y1 - t / 2, (z0 + z1) / 2), (x1 - x0, t, z1 - z0), mat)
    mb.box((x0 + t / 2, (y0 + y1) / 2, (z0 + z1) / 2), (t, y1 - y0 - 2 * t, z1 - z0), mat)
    mb.box((x1 - t / 2, (y0 + y1) / 2, (z0 + z1) / 2), (t, y1 - y0 - 2 * t, z1 - z0), mat)


def _side_faces(x0, x1, y0, y1):
    """(center 2D, normal 2D, tangent 2D, half width) of a rectangle's sides."""
    cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
    return [((x1, cy), (1, 0), (0, 1), (y1 - y0) / 2), ((x0, cy), (-1, 0), (0, 1), (y1 - y0) / 2),
            ((cx, y1), (0, 1), (1, 0), (x1 - x0) / 2), ((cx, y0), (0, -1), (1, 0), (x1 - x0) / 2)]


def _drop_empty(model, name):
    for part in list(model.variant_parts(name)):
        if not model.parts[part]["mb"].bm.faces:
            model.drop(part)


# -- cathedral: tower -------------------------------------------------------------------


@env_part("cathedral_tower")
def cathedral_tower(model, name, p, box):
    """One tower of the twin-tower west front of a baroque town church: a
    square shaft of plastered masonry on a stone plinth with corner
    pilasters and cornices in three stages (a tall arched window in the
    lowest, a window and a clock face in the second, louvred arched belfry
    openings in the third), an octagonal drum and a green copper onion
    helm with a lantern, a second small onion and a cross. The church front
    faces -Y. Not occupied. `damage` 1: the helm and the top of the belfry
    shot away, shell holes; 2: the lowest quarter stands. `debris`: the
    band of the fallen tower. Parameters: `seed`."""
    r = rng(p.get("seed", 1))
    dmg = p.get("damage", 0)
    model.group(name)
    if p.get("debris", False):
        _band(model, name, box, r, "Plaster", 0, 6, 3.5)
        return
    mb = model.mb(f"{name}_Walls", parent=name)
    rf = model.mb(f"{name}_Roof", parent=name)
    H = box.height
    S = min(box.hw, box.hl)
    core = S - 0.55
    k = H / 56.0
    z1, z2, z3 = 14.0 * k, 26.0 * k, 37.0 * k
    first_w, first_r = len(mb.bm.faces), len(rf.bm.faces)
    mb.style(kind=1)
    mb.box((0, 0, 0.8), (2 * S, 2 * S, 1.6), "Stone")
    mb.style(kind=0)
    mb.box((0, 0, (1.6 + z3) / 2), (2 * core, 2 * core, z3 - 1.6), "Plaster")
    # corner pilasters and cornices
    mb.style(kind=1)
    for sx in (-1, 1):
        for sy in (-1, 1):
            mb.box((sx * (core - 0.45), sy * (core - 0.45), (1.6 + z3) / 2), (1.3, 1.3, z3 - 1.6), "Stone")
    for z, h in ((z1, 0.6), (z2, 0.6), (z3, 1.0)):
        mb.box((0, 0, z - h / 2), (2 * core + 0.7, 2 * core + 0.7, h), "Stone")
    faces = _square_faces(core + 0.01)
    for c, n, t, hw in faces:
        _window(mb, c, n, t, 1.7, 5.5 * k, 11.5 * k)
        _window(mb, c, n, t, 1.4, 16.5 * k, 20.5 * k)
        _dial(mb, (c[0], c[1], 23.3 * k), n, 1.55)
        # belfry openings: dark louvres with a round head
        mb.style(kind=2)
        cc = Vector((c[0], c[1], 0.0)) + Vector((n[0], n[1], 0.0)) * 0.04
        tt = Vector((t[0], t[1], 0.0))
        w, za, zb = 2.6, 28.0 * k, 34.0 * k
        a, b = cc - tt * (w / 2), cc + tt * (w / 2)
        _quad(mb, [(a.x, a.y, za), (b.x, b.y, za), (b.x, b.y, zb - w / 2), (a.x, a.y, zb - w / 2)], "Wood",
              (n[0], n[1], 0.0))
        for s in range(4):
            a0, a1 = math.pi * s / 4, math.pi * (s + 1) / 4
            p0 = cc + tt * (math.cos(a0) * w / 2)
            p1 = cc + tt * (math.cos(a1) * w / 2)
            _quad(mb, [(cc.x, cc.y, zb - w / 2), (p0.x, p0.y, zb - w / 2 + math.sin(a0) * w / 2),
                       (p1.x, p1.y, zb - w / 2 + math.sin(a1) * w / 2)], "Wood", (n[0], n[1], 0.0))
    # drum, helm, lantern, small onion, cross
    zd = z3
    mb.style(kind=0)
    mb.cylinder((0, 0, zd), (0, 0, zd + 3.2 * k), 4.55, 4.55, seg=8, mat="Plaster", smooth=False,
                phase=math.pi / 8)
    mb.style(kind=1)
    mb.cylinder((0, 0, zd + 3.2 * k), (0, 0, zd + 3.7 * k), 4.95, 4.95, seg=8, mat="Stone", smooth=False,
                phase=math.pi / 8)
    for kk in range(8):
        ang = math.pi / 8 + 2 * math.pi * kk / 8
        if kk % 2:
            continue
        n = (math.cos(ang), math.sin(ang))
        _dark(mb, (4.25 * n[0], 4.25 * n[1]), n, (-n[1], n[0]), 0.9, zd + 0.7 * k, zd + 2.5 * k)
    zh = zd + 3.7 * k
    prof = [(0.0, 5.0), (0.9, 4.2), (2.0, 3.2), (3.2, 3.7), (4.6, 4.45), (5.8, 4.3), (7.2, 3.3), (8.4, 1.8),
            (9.1, 0.9)]
    rf.style(kind=COPPER)
    rf.revolve((0, 0, zh), (0, 0, 1), [(t * k, rr) for t, rr in prof], seg=16, mat="Roof", smooth=True)
    zl = zh + 9.1 * k
    mb.style(kind=0)
    mb.cylinder((0, 0, zl), (0, 0, zl + 2.0 * k), 1.0, 1.0, seg=8, mat="Plaster", smooth=False)
    for kk in range(4):
        ang = 2 * math.pi * kk / 4
        n = (math.cos(ang), math.sin(ang))
        _dark(mb, (0.97 * n[0], 0.97 * n[1]), n, (-n[1], n[0]), 0.5, zl + 0.3 * k, zl + 1.6 * k)
    zo = zl + 2.0 * k
    rf.style(kind=COPPER)
    rf.revolve((0, 0, zo), (0, 0, 1), [(0.0, 1.35), (0.7 * k, 1.55), (1.4 * k, 1.15), (2.0 * k, 0.4),
                                        (2.4 * k, 0.1)], seg=12, mat="Roof", smooth=True)
    zc = zo + 2.4 * k
    mb.style(kind=3)
    mb.cylinder((0, 0, zc), (0, 0, H), 0.08, 0.06, seg=4, mat="Metal", smooth=False)
    mb.box((0, 0, H - 0.6), (0.9, 0.08, 0.08), "Metal")
    if dmg == 0:
        return
    deb = model.mb(f"{name}_Debris", parent=name)
    side = _square_faces(core)
    if dmg == 1:
        zcut = z2 + r.uniform(2.0, 5.0)
        _cut(mb, first_w, zcut, (0.16, -0.12))
        _cut(rf, first_r, zcut, (0.16, -0.12))
        _holes(mb, r, side, 6, 4.0, z2 - 3.0)
        for kk in range(5):
            _heap(deb, r, r.uniform(S * 0.2, S * 0.7), r.uniform(-S * 0.7, S * 0.7), 1.6, 1.6, 2.0, n=1, mat="Stone")
    else:
        zcut = H * 0.25
        _cut(mb, first_w, zcut, (0.12, 0.08))
        _cut(rf, first_r, zcut, (0.12, 0.08))
        _holes(mb, r, side, 3, 3.0, zcut - 3.0)
        for kk in range(6):
            a = 2 * math.pi * kk / 6
            _heap(deb, r, math.cos(a) * S * 0.6, math.sin(a) * S * 0.6, 1.8, 1.8, 2.6, n=1, mat="Stone")
    _drop_empty(model, name)


# -- cathedral: nave with the crossing dome ---------------------------------------------


@env_part("cathedral_nave")
def cathedral_nave(model, name, p, box):
    """The nave of the baroque church with its west front (-Y, between
    the towers: portal, a tall window, pilasters and a pediment), the
    transept across the east end (+Y) and a dome on a drum over the
    crossing: an octagonal drum with windows, a green copper dome and a
    lantern with a cross. Plastered walls with stone pilasters and
    cornices, red tile roofs. `nave` ([width, eaves]) and `transept`
    ([length along Y]). Occupied like a church. `damage` 1: the dome and
    part of the nave roof gone, shell holes; 2: walls of about 9 m round
    rubble. Parameters: `seed`."""
    r = rng(p.get("seed", 1))
    dmg = p.get("damage", 0)
    nw, ze = p.get("nave", [19.0, 20.0])
    tl = p.get("transept", [15.0])[0]
    model.group(name)
    model.part_props[name] = {"damage": ["intact", "damaged", "ruin"][dmg]}
    mb = model.mb(f"{name}_Walls", parent=name)
    rf = model.mb(f"{name}_Roof", parent=name)
    fl = model.mb(f"{name}_Floor", parent=name)
    H, hw, hl = box.height, box.hw, box.hl
    nx = nw / 2
    # the west front's pilasters and portal and the transept roof stand 0.6 m out
    y0, y1 = -hl + 0.6, hl - 0.6
    yt = y1 - tl  # start of the transept
    first_w, first_r = len(mb.bm.faces), len(rf.bm.faces)
    t = 1.0
    pitch = math.tan(math.radians(50.0))
    zr = ze + nx * pitch
    # plinth and floor
    fl.style(kind=1)
    fl.box((0, (y0 + yt) / 2, 0.4), (nw + 0.4, yt - y0 + 0.2, 0.8), "Stone")
    fl.box((0, (yt + y1) / 2, 0.4), (2 * hw - 0.6, tl + 0.2, 0.8), "Stone")
    # nave walls with tall windows between pilasters
    _box_walls(mb, -nx, nx, y0, yt + 0.5, 0.8, ze, "Plaster", 0, t)
    bays = 4
    for k in range(bays):
        y = y0 + 3.0 + (yt - y0 - 4.0) * (k + 0.5) / bays
        for s in (-1, 1):
            _window(mb, (s * nx, y), (s, 0), (0, 1), 2.2, 6.0, 15.5)
            _window(mb, (s * nx, y), (s, 0), (0, 1), 1.4, 16.6, 18.6, arched=False)
    mb.style(kind=1)
    for k in range(bays + 1):
        y = y0 + 1.0 + (yt - y0 - 2.0) * k / bays
        for s in (-1, 1):
            mb.box((s * (nx + 0.15), y, (0.8 + ze) / 2), (0.3, 1.0, ze - 0.8), "Stone")
    for s in (-1, 1):
        mb.box((s * (nx + 0.2), (y0 + yt) / 2, ze - 0.4), (0.5, yt - y0, 0.8), "Stone")
    # the west front: higher gable wall with a pediment, portal, window, pilasters
    mb.style(kind=0)
    mb.box((0, y0 + 0.6, (ze + 4.0) / 2 + 0.4), (nw, 1.2, ze + 3.2), "Plaster")
    mb.style(kind=1)
    for x in (-nx + 0.6, -3.6, 3.6, nx - 0.6):
        mb.box((x, y0 - 0.1, (0.8 + ze + 3.6) / 2), (1.1, 0.5, ze + 2.8), "Stone")
    mb.box((0, y0 - 0.15, ze + 3.6), (nw + 0.6, 0.7, 0.8), "Stone")
    mb.style(kind=0)
    _quad(mb, [(-nx, y0, ze + 4.0), (nx, y0, ze + 4.0), (0, y0, zr + 1.0)], "Plaster", (0, -1, 0))
    mb.style(kind=1)
    _quad(mb, [(-nx - 0.3, y0 - 0.2, ze + 4.0), (nx + 0.3, y0 - 0.2, ze + 4.0), (0, y0 - 0.2, zr + 1.3)], "Stone",
          (0, -1, 0))
    # the portal: a stone frame, dark doors, a round window over it
    mb.box((0, y0 - 0.25, 4.0), (5.2, 0.6, 7.2), "Stone")
    mb.style(kind=2)
    _quad(mb, [(-1.8, y0 - 0.56, 0.8), (1.8, y0 - 0.56, 0.8), (1.8, y0 - 0.56, 6.4), (-1.8, y0 - 0.56, 6.4)], "Wood",
          (0, -1, 0))
    _window(mb, (0, y0 - 0.02), (0, -1), (1, 0), 2.8, 9.5, 16.5)
    _window(mb, (-6.2, y0 - 0.02), (0, -1), (1, 0), 1.6, 9.0, 14.0)
    _window(mb, (6.2, y0 - 0.02), (0, -1), (1, 0), 1.6, 9.0, 14.0)
    # nave roof
    _saddle(rf, mb, -nx, nx, y0 + 1.2, yt + 0.5, ze, zr, "y", over=0.6, roof_kind=0, gables=(False, False))
    # transept with gables at +-X
    tw = hw - 0.6
    _box_walls(mb, -tw, tw, yt, y1, 0.8, ze, "Plaster", 0, t)
    mb.style(kind=1)
    for s in (-1, 1):
        mb.box((s * (tw + 0.2), (yt + y1) / 2, ze - 0.4), (0.5, tl, 0.8), "Stone")
        for y in (yt + 0.6, y1 - 0.6):
            mb.box((s * (tw + 0.15), y, (0.8 + ze) / 2), (0.3, 1.2, ze - 0.8), "Stone")
        _window(mb, (s * tw, (yt + y1) / 2), (s, 0), (0, 1), 3.0, 6.0, 16.0)
        for y in (yt + 3.0, y1 - 3.0):
            if s > 0:
                _window(mb, ((tw + nx) / 2, y1 if y > 0 else yt), (0, 1 if y > 0 else -1), (1, 0), 2.0, 7.0, 15.0)
            else:
                _window(mb, (-(tw + nx) / 2, y1 if y > 0 else yt), (0, 1 if y > 0 else -1), (1, 0), 2.0, 7.0, 15.0)
    zrt = ze + (tl / 2) * pitch
    _saddle(rf, mb, -tw, tw, yt, y1, ze, zrt, "x", over=0.6, roof_kind=0)
    # crossing: a square base up to the drum, the drum, the dome, the lantern
    cy = (yt + y1) / 2
    base = min(nx, tl / 2) - 0.3
    zb0, zb1 = ze, zr + 0.6
    mb.style(kind=0)
    mb.box((0, cy, (zb0 + zb1) / 2), (2 * base, 2 * base, zb1 - zb0), "Plaster")
    mb.style(kind=1)
    mb.box((0, cy, zb1 - 0.3), (2 * base + 0.6, 2 * base + 0.6, 0.6), "Stone")
    rd = base - 0.6
    zd1 = zb1 + 5.5
    mb.style(kind=0)
    mb.cylinder((0, cy, zb1), (0, cy, zd1), rd, rd, seg=8, mat="Plaster", smooth=False, phase=math.pi / 8)
    mb.style(kind=1)
    mb.cylinder((0, cy, zd1), (0, cy, zd1 + 0.6), rd + 0.45, rd + 0.45, seg=8, mat="Stone", smooth=False,
                phase=math.pi / 8)
    for kk in range(8):
        ang = math.pi / 8 + 2 * math.pi * kk / 8
        # the face between two corners of the octagon
        n = (math.cos(ang + math.pi / 8), math.sin(ang + math.pi / 8))
        rr = rd * math.cos(math.pi / 8) + 0.01
        _window(mb, (rr * n[0], cy + rr * n[1]), n, (-n[1], n[0]), 1.5, zb1 + 1.0, zd1 - 0.8)
    zl = H - 5.0
    zt0 = zd1 + 0.6
    prof = []
    for kk in range(9):
        a = math.pi / 2 * kk / 8
        prof.append(((zl - zt0) * math.sin(a), (rd + 0.3) * math.cos(a) + 0.9 * math.sin(a) * (1 - math.sin(a))))
    prof[-1] = (zl - zt0, 1.3)
    rf.style(kind=COPPER)
    rf.revolve((0, cy, zt0), (0, 0, 1), prof, seg=16, mat="Roof", smooth=True)
    mb.style(kind=0)
    mb.cylinder((0, cy, zl), (0, cy, zl + 2.2), 1.2, 1.2, seg=8, mat="Plaster", smooth=False)
    for kk in range(4):
        ang = 2 * math.pi * kk / 4
        n = (math.cos(ang), math.sin(ang))
        _dark(mb, (1.17 * n[0], cy + 1.17 * n[1]), n, (-n[1], n[0]), 0.6, zl + 0.4, zl + 1.8)
    rf.style(kind=COPPER)
    rf.revolve((0, cy, zl + 2.2), (0, 0, 1), [(0.0, 1.5), (0.6, 1.4), (1.2, 0.6), (1.5, 0.12)], seg=12, mat="Roof",
               smooth=True)
    mb.style(kind=3)
    mb.cylinder((0, cy, zl + 3.6), (0, cy, H), 0.07, 0.05, seg=4, mat="Metal", smooth=False)
    mb.box((0, cy, H - 0.55), (0.8, 0.07, 0.07), "Metal")
    if dmg:
        deb = model.mb(f"{name}_Debris", parent=name)
        faces = _side_faces(-nx, nx, y0, yt) + _side_faces(-tw, tw, yt, y1)
        if dmg == 1:
            _cut(mb, first_w, zb1 + 1.5, (0.1, 0.05))
            _cut(rf, first_r, ze + 4.0, (0.25, -0.1))
            _holes(mb, r, faces, 8, 3.0, ze - 3.0)
            fl.style(kind=1)
            fl.box((0, (y0 + yt) / 2, ze - 0.2), (nw - 2 * t, yt - y0 - 2.0, 0.3), "Stone")
            for kk in range(5):
                _heap(deb, r, r.uniform(-nx + 2, nx - 2), r.uniform(y0 + 3, y1 - 3), 3.0, 3.0, 2.2, n=1, mat="Stone")
        else:
            _cut(mb, first_w, 9.0, (0.08, -0.05))
            _cut(rf, first_r, 0.0, (0.0, 0.0))
            _holes(mb, r, faces, 4, 2.0, 6.0)
            for kk in range(10):
                _heap(deb, r, r.uniform(-hw + 4, hw - 4), r.uniform(y0 + 3, y1 - 3), 4.0, 4.0, 3.2, n=1, mat="Stone")
    _drop_empty(model, name)


# -- cathedral: choir -------------------------------------------------------------------


@env_part("cathedral_choir")
def cathedral_choir(model, name, p, box):
    """The choir east of the crossing: a straight bay (-Y half, joining the
    transept) and a semicircular apse (+Y) with tall arched windows
    between pilasters, a red tile saddle roof running into a half cone
    over the apse. `eaves` (default 18 m). Occupied like a church.
    `damage` 1: the roof partly gone, shell holes; 2: walls of about 7 m.
    Parameters: `seed`."""
    r = rng(p.get("seed", 1))
    dmg = p.get("damage", 0)
    ze = p.get("eaves", 18.0)
    model.group(name)
    model.part_props[name] = {"damage": ["intact", "damaged", "ruin"][dmg]}
    mb = model.mb(f"{name}_Walls", parent=name)
    rf = model.mb(f"{name}_Roof", parent=name)
    fl = model.mb(f"{name}_Floor", parent=name)
    hl = box.hl
    over = 0.5
    R = box.hw - over  # half the choir's width = the apse radius
    y0 = -hl + over
    yc = hl - over - R  # center of the apse
    first_w, first_r = len(mb.bm.faces), len(rf.bm.faces)
    t = 0.9
    pitch = math.tan(math.radians(45.0))
    zr = ze + R * pitch
    fl.style(kind=1)
    fl.box((0, (y0 + yc) / 2, 0.4), (2 * R, yc - y0, 0.8), "Stone")
    seg = 10
    ring = [(R * math.cos(math.pi * k / seg), yc + R * math.sin(math.pi * k / seg)) for k in range(seg + 1)]
    fl.prism([(x, y) for x, y in ring], 0.0, 0.8, "Stone")
    mb.style(kind=0)
    for s in (-1, 1):
        mb.box((s * (R - t / 2), (y0 + yc) / 2, (0.8 + ze) / 2), (t, yc - y0, ze - 0.8), "Plaster")
        _window(mb, (s * R, (y0 + yc) / 2), (s, 0), (0, 1), 2.0, 5.5, 14.0)
    for k in range(seg):
        (xa, ya), (xb, yb) = ring[k], ring[k + 1]
        a = (math.pi * (k + 0.5)) / seg
        n = (math.cos(a), math.sin(a))
        mb.style(kind=0)
        mb.oriented_box(((xa + xb) / 2 - n[0] * t / 2, (ya + yb) / 2 - n[1] * t / 2, (0.8 + ze) / 2),
                        (xb - xa, yb - ya, 0.0), (n[0], n[1], 0.0),
                        (math.hypot(xb - xa, yb - ya) + 0.3, t, ze - 0.8), "Plaster")
        if k % 2 == 1:
            _window(mb, ((xa + xb) / 2 + n[0] * 0.02, (ya + yb) / 2 + n[1] * 0.02), n, (-n[1], n[0]), 1.8, 5.5,
                    14.0)
        else:
            mb.style(kind=1)
            mb.box((xa - n[0] * 0.1, ya - n[1] * 0.1, (0.8 + ze) / 2), (0.9, 0.9, ze - 0.8), "Stone")
    mb.style(kind=1)
    for s in (-1, 1):
        mb.box((s * (R + 0.05), (y0 + yc) / 2, ze - 0.35), (0.5, yc - y0, 0.7), "Stone")
    mb.prism([((R + 0.25) * math.cos(math.pi * k / seg), yc + (R + 0.25) * math.sin(math.pi * k / seg))
              for k in range(seg + 1)], ze - 0.7, ze, "Stone")
    # roof: saddle over the straight bay, half cone over the apse
    _saddle(rf, mb, -R, R, y0, yc, ze, zr, "y", over=over, roof_kind=0, gables=(True, False))
    rf.style(kind=0)
    apex = (0.0, yc, zr)
    cone = [((R + over) * math.cos(math.pi * k / seg), yc + (R + over) * math.sin(math.pi * k / seg),
             ze - over * pitch) for k in range(seg + 1)]
    for k in range(seg):
        a, b = cone[k], cone[k + 1]
        mid = Vector(((a[0] + b[0]) / 2, (a[1] + b[1]) / 2 - yc, 0.0)).normalized()
        _quad(rf, [a, b, apex], "Roof", (mid.x, mid.y, 1.0))
        _quad(rf, [(a[0], a[1], a[2] - 0.2), (b[0], b[1], b[2] - 0.2), (apex[0], apex[1], apex[2] - 0.2)], "Roof",
              (-mid.x, -mid.y, -1.0))
    if dmg:
        deb = model.mb(f"{name}_Debris", parent=name)
        faces = [((s * R, (y0 + yc) / 2), (s, 0), (0, 1), (yc - y0) / 2) for s in (-1, 1)]
        if dmg == 1:
            _cut(rf, first_r, ze + 2.0, (0.0, 0.3))
            _holes(mb, r, faces, 4, 3.0, ze - 3.0)
            for kk in range(3):
                _heap(deb, r, r.uniform(-R + 2, R - 2), r.uniform(y0 + 2, yc + 2), 2.4, 2.4, 1.8, n=1, mat="Stone")
        else:
            _cut(mb, first_w, 7.0, (0.1, -0.06))
            _cut(rf, first_r, 0.0, (0.0, 0.0))
            for kk in range(6):
                _heap(deb, r, r.uniform(-R + 2, R - 2), r.uniform(y0 + 2, yc + 3), 3.4, 3.4, 2.8, n=1, mat="Stone")
    _drop_empty(model, name)


# -- fortress: curtain wall with a roofed wall walk -------------------------------------


@env_part("fortress_wall")
def fortress_wall(model, name, p, box):
    """A stretch of the intact curtain wall of a mountain fortress along Y:
    a battered foot, the wall of dressed grey stone (`thick`, default
    2.6 m) up to the wall walk, a parapet on both sides with loopholes, and
    over the walk a tiled saddle roof on posts (a roofed wall walk); slits
    in both faces. `damage` 1: a fresh breach in the middle (the walk and
    its roof gone there), rubble on both sides; 2: a bank of rubble with
    two stumps. Parameters: `seed`, `thick`, `walk` (height of the walk)."""
    h = House(model, name, p, box, "Stone", 1)
    r = h.r
    H, hl, hw = box.height, box.hl, box.hw
    thick = p.get("thick", 2.6)
    walk = p.get("walk", H - 3.2)
    mb, rf = h.walls, h.roof
    tx = thick / 2
    n = 10
    step = 2 * hl / n
    breach = set()
    if h.damage == 1:
        c = r.randrange(3, n - 3)
        breach = {c - 1, c, c + 1}
    tops = []
    for k in range(n):
        z = walk
        if k in breach:
            z = r.uniform(2.6, 3.6) if k != min(breach) and k != max(breach) else r.uniform(4.5, 6.0)
        if h.damage >= 2:
            z = r.uniform(2.0, 3.0)
        tops.append(z)
    if h.damage >= 2:
        for k in (r.randrange(1, 4), r.randrange(n - 4, n - 1)):
            tops[k] = r.uniform(4.0, 5.5)
    # foot and wall in columns of `step`
    mb.style(kind=0)
    for k in range(n):
        y = -hl + step * (k + 0.5)
        mb.style(kind=0)
        mb.box((0, y, 0.75), (2 * hw - 0.2, step, 1.5), "Stone")
        mb.style(kind=1)
        mb.box((0, y, (1.5 + tops[k]) / 2), (thick, step, tops[k] - 1.5), "Stone")
    if h.damage < 2:
        # parapets, posts and the roof over the walk (not over a breach)
        runs = []
        k = 0
        while k < n:
            if k in breach:
                k += 1
                continue
            j = k
            while j + 1 < n and j + 1 not in breach:
                j += 1
            runs.append((-hl + step * k, -hl + step * (j + 1)))
            k = j + 1
        for ya, yb in runs:
            for s in (-1, 1):
                mb.style(kind=1)
                mb.box((s * (tx - 0.25), (ya + yb) / 2, walk + 0.6), (0.5, yb - ya, 1.2), "Stone")
                m = max(1, int((yb - ya) / 2.5))
                mb.style(kind=2)
                for kk in range(m + 1):
                    y = ya + 0.15 + (yb - ya - 0.3) * kk / m
                    mb.box((s * (tx - 0.25), y, walk + 1.2 + 0.7), (0.22, 0.22, 1.4), "Wood")
                mb.box((s * (tx - 0.25), (ya + yb) / 2, walk + 2.55), (0.25, yb - ya, 0.25), "Wood")
            ze, zr = walk + 2.6, H
            over = hw - tx
            dz = (zr - ze) * over / tx
            for s in (-1, 1):
                pts = [(s * hw, ya, ze - dz), (s * hw, yb, ze - dz), (0, yb, zr), (0, ya, zr)]
                rf.style(kind=0)
                _quad(rf, pts, "Roof", (s * (zr - ze), 0, tx))
                _quad(rf, [(q[0], q[1], q[2] - 0.15) for q in pts], "Roof", (-s * (zr - ze), 0, -tx))
            # the walk's floor boards
            h.floor.style(kind=0)
            h.floor.box((0, (ya + yb) / 2, walk + 0.05), (thick - 0.9, yb - ya, 0.1), "Wood")
        # slits in both faces
        for s in (-1, 1):
            for kk in range(4):
                y = -hl + 2.0 + kk * (2 * hl - 4.0) / 3
                k = min(n - 1, int((y + hl) / step))
                if k in breach:
                    continue
                for z in (3.0, walk - 2.2):
                    _dark(mb, (s * tx, y), (s, 0), (0, 1), 0.22, z, z + 1.1)
    for k in sorted(breach)[1:2]:
        y = -hl + step * (k + 0.5)
        _heap(h.floor, r, 0.0, y, hw * 0.4, step * 1.4, 2.0, n=4, mat="Stone")
        for s in (-1, 1):
            _heap(h.debris, r, s * hw * 0.5, y + r.uniform(-1, 1), 0.4, 2.0, 1.2, n=2, mat="Stone")
    if h.damage >= 2:
        for k in range(7):
            y = -hl + (k + 0.5) * 2 * hl / 7
            h.floor.style(kind=0)
            h.floor.blob((r.uniform(-0.3, 0.3), y, 0.0), (hw * 0.95, hl / 7 * 1.25, r.uniform(2.4, 3.0)), "Stone",
                         seg=7, rings=3, rng=r, rough=0.3, flat_bottom=0.0, smooth=False)
    h.finish()


# -- fortress: round tower ----------------------------------------------------------------


@env_part("fortress_tower")
def fortress_tower(model, name, p, box):
    """A round tower of the fortress: a battered foot, a shaft of dressed
    grey stone with slits and gun ports, a corbelled ring under a plastered
    upper storey with small windows, and a conical tiled roof with a
    finial. The door at the foot faces the court (+Y). Occupied (a
    lookout post). `damage` 1: the roof partly burnt off, shell holes; 2: a
    stump of about 6 m round rubble. Parameters: `seed`, `shaft` (top of the
    stone shaft)."""
    h = House(model, name, p, box, "Stone", 1)
    r = h.r
    H = box.height
    R = min(box.hw, box.hl)
    zs = p.get("shaft", H * 0.6)
    mb, rf = h.walls, h.roof
    first_w, first_r = len(mb.bm.faces), len(rf.bm.faces)
    seg = 16
    mb.style(kind=0)
    mb.cylinder((0, 0, 0), (0, 0, 3.0), R - 0.1, R - 0.55, seg=seg, mat="Stone", smooth=False)
    mb.style(kind=1)
    mb.cylinder((0, 0, 3.0), (0, 0, zs), R - 0.55, R - 0.65, seg=seg, mat="Stone", smooth=False)
    mb.cylinder((0, 0, zs), (0, 0, zs + 0.6), R - 0.65, R - 0.3, seg=seg, mat="Stone", smooth=False)
    mb.style(kind=0)
    zu = zs + 4.2
    mb.cylinder((0, 0, zs + 0.6), (0, 0, zu), R - 0.35, R - 0.35, seg=seg, mat="Plaster", smooth=False)
    for k in range(seg):
        a = 2 * math.pi * (k + 0.5) / seg
        n = (math.cos(a), math.sin(a))
        rr = (R - 0.65) * math.cos(math.pi / seg)
        if k % 4 == 1:
            _dark(mb, (rr * n[0], rr * n[1]), n, (-n[1], n[0]), 0.2, 4.5, 5.7)
        if k % 4 == 3:
            _dark(mb, (rr * n[0], rr * n[1]), n, (-n[1], n[0]), 0.2, zs - 4.0, zs - 2.8)
        if k % 2 == 0:
            ru = (R - 0.35) * math.cos(math.pi / seg)
            _glass(mb, (ru * n[0] + n[0] * 0.02, ru * n[1] + n[1] * 0.02), n, (-n[1], n[0]), 0.8, zs + 1.6,
                   zs + 2.9)
    # the door to the court (+Y)
    mb.style(kind=2)
    _quad(mb, [(-0.8, R - 0.5, 0.0), (0.8, R - 0.5, 0.0), (0.8, R - 0.5, 2.6), (-0.8, R - 0.5, 2.6)], "Wood",
          (0, 1, 0))
    rf.style(kind=0)
    rf.cylinder((0, 0, zu - 0.3), (0, 0, H - 0.8), R, 0.08, seg=seg, mat="Roof", smooth=False)
    rf.cylinder((0, 0, zu - 0.5), (0, 0, zu - 0.3), R, R, seg=seg, mat="Roof", smooth=False)
    mb.style(kind=3)
    mb.cylinder((0, 0, H - 1.0), (0, 0, H), 0.08, 0.04, seg=4, mat="Metal", smooth=False)
    faces = [((math.cos(a) * (R - 0.6), math.sin(a) * (R - 0.6)), (math.cos(a), math.sin(a)),
              (-math.sin(a), math.cos(a)), 2.0) for a in (0.3, 1.9, 3.4, 4.9)]
    if h.damage == 1:
        _cut(rf, first_r, zu + 1.5, (0.3, 0.2))
        _holes(mb, r, faces, 4, 3.0, zs - 1.0)
        _heap(h.debris, r, R * 0.9, -R * 0.4, 1.2, 1.4, 1.4, n=3, mat="Stone")
    elif h.damage >= 2:
        _cut(mb, first_w, 6.0, (0.12, 0.08))
        _cut(rf, first_r, 0.0, (0.0, 0.0))
        for k in range(6):
            a = 2 * math.pi * k / 6
            _heap(h.debris, r, math.cos(a) * R * 0.7, math.sin(a) * R * 0.7, 1.8, 1.8, 2.2, n=1, mat="Stone")
    h.finish()


# -- fortress: gate building ------------------------------------------------------------


@env_part("fortress_gate")
def fortress_gate(model, name, p, box):
    """The gate building of the fortress: two towers of dressed grey stone
    beside a vaulted passage along Y (`passage`, default 10 m wide, as the
    gate of the castle ruin: vehicles get through at any heading), the
    gate storey over the vault with windows, open gate leaves along the
    passage walls and a tiled hip roof. Occupied in the gate storey (not
    in the rules: infantry stands in the passage). `damage` 1: the roof and
    the top of the gate storey shot away, holes; 2: tower stumps on
    rubble, the passage open. Parameters: `seed`, `passage`."""
    h = House(model, name, p, box, "Stone", 1)
    r = h.r
    H, hw, hl = box.height, box.hw, box.hl
    mb, rf = h.walls, h.roof
    gap = p.get("passage", 10.0)
    gx = gap / 2
    spring = 5.0
    z_body = spring + gx + 1.2
    ze = H - 6.0
    first_w, first_r = len(mb.bm.faces), len(rf.bm.faces)
    for sgn in (-1, 1):
        xa, xb = (gx, hw - 0.4) if sgn > 0 else (-hw + 0.4, -gx)
        mb.style(kind=0)
        mb.box(((xa + xb) / 2, 0.0, 0.8), (xb - xa + 0.6, 2 * hl - 0.2, 1.6), "Stone")
        mb.style(kind=1)
        mb.box(((xa + xb) / 2, 0.0, (1.6 + ze) / 2), (xb - xa, 2 * hl - 0.8, ze - 1.6), "Stone")
        for yy, s in ((hl - 0.4, 1), (-hl + 0.4, -1)):
            _dark(mb, ((xa + xb) / 2, yy), (0, s), (1, 0), 0.25, 3.5, 4.7)
        # the open gate leaves along the passage walls
        mb.style(kind=2)
        mb.box((sgn * (gx - 0.15), -hl + 2.5 + 2.4, 2.6), (0.15, 4.8, 5.0), "Wood")
    # the vault and the gate storey
    nseg = 12
    mb.style(kind=1)
    for k in range(nseg):
        a = math.pi * (k + 0.5) / nseg
        c = Vector(((gx + 0.45) * math.cos(a), 0.0, spring + (gx + 0.45) * math.sin(a)))
        w = math.pi * (gx + 0.45) / nseg + 0.05
        mb.oriented_box(c, (0, 1, 0), (-math.sin(a), 0, math.cos(a)), (2 * hl - 0.8, w, 0.9), "Stone")
    mb.box((0, 0, (z_body + ze) / 2), (2 * gx + 0.2, 2 * hl - 0.8, ze - z_body), "Stone")
    for s in (-1, 1):
        cols = []
        u = -gx
        while u < gx - 1e-3:
            cols.append((u, min(u + 1.0, gx)))
            u += 1.0
        for ua, ub in cols:
            um = (ua + ub) / 2
            z0 = spring + math.sqrt(max(0.0, (gx + 0.9) ** 2 - um * um)) - 0.3
            if z_body - z0 > 0.1:
                mb.box((um, s * (hl - 0.9), (z0 + z_body) / 2), (ub - ua, 1.0, z_body - z0), "Stone")
    mb.style(kind=1)
    mb.box((0, 0, ze - 0.3), (2 * hw - 0.2, 2 * hl - 0.2, 0.6), "Stone")
    for s in (-1, 1):
        for x in (-hw + 2.5, -gx + 2.0, 0.0, gx - 2.0, hw - 2.5):
            _window(mb, (x, s * (hl - 0.4)), (0, s), (1, 0), 1.0, ze - 4.6, ze - 2.4, arched=False)
    # crest over the passage (a coat-of-arms plate without any symbol)
    mb.style(kind=0)
    mb.box((0, -hl + 0.35, spring + gx + 0.9), (2.0, 0.2, 1.4), "Plaster")
    _hip(rf, -hw + 0.4, hw - 0.4, -hl + 0.4, hl - 0.4, ze, H, over=0.4, roof_kind=0)
    faces = _side_faces(-hw + 0.4, hw - 0.4, -hl + 0.4, hl - 0.4)
    if h.damage == 1:
        _cut(mb, first_w, ze - 1.5, (0.1, 0.2))
        _cut(rf, first_r, 0.0, (0.0, 0.0))
        _holes(mb, r, faces, 5, 3.0, ze - 3.0)
        for s in (-1, 1):
            _heap(h.debris, r, s * (gx + 0.8), 0.0, 0.7, hl * 0.7, 1.4, n=2, mat="Stone")
    elif h.damage >= 2:
        _cut(mb, first_w, 5.5, (0.1, -0.08))
        _cut(rf, first_r, 0.0, (0.0, 0.0))
        for s in (-1, 1):
            _heap(h.debris, r, s * (gx + (hw - gx) / 2), 0.0, (hw - gx) / 2, hl * 0.8, 2.6, n=3, mat="Stone")
    h.finish()


# -- airfield: hangar -------------------------------------------------------------------


@env_part("hangar")
def hangar(model, name, p, box):
    """An aircraft hangar of the 1930s: a steel frame clad with corrugated
    sheet on a brick plinth, a segmental roof spanning the depth (X) on
    arched ribs, the long front (+X) one opening of sliding door leaves
    (`open`: pushed to both ends, the inside with its ribs and the concrete
    floor seen), window bands under the eaves and in the gable ends (+-Y).
    Burns; occupied with little cover. `damage` 1: roof sheets torn away,
    a door leaf fallen, holes; 2: the plinth and stumps of the cladding,
    fallen ribs and heaps of sheet. Parameters: `seed`, `open`, `eaves`."""
    h = House(model, name, p, box, "Metal", 2)
    r = h.r
    H, hw, hl = box.height, box.hw - 0.3, box.hl - 0.3
    mb, rf, fl = h.walls, h.roof, h.floor
    ze = p.get("eaves", 9.0)
    opened = p.get("open", False)
    dmg = h.damage
    door_h = ze - 1.2
    door_y = hl - 2.0
    first_w, first_r = len(mb.bm.faces), len(rf.bm.faces)
    t = 0.25
    # floor, plinth
    fl.style(kind=2)
    fl.box((0, 0, 0.05), (2 * hw - 0.2, 2 * hl - 0.2, 0.1), "Stone")
    mb.style(kind=3)
    for x0, x1, y0, y1 in ((-hw, hw, -hl, -hl + t), (-hw, hw, hl - t, hl), (-hw, -hw + t, -hl, hl)):
        mb.box(((x0 + x1) / 2, (y0 + y1) / 2, 0.6), (x1 - x0, y1 - y0, 1.2), "Stone")
    # the arch line of the roof over x
    seg = 12
    crown = H

    def arch(x):
        a = (x + hw) / (2 * hw)
        return ze + (crown - ze) * math.sin(math.pi * a)

    xs = [-hw + 2 * hw * k / seg for k in range(seg + 1)]
    # cladding: back wall (-X), gable ends (+-Y), the lintel over the door
    mb.style(kind=2)
    _quad(mb, [(-hw, -hl, 1.2), (-hw, hl, 1.2), (-hw, hl, ze), (-hw, -hl, ze)], "Metal", (-1, 0, 0))
    for y, s in ((-hl, -1), (hl, 1)):
        _quad(mb, [(-hw, y, 1.2), (hw, y, 1.2), (hw, y, ze), (-hw, y, ze)], "Metal", (0, s, 0))
        for k in range(seg):
            xa, xb = xs[k], xs[k + 1]
            _quad(mb, [(xa, y, ze), (xb, y, ze), (xb, y, arch(xb)), (xa, y, arch(xa))], "Metal", (0, s, 0))
        # window band in the gable end
        mb.style(kind=0)
        for k in range(6):
            x = -hw + 3.0 + k * (2 * hw - 6.0) / 5
            _glass(mb, (x, y + s * 0.03), (0, s), (1, 0), 3.2, 4.5, 6.8, code=SHOP)
        mb.style(kind=2)
    mb.style(kind=0)
    for k in range(7):
        y = -hl + 3.0 + k * (2 * hl - 6.0) / 6
        _glass(mb, (-hw - 0.03, y), (-1, 0), (0, 1), 4.0, 6.0, 8.2, code=SHOP)
    mb.style(kind=3)
    mb.box((hw - 0.3, 0.0, (door_h + ze) / 2), (0.6, 2 * hl, ze - door_h), "Metal")
    for y in (-hl + 0.6, hl - 0.6):
        mb.box((hw - 0.3, y, door_h / 2), (0.6, 1.2, door_h), "Metal")
    # door leaves: six of a sixth of the opening
    n_leaf = 6
    lw = 2 * door_y / n_leaf
    mb.style(kind=2)
    fallen = r.randrange(n_leaf) if dmg == 1 else -1
    for k in range(n_leaf):
        if opened:
            side = -1 if k < n_leaf // 2 else 1
            j = k if side < 0 else n_leaf - 1 - k
            y = side * (door_y - lw / 2)
            x = hw - 0.35 - 0.3 * j
        else:
            y = -door_y + lw * (k + 0.5)
            x = hw - 0.35
        if k == fallen:
            mb.box((hw - 4.4, y, 0.12), (door_h, lw - 0.1, 0.18), "Metal")
            continue
        if dmg >= 2:
            continue
        mb.box((x, y, door_h / 2), (0.16, lw - 0.1, door_h - 0.1), "Metal")
    # roof sheets on the arch, ribs inside
    torn = set()
    if dmg == 1:
        torn = {(i, j) for i in range(seg) for j in range(8) if r.random() < 0.22}
    rf.style(kind=2)
    for i in range(seg):
        xa, xb = xs[i], xs[i + 1]
        for j in range(8):
            if (i, j) in torn or dmg >= 2:
                continue
            ya, yb = -hl - 0.3 + (2 * hl + 0.6) * j / 8, -hl - 0.3 + (2 * hl + 0.6) * (j + 1) / 8
            xo = 0.3 if i == 0 else 0.0
            xo2 = 0.3 if i == seg - 1 else 0.0
            pts = [(xa - xo, ya, arch(xa) - 0.05), (xb + xo2, ya, arch(xb) - 0.05), (xb + xo2, yb, arch(xb) - 0.05),
                   (xa - xo, yb, arch(xa) - 0.05)]
            up = (-(arch(xb) - arch(xa)), 0.0, xb - xa)
            _quad(rf, pts, "Metal", up)
            _quad(rf, [(q[0], q[1], q[2] - 0.12) for q in pts], "Metal", (-up[0], 0.0, -up[2]))
    mb.style(kind=3)
    for k in range(6):
        y = -hl + 1.0 + k * (2 * hl - 2.0) / 5
        if dmg >= 2 and k % 2 == 0:
            continue
        for i in range(seg):
            xa, xb = xs[i], xs[i + 1]
            if dmg >= 2:
                continue
            a = Vector((xa, y, arch(xa) - 0.5))
            b = Vector((xb, y, arch(xb) - 0.5))
            mb.oriented_box((a + b) / 2, b - a, (0, 0, 1), ((b - a).length + 0.1, 0.25, 0.7), "Metal")
        if dmg < 2:
            mb.box((-hw + 0.2, y, ze / 2), (0.35, 0.35, ze), "Metal")
    faces = [((-hw, 0.0), (-1, 0), (0, 1), hl), ((0.0, -hl), (0, -1), (1, 0), hw), ((0.0, hl), (0, 1), (1, 0), hw)]
    if dmg == 1:
        _holes(mb, r, faces, 6, 2.0, ze - 2.0)
        for k in range(3):
            _heap(h.debris, r, r.uniform(-hw + 4, hw - 4), r.uniform(-hl + 4, hl - 4), 1.6, 1.6, 0.8, n=2, mat="Metal")
    elif dmg >= 2:
        _cut(mb, first_w, 2.6, (0.05, 0.04))
        for k in range(3):
            y = r.uniform(-hl + 4, hl - 4)
            a = Vector((-hw + 1.0, y + r.uniform(-2, 2), 0.6))
            b = Vector((hw - 3.0, y + r.uniform(-3, 3), r.uniform(1.0, 2.5)))
            mb.style(kind=1)
            mb.oriented_box((a + b) / 2, b - a, (0, 0, 1), ((b - a).length, 0.3, 0.7), "Metal")
        for k in range(6):
            _heap(h.debris, r, r.uniform(-hw + 4, hw - 4), r.uniform(-hl + 4, hl - 4), 2.4, 2.4, 1.2, n=2,
                  mat="Metal")
    h.finish()


# -- airfield: control building ---------------------------------------------------------


@env_part("airfield_tower")
def airfield_tower(model, name, p, box):
    """The airfield control building of the 1930s (Flugleitung): two
    plastered storeys under a flat roof with a parapet, windows on all
    sides, the door to the apron (+X), and on the roof an octagonal glazed
    control room with a flat overhanging roof and a mast. Not the modern
    control tower. Occupied. `damage` 1: the glazing blown, the control
    room's roof torn, holes; 2: walls of about 4 m. Parameters: `seed`,
    `cabin` ([radius, height])."""
    h = House(model, name, p, box, "Plaster", 0)
    r = h.r
    H, hw, hl = box.height, box.hw, box.hl
    mb, rf = h.walls, h.roof
    cr, ch = p.get("cabin", [3.2, 2.2])
    t = 0.4
    zt = 7.4
    first_w, first_r = len(mb.bm.faces), len(rf.bm.faces)
    hw, hl = hw - 0.1, hl - 0.1  # window sills stand 0.1 m out of the walls
    h.plinth(-hw + 0.03, hw - 0.03, -hl + 0.03, hl - 0.03, 0.4, kind=1)
    for axis, coord, side, u0, u1, nwin in (("x", hw, 1, -hl, hl, 4), ("x", -hw, -1, -hl, hl, 4),
                                            ("y", hl, 1, -hw + t, hw - t, 2), ("y", -hl, -1, -hw + t, hw - t, 2)):
        ops = []
        for s, (z0, z1) in enumerate(((1.3, 2.9), (4.6, 6.3))):
            for k in range(nwin):
                u = u0 + (u1 - u0) * (k + 0.5) / nwin
                if axis == "x" and side > 0 and s == 0 and k == 1:
                    ops.append(Opening(u, 1.4, 0.4, 2.8, "door"))
                    continue
                ops.append(Opening(u, 1.3, z0, z1, "window"))
        h.wall(axis, coord, side, u0, u1, 0.4, zt, ops, t)
    h.flat_roof(-hw + t, hw - t, -hl + t, hl - t, zt, kind_mat="Plaster", kind=1, beams=False)
    mb.style(kind=0)
    for x0, x1, y0, y1 in ((-hw, hw, -hl, -hl + 0.3), (-hw, hw, hl - 0.3, hl), (-hw, -hw + 0.3, -hl, hl),
                           (hw - 0.3, hw, -hl, hl)):
        mb.box(((x0 + x1) / 2, (y0 + y1) / 2, zt + 0.45), (x1 - x0, y1 - y0, 0.9), "Plaster")
    mb.style(kind=1)
    mb.box((0, 0, zt + 0.95), (2 * hw, 2 * hl, 0.1), "Stone")
    # the control room
    cx, cy = hw - cr - 0.6, -hl + cr + 0.8
    z0 = zt + 0.6
    zg0, zg1 = z0 + 0.9, z0 + 0.9 + ch
    mb.style(kind=0)
    mb.cylinder((cx, cy, zt), (cx, cy, zg0), cr, cr, seg=8, mat="Plaster", smooth=False, phase=math.pi / 8)
    for k in range(8):
        a = math.pi / 8 + 2 * math.pi * k / 8
        b = a + 2 * math.pi / 8
        pa = (cx + cr * math.cos(a), cy + cr * math.sin(a))
        pb = (cx + cr * math.cos(b), cy + cr * math.sin(b))
        n = (math.cos(a + math.pi / 8), math.sin(a + math.pi / 8), 0.0)
        mb.style(kind=0)
        if h.damage == 0:
            _quad(mb, [(pa[0], pa[1], zg0), (pb[0], pb[1], zg0), (pb[0], pb[1], zg1), (pa[0], pa[1], zg1)], "Glass",
                  n, [(SASH + 0.001, 0.0), (SASH + 0.999, 0.0), (SASH + 0.999, 1.0), (SASH + 0.001, 1.0)])
        mb.style(kind=3)
        mb.box((pa[0], pa[1], (zg0 + zg1) / 2), (0.15, 0.15, zg1 - zg0), "Metal")
    rf.style(kind=2)
    rf.cylinder((cx, cy, zg1), (cx, cy, zg1 + 0.35), cr + 0.7, cr + 0.7, seg=8, mat="Stone", smooth=False,
                phase=math.pi / 8)
    mb.style(kind=3)
    mb.cylinder((cx, cy, zg1 + 0.35), (cx, cy, H), 0.07, 0.05, seg=4, mat="Metal", smooth=False)
    mb.box((cx, cy, H - 1.0), (1.4, 0.05, 0.05), "Metal")
    # a dark interior seen through the glass
    mb.style(kind=3)
    mb.cylinder((cx, cy, zg0 - 0.1), (cx, cy, zg1 - 0.1), cr - 0.5, cr - 0.5, seg=8, mat="Wood", smooth=False)
    faces = _side_faces(-hw, hw, -hl, hl)
    if h.damage == 1:
        _cut(rf, first_r, zg1 - 0.5, (0.3, -0.2))
        _holes(mb, r, faces, 4, 1.0, 5.5)
        _heap(h.debris, r, hw - 1.2, 0.0, 0.8, 2.0, 0.8, n=2, mat="Stone")
    elif h.damage >= 2:
        _cut(mb, first_w, 4.2, (0.1, 0.06))
        _cut(rf, first_r, 0.0, (0.0, 0.0))
        h.rubble(-hw + 1, hw - 1, -hl + 1, hl - 1, 4, mats=("Stone", "Plaster"), height=1.6, size=1.4)
    h.finish()


# -- railway: station building ----------------------------------------------------------


@env_part("station_building")
def station_building(model, name, p, box):
    """The station building of a middling town (Empfangsgebaeude): a
    middle part of three storeys (the booking hall) under a hip roof,
    stepping 2 m out to the street (+X), between two wings of two storeys,
    all of plaster with stone frames and cornices (`house`), merged into
    one variant; tall arched doors to the street, and on the track side
    (-X) a platform under a canopy on iron posts along the whole length.
    Occupied. Parameters: `seed`, `damage`, `middle` ([length, width,
    height]), `wing` ([length, width, height]), `canopy` (depth)."""
    seed = p.get("seed", 1)
    dmg = p.get("damage", 0)
    ml, mw, mh = p.get("middle", [26.0, 14.0, 21.0])
    wl, ww, wh = p.get("wing", [32.0, 12.0, 14.5])
    cd = p.get("canopy", 4.0)
    kind = p.get("wall_kind", 0)
    hw, hl = box.hw, box.hl
    x_track = -hw + cd  # the track-side wall line
    common = {"wall": "Plaster", "wall_kind": kind, "wall_t": 0.5, "plinth": 0.8, "roof": "hip", "roof_kind": 0,
              "cornice": True, "chimney": True}
    mid = dict(common, storey_hs=[5.0, 4.0, 3.8], knee=0.3, eave=0.6, windows_long=6, windows_short=3,
               window=[1.4, 2.4], door=["+x", 2.6])
    wing = dict(common, storey_hs=[4.6, 3.8], knee=0.3, eave=0.55, windows_long=7, windows_short=3,
                window=[1.2, 2.0], door=["+x", 1.6])
    bodies = [(f"{name}__m", mid, (ml, mw, mh), (x_track + mw / 2, 0.0))]
    for sgn in (-1, 1):
        bodies.append((f"{name}__w{'p' if sgn > 0 else 'n'}", wing, (wl, ww, wh),
                       (x_track + ww / 2, sgn * (ml / 2 + wl / 2 - 0.01))))
    parts = []
    for sub, params, (bl, bw, bh), (ox, oy) in bodies:
        _house(model, sub, _sub(p, params), Box(bl, bw, bh))
        _shift(model, sub, ox, oy)
        parts.append(sub)
    for key in ("middle", "wing", "canopy", "wall_kind"):
        p.get(key)
    model.group(name)
    model.part_props[name] = {"damage": ["intact", "damaged", "ruin"][dmg]}
    for slot in ("Walls", "Roof", "Floor", "Debris"):
        target = None
        for sub in parts:
            src = f"{sub}_{slot}"
            if src not in model.parts:
                continue
            if target is None:
                target = model.mb(f"{name}_{slot}", parent=name)
            _merge(target, model.parts[src]["mb"])
            model.drop(src)
    for sub in parts:
        if sub in model.groups:
            model.groups.remove(sub)
        model.part_props.pop(sub, None)
    r = rng(seed * 13 + 7)
    walls = model.mb(f"{name}_Walls", parent=name)
    roof = model.mb(f"{name}_Roof", parent=name)
    first, first_r = len(walls.bm.faces), len(roof.bm.faces)
    # the house platform and its canopy on the track side
    walls.style(kind=2)
    walls.box(((-hw + x_track) / 2, 0.0, 0.3), (cd, 2 * hl, 0.6), "Stone")
    walls.style(kind=1)
    walls.box((-hw + 0.2, 0.0, 0.3), (0.4, 2 * hl, 0.62), "Stone")
    lost = set(r.sample(range(15), 4)) if dmg == 1 else set()
    walls.style(kind=3)
    for k in range(15):
        y = -hl + 1.5 + k * (2 * hl - 3.0) / 14
        if k in lost or dmg >= 2:
            continue
        walls.cylinder((-hw + 0.7, y, 0.6), (-hw + 0.7, y, 4.6), 0.12, 0.12, seg=6, mat="Metal", smooth=False)
        walls.box(((-hw + 0.7 + x_track) / 2, y, 4.55), (cd - 0.7, 0.12, 0.25), "Metal")
    if dmg < 2:
        roof.style(kind=1)
        pts = [(-hw, -hl, 4.75), (-hw, hl, 4.75), (x_track, hl, 5.25), (x_track, -hl, 5.25)]
        _quad(roof, pts, "Roof", (-0.5, 0, cd))
        _quad(roof, [(q[0], q[1], q[2] - 0.15) for q in pts], "Roof", (0.5, 0, -cd))
        walls.style(kind=2)
        walls.box((-hw + 0.05, 0.0, 4.6), (0.1, 2 * hl, 0.5), "Wood")
    # a clock gable over the middle on the street side
    zc = mh - 6.5
    if dmg < 2:
        _dial(walls, (x_track + mw + 0.02, 0.0, zc + 0.2), (1, 0), 1.1)
    if dmg == 1:
        _cut(roof, first_r, 4.9, (0.0, 0.25))
        deb = model.mb(f"{name}_Debris", parent=name)
        _heap(deb, r, -hw + cd / 2, r.uniform(-hl * 0.5, hl * 0.5), cd * 0.4, 4.0, 1.2, n=3, mat="Stone")
    _drop_empty(model, name)


# -- railway: platform canopy -----------------------------------------------------------


@env_part("platform_roof")
def platform_roof(model, name, p, box):
    """A 30 m piece of an island platform with its canopy (Bahnsteigdach):
    a raised concrete platform with light edges, a middle row of iron
    columns every 7.5 m carrying a shallow umbrella roof of boards and tar
    paper with a wooden fascia. Open: it hides nothing; infantry walks
    under it, vehicles do not climb the platform. Pieces join end to end
    along Y. `damage` 1: half the roof down on one side, a column bent; 2:
    the roof on the platform, column stumps. Parameters: `seed`,
    `platform` ([width, height])."""
    model.group(name)
    r = rng(p.get("seed", 1))
    dmg = p.get("damage", 0)
    model.part_props[name] = {"damage": ["intact", "damaged", "ruin"][dmg]}
    mb = model.mb(f"{name}_Walls", parent=name)
    rf = model.mb(f"{name}_Roof", parent=name)
    fl = model.mb(f"{name}_Floor", parent=name)
    H, hw, hl = box.height, box.hw, box.hl
    pw, ph = p.get("platform", [6.0, 0.55])
    fl.style(kind=2)
    fl.box((0, 0, ph / 2), (pw, 2 * hl, ph), "Stone")
    fl.style(kind=1)
    for s in (-1, 1):
        fl.box((s * (pw / 2 - 0.25), 0, ph + 0.01), (0.5, 2 * hl, 0.04), "Stone")
    zr = H
    ze = H - 0.55
    n = 4
    bent = r.randrange(n) if dmg == 1 else -1
    mb.style(kind=3)
    for k in range(n):
        y = -hl + 2 * hl * (k + 0.5) / n
        if dmg >= 2:
            mb.cylinder((0, y, ph), (0, y, ph + r.uniform(0.6, 1.5)), 0.13, 0.13, seg=6, mat="Metal", smooth=False)
            continue
        top = (r.uniform(-0.8, 0.8), y, zr - 0.3) if k == bent else (0, y, zr - 0.3)
        mb.cylinder((0, y, ph), top, 0.13, 0.12, seg=6, mat="Metal", smooth=False)
        if k != bent:
            mb.box((0, y, zr - 0.45), (2 * hw - 1.0, 0.16, 0.3), "Metal")
    mb.box((0, 0, zr - 0.25), (0.25, 2 * hl, 0.3), "Metal")
    if dmg < 2:
        sides = (-1, 1) if dmg == 0 else (r.choice((-1, 1)),)
        for s in sides:
            pts = [(0, -hl, zr), (0, hl, zr), (s * hw, hl, ze), (s * hw, -hl, ze)]
            rf.style(kind=1)
            _quad(rf, pts, "Roof", (s * (zr - ze), 0, hw))
            rf.style(kind=3)
            _quad(rf, [(q[0], q[1], q[2] - 0.12) for q in pts], "Roof", (-s * (zr - ze), 0, -hw))
            mb.style(kind=2)
            mb.box((s * (hw - 0.04), 0, ze - 0.2), (0.08, 2 * hl, 0.4), "Wood")
        if dmg == 1:
            s = -sides[0]
            a = Vector((s * 0.4, -hl * 0.6, ph + 0.2))
            mb.style(kind=1)
            pts = [(s * 0.3, -hl + 1.0, zr - 0.6), (s * 0.3, hl - 2.0, zr - 0.9), (s * hw * 0.9, hl - 4.0, ph + 0.4),
                   (s * hw * 0.9, -hl + 3.0, ph + 0.3)]
            _quad(rf, pts, "Roof", (s, 0, 1))
    else:
        rf.style(kind=1)
        for k in range(3):
            y = -hl + 2 * hl * (k + 0.5) / 3
            a = r.uniform(-0.08, 0.08)
            rf.oriented_box((r.uniform(-0.5, 0.5), y, ph + 0.5), (math.sin(a), math.cos(a), 0.05), (1, 0, 0.1),
                            (2 * hl / 3 - 2.0, 2 * hw - 2.5, 0.15), "Roof")
        _heap(fl, r, 0.0, 0.0, 1.5, hl * 0.6, 0.8, n=3, mat="Wood")
    _drop_empty(model, name)


# -- railway: engine shed ---------------------------------------------------------------


@env_part("engine_shed")
def engine_shed(model, name, p, box):
    """A rectangular engine shed of brick for three tracks along Y: walls
    with pilasters and tall arched windows, three arched doorways with
    folded wooden doors at the +Y end, round windows in the -Y gable, a
    slate saddle roof with a row of smoke hoods over every track, rails and
    inspection pits inside. Occupied. `damage` 1: roof holes, shell holes;
    2: walls of about 4 m, fallen roof trusses and heaps. Parameters:
    `seed`, `eaves`, `tracks`."""
    h = House(model, name, p, box, "Stone", 3)
    r = h.r
    H, hw, hl = box.height, box.hw, box.hl
    mb, rf, fl = h.walls, h.roof, h.floor
    ze = p.get("eaves", 8.0)
    tracks = p.get("tracks", 3)
    t = 0.6
    first_w, first_r = len(mb.bm.faces), len(rf.bm.faces)
    ox = 0.4  # roof overhang
    x0, x1 = -hw + ox, hw - ox
    y0, y1 = -hl + ox, hl - 2.6
    fl.style(kind=2)
    fl.box((0, 0, 0.05), (x1 - x0, 2 * hl - 0.2, 0.1), "Stone")
    xs = [x0 + (x1 - x0) * (k + 0.5) / tracks for k in range(tracks)]
    fl.style(kind=3)
    for x in xs:
        for s in (-0.72, 0.72):
            fl.box((x + s, 0, 0.17), (0.08, 2 * hl - 0.2, 0.14), "Metal")
    # long walls (+-X) with pilasters and arched windows
    n = 8
    for s in (-1, 1):
        x = x1 if s > 0 else x0
        ops = [Opening(y0 + (y1 - y0) * (k + 0.5) / n, 2.2, 2.0, ze - 1.4, "arch_window") for k in range(n)]
        h.wall("x", x, s, y0, y1, 0.0, ze, ops, t)
        mb.style(kind=3)
        for k in range(n + 1):
            y = y0 + (y1 - y0) * k / n
            mb.box((x + s * 0.12, y, ze / 2), (0.25, 0.8, ze), "Stone")
        mb.style(kind=1)
        mb.box((x + s * 0.1, 0, ze - 0.2), (0.3, y1 - y0, 0.4), "Stone")
    # +Y end: three arched doorways; -Y end: closed with round windows
    door_w, door_h = 4.8, 6.2
    ops = [Opening(x, door_w, 0.0, door_h, "passage") for x in xs]
    h.wall("y", y1, 1, x0 + t, x1 - t, 0.0, ze, ops, t)
    h.wall("y", y0, -1, x0 + t, x1 - t, 0.0, ze, [], t)
    mb.style(kind=2)
    for x in xs:
        for s in (-1, 1):
            mb.box((x + s * (door_w / 2 + 0.05), y1 + 1.2, door_h / 2), (0.12, 2.4, door_h - 0.2), "Wood")
        _window(mb, (x, y0 - 0.32), (0, -1), (1, 0), 1.6, 4.0, 5.6, arched=False)
    # gables and roof
    zr = H - 1.5
    _saddle(rf, mb, x0, x1, y0, y1, ze, zr, "y", over=ox, wall="Stone", wall_kind=3, roof_kind=1)
    mb.style(kind=3)
    for x in xs:
        zx = ze + (zr - ze) * (1.0 - abs(x) / ((x1 - x0) / 2))
        for k in range(4):
            y = y0 + (y1 - y0) * (k + 0.5) / 4
            mb.box((x, y, zx + 0.5), (1.0, 1.4, 1.6), "Metal")
            mb.box((x, y, zx + 1.4), (1.4, 1.8, 0.15), "Metal")
    # a dark inside behind the doors
    mb.style(kind=3)
    mb.box((0, y0 + 2.0, ze / 2), (x1 - x0 - 2 * t - 0.1, 0.2, ze - 0.2), "Wood")
    faces = _side_faces(x0, x1, y0, y1)
    if h.damage == 1:
        _cut(rf, first_r, zr - 1.2, (0.15, -0.12))
        _holes(mb, r, faces, 6, 1.5, ze - 2.5)
        _heap(h.debris, r, x1 + 1.0, r.uniform(-hl * 0.5, hl * 0.5), 1.0, 2.0, 1.0, n=2, mat="Stone")
    elif h.damage >= 2:
        _cut(mb, first_w, 4.0, (0.08, -0.05))
        _cut(rf, first_r, 0.0, (0.0, 0.0))
        h.rubble(x0 + 1, x1 - 1, y0 + 1, y1 - 1, 8, mats=("Stone",), height=2.0, size=2.0)
    h.finish()


# -- railway: signal box ----------------------------------------------------------------


@env_part("signal_box")
def signal_box(model, name, p, box):
    """A signal box (Stellwerk): a brick ground floor with the lever
    linkage behind small windows, the operating room above with a window
    band on all sides, a slate hip roof with a chimney, an outside stair
    to the upper door on the +Y end. Occupied. `damage` 1: the window band
    blown, roof holes; 2: the brick ground floor stands. Parameters:
    `seed`."""
    h = House(model, name, p, box, "Stone", 3)
    r = h.r
    H, hw, hl = box.height, box.hw, box.hl
    mb, rf = h.walls, h.roof
    over = 0.6
    x0, x1, y0, y1 = -hw + over, hw - over, -hl + over, hl - 1.15
    z1, z2 = 3.8, 7.0
    t = 0.4
    first_w, first_r = len(mb.bm.faces), len(rf.bm.faces)
    for axis, coord, side, u0, u1, nwin in (("x", x1, 1, y0, y1, 3), ("x", x0, -1, y0, y1, 3),
                                            ("y", y1, 1, x0 + t, x1 - t, 1), ("y", y0, -1, x0 + t, x1 - t, 1)):
        ops = [Opening(u0 + (u1 - u0) * (k + 0.5) / nwin, 0.9, 1.6, 2.6, "window") for k in range(nwin)]
        h.wall(axis, coord, side, u0, u1, 0.0, z1, ops, t)
    mb.style(kind=1)
    mb.box(((x0 + x1) / 2, (y0 + y1) / 2, z1 + 0.1), (x1 - x0 + 0.2, y1 - y0 + 0.2, 0.2), "Stone")
    # the operating room: plaster posts and a band of windows
    h.wall_mat, h.wall_kind = "Plaster", 0
    for axis, coord, side, u0, u1, nwin in (("x", x1, 1, y0, y1, 5), ("x", x0, -1, y0, y1, 5),
                                            ("y", y1, 1, x0 + t, x1 - t, 2), ("y", y0, -1, x0 + t, x1 - t, 2)):
        ops = [] if h.damage else [Opening(u0 + (u1 - u0) * (k + 0.5) / nwin, (u1 - u0) / nwin - 0.35, z1 + 1.0,
                                           z2 - 0.4, "window") for k in range(nwin)]
        if axis == "y" and side > 0:
            ops = [Opening((u0 + u1) / 2, 1.0, z1 + 0.2, z1 + 2.4, "door")]
        h.wall(axis, coord, side, u0, u1, z1 + 0.2, z2, ops, t)
    if h.damage:
        for c, n, tt, w in _side_faces(x0, x1, y0, y1):
            _dark(mb, c, n, tt, 2 * w - 1.0, z1 + 1.0, z2 - 0.4)
    _hip(rf, x0, x1, y0, y1, z2, H - 0.6, over=over, roof_kind=1)
    mb.style(kind=3)
    mb.box((x0 + 1.2, (y0 + y1) / 2, H - 0.8), (0.6, 0.6, 1.6), "Stone")
    # outside stair to the upper door
    mb.style(kind=2)
    steps = 10
    for k in range(steps):
        z = z1 * (k + 1) / steps
        x = x0 + 0.6 + (x1 - x0 - 1.8) * k / steps
        mb.box((x, y1 + 0.6, z - 0.1), (0.5, 1.0, 0.2), "Wood")
    mb.box(((x0 + x1) / 2, y1 + 0.6, z1 + 0.1), (1.4, 1.1, 0.2), "Wood")
    faces = _side_faces(x0, x1, y0, y1)
    if h.damage == 1:
        _cut(rf, first_r, z2 + 1.2, (0.25, 0.15))
        _holes(mb, r, faces, 3, 0.8, z1 - 0.5)
    elif h.damage >= 2:
        _cut(mb, first_w, z1 + 0.6, (0.1, 0.05))
        _cut(rf, first_r, 0.0, (0.0, 0.0))
        h.rubble(x0 + 0.5, x1 - 0.5, y0 + 0.5, y1 - 0.5, 3, mats=("Stone", "Wood"), height=1.2, size=1.0)
    h.finish()


# -- arch viaduct -----------------------------------------------------------------------


@env_part("viaduct_arch")
def viaduct_arch(model, name, p, box):
    """One 20 m span of a masonry arch viaduct along Y for a double-track
    railway: half a pier at each end (pieces join end to end and share
    their piers), the arch (semicircular, segmental where the viaduct is
    low), spandrels with a voussoir band on both faces, a cornice and
    parapets, a ballast bed with two tracks on top. The piers reach
    `embed` (default 6 m) below the ground (they stand in slopes). Open
    under the arch. `damage` 1: a broken parapet and deck edge, shell holes,
    rubble below; 2: the arch has fallen: pier stumps, a rubble heap under
    the span, rails hanging into the gap. Parameters: `seed`, `pier`
    (half pier along Y)."""
    model.group(name)
    r = rng(p.get("seed", 1))
    dmg = p.get("damage", 0)
    embed = p.get("embed", 6.0)
    model.part_props[name] = {"damage": ["intact", "damaged", "ruin"][dmg], "env_embed_m": embed}
    body = model.mb(f"{name}_Walls", parent=name)
    rail = model.mb(f"{name}_Rail", parent=name)
    fl = model.mb(f"{name}_Floor", parent=name)
    H, hw, hl = box.height, box.hw, box.hl
    pier = p.get("pier", 1.5)
    zt = H - 1.05  # track level (top of the ballast)
    zd = zt - 0.4  # top of the masonry
    crown = zd - 1.6
    span = 2 * hl - 2 * pier
    half = span / 2
    spring = max(1.0, crown - half)
    rise = crown - spring
    rc = (half * half + rise * rise) / (2 * rise)
    xw = hw - 0.35  # half width of the masonry body

    def bottom(y):
        """Intrados height at y (-embed in the piers)."""
        u = abs(y)
        if u >= half - 1e-6:
            return -embed
        return spring + math.sqrt(max(0.0, rc * rc - u * u)) - (rc - rise)

    ys = [-hl, -half]
    for i in range(1, 16):
        ys.append(-half + span * i / 16)
    ys += [half, hl]
    ys = sorted(set(round(y, 4) for y in ys))
    first = len(body.bm.faces)
    ruin = dmg >= 2
    stumps = (r.uniform(0.45, 0.7) * H, r.uniform(0.45, 0.7) * H)
    # rubble masonry of grey quarry stone (the Rock slot, like the castle ruin of
    # 139), dressed stone (ashlar) for the voussoirs, pier caps and cornice
    body.style(kind=0)
    for ya, yb in zip(ys, ys[1:]):
        za, zb = bottom(ya + 1e-4), bottom(yb - 1e-4)
        if ruin and za > -embed + 0.1:
            continue
        top = zd
        if ruin:
            top = stumps[0] if ya < 0 else stumps[1]
        prof = [(ya, za), (yb, zb), (yb, top), (ya, top)]
        body.style(kind=0)
        body.extrude_x(prof, -xw, xw, "Rock")
        if za > 0.01 and not ruin:
            body.style(kind=1)
            for s in (-1, 1):
                band = [(ya, za), (yb, zb), (yb, zb + 0.8), (ya, za + 0.8)]
                body.extrude_x(band, xw if s > 0 else -xw - 0.08, xw + 0.08 if s > 0 else -xw, "Stone")
    # battered pier faces and pier caps at the spring
    for sy in (-1, 1):
        yc = sy * (hl - pier / 2)
        top = spring if not ruin else min(stumps[0 if sy < 0 else 1], spring)
        body.style(kind=0)
        body.box((0, yc, (-embed + top) / 2), (2 * xw + 0.5, pier, top + embed), "Rock")
        if not ruin:
            body.style(kind=1)
            body.box((0, yc, spring + 0.2), (2 * xw + 0.7, pier + 0.02, 0.4), "Stone")
    if not ruin:
        # cornice, parapets, ballast and tracks
        body.style(kind=1)
        body.box((0, 0, zd - 0.25), (2 * hw, 2 * hl, 0.5), "Stone")
        broken = (r.uniform(-hl + 3, hl - 6), 5.0) if dmg == 1 else None
        broken_side = r.choice((-1, 1))
        for s in (-1, 1):
            if broken and s == broken_side:
                ya, yb = broken[0], broken[0] + broken[1]
                for a, b in ((-hl, ya), (yb, hl)):
                    body.box((s * (hw - 0.25), (a + b) / 2, (zd + H) / 2), (0.5, b - a, H - zd), "Stone")
            else:
                body.box((s * (hw - 0.25), 0, (zd + H) / 2), (0.5, 2 * hl, H - zd), "Stone")
        fl.style(kind=1)
        fl.box((0, 0, (zd + zt) / 2), (2 * hw - 1.0, 2 * hl, zt - zd), "Ground")
        rail.style(kind=2)
        for x in (-1.8, 1.8):
            rail.box((x, 0, zt + 0.03), (2.5, 2 * hl, 0.06), "Wood")
        rail.style(kind=0)
        for x in (-1.8, 1.8):
            for s in (-0.72, 0.72):
                rail.box((x + s, 0, zt + 0.12), (0.08, 2 * hl, 0.14), "Metal")
        if dmg == 1:
            _cut(body, first, zd + 2.0, (broken_side * 0.6, 0.0))
            faces = [((s * xw, 0.0), (s, 0), (0, 1), hl - pier) for s in (-1, 1)]
            _holes(body, r, faces, 4, max(spring, crown - 3.0), zd - 1.0, size=(1.2, 1.2))
            _heap(fl, r, broken_side * (hw - 2.0), broken[0] + 2.5, 1.0, 2.5, 1.6, n=3, mat="Stone")
    else:
        # the rubble under the fallen arch, rails hanging into the gap
        for k in range(5):
            y = -half + span * (k + 0.5) / 5
            fl.style(kind=0)
            fl.blob((0.0, y, 0.0), (hw * 0.8, span / 5 * 0.8, r.uniform(2.6, 3.6)), "Stone",
                    seg=7, rings=3, rng=r, rough=0.3, flat_bottom=0.0, smooth=False)
        rail.style(kind=0)
        for x in (-1.8, 1.8):
            for sy in (-1, 1):
                a = Vector((x, sy * (hl - 0.5), stumps[0 if sy < 0 else 1] + 0.2))
                b = Vector((x + r.uniform(-0.6, 0.6), sy * (hl - pier - 3.5), max(1.0, a.z - 6.0)))
                rail.oriented_box((a + b) / 2, b - a, (1, 0, 0), ((b - a).length, 1.6, 0.14), "Metal")
    _drop_empty(model, name)
