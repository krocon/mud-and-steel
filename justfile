# Project commands. Run `just` to list them.
#
# Override tool paths with environment variables, e.g.
#   GODOT=/path/to/godot just run
#   BLENDER=/path/to/blender just model-tank

set windows-shell := ["powershell.exe", "-NoLogo", "-NoProfile", "-Command"]

# On macOS Godot is often only installed as an app and not in PATH: use
# `godot` from PATH when there is one, else the app in /Applications.
export GODOT := env("GODOT", if os() == "macos" { `command -v godot || echo /Applications/Godot.app/Contents/MacOS/Godot` } else { "godot" })
BLENDER := env("BLENDER", if os() == "macos" { "/Applications/Blender.app/Contents/MacOS/Blender" } else { "blender" })

# PowerShell needs the call operator to run a quoted executable path.
CALL := if os() == "windows" { "& " } else { "" }

# List all commands
[private]
default:
    @just --list --unsorted

# Format, lint and test exactly like CI (the tests need cargo-nextest)
[group('rust')]
check:
    cargo fmt --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo clippy -p bridge --no-default-features --all-targets -- -D warnings
    cargo clippy -p cli --features steam --all-targets -- -D warnings
    cargo nextest run --workspace
    python3 tools/vehicle_refs.py --check
    python3 -I tools/geo_import.py check assets-src/geo/harbor_city/site.json
    python3 -I tools/geo_import.py check assets-src/geo/brick_quarter/site.json
    python3 -I tools/geo_import.py check assets-src/geo/coastal_heights/site.json
    python3 -I tools/geo_import.py check assets-src/geo/dune_coast/site.json
    python3 -I tools/geo_import.py check assets-src/geo/river_crossing/site.json
    python3 -I tools/geo_import.py check assets-src/geo/rhine_bridge/site.json
    python3 -I tools/geo_import.py check assets-src/geo/landing_gulf/site.json
    python3 -I tools/geo_import.py check assets-src/geo/castle_rock/site.json
    python3 -I tools/geo_import.py check assets-src/geo/princes_rock/site.json
    python3 -I tools/geo_import.py check assets-src/geo/falls_town/site.json
    python3 -I tools/geo_import.py check assets-src/geo/timber_town/site.json
    python3 -I tools/sounds_web.py --check
    python3 -I tools/l10n_check.py
    python3 -I tools/glb_check.py

# Format all Rust code
[group('rust')]
fmt:
    cargo fmt

# Run all tests with cargo-nextest: all tests in parallel across the test binaries, about three times as fast as `cargo test --workspace`
[group('rust')]
test *args:
    cargo nextest run --workspace {{ args }}

# Run the headless simulation and print the state hash
[group('rust')]
sim ticks="1000" seed="42":
    cargo run -p cli -- run --ticks {{ ticks }} --seed {{ seed }}

# Regenerate docs/UNIT_CATALOG.md from data/catalog/*.toml
[group('rust')]
catalog-doc:
    cargo run -q -p cli -- catalog-doc

# Print the prices and production times of the economy (prompt 023, data/economy.toml)
[group('rust')]
economy-table:
    cargo run -q -p cli -- economy-table

# Validate the unit catalog (all files, or the given ones)
[group('rust')]
catalog-check *files:
    cargo run -q -p cli -- catalog-check {{ files }}

# Run the demo headless and write a replay file
[group('replay')]
record file ticks="1000" seed="42":
    cargo run -q -p cli -- run --ticks {{ ticks }} --seed {{ seed }} --record "{{ file }}"

# Play a replay headless and check its end hash (exit code 1 on mismatch)
[group('replay')]
replay file:
    cargo run -q -p cli -- replay "{{ file }}"

# Check a saved game (prompt 038): restore its snapshot and re-simulate its replay; both must agree
[group('replay')]
save-check file:
    cargo run -q -p cli -- save-check "{{ file }}"

# What loading costs (prompt 038): re-simulating a replay vs. writing and restoring a snapshot, e.g. `just save-bench --scenario data/scenarios/skirmish.toml`
[group('replay')]
save-bench *args:
    cargo run -q --release -p cli -- save-bench {{ args }}

# Build the GDExtension (debug)
[group('godot')]
build: && (_steam-lib "debug") _ensure-imported
    cargo build -p bridge

# Import the Godot project when a script declares a class_name Godot does not
# know yet (after a merge or a fresh clone), so scripts using it parse
[private]
_ensure-imported:
    bash tools/ensure-imported.sh

# Copy the Steam API library (from the steamworks-sys build) next to the
# bridge, where it is loaded from (prompt 026, docs/ONLINE.md)
[private]
[unix]
_steam-lib profile:
    #!/usr/bin/env sh
    lib=$(ls -t $(find target/{{ profile }}/build -path '*steamworks-sys*' -name 'libsteam_api.*' 2>/dev/null) 2>/dev/null | head -n 1)
    if [ -n "$lib" ]; then cp "$lib" target/{{ profile }}/; fi

[private]
[windows]
_steam-lib profile:
    Get-ChildItem target/{{ profile }}/build -Recurse -Filter steam_api64.dll -ErrorAction SilentlyContinue | Where-Object FullName -like '*steamworks-sys*' | Sort-Object LastWriteTime -Descending | Select-Object -First 1 | Copy-Item -Destination target/{{ profile }}/

# Import the Godot project headless (once after cloning and after adding assets; needs bash, on Windows Git Bash)
[group('godot')]
import:
    bash tools/godot-import.sh

# Build the bridge and start the game (main menu; `just run --skip-menu` starts the test match directly)
[group('godot')]
run *args: build
    {{ GODOT }} --path godot {{ if args != "" { "-- " + args } else { "" } }}

# Build the bridge and open the Godot editor
[group('godot')]
editor: build
    {{ GODOT }} --path godot -e

# Build the bridge and run the headless self-test: translations, menu, settings, three matches (one against the computer), result, rider tiles (exit code 0 = passed)
[group('godot')]
selftest: l10n-check build
    {{ GODOT }} --path godot --headless --fixed-fps 60 -- --self-test
    {{ GODOT }} --path godot --headless --fixed-fps 60 res://scenes/main.tscn -- --scenario=riders.toml --riders-test
    {{ GODOT }} --path godot --headless --fixed-fps 60 res://scenes/main.tscn -- --scenario=gun_crews.toml --gun-crew-test
    {{ GODOT }} --path godot --headless --fixed-fps 60 res://scenes/main.tscn -- --battle=dune_coast/boat_test --boat-test

# Pictures of a landing craft running onto the beach of dune_coast, ramp down and ashore (prompt 119; needs a window), e.g. `just boat-shots build/boats`
[group('godot')]
boat-shots dir="build/boats": build
    {{ GODOT }} --path godot --always-on-top --fixed-fps 60 --resolution 1600x900 res://scenes/main.tscn -- --battle=dune_coast/boat_test "--boat-shots={{ justfile_directory() }}/{{ dir }}"

# Picture of the unit panel with rider tiles (prompt 109; needs a window), e.g. `just riders-shot build/riders_panel.png`
[group('godot')]
riders-shot file="build/riders_panel.png": build
    {{ GODOT }} --path godot --always-on-top --fixed-fps 60 res://scenes/main.tscn -- --scenario=riders.toml "--riders-shot={{ justfile_directory() }}/{{ file }}"

# Check the translations (prompt 043): tables complete, no hard-coded interface text in the game scripts, every mission text translated
[group('godot')]
l10n-check:
    python3 tools/l10n_check.py
    cargo run -q -p cli -- mission-po --check

# Screenshots of the map picker, the map previews and where they are used (prompt 201; needs a window), e.g. `just map-picker-shots build/map_picker`
[group('godot')]
map-picker-shots dir="build/map_picker": build
    {{ GODOT }} --path godot --always-on-top --resolution 1600x900 -- --map-picker-shots={{ justfile_directory() }}/{{ dir }} --language=de --settings=user://settings-map-picker-shots.cfg

# Screenshots of every menu screen, settings tab and the match HUD in a language (prompt 043; needs a window), e.g. `just l10n-shots de build/l10n`
[group('godot')]
l10n-shots language="de" dir="build/l10n" *args: build
    {{ GODOT }} --path godot --always-on-top --resolution 1600x900 -- --l10n-shots={{ justfile_directory() }}/{{ dir }} --language={{ language }} --settings=user://settings-l10n-shots.cfg {{ args }}

# Screenshots of the unit values in the interface (prompt 066; needs a window): ratings on the picker tiles, tooltip, unit card per tab, unit reference; German and English at interface scale 1 and 1.25, and German at 1280x720, into build/unit-cards/
[group('godot')]
unit-card-shots dir="build/unit-cards" *args: build
    {{ GODOT }} --path godot --always-on-top --resolution 1600x900 -- --unit-card-shots={{ justfile_directory() }}/{{ dir }}/de-1.0 --language=de --ui-scale=1.0 --settings=user://settings-unit-card-shots.cfg {{ args }}
    {{ GODOT }} --path godot --always-on-top --resolution 1600x900 -- --unit-card-shots={{ justfile_directory() }}/{{ dir }}/de-1.25 --language=de --ui-scale=1.25 --settings=user://settings-unit-card-shots.cfg {{ args }}
    {{ GODOT }} --path godot --always-on-top --resolution 1600x900 -- --unit-card-shots={{ justfile_directory() }}/{{ dir }}/en-1.0 --language=en --ui-scale=1.0 --settings=user://settings-unit-card-shots.cfg {{ args }}
    {{ GODOT }} --path godot --always-on-top --resolution 1600x900 -- --unit-card-shots={{ justfile_directory() }}/{{ dir }}/en-1.25 --language=en --ui-scale=1.25 --settings=user://settings-unit-card-shots.cfg {{ args }}
    {{ GODOT }} --path godot --always-on-top --resolution 1280x720 -- --unit-card-shots={{ justfile_directory() }}/{{ dir }}/de-720p --language=de --ui-scale=1.0 --settings=user://settings-unit-card-shots.cfg {{ args }}

# Write the translation files of the mission texts (data/maps/*/missions/<id>.<lang>.po): new texts get an empty entry to translate
[group('godot')]
mission-po:
    cargo run -q -p cli -- mission-po

# Export a .blend file to godot/assets/models/<name>.glb
[group('assets')]
export-model blend:
    {{ CALL }}"{{ BLENDER }}" -b "{{ blend }}" --python tools/export_blender.py

# Regenerate the placeholder tank from primitives and export it
[group('assets')]
model-tank:
    {{ CALL }}"{{ BLENDER }}" -b --factory-startup --python tools/create_placeholder_tank.py
    just export-model assets-src/blender/placeholder_tank.blend

# Regenerate the 1.80 m reference figure and scale bars
[group('assets')]
model-scale-reference:
    {{ CALL }}"{{ BLENDER }}" -b --factory-startup --python tools/blender/scale_reference.py

# --- Prompt 004: part kit, blueprints, validation, gallery -------------------

# Directory for preview renders (turntables, line-up); not part of the repository
RENDER_DIR := env("RENDER_DIR", "build/renders")

# Build one unit from its blueprint: .blend, .glb and a turntable preview
[group('assets')]
unit faction id:
    {{ CALL }}"{{ BLENDER }}" -b --factory-startup --python tools/blender/build_unit.py -- {{ faction }} {{ id }} --render "{{ RENDER_DIR }}"

# Build every unit that has a blueprint in assets-src/blueprints/
[group('assets')]
units:
    {{ CALL }}"{{ BLENDER }}" -b --factory-startup --python tools/blender/build_all.py -- --render "{{ RENDER_DIR }}"

# Check all built models against the catalog and docs/ASSETS.md
[group('assets')]
validate-assets:
    {{ CALL }}"{{ BLENDER }}" -b --factory-startup --python tools/blender/validate.py
    {{ CALL }}"{{ BLENDER }}" -b --factory-startup --python-exit-code 1 --python tools/blender/validate_soldier.py
    {{ CALL }}"{{ BLENDER }}" -b --factory-startup --python-exit-code 1 --python tools/blender/build_squad.py -- --check
    {{ CALL }}"{{ BLENDER }}" -b --factory-startup --python-exit-code 1 --python tools/blender/validate_env.py

# Fast Blender-free GLB validation (prompt 216; part of `just check` and CI)
[group('assets')]
glb-check:
    python3 -I tools/glb_check.py

# Render all built models side by side with the 1.80 m reference figure
[group('assets')]
lineup:
    {{ CALL }}"{{ BLENDER }}" -b --factory-startup --python tools/blender/lineup.py -- "{{ RENDER_DIR }}/lineup.png"

# Smoke test of every kit part (builds demo vehicles without saving)
[group('assets')]
kit-test:
    {{ CALL }}"{{ BLENDER }}" -b --factory-startup --python tools/blender/kit_test.py

# Serve the unit browser (web/units/): every catalog entry with picture, 3D model, camouflage and values; opens http://localhost:8137/web/units/
[group('assets')]
units-web *args:
    python3 tools/units_web.py {{ args }}

# Copy every file the unit page loads (catalog, palettes, models, thumbnails) to web/units/ and write its prices; run before uploading web/units/ to the website
[group('assets')]
units-web-sync:
    python3 tools/units_web.py --sync

# Download vehicle reference data and drawings from onwar.com into docs/.vorlagen/fahrzeuge (not in git); --nation GER|US|RU, --limit N, --force
[group('assets')]
vehicle-refs *args:
    node tools/onwar_download.mjs {{ args }}

# Write the vehicle database data/vehicles/*.json and docs/VEHICLE_REFS.md from docs/.vorlagen/fahrzeuge (needs `just vehicle-refs` first), then check it
[group('assets')]
vehicle-db:
    python3 tools/vehicle_refs.py --write --check

