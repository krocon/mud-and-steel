#!/usr/bin/env python3
"""Writes the demo battle `data/battles/bocage_front/assault.toml` (prompt 248).

A front runs north to south across `bocage_front`: the Germans (player 0)
in the west attack the Soviets (player 1, passive computer) dug in in the
east. Every unit is its own group, so the script can turn each one towards
the enemy at the start (a short move), give it its own target in the
advance (the lines keep their shape) and spread the barrages along the
Soviet works. Places avoid trees, hedges, houses, roads, trenches, wire
and each other (`free_spot`).

Prompt 249 makes it one-sided on purpose: the German attack of 248 holds
the north and the middle of the front (y <= 350); 100 more tanks stand in
the south-west, break through the narrow corridor of the map in the south
from 180 s (two files, released so that they reach its mouth evenly
spaced), gather in two staging areas behind its exit and attack north in
companies of ten on three axes behind the Soviet lines; five more StuG III
G go with the infantry; bombers lay carpets along the Soviet tank front
from north to south and recon aircraft circle over the Soviet side (free
sorties of the script); the Soviet counterattack waits for the bombing.

    python3 tools/battle_bocage_front.py [--units=<csv>]

`--units` also writes side, kind, x, y of every unit (for a plan picture).
Run it again after changing the map or the roster; docs/MISSIONS.md.
"""

import csv
import math
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MAP = ROOT / "data/maps/bocage_front"
SKETCH = ROOT / "data/map_sketches/bocage_front.toml"
OUT = ROOT / "data/battles/bocage_front/assault.toml"

# The front: from the forest edge in the north to the south edge.
NORTH, SOUTH = -100.0, 440.0
# Prompt 249: the German attack of 248 holds y <= DE_SOUTH; the strip south
# of the hedgerow at y = 360 belongs to the breakthrough.
DE_SOUTH = 350.0
# The breakthrough corridor (map sketch): open between the hedgerow banks
# at y = 404 and 436 from the closing bank at x = 64 to x = 250; two files.
LANES = (414, 426)
CORRIDOR_IN_X, CORRIDOR_OUT_X = 64, 250
# Units keep out of the corridor and its mouths.
KEEP_OUT = (40, 396, 386, 444)  # x0, y0, x1, y1 (to the staging areas)


def load_obstacles():
    """(x, y, radius) of every map object that units must keep clear of."""
    out = []
    with open(MAP / "objects.csv") as f:
        rows = [line for line in f if not line.startswith("#")]
    for row in csv.DictReader(rows):
        x, y = int(row["x_mm"]) / 1000, int(row["y_mm"]) / 1000
        kind = row["kind"]
        if kind == "env_hedge":
            r = 3.5
        elif kind.startswith("env_tree"):
            r = 6.0  # the crown, not only the trunk
        elif kind.startswith("env_wall"):
            r = 4.0
        elif kind.startswith("env_fence"):
            r = 2.0
        elif kind in ("env_hay_bale", "env_cart_wood"):
            r = 3.5
        elif kind == "env_shed_wood":
            r = 7.0
        else:
            r = 11.0  # houses, church, barn
        out.append((x, y, r))
    return out


def seg_dist(p, a, b):
    ax, ay = a
    bx, by = b
    dx, dy = bx - ax, by - ay
    n = dx * dx + dy * dy
    t = 0.0 if n == 0 else max(0.0, min(1.0, ((p[0] - ax) * dx + (p[1] - ay) * dy) / n))
    return math.hypot(p[0] - ax - t * dx, p[1] - ay - t * dy)


def line_dist(p, pts):
    if len(pts) == 1:
        return math.hypot(p[0] - pts[0][0], p[1] - pts[0][1])
    return min(seg_dist(p, pts[i], pts[i + 1]) for i in range(len(pts) - 1))


SK = tomllib.loads(SKETCH.read_text())
MT = tomllib.loads((MAP / "map.toml").read_text())
ROADS = [([tuple(p) for p in r["points_m"]], r["width_m"] / 2) for r in SK["road"]]
WORKS = [(w["kind"], [tuple(p) for p in w["points_m"]]) for w in MT.get("field_work", [])]
OBSTACLES = load_obstacles()
PLACED = []  # (x, y, r)


