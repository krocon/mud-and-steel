"""Buildings of a Dutch polder land around 1944 (prompt 151): the windmill
(a gallery mill with a brick base, a thatched octagonal body, a turning
cap and four lattice sails; variant `Polder`, a small thatched drainage
mill that stands on the ground), the lock (a brick chamber with mitre gates
and a fixed bridge across it), the weir (piers with sluice gates and a
service bridge) and the steam pumping station (a brick engine house with a
tall chimney). The polder farm and the narrow gabled town houses are
`house` blueprints (kit/buildings.py; `neck_gable` added for the second
gable form).

Building types, not copies: no real mill, lock or pumping station is
reproduced; sizes are judgement values after the sources named in
data/catalog/neutral.toml. The sails of an intact mill are a part of their
own (`<Variant>_Sails`, its pivot on the hub, the windshaft along Y) that
the presentation turns (godot/scenes/world/windmill.gd). Lock and weir are
bridges of their own kind (a deck across the canal along Y, extras
`deck_height_m`, `span_m`, `deck_width_m` like the bridges of
kit/buildings.py); they cannot be destroyed and have no damage stages.
"""

import math

from .buildings import House, house as _house
from .env import Box, env_part, rng
from .registry import Params

BRICK = 3        # Stone kind 3: brick
ASHLAR = 1       # Stone kind 1: dressed stone
THATCH = 2       # Roof kind 2: thatch
WHITE = 2        # Paint kind 2: white
DARK_WOOD = 2    # Wood kind 2: creosote


def _octagon(r, z, phase=math.pi / 8):
    return [(r * math.cos(phase + k * math.pi / 4), r * math.sin(phase + k * math.pi / 4), z) for k in range(8)]


def _frustum(mb, z0, z1, r0, r1, mat, kind=0):
    """An octagonal frustum (flat faces, a flat cap at both ends)."""
    mb.style(kind=kind)
    mb.loft([_octagon(r0, z0), _octagon(r1, z1)], mat)


def _beam(mb, a, b, w, h, mat):
    """Box beam from point `a` to point `b`, `w` across, `h` high."""
    ax, ay, az = a
    bx, by, bz = b
    dx, dy, dz = bx - ax, by - ay, bz - az
    length = math.sqrt(dx * dx + dy * dy + dz * dz)
    if length < 1e-6:
        return
    # A side axis perpendicular to the beam and as horizontal as possible.
    side = (-dy, dx, 0.0) if abs(dx) + abs(dy) > 1e-6 else (1.0, 0.0, 0.0)
    mb.oriented_box(((ax + bx) / 2, (ay + by) / 2, (az + bz) / 2), (dx, dy, dz), side, (length, w, h), mat)


def _rubble(mb, r, cx, cy, sx, sy, height, n=5, mat="Stone", kind=BRICK):
    mb.style(kind=kind)
    for _ in range(n):
        w = r.uniform(0.6, 1.4) * sx / 2
        d = r.uniform(0.6, 1.4) * sy / 2
        h = r.uniform(0.4, 1.0) * height
        mb.oriented_box((cx + r.uniform(-sx / 3, sx / 3), cy + r.uniform(-sy / 3, sy / 3), h / 2),
                        (math.cos(r.uniform(0, 3)), math.sin(r.uniform(0, 3)), 0.0), (0, 0, 1), (w, h, d), mat)


# -- windmill -------------------------------------------------------------------------