# Compare a vehicle model with its references (prompt 063): orthographic side/front/top views at a fixed scale with dimension lines, a table model / data.json / catalog and the drawings of the reference folder, into build/renders/compare/<id>.png and .md (never committed)
ref-compare id *args:
    {{ CALL }}"{{ BLENDER }}" -b --factory-startup --python-exit-code 1 --python tools/blender/ref_compare.py -- {{ id }} {{ args }}

# Check the vehicle database against its schema, data/vehicles/index.json and the catalog (part of `just check`; needs no reference folder)
[group('assets')]
vehicle-db-check *args:
    python3 tools/vehicle_refs.py --check {{ args }}

# Build the bridge and open the model gallery (all models, camouflage switch)
[group('godot')]
gallery: build
    {{ GODOT }} --path godot res://scenes/tools/model_gallery.tscn

# Headless check of the model gallery: loads every model in every camouflage
[group('godot')]
gallery-check: build
    {{ GODOT }} --path godot --headless res://scenes/tools/model_gallery.tscn -- --self-test

# Render the picker thumbnails of every buildable unit and building into godot/assets/thumbnails/ (prompt 058; needs a window), e.g. `just thumbnails --only=de_pz4_h`
[group('godot')]
thumbnails *args: build
    {{ GODOT }} --path godot --always-on-top res://scenes/tools/thumbnail_render.tscn {{ if args != "" { "-- " + args } else { "" } }}
    just import

# --- Infantry (prompt 005) -----------------------------------------------------------

# Build one soldier: .blend + godot/assets/models/<faction>/infantry/<role>.glb
[group('infantry')]
soldier faction role biome="forest":
    {{ CALL }}"{{ BLENDER }}" -b --factory-startup --python-exit-code 1 --python tools/blender/build_soldier.py -- {{ faction }} {{ role }} {{ biome }}

# Build every soldier of every faction (see tools/blender/soldier/loadouts.py)
[group('infantry')]
soldiers:
    {{ CALL }}"{{ BLENDER }}" -b --factory-startup --python-exit-code 1 --python tools/blender/build_soldier.py -- --all

# Validate all soldiers (height 1.80 m +- 2 %, bone names, sockets, budgets, clips)
[group('infantry')]
validate-soldiers *files:
    {{ CALL }}"{{ BLENDER }}" -b --factory-startup --python-exit-code 1 --python tools/blender/validate_soldier.py -- {{ files }}

# Render the soldier line-up with tank and reference figure into a scratch directory
[group('infantry')]
soldier-lineup out="build/lineup":
    {{ CALL }}"{{ BLENDER }}" -b --factory-startup --python-exit-code 1 --python tools/blender/soldier_lineup.py -- {{ out }}

# Open the infantry preview (all soldiers, biomes, animations)
[group('infantry')]
infantry-preview: build
    {{ GODOT }} --path godot res://scenes/tools/infantry_preview.tscn

# Headless check of all soldier models in Godot (clips, skeleton, sockets, biomes)
[group('infantry')]
infantry-selftest: build
    {{ GODOT }} --path godot --headless res://scenes/tools/infantry_preview.tscn -- --self-test

# --- Squads (prompt 006) ------------------------------------------------------------

# Build one infantry squad scene from assets-src/blueprints/<faction>/squads/<id>.toml
[group('infantry')]
squad faction id:
    {{ CALL }}"{{ BLENDER }}" -b --factory-startup --python-exit-code 1 --python tools/blender/build_squad.py -- {{ faction }} {{ id }}

# Build every squad scene (all factions)
[group('infantry')]
squads:
    {{ CALL }}"{{ BLENDER }}" -b --factory-startup --python-exit-code 1 --python tools/blender/build_squad.py -- --all

# Check all squads against the catalog (squad size, roles, built soldiers, up to date)
[group('infantry')]
validate-squads:
    {{ CALL }}"{{ BLENDER }}" -b --factory-startup --python-exit-code 1 --python tools/blender/build_squad.py -- --check

# --- Maps (prompt 010) ---------------------------------------------------------------

# Generate a test map from a seed into data/maps/<name>/ (see docs/MAPS.md)
[group('maps')]
gen-map name size_m="500" seed="1" start_distance_m="120" *args:
    cargo run -q --release -p cli -- gen-map --name {{ name }} --size-m {{ size_m }} --seed {{ seed }} --start-distance-m {{ start_distance_m }} {{ args }}

# Regenerate the committed test maps (changes the golden hash if test_small changes)
[group('maps')]
test-maps:
    just gen-map test_small 500 7 60
    just gen-map test_large 4000 11 120 --players 6
    just gen-map twin_meadow 1000 21 120 --players 4
    just gen-map test_huge 6000 11 120 --depth-m 4000 --players 12

# Generate the mountain map (prompt 060) into data/maps/mountain_pass/: basins, a pass, a serpentine, 4 starts
[group('maps')]
gen-mountains:
    just gen-map mountain_pass 2000 60 1200 --players 4 --relief mountains

# Generate the rock map (prompt 074) into data/maps/rock_hills/: dry mountains with rock ridges, outcrops and slab fields
[group('maps')]
gen-rock-hills:
    just gen-map rock_hills 1200 74 700 --biome desert --relief mountains --rocks

# Generate the small-town map (prompt 041) into data/maps/town_small/
[group('maps')]
gen-town:
    cargo run -q --release -p cli -- gen-town

# Generate the apartment block quarter (prompt 078) into data/maps/city_blocks/: eleven blocks at three streets, courtyards
[group('maps')]
gen-blocks:
    cargo run -q --release -p cli -- gen-blocks

# Generate the large city map (prompt 079) into data/maps/city_large/: block quarter, suburb, land, 4 starts (winter)
[group('maps')]
gen-city *args:
    cargo run -q --release -p cli -- gen-city {{ args }}

# Generate the desert village map (prompt 059) into data/maps/desert_village/
[group('maps')]
gen-village:
    cargo run -q --release -p cli -- gen-village

# Generate the Mediterranean village test map (prompt 120) into data/maps/med_village/
[group('maps')]
gen-borgo:
    cargo run -q --release -p cli -- gen-borgo

# Generate the landscape maps of prompt 056 (winter_village, farms, river_land, or all) into data/maps/; `ambush_meadow` (prompt 082, the video scene's ground) only when named
[group('maps')]
gen-land map="all":
    cargo run -q --release -p cli -- gen-land --map {{ map }}

# Generate a map from its picture sketch data/map_sketches/<name>.toml into data/maps/<name>/ (prompt 088; without a name every sketch map; docs/MAPS.md)
[group('maps')]
gen-sketch *name:
    cargo run -q --release -p cli -- gen-sketch {{ name }}

# Generate a map from real geodata (prompts 081, 112, 113, 114, 116, 118, 121, 127) into data/maps/<site>/ from assets-src/geo/<site>/ (OpenStreetMap + elevation model or official terrain model; harbor_city, brick_quarter, coastal_heights, dune_coast, river_crossing, rhine_bridge, landing_gulf, castle_rock; docs/MAPS.md); `--report DIR` also writes pictures of the stages
[group('maps')]
gen-geo site="harbor_city" *args:
    python3 -I tools/geo_import.py generate assets-src/geo/{{ site }}/site.json {{ args }}

# Check that a geodata map regenerates identically (twice, and as committed); part of `just check`
[group('maps')]
gen-geo-check site="harbor_city":
    python3 -I tools/geo_import.py check assets-src/geo/{{ site }}/site.json

# Compare a site's official terrain model with a Copernicus DEM tile (prompt 114): both reliefs, a profile across the map at x (map meters), slope figures; e.g. `just gen-geo-compare dune_coast build/cop_N54_E008.tif -486`
[group('maps')]
gen-geo-compare site tif x="0" out="build/gen-geo-compare":
    python3 -I tools/geo_import.py compare-dem assets-src/geo/{{ site }}/site.json --dem {{ tif }} --profile-x={{ x }} --out {{ out }}

# Fire benchmark (prompt 041): ticks without and with a burning wood, terrace and dumps on the town map; on city_large (prompt 079) a burning block cell
[group('maps')]
fire-bench units="40" ticks="6000" map="town_small":
    cargo run -q --release -p cli -- fire-bench --units {{ units }} --ticks {{ ticks }} --map data/maps/{{ map }}

# Load a map and report load time, memory, height range and terrain shares
[group('maps')]
map-info name="test_large":
    cargo run -q --release -p cli -- map-info data/maps/{{ name }}

# Check a map like the map editor: loading, start positions, paths between the starts
[group('maps')]
map-check name="test_small":
    cargo run -q --release -p cli -- map-check data/maps/{{ name }}

# Reachability of a map (prompt 081): land open to vehicles, to infantry only, to nobody; connected parts; where starts and markers lie; e.g. `just map-reach harbor_city build/reach.png`
[group('maps')]
map-reach name="test_small" png="":
    cargo run -q --release -p cli -- map-reach data/maps/{{ name }} {{ if png != "" { "--png " + png } else { "" } }}

# Sight from the heights of a map (prompt 113): what one sees from every supply point and gun position (`height_*` markers), which gun positions towed guns reach from each start; e.g. `just map-sight coastal_heights build/sight.png`; `--only=battery_n1,supply_n_basin` shows only those points' sight in the picture (prompt 126)
[group('maps')]
map-sight name="coastal_heights" png="" *args:
    cargo run -q --release -p cli -- map-sight data/maps/{{ name }} {{ if png != "" { "--png " + png } else { "" } }} {{ args }}

# Build the bridge and open the map editor (prompt 028); args e.g. --edit=test_small
[group('maps')]
map-editor *args: build
    {{ GODOT }} --path godot res://scenes/editor/map_editor.tscn {{ if args != "" { "-- " + args } else { "" } }}

# Headless self-test of the map editor: build a map, save, play it from the menu, delete it
[group('maps')]
editor-selftest: build
    {{ GODOT }} --path godot --headless --fixed-fps 60 -- --editor-self-test

# Build the bridge and start the game on a map from data/maps/
[group('maps')]
run-map name="test_large": build
    {{ GODOT }} --path godot -- --map={{ name }}

# Build the bridge and start a battle of data/battles/<map>/<name>.toml (a mission script with attack waves; extra args: --battle-report, --weather=rain, ...)
[group('maps')]
battle name="valley_fields/all_units" *args: build
    {{ GODOT }} --path godot -- --battle={{ name }} {{ args }}

# Build the bridge and start the game with a scenario of data/scenarios/ (extra args: --ai=passive, --weather=rain, ...)
[group('maps')]
run-scenario file="all_units.toml" *args: build
    {{ GODOT }} --path godot -- --scenario={{ file }} {{ args }}

# --- Environment objects (prompt 007) ----------------------------------------------

# Build environment objects from assets-src/blueprints/neutral/ (all, or the given ids)
[group('assets')]
env *ids:
    {{ CALL }}"{{ BLENDER }}" -b --factory-startup --python-exit-code 1 --python tools/blender/build_env.py -- {{ ids }}

# Preview sheet of a building as the game shows it (prompt 185; needs a window): builds the model, imports it, renders views, elevations with dimensions, damage variants and close-ups beside a reference picture; e.g. `just building-preview env_house_town --ref=docs/.vorlagen/x/referenz.webp --biome=desert` -> build/preview/<id>/<id>_<biome>.png
[group('assets')]
building-preview id *args: build
    just env {{ id }}
    just import
    {{ GODOT }} --path godot res://scenes/tools/building_preview.tscn -- "--id={{ id }}" "--root={{ justfile_directory() }}" {{ args }}

# The preview sheet without rebuilding the model (after shader or look changes only; prompt 185, needs a window): same arguments as building-preview
[group('assets')]
building-sheet id *args: build
    {{ GODOT }} --path godot res://scenes/tools/building_preview.tscn -- "--id={{ id }}" "--root={{ justfile_directory() }}" {{ args }}

# The preview sheet of one existing house without rebuilding it, checked for every field (prompt 185; needs a window)
[group('assets')]
building-preview-selftest: build
    {{ GODOT }} --path godot res://scenes/tools/building_preview.tscn -- --id=env_house_town "--root={{ justfile_directory() }}" --out=build/preview/selftest --check

# Check environment objects only (also part of validate-assets)
[group('assets')]
validate-env *ids:
    {{ CALL }}"{{ BLENDER }}" -b --factory-startup --python-exit-code 1 --python tools/blender/validate_env.py -- {{ ids }}

# Render environment objects with the 1.80 m figure and a tank into a scratch folder
[group('assets')]
env-lineup out="build/renders/env" *ids:
    {{ CALL }}"{{ BLENDER }}" -b --factory-startup --python-exit-code 1 --python tools/blender/env_lineup.py -- "{{ out }}" {{ ids }}

# --- Tier-2 kit (prompt 008) ---------------------------------------------------------

# Render the kit-test demo units (casemate, armored car, AA gun, mortar, aircraft, forts) into a folder
[group('assets')]
kit-test-render out="build/renders/kit":
    {{ CALL }}"{{ BLENDER }}" -b --factory-startup --python-exit-code 1 --python tools/blender/kit_test.py -- --render "{{ out }}"

# List the soldier roles of a faction (weapon, built?) and the infantry entries without squad file
[group('infantry')]
roles *factions:
    {{ CALL }}"{{ BLENDER }}" -b --factory-startup --python-exit-code 1 --python tools/blender/build_squad.py -- --roles {{ factions }}

# Build every soldier role added in prompt 008 for every faction that has it
[group('infantry')]
soldiers-tier2:
    {{ CALL }}"{{ BLENDER }}" -b --factory-startup --python-exit-code 1 --python tools/blender/build_soldier.py -- --tier2

# --- Pathfinding (prompt 012) ---------------------------------------------------------

