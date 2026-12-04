extends Node
## Scripted recordings for the trailer (prompt 070), started by `main.gd`
## with `-- --trailer=<shot>`; `just trailer-shots` records every shot.
##
## A shot plays a scene of `data/trailer/<scene>.toml` (a mission script,
## docs/MISSIONS.md, which is no mission of the menu) on its map with a fixed
## seed, runs the simulation ahead to the shot's start without anybody
## watching, then moves the camera along the shot's keys for its length and
## quits. Everything that happens comes from the script's `order` and `fire`
## actions, i.e. normal commands; the simulation is not touched. Several
## shots can show the same scene (same script and seed) from other angles.
##
##     --trailer=<shot>          play the shot (with `--write-movie` and
##                               `--fixed-fps 60`: record it; the line
##                               "trailer: record …" names the first frame)
##     --trailer-stills=<dir>    save the shot's `stills` as PNG files instead
##     --trailer-scout[=<s>]     no camera: run the scene for <s> game seconds
##                               (default: to the shot's end) at high speed and
##                               print who is destroyed when and where
##     --trailer-seed=<n>        scouting: another seed than the shot's
##     --trailer-off=<a,b,..>    analysis only (prompt 068): turn parts of the
##                               picture off, see `OFF_PARTS`
##
## The camera does more than in the game (lower, closer, flat angles, chase
## rides); the camera rig stands still meanwhile and only receives focus and
## distance, which haze and sound follow. A shot with `game_camera` shows
## what a player can see instead (prompt 082): the rig places the camera.
## Presentation only.

const FPS := 60
const SIZE := Vector2i(1920, 1080)
## Default 9:16 portrait resolution for vertical Shorts (prompt 238).
const PORTRAIT_SIZE := Vector2i(1080, 1920)
## Folder of the scene scripts below `data/`.
const SCENE_DIR := "trailer"
## Game speed of the run-up (the bridge runs at most 5 ticks per frame).
const RUN_UP_SPEED := 15.0
## The last seconds before the shot run at normal speed, so smoke, dust and
## sound loops are in place when the first frame is written. Effects live in
## real time: what starts during the fast run-up is seen too long (a rocket
## trail of 9 s stands for 135 game seconds). A shot after long-lived effects
## sets `pre_roll_s` to more than their life.
const PRE_ROLL_S := 2.0
## The camera stays this far above the ground below it, in meters.
const CLEARANCE := 0.45
const TICK_HZ := 20
## Bus volumes of a recording in dB (-80: muted).
const BUS_DB: Dictionary[String, float] = {
	"Master": -14.0, "Effects": 0.0, "Ambience": -2.0, "UI": -2.0, "Music": -80.0,
}

## The shots. Per shot:
##   map, scene (file in data/trailer, default: the shot's name), or
##   battle ("<map>/<name>" of data/battles/, prompt: battle showcase), seed,
##   start_s (game seconds before the first frame), seconds (length),
##   pre_roll_s (seconds before `start_s` played at normal speed, default 2),
##   hud (default false: no HUD, no fog of war, no relation tint),
##   dof (depth of field "off", "subtle", "miniature"; default: the setting),
##   perspective (the camera's optics, `rts_camera.gd` `PERSPECTIVES`:
##     "classic" or "wide"; default "classic" whatever the setting is, so
##     the shots stay the same. A `game_camera` shot gets the whole view of
##     that perspective (its `dist` is in that perspective's meters: 0.6
##     times the classic one shows units as large); a free camera its
##     shadow cascades and haze factor; prompt 217),
##   weather, daytime (default: the map's), stills (seconds into the shot),
##   quality (graphics quality, default "high"), elevation (game_camera
##     only: degrees above the horizon, or "min" for the flattest the
##     camera allows; default: the zoom's own; prompt 246),
##   select ([owner, catalog id prefix]: units the player has selected),
##   smoke_barrage ([owner, catalog id prefix, Vector2 at, radius m, salvos,
##     game s]: those units fire smoke shells there from that time on, a
##     normal `Barrage` command; mission scripts have no smoke barrage;
##     prompt 200),
##   camera: keys in time order, interpolated (Catmull-Rom):
##     t      seconds into the shot
##     at     Vector2 map position (x east, y south) the camera looks at, or
##     unit   [owner, catalog id prefix, index]: that unit (index -1: the
##            centre of all living ones), sorted by unit id
##     lift   meters above the ground the camera looks at (default 1)
##     dist   meters between camera and that point
##     yaw    degrees, 0 looks north, 90 looks west (as the game's camera)
##     heading  true: `yaw` is relative to the unit's driving direction
##     pitch  degrees above the horizon
##     fov    field of view in degrees (default: the game's 30)
##     shadow zoom distance the shadow range is set for (game_camera only,
##            default: `haze`; prompt 090)
##     haze   distance the haze and the sound are set for (default: `dist`
##            for steep views, farther for flat ones)
##   game_camera (default false): the camera of the game. The keys give only
##     what a player controls, `at` or `unit` (the focus on the ground),
##     `dist` and `yaw`; the camera rig places the camera as in a match: pitch
##     from the zoom level (45 to 65 degrees), distance within its limits,
##     field of view, clearance over ground and roofs, planes, shadow range.
##     Shots whose keys carry `pitch`, `lift`, `fov` or `haze` (the measuring
##     pans of prompts 068 to 080) keep the free placement with the game's
##     shadow range.
##   A free camera's shadows reach the ground at the upper screen edge of
##   its `pitch` and `fov` (up to the 500 m limit; prompt 217: a wide, flat
##   view looks 4 distances deep), and its depth of field is set for `dist`
##   and `pitch`, not for `haze`.
## Parts `--trailer-off=` can turn off (prompt 068, analysis of flicker, never
## a game setting): meadow tufts, procedural meadow of the ground shader,
## sun shadows, wind of the tufts, depth of field, SSAO, MSAA; "fxaa" and
## "taa" turn that antialiasing on instead; "snowfall" (prompt 080) hides
## the falling snow of a winter map; "clouds" (prompt 087) the cloud
## shadows (they are on otherwise and lie the same for the same scene and
## seed: they follow the game time); "scatter" and "relief" (prompt 191) the
## ground scatter and the meadow relief of the ground shader.
const OFF_PARTS: Array[String] = ["tufts", "scatter", "relief", "ground", "shadows", "wind", "dof", "ssao", "msaa", "fxaa", "taa", "snowfall", "clouds", "shadowsteps", "lodsteps"]
const MeadowTufts := preload("res://scenes/world/meadow_tufts.gd")
const TallGrass := preload("res://scenes/world/tall_grass.gd")
const Settings := preload("res://scenes/menu/settings.gd")

