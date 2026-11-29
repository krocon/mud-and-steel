"""The iron lattice tower (prompt 135): `env_tower_iron`.

Built after the published sizes of the Paris tower of 1889 as it stood in
1944 (catalog entry and docs/SOURCES.md): four legs on masonry bases 25 m
square at the corners of a 125 m base, the legs curving inward (54 degrees
at the foot), decorative arches between them under the first platform
(57.63 m, 70.69 m square), the legs merging into one shaft above the second
platform (115.73 m, 40.96 m square), the closed gallery of the third
platform (276.13 m, 18.65 m square), the lantern to 300 m and the flagstaff
to 312 m. No antennas, no advertising. Only the sizes are taken from the
sources; the form is our own drawing.

The lattice is not geometry: the main chords (the corner members of every
leg and of the shaft), the platforms and the arches are plain bodies, the
bracing between them is a set of quads of the `Lattice` slot with a
see-through pattern in the shader (alpha test, tiling: one UV unit = one
panel with its frame and its cross, `env_lattice.gdshader`). Kinds of the
`Lattice` slot (vertex color A): 0 crossed panels, 1 the arcade frieze of
the first platform, 2 fine mesh (railings, arch girders), 3 solid painted
iron (chords, decks, cabins).

Parts per variant: `<Variant>_Tower` (the iron), `<Variant>_Floor` (the
masonry bases), `<Variant>_Debris` (rubble); the far mesh `<Variant>_Far`
(no chords, coarse panels). Variants:

- `Intact`;
- `Damaged` (`damage = 1`): the shaft broke at 190 m, a 45 m piece of it
  hangs bent from the break, the rest is gone; twisted girders and a
  piece of the top lie at the foot;
- `Ruin` (`damage = 2`): the four leg stumps up to about the first
  platform, each leaning a little and broken off jaggedly, a hanging piece
  of the first platform, rubble at the feet;
- `Debris` (`debris = true`): the rest of a fallen tower lying as a band of
  twisted lattice 250 m long and 40 m wide, centered on the origin with
  its foot end at -Y and the lantern at +Y (the game turns it into the
  fall direction and puts it beside the stumps).

Length runs along Y, width along X, as everywhere in the kit.
"""

import math

from mathutils import Matrix, Vector

from .env import env_part, rng

# Published sizes (meters).
HALF_BASE = 62.45  # outer edge of the pillars: 124.90 m
HALF_INNER = 37.12  # inner edge of the pillars at the ground: 74.24 m
BASE_H = 4.0  # masonry bases (soubassements): 25 m square, 4 m high
P1, P1_HALF = 57.63, 35.35
P2, P2_HALF = 115.73, 20.48
P3, P3_HALF = 276.13, 9.33
TOP, FLAG = 300.0, 312.0
ARCH_TOP = 39.0

# Outer corner of the tower (half width) by height: 54 degrees at the foot,
# curving to the vertical; a monotone curve through these points.
OUTER = [(0.0, 62.45), (10.0, 55.4), (20.0, 49.4), (39.0, 40.6), (57.63, 34.0), (85.0, 26.6),
         (115.73, 19.6), (150.0, 14.6), (190.0, 10.6), (230.0, 8.0), (276.13, 5.6), (290.0, 4.3),
         (TOP - 3.0, 3.2)]
# Width of each leg (and above the second platform of each corner column).
LEG = [(0.0, 25.3), (20.0, 20.5), (57.63, 13.2), (115.73, 8.4), (190.0, 4.6), (276.13, 2.4),
       (TOP - 3.0, 1.6)]
# Section of a main chord (the corner members).
CHORD = [(0.0, 1.5), (57.63, 1.1), (115.73, 0.8), (276.13, 0.45), (TOP - 3.0, 0.35)]
# Heights of the rings: panels end on them.
LEVELS = [0.0, 8.0, 16.0, 25.0, 34.0, 44.0, 51.0, P1, 70.0, 85.0, 100.0, P2, 135.0, 160.0, 190.0,
          220.0, 250.0, P3, 290.0, TOP - 3.0]