# Benchmark: units with simultaneous path requests on a map, time per tick (group = units per order)
[group('pathfinding')]
path-bench map="test_large" units="200" group="1":
    cargo run -q --release -p cli -- path-bench --map data/maps/{{ map }} --units {{ units }} --group {{ group }}

# Stuck units (prompt 173): groups drive across every map (bridges, starts, supply points) plus AI games;
# table per map, worst places, every case in build/stuck_audit.csv (args: --map=<name>, --no-ai, --jobs=N)
[group('pathfinding')]
stuck-audit *args:
    cargo run -q --release -p cli -- stuck-audit --csv build/stuck_audit.csv {{ args }}

# Benchmark (prompt 021): craters among moving units of two players, time per tick
[group('pathfinding')]
crater-bench map="test_large" craters="100" per_tick="5" range_m="200":
    cargo run -q --release -p cli -- crater-bench --map data/maps/{{ map }} --craters {{ craters }} --per-tick {{ per_tick }} --range-m {{ range_m }}

# Benchmark a salvo into the densest wood of a map (prompt 085): ticks timed, trees felled and stripped; e.g. `just salvo-bench city_large --caliber 1500 --rounds 18`
[group('performance')]
salvo-bench map="test_large" *args:
    cargo run -q --release -p cli -- salvo-bench --map data/maps/{{ map }} {{ args }}

# Trees in the wind (prompt 086; needs a window): two stills one second apart of a wood's edge, mid and near zoom, and their difference into build/wind_shots/<prefix>_*; extra args go to the shots (e.g. --off=wind is not supported there: compare prefixes instead)
[group('godot')]
wind-shots prefix="after": build
    rm -rf build/trailer/stills
    bash tools/trailer-shots.sh --stills --only=survey_wind_mid,survey_wind_near
    python3 -I tools/wind_shots.py {{ prefix }}

# Camera perspectives in pictures (prompt 217; needs a window): the same fields and village of valley_fields classic and wide as the player sees them, and the wide view with a free camera, as stills into build/perspective/<prefix>/
[group('godot')]
perspective-shots prefix="after": build
    bash tools/trailer-shots.sh --stills --only=survey_perspective_classic,survey_perspective_wide,survey_perspective_edge,survey_perspective_free,survey_perspective_free_dof
    mkdir -p build/perspective/{{ prefix }} && mv build/trailer/stills/survey_perspective_*.png build/perspective/{{ prefix }}/

# Map surround in pictures (prompt 222; needs a window): farms north edge wide & classic, NW corner, dune_coast shoreline, mountain_pass ridge and 24 m close-up seam into build/surround/<prefix>/
[group('godot')]
surround-shots prefix="after": build
    bash tools/trailer-shots.sh --stills --only=survey_perspective_edge,survey_edge_classic,survey_edge_corner,survey_edge_coast,survey_edge_mountain,survey_edge_seam
    mkdir -p build/surround/{{ prefix }} && mv build/trailer/stills/survey_perspective_edge_*.png build/trailer/stills/survey_edge_*.png build/surround/{{ prefix }}/

# Camera tilted flat to the sky in pictures (prompt 246; needs a window): standard view, the flattest before the prompt and the flattest now, on several maps, corner, edge, coast, mountain, quality low, weather and dusk, as stills into build/sky-tilt/<prefix>/; `shots` narrows it (names after survey_sky_, comma separated)
[group('godot')]
sky-shots prefix="after" shots="": build
    #!/usr/bin/env bash
    set -euo pipefail
    if [ -n "{{ shots }}" ]; then
        list=$(printf 'survey_sky_%s,' $(tr ',' ' ' <<<"{{ shots }}"))
    else
        list=$(sed -n 's/^\t"\(survey_sky_[a-z0-9_]*\)": {.*/\1/p' godot/scenes/tools/trailer_shots.gd | tr '\n' ',')
    fi
    rm -f build/trailer/stills/survey_sky_*.png
    bash tools/trailer-shots.sh --stills --only="${list%,}"
    mkdir -p build/sky-tilt/{{ prefix }} && mv build/trailer/stills/survey_sky_*.png build/sky-tilt/{{ prefix }}/

# Fields in pictures (prompt 088; needs a window): river_fields near, middle, far, in rain and in winter, and both sketch maps from above, as stills into build/trailer/stills/
[group('godot')]
field-shots: build
    bash tools/trailer-shots.sh --stills --only=survey_fields_near,survey_fields_mid,survey_fields_far,survey_fields_rain,survey_fields_winter,survey_river_fields,survey_river_fields_winter

# The same places in the forest, desert and Mediterranean biome (prompt 120; needs a window): fields and wood on river_fields, a beach on island_chain, as stills into build/biome-shots/<prefix>/
[group('godot')]
biome-shots prefix="after": build
    #!/usr/bin/env bash
    set -euo pipefail
    shots=$(printf 'survey_biome_%s,' forest desert mediterranean water_forest water_desert water_mediterranean)
    bash tools/trailer-shots.sh --stills --only="${shots%,}"
    mkdir -p build/biome-shots/{{ prefix }} && mv build/trailer/stills/survey_biome_*.png build/biome-shots/{{ prefix }}/

# harbor_city from above and at the harbor, the rock, the slope town and the hinterland (prompt 120; needs a window), as stills into build/harbor-shots/<prefix>/
[group('godot')]
harbor-shots prefix="after": build
    #!/usr/bin/env bash
    set -euo pipefail
    shots=$(printf 'survey_harbor_city_%s,' top harbor rock slope hinterland)
    bash tools/trailer-shots.sh --stills --only="${shots%,}"
    mkdir -p build/harbor-shots/{{ prefix }} && mv build/trailer/stills/survey_harbor_city_*.png build/harbor-shots/{{ prefix }}/

# The archipelago map (prompt 122; needs a window): top, oblique, village, bridge, waterfall and peak, each in the plain forest biome and in the map's vivid look, as stills into build/archipelago/<prefix>/, then side by side with the templates if docs/.vorlagen/inseln/ is there (compare_*.png)
[group('godot')]
archipelago-shots prefix="after": build
    #!/usr/bin/env bash
    set -euo pipefail
    shots=""
    for look in plain vivid; do for view in top oblique village bridge waterfall peak; do shots="$shots,survey_archipelago_${view}_${look}"; done; done
    bash tools/trailer-shots.sh --stills --only="${shots#,}"
    dir=build/archipelago/{{ prefix }}
    mkdir -p "$dir" && mv build/trailer/stills/survey_archipelago_*.png "$dir"/
    ref=docs/.vorlagen/inseln
    if [ -d "$ref" ] && command -v magick >/dev/null; then
        for view in top oblique village; do
            pic=$([ "$view" = top ] && echo inseln_draufsicht || echo inseln_schraeg)
            plain=$(ls "$dir"/survey_archipelago_${view}_plain*.png | head -1)
            vivid=$(ls "$dir"/survey_archipelago_${view}_vivid*.png | head -1)
            magick "$ref/$pic.webp" -resize x540 "$plain" -resize x540 "$vivid" -resize x540 +append "$dir/compare_$view.png"
        done
        echo "comparison pictures: $dir/compare_*.png (template, forest, vivid)"
    fi

# The river front map (prompt 123; needs a window): top, oblique, town, middle bridge, gun position, observation hill, ford, end bridge and corner mountain as stills into build/river_front/<prefix>/, then top and oblique beside the template if docs/.vorlagen/flussfront/ is there (compare_*.png)
[group('godot')]
river-front-shots prefix="after": build
    #!/usr/bin/env bash
    set -euo pipefail
    shots=""
    for view in top oblique town bridge battery obs ford end_bridge peak; do shots="$shots,survey_river_front_${view}"; done
    bash tools/trailer-shots.sh --stills --only="${shots#,}"
    dir=build/river_front/{{ prefix }}
    mkdir -p "$dir" && mv build/trailer/stills/survey_river_front_*.png "$dir"/
    ref=docs/.vorlagen/flussfront/flussfront.webp
    if [ -f "$ref" ] && command -v magick >/dev/null; then
        for view in top oblique; do
            pic=$(ls "$dir"/survey_river_front_${view}*.png | head -1)
            magick "$ref" -resize x540 "$pic" -resize x540 +append "$dir/compare_$view.png"
        done
        echo "comparison pictures: $dir/compare_*.png (template, game)"
    fi

# The trench line map (prompt 124; needs a window): top, oblique, no man's land, front trench, ford, gun rise, camp and ring bridge in the mud look and as plain forest, stills into build/trench_line/<prefix>/, then top and oblique beside the template if docs/.vorlagen/stellungskrieg/ is there (compare_*.png)
[group('godot')]
trench-line-shots prefix="after": build
    #!/usr/bin/env bash
    set -euo pipefail
    shots=""
    for view in top oblique nml front center battery camp flank; do shots="$shots,survey_trench_line_${view},survey_trench_line_${view}_plain"; done
    bash tools/trailer-shots.sh --stills --only="${shots#,}"
    dir=build/trench_line/{{ prefix }}
    mkdir -p "$dir" && mv build/trailer/stills/survey_trench_line_*.png "$dir"/
    ref=docs/.vorlagen/stellungskrieg/stellungskrieg.webp
    if [ -f "$ref" ] && command -v magick >/dev/null; then
        for view in top oblique nml front; do
            pic=$(ls "$dir"/survey_trench_line_${view}_0*.png 2>/dev/null | head -1 || true)
            plain=$(ls "$dir"/survey_trench_line_${view}_plain*.png 2>/dev/null | head -1 || true)
            [ -n "$pic" ] && [ -n "$plain" ] || continue
            magick "$ref" -resize x540 "$pic" -resize x540 "$plain" -resize x540 +append "$dir/compare_$view.png"
        done
        echo "comparison pictures: $dir/compare_*.png (template, mud look, plain forest)"
    fi

# The river fork front map (prompt 125; needs a window): top, oblique, fork, hill front, plain village, gun positions, trench bridge and west lane in the mud look (top, oblique, fork, hill also as plain forest), stills into build/river_fork_front/<prefix>/, then top and oblique beside the template if docs/.vorlagen/flussgabel/ is there (compare_*.png)
[group('godot')]
river-fork-front-shots prefix="after": build
    #!/usr/bin/env bash
    set -euo pipefail
    shots=""
    for view in top oblique fork hill plain battery_n battery_s bridge nml; do shots="$shots,survey_river_fork_front_${view}"; done
    for view in top oblique fork hill; do shots="$shots,survey_river_fork_front_${view}_plain"; done
    bash tools/trailer-shots.sh --stills --only="${shots#,}"
    dir=build/river_fork_front/{{ prefix }}
    mkdir -p "$dir" && mv build/trailer/stills/survey_river_fork_front_*.png "$dir"/
    ref=docs/.vorlagen/flussgabel/flussgabel.webp
    if [ -f "$ref" ] && command -v magick >/dev/null; then
        for view in top oblique fork hill; do
            pic=$(ls "$dir"/survey_river_fork_front_${view}_0*.png 2>/dev/null | head -1 || true)
            plain=$(ls "$dir"/survey_river_fork_front_${view}_plain*.png 2>/dev/null | head -1 || true)
            [ -n "$pic" ] && [ -n "$plain" ] || continue
            magick "$ref" -resize x540 "$pic" -resize x540 "$plain" -resize x540 +append "$dir/compare_$view.png"
        done
        echo "comparison pictures: $dir/compare_*.png (template, mud look, plain forest)"
    fi

# The landmarks viewing map of prompt 137 (needs a window): top, oblique, council hall, clock tower, palace, station, power station, big wheel, ring road, brick blocks and curved fronts as stills into build/city_landmarks/<prefix>/, then top and oblique beside the template if docs/.vorlagen/uhrturm/ is there (compare_*.png)
[group('godot')]
city-landmarks-shots prefix="stage1": build
    #!/usr/bin/env bash
    set -euo pipefail
    shots=""
    for view in top oblique hall tower palace station power wheel ring bricks curves; do shots="$shots,survey_city_landmarks_${view}"; done
    bash tools/trailer-shots.sh --stills --only="${shots#,}"
    dir=build/city_landmarks/{{ prefix }}
    mkdir -p "$dir" && mv build/trailer/stills/survey_city_landmarks_*.png "$dir"/
    ref=docs/.vorlagen/uhrturm/uhrturm.webp
    if [ -f "$ref" ] && command -v magick >/dev/null; then
        for view in top oblique; do
            pic=$(ls "$dir"/survey_city_landmarks_${view}_0*.png 2>/dev/null | head -1 || true)
            [ -n "$pic" ] || continue
            magick \( "$ref" -resize x720 \) \( "$pic" -resize x720 \) +append "$dir/compare_$view.png"
        done
        echo "comparison pictures: $dir/compare_*.png (template, game)"
    fi

# The spa town viewing map of prompt 139 (needs a window): top, oblique, the castle ruin, its keep and gate, the old town and a lane, the villa slope and a villa, the spa house and the lookout tower as stills into build/spa_town_test/<prefix>/, then top and oblique beside the template if docs/.vorlagen/taunusfieber/ is there (compare_*.png)
[group('godot')]
spa-town-shots prefix="stage1": build
    #!/usr/bin/env bash
    set -euo pipefail
    shots=""
    for view in top oblique castle keep gate old_town lane villas villa_close spa_house tower; do shots="$shots,survey_spa_town_test_${view}"; done
    bash tools/trailer-shots.sh --stills --only="${shots#,}"
    dir=build/spa_town_test/{{ prefix }}
    mkdir -p "$dir" && mv build/trailer/stills/survey_spa_town_test_*.png "$dir"/
    ref=docs/.vorlagen/taunusfieber/taunusfieber.webp
    if [ -f "$ref" ] && command -v magick >/dev/null; then
        for view in top oblique castle old_town villas; do
            pic=$(ls "$dir"/survey_spa_town_test_${view}_0*.png 2>/dev/null | head -1 || true)
            [ -n "$pic" ] || continue
            magick \( "$ref" -resize x720 \) \( "$pic" -resize x720 \) +append "$dir/compare_$view.png"
        done
        echo "comparison pictures: $dir/compare_*.png (template, game)"
    fi