def blocked(p, r, kind):
    for x, y, orad in OBSTACLES:
        if abs(p[0] - x) < 20 and math.hypot(p[0] - x, p[1] - y) < r + orad:
            return True
    for pts, half in ROADS:
        if line_dist(p, pts) < half + r:
            return True
    for wk, pts in WORKS:
        if wk == "wire":
            if line_dist(p, pts) < r + 2.5:
                return True
        elif kind != "inf" and line_dist(p, pts) < r + 4.0:
            return True
    for x, y, orad in PLACED:
        if math.hypot(p[0] - x, p[1] - y) < r + orad:
            return True
    x0, y0, x1, y1 = KEEP_OUT
    if x0 - r < p[0] < x1 + r and y0 - r < p[1] < y1 + r:
        return True
    return not (-490 < p[0] < 490 and -120 < p[1] < 490)


def free_spot(x, y, r, kind):
    """The free spot nearest to (x, y), searched outwards on a 1 m ring."""
    for ring in range(0, 40):
        steps = max(1, ring * 6)
        for k in range(steps):
            a = 2 * math.pi * k / steps
            p = (round(x + ring * math.cos(a)), round(y + ring * math.sin(a)))
            if not blocked(p, r, kind):
                PLACED.append((p[0], p[1], r))
                return p
    raise SystemExit(f"no free spot near ({x}, {y})")


def spread(n, north=NORTH, south=SOUTH):
    """n positions evenly along the front."""
    step = (south - north) / n
    return [north + step * (k + 0.5) for k in range(n)]


# (catalog id, kind, radius m). Kind: tank, gun (direct fire), art
# (indirect), inf.
UNITS = []  # dicts: name, owner, unit, kind, pos, face, advance, role


def add(owner, unit, kind, r, x, y, role, face=True):
    p = free_spot(x, y, r, kind)
    side = "de" if owner == 0 else "su"
    name = f"{side}_{role}_{sum(1 for u in UNITS if u['owner'] == owner and u['role'] == role) + 1:02d}"
    UNITS.append({"name": name, "owner": owner, "unit": unit, "kind": kind, "pos": p, "face": face, "role": role})
    return UNITS[-1]


def cycle(ids, n):
    return [ids[k % len(ids)] for k in range(n)]


# --- German side (west) -------------------------------------------------------
# Line 1 of the tanks 150 m west of the fields, line 2 35 m behind it,
# staggered; the rifle squads behind the tanks, HMGs and anti-tank teams
# beside them; anti-tank guns in front; mortars, rocket launchers and
# howitzers far back. Prompt 249: all of it north of y = 350; five more
# StuG III G behind the rifle squads go with the infantry.
def de_spread(n, north=NORTH):
    return spread(n, north, DE_SOUTH)


line1 = cycle(["de_pz4_h", "de_panther_g", "de_pz4_h", "de_stug3_g", "de_pz4_h", "de_tiger1_e", "de_pz4_h"], 28)
for y, unit in zip(de_spread(28), line1):
    add(0, unit, "tank", 5.5, -150, y, "tank1")
line2 = cycle(["de_stug3_g", "de_jgdpz38t", "de_stug3_g", "de_jgdpz4", "de_pz4_70v", "de_stug3_g", "de_tiger2", "de_jgdpz38t", "de_panther_g"], 28)
off = (DE_SOUTH - NORTH) / 56
for y, unit in zip(de_spread(28), line2):
    add(0, unit, "tank", 5.5, -190, y + off, "tank2")
for y in de_spread(8):
    add(0, "de_pak40", "gun", 4.5, -128, y + off, "pak")
for y in de_spread(24):
    add(0, "de_inf_rifle_squad", "inf", 5.0, -222, y, "rifles")
for y in spread(4, 20, 330):
    add(0, "de_inf_engineer", "inf", 5.0, -240, y, "engineers")
for y in de_spread(6):
    add(0, "de_inf_at", "inf", 3.0, -208, y + off, "panzerschreck")