## Game seconds into the `shells` scene at which the shell shots start:
## mortars, howitzers and tanks are all firing then (prompt 199).
const SHELLS_START_S := 6.5
## Multi-garrison orders for `factory_city_assault`: [owner, prefix, idx, building_pos, time_s].
const FC_ASSAULT_GARRISONS: Array = [
	# Soviet squads occupying City Hall, central brick block, quay warehouse & North Works halls
	[1, "su_inf_rifle_squad", 0, Vector2(-28.8, -49.9), 0.5],
	[1, "su_inf_mg_team", 0, Vector2(-28.8, -49.9), 0.5],
	[1, "su_inf_rifle_squad", 1, Vector2(-85.8, -98.6), 0.5],
	[1, "su_inf_mg_team", 1, Vector2(-85.8, -98.6), 0.5],
	[1, "su_inf_rifle_squad", 2, Vector2(-129.3, -305.9), 0.5],
	[1, "su_inf_rifle_squad", 3, Vector2(-25.6, -261.1), 0.5],
	[1, "su_inf_rifle_squad", 4, Vector2(24.3, -233.6), 0.5],
	[1, "su_inf_rifle_squad", 5, Vector2(76.8, -206.1), 0.5],
	# German squads occupying NW brick blocks & Station Vault
	[0, "de_inf_rifle_squad", 0, Vector2(-263.7, -350.7), 0.8],
	[0, "de_inf_mg42_team", 0, Vector2(-263.7, -350.7), 0.8],
	[0, "de_inf_rifle_squad", 1, Vector2(-297.6, -318.7), 0.8],
	[0, "de_inf_rifle_squad", 2, Vector2(-331.5, -286.7), 0.8],
	[0, "de_inf_rifle_squad", 3, Vector2(-367.4, -78.1), 1.0],
	# German assault squads occupying central brick block & City Hall after breaching
	[0, "de_inf_rifle_squad", 4, Vector2(-85.8, -98.6), 24.0],
	[0, "de_inf_rifle_squad", 5, Vector2(-28.8, -49.9), 28.0],
]
## Multi-garrison orders for `factory_city_bridges`: [owner, prefix, idx, building_pos, time_s].
const FC_BRIDGES_GARRISONS: Array = [
	# Soviet rifle + DP-28 MG nests inside Quay Warehouse & North Works Hall overlooking north & central bridges
	[1, "su_inf_rifle_squad", 0, Vector2(-129.3, -305.9), 0.3],
	[1, "su_inf_mg_team", 0, Vector2(-129.3, -305.9), 0.3],
	[1, "su_inf_rifle_squad", 1, Vector2(-25.6, -261.1), 0.3],
	[1, "su_inf_mg_team", 1, Vector2(-25.6, -261.1), 0.3],
	# German MG42 overwatch teams in west-bank brick block & north warehouse
	[0, "de_inf_mg42_team", 0, Vector2(-85.8, -98.6), 0.3],
	[0, "de_inf_mg42_team", 1, Vector2(-231.7, -453.1), 0.3],
]
## Targeted smoke barrages for `factory_city_bridges`: [owner, prefix, idx, target_pos, radius_m, salvos, time_s].
const FC_BRIDGES_SMOKE: Array = [
	# 81 mm mortar #0 smokes B2 North Steel Arch eastern exit right before the crossing
	[0, "de_inf_mortar_medium", 0, Vector2(-168.0, -242.0), 18, 3, 2.5],
	# 81 mm mortar #1 smokes B3 Central Stone Bridge eastern exit
	[0, "de_inf_mortar_medium", 1, Vector2(-34.0, -162.0), 18, 3, 2.5],
]
const SHOTS: Dictionary[String, Dictionary] = {
	# --- Scene "column" on farms: march and first contact ---------------------
	"column_pass": {
		"map": "farms", "scene": "column", "seed": 7, "daytime": "morning", "start_s": 6.0, "seconds": 8.0,
		"stills": [1.0, 4.0, 6.0],
		"camera": [
			{"t": 0.0, "at": Vector2(5, 262), "dist": 24.0, "yaw": 196.0, "pitch": 3.0, "lift": 1.2},
			{"t": 8.0, "at": Vector2(3, 258), "dist": 22.0, "yaw": 204.0, "pitch": 3.5, "lift": 1.2},
		],
	},
	"column_high": {
		"map": "farms", "scene": "column", "seed": 7, "daytime": "morning", "start_s": 18.0, "seconds": 6.0,
		"stills": [1.0, 4.0],
		"camera": [
			{"t": 0.0, "unit": [0, "de_sdkfz251_1", -1], "dist": 120.0, "yaw": 150.0, "pitch": 48.0},
			{"t": 6.0, "unit": [0, "de_sdkfz251_1", -1], "dist": 95.0, "yaw": 172.0, "pitch": 42.0},
		],
	},
	"column_chase": {
		"map": "farms", "scene": "column", "seed": 7, "daytime": "morning", "start_s": 7.0, "seconds": 7.0,
		"stills": [1.0, 3.5, 6.0],
		"camera": [
			{"t": 0.0, "unit": [0, "de_pz4_h", 3], "heading": true, "dist": 13.0, "yaw": 150.0, "pitch": 6.0, "lift": 1.5},
			{"t": 7.0, "unit": [0, "de_pz4_h", 3], "heading": true, "dist": 10.0, "yaw": 112.0, "pitch": 5.0, "lift": 1.5},
		],
	},
	"contact_line": {
		"map": "farms", "scene": "column", "seed": 7, "daytime": "morning", "start_s": 36.5, "seconds": 8.0,
		"stills": [1.0, 1.9, 3.4, 5.9, 7.0],
		"camera": [
			{"t": 0.0, "at": Vector2(-2, 100), "dist": 30.0, "yaw": -18.0, "pitch": 6.0, "lift": 1.5},
			{"t": 8.0, "at": Vector2(-2, 98), "dist": 24.0, "yaw": -30.0, "pitch": 5.0, "lift": 1.5},
		],
	},
	"contact_t34": {
		"map": "farms", "scene": "column", "seed": 7, "daytime": "morning", "start_s": 36.2, "seconds": 6.0,
		"stills": [1.0, 2.2, 3.7, 5.0],
		"camera": [
			{"t": 0.0, "at": Vector2(-22, -9), "dist": 34.0, "yaw": 196.0, "pitch": 9.0, "lift": 1.5},
			{"t": 6.0, "at": Vector2(-22, -9), "dist": 24.0, "yaw": 226.0, "pitch": 7.0, "lift": 1.5},
		],
	},
	# --- Scene "bridge" on river_land: the main battle ------------------------
	"bridge_player": {
		"map": "river_land", "scene": "bridge", "seed": 7, "weather": "clear", "daytime": "day",
		"start_s": 15.0, "seconds": 8.0, "hud": true, "select": [0, "de_pz4_h"], "stills": [1.0, 4.3, 6.5],
		"camera": [
			{"t": 0.0, "at": Vector2(-12, 2), "dist": 205.0, "yaw": 0.0, "pitch": 56.0, "lift": 0.0},
			{"t": 8.0, "at": Vector2(-4, 2), "dist": 190.0, "yaw": 0.0, "pitch": 55.0, "lift": 0.0},
		],
	},
	"bridge_pak": {
		"map": "river_land", "scene": "bridge", "seed": 7, "weather": "clear", "daytime": "day",
		"start_s": 9.5, "seconds": 5.0, "stills": [1.0, 3.0, 3.3, 4.5],
		"camera": [
			{"t": 0.0, "unit": [0, "de_pak40", 1], "dist": 12.0, "yaw": 42.0, "pitch": 9.0, "lift": 1.0},
			{"t": 5.0, "unit": [0, "de_pak40", 1], "dist": 9.5, "yaw": 62.0, "pitch": 7.0, "lift": 1.0},
		],
	},
	"bridge_low": {
		"map": "river_land", "scene": "bridge", "seed": 7, "weather": "clear", "daytime": "day",
		"start_s": 15.5, "seconds": 7.0, "stills": [1.0, 3.6, 4.2, 6.0],
		"camera": [
			{"t": 0.0, "at": Vector2(-62, 2), "dist": 38.0, "yaw": -98.0, "pitch": 6.0, "lift": 1.5},
			{"t": 7.0, "at": Vector2(-58, 2), "dist": 30.0, "yaw": -82.0, "pitch": 5.0, "lift": 1.5},
		],
	},
	"bridge_east": {
		"map": "river_land", "scene": "bridge", "seed": 7, "weather": "clear", "daytime": "day",
		"start_s": 27.0, "seconds": 7.0, "stills": [1.0, 3.5, 6.0],
		"camera": [
			{"t": 0.0, "at": Vector2(80, 4), "dist": 34.0, "yaw": -98.0, "pitch": 8.0, "lift": 1.5},
			{"t": 7.0, "at": Vector2(80, 4), "dist": 28.0, "yaw": -114.0, "pitch": 6.0, "lift": 1.5},
		],
	},
	"bridge_top": {
		"map": "river_land", "scene": "bridge", "seed": 7, "weather": "clear", "daytime": "day",
		"start_s": 14.0, "seconds": 7.0, "stills": [1.0, 5.2, 6.5],
		"camera": [
			{"t": 0.0, "at": Vector2(-5, 2), "dist": 215.0, "yaw": 0.0, "pitch": 74.0, "lift": 0.0},
			{"t": 7.0, "at": Vector2(-5, 2), "dist": 195.0, "yaw": 12.0, "pitch": 70.0, "lift": 0.0},
		],
	},
	"bridge_after": {
		"map": "river_land", "scene": "bridge", "seed": 7, "weather": "clear", "daytime": "day",
		"start_s": 46.0, "seconds": 15.0, "stills": [2.0, 8.0, 13.0],
		"camera": [
			{"t": 0.0, "at": Vector2(0, 2), "dist": 250.0, "yaw": 18.0, "pitch": 60.0, "lift": 0.0},
			{"t": 15.0, "at": Vector2(-8, 2), "dist": 205.0, "yaw": 48.0, "pitch": 56.0, "lift": 0.0},
		],
	},
	# --- Variety: desert, winter, town ----------------------------------------
	"desert_road": {
		"map": "desert_village", "scene": "desert", "seed": 7, "start_s": 6.0, "seconds": 6.0,
		"stills": [1.0, 3.0, 5.0],
		"camera": [
			{"t": 0.0, "unit": [0, "us_m4a3_75", 0], "dist": 30.0, "yaw": 205.0, "pitch": 5.0, "lift": 1.5},
			{"t": 6.0, "unit": [0, "us_m4a3_75", 0], "dist": 20.0, "yaw": 230.0, "pitch": 6.0, "lift": 1.5},
		],
	},
	"desert_square": {
		"map": "desert_village", "scene": "desert", "seed": 7, "start_s": 47.0, "seconds": 7.0,
		"stills": [1.2, 4.6, 6.0],
		"camera": [
			{"t": 0.0, "at": Vector2(8, 26), "dist": 38.0, "yaw": 140.0, "pitch": 13.0, "lift": 1.5},
			{"t": 7.0, "at": Vector2(8, 26), "dist": 30.0, "yaw": 185.0, "pitch": 10.0, "lift": 1.5},
		],
	},
	# Prompt 106: a Tiger pushes over the young oaks of the orchard of
	# `test_small` (`just orchard-clip`; planning shot, not in the trailer).
	"survey_orchard": {
		"map": "test_small", "scene": "orchard", "seed": 7, "start_s": 3.0, "seconds": 16.0,
		"stills": [3.0, 6.0, 9.0, 12.0], "game_camera": true,
		"camera": [
			{"t": 0.0, "unit": [0, "de_tiger1_e", 0], "dist": 55.0, "yaw": 200.0},
			{"t": 8.0, "unit": [0, "de_tiger1_e", 0], "dist": 45.0, "yaw": 225.0},
			{"t": 16.0, "unit": [0, "de_tiger1_e", 0], "dist": 55.0, "yaw": 250.0},
		],
	},
	"winter_is2": {
		"map": "winter_village", "scene": "winter", "seed": 7, "start_s": 5.0, "seconds": 7.0,
		"stills": [1.0, 3.4, 6.0],
		"camera": [
			{"t": 0.0, "unit": [0, "su_is2", 0], "heading": true, "dist": 17.0, "yaw": 65.0, "pitch": 6.0, "lift": 1.6},
			{"t": 7.0, "unit": [0, "su_is2", 0], "heading": true, "dist": 13.0, "yaw": 110.0, "pitch": 5.0, "lift": 1.6},
		],
	},
	"winter_village": {
		"map": "winter_village", "scene": "winter", "seed": 7, "start_s": 6.5, "seconds": 6.0,
		"stills": [1.0, 1.9, 3.4, 5.0],
		"camera": [
			{"t": 0.0, "at": Vector2(40, 72), "dist": 36.0, "yaw": 150.0, "pitch": 10.0, "lift": 1.5},
			{"t": 6.0, "at": Vector2(40, 72), "dist": 28.0, "yaw": 175.0, "pitch": 8.0, "lift": 1.5},
		],
	},
	"winter_infantry": {
		"map": "winter_village", "scene": "winter", "seed": 7, "start_s": 1.0, "seconds": 6.0,
		"stills": [1.0, 3.0, 5.0],
		"camera": [
			{"t": 0.0, "unit": [0, "su_inf_rifle_squad", -1], "dist": 20.0, "yaw": 205.0, "pitch": 8.0, "lift": 1.0},
			{"t": 6.0, "unit": [0, "su_inf_rifle_squad", -1], "dist": 15.0, "yaw": 225.0, "pitch": 7.0, "lift": 1.0},
		],
	},
	"town_street": {
		"map": "town_small", "scene": "town", "seed": 7, "start_s": 1.5, "seconds": 6.0,
		"stills": [1.0, 3.0, 5.0],
		"camera": [
			{"t": 0.0, "at": Vector2(0, 128), "dist": 30.0, "yaw": 180.0, "pitch": 8.0, "lift": 1.5},
			{"t": 6.0, "at": Vector2(0, 122), "dist": 24.0, "yaw": 180.0, "pitch": 10.0, "lift": 1.5},
		],
	},
	# --- Battle short (16:9): the town battle of data/battles ----------------
	# `just trailer-shots --only=battle_...` then `just trailer-cut battle`. Times
	# from `just trailer-scout survey_town 300` (seed 42): the German
	# preparation on the town edge at 14-30 s (densest from 20 s), the Katyusha salvo at 25 s
	# landing along the river at 41-48 s, Sturmtiger hits on houses from
	# 127 s, a second salvo on the river at 160-170 s (a Marder destroyed at
	# 166.5 s), a KV-2 destroyed at 194.75 s.
	"battle_open": {
		"map": "valley_fields", "battle": "valley_fields/all_units", "seed": 42, "dof": "off",
		"start_s": 19.5, "seconds": 5.0, "stills": [1.0, 4.0],
		"camera": [
			{"t": 0.0, "at": Vector2(-500, -150), "dist": 340.0, "yaw": 95.0, "pitch": 26.0},
			{"t": 5.0, "at": Vector2(-505, -150), "dist": 270.0, "yaw": 88.0, "pitch": 24.0},
		],
	},
	"battle_rockets": {
		"map": "valley_fields", "battle": "valley_fields/all_units", "seed": 42, "dof": "off",
		"start_s": 24.8, "seconds": 4.5, "stills": [0.5, 1.5, 3.0],
		"camera": [
			{"t": 0.0, "at": Vector2(-1000, -150), "dist": 90.0, "yaw": 20.0, "pitch": 14.0, "lift": 4.0},
			{"t": 4.5, "at": Vector2(-1000, -150), "dist": 110.0, "yaw": 35.0, "pitch": 18.0, "lift": 8.0},
		],
	},
	"battle_water": {
		"map": "valley_fields", "battle": "valley_fields/all_units", "seed": 42, "dof": "off",
		"start_s": 41.0, "seconds": 6.0, "stills": [1.0, 3.0, 5.0],
		"camera": [
			{"t": 0.0, "at": Vector2(-330, -215), "dist": 150.0, "yaw": 60.0, "pitch": 18.0, "lift": 4.0},
			{"t": 6.0, "at": Vector2(-320, -205), "dist": 120.0, "yaw": 45.0, "pitch": 16.0, "lift": 4.0},
		],
	},
	"battle_tigers": {
		"map": "valley_fields", "battle": "valley_fields/all_units", "seed": 42, "dof": "off",
		"start_s": 70.0, "seconds": 5.0, "stills": [1.0, 4.0],
		"camera": [
			{"t": 0.0, "unit": [0, "de_tiger1_e", 0], "dist": 18.0, "yaw": 160.0, "heading": true, "pitch": 8.0, "lift": 2.0},
			{"t": 5.0, "unit": [0, "de_tiger1_e", 0], "dist": 24.0, "yaw": 200.0, "heading": true, "pitch": 12.0, "lift": 2.0},
		],
	},
	"battle_sturmtiger_lost": {
		"map": "valley_fields", "battle": "valley_fields/all_units", "seed": 42, "dof": "off",
		"start_s": 113.0, "seconds": 5.0, "stills": [1.0, 2.6, 4.5],
		"camera": [
			{"t": 0.0, "at": Vector2(-426, -386), "dist": 55.0, "yaw": 110.0, "pitch": 16.0, "lift": 2.0},
			{"t": 5.0, "at": Vector2(-426, -386), "dist": 45.0, "yaw": 95.0, "pitch": 14.0, "lift": 2.0},
		],
	},
	"battle_house_center": {
		"map": "valley_fields", "battle": "valley_fields/all_units", "seed": 42, "dof": "off",
		"start_s": 126.0, "seconds": 4.5, "stills": [1.0, 1.7, 3.5],
		"camera": [
			{"t": 0.0, "at": Vector2(-490, -172), "dist": 75.0, "yaw": 120.0, "pitch": 16.0, "lift": 6.0},
			{"t": 4.5, "at": Vector2(-490, -172), "dist": 65.0, "yaw": 110.0, "pitch": 15.0, "lift": 6.0},
		],
	},
	"battle_house_south": {
		"map": "valley_fields", "battle": "valley_fields/all_units", "seed": 42, "dof": "off",
		"start_s": 133.5, "seconds": 5.0, "stills": [1.0, 1.6, 4.0],
		"camera": [
			{"t": 0.0, "at": Vector2(-492, 47), "dist": 70.0, "yaw": 70.0, "pitch": 16.0, "lift": 6.0},
			{"t": 5.0, "at": Vector2(-494, 50), "dist": 60.0, "yaw": 80.0, "pitch": 14.0, "lift": 6.0},
		],
	},
	"battle_river_salvo": {
		"map": "valley_fields", "battle": "valley_fields/all_units", "seed": 42, "dof": "off",
		"start_s": 161.0, "seconds": 7.0, "stills": [1.0, 4.0, 6.0],
		"camera": [
			{"t": 0.0, "at": Vector2(-380, -245), "dist": 150.0, "yaw": 50.0, "pitch": 18.0, "lift": 4.0},
			{"t": 7.0, "at": Vector2(-360, -235), "dist": 115.0, "yaw": 38.0, "pitch": 15.0, "lift": 4.0},
		],
	},
	"battle_kv2": {
		"map": "valley_fields", "battle": "valley_fields/all_units", "seed": 42, "dof": "off",
		"start_s": 192.5, "seconds": 5.0, "stills": [1.0, 2.5, 4.5],
		"camera": [
			{"t": 0.0, "at": Vector2(-395, -596), "dist": 50.0, "yaw": 80.0, "pitch": 14.0, "lift": 2.0},
			{"t": 5.0, "at": Vector2(-395, -596), "dist": 42.0, "yaw": 65.0, "pitch": 12.0, "lift": 2.0},
		],
	},
	"battle_finale": {
		"map": "valley_fields", "battle": "valley_fields/all_units", "seed": 42, "dof": "off",
		"start_s": 205.0, "seconds": 6.0, "pre_roll_s": 6, "stills": [1.0, 5.0],
		"camera": [
			{"t": 0.0, "at": Vector2(-520, -150), "dist": 260.0, "yaw": 115.0, "pitch": 24.0},
			{"t": 6.0, "at": Vector2(-540, -150), "dist": 420.0, "yaw": 75.0, "pitch": 30.0},
		],
	},
	# Planning the battle short: the town battle of data/battles, scouted
	# with `just trailer-scout survey_town 300`.
	"survey_town": {
		"map": "valley_fields", "battle": "valley_fields/all_units", "seed": 42, "dof": "off",
		"start_s": 0.0, "seconds": 300.0,
		"camera": [{"t": 0.0, "at": Vector2(-500, -150), "dist": 300.0, "yaw": 90.0, "pitch": 40.0}],
	},
	# Prompt 248: the demo battle of bocage_front (`just bocage-front-shots`),
	# scouted with `just trailer-scout survey_bocage_front 200`: the German
	# rockets and mortars on the Soviet trench from 3 s (impacts 15-20 s),
	# the BM-13 salvo on the German tanks at 30 s, the tanks roll at 28 s and
	# reach the wire at about 60 s, fire shifts into the depth at 38 s, the
	# Soviet counterattack at 95 s (165 s since prompt 249), German
	# counter-battery fire at 100 s.
	# The shots in the fighting run on quality medium, after a minute of it
	# on low: on the Mac mini (M1) of prompt 248 higher qualities timed out
	# waiting for the GPU (Metal fence) in the fast run-up and wrote black
	# frames or hung. Prompt 249: the barrage on low and at 1280 x 720 too
	# (with the bigger battle its last still was black on medium).
	"bocage_front_deploy": {
		"map": "bocage_front", "battle": "bocage_front/assault", "seed": 42, "dof": "off",
		"start_s": 2.0, "seconds": 1.0, "pre_roll_s": 1.5, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-20, 170), "dist": 620.0, "yaw": 0.0, "pitch": 88.0, "fov": 50.0}],
	},
	"bocage_front_german_line": {
		"map": "bocage_front", "battle": "bocage_front/assault", "seed": 42, "dof": "off",
		"start_s": 2.0, "seconds": 1.0, "pre_roll_s": 1.5, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-190, 300), "dist": 150.0, "yaw": 0.0, "pitch": 80.0}],
	},
	"bocage_front_front_line": {
		"map": "bocage_front", "battle": "bocage_front/assault", "seed": 42, "dof": "off",
		"start_s": 4.0, "seconds": 1.0, "pre_roll_s": 1.5, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(110, 260), "dist": 120.0, "yaw": 200.0, "pitch": 24.0, "lift": 2.0, "fov": 52.0}],
	},
	"bocage_front_barrage": {
		"map": "bocage_front", "battle": "bocage_front/assault", "seed": 42, "dof": "off",
		"start_s": 15.0, "seconds": 6.0, "pre_roll_s": 4.0, "stills": [1.5, 3.0, 4.5], "quality": "low", "size": Vector2i(1280, 720),
		"camera": [
			{"t": 0.0, "at": Vector2(100, 230), "dist": 230.0, "yaw": 255.0, "pitch": 22.0, "lift": 4.0, "fov": 50.0},
			{"t": 6.0, "at": Vector2(105, 230), "dist": 200.0, "yaw": 262.0, "pitch": 20.0, "lift": 4.0, "fov": 50.0},
		],
	},
	"bocage_front_advance": {
		"map": "bocage_front", "battle": "bocage_front/assault", "seed": 42, "dof": "off",
		"start_s": 40.0, "seconds": 6.0, "pre_roll_s": 4.0, "stills": [1.0, 3.0, 5.0], "quality": "medium",
		"camera": [
			{"t": 0.0, "at": Vector2(-60, 300), "dist": 170.0, "yaw": 235.0, "pitch": 24.0, "lift": 3.0, "fov": 50.0},
			{"t": 6.0, "at": Vector2(-40, 300), "dist": 160.0, "yaw": 245.0, "pitch": 22.0, "lift": 3.0, "fov": 50.0},
		],
	},
	"bocage_front_wire": {
		"map": "bocage_front", "battle": "bocage_front/assault", "seed": 42, "dof": "off",
		"start_s": 70.0, "seconds": 6.0, "pre_roll_s": 4.0, "stills": [1.0, 3.0, 5.0], "quality": "low",
		"camera": [
			{"t": 0.0, "at": Vector2(60, 220), "dist": 110.0, "yaw": 300.0, "pitch": 22.0, "lift": 2.0, "fov": 50.0},
			{"t": 6.0, "at": Vector2(65, 225), "dist": 100.0, "yaw": 290.0, "pitch": 20.0, "lift": 2.0, "fov": 50.0},
		],
	},
	"bocage_front_counter": {
		"map": "bocage_front", "battle": "bocage_front/assault", "seed": 42, "dof": "off",
		"start_s": 172.0, "seconds": 6.0, "pre_roll_s": 4.0, "stills": [1.0, 3.0, 5.0], "quality": "low",
		"camera": [
			{"t": 0.0, "at": Vector2(170, 150), "dist": 200.0, "yaw": 120.0, "pitch": 26.0, "lift": 3.0, "fov": 50.0},
			{"t": 6.0, "at": Vector2(160, 160), "dist": 180.0, "yaw": 110.0, "pitch": 24.0, "lift": 3.0, "fov": 50.0},
		],
	},
	# Prompt 249: the breakthrough and the air superiority. The 100 tanks
	# stand in five files in the south-west; the five bomber formations
	# lay their carpets at about 114, 126, 137, 149 and 161 s from north to
	# south along the Soviet tank front (x = 172-272); the first tanks enter
	# the corridor at about 205 s and leave it at 235 s; the companies
	# attack north from 261 s. The buildings and trees of the Soviet side
	# at the start.
	"bocage_front_assembly": {
		"map": "bocage_front", "battle": "bocage_front/assault", "seed": 42, "dof": "off",
		"start_s": 2.0, "seconds": 1.0, "pre_roll_s": 1.5, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-300, 428), "dist": 340.0, "yaw": 0.0, "pitch": 88.0, "fov": 50.0}],
	},
	"bocage_front_assembly_files": {
		"map": "bocage_front", "battle": "bocage_front/assault", "seed": 42, "dof": "off",
		"start_s": 2.0, "seconds": 1.0, "pre_roll_s": 1.5, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-230, 428), "dist": 130.0, "yaw": 300.0, "pitch": 20.0, "lift": 2.0, "fov": 52.0}],
	},
	"bocage_front_east_top": {
		"map": "bocage_front", "battle": "bocage_front/assault", "seed": 42, "dof": "off",
		"start_s": 2.0, "seconds": 1.0, "pre_roll_s": 1.5, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(290, 178), "dist": 650.0, "yaw": 0.0, "pitch": 88.0, "fov": 50.0}],
	},
	"bocage_front_east_farm": {
		"map": "bocage_front", "battle": "bocage_front/assault", "seed": 42, "dof": "off",
		"start_s": 2.0, "seconds": 1.0, "pre_roll_s": 1.5, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(380, 468), "dist": 130.0, "yaw": 330.0, "pitch": 26.0, "lift": 3.0, "fov": 52.0}],
	},
	"bocage_front_east_hamlet": {
		"map": "bocage_front", "battle": "bocage_front/assault", "seed": 42, "dof": "off",
		"start_s": 2.0, "seconds": 1.0, "pre_roll_s": 1.5, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(360, -96), "dist": 140.0, "yaw": 10.0, "pitch": 26.0, "lift": 3.0, "fov": 52.0}],
	},
	"bocage_front_east_barn": {
		"map": "bocage_front", "battle": "bocage_front/assault", "seed": 42, "dof": "off",
		"start_s": 2.0, "seconds": 1.0, "pre_roll_s": 1.5, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(360, 80), "dist": 150.0, "yaw": 250.0, "pitch": 26.0, "lift": 3.0, "fov": 52.0}],
	},
	"bocage_front_corridor_empty": {
		"map": "bocage_front", "battle": "bocage_front/assault", "seed": 42, "dof": "off",
		"start_s": 2.0, "seconds": 1.0, "pre_roll_s": 1.5, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(150, 420), "dist": 170.0, "yaw": 285.0, "pitch": 30.0, "lift": 2.0, "fov": 52.0}],
	},
	# The carpets from north to south, the whole front from the west. In
	# short pieces at 1280 x 720: on the Mac mini (M1) of prompt 249 a
	# recording of 53 s from 111 s on timed out waiting for the GPU after
	# about 20 s (black frames, then it hung), also on quality low.
	"bocage_front_bombs_a": {
		"map": "bocage_front", "battle": "bocage_front/assault", "seed": 42, "dof": "off",
		"start_s": 111.0, "seconds": 17.0, "pre_roll_s": 3.0, "stills": [4.5, 16.5], "quality": "low", "size": Vector2i(1280, 720),
		"camera": [{"t": 0.0, "at": Vector2(200, 140), "dist": 430.0, "yaw": 262.0, "pitch": 38.0, "fov": 52.0}],
	},
	# Each carpet up close as it lands (about 114, 126, 137, 149, 161 s),
	# and the craters of all five from above.
	"bocage_front_bombs_1": {
		"map": "bocage_front", "battle": "bocage_front/assault", "seed": 42, "dof": "off",
		"start_s": 112.5, "seconds": 3.0, "pre_roll_s": 3.0, "stills": [1.0, 2.2], "quality": "low", "size": Vector2i(1280, 720),
		"camera": [{"t": 0.0, "at": Vector2(222, -53), "dist": 210.0, "yaw": 250.0, "pitch": 30.0, "lift": 4.0, "fov": 52.0}],
	},
	"bocage_front_bombs_2": {
		"map": "bocage_front", "battle": "bocage_front/assault", "seed": 42, "dof": "off",
		"start_s": 124.2, "seconds": 3.0, "pre_roll_s": 3.0, "stills": [1.0, 2.2], "quality": "low", "size": Vector2i(1280, 720),
		"camera": [{"t": 0.0, "at": Vector2(222, 41), "dist": 210.0, "yaw": 250.0, "pitch": 30.0, "lift": 4.0, "fov": 52.0}],
	},
	"bocage_front_bombs_3": {
		"map": "bocage_front", "battle": "bocage_front/assault", "seed": 42, "dof": "off",
		"start_s": 136.0, "seconds": 3.0, "pre_roll_s": 3.0, "stills": [1.0, 2.2], "quality": "low", "size": Vector2i(1280, 720),
		"camera": [{"t": 0.0, "at": Vector2(222, 135), "dist": 210.0, "yaw": 250.0, "pitch": 30.0, "lift": 4.0, "fov": 52.0}],
	},
	"bocage_front_bombs_4": {
		"map": "bocage_front", "battle": "bocage_front/assault", "seed": 42, "dof": "off",
		"start_s": 147.7, "seconds": 3.0, "pre_roll_s": 3.0, "stills": [1.0, 2.2], "quality": "low", "size": Vector2i(1280, 720),
		"camera": [{"t": 0.0, "at": Vector2(222, 229), "dist": 210.0, "yaw": 250.0, "pitch": 30.0, "lift": 4.0, "fov": 52.0}],
	},
	"bocage_front_bombs_5": {
		"map": "bocage_front", "battle": "bocage_front/assault", "seed": 42, "dof": "off",
		"start_s": 159.5, "seconds": 3.0, "pre_roll_s": 3.0, "stills": [1.0, 2.2], "quality": "low", "size": Vector2i(1280, 720),
		"camera": [{"t": 0.0, "at": Vector2(222, 323), "dist": 210.0, "yaw": 250.0, "pitch": 30.0, "lift": 4.0, "fov": 52.0}],
	},
	"bocage_front_bombs_top": {
		"map": "bocage_front", "battle": "bocage_front/assault", "seed": 42, "dof": "off",
		"start_s": 168.0, "seconds": 2.0, "pre_roll_s": 3.0, "stills": [1.0], "quality": "low", "size": Vector2i(1280, 720),
		"camera": [{"t": 0.0, "at": Vector2(222, 135), "dist": 560.0, "yaw": 0.0, "pitch": 86.0, "fov": 50.0}],
	},
	"bocage_front_bombs_close": {
		"map": "bocage_front", "battle": "bocage_front/assault", "seed": 42, "dof": "off",
		"start_s": 135.5, "seconds": 4.0, "pre_roll_s": 3.0, "stills": [1.0, 2.0, 3.5], "quality": "low", "size": Vector2i(1280, 720),
		"camera": [{"t": 0.0, "at": Vector2(222, 135), "dist": 230.0, "yaw": 245.0, "pitch": 24.0, "lift": 4.0, "fov": 52.0}],
	},
	"bocage_front_corridor": {
		"map": "bocage_front", "battle": "bocage_front/assault", "seed": 42, "dof": "off",
		"start_s": 230.0, "seconds": 9.0, "pre_roll_s": 3.0, "stills": [1.0, 8.5], "quality": "low", "size": Vector2i(1280, 720),
		"camera": [
			{"t": 0.0, "at": Vector2(140, 420), "dist": 150.0, "yaw": 280.0, "pitch": 28.0, "lift": 2.0, "fov": 52.0},
			{"t": 9.0, "at": Vector2(165, 420), "dist": 150.0, "yaw": 285.0, "pitch": 28.0, "lift": 2.0, "fov": 52.0},
		],
	},
	"bocage_front_corridor_top": {
		"map": "bocage_front", "battle": "bocage_front/assault", "seed": 42, "dof": "off",
		"start_s": 255.0, "seconds": 2.0, "pre_roll_s": 3.0, "stills": [1.0], "quality": "low", "size": Vector2i(1280, 720),
		"camera": [{"t": 0.0, "at": Vector2(150, 420), "dist": 300.0, "yaw": 0.0, "pitch": 86.0, "fov": 50.0}],
	},
	# The flank attack early (company 1 attacks north between the trenches
	# from 261 s): from about 290 s on the run-up timed out waiting for the
	# GPU on the Mac mini (M1) of prompt 249, also at 1280 x 720 on low.
	"bocage_front_flank": {
		"map": "bocage_front", "battle": "bocage_front/assault", "seed": 42, "dof": "off",
		"start_s": 270.0, "seconds": 5.0, "pre_roll_s": 3.0, "stills": [1.0, 4.5], "quality": "low", "size": Vector2i(1280, 720),
		"camera": [{"t": 0.0, "at": Vector2(210, 330), "dist": 230.0, "yaw": 12.0, "pitch": 30.0, "lift": 3.0, "fov": 52.0}],
	},
	"bocage_front_flank_top": {
		"map": "bocage_front", "battle": "bocage_front/assault", "seed": 42, "dof": "off",
		"start_s": 278.0, "seconds": 2.0, "pre_roll_s": 3.0, "stills": [1.0], "quality": "low", "size": Vector2i(1280, 720),
		"camera": [{"t": 0.0, "at": Vector2(240, 280), "dist": 480.0, "yaw": 0.0, "pitch": 86.0, "fov": 50.0}],
	},
	"survey_bocage_front": {
		"map": "bocage_front", "battle": "bocage_front/assault", "seed": 42, "dof": "off",
		"start_s": 0.0, "seconds": 200.0,
		"camera": [{"t": 0.0, "at": Vector2(0, 170), "dist": 400.0, "yaw": 90.0, "pitch": 50.0}],
	},
	# --- Cinematic short film of `bocage_front/assault` (8 cuts, 44.0 s, 16:9) ---
	# Cut 1: Hero low glide past the 5 files of 100 breakthrough Panzers in golden morning light.
	"bf_cine_01_assembly": {
		"map": "bocage_front", "battle": "bocage_front/assault", "seed": 42,
		"daytime": "morning", "perspective": "wide", "dof": "off",
		"start_s": 1.5, "seconds": 4.5, "pre_roll_s": 1.5,
		"stills": [0.5, 2.2, 4.0],
		"camera": [
			{"t": 0.0, "at": Vector2(-185, 428), "dist": 52.0, "yaw": 116.0, "pitch": 12.0, "lift": 1.8, "fov": 48.0},
			{"t": 4.5, "at": Vector2(-215, 428), "dist": 38.0, "yaw": 88.0, "pitch": 9.0, "lift": 1.8, "fov": 46.0},
		],
	},
	# Cut 2: Panzerwerfer 42 rocket battery unleashing the opening salvo into the morning sky.
	"bf_cine_02_werfer": {
		"map": "bocage_front", "battle": "bocage_front/assault", "seed": 42,
		"daytime": "morning", "perspective": "wide", "dof": "off",
		"start_s": 3.2, "seconds": 4.2, "pre_roll_s": 2.0,
		"stills": [0.6, 1.8, 3.4],
		"camera": [
			{"t": 0.0, "at": Vector2(-360, 160), "dist": 32.0, "yaw": 318.0, "pitch": 10.0, "lift": 2.0, "fov": 48.0},
			{"t": 4.2, "at": Vector2(-358, 128), "dist": 46.0, "yaw": 292.0, "pitch": 15.0, "lift": 2.5, "fov": 50.0},
		],
	},
	# Cut 3: German rocket and mortar barrage slamming into the Soviet trenches and barbed wire.
	"bf_cine_03_barrage": {
		"map": "bocage_front", "battle": "bocage_front/assault", "seed": 42,
		"daytime": "morning", "perspective": "wide", "dof": "off",
		"start_s": 15.5, "seconds": 5.5, "pre_roll_s": 5.0,
		"stills": [1.0, 2.8, 4.6],
		"camera": [
			{"t": 0.0, "at": Vector2(130, 195), "dist": 122.0, "yaw": 244.0, "pitch": 16.0, "lift": 2.5, "fov": 48.0},
			{"t": 5.5, "at": Vector2(138, 240), "dist": 98.0, "yaw": 266.0, "pitch": 13.0, "lift": 2.5, "fov": 46.0},
		],
	},
	# Cut 4: German armor wave and infantry rolling forward through the bocage under Soviet artillery.
	"bf_cine_04_advance": {
		"map": "bocage_front", "battle": "bocage_front/assault", "seed": 42,
		"daytime": "morning", "perspective": "wide", "dof": "off",
		"start_s": 34.5, "seconds": 5.5, "pre_roll_s": 5.0,
		"stills": [1.0, 2.8, 4.6],
		"camera": [
			{"t": 0.0, "at": Vector2(-108, 205), "dist": 56.0, "yaw": 118.0, "pitch": 9.5, "lift": 1.8, "fov": 46.0},
			{"t": 5.5, "at": Vector2(-68, 218), "dist": 44.0, "yaw": 98.0, "pitch": 8.0, "lift": 1.8, "fov": 44.0},
		],
	},
	# Cut 5: Reverse-angle combat shot from behind the Soviet trench & T-34s looking into the German assault.
	"bf_cine_05_trench_clash": {
		"map": "bocage_front", "battle": "bocage_front/assault", "seed": 42,
		"daytime": "morning", "perspective": "wide", "dof": "off",
		"start_s": 71.0, "seconds": 5.0, "pre_roll_s": 5.0,
		"stills": [0.8, 2.5, 4.2],
		"camera": [
			{"t": 0.0, "at": Vector2(125, 255), "dist": 76.0, "yaw": 62.0, "pitch": 17.0, "lift": 2.0, "fov": 48.0},
			{"t": 5.0, "at": Vector2(105, 238), "dist": 60.0, "yaw": 86.0, "pitch": 13.0, "lift": 2.0, "fov": 46.0},
		],
	},
	# Cut 6: German bomber carpet rolling across the Soviet armored front.
	"bf_cine_06_bombers": {
		"map": "bocage_front", "battle": "bocage_front/assault", "seed": 42,
		"daytime": "morning", "perspective": "wide", "dof": "off",
		"start_s": 134.5, "seconds": 6.0, "pre_roll_s": 5.0,
		"stills": [1.0, 2.8, 4.8],
		"camera": [
			{"t": 0.0, "at": Vector2(222, 115), "dist": 175.0, "yaw": 238.0, "pitch": 24.0, "lift": 4.0, "fov": 52.0},
			{"t": 6.0, "at": Vector2(222, 165), "dist": 145.0, "yaw": 262.0, "pitch": 20.0, "lift": 4.0, "fov": 50.0},
		],
	},
	# Cut 7: Double column of Panthers, Tigers and Panzer IVs roaring out of the southern corridor.
	"bf_cine_07_corridor": {
		"map": "bocage_front", "battle": "bocage_front/assault", "seed": 42,
		"daytime": "morning", "perspective": "wide", "dof": "off",
		"start_s": 230.0, "seconds": 6.0, "pre_roll_s": 5.0,
		"stills": [1.0, 3.0, 5.0],
		"camera": [
			{"t": 0.0, "at": Vector2(185, 420), "dist": 84.0, "yaw": 106.0, "pitch": 14.0, "lift": 2.0, "fov": 48.0},
			{"t": 6.0, "at": Vector2(215, 420), "dist": 64.0, "yaw": 84.0, "pitch": 11.0, "lift": 2.0, "fov": 46.0},
		],
	},
	# Cut 8: Panzer Company 1 charging north behind Soviet lines + grand cinematic crane-out finale.
	"bf_cine_08_finale": {
		"map": "bocage_front", "battle": "bocage_front/assault", "seed": 42,
		"daytime": "morning", "perspective": "wide", "dof": "off",
		"start_s": 268.0, "seconds": 7.5, "pre_roll_s": 5.0,
		"stills": [1.0, 4.0, 7.0],
		"camera": [
			{"t": 0.0, "at": Vector2(215, 345), "dist": 95.0, "yaw": 18.0, "pitch": 18.0, "lift": 2.5, "fov": 50.0},
			{"t": 3.5, "at": Vector2(195, 290), "dist": 195.0, "yaw": 30.0, "pitch": 32.0, "lift": 1.0, "fov": 52.0},
			{"t": 7.5, "at": Vector2(160, 220), "dist": 360.0, "yaw": 42.0, "pitch": 46.0, "lift": 0.0, "fov": 54.0},
		],
	},
	# Camera perspectives (prompt 217, `just perspective-shots`): the tank
	# column on the road across the fields of `farms` as the player sees it
	# at the same zoom percent, classic and wide, and the wide view with a
	# free camera (the numbers of the prompt: 52 degrees field of view from
	# 33 degrees, 65 m), plain and with the miniature depth of field.
	"survey_perspective_classic": {
		"map": "farms", "scene": "column", "seed": 7, "daytime": "day", "dof": "off",
		"game_camera": true, "hud": true, "start_s": 14.0, "seconds": 2.0, "stills": [1.0],
		"camera": [{"t": 0.0, "unit": [0, "de_pz4_h", -1], "dist": 110.0, "yaw": 0.0}],
	},
	"survey_perspective_wide": {
		"map": "farms", "scene": "column", "seed": 7, "daytime": "day", "dof": "off",
		"perspective": "wide",
		"game_camera": true, "hud": true, "start_s": 14.0, "seconds": 2.0, "stills": [1.0],
		"camera": [{"t": 0.0, "unit": [0, "de_pz4_h", -1], "dist": 66.0, "yaw": 0.0}],
	},
	# ... and at the map's north edge, looking out of the map.
	"survey_perspective_edge": {
		"map": "farms", "scene": "column", "seed": 7, "daytime": "day", "dof": "off",
		"perspective": "wide",
		"game_camera": true, "hud": true, "start_s": 14.0, "seconds": 2.0, "stills": [1.0],
		"camera": [{"t": 0.0, "at": Vector2(0, -490), "dist": 66.0, "yaw": 0.0}],
	},
	# Map surround (prompt 222): classic north edge, corner (two edges), coastal
	# map (land + sea edge), hilly/mountain edge, and close-up oblique seam view.
	"survey_edge_classic": {
		"map": "farms", "scene": "column", "seed": 7, "daytime": "day", "dof": "off",
		"perspective": "classic",
		"game_camera": true, "hud": true, "start_s": 14.0, "seconds": 2.0, "stills": [1.0],
		"camera": [{"t": 0.0, "at": Vector2(0, -490), "dist": 110.0, "yaw": 0.0}],
	},
	"survey_edge_corner": {
		"map": "farms", "scene": "column", "seed": 7, "daytime": "day", "dof": "off",
		"perspective": "wide",
		"game_camera": true, "hud": true, "start_s": 14.0, "seconds": 2.0, "stills": [1.0],
		"camera": [{"t": 0.0, "at": Vector2(-465, -465), "dist": 66.0, "yaw": 45.0}],
	},
	"survey_edge_coast": {
		"map": "dune_coast", "scene": "survey", "seed": 1, "daytime": "day", "dof": "off",
		"perspective": "wide",
		"game_camera": true, "hud": false, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-2240, -1120), "dist": 95.0, "yaw": 70.0}],
	},
	"survey_edge_mountain": {
		"map": "mountain_pass", "scene": "survey", "seed": 1, "daytime": "day", "dof": "off",
		"perspective": "wide",
		"game_camera": true, "hud": false, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-380, -960), "dist": 95.0, "yaw": 0.0}],
	},
	"survey_edge_seam": {
		"map": "mountain_pass", "scene": "survey", "seed": 1, "daytime": "day", "dof": "off",
		"perspective": "classic", "hud": false, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-380, -998), "dist": 24.0, "yaw": 25.0, "pitch": 25.0, "lift": 0.5}],
	},
	"survey_perspective_free": {
		"map": "farms", "scene": "column", "seed": 7, "daytime": "day", "dof": "off",
		"perspective": "wide", "start_s": 14.0, "seconds": 2.0, "stills": [1.0],
		"camera": [{"t": 0.0, "unit": [0, "de_pz4_h", -1], "dist": 65.0, "yaw": 0.0, "pitch": 33.0, "fov": 52.0}],
	},
	"survey_perspective_free_dof": {
		"map": "farms", "scene": "column", "seed": 7, "daytime": "day", "dof": "miniature",
		"perspective": "wide", "start_s": 14.0, "seconds": 2.0, "stills": [1.0],
		"camera": [{"t": 0.0, "unit": [0, "de_pz4_h", -1], "dist": 65.0, "yaw": 0.0, "pitch": 33.0, "fov": 52.0}],
	},
	# Tilted flat to the sky (prompt 246, `just sky-shots`): the standard
	# view, the flattest before the prompt (25 / 32 degrees) and the
	# flattest now ("min"), on a large polder map, a winter, a city, a
	# coast and a mountain map, a corner and the edge looking out, quality
	# low, weather and dusk.
	"survey_sky_polder_classic_near_std": {
		"map": "polder_large", "scene": "survey", "seed": 1, "daytime": "day", "dof": "off", "game_camera": true, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"perspective": "classic",
		"camera": [{"t": 0.0, "at": Vector2(0, 300), "dist": 80.0, "yaw": 0.0}],
	},
	"survey_sky_polder_classic_near_old": {
		"map": "polder_large", "scene": "survey", "seed": 1, "daytime": "day", "dof": "off", "game_camera": true, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"perspective": "classic", "elevation": 25.0,
		"camera": [{"t": 0.0, "at": Vector2(0, 300), "dist": 80.0, "yaw": 0.0}],
	},
	"survey_sky_polder_classic_near_min": {
		"map": "polder_large", "scene": "survey", "seed": 1, "daytime": "day", "dof": "off", "game_camera": true, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"perspective": "classic", "elevation": "min",
		"camera": [{"t": 0.0, "at": Vector2(0, 300), "dist": 80.0, "yaw": 0.0}],
	},
	"survey_sky_polder_classic_far_std": {
		"map": "polder_large", "scene": "survey", "seed": 1, "daytime": "day", "dof": "off", "game_camera": true, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"perspective": "classic",
		"camera": [{"t": 0.0, "at": Vector2(0, 300), "dist": 300.0, "yaw": 0.0}],
	},
	"survey_sky_polder_classic_far_old": {
		"map": "polder_large", "scene": "survey", "seed": 1, "daytime": "day", "dof": "off", "game_camera": true, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"perspective": "classic", "elevation": 25.0,
		"camera": [{"t": 0.0, "at": Vector2(0, 300), "dist": 300.0, "yaw": 0.0}],
	},
	"survey_sky_polder_classic_far_min": {
		"map": "polder_large", "scene": "survey", "seed": 1, "daytime": "day", "dof": "off", "game_camera": true, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"perspective": "classic", "elevation": "min",
		"camera": [{"t": 0.0, "at": Vector2(0, 300), "dist": 300.0, "yaw": 0.0}],
	},
	"survey_sky_polder_wide_near_std": {
		"map": "polder_large", "scene": "survey", "seed": 1, "daytime": "day", "dof": "off", "game_camera": true, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"perspective": "wide",
		"camera": [{"t": 0.0, "at": Vector2(0, 300), "dist": 48.0, "yaw": 0.0}],
	},
	"survey_sky_polder_wide_near_old": {
		"map": "polder_large", "scene": "survey", "seed": 1, "daytime": "day", "dof": "off", "game_camera": true, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"perspective": "wide", "elevation": 32.0,
		"camera": [{"t": 0.0, "at": Vector2(0, 300), "dist": 48.0, "yaw": 0.0}],
	},
	"survey_sky_polder_wide_near_min": {
		"map": "polder_large", "scene": "survey", "seed": 1, "daytime": "day", "dof": "off", "game_camera": true, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"perspective": "wide", "elevation": "min",
		"camera": [{"t": 0.0, "at": Vector2(0, 300), "dist": 48.0, "yaw": 0.0}],
	},
	"survey_sky_polder_wide_far_std": {
		"map": "polder_large", "scene": "survey", "seed": 1, "daytime": "day", "dof": "off", "game_camera": true, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"perspective": "wide",
		"camera": [{"t": 0.0, "at": Vector2(0, 300), "dist": 180.0, "yaw": 0.0}],
	},
	"survey_sky_polder_wide_far_old": {
		"map": "polder_large", "scene": "survey", "seed": 1, "daytime": "day", "dof": "off", "game_camera": true, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"perspective": "wide", "elevation": 32.0,
		"camera": [{"t": 0.0, "at": Vector2(0, 300), "dist": 180.0, "yaw": 0.0}],
	},
	"survey_sky_polder_wide_far_min": {
		"map": "polder_large", "scene": "survey", "seed": 1, "daytime": "day", "dof": "off", "game_camera": true, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"perspective": "wide", "elevation": "min",
		"camera": [{"t": 0.0, "at": Vector2(0, 300), "dist": 180.0, "yaw": 0.0}],
	},
	"survey_sky_snow_wide_old": {
		"map": "snow_pass", "scene": "survey", "seed": 1, "daytime": "day", "dof": "off", "game_camera": true, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"perspective": "wide", "elevation": 32.0,
		"camera": [{"t": 0.0, "at": Vector2(-290, 150), "dist": 48.0, "yaw": 0.0}],
	},
	"survey_sky_city_wide_old": {
		"map": "river_city", "scene": "survey", "seed": 1, "daytime": "day", "dof": "off", "game_camera": true, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"perspective": "wide", "elevation": 32.0,
		"camera": [{"t": 0.0, "at": Vector2(270, 150), "dist": 48.0, "yaw": 0.0}],
	},
	"survey_sky_corner_wide_old": {
		"map": "farms", "scene": "survey", "seed": 1, "daytime": "day", "dof": "off", "game_camera": true, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"perspective": "wide", "elevation": 32.0,
		"camera": [{"t": 0.0, "at": Vector2(-465, -465), "dist": 66.0, "yaw": 45.0}],
	},
	"survey_sky_coast_wide_old": {
		"map": "dune_coast", "scene": "survey", "seed": 1, "daytime": "day", "dof": "off", "game_camera": true, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"perspective": "wide", "elevation": 32.0,
		"camera": [{"t": 0.0, "at": Vector2(-2240, -1120), "dist": 95.0, "yaw": 70.0}],
	},
	"survey_sky_mountain_wide_old": {
		"map": "mountain_pass", "scene": "survey", "seed": 1, "daytime": "day", "dof": "off", "game_camera": true, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"perspective": "wide", "elevation": 32.0,
		"camera": [{"t": 0.0, "at": Vector2(0, 300), "dist": 48.0, "yaw": 0.0}],
	},
	"survey_sky_low_wide_old": {
		"map": "polder_large", "scene": "survey", "seed": 1, "daytime": "day", "dof": "off", "game_camera": true, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"perspective": "wide", "elevation": 32.0, "quality": "low",
		"camera": [{"t": 0.0, "at": Vector2(0, 300), "dist": 48.0, "yaw": 0.0}],
	},
	"survey_sky_snow_wide_min": {
		"map": "snow_pass", "scene": "survey", "seed": 1, "daytime": "day", "dof": "off", "game_camera": true, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"perspective": "wide", "elevation": "min",
		"camera": [{"t": 0.0, "at": Vector2(-290, 150), "dist": 48.0, "yaw": 0.0}],
	},
	"survey_sky_city_wide_min": {
		"map": "river_city", "scene": "survey", "seed": 1, "daytime": "day", "dof": "off", "game_camera": true, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"perspective": "wide", "elevation": "min",
		"camera": [{"t": 0.0, "at": Vector2(270, 150), "dist": 48.0, "yaw": 0.0}],
	},
	"survey_sky_corner_wide_min": {
		"map": "farms", "scene": "survey", "seed": 1, "daytime": "day", "dof": "off", "game_camera": true, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"perspective": "wide", "elevation": "min",
		"camera": [{"t": 0.0, "at": Vector2(-465, -465), "dist": 66.0, "yaw": 45.0}],
	},
	"survey_sky_coast_wide_min": {
		"map": "dune_coast", "scene": "survey", "seed": 1, "daytime": "day", "dof": "off", "game_camera": true, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"perspective": "wide", "elevation": "min",
		"camera": [{"t": 0.0, "at": Vector2(-2240, -1120), "dist": 95.0, "yaw": 70.0}],
	},
	"survey_sky_mountain_wide_min": {
		"map": "mountain_pass", "scene": "survey", "seed": 1, "daytime": "day", "dof": "off", "game_camera": true, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"perspective": "wide", "elevation": "min",
		"camera": [{"t": 0.0, "at": Vector2(0, 300), "dist": 48.0, "yaw": 0.0}],
	},
	"survey_sky_low_wide_min": {
		"map": "polder_large", "scene": "survey", "seed": 1, "daytime": "day", "dof": "off", "game_camera": true, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"perspective": "wide", "elevation": "min", "quality": "low",
		"camera": [{"t": 0.0, "at": Vector2(0, 300), "dist": 48.0, "yaw": 0.0}],
	},
	"survey_sky_snow_classic_min": {
		"map": "snow_pass", "scene": "survey", "seed": 1, "daytime": "day", "dof": "off", "game_camera": true, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"perspective": "classic", "elevation": "min",
		"camera": [{"t": 0.0, "at": Vector2(-290, 150), "dist": 80.0, "yaw": 0.0}],
	},
	"survey_sky_city_wide_std": {
		"map": "river_city", "scene": "survey", "seed": 1, "daytime": "day", "dof": "off", "game_camera": true, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"perspective": "wide",
		"camera": [{"t": 0.0, "at": Vector2(270, 150), "dist": 48.0, "yaw": 0.0}],
	},
	"survey_sky_city_wide_hud": {
		"map": "river_city", "scene": "survey", "seed": 1, "daytime": "day", "dof": "off", "game_camera": true, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"perspective": "wide", "elevation": "min", "hud": true,
		"camera": [{"t": 0.0, "at": Vector2(270, 150), "dist": 48.0, "yaw": 0.0}],
	},
	"survey_sky_corner_classic_min": {
		"map": "farms", "scene": "survey", "seed": 1, "daytime": "day", "dof": "off", "game_camera": true, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"perspective": "classic", "elevation": "min",
		"camera": [{"t": 0.0, "at": Vector2(-465, -465), "dist": 110.0, "yaw": 45.0}],
	},
	"survey_sky_edge_wide_min": {
		"map": "farms", "scene": "survey", "seed": 1, "daytime": "day", "dof": "off", "game_camera": true, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"perspective": "wide", "elevation": "min",
		"camera": [{"t": 0.0, "at": Vector2(0, -490), "dist": 66.0, "yaw": 0.0}],
	},
	"survey_sky_weather_overcast": {
		"map": "polder_large", "scene": "survey", "seed": 1, "daytime": "day", "dof": "off", "game_camera": true, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"perspective": "wide", "elevation": "min", "weather": "overcast",
		"camera": [{"t": 0.0, "at": Vector2(0, 300), "dist": 48.0, "yaw": 0.0}],
	},
	"survey_sky_weather_rain": {
		"map": "polder_large", "scene": "survey", "seed": 1, "daytime": "day", "dof": "off", "game_camera": true, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"perspective": "wide", "elevation": "min", "weather": "rain",
		"camera": [{"t": 0.0, "at": Vector2(0, 300), "dist": 48.0, "yaw": 0.0}],
	},
	"survey_sky_weather_snowfall": {
		"map": "polder_large", "scene": "survey", "seed": 1, "daytime": "day", "dof": "off", "game_camera": true, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"perspective": "wide", "elevation": "min", "weather": "snow",
		"camera": [{"t": 0.0, "at": Vector2(0, 300), "dist": 48.0, "yaw": 0.0}],
	},
	"survey_sky_weather_dusk": {
		"map": "polder_large", "scene": "survey", "seed": 1, "daytime": "evening", "dof": "off", "game_camera": true, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"perspective": "wide", "elevation": "min", "weather": "clear",
		"camera": [{"t": 0.0, "at": Vector2(0, 300), "dist": 48.0, "yaw": 0.0}],
	},
	# The close view (Shift + F, `close_view.gd`): 22 m (classic meters) at the flattest tilt.
	"survey_sky_close_wide_min": {
		"map": "polder_large", "scene": "survey", "seed": 1, "daytime": "day", "dof": "off", "game_camera": true, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"perspective": "wide", "elevation": "min",
		"camera": [{"t": 0.0, "at": Vector2(5, 0), "dist": 13.2, "yaw": 0.0}],
	},
	# The close view (Shift + F, `close_view.gd`): 22 m (classic meters) at the flattest tilt.
	"survey_sky_close_classic_min": {
		"map": "polder_large", "scene": "survey", "seed": 1, "daytime": "day", "dof": "off", "game_camera": true, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"perspective": "classic", "elevation": "min",
		"camera": [{"t": 0.0, "at": Vector2(5, 0), "dist": 22.0, "yaw": 0.0}],
	},
	# --- Maps from above, for planning shots ----------------------------------
	# Impact markers of the own shells (prompt 084): the launchers' salvo
	# into the wood's edge seen with the player's interface, by day and in
	# the evening, at a middle and a far zoom level. Only when named, like
	# every `survey_` shot: `just trailer-shots --stills --only=...`.
	"survey_markers_day_mid": {
		"map": "ambush_meadow", "scene": "ambush", "seed": 14, "daytime": "day", "game_camera": true, "hud": true,
		"start_s": 68.0, "seconds": 3.0, "stills": [0.5, 1.6, 2.8],
		"camera": [{"t": 0.0, "at": Vector2(0, -105), "dist": 110.0, "yaw": 0.0}],
	},
	"survey_markers_day_far": {
		"map": "ambush_meadow", "scene": "ambush", "seed": 14, "daytime": "day", "game_camera": true, "hud": true,
		"start_s": 68.0, "seconds": 3.0, "stills": [0.5, 1.6, 2.8],
		"camera": [{"t": 0.0, "at": Vector2(0, -105), "dist": 260.0, "yaw": 0.0}],
	},
	"survey_markers_dusk_mid": {
		"map": "ambush_meadow", "scene": "ambush", "seed": 14, "daytime": "evening", "game_camera": true, "hud": true,
		"start_s": 68.0, "seconds": 3.0, "stills": [0.5, 1.6, 2.8],
		"camera": [{"t": 0.0, "at": Vector2(0, -105), "dist": 110.0, "yaw": 0.0}],
	},
	"survey_markers_dusk_far": {
		"map": "ambush_meadow", "scene": "ambush", "seed": 14, "daytime": "evening", "game_camera": true, "hud": true,
		"start_s": 68.0, "seconds": 3.0, "stills": [0.5, 1.6, 2.8],
		"camera": [{"t": 0.0, "at": Vector2(0, -105), "dist": 260.0, "yaw": 0.0}],
	},
	# Shells in the air (prompt 199): mortars, a howitzer battery and a tank
	# duel on the open meadow (scene `shells`), with the game's camera by
	# day, in the evening and at night. Only when named: `just shell-shots`.
	# Smoke (prompt 200): wrecks of the tank duel and the grass fire they
	# start, the German mortars' impacts and an American smoke screen (from
	# 14 s), by day and in the evening. `just smoke-shots`.
	"survey_smoke_wreck_near_day": {
		"map": "ambush_meadow", "scene": "shells", "seed": 1, "weather": "clear", "daytime": "day", "game_camera": true,
		"start_s": 30.0, "seconds": 4.0, "stills": [0.5, 3.0], "smoke_barrage": [0, "us_inf_mortar", Vector2(300, 100), 35, 10, 14.0],
		"camera": [{"t": 0.0, "at": Vector2(-40, 0), "dist": 70.0, "yaw": 90.0}],
	},
	"survey_smoke_wreck_day": {
		"map": "ambush_meadow", "scene": "shells", "seed": 1, "weather": "clear", "daytime": "day", "game_camera": true,
		"start_s": 30.0, "seconds": 4.0, "stills": [0.5, 3.0], "smoke_barrage": [0, "us_inf_mortar", Vector2(300, 100), 35, 10, 14.0],
		"camera": [{"t": 0.0, "at": Vector2(-40, -20), "dist": 200.0, "yaw": 90.0}],
	},
	"survey_smoke_wreck_evening": {
		"map": "ambush_meadow", "scene": "shells", "seed": 1, "weather": "clear", "daytime": "evening", "game_camera": true,
		"start_s": 30.0, "seconds": 4.0, "stills": [0.5, 3.0], "smoke_barrage": [0, "us_inf_mortar", Vector2(300, 100), 35, 10, 14.0],
		"camera": [{"t": 0.0, "at": Vector2(-40, -20), "dist": 200.0, "yaw": 90.0}],
	},
	"survey_smoke_wall_day": {
		"map": "ambush_meadow", "scene": "shells", "seed": 1, "weather": "clear", "daytime": "day", "game_camera": true,
		"start_s": 36.0, "seconds": 4.0, "stills": [0.5, 3.0], "smoke_barrage": [0, "us_inf_mortar", Vector2(300, 100), 35, 10, 14.0],
		"camera": [{"t": 0.0, "at": Vector2(300, 100), "dist": 220.0, "yaw": 90.0}],
	},
	"survey_smoke_wall_near_day": {
		"map": "ambush_meadow", "scene": "shells", "seed": 1, "weather": "clear", "daytime": "day", "game_camera": true,
		"start_s": 36.0, "seconds": 4.0, "stills": [0.5, 3.0], "smoke_barrage": [0, "us_inf_mortar", Vector2(300, 100), 35, 10, 14.0],
		"camera": [{"t": 0.0, "at": Vector2(300, 100), "dist": 90.0, "yaw": 90.0}],
	},
	"survey_smoke_wall_evening": {
		"map": "ambush_meadow", "scene": "shells", "seed": 1, "weather": "clear", "daytime": "evening", "game_camera": true,
		"start_s": 36.0, "seconds": 4.0, "stills": [0.5, 3.0], "smoke_barrage": [0, "us_inf_mortar", Vector2(300, 100), 35, 10, 14.0],
		"camera": [{"t": 0.0, "at": Vector2(300, 100), "dist": 220.0, "yaw": 90.0}],
	},
	"survey_smoke_mortar_day": {
		"map": "ambush_meadow", "scene": "shells", "seed": 1, "weather": "clear", "daytime": "day", "game_camera": true,
		"start_s": 30.0, "seconds": 4.0, "stills": [0.5, 3.0], "smoke_barrage": [0, "us_inf_mortar", Vector2(300, 100), 35, 10, 14.0],
		"camera": [{"t": 0.0, "at": Vector2(150, -30), "dist": 110.0, "yaw": 90.0}],
	},
	"survey_smoke_mortar_evening": {
		"map": "ambush_meadow", "scene": "shells", "seed": 1, "weather": "clear", "daytime": "evening", "game_camera": true,
		"start_s": 30.0, "seconds": 4.0, "stills": [0.5, 3.0], "smoke_barrage": [0, "us_inf_mortar", Vector2(300, 100), 35, 10, 14.0],
		"camera": [{"t": 0.0, "at": Vector2(150, -30), "dist": 110.0, "yaw": 90.0}],
	},
	"survey_shells_mortar_day": {
		"map": "ambush_meadow", "scene": "shells", "seed": 1, "weather": "clear", "daytime": "day", "game_camera": true,
		"start_s": SHELLS_START_S, "seconds": 6.0, "stills": [1.0, 2.5, 4.0, 5.5],
		"camera": [{"t": 0.0, "at": Vector2(130, 55), "dist": 320.0, "yaw": 90.0}],
	},
	"survey_shells_mortar_evening": {
		"map": "ambush_meadow", "scene": "shells", "seed": 1, "weather": "clear", "daytime": "evening", "game_camera": true,
		"start_s": SHELLS_START_S, "seconds": 6.0, "stills": [1.0, 2.5, 4.0, 5.5],
		"camera": [{"t": 0.0, "at": Vector2(130, 55), "dist": 320.0, "yaw": 90.0}],
	},
	"survey_shells_mortar_night": {
		"map": "ambush_meadow", "scene": "shells", "seed": 1, "weather": "clear", "daytime": "night", "game_camera": true,
		"start_s": SHELLS_START_S, "seconds": 6.0, "stills": [1.0, 2.5, 4.0, 5.5],
		"camera": [{"t": 0.0, "at": Vector2(130, 55), "dist": 320.0, "yaw": 90.0}],
	},
	"survey_shells_howitzer_day": {
		"map": "ambush_meadow", "scene": "shells", "seed": 1, "weather": "clear", "daytime": "day", "game_camera": true,
		"start_s": SHELLS_START_S, "seconds": 6.0, "stills": [1.0, 2.5, 4.0, 5.5],
		"camera": [{"t": 0.0, "at": Vector2(215, 60), "dist": 600.0, "yaw": 90.0}],
	},
	"survey_shells_howitzer_evening": {
		"map": "ambush_meadow", "scene": "shells", "seed": 1, "weather": "clear", "daytime": "evening", "game_camera": true,
		"start_s": SHELLS_START_S, "seconds": 6.0, "stills": [1.0, 2.5, 4.0, 5.5],
		"camera": [{"t": 0.0, "at": Vector2(215, 60), "dist": 600.0, "yaw": 90.0}],
	},
	"survey_shells_howitzer_night": {
		"map": "ambush_meadow", "scene": "shells", "seed": 1, "weather": "clear", "daytime": "night", "game_camera": true,
		"start_s": SHELLS_START_S, "seconds": 6.0, "stills": [1.0, 2.5, 4.0, 5.5],
		"camera": [{"t": 0.0, "at": Vector2(215, 60), "dist": 600.0, "yaw": 90.0}],
	},
	"survey_shells_duel_day": {
		"map": "ambush_meadow", "scene": "shells", "seed": 1, "weather": "clear", "daytime": "day", "game_camera": true,
		"start_s": SHELLS_START_S, "seconds": 6.0, "stills": [1.0, 2.5, 4.0, 5.5],
		"camera": [{"t": 0.0, "at": Vector2(-40, -35), "dist": 260.0, "yaw": 90.0}],
	},
	"survey_shells_duel_evening": {
		"map": "ambush_meadow", "scene": "shells", "seed": 1, "weather": "clear", "daytime": "evening", "game_camera": true,
		"start_s": SHELLS_START_S, "seconds": 6.0, "stills": [1.0, 2.5, 4.0, 5.5],
		"camera": [{"t": 0.0, "at": Vector2(-40, -35), "dist": 260.0, "yaw": 90.0}],
	},
	"survey_shells_duel_night": {
		"map": "ambush_meadow", "scene": "shells", "seed": 1, "weather": "clear", "daytime": "night", "game_camera": true,
		"start_s": SHELLS_START_S, "seconds": 6.0, "stills": [1.0, 2.5, 4.0, 5.5],
		"camera": [{"t": 0.0, "at": Vector2(-40, -35), "dist": 260.0, "yaw": 90.0}],
	},
	# Trees under heavy fire (prompt 085): the launchers' salvo into the
	# wood, before it lands and ten seconds after the last rocket, from the
	# side and from above. Only when named.
	"survey_forest_blast_side": {
		"map": "ambush_meadow", "scene": "ambush", "seed": 14, "daytime": "day", "game_camera": true,
		"start_s": 66.0, "seconds": 19.0, "stills": [0.5, 18.5],
		"camera": [{"t": 0.0, "at": Vector2(0, -125), "dist": 120.0, "yaw": 0.0}],
	},
	"survey_forest_blast_top": {
		"map": "ambush_meadow", "scene": "ambush", "seed": 14, "daytime": "day",
		"start_s": 66.0, "seconds": 19.0, "stills": [0.5, 18.5],
		"camera": [{"t": 0.0, "at": Vector2(0, -125), "dist": 170.0, "yaw": 0.0, "pitch": 80.0}],
	},
	# Trees in the wind (prompt 086, `just wind-shots`): the wood's edge
	# with the meadow in front, two stills one second apart per view.
	"survey_wind_mid": {
		"map": "ambush_meadow", "scene": "survey", "seed": 1, "daytime": "day", "game_camera": true,
		"start_s": 2.0, "seconds": 2.2, "stills": [0.5, 1.5],
		"camera": [{"t": 0.0, "at": Vector2(-70, -110), "dist": 110.0, "yaw": 0.0}],
	},
	"survey_wind_near": {
		"map": "ambush_meadow", "scene": "survey", "seed": 1, "daytime": "day", "game_camera": true,
		"start_s": 2.0, "seconds": 2.2, "stills": [0.5, 1.5],
		"camera": [{"t": 0.0, "at": Vector2(-70, -108), "dist": 45.0, "yaw": 0.0}],
	},
	# Cloud shadows (prompt 087): the meadow and the wood's edge of
	# ambush_meadow, a village of test_large; near, middle and far, clear by
	# day, overcast and evening once; a series every 2 s at a fixed camera.
	"survey_clouds_meadow": {
		"map": "ambush_meadow", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 2.0, "seconds": 1.5, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, -40), "dist": 300.0, "yaw": 0.0}],
	},
	"survey_clouds_near": {
		"map": "ambush_meadow", "scene": "ambush", "seed": 14, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 30.0, "seconds": 18.0, "stills": [0.5, 3.5, 6.5, 9.5, 12.5, 15.5],
		"camera": [{"t": 0.0, "unit": [0, "su_", -1], "dist": 110.0, "yaw": 0.0}],
	},
	"survey_clouds_far": {
		"map": "test_large", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 2.0, "seconds": 1.5, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-200, 0), "dist": 700.0, "yaw": 0.0}],
	},
	"survey_clouds_overcast": {
		"map": "ambush_meadow", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 2.0, "seconds": 1.5, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, -40), "dist": 300.0, "yaw": 0.0}],
	},
	"survey_clouds_evening": {
		"map": "ambush_meadow", "scene": "survey", "seed": 1, "daytime": "evening", "weather": "clear", "game_camera": true,
		"start_s": 2.0, "seconds": 1.5, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, -40), "dist": 300.0, "yaw": 0.0}],
	},
	"survey_clouds_series": {
		"map": "ambush_meadow", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 2.0, "seconds": 25.0, "stills": [0.5, 2.5, 4.5, 6.5, 8.5, 10.5, 12.5, 14.5, 16.5, 18.5, 20.5, 22.5, 24.5],
		"camera": [{"t": 0.0, "at": Vector2(0, -40), "dist": 300.0, "yaw": 0.0}],
	},
	# Maps from picture sketches (prompt 088): the whole map from above,
	# for the comparison with the template (`build/sketch-compare/`).
	"survey_river_fields": {
		"map": "river_fields", "scene": "survey", "seed": 1, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 3000.0, "yaw": 0.0, "pitch": 89.0, "haze": 6000.0}],
	},
	"survey_river_fields_winter": {
		"map": "river_fields_winter", "scene": "survey", "seed": 1, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 3000.0, "yaw": 0.0, "pitch": 89.0, "haze": 6000.0}],
	},
	"survey_river_fork": {
		"map": "river_fork", "scene": "survey", "seed": 1, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 3000.0, "yaw": 0.0, "pitch": 89.0, "haze": 6000.0}],
	},
	"survey_island_chain": {
		"map": "island_chain", "scene": "survey", "seed": 1, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 3000.0, "yaw": 0.0, "pitch": 89.0, "haze": 6000.0}],
	},
	"survey_desert_lagoon": {
		"map": "desert_lagoon", "scene": "survey", "seed": 1, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 3000.0, "yaw": 0.0, "pitch": 89.0, "haze": 6000.0}],
	},
	"survey_winter_town": {
		"map": "winter_town", "scene": "survey", "seed": 1, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 3000.0, "yaw": 0.0, "pitch": 89.0, "haze": 6000.0}],
	},
	"survey_river_town": {
		"map": "river_town", "scene": "survey", "seed": 1, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 3700.0, "yaw": 0.0, "pitch": 89.0, "haze": 8000.0}],
	},
	"survey_valley_fields": {
		"map": "valley_fields", "scene": "survey", "seed": 1, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 3700.0, "yaw": 0.0, "pitch": 89.0, "haze": 8000.0}],
	},
	"survey_river_valley": {
		"map": "river_valley", "scene": "survey", "seed": 1, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 3800.0, "yaw": 0.0, "pitch": 89.0, "haze": 8000.0}],
	},
	"survey_river_city": {
		"map": "river_city", "scene": "survey", "seed": 1, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 4400.0, "yaw": 0.0, "pitch": 89.0, "haze": 9000.0}],
	},
	# --- Prompt 108: reinforcements drive in from the map edge -----------------
	"survey_reinforcements": {
		"map": "town_small", "scene": "reinforcements", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 1.2, "seconds": 16.0, "pre_roll_s": 1.0, "stills": [0.5, 5.0, 10.0, 15.5],
		"camera": [
			{"t": 0.0, "at": Vector2(0, -270), "dist": 110.0, "yaw": 20.0},
			{"t": 6.0, "unit": [1, "su_t34", -1], "dist": 120.0, "yaw": 10.0},
			{"t": 16.0, "unit": [1, "su_t34", -1], "dist": 130.0, "yaw": 0.0},
		],
	},
	"survey_fields_near": {
		"map": "river_fields", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(150, -330), "dist": 60.0, "yaw": 30.0}],
	},
	"survey_fields_mid": {
		"map": "river_fields", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(150, -330), "dist": 180.0, "yaw": 30.0}],
	},
	"survey_fields_far": {
		"map": "river_fields", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(100, 300), "dist": 480.0, "yaw": 0.0}],
	},
	# Bocage landscape & overcast look (prompt 218): fields, dirt track, hedges
	# and wood edge in classic and wide perspective.
	"survey_bocage_fields_classic": {
		"map": "river_fields", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "look": "bocage",
		"game_camera": true, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(150, -330), "dist": 180.0, "yaw": 30.0}],
	},
	"survey_bocage_fields_wide": {
		"map": "river_fields", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "look": "bocage",
		"perspective": "wide", "dof": "off", "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(150, -330), "dist": 95.0, "yaw": 30.0, "pitch": 33.0, "fov": 52.0}],
	},
	"survey_bocage_farms_wide": {
		"map": "farms", "scene": "column", "seed": 7, "daytime": "day", "weather": "clear", "look": "bocage",
		"perspective": "wide", "dof": "off", "start_s": 14.0, "seconds": 2.0, "stills": [1.0],
		"camera": [{"t": 0.0, "unit": [0, "de_pz4_h", -1], "dist": 65.0, "yaw": 0.0, "pitch": 33.0, "fov": 52.0}],
	},
	# Autumn landscape & drizzle mood (prompt 223): multi-color autumn woods,
	# damp autumn meadow, ploughed/stubble fields and autumn surround.
	"survey_autumn_fields_wide": {
		"map": "river_fields", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "look": "autumn",
		"perspective": "wide", "dof": "off", "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(150, -330), "dist": 95.0, "yaw": 30.0, "pitch": 33.0, "fov": 52.0}],
	},
	"survey_autumn_wood_wide": {
		"map": "bocage_village", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "look": "autumn",
		"perspective": "wide", "dof": "off", "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, -10), "dist": 80.0, "yaw": 0.0, "pitch": 33.0, "fov": 52.0}],
	},
	"survey_fields_winter": {
		"map": "river_fields_winter", "scene": "survey", "seed": 1, "daytime": "day", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(150, -330), "dist": 180.0, "yaw": 30.0}],
	},
	"survey_fields_rain": {
		"map": "river_fields", "scene": "survey", "seed": 1, "daytime": "day", "weather": "rain", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(150, -330), "dist": 180.0, "yaw": 30.0}],
	},
	"survey_farms": {
		"map": "farms", "scene": "survey", "seed": 1, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 1902.0, "yaw": 0.0, "pitch": 89.0, "haze": 4000.0}],
	},
	"survey_desert_village": {
		"map": "desert_village", "scene": "survey", "seed": 1, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 1522.0, "yaw": 0.0, "pitch": 89.0, "haze": 4000.0}],
	},
	# Prompt 120: the same place in the forest, desert and Mediterranean
	# biome: fields, meadow and wood on river_fields, a beach on island_chain
	# (`just biome-shots`).
	"survey_biome_forest": {
		"map": "river_fields", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"biome": "forest", "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(150, -330), "dist": 140.0, "yaw": 30.0}],
	},
	"survey_biome_water_forest": {
		"map": "island_chain", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"biome": "forest", "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(36, -16), "dist": 150.0, "yaw": 0.0}],
	},
	"survey_biome_desert": {
		"map": "river_fields", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"biome": "desert", "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(150, -330), "dist": 140.0, "yaw": 30.0}],
	},
	"survey_biome_water_desert": {
		"map": "island_chain", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"biome": "desert", "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(36, -16), "dist": 150.0, "yaw": 0.0}],
	},
	"survey_biome_mediterranean": {
		"map": "river_fields", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"biome": "mediterranean", "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(150, -330), "dist": 140.0, "yaw": 30.0}],
	},
	"survey_biome_water_mediterranean": {
		"map": "island_chain", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"biome": "mediterranean", "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(36, -16), "dist": 150.0, "yaw": 0.0}],
	},
	# Prompt 120: the Mediterranean test map med_village (`just med-shots`).
	"survey_med_village": {
		"map": "med_village", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 150.0, "yaw": 0.0}],
	},
	"survey_med_church": {
		"map": "med_village", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-34, -40), "dist": 90.0, "yaw": 30.0}],
	},
	"survey_med_terraces": {
		"map": "med_village", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(130, -20), "dist": 110.0, "yaw": 90.0}],
	},
	"survey_med_farm": {
		"map": "med_village", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-180, 110), "dist": 110.0, "yaw": 0.0}],
	},
	"survey_med_top": {
		"map": "med_village", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 700.0, "yaw": 0.0}],
	},
	# Prompt 120: harbor_city before and after the Mediterranean biome
	# (`just harbor-shots <prefix>`).
	"survey_harbor_city_harbor": {
		"map": "harbor_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-150, 650), "dist": 260.0, "yaw": 0.0}],
	},
	"survey_harbor_city_rock": {
		"map": "harbor_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-520, 880), "dist": 200.0, "yaw": 0.0}],
	},
	"survey_harbor_city_slope": {
		"map": "harbor_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(400, 0), "dist": 200.0, "yaw": 0.0}],
	},
	"survey_harbor_city_hinterland": {
		"map": "harbor_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-300, -450), "dist": 220.0, "yaw": 0.0}],
	},
	# Prompt 202: a vineyard of landing_gulf as vine rows, from the game
	# camera and from close up.
	"survey_landing_gulf_vineyard": {
		"map": "landing_gulf", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-750, 1141), "dist": 220.0, "yaw": 0.0}],
	},
	"survey_landing_gulf_vines": {
		"map": "landing_gulf", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-750, 1141), "dist": 40.0, "yaw": 0.0}],
	},
	"survey_landing_gulf_scrub": {
		"map": "landing_gulf", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(1796, -2017), "dist": 55.0, "yaw": 0.0}],
	},
	"survey_landing_gulf_pines": {
		"map": "landing_gulf", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(2437, -2190), "dist": 90.0, "yaw": 0.0}],
	},
	"survey_harbor_city_top": {
		"map": "harbor_city", "scene": "survey", "seed": 1, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 3200.0, "yaw": 0.0, "pitch": 89.0, "haze": 6000.0}],
	},
	# Prompt 122: the archipelago in the forest biome as it is (plain) and in
	# its vivid look, beside the template pictures (`just archipelago-shots`).
	"survey_archipelago_top_plain": {
		"map": "archipelago", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "look": "plain",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 5300.0, "yaw": 0.0, "pitch": 89.0, "haze": 9000.0}],
	},
	"survey_archipelago_oblique_plain": {
		"map": "archipelago", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "look": "plain",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-50, -250), "dist": 2300.0, "yaw": 0.0, "pitch": 34.0, "haze": 6000.0}],
	},
	"survey_archipelago_village_plain": {
		"map": "archipelago", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true, "look": "plain",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-330, 470), "dist": 260.0, "yaw": 0.0}],
	},
	"survey_archipelago_bridge_plain": {
		"map": "archipelago", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true, "look": "plain",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-90, 170), "dist": 220.0, "yaw": 0.0}],
	},
	"survey_archipelago_waterfall_plain": {
		"map": "archipelago", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true, "look": "plain",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(60, -740), "dist": 200.0, "yaw": 0.0}],
	},
	"survey_archipelago_peak_plain": {
		"map": "archipelago", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true, "look": "plain",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-100, -900), "dist": 520.0, "yaw": 0.0}],
	},
	"survey_archipelago_top_vivid": {
		"map": "archipelago", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "look": "vivid",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 5300.0, "yaw": 0.0, "pitch": 89.0, "haze": 9000.0}],
	},
	"survey_archipelago_oblique_vivid": {
		"map": "archipelago", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "look": "vivid",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-50, -250), "dist": 2300.0, "yaw": 0.0, "pitch": 34.0, "haze": 6000.0}],
	},
	"survey_archipelago_village_vivid": {
		"map": "archipelago", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true, "look": "vivid",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-330, 470), "dist": 260.0, "yaw": 0.0}],
	},
	"survey_archipelago_bridge_vivid": {
		"map": "archipelago", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true, "look": "vivid",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-90, 170), "dist": 220.0, "yaw": 0.0}],
	},
	"survey_archipelago_waterfall_vivid": {
		"map": "archipelago", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true, "look": "vivid",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(60, -740), "dist": 200.0, "yaw": 0.0}],
	},
	"survey_archipelago_peak_vivid": {
		"map": "archipelago", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true, "look": "vivid",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-100, -900), "dist": 520.0, "yaw": 0.0}],
	},
	# Prompt 123: the river front map in the forest biome, beside the
	# template (`just river-front-shots`).
	"survey_river_front_top": {
		"map": "river_front", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 5000.0, "yaw": 0.0, "pitch": 89.0, "haze": 9000.0}],
	},
	"survey_river_front_oblique": {
		"map": "river_front", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 150), "dist": 3400.0, "yaw": 0.0, "pitch": 38.0, "haze": 7000.0}],
	},
	"survey_river_front_town": {
		"map": "river_front", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(1, -560), "dist": 300.0, "yaw": 0.0}],
	},
	"survey_river_front_bridge": {
		"map": "river_front", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(1, -200), "dist": 420.0, "yaw": 0.0}],
	},
	"survey_river_front_battery": {
		"map": "river_front", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-370, -820), "dist": 190.0, "yaw": 0.0}],
	},
	"survey_river_front_obs": {
		"map": "river_front", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-560, -300), "dist": 380.0, "yaw": 0.0}],
	},
	"survey_river_front_ford": {
		"map": "river_front", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-1260, -420), "dist": 520.0, "yaw": 0.0}],
	},
	"survey_river_front_end_bridge": {
		"map": "river_front", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-1400, -100), "dist": 600.0, "yaw": 0.0}],
	},
	"survey_river_front_peak": {
		"map": "river_front", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-1520, -760), "dist": 750.0, "yaw": 0.0}],
	},
	# Prompt 124: the trench line map, mud look and plain forest beside the
	# template (`just trench-line-shots`).
	"survey_trench_line_top": {
		"map": "trench_line", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 3300.0, "yaw": 0.0, "pitch": 89.0, "haze": 8000.0}],
	},
	"survey_trench_line_oblique": {
		"map": "trench_line", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 60), "dist": 1250.0, "yaw": 0.0, "pitch": 38.0, "haze": 6000.0}],
	},
	"survey_trench_line_nml": {
		"map": "trench_line", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-60, -70), "dist": 300.0, "yaw": 0.0}],
	},
	"survey_trench_line_front": {
		"map": "trench_line", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(30, -370), "dist": 240.0, "yaw": 0.0}],
	},
	"survey_trench_line_center": {
		"map": "trench_line", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(1, -10), "dist": 200.0, "yaw": 0.0}],
	},
	"survey_trench_line_battery": {
		"map": "trench_line", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(460, -85), "dist": 220.0, "yaw": 0.0}],
	},
	"survey_trench_line_camp": {
		"map": "trench_line", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(640, -650), "dist": 200.0, "yaw": 0.0}],
	},
	"survey_trench_line_flank": {
		"map": "trench_line", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-216, -150), "dist": 240.0, "yaw": 0.0}],
	},
	"survey_trench_line_top_plain": {
		"map": "trench_line", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "look": "plain",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 3300.0, "yaw": 0.0, "pitch": 89.0, "haze": 8000.0}],
	},
	"survey_trench_line_oblique_plain": {
		"map": "trench_line", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "look": "plain",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 60), "dist": 1250.0, "yaw": 0.0, "pitch": 38.0, "haze": 6000.0}],
	},
	"survey_trench_line_nml_plain": {
		"map": "trench_line", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true, "look": "plain",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-60, -70), "dist": 300.0, "yaw": 0.0}],
	},
	"survey_trench_line_front_plain": {
		"map": "trench_line", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true, "look": "plain",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(30, -370), "dist": 240.0, "yaw": 0.0}],
	},
	"survey_trench_line_center_plain": {
		"map": "trench_line", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true, "look": "plain",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(1, -10), "dist": 200.0, "yaw": 0.0}],
	},
	"survey_trench_line_battery_plain": {
		"map": "trench_line", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true, "look": "plain",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(460, -85), "dist": 220.0, "yaw": 0.0}],
	},
	"survey_trench_line_camp_plain": {
		"map": "trench_line", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true, "look": "plain",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(640, -650), "dist": 200.0, "yaw": 0.0}],
	},
	"survey_trench_line_flank_plain": {
		"map": "trench_line", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true, "look": "plain",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-216, -150), "dist": 240.0, "yaw": 0.0}],
	},
	# Prompt 125: the river fork front map in the mud look and as plain
	# forest beside the template (`just river-fork-front-shots`).
	"survey_river_fork_front_top": {
		"map": "river_fork_front", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 5000.0, "yaw": 0.0, "pitch": 89.0, "haze": 9000.0}],
	},
	"survey_river_fork_front_oblique": {
		"map": "river_fork_front", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 150), "dist": 3400.0, "yaw": 0.0, "pitch": 38.0, "haze": 7000.0}],
	},
	"survey_river_fork_front_fork": {
		"map": "river_fork_front", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 20), "dist": 320.0, "yaw": 0.0}],
	},
	"survey_river_fork_front_hill": {
		"map": "river_fork_front", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(800, -230), "dist": 300.0, "yaw": 0.0}],
	},
	"survey_river_fork_front_plain": {
		"map": "river_fork_front", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-820, 260), "dist": 300.0, "yaw": 0.0}],
	},
	"survey_river_fork_front_battery_n": {
		"map": "river_fork_front", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(1180, -860), "dist": 200.0, "yaw": 0.0}],
	},
	"survey_river_fork_front_battery_s": {
		"map": "river_fork_front", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-1150, 560), "dist": 220.0, "yaw": 0.0}],
	},
	"survey_river_fork_front_bridge": {
		"map": "river_fork_front", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(401, 190), "dist": 240.0, "yaw": 0.0}],
	},
	"survey_river_fork_front_nml": {
		"map": "river_fork_front", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-1000, 60), "dist": 260.0, "yaw": 0.0}],
	},
	"survey_river_fork_front_top_plain": {
		"map": "river_fork_front", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "look": "plain",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 5000.0, "yaw": 0.0, "pitch": 89.0, "haze": 9000.0}],
	},
	"survey_river_fork_front_oblique_plain": {
		"map": "river_fork_front", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "look": "plain",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 150), "dist": 3400.0, "yaw": 0.0, "pitch": 38.0, "haze": 7000.0}],
	},
	"survey_river_fork_front_fork_plain": {
		"map": "river_fork_front", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true, "look": "plain",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 20), "dist": 320.0, "yaw": 0.0}],
	},
	"survey_river_fork_front_hill_plain": {
		"map": "river_fork_front", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true, "look": "plain",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(800, -230), "dist": 300.0, "yaw": 0.0}],
	},
	# Prompt 136: the iron tower map beside the template (`just iron-tower-shots`):
	# from above, oblique, the middle bridge, the palace, the tower, a star
	# square, a side street, an island, the north bridge, a block in ruins
	# and the quadrangle.
	"survey_iron_tower_top": {
		"map": "iron_tower", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(1, 1), "dist": 4800.0, "yaw": 0.0, "pitch": 89.0, "haze": 9000.0}],
	},
	"survey_iron_tower_oblique": {
		"map": "iron_tower", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 250), "dist": 3600.0, "yaw": 0.0, "pitch": 40.0, "haze": 8000.0}],
	},
	"survey_iron_tower_middle": {
		"map": "iron_tower", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(1, 1), "dist": 420.0, "yaw": 0.0}],
	},
	"survey_iron_tower_palace": {
		"map": "iron_tower", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-1000, 1), "dist": 450.0, "yaw": 0.0}],
	},
	"survey_iron_tower_tower": {
		"map": "iron_tower", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(521, 1), "dist": 520.0, "yaw": 0.0}],
	},
	"survey_iron_tower_star": {
		"map": "iron_tower", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-1190, -551), "dist": 360.0, "yaw": 0.0}],
	},
	"survey_iron_tower_street": {
		"map": "iron_tower", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-1490, -276), "dist": 220.0, "yaw": 0.0}],
	},
	"survey_iron_tower_island": {
		"map": "iron_tower", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(96, -285), "dist": 380.0, "yaw": 0.0}],
	},
	"survey_iron_tower_bridge": {
		"map": "iron_tower", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(200, -899), "dist": 380.0, "yaw": 0.0}],
	},
	"survey_iron_tower_ruins": {
		"map": "iron_tower", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-150, -620), "dist": 300.0, "yaw": 0.0}],
	},
	"survey_iron_tower_quad": {
		"map": "iron_tower", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(1085, 1), "dist": 380.0, "yaw": 0.0}],
	},
	# Prompt 138: the clock tower map beside the template (`just clock-tower-shots`):
	# from above, oblique, the middle bridge, council hall and clock tower, big
	# wheel, station, palace, power station, church, a round park, the north
	# strip, a side street and blocks in ruins.
	"survey_clock_tower_top": {
		"map": "clock_tower", "scene": "survey", "seed": 1, "daytime": "day", "weather": "overcast",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(1, 1), "dist": 4800.0, "yaw": 0.0, "pitch": 89.0, "haze": 9000.0}],
	},
	"survey_clock_tower_oblique": {
		"map": "clock_tower", "scene": "survey", "seed": 1, "daytime": "day", "weather": "overcast",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 250), "dist": 3600.0, "yaw": 0.0, "pitch": 40.0, "haze": 8000.0}],
	},
	"survey_clock_tower_middle": {
		"map": "clock_tower", "scene": "survey", "seed": 1, "daytime": "day", "weather": "overcast", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(1, 1), "dist": 450.0, "yaw": 0.0}],
	},
	"survey_clock_tower_clock": {
		"map": "clock_tower", "scene": "survey", "seed": 1, "daytime": "day", "weather": "overcast", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-330, 110), "dist": 380.0, "yaw": 0.0}],
	},
	"survey_clock_tower_wheel": {
		"map": "clock_tower", "scene": "survey", "seed": 1, "daytime": "day", "weather": "overcast", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(260, -230), "dist": 420.0, "yaw": 0.0}],
	},
	"survey_clock_tower_station": {
		"map": "clock_tower", "scene": "survey", "seed": 1, "daytime": "day", "weather": "overcast", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(520, -270), "dist": 420.0, "yaw": 0.0}],
	},
	"survey_clock_tower_palace": {
		"map": "clock_tower", "scene": "survey", "seed": 1, "daytime": "day", "weather": "overcast", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-1100, -260), "dist": 420.0, "yaw": 0.0}],
	},
	"survey_clock_tower_power": {
		"map": "clock_tower", "scene": "survey", "seed": 1, "daytime": "day", "weather": "overcast", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(1080, -640), "dist": 420.0, "yaw": 0.0}],
	},
	"survey_clock_tower_church": {
		"map": "clock_tower", "scene": "survey", "seed": 1, "daytime": "day", "weather": "overcast", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-1080, 640), "dist": 380.0, "yaw": 0.0}],
	},
	"survey_clock_tower_round": {
		"map": "clock_tower", "scene": "survey", "seed": 1, "daytime": "day", "weather": "overcast", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-430, -850), "dist": 520.0, "yaw": 0.0}],
	},
	"survey_clock_tower_strip": {
		"map": "clock_tower", "scene": "survey", "seed": 1, "daytime": "day", "weather": "overcast", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(700, -950), "dist": 450.0, "yaw": 0.0}],
	},
	"survey_clock_tower_street": {
		"map": "clock_tower", "scene": "survey", "seed": 1, "daytime": "day", "weather": "overcast", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-1590, -400), "dist": 220.0, "yaw": 0.0}],
	},
	"survey_clock_tower_ruins": {
		"map": "clock_tower", "scene": "survey", "seed": 1, "daytime": "day", "weather": "overcast", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-140, -560), "dist": 300.0, "yaw": 0.0}],
	},
	# Prompt 156: Factory city demo map beside the template (`just factory-city-shots`).
	"survey_factory_city_top": {
		"map": "factory_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 1680.0, "yaw": 0.0, "pitch": 89.0, "haze": 8000.0}],
	},
	"survey_factory_city_oblique": {
		"map": "factory_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 45), "dist": 1480.0, "yaw": 0.0, "pitch": 40.0, "haze": 8000.0}],
	},
	"survey_factory_city_works": {
		"map": "factory_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(128, -340), "dist": 340.0, "yaw": 0.0}],
	},
	"survey_factory_city_roundhouse": {
		"map": "factory_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(390, -195), "dist": 240.0, "yaw": 0.0}],
	},
	"survey_factory_city_station": {
		"map": "factory_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-335, -30), "dist": 290.0, "yaw": 0.0}],
	},
	"survey_factory_city_town_hall": {
		"map": "factory_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-25, -40), "dist": 260.0, "yaw": 0.0}],
	},
	"survey_factory_city_harbor": {
		"map": "factory_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(310, 15), "dist": 320.0, "yaw": 0.0}],
	},
	"survey_factory_city_south": {
		"map": "factory_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(180, 295), "dist": 340.0, "yaw": 0.0}],
	},
	"survey_factory_city_bridges": {
		"map": "factory_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-145, -185), "dist": 280.0, "yaw": 0.0}],
	},
	# Urban battle deployment & clash on factory_city (`data/battles/factory_city/urban_clash.toml`).
	"factory_city_battle_oblique": {
		"map": "factory_city", "battle": "factory_city/urban_clash", "seed": 42, "dof": "off",
		"start_s": 2.0, "seconds": 1.0, "pre_roll_s": 1.5, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 45), "dist": 1480.0, "yaw": 0.0, "pitch": 40.0, "haze": 8000.0}],
	},
	"factory_city_battle_center": {
		"map": "factory_city", "battle": "factory_city/urban_clash", "seed": 42, "dof": "off",
		"start_s": 2.0, "seconds": 1.0, "pre_roll_s": 1.5, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(12, -22), "dist": 200.0, "yaw": 0.0, "pitch": 42.0}],
	},
	"factory_city_battle_harbor": {
		"map": "factory_city", "battle": "factory_city/urban_clash", "seed": 42, "dof": "off",
		"start_s": 2.0, "seconds": 1.0, "pre_roll_s": 1.5, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(225, -5), "dist": 215.0, "yaw": 0.0, "pitch": 42.0}],
	},
	"factory_city_battle_clash": {
		"map": "factory_city", "battle": "factory_city/urban_clash", "seed": 42, "dof": "off",
		"start_s": 22.0, "seconds": 1.0, "pre_roll_s": 1.5, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(65, -25), "dist": 255.0, "yaw": 0.0, "pitch": 40.0}],
	},
	# --- Factory City Assault: Soviet city garrison vs. overwhelming German assault (2 Sturmtigers) ---
	"fc_assault_01_soviet_city": {
		"map": "factory_city", "scene": "factory_city_assault", "seed": 42, "daytime": "day", "weather": "clear",
		"perspective": "wide", "dof": "off", "garrisons": FC_ASSAULT_GARRISONS,
		"start_s": 1.0, "seconds": 9.0, "pre_roll_s": 1.0,
		"stills": [1.0, 4.5, 8.0],
		"camera": [
			{"t": 0.0, "at": Vector2(-32, -52), "dist": 130.0, "yaw": -28.0, "pitch": 36.0, "fov": 48.0, "lift": 4.0},
			{"t": 4.5, "at": Vector2(-46, -54), "dist": 95.0, "yaw": -10.0, "pitch": 27.0, "fov": 46.0, "lift": 3.0},
			{"t": 9.0, "at": Vector2(-58, -56), "dist": 85.0, "yaw": 12.0, "pitch": 24.0, "fov": 45.0, "lift": 2.5},
		],
	},
	"fc_assault_02_rathaus_clash": {
		"map": "factory_city", "scene": "factory_city_assault", "seed": 42, "daytime": "day", "weather": "clear",
		"perspective": "wide", "dof": "off", "garrisons": FC_ASSAULT_GARRISONS,
		"start_s": 14.5, "seconds": 10.0, "pre_roll_s": 6.0,
		"stills": [1.0, 3.2, 7.5],
		"camera": [
			{"t": 0.0, "at": Vector2(-70, -45), "dist": 84.0, "yaw": -16.0, "pitch": 34.0, "fov": 48.0, "lift": 3.0},
			{"t": 4.5, "at": Vector2(-56, -38), "dist": 72.0, "yaw": 6.0, "pitch": 30.0, "fov": 46.0, "lift": 2.5},
			{"t": 10.0, "at": Vector2(-46, -46), "dist": 78.0, "yaw": 26.0, "pitch": 30.0, "fov": 48.0, "lift": 3.0},
		],
	},
	"fc_assault_03_sturmtiger_hall": {
		"map": "factory_city", "scene": "factory_city_assault", "seed": 42, "daytime": "day", "weather": "clear",
		"perspective": "wide", "dof": "off", "garrisons": FC_ASSAULT_GARRISONS,
		"start_s": 21.5, "seconds": 9.0, "pre_roll_s": 6.0,
		"stills": [1.0, 3.8, 7.0],
		"camera": [
			{"t": 0.0, "unit": [0, "de_sturmtiger", 0], "dist": 38.0, "yaw": -80.0, "pitch": 44.0, "fov": 46.0, "lift": 2.4},
			{"t": 3.4, "at": Vector2(-62, -49), "dist": 60.0, "yaw": -78.0, "pitch": 34.0, "fov": 48.0, "lift": 3.2},
			{"t": 9.0, "at": Vector2(-38, -50), "dist": 68.0, "yaw": -92.0, "pitch": 26.0, "fov": 48.0, "lift": 4.0},
		],
	},
	"fc_assault_04_north_bridge_sturmtiger": {
		"map": "factory_city", "scene": "factory_city_assault", "seed": 42, "daytime": "day", "weather": "clear",
		"perspective": "wide", "dof": "off", "garrisons": FC_ASSAULT_GARRISONS,
		"start_s": 25.0, "seconds": 11.0, "pre_roll_s": 7.0,
		"stills": [1.0, 5.8, 9.5],
		"camera": [
			{"t": 0.0, "at": Vector2(-190, -234), "dist": 68.0, "yaw": -52.0, "pitch": 22.0, "fov": 48.0, "lift": 3.0},
			{"t": 5.5, "at": Vector2(-152, -242), "dist": 62.0, "yaw": -28.0, "pitch": 21.0, "fov": 48.0, "lift": 3.0},
			{"t": 11.0, "at": Vector2(-132, -238), "dist": 76.0, "yaw": 5.0, "pitch": 26.0, "fov": 48.0, "lift": 3.5},
		],
	},
	"fc_assault_05_south_bridge_flank": {
		"map": "factory_city", "scene": "factory_city_assault", "seed": 42, "daytime": "day", "weather": "clear",
		"perspective": "wide", "dof": "off", "garrisons": FC_ASSAULT_GARRISONS,
		"start_s": 18.0, "seconds": 10.0, "pre_roll_s": 6.0,
		"stills": [1.0, 5.0, 9.0],
		"camera": [
			{"t": 0.0, "at": Vector2(-136, 132), "dist": 60.0, "yaw": -62.0, "pitch": 20.0, "fov": 46.0, "lift": 2.5},
			{"t": 5.0, "at": Vector2(-102, 128), "dist": 72.0, "yaw": -32.0, "pitch": 24.0, "fov": 48.0, "lift": 3.0},
			{"t": 10.0, "at": Vector2(-68, 124), "dist": 80.0, "yaw": -8.0, "pitch": 28.0, "fov": 48.0, "lift": 3.5},
		],
	},
	"fc_assault_06_overwhelming_push": {
		"map": "factory_city", "scene": "factory_city_assault", "seed": 42, "daytime": "day", "weather": "clear",
		"perspective": "wide", "dof": "off", "garrisons": FC_ASSAULT_GARRISONS,
		"start_s": 32.0, "seconds": 11.0, "pre_roll_s": 8.0,
		"stills": [1.0, 5.5, 10.0],
		"camera": [
			{"t": 0.0, "at": Vector2(-68, -58), "dist": 155.0, "yaw": -28.0, "pitch": 36.0, "fov": 50.0, "lift": 4.0},
			{"t": 5.5, "at": Vector2(-88, -110), "dist": 165.0, "yaw": 2.0, "pitch": 34.0, "fov": 50.0, "lift": 4.0},
			{"t": 11.0, "at": Vector2(-120, -195), "dist": 175.0, "yaw": 24.0, "pitch": 36.0, "fov": 50.0, "lift": 4.0},
		],
	},
	# --- Factory City Bridgeheads (9:16 Hollywood Short: 5 SU tanks + 5 ZiS-3 + MG nests vs 10 DE tanks + inf + mortars) ---
	"survey_fc_bridges_scout": {
		"map": "factory_city", "scene": "factory_city_bridges", "seed": 42, "daytime": "morning", "weather": "clear",
		"aspect": "9:16", "perspective": "wide", "dof": "off",
		"garrisons": FC_BRIDGES_GARRISONS, "smoke_barrages": FC_BRIDGES_SMOKE,
		"start_s": 1.0, "seconds": 55.0, "pre_roll_s": 1.0,
		"camera": [{"t": 0.0, "at": Vector2(-120, -120), "dist": 250.0, "yaw": 0.0, "pitch": 45.0}],
	},
	# Cut 1 (Hook, 4.0 s): Unobstructed ESE courtyard view right onto Soviet T-34-85 #0 behind B2 North Steel Arch —
	# Tiger I destroys it at 20.25 s (t=0.65 s), then ammo cook-off blasts its turret sky-high at 22.75 s (t=3.15 s)!
	"fc_bridges_01_hook_turret": {
		"map": "factory_city", "scene": "factory_city_bridges", "seed": 42, "daytime": "morning", "weather": "clear",
		"aspect": "9:16", "perspective": "wide", "dof": "off",
		"garrisons": FC_BRIDGES_GARRISONS, "smoke_barrages": FC_BRIDGES_SMOKE,
		"start_s": 19.6, "seconds": 4.0, "pre_roll_s": 10.0,
		"stills": [0.7, 2.0, 3.2],
		"camera": [
			{"t": 0.0, "at": Vector2(-132, -225), "dist": 52.0, "yaw": 44.0, "pitch": 36.0, "lift": 2.2, "fov": 52.0},
			{"t": 2.0, "at": Vector2(-128, -225), "dist": 46.0, "yaw": 58.0, "pitch": 33.0, "lift": 2.4, "fov": 50.0},
			{"t": 4.0, "at": Vector2(-127, -225), "dist": 42.0, "yaw": 72.0, "pitch": 30.0, "lift": 2.8, "fov": 49.0},
		],
	},
	# Cut 2 (Approach, 4.5 s): Front-lit golden sunrise dolly from the B2 bridge ramp looking straight west
	# down the brick boulevard as German infantry columns, Tiger I & Panther G advance straight toward the lens!
	"fc_bridges_02_column_march": {
		"map": "factory_city", "scene": "factory_city_bridges", "seed": 42, "daytime": "morning", "weather": "clear",
		"aspect": "9:16", "perspective": "wide", "dof": "off",
		"garrisons": FC_BRIDGES_GARRISONS, "smoke_barrages": FC_BRIDGES_SMOKE,
		"start_s": 4.0, "seconds": 4.5, "pre_roll_s": 4.0,
		"stills": [0.8, 2.4, 3.8],
		"camera": [
			{"t": 0.0, "at": Vector2(-304, -216), "dist": 54.0, "yaw": 100.0, "pitch": 18.0, "lift": 1.6, "fov": 52.0},
			{"t": 4.5, "at": Vector2(-288, -218), "dist": 42.0, "yaw": 95.0, "pitch": 16.0, "lift": 1.6, "fov": 50.0},
		],
	},
	# Cut 3 (Defender POV, 4.5 s): Reverse angle behind Soviet camouflaged ZiS-3 #0, DZOT MG bunker & T-34-76
	# on the B1 North Stone eastern bridgehead ambushing & destroying Pz IV H #0 right on the bridge (16.75 s).
	"fc_bridges_03_soviet_ambush": {
		"map": "factory_city", "scene": "factory_city_bridges", "seed": 42, "daytime": "morning", "weather": "clear",
		"aspect": "9:16", "perspective": "wide", "dof": "off",
		"garrisons": FC_BRIDGES_GARRISONS, "smoke_barrages": FC_BRIDGES_SMOKE,
		"start_s": 13.8, "seconds": 4.5, "pre_roll_s": 8.0,
		"stills": [0.9, 2.2, 3.1],
		"camera": [
			{"t": 0.0, "at": Vector2(-148, -434), "dist": 64.0, "yaw": 96.0, "pitch": 21.0, "lift": 1.8, "fov": 54.0},
			{"t": 4.5, "at": Vector2(-156, -435), "dist": 60.0, "yaw": 88.0, "pitch": 21.0, "lift": 1.8, "fov": 52.0},
		],
	},
	# Cut 4 (Steel Arch Breakthrough, 5.5 s): B5 South Steel Arch — Pz IV on the arch & Panther on the east bank
	# destroy ZiS-3 #3 (24.5 s), DZOT MG bunker #3 (27.5 s) & Maxim nest (27.75 s) as grenadiers surge across.
	"fc_bridges_04_b5_breach": {
		"map": "factory_city", "scene": "factory_city_bridges", "seed": 42, "daytime": "morning", "weather": "clear",
		"aspect": "9:16", "perspective": "wide", "dof": "off",
		"garrisons": FC_BRIDGES_GARRISONS, "smoke_barrages": FC_BRIDGES_SMOKE,
		"start_s": 23.2, "seconds": 5.5, "pre_roll_s": 8.0,
		"stills": [1.3, 3.0, 4.5],
		"camera": [
			{"t": 0.0, "at": Vector2(-118, 132), "dist": 68.0, "yaw": -42.0, "pitch": 22.0, "lift": 2.2, "fov": 55.0},
			{"t": 2.8, "at": Vector2(-102, 124), "dist": 65.0, "yaw": -24.0, "pitch": 22.0, "lift": 2.2, "fov": 54.0},
			{"t": 5.5, "at": Vector2(-92, 118), "dist": 64.0, "yaw": -6.0, "pitch": 22.0, "lift": 2.2, "fov": 54.0},
		],
	},
	# Cut 5 (B6 Stone Bridge Exchange, 4.0 s): Soviet ZiS-3 #4 blows up StuG III #1 right on B6 (24.75 s),
	# then a German 81 mm mortar round directly destroys the ZiS-3 a quarter-second later (25.00 s)!
	"fc_bridges_05_b6_duel": {
		"map": "factory_city", "scene": "factory_city_bridges", "seed": 42, "daytime": "morning", "weather": "clear",
		"aspect": "9:16", "perspective": "wide", "dof": "off",
		"garrisons": FC_BRIDGES_GARRISONS, "smoke_barrages": FC_BRIDGES_SMOKE,
		"start_s": 23.2, "seconds": 4.0, "pre_roll_s": 8.0,
		"stills": [0.8, 1.7, 3.0],
		"camera": [
			{"t": 0.0, "at": Vector2(-104, 332), "dist": 62.0, "yaw": -14.0, "pitch": 24.0, "lift": 2.0, "fov": 55.0},
			{"t": 4.0, "at": Vector2(-92, 331), "dist": 54.0, "yaw": 12.0, "pitch": 21.0, "lift": 2.0, "fov": 53.0},
		],
	},
	# Cut 6 (Infantry Crossing & T-34-85 Counter-Kill, 4.8 s): Unobstructed view over the open canal —
	# German grenadiers sprint across B5 Steel Arch past Pz IV while hidden Soviet T-34-85 #1 knocks out
	# the breached Panther G (38.75 s) under 120 mm mortar fire.
	"fc_bridges_06_b5_counterkill": {
		"map": "factory_city", "scene": "factory_city_bridges", "seed": 42, "daytime": "morning", "weather": "clear",
		"aspect": "9:16", "perspective": "wide", "dof": "off",
		"garrisons": FC_BRIDGES_GARRISONS, "smoke_barrages": FC_BRIDGES_SMOKE,
		"start_s": 36.2, "seconds": 4.8, "pre_roll_s": 10.0,
		"stills": [0.8, 2.7, 4.0],
		"camera": [
			{"t": 0.0, "at": Vector2(-104, 130), "dist": 72.0, "yaw": -42.0, "pitch": 31.0, "lift": 2.0, "fov": 56.0},
			{"t": 4.8, "at": Vector2(-68, 128), "dist": 66.0, "yaw": -22.0, "pitch": 26.0, "lift": 2.0, "fov": 55.0},
		],
	},
	# Cut 7 (Grand Reveal, 5.8 s): Starts right on B3 Central Stone Bridge as IS-2 fires 122 mm (41.0 s) and
	# German mortar destroys ZiS-3 #2 (41.5 s), then cranes up & back looking EAST across the glittering canal,
	# Rathaus Clock Tower, B3 & B4 Harbor Pier bridges, cranes & sunlit industrial skyline (zero map edge!).
	"fc_bridges_07_grand_reveal": {
		"map": "factory_city", "scene": "factory_city_bridges", "seed": 42, "daytime": "morning", "weather": "clear",
		"aspect": "9:16", "perspective": "wide", "dof": "off",
		"garrisons": FC_BRIDGES_GARRISONS, "smoke_barrages": FC_BRIDGES_SMOKE,
		"start_s": 39.8, "seconds": 5.8, "pre_roll_s": 10.0,
		"stills": [1.5, 3.5, 5.2],
		"camera": [
			{"t": 0.0, "at": Vector2(-52, -155), "dist": 88.0, "yaw": -64.0, "pitch": 32.0, "lift": 2.5, "fov": 54.0},
			{"t": 2.8, "at": Vector2(-46, -110), "dist": 195.0, "yaw": -72.0, "pitch": 40.0, "lift": 1.5, "fov": 54.0},
			{"t": 5.8, "at": Vector2(-40, -65), "dist": 325.0, "yaw": -78.0, "pitch": 46.0, "lift": 0.0, "fov": 55.0, "haze": 1100.0},
		],
	},
	# Prompt 137: the landmarks viewing map beside the template
	# (`just city-landmarks-shots`).
	"survey_city_landmarks_top": {
		"map": "city_landmarks", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 1500.0, "yaw": 0.0, "pitch": 89.0, "haze": 6000.0}],
	},
	"survey_city_landmarks_oblique": {
		"map": "city_landmarks", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 60), "dist": 1150.0, "yaw": 0.0, "pitch": 42.0, "haze": 6000.0}],
	},
	"survey_city_landmarks_hall": {
		"map": "city_landmarks", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-330, -205), "dist": 300.0, "yaw": 200.0}],
	},
	"survey_city_landmarks_tower": {
		"map": "city_landmarks", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-236, -214), "dist": 150.0, "yaw": 215.0}],
	},
	"survey_city_landmarks_palace": {
		"map": "city_landmarks", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-300, 120), "dist": 280.0, "yaw": 300.0}],
	},
	"survey_city_landmarks_station": {
		"map": "city_landmarks", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(390, -40), "dist": 320.0, "yaw": 330.0}],
	},
	"survey_city_landmarks_power": {
		"map": "city_landmarks", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(390, 260), "dist": 330.0, "yaw": 20.0}],
	},
	"survey_city_landmarks_wheel": {
		"map": "city_landmarks", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(60, -192), "dist": 190.0, "yaw": 200.0}],
	},
	"survey_city_landmarks_ring": {
		"map": "city_landmarks", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(40, 130), "dist": 420.0, "yaw": 0.0}],
	},
	"survey_city_landmarks_bricks": {
		"map": "city_landmarks", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(200, 200), "dist": 170.0, "yaw": 315.0}],
	},
	"survey_city_landmarks_curves": {
		"map": "city_landmarks", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-80, 40), "dist": 200.0, "yaw": 45.0}],
	},
	# Prompt 139: the spa town viewing map beside the template
	# (`just spa-town-shots`).
	"survey_spa_town_test_top": {
		"map": "spa_town_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 1150.0, "yaw": 0.0, "pitch": 89.0, "haze": 6000.0}],
	},
	"survey_spa_town_test_oblique": {
		"map": "spa_town_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 40), "dist": 950.0, "yaw": 0.0, "pitch": 42.0, "haze": 6000.0}],
	},
	"survey_spa_town_test_castle": {
		"map": "spa_town_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-250, -40), "dist": 260.0, "yaw": 300.0}],
	},
	"survey_spa_town_test_keep": {
		"map": "spa_town_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-262, -40), "dist": 120.0, "yaw": 140.0}],
	},
	"survey_spa_town_test_gate": {
		"map": "spa_town_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-196, -50), "dist": 110.0, "yaw": 60.0}],
	},
	"survey_spa_town_test_old_town": {
		"map": "spa_town_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(20, 0), "dist": 240.0, "yaw": 20.0}],
	},
	"survey_spa_town_test_lane": {
		"map": "spa_town_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-20, 40), "dist": 110.0, "yaw": 200.0}],
	},
	"survey_spa_town_test_villas": {
		"map": "spa_town_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(250, -170), "dist": 230.0, "yaw": 330.0}],
	},
	"survey_spa_town_test_villa_close": {
		"map": "spa_town_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(230, -110), "dist": 100.0, "yaw": 10.0}],
	},
	"survey_spa_town_test_spa_house": {
		"map": "spa_town_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(230, 190), "dist": 190.0, "yaw": 180.0}],
	},
	"survey_spa_town_test_tower": {
		"map": "spa_town_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-305, -228), "dist": 140.0, "yaw": 120.0}],
	},
	# Prompt 141: the alpine town viewing map beside the template
	# (`just alpine-town-shots`): from above, oblique, the cathedral, the
	# square with its arcades, the old town, the fortress and its gate, the
	# airfield, the station and the viaduct.
	"survey_alpine_town_test_top": {
		"map": "alpine_town_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 1350.0, "yaw": 0.0, "pitch": 89.0, "haze": 6000.0}],
	},
	"survey_alpine_town_test_oblique": {
		"map": "alpine_town_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 20), "dist": 1100.0, "yaw": 0.0, "pitch": 42.0, "haze": 6000.0}],
	},
	"survey_alpine_town_test_cathedral": {
		"map": "alpine_town_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-50, 30), "dist": 210.0, "yaw": 300.0}],
	},
	"survey_alpine_town_test_square": {
		"map": "alpine_town_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(15, 30), "dist": 150.0, "yaw": 250.0}],
	},
	"survey_alpine_town_test_old_town": {
		"map": "alpine_town_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(40, -20), "dist": 300.0, "yaw": 20.0}],
	},
	"survey_alpine_town_test_arcades": {
		"map": "alpine_town_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(20, -45), "dist": 70.0, "yaw": 160.0}],
	},
	"survey_alpine_town_test_fortress": {
		"map": "alpine_town_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-330, -258), "dist": 230.0, "yaw": 60.0}],
	},
	"survey_alpine_town_test_fortress_gate": {
		"map": "alpine_town_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-278, -262), "dist": 90.0, "yaw": 80.0}],
	},
	"survey_alpine_town_test_airfield": {
		"map": "alpine_town_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-320, 230), "dist": 280.0, "yaw": 200.0}],
	},
	"survey_alpine_town_test_station": {
		"map": "alpine_town_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(330, 210), "dist": 250.0, "yaw": 160.0}],
	},
	"survey_alpine_town_test_viaduct": {
		"map": "alpine_town_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 285), "dist": 260.0, "yaw": 230.0}],
	},
	"survey_alpine_town_test_viaduct_close": {
		"map": "alpine_town_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(40, 262), "dist": 90.0, "yaw": 300.0}],
	},
	# Prompt 147: the bocage viewing map (`just bocage-test-shots`): from above,
	# oblique, the fields, a gap with its gate, the two sunken lanes, the farm and
	# the open field.
	"survey_bocage_test_top": {
		"map": "bocage_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 1080.0, "yaw": 0.0, "pitch": 89.0, "haze": 6000.0}],
	},
	"survey_bocage_test_oblique": {
		"map": "bocage_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 40), "dist": 900.0, "yaw": 0.0, "pitch": 40.0, "haze": 6000.0}],
	},
	"survey_bocage_test_fields": {
		"map": "bocage_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(120, 20), "dist": 320.0, "yaw": 20.0}],
	},
	"survey_bocage_test_gap": {
		"map": "bocage_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(85, -36), "dist": 60.0, "yaw": 200.0}],
	},
	"survey_bocage_test_lane": {
		"map": "bocage_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-250, 122), "dist": 60.0, "yaw": 95.0}],
	},
	"survey_bocage_test_lane_east": {
		"map": "bocage_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(100, -30), "dist": 120.0, "yaw": 240.0}],
	},
	"survey_bocage_test_farm": {
		"map": "bocage_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(195, -150), "dist": 160.0, "yaw": 210.0}],
	},
	"survey_bocage_test_open_field": {
		"map": "bocage_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-250, 255), "dist": 260.0, "yaw": 330.0}],
	},
	# Prompt 147: the hedgerow coast (`just hedgerow-coast-shots`): from above,
	# oblique, the west half, the beach, an exit, a bunker, the church village, the
	# abbey, the bocage and a gap, a sunken lane, a bridge, the south field, a camp.
	"survey_hedgerow_coast_top": {
		"map": "hedgerow_coast", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 8100.0, "yaw": 0.0, "pitch": 89.0, "haze": 14000.0}],
	},
	"survey_hedgerow_coast_oblique": {
		"map": "hedgerow_coast", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 300), "dist": 6300.0, "yaw": 0.0, "pitch": 40.0, "haze": 13000.0}],
	},
	"survey_hedgerow_coast_west": {
		"map": "hedgerow_coast", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-1500, 0), "dist": 3300.0, "yaw": 0.0, "pitch": 50.0, "haze": 9000.0}],
	},
	"survey_hedgerow_coast_beach": {
		"map": "hedgerow_coast", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-700, -1560), "dist": 300.0, "yaw": 160.0}],
	},
	"survey_hedgerow_coast_exit": {
		"map": "hedgerow_coast", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-1250, -1480), "dist": 160.0, "yaw": 200.0}],
	},
	"survey_hedgerow_coast_bunker": {
		"map": "hedgerow_coast", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-1000, -1470), "dist": 110.0, "yaw": 150.0}],
	},
	"survey_hedgerow_coast_church": {
		"map": "hedgerow_coast", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, -200), "dist": 330.0, "yaw": 20.0}],
	},
	"survey_hedgerow_coast_abbey": {
		"map": "hedgerow_coast", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-1500, -1000), "dist": 360.0, "yaw": 330.0}],
	},
	"survey_hedgerow_coast_bocage": {
		"map": "hedgerow_coast", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-1400, 1050), "dist": 420.0, "yaw": 30.0}],
	},
	"survey_hedgerow_coast_gap": {
		"map": "hedgerow_coast", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-1400, 1050), "dist": 150.0, "yaw": 60.0}],
	},
	"survey_hedgerow_coast_lane": {
		"map": "hedgerow_coast", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-1000, -600), "dist": 110.0, "yaw": 300.0}],
	},
	"survey_hedgerow_coast_bridge": {
		"map": "hedgerow_coast", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-1720, 130), "dist": 220.0, "yaw": 250.0}],
	},
	"survey_hedgerow_coast_south_field": {
		"map": "hedgerow_coast", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 250), "dist": 520.0, "yaw": 0.0}],
	},
	"survey_hedgerow_coast_camp": {
		"map": "hedgerow_coast", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-2750, 560), "dist": 260.0, "yaw": 90.0}],
	},
	# Prompt 144: the southern city viewing map beside the template
	# (`just south-city-shots`): from above, oblique, the stadium, its gate and
	# field, the avenue, the blocks and a street, the palazzo, the palazzine,
	# the hall, the sports grounds and the round square.
	"survey_south_city_test_top": {
		"map": "south_city_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 1100.0, "yaw": 0.0, "pitch": 89.0, "haze": 6000.0}],
	},
	"survey_south_city_test_oblique": {
		"map": "south_city_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 20), "dist": 950.0, "yaw": 0.0, "pitch": 42.0, "haze": 6000.0}],
	},
	"survey_south_city_test_stadium": {
		"map": "south_city_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-300, -190), "dist": 380.0, "yaw": 30.0}],
	},
	"survey_south_city_test_stadium_gate": {
		"map": "south_city_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-165, -190), "dist": 110.0, "yaw": 70.0}],
	},
	"survey_south_city_test_stadium_field": {
		"map": "south_city_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-300, -170), "dist": 150.0, "yaw": 340.0}],
	},
	"survey_south_city_test_avenue": {
		"map": "south_city_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-60, -150), "dist": 200.0, "yaw": 200.0}],
	},
	"survey_south_city_test_blocks": {
		"map": "south_city_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(100, -200), "dist": 260.0, "yaw": 20.0}],
	},
	"survey_south_city_test_block_street": {
		"map": "south_city_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(170, -130), "dist": 80.0, "yaw": 120.0}],
	},
	"survey_south_city_test_palazzo": {
		"map": "south_city_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(330, -200), "dist": 220.0, "yaw": 330.0}],
	},
	"survey_south_city_test_palazzine": {
		"map": "south_city_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(230, 200), "dist": 300.0, "yaw": 15.0}],
	},
	"survey_south_city_test_palazzine_close": {
		"map": "south_city_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(260, 166), "dist": 90.0, "yaw": 60.0}],
	},
	"survey_south_city_test_hall": {
		"map": "south_city_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-300, -50), "dist": 160.0, "yaw": 30.0}],
	},
	"survey_south_city_test_sports": {
		"map": "south_city_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-290, 230), "dist": 300.0, "yaw": 20.0}],
	},
	"survey_south_city_test_rondell": {
		"map": "south_city_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-60, 0), "dist": 110.0, "yaw": 45.0}],
	},
	# Prompt 142: the alpine city map beside the template (`just alpine-city-shots`):
	# from above, oblique, the fortress hill with its serpentine and gate, the old town
	# and the cathedral, the middle bridges, the station, the airfield, the two viaducts,
	# the north-west mountains, the south pass, the north strip, the west, the parks.
	"survey_alpine_city_top": {
		"map": "alpine_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 5400.0, "yaw": 0.0, "pitch": 89.0, "haze": 10000.0}],
	},
	"survey_alpine_city_oblique": {
		"map": "alpine_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 300), "dist": 4300.0, "yaw": 0.0, "pitch": 40.0, "haze": 9000.0}],
	},
	"survey_alpine_city_fortress": {
		"map": "alpine_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-190, -930), "dist": 1150.0, "yaw": 0.0, "pitch": 42.0, "haze": 6000.0}],
	},
	"survey_alpine_city_serpentine": {
		"map": "alpine_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-420, -980), "dist": 430.0, "yaw": 250.0}],
	},
	"survey_alpine_city_fortress_gate": {
		"map": "alpine_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-270, -1010), "dist": 200.0, "yaw": 80.0}],
	},
	"survey_alpine_city_old_town": {
		"map": "alpine_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(480, -60), "dist": 1000.0, "yaw": 330.0, "pitch": 45.0, "haze": 6000.0}],
	},
	"survey_alpine_city_cathedral": {
		"map": "alpine_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(420, 20), "dist": 320.0, "yaw": 290.0}],
	},
	"survey_alpine_city_bridges": {
		"map": "alpine_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(80, -230), "dist": 1300.0, "yaw": 300.0, "pitch": 45.0, "haze": 6000.0}],
	},
	"survey_alpine_city_station": {
		"map": "alpine_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(1120, -100), "dist": 1000.0, "yaw": 20.0, "pitch": 45.0, "haze": 6000.0}],
	},
	"survey_alpine_city_airfield": {
		"map": "alpine_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-1000, -180), "dist": 1300.0, "yaw": 0.0, "pitch": 42.0, "haze": 6000.0}],
	},
	"survey_alpine_city_viaduct": {
		"map": "alpine_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(626, 846), "dist": 420.0, "yaw": 200.0}],
	},
	"survey_alpine_city_viaduct_east": {
		"map": "alpine_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(1600, 410), "dist": 520.0, "yaw": 200.0}],
	},
	"survey_alpine_city_mountains": {
		"map": "alpine_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-1450, -850), "dist": 1700.0, "yaw": 140.0, "pitch": 30.0, "haze": 8000.0}],
	},
	"survey_alpine_city_south": {
		"map": "alpine_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(250, 900), "dist": 1500.0, "yaw": 180.0, "pitch": 32.0, "haze": 8000.0}],
	},
	"survey_alpine_city_north_strip": {
		"map": "alpine_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(1250, -1000), "dist": 1000.0, "yaw": 0.0, "pitch": 45.0, "haze": 6000.0}],
	},
	"survey_alpine_city_west": {
		"map": "alpine_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-1550, 150), "dist": 1000.0, "yaw": 0.0, "pitch": 45.0, "haze": 6000.0}],
	},
	"survey_alpine_city_south_west": {
		"map": "alpine_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-1250, 470), "dist": 460.0, "yaw": 0.0}],
	},
	"survey_alpine_city_bend_park": {
		"map": "alpine_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(800, -630), "dist": 460.0, "yaw": 0.0}],
	},
	"survey_alpine_city_south_park": {
		"map": "alpine_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(470, 630), "dist": 460.0, "yaw": 0.0}],
	},
	"survey_alpine_city_west_park": {
		"map": "alpine_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-370, -540), "dist": 460.0, "yaw": 0.0}],
	},
	# Prompt 146: the red canyon map beside the template (`just red-canyon-shots`):
	# from above, oblique, the island mountain, the fork, the north bridge, the
	# confluence with the falls, the south bridge's narrows, the floor, a
	# terrace, the walls, a camp, a ruin table, the mine, the works, the summit,
	# the west and the east upland.
	"survey_red_canyon_top": {
		"map": "red_canyon", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 7600.0, "yaw": 0.0, "pitch": 89.0, "haze": 14000.0}],
	},
	"survey_red_canyon_oblique": {
		"map": "red_canyon", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 400), "dist": 6200.0, "yaw": 0.0, "pitch": 38.0, "haze": 12000.0}],
	},
	"survey_red_canyon_island": {
		"map": "red_canyon", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(250, -250), "dist": 1900.0, "yaw": 0.0, "pitch": 45.0, "haze": 7000.0}],
	},
	"survey_red_canyon_fork": {
		"map": "red_canyon", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(190, -900), "dist": 1000.0, "yaw": 20.0, "pitch": 38.0, "haze": 5000.0}],
	},
	"survey_red_canyon_north_bridge": {
		"map": "red_canyon", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(42, -1440), "dist": 650.0, "yaw": 340.0, "pitch": 28.0, "haze": 4000.0}],
	},
	"survey_red_canyon_confluence": {
		"map": "red_canyon", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(30, 540), "dist": 650.0, "yaw": 330.0, "pitch": 32.0, "haze": 4000.0}],
	},
	"survey_red_canyon_south": {
		"map": "red_canyon", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-260, 1350), "dist": 1500.0, "yaw": 0.0, "pitch": 42.0, "haze": 6000.0}],
	},
	"survey_red_canyon_narrows": {
		"map": "red_canyon", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-300, 1100), "dist": 500.0, "yaw": 20.0, "pitch": 22.0, "haze": 3000.0}],
	},
	"survey_red_canyon_floor": {
		"map": "red_canyon", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(140, -1150), "dist": 320.0, "yaw": 200.0}],
	},
	"survey_red_canyon_terrace": {
		"map": "red_canyon", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-520, -470), "dist": 380.0, "yaw": 120.0}],
	},
	"survey_red_canyon_walls": {
		"map": "red_canyon", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(60, -1250), "dist": 420.0, "yaw": 250.0, "pitch": 18.0, "haze": 3000.0}],
	},
	"survey_red_canyon_camp": {
		"map": "red_canyon", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-2650, 260), "dist": 520.0, "yaw": 0.0}],
	},
	"survey_red_canyon_ruin": {
		"map": "red_canyon", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-790, -940), "dist": 520.0, "yaw": 0.0}],
	},
	"survey_red_canyon_mine": {
		"map": "red_canyon", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-1200, -100), "dist": 520.0, "yaw": 0.0}],
	},
	"survey_red_canyon_works": {
		"map": "red_canyon", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(1820, -80), "dist": 520.0, "yaw": 0.0}],
	},
	"survey_red_canyon_summit": {
		"map": "red_canyon", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(250, -430), "dist": 620.0, "yaw": 0.0}],
	},
	"survey_red_canyon_west": {
		"map": "red_canyon", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-1900, 0), "dist": 2600.0, "yaw": 0.0, "pitch": 50.0, "haze": 8000.0}],
	},
	"survey_red_canyon_east": {
		"map": "red_canyon", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(1900, 0), "dist": 2600.0, "yaw": 0.0, "pitch": 50.0, "haze": 8000.0}],
	},
	# Prompt 149: the height steps map (`just height-steps-shots`): from above,
	# oblique, the three levels from the valley, the west half, the summit, its
	# serpentine, the west plateau and its serpentine, the village, the source
	# waterfall, the mine, both portals of the west tunnel and the two west camps.
	"survey_height_steps_top": {
		"map": "height_steps", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 2100.0, "yaw": 0.0, "pitch": 89.0, "haze": 6000.0}],
	},
	"survey_height_steps_oblique": {
		"map": "height_steps", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 120), "dist": 1250.0, "yaw": 0.0, "pitch": 38.0, "haze": 6000.0}],
	},
	"survey_height_steps_levels": {
		"map": "height_steps", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, -170), "dist": 760.0, "yaw": 0.0, "pitch": 22.0, "haze": 5000.0}],
	},
	"survey_height_steps_west": {
		"map": "height_steps", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-300, -60), "dist": 700.0, "yaw": 300.0, "pitch": 34.0, "haze": 4000.0}],
	},
	"survey_height_steps_summit": {
		"map": "height_steps", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, -370), "dist": 520.0, "yaw": 0.0}],
	},
	"survey_height_steps_serpentine": {
		"map": "height_steps", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-170, -365), "dist": 420.0, "yaw": 270.0, "pitch": 34.0, "haze": 3000.0}],
	},
	"survey_height_steps_plateau": {
		"map": "height_steps", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-320, -105), "dist": 520.0, "yaw": 0.0}],
	},
	"survey_height_steps_plateau_serpentine": {
		"map": "height_steps", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-240, -20), "dist": 360.0, "yaw": 0.0}],
	},
	"survey_height_steps_village": {
		"map": "height_steps", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 10), "dist": 420.0, "yaw": 0.0}],
	},
	"survey_height_steps_waterfall": {
		"map": "height_steps", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, -262), "dist": 260.0, "yaw": 0.0, "pitch": 22.0, "haze": 2000.0}],
	},
	"survey_height_steps_mine": {
		"map": "height_steps", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 250), "dist": 420.0, "yaw": 0.0}],
	},
	"survey_height_steps_tunnel": {
		"map": "height_steps", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-466, 70), "dist": 200.0, "yaw": 0.0, "pitch": 26.0, "haze": 2000.0}],
	},
	"survey_height_steps_portal_north": {
		"map": "height_steps", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-230, -250), "dist": 200.0, "yaw": 180.0, "pitch": 26.0, "haze": 2000.0}],
	},
	"survey_height_steps_camp_nw": {
		"map": "height_steps", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-470, -340), "dist": 420.0, "yaw": 0.0}],
	},
	"survey_height_steps_camp_sw": {
		"map": "height_steps", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-470, 300), "dist": 420.0, "yaw": 0.0}],
	},
	# Prompt 150: the snow pass map beside the template (`just snow-pass-shots`):
	# from above, oblique, the basin, the gorge, both viaducts, the falls, the
	# fortress, the monastery, the mountain and the weather house, the west and
	# the east pass, two tunnel portals, the west and the east half, the lower
	# valley in the south-west, the works and a camp.
	"survey_snow_pass_top": {
		"map": "snow_pass", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 7600.0, "yaw": 0.0, "pitch": 89.0, "haze": 14000.0}],
	},
	"survey_snow_pass_oblique": {
		"map": "snow_pass", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 450), "dist": 6200.0, "yaw": 0.0, "pitch": 38.0, "haze": 12000.0}],
	},
	"survey_snow_pass_basin": {
		"map": "snow_pass", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-60, 40), "dist": 1700.0, "yaw": 0.0, "pitch": 40.0, "haze": 7000.0}],
	},
	"survey_snow_pass_gorge": {
		"map": "snow_pass", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(900, -150), "dist": 1100.0, "yaw": 340.0, "pitch": 30.0, "haze": 5000.0}],
	},
	"survey_snow_pass_north_viaduct": {
		"map": "snow_pass", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(960, -470), "dist": 520.0, "yaw": 20.0, "pitch": 24.0, "haze": 3000.0}],
	},
	"survey_snow_pass_south_viaduct": {
		"map": "snow_pass", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(730, 260), "dist": 520.0, "yaw": 340.0, "pitch": 24.0, "haze": 3000.0}],
	},
	"survey_snow_pass_falls": {
		"map": "snow_pass", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(1020, -760), "dist": 420.0, "yaw": 300.0, "pitch": 20.0, "haze": 3000.0}],
	},
	"survey_snow_pass_fortress": {
		"map": "snow_pass", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-110, 775), "dist": 620.0, "yaw": 0.0}],
	},
	"survey_snow_pass_monastery": {
		"map": "snow_pass", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-20, -1470), "dist": 620.0, "yaw": 0.0}],
	},
	"survey_snow_pass_mountain_house": {
		"map": "snow_pass", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-1390, -680), "dist": 620.0, "yaw": 0.0}],
	},
	"survey_snow_pass_weather_house": {
		"map": "snow_pass", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(1600, -860), "dist": 620.0, "yaw": 0.0}],
	},
	"survey_snow_pass_west_pass": {
		"map": "snow_pass", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-1650, -690), "dist": 1000.0, "yaw": 0.0, "pitch": 38.0, "haze": 5000.0}],
	},
	"survey_snow_pass_east_pass": {
		"map": "snow_pass", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(1800, -920), "dist": 1000.0, "yaw": 0.0, "pitch": 38.0, "haze": 5000.0}],
	},
	"survey_snow_pass_west_tunnel": {
		"map": "snow_pass", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-2060, -240), "dist": 260.0, "yaw": 90.0, "pitch": 22.0, "haze": 2000.0}],
	},
	"survey_snow_pass_north_tunnel": {
		"map": "snow_pass", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(500, -690), "dist": 260.0, "yaw": 270.0, "pitch": 22.0, "haze": 2000.0}],
	},
	"survey_snow_pass_west": {
		"map": "snow_pass", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-1900, 0), "dist": 2600.0, "yaw": 0.0, "pitch": 50.0, "haze": 8000.0}],
	},
	"survey_snow_pass_east": {
		"map": "snow_pass", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(1900, 0), "dist": 2600.0, "yaw": 0.0, "pitch": 50.0, "haze": 8000.0}],
	},
	"survey_snow_pass_lower": {
		"map": "snow_pass", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-1150, 1150), "dist": 1300.0, "yaw": 0.0, "pitch": 40.0, "haze": 6000.0}],
	},
	"survey_snow_pass_works": {
		"map": "snow_pass", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(1910, 210), "dist": 620.0, "yaw": 0.0}],
	},
	"survey_snow_pass_camp": {
		"map": "snow_pass", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-2660, 420), "dist": 520.0, "yaw": 0.0}],
	},
	# Prompt 151: the polder building blocks on `canal_test` (`just canal-test-shots`):
	# from above, oblique, along the canal between its dikes (the dike in
	# section), the polder strips with their ditches, a bridge in the game's
	# camera, the reed corner.
	"survey_canal_test_top": {
		"map": "canal_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 1000.0, "yaw": 0.0, "pitch": 89.0, "haze": 6000.0}],
	},
	"survey_canal_test_oblique": {
		"map": "canal_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 20), "dist": 620.0, "yaw": 0.0, "pitch": 34.0, "haze": 5000.0}],
	},
	"survey_canal_test_section": {
		"map": "canal_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-90, 0), "dist": 120.0, "yaw": 90.0, "pitch": 9.0, "haze": 3000.0}],
	},
	"survey_canal_test_dike": {
		"map": "canal_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-60, -40), "dist": 150.0, "yaw": 300.0, "pitch": 24.0, "haze": 3000.0}],
	},
	"survey_canal_test_polder": {
		"map": "canal_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-260, -150), "dist": 330.0, "yaw": 20.0, "pitch": 38.0, "haze": 4000.0}],
	},
	"survey_canal_test_bridge": {
		"map": "canal_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-199, 0), "dist": 260.0, "yaw": 0.0}],
	},
	"survey_canal_test_lock": {
		"map": "canal_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(1, 0), "dist": 110.0, "yaw": 30.0, "pitch": 30.0, "haze": 3000.0}],
	},
	"survey_canal_test_weir": {
		"map": "canal_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-300, 199), "dist": 100.0, "yaw": 330.0, "pitch": 30.0, "haze": 3000.0}],
	},
	"survey_canal_test_reeds": {
		"map": "canal_test", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(330, 215), "dist": 180.0, "yaw": 330.0, "pitch": 30.0, "haze": 3000.0}],
	},
	# Prompt 151: the small polder map beside the template (`just polder-small-shots`):
	# from above, oblique, the town, the west half, the west bridge, the lock,
	# the weir, the polder, the farm, the windmill, along the dike, the reed
	# corner, the game camera over the town; the bridge test (scene
	# `polder_bridge`) before and after the bridge fell.
	"survey_polder_small_top": {
		"map": "polder_small", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 1700.0, "yaw": 0.0, "pitch": 89.0, "haze": 6000.0}],
	},
	"survey_polder_small_oblique": {
		"map": "polder_small", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 60), "dist": 1150.0, "yaw": 0.0, "pitch": 40.0, "haze": 6000.0}],
	},
	"survey_polder_small_town": {
		"map": "polder_small", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 330.0, "yaw": 20.0, "pitch": 36.0, "haze": 4000.0}],
	},
	"survey_polder_small_west": {
		"map": "polder_small", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-260, 0), "dist": 700.0, "yaw": 270.0, "pitch": 36.0, "haze": 5000.0}],
	},
	"survey_polder_small_bridge": {
		"map": "polder_small", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-175, 1), "dist": 160.0, "yaw": 300.0, "pitch": 28.0, "haze": 3000.0}],
	},
	"survey_polder_small_lock": {
		"map": "polder_small", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(1, -331), "dist": 140.0, "yaw": 20.0, "pitch": 30.0, "haze": 3000.0}],
	},
	"survey_polder_small_weir": {
		"map": "polder_small", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(1, 329), "dist": 140.0, "yaw": 200.0, "pitch": 30.0, "haze": 3000.0}],
	},
	"survey_polder_small_polder": {
		"map": "polder_small", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-330, -200), "dist": 380.0, "yaw": 330.0, "pitch": 34.0, "haze": 4000.0}],
	},
	"survey_polder_small_farm": {
		"map": "polder_small", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-330, -250), "dist": 160.0, "yaw": 30.0, "pitch": 30.0, "haze": 3000.0}],
	},
	"survey_polder_small_mill": {
		"map": "polder_small", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-300, 206), "dist": 150.0, "yaw": 300.0, "pitch": 22.0, "haze": 3000.0}],
	},
	"survey_polder_small_dike": {
		"map": "polder_small", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-30, -180), "dist": 220.0, "yaw": 160.0, "pitch": 14.0, "haze": 3000.0}],
	},
	"survey_polder_small_reeds": {
		"map": "polder_small", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-430, 430), "dist": 200.0, "yaw": 315.0, "pitch": 30.0, "haze": 3000.0}],
	},
	"survey_polder_small_mill_turn": {
		"map": "polder_small", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 3.0, "stills": [0.5, 2.0],
		"camera": [{"t": 0.0, "at": Vector2(-300, 206), "dist": 70.0, "yaw": 270.0, "pitch": 10.0, "lift": 12.0, "haze": 3000.0}],
	},
	"survey_polder_small_game": {
		"map": "polder_small", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-80, 0), "dist": 420.0, "yaw": 0.0}],
	},
	"survey_polder_small_bridge_before": {
		"map": "polder_small", "scene": "polder_bridge", "seed": 3, "daytime": "day", "weather": "clear", "hud": true,
		"start_s": 13.0, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-235, 5), "dist": 230.0, "yaw": 0.0, "pitch": 52.0, "haze": 3000.0}],
	},
	"survey_polder_small_bridge_after": {
		"map": "polder_small", "scene": "polder_bridge", "seed": 3, "daytime": "day", "weather": "clear", "hud": true,
		"start_s": 40.0, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-235, 5), "dist": 230.0, "yaw": 0.0, "pitch": 52.0, "haze": 3000.0}],
	},
	# Prompt 152: the medium polder map beside the template (`just polder-medium-shots`):
	# from above, oblique, the town, the west half, the north polder, the bridges, lock
	# and weir, a village, a farm, a windmill, along the dike, a reed corner, the polder
	# and the game camera over the town.
	"survey_polder_medium_top": {
		"map": "polder_medium", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 3400.0, "yaw": 0.0, "pitch": 89.0, "haze": 9000.0}],
	},
	"survey_polder_medium_oblique": {
		"map": "polder_medium", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 120), "dist": 2300.0, "yaw": 0.0, "pitch": 40.0, "haze": 9000.0}],
	},
	"survey_polder_medium_town": {
		"map": "polder_medium", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 640.0, "yaw": 20.0, "pitch": 38.0, "haze": 5000.0}],
	},
	"survey_polder_medium_west": {
		"map": "polder_medium", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-520, 0), "dist": 1350.0, "yaw": 270.0, "pitch": 36.0, "haze": 7000.0}],
	},
	"survey_polder_medium_north": {
		"map": "polder_medium", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-450, -600), "dist": 1000.0, "yaw": 330.0, "pitch": 36.0, "haze": 6000.0}],
	},
	"survey_polder_medium_bridge_nw": {
		"map": "polder_medium", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-297, -131), "dist": 190.0, "yaw": 300.0, "pitch": 28.0, "haze": 3000.0}],
	},
	"survey_polder_medium_bridge_n": {
		"map": "polder_medium", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(1, -519), "dist": 220.0, "yaw": 20.0, "pitch": 30.0, "haze": 3000.0}],
	},
	"survey_polder_medium_lock": {
		"map": "polder_medium", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(1, -851), "dist": 160.0, "yaw": 20.0, "pitch": 30.0, "haze": 3000.0}],
	},
	"survey_polder_medium_weir": {
		"map": "polder_medium", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(1, 849), "dist": 160.0, "yaw": 200.0, "pitch": 30.0, "haze": 3000.0}],
	},
	"survey_polder_medium_cross_stone": {
		"map": "polder_medium", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-519, 20), "dist": 190.0, "yaw": 300.0, "pitch": 30.0, "haze": 3000.0}],
	},
	"survey_polder_medium_cross_wood": {
		"map": "polder_medium", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-819, 45), "dist": 150.0, "yaw": 300.0, "pitch": 30.0, "haze": 3000.0}],
	},
	"survey_polder_medium_island_wood": {
		"map": "polder_medium", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-75, -298), "dist": 160.0, "yaw": 330.0, "pitch": 30.0, "haze": 3000.0}],
	},
	"survey_polder_medium_village": {
		"map": "polder_medium", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-560, -480), "dist": 300.0, "yaw": 30.0, "pitch": 34.0, "haze": 4000.0}],
	},
	"survey_polder_medium_farm": {
		"map": "polder_medium", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-380, -235), "dist": 200.0, "yaw": 30.0, "pitch": 30.0, "haze": 3000.0}],
	},
	"survey_polder_medium_mill": {
		"map": "polder_medium", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-700, -72), "dist": 170.0, "yaw": 300.0, "pitch": 22.0, "haze": 3000.0}],
	},
	"survey_polder_medium_dike": {
		"map": "polder_medium", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-32, -700), "dist": 260.0, "yaw": 160.0, "pitch": 14.0, "haze": 3000.0}],
	},
	"survey_polder_medium_reeds": {
		"map": "polder_medium", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-930, -930), "dist": 220.0, "yaw": 315.0, "pitch": 30.0, "haze": 3000.0}],
	},
	"survey_polder_medium_polder": {
		"map": "polder_medium", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-700, 650), "dist": 520.0, "yaw": 330.0, "pitch": 34.0, "haze": 4000.0}],
	},
	"survey_polder_medium_game": {
		"map": "polder_medium", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-120, 0), "dist": 420.0, "yaw": 0.0}],
	},
	# Prompt 152: the large polder map beside the template (`just polder-large-shots`):
	# from above, oblique, the fortress, the west half, the north and south polders, the
	# works, the lock works, the gate, a bastion, a postern, a main canal bridge, the cross
	# canal's bridges, a village, the windmill row, the old dike line, the middle field and
	# the game camera over the fortress.
	"survey_polder_large_top": {
		"map": "polder_large", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 6800.0, "yaw": 0.0, "pitch": 89.0, "haze": 16000.0}],
	},
	"survey_polder_large_oblique": {
		"map": "polder_large", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 250), "dist": 4600.0, "yaw": 0.0, "pitch": 40.0, "haze": 16000.0}],
	},
	"survey_polder_large_fortress": {
		"map": "polder_large", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 1250.0, "yaw": 20.0, "pitch": 40.0, "haze": 7000.0}],
	},
	"survey_polder_large_west": {
		"map": "polder_large", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-1000, 0), "dist": 2700.0, "yaw": 270.0, "pitch": 36.0, "haze": 12000.0}],
	},
	"survey_polder_large_north": {
		"map": "polder_large", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-900, -1300), "dist": 1700.0, "yaw": 330.0, "pitch": 36.0, "haze": 9000.0}],
	},
	"survey_polder_large_south": {
		"map": "polder_large", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-600, 1350), "dist": 1700.0, "yaw": 210.0, "pitch": 36.0, "haze": 9000.0}],
	},
	"survey_polder_large_works": {
		"map": "polder_large", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, -1520), "dist": 520.0, "yaw": 20.0, "pitch": 32.0, "haze": 5000.0}],
	},
	"survey_polder_large_lock_works": {
		"map": "polder_large", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 1560), "dist": 620.0, "yaw": 200.0, "pitch": 34.0, "haze": 5000.0}],
	},
	"survey_polder_large_gate": {
		"map": "polder_large", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-359, 1), "dist": 260.0, "yaw": 300.0, "pitch": 30.0, "haze": 3000.0}],
	},
	"survey_polder_large_bastion": {
		"map": "polder_large", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-345, -200), "dist": 320.0, "yaw": 300.0, "pitch": 32.0, "haze": 3000.0}],
	},
	"survey_polder_large_postern": {
		"map": "polder_large", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-179, -312), "dist": 220.0, "yaw": 330.0, "pitch": 30.0, "haze": 3000.0}],
	},
	"survey_polder_large_bridge_main": {
		"map": "polder_large", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(1, -651), "dist": 240.0, "yaw": 20.0, "pitch": 30.0, "haze": 3000.0}],
	},
	"survey_polder_large_cross_stone": {
		"map": "polder_large", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-699, -922), "dist": 200.0, "yaw": 300.0, "pitch": 30.0, "haze": 3000.0}],
	},
	"survey_polder_large_cross_wood": {
		"map": "polder_large", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-1499, -958), "dist": 170.0, "yaw": 300.0, "pitch": 30.0, "haze": 3000.0}],
	},
	"survey_polder_large_village": {
		"map": "polder_large", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-1320, -1330), "dist": 380.0, "yaw": 30.0, "pitch": 34.0, "haze": 4000.0}],
	},
	"survey_polder_large_mills": {
		"map": "polder_large", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-1100, 812), "dist": 360.0, "yaw": 200.0, "pitch": 24.0, "haze": 4000.0}],
	},
	"survey_polder_large_inner_dike": {
		"map": "polder_large", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-1100, 250), "dist": 420.0, "yaw": 300.0, "pitch": 20.0, "haze": 4000.0}],
	},
	"survey_polder_large_field": {
		"map": "polder_large", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-770, 30), "dist": 900.0, "yaw": 270.0, "pitch": 34.0, "haze": 6000.0}],
	},
	"survey_polder_large_bridge_before": {
		"map": "polder_large", "scene": "polder_large_bridge", "seed": 3, "daytime": "day", "weather": "clear", "hud": true,
		"start_s": 6.0, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-150, -600), "dist": 330.0, "yaw": 0.0, "pitch": 58.0, "haze": 5000.0}],
	},
	"survey_polder_large_bridge_after": {
		"map": "polder_large", "scene": "polder_large_bridge", "seed": 3, "daytime": "day", "weather": "clear", "hud": true,
		"start_s": 25.0, "seconds": 36.0, "stills": [0.5, 35.0],
		"camera": [{"t": 0.0, "at": Vector2(-60, -560), "dist": 1250.0, "yaw": 0.0, "pitch": 72.0, "haze": 7000.0}],
	},
	"survey_polder_large_game": {
		"map": "polder_large", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-300, 0), "dist": 420.0, "yaw": 0.0}],
	},
	# Prompt 145: the ochre city map beside the template (`just ochre-city-shots`):
	# from above, oblique, the inner city with the rondel and the axis bridge, the stadium,
	# the park hill, the S-loop, the south-east quarter of palazzine, the north, north-west
	# and south-west quarters, the south bridge, a camp and the sports grounds.
	"survey_ochre_city_top": {
		"map": "ochre_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 7600.0, "yaw": 0.0, "pitch": 89.0, "haze": 14000.0}],
	},
	"survey_ochre_city_oblique": {
		"map": "ochre_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 450), "dist": 6200.0, "yaw": 0.0, "pitch": 40.0, "haze": 13000.0}],
	},
	"survey_ochre_city_inner_city": {
		"map": "ochre_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-520, 300), "dist": 1600.0, "yaw": 0.0, "pitch": 45.0, "haze": 7000.0}],
	},
	"survey_ochre_city_rondel": {
		"map": "ochre_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-240, 230), "dist": 420.0, "yaw": 0.0}],
	},
	"survey_ochre_city_axis_bridge": {
		"map": "ochre_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-119, -620), "dist": 480.0, "yaw": 180.0}],
	},
	"survey_ochre_city_stadium": {
		"map": "ochre_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-1950, -330), "dist": 1150.0, "yaw": 0.0, "pitch": 45.0, "haze": 6000.0}],
	},
	"survey_ochre_city_park_hill": {
		"map": "ochre_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(640, 80), "dist": 950.0, "yaw": 0.0, "pitch": 45.0, "haze": 6000.0}],
	},
	"survey_ochre_city_loop": {
		"map": "ochre_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(1300, -650), "dist": 1500.0, "yaw": 0.0, "pitch": 45.0, "haze": 7000.0}],
	},
	"survey_ochre_city_south_east": {
		"map": "ochre_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(1500, 850), "dist": 1600.0, "yaw": 0.0, "pitch": 45.0, "haze": 7000.0}],
	},
	"survey_ochre_city_palazzine": {
		"map": "ochre_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(1250, 820), "dist": 320.0, "yaw": 30.0}],
	},
	"survey_ochre_city_north": {
		"map": "ochre_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, -1300), "dist": 1600.0, "yaw": 0.0, "pitch": 45.0, "haze": 7000.0}],
	},
	"survey_ochre_city_north_west": {
		"map": "ochre_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-1600, -900), "dist": 1500.0, "yaw": 0.0, "pitch": 45.0, "haze": 7000.0}],
	},
	"survey_ochre_city_south_west": {
		"map": "ochre_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-1500, 1300), "dist": 1500.0, "yaw": 0.0, "pitch": 45.0, "haze": 7000.0}],
	},
	"survey_ochre_city_south_bridge": {
		"map": "ochre_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-360, 1541), "dist": 520.0, "yaw": 0.0}],
	},
	"survey_ochre_city_camp": {
		"map": "ochre_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-2600, -790), "dist": 420.0, "yaw": 270.0, "pitch": 40.0, "haze": 3000.0}],
	},
	"survey_ochre_city_sports": {
		"map": "ochre_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(1760, -830), "dist": 700.0, "yaw": 0.0, "pitch": 45.0, "haze": 5000.0}],
	},
	# Prompt 140: the taunus fever map beside the template
	# (`just taunus-fever-shots`): from above, oblique, the mountain with the
	# serpentine and its summit, the castle hill and its gate, the rock ridge,
	# the meadow valley, market and old town, spa quarter, station, the villa
	# quarters south, north and east, the street village.
	"survey_taunus_fever_top": {
		"map": "taunus_fever", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 4800.0, "yaw": 0.0, "pitch": 89.0, "haze": 9000.0}],
	},
	"survey_taunus_fever_oblique": {
		"map": "taunus_fever", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 250), "dist": 3600.0, "yaw": 0.0, "pitch": 40.0, "haze": 8000.0}],
	},
	"survey_taunus_fever_mountain": {
		"map": "taunus_fever", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-640, -760), "dist": 1250.0, "yaw": 0.0, "pitch": 48.0, "haze": 6000.0}],
	},
	"survey_taunus_fever_serpentine": {
		"map": "taunus_fever", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-985, -800), "dist": 420.0, "yaw": 20.0}],
	},
	"survey_taunus_fever_summit": {
		"map": "taunus_fever", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-600, -955), "dist": 260.0, "yaw": 200.0}],
	},
	"survey_taunus_fever_castle": {
		"map": "taunus_fever", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-330, 10), "dist": 900.0, "yaw": 0.0, "pitch": 45.0, "haze": 6000.0}],
	},
	"survey_taunus_fever_castle_gate": {
		"map": "taunus_fever", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-260, -40), "dist": 230.0, "yaw": 300.0}],
	},
	"survey_taunus_fever_ridge": {
		"map": "taunus_fever", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(690, -560), "dist": 1000.0, "yaw": 200.0, "pitch": 42.0, "haze": 6000.0}],
	},
	"survey_taunus_fever_valley": {
		"map": "taunus_fever", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-820, 260), "dist": 1300.0, "yaw": 270.0, "pitch": 42.0, "haze": 6000.0}],
	},
	"survey_taunus_fever_market": {
		"map": "taunus_fever", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(160, 110), "dist": 380.0, "yaw": 0.0}],
	},
	"survey_taunus_fever_old_town": {
		"map": "taunus_fever", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(140, 80), "dist": 800.0, "yaw": 340.0, "pitch": 45.0, "haze": 6000.0}],
	},
	"survey_taunus_fever_spa": {
		"map": "taunus_fever", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(130, -420), "dist": 420.0, "yaw": 0.0}],
	},
	"survey_taunus_fever_station": {
		"map": "taunus_fever", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(730, 320), "dist": 420.0, "yaw": 0.0}],
	},
	"survey_taunus_fever_south": {
		"map": "taunus_fever", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(100, 560), "dist": 480.0, "yaw": 0.0}],
	},
	"survey_taunus_fever_north": {
		"map": "taunus_fever", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(300, -850), "dist": 520.0, "yaw": 0.0}],
	},
	"survey_taunus_fever_east": {
		"map": "taunus_fever", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(1250, -100), "dist": 480.0, "yaw": 0.0}],
	},
	"survey_taunus_fever_village_sw": {
		"map": "taunus_fever", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-900, 880), "dist": 480.0, "yaw": 0.0}],
	},
	# Prompt 133: the desert plateau map beside the template
	# (`just desert-plateau-shots`).
	"survey_desert_plateau_top": {
		"map": "desert_plateau", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 5600.0, "yaw": 0.0, "pitch": 89.0, "haze": 9000.0}],
	},
	"survey_desert_plateau_oblique": {
		"map": "desert_plateau", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 200), "dist": 4200.0, "yaw": 0.0, "pitch": 40.0, "haze": 9000.0}],
	},
	"survey_desert_plateau_middle": {
		"map": "desert_plateau", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(1, 1), "dist": 420.0, "yaw": 0.0}],
	},
	"survey_desert_plateau_ramp": {
		"map": "desert_plateau", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-1394, -500), "dist": 420.0, "yaw": 0.0}],
	},
	"survey_desert_plateau_wadi": {
		"map": "desert_plateau", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-214, -597), "dist": 300.0, "yaw": 0.0}],
	},
	"survey_desert_plateau_bridge": {
		"map": "desert_plateau", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-599, -278), "dist": 260.0, "yaw": 0.0}],
	},
	"survey_desert_plateau_oasis": {
		"map": "desert_plateau", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-1190, 437), "dist": 320.0, "yaw": 0.0}],
	},
	"survey_desert_plateau_fort": {
		"map": "desert_plateau", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-214, -1362), "dist": 360.0, "yaw": 0.0}],
	},
	"survey_desert_plateau_derrick": {
		"map": "desert_plateau", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-520, 565), "dist": 260.0, "yaw": 0.0}],
	},
	# Prompt 132: the meander valley map beside the template
	# (`just meander-valley-shots`).
	"survey_meander_valley_top": {
		"map": "meander_valley", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 5600.0, "yaw": 0.0, "pitch": 89.0, "haze": 9000.0}],
	},
	"survey_meander_valley_oblique": {
		"map": "meander_valley", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 200), "dist": 4200.0, "yaw": 0.0, "pitch": 40.0, "haze": 9000.0}],
	},
	"survey_meander_valley_serpentine": {
		"map": "meander_valley", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-800, -1330), "dist": 260.0, "yaw": 0.0}],
	},
	"survey_meander_valley_serpentine_2": {
		"map": "meander_valley", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-1290, -1180), "dist": 260.0, "yaw": 0.0}],
	},
	"survey_meander_valley_bridge": {
		"map": "meander_valley", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(1, 1), "dist": 300.0, "yaw": 0.0}],
	},
	"survey_meander_valley_manor": {
		"map": "meander_valley", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-350, 160), "dist": 300.0, "yaw": 0.0}],
	},
	"survey_meander_valley_loops": {
		"map": "meander_valley", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-900, 500), "dist": 700.0, "yaw": 0.0}],
	},
	"survey_meander_valley_mesa_top": {
		"map": "meander_valley", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-800, -1150), "dist": 420.0, "yaw": 0.0}],
	},
	# Prompt 131: the battery heights map beside the template
	# (`just battery-heights-shots`).
	"survey_battery_heights_top": {
		"map": "battery_heights", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 5600.0, "yaw": 0.0, "pitch": 89.0, "haze": 9000.0}],
	},
	"survey_battery_heights_oblique": {
		"map": "battery_heights", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 200), "dist": 4200.0, "yaw": 0.0, "pitch": 40.0, "haze": 9000.0}],
	},
	"survey_battery_heights_bridge": {
		"map": "battery_heights", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(1, 1), "dist": 300.0, "yaw": 0.0}],
	},
	"survey_battery_heights_north_bridge": {
		"map": "battery_heights", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(150, -1360), "dist": 300.0, "yaw": 0.0}],
	},
	"survey_battery_heights_marsh": {
		"map": "battery_heights", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(120, -700), "dist": 320.0, "yaw": 0.0}],
	},
	"survey_battery_heights_height": {
		"map": "battery_heights", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-700, -850), "dist": 360.0, "yaw": 0.0}],
	},
	"survey_battery_heights_battery": {
		"map": "battery_heights", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-800, -700), "dist": 300.0, "yaw": 0.0}],
	},
	"survey_battery_heights_camp": {
		"map": "battery_heights", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-1630, 0), "dist": 320.0, "yaw": 0.0}],
	},
	"survey_battery_heights_village": {
		"map": "battery_heights", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(702, -1648), "dist": 300.0, "yaw": 0.0}],
	},
	"survey_battery_heights_small_height": {
		"map": "battery_heights", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-1200, 1250), "dist": 320.0, "yaw": 0.0}],
	},
	# Prompt 126: the mesa desert map beside the template
	# (`just mesa-desert-shots`): from above, oblique, the centre ring, an
	# edge plateau with its step and hollow, a ramp, the sheltered hollow and
	# the north-east basin.
	"survey_mesa_desert_top": {
		"map": "mesa_desert", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 4200.0, "yaw": 0.0, "pitch": 89.0, "haze": 9000.0}],
	},
	"survey_mesa_desert_oblique": {
		"map": "mesa_desert", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 150), "dist": 2900.0, "yaw": 0.0, "pitch": 40.0, "haze": 7000.0}],
	},
	"survey_mesa_desert_ring": {
		"map": "mesa_desert", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-60, -120), "dist": 420.0, "yaw": 0.0, "pitch": 38.0, "haze": 4000.0}],
	},
	"survey_mesa_desert_plateau": {
		"map": "mesa_desert", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-80, -860), "dist": 420.0, "yaw": 0.0, "pitch": 38.0, "haze": 4000.0}],
	},
	"survey_mesa_desert_ramp": {
		"map": "mesa_desert", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(600, -940), "dist": 260.0, "yaw": 0.0, "pitch": 38.0, "haze": 4000.0}],
	},
	"survey_mesa_desert_hollow": {
		"map": "mesa_desert", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-755, -1080), "dist": 300.0, "yaw": 0.0, "pitch": 38.0, "haze": 4000.0}],
	},
	"survey_mesa_desert_basin": {
		"map": "mesa_desert", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(600, -700), "dist": 380.0, "yaw": 0.0, "pitch": 38.0, "haze": 4000.0}],
	},
	"survey_mesa_desert_east": {
		"map": "mesa_desert", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(820, -420), "dist": 380.0, "yaw": 0.0, "pitch": 38.0, "haze": 4000.0}],
	},
	# Prompt 128: the Kessel lake map beside the design drawing
	# (`just kessel-lake-shots`): from above, oblique, the rock ring with its
	# north passage, the hamlet inside, a climb, the north-west lake with its
	# fords, the north village and the north-east mountains.
	"survey_kessel_lake_top": {
		"map": "kessel_lake", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 3500.0, "yaw": 0.0, "pitch": 89.0, "haze": 9000.0}],
	},
	"survey_kessel_lake_oblique": {
		"map": "kessel_lake", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 150), "dist": 2500.0, "yaw": 0.0, "pitch": 40.0, "haze": 7000.0}],
	},
	"survey_kessel_lake_kessel": {
		"map": "kessel_lake", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, -60), "dist": 700.0, "yaw": 0.0, "pitch": 38.0, "haze": 4000.0}],
	},
	"survey_kessel_lake_hamlet": {
		"map": "kessel_lake", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 260.0, "yaw": 0.0, "pitch": 38.0, "haze": 4000.0}],
	},
	"survey_kessel_lake_climb": {
		"map": "kessel_lake", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(200, -170), "dist": 220.0, "yaw": 0.0, "pitch": 38.0, "haze": 4000.0}],
	},
	"survey_kessel_lake_lake": {
		"map": "kessel_lake", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-640, -520), "dist": 480.0, "yaw": 0.0, "pitch": 38.0, "haze": 4000.0}],
	},
	"survey_kessel_lake_village": {
		"map": "kessel_lake", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(330, -600), "dist": 420.0, "yaw": 0.0, "pitch": 38.0, "haze": 4000.0}],
	},
	"survey_kessel_lake_mountain": {
		"map": "kessel_lake", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(700, -720), "dist": 800.0, "yaw": 0.0, "pitch": 30.0, "haze": 5000.0}],
	},
	# Prompt 129: the pit hill map beside the design drawing
	# (`just pit-hill-shots`): from above, oblique, low from the side (the
	# relief), the hill, its top with the pits, a ramp, the west ridge, the
	# north mountains, the north-west lake and the west railway.
	"survey_pit_hill_top": {
		"map": "pit_hill", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 3500.0, "yaw": 0.0, "pitch": 89.0, "haze": 9000.0}],
	},
	"survey_pit_hill_oblique": {
		"map": "pit_hill", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 150), "dist": 2500.0, "yaw": 0.0, "pitch": 40.0, "haze": 7000.0}],
	},
	"survey_pit_hill_side": {
		"map": "pit_hill", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 1150.0, "yaw": 135.0, "pitch": 17.0, "haze": 6000.0}],
	},
	"survey_pit_hill_hill": {
		"map": "pit_hill", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 60), "dist": 900.0, "yaw": 20.0, "pitch": 32.0, "haze": 4000.0}],
	},
	"survey_pit_hill_kuppe": {
		"map": "pit_hill", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-10, -30), "dist": 420.0, "yaw": 20.0, "pitch": 42.0, "haze": 4000.0}],
	},
	"survey_pit_hill_ramp": {
		"map": "pit_hill", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(250, -200), "dist": 380.0, "yaw": 300.0, "pitch": 30.0, "haze": 4000.0}],
	},
	"survey_pit_hill_ridge": {
		"map": "pit_hill", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-560, 0), "dist": 600.0, "yaw": 90.0, "pitch": 28.0, "haze": 4000.0}],
	},
	"survey_pit_hill_mountain": {
		"map": "pit_hill", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(100, -760), "dist": 700.0, "yaw": 0.0, "pitch": 26.0, "haze": 5000.0}],
	},
	"survey_pit_hill_lake": {
		"map": "pit_hill", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-780, -480), "dist": 520.0, "yaw": 0.0, "pitch": 38.0, "haze": 4000.0}],
	},
	"survey_pit_hill_station": {
		"map": "pit_hill", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-860, 560), "dist": 520.0, "yaw": 0.0, "pitch": 40.0, "haze": 4000.0}],
	},
	# Prompt 130: the omega bend map beside the design drawing
	# (`just omega-bend-shots`): from above, oblique, the loop with the
	# peninsula, the peninsula village, a south bridge, a loop bridge, the
	# neck, the pond, a wood strip, the bridgehead hamlet, the north quarter
	# and the station.
	"survey_omega_bend_top": {
		"map": "omega_bend", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 3500.0, "yaw": 0.0, "pitch": 89.0, "haze": 9000.0}],
	},
	"survey_omega_bend_oblique": {
		"map": "omega_bend", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 150), "dist": 2500.0, "yaw": 0.0, "pitch": 40.0, "haze": 7000.0}],
	},
	"survey_omega_bend_loop": {
		"map": "omega_bend", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, -600), "dist": 900.0, "yaw": 0.0, "pitch": 35.0, "haze": 4000.0}],
	},
	"survey_omega_bend_village": {
		"map": "omega_bend", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, -620), "dist": 380.0, "yaw": 20.0, "pitch": 38.0, "haze": 4000.0}],
	},
	"survey_omega_bend_bridge": {
		"map": "omega_bend", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-711, -179), "dist": 380.0, "yaw": 60.0, "pitch": 28.0, "haze": 4000.0}],
	},
	"survey_omega_bend_loopbridge": {
		"map": "omega_bend", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-321, -595), "dist": 360.0, "yaw": 330.0, "pitch": 28.0, "haze": 4000.0}],
	},
	"survey_omega_bend_neck": {
		"map": "omega_bend", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, -250), "dist": 520.0, "yaw": 0.0, "pitch": 32.0, "haze": 4000.0}],
	},
	"survey_omega_bend_pond": {
		"map": "omega_bend", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 214), "dist": 520.0, "yaw": 0.0, "pitch": 36.0, "haze": 4000.0}],
	},
	"survey_omega_bend_woodstrip": {
		"map": "omega_bend", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-465, 320), "dist": 600.0, "yaw": 90.0, "pitch": 30.0, "haze": 4000.0}],
	},
	"survey_omega_bend_hamlet": {
		"map": "omega_bend", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-711, 10), "dist": 360.0, "yaw": 20.0, "pitch": 36.0, "haze": 4000.0}],
	},
	"survey_omega_bend_north": {
		"map": "omega_bend", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-760, -650), "dist": 600.0, "yaw": 0.0, "pitch": 34.0, "haze": 4000.0}],
	},
	"survey_omega_bend_station": {
		"map": "omega_bend", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 840), "dist": 420.0, "yaw": 0.0, "pitch": 36.0, "haze": 4000.0}],
	},
	# Prompt 091: a bank with shallow and deep water on a map of every biome,
	# as the player sees it at a middle zoom (`just water-shots`); by night
	# and in rain on river_city.
	"survey_water_river_city": {
		"map": "river_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-192, -260), "dist": 150.0, "yaw": 0.0}],
	},
	"survey_water_desert_lagoon": {
		"map": "desert_lagoon", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 6), "dist": 150.0, "yaw": 0.0}],
	},
	"survey_water_island_chain": {
		"map": "island_chain", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(36, -16), "dist": 150.0, "yaw": 0.0}],
	},
	"survey_water_winter_town": {
		"map": "winter_town", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-174, 72), "dist": 150.0, "yaw": 0.0}],
	},
	"survey_water_night": {
		"map": "river_city", "scene": "survey", "seed": 1, "daytime": "night", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-192, -260), "dist": 150.0, "yaw": 0.0}],
	},
	"survey_water_rain": {
		"map": "river_city", "scene": "survey", "seed": 1, "daytime": "day", "weather": "rain", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-192, -260), "dist": 150.0, "yaw": 0.0}],
	},
	# Prompt 089: the desert village as the player sees it, a block of
	# courtyard houses and the oasis' palm grove.
	"survey_desert_houses": {
		"map": "desert_village", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(70, 60), "dist": 110.0, "yaw": 35.0}],
	},
	"survey_desert_oasis": {
		"map": "desert_village", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear", "game_camera": true,
		"start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(-235, 70), "dist": 110.0, "yaw": 35.0}],
	},
	"survey_winter_village": {
		"map": "winter_village", "scene": "survey", "seed": 1, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 1902.0, "yaw": 0.0, "pitch": 89.0, "haze": 4000.0}],
	},
	"survey_river_land": {
		"map": "river_land", "scene": "survey", "seed": 1, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 1902.0, "yaw": 0.0, "pitch": 89.0, "haze": 4000.0}],
	},
	"survey_town_small": {
		"map": "town_small", "scene": "survey", "seed": 1, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 1141.0, "yaw": 0.0, "pitch": 89.0, "haze": 4000.0}],
	},
	# Prompt 071: meadow and road near a corner of the 4 km map, panned, zoomed
	# and turned at once, to measure whether the ground texture sticks to the
	# ground (`just ground-motion`, tools/ground_flicker.py).
	"survey_ground": {
		"map": "test_large", "scene": "survey", "seed": 1, "start_s": 0.5, "seconds": 6.0,
		"stills": [0.5, 3.0, 5.5],
		"camera": [
			{"t": 0.0, "at": Vector2(-1720, 1180), "dist": 150.0, "yaw": 0.0, "pitch": 52.0},
			{"t": 6.0, "at": Vector2(-1680, 1220), "dist": 80.0, "yaw": 40.0, "pitch": 46.0},
		],
	},
	# Prompt 090: the camera stands over hilly ground with trees while only
	# the shadow distance (`shadow`) runs from that of a 70 m zoom to that
	# of a 300 m zoom and back. Every change of the picture is the
	# flicker a zoom adds on top of the motion. `just shadow-flicker`
	# measures it with and without the shadow distance steps.
	"zoom_shadow_range": {
		"map": "test_large", "scene": "survey", "seed": 1, "start_s": 0.5, "seconds": 4.0, "game_camera": true,
		"stills": [2.0],
		"camera": [
			{"t": 0.0, "at": Vector2(-30, 70), "dist": 110.0, "yaw": 23.0, "haze": 110.0, "shadow": 70.0},
			{"t": 2.0, "at": Vector2(-30, 70), "dist": 110.0, "yaw": 23.0, "haze": 110.0, "shadow": 300.0},
			{"t": 4.0, "at": Vector2(-30, 70), "dist": 110.0, "yaw": 23.0, "haze": 110.0, "shadow": 70.0},
		],
	},
	# Prompt 068: open meadow with tufts at the game's near zoom levels, panned
	# at about 6 px/frame like a player's pan; camera as in the game (pitch of
	# the rig, `haze` = distance, so depth of field and shadow range match).
	# `just ground-motion --near` measures them, `--trailer-off=` turns parts off.
	"meadow_near_15": {
		"map": "test_large", "scene": "survey", "seed": 1, "start_s": 0.5, "seconds": 3.0, "game_camera": true,
		"stills": [1.5],
		"camera": [
			{"t": 0.0, "at": Vector2(-30, 70), "dist": 15.0, "yaw": 23.0, "pitch": 45.0, "haze": 15.0},
			{"t": 3.0, "at": Vector2(-22.5, 70), "dist": 15.0, "yaw": 23.0, "pitch": 45.0, "haze": 15.0},
		],
	},
	"meadow_near_35": {
		"map": "test_large", "scene": "survey", "seed": 1, "start_s": 0.5, "seconds": 3.0, "game_camera": true,
		"stills": [1.5],
		"camera": [
			{"t": 0.0, "at": Vector2(-40, 75), "dist": 35.0, "yaw": 23.0, "pitch": 47.8, "haze": 35.0},
			{"t": 3.0, "at": Vector2(-22, 75), "dist": 35.0, "yaw": 23.0, "pitch": 47.8, "haze": 35.0},
		],
	},
	"meadow_near_55": {
		"map": "test_large", "scene": "survey", "seed": 1, "start_s": 0.5, "seconds": 3.0, "game_camera": true,
		"stills": [1.5],
		"camera": [
			{"t": 0.0, "at": Vector2(-50, 85), "dist": 55.0, "yaw": 23.0, "pitch": 50.6, "haze": 55.0},
			{"t": 3.0, "at": Vector2(-20, 85), "dist": 55.0, "yaw": 23.0, "pitch": 50.6, "haze": 55.0},
		],
	},
	# Prompt 073: the same pans over tall grass (`tall_grass_test`), plus one
	# at 110 m where the terrain draws the stand. `just ground-motion --tall`.
	"tall_near_15": {
		"map": "tall_grass_test", "scene": "survey", "seed": 1, "start_s": 0.5, "seconds": 3.0, "game_camera": true,
		"stills": [1.5],
		"camera": [
			{"t": 0.0, "at": Vector2(104, -60), "dist": 15.0, "yaw": 23.0, "pitch": 45.0, "haze": 15.0},
			{"t": 3.0, "at": Vector2(111.5, -60), "dist": 15.0, "yaw": 23.0, "pitch": 45.0, "haze": 15.0},
		],
	},
	"tall_near_35": {
		"map": "tall_grass_test", "scene": "survey", "seed": 1, "start_s": 0.5, "seconds": 3.0, "game_camera": true,
		"stills": [1.5],
		"camera": [
			{"t": 0.0, "at": Vector2(96, -60), "dist": 35.0, "yaw": 23.0, "pitch": 47.8, "haze": 35.0},
			{"t": 3.0, "at": Vector2(114, -60), "dist": 35.0, "yaw": 23.0, "pitch": 47.8, "haze": 35.0},
		],
	},
	"tall_near_55": {
		"map": "tall_grass_test", "scene": "survey", "seed": 1, "start_s": 0.5, "seconds": 3.0, "game_camera": true,
		"stills": [1.5],
		"camera": [
			{"t": 0.0, "at": Vector2(90, -60), "dist": 55.0, "yaw": 23.0, "pitch": 50.6, "haze": 55.0},
			{"t": 3.0, "at": Vector2(120, -60), "dist": 55.0, "yaw": 23.0, "pitch": 50.6, "haze": 55.0},
		],
	},
	"tall_near_110": {
		"map": "tall_grass_test", "scene": "survey", "seed": 1, "start_s": 0.5, "seconds": 3.0, "game_camera": true,
		"stills": [1.5],
		"camera": [
			{"t": 0.0, "at": Vector2(80, -60), "dist": 110.0, "yaw": 23.0, "pitch": 56.0, "haze": 110.0},
			{"t": 3.0, "at": Vector2(140, -60), "dist": 110.0, "yaw": 23.0, "pitch": 56.0, "haze": 110.0},
		],
	},
	# Prompt 075: pans over the town houses of town_small at the game's zoom
	# levels, to measure whether the roofs flicker (`just ground-motion --roofs`).
	"roof_near_15": {
		"map": "town_small", "scene": "survey", "seed": 1, "start_s": 0.5, "seconds": 3.0, "game_camera": true,
		"stills": [1.5],
		"camera": [
			{"t": 0.0, "at": Vector2(40, -12), "lift": 12.0, "dist": 15.0, "yaw": 23.0, "pitch": 45.0, "haze": 15.0},
			{"t": 3.0, "at": Vector2(47.5, -12), "lift": 12.0, "dist": 15.0, "yaw": 23.0, "pitch": 45.0, "haze": 15.0},
		],
	},
	"roof_near_35": {
		"map": "town_small", "scene": "survey", "seed": 1, "start_s": 0.5, "seconds": 3.0, "game_camera": true,
		"stills": [1.5],
		"camera": [
			{"t": 0.0, "at": Vector2(30, -12), "lift": 12.0, "dist": 35.0, "yaw": 23.0, "pitch": 47.8, "haze": 35.0},
			{"t": 3.0, "at": Vector2(48, -12), "lift": 12.0, "dist": 35.0, "yaw": 23.0, "pitch": 47.8, "haze": 35.0},
		],
	},
	"roof_near_110": {
		"map": "town_small", "scene": "survey", "seed": 1, "start_s": 0.5, "seconds": 3.0, "game_camera": true,
		"stills": [1.5],
		"camera": [
			{"t": 0.0, "at": Vector2(10, 0), "dist": 110.0, "yaw": 23.0, "pitch": 56.0, "haze": 110.0},
			{"t": 3.0, "at": Vector2(70, 0), "dist": 110.0, "yaw": 23.0, "pitch": 56.0, "haze": 110.0},
		],
	},
	# Prompt 080: the same pans over the houses east of the winter village's
	# center (log house, stone house, farm house in a row), for the roof snow
	# (`just ground-motion --snow-roofs`).
	"roof_snow_15": {
		"map": "winter_village", "scene": "survey", "seed": 1, "start_s": 0.5, "seconds": 3.0, "game_camera": true,
		"weather": "clear", "daytime": "day", "stills": [1.5],
		"camera": [
			{"t": 0.0, "at": Vector2(50, -11.5), "lift": 6.0, "dist": 15.0, "yaw": 23.0, "pitch": 45.0, "haze": 15.0},
			{"t": 3.0, "at": Vector2(57.5, -11.5), "lift": 6.0, "dist": 15.0, "yaw": 23.0, "pitch": 45.0, "haze": 15.0},
		],
	},
	"roof_snow_35": {
		"map": "winter_village", "scene": "survey", "seed": 1, "start_s": 0.5, "seconds": 3.0, "game_camera": true,
		"weather": "clear", "daytime": "day", "stills": [1.5],
		"camera": [
			{"t": 0.0, "at": Vector2(40, -11.5), "lift": 6.0, "dist": 35.0, "yaw": 23.0, "pitch": 47.8, "haze": 35.0},
			{"t": 3.0, "at": Vector2(58, -11.5), "lift": 6.0, "dist": 35.0, "yaw": 23.0, "pitch": 47.8, "haze": 35.0},
		],
	},
	"roof_snow_110": {
		"map": "winter_village", "scene": "survey", "seed": 1, "start_s": 0.5, "seconds": 3.0, "game_camera": true,
		"weather": "clear", "daytime": "day", "stills": [1.5],
		"camera": [
			{"t": 0.0, "at": Vector2(20, 0), "dist": 110.0, "yaw": 23.0, "pitch": 56.0, "haze": 110.0},
			{"t": 3.0, "at": Vector2(80, 0), "dist": 110.0, "yaw": 23.0, "pitch": 56.0, "haze": 110.0},
		],
	},
	# --- Scene "ambush" on ambush_meadow (prompt 082) ---------------------------
	# One battle told in seventeen shots, all with the player's camera
	# (`game_camera`: focus, distance and yaw only). Seed 14: the point tank
	# blows up at 50.0 s and loses its turret, a Tiger at 57.75 s, the last
	# T-34 at 74.5 s; rockets leave from 56.5 s and land from 69.25 s; the
	# bombs fall from 82.25 s. In the order of the edit. Shots after the
	# first explosions have a long pre-roll (see `PRE_ROLL_S`).
	# Act 1, march: the column as a line in the grass, the west wood behind it.
	"ambush_march_wide": {
		"map": "ambush_meadow", "scene": "ambush", "seed": 14, "daytime": "morning", "game_camera": true,
		"start_s": 34.3, "seconds": 5.0, "stills": [1.0, 4.0],
		"camera": [
			{"t": 0.0, "at": Vector2(0, 325), "dist": 300.0, "yaw": 65.0},
			{"t": 5.0, "at": Vector2(0, 255), "dist": 280.0, "yaw": 72.0},
		],
	},
	# Act 1: beside the tanks, the grass parts.
	"ambush_march_side": {
		"map": "ambush_meadow", "scene": "ambush", "seed": 14, "daytime": "morning", "game_camera": true,
		"start_s": 37.5, "seconds": 4.5, "stills": [1.0, 3.5],
		"camera": [
			{"t": 0.0, "unit": [0, "su_t34", -1], "dist": 70.0, "yaw": 95.0},
			{"t": 4.5, "unit": [0, "su_t34", -1], "dist": 55.0, "yaw": 80.0},
		],
	},
	# Act 1: the silent wood, the point tank drives into the picture.
	"ambush_march_wood": {
		"map": "ambush_meadow", "scene": "ambush", "seed": 14, "daytime": "morning", "game_camera": true,
		"start_s": 46.8, "seconds": 3.0, "stills": [0.5, 2.6],
		"camera": [
			{"t": 0.0, "at": Vector2(0, -48), "dist": 235.0, "yaw": 10.0},
			{"t": 3.0, "at": Vector2(0, -50), "dist": 225.0, "yaw": 10.0},
		],
	},
	# Act 2, 50.0 s: the point tank, the shot comes from outside the picture.
	"ambush_shot_near": {
		"map": "ambush_meadow", "scene": "ambush", "seed": 14, "daytime": "morning", "game_camera": true,
		"start_s": 48.6, "seconds": 4.2, "stills": [1.2, 1.5, 2.2, 3.6],
		"camera": [
			{"t": 0.0, "unit": [0, "su_t34", 0], "dist": 32.0, "yaw": 100.0},
			{"t": 1.4, "unit": [0, "su_t34", 0], "dist": 32.0, "yaw": 100.0},
			{"t": 4.2, "unit": [0, "su_t34", 0], "dist": 42.0, "yaw": 92.0},
		],
	},
	# Act 2: the same second wide, the muzzle flashes at the wood's edge.
	"ambush_shot_wide": {
		"map": "ambush_meadow", "scene": "ambush", "seed": 14, "daytime": "morning", "game_camera": true,
		"start_s": 49.2, "seconds": 4.3, "stills": [0.85, 1.3, 2.1, 3.5],
		"camera": [
			{"t": 0.0, "at": Vector2(0, -68), "dist": 200.0, "yaw": 8.0},
			{"t": 4.3, "at": Vector2(0, -68), "dist": 200.0, "yaw": 8.0},
		],
	},
	# Act 3, 50.0 to 51.0 s: machine guns from the west wood cut a rifle squad down.
	"ambush_mg": {
		"map": "ambush_meadow", "scene": "ambush", "seed": 14, "daytime": "morning", "game_camera": true,
		"start_s": 49.8, "seconds": 3.6, "stills": [0.5, 1.3, 2.5],
		"camera": [
			{"t": 0.0, "at": Vector2(-50, 376), "dist": 60.0, "yaw": 70.0},
			{"t": 3.6, "at": Vector2(-50, 376), "dist": 55.0, "yaw": 70.0},
		],
	},
	# Act 3: the three tanks spread and fire back; 55.0 s the Tigers' second salvo.
	"ambush_spread": {
		"map": "ambush_meadow", "scene": "ambush", "seed": 14, "daytime": "morning", "game_camera": true,
		"start_s": 52.0, "seconds": 4.5, "pre_roll_s": 3, "stills": [1.0, 3.05, 4.0],
		"camera": [
			{"t": 0.0, "at": Vector2(0, -35), "dist": 175.0, "yaw": 70.0},
			{"t": 4.5, "at": Vector2(0, -40), "dist": 160.0, "yaw": 55.0},
		],
	},
	# Act 4: the German side, along the wood's edge: both Tigers, the meadow before them.
	"ambush_reveal": {
		"map": "ambush_meadow", "scene": "ambush", "seed": 14, "daytime": "morning", "game_camera": true,
		"start_s": 53.4, "seconds": 4.0, "pre_roll_s": 4.5, "stills": [0.5, 1.65, 3.5],
		"camera": [
			{"t": 0.0, "at": Vector2(0, -98), "dist": 150.0, "yaw": 80.0},
			{"t": 4.0, "at": Vector2(0, -98), "dist": 140.0, "yaw": 80.0},
		],
	},
	# Act 5, 56.5 s: the launchers fire.
	"ambush_rockets_near": {
		"map": "ambush_meadow", "scene": "ambush", "seed": 14, "daytime": "morning", "game_camera": true,
		"start_s": 56.2, "seconds": 4.0, "pre_roll_s": 7.5, "stills": [0.5, 1.5, 3.0],
		"camera": [
			{"t": 0.0, "at": Vector2(0, 300), "dist": 50.0, "yaw": 95.0},
			{"t": 4.0, "at": Vector2(0, 296), "dist": 58.0, "yaw": 95.0},
		],
	},
	# Act 6, 57.75 s: a Tiger blows up.
	"ambush_tiger_hit": {
		"map": "ambush_meadow", "scene": "ambush", "seed": 14, "daytime": "morning", "game_camera": true,
		"start_s": 56.9, "seconds": 2.6, "pre_roll_s": 8, "stills": [0.6, 0.95, 1.8],
		"camera": [
			{"t": 0.0, "at": Vector2(-36, -112), "dist": 45.0, "yaw": 20.0},
			{"t": 2.6, "at": Vector2(-36, -112), "dist": 45.0, "yaw": 20.0},
		],
	},
	# Act 5: from behind the launchers, the smoke trails towards the wood.
	"ambush_rockets_trails": {
		"map": "ambush_meadow", "scene": "ambush", "seed": 14, "daytime": "morning", "game_camera": true,
		"start_s": 57.2, "seconds": 4.4, "pre_roll_s": 8.5, "stills": [1.0, 2.5, 4.0],
		"camera": [
			{"t": 0.0, "at": Vector2(0, 255), "dist": 200.0, "yaw": 0.0},
			{"t": 4.4, "at": Vector2(0, 250), "dist": 200.0, "yaw": 8.0},
		],
	},
	# Act 6, 60.0 s: the tank on the east flank is hit.
	"ambush_t34_east": {
		"map": "ambush_meadow", "scene": "ambush", "seed": 14, "daytime": "morning", "game_camera": true,
		"start_s": 58.9, "seconds": 2.6, "pre_roll_s": 10, "stills": [0.8, 1.2, 2.0],
		"camera": [
			{"t": 0.0, "unit": [0, "su_t34", 2], "dist": 55.0, "yaw": 60.0},
			{"t": 2.6, "unit": [0, "su_t34", 2], "dist": 55.0, "yaw": 60.0},
		],
	},
	# Act 6, 63.75 and 64.75 s: tank against tank across the edge.
	"ambush_duel": {
		"map": "ambush_meadow", "scene": "ambush", "seed": 14, "daytime": "morning", "game_camera": true,
		"start_s": 63.2, "seconds": 3.2, "pre_roll_s": 12, "stills": [0.6, 1.6, 2.5],
		"camera": [
			{"t": 0.0, "at": Vector2(-16, -74), "dist": 185.0, "yaw": 39.0},
			{"t": 3.2, "at": Vector2(-16, -74), "dist": 185.0, "yaw": 39.0},
		],
	},
	# Act 5, 69.25 to 74.25 s: the rockets come down in the wood.
	"ambush_impacts": {
		"map": "ambush_meadow", "scene": "ambush", "seed": 14, "daytime": "morning", "game_camera": true,
		"start_s": 69.0, "seconds": 5.2, "pre_roll_s": 12, "stills": [0.6, 2.0, 3.5, 5.0],
		"camera": [
			{"t": 0.0, "at": Vector2(5, -128), "dist": 170.0, "yaw": 25.0},
			{"t": 5.2, "at": Vector2(5, -128), "dist": 160.0, "yaw": 12.0},
		],
	},
	# Act 6, 74.5 s: the last tank.
	"ambush_last_t34": {
		"map": "ambush_meadow", "scene": "ambush", "seed": 14, "daytime": "morning", "game_camera": true,
		"start_s": 73.6, "seconds": 2.4, "pre_roll_s": 12, "stills": [0.8, 1.0, 1.9],
		"camera": [
			{"t": 0.0, "unit": [0, "su_t34", 3], "dist": 45.0, "yaw": 110.0},
			{"t": 2.4, "unit": [0, "su_t34", 3], "dist": 45.0, "yaw": 110.0},
		],
	},
	# Act 7, 82.25 to 86.0 s: the bombers' shadows, then the sticks along the column.
	"ambush_bombers": {
		"map": "ambush_meadow", "scene": "ambush", "seed": 14, "daytime": "morning", "game_camera": true,
		"start_s": 80.0, "seconds": 6.6, "pre_roll_s": 12, "stills": [1.0, 2.4, 3.6, 5.1, 6.2],
		"camera": [
			{"t": 0.0, "at": Vector2(0, 235), "dist": 270.0, "yaw": 90.0},
			{"t": 6.6, "at": Vector2(0, 250), "dist": 270.0, "yaw": 90.0},
		],
	},
	# Act 8, from 110 s: the meadow burns; out to the widest view, and stay.
	"ambush_end": {
		"map": "ambush_meadow", "scene": "ambush", "seed": 14, "daytime": "morning", "game_camera": true,
		"start_s": 110.0, "seconds": 12.0, "pre_roll_s": 12, "stills": [1.0, 5.0, 11.0],
		"camera": [
			{"t": 0.0, "at": Vector2(0, 150), "dist": 230.0, "yaw": 25.0},
			{"t": 9.0, "at": Vector2(0, 110), "dist": 600.0, "yaw": 40.0},
			{"t": 12.0, "at": Vector2(0, 110), "dist": 600.0, "yaw": 40.0},
		],
	},
	"survey_ambush_meadow": {
		"map": "ambush_meadow", "scene": "survey", "seed": 1, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 1902.0, "yaw": 0.0, "pitch": 89.0, "haze": 4000.0}],
	},
	"survey_twin_meadow": {
		"map": "twin_meadow", "scene": "survey", "seed": 1, "start_s": 0.5, "seconds": 1.0, "stills": [0.5],
		"camera": [{"t": 0.0, "at": Vector2(0, 0), "dist": 1902.0, "yaw": 0.0, "pitch": 89.0, "haze": 4000.0}],
	},
	# --- Scene "bocage_barrage" on bocage_village (prompt 221) ------------------
	# Wide perspective (prompt 217), overcast Normandy look (prompt 218), upgraded
	# village houses & church (prompt 219), incoming puff trails & two-stage smoke
	# (prompt 220). Values refined by scouting + side-by-side comparison. [provisional]
	"bocage_barrage": {
		"map": "bocage_village", "scene": "bocage_barrage", "seed": 2, "daytime": "day", "weather": "clear",
		"look": "bocage", "perspective": "wide", "dof": "off",
		"start_s": 22.5, "seconds": 6.5, "pre_roll_s": 12.0,
		"stills": [0.5, 1.5, 2.5, 3.5, 4.5, 5.5],
		"camera": [
			{"t": 0.0, "at": Vector2(2, -5), "dist": 79.0, "yaw": 0.0, "pitch": 33.0, "fov": 53.0},
			{"t": 6.5, "at": Vector2(3, -7), "dist": 76.0, "yaw": 1.5, "pitch": 33.0, "fov": 53.0},
		],
	},
	# --- Scene "autumn_barrage" on autumn_village (prompt 226) ------------------
	# Wide perspective (prompt 217), multi-color autumn woodland/fields/drizzle/mist
	# (prompt 223), Dutch/Flemish stepped-gable brick & plaster village (prompt 224),
	# full-arc artillery smoke-puff chains from launch (prompt 225) & two-stage smoke
	# (prompt 220). Single-take overview plus a 6-cut cinematic sequence (`autumn_cut_*`)
	# assembled with `tools/trailer-cut.sh autumn_cut`.
	# [provisional]
	"autumn_barrage": {
		"map": "autumn_village", "scene": "autumn_barrage", "seed": 2, "daytime": "day", "weather": "clear",
		"look": "autumn", "perspective": "wide", "dof": "off",
		"garrison": [0, "us_inf_recon", Vector2(48, 2), 19.2],
		"start_s": 12.0, "seconds": 24.0, "pre_roll_s": 12.0,
		"stills": [1.0, 6.0, 12.0, 18.5, 20.5, 23.0],
		"camera": [
			{"t": 0.0, "at": Vector2(4, 12), "dist": 92.0, "yaw": -10.0, "pitch": 31.0, "fov": 53.0},
			{"t": 6.5, "at": Vector2(2, -16), "dist": 76.0, "yaw": 12.0, "pitch": 34.0, "fov": 53.0},
			{"t": 12.0, "at": Vector2(-2, -62), "dist": 136.0, "yaw": 26.0, "pitch": 72.0, "fov": 54.0},
			{"t": 15.0, "at": Vector2(3, -78), "dist": 84.0, "yaw": 48.0, "pitch": 44.0, "fov": 50.0, "lift": 2.5},
			{"t": 18.0, "at": Vector2(3, -82), "dist": 45.0, "yaw": 54.0, "pitch": 19.0, "fov": 47.0, "lift": 3.5},
			{"t": 24.0, "at": Vector2(3, -82), "dist": 38.0, "yaw": 34.0, "pitch": 17.0, "fov": 45.0, "lift": 3.0},
		],
	},
	# Cut 1: wide sweeping establishing shot — autumn woodland, arching M7 Priest
	# puff chains, advancing Sherman platoon & smoking stepped-gable village.
	"autumn_cut_01_open": {
		"map": "autumn_village", "scene": "autumn_barrage", "seed": 2, "daytime": "day", "weather": "clear",
		"look": "autumn", "perspective": "wide", "dof": "off",
		"garrison": [0, "us_inf_recon", Vector2(48, 2), 19.2],
		"start_s": 12.0, "seconds": 5.2, "pre_roll_s": 12.0,
		"stills": [1.0, 4.2],
		"camera": [
			{"t": 0.0, "at": Vector2(4, 12), "dist": 92.0, "yaw": -10.0, "pitch": 31.0, "fov": 53.0},
			{"t": 5.2, "at": Vector2(2, -14), "dist": 76.0, "yaw": 10.0, "pitch": 33.0, "fov": 53.0},
		],
	},
	# Cut 2: tense low close-up on the left-flank Sherman (`0 us_m4a3_75 #5`) beside
	# the autumn woodland fighting back right before it is hit and explodes at 19.50 s.
	"autumn_cut_02_tank_kill": {
		"map": "autumn_village", "scene": "autumn_barrage", "seed": 2, "daytime": "day", "weather": "clear",
		"look": "autumn", "perspective": "wide", "dof": "off",
		"garrison": [0, "us_inf_recon", Vector2(48, 2), 19.2],
		"start_s": 17.2, "seconds": 4.6, "pre_roll_s": 10.0,
		"stills": [0.8, 2.5, 4.0],
		"camera": [
			{"t": 0.0, "unit": [0, "us_m4a3_75", 5], "dist": 14.5, "yaw": 48.0, "pitch": 10.0, "lift": 1.6, "fov": 42.0},
			{"t": 4.6, "unit": [0, "us_m4a3_75", 5], "dist": 11.5, "yaw": 26.0, "pitch": 8.5, "lift": 1.6, "fov": 40.0},
		],
	},
	# Cut 3: US recon squad sprinting across the autumn meadow right into the brick
	# stepped-gable cottage (48, 2) to take cover inside the house.
	"autumn_cut_03_infantry_cover": {
		"map": "autumn_village", "scene": "autumn_barrage", "seed": 2, "daytime": "day", "weather": "clear",
		"look": "autumn", "perspective": "wide", "dof": "off",
		"garrison": [0, "us_inf_recon", Vector2(48, 2), 19.2],
		"start_s": 19.3, "seconds": 5.5, "pre_roll_s": 12.0,
		"stills": [0.8, 2.5, 4.8],
		"camera": [
			{"t": 0.0, "at": Vector2(42, 10), "dist": 21.0, "yaw": -22.0, "pitch": 20.0, "lift": 1.2, "fov": 46.0},
			{"t": 5.5, "at": Vector2(47, 3), "dist": 18.0, "yaw": -4.0, "pitch": 17.0, "lift": 1.6, "fov": 44.0},
		],
	},
	# Cut 4: opposite/flank perspective looking back from the eastern village edge
	# across the advancing Shermans, glowing autumn woodland and overhead puff arcs.
	"autumn_cut_04_reverse_angle": {
		"map": "autumn_village", "scene": "autumn_barrage", "seed": 2, "daytime": "day", "weather": "clear",
		"look": "autumn", "perspective": "wide", "dof": "off",
		"garrison": [0, "us_inf_recon", Vector2(48, 2), 19.2],
		"start_s": 22.0, "seconds": 4.8, "pre_roll_s": 12.0,
		"stills": [1.0, 3.8],
		"camera": [
			{"t": 0.0, "at": Vector2(6, -24), "dist": 74.0, "yaw": 132.0, "pitch": 20.0, "lift": 2.0, "fov": 50.0},
			{"t": 4.8, "at": Vector2(0, -14), "dist": 62.0, "yaw": 112.0, "pitch": 17.0, "lift": 2.0, "fov": 49.0},
		],
	},
	# Cut 5: sweeping flight over the battlefield up to a bird's-eye overhead view.
	"autumn_cut_05_overhead": {
		"map": "autumn_village", "scene": "autumn_barrage", "seed": 2, "daytime": "day", "weather": "clear",
		"look": "autumn", "perspective": "wide", "dof": "off",
		"garrison": [0, "us_inf_recon", Vector2(48, 2), 19.2],
		"start_s": 25.5, "seconds": 5.0, "pre_roll_s": 12.0,
		"stills": [1.2, 4.2],
		"camera": [
			{"t": 0.0, "at": Vector2(4, -36), "dist": 116.0, "yaw": 12.0, "pitch": 54.0, "fov": 54.0},
			{"t": 5.0, "at": Vector2(-2, -70), "dist": 142.0, "yaw": 34.0, "pitch": 74.0, "fov": 54.0},
		],
	},
	# Cut 6: unobstructed side view finale — direct 105 mm demolition salvo smashes
	# the tall ochre stepped-gable manor house at (3, -82) into a full collapse at 31.75 s.
	"autumn_cut_06_collapse": {
		"map": "autumn_village", "scene": "autumn_barrage", "seed": 2, "daytime": "day", "weather": "clear",
		"look": "autumn", "perspective": "wide", "dof": "off",
		"garrison": [0, "us_inf_recon", Vector2(48, 2), 19.2],
		"start_s": 29.8, "seconds": 6.8, "pre_roll_s": 12.0,
		"stills": [0.8, 2.3, 3.6, 5.8],
		"camera": [
			{"t": 0.0, "at": Vector2(3, -82), "dist": 44.0, "yaw": 58.0, "pitch": 19.0, "lift": 3.4, "fov": 46.0},
			{"t": 6.8, "at": Vector2(3, -82), "dist": 35.0, "yaw": 38.0, "pitch": 16.0, "lift": 3.0, "fov": 44.0},
		],
	},
	# --- Prompt 238: 9:16 vertical Short verification shot -------------------
	"survey_portrait_check": {
		"map": "valley_fields", "scene": "survey", "seed": 1, "daytime": "day", "weather": "clear",
		"aspect": "9:16", "perspective": "classic", "dof": "off",
		"start_s": 0.5, "seconds": 2.0, "pre_roll_s": 0.5,
		"stills": [1.0],
		"camera": [
			{"t": 0.0, "at": Vector2(0, 0), "dist": 90.0, "yaw": 0.0, "pitch": 55.0, "fov": 28.0},
			{"t": 2.0, "at": Vector2(0, -6), "dist": 88.0, "yaw": 0.0, "pitch": 55.0, "fov": 28.0},
		],
	},
	# --- Prompt 242: 9:16 Short "Ostfront-Dorfchaos" (5 cuts, ~21.2 s) -------
	# Cut 1 (00:00.0 - 00:01.6): dynamic push-in & orbit over the shattered village center.
	"chaos_01_village_close": {
		"map": "eastern_village_chaos", "scene": "eastern_chaos", "seed": 1,
		"daytime": "day", "weather": "clear", "aspect": "9:16", "perspective": "classic", "dof": "off",
		"start_s": 24.0, "seconds": 1.6, "pre_roll_s": 16.0,
		"stills": [0.2, 1.4],
		"camera": [
			{"t": 0.0, "at": Vector2(-30, -14), "dist": 134.0, "yaw": -14.0, "pitch": 50.0, "fov": 28.0},
			{"t": 1.6, "at": Vector2(-20, -6), "dist": 108.0, "yaw": -2.0, "pitch": 46.0, "fov": 28.0},
		],
	},
	# Cut 2 (00:01.6 - 00:02.6): crisp crane-out & pan revealing well, garden & sunflowers.
	"chaos_02_village_wide": {
		"map": "eastern_village_chaos", "scene": "eastern_chaos", "seed": 1,
		"daytime": "day", "weather": "clear", "aspect": "9:16", "perspective": "classic", "dof": "off",
		"start_s": 25.6, "seconds": 1.0, "pre_roll_s": 16.0,
		"stills": [0.5],
		"camera": [
			{"t": 0.0, "at": Vector2(-12, 4), "dist": 140.0, "yaw": 12.0, "pitch": 52.0, "fov": 28.0},
			{"t": 1.0, "at": Vector2(-22, -2), "dist": 168.0, "yaw": 22.0, "pitch": 56.0, "fov": 28.0},
		],
	},
	# Cut 3 (00:02.6 - 00:05.3): sweeping track from birch-tree Soviet horde down to German line.
	"chaos_03_meadow_wave": {
		"map": "eastern_village_chaos", "scene": "eastern_chaos", "seed": 1,
		"daytime": "day", "weather": "clear", "aspect": "9:16", "perspective": "classic", "dof": "off",
		"start_s": 26.6, "seconds": 2.7, "pre_roll_s": 16.0,
		"stills": [0.4, 2.3],
		"camera": [
			{"t": 0.0, "at": Vector2(96, -20), "dist": 112.0, "yaw": 16.0, "pitch": 46.0, "fov": 28.0},
			{"t": 1.35, "at": Vector2(90, -8), "dist": 126.0, "yaw": 6.0, "pitch": 49.0, "fov": 28.0},
			{"t": 2.7, "at": Vector2(84, 6), "dist": 142.0, "yaw": -6.0, "pitch": 52.0, "fov": 28.0},
		],
	},
	# Cut 4 (00:05.3 - 00:09.5): sweeping 36-deg arc & dolly-in through the blazing village climax.
	"chaos_04_village_climax": {
		"map": "eastern_village_chaos", "scene": "eastern_chaos", "seed": 1,
		"daytime": "day", "weather": "clear", "aspect": "9:16", "perspective": "classic", "dof": "off",
		"start_s": 29.3, "seconds": 4.2, "pre_roll_s": 16.0,
		"stills": [0.5, 2.1, 3.8],
		"camera": [
			{"t": 0.0, "at": Vector2(-14, 12), "dist": 164.0, "yaw": -18.0, "pitch": 54.0, "fov": 28.0},
			{"t": 2.1, "at": Vector2(-22, -2), "dist": 142.0, "yaw": 0.0, "pitch": 48.0, "fov": 28.0},
			{"t": 4.2, "at": Vector2(-28, -14), "dist": 124.0, "yaw": 18.0, "pitch": 44.0, "fov": 28.0},
		],
	},
	# Cut 5 (00:09.5 - 00:21.2): fluid 4-keyframe ride over the birch-meadow defense — starts tight
	# on the pouring Soviet horde & burning wrecks, pulls back to reveal the Jagdpanther/Flakpz/222
	# firing line & curving tracks, then arcs left to welcome the arriving Hummel into the firefight.
	"chaos_05_meadow_hold": {
		"map": "eastern_village_chaos", "scene": "eastern_chaos", "seed": 1,
		"daytime": "day", "weather": "clear", "aspect": "9:16", "perspective": "classic", "dof": "off",
		"start_s": 33.5, "seconds": 11.7, "pre_roll_s": 20.0,
		"stills": [0.5, 4.0, 8.0, 11.2],
		"camera": [
			{"t": 0.0, "at": Vector2(92, -6), "dist": 118.0, "yaw": -16.0, "pitch": 46.0, "fov": 28.0},
			{"t": 3.9, "at": Vector2(88, 6), "dist": 146.0, "yaw": -4.0, "pitch": 52.0, "fov": 28.0},
			{"t": 7.8, "at": Vector2(78, 10), "dist": 138.0, "yaw": 8.0, "pitch": 48.0, "fov": 28.0},
			{"t": 11.7, "at": Vector2(73, 12), "dist": 126.0, "yaw": 14.0, "pitch": 44.0, "fov": 28.0},
		],
	},
}