BAY = 5.5  # target panel width at the foot


def _curve(points, z):
    """Piecewise cubic (smooth, monotone for these data) through `points`."""
    if z <= points[0][0]:
        return points[0][1]
    for i in range(len(points) - 1):
        (z0, a), (z1, b) = points[i], points[i + 1]
        if z <= z1:
            t = (z - z0) / (z1 - z0)
            # slopes from the neighbours (Catmull-Rom, clamped at the ends)
            m0 = (b - points[i - 1][1]) / (z1 - points[i - 1][0]) if i > 0 else (b - a) / (z1 - z0)
            m1 = (points[i + 2][1] - a) / (points[i + 2][0] - z0) if i + 2 < len(points) else (b - a) / (z1 - z0)
            h = z1 - z0
            t2, t3 = t * t, t * t * t
            return ((2 * t3 - 3 * t2 + 1) * a + (t3 - 2 * t2 + t) * h * m0 + (-2 * t3 + 3 * t2) * b
                    + (t3 - t2) * h * m1)
    return points[-1][1]


def outer(z):
    return _curve(OUTER, z)


def leg_width(z):
    return _curve(LEG, z)


def chord(z):
    return _curve(CHORD, z)


def _ring(sx, sy, z):
    """The four corners of the leg (or corner column) at (sx, sy) at height
    z, counter-clockwise seen from above."""
    o = outer(z)
    i = o - leg_width(z)
    xs = sorted((sx * o, sx * i))
    ys = sorted((sy * o, sy * i))
    return [Vector((xs[0], ys[0], z)), Vector((xs[1], ys[0], z)), Vector((xs[1], ys[1], z)),
            Vector((xs[0], ys[1], z))]


class Iron:
    """Collects the iron of one variant (or its far mesh) with a transform
    applied to every point (to bend, tilt or lay down pieces)."""

    def __init__(self, mb, far=False):
        self.mb = mb
        self.far = far
        self.m = Matrix.Identity(4)
        self.squash = 1.0

    def p(self, v):
        v = self.m @ Vector(v)
        return v

    def panel(self, a0, a1, b1, b0, nu, nv, v0=0.0, kind=0):
        """One lattice quad: a0-a1 at the bottom, b0-b1 at the top, `nu`
        panels across, `nv` up."""
        self.mb.style(kind=kind)
        self.mb.quad_uv([self.p(a0), self.p(a1), self.p(b1), self.p(b0)],
                        [(0.0, v0), (nu, v0), (nu, v0 + nv), (0.0, v0 + nv)], "Lattice")

    def beam(self, a, b, size, kind=3):
        """A solid member from a to b of square section `size`."""
        a, b = self.p(a), self.p(b)
        d = b - a
        if d.length < 1e-4:
            return
        side = Vector((0, 0, 1)) if abs(d.normalized().z) < 0.9 else Vector((1, 0, 0))
        self.mb.style(kind=kind)
        self.mb.oriented_box((a + b) / 2, d, side, (d.length + size * 0.4, size, size), "Lattice")

    def slab(self, center, size, kind=3, mat="Lattice"):
        """A box (decks, cabins) under the transform."""
        c = Vector(center)
        hx, hy, hz = size[0] / 2, size[1] / 2, size[2] / 2
        self.mb.style(kind=kind)
        ax = self.m.to_3x3() @ Vector((1, 0, 0))
        ay = self.m.to_3x3() @ Vector((0, 1, 0))
        self.mb.oriented_box(self.p(c), ax, ay, (2 * hx, 2 * hy, 2 * hz), mat)


def _levels(z0, z1, far):
    lv = [z for z in LEVELS if z0 - 1e-6 <= z <= z1 + 1e-6]
    if lv[0] > z0 + 1e-6:
        lv.insert(0, z0)
    if lv[-1] < z1 - 1e-6:
        lv.append(z1)
    if far:
        keep = {0.0, 25.0, P1, P2, 190.0, P3, TOP - 3.0, z0, z1}
        lv = [z for z in lv if any(abs(z - k) < 1e-6 for k in keep)]
    return lv