for y in de_spread(6):
    add(0, "de_inf_hmg_team", "inf", 3.5, -165, y + off, "hmg")
for y in de_spread(6):
    add(0, "de_inf_mortar_medium", "inf", 3.5, -178, y, "mortars", face=False)
for y in spread(5, -40, 330):
    add(0, "de_stug3_g", "tank", 5.5, -262, y, "stug_inf")
for y in de_spread(12):
    add(0, "de_grw42", "art", 4.0, -300, y, "grw42", face=False)
for y in de_spread(12, -60):
    add(0, "de_pzwerfer42", "art", 4.5, -360, y, "werfer", face=False)
for y in de_spread(10, -60):
    add(0, "de_wespe" if len([u for u in UNITS if u["role"] == "sp"]) < 6 else "de_hummel", "art", 5.0, -405, y, "sp", face=False)
for y in de_spread(12, -60):
    add(0, "de_lefh18", "art", 5.0, -445, y, "lefh", face=False)

# The breakthrough (prompt 249): 100 tanks in the south-west behind the
# German line, five files of twenty facing east (15 m apart, the files
# 17 m apart), heads at x = -160: two files of Panther G in the north, the
# heavy tanks (Tiger I and II) in the middle on the corridor's axis, two
# files of Panzer IV H in the south.
PZ_FILES = [
    (394, ["de_panther_g"] * 20),
    (411, ["de_panther_g"] * 20),
    (428, ["de_tiger1_e"] * 12 + ["de_tiger2"] * 8),
    (445, ["de_pz4_h"] * 20),
    (462, ["de_pz4_h"] * 20),
]
for y, units in PZ_FILES:
    for k, unit in enumerate(units):
        add(0, unit, "tank", 5.5, -160 - 15 * k, y, "pz")

# --- Soviet side (east), dug in --------------------------------------------------
# Prompt 249: both fire trenches are cut open for the corridor, so each is
# two pieces (north and south of it).
TRENCH1 = [w[1] for w in WORKS if w[0] == "trench" and w[1][0][0] < 180]
TRENCH2 = [w[1] for w in WORKS if w[0] == "trench" and w[1][0][0] >= 180]


def trench_x(pieces, y):
    """x of the trench trace at y (the bays included: the westmost)."""
    best = None
    for pts in pieces:
        for (ax, ay), (bx, by) in zip(pts, pts[1:]):
            if min(ay, by) <= y <= max(ay, by) and ay != by:
                x = ax + (bx - ax) * (y - ay) / (by - ay)
                best = x if best is None else min(best, x)
    return best


def off_corridor(y, margin=8):
    """y moved out of the corridor band (to the nearer side)."""
    lo, hi = KEEP_OUT[1] - margin, KEEP_OUT[3] + margin
    if lo < y < hi:
        return lo if y - lo < hi - y else hi
    return y


nests = [w[1][0] for w in WORKS if w[0] == "mg_nest"]
foxholes = sorted((w[1][0] for w in WORKS if w[0] == "foxhole"), key=lambda p: p[1])

# Rifle squads: 18 in the first trench, 6 in the second; each starts 6 m
# behind its piece of trench and steps into it.
SU_TRENCH = {}
# Prompt 249: 17 squads in the trench north of the corridor, one in the
# piece south of it.
for y in spread(17, NORTH, 388) + [468]:
    u = add(1, "su_inf_rifle_squad", "inf", 4.0, trench_x(TRENCH1, y) + 6, y, "rifles1")
    SU_TRENCH[u["name"]] = (trench_x(TRENCH1, y) - 1, y)
for y in spread(6, -60, 388):
    u = add(1, "su_inf_rifle_squad", "inf", 4.0, trench_x(TRENCH2, y) + 6, y, "rifles2")
    SU_TRENCH[u["name"]] = (trench_x(TRENCH2, y) - 1, y)
# Maxim HMGs in the MG nests, DP teams and anti-tank rifles in the foxholes.
for p in nests[:8]:
    u = add(1, "su_inf_hmg_team", "inf", 3.0, p[0] + 5, p[1], "hmg")
    SU_TRENCH[u["name"]] = (p[0], p[1])