var main: Node3D
var _name := ""
var _shot: Dictionary = {}
var _stills_dir := ""
var _scout := false
var _scout_seconds := -1.0
## -1: run-up, else the frame of the shot.
var _frame := -1
## Master bus muted (the fast part of the run-up).
var _silent := true
var _stills_left: Array = []
## Parts turned off with `--trailer-off=` (prompt 068).
var _off: PackedStringArray = []
## Shadow distance step of the game camera shots (prompt 090).
var _shadow_step := 0.0
## Smoothed heading per camera key (chase rides must not jitter).
var _headings: Dictionary[int, float] = {}
## Combat events by type since the last scout report.
var _scout_counts: Dictionary[String, int] = {}
var _scout_first_shot := false
## Turrets blown off so far (ammunition explosions).
var _scout_turrets := 0
## Collapsed building object indices already logged during scouting.
var _scout_collapses: Dictionary[int, bool] = {}


## The shot named on the command line, or "".
static func requested() -> String:
	for arg in OS.get_cmdline_user_args():
		if arg.begins_with("--trailer="):
			return arg.trim_prefix("--trailer=")
	return ""


## Starts the scene of the requested shot on `sim_host` (called by `main.gd`
## in place of the normal start).
static func start(sim_host: SimHost) -> bool:
	var shot_name := requested()
	if not SHOTS.has(shot_name):
		push_error("unknown trailer shot '%s'; known: %s" % [shot_name, ", ".join(SHOTS.keys())])
		return false
	var shot: Dictionary = SHOTS[shot_name]
	var scene: String = shot.get("scene", shot_name)
	# A battle of data/battles/ (`"battle": "<map>/<name>"`) instead of a
	# trailer scene.
	var file := GamePaths.data_dir().path_join(SCENE_DIR).path_join(scene + ".toml")
	if shot.has("battle"):
		file = GamePaths.data_dir().path_join("battles").path_join(str(shot["battle"]) + ".toml")
	sim_host.hold_fire_at_start = false
	sim_host.weather = shot.get("weather", "")
	sim_host.daytime = shot.get("daytime", "")
	var match_seed := int(shot.get("seed", 1))
	for arg in OS.get_cmdline_user_args():
		if arg.begins_with("--trailer-seed="):
			match_seed = int(arg.trim_prefix("--trailer-seed="))
	return sim_host.start_mission_on(match_seed, file.simplify_path(),
		GamePaths.map_dir(shot["map"]).simplify_path())


