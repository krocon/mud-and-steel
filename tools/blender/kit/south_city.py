"""Buildings of a southern European city around 1944 (prompt 144): an open
stadium of the 1920s / 1930s from pieces (a straight stand of concrete
terraces, a curved stand piece, the gate building with a passage onto the
field; a low terraced bank for small grounds), a concrete hall of the
1930s, a street kiosk, a fountain basin for round squares and the line
markings of sports grounds. The tenements of the facade family "south",
the palazzina and the palazzo wings are `city_house` blueprints
(kit/city.py: `louvres`, `rustic`, `balcony_span`).

Building types, not copies: no real stadium, hall or fountain is
reproduced; sizes are judgement values after the types named in
data/catalog/neutral.toml. No political signs of the time on any of them
(no fasces, inscriptions or portraits).

Stands are a section swept along the piece: across it (x) from the
outer facade (-X) to the field (+X), along it (u) the length of a
straight piece (Y) or the angle of a curved one, whose center of
curvature lies on +X (`Sweep`). Damage is built per section of the
length: a damaged stand has a stretch whose upper terraces fell into the
hollow under them, a ruin is a bank of rubble with stumps of the frame.
"""

import math

from mathutils import Vector

from .alpine import _quad
from .buildings import House
from .city_landmarks import _holes
from .env import env_part, rng
from .landmarks import _cut
from .spa_town import _dark, _heap

SHOP = 103.0
LOUVRE = 1104.0

# The stand's section (m): depth 20, the field wall 1.4 m, the first tread
# 1.0 m, 20 risers of 0.5 m to the walk at 11.0 m, the back parapet to 12.2 m.
STAND = {"depth": 20.0, "front": 1.4, "first": 1.0, "rise": 0.5, "steps": 20, "walk": 2.0, "top": 12.2,
         "wall": 0.4}
# The low bank of a small ground: 10 m deep, five steps to 3.1 m, an earth
# slope behind.
BANK = {"depth": 10.0, "front": 1.0, "first": 0.6, "rise": 0.5, "steps": 5, "walk": 1.2, "top": 3.1,
        "wall": 0.3}


class Sweep:
    """Section coordinates to model space. `u` runs along the piece (a
    straight piece: Y in meters; a curved one: the angle in radians), `x`
    across it from the outer face (-depth / 2) to the field (+depth / 2),
    `z` up. A curved piece turns about a center on +X: the radius is
    `rm - x`, the center lies at (`cx`, 0)."""

    def __init__(self, half, curve=False, rm=70.0, cx=0.0, segs=3):
        self.half, self.curve, self.rm, self.cx, self.segs = half, curve, rm, cx, segs

    def p(self, u, x, z):
        if not self.curve:
            return (x, u, z)
        rho = self.rm - x
        return (self.cx - rho * math.cos(u), rho * math.sin(u), z)

    def across(self, u):
        return (1.0, 0.0) if not self.curve else (math.cos(u), -math.sin(u))

    def along(self, u):
        return (0.0, 1.0) if not self.curve else (math.sin(u), math.cos(u))

    def us(self, u0, u1):
        n = max(1, round(self.segs * (u1 - u0) / (2 * self.half)))
        return [u0 + (u1 - u0) * k / n for k in range(n + 1)]

    def meters(self, du):
        """Length along the piece's middle line of a step du of u."""
        return du * (self.rm if self.curve else 1.0)

    def normal(self, u, nx, nz):
        a = self.across(u)
        return (nx * a[0], nx * a[1], nz)

    def strip(self, mb, u0, u1, a, b, mat, n):
        """The ruled surface between section points a and b (x, z) from u0
        to u1, facing the section normal n (nx, nz)."""
        us = self.us(u0, u1)
        for ua, ub in zip(us, us[1:]):
            um = (ua + ub) / 2
            _quad(mb, [self.p(ua, *a), self.p(ub, *a), self.p(ub, *b), self.p(ua, *b)], mat, self.normal(um, *n))

    def cap(self, mb, u, poly, mat, sign):
        """The section polygon at u, facing along -u (sign -1) or +u (+1)."""
        t = self.along(u)
        pts = [self.p(u, x, z) for x, z in poly]
        f = mb.face(mb.verts(pts), mat)
        f.normal_update()
        if f.normal.dot(Vector((t[0] * sign, t[1] * sign, 0.0))) < 0:
            f.normal_flip()

    def box(self, mb, u, x, z, size, mat):
        """A box centered at section point (u, x, z): size (across, along, up)."""
        c = self.p(u, x, z)
        a, t = self.across(u), self.along(u)
        mb.oriented_box(c, (a[0], a[1], 0.0), (t[0], t[1], 0.0), size, mat)

    def dark(self, mb, u, x, w, z0, z1, side=-1.0, off=0.03):
        """A dark opening on the face at x facing `side` across, `off` in
        front of it."""
        a, t = self.across(u), self.along(u)
        c = self.p(u, x + side * (off - 0.03), 0.0)
        _dark(mb, (c[0], c[1]), (a[0] * side, a[1] * side), t, w, z0, z1)


def _section(s, kmax=None):
    """The stand's section as a counter-clockwise polygon (x, z): field
    wall, terraces (the first `kmax` risers; all by default), walk, back
    parapet, the outer face down to the ground. Returns (polygon, edges
    with their material roles, x of the outer face)."""
    D, n = s["depth"], s["steps"]
    xf, xo = D / 2, -D / 2 + s["wall"]
    xs0 = xf - s["wall"]
    walk_z = s["first"] + n * s["rise"]
    xb = xo + s["walk"]
    tread = (xs0 - xb) / n
    k = n if kmax is None else min(n, kmax)
    pts = [(xf, 0.0), (xf, s["front"]), (xs0, s["front"]), (xs0, s["first"])]
    roles = ["wall", "wall", "wall"]
    z = s["first"]
    x = xs0
    for i in range(k):
        pts.append((x - tread, z))
        roles.append("tread")
        z += s["rise"]
        pts.append((x - tread, z))
        roles.append("riser")
        x -= tread
    if k == n:
        pts.append((xo + 0.3, walk_z))
        roles.append("walk")
        pts.append((xo + 0.3, s["top"]))
        roles.append("parapet")
        pts.append((xo, s["top"]))
        roles.append("parapet")
        pts.append((xo, 0.0))
        roles.append("face")
    else:
        # broken: the slab ends at the last tread, the face below it
        pts.append((xo, z))
        roles.append("broken")
        pts.append((xo, 0.0))
        roles.append("face")
    roles.append("ground")
    return pts, roles, xo, tread


MATS = {"wall": ("Stone", 2), "tread": ("Stone", 2), "riser": ("Stone", 2), "walk": ("Stone", 2),
        "parapet": ("Plaster", 0), "face": ("Plaster", 0), "broken": ("Stone", 2), "earth": ("Ground", 0)}