for k, p in enumerate(foxholes[:12]):
    unit = "su_inf_mg_team" if k % 2 == 0 else "su_inf_at"
    u = add(1, unit, "inf", 2.0, p[0] + 4, p[1], "dp" if k % 2 == 0 else "ptrd")
    SU_TRENCH[u["name"]] = (p[0], p[1])
# Anti-tank guns: at the east ends of the hedgerows (flanked by them) and
# among the village's houses and hedges.
for y in [150, 170, 250, 270, 350, 370, 466]:
    add(1, "su_zis3", "gun", 4.5, 112, y, "zis3")
for x, y in [(104, -20), (106, 20), (108, 60), (110, 100), (120, -96), (126, -60), (122, 125), (118, 205), (118, 310)]:
    add(1, "su_zis3", "gun", 4.5, x, y, "zis3")
# Tanks: the first group between the lines, the second behind the second
# line, the reserve for the counterattack farther back.
# Prompt 249: the tanks and mortars between and behind the lines keep out
# of the corridor (off_corridor), so it stays open.
su_off = (SOUTH - NORTH) / 56
for y, unit in zip(spread(20), cycle(["su_t34_76_1943", "su_su76m", "su_t34_76_1943", "su_su85", "su_t34_76_1943"], 20)):
    add(1, unit, "tank", 5.5, 178, off_corridor(y), "tank1")
for y, unit in zip(spread(18), cycle(["su_t34_85_1944", "su_is2", "su_t34_85_1944", "su_kv1s", "su_t34_85_1944"], 18)):
    add(1, unit, "tank", 5.5, 265, off_corridor(y + su_off), "tank2")
for y, unit in zip(spread(12, -60, 440), cycle(["su_t34_76_1943", "su_t34_85_1944"], 12)):
    add(1, unit, "tank", 5.5, 320, off_corridor(y), "reserve")
for y in spread(8):
    add(1, "su_inf_mortar_medium", "inf", 3.5, 190, off_corridor(y + su_off), "mortars", face=False)
for y in spread(12, -60, 440):
    add(1, "su_pm38", "art", 4.0, 300, off_corridor(y + su_off), "pm38", face=False)
for y in spread(8, -60, 440):
    add(1, "su_bm13", "art", 5.0, 440, y, "bm13", face=False)
for y in spread(10, -60, 440):
    add(1, "su_m30", "art", 5.0, 405, y, "m30", face=False)
for y in spread(6, 0, 400):
    add(1, "su_ml20", "art", 5.5, 465, y + su_off, "ml20", face=False)

# --- The script -------------------------------------------------------------------
spawns = {}  # name -> (x, y)


def place(name, p):
    spawns[name] = (round(p[0]), round(p[1]))
    return name


def by_role(owner, *roles):
    return [u for u in UNITS if u["owner"] == owner and u["role"] in roles]


def face_actions():
    out = []
    for u in UNITS:
        if not u["face"]:
            continue
        x, y = u["pos"]
        if u["name"] in SU_TRENCH:
            to = SU_TRENCH[u["name"]]
        else:
            to = (x + (4 if u["owner"] == 0 else -4), y)
        out.append({"do": "order", "group": u["name"], "to": place("f_" + u["name"], to), "order": "move"})
    return out


def advance(units, dx, order="advance", to_x=None, tag="a"):
    out = []
    for u in units:
        x, y = u["pos"]
        tx = to_x if to_x is not None else x + dx
        out.append({"do": "order", "group": u["name"], "to": place(f"{tag}_{u['name']}", (tx, y)), "order": order})
    return out


def barrage(units, xs, salvos, tag, radius=12, ys=None):
    """Each unit fires on its own point: x from `xs` (a function of y or a
    number), y spread along the front in the unit order. Prompt 249: no
    point within 30 m of the corridor band, so the banks along it stay."""
    out = []
    ys = ys or spread(len(units))
    for u, y in zip(units, ys):
        y = off_corridor(y, 30)
        x = xs(y) if callable(xs) else xs
        out.append({"do": "barrage", "group": u["name"], "at": place(f"b{tag}_{u['name']}", (x, y)), "radius_m": radius, "salvos": salvos})
    return out


