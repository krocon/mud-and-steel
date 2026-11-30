# Asset conventions

Binding rules for every model in the game. All Blender prompts (004–008) build on
this document. Sizes and other real values come from the unit catalog
([UNIT_CATALOG.md](UNIT_CATALOG.md)); sources and legal rules are in
[SOURCES.md](SOURCES.md).

## Pipeline

```
data/catalog/<faction>.toml                 main dimensions (length, width, height ...)
assets-src/blueprints/<faction>/<id>.toml   build plan: parts and their parameters
        │  just unit <faction> <id>   (tools/blender/build_unit.py + tools/blender/kit/)
assets-src/blender/<faction>/<id>.blend     generated source file (Git LFS)
godot/assets/models/<faction>/<id>.glb      exported model (Git LFS)
        │  just import   (Godot import, assets/import/unit_post_import.gd)
Godot scene with the unit_camo shader       palettes and markings applied at runtime
```

- `<faction>` is `de`, `su`, `us`, `uk` (prompt 117) or `neutral`; `<id>` is the catalog id
  (`de_pz4_h`, `env_tree_birch`). One model per catalog entry; camouflage variants
  come from the material system, not from separate models.
- Vehicles, guns and aircraft are **generated** from blueprints by the part kit
  (next section); the .blend is an output, not edited by hand. Environment
  objects (prompt 007) are generated too, with their own builder (section
  "Environment objects"). Hand-made models are exported with
  `just export-model` (`tools/export_blender.py`, `-- --output <glb>` for the
  faction folder).
- When a model is exported, its catalog entry gets `model = "assets/models/<faction>/<id>.glb"`.
- Binary files (`.blend`, `.glb`, textures) are tracked by Git LFS (`.gitattributes`).
- `tools/create_placeholder_tank.py` generates the old placeholder tank from
  primitives. `tools/blender/scale_reference.py` builds the 1.80 m reference figure and
  scale bar (`assets-src/blender/reference/scale_reference.blend`) for line-up renders.

## Part kit (prompt 004)

`tools/blender/kit/` is a Python package that runs only inside Blender
(`blender -b`, no running Blender needed). It turns a blueprint into a finished
model with names, hierarchy, sockets, material slots and baked vertex colors.

| Module | Content |
|---|---|
| `core` | `MeshBuilder` (box, profile extrusion with sloped sides, loft, cylinder, lathe, gear, plate), `Model` (objects with pivots, sockets, `finish()`) |
| `running_gear` | tracks around wheels; `leaf_spring_bogie` (Panzer IV), `christie` (T-34), `vvss_bogie` (Sherman), `halftrack_rear`; prompt 008: `torsion_bar` (single or twin wheels on swing arms, optional return rollers: StuG III, T-70, IS-2, M26, Wespe), `interleaved` (Schachtellaufwerk in 2 or 3 layers: Tiger I, Luchs) |
| `wheels` | road wheels, idlers, sprockets, rollers, tire wheels, `wheel_axle` (trucks, cars, carriages) |
| `hull` | `plate_hull` (lower hull + superstructure from side profiles, sloped side plates, fenders, optional cast look), `deck_box`, `hull_hatch` |
| `turret` | `plate_turret` (plan + side slopes; `open_top` for M10, M8, BA-64), `cast_turret` (superellipse rings), `cupola` (`parent = "Hull"` on casemates), `turret_hatch`, `turret_bustle_box` |
| `weapons` | `tank_gun` (mantlet types incl. `saukopf` and `ball`, barrel segments, muzzle brake types, `x` offset for casemate guns), `mg` (coax, ball mount, pintle), `gun_shield` |
| `attachments` | `skirts`, `turret_skirt`, `spare_tracks`, `tool`, `jerrycans`, `headlight`, `antenna`, `exhaust`, `tow_hook`, `box_prop`, `cylinder_prop`, `marking`, `socket` |
| `artillery` | `split_trail_carriage`, `field_gun` (`parent` Mount and a "fit" barrel segment for AA guns) |
| `trucks` | `ladder_frame`, `engine_hood`, `truck_cab`, `open_tub` (open car body with windscreen frame, seats and bare top bows: jeep, prompt 202), `cargo_bed`, `truck_fenders` and the `wheeled` assembly (trucks, cars; prompt 006) |
| `aircraft` | `fuselage` (loft of cross-sections, glazed nose), `wing` (taper, sweep, dihedral, gull `kink`, ailerons), `tail`, `propeller`, `canopy`, `landing_gear` (extended/retracted, `fixed`, `spats`, `skid`); prompt 008: `nacelle`, `wing_struts`, `upper_wing` (biplanes), `fixed_guns`, `flex_mg`, `gun_turret`, `bomb_load`, `rocket_rails`, `bomb_bay`, `shadow_proxy` |
| `vehicles` | `section_hull` (hull lofted from cross-sections, optional open compartment), `fender`, `plate` (doors, lids on sloped faces), `pintle_mg` (MG on a post, optional shield); assembly `halftrack` (prompt 006) |
| `casemate` | prompt 008: `casemate` (closed or open superstructure from a plan with slopes, optional `rear_deck` for an engine deck that drops behind the roof, `wall_shell` helper) and the assembly `casemate` (tank destroyers, assault guns, SPGs: no turret, `Gun` on `Hull`) |
| `armored_car` | prompt 008: assembly `armored_car` (wheels, `section_hull`, optional turret, gun, MGs) |
| `antiair` | prompt 008: `cruciform_platform`, `aa_mount` (traversing `Mount` with seats, optional shield), `crew_sockets` (any gun); assembly `aa_gun` |
| `mortars` | prompt 008: `baseplate`, `mortar_tube` (elevation fitted to the catalog height), `mortar_bipod` (fitted to length and width); assembly `mortar` |
| `early_tanks` | prompt 063, for the vehicles of the reference folder (docs/VEHICLE_REFS.md): `small_wheel_bogie` (small or large single wheels in bogies of 2-4 with leaf or coil springs, optional outer girder: T-26, Pz.Kpfw. I, 35(t), 38(t), T-27, T-37A, R35, H39, Lorraine, Elefant), `hvss_bogie` (M4A3E8), `sub_turret` (secondary `GunTurret_NN` with a fixed gun and/or MGs on the hull or on the turret: T-35, M3 Lee cupola), `sponson_gun` (fixed hull gun fitted to the catalog length, `Socket_Gun_NN`: M3 Lee), `amphibious_floats`, `screw_propeller` (T-37A, T-38, T-40); open superstructures of the captured SPGs use `casemate` with `open = true` |
| `forts` | prompt 008, env generators for faction fortifications: `tobruk`, `log_bunker` (DZOT, US field bunker), `minefield` (built by `build_env.py`) |
| `parts_de`, `parts_su`, `parts_us` | faction-specific parts, prefixed `de.`, `su.`, `us.` |
| `assemblies` | whole units: `tank`, `towed_gun`, `aircraft` (`halftrack` lives in `vehicles`, `wheeled` in `trucks`, the prompt 008 assemblies in their modules) |
| `bake` | vertex colors (see "Material system") |
| `render` | turntable and line-up renders (Eevee) |

Every part documents its parameters in its docstring. Unknown parameters are
errors, so typos in a blueprint fail the build. `just kit-test` builds demo
units that use every part (also those no real unit uses yet) and fails if a
part breaks or lacks a docstring.

**Catalog values are never repeated in a blueprint.** The assembly reads length,
hull length, width and height from the catalog and fits the free values:

- the hull profiles are scaled along Y to the catalog hull length (an error if
  the profile is more than 8 % off, so the drawing must be roughly right),
- tracks end at the catalog width, fenders reach it,
- the turret height (or the shield top of a towed gun) is fitted to the catalog
  height; the generator measures the finished model and corrects in a second pass,
- the barrel length (tanks) or trail length (towed guns) is fitted to the catalog
  overall length.

Part dimensions that are not in the catalog (road wheel diameter, plan of the
turret, plate angles) are modeling estimates written into the blueprint with
a comment on where they come from.

### Blueprint format

`assets-src/blueprints/<faction>/<id>.toml`, meters, model space (Z up, front +Y,
origin on the ground at the footprint center):

```toml
unit = "de_pz4_h"          # catalog id, must match the file name
assembly = "tank"          # tank | towed_gun | aircraft | wheeled | halftrack | casemate | armored_car | aa_gun | mortar

[layout]                   # assembly-level values
turret_y = 0.28            # turret ring center
turret_ring_diameter = 1.68

[running_gear]
part = "leaf_spring_bogie" # every table names its part ...
track_width = 0.40         # ... and the part's parameters
road_wheels = [1.66, 1.16, 0.71, 0.21, -0.21, -0.71, -1.16, -1.66]
sprocket = { y = 2.42, z = 0.74, diameter = 0.68, teeth = 20 }

[hull]
part = "plate_hull"
lower = [[-2.82, 0.42], [2.30, 0.42], ...]   # side profile [y, z]

[turret]
part = "plate_turret"
height = "fit"             # derived from the catalog height

[cupola]                   # optional
[gun]                      # barrel segment length "fit" = catalog length

[[part]]                   # any number of extra parts, built in order
part = "skirts"
y = [-2.35, 2.05]

[[mg]]                     # machine guns, after the gun
part = "mg"
mount = "coax"

[validate]                 # what the catalog dimension leaves out, with reason
exclude_width = ["Skirt_*"]      # catalog width is without skirts
exclude_height = ["Antenna_*"]
```

Build order of a tank: layout, running gear, hull, turret, cupola, `[[part]]`,
gun, `[[mg]]`. Towed guns: gun, carriage, shield, `[[part]]`. Aircraft:
fuselage, wing, tail, canopy, landing gear, `[[propeller]]`, `[[part]]`.
Halftracks: running gear (`halftrack_rear`), `[front_axle]` (`wheel_axle`,
wheels numbered after the road wheels), hull (`section_hull`), `[[part]]`,
`[[mg]]`; `[layout] track_outer_x` sets the track position, and the model is
moved so that the origin lies at the center of the ground contact (example:
`assets-src/blueprints/de/de_sdkfz251_1.toml`).

`section_hull` sections give, per Y station, three heights with half-widths
(bottom, chine, top): lower plates flaring out and upper plates leaning in
(Sd.Kfz. 251) or vertical sides (equal half-widths). `open = [y_front,
y_rear]` cuts an open-topped compartment with walls and floor between two
stations; Y and the top heights are fitted to the catalog like `plate_hull`.

fuselage, wing, tail, canopy, landing gear, `[[propeller]]`, `[[part]]`. Wheeled
vehicles: `[[axle]]`, frame, hood, cab, body, fenders, `[[part]]` (body rear end,
body width and cab roof are fitted to the catalog length, width and height).

Prompt 008 assemblies (each docstring has the details; `just kit-test` builds a
demo of each, `just kit-test-render` renders them):

