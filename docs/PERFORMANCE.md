# Performance

Prompt 016. One scenario, two measurements and fixed budgets for large
battles on the 4 km map. Optimizations never change behavior: the golden
hash and the end hash of `cli bench` stay the same.

## Scenario

`data/scenarios/bench_large.toml` on `test_large` (4 × 4 km, 98 000 map
objects): two armies of 125 tanks (Panzer IV H / T-34) and 125 rifle squads
each, 504 units with 2250 soldiers, about 1.3 km apart in the open fields
west of the center; each player also has two trucks at its start position
(the scenario format moves a player's first group there). Both sides are
led by the Hard AI: they gather, drive towards each other, find paths
around woods, see and lose each other, fight, leave wrecks and crush
hedges and bushes.

## Recipes

| Command | Measures |
|---|---|
| `just bench` (`cli bench`) | Simulation: two Hard AIs play the scenario through a lockstep session (as `ai-tournament`); per tick `Sim::step` and each of its phases, the AIs' think, the local player's snapshot. Prints mean / median / p99 / max, the five slowest ticks by phase, ten time windows and the end hash. `--runs 3` takes the minimum per tick over three identical runs; `--ticks`, `--seed`, `--ai`, `--scenario` |
| `just bench-view` | Frame rate in Godot with the same scenario and a Hard AI as enemy: camera 40 / 150 / 600 m over the own army standing, then the army advances and the same distances in the battle. FPS, frame time (mean, p99, worst), the simulation's part of the frame (`SimHost.process_usec`), render CPU, draw calls, primitives and the script time of the big presentation systems. `--quality=medium`, `--perf-quick` (standing only), `--perf-column` (only 30 tanks driving in a column, prompt 104), `--perf-kills` (40 vehicles destroyed within 2 s, prompt 105), `--perf-at=<game s>` (run the match fast to that time first: a later phase of a scripted battle) and `--perf-focus=<x>,<y>` (the standing views over that map point; both prompt 249, also with `just battle <battle> --perf-bench`). Screenshots in `user://perf-bench/` |
| `just path-bench`, `vision-bench`, `infantry-bench` | Single systems of the simulation (see ARCHITECTURE.md, INFANTRY.md) |
| `just stuck-audit` | Stuck units (prompt 173): groups drive across every map, stalls and give-ups per map with cause; see [Stuck audit](#stuck-audit-prompt-173) |
| `just fire-bench` | Fire on the town map (prompt 041): 40 units per side, 6000 ticks without fire and with a wood, a terrace and the dumps burning; mean and worst tick (ARCHITECTURE.md, "Fire") |
| `just terrain-bench`, `objects-bench`, `effects-bench`, `infantry-view-bench` | Single systems of the presentation |

`MEADOW_AB=1 just terrain-bench` (prompt 057) measures every terrain view once
per variant of the meadow look (each part off in turn, and the look before)
in one run; see ARCHITECTURE.md, "Meadow".
`SCATTER_AB=1 just terrain-bench` (prompt 191) does the same for the ground
scatter (`scatter`, `no_scatter`, `before_191`, `ssao_strong`) at 45, 110
and 300 m; `just bench-view --no-ground-scatter` starts without it. On high
the scatter costs 0.2–0.4 ms at 45 and 110 m and nothing at 300 m; standing
150 m in `bench-view` 14.59 → 15.05 ms (2026-11-22, M1 Max; details and
the spoiled battle runs in ARCHITECTURE.md, "Meadow").

**Phases** come from `Sim::step_observed(commands, done)`: the simulation
calls `done(Phase)` after each phase of the tick; the caller reads the
clock. The simulation itself never reads a clock (DETERMINISM.md).

**Busy machines:** the simulation is deterministic, so every run computes
exactly the same ticks. The minimum per tick over several runs removes most
of the time other processes take; `cli bench` fails if the runs end with
different hashes. Frame rates cannot be cleaned that way: run
`bench-view` on a quiet machine and compare views of the same run.

## Budgets

Apple M1 Max, the scenario above, release simulation, debug bridge (as
`just run`):

| What | Budget | Why |
|---|---|---|
| Sim tick, mean | ≤ 5 ms | 10 % of the 50 ms tick; at 60 FPS a tick runs in every third frame. |
| Sim tick, p99 | ≤ 10 ms | A tick must not lengthen its frame noticeably. |
| Sim tick, max | ≤ 20 ms | No hitch from single events (wrecks, destruction). |
| AI think per tick (both), mean | ≤ 0.5 ms | Runs in the same frame in single player. |
| Snapshot per tick | ≤ 0.2 ms | |
| Frame rate, quality medium, every view | ≥ 60 FPS | |
| Frame rate, quality high, standing 150 m | ≥ 60 FPS | |
| Frame rate, quality high, battle | ≥ 45 FPS, aim 60 | High has MSAA and full SSAO; 2250 animated soldiers. |
| Ragdolls at once (prompt 048) | ≤ 8, only within 60 m of the camera | 11 physics bodies each; the rest fall with clips. Helmets lying around ≤ 12. [provisional] |

## Simulation

Prompt 213 (shared infantry animation libraries & smooth shading: 61 NLA clips moved out
of the 86 soldier `.glb` files into 16 shared libraries under
`godot/assets/models/infantry/anims/` with globally invariant rest-pose tracks pruned
[4 392 → 1 159 channels/lib, −73.6 %], `export_morph_normal = False`, smooth normals on
organic body/helmet meshes; total infantry GLB storage **128.82 → 26.59 MB (−79.4 %)**,
`de/infantry/rifleman.glb` **4 464 → 2 375 vertices** [`Body` 3 160 → 1 398, `0.88 v/t`];
`just bench-view --perf-quick --quality=high`, 1280 × 720, Apple M1 Max, 2026-11-26):

| View (`high`) | Before (Prompt 209) | After (Prompt 213) |
|---|---|---|
| `bench-view` standing 40 m | 75.0 FPS (13.33 ms) | **75.8 FPS (13.19 ms)**, render CPU 0.86 ms, 544 DC |
| `bench-view` standing 150 m | 75.6 FPS (13.23 ms) | **75.5 FPS (13.25 ms)**, render CPU 1.19 ms, 953 DC |
| `bench-view` standing 600 m | 74.7 FPS (13.39 ms) | **76.1 FPS (13.13 ms)**, render CPU 1.42 ms, 1 939 DC |

Prompt 211 (pathfinding budget seal & spike elimination: 8×8 coarse `ComponentGrid`
block index + per-component block bounding boxes for bit-identical `nearest_cell`
acceleration plus `work / 8` budget charging, stale heap pop accounting [1 per 8
discards], hoisted `decks_for` in `Search::run`, O(1) reusable `split_owner` buffer in
`resolve_split` cleared in O(touched), sorted waiting-ID binary search & borrowed `avoid`
slice in `Sim::plan_paths`; Stage 2 ALT landmarks evaluated and intentionally declined
because 4 landmarks × 20–86 `CostGrid`s would add 408 MB–1.75 GB RAM, 12–20 s load time
and mid-match invalidation on crushed walls/bridges/weather while Stage 1 already keeps
every tick well below budget; `determinism` & `economy` golden hashes unchanged,
`bench_coastal` end hash intentionally updated `0x16723eab64b2dc45` → `0xa116473879561de6`,
Apple M1 Max, 2026-11-26):

| Metric | Before | After |
|---|---|---|
| `bench_coastal` (`coastal_heights`, 2 runs) sim step mean / p99 / max | 5.103 / 6.094 / **39.726 ms** | **4.818 / 5.736 / 6.527 ms** (max −83.6 %) |
| `bench_coastal` `paths` mean / max | 3.987 / **38.588 ms** | **3.715 / 5.312 ms** (max −86.2 %) |
| `path-bench coastal_heights` planning mean / p99 / max | 4.714 / 5.985 / 9.520 ms (21.0 ms in 113) | **4.327 / 5.248 / 5.739 ms** |
| `path-bench test_large` planning mean / p99 / max | 4.664 / 6.028 / 6.294 ms | **4.341 / 5.644 / 6.004 ms** |
| `path-bench city_large` planning mean / p99 / max | 5.064 / 8.263 / 15.350 ms | **4.806 / 7.792 / 15.067 ms** |
| `stuck-audit` (all maps) | 0 % on all original maps | **11 145 / 11 184 arrived (0.4 % across all 37 maps, 0 % on original maps)** |

Prompt 210 (`PathGrid` lossless `CostGrid` deduplication with `cost_grid: Option<usize>`
skipping immobile types, flat CSR `combat::ObjectIndex` with `#[serde(skip)]` rebuilt on
restore, `#[serde(skip)]` on `unit_grid`, idle `Pathfinder::workspace` omitted from
snapshots (`FORMAT_VERSION = 2`), reused `MoveScratch` / `UnitGrid::next` / `ObjectIndex::hit`
scratch / `u64` exempt mask / hoisted `windows` buffer; `just bench --runs 3` end hash
`0xec3793783e796d0d` and `just crater-bench` hash `0xe06d94d376d9d306` bit-identical,
Apple M1 Max, 2026-11-26):

| Metric | Before | After |
|---|---|---|
| `PathGrid` RAM `test_large` (economy 49 types / full catalog 263 types) | 93.46 MB / 501.63 MB | **38.14 MB (20 grids, −59.1 %)** / **164.03 MB (86 grids, −67.3 %)** |
| `PathGrid` RAM `coastal_heights` (economy 49 / full catalog 263) | 119.16 MB / 639.58 MB | **48.63 MB (20 grids, −59.1 %)** / **209.14 MB (86 grids, −67.3 %)** |
| `save-bench` snapshot write / size (`skirmish.toml`) | 11.1 ms (662.0 KB) | **7.0–8.8 ms (442.3 KB, −33 %)** |
| `save-bench` snapshot restore | 7.8 ms | **4.9–6.0 ms** |
| `save-bench` saved game write / load / size | 11.5 / 8.9 ms (690.3 KB) | **7.3–8.7 / 5.3–5.5 ms (470.6 KB, −32 %)** |
| `bench --runs 3` (`test_large`) setup / sim step mean / p99 | 418 ms / 3.027 / 6.628 ms | **347 ms (−17 %)** / **3.015 / 6.521 ms** |

Prompt 209 (lazy `LockstepSession::record_hash_with` / `needs_hash`, `Ai::wants_think`
gating + `Sim::snapshot_for_ai_into` skipping soldiers/projectiles/events, `VisionGrid::new`
single-pass `block_min_mm` + `set_ground` block dedup + stack `canopy` & reused
`Viewshed::bits` + hoisted `has_decks`, PNG-free `MapHeader::parse` for `load_map_toml_only`,
O(n) two-pointer merge for `previous_positions` / `soldier_previous_positions`, bucket-indexed
`Sim::building_at`, `OnceLock` caches on all `sim::*::builtin()`, scratch `FogFade::states` &
`partition_point` in `hud_funcs`; `just bench --runs 3` end hash `0xec3793783e796d0d`
unchanged, `just bench-view --perf-quick --quality=high`, Apple M1 Max, 2026-11-26):

| Metric | Before | After |
|---|---|---|
| `bench` AI think (all), mean / median | 0.154 / 0.094 ms | **0.066 / 0.000 ms** (−57 %) |
| `bench` vision, mean / p99 / max | 0.595 / 3.869 / 4.064 ms | **0.543 / 3.502 / 3.646 ms** (−9 % / −10 %) |
| `bench` sim step, mean / max | 3.102 / 10.617 ms | **3.027 / 10.165 ms** |
| `bench` total, mean / setup | 3.287 ms / 431 ms | **3.125 ms / 418 ms** |
| `bench-view` `sim` 40 / 150 / 600 m | 1.94 / 1.03 / 0.68 ms | **1.73 / 0.80 / 0.46 ms** (−11 % / −22 % / −32 %) |
| `bench-view` FPS 40 / 150 / 600 m (`high`) | 73.7 / 74.3 / 73.6 FPS | **75.0 / 75.6 / 74.7 FPS** |

Prompt 208 (shared particle resources & extracted `.gdshader` files in
`effect_library.gd`, global biome uniforms `env_foliage`/`env_dry`/`env_snow`/
`env_dust` with `buffer_size = 524288` [provisional], terrain LOD thresholds
without `sqrt`/`log` + skip empty LOD uploads + layer dirty checks in
`terrain.gd`, standstill dirty-guards in `unit_highlight.gd`/`combat_view.gd`/
`hud.gd`/`minimap.gd`/`rts_camera.gd`, `discard`-free fog shaders, lazy
dev/bench script loading in `main.gd`, `gun_kick_view.gd` extraction;
`just bench-view --perf-quick --quality=high`, `just crater-view-bench
test_large`, `just effects-bench`, 1280 × 720, Apple M1 Max, 2026-11-26):

| View (`high`) | Before | After |
|---|---|---|
| `bench-view` standing 40 m | 70.6 FPS (14.17 ms), render CPU 0.95 ms, `hud` 0.53 / `combat` 0.41 / `markers` 0.61 ms | **73.7 FPS (13.56 ms)**, render CPU **0.85 ms**, `hud` **0.27** / `combat` **0.25** / `markers` **0.39 ms** |
| `bench-view` standing 150 m | 72.1 FPS (13.87 ms), render CPU 1.31 ms, `hud` 0.55 / `combat` 0.39 / `markers` 0.70 ms | **74.3 FPS (13.45 ms)**, render CPU **1.20 ms**, `hud` **0.27** / `combat` **0.24** / `markers` **0.42 ms** |
| `bench-view` standing 600 m | 72.1 FPS (13.87 ms), render CPU 1.51 ms, `hud` 0.52 / `combat` 0.39 / `markers` 0.61 ms | **73.6 FPS (13.59 ms)**, render CPU **1.44 ms**, `hud` **0.27** / `combat` **0.25** / `markers` **0.38 ms** |
| `crater-view-bench` `test_large` | 56.9 FPS (worst 33.38 ms), terrain upload 7.9 ms | **58.2 FPS (worst 29.12 ms)**, terrain upload **5.2 ms** (−34 %) |
| `effects-bench` pool resources (`high`) | 1 114 emitters (~1 114 proc mats / meshes / shader mats) | 1 114 emitters → **69 proc mats, 30 meshes, 23 shader mats, 54 curve/ramp tex** |

Prompt 207 (UV2 material-slot surface merging for vehicles in `unit_merge.gd`
+ `st.index()` and for soldiers in `SoldierLook` preserving skinning and blend
shapes; `just bench-view --perf-quick --quality=high` and `just bench-battery`,
1280 × 720, Apple M1 Max, 2026-11-26):

| View (`high`) | Before (DC / render CPU) | After (DC / render CPU) |
|---|---|---|
| `bench-view` standing 40 m | 780 DC / 0.98 ms (71.0 FPS) | **544 DC** (−30 %) / 0.93 ms (71.1 FPS) |
| `bench-view` standing 150 m | 1 556 DC / 1.56 ms (71.8 FPS) | **953 DC** (−39 %) / **1.28 ms** (72.8 FPS) |
| `bench-view` standing 600 m | 2 967 DC / 1.91 ms (72.3 FPS) | **1 938 DC** (−35 %) / **1.50 ms** (72.1 FPS) |
| `bench-battery` on 40 m | 2 126 DC (+1 437 crew) / 1.19 ms | **983 DC** (**+373 crew, 3.85× fewer**) / **0.84 ms** |
| `bench-battery` on 150 m | 1 226 DC (+496 crew) / 0.93 ms | **732 DC** (**+123 crew, 4.0× fewer**) / **0.76 ms** |

Prompt 206 (typed `SoldierState` / `CrewState` / `FigureState`, stillness
fast-path, tick-cached bridge snapshot arrays & O(1) squad-span skipping,
calm idle animation throttling `NEAR_IDLE_STEP = 3` / `MID_IDLE_STEP = 6`,
150 m `DETAIL_M` gear/weapon LOD, frustum culling in `gun_crew_view.gd`,
cache pruning; `just bench-view --perf-quick --quality=high` and
`just bench-battery`, 1280 × 720, Apple M1 Max, 2026-11-26):

| View (`high`) | Before | After |
|---|---|---|
| `bench-view` standing 40 m | 67.3 FPS (14.86 ms), `infantry` **1.78 ms** | **71.0 FPS (14.09 ms)**, `infantry` **0.29 ms** |
| `bench-view` standing 150 m | 63.3 FPS (15.80 ms), `infantry` **2.64 ms**, 1601 DC | **71.8 FPS (13.93 ms)**, `infantry` **0.90 ms**, 1556 DC |
| `bench-view` standing 600 m | 69.4 FPS (14.41 ms), `infantry` **2.51 ms** | **72.3 FPS (13.83 ms)**, `infantry` **1.13 ms** |
| `bench-battery` on 40 m | 80.5 FPS, `gun crews` **0.55 ms**, 2139 DC | 80.3 FPS, `gun crews` **0.26 ms**, 2126 DC |
| `bench-battery` on 150 m | 88.1 FPS, `gun crews` **0.45 ms**, 1435 DC | 88.6 FPS, `gun crews` **0.25 ms**, **1226 DC** |

Prompt 205 (shadow-pass cleanup in `env_foliage`, `tall_grass`, `meadow_tuft`,
`ground_scatter`, 4096² directional shadow atlas on `high`, road/track edge
smoothing and clean road/track scatter; `just objects-bench` on `test_large`
and `dune_coast` and `just bench-view --perf-quick`, quality `high`,
1280 × 720, Apple M1 Max, 2026-11-25):

| View (`high`) | Before (8192²) | Shaders only (8192²) | Shaders + 4096² |
|---|---|---|---|
| `test_large` near 15 m | 22.0 FPS (45.40 ms) | 43.3 FPS (23.09 ms) | **78.7 FPS (12.71 ms)** |
| `test_large` middle 120 m | 35.4 FPS (28.26 ms) | 54.6 FPS (18.31 ms) | **73.4 FPS (13.62 ms)** |
| `test_large` overview 600 m | 62.7 FPS (15.95 ms) | 76.2 FPS (13.13 ms) | **87.0 FPS (11.50 ms)** |
| `test_large` village 150 m | 47.5 FPS (21.06 ms) | 56.3 FPS (17.76 ms) | **63.7 FPS (15.69 ms)** |
| `dune_coast` near 15 m | 28.4 FPS (35.18 ms) | 49.9 FPS (20.05 ms) | **78.7 FPS (12.71 ms)** |
| `dune_coast` middle 120 m | 45.7 FPS (21.90 ms) | 63.0 FPS (15.87 ms) | **78.2 FPS (12.79 ms)** |
| `bench-view` standing 40 / 150 / 600 m | 63.7 / 63.0 / 66.2 FPS | 63.9 / 62.9 / 67.1 FPS | **67.3 / 63.3 / 69.4 FPS** |

All decoration combined (`near` vs. `near-nodeco`) costs only 0.46–0.50 ms
after the shader pass cleanup, so shrub/stone shadows stay enabled on `high`
and `medium`. Visually, 4096² vs. 8192² with 4 PSSM cascades and `shadow_blur = 2.0`
is virtually indistinguishable at 40 m and 150 m.

Prompt 220 (incoming artillery/rocket puff trails, two-stage explosion & wreck
smoke plumes with fire-underlit lower collar, low ground haze veils, and
cannon muzzle smoke puff chains; `just effects-bench` on `test_small` and
`just bench-view --perf-kills` on `test_large`, 1280 × 720, Apple M1 Max,
2026-11-25): `effects-bench` low `50 explosions 150 / 60 m` 8.74 / 8.87 →
8.38 / 8.42 ms, `+24 wrecks` 10.04 → 8.90 ms; medium `50 explosions 150 / 60 m`
11.92 / 12.28 → 12.35 / 12.49 ms (81.0 / 80.1 FPS), `+24 wrecks` 13.12 →
13.14 ms (76.1 FPS), `40 shots/s 150 / 60 m` 12.91 / 11.86 → 13.55 / 11.40 ms;
high `50 explosions 150 / 60 m` 22.29 / 22.66 → 22.27 / 23.63 ms (44.9 / 42.3
FPS), `+24 wrecks` 24.05 → 24.12 ms (41.5 FPS), `40 shots/s 150 m` 21.38 →
21.56 ms (46.4 FPS); `bench-view --perf-kills` (high, 40 vehicles destroyed in
2 s) 150 m 24.40 → 25.07 ms (41.0 → 39.9 FPS, effects script 1.05 → 1.02 ms),
60 m 23.34 → 22.15 ms (42.8 → 45.1 FPS, effects script 0.87 → 0.89 ms) —
within run-to-run noise.

Prompt 218 (Bocage landscape: unwarped rectangular fields, smooth dirt-track
ruts, fuller volumetric foliage shading, organic `env_hedge` lobes and
`forest_bocage.tres`; `just terrain-bench` & `just objects-bench` on
`test_large`, quality high, 1280 × 720, Apple M1 Max, 2026-11-25):
`terrain-bench` near 12.10 → 12.41 ms (80.6 FPS), middle 13.92 → 14.34 ms
(69.7 FPS), overview 13.55 → 14.30 ms (69.9 FPS), river 24.59 → 23.79 ms
(42.0 FPS); `objects-bench` near 50.20 → 45.79 ms (21.8 FPS), middle
32.06 → 28.37 ms (35.2 FPS), overview 16.94 → 15.94 ms (62.7 FPS), village
21.11 → 20.96 ms (47.7 FPS) — within run-to-run noise. `just ground-motion`:
`column_high grass` slide 0.14 px/frame (ncc 4–8 px 0.964), `survey_ground
grass` slide 0.05 px/frame (ncc 4–8 px 0.959).

Prompt 186 (surfaces per building, relief in `env.gdshader`; `just
objects-bench city_large --blocks-bench --quality=high`, 2026-11-21, warm
shader cache): 35 m 12.51 → 12.47 ms, 110 m 14.52 → 14.49 ms, 350 m
15.59 → 15.87 ms per frame, draw calls unchanged. The first run after the
shader change had one 784 ms frame at 110 m: the new pipeline compiled
when first seen. Cost in the shader: one derivative bump per pixel of every
env material, one extra noise per clay roof pixel; the spall noise only on
buildings with `spall`.

Prompt 165 (hidden units as silhouettes, `unit_xray.gdshader`; `just
bench-view`, 2026-11-21, same machine, the same run with the setting off as
comparison): the stencil writes in the unit shaders cost nothing (draw calls
as before); the silhouette pass adds up to 1230 draw calls at 600 m (render
CPU +0.0–0.2 ms), the script ("unit markers") 0.32–0.41 → 0.45–0.71 ms per
frame; frame times moved by +0.2–0.6 ms, within the run-to-run noise of
about ±0.5 ms. Checking every unit every frame cost 0.6 ms: now once per
tick or on a change; squads beyond 300 m from the camera get none.

Prompt 164 (own-unit markers, `unit_highlight.gd`): `just bench-view`
reports them as "unit markers": 0.36–0.49 ms per frame with 1125 soldiers
(after warm-up). The markers are one MultiMesh, rebuilt only on a new tick
or when the hover changes (every frame: 1.2 ms).

Prompt 098 (fog of war as a translucent layer, `fog_of_war.gd`: two
screen-space quads, B-spline mask, screen-texture desaturation; mask fade in
`SimHost.vision_mask_fade`): `just bench-view --perf-quick`, 2026-11-20,
standing at 40 / 150 / 600 m: 70.3 / 74.3 / 81.0 → 68.2 / 72.5 / 78.9 FPS,
frame time +0.35 ms (about 2–3 %; the screen texture is already copied for
the water).

Prompt 097 (sight and direct fire 1/8, vehicles at real speed;
`just bench --runs 3`, 2026-11-20, same machine): mean sim tick 5.13 → 2.87 ms,
p99 9.24 → 6.43 ms, max 11.1 → 8.6 ms. Vision (half the sight range, a
quarter of the cells) 2.29 → 0.61 ms mean, combat 0.23 → 0.15 ms; paths
1.67 → 1.28 ms.

`just bench --runs 3` (6000 ticks = 5 min game time, seed 1, minimum per
tick of 3 runs, release, Apple M1 Max, 2026-11-15). "Before" and "after"
are prompt 016 alone (end hash `0x21c325f3290ca7fd` both); "with 021/023"
is the state after merging terrain deformation and base building (new
rules, end hash `0x6603281bb9fb609c`).

| ms per tick | Before mean | p99 | max | After mean | p99 | max | With 021/023 mean | p99 | max |
|---|---|---|---|---|---|---|---|---|---|
| **Sim tick** | 5.21 | 31.7 | 65.4 | **3.96** | **7.2** | **7.9** | **4.66** | **7.7** | **8.5** |
| · commands | 0.00 | 0.01 | 0.03 | 0.00 | 0.01 | 0.03 | 0.00 | 0.01 | 0.04 |
| · paths (A\*, budget) | 2.23 | 4.65 | 6.5 | 2.20 | 4.53 | 5.3 | 2.46 | 4.29 | 5.0 |
| · combat (targets, aim, fire) | 0.21 | 0.56 | 1.0 | 0.18 | 0.55 | 1.1 | 0.17 | 0.57 | 1.1 |
| · movement (separation) | 0.46 | 0.86 | 0.93 | 0.26 | 0.42 | 0.47 | 0.26 | 0.39 | 0.43 |
| · squads | 0.18 | 0.23 | 0.27 | 0.18 | 0.23 | 0.28 | 0.18 | 0.22 | 0.27 |
| · projectiles (and crushing) | 0.63 | 24.6 | 58.5 | 0.03 | 0.31 | 0.69 | 0.03 | 0.31 | 0.79 |
| · destruction (and craters) | 0.09 | 0.00 | 27.1 | 0.00 | 0.00 | 0.66 | 0.00 | 0.02 | 1.0 |
| · economy | – | – | – | – | – | – | 0.00 | 0.00 | 0.00 |
| · vision (budget) | 1.41 | 2.86 | 3.0 | 1.10 | 2.19 | 2.3 | 1.56 | 2.73 | 2.9 |
| AI think (both) | 0.09 | 0.30 | 0.47 | 0.06 | 0.26 | 0.46 | 0.06 | 0.26 | 0.45 |
| Snapshot | 0.04 | 0.05 | 0.05 | 0.02 | 0.03 | 0.03 | 0.02 | 0.03 | 0.03 |

Vision costs more with craters: every crater changes the ground of vision
cells and queues the viewsheds that cover them. `just crater-bench` with
16 stacked craters per tick (the case that closes path cells): 22 / 24 ms
per tick with the full relabeling, 6.0 / 6.7 ms with the local one, same
state hash.

Salvos into a wood (prompt 085, `just salvo-bench <map>`: the densest 64 m
square of trees, 200 moving units, release, Apple M1 Max). Big blasts fell
and strip the trees around them; felled trees rebuild path and vision cells,
bare ones vision cells only, overlapping areas joined per tick:

| Map | Salvo | Felled / bare | Ticks before | Worst tick |
|---|---|---|---|---|
| `test_large` | 16 × 13.2 cm, 2 per tick | 24 / 73 | max 5.6 ms | 11.4 ms |
| `test_large` | 18 × 15 cm, 6 per tick | 69 / 70 | max 5.4 ms | 14.3 ms (70 trees in the tick) |
| `city_large` | 16 × 13.2 cm, 2 per tick | 17 / 83 | max 9.3 ms | 10.2 ms |
| `city_large` | 18 × 15 cm, 6 per tick | 74 / 70 | max 8.8 ms | 11.9 ms (70 trees in the tick) |

Far below the 50 ms tick budget. In Godot at most six changed trees per frame
get leaf, splinter and dust bursts (`effects.gd`), the rest change silently.

Trees in the wind (prompt 086): `just objects-bench` (the densest wood of
`test_large`, quality of the settings, Apple M1 Max) before and after the
new wind function: near 15 m 43.5 / 43.3 ms, middle 120 m 31.9 / 31.8 ms,
overview 600 m 15.1 / 15.1 ms, village 19.4 / 19.4 ms: no change (the
bend, the gust and the flutter are a dozen sines per vertex, also in the
shadow passes). The wood itself is slow in this bench with shadows (23 FPS
near, 88 without them), before and after alike; not part of prompt 086.

Cloud shadows (prompt 087): `just bench-view --quality=<q>` (`bench_large`,
Apple M1 Max) with and without them (`--no-cloud-shadows`), frame time in ms
standing at 40 / 150 / 600 m:

| Quality | With | Without |
|---|---|---|
| high | 13.64 / 13.16 / 12.41 | 13.61 / 13.32 / 12.29 |
| medium | 11.26 / 12.88 / 11.08 | 11.21 / 12.81 / 11.07 |
| low | 10.84 / 10.77 / 10.00 | 10.78 / 10.76 / 9.98 |

At most 0.6 % apart, within the noise of two runs (two texture reads per
pixel in the light function, the same in every shader); the battle phase
varies by ±10 % between runs with the AI's decisions either way. They stay
on at every quality, including low.

Shadow distance in steps (prompt 090): `just bench-view --perf-quick`
(quality high, Apple M1 Max, one run each) with the steps and with the
gliding distance (`--no-shadow-steps`), frame time in ms standing at
40 / 150 / 600 m: 14.69 / 13.77 / 12.66 against 14.48 / 13.73 / 12.48
(1.4 %, 0.3 %, 1.4 % slower: the shadows reach up to 1.6 times as far, so
more objects fall into them: 495 against 416 draw calls at 40 m). Medium
and low were not measured.

All simulation budgets are met. What changed:

1. **Path components** (`PathGrid::relabel_components_in`): every wreck
   (`set_path_obstacle`) and every crushed or destroyed object relabeled the
   connected regions of the whole path grid, about 8 ms per component grid
   and three grids in this match: the spikes of 25–65 ms. Now flood fills
   within 32 m of the changed cells decide which regions the changed cells
   belong to; when the pieces of a region do not meet there, flood fills
   grow from all pieces in turn until at most one still grows (a pocket
   behind a cluster of wrecks costs its own size). Only a merge of two
   regions labels the whole grid. A randomized test compares the partition
   with a full labeling after 400 changes. With 16 m instead of 32 m, wreck
   clusters fell back to the full labeling now and then.
2. **Unit grid** (`sim::spatial::UnitGrid`, 64 m cells, counting sort,
   rebuilt before combat and before projectile flight): separation,
   automatic targets, the line of fire and projectile hits look at the
   units of the cells around their box instead of all units.
3. **Snapshots** are built into reused buffers and filtered while they are
   built (`Sim::snapshot_into`); the AI's view uses the same path.
4. The common case of the bridge-railing check is inlined into A\*.

**Scaling** (1004 units, 4500 soldiers: the scenario with twice the units
per group; 3000 ticks, minimum of 2 runs; no budget):

| ms per tick | Without unit grid | With unit grid |
|---|---|---|
| Sim tick, mean / p99 / max | 9.53 / 12.5 / 13.6 | 6.97 / 9.4 / 10.8 |
| · movement | 2.42 | 0.68 |
| · combat | 0.73 | 0.43 |
| · paths | 3.50 | 3.48 |
| · vision | 2.42 | 1.92 |

Separation was O(n²) and grows fastest; with the grid the tick is dominated
by the budgeted work (paths, vision), which does not grow with the number
of units. Path search runs into its budget of 32 768 expansions
(`NODE_BUDGET_PER_TICK`, about 3.6 ms) in most ticks of the approach;
vision into its 400 000 ray steps in few.


## Presentation

`just bench-view` (1920 × 1080, V-Sync off, Apple M1 Max, Metal, debug
bridge; the local player sees 254 units and 1125 soldiers, the rest is in
the fog). Frames per second, mean frame time in brackets:

Measured after merging prompts 021 and 023 (the "before" column is the
state before prompt 016):

| View | Before, high | After, high | After, medium |
|---|---|---|---|
| standing, 40 m | 13.0 (77 ms) | 92.9 (10.8 ms) | 113.3 (8.8 ms) |
| standing, 150 m | 14.3 (70 ms) | 89.0 (11.2 ms) | 91.1 (11.0 ms) |
| standing, 600 m | 30.5 (33 ms) | 101.2 (9.9 ms) | 109.3 (9.2 ms) |
| battle, 40 m | 10.7 (94 ms) | 75.1 (13.3 ms) | 81.1 (12.3 ms) |
| battle, 150 m | 9.5 (105 ms) | 68.2 (14.7 ms) | 73.4 (13.6 ms) |
| battle, 600 m | 24.3 (41 ms) | 55.7 (18.0 ms) | 61.2 (16.3 ms) |

Draw calls standing at 150 / 600 m: 2 525 / 6 579 before, 679 / 1 109
after. The battle views follow the front and differ a little from run to
run. Medium and high are close: the frame is limited by the CPU (engine,
scripts, the simulation), not by the GPU.

**Budgets:** all met, the battle at 600 m in medium just (61 FPS); its p99
frame (33 ms) comes from frames that run a tick of the debug-build
simulation (about 9 ms against 4 ms in release, every third frame) on top
of hundreds of particle emitters.

What changed, by effect:

1. **Fog lookups** (`fog_of_war.state_at`): effects ask whether a point is
   visible for every vehicle and every shot, and each call fetched the
   whole 250 KB vision image from the bridge: 41 ms per frame with 125
   tanks. It now reads the bytes cached with each upload.
2. **Infantry** (`infantry_view.gd`): squads outside the camera's view are
   skipped, squads beyond 260 m updated every 4th frame, soldiers set up
   without shadows (also those never drawn), soldiers beyond 450 m drawn as
   MultiMesh instances, soldier nodes top-level (a moving squad does not
   drag its skeletons along). See [INFANTRY.md](INFANTRY.md#performance-prompt-022).
3. **Vehicle models** (`unit_merge.gd`): static parts merged per unit type
   into one hull and one turret mesh (since prompt 077 a third for the
   `Gun`, which recoils: +1-2 draw calls per gun vehicle, ~0.5 ms at "high"
   on test_small); emptied leaf parts freed. A Panzer IV
   went from about 40 mesh nodes to 2 meshes (3 with the gun); the shader instance-uniform
   buffer no longer overflows ("Too many instances using shader instance
   variables" with 250 tanks).
4. **Per-frame scripts:** `combat_view` searched every unit's model for
   its turret every frame (hundreds of skeleton nodes per squad); `effects`
   read all unit types every frame and all aim directions per shot;
   `main.gd` looked up nodes by path and moved standing units. All cached
   or skipped.
5. **Bridge:** snapshots only for the two ticks a frame interpolates
   between, built into reused buffers.

Script time per system is printed by the bench; after the changes, in the
battle: units 0.7 ms, infantry 1.6 ms, combat view 0.6 ms, effects
0.8–1.0 ms, terrain chunks 0.9–1.3 ms.

**Instance uniforms** (measured 17.11.2026, prompt 068 side check): with
the 12 821 map object nodes of `test_large` (each with biome-look instance
uniforms) plus units and effects, `just bench-view` printed about 3 200
"Too many instances using shader instance variables" errors with
`buffer_size` 262 144, at commit 59e7826 as well as after prompts 062/063
(not a regression of those). `project.godot` now sets 1 048 576 (16 MB of
GPU memory): no errors, frame rates unchanged. The battle at 600 m measured
38–40 FPS in all three runs (old commit, HEAD, larger buffer), under the
budget of 45 already before prompts 062/063; not investigated further.

**Tall grass** (prompt 073): `TALL_AB=1 just terrain-bench tall_grass_test`
measures the stand against the same ground as plain meadow; on high it
costs 1–3 ms (most at 35 m, where the plants have all their blades), and
the test map stays just under 60 FPS at 80 and 110 m on high, where it
runs at 60–67 FPS as plain meadow; medium and low stay at the 120 FPS
cap. Table and flicker measurements: [ARCHITECTURE.md](ARCHITECTURE.md#tall-grass-prompt-073).

**Camera tilt** (prompt 096): `just bench-view --perf-quick --perf-tilts`
measures the standing views with the tilt of the zoom, tilted as flat
(25°) and as steep (85°) as the camera goes. A flat view shows ground up
to 2.4 camera distances deep instead of 1.4, so more is drawn. Measured
on high with other sessions working on the same machine (the absolute
rates are below the table above; compare the columns of this run only),
window 1280 × 720 interface pixels:

| View | Tilt of the zoom | Flat (25°) | Steep (85°) |
|---|---|---|---|
| standing, 40 m | 68.2 FPS (14.7 ms), 589 draw calls | 57.3 (17.4 ms), 817 | 69.7 (14.4 ms), 506 |
| standing, 150 m | 67.7 (14.8 ms), 913 | 57.1 (17.5 ms), 1 795 | 66.6 (15.0 ms), 909 |
| standing, 600 m | 78.5 (12.7 ms), 1 660 | 58.9 (17.0 ms), 5 873 | 81.2 (12.3 ms), 1 474 |

The flattest view costs 3–4 ms per frame (16–25 % of the frame rate; at
600 m it has 3.5 times the draw calls), the steepest costs nothing. The
limit stays at 25°: the flat view is the player's choice and one key away
from the normal one. Not measured: the battle views tilted flat, and a
machine without other load.

**Camera up to the sky** (prompt 246, 2026-11-30): measured on the Mac mini
M1 of this session, far below the M1 Max of the other tables (bare ground
already under 40 FPS, the benchmark army at 9–15 FPS), so only the columns
of one run compare: the flattest view now (sky in view: 10° classic, 16°
wide) against the flattest view before the prompt (25° / 32°, "ground"),
same map, distance and perspective. `--perf-tilts` measures "ground" too;
other maps by calling the bench with another scenario:
`$GODOT --path godot res://scenes/main.tscn -- --scenario=<bench>.toml --ai=hard
--perf-bench --perf-quick --perf-tilts --perf-distances=40,150
--camera-perspective=<id> --quality=high` (window 1920 × 1080, quality high,
504 units and 2250 soldiers standing in view; the wide view at 24 and 90 m,
the same zoom percent). Frame time in ms, flattest before → now:

| Map | classic 40 m | classic 150 m | wide 24 m | wide 90 m |
|---|---|---|---|---|
| `test_large` (`bench_large`) | 92.9 → 99.9 (+8 %) | 91.9 → 101.2 (+10 %) | 97.8 → 107.8 (+10 %) | 100.3 → 103.7 (+3 %) |
| `dune_coast` (`bench_dune`) | 93.0 → 95.3 (+2 %) | 90.7 → 89.0 (−2 %) | 100.2 → 98.2 (−2 %) | 104.1 → 98.1 (−6 %) |
| `city_large` (`bench_city`) | 76.8 → 100.2 (+30 %) | 98.7 → 111.7 (+13 %) | 83.6 → 130.4 (+56 %) | 116.0 → 121.0 (+4 %) |

Draw calls grow 1.3–2.7 times (city wide 24 m: 2 169 → 5 866). On open
land and the coast the flat view stays within the aim of 15 %; close up in
the city it does not. Tried there: the far plane and the closing haze at
2 km, 1 km and 0.4 km (`HORIZON_MAX_M`) — the city wide view at 24 m stays
at 118–130 ms, so the far houses are not the cost: a flat view over the
whole standing army (it stands in front of the camera to the horizon) is.
The shadow reach is held at the old flattest view's (`reach_pitch`, classic
150 m: 8 329 → 6 244 draw calls), grass, scatter and small objects keep
their fixed ranges. Kept at 2 km for the look; the close city view tilted
flat stays an open point (a lighter army or the real battle views were not
measured). Single runs, ±10 % (one rerun of `bench_large` classic 150 m:
126 → 101 ms).

**Depth of field by view angle** (prompt 183): `just bench-view --perf-quick
--perf-tilts --perf-distances=30,40 --perf-dof=subtle` (`--perf-dof=` sets the
mode for the run, not saved), on high, window 1280 × 720, before and after the
rule (near blur off when flat, far blur from a screen row):

| View | Before | After |
|---|---|---|
| standing, 30 m, tilt of the zoom | 69.8 FPS (14.33 ms) | 71.4 (14.00 ms) |
| standing, 40 m, tilt of the zoom | 75.7 (13.20 ms) | 76.1 (13.14 ms) |
| standing, 30 m, flat (25°) | 70.4 (14.21 ms) | 69.8 (14.33 ms) |
| standing, 40 m, flat (25°) | 58.9 (16.98 ms) | 59.5 (16.79 ms) |
| standing, 30 m, steep (85°) | 83.5 (11.98 ms) | 81.5 (12.26 ms) |
| standing, 40 m, steep (85°) | 78.7 (12.70 ms) | 77.6 (12.88 ms) |

No difference beyond the noise of a run (±2 FPS both ways; the steep view
runs the same code as before). Switching the near blur off when flat saves
nothing measurable on this machine.

**Camera perspectives** (prompt 217, 2026-11-25): `just bench-view --perf-quick
--perf-dof=off` against the same with `--camera-perspective=wide`, on high,
window 1280 × 720, M1 Max. The wide view is measured at the same zoom
percent (0.6 times the distance, units as large on the screen): 24, 90 and
360 m for the classic 40, 150 and 600 m. It shows ground 4 camera distances
deep instead of 1.4 close up, and 82° wide instead of 51°.

`bench_large` (254 units, 1125 soldiers, open fields of `test_large`):

| View | Classic | Wide |
|---|---|---|
| standing, 40 m | 63.9 FPS (15.64 ms), 777 draw calls | 54.0 (18.54 ms), 1 459 |
| standing, 150 m | 61.5 (16.26 ms), 1 596 | 54.3 (18.41 ms), 2 931 |
| standing, 600 m | 67.0 (14.93 ms), 2 960 | 54.5 (18.36 ms), 5 605 |

Fields and villages (`--battle=valley_fields/all_units --perf-bench
--perf-quick --perf-dof=off`, 271 units, the battle's first minute running):

| View | Classic | Wide |
|---|---|---|
| standing, 40 m | 48.2 FPS (20.73 ms), 584 draw calls | 45.0 (22.23 ms), 976 |
| standing, 150 m | 46.0 (21.76 ms), 1 436 | 37.8 (26.49 ms), 4 494 |
| standing, 600 m | 34.5 (29.00 ms), 7 575 | 29.3 (34.08 ms), 12 288 |

The wide view costs 2–3.5 ms per frame on open ground and 1.5–5 ms among
fields and villages (6–19 % of the frame rate), with 1.7–3 times the draw
calls: more ground, trees and houses are in the picture. It is an option
and classic stays the default. Two things were found on the way: at the
farthest zoom the wide view first ran at 29 FPS (9 400 draw calls), because
soldiers pick their far forms by meters and the wide camera stands nearer;
they now count by the size on the screen (`detail_distance_factor`,
[ARCHITECTURE.md](ARCHITECTURE.md), "Camera rig"). Shadow cascades by the
view angle changed nothing measurable (they are for the resolution in the
foreground). Not measured: battle views, medium and low, a machine without
other load (single runs, ±2 FPS; `valley_fields` runs under its 45 FPS
budget in the classic view too at 600 m).

**Map surround** (prompt 222, 2026-11-25): `just bench-view --perf-quick
--perf-edge --perf-dof=off` classic and with `--camera-perspective=wide` on
`test_large` (4 km, `bench_large.toml`, quality high, 1280 × 720, M1 Max).
The new `edge, 150 m` view places the camera 15 m inside the north edge looking
straight out across the surround (classic 150 m, wide 90 m).

| View | Classic before → after | Wide before → after |
|---|---|---|
| standing, 40 m | 63.1 → 64.1 FPS (15.84 → 15.60 ms) | 51.5 → 53.0 FPS (19.43 → 18.88 ms) |
| standing, 150 m | 62.5 → 63.1 FPS (16.00 → 15.85 ms) | 52.5 → 53.4 FPS (19.03 → 18.72 ms) |
| standing, 600 m | 66.2 → 66.2 FPS (15.11 → 15.11 ms) | 52.2 → 53.5 FPS (19.15 → 18.71 ms) |
| edge, 150 m (surround in view) | 40.9 → 40.1 FPS (24.46 → 24.91 ms, +0.45 ms, 794 → 797 draw calls) | 35.5 → 34.9 FPS (28.18 → 28.65 ms, +0.47 ms, 1 398 → 1 400 draw calls) |

Cost at the map edge is **+0.45 ms** (classic) and **+0.47 ms** (wide) with
+2–3 draw calls (1 land skirt mesh, no shadows, plus frustum-culled far-tree
MultiMeshes), well within the 1 ms budget; inland standing views show zero
regression. Map load time on 4 km `test_large` adds ~210 ms (1.16 → 1.37 s).
On quality `low`, the surround mesh and trees are disabled completely (0 draw
calls; sky/haze horizon fallback).

**Shader work per pixel** (prompt 203, 2026-11-25): noises skipped where a
slot or a biome does not use them (`big` / `grain` in `env.gdshader`, snow
without snow, mud, dust and snow of the units, the soldiers' grain from game
height), `light()` skipped for pixels in shadow or turned away, one cloud
lookup per terrain pixel instead of two; against that a little relief on
units, rock, bark, wood and sheet. `just bench-view --perf-quick` and `just
objects-bench city_large --blocks-bench`, on high, window 1280 × 720, old and
new shaders in turn (old, new, old, new; mean frame time of the two runs,
the single runs in brackets):

| View | Before | After |
|---|---|---|
| standing, 40 m | 17.03 ms (16.83, 17.23) | 16.82 ms (16.60, 17.04) |
| standing, 150 m | 16.63 ms (16.55, 16.70) | 16.54 ms (16.39, 16.69) |
| standing, 600 m | 15.44 ms (15.60, 15.28) | 15.13 ms (15.02, 15.23) |
| blocks, 35 m | 13.07 ms (12.88, 13.26) | 13.22 ms (13.27, 13.17) |
| blocks, 110 m | 15.56 ms (15.52, 15.59) | 15.59 ms (15.60, 15.57) |
| blocks, 350 m | 16.88 ms (16.82, 16.94) | 16.69 ms (16.55, 16.83) |

No difference beyond the noise of a run (about ±0.3 ms): these views are
limited by the CPU (scripts, the simulation, draw calls), not by the pixels,
as the tables above already showed; draw calls and primitives are the same.
The saved work only shows where the GPU is the limit (a larger window, a
weaker GPU); that was not measured.

Flicker, same day, old and new shaders: `just ground-motion` gives the same
numbers for both (slide and every band of the three ground windows, to the
third digit), `just ground-motion --roofs` the same at 15 and 35 m and at
110 m a 4–8 px match of 0.449 instead of 0.433. Neither measures walls,
trunks or vehicles, where the filtered patterns of prompt 203 are.

**HUD** (prompt 031: minimap, unit panel, command bar, events, waypoint
lines; budget 1 ms per frame): the bench prints it as "hud"; the battle views
have a dozen units selected. Measured with five other sessions building and
testing on the same machine (frame rates of that run are not comparable to
the table above): standing 0.24–0.27 ms, battle 0.70–0.83 ms per frame. The
minimap dots are one MultiMesh buffer filled by the bridge; the ground image
is built once (`test_large`: 500 × 500 cells).

Far camera distances (prompt 103, 20.11.2026, `just bench-view
--perf-distances=600,1000,1500`, 1280 × 720, M1 Max): standing 76 / 68 /
59 FPS (draw calls 1 455 / 5 048 / 8 720), battle 57 / 46 / 40 FPS (render
CPU 2.5 / 4.1 / 5.5 ms). A plain zoom limit beyond 600 m would cost 20-30 %
of the frame rate, so the game keeps 600 m and the overview (up to 1200 m)
turns shadows and decoration off.

Range circles (prompt 099, 20.11.2026): with the bench's dozen selected
units only the active one gets circles. Battle views 0.95–1.12 ms "hud" with
circles, 0.83–1.04 ms with both circle settings at `never` (same session):
about 0.1 ms for the circles. The target preview costs nothing while no
right button is held.

Vehicle tracks and ground effects (prompt 104, 20.11.2026, `just bench-view
--perf-column`: 30 tanks drive in a column across `test_large`, followed at
60 and 150 m, high, 1280 × 720, M1 Max): before 70.3 / 75.9 FPS (frame
14.22 / 13.18 ms), after 68.1 / 72.7 FPS (14.68 / 13.75 ms), about 3–4 %.
Scripts: tracks 0.15 ms (stamping every other frame; the bench adds them to
"effects", 0.84 ms against 0.57 ms before, the rest is the dust and clod
emitters by ground), the remaining 0.3 ms are the GPU's: three more samples
of the track raster in the terrain shader and the raster pass (a 2048²
window, drawn every second frame while stamps come in, once a second for
the fading). Memory: the raster 16 MB at high (RGBA8), the stamp ring 2 MB.
Graphics quality: `fx_track_texels` 0 turns tracks off; low draws 1024 ×
0.5 m and no clods, snow dust or spray (`fx_ground_fx`). Since prompt 150
snow is drawn by the dust trail in snow white at every quality, without the
snow dust emitter (it stalled the GPU with a few hundred tanks on the snow;
"Snow pass" below).

Kill sequences and state marks (prompt 105, 21.11.2026, `just bench-view
--perf-kills`: 40 own vehicles of `bench_large` destroyed within 2 s for the
presentation, measured at 150 m while the sequences run and at 60 m while
the wrecks burn, high, 1280 × 720, M1 Max): before (one explosion per kill)
51.7 / 47.4 FPS (frame 19.33 / 21.09 ms), after 49.2 / 47.7 FPS (20.32 /
20.95 ms; two more runs 48.2 / 44.7 and 47.6 / 46.5 before the core flash
and the fire stage's fireball were dropped). Scripts: effects 0.89 → 1.00
ms, HUD (state marks) 0.38 → 0.48 ms at 150 m; the rest is GPU overdraw of
the extra bursts (flame jet, smoke puffs, flares) over the 2–5 s of a
sequence. The battle views of `--perf-battle` before: 62.1 / 57.9 / 47.3
FPS at 40 / 150 / 600 m (the armies did not meet within the 150 s timeout).


### Gun crews (prompt 193)

`just bench-battery` (`data/scenarios/gun_crews.toml`: a firing battery of
six leFH 18 in the middle of the picture, twelve crewed guns with 80 men
in all, quality high, depth of field "miniature", window 1280 × 720, Apple
M1 Max, debug bridge, 2026-11-22), A/B in one run with the figures on and
off:

| View | crews on | crews off | gun crew script | draw calls on / off |
|---|---|---|---|---|
| battery, 40 m | 67.5 FPS (14.82 ms) | 68.5 FPS (14.61 ms) | 0.55 ms | 2 130 / 681 |
| battery, 150 m | 74.9 FPS (13.36 ms) | 75.8 FPS (13.20 ms) | 0.48 ms | 1 420 / 716 |

About 1.3 % of the frame for 80 figures; the extra draw calls are the
soldiers' body, gear and weapon surfaces (and shadows within 70 m). The
infantry LOD bands apply (every third frame to 260 m, frozen to 450 m,
hidden beyond).

Prompt 229 (gun crew polish & artillery firing details: `Weapon_*` hidden on
gun crews, shared `HeldShell` & `AmmoCrate` meshes, `gun_brace` ear-covering
clip for `>= 100 mm`, single-`MultiMeshInstance3D` `shell_casings.gd` ring
buffer [1 draw call, `MAX_CASINGS = 512`, off on `low`], heavier `howitzer`
muzzle dust fan & `0.78 m` recoil cap for `>= 120 mm`; `just bench-battery`
and `just effects-bench`, 1280 × 720, Apple M1 Max, 2026-11-26):

| View (`high`) | Before (Prompt 227) | After (Prompt 229) |
|---|---|---|
| `bench-battery` on 40 m (13 crewed guns) | 80.2 FPS (12.46 ms), 1 030 DC, `gun crews` 0.23 ms | **78.8 FPS (12.69 ms)**, **963 DC** (−67 DC), `gun crews` 0.26 ms, `effects` 0.25 ms |
| `bench-battery` on 150 m | 85.6 FPS (11.68 ms), 788 DC, `gun crews` 0.24 ms | **83.4 FPS (11.99 ms)**, **786 DC**, `gun crews` 0.29 ms, `effects` 0.24 ms |
| `effects-bench` 40 shots/s 150 / 60 m (`low`) | — | **132.5 / 140.3 FPS** (7.55 / 7.13 ms) |
| `effects-bench` 40 shots/s 150 / 60 m (`medium`) | 13.55 / 11.40 ms (Prompt 220) | **82.9 / 88.6 FPS** (12.06 / 11.29 ms) |
| `effects-bench` 40 shots/s 150 / 60 m (`high`) | 21.56 ms / 46.4 FPS at 150 m (Prompt 220) | **61.6 / 66.9 FPS** (16.22 / 14.94 ms) |

## City houses (prompt 134)

`city_quarter` (0.9 km, 766 objects: 15 perimeter blocks of 30–40 city
houses, a palace of four curved wings and three pavilions, a quadrangle,
court houses and trees) measured on 29.11.2026, Apple M1 Max, debug
bridge, window 1280 × 720, the marker `blocks` in the middle of the town.

| What | Command | Result | Budget |
|---|---|---|---|
| Frame rate over the quarter | `just objects-bench city_quarter --blocks-bench --quality=…` at 35 / 110 / 350 m | high 95 / 97 / 93 FPS, medium 120 / 120 / 120 (vsync), low 120 / 120 / 120 (vsync); 577 / 1 188 / 3 897 draw calls on high, 1.1–2.8 M triangles | ≥ 60 FPS |
| Triangles per house | `just validate-env` | 1 980–4 690 per variant (budget 6 000) | 6 000 |

**A city of 120 blocks (prompt 136)** holds about eight times the houses
of the quarter (some 3 600 houses on 3.6 × 2.4 km). The views of the game
see a part of it the size of the quarter: at 350 m the camera already
shows the whole quarter (3 900 draw calls, 93 FPS on high), the same
order as `city_large` with its 132 apartment blocks (3 676 draw calls,
78 FPS on high, below). So the estimate for 120 blocks is 75–90 FPS on
high and the vsync on medium; the instances are batched per kind and
variant (`map_objects.gd`), so the larger count adds culling time on the
CPU (render CPU 1.4 ms here, a few ms then), not draw calls. Nothing had to
be merged or lengthened; if prompt 136 measures less than 60 FPS on high,
the first step is fewer, longer straight pieces (`storeys = [6]` uses only
the 20 and 24 m pieces), then merged far houses.

## Large city (prompt 079)

`city_large` (3 km, 59 699 objects: 132 apartment blocks, 16 other city
buildings, 1 292 houses, 48 333 trees) measured on 17.11.2026, Apple M1
Max, release simulation, debug bridge. The machine was busy (load 6–9),
so `test_large` was measured again in the same session for comparison;
both are slower than the tables above.

| What | Command | city_large | test_large (same session) | Budget |
|---|---|---|---|---|
| Sim tick, big battle | `just bench --scenario data/scenarios/bench_city.toml --runs 2` (504 units, the armies of `bench_large` 1.5 km apart in front of the city, 6000 ticks) | mean 6.54, p99 11.5, max 15.5 ms (paths 2.10, vision 2.60, projectiles 1.04 ms) | `just bench --runs 2`: mean 5.62, p99 9.1, max 11.0 ms (paths 1.83, vision 2.91, projectiles 0.04 ms) | 5 / 10 / 20 ms |
| AI think per tick | same | 0.30 ms mean | 0.30 ms | 0.5 ms |
| Pathfinding | `just path-bench city_large` with `--range-m 1400` (200 single orders across the map) / `600` (inside the city) | planning ticks 7.16 / 7.22 ms mean, p99 9.9 / 9.2 ms; 35 100 / 3 760 expansions per request | planning ticks 5.27–5.29 ms mean, p99 7.5 ms; 113 000 expansions per request | – |
| Vision | `just vision-bench city_large` (500 units) | 9.16 ms mean (6.82 with one-cell sight), 293 000 ray steps per tick | 6.27 ms (4.45), 208 000 | ray steps ≤ 400 000 |
| Fire | `just fire-bench 40 6000 city_large` (a burning ring cell: 5 blocks and the courtyard) | 19 fires started, 25 burnt out, farthest fire 51 m from the cell center (the cell reaches 50 m: the streets stop it); tick mean 2.11 ms, max 13.4 ms | `town_small`: 2.02 ms, max 5.4 ms | 50 ms |
| Frame rate over the block quarter | `just objects-bench city_large --blocks-bench --quality=…` at 35 / 110 / 350 m | high 98 / 85 / 78 FPS, medium 161 / 150 / 134, low 256 / 235 / 183; 260 / 704 / 3 676 draw calls, 0.6–1.4 M triangles | – | ≥ 60 FPS |
| Frame rate with the battle | `godot … -- --scenario=bench_city.toml --ai=hard --perf-bench` (standing 40 / 150 / 600 m, battle 40 / 150 / 600 m) | medium 52 / 38 / 67, battle 49 / 47 / 30 FPS; high 51 / 37 / 59, battle 43 / 42 / 26 FPS | `bench_large` medium: 48 / 48 / 51, battle 40 / 37 / 30 FPS (window not drawable for part of the run) | ≥ 60 FPS medium |
| Loading and files | `just map-info city_large` | 3.68 MB files (height.png 1.1 MB, objects.csv 2.4 MB), 11.3 MB in memory, decode 37 ms, objects 34 ms | 6.8 MB files (objects.csv 3.9 MB), 20 MB, 69 + 52 ms (table in MAPS.md) | – |

Reading the numbers:

- **Simulation:** the city costs about 16 % more per tick than
  `test_large` in the same session: the path search expands nodes more
  slowly in the dense grid (the budget per tick is the same) and the
  projectile phase (which also runs fire, works and crossings) costs
  1 ms instead of 0.04 ms. Both maps miss the mean budget of 5 ms on the
  busy machine today; the city is not the cause. The phase difference of
  the projectile step was not investigated further (open).
- **Vision:** the many sight-blocking objects (blocks, houses, woods)
  make each ray step dearer; the ray budget per tick holds.
- **Frame rate:** over the block quarter every quality is well above
  60 FPS. With 504 units in view no view reaches 60 FPS today on either
  map; the battle runs at the rates of `test_large`, the standing army at
  150 m is 20 % slower (it stands in front of a wood: 3 000 draw calls,
  infantry script 5 ms). Measuring on a quiet machine is open.
- **Fire:** streets of 12 and 16 m are firebreaks (road terrain), so a
  burning cell stays a burning cell.

## Harbor city (prompt 081)

`harbor_city` (3.6 km × 2.4 km from real geodata, 16 683 objects: 1 455
buildings, 10 133 trees and palms, 3 741 bushes, 1 354 hedge pieces)
measured on 17.11.2026, Apple M1 Max, release simulation, debug bridge,
machine otherwise idle.

| What | Command | harbor_city | test_large (same session) | Budget |
|---|---|---|---|---|
| Sim tick, battle | `just bench --scenario data/scenarios/bench_harbor.toml --runs 2` (254 units, half the armies of `bench_large` on the levelled ground at the four starts, 3 km apart; the town leaves no room for the full armies; 18 spawn points lie on blocked cells) | mean 4.62, p99 7.98, max 10.7 ms (paths 1.70, vision 2.49, projectiles 0.06 ms) | `just bench --runs 2` (504 units): mean 5.63, p99 9.1, max 10.7 ms (paths 1.83, vision 2.92) | 5 / 10 / 20 ms |
| AI think per tick | same | 0.10 ms mean, 1.3 ms max | 0.30 ms | 0.5 ms |
| Pathfinding | `just path-bench harbor_city` (200 single orders around the map center, ±1800 m / `--range-m 600`) | planning ticks 5.61 / 5.26 ms mean, p99 7.8 / 7.5 ms; 64 900 / 22 300 expansions per request; 14 / 16 of 271 / 274 requests fail (units spawned on the steep hillside at the center) | – | – |
| Vision | `just vision-bench harbor_city` (500 units) | 6.25 ms mean (4.17 with one-cell sight), 236 000 ray steps per tick | 6.38 ms (4.52), 208 000 | ray steps ≤ 400 000 |
| Frame rate over the town | `just objects-bench harbor_city --blocks-bench --quality=…` at 35 / 110 / 350 m | high 96 / 112 / 106 FPS, medium 135 / 161 / 151, low 192 / 226 / 203; 241 / 435 / 2 060 draw calls, 1.4–2.6 M triangles | – | ≥ 60 FPS |
| Frame rate with the battle | `godot … -- --scenario=bench_harbor.toml --ai=hard --perf-bench --quality=…` (standing 40 / 150 / 600 m, battle 40 / 150 / 600 m) | medium 72 / 67 / 124, battle 114 / 102 / 69 FPS; high 71 / 65 / 86, battle 89 / 93 / 71 FPS | – | ≥ 60 FPS |
| Loading and files | `just map-info harbor_city` | 2.16 MB files (height.png 1.42 MB, terrain.png 0.07 MB, objects.csv 0.68 MB), 10.8 MB in memory, decode 26 ms, objects 23 ms | 6.8 MB, 20 MB (table in MAPS.md) | – |
| Generating | `just gen-geo harbor_city` / `just gen-geo-check` | about 55 s (Python, one core) / about 55 s (two runs in parallel) | – | – |

Reading the numbers: every view stays above 60 FPS in every quality
measured; the standing armies at 150 m are the slowest view (65 FPS, the
infantry stands in front of a wood and the town). The simulation stays
within its budget with half the armies; the path search expands about
half as many nodes per long request as on `test_large` (the map is
narrower), and a third of the land is closed by grade, which the search
never enters.

### Harbor city in the Mediterranean biome (prompt 120)

`harbor_city` regenerated with the Mediterranean family and plants (18 344
objects: 1 498 buildings, 11 963 trees and palms, 3 534 macchia shrubs,
1 349 field-stone walls), measured on 23.11.2026, Apple M1 Max, debug
bridge, 1280 × 720 window, the forest version of the same session
(copied from git into a temporary map) beside it:

| `just objects-bench harbor_city --blocks-bench` at 35 / 110 / 350 m | Mediterranean | Forest (before) |
|---|---|---|
| high | 73.9 / 78.4 / 83.6 FPS; 371 / 530 / 2 521 draw calls, 2.0–2.9 M triangles | 76.2 / 79.0 / 86.6 FPS; 451 / 696 / 3 248 draw calls |
| medium | 103.9 / 111.1 / 120 FPS (vsync) | – |

Every view stays above 60 FPS on high and medium; the new trees cost
2–3 FPS (more trees with more cards), the houses fewer draw calls than the
town houses.

## Brick quarter (prompt 112)

`brick_quarter` (3.2 km × 2.2 km from real geodata, 7 331 objects: 5 628
buildings in street walls, 769 trees, 436 bushes, 498 hedge pieces)
measured on 23.11.2026, Apple M1 Max, release simulation, debug bridge.
`harbor_city` was measured again in the same session for comparison (the
machine was slower than on 17.11.).

| What | Command | brick_quarter | harbor_city (same session) | Budget |
|---|---|---|---|---|
| Sim tick, battle | `just bench --scenario data/scenarios/bench_brick.toml --runs 2` (254 units, half the armies of `bench_large` on the cleared ground at the four starts, about 2.8 km apart; 0 spawns on blocked cells) | mean 2.71, p99 6.65, max 8.03 ms (paths 1.81, vision 0.30, movement 0.39 ms); the armies do not meet within the 300 s | – | 5 / 10 / 20 ms |
| AI think per tick | same | 0.08 ms mean, 0.6 ms max | – | 0.5 ms |
| Pathfinding | `just path-bench brick_quarter` (200 single orders, ±1800 m) | planning ticks 5.43 ms mean, p99 6.5 ms; 4 378 expansions per request; 0 of 1 043 requests fail | – | – |
| Vision | `just vision-bench brick_quarter` (500 units) | 3.98 ms mean (3.13 with one-cell sight), 106 000 ray steps per tick (max 238 000) | – | ray steps ≤ 400 000 |
| Frame rate over the quarter | `just objects-bench brick_quarter --blocks-bench --quality=…` at 35 / 110 / 350 m | high 99 / 93 / 86 FPS, medium 120 / 120 / 120, low 120 / 120 / 120 (vsync); 527 / 804 / 4 231 draw calls, 1.0–3.2 M triangles | – | ≥ 60 FPS |
| Frame rate with the battle | `godot … -- --scenario=bench_brick.toml --ai=hard --perf-bench --quality=…` (standing 40 / 150 / 600 m, battle 40 / 150 / 600 m) | high 55 / 60 / 79, battle 95 / 80 / 65 FPS; medium – / 61 / 103, battle 107 / 102 / 69 FPS | high 59 / 62 / 76, battle 71 / 76 / 70 FPS | ≥ 60 FPS |
| Loading and files | `just map-info brick_quarter` | 1.21 MB files (height.png 0.85 MB, terrain.png 0.06 MB, objects.csv 0.30 MB), 8.8 MB in memory, decode 30 ms, objects 22 ms | 2.16 MB | – |
| Generating | `just gen-geo brick_quarter` / `just gen-geo-check brick_quarter` | about 55 s (Python, one core) / about 60 s (two runs in parallel) | about 55 s | – |

Reading the numbers: the quarter itself costs little (5 600 houses of
four kinds, drawn as multimeshes): above the quarter every quality stays
far above 60 FPS, and so does the battle. The only views under 60 FPS are
the standing armies at 40 and 150 m in quality high (55 and 60 FPS,
5 860 and 4 560 draw calls, the infantry script alone 3 ms); `harbor_city`
reached 59 and 62 FPS in the same session, so the 1 116 standing soldiers
are the limit, and the street walls cost about 4 FPS more in the close
view [provisional: the number of buildings was not lowered; measure on a
quiet machine]. The standing medium view at 40 m was not captured.
Observation on hiding buildings: from the game camera (45° at 110 m) the
five-storey tenements hide the street behind them on their far side
only; the fight in the street in front stays visible (picture
`walls_game_*` of `SHOT_SET=land just terrain-shots`), so hiding
buildings is not needed for this quarter (open for taller quarters).

## Coastal heights (prompt 113)

`coastal_heights` (6.0 km × 3.4 km from real geodata, the largest map so
far: 3 001 × 1 701 samples; 5 029 objects: 776 buildings, 3 651 trees,
494 bushes, 22 hedge pieces, 86 field works; 66 % of the map tall grass)
measured on 23.11.2026, Apple M1 Max, release simulation, debug bridge.
The game was open in a second window during the frame rate runs (another
session), so the "high" runs were disturbed (frames forced while the
window was not drawable; `harbor_city` measured in the same state reached
only 20–41 FPS in views that make 96–112 FPS on a quiet machine).

| What | Command | coastal_heights | Budget |
|---|---|---|---|
| Sim tick, battle | `just bench --scenario data/scenarios/bench_coastal.toml --runs 2` (254 units, half the armies of `bench_large` at the four starts, 5.3 km apart; 39 spawns on blocked cells: the armies stand on the slopes around the starts) | mean 5.04, median 5.18, p99 6.04, max 31.3 ms (paths 3.99 mean, 30.1 max; vision 0.12; movement 0.69 ms); the armies do not meet within the 300 s; 2 882 path requests, 1 897 dropped (replaced by newer orders), 192 M nodes expanded | 5 / 10 / 20 ms |
| AI think per tick | same | 0.07 ms mean, 0.18 ms max | 0.5 ms |
| Pathfinding | `just path-bench coastal_heights` (200 single orders, ±1 800 m) | planning ticks 4.66 ms mean, p99 5.7, max 21.0 ms; 163 000 expansions per request (37 × `brick_quarter`: routes go around the ridges and cliffs); 0 of 201 requests fail; not every unit idle after 24 000 ticks | – |
| Vision | `just vision-bench coastal_heights` (500 units) | 5.06 ms mean (4.78 with one-cell sight), 38 000 ray steps per tick (max 122 000); the grid has 319 000 cells | ray steps ≤ 400 000 |
| Frame rate over the map | `just objects-bench coastal_heights --quality=…` (densest wood 15 m, 120 m, overview 600 m, town 150 m) | medium 72 / 67 / 104 / 103 FPS, low 136 / 127 / 156 / 166; high (disturbed) 31 / 38 / 67 / 71, without shadows 77 / 57; 433 / 924 / 838 / 273 draw calls, 2.6–4.0 M triangles, up to 130 000 grass decorations | ≥ 60 FPS |
| Frame rate with the battle | `godot … -- --scenario=bench_coastal.toml --ai=hard --perf-bench --quality=…` (standing 40 / 150 / 600 m, battle 40 / 150 / 600 m) | medium 58 / 55 / 104, battle 61 / 61 / 70 FPS; high (disturbed, 4 281 forced frames) 56 / 54 / 72, battle 26 / 29 / 33 FPS | ≥ 60 FPS |
| Loading and files | `just map-info coastal_heights` | 4.34 MB files (height.png 4.05 MB, terrain.png 0.07 MB, objects.csv 0.21 MB), 25.5 MB in memory (heights i32 + terrain u8), decode 67 ms, objects 40 ms | – |
| Generating | `just gen-geo coastal_heights` / `just gen-geo-check coastal_heights` | about 45 s (Python, one core) / about 45 s (two runs in parallel) | – |

Reading the numbers: the map costs memory and path search, not objects.
25.5 MB is the 25 MB the prompt allowed (6.0 × 3.4 km instead of 5 × 4 km,
the same area). The simulation stays within its mean budget, but the path
search has single ticks of 20–30 ms when many long requests over the
ridges come at once (over the 20 ms maximum) [provisional: open, the
budget of 32 768 expansions per tick is exceeded inside a single long
search]. In medium every view of the battle stays at or above 60 FPS;
the standing armies at 40 and 150 m are at 55–58 FPS, as on the other
geodata maps (infantry script 3 ms). Over the wood and the tall grass in
high the shadows of the grass decoration cost most; this and every high
value is to be measured again on a quiet machine (open).

## Dune coast (prompt 114)

`dune_coast` (4.6 km × 3.2 km from real geodata, 2 301 × 1 601 samples,
heights from the official 1 m terrain model; 2 580 objects: 260
buildings, about 1 750 trees, 300 bushes, 200 hedge pieces, 59 field
works; 26 % of the map tall grass, 6 % mud flats) measured on
23.11.2026, Apple M1 Max, release simulation, debug bridge, no other game
window open.

| What | Command | dune_coast | Budget |
|---|---|---|---|
| Sim tick, battle | `just bench --scenario data/scenarios/bench_dune.toml --runs 2` (254 units, half the armies of `bench_large` at the four starts, 4.2 km apart; 3 spawns on blocked cells) | mean 4.15, median 5.08, p99 6.58, max 7.09 ms (paths 3.11 mean, 5.96 max; vision 0.23; movement 0.58 ms); the armies do not meet within the 300 s; 3 965 path requests, 2 071 dropped (replaced by newer orders), 141 M nodes expanded | 5 / 10 / 20 ms |
| AI think per tick | same | 0.07 ms mean, 1.14 ms max | 0.5 ms |
| Pathfinding | `just path-bench dune_coast` (200 single orders, ±1 800 m) | planning ticks 4.71 ms mean, p99 6.0, max 6.5 ms; 126 000 expansions per request (the open island has few walls, but every route is long); 0 of 224 requests fail; not every unit idle after 24 000 ticks | – |
| Vision | `just vision-bench dune_coast` (500 units) | 4.74 ms mean (4.55 with one-cell sight), 20 000 ray steps per tick (max 86 000); the grid has 230 000 cells | ray steps ≤ 400 000 |
| Frame rate over the map | `just objects-bench dune_coast --quality=…` (densest wood 15 m, 120 m, overview 600 m, village 150 m) | medium 66 / 73 / 114 / 114 FPS, low 127 / 131 / 162 / 191; high 30 / 43 / 76 / 81, without shadows 78 / 61; 447 / 853 / 1 408 / 627 draw calls, 2.9–3.8 M triangles, up to 175 000 grass decorations | ≥ 60 FPS |
| Frame rate with the battle | `godot … -- --scenario=bench_dune.toml --ai=hard --perf-bench --quality=…` (standing 40 / 150 / 600 m, battle 40 / 150 / 600 m) | medium 49 / 50 / 104, battle 76 / 72 / 98 FPS; high 46 / 47 / 82, battle 62 / 53 / 75 FPS | ≥ 60 FPS |
| Loading and files | `just map-info dune_coast` | 3.23 MB files, 18.4 MB in memory (heights i32 + terrain u8), decode 57 ms, objects 31 ms; steepest grade 280 % (cliff and dune lee sides) | – |
| Generating | `just gen-geo dune_coast` / `just gen-geo-check dune_coast` | about 45 s (Python, one core) / about 50 s (two runs in parallel); `extract` with 28 DGM1 tiles 31 s | – |

Reading the numbers: the map is smaller in memory than `coastal_heights`
(18.4 against 25.5 MB) and its path search has no spikes (max 6–7 ms per
tick against 31 ms there): the island is open, a long route over heath
and dunes is still found within the per-tick budget. The simulation
stays within budget. In medium the battle views keep 72–98 FPS, but the
standing armies at 40 and 150 m drop to 49–50 FPS (coastal heights 55–58;
infantry scripts 3.2 ms, 6 100 draw calls at 40 m) [provisional: open, as
on the other geodata maps]. In high the shadows of the tall grass on the
heath cost most (near the wood 30 FPS with, 78 without shadows), the same
open point as on `coastal_heights`, here measured on a quiet machine.

## Rhine bridge (prompt 118)

`rhine_bridge` (3.0 km × 3.2 km from real geodata, 1 501 × 1 601
samples, heights from the Dutch terrain model; 15 162 objects: 4 924
buildings and the church, 7 547 trees, 1 779 bushes, 903 hedge pieces, the
8 pieces of the steel bridge) measured on 23.11.2026, Apple M1 Max,
release simulation, no other game window open.

| What | Command | rhine_bridge | Budget |
|---|---|---|---|
| Sim tick, battle | `just bench --scenario data/scenarios/bench_rhine.toml --runs 2` (254 units, half the armies of `bench_large`, each side in the town north of the river and in the polder south of it; 1 spawn on a blocked cell) | mean 4.33, median 4.26, p99 5.88, max 9.27 ms (paths 3.78 mean, 5.53 max; vision 0.16, max 3.79; movement 0.21 ms); the armies do not meet within the 300 s; 9 332 path requests, 7 194 dropped (replaced by newer orders), 196 M nodes expanded | 5 / 10 / 20 ms |
| AI think per tick | same | 0.08 ms mean, 0.62 ms max | 0.5 ms |
| Pathfinding | `just path-bench rhine_bridge` (200 single orders, ±1 800 m) | planning ticks 4.91 ms mean, p99 5.9, max 6.2 ms; 40 600 expansions per request; 0 of 637 requests fail | – |
| Vision | `just vision-bench rhine_bridge` (500 units) | 5.23 ms mean (4.82 with one-cell sight), 42 000 ray steps per tick (max 146 000); the grid has 150 000 cells | ray steps ≤ 400 000 |
| Loading and files | `just map-info rhine_bridge` | 3.19 MB files, 12.0 MB in memory, decode 47 ms, objects 27 ms; steepest grade 827 % (quay walls, the dams' sides) | – |
| Generating | `just gen-geo rhine_bridge` | about 85 s (Python, one core); `extract` with 25 AHN tiles 24 s | – |

The simulation stays within budget; the slowest ticks (9 ms) are vision
updates when the armies start to see each other at the end of the run.
The frame rate in Godot was not measured [provisional, open: expected
like `river_crossing`, whose town is as dense].

## River crossing (prompt 116)

`river_crossing` (3.6 km × 3.2 km from real geodata, 1 801 × 1 601
samples, heights from the Dutch terrain model; 9 667 objects: 3 944
buildings, 4 372 trees, 853 bushes, 490 hedge pieces, the 8 pieces of the
long steel bridge) measured on 23.11.2026, Apple M1 Max, release
simulation, debug bridge, no other game window open.

| What | Command | river_crossing | Budget |
|---|---|---|---|
| Sim tick, battle | `just bench --scenario data/scenarios/bench_river.toml --runs 2` (254 units, half the armies of `bench_large`, each side in the town or the meadows and in the polder over the river; 2 spawns on blocked cells) | mean 4.30, median 4.32, p99 5.64, max 6.50 ms (paths 3.76 mean, 5.32 max; vision 0.12; movement 0.24 ms); the armies do not meet within the 300 s; 10 339 path requests, 8 392 dropped (replaced by newer orders), 197 M nodes expanded | 5 / 10 / 20 ms |
| AI think per tick | same | 0.07 ms mean, 0.58 ms max | 0.5 ms |
| Pathfinding | `just path-bench river_crossing` (200 single orders, ±1 800 m) | planning ticks 4.64 ms mean, p99 5.7, max 6.3 ms; 56 600 expansions per request (half of `dune_coast`: the river and the town's blocks close most of the map, the bridge is the only way over); 0 of 300 requests fail (targets in the water end at the bank) | – |
| Vision | `just vision-bench river_crossing` (500 units) | 4.82 ms mean (4.47 with one-cell sight), 36 000 ray steps per tick (max 404 000 in the first tick); the grid has 180 000 cells | ray steps ≤ 400 000 |
| Frame rate over the map | `just objects-bench river_crossing --quality=…` (densest wood 15 m, 120 m, overview 600 m, old town 150 m) | medium 69 / 75 / 120 / 118 FPS; high 30 / 44 / 98 / 85, without shadows 74 / 60; 428 / 796 / 664 / 1 484 draw calls, 2.2–2.6 M triangles, up to 121 000 grass decorations | ≥ 60 FPS |
| Loading and files | `just map-info river_crossing` | 3.25 MB files, 14.4 MB in memory, decode 50 ms, objects 27 ms; steepest grade 607 % (quay walls, the terrace edge) | – |
| Generating | `just gen-geo river_crossing` / `just gen-geo-check river_crossing` | about 50 s (Python, one core) / about 60 s (two runs in parallel); `extract` with 30 AHN tiles 28 s | – |

Reading the numbers: the simulation stays within budget; the bridge is
no bottleneck for the path search (a route over it is a straight run
along the deck). Over the map and the town medium keeps 69–120 FPS; in
high the shadows near the densest wood cost most (30 FPS with, 74
without), the same open point as on `dune_coast` and `coastal_heights`.
A battle view with the bench armies in Godot was not measured
[provisional: as on the other geodata maps, standing armies are expected
near 50 FPS in medium].

## Long bridges (prompt 115)

Path planning over a 364 m steel bridge (60 m approach, 244 m arch, 60 m
approach, 18 m above a 280 m river, earth dams of 12 % at both ends) on
the 1.6 km × 400 m test map of `crates/sim/tests/long_bridges.rs`:
100 units (half IS-2, half rifle squads) on the west bank, each ordered on
its own to a point on the east bank, all in one tick
(`cargo test --release -p sim --test long_bridges bench -- --ignored
--nocapture`), 23.11.2026, Apple M1 Max, release, no game window open.

| Case | Requests | Expansions per request | All paths after | Time per tick while planning (mean / max) |
|---|---|---|---|---|
| Bridge intact | 100, all found | 13 100 | 41 ticks (2.1 s) | 3.19 / 3.49 ms |
| East approach down (targets unreachable) | 100, all to the nearest reachable cell | 6 100 | 19 ticks (1.0 s) | 3.37 / 3.67 ms |

The deck adds no cost of its own: deck cells are ordinary path cells
(three lanes wide on the 12 m roadway), the chain test runs once when the
map loads and the hanging-joint test only for steps between a deck cell and
a cell of another (or no) deck. With the bridge cut the components send
every unreachable target to the hanging end of the arch, so no search
explores the far bank in vain. The planning ticks stay within the node
budget (32 768 expansions, about 3–4 ms).

## Maps from picture sketches (prompt 088)

The ten sketch maps, measured on 18.11.2026, Apple M1 Max, debug bridge,
quality high: `just objects-bench <map>` (densest wood chunk at 15 m and
120 m, overview at 600 m, densest village at 150 m). Battle tournaments:
`ai-tournament --map <map> --a hard --b hard --games 16 --mode battle`, both
faction orders, `--max-ticks 12000` on the 3 km maps (the armies need
longer to meet).

| Map | Size | Buildings / objects | Files | Wood 15 m | Wood 120 m | Overview | Village | AI µs/tick (mean) |
|---|---|---|---|---|---|---|---|---|
| `river_fields` | 1.6 km | 55 / 24 000 | 1.5 MB | 30 | – | 82 | 66 (middle) | – |
| `river_fork` | 1.6 km | 92 / 20 100 | 1.3 MB | 25 | 31 | 59 | 112 | 15 |
| `island_chain` | 1.6 km | 36 / 18 500 | 1.2 MB | 25 | 31 | 68 | 92 | 12 |
| `desert_lagoon` | 1.6 km | 66 / 15 700 | 1.0 MB | 108 | 75 | 136 | 89 | 101 (3v3) |
| `winter_town` | 1.6 km | 770 / 21 800 | 1.4 MB | 24 | 28 | 59 | 106 | – |
| `river_town` | 3.0 × 2.0 km | 879 / 45 600 | 3.0 MB | 23 | 23 | 55 | 98 | – |
| `valley_fields` | 3.0 × 2.0 km | 931 / 42 400 | 2.9 MB | 28 | 32 | 84 | 96 | – |
| `river_valley` | 3.6 × 2.0 km | 699 / 58 700 | 3.9 MB | 28 | 25 | 41 | 104 | – |
| `river_city` | 3.6 × 2.4 km | 3 042 / 36 000 | 3.1 MB | 25 | 32 | 61 | 105 | – |

Reading the numbers: towns and villages stay far above 60 FPS, the city
included (3 000 buildings, 105 FPS over its densest quarter). The woods are
the slow views, as on `river_fields` and `test_large` in stage 1 (about
30 FPS at 15 m with shadows, 73–82 FPS without): the tree shadows, not the
sketch maps. The overview of `river_valley` (41 FPS) looks at 58 000 objects,
most of them trees. Loading `river_city`: decode 45 ms, objects 28 ms.
Open: tick time with a large battle on each map (no bench scenario for the
sketch maps yet).

## Landing gulf (prompt 121)

`landing_gulf` (5.0 km × 4.4 km from real geodata, 2 501 × 2 201
samples, Copernicus heights, biome `mediterranean`; 20 935 objects: 538
buildings and the church, 7 412 trees, 12 225 macchia bushes, 331 terrace
and 131 field-stone wall pieces, 253 pieces of wire, the works; 7.5 km²
of water) measured on 23.11.2026, Apple M1 Max, release simulation, no
other game window open.

| What | Command | landing_gulf | Budget |
|---|---|---|---|
| Sim tick, battle | `just bench --scenario data/scenarios/bench_gulf.toml --runs 2` (254 units, half the armies of `bench_large`, the north on the plain, the south at the village and on the coast plain) | mean 3.46, median 4.54, p99 6.10, max 8.53 ms (paths 2.53 mean, 5.82 max; vision 0.31, max 3.22; movement 0.39 ms); 3 334 path requests, 0 failed, 120 M nodes expanded | 5 / 10 / 20 ms |
| AI think per tick | same | 0.08 ms mean, 0.61 ms max | 0.5 ms |
| Pathfinding | `just path-bench landing_gulf` | not usable here: the bench puts its units around the map's center, which is the gulf (all 200 requests fail); the battle bench above plans 3 334 paths without a failure | – |
| Vision | `just vision-bench landing_gulf` (500 units) | 0.68 ms mean, p99 6.7, max 16.8 ms; 1 656 ray steps per tick (max 146 000); the grid has 344 000 cells (half of it water) | ray steps ≤ 400 000 |
| Loading and files | `just map-info landing_gulf` | 4.05 MB files, 27.5 MB in memory, decode 71 ms, objects 49 ms | – |
| Frame rate, high | `just objects-bench landing_gulf` (1280 × 720) | densest wood (119 trees in a chunk) near 60.2, middle 55.7, overview 86.8, bare 102.3, village 71.6 FPS; without shadows near 75.4, middle 61.8 | 60 FPS |
| Frame rate, medium | `just objects-bench landing_gulf --quality=medium` (woods still 8 m apart) | near 67.0, middle 78.6, overview 120, bare 120, village 105.5 FPS | 60 FPS |
| Generating | `just gen-geo landing_gulf` | about 75 s (Python, one core) | – |

The simulation stays within budget. The frame rate on "high" falls
below 60 FPS over the densest stone pine wood at 120 m (55.7 FPS): with
woods 8 m apart (as on the other maps) it was 45.5 near and 50.7 at
120 m, so the site plants its woods 10 m apart; the rest is the shadows
of trees and macchia over the hills (61.8 FPS without them) [open]. The
water of the gulf adds 3.8 M triangles (built once, 153 ms).

## Castle rock (prompt 127)

`castle_rock` (3.6 km × 3.4 km from real geodata, 1 801 × 1 701
samples, Copernicus heights with sharpened cliffs, biome `forest`; 29 059
objects: 10 052 buildings in street walls, the castle from 59 pieces,
9 633 trees, 3 860 bushes, 5 213 hedge pieces, 236 telegraph poles, four
stone and three steel bridge pieces) measured on 24.11.2026, Apple M1 Max,
release simulation, no other game window open.

| What | Command | castle_rock | Budget |
|---|---|---|---|
| Sim tick, battle | `just bench --scenario data/scenarios/bench_castle.toml --runs 2` (254 units, half the armies of `bench_large`, the north in the parks beyond the river, the south-east in the park at the foot of the hill; 41 spawns on blocked cells) | mean 5.02, median 5.41, p99 6.89, max 7.84 ms (paths 4.01 mean, 5.81 max; vision 0.22, max 1.18; movement 0.55 ms); the armies do not meet within the 300 s; 4 023 path requests, 0 failed, 174 M nodes expanded | 5 / 10 / 20 ms |
| AI think per tick | same | 0.07 ms mean, 0.37 ms max | 0.5 ms |
| Vision | `just vision-bench castle_rock` (500 units) | 5.18 ms mean step, p99 6.5, max 7.7 ms (one-cell sight 4.81 ms: vision about 0.37 ms); 40 000 ray steps per tick (max 147 000) | ray steps ≤ 400 000 |
| Loading and files | `just map-info castle_rock` | 3.92 MB files, 15.3 MB in memory (heights and terrain), objects 0.70 MB, parse 33 ms | – |
| Frame rate, high | `just objects-bench castle_rock` (1280 × 720) | densest wood (146 trees in a chunk, the botanic garden in the north) near 28.6, middle 43.3, overview 95.9, bare 120, village 73.5 FPS; without shadows near 77.4, middle 62.5 | 60 FPS |
| Frame rate, high, prompt 202 | the same after the stone tenements, Georgian houses and landmarks (12 015 instead of 10 052 buildings) | near 28.3, middle 43.0, overview 95.8, bare 120, village 74.5 FPS; without shadows near 77.6, middle 62.1 | 60 FPS |
| Frame rate, medium | `just objects-bench castle_rock --quality=medium` | near 67.1, middle 75.5, overview 119.8, bare 120, village 113.6 FPS | 60 FPS |
| Frame rate, buildings | `just objects-bench castle_rock --blocks-bench` (marker `blocks` in the old town, high) | 35 m 99.7, 110 m 87.0, 350 m 86.0 FPS | 60 FPS |
| Generating | `just gen-geo castle_rock` | about 2 min (Python, one core) | – |

The simulation's mean sits at the 5 ms goal with the armies on the march
(path search 4.0 ms: long routes through the street grid and round the
rock and the valley; p99 and max within budget). The many buildings cost
no frame rate (86–100 FPS over the old town on "high"); on "high" the
frame rate falls below 60 FPS only over the densest woods, as on the
other large maps with woods (shadows: 77 FPS without them) [open]. The
woods are planted 10 m apart instead of 8 m (the middle view over the
big hill's wood went from 37.7 to 43.5 FPS).

## Archipelago (prompt 122)

`archipelago` (3.6 km × 2.4 km sketch map, 1 801 × 1 201 samples,
heights −3 … 149 m in 3 mm steps, look `vivid`; 39 129 objects: 104
buildings, 37 321 trees, rock massifs and outcrops, 31 bridge pieces, 51
pier segments, 105 rapids stones; 2.9 km² of water) measured on
23.11.2026, Apple M1 Max, no other game window open.

| What | Command | archipelago | Budget |
|---|---|---|---|
| Loading and files | `just map-info archipelago` | 3.03 MB files, 10.8 MB in memory, decode + validate 37.5 ms, objects 29.7 ms | – |
| Water and terrain | game start | water 828 616 vertices, 1.63 M triangles, 66 ms; terrain 29 × 19 chunks, 1.1 s; 3 waterfalls | – |
| Frame rate, high | `just objects-bench archipelago` (1280 × 720) | densest wood (390 trees in a chunk, rock massifs and conifers) near 36.4, middle 36.1, overview 56.6, bare 99.3, village 56.5 FPS; without shadows near 60.3, middle 61.3 | 60 FPS |
| Frame rate, medium | `just objects-bench archipelago --quality=medium` | near 69.0, middle 67.4, overview 93.0, bare 120, village 89.2 FPS | 60 FPS |
| Generating | `just gen-sketch archipelago` | about 4 s (release) | – |

The woods are planted 9 m apart (first draft 6.5 m: 64 000 trees, 690 in
the densest chunk, near 30 FPS). On "high" the shadows of the dense
conifer and crag stands keep the wood views under 60 FPS, as on the other
sketch maps (`island_chain` wood 25 FPS) [open]. The vivid look costs
nothing measurable (the same shaders with other values; one `if` per roof
pixel).

## River front (prompt 123)

`river_front` (3.6 km × 2.0 km sketch map, 1 801 × 1 001 samples,
heights −4.6 … 107.8 m in 2 mm steps; 36 174 objects: 308 buildings,
32 852 trees, rock massifs and outcrops, 60 bridge pieces, 216
rapids stones, field works; 0.63 km² of water) measured on 23.11.2026,
Apple M1 Max, no other game window open.

| What | Command | river_front | Budget |
|---|---|---|---|
| Loading and files | `just map-info river_front` | 3.17 MB files, 9.0 MB in memory, decode + validate 34.6 ms, objects 26.1 ms | – |
| Water and terrain | game start | water 190 500 vertices, 374 146 triangles, 37 ms; terrain 29 × 16 chunks, 0.7 s; objects in 9 521 nodes, 0.23 s | – |
| Frame rate, high | `just objects-bench river_front` (1280 × 720) | densest wood (319 trees in a chunk, a corner mountain) near 33.4, middle 37.2, overview 61.3, bare 103.4, middle island 50.4 FPS; without shadows near 62.2, middle 59.5 | 60 FPS |
| Frame rate, medium | `just objects-bench river_front --quality=medium` | near 65.8, middle 67.0, overview 104.3, bare 120, middle island 81.7 FPS | 60 FPS |
| Generating | `just gen-sketch river_front` | about 3.6 s (release) | – |
| Test | `sketch_maps_are_the_same_every_time` (all twelve sketch maps twice, debug) | 113 s on 10 cores | – |

As on the other sketch maps the shadows of the dense conifer stands keep
the wood views under 60 FPS on "high" [open, as `archipelago`]; medium
stays above 60 everywhere.

## Very large maps and twelve players (prompt 143)

What a map of **6 km × 4 km** (24 km², 1.5 times `test_large`) and
**twelve players** cost, measured on 29.11.2026 on the Mac mini of the
session (Apple M1, 8 cores, 16 GB; its GPU is far below the M1 Max of the
tables above: bare ground under 30 FPS). Simulation numbers come from
release builds and depend on one CPU core, where the M1 and the M1 Max are
alike (`just bench` on `test_large`: 3.12 ms mean here, 3.0–3.5 ms in the
M1 Max tables above); **frame rates are only compared with `test_large` on
the same machine**, and the M1 Max is estimated from that ratio [not
measured on the M1 Max].

Test maps (docs/MAPS.md, "Test maps of prompt 143"): `test_huge` (the
generator of `test_large` on 6 km × 4 km, 102 503 objects, twelve starts in
two teams) and `test_huge_city` (the dense variant: `river_city` scaled by
5/3, 6 259 buildings, 94 759 trees, twelve starts west against east). New
tools: `just scale-bench <map> <players>` (`cli scale-bench`: loading,
memory, longest paths, blown bridges, vision with shared sight), `cli bench
--teams 2 --units N` (twelve armies of `data/scenarios/bench_huge.toml`
thinned to N units, the map's teams with shared vision; the report adds the
size of the lockstep frames), `cli save-bench --teams --units`.

### Stage 1: measurements

| Quantity | `test_large`, 6 players | `test_huge`, 12 players | `test_huge_city`, 12 players | Budget / judgement |
|---|---|---|---|---|
| Rasters (heights `i32`, terrain `u8`) | 19.1 MB | 28.6 MB | 28.6 MB | × 1.5 with the area |
| Objects | 90 091, 2.1 MB | 102 503, 2.3 MB | 102 462, 2.3 MB | |
| Path grid, battle (6 unit types: 3 cost tables, 2 region grids) | 27.9 MB | 47.5 MB | 41.8 MB | |
| Path grid, base building (50 unit types: 23 cost tables, 4 region grids) | 74.0 MB | 116.6 MB | 110.9 MB | the largest part of the simulation's memory |
| Vision grid (8 m cells) | 3.9 MB (500 × 500) | 5.8 MB (750 × 500) | 5.8 MB | |
| Vision per player (counts and explored bits) | 0.98 MB, 5.9 MB for 6 | 1.48 MB, **17.7 MB for 12** | 17.7 MB | per player, not per team: who sees which unit and camouflage need it |
| Simulation process after `Sim::new` (base building) | 155 MB | 248 MB | 225 MB | |
| Whole game (Godot, debug bridge, window; max. resident set over the first 600–900 frames) | 1 148 MB (demo), 1 402 MB (`bench_large`, 504 units) | 1 345 MB (demo), **1 839 MB** (`bench_huge`, 3 024 units, 12 players) | 1 517 MB (demo) | fine on 16 GB |
| Load: files + decode + hash + objects (release) | 3 + 124 + 54 ms | 2 + 149 + 74 ms | 4 + 145 + 70 ms | |
| Load: `Sim::new` battle / base | 270 / 813 ms | 449 / 1 317 ms | 403 / 1 177 ms | the cost tables of 50 unit types |
| Load: the whole game until the first frame (debug bridge; simulation, terrain mesh, objects, rest) | 3.04 s (0.86 / 1.39 / 0.25 / 0.55) | 4.27 s (1.34 / 1.98 / 0.32 / 0.63); 4.71 s with 12 players and 3 024 units | 4.64 s (1.33 / 2.19 / 0.46 / 0.66) | + 45 %, no import step (maps are read at run time) |
| Longest path, tank (corner to corner, 32 768 nodes per tick) | 26 ticks (1.3 s game time), 833 000 nodes, 90 ms | **40 ticks (2.0 s), 1.31 M nodes**, 153 ms | 28 ticks, 899 000 nodes, 132 ms | budget per tick unchanged: no tick slower than 6 ms |
| Longest path, infantry | 18 ticks, 570 000 nodes | 35 ticks, 1.13 M nodes | 20 ticks, 640 000 nodes | |
| Blowing a bridge (grid update in its tick) | 4 bridges: 1–14 ms each; both routes planned again within 51 ticks | 4 bridges: 1–12 ms each, 77 ticks | **8 bridges: 1–93 ms each** (the last ones split the city in two: the region grids are flooded over half the map) | over the 20 ms of the worst tick on `river_city` already (32 ms, its last bridge); a one-off hitch [open] |
| Vision, 40 moving tanks per player, shared vision in two teams | vision phase 0.15 ms per tick (6 players) | 0.12 ms (12 players) | 0.08 ms | budgeted by ray steps; no cost of the size |
| Fog of the local team (`Sim::vision_states`, what the bridge uploads when it changes, about every tick) | 0.82 ms (team of 3) | **2.43 ms** (team of 6) | 2.44 ms | before stage 2 |
| Minimap and fog texture | 500 × 500 pixels (one per vision cell) | 750 × 500 | 750 × 500 | grow with the area; not measured on their own, the frame rates below include them |
| State at the start (snapshot, compressed; what a saved game holds besides the replay), battle / base building | 5.0 / 20.8 MB, written in 99 / 353 ms | **7.9 / 35.6 MB**, 146 / 561 ms | 6.5 / 23.7 MB | grows with the path grid (23 cost tables in base building) |

**Ticks** (`cli bench --scenario data/scenarios/bench_huge.toml --teams 2
--units N`: twelve hard AIs in two teams with shared vision, 6000 ticks;
`bench_large` for comparison, ms per tick):

| Units (soldiers) | sim step mean | p99 | max | of it: path search mean | AI think, all mean (max) | snapshot | lockstep frames of all players per tick, mean (most) |
|---|---|---|---|---|---|---|---|
| `bench_large`: 504 (2 250), 2 players | 3.12 | 6.36 | 46.7 (one path search) | 1.26 | 0.26 (5.9) | 0.05 | 12 B (578) |
| 24 (0): only the trucks at the starts | 0.05 | 0.16 | 3.3 | 0.00 | 0.006 | 0.001 | 59 B (92) |
| 524 (2 268) | 5.46 | 6.94 | 9.6 | 3.92 | 0.14 (0.5) | 0.06 | 63 B (274) |
| 1 524 (6 804) | 7.70 | 9.78 | 14.3 | 4.12 | 0.51 (3.4) | 0.15 | 67 B (651) |
| 3 024 (13 500), minimum of 2 runs | 10.48 | 12.63 | 15.4 | 4.20 | 1.41 (8.3) | 0.30 | 74 B (1 152) |

None of the bench armies met within the 6000 ticks (as in `bench_large`
on this build: no shots), so the ticks are marching, path search and
vision; a fight adds combat, projectiles and destruction on top. **The path search runs at its
budget every tick** on the 6 km map with twelve AIs (3.9–4.5 ms, 32 768
nodes per tick shared by all players): long ways need 1 M nodes and more,
the queue never empties, and 1 900–4 500 of 3 400–6 600 requests were
dropped (a newer order of the same unit replaced them before they were
planned). The tick time stays bounded, but routes come late: the main cost
of twelve players on a large map is the waiting for paths, not CPU time.

**Network** (lockstep frames, postcard): with twelve players 59–74 bytes
of commands per tick for all of them together (an empty frame is 4–5
bytes, the largest single frame 577 bytes), plus a 14-byte hash report per
player every 20 ticks. A host relays every client's frame to the other ten
clients: about 13–16 KB/s up at 20 ticks per second, against 0.2 KB/s for
two players; fine for a LAN and for Steam. **Time to the first tick in the
LAN lobby** (`just lan-selftest`, from *Start* to tick 1 on each
instance, all on this machine): 3.9 s on `alpine_city` (two instances, six
players), 6.3 s on `test_huge` (four instances, twelve players; each
loads in 4.6 s, all four at the same time on one machine).

**Saved games and replays** (`cli save-bench`: two or twelve hard AIs
play 6000 ticks, then the match is written and loaded):

| | `bench_large` (`test_large`, 2 players, 504 units) | `bench_huge --units 1500` (`test_huge`, 12 players in 2 teams, 1 524 units) |
|---|---|---|
| Saved game (replay, snapshot, AI state) | 7.2 MB, written in 141 ms, loaded in 115 ms | 18.2 MB, 285 / 226 ms |
| Replay (commands only) | 33.5 KB | 99.6 KB |
| Re-simulating the replay | 3.1 ms per tick (an hour of match in 224 s) | 7.6 ms per tick (an hour in 550 s) |

The rules hash (state layout) is the same as before prompt 143
(`0xd3b7224ebce05fce`): saved games and replays of earlier builds load.

**Frame rate** (debug bridge, 1280 × 720, high, this Mac mini; FPS, frame
time in brackets):

| View | `test_large` | `test_huge` | `test_huge_city` | `test_huge` / `test_large` |
|---|---|---|---|---|
| `objects-bench` densest wood, near (15 m) | 18.6 (53.9 ms) | 15.6 (64.1 ms) | 17.5 (57.2 ms) | −16 % |
| `objects-bench` wood, middle (120 m) | 17.2 (58.1 ms) | 15.5 (64.6 ms) | 15.2 (65.6 ms) | −10 % |
| `objects-bench` overview (600 m) | 20.8 (48.0 ms) | 19.7 (50.8 ms) | 17.3 (57.7 ms, 3 781 draw calls) | −5 %, city −17 % |
| `objects-bench` bare ground (600 m) | 26.1 (38.4 ms) | 25.7 (39.0 ms) | 26.2 (38.2 ms) | −2 % |
| `objects-bench` village / city centre (150 m) | 17.7 (56.4 ms) | 16.9 (59.0 ms) | 24.4 (41.0 ms) | −5 % |
| `terrain-bench` near / middle / overview | 22.8 / 20.9 / 21.0 | 21.9 / 18.6 / 18.8 | – | −4 / −11 / −10 % (more chunks: 47 × 32 instead of 32 × 32) |
| `bench-view` standing, 40 / 150 / 600 m (`bench_large`: 2 players, 504 units; `bench_huge`: 12 players, 3 024 units; the own army in view) | 20.9 / 20.1 / 19.8 | 19.7 / 20.0 / 18.7 | – | −6 / 0 / −6 % |
| `bench-view` "battle", 40 / 150 / 600 m | 23.7 / 20.9 / 20.8 (no shot within 150 s: the armies only advance) | 19.0 / 19.5 / 17.1 (twelve players each on its own in Godot's `--scenario` start: shots at once) | – | −20 / −7 / −18 % |
| Simulation and AIs per frame in `bench-view` (`SimHost.process_usec`, one tick in about every frame at 20 FPS) | 2.6–7.3 ms | **15.9–21.2 ms** | – | × 3–7 |
| Whole game, max. resident set in `bench-view` | 1 614 MB | 1 950 MB | – | |

### Judgement

- **Size: 6 km × 4 km stays in the budget.** Memory grows with the area
  (×1.5: rasters, path grid, vision) and stays small against the 1.3–1.8 GB
  of the whole game; loading grows by 1.2–1.7 s to 4.3–4.7 s; the frame
  rate over the same kind of ground is 2–16 % lower than on `test_large`
  (more terrain chunks and decoration in view, the debug bridge), within the
  ±15 % between runs on the M1 Max. On the M1 Max, where `test_large` runs
  at 55–100 FPS in these views, a 6 km map is expected at 50–95 FPS [not
  measured there]. The fixed point has room to spare (squares of the
  longest distance 52 million m² against 2.1 billion). So the limit is
  **6 km on a side and 24 km²** (docs/MAPS.md).
- **Units: about 1 000 in all (80 per player) for twelve players.** The
  tick stays within p99 ≤ 10 ms and max ≤ 20 ms up to 1 500 units (9.8 /
  14.3 ms); the mean (≤ 5 ms) is above budget from 500 units on because
  the path search uses its whole budget every tick (about 4 ms); 3 000
  units need 10.5 ms on average and 12.6 ms at p99 in the bench (more in
  the game: 16–21 ms of simulation and AIs per frame in `bench-view`):
  beyond the budget. Twelve hard AIs think 0.14–0.51 ms per tick up to
  1 500 units (budget 0.5 ms), 1.4 ms at 3 000.
- **The three largest costs:** (1) the **path search**: at its budget in
  every tick, with long waits for routes on a 6 km map with twelve players
  (1–2 s for the longest single route alone; with twelve AIs most
  requests are dropped by newer orders before they are planned; faster
  only with a rule change: hierarchical search or a larger budget); (2)
  **memory of the path grid** in base building (117 MB, 69 MB of it the
  23 cost tables of 50 unit types) and the **saved game** that carries it
  (36 MB compressed); (3) the **bridge that splits the map**: up to 93 ms
  in one tick on the dense city (one-off). Smaller: the fog of a team of
  six (2.4 ms per change, fixed in stage 2), the vision of twelve players
  (17.7 MB; kept per player because rules need it).

### Stage 2: what changed

Only what the measurement asked for, without rule changes (golden hash and
rules hash unchanged):

| What | Before | After |
|---|---|---|
| Fog of the local team (`Sim::vision_states`, merged player by player instead of cell by cell; the same states, `merging_players_gives_the_best_state_of_the_team`) | `test_large`, team of 3: 0.82 ms; `test_huge`, team of 6: 2.43 ms | 0.16 ms; 0.48 ms |
| LAN: a peer that loads the match longer than the other one for about 3 s (large maps) | "peer disconnected" right after loading (`alpine_city`, `battery_heights`) | 180 s for every peer until its first lockstep packet (docs/LAN.md); `alpine_city` with six slots, `battery_heights` with four and `test_huge` with twelve players and four instances pass |
| Map size | sim up to 16 km, sketches 4 km, editor 8 km | 6 km a side and 24 km² everywhere |
| Lobby, colours, teams, AI tournament | six slots, colours by relation | twelve slots, six teams, twelve player colours with numbers (TEAMS.md) |

Kept as they are: the path grid (no bottleneck; memory per unit-type
group), the vision per player (rules need it), the minimap (one pixel per
vision cell is 750 × 500 at 6 km), the path and vision budgets (rules).

### Recommendation for prompt 145 (twelve players on 6 km × 4 km)

- **Size:** 6.0 km × 4.0 km, the limit.
- **Buildings:** up to about 6 000 (as `test_huge_city`: 6 259 buildings
  and 95 000 trees cost 5–17 % frame rate against `test_large` on the same
  machine, the overview the most); measure the map itself before going
  beyond.
- **Units:** at most **80 per player** for twelve players (about 1 000 in
  all; the unit limit of base matches is 80 already): the tick then stays
  near 6–8 ms (p99 under 10 ms, worst under 15 ms), the AIs under 0.5 ms.
  Battle scenarios for twelve: 40–60 units per player. Expect routes to
  wait for the path search on long ways (its budget runs full with twelve
  players); avoid a single river whose last bridge splits the map in two
  (a 30–90 ms hitch when it is blown).
- **AI:** with the starts at the edges of a 6 km map, twelve AIs in two
  teams miss each other (`test_huge_city`: 20 of 20 games 6v6 undecided
  after 30 minutes; docs/AI.md, "Twelve players"): their choice of target
  needs work before a tournament on such a map.

## Snow pass (prompt 150)

`snow_pass` (6.0 km × 4.0 km sketch map for twelve players, 3 001 × 2 001
samples, relief 472 m with 8 mm height steps; 37 980 objects: 32 945
trees, 69 buildings, the monastery and the fortress, 4 901 rocks, boulders,
dumps and camp pieces; four road tunnels of 790–1 205 m, two 120 m steel
arches and three stone bridges, four waterfalls; 23 % of the land open to
vehicles) measured on 30.11.2026 on the **Mac mini (M1)** of the session,
far slower than the reference machine (M1 Max; the bare ground draws at
about 28 FPS on "high" here). So it is measured **beside `red_canyon`** (the
other 6 km canyon map for twelve players, prompt 146) on the same machine
and the same build, one run right after the other, 1280 × 720, release
builds for the simulation, the debug bridge in Godot. Nothing was thinned
for the absolute numbers.

**Found and fixed on the way** (no rule change, golden hash and the
bench's end hash unchanged): the vision phase looked up the tunnel of
every observer for every unit it decided about, n² bore projections a tick
on a map with tunnels. With 1 543 units on four tunnels that was **18.8 ms
of vision a tick** (sim step 26.4 ms); each unit's tunnel is now looked up
once per tick: 0.57 ms (sim step 8.2 ms, the same scenario). Maps without
tunnels never did this; `height_steps` (two tunnels, four players) did it
on a small scale.

| What | Command | `red_canyon` | `snow_pass` | Budget / judgement |
|---|---|---|---|---|
| Generating | `just gen-sketch snow_pass` | about 40 s | about 12 s (release) | – |
| Load: decode + hash, objects | `cli scale-bench --map … --players 12` | 135 + 55 ms (4.7 MB files, 30 744 objects) | 225 + 56 ms (8.3 MB files: the 472 m relief in 8 mm steps; 37 980 objects) | |
| Load: `Sim::new` battle / base building | `scale-bench` | 393 / 1 206 ms | 387 / 648 ms | |
| Memory: path grid battle / base, vision grid, vision of twelve players; whole process | `scale-bench` | 47.4 / 116.2 MB, 7.2 MB, 17.7 MB; 334 MB | 50.3 / 116.2 MB, 7.2 MB, 17.7 MB; 298 MB | the same |
| Longest path, tank / infantry (the two farthest open cells) | `scale-bench` | 40 ticks, 1.30 M nodes / 26 ticks, 0.82 M nodes | **8 ticks, 237 k nodes / 8 ticks, 239 k nodes** (the narrow valleys lead the search) | budget 32 768 nodes per tick |
| Blowing every bridge | `scale-bench` | four: grid update 106 ms (26–28 ms per bridge), both routes again after 71 ticks | five: grid update 71 ms (4–21 ms per bridge), routes after 18 ticks | a one-off hitch per bridge, smaller than on `red_canyon` |
| Path search, 200 single orders within 1 400 m | `cli path-bench --map … --range-m 1400` | 479 requests, 106 000 nodes per request, all planned after 1 503 ticks (75 s); planning ticks mean 4.11 ms (p99 7.4, max 8.6), all ticks mean 0.71 ms | 357 requests, **42 000 nodes per request, all planned after 428 ticks (21 s)**; planning ticks mean 4.15 ms (p99 7.2, max 8.8), all ticks mean 0.59 ms (0.98 before the vision fix) | the budget caps the tick; routes stand three times as fast as on `red_canyon` |
| Twelve hard AIs, about 1 540 units (`bench_snow_pass.toml` / `bench_red_canyon.toml`, `--teams 2 --units 1500`, 6 000 ticks) | `cli bench` | sim step mean 7.34 ms (p99 9.3, max 70.2: armies spawned in olive scrub), paths 4.17, movement 1.34, vision 0.40, AI 0.56 ms | sim step mean **8.56 ms (p99 13.0, max 20.4)**, paths 3.76, movement 2.11, vision 0.94, AI 0.53 ms; before the vision fix (the first scenario, blocks along the valleys): 26.4 ms, vision 18.8 ms | p99 over the 10 ms of prompt 143 at 1 540 units: blocks of 25 in narrow valleys push against each other and the walls (movement +60 %) |
| The same at the unit limit (`--units 960`: 80 a player and the starts' units, 1 098 in all) | `cli bench` | – | sim step mean 7.23 ms (p99 10.5, max 16.0), paths 3.71, movement 1.60, vision 0.79, AI 0.32 ms | at the budget of prompt 143 |
| Vision with twelve players, 40 moving tanks each, shared in two teams | `scale-bench` | vision phase mean 0.087 ms (max 0.46), tick 3.78 ms | 0.41 ms (max 1.11), tick 4.63 ms; 3.17 / 7.40 ms before the fix | the rest of the gap: each unit's two tunnel lookups a tick and the tunnel checks of combat |
| **Vision budget at 1 500 units** (two players, 750 units each moving within ±1 500 m) | `cli vision-bench --map … --units 1500` | 97 500 ray steps per tick (max 408 700, the budget is 400 000), longest queue 909 units, tick mean 5.07 ms (p99 8.5) | **112 900 ray steps per tick (+16 %), max 408 200, longest queue 1 449 units (+59 %)**, tick mean 5.82 ms (p99 9.4); one-cell sight 4.79 ms; 23.1 ms before the fix | seeing downhill from the rims and passes costs more ray steps and the budget runs full more often: late viewsheds lag a few ticks behind fast moves, the queue drains (574 of 600 ticks with updates) |
| Frame rate, high | `just objects-bench <map> --markers=…` | wood near 28.4, middle 22.2, overview 25.9, bare 27.5, village 29.3; summit 28.6, north bridge 24.0, works 28.4, mine 28.7, canyon floor 22.7, terrace 27.6, north-west ruin 28.6 FPS | densest wood (155 trees in a chunk) near 30.3, middle 20.8, overview 23.8, bare 29.1, village 27.0; village square 29.3, north viaduct 24.3, west tunnel portal 22.2, monastery 25.2, north pass's saddle 26.5, works 25.6, fortress 25.9, sawmill 23.2 FPS | 60 FPS (M1 Max) |
| Frame rate, medium | the same `--quality=medium` | – | near 38.1, middle 27.6, overview 33.2, bare 40.7, village 37.0; village square 39.0, north viaduct 33.3, portal 30.8, monastery 35.0, saddle 36.5, works 34.3, fortress 36.0, sawmill 31.3 FPS | |
| Frame rate with twelve armies (`bench-view` on `bench_snow_pass.toml` / `bench_red_canyon.toml`: player 0's 252 units in view; then its army drives east and the hard AIs meet it) | `godot … --scenario=<bench> --ai=hard --perf-bench` | standing 24.0 / 23.0 / 22.9 FPS (40 / 150 / 600 m), "battle" 22.0 / 24.4 / 23.9 (no shot within 150 s: the armies stay 2–5 km apart) | standing 25.9 / 20.8 / 18.8, **battle 20.7 / 19.1 / 13.8** (21 shots after 116 s: the army meets the AIs; the debug bridge's simulation then takes 27–46 ms a frame, 1.45 ticks a frame at 600 m); **0.5 FPS before the snow fix** (below) | |
| Whole game, max. resident set in `bench-view` | | 1.92 GB | 2.01 GB | |

**The snow dust stalled the GPU** (fixed, presentation only): in the first
`bench-view` run every frame of the battle took 2.1 s ("timeout waiting for
fence" from the Metal driver, twice a frame). It began when player 0's army
drove off on the snow and came from the ground effect of prompt 104: each
driving tank got a second emitter of fine snow dust beside its dust trail
and its exhausts. Neither the particle count (8 instead of 56), nor the
material (unshaded, without soft particles), nor the kind (a dust trail in
its place) mattered; without that emitter, or without the exhausts,
nothing stalled (the experiments are in `build/snow_pass/perf/stall_*.txt`,
not in the repository). Snow is now drawn by the vehicle's own dust trail in
snow white at every quality (what low quality did already). Why the third
emitter per tank stalls the GPU of the M1 was not found [open]; on maps
without snow the ground emitters (mud clods, bow spray) start only for a
few vehicles at a time.

**Judgement.** Every view of `snow_pass` is within a few FPS of
`red_canyon` on this machine (objects views 20.8–30.3 against 22.2–29.3
FPS; the slowest are the middle distance over the conifers of the valley
sides and the west tunnel's portal, where the 230 m range fills the screen),
and as fast at medium as other winter maps (27.6–40.7 FPS). On the M1 Max
the canyon maps run at 50–95 FPS [not measured there]. Nothing was thinned.
The simulation is cheaper than on `red_canyon` where the valleys guide the
path search (a third of the nodes per request, routes after a third of the
time) and dearer where the valleys are narrow: crowds push against walls
(movement +60 %), the vision does 16 % more ray steps with a longer queue
(seeing downhill from rims and passes) and the tick stays at the budget of
prompt 143 only at the unit limit (80 a player: p99 10.5 ms; 1 540 units:
p99 13.0 ms). Twelve hard computer players think 0.3–0.5 ms per tick in
the bench, twelve normal ones 39–52 µs on average in the tournament
(`docs/AI.md`).

## Height steps (prompt 149)

`height_steps` (1.2 km × 1.0 km sketch map, 601 × 501 samples, relief
115 m (brook bed 16.5 m to the frame's peaks 131.5 m, 2 mm height steps);
4 782 objects: conifers on the frame and in the valley, the fortress, a
village, the mine, ruins, boulder rows; two road tunnels, five bridges,
five waterfalls) measured on 30.11.2026 on the **Mac mini (M1)** of the
session, which is far slower than the reference machine (M1 Max): bare
ground draws at about 30 FPS on "high" here. So the map is measured
**beside comparable maps on the same machine**, one after the other:
`winter_village` (1 km, winter, snow drifts, woods and a village;
`cli gen-land`) and `pit_hill` (2 km, relief 115 m, terraces and ramps).
Nothing was thinned for the absolute numbers.

| What | Command | height_steps | winter_village / pit_hill (same machine) |
|---|---|---|---|
| Loading and files | `just map-info height_steps` | 0.49 MB files, 1.51 MB in memory, decode + validate + hash 15 ms, objects parse + hash 13 ms; 55 % deep snow, 37 % grass, 6 % ways, 1.2 % water | winter_village 0.42 MB, 1.26 MB, 6 ms, 9 ms |
| Grid | `cli path-bench` "built in" (`Sim::new`, with both tunnels' cells) | 105 ms | winter_village 32 ms |
| Path search | `cli path-bench --map data/maps/height_steps --range-m 700` (200 single orders) | 328 requests (322 found, 6 dropped: targets on walls), 12 000 nodes per request (round walls and through the serpentines), planning ticks mean 4.1 ms (p99 4.8, max 5.2), all ticks mean 1.0 ms (p99 4.0) | winter_village 7 000 nodes per request, planning ticks mean 5.1 ms (p99 7.6) |
| Frame rate, high | `just objects-bench height_steps --markers=height_summit_south_rim,supply_summit,supply_plateau_w,supply_village,portal_sw_w,battery_camp_sw_w,supply_mine` (1280 × 720) | densest wood (240 trees in a chunk, the conifers at the frame's foot) near 27.6, middle 18.6, overview 24.2, bare 30.2, village 24.7; summit rim 25.4, fortress 25.1, plateau 24.3, village bridge 25.1, tunnel portal under the frame 21.7, camp 23.5, mine 23.8 FPS; middle without shadows 19.5 | winter_village (345 trees in a chunk): near 23.2, middle 15.8, overview 23.7, bare 30.8, village 23.0; pit_hill (154 trees): near 23.6, middle 21.2, overview 25.0, bare 26.0, village 24.0 FPS |
| Frame rate, medium | the same `--quality=medium` | near 34.3, middle 25.3, overview 34.3, bare 42.5, village 33.8; summit rim 35.2, fortress 34.3, plateau 33.1, village bridge 33.9, portal 29.1, camp 32.0, mine 32.2 FPS | winter_village: near 27.6, middle 21.8, overview 33.6, bare 43.1, village 30.9 FPS |
| Generating | `just gen-sketch height_steps` | about 3 s (release) | – |

Every view of `height_steps` is as fast as the same view of
`winter_village` or faster (its densest wood is smaller) and within a few
FPS of `pit_hill`; the slowest view is the tunnel portal under the 72 m
frame with the conifers at its foot (21.7 FPS high, 29.1 medium). On the
reference machine the comparable maps reach 60 FPS and more on medium
([Pit hill](#pit-hill-prompt-129)); this one was not measured there
[open]. The AI costs 1–2 µs per tick in 1v1 and 5–6 µs in 2v2 (normal;
hard 4 / 10 µs; `docs/AI.md`).

## Polder medium and large (prompt 152)

`polder_medium` (2.0 km × 2.0 km, 1 001 × 1 001 samples, relief 6.5 m
(canal beds −1.6 m to dike crowns 4 m, bridge ramps 4.95 m); 7 031 objects:
about 400 houses on the island and in the villages, 2 700 trees, fences,
18 bridges) and `polder_large` (4.0 km × 4.0 km, 2 001 × 2 001 samples,
relief 7.6 m (ramparts 6 m); 17 800 objects: about 500 houses in the
fortress, villages, works, 7 000 trees a half, 37 bridge pieces) measured on
30.11.2026 on the **Mac mini (M1)** of the session, which is far slower than
the reference machine (M1 Max: bare ground draws at 26–37 FPS on "high"
here). So the maps are measured **beside comparable maps on the same
machine, one run after the other**: `omega_bend` (2 × 2 km, villages and a
river) beside the medium map, `red_canyon` (6 × 4 km, twelve players,
prompt 146) beside the large one. Nothing was thinned for the absolute
numbers; the field strips stayed as they are (the many ditches and strips
cost nothing measurable against the comparable maps).

| What | Command | polder_medium | polder_large | comparable (same machine, same session) |
|---|---|---|---|---|
| Loading and files | `cli map-info` | 0.78 MB files, 5.0 MB in memory, decode + validate + hash 28 ms, objects 26 ms; 46 % grass, 34 % fields, 5 % ways, 8 % water (4.8 % ditches, 3.4 % canals), 6 % tall grass | 2.62 MB, 20.0 MB, 102 ms, 40 ms; 39 % grass, 41 % fields, 3 % ways, 9 % water (4.9 / 4.1 %), 8 % tall grass | omega_bend 0.95 MB, 5.0 MB, 28 ms, 19 ms |
| Game start | the log of `objects-bench` | 1 468 ms (simulation 221, terrain 581, objects 125 ms); water 233 902 triangles | 3 836 ms (893, 2 059, 233 ms); water 994 940 triangles | omega_bend 1 201 ms; red_canyon 4 365 ms |
| Grid | `cli path-bench` "built in" | 74 ms | 269 ms | omega_bend 64 ms |
| Path search | `cli path-bench --range-m 950` / `1950` (200 single orders) | 1 122 requests, all found, 6 529 nodes each; planning ticks mean 4.3 ms (p99 5.1); one squad never comes to rest (it loops at a waypoint of the island's west lane, re-planning: section "Polder small") | 994 requests, 32 376 nodes each; planning ticks 4.8 ms (p99 6.3); one squad loops the same way on the fortress's main street | omega_bend 211 requests, 24 402 nodes, all at rest after 355 s, 4.1 ms (p99 5.0) |
| Tick at the unit limit | `cli bench --scenario data/scenarios/bench_polder_*.toml --teams 2 --units 640` / `960 --ai hard` (6 000 ticks) | 759 units of 8 players: sim step mean 6.8 ms, p99 10.0, max 26.5 (paths 3.6, movement 1.0); AI 1.4 ms (p99 5.0); command frames 51 bytes a tick, host relay 6.9 KB/s | 1 150 units of 12 players: 7.0 ms, p99 10.9, max 56.2 (the first tick; paths 4.4, movement 0.9); AI 1.1 ms (p99 9.8); 68 bytes, 14.6 KB/s | red_canyon 984 units: 6.2 ms, p99 7.6, max 34.9; AI 0.3 ms |
| Frame rate, high | `just objects-bench <map> --markers=…` (1280 × 720) | near 28.4, middle 19.3, overview 34.2, bare 37.0, village 25.2; market 25.2, north bridge's deck 22.5, north-west bridge 22.3, lock 21.2, dike crown 20.8, north village 23.8, farm 23.7, open field 27.9, reed corner 20.2 FPS | near 30.9, middle 20.9, overview 23.8, bare 25.8, village 25.8; market 25.9, north-west bastion 24.0, west gate 22.2, main canal bridge's deck 21.7, works 23.0, lock works 22.4, middle village 23.2, windmill row 22.6, open field 24.6, old dike 21.9 FPS | omega_bend near 19.4, middle 21.5, overview 24.7, bare 26.5, village 24.8, markers 20.2–25.4; red_canyon near 28.4, middle 22.3, overview 25.9, bare 27.5, village 29.4, markers 22.7–28.8 |
| Frame rate, medium | the same `--quality=medium` | near 35.5, middle 28.1, overview 49.5, bare 53.4, village 33.1; markers 28.6–36.5 FPS | near 38.8, middle 29.1, overview 32.7, bare 34.9, village 33.4; markers 30.0–33.6 FPS | – |
| Armies in view | `--scenario=bench_polder_*.toml --ai=hard --perf-bench` (high) | 312 units of 8 players: standing 27.0 / 20.6 / 19.3 FPS (40 / 150 / 600 m), battle 19.1 / 16.9 / 17.4 FPS | 252 units of 12 players: standing 27.2 / 21.2 / 20.2, battle 20.9 / 19.7 / 17.8 FPS | red_canyon 252 units: standing 24.0 / 23.1 / 23.0, battle 22.1 / 24.6 / 23.7 FPS |
| Stuck audit | `cli stuck-audit --no-ai` (every map) | 165 orders, 528 units: 526 arrived, 1 still on its way, 1 gave up at a bridgehead (0.6 % of the orders) | 195 orders, 624 units: 622 arrived, 2 gave up (1.0 %) | polder_small 85 orders: 1 gave up (1.2 %); all 70 maps 5 660 orders, 82 stopped short (1.0 %) |
| Generating | `just gen-sketch <map>` | 2.4 s (release) | 20 s | – |

The polder maps draw as fast as the comparable maps or within a few FPS:
the medium map is faster than `omega_bend` over the open land (near +9,
overview +9.5, bare +10.5 FPS: grass and fields instead of woods), slower
looking along the canals with their tree rows (dike crown 20.8, lock 21.2,
reed corner 20.2 against 20.2–25.4 there); the large map lies within 1–4 FPS
of `red_canyon` in the overviews and 3–6 FPS below it at the villages and
along the canals (its water mesh is the largest of the maps, 1 M
triangles). With armies the polder maps draw 2–7 FPS below `red_canyon` at
150 and 600 m (more draw calls from the houses of town and villages behind
the units). Simulation: twelve players at the unit limit run 7.0 ms a tick
on average (p99 10.9 ms), like `red_canyon` and the budget of prompt 143;
the path search runs at its budget (4.4 ms). On the reference machine the
comparable maps reach 60 FPS on medium; the polder maps were not measured
there [open].

**Stuck audit:** on the first version of `polder_large` the audit stopped
114 of 624 units (31.8 % of the orders): vehicle groups driving along the
long avenues ran into the tree rows 6 m off the road's middle; with the rows
9 m off (8 m beside tracks) 2 remain. The path-search benchmark of
`polder_small` and its squads looping at a ramp: section below.

## Polder small (prompt 151)

`polder_small` (1.0 km × 1.0 km sketch map, 501 × 501 samples, relief
5.6 m (canal beds −1.6 m to the dikes' crowns 4 m); 1 279 objects: 30
gabled and 16 village houses, the church, two windmills, two polder mills,
two pumping stations, two polder farms, willows, tree rows and fences;
four crossings: two stone bridges, a lock and a weir) measured on
30.11.2026 on the **Mac mini (M1)** of the session, which is far slower
than the reference machine (M1 Max: bare ground draws at about 28–32 FPS on
"high" here). So the map is measured **beside a comparable map on the same
machine, one run after the other**: `height_steps` (1.2 × 1.0 km, four
players, prompt 149). Nothing was thinned for the absolute numbers.

| What | Command | polder_small | height_steps (same machine, same session) |
|---|---|---|---|
| Loading and files | `just map-info polder_small` | 0.17 MB files, 1.26 MB in memory, decode + validate + hash 6 ms, objects parse + hash 8 ms; 36 % grass, 40 % fields, 7 % ways, 10 % water (5.4 % ditches, 5.0 % canals), 6 % tall grass | 0.49 MB, 1.51 MB, 15 ms, 13 ms |
| Game start | the log of `objects-bench` | loaded in 768 ms (simulation 51 ms, terrain 298 ms, objects 52 ms); water 70 552 triangles | – |
| Grid | `cli path-bench` "built in" (`Sim::new`) | 25.5 ms | 105 ms (prompt 149) |
| Path search | `cli path-bench --map data/maps/polder_small --range-m 700` (200 single orders) | 1 942 requests (all found; units that never come to rest re-plan, below), 3 300 nodes per request (open land, four crossings), planning ticks mean 4.0 ms (p99 4.8, max 4.8), all ticks mean 0.28 ms (p99 1.5) | 12 000 nodes per request (prompt 149); planning ticks mean 3.9 ms (p99 4.6) |
| Frame rate, high | `just objects-bench polder_small --markers=supply_church,height_bridge_w,supply_lock,height_dike_crown_w,supply_mill_w,reeds_w,farm_w` (1280 × 720) | near 23.8, middle 22.3, overview 25.4, bare 27.5, village 25.2; church square 25.1, west bridge 22.8, lock 21.8, dike crown 22.6, windmill 23.2, reed corner 22.3, farm 23.4 FPS; middle without shadows 22.6 | near 28.6, middle 19.3, overview 25.4, bare 31.9, village 25.6; village square 25.7, plateau 25.2 FPS |
| Frame rate, medium | the same `--quality=medium` | near 28.6, middle 31.4, overview 35.5, bare 38.1, village 33.7; church square 33.7, west bridge 30.5, lock 30.4, dike crown 30.8, windmill 31.2, reed corner 31.3, farm 31.2 FPS | (prompt 149: near 34.3, middle 25.3, overview 34.3, bare 42.5, village 33.8) |
| Stuck audit | `cli stuck-audit --map polder_small --no-ai` | 85 orders, 272 units: 271 arrived, 1 gave up (a rifle squad of a mixed group at the lock's west end, 1.2 % of the orders) | – |
| Generating | `just gen-sketch polder_small` | under 1 s (release) | about 3 s |

The views of `polder_small` are as fast as those of `height_steps` or
within 4 FPS (high: middle 3 FPS faster, near and bare 4–5 slower: the
water of canals and ditches covers 10 % of the map and the reed band along
the water; medium: everything but the near view faster). The slowest view
is the lock (21.8 FPS high): water, dikes, a tree row and the lock. On the
reference machine the comparable maps reach 60 FPS and more on medium; this
one was not measured there [open]. **Path search:** in the 200-order run
three units never come to rest: one with a target beyond the map's east
edge (`--range-m 700` reaches past the 500 m half) and two that circle at
the waypoint where an avenue climbs the cross dike on its ramp (both
following the same way north); they re-plan now and then, hence the 1 942
requests. Prompt 152 traced it: two rifle squads heading for the ramp (a
6 m road between tree rows) block each other on the leg after its waypoint;
the one pushed off its leg is blocked, plans again from where it stands,
reaches the new route's first waypoint, turns onto the blocked leg and is
blocked again. Reaching a waypoint resets the count of re-plans (and a new
route the progress clock of the last-resort rule), so the loop never ends.
A rule that let only a later waypoint reset the count ended the loop (every
unit at rest after 282 s, 817 requests), but in the stuck audit over every
map 45 more units gave up (139 instead of 82 stopped short, worse on 21
maps: re-planning round a crowd usually gets through); it was not kept
[open: a loop breaker that does not stop the units that get through]. The column tests of
`canal_test` (twelve tanks, a blown bridge) and the stuck audit show no
jam at the bridges.

## Red canyon (prompt 146)

`red_canyon` (6.0 km × 4.0 km sketch map for twelve players, 3 001 × 2 001
samples, relief 172 m; 30 744 objects: 7 700 olive trees, camelthorn,
agaves, stones and boulders, 58 buildings, tents and dumps of twelve camps,
four steel arches; a canyon with walls of 110 m, 34 table mountains and
massifs) measured on 29.11.2026 on the Mac mini of the session (Apple M1,
8 GPU cores: the bare ground alone stays under 30 FPS), so **right after
`test_huge` on the same machine** (the other 6 km map; prompt 143), each
pair of runs one after the other, 1280 × 720, high, release builds for the
simulation and the debug bridge in Godot:

| What | Command | `test_huge` | `red_canyon` | Budget / judgement |
|---|---|---|---|---|
| Generating | `just gen-sketch red_canyon` | – | about 40 s (release; the canyon's banded walls and ledges cost little, the woods over the whole map most) | – |
| Load: decode + hash, objects | `cli scale-bench --map … --players 12` | 143 + 69 ms (102 503 objects) | 135 + 57 ms (30 744 objects) | |
| Load: `Sim::new` battle / base building | `scale-bench` | 430 / 1 280 ms | 409 / 1 225 ms | |
| Memory: path grid battle / base, vision grid, vision of twelve players | `scale-bench` | 47.5 / 116.6 MB, 5.8 MB, 17.7 MB | 47.4 / 116.2 MB, 7.2 MB, 17.7 MB | the same size |
| Longest path, tank / infantry (corner to corner) | `scale-bench` | 40 ticks, 1.31 M nodes / 35 ticks, 1.13 M nodes | 40 ticks, 1.30 M nodes / 26 ticks, 0.82 M nodes | budget 32 768 nodes per tick |
| Blowing all four bridges | `scale-bench` | grid update 31 ms (12 ms at most per bridge), both routes again after 77 ticks | **grid update 124 ms (26–40 ms per bridge)**, routes after 71 ticks | each bridge relabels the regions of the canyon floor and the plain on both sides: a one-off hitch of up to 40 ms per bridge [open, as the 93 ms of `test_huge_city`] |
| Path search, 200 single orders within 1 400 m | `cli path-bench --map … --range-m 1400` | 285 requests, 68 000 nodes per request, all planned after 494 ticks; planning ticks mean 4.17 ms (p99 5.3, max 9.0) | 479 requests, **106 000 nodes per request, all planned after 1 503 ticks (75 s)**; planning ticks mean 4.17 ms (p99 7.7, max 10.4), all ticks max 27.9 ms | the budget caps the tick; the canyon makes every way across it long (bridges or descents), so routes wait three times as long |
| Twelve hard AIs, 1 524 units (`bench_red_canyon.toml` / `bench_huge.toml`, `--teams 2 --units 1500`, 6 000 ticks) | `cli bench` | sim step mean 7.44 ms (p99 9.7, max 22.7), paths 4.0, vision 0.60, AI 0.49 ms | sim step mean 7.42 ms (p99 10.5, **max 71.2**: ticks 0 and 146 with 65 and 43 ms of destruction and no shot: the tank blocks stand and drive in olive scrub and crush trees, each felled tree changes the path grid), paths 4.2, vision 0.41, AI 0.56 ms | p99 at the 10 ms of prompt 143's recommendation; the two spikes come from armies spawned in scrub (in a match they arrive on tracks and spread over time) |
| Vision with twelve players, 40 moving tanks each, shared in two teams | `scale-bench` | vision phase mean 0.112 ms (max 0.54) | 0.089 ms (max 0.43) | |
| **Vision budget at 1 500 units** (two players, 750 units each moving within ±1 500 m) | `cli vision-bench --map … --units 1500` | 87 300 ray steps per tick on average (max 405 600, the budget is 400 000), **longest queue 689 units**, tick mean 6.1 ms (p99 9.7) | **97 500 ray steps per tick (+12 %), max 408 700, longest queue 909 units (+32 %)**, tick mean 5.1 ms (p99 8.5) | seeing downhill from the rims (a 25 % longer reach where the ground falls 20 m or more) costs more ray steps; the queue drains (546 of 600 ticks with updates), late viewsheds lag a few ticks behind fast moves |
| Frame rate, high | `just objects-bench <map> --markers=…` | wood near 15.7, middle 15.1, overview 19.7, bare 25.7, village 17.0 FPS | near 27.4, middle 21.5, overview 24.8, bare 26.4, camp 28.1; the summit 27.4, the north bridge 23.1, the works 27.4, the mine 27.6, the canyon floor 22.0, a terrace 26.6, the north-west ruin 27.5 FPS | 60 FPS (M1 Max) |
| Frame rate with twelve armies (`bench-view` start of `bench_red_canyon.toml` / `bench_huge.toml`, 252 / 272 units in view of the scenario's first groups) | `godot … --scenario=<bench> --ai=hard --perf-bench` | standing 19.8 / 19.9 / 18.6 FPS (40 / 150 / 600 m), battle 19.0 / 19.4 / 17.0 | standing 23.2 / 22.2 / 22.1, "battle" 21.2 / 23.6 / 22.7 (the armies stand 2–5 km apart: no shot within 150 s) | |

`red_canyon` is **not slower** than `test_huge` in any view (it has a third
of the objects; the bare ground is the same); the canyon views (floor 22,
north bridge 23 FPS) are its slowest, the steep walls fill the screen with
terrain. On the M1 Max, where `test_huge` was estimated at 50–95 FPS, the
canyon map is expected at least as fast [not measured on the M1 Max].
Nothing was thinned. The costs of the canyon are in the simulation: the
path search plans 1.5 times as many nodes per request and needs three
times as long until all routes stand (the budget caps the tick, the wait
grows), blowing a bridge costs a hitch of 26–40 ms (the region grids of
the floor sections and both banks are labelled again), and the vision
does 12 % more ray steps with a 32 % longer queue at 1 500 units, inside
the budget. Twelve normal computer players (6v6 tournament, docs/AI.md)
think 35–54 µs per tick on average (German / Soviet armies; peaks of
10–16 ms when several plan at once), as on `test_huge_city` (51 µs).

## Hedgerow coast (prompt 147)

`hedgerow_coast` (6.0 km × 4.0 km sketch map for twelve players, 3 001 ×
2 001 samples, relief 33 m; 102 470 objects: 33 686 hedgerow bank pieces,
54 000 trees, 6 436 concrete teeth, 1 888 hedgehogs, 3 884 rocks and
boulders, 1 444 gate posts, 632 haystacks, 79 buildings and the abbey
ruin) measured on 29.11.2026 on the Mac mini of the session (Apple M1,
8 GPU cores; GPU-bound: the bare ground alone stays under 30 FPS), so
**relative to `test_huge_city` on the same machine** (the other 6 km × 4 km
map with twelve starts and almost exactly as many objects: 102 462, 6 259
of them buildings), one right after the other under the machine-wide lock
of the session, 1280 × 720, high:

| What | Command | `hedgerow_coast` | `test_huge_city` (same machine) | Budget |
|---|---|---|---|---|
| Loading | `cli map-info`, the game's log | decode, validate, hash 154 ms, objects 78 ms; in the game 5.8 s (terrain 3.1 s) | 147 ms, 68 ms; 5.1 s (terrain 2.3 s) | – |
| Grid | `cli scale-bench --players 12` | `Sim::new` 0.46 s (battle) / 1.26 s (base: 24 cost tables, path grid 125 MB) | 0.39 s / 1.14 s (110 MB) | – |
| Longest way | the same (corner to corner) | tank 27 ticks (123 ms), squad 32 ticks (188 ms: banks cost the squad 15 % speed) | tank 28 ticks (127 ms), squad 20 ticks (103 ms) | 32 768 nodes per tick |
| All 8 bridges blown | the same | grid update 0.8 ms | 257 ms (up to 89 ms for one bridge) | – |
| Sight | the same, 480 moving tanks | vision phase mean 0.083 ms (p99 0.24), tick 5.5 ms; fog of a team 0.47 ms | 0.068 ms (p99 0.17), 4.4 ms; 0.45 ms | – |
| Path search | `cli path-bench --range-m 1800` (200 single orders) | 514 requests (all found), 49 900 nodes per request, planning ticks mean 4.9 ms (p99 6.4, max 6.7), all ticks mean 0.73 ms (p99 5.3, one tick 38.7 ms) | 264 requests (all found), 59 100 nodes per request, planning ticks 4.6 ms (p99 5.7), all ticks 0.61 ms (max 6.0) | 32 768 nodes per tick |
| Twelve armies | `cli bench`, 984 units (82 per player at the starts: 2 trucks, 40 tanks, 40 squads), AI normal, 3 000 ticks | sim step mean 8.1 ms (p99 10.1, max 11.4); paths 4.2, movement 1.4, projectiles 1.3, AI 0.13 ms | 6.1 ms (p99 7.9, max 8.6); paths 4.7, movement 0.55, projectiles 0.15, AI 0.08 ms | 50 ms per tick |
| Frame rate, objects | `just objects-bench <map> --markers=…` | near 18.2, middle 16.5, overview 19.8 (1 870 draw calls), bare 28.1, village 25.6; church 24.9, bocage 25.4, beach 26.3, abbey 22.0, sunken lane 17.9, south field 23.2 FPS | near 17.3, middle 15.1, overview 16.8 (3 781 draw calls), bare 25.6, village 23.8; six supply points 19.0–28.8 FPS | 60 FPS (M1 Max) |
| Frame rate, twelve armies | `just bench-view` with the same 984 units | standing 40 / 150 / 600 m: 19.6 / 17.8 / 19.9; battle: 20.1 / 18.9 / 20.1 FPS | 19.1 / 17.5 / 19.8; battle: 13.3 / 19.7 / 17.8 FPS | 60 FPS (M1 Max) |
| Generating | `just gen-sketch hedgerow_coast` | about 12 s (release) | – | – |

The tens of thousands of bank pieces cost nothing beyond the other 6 km
map: every view of the coast lies between 4 % slower and 18 % faster
(the overview: half the draw calls, the banks are one kind in four
variants, instanced, with their far meshes beyond 220 m; the battle at
40 m is 51 % faster, the city's battle was heavier there), the grid is built 15 %
slower and holds 13 % more, the sight phase costs 22 % more (more solid
vision cells: the banks), all far below their budgets. The tick with
twelve armies is 33 % longer (8.1 against 6.1 ms): movement checks the
infantry's slowing in banks, and the armies of the camps behind the beach,
1.6 km apart, already shoot at each other within 150 s (projectiles). The
slowest view is the sunken lane at 150 m (17.9 FPS: 2.3 M triangles of
banks, trees and orchards). One planning tick of the path bench took
38.7 ms (single, not repeated in the twelve-army bench: max 11.4 ms).
Nothing was made longer or thinned: the 8 m pieces and the field sizes
stay as the prompt asks. On the M1 Max `test_huge_city` was not measured
either; scaled by the ratio of the other maps (about 3.5–4) the coast is
expected at 60–100 FPS there [not measured].

## Ochre city (prompt 145)

`ochre_city` (6.0 km × 4.0 km sketch map for twelve players, 3 001 × 2 001
samples, relief 91 m; 120 700 objects: 68 800 trees, 32 000 macchia bushes,
13 000 railing pieces, 3 871 houses of the family "south" in 195 blocks,
2 039 palazzine, 4 palazzi, the stadium and the small one, 54 bridge
arches) measured on 30.11.2026 on the Mac mini of the session (Apple M1,
8 GPU cores; GPU-bound, the bare ground alone stays under 30 FPS), so
**relative to `test_huge_city`** (the dense 6 km test map of prompt 143:
6 259 buildings, 94 759 trees) and `test_huge` / `test_large` on the same
machine, directly after one another, 1280 × 720, high, debug bridge (the
ticks, the path search and the twelve-player frame rates were measured
before the last four blocks of the loop quarter, 67 houses, were added):

| What | `ochre_city` | comparison (same machine) |
|---|---|---|
| Load (`just scale-bench <map> 12`): files, decode + hash, objects | 2 ms (9.6 MB), 176 ms, 82 ms (120 672 objects) | `test_huge_city`: 4 ms (8.6 MB), 155 ms, 79 ms (102 462) |
| Memory: rasters, objects; path grid battle / base building; vision of 12 players | 28.6 MB, 2.8 MB; 41.7 / 110.5 MB; 17.7 MB | 28.6 MB, 2.3 MB; 41.8 / 110.9 MB; 17.7 MB |
| Longest path corner to corner, tank / infantry | 34 ticks, 1.10 M nodes / 30 ticks, 0.97 M nodes (slowest tick 5.5 / 5.9 ms) | 28 ticks, 0.90 M / 20 ticks, 0.64 M |
| Blowing every bridge (grid update in its tick) | 54 arches of nine bridges, at most 104 ms (the arch whose fall splits the map in two; another one 76 ms), routes again within 8 ticks | 8 bridges, at most 90 ms |
| Vision, 40 moving tanks per player, shared vision in two teams | vision phase 0.17 ms per tick (p99 0.54), fog of the team 0.50 ms | 0.08 ms, 0.48 ms |
| Path search (`cli path-bench --range-m 1800`, 200 single orders) | 305 requests (all found), 26 000 nodes per request, planning ticks mean 5.0 ms (p99 6.0, max 6.6), all ticks mean 0.59 ms (one of 14 216 at 33 ms) | 264 requests, 59 000 nodes per request, planning ticks mean 5.0 ms (p99 6.6, max 6.9) |
| Path search, shelled (a copy with 769 objects in ruins: the inner city within 450 m of the rondel, the stadium, the palazzine within 300 m of the square of the south; `build/ochre_city/design/ruined_copy.py`, not in the repository) | 265 requests, 29 000 nodes per request, planning ticks mean 5.0 ms (p99 6.2, max 6.3) | – |

**Ticks with twelve players at the unit limit** (`cli bench --scenario
data/scenarios/bench_ochre.toml --teams 2 --ticks 12000`: twelve hard AIs
in the map's two teams with shared vision, 40 tanks and 40 rifle squads per
player, 984 units with the trucks, 4 320 soldiers; for comparison
`bench_huge.toml --units 960` on `test_huge`, the same number of units; ms
per tick):

| | sim step mean | p99 | max | path search mean | vision mean | AI think, all (max) | lockstep frames per tick |
|---|---|---|---|---|---|---|---|
| `ochre_city` | 8.08 | 11.9 | 103.1 (tick 0: 95 ms in destruction, 59 of the units were placed on cells blocked for them in the woods; later at most 59.9 with one path search tick of 54 ms) | 4.48 | 1.29 | 2.08 (15.2) | 66 B |
| `test_huge` | 6.82 | 10.3 | 49.5 (burning objects) | 3.86 | 0.86 | 2.89 (27.6) | 68 B |

The armies march from the camps into the city in the first five minutes
and meet at the bridges in the next five (967 of 984 units alive after ten
minutes: the fighting only begins; the AI's think time grows to 5 ms per
tick while they meet). The tick stays within p99 12 ms and mean 8 ms, as
prompt 143 projected for about 1 000 units (6–8 ms, p99 under 10 ms on
`test_huge`; 20 % more here: the city's vision and paths). The path search
runs at its budget every tick (4.5 ms; 9 243 of 13 674 requests were
dropped by newer orders before they were planned), so routes wait, as on
`test_huge`.

**Frame rate** (`just objects-bench <map> --markers=…`, objects-bench
`--blocks-bench`; FPS, frame time in brackets):

| View | `ochre_city` | `test_huge_city` | `ochre_city` / `test_huge_city` |
|---|---|---|---|
| densest wood, near (15 m) | 20.2 (49.4 ms; 182 trees in the chunk) | 17.9 (55.8 ms; 408 trees) | +13 % |
| wood, middle (120 m) | 19.0 (52.7 ms) | 15.3 (65.5 ms) | +24 % |
| overview (600 m) | 21.6 (46.4 ms; 2 476 draw calls, 0.61 M triangles) | 17.0 (59.0 ms; 3 781 draw calls, 1.19 M) | +27 % |
| bare ground (600 m) | 26.4 (38.0 ms) | 26.4 (37.9 ms) | 0 % |
| village / city at 150 m | palazzine 22.5 (1.95 M triangles) | village 25.5 | −12 % |
| 150 m over the city (`--markers`) | rondel 25.8, blocks 26.8, stadium 26.1, park hill 24.8, square of the south 26.6, axis bridge 22.4, north avenue 25.1 | central place 28.7, north quarter 25.0, south-east quarter 23.8, station 24.4 | about the same (22–27 against 24–29) |
| over the blocks at 35 / 110 / 350 m (`--blocks-bench`) | 32.7 / 26.2 / 21.4 (5 893 draw calls at 350 m) | `south_city_test` 32.2 / 25.4 / 23.0 | +2 / +3 / −7 % |
| loading until the first frame | 5.2 s (simulation 1.4, terrain 2.3, objects 0.7 s; 120 739 objects in 30 772 nodes) | 4.7 s (1.3 / 2.2 / 0.5 s; 102 462 in 29 188 nodes) | +0.7 s |

The ochre city lies in the range of the dense 6 km test map in every view:
its woods are lighter (the Mediterranean stands: stone pines, holm oaks,
olives, cypresses; 182 trees in the densest 128 m chunk against 408
conifers and oaks), so the wood and the overview views are 13–27 % faster;
over the garden city of palazzine (the heaviest objects: up to 1.95 M
triangles in view at 150 m) it is 12 % slower than the village of
`test_huge_city`, over the blocks as fast as `south_city_test` (prompt 144)
except at 350 m (−7 %). With the factor of about 3.9 between this M1 and the
M1 Max (prompts 139/141/144) the slowest views (the wood at 120 m, 19 FPS;
the palazzine and the axis bridge at 150 m, 22.5 FPS) are expected at
about 75–90 FPS on the M1 Max [not measured there]. Nothing was thinned.
The measurements ran on the final map; a draft with 230 buildings fewer
and woods at 11 m instead of 10 m measured the same within 1 FPS in every
view but the middle one (15.5 FPS: the densest wood chunk was another one).

**Frame rate with twelve players at the unit limit** (Godot with
`--scenario=bench_ochre.toml --ai=hard --perf-bench`: the own army of 82
units in view; `bench_large` on `test_large`, 254 own units, for comparison):

| View | `ochre_city`, 12 players × 80 units | `test_large`, `bench_large` (2 players, 504 units) | ratio |
|---|---|---|---|
| standing 40 / 150 / 600 m | 19.2 / 17.1 / 21.0 FPS | 21.8 / 21.0 / 20.5 FPS | −12 / −19 / +2 % |
| "battle" 40 / 150 / 600 m (no shot within 150 s: the armies only advance) | 23.3 / 23.6 / 24.6 FPS | 24.7 / 21.8 / 21.7 FPS | −6 / +8 / +13 % |
| simulation and AIs per frame (`SimHost.process_usec`, about one tick a frame) | 10.1–14.3 ms | 2.5–7.3 ms | |
| "Too many instances using shader instance variables" | 0 (1 130 before raising the buffer, decision 18 of the prompt) | 0 | |

The frame rate with twelve players at the unit limit lies within a fifth of
`bench_large` on `test_large` on this machine; the simulation of twelve hard
AIs takes 10–14 ms of every frame (as in prompt 143 with `bench_huge`:
16–21 ms for 3 024 units). With 960 units on the city the shader
instance-uniform buffer (`limits/global_shader_variables/buffer_size`, halved
to 524 288 in prompt 208 [provisional]) overflowed: `bench-view` printed
1 130 errors "Too many instances using shader instance variables", without
units and on `test_large` none. Back at 1 048 576 (16 MB of GPU memory) the
errors are gone; the frame rates moved by +1 to +3 FPS (19.2 / 17.1 / 21.0
standing against 17.8 / 15.7 / 20.0 with the smaller buffer in the
first run).

## Alpine city (prompt 142)

`alpine_city` (4.0 km × 2.664 km sketch map for six players, 2 001 × 1 333
samples, relief 293 m; 68 100 objects: 55 600 trees, about 1 480 alpine
city houses in 85 blocks, 330 villas with fences, hedges and garden walls,
the cathedral, the fortress of 34 pieces, the airfield, the station with
its canopies and sheds, 37 viaduct spans, 42 bridge arches, rocks and
boulder rows) measured on 29.11.2026 on the Mac mini of the session
(Apple M1, 8 GPU cores; GPU-bound, the bare ground alone stays under
30 FPS), so **relative to `taunus_fever` on the same machine** (the
tables above are an M1 Max), 1280 × 720, high:

| What | Command | `alpine_city` | `taunus_fever` (same machine) | Budget |
|---|---|---|---|---|
| Grid | `Sim::new` (path-bench "built in") | 0.19 s | 0.15 s | – |
| Path search | `cli path-bench --map data/maps/<map> --range-m 1400` (200 single orders) | 849 requests (838 found, 11 dropped: targets in the river, the mountains and houses), 42 000 nodes per request, planning ticks mean 4.4 ms (p99 5.7, max 6.3), all ticks mean 0.52 ms (p99 4.9) | 1 665 requests (all found), 7 900 nodes per request, planning ticks mean 4.2 ms (p99 5.1, max 5.6), all ticks mean 0.34 ms | 32 768 nodes per tick |
| Path search, shelled | the same on a copy with 469 objects in ruins (the old town within 380 m of the cathedral square, the cathedral, the main line's viaduct; `build/alpine_city/design/ruined_copy.py`, not in the repository) | 38 000 nodes per request, planning ticks mean 4.5 ms (p99 5.7, max 6.0) | – | 32 768 nodes per tick |
| Frame rate, high | `just objects-bench <map> --markers=…` | densest wood (392 trees in a chunk) near 20.0, middle 16.9, overview 21.5, bare 29.7, village 20.7; cathedral square 28.3, fortress 24.8, station 27.6, airfield 27.2, viaduct 23.0, bend park 22.0, south-west quarter 22.0, foot of the serpentine 17.7, west park 21.6 FPS | near 20.3, middle 16.5, overview 19.1, bare 27.1, village 26.0; market 25.4, castle 19.6, summit 16.6, foot of the serpentine 15.1, spa house 23.8, station 25.3, villas 19.9, south quarter 20.7, valley 24.8 FPS | 60 FPS (M1 Max) |
| Generating | `just gen-sketch alpine_city` | about 7 s (release) | about 18 s (release, M1 Max) | – |

The two maps lie within a few percent of each other in every view; the
larger map with about twice the houses is not slower (overview +13 %,
bare ground +10 % on the alpine city: fewer trees in view; village −20 %:
the old town's blocks against the half-timbered rows). On the M1 Max
`taunus_fever` ran at 53–104 FPS on high (wood at the mountain just under
60), so the alpine city is expected in the same range there [not measured
on the M1 Max]. Nothing was thinned. The path search plans as many
nodes per tick as on the other maps (the budget caps it); single requests
are long because the river allows crossings only at seven bridges and the
mountains and the fortress hill's walls close large areas (as on
`meander_valley` and `battery_heights`, 65 000–78 000 nodes per request).
Six computer players (3v3 tournaments, docs/AI.md): the AI costs 8–11 µs per
tick on average for all six with normal AIs and 14–18 µs with hard ones
(peaks 1.6–9.1 ms in single ticks when a group plans), a 30-minute 3v3
game runs in about 30 s on one core of the M1.

## Taunus fever (prompt 140)

`taunus_fever` (3.6 km × 2.4 km sketch map, 1 801 × 1 201 samples, relief
131 m; about 85 000 objects: 69 600 trees (6.5 m spacing on the mountain,
the castle hill and the ridge, 8 m in the edge woods), 256 half-timbered
row houses, 484 villas with fences, hedges and garden trees, the castle
ruin, the landmarks, brook hedges, boulder rows and log steps) measured on
29.11.2026, Apple M1 Max, no other game window open.

| What | Command | taunus_fever | Budget |
|---|---|---|---|
| Grid | `Sim::new` (path-bench "built in") | 0.16 s | – |
| Path search | `cli path-bench --map data/maps/taunus_fever --range-m 1400` (200 single orders) | 1 665 requests (all found), 7 900 nodes per request, planning ticks mean 4.4 ms (p99 5.4, max 6.0), all ticks mean 0.36 ms (p99 4.1) | 32 768 nodes per tick |
| Path search, shelled | the same on a copy with 274 houses of the old town and the castle's pieces in ruins (walls half rubble, half breaches) | 8 000 nodes per request, planning ticks mean 4.5 ms (p99 5.7, max 6.1) | 32 768 nodes per tick |
| Frame rate, high | `just objects-bench taunus_fever --markers=supply_market,castle,supply_summit,serpentine_foot,spa_house,station,villas,supply_south,view_valley` (1280 × 720) | densest wood (mountain) near 77.0, middle 64.5, overview 71.1, bare 104.1, old town 102.1, market 99.9, castle 70.6, summit 59.3, foot of the serpentine 53.5, spa house 92.9, station 98.8, north villas 73.5, south quarter 80.0, valley 97.4 FPS | 60 FPS |
| Frame rate, medium | the same with `--quality=medium` | middle 82.6, overview 97.5, castle 86.5, summit 76.8, foot of the serpentine 69.1, north villas 97.0 FPS | 60 FPS |
| Generating | `just gen-sketch taunus_fever` | about 18 s (release) | – |

With the first woods (6.5 m everywhere, 92 000 trees) the wood views ran
at 54–60 FPS on high; the edge woods were thinned to 8 m (heavy tanks
push through them; the mountain, the castle hill and the ridge keep dense
stands so that vehicles stay on the serpentine and the drives). The views
over the mountain's wood stay just under 60 FPS on "high" like the other
wooded sketch maps (`river_front`, `archipelago`) [open]; medium stays
above 60 everywhere. The houses (about 850) cost nothing measurable: old
town and market 100 FPS.

## Clock tower (prompt 138)

`clock_tower` (3.6 km × 2.4 km city sketch map, 1 801 × 1 201 samples,
relief 13 m; 15 120 objects: about 175 brick blocks with 3 810 straight,
corner, gate and wedge houses and 376 curved pieces, 369 back houses and
280 sheds, 9 940 trees (parks, avenues, quays, start parks), the
landmarks of prompt 137, 45 pieces of long stone bridges, 40 pier pieces)
measured on 29.11.2026, Apple M1 Max, no other game window open.

| What | Command | clock_tower | Budget |
|---|---|---|---|
| Loading and files | `just map-check clock_tower` | 2.13 MB files, checked in 1.8 s | – |
| Grid | `Sim::new` (path-bench "built in") | 0.18 s | – |
| Path search | `cli path-bench --map data/maps/clock_tower --range-m 1400` (200 single orders) | 398 requests (278 found, 29 failed, 91 dropped: targets in houses, courts and the river), 11 300 nodes per request, planning ticks mean 4.2 ms (p99 5.3, max 11.4), all ticks mean 0.24 ms (p99 4.1) | 32 768 nodes per tick |
| Path search, shelled | the same on a copy with the knee quarter's 373 houses in ruins, the clock tower fallen north and the chimney fallen west (debris bands) | 10 400 nodes per request, planning ticks mean 4.1 ms (p99 5.3, max 11.7) | 32 768 nodes per tick |
| Frame rate, high | `just objects-bench clock_tower --markers=supply_bridge,clock_tower,big_wheel,station,supply_palace,supply_round_n,blocks,view_street_nw,chimney` (1280 × 720) | near 91.2, middle 78.7, overview 86.1 (4 637 draw calls), bare 104.9, middle bridge 92.0, clock tower 91.7, big wheel 81.0, station 92.5, palace park 79.4, round park 90.5, knee quarter 101.1, side street 97.2, chimney 110.5 FPS | 60 FPS |
| Frame rate over the blocks | `just objects-bench clock_tower --blocks-bench --quality=…` at 35 / 110 / 350 m | high 96.3 / 98.7 / 92.7 FPS, medium 119.9 / 119.9 / 119.3 (vsync) | 60 FPS |
| Generating | `just gen-sketch clock_tower` | about 9 s (release) | – |

More blocks than the prompt's 110–130 (about 175, 100–190 m): the frame
rate stays in the range of `iron_tower`, so the map was neither shrunk nor
thinned. `just stuck-audit --map=clock_tower --no-ai`: 110 group orders,
352 units, 351 arrived; one Tiger of the heavy group (start 3 → start 0)
gave up at the south end of the bridge x = 449, where its group meets the
traffic of the other direction on the one-lane deck (reachable; its
twin crossed) [open: one-lane bridges and head-on traffic].

## Iron tower (prompt 136)

`iron_tower` (3.6 km × 2.4 km city sketch map, 1 801 × 1 201 samples,
relief 12 m; 17 980 objects: 160 perimeter blocks with 4 800 city houses,
446 back houses and 320 sheds, 12 380 trees (garden, park, islands,
avenues, start parks), the palace, the quadrangle, the iron tower, 64
pieces of long stone bridges) measured on 29.11.2026, Apple M1 Max, no
other game window open.

| What | Command | iron_tower | Budget |
|---|---|---|---|
| Loading and files | `just map-check iron_tower` | 2.26 MB files, checked in 1.5 s | – |
| Grid | `Sim::new` (path-bench "built in") | 0.21 s | – |
| Path search | `cli path-bench --map data/maps/iron_tower --range-m 1400` (200 single orders) | 428 requests (317 found, 19 failed, 92 dropped: targets in houses, courts and the river), 12 700 nodes per request, planning ticks mean 4.2 ms (p99 5.6, max 11.4), all ticks mean 0.28 ms (p99 4.2) | 32 768 nodes per tick |
| Frame rate, high | `just objects-bench iron_tower --markers=supply_bridge,supply_tower,view_palace,supply_star_nw,blocks,supply_square_nw` (1280 × 720) | near (garden wood) 90.0, middle 80.4, overview 83.4 (6 301 draw calls), bare 101.9, middle bridge 93.2, tower 98.3, palace terrace 95.0, star square 82.7, side street 91.9, bridge square 105.9 FPS | 60 FPS |
| Frame rate over the blocks | `just objects-bench iron_tower --blocks-bench --quality=…` at 35 / 110 / 350 m | high 119.8 / 103.1 / 89.6 FPS, medium 119.9 / 120.0 / 118.9 (vsync) | 60 FPS |
| Generating | `just gen-sketch iron_tower` | about 4 s (release) | – |

160 blocks instead of the prompt's 110–130 (blocks of 150–190 m, the
prompt's 80–160 m would have given more): the camera sees at most about
40 blocks, so the frame rate stays in the range of `city_quarter`
(prompt 134: 93–97 FPS) and the map was neither shrunk nor thinned.
`just stuck-audit --map=iron_tower --no-ai`: 110 group orders, 352 units,
all arrived.

## Desert plateau (prompt 133)

`desert_plateau` (4.0 km × 4.0 km sketch map, 2 001 × 2 001 samples,
relief 110 m; 6 892 objects: 639 boulders on the wadi rims and screes,
palms, 76 buildings, six long stone bridges) measured on 25.11.2026,
Apple M1 Max.

| What | Command | desert_plateau | Budget |
|---|---|---|---|
| Loading and files | `just map-info desert_plateau` | 2.73 MB files, 20.0 MB in memory, decode + validate + hash 116 ms, objects 34 ms | – |
| Grid | `Sim::new` (path-bench "built in") | 0.29 s | – |
| Path search | `cli path-bench --map data/maps/desert_plateau --range-m 1400` (200 single orders) | 225 requests (all found), 67 100 nodes per request, planning ticks mean 4.7 ms (p99 5.9, max 6.3), all ticks mean 0.56 ms (p99 4.7) | 32 768 nodes per tick |
| Frame rate, high | `just objects-bench desert_plateau --markers=supply_w_oasis,supply_w_fort,ford_w_1,supply_s_derrick` (1280 × 720) | near 92.3, middle 79.0, overview 104.7, bare 116.1, village 100.5, oasis 73.1, fort 95.8, ford 90.1, derrick 96.1 FPS | 60 FPS |
| Generating | `just gen-sketch desert_plateau` | about 4 s (release) | – |

## Iron tower (prompt 135)

`just tower-bench` on `tower_test` (the tower in the middle of a 600 m park,
393 trees, 14 houses), Apple M1 Max, 1920 × 1080, frames capped at the
display's 120 Hz, 2026-11-29; the camera pans slowly over each view:

| View | Distance | High | Medium |
|---|---|---|---|
| on its foot (fading) | 35 m | 119.8 FPS (worst 10.7 ms) | 119.8 |
| behind it (it stands between camera and focus) | 110 m | 103.1 FPS (worst 11.4 ms) | 120.0 |
| behind it | 350 m | 112.5 FPS (worst 10.4 ms) | 120.1 |
| beside it | 110 m | 101.8 FPS (worst 10.3 ms) | 120.0 |
| overview | 600 m | 107.0 FPS (worst 10.7 ms) | 120.0 |

The tower is one node of about 5 500 triangles in three meshes (iron,
bases, its far mesh beyond 1 100 m); 101–120 FPS on high is the range of
`city_quarter` (93–97) and the other city maps. Its shadow is cut by
the zoom's shadow distance like every other one (no change of the shadow
range); it was not seen to flicker in the stills, not checked in motion
(open). The fall costs a second node for 6 s. Simulation: a tower adds
nothing per tick until it falls; the fall rebuilds the path and vision cells
of the band (one area, about 250 × 40 m) once, like a few destroyed houses.

## Southern city (prompt 144)

`south_city_test` (1.0 × 0.8 km, 2 189 objects: the stadium of 34 pieces,
149 houses of the family "south" in six blocks, a palazzo of 12 pieces, 221
palazzine with their railings and garden trees, the hall, sports grounds,
555 trees). Measured on the Mac mini of the session (Apple M1, 8 GPU cores;
the tables above are mostly an M1 Max), 1280 × 720, high, 2026-11-29,
directly after one another beside `alpine_town_test` on the same machine
(the debug bridge):

| Measure | How | `south_city_test` | `alpine_town_test` (same machine) |
|---|---|---|---|
| Over the blocks (marker `blocks`) | `just objects-bench <map> --blocks-bench` at 35 / 110 / 350 m | 32.0 / 25.2 / 22.9 FPS; 589 / 953 / 3 148 draw calls, 1.30 / 1.09 / 1.17 M triangles | 28.8 / 25.5 / 23.4 FPS; 550 / 979 / 3 234 draw calls, 1.00 / 0.75 / 0.70 M triangles |
| The same on medium | `--quality=medium` | 40.1 / 33.7 / 31.7 FPS | – |
| Wood, village, overview, bare ground | `just objects-bench <map>` | near 27.4, middle 21.4, overview (600 m) 19.9 (3 922 draw calls, 1.89 M triangles), village (150 m) 23.6; bare ground 26.3 | near 20.5, middle 19.0, overview 30.7 (2 792 draw calls, 0.64 M triangles), village 25.7; bare ground 35.3 |
| 150 m over the landmarks | `--markers=stadium,palazzine,palazzo` (alpine: `cathedral,fortress,station`) | stadium 23.8, palazzine 23.0, palazzo 25.0 FPS | cathedral 25.6, fortress 13.2, station 25.1 FPS |

Over the blocks and in the near, middle and village views the southern city
is in the range of the alpine town or better (−8 % to +34 %). The overview is lower (19.9 against
30.7 FPS), but so is the bare ground of the Mediterranean biome on this
machine (26.3 against 35.3 FPS: its terrain and sky, no objects in view): the
objects of the whole map in view cost 12 ms on the southern city against
4 ms on the alpine town, the 221 palazzine (about 2 400–3 100 triangles each,
up to 12 surfaces) are most of it.

**Projection to the city of prompt 145** (about 250 blocks and 1 500
palazzine on 6 × 4 km). A temporary stress map of 2.4 × 1.6 km (not
committed: 1 808 palazzine on plots along streets 64 m apart, 56 blocks of
the family with 1 415 houses, a stadium; 14 811 objects) measured in the same
session: near 35.0, middle 23.2, village / blocks / palazzine / stadium at
150 m 24.4 / 24.5 / 23.0 / 23.7 FPS, bare ground 26.1, **overview (600 m)
16.4 FPS** (5 089 draw calls, 3.51 M triangles; 23 ms of objects). The
camera sees at most about 1.0 × 0.6 km, and the stress map is denser than the
quarter of 145 (about 1 150 palazzine per km² here; the prompt's quarter has
1 000–1 500 on about 3 km², 320–480 per km²); the views at 15–150 m
stay in the range of `alpine_town_test` and `test_huge_city` (prompt 143).
With the factor of about 3.9 between this M1 and the M1 Max that the spa town
and the alpine town gave, the worst view (the overview over the palazzine and
blocks) is expected at about 60–65 FPS on the M1 Max and the others at
85–135 FPS [not measured there]. That is enough: nothing was merged or
simplified. If 145 measures its overview under 60 FPS on the M1 Max, the
first step is a far variant of the palazzina (one box with the roof, beyond
about 300 m, like the far meshes of trees) or fewer railing pieces (one
railing object per plot front instead of three); the houses themselves are
MultiMeshes per kind, design and 128 m chunk, so draw calls grow with the
chunks in view and the designs, not with the houses.

## Alpine town (prompt 141)

`alpine_town_test` (1.0 × 0.8 km, 2 234 objects: 102 alpine houses in four
blocks and 23 narrow old town houses round the cathedral square, the
cathedral in four pieces, the fortress of 29 pieces, two hangars, the
station with its buildings, seven viaduct spans, 1 624 trees, 386 fence
pieces). Measured on the Mac mini of the session (Apple M1, 8 GPU cores;
the tables above are an M1 Max), 1280 × 720, high, 2026-11-29, beside
`spa_town_test` on the same machine:

| Measure | How | `alpine_town_test` | `spa_town_test` (same machine) | Target |
|---|---|---|---|---|
| Over the old town (marker `village`, the square) | `just objects-bench <map> --roofs-bench` at 35 / 110 / 350 m | 22.0 / 24.9 / 22.7 FPS; 622 / 1 013 / 3 083 draw calls, 1.29 / 0.85 / 0.61 M triangles | 30.9 / 25.2 / 21.6 FPS; 574 / 893 / 2 354 draw calls | ≥ 60 FPS (M1 Max) |
| Wood, village, overview | `just objects-bench <map>` | near 20.0, middle 19.3, overview (600 m) 26.4 (2 792 draw calls), village (150 m) 22.4; bare ground 29.4 | near 22.7, middle 17.7, overview 31.8, village 25.5; bare ground 36.4 | ≥ 60 FPS (M1 Max) |

The machine is GPU-bound (render CPU 0.9–1.4 ms per frame; the bare
ground alone stays under 40 FPS on both maps), so the absolute numbers are
far below the targets measured on the M1 Max; relative to the spa town on
the same machine the alpine town is in the same range (−29 % at 35 m over
the square with the cathedral and the arcaded blocks, −15 % / −17 % in the
overview and on bare ground, which covers 67 % more map; middle view +9 %).
Scaled by the spa town's own ratio (M1 Max / M1 about 3.9 at 35 m, 4 at
110 m) the alpine town is expected at about 85 / 100 / 90 FPS on the M1
Max; not measured there. Nothing was merged or thinned: the arcade walk is
about 30 triangles per arch and the copper roofs a few instructions in the
Roof branch, only for surfaces with `[surface] copper`. Every height and
stage variant of a kind is a MultiMesh of its own (`Plain` beside `Intact`,
six viaduct heights); the 35 m view has 48 draw calls more than the spa
town's.

## Spa town (prompt 139)

`spa_town_test` (0.8 × 0.6 km, 1 756 objects: 143 half-timbered houses in
closed rows, 32 villas, the spa house, the castle ruin of 24 pieces, the
lookout tower, 982 trees, 554 fence, hedge and garden wall pieces), Apple
M1 Max, 1280 × 720, high, frames capped at 120 Hz, 2026-11-29:

| Measure | How | Result | Target |
|---|---|---|---|
| Frame rate over the old town | `just objects-bench spa_town_test --roofs-bench` (marker `village` on the market square) at 35 / 110 / 350 m | 119.9 / 101.8 / 85.9 FPS; 576 / 896 / 2 316 draw calls, 1.6–1.8 M triangles | ≥ 60 FPS |
| Frame rate, wood, village, overview | `just objects-bench spa_town_test` | near 92.3, middle 76.0, overview (600 m) 120.0 (2 067 draw calls), village (150 m) 104.4 FPS | ≥ 60 FPS |

**A town of 700–900 houses (prompt 140).** The houses are MultiMeshes per
kind and 64 m chunk like every building; a view of the old town shows a few
hundred of them at most. Draw calls grow with the chunks in view, not with
the houses in a chunk: `clock_tower` (2 395 houses on 3.6 × 2.4 km) holds
78.7–110.5 FPS on high and 86.1 over the whole map, `iron_tower` (4 800
houses) the same range. A town of 700–900 half-timbered houses and villas
(1 750–4 020 triangles each, as the city houses) is expected at 75–95 FPS
on high in every view; nothing was merged or thinned. The half-timbering is
a few more instructions in the Plaster branch of env.gdshader, only for
surfaces with `env_surface_c` set; the shrubs on the castle crowns are a
handful of foliage cards per piece.

## City landmarks (prompt 137)

`city_landmarks` (1.0 × 0.8 km, 911 objects: 320 houses in nine blocks, the
council hall with the clock tower, palace, station with three shed bays,
power station with chimney, big wheel, 565 trees), Apple M1 Max, 1920 ×
1080, frames capped at the display's 120 Hz, 2026-11-29:

| Measure | How | Result | Target |
|---|---|---|---|
| Frame rate over the town | `just objects-bench city_landmarks --blocks-bench --quality=…` (marker `blocks` between the hall, the ring and the wheel) at 35 / 110 / 350 m | high 89 / 97 / 93 FPS, medium 115 / 120 / 120, low 120 / 120 / 120; 511 / 1 025 / 3 946 draw calls on high, 1.0–2.5 M triangles | ≥ 60 FPS |
| Frame rate at the clock tower | `-- --map=city_landmarks --tower-bench --tower-id=env_clock_tower` (high): foot 35 m, behind 110 / 350 m, beside 110 m, overview 600 m | 102 / 120 / 120 / 97 / 102 FPS (worst frame 14.8 ms) | ≥ 60 FPS |
| Frame rate at the chimney | the same with `--tower-id=env_chimney_tall` | 117 / 108 / 120 / 120 / 120 FPS | ≥ 60 FPS |

The range of `city_quarter` (93–97 on high) and the iron tower. The tall
towers and the big wheel are nodes of their own (about 1 000 / 700 / 3 600
triangles); the camera fade of the towers costs a dither discard on their
surfaces only (`env_tall.gdshader`), every other building keeps
env.gdshader without it. The turning wheel moves 31 nodes a frame. The
fall of a tower rebuilds the path and vision cells of its band once (about
95 × 24 m).

## Meander valley (prompt 132)

`meander_valley` (4.0 km × 4.0 km sketch map, 2 001 × 2 001 samples,
relief 100 m; 40 830 objects: conifers round 16 mesas at 9 m spacing, 60
buildings, seven long stone bridges) measured on 25.11.2026, Apple M1 Max.

| What | Command | meander_valley | Budget |
|---|---|---|---|
| Loading and files | `just map-info meander_valley` | 4.56 MB files, 20.0 MB in memory, decode + validate + hash 97.5 ms, objects 40.8 ms | – |
| Grid | `Sim::new` (path-bench "built in") | 0.42 s | – |
| Path search | `cli path-bench --map data/maps/meander_valley --range-m 1400` (200 single orders) | 454 requests (423 found, 31 dropped: targets in the river or rock), 64 700 nodes per request, planning ticks mean 5.2 ms (p99 6.4, max 10.5), all ticks mean 0.56 ms (p99 5.5) | 32 768 nodes per tick |
| Frame rate, high | `just objects-bench meander_valley --markers=supply_n_manor,height_n_big,battery_n_big,supply_n_church` (1280 × 720) | densest wood near 44.2, middle 42.0, overview 65.8, bare 101.9, village 77.7, manor 84.9, valley edge of the big mesa 73.7, gun ring 83.4, church village 84.0 FPS; near without shadows 63.6, middle 63.6 | 60 FPS |
| Generating | `just gen-sketch meander_valley` | about 4 s (release) | – |

As on the other wooded maps only the views into the conifers stay under 60
FPS with shadows on "high"; the 4 km map was not shrunk.

## Battery heights (prompt 131)

`battery_heights` (4.0 km × 4.0 km sketch map, 2 001 × 2 001 samples,
relief 76 m; 40 418 objects: conifer and mixed wood at 12 m spacing on the
four heights, 66 buildings, three long stone bridges) measured on
25.11.2026, Apple M1 Max, no other game window open.

| What | Command | battery_heights | Budget |
|---|---|---|---|
| Loading and files | `just map-info battery_heights` | 4.43 MB files, 20.0 MB in memory, decode + validate + hash 112.5 ms, objects 40.8 ms | – |
| Grid | `Sim::new` (path-bench "built in") | 0.55 s | – |
| Path search | `cli path-bench --map data/maps/battery_heights --range-m 1400` (200 single orders) | 446 requests (391 found, 55 dropped: targets in the river), 77 500 nodes per request, planning ticks mean 6.2 ms (p99 7.8, max 13.3), all ticks mean 0.62 ms (p99 6.9) | 32 768 nodes per tick |
| Frame rate, high | `just objects-bench battery_heights --markers=supply_w_camp,supply_w_obs_n,battery_w1,marsh_w,supply_n_bridge` (1280 × 720) | densest wood (121 trees in a chunk) near 48.7, middle 45.9, overview 61.7, bare 103.4, village 80.5, camp 84.2, observation point 85.0, gun position in the wood 56.2, marsh 82.3, north bridge 82.7 FPS; near without shadows 77.5, middle 65.1 | 60 FPS |
| Generating | `just gen-sketch battery_heights` | about 4 s (release) | – |

Like every map with large woods the wood views stay under 60 FPS with
shadows on "high" (shadows of the trees); the 4 km map itself is within
the budget, so it was not shrunk (prompt 131, section 2).

## Industrial test map `works_test` (prompt 155)

`works_test` (0.9 km × 0.7 km viewing/test map, 451 × 351 samples, 481 objects
across 27 industrial/urban kinds from `[[factory]]`, `[[train]]`, `[[harbor]]`)
measured on 03.12.2026 (Apple Silicon, release build): `0.12 MB` files, `0.79 MB`
in memory, decode + validate + hash `3.6 ms`, objects `7.6 ms`; tank-farm
artillery bombardment simulation (400 ticks, `works_test_industrial_rules_and_determinism`)
worst tick `0.17 ms` (well inside the 20 ms budget). [open: windowed Godot FPS
benchmark]

## Rubble town (prompt 172)

`rubble_town` (2.4 km × 2.4 km sketch map, 1 201 × 1 201 samples, relief
18.1 m; 5 907 objects including 302 ruined/damaged/intact town houses, 9
bridges, 38 field works, 762 craters) measured on 03.12.2026 (Apple Silicon,
release build).

| What | Command | rubble_town | Budget |
|---|---|---|---|
| Loading and files | `just map-info rubble_town` | 1.39 MB files, 7.21 MB in memory, decode + validate + hash 35.5 ms, objects 18.1 ms | – |
| Grid | `Sim::new` (`path-bench` "built in") | 164.2 ms | – |
| Path search | `just path-bench rubble_town` (200 single orders) | 758 requests (724 found, 0 failed, 34 dropped), 36 663 nodes per request, all planned after 630 ticks (31.5 s); planning ticks mean 5.21 ms (p99 6.52, max 28.66 ms), all ticks mean 0.43 ms | 32 768 nodes per tick |
| Stuck audit | `just stuck-audit --map=rubble_town` | 140 orders, 448 units, 446 arrived (0.7 % stuck on center bridge deck spawn) | – |
| Generating | `just gen-sketch rubble_town` | ~1.4 s (release) | – |

## Island town (prompt 170)

`island_town` (2.8 km × 2.4 km sketch map, 1 401 × 1 201 samples, relief
20.6 m; 4 098 objects including 166 island block houses, rail yard, factories,
gun hill, 7 bridges, 20 field works) measured on 03.12.2026 (Apple Silicon,
release build).

| What | Command | island_town | Budget |
|---|---|---|---|
| Loading and files | `just map-info island_town` | 1.43 MB files, 8.41 MB in memory, decode + validate + hash 39.4 ms, objects 18.3 ms | – |
| Grid | `Sim::new` (`path-bench` "built in") | 131.1 ms | – |
| Path search | `just path-bench island_town` (200 single orders) | 470 requests (470 found, 0 failed, 0 dropped), 29 139 nodes per request, all planned after 352 ticks (17.6 s), 200/200 units moved; planning ticks mean 4.77 ms (p99 6.24, max 9.01 ms), all ticks mean 0.71 ms | 32 768 nodes per tick |
| Stuck audit | `just stuck-audit --map=island_town` | 115 orders, 368 units, 364 arrived (0.9 % stuck, 0 vehicle stalls) | – |
| Generating | `just gen-sketch island_town` | ~1.2 s (release) | – |

## Cliff island (prompt 171)

`cliff_island` (3.2 km × 3.2 km sea map, 1 601 × 1 601 samples, relief 67.6 m;
13 stacked mesas, 18 ramps, 2 828 objects) measured on 03.12.2026 (Apple
Silicon, release build).

| What | Command | cliff_island | Budget |
|---|---|---|---|
| Loading and files | `just map-info cliff_island` | 1.25 MB files, 12.82 MB in memory, decode + validate + hash 54.4 ms, objects 24.2 ms | – |
| Grid | `Sim::new` (`path-bench` "built in") | 123.3 ms | – |
| Path search | `just path-bench cliff_island` (200 single orders) | 232 requests (232 found, 0 failed, 0 dropped), 66 190 nodes per request, all planned after 456 ticks (22.8 s), 200/200 units moved; planning ticks mean 4.39 ms (p99 5.49, max 8.04 ms), all ticks mean 0.80 ms | 32 768 nodes per tick |
| Stuck audit | `just stuck-audit --map=cliff_island` | 95 orders, 304 units, 304 arrived (0.0 % stuck) | – |
| Generating | `just gen-sketch cliff_island` | ~2.0 s (release) | – |

Planning ticks stay well below 10 ms. [open: windowed Godot FPS benchmark]

## Four forts (prompt 169)

`four_forts` (4.0 km × 2.248 km sketch map, 2 001 × 1 125 samples, relief
19.5 m; 8 716 objects including continuous anti-tank dragon's teeth rings on
all four forts, 60 field works, 4 358 craters, 52 puddles) measured on
03.12.2026 (Apple Silicon, release build).

| What | Command | four_forts | Budget |
|---|---|---|---|
| Loading and files | `just map-info four_forts` | 2.12 MB files, 11.26 MB in memory, decode + validate + hash 54.4 ms, objects 23.0 ms | – |
| Grid | `Sim::new` (`path-bench` "built in") | 266.5 ms | – |
| Path search | `just path-bench four_forts` (200 single orders) | 1 031 requests (1 024 found, 0 failed, 7 dropped), 23 807 nodes per request, all planned after 550 ticks (27.5 s); planning ticks mean 4.84 ms (p99 6.28, max 7.97 ms), all ticks mean 0.52 ms | 32 768 nodes per tick |
| Stuck audit | `just stuck-audit --map=four_forts` | 105 orders, 336 units, 336 arrived (0.0 % stuck) | – |
| Generating | `just gen-sketch four_forts` | ~2.3 s (release) | – |

Planning ticks stay well under 10 ms. [open: windowed Godot FPS benchmark]

## Western front (prompt 168)

`western_front` (4.0 km × 2.0 km sketch map, 2 001 × 1 001 samples, relief
22.1 m; 7 281 objects, 88 field works, 12 020 craters, 60 puddles) measured on
03.12.2026 (Apple Silicon, release build).

| What | Command | western_front | Budget |
|---|---|---|---|
| Loading and files | `just map-info western_front` | 2.12 MB files, 10.02 MB in memory, decode + validate + hash 53.0 ms, objects 22.5 ms | – |
| Grid | `Sim::new` (`path-bench` "built in") | 280.6 ms | – |
| Path search | `just path-bench western_front` (200 single orders) | 592 requests (585 found, 0 failed, 7 dropped), 36 958 nodes per request, all planned after 472 ticks (23.6 s), all units idle after 12 659 ticks (633 s); planning ticks mean 5.15 ms (p99 6.11, max 7.41 ms), all ticks mean 0.93 ms | 32 768 nodes per tick |
| Stuck audit | `just stuck-audit --map=western_front` | 105 orders, 336 units, 336 arrived (0.0 % stuck) | – |
| Generating | `just gen-sketch western_front` | ~2.0 s (release) | – |

Planning ticks stay comfortably below the 10 ms budget even with 12 020 shell
craters and 88 trench/wire works. [open: windowed Godot FPS benchmark]

## Model railway valley (prompt 159)

`railway_valley` (1.2 km × 0.8 km sketch map, 601 × 401 samples, relief 152.6 m;
1 648 objects: alpine town, hilltop castle, watermill, five bridges/viaduct, two
mountain rail tunnels) measured on 03.12.2026 (Apple Silicon, release build).

| What | Command | railway_valley | Budget |
|---|---|---|---|
| Loading and files | `just map-info railway_valley` | 0.27 MB files, 1.21 MB in memory, decode + validate + hash 8.9 ms, objects 9.0 ms | – |
| Grid | `Sim::new` (`path-bench` "built in") | 48.4 ms | – |
| Path search | `just path-bench railway_valley` (200 single orders) | 606 requests (599 found, 1 failed, 6 dropped), 9 309 nodes per request, all planned after 103 ticks (5.2 s), all units idle after 6 948 ticks (347 s); planning ticks mean 4.85 ms (p99 7.86, max 8.22 ms), all ticks mean 0.66 ms | 32 768 nodes per tick |
| Stuck audit | `just stuck-audit --map=railway_valley` | 80 orders, 256 units, 256 arrived (0.0 % stuck) | – |
| Generating | `just gen-sketch railway_valley` | <0.5 s (release) | – |

Compact footprint (0.27 MB, 1 648 objects). [open: windowed Godot FPS benchmark
and multi-zoom camera check under the viaduct and tunnels]

## Skerry fjord (prompt 154)

`skerry_fjord` (2.4 km × 2.4 km sketch map, 1 201 × 1 201 samples, relief
150.4 m; 13 142 objects: conifer stands at 14.5 m spacing, 42 bridge segments
across six long stone bridges, castle ruin, forts, harbors, skerries) measured
on 03.12.2026 (Apple Silicon, release build).

| What | Command | skerry_fjord | Budget |
|---|---|---|---|
| Loading and files | `just map-info skerry_fjord` | 1.55 MB files, 7.21 MB in memory, decode + validate + hash 37.9 ms, objects 20.0 ms | – |
| Grid | `Sim::new` (`path-bench` "built in") | 106.2 ms | – |
| Path search | `just path-bench skerry_fjord` (200 single orders) | 630 requests (all found, 0 failed), 29 265 nodes per request, all planned after 272 ticks (13.6 s), all 200 units idle after 13 421 ticks (671 s); planning ticks mean 4.43 ms (p99 5.49, max 6.86 ms), all ticks mean 0.78 ms | 32 768 nodes per tick |
| Stuck audit | `just stuck-audit --map=skerry_fjord` | 100 orders, 320 units, 318 arrived (1.0 % orders, 0 vehicle stalls) | – |
| Generating | `just gen-sketch skerry_fjord` | ~1.5 s (release) | – |

31.2 % deep water + 2.7 % shallow water; opening conifer spacing from 8.5 m to
14.5 m reduced object count from 39 008 to 13 142 while keeping wooded fjord
flanks intact. [open: windowed Godot FPS benchmark `objects-bench` on
`skerry_fjord`]

## River spit (prompt 153)

`river_spit` (2.0 km × 2.0 km sketch map, 1 001 × 1 001 samples, relief 15.7 m;
3 826 objects: 171 NE-half / ~340 total buildings, ~1 930 trees, four bridges,
dry-stone wall rings, hedges and fences) measured on 03.12.2026 (Apple Silicon,
release build).

| What | Command | river_spit | Budget |
|---|---|---|---|
| Loading and files | `just map-info river_spit` | 0.99 MB files, 5.01 MB in memory, decode + validate + hash 26.3 ms, objects 15.6 ms | – |
| Grid | `Sim::new` (`path-bench` "built in") | 68.5 ms | – |
| Path search | `just path-bench river_spit` (200 single orders) | 504 requests (all found, 0 failed), 17 417 nodes per request, all planned after 264 ticks (13.2 s), all 200 units idle after 8 981 ticks (449 s); planning ticks mean 4.53 ms (p99 5.97, max 7.07 ms), all ticks mean 0.65 ms | 32 768 nodes per tick |
| Stuck audit | `just stuck-audit --map=river_spit` | 95 orders, 304 units, 303 arrived (1.1 % orders, 0 vehicle stalls) | – |
| Generating | `just gen-sketch river_spit` | ~1 s (release) | – |

Object count (3 826) and memory/load footprint match `omega_bend` (3 916 objects,
0.95 MB, 24 ms decode, 64 ms grid) closely. [open: windowed Godot FPS benchmark
`objects-bench` on `river_spit` to be recorded when run with display]

## Omega bend (prompt 130)

`omega_bend` (2.0 km × 2.0 km sketch map, 1 001 × 1 001 samples, relief
10 m; 3 916 objects: woods at 9 m spacing, scattered trees, 34 buildings,
four long stone bridges of five arches) measured on 24.11.2026, Apple M1
Max, no other game window open.

| What | Command | omega_bend | Budget |
|---|---|---|---|
| Loading and files | `just map-info omega_bend` | 0.95 MB files, 5.0 MB in memory, decode + validate + hash 24 ms, objects 14 ms | – |
| Grid | `Sim::new` (path-bench "built in") | 0.07 s | – |
| Path search | `cli path-bench --map data/maps/omega_bend --range-m 1100` (200 single orders) | 574 requests (all found), 14 600 nodes per request, planning ticks mean 4.7 ms (p99 6.0, max 6.9), all ticks mean 0.31 ms (p99 1.5); one rifle squad still waits at the end of 24 000 ticks at the east end of the west loop bridge, beside an idle squad that parked on the 8 m ramp [open: idle units do not make way on single-lane bridges] | 32 768 nodes per tick |
| Frame rate, high | `just objects-bench omega_bend --markers=supply_village,supply_pond,height_w_woodstrip,supply_w_bridgehead,supply_station` (1280 × 720) | densest wood (197 trees in a chunk, the east wood strip) near 33.8, middle 48.7, overview 87.1, bare 102.9, village 75.5, peninsula village 83.4, pond 75.6, wood strip edge 50.2, bridgehead 85.8, station 81.0 FPS; near without shadows 66.7, middle 64.2 | 60 FPS |
| Frame rate, medium | the same `--quality=medium` | near 70.1, middle 82.0, overview 135.3, village 112.2, peninsula village 116.7, pond 113.3, wood strip edge 80.4, bridgehead 121.0, station 116.2 FPS | 60 FPS |
| Generating | `just gen-sketch omega_bend` | about 1 s (release) | – |

The woods first had the default spacing of 6.5 m (383 trees in the densest
chunk): near 21.5, middle 35.8 FPS on "high"; at 9 m they are open stands
and the views gain 50 % (still under 60 FPS over the wood strips, the
shadows, as on the other sketch maps [open]); medium stays above 70
everywhere.

## Pit hill (prompt 129)

`pit_hill` (2.0 km × 2.0 km sketch map, 1 001 × 1 001 samples, relief
115 m; 3 482 objects: small woods, conifers and crags on the mountains,
boulder rows and debris, a mining village, two hamlets, stations)
measured on 24.11.2026, Apple M1 Max, no other game window open.

| What | Command | pit_hill | Budget |
|---|---|---|---|
| Loading and files | `just map-info pit_hill` | 0.92 MB files, 5.0 MB in memory, decode + validate + hash 40 ms, objects 16 ms | – |
| Grid | `Sim::new` (path-bench "built in") | 0.07 s | – |
| Path search | `cli path-bench --map data/maps/pit_hill --range-m 1100` (200 single orders) | 262 requests (all found), 36 500 nodes per request (round the hill and the ridges), planning ticks mean 4.4 ms (p99 5.4, max 5.6), all ticks mean 0.41 ms (p99 4.2) | 32 768 nodes per tick |
| Frame rate, high | `just objects-bench pit_hill --markers=height_n_rim,supply_kuppe,height_n_ridge_rim,height_n_foot,supply_n_peninsula` (1280 × 720) | densest wood (154 trees in a chunk) near 71.3, middle 58.9, overview 95.4, bare 104.6, village 83.1, top rim 85.8, mining village 77.2, ridge rim 88.6, mountain foot 72.4, peninsula 69.7 FPS; middle without shadows 66.7 | 60 FPS |
| Frame rate, medium | the same `--quality=medium` | near 109.2, middle 93.4, overview 147.7, village 114.4, top rim 122.4, mining village 111.5, ridge rim 123.2, mountain foot 108.8, peninsula 105.6 FPS | 60 FPS |
| Generating | `just gen-sketch pit_hill` | about 1 s (release) | – |

Only the middle view over the densest wood stays just under 60 FPS on
"high" (58.9, the shadows; as on the other sketch maps [open]); medium
stays above 90 everywhere.

## Kessel lake (prompt 128)

`kessel_lake` (2.0 km × 2.0 km sketch map, 1 001 × 1 001 samples, relief
128 m; 7 640 objects: woods, the crags on the rock ring, boulders,
two villages) measured on 24.11.2026, Apple M1 Max, no other game window
open.

| What | Command | kessel_lake | Budget |
|---|---|---|---|
| Loading and files | `just map-info kessel_lake` | 1.11 MB files, 5.0 MB in memory, decode + validate + hash 26 ms, objects 15 ms | – |
| Grid | `Sim::new` (path-bench "built in") | 0.07 s | – |
| Path search | `cli path-bench --map data/maps/kessel_lake --range-m 1100` (200 single orders) | 269 requests (all found), 32 400 nodes per request (round the ring and the lakes), planning ticks mean 4.4 ms (p99 5.5, max 5.7), all ticks mean 0.38 ms (p99 4.2) | 32 768 nodes per tick |
| Frame rate, high | `just objects-bench kessel_lake --markers=height_n_rim,supply_kessel,ford_n_islet,height_n_foot` (1280 × 720) | densest wood (341 trees in a chunk, the wood by the lake way) near 25.2, middle 39.0, overview 83.7, bare 101.9, village 81.4, ring top 79.7, hamlet 81.3, islet 62.8, mountain foot 47.2 FPS; without shadows near 79.0, middle 55.9 | 60 FPS |
| Frame rate, medium | the same `--quality=medium` | near 62.8, middle 67.9, overview 120, village 113.8, ring top 113.7, hamlet 113.9, islet 95.5, mountain foot 75.9 FPS | 60 FPS |
| Generating | `just gen-sketch kessel_lake` | about 1 s (release) | – |

As on the other sketch maps the shadows of the dense stands keep the wood
views (and the conifers at the mountain foot) under 60 FPS on "high"
[open, as `archipelago`]; medium stays above 60 everywhere.

## Mesa desert (prompt 126)

`mesa_desert` (2.4 km × 2.4 km sketch map, 1 201 × 1 201 samples, relief
50 m; 1 854 objects: boulders, scrub, four farmsteads) measured on
24.11.2026, Apple M1 Max, no other game window open.

| What | Command | mesa_desert | Budget |
|---|---|---|---|
| Loading and files | `just map-info mesa_desert` | 1.27 MB files, 7.2 MB in memory, decode + validate + hash 35 ms, objects 19 ms | – |
| Grid | `Sim::new` (path-bench "built in") | 0.10 s | – |
| Path search between the mesas | `cli path-bench --map data/maps/mesa_desert --range-m 1100` (200 single orders) | 210 requests (all found), 46 600 nodes per request (routes around the mesas and up the ramps), planning ticks mean 4.4 ms (p99 5.4, max 5.7), all ticks mean 0.34 ms (p99 4.1) | 32 768 nodes per tick |
| Frame rate, high | `just objects-bench mesa_desert --markers=battery_n1,supply_center,ramp_north_2` (1280 × 720) | near 101.6, middle 97.9, overview 120, bare 120, gun position at the rim 101.1, centre 98.0, ramp 104.6 FPS | 60 FPS |
| Generating | `just gen-sketch mesa_desert` | about 1 s (release) | – |

No wood: the map stays far above 60 FPS on "high", so "medium" was not
measured.

## River fork front (prompt 125)

`river_fork_front` (3.6 km × 2.0 km sketch map, 1 801 × 1 001 samples;
17 782 objects; prepared ground: 3 669 craters, 11 fire trench lines
(16 km), 15 communication trenches (1.9 km), 12 km of wire, 50 MG nests,
148 dugouts) measured on 24.11.2026, Apple M1 Max, no other game window
open.

| What | Command | river_fork_front | Budget |
|---|---|---|---|
| Loading and files | `just map-info river_fork_front` | 2.49 MB files, 9.0 MB in memory, decode + validate 62.8 ms, objects 22.0 ms | – |
| Prepared ground and grid | `Sim::new` (path-bench "built in") | 0.25 s | – |
| Path search in the crater field | `cli path-bench --map data/maps/river_fork_front --range-m 900` (200 single orders) | 438 requests (404 found, 2 failed and 32 dropped: targets in the rivers), 28 000 nodes per request, planning ticks mean 6.9 ms (p99 8.2, max 10.4), all ticks mean 0.55 ms (p99 6.6) | 32 768 nodes per tick |
| Frame rate, high | `just objects-bench river_fork_front --markers=front_n,battery_n1,supply_fork` (1280 × 720) | densest wood (392 trees in a chunk, the wood in the north-east) near 35.1, middle 39.0, overview 67.0, bare 116.3, village 77.0, north front 76.5, gun position at the wood 38.8, fork 77.2 FPS; without shadows near 69.8, middle 62.5 | 60 FPS |
| Frame rate, medium | the same `--quality=medium` | near 70.1, middle 69.8, overview 109.7, village 113.8, north front 115.7, gun position at the wood 75.0, fork 112.2 FPS | 60 FPS |
| Generating | `just gen-sketch river_fork_front` | about 4 s (release) | – |

The wood views stay under 60 FPS on "high" (shadows of dense stands, as
on every wooded sketch map) [open].

## Trench line (prompt 124)

> Measured on the first layout of the map (two straight trench lines). The
> second layout (ring, diagonal brook, jagged trenches; docs/MAPS.md) is not
> measured again yet.

`trench_line` (2.4 km × 2.0 km sketch map, 1 201 × 1 001 samples;
12 243 objects; prepared ground: 5 692 craters, 2 290 fire trench, 550
communication trench and 2 530 wire pieces, 26 MG nests, 78 dugouts)
measured on 23.11.2026, Apple M1 Max, no other game window open.

| What | Command | trench_line | Budget |
|---|---|---|---|
| Prepared ground | `Sim::new` (path-bench "built in") | 0.16 s with craters, digs and wire; 0.13 s without the works. Before batching the wire (every piece refreshed its cells over every other obstacle) 1.0 s | – |
| Path search | `cli path-bench --map data/maps/trench_line --range-m 900` (200 single orders) | 2 832 requests (vehicles flatten wire, routes through it plan again), planning ticks mean 4.9 ms (p99 5.6), all ticks mean 1.0 ms (p99 5.3); without the wire 380 requests, 0.45 ms; `river_fork` (±750 m) for comparison 281 requests, planning 4.1 ms. Crushing wire tested the box of each piece first (it measured the distance to all 2 500 pieces for every moving vehicle every tick: mean 5.0 ms before) | 32 768 nodes per tick |
| Frame rate, high | `just objects-bench trench_line --markers=front_n,battery_n1,supply_n_trench` (1280 × 720) | densest wood (a rear corner) near 26.8, middle 39.1, overview 82.5, bare 114.7, middle house 78.8, front trench 83.5, trench supply point 76.4 FPS | 60 FPS |
| Frame rate, medium | the same `--quality=medium` | near 62.9, middle 70.9, overview 120, middle house 115.6, front trench 119.6, trench supply point 110.6 FPS | 60 FPS |

`works_view.gd` rebuilt every work and searched the joints between all
pairs of trench pieces every 0.25 s; with thousands of map works that
cost frames of 90 ms. Its joints now go through a half-meter grid of
piece ends, and it skips the rebuild while `SimHost.field_works_signature`
stays the same (worst frame 90 → 13 ms over the trenches). The wood views
stay under 60 FPS on "high" (shadows of the dense stand, as on every
wooded sketch map) [open].

## Boats (prompt 119)

Path grid and searches with a boat type in the match (`dune_coast`,
4.6 × 3.2 km, Apple M1 Max, release, three runs each): building the grid
for a rifle squad alone takes 109–112 ms, with an LCVP as well 222–227 ms
(the water levels over 3.7 million samples and a second profile; only in
matches with boats). A boat path of 4.3 km along the whole coast (121
waypoints) takes 0.43–0.44 ms, under the budget of one tick. The landing
mission (`beach_landing`) plays headless like the other missions.

## Bocage front (prompt 248)

The demo battle `bocage_front/assault` (308 units: 56 German and 50 Soviet
tanks, 54 and 52 guns, about 650 soldiers in squads plus the gun crews;
docs/MISSIONS.md "Battles") measured on 01.12.2026 on the **Mac mini (M1)**
of the session, far slower than the reference machine (M1 Max): so beside
the comparable battle `valley_fields/all_units` (460 units, fields and a
town) on the same machine, one run after the other. Nothing was thinned.

| What | Command | bocage_front/assault | valley_fields/all_units |
|---|---|---|---|
| Tick, the first 3 minutes (seed 42, release) | `BATTLE=… SECONDS=180 cargo test --release -p ai --test battles battle_tick -- --ignored --nocapture` | sim step mean 2.80 ms, median 3.80, p99 6.64, max 10.20; per 30 s 1.5 / 2.5 / 2.9 / 3.3 / 3.5 / 3.2 ms; AI (passive) 0.04 ms (two runs, the same end hash) | 4.58 ms, median 4.23, p99 8.56, max 30.62; per 30 s 2.1 / 3.7 / 4.2 / 4.6 / 6.2 / 6.7 ms; AI 0.05 ms |
| Frame rate, high, the battle's first minute | `just battle <battle> --perf-bench --perf-quick --perf-dof=off` (1280 × 720) | standing 40 / 150 / 600 m: 23.4 / 20.1 / 17.4 FPS (347 / 1 175 / 3 587 draw calls) | 21.4 / 23.1 / 19.9 FPS (490 / 1 057 / 4 385) |

The tick stays within the budgets (mean ≤ 5 ms, p99 ≤ 10 ms; the max
of 10.2 ms within 20 ms) even on the slower machine, in every 30 s window,
and lies below the comparable battle throughout (whose windows reach
6.7 ms when its waves reach the town). The frame rate lies within 2–3 FPS
of the comparable battle: better close up, worse at 150 and 600 m, where
more of the front's effects are in the picture.

**Pictures on this machine:** the trailer shots in the fighting
(`bocage_front_barrage`, `_advance`, `_wire`, `_counter`) wrote black
frames on quality high (Godot: "timeout waiting for fence", Metal), the
known problem of `battle_river_salvo`; on quality medium they render, the
shots after a minute of fighting (`_wire` at 70 s, `_counter` at 105 s)
only on low (on medium they hung).
An orphaned Godot of an earlier session (a sky shot of prompt 246, hanging
for 3.5 hours) was stopped during the measurements; the frame rates above
were taken after that.

### Breakthrough and air superiority (prompt 249)

The battle since prompt 249: 413 units (161 German tanks with the 100 of
the breakthrough, 50 Soviet; 54 and 52 guns; 336 and 310 soldiers), five
bomber formations and four to six recon aircraft in the air, eight minutes
long (docs/MISSIONS.md "Battles"). Measured on 01.12.2026 on the same
**Mac mini (M1)**, one run after the other; relative to 248 and to
`valley_fields/all_units` on this machine. Nothing was thinned.

| What | Command | bocage_front/assault (249) | 248 | valley_fields/all_units |
|---|---|---|---|---|
| Tick, the first 3 minutes (seed 42, release) | `BATTLE=… SECONDS=180 cargo test --release -p ai --test battles battle_tick -- --ignored --nocapture` | sim step mean 3.32 ms, median 3.96, p99 6.42, max 10.47; per 30 s 1.7 / 2.9 / 3.5 / 3.9 / 4.1 / 3.9 ms | 2.80 ms, p99 6.64, max 10.20 | 4.58 ms, median 4.24, p99 8.57, max 30.57; per 30 s 2.1 / 3.7 / 4.2 / 4.6 / 6.2 / 6.7 ms |
| Tick, the whole battle (8 minutes) | `SECONDS=480` | mean 3.93 ms, median 4.06, p99 8.32, max 11.21 (two runs, the same end hash); per 30 s: bombing (120–150 s) 4.1, breakthrough (180–270 s) 3.8–4.0, flank attack 4.5 / 5.5 / 6.4 / 5.7 ms (270–390 s), then down to 2.1 ms; AI 0.05 ms | – | – |
| Frame rate, high, the battle's first minute | `just battle <battle> --perf-bench --perf-quick --perf-dof=off` (1280 × 720) | standing 40 / 150 / 600 m: 23.4 / 20.4 / 16.9 FPS (348 / 1 211 / 3 779 draw calls) | 23.4 / 20.1 / 17.4 FPS | 26.5 / 22.4 / 19.9 FPS (489 / 1 059 / 4 390) |
| Frame rate, low, at 240 s (the breakthrough; bocage over the corridor's exit) | `… --perf-at=240 --perf-focus=180,410 --quality=low` (valley: `--perf-at=240`, over its army) | 22.2 / 22.8 / 17.3 FPS, p99 92–126 ms (659 / 1 117 / 2 694 draw calls; two runs, ±0.2 FPS) | – | 29.5 / 29.1 / 24.8 FPS, p99 64–71 ms (382 / 525 / 3 249; a second run 30.7 / 30.3 / 25.3) |

The tick stays within the budgets over the whole battle (mean ≤ 5 ms, p99
≤ 10 ms, max within 20 ms); the 30 s windows of the flank attack reach
5.5–6.4 ms, like those of `valley_fields/all_units` when its waves reach
the town (6.2–6.7 ms). The first minute renders as in 248 (the 100 tanks
stand outside the standing views); during the breakthrough the frame rate
on low lies 25–30 % below the comparable battle at the same game time, with
p99 spikes of 90–130 ms (the scripts take about as long in both: the
difference is in rendering). A frame rate on high at 240 s could not be
measured: the run-up timed out waiting for the GPU.

**Pictures on this machine:** the trailer shots of the battle after a
minute run on quality low and at 1280 × 720 (`size` of the shot); at
1920 × 1080 a shot from 111 s (53 s of recording) and later ones timed out
waiting for the GPU after about 20 s ("timeout waiting for fence", black
frames, then a hang), and a run-up beyond about 280 s with a close camera
over the Soviet rear hung even at 960 × 540, so the flank attack is shown
at 270–278 s. `just bocage-front-shots` lists the shots that worked.

## Weak graphics cards

A first start without a settings file on a weak graphics card (built into
the processor and not an Apple Pro, Max or Ultra chip: `Settings.weak_gpu`
in `menu/settings.gd`) begins with quality low and render scale 50 %
(upscaler FSR 1) instead of high and 100 %. The player changes both in the
settings; self-tests, benchmarks and picture tools keep the plain defaults
on every machine.

Why, frame rate: on the Mac mini (M1) the simulation and the scripts take
about 5 ms of a frame, the rest is the graphics card.
`just battle bocage_front/assault --perf-bench --perf-quick --perf-dof=off`
(the battle's first minute, 1280 × 720, standing 40 / 150 / 600 m,
01.12.2026, one run each; the render scale by a settings file):

| Quality, render scale | FPS |
|---|---|
| high, 100 % (the table above) | 23.4 / 20.4 / 16.9 |
| low, 100 % | 35.4 / 35.1 / 29.1 |
| medium, 67 %, FSR 1 | 35.1 / 30.7 / 25.8 |
| medium, 50 %, FSR 1 | 40.3 / 33.4 / 28.2 |
| medium, 50 %, bilinear | 46.1 / 36.8 / 27.3 |
| low, 50 %, bilinear | 53.3 / 49.8 / 37.6 |

Why low and not medium, the frozen picture: on medium and high the picture
of a big battle can freeze for good on this machine. Godot then prints
"timeout waiting for fence" (Metal) once a second: no command buffer
completes any more, every frame waits two seconds, and only ending the
game helps. Reproduced with `… --perf-bench --perf-quick --perf-dof=off
--perf-at=40` at render scale 50 % (01.12.2026): the freeze begins when
the camera goes to 600 m, about 55 s into the battle, the time a played
match on medium froze too.

| Quality | Runs that froze |
|---|---|
| medium | 3 of 10 |
| medium without the land around the map (`surround`) | 1 of 9 |
| low | 0 of 10 |

A played battle on low ran its eight minutes without it. Open: the cause
(not in the system log; the driver has no switch for it) and which
setting of medium triggers it; the freezes of the trailer shots above are
the same message.

## Stuck audit (prompt 173)

`just stuck-audit` (`cli stuck-audit`, rules in
[ARCHITECTURE.md](ARCHITECTURE.md#movement-and-separation), settings in
`data/stuck_audit.toml`): five groups drive every route of every map (starts,
supply points, the eight longest bridges both ways); a unit is stuck when it
follows a route and moves less than 1 m in 10 s, or stops more than its width
plus 8 m short of its planned end. 26 maps, 1810 group orders, 5792 units,
about 60 s on 4 threads (Apple M1 Max). Before = the same audit against the
movement of prompt 166 (commit `8aec865`).

| Map | Orders | Stuck units (orders) before | After |
|---|---|---|---|
| ambush_meadow | 10 | 0 (0.0%) | 0 (0.0%) |
| city_blocks | 10 | 0 (0.0%) | 0 (0.0%) |
| city_large | 60 | 19 (20.0%) | 0 (0.0%) |
| desert_lagoon | 100 | 6 (6.0%) | 0 (0.0%) |
| desert_village | 35 | 0 (0.0%) | 0 (0.0%) |
| farms | 45 | 6 (6.7%) | 0 (0.0%) |
| harbor_city | 55 | 14 (12.7%) | 0 (0.0%) |
| island_chain | 65 | 19 (16.9%) | 0 (0.0%) |
| mountain_pass | 70 | 10 (10.0%) | 0 (0.0%) |
| river_city | 140 | 27 (10.7%) | 0 (0.0%) |
| river_fields | 75 | 11 (9.3%) | 0 (0.0%) |
| river_fields_winter | 75 | 10 (9.3%) | 0 (0.0%) |
| river_fork | 125 | 11 (4.0%) | 0 (0.0%) |
| river_land | 75 | 17 (14.7%) | 0 (0.0%) |
| river_town | 140 | 28 (13.6%) | 0 (0.0%) |
| river_valley | 90 | 22 (13.3%) | 0 (0.0%) |
| rock_hills | 50 | 13 (14.0%) | 0 (0.0%) |
| skirmish | 55 | 11 (14.5%) | 0 (0.0%) |
| tall_grass_test | 45 | 6 (8.9%) | 0 (0.0%) |
| test_large | 100 | 5 (4.0%) | 0 (0.0%) |
| test_small | 45 | 10 (17.8%) | 0 (0.0%) |
| town_small | 25 | 3 (8.0%) | 0 (0.0%) |
| twin_meadow | 65 | 8 (9.2%) | 0 (0.0%) |
| valley_fields | 140 | 29 (12.1%) | 0 (0.0%) |
| winter_town | 80 | 11 (8.8%) | 0 (0.0%) |
| winter_village | 35 | 1 (2.9%) | 0 (0.0%) |

Causes before (298 cases, 63 of them 30 s or longer): another unit in the
way 228 (groups converging on a target or meeting at a bridge: units crept
forward by millimeters, pushed back almost as far as they drove, so the 2 s
stall rule never fired; squads pushed each other sideways off the deck's
line), stopping short at a bridgehead 35 (pushed beside a deck, then onto the
steep bank below it: no search could start there), stalls at a bridgehead 13,
water and banks 10, a vehicle sliding along an obstacle by millimeters
(never "blocked", never re-planned). After the fixes of prompt 173 no
stuck order on any map; the "stuck" events of the simulation stayed at 0 in
the route runs and in five AI games (one 11 s stall of an AI Panzer IV on a
slope at twin_meadow's minefield remains, below the 20 s limit). Units lost
or immobilized by twin_meadow's minefield (7) are counted apart.

Also measured with the stall at 2 m in 10 s (the first setting): 15
infantry orders on island_chain and desert_lagoon "stalled" on the steepest
passable slopes, crawling at about 0.15 m/s: slow, not stuck, so the audit
uses 1 m.

`just path-bench` (200 units on `test_large`, Apple M1 Max), before → after
prompt 173: single orders 288 → 284 requests, planning ticks mean 4.6 → 4.6
ms, all ticks 0.46 → 0.46 ms; groups of 8 163 → 161 requests, 4.7 → 4.7 ms,
0.42 → 0.42 ms. `just bench` (one run): sim step mean 2.86 → 3.11 ms, p99
6.3 → 6.1 ms, max 8.8 → 8.4 ms, movement 0.43 → 0.45 ms (the remaining route
length is cached per waypoint; summing it every tick had doubled the
movement phase); the rest is path search: the hard AIs' units move
differently (2152 → 2151 requests, 58 → 77 million expansions). Within the
budgets.

### Driving together (prompt 187)

`just stuck-audit --march` drives the same routes with an attack-move
formation order (`FormationMove`, `Engage::All`, the AI's order) instead of
`MoveTo`, so groups drive together ([ARCHITECTURE.md](ARCHITECTURE.md#movement-and-separation)).
Before = the same code with `[march] enabled = 0` and without the change to
fire-team bounds at bridges.

| Audit | Arrived units | Stuck orders | Gave up | Stalls of 30 s or more |
|---|---|---|---|---|
| `--march`, before | 4225 of 5792 | 1560 (36.1 %) | 311 (squads) | 1 |
| `--march`, after | 4218 of 5792 | 1566 (36.2 %) | 25 (22 squads, 3 Panzer IV) | 16 (squads) |
| plain (`MoveTo`), after | 5783 of 5792 | 2 (0.1 %) | 2 | 0 |

Most "stuck" orders with `--march` are short halts of attack-moving squads
that bound by fire teams (prompt 047) even without contact; the audit counts
those halts as stalls, the simulation does not (`speed_pct == 0`). The give-ups
were squads that halted on bridge decks; they no longer bound there. A first
version of driving together let the front wait for the rear; waiting units
stood on decks and in lanes, and vehicles and squads behind them gave up (81
on island_chain alone). The long stalls left are squads on slopes and in
traffic at bridges. The two plain-move cases (a squad at river_fields, a
towing truck at twin_meadow) are no march orders.

`just ai-tournament --matrix`: win shares unchanged in every pairing (hard
vs normal 47/52 %, hard vs easy 50/50 %, normal vs easy 52/47 %, easy vs
passive 65 % with 14 timeouts), game hashes changed, mean times 56 → 54 s
and 40 → 39 s in two pairings. `just bench`: sim step mean 2.98 → 2.87 ms
(p99 5.9 → 6.3 ms, noise of one run), `just path-bench` unchanged (284
requests, 4.47 → 4.48 ms per planning tick).

## AI think time (prompt 178)

`just ai-tournament --matrix` (Apple M1 Max): AI think per tick about
9–13 µs mean before and after prompt 178 (house search over the map's
enterable buildings only for waiting defenders that see an enemy).

## Tunnels (prompt 148)

Maps without tunnels skip all tunnel allocations (`PathGrid::tunnel` and
`tunnel_cells` stay empty, `tunnel_tier == 0`) and fast-path out of tunnel
vision, traffic and blast checks:

- `test_large` (no tunnels, 504 units / 2250 soldiers, 400 ticks, Apple M1 Max
  release): setup `375 ms`, sim step mean `3.541 ms`, vision mean `0.360 ms`,
  paths mean `2.116 ms` — Golden Hashes (`determinism.rs`, `economy.rs`)
  unchanged bit for bit.
- `tunnel_test` (`800 × 600 m`, 2 tunnels: central road + southern rail):
  `cli map-check` (loads map, builds both full and surface-only `PathGrid`s,
  runs path and start checks) completes in `67 ms` (release); `cli ai-tournament
  --map tunnel_test --games 2` finishes in `0.3 s` (`1 µs/tick` AI mean, `211 s`
  mean match time, 0 timeouts).

## Decisions

| Question | Decision | Why |
|---|---|---|
| Target scenario | 504 units (250 tanks, 250 squads with 2250 soldiers) | A big battle for this game; the AI leads every role as one group. 1004 units are measured too (scaling) without a budget. |
| Path components after changes | Local flood fill around the changed cells, splits by interleaved flood fills, full labeling only for merges | Labels are compared for equality only and not hashed: the same partition is enough (randomized test against the full labeling). |
| Unit grid | 64 m uniform grid, rebuilt before combat and before projectile flight, not state | Counting sort of 500 units costs microseconds; every query keeps the exact test of the old loop; candidates in index order where the order matters. |
| Path and vision budgets | Unchanged (rule constants) | Changing them changes behavior and the golden hash; only the work per node may get faster. |
| Vehicle models | Static parts merged per unit type (hull, turret and gun, one surface per material), automatic LODs | 30–50 parts per tank were 30–50 draw calls per pass and overflowed the shader instance-uniform buffer with 250 tanks. Only the turret and the gun (recoil, raised barrels: prompt 077) move. |
| Infantry far away | Squad culling and throttling in GDScript, no vertex animation textures yet | Removes most of the script and skeleton work without a baking pipeline. |
| CI | Ubuntu job `bench`, `continue-on-error`, table in the job summary | Shared runners are too noisy for hard limits. |

## Open

- **Path search** is now the largest part of a tick (about 3.6 ms whenever
  its budget is used up). Without changing the order of expansions (part
  of the rules) the remaining levers are memory layout (cost and deck
  arrays in one cache line, a smaller node record) or, as a rule change
  with a new golden hash, hierarchical search for long requests.
- **Vision** updates are budgeted; they could be cheaper with coarser
  rays for far cells (a rule change).
- **Far soldiers** show their rest pose; vertex animation textures would
  let them walk (INFANTRY.md).
- **Map objects** at 600 m: about 1 000 draw calls come from tree chunks
  (far meshes per 128 m chunk and variant, prompt 013); merging far trees
  into larger chunks would cut them for weaker GPUs.
- **Measurements** were taken while other sessions kept the machine busy
  (load 60–100 on 10 cores). Simulation numbers are the minimum of three
  runs and stable; frame rates vary by ±15 % between runs of the same
  build. Weaker GPUs and Windows/Linux have not been measured.
- **Godot's process-time monitor** (`TIME_PROCESS`) reported more time
  than whole frames took and is not used; the bench measures the systems
  itself.
- **Twelve players on 6 km maps** (prompt 143): the path search runs at its
  budget in every tick and many requests wait (a rule change would help:
  hierarchical search or a larger budget); blowing the last bridge that
  joins two halves of a map costs up to 93 ms in one tick on
  `test_huge_city` (32 ms on `river_city`); the frame rate of 6 km maps is
  measured only on the M1 mini (relative to `test_large`), not on the M1
  Max; `bench-view` had no fight in its "battle" views on `test_large`
  (the armies only advanced within 150 s).