def _stand_run(h, sw, s, u0, u1, kmax=None, face_top=None, caps=(True, True)):
    """One stretch u0..u1 of a stand: the section swept along it (terraces
    up to `kmax`), the outer face cut to `face_top` (u, x -> z function or
    None), the section caps at its ends."""
    mb, fl = h.walls, h.floor
    poly, roles, xo, _tread = _section(s, kmax)
    n = len(poly)
    for i in range(n):
        role = roles[i]
        if role == "ground":
            continue
        a, b = poly[i], poly[(i + 1) % n]
        if role == "face" and face_top is not None:
            continue
        mat, kind = MATS[role]
        target = fl if role in ("walk",) else mb
        target.style(kind=kind)
        nx, nz = (b[1] - a[1]), -(b[0] - a[0])
        sw.strip(target, u0, u1, a, b, mat, (nx, nz))
    if face_top is not None:
        # the outer face in columns of about 1 m under a broken line
        us = []
        n_col = max(1, round(sw.meters(u1 - u0) / 1.0))
        us = [u0 + (u1 - u0) * k / n_col for k in range(n_col + 1)]
        mb.style(kind=0)
        for ua, ub in zip(us, us[1:]):
            zt = face_top((ua + ub) / 2)
            if zt < 0.2:
                continue
            _quad(mb, [sw.p(ua, xo, 0.0), sw.p(ub, xo, 0.0), sw.p(ub, xo, zt), sw.p(ua, xo, zt)], "Plaster",
                  sw.normal((ua + ub) / 2, -1.0, 0.0))
            _quad(mb, [sw.p(ua, xo, zt), sw.p(ub, xo, zt), sw.p(ub, xo + 0.35, zt), sw.p(ua, xo + 0.35, zt)],
                  "Stone", (0, 0, 1))
    mb.style(kind=2)
    if caps[0]:
        sw.cap(mb, u0, poly, "Stone", -1.0)
    if caps[1]:
        sw.cap(mb, u1, poly, "Stone", 1.0)
    return poly


def _stand_face(h, sw, s, u0, u1, r, bays, top=None, entrances=True):
    """Pilasters, plinth, cornice and openings on the outer face from u0
    to u1 (`bays` bays); `top` (u -> z) leaves out what lies above it."""
    mb = h.walls
    xo = -s["depth"] / 2 + s["wall"]
    H = s["top"]
    lim = top or (lambda u: H)
    us = [u0 + (u1 - u0) * k / bays for k in range(bays + 1)]
    mb.style(kind=1)
    for k, u in enumerate(us):
        zt = lim(u)
        if zt < 0.5:
            continue
        hgt = min(H - 0.5, zt)
        # pilasters inside the box at the piece's ends (neighbours share them)
        uu = u
        if k == 0:
            uu = u + 0.36 / sw.meters(1.0)
        elif k == bays:
            uu = u - 0.36 / sw.meters(1.0)
        sw.box(mb, uu, xo - 0.2, hgt / 2, (0.4, 0.7, hgt), "Stone")
    mb.style(kind=1)
    for ua, ub in zip(us, us[1:]):
        um, half = (ua + ub) / 2, sw.meters(ub - ua) / 2
        if lim(ua + 1e-4) >= H - 0.01 and lim(ub - 1e-4) >= H - 0.01:
            sw.box(mb, um, xo - 0.2, H - 0.25, (0.4, 2 * half, 0.5), "Stone")
    mb.style(kind=1)
    for ua, ub in zip(us, us[1:]):
        um, half = (ua + ub) / 2, sw.meters(ub - ua) / 2
        if lim(um) > 0.7:
            sw.box(mb, um, xo - 0.12, 0.35, (0.24, 2 * half, 0.7), "Stone")
    for k, (ua, ub) in enumerate(zip(us, us[1:])):
        um = (ua + ub) / 2
        bay = sw.meters(ub - ua)
        zt = lim(um)
        if entrances and k % 2 == 0 and zt > 3.6:
            sw.dark(h.walls, um, xo, min(2.6, bay * 0.5), 0.0, 3.2, off=0.27)
        for z0, z1, w in ((4.6, 5.8, 1.4), (7.8, 9.0, 1.4)):
            if zt > z1 + 0.3 and H > z1 + 1.0:
                for off in (-0.25, 0.25):
                    du = (ub - ua) * off
                    sw.dark(h.walls, um + du, xo, w, z0, z1)


def _vomitory(h, sw, s, u, k0, k1, w=2.6):
    """A tunnel mouth in the terraces between risers k0 and k1: a dark
    opening laid on the steps with low walls on its sides."""
    mb = h.walls
    xs0 = s["depth"] / 2 - s["wall"]
    poly, _roles, _xo, tread = _section(s)
    za = s["first"] + k0 * s["rise"]
    zb = s["first"] + k1 * s["rise"]
    xa, xb = xs0 - k0 * tread, xs0 - k1 * tread
    a, t = sw.across(u), sw.along(u)
    hw = w / 2 / sw.meters(1.0)
    pts = [sw.p(u - hw, xa, za + 0.03), sw.p(u + hw, xa, za + 0.03), sw.p(u + hw, xb, zb + 0.03),
           sw.p(u - hw, xb, zb + 0.03)]
    mb.style(kind=3)
    _quad(mb, pts, "Wood", (0, 0, 1))
    _quad(mb, [sw.p(u - hw, xa, za - 1.8), sw.p(u + hw, xa, za - 1.8), sw.p(u + hw, xa, za + 0.03),
               sw.p(u - hw, xa, za + 0.03)], "Wood", (a[0], a[1], 0.0))
    mb.style(kind=2)
    for side in (-1.0, 1.0):
        ue = u + side * (hw + 0.12 / sw.meters(1.0))
        p0 = Vector(sw.p(ue, xa, za + 0.5))
        p1 = Vector(sw.p(ue, xb, zb + 0.5))
        mb.oriented_box((p0 + p1) / 2, p1 - p0, (t[0], t[1], 0.0), ((p1 - p0).length, 0.25, 1.0), "Stone")