var _smoke_ordered := false
var _smokes_done: Dictionary = {}
var _garrison_ordered := false
var _garrisons_done: Dictionary = {}


func _ready() -> void:
	_name = requested()
	_shot = SHOTS[_name]
	for arg in OS.get_cmdline_user_args():
		if arg.begins_with("--trailer-stills="):
			_stills_dir = arg.trim_prefix("--trailer-stills=")
		elif arg == "--trailer-scout":
			_scout = true
		elif arg.begins_with("--trailer-scout="):
			_scout = true
			_scout_seconds = float(arg.trim_prefix("--trailer-scout="))
		elif arg.begins_with("--trailer-off="):
			_off = arg.trim_prefix("--trailer-off=").split(",", false)
			for part in _off:
				if part not in OFF_PARTS:
					push_error("unknown --trailer-off part '%s'; known: %s" % [part, ", ".join(OFF_PARTS)])
	_stills_left = (_shot.get("stills", [float(_shot["seconds"]) * 0.5]) as Array).duplicate()
	# Effects roll with Godot's generator (where a turret lands, how a wreck
	# smokes): the same numbers every time the shot is recorded.
	seed(int(_shot.get("seed", 1)))
	if not _stills_dir.is_empty():
		DirAccess.make_dir_recursive_absolute(_stills_dir)

	var rig: Node3D = main.camera_rig
	rig.edge_scroll_enabled = false
	rig.set_process(false)
	rig.set_process_unhandled_input(false)
	# Nobody plays: no pause menu, no result screen, no clicks.
	main.game_menu.visible = false
	main.game_menu.process_mode = Node.PROCESS_MODE_DISABLED
	get_viewport().gui_disable_input = true
	main.selection.set_process_input(false)
	main.selection.set_process_unhandled_input(false)
	main.atmosphere.set_quality(str(_shot.get("quality", "high")))
	# Prompt 120: a shot may show its map in another biome; prompt 122:
	# with another look ("plain": the biome as it is).
	if _shot.has("look"):
		main.atmosphere.look = "" if str(_shot["look"]) == "plain" else str(_shot["look"])
		if not _shot.has("biome"):
			main.set_biome(main.atmosphere.preset.id)
	if _shot.has("biome"):
		main.set_biome(str(_shot["biome"]))
	if not _shot.get("hud", false):
		var hud_layer := main.get_node("Hud") as CanvasLayer
		if _shot.get("unit_bars", false):
			# Prompt 238: optional subtle unit health bars without full HUD chrome.
			hud_layer.visible = true
			for child in hud_layer.get_children():
				if child is CanvasItem:
					(child as CanvasItem).visible = (child == main.combat_view.health_bars)
		else:
			hud_layer.visible = false
		main.fog_of_war.set_fog_enabled(false)
		main.effects.visible_at = func(_point: Vector3) -> bool: return true
		if main.battle_sound != null:
			main.battle_sound.visible_at = main.effects.visible_at
		# The rings where the own shells will land are interface too.
		main.artillery_view.markers_enabled = false
		# So are the rings, routes and labels of air sorties.
		main.air_view.marks_enabled = false
		# The relation tint is part of the interface, not of the world.
		main._enemy_material.albedo_color.a = 0.0
		main._ally_material.albedo_color.a = 0.0
		# Flags, capture rings and borders of the supply points.
		main.base_view.supply.marks_enabled = false
	else:
		# The player's view with a large interface (a game setting), so it
		# can be read in a video.
		get_window().content_scale_factor = 1.25
	get_window().scaling_3d_scale = 1.0
	if str(_shot.get("keep_aspect", "")) == "width":
		main.camera.keep_aspect = Camera3D.KEEP_WIDTH
	if _scout:
		main.combat_view.combat_event.connect(_on_scout_event)
	elif DisplayServer.get_name() != "headless":
		var target_size := _shot_size()
		if get_window().size != target_size:
			get_window().size = target_size
	_set_volumes()
	main.sim_host.speed = RUN_UP_SPEED
	_place_camera(0.0)


