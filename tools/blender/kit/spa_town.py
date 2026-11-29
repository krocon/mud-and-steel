"""Buildings of a small German spa town in the low mountains around 1944
(prompt 139): the pieces of a castle ruin (a stretch of curtain wall with
breaches, a round bastion, the keep, the empty shell of the great hall and
the gate tower with its passage), a villa of about 1900, the long spa house
(Kurhaus) and a stone lookout tower of the kind built on many summits
around 1900. The half-timbered town houses are `house` blueprints with the
timber drawn by the shader (`[surface] timber`, kit/buildings.py
`ground_wall`, `jetty`).

Building types, not copies: no real castle, villa or spa house is
reproduced; sizes are judgement values after the sources named in
data/catalog/neutral.toml. The castle pieces are ruins already: their
`Intact` variant is the ruin as it stands (broken crowns and shrubs),
`Damaged` has fresh breaches, `Ruin` is a rubble bank. Walls run along Y
like every boundary; the gate's passage runs along Y between its towers.
The keep and the lookout tower fall (prompt 137 rule) and have a `Debris`
variant like the clock tower (kit/city_landmarks.py).
"""

import math

from mathutils import Vector

from .buildings import House, Opening, house as _house
from .city_landmarks import _band, _holes
from .env import Box, env_part, rng
from .landmarks import _cut
from .registry import Params

CARD_SHRUB = 5
CARD_GRASS = 3
CARD_VINE = 13
# The masonry of the castle ruin: weathered rubble stone with cracks, streaks
# and moss on its ledges (the Rock slot of grown rock, prompt 074), so the
# ruins read old and grown into their hill.
MASONRY = "Rock"


# -- helpers ----------------------------------------------------------------------------


def _heap(mb, r, cx, cy, rx, ry, h, n=4, mat="Rock"):
    """Rubble heaps (as landmarks._rubble) cut flat at the ground, so an
    unfitted damaged variant is not lifted by them."""
    mb.style(kind=0)
    for _ in range(n):
        x, y = cx + r.uniform(-rx, rx), cy + r.uniform(-ry, ry)
        s = r.uniform(0.5, 1.0)
        mb.blob((x, y, h * s * 0.25), (rx * 0.35 * s + 0.4, ry * 0.35 * s + 0.4, h * s * 0.55), mat, seg=6, rings=2,
                rng=r, rough=0.3, flat_bottom=0.0, smooth=False)


def _shrub(mb, r, x, y, z, size=1.4, bound=None, top=None):
    """A small bush growing out of masonry: two crossed foliage cards, kept
    inside `bound` (half extents x, y) and under `top`."""
    mb.style(kind=0, wind=True)
    w = size * r.uniform(0.8, 1.3)
    a = r.uniform(0, math.pi)
    for k in range(2):
        ang = a + k * math.pi / 2
        c, s = math.cos(ang), math.sin(ang)
        half = w / 2
        if bound is not None:
            if abs(c) > 1e-3:
                half = min(half, (bound[0] - abs(x)) / abs(c))
            if abs(s) > 1e-3:
                half = min(half, (bound[1] - abs(y)) / abs(s))
        ht = w * 0.8 if top is None else min(w * 0.8, top - (z - 0.15))
        if half < 0.2 or ht < 0.2:
            continue
        mb.card((x, y, z - 0.15), (c, s, 0), (0, 0, 1), 2 * half, ht, CARD_SHRUB, anchor="bottom")
    mb.style(wind=False)


def _tops(r, u0, u1, low, high, step=(0.6, 1.1), walk=0.12):
    """A broken crown: (u, z) points from u0 to u1 between `low` and
    `high`, the highest point raised to `high` exactly."""
    pts = []
    u = u0
    z = r.uniform(low + (high - low) * 0.5, high)
    while u <= u1 + 1.0:
        pts.append([u, z])
        u += r.uniform(*step)
        z = min(high, max(low, z + r.uniform(-walk, walk) * (high - low) * 2.0))
    k = max(range(len(pts)), key=lambda i: pts[i][1])
    pts[k][1] = high
    return pts


def _notch(tops, ua, ub, z, edge=1.4):
    """Lowers the crown between ua and ub to z (a breach), with sloping edges."""
    for pt in tops:
        u = pt[0]
        if ua <= u <= ub:
            pt[1] = min(pt[1], z)
        elif ua - edge < u < ua:
            pt[1] = min(pt[1], z + (pt[1] - z) * (ua - u) / edge)
        elif ub < u < ub + edge:
            pt[1] = min(pt[1], z + (pt[1] - z) * (u - ub) / edge)


def _dark(mb, c, n, t, w, z0, z1):
    """A dark opening (slit, putlog hole) as a quad on a wall face."""
    mb.style(kind=3)
    a = Vector((c[0], c[1], 0)) + Vector((n[0], n[1], 0)) * 0.03 - Vector((t[0], t[1], 0)) * (w / 2)
    b = a + Vector((t[0], t[1], 0)) * w
    pts = [(a.x, a.y, z0), (b.x, b.y, z0), (b.x, b.y, z1), (a.x, a.y, z1)]
    nn = Vector((n[0], n[1], 0.0))
    if (Vector(pts[1]) - Vector(pts[0])).cross(Vector(pts[2]) - Vector(pts[0])).dot(nn) < 0:
        pts = list(reversed(pts))
    mb.face(mb.verts(pts), "Wood")


def _ring(mb, r_foot, r_top, r_in, z0, h_nom, tops, mat="Stone", a0=0.0, skip=()):
    """A ring wall of len(tops) segments between z0 and each segment's top;
    the outer face leans in from `r_foot` at z0 to `r_top` at z0 + h_nom
    (a battered foot), the inner face is the chord at `r_in`."""
    n = len(tops)

    def ro(z):
        return r_foot + (r_top - r_foot) * min(1.0, max(0.0, (z - z0) / h_nom))

    for k in range(n):
        if k in skip:
            continue
        zt = tops[k]
        if zt - z0 < 0.05:
            continue
        a, b = a0 + 2 * math.pi * k / n, a0 + 2 * math.pi * (k + 1) / n
        ca, sa, cb, sb = math.cos(a), math.sin(a), math.cos(b), math.sin(b)
        pts = [(ro(z0) * ca, ro(z0) * sa, z0), (ro(z0) * cb, ro(z0) * sb, z0),
               (r_in * cb, r_in * sb, z0), (r_in * ca, r_in * sa, z0),
               (ro(zt) * ca, ro(zt) * sa, zt), (ro(zt) * cb, ro(zt) * sb, zt),
               (r_in * cb, r_in * sb, zt), (r_in * ca, r_in * sa, zt)]
        v = mb.verts(pts)
        quads = [(0, 1, 2, 3), (4, 7, 6, 5), (0, 4, 5, 1), (1, 5, 6, 2), (2, 6, 7, 3), (3, 7, 4, 0)]
        faces = [mb.face([v[i] for i in q], mat) for q in quads]
        mb._shell(faces)