def _counts(w, h):
    nu = max(1, round(w / BAY * (1.0 if w > 8 else 1.6)))
    nv = max(1, round(h / (w / nu)))
    return nu, nv


def leg(iron, sx, sy, z0, z1, kinds=(0, 0, 0, 0)):
    """A leg (or corner column) of the corner (sx, sy) from z0 to z1: four
    chords and four lattice faces."""
    lv = _levels(z0, z1, iron.far)
    rings = [_ring(sx, sy, z) for z in lv]
    vacc = [0.0] * 4
    for k in range(len(lv) - 1):
        lo, hi = rings[k], rings[k + 1]
        for s in range(4):
            a0, a1 = lo[s], lo[(s + 1) % 4]
            b0, b1 = hi[s], hi[(s + 1) % 4]
            w = ((a1 - a0).length + (b1 - b0).length) / 2
            nu, nv = _counts(w, lv[k + 1] - lv[k])
            iron.panel(a0, a1, b1, b0, nu, nv, vacc[s], kinds[s])
            vacc[s] += nv
        if not iron.far:
            c = chord((lv[k] + lv[k + 1]) / 2)
            for s in range(4):
                iron.beam(lo[s], hi[s], c)
    return rings


def shaft_faces(iron, z0, z1):
    """Bracing between the four corner columns above the second platform,
    in the outer faces of the shaft."""
    lv = _levels(z0, z1, iron.far)
    for side in range(4):
        vacc = 0.0
        for k in range(len(lv) - 1):
            pts = []
            for z in (lv[k], lv[k + 1]):
                o, i = outer(z), outer(z) - leg_width(z)
                if side == 0:
                    pts.append((Vector((o, -i, z)), Vector((o, i, z))))
                elif side == 1:
                    pts.append((Vector((i, o, z)), Vector((-i, o, z))))
                elif side == 2:
                    pts.append((Vector((-o, i, z)), Vector((-o, -i, z))))
                else:
                    pts.append((Vector((-i, -o, z)), Vector((i, -o, z))))
            (a0, a1), (b0, b1) = pts
            w = ((a1 - a0).length + (b1 - b0).length) / 2
            nu, nv = _counts(w, lv[k + 1] - lv[k])
            iron.panel(a0, a1, b1, b0, nu, nv, vacc, 0)
            vacc += nv


def _face_point(side, y, z):
    """Point of the outer face `side` (0 +X, 1 +Y, 2 -X, 3 -Y) at the
    offset y along it, height z."""
    o = outer(z)
    return [Vector((o, y, z)), Vector((-y, o, z)), Vector((-o, -y, z)), Vector((y, -o, z))][side]


def arches(iron, sides=(0, 1, 2, 3), segments=12):
    """The decorative arch of every side between two legs: an arched girder
    (fine mesh) on a solid chord and the crossed spandrels up to the
    girders of the first platform."""
    under = P1 - 6.6
    n = segments if not iron.far else 6
    for side in sides:
        pts = []
        for j in range(n + 1):
            t = j / n
            ang = math.pi * t
            y = -HALF_INNER * math.cos(ang)
            z = ARCH_TOP * math.sin(ang)
            pts.append((y, z))
        for j in range(n):
            (ya, za), (yb, zb) = pts[j], pts[j + 1]
            if zb < 4.0 and za < 4.0:
                continue
            if not iron.far:
                iron.beam(_face_point(side, ya, za), _face_point(side, yb, zb), 1.0)
            # arch girder 3.2 m deep (fine mesh)
            iron.panel(_face_point(side, ya, za), _face_point(side, yb, zb),
                       _face_point(side, yb, zb + 3.2), _face_point(side, ya, za + 3.2), 2, 1, 0, 2)
            # spandrel from the girder to the frieze
            top = under
            if za + 3.2 < top - 0.5 or zb + 3.2 < top - 0.5:
                h = top - (za + zb) / 2 - 3.2
                nu = 1
                nv = max(1, round(h / 5.0))
                iron.panel(_face_point(side, ya, za + 3.2), _face_point(side, yb, zb + 3.2),
                           _face_point(side, yb, top), _face_point(side, ya, top), nu, nv, 0, 0)