## Target pixel resolution of the current shot (prompt 238: supports portrait 9:16).
func _shot_size() -> Vector2i:
	if _shot.has("size"):
		return Vector2i(_shot["size"])
	if str(_shot.get("aspect", "")) == "9:16" or bool(_shot.get("portrait", false)):
		return PORTRAIT_SIZE
	return SIZE


func _process(_delta: float) -> void:
	var host: SimHost = main.sim_host
	var tick := host.current_tick()
	_set_volumes()
	_apply_off()
	var spec: Array = _shot.get("smoke_barrage", [])
	if not spec.is_empty() and not _smoke_ordered and tick >= roundi(float(spec[5]) * TICK_HZ):
		_smoke_ordered = true
		var ids := PackedInt64Array()
		for node in _unit_nodes([spec[0], spec[1]]):
			ids.append(int(str(node.name).trim_prefix("Unit")))
		var at: Vector2 = spec[2]
		host.barrage(ids, at.x, at.y, int(spec[3]), int(spec[4]), true)
	var smokes: Array = _shot.get("smoke_barrages", [])
	for si in range(smokes.size()):
		if _smokes_done.has(si):
			continue
		var s: Array = smokes[si]
		if tick < roundi(float(s[6]) * TICK_HZ):
			continue
		_smokes_done[si] = true
		var nodes := _unit_nodes([s[0], s[1]])
		var idx: int = int(s[2])
		var ids := PackedInt64Array()
		if idx >= 0:
			if idx < nodes.size():
				ids.append(int(str(nodes[idx].name).trim_prefix("Unit")))
		else:
			for node in nodes:
				ids.append(int(str(node.name).trim_prefix("Unit")))
		if not ids.is_empty():
			var sat: Vector2 = s[3]
			host.barrage(ids, sat.x, sat.y, int(s[4]), int(s[5]), true)
			if _scout:
				print("trailer-scout: %6.2f s smoke[%d] owner=%d %s#%d -> (%d, %d)" % [
					float(tick) / TICK_HZ, si, int(s[0]), str(s[1]), idx, roundi(sat.x), roundi(sat.y)])
	var gspec: Array = _shot.get("garrison", [])
	if not gspec.is_empty() and not _garrison_ordered and tick >= roundi(float(gspec[3]) * TICK_HZ):
		_garrison_ordered = true
		var gids := PackedInt64Array()
		for node in _unit_nodes([gspec[0], gspec[1]]):
			gids.append(int(str(node.name).trim_prefix("Unit")))
		var gat: Vector2 = gspec[2]
		var bidx: int = host.building_at(gat.x, gat.y)
		if bidx >= 0 and not gids.is_empty():
			host.garrison_units(gids, bidx)
			if _scout:
				print("trailer-scout: %6.2f s garrison %d units -> building %d at (%d, %d)" % [
					float(tick) / TICK_HZ, gids.size(), bidx, roundi(gat.x), roundi(gat.y)])
	var garrisons: Array = _shot.get("garrisons", [])
	for gi in range(garrisons.size()):
		if _garrisons_done.has(gi):
			continue
		var g: Array = garrisons[gi]
		if tick < roundi(float(g[4]) * TICK_HZ):
			continue
		_garrisons_done[gi] = true
		var nodes := _unit_nodes([g[0], g[1]])
		var idx: int = int(g[2])
		var gids := PackedInt64Array()
		if idx >= 0:
			if idx < nodes.size():
				gids.append(int(str(nodes[idx].name).trim_prefix("Unit")))
		else:
			for node in nodes:
				gids.append(int(str(node.name).trim_prefix("Unit")))
		var gat: Vector2 = g[3]
		var bidx: int = host.building_at(gat.x, gat.y)
		if bidx >= 0 and not gids.is_empty():
			host.garrison_units(gids, bidx)
			if _scout:
				print("trailer-scout: %6.2f s garrison[%d] owner=%d %s#%d -> building %d at (%d, %d)" % [
					float(tick) / TICK_HZ, gi, int(g[0]), str(g[1]), idx, bidx, roundi(gat.x), roundi(gat.y)])
	if _scout:
		_scout_step(tick)
		return
	var start_tick := roundi(float(_shot.get("start_s", 0.0)) * TICK_HZ)
	if _frame < 0:
		# Run-up: fast and silent, then the pre-roll at normal speed.
		var pre_roll := float(_shot.get("pre_roll_s", PRE_ROLL_S))
		if tick >= start_tick - roundi(pre_roll * TICK_HZ) and host.speed != 1.0:
			host.speed = 1.0
			_silent = false
		_place_camera(0.0)
		if tick < start_tick:
			return
		_frame = 0
		if _shot.has("select"):
			var ids: Array = []
			for node in _unit_nodes(_shot["select"]):
				ids.append(int(str(node.name).trim_prefix("Unit")))
			main.selection.set_selection(ids)
		print("trailer: record %s start_frame=%d frames=%d fps=%d tick=%d" % [
			_name, Engine.get_frames_drawn(), _frame_count(), FPS, tick])
	var t := float(_frame) / FPS
	_place_camera(t)
	if not _stills_dir.is_empty():
		_save_stills(t)
	_frame += 1
	if _frame >= _frame_count() or (not _stills_dir.is_empty() and _stills_left.is_empty()):
		print("trailer: %s done at tick %d" % [_name, host.current_tick()])
		set_process(false)
		# The frame in work is still drawn (and written) before the quit.
		get_tree().quit.call_deferred()