def _sail(mb, hub, angle, radius, inner, width, broken=1.0):
    """One sail in the X-Z plane at y = hub[1]: the stock from the hub out
    to `radius` (shortened by `broken`), the lattice on its leading side
    from `inner` out: three long bars and cross bars every 0.8 m."""
    hx, hy, hz = hub
    ca, sa = math.cos(angle), math.sin(angle)
    tip = radius * broken
    mb.style(kind=WHITE)
    _beam(mb, (hx, hy, hz), (hx + ca * tip, hy, hz + sa * tip), 0.34, 0.34, "Paint")
    if tip <= inner + 0.5:
        return
    # leading side: perpendicular to the stock in the sail plane
    px, pz = -sa, ca
    mb.style(kind=0)
    for f in (0.12, 0.55, 1.0):
        off = width * f
        a = (hx + ca * inner + px * off, hy - 0.1, hz + sa * inner + pz * off)
        b = (hx + ca * tip + px * off, hy - 0.1, hz + sa * tip + pz * off)
        _beam(mb, a, b, 0.12, 0.12, "Wood")
    n = int((tip - inner) / 0.8)
    for k in range(n + 1):
        d = inner + (tip - inner) * k / max(n, 1)
        a = (hx + ca * d, hy - 0.1, hz + sa * d)
        b = (hx + ca * d + px * width, hy - 0.1, hz + sa * d + pz * width)
        _beam(mb, a, b, 0.07, 0.07, "Wood")
    # the narrow board on the trailing side
    a = (hx + ca * inner - px * 0.35, hy - 0.05, hz + sa * inner - pz * 0.35)
    b = (hx + ca * tip - px * 0.35, hy - 0.05, hz + sa * tip - pz * 0.35)
    _beam(mb, a, b, 0.5, 0.05, "Wood")


def _sails(mb, hub, radius, inner, width, damage, r):
    """The four sails; damaged: the upper right one gone, the upper left
    broken short."""
    for k in range(4):
        angle = math.pi / 4 + k * math.pi / 2
        broken = 1.0
        if damage == 1:
            if k == 0:
                continue
            if k == 1:
                broken = 0.45
        _sail(mb, hub, angle, radius, inner, width, broken)
    # the hub: the end of the windshaft with the stocks' poll end
    mb.style(kind=DARK_WOOD)
    mb.cylinder((hub[0], hub[1] + 0.6, hub[2]), (hub[0], hub[1] - 0.5, hub[2]), 0.55, seg=8, mat="Wood")


def _cap(mb, z0, length, width, height, y_front, kind=THATCH):
    """A boat-shaped cap: rings of a pointed arch across X lofted along Y."""
    rings = []
    steps = 6
    for i in range(steps + 1):
        t = i / steps
        y = y_front + length * t
        # narrower at both ends
        s = 0.72 + 0.28 * math.sin(math.pi * t)
        w = width / 2 * s
        hh = height * (0.8 + 0.2 * math.sin(math.pi * t))
        ring = []
        for j in range(7):
            a = math.pi * j / 6
            ring.append((-math.cos(a) * w, y, z0 + math.sin(a) ** 0.8 * hh))
        rings.append(ring)
    mb.style(kind=kind)
    mb.loft(rings, "Roof")