def platform(iron, z, half, deck=0.8, frieze=6.6, hole=0.0, kind_frieze=1, rail=1.3):
    """A platform at height z: a deck (a square ring with `hole` > 0), the
    frieze of girders under its edge and a railing on top."""
    if hole > 0.0:
        w = half - hole
        for (cx, cy, lx, ly) in ((0, half - w / 2, 2 * half, w), (0, -half + w / 2, 2 * half, w),
                                 (half - w / 2, 0, w, 2 * hole), (-half + w / 2, 0, w, 2 * hole)):
            iron.slab((cx, cy, z - deck / 2), (lx, ly, deck))
    else:
        iron.slab((0, 0, z - deck / 2), (2 * half, 2 * half, deck))
    corners = [Vector((half, -half, 0)), Vector((half, half, 0)), Vector((-half, half, 0)),
               Vector((-half, -half, 0))]
    for s in range(4):
        a, b = corners[s], corners[(s + 1) % 4]
        if frieze > 0:
            nu = max(2, round((b - a).length / 4.4))
            iron.panel(a + Vector((0, 0, z - deck - frieze)), b + Vector((0, 0, z - deck - frieze)),
                       b + Vector((0, 0, z - deck)), a + Vector((0, 0, z - deck)), nu, 1, 0, kind_frieze)
        if rail > 0:
            nu = max(2, round((b - a).length / 1.6))
            iron.panel(a + Vector((0, 0, z)), b + Vector((0, 0, z)), b + Vector((0, 0, z + rail)),
                       a + Vector((0, 0, z + rail)), nu, 1, 0, 2)


def top(iron, z_from=P3):
    """Third platform: the closed gallery, the campanile with its four ribs,
    the lantern and the flagstaff."""
    platform(iron, z_from, P3_HALF, deck=0.6, frieze=2.4, kind_frieze=2, rail=0.0)
    h = 279.11 - z_from + 2.6
    iron.slab((0, 0, z_from + h / 2), (2 * P3_HALF - 1.2, 2 * P3_HALF - 1.2, h), kind=3, mat="Lattice")
    # window band of the gallery
    iron.mb.style(kind=0)
    g = P3_HALF - 0.55
    for s in range(4):
        rot = Matrix.Rotation(s * math.pi / 2, 4, "Z")
        iron.mb.quad_uv([iron.p(rot @ Vector(q)) for q in ((g, -g + 0.4, z_from + 0.9), (g, g - 0.4, z_from + 0.9),
                                                          (g, g - 0.4, z_from + 2.6), (g, -g + 0.4, z_from + 2.6))],
                        [(0, 0), (1, 0), (1, 1), (0, 1)], "Glass")
    roof = z_from + h
    iron.slab((0, 0, roof + 0.4), (2 * P3_HALF + 0.6, 2 * P3_HALF + 0.6, 0.8))
    # campanile: four ribs from the corners of the roof to the lantern
    lan = TOP - 6.0
    if not iron.far:
        for sx in (-1, 1):
            for sy in (-1, 1):
                a = Vector((sx * (P3_HALF - 1.5), sy * (P3_HALF - 1.5), roof + 0.8))
                m = Vector((sx * 4.2, sy * 4.2, roof + 10.0))
                b = Vector((sx * 1.6, sy * 1.6, lan))
                iron.beam(a, m, 0.7)
                iron.beam(m, b, 0.6)
    else:
        for s in range(4):
            rot = Matrix.Rotation(s * math.pi / 2, 4, "Z")
            iron.panel(rot @ Vector((P3_HALF - 1.5, -P3_HALF + 1.5, roof + 0.8)),
                       rot @ Vector((P3_HALF - 1.5, P3_HALF - 1.5, roof + 0.8)),
                       rot @ Vector((1.6, 1.6, lan)), rot @ Vector((1.6, -1.6, lan)), 2, 2, 0, 0)
    iron.slab((0, 0, lan + 0.4), (4.4, 4.4, 0.8))
    iron.slab((0, 0, lan + 2.6), (2.6, 2.6, 3.6))  # the lantern
    iron.slab((0, 0, TOP - 0.8), (3.4, 3.4, 1.6))  # the lantern's cap
    if not iron.far:
        iron.beam((0, 0, TOP), (0, 0, FLAG), 0.35)
    else:
        iron.beam((0, 0, TOP), (0, 0, FLAG), 0.5)