func _frame_count() -> int:
	return roundi(float(_shot["seconds"]) * FPS)


## Turns the parts of `--trailer-off=` off, every frame: decoration is built
## while the camera moves, and the game re-applies quality and settings.
func _apply_off() -> void:
	# A shot may fix the depth of field (`"dof": "off"`), whatever the
	# player's setting is (only in memory, the settings file stays).
	var dof := str(_shot.get("dof", ""))
	if not dof.is_empty() and Settings.get_value("depth_of_field") != dof:
		Settings.set_value("depth_of_field", dof)
	# The camera's optics are the shot's, never the player's setting.
	main.camera_rig.set_perspective(str(_shot.get("perspective", "classic")))
	if not _shot.get("hud", false):
		# view_toggles.gd re-applies UI settings after _ready(); keep HUD markers,
		# soldier foot rings and hidden-unit X-ray silhouettes off in HUD-less trailer shots.
		main.artillery_view.markers_enabled = false
		if Settings.get_value("hidden_units") != "off":
			Settings.set_value("hidden_units", "off")
		if Settings.get_value("unit_markers") != "off":
			Settings.set_value("unit_markers", "off")
	if _off.is_empty():
		return
	if "tufts" in _off:
		for node: Node in main.map_objects._deco_root.get_children():
			if node.name.begins_with("grass_"):
				(node as Node3D).visible = false
	# Prompt 191: the ground scatter, and the meadow relief with its shadows.
	if "scatter" in _off:
		for node: Node in main.map_objects._deco_root.get_children():
			if node.name.begins_with("scatter_"):
				(node as Node3D).visible = false
	if "relief" in _off:
		RenderingServer.global_shader_parameter_set(&"ground_relief", 0.0)
	if "ground" in _off:
		main.terrain._material.set_shader_parameter("meadow_strength", 0.0)
		main.terrain._material.set_shader_parameter("flower_density", 0.0)
	if "shadows" in _off:
		main.sun.shadow_enabled = false
	if "wind" in _off:
		MeadowTufts.MATERIAL.set_shader_parameter("wind_strength", 0.0)
		TallGrass.MATERIAL.set_shader_parameter("wind_strength", 0.0)
		main.terrain._material.set_shader_parameter("wind_strength", 0.0)
		# The trees too (prompt 086).
		EnvLook.still_trees()
	# Prompt 073: tall grass plants, or its look on the ground.
	if "tall" in _off:
		for node: Node in main.map_objects._deco_root.get_children():
			if node.name.begins_with("tall_"):
				(node as Node3D).visible = false
	if "tall_ground" in _off:
		main.terrain.set_tall_strength(0.0)
	if "dof" in _off and Settings.get_value("depth_of_field") != "off":
		Settings.set_value("depth_of_field", "off")
	if "lodsteps" in _off:
		main.terrain.lod_hysteresis = 0.0
	if "ssao" in _off:
		main.atmosphere._env.ssao_enabled = false
	if "snowfall" in _off and main.atmosphere._snow_root != null:
		main.atmosphere._snow_root.visible = false
	if "clouds" in _off:
		main.atmosphere.cloud_clock = Callable()
	var vp := get_viewport()
	if "msaa" in _off:
		vp.msaa_3d = Viewport.MSAA_DISABLED
	if "fxaa" in _off:
		vp.screen_space_aa = Viewport.SCREEN_SPACE_AA_FXAA
	if "taa" in _off:
		vp.use_taa = true