| Assembly | Build order | Fitted to the catalog | Example |
|---|---|---|---|
| `casemate` | layout, running gear, hull, `[casemate]`, cupola, `[[part]]`, gun (model space trunnion, parent Hull), `[[mg]]` | casemate roof (or open wall top) = height, barrel = length | `de/de_stug3_g.toml` |
| `boat` (prompt 119) | `[layout] bow_ramp` (m of the catalog length the ramp leans out), `[hull]` (`section_hull` with an `open` well), `[ramp]` (`boat_ramp`, landing craft), `[[part]]` (`boat_tube` for inflatable tubes, props), `[[mg]]`; adds `Socket_Fire_01`, `Socket_Exhaust_01` (with an engine) and one `Socket_Passenger_NN` per catalog passenger on the well floor; origin under the middle of the keel's flat | hull length = catalog length − `bow_ramp`, highest section top = height | `us/us_lcvp.toml` |
| `bridgelayer` | layout (`fender_overhang`: catalog width is the bridge's), running gear, hull, `[[part]]` (the bridge: parts with `parent = "Bridge"`) | catalog length, width and height include the bridge | `su/su_valentine_bridgelayer.toml` |
| `armored_car` | `[[axle]]`, hull (`section_hull`, `height = "keep"` with a turret), turret, cupola, `[[part]]`, gun, `[[mg]]` | hull length, turret top = height, barrel = length | `su/su_ba64b.toml` |
| `aa_gun` | `[carriage]` (cruciform_platform), `[[axle]]`, `[mount]` (aa_mount), gun (field_gun on Mount), `[[part]]` | side arms = width, barrel = length (from the rear end) | `us/us_bofors_m1.toml` |
| `mortar` | baseplate, tube, bipod, `[[axle]]` (transport wheels), `[[part]]` | elevation = height, bipod feet = length and width | `us/us_m2_42in.toml` |
| `aircraft` | (as above) plus `[[part]]` with nacelles, struts, guns, stores, bomb bay, `shadow_proxy` last | wingspan (`span = "fit"`) | `us/us_l4.toml` |

Aircraft are built standing on their landing gear with the gear extended; the
root extras `gear_retractable` says whether the game hides `Gear_*` in flight.
Prompt 202: a tail-wheel aircraft is drawn level, in flight attitude, around
its thrust line, with the wheels where they hang (`ground_z`, `tail_ground_z`
of `landing_gear`); `[layout] ground_angle = "fit"` then tilts the finished
model nose up until main wheels and tail wheel stand on the ground
(`Model.pitch`; propellers keep their axis). Wing, nacelles, canopy and
fuselage so keep their true angles to each other (example
`uk/uk_spitfire_ix.toml`). The older blueprints raise only the fuselage
sections and leave wing and tail level. Also new there: `wing` and `tail`
with `planform = "elliptical"`, `tail` with `fin_outline` / `rudder_outline`
(side-view outlines), `propeller` with `spinner`, `blade_width` and
`phase_deg`, `canopy` with `profile`.
Faction fortifications (`fort_bunker`, `fort_minefield_*` of de/su/us) are
environment objects: `assembly = "env"` blueprints in the faction folder, built
by `just env <id>` with the `forts` generators (examples
`de/de_bunker_tobruk.toml`, `de/de_minefield_at.toml`). Catalog entries with
height 0 (minefields) give the marker height as `height_m` in the variant.

### Generator, checks and previews

| Command | Does |
|---|---|
| `just unit <faction> <id>` | builds one unit: `.blend`, `.glb` and `build/renders/<id>_turntable.png` (4 views) |
| `just units` | builds every unit with a blueprint |
| `just validate-assets` | checks every built model (below); exit code 1 on failure |
| `just lineup` | renders all models in a row with the 1.80 m figure: `build/renders/lineup.png` |
| `just kit-test` | smoke test of all parts |
| `just ref-compare <id>` | prompt 063: side, front and top view of a vehicle model at a fixed scale (80 px/m) with dimension lines, a table model / data.json / catalog and the drawings of its reference folder: `build/renders/compare/<id>.png` and `.md` (never committed; without a model only table and drawings) |
| `just import` | Godot import after new or rebuilt models (runs the import script) |
| `just gallery` / `just gallery-check` | model gallery in Godot / its headless self-test |

`build/` is ignored; set `RENDER_DIR` to render elsewhere.

`tools/blender/validate.py` checks per model: .blend and .glb exist and were
built from the current blueprint and catalog entry (source hash on the root);
root empty named after the id at the origin; scale 1 everywhere, no rotation on
meshes; names and parents from the table below; required parts and sockets per
category (tanks: tracks, wheels, sprocket, idler, gun, `Socket_Muzzle` on the
muzzle, exhaust, hatch, fire and marking sockets; towed guns: carriage, wheels,
`Socket_Tow`, one `Socket_Crew_NN` per crew member); one `MG_NN` per machine gun
in the catalog; only the slot materials; baked `Color` attribute; triangle budget;
length, width and height within ±2 % of the catalog; lowest point at z = 0 and
the ground contact centered on the origin; the .glb has the same objects, bounds
and vertex colors.

**LOD:** Godot's automatic mesh LODs (`meshes/generate_lods`, on by default) are
used. The budgets above keep LOD0 small already, and at medium zoom a tank covers
60–100 px, where the automatic LODs remove most triangles. No own LOD meshes for
now. At run time the static parts of a vehicle are merged per unit type into
one mesh for the hull, one for the turret and one for the `Gun` (it recoils
and raises its barrel since prompt 077; `godot/scenes/world/unit_merge.gd`,
prompt 016): a tank was 30–50 draw calls per pass. Whether a gun has a
muzzle brake is read from the width of its muzzle in the mesh (prompt 077). Parts keep their names and
transforms as empty nodes, so sockets and the turret still work; tools that
inspect models (gallery, validation) see the unmerged scene.

### New unit in 5 steps

1. **Catalog:** make sure the entry in `data/catalog/<faction>.toml` has length,
   width and height (and `length_hull_mm` for vehicles with a gun) with sources.
2. **Blueprint:** copy the closest blueprint to
   `assets-src/blueprints/<faction>/<id>.toml`, set `unit`, pick parts, draw the
   profiles and plan in meters. Missing a part? Add it to the kit (faction parts
   to `kit/parts_<faction>.py`), additively, with a docstring.
3. **Build:** `just unit <faction> <id>` and look at
   `build/renders/<id>_turntable.png`; iterate on the blueprint.
4. **Check:** `just validate-assets` until it is green; add `[validate]`
   exclusions only where the catalog dimension really leaves a part out, and say
   why in a comment. Set `model = "assets/models/<faction>/<id>.glb"` in the catalog.
5. **Look in Godot:** `just import`, then `just gallery`: check the model in all
   three camouflages and the markings; `just lineup` for the size comparison.
   Commit blueprint, .blend, .glb, .glb.import and the catalog change.

## Space, scale and orientation

- **1 Blender unit = 1 m, real size (1:1).** No enlargement for readability, not even
  for infantry (reference figure 1.80 m). Readability comes later from markers and icons.
- **Z up** in Blender (Y up after glTF export).
- **Front faces +Y** in Blender, which becomes −Z in Godot.
- **Origin** on the ground, at the center of the footprint (tracks/wheels/feet touch
  Z = 0). Aircraft: origin on the ground under the center of gravity, model standing
  on its landing gear.
- **Rotation and scale applied** (`Ctrl+A`) on every object. Object scale is 1.

## Hierarchy and names

Parts that move separately are child objects with these names (English, PascalCase,
side `L`/`R`, two-digit index). The root object is named after the catalog id.

| Part | Name | Parent | Pivot |
|---|---|---|---|
| Hull / body | `Hull` | root | origin |
| Turret | `Turret` | `Hull` | turret ring center, rotates around Z |
| Carried bridge (bridge-laying tanks, prompt 055) | `Bridge` | `Hull` | origin; the game folds it out and hides it, it is not merged |
| Bow ramp (landing craft, prompt 119) | `Ramp` | `Hull` | hinge at its bottom edge, rotates around X; built closed (standing up), the game lowers it; not merged |
| Roof fittings above a fitted casemate roof (Sturmtiger crane) | `Crane` | root | origin; merged like the hull, left out of the height with `exclude_height` (props in `Hull` would lower the fitted roof) |
| Gun / barrel | `Gun` | `Turret` (or `Hull` for casemates, `Carriage` for towed guns) | trunnion, elevates around X |
| Towed gun carriage | `Carriage` | root | origin |
| Towed gun split trails (prompt 227) | `Trail_L`, `Trail_R` | `Carriage` | trail hinge behind axle; built spread in firing position (`trail_spread_deg` in root extras), folded to travel position while towed |
| Gun shield | `Shield` | `Carriage` | – |
| Wheels / road wheels | `Wheel_L_01`, `Wheel_R_01`, … | `Hull` | wheel center, rotates around X |
| Sprocket / idler | `Sprocket_L`, `Idler_L`, … | `Hull` | wheel center |
| Track | `Track_L`, `Track_R` | `Hull` | – (scrolling texture) |
| Return roller | `Roller_L_01`, … | `Hull` | roller center |
| Commander's cupola | `Cupola` | `Turret` | cupola base |
| Side skirts | `Skirt_L`, `Skirt_R` | `Hull` | – |
| Turret skirt | `TurretSkirt` | `Turret` | – |
| Antenna | `Antenna_01`, … | `Hull` or `Turret` | antenna base |
| Machine gun on mount | `MG_01`, … | `Turret` or `Hull` | mount pivot |
| Hatch | `Hatch_01`, … | `Hull`, `Turret` or `Cupola` | hinge |
| Propeller | `Propeller`, `Propeller_L`/`_R` | root | hub, rotates around Y |
| Control surfaces | `Aileron_L`, `Elevator`, `Rudder` | root | hinge |
| Landing gear | `Gear_L`, `Gear_R`, `Gear_Tail` (`Gear_Nose`) | root | – |
| AA gun upper carriage | `Mount` | `Carriage` | traverse axis, rotates around Z |
| Aircraft gun turret; sub-turret of a multi-turret tank (prompt 063) | `GunTurret_01`, … (with `MG_NN` children) | `Hull` (`Turret` for a cupola turret on the main turret) | ring center, rotates around Z |
| External bomb / rocket | `Bomb_01`, `Rocket_01`, … | `Hull` | store center (hidden on release) |
| Bomb bay door | `BayDoor_L`, `BayDoor_R` | `Hull` | outer hinge, opens around Y |
| Shadow proxy | `ShadowProxy` | root | flat planform, shadow-only in Godot |

**Attachment points** are empties (no geometry), parented to the moving part they
follow:

| Empty | Use |
|---|---|
| `Socket_Muzzle`, `Socket_Muzzle_02` | muzzle flash, tracer origin (on the barrel tip, +Y forward) |
| `Socket_Exhaust_01` … | exhaust smoke |
| `Socket_Hatch_01` … | commander/crew figure in hatch |
| `Socket_Crew_01` … | crew positions of guns and open vehicles; on towed guns and heavy mortars `world/gun_crew_view.gd` stands one figure per man there (prompt 193: 01 layer, 02 loader, 03 ammunition bearer, the last one the gun commander) |
| `Socket_Passenger_01` … | seats of transport vehicles; boats (prompt 119) one per passenger on the floor of the well (three digits from 100 on) |
| `Socket_Tow` | tow hook (trucks, guns) |
| `Socket_Fire_01` … | burning / damage effects |
| `Socket_Marking_Turret_L` … | decal positions for national and tactical markings; local +Z (Godot +Y) is the surface normal, +Y (Godot −Z) is up; glTF extras `marking` = `national` or `number`, `marking_size` in m |
| `Socket_Muzzle_02` … | muzzles of machine guns: `MG_01` has `Socket_Muzzle_02`, `MG_02` has `Socket_Muzzle_03` |
| `Socket_Gun_01` … | muzzles of fixed aircraft guns (`Socket_Muzzle` sits at their mean position); muzzle of a hull sponson gun (M3 Lee, prompt 063) |
| `Socket_Bomb_01` … | bomb release points (external stores and bomb bay stations) |
| `Socket_Rocket_01` … | rocket launch points (rocket tails) |

## Polygon and texture budgets (LOD0)

The camera (prompt 002) looks down from 15 m to 600 m with a narrow field of view.
At medium zoom a 7 m tank covers roughly 60–100 px on a 1080p screen, and the scene
must hold hundreds of units plus dense vegetation. More geometry than below is
invisible in play and costs frame time. Lower LODs come from Godot's automatic mesh
LOD on import; own LOD meshes only if that proves insufficient (prompt 004).

| Category | Triangles LOD0 | Textures |
|---|---|---|
| Soldier incl. equipment | ≤ 3 000 | none: procedural `soldier.gdshader` (prompt 042, [INFANTRY.md](INFANTRY.md)) |
| Small arm, small part | ≤ 800 | none (soldier weapons: `soldier.gdshader`) |
| Truck, recon vehicle | ≤ 5 000 | 1024² |
| Tank, halftrack, SPG | ≤ 8 000 | 2048² `Paint`, 1024² others |
| Towed gun | ≤ 3 000 | 1024² |
| Fighter, attack aircraft, recon aircraft | ≤ 6 000 | 2048² |
| Bomber | ≤ 10 000 | 2048² |
| Landing craft / assault boat (prompt 119) | ≤ 5 000 / 3 000 | none (vertex colors) |
| Fortification element | 500–2 000 | tileable trim sheets 1024² |
| Tree / bush / grass clump / rock | ≤ 2 000 / 500 / 50 / 300 | atlas 1024² with alpha |
| House / church | ≤ 3 000 / 5 000 | trim sheet 2048² per biome |
| Terrain ground layer | – (chunked grid, prompt 011) | 1024² per layer in two texture arrays (albedo + height, normal + roughness + AO), tile 3–8 m, i.e. 128–340 px/m |

Target texel density: about 256 px/m for vehicles, 512 px/m for soldiers. Use
tileable textures and trim sheets for buildings and fortifications so that biome
variants are cheap.

## Material slots

Every model uses only these material names, so the camouflage system (below)
can swap them per biome (forest, desert, winter) and faction:

| Slot | Use |
|---|---|
| `Paint` | painted surfaces; receives the camouflage scheme |
| `Metal` | bare metal: tracks, barrel ends, tools |
| `Rubber` | tires, rubber rims |
| `Wood` | wood: crates, stocks, buildings, bridges |
| `Canvas` | tarpaulins, covers, tents, sandbags |
| `Glass` | vision blocks, windows, canopies |
| `Skin` | exposed skin of soldiers |
| `Cloth` | uniforms and webbing; receives the uniform scheme |
| `Leather` | boots, belts, leather pouches and holsters (soldiers) |
| `Insignia` | plain fixed-color markings worn by soldiers, e.g. the white medic armband |

Environment objects may additionally use `Bark`, `Foliage`, `Stone`, `Plaster`,
`Ground` and `Roof` (roof tiles, slate, thatch and hay), `Rock`, and `Lattice`
(prompt 135: iron lattice with a see-through pattern, the iron tower). New slots are added here
first. Their material kinds and shaders are described under "Environment objects".

### Material system (prompt 004)

- **In Blender** faces carry only slot materials and a baked corner color
  attribute `Color` (exported as glTF `COLOR_0`, `tools/blender/kit/bake.py`):
  R = ambient occlusion (ray traced per decoupled vehicle assembly — static hull
  + ground plane, rotating turret/mount + symmetric ring disc, detached moving
  parts self-AO — and per env variant, using smooth corner normals on smooth
  faces so glTF vertices stay merged, prompt 214),
  G = edge wear mask (bevel strips of plate edges), B = height above ground / 4 m,
  A = 0 on track link surfaces (scrolling link pattern, UV v = links).
- **In Godot** one shader, `godot/assets/shaders/unit_camo.gdshader`, with one
  `ShaderMaterial` per slot (`godot/assets/materials/unit/<slot>.tres`, uniform
  `slot`). The import script `godot/assets/import/unit_post_import.gd` (default
  for scene imports in `project.godot`, acts only on kit models) swaps the slot
  materials for these on import.
- **Palettes** are `CamoPalette` resources per faction × biome:
  `godot/assets/materials/camo/<faction>_<biome>.tres` (`forest`, `desert`,
  `winter`; `de_forest_early` and `de_winter_early`: Dunkelgrau RAL 7021 for
  German ground units whose catalog `year_from` is before 1943, chosen by
  `UnitCamo.palette_for` from the model's glTF extras; the unit page does
  the same): base coat, two camouflage colors, pattern (plain, soft spray,
  hard-edged, ambush), pattern size and coverage, whitewash, snow on top faces,
  mud color and amount from below, dust, edge wear. `UnitCamo.apply(model,
  palette)` writes them as **instance uniforms**, so all units share the same
  eight materials.
- **Markings** are Godot `Decal` nodes that `UnitCamo.add_markings(model,
  faction, number)` adds at the `Socket_Marking_*` nodes. The textures
  (Balkenkreuz, red star, white star, tactical numbers) are drawn at runtime by
  `UnitMarkings`; there are no image files.
- Colors are sRGB approximations of the historical paints named in each
  palette's `note` (e.g. Dunkelgelb RAL 7028, Olivgrün RAL 6003, Rotbraun
  RAL 8017, Soviet 4BO, US Olive Drab).
- **Shading rules** (prompt 203; the same in `env.gdshader`, see "Materials
  and shaders" below): the baked occlusion dims the light (`AO`,
  `AO_LIGHT_AFFECT`) and never the albedo; glass is a dielectric
  (`METALLIC` 0, `SPECULAR` 0.75, roughness 0.06); mud, dust and snow are
  skipped where a unit carries none; small patterns (ambush dots, paint
  flecks, track links) get an edge one pixel wide and fade into their mean
  before they are smaller than a pixel. A little relief from a height
  (`surface_bump`): track links 1.5 cm above the gaps between them, caked
  mud up to 1.5 cm, chipped paint 2 mm.

## Infantry

Squads (prompt 006) are catalog units made of soldiers: a squad file
`assets-src/blueprints/<faction>/squads/<id>.toml` lists the members (role,
formation position, gallery clip, note), `just squad <faction> <id>`
(`tools/blender/build_squad.py`) writes the Godot scene
`godot/assets/models/<faction>/<id>.tscn` that instances the soldier .glbs, and
the catalog `model` points to that scene. `just validate-squads` (also part of
`just validate-assets`) checks it. Details in [INFANTRY.md](INFANTRY.md).

Soldiers follow their own layout (prompt 005), described in [INFANTRY.md](INFANTRY.md):
one shared humanoid skeleton (Godot `SkeletonProfileHumanoid` bone names), smooth-shaded
organic body/helmet meshes with hard-edged angular pouches and weapons (prompt 213),
body and gear as skinned meshes, and the weapon on the extra bone `Weapon` with
`Socket_Muzzle`. Files: `assets-src/blender/<faction>/infantry/<role>.blend` and
mesh-only `godot/assets/models/<faction>/infantry/<role>.glb` (root extra `anim_library`),
plus 16 shared animation libraries under `godot/assets/models/infantry/anims/<lib>.glb`
and `animations.json` (built by `tools/blender/build_soldier.py` and checked by
`tools/blender/validate_soldier.py`).

## Environment objects (prompt 007)

Vegetation, props, buildings, bridges, boundaries and field fortifications: the
catalog faction `neutral` (`data/catalog/neutral.toml`). They are generated from
blueprints like units, but have their own builder, structure and checks.

```
data/catalog/neutral.toml                  main dimensions (real values, sources)
assets-src/blueprints/neutral/<id>.toml    assembly = "env", one [[variant]] per variant
        │  just env [<id> ...]   (tools/blender/build_env.py + kit/env.py, vegetation.py,
        │                         parts_neutral.py, buildings.py,
        │                         parts_dumps.py)
assets-src/blender/neutral/<id>.blend      generated, Git LFS
godot/assets/models/neutral/<id>.glb       exported, Git LFS
        │  just import   (env materials from godot/assets/materials/env/)
EnvLook.apply(model, biome)                biome look as instance uniforms
```

`catalog.all_blueprints()` leaves environment blueprints out, so `just units`,
`validate.py` and `lineup.py` only see units; `just validate-assets` runs
`validate_env.py` as a second step.

### Structure: variants

One .glb per catalog entry, all variants standing at the origin:

```
env_house_farm                 root empty: catalog extras, env_kit_version, env_variants (JSON)
├── Intact                     empty, extras damage = "intact", door_height_m
│   ├── Intact_Walls           walls, timber frame, windows, doors
│   ├── Intact_Roof
│   └── Intact_Floor           plinth, ground floor, upper floor
├── Damaged  (..._Debris)      damage = "damaged": shell holes, roof holes, rubble
└── Ruin     (..._Debris)      damage = "ruin": jagged walls, no roof, partial floor, rubble
env_tree_deciduous
├── Oak                        one mesh = one instanceable variant (Bark + Foliage surfaces)
├── Oak_Far                    distant version (<= 200 triangles)
└── ...
```