@env_part("windmill")
def windmill(model, name, p, box):
    """A Dutch windmill (prompt 151). `kind` "gallery" (default): a gallery
    mill: a brick base of two storeys (octagonal, 10.4 m across), the stage
    round it at 7.2 m, the thatched octagonal body to 18.6 m, the boat cap
    to 21.6 m, four lattice sails of 12 m (24 m across) on a hub at 20 m in
    front of the cap (-Y) and the tail with the winding wheel down to the
    stage at the back (+Y). "polder": a drainage mill that stands on the
    ground: a low brick plinth, the thatched body to 12.6 m, the cap to
    14.6 m, sails of 10 m on a hub at 13.6 m (their tips pass 3.6 m above
    the ground), the tail down to the ground. Built in meters (unfitted).
    `damage` 1: a sail gone, one broken, the cap and body holed, the stage
    broken in places, sails and planks on the ground; 2: the brick base as
    a broken stump (the polder mill: its plinth and a stub of the body),
    the burnt cap and the sails lying on the ground. The sails of the intact
    and damaged mill are `<name>_Sails` (pivot on the hub); the intact ones
    turn in the game. Parameters: `seed`."""
    r = rng(p.get("seed", 1))
    dmg = p.get("damage", 0)
    polder = p.get("kind", "gallery") == "polder"
    h = House(model, name, p, box, "Stone", BRICK)
    walls, roof, floor = h.walls, h.roof, h.floor
    if polder:
        plinth, body0, body1, r0, r1 = 1.2, 1.2, 12.6, 4.3, 2.5
        cap_z, cap_h, cap_l, cap_w = 12.4, 2.2, 5.8, 4.4
        hub = (0.0, -3.4, 13.6)
        radius, inner, width = 10.0, 1.6, 1.8
    else:
        plinth, body0, body1, r0, r1 = 7.2, 7.4, 18.6, 5.0, 3.0
        cap_z, cap_h, cap_l, cap_w = 18.4, 3.0, 7.0, 5.4
        hub = (0.0, -4.2, 20.0)
        radius, inner, width = 12.0, 2.0, 2.2
    base_r = r0 + 0.6
    # the brick base (gallery mill: two storeys; polder mill: a plinth)
    if dmg < 2:
        _frustum(walls, 0.0, plinth, base_r, base_r - (0.4 if not polder else 0.0), "Stone", BRICK)
        walls.style(kind=ASHLAR)
        walls.loft([_octagon(base_r + 0.08, plinth - 0.25), _octagon(base_r + 0.08, plinth)], "Stone")
    else:
        # a broken stump of the base
        top = (4.6 if not polder else 1.2)
        for k in range(8):
            a0 = math.pi / 8 + k * math.pi / 4
            a1 = a0 + math.pi / 4
            zt = top * r.uniform(0.45, 1.0)
            p0 = (base_r * math.cos(a0), base_r * math.sin(a0))
            p1 = (base_r * math.cos(a1), base_r * math.sin(a1))
            cx, cy = (p0[0] + p1[0]) / 2 * 0.93, (p0[1] + p1[1]) / 2 * 0.93
            ln = math.hypot(p1[0] - p0[0], p1[1] - p0[1])
            walls.style(kind=BRICK)
            walls.oriented_box((cx, cy, zt / 2), (p1[0] - p0[0], p1[1] - p0[1], 0.0), (0, 0, 1),
                               (ln, zt, 0.7), "Stone")
        h.debris.style(kind=0)
        _rubble(h.debris, r, 0.0, 0.0, base_r * 1.4, base_r * 1.4, 1.6, n=6)
        # the cap fallen beside the stump, burnt
        h.debris.style(kind=3)
        h.debris.oriented_box((base_r + 1.0, 1.0, 0.9), (0.8, 0.6, 0.0), (0, 0, 1), (cap_l, 1.8, cap_w * 0.8), "Wood")
        # the sails lying on the ground
        for k in range(3):
            sx, sy = -base_r - 0.6 - k * 1.2, -3.0 + k * 2.6
            _beam(h.debris, (sx, sy, 0.25), (sx + 0.4, sy + base_r * 1.6 * (1 - 2 * (k % 2)) * 0.5, 0.4),
                  0.34, 0.34, "Paint")
        h.finish()
        _mill_props(model, name, hub, radius, polder)
        return
    # door and small windows in the base
    walls.style(kind=DARK_WOOD)
    walls.box((base_r - 0.15, 0.0, 1.15), (0.35, 1.3, 2.3), "Wood")
    if not polder:
        walls.style(kind=0)
        for k, z in ((2, 1.6), (5, 1.6), (0, 4.8), (3, 4.8), (6, 4.8)):
            a = k * math.pi / 4
            c = (base_r * 0.93 - 0.1, 0.0)
            x, y = c[0] * math.cos(a), c[0] * math.sin(a)
            walls.oriented_box((x, y, z), (math.cos(a), math.sin(a), 0.0), (0, 0, 1), (0.2, 1.0, 0.8), "Glass")
        # the stage: an octagonal deck on struts, a rail round it
        floor.style(kind=0)
        ring_out = _octagon(r0 + 2.6, plinth)
        ring_in = _octagon(r0 - 0.2, plinth)
        for k in range(8):
            if dmg == 1 and k in (2, 3):
                continue
            j = (k + 1) % 8
            quad_top = [ring_in[k], ring_out[k], ring_out[j], ring_in[j]]
            top = [(x, y, z + 0.22) for x, y, z in quad_top]
            floor.loft([quad_top, top], "Wood")
        for k in range(8):
            a = math.pi / 8 + k * math.pi / 4
            ox, oy = math.cos(a), math.sin(a)
            _beam(floor, (ox * base_r, oy * base_r, plinth - 2.0), (ox * (r0 + 2.4), oy * (r0 + 2.4), plinth - 0.05),
                  0.22, 0.22, "Wood")
            if dmg == 1 and k in (2, 3):
                continue
            # rail posts and the rail
            floor.box((ox * (r0 + 2.45), oy * (r0 + 2.45), plinth + 0.6), (0.12, 0.12, 1.0), "Wood")
            b = math.pi / 8 + (k + 1) * math.pi / 4
            _beam(floor, (ox * (r0 + 2.45), oy * (r0 + 2.45), plinth + 1.05),
                  (math.cos(b) * (r0 + 2.45), math.sin(b) * (r0 + 2.45), plinth + 1.05), 0.08, 0.1, "Wood")
    # the thatched body with dark corner posts
    _frustum(roof, body0, body1, r0, r1, "Roof", THATCH)
    walls.style(kind=DARK_WOOD)
    for k in range(8):
        a = math.pi / 8 + k * math.pi / 4
        _beam(walls, (math.cos(a) * (r0 + 0.05), math.sin(a) * (r0 + 0.05), body0),
              (math.cos(a) * (r1 + 0.05), math.sin(a) * (r1 + 0.05), body1), 0.22, 0.22, "Wood")
    # windows in the body and the stage door (gallery mill)
    walls.style(kind=0)
    for k, f in ((1, 0.35), (4, 0.55), (6, 0.25)):
        a = k * math.pi / 4
        rr = r0 + (r1 - r0) * f - 0.05
        z = body0 + (body1 - body0) * f
        walls.oriented_box((rr * math.cos(a), rr * math.sin(a), z), (math.cos(a), math.sin(a), 0.0), (0, 0, 1),
                           (0.25, 0.9, 0.7), "Glass")
    if dmg == 1:
        # shell holes in the thatch and a burnt patch
        roof.style(kind=3)
        for k in (2, 5):
            a = k * math.pi / 4
            rr = (r0 + r1) / 2 + 0.05
            z = (body0 + body1) / 2 + r.uniform(-2, 2)
            roof.oriented_box((rr * math.cos(a), rr * math.sin(a), z), (math.cos(a), math.sin(a), 0.0), (0, 0, 1),
                              (0.3, 1.4, 1.6), "Wood")
    # the cap (turning on the body) and the windshaft
    cap_front = hub[1] + 0.8
    _cap(roof, cap_z, cap_l, cap_w, cap_h, cap_front)
    walls.style(kind=DARK_WOOD)
    walls.cylinder((0.0, cap_front + 2.0, hub[2] - 0.3), (0.0, hub[1] + 0.3, hub[2]), 0.32, seg=8, mat="Wood")
    # the tail (staart) and the winding wheel at its foot
    foot_y = cap_front + cap_l + (2.6 if not polder else 3.8)
    foot_z = plinth + 0.6 if not polder else 0.4
    walls.style(kind=DARK_WOOD)
    _beam(walls, (0.0, cap_front + cap_l - 0.8, cap_z + 0.5), (0.0, foot_y, foot_z), 0.3, 0.3, "Wood")
    for sx in (-1, 1):
        _beam(walls, (sx * 1.6, cap_front + cap_l - 1.5, cap_z + 0.2), (sx * 0.1, foot_y - 1.0, foot_z + 1.4),
              0.18, 0.18, "Wood")
    ring = [(0.0, foot_y + 1.0 * math.cos(2 * math.pi * k / 10), foot_z + 1.1 + 1.0 * math.sin(2 * math.pi * k / 10))
            for k in range(11)]
    for a, b in zip(ring, ring[1:]):
        _beam(walls, a, b, 0.1, 0.12, "Wood")
    # the sails
    sails = model.mb(f"{name}_Sails", parent=name, pivot=hub)
    _sails(sails, hub, radius, inner, width, dmg, r)
    if dmg == 1:
        # broken sail pieces and planks on the ground
        _beam(h.debris, (-base_r - 1.0, -2.0, 0.2), (-base_r - 1.5, 3.5, 0.35), 0.34, 0.34, "Paint")
        _beam(h.debris, (base_r + 0.5, -1.5, 0.15), (base_r + 1.2, 2.5, 0.2), 1.8, 0.1, "Wood")
        _rubble(h.debris, r, base_r + 1.5, 2.0, 2.0, 2.0, 0.6, n=3)
    h.finish()
    _mill_props(model, name, hub, radius, polder)