# The alpine town viewing map of prompt 141 (needs a window): top, oblique, the cathedral, the square with its arcades, the old town, the fortress and its gate, the airfield, the station and the viaduct as stills into build/alpine_town_test/<prefix>/, then those beside the template if docs/.vorlagen/alpenstadt/ is there (compare_*.png)
[group('godot')]
alpine-town-shots prefix="stage1": build
    #!/usr/bin/env bash
    set -euo pipefail
    shots=""
    for view in top oblique cathedral square old_town arcades fortress fortress_gate airfield station viaduct viaduct_close; do shots="$shots,survey_alpine_town_test_${view}"; done
    bash tools/trailer-shots.sh --stills --only="${shots#,}"
    dir=build/alpine_town_test/{{ prefix }}
    mkdir -p "$dir" && mv build/trailer/stills/survey_alpine_town_test_*.png "$dir"/
    ref=docs/.vorlagen/alpenstadt/alpenstadt.webp
    if [ -f "$ref" ] && command -v magick >/dev/null; then
        for view in top oblique cathedral old_town fortress airfield station viaduct; do
            pic=$(ls "$dir"/survey_alpine_town_test_${view}_0*.png 2>/dev/null | head -1 || true)
            [ -n "$pic" ] || continue
            magick \( "$ref" -resize x720 \) \( "$pic" -resize x720 \) +append "$dir/compare_$view.png"
        done
        echo "comparison pictures: $dir/compare_*.png (template, game)"
    fi

# The southern city viewing map of prompt 144 (needs a window): top, oblique, the stadium, its gate and field, the avenue, the blocks and a street, the palazzo, the palazzine, the hall, the sports grounds and the round square as stills into build/south_city_test/<prefix>/, then the main views beside the template if docs/.vorlagen/ockerstadt/ is there (compare_*.png)
[group('godot')]
south-city-shots prefix="stage1": build
    #!/usr/bin/env bash
    set -euo pipefail
    shots=""
    for view in top oblique stadium stadium_gate stadium_field avenue blocks block_street palazzo palazzine palazzine_close hall sports rondell; do shots="$shots,survey_south_city_test_${view}"; done
    bash tools/trailer-shots.sh --stills --only="${shots#,}"
    dir=build/south_city_test/{{ prefix }}
    mkdir -p "$dir" && mv build/trailer/stills/survey_south_city_test_*.png "$dir"/
    ref=docs/.vorlagen/ockerstadt/ockerstadt.webp
    if [ -f "$ref" ] && command -v magick >/dev/null; then
        for view in top oblique stadium stadium_field blocks palazzo palazzine sports; do
            pic=$(ls "$dir"/survey_south_city_test_${view}_0*.png 2>/dev/null | head -1 || true)
            [ -n "$pic" ] || continue
            magick \( "$ref" -resize x720 \) \( "$pic" -resize x720 \) +append "$dir/compare_$view.png"
        done
        echo "comparison pictures: $dir/compare_*.png (template, game)"
    fi

# The bocage viewing map (prompt 147; needs a window): top, oblique, the fields, a gap with its gate, the two sunken lanes, the farm and the open field as stills into build/bocage_test/<prefix>/, top and fields beside the template if docs/.vorlagen/heckenkueste/ is there (compare_*.png)
[group('godot')]
bocage-test-shots prefix="stage1" views="top oblique fields gap lane lane_east farm open_field": build
    #!/usr/bin/env bash
    set -euo pipefail
    shots=""
    for view in {{ views }}; do shots="$shots,survey_bocage_test_${view}"; done
    bash tools/trailer-shots.sh --stills --only="${shots#,}"
    dir=build/bocage_test/{{ prefix }}
    mkdir -p "$dir" && mv build/trailer/stills/survey_bocage_test_*.png "$dir"/
    ref=docs/.vorlagen/heckenkueste/heckenkueste.webp
    if [ -f "$ref" ] && command -v magick >/dev/null; then
        for view in top oblique fields gap lane; do
            pic=$(ls "$dir"/survey_bocage_test_${view}_0*.png 2>/dev/null | head -1 || true)
            [ -n "$pic" ] || continue
            magick \( "$ref" -resize x720 \) \( "$pic" -resize x720 \) +append "$dir/compare_$view.png"
        done
        echo "comparison pictures: $dir/compare_*.png (template, game)"
    fi

# The hedgerow coast (prompt 147; needs a window): top, oblique, the west half, the beach, an exit, a bunker, the church village, the abbey, the bocage and a gap, a sunken lane, a bridge, the south field and a camp as stills into build/hedgerow_coast/<prefix>/, then top, oblique, church, abbey and bocage beside the template if docs/.vorlagen/heckenkueste/ is there (compare_*.png); `views` picks some
[group('godot')]
hedgerow-coast-shots prefix="after" views="top oblique west beach exit bunker church abbey bocage gap lane bridge south_field camp": build
    #!/usr/bin/env bash
    set -euo pipefail
    shots=""
    for view in {{ views }}; do shots="$shots,survey_hedgerow_coast_${view}"; done
    bash tools/trailer-shots.sh --stills --only="${shots#,}"
    dir=build/hedgerow_coast/{{ prefix }}
    mkdir -p "$dir" && mv build/trailer/stills/survey_hedgerow_coast_*.png "$dir"/
    ref=docs/.vorlagen/heckenkueste/heckenkueste.webp
    if [ -f "$ref" ] && command -v magick >/dev/null; then
        for view in top oblique church abbey bocage beach; do
            pic=$(ls "$dir"/survey_hedgerow_coast_${view}_0*.png 2>/dev/null | head -1 || true)
            [ -n "$pic" ] || continue
            magick \( "$ref" -resize x720 \) \( "$pic" -resize x720 \) +append "$dir/compare_$view.png"
        done
        echo "comparison pictures: $dir/compare_*.png (template, game)"
    fi

# The alpine city map (prompt 142; needs a window): top, oblique, the fortress hill with its serpentine and gate, old town and cathedral, the middle bridges, station, airfield, both viaducts, the north-west mountains, the south pass, the north strip, the west and four parks as stills into build/alpine_city/<prefix>/, then top, oblique, fortress, old town, station, airfield and viaduct beside the template if docs/.vorlagen/alpenstadt/ is there (compare_*.png); `views` picks some
[group('godot')]
alpine-city-shots prefix="after" views="top oblique fortress serpentine fortress_gate old_town cathedral bridges station airfield viaduct viaduct_east mountains south north_strip west south_west bend_park south_park west_park": build
    #!/usr/bin/env bash
    set -euo pipefail
    shots=""
    for view in {{ views }}; do shots="$shots,survey_alpine_city_${view}"; done
    bash tools/trailer-shots.sh --stills --only="${shots#,}"
    dir=build/alpine_city/{{ prefix }}
    mkdir -p "$dir" && mv build/trailer/stills/survey_alpine_city_*.png "$dir"/
    ref=docs/.vorlagen/alpenstadt/alpenstadt.webp
    if [ -f "$ref" ] && command -v magick >/dev/null; then
        for view in top oblique fortress old_town station airfield viaduct; do
            pic=$(ls "$dir"/survey_alpine_city_${view}_0*.png 2>/dev/null | head -1 || true)
            [ -n "$pic" ] || continue
            magick \( "$ref" -resize x720 \) \( "$pic" -resize x720 \) +append "$dir/compare_$view.png"
        done
        echo "comparison pictures: $dir/compare_*.png (template, game)"
    fi

# The red canyon map (prompt 146; needs a window): top, oblique, island, fork, north bridge, confluence, south, narrows, floor, terrace, walls, camp, ruin, mine, works, summit, west and east as stills into build/red_canyon/<prefix>/, then top, oblique, island and south beside the template if docs/.vorlagen/canyon/ is there (compare_*.png); `views` picks some
[group('godot')]
red-canyon-shots prefix="after" views="top oblique island fork north_bridge confluence south narrows floor terrace walls camp ruin mine works summit west east": build
    #!/usr/bin/env bash
    set -euo pipefail
    shots=""
    for view in {{ views }}; do shots="$shots,survey_red_canyon_${view}"; done
    bash tools/trailer-shots.sh --stills --only="${shots#,}"
    dir=build/red_canyon/{{ prefix }}
    mkdir -p "$dir" && mv build/trailer/stills/survey_red_canyon_*.png "$dir"/
    ref=docs/.vorlagen/canyon/canyon.webp
    if [ -f "$ref" ] && command -v magick >/dev/null; then
        for view in top oblique island south; do
            pic=$(ls "$dir"/survey_red_canyon_${view}_0*.png 2>/dev/null | head -1 || true)
            [ -n "$pic" ] || continue
            magick \( "$ref" -resize x720 \) \( "$pic" -resize x720 \) +append "$dir/compare_$view.png"
        done
        echo "comparison pictures: $dir/compare_*.png (template, game)"
    fi

# The height steps map (prompt 149; needs a window): top, oblique, the three levels from the valley, the west half, the summit and its serpentine, the west plateau and its serpentine, the village, the source waterfall, the mine, both portals of the west tunnel and the two west camps as stills into build/height_steps/<prefix>/, then top, oblique, levels and summit beside the template if docs/.vorlagen/hoehenstufen/ is there (compare_*.png); `views` picks some
[group('godot')]
height-steps-shots prefix="after" views="top oblique levels west summit serpentine plateau plateau_serpentine village waterfall mine tunnel portal_north camp_nw camp_sw": build
    #!/usr/bin/env bash
    set -euo pipefail
    shots=""
    for view in {{ views }}; do shots="$shots,survey_height_steps_${view}"; done
    bash tools/trailer-shots.sh --stills --only="${shots#,}"
    dir=build/height_steps/{{ prefix }}
    mkdir -p "$dir" && mv build/trailer/stills/survey_height_steps_*.png "$dir"/
    ref=docs/.vorlagen/hoehenstufen/hoehenstufen.webp
    if [ -f "$ref" ] && command -v magick >/dev/null; then
        for view in top oblique levels summit; do
            pic=$(ls "$dir"/survey_height_steps_${view}_0*.png 2>/dev/null | head -1 || true)
            [ -n "$pic" ] || continue
            magick \( "$ref" -resize x720 \) \( "$pic" -resize x720 \) +append "$dir/compare_$view.png"
        done
        echo "comparison pictures: $dir/compare_*.png (template, game)"
    fi

# The snow pass map (prompt 150; needs a window): top, oblique, the basin, the gorge, both viaducts, the falls, the fortress, the monastery, the mountain and the weather house, the west and the east pass, two tunnel portals, the west and the east half, the lower valley, the works and a camp as stills into build/snow_pass/<prefix>/, then top, oblique, basin, gorge, west and east beside the template if docs/.vorlagen/schneepass/ is there (compare_*.png); `views` picks some
[group('godot')]
snow-pass-shots prefix="after" views="top oblique basin gorge north_viaduct south_viaduct falls fortress monastery mountain_house weather_house west_pass east_pass west_tunnel north_tunnel west east lower works camp": build
    #!/usr/bin/env bash
    set -euo pipefail
    shots=""
    for view in {{ views }}; do shots="$shots,survey_snow_pass_${view}"; done
    bash tools/trailer-shots.sh --stills --only="${shots#,}"
    dir=build/snow_pass/{{ prefix }}
    mkdir -p "$dir" && mv build/trailer/stills/survey_snow_pass_*.png "$dir"/
    ref=docs/.vorlagen/schneepass/schneepass.webp
    if [ -f "$ref" ] && command -v magick >/dev/null; then
        for view in top oblique basin gorge west east; do
            pic=$(ls "$dir"/survey_snow_pass_${view}_0*.png 2>/dev/null | head -1 || true)
            [ -n "$pic" ] || continue
            magick \( "$ref" -resize x720 \) \( "$pic" -resize x720 \) +append "$dir/compare_$view.png"
        done
        echo "comparison pictures: $dir/compare_*.png (template, game)"
    fi

# The polder building blocks of prompt 151 on canal_test (needs a window): from above, oblique, along the canal between its dikes (the dike in section), a dike, the polder strips, a bridge in the game camera, the lock, the weir and the reed corner as stills into build/canal_test/<prefix>/
[group('godot')]
canal-test-shots prefix="after" views="top oblique section dike polder bridge lock weir reeds": build
    #!/usr/bin/env bash
    set -euo pipefail
    shots=""
    for view in {{ views }}; do shots="$shots,survey_canal_test_${view}"; done
    bash tools/trailer-shots.sh --stills --only="${shots#,}"
    dir=build/canal_test/{{ prefix }}
    mkdir -p "$dir" && mv build/trailer/stills/survey_canal_test_*.png "$dir"/