werfer = by_role(0, "werfer")
grw = by_role(0, "grw42")
de_mortars = by_role(0, "mortars")
howitzers = by_role(0, "lefh", "sp")
su_mortars = by_role(1, "mortars")
pm38 = by_role(1, "pm38")
su_guns = by_role(1, "m30", "ml20")
bm13 = by_role(1, "bm13")
fox_x = lambda y: 100  # noqa: E731
t1 = lambda y: trench_x(TRENCH1, off_corridor(y, 12))  # noqa: E731
t2 = lambda y: trench_x(TRENCH2, off_corridor(y, 12))  # noqa: E731
# Soviet fire on the German line stays on it (y <= 350; prompt 249: the
# tanks of the breakthrough stand south of it).
de_line = lambda n: spread(n, NORTH, DE_SOUTH)  # noqa: E731


# --- Prompt 249: the breakthrough --------------------------------------------
# The tanks reach the corridor's mouth evenly spaced in two files: Panthers
# first (the fastest), then the Tigers, then the Panzer IV (the slowest), so
# no one catches up with a slower one ahead; within a type the nearest
# first. Ten companies of ten in that order. At its release time a tank
# gets a move order (drive through, fire on the move) to its own slot in a
# staging area east of the corridor's exit (two areas, the companies
# alternate, so a company does not drive into the one before it); once the
# whole company can be there, it attacks north as a line (`advance`: halt
# to fight) on one of three axes behind the Soviet lines: between the
# trenches (trench, guns, the first tank line), behind the second trench
# (the second tank line, mortars) and deep (the guns and rockets).
BREAK_S = 180
GAP_M = 22  # between two tanks of a file at the corridor's mouth
SPEED = {"de_panther_g": 8.3, "de_tiger1_e": 5.6, "de_tiger2": 4.7, "de_pz4_h": 4.4}
TYPE_ORDER = ["de_panther_g", "de_tiger1_e", "de_tiger2", "de_pz4_h"]
STAGING = [
    [(x, y) for x in (274, 288, 302, 316) for y in (408, 420, 432)],
    [(x, y) for x in (334, 348, 362, 376) for y in (408, 420, 432)],
]
AXES = [(150, 215), (240, 320), (345, 470)]  # x from, to of the line
AXIS_NAMES = ["between the trenches", "behind the second trench", "deep"]
ADVANCE_TO_Y = -40

pz = by_role(0, "pz")
mouth = lambda lane_y: (CORRIDOR_IN_X - 6, lane_y)  # noqa: E731
order_pz = []
for unit in TYPE_ORDER:
    group = [u for u in pz if u["unit"] == unit]
    group.sort(key=lambda u: math.hypot(u["pos"][0] - mouth(420)[0], u["pos"][1] - 420))
    order_pz += group
free_at = {lane: 0.0 for lane in LANES}  # when the lane's mouth is free again
release = []  # (time s, unit, lane)
for k, u in enumerate(order_pz):
    v = SPEED[u["unit"]]
    lane = min(LANES, key=lambda ly: (free_at[ly], abs(ly - u["pos"][1])))
    d = math.hypot(u["pos"][0] - mouth(lane)[0], u["pos"][1] - lane)
    arrive = max(free_at[lane], BREAK_S + d / v)
    free_at[lane] = arrive + GAP_M / v
    u["company"] = k // 10
    u["slot"] = STAGING[u["company"] % 2][k % 10]
    # At the slot: through the corridor, then on to the slot; 20 % for
    # the queues and the fighting on the way.
    rest = (CORRIDOR_OUT_X - mouth(lane)[0]) + math.hypot(u["slot"][0] - CORRIDOR_OUT_X, u["slot"][1] - lane)
    u["at_slot"] = arrive + 1.2 * rest / v
    release.append((round(arrive - d / v), u, lane))