def _mill_props(model, name, hub, radius, polder):
    props = model.part_props.setdefault(name, {})
    props["door_height_m"] = 2.3
    props["mill_hub_m"] = [round(hub[0], 3), round(hub[1], 3), round(hub[2], 3)]
    props["mill_radius_m"] = radius
    props["mill_kind"] = "polder" if polder else "gallery"


# -- lock and weir ------------------------------------------------------------------


def _railings(rails, half_x, L, deck_z, posts_every=2.0, mat="Paint", kind=WHITE):
    rails.style(kind=kind)
    n = max(2, int(L / posts_every) + 1)
    for s in (-1, 1):
        for i in range(n):
            y = -L / 2 + 0.1 + (L - 0.2) * i / (n - 1)
            rails.box((s * half_x, y, deck_z + 0.55), (0.1, 0.1, 1.1), mat)
        rails.box((s * half_x, 0, deck_z + 1.05), (0.12, L, 0.1), mat)
        rails.box((s * half_x, 0, deck_z + 0.55), (0.06, L, 0.08), mat)


@env_part("lock")
def lock(model, name, p, box):
    """A canal lock (prompt 151): a brick chamber 12 m wide between walls
    2 m thick along X (44 m with the wing walls), a pair of wooden mitre
    gates near each end with white balance beams over the walls, bollards
    on the stone coping, and a fixed single-lane bridge (deck 3.6 m wide,
    white railings) across the middle of the chamber along Y, as long as
    the box (20 m: the chamber and 4 m of wall on each side). `deck` = deck
    top above the base (default 3.2); the walls stand from the base (the
    canal bed) to 0.3 m under the deck. No damage stages (a lock is not
    destroyed). Parameters: `seed`."""
    model.group(name)
    p.get("seed", 1)
    L = box.length
    deck_z = p.get("deck", 3.2)
    half_ch = 6.0
    wall_t = 2.0
    half_len = 20.0
    piers = model.mb(f"{name}_Pier", parent=name)
    deck = model.mb(f"{name}_Deck", parent=name)
    rails = model.mb(f"{name}_Rail", parent=name)
    top = deck_z - 0.3
    for s in (-1, 1):
        y = s * (half_ch + wall_t / 2)
        piers.style(kind=BRICK)
        piers.box((0.0, y, top / 2), (2 * half_len, wall_t, top), "Stone")
        piers.style(kind=ASHLAR)
        piers.box((0.0, y, top + 0.12), (2 * half_len + 0.2, wall_t + 0.2, 0.24), "Stone")
        # wing walls flaring out at both ends
        for e in (-1, 1):
            x0 = e * half_len
            piers.style(kind=BRICK)
            piers.oriented_box((x0 + e * 2.3, y + s * 0.6, top / 2), (e * 0.94, s * 0.34, 0.0), (0, 0, 1),
                               (5.0, top, wall_t), "Stone")
        # bollards
        piers.style(kind=3)
        for x in (-15.0, -5.0, 5.0, 15.0):
            piers.cylinder((x, y - s * 0.5, top + 0.24), (x, y - s * 0.5, top + 0.85), 0.22, seg=8, mat="Metal")
    # mitre gates: two leaves meeting upstream in a shallow V, balance beams
    for e in (-1, 1):
        xg = e * 15.5
        for s in (-1, 1):
            heel = (xg, s * half_ch, 0.0)
            mitre = (xg + e * 1.9, 0.0, 0.0)
            piers.style(kind=DARK_WOOD)
            _beam(piers, (heel[0], heel[1], 0.2), (mitre[0], mitre[1], 0.2), 0.45, 0.4, "Wood")
            dx, dy = mitre[0] - heel[0], mitre[1] - heel[1]
            ln = math.hypot(dx, dy)
            piers.oriented_box(((heel[0] + mitre[0]) / 2, (heel[1] + mitre[1]) / 2, top / 2 + 0.1), (dx, dy, 0.0),
                               (0, 0, 1), (ln, top - 0.2, 0.4), "Wood")
            # the walkway plank on the gate and the balance beam over the wall
            piers.style(kind=1)
            piers.oriented_box(((heel[0] + mitre[0]) / 2, (heel[1] + mitre[1]) / 2, top + 0.1), (dx, dy, 0.0),
                               (0, 0, 1), (ln, 0.1, 0.7), "Wood")
            deck.style(kind=WHITE)
            _beam(deck, (heel[0] + e * 0.4, heel[1], top + 0.75), (heel[0] + e * 0.9 + e * 5.5, heel[1] + s * 2.6,
                                                                  top + 0.95), 0.3, 0.3, "Paint")
    # the bridge across the chamber
    deck.style(kind=0)
    deck.box((0.0, 0.0, deck_z - 0.12), (3.6, L, 0.24), "Wood")
    deck.style(kind=1)
    for x in (-1.3, 0.0, 1.3):
        deck.box((x, 0.0, deck_z - 0.45), (0.3, L - 1.0, 0.45), "Metal")
    _railings(rails, 1.85, L, deck_z)
    model.part_props[name] = {"deck_height_m": round(deck_z, 3), "span_m": round(L, 3), "deck_width_m": 3.5}