def tower(iron, z_cut=None):
    """The whole iron of the standing tower (up to `z_cut`)."""
    z_end = TOP - 3.0 if z_cut is None else z_cut
    for sx in (-1, 1):
        for sy in (-1, 1):
            leg(iron, sx, sy, 0.0, min(z_end, TOP - 3.0))
    shaft_faces(iron, P2, min(z_end, TOP - 3.0))
    arches(iron)
    platform(iron, P1, P1_HALF, hole=17.0)
    # pavilions on the first platform (1937 state: low halls between the legs)
    for s in range(4):
        rot = Matrix.Rotation(s * math.pi / 2, 4, "Z")
        c = rot @ Vector((P1_HALF - 6.0, 0.0, P1 + 2.6))
        dims = (8.0, 22.0, 5.2) if s % 2 == 0 else (22.0, 8.0, 5.2)
        iron.slab(tuple(c), dims, kind=3)
    if z_end >= P2:
        platform(iron, P2, P2_HALF, frieze=3.6)
        iron.slab((0, 0, P2 + 2.6), (13.0, 13.0, 5.2), kind=3)
    if z_cut is None:
        top(iron)


def bases(mb):
    """The four masonry bases with a plinth step."""
    mb.style(kind=0)
    c = HALF_BASE - 12.65
    for sx in (-1, 1):
        for sy in (-1, 1):
            mb.box((sx * c, sy * c, 0.4), (25.3, 25.3, 0.8), "Stone")
            mb.box((sx * c, sy * c, BASE_H / 2 + 0.4), (24.3, 24.3, BASE_H - 0.8), "Stone")


def _twisted(iron, r, center, length, n, spread, z=0.6, size=0.9):
    """`n` twisted girders around `center` (lying)."""
    cx, cy = center
    for _ in range(n):
        a = r.uniform(0, math.pi)
        L = length * r.uniform(0.4, 1.0)
        x, y = cx + r.uniform(-spread, spread), cy + r.uniform(-spread, spread)
        d = Vector((math.cos(a), math.sin(a), r.uniform(-0.15, 0.25)))
        p0 = Vector((x, y, z)) - d * (L / 2)
        mid = Vector((x, y, z + r.uniform(0.3, 2.2))) + Vector((-d.y, d.x, 0)) * r.uniform(-2.5, 2.5)
        p1 = Vector((x, y, z)) + d * (L / 2)
        iron.beam(p0, mid, size)
        iron.beam(mid, p1, size)


def _rubble(mb, r, cx, cy, rx, ry, h, n, mat="Stone"):
    mb.style(kind=0 if mat == "Stone" else 3)
    for _ in range(n):
        x, y = cx + r.uniform(-rx, rx), cy + r.uniform(-ry, ry)
        s = r.uniform(0.5, 1.0)
        mb.blob((x, y, h * s * 0.2), (rx * 0.3 * s + 0.6, ry * 0.3 * s + 0.6, h * s * 0.5), mat, seg=6, rings=2,
                rng=r, rough=0.35, smooth=False)


