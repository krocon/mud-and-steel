"""Landmarks of a northern European city around 1944 (prompt 137): a
neo-gothic clock tower, a tall power station chimney, a big wheel of
about 1900, the bay of a large train shed (an iron and glass barrel roof
on brick side walls) and an iron railing with gate piers. No real building
is copied: generic shapes with the main sizes of their type (catalog
entries, docs/SOURCES.md). The council hall, the city palace, the station
front and the power station are `city_house` blueprints (kit/city.py).

Damage is cut the cheap way of kit/landmarks.py where it fits (bmesh
bisect of everything above a broken line, rubble at the foot). Tall towers
(`clock_tower`, `chimney_tall`) also have a `Debris` variant (`debris =
true`): the band a fallen tower leaves, centered on the origin with its
foot end at -Y; the game turns it into the fall direction (as the iron
tower of prompt 135, `world/tall_tower.gd`).

The big wheel's Intact variant has its wheel (`_Wheel`, pivot on the
axle) apart from the frame so that the game can turn it, all wagons
(`_Wagons`) for still pictures and one wagon (`_Wagon`, at the bottom, where
one of `_Wagons` hangs too) that the game repeats round the turning wheel.

`Lattice` faces (see-through iron, env_lattice.gdshader) whose U is
shifted by LATTICE_DARK are painted dark iron instead of the tower's
yellow-brown (railings, glazing bars, spokes). Length runs along Y, width
along X, as everywhere in the kit.
"""

import math

from mathutils import Matrix, Vector

from .env import env_part, rng
from .landmarks import _cut, _rubble

# U offset of dark-painted lattice (env_lattice.gdshader: U > 5000).
LATTICE_DARK = 10000.0
SASH = 102.0


def _lattice(mb, pts, nu, nv, kind=0, dark=True, u0=0.0):
    off = LATTICE_DARK if dark else 0.0
    mb.style(kind=kind)
    mb.quad_uv([Vector(p) for p in pts], [(off + u0, 0.0), (off + u0 + nu, 0.0), (off + u0 + nu, nv), (off + u0, nv)],
               "Lattice", smooth=False)


def _beam(mb, a, b, size, mat="Metal", up=None):
    a, b = Vector(a), Vector(b)
    d = b - a
    if d.length < 1e-4:
        return
    side = up or (Vector((0, 0, 1)) if abs(d.normalized().z) < 0.9 else Vector((1, 0, 0)))
    mb.oriented_box((a + b) / 2, d, side, (d.length + size * 0.3, size, size), mat)


def _pyramid(mb, cx, cy, half, z0, z1, mat, half_y=None):
    hy = half if half_y is None else half_y
    base = [Vector((cx - half, cy - hy, z0)), Vector((cx + half, cy - hy, z0)),
            Vector((cx + half, cy + hy, z0)), Vector((cx - half, cy + hy, z0))]
    tip = mb.verts([(cx, cy, z1)])[0]
    vs = mb.verts(base)
    for i in range(4):
        mb.face([vs[i], vs[(i + 1) % 4], tip], mat)


def _glass(mb, c, n, t, w, z0, z1, code=SASH):
    """A window quad of width w on the plane through c (2D) facing n."""
    a, b = Vector(c) - Vector(t) * (w / 2), Vector(c) + Vector(t) * (w / 2)
    pts = [(a.x, a.y, z0), (b.x, b.y, z0), (b.x, b.y, z1), (a.x, a.y, z1)]
    nn = Vector((n[0], n[1], 0.0))
    if (Vector(pts[1]) - Vector(pts[0])).cross(Vector(pts[2]) - Vector(pts[0])).dot(nn) < 0:
        pts = list(reversed(pts))
    mb.style(kind=0)
    mb.quad_uv(pts, [(code + 0.001, 0.0), (code + 0.999, 0.0), (code + 0.999, 1.0), (code + 0.001, 1.0)], "Glass",
               smooth=False)


def _dial(mb, c, n, r):
    """Clock face on the plane through c (3D) facing n (2D unit)."""
    t = Vector((-n[1], n[0], 0.0))
    nn = Vector((n[0], n[1], 0.0))
    up = Vector((0, 0, 1))
    c = Vector(c)
    seg = 16
    ring = [c + nn * 0.05 + (t * math.cos(2 * math.pi * k / seg) + up * math.sin(2 * math.pi * k / seg)) * r
            for k in range(seg)]
    rim = [c + nn * 0.03 + (q - c - nn * 0.05) * 1.13 for q in ring]
    mb.style(kind=3)
    vs = mb.verts(rim)
    f = mb.face(vs, "Metal")
    if f.normal.dot(nn) < 0:
        f.normal_flip()
    mb.style(kind=2)
    vs = mb.verts(ring)
    f = mb.face(vs, "Plaster")
    if f.normal.dot(nn) < 0:
        f.normal_flip()
    mb.style(kind=3)
    for ang, ln, w in ((1.2, 0.55, 0.32), (2.5, 0.85, 0.22)):
        d = t * math.cos(ang) + up * math.sin(ang)
        q = c + nn * 0.1 + d * (r * ln / 2)
        mb.oriented_box(q, d, nn, (r * ln, 0.06, w), "Metal")