@env_part("weir")
def weir(model, name, p, box):
    """A weir across a canal (prompt 151): along Y (the box's length, 28 m)
    brick piers 1.6 m thick every 5.6 m with stone caps, between them
    wooden sluice gates (Schützen) in steel frames, half raised, a white
    footbridge (deck 3 m wide) on the piers and the hoisting racks with
    their wheels above every gate; the water falls under the gates (the
    map's water). `deck` = deck top above the base (default 3.4). No damage
    stages. Parameters: `seed`."""
    model.group(name)
    p.get("seed", 1)
    L = box.length
    deck_z = p.get("deck", 3.4)
    piers = model.mb(f"{name}_Pier", parent=name)
    deck = model.mb(f"{name}_Deck", parent=name)
    rails = model.mb(f"{name}_Rail", parent=name)
    bays = 5
    pier_t = 1.6
    span = (L - pier_t) / bays
    top = deck_z - 0.3
    for k in range(bays + 1):
        y = -L / 2 + pier_t / 2 + k * span
        piers.style(kind=BRICK)
        piers.box((0.0, y, top / 2), (4.2, pier_t, top), "Stone")
        piers.style(kind=ASHLAR)
        # cutwaters upstream (-X) and the cap
        piers.oriented_box((-2.4, y, top / 2), (0.7071, 0.7071, 0.0), (0, 0, 1), (1.13, top, 1.13), "Stone")
        piers.box((0.0, y, top + 0.1), (4.4, pier_t + 0.15, 0.2), "Stone")
    for k in range(bays):
        yc = -L / 2 + pier_t + span * (k + 0.5) - pier_t / 2
        w = span - pier_t
        # the gate: planks in a steel frame, raised so that the water runs under it
        piers.style(kind=DARK_WOOD)
        piers.box((-0.4, yc, top * 0.6), (0.25, w, top * 0.55), "Wood")
        piers.style(kind=3)
        for sy in (-1, 1):
            piers.box((-0.4, yc + sy * (w / 2 - 0.08), top * 0.6), (0.3, 0.12, top * 0.7), "Metal")
        # the hoist: two racks and a wheel over the deck
        for sy in (-0.45, 0.45):
            piers.box((-0.4, yc + sy, deck_z + 0.9), (0.12, 0.12, 1.8), "Metal")
        piers.cylinder((-0.2, yc, deck_z + 1.6), (-0.6, yc, deck_z + 1.6), 0.45, seg=10, mat="Metal")
    # the footbridge on the piers
    deck.style(kind=0)
    deck.box((0.6, 0.0, deck_z - 0.1), (3.0, L, 0.2), "Wood")
    deck.style(kind=1)
    deck.box((0.6, 0.0, deck_z - 0.35), (2.6, L, 0.3), "Metal")
    _railings(rails, 1.0, L, deck_z, mat="Paint", kind=WHITE)
    rails.style(kind=WHITE)
    for y in (-L / 2 + 0.2, L / 2 - 0.2):
        rails.box((2.1, y, deck_z + 0.55), (0.1, 0.1, 1.1), "Paint")
    _railings(rails, 2.1, L, deck_z)
    model.part_props[name] = {"deck_height_m": round(deck_z, 3), "span_m": round(L, 3), "deck_width_m": 3.0}