## The same volumes whatever the player's settings say, set every frame:
## the game applies the settings again (and mutes) when its window loses
## or gains the focus. Headroom on the master bus, because layered
## explosions clip a 16-bit recording otherwise (the edit sets the
## loudness); no music, which a cut would chop; silent during the run-up.
func _set_volumes() -> void:
	for bus: String in BUS_DB:
		var index := AudioServer.get_bus_index(bus)
		if index >= 0:
			AudioServer.set_bus_volume_db(index, BUS_DB[bus])
			AudioServer.set_bus_mute(index, BUS_DB[bus] <= -80.0 or (index == 0 and _silent))


# --- Camera ---------------------------------------------------------------------


## Places the camera for `t` seconds into the shot.
func _place_camera(t: float) -> void:
	var keys: Array = _shot.get("camera", [])
	if keys.is_empty():
		return
	# The segment of `t` and the position in it.
	var i := 0
	while i < keys.size() - 2 and t >= float(keys[i + 1]["t"]):
		i += 1
	var a: Dictionary = keys[i]
	var b: Dictionary = keys[mini(i + 1, keys.size() - 1)]
	var span := float(b["t"]) - float(a["t"])
	var u := clampf((t - float(a["t"])) / span, 0.0, 1.0) if span > 0.0 else 0.0
	var before: Dictionary = keys[maxi(i - 1, 0)]
	var after: Dictionary = keys[mini(i + 2, keys.size() - 1)]
	var indices := [maxi(i - 1, 0), i, mini(i + 1, keys.size() - 1), mini(i + 2, keys.size() - 1)]
	var four := [before, a, b, after]

	var value := func(key: String, fallback: float, logarithmic := false) -> float:
		var v: Array[float] = []
		for k: Dictionary in four:
			var x := float(k.get(key, fallback))
			v.append(log(x) if logarithmic else x)
		var r := _catmull(v[0], v[1], v[2], v[3], u)
		return exp(r) if logarithmic else r

	var points: Array[Vector3] = []
	var yaws: Array[float] = []
	for n in 4:
		var k: Dictionary = four[n]
		var point := _look_point(k)
		points.append(point)
		var yaw := deg_to_rad(float(k.get("yaw", 0.0)))
		if k.get("heading", false):
			yaw += _heading(indices[n], k)
		yaws.append(yaw)
	var target := points[1].cubic_interpolate(points[2], points[0], points[3], u)
	# Angles turn the short way between neighbouring keys.
	for n in range(1, 4):
		yaws[n] = yaws[n - 1] + angle_difference(yaws[n - 1], yaws[n]) if four[n].get("heading", false) \
			or four[n - 1].get("heading", false) else yaws[n]
	var yaw := _catmull(yaws[0], yaws[1], yaws[2], yaws[3], u)
	var distance: float = value.call("dist", 80.0, true)
	var pitch := deg_to_rad(value.call("pitch", 45.0))
	var fov: float = value.call("fov", main.camera_rig.fov_deg)
	# Flat views look far: the haze of a steep view would hide the distance.
	var haze: float = value.call("haze", -1.0)
	if haze <= 0.0:
		haze = maxf(distance / maxf(sin(pitch), 0.2), 100.0)

	var rig: Node3D = main.camera_rig
	var camera: Camera3D = main.camera
	if _player_view():
		# The rig does what it does in a match; nothing is placed by hand.
		camera.fov = rig.fov_deg
		main.atmosphere.dof_focus = -1.0
		main.atmosphere.dof_elevation = -1.0
		rig.snap_to(Vector3(target.x, 0.0, target.z), distance, yaw)
		# Never the player's tilt (prompt 096): the shots stay the same;
		# a shot may name its elevation (prompt 246).
		rig.snap_tilt(_shot_tilt(rig))
		return
	# The depth of field is the camera's, not the haze distance's.
	main.atmosphere.dof_focus = distance
	main.atmosphere.dof_elevation = pitch
	# Shadows to the ground at the upper screen edge (prompt 217).
	var edge_shadow: float = distance * rig.edge_depths(pitch, fov).y * rig.SHADOW_PER_REACH
	var ground := Vector3(target.x, main.sim_host.height_at(target.x, target.z), target.z)
	rig.focus = ground
	rig.distance = haze
	rig.target_distance = haze
	rig.yaw = yaw
	rig.target_yaw = yaw
	rig.global_position = ground
	var back := Vector3(0.0, sin(pitch), cos(pitch)).rotated(Vector3.UP, yaw)
	var eye := target + back * distance
	eye.y = maxf(eye.y, main.sim_host.height_at(eye.x, eye.z) + CLEARANCE)
	camera.global_position = eye
	camera.look_at(target, Vector3.UP)
	camera.fov = fov
	camera.near = clampf(distance * 0.02, 0.05, 2.0)
	camera.far = maxf(distance * 4.0, 2500.0)
	if _shot.get("game_camera", false):
		# Shadow distance in steps and the near plane with it, like the
		# game's camera (prompt 090); `--trailer-off=shadowsteps` glides.
		var game_rig: Node3D = main.camera_rig
		# `shadow`: the zoom (m) the shadows are set for, if not `haze`.
		var shadow_zoom: float = value.call("shadow", -1.0)
		var wanted: float = (shadow_zoom if shadow_zoom > 0.0 else haze) * game_rig.shadow_distance_factor
		if shadow_zoom <= 0.0:
			wanted = maxf(wanted, minf(edge_shadow, 500.0))
		if "shadowsteps" in _off:
			main.sun.directional_shadow_max_distance = wanted
		else:
			_shadow_step = game_rig.shadow_step_for(wanted, _shadow_step)
			main.sun.directional_shadow_max_distance = _shadow_step
			camera.near = game_rig.near_for(_shadow_step)
	else:
		main.sun.directional_shadow_max_distance = clampf(maxf(haze * 2.5, edge_shadow), 60.0, 500.0)