def _damaged(iron, r):
    z_break = 190.0
    tower(iron, z_cut=z_break)
    # the hanging piece: the shaft from the break for 45 m, turned about the
    # break towards -X and twisted a little
    pivot = Vector((-outer(z_break), 0.0, z_break))
    bend = (Matrix.Translation(pivot) @ Matrix.Rotation(math.radians(-152.0), 4, "Y")
            @ Matrix.Rotation(math.radians(9.0), 4, "Z") @ Matrix.Translation(-pivot))
    keep = iron.m
    iron.m = bend
    for sx in (-1, 1):
        for sy in (-1, 1):
            leg(iron, sx, sy, z_break, z_break + 45.0)
    shaft_faces(iron, z_break, z_break + 45.0)
    iron.m = keep
    # bent members sticking out of the break
    for k in range(6):
        a = k * math.pi / 3 + r.uniform(-0.3, 0.3)
        o = outer(z_break)
        p0 = Vector((math.cos(a) * o, math.sin(a) * o, z_break))
        p1 = p0 + Vector((math.cos(a) * r.uniform(2, 6), math.sin(a) * r.uniform(2, 6), r.uniform(3, 9)))
        iron.beam(p0, p1, 0.5)


def _ruin(iron, r):
    """Four stumps to about the first platform, each leaning and broken off
    on a slant, and a hanging piece of the platform's frieze."""
    for sx in (-1, 1):
        for sy in (-1, 1):
            h = r.uniform(44.0, 58.0)
            foot = Vector((sx * (HALF_BASE - 12.65), sy * (HALF_BASE - 12.65), 0.0))
            ang = math.radians(r.uniform(4.0, 9.0))
            axis = Vector((r.uniform(-1, 1), r.uniform(-1, 1), 0.0)).normalized()
            tilt = Matrix.Translation(foot) @ Matrix.Rotation(ang, 4, axis) @ Matrix.Translation(-foot)
            iron.m = tilt
            leg(iron, sx, sy, 0.0, h)
            # jagged end: chords of different lengths
            ring = _ring(sx, sy, h)
            for p in ring:
                iron.beam(p, p + Vector((r.uniform(-2, 2), r.uniform(-2, 2), r.uniform(2, 7))), chord(h) * 0.8)
            iron.m = Matrix.Identity(4)
    # the arch on the +X side still hangs between its legs, half of it
    arches(iron, sides=(0,), segments=12)
    # a piece of the first platform's frieze, hanging slanted from the +Y legs
    iron.m = (Matrix.Translation(Vector((0, P1_HALF, P1 - 4.0))) @ Matrix.Rotation(math.radians(24.0), 4, "X")
              @ Matrix.Rotation(math.radians(-8.0), 4, "Y") @ Matrix.Translation(-Vector((0, P1_HALF, P1 - 4.0))))
    iron.panel(Vector((-P1_HALF + 8, P1_HALF, P1 - 7.4)), Vector((P1_HALF - 10, P1_HALF, P1 - 7.4)),
               Vector((P1_HALF - 10, P1_HALF, P1 - 0.8)), Vector((-P1_HALF + 8, P1_HALF, P1 - 0.8)), 12, 1, 0, 1)
    iron.slab((0, P1_HALF - 4.0, P1 - 0.4), (2 * P1_HALF - 20, 8.0, 0.8))
    iron.m = Matrix.Identity(4)


def _lying_piece(iron, z0, z1, start, squash, yaw, roll, half_band):
    """The shaft between the heights z0 and z1 laid down along +Y from
    `start` (the tower's axis on the ground), pushed together to the band's
    width and crushed to `squash` of its height."""
    o = outer(z0)
    squeeze = min(1.0, (half_band - 1.0) / o)
    lay = (Matrix.Translation(Vector((0.0, start, 0.25 * o * squeeze * squash)))
           @ Matrix.Rotation(math.radians(yaw), 4, "Z") @ Matrix.Rotation(math.radians(roll), 4, "Y")
           @ Matrix.Diagonal(Vector((squeeze, 1.0, squash * squeeze, 1.0)))
           @ Matrix.Rotation(math.radians(-90.0), 4, "X") @ Matrix.Translation(Vector((0.0, 0.0, -z0))))
    iron.m = lay
    for sx in (-1, 1):
        for sy in (-1, 1):
            leg(iron, sx, sy, z0, z1)
    if z0 >= P2 - 1e-6:
        shaft_faces(iron, z0, z1)
    iron.m = Matrix.Identity(4)