def _holes(mb, r, faces, n, z0, z1, size=(1.6, 2.4)):
    """Dark shell holes on the faces [(center 2D, normal 2D, tangent 2D,
    half width)]."""
    mb.style(kind=3)
    for _ in range(n):
        c, nrm, t, hw = faces[r.randrange(len(faces))]
        u = r.uniform(-hw * 0.7, hw * 0.7)
        z = r.uniform(z0, z1)
        w, h = size[0] * r.uniform(0.8, 1.3), size[1] * r.uniform(0.8, 1.3)
        p = Vector(c) + Vector(t) * u + Vector(nrm) * 0.06
        a, b = p - Vector(t) * (w / 2), p + Vector(t) * (w / 2)
        pts = [(a.x, a.y, z), (b.x, b.y, z), (b.x, b.y, z + h), (a.x, a.y, z + h)]
        nn = Vector((nrm[0], nrm[1], 0))
        if (Vector(pts[1]) - Vector(pts[0])).cross(Vector(pts[2]) - Vector(pts[0])).dot(nn) < 0:
            pts = list(reversed(pts))
        mb.face(mb.verts(pts), "Wood")


def _band(model, name, box, r, mat, kind, chunks, spire, round_shaft=False):
    """Debris band of a fallen masonry tower: the shaft broken into
    `chunks` low pieces lying along +Y from the foot end, slewed, tilted
    and half sunk into heaps of broken masonry, with loose rubble beside
    them, the spire (a lying pyramid, `spire` = its base half width, 0:
    none) near the far end. `round_shaft`: the pieces are drums (the
    chimney), else blocks."""
    mb = model.mb(f"{name}_Debris", parent=name)
    floor = model.mb(f"{name}_Floor", parent=name)
    y0, L, hw = -box.hl, box.length, box.hw
    core = min(hw * 0.4, 4.5)
    y = y0 + 4.0
    k = 0
    while k < chunks and y < box.hl - (14.0 if spire else 6.0):
        ln = r.uniform(4.0, 9.0) * (1.0 - 0.4 * k / chunks)
        a = r.uniform(-0.5, 0.5)
        roll = r.uniform(-0.25, 0.25)
        x = r.uniform(-hw * 0.25, hw * 0.25)
        d = Vector((math.sin(a), math.cos(a), r.uniform(-0.12, 0.12)))
        side = Vector((math.cos(a), -math.sin(a), roll))
        mb.style(kind=kind)
        if round_shaft:
            rad = core * r.uniform(0.55, 0.7) * (1.0 - 0.35 * k / chunks)
            c = Vector((x, y + ln / 2, rad * 0.55))
            mb.cylinder(c - d * (ln / 2), c + d * (ln / 2), rad, rad * 0.95, seg=10, mat=mat, smooth=False)
        else:
            c = Vector((x, y + ln / 2, core * 0.25))
            mb.oriented_box(c, d, side, (ln, core * r.uniform(1.0, 1.4), core * r.uniform(0.4, 0.65)), mat)
        y += ln + r.uniform(3.0, 9.0)
        k += 1
    n = max(14, int(L / 3))
    for k in range(n):
        t = (k + r.uniform(0, 1)) / n
        yy = y0 + t * L
        w = hw * (0.95 - 0.35 * t)
        mb.style(kind=kind if k % 3 else 0)
        mb.blob((r.uniform(-w * 0.7, w * 0.7), yy, 0.0), (r.uniform(2.0, 4.5), r.uniform(2.5, 5.0),
                                                          r.uniform(0.9, 2.2)),
                mat, seg=7, rings=3, rng=r, rough=0.3, flat_bottom=0.0, smooth=False)
    for k in range(n // 2):
        t = r.uniform(0, 1)
        mb.style(kind=kind)
        q = Vector((r.uniform(-hw * 0.8, hw * 0.8), y0 + t * L, r.uniform(0.3, 1.0)))
        a = r.uniform(0, math.pi)
        mb.oriented_box(q, (math.cos(a), math.sin(a), r.uniform(-0.3, 0.3)), (0, 0, 1),
                        (r.uniform(1.0, 2.4), r.uniform(0.6, 1.4), r.uniform(0.4, 0.8)), mat)
    if spire:
        mb.style(kind=1)
        m = (Matrix.Translation(Vector((r.uniform(-2, 2), box.hl - 9.0, spire * 0.7)))
             @ Matrix.Rotation(math.radians(r.uniform(-25, 25)), 4, "Z") @ Matrix.Rotation(math.radians(-80), 4, "X"))
        first = len(mb.bm.verts)
        _pyramid(mb, 0.0, 0.0, spire, -4.0, 9.0, "Roof")
        mb.bm.verts.ensure_lookup_table()
        for v in list(mb.bm.verts)[first:]:
            v.co = m @ v.co
    floor.style(kind=1)
    for k in range(8):
        yy = y0 + (k + 0.5) * L / 8
        x = (hw - 2.0) * (1 if k % 2 else -1) * r.uniform(0.5, 1.0)
        floor.blob((x, yy, 0.2), (2.5 + r.uniform(0, 2), 4.0 + r.uniform(0, 3), 0.8), "Ground", seg=6, rings=2, rng=r,
                   rough=0.3, smooth=False)
    for part in (f"{name}_Debris", f"{name}_Floor"):
        for v in model.parts[part]["mb"].bm.verts:
            v.co.x = max(-hw, min(hw, v.co.x))
            v.co.y = max(-box.hl, min(box.hl, v.co.y))
            v.co.z = max(0.0, min(box.height, v.co.z))


# -- clock tower --------------------------------------------------------------------


@env_part("clock_tower")
def clock_tower(model, name, p, box):
    """Neo-gothic clock tower: a square shaft of ashlar with corner
    buttresses and tall lancet windows in stages, a wider clock stage with a
    face on every side, a belfry, a gallery with corner pinnacles and a
    steep slate spire with a finial. Parameters: `seed`; `damage` (1: the
    spire and the top of the clock stage shot away, shell holes; 2: the
    lowest quarter stands); `debris` (the fallen band instead)."""
    r = rng(p.get("seed", 1))
    dmg = p.get("damage", 0)
    model.group(name)
    if p.get("debris", False):
        _band(model, name, box, r, "Stone", 1, 8, 5.5)
        return
    mb = model.mb(f"{name}_Walls", parent=name)
    rf = model.mb(f"{name}_Roof", parent=name)
    H = box.height
    S = min(box.hw, box.hl)  # 6 m: half the side over the buttresses
    core = S - 0.75
    shaft_top = H * 0.60  # 57.6 m
    clock_top = H * 0.73  # 70 m
    bell_top = H * 0.795  # 76.3 m
    first_w, first_r = len(mb.bm.faces), len(rf.bm.faces)
    mb.style(kind=1)
    mb.box((0, 0, 1.25), (2 * S, 2 * S, 2.5), "Stone")
    mb.box((0, 0, 2.5 + (shaft_top - 2.5) / 2), (2 * core, 2 * core, shaft_top - 2.5), "Stone")
    for sx in (-1, 1):
        for sy in (-1, 1):
            mb.box((sx * (S - 0.8), sy * (S - 0.8), clock_top / 2), (1.6, 1.6, clock_top), "Stone")
    faces = [((n[0] * core, n[1] * core), n, (-n[1], n[0]), core) for n in ((1, 0), (-1, 0), (0, 1), (0, -1))]
    # gothic panelling: thin ribs up the faces between the lancets
    for c, n, t, hw in faces:
        for u in (-hw * 0.74, -hw * 0.25, hw * 0.25, hw * 0.74):
            q = Vector(c) + Vector(n) * 0.09 + Vector(t) * u
            mb.style(kind=1)
            mb.box((q.x, q.y, (2.5 + shaft_top) / 2), (0.28 if n[0] == 0 else 0.18, 0.28 if n[0] else 0.18,
                                                         shaft_top - 2.5), "Stone")
    # string courses and pointed lancet windows, three per face and stage
    z = 2.5
    stage = 6.0
    while z + stage <= shaft_top + 0.1:
        mb.style(kind=1)
        mb.box((0, 0, z + stage - 0.2), (2 * core + 0.5, 2 * core + 0.5, 0.4), "Stone")
        for c, n, t, hw in faces:
            for u in (-hw * 0.5, 0.0, hw * 0.5):
                cc = Vector(c) + Vector(n) * 0.02 + Vector(t) * u
                za, zb = z + 0.9, z + stage - 1.6
                _glass(mb, cc, n, t, 1.2, za, zb)
                a, b = cc - Vector(t) * 0.6, cc + Vector(t) * 0.6
                tri = [(a.x, a.y, zb), (b.x, b.y, zb), (cc.x, cc.y, zb + 0.8)]
                f = mb.face(mb.verts(tri), "Glass")
                if f.normal.dot(Vector((n[0], n[1], 0))) < 0:
                    f.normal_flip()
        z += stage
    # clock stage
    mb.style(kind=1)
    mb.box((0, 0, shaft_top + 0.4), (2 * S, 2 * S, 0.8), "Stone")
    mb.box((0, 0, (shaft_top + clock_top) / 2), (2 * core + 0.6, 2 * core + 0.6, clock_top - shaft_top), "Stone")
    zc = (shaft_top + clock_top) / 2 + 0.4
    for c, n, t, hw in faces:
        _dial(mb, (n[0] * (core + 0.31), n[1] * (core + 0.31), zc), n, 3.3)
    mb.style(kind=1)
    mb.box((0, 0, clock_top + 0.3), (2 * S, 2 * S, 0.6), "Stone")
    # belfry with louvred openings
    mb.box((0, 0, (clock_top + bell_top) / 2), (2 * core, 2 * core, bell_top - clock_top), "Stone")
    mb.style(kind=2)
    for c, n, t, hw in faces:
        for u in (-hw * 0.5, 0.0, hw * 0.5):
            a = Vector(c) + Vector(n) * 0.03 + Vector(t) * (u - 0.8)
            b = Vector(c) + Vector(n) * 0.03 + Vector(t) * (u + 0.8)
            pts = [(a.x, a.y, clock_top + 1.0), (b.x, b.y, clock_top + 1.0), (b.x, b.y, bell_top - 0.8),
                   (a.x, a.y, bell_top - 0.8)]
            nn = Vector((n[0], n[1], 0))
            if (Vector(pts[1]) - Vector(pts[0])).cross(Vector(pts[2]) - Vector(pts[0])).dot(nn) < 0:
                pts = list(reversed(pts))
            mb.face(mb.verts(pts), "Wood")
    # gallery, corner pinnacles, spire and finial
    mb.style(kind=1)
    mb.box((0, 0, bell_top + 0.35), (2 * S, 2 * S, 0.7), "Stone")
    for sx in (-1, 1):
        for sy in (-1, 1):
            mb.box((sx * (S - 0.7), sy * (S - 0.7), bell_top + 2.2), (1.2, 1.2, 3.0), "Stone")
            _pyramid(mb, sx * (S - 0.7), sy * (S - 0.7), 0.7, bell_top + 3.7, bell_top + 9.0, "Stone")
    finial = H - 3.2
    rf.style(kind=1)
    _pyramid(rf, 0, 0, core - 0.4, bell_top + 0.7, finial + 0.6, "Roof")
    # lucarnes on the spire, one per side
    for c, n, t, hw in faces:
        q = Vector(n) * (core - 2.6)
        mb.style(kind=1)
        mb.box((q.x, q.y, bell_top + 4.0), (2.2 if n[0] else 1.8, 1.8 if n[0] else 2.2, 3.2), "Stone")
        rf.style(kind=1)
        _pyramid(rf, q.x, q.y, 1.2, bell_top + 5.6, bell_top + 7.6, "Roof")
    mb.style(kind=3)
    mb.cylinder((0, 0, finial), (0, 0, H), 0.25, 0.05, seg=6, mat="Metal")
    mb.box((0, 0, finial + 0.8), (0.9, 0.9, 0.9), "Metal")
    if dmg == 0:
        return
    deb = model.mb(f"{name}_Debris", parent=name)
    if dmg == 1:
        zcut = clock_top - r.uniform(2.0, 5.0)
        _cut(mb, first_w, zcut, (0.18, -0.1))
        _cut(rf, first_r, zcut, (0.18, -0.1))
        _holes(mb, r, faces, 7, 8.0, shaft_top - 4.0)
        for k in range(5):
            _rubble(deb, r, r.uniform(-S, S) + S * 1.4, r.uniform(-S, S), 3.0, 3.0, 2.2, n=1)
    else:
        zcut = H * 0.25
        _cut(mb, first_w, zcut, (0.12, 0.08))
        _cut(rf, first_r, zcut, (0.12, 0.08))
        _holes(mb, r, faces, 4, 5.0, zcut - 4.0)
        for k in range(6):
            a = 2 * math.pi * k / 6
            _rubble(deb, r, math.cos(a) * S * 1.2, math.sin(a) * S * 1.2, 3.0, 3.0, 3.0, n=1)


# -- tall chimney ---------------------------------------------------------------------


@env_part("chimney_tall")
def chimney_tall(model, name, p, box):
    """Power station chimney of the 1930s: a square brick base with a
    cornice, a round tapering brick shaft with bands and a corbelled crown,
    blackened at the top. Parameters: `seed`; `damage` (1: the top third
    shot off, holes; 2: the lowest quarter stands); `debris`."""
    r = rng(p.get("seed", 1))
    dmg = p.get("damage", 0)
    model.group(name)
    if p.get("debris", False):
        _band(model, name, box, r, "Stone", 3, 9, 0.0, round_shaft=True)
        return
    mb = model.mb(f"{name}_Walls", parent=name)
    H = box.height
    S = min(box.hw, box.hl)
    base_top = 9.0
    r0, r1 = S * 0.78, S * 0.47
    first = len(mb.bm.faces)
    mb.style(kind=3)
    mb.box((0, 0, 0.6), (2 * S, 2 * S, 1.2), "Stone")
    mb.box((0, 0, base_top / 2), (2 * S - 0.8, 2 * S - 0.8, base_top), "Stone")
    mb.style(kind=1)
    mb.box((0, 0, base_top + 0.3), (2 * S - 0.2, 2 * S - 0.2, 0.6), "Stone")
    mb.style(kind=3)
    crown = H - 3.5

    def rad(z):
        return r0 + (r1 - r0) * (z - base_top) / (crown - base_top)

    mb.cylinder((0, 0, base_top + 0.6), (0, 0, crown), rad(base_top + 0.6), r1, seg=20, mat="Stone", cap0=False,
                cap1=False, smooth=True)
    for zb in range(int(base_top) + 12, int(crown) - 4, 14):
        mb.style(kind=3)
        mb.cylinder((0, 0, zb), (0, 0, zb + 0.55), rad(zb) + 0.14, rad(zb + 0.55) + 0.14, seg=20, mat="Metal",
                    smooth=True)
    # Prompt 258: dark soot-blackened upper collar leading into the corbelled crown.
    soot_z = crown - min(8.5, (crown - base_top) * 0.14)
    mb.style(kind=3)
    mb.cylinder((0, 0, soot_z), (0, 0, crown), rad(soot_z) + 0.05, r1 + 0.05, seg=20, mat="Metal",
                cap0=False, cap1=False, smooth=True)
    mb.style(kind=3)
    mb.cylinder((0, 0, crown), (0, 0, crown + 1.2), r1, r1 + 0.5, seg=20, mat="Stone", cap0=False, cap1=False)
    mb.cylinder((0, 0, crown + 1.2), (0, 0, H), r1 + 0.5, r1 + 0.45, seg=20, mat="Stone", cap0=False, cap1=False)
    # the soot-black inside and the rim
    mb.style(kind=3)
    mb.cylinder((0, 0, H - 2.0), (0, 0, H - 0.02), r1 + 0.1, r1 + 0.1, seg=20, mat="Wood", cap0=True, cap1=False)
    mb.cylinder((0, 0, H - 0.35), (0, 0, H), r1 + 0.62, r1 + 0.62, seg=20, mat="Metal", cap0=False, cap1=True)
    # a door in the base
    mb.style(kind=2)
    mb.box((S - 0.38, 0, 1.2 + 1.6), (0.06, 2.4, 3.2), "Wood")
    if dmg == 0:
        return
    deb = model.mb(f"{name}_Debris", parent=name)
    faces = [((n[0] * (S - 0.4), n[1] * (S - 0.4)), n, (-n[1], n[0]), S - 0.8)
             for n in ((1, 0), (-1, 0), (0, 1), (0, -1))]
    rings = [((math.cos(a) * r0, math.sin(a) * r0), (math.cos(a), math.sin(a)), (-math.sin(a), math.cos(a)), 0.3)
             for a in (0.3, 1.9, 3.4, 4.8)]
    if dmg == 1:
        zcut = H * r.uniform(0.62, 0.7)
        _cut(mb, first, zcut, (-0.15, 0.22))
        _holes(mb, r, rings, 5, base_top + 6, base_top + 26, size=(1.4, 1.8))
        for k in range(5):
            a = 2 * math.pi * k / 5
            _rubble(deb, r, math.cos(a) * S * 0.55, math.sin(a) * S * 0.55, 2.2, 2.2, 1.8, n=1, mat="Stone")
    else:
        zcut = H * 0.25
        _cut(mb, first, zcut, (0.2, 0.1))
        _holes(mb, r, faces, 3, 2.0, base_top - 2.5, size=(1.6, 2.0))
        for k in range(7):
            a = 2 * math.pi * k / 7
            _rubble(deb, r, math.cos(a) * S * 0.58, math.sin(a) * S * 0.58, 2.2, 2.2, 2.4, n=1, mat="Stone")


# -- big wheel ---------------------------------------------------------------------------

WHEEL_WAGONS = 30


def _wheel_geometry(mb, A, R, half_x, r, bend=0.0, gaps=()):
    """Rims (an outer and an inner ring on each side), cross members,
    the hub and see-through spoke webs; `bend` displaces the rim of a
    damaged wheel, `gaps` are segment indices that are torn away."""
    n = WHEEL_WAGONS
    rin = R - 2.2

    def pt(x, rr, k):
        a = 2 * math.pi * k / n - math.pi / 2
        dz = bend * math.sin(2 * math.pi * k / n * 2.0 + 0.7) if bend else 0.0
        dx = bend * 0.5 * math.cos(2 * math.pi * k / n * 3.0) if bend else 0.0
        return Vector((x + dx, math.cos(a) * (rr + dz), A + math.sin(a) * (rr + dz)))

    for k in range(n):
        if k in gaps:
            continue
        for x in (-half_x, half_x):
            mb.style(kind=3)
            _beam(mb, pt(x, R - 0.4, k), pt(x, R - 0.4, k + 1), 0.7, "Metal", up=Vector((1, 0, 0)))
            _beam(mb, pt(x, rin, k), pt(x, rin, k + 1), 0.5, "Metal", up=Vector((1, 0, 0)))
            # the rim girder between the two rings and the spoke web to the hub
            _lattice(mb, [pt(x, rin, k), pt(x, rin, k + 1), pt(x, R - 0.4, k + 1), pt(x, R - 0.4, k)], 2, 1, kind=0)
            hub_a = Vector((x * 0.6, 0.0, A)) + (pt(x, rin, k) - Vector((x, 0, A))) * (1.8 / rin)
            hub_b = Vector((x * 0.6, 0.0, A)) + (pt(x, rin, k + 1) - Vector((x, 0, A))) * (1.8 / rin)
            _lattice(mb, [hub_a, hub_b, pt(x, rin, k + 1), pt(x, rin, k)], 1, 9, kind=0)
        if k % 2 == 0:
            mb.style(kind=3)
            _beam(mb, pt(-half_x, R - 0.4, k), pt(half_x, R - 0.4, k), 0.35, "Metal")
    mb.style(kind=0)
    mb.cylinder((-half_x - 0.6, 0, A), (half_x + 0.6, 0, A), 0.7, seg=10, mat="Metal")
    for x in (-half_x * 0.6, half_x * 0.6):
        mb.cylinder((x - 0.4, 0, A), (x + 0.4, 0, A), 2.0, seg=12, mat="Metal")


def _wagon(mb, c, r=None, tilt=0.0):
    """A wagon like a small railway carriage, long along X, hanging with
    its roof 1.2 m under `c`; `tilt` (radians) for fallen ones."""
    c = Vector(c)
    m = Matrix.Translation(c) @ Matrix.Rotation(tilt, 4, "Y")
    first = len(mb.bm.verts)
    mb.style(kind=1)
    mb.box((0, 0, -2.4), (5.2, 2.4, 2.4), "Paint")
    mb.style(kind=3)
    mb.box((0, 0, -1.0), (5.6, 2.8, 0.4), "Metal")
    mb.box((0, 0, -0.4), (0.25, 0.25, 0.8), "Metal")
    mb.style(kind=0)
    for s in (-1, 1):
        for xx in (-1.3, 1.3):
            pts = [(xx - 0.9, s * 1.21, -2.8), (xx + 0.9, s * 1.21, -2.8), (xx + 0.9, s * 1.21, -1.6),
                   (xx - 0.9, s * 1.21, -1.6)]
            if s < 0:
                pts = list(reversed(pts))
            mb.quad_uv(pts, [(SASH + 0.001, 0.0), (SASH + 0.999, 0.0), (SASH + 0.999, 1.0), (SASH + 0.001, 1.0)],
                       "Glass", smooth=False)
    mb.bm.verts.ensure_lookup_table()
    for v in list(mb.bm.verts)[first:]:
        v.co = m @ v.co


def _wheel_frame(mb, A, half_x, foot_x, foot_y, r, broken=()):
    """Two A-frames (one at each side of the wheel), braced, on concrete
    pads, a boarding platform under the wheel. `broken`: leg ends (sx, sy)
    that are bent and torn."""
    for sx in (-1, 1):
        top = Vector((sx * (half_x + 1.0), 0.0, A))
        for sy in (-1, 1):
            foot = Vector((sx * foot_x, sy * foot_y, 0.0))
            mb.style(kind=1)
            mb.box((foot.x, foot.y, 0.5), (3.0, 3.0, 1.0), "Stone")
            mb.style(kind=0)
            end = top
            if (sx, sy) in broken:
                end = foot + (top - foot) * r.uniform(0.35, 0.55) + Vector((sx * 2.0, sy * 1.5, 0))
            _beam(mb, foot + Vector((0, 0, 1.0)), end, 1.3, "Metal")
            # braces between the legs of one frame
        for zf in (0.25, 0.5, 0.72):
            a = Vector((sx * foot_x, -foot_y, 0.0)) + (top - Vector((sx * foot_x, -foot_y, 0.0))) * zf
            b = Vector((sx * foot_x, foot_y, 0.0)) + (top - Vector((sx * foot_x, foot_y, 0.0))) * zf
            if any(bs == sx for bs, _ in broken) and zf > 0.3:
                continue
            mb.style(kind=0)
            _beam(mb, a, b, 0.6, "Metal")
        if not any(bs == sx for bs, _ in broken):
            lo_a = Vector((sx * foot_x, -foot_y, 1.0)) + (top - Vector((sx * foot_x, -foot_y, 1.0))) * 0.25
            hi_b = Vector((sx * foot_x, foot_y, 1.0)) + (top - Vector((sx * foot_x, foot_y, 1.0))) * 0.72
            _beam(mb, lo_a, hi_b, 0.45, "Metal")
    # boarding platform with steps
    mb.style(kind=1)
    mb.box((0, 0, 0.3), (7.5, 9.0, 0.6), "Stone")
    mb.box((0, 0, 0.7), (7.0, 4.0, 0.2), "Wood")


@env_part("big_wheel")
def big_wheel(model, name, p, box):
    """Big wheel of about 1900: an iron spoke wheel with a deep rim girder
    and 30 wagons like small railway carriages hanging between its two
    rims, on two braced A-frames. Parameters: `seed`; `damage` (1: rim
    bent, wagons missing, two lying on the ground; 2: the wheel fallen off
    its frames and lying tipped beside them)."""
    r = rng(p.get("seed", 1))
    dmg = p.get("damage", 0)
    model.group(name)
    H = box.height
    R = p.get("radius", 30.5)  # outer rim radius (the wheel 61 m across)
    A = H - R + 0.05  # axle height: the rim beam reaches the box height
    half_x = 3.2
    foot_x, foot_y = box.hw - 1.5, 16.5
    frame = model.mb(f"{name}_Frame", parent=name)
    if dmg == 0:
        _wheel_frame(frame, A, half_x, foot_x, foot_y, r)
        wheel = model.mb(f"{name}_Wheel", parent=name, pivot=(0.0, 0.0, A))
        _wheel_geometry(wheel, A, R, half_x, r)
        wagons = model.mb(f"{name}_Wagons", parent=name)
        for k in range(WHEEL_WAGONS):
            a = 2 * math.pi * k / WHEEL_WAGONS - math.pi / 2
            _wagon(wagons, (0.0, math.cos(a) * (R - 0.4), A + math.sin(a) * (R - 0.4)))
        one = model.mb(f"{name}_Wagon", parent=name)
        _wagon(one, (0.0, 0.0, A - (R - 0.4)))
        model.part_props[f"{name}_Wheel"] = {"wheel_axle_m": A, "wheel_radius_m": R - 0.4,
                                              "wheel_wagons": WHEEL_WAGONS}
        return
    deb = model.mb(f"{name}_Debris", parent=name)
    if dmg == 1:
        _wheel_frame(frame, A, half_x, foot_x, foot_y, r)
        wheel = model.mb(f"{name}_Wheel", parent=name)
        _wheel_geometry(wheel, A, R, half_x, r, bend=0.9, gaps=(4, 5, 17))
        gone = set(r.sample(range(WHEEL_WAGONS), 9)) | {4, 5, 6, 17}
        for k in range(WHEEL_WAGONS):
            if k in gone:
                continue
            a = 2 * math.pi * k / WHEEL_WAGONS - math.pi / 2
            _wagon(wheel, (0.0, math.cos(a) * (R - 0.4), A + math.sin(a) * (R - 0.4)), tilt=r.uniform(-0.25, 0.25))
        for y in (-9.0, 12.0):
            _wagon(deb, (r.uniform(-6, 6) + 7.0, y, 3.4), tilt=r.uniform(1.2, 1.6))
        _rubble(deb, r, 6.0, 0.0, 4.0, 10.0, 1.2, n=4, mat="Ground")
        return
    # Ruin: the frames torn, the wheel lying tipped towards +X
    _wheel_frame(frame, A, half_x, foot_x, foot_y, r, broken=((1, -1), (1, 1), (-1, 1)))
    wheel = model.mb(f"{name}_Wheel", parent=name)
    gaps = tuple(range(9, 16))
    _wheel_geometry(wheel, A, R, half_x, r, bend=2.2, gaps=gaps)
    for k in range(WHEEL_WAGONS):
        if k in gaps or r.random() < 0.3:
            continue
        a = 2 * math.pi * k / WHEEL_WAGONS - math.pi / 2
        _wagon(wheel, (0.0, math.cos(a) * (R - 0.4), A + math.sin(a) * (R - 0.4)), tilt=r.uniform(-0.5, 0.5))
    pivot = Vector((foot_x + 1.5, 0.0, 0.0))
    lay = (Matrix.Translation(pivot) @ Matrix.Rotation(math.radians(74.0), 4, "Y")
           @ Matrix.Translation(Vector((0.0, 0.0, -(A - R) + 0.5))))
    for v in wheel.bm.verts:
        v.co = lay @ v.co
        v.co.z = max(0.0, v.co.z)
    _rubble(deb, r, 0.0, 0.0, 6.0, 12.0, 1.5, n=5, mat="Ground")


# -- train shed bay ------------------------------------------------------------------


@env_part("station_shed")
def station_shed(model, name, p, box):
    """One bay of a large train shed: brick side walls with arched windows
    and pilasters under a segmental barrel roof of iron ribs, glazed in the
    middle (see-through `Lattice`) and slated near the eaves; three low
    platforms. Open at both ends: bays stand end to end. Parameters:
    `seed`; `damage` (1: panes and part of a rib gone, glass and iron on
    the platforms; 2: wall stumps, fallen ribs); `ribs` (per bay, default
    5); `wall_h` (default 12 m)."""
    r = rng(p.get("seed", 1))
    dmg = p.get("damage", 0)
    model.group(name)
    hw, hl, H = box.hw, box.hl, box.height
    wall_h = p.get("wall_h", 12.0)
    ribs = p.get("ribs", 5)
    t = 1.4
    xo = hw - 0.5  # outer face of the walls (pilasters stand out to hw)
    xi = xo - t  # inner face of the walls
    rise = H - wall_h
    Rv = (xi * xi + rise * rise) / (2 * rise)
    zc = H - Rv
    a0 = math.asin(xi / Rv)
    segs = 16

    def arc(k, off=0.0):
        a = -a0 + 2 * a0 * k / segs
        return Vector((math.sin(a) * (Rv + off), 0.0, zc + math.cos(a) * (Rv + off)))

    walls = model.mb(f"{name}_Walls", parent=name)
    roof = model.mb(f"{name}_Roof", parent=name)
    floor = model.mb(f"{name}_Floor", parent=name)
    deb = model.mb(f"{name}_Debris", parent=name) if dmg else None
    bays = ribs
    step = box.length / bays
    # side walls with pilasters and arched windows
    first_w = len(walls.bm.faces)
    for sx in (-1, 1):
        x = sx * (xo - t / 2)
        walls.style(kind=3)
        walls.box((x, 0, wall_h / 2), (t, box.length, wall_h), "Stone")
        walls.style(kind=1)
        walls.box((x, 0, wall_h - 0.3), (t + 0.5, box.length, 0.6), "Stone")
        walls.box((x, 0, 0.5), (t + 0.3, box.length, 1.0), "Stone")
        for k in range(bays):
            yc = -hl + step * (k + 0.5)
            walls.style(kind=3)
            walls.box((x + sx * 0.25, -hl + step * k + 0.6, wall_h / 2), (t + 0.5, 1.2, wall_h - 0.4), "Stone")
            for side in (1, -1):
                _glass(walls, (x + side * (t / 2 + 0.02), yc), (side, 0), (0, 1), 3.4, 2.2, wall_h - 3.0)
                walls.style(kind=1)
                c = Vector((x + side * (t / 2 + 0.05), yc))
                walls.box((c.x, c.y, wall_h - 2.75), (0.1, 4.0, 0.5), "Stone")
    # platforms
    floor.style(kind=1)
    for xp in (-hw * 0.55, 0.0, hw * 0.55):
        floor.box((xp, 0, 0.3), (7.0, box.length, 0.6), "Stone")
        floor.style(kind=0)
        floor.box((xp, 0, 0.62), (6.6, box.length, 0.04), "Stone")
        floor.style(kind=1)
    # ribs and roof
    rib_ys = [-hl + step * (k + 0.5) for k in range(bays)]
    gone = set()
    broken = None
    if dmg == 1:
        gone = {(k, j) for k in range(segs) for j in range(bays) if 3 <= k < segs - 3 and r.random() < 0.38}
        broken = r.randrange(1, bays - 1)
    first_r = len(roof.bm.faces)
    for j, y in enumerate(rib_ys if dmg < 2 else []):
        for k in range(segs):
            if broken == j and 6 <= k < 11:
                continue
            a, b = arc(k, -0.6), arc(k + 1, -0.6)
            roof.style(kind=3)
            _beam(roof, (a.x, y, a.z), (b.x, y, b.z), 0.55, "Metal", up=Vector((0, 1, 0)))
            ia, ib = arc(k, -2.0), arc(k + 1, -2.0)
            if k % 2 == 0:
                _beam(roof, (ia.x, y, ia.z), (a.x, y, a.z), 0.3, "Metal")
            _beam(roof, (ia.x, y, ia.z), (ib.x, y, ib.z), 0.3, "Metal", up=Vector((0, 1, 0)))
        roof.style(kind=1)
        roof.box((-(xo - t / 2), y, wall_h + 0.5), (t + 0.4, 1.2, 1.0), "Stone")
        roof.box((xo - t / 2, y, wall_h + 0.5), (t + 0.4, 1.2, 1.0), "Stone")
        if broken == j:
            # the broken rib hangs from its stumps
            a, b = arc(6, -0.6), arc(11, -0.6)
            _beam(roof, (a.x, y, a.z), (a.x + 3.0, y + 1.5, a.z - 7.0), 0.55, "Metal")
            _beam(roof, (b.x, y, b.z), (b.x - 2.0, y - 1.0, b.z - 10.0), 0.55, "Metal")
    edges = [-hl] + [(rib_ys[i] + rib_ys[i + 1]) / 2 for i in range(bays - 1)] + [hl]
    for k in range(segs if dmg < 2 else 0):
        a, b = arc(k), arc(k + 1)
        glazed = 2 <= k < segs - 2
        for j in range(bays):
            y0, y1 = edges[j], edges[j + 1]
            if (k, j) in gone or (broken == j and 6 <= k < 11):
                continue
            pts = [(a.x, y0, a.z), (a.x, y1, a.z), (b.x, y1, b.z), (b.x, y0, b.z)]
            if glazed:
                ln = (b - a).length
                _lattice(roof, pts[::-1] if a.x > 0 else pts, (y1 - y0) / 4.0, ln / 4.0, kind=2)
            else:
                roof.style(kind=1)
                f = roof.face(roof.verts(pts), "Roof")
                if f.normal.z < 0:
                    f.normal_flip()
    # the ridge: a narrow solid strip with a vent
    c0, c1 = arc(segs // 2 - 0.25), arc(segs // 2 + 0.25)
    roof.style(kind=3)
    if dmg < 2:
        roof.box((0, 0, H - 0.1), (abs(c1.x - c0.x) + 0.6, box.length, 0.25), "Metal")
    if dmg == 1:
        for k in range(10):
            xp = r.choice((-hw * 0.55, 0.0, hw * 0.55))
            _rubble(deb, r, xp + r.uniform(-2, 2), r.uniform(-hl + 3, hl - 3), 2.5, 3.0, 1.0, n=1, mat="Stone")
        for k in range(5):
            y = r.uniform(-hl + 4, hl - 4)
            xx = r.uniform(-hw * 0.6, hw * 0.6)
            ang = r.uniform(0, math.pi)
            d = Vector((math.cos(ang), math.sin(ang), 0)) * 3.0
            _lattice(deb, [(xx - d.x, y - d.y, 0.7), (xx + d.x, y + d.y, 0.7), (xx + d.x, y + d.y, 2.5),
                           (xx - d.x, y - d.y, 1.2)], 3, 2, kind=2)
    elif dmg >= 2:
        _cut(walls, first_w, wall_h * 0.45, (0.0, 0.08))
        # a rib stump standing at each wall, the rest lying across the platforms
        for j, y in enumerate(rib_ys):
            roof.style(kind=3)
            for k in (0, 1, segs - 2, segs - 1):
                if r.random() < 0.4:
                    continue
                a, b = arc(k, -0.6), arc(k + 1, -0.6)
                _beam(roof, (a.x, y, a.z), (b.x, y, b.z), 0.55, "Metal", up=Vector((0, 1, 0)))
            prev = Vector((-hw + 4.0, y + r.uniform(-2, 2), 0.8))
            for k in range(5):
                nxt = Vector((-hw + 4.0 + (2 * hw - 8.0) * (k + 1) / 5, y + r.uniform(-3, 3), r.uniform(0.6, 3.5)))
                _beam(roof, prev, nxt, 0.55, "Metal")
                prev = nxt
        for k in range(16):
            _rubble(deb, r, r.uniform(-hw + 3, hw - 3), r.uniform(-hl + 2, hl - 2), 3.0, 3.0, 1.6, n=1,
                    mat="Stone")
        for sx in (-1, 1):
            for k in range(4):
                _rubble(deb, r, sx * (hw - 3.5), -hl + (k + 0.5) * box.length / 4, 2.5, 4.0, 2.5, n=1, mat="Stone")
    _ = first_r


# -- iron railing ---------------------------------------------------------------------


@env_part("railing_iron")
def railing_iron(model, name, p, box):
    """Iron railing of a forecourt on a stone plinth (`piece = "segment"`,
    see-through bars, a top rail with finials) or a stone gate pier with a
    cap and a ball (`piece = "pier"`). Parameters: `seed`; `damage`
    (segments: bent and partly torn down)."""
    r = rng(p.get("seed", 1))
    mb = model.mb(name)
    hw, hl, H = box.hw, box.hl, box.height
    if p.get("piece", "segment") == "pier":
        mb.style(kind=1)
        mb.box((0, 0, 0.25), (2 * hw, 2 * hl, 0.5), "Stone")
        mb.box((0, 0, (H - 0.9) / 2 + 0.25), (2 * hw - 0.2, 2 * hl - 0.2, H - 1.4), "Stone")
        mb.box((0, 0, H - 0.95), (2 * hw, 2 * hl, 0.25), "Stone")
        mb.blob((0, 0, H - 0.4), (0.38, 0.38, 0.4), "Stone", seg=8, rings=5, rng=r, rough=0.0)
        return
    plinth = 0.6
    mb.style(kind=1)
    mb.box((0, 0, plinth / 2), (2 * hw, 2 * hl, plinth), "Stone")
    mb.box((0, 0, plinth + 0.04), (2 * hw + 0.08, 2 * hl, 0.08), "Stone")
    top = H - 0.25
    pts = [(0.0, -hl, plinth), (0.0, hl, plinth), (0.0, hl, top), (0.0, -hl, top)]
    _lattice(mb, pts, 2 * hl / 0.9, 1.0, kind=1)
    mb.style(kind=3)
    mb.box((0, 0, top), (0.1, 2 * hl, 0.12), "Metal")
    for k in range(int(2 * hl / 1.5)):
        y = -hl + 0.75 + 1.5 * k
        _pyramid(mb, 0.0, y, 0.07, top, H, "Metal")