## The tilt of a `game_camera` shot: 0 (the zoom's elevation), or what
## reaches its `elevation` (degrees above the horizon; "min": the flattest
## the camera allows, prompt 246). `snap_tilt` keeps it within the limits.
func _shot_tilt(rig: Node3D) -> float:
	var elevation: Variant = _shot.get("elevation", null)
	if elevation == null:
		return 0.0
	if str(elevation) == "min":
		return -PI
	return deg_to_rad(float(elevation)) - rig.base_pitch()


## Whether the shot is taken with the game's camera alone: `game_camera`
## and no key that places the camera freely.
func _player_view() -> bool:
	if not _shot.get("game_camera", false):
		return false
	for key: Dictionary in _shot.get("camera", []):
		for free: String in ["pitch", "lift", "fov", "haze"]:
			if key.has(free):
				return false
	return true


## The point a camera key looks at, right now.
func _look_point(key: Dictionary) -> Vector3:
	var lift := float(key.get("lift", 1.0))
	if key.has("unit"):
		var nodes := _unit_nodes(key["unit"])
		if not nodes.is_empty():
			var sum := Vector3.ZERO
			for node in nodes:
				sum += node.global_position
			return sum / nodes.size() + Vector3.UP * lift
	var at: Vector2 = key.get("at", Vector2.ZERO)
	return Vector3(at.x, main.sim_host.height_at(at.x, at.y) + lift, at.y)


## Driving direction of the key's unit as a camera yaw, smoothed.
func _heading(index: int, key: Dictionary) -> float:
	var nodes := _unit_nodes(key.get("unit", []))
	if nodes.is_empty():
		return _headings.get(index, 0.0)
	var heading: float = nodes[0].rotation.y
	if _headings.has(index):
		heading = lerp_angle(_headings[index], heading, 0.04)
	_headings[index] = heading
	return heading


## The drawn nodes of `[owner, catalog id prefix, index]`: the living units
## of that kind sorted by id, or only the one at `index` (also when it is
## a wreck by now).
func _unit_nodes(spec: Array) -> Array[Node3D]:
	var result: Array[Node3D] = []
	if spec.size() < 2:
		return result
	var host: SimHost = main.sim_host
	var ids := host.unit_ids()
	var owners := host.unit_owners()
	var types := host.unit_type_ids()
	var alive := host.unit_alive()
	var matching: Array[int] = []
	var living: Dictionary[int, bool] = {}
	for i in ids.size():
		if owners[i] == int(spec[0]) and types[i].begins_with(str(spec[1])):
			matching.append(ids[i])
			living[ids[i]] = alive[i] != 0
	matching.sort()
	var index := int(spec[2]) if spec.size() > 2 else -1
	for n in matching.size():
		var id := matching[n]
		if (index < 0 and living[id]) or n == index:
			var node: Node3D = main._unit_nodes.get(id)
			if node != null:
				result.append(node)
	return result


static func _catmull(p0: float, p1: float, p2: float, p3: float, u: float) -> float:
	return 0.5 * ((2.0 * p1) + (-p0 + p2) * u + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * u * u
		+ (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * u * u * u)


# --- Stills ---------------------------------------------------------------------


func _save_stills(t: float) -> void:
	if _stills_left.is_empty() or t < float(_stills_left[0]):
		return
	var at := float(_stills_left.pop_front())
	# The picture of this frame exists after it was drawn.
	await RenderingServer.frame_post_draw
	var image := get_viewport().get_texture().get_image()
	var path := "%s/%s_%04.1f.png" % [_stills_dir, _name, at]
	image.save_png(path)
	print("trailer: still %s" % path)


# --- Scouting -------------------------------------------------------------------


func _scout_step(tick: int) -> void:
	var seconds := _scout_seconds
	if seconds < 0.0:
		seconds = float(_shot.get("start_s", 0.0)) + float(_shot["seconds"])
	var turrets := int(main.blast_effects.counts.get("turret", 0))
	if turrets > _scout_turrets:
		_scout_turrets = turrets
		print("trailer-scout: %6.2f s ammunition explosion, turret %d blown off" % [
			float(tick) / TICK_HZ, turrets])
	if main.map_objects != null:
		for obj_idx: int in main.map_objects.collapse_log:
			if not _scout_collapses.has(obj_idx):
				_scout_collapses[obj_idx] = true
				var inst: Dictionary = main.sim_host.object_instance(obj_idx, main.map_objects.CHUNK_M)
				var pos: Vector3 = inst.get("position", Vector3.ZERO)
				print("trailer-scout: %6.2f s building collapsed idx=%d at (%d, %d)" % [
					float(tick) / TICK_HZ, obj_idx, roundi(pos.x), roundi(pos.z)])
	if tick % (5 * TICK_HZ) < 5 and tick > 0:
		_print_groups(tick)
	if tick >= roundi(seconds * TICK_HZ):
		_print_groups(tick)
		set_process(false)
		get_tree().quit()


func _on_scout_event(event: Dictionary) -> void:
	_scout_counts[event["type"]] = int(_scout_counts.get(event["type"], 0)) + 1
	if event["type"] == "shot" and not _scout_first_shot:
		_scout_first_shot = true
		print("trailer-scout: %6.2f s first shot by %s" % [
			float(main.sim_host.current_tick()) / TICK_HZ, _unit_text(event.get("unit", -1))])
	# Guns (not small arms): who fires when, and what a hit on a unit does.
	var now := float(main.sim_host.current_tick()) / TICK_HZ
	if event["type"] == "shot" and float(event["caliber_mm"]) >= 37.0:
		print("trailer-scout: %6.2f s shot %s %d mm%s" % [now, _unit_text(event["unit"]),
			roundi(event["caliber_mm"]), " (indirect)" if int(event["weapon"]) == 255 else ""])
	if event["type"] == "hit" and float(event["caliber_mm"]) >= 37.0 and event["surface"] == "unit":
		print("trailer-scout: %6.2f s hit %s by %s: %s, damage %d" % [now, _unit_text(event["target"]),
			_unit_text(event["shooter"]), "penetrated" if event["penetrated"] else "bounced",
			int(event["damage"])])
	# Where shells, rockets and bombs come down.
	if event["type"] == "hit" and float(event["caliber_mm"]) >= 100.0 and event["surface"] != "unit":
		var where: Vector3 = event["position"]
		print("trailer-scout: %6.2f s impact %d mm at (%d, %d) on %s" % [now,
			roundi(event["caliber_mm"]), roundi(where.x), roundi(where.z), event["surface"]])
	if event["type"] == "destroyed":
		var at: Vector3 = event["position"]
		print("trailer-scout: %6.2f s destroyed %s at (%d, %d) by %s" % [
			float(main.sim_host.current_tick()) / TICK_HZ, _unit_text(event["unit"]),
			roundi(at.x), roundi(at.z), _unit_text(event["by"])])


## "owner type #index" of a unit id, the index as camera keys count it.
func _unit_text(id: int) -> String:
	var host: SimHost = main.sim_host
	var ids := host.unit_ids()
	var owners := host.unit_owners()
	var types := host.unit_type_ids()
	var at := ids.find(id)
	if at < 0:
		return "unit %d" % id
	var index := 0
	for i in ids.size():
		if owners[i] == owners[at] and types[i] == types[at] and ids[i] < id:
			index += 1
	return "%d %s #%d" % [owners[at], types[at], index]


## Where the living units of every owner and type stand.
func _print_groups(tick: int) -> void:
	var host: SimHost = main.sim_host
	var ids := host.unit_ids()
	var owners := host.unit_owners()
	var types := host.unit_type_ids()
	var alive := host.unit_alive()
	var health := host.unit_health()
	var positions := host.current_positions()
	var groups: Dictionary[String, Array] = {}
	for i in ids.size():
		if alive[i] != 0:
			var key := "%d %s" % [owners[i], types[i]]
			if not groups.has(key):
				groups[key] = []
			# Place and hit points left in percent.
			groups[key].append("(%d, %d) %d%%" % [
				roundi(positions[i].x), roundi(positions[i].z), roundi(health[i] * 100.0)])
	var keys := groups.keys()
	keys.sort()
	var text := ""
	for key: String in keys:
		text += "\n    %s: %s" % [key, groups[key]]
	# Presentation only: how far the grass fire has come (16 m² per cell).
	var fire: Node = main.grass_fire
	if fire != null and fire.ignited > 0:
		text += "\n    grass fire: %d cells burning, %.2f ha burning or burnt" % [
			fire.burning(), fire.ignited * 16.0 / 10000.0]
	print("trailer-scout: %6.2f s  %s%s" % [float(tick) / TICK_HZ, _scout_counts, text])
	_scout_counts.clear()
