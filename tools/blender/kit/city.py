"""City houses (prompt 134): the building family of a European city of the
19th century (perimeter blocks of tenements), built by the generator
`city_house`.

Why a new generator: `blocks.apartment_block` builds axis-aligned boxes; a
perimeter block also needs houses with a chamfered corner, wedge houses for
acute street corners and curved palace wings. `city_house` builds every
house from a plan polygon (counter-clockwise, in meters, length along Y and
the street side +X like every building), and every edge of the plan is a
facade with a role:

- `street`: the rich front: shop zone or an entrance on the ground floor,
  string course, continuous balconies (`balconies`, storey indices), a
  cornice under the roof;
- `court`: the plain back to the courtyard (windows only);
- `front`: the concave front of a palace wing with a colonnade of square
  pillars (`colonnade`);
- `party`: a blind fire wall where the neighbour stands; mansard and hip
  roofs end in a gable there, with a row of chimney stacks on it.

Plans (`plan`): `rect` (a straight piece; party walls at +-Y), `corner`
(a corner house: streets on +X and +Y joined by a chamfer of `chamfer`
m, party walls at -X and -Y), `wedge` (the tip of an acute block corner of
`angle` degrees between two streets, `depth` m deep, the tip cut `tip` m
wide; party walls perpendicular to the streets), `arc` (a curved wing:
`radius` of its middle line, `depth`, `chord` of its back; the
concave side +X carries the colonnade), `square` (all four sides `street`:
pavilions, quad corners). The plan is moved so that the bounds of the
intact house sit on the origin; damaged variants use the same plan.

Roofs (`roof`): `mansard` (a steep lower slope of `mansard` = [inset,
height] with dormers `dormers` per window bay, a low slate deck above),
`hip` (`pitch` degrees; gables at party walls, a pyramid on a square) and
`flat` (a slab behind a parapet of `parapet` m).

Windows, stains and shell holes as in `blocks.py`: one sash quad per window
(Glass UV 102, shop fronts UV 103), stain cards on plaster walls (UV
100 / 101). Balcony railings are a dark iron band (one quad), not bars.

Damage (`damage` 1 / 2): `Damaged` bites a hole into the top storeys of a
street front around a point of it (the walls step down towards it, roof
and slabs above are gone, the exposed floor, two partitions and rubble show
the inside), burns out and blasts windows and punches shell holes; `Ruin`
keeps one to two storeys of jagged walls, slab remnants, partition stumps,
rubble heaps inside and rubble cones in front of the street fronts.
"""

import math

from mathutils import Vector

from .buildings import House, Opening
from .env import env_part, rng

STREAK, SOOT, SASH, SHOP = 100.0, 101.0, 102.0, 103.0
RICH = ("street", "front")


# -- plan geometry -------------------------------------------------------------


def _line_hit(p, d, q, e):
    """Intersection of the lines p + s d and q + t e (2D), None if parallel."""
    den = d.x * e.y - d.y * e.x
    if abs(den) < 1e-9:
        return None
    s = ((q.x - p.x) * e.y - (q.y - p.y) * e.x) / den
    return p + d * s


def offset_poly(pts, offs):
    """Polygon with edge i moved inwards by offs[i] (counter-clockwise
    input). Vertex i lies between edge i-1 and edge i."""
    n = len(pts)
    lines = []
    for i in range(n):
        a, b = pts[i], pts[(i + 1) % n]
        t = (b - a).normalized()
        inward = Vector((-t.y, t.x))
        lines.append((a + inward * offs[i], t))
    out = []
    for i in range(n):
        p0, d0 = lines[i - 1]
        p1, d1 = lines[i]
        h = _line_hit(p0, d0, p1, d1)
        out.append(h if h is not None else p1.copy())
    return out


def clip_poly(subject, clip):
    """Sutherland-Hodgman: subject polygon clipped by a convex polygon
    (both counter-clockwise lists of 2D vectors)."""
    out = list(subject)
    n = len(clip)
    for i in range(n):
        a, b = clip[i], clip[(i + 1) % n]
        e = b - a

        def inside(p):
            return e.x * (p.y - a.y) - e.y * (p.x - a.x) >= -1e-9

        def hit(p, q):
            d = q - p
            den = e.x * d.y - e.y * d.x
            if abs(den) < 1e-12:
                return p.copy()
            s = (e.x * (a.y - p.y) - e.y * (a.x - p.x)) / den
            return p + d * s

        src, out = out, []
        if not src:
            break
        for k in range(len(src)):
            p, q = src[k - 1], src[k]
            if inside(q):
                if not inside(p):
                    out.append(hit(p, q))
                out.append(q)
            elif inside(p):
                out.append(hit(p, q))
    return out


def area(poly):
    s = 0.0
    for i in range(len(poly)):
        a, b = poly[i], poly[(i + 1) % len(poly)]
        s += a.x * b.y - b.x * a.y
    return s / 2


def centroid(poly):
    return sum(poly, Vector((0.0, 0.0))) / max(1, len(poly))


def inside_poly(p, poly):
    c = False
    n = len(poly)
    for i in range(n):
        a, b = poly[i], poly[(i + 1) % n]
        if (a.y > p.y) != (b.y > p.y):
            x = a.x + (p.y - a.y) * (b.x - a.x) / (b.y - a.y)
            if p.x < x:
                c = not c
    return c


def dedupe(pts, eps=1e-4):
    out = []
    for p in pts:
        if not out or (p - out[-1]).length > eps:
            out.append(p)
    while len(out) > 1 and (out[0] - out[-1]).length <= eps:
        out.pop()
    return out


def circle_poly(c, r, n=14):
    return [c + Vector((math.cos(2 * math.pi * k / n), math.sin(2 * math.pi * k / n))) * r for k in range(n)]


def cells(poly, cell):
    """A convex polygon cut into cells of about `cell` m (convex pieces)."""
    xs = [p.x for p in poly]
    ys = [p.y for p in poly]
    nx = max(1, round((max(xs) - min(xs)) / cell))
    ny = max(1, round((max(ys) - min(ys)) / cell))
    x0, y0 = min(xs), min(ys)
    dx, dy = (max(xs) - x0) / nx, (max(ys) - y0) / ny
    out = []
    for i in range(nx):
        for j in range(ny):
            sq = [Vector((x0 + i * dx, y0 + j * dy)), Vector((x0 + (i + 1) * dx, y0 + j * dy)),
                  Vector((x0 + (i + 1) * dx, y0 + (j + 1) * dy)), Vector((x0 + i * dx, y0 + (j + 1) * dy))]
            piece = dedupe(clip_poly(poly, sq) if area(poly) > 0 else [])
            if len(piece) >= 3 and abs(area(piece)) > 0.05:
                out.append(piece)
    return out


class Edge:
    """One facade: from a to b (2D), outward normal n; points in its frame
    are a + t u + n w at height z (w = 0 is the outer wall face)."""

    def __init__(self, i, a, b, role):
        self.i = i
        self.a, self.b = a.copy(), b.copy()
        d = b - a
        self.len = d.length
        self.t = d / self.len
        self.n = Vector((self.t.y, -self.t.x))
        self.role = role
        self.trim0 = 0.0  # inner face shortened at a / b (wall thickness at the corners)
        self.trim1 = 0.0

    def p(self, w, u, z):
        q = self.a + self.t * u + self.n * w
        return (q.x, q.y, z)

    def p2(self, w, u):
        return self.a + self.t * u + self.n * w

    def u_of(self, q):
        return (q - self.a).dot(self.t)

    def n3(self, s=1.0):
        return (self.n.x * s, self.n.y * s, 0.0)

    def t3(self, s=1.0):
        return (self.t.x * s, self.t.y * s, 0.0)


class Top:
    """Broken top of a wall: piecewise constant segments (u0, u1, z)."""

    def __init__(self, segs, full):
        self.segs = segs
        self.full = full
        self.cuts = sorted({v for a, b, _z in segs for v in (a, b)})

    def __call__(self, u):
        for a, b, z in self.segs:
            if a - 1e-6 <= u <= b + 1e-6:
                return z
        return self.full

    def low(self, u0, u1):
        zs = [self(u0), self(u1), self((u0 + u1) / 2)]
        zs += [z for a, b, z in self.segs if b > u0 and a < u1]
        return min(zs)


# -- the house -------------------------------------------------------------------