breakthrough = {}  # release second -> actions
for t, u, lane in release:
    breakthrough.setdefault(t, []).append(
        {"do": "order", "group": u["name"], "to": place(f"slot{u['company'] % 2}_{STAGING[u['company'] % 2].index(u['slot'])}", u["slot"]), "order": "move"})
companies = []
for c in range(len(order_pz) // 10):
    members = [u for u in order_pz if u["company"] == c]
    t = math.ceil(max(u["at_slot"] for u in members) + 6)
    x0, x1 = AXES[c % 3]
    actions = []
    for k, u in enumerate(sorted(members, key=lambda u: u["slot"])):
        x = round(x0 + (x1 - x0) * (k + 0.5) / len(members))
        actions.append({"do": "order", "group": u["name"], "to": place(f"n_{u['name']}", (x, ADVANCE_TO_Y)), "order": "advance"})
    companies.append((f"company{c + 1}", t, f"Panzer company {c + 1}: attack north {AXIS_NAMES[c % 3]}!", actions))


def exit_fire():
    """Howitzers and rockets on both sides of the corridor's exit: points
    from x = 150 to 340 along y = 362 (north) and from 150 to 270 along 478
    (south, short of the farmstead), 30 m off the banks, alternating."""
    out = []
    for tag, units, radius in (("5h", howitzers, 16), ("5w", werfer, 20)):
        n = len(units)
        for k, u in enumerate(units):
            f = (k // 2) / max(1, (n - 1) // 2)
            x, y = (150 + 190 * f, 362) if k % 2 == 0 else (150 + 120 * f, 478)
            out.append({"do": "barrage", "group": u["name"], "at": place(f"b{tag}_{u['name']}", (x, y)), "radius_m": radius, "salvos": 2 if tag == "5h" else 1})
    return out


# Bombers (prompt 249): five formations of three He 111 lay their carpets
# along the Soviet tank front (x = 230: the first tank line at 178 and the
# second at 265 under the outer aircraft) from north to south, one segment
# each, 10 s apart, before the breakthrough; free sorties of the script.
BOMB_X = 222
BOMB_SEGMENTS = 5
BOMB_FROM, BOMB_TO = NORTH, 370  # the south end stays north of the corridor
seg = (BOMB_TO - BOMB_FROM) / BOMB_SEGMENTS
bombers = []
for k in range(BOMB_SEGMENTS):
    a = (BOMB_X, BOMB_FROM + seg * k)
    b = (BOMB_X, BOMB_FROM + seg * (k + 1))
    bombers.append((f"bomb{k + 1}", 100 + 10 * k, "", [{"do": "air", "mission": "bomb", "at": place(f"bomb{k + 1}_n", a), "to": place(f"bomb{k + 1}_s", b), "free": True}]))
# Recon aircraft circle over the Soviet side (north and south), a new one
# every 60 s on each circle. Their circles (200 m) stay east of x = 225,
# out of reach of the roof DShK of the IS-2 (250 m, the circles 250 m up;
# the IS-2 stand at x = 265 and counterattack westwards): with circles
# round x = 300 one IS-2 shot a Storch down.
recon = []
for t in range(5, 421, 60):
    recon.append((f"recon_n{t}", t, "", [{"do": "air", "mission": "recon_loiter", "at": place("recon_north", (425, 60)), "free": True}]))
    recon.append((f"recon_s{t + 30}", t + 30, "", [{"do": "air", "mission": "recon_loiter", "at": place("recon_south", (425, 300)), "free": True}]))

triggers = [
    ("deploy", 0, "The German attack on the Soviet line in the bocage begins.",
     [{"do": "camera", "at": place("cam_front", (-40, 170))}] + face_actions()),
    # Wave 1 of the fire: rocket launchers and mortars on the trenches and
    # foxholes; the howitzers on the anti-tank guns and the village.
    ("fire1", 3, "Rocket launchers and mortars: fire on the trenches!",
     barrage(werfer, t1, 2, "1", 18)
     + barrage(grw, t1, 4, "1", 10)
     + barrage(de_mortars, fox_x, 4, "1", 10)
     + barrage(howitzers, 112, 3, "1", 14)),
    ("su_reply", 14, "", barrage(bm13, -160, 1, "1", 25, de_line(len(bm13))) + barrage(su_guns, -215, 3, "1", 20, de_line(len(su_guns)))),
    # The tanks roll, the infantry follows them across the fields.
    ("wave1", 28, "Panzers forward! Infantry follow the tanks!",
     advance(by_role(0, "tank1"), 0, to_x=150)
     # The infantry moves up behind the tanks without stopping (an advance
     # order halts it at the first enemy in sight, 200 m behind them) ...
     + advance(by_role(0, "rifles", "panzerschreck", "engineers"), 0, order="move", to_x=-5)
     + advance(by_role(0, "hmg"), 0, order="move", to_x=-30)
     # ... with the assault guns of prompt 249 right behind it.
     + advance(by_role(0, "stug_inf"), 0, order="move", to_x=-25)),
    # ... and assaults the trench once it is up with them.
    ("assault", 80, "Infantry: take the trench!",
     advance(by_role(0, "rifles", "panzerschreck", "engineers"), 0, to_x=118, tag="t")
     + advance(by_role(0, "stug_inf"), 0, to_x=90, tag="t")),
    # Fire shifts into the depth: the second line and the tanks behind it.
    ("shift", 38, "Shift fire: the second line!",
     barrage(werfer, t2, 2, "2", 18)
     + barrage(grw, t2, 4, "2", 12)
     + barrage(howitzers, 265, 3, "2", 16)
     + barrage(de_mortars, 178, 4, "2", 12)),
    ("wave2", 42, "Second wave: assault guns and tank destroyers forward!",
     advance(by_role(0, "tank2"), 0, to_x=200)),
    ("su_approach", 40, "", barrage(pm38, 0, 4, "2", 15, de_line(len(pm38))) + barrage(su_mortars, 30, 4, "2", 12, de_line(len(su_mortars)))),
    ("su_line", 60, "", barrage(su_guns, -40, 3, "2", 20, de_line(len(su_guns))) + barrage(bm13, -100, 1, "2", 25, de_line(len(bm13)))),
    ("counter_battery", 100, "Counter-battery fire on the Soviet artillery!",
     barrage(werfer, 420, 2, "3", 30) + barrage(howitzers, 410, 3, "3", 25) + barrage(grw, 300, 4, "3", 20)),
    ("bombers", 100, "Bombers over the Soviet tank front!", []),
    ("su_fire3", 110, "", barrage(pm38, 60, 4, "3", 15, de_line(len(pm38))) + barrage(su_guns, 100, 3, "3", 25, de_line(len(su_guns))) + barrage(bm13, 60, 1, "3", 25, de_line(len(bm13)))),
    ("fire4", 150, "", barrage(howitzers, 330, 3, "4", 25) + barrage(grw, 236, 4, "4", 15)),
    ("su_fire4", 160, "", barrage(su_guns, 40, 3, "4", 25, de_line(len(su_guns))) + barrage(pm38, 100, 4, "4", 15, de_line(len(pm38)))),
    # The Soviet reserve counterattacks after the bombing (248: at 95 s).
    ("su_counter", 165, "Soviet tanks counterattack!",
     advance(by_role(1, "reserve", "tank2"), 0, to_x=150)
     + advance(by_role(1, "rifles2"), 0, to_x=150)),
    ("breakthrough", BREAK_S, "Panzers: break through in the south!",
     [{"do": "camera", "at": place("cam_corridor", (40, 420))}]),
    # Just before the breakthrough: the howitzers and rockets on both sides
    # of the corridor's exit (30 m off its banks).
    ("fire5", 170, "Fire on the corridor's exit!", exit_fire()),
] + bombers + recon + [
    (f"pz_{t}", t, "", actions) for t, actions in sorted(breakthrough.items())
] + companies


def toml_value(v):
    if isinstance(v, str):
        return '"' + v + '"'
    if isinstance(v, bool):
        return "true" if v else "false"
    return str(v)


def main():
    triggers.sort(key=lambda t: t[1])
    units_csv = None
    for arg in sys.argv[1:]:
        if arg.startswith("--units="):
            units_csv = arg.split("=", 1)[1]
    counts = {}
    for u in UNITS:
        counts.setdefault(u["owner"], {}).setdefault(u["unit"], 0)
        counts[u["owner"]][u["unit"]] += 1
    lines = [
        "# Demo battle on `bocage_front` (prompt 248): a front runs north to south",
        "# across the map; the Germans (player 0, you) attack from the west, the",
        "# Soviets (passive computer) hold their trenches, MG nests and foxholes in",
        "# the east, anti-tank guns at the ends of the hedgerows, tanks between and",
        "# behind the lines, artillery far back. Prompt 249, one-sided on purpose:",
        "# 100 German tanks break through the corridor in the south from 180 s and",
        "# attack north in companies behind the Soviet lines; German bombers lay",
        "# carpets along the Soviet tank front from north to south, recon aircraft",
        "# circle over the Soviet side (free sorties); five more StuG III G.",
        "#",
        "#   just battle bocage_front/assault",
        "#",
        "# Not a menu mission (data/battles/): a show of fighting for pictures,",
        "# trailers and frame rate measurements. GENERATED by",
        "# `python3 tools/battle_bocage_front.py`; change that script, not this",
        "# file. Every unit is its own group (turned towards the enemy at the",
        "# start, its own target in the advance, its own barrage point).",
        "# Format: docs/MISSIONS.md.",
        "#",
        "# Times (game seconds):",
    ]
    pz_times = [t for tid, t, _, _ in triggers if tid.startswith("pz_")]
    recon_times = [t for tid, t, _, _ in triggers if tid.startswith("recon_")]
    for tid, t, text, _ in triggers:
        if tid.startswith("pz_") or tid.startswith("recon_"):
            continue
        lines.append(f"#   {t:4d}  {tid}" + (f": {text}" if text else ""))
    lines.append(f"#   {min(pz_times):4d}-{max(pz_times)}  pz_<s>: the breakthrough tanks leave one by one for their slots")
    lines.append(f"#   {min(recon_times):4d}-{max(recon_times)}  recon_<n|s><s>: a recon aircraft circles north or south, every 30 s")
    lines.append("#")
    for owner, side in [(0, "German"), (1, "Soviet")]:
        lines.append(f"# {side} units:")
        for unit, n in sorted(counts[owner].items()):
            lines.append(f"#   {n:3d} {unit}")
    lines += ["", "[mission]", 'title = "Battle: bocage front"', "player = 0", "elimination = false", "",
              "[[computer]]", "player = 1", 'difficulty = "passive"', ""]
    for u in UNITS:
        lines += ["[[group]]", f'name = "{u["name"]}"', f"owner = {u['owner']}", f'unit = "{u["unit"]}"',
                  f"position_m = [{u['pos'][0]}, {u['pos'][1]}]", ""]
    for name, (x, y) in spawns.items():
        lines += ["[[spawn]]", f'name = "{name}"', f"position_m = [{x}, {y}]", ""]
    for tid, t, text, actions in triggers:
        lines += ["[[trigger]]", f'id = "{tid}"', 'when = "time"', f"delay_s = {t}", "actions = ["]
        if text:
            lines.append(f'  {{ do = "text", text = "{text}" }},')
        for a in actions:
            lines.append("  { " + ", ".join(f"{k} = {toml_value(v)}" for k, v in a.items()) + " },")
        lines += ["]", ""]
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\n".join(lines).rstrip() + "\n")
    print(f"wrote {OUT.relative_to(ROOT)}: {len(UNITS)} units, {len(spawns)} places, {len(triggers)} triggers")
    for owner, side in [(0, "de"), (1, "su")]:
        print(f"  {side}: " + ", ".join(f"{n} {u}" for u, n in sorted(counts[owner].items())))
    if units_csv:
        with open(units_csv, "w") as f:
            for u in UNITS:
                f.write(f"{'de' if u['owner'] == 0 else 'su'},{u['kind']},{u['pos'][0]},{u['pos'][1]}\n")


if __name__ == "__main__":
    main()