def _shift(model, name, dx, dy):
    """Moves every part of variant `name` by (dx, dy)."""
    for part in model.variant_parts(name):
        for vert in model.parts[part]["mb"].bm.verts:
            vert.co.x += dx
            vert.co.y += dy


def _sub(p, extra):
    """Parameters for an inner `house` call: seed and damage of the variant
    plus `extra`."""
    t = {"seed": p.get("seed", 1), "damage": p.get("damage", 0)}
    t.update(extra)
    return Params(t, "inner house")


# -- castle ruin: curtain wall ---------------------------------------------------------


@env_part("ruin_wall")
def ruin_wall(model, name, p, box):
    """A stretch of ruined curtain wall of rubble masonry along Y: the
    wall (`thick`, default 2 m) stands on a battered foot as wide as the
    box, its crown broken between 72 % and 100 % of the height on the
    faces and shrubs on the crown, a few slits and putlog holes.
    `piece`: "whole", "breach" (an old breach down to its rubble cone in the
    middle) or "breach_side" (broken off towards +Y, a lower notch
    elsewhere). `damage` 1: a fresh breach and fallen masonry on both sides;
    2: a bank of rubble with two stumps. Parameters: `seed`, `thick`."""
    h = House(model, name, p, box, MASONRY, 0)
    r = h.r
    H, hl, hw = box.height, box.hl, box.hw
    thick = p.get("thick", 2.0)
    piece = p.get("piece", "whole")
    mb = h.walls
    tops = _tops(r, -hl - 0.5, hl + 0.5, H * 0.72, H)
    breaches = []
    if piece == "breach":
        c = r.uniform(-3.0, 3.0)
        breaches.append((c - 2.6, c + 2.6, r.uniform(0.7, 1.1)))
    elif piece == "breach_side":
        breaches.append((hl - 5.5, hl + 1.0, r.uniform(0.6, 1.0)))
        c = r.uniform(-hl + 4.0, -2.0)
        _notch(tops, c - 1.5, c + 1.5, H * 0.5)
    if h.damage == 1:
        # the fresh breach where the old one is not
        c = -4.0 if piece == "breach_side" else (5.5 if breaches and breaches[0][0] < 0 else -5.5)
        breaches.append((c - 2.4, c + 2.4, 1.2))
    for ua, ub, z in breaches:
        _notch(tops, ua, ub, z)
    if h.damage >= 2:
        # the rubble bank: two stumps, the rest buried
        for pt in tops:
            pt[1] = min(pt[1], 2.2)
        for c in (r.uniform(-hl + 3, -2.0), r.uniform(2.0, hl - 3)):
            for pt in tops:
                if abs(pt[0] - c) < 1.6:
                    pt[1] = max(pt[1], r.uniform(3.2, 4.0))
    # the foot (battered, 1.2 m) and the wall on it
    foot = 1.2 if h.damage < 2 else 0.8
    ftops = [[u, min(z, foot)] for u, z in tops]
    h.wall("x", hw, 1, -hl, hl, 0.0, foot, [], 2 * hw, top=ftops)
    # the wall itself: its side profile (a smooth broken crown) across X
    prof = [(-hl, foot - 0.05)]
    for u, z in tops:
        if -hl < u < hl:
            prof.append((u, max(z, foot - 0.04)))
    prof.append((hl, max(foot - 0.04, min((zz for uu, zz in tops if abs(uu - hl) < 0.8), default=foot))))
    prof.insert(1, (-hl, max(foot - 0.04, min((zz for uu, zz in tops if abs(uu + hl) < 0.8), default=foot))))
    prof.append((hl, foot - 0.05))
    mb.style(kind=0)
    mb.extrude_x(list(reversed(prof)), -thick / 2, thick / 2, MASONRY)
    open_at = [((ua + ub) / 2, ub - ua) for ua, ub, _ in breaches]

    def solid(u, z):
        return all(abs(u - c) > w / 2 + 1.2 for c, w in open_at) and z < min(
            (zz for uu, zz in tops if abs(uu - u) < 1.0), default=0.0) - 0.8

    if h.damage < 2:
        # slits and putlog holes on both faces
        for sgn in (-1, 1):
            for _ in range(5):
                u, z = r.uniform(-hl + 1.5, hl - 1.5), r.uniform(1.8, H * 0.6)
                if solid(u, z + 0.8):
                    _dark(mb, (sgn * thick / 2, u), (sgn, 0), (0, 1), 0.22, z, z + 0.25)
            for _ in range(2):
                u, z = r.uniform(-hl + 2.0, hl - 2.0), r.uniform(2.5, H * 0.55)
                if solid(u, z + 1.4):
                    _dark(mb, (sgn * thick / 2, u), (sgn, 0), (0, 1), 0.18, z, z + 1.1)
        # shrubs on the crown
        for _ in range(4):
            u = r.uniform(-hl + 1.0, hl - 1.0)
            z = min((zz for uu, zz in tops if abs(uu - u) < 0.5), default=0.0)
            if z > 2.0:
                _shrub(mb, r, r.uniform(-0.4, 0.4), u, z, 1.2, bound=(hw, hl), top=H)
    # rubble cones in the breaches, fallen stones along the foot
    for ua, ub, z in breaches:
        w = min(ub, hl) - max(ua, -hl)
        c = (max(ua, -hl) + min(ub, hl)) / 2
        _heap(h.floor, r, 0.0, c, hw * 0.35, w * 0.45, 1.8 if h.damage == 1 else 1.4, n=4)
        if h.debris is not None:
            for sgn in (-1, 1):
                _heap(h.debris, r, sgn * hw * 0.45, c + r.uniform(-1, 1), 0.3, 1.6, 1.1, n=2)
    if h.damage >= 2:
        for k in range(7):
            y = -hl + (k + 0.5) * 2 * hl / 7
            h.floor.style(kind=0)
            h.floor.blob((r.uniform(-0.3, 0.3), y, 0.0), (hw * 1.05, hl / 7 * 1.25, r.uniform(2.2, 2.8)), MASONRY,
                         seg=7, rings=3, rng=r, rough=0.3, flat_bottom=0.0, smooth=False)
    h.finish()


