# Maps

The map is simulation data. Heights and terrain types decide speed and line of
sight (prompt 018, `data/vision.toml`), and craters change them during a match
(prompt 021, [Craters](#craters)), so they live in `crates/sim`,
deterministic and integer-only. Godot only reads them for drawing.

## Format

One folder per map under `data/maps/<name>/`:

```
data/maps/test_small/
  map.toml      name, grid, height encoding, start positions, markers
  height.png    16-bit grayscale, one pixel per sample
  terrain.png   8-bit grayscale or 8-bit indexed, value = terrain id
  objects.csv   optional: trees, buildings, hedges, walls, props (see "Objects")
```

`map.toml`:

```toml
name = "test_small"
generator = "cli gen-map --name test_small --size-m 500 --seed 7"   # informational
tags = ["mission", "learning"]  # purpose of the map (prompt 247, "Map tags" below)
cell_size_mm = 2000          # distance between samples
samples = [251, 251]         # [x, y] = width and height of both PNGs
height_base_mm = -6000       # height of PNG value 0
height_step_mm = 1           # millimeters per PNG step
biome = "forest"             # forest | desert | winter | mediterranean; presentation only (optional)
water_flow_deg = 180         # direction rivers flow towards (0 = north); presentation only (optional)
weather = "rain"             # default weather of matches (optional, prompt 040): clear | overcast | rain | snow | fog
daytime = "night"            # default time of day (optional): morning | day | evening | night

[[start]]                    # start positions per player: the scenario's units stand here
player = 0
team = 0                     # optional (prompt 037): the lobby's suggestion; not in the hash
position_m = [0, 60]

[[marker]]                   # named points for tools and tests
name = "hill_top"
position_m = [-104, -142]
```

Markers whose name starts with `supply` are **supply points** (prompt 023,
[GAME_DESIGN.md](GAME_DESIGN.md#resources-provisional)): units standing there
take them and they pay resources to the holder. `cli gen-map` writes three:
`supply_village`, `supply_hill` and `supply_ford` at the village square, the
landmark hill and the ford; the map editor keeps them but cannot place them
yet.

Teams (prompt 037, [TEAMS.md](TEAMS.md)): a map takes as many players as it
has starts; `team` suggests the teams for the lobby. `cli gen-map --players
4|6` (`just gen-map NAME SIZE SEED --players 4`) writes starts for two teams
on the start meadow and more supply points there (`supply_meadow_*`).
`twin_meadow` (1 km, 4 starts) is the 2-against-2 map, `test_large` has 6
starts; `test_small` keeps its two.

Since prompt 028 the scenario places every player's units at that player's
`[[start]]`: all groups of the player move by the offset between the start and
the center of the player's first group (`sim::scenario`, layout unchanged).
Maps without a start for a player keep the scenario's positions; the test maps
have their starts at the demo's centers.

### Map tags (prompt 247)

`tags` in `map.toml` names the purpose of a map, one or more of:

| Tag | Purpose | Checks beyond those of every map |
|---|---|---|
| `multiplayer` | players against each other; must be balanced | symmetry test (mirror or point symmetry) or a drive-time balance, and an AI tournament with a west/east (or north/south) evaluation |
| `mission` | may be one-sided; belongs to a mission script (`missions/` of the map or `data/battles/<map>/`) | the script's own tests (`docs/MISSIONS.md`) |
| `demo` | pictures, trailers, frame rate measurements | none |
| `learning` | small and clear with plain ways, for learning (the tutorials) | none |
| `test` | developers only: viewing and test maps | none; hidden in the lobby |

Several tags are allowed (`["multiplayer", "demo"]`), each once, written in
the order of the table. **Every map** needs `just map-check`, `just
map-reach`, `just stuck-audit` and a frame rate measurement, whatever its
tags; balance tests and the AI tournament are required only for
`multiplayer` (optional for the others).

- **Metadata only.** `sim::MapTag`, `Map::tags`: no rule reads them; they are
  no part of the map hash or the state hash (the golden hashes stay).
  `Map::load` refuses an unknown tag, an empty list and a tag named twice. A
  `map.toml` without `tags` loads with the default `["multiplayer"]` (older
  maps of players stay in the lobby), but `just map-check` and the editor's
  check report it as an error: every map names its tags explicitly.
- **Where they live.** Sketch maps: `tags` in the sketch
  (`data/map_sketches/<name>.toml`, inherited through `base`); `gen_sketch`
  writes them as they are. Geodata maps: `"tags"` in `"map"` of
  `assets-src/geo/<site>/site.json`. The maps of the code generators
  (`gen-map`, `gen-land`, `gen-city`, `gen-village`, `gen-borgo`,
  `gen-town`, `gen-blocks`) keep the tags of the `map.toml` already in the
  output folder (`mapgen::kept_tags_line`; a new folder gets
  `["multiplayer"]`). The map editor keeps a loaded map's tags, gives a new
  map `["multiplayer"]` and sets them in the save dialog ("Purpose").
- **Lobby.** The map picker (single player, LAN, Steam) has a filter by
  purpose and shows the purposes in the details. Maps tagged `test` are
  hidden unless the developer switch is on (Settings → Interface,
  "Developer: show test maps", or `--dev-maps` on the command line); then
  the filter also offers "Test". The editor's "Open" always lists them.
  Self-tests, tools and `--map=` choose any map by name.
- **Tests.** `crates/mapgen/tests/map_tags.rs`: every map in `data/maps`
  names known tags; `mission` only with a script and every map with menu
  missions tagged `mission`; `multiplayer` with at least two starts; maps
  named `*_test` tagged `test`; a sketch map's tags equal its sketch's.
- **Rule for map prompts.** Every map prompt (and every session that builds
  or tags a map) proposes the tag itself with a one-sentence reason (size,
  symmetry, ways, template, the user's wishes), names an alternative where
  one is as plausible and what would speak for it, decides provisionally
  and writes proposal, reason and alternative into the prompt's decisions
  table.

The tags of every map (prompt 247):

| Map | Tags | Reason |
|---|---|---|
| `alpine_city` | `multiplayer` | 6 starts, west against east; AI tournament (prompt 142) |
| `alpine_town_test` | `test` | viewing map of the alpine buildings (prompt 141) |
| `ambush_meadow` | `demo` | tall-grass ambush and night shots, never balanced |
| `archipelago` | `multiplayer` | 4 starts, AI tournament (prompt 122) |
| `autumn_village` | `demo` | video scene of the autumn artillery attack (prompt 226) |
| `battery_heights` | `multiplayer` | point-symmetric 2 against 2, tournament (prompt 131) |
| `bocage_test` | `test` | viewing map of the bocage (prompt 147) |
| `bocage_front` | `demo` | copy of bocage_village with Soviet works; the battle assault, a scripted German attack of more than 400 units with a tank breakthrough through a corridor in the south and German air superiority (prompts 248, 249) |
| `bocage_village` | `demo` | video scene of the bocage artillery strike (prompt 221); base of the demo 248 |
| `brick_quarter` | `multiplayer` | geodata map, 4 starts, tournament (prompt 112) |
| `canal_test` | `test` | test map of the polder building blocks (prompt 151) |
| `castle_rock` | `multiplayer` | geodata map, 4 starts, tournament (prompt 127) |
| `city_blocks` | `test` | object benchmark and tests of the block quarter (prompt 078) |
| `city_landmarks` | `test` | viewing map of the city landmarks (prompt 137) |
| `city_large` | `multiplayer` | point-symmetric 3 km city, tournament (prompt 079) |
| `city_quarter` | `test` | viewing map of the city houses (prompt 134) |
| `clock_tower` | `multiplayer` | 4 starts, tournament (prompt 138) |
| `coastal_heights` | `multiplayer` | geodata map, 4 starts, tournament (prompt 113) |
| `desert_lagoon` | `demo` | 6 starts in teams, a lobby map since prompt 088 |
| `desert_plateau` | `multiplayer` | 2 against 2 with a ring track, tournament (prompt 133) |
| `desert_village` | `multiplayer`, `mission` | start variant and tournaments (prompts 059, 182); two missions |
| `dune_coast` | `multiplayer`, `mission` | geodata map, tournament (prompt 114); mission beach_landing |
| `eastern_village_chaos` | `demo` | video scene of the eastern front village (prompt 242) |
| `factory_city` | `demo` | asymmetric industrial city showcase after `fabrikstadt.webp`, no symmetry/balance required (prompt 156) |
| `farms` | `multiplayer` | start variant and tournaments (prompts 056, 182) |
| `harbor_city` | `multiplayer` | geodata map, tournament (prompt 081) |
| `hedgerow_coast` | `multiplayer` | 12 players, west against east, tournament (prompt 147) |
| `height_steps` | `multiplayer` | mirror-symmetric 2 against 2, tournament (prompt 149) |
| `iron_tower` | `multiplayer` | 4 starts, tournament (prompt 136) |
| `island_chain` | `demo` | 2 starts at the ends of the chain, a lobby map since prompt 088 |
| `kessel_lake` | `multiplayer` | point-symmetric, tournament (prompt 128) |
| `landing_gulf` | `multiplayer`, `mission` | geodata map, tournament (prompt 121); mission gulf_landing |
| `meander_valley` | `multiplayer` | 4 starts, tournament (prompt 132) |
| `med_village` | `test` | test map of the Mediterranean buildings (prompt 120) |
| `mesa_desert` | `multiplayer` | 4 starts, tournament (prompt 126) |
| `mountain_pass` | `multiplayer` | 4 starts, tournaments of prompt 051 |
| `ochre_city` | `multiplayer` | 12 players, tournament (prompt 145) |
| `omega_bend` | `multiplayer` | 4 starts, tournament (prompt 130) |
| `pit_hill` | `multiplayer` | point-symmetric, tournament (prompt 129) |
| `polder_large` | `multiplayer` | 12 players, tournament (prompt 152) |
| `polder_medium` | `multiplayer` | 8 players, tournament (prompt 152) |
| `polder_small` | `multiplayer` | 4 players, tournament (prompt 151) |
| `railway_valley` | `multiplayer` | asymmetric village vs castle alpine valley, ring railway with two tunnels, swapped-sides tournament (prompt 159) |
| `western_front` | `multiplayer` | point-symmetric 4 × 2 km positional front with trench rings, brook and 3 bridges, tournament (prompt 168) |
| `four_forts` | `multiplayer` | point-symmetric 4 × 2.248 km summer map with four fortified hills, brook and 3 bridges, tournament (prompt 169) |
| `cliff_island` | `multiplayer` | sixfold rotationally symmetric cliff island for 1v1/2v2/3v3/6-player FFA, 18 ramps, tournament (prompt 171) |
| `island_town` | `multiplayer` | asymmetric North (factories/rail) vs South (gun hill/fields) old-town island with 7 bridges, tournament (prompt 170) |
| `rubble_town` | `multiplayer` | point-symmetric late-winter ruined town on a Z-shaped river with 9 bridges, tournament (prompt 172) |
| `works_test` | `test` | viewing/test map for industrial models and `[[factory]]`, `[[train]]`, `[[harbor]]` (prompt 155) |
| `red_canyon` | `multiplayer` | 12 players, tournament (prompt 146) |
| `rhine_bridge` | `multiplayer`, `mission` | geodata map, tournament (prompt 118); mission bridge_hold |
| `river_city` | `demo` | 4 starts in teams, a lobby map since prompt 088 |
| `river_crossing` | `multiplayer`, `mission` | geodata map, tournament (prompt 116); mission bridge_assault |
| `river_fields` | `demo` | 4 starts in teams, a lobby map since prompt 088 |
| `river_fields_winter` | `demo` | the land of river_fields in winter |
| `river_fork` | `demo` | 4 starts in teams, a lobby map since prompt 088 |
| `river_fork_front` | `multiplayer` | deliberately not symmetric; side balance measured in a tournament (prompt 125) |
| `river_front` | `multiplayer` | mirror-symmetric artillery duel, tournament (prompt 123) |
| `river_land` | `multiplayer`, `mission` | 2 against 2 lobby map, tournaments of prompt 051; mission two_bridges |
| `river_spit` | `multiplayer` | diagonally mirror-symmetric 2 against 2, tournament (prompt 153) |
| `river_town` | `demo` | 4 starts in teams, a lobby map since prompt 088 |
| `river_valley` | `demo` | 4 starts in teams, a lobby map since prompt 088 |
| `rock_hills` | `demo` | shows the grown rock (prompt 074); no tournament or balance series uses it |
| `skerry_fjord` | `multiplayer` | point-symmetric Nordic fjord 2 against 2, three island routes, tournament (prompt 154) |
| `skirmish` | `multiplayer` | the default lobby map with a start variant and tournaments |
| `snow_pass` | `multiplayer` | 12 players, tournament (prompt 150) |
| `south_city_test` | `test` | viewing map of the southern buildings (prompt 144) |
| `spa_town_test` | `test` | viewing map of the spa town buildings (prompt 139) |
| `tall_grass_test` | `test` | test map of tall grass |
| `taunus_fever` | `multiplayer` | deliberately unsymmetric 2 against 2, tournament (prompt 140) |
| `test_huge` | `test` | measurement map of the size limit (prompt 143) |
| `test_huge_city` | `test` | dense measurement map of the size limit (prompt 143) |
| `test_large` | `test` | benchmark map (prompts 016, 143) |
| `test_small` | `mission`, `learning` | built-in map of the five tutorials, 500 m, starts 120 m apart (also the golden hash and tests) |
| `tower_test` | `test` | viewing map of the iron tower (prompt 135) |
| `town_small` | `mission` | the mission Town in the snow; Soviet side loses on it (prompt 051) |
| `trench_line` | `multiplayer` | point-symmetric, tournament (prompt 124) |
| `tunnel_test` | `test` | test map of the tunnels (prompt 148) |
| `twin_meadow` | `multiplayer`, `mission` | the 2 against 2 map with a start variant and tournaments; two missions |
| `valley_fields` | `demo` | 4 starts in teams since prompt 088; the battle all_units is a show of fighting |
| `winter_town` | `demo` | 4 starts in teams, a lobby map since prompt 088 |
| `winter_village` | `multiplayer` | start variant and tournaments (prompts 056, 182) |

### Start variants (prompt 182)

A map may have further start layouts besides its `[[start]]` entries (the
"standard" layout):

```toml
[[variant]]
name = "west_east"                 # id: lowercase letters, digits, _ (not standard, random)
title = "West against east"        # shown in the lobby (optional, default: the name)
supply = ["supply_square", "supply_well"]  # optional: only these supply points count

[[variant.start]]                  # the same players as the standard starts
player = 0
team = 0
position_m = [-330, 90]
```

- The single-player setup, the LAN lobby and the Steam lobby offer
  **Start layout**: Standard, Random and the variants (only on maps that
  have some). Random in a lobby is picked by the host from the match seed
  (`Map::choose_variant`, the same on every peer); in single player the menu
  picks one when the match starts. The match records the chosen layout
  (`SimConfig::variant`: name and supply points), so replays and saved
  games keep it.
- It is an input of the scenario, no hidden state: the host places the units
  at the variant's starts (`sim::scenario::build_in_variant` with
  `Map::with_variant`), the simulation only reads which supply points count.
  Starts are no part of the map hash, so the map hash stays; the golden hash
  is unchanged (the demo uses the standard layout).
- Lobby teams and team sizes follow the standard starts (a variant places the
  same players; its `team` entries are kept for the editor).
- The computer players look for enemy homes at the variant's starts.
- Check, `just map-check` and the editor check every variant like the
  standard layout (messages begin with "start variant '<name>':");
  `just map-reach` lists every variant's starts and their path lengths to the
  variant's supply points.

Second layouts (measured in prompt 182, `just map-reach`: every start in the
main area for vehicles and infantry):

| Map | Variant | Starts | Supply points |
|---|---|---|---|
| skirmish | `east_west` | west (-600, 100) against east (520, -420), the river behind the east | all |
| farms | `west_east` | west against east, two per side | all |
| desert_village | `west_east` | west against east, two per side | all three |
| twin_meadow | `river_sides` | west of the village and the meadow against east of the river | meadows, village, hill (not the ford) |
| winter_village | `west_east` | west against east, two per side | square and trench hill only |

`just ai-tournament --map <map> --variant <name> --a hard --b normal
--games 40` (1 against 1: players 0 and 1; hard plays player 0), wins of
hard / normal / timeouts, standard → variant: skirmish 5/65/12 % →
7/42/20 %; farms 27/35/15 → 47/5/19 (the west start favors player 0);
desert_village 42/47/4 → 40/40/8; twin_meadow 37/62/0 → 52/30/7 (the
river between the sides makes games longer); winter_village 35/0/26 →
42/0/23 (normal never wins there in either layout). The pairing is not
mirrored, so the numbers mix strength and side; desert_village is the only
layout pair that is even.

Height of a sample: `height_base_mm + png_value * height_step_mm` millimeters. All
heights must stay within ±10 km.

**Size limit (prompt 143):** a map is at most **6 km on a side and 24 km² in
area** (6 km × 4 km, 4 km × 6 km, 4.8 km × 5 km; `sim::map::MAX_SIDE_M`,
`MAX_AREA_M2`, `sim::map::check_extent`). `Map::load` refuses larger maps,
and the sketch generator (before: 4 km per side), the map editor (before: 8
km) and `just map-check` use the same check. The limit comes from the
measurements in
[PERFORMANCE.md](PERFORMANCE.md#very-large-maps-and-twelve-players-prompt-143):
memory, loading, path search and frame rate of a 6 km × 4 km map with
twelve players stay in budget; larger maps are not part of the plan.
Fixed-point values stay far from overflow at that size (squares of
distances across the map are at most 52 000 000 m² against the 2.1 billion
of `Fixed`; `crates/sim/tests/huge_maps.rs` drives units across the corners
of the largest map in the debug build, where an overflow panics).

### Coordinates

The map is centered on the origin. Pixel `(i, j)` of both PNGs is the sample at
`x = -width/2 + i * cell`, `y = -depth/2 + j * cell` (sim coordinates: x east, y
south; Godot `(x, h, y)`). Image columns therefore run east and rows run south, so the
PNG looks like the map seen from above with north up. Width and depth must be whole,
even meters, so the half extent is exact.

### Height between samples

`Map::height_at` interpolates bilinearly between the four surrounding samples. The
interpolation runs in `Fixed` on millimeters and divides by 1000 once at the end:
heights at samples, at cell centers and at simple fractions are exact whenever the
result is representable (tested in `map.rs` with exact `Fixed` values). Points outside
the map use the nearest edge height.

### Terrain

Every sample carries one terrain id; a position uses the nearest sample, so each id
covers the 2 m × 2 m square around its sample. The ids index the types in
`data/terrain.toml`:

| Id | Name | Speed | Passable |
|---|---|---|---|
| 0 | grass | 100 % cross-country | yes |
| 1 | dirt_track | 125 % cross-country (at most road speed) | yes |
| 2 | road | 100 % road | yes |
| 3 | sand | 70 % cross-country | yes |
| 4 | mud | 40 % cross-country | yes |
| 5 | snow | 60 % cross-country | yes |
| 6 | shallow_water | 30 % cross-country | yes (fords) |
| 7 | deep_water | – | no (bridges only) |
| 8 | tall_grass | 100 % cross-country (like grass) | yes |
| 9 | field_grain | 100 % cross-country (like grass) | yes |
| 10 | field_green | 100 % cross-country (like grass) | yes |
| 11 | field_ploughed | 100 % cross-country (like grass) | yes |

`tall_grass` (prompt 073) is dense, knee- to chest-high grass. In the rules it
is grass (same speed, softness in rain and snow, no cover or concealment yet);
the presentation draws it as tall tufts, herbs and shrubs with a dark ground
under them and a far look of its own (see
[ARCHITECTURE.md](ARCHITECTURE.md#tall-grass-prompt-073)). Maps on which tests or
measurement series get it only where it changes nothing: `river_land` (banks)
and `farms` (fallow patches) were painted by `cli gen-land`, and the AI
tournament gives the same games there before and after; `tall_grass_test`
(`cli gen-map --tall-grass`, 47 %) is the test map for pictures and
measurements. Paint it in the map editor with the terrain brush (the
palette shows a swatch of every terrain's color).

Fields (prompt 088): `field_grain` (ripe grain), `field_green` (beet, clover,
young crops in rows) and `field_ploughed` (ploughed soil). In the rules they
are grass for now (speed, softness in rain and snow, no cover or
concealment); slower wheels on ploughed soil and infantry hidden in grain are
open. The presentation counts them as grass in the ground blend and draws
each field with rows, tramlines or furrows along its long axis (computed per
connected field by the bridge, not stored in the map; see
[ARCHITECTURE.md](ARCHITECTURE.md)); under snow the rows show faintly. Paint
them with the terrain brush of the map editor.

Slope (also in `terrain.toml`): uphill the speed drops by 2 % per percent of grade
(rise over the next meter), down to 20 %; grades above 60 % (31°) cannot be climbed,
and since prompt 014 not driven down either (units used to drop off abutments).
Downhill has no other effect yet. These are game rules, not historical values; per-vehicle
climbing ability, tracked versus wheeled ground pressure and cover follow later.

In the game the **ground tooltip** (prompt 100, `hud/ground_tooltip.gd`,
`Sim::ground_info`) shows these rules for the point under the mouse: terrain
speed and road basis, the soft-ground factor per running gear of the
weather, passability per size class from the path grid, the slope factor,
and from the other rule files concealment (vision cell: `solid` and
`foliage` objects of `data/vision.toml`, smoke) and cover (objects that
block tanks stop bullets, `[[cover.object]]` of `data/infantry.toml`, dug
positions, craters). Terrain types themselves carry neither concealment nor
cover: tall grass and grain hide nobody, and woods slow vehicles only by
their trunks (path grid), not by a terrain speed.

Units drive around impassable terrain, too steep grades and the map edge on paths
planned on a 4 m grid (2 × 2 samples per cell, see
[ARCHITECTURE.md](ARCHITECTURE.md#pathfinding)). Passages need to be about 4 m wide
for infantry and about 8 m for tanks (one aligned cell, plus the 2 m margin tanks
keep from impassable ground); design fords accordingly. Bridges need less: see
[Bridges](#bridges).

### Loading and identity

The simulation never opens files. Callers (CLI, bridge, tests) read the three files
and call `sim::Map::load(toml, height_png, terrain_png)`, then
`Map::add_objects(csv)` if the folder has an `objects.csv`. The built-in map
`test_small` is compiled into `sim` (`sim::scenario::builtin_map`), like the catalog,
so tests and the golden hash need no file system.

A map has a content hash (grid, heights, terrain, objects with their resolved rules;
not the name or `map.toml` metadata). `SimConfig::map` is a `MapRef { name, hash }`; `Sim::new(config, map,
seed)` rejects a map whose hash differs, and the hash is part of the state hash.
Replays store only the reference, so `just replay` loads `data/maps/<name>/` again.

### Water flow

`water_flow_deg` (optional, default 180 = south, `0..360`, compass degrees)
tells the water renderer which way rivers flow; along a river the flow follows
the banks, this value only picks the sign. Like `biome` it is presentation
only: not in the map hash, no rule reads it (`sim::Map::water_flow_deg()`).

### Biome

`biome` chooses the look of the map (prompt 015): lighting, haze, ground colors,
camouflage palettes and environment looks. It is optional (default `forest`, the
temperate biome); other values than `forest`, `desert`, `winter` and
`mediterranean` (prompt 120) fail to load. `look` (prompt 122, optional)
lays a variant over the biome's look: `vivid` (the colorful `archipelago`)
loads `godot/assets/biomes/<biome>_vivid.tres` instead of the biome's
preset where one exists (only `forest_vivid` so far); `mud` (prompt
124, `trench_line`) loads `forest_mud.tres`: muted earthy colors, browner
grass, a grey hazy sky, ground that always looks wet (`wet_ground`) and
brown water; `mesa` (prompt 126, `mesa_desert`) loads `desert_mesa.tres`:
the desert with the mountain look of prompt 060 at full strength (strata
on the cliffs, grey scree at their foot) and a lower sun (38° instead of
58°) whose shadows show the cliffs; `rock` (prompt 128, `kessel_lake`)
loads `forest_rock.tres`: the plain forest with the mountain look at full
strength (grey rock walls with strata, scree) at any relief and without a
snow line (the mountain look of prompt 060 starts only above 120 m of
relief and brings snow above 80 % of it); `canyon` (prompt 146,
`red_canyon`) loads `desert_canyon.tres`: the desert in red rock: the
mountain look at full strength with red rock walls whose strata alternate
with ochre beds (`strata_tint` of the preset, a new parameter of the
terrain shader; 0 in every other look), reddish sand and earth,
turquoise water, a sun at 40°; like the biome it
is checked by the simulation (`sim::Map::look()`, other values fail), not
part of any hash and read by no rule; `-- --look=<id>` (`plain`: none)
overrides it.
`sim::Map::biome()` keeps it for the bridge (`SimHost.map_biome()`), but it is
not part of the map hash or the state hash and no game rule reads it, so the same
height and terrain data can be played in every biome. `cli gen-map --biome <id>`
writes it; in Godot `-- --biome=<id>` overrides it. Details:
[ARCHITECTURE.md](ARCHITECTURE.md#lighting-atmosphere-and-biomes-presentation-only).

### Weather and time of day

`weather` and `daytime` (optional, prompt 040; default `clear` by `day`) are
the defaults of matches on the map; the setup screen may choose others
(`Map default` keeps them), `-- --weather=<id> --daytime=<id>` overrides them
for direct starts, and LAN and online matches use them as they are. Unlike
`biome` they are game rules: the match carries its choice in
`SimConfig::weather` (replays, saved games, the state hash), and rain soaks
the ground, which slows wheels more than tracks off the roads. They are not
part of the map hash: the same map can be played in every weather. The map
editor sets them in its Save dialog and writes them only when they are not
`clear` / `day`. Rules: [ARCHITECTURE.md](ARCHITECTURE.md#weather-mud-and-time-of-day).

### Objects

Trees, buildings, hedges, walls and props that matter for the game (they block
movement and, per `data/vision.toml`, line of sight; since prompt 020 they can be
destroyed, see [ARCHITECTURE.md](ARCHITECTURE.md#destruction)) are **map objects**
owned by the simulation. Grass, flowers, small bushes and stones are decoration and
exist only in Godot (see [ARCHITECTURE.md](ARCHITECTURE.md#map-objects-and-decoration-presentation-only)).

`objects.csv`, one object per line (`#` starts a comment line):

```
kind,variant,x_mm,y_mm,heading_deg
env_tree_deciduous,Oak,-41250,12034,217
env_house_farm,Damaged,-1093402,1047811,90
env_hedge,Segment,180412,-3311,4
```

- `kind` is a catalog id of `data/catalog/neutral.toml`, `variant` a model variant
  of it (`assets-src/blueprints/neutral/<kind>.toml`).
- `x_mm`, `y_mm`: center of the object in map coordinates (millimeters).
- `heading_deg` (0–359): clockwise seen from above; 0 means the model's +Y axis
  (Blender; its length) points north (−y), 90 east. Models face −Z in Godot, so the
  bridge turns them by −heading about Y.

**Rules** (`data/objects.toml`, compiled into `sim`, `sim::ObjectRules`): per kind
the variants a map may use, the size classes it blocks (`none`, `small` for
infantry, `large` for tanks and trucks, `all`) and its ground shape: a circle
(`radius_mm`, e.g. a trunk) or a box (`length_mm` along the heading × `width_mm`,
by default the catalog size). Variants may override both, and their height (`height_mm`, for sight and
projectiles; rocks, prompt 074; an entry may set it for all its variants). Since
prompt 135 a square box may instead stand on four square **feet** at its corners
(`feet_mm`: the edge of each foot; the iron tower): only the feet block, sight
and projectiles too, the ground between and under them is open (`sim::Shape::Feet`;
everything that tests a shape tests the four feet). Since prompt 137 the box
may be any rectangle and the feet any size (`feet_width_mm` across, default
`feet_mm`): the side walls of a train shed bay, the pads of a big wheel's
frames. These are game rules:

| Objects | Blocks | Shape |
|---|---|---|
| Trees (deciduous, conifer, birch, palm) | large | trunk circle 0.3–0.5 m |
| Hedges, dry-stone walls, large rocks, hedgehogs | large | catalog box / circle |
| Houses, barns, church (intact and damaged), bunker | all | catalog box |
| Ruins of houses, barns and the church (variant `Ruin`, prompt 020) | large | catalog box |
| Barbed wire | small | catalog box |
| Fences, bushes, hay, props, stumps, logs, poles, medium/small rocks, trenches | none | – |
| Rock outcrops, rock ridge pieces, rock cliff walls (prompts 074, 243) | all | box per variant, 0.4 m larger than the model's foot; own `height_mm` per variant |
| Rock slabs (prompt 074) | none | box per variant (the model) |
| Apartment blocks `env_block_desert`, `env_block_desert_long`, `env_block_town` (prompt 078) | all (ruin: large) | catalog box (24 × 12, 40 × 13, 30 × 13 m) |
| City houses `env_block_city`, `_b`, `_c`, `_corner`, palace `env_palace_wing`, `env_palace_pavilion`, quadrangle `env_quad_wing`, `env_quad_corner` (prompt 134) | all (ruin: large) | catalog box |
| Gate house `env_block_city_gate` (prompt 134) | large (infantry walks through its carriage passage into the court) | catalog box (12 × 14 m) |
| Wedge house `env_block_city_wedge` (prompt 134) | all (ruin: large) | 10 × 21 m box around the middle of its kite plan (the bounds would close the streets at its tip) |
| Iron tower `env_tower_iron` (prompt 135) | all, only the four pillar bases (ruin: the four stumps, all) | feet: 25 m squares at the corners of the 125 m square, 8 m high for sight and projectiles; 75 m open between them |
| Brick houses `env_block_brick*`, curved pieces `env_block_city_curve*`, `env_block_brick_curve*`, council hall, city palace, station front, power station, clock tower, chimney (prompt 137) | all (ruin: large; clock tower and chimney: all) | catalog box (brick wedge 10 × 21 m, brick gate house: large as the limestone one) |
| Train shed bay `env_station_shed` (prompt 137) | all, only its two side walls (ruin: the stumps) | feet 40 × 2 m at the corners of the 40 × 66 m box: two walls along it, 12 m high for sight and projectiles; vehicles and infantry pass through the 62 m between them from end to end |
| Big wheel `env_big_wheel` (prompt 137) | all, only the four pads of its A-frames | feet 3 m at the corners of a 36 × 22 m box, up to 34 m for projectiles; the wheel hides nothing |
| Iron railing `env_railing_iron` (prompt 137) | large (like a wall; heavy tanks flatten it) | catalog box, `Pier` 1.2 m square |
| Hedgerow bank `env_hedge_bank` (prompt 147) | large: every vehicle, heavy tanks too (no crush limit); infantry walks through at 15 % speed (`infantry_speed_pct`) | 8 × 2 m box (`Short` 4 m); sight and rounds up to 3.8 m (`Tree` 9 m, `Thin` 2.4 m) |
| Concrete teeth `fort_dragon_teeth` as map objects (prompt 147) | large | catalog box 1.2 m |

Woods, hedgerows and walls are closed to tanks and open to infantry; tanks use
gaps and tracks. The hedgerow bank of the bocage (prompt 147) is closed to
every vehicle for good: no tank breaks through it, only heavy fire and
engineers' charges tear a gap (ARCHITECTURE.md, "Hedgerow bank"). Since prompt 093 medium and heavy tanks break through mud and
dry-stone walls, since prompt 106 they push trees over by trunk thickness
(young birch and spruce from 18 t; young oak, mature birch and palms from
40 t; mature oak, beech, spruce and pine never), but never trees in a dense
stand (6 other trees within 10 m: the woods of the generated maps). A map
that wants a tree row as a barrier for tanks plants mature trees or plants it
dense enough; a wood should keep 6.5 m spacing or less.

`just map-reach <map>` reports, below the usual numbers, the ground a
Panzer IV H (25 t) and a Tiger I (57 t) open by breaking walls and trees
(magenta in the `--png` picture). All 26 maps on 2026-11-21 (prompt 106):
the Panzer IV gains 0.0-1.8 points of the land (`desert_village` 3.0: its
mud walls), the Tiger 0.2-3.0 (`desert_village` 4.2, palms and walls). Trees join no
start, supply point or marker to the main part that was cut off before:
outside it stay `harbor_city` (harbor, beach_east: in the water, as in the
plain numbers) and `rock_hills` (bridge_wood: the wooden bridge carries
less than these tanks; the plain numbers ignore bridge loads); the police
post and fort of `desert_village`, separate in the plain numbers, join
through their mud walls (prompt 093). In woods the Tiger connects some open spots between the trunks
(edge trees and thinner spots), so the largest part grows by up to 6
points (`river_fields` 83.6 → 89.6 %, `river_fork` 85.7 → 91.1 %,
`island_chain` 72.1 → 76.0 %); at 40 m of detour per felled cell a path
through a wood stays far dearer than the way round. No map loses a tree
row that was meant as a barrier (the generators plant rows 9 m apart or
more, which tanks drove between before). The missions use tanks below
40 t and rely on no tree row; the tutorial's "wood" stays a wood. Loading resolves every line against the rules; unknown kinds or
variants, objects outside the map, bad numbers and headings are errors with the line
number. The kinds a map uses and their resolved shapes become part of the map hash,
so changing a rule changes the hash of every map using that kind (old replays then
report the different map instead of desyncing).

**Damage stages** (prompt 020, `data/destruction.toml`): a placed `Damaged`
variant starts damaged, a `Ruin` starts destroyed and acts as a ruin (blocks
tanks only, stops projectiles up to 40 % of its height, blocks no sight); the
`blocks` of the `Ruin` variant in `data/objects.toml` is overridden by the
destruction rules (it stays in the map hash). During a match objects lose hit
points to gunfire and change their stage; the map itself never changes.

Bridges are written first, then everything else.

`objects.csv` is plain text so it can be edited in any tool and diffed, and lives in
Git LFS like the PNGs (`test_large`: 98 000 lines, 4.2 MB). A compact binary format
would only pay off far beyond that; parsing takes about 50 ms.

Hidden minefields (prompt 035): `fort_mine_at` and `fort_mine_ap` (variant
`Mine`, blocks nothing) become a 20 m × 20 m section of neutral, hidden
mines each when a match starts (see ARCHITECTURE.md "Field works"); matches
do not draw them, the editor does. `twin_meadow` has one of each in the
middle.

Strongpoints (prompt 052): a marker named `strongpoint_<name>` (in
`map.toml`, `[[marker]]`) becomes a neutral trench strongpoint in the
first tick of a match: a zigzag fire trench ring (16 m), four MG nests,
communication trenches to two dugouts and a wire ring (30 m) with two
gaps (ARCHITECTURE.md "Positions"). Put it on a supply point marker
(`supply_*`) to fortify the flag. The map editor places and removes them
with the "Strongpoint" tool. [provisional]

### Prepared ground (prompt 124)

A map may bring field works and shell craters that the simulation makes
before the first tick, with the rules of works and craters made during a
match (`sim::prepared`, `crate::sim::prepared`): so a prepared trench
gives the cover, firing bays, parapet and look of a dug one, a prepared
crater the crater cover and the mud of a shell crater. `map.toml`:

```toml
[[field_work]]                 # neutral, finished, dug before tick 0
kind = "trench"                # trench | comm_trench | wire | mg_nest | dugout | foxhole
points_m = [[-880, -136], [-866, -123], [-846, -123]]   # a line; points for mg_nest / dugout / foxhole

[[crater]]                     # craters of one caliber
caliber_mm = 150               # size from data/craters.toml
water = true                   # presentation: rain water in the bowl
at_m = [[-512, 34], [-498, 40]]

[[puddle]]                     # presentation only: wet hollows
radius_m = 3
at_m = [[-1010, -120]]
```

- **Works**: each segment of a line is cut into pieces like an engineer's
  line (`[positions]` zigzag for fire trenches) and added as a finished
  neutral work (`NEUTRAL_OWNER`, like a strongpoint); wire is a finished
  obstacle (infantry is blocked, vehicles flatten it, engineers clear
  it). Dug works go to `map_dig_pct` (75 %) of the dig depth and parapet
  (`data/works.toml`): the full 0.5 m cut with its parapet lies just at the
  60 % grade limit of a path cell and closed the trench lines for
  everybody on sloped ground. Their cover is that of every dug sample.
- **Craters** are planned like ground hits on the loaded ground; their
  samples enter the running crater checksum but they do not count as
  shell craters of the match and leave no crater events.
- Everything is applied to the ground first, then the path and vision
  grids are brought up to date once over the whole area, and the wire's
  path cells are marked once for all of it (5 700 craters, 2 840 trench
  and 2 530 wire pieces of `trench_line`: `Sim::new` takes 0.16 s in all).
- Works and craters are part of the map hash (only maps with some; every
  other map keeps its hash); the water flags and puddles are not.
- Tools that read the ground use the map as a match starts on it:
  `map-reach` (with the match's path grid, so the wire counts) and
  `map-sight` (`prepared_ground` in `crates/cli/src/main.rs`).
- The map editor keeps the tables as loaded; drawing them is open (a line
  tool for trenches is a follow-up).
- The presentation (`world/puddles.gd`) drapes a crater skin (dark wet
  bowl, rim of thrown-up earth) over each prepared crater: at 2 m between
  height samples a shell hole hardly shows otherwise. Water stands in the
  craters with `water` and in the puddles; markers `smoke_<n>` get a smoke
  column, markers `mist_<n>` a low sheet of mist (330 m around).

### Bridges

Bridges (prompt 014) are map objects whose kind has a **deck** rule in
`data/objects.toml`: roadway width, load limit and the terrain whose speed
applies on the deck.

| Kind | Variants (length) | Roadway | Load limit |
|---|---|---|---|
| `env_bridge_wood` (single-lane timber) | `Span8` (8 m), `Span12` (12 m), `Span16` (16 m) | 4.1 m | 16 t |
| `env_bridge_stone` (stone arch) | `Arch1`, `Arch2` (20 m), `Arch3` (30 m) | 5.1 m | 100 t |
| `env_bridge_steel_arch` (steel through arch, prompt 115) | `Arch244` (244 m, Nijmegen), `Arch120` (120 m, Arnhem) | 12 m | 100 t |
| `env_bridge_steel_approach` (girders on piers, prompt 115) | `Span60` (60 m), `Span30` (30 m) | 12 m | 100 t |
| `env_lock` (bridge across a lock chamber, prompt 151, massive) | `Gate20` (20 m) | 3.5 m | 10 t |
| `env_weir` (service bridge of a weir, prompt 151, massive) | `Span28` (28 m) | 3 m | 10 t |

The load limits are game rules: the timber bridge carries trucks, half-tracks,
armored cars and light tanks, but no Panzer IV, T-34 or Sherman. The catalog
mass (`mass_kg`, `sim::UnitType::mass_kg`) decides; infantry has none.

- **Deck:** a box along the object's heading, as long as the variant and as
  wide as the roadway. Its height runs linearly between the ground heights at
  both ends of the axis (computed when the objects are loaded), so it always
  meets the banks; the map must bring the banks (ramps) up to the height the
  bridge should have. `Map::height_at` and `Map::terrain_at` report the deck
  (never below the ground) wherever a point lies on an intact deck;
  `ground_height_at` / `ground_terrain_at` give the raw values.
- **Railings:** units get on or off a deck only over its ends, or sideways
  where the ground is within 0.5 m of the deck (abutments)
  (`Map::deck_step_ok`); paths enter and leave deck cells only along the
  axis.
- **Path grid:** a path cell whose center lies on an intact deck is open for
  every unit the bridge carries (no steepness, no margin, the deck terrain's
  cost) and closed for heavier ones. Water under a deck does not count for the
  2 m margin of tanks. Loading checks that the cells along the axis (except
  the last half cell at each end) have their centers on the deck: the axis
  must run along the 4 m path grid, close to a line of cell centers
  (`x` or `y` = `-half + 1 + 4 k` m on 2 m maps), otherwise the bridge is
  rejected with its position. Diagonal bridges are not supported.
- **Placing one:** span the water plus about 4 m of bank on each side (so the
  cells beyond the deck are clear of the tank margin), heading a multiple of
  90°, axis on a cell center line, banks raised to the wanted deck height
  with ramps of at most ~12 % (the generator does all of this).
- **Destruction** (prepared, prompt 020): `Sim::set_bridge_intact(index,
  false)` removes the deck (the map is copied once, copy-on-write), the path
  grid around it is rebuilt and units whose route uses it plan again; `true`
  restores it. The state of every bridge is part of the state hash.
- **Bridges as choke points** (prompt 151, tests on `canal_test`): a bridge
  falls to engineers (30 s of work, 40 ammunition; repair 90 s, 40 fuel
  and 80 manpower, paid when done; the work does not pause under fire, the
  squad can be shot), to the mission action `demolish` and to heavy fire
  (`[shelling]` of `data/crossings.toml`: steel pieces from 10 cm; stone
  arches from 15 cm, 45 000 hit points, about 20 hits of 15 cm or 18
  bombs of 250 kg; timber bridges from 15 cm, 9 000, about four hits).
  What stands on the deck falls with it: vehicles and guns are lost, squads
  fall into the water (10 % of the men at once) and swim to the bank
  (`data/crossings.toml` `[collapse]`, `[swim]`). Units whose route used
  the bridge plan again: over another bridge the load limit allows (a
  column of twelve Panzer IV before blown bridge A on `canal_test` drives
  round over bridge B, 400 m east, and arrives after 210 s, none stuck,
  none in the water), or, if no way is left, to the nearest point they
  reach, where they stop; the HUD reports "Route cut" (ARCHITECTURE.md,
  "Long bridges"). **Massive** decks (`massive = true` in the deck rule:
  lock and weir) cannot be blown up or shot down. Bridge-laying tanks
  (10.4-11 m) span about 8 m of water: a wetering, not a side canal of
  15-20 m or a main canal.

The renderer places the model so that its deck (glTF extra `deck_height_m`)
lies at the simulation's deck height in the middle of the bridge.

#### Long bridges (prompt 115)

**Stone chains (prompt 122):** the same rules carry long masonry bridges:
`env_bridge_stone` `ArchHigh` (one arch of 16 m span between 2 m
abutments, 20 m long, deck 8 m above the model base) laid end to end; the
abutments of two pieces form the pier between their arches. The sketch
generator places them for `[[crossing]] kind = "stone_long"` (below); the
deck lies 6 m above the banks, so 3–5 m of arch stand above the water.
Like the short stone bridges they hide what is behind them; they fall to
engineers and, since prompt 151, to very heavy fire (from 15 cm, about 20
hits of 15 cm per 20 m piece, `[shelling]` of `data/crossings.toml`).

A big river is crossed by several pieces **end to end**: approach spans,
the main arch, approach spans (the Waal bridge at Nijmegen: 244 m arch
in 604 m). Rules (`crate::bridges::Bridge::link_chains`):

- **One roadway:** pieces of the map whose ends meet (within 0.25 m) on
  parallel axes form a chain. Its deck height runs linearly between the
  ground at the two **outer** ends of the whole chain, so the deck lies
  as high as the dams that lead up to it (10-20 m over the water) and is
  continuous across the joints. A single bridge keeps its own ends as
  before. The heights are fixed when the map loads: a destroyed piece
  does not change the others.
- **Hanging joints:** an end of a piece that does not meet the ground
  (more than 0.5 m apart) hangs (`Bridge::hangs`). Units and paths leave
  a deck over a hanging end only onto the next piece; when that piece is
  down, the end is a dead end (the path grid treats the step like a
  railing, movement like a cliff), and units plan to the nearest point
  they still reach. Engineers demolish a piece from beyond one of its
  ends that they can stand on (the ground or the next piece).
- **Ramps:** the map brings the ground at both outer ends up to the deck
  height: earth dams of at most about 12 % with an **abutment** of about
  8 m of ground at deck height under the deck end (otherwise the cell at
  the end is too steep). The importer builds them (below).
- **No underpass:** under a deck nothing is passable, also under the
  approach spans on piers over land (the cell is the deck, the ground 18 m
  below is unreachable). Streets under the approaches and across the
  dams end there; traffic goes round the dam ends. [provisional, see
  prompt 115: two levels per path cell would be needed]
- **Sight:** steel bridges are `see_through`: sight lines pass under the
  deck over the ground below (the vision grid keeps that ground as the
  horizon), while units on the deck stand, see and are seen at deck
  height. A prone soldier on the deck has the railing as cover against
  rounds from the side (`railing_cover_pct`, like a low wall).
- **Destruction:** every piece falls on its own: engineers (prompt 055)
  or heavy rounds and explosions on its deck (`[shelling]` in
  `data/crossings.toml`: from 10 cm, caliber² × the vehicle factor as in
  prompt 020; a 60 m span takes about 16 hits of 15 cm). What stands on
  the piece falls with it (prompt 055). The model shows the collapsed
  variant `<Variant>Down` (broken span, debris in the water).
- **Diagonal rivers:** bridges stay along the path grid axes. A map from
  geodata turns its frame (`frame.x_axis_bearing_deg` of `site.json`) so
  that the bridge runs along map x or y; the river may then cross the map
  at any angle.

#### Tunnels (prompt 148)

`[[tunnel]]` entries in `map.toml` define road or railway tunnels through
impassable rock massifs:

```toml
[[tunnel]]
kind = "road"           # "road" (6 m wide, 4.5 m clearance) or "rail" (8 m, 5.5 m)
points_m = [[-64, 0], [64, 0]]
portal_heights_mm = [0, 0] # optional; defaults to ground height at each portal
```

- Maximum length `1500 m`. Optional overrides: `width_mm`,
  `clearance_height_mm`, `clearance_width_mm`.
- **One layer per cell:** every interior cell of a tunnel must lie beneath
  impassable surface terrain or slopes steeper than `max_grade_pct`. Both
  `cli gen-sketch` and `just map-check` reject maps that violate this rule.
- Sketches (`data/map_sketches/*.toml`) support `[[tunnel]]` with optional
  `ridge_m` / `ridge_width_m` to sculpt a steep knife-edge rock massif above the
  bore while flattening level portal forecourts. Reference test map:
  `tunnel_test` (`800 × 600 m`, central road tunnel, northern serpentine pass,
  southern railway tunnel). `just map-reach` reports connectivity both with open
  tunnels and with all tunnels collapsed.
- The first playable map with tunnels is `height_steps` (prompt 149): a road
  tunnel of 509 m under the rock flank of each plateau, with two bends of 45°
  (a 90° bend in the 6 m bore stopped a Jagdtiger) and the portal heights
  given, the rock above it built from mesas (the frame's wall, a ridge) rather
  than `ridge_m`, whose noise is not mirrored on a symmetric map.
- `snow_pass` (prompt 150) has four road tunnels of 790–1 205 m under the
  range (straight, portal heights from the ground of the valley floor
  beside each portal, so the forecourt meets the floor with its noise);
  nothing stands over their bores.

## Decisions (prompt 010)

| Question | Decision | Why |
|---|---|---|
| Grid | 2 m cells, samples at the corners (4 km: 2001 × 2001) | Finer than any vehicle (Panzer IV 7 m), so slopes under a tank are smooth; coarser grids (4 m) would blur river banks and tracks to one cell. Finer grids (1 m) quadruple memory (80 MB at 4 km) for detail that the debug mesh and pathfinding do not need. |
| Height values | `i32` millimeters in memory, `u16` steps in the file | Millimeters keep all math integer and exact; `i32` leaves room for craters (021) beyond the file's range. The file maps 65 536 steps onto `base + value * step`: 1 mm steps give 65 m of relief, `test_large` uses 3 mm steps for 129 m. |
| Interpolation | Bilinear in `Fixed`, in millimeters, one division | Simple, continuous, exact at samples; exact test values possible. |
| Terrain | One byte per sample, same grid as heights | One image size for both rasters, simple tooling; 256 types are plenty. |
| File format | Folder with `map.toml` + 16-bit `height.png` + 8-bit `terrain.png` | Every image program and script can edit PNG; the indexed terrain PNG shows terrain colors in any viewer. Compressed (test_large: 2.9 MB instead of 12 MB raw). Metadata stays readable TOML. |
| PNG decoder | `png` crate 0.18 with `Transformations::IDENTITY` | Decoding is integer-only: inflate (`fdeflate`/`miniz_oxide`), unfiltering and CRC use integers; the crate's only floats are optional gamma/chromaticity accessors that the map loader never calls (checked in the source). PNG is lossless, so the raw samples are fully specified and any correct decoder yields the same bytes; the map hash in the state hash would reveal a difference. An own raw format would need no dependency but would lose editing in image programs. |
| Storage | PNGs in Git LFS (`*.png` rule) | CI checks out with `lfs: true`; without LFS the built-in map fails to load with a hint. |

Hard to reverse: the cell size and the millimeter unit (all maps and the golden hash
depend on them). The file encoding (`u16` + base/step) can change later without
touching the simulation.

## Measurements (`test_large`, 4 km × 4 km)

`just map-info test_large`, Apple M1 Max, release build:

| Quantity | Value |
|---|---|
| Samples | 2001 × 2001 = 4 004 001 |
| Files | 2.94 MB (height.png 2.9 MB, terrain.png 0.06 MB) |
| Memory of the loaded map | 20.0 MB (heights 16.0 MB as `i32`, terrain 4.0 MB) |
| Transient while decoding | + 12 MB (raw PNG rows); peak RSS of `map-info` 50 MB including its 16 MB benchmark points |
| Read files | 0.5 ms |
| Decode + validate + hash | 69 ms (debug build: 690 ms) |
| Objects (prompts 013, 014) | 98 462 (95 619 blocking, 36 kinds, 4 bridges); `objects.csv` 4.2 MB, 2.4 MB in memory, parse + resolve + hash 52 ms |
| `height_at` | 35–40 ns per lookup (random points; 2 lookups per unit and tick) |
| Godot start incl. map and debug mesh | 1.2 s (debug bridge, headless) |

`test_small` (500 m): 63 001 samples, 0.06 MB files, 0.3 MB memory, 1.4 ms to load;
1 444 objects including 2 bridges (2.7 ms).

If 8 km maps ever come: 80 MB with this layout. Then store heights as `u16` + base and
step in memory too (half), or as tiles; prompt 016 covers large maps.

### Measurements of `test_huge` (6 km × 4 km, prompt 143)

`just map-info test_huge` on the Mac mini (M1, release); `test_large` on
the same machine for comparison:

| Quantity | `test_large` (4 km × 4 km) | `test_huge` (6 km × 4 km) | `test_huge_city` (6 km × 4 km, dense) |
|---|---|---|---|
| Samples | 2001 × 2001 = 4.0 M | 3001 × 2001 = 6.0 M | 3001 × 2001 = 6.0 M |
| Files | 6.5 MB | 8.7 MB | 8.6 MB |
| Memory of the rasters | 19.1 MB | 28.6 MB | 28.6 MB |
| Decode + validate + hash | 128 ms | 146 ms | 145 ms |
| Objects | 90 091 (2.1 MB), 55 ms | 102 503 (2.3 MB), 70 ms | 102 462 (2.3 MB, 6 259 buildings), 69 ms |
| `height_at` | 38 ns | 67 ns | 64 ns |

The rest of the costs (path grid, vision, ticks, frame rate, network,
saved games) are in PERFORMANCE.md.

### Test maps of prompt 143

- **`test_huge`** (6 km × 4 km, twelve starts in two teams): `cli gen-map
  --name test_huge --size-m 6000 --depth-m 4000 --seed 11 --players 12`
  (`just gen-map test_huge 6000 11 120 --depth-m 4000 --players 12`), the
  generator of `test_large` on a 6 km square of which only the middle 4 km
  are kept (`--depth-m`, new: objects and markers within 12 m of the cut
  edges are dropped). Starts: the even players south, the odd ones north,
  six per side in two rows on the start meadow (`start_positions`, now for
  up to twelve players), 120 m between the teams like the other test maps;
  supply points at the village, the landmark hill, the ford and three on
  the meadow. 102 503 objects (woods, hedges, 22 buildings), the river in
  the east with four bridges and a ford.
- **`test_huge_city`** (6 km × 4 km, twelve starts, west against east): the
  dense variant, `river_city` scaled by 5/3 (`tools/scale_sketch.py`:
  coordinates and radii × 5/3, the building counts of `[[village]]` × 25/9,
  widths and spacings unchanged) with twelve starts at the west and east
  edges; 6 259 buildings (`river_city`: 3 042 on 8.6 km², so about three
  quarters of its density over the larger area: the streets keep their
  number, the blocks between them grow), 94 759 trees, eight bridges.
  `just gen-sketch test_huge_city`.

Both are measuring maps, not maps to play (no names in the menu, no
balance). Bench scenario: `data/scenarios/bench_huge.toml` (twelve armies
of 125 tanks and 125 rifle squads).

## Generator

`cli gen-map` (`crates/cli/src/gen_map.rs`) builds a map from a seed:

- **Ground:** three octaves of value noise (3 m, 1 m, 0.15 m amplitude).
- **Hills:** smooth bumps `h · (1 − d²/r²)²` with a steepest grade of about
  `1.54 · h / r`, kept below ~35 %. One landmark hill north-west of the meadow
  (marker `hill_top`); more hills per area on larger maps, away from the meadow and
  the river.
- **River bed:** a wobbly line roughly north–south in the east. Gentle banks
  down to 3 m below the ground over 40 m, then the water: shallow water down
  to 0.5 m below the waterline (0.15 m below the banks), a deep channel down
  to 1.8 m in the middle (none in fords); sand banks and mud patches beside
  it (prompt 014; before, the bed was nearly flat 3.5 m down).
- **Bridges** (prompt 014, own random stream): one crossing per started
  kilometer of river, at least two, spread along the river and away from the
  ford of the east track, alternating stone and timber. At each crossing the
  river runs straight for ±30 m and narrows (timber: 7 m of water, stone:
  11 m, on wide rivers 22 m); the bridge axis runs east–west on a path cell
  center line; the shortest variant spanning the water plus 4 m on each side
  is used (timber falls back to stone if none fits). Embankments raise the
  banks to the deck (timber 1.5 m, stone 3 m above the bank) with 12 % ramps
  and 50 % sides; a field track leads from the meadow over the bridge to the
  east edge. Markers `bridge_stone`, `bridge_wood` and `ford`.
- **Start meadow:** flat at height 0 around the origin (radius 0.38 × half size, at
  most 160 m), blended into the surroundings; the demo scenario stands on it.
  `--players` 2 to 12 (prompt 143; odd numbers round up) puts up to six
  starts per team on it, in two rows, all within 150 m of the center.
- **Depth (prompt 143):** `--depth-m D` keeps the middle `D` meters of the
  square map (north–south), for maps wider than deep.
- **Village squares:** flat road-covered circles at the natural height (marker
  `village`), one per 1.5 km of map size.
- **Field tracks** from the meadow to the edges, the villages, the hill foot and across
  the river (a ford: shallow instead of deep water within 7 m of the track, wide
  enough for tanks; prompt 012), plus a road from the west edge to the first village.
  Mud patches in the open.
- **Objects** (`crates/cli/src/gen_map/objects.rs`, prompt 013), from a random
  stream of their own, so heights and terrain do not change:
  - **Villages:** farmhouses, brick and stone houses around each square, turned with
    the long side to it, mostly intact (about 12 % damaged, 6 % ruins); a church in
    the first village; behind the houses yards with barns, haystacks, woodpiles,
    crates and barrels, a wall or fence line and often an **orchard** of young trees
    on an 8 m grid.
  - **Road side:** an avenue of oaks and beeches 8 m from the road, telegraph poles.
  - **Hedgerows** 5.5 m beside the field tracks, segments 2.7 m apart (they overlap
    on curves), in runs of 30–160 m with entrances of 9–21 m wide enough for tanks,
    now and then a tree in the hedge.
  - **Woods** from a noise mask (about 20 % of `test_large`): trees on a jittered
    6.5 m grid, stands of oak and beech, spruce and pine, or birch, birches and young
    trees at the edges. Trunks keep 6 m from the edges of tracks, so tracks stay open
    through woods.
  - **Fields:** single trees, groups of haystacks, fallen logs; boulders on the hills.
  - **Stones in the river** (small and medium rocks, blocking nobody), groups
    every 7 m along the river with a 45 % chance, not within 25 m of bridges
    and fords; they make foam (prompt 014). Placed last, so all other objects
    stay as before.
  - Kept free: the start meadow, water and banks, village squares, the landmark
    hill top and a corridor from the meadow to it (self-test and demo drive there).

It uses floats (it is a tool, not the simulation) but only basic arithmetic and `sqrt`,
which IEEE 754 rounds exactly, so the same seed produces the same files everywhere
(checked: regenerating gives bit-identical PNGs).

```bash
just gen-map my_map 1000 3     # data/maps/my_map/, 1 km, seed 3
just test-maps                 # regenerate test_small (500 m, seed 7) and test_large (4 km, seed 11)
just map-info test_large       # measurements as above
just run-map test_large        # play the demo on a map from data/maps/
just gen-map skirmish 2400 21 1200   # the default match map (starts 1.2 km apart)
just gen-mountains             # mountain_pass (prompt 060, --relief mountains)
```

**Start distance.** By default both starts lie 60 m north and south of the
center, inside the central meadow; the test maps keep that, because tests,
benchmarks and the demo battle are built on it. `--start-distance-m D`
(fourth argument of `just gen-map`) puts the starts `D/2` north and south
of the center instead and flattens a meadow of their own around each (at most
100 m radius, at its natural height); hills, villages and objects keep clear
of it. `skirmish` (2.4 km, starts 1.2 km apart) is preselected in the setup
screens and lobbies, so the first contact takes a few minutes instead of
opening fire at once.

Regenerating `test_small` changes the golden hash: that is a rule change in the sense
of [DETERMINISM.md](DETERMINISM.md) and needs to be named in the commit. A test
generates a small map twice and compares `objects.csv`; another checks that every
variant in `data/objects.toml` exists in the model's blueprint.

### Relief profiles and mountains (prompt 060)

`--relief gentle|hilly|mountains` (default `gentle`) picks the terrain
profile (`crates/cli/src/gen_map/relief.rs`). The layout (meadows, river,
tracks, villages, bridges) and the objects' random stream stay the same;
`gentle` gives exactly the files of before (the test maps regenerate
bit-identically, checked).

- **hilly:** ground noise and hills 1.7 times as high (steepest hill grade
  just under the 60 % limit).
- **mountains:** ridged noise (crests where value noise crosses zero, four
  octaves 700/300/120/50 m, squared so foothills stay gentle) under a
  large-scale massif noise, up to 600 m at the very top (`mountain_pass`:
  about 330 m above the pass). Every track, road and the river runs in a
  valley: within 22 m of a track (the river: its width plus 50 m) the
  ground stays at the level of the central meadow, and the mountains rise
  to full height over 220 m. Where a track crosses the range it is a
  **pass**. Starts far from the center (`--start-distance-m`) lie in
  **basins** 30 m below the passes (flat 210 m around the start, rising
  over 230 m). **Cliff bands** where a cliff noise is high: the mountain
  height is quantized into 24 m benches with risers over the last fifth of
  each step (rock walls, impassable). A **serpentine** climbs from the
  west rim of the central meadow: six legs of 100 m, 26 m apart, joined by
  hairpins (radius 13 m), an 11 % grade, a 12 m flat bed (gravel road 6 m
  wide) with 120 % cuttings and embankments (rock walls) beside it, cut
  into a mountainside 30 m above its ramp; at the top a plateau of 24 m
  radius (marker `lookout`, supply point `supply_lookout`, about 85 m above
  the pass). Mud only on slopes under 20 %. Objects: woods above 25 m are
  conifer stands, no trees above 200 m (tree line) or on slopes over 60 %,
  boulders on scree slopes (35–60 %).

`mountain_pass` (`just gen-mountains`: 2 km, seed 60, starts 1.2 km apart,
four starts for 2 or 4 players, forest): two basins north and south with
the starts, the central meadow on the pass between them, the river in a
valley in the east with two bridges and a ford, the serpentine to the
lookout in the west. 42 % of the map is under 20 % grade, 32 % steeper than
the 60 % limit. All supply points are reachable (map-check), and
`ai-tournament --map mountain_pass` plays it (1v1 and 2v2).

Measurements (`just map-info mountain_pass`, release, machine under load
of other sessions): 1 001 × 1 001 samples, heights −32 … 329 m, height step
6 mm (16-bit PNG; 500 m of relief would need 8 mm, still finer than any
rule needs), files 1.6 MB, 5.0 MB in memory, decode + validate + hash
19 ms, 14 818 objects. Path bench (200 single orders, ±1800 m): 212
requests, 46 000 expansions each, planning ticks 5.4 ms mean / 8.2 ms p99
(best of three runs; `test_large` in the same session 7.6 ms mean). Vision
bench (500 units): 250 000 ray steps per tick, 7.3 ms mean per tick
(`test_large`: 208 000, 7.7 ms). Terrain bench: near 123 FPS, middle 125,
overview 102, river 55 FPS (`test_large` in the same session 106 / 105 /
86 / 47 FPS; the machine was busy, so absolute rates are low).

**Rules on slopes** (unchanged, decided here): one grade limit (60 %) and
one uphill penalty for every unit; infantry slows uphill like vehicles.
Per-vehicle climbing ability and wheels versus tracks are not modeled: the
catalog has no sourced climbing values, and a grade limit per vehicle would
need one passability and component grid per limit [provisional]. Slopes
give cover through the line of sight (reverse slopes, crests). New is the
downhill sight bonus of heights
([ARCHITECTURE.md](ARCHITECTURE.md#viewsheds)).

**Presentation:** on maps with more than 120–220 m of relief
(`terrain.gd`, from the chunk height ranges) the terrain shader keeps grass
on steeper slopes (bare earth from about 42 %, rock from about 62 %), draws
strata on rock walls, scree between earth and rock, and snow above 80 % of
the height range (45 % in winter, none in the desert) on all but the
steepest rock [provisional]. The camera already keeps its focus on the
ground and stays above hillsides. `SHOT_SET=mountains just terrain-shots
<dir> mountain_pass` records views of the pass, the serpentine, the
lookout, a basin and the range.

Open: fog in valleys, contour lines on the minimap, a serpentine on other
than the west side or more than one, rivers that follow valley floors
downhill (the river still runs north–south through the range).

### Grown rock (prompt 074)

`gen-map --rocks` places grown rock in a random stream of its own (the other
objects stay as they are), last, on open ground only (`Placer::open`: away
from ways, water, starts, villages; the whole box): ridges of overlapping
ridge pieces along the contour where the grade (|dx| + |dy|) exceeds 0.48,
sometimes a second piece beside, with conifers and bushes between them;
outcrops on slopes of grade 0.2–0.48 with bushes and stones at the foot;
slab fields (6–13 slabs) on gentle ground where a 120 m noise is high.
`just gen-rock-hills` writes **`rock_hills`** (1200 m, seed 74, desert,
mountains, about 260 ridge pieces, 85 outcrops, 230 slabs). No test,
tournament, balance or benchmark series uses it; the maps of those series
got no rocks.

### Small town (prompt 041)

`cli gen-town` (`crates/cli/src/gen_town.rs`, `just gen-town`) writes
`data/maps/town_small`: 600 m, gentle bumps flattened towards the town, a
paved main street (east–west) and cross street (north–south, start to
start, 8 m wide) meeting at a 48 m market square; the town hall and the
church at the square, two warehouses behind it, terraces of four town houses
(12 m frontage, 3 m from the street, doors to the street, 8 m alleys)
along both streets, gardens with hay ricks and firewood behind them, six
farms (farmhouse, barn, hay) on the outskirts with dirt tracks, a conifer
wood in the west split by the main street (a firebreak for fire, prompt
041), broadleaf and birch woods in the east, two orchards, and a supply
dump (two ammunition stacks, two fuel dumps, 14 m apart) in front of each
start. Starts at (0, ±250); markers `town_square`, `west_wood`,
`dump_south`, `dump_north` and the supply points `supply_square`,
`supply_west`, `supply_east`. Objects are placed without overlaps and off
the streets. No real place names. A test generates it and checks its
buildings, dumps and woods; `just map-check town_small` passes.

### Mediterranean village (prompt 120)

**Objects.** Plants: `env_tree_stone_pine` (`StonePine`, `StonePineYoung`,
`StonePineLeaning`), `env_tree_cypress` (`Cypress`, `CypressShort`),
`env_tree_olive` (`Olive`, `OliveOld`, `OliveYoung`) and
`env_bush_macchia` (`Holm`, `Strawberry`, `Broom`). Trees follow the tree
rules (block vehicles at the trunk, foliage for sight, hit points, fire:
pine and cypress like conifers, olive like broadleaf trees; tanks push
over the young pine, the short cypress and the young olive, data/destruction.toml);
macchia blocks nobody and gives 15 % cover like `env_bush`. Prompt 202:
`env_bush_prickly_pear` (`Clump`, `ClumpTall`, `ClumpLow`), `env_bush_agave`
(`Agave`, `AgaveYoung`, `AgaveStalk`) and `env_bush_vine` (`Row`, `RowGap`,
`RowYoung`: 6 m pieces of a vineyard row) follow the same bush rules (block
nobody; cover 15 %, the low agave 10 %). Buildings
(Intact, Damaged, Ruin; block everybody, ruins vehicles only):
`env_house_med_small`, `env_house_med_two`, `env_house_med_row` (middle
of a row, 6 m frontage, shop), `env_house_med_row_corner` (end or corner,
four storeys, shop), `env_house_med_casale` (outside stair),
`env_barn_med`, `env_church_med` (campanile), `env_tower_coast`,
`env_town_hall_med`; walls `env_wall_field` (`Segment`, `Low`, `Broken`,
`Gate`, `End`, `Corner`; vehicles stop, infantry climbs; heavy tanks push
through like the dry-stone wall) and `env_terrace_wall` (`Segment`,
`End`, `Corner`: a 1.5 m retaining wall with its soil uphill on the model's
+X; blocks vehicles, not destroyed; the terrain stays the map's). Hit
points, capacities and exposures: data files, [provisional].

**Compounds.** `data/compounds.toml` knows building families: `[wall]` is
the desert family (default), `[walls.mediterranean]` builds yards of
`env_wall_field`; a compound names its `family`. Mediterranean
compounds: `med_house_yard`, `med_two_yard`, `med_row`, `med_row_short`
(village brush), `med_casale` (farmstead with barn, olives and
cypresses), `med_church_yard`, `med_town_hall`, `med_tower`. The editor
has the tool "Village (mediterranean)" (`EditMap::village_of`), the
object group "Mediterranean village" and the brush presets "Pine wood",
"Olive grove", "Cypresses" and "Macchia".

**Importer.** With `map.biome = "mediterranean"` `tools/geo_import.py`
swaps the building classes of the site for the Mediterranean family
(`MED_BUILDINGS`: town house → corner row house, stone and brick house →
village house, farmhouse → casale, church → church with campanile, town
hall → town hall; blocks and warehouses stay), plants stone pines, olives
and cypresses instead of oak and spruce (palms in parks stay), macchia
instead of hazel, cypresses along tree rows, field-stone garden walls
instead of hedges, olive groves in rows (8 m grid, `olive_spacing_m`) on
`landuse=orchard` and vine rows on `landuse=vineyard` (prompt 202:
`env_bush_vine` pieces along the vineyard's long axis, rows
`green.vine_row_m` apart, default 3 m; the ground stays grass, before it
was the terrain `field_green`). One macchia bush in ten is a prickly pear,
one in twenty an agave (prompt 202). Other biomes regenerate bit for bit
as before.

**Test map.** `cli gen-borgo` (`just gen-borgo`) writes
`data/maps/med_village`: 600 m, biome `mediterranean`, two starts (west,
east), a square with church, town hall and rows of houses, about 36
village compounds, a farmstead, a hill in the east with four rings of
terrace walls, olives on the steps and the watch tower on top, a stone
pine wood, cypresses along the lane, macchia, a vineyard and a stubble
field; markers `village`, `church`, `terraces`, `farm` and the supply
points `supply_square`, `supply_hill`, `supply_farm`. Pictures: `just
med-shots <prefix>`.

### Desert village (prompt 059)

`cli gen-village` (`crates/cli/src/gen_village.rs`, `just gen-village`)
writes `data/maps/desert_village`: 800 m, biome `desert`, four starts in
two teams (team 0 south at (∓90, 330), team 1 north; a two-player match
uses players 0 and 1, diagonally opposite). Low dunes with loose sand on
the crests, flat ground in the village, at the oasis and the post. A
graded piste (road) runs north–south through the village square (48 m,
packed earth) with the mosque on its west side, four shop rows with
market stalls and a well; about 130 walled courtyard compounds fill the
village (radius 165 m), placed by the editor's village brush. A field
track leads west to an **oasis** (a pond of shallow water in a 2.4 m
hollow, sand banks, a dense palm grove, bushes, a well and a gardener's
yard) and east to the walled **police post** (fort). Palms stand in the
yards and lanes, thorn bushes and rocks in the open. Markers `village`,
`oasis`, `police_post` and the supply points `supply_square`,
`supply_well`, `supply_fort`. A test generates it twice (same files) and
checks starts, compounds, landmarks and palms; `just map-check
desert_village` passes. No real place names.

**Compounds** (`data/compounds.toml`, `editor::compound`): a compound is a
group of ordinary map objects – a house with its walled yard, gate and yard
props, or a landmark (mosque with a low wall, police post with its yard,
shop row with stalls). The yard wall is laid out from the yard size in
3 m segments with corner piers and one gate segment; pieces inside the
compound's buildings are left out (the house wall closes the yard).
Stamps turn in steps of 90°. The simulation never sees a compound, so
compounds are not a rule and not hashed. The **village brush** packs the
compounds marked `village` into its circle in rows: 2–4 m alleys between
the yards of a row (infantry; mud walls stop vehicles, not infantry) and
8 m lanes between the rows (tanks), random compounds and turns (gates
mostly to the lanes), houses 10 % damaged and 5 % ruined, 8 % of the wall
segments broken; never on tracks, roads or water or over existing objects;
deterministic from the editor's seed.

### Apartment block quarter (prompt 078)

`cli gen-blocks` (`crates/cli/src/gen_blocks.rs`, `just gen-blocks`)
writes `data/maps/city_blocks`: 400 m, biome `desert`, flat in the
quarter. Two east-west streets (y = ±44 m) and a north-south cross street
(x = 0), all 16 m wide (four 4 m path cells: two tanks pass each other),
packed earth (`dirt_track`). Eleven blocks face the streets with their
entrance side: in the middle band long blocks and blocks back to back
with a walled courtyard between them (mud-brick walls with 6 m gates, two
low houses, a well, palms), a terrace of two tenements (`env_block_town`,
gable to gable) with two blocks behind them, and an outer row on each
side; gaps of at least 12 m between blocks lead into the courtyards.
Starts at (0, ±165), markers `blocks` (quarter center) and `town_square`.
A test generates it and checks with the path grid that tanks reach both
ends of both streets and every courtyard and infantry every courtyard;
`just map-check city_blocks` passes. No tests, AI tournaments or
benchmarks use this map. Pictures: `just block-shots`, `just
block-fight`.

**For map generators (prompts 079, 081):** catalog ids and sizes
(length along the heading × width, the entrance side is the model's +X):

| id | Box (m) | Height | Entrances | Notes |
|---|---|---|---|---|
| `env_block_desert` | 24 × 12 | 14.2 m | one, +X, canopy 1.2 m | flat roof; the canopy and a 0.3 m apron are inside the box |
| `env_block_desert_long` | 40 × 13 | 17.1 m | two, +X, canopies | balconies on −X inside the box |
| `env_block_town` | 30 × 13 | 20.0 m | two doors and a carriage passage (middle, 3 m) on +X, the passage runs through to −X | blind gables at ±Y: stand in rows gable to gable (centers one length apart) |

- **Rotation:** heading `h` turns the entrance side (+X) to the map
  direction `(cos h, sin h)` (`MapObject::axes`, right axis): 0 = east,
  90 = south (+y), 180 = west, 270 = north. Put blocks parallel to the
  streets, entrance to the street, the box 1-4 m from the street edge.
- **Variants:** `Intact`, `Damaged`, `Ruin` (the destruction stages; a
  placed `Damaged` starts damaged, `Ruin` destroyed). Same box for all.
- **Paths:** the box blocks everybody, so leave gaps of at least 8 m (two
  path cells) for infantry and 12 m for tanks between blocks to reach
  courtyards; the carriage passage of `env_block_town` is a picture, not
  a way through (the box is closed).
- **Occupation:** capacity 24 / 36 / 36 soldiers (`data/infantry.toml`),
  so a block holds two to four squads.
- **Budget:** 3 000-4 800 triangles per block and about 20 draw calls; a
  city of 100 blocks adds about 0.4 M triangles in view (see
  ARCHITECTURE.md, measurements).

### Large city (prompt 079)

`cli gen-city` (`crates/cli/src/gen_city.rs`, `just gen-city`, options
`--seed`, `--biome`, `--name`, `--out`) writes `data/maps/city_large`:
3 km × 3 km, biome `winter` with default weather `snow` (`--biome forest`
or `desert` gives the same layout without snow drifts, with a few mud
patches instead), four starts in two teams (team 0 south at
(∓250, 1100) local, team 1 north; a two-player match uses players 0 and
1, diagonally opposite, 2.26 km apart). No real place names.

**Symmetry.** Street network, squares, supply points, strongpoints,
dumps and starts are point-symmetric about `CENTER` = (1, 1) m, the
center of the path cell next to the map center (path cell center lines
lie at `-1499 + 4 k` m on this map), so every street axis lies on a path
cell center line in both halves. All coordinates below are local, around
that point. Building slots are mirrored too (the same footprint turned
by 180°); building kinds of the two square landmarks (church south, town
hall north), damage stages (drawn separately per half, the same count),
courtyard contents, houses, gardens and woods differ.

| Zone | Extent | Content |
|---|---|---|
| Center | the four cells around the square | paved square 80 × 60 m where the two main streets cross; church (south-west) and town hall (north-east) facing it; the largest blocks (40 m long) along the main streets |
| Block quarter | to 360 m (Chebyshev) | street grid of 120 m: main streets on the lines 0 and ±240 (16 m wide), side streets on ±120 and ±360 (12 m); each 106 m cell is a ring (one block per side, open corners, a small block in the courtyard), rows (three rows of blocks about 25-30 m apart), an angle (an L of two blocks, two single ones, one in the middle) or a terrace (three tenements gable to gable, two opposite, one between), with trees, a shed, firewood, crates and now and then a stone wall in the courtyard; town houses with gardens in the corner cells; per half a park (trees on a 13 m grid, a cross of paths) and a warehouse quarter (four warehouses, an ammunition and a fuel dump, crates and barrels); trees every 16 m along the main streets |
| Suburb | to 660 m, houses within 780 m of the center | 12 m streets: the grid lines continued, a square ring at 520 m and a chamfered ring at 660 m; farm, brick, stone and log houses on plots with gardens (firewood or hay, bare fruit trees, a wooden fence), houses facing the block quarter's edge streets, orchards between the streets |
| Land | to the edge | gentle hills and value noise (relief about 14 m; flat within 780 m of the center, blending in over 240 m), snow drifts (terrain `snow`) in the open, the two main streets as 10 m country roads to all four edges, the avenues ±240 as 8 m roads to the bypass, an 8 m bypass ring at 950 m (corners cut at 700 m), field tracks with hedgerows, three farmsteads per half, haystacks, woods mostly beyond 1 km, single trees |

**Routes.** Three independent north-south routes through the city (the
main streets −240, 0, +240, each 16 m and straight from the suburb ring to
the suburb ring) plus the bypass west and east; the same east-west. A
test checks that tanks reach the north start from the south start along
each of the five corridors alone (everything else in the middle band
closed), that every grid crossing is reachable for tanks and every cell
of the block quarter for infantry. Blocks stand 4 m behind the street
edge, so opposite fronts are 20 m (side streets) or 24 m (main streets)
apart; within a cell blocks keep 20-30 m and corner openings of at least
12 m.

**Supply points** (8): `supply_square_south` and `supply_square_north`
both on the square (holding the square pays twice: the most valuable
place without a new rule), and per half `supply_warehouses_*` (the
warehouse yard), `supply_crossing_*` (avenue × inner suburb ring) and
`supply_farm_*` (a farmstead between suburb and bypass). Markers for
tools and shots: `town_square`, `park_*`, `warehouses_*`, `crossing_*`,
`farm_*`, `strongpoint_*`, `block_edge_*`, `suburb_*`, `main_street_*`,
`side_street_*`, `start_*`, `bypass_west`, `bypass_east`, `fire_start`
(a ring cell for `just fire-bench 40 6000 city_large`).

**Starts:** 60 m flat and free around each start, a field track to the
bypass and one joining the two starts of a team; a supply dump (two
ammunition stacks, two fuel dumps, 14 m apart) 85 m in front of each,
as on `town_small`.

**War damage:** about every eighth city building (blocks, church, town
hall, warehouses) starts `Damaged` and every twentieth as a `Ruin`, the
same number in both halves; houses 10-15 % damaged or ruined. A trench
strongpoint (`strongpoint_south` / `_north`, prompt 052) on open ground
between suburb and bypass is the ring-shaped earthwork. Craters cannot
be a starting state of a map (they are made by shells in a match).

A test generates the map twice (bit-identical files) and checks the
counts (at least 100 blocks and 300 houses, one church, one town hall,
eight warehouses, eight supply points), the symmetry of the street
network, starts and supply points, equal damage per half and the routes.
`just map-check city_large` passes. Pictures: `SHOT_SET=land just
terrain-shots <dir> city_large` adds zone, start and street views to the
supply point views (`city_compare` is the view of the block quarter with
the suburb behind it). Measurements: [PERFORMANCE.md](PERFORMANCE.md#large-city-prompt-079).

Open: a summer version (`--biome forest`, a second run), a desert city of
the flat-roofed blocks, a river with bridges, a station and tracks, a
factory site, new buildings (school, cinema, water tower), street
fighting as a rule (barricades, sewers, fighting inside a house, storeys),
a shot of this map in the demo video, a picture preview of maps in the
setup screen (no map has one).

### Maps from real geodata (prompt 081)

`tools/geo_import.py` (Python 3, standard library only) builds a map in
the format above from an OpenStreetMap extract and a free elevation model
(or an official terrain model in UTM tiles, prompt 114).
`just gen-geo harbor_city` writes `data/maps/harbor_city/` (and
`just gen-geo brick_quarter` the second site, prompt 112,
`just gen-geo coastal_heights` the third, prompt 113,
`just gen-geo dune_coast` the fourth, prompt 114,
`just gen-geo river_crossing` the fifth, prompt 116,
`just gen-geo rhine_bridge` the sixth, prompt 118,
`just gen-geo landing_gulf` the seventh, prompt 121,
`just gen-geo castle_rock` the eighth, prompt 127);
`just gen-geo harbor_city --report DIR` also writes pictures of the stages
(`geodata.png` the OSM data before simplification, `stage1.png` heights
and terrain, `stage1_grid.png` with 100 m lines, starts and markers,
`stage2.png` with buildings and trees). `just gen-geo-check` (part of
`just check` and CI) generates the map twice in two processes, compares
the files byte for byte and their content with the committed map. One run
takes about a minute.

**A site** is a folder `assets-src/geo/<site>/` with three files:

| File | Content |
|---|---|
| `site.json` | the description: sources (bounding box, Overpass query, URLs, retrieval dates), frame (center, bearing of the map's x axis, size), elevation filters, coast, road classes and widths, areas, buildings (catalog classes, districts with estimated storeys, limits), green, starts with their pads, markers |
| `osm.json.gz` | the OSM extract reduced by `geo_import.py extract`: geometry in 1e-7 degrees and only the tags the importer reads (`building`, `building:levels`, `height`, `highway`, `tunnel`, `bridge`, `layer`, `covered`, `oneway`, `area`, `natural`, `landuse`, `leisure`, `man_made`, `floating`, `water`, `intermittent`, `junction`, `start_date` (since prompt 112), and `amenity` for places of worship and town halls). Names, addresses, house numbers, ids and every other attribute are dropped when reading. |
| `dem.json.gz` | a crop of the elevation model in centimeters with its georeference |

Both data files are small (`harbor_city`: 1.4 MB and 80 KB;
`brick_quarter`: 2.1 MB and 46 KB) and live in Git LFS, so the
map can be regenerated without a network. To fetch them again (or for a
new site): run the Overpass query of `site.json` once against
`osm_endpoint` (any HTTP client, no personal data in the request), download
the Copernicus DEM tile of `dem_url`, then
`python3 -I tools/geo_import.py extract assets-src/geo/<site>/site.json --osm RAW.json --dem RAW.tif`
(several answers and neighbouring tiles may be given: `--osm A.json B.json --dem T1.tif T2.tif`).
Keep the raw downloads outside the repository (`build/`).

**Determinism:** floats only with `+ - * /` and `sqrt` (exactly rounded),
own series for sine, cosine and arctangent, a fixed random stream
(`xorshift64*`), fixed iteration orders, integer output. PNGs are
compressed with zlib; the check compares their decompressed content, so a
different zlib build cannot fail it.

**Pipeline** (stage numbers of prompt 081):

1. *Frame:* an equirectangular projection around the center with the
   WGS 84 meters per degree, turned so the map's +x axis points to
   `x_axis_bearing_deg` (`harbor_city`: 37°, along the coast, sea in the
   south); 2 m samples.
2. *Elevation:* the Copernicus DEM is a surface model (roofs, tree tops).
   Per DEM pixel the mean height of the OSM buildings over its ground is
   subtracted (`height`, else `building:levels` × 3.2 m + 1 m, else
   15 m), then a 3 × 3 median and a grey opening (5 × 5 pixels, keeping
   the surface within 3 m of the opened ground) remove what is left of
   buildings and trees; bilinear to 2 m and two box blurs of 18 m.
3. *Coast:* coastline ways as walls, flood fill from `sea_seeds_m`; solid
   piers, breakwaters and quays (areas, not floating) added as land; water
   and land narrower than 8 m removed (morphological opening: moles,
   jetties, slots), basins cut off by that closed, a majority pass smooths
   the edge. Sea bed by rings from the shore: -0.8 m next to land, 0.35 m
   deeper per ring, at most -6 m; terrain `deep_water`, a seam of
   `shallow_water` (3 rings) and `sand` only at beaches; land next to the
   water at least 1.2 m (quays: an edge), all land at least 1 m.
4. *Roads:* the carrying network: motorway to residential and living
   streets (8–14 m by class, `road`) and tracks (6 m, `dirt_track`);
   tunnels, covered ways and ways below ground, steps, foot, cycle and
   pedestrian ways, service roads (drives, parking aisles) and the race
   circuit lines are dropped; a bridge that crosses another road is dropped
   (the lower road stays); dead ends under 25 m and fragments under 80 m
   go; lines simplified (Douglas-Peucker, 4 m). On the ground: every
   sample takes the height of the nearest center line (which follows the
   blurred ground along the road), so the bed is level across; parallel
   carriageways and junctions are closed into one surface (gaps up to
   12 m); the bed is smoothed over road samples only; banks of 40 % beside
   it reach 14 m, and where the slope is steeper the last 4 m blend back
   into it. Pedestrian squares are painted `road` without levelling.
5. *Pads* (starts): flat at their mean height within 34 m, blended over
   30 m.
6. *Areas:* only areas of at least 1 500 m²: beaches `sand`, scrub and
   heath `tall_grass`.
7. *Buildings:* footprints (without `roof`, `construction` and
   underground) are rasterized; touching ones are merged into blocks
   (8-connected), sports pitches and stadium fields stay free. Blocks
   smaller than the first step of `min_area_steps_m2` are dropped; the
   step rises until at most `max_buildings` stand. Per block: the main
   direction from the length-weighted edge directions (modulo 90°), the
   height from the tallest tagged footprint or the district's estimate
   (`levels` for small and large blocks), a class by height (tower ≥ 24 m,
   block ≥ 14 m, town ≥ 9 m, villa) or by type (church, public building,
   industrial or port ground), then rows across the block (8 m apart) filled
   along its length with the class's catalog buildings (largest first). A
   box must cover the block to 45 %, keep 4 m (one path cell) off roads,
   so no building narrows a road for tanks, stay off water, other
   buildings and reserved places (80 m around starts, 12 m around supply
   points) and stand on at most 10 m of fall; otherwise it is shifted
   across (±2, ±4 m), taken smaller or the row moves on. 2 % of the
   buildings are ruins, 6 % damaged.
8. *Building pads:* where the corners of a house differ by more than
   0.6 m its ground (box + 0.5 m) is levelled at the center height,
   without cut or fill around it; a pad that would cut a way (the open path
   cells within 12 m must stay connected as before, on the heights as
   stored) is left out. Then every building that cuts off a part of the
   ground that was connected before (at least 500 path cells) is removed.
   The check emulates the simulation's path grid (`sim::path`: 4 m cells,
   |dx| + |dy| over the height patches, 60 %), so it agrees with
   `map-check`.
9. *Paving:* town ground within 6 m of the buildings becomes `road`
   (districts marked `garden` keep their grass).
10. *Green:* woods 8 m apart (pines, oaks), parks 14 m (palms,
    broadleaf, pines, bushes), scrub bushes and pines 18 m, tree rows a
    tree every 9 m (palms in the lower town), hedges along gardens and
    parks in runs of 30 m with 9 m gaps; trunks keep 1.5 m off roads,
    buildings and water.

Not in the game and therefore dropped: tunnels, bridges and roads above
roads, steps and lanes under 8 m (vehicles; infantry walks the open
ground), floating pontoons, ships, cranes; real building shapes (catalog
models with fixed sizes stand in), landmarks and modern buildings (towers,
stadium stand, halls). See prompt 081, section 11, for what would be
needed.

**Reachability** of any map: `just map-reach <name> [picture.png]` (`cli
map-reach`) uses the simulation's path grid and prints the land open to
vehicles, to infantry only and to nobody (too steep or edges, buildings),
the connected parts, the part every start and marker lies in, and the
path lengths of a tank and a rifle squad from every start to every supply
point; the picture has one pixel per 4 m cell.

**A second site:** copy `site.json`, set the bounding box, query and
frame, fetch and extract the sources, set seeds and districts, then adjust
starts, pads and markers with the `--report` pictures (`stage1_grid.png`)
and `just map-reach` until `just map-check` passes. Values in `site.json`
are guide values of the site, not rules.

#### `harbor_city` ("Hafenstadt")

3.6 km × 2.4 km (1 801 × 1 201 samples), biome `mediterranean` since
prompt 120 (before `forest`), heights -6 … 673 m (11 mm steps). The terrain,
coast, harbors and the road network follow today's place named in
[SOURCES.md](SOURCES.md#maps-from-real-geodata-prompt-081) (the name is
not used in the game): the rock with the old town between two harbors,
the flat reclaimed land in the west, the town rising up the slope to the
hinterland. Four starts in two teams at the ends of the coastal strip
(team 0 west at (-1470, 540) and (-1290, 800), team 1 east at
(1560, 720) and (1320, 470)), each levelled 34 m around with 80 m kept
free of buildings and trees.

What the simplification kept (`just gen-geo harbor_city`, stage pictures
with `--report`):

| Data | OSM in the map | In the game |
|---|---|---|
| Roads | 235.5 km of ways | 82.3 km of 878 roads and tracks (2 835 instead of 8 233 points); dropped: 85.5 km foot, cycle and pedestrian ways, 34.6 km service roads, 19.8 km in tunnels or covered, 10.2 km of steps, 1.0 km race circuit lines, 0.4 km bridges over roads, 0.7 km short dead ends, 0.2 km fragments; parallel carriageways and junctions closed (7.3 ha) |
| Coast | 643 coastline points | 7 271 coast samples (2 m); narrow water and land removed, net 0.2 ha more land |
| Buildings | 5 862 footprints | 2 842 blocks after merging; 397 of at least 700 m² got 1 455 buildings (659 shifted, 564 taken smaller, 48 removed to keep ways open, 21 blocks without room); 1 224 levelled pads, 61 left on the slope |
| Areas | 291 land use, leisure and natural areas of the kinds read | 146 of at least 1 500 m² (51 parks and gardens, 47 woods, 17 sports grounds, 12 scrub, 12 port or industrial, 7 beaches) and 13 squares; 76.6 ha of town ground paved |
| Green | – | 9 633 trees, 500 palms, 3 741 bushes, 1 354 hedge pieces |

Buildings per district (`site.json`, `districts`; blocks / buildings /
removed): rock 18 / 183 / 0, west flats 50 / 163 / 0, harbor 18 / 66 / 0,
east shore 77 / 348 / 0, slope town 189 / 474 / 5, hinterland 45 / 221 /
43. Kinds: 534 town houses, 331 tenement blocks, 120 + 56 flat-roofed
blocks, 271 + 62 flat houses, 36 stone and 27 brick houses, 10 churches,
6 town halls, 2 warehouses.

Reachability (`just map-reach harbor_city`): of 7.0 km² of land 56 % is
open to vehicles and infantry, 2.7 % to infantry only (woods, hedges),
33.7 % to nobody (steeper than 60 %, quay edges) and 7.6 % is covered by
buildings; 82 % of the open ground hangs together, the rest are terraces
and walled-in plots. Every start and supply point lies in that main part
for both classes.

Supply points in pairs, balanced by path length (vehicles / infantry, m,
from the nearer start of each side):

| Point | Place | West | East |
|---|---|---|---|
| `supply_harbor_west` / `supply_harbor_east` | quay on each side of the main harbor | 1 282 / 1 164 | 1 265 / 1 223 |
| `supply_rock` / `supply_upper_east` | square on the rock / upper town east | 1 610 / 1 328 | 1 439 / 1 401 |
| `supply_west_hill` / `supply_square_east` | hill above the west flats / square in the east town | 1 075 / 901 | 1 127 / 1 116 |
| `supply_hinterland` | hinterland above the town (contested) | 2 996 / 2 675 | 2 498 / 2 370 |

Every point lies where vehicles get to. The hinterland is reached over
the east side (about 500 m shorter for vehicles, 300 m for infantry);
over all seven points the east is about 630 m shorter by vehicle and the
west about 40 m shorter on foot [provisional]. There is a vehicle route
between the sides along the coast and through the town. Markers for tools
and shots: `harbor`, `rock`, `west_flats`, `square_east`, `beach_east`,
`upper_west`, `upper_east`, `west_hill`, `hinterland`, `start_west`,
`start_east`, `blocks` (for `just objects-bench harbor_city
--blocks-bench`). Pictures: `SHOT_SET=land just terrain-shots <dir>
harbor_city` adds comparison views from the sea, the quarters, houses on
the slope and a harbor street to the supply point views. Measurements:
[PERFORMANCE.md](PERFORMANCE.md#harbor-city-prompt-081).

**Prompt 120: Mediterranean.** `site.json` names the biome
`mediterranean`; the importer then builds the Mediterranean family and
plants (see "Mediterranean village (prompt 120)"): 1 498 buildings (696
corner row houses, 14 row houses, 84 village houses, 256 casali, 7
churches with campanile, 4 town halls, 435 blocks and 2 warehouses as
before), 5 534 stone pines, 4 220 olives (2 354 of them in the 13
orchards as olive groves), 1 896 cypresses, 313 palms, 3 534 macchia
shrubs and 1 349 field-stone garden walls instead of hedges. The
smallest built block rose from 700 to 1 000 m² (the new houses fill the
blocks more densely, the 1 600 building cap). Reachability afterwards: 56.9 %
open to vehicles and infantry (before 56.0), 2.8 % infantry only, 6.7 %
covered by buildings (7.6); largest part 82.0 % (81.7); every start and
supply point stays in it, path lengths change by at most 180 m
(`supply_harbor_east` from start 0: 2 303 → 2 485 m by vehicle). AI
tournament `--a hard --b normal --games 12 --max-ticks 30000`: before
33 % / 8 % wins, 7 timeouts; after 33 % / 58 %, 1 timeout (a small series:
the new trees and houses change sight and paths). Pictures before/after:
`just harbor-shots <prefix>`. No vineyards in the site's data. Since
prompt 202 the scrub holds 2 979 macchia shrubs, 372 prickly pears and 172
agaves.

Open: buildings shaped from footprints, landmark models, terrace walls
on the slopes from the importer, tunnels and stairs, ships, other sites.

#### Options of the second site (prompt 112)

`brick_quarter` needed a few site options; all of them are off unless a
`site.json` sets them, so `harbor_city` regenerates bit for bit as before
(`just gen-geo-check`).

| Option | Effect |
|---|---|
| `extract --osm A.json B.json`, `--dem T1.tif T2.tif` | several Overpass answers (elements read once) and neighbouring DEM tiles (a mosaic in the pixel frame of the first; the site crosses 74° W) |
| pier multipolygons | relations tagged `man_made=pier`/`quay`/`breakwater` (not floating) are land like pier ways (`osm_query_extra` fetches them) |
| `elevation.clamp_m` | the ground per DEM pixel is held within [lo, hi] m before the blur: in a dense city the surface model is unreliable (tall towers over 30 m pixels, subtracted too deep) |
| `areas.skip_raised`, `areas.built_before_year` | areas on a `layer` above the ground (a park on a viaduct or a pier, roof gardens) and areas with an OSM `start_date` of that year or later are not read |
| `buildings.max_tagged_height_m`, `buildings.built_before_year` | a footprint taller than this, or with a later `start_date`, counts as untagged: the district's estimate stands there (the town of 1944) |
| `buildings.layout: "perimeter"` | street walls instead of rows across the block (below) |
| district `paved`, `skip_blocks` | the district's land is paved (`road`) without parks, woods or pitches; its OSM blocks get no buildings |
| `sheds` | lines of warehouses (`from_m`, `to_m`, `kind`, `gap_m`), length along the line, kept off roads (4 m) and 1 m off water and buildings, shifted across up to 9 m |
| `green.courtyard_spacing_m` | trees (oak, beech, birch) and bushes in the courtyards of perimeter blocks, 4 m off the houses |

**Perimeter blocks:** per merged block the main direction gives a frame
(long axis u, short axis v); in 2 m slices the block's real edge is known
on all four sides. Rows of catalog buildings walk along each side (both
long sides, then the two ends), every house at the innermost edge of its
stretch, so skewed and triangular blocks are followed in steps, with the
street facade (+X) outwards; the class comes from the footprint 5 m inside
the edge (its height after the 1944 rules, church, public building,
industry), else from the block, and the class's models are tried from a
random first one so rows mix. Houses stand 1 m apart (`building_gap_m`);
after every 90 m of row a passage of 8 m lets infantry into the courtyard
(`passage_every_m`, `passage_m`); a house that does not fit at the edge is
moved inwards by up to 4 m. Roads keep 4 m (one path cell) as before.

#### `brick_quarter` ("Backsteinviertel")

3.2 km × 2.2 km (1 601 × 1 101 samples), biome `forest`, heights -6 …
17.7 m (1 mm steps). The quarter of the place named in
[SOURCES.md](SOURCES.md#maps-from-real-geodata-the-brick-quarter-prompt-112)
as it stood around 1944, simplified like `harbor_city`: the frame is
turned to 29° so the avenues run across the picture (and along the 4 m
path grid); the river's shore runs at about 24° to them, so the water is a
wedge in the north-west corner (0.94 km², widest in the south) with the
quays and piers of the southern half; north of about the middle the frame
ends on land. The old irregular street net in the west and middle, the
grid in the north and east. Four starts in two teams at the ends: team 0
south at (-1450, -60) (quay) and (-1420, 600), team 1 north at
(1222, -884) (a college close) and (1508, 503) (a square), each levelled
34 m around, 80 m kept free of buildings and trees.

Buildings (prompt 202): the quarter's own models instead of the first
stand-ins: brick tenements with fire escapes (`env_block_tenement`),
brownstone row houses (`env_house_brownstone`), lofts with cast-iron
fronts (`env_loft_iron`), quay warehouses along the bulkhead and on
industrial ground (`env_warehouse_quay`), the large church
(`env_church_large`) beside the village church, and a memorial arch
(`env_arch_memorial`, `landmarks`) 60 m north of the square's marker. The
narrow brownstones raise the count from 5 628 to about 8 100 buildings;
measured over the quarter (`just objects-bench brick_quarter`, M1 Max,
1280 × 720) before / after: overview 72.1 / 71.6 FPS (6 648 / 7 564 draw
calls), village view 88.8 / 91.6 FPS.

Heights: the surface model is a mess in the dense city (towers of the
2010s over 30 m pixels; subtracting today's building heights leaves pits
down to -39 m, not subtracting them leaves humps of 45 m). The ground is
the roof-subtracted model opened over 9 × 9 pixels, held within 2–18 m
and blurred over 50 m three times: a gentle rise from the river (2 m) to
the east (about 17 m), no street steeper than a few percent
[provisional].

The state of 1944: footprints taller than 45 m or with a `start_date`
from 1946 on get the district's estimate (the NYC footprint years were
not used, see SOURCES.md); areas on viaducts and piers (the park on the
elevated freight line, a park pier of 2021, roof gardens) and areas made
later are dropped; the waterfront district is paved quay with sheds along
the bulkhead and on three piers instead of today's riverside park; today's
footprints there (later buildings) are not used. The elevated highway
over the shore street and the freight line on stilts existed in 1944 but
cannot be built (no objects over roads); the elevated railways over the
avenues were gone by 1940.

What the simplification kept (`just gen-geo brick_quarter`, stage
pictures with `--report`):

| Data | OSM in the map | In the game |
|---|---|---|
| Roads | 392.8 km of ways | 123.5 km of 1 357 roads (2 794 instead of 7 304 points), 8–20 m wide (side streets 10 m, avenues 18 m, the shore street 20 m); dropped: 253.7 km foot, cycle and pedestrian ways (sidewalks), 7.7 km service roads, 7.2 km in tunnels, 0.6 km steps, 0.1 km under construction; carriageways and junctions closed (2.0 ha) |
| Coast | 118 coastline points (plus pier multipolygons) | 2 506 coast samples (2 m); piers added as land (8.8 ha), narrow piers and slots removed |
| Buildings | 8 218 footprints | 770 blocks after merging; 652 of at least 400 m² got 5 574 buildings in street walls (885 moved inwards, 11 blocks without room, none removed to keep ways open), plus 54 sheds on the quays and piers; 842 levelled pads, 25 left out |
| Areas | 2 677 land use, leisure and natural areas of the kinds read (after dropping 102 raised and 32 later ones) | 129 of at least 1 500 m² (102 parks, 21 pitches, 4 industrial, 2 woods) and 128 squares; 18.6 ha of waterfront and 301 ha of town ground paved |
| Green | – | 769 trees (parks, courtyards), 436 bushes, 498 hedge pieces |

Buildings per district (`site.json`, `districts`; blocks / buildings):
waterfront 4 / 0 (+ 54 sheds), market 14 / 143, SoHo 190 / 1 398, Chelsea
122 / 1 345, east of Fifth 167 / 1 177, West Village 102 / 872, Village
53 / 639. Kinds: 2 519 town houses, 2 262 tenement blocks, 717 brick
houses, 59 warehouses, 39 churches, 32 town halls.

Reachability (`just map-reach brick_quarter`): of 6.10 km² of land
(0.94 km² water) 66.9 % is open to vehicles and infantry, 0.7 % to
infantry only (park hedges, courtyard trees), 0.4 % to nobody (quay
edges) and 32.0 % is covered by buildings; 98.6 % of the open ground
hangs together (the passages lead into the courtyards; the rest are
closed small yards). Every start and supply point lies in that main part
for both classes.

Supply points in pairs, balanced by path length (vehicles / infantry, m,
from the nearer start of each side):

| Point | Place | South | North |
|---|---|---|---|
| `supply_square` | the big square at the end of the avenue (contested) | 1 639 / 1 532 | 1 509 / 1 501 |
| `supply_pier_south` / `supply_market_north` | the pier with three sheds / the market quarter at the north end of the quay | 1 026 / 1 012 | 966 / 900 |
| `supply_triangle_south` / `supply_triangle_north` | two triangular places of the old street net | 1 448 / 1 401 | 1 620 / 1 500 |
| `supply_east_south` / `supply_east_north` | a crossing south of the old net / the square at the east edge | 876 / 868 | 809 / 736 |

Over the four rows the north is 85 m shorter by vehicle and 176 m on foot
[provisional]; every point lies where vehicles get to. Vehicle routes between the sides: the shore street (west), the
avenues through the middle and the broad diagonal and the avenues in the
east, three separate axes. Markers for tools and shots: `square`,
`waterfront`, `start_south`, `start_north`, `blocks` (for `just
objects-bench brick_quarter --blocks-bench`), `west_quarter`,
`east_quarter`, `north_quarter`, `south_quarter`. Pictures: `SHOT_SET=land
just terrain-shots <dir> brick_quarter` adds the quarters, street walls
from the game camera's height and a street at 35 m. Measurements:
[PERFORMANCE.md](PERFORMANCE.md#brick-quarter-prompt-112).

Open: own models (brownstone row house, tenement with fire escapes,
cast-iron loft, quay warehouse, the arch on the square, churches);
buildings shaped from footprints; the elevated highway and the freight
line on stilts; hiding buildings in front of the camera (see the
observation in PERFORMANCE.md); the 1944 piers and sheds where today's
data have none (most of the shore north of the frame's middle lies
outside it); other parts of the island (towers over 100 m).

#### Options of the third site (prompt 113)

`coastal_heights` needed a few more site options; as before all are off
unless a `site.json` sets them (`harbor_city` and `brick_quarter`
regenerate bit for bit, `just gen-geo-check`).

| Option | Effect |
|---|---|
| `sources.extra_tags` | tags `extract` keeps besides the usual ones (here `historic`, `military`, to know batteries and bunkers) |
| `coast.lakes_min_m2` | closed `natural=water` areas of at least this size (not intermittent) are water too, with the sea bed rings of the coast (a lagoon behind a beach) |
| `roads.skip_polygons_m` | ways with more than half their points inside one of these polygons are dropped (streets built after 1944) |
| `roads.drop_bridges_over_water` | bridges with at least 30 % of their line over water are dropped (a strait the game cannot span; the road ends at the shore) |
| `roads.extra` | tracks or ramps of the site (`pts_m`, `width_m`, `terrain`), added after the simplification (none needed here) |
| `buildings.skip_tags` | footprints with one of these `[key, value]` pairs are not read (batteries, bunkers, ruins of later works) |
| `fortifications` | field works at given places (`works`: `at_deg`, `facing_deg` compass, `source`): a `fort_bunker_mg` at the nearest free spot (rings up to 15 m), `trench_sections` trench pieces `trench_ahead_m` in front of it across the facing, a sandbag position on each side; nothing on roads, water, buildings or reserved places. Prompt 202: a work may name its own `object` ([catalog id, variant]: `fort_casemate_gun`, `fort_coast_gun`, `fort_battery_concrete`, `fort_fire_control`); it is searched a free spot up to 40 m away, trenches and sandbags move out by its size, and the ground under it is levelled like under a building |
| `green.scrub_spacing_m: 0` | scrub and heath stay tall grass without trees or bushes |

**Sight from the heights:** `just map-sight <name> [picture.png]` (`cli
map-sight`) computes, with the simulation's viewshed (`VisionGrid::sight_from`:
ground, solid objects, forest, the downhill bonus of prompt 060), what an
observer 2 m above the ground sees from every supply point and every gun
position (markers `height_*`): the area, the part of it 20 m or more below
the eye, the cells of that part on the side towards each team's enemy (the
half-plane in front of the point, seen from the mean of the own starts)
and the markers in sight; then, per start, the gun positions a vehicle
(the tank size class, which trucks with a towed gun share) reaches and
that look down into a valley towards the enemy (at least 100 such cells,
0.64 ha). The picture has one pixel per 8 m vision cell.

#### `coastal_heights` ("Küstenhöhen")

6.0 km × 3.4 km (3 001 × 1 701 samples, 25.5 MB in memory), biome
`forest`, heights −12 … 334 m (6 mm steps). The headlands of the place
named in
[SOURCES.md](SOURCES.md#maps-from-real-geodata-the-coastal-heights-prompt-113)
around 1944, simplified like `harbor_city`: grass ridges up to 334 m (the
north edge; the south ridge 260 m, the north ridge 245–287 m, the ridge
above the east battery 270 m), the broad valley from the lagoon in the
west to the east end of the valley, a cliff coast with a few beaches along
the strait in the south and the ocean in the west, the fort in the east in
a bowl behind the east ridge, a town in the north-east corner. The frame
is turned to 78° so the coast runs along the bottom of the picture (view
from the water); a strip of 0.25–0.7 km of water in the south and west.
Four starts in two teams: team 0 west at (−2620, −410) (the beach fort)
and (−2140, −180) (north shore of the lagoon), team 1 east at (2710, 300)
(the parade ground of the east fort) and (2760, 540) (the bay shore),
each levelled 34 m around with 80 m kept free.

Heights: the surface model with a light opening (3 × 3 pixels; few
buildings), blurred over 14 m twice instead of 18 m, so ridges, saddles
and valleys stay sharp; the tops are still rounded, so an observer on a
summit sees little of the flanks below (a convex dome hides them, like a
real hilltop without a forward crest). The gun positions (`height_*`)
therefore lie on the forward crests, 30–130 m from the summits, where the
slope drops away towards the valley [provisional]. The sea bed falls from
−1.5 m at the shore by 0.8 m per 2 m to −12 m; cliffs stay as they are
(too steep for anyone); beaches are sand. The lagoon is water (`lakes`).

The state of 1944: the batteries' footprints are not built as houses
(34 footprints skipped: `historic=fort`, bunkers, ruins); instead 15
places of coast batteries inside the frame get a pillbox, three trench
sections and two sandbag positions each, facing the sea (41 trench
sections, 30 sandbag positions). The post-war family housing in the
valley (24 blocks, 7 streets) and the 1950s missile site are left out;
the forts' buildings stand as catalog houses (stone and brick houses,
warehouses; no barracks object exists for maps). The bridge over the
strait is not built: its ways over water are dropped (0.5 km), the
highway ends at the shore of the north anchorage, and the viaduct over
the fort's road is dropped as a bridge over a road. The two tunnels
(single-lane tunnel between the east fort and the valley, highway
tunnel) are left out like every tunnel; vehicles cross between the
sides over the ridge roads (the coast road along the south ridge and the
road from the valley over the saddle up to it).

What the simplification kept (`just gen-geo coastal_heights`, stage
pictures with `--report`):

| Data | OSM in the map | In the game |
|---|---|---|
| Roads | 136.0 km of ways | 70.8 km of 261 roads and tracks (1 625 instead of 5 626 points); dropped: 47.5 km foot and cycle ways (trails are `path`/`footway`; `track` stays as `dirt_track`), 12.0 km service roads, 2.2 km in tunnels, 1.2 km steps, 1.2 km later streets, 0.5 km bridges over water, 0.1 km a bridge over a road, 0.2 km stubs and fragments; carriageways and junctions closed (3.8 ha) |
| Coast | 1 584 coastline points | 10 590 coast samples (2 m), the lagoon and a pond as water |
| Buildings | 1 270 footprints (34 batteries, bunkers and ruins skipped) | 607 blocks of at least 150 m² got 776 buildings (627 in the town in the corner, 149 in the three forts), 24 blocks of later housing skipped; 700 levelled pads, 34 left out |
| Areas | land use, natural and leisure areas | 2 scrub areas (tall grass, 66 % of the map), 6 woods, 16 beaches, 7 parks, 1 pitch |
| Green | – | 3 651 trees (woods and parks only, none on open ridges), 494 bushes, 22 hedge pieces |
| Works | 17 batteries listed | 15 in the frame: 15 pillboxes, 41 trench sections, 30 sandbag positions |

Reachability (`just map-reach coastal_heights`): of 15.97 km² of land
(4.43 km² water) 75.4 % is open to vehicles and infantry, 0.5 % to
infantry only, 23.0 % to nobody (steeper than 60 %: cliffs, the steep
flanks above the coast and along the highway) and 1.0 % is covered by
buildings and objects; 97.3 % of the open ground hangs together. Every
start, supply point and gun position lies in that main part.

Supply points in pairs, balanced by path length (vehicles / infantry, m,
from the nearer start of each side):

| Point | Place | West | East |
|---|---|---|---|
| `supply_valley` | east end of the valley (contested) | 3 233 / 2 857 | 3 136 / 2 772 |
| `supply_south_ridge` | summit of the south ridge (contested height) | 3 610 / 3 290 | 3 527 / 3 376 |
| `supply_north_ridge` / `supply_north_east_hill` | north ridge above the valley / the hill north of the east fort | 1 593 / 1 554 | 2 028 / 1 570 |
| `supply_west_height` / `supply_east_ridge` | height above the west point / ridge above the east battery | 1 393 / 1 339 | 1 196 / 1 061 |

Over the two pairs the east is 230 m longer by vehicle and 260 m shorter
on foot [provisional]; the routes from the east are longer since the
tunnel is missing (everything goes over the ridges).

Gun positions (`height_*`, `just map-sight coastal_heights`; each sees
about 10 ha, 0.6–0.8 % of the land, most of it 20 m or more below; no
point sees much more than its own slopes and the valley below):
`height_north_ridge`, `height_west`, `height_middle_east` and
`height_south_ridge_east` look east, `height_east_ridge`,
`height_south_ridge_west` and `height_middle_west` look west. Towed guns
reach from the west starts six positions with a view into a valley
towards the enemy and from the east starts five (test
`map_sight::tests::coastal_heights_guns_reach_heights_with_sight`). The
supply points on the summits see 2–13 ha.

Markers for tools and shots: `valley`, `south_ridge`, `north_ridge`,
`lagoon`, `fort_west`, `fort_east`, `start_west`, `start_east`.
Pictures: `SHOT_SET=land just terrain-shots <dir> coastal_heights` adds
the coast from the water, the valley, both ridges, the lagoon, the forts
and a gun position at 60 m. Measurements:
[PERFORMANCE.md](PERFORMANCE.md#coastal-heights-prompt-113).

Open: tunnels as map elements; own models for concrete batteries,
casemates, fire control stations and the forts' barracks, coast guns as
fixed playable positions; a dry summer look (yellow grass, coastal scrub)
as a biome; the bridge over the strait and the far shore as scenery;
observers and forward artillery spotting as a rule.

#### A second elevation source: official terrain models in UTM tiles (prompt 114)

The Copernicus DEM (30 m) turns dunes into soft humps. `geo_import.py`
therefore reads an official terrain model with 1 m cells as a second
source, first the **DGM1 of Schleswig-Holstein** (open data, CC BY 4.0;
the other German states publish the same format):

- **Tiles:** 1 km × 1 km in ETRS89 / UTM zone 32N (EPSG:25832) as `x y z`
  text, one point per 1 m pixel center, heights over NHN in meters,
  `-9999` for no data. `extract SITE --osm … --dgm T1.xyz T2.xyz …`
  (instead of `--dem`) reads any number of tiles (`sources.dgm_zone`,
  `sources.dgm_margin_m`).
- **Reduction:** 2 m cells (the map's sample spacing), each the mean of
  its 2 × 2 pixels in centimeters, over the map frame plus the margin
  (100 m); cells farther from the frame stay empty, so `dem.json.gz`
  (format `geo_import dem utm v1`) compresses to 4.2 MB for
  `dune_coast` (2 281 × 2 767 cells) and needs no 16-bit packing.
- **Transformation:** every map sample goes map frame → geographic
  (the exact inverse of the frame's equirectangular projection, so OSM
  and heights share one frame) → UTM (transverse Mercator, Snyder's
  series to the sixth order, only `+ - * /`, `sqrt` and the own sine
  series; against the EPSG Guidance Note 7-2 example 1 cm off). The
  exact transformation runs on a lattice every 16 samples (32 m) and is
  bilinear in between: measured against the exact one at the lattice
  cell centers the error is below 1 mm; one affine map for the whole
  frame would be up to 1.0 m off (`stats.dgm`). The 2 m cells are read
  bilinearly; cells without data count as `elevation.nodata_m`.
- **No subtraction:** the terrain model carries no buildings or trees,
  so the roof subtraction, median and grey opening of the Copernicus path
  are off; one box blur over 6 m (`blur_radius` 1, one pass) only takes
  the 1 cm steps and single pixels out.
- **Water:** the model shows land; over the sea and the tidal flats it
  holds a fill value (about +1.3 m here). Sea and tidal flats come from
  OSM as before.
- **Comparison:** `just gen-geo-compare <site> <copernicus.tif> <x>
  [dir]` (`geo_import.py compare-dem`) draws both reliefs in the same
  colors (`dem_compare.png`, Copernicus above, the terrain model below),
  a profile across the map at `x` (`dem_profile.png`, `.csv`) and prints
  the mean slope and the share of land steeper than 60 % for both.
  Copernicus tiles north of 50° have pixels twice as wide in longitude;
  `extract_dem` reads them now (square tiles as before).

#### Options of the fourth site (prompt 114)

All off unless a `site.json` sets them (`harbor_city`, `brick_quarter`
and `coastal_heights` regenerate bit for bit, `just gen-geo-check`).

| Option | Effect |
|---|---|
| `extract --dgm`, `sources.dgm_zone`, `sources.dgm_margin_m` | the second elevation source above; `generate` picks it by the format of `dem.json.gz` |
| `elevation.blur_radius`, `blur_passes`, `nodata_m`, `lattice_samples` | for the terrain model: box blur, height of cells without data, lattice spacing of the transformation (default 16) |
| `coast.tidal_flat` | water inside OSM `wetland=tidalflat` within `mud_m` of the land becomes mud flat (`mud`, land, from `mud_top_m` at the shore to `mud_edge_m` at its outer edge), the next `shallow_m` stay `shallow_water` (bed at least −0.4 m); widths grow in rounded steps (octagons, not squares) |
| `areas.open_sand` | OSM `natural=sand` and `natural=dune` areas (from `min_area_m2`) are `sand`, over heath and scrub |

#### Long bridges over water (prompt 115)

`site.json` may list `long_bridges` (`river_crossing` does, prompt 116,
and `rhine_bridge`, prompt 118); without the key nothing changes (the other geo
maps regenerate bit for bit). The bridge is given, not detected from OSM:

```json
"long_bridges": [{
  "name": "waal", "axis": "x", "line_m": 497, "start_m": -327, "deck_m": 16.0,
  "pieces": [["env_bridge_steel_approach", "Span30"], ["env_bridge_steel_arch", "Arch244"],
             ["env_bridge_steel_approach", "Span30"]],
  "ramp_grade": 0.12, "crest_half_m": 10, "side_grade": 1.0, "abutment_m": 8, "road_half_m": 5
}]
```

- `axis` "x" or "y" (map axes; turn the frame with `x_axis_bearing_deg`
  so the real bridge runs along one), `line_m` the other coordinate of the
  axis: it must lie on a center line of the 4 m path cells (`-half + 1 +
  4 k`), otherwise the importer stops and names the two nearest lines.
- The pieces follow each other from `start_m` in the positive direction
  (lengths from `BRIDGE_PIECES` in the importer, matching
  `data/objects.toml`) and are written first in `objects.csv`.
- At each outer end an **earth dam** up to `deck_m`: `abutment_m` at
  deck height under the deck end, then falling at `ramp_grade` until it
  meets the ground, crest `crest_half_m` either side of the axis with a
  road (`road_half_m`) on it, sides at `side_grade` (100 %: too steep to
  climb). Where the ground is higher than the dam it stays (the deck then
  rises to it: the deck height comes from the ground at the outer ends).
- OSM ways tagged `bridge` that run mostly inside the bridge corridor are
  not painted (the bridge carries the road). Buildings keep off the dams
  and the ground under the bridge. Roads under the approaches and across
  the dams end there (no underpass): the stats count them
  (`long_bridges[].road_under_or_cut_m2`); route them round the dam ends
  with `roads.extra`.

Tried on a copy of `harbor_city` with a 304 m bridge (Span30, Arch244,
Span30) over the inner harbor (`build/geo115/`, not committed): the map
check passes, tanks reach the deck over the west dam (`map-reach`).

- Prompt 116: `level_high_ends` levels a pad at an outer end whose bank
  is higher than `deck_m` (a town on a terrace, where no dam is built):
  at the ground height of the end, `end_pad_half_m` either side of the
  axis, `end_pad_m` beyond the end and `end_pad_under_m` under the deck
  (kept short: flat ground beside the last metres of the deck let heavy
  tanks try to climb on from the side).

#### `dune_coast` ("Dünenküste")

4.6 km × 3.2 km (2 301 × 1 601 samples, 18.4 MB in memory), biome
`forest` (there is no coast biome), heights −6 … 50.3 m (1 mm steps).
The island of the place named in
[SOURCES.md](SOURCES.md#maps-from-real-geodata-the-dune-coast-prompt-114)
around 1944, simplified like `harbor_city`: the North Sea with a sand
beach along the top of the picture, behind it the cliff and a belt of
dunes 10–30 m high with single tops over 40 m (the highest 50.3 m),
hollows and valleys between them every 50–200 m; the old plateau with
heath, fields and the village in the middle; marsh, meadows and a belt
of mud flats along the tidal flats at the bottom. The frame is turned to
15° so the island runs along the x axis (north to the right). Four
starts in two teams: team 0 south at (−2100, 200) and (−2100, 600)
(fields and heath of the plateau), team 1 north at (2080, 300) and
(1700, 470) (meadow and marsh between the north dunes and the flats),
each levelled 34 m around with 80 m kept free.

**Copernicus against DGM1** (`just gen-geo-compare dune_coast
<tile N54 E008> -486`, profile across the island through the highest
dune, x = −486 m):

![Relief from Copernicus (above) and DGM1 (below)](images/dune_coast/dem_compare.jpg)

![Profile across the island at x = −486 m: Copernicus orange, DGM1 blue; lines every 5 m and every 200 m, y from −1 600 (sea, left) to 1 600 m (tidal flats, right)](images/dune_coast/dem_profile.jpg)

| y (m) | Copernicus (m) | DGM1 (m) |
|---|---|---|
| −920 | 0.9 | 2.3 |
| −880 | 6.3 | 11.6 |
| −840 | 19.7 | 25.9 |
| −760 | 33.0 | 34.6 |
| −680 | 35.1 | 36.5 |
| −640 | 40.3 | 49.1 |
| −600 | 44.8 | 45.0 |
| −560 | 38.6 | 36.5 |
| −480 | 30.8 | 30.7 |
| −400 | 27.6 | 28.6 |

Copernicus rounds the dune belt into a few broad humps: the top is
44.9 m instead of 50.3 m (the dune is 52.5 m by the map), the rise from the
beach to the first dune tops (about 25 m) takes some 120 m instead of
80 m, single dunes and hollows of 50–100 m
vanish. On the land of the map the mean slope is 5.6 % (Copernicus)
against 8.1 % (DGM1); steeper than 60 % are 0.0 % against 0.61 % of
the land: only with the terrain model do the lee sides and the cliff
block vehicles, as the slope rules say. On the plateau both agree within
1–2 m.

What the simplification kept (`just gen-geo dune_coast`, stage pictures
with `--report`):

| Data | OSM / DGM1 in the map | In the game |
|---|---|---|
| Heights | 28 DGM1 tiles (28 M points) | 2 m cells, transformation error < 1 mm, 198 samples without data (at sea) |
| Roads | 96.6 km of ways | 29.5 km of 188 roads and sand tracks (521 instead of 1 007 points); dropped: 46.8 km foot and cycle ways (including the beach crossings), 8.9 km service roads and parking aisles, 10.8 km streets of the neighbouring village's north edge (later, polygon), 0.6 km steps; residential streets as 6 m sand tracks |
| Coast | 90 coastline points | 5 081 coast samples; 93.6 ha of mud flats and 27.6 ha of shallow water inside the tidal flats (OSM `wetland=tidalflat`), deep water beyond |
| Buildings | 846 footprints | 237 blocks in the old village core got 260 buildings (farm, brick and stone houses), 137 blocks outside skipped (holiday houses after 1950); 18 levelled pads |
| Areas | land use, natural and leisure areas | 55 heath and scrub areas (tall grass, 26 % of the map), 12 woods, 8 beaches, 7 parks, 7 pitches; no open sand area large enough (`open_sand`) |
| Green | – | 1 753 trees (woods and parks only, none in the dunes), 307 bushes, 201 hedge pieces |
| Works | none in the frame (one bunker ruin 75 m beyond the north edge) | 10 invented places on dune crests facing the sea: 10 pillboxes, 29 trench sections, 20 sandbag positions |

Reachability (`just map-reach dune_coast`; the picture is the slope
map: red is too steep): of 10.38 km² of land (4.34 km² water) 94.6 % is
open to vehicles and infantry (mud and sand are only slow), 0.7 % to
infantry only (woods), 4.1 % to nobody (the cliff edge, the lee sides of
the dunes, the shore step above the mud flats) and 0.6 % is covered by
buildings and objects; 99.9 % of the open ground hangs together. Every
start and supply point lies in that main part. Besides the main road
along the island, vehicles cross the heath and the marsh along the
flats; the dunes are open to them except at their steep sides.

Supply points in pairs, balanced by path length (vehicles / infantry, m,
from the nearer start of each side):

| Point | Place | South | North |
|---|---|---|---|
| `supply_village` | crossroads in the village (contested) | 2 129 / 1 899 | 2 465 / 2 163 |
| `supply_high_dune` | top of the highest dune (contested) | 2 374 / 2 042 | 2 961 / 2 695 |
| `supply_cliff` / `supply_north_dune` | dune above the cliff / dune in the north belt | 1 860 / 1 360 | 1 223 / 1 082 |
| `supply_heath_south` / `supply_heath_north` | heath in the south / heath north of the village | 918 / 795 | 1 584 / 1 455 |
| `supply_flat_south` / `supply_flat_north` | edge of the flats in the south / in the north | 1 808 / 1 591 | 827 / 829 |

Over all points the north is 29 m shorter by vehicle and the south
537 m shorter on foot [provisional]; both contested points lie a little
nearer to the south. The points on the cliff dune and the north dune lie
20–30 m beside their tops on the highest ground vehicles reach (the tops
themselves are cut off by steep sides).

Sight (`just map-sight dune_coast`, sight 250 m in the game): the
highest dune sees 15.2 ha (10.2 ha of it 20 m or more below), the north
dune 15.3 ha, the cliff dune 8.2 ha, the village crossroads 7.5 ha
(houses), open heath and flats 11–19 ha; inside the dune belt the
hollows hide most of the ground.

Markers for tools and shots: `village`, `high_dune`, `north_dune`,
`cliff`, `heath`, `flats`, `start_south`, `start_north`. Pictures:
`SHOT_SET=land just terrain-shots <dir> dune_coast` adds the cliff from
the sea, both dune belts, the village, the heath, the flats and a dune
hollow at 60 m. With the `forest` biome heath and dunes look like
rolling grass (tall grass up close), the beach is light sand, the flats
dark mud; a coast biome is open. Measurements:
[PERFORMANCE.md](PERFORMANCE.md#dune-coast-prompt-114).

Open: a coast biome (marram grass, heath, bright light, North Sea
colours); further buildings of the island as own models (the thatched
house `env_house_thatch` stands in the villages since prompt 202); tides (the flats turning to water and back) as a rule; moving
sand and tracks in the dunes; tidal creeks (neither OSM nor the terrain
model has them here); terrain models of other German states (mostly the
same format).

#### A third elevation source and a river site (prompt 116)

`river_crossing` lies on a river, in the Netherlands. Its options are off
unless a `site.json` sets them (the other geo maps regenerate bit for
bit, `just gen-geo-check`).

| Option | Effect |
|---|---|
| `extract --ahn T1.tif …` | the Dutch terrain model **AHN** (DTM 0.5 m, CC0) as GeoTIFF tiles of the PDOK coverage service in RD New (EPSG:28992, float32, deflate, strips): reduced to 2 m cells over the frame plus `sources.dgm_margin_m` (`dem.json.gz` format `geo_import dem rd v1`); the DTM has no data under buildings and over water, those cells are filled ring by ring from their neighbours. `generate` carries every sample to RD on the lattice of prompt 114 (`wgs_to_rd`: the polynomial of Schreutelkamp and Strang van Hees, about 0.25 m off RDNAPTRANS, only `+ - *`) |
| `elevation.offset_m` | added to every height: a river site puts its water level at 0 (here −8 m: the Waal at about NAP +8 m) |
| `coast.sea_seeds_m: []` | no sea: the water comes from OSM water areas (`lakes_min_m2`, the river as a `natural=water` multipolygon) |
| `coast.skip_water_at_m` | water areas whose outer ring's mean point lies within 10 m of one of these points are not read (water dug after 1944) |
| `coast.dry_polygons_m` | inside the polygon water is land and the ground is held at most at `max_m` (a channel, its island and its new dike back to the polder of 1944) |
| `coast.land_strips_m` | a dam across narrow water (`pts_m`, `half_m`, `height_m`) where a road crosses it: the small bridges of the place are not in the game |
| `roads.causeway_max_m`, `causeway_side_m` | a kept road that crosses water no wider than this along its line runs on a dam (`causeway_side_m` beside the road); short bridge ways over water are then kept |
| `roads.minor_skip_polygons_m`, `minor_classes` | minor streets mostly inside the polygons are dropped (a new town on the polder; its main roads stay) |
| `buildings.drop_from_year`, district `drop_postwar` | footprints with an OSM `start_date` from that year on are not read in such districts (the Dutch register gives nearly every building its year) |
| district `layout`, `ruin_share`, `damaged_share` | a district's own layout (`perimeter` in the town, rows in the village) and shares of ruins and damaged houses (the fighting in the old town) |
| `long_bridges[].level_high_ends` | see "Long bridges over water" above |

#### `river_crossing` ("Flussübergang")

3.6 km × 3.2 km (1 801 × 1 601 samples, 14.4 MB in memory), biome
`forest`, heights −6 … 40.2 m over the river (1 mm steps). The town,
river and polder of the place named in
[SOURCES.md](SOURCES.md#maps-from-real-geodata-the-river-crossing-prompt-116)
around September 1944: the frame is turned to 70.5° so the long steel
bridge runs along the map's y axis (up is 19.5° west of north);
the old town on a terrace 15–30 m over the river in the south-west, with
the castle hill and the park at the bridge's south end; the river,
250–400 m wide, bending from the east to the north-west; the floodplain,
the old dike and the polder with the village in the north; low meadows
with an old river arm and a lake in the east. The bridge (x = 9 m, from
y = −24 to 580 m): three 60 m and one 30 m approach spans over the north
floodplain and the river's north part, the 244 m arch over the deep
channel, two 60 m and one 30 m spans over the quay and the bank; deck
14 m over the river at the north end (an earth dam that meets the old
dike) and 18.4 m on the town's terrace at the south end (a levelled pad);
it is the only crossing for vehicles. The railway bridge west of it is
left out (no model; its embankments end at the river), as are the modern
bridge further west and the cycle bridges.

**Stand 1944:** the side channel of 2013–2016 north of the river, its
island and the dike moved inland are polder again; the old dike remains
on the former island and meets the bridge's dam. North of the river and
in the eastern meadows every building of the register from 1946 on is
left out (4 675 footprints): the new town on the north bank goes, the old
village stays (157 houses), with the minor streets of the new quarters
(240 ways, 27.8 km). In the town all footprints stand for the houses of
1944 (rebuilt on the old plan), at most 22 m tall by their tags; the old
town has 12 % ruins and 20 % damaged houses [provisional].

| Data | OSM / AHN in the map | In the game |
|---|---|---|
| Heights | 30 AHN tiles (15 M points of 1 m) | 2 m cells, 986 988 cells (of 5.3 M) filled under buildings and water, lattice error < 1 mm |
| Water | the river as one multipolygon, 59 lakes and ponds from 3 000 m² | 2.02 km² water; the side channel, its inlet and two later ponds left out; a dam across the old river arm where the road crosses it, one causeway |
| Roads | 265.6 km of ways | 82.0 km of 1 043 roads and tracks; dropped: 115 km foot and cycle ways, 23 km service roads, 27.8 km minor streets of the new quarters, 4.6 km tunnels and covered ways, 1.5 km bridges over the river (the modern bridge), 9 bridge ways of the long bridge's corridor |
| Buildings | 9 427 footprints | 796 blocks got 3 944 buildings: old town 1 020, town 2 756, village 157, meadows 11 (perimeter blocks in the town, rows in the village) |
| Green | parks, woods, pitches | 4 372 trees, 853 bushes, 490 hedge pieces |

Four starts on both banks [provisional]: team 0 (west) in the town at
(−1250, 1000) and in the polder north-west at (−1150, −1150), team 1
(east) on the meadows at (1150, 1100) and in the polder north-east at
(900, −1300); each levelled 34 m around and kept 80 m free. In a 1v1
(starts 0 and 1) both sides start on the south bank and meet in the town
and the meadows; with four players each team has a foot on both banks,
so holding the bridge does not lock one side out.

Reachability (`just map-reach river_crossing`): of 9.50 km² of land
(2.02 km² water) 85.4 % is open to vehicles and infantry, 1.4 % to
infantry only (woods), 4.7 % to nobody (terrace edges, the dams' sides,
quays) and 8.6 % is covered by buildings and objects; 98.8 % of the open
ground hangs together, over the bridge. Every start and supply point
lies in that main part.

Supply points, balanced in pairs by path length (vehicles / infantry, m,
from the nearer start of each side):

| Point | Place | West | East |
|---|---|---|---|
| `supply_bridgehead_south` | park at the bridge's south end (contested) | 1 541 / 1 500 | 1 547 / 1 271 |
| `supply_bridgehead_north` | the polder at the north end (contested) | 1 595 / 1 526 | 1 686 / 1 388 |
| `supply_castle_hill` / `supply_meadow_east` | castle hill / meadow by the river in the east | 1 277 / 1 219 | 1 344 / 1 144 |
| `supply_west_bank` / `supply_dike_north` | floodplain west of the bridge (where the boats landed) / dike east of the village | 923 / 923 | 1 006 / 911 |

Over the six points the east is 329 m longer by vehicle [provisional].
Markers for tools and shots: `bridge`, `bridgehead_south`,
`bridgehead_north`, `castle_hill`, `old_town`, `village_north`,
`polder`, `meadow_east`, `west_bank`, `dike_north`, `start_west`,
`start_east`, `blocks`. Measurements:
[PERFORMANCE.md](PERFORMANCE.md#river-crossing-prompt-116); the mission
"The great bridge": [MISSIONS.md](MISSIONS.md).

Open: the railway bridge (scenery without a roadway) and the boats of
the crossing; orchards of the polder (not in today's data); the
historical map of 1944 could not be placed exactly over the frame, so
the old dike and the village were judged from today's data (the dike on
the island, the register's years); an underpass under the bridge's
south spans (the quay road ends there, prompt 115); one heavy tank of a
group still turns back beside the deck's south end in `just stuck-audit`
(1 of 100 orders).

#### A historical core (prompt 118)

The quarter at the north end of the bridge of `rhine_bridge` was
destroyed in 1944 and rebuilt on another plan, so today's OpenStreetMap
data do not show it. A site may therefore name a **core**: a polygon in
which the town of 1944 comes from a file traced from a historical map
instead of today's data. Without the `core` key nothing changes (the
other geo maps regenerate bit for bit, `just gen-geo-check`).

| Option | Effect |
|---|---|
| `core.file` | the core file next to `site.json` (`core_1944.json`): `blocks`, `water` and `parks` as rings in degrees × 1e7 (traced), `streets` (`highway` class, `pts_m`), `buildings` (`tags`, `pts_m`) and `landmarks` (`kind`, `variant`, `at_m`, `heading`) in map meters (by hand) |
| `core.polygon_m` | inside, today's footprints, areas and ponds (below `water_keep_m2`, so not the river) are not read; footprints with an `amenity` of `keep_amenity` stay |
| `core.street_block_share`, `street_near_share`, `street_near_m` | today's streets mostly inside are kept only if at most this share of their length lies over the old blocks (and, if set, at least `street_near_share` within `street_near_m` of them): the axes that survived keep their measured lines |
| `core.cleared_polygons_m` | ground rebuilt after the old map's edition (here the bridge ramp of 1935 over the filled moat): today's streets there are not read, the old blocks, ponds and parks there are not traced |
| `core.street_max_m` | the old streets: every sample of the core between old blocks that a closing of the blocks fills (gaps up to `street_max_m`, then a second closing twice as wide for the crossings) becomes road, except ponds, parks and cleared ground; open yards around single buildings stay |
| `core.year`, `block_min_m2` | for the tracer: the Topotijdreis edition and the smallest block |

**Tracing** (`tools/geo_trace_core.py`, a one-time aid with numpy and
ImageMagick, not part of `generate`): the Kadaster's historical
topographic map (Topotijdreis tile service, RD New tiling, level 11 =
1.59 m per pixel) is warped into the map frame (an affine fit of the RD
transformation over the core, below 1 m off) and classified by colour:
built-up blocks are salmon, single buildings red, water grey-blue, parks
green, streets the white ground between blocks with black casings. Blocks
(closed over text and church dots, opened against noise), ponds and parks
become rings (Moore tracing, Douglas-Peucker 1.5–2 m). Street centre lines
were tried as the skeleton of the white ground and given up (casings and
text cut it into pieces); the road surface between the blocks (above)
replaces them. Hand-made parts of the core file stay when the tracer runs
again.

#### `rhine_bridge` ("Rheinbrücke")

3.0 km × 3.2 km (1 501 × 1 601 samples, 12.0 MB in memory), biome
`forest`, heights −6 … 61.5 m over the river (2 mm steps). The town,
river and polder of the place named in
[SOURCES.md](SOURCES.md#maps-from-real-geodata-the-rhine-bridge-prompt-118)
around September 1944: the frame is turned to 121° so the road bridge
of 1935 runs along the map's y axis (up is 31° east of north); the town
north of the river rising to the wooded hills in the north-west (up to
61 m), the old town west of the bridge's north end, works and quarters
east of it, the railway across the middle; the river 140–160 m wide
from the east to the west; the floodplain with the harbour basin in the
west and the polder with its village and dikes in the south. The bridge
(x = 1 m, from y = 305 to 845 m): two 60 m approach spans over the north
bank, the 120 m arch (`Arch120`) over the river, five 60 m spans over the
floodplain to the south; deck 15 m over the river; a short dam at the
north end (the town lies 10–12 m over the river), a 6 % dam at the south
end; it is the only crossing for vehicles.

**The core of 1944** (the semicircle of 640 m around the north end):
107 blocks, two ponds and two parks traced from the topographic map of
the 1930s (the Topotijdreis edition "1944" in this place predates the
bridge); 973 of today's footprints and 335 areas inside are not read;
293 of today's streets (11.8 km, among them the interchange of the modern
bridge) are dropped, 463 kept where the old map shows open ground; 9.8 ha
of old streets painted between the blocks. By hand: the road down the
ramp to the ring street, streets on both sides of the ramp (the filled
moat), three blocks of houses beside the ramp (the defenders' positions;
outlines judged, the old map shows no ramp), the great church of the old
town as a damaged `env_church` [provisional]. Outside the core the town
keeps all footprints as stand-ins (perimeter blocks, at most 22 m tall
by their tags, 2 % ruins, 6 % damaged); south of the river and on the
former fields east of the town ("broek" district) every footprint from
1946 on is left out (8 390), with the minor streets of the post-war
quarters south of the river (222 ways, 26.1 km); 17 lakes and ponds of
later clay pits and parks south of the river are not read
(`skip_water_at_m`).

| Data | OSM / AHN in the map | In the game |
|---|---|---|
| Heights | 25 AHN tiles (25 M points of 1 m) | 2 m cells (2 243 × 2 278), gaps filled under buildings and water, lattice error < 1 mm |
| Water | the river as an OSM multipolygon, 38 lakes and ponds from 3 000 m² | 0.53 km² water |
| Roads | 331 km of ways | 118.9 km of 1 442 roads and tracks; dropped: 135.6 km foot and cycle ways, 32.8 km service roads, 26.1 km minor streets south of the river, 11.8 km in the core, 5.9 km tunnels and covered ways |
| Buildings | 16 322 footprints | 1 138 blocks got 4 924 buildings (town 4 510, broek 225, south 189) and the church |
| Green | parks, woods, pitches | 7 547 trees, 1 779 bushes, 903 hedge pieces |

Four starts on both banks, the solution of `river_crossing`
[provisional]: team 0 (west) in the town at (−1150, −250) and in the
polder at (−1000, 1250), team 1 (east) in the town at (1150, −250) and
in the polder at (1000, 1250); each levelled 34 m around and kept 80 m
free. In a 1v1 (starts 0 and 1) both sides start north of the river
and meet in the town; with four players each team has a foot on both
banks, so holding the bridge does not lock one side out.

Reachability (`just map-reach rhine_bridge`): of 9.07 km² of land (0.53
km² water) 83.3 % is open to vehicles and infantry, 2.2 % to infantry
only (woods), 3.0 % to nobody (steep slopes of the hills, the dams'
sides, quays) and 11.5 % is covered by buildings and objects; 98.7 % of
the open ground hangs together, over the bridge. Every start and supply
point lies in that main part.

Supply points, balanced in pairs by path length (vehicles / infantry, m,
from the nearer start of each side):

| Point | Place | West | East |
|---|---|---|---|
| `supply_bridgehead_north` | the yards east of the ramp (contested) | 1 616 / 1 354 | 1 529 / 1 186 |
| `supply_bridgehead_south` | the dam foot south of the bridge (contested) | 1 215 / 1 111 | 1 183 / 1 032 |
| `supply_old_town` / `supply_works_east` | old town west of the ramp / works east of it | 967 / 918 | 1 029 / 869 |
| `supply_dike_west` / `supply_dike_east` | the polder dike | 512 / 512 | 504 / 504 |

Markers for tools and shots: `bridge`, `bridgehead_north`,
`bridgehead_south`, `ramp_west`, `ramp_east`, `old_town`, `church`,
`works_east`, `polder`, `dike_west`, `dike_east`, `start_west`,
`start_east`, `blocks`. Measurements:
[PERFORMANCE.md](PERFORMANCE.md#rhine-bridge-prompt-118); the mission
"Holding the bridge": [MISSIONS.md](MISSIONS.md).

Open: the ramp of 1935 was a long embankment with a viaduct over the
quay roads down to a roundabout; in the game the deck ends over the bank
and the ramp is a street on the ground (no underpass, prompt 115); the
outlines of the houses beside the ramp are judged; the street centre
lines of the core were not traced (the old streets are road surface, only
the axes that survived are levelled); the post-war row houses south of
the river partly stood in 1944 (an aerial photograph shows rows north
of the old village); Kadaster editions after 1935 were not found in the
tile service.

#### Options of the seventh site (prompt 121)

`landing_gulf` is a Mediterranean coast with a sand beach for landing
craft. Its options are off unless a `site.json` sets them (the other geo
maps regenerate bit for bit, `just gen-geo-check`).

| Option | Effect |
|---|---|
| `coast.beach_bed` (`reach_m`, `bed_m`, `shallow_above_m`) | water within `reach_m` of an OSM beach gets a gentle bed of its own (here −0.3 m at the shore, 0.04 m deeper per 2 m, down to −6 m), and `shallow_water` where the bed is at least `shallow_above_m` (−1.0 m): landing craft run aground 10–30 m out (an LCVP draws 0.9 m, an LCM 1.2 m) and the men wade ashore; the rest of the coast keeps `bed_m` (here −2 m at the shore, 0.6 m deeper per ring: rocks stay an edge) |
| `coast.bed_rings` | rings of the sea bed (default 40, here 80: 160 m) |
| `coast.beach_rings` | the beach's rise (`beach_m`) carried this many rings inland (default 8, here 30, 10 %); the sand stays 8 rings wide. Without it the ground behind the beach rose in one step where it is higher than the beach |
| `areas.fields` (`polygons_m`, `parcel_m`, `kinds`, `seed`, `max_grade`) | Mediterranean biome: OSM farmland, meadows, farmyards and the given polygons (ground under later buildings, the airfield) as a patchwork of parcels (`parcel_m` along the map axes), each a field kind of `kinds` (terrain ids: grain stubble, green rows, ploughed, grass) from a fixed random stream; only grass, not steeper than `max_grade`, not in woods, parks, scrub, groves or vineyards |
| `green.walls_from_osm` | Mediterranean biome: OSM `barrier=wall` lines as field-stone wall pieces (`env_wall_field`, 3 m, a few low or broken), `barrier=retaining_wall` as terrace wall pieces (`env_terrace_wall`, 4 m) with their soil side to the higher ground (needs `barrier` in `sources.extra_tags`) |
| `green.vine_row_m` | Mediterranean biome: distance between the vine rows of a vineyard (`env_bush_vine`, 6 m pieces along the vineyard's long axis), default 3 |
| `green.terraces` (`lattice_m`, `min_grade`, `step_m`) | Mediterranean biome: terraces in olive groves and vineyards on slopes: on a lattice, where the ground is steeper than `min_grade` and a contour (every `step_m` of height) passes within one lattice step downhill, a terrace wall piece along the contour (the ground stays the map) |
| `fortifications.wire`, `fortifications.mines` | barbed wire along lines (3 m pieces in runs of `run_m` with gaps of `gap_m`, so infantry gets through) and mine sections (`fort_mine_ap`/`fort_mine_at` at points; 20 m × 20 m of neutral mines when a match starts), each with its `source` |

#### `landing_gulf` ("Landung im Golf")

5.0 km × 4.4 km (2 501 × 2 201 samples, 27.5 MB in memory), biome
`mediterranean`, heights −10 … 353 m (6 mm steps). The gulf of the place
named in
[SOURCES.md](SOURCES.md#maps-from-real-geodata-the-landing-gulf-prompt-121)
around June 1944, simplified like `harbor_city`: the frame is not turned
(x east, y south), so the sea lies at the bottom of the picture (the view
from the sea); the gulf, 2.5 km wide at its mouth, reaches 2.6 km into the
land; at its head a sand beach of 1.2 km curves from the village and its
harbour in the south-west to the north-east; behind it the plain, flat
fields 1–35 m high, up to the north edge (where the airfield lies today);
in the south-west the heights of the headland (up to 160 m, the
lighthouse height 130 m) between the gulf and the open sea; in the east
and north-east hills up to 350 m with the coast road, a small cove with a
beach and the point at the gulf's mouth; in the north-west the first
slopes towards the island's mountain. Four starts in two teams:
**hinterland against coast** [provisional]: team 0 north at (−550, −1760)
(fields where the airfield is today) and (−1500, −1200) (the plain), team
1 south at (−1420, 200) (west of the village) and (−2210, 280) (the coast
plain in the west), each levelled 34 m around with 80 m kept free.
West against east over the gulf was not chosen: the east has no level
ground for a start (every 100 m cell of the eastern hills rises more than
10 m within 64 m) and its routes to the beach and the village run over
the hill roads; both teams of the chosen layout start on the plain.

Heights: the surface model with an opening of 5 × 5 pixels and a blur of
14 m twice (as `harbor_city`); the hills keep their shape, cliffs are
rare in the 30 m model. The sea bed: rocks −2 m at the shore, 0.6 m
deeper per 2 m, to −10 m (a step from the land: an edge for everyone);
in front of the beaches the gentle `beach_bed` (see above): shallow water
about 36 m wide, LCVPs ground 10–15 m out, LCMs about 30 m. The beach
rises at 10 % to the ground behind it.

The state of 1944 [provisional, by general knowledge of the place]: the
airfield (runway, aprons, hangars and terminal) is not read, its ground
and the later town around the old village are fields in parcels of 96 m
× 64 m (stubble, green rows, ploughed, grass), the later town's minor
streets are dropped (14.9 km) and its blocks get no houses (394 blocks,
hotels and camp sites with them); the old village (a polygon around the
harbour and the main street, about 600 m × 400 m) has row houses, casali
and a church with a campanile; elsewhere farmhouses stand where OSM has
buildings (the plain and the slopes). Olive groves on the slopes get
terrace walls along the contours (325), OSM's field-stone walls and
retaining walls stand as walls (54 pieces, 6 terrace pieces); the hills'
macchia is tall grass with macchia bushes, pines, olives and cypresses.

What the simplification kept (`just gen-geo landing_gulf`, stage
pictures with `--report`):

| Data | OSM in the map | In the game |
|---|---|---|
| Roads | 109.1 km of ways | 53.9 km of 302 roads and tracks (1 575 instead of 4 006 points); dropped: 28.8 km foot and cycle ways, 14.9 km minor streets of the later town (site polygon), 10.9 km service roads, 0.2 km steps, 0.1 km in tunnels, 0.1 km short dead ends; carriageways and junctions closed (2.4 ha) |
| Coast | 862 coastline points | 6 798 coast samples (2 m); the harbour's jetty as land, floating pontoons dropped |
| Buildings | 1 788 footprints (75 skipped by tag: hotels, hangars, terminal, ruins, roofs) | 852 blocks; 394 of the later town and 39 of the airfield skipped; 538 buildings from blocks of at least 150 m² (144 in the old village, 394 farmhouses); 269 levelled pads |
| Areas | land use, natural and leisure areas | 45 scrub areas (tall grass), 48 woods, 9 orchards (olive groves), 11 vineyards (3 099 vine row pieces, prompt 202), 10 beaches, 36 farmland areas plus the two polygons as 162 ha of fields |
| Green | – | 7 419 trees (woods 10 m apart, to keep the frame rate), 13 palms, 12 163 bushes (10 336 macchia, 1 183 prickly pears, 644 agaves; prompt 202), 77 garden walls, 54 field-stone wall pieces, 325 terrace wall pieces |
| Works | no bunker in OSM | 6 works from the sources (6 pillboxes, 14 trench sections, 10 sandbag positions), 253 pieces of barbed wire on the beach, 2 mine sections |

Buildings per district (`site.json`, `districts`; blocks / buildings):
old village 85 / 144, later town 394 / 0 (skipped), airfield 39 / 0
(skipped), rural 334 / 394. Kinds: 332 casali, 133 corner row houses, 60
two-storey houses, 11 small houses, a barn and the church with campanile.

Reachability (`just map-reach landing_gulf`): of 14.54 km² of land
(7.46 km² water) 86.8 % is open to vehicles and infantry, 1.4 % to
infantry only, 11.1 % to nobody (steeper than 60 %, the rock coast's
edge, the wire) and 0.8 % is covered by buildings and objects; 98.4 % of
the open ground hangs together. Every start and supply point lies in that
main part for both classes; the hill roads carry vehicles over the
eastern hills and the headland.

Supply points in pairs, balanced by path length (vehicles / infantry, m,
from the nearer start of each side):

| Point | Place | North | South |
|---|---|---|---|
| `supply_beach` | behind the beach (contested) | 1 405 / 1 136 | 1 275 / 1 099 |
| `supply_harbor` / `supply_junction` | the square at the harbour / the road junction into the hinterland | 2 061 / 1 790 | 775 / 736 |
| | | 1 130 / 940 | 2 351 / 1 643 |
| `supply_west_height` / `supply_east_height` | the lighthouse height on the headland / the ridge east of the beach | 3 654 / 3 200 | 1 771 / 1 768 |
| | | 2 212 / 1 852 | 3 433 / 2 518 |
| `supply_plain` | the plain west of the beach | 399 / 325 | 1 164 / 1 110 |

Over all six points the north is 90 m longer by vehicle and 370 m on
foot [provisional]; every point lies where vehicles get to. There is no
boat in free play (prompt 119: boats only in missions), so no side lands;
the beach keeps the gentle bed for the mission. Markers for tools and
shots: `beach`, `village`, `plain`, `west_headland`, `east_ridge`,
`cove_east`, `east_point`, `gulf` (on the water), `start_north`,
`start_south`. Pictures: `SHOT_SET=land just terrain-shots <dir>
landing_gulf` adds the gulf from the sea, the beach, the village, both
slopes, the plain, the point and a beach view at 60 m. Measurements:
[PERFORMANCE.md](PERFORMANCE.md#landing-gulf-prompt-121). Mission:
[MISSIONS.md](MISSIONS.md#landing-in-the-gulf-prompt-121).

Open: coast guns and casemates as models; a historical map of the
village and the plain in 1944; the flak ship and the jetty's state in
1944; heights only from the 30 m model (no official terrain model of the
region was read); boats in free play.

#### Options of the eighth site (prompt 127)

`castle_rock` is a city on volcanic rocks with cliffs, a valley with a
railway and a small river with stone bridges. Its options are off unless
a `site.json` sets them (the other geo maps regenerate bit for bit,
`just gen-geo-check`). One fix applies to every site but changes none:
Copernicus tiles above 50° have fewer pixels per degree of longitude
(`px_per_deg_lon`); `dem_heights` now uses it for the columns (before only
official terrain models were used that far north).

| Option | Effect |
|---|---|
| `elevation.raw_polygons_m` | inside, the roof-corrected surface model is used without median and opening: those filters shave a narrow rock or summit by 10–20 m (the castle rock lost 20 m) |
| `elevation.lifts` | heights from a source where the 30 m model is too low: a `polygon_m` lift raises the ground inside to at least `top_m` (a rock's plateau) and blends back over `feather_m`; a `peak_m` lift raises a summit (`top_m`, `radius_m`, (1 − d/r)²). After the cliffs the plateau is raised once more inside, so a face drawn along its rim does not dent it |
| `cliffs` (`band_m`, `min_drop_m`, `join_m`, `simplify_m`, `rock_m`, `skip_polygons_m`, `extra_m`) | OSM `natural=cliff` lines (low side to the right, as OSM draws them; the elevation model decides per piece where it clearly disagrees) sharpen the blurred rock faces: the fall within `band_m` on both sides is gathered into a step on the line (a sample at distance s moves towards the band's edge height by 1 − s/band), at least `min_drop_m` or the line's `height` tag; line ends closer than `join_m` are joined, a 5 × 5 median over the band removes spikes where two pieces change side; faces inside `skip_polygons_m` (terraces of a plateau) are left out; samples within `rock_m` of a line are reserved (no buildings, pads or trees) |
| `rails` (`kinds`, `skip_service`, `poles_every_m`, `pole_side_m`) | railway lines of the given kinds (here also lines closed after 1944) as ways of the road class `rail` (in `roads.classes`: a 7 m ballast bed of `dirt_track`, as the sketch generators build `[[rail]]`): tunnels drop out, a railway bridge over a road is dropped (the road stays), a road bridge over the tracks is dropped (the tracks stay), the bed is level across; telegraph poles beside the line |
| `roads.pedestrian_polygons_m` | pedestrian ways mostly inside (streets closed to traffic after 1944: the main street of the old town, a lane of shops) are streets of the class `pedestrian` |
| `roads.keep_bridges_at_m` | bridges whose mean point lies within 20 m of one of these points are kept although they cross a road: main streets over a lane in a deep, narrow cut the model does not show; both lie on the ground and meet like a junction |
| `stone_bridges` (`max_m`, `bank_m`, `max_skew_deg`) | a kept road that crosses water no wider than `max_m`, within `max_skew_deg` of a map axis, gets an `env_bridge_stone` (`Arch1` 20 m or `Arch3` 30 m) along that axis on the nearest line of path cell centres, spanning the water and `bank_m` of dry bank; the water stays under it, the causeways skip it |
| `areas.heath_polygons_m` | park ground inside the polygons is heath (tall grass, scrub without planted trees with `green.scrub_spacing_m: 0`): a bare hill mapped as one big park; its mapped woods stay |
| `sheds[].road_margin_m` | a line of sheds may keep a smaller margin from roads (station halls beside the tracks) |
| `landmarks` (`objects`, `walls`) | a landmark built from several catalog objects (the castle): `objects` (kind, variant, position, heading) and `walls` (kind, `pts_m`, `tower`): pieces of the catalog length end to end along every leg, a tower variant at every inner corner; placed before the town, which keeps off them |

#### `castle_rock` ("Burgfelsen")

3.6 km × 3.4 km (1 801 × 1 701 samples, 15.3 MB in memory), biome
`forest`, heights −3 … 233 m (4 mm steps). The inner city of the place
named in
[SOURCES.md](SOURCES.md#maps-from-real-geodata-the-castle-rock-prompt-127)
around 1944, simplified like `harbor_city`: the frame is turned to 73° so
the grid of the new town runs along the map axes and the long steel
bridge over the valley along y. From west to east: the castle on its rock
(cliffs on three sides, the only way in from the east over the ridge),
the old town on the ridge falling to the east, the valley with the park
and the railway between the old and the new town, the grid of the new
town, the small steep hill with a tower, and in the south-east the big
hill (233 m in the model, 251 m in reality) with crags over a park. In
the north the small river with four stone bridges, beyond it parks and
villas. A fictional fight, no historical battle.

Heights: Copernicus DEM with the buildings subtracted. On the castle rock,
the small hill and the big hill the surface model is used without median
and opening (`raw_polygons_m`); the castle's plateau is raised to 121 m
(the rock's summit is 130 m by the source; the model gives 116 m) and the
OSM cliff lines are sharpened (9.2 km, 234 lines, 92 joins): the rock
falls 40–60 m in a step on three sides, the crags of the big hill 20–30 m.
No summit lift on the big hill: adding the missing 18 m made its upper
flanks steeper than 60 % and cut the summit off [provisional].

The state of 1944: footprints with an OSM `start_date` from 1946 on or
taller than 45 m count as untagged; the parliament of 2004 and its
neighbours stand in an industrial district (the brewery ground of 1944:
warehouses); the shopping centres of today stand as rows of town houses
(the tenements and squares there before); tram lines and stops are not
read (`rail.kinds` without `tram`); streets closed to traffic later are
streets again. 1 % ruins, 3 % damaged (a fictional fight, the city was
hardly damaged).

What the simplification kept (`just gen-geo castle_rock`, stage pictures
with `--report`):

| Data | OSM in the map | In the game |
|---|---|---|
| Roads | 464.4 km of ways (with the railways) | 177.3 km of 1 906 roads, tracks and railway beds (4 813 instead of 14 387 points), 22.5 km of them railway; dropped: 208.8 km foot, cycle and pedestrian ways and closes, 54.6 km service roads, 12.4 km in tunnels or covered (the railway tunnels under the new town and the small hill), 8.9 km steps, 0.6 km bridges over roads and tracks (the lower way stays), 1.3 km stubs and fragments; carriageways and junctions closed (6.0 ha) |
| Water | the small river and 66 ponds and lakes of at least 300 m² | 7.0 ha of water; four stone bridges over the river, no causeway |
| Bridges | the steel bridge over the valley | three `Span60` approach spans (180 m) on x = −507 m, a dam and abutment at its north end; the valley floor and the street under it are closed beneath the deck (no underpass, prompt 115) |
| Rock | 234 cliff lines, 9.2 km | steps on three sides of the castle rock, the crags and smaller faces of the big hill |
| Buildings | 13 449 footprints | 1 198 blocks of at least 400 m² in street walls, 10 052 buildings (5 060 stone houses, 4 471 town houses, 334 tenement blocks, 83 churches, 49 public buildings, 54 warehouses, one station hall), 35 removed to keep ways open; 5 625 levelled pads, 118 left out |
| Castle | footprint of the castle | 51 curtain wall pieces with 9 flanking towers, gatehouse, half-moon bastion, three stone ranges, a chapel (prompt 127 models) on a paved plateau |
| Areas | land use, leisure and natural areas | 291 parks and gardens, 185 woods, 127 pitches, 61 scrub (tall grass), 45 industrial, 57 squares; 321 ha of town ground paved |
| Green | – | 9 633 trees (woods 10 m apart for the frame rate; the big hill bare heath, 206 ha), 3 860 bushes, 5 213 hedge pieces, 236 telegraph poles along the railways |

Buildings per district (`site.json`, `districts`; blocks / buildings):
castle 6 / 0 (the castle objects instead), brewery 10 / 74, old town 81 /
590 (5–7 storeys), new town 176 / 2 181 (3–4), north 364 / 2 537 (2–3),
south and east 561 / 4 669 (3–4).

Reachability (`just map-reach castle_rock`): of 12.17 km² of land 75.4 %
is open to vehicles and infantry, 3.2 % to infantry only (woods, hedges),
5.0 % to nobody (the cliffs, steep flanks, quay edges) and 16.3 % is
covered by buildings; 98.5 % of the vehicles' ground hangs together.
Every start and supply point lies in the main part for both classes. The
castle is open to vehicles only over the esplanade from the ridge; its
rock is closed on the north, west and south. The big hill is open to
vehicles over its grass slopes, not only over the park road: the rules
know no ground for infantry only except objects (woods, hedges, walls)
[provisional, open].

Starts **north against south-east** (decided with `map-reach`): team 0 in
the parks beyond the river at (−1450, −1560) and (−1050, −1600), team 1
in the park at the foot of the big hill at (1350, 640) and (1650, 420),
each levelled 34 m around, 80 m kept free. West against east was far more
uneven (the west start 0.9–1.3 km from castle, old town, station and new
town, the east 2.7–3.3 km).

Supply points (vehicles / infantry, m, from start 0 and start 1):

| Point | Place | North | South-east |
|---|---|---|---|
| `supply_castle` | the castle's inner ward (a dead end) | 2 818 / 2 341 | 3 316 / 3 038 |
| `supply_old_town` | the main street of the old town | 2 608 / 2 449 | 2 732 / 2 454 |
| `supply_station` | the station in the valley | 2 545 / 2 340 | 2 979 / 2 581 |
| `supply_new_town` | the square at the east end of the new town | 2 164 / 1 902 | 3 171 / 2 698 |
| `supply_small_hill` | the small hill | 2 757 / 2 557 | 2 492 / 2 002 |
| `supply_summit` | the summit of the big hill (sight over the town) | 6 106 / 5 000 | 988 / 990 |
| `supply_river_bridge` | the stone bridge over the river in the north | 718 / 649 | 5 557 / 5 125 |
| `supply_palace` | the palace forecourt at the foot of the hill | 3 694 / 3 374 | 1 673 / 1 243 |

Over all eight points the north is 0.5 km longer by vehicle (23.4 against
22.9 km) and 0.5 km on foot (20.6 against 20.1 km) [provisional]. Gun
positions (`height_*`, for `map-sight`): the castle, the small hill, the
summit, the top of the crags. Markers for tools and shots: `castle`,
`castle_approach`, `north_bridge`, `small_hill`, `summit`, `crags`, `station`,
`new_town`, `old_town`, `start_north`, `start_southeast`.

**Sight** (`just map-sight castle_rock`, sight 250 m): the castle sees
2 ha (walls and ranges stand around it; the town below lies beyond the
cliff edge and the walls), the small hill 2–4 ha, the summit 3.5–4.5 ha;
the top of the crags 13.5 ha, 6.3 ha of it 20 m or more below (the old
town's east end and the park): the only gun position that looks into a
valley towards the enemy, and only for team 0 coming from the north.
Pictures `build/castle_rock/final/sight_*.png` (`--only=height_castle`
and so on).

**Ranges** (game range = real range × 1/8; straight distances):

| From | Gun (catalog) | Game | What it reaches |
|---|---|---|---|
| `height_castle` | medium mortars | 300–380 m | the castle and the esplanade only |
| | heavy mortars | 469–756 m | the old town (541 m), the station (720 m), the new town square (752 m) |
| | 15 cm sIG, 152 mm, rocket launchers | 525–1 092 m | the valley and the new town; not the small hill (1 222 m) |
| | light howitzers and field guns | 1 099–1 541 m | the small hill (1 222 m); the river bridge (1 614 m) only from the 15 cm sFH 18 (1 666 m) |
| `height_small_hill` | heavy mortars | 469–756 m | the station (540 m), the new town square (643 m), the palace (653 m) |
| | light howitzers | 1 099–1 541 m | the castle (1 292 m), the river bridge (1 420 m) |
| `height_summit` | heavy mortars | 469–756 m | nothing but the park |
| | 15 cm sIG, rocket launchers | 525–1 092 m | the south-east start (875 m) |
| | light howitzers | 1 099–1 541 m | the palace (1 351 m), the second south-east start (1 225 m); no point of the town |
| `height_crags` | heavy mortars | 469–756 m | the palace (742 m); the summit (757 m) just beyond |
| | light howitzers | 1 099–1 541 m | the old town (1 356 m), the station (1 347 m), the small hill (1 162 m) |

From the castle and the small hill no gun reaches a start (1.7 km or
more); from the summit and the crags the south-east starts lie 0.9–1.3 km
away (sIG, rocket launchers, light howitzers), the north starts 2.9 km or
more.

Checks: `just map-check castle_rock` passes; the test
`castle_rock_plays_and_carries_no_real_names` (`crates/cli/src/map_reach.rs`);
`just stuck-audit --map=castle_rock`: 130 group orders, 416 units, 415
arrived, one rifle squad gave up at the deck of a stone bridge in the
north. AI and frame rate: [AI.md](AI.md#the-castle-rock-prompt-127),
[PERFORMANCE.md](PERFORMANCE.md#castle-rock-prompt-127). Pictures:
`SHOT_SET=land just terrain-shots <dir> castle_rock` adds the castle from
the valley, the ridge and at 90 m, the old town, the valley, the new town,
the small hill, the crags and the big hill.

Open: own models for Scottish stone tenements and the landmarks (the
houses are the game's placeholders, red tile roofs among them); ground
for infantry only (scree, gorse) so the big hill stays closed to
vehicles; an underpass under the steel bridge (the valley is cut there);
the summit 18 m too low; the official LiDAR terrain model of the country
(not used, see SOURCES.md); halls over the station tracks (one hall fits
beside them).

### Landscape maps (prompt 056)

`cli gen-land` (`crates/cli/src/gen_land.rs`, `just gen-land [map]`,
default all three) writes three 1 km maps for two or four players (two
teams; a two-player match uses players 0 and 1, diagonally opposite). No
real place names. Supply points stand on places of the map, and the
objects there are generated with them: the point is the village square,
the farmstead or the bridgehead you see.

| Map | Look | Starts | Supply points (places) |
|---|---|---|---|
| `winter_village` | biome `winter`, default weather `snow`; plowed main road north–south, a village of ~50 farm, brick, stone and log houses along two streets with gardens (woodpiles, hay, bare fruit trees, fences), the church at the square, snowy conifer woods with birches, snow drifts (terrain `snow`, 60 % speed) in the open, no mud (frozen) | team 0 south, team 1 north | `supply_square` (village square), `supply_trench` on a hill east with the trench strongpoint `strongpoint_hill` (prompt 052), `supply_farmstead` west |
| `farms` | rolling farmland, five farmsteads (farmhouse, barn, log shed, hay ricks and bales, fence, orchard; cottages and a second barn outside), field tracks with hedgerows and gaps for tanks, haystacks in the fields, small woods | team 0 south, team 1 north | `supply_farm_center`, `_west`, `_east`, `_north`, `_south` (the farmyards) |
| `river_land` | default weather `overcast`; a river north–south between the teams, a stone bridge in the middle with a hamlet and a damaged church at both ends, timber bridges north and south (16 t: no medium tanks), fords near the north and south edges, birches and young oaks on the banks, a farmstead on each side | team 0 west, team 1 east | `supply_bridgehead` (stone bridge), `supply_bridge_north`, `supply_bridge_south` (timber bridges; the marker sits on the deck, so units on both banks within 25 m count), `supply_farm_west`, `supply_farm_east` |

The ground is bumps and value noise as in `gen_town`, flattened at the
places and the starts (60 m around each start, kept free of objects);
the river and the bridges follow `gen_map` (narrowed water at the
crossings, embankments with 12 % ramps, axes on path cell center lines);
objects are placed without overlaps and off roads, tracks and water (a
16 m bucket grid keeps that fast). Field track headings for hedges use a
polynomial arctangent instead of `atan2`, so files are bit-identical on
every platform (a test generates every map twice). All three pass `just
map-check`; markers `village`, `church`, `farm_*`, `ford_*`,
`bridge_stone`, `trench_hill` serve tools and shots.

Tall grass (prompt 073) is painted after the objects (they do not move):
a frayed band 10–32 m wide along the banks of `river_land` (1.0 % of the
map) and a few fallow patches on `farms` (2.9 %), only on grass outside
woods (8 m from a tree), away from starts, supply points, roads and field
tracks; `winter_village` has none. `cli gen-map --tall-grass` paints large
stands over the meadows instead (map `tall_grass_test`).

`just gen-land ambush_meadow` (prompt 082, only when named; seed 82) writes
the ground of the video scene `data/trailer/ambush.toml` with the same
building blocks: a meadow of tall grass (all of it but a few patches of
short grass and a few single trees) in the south-east, dense wood in the
north (edge at y ≈ -120 m, so units placed there face south: units start
facing the map's center) and along the whole west flank (edge at x ≈ -140 m,
machine-gun range from the line of march along x = 0). The wood is trees
on a 5.2 m grid with a 12 m fringe of birches and young trees on a 5.4 m
grid, so nearly every vision cell in it is forest (two trees per 8 m cell).
A forest track leads from a clearing (player 1's start) to the edge and
stays free of trunks for 9 m to both sides; player 0 starts in the
south-east, off the line of march. It has no supply points and no
buildings: a ground for scenes, not a match map. Markers `wood_edge`,
`clearing`, `meadow`. It passes `just map-check`.

`SHOT_SET=land just terrain-shots <dir> <map>` records the whole map, a
few felled trees and every supply point (prompt 056); `SHOT_SET=tall_land`
the tall grass of `river_land` and `farms` (prompt 073).

Measurements: [prompt 056](../prompts/done/056-karten-basis-stufe2.md#ergebnis).

### Maps from picture sketches (prompt 088)

`cli gen-sketch <name>` (`crates/cli/src/gen_sketch.rs`, `just gen-sketch
[name]`, without a name every map of `gen_sketch::ALL`) writes
`data/maps/<name>/` from the sketch `data/map_sketches/<name>.toml`. A
sketch is the layout a template picture gives, traced by hand and
simplified to what the game's building blocks need; the pictures themselves
are not in the repository. Lines and areas are in meters (x east, y south,
origin in the map center):

| Table | Content |
|---|---|
| top level | `name`, `size_m` (multiples of 4 m, at most 6 km × 4 km or 24 km², prompt 143; before 4 km), `biome`, `look` (prompt 122, written to `map.toml`), `weather`, `seed`, `water_flow_deg`; `base` = another sketch this one only changes (biome, look, weather, seed, size); `mirror = "north"` (prompt 123): the north half is generated and copied mirrored onto the south half, see below; `mirror = "point"` (prompt 124): the north half is turned by 180° onto the south half (point symmetry, below); `mirror = "west"` (prompt 130): the west half is generated and copied mirrored onto the east half (west against east, below) |
| `[[start]]` | player, team, position (60 m kept flat and free) |
| `[[supply]]`, `[[marker]]` | supply point markers (`supply_*`, kept free and flat) and other markers; `flat_m` (prompt 123): kept flat over that radius and free of objects (gun positions) |
| `[[river]]` | center line and width; banks cut 3 m into a 40 m valley, deep water in the middle, shallow at the edges, sand on the banks; `shallow = true` (prompt 124): a brook shallow over its whole width (no channel); `through_hills = true` (prompt 125): the river runs through hills in a valley: its water keeps the level of the plain ground (the ground noise without bumps and hills, as a `[[lake]] kind = "river"`) and the banks fall to it over `valley_m` (default 40 m, wider where the hills are high: a 30 m hill over 140 m stays passable) instead of the water climbing over the hills; rivers without it are unchanged; `widths_m` (prompt 136): a width per point of the line, interpolated along it (an island's widening); `quay = true` (prompt 136): quay walls instead of banks: the land keeps its height to the water's edge, the bed lies 3.5 m below it at the wall (the water about 0.9 m above that, so the wall shows about 2.6 m, steeper than anybody climbs) and deep water reaches the wall, no beach, no shallow margin; islands in it get walls too |
| `[[island]]`, `[[lake]]` | islands in rivers, lakes and (prompt 122) the bays of sea maps (circle, or since prompt 123 `polygon_m`); lakes and sea (polygon, `deep` or `shallow`); `kind = "river"` (prompt 123): a broad river drawn as a polygon, its water 3 m below the plain ground (the ground noise without bumps and hills), so hills beside it fall to the water over a steep bank within 45 m instead of lifting it; islands in it slope to the bank level within 25 m of their shore; shoals in it stay shallow; `kind = "basin"` (prompt 136): a walled pool (a garden's): deep water to its rim, the bed 1.2–1.7 m below it, no bank |
| `[[crossing]]` | `stone` or `wood` bridge or `ford` at a point of a river, `axis` `ns` or `we`: the axis is moved onto a path cell center line, the water narrowed to what the longest bridge of the kind spans (stone 21 m, timber 7 m), a straight approach and embankments with 12 % ramps are made, and the shortest fitting variant is placed (as `gen_map`). `stone_long` (prompt 122): the water is not narrowed; high stone arches (`env_bridge_stone` `ArchHigh`, 20 m each) are laid end to end over the whole width (water within 150 m of the point along the axis plus 4 m of bank on each side, at least two pieces) and form one deck (see "Long bridges"); 125 m straight approach; `reach_m` (reworked `river_front`): water counts only within that distance of the point along the axis (default 150 m), so a bridge keeps to its own channel where a small island carries the road on to the next bridge (leave at least `rise_m` / 12 % + 10 m of island between the ends of two bridges, or the second deck is measured from the first one's ramp). `rise_m`: deck height above the bank (default 3 m stone, 1.5 m timber, 6 m long stone), ramps 12 %; `infantry_only = true` (prompt 136, long stone bridges only): a footbridge: three Czech hedgehogs (`fort_hedgehog`, they stop vehicles, not infantry) across the axis 2.5 m beyond both ends of the chain (and of its image on symmetric maps) |
| `[[road]]` | `road` or `track` with width and points |
| `[[ring_road]]`, `[[square]]` | a ring track (a rondel) and paved squares |
| `[[wood]]`, `[[scatter]]` | woods (`mixed`, `deciduous`, `conifer`, `birch`, `palm`, `grove`: palms with bushes between them, `rock`: rock outcrops and boulders between conifers, `crag` (prompt 122): rock massifs and outcrops between a few conifers, for mountain tops and islets, `shattered` (prompt 124): a shot-up wood of bare and broken trees, stumps and fallen trunks; trees on a jittered grid, 6 m off ways, none on fields or water) and scattered single trees in loose clumps; the biome picks the species (winter: conifers, birches and bare oaks; desert: palms) |
| `[[field]]` | `grain`, `green` or `ploughed` polygons, with a 2.5 m strip of grass inside the outline |
| `[[patchwork]]` | a patchwork of fields: plots of about `size_m` (each side varied by up to a third) in a grid turned along `axis`, 6 m of grass between them, kinds drawn from `kinds`, a share `meadow` left as grass; plots whose middle lies outside the polygon are left out (own random stream) |
| `[[row]]`, `[[ring]]`, `[[farm]]`, `[[building]]` | rows of huts or barracks across a line, rings of huts on an ellipse (walls, fences and hedges as touching segments: a walled height), farmsteads (`gen_land`), single buildings (catalog kinds and variants; prompt 135: an object with feet, the iron tower, stands over roads and keeps its whole square free of later objects; prompt 136: also over a supply point between its feet) |
| `[[hill]]` | bumps added to the ground noise; `kind = "peak"` (prompt 122): a rock mountain, height × ((1 − d)^1.75 · 0.96 + 0.07 · (1 − d)^0.75 · ridge²), d = distance / radius, ridge from a 70 m ridged noise: pointed top, steep upper flanks over 60 % with crags, gentle foot. Relief over 60 m is stored with coarser height steps (`height_step_mm` = relief / 65 535, 3 mm on `archipelago`); maps under 60 m keep 1 mm. A sketch map's relief is at most 500 m (250 m before prompt 142, 300 m before prompt 150; `alpine_city`: 293 m, 5 mm steps; `snow_pass`: 472 m, 8 mm steps) |
| `[[rail]]` | a railway line: a 7 m ballast bed (terrain `dirt_track`, open to everybody) on an embankment (`embankment_m`, default 0.8 m) with telegraph poles beside it; only presentation, no rails or trains yet. A railway bridge is a `stone` crossing on the line |
| `[[paint]]` | any terrain of `terrain.toml` inside a polygon; with `noise_m` and `cover` only in blotches (two octaves of noise, denser along ways, thinning out towards the outline): trampled sand between ruins |
| `sea`, `[[land]]` | `sea = true`: everything outside the land polygons is sea, its depth growing with the distance to the coast (shallow within 10 m); land falls to one coast height within 60 m of the coast (a flat sea level) with a sand strip |
| `[[bay]]` | sea maps: water inside the land that belongs to the sea (lagoons, inlets), at the same level; polygons may overlap, their outer outline is the coast |
| `[[causeway]]`, `[[shoal]]` | strips along a line with a width: a causeway is land across the sea, cut across its whole width under the bridge of a crossing on it (the gap the bridge spans); a shoal keeps the sea or a `river` lake shallow (a ford for tanks) |
| `[[works]]` | prompt 123: prepared field works facing `facing_m` (a direction): `battery` = four sandbag gun pits (`fort_sandbag_position`) 15 m apart across the facing and a trench section (`fort_trench_section`) on each flank; `bridgehead` = an MG bunker (`fort_bunker_mg`), three trench sections beside it and a sandbag position. Pieces that do not fit (roads, water, objects) are named in the generator's report. Prompt 202: a `battery` also gets a parked gun (`env_gun_parked`) 7.5 m behind each pit |
| `[[town]]` | street building: inside the polygon, buildings of `kinds` line both sides of every road and track of the sketch, long side along the street, `setback_m` (default 3 m) behind its edge, `gap_m` (default 4 m) apart on average, a share `damaged` damaged or ruined; back lots are filled with a `[[village]]` over the same polygon. Prompt 139: `terrace = true` builds closed rows (an old town): every house of `kinds` with its model Y along the street and its +X front (the door) to it, side by side without gaps (`gap_m` default 0), `setback_m` (default 1 m) behind the street's edge, turned houses at bends and corners kept out of each other and of objects placed before (a church); half-timbered houses as the family: `kinds = ["env_house_timber", "env_house_timber_b", "env_house_timber_c", "env_house_timber_corner"]` |
| `[[city_block]]` | prompt 134: a street block of city houses: `polygon_m` runs along the house fronts (the street wall line), four to six corners, also skewed. A corner house (`env_block_city_corner`) stands at corners of 70°–115°, a wedge house (`env_block_city_wedge`) at acute corners of 38°–70°, other corners leave the fronts short so the backs do not cross; the fronts between are filled without gaps from the straight pieces of 24, 20 and 16 m (the longest sum that fits, small joints spread between them), one gate house (`gates`, at most 2) in the middle of the longest front(s). The court gets trees, one or two sheds and, from 1 400 m², back houses (`env_house_town`, one per 4 000 m², at most three); `court = false` leaves it empty. Switches: `storeys` (storey counts of the straight pieces that may be used: 6 = the 24 and 20 m pieces, 5 = the 16 m piece; default both; brick: 5 and 4), `family` (facade family: `limestone` or, prompt 137, `brick`: the same plans one storey lower in dark red, yellow and red brick with oriels), `curves` (prompt 137, default false: at a corner of 115°–245° that turns by at least 5° the front bends round on curved pieces, `round(turn / 10.5°)` of them on an arc of 120 m symmetric about the corner's bisector: outer bends at convex corners, inner bends at concave ones; the fronts end where the arc ends. Draw a curved block edge as a polygon with a corner every 20° or so: two curved pieces and a straight one alternate), `damaged` and `ruined` (shares of houses that start `Damaged` or `Ruin`). Houses touch, so they are written without the placer's overlap test and block later objects with small boxes along their footprints; pieces on roads or water are left out (the report counts them) |
| `[[city_quarter]]` | prompt 134: blocks found between the roads of the sketch: inside `polygon_m` every connected area off roads, tracks and water that the roads close (areas cut by the polygon are left out) of `min_area_m2` (default 1 600) to 60 000 m² becomes a block: its convex hull, corners within 2.5 m of a straight line dropped, short edges (rounded junctions) closed, set back `setback_m` (default 2 m) from the road edge; then as `[[city_block]]` with the same switches. Turned grids, diagonals and ring roads (the concave side of a block along a ring loses the pieces that would stand on the road) all work. Prompt 136: areas that touch water (islands, promenades between a quay road and the river) are no blocks; `wrecks` (`at_m`, `damaged`, `ruined`): the block that holds the point gets these shares instead (a block in ruins). The road cells next to a block must lie inside the polygon (its outline beyond the bounding roads) |
| `[[palace]]` | prompt 134: a palace of two curved wings around a terrace: `center_m` (the center of the curve, 115 m as the wing model), `facing_m` (the direction it opens to), `pieces` (wing pieces per wing, default 3); a pavilion in the middle of the back, the wings to both sides and a pavilion at each end; `damaged`. Paint the terrace with a `[[square]]` |
| `[[council_hall]]` | prompt 137: a neo-gothic council hall whose front wall stands on the line `from_m` – `to_m` (a quay) facing `side` (`left` or `right` of the line, default left): pieces of 60 m along it, end pieces with their towers at both ends, middle pieces between; the clock tower (`tower`, default true) stands beyond `to_m`; `damaged` |
| `[[city_palace]]` | prompt 137: the classicist palace (middle piece and two side wings, 110 m) behind a paved forecourt: `center_m` the middle of its front line, `facing_m` the direction it faces, `forecourt_m` its depth (default 60 m); a railing round the forecourt with gate piers at its corners and a 12 m gate in the middle of the front; `damaged` |
| `[[station]]` | prompt 137: a terminal station: `front_m` the middle of the head building's front line, `facing_m` the direction it faces (a paved forecourt there), `bays` train shed bays of 40 m behind it (default 4), four tracks (`[[rail]]` without embankment) from inside the shed out of its open end and `rail_m` beyond (default 150 m; continue them with own `[[rail]]` lines); `damaged`. The pieces stand over the tracks |
| `[[castle_ruin]]` | prompt 139: a castle ruin: `polygon_m` the center line of its ring wall (corners in order); a round bastion (`env_ruin_bastion`, its gorge to the court) on every corner (`bastions`, default true), the curtain wall between them in pieces of 20 m (`env_ruin_wall`, the runs end 2 m inside the bastions, a share `breaches` (default 0.25) as `Breach` / `BreachSide`, a share `damaged` damaged), the gate (`env_ruin_gate`, passage across the wall) in the middle of edge `gate_edge` (corner `gate_edge` to the next, default 0), the keep at `keep_m` and the great hall at `palas_m`, both along the nearest edge; shrubs and boulders in the court (the ground stays grass). Its own random stream |
| `[[villas]]` | prompt 139: a villa quarter: along every road and track inside `polygon_m` plots `plot_m` (default 25 × 40 m) on both sides, each with a house of `kinds` (default `env_villa`, `env_villa_brick`) 5 m behind the front, its +X front to the street; round the garden a picket fence, a hedge or a low stone wall (`boundary`: `fence`, `hedge`, `wall` or `mixed`, the default: one per plot) with a gate in the front, left out on ways; up to `trees` (default 2) trees behind the house (young oak, beech, blossom, birch; bare in winter); a share `damaged` damaged or ruined. Its own random stream |
| `[[power_station]]` | prompt 137: the power station block (120 m along `axis_m`) around `center_m`, the chimney beyond its `+axis` end, a coal yard on the left of the axis (`yard`, default true: dark mud ground, a coal heap, a loading ramp, tubs); `damaged` |
| `[[quad]]` | prompt 134: a quadrangle around `center_m`: corner pieces at the corners of `size_m` (outer walls; 28.2 m plus a multiple of 40 m fills a side), 40 m wings between them, an entrance of at least 8 m in the middle of the first side (`axis_m`, default east); `damaged` |
| `[[avenue]]` | prompt 136: a paved road (`width_m`, `points_m`) with rows of trees at the offsets `rows_m` across its line (positive to the right of its direction), `spacing_m` apart (default 12 m), centered on every leg; the trees stand on the road itself (a boulevard's sidewalks) or beside it, not within 3 m of another way, on a square, a ring road or water, nor where another object stands. Avenues that end at a rondel stop at its paving in the sketch, so the middle stays an island for a monument. Prompt 144: in the Mediterranean biome the trees are stone pines only |
| `[[unmirrored]]` | prompt 136, symmetric maps: areas (`polygon_m`) the mirror leaves as drawn: heights and terrain inside keep the sketch's own samples (heights blend into the mirrored ground within 30 m of the outline), objects inside stay as placed in both halves without an image, and no image is made inside. For landmarks that differ between the halves (`iron_tower`: the garden with the palace in the west, the park with the tower in the east); list each area and its image. `check_symmetry` leaves them (and 4 m around) out. Maps without it are unchanged |
| `[[waterfall]]` | prompt 122: `top_m` (the rock edge) and `foot_m` (in the water); the generator writes the markers `waterfall_<n>_top` / `_foot`; Godot (`world/waterfalls.gd`) draws a ribbon of falling water over the ground between them with streaks running down, mist at the foot (`waterfall_mist`) and the river sound of the ambience as a 3D loop. Presentation only: no rule reads the markers, ground and water stay as they are |
| `[[pier]]` | prompt 122: a timber pier from the first point (shore) along the line: `env_pier_wood` segments of 10 m (`Span`), the last one `Boat` (two rowing boats moored beside it) unless `boat = false`. Written beside the object placer (it keeps out of water); the presentation stands piers on the water level (`map_objects.gd` `FLOATING_KINDS`). They block nothing and cannot be destroyed (scenery) |
| `[[rapids]]` | prompt 122: `count` stones (`env_rock` `Small`/`Medium`, block nothing) in the water within `width_m` of the line, not within 16 m of a bridge piece; the water foams around them. Deep water stays deep (no ford) |
| `[[village]]` | `count` loose buildings of `kinds` inside a polygon, turned along the nearest way within 40 m, a share `damaged` damaged or ruined, and `walls` short runs of broken mud-brick walls |
| `[[trench]]` | prompt 124: a trench line, written as prepared field works (see "Prepared ground"). `kind = "fire"`: the line becomes a zigzag trace of teeth `tooth_m` long (stretched to fit the line), each a fire bay pushed `depth_m` towards `facing_m` over the middle of the tooth (out at 20 %, back at 70 % of it); an MG nest in front of every `nest_every`-th bay, a dugout behind every `dugout_every`-th tooth; the simulation adds its own 1.5 m zigzag. `kind = "line"`: a fire trench exactly along the points (hand-drawn large jags, redans, closed cells), with MG nests at `nests_m` and dugouts at `dugouts_m`. `kind = "comm"`: a straight communication trench along the points. Kept free of objects (4.5 m, 3 m) |
| `[[wire]]` | prompt 124: prepared wire along a line, cut open `gap_m` wide (default 16 m) at the points `gaps_m` and wherever a lane crosses |
| `[[foxholes]]` | prompt 248: a prepared foxhole at every point of `points_m` (`[[field_work]] kind = "foxhole"`), kept free of objects (2.5 m) |
| `[[hedge]]` | prompt 221: a hedge along `points_m`: `env_hedge` pieces (`variant`, default `Bocage`) every 2.7 m, left out on ways. Prompt 249: `bank = true` lays hedgerow banks instead (`env_hedge_bank` of prompt 147: no vehicle breaks through, tank fire does not wear them down): 8 m pieces overlapping end to end (middles at most 7.6 m apart), `Short` pieces on legs under 8 m, every `trees_every`-th piece the `Tree` variant (0: none); no random numbers, later objects keep off |
| `[[lane]]` | prompt 124: a lane (`width_m`, `points_m`) through a crater field: no craters, wire open, no objects, no painted terrain (firm ground through the mud) |
| `[[crater_field]]` | prompt 124: about `density_ha` craters per hectare in the polygon (thinning out over `edge_m` towards the outline), calibers drawn from `calibers` (`[mm, weight]`), a share `water` with water in the bowl; none on lanes, ways or water, within 5 m of trenches, 2 m of wire, 25 m of bridges, near starts and supply points; centers at least 0.75 of the two radii apart (own random stream). Written as prepared craters |
| `[[marsh]]` | prompt 124: `count` puddles of `radius_m` (min, max) in the polygon: a 0.3 m dip of mud with standing water (`[[puddle]]`, presentation); none within 6 m of a way (own random stream) |
| `[[camp]]` | prompt 124: `items` (`kind`, `variant`, `count`) placed loosely in the polygon, turned along the nearest way (dumps, crates, barrels, woodpiles; prompt 202: parked trucks `env_truck_parked`) |
| `[[plank]]` | prompt 202: a plank road (`points_m`): 4 m pieces of `env_plank_road` end to end, every third worn; pieces that would overlap something are left out. Keep the legs axis-aligned (the bounds of pieces on a slant overlap each other). No path cost of its own |
| `[[wadi]]` | prompt 133: a dry river bed: `width_m`, `depth_m` (default 3.5), `points_m`; a gravel bed (the dirt track's ground), its rims falling over 14 m (under 60 % also on a slant: infantry crosses anywhere), sand on the rims; rows of large boulders (`env_rock` `Large`, 3 m apart) along both rims stop vehicles except within `ford_m` (default 40 m) of the points `fords_m`, where the rims run out over 32 m, and within 30 m of a bridge piece. A `[[crossing]]` on a wadi spans its bed like water (`stone_long` with a low `rise_m`). No water; maps without wadis stay bit for bit the same |
| `[[mesa]]` | prompt 126: a table mountain: `polygon_m` is its foot (rounded by cutting the corners twice, then frayed by `rough_m` of noise, default 8 m, an own noise stream), `height_m` the plateau above the basin. From the foot inwards a scree slope (a fifth of the height, at most 5 m, grade 35–60 %, boulders and a few outcrops on it, `boulders` per 10 m of foot, default 1) and a cliff (180 %, impassable) rise to the plateau; the mesa adds to the ground (the plateau keeps its gentle noise). `[[mesa.tier]]`: a step (`height_m` above the plateau's) or a hollow (below it, with a cliff down and scree at the bottom), on the plateau or on an earlier tier that holds its first point. `ramps_m` (of the mesa and of each tier): points on the outline where a ramp leads from the lower to the higher level: `ramp_grade` (default 20 %, under the 60 % limit; uphill speed 60 %), `ramp_width_m` (default 18 m bed: a tank needs 8 m plus 2 m beside it, also on a slant to the path grid) with a dirt track on it, half cut into the higher level (rock walls 150 %), half heaped onto the lower one (sides 50 %); a 35 m plateau needs 175 m of ramp. A mesa without ramps is scenery (buttes, rock needles). With a `name` the generator writes a marker `ramp_<name>_<k>` (tiers `ramp_<name>_t<i>_<k>`) 12 m beyond the top of every ramp (`map-reach` shows whether the plateau is in the main part; mirrored maps add their images as `…_image`) and prints every ramp's top and foot |
| `[[scatter]] kind = "scrub"` | prompt 126: dry scrub of bushes and stones (desert hollows) |
| `[[mesa]] climbs_m` | prompt 128: points on the outline of a mesa where a climb for infantry leads up: built like a ramp (half cut, half heaped) but `climb_grade` steep (default 38 %: under the 60 % limit also on a slant to the path grid, where the grid adds both gradient components) and `climb_width_m` wide (default 12 m; 16 m on a slant to the grid, so that a staircase of open path cells fits), without a track; two rows of large boulders (`env_rock` `Large`, 3 m apart, 4 m between the rows) across its cut stop vehicles, and its bed is kept free of other objects (woods, scree boulders). Markers `climb_<name>_<k>` (with `_image` on symmetric maps) 12 m beyond the top. A ring of rock is two C-shaped mesas (arc bands) with their ends apart: the gaps are passages at the level of the ground (`kessel_lake`) |
| `[[mesa]] slope_grade` (and on `[[mesa.tier]]`) | prompt 129: a terraced hill instead of a table mountain: the edge of the mesa (or tier) is an even slope of `slope_grade` (under 60 %; keep it at about a third: the path grid adds both gradient components on a slant, √2 × the grade) instead of scree and a cliff; its outline is frayed by the broad noise octave only (`rough_m`), the fine ones would steepen it. `cliffs_m`: sectors as pairs of points, clockwise on the map from the direction of the first to that of the second as seen from `center_m` (default the mean of the outline's points; two equal points: all round), where the top `cliff_m` of the slope (default half the step) is a rock band (180 %, impassable) and the slope below it gentler, the edge keeping its width; blended over 8 m across the bounding rays; debris boulders at the foot of the bands. `ramp_paths_m`: ramps along lines from the foot (on the lower level) to the top (on the higher one) whose bed rises evenly along them, so a ramp winding round a hill keeps a low grade; built like ramps (half cut, half heaped, `ramp_width_m`, a track, kept free of objects), markers `ramp_<name>_p<k>` (tiers `ramp_<name>_t<i>_p<k>`) 12 m beyond the last point; the generator prints each one's length and grade. `stop_vehicles = true`: two rows of large boulders (3 m apart, rows 4 m apart) along the middle of the slope outside its rock bands, ramps and climbs stop vehicles, not infantry (a track across the rows leaves a gap: draw foot ways with a gap there). A pit is a hollow tier with a ramp (`pit_hill`). Without `slope_grade` nothing changes (`cliffs_m`, `cliff_m`, `stop_vehicles` need it) |
| `[[mesa]] cliff_blend_m` (and on `[[mesa.tier]]`) | prompt 140: the width over which a rock band sector (`cliffs_m`) blends into the open slope across its bounding rays (default 8 m). Wider (40–50 m) the band fades out gradually instead of ending in a steep radial spoke. Without it nothing changes |
| `[[wood]] max_grade` | prompt 140: no trees where the ground is steeper than this grade (largest difference to the four neighbour samples over 2 m), so rock bands and the cut walls of ramps stay bare and show their rock; without it trees stand everywhere as before. `kind = "orchard"`: fruit trees (`env_tree_blossom`, bare in winter) on the wood's loose grid, for orchards in a `[[scatter]]` or small `[[wood]]` |
| `[[castle_ruin]] breach_edges` | prompt 140: edges (corner index to the next) whose middle wall piece is always an old breach (`Breach`, a way in for infantry), drawn after the random roll so the stream stays the same |
| `[[castle_ruin]] intact` | prompt 141: the intact mountain fortress (barracks) instead of the ruin: a round tower (`env_fortress_tower`, door to the court) on every corner, the curtain wall with its roofed wall walk (`env_fortress_wall`, 20 m pieces, no breaches; `damaged` share damaged), the gate building (`env_fortress_gate`, 10 m passage) in the middle of `gate_edge`, a round tower at `keep_m`, the hall (`env_fortress_hall`) at `palas_m` and the chapel with its tower (`env_fortress_chapel`) at `chapel_m`, both along the nearest edge; two parked trucks in the court |
| `[[cathedral]]` | prompt 141: the baroque church in its pieces: `center_m` the middle of the whole church (71 × 35 m), `facing_m` the direction its twin-tower front faces; two towers (`env_cathedral_tower`, each falls on its own) 12 m to each side of the axis, the nave with the crossing dome (`env_cathedral_nave`) and the choir (`env_cathedral_choir`) behind; `damaged` |
| `[[airfield]]` | prompt 141: an airfield: the runway `runway_m` (two points; `width_m`, default 50 m) as a paved road; with `apron_m` (the apron's middle beside the runway, `apron_size_m` along and across it, default 260 × 70 m, paved, a 20 m taxiway to the runway) `hangars` (default 2, side by side behind the apron, their doors to it; a share `open`, default 0.5, with the doors open), the control building at the apron's far end, `barracks` (default 4) behind the hangars, `fuel` dumps (default 6) at the near end; the field (runway plus 30 m) kept free of trees and houses, a wooden `fence` (default true) round it `margin_m` (default 110 m) off the runway (broken where ways cross); `damaged` |
| `[[rail_yard]]` | prompt 141: a station with its tracks: `tracks` (default 6) parallel tracks (`[[rail]]` without embankment) from `from_m` to `to_m`, the first on the line, the others beside it away from the station, 4.5 m apart and 9.5 m around each of `platforms` (default 2) island platforms with canopies (`env_platform_roof`, pieces of 30 m over `platform_m`, default 180 m, about the station); the station building (`env_station_building`, its platform and canopy to the first track) on `side` (`left` or `right` of the line from `from_m`, default left) at `station_at` (share of the length, default 0.5) with a paved forecourt; the engine shed (`env_engine_shed`, three spur tracks out of its doors) beyond the last track at the `to_m` end, the signal box (`env_signal_box`) and a goods shed (`env_warehouse` with a loading ramp) at the `from_m` end (`engine_shed`, `signal_box`, `goods_shed`, default true); `damaged`. Continue the line with own `[[rail]]` |
| `[[rail]] viaduct_m` | prompt 141: the section of the line between two points (projected onto it) on arch spans of a masonry viaduct (`env_viaduct_arch`, 20 m each, scenery on top: no trains, nobody walks on it; open under the arches): the rail is cut there (no ballast bed, no embankment, no poles under the viaduct); the track runs straight between the ground at the section's ends (plus `embankment_m`); every span takes the height variant (10, 13, 16, 19, 22, 25 m) nearest to what the ground under its middle needs, and the ground there is moved by at most 1.5 m to its foot; where under 8.5 m are needed, the line runs on an embankment of its own (1:2 slopes, a ballast bed). `passages_m`: points where roads pass under: the spans are shifted (in 0.5 m steps) so that they lie as far from the piers as they can. Road viaducts: a drivable top needs a deck (bridges are axis-parallel and close the ground under them), see "Long bridges" and `stone_long` |
| `[[city_block]] family = "alpine"` | prompt 141: the alpine family (the plans of the limestone houses: five, four and three storeys of colored plaster, red tile hip roofs with dormers, oriels; no curved pieces). `arcades = true` gives every front an arcade walk, `arcade_edges` (edge k from corner k to the next of `polygon_m`) only some (the square, the main street); the other fronts use the variant `Plain` with shops. `[[city_quarter]] arcades` likewise for all its blocks |
| `[[city_block]] family = "south"` | prompt 144: the family of a southern city (the plans of the limestone houses: five, six and four storeys of plaster in a southern paint per house, louvred shutters, single balconies with iron railings, flat-pitched hip roofs of monk-and-nun tiles or roof terraces; no curved pieces). Its courts get a Mediterranean back house (`env_house_med_two`) and stone pines, cypresses and olives instead of the town house and oaks (the same random draws). `[[city_quarter]] family = "south"` likewise; quarter blocks keep off the stadiums, palazzi and sports grounds (their middles) |
| `[[stadium]]` | prompt 144: an open stadium of the 1920s / 1930s round `center_m`: `length_m` × `width_m` (default 250 × 190 m; rounded to 160 m plus a multiple of 30 m each way), the long axis turned by `turn_deg` (0, 90, 180, 270; 0: east–west). Straight stand pieces (`env_stadium_stand`, 30 m, the terraces to the field) along both sides and ends, each corner a quarter round of five curved pieces (`env_stadium_curve`, 18° on a ring of 80 m outer radius); gate buildings (`env_stadium_gate`, a 10 m passage) in the straight pieces nearest to `gates_m` (default: the middles of both ends), a paved forecourt `forecourt_m` (default 40 m) deep and 70 m wide before each and a paved strip through the passage; inside a grass field, the 400 m track of cinder (the dirt track's ground, `track`, default true) and the line markings (`env_pitch_lines` `Track`, `Football`); the whole area levelled (25 m margin, blended over 45 m) and kept free of trees and houses; shares `damaged`, `ruined` of the pieces. `small = true`: a small ground, the field `length_m` × `width_m` (default 120 × 80 m) with one stand of straight pieces along its +side and low banks (`Bank`) on the other three, open corners, no track and no gate (the pitch where it fits). Its own random stream |
| `[[palazzo]]` | prompt 144: a palazzo round `center_m`: corner pieces (`env_palazzo_corner`) at the corners of `size_m` (outer walls), wings of 40 m (`env_palazzo_wing`) between them (27.6 m plus a multiple of 40 m fills a side, else the joints are spread), the middle wing of the side along `axis_m` (default east) is the `Gate` variant (a passage for infantry into the court); a fountain in the middle of the court and a stone pine or cypress in each quarter; `damaged`, `ruined` |
| `[[palazzine]]` | prompt 144: a quarter of palazzine: along every road and track inside `polygon_m` plots `plot_m` (default 22 × 26 m) on both sides; a share `density` (default 0.9) with a palazzina (`env_palazzina`, the designs `Intact`, `B`, `C` mixed 45 / 30 / 25 %) 3 m behind the front, its +X front to the street, the rest gardens with two trees; on the street an iron railing (`env_railing_iron` segments) with a gate between two piers (`railings`, default true); up to `trees` (default 1) stone pines or cypresses in the garden behind (bare oaks in winter); shares `damaged`, `ruined`. Plots that would overlap a house placed before are left out (corners of crossing streets). Draw streets about 64 m apart (two rows of plots back to back). Its own random stream |
| `[[sports_ground]]` | prompt 144: `field` "football" (a pitch with its lines, default 120 × 80 m), "tennis" (`courts`, default 4, side by side, each 18.3 × 36.6 m with its run-off, clay: the dirt track's ground) or "track" (a 400 m track of cinder round grass with a pitch, default 190 × 105 m) around `center_m`, the length along `turn_deg` (0, 90, 180, 270); levelled; a low picket fence round it with a 5 m gate (`fence`, default true), a changing house (`env_house_med_small`) outside a corner (`changing`, default true) |
| `[[canyon]]` | prompt 146: a branch of a canyon cut into a plain: `points_m` the center line (the river) in the direction of the flow, per point `floors_m` (width of the floor) and `levels_m` (height of the floor), `plain_m` (the height of the plain, the same on every branch), `rough_m` (fray of the walls, default 6 m; an own noise stream). Away from every branch the ground is lifted to the plain; towards a branch it falls in **banded walls** to the floor: scree at the foot (at most 4 m, 35–60 %), then bands of at most 20 m that rise in an S-curve at 210 % on average (315 % at the steepest) and ease into a narrow shelf between them, everywhere steeper than the 60 % the path grid lets through (closed to everybody; a 2 m sample rises at least 1.2 m beyond the scree). A **terrace** (`[[canyon.terrace]]`: `side` `left` or `right` of the line's direction, the stretch `from_m` – `to_m` projected onto the line, `width_m`, `taper_m`, default 60 m) is a level bench halfway between floor and plain: the lower wall rises to it, the upper wall from it (with scree at its foot); its width varies by up to a quarter along the line (an own noise) and narrows to nothing over `taper_m` at both ends. Branches that fork or join (round an island) are joined by taking the deepest cut; a waterfall is a step in `levels_m`. Keep the center line's curves wider than the reach of the walls on their inner side (the nearest point of the line jumps there and the walls with it; `red_canyon`: fillets of 450 m). Maps without canyons stay bit for bit the same |
| `[[canyon_ramp]]` | prompt 146: a ramp for vehicles along a line from a lower level of the canyons (the floor, a terrace) to a higher one (a terrace, the plain): its levels are the canyon's at the first and the last point, the bed (`width_m`, default 18 m) rises evenly along the line with a track on it; cut into the wall above (150 %), below it only a shoulder of fill 12 m wide, then a steep edge (a ramp high up a wall pours no fan of fill down to the floor). Drawn as a **ledge**: the bed's outer side follows the wall at the bed's height (a design script finds it with the profile and its noise), so it is cut in, not heaped. Markers `descent_<name>_foot` (12 m before the first point) and `descent_<name>_top` (12 m beyond the last); the generator prints each one's levels, length and grade |
| `[[crossing]] kind = "steel_arch"` | prompt 146: one steel through arch of 244 m (`env_bridge_steel_arch` `Arch244`, prompt 115) centered on the point over a gorge whose rims lie inside its ends: nothing is narrowed or heaped, the deck runs at the height of the ground at both ends (the plain; at most 3 m apart, the gorge at least 8 m inside each end, else generating fails); paved roads from 16 m inside each end to 70 m beyond it (none down the gorge below the deck); the whole deck kept free of objects |
| `[[mesa]] ledges` | prompt 146: the mesa's `ramp_paths_m` are ledges cut into its wall like `[[canyon_ramp]]`: a 12 m shoulder of fill below the bed instead of fill spreading over the plain (no apron of scree a vehicle could climb beside the ledge). Without it nothing changes |
| `[[wood]] kind = "canyon"` | prompt 146: sparse growth of a red rock upland: low olive trees (grey-green in the desert look, standing in for junipers), camelthorn, agaves and stones |
| `[[bocage]]` | prompt 147: bocage inside `polygon_m` (`gen_sketch/bocage.rs`): a lattice of irregular four-sided fields of `size_m` (shortest and longest edge, default 120–280 m; rows across `axis`, default east, each row cut into fields of its own widths, wavy row borders, jittered corners; an own random stream from the seed and the index), each with a crop from `kinds` (`grain`, `green`, `ploughed`, `stubble` (grain with rows of haystacks), `meadow` (single trees), `orchard` (young oaks 12 m apart in rows along x and y: a row of path cells stays free between two rows); default grain, green, stubble, meadow, ploughed) painted on its grass 4.5 m inside the border and 8 m off ways. Hedgerow banks (`env_hedge_bank`, 8 m pieces end to end with an overlap, `Short` 4 m for short runs, a share `trees` (default 0.25) with a tree, `thin` (0.05) with a gap in the growth) stand on every field border, on both sides of every way through the area (their middle `(width / 2 + 2.5).max(7.5)` m off the way's line: a lane keeps 13 m between the banks, so that a chain of path cells stays open at any heading, also where pieces meet) and along the outline (`edge`, default true; left out within 6 m of a wayside bank); runs are cut at ways, water and what stays out: villages, towns, woods, fields, patchworks, camps, castle ruins, villas, squares, lakes, farms (58 m), starts (72 m), supply points (28 m), crossings (32 m), buildings, works and `exclude_m` polygons. **Gaps:** the generator closes the 4 m path cells the pieces overlap (the simulation's rule) and labels the free ground: the parts that touch a way or the ground outside are the network, every other part of over 1 600 m² is a field (smaller pockets between banks, woods and water join nothing); the map's edge, deep water and woods are closed. Fields are joined in a random order, each over a gap to a part already joined (the network or a field), a field with at most `gaps` (min, max; default 1, 2) gaps, three where no neighbour is left; then a share of the fields with one gap gets a second one, a few (`three`, default 0.06) a third. A gap lies in the middle 70 % of the border two parts share, at least 24 m from another gap of the same run and never on the straight line through the field from another gap of it (within 22 % of the field's size of its middle), so a way across fields zigzags. It is cut as wide as needed to open a path cell across the bank (5 to 9 m, tried on the local grid; a place where no width up to 12 m opens one is not taken), most with a field gate (two `env_fence_wood` pieces, they block nothing). A share `open` of the field border runs stays without bank. The generator reports fields, gaps per field, pieces and gaps over 9 m in its summary. Without `[[bocage]]` nothing changes |
| `[[road]] sunken_m` | prompt 147: a sunken lane: the way and its verges lie this much below the ground (1.2 m on the maps) and rise to it over 5 m beyond the banks of a bocage (under 40 %: infantry climbs out anywhere) |
| `[[river]] levels_m` | prompt 149: a water level for every point of the line (m, in the heights of the map, interpolated along it): a brook that falls in steps, two points a few meters apart with different levels are a waterfall (add a `[[waterfall]]` for the picture). The water stays at least 0.3 m below the ground beside it (`h.min(natural) − 0.3`), the banks fall to it over `valley_m` like those of a river through hills; fords, bridges and narrowing work as before. Without it nothing changes |
| `[[mesa]] climb_paths_m` | prompt 149: winding stair paths for infantry along lines from the foot to the top: the bed (`climb_width_m`, default 12 m; 16 m when the legs run on a slant to the path grid) rises evenly along the line, the wall is cut back above it (150 %), below it a wedge of fill drops at once (300 %, no shoulder a vehicle could drive along); two rows of large boulders (3 m apart, the rows 4 m apart) across the bed 28 m from the foot (above the scree, where the bed is already cut in) and 12 m from the top stop vehicles, log steps (`env_climb_steps`) run up the middle; the bed is kept free of other objects; markers `climb_<name>_p<k>` 12 m beyond the top. Keep the grade under 30 % (on a slant the grid adds both components) and a hairpin's radius at 15 m or more (a tighter turn left steep cells between the legs) |
| `[[mesa]] over` | prompt 149: the mesa rises over the others instead of adding to them: the ground takes the higher of it and the sum of the other mesas (`max`). A frame of rock massifs whose walls stand on plateaus, pulpits and a summit that run on under it, without steps on its top where their hidden edges lie and without the trench that opens where two rock edges meet at their feet. Without it nothing changes |
| `[[start]] blend_m` | prompt 149: the start's 60 m of flat ground blends back into the land over this distance (default 40 m); short (4 m) on a rock pulpit, whose walls would otherwise be smoothed into a slope |
| `[[crossing]] infantry_only` (prompt 149) | also on a `wood` crossing (a footbridge: hedgehogs beyond both ends of the deck) and on a `ford`: stepping stones, two rows of large boulders (`env_rock` `Large`) across the way on each bank 3 m and 7 m beyond the water's edge (`v` ±9 m: wider than the 14 m of shallow water), small and medium stones in the water along the axis |
| `[[unmirrored]] kind = "objects"` | prompt 149: only the objects inside stay as drawn (a church on one bank, a town hall on the other), the ground is mirrored like the rest |
| `[[cliff]]` | prompt 243: modular rock cliff walls (`env_rock_cliff`) along `points_m` with valley direction vector `facing_m` (`[fx, fy]`, x east, y south) so each module's steep `+X` face points into the valley. Optional `height_m` (default `0.0`): when `> 0`, shapes a smooth upper ridge behind the wall (`-facing` side) with a level valley foot in front. Optional `boulders` (default `true`): scatters leaning outcrops, scree rocks and bushes along the valley foot. Optional `forest_top` (default `true` outside desert): crowns the upper edge (`-facing`) with dense conifers, occasional deciduous accents and bushes. Automatically clears roads, tracks, railways, bridges, starts, supply points, mesa ramps and water; respects `mirror` (`point`, `north`, `west`) including asymmetric `+X` valley facing; sketches without `[[cliff]]` stay bit-for-bit unchanged |
| `[range]` | prompt 150: a mountain range over the canyons' plain (needs `[[canyon]]`): rock cones on a jittered grid `spacing_m` apart (default 80 m; each moves up to 30 % of it off its cell's middle), heights drawn from `heights_m` above the plain (default 70–130 m), flanks of `grades` (min, max; or one `grade`, default 0.8), and the big `summits_m` (`[x, y, height above the plain]`, with `grade`); the ground is the highest cone, so it is steeper than the 60 % limit everywhere (the generator refuses cones too low to cover the plain at their spacing and steepest grade). With a range the canyons' walls rise on beyond the plain at their grade until they meet it, and a branch no longer counts far from its line. Its own random stream. Maps without it stay bit for bit the same |
| `[[canyon]] wall_grade`, `lower_wall` | prompt 150: the walls rise at an even `wall_grade` above the scree instead of in the bands of 210 %; `lower_wall = [height, grade]` (with `wall_grade`, without terraces): the lowest `height` m rise at the gentler `grade` (a foot of forest and snow under the rock). Without them the banded walls of before |
| `[[canyon_ramp]] climb` | prompt 150: a stair path for infantry along the line instead of a ramp (bed `width_m`, default 12 m; 16 m on a slant to the path grid): no track, the wall cut back above the bed (150 %), a drop at once below it (300 %), two rows of large boulders near each end and log steps up the middle (as a mesa's `climb_paths_m`), the bed kept free of other objects. Keep hairpins at a radius of 20 m or more |
| `[[crossing]] variant` | prompt 150, `steel_arch` only: `Arch120` lays the 120 m steel arch (deck 15 m over its foot) instead of the 244 m one; the gorge's rims must lie 8 m inside its ends |
| `[[river]] deep` | prompt 150: deep water over the whole width (a river in a gorge: no shallow margin to wade along, no ford but the drawn ones) |
| `[[wood]] max_height_m`, `min_grade` | prompt 150: no trees above this height of the map (the tree line) and none where the ground is less steep than `min_grade` (forest on the mountain sides, none on the floors); `[[scatter]]` honours `max_grade` and `max_height_m` too. Without them as before |
| `[[tunnel]]` bore | prompt 150: nothing stands over a tunnel's bore (within 7 m of its line): an object on the surface also closed the tunnel's cell under it |
| `[[crossing]] kind = "lock"`, `"weir"` | prompt 151: a lock (`env_lock` `Gate20`: the water narrowed to its 12 m chamber within 18 m of the point, tapering out over 70 m; deck 20 m) or a weir (`env_weir` `Span28`: the water narrowed to 20 m; deck 28 m) on the axis like a bridge: a single-lane deck (3.5 / 3 m) for infantry and vehicles up to 10 t, massive (never blown up or shot down), its deck `rise_m` (default 0.8 m) over the highest bank under it (a canal's berm), ramps of 12 %, a track over it |
| `[[canal]]` | prompt 151 (`gen_sketch/polder.rs`): water `width_m` wide along `points_m` (straight legs with soft bends; a ring repeats its first point at the end and has no end caps), **deep from wall to wall** (closed to vehicles and infantry), steep fortified banks, no beach: the surface at `level_m` (default 1 m), the bed 0.82 m below it at the walls (so the presentation draws the water at `level_m`) and 2.6 m in the middle. Along each wall a berm `berm_m` wide (default 3 m, 5 m with a towpath) 0.6 m above the water; `dikes` (`both`, the default, `left` or `right` of the line's direction, `none`) rise from the berm at 1 : 3 to a crown `crest_m` wide (default 6 m) at `dike_top_m` (default `level_m` + 3) and fall at 1 : 3 to the ground; a side without a dike keeps the berm and falls gently into the ground (a quay where the land is higher: a town island). Switches: `crest_way` (`track` or `road` along the middle of every crown), `towpath` (a track on the berm), `trees` (a row of oaks and beeches 11 m apart at the dike's outer foot, or on the berm without a dike) and `reeds` (a 1.8 m strip of mud at the wall, where the presentation's reed band grows), each `left`, `right` or `both`. Crossings narrow a canal like a river (stone and timber bridges, locks, weirs) while its dikes keep their line: the land won from the water lies at the berm's level (an abutment); its ends (not of a ring) carry no dike, so a canal that ends in another one opens into its water and the other's dike runs on |
| `[[dike]]` | prompt 151: an earth bank along `points_m`, built of the height raster (no object): a crown `crest_m` wide (default 6 m) at `top_m` (the height on the map), flanks of 1 : `slope` (default 3), `way` (`track` or `road`) along the crown. Open to every vehicle: along the crown at full speed, up a flank of 1 : 3 (33 %) at about a third of it (uphill rule of `data/terrain.toml`). Where a road or track of the sketch or a crossing's approach crosses a dike (also a canal's dikes), the flanks fall at 12 % within 1-9 m of the way (a ramp along it) instead of 1 : 3 |
| `[[polder]]` | prompt 151: low land: the ground inside `polygon_m` at `level_m` (default 0 m: on a map whose canals stand at 1 m, 1 m below their water) with 0.3 m of noise, blended into the ground outside over 15 m of the outline (the starts', farms' and supply points' flat places take that level). With `fields` (default true) the polygon is cut into rows `strip_m` wide (default 30-60 m) across `axis` (default east), each row into strips `length_m` long (default 200-400 m) of `kinds` (`meadow`: grass, `grain`, `beet`: the green field, `fallow`: tall grass, `ploughed`; default a quarter meadow, the rest crops), painted 2.5 m inside their edges; between the rows **water ditches** `ditch_m` wide (default 2-4 m): shallow water (30 % speed for everybody, no rule gives infantry cover in it), the bed 0.6 m below the polder; grass balks of 6 m between the strips of a row. Ditches keep 1.5 m off every way, 4 m off flat places and out of `exclude_m` polygons and the outline's last 3 m. Willows on the ditches' banks (`willows` per 100 m of ditch, default 0.5; bare trees in winter) and a cattle fence (`env_fence_wood`) along one long side of a share `fences` of the meadows (default 0.3), from an own random stream. No wood. `fields = false` only sets the level (a town island on a mound). A **reed corner** is drawn with existing tables: `[[paint]]` tall grass over it, mud and shallow water in blotches (`noise_m`, `cover`), `[[marsh]]` puddles and a few birches (`[[scatter]] kind = "birch"`): the presentation's reeds grow on the banks of the open water, vehicles crawl through mud (40 %) and water (30 %), the birches give forest cells (sight, ambush) |
| `[[gable_row]]` | prompt 151: a closed row of narrow gabled houses (`env_house_gable`) along `points_m` (a street's middle line) on its `side` (`left` or `right` of the line's direction): each house's street front (its +Y, the gable and the door) turned to the line `setback_m` (default 3.5 m) off it, side by side `gap_m` apart (default 0.3 m), the designs `designs` (default `Intact`, `B`, `C`) drawn per house, a corner house (`env_house_gable_corner`) at both ends with `corners` (default true), a share `damaged` damaged (a third of them ruined); a house that would stand on a way, water or another object is left out. Its own random stream. On a curved line (a ring lane) the houses follow the curve, gaps open on the outside |

The generator shares the object placer, woods and farmsteads with
`gen_land` (its `Objects` now also takes maps that are not square;
`gen_land`, `gen_city` and their maps stay bit for bit the same). Like every
generator it uses only basic arithmetic and `sqrt`; a test generates every
sketch map twice and compares the files.

| Map | Sketch | Size | Biome, weather | Starts | Supply points |
|---|---|---|---|---|---|
| `river_fields` | broad river west–east with an island, main road north–south over a stone bridge, timber bridges east and west, a ford in the west; barracks rows and a paved square in the north, hut camps in rings, a rondel square with houses and many fields in the south; woods in the north, east and south | 1.6 × 1.6 km | forest, clear | team 0 south (players 0, 2), team 1 north (1, 3) | stone bridge, timber bridge east, north farm, paved square, rondel, camp |
| `river_fields_winter` | the same sketch (`base`) | 1.6 × 1.6 km | winter, snow | as above | as above |
| `river_fork` | a river from the north and one from the east meet in the west and flow on south; a shot-up village of loose houses (three quarters damaged or ruined), broken walls and trampled sand in the angle and south of it, many branching tracks; nine bridges (three over the north river, four over the east river, a road and a railway bridge over the river after the fork); a railway across the south; woods north-west, north-east and south | 1.6 × 1.6 km | forest, clear | team 0 east (player 0) and south-west (2), team 1 north (1) and west (3); 1v1 meets over the east river in the village | north village, west bridges, east bridge, south village, railway, east track |
| `island_chain` | islands and peninsulas in the sea, one road from the north-east to the south-west over four stone bridges on 30 m causeways; two long shoals (from the north-east cape to the wooded island, and between the west woods and the south-west land) are the second way for tanks; farms, five fields, woods, ponds on the wooded island; islands at the edges without access | 1.6 × 1.6 km | forest, clear | player 0 south-west, player 1 north-east (1v1 only) | east islet, west islet, crossroads, field farm, wooded island |
| `desert_lagoon` | desert by the sea in the north-east; a strait leads into a branching lagoon (bays) with four dams: stone bridges at the mouth and at the junction in the middle, timber bridges over the west channel and the east branch, a dam without bridge at the west junction; a land neck in the south; winding tracks, scattered desert houses, a small town in the east, palm and bush groves north-west and south | 1.6 × 1.6 km | desert, clear | team 0 east (players 0, 2, 4), team 1 north (1, 3, 5) | north village, town, inner land, south houses, west houses, neck |
| `winter_town` | a small town of about 770 buildings on both banks of a river from north to south, two stone bridges and a timber bridge in the south, a square with church and town hall, halls, a quarter in the north-west, outlying farms east and west, conifer woods all around, country roads to every edge | 1.6 × 1.6 km | winter, snow | team 0 west (players 0 north-west, 2 west), team 1 east (1, 3) | square, north-west quarter, east crossroads, south town, east road, south bridge |
| `river_town` | a small town of about 880 buildings in a river bend: the river winds from the north through a loop and the town to a junction and on to the south-east, an arm from a lake with an island in the west joins it, a second lake with an island in the north-east; eight bridges (five stone); quarters on the far banks, warehouse quarters west and east, a walled church on a height in the north-east (the picture's castle), two rock heights, fields at the edges, much wood; motorway, roundabouts, sports and golf grounds became country roads and meadows | 3.0 × 2.0 km | forest, clear | team 0 west (players 0 north-west, 2 south-west), team 1 east (1 north-east, 3 south-east) | town square, north quarter, west gate, warehouses west and east, south and south-east village, castle hill |
| `valley_fields` | a river in great bends across the map, an arm from the north and a branch through rock hills with rapids to the south-east; nine bridges (six stone); in the west a town of halls and street blocks around a station yard (railway to the south-west), villages in the middle and east between eight patchworks and about forty single fields, rock heights in the east and south-west, a walled church on a height | 3.0 × 2.0 km | forest, clear | team 0 west (players 0 south-west, 2 north-west), team 1 east (1 south-east, 3 north-east) | station, town square, north-west fields, central village, north-east village, south village, castle hill, rapids bridge |
| `river_valley` | a cut-out of a valley: a broad river in an arc from north to south between wooded hills (three summits up to 28 m, two with a walled stone-house stand-in for a lookout tower), a town on the west bank with a street grid, an old core at the south bridge, a suburb ring, halls; a gravel pit with a lake and an island in the north-west; a trunk road and a railway over two stone bridges in the middle, a small harbour basin and a stream in the east; patchworks of fields; simplified so that it is a landscape of this kind, not a town plan | 3.6 × 2.0 km | forest, clear | team 0 west (players 0, 2), team 1 east (1, 3) | old town, town centre, harbour, halls, east village, south bank, gravel pit, east lookout |
| `archipelago` ("Inselreich", prompt 122) | eight islands around a ring-shaped middle island with a lagoon and an islet; six long stone bridges of four to six high arches (80–120 m, `stone_long`) and a short stone bridge over the creek west of the lagoon; three rock mountains with snow-capped tops (north 150 m, north-east 115 m, south-west 125 m) and four rock hills, three waterfalls with rapids below them, six villages with churches (the north-east one larger, with a town hall), nine patchworks of grain and green fields, dense conifer woods, sand bays, six timber piers, twenty rock islets; fords link the islands of a side (north-west–west, north-east–east). Look `vivid` | 3.6 × 2.4 km | forest (vivid), clear | team 0 west (players 0 west island, 2 south-west island), team 1 east (1 north-east island, 3 south-east island) | lagoon north and south, north pass, west and east bridgehead, north-west, east, south-west and south-east village, south-west and north-east pass |
| `river_front` ("Flussfront", prompt 123) | an artillery duel over a broad river (below): the river west–east through the middle: two arms round a head of land at each end, 770 m wide in the middle with many wooded islands, rocky banks, rapids and four fords; 44 stone bridges (`stone_long`, 80–160 m, small islands between the bridges of a chain); a town with square, town hall and church on each bank on the straight main road, ring roads joining the bridgeheads, farmsteads, golden and green fields, conifer and mixed woods, a mountain range vehicles can drive in each corner (summits 55–95 m, a track to each main summit), four table mountains with rock walls and ramps at the west arms, hills behind the towns; four gun positions per side on reverse slopes (`battery_*`), observation hills on the banks, MG bunkers and trenches at the bridge ends, stone houses as bridge towers. Strictly mirror-symmetric (`mirror = "north"`) | 3.6 × 2.0 km | forest, clear | team 0 north (players 0 west, 2 east), team 1 south (1, 3) | center island, west and east island, the two town squares, the four observation hills |
| `trench_line` ("Grabenlinie", prompt 124) | a deadlocked trench war in the mud (below): a brook runs diagonally through the map and a road crosses it at a right angle through a ford in the middle; around the ford a round no man's land of shell craters (110 per hectare, 45 % with water) inside a ring track with two timber bridges, a shot-up house on each bank; north and south of the ring a trench system of large jags (front line, a second line jagged the other way, support line, communication trenches, MG nests, dugouts, two rows of wire); west and east of the ring a low rise with two gun positions in sandbag pits and a camp; fords on the flanks, remains of woods at the edges. Point-symmetric (`mirror = "point"`), look `mud` | 2.4 × 2.0 km | forest (mud), clear | team 0 north-east (players 0, 2), team 1 south-west (1, 3) | the ford in the middle, the two ring bridges, the houses in the ring, the gun rises, one point in each trench system |
| `river_fork_front` ("Front an der Flussgabel", prompt 125) | a front across a fork of three rivers, **deliberately not symmetric** (below): the main river from the north-west through the middle to the south-east, a tributary from the north (through the heights, `through_hills`) and one from the south meet in no man's land; two trench systems across the map with front and support lines, communication trenches, two rows of wire with gaps, three lanes of craters (3 700, 65 per hectare between the wire); the north holds wavy heights with woods (crest 30–40 m, front trenches on a gentle forward slope), gun positions on the reverse slope at the edge of the wood and behind the height over the fork, villages and farms between the rivers, a wood in the north-west; the south holds the flat plain with villages up to the front, fields, roads in every direction, gun positions in and beside villages; ten bridges (two north rear, two in each trench system, four south rear) and two fords (south). Look `mud` | 3.6 × 2.0 km | forest (mud), clear | team 0 north-east on the heights (players 0, 2), team 1 south-west behind the villages (1, 3) | the fork, the height over the fork, a bridge in each trench system, a village on each side, the wood in the north-west, the middle village and the hamlet east of the main river (south) |
| `mesa_desert` ("Tafelberge", prompt 126) | a desert of table mountains (below): flat basins with hollows of dry grass and scrub, from which mesas rise with cliffs over narrow scree: edge plateaus in the north-west (split by a lane from the corner), north (with a ridge along the north edge to the east) and east, each with steps and hollows, and their images; middle mesas, a ring of buttes and rock needles around an open centre; 18 ramps per half (`[[mesa]]`: 12 from the basins, 6 to steps and into hollows), tracks between the basins and to the ramps, two abandoned farmsteads with wells per half. Point-symmetric (`mirror = "point"`), look `mesa` | 2.4 × 2.4 km | desert (mesa), clear | team 0 north-west and north-east corner (players 0, 2), team 1 south-east and south-west corner (1, 3); 1v1 north-west against south-east | the open centre, the big butte of each half, the north-east and south-west basin, the hollow on the north-west and south-east plateau |
| `kessel_lake` ("Kesselsee", prompt 128) | an own design accepted by the user (below): a rock ring (the "Kessel", two C-shaped `[[mesa]]` arcs, 22 m) with a passage in the north and the south and a hamlet on the meadow inside, a ring track around it; a lake in the north-west and its image in the south-east with beaches, an islet and a sandbank, two fords (`[[shoal]]`) from the shore over the islet to the beach; mountains in the north-east and south-west corner (up to 123 m, rock and conifers); a street village north and south with fields, farmsteads, small woods; infantry climbs over each arc (`climbs_m`). Point-symmetric (`mirror = "point"`), look `rock` | 2.0 × 2.0 km | forest (rock), clear | team 0 west (players 0 west, 2 south), team 1 east (1 east, 3 north); 1v1 west against east | the hamlet in the Kessel, the village north and south, the ford north-west and south-east |
| `pit_hill` ("Grubenhügel", prompt 129) | an own design accepted by the user, built on relief (below): a terraced hill in the middle (`[[mesa]] slope_grade`: 32 % slope to an upland ring at 35 m, the top at 60 m) with rock bands on half of each slope, boulder rows on the open quarters of the top's slope, two winding ramps (under 9 %), a mining village and two pits (10 m) on the top; a long side ridge (30 m) west and east beyond a dip, a ring track around both; a stepped mountain range along the north and south edge (only the foot drivable, up to 115 m); lake bays north-west and south-east with a peninsula and an islet; a railway along the west and east edge with a station and a loading yard; hamlets at the mountain foot, rocks, small woods. Point-symmetric (`mirror = "point"`), no look (earth shows on the slopes) | 2.0 × 2.0 km | forest, clear | team 0 west (players 0, 2), team 1 east (1, 3); 1v1 player 0 against 1 | the top of the hill, the stations, the hamlets, the ridges, the peninsulas |
| `omega_bend` ("Omegaschleife", prompt 130) | an own design accepted by the user (below): a river from west to east swinging into an almost round loop (an omega) towards the north edge; a peninsula in the loop with a small village and a church, joined to the south by a neck of about 300 m; four long stone bridges (`stone_long`, five arches each): two north–south over the straight reaches, two west–east over the loop sides from the north quarters onto the peninsula; north quarters with a farmstead, a field and woods, reached only over bridges; the wide meadow of the south with hamlets at the bridgeheads and the starts, wood strips west and east of the middle, small woods, fields, a pond in the middle and a small station at the south edge; few houses, much meadow and wood, every way curved. Mirror-symmetric west against east (`mirror = "west"`) | 2.0 × 2.0 km | forest, clear | team 0 west (players 0, 2), team 1 east (1, 3); 1v1 player 0 against 1 | north of the pond, the peninsula village, the station, the loop bridges, the south bridgeheads, the start hamlets |
| `battery_heights` ("Batteriehöhen", prompt 131) | an own design after a template picture (below): a river north to south in a wide S-curve under three long stone bridges, marsh in the inner bends, zigzag trench lines with wire on both banks, a switch line across each side's valley; on each side a big height (65 m plateau, rock bands towards the valley, two winding ramps) and a smaller one (47 m, one ramp) with conifer and mixed wood, eight prepared gun positions a side (five front, three rear), two observation points on the lips of the rock bands; a camp with halls on the main road, a smaller one on the smaller height, a hamlet at the north bridge, a village with a church, farms and fields. Point-symmetric, built for 2 against 2 with a lot of artillery | 4.0 × 4.0 km | forest, clear | team 0 west (players 0, 2), team 1 east (1, 3) | the middle bridge, the north bridge's west head and the south bridge's east head, the four observation points, the two camps, the two villages |
| `meander_valley` ("Mäandertal", prompt 132) | an own design after a template picture (below): a river in tight loops from the north-east to the south-west corner (100 m, peninsulas that belong alternately to either side), seven long stone bridges, two fords; five mesas a side (45–80 m, rock walls, grass tops) with 22 winding ramps (2–4 legs, rounded hairpins, 10.5 %, every mesa at least two on different sides, a track over the top), a gun ring and a bunker on every top, rock massifs without ramps in the corners and at the edges, conifers round the feet; a manor with a chapel on a peninsula, a riverside village with a jetty, a church village, a hamlet, farms, patchwork fields, short trenches at the bridge heads and a neck. Point-symmetric, for 2 against 2 | 4.0 × 4.0 km | forest, clear | team 0 north-west (players 0, 2), team 1 south-east (1, 3) | the middle bridge, the manors, two bridges a side, the valley edge of the big mesa, the church villages |
| `desert_plateau` ("Wüstenplateau", prompt 133) | an own design after a template picture (below): a sand plain with nine plateaus (35–50 m, rock bands, two or four winding ramps each, ruins and forts of desert houses and broken walls), two dry wadis (`[[wadi]]`: gravel beds, boulders on the rims stop vehicles) with six long stone bridges and two fords each, oases with ponds, palms and mud-brick houses, a depot with a tower and two derricks (headframes) by the middle plateau, mountains at the edges, four camps on a ring track. Point-symmetric, for 2 against 2 | 4.0 × 4.0 km | desert, clear | team 0 west (players 0, 2), team 1 east (1, 3) | the middle plateau, the derricks, the oasis villages, the two big forts a side, the middle bridges |
| `river_city` | a city of about 3000 buildings: street quarters in turned grids (traced as clipped grid lines), avenues radiating from a central place with church and town hall, a river in a great loop around the centre with eight bridges (six stone), a park with ponds and a rondel in the north-east, a canal and a park in the south, a railway with a station yard across the south, a quarry with halls in the west, fields at the edges; lighter than the picture | 3.6 × 2.4 km | forest, clear | team 0 west (players 0, 2), team 1 east (1, 3) | central place, station, park rondel, loop village, quarry, north quarter, south-east quarter, south park |
| `iron_tower` ("Eisenturm", prompt 136) | a dense city of perimeter blocks after a template picture, turned by 45° (below): a broad river from north to south with quay walls, quay roads and tree rows, two wooded islands reached over footbridges for infantry only, five long stone bridges; on the axis y = 1 a palace with curved wings over a garden with lawn and two pools (west), the middle bridge, the iron tower on a paved square in a park with lawns, ponds and a quadrangle (east); boulevard rings round garden and park with four star squares, cross boulevards, street grids turned against each other, 160 blocks, 14 of them in ruins, four start parks in the corners. Point-symmetric except the two landmark areas (`[[unmirrored]]`) | 3.6 × 2.4 km | forest, clear | team 0 west (players 0 north-west, 2 south-west), team 1 east (1 south-east, 3 north-east); 1v1 player 0 against 1 | the middle bridge, the two islands, the garden, the tower square, the two bridge squares, the four star squares |
| `tower_test` (prompt 135) | a viewing map of the iron tower (`env_tower_iron`) in the middle of a park: two roads cross under it between its feet on a paved square, diagonal tracks, loose clumps of trees on the lawns, city houses of prompt 134 along a street in the north, a church and town houses in the east, an apartment block and a farmhouse in the south as a measure of size. Used by `just tower-shots`, `just tower-bench` and `just tower-fight` (scenario `tower_fight`: a battery shells the tower from the south-east until it falls north-west); tests do not depend on it | 0.6 × 0.6 km | forest, clear | player 0 south-east, player 1 north-west | none (marker `tower`) |
| `clock_tower` ("Uhrturm", prompt 138) | a brick city after a template picture (below): a river in a Z through the map (from the west along the south edge, in a wide knee north through the middle, in a second knee east along the north edge) with quay walls, wide promenades and quay roads, five long stone bridges (the middle one west–east, two north–south on each outer reach); the west land holds the north strip beyond the north-east reach, the east land the south strip. West: the city palace with its railed forecourt in a 740 m round park, the council hall with the clock tower behind a quay park and the council garden, a large church; east: the big wheel by the quay, the terminal station with four shed bays and its tracks to the east edge, a rail yard, the power station with chimney, coal yard and pier. Ring boulevards with curved house rows round the palace park and two round parks, a great arc boulevard through each land, boulevards from the starts to the bridges, four small roundabouts, side streets in turned grids and radials, about 175 brick blocks (22 in ruins or half ruins), quay warehouses and piers on the strips, parks in the four corners. Point-symmetric except the landmark areas (`[[unmirrored]]`) | 3.6 × 2.4 km | forest, overcast | team 0 west (players 0 north-west corner, 2 west edge), team 1 east (1 south-east corner, 3 east edge); 1v1 player 0 against 1 | the middle bridge, council garden and station square, palace park and east park, the two round parks, power station and church square, the corner parks north-east (north strip) and south-west (south strip) |
| `city_landmarks` (prompt 137) | a viewing map of the landmarks after the building types of `docs/.vorlagen/uhrturm/`: a river with quay walls along the north, on the quay the council hall with its clock tower (`[[council_hall]]`), a long stone bridge, the big wheel in a riverside park, a ring road with four brick blocks inside it round a garden and five blocks outside it whose fronts follow the ring (`curves = true`, outer and inner bends), the palace with its railed forecourt in a park in the west (`[[city_palace]]`), the terminal station with three shed bays and its tracks in the east (`[[station]]`), the power station with chimney and coal yard in the south-east (`[[power_station]]`). Used by `just city-landmarks-shots`, `just chimney-fight` (scenario `chimney_fight`: a battery shells the chimney from the south-west until it falls east) and the benchmark over the marker `blocks`; the test `city_landmarks_has_its_landmarks` checks the compositions | 1.0 × 0.8 km | forest, clear | player 0 south-west, player 1 north | none (markers `clock_tower`, `palace`, `station`, `chimney`, `big_wheel`, `ring`, `blocks`) |
| `spa_town_test` (prompt 139) | a viewing map of the buildings of a small spa town in the low mountains after the building types of `docs/.vorlagen/taunusfieber/`: the castle ruin on a wooded dome in the west (`[[castle_ruin]]`: five bastions, wall pieces with old breaches, gate to the town, keep, great hall), the old town below it with a market square, a church and closed rows of half-timbered houses along narrow lanes (`[[town]] terrace = true`), the villa slope in the north-east (`[[villas]]`), the spa house in its park in the south-east, the lookout tower on the highest summit in the north-west, a few villas and stone houses on the southern edge. Used by `just spa-town-shots` and `just block-fight build/... spa_town_test` (the storm on the castle ruin: a squad holds the great hall, tanks drive in through the gate and shell it); the test `spa_town_test_has_its_buildings` checks the compositions and the way through the gate | 0.8 × 0.6 km | forest, clear | player 0 south-east, player 1 south-west | none (markers `castle`, `old_town` and `village` (the same place, for `--roofs-bench`), `villas`, `spa_house`, `lookout_tower`) |
| `alpine_town_test` (prompt 141) | a viewing map of the buildings of a town in an alpine valley after the building types of `docs/.vorlagen/alpenstadt/`: the cathedral square in the middle with the baroque twin-tower church (`[[cathedral]]`) and four blocks of the alpine family with arcade walks on the square and the main street (`[[city_block]] family = "alpine"`, `arcade_edges`), a closed row of narrow old town houses west of the church (`[[town]] terrace = true`, `env_house_arcade`), the intact fortress on a 34 m knoll in the north-west (`[[castle_ruin]] intact = true`: five round towers, gate, hall, chapel, a tower as keep), a piece of an airfield in the south-west (`[[airfield]]`: runway, apron, two hangars, control building, barracks, fuel dump, fence), a small station in the south-east (`[[rail_yard]]`: five tracks, an island platform, station building, engine shed, signal box, goods shed) and the railway on an arch viaduct over a 17 m hollow in the south (`[[rail]] viaduct_m`, seven spans of 10–19 m) with a road under it, a villa quarter in the north-east. Used by `just alpine-town-shots`, `just block-shots` / `just block-fight build/... alpine_town_test` (every alpine house in its damage levels; a squad holds the arcaded house on the main street, two tanks shell it to a ruin) and the camera pictures at the cathedral (`--tower-shots --tower-id=env_cathedral_tower`); the test `alpine_town_test_has_its_buildings` checks the compositions, the straight track on the viaduct and the ways into the fortress, along the runway, across the rail yard and under the viaduct | 1.0 × 0.8 km | forest, clear | player 0 north-east, player 1 west | none (markers `cathedral`, `old_town` and `village` (the same place, for `--roofs-bench`), `blocks` (the arcaded house of `just block-fight`), `fortress`, `airfield`, `station`, `viaduct`) |
| `south_city_test` (prompt 144) | a viewing map of the buildings of a southern city after the building types of `docs/.vorlagen/ockerstadt/`: the open stadium of 250 × 190 m with gates at both ends and a forecourt to the east in the north-west (`[[stadium]]`), the concrete hall south of it, a football ground, tennis courts and a small ground with one stand and three banks in the south-west (`[[sports_ground]]`, `[[stadium]] small = true`), an avenue of stone pines from north to south crossing the main street at a round square with a fountain and two kiosks, six blocks of the family "south" east of the avenue (`[[city_block]] family = "south"`), a palazzo round its court in the north-east (`[[palazzo]]`) and a quarter of about 220 palazzine in the south-east (`[[palazzine]]`). Mediterranean biome. Used by `just south-city-shots`, `just block-shots` / `just block-fight build/... south_city_test` (every new house and stand in its damage levels; the battle for the stadium: tanks breach the north stand, squads storm onto the field, vehicles drive in through the gate) and the frame rate measurements (`docs/PERFORMANCE.md`); the test `south_city_test_has_its_buildings` checks the compositions and the ways onto the field, into the palazzo's court and a block's court | 1.0 × 0.8 km | mediterranean, clear | player 0 north-east, player 1 west | none (markers `stadium`, `breach` (the stand of the stadium fight), `blocks` and `village` (the same place, for the benchmarks), `palazzo`, `palazzine`, `sports`, `hall`) |
| `taunus_fever` ("Taunusfieber", prompt 140) | a small spa town in wooded low mountains after a template picture (below), deliberately not symmetric: a castle ruin (`[[castle_ruin]]`) on a 48 m rock hill west of the old town (rock walls south and west, a drive in one hairpin up the east flank, a ring road at the foot, a path of log steps up the north slope to a breach), the north-west mountain (120 m over its foot, two rock bands on the south flank, a serpentine of four hairpins over the west and north side and a second road down the east flank, a stone lookout tower on the summit), a rock ridge in the north-east (74 m, rock wall north-west, a track to its shoulder, the summit with wall remains only for infantry); the old town of half-timbered rows round the market with church, town hall and fountain, the spa house in its park, a branch line station with goods shed, a sawmill, four villa quarters (about 480 villas), a meadow valley with fields, orchards, hedges, a brook (hedges on both banks; two bridges, a ford) and two farms in the west, wooded ridges south-west and south-east, dense mixed woods all round, four camps on forest clearings. Look `rock` | 3.6 × 2.4 km | forest (rock), clear | team 0 west (players 0 north-west, 2 south-west), team 1 east (1 north-east, 3 south-east); 1v1 player 0 against 1 | castle ruin, market, foot of the mountain, summit, ridge shoulder, station, south quarter, farm in the valley, east quarter |
| `alpine_city` ("Alpenstadt", prompt 142) | a town in an alpine valley after a template picture (below), for six players, deliberately not symmetric: a 100 m mountain river from the west in the south half, slanting north-east through the middle and out east along the north edge (quay walls in the town, banks and floodplain wood outside, white water; no ford), seven long stone bridges; the intact fortress (`[[castle_ruin]] intact`) on an 80 m terraced hill in the north middle (rock walls south and east, a serpentine of four legs up the west side, a drive of three legs down the north side, log steps from the south for infantry); snow summits in the north-west and wooded mountains with rock along the south edge, closed from a rock wall at their foot; the airfield in the west, the old town of arcaded alpine blocks round the cathedral square, a monastery court, the bend quarter round a round park, the station with ten tracks, three platforms and a goods yard, the main line on a viaduct over the mountain road's valley, the branch east on arches; quarters of blocks and villas on both banks, a trade quarter, a settlement with fields on the north strip, six camps on clearings | 4.0 × 2.664 km | forest, clear | team 0 west (players 0 west, 2 south-west, 4 north-west), team 1 east (1 east, 3 south-east, 5 north-east); 1v1 player 0 against 1, 2v2 0, 2 against 1, 3 | fortress, west park, airfield, middle bridge, cathedral square, bend park, station, south-west quarter, south park |
| `red_canyon` ("Roter Canyon", prompt 146) | a red rock upland after a template picture (below), for twelve players, not symmetric: a 110 m deep canyon with a wild river from north to south (`[[canyon]]`: banded walls, terraces halfway down on eight stretches) that forks round an island mountain and joins again above a 12 m waterfall; four steel arches of 244 m over narrows (`steel_arch`), three fords in the floor, 14 descents cut into the walls (plain to terrace to floor; the floor splits at the bridges into sections); twelve camp tables, four ruin tables and the island's summit, each with two ledges on different sides (`[[mesa]] ledges`); a mine with a headframe, works with water towers and tanks, seventeen rock massifs, pistes, olive trees and camelthorn. Look `canyon` | 6.0 × 4.0 km | desert (canyon), clear | team 0 west (even players), team 1 east (odd players); 1v1 player 0 against 1 at the west and east edge | the summit, the four ruin tables, the mine, the works, the north and the south bridge's west and east heads |
| `hedgerow_coast` ("Heckenküste", prompt 147) | a stretch of coast with the bocage behind it after a template picture (below): a beach with three MG bunkers a side on the dune crest, hedgehogs, wire and concrete teeth, a dune step of 9 m that vehicles climb only on three ramps a side; small fields (120–260 m) enclosed by hedgerow banks with one to three gaps each (`[[bocage]]`, 550 fields, 33 700 bank pieces), lanes and sunken lanes between banks, an open strip with the bunkers behind the dune crest; a church village at a crossroads on the axis, a hamlet north and a village south of it, an abbey ruin on a knoll, farmsteads, a hamlet by the brook; the west brook and the south brook (shallow, in valleys, between belts of dense trees) with eight stone bridges and four fords; an open south field and two edge fields for tanks; woods at the edges. Mirror-symmetric (`mirror = "west"`), for 6 against 6 | 6.0 × 4.0 km | forest, clear | team 0 west (even players), team 1 east (odd players), mirrored pairs: 0/1 behind the beach near the axis, 2/3 south near the axis, 4/5 west and east edge north, 6/7 edge south, 8/9 behind the beach outside, 10/11 south-west and south-east | the church village, the north hamlet, the south village; the abbey, the farm, the hamlet by the brook and the beach battery a side |
| `bocage_test` (prompt 147) | a viewing map of the bocage: sixteen fields enclosed by hedgerow banks with one or two gaps each (`[[bocage]]`), a country road, two sunken lanes, a farmstead, an open field without banks. Used by `just bocage-test-shots`; the test `bocage_test_fields_have_gaps_and_are_reached` | 0.8 × 0.8 km | forest, clear | player 0 south-east, player 1 north-west | the farm, the crossroads |
| `ochre_city` ("Ockerstadt", prompt 145) | the largest map: a southern city round a great bend of a river after a template picture (below), for twelve players, deliberately not symmetric (the camps point-symmetric): a 110 m river in from the south edge, west round the inner city, back east along its north side and in a tight S-loop out at the north edge (quay walls in the city, banks and floodplain wood at the edges; no ford), eight long stone bridges and the north avenue's bridge over the loop; the inner city in the bend with the north-south axis (35 m, stone pines), a rondel with a fountain, two ring roads, radial streets, perimeter blocks of the southern family, three palazzi, a small stadium and squares with fountains at the bridgeheads; the stadium (250 × 190 m) with its forecourt, a hall and a palazzo on the west bank; blocks and palazzine on the north bank and in the loop, the north park, the round park on a 31 m hill, sports grounds in the north-east; a garden city of palazzine in the south-east with two squares and a church with campanile; the north avenue (40 m, four rows of pines, squares at its crossings) from edge to edge, the south road; quarters of palazzine at the edges; wooded ridges along every edge with twelve camps on knolls and clearings, two forest roads each | 6.0 × 4.0 km | mediterranean, clear | team 0 north-west (players 0 west 1, 2 north 2, 4 north 3, 6 west 2, 8 north 1, 10 north 4), team 1 south-east (1 east 1, 3 south 2, 5 south 3, 7 east 2, 9 south 1, 11 south 4); 1v1 player 0 against 1, 2v2 adds 2 and 3, 3v3 4 and 5 | rondel, axis bridge, axis south, stadium forecourt, west bridge south, north-west bank, north avenue, north park, sports grounds, park hill, east bridgehead, square of the south-east, square of the south |
| `height_steps` ("Höhenstufen", prompt 149) | a small snowy pass basin on three levels after the user's description (below; the template picture was not there): the valley with a village on both banks of a brook on the axis, a mine on a knoll between its two arms, four stone bridges, a timber footbridge and two stepping stones for infantry, three small waterfalls and one from the summit's wall; two plateaus (+25 m) with ruins, each with a serpentine, two ramps and a climb for infantry; the summit (+48 m) with the intact fortress, a gun position, a serpentine up each flank and a stair path for infantry up the south wall on each side of the waterfall; a frame of rock massifs (72 m, peaks to about 110 m) with a road tunnel under each plateau's rock flank; four camps on 12 m rock pulpits. Mirror-symmetric (`mirror = "west"`), look `rock` | 1.2 × 1.0 km | winter (rock), clear | team 0 west (players 0 south-west, 2 north-west), team 1 east (1 south-east, 3 north-east); 1v1 player 0 against 1 | the village bridge, the mine, the west and east plateau, the fortress |
| `snow_pass` ("Schneepass", prompt 150) | a high mountain map after a template picture (below), for twelve players, not symmetric: a basin with a village round its church, valleys cut into a range of rock and snow up to +400 m (`[[canyon]]` branches with rock walls over a gentle foot, `[range]`), a mountain river in a gorge east and south of the basin with four falls, two 120 m steel arch viaducts, a stone bridge and two small bridges; four road tunnels (west, north, east, south), the west, north, east and south pass in serpentines over saddles, the monastery on its spur, the mountain house and the weather house on the west and east pass, the fortress on its knoll over the gorge; stair paths to every height and four notches for infantry; works, sawmill, twelve camps on clearings, forest below +90 m | 6.0 × 4.0 km | winter, clear | team 0 west (even players), team 1 east (odd players); 1v1 player 0 against 1 (the camps at the west and east edge by the sawmill and the works), 2v2 adds 2 and 3, 3v3 4 and 5 | the village, both viaducts (north: west head, south: east head), the monastery, the fortress, the mountain house, the weather house, the works, the sawmill |
| `canal_test` (prompt 151) | a test map of the polder building blocks: a main canal of 36 m from west to east between two dikes with tracks on their crowns, a towpath and reeds on the south bank and a tree row behind the north dike; stone bridges A (x = -199 m) and B (x = 201 m) 400 m apart and the lock between them; a side canal of 16 m with a weir in the south-west, a wetering of 8 m in the north-east (for bridge-laying tanks); polders in strips with ditches, a cross dike, a farm and a reed corner. Used by the tests in `gen_sketch/polder_tests.rs` and `just canal-test-shots` | 0.8 × 0.5 km | forest, clear | player 0 north, player 1 south | north and south farm ways (markers `bridge_a`, `bridge_b`, `lock`, `weir`, `column`, `target`, `side_canal`, `wetering`, `cross_dike`) |
| `polder_small` ("Polder (klein)", prompt 151) | a small Dutch polder land after the small map of a template sheet (below): a round island with a small town of gabled brick houses round its brick church, a ring canal round it and the main canal on the axis from edge to edge, dikes with tracks on both banks of the main canal and outside the ring, a cross dike before the west bridge; four crossings only (two stone bridges onto the island, the north lock and the south weir for up to 10 t); polders in strips with ditches and willows, a large open field north and south on each side, a polder farm, a windmill, a polder mill, a pumping station and a reed corner a side. Mirror-symmetric (`mirror = "west"`) | 1.0 × 1.0 km | forest, clear | team 0 west (players 0 north-west, 2 south-west), team 1 east (1, 3); 1v1 player 0 against 1 | church square, lock, weir, the two windmills |
| `polder_medium` ("Polder (mittel)", prompt 152) | a Dutch polder land after the medium map of the template sheet of `polder_small` (below): a town on an island in the middle (a rounded octagon of about 560 m: brick church and market, 70 gabled houses in rows, stepped-gable houses along three ring lanes and the radial lanes, a quay), the ring canal (35 m), the main canal on the axis (40 m) and a cross canal per side (20 m) that part each side into a north and a south polder; fourteen crossings (four stone bridges and two timber bridges onto the island, two long stone bridges, the lock and the weir over the main canal, a stone and a timber bridge over each cross canal); inner dikes, field blocks of strips between ditches, an open field per polder, two villages, three polder farms and two windmills a side. Mirror-symmetric (`mirror = "west"`) | 2.0 × 2.0 km | forest, clear | team 0 west (even players), team 1 east (odd players), 4v4; 1v1 player 0 against 1, see below | market, the two main canal bridges, lock, weir, the four villages |
| `polder_large` ("Polder (groß)", prompt 152) | a wide Dutch polder land after the large map of the same sheet: a fortress town in the middle (six bastions, earth ramparts of 6 m, a moat of 45 m, the west and east gates, four posterns for infantry; market and church, 158 gabled houses in rows, barracks), the main canal on the axis (45 m) with four long stone bridges, the works on both banks in the north and the lock works with a storage basin in the south, two cross canals per side (25 m) with a stone and a timber bridge each: three polders a side; the old dike line from north to south, sleeper dikes, field blocks, an open field per polder (the largest before the fortress), villages, ten polder farms, a row of three windmills. Mirror-symmetric (`mirror = "west"`) | 4.0 × 4.0 km | forest, clear | team 0 west (even players), team 1 east (odd players), 6v6; 4 × 3 and smaller lineups, see below | the fortress's market, the works, the lock works, per side the villages north, middle, south and the windmill row |
| `factory_city` ("Fabrikstadt", prompt 156) | asymmetric demo showcase rebuilt 1:1 from `prompts/156-2d-karte.png` (16×16 plan, 64 m/cell) with look `factory` (`forest_factory.tres`) inspired by `docs/.vorlagen/fabrikstadt/fabrikstadt.webp`: Catmull-Rom-curved quay-walled north-west canal widening into the east harbor basin (moored freighter `env_freighter`, 9 portal cranes `env_crane_harbor`, quay warehouses, dock slip) and curved south-west canal; Catmull-Rom-curved street grid; eight canal bridges (six stone-arch bridges and two diagonal 60 m steel truss arches `Arch60`); 813 modular 3D rail track segments (`env_rail_track`) and 93 freight wagons (`env_wagon_*`) across all yards, station and roundhouse fan; north great factory (`env_works_tower`, brick factory halls, chimneys), east roundhouse (`env_roundhouse`), west vaulted station (`env_station_vault`), central town hall with clock tower (`env_city_hall_tower`) amid multi-building brick/ruin blocks, south factory, SE silo battery (`env_silo`), west and NE storage tanks (`env_tank_storage`), four sandy corner staging camps, and explicit tree clusters matching the 2D plan | 1.024 × 1.024 km | forest (factory), clear | 4 corner starts: team 0 north (players 0 NW, 2 NE), team 1 south (1 SE, 3 SW); `demo` tag | north works courtyard, Rathausplatz, east harbor south quay, south works yard |
| `river_spit` ("Landzunge", prompt 153) | an own diagonally mirror-symmetric design (`mirror = "diag"`, `(x, y) -> (y, x)`, river exits west instead of south, no southern canal): a 50 m river hook bending round a central peninsula with four walled hills (8.5 m, dry-stone rings with two vehicle gaps each) around the center square; a south-east town around a fountain park with town hall, church, small blocks and two curved quarter-circle house rows facing the peninsula; farmland north-west of the river with a two-arm linear village meeting at a diagonal crossroads (church, inn, well), patchwork fields, hedges, two bridgehead walled hills and farms; corner estates and walled gun positions in the north-east and south-west; four bridges (two full-weight stone bridges from the peninsula tip, two 16 t load-limited wooden bridges from the camps) plus two shallow fords at the river knees | 2.0 × 2.0 km | forest, clear | team 0 south-west (players 0, 2), team 1 north-east (1, 3); 1v1 player 0 against 1 | center square, town park, village crossroads, both bridgehead hills, both gun rings |
| `skerry_fjord` ("Schärenfjord", prompt 154) | a point-symmetric Nordic fjord map (`mirror = "point"` about `(1, 1)`, `sea = true`, look `vivid`) separating two rocky mainlands with snow-capped edge peaks (up to 147 m), waterfalls, coastal harbors with piers and cranes, and winding coastal roads with two exits per start; three two-bridge island routes cross the fjord via six 7-arch long stone bridges (`stone_long`, 42 segments): north fort island (walled fort, hamlet, sandy cove with hedgehogs and wire), middle island (point-symmetric ruined castle), and south fort island; two lighthouse islands reached only by infantry over boulder-blocked skerry shoals (`[[shoal]]` + `env_rock Large`) | 2.4 × 2.4 km | forest (vivid), clear | team 0 west (players 0 NW, 2 SW), team 1 east (1 SE, 3 NE); 1v1 NW against SE | middle castle ruin, north & south forts, west & east harbors, west & east lighthouse islands (infantry-only) |
| `railway_valley` ("Modellbahntal", prompt 159) | a compact, deliberately asymmetric alpine valley (`look = "vivid"`, Village vs Castle): a turquoise river with three waterfalls feeds a deep mountain lake with an islet and pier; a half-timbered town with church, fountain square, blooming trees (`env_tree_blossom`) and railway station on the west bank faces a hilltop castle (with keep, bastions, east drive-in ramp and west infantry climb), watermill, east bridgehead hamlet and vineyard on the east bank; two stone road bridges and a ford cross the valley, encircled by a closed drivable **ring railway** with a stone-arch viaduct, a rail bridge, and two mountain rail tunnels (`5.5 × 5.0 m` clearance for tanks) | 1.2 × 0.8 km | forest (vivid), clear | team 0 west (players 0, 2), team 1 east (1, 3); 1v1 player 0 against 1 | village square, castle, watermill, east bridge, north bridge, station, rail bridge |
| `western_front` ("Westfront", prompt 168) | a point-symmetric positional battlefield (`mirror = "point"` about `(1, 1)`, `look = "mud"`, `weather = "fog"`) after `docs/.vorlagen/westfront/`: a winding 22 m brook in an S-curve with three stone bridges, two swampy fords, and marshy inner bends parts a churned, shell-pocked no man's land (12 020 craters, 4 846 with water, shattered trees, ruined church and farmsteads); each side defends its camp and two hill positions behind zigzag trench rings, barbed wire, gun casemates, MG pillboxes, and a forward bunker line, with ≥12 m (middle ≥14 m) vehicle gates on all three routes plus flank church villages, farmsteads, fields, and corner woods | 4.0 × 2.0 km | forest (mud), fog | team 0 west (players 0, 2), team 1 east (1, 3); 1v1 player 0 against 1 | center bridge, camps, hill positions, flank villages, flank farmsteads, no-man's-land ruins (11 total) |
| `four_forts` ("Vier Werke", prompt 169) | a point-symmetric summer battlefield (`mirror = "point"` about `(1, 1)`, `clear`) after `docs/.vorlagen/vierwerke/img.webp` (no red crosses): lush green fields, bright yellow grain/rape patches, and intact villages frame four fortified hill works (12 m earth bastions with concrete gun casemate, disarmed battery cupola proxy, MG bunkers, zigzag trench ring, wire, and continuous dragon's teeth rings open to vehicles only to the rear); a looser, greener cratered no man's land with blooming trees and ruins flanks a winding 22 m brook with three stone bridges and two swampy fords | 4.0 × 2.248 km | forest, clear | team 0 west (players 0, 2), team 1 east (1, 3); 1v1 player 0 against 1 | center bridge, camps, all four fort courtyards, flank villages, no-man's-land ruins (11 total) |
| `cliff_island` ("Felseninsel", prompt 171) | a sixfold rotationally symmetric fortress island (~2.56 km diameter in a 3.2 × 3.2 km sea, `look = "vivid"`, sheer coastal cliffs with no landings) after `docs/.vorlagen/felseninsel/img.webp`: three stacked `[[mesa]]` tiers — a 60 m outer rim with six camps, rim outposts, and a 12 m ring road stepping down via 12 wide vehicle ramps onto six 40 m ruined stone-circle plateaus, and via 6 radial ramps into a green 25 m central basin with six ponds and a hilltop castle ruin (36 m) | 3.2 × 3.2 km | forest (vivid), clear | 6 starts around the 60 m rim (`0/2/4` vs `1/3/5` for 3v3; `0` vs `1` opposite for 1v1; `0,2` vs `1,3` for 2v2; 6-player FFA) | central castle ruin, 6 stone-circle plateaus, 6 rim outposts (13 total) |
| `island_town` ("Inselstadt", prompt 170) | a deliberately asymmetric, parity-balanced urban map after `docs/.vorlagen/inselstadt/img.webp` (red flag omitted): a dense ~1.16 × 0.76 km old town (~166 block houses: ~50 % Intact, ~33 % Damaged, ~17 % Ruin; central church, monument fountain square, town hall `env_city_hall_tower`) fills an island encircled by a deep 54 m river ring with seven bridges (`stone_long`, zero fords); North holds factories, vaulted station, rail yard, water towers, and bank bunkers; South holds a fortified gun hill (`fort_coast_gun` + casemate + pillboxes), bank trenches, warehouses, houses, and summer farmland | 2.8 × 2.4 km | forest, clear | team 0 north (players 0 NW, 2 NE), team 1 south (1 SE, 3 SW); 1v1 player 0 against 1 | church square, monument square, west & east bridges, north factory & station, south gun hill & quarter, NW & SE suburbs (10 total) |
| `rubble_town` ("Trümmerstadt", prompt 172) | a point-symmetric late-winter urban battlefield (`mirror = "point"` about `(1, 1)`, `look = "mud"`, `weather = "overcast"`, no snow) after `docs/.vorlagen/truemmerstadt/img.webp`: a heavily ruined ~1.2 × 1.1 km town (302 houses: 38.4 % Damaged, 25.8 % Ruin; church & monument plaza, manor house, brick factory quarter, fountain park) straddles a deep Z-shaped river with three main stone road bridges (`stone_long`, zero fords) and six side-arm bridges (four full-weight stone, two 16 t wooden), framed by perimeter trench lines, round MG bunkers, hedgehogs, fields, and conifer woods | 2.4 × 2.4 km | forest (mud), overcast | team 0 north (players 0 NW, 2 NE), team 1 south (1 SE, 3 SW); 1v1 player 0 against 1 | center bridge, west & east main bridges, church & manor squares, factories, rear outposts (11 total) |
| `works_test` (prompt 155) | viewing and test map (`tags = ["test"]`) exercising the industrial building kit (`tools/blender/kit/industrial.py`) and the `[[factory]]` (`steel`/`machine`/`chemical`/`mill`), `[[train]]` (locomotive + `box`/`flat`/`hopper`/`tank` wagons with crossing gaps on `env_rail_track`), and `[[harbor]]` (quay wall, portal cranes, quay track, cargo sheds, moored freighter) sketch tables, alongside an explosive storage tank farm, silo battery, freight shed, city hall with clock tower, and brick blocks | 0.9 × 0.7 km | forest (factory), clear | player 0 west, player 1 east | works, yard, harbor |
| `city_quarter` (prompt 134) | a viewing map of the city houses after the house types of `docs/.vorlagen/eisenturm/`: about 740 m of town inside a ring boulevard, fifteen perimeter blocks from `[[city_quarter]]` between a street grid of 120 × 240 m, a diagonal avenue from the palace terrace over the paved square to the quadrangle and a slanted street (acute corners with wedge houses), a curved palace (`[[palace]]`, two pieces per wing) in the north-west, a quadrangle (`[[quad]]` 110 × 170 m) in the south-east; 12 % of the houses damaged, 6 % ruins. Tests and benchmarks do not depend on it | 0.9 × 0.9 km | forest, clear | player 0 south, player 1 north | square, palace terrace, quadrangle |

#### Mirror-symmetric maps (prompt 123)

`mirror = "north"` makes a sketch map strictly mirror-symmetric, north
against south. The mirror axis is the path cell center line next to
y = 0 (y = 1 m on maps whose depth is a multiple of 8 m): it maps height
samples, path cells and the axes of west–east bridges onto themselves.
The generator samples the whole map, copies every sample row north of
the axis mirrored onto the south (before the bridges are measured, so
water across the axis is symmetric, and again after their embankments),
gives every bridge chain of the north half its mirrored copy (a chain
across the axis must already be symmetric, otherwise generating fails)
and keeps only objects that lie wholly north of the axis, each with a
mirrored copy (heading `180° − h`, bridges keep theirs). So the sketch
draws only the north half and what lies on the axis; starts, supply
points and markers are listed for both halves. The light is not
symmetric (sun in the south), which is accepted.

The 8 m vision grid starts at the map edge, so its cells lie 2 m off
the mirror axis: sight is symmetric only to within a cell
(`river_front`: the observation hills see 6.1 / 6.6 ha (west) and
7.9 / 8.7 ha (east) north / south). No axis can match both grids (the
path grid is offset by one sample). The path search is not
mirror-invariant either: between two routes of nearly the same cost it
may pick another one on the mirrored side (in a first draft of
`river_front` 784 against 624 m to an observation hill at 0.4 %
different cost; in the final map all lengths of `just map-reach` agree).
The test `river_front_is_mirror_symmetric`
checks heights, terrain, objects, starts, markers, open path cells and
equal path costs (within 2 %) for both sides.

#### Mirror-symmetric west against east (prompt 130)

`mirror = "west"` is the mirror of prompt 123 turned by 90°: the axis is
the path cell center line next to x = 0 (x = 1 m on maps whose width is a
multiple of 8 m), the **west half** is the source. Every sample column east
of the axis takes the value of its image (before and after the bridges;
the first column, x = −half, has no image and stays), every bridge chain of
the west half gets its mirrored copy (bridges keep their heading; a chain
across the axis must already be symmetric), and objects that lie wholly
west of the axis get their image at (2 − x, y) with heading `360° − h`.
Unlike the other two mirrors an object **centered on the axis and turned
along it** (heading 0° or 180°) is its own image and stays once: a church
or a station hall can stand on the axis (`omega_bend`). Trenches, wire,
craters, puddles and mesa markers follow the same rule as under the other
mirrors (west half, images). So the sketch draws the west half and what
lies on the axis; lines and areas may be written for both halves (the east
ones only shape the drawing), crossings only for the west half (their
images are made). Starts, supply points and markers are listed for both
halves. The test helper `check_symmetry` (`Sym::West`) checks heights,
terrain, objects, starts, markers, open path cells and path costs as for
the other mirrors (`omega_bend_is_mirror_symmetric`). Sketches without
`mirror = "west"` are unchanged (every other sketch map regenerates bit
for bit).

#### `river_front` ("Flussfront", prompt 123)

Built for an **artillery duel over a broad river**: each side has heights
and prepared gun positions on its bank and fires over the river, the
islands and the bridges; whoever wants to cross has to go over bridges
and islands under fire. The sketch follows the template's layout (broad
river with wooded islands, about ten stone bridges with towers at their
ends, a town with a square on each bank on one straight main road, ring
roads, rock mountains in the corners); the template is not in the
repository.

- **River** (reworked after the first version, on the user's request:
  broader, forked, more islands): at both ends two arms of 140 m round a
  head of land on the axis (a farmstead, fields, the road between the two
  end bridges); between the heads 660 m from bank to bank, 770 m in the
  middle. Islands: the center island (supply point, four bridges), the
  west and east island on the axis (485 × 210 m), a bank island before
  each town on the main road (600 × 135 m), four smaller wooded islands,
  fourteen small islands that carry a road from one bridge to the next,
  and rock islets. Fords (`[[shoal]]`, shallow: tanks cross): one over
  each east arm (x = 1260 m) and one from the tip of each head to the
  west / east island; rapids stones at the fords, the tips of the heads
  and the ends.
- **Bridges** (all `stone_long`, prompts 115/122): 44 bridges, 260 pieces,
  none longer than 160 m (the user asked for more bridges after the first
  rework). One over each arm at both ends and one over each west arm
  between the table mountains (deck 6 m above the bank); the main road
  from each bank to its bank island and on to the center island, east of
  it a second bridge from the bank to the bank island; from each bank to
  the west and east island over a small island; from the west and east
  island to the center island over a small island on the axis; from each
  bank over two small islands to each head; the four wooded islands to
  the bank islands (west–east) and to the west / east island
  (north–south). The bridges of a chain have `reach_m`, so
  each spans only its own channel, and a 4 m deck (`rise_m`), so their
  ramps fit on the small islands. Every piece falls to engineers (prompts
  020/055). Stone houses stand at the bank ends as bridge towers (an own
  gatehouse model is open), MG bunkers and trenches (`[[works]]
  bridgehead`) at the bank ends, the fords, the bank islands, the heads
  and the axis ends of the west and east island.
- **Table mountains** (`[[mesa]]` `gate_w`, `gate_e`, 20 m, rock walls):
  two on each bank at the west arms, beside the way from the ring road to
  the arm's second bridge; a 22 % ramp leads up each one from the ring
  road (markers `ramp_gate_*`), from the top they overlook the arm and
  its two bridges. (A high bridge between them is not built: a deck over
  land closes the way beneath it.)
- **Corner mountains**: in each corner a main summit (92–95 m, r = 400 m),
  a lower one on the north / south edge (55–58 m) and one above the arm
  (56–60 m), all `peak`s with flanks under the 60 % limit: vehicles drive
  them slowly (rock only in the far corner and in bands); two tracks lead
  to each main summit (markers `peak_[ns]_[we]`), from the gun position
  track and from the ring road.
- **Gun positions** `battery_n1`–`n4`, `battery_s1`–`s4`: four per side,
  two behind the hills north (south) of the town at x = ±370 m and two
  behind hills at the corner mountains at x = ±1130 m, |y| = 805–822 m;
  flat over 35 m, four sandbag pits and two trench sections each, a track
  from the road and from the starts. From the other bank they are out of
  sight (sight is 250 m, recon 350 m, 1/8 of the real 2 km / 2.8 km) and
  behind the hill from the own bank.
- **Observation hills** (22 m, supply points `supply_[ns]_obs_[we]`):
  bluffs on the banks beside the island bridges; they see down onto the
  near channel, its small islands and bridges (7–9 ha, most of it 20 m
  or more below). The other bank lies 660 m away, the enemy hill 786 m: it is seen from
  the islands, not from the hills.
- **Starts**: two per side behind the ring road between the town and the
  corner mountains (|x| = 720 m, |y| = 790 m), 60 m flat and free.

**Ranges** (game range = real range × 1/8, `[range] indirect_fire` of
`data/scale.toml`; distances from `just map-sight river_front`):

| Gun (catalog) | Real | Game | What it reaches |
|---|---|---|---|
| Light mortars (5 cm, 2-inch, 50-PM, 60 mm) | 460–1 815 m | 58–227 m | from the bank only the near water |
| Medium mortars (8 cm s.GrW 34, 3-inch, 81 mm, 82-BM) | 2 400–3 040 m | 300–380 m | from the bank the near channel and the near islands; from the islands on the axis the other side's bank islands |
| Heavy mortars (4.2-inch, 120-PM, 12 cm GrW 42) | 3 750–6 050 m | 469–756 m | from the observation hills the west / east island (450 m); no enemy hill (786 m); from the gun positions nothing beyond the near bank |
| 15 cm sIG 33 (Grille, Jagdpanzer 38(t)), 152 mm (SU/ISU-152), rocket launchers | 4 200–8 740 m | 525–1 092 m | from the gun positions the near water and islands (center island 900 m) |
| Light howitzers and field guns (75 mm pack, Wespe, M7, 105 mm M2A1, 122 mm M-30, 25-pdr, leFH 18) | 8 790–12 325 m | 1 099–1 541 m | from the gun positions the river, the islands and the far bridgeheads of their sector (M2A1, 1 409 m: every bridge and ford from a position of each side); no enemy position (1 612–1 642 m straight across), no enemy start (1 649 m or more) |
| 15 cm sFH 18 (Hummel) | 13 325 m | 1 666 m | the enemy position straight across (1 612 / 1 642 m) and the nearest enemy start (1 649 / 1 650 m), nothing diagonal |

So counter-battery fire costs movement and risk: from a gun position only
the Hummel reaches the position across; light howitzers have to come
forward to the bank or the islands (from an observation hill the enemy
positions lie 1 218 m away or more). The test `river_front_ranges_and_sight`
(`crates/cli/src/map_sight.rs`) checks this table against the catalog:
positions unseen and seeing nothing of the other side, only the farthest
gun from position to position, starts beyond the light howitzers, every
bridge and ford within the M2A1 from a position of each side, no mortar
from a position onto an enemy supply point, heavy mortars from the hills
onto an island on the axis but not from hill to hill. `just map-sight` prints, for maps with `battery_*` markers, what
each position sees of the other side, who sees it, and for every position
and supply point the distance to the enemy starts, supply points and
positions and to every bridge and ford with the number of indirect
weapons that reach it.

Checks: `just map-check river_front` passes; `just map-reach river_front`:
every start, supply point, gun position, bridge and ford in the main part
for vehicles and infantry (82 % of the land open to vehicles, 11 %
infantry only: the mountains and steep banks); path lengths of both sides
equal. Pictures: `just river-front-shots` (top, oblique, town, middle
bridge, gun position, observation hill, ford, end bridge, mountain; beside
the template if it is there). AI and frame rate:
[AI.md](AI.md#the-river-front-prompt-123),
[PERFORMANCE.md](PERFORMANCE.md#river-front-prompt-123) (both measured on
the first version of the map, before the river was reworked; not
measured again).

#### Point-symmetric maps (prompt 124)

`mirror = "point"` turns the north half by 180° about the path cell
center point next to the origin ((1, 1) on maps whose sides are
multiples of 8 m): it maps height samples and path cells onto each other
(the first row and column have no image). Unlike the mirror of prompt
123 the two halves meet at the center line from different places, so the
generator blends the heights within 24 m of the line with their images
(half and half on the line), then copies every sample south of the line
(and east of the center on it) from its image, before and after the
bridges. Bridges, objects (heading + 180°), trenches, wire, craters and
puddles of the north half get their images; an object exactly on the
center point is its own image and stays once. A line that should run on
across the center line is drawn in the north half up to the point where
the image of its other end begins; one through the center itself runs a
little past it and the copy overwrites the rest (`trench_line`: the
brook, the road and the ring). A hill near the line is listed with its
image, so that the ground of both halves meets. The test
`trench_line_is_point_symmetric` checks heights, terrain, objects,
starts, markers, prepared ground, open path cells (on the dug map) and
equal path costs; it shares its body with the mirror test of
`river_front` (and `mesa_desert_is_point_symmetric`, prompt 126, whose
`needle_*` markers stand on mesas without a ramp and are left out of the
path check).

#### `trench_line` ("Grabenlinie", prompt 124)

Built for a **deadlocked trench war**: two trench systems face each
other across a round, churned no man's land; whoever attacks crosses
craters, wire, mud and a brook under the fire of mortars and of the guns
on the two rises. The sketch follows the landscape of the template (a
ring track around a cratered no man's land, a brook running diagonally
through it, trench systems of large jags with communication trenches and
dugouts, gun pits with tents on low rises at the sides, a shot-up house,
bare trees, timber bridges); the template is not in the repository and
nothing of its interface or style is used. This is the second layout:
the first one (two straight trench lines across the map, brooks on the
flanks) did not resemble the template.

- **Size** 2.4 × 2.0 km. Team 0 holds the north-east, team 1 the
  south-west; the brook divides them.
- **Brook**: 12 m wide with a channel, from the north-west edge through
  the map center to the south-east edge (about 35° to the west–east
  axis), marshy banks with puddles. It is crossed at the **ford in the
  middle**, on the two **timber bridges of the ring** and at a ford on
  each flank (|x| = 780 m).
- **Road** at a right angle to the brook: from the starts in the corners
  through the own trench system, across the ring and the ford. It is the
  lane for vehicles: no craters on it, wire open, firm ground.
- **Ring**: a track of 260 m radius around the ford. Inside it no man's
  land: 110 craters per hectare (105, 150, 210, 280 mm; 45 % with water),
  mud on four fifths of the ground, bare trees, a shot-up house on each
  bank. Outside 28 craters per hectare around the trenches and rises, 4
  elsewhere (4 950 craters in all). Crater centers close for everybody
  (the grade in the bowl), mud slows vehicles to 40 %.
- **Trenches** (per side, `[[trench]] kind = "line"`): the front line 50 m
  outside the ring with jags of 120 m (points 45 m towards the ring, an
  MG nest at every point, a dugout behind every re-entrant), a second
  line 85 m behind it jagged the other way, so that both enclose six
  cells closed by communication trenches; a support line (teeth of 40 m)
  and communication trenches to it and to the lateral track. All lines
  are open at the road. 12 fire trench lines, 28 communication trenches,
  12 MG nests, 36 dugouts on the map; they do not stop vehicles.
- **Wire**: two rows in front of the front line following its jags (open
  at the road and at one re-entrant per wing for infantry), one row on
  each flank of the system.
- **Gun rises**: a rise of 7 m west and east of the ring, 450 m from the
  middle: the east one on the north bank (team 0), the west one on the
  south bank (team 1). Two gun positions each (`battery_n1`, `n2`,
  `battery_s1`, `s2`; `[[works]] battery`, 35 m flat), a supply point and
  a camp with tents and dumps; a track from the ring and from the rear.
- **Behind the lines**: a lateral track to the flank ford, camps, a
  ruined farm as command post, low hills, remains of woods at the edges
  and shattered woods beside the trench systems.
- **Starts**: two per side in the corner behind the own trench system,
  1v1 = players 0 (north-east) and 1 (south-west).
- **Supply points**: the ford in the middle (a marker in the water, taken
  from within 25 m), the two ring bridges, the houses in the ring (one per
  bank), the gun rises, one point in each trench system.
- **Look** `mud` (above); smoke of fires (`smoke_1`–`4`) and two mist
  sheets over no man's land (`mist_1`, `mist_2`).

**Ranges** (game range = real range × 1/8, `[range] indirect_fire` of
`data/scale.toml`; distances from `just map-sight trench_line`):

| Gun (catalog) | Game | What it reaches |
|---|---|---|
| Light mortars (5 cm, 2-inch, 50-PM, 60 mm) | 58–227 m | from the own front the near part of no man's land; the house on the own bank (141 m) only with the 60 mm |
| Medium mortars (8 cm s.GrW 34, 3-inch, 81 mm, 82-BM) | 300–380 m | from the own front the house on the own bank and the brook, not the enemy front (620 m or more); from the ford the ring bridges (264 m) |
| Heavy mortars (4.2-inch, 120-PM, 12 cm GrW 42) | 469–756 m | the longest ones the enemy front from every point of the own front (at most 728 m); from the ford both rises (436–501 m) |
| Light howitzers and field guns (75 mm pack, 105 mm M2A1, 122 mm M-30, 25-pdr, leFH 18) | 1 099–1 541 m | from a gun rise the whole ring, the enemy trench system (supply point 669–676 m), the enemy front and the enemy rise (872–1 000 m): the batteries can duel; no enemy start |
| 15 cm sFH 18 (Hummel) | 1 666 m | from a gun rise everything but the enemy starts (1 686 m or more) |

So the rises are strong but exposed: every howitzer on one reaches the
other, and heavy mortars reach them from the ring. The gun positions see
nothing of the other side and nobody there sees them (sight is 250 m), so
fire needs observers forward. The test `trench_line_ranges_and_sight`
(`crates/cli/src/map_sight.rs`) checks the table against the catalog:
positions unseen, starts beyond every gun on a rise, every light howitzer
from rise to rise, onto the enemy front and the enemy trench point, no
medium mortar from rise to rise, the fronts beyond the medium and within
the heavy mortars, the own house within the medium mortars of the front.

Checks: `just map-check trench_line` passes; `just map-reach
trench_line`: every start, supply point and gun position in the main
part for vehicles and infantry (86 % of the land open to vehicles, 10 %
infantry only, 4 % nobody: the crater bowls and brook banks); path
lengths of both sides equal. `just stuck-audit --map trench_line`: 85
group orders, 272 units, 271 arrived; one rifle squad of a mixed group
stopped 13 m short of a start behind another unit. Pictures: `just
trench-line-shots` (top, oblique, no man's land, front trench, ford,
gun rise, camp, ring bridge in the mud look and as plain forest, beside
the template if it is there). The AI tournament and the frame rate and
path figures in [AI.md](AI.md#the-trench-line-prompt-124) and
[PERFORMANCE.md](PERFORMANCE.md#trench-line-prompt-124) were measured on
the first layout and are not repeated yet.

#### `river_fork_front` ("Front an der Flussgabel", prompt 125)

**Second layout (24.11.2026, after the template picture).** The first
layout laid two straight trench belts across the whole map and drew thin
rivers; it did not look like the template. Changed:

- **Rivers**: main river 90 m (before 56 m), tributaries 52 m (36 m). The
  tributaries carry `joins = true`: they keep their own bed in the mouth
  (before, the shallow margin of the main river lay across both mouths as
  a bar at the waterline, a ford nobody drew).
- **West of the fork the front follows the main river**: the north front
  on the north bank (100 m from the river's center line, support line at
  220 m, a third line at 335 m), the south front south-west of the river
  (150 m, support 270 m, third line 385 m). The two stone bridges of the
  main river lie between the fronts, each with a lane (`lane_w` on the
  western one). The fronts are 250 m apart. The land south-west of the
  river in the north-west (the wood, the hamlet) changed to the south.
- **Second position of the south**: the first layout's south-west front
  (y about 170–250) stays as a line behind the new one.
- **More communication trenches** on both sides (west 8–9 a side, east 4
  more a side).
- **Supply points**: `supply_fork` moved from the tip of land at the fork
  (too narrow between the wider rivers) to the middle of no man's land
  east of it (330, −20), 140 m from either front; the two bridge points
  moved from the bridges to the bank beside them; `supply_n_wood` became
  `supply_n_west` (−600, −850) north of the river; `supply_n_village`
  and its village moved 100 m north, out of the trench zone.
- **Gun position** `battery_s1` moved to (−1 080, 360) so that the
  shortest light howitzer still reaches the north front on the bank.
- **Look** `front` (`forest_front.tres`, new `Look::Front`): the mud look
  in daylight: ochre grass, earth-brown mud, blue-grey water, fewer cloud
  shadows.
- Not changed: everything east of the fork, the courses of the rivers
  (the template's south tributary joins east of the fork, here at the
  fork), the heights. Not measured again: the AI tournament and the frame
  rate (`docs/AI.md`, `docs/PERFORMANCE.md`) are those of the first
  layout. The text below describes the first layout where the list above
  does not say otherwise.

Checks of the second layout: `map-check` and `map-reach` pass (every
start, supply point, gun position, bridge and ford in the main part),
`river_fork_front_ranges_and_sight` passes with the middle of no man's
land west of the fork taken along the river, `stuck-audit` 447 of 448
arrived (one squad found its goal taken). Pictures: `build/river_fork_front/v2/`.


Built for a **front across a river fork that is deliberately not
symmetric**: the north (team 0) defends wavy heights with woods, the
south (team 1) attacks from a flat plain with villages. The balance comes
from compensation, not from mirroring. The sketch follows the landscape
of the template (three rivers meeting in the middle, two trench belts
across them, hills with a battery at a wood edge in the north-east, a
plain with villages, fields and a battery in a village in the south-west,
craters behind the lines, a wood in the north-west); the template is not
in the repository and none of its names are used.

- **Rivers**: the main river (56 m) runs as one line from the north-west
  through the fork to the south-east (the tributaries end on it, so its
  water decides at the fork), the north tributary (36 m) runs through the
  heights in a valley (`through_hills`, `valley_m = 140`), the south
  tributary (36 m) through the plain. Every river is straight across its
  bridges (axis west–east or north–south).
- **Fronts** (base lines): north front y = −0.06 x − 140, support line
  − 260; south front y = −0.06 x + 140, support line + 260; each front
  in three parts between the rivers (west of the main river, in the angle
  north / south of the fork, east of the tributary / main river), so each
  side holds land on both banks. Fire trenches of 46 m teeth (support
  lines 36 m), MG nests in every third bay, dugouts, 15 communication
  trenches; two rows of wire 32–40 m in front of each front with gaps for
  infantry; lanes at x = −1 000 and 900 m. The front lines lie 250–282 m
  apart (every point within the medium mortars of the enemy front).
- **Heights** (north-east): a row of broad bumps (19 m, 460 m radius) puts
  the north front 4–6 m up a forward slope of at most 8 % and the support
  line 13–16 m up; a row of steeper bumps (18 m, 230 m) behind it makes
  the crest 30–40 m above the plain. Steeper ground under the trenches
  would close their cells: a dug cut plus parapet on a 20 % slope exceeds
  the 60 % grade limit of a path cell (first draft: the hill trench lines
  were closed for everybody).
- **Bridges and fords** (`bridge_*`, `ford_*` markers): north two behind
  its lines (stone over the tributary and the main river) and two in its
  trench system (stone over the main river, timber over the tributary);
  south two in its trench system (timber over the south tributary, stone
  over the main river) and four bridges and two fords behind its lines.
- **Gun positions** (`[[works]] battery`, 35 m flat): `battery_n1` at the
  edge of the wood in the north-east and `battery_n2` behind the crest
  north of the height over the fork (reverse slopes, 915 / 950 m from the
  south front); `battery_s1` in the battery village in the south-west and
  `battery_s2` south of the village by the south tributary (617 / 909 m
  from the north front). Enemy positions lie 1 865 m or more apart.
- **Starts**: north on the low ground behind the crest (players 0 and 2,
  (1 000, −910) and (1 590, −930)), south behind the villages (players
  1 and 3, (−990, 830) and (−1 560, 800)); 1v1 starts 2.6 km apart; every
  enemy position 2 190 m or more away.
- **Supply points**: the fork (`supply_fork`, the tip of land between
  the main river and the south tributary in the middle of no man's land,
  reachable over land from both west fronts), the height over the fork
  (north), a bridge in each trench system, a village on each side of the
  front, the wood in the north-west (north), the middle village and the
  hamlet east of the main river (south).

**Asymmetry and its levers.** North: height (sight over cover, the
downhill bonus from the crest), reverse slope gun positions; but few
tracks, its trenches on the forward slope (seen from below), only two
bridges behind its lines, its supply points spread over three sectors
between the rivers (start 0 to the wood in the north-west 2.7 km).
South: four bridges and two fords behind its lines, roads in every
direction, villages as cover up to the front, supply points nearer its
starts (the front village 0.6 km); but every move is in sight of the
heights. The levers used in the AI tournament (`docs/AI.md`): the
height of the crest (26 → 18 m) and the south starts (y 900 → 830, a
shorter way to the front). Further levers: bridges, fords, supply points,
the position of the trenches.

**Ranges** (game range = real range × 1/8, `[range] indirect_fire` of
`data/scale.toml`; distances from `just map-sight river_fork_front`):

| Gun (catalog) | Game | What it reaches |
|---|---|---|
| Light mortars | 58–227 m | from the own front only no man's land |
| Medium mortars | 300–380 m | from every point of the own front the enemy front (at most 282 m) |
| Heavy mortars, 15 cm sIG 33, 152 mm, rocket launchers | 469–1 092 m | from the fork the trench bridges and the height over the fork (412 m); from the gun positions the enemy front only for the longest of them (617–950 m: from `battery_s1` the 12 cm mortars and up, from the others the sFH 13 and BM-13) |
| Light howitzers and field guns | 1 099–1 541 m | from every gun position the enemy front; no enemy gun position (1 865 m or more), no enemy start (2 190 m or more) |
| 15 cm sFH 18 (Hummel) | 1 666 m | no enemy gun position, no start |

So counter-battery fire needs guns brought forward. The test
`river_fork_front_ranges_and_sight` (`crates/cli/src/map_sight.rs`)
checks: gun positions unseen and seeing nothing of the other side, no gun
from a position onto an enemy position or start, the shortest light
howitzer from every position onto the enemy front, every medium mortar
from front to front. `just map-sight` also shows the sight from the front
trenches (`front_*` markers, since prompt 125) and the crest
(`height_n_crest_*`).

Checks: `just map-check river_fork_front` passes; `just map-reach
river_fork_front`: every start, supply point, gun position, bridge, ford
and lane in the main part for vehicles and infantry (91.5 % of the land
open to vehicles, 5.8 % infantry only, 2.4 % nobody: crater bowls, river
banks, the valley sides of the north tributary). `just stuck-audit --map
river_fork_front`: 145 group orders, 464 units, all arrived. Pictures:
`just river-fork-front-shots` (top, oblique, fork, hill front, plain
village, both gun positions in the north and south, trench bridge, west
lane in the mud look; top, oblique, fork, hill also as plain forest;
beside the template if it is there). AI and frame rate:
[AI.md](AI.md#the-river-fork-front-prompt-125),
[PERFORMANCE.md](PERFORMANCE.md#river-fork-front-prompt-125).

#### `mesa_desert` ("Tafelberge", prompt 126)

Built for **height against width**: the plateaus look far over the basins
and are good positions for guns and observers, but they are reached only
over a few ramps; the basins hold room for tanks but little cover, and
between the mesas lie lanes and narrows. The sketch follows the layout of
the template (a shaded relief of a desert: pale basins with darker
hollows, mesas with stepped tops and hollows, large ragged plateaus at the
edges, a ring of buttes around an open centre; roughly point-symmetric);
the template is not in the repository.

- **Size** 2.4 × 2.4 km, biome `desert`, look `mesa` (above), weather
  clear; point-symmetric about (1, 1): the north half is drawn, the south
  half is its image. Relief 2–52 m (1 mm height steps); a broad 5 m lift
  (`[[hill]]` of 6 km radius) keeps the hollows of the basins above 0 m.
- **Mesas** (per half, `[[mesa]]`): edge plateaus `nw` (35 m, the hollow
  with the sheltered supply point, 15 m) and `w` (35 m, a step of 45 m)
  in the north-west, split by a lane from the corner start; `north`
  (35 m, a step of 45 m and a hollow of 20 m, a ridge along the north edge
  to the east); `e` (30 m, a step of 40 m and a hollow of 15 m); the
  middle mesas `f` (25 m) and `o` (22 m); the centre ring with the big
  butte `i` (25 m, a supply point), the elongated butte `m` (20 m), a
  crescent (15 m), two small buttes (18 and 12 m) and three rock needles
  (10 m). Scree with boulders at every foot (380 boulders and outcrops
  per half).
- **Ramps** (20 %, 18 m bed with a dirt track): every edge plateau two
  from the basins plus one or two to its step and into its hollow, the
  middle mesas and the big and elongated butte one each, the crescent, the
  small buttes and the needles none (12 + 6 per half). The ramps of the
  edge plateaus face the own basins and starts, that of the big butte the
  own side (the elongated butte's points to the centre), so the way onto
  an enemy plateau is long and in sight.
- **Starts** in the corners behind the edge plateaus: team 0 north-west
  (player 0) and north-east (2), team 1 south-east (1) and south-west (3);
  1v1 north-west against south-east (3 km). A first draft had the starts
  in the west and east basins; there the enemy east plateau looked down
  on a start from 808 m (rocket launchers, heavy mortars and the 15 cm sIG
  in reach), so they moved into the corners.
- **Supply points**: the open centre (`supply_center`, its own image),
  the big butte of each half (`supply_[ns]_butte`, one ramp facing the own
  side, 226 m from the centre), the north-east and south-west basin
  (`supply_[ns]_basin`), the hollow on the north-west and south-east edge
  plateau (`supply_[ns]_hollow`, sheltered, one ramp down from the
  plateau, 443 m from the own corner start).
- **Gun positions** `battery_n1`–`n3` (images `battery_s1`–`s3`) at the
  rims of the north, east and north-west plateau, 8 m behind the top of
  the cliff: 40 m further back the plateau itself hides the basin below
  (a 2 m eye over a flat top sees ground 35 m down only from about 700 m
  on, beyond the sight range).
- **Basins**: hollows (`[[hill]]` with negative height, 2.5–4 m) with
  dry tall grass in blotches (dark ground, full speed: room for tanks)
  and dry scrub (`kind = "scrub"`); tracks from the starts through the
  basins to the centre and to every ramp foot; two abandoned farmsteads
  (three ruined desert houses, mud walls, a well) by the tracks in the
  west basin and the north-east basin. Markers `basin_[ns]_west`,
  `basin_[ns]_east` (range targets), `needle_[ns]_k`, `needle_[ns]_l`
  (tops of buttes without a ramp).

**Sight** (`just map-sight mesa_desert`, sight 1/4 of the real one): from
the rims the gun positions see 7.7–12.7 ha, 3–6 ha of it 20 m or more below
(the basins under the cliff, a quarter circle of about 300 m with the
downhill bonus), never more than 2.2 % of the land; a basin sees about
18 ha around it, nothing from above; the big butte and the hollow see
little (3 and 2 ha: their own plateau). `--only=battery_n1` (and so on)
draws one point's sight; `build/mesa_desert/final/sight_*.png`.

**Ranges** (game range = real range × 1/8; distances from `just
map-sight mesa_desert`, the south half the same mirrored):

| From | Gun (catalog) | Game | What it reaches |
|---|---|---|---|
| the centre | medium mortars | 300–380 m | both buttes (226 m) |
| `battery_n1` (north plateau, 41 m) | 120-PM, 12 cm GrW 42, 152 mm, Panzerwerfer, sFH 13, BM-13 | 725–1 092 m | the centre (687 m), the enemy butte (907 m) and the enemy gun position on the east plateau (1 036 m, from 1 075 m guns) |
| | light howitzers and field guns | 1 099–1 541 m | the enemy basins (1 286 / 1 496 m), the enemy basin supply point (1 449 m), the enemy gun position on the north plateau (1 374 m); no enemy start (1 920 m or more) |
| `battery_n2` (east plateau, 37 m) | 12 cm GrW 42 and longer | 756–1 092 m | the centre (743 m), the enemy butte (728 m), the enemy west basin (745 m) |
| | light howitzers | 1 099–1 541 m | the enemy start in the south-east (1 361 m, from the M7), the enemy hollow (1 373 m) and the enemy gun positions (1 036–1 199 m) |
| `battery_n3` (north-west plateau, 41 m) | light howitzers | 1 334–1 541 m | the centre (1 226 m), the enemy butte (1 451 m), the enemy gun position on the east plateau (1 199 m); nothing else |
| any | light mortars (58–227 m) | – | from the rims only the ground at the foot |

No mortar or rocket launcher reaches an enemy start from a plateau (the
nearest is 1 361 m away). The test `mesa_desert_ranges_and_sight`
(`crates/cli/src/map_sight.rs`) checks: every gun position sees 2 ha or
more 20 m below and less than a twentieth of the land, a basin sees
nothing from above, no mortar or rocket launcher reaches an enemy start
from a gun position, light howitzers reach the centre from every gun
position (the shortest from the north and east plateau), the buttes lie
within the medium mortars of the centre. Since prompt 126 `map-sight`
also counts the `basin_*` markers of the other side as range targets.

Checks: `just map-check mesa_desert` passes; `just map-reach
mesa_desert`: every start, supply point, gun position and ramp top in the
main part for vehicles and infantry (89 % of the land open to vehicles,
10 % nobody: the cliffs, ramp sides and the edge strip), the tops of the
buttes without a ramp separate (`needle_*`), path lengths of both sides
equal; the test `mesa_desert_is_point_symmetric`. `just stuck-audit
--map mesa_desert`: 55 group orders, 176 units, all arrived (up the ramps
to the butte and the hollows). Pictures: `just mesa-desert-shots` (top,
oblique, centre ring, north plateau, a ramp, the hollow, the north-east
basin and the east plateau, beside the template if it is there). AI and
frame rate: [AI.md](AI.md#the-mesa-desert-prompt-126),
[PERFORMANCE.md](PERFORMANCE.md#mesa-desert-prompt-126).

#### `kessel_lake` ("Kesselsee", prompt 128)

An **own design** the user accepted (a drawing in `docs/.vorlagen/kesselsee/`,
not in the repository; the idea came from the minimap of a commercial game,
which is not rebuilt: only similar ingredients in an own arrangement).
Built around a **rock basin in the middle**: vehicles get into it only
through two passages, infantry also over two climbs; the lakes give a slow
way round over fords, the mountains a gun position on their foot.

- **Size** 2.0 × 2.0 km, biome `forest`, look `rock` (above), weather
  clear; point-symmetric about (1, 1): the north half counts, the sketch
  writes every line for both halves. Relief from the lake beds to 123 m
  (the corners); a broad 4 m lift keeps the land above 0 m.
- **The Kessel**: two C-shaped mesas (`[[mesa]]`, 22 m, foot from radius
  212 to 290 m around (1, 1), scree with boulders and a 180 % cliff on both
  sides, crags of massifs, outcrops and a few pines on top). The arcs end
  36 m beside the north–south axis: the two **passages** are about 70 m
  wide at the foot and flat; the field track from the ring track runs
  through both and the hamlet (three houses per half) on the meadow
  inside. **Climbs** (`climbs_m`, 38 %, 16 m, boulders across them): over
  the east arc in the north-east (outside and inside) and, as its image,
  over the west arc in the south-west; the ring top is open to infantry
  only (`height_*_rim`, `climb_*`).
- **Ring track** (radius 370 m, a closed `[[road]]`; a `[[ring_road]]`
  would flatten everything inside it), the main roads from the west and
  east start, the branches of the villages and the lake ways join it.
- **Lakes** north-west and south-east (`[[lake]] kind = "river"`): beaches,
  an islet with trees and a sandbank; two **fords** (`[[shoal]]`, 18 m)
  lead from the shore at the ford supply point over the islet to the beach
  in the north (south-east: the image), a slow way along the lake beside
  the lake way (shallow water, 30 % speed).
- **Mountains** north-east and south-west: three rock mountains (`peak`)
  per corner (summit 123 m in the corner, ridges along the edges), rock
  and crag woods above, conifers at the foot; the north and south start
  lie on the gentle foot.
- **Villages** north (crossing at (321, −571)) and south: loose houses
  along the main road and its branches (`[[town]]`, 26 m apart), golden,
  green and ploughed fields east and south-east, a field west; farmsteads
  at (643, −257) and its image; woods by the lake way, groups by the
  starts.
- **Starts**: team 0 west (player 0, (−855, 109)) and south (player 2),
  team 1 east (player 1, (857, −107)) and north (player 3, (321, −891));
  1v1 west against east (1.7 km). **Supply points**: the hamlet in the
  Kessel (`supply_kessel`, its own image), the villages
  (`supply_[ns]_village`), the fords (`supply_[ns]_ford`).

**Sight** (`just map-sight kessel_lake`; picture `--only=height_n_rim,supply_kessel,height_n_foot`):
the hamlet sees 14.7 ha, the inside of the Kessel and two strips out
through the passages, nothing over the ring; the rim (24 m) sees 3.2 ha,
2.6 ha of it 20 m below (the inside of the Kessel); the mountain foot (17 m)
11–13 ha down its slope; villages and fords 17–19 ha around them.

**Ranges** (game range = real range × 1/8, from `just map-sight
kessel_lake`; the other half the same mirrored):

| From | Target, distance | Reached by |
|---|---|---|
| the hamlet (centre) | both villages 547 m; both fords 680 m; the foot gun positions 836 m; the starts 863 m (east / west) and 948 m (north / south) | the villages from the Grille / sIG 33 (588 m) on (19 of 30 weapons); the fords from the heavy mortars (725 m); the foot positions from the Panzerwerfer (862 m); the starts from the sFH 13 (1 075 m) on |
| a start (east / west) | the Kessel 835 m; the enemy village 1 272 m; the enemy ford 1 385 m; the enemy south / north start 1 520 m; the opposite start 1 697 m | the Kessel from Panzerwerfer on (13); the village from light howitzers (9); the near enemy start only with the 25-pdr and leFH 18 (4); the opposite start with none |
| a start (north / south) | the Kessel 921 m; the own-side ford 935 m; the enemy west / east start 1 526 m; the opposite start 1 869 m | sFH 13 and longer (12); 25-pdr, leFH 18 (4); none |
| the mountain foot (`battery_*_foot`, 17 m up) | the Kessel 836 m; the enemy ford 1 088 m; the enemy village 1 381 m; the enemy west / east start 1 592 m | 13; BM-13 and longer (11); M7 and longer (7); only the Hummel (1) |
| a ford | its own islet and beach 208–260 m | every mortar from the medium ones |

No mortar or rocket launcher reaches an enemy start from a start or the
mountain foot; the Kessel is in reach of medium artillery from everywhere.

Checks: `just map-check kessel_lake` passes; `just map-reach kessel_lake`:
every start, supply point, ford end and the foot gun positions in the main
part for vehicles and infantry (89.7 % of the land open to vehicles,
4.5 % to infantry only: the ring tops and woods), the ring tops separate
for vehicles but in the main part for infantry, path lengths of both
sides equal; tests `kessel_lake_is_point_symmetric` and
`kessel_lake_ring_has_two_passages` (with the passages closed no vehicle
gets out of the Kessel, infantry does over the climbs; each passage is
open over 60 m on the ring's center line; a tank drives over both fords).
`just stuck-audit --map kessel_lake`: 45 group orders, 144 units, all
arrived. Pictures: `just kessel-lake-shots` (top, oblique, the Kessel,
the hamlet, a climb, the lake with its fords, the north village, the
mountains; beside the drawing if it is there). AI and frame rate:
[AI.md](AI.md#the-kessel-lake-prompt-128),
[PERFORMANCE.md](PERFORMANCE.md#kessel-lake-prompt-128).

#### `pit_hill` ("Grubenhügel", prompt 129)

An **own design** the user accepted (a drawing in
`docs/.vorlagen/grubenhuegel/`, not in the repository; its colours are
height bands; the idea came from the minimap of a commercial game, which is
not rebuilt). The map lives from its **relief**: valley floor, slopes,
uplands, rock bands and summits differ in sight, speed and ways.

- **Size** 2.0 × 2.0 km, biome `forest` without a look, weather clear;
  point-symmetric about (1, 1) (the north half counts, the sketch writes
  every line for both halves; the numbers come from a small script:
  ellipses, winding ramps). Heights from the lake beds (−0.1 m) to 115 m;
  the valley lies at about 5–8 m (a broad 5 m lift), so the values below
  count from it. The relief stays under 120 m on purpose: from 120 m on the
  terrain shader turns to its mountain look (snow on the summits, grass up
  to 42 % instead of earth from 20 %). Without a look the 32 % slopes show
  bare earth: the slopes read as brown bands like the height bands of the
  drawing; the `rock` look of `kessel_lake` kept them green (stage 1).
- **The pit hill** (`[[mesa]] name = "hill"`): foot 452 × 416 m, an even
  32 % slope to the upland ring at 35 m (343 × 307 m); the top
  (`[[mesa.tier]]`, 60 m) rises from 312 × 282 m at 34 % to 235 × 206 m.
  Rock bands (the top 18 m / 14 m of the slope at 180 %): on the lower slope
  the north and south quarters, on the upper slope the east and west
  quarters; the open quarters of the upper slope carry two rows of large
  boulders (`stop_vehicles`). So vehicles get onto the top only over the
  **two winding ramps** (`ramp_paths_m`, 18 m bed, track): from the
  north-east foot round to the north (398 m, 8.8 %) and on round the top's
  slope to its north-west rim (294 m, 8.5 %), and the image from the
  south-west; they reach the upland ring also over the open lower slopes
  (32 %, 36 % speed uphill). Infantry climbs everywhere except the rock
  bands. On the top a mining village (houses, two halls, a stone tower as a
  stand-in for the headframe, crates and timber) and **two pits** (hollow
  tiers, 64 × 43 m, 10 m deep, scree and a cliff, a 20 % ramp from the east
  / west end); a foot way crosses the top north–south with a gap at the
  boulder rows (a track there would open them to vehicles).
- **Side ridges** west and east: crescents between the ring track and the
  hill, 30 m high, 32 % slopes, the upland (35–50 m wide) along the middle;
  a dip of about 60 m between ridge and hill keeps them two heights. The
  drawing's ridges overlapped the hill's foot; to give them room the **ring
  track** is an ellipse of 750 × 590 m (drawing 636 × 579 m).
- **Mountain ranges** north and south (the drawing's outlines, run on
  250 m beyond the edge so that the slope is measured from the foot inside
  the map): a 40 m mesa whose slope is a rock band all round (`cliffs_m`
  with two equal points) above a 20 % foot, the only part open to vehicles;
  a rock step to 75 m, the summit block to 100 m and a rock peak on it
  (115 m), conifers on the upland, crags on the rock. A way along the foot.
- **Lake bays** north-west and south-east (`[[lake]]`, deep): the
  peninsula from the west edge (y −690 … −470 m, to x −716 m, a 17 m hump)
  hangs on a 55 m wide strip of land along the edge; the islet lies in the
  bay south of it (moved from the drawing, where it lay on land).
- **Railway** along the west edge (`[[rail]]`) to a **loading yard** outside
  the ring track (hall, crates, barrels), a **station** (station building,
  goods shed); the main road from the ring track past them to the far start;
  hamlets at the mountain foot (five houses) with tracks to the ring track
  and the main road; rocks (massifs, outcrops) in the valley and on the
  hill's slope; small woods at the ridge ends, the mountain foot, the lakes,
  the starts; tall grass in blotches on the slopes.
- **Starts**: team 0 west (player 0 (−715, 285), player 2 (−751, 921)),
  team 1 east (the images); 1v1 player 0 against 1. **Supply points**:
  the top (`supply_kuppe`), the stations, the hamlets, the ridge tops, the
  peninsulas (`supply_[ns]_*`). Markers on path cell centres.

**Sight** (`just map-sight pit_hill`; picture
`--only=height_n_rim,height_n_plateau,height_n_ridge_rim,height_n_foot,height_n_valley`).
The game's sight is 250 m (1/8 of 2 km) plus up to 25 % downhill, shorter
than the distances of the drawing, so the staging holds within it: the
middle of the top sees only the top (11.3 ha, its flat 235 m hide every
slope); the rim of the top (66 m) sees 8.6–10.7 ha, 1.7–3.6 ha of it 20 m
lower, down the slopes into the ring valley (the valley marker north of the
hill) and onto the upland ring; the upland ring 6–9 ha; the ridge rim (36 m)
6.7 ha, the dip and the hill's lower slope, not the upland (280 m) and not
the village; the mountain foot (12 m) 10–11 ha of its own valley; the
valley 18 ha. Both halves differ by up to 2 ha (8 m vision cells, as on
the other point-symmetric maps).

**Ranges** (game range = real range × 1/8, from `just map-sight pit_hill`):

| From | Target, distance | Reached by |
|---|---|---|
| the top (centre) | ridges 612 m, hamlets 642 m, mountain foot 717 m, the near starts 743 m, peninsulas 1 022 m, stations 1 139 m, far starts 1 167 m | ridges, hamlets, foot from the heavy mortars (su_pm38, 725 m) on (17 of 30); near starts from the GrW 42 (16); peninsulas from the sFH 13 (12); stations and far starts from the leFH 18/39 (9) |
| a station | the top 1 139 m; the own ridge 1 623 m; enemy points 1 559–2 317 m | the top from 9 weapons; the rest only the Hummel or nobody |
| a hamlet | the top 642 m; the enemy near start 1 387 m | 17; 7 (M7 and longer) |

No mortar or rocket launcher reaches an enemy start from a start, station
or hamlet; the top is in reach of medium artillery from both sides.

Checks: `just map-check pit_hill` passes; `just map-reach pit_hill`: every
start, supply point, the upland markers, both pits and all ramp tops in
the main part for vehicles and infantry (91.5 % of the land for vehicles,
2.2 % infantry only: the top's slope behind the boulders, woods; the
mountain uplands are separate, as meant), path lengths of both sides
equal; tests `pit_hill_is_point_symmetric` and
`pit_hill_top_only_over_ramps` (with the upper ramps closed no vehicle
gets off the top, infantry does; a ray through a lower rock band is closed
even to infantry; a tank drives from every start onto the top, the upland
ring and into both pits; both ramp legs under 12 %), the map in the
generated-twice test. `just stuck-audit --map pit_hill`: 65 group orders,
208 units, all arrived. Pictures: `just pit-hill-shots` (top, oblique, low
from the side, the hill, the top, a ramp, a ridge, the mountains, the lake,
the station; beside the drawing if it is there). AI and frame rate:
[AI.md](AI.md#the-pit-hill-prompt-129),
[PERFORMANCE.md](PERFORMANCE.md#pit-hill-prompt-129).

#### `rubble_town` ("Trümmerstadt", prompt 172)

A **point-symmetric** 2.4 × 2.4 km late-winter urban battlefield (`mirror = "point"` about `(1, 1)`, `biome = "forest"`, `look = "mud"`, `weather = "overcast"`, `tags = ["multiplayer"]`) scaled from `docs/.vorlagen/truemmerstadt/img.webp`:

- **Z-shaped river & nine bridges (zero fords):** deep 46 m main river crossed by three full-weight `stone_long` road bridges (`(-280, -68)`, `(1, 1)`, `(282, 70)`); deep 26 m NW/SE side arms each crossed by two full-weight stone bridges and one 16 t wooden bridge (`bridge_nw_wood` / `bridge_se_wood`, for light forces and infantry). Blowing any single bridge keeps all starts connected to all 11 supply points; blowing all three main bridges isolates North from South (test `rubble_town_bridges_and_damage`).
- **Ruined town & perimeter defenses:** 302 town houses (108 Intact, 116 Damaged [38.4 %], 78 Ruin [25.8 %]) on ≥14 m main avenues, church & monument square, manor house, NE/SW factory quarters, fountain parks, 762 shell craters, and town-edge zigzag trench lines with round MG pillboxes and hedgehogs.
- **Indirect 1/8 ranges** (`test map_sight::rubble_town_ranges`): closest enemy starts `1 769 m` (0/30 divisional weapons); mortars from `trench_n_edge` cover the main bridges (`591–666 m`, 17/30) without reaching enemy starts (`1 700–1 734 m`, 0/30).

Checks: `just map-check rubble_town` (0/0), `just map-reach rubble_town` (95.4 % vehicles, 100.0 % single component, exact meter-for-meter symmetry), `just stuck-audit --map=rubble_town` (446/448 = 0.7 %), tests `rubble_town_is_point_symmetric`, `rubble_town_bridges_and_damage`, `map_sight::rubble_town_ranges`. AI and performance: `docs/AI.md`, `docs/PERFORMANCE.md`.

#### `island_town` ("Inselstadt", prompt 170)

A deliberately **asymmetric**, parity-balanced 2.8 × 2.4 km urban map (`biome = "forest"`, `weather = "clear"`, `tags = ["multiplayer"]`) rectified from the oblique view `docs/.vorlagen/inselstadt/img.webp` (red flag omitted per `docs/SOURCES.md`):

- **Island & seven bridges (zero fords):** deep 54 m river ring enclosing a ~1.16 × 0.76 km old town (~166 block houses: ~50 % Intact, ~33 % Damaged, ~17 % Ruin; church, monument fountain square, town hall) linked to the banks by seven `stone_long` bridges (NW, N, NE rail/road, E, SE, S, W — all drivable & individually blowable). Blowing any single bridge keeps every start connected to both island squares; blowing all seven isolates the island completely (test `island_town_bridges_parity_and_balance`).
- **North vs South parity:** North holds factories, vaulted railway station, rail yard with 3D tracks & freight wagons, water towers, and bank trenches/bunkers; South holds the SW fortified gun hill (`fort_coast_gun` + casemate + pillboxes), bank trenches, warehouses/houses, and summer farmland. Team Panzer IV path sum to both island squares: North `6 000 m` vs South `5 899 m` (**1.71 % diff**, target ≤ 5 %).
- **Indirect 1/8 ranges** (`test map_sight::island_town_ranges`): closest enemy starts `1 879 m` (0/30 divisional weapons); bank positions (`supply_north_factory`, `supply_north_station`, `height_gun_hill`) cover the Old Town island (`751–916 m`, 12–16/30) without reaching enemy starts (`1 559–2 087 m`).

Checks: `just map-check island_town` (0/0), `just map-reach island_town` (96.9 % vehicles, 100.0 % single component), `just stuck-audit --map=island_town` (364/368 = 0.9 %, 0 vehicle stalls), tests `island_town_bridges_parity_and_balance`, `map_sight::island_town_ranges`. AI and performance: `docs/AI.md`, `docs/PERFORMANCE.md`.

#### `cliff_island` ("Felseninsel", prompt 171)

A **sixfold rotationally symmetric** circular fortress island (~2.56 km diameter inside a `3.2 × 3.2 km` sea, `sea = true`, `biome = "forest"`, `look = "vivid"`, `weather = "clear"`, `tags = ["multiplayer"]`) designed from `docs/.vorlagen/felseninsel/img.webp` for 1v1, 2v2, 3v3, and 6-player FFA:

- **Three stacked `[[mesa]]` elevation tiers:** sheer coastal cliffs rise from deep water (`-3.1 m`, no landings) to a `25 m` green central basin (six ponds, inner ring track, `36 m` hilltop castle ruin); six `40 m` intermediate plateaus (`over = true`) carry ruined stone circles (`env_rock` + `env_wall_stone`); a continuous `60 m` outer rim (`6` overlapping `over = true` arc mesas) carries the six camps, rim outposts, and a `12 m` ring road.
- **18 wide vehicle ramps & 6-fold fairness:** 12 ramps (`477 m`) descend from the 60 m rim onto the six 40 m plateaus and 6 radial ramps (`200 m`) descend into the 25 m basin, all drivable by 57 t Tiger tanks (`test cliff_island_sixfold_fairness_and_ramps`). Across all 6 starts, vehicle path lengths agree within **1.97 %** to `supply_center`, **0.91 %** to the nearest plateau, and **0.21 %** to the nearest rim outpost (target ≤ 3 %).
- **Sight & indirect 1/8 ranges** (`just map-sight cliff_island`, `test map_sight::cliff_island_ranges`): all six plateaus see an identical `7.9 ha` (`106 m` mean, `159–160 m` max); rim overlooks (`60–62 m`) see `13.7–15.0 ha` with `3.0–4.3 ha` ≥20 m below; opposite starts (`2 220 m`) and 2nd-neighbor starts (`1 922 m`) lie outside divisional artillery (`0/30`), while adjacent starts (`1 110 m`) sit at light/medium howitzer range (`9/30`).

Checks: `just map-check cliff_island` passes (0 errors, 0 warnings); `just map-reach cliff_island`: 84.2 % of land open to vehicles (95.7 % in main component), all 6 starts and 13 supply points on `main`; `just stuck-audit --map=cliff_island`: 95 orders, 304/304 arrived (**0.0 % stuck**); tests `cliff_island_sixfold_fairness_and_ramps`, `map_sight::cliff_island_ranges`, and `sketch_maps_are_the_same_every_time`. AI and performance: `docs/AI.md`, `docs/PERFORMANCE.md`.

#### `four_forts` ("Vier Werke", prompt 169)

A **point-symmetric** 4.0 × 2.248 km (nearest 4 m path-grid multiple to 4.0 × 2.25 km) green summer battlefield (`mirror = "point"` about `(1, 1)`, `biome = "forest"`, `weather = "clear"`, `tags = ["multiplayer"]`) after `docs/.vorlagen/vierwerke/img.webp` (all red crosses omitted per `docs/SOURCES.md`):

- **Four fortified hill works:** NW/SE `(∓1160, ∓670)` and SW/NE `(∓1170, ±345)` earth hills (`r = 215 m`, `h = 12 m`) crowned with `fort_casemate_gun`, `fort_battery_concrete` (`Disarmed` cupola proxy), four `fort_bunker_mg`, a C-shaped zigzag trench ring, barbed wire, and a continuous anti-tank `fort_dragon_teeth` line (`blocks = "large"`) open to vehicles **only to the rear** while infantry passes freely through the works (test `four_forts_bridges_forts_and_lanes`).
- **Brook, bridges & greener no man's land:** winding 22 m S-curve brook with three stone bridges (`(-48, -680)`, `(1, 1)`, `(50, 682)`) and two swampy fords (`(112, -340)`, `(-110, 342)`); blowing any single bridge keeps all starts connected to all 11 supply points, and blowing all three still leaves the fords open. Looser shell craters (`4 358`, `1 444` with water), white blooming trees (`env_tree_blossom`), ruined church & farmsteads, intact flank villages, and bright yellow grain/green pasture fields.
- **Indirect 1/8 ranges** (`test map_sight::four_forts_ranges`): closest camps `3 302 m` (0/30 divisional weapons); from `fort_nw` / `fort_sw` mortars and light howitzers cover the own bridge and no man's land up to the brook (`bridge_n` `1 112 m` [9/30], `supply_center` `1 220–1 341 m` [7–9/30]), while enemy forts (`2 355–2 682 m`, 0/30) and enemy starts (`2 822–2 992 m`, 0/30) stay strictly out of range.

Checks: `just map-check four_forts` passes (0 errors, 0 warnings); `just map-reach four_forts`: 95.6 % open to vehicles (100.0 % in main component), exact meter-for-meter symmetry (`supply_center` `1 985 / 1 995 m`, fort courtyards `583 / 415 m`); `just stuck-audit --map=four_forts`: 105 orders, 336/336 arrived (0.0 % stuck); tests `four_forts_is_point_symmetric`, `four_forts_bridges_forts_and_lanes`, `map_sight::four_forts_ranges`, and `sketch_maps_are_the_same_every_time`. AI and performance: `docs/AI.md`, `docs/PERFORMANCE.md`.

#### `western_front` ("Westfront", prompt 168)

A **point-symmetric** 4.0 × 2.0 km positional battlefield (`mirror = "point"` about `(1, 1)`, `biome = "forest"`, `look = "mud"`, `weather = "fog"`, `tags = ["multiplayer"]`) designed from `docs/.vorlagen/westfront/img.png` (layout) and `westfront_beschreibung.md` (dimensions and rules, correcting the SVG's missing brook, rigid trench grid, and undersized villages):

- **Brook & crossings:** winding 22 m S-curve brook straight north–south at all three stone bridges (`(-60, -610)`, `(1, 1)`, `(62, 612)`) plus two swampy fords (`(110, -310)`, `(-108, 312)`) and 60 marsh puddles. Blowing any single stone bridge keeps every start connected to all 11 supply points; blowing all three still leaves the two swampy fords open for vehicles (test `western_front_bridges_fords_and_lanes`).
- **Trench rings & vehicle gates:** zigzag trench rings (`[[trench]]`), barbed wire (`[[wire]]`), gun casemates (`fort_casemate_gun`), MG bunkers (`fort_bunker_mg`), and forward bunker lines surround each side's camp and two fortified hills while maintaining wide clear vehicle lanes through the rings (measured north `112 m`, middle `156 m`, south `96 m`, well above the ≥12 / ≥14 m floor).
- **No man's land & flanks:** 12 020 craters (4 846 with water), shattered trees, and ruined church/farmstead cover break sightlines (mean `140–163 m`, max `248–253 m`, zero points see enemy approaches); intact/damaged flank church villages (`NW`/`SE`), farmsteads (`SW`/`NE`), fields, and corner woods frame the flanks.
- **Indirect 1/8 ranges** (`test map_sight::western_front_ranges`): closest camps `3 202 m` (0/30 divisional weapons); from `trench_w_ring` light howitzers and mortars cover no man's land up to the brook (`supply_nw_ruin` `809 m` [13/30], `bridge_n` `1 218 m` [9/30], `supply_center` `1 245 m` [9/30]) while enemy starts remain out of range (`2 823–2 874 m`, 0/30).

Checks: `just map-check western_front` passes (0 errors, 0 warnings); `just map-reach western_front`: 92.0 % open to vehicles (100.0 % in main component), exact meter-for-meter symmetry (`supply_center` `1 890 m` from starts 0 & 1, `1 900 m` from starts 2 & 3); `just stuck-audit --map=western_front`: 105 orders, 336 units, **336 arrived (0.0 % stuck)**; tests `western_front_is_point_symmetric`, `western_front_bridges_fords_and_lanes`, `map_sight::western_front_ranges`, and `sketch_maps_are_the_same_every_time`. AI and performance: `docs/AI.md`, `docs/PERFORMANCE.md`.

#### `railway_valley` ("Modellbahntal", prompt 159)

A compact, deliberately **asymmetric** alpine valley (`1.2 × 0.8 km`, `biome = "forest"`, `look = "vivid"`, `weather = "clear"`, `tags = ["multiplayer"]`, Village vs Castle) after `docs/.vorlagen/modellbahntal/modellbahntal.webp`: 1:1 building and bridge sizes packed tightly into a dramatic model-railway basin surrounded by rocky rims and a closed **ring railway**.

- **Water & bridges:** turquoise river with three waterfalls (upper fall, mill stream fall, lake outflow fall) feeding a deep mountain lake with an islet and boat pier; crossed by two stone road bridges (`bridge_north`, `bridge_east`), one vehicle ford (`ford_mill`), a drivable stone-arch viaduct (`height_viaduct`), and a south-east rail bridge (`supply_rail_bridge`).
- **Ring railway & tunnels:** closed 3 256 m loop encircling the entire valley via the NW viaduct, east mountain rail tunnel (`350 m`), SE rail bridge, and west mountain rail tunnel (`330 m`, both with `5.5 × 5.0 m` clearance for Panzer IV and steep rock ridges above the bores). Blowing any single bridge or collapsing either tunnel leaves every start connected to every supply point (test `railway_valley_ring_bridges_tunnels_and_balance`).
- **Village vs Castle:** West holds the half-timbered town (`env_house_timber*`, church, fountain square, pink `env_tree_blossom` trees, station); East holds the hilltop castle (`+22 m`, keep, bastions, east drive-in ramp, west infantry climb `env_climb_steps`), watermill, east bridgehead hamlet with sandbag cover, farm and vineyard.

**Team drive-time balance** (Panzer IV sum from each start to all 7 supply points, test `railway_valley_ring_bridges_tunnels_and_balance`):

| Team / Start | Sum to all 7 supply points | Team sum | Difference |
|---|---|---|---|
| Team 0 West — Start 0 / Start 2 | 554 s / 577 s | 1 131 s | **8.7 %** (target ≤ 15 %) |
| Team 1 East — Start 1 / Start 3 | 494 s / 546 s | 1 040 s | |

**Sight & indirect 1/8 ranges** (`just map-sight railway_valley`, test `map_sight::railway_valley_ranges`): on `1.2 × 0.8 km` indirect weapons reach nearly the entire valley (`height_castle` → `supply_village_square` 573 m [19/30], `supply_mill` 238 m [26/30], `supply_station` 800 m [13/30]; `height_church_square` → `supply_castle` 573 m [19/30], `supply_east_bridge` 336 m [24/30]); sight decides (`supply_east_bridge` 18.1 ha, `supply_station` 15.0 ha, `supply_mill` 14.9 ha, `supply_village_square` 11.3 ha).

Checks: `just map-check railway_valley` passes (0 errors, 0 warnings); `just map-reach railway_valley`: 82.3 % open to vehicles (99.6 % in main component), every start & supply point reachable both with tunnels open and with both tunnels collapsed; `just stuck-audit --map=railway_valley`: 80 orders, 256 units, **256 arrived (0.0 % stuck)**; tests `railway_valley_ring_bridges_tunnels_and_balance`, `map_sight::railway_valley_ranges`, and `sketch_maps_are_the_same_every_time`. AI and performance: `docs/AI.md`, `docs/PERFORMANCE.md`.

#### `skerry_fjord` ("Schärenfjord", prompt 154)

A **point-symmetric** Nordic fjord map (`mirror = "point"` about `(1, 1)`, `sea = true`, look `vivid`, `tags = ["multiplayer"]`) redesigned for playable 2v2 / 1v1 balance from `docs/.vorlagen/schaerenfjord/schaerenfjord.webp`: instead of one-sided bridges and isolated camps, a deep fjord separates two rocky mainlands linked by **three two-bridge island routes** plus **infantry-only skerry shoals**.

- **Size** 2.4 × 2.4 km, biome `forest` (`look = "vivid"`), clear, relief `-3.1 .. 147.3 m` (snow-capped impassable edge peaks `[[hill]] kind = "peak"`, four coastal waterfalls, rocky skerries).
- **Three routes & six long stone bridges** (`stone_long`, 7 arches each = 42 segments): north route over North Fort Island (`(-400, -651)` & `(240, -771)`), middle route over the Middle Castle Island (`(-330, -21)` & `(332, 23)`), and south route over South Fort Island (`(-238, 773)` & `(402, 653)`). Blowing any single bridge keeps both mainlands connected over the other two routes; blowing all six blocks vehicles while infantry still crosses to the castle and opposite mainland over the skerry shoals.
- **Infantry-only lighthouse islands:** `supply_island_east_light (600, -180)` and `supply_island_west_light (-598, 182)` stand on skerry shoals closed to all vehicles (even 57 t Tiger) by dense uncrushable `env_rock Large` boulder lines (`on_water = true`), leaving them exclusively for infantry.

**Three-route Tiger drive times** NW Start 0 → SE Start 1 (test `skerry_fjord_bridges_shoals_and_drive_times`, spread 5.7 %, well within the 30 % target):

| Route | Islands & bridges | Tiger (`de_tiger1_e`) time |
|---|---|---|
| North route | `bridge_nw` → North Fort Island → `bridge_ne` | 296 s |
| Middle route | `bridge_mid_w` → Middle Castle Island → `bridge_mid_e` | 280 s |
| South route | `bridge_sw` → South Fort Island → `bridge_se` | 295 s |

**Sight** (`just map-sight skerry_fjord`): castle rims `height_castle_w` / `height_castle_e` see `10.1–10.5 ha` and directly observe `bridge_mid_w` / `bridge_mid_e`; fort rims `height_north_fort_s` / `height_south_fort_n` see `10.2 ha` (looking 20+ m down onto the fjord); coastal cliffs `height_nw_cliff` / `height_se_cliff` see `18.3–18.4 ha` and cover `bridge_nw` / `bridge_se`; lighthouse islands see `17.2–17.4 ha` over the fjord.

**Indirect 1/8 ranges** (`map_sight::skerry_fjord_ranges`; closest enemy camps 1 857 m, **0 of 30** divisional weapons reach that far):

| From | Target, distance | Reached by (of 30) |
|---|---|---|
| `start_0` (NW) | `bridge_nw` 600 m, `supply_north_fort` 871 m, `bridge_mid_w` 1 101 m, `supply_castle` 1 324 m, `start_3` 1 857 m, `start_1` 2 648 m | 17, 12, 9, 9, enemy camps **0** |
| `height_castle` | `bridge_mid_w/e` 332 m, `supply_north/south_fort` 726 m, `bridge_nw/se` 765 m, `bridge_ne/sw` 808 m, harbors 939 m | 24, 16, 15, 13, 12 |
| `height_north_fort` | `bridge_ne` 324 m, `bridge_nw` 327 m, `supply_castle` 726 m, `bridge_mid_w` 742 m, `bridge_mid_e` 850 m, `start_1` 1 949 m | 25, 24, 16, 16, 13, 0 |

Checks: `just map-check skerry_fjord` passes (0 errors; 2 expected vehicle warnings for the two infantry-only lighthouse islands); `just map-reach skerry_fjord`: 82.8 % of land open to vehicles (97.4 % in main component), both lighthouse islands strictly infantry-only; tests `skerry_fjord_is_point_symmetric`, `skerry_fjord_bridges_shoals_and_drive_times`, `map_sight::skerry_fjord_ranges`, and `sketch_maps_are_the_same_every_time`; `just stuck-audit --map=skerry_fjord`: 100 orders, 320 units, 318 arrived (0 vehicle stalls, 1.0 % orders). AI and performance: `docs/AI.md`, `docs/PERFORMANCE.md`.

#### `river_spit` ("Landzunge", prompt 153)

An **own design** inspired by the river-hook topology of `docs/.vorlagen/landzunge/landzunge.webp` (not in the repository); it diverges deliberately from the template by exiting the river west instead of south, enforcing strict NW–SE diagonal mirror symmetry (`mirror = "diag"`, `(x, y) -> (y, x)`), omitting the southern canal and all commercial-game markings, and laying out its own settlements and supply points.

- **Size** 2.0 × 2.0 km, biome `forest`, weather clear, `tags = ["multiplayer"]`, `mirror = "diag"` (exact transpose of all 1 001 × 1 001 height/terrain samples, 500 × 500 path cells, bridges, and objects from the NE source half `x > y` onto the SW half `x < y`; landmarks centered on `x = y` with heading 135°/315° are their own images).
- **River and crossings:** 50 m river hook from `(300, -1000)` around the east knee `(700, -180)` and diagonal apex `(-300, -300)` to `(-1000, 300)`. Four bridges and two fords separate the outer land from the north-west farmland: two full-weight stone bridges at `(101, -260)` (NS) and `(-260, 101)` (WE) from the peninsula tip; two 16 t load-limited wooden bridges at `(350, -699)` (WE) and `(-699, 350)` (NS) for light forces and infantry; two shallow fords (`30 %` speed) at the river knees `(680, -99)` and `(-99, 680)`.
- **Three routes:** across the central peninsula (four 8.5 m walled hills at `(25, -160)`, `(185, -35)` and mirrored around the center square `(60, 60)`), through the south-east town (two curved quarter-circle house rows facing the peninsula, small blocks, fountain park `(620, 620)`, town hall, church), or through the north-west farmland (two-arm linear village meeting at `(-450, -450)`, patchwork fields, farms, bridgehead walled hills `(260, -320)` / `(-320, 260)`). Corner estates at `(800, -800)` / `(-800, 800)` and walled gun positions at `(880, -460)` / `(-460, 880)`.

**Drive times** from Start 1 (NE) / Start 0 (SW) (test `river_spit_bridges_fords_and_drive_times`):

| Destination | Light tank (`de_pz2_c`, 8.9 t) | Heavy tank (`de_tiger1_e`, 57 t) | Notes |
|---|---|---|---|
| `supply_center` | 153 s | 135 s | Peninsula route (both use main road) |
| `supply_town_park` | 143 s | 126 s | South-east town route (no water) |
| `supply_village` | 131 s | 215 s | Light tank uses the 16 t wooden bridge directly; heavy tank detours via the stone bridge (+84 s) |

**Sight** (`just map-sight river_spit`, test `map_sight::river_spit_sight_and_ranges`): all four peninsula hills (`6.6–6.8 ha` each) see `supply_center` (`16.3 ha`) and do not see into `supply_town_park` (`7.4 ha`, screened by the curved house rows); both bridgehead hills (`8.0 ha` each) see their stone bridge directly; gun rings see `3.6 ha` locally and see nothing of the enemy half.

**Indirect 1/8 ranges** (`map_sight::river_spit_sight_and_ranges`; closest enemy camps 1 909 m, 0 of 30 divisional weapons reach that far):

| From | Target, distance | Reached by (of 30) |
|---|---|---|
| `height_ne_gun_ring` | `bridge_ne_stone` 804 m, `height_ne_east_hill` 815 m, `height_ne_north_hill` 906 m, `supply_center` 971 m, `supply_town_park` 1 111 m, `supply_village` 1 330 m, `supply_sw_gun_ring` 1 895 m, `start_0` 1 964 m, `start_2` 1 926 m | peninsula & north bridge 9–13, town park & village 9, enemy starts & gun ring **0** |
| `height_ne_north_hill` | `bridge_ne_stone` 126 m, `supply_center` 223 m, `bridge_sw_stone` 386 m, `supply_village` 557 m, `supply_town_park` 981 m, enemy starts 1 090–1 101 m | 27, 27, 22, 19, 12, 9–11 |
| `height_ne_bridgehead` | `bridge_ne_stone` 170 m, `supply_center` 429 m, `supply_village` 722 m, `supply_town_park` 1 007 m, enemy starts 1 373–1 374 m | 27, 22, 17, 12, 7 |

Checks: `just map-check river_spit` passes (0 errors, 0 warnings); `just map-reach river_spit`: 94.6 % of land open to vehicles (100.0 % in main component), every start and supply point reachable for vehicles and infantry, exact meter-for-meter symmetry between Team 0 and Team 1; tests `river_spit_is_mirror_symmetric`, `river_spit_bridges_fords_and_drive_times` (blowing wooden bridges affects light tanks only; blowing all four bridges keeps farmland reachable via both fords), `map_sight::river_spit_sight_and_ranges`, and `sketch_maps_are_the_same_every_time`. `just stuck-audit --map=river_spit`: 95 orders, 304 units, 303 arrived (0 vehicle stalls, 1 infantry unit stopped beside another unit). AI and performance: `docs/AI.md`, `docs/PERFORMANCE.md`.

#### `omega_bend` ("Omegaschleife", prompt 130)

An **own design** the user accepted after two rounds (a drawing in
`docs/.vorlagen/omegaschleife/`, not in the repository; the idea came from
the minimap of a town map of a commercial game, which is not rebuilt): few
houses, much meadow and wood, every way curved, no landmark in the middle.

- **Size** 2.0 × 2.0 km, biome `forest` without a look, weather clear;
  mirror-symmetric west against east about x = 1 m (`mirror = "west"`,
  above; the sketch writes every line for both halves, the numbers come
  from a small script: circle, bends, the drawing's curves). Gentle ground
  (5–10 m: a broad 5 m lift, waves of 2–4 m away from the river, a 3 m
  rise under the peninsula village), the banks 3 m lower over 40 m.
- **River** (`[[river]]`, 85 m wide, one line of points): straight from
  the west edge at y = −179 m, a bend of 112 m radius tangent to the
  **loop** (a circle of 320 m round (0, −594), its top 86 m from the north
  edge), over the north and mirrored back to the east edge. The drawing
  meets the loop with a kink at the foot; the bend replaces it (no spike
  of land). The **neck** between the two bends is 392 m between the centre
  lines, 307 m of land.
- **Bridges**: four long stone bridges (`stone_long`, five high arches,
  100 m, deck 6 m above the banks) over the full width, the water not
  narrowed: north–south over the straight reaches at x = −711 / 713 m,
  west–east over the loop sides at y = −595 m.
- **Peninsula**: a church on the axis and four houses round the cross track
  between the loop bridges, a track from the neck along the axis through
  the village to the church, a small wood on each side of the church.
- **North quarters** (north of the river, outside the loop), reached only
  over the bridges: a farmstead with a grain field, a wood at the west /
  east edge, a small wood, a single house at the bridge; a road from the
  south bridge to the loop bridge, tracks to the edge and past the farm.
- **South**: hamlets of five buildings round a small square at the south
  bridgeheads and of three at the first starts; wood strips west and east
  of the middle (x ±400…540 m) in a darker meadow (tall grass in
  blotches), small woods, a larger wood in each south corner, two grain
  fields per side, scattered trees in the south-west and south-east; a
  deep pond in the middle (230 × 180 m); a small station at the south edge
  (a goods hall over the end of a track on the axis, two wings, a
  forecourt) and a single house on each side. Woods are open stands
  (9 m spacing, frame rate). A way along the axis could not snake and stay
  symmetric: neck → pond and pond → station are each two mirrored bows (a
  lens), so both sides have their own way past the pond.
- **Starts**: team 0 west (player 0 (−855, 605), player 2 (−819, 913)),
  team 1 east (the images); 1v1 player 0 against 1. **Supply points**:
  north of the pond, the peninsula village and the station forecourt on
  the axis; the loop bridges (in the north quarters), the south
  bridgeheads and the start hamlets (`supply_w_*` / `supply_e_*`). Every
  point on a path cell centre.

**Sight** (`just map-sight omega_bend`, pictures `--only=supply_village`,
`--only=supply_pond`, `--only=height_w_woodstrip,height_e_woodstrip`). On
gentle ground the game's 250 m decide: north of the pond 18.3 ha round
the pond (the water and the two lens ways), the peninsula village 15.8 ha
(church and houses shut out parts, the loop banks are at its edge), the
east edge of a wood strip 13.6–14.6 ha towards the middle (the wood itself
hides everything behind it), a loop bridge 17 ha of its quarter and the
bridge, a south bridgehead 11.6 ha; the gun positions see nothing of the
other side.

**Ranges** (game range = real range × 1/8, from `just map-sight
omega_bend`):

| From | Target, distance | Reached by |
|---|---|---|
| a start (`battery_*_start`) | enemy starts 1 679–1 680 m, enemy bridgehead / hamlet / start 1 576–1 648 m, the pond 983 m, the village 1 324 m | the enemy starts: nobody; the enemy hamlet and bridgehead only the Hummel; the pond from the sFH 13 on (12 of 30), the village from the leFH 18/39 (9) |
| behind the wood strip (`battery_*_wood`) | enemy wood position 1 128 m, enemy starts 1 448–1 505 m, enemy bridgehead 1 316 m, the pond 631 m, the village 966 m | the enemy wood position and bridgehead from the light howitzers (9); the enemy starts from the M-30 / 25-pdr on (4–5); the pond from the heavy mortars on (17) |
| the peninsula village | the loop bridges 520 m, the pond 500 m, south bridgeheads 850 m, hamlets 1 251 m | bridges and pond from the 4.2-inch / Calliope on (20–21); bridgeheads from the Panzerwerfer (13) |
| north of the pond | the village 500 m, station 692 m, bridgeheads 713 m, loop bridges 815 m, hamlets 903 m | 21, 17, 17, 13, 12 |

No mortar reaches an enemy start or the enemy half's supply points from a
start; the middle (pond, village) lies within heavy mortars and medium
artillery of both sides.

Checks: `just map-check omega_bend` passes; `just map-reach omega_bend`:
every start, supply point and marker in the main part for vehicles and
infantry (96.3 % of the land for vehicles, 3.0 % infantry only: woods),
path lengths of both sides equal; tests `omega_bend_is_mirror_symmetric`
and `omega_bend_north_only_over_bridges` (with every bridge down nobody
gets from a start into the north quarters, everybody still onto the
peninsula over the neck; with only the south bridges down the peninsula
is reached from the north quarters over the loop bridges), the map in the
generated-twice test. `just stuck-audit --map omega_bend`: 115 group
orders, 368 units, 365 arrived; two Panzer IV of a group gave up beside
the north ramp of the west south bridge (slope of the embankment, as on
`archipelago` [open]). Pictures: `just omega-bend-shots` (top, oblique,
loop, peninsula village, a south bridge, a loop bridge, the neck, the
pond, a wood strip, the bridgehead hamlet, the north quarter, the
station; beside the drawing if it is there). AI and frame rate:
[AI.md](AI.md#the-omega-bend-prompt-130),
[PERFORMANCE.md](PERFORMANCE.md#omega-bend-prompt-130).

#### `battery_heights` ("Batteriehöhen", prompt 131)

An own design after the template `docs/.vorlagen/batteriehoehen/` (an
invented situation map; its names are not used), 4 km × 4 km, point-
symmetric about (1, 1): the sketch is written by a small design script
that keeps the west side and emits every element with its image; field
works (trenches, wire) only in the north half, as the generator copies
them. Team 0 west (players 0 and 2: starts (−1 750, −400) at the foot of
the big height, (−1 700, 500) at the foot of the smaller one), team 1
east at the images.

**Ranges first.** The template is about 8 km wide; the game compresses
indirect fire to 1/8 of the real range and sight to 250 m (2 km real),
so its distances did not work: a light howitzer behind the template's
heights would reach nothing across the river, an observer on the heights
would see only his own slope. The layout follows the game's ranges instead
(the river's center line and the trench lines first, the heights and gun
positions after them, checked by the design script and by the test
`battery_heights_ranges_and_sight`):

| From | Weapon (catalog, game range) | Reaches |
|---|---|---|
| front positions `battery_?1`–`5` (big height east part, smaller height, valley behind the switch line) | light field howitzer, 105 mm M2A1 (1 409 m; leFH 18 1 541 m, 25-pounder 1 532 m) | the enemy front trench (1 157–1 277 m to its nearest point), the river; each bridge from at least one front position of each side (north bridge from `?1` and `?2`, the middle bridge from three, the south bridge from `?3` and `?4`) |
| rear positions `?6`–`?8` (west part of the big height, west edge of the smaller one) | light howitzers | not the river (its water 1 550–1 600 m away) |
| | the heaviest gun (Hummel, 1 666 m) | the river, nothing beyond it |
| every position | any gun | no enemy position (1 900–2 750 m) and no enemy start (over 2 400 m) |
| the front trenches | heavy mortars (12 cm, 756 m; 4.2 inch 469–500 m) | the enemy front trench from every point of the own one (at most 680 m apart) |
| | medium mortars (300–380 m) | the river and the far bank only where the trench runs close to the water (south of the middle bridge) |
| the enemy trenches and anything east of the river | any gun | no start of the west (1 740 m and more) |

The light howitzer of the rules is the 105 mm M2A1 (the prompt names about
1.4 km); the 75 mm pack howitzer (1 099 m) is a mountain gun and reaches
the enemy trench only from the valley position.

**Layout.** The river (130 m) runs from (130, −2 000) over the north
bridge (190, −1 350), its widest eastern bend (400, −740) and the middle
bridge (1, 1) to the images; north–south for a stretch at every bridge
(the bridges are axis-aligned, west–east). The three bridges are long
stone arches over the whole width (`stone_long`, prompt 122), MG bunkers
(`bridgehead`) at their heads, craters (45 per hectare) on both banks
around the middle one. Fords (`ford`, slow shallow water) at the marsh,
(380, −600) and its image: open to every unit (the rules have no ground
for infantry only), but the marsh behind them is mud (40 % speed) with
puddles and tall grass. The west front trench runs from the north bridge
behind the marsh (about 450 m from the river's center in the bend) to
the middle bridge and, south of it, close behind the bank (100–160 m)
to the south bridge; fire bays every 40 m, MG nests every third, dugouts
every second; wire 50 m in front; short communication trenches back to
the bank road; open at the roads. The switch line crosses the west valley
at y = 320 facing south, with a gap for the track from the south start.

**Heights** are `[[mesa]]` hills with even slopes (prompt 129): the big
one 65 m with a 36 % slope and a 40 m rock band on the side of the valley
(east), its foot running off the west and north edge of the map so that
its plateau reaches far enough back for the rear positions; two winding
ramps from the south (9.6 % and 10.6 %). The smaller one 47 m, 30 %
slopes, a 25 m rock band north-east, one ramp from the north (8.4 %).
Conifers on the big height, mixed wood on the smaller one, 12 m apart
(39 700 trees; 8 m gave 104 000), not on the rock bands facing the valley
nor around the observation points; gun positions keep 35 m clearings.

**Observation points** (`supply_?_obs_n`, `supply_?_obs_s`, also
`height_?_obs_*` for `map-sight`) stand on the lip of the rock bands:
from 25 m behind the lip the convex shoulder hides the valley (nothing 20
m or more below in sight), so they are markers, not levelled supply
points (a supply point's levelled pad of about 20 m pushes the lip in
front of the eye). From the lip they see 10–11 ha 20 m or more below
(the marsh, the own trench line and bank road; the river and the enemy
bank lie beyond the 250–310 m of sight: forward observers belong in the
trenches) [provisional]. No gun position sees the other side or is seen
from an enemy point.

**Settlements and ground**: a camp of 400 × 320 m on the main road at the
west edge (two halls, two barracks, trucks, dumps, tents), a smaller camp
on the smaller height, a hamlet of six houses at the north bridge's west
head, a village with a church south-west of the south bridge, three
farms in the valley, grain at the south edge and beside the village, a
green and a ploughed field. Generation: 2 001 × 2 001 samples, 39 700
trees, 66 buildings, 28 bridge pieces, 170 field works, 974 craters.

`just map-reach battery_heights`: 91.4 % of the land open to vehicles
and infantry, 6.0 % to infantry only (woods), 2.4 % to nobody (rock
bands); every start, supply point, gun position and observation point in
the main part for both (the observation points also for vehicles over
the plateaus). Test `battery_heights_is_point_symmetric`, the map in the
generated-twice test. Pictures: `just battery-heights-shots <prefix>`
(top, oblique, both bridges, marsh, height, gun position, camp, village,
smaller height; top and oblique beside the template). `just stuck-audit
--map battery_heights`: 120 group orders, 384 units, 381 arrived, 2 still
on the way, one squad gave up at the north bridge beside another unit.
AI and frame rate: [AI.md](AI.md#the-battery-heights-prompt-131),
[PERFORMANCE.md](PERFORMANCE.md#battery-heights-prompt-131).

#### `meander_valley` ("Mäandertal", prompt 132)

An own design after the template `docs/.vorlagen/maeandertal/` (its second
version, made by the user for the winding roads up the mountains; an
invented picture), 4 km × 4 km, point-symmetric about (1, 1); written by
a design script that keeps the north-west side and emits every element
with its image (field works only in the north half). Team 0 north-west
(starts (−1 750, −1 050) west of the big mesa and (−950, −1 700) between
the mesas at the north edge), team 1 south-east at the images.

**River**: Catmull-Rom through the control points of the prompt (rounded
loops, about 25 m apart), 100 m wide, straight for 80–160 m at every
bridge; the north-east half is the image of the south-west half. Seven
bridges of long stone arches over the whole width (`stone_long`; the
steel truss bridges of the template are not a model of the game [open]):
the middle bridge (1, 1) west–east, (−1 150, 300) west–east, (−400, 385)
north–south from the manor to the south bank, (−1 680, 1 450) west–east,
and the images. Fords at (−850, 760) and its image (open to every unit,
slow; instead of the template's footbridge). Peninsulas: the loop round
the manor (−350, 150) belongs to the north-west (its neck to the north,
crossed by a trench), the loop round (−850, 420) to the south-east
(`peninsula_s_loop`), and so on in turn.

**Mesas** (`[[mesa]]` with rock walls, without `slope_grade`): big
(−800, −1 150) 1 120 × 460 m, 60 m; broad (−1 450, −500) 860 × 600 m,
50 m; high (−1 300, −1 620) 540 × 370 m, 55 m (70 m in the prompt: a
winding ramp of 70 m cut through the whole mesa); rim (−420, −1 790)
700 × 300 m, 80 m; fore (150, −1 700) 500 × 400 m, 45 m; outlines
irregular (a wavy ellipse), the images on the other side. Three rock
massifs without ramps (95, 70 and 85 m) in the north-west corner, at the
west and the north edge, and their images, give the mountain frame of the
template. Conifers in a band 6–150 m round the foot of every mesa and
massif (39 700 trees), none on the tops.

**Winding ramps** are `ramp_paths_m` (prompt 129) cut into the rock: an
entry from the valley, two or four legs along the edge stacked inwards
44 m apart (centred on the entry direction, so both ends of a leg stay as
deep in the rock as its middle), an exit onto the top; the corners rounded
(three passes of Chaikin: right-angled hairpins left no room, their cells
were too steep), the legs lengthened until the rounded path climbs at
10.5 %; bed 20 m wide. An odd number of legs ends far along the edge where
the curved outline runs away, so every ramp has two or four. Every mesa
has two or three ramps on different sides (one towards the own rear, one
towards the valley), a track over the top from ramp to ramp past the gun
ring, tracks from every foot to the nearest road. The rules of the path
grid (a cell is passable up to 60 % in both components; uphill speed falls
by the grade) keep the ramps open with a wide margin: 10.5 % along, the
bed level across. Not built: saddles between neighbouring mesas at half
height (every mesa has two ramps instead) [open].

Test `meander_valley_every_ramp_alone`: for every mesa of the north-west
and every ramp alone (the other ramps of that mesa closed) the large path
class (the heaviest tank, a tractor with a towed gun) gets from the gun
ring on the top to the first start; every ramp under 12 %. Test
`meander_valley_tanks_drive_over_every_mesa`: in the simulation a King
Tiger drives from the foot of each mesa's first ramp onto the top and down
its second ramp:

| Mesa | up | over the top and down |
|---|---|---|
| big | 118 s | 164 s |
| broad | 99 s | 135 s |
| high | 109 s | 138 s |
| rim | 157 s | 189 s |
| fore | 89 s | 80 s |

**Positions**: a gun ring (`[[works]] battery`, 35 m flat) on every top
back from the edge and a bunker 18 m behind the valley edge (`height_?_*`
markers on the lip, found in the generated heights). Ranges (test
`meander_valley_ranges`):

| From | Weapon (game range) | Reaches |
|---|---|---|
| gun rings of the front mesas (big, broad) | light field howitzer, 105 mm M2A1 (1 409 m) | the middle bridge (1 362 / 1 377 m); the south-east loop (−850, 420) from the broad mesa (961 m) |
| any gun ring | any gun (Hummel 1 666 m) | no enemy gun ring (2 400 m and more) and no enemy start |

**Sight** (`just map-sight meander_valley`): the valley edges of the big,
broad and fore mesas see 4–7 ha 20 m or more below (the valley up to the
river's nearest loop); those of the high and rim mesas look into the
conifers of the ravines and onto the north edge (under 1.2 ha). The
middle bridge and the manor see 12–13 ha around them, nothing far.

**Valley**: a manor with a chapel on the peninsula (the town hall stands
for the manor house: no manor model [open]), barns, a riverside village
with a timber jetty, a church village at the west bridge, a hamlet at the
foot of the big mesa, three farms, two patchworks of grain, green and
ploughed plots; a valley road along the feet from corner to corner over
the bridge heads, a road from the north-west corner through the ravines
to the middle bridge and on to the south-east corner; short zigzag
trenches with wire at the bridge heads, the manor's neck and before the
riverside village.

`just map-reach meander_valley`: 85.8 % of the land open to vehicles and
infantry, 5.9 % to infantry only (woods), 8.2 % to nobody (rock walls,
massifs); every start, supply point, gun ring and lip in the main part.
Test `meander_valley_is_point_symmetric`, the map in the generated-twice
test. Pictures: `just meander-valley-shots <prefix>` (top, oblique, two
serpentines, middle bridge, manor, loops, a mesa top; top, oblique and a
serpentine beside the template). `just stuck-audit --map meander_valley`: 115 group
orders, 368 units, all arrived. AI and frame rate:
[AI.md](AI.md#the-meander-valley-prompt-132),
[PERFORMANCE.md](PERFORMANCE.md#meander-valley-prompt-132).

#### `desert_plateau` ("Wüstenplateau", prompt 133)

An own design after the template `docs/.vorlagen/wuestenplateau/` (an
invented picture; its labels P1–P4, legend and title box are not used),
4 km × 4 km, desert, point-symmetric about (1, 1), written by a design
script like `battery_heights`. Team 0 west (starts (−1 600, −1 250) in the
north strip and (−1 580, 1 250) in the middle strip), team 1 east at the
images; a camp of tents and trucks beside every start.

**Wadis** (new table `[[wadi]]`, above): the north wadi from its spring at
(807, −1 330) over the bridges (297, −788), (−599, −278) (on a path cell
centre line: −597 lay exactly between two, and the north bridge and its
image were rounded to different lines) and (−1 491, 105) to the west edge,
50 m wide, 3.5 m deep, rounded (Catmull-Rom), straight west–east for
100 m at every bridge; fords at (−214, −597) and (−1 043, −86); the south
wadi is its image. The bridges are long stone arches over the bed
(`stone_long`, deck 2.5 m above the rims). The strips are not closed: east
of the north wadi's spring (and west of the south wadi's) vehicles drive
round, as in the template. Test
`desert_plateau_wadis_stop_vehicles_but_not_infantry`: with the six
bridges closed the fords alone carry vehicles from the first start to
every other; with bridges and fords closed infantry still reaches every
start (it crosses the beds); along the rims, away from bridges, fords and
the ends, the rim cells are closed to vehicles (boulder rows).

**Plateaus** (`[[mesa]]` with rock bands, winding ramps as on
`meander_valley`: two legs, rounded hairpins, 10.5 %, 20 m bed): the keep
(−1 394, −500) 860 × 540 m, 45 m; the farm (−660, −840) 740 × 380 m, 35 m
(moved and narrowed from the prompt's (−612, −804), 800 × 410 m, which lay
88 m from the north wadi); the citadel (−214, −1 362) 770 × 480 m, 50 m;
the ruin (−1 150, 900) 700 × 450 m, 40 m; their images; the middle plateau
(1, 1) 900 × 400 m turned 25° along the wadis, 35 m, its own image (an
outline of even harmonics), four ramps (west, north and their images).
Every plateau has ramps on two sides and a track over its top; ruins and
forts are desert houses with broken walls (`[[village]]`), a stone tower on
the citadel. Test `desert_plateau_every_ramp_alone` (every ramp alone
carries the large path class onto its plateau, under 12 %) and
`desert_plateau_tanks_drive_over_every_plateau` (a King Tiger drives up
one ramp and down another):

| Plateau | up | over the top and down |
|---|---|---|
| keep | 88 s | 189 s |
| farm | 68 s | 75 s |
| citadel | 99 s | 120 s |
| ruin | 77 s | 101 s |
| middle | 65 s | 159 s |

**Ranges** (test `desert_plateau_ranges`):

| From | Weapon (game range) | Reaches |
|---|---|---|
| the middle plateau | light field howitzer, 105 mm M2A1 (1 409 m) | both middle bridges (660 m) and both derricks (768 m) |
| any plateau of one side | any gun (Hummel 1 666 m) | no start of the other side (1 800 m and more) |

**Oases**: the west village (−1 190, 437) with a pond of 200 × 130 m
(shallow water), a ring of palms and eleven houses; a small oasis
(−947, −1 139) and a spring oasis at the south wadi's spring
(−807, 1 330), and the images. **Middle**: a depot with a stone tower for
the water tower and fuel dumps at (40, −390), a derrick (stand-in: the
headframe of prompt 202) at (520, −540), and the images. Mountains
(80–100 m, no ramps) along the north edge from x −1 250 to 300, a piece on
the west edge, a group in the south-west corner, and the images; camel-
thorn and boulders (`scatter`) in nine patches of the plain.

`just map-reach desert_plateau`: 92.5 % of the land open to vehicles and
infantry, 1.1 % to infantry only (the boulder rows), 6.2 % to nobody (rock
bands, mountains); every start, supply point and top in the main part.
Test `desert_plateau_is_point_symmetric`, the map in the generated-twice
test. `just stuck-audit --map desert_plateau`: 115 group orders, 368
units, all arrived. Pictures: `just desert-plateau-shots <prefix>`. AI
and frame rate: [AI.md](AI.md#the-desert-plateau-prompt-133),
[PERFORMANCE.md](PERFORMANCE.md#desert-plateau-prompt-133).

#### `iron_tower` ("Eisenturm", prompt 136)

A city map after the template `docs/.vorlagen/eisenturm/` (an AI picture
loosely after the area round the Paris tower; an invented city with a
neutral name, no place names), 3.6 km × 2.4 km, forest, clear, for 2
against 2 (also 1 against 1). The template's axis palace – bridge – tower
runs from north-west to south-east; bridges must run along the path grid,
so the map is turned by about 45°: the river flows from north to south
through the middle and the axis runs west–east on y = 1. The sketch was
written by a design script (offset curves of the river for the quays,
clipped street grids) and is edited like any other.

**Symmetry.** Point-symmetric about (1, 1) (`mirror = "point"`) for river,
quays, islands, bridges, streets, blocks, ruins, starts and markers. The
named exception are the two landmark areas (`[[unmirrored]]`, new, above):
the garden with the palace (x −1 172 … −135 along the quay road, y −402 …
404) and its image, the park with the tower and the quadrangle. Test
`iron_tower_is_point_symmetric` (heights, terrain, objects, markers, open
path cells and path costs within 2 % outside the landmarks).

**River.** 150 m wide in a flat S-curve through (200, −899), (124, −551),
(1, 1) and the images, widened to 300 m at the two islands (`widths_m`),
with quay walls (`quay`, new): the land keeps its height to the water, the
wall shows about 2.6 m, deep water to the wall; vehicles cross only on
bridges. A quay road (16 m) with a row of trees on the promenade on both
banks. The islands (340 × 110 m, lens-shaped, wooded, a cross path) lie
28 m towards their home bank: the north island (supply point at (96, −285))
nearer the east bank, the south island at the image. Each has two
footbridges (`infantry_only`, long stone arches 1.5 m above the quay,
three Czech hedgehogs beyond each end): the short one to its home bank, a
long one to the other bank. So the islands are springboards for infantry
only; with the five main bridges down infantry still crosses over them,
tanks do not (test `iron_tower_islands_are_for_infantry_only`).

**Bridges.** Five long stone bridges (`stone_long`, 8–10 arches over the
full width, deck 2.5 m above the quay, ramps 12 %) on y = −899, −551, 1,
553, 901: the outer pair at the prompt's places, the middle pair moved
from y = ±500 to the ring boulevard (±551), the middle bridge on the axis
with a paved square at each head and two pavilions of the palace
(`env_palace_pavilion`) beside each square, which watch it. The middle
bridge is not wider than the others (one 5.1 m deck like every stone
bridge). Every main bridge is seen from at least two blocks on each bank
(test `iron_tower_bridges_and_ranges`: houses north and south of the
approach in sight of a man at the end of the deck).

**Axis.** West: the palace (`[[palace]]`, three pieces a wing, the model's
115 m radius) round a paved terrace at (−1 030, 1), opening east; the
garden from x −955 to the quay: a lawn 160 m wide on the axis with two
walled pools (`[[lake]] kind = "basin"`, new: x −900 … −640 and −400 …
−232, 50 m wide, deep water), alleys with tree rows along the lawn, a
cross path at x −519 with the supply point between the pools and two
rondels, curved paths through dense bosquets (deciduous wood, 15 m).
East: the iron tower (`env_tower_iron`, Intact) at (521, 1) on a paved
square of 160 m, the supply point between its feet; a lawn with alleys
from the square to the quadrangle, a ring path of 180 m round the tower,
diagonal and curved paths, two ponds with a domed pavilion each
(`env_observatory`) at (300, ±220), bosquets; the quadrangle (`[[quad]]`,
148 × 188 m, red roofs, entrance towards the park) at (1 085, 1). Garden
and park are the open ground of the map: a long field of fire on the axis,
cover under the trees.

**City.** Boulevards (`[[avenue]]`, new: 30 m with a tree row on each
sidewalk): the ring 150 m round garden and park (its north side y = −551
runs over the bridge to the other bank, its south side y = 553 likewise),
its sides x = −1 190 / 1 192, the axis west and east of the landmarks,
the cross boulevard x = −500 north of the ring and its image; four star
squares (rondels of 46 m with a column monument, `env_column_monument`,
six roads each) at (−1 190, −551), (1 192, −551) and the images;
diagonals from the stars to the start parks, to the north edge (45°) and
to the north bridge (a grid along it in the north-east quarter); the bridge
square (−300, −700) with roads to the two northern bridges and a grid along
the river; axis-aligned grids west and east of the rings; streets of 12 m
and a frame street along the map edges. The blocks are found between the
roads (`[[city_quarter]]`, north half, min 4 000 m², 2 m sidewalk): 160
blocks of about 150–190 m with 4 800 city houses (six and five storeys),
gate houses, courts with trees, sheds and back houses; 5 % of the houses
damaged, 1.5 % ruins, and seven blocks per half in ruins or half ruins
(`wrecks`, new) at the bridgeheads, beside the axis and on the diagonals.
The garden-edge roads (y = −410 / 412) close the band of blocks between
ring and garden.

**Starts and supply points.** Team 0 west (player 0 (−1 550, −900),
player 2 (−1 550, 902)), team 1 east at the images (player 1 (1 552, 902),
player 3 (1 552, −900)); 1v1 player 0 against 1. Each start in a wooded
park of 420 × 410 m in its corner. Supply points (11): the middle bridge
(1, 1, on the deck), the islands, the garden (−519, 1) and the tower
square (521, 1) (landmark pair), the bridge squares (−300, −700) and image,
the four star squares (on the paving 29 m beside the column).

**Ways.** Test `iron_tower_two_ways_to_every_target`: from the first two
starts every supply point (tanks all but the islands) has a second way:
the first path's last 150 m and two cells beside it cost ten times as
much, and a second path still arrives using hardly any of them. Test
`iron_tower_ways_after_the_tower_falls`: with the tower's ruin and its
band laid in each of the eight directions every start still reaches every
supply point and the quadrangle. `just map-reach iron_tower`: 73.4 % of
the land open to vehicles and infantry, 4.1 % to infantry only (courts,
islands), 0.3 % to nobody (quay walls), 22.2 % under buildings and
objects; every start and supply point in the main part (the islands for
infantry). `just stuck-audit --map=iron_tower --no-ai`: 352 of 352 units
arrived.

**Sight** (`just map-sight iron_tower`, `--only=<point>` for one picture;
markers `view_palace`, `view_street_nw/se`): the tower square 12.6 ha (a
cross: the feet hide the diagonals), the palace terrace 12.7 ha (a half
disc to the east), the garden 19.1 ha, a star square 3.7–5.2 ha (a star
along its six roads), a side street 0.1–0.6 ha (a line along it). Sight is
250 m everywhere (the game's rule); streets narrow it, boulevards, river,
garden and park do not. The middle bridge's 14.5 ha are measured from the
river bed under the deck (the tool knows no decks). In streets 16 m wide
the 2 m offset of the 8 m vision grid against the symmetry decides whole
cells: the street views of the two halves see 0.6 and 0.1 ha [open: the
vision grid cannot be symmetric together with the path grid, prompt 123].

**Ranges** (game range = real range × 1/8; test
`iron_tower_bridges_and_ranges`):

| From | Reaches | Does not reach |
|---|---|---|
| a start (the park's middle) | the own bank's two nearest bridgeheads at 1 268–1 666 m: the near ones with light field howitzers (1 409–1 541 m), all with the Hummel (1 666 m) | the other side's starts (3.1 km and more): no divisional gun |
| the park's inner corner (−1 365, −775) and images | the own two nearest bridgeheads at 1 088–1 486 m: light field howitzers | the other side's starts |
| the garden (−519, 1) / the tower square | the middle bridge (520 m: heavy mortars from 725 m range, self-propelled guns, rocket launchers, howitzers), the other bank's bridgeheads of the ring bridges (about 925 m: from the 15 cm Lorraine, 1 075 m, on), the tower square / garden (1 040 m: the same) | the other side's starts (2.26 km) |

Pictures: `just iron-tower-shots <prefix>` (top and oblique beside the
template turned by 37°, middle bridge, palace, tower, star square, side
street, island, north bridge, ruins, quadrangle); the tower under fire:
`godot --path godot res://scenes/main.tscn -- --scenario=iron_tower_fight.toml
--tower-fight --out=<dir>` (a battery in the south-east park brings the
tower down towards the north-west, the band strikes the T-34 and the squad
standing there); a block shot at: `just block-fight <dir> iron_tower` (the
house nearest the marker `blocks`, south of the north-west start park).
AI and frame rate: [AI.md](AI.md#the-iron-tower-prompt-136),
[PERFORMANCE.md](PERFORMANCE.md#iron-tower-prompt-136).

#### `clock_tower` ("Uhrturm", prompt 138)

A city map after the template `docs/.vorlagen/uhrturm/` (an AI picture
reminding of a northern European capital, not true to any place; an
invented city with a neutral name, no place names), 3.6 km × 2.4 km,
forest, overcast, for 2 against 2 (also 1 against 1). The river already
runs along the axes, so the map is not turned; the slanted bridges at the
knees of the template lie on the straight reaches beside them. The sketch
was written by a design script (offset curves of the river for the quays,
ring blocks round the parks, turned grids clipped to quarters) and is
edited like any other.

**Symmetry.** Point-symmetric about (1, 1) (`mirror = "point"`) for river,
quays, bridges, streets, parks, blocks, ruins, starts and markers. The
named exception are three pairs of landmark areas (`[[unmirrored]]`), each
the image of the other: the council hall with the clock tower, the quay
park and the council garden (west, south of the axis by the middle reach)
against the big wheel park, two blocks and the station with its square
(east); the power station with chimney and coal yard (east, on the
north-east reach) against the church with its square (west, on the
south-west reach); the palace with its forecourt (west part of the palace
park) against a domed pavilion (`env_observatory`) in the east park. Test
`clock_tower_is_point_symmetric` (heights, terrain, objects, markers, open
path cells and path costs within 2 % outside the landmarks).

**River.** 170 m wide with quay walls (`quay`): from the west edge along
y ≈ 800 to (−500, 800), a knee of 400 m radius to the middle reach x = 1
(y −400 … 400) and its image to the north-east reach (y ≈ −800, to −758 at
the east edge). A promenade of 24 m with a tree row and a quay road of
16 m on both banks; the promenade is wider than at `iron_tower` so that
the bridge ramps (12 %) end before the quay roads (a narrower one was cut
by the embankments, which joined the blocks to the shore). Five long stone
bridges (`stone_long`, nine arches, deck 1.5 m above the quay): the
middle bridge on the axis y = 1, and north–south at x = 449 and 949 (on
the straight reach beside the knee and on the outer reach) with their
images at x = −447 and −947. The water is not narrowed.

**Two lands.** The west land is everything west of the middle reach and
north of the south-west reach, with the **north strip** (about 315 m deep)
north of the north-east reach to the east edge; the east land is its image
with the **south strip**. The bridges of the north-east reach lead from the
west's north strip into the east land close to the east's second start and
its power station, and vice versa in the south. Each strip is reached from
its own land without a bridge (test `clock_tower_strips_without_bridges`:
with every bridge down each start still reaches its strip's corner park,
tanks and infantry, and nobody crosses to the other land).

**West landmarks.** The palace (`[[city_palace]]`, front at (−1 150, −260)
facing east, 55 m forecourt) in the palace park: a round park of 740 m
(scattered trees, star paths from a rondel with the supply point at
(−820, −285), a ring path, two ponds) inside a ring boulevard of 392 m
radius. The council hall (`[[council_hall]]`, three pieces on the line
x = −312 from y = 222 to 28, facing the river) with the clock tower at its
north end (−318, 34), 15 m from the axis boulevard; before it a quay park
with trees down to the quay road, behind it the council garden (x −340 …
−596) with a rondel and the supply point (−530, 150); south of it a brick
block and a goods yard (two warehouses, a loading ramp, stores) where the
image of the station tracks ends. A large church (`env_church_large`)
with its square on the south-west reach (supply point (−1 028, 592)),
opposite the chimney.

**East landmarks.** The big wheel by the quay (200, −250) in a riverside
park with paths; the terminal station (`[[station]]`, head building at
(520, −200) facing south onto a square of 140 × 160 m with the supply point
(532, −148), four shed bays to the north) and its tracks: they leave the
shed northwards, turn east and run on two lines along y ≈ −500 … −455 to the
east edge, with level crossings at the boulevards and a rail yard (three
warehouses, a shed, stores) north of them. The power station
(`[[power_station]]` at (1 110, −634), chimney at the west end towards the
outer bridge, coal yard to the south, a pier into the river) with the
supply point (1 030, −590). Their images in the west are not landmarks but
ordinary blocks, the church and the goods yard (see above).

**City.** Ring boulevards (24 m, tree rows) round the palace park and the
east park, ring streets round the two round parks (−430, −850) and
(432, 852) (each 256 m of trees, a paved rondel with the supply point, a
ring path); round them ring blocks with curved fronts (`[[city_block]]`
with `curves = true`: outer bends on the far side, inner bends along the
ring; courts left empty, their convex insets are wrong for ring segments)
between radial streets and an outer ring street. Boulevards: the axis
y = 1 (30 m) from both edges over the middle bridge; from the north-west
start park to the palace ring; the north boulevard (26 m) from the
north-west start park along the north edge over the north strip to the
north-east corner park; the **great arc** of each land (26 m) from the
north boulevard past the round park to the axis at (−610, 1), on in the
image to the south bridges; in the east from the axis past the station to
the north-east bridges; from the east start park to the outer bridge;
the approaches of the north–south bridges (18 m). Four small roundabouts
(paved rings with a column monument) where the arc meets the north
boulevard and where three roads meet at the outer north-east bridge, and
their images. Side streets of 12 m in grids turned per quarter and in
radials from the knee; blocks found between them (`[[city_quarter]]`,
brick, `curves = true`, min 4 000 m², parks, landmarks, the rail corridor
and the rail yard cut out as holes). In all about 175 blocks of 100–190 m
with about 4 190 brick houses (five and four storeys), gate houses, courts with
trees, sheds and back houses; 5 % damaged, 1.5 % ruins, and eleven blocks a
side in ruins or half ruins in groups (knee quarter, west band, north
strip, the ring blocks of the round park and of the parks). The north
and south strips: one row of blocks between the quay road and the north
boulevard and one between it and the edge street, quay warehouses on the
promenade and four timber piers.

**Starts and supply points.** Team 0 west (player 0 (−1 550, −950) in the
north-west corner park, player 2 (−1 550, 250) in a park on the west edge),
team 1 east at the images (player 1 (1 552, 952), player 3 (1 552, −248));
1v1 player 0 against 1. The prompt's deviation from the template: the
north-east and south-west corners lie on the strips 300 m from the other
land's bank, so they are targets, not starts. Supply points (11): the
middle bridge (1, 1, on the deck), council garden and station square,
palace park and east park, the two round parks, power station and church
square, the corner parks north-east and south-west. `just map-reach
clock_tower`: 75.0 % of the land open to vehicles and infantry, 3.6 % to
infantry only (courts), 0.4 % to nobody (quay walls), 20.9 % under
buildings and objects; every start and supply point in the main part.

**Falling towers.** Test `clock_tower_ways_after_the_towers_fall`: with
the clock tower's or the chimney's ruin and band laid in each of the eight
directions every start still reaches every supply point (tanks and
infantry). Falling north the clock tower closes the axis boulevard 300 m
west of the middle bridge (the bridge is still reached over the quay
roads); falling west the chimney's band reaches the approach of the outer
north-east bridge (the bridge at x = 449 and the north boulevard remain).
Pictures: `godot --path godot res://scenes/main.tscn --
--scenario=clock_tower_fight.toml --tower-fight --tower-id=env_clock_tower
--out=<dir>` (a battery on the south strip brings the tower down onto the
axis boulevard; the band strikes the T-34 and the squad standing there)
and `--scenario=clock_tower_chimney_fight.toml
--tower-id=env_chimney_tall` (a battery on the quay road east of it); a
block shot at: `just block-fight <dir> clock_tower` (the brick house
nearest the marker `blocks` in the knee quarter; the tool now also takes
brick houses).

**Sight** (`just map-sight clock_tower`, `--only=<point>`; markers
`view_strip_n/s` on the promenade of the strips, `view_street_nw/se`):
the middle bridge 14.0 ha (measured from the river bed under the deck),
the council garden 12.7 ha, the station square 5.9 ha (a wedge between
the station and the blocks), the palace park rondel 18.6 ha (a disc to
the ring), the north strip's promenade 8.4 ha (the river and the far
promenade, not the blocks behind), a side street 0.1–0.6 ha (the 2 m
offset of the vision grid against the symmetry, as on `iron_tower`).
Every bridge end sees brick houses on both sides of the bridge (test
`clock_tower_bridges_and_ranges`, 7–27 per side).

**Ranges** (game range = real range × 1/8; test
`clock_tower_bridges_and_ranges`):

| From | Reaches | Does not reach |
|---|---|---|
| the north-west corner park (its inner corner (−1 349, −749)) / its image | the own middle bridgehead at 1 463 m: only the Hummel (1 666 m) | the other side's starts (3.2 km and more) |
| the west edge start (−1 550, 250) / its image | the own south bridges' heads at 757 and 1 194 m (light field howitzers from 1 099 m), the middle bridgehead at 1 478 m (from the 25-pounder, 1 532 m) | the other side's starts (3.1 km and more) |
| the north strip's promenade (640, −893) / its image | the other side's chimney at 477 m and station at 615 m (from the 75 mm pack howitzer, 1 099 m; heavy mortars from 725 m); the south strip: church 504 m, clock tower 919 m | – |

The start in the far corner reaches its own bridgeheads only with the
heaviest divisional self-propelled gun; the start on the edge reaches them
with every field howitzer. Neither reaches an enemy start.

Pictures: `just clock-tower-shots <prefix>` (top and oblique beside the
template, middle bridge, council hall and clock tower, big wheel, station,
palace, power station, church, a round park, the north strip, a side
street, ruins). AI and frame rate:
[AI.md](AI.md#the-clock-tower-prompt-138),
[PERFORMANCE.md](PERFORMANCE.md#clock-tower-prompt-138).

#### `taunus_fever` ("Taunusfieber", prompt 140)

A small spa town in wooded low mountains after the template
`docs/.vorlagen/taunusfieber/` (an AI picture of a spa town with a castle
ruin, not true to any place; an invented place, no place names in map,
markers or menus), 3.6 km × 2.4 km (the picture's aspect, its title box
and scale bar are ignored), forest with look `rock` (no snow at a relief
over 120 m, rock bands with strata), clear, for 2 against 2 (also 1 against
1). **Deliberately not symmetric**: the balance comes from what each side
holds (below), not from a mirror. 1944 instead of the picture's present:
a stone lookout tower instead of the radio mast, a branch line station
with goods shed and a sawmill instead of the sports ground and the halls,
squares instead of roundabouts. The sketch was written by a design script
(radial tables round the summits, serpentines as legs between angles with
hairpins 45 m apart across the slope) and is edited like any other.

**Relief** (heights over the market, 22 m above the map's base): the
north-west mountain 110 m (summit 132 m), the rock ridge 71 m, the castle
hill 47 m, the wooded ridges south-west and south-east 40–55 m, the meadow
valley 14 m below the market. The town lies in a saddle between the
mountain and the ridge in the north and the castle hill and the ridges in
the south (broad `[[hill]]` bumps); the three heights are terraced hills
(`[[mesa]] slope_grade = 0.36` / `0.33`: 0.36 × √2 stays under the 60 %
of the path grid on a slant, also with the ground noise).

- **Mountain** round (−600, −960): a base to 58 m (foot 425–540 m from the
  summit) and the summit tier to 126 m (foot 225–262 m, a summit plateau
  of about 80 m radius with the lookout tower); rock bands in the top
  30 / 34 m of both slopes on the south flank (`cliffs_m`, two steps),
  faded out over 50 m at their ends (`cliff_blend_m`). The **serpentine**
  from the square at the foot (−950, −600): three legs with two hairpins on
  the west flank of the base (638 m, 9.1 %), along the wide west terrace,
  three legs with two hairpins over the north-west flank of the tier
  (549 m, 12.4 %): four hairpins, a 20 m bed with a paved road. The
  **east road** from the summit down: four legs on the tier's east flank
  (579 m, 11.7 %), three on the base (610 m, 9.5 %), to the north street at
  (−118, −785). Grade and width from the rules: under 60 % everything is
  passable; uphill a vehicle loses 2 % speed per 1 % grade (`data/terrain.toml`
  `[slope]`), so 9–12 % keep about 75–80 %; a 20 m bed lets a tank turn in
  the rounded hairpins on the 4 m path grid (prompt 132).
- **Castle hill** round (−321, −36), foot about 490 × 460 m, 48 m: rock
  walls in the top 30 m on the south and west, a steep wooded slope north
  and east, boulder rows on the open slopes (`stop_vehicles`); the plateau
  (about 210 × 165 m) carries the ruin (`[[castle_ruin]]`: five bastions,
  the gate on the east wall, keep, great hall, an old breach always in the
  north wall, `breach_edges`). The **drive** from the old town: two legs
  with one hairpin up the east flank (454 m, 10.6 %), over the plateau
  into the gate; the **path** for infantry: log steps up the north slope to
  the breach. A ring road round the foot.
- **Rock ridge** from (480, −350) to (800, −700): a 50 m ridge with a rock
  wall north-west (`cliff_m = 32`), its top falling to the wooded
  south-east side, a shoulder lobe in the east (supply point (850, −560))
  reached by a track from the east (559 m, 8.9 %); the summit tier to 74 m
  over its foot (93 m, 71 m over the market) with boulder rows
  and a rock band north-west, only for infantry (log steps from the
  shoulder); three wall pieces and a keep stump (`env_ruin_wall`,
  `env_ruin_keep` `Damaged`) on top.

**Town.** The old town of closed half-timbered rows (`[[town]] terrace`,
about 260 houses) along lanes round the market (fountain basin, church,
town hall) between the castle's foot and the cross square (520, 310) where
the main road (south edge → cross square → east edge) and the north street
(north edge → spa quarter → market → cross square → south edge) meet. The
spa house (`env_spa_house`, door to the north street) in its park (old
trees, paths, a pond, a rondel with a column). The branch line station
(`env_station`, goods shed, two tracks) south of the main road, its line
south-east to the edge; a sawmill (barn, sheds, log yard) by the road to
the south-east camp. Four villa quarters (`[[villas]]`, 484 houses with
gardens): north between the mountain and the ridge on curved slope
streets, east, south, and the street village in the south-west. Heights
road from the west edge past the foot of the mountain into the old town,
a valley road, forest roads and tracks from every camp, a forest road from
the north-east camp along the ridge into the old town.

**Meadow valley** (x −1 200 … −400): four patchworks of grain, green and
ploughed fields, three orchards (`kind = "orchard"`), field hedges, two
farms; a 5 m brook (`shallow`) from north to south with hedges on both
banks that stop vehicles, open at two timber road bridges (valley road
y = 301, street village y = 885) and a ford on a farm track (y = 49);
infantry crosses everywhere. The valley lies under the west wall of the
castle.

**Woods** dense mixed (conifers on the north slopes) everywhere else:
6.5 m spacing on the mountain, the castle hill and the ridge (dense stands
that no tank breaks through, so vehicles keep to the serpentine and the
drives), 8 m in the edge woods (heavy tanks push through there); no trees
on ground steeper than 75 % (`max_grade`: the rock bands show their rock),
the castle's south and west slopes only scattered trees, clearings on the
summit, the castle plateau and the ridge's shoulder; four camps on forest
clearings with barracks.

**Starts and supply points.** Team 0 west (−1 540, −800) and
(−1 520, 790), team 1 east (1 560, −850) and (1 530, 780); 1v1 uses
players 0 and 1. Nine supply points: castle court (−305, −40), market,
foot of the mountain (−950, −600; moved 70 m from the prompt's point so
that its flat place does not cut into the mountain's slope), summit,
ridge shoulder, station (690, 215), south quarter (100, 540), the farm in
the valley (−790, 410), east quarter (1 250, −100).

**What each side has.** West: the mountain with its serpentine (the
highest gun position: from the summit a light howitzer reaches castle and
market) and the shorter way to the castle (a Panzer IV from the first west
camp to the gate in 247 s, from the first east camp in 274 s, 11 % apart;
test `taunus_fever_drive_test`), but the open valley at its door and few
houses. East: the old town and most quarters (cover up to the castle
hill), the station and the main road, the ridge as an observation point;
the castle only uphill through the gate.

**Drive test** (`taunus_fever_drive_test`): a Jagdtiger (71.7 t, the
heaviest tank) from the foot of the serpentine to the summit in 165 s,
down the east road in 118 s, through the gate into the castle court in
179 s; a Sd.Kfz. 251 towing a 10.5 cm leFH 18 the same in 149 / 105 /
169 s, the gun behind it in the court. `map-reach`: every start and supply
point is open to vehicles (74.8 % of the land, 20.2 % infantry only:
woods, brook hedges, boulder rows), the ridge's summit only to infantry,
rock bands and ramp cut walls to nobody; test
`taunus_fever_has_its_buildings_and_ways`.

**Sight** (`just map-sight taunus_fever`, eye 2 m; the game's sight is
250 m plus up to 25 % downhill): the woods keep most views short. The
castle's west bastion (`height_castle_sw`) looks down over the bare rock
wall into the valley (11.5 ha, 10 ha of it 20 m or more below: test
`taunus_fever_ranges_and_sight`); the other bastions see the plateau and
the wooded slopes only; the summit and the shoulder see their clearings
and the rock bands below (0.6–2 ha); the market 1.9 ha of lanes; the
valley (`view_valley`) 16 ha of meadow and both crossings. Market and
valley lie beyond the game's sight from the castle (480 m, 300 m); the
heights are gun positions, not look-outs. Pictures:
`build/taunus_fever/sight_sheet.png`.

**Ranges** (indirect fire 1/8, sight and direct fire 1/4; distances in m;
lh+ = also the 7.5 cm pack howitzer (1 099 m), lh = the light field
howitzers from the 105 mm M2A1 (1 409 m), fh = leFH 18 / 25-pdr
(1 532–1 541 m), hum = Hummel (1 666 m), ML-20 = only the 152 mm ML-20
(2 154 m), – = none):

| from \ to | castle | market | spa park | foot | station | south quarter | start 0 (W) | start 2 (W) | start 1 (E) | start 3 (E) |
|---|---|---|---|---|---|---|---|---|---|---|
| summit | 963 lh+ | 1 308 lh | 850 lh+ | 501 | 1 741 ML-20 | 1 652 hum | 953 | 1 972 | 2 163 – | 2 746 – |
| ridge shoulder | 1 264 lh | 959 lh+ | 800 lh+ | 1 800 ML-20 | 792 | 1 330 lh | 2 400 – | 2 725 – | 770 | 1 503 |
| castle court | – | 487 | 526 | 856 | 1 024 lh+ | 707 | 1 451 fh | 1 471 fh | 2 033 ML-20 | 2 007 ML-20 |
| foot | 856 lh+ | 1 318 lh | 1 028 lh+ | – | 1 832 ML-20 | 1 551 hum | 621 | 1 500 | 2 525 – | 2 838 – |
| start 0 (W) | 1 451 fh | 1 927 ML-20 | 1 645 hum | 621 | 2 449 – | 2 118 ML-20 | – | 1 588 | 3 100 – | 3 451 – |
| start 2 (W) | 1 471 fh | 1 812 ML-20 | 1 989 ML-20 | 1 500 | 2 281 – | 1 639 hum | 1 588 | – | 3 489 – | 3 048 – |
| start 1 (E) | 2 033 ML-20 | 1 698 ML-20 | 1 561 hum | 2 525 – | 1 379 lh | 2 017 ML-20 | 3 100 – | 3 489 – | – | 1 632 |
| start 3 (E) | 2 007 ML-20 | 1 524 fh | 1 896 ML-20 | 2 838 – | 1 012 lh+ | 1 448 fh | 3 451 – | 3 048 – | 1 632 | – |

As the prompt asks: from the summit a light howitzer reaches castle and
market, no gun the east's camps; from the ridge shoulder market and spa
park, no gun the west's camps (test `taunus_fever_ranges_and_sight`). The
castle reaches the whole town with mortars and light guns, the camps only
with the heavy guns.

**Destruction** (`taunus_fever_shelling`): rockets on an intact piece of
the castle's south wall make a fresh breach through which a squad walks
into the court (before it went round to an old breach); one half-timbered
house set on fire by the market burns down and 22 more objects catch.
Path search on a copy with 274 houses of the old town and the castle in
ruins: docs/PERFORMANCE.md.

#### `alpine_city` ("Alpenstadt", prompt 142)

A town in an alpine valley after the template `docs/.vorlagen/alpenstadt/`
(an AI picture, not true to any place; an invented town, no place names in
map, markers or menus), 4.0 km × 2.664 km (the picture's aspect at the
largest width; its title box and scale bar are ignored), forest without a
look, clear, for **six players, 3 against 3** (also 2 against 2 and 1
against 1). **Deliberately not symmetric**: the balance comes from what
each side holds (below). 1944 instead of the picture's present: a goods
yard with warehouses instead of the stadium, the mountain road and the
railway on arch viaducts instead of the motorway, the 1930s control
building of prompt 141. The sketch was written by a design script (the
river as straights and arcs, quay roads and quarters as offsets of it,
serpentines along the contour lines of the fortress hill, a tree line from
the mountains' heights) and is edited like any other.

**Relief** (over the valley floor and the cathedral square at about 20 m;
a broad lift keeps everything above 0 m): the valley floor nearly flat;
the fortress hill 80 m; the **north-west mountains** in an L along the
north and west edges up to about 280 m (summits 300 m over the map's
base): a 40 m rock wall at the foot (a `[[mesa]]` without slope: scree and
a 180 % cliff, closed to everybody), above it broad domes (`[[hill]]`) and
rock summits (`kind = "peak"`), conifers up to a tree line at about 205 m,
rock and snow above (no look: the mountain look of prompt 060 puts snow
above 80 % of the relief, here 242 m, so only the north-west summits are
white); the **south mountains** west and east of a pass, about 200 m over
the valley at the edge, the same build with a 35 m wall, wooded, below the
snow line; wooded foothills of 20–40 m round the two south camps, at the
east edge (the branch line climbs onto them) and below the north-west
mountains. The relief of 293 m needed the sketch generator's limit raised
from 250 to 300 m (5 mm height steps); every other sketch map is
unchanged.

**River.** 100 m wide, fast, nowhere to be waded (deep water to the quay
walls in the town, a deep channel between shallow margins outside): from
the west edge (−2 040, 150) east to the airfield bridge, then slanting
north-east through the middle to the bend at (720, −940) and east along
the north edge out at (2 040, −680). The corners are arcs of 90 m; at each
bridge the river runs straight for about 130 m across the bridge's axis
(the slanting middle reach therefore steps). Three `[[river]]` pieces: the
town reach (x −1 470 … 1 480) with `quay = true`, the west and east reaches
with banks, sand, willows and birch floodplain wood; rapids (stones,
foam) on six reaches. **Seven long stone bridges** (`stone_long`, prompt
115: chains of six high arches over the whole water, not narrowed): the
west bridge (−1 600, 250) and the airfield bridge (−700, 300) north–south,
the middle, cathedral and fortress bridges (−230, 61), (80, −219),
(340, −559) west–east, the bend bridge (721, −940) and the station bridge
(1 229, −812) north–south. In the town the deck lies 0.5 m over the quay
(6 m over the banks at the west bridge); the **quay roads** (14 m, a row
of trees on the promenade) run 76 m from the river's middle, 19 m behind
the wall, beyond the bridges' low ramps: at 62 m the ramps cut the quay
road at every bridge head, and the blocks next to the gaps were lost
(an area that touches water through such a gap is no block). Two land
masses: the **north-west land** (north and west of the river, with the
north strip along the north edge to the east edge) and the **south-east
land**.

**Fortress hill** round the plateau (−190, −1 010) (280 × 160 m, rounded
corners), 80 m: a terraced hill (`[[mesa]] slope_grade = 0.36`, the slope
222 m wide) whose whole height is a rock wall in the sector from
east-north-east clockwise to south-south-west (`cliffs_m`, `cliff_m = 80`:
the ground in front of the wall stays flat, so the wall stands 44 m out
from the plateau and the barracks stand at its foot), open slopes with
mixed wood and boulder rows (`stop_vehicles`) west and north. On the
plateau the intact fortress (`[[castle_ruin]] intact`: five round towers,
the gate in the west wall, the hall north, the chapel with its tower
south, a tower as keep). The **serpentine** for all vehicles from the
valley road (foot (−549, −901)) up the west side: four legs along the
contour lines with three rounded hairpins 45 m apart, a 20 m bed, 722 m at
11.1 %; the **north drive** down to the north edge (foot (−70, −1 294)):
three legs, 685 m at 11.7 %, on to the north strip; both end on the
plateau's west side before the gate. Infantry climbs **log steps**
(`env_climb_steps`) up the open south-west slope from the south (the
boulder rows stop vehicles). A first layout ran the last leg of the
serpentine and of the north drive into the same corner of the plateau:
their cut walls closed both, and tanks went round over the north drive
(found by the drive test).

**Town.** The **old town** between the middle reach and the station
(about 800 × 800 m): a grid of 11 m lanes (`[[city_quarter]]`, the alpine
family of prompt 141, four and five storeys), three 20 m main streets from
the middle bridges, the **cathedral square** (220 × 133 m, paved) with the
cathedral (`[[cathedral]]`) facing east onto it and a column monument;
every block round the square has arcades on all fronts (a quarter of its
own with `arcades = true`); a monastery court (`[[quad]]`) with its garden
north of the main street to the station. The **bend quarter** round a park
at (805, −650) with a ring road and radial streets. The **station**
(`[[rail_yard]]`): ten tracks from (800, 420) to (1 350, −580), three island
platforms with canopies, the station building on the town side at about
(1 120, −185) with its forecourt, the engine shed and the signal box at the
north end, a goods shed, three goods sidings and warehouses at the south
end; the station street runs along the yard, two streets cross it at grade
(the south road near the goods end, the main street to the east camp north
of the platforms). The **west quarter** on the north bank: blocks between
the quay road and a street 195 m inland from the middle bridge to the bend
bridge, villas round the **west park** (−370, −540), the barracks (`[[quad]]`)
at the foot of the fortress's south wall. The **south-west quarter**: small
blocks between the quay road and the south road, houses with gardens south
of it; the **south quarter** round the south park (470, 630): blocks on the
south road, villas; houses between the airfield and the river; the **north-
east settlement** with fields on the north strip; a **trade quarter** of
halls, warehouses and workshops east of the station. About 1 480 city
houses in 85 blocks, 330 villas.

**Airfield** (`[[airfield]]`): the runway (−1 550, −230) – (−500, −230),
50 m, the apron (−860, −165) with two hangars, the control building,
barracks and a fuel dump south of it, a fence 150 m off the runway; the
largest open ground of the map (about 1.3 × 0.35 km).

**Railway and roads.** The main line leaves the yard south and crosses the
mountain road's valley on a **viaduct** (`[[rail]] viaduct_m`, spans of
10–16 m, dams at the ends) with the road passing under (marker
`passage_mountain_road`), then climbs the pass to the south edge at
(−20, 1 345). The **branch** runs east on the ground to (1 340, 495) and on
arches (10–25 m) over a brook valley up onto the foothills at the east edge;
the road from the south-east camp passes under it (`passage_south_east`).
Where the track needs less than 8.5 m the line runs on a dam of its own
(1:2 slopes, closed to vehicles on a slant): roads cross only under the
arches. Roads: the **valley road** on the north bank from the west edge past
the airfield and through the west quarter to the quay, and on the north
strip from the bend bridge to the east edge; the **south road** from the
west edge through the south-west quarter and the old town past the goods
yard to the east edge; roads over every bridge, the **mountain road** from
the square at (670, 520) south through its valley to the south edge, the
north edge road from the north drive to the north-east camp, forest roads
to the camps.

**Starts and supply points.** Team 0 west: player 0 west (−1 780, −110),
2 south-west (−1 480, 720), 4 north-west (−1 270, −940); team 1 east: 1
east (1 750, −190), 3 south-east (1 550, 720), 5 north-east (1 520,
−1 120). 1v1 is west against east, 2v2 adds south-west and south-east, 3v3
the north-west and north-east camps. **Each team stands on both banks**:
the west holds two camps in the north-west land and one (south-west) in
the south-east land, the east two in the south-east land and one
(north-east) on the north strip; the river separates allies, the west and
north-east bridges are supply routes in an own hinterland, the three
middle bridges are contested. Nine supply points: the fortress court
(−190, −1 010), the west park, the airfield (−860, −30; 30 m from the
prompt's point, the barracks stand there), the middle bridge (on its deck,
as on `clock_tower`), the cathedral square (470, 30), the bend park, the
station (1 290, −300, east of the yard), the south-west quarter and the
south park. With all seven bridges blown each start keeps three (north-west
land) or five (south-east land) supply points, by tank and on foot (test
`alpine_city_without_bridges`).

**What each side has.** West: the airfield (open, fast, no cover), the
shorter way to the fortress over the serpentine, fewer houses; east: the
old town, the cathedral and the station (cover, short ways), but the
fortress above it and the river behind the old town; the north drive
gives the north-east camp its own way up. **Drive times** of a Panzer IV
from the nearest camp of each side (test `alpine_city_drive_test`):

| target | west (camp) | east (camp) |
|---|---|---|
| fortress court | 307 s (north-west, serpentine) | 448 s (north-east, north drive) |
| middle bridge | 157 s (west) | 207 s (east) |
| cathedral square | 224 s (west) | 146 s (east) |
| sum | 688 s | 801 s (16 % more) |

Per target the sides differ as the prompt wants them (the west's shorter
way to the fortress, the east's old town); over the three targets they
stay within the 20 % of the prompt (the sums, as in prompt 088). The
heaviest tank (Jagdtiger) drives up the serpentine into the court in
163 s and down the north drive in 132 s, a Sd.Kfz. 251 towing a leFH 18 in
161 / 128 s with the gun behind it; under the viaducts in 37 and 184 s.
`map-reach`: every start reaches every supply point and every other start
by tank (72.7 % of the land open to vehicles, 12.7 % to infantry only:
woods, boulder rows, the steps; mountains and rock walls closed), test
`alpine_city_has_its_buildings_and_ways`.

**Sight** (`just map-sight alpine_city`, eye 2 m; the game's sight is
250 m plus up to 25 % downhill): the fortress's rim sees 1.6–2 ha (the
valley lies beyond the game's sight below the rock wall; the fortress is a
gun position, not a look-out); the cathedral square 7.5 ha, the middle
bridge 8.7 ha along the river, the airfield 10 ha, the station 13.5 ha of
yard. Pictures: `build/alpine_city/sight_sheet.png`.

**Ranges** (indirect fire 1/8; distances in m; lh+ = also the 7.5 cm pack
howitzer (1 099 m), lh = the light field howitzers from the 105 mm M2A1
(1 409 m), fh = leFH 18 (1 532 m), hum = Hummel (1 666 m), ML-20 = only the
152 mm ML-20 (2 154 m), – = none):

| from \ to | fortress | middle br. | cathedral br. | fortress br. | cathedral sq. | station | airfield | nearest enemy camp |
|---|---|---|---|---|---|---|---|---|
| fortress | – | 1 072 lh+ | 836 lh+ | 696 lh+ | 1 232 lh | 1 641 hum | 1 187 lh | 1 714 ML-20 (start 5 NE) |
| airfield | 1 187 lh | 637 lh+ | 959 lh+ | 1 311 lh | 1 331 lh | 2 167 – | – | 2 524 – (start 3 SE) |
| station | 1 641 hum | 1 562 hum | 1 213 lh | 985 lh+ | 884 lh+ | – | 2 167 – | 2 639 – (start 4 NW) |
| cathedral sq. | 1 232 lh | 701 lh+ | 463 lh+ | 603 lh+ | – | 884 lh+ | 1 331 lh | 1 992 ML-20 (start 4 NW) |
| start 0 (W) | 1 827 ML-20 | 1 559 hum | 1 863 ML-20 | 2 167 – | 2 254 – | 3 076 – | 923 lh+ | 3 432 – (start 3 SE) |
| start 1 (E) | 2 106 ML-20 | 1 996 ML-20 | 1 670 ML-20 | 1 457 fh | 1 299 lh | 473 lh+ | 2 615 – | 3 112 – (start 4 NW) |
| start 2 (SW) | 2 158 – | 1 413 fh | 1 821 ML-20 | 2 224 – | 2 068 ML-20 | 2 952 – | 973 lh+ | 3 030 – (start 3 SE) |
| start 3 (SE) | 2 454 – | 1 898 ML-20 | 1 744 ML-20 | 1 761 ML-20 | 1 282 lh | 1 053 lh+ | 2 524 – | 3 030 – (start 2 SW) |
| start 4 (NW) | 1 082 lh+ | 1 443 fh | 1 530 fh | 1 654 hum | 1 992 ML-20 | 2 639 – | 998 lh+ | 2 796 – (start 5 NE) |
| start 5 (NE) | 1 714 ML-20 | 2 111 ML-20 | 1 699 ML-20 | 1 307 lh | 1 557 hum | 852 lh+ | 2 618 – | 2 796 – (start 4 NW) |

As the prompt asks: from the fortress a light howitzer reaches the three
middle bridges and the cathedral square, no divisional gun a camp of the
east (the nearest, north-east, is 1 714 m away: only the corps' ML-20);
test `alpine_city_ranges`.

**Destruction** (`alpine_city_shelling`): rockets bring down the arch over
the mountain road: its box closes to vehicles, infantry climbs through,
and a tank drives on under the next arch (42 s); a tower of the cathedral
falls and the square stays open from the main street; an alpine house set
on fire burns down and 28 more objects catch. Path search on a copy with
469 objects in ruins (the old town round the square, the cathedral, the
viaduct): docs/PERFORMANCE.md.

#### `red_canyon` ("Roter Canyon", prompt 146)

A red rock upland cut by a deep canyon after the template
`docs/.vorlagen/canyon/` (an AI picture of an invented canyon landscape;
its title box and scale bar are ignored, its name does not appear),
**6.0 km × 4.0 km** (the picture's aspect; prompt 143's limit), desert
with the look `canyon` (red rock walls with ochre strata, turquoise water),
clear, for **twelve players, 6 against 6** west against east (also every
smaller even match). **Not symmetric**; both sides hold the same inventory
(below) and the balance is measured. The sketch was written by a design
script (the canyon's center lines with fillets of 450 m, terraces and
descents placed with the canyon's profile and its noise, the ledges of the
tables along their walls, tracks routed round the tables) and is edited
like any other.

**Four levels** (heights over the map's base; the river lies about 3 m
below the floor):

| Level | Height | What | Who gets there |
|---|---|---|---|
| floor | 20 m (north and the arms), 6.5–4 m below the waterfall | the wild river (50 m, deep with shallow margins), gravel and sand banks, rapids at the narrows and below the falls | down the descents; the river only at three fords |
| terrace | 74 m (66 m in the south), half way up | benches of 70–120 m (their width varies along the canyon) on eight stretches, never on both sides at once | down from the plain over ledges |
| plain | 128 m | the hollows between the tables: the pistes, the mine, the works, the bridgeheads | connected everywhere |
| table | 166 m (camps), 168 m (ruins), 162 m (summit) | twelve camp tables, four ruin tables, the summit of the island mountain; seventeen rock massifs without a way up | only over ledges |

**Canyon** (`[[canyon]]`, four branches: north trunk, west arm, east arm,
south trunk). From the north edge at (170, −2 150) through the north bridge
to the **fork** at (190, −880); the **west arm** round the island via
(−245, −500) and the west bridge to the **confluence** at (40, 515), the
**east arm** via (790, −470) and the east bridge to the same point; below
it a **waterfall** of 12 m (a step of the floor 40–52 m down the south
trunk, `[[waterfall]]`), then the south trunk through the south bridge to
the south edge at (−45, 2 150). Floor 150 m (trunks) or 120 m (arms),
narrowed to 70 m within 90 m of every bridge (back over 110 m), where the
river fills it from wall to wall: rim to rim about 190 m at the bridges,
270–300 m elsewhere, up to 400 m with a terrace. Walls of 110 m about 62 m
wide: scree at the foot, then bands of at most 20 m in S-curves (210 %,
315 % at the steepest) with narrow shelves, closed to everybody (no 2 m
sample rises less than 60 %); the rims frayed by noise (5 m). The floor
**falls apart at the bridges and the waterfall**: the north reach (north
of the north bridge), the middle (north bridge to the west and east
bridge, round the island's tip), the arms below the bridges with the
confluence, the reach between the waterfall and the south bridge, and the
south reach. Only the middle and the south reach have descents and fords;
the others are seen, not entered.

**Bridges**: four steel through arches of 244 m (`[[crossing]] kind =
"steel_arch"`, `env_bridge_steel_arch` `Arch244` of prompt 115, the arch
above the deck; 100 t, see-through, falls to engineers and heavy
shelling): north (42, −1 439), west (−470, 81), east (825, 181), south
(−300, 1 141), all west–east on the plain's level, both ends about 30 m
beyond the rims. Whoever holds the island mountain holds the west and the
east bridge.

**Descents into the canyon** (`[[canyon_ramp]]`, ledges cut into the
walls, 18 m bed with a track, 14 %): on each bank three from the plain to a
terrace (west: the west arm north of the west bridge `w_b`, the south
trunk south of the south bridge `w_d`, the west arm below the west bridge
`w_c`; east: `e_b`, `e_d`, `e_c` likewise) and from the first two on to
the floor; from the island one into each arm (`i_w`, `i_e`, terrace and
floor). A pair is a switchback: the floor ledge climbs downstream along
the lower wall, the plain ledge climbs back upstream along the upper wall.
Terraces `w_c`/`e_c` are positions over the foot of the west and east
bridge without a way to the floor. Markers `descent_<name>_foot` /
`_top`. **Fords** (`[[crossing]] kind = "ford"`, 14 m of shallow water,
30 % speed): `ford_n` north of the fork (87, −1 127), `ford_e` in the east
arm north of the east bridge (840, −234), `ford_s` in the south trunk south of the
south bridge (−145, 1 634) (south of the confluence too: the reach between the falls and
the south bridge has no room for a pair of descents on each bank).

**Tables** (`[[mesa]]` with `ledges`): the twelve **camp tables**
(450 × 350 m, 38 m) at the prompt's places, the four **ruin tables**
(500 × 400 m, 40 m) north-west (−790, −940), south-west (−1 170, 640),
north-east (1 580, −1 130), south-east (1 130, 860; moved from (940, 640),
which lay in the terrace over the east bridge's foot), the **summit** of
the island mountain (380 × 300 m, 34 m) at (250, −430) on the island's
plain (the saddle of the prompt: the island is at plain level all round
the summit, the track from the west to the east bridge crosses its south
part). Every table has **two ledges on different sides** (camps and ruins:
from the south-west foot up the west side, from the north-east foot down
the east side; summit: both from the south, up its west and east side),
271–286 m at 14 %, 18 m beds, a lane kept free of objects from each top to
the middle; between them the top is open (drive up one, over the top, down
the other). Ten plus seven **rock massifs** (28–36 m, no way up) stand
between the pistes.

**Pistes** (tracks of 10 m): on each side a long piste from north to south
through the hollows (west via (−2 300, −500), (−2 200, 300), (−1 650, 1 200);
east via (2 330, −600), (2 300, 250), (1 700, 1 250)), cross pistes to
each bridge (paved roads over the bridges and 70 m beyond their ends), an
inner piste on each side past the ruins, the mine or the works, spurs to
every ledge foot (round the table where the foot faces away) and to every
descent's top; on the island a track over the saddle from the west to the
east bridge with spurs to the summit's ledges and the island's descents.

**Buildings and growth**: camps of tents, barracks, dumps, crates and
trucks on the camp tables; ruins of desert houses (all damaged or ruined)
with broken mud walls and a well on the ruin tables and the summit; the
**mine** (−1 200, −100) in a shallow hollow: headframe, hall, two spoil
heaps, sheds, a loading ramp, tubs; the **works** (1 820, −80) in a
hollow: two brick halls, a warehouse, a chimney, **two water towers and
two storage tanks** (`env_water_tower`, prompt 146), sheds, fuel drums,
barracks (no pipe bridge: no model). Olive trees (grey-green, for
junipers), camelthorn, agaves and stones every 27 m on the plain and the
tables (none steeper than 30 %), every 16 m on the floor; rapids at the
narrows and below the falls.

**Starts and supply points.** Team 0 west (even players), team 1 east
(odd players), on the camp tables:

| players | west | east |
|---|---|---|
| 0 / 1 | (−2 650, 260) | (2 700, 300) |
| 2 / 3 | (−2 650, −800) | (2 700, −840) |
| 4 / 5 | (−2 350, 1 380) | (2 320, 1 400) |
| 6 / 7 | (−2 000, −1 460) | (2 200, −1 780) |
| 8 / 9 | (−980, 1 420) | (1 000, 1 400) |
| 10 / 11 | (−720, −1 760) | (1 100, −1 780) |

1v1 is the west against the east edge, 2v2 adds the north-west and
north-east edge camps, 3v3 the south ones, and so on inwards. Four teams of
three (`--teams 4x3`, player p on team p % 4): south-west (0, 4, 8),
south-east (1, 5, 9), north-west (2, 6, 10), north-east (3, 7, 11); the
lobby takes the teams from the starts (two), other splits are set per
slot. Eleven supply points: the summit (contested), the four ruin tables,
the mine, the works, the north bridge's west and east head and the south
bridge's west and east head (175 m from the middle): five for each side
and one in the middle. Units per player: the limit of prompt 143 (80; the
base matches' limit already).

**Drive test** (tests `red_canyon_every_ramp_alone`,
`red_canyon_drive_test`): the path search finds a way for the heaviest
tank (Jagdtiger) and a towing halftrack (Sd.Kfz. 251) from the nearest
other camp onto every one of the seventeen tables and back, over both
ledges and over each ledge alone (the other closed); down every descent
and back; over every ford (a way of under 140 m). In one match a
Jagdtiger drives on every table from the foot of its first ledge to its
top, over the table and down its second ledge; on every pair of descents
from the plain to the terrace, on to the floor and back up; across every
ford and back (nothing else moves):

| Way | Jagdtiger |
|---|---|
| camp table: up the first ledge / over the top / down the second | 59–61 s / 32–36 + 33–34 s / 45–46 s |
| ruin table | 63–64 s / 40–42 + 40–41 s / 48 s |
| summit of the island | 53 s / 29 + 29 s / 40 s |
| plain → terrace (down) | 62–72 s |
| along the terrace and down to the floor | 78–88 s |
| floor → terrace (up) | 83–96 s |
| terrace → plain (up) | 106–117 s |
| a ford (90 m across, shallow water) | 38–43 s |

A Sd.Kfz. 251 towing a leFH 18 (test `red_canyon_towing_drive`) takes the
west edge camp's first ledge in 61 s, crosses the top in 35 s and comes
down the second ledge in 78 s; down the descents `w_b` 61 s to the terrace
and 81 s to the floor, back up 83 s and 106 s, the gun always behind it.
**Nobody goes over an edge**: walls, the sides of the ledges and the table
edges are steeper than 60 % in every 2 m step, and the movement takes no
step over the grade limit, up or down, also when units push each other
(ARCHITECTURE.md, "Movement and separation"); twenty tanks sent to the
unreachable floor of the north reach gather at the rim and push each other
for 90 s without one leaving the plain (test
`red_canyon_nobody_falls_over_an_edge`). `map-check` passes; `map-reach`:
every start, supply point, ledge top and descent end in the main part
(89.5 % of the land open to vehicles, 1 % to infantry only: boulder
fields; the walls and the cliffs closed); the only marker outside is the
top of the waterfall (presentation, in the reach between the falls and
the south bridge, which has no descent).

**Bridges and canyon** (test `red_canyon_without_bridges`): with all four
bridges blown every camp still reaches every camp of the other team, by
tank and on foot, through the canyon (descents, the floor, the fords). A
Panzer IV from the north bridge's west head to its east head: 31 s over
the bridge, 910 s through the canyon (29 times; down 110 m, along the
floor round the fork, over a ford and up again); from the west edge camp
(0) to the east edge camp (1): 1 125 s over the bridges, 1 847 s through
the canyon (1.6 times); from the north-west to the north-east camp (10 →
11): 485 / 1 177 s (2.4 times). The canyon costs a multiple of the bridge
where the bridge is the goal; on the long ways across the map the climb
weighs less (the prompt's three to five times lie between).

**Balance** (test `red_canyon_drive_times_of_both_teams`, a Panzer IV
from every camp to its own end of the nearest bridge, to the summit of the
island and to its nearest other supply point; one run per target, all
twelve at once):

| Camps | nearest bridge | summit | nearest supply point | sum |
|---|---|---|---|---|
| west (0, 2, 4, 6, 8, 10) | 456, 508, 417, 417, 161, 201 s | 693, 745, 748, 761, 606, 725 s | 342, 392, 385, 415, 157, 197 s | **8 326 s** |
| east (1, 3, 5, 7, 9, 11) | 418, 458, 460, 435, 304, 243 s | 664, 706, 708, 830, 626, 756 s | 263, 294, 419, 306, 311, 239 s | **8 440 s** (+1.4 %) |

Within the 15 % of the prompt; nothing was moved for it.

**Sight** (`just map-sight red_canyon <png> --only=view_…,supply_summit`,
eye 2 m, the game's sight of 250 m plus up to 25 % downhill; markers
`view_*` of the sketch; a `view_deck_*` marker sees from 2 m over the
deck, as a unit on it): the south edge of the north-west ruin table sees
15.6 ha, 8.9 ha of it 20 m or more below (the plain in front of the
table); a point 74 m back on the same table 10.2 ha and nothing below
(the edge hides the plain: a reverse slope on the table); the foot of the
wall 11.3 ha of plain and of the table only its edge (the point set back
is out of sight); a terrace 6.3 ha (its bench and the descents); the floor
at the north ford 12.1 ha of floor and walls; the middle of the north
bridge 21.4 ha, 11.6 ha of it in the gorge below; the rim of the plain
over the north trunk 12.5 ha, 1.7 ha down in the canyon; the middle of the
summit 5.3 ha (only its top), its north edge 10.0 ha, 5.2 ha of it 20 m
or more below (the island's plain and the fork). So the rules carry
section 5 of the prompt: the edge looks down, a step back hides, the foot
of a wall is seen only from the edge, the canyon is seen from its rims
and the bridges, not from the plain behind them. Picture:
`build/red_canyon/sight/sight_views.png`.

**Ranges** (indirect fire 1/8; distances in m; lh+ = also the 7.5 cm pack
howitzer (1 099 m), lh = the light field howitzers from the 105 mm M2A1
(1 409 m), fh = leFH 18 (1 541 m), hum = Hummel (1 666 m), – = no
divisional gun; test `red_canyon_ranges`):

| from \ to | north br. | west br. | east br. | south br. | ford n | ford e | ford s | mine | works |
|---|---|---|---|---|---|---|---|---|---|
| summit (island) | 1 030 lh+ | 883 lh+ | 839 lh+ | 1 664 hum | 716 lh+ | 622 lh+ | 2 101 – | 1 487 fh | 1 609 hum |
| ruin north-west | 970 lh+ | 1 070 lh+ | 1 966 – | 2 138 – | 897 lh+ | 1 776 – | 2 654 – | 935 lh+ | 2 748 – |
| ruin south-west | 2 406 – | 896 lh+ | 2 047 – | 1 004 lh+ | 2 168 – | 2 192 – | 1 428 fh | 741 lh+ | 3 075 – |
| ruin north-east | 1 569 hum | 2 381 – | 1 513 fh | 2 948 – | 1 493 fh | 1 162 lh | 3 258 – | 2 965 – | 1 077 lh+ |
| ruin south-east | 2 543 – | 1 780 – | 744 lh+ | 1 457 fh | 2 244 – | 1 132 lh | 1 492 fh | 2 520 – | 1 166 lh |

From the summit light howitzers reach the west and the east bridge and
the fords north of the fork and in the east arm, a Hummel all four
bridges: whoever holds the island commands the middle. Tables reach
across the canyon only near it (table to table at least 1 060 m: the
north-west ruin to the summit 1 158 m, lh). **No camp lies within reach
of an enemy camp**: the nearest camps of the two teams (10 and 11 in the
north) are 1 820 m apart, the farthest divisional gun reaches 1 666 m.
The north-east ruin lies farther from the canyon than the north-west one
(as in the template); the east has the works closer to its camps instead
(see the balance above).

The AI tournament (6v6, 3v3, 1v1; most games undecided after 30 minutes,
1v1 72 % west) is in [AI.md](AI.md) ("Red canyon"), the measurements in
[PERFORMANCE.md](PERFORMANCE.md) ("Red canyon").

#### `hedgerow_coast` ("Heckenküste", prompt 147)

A stretch of coast with the bocage behind it, for **twelve players, 6
against 6, west against east** (also 1v1 to 5v5), after a template picture
(`docs/.vorlagen/heckenkueste/`, an AI-generated picture of an invented
landscape, not in the repository; its title says 4 km × 4 km, the picture
is half as wide again, its scale bar is wrong). The model is the Normandy
bocage of 1944 (sources: docs/SOURCES.md); the map has a neutral name and
no place names. Built for infantry fights, tank fights and ambushes:
**vehicles leave a field only through its gaps**, infantry clambers over
the banks anywhere, slowly and unseen. 6.0 km × 4.0 km (the size prompt 143
recommends), biome `forest`, clear. Mirror-symmetric west against east
(`mirror = "west"`, the axis on x = 1 m): the sketch draws the west half
and the axis, written by a design script (prompt 147's scratchpad, not in
the repository). `just gen-sketch hedgerow_coast` (about 12 s, release).

**Coast** (`sea`, the land polygon's coast at y ≈ −1 650): a sand beach
140–160 m deep up to the dune foot at y ≈ −1 495, then the **dune step**:
the whole hinterland is a `[[mesa]]` 9 m above the beach (`slope_grade`
0.35: infantry climbs it anywhere, at 35 % slowly), with two rows of
boulders on the slope that stop vehicles (`stop_vehicles`) except on the
**three ramps a side** (`ramp_paths_m`, 120 m at 7.5 %, a track up each):
on the axis, at x = ±1 250 and ±2 250 (beside the west brook's mouth).
The beach is a fast open way from west to east under the bunkers.

**Beach defences** (both sides alike, they belong to nobody): three MG
bunkers a side on the dune crest at x = −350, −1 000, −1 800 (y −1 448,
`[[works]] bridgehead`: the bunker, three trench sections, a sandbag
position, facing the sea), short fire trenches with MG nests on the crest
beside them (`[[trench]]`), two staggered rows of Czech hedgehogs at the
water line (y −1 600 and −1 585, 6 m apart), barbed wire across the beach
(y −1 555, prepared wire: infantry only through the gaps, vehicles flatten
it) and two rows of concrete teeth at the dune foot (y −1 522 and −1 519,
`fort_dragon_teeth`, new as map objects), all with 48 m lanes at the exits
(and the brook's mouth). Stakes of wrecked landing stages stand in the
shallow water (`[[pier]]` without boats). Gun casemates and landing stages
of their own are open (prompt 147, section 7).

**Relief** (over the beach at 0–1 m): the hinterland at 9–12 m, knolls of
6–17 m on it (the abbey knoll 17 m at (−1 500, −1 000)), rising gently
to the south edge (a broad rise of 10 m: the land falls towards the coast);
the brooks lie at the level of the beach in valleys 9–13 m deep
(`through_hills`, valley 80–110 m wide, slopes under 25 %): deeper than the
prompt's 5–8 m, because the brook reaches the sea through the dune step.

**Brooks.** The **west brook** (14 m, shallow over its whole width:
infantry wades through it anywhere) from the west edge at y ≈ 1 000 in a
bend east to the bridge at (−1 720, 130), back north-west to the bridge at
(−2 234, −391), north to the coast road's bridge (−2 330, −1 300) and
through the dune into the sea at x ≈ −2 350; a ford at (−2 105, 700). The
**south brook** (10 m, shallow) leaves a pond at (−920, 395), runs
south-east under the bridge at (−600, 800) and south to the edge at
x ≈ −170, with a ford at (−195, 1 600). Both brooks run between belts of
dense trees (12 m on each bank, 5 m apart: dense stands, no tank pushes
them over), so **vehicles cross only at the eight stone bridges and the
four fords**; infantry wades anywhere. The two south brooks do not meet on
the axis as the prompt drew it: a brook on the axis would cross the axis
road, and a bridge on the axis over a brook that runs west–east there
cannot be mirror-symmetric (decision of prompt 147); so the map has eight
stone bridges instead of nine.

**Roads** (8–9 m, curved; on the axis straight): the **coast road** behind
the dune (y ≈ −1 300) from edge to edge; the **middle road** from the west
edge over the bridge (−1 720, 130) and past the farm (−1 180, −330) through
the church village (y ≈ −200); the **south road** over the bridge
(−600, 800) through the south village (y ≈ 800–1 200); the **axis road**
from the beach exit through the north hamlet, the church village, the
south field and the south village to the south edge; a road from the west
camp over the bridge (−2 234, −391) to the abbey; tracks (5–6 m) to every
farm, camp and exit, half of them **sunken lanes** (`sunken_m = 1.2`).
Inside the bocage every way runs between two banks (13 m apart).

**Places.** The **church village** on the axis at the crossroads of the
axis road and the middle road: a paved square (34 m) with the supply point,
the church on the axis (its own image), farm and stone houses and barns
along both roads (`[[town]]`, a third damaged), three shot-up houses west of
the square with smoke; the **north hamlet** (1, −850) and the **south
village** (1, 790) on the axis, four houses a side each; the **hamlet by the
brook** east of the bridge (−1 720, 130), five houses; the **abbey ruin** on
its 17 m knoll (−1 500, −1 000): a ring wall with breaches (`[[castle_ruin]]`
without bastions), the church shell (the castle's great hall) and a tower,
three shot-up houses below it with smoke (the gate faces north, its edge runs
along the grid: a slanted 10 m gate leaves no chain of free path cells);
**farmsteads** (`[[farm]]`) at (−1 180, −330) (supply
point), (−1 300, 550), (−2 100, −700), (−2 000, 1 000), (−450, 1 300),
(−2 550, 1 700), (−650, −1 050) and their images. Woods: at the west edge
(−2 800, 0), in the south-west (−2 800, 1 750), south (−1 600, 1 800) and
seven groves in the bocage.

**Bocage** (three `[[bocage]]` areas a side from y = −1 370 to the south
edge, split at y ≈ −330 and y ≈ 710 along wavy borders, rows of fields
turned 7°, −12° and 17° against east, `size_m` 120–260, a third of the
bank pieces with an oak). The strip behind the dune crest (y −1 490 …
−1 370) stays open: the bunkers, trenches and the tracks from the camps to
the exits lie in it (closed by the crest's boulders, the ramp cuts and the
banks, it would cut off the fields whose gaps open into it):
275 fields a side (0.16–6.2 ha, mean 1.8 ha: the lattice of 120–260 m cut by ways, woods, places and the brooks; 99 under 1 ha), 33 686 bank pieces in all (a third
of the map's 102 470 objects; 21 238 `Segment`, 10 690 `Tree`, 1 662
`Thin`, 96 `Short`), 1 444 gate posts. Gaps per field (west side): 76 with
one, 192 with two, 6 with three, one field by a grove without one (it is
reached past the grove; the generator keeps the edge of a wood closed);
344 gaps a side, 5–10 m wide (mean 5.5 m; one 10 m beside the west
brook). Every way through the bocage runs between two banks 13 m apart,
half of them sunken lanes. A tank that crosses the bocage zigzags from gap
to gap; infantry walks over the banks at 15 % speed, unseen behind them.

**Open fields for tanks:** the **south field** across the axis (−600 … 600,
30 … 500: 1.2 km × 0.47 km) and an **edge field** a side (−2 730 … −2 170,
−100 … 350): plots of grain, green and ploughed land in turned grids with
6 m balks of grass (`[[patchwork]]`), haystacks and single trees, no banks.

**Starts and supply points** (60 m flat and free, tents, trucks and crates
round each meadow, two ways out through the banks):

| Players | West (team 0) | East (team 1) | Where |
|---|---|---|---|
| 0, 1 | (−780, −1 360) | (782, −1 360) | behind the beach, 1.56 km apart over the axis |
| 2, 3 | (−900, 1 500) | (902, 1 500) | south, 1.8 km apart |
| 4, 5 | (−2 750, −530) | (2 752, −530) | the edges, north |
| 6, 7 | (−2 750, 560) | (2 752, 560) | the edges, south |
| 8, 9 | (−2 400, −1 360) | (2 402, −1 360) | behind the beach, outside |
| 10, 11 | (−2 400, 1 450) | (2 402, 1 450) | south-west, south-east |

So 1v1 plays the pair behind the beach, 2v2 adds the south pair, 3v3 the
edges north, and so on: every smaller game uses mirrored camps. The two
camps behind the beach (1.56 km apart) do not see each other (banks,
bunkers and the hamlet end the sight; test); the coast road the prompt asks
for from edge to edge joins them, so a tank drives 1 645 m for the 1 562 m
line: the one fast way between two camps runs along the coast, in sight of
the bunkers' backs and the beach; every other way leads through gaps. Supply points (eleven):
`supply_church` (1, −200), `supply_north_hamlet` (1, −850),
`supply_south_village` (1, 790) on the axis; a side: `supply_abbey_w/_e`
(∓1 500, −1 000), `supply_farm_w/_e` (∓1 180, −330), `supply_mill_w/_e`
(the hamlet by the brook, ∓1 750, 250), `supply_battery_w/_e` (behind the
middle bunker, ∓1 000, −1 420).

**What the map makes you do** (tests `hedgerow_coast_gaps_and_ways` and
`hedgerow_coast_is_mirror_symmetric`, `just map-reach hedgerow_coast`):

- *Vehicles go from gap to gap.* 86.2 % of the land is open to vehicles,
  13.6 % only to infantry (the banks, woods, the brooks' tree belts, the
  dune's boulder rows); the largest part open to vehicles holds 97.1 % of
  their ground (the rest: corners between banks and woods). Every start
  reaches every supply point and every other start by tank, and every
  field is reached by tank and rifle squad from start 0. Ten pairs of
  fields 450–750 m apart: a Panzer IV drives 1.22 to 2.40 times the line
  (mean 1.64; two to three times where the line crosses many fields, less
  where a lane runs along it).
- *Every gap is a bottleneck, none decides alone.* With every fifth gap
  closed in turn (a 12 m square) every start and supply point stays
  reachable by tank. 79 % of the gaps (130 of 164 tried) are seen from the
  middle of a field they join (trees, haystacks, orchards and knolls hide
  the rest): the place for a gun that waits for a tank.
- *Infantry crosses anywhere, unseen;* it crosses a bank at 15 % speed
  (about 3 s more than over open ground, `crates/sim/tests/hedgerow.rs`).
  It does not always reach a gap before the vehicles: on the lanes a tank
  is faster; across the fields the infantry's way is the straight line.
- *Blasting opens new ways:* the engineers' charge and heavy shells tear a
  gap a tank drives through (ARCHITECTURE.md, "Hedgerow bank").
- *Bridges and fords:* vehicles cross the brooks only at the eight stone
  bridges and four fords; infantry wades anywhere.
- *Symmetry:* heights, terrain, objects, open path cells, the paths from
  the mirrored starts to every marker (within 2 %), mirrored.

**Sight** (`just map-sight hedgerow_coast`, eye 2 m above the ground; the
game's sight on the ground is 250 m; sight points `view_*_w/_e`; the
pictures: `build/hedgerow_coast/sight/sight_sheet.png`, 600 m round each
point):

| Point | Where | Sees | Mean / 90 % / largest distance |
|---|---|---|---|
| a field | `view_field_w` (−1 335, 1 060), a field of 3.1 ha | 3.6 ha | 80 / 133 / 169 m |
| beside a bank | `view_hedge_w`, 5 m from the bank between two fields | 3.2 ha | 99 / 146 / 188 m |
| in a gap | `view_gap_w` (−1 387, 997) | 2.6 ha | 85 / 129 / 223 m |
| a sunken lane | `view_lane_w` (−1 090, −465) | 0.6 ha (image 0.1 ha) | 79 / 130 / 175 m (image 12 / 21 / 25 m) |
| the open south field | `view_open_w` (−300, 260) | 19.2 ha | 165 / 234 / 248 m |
| the abbey court | `supply_abbey_w` on the 17 m knoll | 1.8 ha | 52 / 77 / 89 m |
| behind a bunker | `view_bunker_w` (−350, −1 438) | 8.3 ha | 155 / 232 / 250 m |
| the beach | `view_beach_w` (−600, −1 580) | 16.4 ha | 157 / 232 / 252 m |
| the church square | `supply_church` | 11.7 ha | 158 / 233 / 252 m |

In the bocage one sees about a field (80–100 m on average, at most 170–220
m through a gap), on the open field, the beach and the crest the full
250 m in every direction. The abbey's ring wall closes the court's view
(its breaches and the gate look out; the knoll's view over beach and
hinterland is the walls', not the court's). The sunken lane sees only
along itself; its image sees less (the 8 m vision cells lie 2 m off the
mirror axis, as on every West-against-East map).

**Ranges** (indirect fire 1/8; distances in m; lh+ = also the 7.5 cm pack
howitzer (1 099 m), lh = the light field howitzers from the 105 mm M2A1
(1 409 m), fh = leFH 18 (1 532 m), hum = Hummel (1 666 m), ML-20 = only the
152 mm ML-20 (2 154 m), – = none; the east side mirrored):

| from \ to | church | north hamlet | south village | abbey E | farm E | mill E | battery E | nearest enemy camp |
|---|---|---|---|---|---|---|---|---|
| abbey W | 1 701 ML-20 | 1 508 fh | 2 336 – | 3 002 – | 2 764 – | 3 484 – | 2 537 – | 2 310 – (start 1) |
| farm W | 1 188 lh | 1 290 lh | 1 628 hum | 2 764 – | 2 362 – | 2 989 – | 2 439 – | 2 216 – (start 1) |
| mill W | 1 808 ML-20 | 2 068 ML-20 | 1 832 ML-20 | 3 484 – | 2 989 – | 3 502 – | 3 219 – | 2 932 – (start 3) |
| battery W | 1 578 hum | 1 152 lh | 2 426 – | 2 537 – | 2 439 – | 3 219 – | 2 002 ML-20 | 1 783 ML-20 (start 1) |
| start 0 (beach, near the axis) | 1 398 lh | 933 lh+ | 2 287 – | 2 310 – | 2 216 – | 3 001 – | 1 783 ML-20 | 1 562 hum (start 1) |
| start 2 (south, near the axis) | 1 924 ML-20 | 2 517 – | 1 147 lh | 3 467 – | 2 772 – | 2 932 – | 3 485 – | 1 802 ML-20 (start 3) |
| start 4 (edge north) | 2 771 – | 2 770 – | 3 051 – | 4 278 – | 3 937 – | 4 569 – | 3 856 – | 3 628 – (start 1) |
| start 6 (edge south) | 2 854 – | 3 091 – | 2 761 – | 4 529 – | 4 031 – | 4 513 – | 4 242 – | 3 771 – (start 3) |
| start 8 (beach, outside) | 2 667 – | 2 455 – | 3 223 – | 3 919 – | 3 727 – | 4 453 – | 3 403 – | 3 182 – (start 1) |
| start 10 (south-west) | 2 913 – | 3 325 – | 2 490 – | 4 607 – | 4 000 – | 4 322 – | 4 451 – | 3 302 – (start 3) |

From the camps behind the beach a light howitzer reaches the north hamlet
and the church, from the south camps the south village; an enemy camp
lies beyond the light and field howitzers everywhere: only from camp 0 the
Hummel (1 666 m) and the ML-20 reach camp 1 (1 562 m), from camp 2 the
ML-20 camp 3 (1 802 m). The abbey and the farm reach the church and the north
hamlet. Direct fire (1/4) and sight end at a bank: in the bocage a gun
covers one field.

**Pictures:** `just hedgerow-coast-shots <prefix>` (needs a window) takes
the top view, an oblique view, the west half, the beach, an exit, a
bunker, the church village, the abbey, the bocage, a gap, a sunken lane,
a bridge, the south field and a camp into `build/hedgerow_coast/<prefix>/`
and sets the top, oblique, church, abbey, bocage and beach views beside
the template (`compare_*.png`). `just bocage-test-shots` does the same for
`bocage_test`.

#### `ochre_city` ("Ockerstadt", prompt 145)

The largest map of the game: a southern city round a great bend of a river
after the template `docs/.vorlagen/ockerstadt/` (an AI picture of a quarter
of a southern capital, not true to any place; an invented city, no place
names in map, markers or menus), **6.0 km × 4.0 km** (the size limit of
prompt 143; the picture's title box and scale bar are ignored, the
picture's 1 500 × 1 000 pixels are 4 m each), Mediterranean biome, clear,
for **twelve players, 6 against 6** (team 0 north-west against team 1
south-east; also 4 × 3, 3 × 4 and smaller line-ups, below). **Deliberately
not symmetric**: the camps are point-symmetric, the land is not; the
balance comes from the drive times (below). 1944 instead of the picture's
present: a broad avenue with four rows of stone pines at ground level
instead of the elevated road with its cloverleaves, paved squares instead
of the roundabouts, the open stadium of the 1930s (prompt 144) instead of
the roofed modern one. The sketch was written by a design script (the
river as straight pieces across every bridge joined by arcs, the quay roads
as offsets of it, street grids clipped to the quarters, the camps' roads
and the woods with clearings) and is edited like any other.

**Relief** (over the inner city at about 21 m; a broad lift keeps
everything above 0 m): the inner city and the river plain nearly flat; the
park hill east of the inner city 31 m (a broad dome, its top an open
lawn); wooded ridges along every edge 55–75 m over the city (bumps just
beyond the edge), a broad knoll under every camp: its shoulder 25–34 m over
the city, nearly flat on top, so the camp's flat pad needs no cut into a
slope (on a steeper hillside the 40 m blend of the pad made walls closed to
everybody); the knolls of south 3 and north 4 are smaller and moved away
from the river, which keeps the river and the bridges on the plain. Rock
bands: rows of rock ridge pieces (`env_rock_massif`) on the outer flanks
between the camps (in the Mediterranean biome every wood kind is the pine,
holm oak, olive and cypress mix, so the rock woods of other maps do not
apply).

**River.** 110 m wide, nowhere to be waded, in a C round the inner city:
in from the south edge at (−330, 2 000), west round the inner city
(x ≈ −1 600), back east along its north side (y ≈ −650), then in a tight
S-loop (east, north at x ≈ 1 375, north-west, north at x = 1 180) and east
along the north to leave at the north edge at x = 2 360. Corners are arcs
of 110 m; at every bridge the river runs straight for 130 m across the
bridge's axis. In the city (from just south of the south bridge to beyond
the north-east bridge) it has quay walls (`quay = true`) and quay roads
with a row of trees on the promenade 81 m from its middle; where it comes
in and goes out it runs through the edge hills (`through_hills`) with banks
and floodplain wood. **Eight long stone bridges** (`stone_long`, chains of
six high arches over the whole water, not narrowed; deck 0.5 m over the
quay) and the north avenue's own bridge over the S-loop (not one of the
eight):

| bridge | crossing | axis |
|---|---|---|
| `bridge_stadium` | (−1 600, −39), the stadium's forecourt to the inner city | west–east |
| `bridge_west_south` | (−1 560, 561) | west–east |
| `bridge_north_west` | (−699, −660) | north–south |
| `bridge_axis` | (−119, −652), on the north–south axis | north–south |
| `bridge_park` | (741, −400), the north park to the park hill | north–south |
| `bridge_east` | (1 201, −190), the loop quarter to the east bridgehead | north–south |
| `bridge_north_east` | (2 061, −1 340), the north strip to the sports grounds | north–south |
| `bridge_south` | (−360, 1 541), the south-west quarter to the south-east quarter | west–east |
| `bridge_avenue` | (1 180, −999), the north avenue over the S-loop | west–east |

The river splits the map into two lands: the **north-west land** (the west
bank with the stadium, the north bank, the loop quarter, the north strip,
and south-west of the river's entry the south-west quarter) and the
**south-east land** (the inner city in the bend, the park hill, the
south-east quarter, the sports grounds and the east). Every bridge joins
the two; the last one blown splits the map (the one-off hitch of prompt
143, measured below).

**Inner city** (the peninsula in the bend, about x −1 450 … 500,
y −550 … 1 450): the **north–south axis** (35 m, two rows of stone pines)
from the north edge over the axis bridge to the south edge at x = −119;
the **rondel** (−240, 230) with its fountain on a paved island; two **ring
roads** (20 m) about 300 m and 620 m from the river; radial streets (20 m)
from the rondel to the stadium, west-south and north-west bridges, the
south bridge and towards the park hill; a street grid of 12 m every 170 m;
perimeter blocks of the family "south" (`[[city_quarter]] family =
"south"`) between all streets; three **palazzi** (−760, 300) 147.6 ×
107.6 m, (220, 320) 107.6 m square and (−500, −150) 147.6 × 107.6 m, each
in a street of its own; the **small stadium** (−290, 600) (one stand west,
banks) in its own street; the square of the axis south with its fountain
(the axis's supply point); squares with fountains at six bridgeheads. The
**west bank**: the **stadium** (−2 000, −340) (250 × 190 m, long axis
north–south, gates to the east and south, the east one onto the paved
forecourt towards the stadium bridge, the stadium's supply point), the
concrete hall and a palazzo (barracks) north of it, blocks between it and
the river and a quarter of blocks south of it down to the west bridge
south. The **north bank**: two rows of
blocks along the river from the north-west bank to the north park,
palazzine towards the north avenue, the square of the north-west bank, the
**north park** (780, −780); the **loop quarter**
in the S-loop between the quay road and the north park: blocks and
palazzine. The **park hill** (640, 80): a round
park of 600 m with a ring street, paths in a star, a wood of stone pines,
cypresses, olives and holm oaks on its slopes, the lookout square on the
open lawn of the top. The **sports
grounds** (1 760, −830): three football grounds, tennis courts, a track
with its pitch, changing houses.

**North avenue** (40 m, four rows of stone pines) from the west edge
(−3 000, −1 200) to the east edge (3 000, −1 150), over its own bridge
over the S-loop; paved squares with a kiosk at its crossings (the
picture's interchanges): at the axis, at the north-west quarter's street
(the supply point), at the west bank road and at the loop. **South road**
(18 m) from the west edge through the south-west quarter over the south
bridge and through the south-east quarter to the east edge.

**South-east quarter**: a garden city of palazzine (`[[palazzine]]`, plots
of 22 × 26 m, 45 % of them with a house, all with railings and stone pines
or cypresses; about 1 470 houses) along 16 gently bent west–east streets
64 m apart (three more north-east of the park hill) and nine cross
streets, from the axis to x = 2 160; the **square of
the south** (900, 900) with its fountain, the church with its campanile
(`env_church_med`) and a kiosk, the **square of the south-east** (1 680,
640); olive groves and farms east of it towards the east camps. **Edge
quarters** of palazzine: the north bank towards the avenue, the north
quarter (north of the avenue at the axis), the north-west quarter and the
south-west quarter south of the river's bend. Groves and loose trees
between the quarters and the edge woods, houses and farms east of the
loop.

Counts: 3 871 houses of the family "south" in 195 blocks, 2 039
palazzine, 4 palazzi, the two stadiums, the hall, the church: about 6 000
buildings (the recommendation of prompt 143: up to about 6 000); 68 800
trees and 32 000 macchia bushes; 120 700 objects in all.

**Camps and players.** Twelve camps on clearings of the edge woods (150 m
round the start free of trees, barracks as scenery, two forest roads each),
point-symmetric pairs (x, y) → (−x, −y):

| player | team | camp | position | player | team | camp | position |
|---|---|---|---|---|---|---|---|
| 0 | 0 NW | west 1 | (−2 650, −800) | 1 | 1 SE | east 1 | (2 650, 800) |
| 2 | 0 NW | north 2 | (−600, −1 750) | 3 | 1 SE | south 2 | (600, 1 750) |
| 4 | 0 NW | north 3 | (650, −1 750) | 5 | 1 SE | south 3 | (−650, 1 750) |
| 6 | 0 NW | west 2 | (−2 650, 220) | 7 | 1 SE | east 2 | (2 650, −220) |
| 8 | 0 NW | north 1 | (−1 700, −1 720) | 9 | 1 SE | south 1 | (1 700, 1 720) |
| 10 | 0 NW | north 4 | (1 750, −1 720) | 11 | 1 SE | south 4 | (−1 750, 1 720) |

1 against 1 is players 0 and 1 (west 1 against east 1), 2 against 2 adds
north 2 and south 2, 3 against 3 north 3 and south 3, 4 against 4 west 2
and east 2, 5 against 5 north 1 and south 1. West 2 and east 2 lie 80 m
nearer the middle of their edge than the prompt's values (−2 650, 300) /
(2 650, −300): so the nearest enemy camps (west 2 – south 4 and east 2 –
north 4) are 1 749 m apart, beyond the divisional guns. South 3 and south 4
lie in the north-west land (south-west of the river's entry, as in the
picture): the south-east team has two camps across the river from its
others, joined to them over the south bridge.

**Other line-ups** (the lobby's teams; the map's `team` suggests 6 against
6): **4 × 3** north (north 1, 2, 3), east (north 4, east 2, east 1), south
(south 1, 2, 3), west (south 4, west 2, west 1) = players {8, 2, 4},
{10, 7, 1}, {9, 3, 5}, {11, 6, 0}; **3 × 4** north (north 1–4) = {8, 2, 4,
10}, south-east (east 2, east 1, south 1, south 2) = {7, 1, 9, 3}, south-
west (south 3, south 4, west 2, west 1) = {5, 11, 6, 0}. The tournament's
`--teams 4x3` / `3x4` put player p on team p % N instead (not neighbours
on this map).

**Supply points** (13): the rondel (−240, 230), contested; the axis bridge
(on its deck, (−119, −652)); the square of the axis south (−180, 935); the
stadium's forecourt (−1 790, −30); the west bridge south (its east
approach, (−1 420, 561)); the square of the north-west bank (−1 140,
−620); the north avenue (−370, −1 240); the north park (780, −780); the
sports grounds (1 760, −830); the park hill (640, 80); the east bridgehead
(1 230, 10); the square of the south-east (1 680, 640); the square of the
south (900, 900). The west bridge's point moved from the prompt's
(−1 360, 640) onto the bridge's approach: there it lay in a block's court
(closed to vehicles). By the nearest camp of each team, six points lie
nearer to the north-west team, seven nearer to the south-east team; the
three nearest of every camp add up to 23.4 km (north-west) and 24.2 km
(south-east) as the crow flies. With all nine bridges blown every camp
keeps four (north-west land) or eight (south-east land) supply points, by
tank and on foot (test `ochre_city_without_bridges`).

**Drive times** of a Panzer IV from every camp to its nearest supply point,
to the rondel and to its nearest bridge (both nearest by the length of the
tank's path; test `ochre_city_drive_times`, the twelve tanks of a leg drive
at once):

| camp (team) | nearest supply point | rondel | nearest bridge | camp (team) | nearest supply point | rondel | nearest bridge |
|---|---|---|---|---|---|---|---|
| west 1 (NW) | stadium 222 s | 363 s | stadium bridge 232 s | east 1 (SE) | square of the south-east 148 s | 360 s | east bridge 275 s |
| north 2 (NW) | north avenue 100 s | 254 s | north-west bridge 164 s | south 2 (SE) | square of the south 134 s | 226 s | south bridge 134 s |
| north 3 (NW) | north park 168 s | 278 s | avenue bridge 166 s | south 3 (SE) | axis south 132 s | 189 s | south bridge 57 s |
| west 2 (NW) | stadium 83 s | 233 s | stadium bridge 102 s | east 2 (SE) | sports grounds 203 s | 371 s | north-east bridge 246 s |
| north 1 (NW) | north-west bank 170 s | 305 s | north-west bridge 204 s | south 1 (SE) | square of the south-east 148 s | 336 s | east bridge 272 s |
| north 4 (NW) | sports grounds 157 s | 361 s | north-east bridge 84 s | south 4 (SE) | west bridge south 201 s | 317 s | south bridge 180 s |
| **sum** | 900 s | 1 794 s | 952 s | **sum** | 966 s | 1 799 s | 1 164 s |

All three targets: north-west 3 646 s, south-east 3 929 s (8 % more,
within the 15 % of the prompt). The rondel is equally far for both teams;
the bridges lie nearer to the north-west team (the river runs round the
north-west of the inner city), the supply points about equally near. A
first draft ran the river over the knoll of south 3 (the water climbed the
slope and the south bridge ended at a step: 4.4 km for south 2 to the south
bridge) and gave the south-east team 33 % more; the knolls of south 3 and
north 4 were moved away from the river, the camp roads of east 2 and south
4 lead to the sports grounds and through the south-west quarter.

`map-reach`: every camp reaches every supply point and every other camp by
tank and on foot (81.8 % of the land open to vehicles, 96.1 % of it in one
part; 7.8 % to infantry only: the woods' dense stands, block courts); both
roads of every camp lead into the land (test
`ochre_city_has_its_buildings_and_ways`).

**Sight** (`just map-sight ochre_city`, eye 2 m; the game's sight is 250 m
plus up to 25 % downhill): the rondel sees 4.3 ha (its streets), the axis
bridge 8.8 ha (along the river), the stadium's forecourt 15.2 ha, the park
hill's lookout 4.7 ha (its lawn: the dome's own slopes and the pines beyond
hide the rest; the inner city lies beyond the game's sight anyway), a cross
street of the south-east quarter 2.6 ha (the palazzine close it in).
Pictures: `build/ochre_city/sight/`.

**Ranges** (indirect fire 1/8; distances in m; lh+ = also the 7.5 cm pack
howitzer (1 099 m), lh = the light field howitzers from the 105 mm M2A1
(1 409 m), fh = leFH 18 (1 532 m), hum = Hummel (1 666 m), ML-20 = only
the 152 mm ML-20 (2 154 m), – = none):

| from \ to | rondel | axis br. | park hill | stadium | north av. | SE square | nearest enemy camp |
|---|---|---|---|---|---|---|---|
| park hill | 893 lh+ | 1 054 lh+ | – | 2 421 – | 1 662 hum | 1 181 lh |  |
| stadium | 1 556 hum | 1 788 ML-20 | 2 421 – | – | 1 884 ML-20 | 3 517 – |  |
| north av. | 1 476 fh | 639 lh+ | 1 662 hum | 1 884 ML-20 | – | 2 782 – |  |
| start 0 (W1) | 2 621 – | 2 535 – | 3 406 – | 1 189 lh | 2 322 – | 4 563 – | 2 676 – (start 11 S4) |
| start 1 (E1) | 2 946 – | 3 127 – | 2 135 ML-20 | 4 500 – | 3 644 – | 983 lh+ | 2 676 – (start 10 N4) |
| start 2 (N2) | 2 012 ML-20 | 1 199 lh | 2 211 – | 2 119 ML-20 | 559 lh+ | 3 303 – | 3 500 – (start 5 S3) |
| start 3 (S2) | 1 737 ML-20 | 2 507 – | 1 670 ML-20 | 2 948 – | 3 143 – | 1 549 hum | 3 500 – (start 4 N3) |
| start 4 (N3) | 2 171 – | 1 341 lh | 1 830 ML-20 | 3 000 – | 1 140 lh | 2 602 – | 2 518 – (start 7 E2) |
| start 5 (S3) | 1 574 hum | 2 460 – | 2 110 ML-20 | 2 075 ML-20 | 3 003 – | 2 581 – | 2 518 – (start 6 W2) |
| start 6 (W2) | 2 410 – | 2 677 – | 3 293 – | 895 lh+ | 2 707 – | 4 350 – | 1 749 ML-20 (start 11 S4) |
| start 7 (E2) | 2 925 – | 2 802 – | 2 032 ML-20 | 4 436 – | 3 188 – | 1 296 lh | 1 749 ML-20 (start 10 N4) |
| start 8 (N1) | 2 436 – | 1 908 ML-20 | 2 952 – | 1 732 ML-20 | 1 414 fh | 4 122 – | 3 440 – (start 11 S4) |
| start 9 (S1) | 2 446 – | 2 989 – | 1 953 ML-20 | 3 877 – | 3 612 – | 1 080 lh+ | 3 440 – (start 10 N4) |
| start 10 (N4) | 2 786 – | 2 153 ML-20 | 2 115 ML-20 | 3 931 – | 2 174 – | 2 361 – | 1 749 ML-20 (start 7 E2) |
| start 11 (S4) | 2 121 ML-20 | 2 879 – | 2 899 – | 1 710 ML-20 | 3 266 – | 3 596 – | 1 749 ML-20 (start 6 W2) |

No camp lies in range of a divisional gun from an enemy camp (the nearest
pairs, west 2 – south 4 and east 2 – north 4, are 1 749 m apart: only the
corps' ML-20 reaches); from the park hill a light howitzer reaches the
rondel, the axis bridge and the east bridgehead; test `ochre_city_ranges`.

**Destruction** (`ochre_city_shelling`): rockets bring down the north stand
of the stadium: infantry climbs through the rubble onto the field (155 m),
tanks drive round to the gate (298 m); a house of a block next to the
rondel and a palazzina of the south-east quarter fall and their streets stay
open to tanks. Path search on a copy with the inner city within 450 m of
the rondel, the stadium and the palazzine within 300 m of the square of the
south in ruins: docs/PERFORMANCE.md ("Ochre city").

**Tools.** `just ochre-city-shots <prefix>` takes the survey pictures
(top, oblique, inner city, rondel, axis bridge, stadium, park hill, S-loop,
south-east quarter and its palazzine, north, north-west and south-west
quarters, south bridge, a camp, sports grounds) into
`build/ochre_city/<prefix>/` and puts top, oblique, inner city, stadium,
park hill, loop and south-east beside the template (`compare_*.png`).
`data/scenarios/bench_ochre.toml` is the benchmark of twelve players at the
unit limit (docs/PERFORMANCE.md, "Ochre city"). `LAN_MAP=ochre_city
LAN_CLIENTS=3 LAN_COMPUTERS=8 LAN_MISSION= just lan-selftest` fills the
twelve slots of the lobby with four instances and eight computers and
passes (docs/LAN.md).

#### `height_steps` ("Höhenstufen", prompt 149)

A small winter map after the **user's description** of a template picture
("Alpenpass – Höhenstufen, 4 Spieler"; the picture itself was not in
`docs/.vorlagen/hoehenstufen/` when the map was built, so it follows the
description and the layout of prompt 149 alone): a snowy pass basin with
**three clearly separate levels**, for four players, **2 against 2 west
against east** (1v1 south-west against south-east), **1.2 km × 1.0 km**,
biome `winter` with the look `rock` (`winter_rock.tres`: the winter preset
with the mountain look at full strength, grey rock walls with strata;
presentation only), clear. **Mirror-symmetric** (`mirror = "west"`, axis
x = 1 m): the west half is drawn, starts, markers, waterfalls and the two
tunnels are listed for both halves (image (2 − x, y)). The sketch is
written by a design script (`build/height_steps/design/`, not in the
repository: polygons densified so the corner rounding of mesas stays
small, serpentines and stair paths with rounded hairpins, the brook's
levels from its depths below the estimated valley floor) and is edited
like any other. Heights below count from the valley floor at the village
(24.9 m; a broad 20 m lift keeps everything above 0 m, a second broad hill
lets the basin fall gently to the south: +5 m at the north foot of the
summit, −3 m at the south edge).

| Level | Height | What |
|---|---|---|
| 1 – valley | 0 m (−3 to +7, the brook's bed to −8) | village, mine, bridges, the valley road (10 m) and the roads to the camps, the summit road (9 m), the corridor north of the plateaus |
| 2 – plateaus | +25 m | west and east plateau, top about 245 × 160 m, ruins |
| 3 – summit | +48 m | top about 200 × 170 m on the axis, fortress and gun position |
| camps | +11 / +18 m | four rock pulpits of 12 m in the corners (the north ones on the higher north of the basin) |
| frame | +72 m, peaks to about +110 m | rock massifs round the basin, closed to everybody |

**The frame** is one `[[mesa]]` of 72 m (a horseshoe open to the south)
with `over` (prompt 149): the plateaus, the pulpits and the summit run on
under it and the frame's walls stand on them, without steps on its top or
trenches at its foot; seven peaks a side (35–45 m) on it and conifers with
crags (none on the walls, `max_grade`). Its peninsula north of each
plateau is the rock flank over the tunnel.

**Plateaus** (`[[mesa]] plateau_w` 24 m and its image; rock walls of
talus and cliff, rough 3 m): the west plateau about (−445 … −196,
−190 … −26), the frame's wall on its west side, the rock ridge over the
tunnel along its north side. **Three ways for vehicles**: a **serpentine**
from the valley road at its south-east (`ramp_paths_m`, two legs and a
hairpin cut into the south face as a ledge, 310 m at 7.8 %, foot
(−166, 38)), a **ramp** at the north-east corner to the summit road (20 %,
foot (−112, −165)) and a ramp at the south-west to the tunnel road (20 %,
foot (−420, 58)); and a **climb for infantry** up the east wall from the
village (`climbs_m`, 38 %, boulders, log steps). The template's "ascent
from the north-west camp over the north rim" is not built: the north rim
carries the ridge over the tunnel (one level per place, prompt 148), so
the north-west camp reaches the plateau over the summit road and the
north-east ramp. On the top two ruined stone houses, a ruined barn, four
pieces of broken wall, a stand of conifers and loose trees; supply point
in the middle.

**Summit** (`[[mesa]] summit`, 42 m over its base, +48 m): its top runs
north to the frame (y −471 … −295, x −100 … 100 beside the serpentines).
The **fortress** (`[[castle_ruin]] intact`: ten round towers, the two on
the axis their own image, the wall walk, a gate on the west and on the east
side towards the serpentines, a hall on each side of the court, two parked
trucks; the gate edges are 67 m, so that a 20 m wall piece stands between
tower and gate – on a shorter edge the wall pieces closed the passage) and
the **gun position** before it on the south terrace (`[[works]] battery`:
four sandbag pits, parked guns, two trench sections, facing the valley).
**Two serpentines** (`ramp_paths_m` with `ledges`, 20 m bed, three legs
along the west flank 44 m apart joined by hairpins of 22 m radius, 450 m at
9.3 %; the east one is the image), foot at (−262, −306) on the summit
road. **Two stair paths for infantry** up the south wall on both sides of
the waterfall (`climb_paths_m`, prompt 149: 189 m at 22 %, 16 m bed, a
hairpin of 15 m radius, boulders 28 m from the foot and 12 m from the top,
log steps; foot (−22, −252)).

**Tunnels** (`[[tunnel]]` road, 6 m, 4.5 m clearance): under the rock
flank of each plateau from the **south-west portal** (−478, 52) (facing
south, on the road from the south-west camp) north under the frame's wall,
two bends of 45°, east under the ridge north of the plateau to the **north
portal** (−215, −208) (facing east, at the summit road beside the plateau's
north-east corner and the serpentine's foot); 509 m, sole 25.6 → 28.3 m
(0.5 %), portal heights given (`portal_heights_m`). The template's straight
tunnel "under the plateau" from (−500, 20) to (−210, −270) would have run
under the plateau's top, which one level per place forbids (prompt 148);
the plateau is correspondingly narrower (245 × 160 m instead of 300 ×
220 m). A 90° bend in the 6 m bore stopped a Jagdtiger (drive test): the
bends are 45° each.

**Brook** (`[[river]] levels_m`, prompt 149): 14 m wide on the axis from a
pool cut into the summit's south wall (the water reaches the cliff, so
nobody passes between pool and wall) to a split at y ≈ 185; two arms of
12 m round the mine's knoll to the south edge at x = ±266. Water level
from its depth below the valley floor (1–3.4 m, never rising
downstream): **waterfalls** (`[[waterfall]]` ribbons) from the summit's
top into the pool (about 45 m), at y −110 and y 90 (about 1.6 m each) and on
each arm at (−223, 416) (about 2 m); bed down to about −8 m at the south
edge. Deep in the middle: **only bridges carry vehicles**: the upper
bridge of the summit road (1, −199) and the village bridge (1, 9) (stone,
`Arch2`), the mine road's bridges over the arms (−164 / 166, 333)
(`Arch3`); a **timber footbridge** (1, 149) with hedgehogs at both ends and
**two stepping stones** for infantry (`[[crossing]] ford infantry_only`,
prompt 149): above the village (1, −151) and on each arm below the mine
(−198 / 200, 374).

**Valley**: the **village** on both banks at the village bridge, a paved
square, six houses a side (stone, farm and log houses, a barn), woodpiles;
the **church** stands on the west bank, the east bank has the town hall in
its place (`[[unmirrored]] kind = "objects"`: a single church cannot stand
on the axis, where the brook runs). The **mine** on its knoll (a 95 m bump
of 8 m, +6 m): the headframe (`env_mine_headframe`) on the axis, a mine hall,
a spoil heap and two sheds a side. **Camps** on the pulpits (starts
(−480, −355) and (−480, 315), 60 m flat, `blend_m` 4 so the walls stay):
tents, crates, an ammunition dump; a stone watch tower (`env_tower_coast`)
at the north-west camp stands in for the template's wooden one (a new
model would change the golden hashes) [open]. Each pulpit has **two
ledges** (110–117 m, 10–11 %): north-west east → serpentine, south → the
corridor; south-west east → valley and mine roads, north → tunnel road.
Conifer stands in the valley margins and on the plateau, loose conifers,
rocks at the frame's foot; **deep snow** (`snow`, 60 % speed) in blotches
off the ways (`[[paint]]` with noise, 45 %).

**Supply points** (five): the village bridge (on the deck; units on both
banks within 25 m count), the mine, the west and east plateau, the
fortress court.

**Drive test** (`height_steps_drive_test`, simulation, nothing else moves;
seconds per leg):

| Who | Route | Times |
|---|---|---|
| Jagdtiger | summit: foot → half the west serpentine → fortress court → down the east serpentine | 44, 72, 102 s |
| Jagdtiger | west plateau: up the serpentine (half, top), down/up the north-east ramp, down/up the south-west ramp, down the serpentine | 28 + 67, 38 / 50, 47 / 56, 61 + 25 s |
| Jagdtiger | north-west camp: up the east ledge, down/up the south ledge, down the east ledge | 42, 33 / 37, 37 s |
| Jagdtiger | south-west camp: the same | 48, 44 / 43, 44 s |
| Jagdtiger | west tunnel: south portal → north portal and back (through the bore) | 53 / 51 s |
| Jagdtiger | the same with the tunnel blown (round over the valley and the summit road) | 126 s (the tunnel saves 73 s of 126) |
| Sd.Kfz. 251 with leFH 18 | up the west serpentine into the fortress, down, through the tunnel, up the plateau's serpentine | 43 + 71, 97, 11 + 49, 70, 29 + 66 s |
| rifle squad | up the stair path (half, top), down; up and down the plateau's climb; over the upper stepping stones, the footbridge, the arm's stepping stones | 59 + 59, 64; 67 / 50; 23, 11, 18 s |

`height_steps_ways` (path grid of a Jagdtiger and a rifle squad): with any
one vehicle way closed (each serpentine, ramp, ledge, also the images),
with each tunnel and both collapsed, and with each bridge down, every start
reaches every start and supply point by tank (a supply point on a bridge
that is down is left out); with every vehicle way onto the summit and the
west plateau shut no tank gets up, infantry does (stair paths, climb); with
every bridge down and the summit's serpentines shut tanks cannot cross the
brook or reach the mine, infantry can (stepping stones); every vehicle way
under 13 %. `height_steps_is_mirror_symmetric`: heights, terrain, objects,
starts, markers, open path cells and path costs, and the tunnels.

**Sight** (`just map-sight height_steps`; picture
`--only=height_summit_south_rim,height_summit_rim_w,height_plateau_east_rim_w,height_plateau_south_rim_w,view_village_w,view_portal_sw_w,view_camp_sw_w`,
`build/height_steps/sight/`). The game's sight is 250 m (1/8 of 2 km) plus
up to 25 % downhill:

| Point | Sees | of it 20 m or more below | Farthest |
|---|---|---|---|
| summit, south rim (axis) | 11.3 ha | 8.9 ha | 283 m |
| summit, rim 20 m west of the waterfall | 6.2 ha | 3.8 ha | 279 m |
| gun position (36 m back from the rim) | 1.6 ha | 0 | 185 m |
| plateau, east rim (over the village) | 7.7 ha | 4.9 ha | 255 m |
| plateau, south rim | 10.8 ha | 6.5 ha | 260 m |
| plateau, supply point (middle) | 2.8 ha | 0 | 220 m |
| village square | 10.9 ha | 0 | 250 m |
| tunnel, south-west portal | 6.8 ha | 0 | 250 m |
| south-west camp | 4.9 ha | 0 | 250 m |

The height's advantage is the **sight from the rim**: the summit's rim sees
the upper valley, the village and the plateaus' faces, the most ground
below it of all points; the plateau rims see the valley before them. A
point back on a flat top sees only the top (the rim hides the slope below,
as on every flat height): the gun position on its terrace is covered from
the valley and needs an observer at the rim [the rule carries the
statement only for the rim]. The sides differ by up to 0.4 ha (8 m vision
cells, as on the other symmetric maps).

**Ranges** (indirect fire, game range = real × 1/8, `just map-sight`):

| From | Targets, distance | Reached by (of 31 weapons) |
|---|---|---|
| summit, gun position | village 346 m, plateaus 395 m, mine 586 m, arm bridges 690 m, stepping stones on the arms 737 m, south camps 809 m | 25, 23, 20, 18, 17, 14 |
| a plateau | village 341 m, summit 431 m, mine 479 m, the other plateau 642 m, the far arm bridge 657 m, the enemy camps 840 / 905 m | 25, 23, 22, 18, 18, 14 / 13 |
| village bridge | mine 240 m, plateaus 341 m, summit 402 m, camps 570 / 604 m | 27, 25, 23, 20 / 18 |
| a south camp | the enemy camps 962 / 1 172 m | 13 / 10 (from the sFH 13 Lorraine and the leFH 18) |

On a map this size **nearly every gun reaches everything** from anywhere:
the farthest pair of points (opposite camps) is 1 172 m apart, every field
howitzer of the catalog reaches 1 334–2 154 m; from the summit everything
lies within 809 m (14 weapons, from the Panzerwerfer 42 on). The height
adds no range (no such rule); its advantage is the sight for observers.

**Camera** (`just camera-check-shots build/height_steps/camera
--map=height_steps --spots=-250,20;-478,82;-20,-40;-436,30;-470,160`,
prompt 149): own units under the plateau's south wall, in the south-west
portal's forecourt under the 72 m frame, on the brook bank in the
village, among the rocks at the frame's foot and on the road under the
frame's west wall, each seen from 30, 80, 220 and 600 m and every quarter
turn with the hidden-unit silhouettes on: every unit was picked at its
drawn position in all 16 views (80 of 80); under trees they show as
silhouettes. Pictures (not in the repository): `build/height_steps/camera/`.

Checks: `just map-check height_steps` passes (0 errors, 0 warnings,
367 ms); `just map-reach height_steps`: 66.7 % of the land open to vehicles
and infantry, 7.9 % to infantry only (woods, stair paths, climbs, stepping
stones), 23.4 % to nobody (walls, the frame), every start, supply point and
marker in the main part; path lengths from the starts to the supply points
the same for both sides (south camps 637–1 581 m, north camps 762–995 m);
all tunnels collapsed: everything still in the main part. Pictures: `just
height-steps-shots <prefix>` (top, oblique, the levels from the valley, the
west half, the summit and its serpentine, the plateau and its serpentine,
the village, the source waterfall, the mine, both portals, both west
camps). AI and frame rate: [AI.md](AI.md#height-steps-prompt-149),
[PERFORMANCE.md](PERFORMANCE.md#height-steps-prompt-149).

#### `snow_pass` ("Schneepass", prompt 150)

A high mountain map after a template picture (`docs/.vorlagen/schneepass/`,
not in the repository: an AI-made, invented picture of a snowy pass with
twelve camps; its title box says 4 × 4 km, the picture is wider than high,
its scale bar does not fit and was ignored): **twelve players, 6 against 6
west against east**, **6.0 km × 4.0 km**, biome `winter` without a look
(the mountain look and the alpine snow line of the winter biome start by
themselves above 120 m of relief), clear. **Not symmetric**, both sides get
the same inventory (an own tunnel and pass, three valleys round their
camps, two nearby targets, a contested height). Almost everything is rock:
**23 % of the land is open to vehicles** (main part 98 % of it), 1 % more
to infantry. The sketch is written by a design script
(`build/snow_pass/design/`, not in the repository: the valleys as control
points with floor width and level, serpentines and stair paths with
rounded hairpins of a given grade, an overlap check of ramps, climbs and
tunnel bores, the portal heights from the ground beside each portal) and is
edited like any other. Heights count from the village floor (100 m on the
map).

| Level | Height | What |
|---|---|---|
| gorge | water −28 … −50 m | the mountain river east and south of the basin, banded cliffs, four falls |
| lower valley | water −62 … −68 m | the river's open course in the south-west: stone bridge, small bridge, the camp beyond the river |
| basin | 0 m | the village round its church, the basin's south part to the gorge's rim |
| valleys and camps | −65 … +82 m | the west and east valleys round the camps (+28 … +80), the north, sawmill, works, south-west, south-east and south valleys |
| passes and heights | +95 … +165 m | corridors over the saddles of the west (+135), north (+140), east (+138) and south pass (+110); the monastery (+165), the fortress (+100) |
| range | +170 m and up, summits to +400 m | rock cones of 66–125 m every 64 m over a plain at +170 m (`[range]`), eighteen big summits; closed to everybody |

**Valleys** are `[[canyon]]` branches cut into the plain (prompt 146) with
even walls (prompt 150): a foot of 60 m at 75 % (snow, forest below the
tree line at +90 m) and rock at 130 % above it, rising until they meet the
range; side valleys leave their parent level (no step at the junction:
the design script gives a branch's first point the parent's level and keeps
it flat beyond the parent's floor). The **gorge** is a branch with the
banded cliffs of prompt 146 and a floor narrower than the river, so its
walls rise straight from the water; the river (`[[river]] levels_m deep`,
44–48 m) is deep to its edges (nobody wades, nobody walks along it) and
falls at four steps (`[[waterfall]]` ribbons and rapids): 36 m below the
source bridge, 36 m above the north viaduct, 5.5 m under the south viaduct,
10 m where it leaves the gorge. Its course: from a pool under the
north-east massif (1430, −1200) past the source bridge (1120, −1035), north
to south under the north viaduct (960, −470), past the basin's east side,
under the south viaduct (730, 260), west along the fortress's knoll and
out of the gorge at (−650, 760), through the lower valley past the stone
bridge (−880, 862) and the small bridge (−1800, 1460) to the south edge.

**Crossings** (five): the **north and south viaduct**, each one 120 m steel
arch (`steel_arch` `Arch120`, prompt 115: the template's masonry arches
over a 30–50 m gorge have no model that carries a deck; a steel arch has,
and the masonry viaduct of prompt 141 is scenery) high over the gorge,
which is 70–90 m wide at their axes; the **stone bridge** and the **small
bridge** (`stone`) over the lower valley; the **source bridge** (`stone`)
below the source. With both viaducts down the land is still one: the
stone and small bridge in the south-west and, around the source, the
north (the monastery's corridor between the north-west and the north-east
camp) – the "crossings at the source and the lower course". With every
tunnel collapsed and every bridge down each camp still reaches eight of
the nine supply points (all but the north viaduct's west head; test).

**Tunnels** (`[[tunnel]]` road, single lane, under the range or a wall,
never under a floor; one level per place, prompt 148): the **west tunnel**
(−1930, −238) ↔ (−1028, 126), 973 m, from the arm of the west valley to
the basin's west arm; the **north tunnel** (−334, −790) ↔ (451, −698),
790 m, from the north valley to the north-east bay (the north viaduct's
west head); the **east tunnel** (1283, −376) ↔ (2075, −499), 801 m, from
the north viaduct's east head to the east valley; the **south tunnel**
(−477, 985) ↔ (728, 955), 1 205 m, south of the fortress's knoll from the
south-west valley (stone bridge) to the south-east valley (south viaduct).
The template's portals (two in the west massif, one at the north viaduct,
one in the north-east) became the west tunnel's two, the north tunnel's
north-east one and the east tunnel; the south tunnel is the prompt's.
Its first plan ran under the fortress's knoll, which one level per place
forbids; it runs south of it between the knoll and the south pass.

**Passes** (corridors over saddles, the climb from the valleys in
**serpentines**: `[[canyon_ramp]]` cut into the valley's wall as ledges,
12 %, 26 m beds, legs 44–56 m apart, hairpins of 22–28 m; in the first
draft 34 m apart and 18 m wide a Jagdtiger gave up at a hairpin (stalled,
three replans)): the **west pass** over (−1500, −650) (+135 m; from the
west valley up two legs, down four into the basin's north-west corner),
bypass of the west tunnel, with the **mountain house** (three log houses,
supply point) on its corridor; the **north pass** from the north-west
valley up the corridor's floor (12 %) to the saddle (−650, −1120) (+140 m)
and down three legs into the north valley; the **east pass** over
(1760, −920) (+138 m; three legs up from the east bank, two down into the
east valley), bypass of the east tunnel, with the **weather house** (a
stone house with a lookout tower and two masts; the template's dome of a
radar station or a modern observatory does not belong to 1944); the
**south pass** over (−100, 1150) (+110 m; four legs from the south-west
valley, two to the south-east valley), bypass of the south tunnel.

**Heights**: the **monastery** on its spur (−20, −1470) (+165 m: the
baroque church, a hall, two stone houses, a ring wall, a gun position)
reached along the corridor from the north pass's saddle and up three legs
from the north-east valley's corridor; the **fortress** on its knoll over
the gorge (+100 m, the shelf from (−480, 850) to (560, 760); the intact
fortress of prompt 141 with towers, wall walk, gate to the west, hall and
chapel, a gun terrace east of it) reached by two serpentines from the
south-east valley (one north, one east of the south tunnel's portal: the
south-west valley's end is taken by the tunnel's portal and the south
pass); the mountain and weather house on their passes. Each height has a
**stair path for infantry** (`[[canyon_ramp]] climb`, 16–20 m beds,
12–26 %): the monastery from the north valley, the mountain house from
the west valley north of the west tunnel's approach (its first place, in
the approach's arm, slowed the tanks bound for the tunnel), the weather house from the east bank, the
fortress from the south-west valley (two hairpins of 25 m). **Notches**
(a 70 × 120 m level in the range with a stair path up each side, boulders
at both ends): west (basin ↔ west valley, +95 m), south-west
(sawmill ↔ the descent to the stone bridge, +80 m), east (east bank ↔
works, +70 m), south-east (works ↔ south valley, +75 m). Infantry crosses
each; vehicles get onto none (test).

**Basin and buildings**: the **village** round its church and square in
the basin's west (supply point (−290, −60)), twenty houses (stone, farm and
log houses, barns; five of them damaged or burnt out), hay ricks, woodpiles,
carts, fences; the basin reaches south to the gorge's rim, so the fortress
looks across it. The **works** in the east valley (1620, 220) (two mine
halls, a warehouse, a concrete hall, the tall chimney, a water tank, a
siding as scenery, crates, barrels, lorries); the **sawmill** in the west
(−2220, 470) (sheds, a log house, a barn, logs and timber stacks); twelve
**camps** on clearings (tents, barracks, dumps, crates, a lorry). Forest:
strips along the edges of the wider valley floors, conifers on the
mountain sides below the tree line at +90 m (`[[wood]] min_grade
max_height_m`), loose conifers; rock outcrops with a few stunted conifers
on the range; deep snow in
blotches over the floors (60 % speed).

**Starts and supply points**: even players west, odd east, each pair the
opposite camps: 0 / 1 the west and east edge camps by the sawmill and the
works, 2 / 3 the next ones north, 4 / 5 the north-west and north-east
corner, 6 / 7 the south-west and south-east camp, 8 / 9 the northern
camps, 10 / 11 the southern ones (the west one beyond the river by the
small bridge). The two inner east camps lie at x = 1380 like the west
ones (the template's 1000; balance, below). Nine supply points: the
village, the north viaduct (its west head), the south viaduct (its east
head), the monastery, the fortress, the mountain house, the weather
house, the works, the sawmill. Units per player: the limit of prompt 143
(80; the base matches' limit already).

| Camp | Player | Team | Position |
|---|---|---|---|
| west edge, by the sawmill | 0 | west | (−2660, 420) |
| east edge, by the works | 1 | east | (2720, 420) |
| west edge north | 2 | west | (−2700, −540) |
| east edge north | 3 | east | (2680, −580) |
| north-west corner | 4 | west | (−2400, −1500) |
| north-east corner | 5 | east | (2460, −1600) |
| south-west | 6 | west | (−2420, 1260) |
| south-east | 7 | east | (2440, 1240) |
| north (west) | 8 | west | (−1380, −1680) |
| north (east) | 9 | east | (1380, −1660) |
| south, beyond the river | 10 | west | (−1360, 1320) |
| south (east) | 11 | east | (1380, 1330) |

**Drive test** (`snow_pass_drive_test`, `_tunnels_against_the_ways_round`,
`_towing_and_infantry`; Jagdtiger, the heaviest tank, fits the tunnels;
seconds):

| Way | Up / over | Down / back |
|---|---|---|
| west pass: west serpentine to the mountain house, east serpentine | 197 / 287 | 235 / 160 |
| north pass: corridor to the saddle, serpentine | 91 / 193 | 153 |
| monastery: along the corridor, its east serpentine | 82 / 177 | 142 |
| east pass: west serpentine to the weather house, east serpentine | 181 / 173 | 149 / 138 |
| south pass: west serpentine, east serpentine | 255 / 207 | 176 / 197 |
| fortress: north serpentine, east serpentine | 325 / 298 | 260 / 281 |
| north viaduct / south viaduct | 14 / 16 | 13 |
| half-track with leFH 18: up the west pass, down into the basin, through the west tunnel; up the fortress's east serpentine | 188, 225, 101; 291 | |
| rifle squad: stair paths to the monastery, mountain house, weather house, fortress | 321, 348, 338, 422 | |
| rifle squad over the notches west, south-west, east, south-east (up and down the other side) | 291 + 321, 199 + 168, 180 + 80, 203 + 193 | 339 + 230, 232 + 180, 138 + 120, 224 + 168 |

**Tunnel against the way round** (Jagdtiger from portal to portal, then
the same with that tunnel blown): west 129 s against 673 s over the west
pass (5.2 times), north 94 s against 669 s (7.1 times; round over the
south viaduct, the works and the east tunnel), east 104 s against 530 s
over the east pass (5.1 times), south 133 s against 484 s over the south
pass (3.6 times). The prompt asked for two to four times: portal to portal
three of the four ways round take longer (the tunnels are short, flat and
paved, the passes climb 100 m in serpentines) [open; from a camp the
difference is smaller].

**Balance** (`snow_pass_drive_times_of_both_teams`, a Panzer IV from every
camp to its nearest supply point, to the village and to its own end of the
nearest viaduct): **west 5 969 s, east 5 217 s (14.4 %)**. The river and both
viaducts lie in the east third of the map (template), so the east camps
are 1.5–2 km from the viaducts and the west ones 3 km: to the viaducts the
west needs 2 557 s against 1 479 s. Moved for it (decisions): the village's
supply point to the square in the village's west, the works and the
sawmill 300 m towards their camps, the mountain house 300 m west on its
corridor, the two inner east camps to x = 1380 (the west ones' distance
from the middle).

**Sight** (`just map-sight snow_pass`): from the fortress's rim over the
gorge an observer sees 12–17 ha, 9 ha of it 20 m or more below (the
basin's south part, the gorge, the south viaduct); from the decks of the
viaducts 14–18 ha (2–3 ha below); the village square 14 ha; the portals
6–16 ha (a tunnel's forecourt lies in its valley); the saddle of the west
pass 14 ha. The monastery, the mountain house and the weather house see
9–16 ha of their corridors and none of the valleys below: the range round
them is higher than they are and the serpentines' cuts stand between their
rims and the valleys [open: they watch their passes, not the valleys]. A
gun 40 m behind a rim (the fortress's terrace) sees nothing below: the
observer stands at the rim (as on `height_steps`).

**Ranges** (indirect 1/8, `snow_pass_ranges`): no divisional gun (up to the
Hummel, 1 666 m) reaches a camp of the other team (the closest camps are
2 740 m apart); from the fortress's terrace a light field howitzer (105 mm
M2A1, 1 409 m) reaches the village (944 m) and the south viaduct (684 m).

| From | village | north viaduct | south viaduct | west tunnel W / E | north tunnel N-valley / NE | east tunnel W / E | south tunnel W / E |
|---|---|---|---|---|---|---|---|
| monastery | 1 392 | 1 444 | 1 897 | 2 199 / 1 811 | 695 / 951 | 1 732 / 2 405 | 2 458 / 2 546 |
| mountain house | 1 544 | 2 669 | 2 609 | 511 / 1 083 | 1 340 / 2 181 | 2 970 / 3 810 | 2 057 / 2 957 |
| weather house | 2 021 | 718 | 1 393 | 3 579 / 2 753 | 1 935 / 1 100 | 574 / 637 | 2 772 / 1 978 |
| fortress terrace | 944 | 1 404 | 684 | 2 396 / 1 365 | 1 633 / 1 445 | 1 501 / 2 244 | 781 / 574 |

**Camera** (`just camera-check-shots build/snow_pass/camera
--map=snow_pass --spots=-1480,-56;-2600,-640;-2210,480;-760,110;-2420,1150;125,970`):
own units in the west tunnel (two: one sent there, one passing through on
its way to the basin; 230 m of rock over them), in the south tunnel (240 m),
at the foot of the west valley's wall, in the sawmill's valley and in the
south-west valley, each seen from 30, 80, 220 and 600 m and every quarter
turn: picked in all 96 views, the ones in a tunnel at their marker, which
reads on the snow from 30 m to 600 m (a cyan dot on the dashed tunnel line
at 600 m). The first run showed the camera inside the rock over a tunnel
(its ground was the bore's sole) and units in a tunnel picked only deep
below their marker; both fixed in prompt 150 (ARCHITECTURE.md, "Tunnels").
Pictures (not in the repository): `build/snow_pass/camera/`,
`build/snow_pass/stage4/camera_spot*.jpg`.

**Checks**: `just map-check snow_pass` 0 errors, 0 warnings; `just
map-reach snow_pass`: 23.2 % of the land for vehicles and infantry, 1.1 %
for infantry only, every start and marker in the main part (notch tops for
infantry only), with all four tunnels collapsed every start and supply
point still in the main part. Generating takes about 12 s (release).
Pictures: `just snow-pass-shots <prefix>` (top, oblique, basin, gorge, both
viaducts, the falls, the four heights, the west and east pass, the west and
north tunnel, the west and east half, the lower valley, the works, a camp)
into `build/snow_pass/<prefix>/`, with top, oblique, basin, gorge, west and
east beside the template (`compare_*.png`).
`data/scenarios/bench_snow_pass.toml` is the benchmark of twelve armies.
`LAN_MAP=snow_pass LAN_CLIENTS=3 LAN_COMPUTERS=8 LAN_MISSION= just
lan-selftest` fills the twelve slots of the lobby with four instances and
eight computers and passes (docs/LAN.md).
AI and frame rate: [AI.md](AI.md#snow-pass-prompt-150),
[PERFORMANCE.md](PERFORMANCE.md#snow-pass-prompt-150).

#### `polder_small` ("Polder (klein)", prompt 151)

A small Dutch polder land for four players after the small map (bottom
right) of the template sheet `docs/.vorlagen/polder/polder.webp` and the
user's figures (1 × 1 km, 2 against 2 west against east, quick fights for
few, hard fought crossings; the sheet's scale bars are ignored).
Mirror-symmetric about x = 1 m (`mirror = "west"`, test
`polder_small_is_mirror_symmetric`). Written by a design script
(`build/polder_small/design/design.py`, not in the repository) into
`data/map_sketches/polder_small.toml`. The polder, the island and the
canals use the building blocks of prompt 151 (above): `[[canal]]`,
`[[dike]]`, `[[polder]]`, `[[gable_row]]`, `[[crossing]] kind = "lock"` /
`"weir"`.

| What | Where | Height |
|---|---|---|
| polders | everything outside the canals and the island: strips of 28–48 × 180–330 m between ditches, north of the cross dike along north–south, south of it along west–east | 0 m (±0.15) |
| canals | the ring canal round the island (30 m, centre line 175 m from the middle), the main canal on the axis from the north edge to the ring and from the ring to the south edge (36 m) | water 1 m, bed 0.18 m at the walls, −1.6 m in the middle |
| dikes | both banks of the main canal and outside the ring canal (crown 6 m with a track, 1 : 3), the cross dike (−490, −60) – (−212, −60) before the west bridge | crowns 4 m |
| island | a round mound (warft) with a quay all round, the brick church on the square (1, −18), a main street from bridge to bridge, the north and south lane, a ring lane (radius 106 m), the quay track (147 m); 30 gabled houses in rows (main street north side, the north-west arc of the ring lane, the north lane) and 16 stepped-gable village houses, gardens | 1.8 m |

**Crossings (four, no more):** the west and the east stone bridge onto
the island (`env_bridge_stone` `Arch3`, 30 m; the ring canal narrowed to
21 m there, deck 2 m over the bank: 3.6 m), the **north lock** (1, −331)
and the **south weir** (1, 329) over the main canal (single lane, 10 t).
Tanks and everything over 10 t cross from west to east only **through the
town**; infantry, trucks, half-tracks and light tanks (Panzer II, 8.9 t)
can flank over lock and weir. With both stone bridges down nobody reaches
the island; every other target stays in reach of infantry and light
vehicles over lock and weir (test `polder_small_ways`).

**Landmarks:** per side the polder farm (`env_farm_polder`, (−330, −250)),
the windmill (`env_windmill`, (−300, 206), its supply point beside it at
(−300, 232)), a polder mill at the foot of the main canal's dike
(−64, −425), the steam pumping station (−68, 432), the reed corner
(−440, 440: tall grass, mud and open water in blotches, puddles, birches);
a large open field north (grain, 150 × 198 m) and south (green) on each
side for tank formations; willows on the ditches, cattle fences along some
meadows, tree rows at the outer feet of the dikes and along the camps'
roads, tents and trucks in the camps.

**Starts:** team 0 west (player 0 north-west (−380, −380), player 2
south-west (−380, 360)), team 1 east (1 north-east, 3 south-east: the
images); 1v1 player 0 against 1. **Supply points (five):** the church
square (1, 26), the lock (1, −331), the weir (1, 329), the two windmills.
Ways: an avenue from each camp to its bridge (over the cross dike on a
ramp), tracks from the camps over the dikes to lock and weir, field
tracks to farm, mill and the island's edge.

`just map-check` 0 errors, 0 warnings; `just map-reach`: land 0.95 km²,
open to vehicles 93.8 %, infantry only 2.7 % (the berms beside the canal
walls), nobody 3.5 % (canal walls, buildings). Path lengths (Panzer IV,
loads ignored / infantry) from the north-west camp: church square 695 /
678 m, lock 485 / 450 m, weir 904 / 891 m, own windmill 729 / 696 m, the
enemy's windmill 1 189 / 1 156 m (through the town); the images are equal
(the lock and weir points lie on their 10 t decks: a tank's way ends at
the nearer end, picked by a tie between the two ends).

**Dikes and sight** (`just map-sight polder_small`, eye 2 m; picture
`build/polder_small/stage4/sight/`; the game's sight is 250 m):

| Point | Sees | What it shows |
|---|---|---|
| crown of the main canal's west dike (−30, −230), 4 m | 14.4 ha | over the canal and the east dike into the east polder (`height_polder_e` in sight), but not the polder right behind the east dike (`height_behind_dike_e`, 17 m behind its foot) |
| in the polder 17 m behind the west dike's foot (−62, −230) | 8.7 ha | only its own side: the dike hides it from the east and the east from it |
| open polder (−150, −200) | 11.4 ha | both dike crowns (a vehicle on a crown stands free), not the ground behind the far dike |
| crown of the cross dike (−300, −60) | 16.6 ha | the west bridge, the farm, the open field north of it |
| west bridge deck (−175, 1), 4 m | 12.9 ha | the cross dike and the ring dike's crown, the bridgehead |
| church square (1, 26) | 3.5 ha | the town's houses and gardens close it in |
| windmill supply point | 15.6 ha | the open south field |

The rule "seeing farther downhill" (from 20 m of drop) plays no part
(relief 5.6 m). From a crown one sees and shoots over the polder's low
cover (fields, fences, ditches); the willows and tree rows form forest
cells where two trees share an 8 m cell.

**Ranges** (indirect fire, game range = real × 1/8, 31 weapons of the
catalog, the minimum ranges of `data/indirect.toml`):

| From | Targets, distance | Reached by (of 31) |
|---|---|---|
| north-west camp | west bridge 433 m, lock 384 m, church square 557 m, east bridge 675 m, weir 805 m, east windmill 899 m, north-east camp 762 m, south-east camp 1 062 m | 23, 23, 20, 18, 14, 13, 16, 13 |
| south-west camp | west bridge 413 m, weir 382 m, church square 507 m, lock 789 m, east windmill 699 m, south-east camp 762 m, north-east camp 1 062 m | 23, 23, 21, 14, 18, 16, 13 |
| church square | the bridges 178 m, lock 357 m, weir 303 m, a windmill 351 m, the camps 507 / 557 m | 27, 25, 26, 25, 21 / 20 |
| crown of the main canal's dike (north) | lock 106 m, east bridge 310 m, church square 258 m, north-east camp 438 m | 16, 26, 27, 23 |
| cross dike | west bridge 139 m, church square 313 m, east bridge 481 m, enemy camps 753 / 801 m | 20, 26, 22, 17, 14 |

On a 1 km map every target lies in range of most guns, also the enemy
camps (16 of 31 weapons reach the camp across the map): the map is made
for quick fights, and the dikes, not the distance, give cover.

**Bridge test in the game** (trailer scene `data/trailer/polder_bridge.toml`,
`just polder-small-shots ... "bridge_before bridge_after"`, pictures
`build/polder_small/stage4/survey_polder_small_bridge_*`): eight Panzer IV
drive from the west polder towards the west bridge, the bridge is blown up
(mission action `demolish`) before the head reaches it; the tanks cannot
take lock or weir (25 t) and stop on the west bank, the HUD says "Route
cut – 8 units cannot reach their target". On `canal_test` the same column
with a second bridge 400 m away plans again over it (MAPS.md, "Bridges").

#### `polder_medium` ("Polder (mittel)", prompt 152)

A Dutch polder land for eight players after the medium map (top right) of
the template sheet `docs/.vorlagen/polder/polder.webp` and the user's
figures (2 × 2 km, 4 against 4 west against east: close fights for
bridges, villages and canal crossings; the sheet's scale bars are
ignored). Mirror-symmetric about x = 1 m (`mirror = "west"`, test
`polder_medium_is_mirror_symmetric`). Written by a design script
(`build/polder_medium/design/design.py`, not in the repository) into
`data/map_sketches/polder_medium.toml`; building blocks of prompt 151.

| What | Where | Height |
|---|---|---|
| island town | a rounded octagon (ring canal's middle 298 m from the market, west and east sides straight for the bridges), brick church and market (1, −18) / (1, 28), 70 gabled houses in rows (the inner ring lane, the north and south lanes, the west lane), about 330 stepped-gable houses along the ring lanes (105, 152, 200 m), the radial lanes and the quay track, warehouses on the west quay, yards and gardens | 1.8 m (a warft), quay all round |
| canals | ring canal 35 m; main canal 40 m on the axis from the north edge to the ring and from the ring to the south edge; per side a cross canal of 20 m from the ring to the west (east) edge, S-curved, flat at its bridges | water 1 m |
| dikes | both banks of the main canal and the cross canals, outside the ring (crown 6 m with a track, 1 : 3), tree rows at their outer feet; inner dikes (3 m, a track on the crown) (−770, −306) – (−350, −320) and its image north–south | crowns 4 m, inner dikes 3 m |
| polders | per side a north and a south polder: 36 field blocks of 170–260 m, each with its own axis (strips 24–42 × 90–210 m between ditches, willows, cattle fences), groves at block corners, tree lines; an open field in each polder (plots without ditches, 390 × 318 m north, 364 × 320 m south) | 0 m |

**Crossings (fourteen):** per side the north-west (−297, −131) and
south-west (−297, 133) stone bridges onto the island (ring narrowed to
21 m) and a timber bridge onto its north side (−75, −298); the cross
canal's stone bridge (−519, 46) and timber bridge (−819, 42); on the axis
the north (1, −519) and south (1, 521) bridges (long stone bridges of
three arches, 60 m, from dike crown to dike crown), the lock (1, −851)
and the weir (1, 849). The prompt counts fourteen but lists twelve; the
two timber bridges onto the island give it an emergency way like every
polder (`prompts/done/152-*`, decisions).

**Bridge probe** (test `polder_medium_ways`, path grids of a Tiger, a
Panzer II C and a rifle squad): with any one of the 16 blowable bridges
down every camp still reaches every supply point with a Tiger. Every
polder has three crossings for heavy tanks to three other regions (island,
the polder across the main canal, the other polder of its side) and two
or three emergency ways (lock or weir, the timber bridges); the island
four heavy crossings and two timber bridges. With every stone bridge down
light vehicles and infantry still reach two supply points of the other
side (over lock and weir). In the game a column of eight Panzer IV from the
north-west polder to the north-east village takes 119 s over the north
bridge and 294 s when the bridge falls before its head (a detour of 175 s
over the island; test `polder_medium_column_before_a_blown_bridge`).

**Starts and lineups:** team 0 west (even players), team 1 east (odd
players, the images). Every lineup uses mirrored camps:

| Players | Camps (west; the east ones are their images) |
|---|---|
| 0, 1 (1v1) | north polder inner (−860, −280) |
| 2, 3 (2v2 with 0, 1) | south polder inner (−860, 300) |
| 4, 5 (3v3) | north polder corner (−850, −800) |
| 6, 7 (4v4) | south polder corner (−850, 800) |

**Supply points (nine):** the market (1, 28), the north and south bridges
(on their decks), the lock (1, −851) and the weir (1, 849), contested;
the north village (−560, −480) and the south village (−560, 500) and their
images. Villages: a street of stepped-gable and brick farm houses, a
church, back lots; farms (−380, −235), (−945, −520), (−945, 540); windmills
at the cross canal (−690, −52) and the main canal (−112, 700); a polder
mill, a pumping station, reed corners (−912, ∓912).

`just map-check` 0 errors, 0 warnings; `just map-reach`: land 3.86 km²,
open to vehicles 92.0 %, infantry only 3.4 % (berms beside canal walls),
nobody 4.6 % (canal walls, buildings). **Drive times** (Panzer IV, test
`polder_medium_drive_times`; within a team at most twice as long):

| Camp | to the market | to the nearest main canal bridge |
|---|---|---|
| 0 / 1 north inner | 100 s | 127 s (north) |
| 2 / 3 south inner | 89 s | 139 s (south) |
| 4 / 5 north corner | 157 s | 101 s (north) |
| 6 / 7 south corner | 145 s | 111 s (south) |

**Sight** (`just map-sight polder_medium`, eye 2 m; picture
`build/polder_medium/stage3/sight/`; the game's sight is 250 m):

| Point | Sees | What it shows |
|---|---|---|
| crown of the main canal's west dike (−32, −700), 4 m | 14.6 ha | over the canal into the east polder, the north bridge and the lock |
| polder 34 m behind its foot (−66, −700) | 11.0 ha | its own side only: the dike hides it from the east |
| open field (−285, −731) | 19.2 ha | the field and both dikes round it |
| beside the windmill at the cross canal | 7.2 ha | the timber bridge, the cross canal's dike |
| inner dike's crown (−560, −312), 3 m | 16.4 ha | over the polder to the island's dike and the village |
| 28 m behind the inner dike (−560, −340) | 7.8 ha | the north half of the polder only |
| north bridge's deck (`view_deck_bridge_n`), 4 m | 17.2 ha | both dikes and the polders behind them |
| market | 2.0 ha | the houses close it in |

The rule "seeing farther downhill" plays no part (relief 6.5 m). Dike
crowns and bridge decks see over the polders' low cover; the camps see
nothing of each other.

**Ranges** (indirect fire, game range = real × 1/8, 30 divisional weapons
of the catalog; test `map_sight::polder_medium_ranges` prints the table):

| From | Targets, distance (weapons of 30 that reach) |
|---|---|
| north polder inner camp (0) | market 914 m (12), north bridge 894 m (12), lock 1 033 m (12), north-west bridge 582 m (19), north-east village 1 436 m (5), enemy camps 1 716–1 954 m (0) |
| north polder corner camp (4) | lock 784 m (13), north bridge 823 m (13), market 1 124 m (9), enemy camps from 1 702 m (0) |
| inner dike's crown | north village 168 m (27), north-west bridge 319 m (25), market 656 m (17), north bridge 598 m (17), enemy camps 1 422–1 730 m (5 / 1 / 0) |
| main canal dike's crown (north) | lock 155 m (27), north bridge 184 m (27), market 729 m (16), north-east village 633 m (17), north-east corner camp 818 m (13) |
| market | the island bridges 338 m (24), north bridge 547 m (19), south bridge 493 m (21), the villages 733–757 m (15–16), camps 903–1 124 m (9–12) |

**No camp lies in range of a divisional gun from an enemy camp** (the
closest pair 1 702 m apart; the Hummel, the longest, reaches 1 666 m).
The corner camps were moved 70 m out from (−780, ∓780) for this.

#### `polder_large` ("Polder (groß)", prompt 152)

A wide Dutch polder land for twelve players after the large map (left) of
the same template sheet and the user's figures (4 × 4 km, 6 against 6:
large tank formations, several fronts, wide dike systems).
Mirror-symmetric about x = 1 m (test `polder_large_is_mirror_symmetric`).
Written by `build/polder_large/design/design.py` (not in the repository)
into `data/map_sketches/polder_large.toml`.

| What | Where | Height |
|---|---|---|
| fortress | six bastions (salients 455 m from the market, shoulders 400 m at ±12°, flank ends 360 m at ±18°), the moat 45 m round them; the rampart is the moat's inner dike (6 m, a 10 m crown with the wall walk), every bastion a platform of 6 m (a dike with a 96 m crown) with a ramp from the town's streets | town 1.8 m, ramparts and bastions 6 m |
| fortress town | market and church (1, 30) / (1, −18), the main street from the west gate, the north and south streets, ring streets at 112, 200 and 290 m, radial lanes; 158 gabled houses in rows, about 340 stepped-gable houses along the streets, the fortress hall as barracks on each side (−243, 34); a small harbour (warehouses, crates) on the moat's outer bank north-west of the north bastion | 1.8 m |
| canals | main canal 45 m on the axis from the north edge to the moat and from the moat over the lock works into the storage basin (about 560 × 460 m, low banks with reeds and trees); per side a north and a south cross canal of 25 m from the main canal to the edge (y ≈ ∓900 … ∓985), S-curved, flat at their bridges | water 1 m |
| dikes | both banks of the main canal and the cross canals (crown 4 m with a track, tree rows), the ramparts; the old dike line per side from the north to the south edge at x ≈ −1 100 (3.5 m, a road on its crown; the cross canals pass through it); sleeper dikes (2.5 m, tracks) in the middle polder: two north–south at x ≈ −1 405, two short ones west–east at (−700 … −560, ∓770) north and south of the large field | 4 / 3.5 / 2.5 m |
| polders | three a side: 117 field blocks of 200–300 m (strips 26–46 × 100–240 m between ditches), groves; open fields: north and south 700 × 490 m, middle 540 × 1 000 m before the fortress (plots without ditches; the country road and the gate road cross them) | 0 m |
| works (north, both banks) | power station blocks with their chimneys by the canal, concrete halls, warehouses, a water tower, a yard; the works' timber bridge (1, −1519) | 0 m |
| lock works (south) | lock (1, 1461), weir (1, 1529), pumping stations, then the basin | 0 m |

**Crossings (21):** over the main canal four long stone bridges (three
arches, 60 m, crown to crown) at y = −1151, −651, 649, 1149, the works'
timber bridge (1, −1519) and the lock works' lock (1, 1461) and weir
(1, 1529) as emergency ways; the fortress's west gate (−395, 1; stone
bridge over the moat, gate house on the rampart's crown) and its image;
four posterns (long footbridges for infantry, hedgehogs at both ends) at
the north-west (−195, −343) and south-west (−195, 343) curtains and their
images; per cross canal a stone bridge (∓699, ∓922) and a timber bridge
(∓1 499, ∓958).

**Bridge probe** (test `polder_large_ways`): with any one of the 35
blowable bridge pieces down every camp still reaches every supply point
with a Tiger. North and south polders: two heavy crossings to two other
regions (the polder across the main canal, the middle polder) and two or
three emergency ways (works bridge or lock and weir, the timber bridge);
middle polders: five heavy crossings to four regions and two emergency
ways; the fortress: its two gates (to the middle polders) and four
posterns for infantry only. With every stone bridge (and every piece of
the long ones) down light vehicles and infantry still reach four supply
points of the other side. In the game a column of eight Panzer IV from the
middle-west polder to the middle-east village takes 205 s over the second
main canal bridge and 398 s when it falls before the head (a detour of
193 s; test `polder_large_column_before_a_blown_bridge`). In the game
(trailer scene `data/trailer/polder_large_bridge.toml`, `just
polder-large-shots <prefix> "bridge_before bridge_after"`, pictures
`build/polder_large/bridgetest/`): eight Panzer IV in the open polder north
of the fortress head for the middle-east village over the second main
canal bridge; the bridge is blown up 9 s after the order (mission action
`demolish`) before the head reaches it; the column turns north along the
canal towards the first main canal bridge. **Drive probe**
(test `polder_large_drive_probe`): a Tiger reaches every bastion's
platform (6.0 m) from the market (453–527 m) and drives from before the
west gate onto the north-west bastion in 44 s; with both gates' bridges
blown infantry still gets in over the posterns, tanks do not.

**Starts and lineups:** team 0 west (even players), team 1 east (odd).

| Players | Camps (west; the east ones are their images) | Polder |
|---|---|---|
| 0, 1 (1v1) | (−1 800, −350) | middle |
| 2, 3 (2v2 with 0, 1) | (−1 700, −1 550) | north, outer |
| 4, 5 (3v3) | (−1 700, 1 550) | south, outer |
| 6, 7 (4v4) | (−1 800, 400) | middle |
| 8, 9 (5v5) | (−880, −1 740) | north, inner |
| 10, 11 (6v6) | (−880, 1 740) | south, inner |

Four teams of three (`--teams 4x3`): a team per quarter, the middle camps
shared out, not north, middle-west, middle-east and south over both sides
(the middle polders would hold two enemies side by side):

| Team | Players | Camps |
|---|---|---|
| north-west | 2, 8, 0 | north outer, north inner, middle north |
| south-west | 4, 10, 6 | south outer, south inner, middle south |
| north-east | 3, 9, 1 | their images |
| south-east | 5, 11, 7 | their images |

(The lobby sets teams per slot; the map's `team` is the two-team
suggestion. `cli ai-tournament --teams 4x3` puts player p on team p % 4,
which is not this table: 0, 4, 8 / 1, 5, 9 / 2, 6, 10 / 3, 7, 11.)

**Supply points (eleven):** the fortress's market (1, 30), the works'
bridge (1, −1519) and the lock (1, 1461), contested; per side the north
village (−1 320, −1 330), the middle village (−1 235, −450) by the old
dike, the windmill row (−1 245, 778) at the south canal and the south
village (−1 320, 1 330). Ten polder farms, three windmills in a row at the
south canal, single mills (−1 690, −250) and (−500, −1 250) (in the north
open field), polder mills, reed and marsh corners. Unit limit: the 80 a
player of prompt 143 (base matches), unchanged.

`just map-check` 0 errors, 0 warnings; `just map-reach`: land 15.35 km²,
open to vehicles 95.1 %, infantry only 2.3 %, nobody 2.6 %. **Drive
times** (Panzer IV, test `polder_large_drive_times`):

| Camp | to the market | to the nearest main canal bridge |
|---|---|---|
| 0 / 1 middle north | 220 s | 199 s (−651) |
| 2 / 3 north outer | 302 s | 188 s (−1151) |
| 4 / 5 south outer | 305 s | 191 s (1149) |
| 6 / 7 middle south | 195 s | 253 s (649) |
| 8 / 9 north inner | 247 s | 131 s (−1151) |
| 10 / 11 south inner | 245 s | 131 s (1149) |

Within a team the longest way to the market is 1.6 times, to a bridge
1.9 times the shortest (at most twice).

**Sight** (`just map-sight polder_large`; picture
`build/polder_large/stage3/sight/`):

| Point | Sees | What it shows |
|---|---|---|
| north-west bastion's platform, 6 m | 9.9 ha | the glacis, the moat and the gate road; the town behind it is closed in by houses |
| crown of the main canal's west dike (−35, −800), 4 m | 13.3 ha | the second main canal bridge, the east dike |
| polder 34 m behind its foot (−70, −800) | 8.5 ha | its own side only |
| second main canal bridge's deck, 4 m | 16.2 ha | both dikes and the polders behind them |
| beside the windmill (−1 674, −250) | 14.2 ha | the middle polder round camp 0 |
| middle open field (−770, 30) | 19.2 ha | the field before the fortress |
| old dike's crown (−1 100, 250), 3.5 m | 19.2 ha | over the polder on both sides of it |
| 40 m behind the old dike (−1 140, 250) | 11.8 ha | the west side only |
| sleeper dike's crown (−1 409, −450), 2.5 m | 17.1 ha | the middle polder between the camps and the old dike |

**Ranges** (test `map_sight::polder_large_ranges`):

| From | Targets, distance (weapons of 30 that reach) |
|---|---|
| middle-west camp (0) | middle village 574 m (19), west gate 1 448 m (5), market 1 841 m (0), second main canal bridge 1 826 m (0) |
| north inner camp (8) | first main canal bridge 1 060 m (12), works 908 m (12), second bridge 1 401 m (6), market 1 977 m (0) |
| north-west bastion | west gate 207 m (27), market 415 m (22), second main canal bridge 568 m (19), third 917 m (12), east gate 769 m (15), middle-west village 924 m (12), middle-east village 1 602 m (1) |
| north bastion | second main canal bridge 254 m (26), first 752 m (16), east gate 592 m (17), works 1 120 m (9), north-east camp 1 626 m (1) |
| old dike (−1 100, 250) | west gate 748 m (16), market 1 123 m (9), third main canal bridge 1 171 m (9), middle village 713 m (17) |
| sleeper dike | middle village 165 m (27), west gate 1 102 m (9), market 1 481 m (4) |
| main canal dike's crown (north) | second bridge 153 m (27), first 353 m (24), works 720 m (17), east gates 910 m (12), north-east inner camp 1 313 m (9) |

No divisional gun reaches an enemy camp from any camp (closest 1 762 m).
From the bastions guns reach both gates, three of the four main canal
bridges and the middle villages: whoever holds the fortress covers the
crossings of the middle front.

#### `bocage_front` ("Bocage-Front", prompts 248, 249)

A demo map (tag `demo`): a copy of the sketch of `bocage_village`
(`data/map_sketches/bocage_front.toml`; the village map itself stays bit
for bit the same) with a front running north to south for the battle
`data/battles/bocage_front/assault.toml` ([MISSIONS.md](MISSIONS.md#battles)).
Everything of the village map is kept (village, church, fields and
hedgerows of the centre, the forest wall in the north); added:

- **Hedgerows** west to east across the open land south of the village at
  y = 160, 260 and 360, each with two gaps of 20 m for vehicles, and six
  fields in the strips between them (grain, ploughed, green): the German
  attack runs along the strips.
- **Soviet works** (prepared field works, dug before the first tick): a
  fire trench facing west from the forest edge to the south edge
  (x ≈ 136 in the north, 116–120 in the south; teeth of 40 m, an MG nest
  in front of every second bay, a dugout behind every third tooth), a
  second fire trench 110 m behind it (x ≈ 230), three communication
  trenches between them, 16 **foxholes** at x = 100 in the strips (the
  new prepared kind `foxhole`, `[[foxholes]]` in the sketch) and wire at
  x = 86 in front of them, cut open in the middle of every strip.
- Starts: player 0 (west) at (−330, 160), player 1 (east) at (330, 160).
  The first trench runs 10 m east of the village's brick farmhouse (closer,
  its keep-clear strip removed the house).

Prompt 249 (the breakthrough and the German air superiority of the battle,
[MISSIONS.md](MISSIONS.md#battles)) added in the south and on the Soviet
side; the sketch's older objects keep their places (the new trees come
from scatters added after the old ones, the rest has no random numbers;
west of x = 0 nothing changed):

- **The breakthrough corridor:** a hedgerow bank (`[[hedge]] bank = true`,
  `env_hedge_bank`: no tank breaks through it, tank fire does not wear it
  down) closes the strip south of the hedgerow at y = 360 on the Soviet
  side at x = 64 down to the map edge, open only between y = 404 and 436;
  there a lane of 32 m between two banks (every fifth piece with an oak)
  runs east to x = 250, through gaps in the wire (x = 86, open from 396 to
  444) and in both fire trenches (each cut into a piece north of y = 392
  and one south of 448 to the map edge); the communication trench of the
  south moved from y = 400 to 372, the foxholes of the corridor to
  y = 460 and 476. In the south tanks get from the German side into the
  Soviet rear only through the corridor (test
  `bocage_front_south_opens_to_tanks_only_through_the_corridor`).
- **Soviet hinterland:** a hamlet on the road behind the lines (farmhouse,
  barn, stone house, thatched cottage, shed, trees, x 300–412,
  y −116 to −80), a field barn and a shed with tree groups between the
  reserve and the guns (x ≈ 365, y 70 and 300) and two more tree groups,
  a farmstead in the south-east (thatched house, barn, stone house, shed,
  hay, a cart, a fence with a gate; x 318–398, y 452–490), copses in the
  south-east and north-east corners and more single trees and clumps in
  the rear (x 290–470): 128 trees more on the Soviet side. Nothing stands
  on the trenches, the ways or in the corridor; player 1's start keeps its
  60 m free.

`just map-check bocage_front`: ok (0 errors, 0 warnings).
`just map-reach bocage_front`: 74.7 % of the land open to vehicles (75.7 %
before prompt 249, the village map 76.7 %), 24.9 % to infantry only (the
forest), every start and supply point in the main part.
`just stuck-audit --map=bocage_front --no-ai`: 25 orders, 80 units, all
arrived. No balance test and no AI tournament (tag `demo`, prompt 247): the
battle is one-sided on purpose.

### Models of prompt 202, group E on the maps

Scenery and buildings built for the maps of 122–129 (pictures in
[ASSETS.md](ASSETS.md)); every map named here was regenerated and checked
(`map-check`, `map-reach`: all starts and supply points in the main part):

- Every `[[shoal]]` (ford) gets marker poles (`env_pole_ford`) on both
  edges in the water, every 24 m, a pair at both ends (`kessel_lake`,
  `archipelago`, `island_chain`, `river_front`); every climb (`climbs_m`)
  a path of log steps and ladders (`env_climb_steps`) up its middle, above
  and below the boulder rows (`kessel_lake`).
- `trench_line`: plank roads (`[[plank]]`) from the lateral track over the
  mud to the support line and on to the second line; parked trucks in the
  camps; guns in the batteries. `river_fork_front`: trucks in the camps,
  guns in the batteries (one does not fit). `river_front`: guns in the
  batteries; the bridge towers are the castle gatehouse
  (`env_castle_gatehouse`) beside the road instead of stone houses.
- `archipelago`: the large church (`env_church_large`) in the north-east
  village. `kessel_lake`: three rowing boats on the beaches.
- `mesa_desert`: desert scrub (`scrub` in the desert biome) is camelthorn
  (`env_bush_camelthorn`); hoodoos (`env_rock_hoodoo`) beside the small
  buttes without a ramp.
- `pit_hill`: the station building (`env_station`), a loading ramp beside
  the road to the loading yard, the works hall (`env_mine_hall`) and the
  headframe (`env_mine_headframe`) of the mining village, a spoil heap
  west of it and tubs on a piece of tramway beside the pit's ramp.
- `castle_rock`: the building classes are the stone tenement
  (`env_block_tenement_stone`) and the Georgian row house
  (`env_house_georgian`) with slate roofs instead of town houses with tiled
  roofs (12 015 buildings instead of 10 052); landmarks (no real names): a
  cathedral with a crown tower in the old town, the palace at the foot of
  the big hill, a monument tower and an observatory on the small hill, a
  column monument on the new town square. A landmark with `search_m`
  moves to the nearest place whose box covers no road, water or reserved
  ground (none had to move).

## Preview pictures (prompt 201)

The map picker (`godot/scenes/menu/map_picker.gd`) and the setup screens
show a top view of a map in the style of the minimap, built from the map
folder without starting a match (`SimHost.map_preview_build`): terrain color
with hill shading, roads, forest and buildings (from a vision grid with a
2–8 m cell, about 640 px on the longer edge), water, bridge decks; over it
the starts of the chosen start layout, the supply points of that layout, a
scale bar and a north arrow; or a small 3D relief from a coarse height grid.
Pictures are cached in `user://map_previews/<name>.png` (+ `.dat`) and built
again when a map file changes (modification time and size), when
`CACHE_VERSION` in `menu/map_preview.gd` is raised, or after the map editor
saved the map. The picker's "Made from" column reads `generator` in
`map.toml`: `tools/geo_import.py` → real geodata, `cli gen-sketch` → picture
sketch, other `cli gen-*` → generator, none → built by hand (editor maps).
A map may get a description through the translation key
`MAP_<NAME>_DESC` in `godot/locale/menu.csv`. Times and sizes:
[ARCHITECTURE.md](ARCHITECTURE.md) (main menu, "Map picker and previews").

## Map editor (prompt 028)

Maps can be built in the game: main menu → **Map editor** (or
`just map-editor`, `-- --edit=<name>` opens `data/maps/<name>/`). It is a mode
of the game, not a Godot editor plugin: it reuses the terrain renderer, the
object and water rendering, the camera and ground picking unchanged, works in
every build, and its saving and checking run through the same Rust code that
loads maps for the simulation (reasons and data flow:
[ARCHITECTURE.md](ARCHITECTURE.md#map-editor)).

| Tool | Effect |
|---|---|
| Raise / Lower | ground up or down at the center, smooth falloff `(1 − d²/r²)²` to the rim; hold the button (3 m/s at full strength) |
| Smooth | towards the mean of the 3 × 3 samples around |
| Flatten | towards the height where the stroke began |
| Paint terrain | any id of `terrain.toml` inside the circle (roads, tracks, mud, fords …) |
| River | bed down to 0.6–3 m (strength) below the height where the stroke began, parabolic profile: deep water in the channel, shallow water beside it, a sand bank at the rim; only digs, never fills; existing water is never made shallower |
| Vegetation / objects | scatters a preset (deciduous, conifer, birch, palms, bushes, rocks, hay, rock slabs, rock outcrops, rock ridge) at a density per hectare, random headings, keeps a minimum spacing, never on tracks, roads or water; box-shaped objects keep their whole box off them, and nothing lands inside a blocking box. Rock presets (prompt 074): slabs in loose fields, outcrops with bushes and stones, ridge pieces close together (they overlap) with conifers and bushes between them (a second scatter in the same dab) |
| Place object | any kind and variant of `objects.toml` with a heading; bridges snap to a multiple of 90° and onto a center line of the 4 m path grid |
| Erase objects | removes the objects in the circle |
| Start player 1 / 2 | sets the start positions (whole meters) |
| Ridge / Valley | raise or lower like Raise/Lower, but with a linear falloff: dragged along a line it builds a sharp crest or a V-shaped valley (prompt 060) |
| Terrace | pulls the ground onto multiples of 5 m: benches with steep risers, cliff bands |
| Road on slope | a road piece from dab to dab, painted with the chosen terrain (road or field track, otherwise road): the bed (half the radius) follows the ground one radius ahead, but its level changes by at most 12 % [provisional] per meter driven; beyond the bed 50 % cuttings and embankments |
| Place compound | a compound of `data/compounds.toml` (house with walled yard, gate and props; mosque, police post, shop row) at the point, turned by the heading in 90° steps (prompt 059) |
| Village (desert) | packs courtyard compounds into the circle with alleys and lanes (prompt 059, above) |

Every stroke (mouse down to up) is one undo step (**Ctrl+Z**, **Ctrl+Y** or
**Ctrl+Shift+Z**; up to 100 steps). `[` / `]` change the radius, **Ctrl+S**
saves. **New** creates a flat grass map of 256 m to 4 km, or (prompt 143) of
6 km × 4 km, in a biome, **Open**
loads any map of `data/maps/`, **Save** writes `data/maps/<name>/` (names:
lowercase letters, digits, `_`, `-`); `test_small` and `test_large` cannot be
overwritten (the golden hash and the benchmarks depend on them; regenerate them
with `just test-maps`). A saved map is listed in the single-player menu at once.

Saving writes exactly the format above: the height encoding comes from the
height range like in the generator (base one meter below the lowest point,
the smallest step that covers the range); if that needs steps coarser than
1 mm (more than 65 m of relief), the editor takes over the rounded heights, so
editor and file agree. `generator` and the markers of a loaded map are kept.

**Check** (also on every save, and `just map-check <name>` / `cli map-check
DIR` for any map folder) loads the files the way a match does (`Map::load`,
`add_objects`) and reports:

- errors from loading (e.g. a bridge off the path grid),
- missing start positions for players 1 and 2 (ids 0 and 1),
- units of the scenario that cannot stand at their start (water, too steep,
  objects, map edge),
- whether the tanks of every faction can drive from one start to the other
  (an error) and whether infantry can (a warning), with the path finder of
  the simulation (`PathGrid::find_path`),
- whether every supply point (markers `supply*`) can be reached from
  player 0's start, within 20 m (prompt 060): an error if no unit type
  gets there, a warning listing the types that do not,
- the map hash a match on it will use,
- the same for every start variant (prompt 182).

**Start variants** (prompt 182): the start tools edit the layout chosen under
**Layout** (shown with them): `standard` or a variant; **New** adds a variant
`variant_<n>` with a copy of the standard starts and edits it, **Remove**
drops the edited one. Saved as `[[variant]]` in `map.toml` (rename and
`supply` by hand for now).

The editing code is the crate `crates/editor` (`EditMap`, brushes, undo,
files, validation): integers only like the simulation, so the same edit
script gives byte-identical files (tested). A test builds a map with every
tool, saves it, loads it on two peers and plays the demo scenario on it in
lockstep over loopback with identical hashes every tick
(`crates/editor/tests/build_and_play.rs`); `just editor-selftest` does the
same through the editor scene and the single-player menu.

Measurements (release build, Apple M1 Max):

| | `test_small` (500 m) | `test_large` (4 km) |
|---|---|---|
| Open (read + decode + objects) | 6 ms | 184 ms |
| Raise / smooth dab, radius 25 m | 3 / 6 µs | 3 / 7 µs |
| Objects brush dab, radius 25 m, 300/ha | < 0.1 ms | 8 ms (spacing check over all objects) |
| Undo + redo of a stroke | < 0.1 ms | 21 ms |
| Rebuild the display map after a stroke | 1.5 ms | 88 ms (plus the object and water nodes) |
| Encode the files (PNG compression "high") | 8 ms | 1.3 s |
| Check | 16 ms | 0.53 s |

In Godot every dab also re-reads the changed rectangle for the terrain and the
height ranges of all chunks (whole map); after every stroke the objects,
decoration and water are rebuilt. Measured in the editor scene (debug bridge,
headless): opening 0.3 s / 1.9 s, a raise dab of 20 m with terrain redraw
0.6 ms / 12 ms, the end of a stroke 25 ms / 0.53 s. Smooth on maps up to
1 km; on 4 km maps a stroke ends with a noticeable pause (rebuilding only
the touched object chunks would remove it).

#### `factory_city` ("Fabrikstadt", prompt 156)

Asymmetric `demo` showcase map (1.024 × 1.024 km, `forest`, `look = "factory"`, `clear`,
`tags = ["demo"]`) rebuilt 1:1 from the 16×16 architectural 2D plan `prompts/156-2d-karte.png`
(64 m per plan square A–P / 1–16) with lighting, palette and surface tuning inspired by
`docs/.vorlagen/fabrikstadt/fabrikstadt.webp` (`godot/assets/biomes/forest_factory.tres`,
`EnvLook.LOOK["factory"]`). Generated from `data/map_sketches/factory_city.toml` via
`just gen-sketch factory_city` (written by `build/factory_city/design.py`).

- **Waterways, curved roads and bridges:** Catmull-Rom-smoothed quay-walled north-west canal
  widening into the east harbor basin (114 m wide) plus a south-east dock slip and a curving
  south-west canal; every road in the network is Catmull-Rom-smoothed to match the exact curves
  and hairpins of `prompts/156-2d-karte.png`. Eight crossings: six `stone_long` stone-arch
  bridges (path-grid aligned until Prompts 255/256 add wide diagonal bridge models) and two
  diagonal 12 m-wide 60 m steel truss arches (`env_bridge_steel_arch` `Arch60`,
  `heading_deg = 76` and `77`).
- **3D railway tracks, freight wagons & landmarks (`tools/blender/kit/industrial.py`):**
  813 modular standard-gauge 3D track segments (`env_rail_track`, `Intact` 10 m / `Short` 5 m,
  `blocks = "none"`, MultiMesh-instanced) with 93 static freight wagons (`env_wagon_box`,
  `env_wagon_hopper`, `env_wagon_flat`) along all diagonal yards, station approaches, NW wharf,
  harbor quays and the radiating roundhouse fan; North Great Factory (`env_works_tower`,
  `env_factory_hall`, `env_chimney_tall`, `env_chimney_brick`), East semicircular locomotive
  roundhouse with turntable (`env_roundhouse`), West vaulted brick-and-iron train station hall
  (`env_station_vault`), East Harbor (`env_freighter` floating on petrol-teal water, 9
  `env_crane_harbor`, quay warehouses), central Town Hall with clock tower
  (`env_city_hall_tower`) on Rathausplatz amid multi-building brick/ruin city blocks, South
  Factory with twin brick stacks, SE silo battery (`env_silo`), West and NE cylindrical
  storage tank farms (`env_tank_storage`, explosive), four sandy corner staging camps, and
  explicit tree groves matching every green cluster on the 2D plan.
- **Verification & follow-up asset prompts:** `just map-check factory_city` passes (0 errors,
  0 warnings); visual comparison shots via `just factory-city-shots` (`compare_plan.png`
  against `prompts/156-2d-karte.png`, `compare_oblique.png` against `fabrikstadt.webp`).
  Per-asset fidelity prompts for every building, bridge, tree, quay, rail and ground surface
  live in `prompts/250`–`prompts/268`.

### `rock_harbor_test` (prompt 157)

Developer viewing and rules test map (`tags = ["test"]`, 900 × 700 m, `mediterranean`,
`sea = true`, `data/map_sketches/rock_harbor_test.toml`, `just gen-sketch rock_harbor_test`)
showcasing the 1944 Riviera coastal building set (`tools/blender/kit/riviera.py`: `env_mole`,
`env_harbor_light`, `env_boat_riviera`, `env_casino`, `env_grand_hotel`, `env_cliff_museum`,
`env_stairs`, `env_retaining_wall`) alongside the existing palazzo, fortress, Mediterranean
old-town, and quay pieces:

- **60 m Sea Rock:** topped by the Prince's Palace assembly (`env_fortress_gate` with open
  vehicle gateway, `env_palazzo_wing`, `env_fortress_tower`, `env_fortress_chapel`, breachable
  `env_fortress_wall` curtain walls resisting <75 mm fire, harbor-facing `env_castle_bastion`),
  narrow Mediterranean old-town alleys, and `env_cliff_museum` (`embed = 14 m`) anchored into
  the southern sea cliff. Accessed by a 560 m 10.7% vehicle ramp from the north/west and an
  east-side infantry-only stairway (`env_stairs`, `blocks = "large"`).
- **Harbor Basin & Eastern Terrace:** quay walls (`env_quay_wall`), harbor cranes/sheds/cargo,
  two breakwater moles (`env_mole`) with lighthouses (`env_harbor_light`), 1944 wooden boats
  (`env_boat_riviera`), and an 18 m eastern terrace holding `env_casino`, `env_grand_hotel`,
  villas, and `env_retaining_wall` (`H3`/`H6`/`H9`).
- **Verification:** `just map-check rock_harbor_test` 0 errors / 0 warnings; `just map-reach`
  75.1% vehicles & infantry (99.9% main component, all 18 markers in `main`);
  `rock_harbor_test_riviera_rules` confirms infantry climbs `env_stairs` in 38 cells vs 229
  cells for Panzer IV via the vehicle ramp, direct tank passage through `env_fortress_gate`
  (22 cells), harbor basin impassable, and bit-exact 300-tick bombardment replay
  (`0xdc38bdb4a7d142a8`, worst tick 0.14–0.21 ms).

### `falls_test` & `old_town_test` (prompt 160)

Developer viewing and rules test maps (`tags = ["test"]`, `forest`, `look = "vivid"`,
`data/map_sketches/{falls_test,old_town_test}.toml`) showcasing the stepped river elevation
profile (`levels_m`), multi-channel waterfall ledge, `[[vineyard]]` composition
(`crates/mapgen/src/gen_sketch/industrial.rs`), and the 1944 High Rhine building set
(`tools/blender/kit/rhine_town.py`: `env_round_fort`, `env_house_oriel`, `env_town_gate`,
`env_water_castle`, `env_wall_tower`, `env_river_mill`, `env_river_steamer`):

- **`falls_test` (900 × 700 m):** 24 m upper river plateau dropping **19.7 m** across a
  150 m multi-channel rock ledge (`[[waterfall]]` markers + `env_rock_outcrop` crags) into a
  260 m deep plunge basin, upstream `[[rapids]]`, `stone_long` upstream bridge, cliff castle,
  `env_water_castle` on a basin rock, `env_river_mill`, `env_river_steamer`, and hillside
  `[[vineyard]]`. `just map-check` 0/0 (`0x3b65de7bbdd06d5d`), `map-reach` 84.8% / 95.9% main.
- **`old_town_test` (700 × 600 m):** `env_round_fort` (50 m circular fortress ring) on a 20 m
  vineyard hill (`[[vineyard]]` with `env_bush_vine` 15% cover), flanking curtain walls,
  seamless `env_house_oriel` lanes, drivable `env_town_gate` (`blocks = "none"`), `env_wall_tower`,
  town church, fountain square, river weir with stepped water profile, mill, and steamer.
  `just map-check` 0/0 (`0x7c22b16671b4ce38`), `map-reach` 91.8% / **100.0% single component**.
- **Verification:** `falls_and_old_town_rules` confirms the 19.7 m drop, impassable falls/rapids/basin
  forcing detour over the upstream bridge, direct tank passage through `env_town_gate` (26 cells),
  occupiable fort/houses/castle/mill, vineyard cover, and bit-exact 300-tick replay
  (`0x0ca835ed32c3c794`, worst tick 0.10–0.11 ms).

### `princes_rock` (prompt 158)

Real-geodata Riviera coastal map modeled after **Monaco around 1944** (`tags = ["multiplayer"]`,
3.6 × 2.4 km, rotated `x_axis_bearing_deg = 42`, `mediterranean`, `look = "vivid"`,
`assets-src/geo/princes_rock/site.json`, `just gen-geo princes_rock`, 6 players 3v3 West vs
East across Coastal, High, and Middle Corniche tiers; also 2v2 and 1v1):

- **1944 Coastline & Building Filter:** post-1945 reclaimed land (Fontvieille SW of the Rock,
  outer Larvotto sea fill) restored to open Mediterranean sea via `flood_polygons_m`; post-1945
  high-rises excluded (`drop_from_year = 1945`, height-capped Mediterranean district classes:
  old town 3–5, harbor 3–5, casino 4–6, slopes 2–3); 1 563 OSM buildings, 34 hand-placed
  Riviera landmarks (Prince's Palace assembly, Cathedral, Old Town Hall, `env_cliff_museum`,
  harbor quays, twin `env_mole` + `env_harbor_light`, 1944 `env_boat_riviera`, `env_casino`,
  `env_grand_hotel`, `env_retaining_wall`, `env_stairs`), 11 583 trees (314 palms, 2 338
  olives), 78.2 km kept roads, 18 564 total objects, heights −6.0 .. 550.75 m.
- **Railway Cut (Rule 148):** rule 148 enforces strictly one passable layer per cell, so the
  coastal railway under the built-up Casino quarter is kept as an open cut rather than a
  two-layer tunnel.
- **Verification & Balance:** `just gen-geo-check princes_rock` bit-exact; `just map-check`
  0 errors / 0 warnings (`0x06abd4e46d1b715a`); `just map-reach` 56.3% vehicles & infantry
  (2.9% infantry-only, 81.4% main component; all 6 starts and 9 supply points reachable by
  vehicles & infantry; 1v1 Coastal sum 19 741 m vs 19 249 m = **2.5% parity**); `stuck-audit`
  **240/240 (0.0% stuck)**; `path-bench` 392/392 found, planning mean **4.38 ms**, all ticks
  mean **0.587 ms**; `ai-tournament` (`hard vs hard`, `battle`, alternating sides): 1v1
  40%/45% (decided 47/53%), 2v2 50%/37% (decided 57/43%), 3v3 **41%/41% (50/50%)**.

### `timber_town` (prompt 162)

Real-geodata river-town map modeled after **Hameln on the Weser around 1944**
(`tags = ["multiplayer"]`, 2.4 × 2.0 km, North-up, `forest`, `look = "vivid"`,
`assets-src/geo/timber_town/site.json`, `just gen-geo timber_town`, 4 players 2v2 North vs
South across both riverbanks; also 1v1):

- **1944 Town, River & Bridges:** circular timber-framed old town inside the tree-lined
  Wallstraßen ring boulevards (331 old-town buildings of 1 630 total, `drop_from_year = 1945`),
  12 hand-placed landmarks (`env_minster` on the riverfront, 2× `env_house_gable_stone` Weser
  Renaissance hall houses on Market Square, `env_church_large`, `env_fountain`, 2×
  `env_wall_tower`, `env_river_mill` beside the weir, 2× `env_river_steamer`,
  `env_station_building`, west hill `env_lookout_tower`), Weser river with Werder island and
  stepped weir profile (`water_profile`), two blowable long bridges (240 m stone
  `muensterbruecke` & 364 m steel `rail_bridge_south`), 3 620 trees, 6 532 total objects,
  heights −4.5 .. 149.4 m.
- **Verification & Balance:** `just gen-geo-check timber_town` bit-exact; `just map-check`
  0 errors / 0 warnings (`0x8214a5700eefe5a1`); `just map-reach` 87.7% vehicles & infantry
  (99.6% main / 99.8% infantry; all 4 starts, 8 supply points, and 9 landmarks in `main`;
  2v2 parity **2.3%**, 1v1 parity **2.0%**); `stuck-audit` **368/368 (0.0% stuck)**;
  `path-bench` 557/557 found, planning mean **4.80 ms**, all ticks mean **0.629 ms**;
  `ai-tournament` (`hard vs hard`, `battle`, alternating sides): 1v1 **50%/50%** (10–10,
  0 timeouts, `0xa21011d1689f49b6`), 2v2 50%/37% (decided 57/43%, `0x07550b7dd58ce61a`).

### `falls_town` (prompt 161)

Real-geodata High Rhine valley map modeled after **Schaffhausen & the Rhine Falls around 1944**
(`tags = ["multiplayer"]`, 4.0 × 3.0 km, rotated `x_axis_bearing_deg = 50`, `forest`,
`look = "vivid"`, `assets-src/geo/falls_town/site.json`, `just gen-geo falls_town`, 6 players
3v3 West vs East across both riverbanks; also 2v2 and 1v1):

- **1944 River Profile, Waterfall & Four Showpieces:** High Rhine S-loop with stepped
  `water_profile` dropping 20 m across the three-channel waterfall ledge (`waterfall_{1,2,3}`
  + central `env_rock_outcrop` crags) into the deep plunge basin; 100 postwar footprints
  excluded (`drop_from_year = 1945`); 1 378 OSM buildings (366 old-town oriel/timber houses),
  23 hand-placed landmarks (Cliff Castle, `env_water_castle`, `env_round_fort` on vineyard
  hill, 2× `env_town_gate`, `env_minster`, `env_church_large`, `env_fountain`, `env_wall_tower`,
  2× `env_river_mill`, 2× `env_river_steamer`, `env_station_building`, side-valley factories),
  three blowable long stone bridges (`stadtbruecke` 150 m, `mid_bridge` 270 m,
  `falls_rail_bridge` 180 m), 38 847 trees, 46 501 total objects, heights −4.8 .. 224.4 m.
- **Verification & Balance:** `just gen-geo-check falls_town` bit-exact; `just map-check`
  0 errors / 0 warnings (`0xdeaea4a33b7009b2`); `just map-reach` 81.1% vehicles & infantry
  (98.9% main / 99.3% infantry; all 6 starts and 10 supply points in `main`; 1v1 parity
  **0.24%**, 3v3 parity **3.9%**); `stuck-audit` **368/368 (0.0% stuck)**; `path-bench`
  310/310 found, planning mean **4.96 ms**, all ticks mean **0.720 ms**; `ai-tournament`
  (`hard vs hard`, `battle`, alternating sides): 1v1 **45%/45% (50/50%)**, 2v2 **37%/37%
  (50/50%)**, 3v3 **50%/33% (60/40%)**.

## Presentation

Since prompt 011, `godot/scenes/terrain/terrain.gd` draws the height field as chunks
with five LOD levels and a splatting shader (data path, LOD, shader and measurements:
[ARCHITECTURE.md](ARCHITECTURE.md#terrain-rendering-presentation-only)). The bridge
exposes `map_size`, `height_at`, `terrain_at`, `height_grid`, `terrain_grid`,
`terrain_colors`, `map_marker`, `ray_pick`, and for the renderer `terrain_layers`,
`terrain_chunk_ranges` and `debug_dent`. Mouse picking marches along the ray in
steps growing from 0.5 m to 20 m and refines the hit by bisection, in floats on the
same grid (presentation only); the order that results is quantized to millimeters
as before. `debug_color` in `terrain.toml` is still used for the PNG palette.

Map objects and decoration are drawn by `godot/scenes/world/map_objects.gd`
(prompt 013): `object_kinds`, `object_count`, `object_groups`, `object_position`
and `scatter_deco` in the bridge.

Water surfaces (prompt 014) are drawn by `godot/scenes/world/water.gd` from
`water_mesh`; `water_levels`, `water_level_at`, `is_water_at`, `bridges`,
`ground_height_at` and `water_flow_deg` serve the terrain shader, tools and the
self-test (see [ARCHITECTURE.md](ARCHITECTURE.md#water-presentation-only)).