def _debris(iron, mb_floor, r, box):
    """The band of a fallen tower: what stood above about 57 m, lying from
    the foot end (-Y) to the lantern (+Y), broken into pieces that slewed
    and were crushed; twisted girders between them."""
    y0 = -box.hl
    span = TOP - P1
    scale = box.length / span
    pieces = [(P1, P2, 0.30, 0.0, 6.0), (P2, 160.0, 0.45, 5.0, -4.0), (160.0, 220.0, 0.55, -6.0, 8.0),
              (220.0, P3 - 2.0, 0.6, 7.0, -10.0)]
    for z0, z1, squash, yaw, roll in pieces:
        _lying_piece(iron, z0, z1, y0 + (z0 - P1) * scale, squash, yaw, roll, box.hw)
    # second platform, slewed and tilted, near the foot end
    y2 = y0 + (P2 - P1) * scale
    iron.m = Matrix.Translation(Vector((2.0, y2, 2.4))) @ Matrix.Rotation(math.radians(14.0), 4, "Z") \
        @ Matrix.Rotation(math.radians(10.0), 4, "Y")
    iron.slab((0, 0, 0), (2 * P2_HALF * 0.85, 2 * P2_HALF * 0.85 * 0.5, 0.8))
    iron.panel(Vector((-P2_HALF * 0.85, -P2_HALF * 0.42, 0.4)), Vector((P2_HALF * 0.85, -P2_HALF * 0.42, 0.4)),
               Vector((P2_HALF * 0.85, -P2_HALF * 0.42, 3.4)), Vector((-P2_HALF * 0.85, -P2_HALF * 0.42, 3.4)),
               10, 1, 0, 1)
    iron.m = Matrix.Identity(4)
    # the gallery of the third platform, crushed, and the lantern at the end
    y3 = y0 + (P3 - P1) * scale
    iron.m = Matrix.Translation(Vector((-3.0, y3, 0.0))) @ Matrix.Rotation(math.radians(-18.0), 4, "Z")
    iron.slab((0, 0, 3.0), (2 * P3_HALF, 2 * P3_HALF * 0.7, 6.0), kind=3)
    iron.slab((0, 0, 6.4), (2 * P3_HALF + 0.6, 2 * P3_HALF * 0.7 + 0.6, 0.8))
    iron.m = Matrix.Translation(Vector((4.0, box.hl - 8.0, 1.6))) @ Matrix.Rotation(math.radians(70.0), 4, "Z") \
        @ Matrix.Rotation(math.radians(80.0), 4, "Y")
    iron.slab((0, 0, 0), (3.4, 3.4, 5.0), kind=3)
    iron.beam((0, 0, 2.5), (0, 0, 9.0), 0.35)
    iron.m = Matrix.Identity(4)
    # twisted girders and torn plates along the band: a dark heap of iron
    # under the lying pieces, densest at the foot end
    for k in range(14):
        y = y0 + (k + 0.5) * box.length / 14
        _twisted(iron, r, (r.uniform(-8, 8), y), 18.0, 4, box.hw * 0.5, z=0.5, size=0.9)
    for k in range(46):
        t = (k + r.uniform(0.0, 1.0)) / 46
        y = y0 + t * box.length
        w = box.hw * (0.85 - 0.45 * t)
        iron.m = (Matrix.Translation(Vector((r.uniform(-w, w), y, r.uniform(0.4, 2.2))))
                  @ Matrix.Rotation(r.uniform(0, math.pi), 4, "Z") @ Matrix.Rotation(r.uniform(-0.6, 0.6), 4, "X")
                  @ Matrix.Rotation(r.uniform(-0.5, 0.5), 4, "Y"))
        iron.slab((0, 0, 0), (r.uniform(4.0, 9.0), r.uniform(2.0, 4.0), 0.5), kind=3)
    iron.m = Matrix.Identity(4)
    # torn-up earth and paving along the edges
    mb_floor.style(kind=1)
    for k in range(10):
        y = y0 + (k + 0.5) * box.length / 10
        x = (box.hw - 4.0) * (1 if k % 2 else -1) * r.uniform(0.6, 1.0)
        mb_floor.blob((x, y, 0.3), (4.0 + r.uniform(0, 3), 6.0 + r.uniform(0, 4), 1.2), "Ground", seg=6, rings=2,
                      rng=r, rough=0.3, smooth=False)


