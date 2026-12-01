#!/usr/bin/env python3
"""Writes the demo battle `data/battles/bocage_front/assault.toml` (prompt 248).

A front runs north to south across `bocage_front`: the Germans (player 0)
in the west attack the Soviets (player 1, passive computer) dug in in the
east. Every unit is its own group, so the script can turn each one towards
the enemy at the start (a short move), give it its own target in the
advance (the lines keep their shape) and spread the barrages along the
Soviet works. Places avoid trees, hedges, houses, roads, trenches, wire
and each other (`free_spot`).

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
# howitzers far back.
line1 = cycle(["de_pz4_h", "de_panther_g", "de_pz4_h", "de_stug3_g", "de_pz4_h", "de_tiger1_e", "de_pz4_h"], 28)
for y, unit in zip(spread(28), line1):
    add(0, unit, "tank", 5.5, -150, y, "tank1")
line2 = cycle(["de_stug3_g", "de_jgdpz38t", "de_stug3_g", "de_jgdpz4", "de_pz4_70v", "de_stug3_g", "de_tiger2", "de_jgdpz38t", "de_panther_g"], 28)
off = (SOUTH - NORTH) / 56
for y, unit in zip(spread(28), line2):
    add(0, unit, "tank", 5.5, -190, y + off, "tank2")
for y in spread(8):
    add(0, "de_pak40", "gun", 4.5, -128, y + off, "pak")
for y in spread(24):
    add(0, "de_inf_rifle_squad", "inf", 5.0, -222, y, "rifles")
for y in spread(4, 20, 400):
    add(0, "de_inf_engineer", "inf", 5.0, -240, y, "engineers")
for y in spread(6):
    add(0, "de_inf_at", "inf", 3.0, -208, y + off, "panzerschreck")
for y in spread(6):
    add(0, "de_inf_hmg_team", "inf", 3.5, -165, y + off, "hmg")
for y in spread(6):
    add(0, "de_inf_mortar_medium", "inf", 3.5, -178, y, "mortars", face=False)
for y in spread(12):
    add(0, "de_grw42", "art", 4.0, -300, y, "grw42", face=False)
for y in spread(12, -60, 440):
    add(0, "de_pzwerfer42", "art", 4.5, -360, y, "werfer", face=False)
for y in spread(10, -60, 440):
    add(0, "de_wespe" if len([u for u in UNITS if u["role"] == "sp"]) < 6 else "de_hummel", "art", 5.0, -405, y, "sp", face=False)
for y in spread(12, -60, 440):
    add(0, "de_lefh18", "art", 5.0, -445, y, "lefh", face=False)

# --- Soviet side (east), dug in --------------------------------------------------
TRENCH1 = [w for w in WORKS if w[0] == "trench"][0][1]
TRENCH2 = [w for w in WORKS if w[0] == "trench"][1][1]


def trench_x(pts, y):
    """x of the trench trace at y (the bays included: the westmost)."""
    best = None
    for (ax, ay), (bx, by) in zip(pts, pts[1:]):
        if min(ay, by) <= y <= max(ay, by) and ay != by:
            x = ax + (bx - ax) * (y - ay) / (by - ay)
            best = x if best is None else min(best, x)
    return best


nests = [w[1][0] for w in WORKS if w[0] == "mg_nest"]
foxholes = sorted((w[1][0] for w in WORKS if w[0] == "foxhole"), key=lambda p: p[1])

# Rifle squads: 18 in the first trench, 6 in the second; each starts 6 m
# behind its piece of trench and steps into it.
SU_TRENCH = {}
for y in spread(18):
    u = add(1, "su_inf_rifle_squad", "inf", 4.0, trench_x(TRENCH1, y) + 6, y, "rifles1")
    SU_TRENCH[u["name"]] = (trench_x(TRENCH1, y) - 1, y)
for y in spread(6, -60, 440):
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
for y in [150, 170, 250, 270, 350, 370, 430]:
    add(1, "su_zis3", "gun", 4.5, 112, y, "zis3")
for x, y in [(104, -20), (106, 20), (108, 60), (110, 100), (120, -96), (126, -60), (122, 125), (118, 205), (118, 310)]:
    add(1, "su_zis3", "gun", 4.5, x, y, "zis3")
# Tanks: the first group between the lines, the second behind the second
# line, the reserve for the counterattack farther back.
for y, unit in zip(spread(20), cycle(["su_t34_76_1943", "su_su76m", "su_t34_76_1943", "su_su85", "su_t34_76_1943"], 20)):
    add(1, unit, "tank", 5.5, 178, y, "tank1")
for y, unit in zip(spread(18), cycle(["su_t34_85_1944", "su_is2", "su_t34_85_1944", "su_kv1s", "su_t34_85_1944"], 18)):
    add(1, unit, "tank", 5.5, 265, y + off, "tank2")
for y, unit in zip(spread(12, -60, 440), cycle(["su_t34_76_1943", "su_t34_85_1944"], 12)):
    add(1, unit, "tank", 5.5, 320, y, "reserve")
for y in spread(8):
    add(1, "su_inf_mortar_medium", "inf", 3.5, 190, y + off, "mortars", face=False)
for y in spread(12, -60, 440):
    add(1, "su_pm38", "art", 4.0, 300, y + off, "pm38", face=False)
for y in spread(8, -60, 440):
    add(1, "su_bm13", "art", 5.0, 440, y, "bm13", face=False)
for y in spread(10, -60, 440):
    add(1, "su_m30", "art", 5.0, 405, y, "m30", face=False)
for y in spread(6, 0, 400):
    add(1, "su_ml20", "art", 5.5, 465, y + off, "ml20", face=False)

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
    number), y spread along the front in the unit order."""
    out = []
    ys = ys or spread(len(units))
    for u, y in zip(units, ys):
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
t1 = lambda y: trench_x(TRENCH1, y)  # noqa: E731
t2 = lambda y: trench_x(TRENCH2, y)  # noqa: E731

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
    ("su_reply", 14, "", barrage(bm13, -160, 1, "1", 25) + barrage(su_guns, -215, 3, "1", 20)),
    # The tanks roll, the infantry follows them across the fields.
    ("wave1", 28, "Panzers forward! Infantry follow the tanks!",
     advance(by_role(0, "tank1"), 0, to_x=150)
     # The infantry moves up behind the tanks without stopping (an advance
     # order halts it at the first enemy in sight, 200 m behind them) ...
     + advance(by_role(0, "rifles", "panzerschreck", "engineers"), 0, order="move", to_x=-5)
     + advance(by_role(0, "hmg"), 0, order="move", to_x=-30)),
    # ... and assaults the trench once it is up with them.
    ("assault", 80, "Infantry: take the trench!",
     advance(by_role(0, "rifles", "panzerschreck", "engineers"), 0, to_x=118, tag="t")),
    # Fire shifts into the depth: the second line and the tanks behind it.
    ("shift", 38, "Shift fire: the second line!",
     barrage(werfer, t2, 2, "2", 18)
     + barrage(grw, t2, 4, "2", 12)
     + barrage(howitzers, 265, 3, "2", 16)
     + barrage(de_mortars, 178, 4, "2", 12)),
    ("wave2", 42, "Second wave: assault guns and tank destroyers forward!",
     advance(by_role(0, "tank2"), 0, to_x=200)),
    ("su_approach", 40, "", barrage(pm38, 0, 4, "2", 15) + barrage(su_mortars, 30, 4, "2", 12)),
    ("su_line", 60, "", barrage(su_guns, -40, 3, "2", 20) + barrage(bm13, -100, 1, "2", 25)),
    ("su_counter", 95, "Soviet tanks counterattack!",
     advance(by_role(1, "reserve", "tank2"), 0, to_x=150)
     + advance(by_role(1, "rifles2"), 0, to_x=150)),
    ("counter_battery", 100, "Counter-battery fire on the Soviet artillery!",
     barrage(werfer, 420, 2, "3", 30) + barrage(howitzers, 410, 3, "3", 25) + barrage(grw, 300, 4, "3", 20)),
    ("su_fire3", 110, "", barrage(pm38, 60, 4, "3", 15) + barrage(su_guns, 100, 3, "3", 25) + barrage(bm13, 60, 1, "3", 25)),
    ("fire4", 150, "", barrage(howitzers, 330, 3, "4", 25) + barrage(grw, 236, 4, "4", 15)),
    ("su_fire4", 160, "", barrage(su_guns, 40, 3, "4", 25) + barrage(pm38, 100, 4, "4", 15)),
]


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
        "# behind the lines, artillery far back.",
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
    for tid, t, text, _ in triggers:
        lines.append(f"#   {t:4d}  {tid}" + (f": {text}" if text else ""))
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