def _bank(h, sw, s, u0, u1, r, damage):
    """The low bank of a small ground: a front wall, a few concrete steps,
    a walk and an earth slope down to the ground behind."""
    mb, fl = h.walls, h.floor
    D, n = s["depth"], s["steps"]
    xf = D / 2
    xs0 = xf - s["wall"]
    walk_z = s["first"] + n * s["rise"]
    keep = n if damage == 0 else (3 if damage == 1 else 1)
    run = 0.8
    xb = xs0 - n * run
    poly = [(xf, 0.0), (xf, s["front"]), (xs0, s["front"]), (xs0, s["first"])]
    z, x = s["first"], xs0
    for i in range(n):
        poly.append((x - run, z))
        z += s["rise"]
        poly.append((x - run, z))
        x -= run
    poly.append((xb - s["walk"], walk_z))
    poly.append((-D / 2, 0.0))
    m = len(poly)
    us = sw.us(u0, u1)
    cut_u = None
    if damage == 1:
        c = r.uniform(-0.3, 0.3) * (u1 - u0) / 2
        cut_u = (c - (u1 - u0) * 0.15, c + (u1 - u0) * 0.15)
    for i in range(m - 1):
        a, b = poly[i], poly[i + 1]
        last = i == m - 2
        mat, kind = ("Ground", 0) if last else ("Stone", 2)
        if i == m - 3:
            mat, kind = "Ground", 0
        nx, nz = (b[1] - a[1]), -(b[0] - a[0])
        for ua, ub in zip(us, us[1:]):
            um = (ua + ub) / 2
            if damage >= 2 and not last:
                continue
            if damage == 1 and cut_u and cut_u[0] < um < cut_u[1] and i >= 4 + 2 * keep and mat != "Ground":
                continue
            target = fl if mat == "Ground" else mb
            target.style(kind=kind)
            _quad(target, [sw.p(ua, *a), sw.p(ub, *a), sw.p(ub, *b), sw.p(ua, *b)], mat, sw.normal(um, nx, nz))
    if damage >= 2:
        # the bank stays, its terraces are rubble
        mb.style(kind=2)
        for ua, ub in zip(us, us[1:]):
            sw.box(mb, (ua + ub) / 2, xf - 0.2, 0.35, (0.4, sw.meters(ub - ua), 0.7), "Stone")
        for k in range(6):
            u = u0 + (u1 - u0) * (k + 0.5) / 6
            c = sw.p(u, r.uniform(-1.0, 3.0), 0.0)
            _heap(h.debris, r, c[0], c[1], 1.6, 2.0, 1.4, n=2, mat="Stone")
    elif damage == 1:
        for k in range(3):
            u = r.uniform(cut_u[0], cut_u[1])
            c = sw.p(u, r.uniform(0.0, 3.0), 0.0)
            _heap(h.debris, r, c[0], c[1], 1.4, 1.4, 1.6, n=2, mat="Stone")
    if damage < 2:
        mb.style(kind=2)
        sw.cap(mb, u0, poly, "Stone", -1.0)
        sw.cap(mb, u1, poly, "Stone", 1.0)


def _stand(h, sw, s, r, bays, damage, vomitories=(), u0=None, u1=None):
    """A stand piece from u0 to u1 in its damage level."""
    u0 = -sw.half if u0 is None else u0
    u1 = sw.half if u1 is None else u1
    n = s["steps"]
    if damage == 0:
        _stand_run(h, sw, s, u0, u1)
        _stand_face(h, sw, s, u0, u1, r, bays)
        for u in vomitories:
            _vomitory(h, sw, s, u, 7, 11)
        return
    if damage == 1:
        # a stretch of about a third of the piece: the upper terraces fell
        # into the hollow under them, the face broke down to them
        span = (u1 - u0) * r.uniform(0.3, 0.4)
        c = r.uniform(u0 + span / 2 + (u1 - u0) * 0.08, u1 - span / 2 - (u1 - u0) * 0.08)
        ca, cb = c - span / 2, c + span / 2
        k0 = r.randrange(5, 9)
        z0 = s["first"] + k0 * s["rise"]
        xo = -s["depth"] / 2 + s["wall"]
        jag = r.uniform(0.0, 100.0)

        def top(u):
            # the face steps down from the full height to the broken stretch
            # (a jagged line, the same wherever it is asked)
            noise = (math.sin(sw.meters(u) * 2.3 + jag) * 43758.5453) % 1.0
            base = z0 + 0.4 + 1.2 * noise
            if ca < u < cb:
                return base
            edge = sw.meters(min(abs(u - ca), abs(u - cb)))
            return min(s["top"], base + edge * 1.6)

        _stand_run(h, sw, s, u0, ca, caps=(True, True))
        _stand_run(h, sw, s, cb, u1, caps=(True, True))
        _stand_run(h, sw, s, ca, cb, kmax=k0, face_top=top, caps=(False, False))
        _stand_face(h, sw, s, u0, u1, r, bays, top=lambda u: s["top"] if not (ca - 0.02 < u < cb + 0.02)
                    else top(u))
        for u in vomitories:
            if not (ca - 0.05 < u < cb + 0.05):
                _vomitory(h, sw, s, u, 7, 11)
        # rubble and broken slabs in the stretch: on the remaining steps
        # and at the foot of the face
        poly, _roles, xo, tread = _section(s)
        xs0 = s["depth"] / 2 - s["wall"]
        for k in range(5):
            u = ca + (cb - ca) * (k + 0.5) / 5
            x = xs0 - (k0 + r.uniform(1, 5)) * tread
            p = sw.p(u, x, 0.0)
            _heap(h.debris, r, p[0], p[1], 1.8, 1.8, z0 + r.uniform(1.0, 2.6), n=2, mat="Stone")
        h.debris.style(kind=2)
        for k in range(4):
            u = r.uniform(ca, cb)
            x = xs0 - (k0 + r.uniform(2, 9)) * tread
            p = Vector(sw.p(u, x, z0 + r.uniform(0.6, 2.4)))
            a, t = sw.across(u), sw.along(u)
            tilt = r.uniform(-0.6, 0.6)
            h.debris.oriented_box(p, (a[0], a[1], r.uniform(0.3, 0.7)), (t[0], t[1], tilt),
                                  (r.uniform(2.5, 4.5), r.uniform(1.5, 3.0), 0.3), "Stone")
        for k in range(3):
            u = r.uniform(ca, cb)
            p = sw.p(u, xo - 1.2, 0.0)
            _heap(h.debris, r, p[0], p[1], 1.0, 1.6, 1.4, n=1, mat="Stone")
        faces = []
        for u in (u0 + (u1 - u0) * 0.2, u0 + (u1 - u0) * 0.8):
            c = sw.p(u, xo, 0.0)
            a, t = sw.across(u), sw.along(u)
            faces.append(((c[0], c[1]), (-a[0], -a[1]), t, sw.meters((u1 - u0) * 0.15)))
        _holes(h.walls, r, faces, 4, 4.0, 9.5)
        return
    # ruin: a bank of rubble over the lowest terraces, stumps of the face
    # and of the raking frames
    _mound(h, sw, s, u0, u1, r)


# The rubble bank of a fallen stand across its section (x, height share).
MOUND = [(1.0, 0.0), (0.98, 0.25), (0.75, 0.45), (0.35, 0.82), (-0.15, 1.0), (-0.55, 0.88), (-0.92, 0.55),
         (-0.98, 0.3), (-1.0, 0.0)]