# The small polder map (prompt 151; needs a window): top, oblique, the town, the west half, the west bridge, the lock, the weir, the polder, the farm, the windmill, along the dike, the reed corner, the game camera, the bridge test before and after the west bridge fell as stills into build/polder_small/<prefix>/, then top, oblique, town and west beside the template if docs/.vorlagen/polder/ is there (compare_*.png); `views` picks some
[group('godot')]
polder-small-shots prefix="after" views="top oblique town west bridge lock weir polder farm mill dike reeds game bridge_before bridge_after": build
    #!/usr/bin/env bash
    set -euo pipefail
    shots=""
    for view in {{ views }}; do shots="$shots,survey_polder_small_${view}"; done
    bash tools/trailer-shots.sh --stills --only="${shots#,}"
    dir=build/polder_small/{{ prefix }}
    mkdir -p "$dir" && mv build/trailer/stills/survey_polder_small_*.png "$dir"/
    ref=docs/.vorlagen/polder/polder.webp
    if [ -f "$ref" ] && command -v magick >/dev/null; then
        for view in top oblique town west; do
            pic=$(ls "$dir"/survey_polder_small_${view}_0*.png 2>/dev/null | head -1 || true)
            [ -n "$pic" ] || continue
            magick \( "$ref" -crop 492x392+1044+442 +repage -resize x720 \) \( "$pic" -resize x720 \) +append "$dir/compare_$view.png"
        done
        echo "comparison pictures: $dir/compare_*.png (template, game)"
    fi

# The medium polder map (prompt 152; needs a window): top, oblique, the town, the west half, the north polder, the north-west bridge, the north bridge, the lock, the weir, the cross canal's stone and timber bridges, the island's timber bridge, a village, a farm, a windmill, along the dike, a reed corner, the polder, the game camera as stills into build/polder_medium/<prefix>/, then top, oblique, town and west beside the template if docs/.vorlagen/polder/ is there (compare_*.png); `views` picks some
[group('godot')]
polder-medium-shots prefix="after" views="top oblique town west north bridge_nw bridge_n lock weir cross_stone cross_wood island_wood village farm mill dike reeds polder game": build
    #!/usr/bin/env bash
    set -euo pipefail
    shots=""
    for view in {{ views }}; do shots="$shots,survey_polder_medium_${view}"; done
    bash tools/trailer-shots.sh --stills --only="${shots#,}"
    dir=build/polder_medium/{{ prefix }}
    mkdir -p "$dir" && mv build/trailer/stills/survey_polder_medium_*.png "$dir"/
    ref=docs/.vorlagen/polder/polder.webp
    if [ -f "$ref" ] && command -v magick >/dev/null; then
        for view in top oblique town west; do
            pic=$(ls "$dir"/survey_polder_medium_${view}_0*.png 2>/dev/null | head -1 || true)
            [ -n "$pic" ] || continue
            magick \( "$ref" -crop 490x430+1045+0 +repage -resize x720 \) \( "$pic" -resize x720 \) +append "$dir/compare_$view.png"
        done
        echo "comparison pictures: $dir/compare_*.png (template, game)"
    fi

# The large polder map (prompt 152; needs a window): top, oblique, the fortress, the west half, the north and the south polder, the works, the lock works, the west gate, a bastion, a postern, a main canal bridge, the cross canal's stone and timber bridges, a village, the windmill row, the old dike line, the middle field, the game camera, the bridge test before and after the second main canal bridge fell as stills into build/polder_large/<prefix>/, then top, oblique, fortress and west beside the template if docs/.vorlagen/polder/ is there (compare_*.png); `views` picks some
[group('godot')]
polder-large-shots prefix="after" views="top oblique fortress west north south works lock_works gate bastion postern bridge_main cross_stone cross_wood village mills inner_dike field game bridge_before bridge_after": build
    #!/usr/bin/env bash
    set -euo pipefail
    shots=""
    for view in {{ views }}; do shots="$shots,survey_polder_large_${view}"; done
    bash tools/trailer-shots.sh --stills --only="${shots#,}"
    dir=build/polder_large/{{ prefix }}
    mkdir -p "$dir" && mv build/trailer/stills/survey_polder_large_*.png "$dir"/
    ref=docs/.vorlagen/polder/polder.webp
    if [ -f "$ref" ] && command -v magick >/dev/null; then
        for view in top oblique fortress west; do
            pic=$(ls "$dir"/survey_polder_large_${view}_0*.png 2>/dev/null | head -1 || true)
            [ -n "$pic" ] || continue
            magick \( "$ref" -crop 1035x830+0+0 +repage -resize x720 \) \( "$pic" -resize x720 \) +append "$dir/compare_$view.png"
        done
        echo "comparison pictures: $dir/compare_*.png (template, game)"
    fi

# The ochre city map (prompt 145; needs a window): top, oblique, the inner city, the rondel, the axis bridge, the stadium, the park hill, the S-loop, the south-east quarter and its palazzine, the north, north-west and south-west quarters, the south bridge, a camp and the sports grounds as stills into build/ochre_city/<prefix>/, then top, oblique, inner city, stadium, park hill, loop and south-east beside the template if docs/.vorlagen/ockerstadt/ is there (compare_*.png); `views` picks some
[group('godot')]
ochre-city-shots prefix="after" views="top oblique inner_city rondel axis_bridge stadium park_hill loop south_east palazzine north north_west south_west south_bridge camp sports": build
    #!/usr/bin/env bash
    set -euo pipefail
    shots=""
    for view in {{ views }}; do shots="$shots,survey_ochre_city_${view}"; done
    bash tools/trailer-shots.sh --stills --only="${shots#,}"
    dir=build/ochre_city/{{ prefix }}
    mkdir -p "$dir" && mv build/trailer/stills/survey_ochre_city_*.png "$dir"/
    ref=docs/.vorlagen/ockerstadt/ockerstadt.webp
    if [ -f "$ref" ] && command -v magick >/dev/null; then
        for view in top oblique inner_city stadium park_hill loop south_east; do
            pic=$(ls "$dir"/survey_ochre_city_${view}_0*.png 2>/dev/null | head -1 || true)
            [ -n "$pic" ] || continue
            magick \( "$ref" -resize x720 \) \( "$pic" -resize x720 \) +append "$dir/compare_$view.png"
        done
        echo "comparison pictures: $dir/compare_*.png (template, game)"
    fi

# The taunus fever map (prompt 140; needs a window): top, oblique, the mountain with its serpentine and summit, the castle hill and its gate, the rock ridge, the meadow valley, market, old town, spa quarter, station, the villa quarters south, north and east and the street village as stills into build/taunus_fever/<prefix>/, then top, oblique, mountain, castle and old town beside the template if docs/.vorlagen/taunusfieber/ is there (compare_*.png); `views` picks some
[group('godot')]
taunus-fever-shots prefix="after" views="top oblique mountain serpentine summit castle castle_gate ridge valley market old_town spa station south north east village_sw": build
    #!/usr/bin/env bash
    set -euo pipefail
    shots=""
    for view in {{ views }}; do shots="$shots,survey_taunus_fever_${view}"; done
    bash tools/trailer-shots.sh --stills --only="${shots#,}"
    dir=build/taunus_fever/{{ prefix }}
    mkdir -p "$dir" && mv build/trailer/stills/survey_taunus_fever_*.png "$dir"/
    ref=docs/.vorlagen/taunusfieber/taunusfieber.webp
    if [ -f "$ref" ] && command -v magick >/dev/null; then
        for view in top oblique mountain castle old_town; do
            pic=$(ls "$dir"/survey_taunus_fever_${view}_0*.png 2>/dev/null | head -1 || true)
            [ -n "$pic" ] || continue
            magick \( "$ref" -resize x720 \) \( "$pic" -resize x720 \) +append "$dir/compare_$view.png"
        done
        echo "comparison pictures: $dir/compare_*.png (template, game)"
    fi

# The iron tower map (prompt 136; needs a window): top, oblique, middle bridge, palace, tower, a star square, a side street, an island, the north bridge, a block in ruins and the quadrangle as stills into build/iron_tower/<prefix>/, then top and oblique beside the template (turned by 37° so that its axis runs west-east like the map's) if docs/.vorlagen/eisenturm/ is there (compare_*.png)
[group('godot')]
iron-tower-shots prefix="after": build
    #!/usr/bin/env bash
    set -euo pipefail
    shots=""
    for view in top oblique middle palace tower star street island bridge ruins quad; do shots="$shots,survey_iron_tower_${view}"; done
    bash tools/trailer-shots.sh --stills --only="${shots#,}"
    dir=build/iron_tower/{{ prefix }}
    mkdir -p "$dir" && mv build/trailer/stills/survey_iron_tower_*.png "$dir"/
    ref=docs/.vorlagen/eisenturm/eisenturm.webp
    if [ -f "$ref" ] && command -v magick >/dev/null; then
        for view in top oblique; do
            pic=$(ls "$dir"/survey_iron_tower_${view}_0*.png 2>/dev/null | head -1 || true)
            [ -n "$pic" ] || continue
            magick \( "$ref" -background '#3a4a30' -rotate -37 +repage -gravity center -crop 70%x64%+0+0 +repage -resize x720 \) \( "$pic" -resize x720 \) +append "$dir/compare_$view.png"
        done
        echo "comparison pictures: $dir/compare_*.png (template turned, game)"
    fi

# The clock tower map (prompt 138; needs a window): top, oblique, middle bridge, council hall and clock tower, big wheel, station, palace, power station, church, a round park, the north strip, a side street and blocks in ruins as stills into build/clock_tower/<prefix>/, then top and oblique beside the template if docs/.vorlagen/uhrturm/ is there (compare_*.png)
[group('godot')]
clock-tower-shots prefix="after": build
    #!/usr/bin/env bash
    set -euo pipefail
    shots=""
    for view in top oblique middle clock wheel station palace power church round strip street ruins; do shots="$shots,survey_clock_tower_${view}"; done
    bash tools/trailer-shots.sh --stills --only="${shots#,}"
    dir=build/clock_tower/{{ prefix }}
    mkdir -p "$dir" && mv build/trailer/stills/survey_clock_tower_*.png "$dir"/
    ref=docs/.vorlagen/uhrturm/uhrturm.webp
    if [ -f "$ref" ] && command -v magick >/dev/null; then
        for view in top oblique; do
            pic=$(ls "$dir"/survey_clock_tower_${view}_0*.png 2>/dev/null | head -1 || true)
            [ -n "$pic" ] || continue
            magick \( "$ref" -resize x720 \) \( "$pic" -resize x720 \) +append "$dir/compare_$view.png"
        done
        echo "comparison pictures: $dir/compare_*.png (template, game)"
    fi

# The factory city demo map (prompt 156; needs a window): overview and landmark stills into build/factory_city/<prefix>/ beside fabrikstadt.webp
[group('godot')]
factory-city-shots prefix="after": build
    #!/usr/bin/env bash
    set -euo pipefail
    shots=""
    for view in top oblique works roundhouse station town_hall harbor south bridges; do shots="$shots,survey_factory_city_${view}"; done
    bash tools/trailer-shots.sh --stills --only="${shots#,}"
    dir=build/factory_city/{{ prefix }}
    mkdir -p "$dir" && mv build/trailer/stills/survey_factory_city_*.png "$dir"/
    ref=docs/.vorlagen/fabrikstadt/fabrikstadt.webp
    if [ -f "$ref" ] && command -v magick >/dev/null; then
        for view in top oblique; do
            pic=$(ls "$dir"/survey_factory_city_${view}_0*.png 2>/dev/null | head -1 || true)
            [ -n "$pic" ] || continue
            magick \( "$ref" -resize x1080 \) \( "$pic" -resize x1080 -gravity center -crop 1400x1080+0+0 +repage \) +append "$dir/compare_$view.png"
        done
        echo "comparison pictures: $dir/compare_*.png (template, game)"
    fi

# The desert plateau map (prompt 133; needs a window): top, oblique, middle plateau, a ramp, a wadi ford, a bridge, an oasis, a fort and a derrick as stills into build/desert_plateau/<prefix>/, then top and oblique beside the template if docs/.vorlagen/wuestenplateau/ is there (compare_*.png)
[group('godot')]
desert-plateau-shots prefix="after": build
    #!/usr/bin/env bash
    set -euo pipefail
    shots=""
    for view in top oblique middle ramp wadi bridge oasis fort derrick; do shots="$shots,survey_desert_plateau_${view}"; done
    bash tools/trailer-shots.sh --stills --only="${shots#,}"
    dir=build/desert_plateau/{{ prefix }}
    mkdir -p "$dir" && mv build/trailer/stills/survey_desert_plateau_*.png "$dir"/
    ref=docs/.vorlagen/wuestenplateau/wuestenplateau.webp
    if [ -f "$ref" ] && command -v magick >/dev/null; then
        for view in top oblique; do
            pic=$(ls "$dir"/survey_desert_plateau_${view}_0*.png 2>/dev/null | head -1 || true)
            [ -n "$pic" ] || continue
            magick "$ref" -resize x720 "$pic" -resize x720 +append "$dir/compare_$view.png"
        done
        echo "comparison pictures: $dir/compare_*.png (template, game)"
    fi

# The meander valley map (prompt 132; needs a window): top, oblique, two serpentines, middle bridge, manor, loops and a mesa top as stills into build/meander_valley/<prefix>/, then top and oblique beside the template if docs/.vorlagen/maeandertal/ is there (compare_*.png)
[group('godot')]
meander-valley-shots prefix="after": build
    #!/usr/bin/env bash
    set -euo pipefail
    shots=""
    for view in top oblique serpentine serpentine_2 bridge manor loops mesa_top; do shots="$shots,survey_meander_valley_${view}"; done
    bash tools/trailer-shots.sh --stills --only="${shots#,}"
    dir=build/meander_valley/{{ prefix }}
    mkdir -p "$dir" && mv build/trailer/stills/survey_meander_valley_*.png "$dir"/
    ref=docs/.vorlagen/maeandertal/maeandertal.webp
    if [ -f "$ref" ] && command -v magick >/dev/null; then
        for view in top oblique serpentine; do
            pic=$(ls "$dir"/survey_meander_valley_${view}_0*.png 2>/dev/null | head -1 || true)
            [ -n "$pic" ] || continue
            magick "$ref" -resize x720 "$pic" -resize x720 +append "$dir/compare_$view.png"
        done
        echo "comparison pictures: $dir/compare_*.png (template, game)"
    fi