def _clamp(model, names, box, z_max=None):
    """Keeps every point inside the band's box (the lying pieces may swing
    out a little) and above the ground."""
    for n in names:
        for v in model.parts[n]["mb"].bm.verts:
            v.co.x = max(-box.hw, min(box.hw, v.co.x))
            v.co.y = max(-box.hl, min(box.hl, v.co.y))
            v.co.z = max(0.0, v.co.z if z_max is None else min(z_max, v.co.z))


@env_part("iron_tower")
def iron_tower(model, name, p, box):
    """The iron tower. Parameters: `seed`; `damage` (0 intact, 1 the top
    broken off, 2 the stumps); `debris` (true: the fallen band instead)."""
    r = rng(p.get("seed", 1))
    dmg = p.get("damage", 0)
    debris = p.get("debris", False)
    model.group(name)
    if debris:
        mb = model.mb(f"{name}_Debris", parent=name)
        floor = model.mb(f"{name}_Floor", parent=name)
        _debris(Iron(mb), floor, r, box)
        _clamp(model, [f"{name}_Debris", f"{name}_Floor"], box, z_max=box.height)
        return
    mb = model.mb(f"{name}_Tower", parent=name)
    floor = model.mb(f"{name}_Floor", parent=name)
    bases(floor)
    iron = Iron(mb)
    if dmg == 0:
        tower(iron)
    elif dmg == 1:
        _damaged(iron, r)
        rub = model.mb(f"{name}_Debris", parent=name)
        dirt = Iron(rub)
        # twisted girders and the crushed lantern on the ground between the
        # -X legs, under the break
        _twisted(dirt, r, (-44.0, 6.0), 22.0, 7, 12.0, z=0.6, size=0.8)
        dirt.m = Matrix.Translation(Vector((-48.0, -12.0, 2.2))) @ Matrix.Rotation(1.2, 4, "Z")
        dirt.slab((0, 0, 0), (8.0, 6.0, 4.4), kind=3)
        dirt.m = Matrix.Identity(4)
        _rubble(rub, r, -44.0, 0.0, 10.0, 16.0, 2.0, 5, mat="Ground")
    else:
        _ruin(iron, r)
        rub = model.mb(f"{name}_Debris", parent=name)
        dirt = Iron(rub)
        for sx in (-1, 1):
            for sy in (-1, 1):
                c = (sx * (HALF_BASE - 30.0), sy * (HALF_BASE - 30.0))
                _twisted(dirt, r, c, 16.0, 4, 8.0, z=0.6, size=0.8)
                _rubble(rub, r, c[0], c[1], 9.0, 9.0, 2.6, 3, mat="Ground")
        # the foot of the band at the middle (the band continues it)
        _twisted(dirt, r, (0.0, 0.0), 24.0, 6, 14.0, z=0.8, size=0.9)
    if dmg == 0:
        # far mesh (the game switches to it far away): no chords, coarse panels
        far = model.mb(f"{name}_Far")
        tower(Iron(far, far=True))
        bases(far)