- **Single-mesh variants** (vegetation, rocks, props, fences, fortifications)
  are one `MeshInstance3D` each: one mesh resource per variant, ready for
  `MultiMesh` instancing (prompt 013). One surface per material slot, so a
  tree costs two draw calls (Bark, Foliage).
- **Modular variants** (buildings, bridges) are an empty with the parts
  `<Variant>_Walls`, `_Roof`, `_Floor`, `_Debris`, `_Tower` (buildings) or
  `_Deck`, `_Pier`, `_Rail` (bridges). Each part is one mesh resource; prompt
  020 can swap or combine parts per damage level. Buildings have the damage
  levels `Intact`, `Damaged`, `Ruin` as variants already now. The storey
  collapse (prompt 197) reads the parts of the map variant: top of `_Floor`
  = foot of the walls, lowest point of `_Roof` = eaves, storeys of about
  3 m in between (`storey_h` of the blueprint); a building needs `_Walls`
  to collapse storey by storey.
- Boundaries have the variants `Segment` (runs along Y; a segment starts with
  its post/end at -Y and chains every catalog length), `End` and `Corner`.
- Trench pieces (`Straight`, `Corner`, `Tee`, `End`) sit on a 5 m grid and are
  **sunken**: z = 0 is the terrain surface, the cut reaches down to -1.7 m; the
  spoil parapets lie 2 mm above the surface. Variant extras `terrain_cut`,
  `cut_depth_m`, `cut_width_top_m`, `cut_width_bottom_m` describe the
  depression that prompt 010/021 cuts into the terrain.