# The battery heights map (prompt 131; needs a window): top, oblique, middle bridge, north bridge, marsh, big height, a gun position, camp, village and small height as stills into build/battery_heights/<prefix>/, then top and oblique beside the template if docs/.vorlagen/batteriehoehen/ is there (compare_*.png)
[group('godot')]
battery-heights-shots prefix="after": build
    #!/usr/bin/env bash
    set -euo pipefail
    shots=""
    for view in top oblique bridge north_bridge marsh height battery camp village small_height; do shots="$shots,survey_battery_heights_${view}"; done
    bash tools/trailer-shots.sh --stills --only="${shots#,}"
    dir=build/battery_heights/{{ prefix }}
    mkdir -p "$dir" && mv build/trailer/stills/survey_battery_heights_*.png "$dir"/
    ref=docs/.vorlagen/batteriehoehen/batteriehoehen.webp
    if [ -f "$ref" ] && command -v magick >/dev/null; then
        for view in top oblique; do
            pic=$(ls "$dir"/survey_battery_heights_${view}_0*.png 2>/dev/null | head -1 || true)
            [ -n "$pic" ] || continue
            magick "$ref" -resize x720 "$pic" -resize x720 +append "$dir/compare_$view.png"
        done
        echo "comparison pictures: $dir/compare_*.png (template, game)"
    fi

# The mesa desert map (prompt 126; needs a window): top, oblique, centre ring, north plateau, a ramp, the sheltered hollow, the north-east basin and the east plateau as stills into build/mesa_desert/<prefix>/, then top and oblique beside the template if docs/.vorlagen/tafelberge/ is there (compare_*.png)
[group('godot')]
mesa-desert-shots prefix="after": build
    #!/usr/bin/env bash
    set -euo pipefail
    shots=""
    for view in top oblique ring plateau ramp hollow basin east; do shots="$shots,survey_mesa_desert_${view}"; done
    bash tools/trailer-shots.sh --stills --only="${shots#,}"
    dir=build/mesa_desert/{{ prefix }}
    mkdir -p "$dir" && mv build/trailer/stills/survey_mesa_desert_*.png "$dir"/
    ref=docs/.vorlagen/tafelberge/tafelberge.webp
    if [ -f "$ref" ] && command -v magick >/dev/null; then
        for view in top oblique ring plateau; do
            pic=$(ls "$dir"/survey_mesa_desert_${view}_0*.png 2>/dev/null | head -1 || true)
            [ -n "$pic" ] || continue
            magick "$ref" -resize x540 "$pic" -resize x540 +append "$dir/compare_$view.png"
        done
        echo "comparison pictures: $dir/compare_*.png (template, game)"
    fi

# The Kessel lake map (prompt 128; needs a window): top, oblique, the rock ring, the hamlet, a climb, the north-west lake with its fords, the north village and the north-east mountains as stills into build/kessel_lake/<prefix>/, then top and oblique beside the design drawing if docs/.vorlagen/kesselsee/ is there (compare_*.png)
[group('godot')]
kessel-lake-shots prefix="after": build
    #!/usr/bin/env bash
    set -euo pipefail
    shots=""
    for view in top oblique kessel hamlet climb lake village mountain; do shots="$shots,survey_kessel_lake_${view}"; done
    bash tools/trailer-shots.sh --stills --only="${shots#,}"
    dir=build/kessel_lake/{{ prefix }}
    mkdir -p "$dir" && mv build/trailer/stills/survey_kessel_lake_*.png "$dir"/
    ref=docs/.vorlagen/kesselsee/kesselsee_entwurf.svg
    if [ -f "$ref" ] && command -v magick >/dev/null; then
        # The map square of the drawing (x 60-620, y 20-580 of 680 x 670).
        magick -density 150 "$ref" -crop 875x875+94+31 +repage "$dir/template.png"
        for view in top oblique kessel lake; do
            pic=$(ls "$dir"/survey_kessel_lake_${view}_0*.png 2>/dev/null | head -1 || true)
            [ -n "$pic" ] || continue
            magick "$dir/template.png" -resize x540 "$pic" -resize x540 +append "$dir/compare_$view.png"
        done
        echo "comparison pictures: $dir/compare_*.png (design drawing, game)"
    fi

# The pit hill map (prompt 129; needs a window): top, oblique, low from the side, the hill, its top with the pits, a ramp, the west ridge, the north mountains, the north-west lake and the railway as stills into build/pit_hill/<prefix>/, then top, oblique, side and hill beside the design drawing if docs/.vorlagen/grubenhuegel/ is there (compare_*.png)
[group('godot')]
pit-hill-shots prefix="after": build
    #!/usr/bin/env bash
    set -euo pipefail
    shots=""
    for view in top oblique side hill kuppe ramp ridge mountain lake station; do shots="$shots,survey_pit_hill_${view}"; done
    bash tools/trailer-shots.sh --stills --only="${shots#,}"
    dir=build/pit_hill/{{ prefix }}
    mkdir -p "$dir" && mv build/trailer/stills/survey_pit_hill_*.png "$dir"/
    ref=docs/.vorlagen/grubenhuegel/grubenhuegel_entwurf.svg
    if [ -f "$ref" ] && command -v magick >/dev/null; then
        # The map square of the drawing (x 60-620, y 20-580 of 680 x 600).
        magick -density 150 "$ref" -crop 875x875+94+31 +repage "$dir/template.png"
        for view in top oblique side hill; do
            pic=$(ls "$dir"/survey_pit_hill_${view}_0*.png 2>/dev/null | head -1 || true)
            [ -n "$pic" ] || continue
            magick "$dir/template.png" -resize x540 "$pic" -resize x540 +append "$dir/compare_$view.png"
        done
        echo "comparison pictures: $dir/compare_*.png (design drawing, game)"
    fi

# The omega bend map (prompt 130; needs a window): top, oblique, the loop, the peninsula village, a south bridge, a loop bridge, the neck, the pond, a wood strip, the bridgehead hamlet, the north quarter and the station as stills into build/omega_bend/<prefix>/, then top, oblique, loop and pond beside the design drawing if docs/.vorlagen/omegaschleife/ is there (compare_*.png)
[group('godot')]
omega-bend-shots prefix="after": build
    #!/usr/bin/env bash
    set -euo pipefail
    shots=""
    for view in top oblique loop village bridge loopbridge neck pond woodstrip hamlet north station; do shots="$shots,survey_omega_bend_${view}"; done
    bash tools/trailer-shots.sh --stills --only="${shots#,}"
    dir=build/omega_bend/{{ prefix }}
    mkdir -p "$dir" && mv build/trailer/stills/survey_omega_bend_*.png "$dir"/
    ref=docs/.vorlagen/omegaschleife/omegaschleife_entwurf.svg
    if [ -f "$ref" ] && command -v magick >/dev/null; then
        # The map square of the drawing (x 60-620, y 20-580 of 680 x 600).
        # ImageMagick's own SVG renderer leaves out the stroked paths (river,
        # ways), so macOS Quick Look renders it where it is there (1360 px
        # wide: the square is 1120 px from (120, 40)).
        if command -v qlmanage >/dev/null && qlmanage -t -s 1360 -o "$dir" "$ref" >/dev/null 2>&1; then
            magick "$dir/$(basename "$ref").png" -crop 1120x1120+120+40 +repage "$dir/template.png"
            rm -f "$dir/$(basename "$ref").png"
        else
            magick -density 150 "$ref" -crop 875x875+94+31 +repage "$dir/template.png"
        fi
        for view in top oblique loop pond; do
            pic=$(ls "$dir"/survey_omega_bend_${view}_0*.png 2>/dev/null | head -1 || true)
            [ -n "$pic" ] || continue
            magick "$dir/template.png" -resize x540 "$pic" -resize x540 +append "$dir/compare_$view.png"
        done
        echo "comparison pictures: $dir/compare_*.png (design drawing, game)"
    fi

# The Mediterranean test map med_village: village, church, terraced olive hill, farmstead, overview (prompt 120; needs a window), stills into build/med-shots/<prefix>/
[group('godot')]
med-shots prefix="after": build
    #!/usr/bin/env bash
    set -euo pipefail
    shots=$(printf 'survey_med_%s,' village church terraces farm top)
    bash tools/trailer-shots.sh --stills --only="${shots%,}"
    mkdir -p build/med-shots/{{ prefix }} && mv build/trailer/stills/survey_med_*.png build/med-shots/{{ prefix }}/

# Shells in the air (prompt 199; needs a window): mortars, a howitzer battery and a tank duel by day, evening and night as stills into build/shell-shots/<prefix>/; `--video` records the clips instead (build/trailer/survey_shells_*.avi)
[group('godot')]
shell-shots prefix="after" *args: build
    #!/usr/bin/env bash
    set -euo pipefail
    shots=$(printf 'survey_shells_%s,' mortar_day mortar_evening mortar_night howitzer_day howitzer_evening howitzer_night duel_day duel_evening duel_night)
    if [ "{{ args }}" = "--video" ]; then
        bash tools/trailer-shots.sh --only="${shots%,}"
        exit 0
    fi
    bash tools/trailer-shots.sh --stills --only="${shots%,}"
    mkdir -p build/shell-shots/{{ prefix }} && mv build/trailer/stills/survey_shells_*.png build/shell-shots/{{ prefix }}/

# Smoke in pictures (prompt 200; needs a window): wreck and grass fire, a smoke screen, mortar impacts by day and evening, a column's dust and the battle at the houses, as stills into build/smoke-shots/<prefix>/
[group('godot')]
smoke-shots prefix="after": build
    #!/usr/bin/env bash
    set -euo pipefail
    shots=$(printf 'survey_smoke_%s,' wreck_near_day wreck_day wreck_evening wall_day wall_near_day wall_evening mortar_day mortar_evening)
    bash tools/trailer-shots.sh --stills --only="${shots}column_pass,battle_house_center"
    mkdir -p build/smoke-shots/{{ prefix }}
    mv build/trailer/stills/survey_smoke_*.png build/trailer/stills/column_pass_*.png build/trailer/stills/battle_house_center_*.png build/smoke-shots/{{ prefix }}/

# The demo battle of bocage_front in pictures (prompts 248, 249; needs a window): the deployment from above, the German line, the Soviet line at an angle, the barrage, the advance, the wire, the counterattack; the tanks of the breakthrough in their files, the Soviet side (from above, farmstead, hamlet, barn), the corridor, the bomb carpets from north to south, the breakthrough, the flank attack, as stills into build/bocage_front/<dir>/; `views` picks some
[group('godot')]
bocage-front-shots dir="shots" views="deploy german_line front_line barrage advance wire counter assembly assembly_files east_top east_farm east_hamlet east_barn corridor_empty bombs_a bombs_1 bombs_2 bombs_3 bombs_4 bombs_5 bombs_top bombs_close corridor corridor_top flank flank_top": build
    #!/usr/bin/env bash
    set -euo pipefail
    shots=$(printf 'bocage_front_%s,' {{ views }})
    bash tools/trailer-shots.sh --stills --only="${shots%,}"
    mkdir -p build/bocage_front/{{ dir }}
    mv build/trailer/stills/bocage_front_*.png build/bocage_front/{{ dir }}/

# Water colors in pictures (prompt 091; needs a window): a bank on river_city, desert_lagoon, island_chain and winter_town by day, river_city by night and in rain, as stills into build/water-color/<prefix>/
[group('godot')]
water-shots prefix="after": build
    bash tools/trailer-shots.sh --stills --only=survey_water_river_city,survey_water_desert_lagoon,survey_water_island_chain,survey_water_winter_town,survey_water_night,survey_water_rain
    mkdir -p build/water-color/{{ prefix }} && mv build/trailer/stills/survey_water_*.png build/water-color/{{ prefix }}/

# Cloud shadows in pictures (prompt 087; needs a window): meadow, column, village, overcast, evening and a series every 2 s into build/cloud_shots/<prefix>_*; `just cloud-shots before --off` without them
[group('godot')]
cloud-shots prefix="after" *args: build
    bash tools/cloud-shots.sh {{ prefix }} {{ args }}

# Very large maps and many players (prompt 143): loading, memory (rasters, path grid, vision per player), longest path per size class and after blown bridges, vision with shared sight; e.g. `just scale-bench test_huge 12`
[group('performance')]
scale-bench map="test_huge" players="12" *args:
    cargo run -q --release -p cli -- scale-bench --map data/maps/{{ map }} --players {{ players }} {{ args }}

# Benchmark (prompt 018): moving units of two players with vision, time per tick
[group('pathfinding')]
vision-bench map="test_large" units="500" ticks="600":
    cargo run -q --release -p cli -- vision-bench --map data/maps/{{ map }} --units {{ units }} --ticks {{ ticks }}

# Overall benchmark (prompt 016): two Hard AIs play data/scenarios/bench_large.toml (504 units on test_large); time per tick of simulation, phases, AI and snapshot; e.g. `just bench --runs 3`
[group('performance')]
bench *args:
    cargo run -q --release -p cli -- bench {{ args }}

# Frame rate with the bench scenario (prompt 016): standing and fighting armies from three camera distances (opens a window; extra args e.g. --quality=low)
[group('performance')]
bench-view *args: build
    {{ GODOT }} --path godot --always-on-top res://scenes/main.tscn -- --scenario=bench_large.toml --ai=hard --perf-bench {{ args }}

# Frame rate with a firing battery of six leFH 18 in view, with and without the gun crew figures (prompt 193; needs a window)
[group('godot')]
bench-battery *args: build
    {{ GODOT }} --path godot --always-on-top res://scenes/main.tscn -- --scenario=gun_crews.toml --perf-bench --perf-battery {{ args }}