# -- pumping station ------------------------------------------------------------------


@env_part("pump_house")
def pump_house(model, name, p, box):
    """A steam pumping station (gemaal) of about 1900 (prompt 151): the
    engine house built by `house` in the front of the box (`body` = [length,
    height], default [box length - 4.5, 11]; every other parameter passes
    to `house`), a square brick chimney as high as the box on a plinth at
    the back (+Y) and the stone head of the outlet culvert at the front
    (-Y). The damaged chimney is broken off at two thirds, the ruined one
    stands as a stump."""
    body_l, body_h = p.get("body", [box.length - 4.5, 11.0])
    inner = {k: p.get(k) for k in list(p.t) if k not in ("part", "body")}
    _house(model, name, Params(inner, p.where), Box(body_l, box.width, body_h))
    shift = (box.length - body_l) / 2
    for part in model.variant_parts(name):
        for v in model.parts[part]["mb"].bm.verts:
            v.co.y -= shift
    dmg = inner.get("damage", 0)
    r = rng(inner.get("seed", 1))
    walls = model.mb(f"{name}_Walls", parent=name)
    top = box.height if dmg == 0 else box.height * 0.66 if dmg == 1 else 4.5
    cx, cy = box.hw - 2.4, box.hl - 1.7
    walls.style(kind=BRICK)
    walls.box((cx, cy, 1.0), (2.9, 2.9, 2.0), "Stone")
    walls.cylinder((cx, cy, 2.0), (cx, cy, top), 1.6, 1.15 if dmg == 0 else 1.3, seg=4,
                   mat="Stone", smooth=False, phase=math.pi / 4)
    if dmg == 0:
        walls.style(kind=ASHLAR)
        walls.cylinder((cx, cy, top - 0.7), (cx, cy, top), 1.3, 1.3, seg=4, mat="Stone",
                       smooth=False, phase=math.pi / 4)
    else:
        deb = model.mb(f"{name}_Debris", parent=name)
        _rubble(deb, r, cx - 2.5, cy - 2.0, 3.0, 3.0, 1.2, n=4)
    # the outlet head at the front
    walls.style(kind=ASHLAR)
    walls.box((0.0, -box.hl + 0.6, 0.6), (5.0, 1.2, 1.2), "Stone")