- Bridges: lowest point (abutment base / water level) at z = 0, extras
  `deck_height_m`, `span_m`, `deck_width_m` for placement over rivers
  (prompt 014). The span is parametric: the generator builds to the variant
  length (`Span8`, `Span12`, `Span16`; `Arch1`..`Arch3`). In the game the
  model is lowered by `deck_height_m` so its deck lies on the simulation's
  deck (`data/objects.toml`, [MAPS.md](MAPS.md#bridges)); the deck rule's
  roadway width matches `deck_width_m`.
- Long steel bridges (prompt 115): `env_bridge_steel_arch` (`Arch244`,
  `Arch120`: through arch with hangers and wind bracing, concrete piers at
  both ends) and `env_bridge_steel_approach` (`Span60`, `Span30`: plate
  girders on two half piers, so chained spans share them). Each has a
  collapsed variant `<Variant>Down` (`damage_of`, `fit = false`, same
  frame and `deck_height_m`: the span broke in the middle and hangs into
  the water, debris at the water level z = 0); the game swaps to it when
  the piece is destroyed. Parts `_Deck` (roadway, arch, girders), `_Pier`,
  `_Rail`, `_Debris`; 400–950 triangles.
- Grass clumps have the variant `Reeds` (prompt 014): six tall, narrow, nearly
  upright grass cards, about 0.45 m wide and 1.7 m high, for the reed
  decoration along banks.
- Telegraph poles have `Socket_Wire_NN` empties at the insulators for wires.

### Blueprint format

```toml
unit = "env_tree_deciduous"   # catalog id = file name
assembly = "env"
sunken = false                # true for trenches (measured below z = 0)

[[variant]]                   # first variant: the catalog size exactly
name = "Oak"                  # node name in Blender and Godot
part = "tree_broadleaf"       # generator (kit/vegetation.py, parts_neutral.py, buildings.py)
seed = 1                      # ... and its parameters (documented in the docstring)

[[variant]]
name = "Beech"
part = "tree_broadleaf"
size = [0.8, 0.8, 1.1]        # box = catalog length, width, height x size
# dims_m = [L, W, H]          # or an absolute box in meters
# fit = false                 # build exactly instead of scaling into the box
# role = "winter"             # free tag, stored as extras env_role
# damage_of = "Intact"        # damaged variant: checked not larger than Intact
# center = "ground"           # center the ground contact (default for trees, bushes)
```

Generators build into the target box; by default `fit` then scales the finished
variant exactly into it (vertex transform, object scale stays 1). Unknown
parameters are errors.

### Materials and shaders

No texture files: all patterns are procedural, so texture budgets are zero and
biome variants cost nothing.

- `godot/assets/shaders/env.gdshader` (opaque) with one material per slot in
  `godot/assets/materials/env/`, and `env_foliage.gdshader` (alpha scissor,
  double sided) for `Foliage`. Shared code: `env_common.gdshaderinc`.
- Vertex colors (`Color`, COLOR_0): R = ambient occlusion; G = wind weight on
  `Bark`/`Foliage`, edge wear elsewhere; B = wind phase on `Bark`/`Foliage`,
  height / 4 m elsewhere; A = material kind, `A = 1 - kind / 4`.
- Kinds per slot (kind 0 first): Bark oak / birch / palm / pine; Stone
  fieldstone / ashlar / concrete / brick; Plaster lime / adobe / whitewash /
  ochre; Roof clay tile / slate / thatch (also hay) / planks (prompt 075:
  Roof patina below); Wood weathered /
  fresh / creosote / charred; Paint field grey (`env_paint`) / warning red /
  white / rust; Metal steel / rust / galvanized / dark; Ground earth / spoil /
  mud / sand; Rock bedrock / scree (prompt 074); Lattice crossed panels /
  arcade frieze / fine mesh / solid painted iron (prompt 135; prompt 137:
  faces whose U is shifted by 10 000 are dark iron, dark fine mesh is
  glazing whose panes cover half).
- **Foliage cards** use a virtual atlas: the integer part of U selects the
  pattern (0 broadleaf, 1 needles, 2 palm frond, 3 grass, 4 flowers, 5 shrub,
  6 twigs, 7 solid hedge core, 8 far crown, 9 far conifer, 10 olive, 11 succulent
  (solid; kind 0 cactus green, 1 agave grey-green, 2 dry stalk, 3 fruit), 12 stone
  pine needle tufts, 13 vine leaves), the fraction is the
  position on the card. Card normals point away from the crown center for soft
  crown lighting.
- **Biomes**: `EnvLook.apply(model, biome, paint)` sets the instance uniforms
  `env_foliage`, `env_dry`, `env_snow`, `env_dust`, `env_paint`: green
  forest, dry olive desert with dust, winter with snow on upward faces and on
  needles. In the desert (prompt 089) the `Plaster` slot turns to mud brick
  in the tones of the sand (`plaster_mud` in `env.gdshader`, one house in
  six stays whitewashed), the dust has the sand's color, and palm fronds
  keep a fresh green that the dryness hardly touches. Shader colors are
  linear: pick them from sRGB targets, not by eye. The leafless `Bare` oak is the winter variant of deciduous trees.
  Military objects use `Paint`; pass a faction palette base color as `paint`.
- **Every world shader includes `cloud_shadow.gdshaderinc`** (prompt 087)
  and starts its `fragment()` with `CLOUD_FRAGMENT(<its SPECULAR>)`; shaders
  that write `BACKLIGHT` define `CLOUD_BACKLIGHT` before the include. It
  brings the `light()` that lets passing clouds dim the direct sunlight.
  Since prompt 203 `light()` does nothing for a pixel in shadow or turned
  away from the light (no cloud lookup, no diffuse, no specular term). A
  shader whose `SPECULAR` differs per pixel (glass) writes `cloud_specular`
  again at its end; one that needs the cloud share in `fragment()` anyway
  defines `CLOUD_SUN_IN_FRAGMENT` and writes `cloud_share` there (terrain).
- **Model space is Y up** (the glTF import turns Blender's Z up). A pattern
  that follows the height uses `p.y`: boards stand upright on walls, bark
  furrows run up the trunk, palm rings and the marks of the birch across,
  formwork joints of concrete lie level, the pine turns red from 8 m up.
  Until prompt 203 these used `p.z` (diagonal boards on gables, a dark
  birch).
- **No bare `step()` on a pattern** (prompt 203, `relief.gdshaderinc`):
  thresholds of a noise use `aa_step`, thin lines `aa_line`, joints and
  seams `roof_rows` / `bond` (box-filtered), and everything smaller than a
  few pixels fades into its mean (`roof_fine`, `pattern_fine`). A hard edge
  flickers as soon as the camera moves.
- **Baked occlusion and glass** as on the units ("Material system" above):
  `AO = ao * mix(0.45, 1, ao)` with `AO_LIGHT_AFFECT` 0.6 gives the
  brightness the darkened albedo had, without darkening what metal reflects.
- **Relief** from a height in meters (`surface_bump`, prompt 186 for roofs
  and brick, prompt 203 for the rest): rock (cracks 3 cm deep, bedding,
  grain), bark (furrows 1.6–1.8 cm, palm rings), board seams and mortar
  joints of ashlar (6–8 mm), formwork joints, corrugated sheet (ribs along
  the sheets, 7 per meter). It fades with the pixel like the color layers.
- **Wind** is set as material parameters `wind_strength`,
  `wind_direction`, `wind_speed`, `tree_sway`, `leaf_flutter` on the shared
  `bark` and `foliage` materials from the biome preset (prompt 015, 086).
  `wind_offset` (`env_common.gdshaderinc`, prompt 086) has three parts:
  the whole tree bends downwind with the height above its foot ((h / 20 m)²,
  from `VERTEX.y`, so no model needs new data and the far and shadow meshes
  move the same way), swinging slowly about a slight lean and pushed by the
  gust wave shared with the grass (`wind_common.gdshaderinc`); branches
  swing faster by the baked weight (G) and phase (B); leaves flutter
  (foliage only). Bark and foliage call it with the same arguments, so the
  crown stays on the trunk. The whole-tree bend is opt-in per kind
  (`env_bend`, `EnvLook.BEND`: oak 1.0, conifer 0.6, birch 1.35, palm 1.15;
  0 for everything else, so log houses, fences, bushes and hedges keep only
  the branch sway). Phase and tempo differ per tree (position, scale).
  Lying trees (`env_fallen`) are still. Thumbnails and the model gallery
  call `EnvLook.still_trees()` (wind 0), so their pictures stay the same.
- In the game the biome comes from the map (`map.toml`, prompt 015): unit
  palettes and `EnvLook` follow the preset's `camo_biome` and `env_biome`.
- **Charred** (prompt 041): the instance uniform `env_char` (0..1) blackens
  any environment mesh (`charred()` in `env_common.gdshaderinc`); the fire
  presentation sets it on objects that burned. No separate charred models,
  except the `Burnt` remains of the dumps.
- **Town and winter buildings** (prompts 041, 184) are blueprints of the
  `house` generator: `env_house_town` (three storeys, eaves to the street,
  flush gables, so several stand in a row), `env_town_house_arcade` (two
  storeys, clay-tile hip roof `roof = "hip"`, open two-arch ground-floor
  street arcade `arcade = ["+x", 2, 3.4, 2.15]` with recessed loggia,
  `storey_hs`, wrapping stone cornices `cornice = true`, stone window frames
  `window_frame = true`, segmental brick arch lintels `window_arch = true`,
  per-side `windows` and `double_mid`), `env_town_hall` (ashlar),
  `env_warehouse` (brick, loading doors), `env_house_log` (log walls, plank
  roof). Snow on winter maps comes from the biome look, not from extra
  variants.
- **Tunnel portals** (prompt 148): `env_tunnel_portal` (`@env_part("tunnel_portal")`
  in `kit/buildings.py`) provides masonry arch headwalls with flared wing
  retaining walls, voussoir rings, coping and dark throat backing in four
  variants (`Road`, `Rail`, `RoadCollapsed`, `RailCollapsed` with blasted rock
  rubble cones, `408/800 tris`, `8.00 × 11.50 × 7.80 m`), instantiated directly
  from `Map::tunnels()` by `tunnel_view.gd`.

- **Desert village** (prompt 059): ten house types from the generator
  `desert_house` (`kit/desert.py`, data-driven room blocks with flat roofs
  and parapets, roof rooms, outside stairs, barrel vaults, arcade,
  balcony; palm-trunk beam ends, drain spouts, shutters and grilles
  instead of glass, spalled plaster showing brick, sand drifts in
  `_Floor` with Ground kind 3), all with the door / courtyard side on +X:
  `env_house_desert_hut`, `_two`, `_long`, `_corner` (L), `_stair`,
  `_roofroom`, `_tall`, `_vault`, `_large`, `_shop`. `kit/desert_props.py`:
  the courtyard wall `env_wall_mud` (`Segment`, `Low`, `Broken`, `Gate`,
  `End`, `Corner`), the props `env_awning` (`Cloth`, `Wide`, `Palm`
  frond shelter), `env_jars`, `env_well_desert`, `env_cart_wood`,
  `env_market_stall`, and the landmarks `env_mosque` (whitewashed hall,
  dome, square minaret as `_Tower`; no writing, symbols or crescent) and
  `env_police_post` (colonial post with crenellations and watchtower; no
  insignia or flags). Mosque and police post have the church's budget
  (5 000). Nothing modern. Compounds of these objects:
  [MAPS.md](MAPS.md#desert-village-prompt-059).
- **Mediterranean village** (prompt 120): plants in `kit/vegetation.py`
  (`tree_stone_pine`: bare trunk forking under a flat umbrella of needle
  clusters plus flat closing cards; `tree_cypress`: a column of upright
  needle sprays and full-height fill cards; `tree_olive`: a gnarled
  trunk splitting into two or three stems and a loose crown of the new card
  pattern 10 `CARD_OLIVE`, small silver-grey leaves; macchia with the
  `bush` generator's new `leaf_kind` and `upright` parameters). Prompt 202:
  the stone pine's crown is an umbrella (flat underside, a low dome of round
  needle tufts, card pattern 12, limbs and twigs fanning out under it);
  `prickly_pear` (flat oval pads growing out of each other's rims, solid
  foliage of pattern 11, red fruits), `agave` (rosette of V-shaped leaves,
  optionally a dry flower stalk) and `vine_row` (a 6 m piece of a vineyard
  row: staked vines with large leaves of pattern 13, which keeps a fresh
  green in every biome). Colors written into the foliage shader are linear.
  Houses use
  `house` with the new parameters `shutters` (open wooden shutters at every
  window), `shop` (shop front) and `outside_stair` (masonry stair to a
  first-floor door), and a `[surface]` table (plaster color, monk-and-nun
  tiles); the church uses `church` with `campanile`, `wall`, `nave_top`,
  `ridge`. `kit/med.py`: `wall_field`, `terrace_wall` (embedded 0.8 m like
  grown rock) and `watch_tower`. Budgets: houses 3 000, the corner row
  house 4 500 and the town hall 6 000 (shutters at 60–90 windows); built:
  plants 255–721, houses 796–4 984 triangles.
- **City and coast buildings** (prompt 202): `apartment_block` gained
  `front` (street wall set back from the box edge), `stoop` (high stair
  with cheek walls to a raised door), `fire_escape` (iron platforms,
  railings and ladders at the given bays) and `top_cornice`:
  `env_house_brownstone` (dark brick stands for the sandstone),
  `env_block_tenement`, `env_loft_iron`, `env_warehouse_quay` (budget
  6 000 for the three blocks). `house` gained `door_gable` (the pointed
  gable over the door of `env_house_thatch`), `church` gained `windows`,
  `window`, `window_sill`, `choir_top`, `choir_ridge`, `belfry`
  (`env_church_large`); the new generator `memorial_arch`
  (`env_arch_memorial`). The towers with a spire had their belfry
  openings of the side walls in the middle of the church instead of the
  tower, which stretched the tower wall into the nave: fixed, `env_church`
  and `env_castle_chapel` rebuilt (prompt 214).
- **Coast defences** (prompt 202, `kit/coast.py`): `gun_casemate`
  (`fort_casemate_gun`: 2 m walls, stepped embrasure, wing walls, earth
  banks), `gun_ring` (`fort_coast_gun`: a pedestal gun with a shield in a
  concrete ring, variant `Flak` in a sandbag ring with the barrel raised),
  `coast_battery` (`fort_battery_concrete`: parapet, glacis, two gun
  platforms, traverses; variant `Disarmed`) and `fire_control`
  (`fort_fire_control`). The guns are part of the mesh, scenery without a
  weapon; concrete is Stone kind 2. 160-1 700 triangles (budget 2 000).
- **Scenery of camps, tracks and shores** (prompt 202, group E,
  `kit/field_props.py`): `truck_parked` (`env_truck_parked`: a generic
  3-ton lorry, canvas tilt, bare bows or open bed with crates), `gun_parked`
  (`env_gun_parked`: a light field gun with a shield and box trail, the
  spade kept off z = 0 so the wheels carry it; variant `Covered`),
  `plank_road` (`env_plank_road`, 4 m pieces), `hoodoo` (`env_rock_hoodoo`:
  layered needles with a cap rock), `ford_pole` (`env_pole_ford`),
  `rowing_boat` (`env_boat_rowing`: clinker hull, `Beached` heeled,
  `Upturned` resting on bow and stern) and `climb_steps` (`env_climb_steps`:
  log steps with a hand rope or a ladder; `rise` builds the piece on the
  38 % slope of the climbs and sinks it by half the rise, `env_embed_m`).
  Desert scrub `env_bush_camelthorn` uses `bush` with the twig pattern and
  the new `lift` (lowest cluster center, so no card of a low, wide shrub
  reaches the ground). The tent's canvas is its own kind (`Canvas` kind 1
  `tent`, olive) instead of the pale hessian.
- **Railway, mine and landmark buildings** (prompt 202, group E,
  `kit/landmarks.py`): `train_shed` (`env_station_hall`: a segmental iron
  roof glazed along the crown on cast-iron columns over two tracks),
  `loading_ramp`, `headframe` (`env_mine_headframe`: lattice legs, raking
  back legs, two sheaves, shaft house), `spoil_heap`, `mine_tubs`,
  `monument_tower`, `observatory` and `column_monument`. Their damage is
  cut the cheap way: a tilted plane removes everything above a broken line
  (bmesh bisect), rubble lies at the foot. With the existing generators:
  `env_block_tenement_stone`, `env_house_georgian` and `env_palace`
  (`apartment_block`, ashlar, slate saddle roofs), `env_cathedral`
  (`church` with the new `crown`: four flying ribs from corner pinnacles to
  a lantern with a short spire), `env_station` and `env_mine_hall`
  (`house`).
- **Water tower** (prompt 146, `kit/landmarks.py`, `water_tower`): the
  works' water tower of `red_canyon` (`env_water_tower`): a cylindrical
  steel tank (7 m across, 5.5 m high) with a conical roof and a gallery
  on four braced lattice legs 6 m apart, a riser pipe and a ladder, 20 m
  to the top; the variant `Tank` (`ground` parameter) is a ground storage
  tank of riveted steel (9.4 m across, 8 m high, a flat cone roof, a
  ladder). Built in meters (`fit = false`, the tank's `dims_m` for the
  check); damage cut the cheap way as the headframe: `Damaged` a holed
  tank top or dented shell, `Ruin` the legs buckled and the tank lying at
  the foot, or the shell torn open; 1 284 triangles for all six variants.
  Rules: vehicles stop at the legs, infantry walks under the tank; the
  `Tank` variants stop everybody; weak like a small house
  (`data/destruction.toml`, 1 500 points).
- **Apartment blocks** (prompt 078): generator `apartment_block`
  (`kit/blocks.py`), see "Apartment blocks" below.
- **City houses** (prompt 134): generator `city_house` (`kit/city.py`),
  see "City houses" below.
- **City landmarks and brick houses** (prompt 137): `city_house` and
  `kit/city_landmarks.py`, see "City landmarks and brick houses" below.
- **Spa town buildings** (prompt 139): `kit/spa_town.py` and `house`, see
  "Spa town buildings" below.
- **AO bake per variant** (prompt 059): `bake_env` bakes each variant (a
  child of the root with its parts) on its own; before, all variants
  standing at the origin shaded each other (inner variants came out
  darker). Models built before keep their old bake until rebuilt.

### Apartment blocks (prompt 078)

`env_block_desert` (four storeys, flat roof, one entrance),
`env_block_desert_long` (five storeys, two entrances, balconies; the
block of the reference pictures) and `env_block_town` (tenement: stone
plinth, five storeys, string course, cornice, saddle roof with blind
fire-wall gables, carriage passage), from the generator `apartment_block`
(`kit/blocks.py`, parameters in its docstring). Street side with the
entrances +X, courtyard side with the balconies −X; the box height is the
highest point (stair heads of flat roofs, chimney tops of saddle roofs).

- **Why a new generator:** `house` builds each wall piece as a closed box
  and each window from four boxes (about 80 triangles), and has no
  interiors; `desert_house` is a room-block plan with palm beams and
  shutters. `apartment_block` subclasses the shared `House` base (parts,
  `finish`).
- **Facade from single faces:** a strict grid of bays per side; the outer
  wall face is cut into piers and spandrels (one quad each, equal
  neighbours merged, split once at 1.5 m so the per-vertex AO keeps the
  ground shade at the foot); a window is four reveal quads, one recessed
  sash quad and a two-quad sill, about 15 triangles. An intact wall has
  one inner quad. Only walls cut by damage are built from closed boxes.
- **Sash windows** are one `Glass` quad whose UV is `102 + u, v` (v = 0 at
  the top): `env.gdshader` (`sash_window`) draws the white (some green or
  brown) frame, mullion, transom and glazing bars anti-aliased, dark panes
  with a faint sheen and curtains in some windows. About 12 % of the
  windows have closed shutters (`Wood`).
- **Stains:** `Plaster` cards 1 cm in front of the wall with UV `100 + u`
  (dirt streak under a sill, 60 % of the windows) or `101 + u` (soot
  plume over a burnt-out window). The card repeats the wall's plaster
  pattern (same slot, kind and position), so only the stain shows; 2
  triangles each (`wall_stain`).
- **Roofs:** flat roofs are `Plaster` slabs (top face in 2.5 m cells for
  the AO bake) and get the flat-roof patina of prompt 075; parapet with a
  concrete coping, stair heads over the entrances, black water tanks on
  concrete sleepers, chimneys at the parapets, metal vents, all placed by
  the design seed. The tenement's roof is clay tile (`Roof`) with
  chimneys on the ridge.
- **Damage levels:** `Damaged` tears one corner open over one or two
  storeys: the two walls get a jagged top falling towards the corner, the
  roof slab and the upper floor slabs are bitten off (a broken slab hangs
  into the room), the corner rooms show their floor, the partitions that
  close them and one between them, rubble on the floor and at the foot;
  6-10 windows are burnt out (dark room, soot plume), three blasted into
  larger holes, three shell holes in the piers. `Ruin`: one to two
  storeys of wall stumps whose top steps at the bays (so the window holes
  stay readable) with notches and higher corners, the ground floor, slab
  remnants along the walls and a leaning slab, partition stumps, rubble
  heaps of about 15 % of the height inside and along the walls (spoil,
  fieldstone, brick, plaster). Nothing outside the intact box.
- **Biomes:** `EnvLook` as for every house: the desert dusts the ochre
  plaster, forest and winter fit the tenement; snow lies on roofs,
  parapets, copings, sills and balconies.

### City houses (prompt 134)

The building family of a European city of the 19th century, after the
house types of `docs/.vorlagen/eisenturm/` (closed perimeter blocks of
tenements with courtyards, pale stone fronts, grey mansards, chamfered
corners; a palace of two curved wings; a quadrangle with a red roof), all
from the generator `city_house` (`kit/city.py`, parameters in its
docstring). `[[city_block]]` sets them in rings around courts
([MAPS.md](MAPS.md#maps-from-picture-sketches-prompt-088)).

| Id | What | Box (L × W × H) |
|---|---|---|
| `env_block_city` | straight piece: limestone, ground floor of shops, five upper storeys, continuous balconies on the second and the top storey, slate mansard with a dormer per bay, chimney rows on the party walls | 24 × 14 × 25 m |
| `env_block_city_b` | second front: cream plaster, shops in every bay, balcony on the top storey, some closed shutters | 20 × 13 × 24.8 m |
| `env_block_city_c` | third front: five storeys, lime plaster, flats on the ground floor, one balcony row | 16 × 13 × 21.6 m |
| `env_block_city_corner` | corner house: fronts +X and +Y, a 5 m chamfer with a shop, party walls at -X and -Y | 17 × 17 × 25 m |
| `env_block_city_wedge` | wedge house for acute corners of 50°: the tip (+X) cut 5 m wide with a shop, party walls square to the streets | 25.0 × 26.2 × 25 m |
| `env_block_city_gate` | gate house: a 4.2 × 4.0 m carriage passage from the street to the court | 12 × 14 × 25 m |
| `env_palace_wing` | curved palace wing (115 m radius, 15 m deep), three storeys, a two-storey colonnade of square pillars on the concave front, flat roof; 1930s style, no real building | 58.1 × 22.5 × 18.5 m |
| `env_palace_pavilion` | head pavilion: a cube of four storeys, flat roof, tall windows on all sides | 26 × 26 × 22.8 m |
| `env_quad_wing` | quadrangle wing: three storeys of ochre plaster, red clay-tile saddle roof ending in gables at the party walls | 40 × 13 × 18.9 m |
| `env_quad_corner` | quadrangle corner piece: four storeys, red clay-tile pyramid roof | 15 × 15 × 23 m |

- **Why a new generator:** `apartment_block` builds axis-aligned boxes;
  the family needs chamfered corners, wedge plans and curved wings. The
  plan is a polygon (`plan`: `rect`, `square`, `corner`, `wedge`, `arc`);
  every edge is a facade with a role: `street` (shops or an entrance,
  string course, balconies, cornice), `court` (plain windows), `front`
  (the colonnade of the palace) or `party` (a blind fire wall in plaster
  where the neighbour stands). The facade code is the one of
  `apartment_block` in the frame of each edge (piers and spandrels as
  single quads, sash windows as one Glass quad with UV 102, shop windows
  with UV 103, stain cards on plaster fronts). The plan is moved so that
  the bounds of the intact house sit on the origin (wedge: the apex of its
  street walls lies 17.66 m along +X; palace wing: the center of its curve
  111.53 m along +X; the generator of the map uses these offsets).
- **Roofs:** `mansard` (steep slate slope 3.0–3.2 m high and 1.2–1.3 m
  deep, a low slate deck, dormers over the window bays, the profile stands
  as a raised fire-wall gable at every party wall with a row of chimney
  stacks and pots on it), `hip` (red tile, gables at party walls, a pyramid
  on a square plan) and `flat` (a parapet with a coping, a stair head to
  the box height). Balcony railings are a dark iron band (one quad per
  side), not bars: at the camera's distances they read as a line.
- **Damage levels** as the apartment blocks: `Damaged` bites a hole of
  5.5–7.5 m into the top one or two storeys around a point of a street
  front (walls stepping down to it, roof, deck and gable gone there, the
  exposed floor slab, two partitions, a hanging slab, rubble inside and at
  the foot), 6–8 burnt-out windows, three blasted windows, three shell
  holes; `Ruin` keeps one to two storeys of walls stepping at the bays,
  slab remnants, a leaning slab, partition stumps, rubble heaps of about
  15 % of the height inside and rubble cones in front of the street fronts
  (at most 1.4 m out of the box).
- **Budget:** 6 000 triangles per variant like the blocks of prompt 078;
  built 1 980–4 690 (most for the palace wing's colonnade and the ruins'
  rubble).
- **Fronts in a street:** three straight pieces (24 / 20 / 16 m: stone,
  cream plaster, lime plaster; shops, balconies and storeys differ) let a
  block front be filled to within a few meters without repeating a house;
  the plaster fronts take their exact color per house from its position.

### City landmarks and brick houses (prompt 137)

The buildings of a northern European city around 1944 after the building
types of `docs/.vorlagen/uhrturm/` (no real building copied, neutral names;
catalog sources are building types). `[[council_hall]]`, `[[city_palace]]`,
`[[station]]`, `[[power_station]]` and `[[city_block]] family = "brick"`,
`curves = true` set them ([MAPS.md](MAPS.md#maps-from-picture-sketches-prompt-088)).

| Id | What | Box (L × W × H) |
|---|---|---|
| `env_block_brick`, `_b`, `_c`, `_corner`, `_wedge`, `_gate` | brick family of the perimeter blocks: the plans of the limestone houses of 134, one storey lower (five, `_c` four), dark red, yellow and red brick (`[surface] brick`), sandstone sills and bands, two oriels per street front (one on the gate house, over its passage), slate saddle roofs with gables and chimney rows on the party walls | as the limestone pieces, H 24.5 / 21 m |
| `env_block_city_curve`, `env_block_brick_curve` | curved piece, outer bend: 22 m of street wall on a radius of 120 m on the convex side (a block inside a ring road), radial party walls; the street wall's middle lies 6.45 / 6.62 m along +X | 22.0 × 14.5 / 14.0 × 25 / 24.5 m |
| `env_block_city_curve_in`, `env_block_brick_curve_in` | curved piece, inner bend: the street on the concave side (a block outside a ring road); street wall middle 5.98 / 6.15 m along +X | 24.4 × 14.5 / 14.1 × 25 / 24.5 m |
| `env_clock_tower` | neo-gothic clock tower: square ashlar shaft (sand) over corner buttresses, panelling ribs and pointed lancets in stages of 6 m, the clock stage at 58–70 m with a face of 6.6 m on every side, a louvred belfry, gallery with corner pinnacles, a steep slate spire with lucarnes and a finial; `Debris` band 96 × 24 m | 12 × 12 × 96 m |
| `env_council_hall`, `_end` | 60 m pieces of a neo-gothic hall on a quay: four storeys of 5.0–4.2 m, buttresses between every second window bay rising into pinnacles, a slate roof of 55°; the end piece hipped at +Y with a square tower of 11 m and a spire | 60 × 18 × 32.5 / 51.6 m |
| `env_city_palace`, `_wing` | classicist palace: middle piece of 50 m with a portico of seven giant columns and a pediment (22 m wide, 4 m deep), side wings of 30 m (symmetric), three storeys of pale ashlar, flat roofs behind a balustrade | 50 × 22 × 19.5 m, 30 × 22 × 17.3 m |
| `env_station_front` | head building of a terminal station: 66 m of red brick across the end of the shed, three storeys, hipped slate roof, a clock tower over the middle and two corner towers | 66 × 18 × 38.6 m |
| `env_station_shed` | one 40 m bay of the train shed: brick side walls (12 m, arched windows, pilasters), a segmental barrel roof of 63 m span rising to 30 m, five iron ribs, glazed in the middle (see-through glazing of the `Lattice` slot) and slated near the eaves, three platforms; open at both ends | 40 × 66 × 30 m |
| `env_power_station` | brick block of a power station of the 1930s: four tall floors (27 m to the parapet) with window strips, a glazed roof monitor of 90 × 14 m | 120 × 60 × 31 m |
| `env_chimney_tall` | power station chimney: square brick base, round tapering shaft with bands, corbelled crown blackened inside; `Debris` band 95 × 20 m | 10 × 10 × 95 m |
| `env_big_wheel` | big wheel of about 1900: a 61 m iron spoke wheel (two rims with a deep girder, spoke webs of see-through dark lattice), 30 wagons like small carriages between the rims, two braced A-frames on concrete pads, a boarding platform | 62.7 × 22 × 64.75 m |
| `env_railing_iron` | forecourt railing: `Segment` (6 m of see-through dark bars on a stone plinth, finials) and `Pier` (stone gate pier with a ball, 1.2 × 1.2 × 3.6 m) | 6 × 0.6 × 2.4 m |

- **`city_house` additions** (backwards compatible, the houses of 134
  rebuild unchanged): `ends` (roles of the rect plan's -Y / +Y edges: a
  street end is hipped), plan `curve` (`radius`, `chord`, `depth`, `facets`,
  `bend` out / in), `oriels` ([depth, bays wide]: a box out of the street
  wall from the second storey to under the cornice with glazed front and
  sides, a corbel and a slab), `buttresses` ([width, depth, rise]: between
  every second bay of the rich fronts, rising above the eaves into
  pinnacles), `portico` ([width, depth, storeys]: podium, columns,
  entablature and pediment before the main front; the rect plan steps its
  front back by the portico), `turrets` ([[x, y, size, top, spire, clock]]:
  square towers with window columns, a cornice, a slate spire and optional
  clock faces), `monitor` ([length, width, height] on a flat roof),
  `chimney_top`. Large ruins keep at most 40 rubble heaps (bigger ones);
  fronts longer than 40 m take a larger breach.
- **Fitting:** these houses are built in place: the intact variant fits
  with `center = "origin"`, and the catalog box is the built extent
  (`build_env` notes an intact variant that the fit scales), so the damaged
  variants stay in line.
- **Big wheel:** the intact wheel is a part of its own whose pivot is the
  axle (`wheel_axle_m`, `wheel_radius_m`, `wheel_wagons` as extras);
  `Intact_Wagons` holds all wagons for still pictures, `Intact_Wagon` one at
  the bottom that the game repeats round the turning wheel
  (`world/big_wheel.gd`). `Damaged`: the rim bent, three segments and
  thirteen wagons gone, two wagons on the ground; `Ruin`: three legs of the
  frames torn, the wheel fallen off and lying tipped towards +X, half of it
  broken away.
- **Tall towers:** `Damaged` cuts the clock tower in the clock stage and
  the chimney at two thirds (a slanted break, shell holes, rubble at the
  foot); `Ruin` keeps the lowest quarter. `Debris` is the band a fallen
  tower leaves (centered, foot end at -Y, the spire at +Y): the shaft in
  pieces, heaps of rubble, torn-up ground; the game lays it into the fall
  direction (`world/tall_tower.gd`).
- **Train shed:** `Damaged`: panes and part of a rib gone, glass and rubble
  on the platforms; `Ruin`: wall stumps, rib stumps at the walls, fallen
  ribs lying across.
- **Budget:** 6 000 triangles per variant; the power station, the shed bay
  and the big wheel at most twice that (12 000). Built: brick houses
  1 400–2 600, curved pieces up to 3 700, clock tower 1 150, chimney 660,
  council hall pieces up to 5 700, power station 6 700–10 800 (ruin),
  shed bay about 3 200, big wheel 3 600.

### Spa town buildings (prompt 139)

Building types of a small German spa town in the low mountains around 1944
(`docs/SOURCES.md`), module `kit/spa_town.py` plus `house` blueprints:

| Id | Generator | Box (L × W × H) | Notes |
|---|---|---|---|
| `env_ruin_wall` | `ruin_wall` | 20 × 3 × 8 m | curtain wall 2 m thick on a 3 m battered foot, broken crown 5.8–8 m (a side profile extruded across), slits, shrubs; `Breach` (old breach to its rubble cone), `BreachSide` (broken off at +Y, a notch); `Damaged` a fresh breach, `Ruin` a rubble bank with two stumps |
| `env_ruin_bastion` | `ruin_bastion` | 18 × 18 × 10 m | battered ring wall (28 segments of their own height), earth platform 3 m under the crown, embrasures to the field (-Y), the gorge and a ramp to the court (+Y) |
| `env_ruin_keep` | `ruin_keep` | 10 × 10 × 28 m | hollow, roofless, walls 2.5 m, entrance at 9 m; `Debris` 28 × 20 m |
| `env_ruin_palas` | `ruin_palas` | 32 × 15 × 15.7 m | empty shell, three storeys of window holes (one band per storey: `House.wall` takes one row of openings), beam holes, gable stumps, grass and rubble inside |
| `env_ruin_gate` | `ruin_gate` | 12 × 18 × 14 m | two towers 4 m wide beside a 10 m barrel-vaulted passage along Y |
| `env_lookout_tower` | `lookout_tower` | 7.6 × 7.6 × 27 m | quarry-stone shaft (four walls, so a broken tower shows them), dressed corners, corbelled crenellated platform, octagonal stair turret with a hood; `Debris` 27 × 15 m |
| `env_house_timber`, `_b`, `_c`, `_corner` | `house` | 11 / 8.5 / 13 / 12 m along the street | masonry ground floor (`ground_wall`), framed storeys, `_b` cross gable (`door_gable`) and jetty, `_c` shop and jetty, `_corner` hip roof |
| `env_villa`, `env_villa_brick` | `villa` | 16.3 × 13 × 15.5 m | main block by `house` (hip roof, stone frames, cornices), round tower oriel with a helm, veranda; plaster or brick |
| `env_spa_house` | `spa_house` | 70 × 18 × 19 m | middle pavilion (three storeys) and two wings (two storeys) by `house`, merged into one variant, a colonnade with a terrace on the garden side (-X) |

- **Castle masonry** is the `Rock` slot (grown rock of prompt 074: cracks,
  streaks, moss on the ledges), so the ruins read old and weathered; the
  first try with fieldstone looked like fresh concrete. Shrubs on the crowns
  are two crossed foliage cards (pattern 5) kept inside the box; flat ivy
  cards on the faces read as green discs and were dropped.
- **Half-timbering is a shader pattern** (`[surface]` keys `timber` =
  `dark`, `brown`, `red`, `grey`; `timber_from` = height of the lowest sill
  plate, the top of the masonry ground floor; `timber_storey` = storey
  height; instance uniform `env_surface_c`, `surface_timber` in
  `env_surface.gdshaderinc`): on every Plaster wall above `timber_from`
  plates at the storey lines, a breast rail and a rail over the windows,
  posts every 1.2 m and per bay (hashed with the house) a brace in the
  breast panel, a St Andrew's cross or a full-storey brace; solid bands with
  pixel-wide edges, faded into 38 % timber before a beam is a pixel. No
  geometry, no texture; the old `frame = true` beams of `house` are not used.
- `house` learned `ground_wall` (material and kind of the ground floor walls)
  and `jetty` (the ground floor stands back under the upper storeys on the
  long sides, joist ends under the overhang); existing houses build as before.
- Budgets: houses 3 000 (built 1 750–2 930), villas 4 500 (3 240–4 020, a
  tower and a veranda), great hall 5 000 (4 226, like the castle range of
  prompt 127), spa house 12 000 (8 950–11 750, twice a city house), castle
  pieces and the tower 3 000 / wall 2 000 (420–2 210).
- Damaged variants are not fitted: the generators build into their box and
  centered (the villa moves its asymmetric plan by its nominal bounds), so
  the intact fit scales by at most 2 %; rubble heaps are cut flat at the
  ground (`_heap`), or `env.ground` would lift a damaged variant.

### Alpine town buildings (prompt 141)

Building types of a town in an alpine valley around 1944 after
`docs/.vorlagen/alpenstadt/` (no real building copied, neutral names; catalog
sources are building types, `docs/SOURCES.md`). Module `kit/alpine.py` plus
`city_house`, `house` and `church` blueprints. `[[cathedral]]`,
`[[castle_ruin]] intact = true`, `[[airfield]]`, `[[rail_yard]]`, `[[rail]]
viaduct_m` and `[[city_block]] family = "alpine"` set them
([MAPS.md](MAPS.md#maps-from-picture-sketches-prompt-088)).

| Id | Generator | Box (L × W × H) | Notes |
|---|---|---|---|
| `env_block_alpine`, `_b`, `_c`, `_corner`, `_wedge`, `_gate` | `city_house` | the plans of the limestone houses of 134; H 23 / 20 / 16.8 / 21 / 22 / 20.5 m | five, four, three storeys of ochre, pink, light green and white plaster (`[surface] plaster`), an arcade walk on the street fronts (`arcade`), oriels, red clay or beaver-tail hip roofs with dormers (`hip_dormers`), gables on the party walls; `Plain`, `PlainDamaged`, `PlainRuin` with shops instead of the arcade (not `_c`, `_gate`) |
| `env_house_arcade` | `city_house` | 7 × 18 × 20 m | narrow old town house: two window axes, four storeys over two round arches, deep plot; `Plain` likewise |
| `env_cathedral_tower` | `cathedral_tower` | 11 × 11 × 56 m | one tower of the twin-tower front (two are placed): plastered shaft with stone pilasters and cornices in three stages, clock faces, louvred belfry, octagonal drum, green copper onion helm, lantern, small onion and cross; `Debris` band 56 × 22 m |
| `env_cathedral_nave` | `cathedral_nave` | 44 × 35 × 48 m | nave (19 m wide, eaves 20 m) with the west front between the towers (portal, pediment), transept across the full width, crossing dome on an octagonal drum with a copper roof and lantern |
| `env_cathedral_choir` | `cathedral_choir` | 16 × 19 × 27 m | straight bay and semicircular apse under red tiles |
| `env_fortress_wall` | `fortress_wall` | 20 × 4 × 12 m | intact curtain wall (2.6 m of grey dressed stone) with a roofed wall walk on posts; `Damaged` a fresh breach, `Ruin` a rubble bank |
| `env_fortress_tower` | `fortress_tower` | 12 × 12 × 26 m | round tower: stone shaft with slits, plastered top storey, conical tiled roof; door to the court (+Y) |
| `env_fortress_gate` | `fortress_gate` | 12 × 18 × 20 m | two towers beside a 10 m vaulted passage (as the ruin's gate), gate storey, hip roof |
| `env_fortress_hall`, `env_fortress_chapel` | `house`, `church` | 32 × 14 × 19 m, 20 × 10 × 26 m | the hall (barracks), the chapel with its tower |
| `env_hangar` | `hangar` | 40 × 30 × 13 m | corrugated cladding on a brick plinth, segmental roof on ribs, six sliding door leaves on the front (+X); `Open` with the leaves pushed aside |
| `env_airfield_tower` | `airfield_tower` | 14 × 10 × 13 m | control building of the 1930s: two storeys, flat roof, octagonal glazed control room, mast |
| `env_station_building` | `station_building` | 90 × 18 × 21 m | middle part (three storeys) and wings (two) by `house`, merged into one variant; platform with a canopy on the track side (-X), clock over the street door |
| `env_platform_roof` | `platform_roof` | 30 × 8 × 5 m | island platform (6 m, 0.55 m high) with an umbrella canopy on a row of columns; pieces join along Y |
| `env_engine_shed` | `engine_shed` | 50 × 22 × 13 m | brick shed for three tracks, arched doorways at +Y, smoke hoods on the slate roof |
| `env_signal_box` | `signal_box` | 10 × 6 × 10 m | brick ground floor, operating room with a window band, slate hip roof, outside stair |
| `env_viaduct_arch` | `viaduct_arch` | 20 × 8 × 16 m | one span of a masonry railway viaduct (rubble stone, the Rock slot; ashlar voussoirs, pier caps, cornice), half piers at both ends (spans share them), ballast and two tracks on top, the piers 6 m into the ground (`env_embed_m`); heights `Intact` 16 m, `H10`, `H13`, `H19`, `H22`, `H25`, each with `<height>Damaged` (broken parapet, holes) and `<height>Ruin` (the arch fallen: pier stumps, a rubble heap under the span, hanging rails) |

- **Arcade walk** (`city_house` `arcade = [depth, arch width]`): the ground
  floor openings of the street fronts are through-arches with round heads
  (spandrels in both faces of the wall and the soffit, six segments); behind
  them the walk's floor and ceiling and its back wall `depth` behind the
  street face with a shop window or (every third) a door behind every
  arch. The back walls of two fronts meet at the corner (the offset plan);
  at the party walls the walk runs on into the neighbour's. Not in the
  ruins. Only drawn: the house blocks up to its street front.
- **Variants with and without arcade:** the destruction tables swap to fixed
  variant names; a kind with several intact variants names their stages
  after them (`PlainDamaged`, `H19Ruin`). The simulation reads a placed
  variant ending in the class's damaged or ruin name as that stage, and
  `variant_for` (`crates/bridge`) shows `<map variant><stage>` when the
  object rules know it.
- **Green copper** (helms, the dome) is the Roof slot's kind 3 with the new
  `[surface] copper = 1` (`env_surface_c.w`, `roof_copper` in
  `env_surface.gdshaderinc`: standing seams every 0.6 m, patchy verdigris,
  darker streaks); the other roof faces keep their covering.
- **Camera at the cathedral** (the rule of prompt 078: the camera stays
  1.5 m above every building within 2 m): the towers are drawn by
  `world/tall_tower.gd` with the camera fade of `env_tall.gdshader` like the
  clock tower: when a tower stands between the camera and the ground it
  looks at, its upper part dissolves and the units at its foot stay
  visible (`--tower-shots --tower-id=env_cathedral_tower` on
  `alpine_town_test`, camera heights in `camera_heights.txt`).
- **Viaduct placement:** a span stands at the ground of its middle (not the
  lowest corner, `crates/bridge/src/objects.rs`); the map generator lays
  that ground so that the track runs straight (`gen_sketch/alpine.rs`
  `ground`).
- Narrow houses (fronts under 10 m) keep the rubble and the partition of a
  damaged variant inside their plan (`city_house`; longer fronts build as
  before).
- Budgets: houses 6 000 (built 1 460–3 190), cathedral nave 12 000 (twice a
  city house; built 1 120), tower and choir 6 000 (912, 455), fortress hall
  and chapel 5 000 (4 630, 2 310), hangar and engine shed 6 000 (1 570,
  1 640), station building 12 000 (11 740), the other pieces 3 000 (210–1 960).

### Southern city buildings (prompt 144)

Building types of a southern European city around 1944 after
`docs/.vorlagen/ockerstadt/` (no real building copied, neutral names, no
political signs; catalog sources are building types, `docs/SOURCES.md`).
Module `kit/south_city.py` plus `city_house` blueprints. `[[stadium]]`,
`[[palazzo]]`, `[[palazzine]]`, `[[sports_ground]]` and `[[city_block]]
family = "south"` set them ([MAPS.md](MAPS.md#maps-from-picture-sketches-prompt-088)).

| Id | Generator | Box (L × W × H) | Notes |
|---|---|---|---|
| `env_stadium_stand` | `stadium_stand` | 30 × 20 × 12.2 m | straight piece of an open stand: the field wall (+X, 1.4 m), twenty concrete terraces of 0.5 × 0.86 m to a walk at 11 m, the back parapet, the rendered outer face (-X) between pilasters with entrances and two rows of small openings, a cornice; two vomitories (a dark mouth laid on the steps between low walls). `Damaged`: a stretch of a third whose upper terraces fell into the hollow (broken slab, slabs and heaps on the steps, the face stepped down to it, holes); `Ruin`: a rough bank of rubble 3.5 m high over the section with stumps of the face, the field wall and raking beams. `Bank` (30 × 10 × 3.1 m): the low bank of a small ground, five steps and an earth slope (`BankDamaged`, `BankRuin`) |
| `env_stadium_curve` | `stadium_curve` | 24.9 × 20.74 × 12.2 m | the same section swept over 18° of a ring (field side at 60 m, outer face at 80 m); the center of the curve lies 69.63 m along +X from the origin (`curve_center()`); five make a quarter round |
| `env_stadium_gate` | `stadium_gate` | 30 × 20 × 18 m | in place of a straight piece: two pylons with the terraces on the field side and stair towers of 18 m outside (a grid of small windows, no lettering), a 10 m passage 7.5 m clear under a lintel carrying the upper terraces, open iron gate leaves |
| `env_block_south`, `_b`, `_c`, `_corner`, `_wedge`, `_gate` | `city_house` | the plans of the limestone houses of 134; H 21 / 23 / 17 / 21 / 23 / 21 m | five, six and four storeys of plaster in a southern paint per house (`[surface] plaster = "south"`), shops and workshops below, louvred shutters (`louvres`), single balconies with iron railings (`balcony_span`), hip roofs of 22° in monk-and-nun tiles (`roof = "mission"`) or a roof terrace (`_b`) |
| `env_palazzina` | `city_house` | 17.6 × 15.6 × 18 m | free-standing house (walls 16 × 14 m, plan `square`: four fronts), raised ground floor with the entrance, louvred shutters, balconies; `Intact` four storeys and single balconies on three floors, `B` three storeys, wide balconies and a roof terrace (13.5 m), `C` four storeys, a rusticated ground floor (`rustic`), one continuous balcony and a deep cornice; each with its stages |
| `env_palazzo_wing`, `env_palazzo_corner` | `city_house` | 40 × 15 × 22 m, 16 × 16 × 23 m | four storeys of 5.2 / 4.8 / 4.2 / 3.6 m, an ashlar ground floor (`rustic` 5.6 m), ochre plaster, a crowning cornice of 1.1 m, louvred shutters, hip roofs of monk-and-nun tiles; `Gate`: the wing with a passage 4.6 × 5 m into the court |
| `env_hall_concrete` | `hall_concrete` | 80 × 40 × 16.7 m | concrete side walls of 8 m between pilasters with a window band, a segmental concrete vault on ribs every 8 m standing out over it, a glazed lantern along the crown, gable ends with a lunette and a 5 m door. `Damaged`: holes in the vault, a door torn off; `Ruin`: wall stumps, rib stumps, fallen vault slabs on heaps |
| `env_kiosk` | `kiosk` | 3.6 × 3.6 × 4.2 m | octagonal kiosk: wooden panels, glazing, a serving hatch, a sheet roof with a finial (no lettering) |
| `env_fountain` | `fountain` | 10 × 10 × 3.6 m | a round basin of pale stone (rim 0.6 m) with water, a pedestal with a bowl and a finial (no figures) |
| `env_pitch_lines` | `pitch_lines` | `Football` 109.2 × 68.25 × 2.44 m, `Tennis` 23.87 × 12.85 × 1.07 m, `Track` 172.03 × 87.64 × 0.1 m | white paint (Paint kind 2) 6 cm over the ground, lines 0.25 m wide (a tenth wider than real so they read); goals with a dark net, the tennis net, the track's inner kerb |

- **`city_house` additions** (backwards compatible, the houses of 134, 137
  and 141 build as before): `louvres` (two louvred leaves folded back beside
  every window and balcony door of the fronts, a closed pair on shut
  windows: Wood quads with UV `1104 + u`, `louvre_shutter` in
  `env_body.gdshaderinc` draws frame, rail and slats and paints the leaves
  per window green, brown or grey-green; the leaves narrow where the next
  opening is close), `rustic` (the outer walls below that height are
  ashlar, Stone kind 1: a rusticated ground floor), `balcony_span` (single
  balconies on the window bays instead of continuous ones, railing ends
  closed), `hip_cap` (a flat cap over what a hip roof leaves open by the
  party walls of corner and wedge plans; the alpine corner house of 141
  probably has that opening too: its roof lacks the flat faces; not
  rebuilt here).
- **Plaster** (`[surface] plaster`): new values `yellow` (a saturated
  yellow) and `south` (a southern paint per house from the house's position:
  ochre twice, light ochre, terracotta, yellow, old pink, salmon, sand;
  `plaster_south` in `env_body.gdshaderinc`), so a street of the same kind
  is not one color.
- **Stands are a swept section** (`Sweep`: straight along Y or round a center
  on +X): field wall, risers and treads, walk, parapet and face as ruled
  strips, the section closing the ends; the damaged and ruined stretches
  are built per section of the length. Concrete is Stone kind 2, the outer
  face Plaster with `[surface] plaster = "cream"`.
- Budgets: the tenements, palazzo pieces and the hall 6 000 like the city
  houses (built 1 790–3 470), the palazzina 4 500 (four fronts of shutters
  and balconies; built 3 100), stand pieces 3 000 (830–1 160), kiosk and
  fountain 800 (160, 450), line markings 1 500 (the track's lines and kerb,
  1 300).

### Polder buildings (prompt 151)

Building types of a Dutch polder land around 1944 after
`docs/.vorlagen/polder/` (no real building copied, neutral names; sources
in the catalog and `docs/SOURCES.md`). Module `kit/polder.py` plus `house`
blueprints; `[[canal]]`, `[[dike]]`, `[[polder]]`, `[[crossing]] kind =
"lock"` / `"weir"` and `[[gable_row]]` place them
([MAPS.md](MAPS.md#maps-from-picture-sketches-prompt-088)).

| Id | Generator | Box (L × W × H) | Notes |
|---|---|---|---|
| `env_windmill` | `windmill` | 14.3 × 20.2 × 30.1 m (`Polder` 12.66 × 16.77 × 21.99 m) | gallery mill: octagonal brick base of two storeys (10.4 m), a timber stage round it at 7.2 m, the thatched octagonal body (Roof kind 2) with dark corner posts to 18.6 m, a boat cap to 21.6 m, the windshaft, four lattice sails of 12 m (white stocks, cross bars every 0.8 m) on a hub at 20 m in front of the cap (-Y), the tail with the winding wheel down to the stage (+Y); `Polder`: a thatched ground-sailer on a low plinth, cap at 14.6 m, sails of 10 m. The sails are the part `<Variant>_Sails` with its pivot on the hub (extras `mill_hub_m`, `mill_radius_m`); `Damaged`: a sail gone, one broken, holes, the stage broken, pieces on the ground; `Ruin`: the base as a broken stump, the burnt cap and sails on the ground. Built in meters (`fit = false`) |
| `env_farm_polder` | `house` | 28 × 12 × 11 m | long brick farmhouse, house and stable under one hipped roof with a deep eave: thatch (`Intact`) or red tiles (`Tile`), each with its stages |
| `env_house_gable` | `house` | 12 × 6.5 × 14 m (`B` 12 × 7 × 17.2 m, `C` 12 × 6.5 × 15 m) | narrow brick house, gable, door and street front at +Y, party walls ±X without windows (rows): `Intact` three storeys and a stepped gable, `B` four storeys, a shop and a stepped gable, `C` three storeys and a neck gable (new `house` switch `neck_gable`: the full width to a shoulder at 38 % of the rise, two courses in to a neck of 44 % of the width with stone scroll blocks, a small pediment) |
| `env_house_gable_corner` | `house` | 11 × 9 × 17.8 m | the corner house closing a row: four storeys of dark brick, stepped gable to the main street (+Y), door and shop to the side street (+X) |
| `env_lock` | `lock` | 20 × 50 × 4.3 m | a brick chamber 12 m wide and 40 m long along X between walls 2 m thick with wing walls, stone coping and bollards, two pairs of mitre gates with white balance beams, a fixed bridge across the middle along Y (deck 3.6 m, white railings); `Gate20` only (`deck_height_m` 3.2, no stages) |
| `env_weir` | `weir` | 28 × 5.4 × 5.5 m | six brick piers with cutwaters, five wooden sluice gates in steel frames raised over the water, their hoists, a service bridge along Y (deck 3 m, railings); `Span28` only (`deck_height_m` 3.4) |
| `env_pump_house` | `pump_house` | 18 × 10 × 20 m | steam pumping station: an engine house by `house` (two tall storeys, arched windows, slate hip roof) in the front 13.5 m, a square brick chimney of 20 m at the back, the outlet head at the front; the chimney broken at two thirds (`Damaged`) or a stump (`Ruin`) |
| `env_tree_deciduous` `Willow` | `tree_broadleaf` | 7 × 7 × 8 m | the pollard willow of the ditches: a thick trunk of 3 m, a round head of shoots |

- **Turning sails** (presentation, `godot/scenes/world/windmill.gd`): the
  windmill is drawn as a node of its own like the big wheel; the intact
  mill turns its sails (one turn in 9 s) about the windshaft and stops for
  good at the first damage; the stages swap to `Damaged` / `Ruin` or
  `PolderDamaged` / `PolderRuin`.
- **Lock and weir** are crossings: the renderer lowers them by their
  `deck_height_m` like the bridges (`DECK_IDS` in `map_objects.gd`).
- The validator allows the part `_Sails`. The drawbridge of the template
  (white beams with a counterweight) is not built: side canals use the
  timber and stone bridges (prompt 151, decision).
- Budgets: houses 3 000 (built 1 900-2 380), the corner house 4 500 (3 442,
  shop and windows on three sides), mill 3 000 (1 842), lock and weir 3 000
  (872, 1 560), pumping station 3 000 (2 012).

### Hedgerow bank (prompt 147)

The bocage hedgerow of Normandy in 1944 (sources in the catalog and
`docs/SOURCES.md`): `env_hedge_bank`, kit part `hedge_bank` in
`kit/parts_neutral.py`, pieces along Y that join end to end with an overlap
(8 m pieces 7.6 m apart at most). `[[bocage]]` sets them
([MAPS.md](MAPS.md#maps-from-picture-sketches-prompt-088)).

| Id | Variant | Box (L × W × H) | Notes |
|---|---|---|---|
| `env_hedge_bank` | `Segment` | 8 × 2 × 3.8 m | earth bank 1.2 m high and the full width at its foot, grown over (a rigid surface of the foliage shader, kind 0, with grass cards on its flanks), its ends sloping down; on the crest a dark hedge (kind 3) of nine lobes and leaf cards; 1 702 triangles at most (the `Tree` piece) of 2 000 |
| | `Tree` | 8 × 7.06 × 9.06 m | the same with an oak growing from the crest (trunk, five limbs, 80 leaf clusters of the dark kind); not fitted (`fit = false`), its hedge 3.8 m |
| | `Thin` | 8 × 2 × 2.4 m | a gap in the growth: five low lobes at the ends, the bank bare in the middle |
| | `Short` | 4 × 2 × 3.8 m | a short piece for runs under 8 m and the ends at gaps |

Every variant has a `<Variant>_Far` mesh (the bank and the hedge as two
plain lofts, the tree as crossed crown cards; about 110–130 triangles): the
renderer draws it beyond 220 m and casts the near pieces' shadows with it
(`map_objects.gd`, as for trees), so the tens of thousands of pieces of a
bocage map cost little in the distance.

### Iron tower (prompt 135)

`env_tower_iron` (generator `iron_tower`, `kit/tower.py`): the 312 m lattice
tower after the published sizes of the Paris tower of 1889 as it stood in
1944 (docs/SOURCES.md; in the game only "Iron tower"): four legs on masonry
bases 25 m square at the corners of the 125 m base, curving from 54° at the
foot to the vertical, decorative arches (74 m, 39 m high) under the first
platform (57.63 m), the legs joining into the shaft above the second
(115.73 m), the gallery of the third (276.13 m), the campanile and lantern
to 300 m and the flagstaff to 312 m. No antennas, no advertising; painted
yellow-brown.

- **Lattice as a pattern, not geometry:** the corner chords of every leg and
  of the shaft (boxes along the curve), the decks, friezes, pavilions and
  cabins are bodies; the bracing between the chords is one quad per face
  and ring of the `Lattice` slot. One UV unit is one panel with its frame,
  its cross and a light cross of the half panels (`env_lattice.gdshader`,
  procedural and tiling, no texture file); the kinds draw crossed panels,
  the arcade frieze of the first platform, fine mesh (railings, arch
  girders) or solid painted iron. Alpha test with a 4 × 4 screen dither and
  filtered lines (`aa_line`): lines thinner than a pixel keep their mean
  coverage instead of flickering. Shadow passes draw the lines 1.8 times as
  wide.
- **Camera fade** in the same shader (docs/ARCHITECTURE.md "Iron tower"):
  when the tower stands between the camera and the ground it looks at, the
  part above a cut under the line of sight dissolves.
- **Variants:** `Intact` (with `Intact_Far`: no chords, coarse panels, about
  1 000 triangles, drawn beyond 1 100 m); `Damaged` (the shaft broke at
  190 m, a 45 m piece hangs bent from the break, twisted girders and the
  crushed lantern lie between the -X legs; burn marks in the game through
  `env_char` in patches); `Ruin` (four stumps of 44–58 m, each leaning
  4–9° and broken off with chords of different lengths, the +X arch, a
  hanging piece of the first platform's frieze, rubble at the feet);
  `Debris` (the band a fallen tower leaves: 250 × 40 m, centered, foot end at
  -Y, lantern at +Y: four lying pieces of the shaft crushed and slewed, the
  second platform, the gallery and the lantern, 46 torn plates and twisted
  girders, torn-up earth; maps never place it, the game lays it into the
  fall direction). Parts `_Tower` (iron), `_Floor` (bases), `_Debris`.
- `validate_env.py` checks it like a building (`Debris` against its
  `dims_m`); the thumbnail shows `Intact`.

### Roof patina (prompt 075)

`godot/assets/shaders/env_roof.gdshaderinc`, included by `env.gdshader`.
Roofs look used: weathered, stained, patched, overgrown. Everything depends
only on the position on the model and the per-house seed `v_seed`, so the
same house always looks the same and nothing wanders with the camera.

- **Roof frame:** `roof_frame()` derives from the model position and normal
  the plane coordinates (`uv.x` along the ridge, `uv.y` down the slope, in
  meters), the distance from the ridge (houses are built with the ridge
  above the model origin, `kit/buildings.py gable_roof`), north / west
  facing, and the pixel footprint `fw`. Stage 1 of the prompt: the models
  carry no ridge, eave or chimney data. The roof snow of prompt 080 uses it.
- **Age per house** (`roof_age`): about 12 % new, two thirds weathered, a
  fifth very old; scales every other layer.
- **Shared layers** (`roof_weather`, `roof_growth`, `roof_desert`): large
  stains (darkened, bleached, damp-green), dark streaks down the slope
  (denser under the ridge), a darker, dirtier eave and a washed-out ridge,
  moss in the joints and at the eave (more on the north side and on old
  roofs), pale lichen dots; in the desert no growth, bleached, sand in the
  joints.
- **Per covering:** clay tile (courses of 17 cm, tiles 21 cm in a half
  bond, wavy rows, slipped tiles, strong tone per tile, groups of repaired
  tiles in fresher or foreign tone, five base colors from bright brick red
  to dark brown and weathered grey brown); slate and the dark cement tiles
  (grey plates, lime and lichen patches, replaced bluish plates); thatch
  (barns since prompt 075, haystacks, hay bales: courses of 35 cm with
  frayed edges, fibres, frayed dark patches, moss cushions, fresh straw to
  silver grey with age); planks (boards down the slope, seams, butt
  joints, newer boards, green on the weather side); corrugated `Metal`
  kinds rust and galvanized (`sheet_patina`: sheets 0.9 x 2.4 m, matte and
  bright sheets, rust at the seams and in runs below the fastener rows; the
  depot roof is galvanized since prompt 075); upward faces of `Plaster`
  (`flat_roof_patina`, flat desert roofs: grime rims and dust from the
  baked occlusion, water stains, fine cracks; wall colors unchanged).
- **Colors** are composed in sRGB and converted to linear albedo at the end
  (`roof_linear`); the old linear values read pale salmon. Judgement values
  for rural Central and Eastern Europe around 1940, [provisional].
- **No flicker:** tile rows and joints are box-filtered (`roof_joint`,
  exact for any pixel footprint) and fade to their mean below about 2.5
  pixels per row; per-tile tones, lichen dots, fibres and cracks fade by
  `roof_fine(fw, size)` before they reach 2 pixels. Stains, streaks, age
  and the eave gradient carry the far view.
- **Order:** patina, then edge wear, dust, roof snow (prompt 080, below)
  and soot; damaged roofs and roof debris get the patina of their house
  (same seed).
- **Checks:** `just roof-shots [dir] [map]` (village at 15-350 m and like
  the reference, all coverings side by side, twenty equal houses, damaged
  and charred houses; forest by day, low sun and night, desert, winter),
  `just ground-motion --roofs --png` (flicker on roof windows of
  `town_small`), `just objects-bench` (line "village").

### Roof snow (prompt 080)

`godot/assets/shaders/env_snow.gdshaderinc`, included by `env.gdshader`.
On winter maps the snow on roofs is a blanket with a clear edge instead of
a color blend: it stays along the ridge and the eave and has slid off in
between. It replaces `snow_cover()` on roof pixels only: the `Roof` slot
(clay, slate and cement tiles, thatch, boards; also haystacks and bales),
the sloped faces of the corrugated `Metal` kinds and the flat roofs
(upward `Plaster` faces). Everything else (walls, sills, chimney tops,
fences, rocks, trees) keeps `snow_cover()`, so a chimney gets its cap from
its top face. Shader only: no snow geometry, the models are unchanged.

- **Blanket or nothing:** `roof_snow()` builds a signed distance `d` (m,
  > 0 in the snow) and thresholds it, smoothed over 1.2 pixel footprints
  (`RoofFrame.fw`), so the edge is sharp near and never flickers far.
- **Where it lies:** `u` runs from the ridge (0, the model origin) to the
  eave (1); the eave distance comes from the mesh bounds, set per mesh as
  the instance uniform `env_roof_box` (`EnvLook.set_roof_box()`, called by
  `EnvLook.apply()` and `map_objects._apply_look()`). Layers: a ridge band
  whose lower edge is jagged (a 2 m wave, tongues hanging down, 20-40 cm
  bites), a broad eave band with a wavy upper edge, lanes where nothing
  slid (ridge and eave joined), floes on the free roof, a filled middle
  with a lot of snow, holes when the snow is thin.
- **How much stays:** `c = hold x pitch x amount / 0.85 x sun x lee x
  house`: covering (thatch 1.35 with soft edges, sheet 0.7 with a narrow
  ridge band and a long free middle, others 1.0), pitch (`n.y` 0.2-0.72:
  steep spires and towers stay almost bare), sunny side (towards the
  winter sun, south-east) up to 22 % less, lee side (along the wind of the
  biome) up to 15 % more, per house and roof side 0.78-1.22 from `v_seed`.
  `env_snow` 0.3 gives a thin, holey blanket, 0.85 (winter) the reference
  look, 1.0 a nearly closed roof.
- **Thickness, faked:** the outward edge faces of the roof slabs (eave,
  verge, ridge cap) turn white under snow and read as the blanket's front;
  only on buildings (mesh bounds over 4.8 m), so bales keep bare sides. A
  dark line (up to 65 %) runs under the blanket's edge on the free roof;
  the normal bends over at the lower edge of the ridge band (downhill) and
  the upper edge of the eave band (uphill).
- **Color:** `snow_cover()`'s white a touch lower (0.86 / 0.88 / 0.92
  linear) so noon sun does not burn out, a faint grain, warmer on the
  sunny side, bluish on the shady side; roughness 0.8, no metal.
- **Flat roofs:** a closed blanket with holes only when the snow is thin.
- **Fire and damage:** no roof snow where `env_char` is above about 0.3;
  holes of damaged roofs have no slab, so no snow; ruins keep only their
  rafters (Wood, `snow_cover()`).
- **Cost:** only on roof pixels and only with `env_snow > 0`; the shadow
  pass is untouched. Checks: `just snow-shots`, `just objects-bench
  winter_village --roofs-bench`, `just ground-motion --snow-roofs`.

### Surfaces per building (prompt 186)

A blueprint may set an optional `[surface]` table (top level, beside
`unit` and `assembly`); without it a building looks as before. Every key is
optional:

| Key | Values | Effect |
|---|---|---|
| `plaster` | `lime`, `cream`, `ochre`, `ochre_red`, `pink`, `grey_green`, `white`, `yellow` (prompt 144), `south` (prompt 144: a southern paint picked per house) | plaster color of the whole building (instead of the paint picked per house); wins over the desert mud plaster |
| `spall` | 0–1 | share of fallen-off plaster; brickwork shows through, more near the ground and at edges, the broken edge darker and 1.5 cm proud |
| `brick` | `red`, `yellow`, `dark` | brick color under the plaster and of brick walls (Stone kind 3) |
| `bond` | `stretcher`, `english` | brick bond (English: every other course of headers) |
| `stone` | `sand`, `pale`, `grey` | prompt 137: tone of ashlar walls (Stone kind 1): golden sandstone, pale limestone, grey (without it as before); packed as tens into the bond component |
| `roof` | `clay`, `mission`, `beaver`, `spanish`, `slate` | covering of the Roof slot: clay tiles (without the per-house slate swap), monk-and-nun, beaver tail, S pan, slate |
| `roof_row` | 0–0.6 m | course height (0 = the covering's own: 17, 36, 15, 33, 20 cm) |
| `roof_missing` | 0–0.4 | share of missing tiles (battens and the dark roof space show) |
| `moss` | 0–3 | factor on moss and lichen (1 = as before) |
| `timber` | `dark`, `brown`, `red`, `grey` | prompt 139: half-timbering drawn on the Plaster walls (timber color) |
| `timber_from`, `timber_storey` | 0–12 m, 2–4.5 m | prompt 139: height of the lowest sill plate (top of the masonry ground floor) and storey height of the framing |
| `copper` | 0–1 | prompt 141: 1 = the Roof faces of kind 3 are green copper sheet (helms, domes; `env_surface_c.w`) |

**Transport:** `build_env.py` checks the table (`kit/env.py`,
`surface_props`: unknown keys and values are errors) and stores it as the
glTF extra `env_surface` (JSON). Godot packs it into two instance uniforms,
`env_surface_a` and `env_surface_b` (prompt 139: and `env_surface_c`; `EnvLook.surface_of`, layout in
`env_surface.gdshaderinc`), and sets them only on buildings that have a
table: `EnvLook.apply` for single models (thumbnails, gallery, base
buildings, preview) and `map_objects.gd` once per kind on its MultiMesh
nodes and swapped variant nodes. The values are per building type, not per
face; per-face choices stay with the slots and their four kinds (vertex
color A), so no existing model had to be rebuilt. The per-house seed still
varies tones, age and stains. The names must match in `kit/env.py`
(`SURFACE_NAMES`) and `env_look.gd` (`PLASTERS`, `BRICKS`, `BONDS`,
`ROOFS`).

**Relief:** fine structure is a normal perturbation from a height in meters
(`surface_bump` in `relief.gdshaderinc`, bump mapping from screen-space
derivatives), never geometry: tile courses step at their lower edge (clay 3 cm, slate 1.4 cm,
for every roof), monk-and-nun and S pans have their profile across, mortar
joints are 6 mm deep (every brick wall), spalled plaster stands 1.5 cm
proud. It fades out with the pixel footprint like the fine color layers
(`roof_fine`): at the start zoom most roofs look as before, the relief
shows up close. No relief under snow.

**Trying values:** `just building-sheet <id> --surface=plaster=ochre_red,spall=0.5,roof=mission`
puts a table on a model without changing its blueprint. The unit web page
draws buildings in flat slot colors and does not show these surfaces.

Cut stone at corners (`quoins`), dressed window frames (`window_frame`),
segmental brick arch lintels (`window_arch`), wrapping cornices (`cornice`),
ground-floor round-arch arcades (`arcade`) and hip roofs (`roof = "hip"`) are
now supported by `house()` (prompts 184, 219).

### Grown rock (prompt 074)

`kit/rocks.py`, slot `Rock` (env.gdshader slot 16). The building block is
`rock_block`: the convex hull of jittered points in a box (the four foot
corners exactly on the cell corners, three rings tapering upwards, a few top
points), its upper corners and flanks chopped by random fracture planes
that never reach the foot, near-coplanar hull triangles merged, sharp edges
bevelled (edge wear in G), no bottom cap. Blocks stand on rectangular
cells, so a group covers its blocking box at the ground and leaves dark
joints (AO bake) between the blocks. All from the variant seed.

| Generator | Catalog id | Variants | Build |
|---|---|---|---|
| `rock` | `env_rock` | Medium, Small (deco stone, no bevel), Large | one block |
| `rock_slab` | `env_rock_slab` | Field, Long, Broken, Small, Wide, Strip | roundish outline cut into Voronoi slabs with joints, rim pieces sometimes left out, each slab tilted, chamfered, some lower; at most 0.3 m above ground |
| `rock_outcrop` | `env_rock_outcrop` | Group, Block, Split, Pair, Leaning, Layered | blocks on the cells of a layout (single, split, pair, leaning, group of four), `layers` stacks bedding layers; chips at the foot |
| `rock_massif` | `env_rock_massif` | Ridge, Long, Short, High, Double | `cols` blocks along the length in one or two rows, high in the middle, low at the ends (pieces overlap into ridges), a lower flank block beside, stacked blocks on top; `<Variant>_Far` (same cells, no bevel, fewer points) |
| `rock_cliff` | `env_rock_cliff` | Straight, Long, High, Buttress, Corner, End | asymmetric modular cliff walls (prompt 243): `+Y` along wall, steep craggy `+X` valley front with staggered ribs, deep clefts, upper crown ledges, leaning foot buttress blocks and scree, stepped `-X` slope shoulder, `env_embed_m = 3.0 m`; `<Variant>_Far` (≤ 450 tris) |

**Embedded foot:** the generators record `env_embed_m` (extras); `fit`
then scales only the part above z = 0 to the box height and keeps the foot
at -embed, and `validate_env.py` measures the height above z = 0 and
expects the lowest point at -embed. In the game the foot sinks into slopes
(placement: [ARCHITECTURE.md](ARCHITECTURE.md#grown-rock-prompt-074)).

**Shading:** `rock_albedo()` in `env.gdshader`, in world space (neighbouring
blocks and overlapping pieces continue the pattern): base color of the
terrain's rock layer (`gen_textures.rs` `rock`) times the biome's rock tint
(`layer_tint[8]`), recognized from the look uniforms; tops brighter and
warmer than the flanks by the normal, bedding bands, two crack noises,
dark water streaks down the flanks, lichen and moss on top (not in the
desert), pale lichen spots, a darker foot (height in B); half the usual
desert dust; snow from the shared snow cover. [provisional] colors.

Sizes from the reference pictures' scale (houses about 8 × 5 m, telegraph
poles about 7 m, trucks, soldiers), uncertain by about ±30 %: slabs 2–8 m
wide, outcrops 3.6–7.8 m and 2.5–4.8 m high, ridge pieces 12–25 m and
5–9 m high. `just env-lineup build/renders/env env_rock_slab
env_rock_outcrop env_rock_massif` shows them with the figure and the tank.

### Distance: far meshes instead of impostors

Trees have a `<Variant>_Far` mesh: low trunk plus three crossed and one or two
horizontal crown cards (18–26 triangles) with a far crown pattern.
`EnvLook.set_far_ranges(model, 180)` switches near and far by Godot visibility
ranges with a fade. Reason: Godot's automatic mesh LOD cannot simplify alpha
cards well (it removes whole cards and the crown falls apart), and baked
impostor textures would need texture files and an atlas per biome. A crossed-
card far mesh keeps the biome tint and wind of the shader. At 600 m (the
farthest camera) a 25 m tree still covers about 80 px, so the far mesh is not
needed below ~150–200 m; prompt 016 measures the switch distance.

Prompt 013 places the objects on the maps as MultiMesh instances and switches at
220 m per 128 m chunk. Near trees cast their shadow through a shadows-only copy of
the far mesh, and `env_foliage.gdshader` draws leaf and needle cells with a cheap
one-hash pattern in directional shadow passes and beyond `detail_distance` (70 m):
the 3 × 3 leaf-cell search over a whole wood in four shadow cascades cost most of
the frame ([ARCHITECTURE.md](ARCHITECTURE.md#map-objects-and-decoration-presentation-only)).

### Budgets (per variant)

| Category | Triangles | Note |
|---|---|---|
| Tree | ≤ 2 000 (far ≤ 200) | per variant, not per file |
| Bush / grass clump / rock | ≤ 500 / 50 / 300 | |
| Rock slab / outcrop / ridge piece (prompt 074) | ≤ 300 / 1 500 / 3 000 (ridge far ≤ 300) | `BUDGET_OVERRIDES`, `FAR_BUDGET_OVERRIDES` in `kit/env.py` |
| Rock cliff wall (`env_rock_cliff`, prompt 243) | ≤ 4 000 (far ≤ 450) | `BUDGET_OVERRIDES`, `FAR_BUDGET_OVERRIDES` in `kit/env.py`, `tools/glb_check.py`, `building_preview.gd` |
| House / church, mosque, police post | ≤ 3 000 / 5 000 | per damage variant, all parts together |
| Corner row house / Mediterranean town hall (prompt 120) | ≤ 4 500 / 6 000 | per damage variant; shutters at every window |
| Apartment block (prompt 078) | ≤ 6 000 | per damage variant; 100-170 windows of about 15 triangles plus roof furniture and, when damaged, interiors; built: 2 600-4 800 |
| City house, palace wing and pavilion, quadrangle pieces (prompt 134) | ≤ 6 000 | per damage variant; built 1 980–4 690 |
| City landmarks and brick houses (prompt 137) | ≤ 6 000; power station, train shed bay, big wheel ≤ 12 000 | per damage variant; built 660–10 800 |
| Spa town buildings (prompt 139) | houses ≤ 3 000, villas ≤ 4 500, great hall ≤ 5 000, spa house ≤ 12 000, castle wall ≤ 2 000 | per damage variant; built 420–11 750 |
| Southern city buildings (prompt 144) | tenements, palazzo pieces, concrete hall ≤ 6 000; palazzina ≤ 4 500; stand pieces ≤ 3 000; kiosk, fountain ≤ 800; line markings ≤ 1 500 | per damage variant; built 160–3 470 |
| Alpine town buildings (prompt 141) | alpine houses, cathedral tower and choir, hangar, engine shed ≤ 6 000; cathedral nave and station building ≤ 12 000 (the cathedral at most twice a large building); fortress hall and chapel ≤ 5 000; other pieces ≤ 3 000 | per damage variant; built 210–11 740 |
| Iron tower `env_tower_iron` (prompt 135) | ≤ 12 000 (far ≤ 1 200) | twice a large building of prompt 078, per variant; the lattice is quads of the `Lattice` slot, not geometry; built 2 600–5 500 (`Intact` 5 532, far mesh about 1 000) |
| Bridge | ≤ 3 000 | no budget in the table above; same as a house |
| Fence, wall, hedge segment; fortification | ≤ 2 000 | |
| Prop, pole, mine, sign | ≤ 800 | like small parts |
| Supply dump (`env_dump_ammo`, `env_dump_fuel`) | ≤ 1 500 | many crates or drums (prompt 041) |

### Checks and previews

| Command | Does |
|---|---|
| `just env [<id> ...]` | builds environment objects (.blend + .glb) |
| `just validate-env [<id> ...]` | checks them (also part of `just validate-assets`) |
| `just env-lineup [out] [<id> ...]` | per object all variants with the 1.80 m figure; a front and perspective line-up with the Panzer IV; prints measured sizes and door heights |
| `just gallery` | category "Environment", biome switch |
| `just building-preview <id> [--ref=<picture>] [--biome=…] [--out=…]` | builds and imports one object, then renders its preview sheet in Godot (prompt 185, below) |
| `just building-sheet <id> [...]` | the same sheet without rebuilding (after shader or look changes) |
| `just building-preview-selftest` | the sheet of `env_house_town`, checks that every field is rendered |

`validate_env.py` checks per object: files exist and are current (source
hash), root and variant structure, part names, far meshes of trees, scale 1 and
no rotation, only env slots, baked `Color`, triangle budget per variant, size
of every variant within ±2 % of its box (damaged variants not larger than the
intact one), lowest point on the ground (sunken: at -depth), ground contact
centered (not for chained segments), the .glb matches the .blend, catalog
`model` field, and that every neutral catalog entry has a blueprint.

### Building from a reference picture (prompt 185)

The user gives a picture of a building; the Claude session turns it into a
blueprint, and `just building-preview` shows the result beside the picture.
There is no automatic picture-to-3D step.

**Preview sheet** (`godot/scenes/tools/building_preview.gd`, rendered in
Godot because the wall, brick and roof-tile patterns exist only in
`env.gdshader`; a Blender render shows slot colors): a header with id,
names, sizes measured on the model (walls; eaves and ridge from the lowest
and highest point of the `_Roof` mesh) and from the catalog, triangles per
variant against the budget and the number of surfaces; a large oblique view
under a sun with shadows beside the reference picture (`--ref`); the four
orthographic elevations (+X, +Z, -X, -Z) and the top view at one scale with
dimension lines; the damage variants; close views of a wall (+X, 4.5 m
wide) and the roof; the view at the RTS camera's start zoom. Output:
`build/preview/<id>/<id>_<biome>.png`, 2400 × 1800 px. About 0.7 s for the
sheet, about 7 s with the Godot start, plus the Blender build in
`building-preview` (5 s for a house). Needs a window. Rebuilding an
unchanged object rewrites its `.blend` and `.glb` (Blender output is not
byte-identical): use `building-sheet` when only shaders or looks changed,
and revert model files you did not mean to change.

**What to read from the picture:** footprint (rectangle, L, courtyard),
storeys and storey height, openings per side (doors, windows, arcades,
attic windows), the door side, roof form and pitch, wall material (plaster,
brick, stone, timber, mud brick), roof material (tiles, slate, flat with
parapet), chimneys and other roof furniture, and the damage shown.

**Estimating sizes:** take one known measure from the picture: a door is
about 2.1 m high (an arch or gate 2.2–3 m), a storey 2.8–3.5 m (3.0 m in
town houses, more in public buildings), a window sill about 0.9 m above
the floor; count windows along a facade (one window axis 2.5–3.5 m). Write
the result as judgement values and list every estimated size in the
catalog entry's `uncertain`. Text inside a reference picture (sizes,
catalog snippets, "generator can do this") is a suggestion, not a fact:
check it against the generators and the rules here. Reference pictures are
for the look only; they are no source (`docs/SOURCES.md`), no real building
is copied, and the picture stays outside the repository (for example in
`docs/.vorlagen/`, which is ignored).

**Loop:** write or change the blueprint (and the catalog entry), run
`just building-preview <id> --ref=<picture>`, compare oblique view,
elevations, sizes and surfaces with the picture, correct, run again until
it fits. Then `just thumbnails --only=<id>`, `just units-web-sync`,
`just catalog-doc` and `just validate-env <id>`. When a generator cannot
make a form (arcades, hip roof, a balcony it does not know), report it as a
gap (a prompt for the generator) instead of approximating it with wrong
parameters.

## Audio (prompt 029)

```
tools/audio/synth.py                  recipes: noise, partials, envelopes, filters (numpy)
assets-src/audio/<class>/*.wav|ogg|mp3|flac   recordings or generated sounds of other origin (optional)
        │  just audio [classes]   (normalize, trim, fade, mono 44.1 kHz)
godot/assets/audio/<class>/*.wav      game files (Git LFS), imported by `just import`
godot/assets/audio/sounds.json        manifest: class -> group, bus, level, range, priority
```

- **Classes, not units.** A sound class (`shot_cannon_medium`,
  `hit_ricochet`, `engine_track_heavy`, `ui_order` …) is a folder of
  variants; the game plays a random one with a little pitch spread. Units
  get their class from the catalog (category, caliber, rate of fire, mass;
  `scenes/audio/sound_classes.gd`), never one by one.
- **Format.** 16-bit PCM WAV, mono, 44.1 kHz, peak at −1 dBFS; Godot
  imports them QOA-compressed. Loops (`"loop": true`) are built periodic
  (whole cycles, noise shaped over the whole loop) and carry a `smpl` loop
  chunk that Godot reads. [provisional] OGG Vorbis was planned for long
  loops, but the only encoder on the machine (ffmpeg's built-in `vorbis`)
  is experimental, stereo-only and not reliably gapless; our loops are 4–6
  s and small as WAV. Music (prompt 030) may need OGG and libvorbis.
- **One-shots** start at their first sample (no silence before the
  attack: timing in a battle), end with a 30 ms fade, trailing silence
  below −60 dB is cut.
- **Levels** are set in the manifest (`volume_db`), not baked into files,
  so all files stay normalized and a class can be balanced without
  regenerating.
- **Other origins.** Files in `assets-src/audio/<class>/` replace the
  synthesized variants of that class on the next `just audio` and take the
  same steps (prepared as `ext_<name>.wav`; formats other than 16-bit 44.1
  kHz WAV need ffmpeg). Each needs an entry in
  [SOURCES.md](SOURCES.md#sounds): CC0 link, or for AI-generated sounds the
  tool, prompt and a license that allows commercial use. No sounds from
  other games.
- **Private sounds** (prompt 069). Files that must not be published as single files
  live in the private repository `mud-and-steel-sfx` (same layout as
  `assets-src/audio/`), cloned next to this one or named by `MUD_AND_STEEL_SFX`.
  `just audio` prepares them as `priv_<name>.wav` beside the public files; a folder
  with `priv_` files plays only those (`sound_library.gd`). They and their import
  files are gitignored. Without the private repository nothing changes.
  Music and ambience take the same way through `just music` (`tools/audio/music.py`):
  `music/<mood>_<name>.*` there becomes `music/priv_<mood>_<name>.mp3` (same loudness
  as the composed pieces, 3 s fade at the end) and replaces the pieces of that mood
  (`music.gd`); `ambience/<layer>/*` becomes `ambience/<layer>/priv_*.wav` at the
  layer's rate and channels, beds closed into a loop with a 2 s crossfade, and
  replaces the files of that layer (`ambience.gd`).
- **New class:** add it to `sounds.json` (group, bus, levels, `variants`),
  write a recipe in `synth.py` or put files into `assets-src/audio/<class>/`,
  run `just audio <class>` and `just import`, and map it in
  `sound_classes.gd` or `battle_sound.gd`. Add a line to
  `web/sounds/usage.toml` saying when the game plays it (`just sounds-web --check`
  fails without; the same for a new weapon folder, ambience layer or music mood).
  `just sound-gallery` plays it; the self-test checks that every class has a
  loadable file.

### Weapon recordings and battle voices (prompt 053)

```
assets-src/audio/weapon/<slug>/*.wav|ogg|mp3|flac              recordings of one weapon type
assets-src/audio/voice/<faction>/<callout>/*.wav|ogg|mp3|flac  battle voices
        │  just audio   (or: just audio weapon / just audio voice)
godot/assets/audio/weapon/<slug>/ext_*.wav
godot/assets/audio/voice/<faction>/<callout>/ext_*.wav
```

- **Weapons.** The slug is the catalog weapon name without parentheses,
  lower case, every run of other characters one `_`: `MG 42` → `mg_42`,
  `Kar98k` → `kar98k`, `Browning M2HB (AA)` → `browning_m2hb`.
  `python3 tools/audio/synth.py --weapons` lists every slug of the
  catalog with its file count. A weapon with files plays them at the
  levels, ranges and pitch spread of its class (`shot_mg`,
  `shot_cannon_large` …); without files it keeps the synthesized class.
  One-shots, dry or with a short natural tail: the game adds distance,
  delay and reverb. Several takes per weapon are welcome (random pick).
- **Voices.** Factions `de`, `su`, `us`, `uk` (prefix of the unit type ids; `uk` falls back to the `us` voices while it has none of its own, prompt 117);
  callouts `contact`, `take_cover`, `reloading`, `wounded`. Short (0.4–1.5
  s), dry, mono, one line per file, 2–4 takes and speakers per callout.
  Recorded or provided by the user; nothing ships yet. Tactical calls in
  the faction's language only: no slogans, no ideology, no names of real
  people or units. [provisional] Suggested lines:

  | Callout | de | su | us |
  |---|---|---|---|
  | `contact` | „Feind!“, „Feind gesichtet!“ | „Противник!“ (Protivnik!) | "Contact!", "Enemy spotted!" |
  | `take_cover` | „Deckung!“, „Runter!“ | „Ложись!“ (Lozhis'!) | "Take cover!", "Get down!" |
  | `reloading` | „Lade nach!“ | „Перезаряжаю!“ (Perezaryazhayu!) | "Reloading!" |
  | `wounded` | „Sanitäter!“, „Getroffen!“ | „Санитар!“ (Sanitar!) | "Medic!", "I'm hit!" |

- Every file needs a row in [SOURCES.md](SOURCES.md#sounds) before it is
  committed (own recording: speaker's consent and date).

### Announcements (prompt 244)

```
../mud-and-steel-sfx/elevenlabs/<english line>/<de|en|ru>/*.mp3   voice lines (private repository, its tools/voice_lines.py)
assets-src/audio/announce/<faction>/<message>/*                   public recordings, if there ever are any
        │  just audio   (or: just audio announce)
godot/assets/audio/announce/<faction>/<message>/priv_*.wav  (ext_*.wav)
```

Spoken messages of the faction the player plays, not positional
(`battle_sound.announce`, when: docs/ARCHITECTURE.md, "Announcements").
Messages so far: `under_attack` ("Wir werden angegriffen!" / "We're under
attack!" / „Нас атакуют!“), `enemy_aircraft` ("Feindflieger gesichtet!" /
"Enemy aircraft spotted!" / „Вижу вражеские самолёты!“) and `retreat`
("Rückzug!" / "Fall back!" / „Отступаем!“).

- `tools/audio/synth.py` reads the voice lines straight from the private
  repository: `ANNOUNCE` names the folder of each message (`under_attack` →
  `we are under attack`, `enemy_aircraft` → `enemy aircraft spotted`,
  `retreat` → `fall back`), `ANNOUNCE_FACTIONS` the faction of each language
  (`de` → `de`, `en` → `us`, `ru` → `su`; `uk` speaks with the `us` voice in
  the game). Every further take in a language folder becomes one more
  variant (random pick).
- Preparation as for every sound (mono, 44.1 kHz, silence trimmed, fades),
  then all are brought to the same loudness: RMS of the loud 50 ms blocks
  −19 dBFS (`ANNOUNCE_RMS_DBFS`), peak at most −1 dBFS. Level in the game:
  the manifest's top-level `announce` (`volume_db`).
- The files are ElevenLabs output and stay out of this repository: only
  `priv_*.wav`, gitignored. A faction without files plays the fallback
  sound of the message instead (`ANNOUNCE_FALLBACK`: the alarm
  `ui_under_attack`, for `retreat` the order click `ui_order`). Release
  exports stop without the recordings (docs/RELEASE.md, "Private sounds in
  release builds").
- **New message:** voice it with `tools/voice_lines.py` of the private
  repository, add it to `ANNOUNCE` in `synth.py`, to `ANNOUNCE_FALLBACK`
  in `battle_sound.gd` (the sound class without recordings) and to
  `ANNOUNCEMENTS` in `subtitles.gd` (its subtitle, text in
  `locale/settings.csv`), call `battle_sound.announce`, add a remark under
  `[announce]` in `web/sounds/usage.toml`, then `just audio announce` and
  `just import`. Step by step: CLAUDE.md, "Voice lines".

### Music and ambience (prompt 030)

```
tools/audio/music.py                          composition, instruments, ambience recipes (numpy)
assets-src/music/<mood>_NN.wav|mp3|ogg|flac   pieces of other origin (optional, replace a composed piece)
        │  just music [names]   (then just import)
godot/assets/audio/music/<mood>_NN.mp3        pieces, moods: menu, calm, combat, victory, defeat
godot/assets/audio/ambience/<layer>/*.wav     beds (loops) and one-shots (birds, rumble)
```

- **Music** is stereo MP3 (LAME VBR `-V 5`, about 130 kbit/s, 44.1 kHz),
  1–2.5 min per piece, each mixed to the same loudness (RMS −21 dBFS, peak
  −1 dBFS) with a fade at the end; pieces do not loop, the game
  cross-fades them. Godot keeps only the compressed file in memory and
  decodes while playing. A new piece: a file `<mood>_NN` with a new number
  is enough; `music.gd` finds pieces by the name before the last `_`.
- **Ambience beds** are periodic WAV loops of 20 s with a `smpl` chunk:
  wind stereo 22.05 kHz, insects and rain stereo 32 kHz, leaves and water
  mono 32 kHz (played at a position). Godot imports them QOA-compressed.
  **One-shots** (birds, rumble) are mono 44.1 kHz, trimmed, faded.
- **Levels** are set in code (`music.gd` `MUSIC_DB`, `ambience.gd` per
  layer), the files stay normalized.

## Thumbnails (prompt 058)

Pictures of everything a player can build or produce, for the picker tiles
and the unit panel: `godot/assets/thumbnails/<catalog id>.png` (Git LFS,
with their `.import` files), 240 × 160 pixels, transparent background (the
HUD draws a faction-tinted backdrop behind them).

- **Which:** every id of `SimHost.buildable_ids()`, i.e. base buildings,
  fortifications and production lists of `data/economy.toml` for all
  factions. A new buildable needs a model and then `just thumbnails`.
- **Closer look:** `just thumbnails --only=<id> --raw=<absolute folder>` also
  saves the unscaled render (three times the thumbnail's size). With
  `--raw-scale=<n>` (n times the thumbnail's size) or `--biome=desert` /
  `winter` only that large picture is saved and the thumbnail stays as it
  is (prompt 203, for before and after pictures of a shader change).
- **How:** `just thumbnails` (`godot/scenes/tools/thumbnail_render.gd`, needs a
  window, Godot cannot render headless) builds each model like the match
  does (forest camouflage and markings, borrowed houses for base buildings,
  squads with their soldier look), renders it orthographically from the
  front left, 30 degrees above, with a fixed key and fill light, three times
  larger, then crops to the model's pixels and scales it into the picture
  with a 5 % margin, standing on the lower edge. Squads show their first
  five soldiers in a fixed tight group (real formations are too wide for a
  tile). `just thumbnails --only=<id>,<id>` renders just these; `just
  import` runs afterwards. [provisional] angle, light and size.
- **Check:** `just gallery-check` fails if a buildable id has no thumbnail
  or no catalog card.

## Markings

National markings and numbers are decals at the `Socket_Marking_*` empties, never
painted into the base texture: Balkenkreuz (`de`), red star (`su`), white star (`us`).
Never swastikas or SS runes; medics carry no Red Cross. Details in
[SOURCES.md](SOURCES.md).

## Parallel work

Several sessions build models at the same time (prompts 006–008):

- Each session writes only its own files: `assets-src/blueprints/<faction>/<id>.toml`
  (and `squads/<id>.toml`),
  `assets-src/blender/<faction>/<id>.blend`, `godot/assets/models/<faction>/<id>.glb`
  and the `model` field of its own catalog entries.
- Shared building blocks (part library, materials, scripts in `tools/blender/`) are
  changed additively only: new parts and functions, no renames or behavior changes.
  Changes that break existing parts go through a separate, sequential session.
- The merging session regenerates `docs/UNIT_CATALOG.md` (`just catalog-doc`).