# Gun crews in pictures (prompt 193; needs a window): leFH 18 loading, firing, after two losses, pinned down, abandoned; Pak 40, Flak 38, ZiS-3, M-30, 57 mm M1, Bofors, close up and from game height, into build/gun-crew-shots/<prefix>/
[group('godot')]
gun-crew-shots prefix="after": build
    {{ GODOT }} --path godot --always-on-top --resolution 1600x900 res://scenes/main.tscn -- --scenario=gun_crews.toml --gun-crew-shots={{ justfile_directory() }}/build/gun-crew-shots/{{ prefix }}

# Buildings collapsing storey by storey in pictures (prompt 197; needs a window): town house, stone house, farmhouse of river_town close up and from game height, a frame every 0.25 s and a contact sheet per clip into build/collapse-shots/<prefix>/, then frame times with three collapsing at once per quality
[group('godot')]
collapse-shots prefix="after": build
    {{ GODOT }} --path godot --always-on-top --fixed-fps 40 --resolution 1280x720 res://scenes/main.tscn -- --map=river_town --collapse-shots={{ justfile_directory() }}/build/collapse-shots/{{ prefix }}

# Benchmark infantry in the simulation: 504 soldiers stand, march and fight (prompt 022)
[group('infantry')]
infantry-bench ticks="1200":
    cargo run -q --release -p cli -- infantry-bench --ticks {{ ticks }}

# Benchmark drawing 504 soldiers in Godot: frame time per camera distance (prompt 022)
[group('infantry')]
infantry-view-bench: build
    {{ GODOT }} --path godot --always-on-top res://scenes/main.tscn -- --scenario=infantry_bench.toml --infantry-bench

# Computer players against each other over many seeds (prompt 024), e.g. `just ai-tournament --a hard --b normal --factions su,su`; default: every difficulty against every lower one
[group('ai')]
ai-tournament *args="--matrix":
    cargo run -q --release -p cli -- ai-tournament {{ args }}

# Faction balance (prompt 045, docs/BALANCE.md): AI tournaments over faction pairings, maps and modes, e.g. `just balance --maps test_small,skirmish --modes base --games 10`
[group('ai')]
balance *args:
    cargo run -q --release -p cli -- balance {{ args }}

# One unit against another over distances and angles (prompt 045), e.g. `just duel --a de_pz4_h --b su_t34_76_1943`
[group('ai')]
duel *args:
    cargo run -q --release -p cli -- duel {{ args }}

# Build the bridge and start the game with the path debug view on (F4 costs, F5 paths)
[group('pathfinding')]
run-paths map="test_small": build
    {{ GODOT }} --path godot -- --map={{ map }} --path-debug

# --- Terrain rendering (prompt 011) --------------------------------------------------

# Regenerate the procedural ground textures in godot/assets/textures/terrain/ (then: just import)
[group('terrain')]
terrain-textures size="1024" preview="":
    cargo run -q --release -p cli -- gen-terrain-textures --size {{ size }} {{ if preview != "" { "--preview " + preview } else { "" } }}

# Measure frame rate and draw calls of the terrain at 1080p (opens a window; extra args e.g. --quality=low --biome=winter)
[group('terrain')]
terrain-bench map="test_large" *args: build
    {{ GODOT }} --path godot --always-on-top res://scenes/main.tscn -- --terrain-bench --map={{ map }} {{ args }}

# Record fixed terrain views (near, middle, overview, edge, LOD, crater) as PNG frames into a folder (extra args e.g. --biome=desert)
[group('terrain')]
terrain-shots dir map="test_large" *args: build
    {{ GODOT }} --path godot --always-on-top --fixed-fps 30 --write-movie "{{ dir }}/f.png" res://scenes/main.tscn -- --terrain-shots --map={{ map }} {{ args }}

# Record two camera rides and measure whether the ground texture sticks to the ground (prompt 071; opens a window; args: [dir] [--png] [--near] [--off=<parts>], prompt 068)
[group('terrain')]
ground-motion *args: build
    bash tools/ground-motion.sh {{ args }}

# Flicker from the zoom alone (prompt 090; needs a window, ffmpeg, numpy): the camera stands while the shadow distance runs through a 40-300 m zoom; with the steps and (`--off=shadowsteps`) gliding as before
[group('terrain')]
shadow-flicker *args: build
    bash tools/shadow-flicker.sh {{ args }}

# --- Map objects (prompt 013) ---------------------------------------------------------

# Measure frame rate, draw calls and instances over the densest wood and a village (opens a window); `just objects-bench rock_hills --rocks-bench`: over a rock ridge field (prompt 074)
[group('terrain')]
objects-bench map="test_large" *args: build
    {{ GODOT }} --path godot --always-on-top res://scenes/main.tscn -- --objects-bench --map={{ map }} {{ args }}

# Record fixed views of woods, village, meadow and hedgerow as PNG frames into a folder; `just objects-shots <dir> rock_hills --rocks`: the rock selection in three biomes (prompt 074)
[group('terrain')]
objects-shots dir map="test_large" *args: build
    {{ GODOT }} --path godot --always-on-top --fixed-fps 30 --write-movie "{{ dir }}/f.png" res://scenes/main.tscn -- --objects-shots --map={{ map }} {{ args }}

# Save the rock views of prompt 074 as PNGs into a folder: slabs, outcrops and ridge pieces at 15-350 m, a ridge on a steep slope, views like the reference pictures, in three biomes (opens a window); e.g. --daytime=evening, --biomes=desert
[group('terrain')]
rock-shots dir="build/rock-shots" map="rock_hills" *args: build
    {{ GODOT }} --path godot --always-on-top res://scenes/main.tscn -- --objects-bench --rocks --out="$(cd "{{ invocation_directory() }}" && mkdir -p "{{ dir }}" && cd "{{ dir }}" && pwd)" --map={{ map }} {{ args }}

# Save the roof views of prompt 075 as PNGs into a folder: the village at 15-350 m and like the reference picture, all roof coverings side by side, twenty equal houses, damaged and charred houses; forest by day, low sun and night, desert, winter (opens a window); e.g. --biomes=forest --daytimes=day --only=village-35
[group('terrain')]
roof-shots dir="build/roof-shots" map="test_large" *args: build
    {{ GODOT }} --path godot --always-on-top res://scenes/main.tscn -- --objects-bench --roofs --out="$(cd "{{ invocation_directory() }}" && mkdir -p "{{ dir }}" && cd "{{ dir }}" && pwd)" --map={{ map }} {{ args }}

# Save the roof snow views of prompt 080 as PNGs into a folder: the winter village at 15-350 m, two houses like the reference picture, every roof kind side by side, twenty equal houses, damaged and charred houses; by day, low sun, night and in falling snow, and by day with snow amounts 0.3-1.0 (opens a window); e.g. --amounts=0.6 --only=village-compare-near
[group('terrain')]
snow-shots dir="build/snow-shots" map="winter_village" *args: build
    {{ GODOT }} --path godot --always-on-top res://scenes/main.tscn -- --objects-bench --roofs --snow --out="$(cd "{{ invocation_directory() }}" && mkdir -p "{{ dir }}" && cd "{{ dir }}" && pwd)" --map={{ map }} {{ args }}

# Save the apartment block views of prompt 078 as PNGs into a folder: the quarter at 15-350 m and like the reference pictures, every block in all damage levels, a burnt block; desert by day, low sun and night, forest, winter (opens a window); e.g. --biomes=desert --only=compare-near
[group('terrain')]
block-shots dir="build/block-shots" map="city_blocks" *args: build
    {{ GODOT }} --path godot --always-on-top res://scenes/main.tscn -- --objects-bench --blocks --out="$(cd "{{ invocation_directory() }}" && mkdir -p "{{ dir }}" && cd "{{ dir }}" && pwd)" --map={{ map }} {{ args }}

# Play the apartment block fight of prompt 078 on city_blocks and save pictures into a folder: a squad occupies a block, two tanks shell it to a ruin, the other units cross the quarter (opens a window)
[group('terrain')]
block-fight dir="build/block-fight" map="city_blocks" *args: build
    {{ GODOT }} --path godot --always-on-top res://scenes/main.tscn -- --objects-bench --blocks-fight --out="$(cd "{{ invocation_directory() }}" && mkdir -p "{{ dir }}" && cd "{{ dir }}" && pwd)" --map={{ map }} {{ args }}

# The iron tower of prompt 135 on tower_test (opens a window): camera heights per zoom and tilt, then pictures at every zoom step (on its foot, behind it, beside it), both tilt limits and the overview into a folder
[group('terrain')]
tower-shots dir="build/tower-shots" *args: build
    {{ GODOT }} --path godot --always-on-top res://scenes/main.tscn -- --map=tower_test --tower-shots --out="$(cd "{{ invocation_directory() }}" && mkdir -p "{{ dir }}" && cd "{{ dir }}" && pwd)" {{ args }}

# Frame rate over the iron tower of prompt 135 at 35, 110 and 350 m and the overview (opens a window)
[group('performance')]
tower-bench *args: build
    {{ GODOT }} --path godot --always-on-top res://scenes/main.tscn -- --map=tower_test --tower-bench {{ args }}

# A battery shells the iron tower of prompt 135 until it falls; pictures of the shelling, the fall and the band into a folder (opens a window)
[group('terrain')]
tower-fight dir="build/tower-fight" *args: build
    {{ GODOT }} --path godot --always-on-top res://scenes/main.tscn -- --scenario=tower_fight.toml --tower-fight --out="$(cd "{{ invocation_directory() }}" && mkdir -p "{{ dir }}" && cd "{{ dir }}" && pwd)" {{ args }}

# A battery shells the power station chimney of prompt 137 on city_landmarks until it falls; pictures of the shelling, the fall and the band into a folder (opens a window)
[group('terrain')]
chimney-fight dir="build/chimney-fight" *args: build
    {{ GODOT }} --path godot --always-on-top res://scenes/main.tscn -- --scenario=chimney_fight.toml --tower-fight --tower-id=env_chimney_tall --out="$(cd "{{ invocation_directory() }}" && mkdir -p "{{ dir }}" && cd "{{ dir }}" && pwd)" {{ args }}

# --- Effects (prompt 019) ------------------------------------------------------------

# Show every effect in fixed views and save PNG screenshots into a folder (also desert, winter)
[group('godot')]
effects-shots dir: build
    {{ GODOT }} --path godot --always-on-top --fixed-fps 30 res://scenes/main.tscn -- "--effects-shots={{ dir }}"

# Supply points in pictures (prompt 107; needs a window): main view and minimap neutral, own, allied, enemy, contested, subtle
[group('godot')]
supply-shots dir="build/supply_points": build
    {{ GODOT }} --path godot --always-on-top --resolution 1600x900 res://scenes/main.tscn -- --mode=base "--supply-shots={{ justfile_directory() }}/{{ dir }}"

# Record base building (preview, construction site, production bar, bases) as PNG files into a folder (prompt 023)
[group('godot')]
base-shots dir: build
    {{ GODOT }} --path godot --always-on-top res://scenes/main.tscn -- --mode=base --ai=normal "--base-shots={{ dir }}"

# Own-unit markers in pictures (prompts 164, 167; needs a window): off, faint markers, pointer on a soldier, pointer on a vehicle, squad selected, show-all key; e.g. `just unit-marker-shots build/unit-visibility --prefix=night --daytime=night`
[group('godot')]
unit-marker-shots dir="build/unit-visibility" *args: build
    {{ GODOT }} --path godot --always-on-top res://scenes/main.tscn -- "--unit-marker-shots={{ justfile_directory() }}/{{ dir }}" {{ args }}

# Route lines in pictures and their drawing time (prompt 166; needs a window): twelve vehicles with one order, a waypoint chain, a patrol and an attack-move, each with route_lines always / brief strong / brief faint / targets
[group('godot')]
route-shots dir="build/route-lines" *args: build
    {{ GODOT }} --path godot --always-on-top res://scenes/main.tscn -- "--route-shots={{ justfile_directory() }}/{{ dir }}" {{ args }}

# Hidden own units as silhouettes in pictures (prompt 165; needs a window): squad behind a house, squad in trees, vehicle behind a tree, setting off and on; e.g. `just hidden-unit-shots build/occluded-units --prefix=night --daytime=night`
[group('godot')]
hidden-unit-shots dir="build/occluded-units" *args: build
    {{ GODOT }} --path godot --always-on-top res://scenes/main.tscn -- "--hidden-unit-shots={{ justfile_directory() }}/{{ dir }}" {{ args }}

# Camera check under walls and in gorges (prompt 149; needs a window): own units walk to the spots, each is seen and picked from every zoom step and quarter turn with the hidden-unit silhouettes on; e.g. `just camera-check-shots build/height_steps/camera --map=height_steps --spots=-250,22;-478,78`
[group('godot')]
camera-check-shots dir="build/camera-check" *args: build
    {{ GODOT }} --path godot --always-on-top res://scenes/main.tscn -- "--camera-check-shots={{ justfile_directory() }}/{{ dir }}" {{ args }}

# Target preview and range circles in pictures (prompt 099; needs a window): line, wedge, column, circles; e.g. `just order-preview-shots build/order-preview --prefix=snow --biome=winter`
[group('godot')]
order-preview-shots dir="build/order-preview" *args: build
    {{ GODOT }} --path godot --always-on-top res://scenes/main.tscn -- "--order-preview-shots={{ justfile_directory() }}/{{ dir }}" {{ args }}

# Alarms out of view in a picture (prompt 101; needs a window): edge arrows for fire and a loss off the screen
[group('godot')]
alert-shots dir="build/alerts" *args: build
    {{ GODOT }} --path godot --always-on-top res://scenes/main.tscn -- "--alert-shots={{ justfile_directory() }}/{{ dir }}" {{ args }}