def _mound(h, sw, s, u0, u1, r, peak=3.5, faces=True, caps=(True, True)):
    """A bank of rubble along u0..u1 (`peak` m high, rough), the stump of
    the field wall in front, stumps of the outer face (`faces`) and raking
    beams broken off over it."""
    mb, deb = h.walls, h.debris
    half = s["depth"] / 2
    xo = -half + s["wall"]
    n_u = max(2, round(sw.meters(u1 - u0) / 2.0))
    us = [u0 + (u1 - u0) * k / n_u for k in range(n_u + 1)]
    grid = []
    for i, u in enumerate(us):
        row = []
        for j, (fx, fz) in enumerate(MOUND):
            jitter = 0.0 if j in (0, len(MOUND) - 1) else r.uniform(-0.35, 0.35)
            if i in (0, n_u):
                jitter *= 0.3
            row.append((fx * (half - 0.05), max(0.0, fz * peak + jitter * fz)))
        grid.append(row)
    deb.style(kind=0)
    for i in range(n_u):
        for j in range(len(MOUND) - 1):
            a0, a1 = grid[i][j], grid[i][j + 1]
            b0, b1 = grid[i + 1][j], grid[i + 1][j + 1]
            pts = [sw.p(us[i], *a0), sw.p(us[i + 1], *b0), sw.p(us[i + 1], *b1), sw.p(us[i], *a1)]
            if j in (2, 5) and (i + j) % 3 == 0:
                deb.style(kind=2)
            _quad(deb, pts, "Stone", (0, 0, 1))
            deb.style(kind=0)
    for k, u in ((0, u0), (n_u, u1)):
        if caps[0 if k == 0 else 1]:
            sw.cap(deb, u, grid[k], "Stone", -1.0 if k == 0 else 1.0)
    # the field wall's stump
    mb.style(kind=2)
    for ua, ub in zip(us, us[1:]):
        hgt = r.uniform(0.6, 1.2)
        sw.box(mb, (ua + ub) / 2, half - 0.2, hgt / 2, (0.4, sw.meters(ub - ua), hgt), "Stone")
    if faces:
        mb.style(kind=0)
        for ua, ub in zip(us, us[1:]):
            hgt = r.uniform(1.4, 3.8)
            sw.box(mb, (ua + ub) / 2, xo - 0.2, hgt / 2, (0.4, sw.meters(ub - ua) * 0.9, hgt), "Plaster")
    deb.style(kind=2)
    for k in range(max(2, n_u // 3)):
        u = u0 + (u1 - u0) * (k + 0.5) / max(2, n_u // 3)
        a = Vector(sw.p(u, xo + 1.0, 1.0))
        b = Vector(sw.p(u + r.uniform(-0.1, 0.1) / sw.meters(1.0), xo + r.uniform(6.0, 9.0), peak + r.uniform(0.0, 0.6)))
        t = sw.along(u)
        deb.oriented_box((a + b) / 2, b - a, (t[0], t[1], 0.0), ((b - a).length, 0.5, 0.7), "Stone")
        p = Vector(sw.p(u, r.uniform(-4.0, 6.0), peak * 0.7))
        a2 = sw.across(u)
        deb.oriented_box(p, (a2[0], a2[1], r.uniform(-0.5, 0.5)), (t[0], t[1], r.uniform(-0.4, 0.4)),
                         (r.uniform(2.0, 3.5), r.uniform(1.5, 2.5), 0.3), "Stone")


# -- stadium: straight stand --------------------------------------------------------------


@env_part("stadium_stand")
def stadium_stand(model, name, p, box):
    """A straight piece of an open stadium stand of the 1920s / 1930s,
    30 m along Y: concrete terraces (20 risers of 0.5 m) rising from the
    field wall (+X) to a walk under the back parapet, the outer face (-X)
    of rendered concrete between pilasters with entrances, two rows of
    small openings and a cornice; two tunnel mouths (vomitories) in the
    terraces. No roof. `piece = "bank"`: the low terraced earth bank of a
    small ground (five steps, an earth slope behind). `damage` 1: a stretch
    whose upper terraces fell into the hollow under them, the face broken
    down there, shell holes; 2: a bank of rubble over the lowest terraces
    with stumps of the face and the raking frames. Parameters: `seed`,
    `piece`."""
    h = House(model, name, p, box, "Stone", 2)
    r = h.r
    hl = box.hl
    piece = p.get("piece", "stand")
    sw = Sweep(hl, segs=6)
    if piece == "bank":
        _bank(h, sw, BANK, -hl, hl, r, h.damage)
    else:
        _stand(h, sw, STAND, r, 6, h.damage, vomitories=(-hl / 2, hl / 2))
    if not h.floor.bm.faces:
        h.floor.style(kind=2)
        h.floor.box((STAND["depth"] / 2 - 0.2 if piece != "bank" else 4.8, 0.0, 0.02), (0.3, 1.0, 0.04), "Stone")
    h.finish()


# -- stadium: curved stand ----------------------------------------------------------------

# The curved piece: 18 degrees of a ring of stands whose field side has a
# radius of 60 m and outer face 80 m (five make a quarter round, at whole
# degrees of heading); the center of the curve lies on +X.
CURVE_INNER_M = 60.0
CURVE_DEG = 18.0


def curve_center():
    """Distance of the center of the curve from the model origin along +X
    (the bounds of the piece centered on the origin)."""
    half = math.radians(CURVE_DEG / 2)
    outer = CURVE_INNER_M + STAND["depth"]
    return (outer + CURVE_INNER_M * math.cos(half)) / 2


@env_part("stadium_curve")
def stadium_curve(model, name, p, box):
    """A curved piece of the stand: the section of the straight piece swept
    over 18 degrees of a ring (the field side at a radius of 60 m, the
    outer face at 80 m), so that five make a quarter round between two
    straight runs. The center of the curve lies `curve_center()` = 69.63 m
    along +X from the origin. One tunnel mouth in the middle. `damage` as
    the straight piece. Parameters: `seed`."""
    h = House(model, name, p, box, "Stone", 2)
    r = h.r
    half = math.radians(CURVE_DEG / 2)
    rm = CURVE_INNER_M + STAND["depth"] / 2
    sw = Sweep(half, curve=True, rm=rm, cx=curve_center(), segs=4)
    _stand(h, sw, STAND, r, 4, h.damage, vomitories=(0.0,))
    if not h.floor.bm.faces:
        h.floor.style(kind=2)
        c = sw.p(0.0, STAND["depth"] / 2 - 0.2, 0.0)
        h.floor.box((c[0], c[1], 0.02), (0.3, 1.0, 0.04), "Stone")
    h.finish()


# -- stadium: gate building --------------------------------------------------------------


@env_part("stadium_gate")
def stadium_gate(model, name, p, box):
    """The gate building of the stadium in place of a straight piece (30 m
    along Y): two pylons of 10 m carry the terraces on the field side
    (+X) and rise as towers of 18 m on the outer side (-X); between them a
    passage of 10 m (`passage`) runs across onto the field, 7.5 m clear
    under a lintel that carries the upper terraces and the walk; iron gate
    leaves stand open against the passage walls. No signs or inscriptions.
    `damage` 1: one tower broken off at 12-14 m, holes in the lintel; 2:
    stumps of the pylons on rubble, the passage open. Parameters: `seed`,
    `passage`."""
    h = House(model, name, p, box, "Stone", 2)
    r = h.r
    hl, H = box.hl, box.height
    gx = p.get("passage", 10.0) / 2
    s = STAND
    sw = Sweep(hl, segs=6)
    mb, deb = h.walls, h.debris
    xo = -s["depth"] / 2 + s["wall"]
    clear = 7.5
    poly, roles, _xo, tread = _section(s)
    xs0 = s["depth"] / 2 - s["wall"]
    k_low = int(math.ceil((clear + 0.6 - s["first"]) / s["rise"]))
    zl = s["first"] + k_low * s["rise"]
    xl = xs0 - k_low * tread
    tx0, tx1 = xo - 0.3, xo + 6.0
    broken = (1.0 if r.random() < 0.5 else -1.0) if h.damage == 1 else 0.0
    cut_z = r.uniform(12.5, 14.5)
    if h.damage >= 2:
        for sg in (-1.0, 1.0):
            ua, ub = (gx, hl) if sg > 0 else (-hl, -gx)
            _mound(h, sw, s, ua, ub, r, peak=3.8, faces=False)
            mb.style(kind=0)
            mb.box(((tx0 + tx1) / 2, (ua + ub) / 2, 2.6), (tx1 - tx0, ub - ua - 0.1, 5.2), "Plaster")
        h.floor.style(kind=2)
        h.floor.box((0.0, 0.0, 0.03), (s["depth"] - 0.2, 2 * gx, 0.06), "Stone")
        h.finish()
        return
    for sg in (-1.0, 1.0):
        ua, ub = (gx, hl) if sg > 0 else (-hl, -gx)
        _stand_run(h, sw, s, ua, ub)
        # the tower on the outer half of the pylon (its passage side 3 cm
        # in front of the section cap)
        top = cut_z if broken == sg else H
        ya, yb = (gx - 0.03, ub) if sg > 0 else (ua, -gx + 0.03)
        cx, cy = (tx0 + tx1) / 2, (ya + yb) / 2
        mb.style(kind=0)
        mb.box((cx, cy, top / 2), (tx1 - tx0, yb - ya, top), "Plaster")
        mb.style(kind=1)
        mb.box((cx, cy, 0.45), (tx1 - tx0 + 0.2, yb - ya, 0.9), "Stone")
        if top >= H:
            mb.box((cx, cy, H - 0.3), (tx1 - tx0 + 0.2, yb - ya, 0.6), "Stone")
        else:
            for k in range(3):
                _heap(deb, r, tx0 - 1.5 + r.uniform(-0.5, 2.5), cy + r.uniform(-3, 3), 1.6, 1.8, 1.6, n=2,
                      mat="Stone")
        # small windows in a grid (two columns on the outer front, one on
        # the passage side) of the stair towers; no signs or lettering
        for row in range(4):
            z0 = 5.0 + 2.6 * row
            if z0 + 1.4 > top - 1.0:
                continue
            for k in range(2):
                y = ua + (ub - ua) * (k + 1) / 3
                _dark(mb, (tx0 - 0.02, y), (-1, 0), (0, 1), 1.0, z0, z0 + 1.4)
            _dark(mb, (cx, (ya if sg > 0 else yb) - sg * 0.02), (0, -sg), (1, 0), 1.0, z0, z0 + 1.4)
        # the iron gate leaf, open against the passage wall
        mb.style(kind=3)
        mb.box((xo + 3.0, sg * (gx - 0.15), 2.4), (5.0, 0.12, 4.8), "Metal")
    # over the passage: the upper terraces, the walk, the parapet, the
    # outer face from the lintel up, on a lintel 7.5 m over the ground
    n = len(poly)
    for i in range(n):
        role = roles[i]
        a, b = poly[i], poly[(i + 1) % n]
        if role in ("tread", "riser") and min(a[1], b[1]) < zl - 1e-6:
            continue
        if role in ("wall", "ground"):
            continue
        if role == "face":
            a, b = (a[0], max(a[1], clear)), (b[0], max(b[1], clear))
        mat, kind = MATS[role]
        mb.style(kind=kind)
        sw.strip(mb, -gx, gx, a, b, mat, (b[1] - a[1], -(b[0] - a[0])))
    mb.style(kind=2)
    _quad(mb, [(xo, -gx, clear), (xo, gx, clear), (xl, gx, clear), (xl, -gx, clear)], "Stone", (0, 0, -1))
    _quad(mb, [(xl, -gx, clear), (xl, gx, clear), (xl, gx, zl), (xl, -gx, zl)], "Stone", (1, 0, 0))
    mb.style(kind=1)
    mb.box((xo - 0.2, 0.0, clear + 0.35), (0.4, 2 * gx, 0.7), "Stone")
    # passage floor: a concrete apron
    h.floor.style(kind=2)
    h.floor.box((0.0, 0.0, 0.03), (s["depth"] - 0.2, 2 * gx, 0.06), "Stone")
    if h.damage == 1:
        # shell holes in the lintel only (on the towers they would read as
        # signs among the window grid)
        faces = [((xo, 0.0), (-1, 0), (0, 1), gx * 0.7)]
        _holes(mb, r, faces, 3, 8.2, 10.0, size=(1.4, 1.6))
    h.finish()


# -- the concrete hall --------------------------------------------------------------------


@env_part("hall_concrete")
def hall_concrete(model, name, p, box):
    """A large hall of the 1930s (depot, market hall, vehicle hall), 80 m
    along Y and 40 m across: concrete side walls of 8 m (`eaves`) between
    pilasters with a window band, a segmental concrete vault spanning the
    width on arched ribs every 8 m that stand out over it, a glazed
    lantern along the crown, the gable ends (+-Y) with a lunette window and
    a large door. Burns (its contents). `damage` 1: holes in the vault and
    the lantern, a door torn off, shell holes; 2: wall stumps, rib stumps,
    fallen pieces of the vault on heaps. Parameters: `seed`, `eaves`."""
    h = House(model, name, p, box, "Stone", 2)
    r = h.r
    # the pilasters and the gable walls stand out of the walls' lines
    H, hw, hl = box.height, box.hw - 0.18, box.hl - 0.3
    mb, rf, fl = h.walls, h.roof, h.floor
    dmg = h.damage
    ze = p.get("eaves", 8.0)
    crown = H - 1.1
    seg = 16
    xs = [-hw + 2 * hw * k / seg for k in range(seg + 1)]
    lantern = 3.0

    def arch(x):
        # a segmental arch through (+-hw, ze) and (0, crown)
        rise = crown - ze
        R = (hw * hw + rise * rise) / (2 * rise)
        return crown - R + math.sqrt(max(0.0, R * R - x * x))

    first_w = len(mb.bm.faces)
    fl.style(kind=2)
    fl.box((0, 0, 0.05), (2 * hw - 0.8, 2 * hl - 0.8, 0.1), "Stone")
    n_bays = 10
    ys = [-hl + 2 * hl * k / n_bays for k in range(n_bays + 1)]
    wall_top = ze if dmg < 2 else 0.0
    # side walls: plinth, window band, pilasters
    for sx in (-1.0, 1.0):
        x = sx * (hw - 0.35)
        if dmg >= 2:
            for ya, yb in zip(ys, ys[1:]):
                zt = r.uniform(1.0, 3.5)
                mb.style(kind=2)
                mb.box((x, (ya + yb) / 2, zt / 2), (0.4, yb - ya, zt), "Stone")
            continue
        mb.style(kind=2)
        _quad(mb, [(x + sx * 0.2, -hl, 0.0), (x + sx * 0.2, hl, 0.0), (x + sx * 0.2, hl, 3.0),
                   (x + sx * 0.2, -hl, 3.0)], "Stone", (sx, 0, 0))
        _quad(mb, [(x + sx * 0.2, -hl, 6.6), (x + sx * 0.2, hl, 6.6), (x + sx * 0.2, hl, ze),
                   (x + sx * 0.2, -hl, ze)], "Stone", (sx, 0, 0))
        mb.style(kind=0)
        _quad(mb, [(x + sx * 0.19, -hl, 3.0), (x + sx * 0.19, hl, 3.0), (x + sx * 0.19, hl, 6.6),
                   (x + sx * 0.19, -hl, 6.6)], "Glass", (sx, 0, 0),
              [(SHOP + 0.001, 1.0), (SHOP + 0.999, 1.0), (SHOP + 0.999, 0.0), (SHOP + 0.001, 0.0)])
        mb.style(kind=2)
        for y in ys:
            yy = min(max(y, -hl + 0.35), hl - 0.35)
            mb.box((x + sx * 0.25, yy, ze / 2), (0.5, 0.7, ze), "Stone")
    # gable ends: wall to the arch, lunette, door
    for sy in (-1.0, 1.0):
        y = sy * (hl - 0.2)
        if dmg >= 2:
            for xa, xb in zip(xs, xs[1:]):
                zt = r.uniform(1.0, 4.0)
                mb.style(kind=2)
                mb.box(((xa + xb) / 2, y, zt / 2), (xb - xa, 0.4, zt), "Stone")
            continue
        mb.style(kind=2)
        door = 5.0
        for xa, xb in zip(xs, xs[1:]):
            za, zb = arch(xa), arch(xb)
            lo = 0.0 if abs((xa + xb) / 2) > door / 2 else 5.5
            _quad(mb, [(xa, y + sy * 0.2, lo), (xb, y + sy * 0.2, lo), (xb, y + sy * 0.2, zb),
                       (xa, y + sy * 0.2, za)], "Stone", (0, sy, 0))
        # the lunette: a half-round of glass under the vault
        mb.style(kind=0)
        rl = hw * 0.55
        zc = ze + 0.6
        ring = [(math.cos(math.pi * k / 10) * rl, zc + math.sin(math.pi * k / 10) * rl * 0.62) for k in range(11)]
        for (x0, z0), (x1, z1) in zip(ring, ring[1:]):
            _quad(mb, [(x0, y + sy * 0.23, zc), (x1, y + sy * 0.23, zc), (x1, y + sy * 0.23, z1),
                       (x0, y + sy * 0.23, z0)], "Glass", (0, sy, 0),
                  [(SHOP + 0.5 + x0 / (2 * rl), 1.0), (SHOP + 0.5 + x1 / (2 * rl), 1.0),
                   (SHOP + 0.5 + x1 / (2 * rl), 0.0), (SHOP + 0.5 + x0 / (2 * rl), 0.0)])
        # the door: two leaves (one fallen when damaged)
        mb.style(kind=1)
        if not (dmg == 1 and sy > 0):
            mb.box((0.0, y + sy * 0.1, 2.75), (door, 0.15, 5.5), "Metal")
        else:
            _heap(h.debris, r, 0.0, y - sy * 4.0, 2.0, 1.4, 0.8, n=1, mat="Metal")
            mb.box((0.0, y - sy * 3.0, 0.12), (door, 5.4, 0.2), "Metal")
        mb.style(kind=1)
        mb.box((0.0, y + sy * 0.3, 5.75), (door + 1.2, 0.3, 0.5), "Stone")
    # the vault, ribs, lantern
    if dmg < 2:
        holes = set()
        if dmg == 1:
            holes = {(i, j) for i in range(seg) for j in range(n_bays) if r.random() < 0.16 and abs(i - seg / 2) > 1}
        rf.style(kind=2)
        for i in range(seg):
            xa, xb = xs[i], xs[i + 1]
            if abs((xa + xb) / 2) < lantern:
                continue
            for j in range(n_bays):
                if (i, j) in holes:
                    continue
                ya, yb = ys[j] - (0.3 if j == 0 else 0.0), ys[j + 1] + (0.3 if j == n_bays - 1 else 0.0)
                pts = [(xa, ya, arch(xa)), (xb, ya, arch(xb)), (xb, yb, arch(xb)), (xa, yb, arch(xa))]
                up = (-(arch(xb) - arch(xa)), 0.0, xb - xa)
                _quad(rf, pts, "Stone", up)
                _quad(rf, [(q[0], q[1], q[2] - 0.15) for q in pts], "Stone", (-up[0], 0.0, -up[2]))
        # lantern: low glazed sides and a flat concrete cap along the crown
        zc = H - 0.2
        rf.style(kind=0)
        for sx in (-1.0, 1.0):
            _quad(rf, [(sx * lantern, -hl + 0.3, arch(lantern)), (sx * lantern, hl - 0.3, arch(lantern)),
                       (sx * lantern, hl - 0.3, zc), (sx * lantern, -hl + 0.3, zc)], "Glass", (sx, 0, 0.3),
                  [(SHOP + 0.001, 1.0), (SHOP + 0.999, 1.0), (SHOP + 0.999, 0.0), (SHOP + 0.001, 0.0)])
        rf.style(kind=2)
        if dmg == 0:
            rf.box((0.0, 0.0, zc + 0.1), (2 * lantern + 0.6, 2 * hl - 0.4, 0.2), "Stone")
        else:
            for j in range(n_bays):
                if r.random() < 0.7:
                    rf.box((0.0, (ys[j] + ys[j + 1]) / 2, zc + 0.1), (2 * lantern + 0.6, ys[j + 1] - ys[j], 0.2),
                           "Stone")
        mb.style(kind=2)
        for j, y in enumerate(ys):
            yy = min(max(y, -hl + 0.4), hl - 0.4)
            for xa, xb in zip(xs, xs[1:]):
                a = Vector((xa, yy, arch(xa) + 0.25))
                b = Vector((xb, yy, arch(xb) + 0.25))
                mb.oriented_box((a + b) / 2, b - a, (0, 0, 1), ((b - a).length + 0.05, 0.5, 0.7), "Stone")
    faces = [((-hw, 0.0), (-1, 0), (0, 1), hl), ((hw, 0.0), (1, 0), (0, 1), hl)]
    if dmg == 1:
        _holes(mb, r, faces, 8, 1.0, 2.5)
        for k in range(6):
            _heap(h.debris, r, r.uniform(-hw + 5, hw - 5), r.uniform(-hl + 6, hl - 6), 2.2, 2.2, 1.2, n=2,
                  mat="Stone")
    elif dmg >= 2:
        for j, y in enumerate(ys):
            if j % 2:
                continue
            yy = min(max(y, -hl + 0.4), hl - 0.4)
            for sx in (-1.0, 1.0):
                a = Vector((sx * (hw - 0.4), yy, 0.0))
                b = Vector((sx * (hw - 3.0), yy + r.uniform(-1, 1), r.uniform(3.0, 5.5)))
                mb.style(kind=2)
                mb.oriented_box((a + b) / 2, b - a, (0, 1, 0), ((b - a).length, 0.5, 0.7), "Stone")
        h.debris.style(kind=2)
        for k in range(9):
            c = Vector((r.uniform(-hw + 6, hw - 6), r.uniform(-hl + 6, hl - 6), r.uniform(0.8, 2.0)))
            h.debris.oriented_box(c, (1.0, r.uniform(-0.3, 0.3), r.uniform(-0.5, 0.5)),
                                  (r.uniform(-0.2, 0.2), 1.0, r.uniform(-0.4, 0.4)),
                                  (r.uniform(5, 9), r.uniform(4, 7), 0.25), "Stone")
        for k in range(10):
            _heap(h.debris, r, r.uniform(-hw + 4, hw - 4), r.uniform(-hl + 5, hl - 5), 3.0, 3.0, 2.2, n=2,
                  mat="Stone")
    _ = first_w
    h.finish()


# -- street furniture: kiosk, fountain ---------------------------------------------------


@env_part("kiosk")
def kiosk(model, name, p, box):
    """A street kiosk of about 1930 (newspapers, drinks): an octagon on a
    low base, wooden panels under a band of glazing with a serving hatch,
    an octagonal sheet roof with eaves and a finial. Parameters: `seed`."""
    r = rng(p.get("seed", 1))
    mb = model.mb(name)
    H, hw = box.height, box.hw
    rad = hw - 0.45
    n = 8
    ang = [math.pi / 8 + 2 * math.pi * k / n for k in range(n)]
    ring = [(math.cos(a) * rad, math.sin(a) * rad) for a in ang]
    mb.style(kind=2)
    mb.prism([(x * 1.06, y * 1.06) for x, y in ring], 0.0, 0.25, "Stone")
    ze = H - 1.3
    hatch = r.randrange(n)
    for k in range(n):
        a, b = ring[k], ring[(k + 1) % n]
        mid = ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2)
        nn = (mid[0] / rad, mid[1] / rad)
        mb.style(kind=1)
        _quad(mb, [(a[0], a[1], 0.25), (b[0], b[1], 0.25), (b[0], b[1], 1.1), (a[0], a[1], 1.1)], "Wood",
              (nn[0], nn[1], 0))
        mb.style(kind=0)
        _quad(mb, [(a[0], a[1], 1.1), (b[0], b[1], 1.1), (b[0], b[1], ze), (a[0], a[1], ze)], "Glass",
              (nn[0], nn[1], 0),
              [(SHOP + 0.001, 1.0), (SHOP + 0.999, 1.0), (SHOP + 0.999, 0.0), (SHOP + 0.001, 0.0)])
        mb.style(kind=1)
        _quad(mb, [(a[0], a[1], ze), (b[0], b[1], ze), (b[0], b[1], ze + 0.35), (a[0], a[1], ze + 0.35)],
              "Wood", (nn[0], nn[1], 0))
        if k == hatch:
            mb.box((mid[0] + nn[0] * 0.25, mid[1] + nn[1] * 0.25, 1.15), (0.5 if abs(nn[0]) > 0.5 else 1.2,
                   1.2 if abs(nn[0]) > 0.5 else 0.5, 0.08), "Wood")
    # roof: octagonal pyramid with eaves, a finial
    mb.style(kind=2)
    eave = [(math.cos(a) * (hw - 0.02), math.sin(a) * (hw - 0.02)) for a in ang]
    zr = H - 0.45
    for k in range(n):
        a, b = eave[k], eave[(k + 1) % n]
        mid = ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2)
        _quad(mb, [(a[0], a[1], ze + 0.3), (b[0], b[1], ze + 0.3), (0.0, 0.0, zr)], "Metal",
              (mid[0], mid[1], 1.0))
        _quad(mb, [(a[0], a[1], ze + 0.25), (b[0], b[1], ze + 0.25), (0.0, 0.0, ze + 0.25)], "Metal",
              (0, 0, -1))
    mb.style(kind=3)
    mb.cylinder((0, 0, zr - 0.05), (0, 0, H - 0.2), 0.05, 0.04, seg=6, mat="Metal", smooth=False)
    mb.blob((0, 0, H - 0.12), (0.12, 0.12, 0.12), "Metal", seg=6, rings=4, rng=r, rough=0.0)


@env_part("fountain")
def fountain(model, name, p, box):
    """A fountain for a round square: a round basin of dressed stone (rim
    0.6 m high, `rim` thick), water in it, a pedestal in the middle with a
    bowl and a finial (no figures). Parameters: `seed`, `rim`."""
    r = rng(p.get("seed", 1))
    mb = model.mb(name)
    H, hw = box.height, box.hw
    t = p.get("rim", 0.45)
    n = 32
    ro, ri = hw, hw - t
    mb.style(kind=1)
    for k in range(n):
        a, b = 2 * math.pi * k / n, 2 * math.pi * (k + 1) / n
        ca, sa, cb, sb = math.cos(a), math.sin(a), math.cos(b), math.sin(b)
        cm, sm = math.cos((a + b) / 2), math.sin((a + b) / 2)
        _quad(mb, [(ro * ca, ro * sa, 0.0), (ro * cb, ro * sb, 0.0), (ro * cb, ro * sb, 0.6), (ro * ca, ro * sa, 0.6)],
              "Stone", (cm, sm, 0))
        _quad(mb, [(ri * ca, ri * sa, 0.15), (ri * cb, ri * sb, 0.15), (ri * cb, ri * sb, 0.6),
                   (ri * ca, ri * sa, 0.6)], "Stone", (-cm, -sm, 0))
        _quad(mb, [(ri * ca, ri * sa, 0.6), (ri * cb, ri * sb, 0.6), (ro * cb + 0.05 * cb, ro * sb + 0.05 * sb, 0.6),
                   (ro * ca + 0.05 * ca, ro * sa + 0.05 * sa, 0.6)], "Stone", (0, 0, 1))
    # water: a dark mirror 0.25 m under the rim
    mb.style(kind=0)
    water = [(ri * math.cos(2 * math.pi * k / n), ri * math.sin(2 * math.pi * k / n)) for k in range(n)]
    f = mb.face(mb.verts([(x, y, 0.35) for x, y in water]), "Glass")
    f.normal_update()
    if f.normal.z < 0:
        f.normal_flip()
    # the pedestal, the bowl, the finial
    mb.style(kind=1)
    mb.cylinder((0, 0, 0.3), (0, 0, 1.2), 0.9, 0.8, seg=8, mat="Stone", smooth=False)
    mb.cylinder((0, 0, 1.2), (0, 0, H * 0.55), 0.35, 0.3, seg=8, mat="Stone", smooth=False)
    mb.cylinder((0, 0, H * 0.55), (0, 0, H * 0.55 + 0.45), 0.4, 1.4, seg=12, mat="Stone", smooth=False)
    mb.cylinder((0, 0, H * 0.55 + 0.45), (0, 0, H * 0.55 + 0.6), 1.4, 1.4, seg=12, mat="Stone", smooth=False)
    mb.style(kind=0)
    f = mb.face(mb.verts([(1.25 * math.cos(2 * math.pi * k / 12), 1.25 * math.sin(2 * math.pi * k / 12),
                           H * 0.55 + 0.55) for k in range(12)]), "Glass")
    f.normal_update()
    if f.normal.z < 0:
        f.normal_flip()
    mb.style(kind=1)
    mb.cylinder((0, 0, H * 0.55 + 0.5), (0, 0, H - 0.4), 0.18, 0.14, seg=8, mat="Stone", smooth=False)
    mb.blob((0, 0, H - 0.25), (0.25, 0.25, 0.25), "Stone", seg=8, rings=4, rng=r, rough=0.0)


# -- sports grounds: line markings --------------------------------------------------------


def _line(mb, a, b, w=0.25, z=0.06):
    a, b = Vector((a[0], a[1], 0.0)), Vector((b[0], b[1], 0.0))
    d = b - a
    if d.length < 1e-4:
        return
    n = Vector((-d.y, d.x, 0.0)).normalized() * (w / 2)
    _quad(mb, [(a - n).to_tuple()[:2] + (z,), (b - n).to_tuple()[:2] + (z,), (b + n).to_tuple()[:2] + (z,),
               (a + n).to_tuple()[:2] + (z,)], "Paint", (0, 0, 1))


def _arc(mb, c, rad, a0, a1, segs, w=0.25):
    pts = [(c[0] + rad * math.cos(a0 + (a1 - a0) * k / segs), c[1] + rad * math.sin(a0 + (a1 - a0) * k / segs))
           for k in range(segs + 1)]
    for a, b in zip(pts, pts[1:]):
        _line(mb, a, b, w)


@env_part("pitch_lines")
def pitch_lines(model, name, p, box):
    """The white line markings of a sports ground (paint on the ground,
    0.06 m over it, a little wider than real lines so they read from the
    camera): `field = "football"` (the touch and goal lines of a 105 x 68 m
    pitch along Y, halfway line, centre circle, penalty and goal areas,
    goals of 7.32 x 2.44 m), `"tennis"` (a doubles court 23.77 x 10.97 m
    with service lines, the net 1.07 m on posts), `"track"` (a 400 m track:
    six lanes of 1.22 m round straights of 84.39 m and bends of 36.5 m
    inner radius, a low kerb inside). Stops nobody, hides nothing.
    Parameters: `field`, `seed`."""
    mb = model.mb(name)
    field = p.get("field", "football")
    _ = p.get("seed", 1)
    mb.style(kind=2)
    if field == "football":
        L, W = 105.0, 68.0
        hl, hw = L / 2, W / 2
        for a, b in (((-hw, -hl), (hw, -hl)), ((hw, -hl), (hw, hl)), ((hw, hl), (-hw, hl)), ((-hw, hl), (-hw, -hl)),
                     ((-hw, 0.0), (hw, 0.0))):
            _line(mb, a, b)
        _arc(mb, (0.0, 0.0), 9.15, 0.0, 2 * math.pi, 24)
        for sy in (-1.0, 1.0):
            y0 = sy * hl
            for d, wdt in ((16.5, 40.32), (5.5, 18.32)):
                y1 = y0 - sy * d
                _line(mb, (-wdt / 2, y0), (-wdt / 2, y1))
                _line(mb, (-wdt / 2, y1), (wdt / 2, y1))
                _line(mb, (wdt / 2, y1), (wdt / 2, y0))
            # the arc outside the penalty area
            ys = y0 - sy * 11.0
            a0 = math.acos(5.5 / 9.15)
            if sy > 0:
                _arc(mb, (0.0, ys), 9.15, math.pi + a0, 2 * math.pi - a0, 8)
            else:
                _arc(mb, (0.0, ys), 9.15, a0, math.pi - a0, 8)
            # the goal: white posts and bar, a dark net box behind
            mb.style(kind=2)
            for x in (-3.66, 3.66):
                mb.box((x, y0 + sy * 0.06, 1.22), (0.12, 0.12, 2.44), "Paint")
            mb.box((0.0, y0 + sy * 0.06, 2.38), (7.44, 0.12, 0.12), "Paint")
            mb.style(kind=3)
            _quad(mb, [(-3.66, y0 + sy * 2.0, 0.0), (3.66, y0 + sy * 2.0, 0.0), (3.66, y0 + sy * 1.2, 2.3),
                       (-3.66, y0 + sy * 1.2, 2.3)], "Metal", (0, sy, 0.5))
            mb.style(kind=2)
    elif field == "tennis":
        L, W, ws = 23.77, 10.97, 8.23
        hl, hw = L / 2, W / 2
        for x in (-hw, hw, -ws / 2, ws / 2):
            _line(mb, (x, -hl), (x, hl), 0.1)
        for y in (-hl, hl):
            _line(mb, (-hw, y), (hw, y), 0.1)
        for y in (-6.4, 6.4):
            _line(mb, (-ws / 2, y), (ws / 2, y), 0.1)
        _line(mb, (0.0, -6.4), (0.0, 6.4), 0.1)
        mb.style(kind=3)
        for x in (-hw - 0.9, hw + 0.9):
            mb.box((x, 0.0, 0.535), (0.1, 0.1, 1.07), "Metal")
        _quad(mb, [(-hw - 0.9, 0.0, 0.1), (hw + 0.9, 0.0, 0.1), (hw + 0.9, 0.0, 1.07), (-hw - 0.9, 0.0, 1.07)],
              "Metal", (0, 1, 0))
        _quad(mb, [(-hw - 0.9, 0.01, 0.1), (hw + 0.9, 0.01, 0.1), (hw + 0.9, 0.01, 1.07), (-hw - 0.9, 0.01, 1.07)],
              "Metal", (0, -1, 0))
        mb.style(kind=2)
        _quad(mb, [(-hw - 0.9, -0.03, 0.95), (hw + 0.9, -0.03, 0.95), (hw + 0.9, -0.03, 1.07),
                   (-hw - 0.9, -0.03, 1.07)], "Paint", (0, -1, 0))
    else:
        straight, r0, lane, n = 84.39, 36.5, 1.22, 6
        hs = straight / 2
        for k in range(n + 1):
            rad = r0 + lane * k
            for sx in (-1.0, 1.0):
                _line(mb, (sx * rad, -hs), (sx * rad, hs), 0.1)
            _arc(mb, (0.0, hs), rad, 0.0, math.pi, 24, 0.1)
            _arc(mb, (0.0, -hs), rad, math.pi, 2 * math.pi, 24, 0.1)
        # finish line across the lanes
        _line(mb, (r0, -hs + 0.05), (r0 + lane * n, -hs + 0.05), 0.15)
        # the kerb on the inside edge
        mb.style(kind=2)
        for sx in (-1.0, 1.0):
            mb.box((sx * (r0 - 0.1), 0.0, 0.05), (0.15, straight, 0.1), "Stone")
        for cy, a0 in ((hs, 0.0), (-hs, math.pi)):
            segs = 24
            for k in range(segs):
                a = a0 + math.pi * (k + 0.5) / segs
                c = (math.cos(a) * (r0 - 0.1), cy + math.sin(a) * (r0 - 0.1), 0.05)
                ln = 2 * math.pi * r0 / (2 * segs) + 0.05
                mb.oriented_box(c, (math.cos(a), math.sin(a), 0), (-math.sin(a), math.cos(a), 0), (0.15, ln, 0.1),
                                "Stone")