# -- castle ruin: round bastion ---------------------------------------------------------


@env_part("ruin_bastion")
def ruin_bastion(model, name, p, box):
    """A round bastion (rondel) of rubble masonry: a battered ring wall
    round an earth platform 2.5 m under the broken parapet, embrasures
    towards the field (-Y), the gorge open towards the court (+Y) where a
    ramp runs up. Open at the top: a position for infantry. `damage` 1: a
    fresh breach in the field face; 2: ring stumps round a rubble mound.
    Parameters: `seed`."""
    h = House(model, name, p, box, MASONRY, 0)
    r = h.r
    H, R = box.height, min(box.hw, box.hl)
    mb = h.walls
    seg = 28
    deck = H - 3.0
    a0 = -math.pi / 2  # segment 0 starts at -Y (the field)
    tops = []
    z = H
    for k in range(seg):
        z = min(H, max(H - 1.3, z + r.uniform(-0.5, 0.5)))
        tops.append(z)
    tops[r.randrange(seg)] = H
    # embrasures towards the field (segments near -Y), a collapsed piece
    for k in (2, 5, seg - 3, seg - 6):
        tops[k] = deck + 0.9
    for k in (9, 10):
        tops[k] = min(tops[k], H - 3.5)
    gorge = {seg // 2 - 1, seg // 2, seg // 2 + 1}
    for k in gorge:
        tops[k] = deck + 0.3
    if h.damage == 1:
        for k in (seg - 1, 0, 1):
            tops[k] = 3.0 + r.uniform(0.0, 1.0)
    if h.damage >= 2:
        tops = [min(t, r.uniform(2.8, 4.6)) for t in tops]
        deck = 1.2
    t_wall = 2.2
    _ring(mb, R, R - 0.45, R - t_wall, 0.0, 3.0, tops, mat=MASONRY, a0=a0)
    # the earth platform and the ramp up through the gorge
    h.floor.style(kind=0)
    plat = [((R - t_wall + 0.05) * math.cos(a0 + 2 * math.pi * k / seg),
             (R - t_wall + 0.05) * math.sin(a0 + 2 * math.pi * k / seg)) for k in range(seg)]
    h.floor.prism(plat, 0.0, deck, "Ground")
    if h.damage < 2:
        h.floor.style(kind=0)
        h.floor.extrude([(-1.8, R - t_wall - 0.5, 0.0), (-1.8, R - t_wall - 0.5, deck), (-1.8, R - 0.05, 0.0)],
                        (3.6, 0, 0), "Ground")
        # grass and shrubs on the platform and the crown
        for _ in range(6):
            a = r.uniform(0, 2 * math.pi)
            d = r.uniform(0.0, R - t_wall - 1.0)
            h.floor.style(kind=0, wind=True)
            h.floor.card((d * math.cos(a), d * math.sin(a), deck - 0.05), (math.cos(a), math.sin(a), 0), (0, 0, 1),
                         1.6, 0.6, CARD_GRASS, anchor="bottom")
            h.floor.style(wind=False)
        for k in r.sample(range(seg), 5):
            if k in gorge:
                continue
            a = a0 + 2 * math.pi * (k + 0.5) / seg
            rr = R - t_wall / 2
            _shrub(mb, r, rr * math.cos(a), rr * math.sin(a), tops[k], 1.3, bound=(R, R), top=H)
        # gun ports of the lower casemate, slits
        for k in (3, 7, seg - 4, seg - 8):
            a = a0 + 2 * math.pi * (k + 0.5) / seg
            n = (math.cos(a), math.sin(a))
            rr = R - 0.42
            _dark(mb, (rr * n[0], rr * n[1]), n, (-n[1], n[0]), 0.7, 3.4, 4.0)
    if h.damage == 1:
        _heap(h.debris, r, 0.0, -R + 1.2, 2.6, 1.2, 2.0, n=4)
    elif h.damage >= 2:
        _heap(h.debris, r, 0.0, 0.0, R * 0.55, R * 0.55, 3.0, n=6)
    h.finish()


# -- castle ruin: keep ------------------------------------------------------------------


@env_part("ruin_keep")
def ruin_keep(model, name, p, box):
    """The keep (Bergfried): a square tower of rubble masonry with walls
    2.5 m thick, roofless and hollow, the crown broken, the entrance high
    up at about 9 m, slits and a few windows near the top. Infantry
    does not occupy it. `damage` 1: the top shot down to about 20 m, shell
    holes; 2: the lowest quarter stands. `debris`: the band of the fallen
    tower. Parameters: `seed`."""
    r = rng(p.get("seed", 1))
    if p.get("debris", False):
        model.group(name)
        _band(model, name, box, r, MASONRY, 0, 5, 0.0)
        return
    h = House(model, name, p, box, MASONRY, 0)
    r = h.r
    H, hw = box.height, min(box.hw, box.hl)
    mb = h.walls
    t = 2.5
    s = hw - 0.25  # the shaft stands on a battered foot
    first = len(mb.bm.faces)
    for x0 in (-hw,):
        h.floor.style(kind=0)
        h.floor.prism([(x0, x0), (-x0, x0), (-x0, -x0), (x0, -x0)], 0.0, 1.6, MASONRY)
    ops = {
        "-y": [Opening(0.0, 1.2, 9.0, 11.2, "hole"), Opening(-1.5, 0.25, 15.0, 16.3, "hole"),
               Opening(1.2, 0.9, H - 5.5, H - 3.8, "hole")],
        "+y": [Opening(0.5, 0.25, 6.0, 7.3, "hole"), Opening(-1.0, 0.9, H - 5.0, H - 3.3, "hole")],
        "+x": [Opening(-1.0, 0.25, 12.0, 13.3, "hole"), Opening(0.8, 0.9, H - 5.5, H - 3.8, "hole")],
        "-x": [Opening(1.0, 0.25, 18.0, 19.3, "hole")],
    }
    sides = {"+x": ("x", s, 1, -s, s), "-x": ("x", -s, -1, -s, s),
             "+y": ("y", s, 1, -s + t, s - t), "-y": ("y", -s, -1, -s + t, s - t)}
    for side, (axis, coord, sgn, u0, u1) in sides.items():
        tops = _tops(r, u0 - 1.0, u1 + 1.0, H - 3.0, H, step=(0.7, 1.2))
        h.wall(axis, coord, sgn, u0, u1, 1.5, H, ops.get(side, []), t, top=tops)
    # a rubble floor inside, shrubs on the crown
    h.floor.style(kind=0)
    h.floor.blob((0.0, 0.0, 1.0), (s - t, s - t, 1.2), MASONRY, seg=6, rings=2, rng=r, rough=0.3,
                 flat_bottom=1.0, smooth=False)
    if h.damage == 0:
        for _ in range(4):
            x, y = r.choice([(-s + t / 2, r.uniform(-s, s)), (s - t / 2, r.uniform(-s, s)),
                             (r.uniform(-s, s), s - t / 2), (r.uniform(-s, s), -s + t / 2)])
            _shrub(mb, r, x, y, H - 2.6, 1.4, bound=(s, s), top=H)
    faces = [((n[0] * s, n[1] * s), n, (-n[1], n[0]), s) for n in ((1, 0), (-1, 0), (0, 1), (0, -1))]
    if h.damage == 1:
        _cut(mb, first, H * 0.72, (0.15, -0.1))
        _holes(mb, r, faces, 5, 4.0, H * 0.6)
        _heap(h.debris, r, 0.0, -s - 0.2, 2.5, 0.6, 1.6, n=3)
    elif h.damage >= 2:
        _cut(mb, first, H * 0.25, (0.12, 0.08))
        _holes(mb, r, faces, 3, 2.5, H * 0.22)
        for k in range(6):
            a = 2 * math.pi * k / 6
            _heap(h.debris, r, math.cos(a) * s * 0.7, math.sin(a) * s * 0.7, 2.0, 2.0, 2.4, n=1)
    h.finish()


# -- castle ruin: great hall (palas) ----------------------------------------------------


@env_part("ruin_palas")
def ruin_palas(model, name, p, box):
    """The great hall (Palas) as an empty shell: outer walls of rubble
    masonry for three storeys with window holes (small in the ground floor,
    tall ones above), beam holes along the lost floors, gable stumps on the
    short sides, no roof and no floors; grass, rubble and shrubs inside, so
    infantry occupies it. `damage` 1: a long wall partly down; 2: walls of
    about 4 m round rubble. Parameters: `seed`."""
    h = House(model, name, p, box, MASONRY, 0)
    r = h.r
    H = box.height
    mb = h.walls
    t = 1.4
    x0, x1, y0, y1 = -box.hw, box.hw, -box.hl, box.hl
    eave = H * 0.78
    ops = {"+x": [], "-x": [], "+y": [], "-y": []}
    for side, (u0, u1) in (("+x", (y0, y1)), ("-x", (y0, y1)), ("+y", (x0, x1)), ("-y", (x0, x1))):
        long = side[1] == "x"
        n = 6 if long else 2
        step = (u1 - u0 - 2 * t) / n
        for k in range(n):
            u = u0 + t + step * (k + 0.5)
            ops[side].append(Opening(u, 0.7, 1.8, 2.9, "hole"))
            ops[side].append(Opening(u, 1.3, 5.6, 7.8, "hole"))
            if long or k == 0:
                ops[side].append(Opening(u, 1.1, 9.6, 11.3, "hole"))
    ops["+x"].append(Opening((y0 + y1) / 2, 2.2, 0.0, 3.4, "hole"))
    tops = {}
    for side, (u0, u1) in (("+x", (y0, y1)), ("-x", (y0, y1)), ("+y", (x0, x1)), ("-y", (x0, x1))):
        if side[1] == "x":
            tops[side] = _tops(r, u0 - 1, u1 + 1, eave - 1.6, eave)
        else:
            # a gable stump: the crown rises towards the middle
            pts = _tops(r, u0 - 1, u1 + 1, 0.0, 1.0)
            half = (u1 - u0) / 2
            for pt in pts:
                g = max(0.0, 1.0 - abs(pt[0]) / half)
                pt[1] = eave - 1.0 + (H - eave + 1.0) * g * (0.75 + 0.25 * pt[1])
            pts[min(range(len(pts)), key=lambda i: abs(pts[i][0]))][1] = H
            tops[side] = pts
    if h.damage == 1:
        _notch(tops["-x"], y0 + 4.0, y0 + 13.0, 5.5, edge=2.5)
        _notch(tops["+y"], x0 - 1.0, 0.0, eave - 3.0, edge=2.0)
    elif h.damage >= 2:
        for side in tops:
            for pt in tops[side]:
                pt[1] = min(pt[1], r.uniform(2.6, 4.6))
    # one band per storey: House.wall takes one row of openings
    bands = [(0.0, 4.4), (4.4, 8.6), (8.6, H)]
    for za, zb in bands:
        def row(side):
            return [o for o in ops[side] if za <= o.z0 < zb]
        h.wall("x", x1, 1, y0, y1, za, zb, row("+x"), t, top=tops["+x"])
        h.wall("x", x0, -1, y0, y1, za, zb, row("-x"), t, top=tops["-x"])
        h.wall("y", y1, 1, x0 + t, x1 - t, za, zb, row("+y"), t, top=tops["+y"])
        h.wall("y", y0, -1, x0 + t, x1 - t, za, zb, row("-y"), t, top=tops["-y"])
    if h.damage < 2:
        # beam holes of the lost floors, a fireplace hood on the inside
        for side, sgn in (("+x", 1), ("-x", -1)):
            xi = sgn * (box.hw - t)
            for zf in (4.25, 8.45):
                for k in range(9):
                    y = y0 + t + 1.2 + k * (y1 - y0 - 2 * t - 2.4) / 8
                    top = min((zz for uu, zz in tops[side] if abs(uu - y) < 0.6), default=0.0)
                    if zf + 0.6 < top:
                        _dark(mb, (xi, y), (-sgn, 0), (0, 1), 0.3, zf - 0.15, zf + 0.15)
        mb.style(kind=0)
        mb.box((box.hw - t - 0.4, 3.0, 6.6), (0.8, 2.6, 0.5), MASONRY)
        _dark(mb, (box.hw - t, 3.0), (-1, 0), (0, 1), 1.6, 4.6, 6.3)
        # shrubs
        for side, (axis, c) in (("+x", ("x", box.hw - t / 2)), ("-x", ("x", -box.hw + t / 2))):
            for _ in range(3):
                u = r.uniform(y0 + 2, y1 - 2)
                z = min((zz for uu, zz in tops[side] if abs(uu - u) < 0.5), default=0.0)
                if z > 3.0:
                    _shrub(mb, r, c, u, z, 1.3, bound=(box.hw, box.hl), top=H)
    # inside: grass, rubble heaps, a young tree's shrub
    h.floor.style(kind=0)
    h.floor.box((0.0, 0.0, 0.1), (2 * (box.hw - t), 2 * (box.hl - t), 0.2), "Ground")
    for k in range(10):
        h.floor.style(kind=0, wind=True)
        x, y = r.uniform(-box.hw + t + 1, box.hw - t - 1), r.uniform(y0 + t + 1, y1 - t - 1)
        a = r.uniform(0, math.pi)
        h.floor.card((x, y, 0.18), (math.cos(a), math.sin(a), 0), (0, 0, 1), 1.8, 0.55, CARD_GRASS, anchor="bottom")
        h.floor.style(wind=False)
    for _ in range(3):
        _heap(h.floor, r, r.uniform(-2.0, 2.0), r.uniform(y0 + 5, y1 - 5), 2.0, 2.2, 1.2, n=1)
    _shrub(h.floor, r, -1.5, y1 - 6.0, 0.2, 2.4)
    if h.damage == 1:
        _heap(h.debris, r, -box.hw + 0.6, y0 + 8.5, 0.6, 4.0, 2.0, n=3)
    elif h.damage >= 2:
        _heap(h.debris, r, 0.0, 0.0, box.hw * 0.6, box.hl * 0.7, 2.8, n=7)
    h.finish()


# -- castle ruin: gate ------------------------------------------------------------------


@env_part("ruin_gate")
def ruin_gate(model, name, p, box):
    """The gate building: two square towers of rubble masonry beside a
    vaulted passage along Y (`passage`, default 10 m wide: vehicles get
    through the 4 m path cells at any heading), a broken parapet over the
    vault, slits. `damage` 1: the crown of the vault and the wall over
    it are down, rubble at the tower feet; 2: tower stumps on rubble, the
    passage open. Parameters: `seed`, `passage`."""
    h = House(model, name, p, box, MASONRY, 0)
    r = h.r
    H, hw, hl = box.height, box.hw, box.hl
    mb = h.walls
    gap = p.get("passage", 10.0)
    gx = gap / 2
    rad = gx
    spring = 5.0
    t = 1.6
    for sgn in (-1, 1):
        xa, xb = (gx, hw) if sgn > 0 else (-hw, -gx)
        ops = {"+y": [Opening((xa + xb) / 2, 0.25, 4.0, 5.2, "hole"), Opening((xa + xb) / 2, 0.25, 9.0, 10.2, "hole")],
               "-y": [Opening((xa + xb) / 2, 0.25, 3.5, 4.7, "hole"), Opening((xa + xb) / 2, 0.9, 9.5, 11.0, "hole")]}
        hi = H if sgn > 0 else H - 0.8
        tops = {}
        for side, (u0, u1) in (("+x", (-hl, hl)), ("-x", (-hl, hl)), ("+y", (xa, xb)), ("-y", (xa, xb))):
            tops[side] = _tops(r, u0 - 1, u1 + 1, hi - 1.8, hi, step=(0.7, 1.1))
            if h.damage >= 2:
                for pt in tops[side]:
                    pt[1] = min(pt[1], r.uniform(4.0, 6.0))
        h.wall("x", xb, 1, -hl, hl, 0.0, H, [], t, top=tops["+x"])
        h.wall("x", xa, -1, -hl, hl, 0.0, H, [], t, top=tops["-x"])
        h.wall("y", hl, 1, xa + t, xb - t, 0.0, H, ops["+y"], t, top=tops["+y"])
        h.wall("y", -hl, -1, xa + t, xb - t, 0.0, H, ops["-y"], t, top=tops["-y"])
        h.floor.style(kind=0)
        h.floor.box(((xa + xb) / 2, 0.0, 1.5), (xb - xa - 2 * t + 0.1, 2 * hl - 2 * t + 0.1, 3.0), MASONRY)
        if h.damage == 0:
            _shrub(mb, r, (xa + xb) / 2 + sgn * 1.0, hl - t / 2, H - 1.6, 1.3, bound=(hw, hl), top=H)
    if h.damage < 2:
        # the barrel vault over the passage and the walls over it
        n = 12
        broken = set(range(5, 8)) if h.damage == 1 else set()
        mb.style(kind=0)
        for k in range(n):
            if k in broken:
                continue
            a = math.pi * (k + 0.5) / n
            c = Vector(((rad + 0.45) * math.cos(a), 0.0, spring + (rad + 0.45) * math.sin(a)))
            w = math.pi * (rad + 0.45) / n + 0.05
            mb.oriented_box(c, (0, 1, 0), (-math.sin(a), 0, math.cos(a)), (2 * hl, w, 0.9), MASONRY)
        top_z = H - 2.0
        for sgn in (-1, 1):
            tops = _tops(r, -gx - 1, gx + 1, top_z - 1.2, top_z)
            if h.damage == 1:
                for pt in tops:
                    pt[1] = min(pt[1], spring + rad + 0.9 + abs(pt[0]) * 0.4)
            cols = []
            u = -gx
            while u < gx - 1e-3:
                cols.append((u, min(u + 0.8, gx)))
                u += 0.8
            for ua, ub in cols:
                um = (ua + ub) / 2
                z0 = spring + math.sqrt(max(0.0, (rad + 0.9) ** 2 - um * um)) - 0.3
                z1 = min((zz for uu, zz in tops if abs(uu - um) < 0.8), default=top_z)
                if z1 - z0 > 0.1:
                    mb.style(kind=0)
                    mb.box((um, sgn * (hl - 0.6), (z0 + z1) / 2), (ub - ua, 1.2, z1 - z0), MASONRY)
        if h.damage == 0:
            _shrub(mb, r, 0.6, hl - 0.6, top_z - 0.6, 1.2, bound=(hw, hl), top=H)
    if h.damage == 1:
        for sgn in (-1, 1):
            _heap(h.debris, r, sgn * (gx + 0.6), 0.0, 0.7, hl * 0.8, 1.4, n=2)
    elif h.damage >= 2:
        for sgn in (-1, 1):
            _heap(h.debris, r, sgn * (gx + (hw - gx) / 2), 0.0, (hw - gx) / 2, hl * 0.8, 2.6, n=3)
    h.finish()


# -- lookout tower ----------------------------------------------------------------------


@env_part("lookout_tower")
def lookout_tower(model, name, p, box):
    """A stone lookout tower of about 1900 on a summit: a square shaft of
    quarry stone with dressed corners on a battered foot, a door and slit
    windows up the stair, a corbelled platform with a crenellated parapet
    and an octagonal stair turret with a pointed hood above it. Not
    occupied. `damage` 1: the top shot down to about two thirds, holes; 2:
    the lowest quarter stands. `debris`: the band of the fallen tower.
    Parameters: `seed`."""
    r = rng(p.get("seed", 1))
    if p.get("debris", False):
        model.group(name)
        _band(model, name, box, r, "Stone", 0, 4, 0.0)
        return
    h = House(model, name, p, box, "Stone", 0)
    r = h.r
    H = box.height
    P = min(box.hw, box.hl)  # half the platform
    S = P - 0.35             # half the shaft
    mb = h.walls
    rf = h.roof
    first_w = len(mb.bm.faces)
    first_r = len(rf.bm.faces)
    deck = H - 4.6
    mb.style(kind=0)
    mb.cylinder((0, 0, 0), (0, 0, 2.2), (P - 0.05) * math.sqrt(2), S * math.sqrt(2), seg=4, mat=MASONRY,
                smooth=False, phase=math.pi / 4)
    # the shaft as four walls 0.9 m thick, so a broken tower shows its masonry
    wt = 0.9
    for sx in (-1, 1):
        mb.box((sx * (S - wt / 2), 0, (2.2 + deck) / 2), (wt, 2 * S, deck - 2.2), MASONRY)
        mb.box((0, sx * (S - wt / 2), (2.2 + deck) / 2), (2 * S - 2 * wt, wt, deck - 2.2), MASONRY)
    # dressed corners
    mb.style(kind=1)
    course = 0.6
    z = 2.2
    k = 0
    while z + course <= deck:
        a, b = (0.55, 0.32) if k % 2 == 0 else (0.32, 0.55)
        for sx in (-1, 1):
            for sy in (-1, 1):
                mb.box((sx * (S - a / 2 + 0.03), sy * (S - b / 2 + 0.03), z + course / 2), (a + 0.04, b + 0.04,
                                                                                        course - 0.02), "Stone")
        z += course
        k += 1
    # corbels, platform and the crenellated parapet
    mb.style(kind=1)
    for sx, sy, ax in ((1, 0, "x"), (-1, 0, "x"), (0, 1, "y"), (0, -1, "y")):
        for kk in range(5):
            u = -S + 0.7 + kk * (2 * S - 1.4) / 4
            c = (sx * (S + 0.17), u, deck - 0.5) if ax == "x" else (u, sy * (S + 0.17), deck - 0.5)
            size = (0.34, 0.45, 0.6) if ax == "x" else (0.45, 0.34, 0.6)
            mb.box(c, size, "Stone")
    mb.box((0, 0, deck + 0.2), (2 * P, 2 * P, 0.4), "Stone")
    par = 1.1
    for sx, sy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
        if sx:
            mb.box((sx * (P - 0.25), 0, deck + 0.4 + par / 2), (0.5, 2 * P, par), "Stone")
        else:
            mb.box((0, sy * (P - 0.25), deck + 0.4 + par / 2), (2 * P - 1.0, 0.5, par), "Stone")
    for (ax, ay, bx, by) in ((-P, -P, P, -P), (P, -P, P, P), (P, P, -P, P), (-P, P, -P, -P)):
        n = 4
        for kk in range(n):
            f = (kk + 0.5) / n
            cx, cy = ax + (bx - ax) * f, ay + (by - ay) * f
            cx, cy = cx - math.copysign(0.25, cx) if abs(cx) > P - 0.3 else cx, \
                cy - math.copysign(0.25, cy) if abs(cy) > P - 0.3 else cy
            mb.box((cx, cy, deck + 0.4 + par + 0.35), (0.7 if ay == by else 0.5, 0.5 if ay == by else 0.7, 0.7), "Stone")
    # stair turret with a pointed hood
    tx, ty, tr = P - 1.36, P - 1.36, 1.15
    turret_top = H - 2.0
    mb.style(kind=0)
    mb.cylinder((tx, ty, deck + 0.4), (tx, ty, turret_top), tr, tr, seg=8, mat="Stone", smooth=False)
    rf.style(kind=1)
    rf.cylinder((tx, ty, turret_top), (tx, ty, H), tr + 0.2, 0.03, seg=8, mat="Roof", smooth=False)
    _dark(mb, (tx + tr * 0.7, ty - tr * 0.7), (0.7071, -0.7071), (0.7071, 0.7071), 0.7, deck + 0.45, deck + 2.3)
    # the door and the slits of the stair
    mb.style(kind=2)
    _dark(mb, (0, -S), (0, -1), (1, 0), 1.2, 0.4, 2.6)
    for kk, zz in enumerate((5.0, 8.5, 12.0, 15.5, 19.0)):
        if zz + 1.2 > deck - 1.0:
            continue
        sides = [((S, 0), (1, 0), (0, 1)), ((0, S), (0, 1), (1, 0)), ((-S, 0), (-1, 0), (0, 1)), ((0, -S), (0, -1), (1, 0))]
        c, n, t = sides[kk % 4]
        _dark(mb, c, n, t, 0.3, zz, zz + 1.2)
    faces = [((n[0] * S, n[1] * S), n, (-n[1], n[0]), S) for n in ((1, 0), (-1, 0), (0, 1), (0, -1))]
    if h.damage == 1:
        zc = H * 0.66
        _cut(mb, first_w, zc, (0.15, -0.12))
        _cut(rf, first_r, zc, (0.15, -0.12))
        _holes(mb, r, faces, 4, 4.0, zc - 3.0)
        _heap(h.debris, r, S * 0.5, -S * 0.5, 1.0, 1.0, 1.4, n=2)
    elif h.damage >= 2:
        zc = H * 0.25
        _cut(mb, first_w, zc, (0.12, 0.08))
        _cut(rf, first_r, zc, (0.12, 0.08))
        for kk in range(5):
            a = 2 * math.pi * kk / 5
            _heap(h.debris, r, math.cos(a) * S * 0.8, math.sin(a) * S * 0.8, 1.6, 1.6, 2.0, n=1)
    h.finish()


# -- villa ------------------------------------------------------------------------------


@env_part("villa")
def villa(model, name, p, box):
    """A detached villa of about 1900 for the slopes above a spa town: a
    main block of two storeys and a lived-in roof under a slate hip roof
    (`house`), a round tower oriel on the front corner (+X, +Y) with a
    pointed slate helm, a veranda on the garden end (-Y) with posts, a
    balustrade and a shed roof. `wall`: "Plaster" (light, `plaster` of the
    [surface] table) or "Stone" with `wall_kind` 3 (brick). Parameters:
    `seed`, `damage`, `main` ([length, width, height] of the main block),
    `tower` ([radius, wall height]), `veranda` (depth)."""
    seed = p.get("seed", 1)
    dmg = p.get("damage", 0)
    wall = p.get("wall", "Plaster")
    kind = p.get("wall_kind", 0)
    ml, mw, mh = p.get("main", [12.5, 11.5, 13.2])
    tr, th = p.get("tower", [2.1, 12.4])
    vd = p.get("veranda", 2.8)
    H = box.height
    # layout before centering: the main block on the origin
    tc = (mw / 2 - 0.9, ml / 2 - 1.3)
    vy0, vy1 = -ml / 2 - vd + 0.5, -ml / 2 + 0.5
    lo_x, hi_x = -mw / 2 - 0.141, tc[0] + tr + 0.375
    lo_y, hi_y = vy0 - 0.305, max(ml / 2, tc[1] + tr + 0.35)
    dx, dy = -(lo_x + hi_x) / 2, -(lo_y + hi_y) / 2
    inner = _sub(p, {
        "wall": wall, "wall_kind": kind, "wall_t": 0.45, "plinth": 0.9, "storey_hs": [3.7, 3.4], "knee": 0.7,
        "roof": "hip", "roof_kind": 1, "eave": 0.6, "windows_long": 4, "windows_short": 3,
        "window": [1.05, 1.75], "window_frame": True, "cornice": True, "quoins": wall == "Plaster",
        "door": ["+x", 1.4], "chimney": True, "attic_windows": 0, "dormer": 0 if dmg else 1,
    })
    _house(model, name, inner, Box(ml, mw, mh))
    for key in ("wall", "wall_kind", "main", "tower", "veranda"):
        p.get(key)
    r = rng(seed * 7 + 3)
    walls = model.mb(f"{name}_Walls", parent=name)
    roof = model.mb(f"{name}_Roof", parent=name)
    debris = model.mb(f"{name}_Debris", parent=name) if dmg else None
    first_w, first_r = len(walls.bm.faces), len(roof.bm.faces)
    # the tower oriel
    walls.style(kind=kind)
    walls.cylinder((tc[0], tc[1], 0.0), (tc[0], tc[1], 0.9), tr + 0.12, tr + 0.12, seg=8, mat="Stone",
                   smooth=False)
    walls.cylinder((tc[0], tc[1], 0.9), (tc[0], tc[1], th), tr, tr, seg=8, mat=wall, smooth=False)
    walls.style(kind=1)
    walls.cylinder((tc[0], tc[1], th - 0.05), (tc[0], tc[1], th + 0.3), tr + 0.2, tr + 0.2, seg=8, mat="Stone",
                   smooth=False)
    for zz in (2.0, 5.7, 9.2):
        for k in (0, 1, 7):
            a = 2 * math.pi * (k + 0.5) / 8
            n = (math.cos(a), math.sin(a))
            c = (tc[0] + n[0] * tr * 0.93, tc[1] + n[1] * tr * 0.93)
            w = 0.75
            walls.style(kind=0)
            pts = [(c[0] - n[1] * w / 2 + n[0] * 0.04, c[1] + n[0] * w / 2 + n[1] * 0.04, zz),
                   (c[0] + n[1] * w / 2 + n[0] * 0.04, c[1] - n[0] * w / 2 + n[1] * 0.04, zz),
                   (c[0] + n[1] * w / 2 + n[0] * 0.04, c[1] - n[0] * w / 2 + n[1] * 0.04, zz + 1.6),
                   (c[0] - n[1] * w / 2 + n[0] * 0.04, c[1] + n[0] * w / 2 + n[1] * 0.04, zz + 1.6)]
            nn = Vector((n[0], n[1], 0))
            if (Vector(pts[1]) - Vector(pts[0])).cross(Vector(pts[2]) - Vector(pts[0])).dot(nn) < 0:
                pts = list(reversed(pts))
            walls.quad_uv(pts, [(102.001, 0.0), (102.999, 0.0), (102.999, 1.0), (102.001, 1.0)], "Glass",
                          smooth=False)
    roof.style(kind=1)
    roof.cylinder((tc[0], tc[1], th + 0.25), (tc[0], tc[1], H - 0.6), tr + 0.35, 0.05, seg=8, mat="Roof",
                  smooth=False)
    roof.style(kind=3)
    roof.cylinder((tc[0], tc[1], H - 0.65), (tc[0], tc[1], H), 0.06, 0.02, seg=4, mat="Metal", smooth=False)
    # the veranda on the garden end
    vx0, vx1 = -mw / 2 + 1.0, mw / 2 - 2.6
    walls.style(kind=0)
    walls.box(((vx0 + vx1) / 2, (vy0 + vy1) / 2, 0.45), (vx1 - vx0, vy1 - vy0, 0.9), "Stone")
    walls.style(kind=1)
    for k in range(5):
        x = vx0 + 0.2 + k * (vx1 - vx0 - 0.4) / 4
        walls.box((x, vy0 + 0.2, 2.6), (0.22, 0.22, 3.4), "Wood")
    walls.style(kind=2)
    walls.box(((vx0 + vx1) / 2, vy0 + 0.2, 1.45), (vx1 - vx0, 0.12, 0.1), "Wood")
    walls.box(((vx0 + vx1) / 2, vy0 + 0.2, 1.0), (vx1 - vx0, 0.06, 0.9), "Wood")
    for x in (vx0 + 0.2, vx1 - 0.2):
        walls.box((x, (vy0 + vy1) / 2, 1.0), (0.06, vy1 - vy0 - 0.4, 0.9), "Wood")
    roof.style(kind=1)
    roof.oriented_box(((vx0 + vx1) / 2, (vy0 + vy1) / 2 - 0.1, 4.55), (1, 0, 0), (0, vy1 - vy0, 0.45),
                      (vx1 - vx0 + 0.5, math.hypot(vy1 - vy0 + 0.4, 0.45), 0.12), "Roof")
    if dmg == 1:
        _cut(walls, first_w, th - 1.5, (0.1, 0.12))
        _cut(roof, first_r, 4.3, (0.0, -0.25))
        _heap(debris, r, tc[0] + 1.2, tc[1] - 2.0, 1.2, 1.2, 1.0, n=2)
    elif dmg >= 2:
        _cut(walls, first_w, 3.2, (0.1, 0.08))
        _cut(roof, first_r, 0.0, (0.0, 0.0))
        _heap(debris, r, tc[0], tc[1] - 1.0, 1.6, 1.6, 1.6, n=2)
    for part in list(model.variant_parts(name)):
        if not model.parts[part]["mb"].bm.faces:
            model.drop(part)
    _shift(model, name, dx, dy)


# -- spa house --------------------------------------------------------------------------


@env_part("spa_house")
def spa_house(model, name, p, box):
    """The spa house (Kurhaus; also a hotel, sanatorium or school): a
    middle pavilion of three storeys under a slate hip roof between two
    wings of two storeys, all along Y, stone-framed windows and cornices;
    on the garden side (-X) a colonnade (Wandelgang) with a terrace on it
    along the whole front. The street side (+X) has the door. No signs, no
    symbols. Parameters: `seed`, `damage`, `middle` ([length, width,
    height]), `wing` ([length, width, height]), `colonnade` (depth),
    `plaster` kind."""
    seed = p.get("seed", 1)
    dmg = p.get("damage", 0)
    ml, mw, mh = p.get("middle", [22.0, 16.0, 19.0])
    wl, ww, wh = p.get("wing", [24.0, 13.0, 13.8])
    cd = p.get("colonnade", 4.0)
    kind = p.get("wall_kind", 0)
    hw, hl = box.hw, box.hl
    common = {"wall": "Plaster", "wall_kind": kind, "wall_t": 0.5, "plinth": 1.0, "roof": "hip", "roof_kind": 1,
              "cornice": True, "chimney": True, "attic_windows": 0}
    # each body builds into its own variant group, then joins this one
    parts = []
    mid = dict(common, storey_hs=[4.4, 4.0, 3.8], knee=0.4, eave=0.6, windows_long=7, windows_short=4,
               window=[1.2, 2.1], door=["+x", 2.2])
    wing = dict(common, storey_hs=[4.2, 3.9], knee=0.3, eave=0.55, windows_long=7, windows_short=3,
                window=[1.15, 2.0], door=["+x", 1.4])
    bodies = [(f"{name}__m", mid, Box(ml, mw, mh), (hw - mw / 2, 0.0))]
    for sgn in (-1, 1):
        bodies.append((f"{name}__w{'p' if sgn > 0 else 'n'}", wing, Box(wl, ww, wh),
                       (hw - ww / 2, sgn * (ml / 2 + wl / 2 - 0.01))))
    for sub, params, sbox, (ox, oy) in bodies:
        _house(model, sub, _sub(p, params), sbox)
        _shift(model, sub, ox, oy)
        parts.append(sub)
    for key in ("middle", "wing", "colonnade", "wall_kind"):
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
    r = rng(seed * 11 + 5)
    walls = model.mb(f"{name}_Walls", parent=name)
    first = len(walls.bm.faces)
    # the colonnade along the garden side, a terrace on it
    x0, x1 = -hw, -hw + cd
    z_top = 4.6
    n = int((2 * hl - 2.0) / 3.2)
    walls.style(kind=1)
    walls.box(((x0 + x1) / 2, 0.0, 0.25), (cd, 2 * hl - 0.4, 0.5), "Stone")
    lost = set(r.sample(range(n + 1), 4)) if dmg == 1 else set()
    for k in range(n + 1):
        y = -hl + 1.0 + k * (2 * hl - 2.0) / n
        if k in lost:
            continue
        walls.cylinder((x0 + 0.5, y, 0.5), (x0 + 0.5, y, z_top - 0.5), 0.26, 0.23, seg=6, mat="Stone", smooth=False)
        walls.box((x0 + 0.5, y, z_top - 0.4), (0.7, 0.7, 0.2), "Stone")
    walls.box(((x0 + x1) / 2, 0.0, z_top - 0.05), (cd, 2 * hl - 0.4, 0.6), "Stone")
    walls.style(kind=1)
    walls.box(((x0 + x1) / 2, 0.0, z_top + 0.3), (cd, 2 * hl - 0.4, 0.12), "Plaster")
    walls.box((x0 + 0.15, 0.0, z_top + 0.75), (0.3, 2 * hl - 0.4, 0.8), "Stone")
    for y in (-hl + 0.35, hl - 0.35):
        walls.box(((x0 + x1) / 2, y, z_top + 0.75), (cd, 0.3, 0.8), "Stone")
    if dmg == 1:
        debris = model.mb(f"{name}_Debris", parent=name)
        _heap(debris, r, x0 + 1.2, -hl * 0.4, 1.0, 4.0, 1.4, n=3)
    elif dmg >= 2:
        _cut(walls, first, 1.6, (0.0, 0.05))
    for part in list(model.variant_parts(name)):
        if not model.parts[part]["mb"].bm.faces:
            model.drop(part)


def _merge(target, source):
    """Copies the faces of mesh builder `source` into `target` (materials by
    name, kinds, flags and explicit UVs kept)."""
    sbm, tbm = source.bm, target.bm
    vmap = {}
    for v in sbm.verts:
        vmap[v] = tbm.verts.new(v.co)
    for f in sbm.faces:
        nf = tbm.faces.new([vmap[v] for v in f.verts])
        nf.material_index = target._mat(source.slots[f.material_index])
        nf.smooth = f.smooth
        nf[target.wear] = f[source.wear]
        nf[target.track] = f[source.track]
        nf[target.uvflag] = f[source.uvflag]
        nf[target.kind] = f[source.kind]
        nf[target.phase] = f[source.phase]
        nf[target.windf] = f[source.windf]
        for la, lb in zip(f.loops, nf.loops):
            lb[target.uv].uv = la[source.uv].uv