# Order feedback in pictures (prompt 175; needs a window): order into deep water, info field in combat, penetration light
[group('godot')]
feedback-shots dir="build/feedback" *args: build
    {{ GODOT }} --path godot --always-on-top res://scenes/main.tscn -- "--feedback-shots={{ justfile_directory() }}/{{ dir }}" {{ args }}

# Ground tooltip in pictures (prompt 100; needs a window): road, woods, house, water, meadow, field, mud of the map; e.g. `just ground-tooltip-shots build/ground-tooltip --map=farms`
[group('godot')]
ground-tooltip-shots dir="build/ground-tooltip" *args: build
    {{ GODOT }} --path godot --always-on-top res://scenes/main.tscn -- "--ground-tooltip-shots={{ justfile_directory() }}/{{ dir }}" {{ args }}

# Overview, HUD off and photo mode in pictures (prompt 103; needs a window); e.g. `just view-shots build/view --map=river_town`
[group('godot')]
view-shots dir="build/view" *args: build
    {{ GODOT }} --path godot --always-on-top res://scenes/main.tscn -- "--view-shots={{ justfile_directory() }}/{{ dir }}" {{ args }}

# Depth of field by view angle in pictures (prompt 183; needs a window): two own vehicles, subtle and miniature at the zoom's angle, 25 and 8 degrees; e.g. `just dof-shots build/dof --map=town_small`
[group('godot')]
dof-shots dir="build/dof" *args: build
    {{ GODOT }} --path godot --always-on-top res://scenes/main.tscn -- "--dof-shots={{ justfile_directory() }}/{{ dir }}" {{ args }}

# Record a trench strongpoint (prompt 052) as PNG files into a folder: overview, firing bay, dugouts, ring and wire (needs a window)
[group('godot')]
position-shots dir="build/positions": build
    {{ GODOT }} --path godot --always-on-top res://scenes/main.tscn -- "--position-shots={{ dir }}"

# A tank, a halftrack, a truck and a towed gun destroyed one after the other (kill sequences, ricochet tracer) as frames, stills and `<prefix>_kills.mp4` (prompt 105, needs a window and ffmpeg)
[group('godot')]
kill-shots prefix="after" dir="build/kill-stages": build
    {{ GODOT }} --path godot --always-on-top --fixed-fps 30 res://scenes/main.tscn -- --scenario=kills.toml "--kill-shots={{ justfile_directory() }}/{{ dir }}" --kill-prefix={{ prefix }}
    bash -c 'cd "{{ justfile_directory() }}/{{ dir }}" && rm -rf .seq && mkdir .seq && n=0 && for d in {{ prefix }}_[0-9]_*/; do for f in "$d"frame_*.png; do cp "$f" .seq/$(printf "%05d" $n).png; n=$((n+1)); done; done && ffmpeg -y -loglevel error -framerate 15 -i .seq/%05d.png -c:v libx264 -pix_fmt yuv420p -crf 23 {{ prefix }}_kills.mp4 && rm -rf .seq {{ prefix }}_[0-9]_*/ && echo "kill-shots: {{ dir }}/{{ prefix }}_kills.mp4"'

# A Tiger pushes over the young oaks of the orchard of test_small (prompt 106): build/trailer/survey_orchard.mp4 and stills in build/trailer/stills/ (needs a window and ffmpeg)
[group('godot')]
orchard-clip: build
    bash tools/trailer-shots.sh --only=survey_orchard
    ffmpeg -y -loglevel error -i build/trailer/survey_orchard.avi -c:v libx264 -pix_fmt yuv420p -crf 23 -c:a aac build/trailer/survey_orchard.mp4
    rm build/trailer/survey_orchard.avi
    bash tools/trailer-shots.sh --stills --only=survey_orchard

# Tank and truck drive figure eights over grass, sand, mud, snow and through a ford, dry and in the rain, as PNG files (prompt 104, needs a window)
[group('godot')]
track-shots dir="build/tracks": build
    {{ GODOT }} --path godot --always-on-top res://scenes/main.tscn -- --scenario=tracks.toml "--track-shots={{ justfile_directory() }}/{{ dir }}"
    {{ GODOT }} --path godot --always-on-top res://scenes/main.tscn -- --scenario=tracks.toml --weather=rain "--track-shots={{ justfile_directory() }}/{{ dir }}"
    {{ GODOT }} --path godot --always-on-top res://scenes/main.tscn -- --scenario=tracks_mud.toml "--track-shots={{ justfile_directory() }}/{{ dir }}"
    {{ GODOT }} --path godot --always-on-top res://scenes/main.tscn -- --scenario=tracks_mud.toml --weather=rain "--track-shots={{ justfile_directory() }}/{{ dir }}"
    {{ GODOT }} --path godot --always-on-top res://scenes/main.tscn -- --scenario=tracks_winter.toml "--track-shots={{ justfile_directory() }}/{{ dir }}"
    {{ GODOT }} --path godot --always-on-top res://scenes/main.tscn -- --scenario=tracks_fields.toml "--track-shots={{ justfile_directory() }}/{{ dir }}"

# Record big blasts, a tank's ammunition explosion and a heavy rocket strike by day and night as PNG files (prompt 054, needs a window)
[group('godot')]
blast-shots dir="build/explosions": build
    {{ GODOT }} --path godot --always-on-top --fixed-fps 30 res://scenes/main.tscn -- "--blast-shots={{ justfile_directory() }}/{{ dir }}"

# Big blasts throw soldiers (prompt 194): a Sturmtiger rocket and a dump-sized blast next to rifle squads as PNG files, with frame times and ragdoll counts (needs a window)
[group('godot')]
throw-shots dir="build/throws": build
    {{ GODOT }} --path godot --always-on-top --fixed-fps 30 res://scenes/main.tscn -- --scenario=blast_throws.toml --throw-series "--blast-shots={{ justfile_directory() }}/{{ dir }}"

# Every explosion kind as a picture series, stacked under the reference video's series if .temp/rts-explosionen.mp4 is there (prompt 072, needs a window, ffmpeg and numpy)
[group('godot')]
explosion-series dir="build/explosion-ref/now": build
    bash tools/explosion-series.sh {{ dir }}

# A rocket salvo as a picture series after the reference (winter, dusk), then side view, target, day, night, biomes and factions (prompt 076, needs a window); `--only=<run>,<run>` records some
[group('godot')]
salvo-shots dir="build/salvo" *args: build
    {{ GODOT }} --path godot --always-on-top --fixed-fps 30 res://scenes/main.tscn -- --salvo-series "--blast-shots={{ justfile_directory() }}/{{ dir }}" {{ args }}

# Every gun class firing as a picture series around the muzzle (calibers, howitzer, distances, daytimes, biomes), beside the reference picture if .temp/blitz-aus-rohr.png is there (prompt 077, needs a window, ffmpeg and numpy); `--only=<run>,<run>` records some
[group('godot')]
muzzle-shots dir="build/muzzle/now" *args: build
    bash tools/muzzle-series.sh {{ dir }} {{ args }}

# Play a real heavy rocket strike on the base skirmish and record it as PNG files; fails if it does not show (prompt 054, needs a window)
[group('godot')]
strike-shots dir="build/explosions": build
    {{ GODOT }} --path godot --always-on-top res://scenes/main.tscn -- --mode=base --strike-live "--blast-shots={{ justfile_directory() }}/{{ dir }}"

# Record the trailer shots of scenes/tools/trailer_shots.gd as build/trailer/<shot>.avi (1920 x 1080, 60 fps, with sound; prompt 070); `--only=<shot>,<shot>` records some, `--stills` saves still pictures to build/trailer/stills/ instead (needs a window, bash and ffmpeg)
[group('godot')]
trailer-shots *args: build
    bash tools/trailer-shots.sh {{ args }}

# Cut the recorded shots `<prefix>_*` into build/trailer/<prefix>_final.mp4 in the order of the shot table: hard cuts, sound faded over 3 frames at the cuts, -14 LUFS, H.264 and AAC (prompt 082; needs ffmpeg), e.g. `just trailer-cut ambush`
[group('godot')]
trailer-cut prefix *out:
    bash tools/trailer-cut.sh {{ prefix }} {{ out }}

# Scout a trailer scene headless (prompt 082): who fires, hits and is destroyed when; with seeds one line per seed, e.g. `just trailer-scout ambush_end 100 1 2 3`
[group('godot')]
trailer-scout shot seconds *seeds: build
    bash tools/trailer-scout.sh {{ shot }} {{ seconds }} {{ seeds }}

# Measure the frame rate with 50 explosions at once, two rocket salvos and 40 cannon shots a second in every graphics quality (opens a window); `--salvos` only the salvos, `--muzzles` only the cannon shots
[group('godot')]
effects-bench *args: build
    {{ GODOT }} --path godot --always-on-top res://scenes/main.tscn -- --effects-bench {{ args }}

# Measure the frame rate while 100 simulation craters fall within 2 s (prompt 021; 1920 x 1080, V-Sync off)
[group('effects')]
crater-view-bench map="test_small": build
    {{ GODOT }} --path godot --always-on-top res://scenes/main.tscn -- --effects-craters --map={{ map }}

# --- Sound (prompt 029) --------------------------------------------------------------

# Synthesize the sounds into godot/assets/audio/ (all classes, or the given ones; needs python3 with numpy; then: just import)
[group('sound')]
audio *classes:
    python3 tools/audio/synth.py {{ classes }}

# Prepare only the sounds of the private repository ../mud-and-steel-sfx (voice lines, recordings, music, ambience) as godot/assets/audio/**/priv_* (needs numpy, ffmpeg and lame; then: just import); release builds need it (docs/RELEASE.md)
[group('sound')]
audio-private:
    python3 tools/audio/synth.py --private
    python3 tools/audio/music.py --private

# Compose the music and ambience into godot/assets/audio/music/ and ambience/ (all, or names starting with the given ones; needs numpy and lame; then: just import)
[group('sound')]
music *names:
    python3 tools/audio/music.py {{ names }}

# Generate sound effects with ElevenLabs from tools/audio/sfx_prompts.toml into docs/.sfx/generated/ (dry run with the cost; `--yes` calls the API, needs ELEVENLABS_API_KEY; docs/AUDIO_LIBRARY.md)
[group('sound')]
sfx-generate *args:
    python3 tools/audio/elevenlabs_sfx.py {{ args }}

# Play every sound class once, then click to replay (`just sound-gallery --sound-gallery-once` quits after the round)
[group('sound')]
sound-gallery *args: build
    {{ GODOT }} --path godot -- --sound-gallery {{ args }}

# Serve the sound page (web/sounds/): every audio file playable, with when the game plays it; opens http://localhost:8138/web/sounds/ (`--port N`, `--no-open`; `--index`: only write the page's list web/sounds/index.json, after adding sounds; `--check`: every sound folder has a remark in web/sounds/usage.toml)
[group('sound')]
sounds-web *args:
    python3 -I tools/sounds_web.py {{ args }}

# --- LAN multiplayer (prompt 025) ----------------------------------------------------

# Build the bridge and open the LAN lobby (host, search, join, start); args e.g. --map=test_large
[group('lan')]
lan *args: build
    {{ GODOT }} --path godot res://scenes/lan/lan_lobby.tscn -- {{ args }}

# Two headless Godot instances play a LAN match over localhost (needs bash, on Windows Git Bash)
[group('lan')]
lan-selftest: build
    bash tools/lan-selftest.sh

# Build the bridge and open the online lobby over Steam (Steam must run and be logged in; docs/ONLINE.md)
[group('online')]
online *args: build
    {{ GODOT }} --path godot res://scenes/online/steam_lobby.tscn -- {{ args }}

# Automatic online match over Steam with the game: `host` on one account, `join` (first listed lobby, or `join --steam-join=<code>`) on another
[group('online')]
online-selftest role="host" *args: build
    {{ GODOT }} --path godot res://scenes/online/steam_lobby.tscn -- --steam-self-test --steam-{{ role }} {{ args }}

# Host a headless online game of the demo over Steam (CLI peer; prints the lobby code)
[group('online')]
steam-host ticks="600":
    cargo run -q -p cli --features steam -- steam-host --ticks {{ ticks }}

# Join a headless online game over Steam: by lobby code, or the first one listed
[group('online')]
steam-join code="" ticks="600":
    cargo run -q -p cli --features steam -- steam-join --ticks {{ ticks }} {{ if code != "" { "--code " + code } else { "" } }}

# Host a headless LAN game of the demo (CLI peer, e.g. against `just lan-join` on another machine)
[group('lan')]
lan-host ticks="600":
    cargo run -q -p cli -- lan-host --ticks {{ ticks }}

# Join a headless LAN game: the first one found, or the given address (ip or ip:port)
[group('lan')]
lan-join address="" ticks="600":
    cargo run -q -p cli -- lan-join --ticks {{ ticks }} {{ if address != "" { "--address " + address } else { "" } }}

# --- Release (prompt 044, docs/RELEASE.md) ----------------------------------------------

# Build the GDExtension in the release profile and stage it with steam_api and the third-party licenses in target/export/
[group('release')]
release-lib:
    bash tools/release/build-lib.sh

# Export the game: macos, windows or linux into build/export/ and an archive in build/release/ (needs Godot's export templates); `pack` only the .pck (no templates)
[group('release')]
export system="pack":
    bash tools/release/export.sh {{ system }}

# Headless menu self-test of the exported game; `pack` runs the exported .pck with the editor binary and the debug bridge
[group('release')]
export-selftest system="pack": build
    bash tools/release/smoke-test.sh {{ system }}

# Write the SteamPipe scripts into build/steam/ (dry run); `just steam-upload --upload` uploads with steamcmd (manual only)
[group('release')]
steam-upload *args:
    bash tools/steam/upload.sh {{ args }}