class CityHouse(House):
    def __init__(self, model, name, p, box):
        wall = p.get("wall", "Stone")
        super().__init__(model, name, p, box, wall, p.get("wall_kind", 1))
        self.p = p
        self.d = rng(p.get("seed", 1) * 37 + 11)  # design: the same for every damage level
        self.H = box.height
        self.plinth = p.get("plinth", 0.2)
        self.storey_hs = list(p.get("storey_hs", [4.4, 3.4, 3.1, 3.0, 2.9, 2.8]))
        self.storeys = len(self.storey_hs)
        self.t = p.get("wall_t", 0.45)
        self.win = p.get("window", [1.2, 2.2])
        self.win_court = p.get("window_court", [1.0, 1.7])
        self.sill = p.get("sill", 0.5)
        self.bay = p.get("bay", 3.0)
        self.margin = p.get("bay_margin", 1.0)
        self.ground = p.get("ground", "shops")  # shops | flats | arcade
        self.shop = p.get("shop", [2.4, 3.2])
        self.door = p.get("door", [2.0, 3.4])
        self.passage = p.get("passage", None)  # [width, height] through the middle
        self.bal_storeys = list(p.get("balconies", []))
        self.bal_depth = p.get("balcony_depth", 0.8)
        self.roof_type = p.get("roof", "mansard")
        self.roof_kind = p.get("roof_kind", 1)
        self.mansard = p.get("mansard", [1.3, 3.2])
        self.deck = p.get("deck", [1.8, 0.7])  # further inset, rise of the zinc deck
        self.pitch = p.get("pitch", 40.0)
        self.parapet = p.get("parapet", 1.0)
        self.dormers = p.get("dormers", True)
        self.chimneys = p.get("chimneys", 5)
        self.chimney_top = p.get("chimney_top", None)  # prompt 137: below the box height
        self.cornice = p.get("cornice", 0.45)
        self.string_course = p.get("string_course", True)
        self.plinth_band = p.get("plinth_band", [0.9, 1])
        self.slab_mat = p.get("slab", ["Stone", 1])
        self.party_mat = p.get("party_wall", ["Plaster", 0])
        self.inner_kind = p.get("inner_kind", 0)
        self.streaks = p.get("streaks", 0.4)
        self.shutters = p.get("shutters", 0.0)
        self.burnt = p.get("burnt", 8)
        self.colonnade = p.get("colonnade", None)  # [depth, storeys] in front of `front` edges
        self.fascia = p.get("fascia", True)
        # Prompt 137: oriels [depth, bays wide], buttresses [width, depth,
        # rise above the eaves], a portico [width, depth, storeys] on the main
        # front, turrets [[x, y, size, top, spire, clock], ...], a roof
        # monitor [length, width, height] on a flat roof, roles of the rect
        # plan's ends (-Y, +Y).
        self.oriels = p.get("oriels", None)
        self.buttresses = p.get("buttresses", None)
        self.portico = p.get("portico", None)
        self.turrets = [list(t) for t in p.get("turrets", [])]
        self.monitor = p.get("monitor", None)
        self.ends = list(p.get("ends", ["party", "party"]))
        # Prompt 141: an arcade walk (Laubengang) behind round arches on the
        # ground floor of the street fronts: [depth from the street face,
        # arch width]; dormers on a hip roof over every n-th window bay.
        self.arcade = p.get("arcade", None)
        self.hip_dormers = int(p.get("hip_dormers", 0))
        if self.arcade:
            self.ground = "arcade"
        # Prompt 144: louvred shutters (persiane) folded back beside the
        # windows and balcony doors of every front but the party walls, a
        # closed pair on shut windows (Wood quads with UV 1104,
        # `louvre_shutter` in env_body.gdshaderinc); a rusticated ground
        # floor: the outer walls below `rustic` m of ashlar (Stone kind 1).
        self.louvres = bool(p.get("louvres", False))
        self.rustic = p.get("rustic", 0.0)
        # single balconies of this width centered on the window bays instead
        # of continuous ones (0: continuous, as before)
        self.bal_span = p.get("balcony_span", 0.0)
        # a flat cap over what a low hip roof leaves open between its slopes
        # and the party walls (corner and wedge plans)
        self.hip_cap = bool(p.get("hip_cap", False))
        self.reveal = 0.18
        self.overhang = max(self.cornice, self.bal_depth if self.bal_storeys else 0.0,
                            self.oriels[0] if self.oriels else 0.0,
                            self.buttresses[1] if self.buttresses else 0.0)
        self.plan(p, box)
        self.ops = {e.i: [] for e in self.edges}
        self.tops = {}
        self.bays = {}
        self.B = None  # breach: (center 2D, radius, lowest intact storey count k, zb)
        self.roof_z = self.level(self.storeys)

    # -- plan ---------------------------------------------------------------------

    def plan(self, p, box):
        kind = p.get("plan", "rect")
        hl, hw = box.hl, box.hw
        st = self.overhang  # balconies and cornice stand out of the street walls
        ct = self.cornice if self.roof_type != "flat" else 0.15
        V = Vector
        if kind == "rect":
            front_role, back_role = p.get("front_role", "street"), p.get("back_role", "court")
            # a portico stands out of the front (prompt 137)
            xs = hw - max(st, self.portico[1] + 0.6 if self.portico else 0.0)
            xc = -hw + (st if back_role in RICH else ct)
            y0 = -hl + (st if self.ends[0] in RICH else 0.0)
            y1 = hl - (st if self.ends[1] in RICH else 0.0)
            pts = [V((xc, y0)), V((xs, y0)), V((xs, y1)), V((xc, y1))]
            roles = [self.ends[0], front_role, self.ends[1], back_role]
            shift = V((0.0, 0.0))
        elif kind == "square":
            pts = [V((-hw + st, -hl + st)), V((hw - st, -hl + st)), V((hw - st, hl - st)), V((-hw + st, hl - st))]
            roles = ["street"] * 4
            shift = V((0.0, 0.0))
        elif kind == "corner":
            c = p.get("chamfer", 4.0)
            xs, ys = hw - st, hl - st
            pts = [V((-hw, -hl)), V((xs, -hl)), V((xs, ys - c / math.sqrt(2))), V((xs - c / math.sqrt(2), ys)),
                   V((-hw, ys))]
            roles = ["party", "street", "street", "street", "party"]
            shift = V((0.0, 0.0))
        elif kind == "wedge":
            a = math.radians(p.get("angle", 50.0)) / 2
            D = p.get("depth", 13.0)
            tip = p.get("tip", 4.0)
            ca, sa = math.cos(a), math.sin(a)
            d1, d2 = V((-ca, sa)), V((-ca, -sa))  # along the streets from the apex
            lf = D / math.tan(a)
            P1, P2 = d1 * lf, d2 * lf
            I = V((-D / sa, 0.0))
            c1 = tip / (2 * sa)
            T1, T2 = d1 * c1, d2 * c1
            pts = [I, P2, T2, T1, P1]
            roles = ["party", "street", "street", "street", "party"]
            shift = None
        elif kind == "arc":
            R = p.get("radius", 120.0)
            D = p.get("depth", 14.0)
            n = p.get("facets", 6)
            half = math.asin(min(0.99, p.get("chord", 58.0) / 2 / (R + D / 2)))
            rin, rout = R - D / 2, R + D / 2
            C = V((R, 0.0))

            def at(r, ang):
                return C + V((-math.cos(ang), math.sin(ang))) * r

            back = [at(rout, half - 2 * half * k / n) for k in range(n + 1)]
            front = [at(rin, -half + 2 * half * k / n) for k in range(n + 1)]
            pts = back + front
            roles = ["street"] * n + ["party"] + ["front"] * n + ["party"]
            shift = None
        elif kind == "curve":
            # Prompt 137: a curved piece of a block front. `radius` of the
            # street wall, `chord` (its length along the curve), `depth`;
            # `bend` "out": the street on the convex side (a block inside a
            # ring road), "in": on the concave side (a block outside it).
            R = p.get("radius", 120.0)
            D = p.get("depth", 12.8)
            n = p.get("facets", 4)
            half = p.get("chord", 22.0) / 2 / R
            if p.get("bend", "out") == "out":
                C = V((-R, 0.0))

                def at(r, ang):
                    return C + V((math.cos(ang), math.sin(ang))) * r

                street = [at(R, -half + 2 * half * k / n) for k in range(n + 1)]
                back = [at(R - D, half - 2 * half * k / n) for k in range(n + 1)]
                pts = street + back
                roles = ["street"] * n + ["party"] + ["court"] * n + ["party"]
            else:
                C = V((R, 0.0))

                def at(r, ang):
                    return C + V((-math.cos(ang), math.sin(ang))) * r

                back = [at(R + D, half - 2 * half * k / n) for k in range(n + 1)]
                street = [at(R, -half + 2 * half * k / n) for k in range(n + 1)]
                pts = back + street
                roles = ["court"] * n + ["party"] + ["street"] * n + ["party"]
            shift = None
        else:
            raise KeyError(f"city_house: unknown plan {kind!r}")
        if shift is None:
            # move the bounds of the house (walls plus what stands out of
            # the rich fronts) onto the origin
            out = offset_poly(pts, [-(st if r in RICH else (ct if r == "court" else 0.0)) for r in roles])
            if kind == "arc" and self.colonnade:
                out = offset_poly(pts, [-(self.colonnade[0] + 0.3 if r == "front" else st if r in RICH else 0.0)
                                        for r in roles])
            xs = [q.x for q in out + pts]
            ys = [q.y for q in out + pts]
            shift = V((-(min(xs) + max(xs)) / 2, -(min(ys) + max(ys)) / 2))
        self.poly = [q + shift for q in pts]
        if kind == "curve" and p.get("damage", 0) == 0:
            print(f"city_house curve: street wall middle at x {shift.x:.3f} y {shift.y:.3f}")
        n = len(self.poly)
        self.edges = [Edge(i, self.poly[i], self.poly[(i + 1) % n], roles[i]) for i in range(n)]
        # inner faces are shorter at convex corners by t / tan(angle / 2)
        for i, e in enumerate(self.edges):
            prev = self.edges[i - 1]
            ang = math.pi - math.acos(max(-1.0, min(1.0, prev.t.dot(e.t))))
            cross = prev.t.x * e.t.y - prev.t.y * e.t.x
            trim = self.t / math.tan(ang / 2) if ang > 0.05 else 0.0
            if cross < 0:
                trim = -trim  # concave corner
            e.trim0 = trim
            prev.trim1 = trim
        self.inner = offset_poly(self.poly, [self.t] * n)

    def level(self, s):
        return self.plinth + sum(self.storey_hs[:max(0, s)])

    # -- openings -----------------------------------------------------------------

    def centers(self, e):
        if e.role == "party":
            return [], e.len
        avail = e.len - 2 * self.margin
        if avail < 1.0:
            return ([e.len / 2], e.len) if e.len > 2.2 else ([], e.len)
        n = max(1, int(avail / self.bay + 0.5))
        step = avail / n
        return [self.margin + step * (k + 0.5) for k in range(n)], step

    def openings(self):
        d = self.d
        street = [e for e in self.edges if e.role == "street"]
        main = max(street, key=lambda e: e.len) if street else None
        for e in self.edges:
            us, step = self.centers(e)
            self.bays[e.i] = (us, step)
            if not us:
                continue
            rich = e.role in RICH
            mid = min(range(len(us)), key=lambda k: abs(us[k] - e.len / 2))
            pas_u = None
            if self.passage and e.role in ("street", "court"):
                pas_u = e.u_of(self._pass_point(e))
            for k, u in enumerate(us):
                for s in range(self.storeys):
                    lev, top = self.level(s), self.level(s + 1)
                    if s == 0:
                        if pas_u is not None and abs(u - pas_u) < step / 2:
                            o = Opening(pas_u, self.passage[0], 0.0, self.passage[1], "passage")
                        elif rich and e is main and k == mid and self.ground != "arcade":
                            w = min(self.door[0], step - 0.6)
                            o = Opening(u, w, 0.0, min(self.door[1], top - 0.4), "door")
                        elif rich and (self.ground == "shops" or (e.len < 6.0 and self.ground != "flats")):
                            w = min(self.shop[0], step - 0.5)
                            o = Opening(u, w, 0.35, min(0.35 + self.shop[1], top - 0.5), "shop")
                        elif self.ground == "arcade" and rich and self.arcade:
                            w = min(self.arcade[1], step - 0.7)
                            o = Opening(u, w, 0.0, top - 0.45, "arch")
                        elif self.ground == "arcade" and rich:
                            w = min(self.shop[0], step - 0.6)
                            o = Opening(u, w, 0.0, min(self.shop[1], top - 0.4), "arch")
                        else:
                            ww, wh = self.win if rich else self.win_court
                            ww = min(ww, step - 0.5)
                            z0 = lev + self.sill + 0.4
                            o = Opening(u, ww, z0, min(z0 + wh * 0.9, top - 0.4), "window")
                    else:
                        ww, wh = self.win if rich else self.win_court
                        ww = min(ww, step - 0.5)
                        if rich and s in self.bal_storeys:
                            o = Opening(u, ww, lev + 0.05, min(lev + 0.05 + wh + self.sill - 0.1, top - 0.35),
                                        "balcony_door")
                        else:
                            z0 = lev + (self.sill if rich else 0.9)
                            o = Opening(u, ww, z0, min(z0 + wh, top - 0.35), "window")
                    if o.w < 0.5:
                        continue
                    o.storey, o.bay = s, k
                    o.shut = o.kind == "window" and d.random() < self.shutters
                    o.wood = d.choice((0, 2, 2))
                    o.streak = d.random() < self.streaks
                    o.streak_h = d.uniform(0.5, 1.0)
                    self.ops[e.i].append(o)

    def _pass_point(self, e):
        """Where the passage crosses this facade: the middle of the house
        across the length (rect plans: y = 0)."""
        if abs(e.t.y) > 0.5:
            return Vector((e.a.x, 0.0))
        return e.p2(0.0, e.len / 2)

    # -- damage ---------------------------------------------------------------------

    def damage_plan(self):
        d, r = self.d, self.r
        full = self.roof_z
        if self.damage == 1:
            street = [e for e in self.edges if e.role in RICH] or self.edges
            e = d.choice(street)
            u = d.uniform(min(e.len * 0.3, 3.0), max(e.len * 0.7, e.len - 3.0))
            c = e.p2(0.0, u)
            k = d.choice((1, 2)) if self.storeys > 3 else 1
            zb = self.level(self.storeys - k) + d.uniform(0.3, 0.8)
            rad = d.uniform(5.5, 7.5)
            # prompt 137: long fronts (halls, the power station) take a
            # larger bite (fronts up to 40 m as before)
            rad *= max(1.0, e.len / 40.0) ** 0.8
            self.B = (c, rad, k, zb)
            for f in self.edges:
                segs = []
                n = max(2, int(f.len / 1.1))
                hit = False
                for j in range(n):
                    ua, ub = f.len * j / n, f.len * (j + 1) / n
                    dist = (f.p2(0.0, (ua + ub) / 2) - c).length
                    if dist >= rad:
                        continue
                    hit = True
                    g = 1.0 - dist / rad
                    g = min(1.0, g / 0.6)
                    z = full - (full - zb) * (g * g * (3 - 2 * g)) + r.uniform(-0.45, 0.3)
                    segs.append((ua, ub, max(zb - 0.3, min(full, z))))
                if hit:
                    self.tops[f.i] = Top(segs, full)
            wins = [(f, o) for f in self.edges for o in self.ops[f.i] if o.kind in ("window", "balcony_door")]
            near = [(f, o) for f, o in wins if self.near_breach(f, o)]
            far = [(f, o) for f, o in wins if not self.near_breach(f, o)]
            r.shuffle(near)
            r.shuffle(far)
            for f, o in near[: self.burnt // 2] + far[: self.burnt - self.burnt // 2]:
                o.kind = "burnt"
            far = [(f, o) for f, o in far if o.kind == "window"]
            for f, o in far[:3]:
                _us, step = self.bays[f.i]
                o.kind = "hole"
                o.w = min(o.w * r.uniform(1.4, 1.7), step - 0.5)
                o.z0 -= r.uniform(0.2, 0.4)
                o.z1 += r.uniform(0.1, 0.25)
            rich = [f for f in self.edges if f.role in RICH and len(self.bays[f.i][0]) >= 2]
            for _k in range(3 if rich else 0):
                f = r.choice(rich)
                us, step = self.bays[f.i]
                j = r.randrange(len(us) - 1)
                s = r.randrange(1, max(2, self.storeys - k))
                lev = self.level(s)
                w = min(r.uniform(1.0, 1.5), step - self.win[0] - 0.3)
                if w < 0.6:
                    continue
                o = Opening((us[j] + us[j + 1]) / 2 + r.uniform(-0.1, 0.1), w, lev + r.uniform(0.5, 0.9),
                            lev + r.uniform(1.6, 2.1), "hole")
                o.storey, o.bay, o.shut, o.streak = s, -1, False, False
                self.ops[f.i].append(o)
        elif self.damage >= 2:
            lo = self.level(0) + 0.6 * (self.level(1) - self.level(0))
            hi = self.level(2) - 0.4
            for f in self.edges:
                us, _step = self.bays[f.i]
                edges = [0.0] + [(a + b) / 2 for a, b in zip(us, us[1:])] + [f.len]
                if len(edges) < 3 and f.len > 6.0:
                    edges = [0.0, f.len / 3, 2 * f.len / 3, f.len]
                segs = []
                z = r.uniform(lo, hi)
                j = 0
                while j < len(edges) - 1:
                    n = r.choice((1, 1, 2))
                    a, b = edges[j], edges[min(j + n, len(edges) - 1)]
                    j += n
                    zz = z
                    if min(a, f.len - b) < 0.5:
                        zz = max(zz, r.uniform(self.level(1) + 0.4, self.level(2) + 0.5))
                    if b - a > 2.5 and r.random() < 0.6:
                        m = r.uniform(a + 0.8, b - 0.8)
                        w = r.uniform(0.6, 1.2)
                        notch = max(self.plinth + 0.5, zz - r.uniform(0.8, 1.8))
                        segs += [(a, m - w / 2, zz), (m - w / 2, m + w / 2, notch), (m + w / 2, b, zz)]
                    else:
                        segs.append((a, b, zz))
                    z = max(lo, min(hi, z + r.uniform(-1.4, 1.4)))
                self.tops[f.i] = Top(segs, full)

    def near_breach(self, e, o):
        if self.B is None:
            return False
        c, rad, k, _zb = self.B
        if o.storey < self.storeys - k - 1:
            return False
        return (e.p2(0.0, o.u) - c).length < rad + 4.0

    def in_B(self, q, pad=0.0):
        if self.B is None:
            return False
        c, rad = self.B[0], self.B[1]
        return (Vector((q[0], q[1])) - c).length < rad + pad

    # -- primitives ---------------------------------------------------------------

    def quad(self, mb, pts, mat, normal, uvs=None):
        a, b, c = Vector(pts[0]), Vector(pts[1]), Vector(pts[2])
        if (b - a).cross(c - a).dot(Vector(normal)) < 0:
            pts = list(reversed(pts))
            uvs = list(reversed(uvs)) if uvs else None
        if uvs:
            return mb.quad_uv(pts, uvs, mat, smooth=False)
        return mb.face(mb.verts(pts), mat)

    def poly_face(self, mb, pts3, mat, normal):
        pts3 = [tuple(q) for q in pts3]
        if len(pts3) < 3:
            return None
        a, b, c = Vector(pts3[0]), Vector(pts3[1]), Vector(pts3[2])
        nrm = Vector((0, 0, 0))
        for i in range(len(pts3)):
            p0, p1 = Vector(pts3[i]), Vector(pts3[(i + 1) % len(pts3)])
            nrm += Vector(((p0.y - p1.y) * (p0.z + p1.z), (p0.z - p1.z) * (p0.x + p1.x), (p0.x - p1.x) * (p0.y + p1.y)))
        if nrm.dot(Vector(normal)) < 0:
            pts3 = list(reversed(pts3))
        return mb.face(mb.verts(pts3), mat)

    def wquad(self, mb, e, w, ua, ub, za, zb, mat, s=1.0, uvs=None):
        """Quad in the plane parallel to the facade at w, facing n * s."""
        return self.quad(mb, [e.p(w, ua, za), e.p(w, ub, za), e.p(w, ub, zb), e.p(w, ua, zb)], mat, e.n3(s), uvs)

    def ebox(self, mb, e, w0, w1, ua, ub, za, zb, mat):
        """Box in the frame of a facade: w0..w1 out of the wall, ua..ub along it."""
        c = e.p((w0 + w1) / 2, (ua + ub) / 2, (za + zb) / 2)
        return mb.oriented_box(c, e.t3(), e.n3(), (ub - ua, abs(w1 - w0), zb - za), mat)

    def card(self, mb, e, w, ua, ub, za, zb, code):
        mb.style(kind=self.wall_kind)
        self.wquad(mb, e, w, ua, ub, za, zb, self.wall_mat, 1.0,
                   uvs=[(code + 0.001, 0.0), (code + 0.999, 0.0), (code + 0.999, 1.0), (code + 0.001, 1.0)])

    def mat_of(self, e):
        return (self.party_mat[0], self.party_mat[1]) if e.role == "party" else (self.wall_mat, self.wall_kind)

    # -- facades ------------------------------------------------------------------

    def facade(self, e):
        t = self.t
        u0, u1 = 0.0, e.len
        z0, z1 = 0.0, self.roof_z
        top = self.tops.get(e.i)
        ops = [o for o in self.ops[e.i] if o.hi > u0 + 0.03 and o.lo < u1 - 0.03]
        mb = self.walls
        mat, kind = self.mat_of(e)
        # prompt 144: the rusticated ground floor (ashlar below `rustic`)
        rustic = self.rustic if e.role != "party" else 0.0
        cuts = {u0, u1} | {min(max(v, u0), u1) for o in ops for v in (o.lo, o.hi)}
        if top is not None:
            cuts |= {u for u in top.cuts if u0 < u < u1}
        cuts = sorted(cuts)
        flat_rects, box_rects, inner = [], [], []
        for ua, ub in zip(cuts, cuts[1:]):
            if ub - ua < 0.015:
                continue
            um = (ua + ub) / 2
            zt = z1 if top is None else min(z1, top(um))
            holes = sorted((o.z0, o.z1) for o in ops if o.lo < um < o.hi)
            fills, z = [], z0
            for a, b in holes:
                if a > z + 0.02:
                    fills.append((z, a))
                z = max(z, b)
            if z < z1 - 0.02:
                fills.append((z, z1))
            clipped = zt < z1 - 1e-3
            for a, b in fills:
                b = min(b, zt)
                if b - a < 0.04:
                    continue
                if clipped:
                    box_rects.append((round(a, 4), round(b, 4), ua, ub))
                    continue
                zs = [a] + [zz for zz in (1.5,) if a + 0.3 < zz < b - 0.3] + [b]
                if rustic and a < rustic < b:
                    zs = sorted(set(zs) | {rustic})
                for za, zb in zip(zs, zs[1:]):
                    flat_rects.append((round(za, 4), round(zb, 4), ua, ub))
            if not clipped:
                thr = sorted((o.z0, o.z1) for o in ops if o.lo < um < o.hi and o.kind in ("passage", "arch"))
                z = z0
                for a, b in thr:
                    if a > z + 0.02:
                        inner.append((z, a, ua, ub))
                    z = max(z, b)
                if z < z1 - 0.02:
                    inner.append((round(z, 4), z1, ua, ub))

        def merged(items):
            res = []
            for a, b, ua, ub in sorted(items):
                if res and res[-1][0] == a and res[-1][1] == b and abs(res[-1][3] - ua) < 1e-4:
                    res[-1] = (a, b, res[-1][2], ub)
                else:
                    res.append((a, b, ua, ub))
            return res

        mb.style(kind=kind)
        for a, b, ua, ub in merged(flat_rects):
            if rustic and b <= rustic + 1e-3:
                mb.style(kind=1)
                self.wquad(mb, e, 0.0, ua, ub, a, b, "Stone", 1.0)
                mb.style(kind=kind)
                continue
            self.wquad(mb, e, 0.0, ua, ub, a, b, mat, 1.0)
        ia, ib = u0 + e.trim0, u1 - e.trim1
        for a, b, ua, ub in merged(inner):
            ua, ub = max(ua, ia), min(ub, ib)
            if ub - ua > 0.02:
                self.wquad(mb, e, -t, ua, ub, a, b, mat, -1.0)
        for a, b, ua, ub in merged(box_rects):
            self.ebox(mb, e, -t, 0.0, ua, ub, a, b, mat)
        for o in ops:
            self.opening(e, o, top)

    def op_clipped(self, top, o):
        return top is not None and top.low(o.lo, o.hi) < o.z1 + 0.1

    def opening(self, e, o, top):
        t = self.t
        mb = self.walls
        if self.op_clipped(top, o) or self.damage >= 2:
            return
        through = o.kind in ("hole", "burnt", "passage", "arch")
        depth = t if through else (0.25 if o.kind in ("door", "shop") else self.reveal)
        if top is None or top(o.u) >= self.roof_z - 1e-3:
            self.reveals(e, o, depth)
        n_in = -depth
        if o.kind in ("window", "balcony_door") and self.louvres and e.role != "party":
            self.louvre_leaves(e, o, top, n_in)
        if o.kind in ("window", "balcony_door"):
            if o.shut and self.louvres:
                pass  # the closed leaves stand in the reveal (louvre_leaves)
            elif o.shut:
                mb.style(kind=o.wood)
                self.wquad(mb, e, n_in + 0.08, o.lo, o.hi, o.z0, o.z1, "Wood", 1.0)
            else:
                mb.style(kind=0)
                self.wquad(mb, e, n_in, o.lo, o.hi, o.z0, o.z1, "Glass", 1.0,
                           uvs=[(SASH + 0.001, 0.0), (SASH + 0.999, 0.0), (SASH + 0.999, 1.0), (SASH + 0.001, 1.0)])
        elif o.kind == "shop":
            mb.style(kind=0)
            self.wquad(mb, e, n_in, o.lo, o.hi, o.z0, o.z1, "Glass", 1.0,
                       uvs=[(SHOP + 0.001, 0.0), (SHOP + 0.999, 0.0), (SHOP + 0.999, 1.0), (SHOP + 0.001, 1.0)])
        elif o.kind == "door":
            mb.style(kind=2)
            self.wquad(mb, e, n_in, o.lo, o.hi, o.z0, o.z1, "Wood", 1.0)
        elif o.kind in ("hole", "burnt"):
            mb.style(kind=3)
            self.wquad(mb, e, -(t + 0.8), o.lo - 0.3, o.hi + 0.3, o.z0 - 0.2, o.z1 + 0.2, "Wood", 1.0)
        if o.kind in ("window", "burnt") and o.z0 > 0.3:
            sm, sk = self.slab_mat
            mb.style(kind=sk)
            za, zb = o.z0 - 0.07, o.z0
            self.wquad(mb, e, 0.07, o.lo - 0.07, o.hi + 0.07, za, zb, sm, 1.0)
            self.quad(mb, [e.p(0.0, o.lo - 0.07, zb), e.p(0.0, o.hi + 0.07, zb), e.p(0.07, o.hi + 0.07, zb),
                           e.p(0.07, o.lo - 0.07, zb)], sm, (0, 0, 1))
        stains = self.wall_mat == "Plaster" and e.role != "party"
        nc = 0.012
        if stains and o.kind == "window" and o.streak and o.z0 > 1.0:
            below = max((q.z1 for q in self.ops[e.i] if q is not o and q.lo < o.u < q.hi and q.z1 <= o.z0),
                        default=0.0)
            h = min(o.streak_h, o.z0 - 0.08 - below - 0.1)
            if h > 0.25:
                self.card(mb, e, nc, o.lo + 0.05, o.hi - 0.05, o.z0 - 0.08 - h, o.z0 - 0.08, STREAK)
        if o.kind == "burnt":
            above = min((q.z0 for q in self.ops[e.i] if q is not o and q.lo < o.u < q.hi and q.z0 >= o.z1),
                        default=self.roof_z)
            h = min(2.2, above - o.z1 - 0.04)
            if top is not None:
                h = min(h, top.low(o.lo, o.hi) - o.z1 - 0.05)
            if h > 0.3:
                w = o.w * 0.6
                mb.style(kind=self.wall_kind)
                # soot: the Plaster stain card on plaster, a dark Wood card on stone
                if self.wall_mat == "Plaster":
                    self.card(mb, e, nc, o.lo - w, o.hi + w, o.z1, o.z1 + h, SOOT)
                else:
                    mb.style(kind=3)
                    self.wquad(mb, e, nc, o.lo - w * 0.3, o.hi + w * 0.3, o.z1, o.z1 + h * 0.6, "Wood", 1.0)

    def louvre_leaves(self, e, o, top, n_in):
        """Prompt 144: the two louvred leaves of a window: closed in the
        reveal on a shut window, else folded back against the wall beside
        it (as wide as half the window, narrower where the next opening is
        close, none where it would not fit or the wall is broken off)."""
        mb = self.walls
        mb.style(kind=0)
        code = 1104.0

        def leaf(w, ua, ub):
            self.wquad(mb, e, w, ua, ub, o.z0, o.z1, "Wood", 1.0,
                       uvs=[(code + 0.001, 0.0), (code + 0.999, 0.0), (code + 0.999, 1.0), (code + 0.001, 1.0)])

        if o.shut:
            leaf(n_in + 0.08, o.lo, o.u)
            leaf(n_in + 0.08, o.u, o.hi)
            return
        half = o.w / 2
        left = [q.hi for q in self.ops[e.i] if q is not o and q.hi <= o.lo + 1e-3 and q.z0 < o.z1 and q.z1 > o.z0]
        right = [q.lo for q in self.ops[e.i] if q is not o and q.lo >= o.hi - 1e-3 and q.z0 < o.z1 and q.z1 > o.z0]
        gl = o.lo - max(left, default=-1e9)
        gr = min(right, default=1e9) - o.hi
        # the neighbour's own leaves take half the gap
        wl = min(half, (gl - 0.12) / 2 if left else o.lo - 0.2)
        wr = min(half, (gr - 0.12) / 2 if right else e.len - o.hi - 0.2)
        for ua, ub in ((o.lo - 0.04 - wl, o.lo - 0.04), (o.hi + 0.04, o.hi + 0.04 + wr)):
            if ub - ua < 0.25:
                continue
            if top is not None and top.low(ua, ub) < o.z1 + 0.1:
                continue
            leaf(0.03, ua, ub)

    def reveals(self, e, o, depth):
        mb = self.walls
        mat, kind = self.mat_of(e)
        mb.style(kind=kind)
        for uu, s in ((o.lo, 1), (o.hi, -1)):
            self.quad(mb, [e.p(0.0, uu, o.z0), e.p(-depth, uu, o.z0), e.p(-depth, uu, o.z1), e.p(0.0, uu, o.z1)],
                      mat, e.t3(s))
        self.quad(mb, [e.p(0.0, o.lo, o.z1), e.p(0.0, o.hi, o.z1), e.p(-depth, o.hi, o.z1), e.p(-depth, o.lo, o.z1)],
                  mat, (0, 0, -1))
        if o.z0 > 0.02:
            self.quad(mb, [e.p(0.0, o.lo, o.z0), e.p(0.0, o.hi, o.z0), e.p(-depth, o.hi, o.z0),
                           e.p(-depth, o.lo, o.z0)], mat, (0, 0, 1))

    def spans_at(self, e, z, ops_cut=True):
        u0, u1 = 0.0, e.len
        top = self.tops.get(e.i)
        cuts = [u0, u1]
        if top is not None:
            cuts += [u for u in top.cuts if u0 < u < u1]
        blocked = [(o.lo, o.hi) for o in self.ops[e.i] if ops_cut and o.z0 <= z <= o.z1]
        cuts += [v for a, b in blocked for v in (a, b) if u0 < v < u1]
        cuts = sorted(set(cuts))
        res = []
        for ua, ub in zip(cuts, cuts[1:]):
            um = (ua + ub) / 2
            if top is not None and top(um) < z:
                continue
            if any(a < um < b for a, b in blocked):
                continue
            if res and abs(res[-1][1] - ua) < 1e-4:
                res[-1] = (res[-1][0], ub)
            else:
                res.append((ua, ub))
        return [(a, b) for a, b in res if b - a > 0.1]

    def band(self, e, za, zb, out, mat, kind, ops_cut=True, extend=True):
        """A band standing `out` out of the facade (plinth, string course,
        cornice); runs round convex corners into the next facade."""
        mb = self.walls
        mb.style(kind=kind)
        for ua, ub in self.spans_at(e, zb - 0.01, ops_cut):
            if extend:
                if ua < 1e-3 and self.edges[e.i - 1].role != "party":
                    ua -= out * max(0.0, math.tan(min(1.4, self._turn(e.i) / 2)))
                if ub > e.len - 1e-3 and self.edges[(e.i + 1) % len(self.edges)].role != "party":
                    ub += out * max(0.0, math.tan(min(1.4, self._turn((e.i + 1) % len(self.edges)) / 2)))
            self.wquad(mb, e, out, ua, ub, za, zb, mat, 1.0)
            self.quad(mb, [e.p(0.0, ua, zb), e.p(0.0, ub, zb), e.p(out, ub, zb), e.p(out, ua, zb)], mat, (0, 0, 1))
            if za > 0.02:
                self.quad(mb, [e.p(0.0, ua, za), e.p(0.0, ub, za), e.p(out, ub, za), e.p(out, ua, za)], mat,
                          (0, 0, -1))
            for uu, s in ((ua, -1), (ub, 1)):
                self.quad(mb, [e.p(0.0, uu, za), e.p(out, uu, za), e.p(out, uu, zb), e.p(0.0, uu, zb)], mat, e.t3(s))

    def _turn(self, i):
        """Turning angle at vertex i (between edge i-1 and edge i), radians,
        positive at convex corners."""
        a, b = self.edges[i - 1].t, self.edges[i].t
        ang = math.acos(max(-1.0, min(1.0, a.dot(b))))
        return ang if a.x * b.y - a.y * b.x >= 0 else -ang

    # -- details --------------------------------------------------------------------

    def balconies(self):
        if not self.bal_storeys or self.damage >= 2:
            return
        mb = self.walls
        sm, sk = self.slab_mat
        dep = self.bal_depth
        for e in self.edges:
            if e.role != "street" or e.len < 2.5:
                continue
            top = self.tops.get(e.i)
            for s in self.bal_storeys:
                if s >= self.storeys:
                    continue
                lev = self.level(s)
                a, b = 0.25, e.len - 0.25
                pieces = [(a, b)]
                if self.bal_span > 0:
                    # prompt 144: one balcony per window bay
                    us = self.bays.get(e.i, ([], 0.0))[0]
                    pieces = [(max(a, u - self.bal_span / 2), min(b, u + self.bal_span / 2)) for u in us]
                    if top is not None:
                        pieces = [(ua, ub) for ua, ub in pieces if top.low(ua, ub) > lev + 1.2]
                elif top is not None:
                    pieces = [(ua, ub) for ua, ub in self._pieces(top, a, b) if top((ua + ub) / 2) > lev + 1.2]
                for ua, ub in pieces:
                    if ub - ua < 0.6:
                        continue
                    mb.style(kind=sk)
                    self.ebox(mb, e, 0.0, dep, ua, ub, lev - 0.18, lev, sm)
                    # railing: a dark iron band (the bars are too fine for the camera)
                    mb.style(kind=3)
                    self.wquad(mb, e, dep - 0.04, ua, ub, lev, lev + 0.95, "Metal", 1.0)
                    self.wquad(mb, e, dep - 0.06, ua, ub, lev, lev + 0.95, "Metal", -1.0)
                    if self.bal_span > 0:
                        # the ends of a single balcony's railing
                        for uu, sg in ((ua, -1.0), (ub, 1.0)):
                            self.quad(mb, [e.p(0.0, uu, lev), e.p(dep - 0.04, uu, lev), e.p(dep - 0.04, uu, lev + 0.95),
                                           e.p(0.0, uu, lev + 0.95)], "Metal", e.t3(sg))

    def _pieces(self, top, a, b):
        cuts = sorted({a, b} | {u for u in top.cuts if a < u < b})
        return list(zip(cuts, cuts[1:]))

    def shop_fascia(self):
        if not self.fascia or self.damage >= 2:
            return
        mb = self.walls
        for e in self.edges:
            if e.role != "street":
                continue
            shops = [o for o in self.ops[e.i] if o.kind == "shop"]
            if not shops:
                continue
            z = max(o.z1 for o in shops) + 0.15
            mb.style(kind=2)
            for o in shops:
                self.ebox(mb, e, 0.0, 0.12, o.lo - 0.2, o.hi + 0.2, z, z + 0.5, "Wood")

    def colonnades(self):
        if not self.colonnade:
            return
        dep, n_st = self.colonnade
        mb = self.walls
        sm, sk = self.slab_mat
        ztop = self.level(n_st)
        for e in self.edges:
            if e.role != "front":
                continue
            top = self.tops.get(e.i)
            us, step = self.bays[e.i]
            posts = [0.35] + [(a + b) / 2 for a, b in zip(us, us[1:])] + [e.len - 0.35]
            for u in posts:
                zt = ztop
                if self.damage >= 2:
                    zt = min(ztop, self.r.uniform(1.5, ztop * 0.7))
                elif top is not None and top(u) < ztop:
                    zt = max(1.0, top(u) - 0.5)
                mb.style(kind=self.wall_kind)
                self.ebox(mb, e, dep - 0.75, dep - 0.05, u - 0.35, u + 0.35, 0.0, zt, self.wall_mat)
            if self.damage >= 2:
                continue
            pieces = [(0.0, e.len)]
            if top is not None:
                pieces = [(ua, ub) for ua, ub in self._pieces(top, 0.0, e.len) if top((ua + ub) / 2) > ztop + 0.6]
            mb.style(kind=sk)
            for ua, ub in pieces:
                self.ebox(mb, e, 0.0, dep + 0.25, ua, ub, ztop, ztop + 0.8, sm)
            # the walk under the colonnade
            self.floor.style(kind=sk)
            self.quad(self.floor, [e.p(0.0, 0.0, 0.05), e.p(0.0, e.len, 0.05), e.p(dep, e.len, 0.05),
                                   e.p(dep, 0.0, 0.05)], sm, (0, 0, 1))

    def arcade_walk(self):
        """Prompt 141: the arcade walk (Laubengang) behind the ground-floor
        arches of the street fronts: round arch heads (spandrels and the
        soffit in the wall), the walk's floor and ceiling, its back wall
        `arcade[0]` behind the street face with a shop window or a door
        behind every arch. The walk runs on into the neighbour's at the
        party walls. Not in the ruin."""
        if not self.arcade or self.damage >= 2:
            return
        depth = self.arcade[0]
        t = self.t
        mb = self.walls
        n = len(self.edges)
        walk = [e.role in RICH and any(o.kind == "arch" for o in self.ops[e.i]) for e in self.edges]
        back = offset_poly(self.poly, [depth if w else 0.0 for w in walk])
        z_ceiling = self.level(1) - 0.05
        sm, sk = self.slab_mat
        k_door = 0
        for i, e in enumerate(self.edges):
            if not walk[i]:
                continue
            arches = [o for o in self.ops[e.i] if o.kind == "arch"]
            # round heads: the spandrels over a semicircle in both wall faces
            # and the soffit between them
            for o in arches:
                r = o.w / 2
                zs = o.z1 - r
                if zs < 1.6:
                    continue
                seg = 6
                mb.style(kind=self.wall_kind)
                for k in range(seg):
                    a0, a1 = math.pi * (1 - k / seg), math.pi * (1 - (k + 1) / seg)
                    ua, ub = o.u + r * math.cos(a0), o.u + r * math.cos(a1)
                    za, zb = zs + r * math.sin(a0), zs + r * math.sin(a1)
                    for w, s in ((0.0, 1.0), (-t, -1.0)):
                        self.quad(mb, [e.p(w, ua, za), e.p(w, ub, zb), e.p(w, ub, o.z1), e.p(w, ua, o.z1)],
                                  self.wall_mat, e.n3(s))
                    mid = (a0 + a1) / 2
                    down = (-e.t.x * math.cos(mid), -e.t.y * math.cos(mid), -math.sin(mid))
                    self.quad(mb, [e.p(0.0, ua, za), e.p(0.0, ub, zb), e.p(-t, ub, zb), e.p(-t, ua, za)],
                              self.wall_mat, down)
            # the walk: floor, ceiling, back wall with shop windows and doors
            a, b = back[i], back[(i + 1) % n]
            pa, pb = e.p2(0.0, 0.0), e.p2(0.0, e.len)
            ua, ub = e.u_of(a), e.u_of(b)
            self.floor.style(kind=sk)
            self.poly_face(self.floor, [(pa.x, pa.y, 0.04), (pb.x, pb.y, 0.04), (b.x, b.y, 0.04), (a.x, a.y, 0.04)],
                           sm, (0, 0, 1))
            ia, ib = e.p2(-t, max(0.0, ua)), e.p2(-t, min(e.len, ub))
            mb.style(kind=self.wall_kind)
            self.poly_face(mb, [(ia.x, ia.y, z_ceiling), (ib.x, ib.y, z_ceiling), (b.x, b.y, z_ceiling),
                                (a.x, a.y, z_ceiling)], self.wall_mat, (0, 0, -1))
            self.wquad(mb, e, -depth, ua, ub, 0.04, z_ceiling, self.wall_mat, 1.0)
            for o in arches:
                w = o.w * 0.72
                if o.u - w / 2 < ua + 0.3 or o.u + w / 2 > ub - 0.3:
                    continue
                k_door += 1
                if k_door % 3 == 0:
                    mb.style(kind=2)
                    self.wquad(mb, e, -depth + 0.03, o.u - 0.6, o.u + 0.6, 0.04, min(2.6, z_ceiling - 0.4), "Wood",
                               1.0)
                else:
                    mb.style(kind=0)
                    self.wquad(mb, e, -depth + 0.03, o.u - w / 2, o.u + w / 2, 0.35, min(3.0, z_ceiling - 0.5),
                               "Glass", 1.0,
                               uvs=[(SHOP + 0.001, 0.0), (SHOP + 0.999, 0.0), (SHOP + 0.999, 1.0),
                                    (SHOP + 0.001, 1.0)])

    def hip_dormer_row(self):
        """Prompt 141: dormers on a hip roof over every `hip_dormers`-th
        window bay of the street fronts: a box out of the slope with a
        sash window and a small tiled cap."""
        if self.roof_type != "hip" or self.hip_dormers <= 0 or self.damage >= 2 or self.roof is None:
            return
        mb = self.roof
        ze = self.roof_z
        w_e = self.cornice - 0.05
        tanp = math.tan(math.radians(self.pitch))
        sm, sk = self.slab_mat
        for e in self.edges:
            if e.role not in RICH:
                continue
            us, step = self.bays[e.i]
            for k, u in enumerate(us):
                if k % self.hip_dormers != (len(us) // 2) % self.hip_dormers or u < 1.5 or u > e.len - 1.5:
                    continue
                q = e.p2(-0.6, u)
                if self.in_B((q.x, q.y), 1.0):
                    continue
                w = min(1.4, step * 0.55)
                wf = -0.7
                zb = ze + (w_e - wf) * tanp + 0.05
                zt = zb + 1.7
                wb = w_e - (zt + 0.25 - ze) / tanp
                if wb > wf - 0.3:
                    continue
                mb.style(kind=self.wall_kind)
                self.ebox(mb, e, wb, wf, u - w / 2, u + w / 2, zb - 0.6, zt, self.wall_mat)
                mb.style(kind=0)
                self.wquad(mb, e, wf + 0.02, u - w / 2 + 0.15, u + w / 2 - 0.15, zb + 0.15, zt - 0.2, "Glass", 1.0,
                           uvs=[(SASH + 0.001, 0.0), (SASH + 0.999, 0.0), (SASH + 0.999, 1.0), (SASH + 0.001, 1.0)])
                # a small gabled cap
                mb.style(kind=self.roof_kind)
                ridge = zt + w * 0.45
                for s in (-1.0, 1.0):
                    pts = [e.p(wf + 0.25, u + s * (w / 2 + 0.15), zt - 0.05), e.p(wb, u + s * (w / 2 + 0.15), zt - 0.05),
                           e.p(wb, u, ridge), e.p(wf + 0.25, u, ridge)]
                    self.quad(mb, pts, "Roof", (e.t.x * s, e.t.y * s, 1.0))
                mb.style(kind=self.wall_kind)
                self.poly_face(mb, [e.p(wf, u - w / 2, zt), e.p(wf, u + w / 2, zt), e.p(wf, u, ridge - 0.12)],
                               self.wall_mat, e.n3())

    def passage_tunnel(self):
        if not self.passage or self.damage >= 2:
            return
        fr = next((e for e in self.edges if e.role == "street"), None)
        bk = next((e for e in self.edges if e.role == "court"), None)
        if fr is None or bk is None:
            return
        w, h = self.passage
        mb = self.walls
        mb.style(kind=self.wall_kind)
        xa, xb = bk.a.x + self.t, fr.a.x - self.t
        for y, s in ((-w / 2, 1), (w / 2, -1)):
            self.quad(mb, [(xa, y, 0.0), (xb, y, 0.0), (xb, y, h), (xa, y, h)], self.wall_mat, (0, s, 0))
        self.quad(mb, [(xa, -w / 2, h), (xb, -w / 2, h), (xb, w / 2, h), (xa, w / 2, h)], self.wall_mat, (0, 0, -1))
        self.floor.style(kind=0)
        self.quad(self.floor, [(bk.a.x, -w / 2, 0.03), (fr.a.x, -w / 2, 0.03), (fr.a.x, w / 2, 0.03),
                               (bk.a.x, w / 2, 0.03)], "Stone", (0, 0, 1))

    # -- roofs ----------------------------------------------------------------------

    def roof_polys(self):
        """Outline at the eave, top of the lower slope, deck (2D, same vertex
        count); party edges stay in the wall plane."""
        n = len(self.edges)
        rich = [e.role != "party" for e in self.edges]
        if self.roof_type == "mansard":
            m_in, _mh = self.mansard
            eave = [-(self.cornice - 0.05) if r else 0.0 for r in rich]
            mid = [m_in if r else 0.0 for r in rich]
            deck = [m_in + self.deck[0] if r else 0.0 for r in rich]
        else:  # hip
            depth = self._half_depth()
            eave = [-(self.cornice - 0.05) if r else 0.0 for r in rich]
            mid = [depth if r else 0.0 for r in rich]
            deck = mid
        return offset_poly(self.poly, eave), offset_poly(self.poly, mid), offset_poly(self.poly, deck)

    def _half_depth(self):
        """Inset at which the hip roof closes: half the narrowest width
        across the non-party edges."""
        best = 1e9
        for e in self.edges:
            if e.role == "party":
                continue
            far = max((q - e.a).dot(-e.n) for q in self.poly)
            best = min(best, far / 2)
        return best

    def sloped_roof(self):
        if self.damage >= 2 or self.roof is None:
            return
        mb = self.roof
        ze = self.roof_z
        outer, mid, deck = self.roof_polys()
        if self.roof_type == "mansard":
            zm = ze + self.mansard[1]
            zd = zm + self.deck[1]
            mat_up, kind_up = "Roof", self.roof_kind  # the low deck: slate like the slope
        else:
            zm = ze + self._half_depth() * math.tan(math.radians(self.pitch))
            zd = zm
            mat_up, kind_up = "Roof", self.roof_kind
        self.ridge = zd
        n = len(self.edges)
        for i, e in enumerate(self.edges):
            j = (i + 1) % n
            if e.role == "party":
                continue
            for lo_a, lo_b, hi_a, hi_b, za, zb, mat, kind in (
                    (outer[i], outer[j], mid[i], mid[j], ze, zm, "Roof", self.roof_kind),
                    (mid[i], mid[j], deck[i], deck[j], zm, zd, mat_up, kind_up)):
                if zb - za < 0.05 and (hi_a - lo_a).length < 0.05:
                    continue
                ln = (lo_b - lo_a).length
                strips = max(1, int(ln / 2.5 + 0.5))
                for k in range(strips):
                    f0, f1 = k / strips, (k + 1) / strips
                    pa = lo_a.lerp(lo_b, f0)
                    pb = lo_a.lerp(lo_b, f1)
                    qa = hi_a.lerp(hi_b, f0)
                    qb = hi_a.lerp(hi_b, f1)
                    mc = (pa + pb + qa + qb) / 4
                    if self.in_B((mc.x, mc.y), 0.3):
                        continue
                    pts = dedupe([Vector((pa.x, pa.y, za)), Vector((pb.x, pb.y, za)), Vector((qb.x, qb.y, zb)),
                                  Vector((qa.x, qa.y, zb))])
                    if len(pts) < 3:
                        continue
                    up = Vector((e.n.x, e.n.y, 0.0)) * (zb - za) + Vector((0, 0, max(0.05, (qa - pa).length)))
                    mb.style(kind=kind)
                    self.poly_face(mb, pts, mat, up)
        # prompt 144: the cap of a hip roof that does not close (corner and
        # wedge plans: the slopes end at a polygon by the party walls)
        if self.roof_type == "hip" and self.hip_cap:
            d2 = dedupe(mid)
            if len(d2) >= 3 and abs(area(d2)) > 0.3:
                mb.style(kind=self.roof_kind)
                for c in cells(d2, 3.0):
                    cc = centroid(c)
                    if self.in_B((cc.x, cc.y), 0.3):
                        continue
                    self.poly_face(mb, [(q.x, q.y, zm) for q in c], "Roof", (0, 0, 1))
        # deck (mansard): flat-ish cells of zinc
        if self.roof_type == "mansard":
            d2 = dedupe(deck)
            if len(d2) >= 3:
                mb.style(kind=kind_up)
                for c in cells(d2, 3.0):
                    cc = centroid(c)
                    if self.in_B((cc.x, cc.y), 0.3):
                        continue
                    self.poly_face(mb, [(q.x, q.y, zd) for q in c], mat_up, (0, 0, 1))
        # party gables: the mansard / hip profile in the wall plane, both faces
        wm = self.walls
        for i, e in enumerate(self.edges):
            if e.role != "party":
                continue
            j = (i + 1) % n
            prof = dedupe([Vector((outer[i].x, outer[i].y, ze)), Vector((outer[j].x, outer[j].y, ze)),
                           Vector((mid[j].x, mid[j].y, zm)), Vector((deck[j].x, deck[j].y, zd)),
                           Vector((deck[i].x, deck[i].y, zd)), Vector((mid[i].x, mid[i].y, zm))])
            if len(prof) < 3:
                continue
            if self.B is not None and any(self.in_B((q.x, q.y), 0.5) for q in prof):
                continue
            mat, kind = self.mat_of(e)
            wm.style(kind=kind)
            # raised 0.25 m as a fire wall, inner face set back by the wall thickness
            lift = [Vector((q.x, q.y, q.z + (0.25 if q.z > ze + 0.01 else 0.0))) for q in prof]
            self.poly_face(wm, lift, mat, e.n3())
            inner = [Vector((q.x, q.y, q.z)) - Vector((e.n.x, e.n.y, 0.0)) * self.t for q in lift]
            self.poly_face(wm, inner, mat, e.n3(-1))
            for k in range(len(lift)):
                a, b = lift[k], lift[(k + 1) % len(lift)]
                if a.z <= ze + 0.01 and b.z <= ze + 0.01:
                    continue
                ia, ib = inner[k], inner[(k + 1) % len(lift)]
                up = (b - a).cross(Vector((e.n.x, e.n.y, 0.0)))
                if up.z < 0:
                    up = -up
                self.poly_face(wm, [a, b, ib, ia], mat, up)
        self.mid_poly, self.deck_poly, self.zm, self.zd, self.outer_poly = mid, deck, zm, zd, outer

    def dormer_row(self):
        if self.roof_type != "mansard" or not self.dormers or self.damage >= 2 or self.roof is None:
            return
        mb = self.roof
        ze = self.roof_z
        m_in, mh = self.mansard
        for e in self.edges:
            if e.role == "party":
                continue
            us, step = self.bays[e.i]
            for u in us:
                if u < 1.0 or u > e.len - 1.0:
                    continue
                q = e.p2(-0.25, u)
                if self.in_B((q.x, q.y), 0.8):
                    continue
                w = min(1.3, step * 0.5)
                za, zb = ze + 0.35, ze + 2.25
                wa, wb = -0.25, -(m_in + 0.6)
                sm, sk = self.slab_mat
                mb.style(kind=sk)
                self.ebox(mb, e, wb, wa, u - w / 2, u + w / 2, za, zb, sm)
                mb.style(kind=0)
                self.wquad(mb, e, wa + 0.02, u - w / 2 + 0.12, u + w / 2 - 0.12, za + 0.2, zb - 0.15, "Glass", 1.0,
                           uvs=[(SASH + 0.001, 0.0), (SASH + 0.999, 0.0), (SASH + 0.999, 1.0), (SASH + 0.001, 1.0)])
                mb.style(kind=self.roof_kind)
                self.ebox(mb, e, wb, wa + 0.12, u - w / 2 - 0.1, u + w / 2 + 0.1, zb, zb + 0.18, "Roof")

    def chimney_rows(self):
        """Rows of chimney stacks with pots on the party walls; on a plan
        without party walls one stack at the middle. The pots reach the box
        height."""
        if self.damage >= 2 or self.roof is None or self.chimneys <= 0 or self.roof_type == "flat":
            return
        mb = self.roof
        n = len(self.edges)
        stacks = []
        for i, e in enumerate(self.edges):
            if e.role != "party":
                continue
            j = (i + 1) % n
            a, b = self.deck_poly[i], self.deck_poly[j]
            if (b - a).length < 1.0:
                a, b = self.mid_poly[i], self.mid_poly[j]
            ua, ub = sorted((e.u_of(a), e.u_of(b)))
            ua, ub = ua + 0.3, ub - 0.3
            if ub - ua > 0.8:
                stacks.append((e, -0.8, -0.05, ua, ub, self.zd - 0.6))
        if not stacks:
            e = self.edges[0]
            c = centroid(dedupe(self.deck_poly) or self.poly)
            u, w = e.u_of(c), (c - e.a).dot(e.n)
            stacks.append((e, w - 0.4, w + 0.4, u - 0.7, u + 0.7, self.zd - 1.5))
        top = self.chimney_top or self.H
        zt = top - 0.45
        for e, w0, w1, ua, ub, zb in stacks:
            q = e.p2((w0 + w1) / 2, (ua + ub) / 2)
            if self.in_B((q.x, q.y), 1.0) or zt - zb < 0.3:
                continue
            pm, pk = self.party_mat
            mb.style(kind=pk)
            self.ebox(mb, e, w0, w1, ua, ub, zb, zt, pm)
            mb.style(kind=2)
            self.ebox(mb, e, w0 - 0.06, w1 + 0.06, ua - 0.06, ub + 0.06, zt, zt + 0.1, "Stone")
            pots = max(2, min(self.chimneys, int((ub - ua) / 0.55)))
            mb.style(kind=3)
            for k in range(pots):
                u = ua + (ub - ua) * (k + 0.5) / pots
                mb.box(e.p((w0 + w1) / 2, u, (zt + 0.1 + top) / 2), (0.22, 0.22, top - zt - 0.1), "Stone")

    def flat_roof(self):
        if self.damage >= 2 or self.roof is None:
            return
        mb = self.roof
        z = self.roof_z
        inner = dedupe(self.inner)
        mb.style(kind=0)
        for c in cells(inner, 3.0) if abs(area(inner)) > 0 else []:
            cc = centroid(c)
            if self.in_B((cc.x, cc.y), 0.3):
                continue
            self.poly_face(mb, [(q.x, q.y, z) for q in c], "Plaster", (0, 0, 1))
        # parapet with a coping on every facade (walls go up to it)
        sm, sk = self.slab_mat
        for e in self.edges:
            if e.role == "party":
                continue
            top = self.tops.get(e.i)
            pieces = [(0.0, e.len)] if top is None else [
                (ua, ub) for ua, ub in self._pieces(top, 0.0, e.len) if top((ua + ub) / 2) >= self.roof_z - 0.01]
            for ua, ub in pieces:
                mat, kind = self.mat_of(e)
                mb.style(kind=kind)
                self.ebox(mb, e, -self.t, 0.0, ua, ub, z, z + self.parapet, mat)
                mb.style(kind=sk)
                self.ebox(mb, e, -self.t - 0.05, 0.08, ua, ub, z + self.parapet, z + self.parapet + 0.12, sm)
        self.ridge = z + self.parapet + 0.12
        # stair heads (the box height) on a large flat roof
        c = centroid(inner)
        h = self.H - self.ridge
        if h > 0.5 and not self.turrets:
            hw = min(2.0, max(1.2, math.sqrt(abs(area(inner))) * 0.08))
            if not self.in_B((c.x, c.y), hw + 1.0):
                mb.style(kind=self.wall_kind)
                mb.box((c.x, c.y, z + (self.H - 0.12 - z) / 2), (hw * 2, hw * 2.4, self.H - 0.12 - z), self.wall_mat)
                mb.style(kind=sk)
                mb.box((c.x, c.y, self.H - 0.06), (hw * 2 + 0.3, hw * 2.4 + 0.3, 0.12), sm)

    # -- interior and rubble --------------------------------------------------------

    def interior(self):
        fl = self.floor
        sm, sk = self.slab_mat
        r = self.r
        inner = dedupe(self.inner)
        if self.damage < 2:
            fl.style(kind=sk)
            self.poly_face(fl, [(q.x, q.y, self.plinth - 0.02) for q in inner], sm, (0, 0, 1))
        if self.damage == 1 and self.B is not None:
            c, rad, k, zb = self.B
            low = self.storeys - k
            disk = circle_poly(c, rad * 0.95)
            part = dedupe(clip_poly(inner, disk))
            if len(part) >= 3:
                z = self.level(low)
                fl.style(kind=sk)
                self.poly_face(fl, [(q.x, q.y, z) for q in part], sm, (0, 0, 1))
                self.poly_face(fl, [(q.x, q.y, z - 0.24) for q in part], sm, (0, 0, -1))
                # the partitions closing the open rooms
                e = min(self.edges, key=lambda f: abs((c - f.a).dot(f.n)) + (0 if f.role in RICH else 50))
                u = e.u_of(c)
                dep = min(rad * 0.75, self._depth_at(e, u) - 1.0)
                ztop = self.roof_z - 0.3
                fl.style(kind=self.inner_kind)
                span = rad * 0.8
                pa, pb = u - span, u + span
                if e.len < 10.0:
                    # prompt 141: a narrow house keeps its partition inside
                    pa, pb = max(pa, 0.2), min(pb, e.len - 0.2)
                self.ebox(fl, e, -dep - 0.09, -dep + 0.09, pa, pb, z, ztop, "Plaster")
                um = u + r.uniform(-1.2, 1.2)
                self.ebox(fl, e, -dep, -self.t, um - 0.08, um + 0.08, z, z + r.uniform(1.0, 2.6), "Plaster")
                # a broken slab hanging from the edge of the hole
                sm_, sk_ = self.slab_mat
                fl.style(kind=sk_)
                a = r.uniform(0.5, 0.9)
                ln = r.uniform(1.6, 2.4)
                q = e.p2(-dep + 0.6, u + r.uniform(-1.5, 1.5))
                zz = min(self.roof_z, self.level(low + 1)) - 0.15
                fl.oriented_box((q.x, q.y, zz - math.sin(a) * ln / 2), (e.n.x * math.cos(a), e.n.y * math.cos(a),
                                                                       -math.sin(a)), e.t3(), (ln, 2.0, 0.22), sm_)
                db = self.debris
                for _k in range(2):
                    cc = c + Vector((r.uniform(-rad, rad), r.uniform(-rad, rad))) * 0.4
                    cc = cc - e.n * (dep * 0.5)
                    db.style(kind=self.wall_kind)
                    db.blob((cc.x, cc.y, z), (r.uniform(0.8, 1.3), r.uniform(0.8, 1.3), r.uniform(0.4, 0.7)),
                            self.wall_mat, seg=7, rings=4, rng=r, rough=0.25, flat_bottom=z, smooth=False)
        elif self.damage >= 2:
            fl.style(kind=sk)
            self.poly_face(fl, [(q.x, q.y, self.plinth - 0.02) for q in inner], sm, (0, 0, 1))
            z1 = self.level(1)
            rich = [e for e in self.edges if e.role != "party" and e.len > 4.0] or self.edges
            for _k in range(3):
                e = r.choice(rich)
                ua = r.uniform(0.5, max(0.6, e.len - 3.5))
                ub = min(e.len - 0.5, ua + r.uniform(1.8, 3.2))
                dep = r.uniform(1.2, min(2.4, self._depth_at(e, (ua + ub) / 2) * 0.4))
                fl.style(kind=sk)
                self.ebox(fl, e, -self.t - dep, -self.t, ua, ub, z1 - 0.24, z1, sm)
            e = r.choice(rich)
            u = r.uniform(e.len * 0.3, e.len * 0.7)
            a = r.uniform(0.35, 0.6)
            ln = min(4.0, self._depth_at(e, u) * 0.5)
            q = e.p2(-self.t - ln * math.cos(a) / 2 - 0.2, u)
            fl.oriented_box((q.x, q.y, z1 - ln * math.sin(a) / 2), (-e.n.x * math.cos(a), -e.n.y * math.cos(a),
                                                                   -math.sin(a)), e.t3(), (ln, 2.5, 0.24), sm)
            # partition stumps across the longest facade
            e = max(rich, key=lambda f: f.len)
            n = max(2, int(e.len / 6.0))
            fl.style(kind=self.inner_kind)
            for k in range(n):
                u = e.len * (k + 0.5) / n + r.uniform(-0.8, 0.8)
                dep = self._depth_at(e, u) - 2 * self.t
                if dep < 1.0:
                    continue
                h = r.uniform(0.8, z1 + 0.8)
                self.ebox(fl, e, -self.t - dep, -self.t, u - 0.09, u + 0.09, self.plinth, self.plinth + h, "Plaster")

    def _depth_at(self, e, u):
        """Depth of the house behind facade e at u (to the opposite wall)."""
        p = e.p2(-0.05, u)
        best = 1e9
        for f in self.edges:
            if f is e:
                continue
            h = _line_hit(p, -e.n, f.a, f.t)
            if h is None:
                continue
            uf = f.u_of(h)
            dd = (h - p).dot(-e.n)
            if -0.01 <= uf <= f.len + 0.01 and dd > 0.1:
                best = min(best, dd)
        return best if best < 1e8 else 8.0

    def rubble(self):
        db = self.debris
        if db is None:
            return
        r = self.r
        mats = [("Ground", 1), ("Stone", 0), ("Stone", 3), (self.wall_mat, self.wall_kind), ("Stone", 0)]

        def heap(q, rx, ry, hz):
            m, k = mats[r.randrange(len(mats))]
            db.style(kind=k)
            db.blob((q.x, q.y, 0.0), (rx, ry, hz), m, seg=9, rings=6, rng=r, rough=0.3, flat_bottom=0.0,
                    smooth=False)

        if self.damage == 1 and self.B is not None:
            c, rad, k, zb = self.B
            e = min(self.edges, key=lambda f: abs((c - f.a).dot(f.n)) + (0 if f.role in RICH else 50))
            for _k in range(3):
                u = e.u_of(c) + r.uniform(-rad * 0.5, rad * 0.5)
                if e.len < 10.0:
                    # prompt 141: narrow houses keep their rubble in front of them
                    u = min(max(u, 1.3), e.len - 1.3)
                q = e.p2(min(0.9, self.overhang + 0.3), u)
                heap(q, r.uniform(0.7, 1.2), r.uniform(0.7, 1.2), r.uniform(0.5, 0.9))
            sm, sk = self.slab_mat
            db.style(kind=sk)
            q = e.p2(min(0.8, self.overhang + 0.2), e.u_of(c) + r.uniform(-1, 1))
            db.oriented_box((q.x, q.y, 0.5), (e.t.x, e.t.y, 0.35), e.n3(), (2.4, 0.9, 0.2), sm)
            for f in self.edges:
                for o in self.ops[f.i]:
                    if o.kind != "hole" or o.bay != -1:
                        continue
                    q = f.p2(0.35, o.u)
                    heap(q, 0.6, 0.6, 0.35)
        elif self.damage >= 2:
            inner = dedupe(self.inner)
            xs = [q.x for q in inner]
            ys = [q.y for q in inner]
            hz = 0.15 * self.roof_z
            # prompt 141: a narrow house (old town) keeps its rubble inside
            narrow = min(max(xs) - min(xs), max(ys) - min(ys)) < 9.0
            n = max(3, int(abs(area(inner)) / 45.0))
            # large halls (prompt 137): at most 40 heaps, bigger ones
            grow = math.sqrt(max(1.0, n / 40.0))
            n = min(n, 40)
            tries = 0
            placed = 0
            while placed < n and tries < 200:
                tries += 1
                q = Vector((r.uniform(min(xs), max(xs)), r.uniform(min(ys), max(ys))))
                if not inside_poly(q, inner):
                    continue
                rr = min(4.0 * grow, min(abs((q - f.a).dot(f.n)) for f in self.edges) + 0.8)
                if narrow:
                    rr = min(rr, min(abs((q - f.a).dot(f.n)) for f in self.edges) + 0.2)
                heap(q, rr * r.uniform(0.7, 1.0), rr * r.uniform(0.7, 1.0), hz * r.uniform(0.7, 1.1))
                placed += 1
            # rubble cones in front of the street fronts
            for e in self.edges:
                if e.role not in RICH or e.len < 3.0:
                    continue
                for _k in range(max(1, int(e.len / 9.0))):
                    ra = min(r.uniform(1.8, 3.0), e.len / 2 - 0.4)
                    u = r.uniform(ra + 0.3, e.len - ra - 0.3)
                    q = e.p2(0.3, u)
                    rw = min(1.4, self.overhang + 0.5)
                    m, k = mats[r.randrange(len(mats))]
                    db.style(kind=k)
                    c = (q.x, q.y, 0.0)
                    # a cone along the front: radius `ra` along it, `rw` out of it
                    rx, ry = (abs(e.t.x) * ra + abs(e.n.x) * rw), (abs(e.t.y) * ra + abs(e.n.y) * rw)
                    db.blob(c, (rx, ry, r.uniform(1.2, 2.0)), m, seg=9, rings=6, rng=r, rough=0.3, flat_bottom=0.0,
                            smooth=False)
            sm, sk = self.slab_mat
            db.style(kind=sk)
            for _k in range(3):
                q = centroid(inner) + Vector((r.uniform(-2, 2), r.uniform(-2, 2)))
                a = r.uniform(0, math.pi)
                size = (r.uniform(2.0, 3.5), r.uniform(1.2, 2.2), 0.22)
                if narrow:
                    q = centroid(inner) + (q - centroid(inner)) * 0.3
                    size = (min(size[0], 2.4), min(size[1], 1.6), 0.22)
                db.oriented_box((q.x, q.y, hz * 0.6), (math.cos(a), math.sin(a), r.uniform(-0.4, 0.4)), (0, 0, 1),
                                size, sm)

    # -- prompt 137: oriels, buttresses, portico, turrets, roof monitor -----------

    def pyramid(self, mb, cx, cy, half, z0, z1, mat, half_y=None):
        """A four-sided pyramid (spires, pinnacles) over a square or
        rectangle around (cx, cy)."""
        hy = half if half_y is None else half_y
        base = [Vector((cx - half, cy - hy, z0)), Vector((cx + half, cy - hy, z0)),
                Vector((cx + half, cy + hy, z0)), Vector((cx - half, cy + hy, z0))]
        tip = Vector((cx, cy, z1))
        for i in range(4):
            a, b = base[i], base[(i + 1) % 4]
            m = (a + b) / 2
            out = Vector((m.x - cx, m.y - cy, 0.0)) * (z1 - z0) + Vector((0, 0, max(half, hy)))
            self.poly_face(mb, [a, b, tip], mat, out)

    def dial(self, mb, c, n, r):
        """A clock face: a white disc, a dark ring and two hands, on the
        plane through `c` (3D) facing `n` (2D)."""
        t = Vector((-n.y, n.x, 0.0))
        nn = Vector((n.x, n.y, 0.0))
        up = Vector((0, 0, 1))
        c = Vector(c)
        seg = 16
        ring = [c + (t * math.cos(2 * math.pi * k / seg) + up * math.sin(2 * math.pi * k / seg)) * r
                for k in range(seg)]
        mb.style(kind=3)
        rim = [q + nn * 0.02 for q in ring]
        rim2 = [c + nn * 0.02 + (q - c) * 1.12 for q in ring]
        for k in range(seg):
            self.poly_face(mb, [rim2[k], rim2[(k + 1) % seg], rim[(k + 1) % seg], rim[k]], "Metal", nn)
        mb.style(kind=2)
        self.poly_face(mb, [q + nn * 0.04 for q in ring], "Plaster", nn)
        mb.style(kind=3)
        for ang, ln, w in ((1.1, 0.55, 0.16), (2.6, 0.8, 0.11)):
            d = t * math.cos(ang) + up * math.sin(ang)
            q = c + nn * 0.07 + d * (r * ln / 2)
            mb.oriented_box(q, d, nn, (r * ln, 0.05, w * r / 2.0), "Metal")

    def oriel_row(self):
        """Oriels (Erker) on the street fronts: a box out of the wall from
        the second storey up to under the cornice, glazed on its front and
        sides, on a corbel, with a slab on top."""
        if not self.oriels or self.damage >= 2:
            return
        dep, wide = self.oriels[0], self.oriels[1]
        mb = self.walls
        sm, sk = self.slab_mat
        for e in self.edges:
            if e.role != "street":
                continue
            us, step = self.bays[e.i]
            m = len(us)
            if m < 3:
                continue
            ks = [1, m - 2] if m >= 6 else [m // 2]
            top = self.tops.get(e.i)
            for k in ks:
                u = us[k]
                w = step * wide - 0.35
                z0, z1 = self.level(1) - 0.3, self.roof_z - 0.55
                if top is not None:
                    z1 = min(z1, top.low(u - w / 2, u + w / 2) - 0.4)
                q = e.p2(dep / 2, u)
                if z1 - z0 < 2.5 or self.in_B((q.x, q.y), 1.5):
                    continue
                mb.style(kind=self.wall_kind)
                self.ebox(mb, e, 0.0, dep - 0.12, u - w / 2, u + w / 2, z0, z1, self.wall_mat)
                mb.style(kind=sk)
                self.ebox(mb, e, 0.0, dep * 0.6, u - w / 2 + 0.2, u + w / 2 - 0.2, z0 - 0.7, z0, sm)
                self.ebox(mb, e, 0.0, dep, u - w / 2 - 0.12, u + w / 2 + 0.12, z1, z1 + 0.28, sm)
                body = dep - 0.12
                ww, wh = self.win
                mb.style(kind=0)
                for s in range(1, self.storeys):
                    lev = self.level(s)
                    za, zb = lev + self.sill, min(lev + self.sill + wh, self.level(s + 1) - 0.35)
                    if zb > z1 - 0.2:
                        continue
                    uv = [(SASH + 0.001, 0.0), (SASH + 0.999, 0.0), (SASH + 0.999, 1.0), (SASH + 0.001, 1.0)]
                    self.wquad(mb, e, body + 0.01, u - w / 2 + 0.3, u + w / 2 - 0.3, za, zb, "Glass", 1.0, uvs=uv)
                    if body > 0.6:
                        for uu, sgn in ((u - w / 2 - 0.01, -1.0), (u + w / 2 + 0.01, 1.0)):
                            self.quad(mb, [e.p(0.15, uu, za), e.p(body - 0.15, uu, za), e.p(body - 0.15, uu, zb),
                                           e.p(0.15, uu, zb)], "Glass", e.t3(sgn), uv)

    def buttress_row(self):
        """Buttresses between the window bays of the rich fronts, rising
        above the eaves into pinnacles (neo-gothic)."""
        if not self.buttresses:
            return
        bw, bd, rise = self.buttresses
        mb = self.walls
        sm, sk = self.slab_mat
        for e in self.edges:
            if e.role not in RICH:
                continue
            us, _step = self.bays[e.i]
            if not us:
                continue
            top = self.tops.get(e.i)
            posts = [bw / 2] + [(a + b) / 2 for a, b in zip(us, us[1:])][1::2] + [e.len - bw / 2]
            for u in posts:
                zt = self.roof_z + rise
                q = e.p2(bd / 2, u)
                if self.damage >= 2:
                    zt = top(u) if top is not None else self.level(1)
                elif top is not None and top(u) < self.roof_z - 0.1:
                    zt = top(u)
                elif self.in_B((q.x, q.y), 0.5):
                    zt = self.roof_z - 1.0
                mb.style(kind=self.wall_kind)
                self.ebox(mb, e, 0.0, bd, u - bw / 2, u + bw / 2, 0.0, zt, self.wall_mat)
                if zt >= self.roof_z + rise - 0.01:
                    mb.style(kind=sk)
                    self.ebox(mb, e, -0.05, bd, u - bw / 2, u + bw / 2, zt, zt + 0.25, sm)
                    self.pyramid(mb, q.x, q.y, min(bw, bd) / 2, zt + 0.25, zt + 0.25 + rise * 0.9, sm)

    def portico_build(self):
        """A portico of columns before the middle of the main front: podium
        with steps, columns, entablature and a pediment (classicist)."""
        if not self.portico:
            return
        width, dep, n_st = self.portico
        street = [e for e in self.edges if e.role == "street"]
        if not street:
            return
        e = max(street, key=lambda f: f.len)
        mb = self.walls
        sm, sk = self.slab_mat
        u0, u1 = e.len / 2 - width / 2, e.len / 2 + width / 2
        ztop = self.level(n_st) - 1.8
        mb.style(kind=sk)
        self.ebox(mb, e, 0.0, dep + 0.6, u0 - 0.8, u1 + 0.8, 0.0, 0.55, sm)
        self.ebox(mb, e, 0.0, dep + 0.2, u0 - 0.5, u1 + 0.5, 0.55, 1.0, sm)
        n = max(4, int(width / 3.6 + 0.5) + 1)
        r = self.r
        for k in range(n):
            u = u0 + 0.7 + (width - 1.4) * k / (n - 1)
            zt = ztop
            if self.damage >= 2:
                zt = r.uniform(1.6, ztop * 0.45)
            elif self.damage == 1 and self.in_B((e.p2(dep / 2, u).x, e.p2(dep / 2, u).y), 2.0):
                zt = r.uniform(ztop * 0.4, ztop * 0.8)
            q = e.p2(dep - 0.9, u)
            mb.style(kind=self.wall_kind)
            mb.cylinder((q.x, q.y, 1.0), (q.x, q.y, zt), 0.62, 0.52, seg=10, mat=self.wall_mat, smooth=True)
            mb.style(kind=sk)
            mb.box((q.x, q.y, 1.15), (1.5, 1.5, 0.3), sm)
            if zt >= ztop - 0.01:
                mb.box((q.x, q.y, zt - 0.2), (1.4, 1.4, 0.4), sm)
        if self.damage >= 2:
            return
        if self.damage == 1 and self.in_B((e.p2(dep / 2, e.len / 2).x, e.p2(dep / 2, e.len / 2).y), 3.0):
            return
        mb.style(kind=sk)
        self.ebox(mb, e, 0.0, dep + 0.3, u0 - 0.3, u1 + 0.3, ztop, ztop + 1.8, sm)
        # pediment: a low triangle over the entablature
        zb, zp = ztop + 1.8, ztop + 1.8 + width * 0.16
        um = e.len / 2
        mb.style(kind=self.wall_kind)
        front = [e.p(dep + 0.3, u0 - 0.3, zb), e.p(dep + 0.3, u1 + 0.3, zb), e.p(dep + 0.3, um, zp)]
        self.poly_face(mb, front, self.wall_mat, e.n3())
        back = [e.p(0.0, u0 - 0.3, zb), e.p(0.0, u1 + 0.3, zb), e.p(0.0, um, zp)]
        mb.style(kind=self.roof_kind)
        for a, b, c, d in ((front[0], front[2], back[2], back[0]), (front[2], front[1], back[1], back[2])):
            nrm = (Vector(b) - Vector(a)).cross(Vector(d) - Vector(a))
            if nrm.z < 0:
                nrm = -nrm
            self.poly_face(mb, [a, b, c, d], "Roof", nrm)

    def turret_build(self):
        """Square towers rising out of the house: walls with a column of
        windows on every face, a cornice, a spire and optional clock faces."""
        if not self.turrets:
            return
        mb = self.walls
        rf = self.roof if self.roof is not None else self.walls
        sm, sk = self.slab_mat
        r = self.r
        for x, y, size, top, spire, clock in self.turrets:
            h = size / 2
            zt = top
            if self.damage >= 2:
                zt = min(top, r.uniform(self.level(1) + 1.0, self.level(2) + 1.0))
            elif self.damage == 1 and self.in_B((x, y), h + 2.0):
                zt = top - r.uniform(3.0, 6.0)
            mb.style(kind=self.wall_kind)
            mb.box((x, y, zt / 2), (size, size, zt), self.wall_mat)
            mb.style(kind=0)
            uv = [(SASH + 0.001, 0.0), (SASH + 0.999, 0.0), (SASH + 0.999, 1.0), (SASH + 0.001, 1.0)]
            ww = min(1.3, size * 0.22)
            for nx, ny in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                n2 = Vector((nx, ny))
                t2 = Vector((-ny, nx))
                c = Vector((x, y)) + n2 * (h + 0.01)
                z = self.roof_z + 1.5
                while z + 2.4 < zt - (4.5 if clock else 1.5):
                    pts = [c - t2 * ww / 2, c + t2 * ww / 2]
                    self.quad(mb, [(pts[0].x, pts[0].y, z), (pts[1].x, pts[1].y, z), (pts[1].x, pts[1].y, z + 2.2),
                                   (pts[0].x, pts[0].y, z + 2.2)], "Glass", (nx, ny, 0), uv)
                    z += 4.0
            if zt < top - 0.01:
                continue
            mb.style(kind=sk)
            mb.box((x, y, top + 0.3), (size + 0.6, size + 0.6, 0.6), sm)
            if clock:
                for nx, ny in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                    self.dial(mb, (x + nx * (h + 0.01), y + ny * (h + 0.01), top - 2.4), Vector((nx, ny)),
                              min(1.9, size * 0.3))
            if spire > 0:
                rf.style(kind=self.roof_kind)
                self.pyramid(rf, x, y, h + 0.1, top + 0.6, top + 0.6 + spire, "Roof")

    def monitor_build(self):
        """A glazed roof monitor along Y on a flat roof (machine halls)."""
        if not self.monitor or self.damage >= 2 or self.roof is None:
            return
        ln, wd, ht = self.monitor
        mb = self.roof
        z = self.roof_z
        r = self.r
        pieces = [(-ln / 2, ln / 2)]
        if self.damage == 1 and self.B is not None:
            c = self.B[0]
            pieces = [(-ln / 2, c.y - 12.0), (c.y + 12.0, ln / 2)]
        for ya, yb in pieces:
            if yb - ya < 4.0:
                continue
            mb.style(kind=self.wall_kind)
            mb.box((0.0, (ya + yb) / 2, z + 0.4), (wd, yb - ya, 0.8), self.wall_mat)
            mb.style(kind=0)
            for s in (-1, 1):
                self.quad(mb, [(s * wd / 2 * 0.98, ya + 0.5, z + 0.8), (s * wd / 2 * 0.98, yb - 0.5, z + 0.8),
                               (s * wd / 2 * 0.98, yb - 0.5, z + ht - 0.6), (s * wd / 2 * 0.98, ya + 0.5, z + ht - 0.6)],
                          "Glass", (s, 0, 0), [(SHOP + 0.001, 0.0), (SHOP + 0.999 * (yb - ya) / 6, 0.0),
                                              (SHOP + 0.999 * (yb - ya) / 6, 1.0), (SHOP + 0.001, 1.0)])
            mb.style(kind=3)
            for yy in (ya, yb):
                mb.box((0.0, yy, z + ht / 2), (wd, 0.4, ht), "Metal")
            mb.style(kind=self.roof_kind)
            self.poly_face(mb, [(-wd / 2 - 0.5, ya, z + ht - 0.6), (wd / 2 + 0.5, ya, z + ht - 0.6),
                                (wd / 2 + 0.5, yb, z + ht - 0.6), (-wd / 2 - 0.5, yb, z + ht - 0.6)], "Roof", (0, 0, 1))
            self.poly_face(mb, [(-wd / 2 - 0.5, ya, z + ht - 0.6), (-wd / 2 - 0.5, yb, z + ht - 0.6),
                                (0.0, yb, z + ht), (0.0, ya, z + ht)], "Roof", (-0.5, 0, 1))
            self.poly_face(mb, [(wd / 2 + 0.5, ya, z + ht - 0.6), (wd / 2 + 0.5, yb, z + ht - 0.6),
                                (0.0, yb, z + ht), (0.0, ya, z + ht)], "Roof", (0.5, 0, 1))
        _ = r

    # -- all ----------------------------------------------------------------------------

    def build(self):
        self.openings()
        self.damage_plan()
        for e in self.edges:
            self.facade(e)
        hb, kb = self.plinth_band
        sm, sk = self.slab_mat
        for e in self.edges:
            if e.role == "party":
                continue
            self.band(e, 0.0, max(hb, 0.05), 0.08, "Stone", kb)
            if self.string_course:
                z = self.level(1) - 0.05
                self.band(e, z - 0.25, z, 0.12, sm, sk)
            if self.cornice > 0 and self.roof_type != "flat" and self.damage < 2:
                z = self.roof_z
                self.band(e, z - 0.5, z, self.cornice, sm, sk, ops_cut=False)
            elif self.roof_type == "flat" and self.damage < 2:
                z = self.roof_z
                self.band(e, z - 0.55, z - 0.05, 0.15, sm, sk, ops_cut=False)
        self.balconies()
        self.shop_fascia()
        self.colonnades()
        self.arcade_walk()
        self.passage_tunnel()
        self.oriel_row()
        self.buttress_row()
        self.portico_build()
        if self.roof_type == "flat":
            self.flat_roof()
        else:
            self.sloped_roof()
            self.dormer_row()
            self.hip_dormer_row()
            self.chimney_rows()
        self.turret_build()
        self.monitor_build()
        self.interior()
        self.rubble()


@env_part("city_house")
def city_house(model, name, p, box):
    """House of a perimeter block, palace wing or quad wing (prompt 134),
    one variant = one damage level (`damage` 0 / 1 / 2).

    Plan: `plan` ("rect" | "square" | "corner" | "wedge" | "arc"), `chamfer`
    (corner, m), `angle` / `depth` / `tip` (wedge), `radius` / `depth` /
    `chord` / `facets` (arc), `front_role` / `back_role` (rect: roles of +X / -X).
    Storeys: `storey_hs` (list of storey heights from the ground floor),
    `plinth`. Walls: `wall` ("Stone"), `wall_kind` (1 ashlar), `wall_t`,
    `party_wall` ([slot, kind] of the fire walls, Plaster 0), `slab`
    ([slot, kind] of slabs, sills, bands), `inner_kind`. Openings: `bay`
    (3.0 m), `bay_margin`, `window` ([w, h] street side), `window_court`,
    `sill`, `ground` ("shops" | "flats" | "arcade"), `shop`, `door`,
    `passage` ([w, h]: a carriage passage through the middle, rect),
    `shutters`, `streaks`. Fronts: `balconies` (storey indices with
    continuous balconies on street fronts), `balcony_depth`, `fascia`,
    `cornice` (projection), `string_course`, `plinth_band`, `colonnade`
    ([depth, storeys] before `front` edges). Roof: `roof` ("mansard" |
    "hip" | "flat"), `roof_kind`, `mansard` ([inset, height]), `deck`
    ([inset, rise]), `dormers`, `chimneys` (pots per stack), `pitch` (hip),
    `parapet` (flat). Damage: `burnt`. `seed`, `damage`. Prompt 141:
    `arcade` ([depth, arch width]: round arches on the ground floor of the
    street fronts with an arcade walk behind them, its back wall `depth`
    behind the street face with shop windows and doors), `hip_dormers`
    (a dormer over every n-th window bay of a hip roof's street slopes).
    Prompt 144: `louvres` (louvred shutters folded back beside the windows
    and balcony doors, a closed pair on shut windows; Wood UV 1104),
    `rustic` (height in m up to which the outer walls are ashlar: a
    rusticated ground floor), `balcony_span` (single balconies of this
    width on the window bays instead of continuous ones), `hip_cap` (a flat
    cap over what a hip roof leaves open by the party walls).
    """
    h = CityHouse(model, name, p, box)
    h.build()
    h.finish()
    model.part_props.setdefault(name, {})["door_height_m"] = h.door[1]
