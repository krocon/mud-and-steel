extends Node
## Self-test of the map editor (prompt 028), started by the main menu with
## `-- --editor-self-test` (`just editor-selftest`). Lives on the scene tree
## root, so it survives the scene changes it drives. Quits with exit code 0
## (pass) or 1 (fail). Frame counts assume `--fixed-fps 60`.
##
## 1. Opens the editor from the main menu and creates a 256 m map.
## 2. Uses every tool through the same stroke functions as the mouse:
##    raise, lower, smooth, flatten, paint (road, ford), river, objects
##    brush, place (bridge, house, minefield), erase, both start positions,
##    and the mountain tools (prompt 060); checks that
##    the terrain is redrawn per dab and objects and water after strokes.
## 3. Undo and redo (objects and heights), the check (playable), saving to
##    data/maps/editor_selftest/; "Open" shows the map picker with the
##    saved map (prompt 201).
## 4. Back in the menu the map is in the single-player list; the match on it
##    starts with the units at the editor's start positions and the map hash
##    of the check; own tanks drive. Then the test map is deleted again.

const MatchSetup := preload("res://scenes/menu/match_setup.gd")
const MapPreview := preload("res://scenes/menu/map_preview.gd")
const MAP_NAME := "editor_selftest"
const TIMEOUT_MS := 300000

var _errors: PackedStringArray = []
var _started_ms := Time.get_ticks_msec()


func _ready() -> void:
	process_mode = Node.PROCESS_MODE_ALWAYS
	_run()


func _process(_delta: float) -> void:
	if Time.get_ticks_msec() - _started_ms > TIMEOUT_MS:
		_check(false, "editor self-test timed out")
		_finish()


func _run() -> void:
	var menu: Control = await _wait_scene("MainMenu")
	if menu == null:
		_finish()
		return
	_check(menu.editor_button != null and menu.editor_button.is_visible_in_tree(), "no map editor button")
	menu.editor_button.pressed.emit()
	var scene: Node3D = await _wait_scene("MapEditorScene")
	if scene == null:
		_finish()
		return
	scene.open_new(MAP_NAME, 256, "forest")
	scene = await _wait_scene("MapEditorScene", scene)
	if scene == null:
		_finish()
		return
	var editor: MapEditor = scene.editor
	_check(editor.map_name() == MAP_NAME and editor.map_size() == Vector2(256, 256), "new map is %s %s" % [editor.map_name(), editor.map_size()])
	var hash_before: String = editor.validate()["map_hash"]
	_check(scene.terrain.surround != null and scene.terrain.surround.is_active(), "editor: map surround is missing or inactive")
	# Prompt 222: brushes outside the map bounds must never change the map.
	scene.tool = "raise"
	scene.radius = 20.0
	scene.stroke_begin(Vector3(0.0, 0.0, -editor.map_size().y * 0.5 - 30.0))
	scene.stroke_to(Vector3(10.0, 0.0, -editor.map_size().y * 0.5 - 30.0), 0.5)
	scene.stroke_end()
	_check(editor.validate()["map_hash"] == hash_before, "editor: a brush stroke outside the map changed the map")
	await _camera_control_test(scene)
	await _tools_test(scene, editor)
	await _mountain_tools_test(scene, editor)
	await _history_test(scene, editor)

	var report: Dictionary = scene.validate_map()
	_check(report["ok"], "the built map is not playable: %s" % report.get("errors"))
	_check(report["map_hash"] != hash_before, "the map hash did not change")
	# Default weather of the map (prompt 040): the match below plays in it.
	_check(editor.set_map_weather("fog", "evening"), "setting the map weather failed")
	_check(editor.map_weather() == PackedStringArray(["fog", "evening"]), "map weather %s" % editor.map_weather())
	# Purpose of the map (prompt 247): a new map is multiplayer; set two tags.
	_check(editor.map_tags() == PackedStringArray(["multiplayer"]), "new map tags %s" % editor.map_tags())
	_check(not editor.set_map_tags(PackedStringArray(["campaign"])), "an unknown tag was accepted")
	_check(not editor.set_map_tags(PackedStringArray()), "no tags were accepted")
	_check(editor.set_map_tags(PackedStringArray(["demo", "multiplayer"])), "setting the map tags failed")
	_check(editor.map_tags() == PackedStringArray(["multiplayer", "demo"]), "map tags %s" % editor.map_tags())
	_check(scene.save_as(MAP_NAME), "saving failed")
	var dir: String = scene.map_dir(MAP_NAME)
	_check(FileAccess.get_file_as_string(dir.path_join("map.toml")).contains("weather = \"fog\""), "map.toml without the weather")
	_check(FileAccess.get_file_as_string(dir.path_join("map.toml")).contains("tags = [\"multiplayer\", \"demo\"]"), "map.toml without the tags")
	for file in ["map.toml", "height.png", "terrain.png", "objects.csv"]:
		_check(FileAccess.file_exists(dir.path_join(file)), "%s not written" % file)
	var points := FileAccess.get_file_as_string(dir.path_join("mission_points.toml"))
	_check(points.contains("name = \"bridge\"") and points.contains("radius_m = 25") and points.contains("name = \"spawn_1\""), "mission_points.toml: %s" % points)
	_check(scene.save_as("test_small") == false, "the editor overwrote test_small")
	await _open_dialog_test(scene)

	scene.back_to_menu()
	menu = await _wait_scene("MainMenu")
	if menu == null:
		_finish()
		return
	await _play_test(menu, report["map_hash"])
	_finish()


## The camera control of the match HUD (prompt 096) works in the editor:
## a click on E turns the camera east, the home button back north, and
## neither paints on the map.
func _camera_control_test(scene: Node3D) -> void:
	var gizmo: Control = scene.gizmo
	var rig: Node3D = scene.camera_rig
	var editor: MapEditor = scene.editor
	# Headless the window is tiny: give the control a real corner.
	var root := get_tree().root
	var window := root.size
	root.size = Vector2i(1280, 720)
	await _frames(3)
	_check(gizmo != null and gizmo.is_visible_in_tree(), "the editor has no camera control")
	if gizmo == null:
		root.size = window
		return
	var screen := Rect2(Vector2.ZERO, get_viewport().get_visible_rect().size)
	_check(screen.encloses(gizmo.get_global_rect()), "the camera control is outside the editor window: %s" % gizmo.get_global_rect())
	var hash_before: String = editor.validate()["map_hash"]
	_click(gizmo.global_position + gizmo.mark_position(1))
	await _frames(120)
	var forward: Vector3 = -scene.camera.global_transform.basis.z
	forward.y = 0.0
	_check(forward.normalized().dot(Vector3.RIGHT) > 0.9999, "editor: a click on E left the camera looking along %s" % forward.normalized())
	rig.tilt_step(-1.0)
	_click(gizmo.home_button.get_global_rect().get_center())
	await _frames(120)
	_check(absf(angle_difference(rig.yaw, 0.0)) < 0.001 and is_zero_approx(rig.tilt), "editor: home left yaw %.3f, tilt %.3f" % [rig.yaw, rig.tilt])
	rig.snap_to(rig.focus, rig.distance, 0.0)
	_check(editor.validate()["map_hash"] == hash_before, "a click on the camera control changed the map")
	root.size = window
	await _frames(2)


## "Open" is the map picker (prompt 201): it lists the saved map with its
## preview; saving again drops the cached preview; Esc closes the picker.
func _open_dialog_test(scene: Node3D) -> void:
	var built := MapPreview.build_now(MAP_NAME)
	_check(not built.is_empty() and not built.has("error"), "no preview of the saved map: %s" % built.get("error", ""))
	_check(MapPreview.info(MAP_NAME).get("layouts", [{}])[0].get("starts", []).size() >= 2, "the preview of the saved map marks fewer than two starts")
	_check(scene.save_as(MAP_NAME), "saving again failed")
	_check(not MapPreview._loaded.has(MAP_NAME) and not FileAccess.file_exists(MapPreview.CACHE_DIR.path_join(MAP_NAME + ".png")), "saving kept the old preview")
	scene.panel.show_dialog("open")
	await _frames(2)
	var picker: Control = scene.panel.picker
	_check(picker != null and picker.is_visible_in_tree(), "Open shows no map picker")
	if picker == null:
		return
	_check(picker.select(MAP_NAME), "the map picker does not list the saved map")
	# Prompt 247: the editor opens test maps without the developer switch.
	_check(picker.select("canal_test"), "the editor's map picker hides the test map canal_test")
	_check(picker.select(MAP_NAME), "the map picker lost the saved map")
	await _frames(2)
	_check(picker.preview.map_name == MAP_NAME, "the picker's details show %s" % picker.preview.map_name)
	picker.cancel()
	await _frames(2)
	_check(scene.panel.picker == null, "the map picker did not close")
	print("editor self-test: Open shows the map picker with the saved map")


func _click(at: Vector2) -> void:
	for pressed: bool in [true, false]:
		var event := InputEventMouseButton.new()
		event.button_index = MOUSE_BUTTON_LEFT
		event.position = at
		event.global_position = at
		event.pressed = pressed
		get_viewport().push_input(event)


func _tools_test(scene: Node3D, editor: MapEditor) -> void:
	var updates: int = scene.terrain.region_updates
	scene.radius = 25.0
	scene.strength = 0.5
	scene.tool = "raise"
	scene.stroke(_points([Vector2(-70, -70), Vector2(-68, -70), Vector2(-70, -68), Vector2(-72, -70)], editor), 0.5)
	var hill := editor.height_at(-70, -70)
	_check(hill > 1.0, "raise: hill only %.2f m" % hill)
	_check(scene.terrain.region_updates >= updates + 4, "terrain not redrawn per dab")
	var sample: Vector2i = scene.terrain.sample_of(Vector3(-70, 0, -70))
	_check(absf(scene.terrain.displayed_height(sample.x, sample.y) - hill) < 0.01, "terrain shows %.2f m instead of %.2f m" % [scene.terrain.displayed_height(sample.x, sample.y), hill])

	scene.radius = 15.0
	scene.tool = "lower"
	scene.stroke(_points([Vector2(-70, 70), Vector2(-70, 72)], editor), 0.5)
	_check(editor.height_at(-70, 70) < -0.5, "lower: %.2f m" % editor.height_at(-70, 70))
	scene.tool = "smooth"
	var peak := editor.height_at(-70, -70)
	scene.stroke(_points([Vector2(-70, -70), Vector2(-70, -70)], editor), 0.2)
	_check(editor.height_at(-70, -70) < peak, "smooth did not lower the peak")
	scene.tool = "flatten"
	scene.radius = 12.0
	var level := editor.height_at(-70, -58)
	scene.stroke(_points([Vector2(-70, -58), Vector2(-66, -58), Vector2(-74, -58)], editor), 1.0)
	_check(absf(editor.height_at(-66, -58) - level) < 0.05, "flatten: %.2f m, wanted %.2f m" % [editor.height_at(-66, -58), level])

	# Road from the house to the meadow, river with a ford and a bridge.
	scene.tool = "paint"
	scene.terrain_id = 2
	scene.radius = 4.0
	scene.stroke(_line(Vector2(60, 80), Vector2(10, 70), 2.0, editor))
	_check(editor.terrain_at(35, 75) == 2, "no road painted")
	# Tall grass (prompt 073): painted like any terrain, in the palette with
	# its own color, and the decoration plants it.
	scene.terrain_id = 8
	scene.radius = 8.0
	scene.stroke(_line(Vector2(-40, 20), Vector2(-20, 20), 2.0, editor))
	_check(editor.terrain_at(-30, 20) == 8, "no tall grass painted: terrain %d" % editor.terrain_at(-30, 20))
	_check(editor.terrain_names().size() > 8 and editor.terrain_names()[8] == "tall_grass", "tall grass missing in the palette")
	_check(editor.terrain_colors().size() == editor.terrain_names().size(), "palette without colors")
	# Fields (prompt 088) can be painted.
	for field: String in ["field_grain", "field_green", "field_ploughed"]:
		_check(field in editor.terrain_names(), "%s missing in the palette" % field)
	var tall: Array = editor.scatter_deco(-48.0, 8.0, 32.0, 0.44, 71, PackedFloat32Array([0, 0, 0, 0, 0, 0, 0, 0, 1]),
		1.0, 0.0, PackedFloat32Array([1.0]), Vector2.ONE, 0.0, Vector2.ZERO, 1.1)
	_check(not tall.is_empty() and (tall[0] as PackedFloat32Array).size() > 12 * 100, "no tall grass plants scattered")
	scene.terrain_id = 2
	scene.tool = "river"
	scene.radius = 10.0
	scene.strength = 0.5
	scene.stroke(_line(Vector2(90, -128), Vector2(90, 128), 3.0, editor))
	_check(editor.terrain_at(90, 20) == 7 and editor.height_at(90, 20) < -1.0, "river: terrain %d at %.2f m" % [editor.terrain_at(90, 20), editor.height_at(90, 20)])
	_check(scene.water.triangle_count > 0, "no water surface after the river")
	scene.tool = "paint"
	scene.terrain_id = 6
	scene.radius = 6.0
	scene.stroke(_line(Vector2(76, 0), Vector2(104, 0), 2.0, editor))
	_check(editor.terrain_at(90, 0) == 6, "no ford")
	scene.tool = "place"
	scene.place_kind = "env_bridge_stone:Arch2"
	scene.place_heading = 90
	scene.stroke(_points([Vector2(90, -62)], editor))

	# A wood, then thin it out.
	scene.tool = "scatter"
	scene.scatter_preset = "Deciduous wood"
	scene.density = 400.0
	scene.radius = 15.0
	scene.stroke(_line(Vector2(-70, 0), Vector2(-40, 0), 4.0, editor))
	var trees := editor.object_count()
	_check(trees > 15, "objects brush placed only %d trees" % trees)
	scene.tool = "erase"
	scene.radius = 5.0
	scene.stroke(_points([Vector2(-55, 0)], editor))
	_check(editor.object_count() < trees, "erase removed nothing")
	_check(scene.map_objects.object_instances == editor.object_count(), "objects drawn: %d of %d" % [scene.map_objects.object_instances, editor.object_count()])
	# A hidden minefield (prompt 035): placed and drawn like an object in
	# the editor; a match turns it into neutral mines (checked in the play
	# test).
	var before_mines := editor.object_count()
	scene.tool = "place"
	scene.place_kind = "fort_mine_ap:Mine"
	scene.place_heading = 0
	scene.stroke(_points([Vector2(40, -40)], editor))
	_check(editor.object_count() == before_mines + 1, "the minefield was not placed")
	_check(scene.map_objects.object_instances == editor.object_count(), "minefield not drawn in the editor")
	# A strongpoint (prompt 052): a marker with an outline; a second click
	# on it removes it, a third adds it again (the play test checks it).
	scene.tool = "strongpoint"
	scene.stroke(_points([Vector2(-40, 30)], editor))
	_check(editor.strongpoints().size() == 1 and scene.strongpoint_outlines == 1, "strongpoint not placed")
	scene.stroke(_points([Vector2(-42, 31)], editor))
	_check(editor.strongpoints().is_empty(), "a click on the strongpoint did not remove it")
	scene.stroke(_points([Vector2(-40, 30)], editor))
	_check(editor.strongpoints().size() == 1, "strongpoint not placed again")
	# Mission places (prompt 039): a named trigger area, a numbered spawn
	# point; a click into the area removes it, the next adds it again.
	scene.tool = "mission_area"
	scene.radius = 25.0
	scene.mission_point_name = "bridge"
	scene.stroke(_points([Vector2(0, -30)], editor))
	scene.tool = "mission_spawn"
	scene.mission_point_name = ""
	scene.stroke(_points([Vector2(30, 40)], editor))
	var places: Array = editor.mission_points()
	_check(places.size() == 2 and places[0]["name"] == "bridge" and places[1]["name"] == "spawn_1", "mission places %s" % [places])
	_check(scene.mission_points_drawn == 2, "mission places drawn: %d" % scene.mission_points_drawn)
	scene.tool = "mission_area"
	scene.stroke(_points([Vector2(5, -25)], editor))
	_check(editor.mission_points().size() == 1, "a click into the area did not remove it")
	scene.mission_point_name = "bridge"
	scene.stroke(_points([Vector2(0, -30)], editor))
	_check(editor.mission_points().size() == 2, "trigger area not placed again")

	for player in 2:
		scene.tool = "start%d" % player
		scene.stroke(_points([Vector2(20, 70) if player == 0 else Vector2(-20, -70)], editor))
	var starts := editor.start_positions()
	_check(Vector2(starts[0].x, starts[0].z) == Vector2(20, 70) and Vector2(starts[1].x, starts[1].z) == Vector2(-20, -70), "start positions %s" % starts)
	_check(scene.has_node("Start0") and scene.has_node("Start1"), "start markers missing")
	# A third start gets the usual team (prompt 037); the panel changes it.
	scene.tool = "start2"
	scene.stroke(_points([Vector2(60, 70)], editor))
	_check(editor.start_teams() == {2: 0}, "start teams %s" % [editor.start_teams()])
	scene.set_start_team(1)
	_check(editor.start_teams() == {2: 1} and scene.has_node("Start2"), "start team not changed: %s" % [editor.start_teams()])
	# Prompt 182: a start variant gets its own starts; the standard ones stay.
	var variant: String = scene.add_variant()
	_check(not variant.is_empty() and editor.variants().size() == 2 and editor.active_variant() == 1, "start variant not added: %s" % [editor.variants()])
	scene.tool = "start0"
	scene.stroke(_points([Vector2(-60, 0)], editor))
	var moved := editor.start_positions()
	_check(Vector2(moved[0].x, moved[0].z) == Vector2(-60, 0), "variant start not set: %s" % moved)
	scene.select_variant(0)
	var standard := editor.start_positions()
	_check(Vector2(standard[0].x, standard[0].z) == Vector2(20, 70), "the variant moved the standard start: %s" % standard)
	scene.select_variant(1)
	scene.remove_variant()
	_check(editor.variants().size() == 1 and editor.active_variant() == 0, "start variant not removed: %s" % [editor.variants()])
	await _frames(5)


## Prompt 060: ridge, valley, terrace and a road up the ridge, east of the
## starts (paths between them stay open).
func _mountain_tools_test(scene: Node3D, editor: MapEditor) -> void:
	scene.radius = 18.0
	scene.strength = 1.0
	scene.tool = "ridge"
	for k in 4:
		scene.stroke(_line(Vector2(35, -112), Vector2(70, -112), 3.0, editor), 0.5)
	var crest := editor.height_at(52, -112)
	_check(crest > 8.0, "ridge: crest only %.2f m" % crest)
	_check(editor.height_at(52, -103) < crest - 2.0, "ridge: no sharp crest")
	scene.tool = "valley"
	scene.stroke(_line(Vector2(40, -40), Vector2(60, -40), 3.0, editor), 0.5)
	_check(editor.height_at(50, -40) < -1.0, "valley: %.2f m" % editor.height_at(50, -40))
	scene.tool = "terrace"
	scene.radius = 10.0
	scene.stroke(_points([Vector2(52, -112), Vector2(52, -112), Vector2(52, -112)], editor), 1.0)
	var bench := editor.height_at(52, -112)
	_check(absf(bench - roundf(bench / 5.0) * 5.0) < 0.05, "terrace: %.2f m is not on a 5 m step" % bench)
	# A road from the foot of the ridge up its flank: never steeper than
	# the road grade between two points 4 m apart.
	scene.tool = "road"
	scene.terrain_id = 2
	scene.radius = 8.0
	scene.stroke(_line(Vector2(30, -88), Vector2(75, -100), 2.0, editor))
	_check(editor.terrain_at(52, -94) == 2, "road on the slope not painted")
	var worst := 0.0
	for k in 9:
		var a := Vector2(34, -89).lerp(Vector2(70, -98.6), k / 9.0)
		var b := Vector2(34, -89).lerp(Vector2(70, -98.6), (k + 1) / 9.0)
		worst = maxf(worst, absf(editor.height_at(b.x, b.y) - editor.height_at(a.x, a.y)) / a.distance_to(b))
	_check(worst <= scene.ROAD_GRADE + 0.03, "road grade %.2f" % worst)
	await _frames(2)


func _history_test(scene: Node3D, editor: MapEditor) -> void:
	scene.tool = "place"
	scene.place_kind = "env_house_farm:Intact"
	scene.place_heading = 180
	scene.stroke(_points([Vector2(60, 86)], editor))
	var count := editor.object_count()
	var rebuilds: int = scene.world_rebuilds
	scene.undo()
	_check(editor.object_count() == count - 1, "undo kept the house")
	_check(scene.world_rebuilds > rebuilds and scene.map_objects.object_instances == count - 1, "objects not redrawn after undo")
	scene.redo()
	_check(editor.object_count() == count, "redo did not bring the house back")
	# Prompt 059: a compound and the village brush, each one undo step.
	scene.tool = "compound"
	scene.compound_name = "merchant_yard"
	scene.place_heading = 90
	scene.stroke(_points([Vector2(-60, 60)], editor))
	_check(editor.object_count() > count + 15, "compound placed %d objects" % (editor.object_count() - count))
	scene.undo()
	_check(editor.object_count() == count, "undo kept the compound")
	scene.tool = "village"
	scene.radius = 40.0
	scene.stroke(_points([Vector2(-60, 60)], editor))
	_check(editor.object_count() > count + 30, "village brush placed %d objects" % (editor.object_count() - count))
	scene.undo()
	_check(editor.object_count() == count, "undo kept the village")
	# Prompt 120: the Mediterranean village brush and a farmstead.
	scene.tool = "village_med"
	scene.stroke(_points([Vector2(-60, 60)], editor))
	_check(editor.object_count() > count + 20, "Mediterranean village brush placed %d objects" % (editor.object_count() - count))
	scene.undo()
	_check(editor.object_count() == count, "undo kept the Mediterranean village")
	scene.tool = "compound"
	scene.compound_name = "med_casale"
	scene.place_heading = 0
	scene.stroke(_points([Vector2(-60, 60)], editor))
	_check(editor.object_count() > count + 20, "farmstead placed %d objects" % (editor.object_count() - count))
	scene.undo()
	_check(editor.object_count() == count, "undo kept the farmstead")
	# Heights: undo a raise, the terrain shows the old height again.
	var before := editor.height_at(0, -20)
	scene.tool = "raise"
	scene.radius = 8.0
	scene.stroke(_points([Vector2(0, -20), Vector2(0, -20)], editor), 1.0)
	_check(editor.height_at(0, -20) > before + 0.5, "raise for undo failed")
	scene.undo()
	var sample: Vector2i = scene.terrain.sample_of(Vector3(0, 0, -20))
	_check(is_equal_approx(editor.height_at(0, -20), before), "undo did not restore the height")
	_check(absf(scene.terrain.displayed_height(sample.x, sample.y) - before) < 0.01, "terrain not redrawn after undo")
	_check(editor.redo_steps() == 1, "redo steps %d" % editor.redo_steps())
	await _frames(2)


func _play_test(menu: Control, map_hash: String) -> void:
	var maps := MatchSetup.available_maps()
	var index := maps.find(MAP_NAME)
	_check(index >= 0, "the saved map is not in the single-player list %s" % maps)
	if index < 0:
		return
	menu.show_screen("skirmish")
	await _frames(2)
	menu.select_map(MAP_NAME)
	# The fixed armies of the demo (prompt 023 made base building the default).
	menu.mode_option.select(MatchSetup.MODES.keys().find("battle"))
	menu.start_button.pressed.emit()
	var main: Node3D = await _wait_scene("Main")
	if main == null:
		return
	for i in 600:
		if main._loaded:
			break
		await get_tree().process_frame
	var host: SimHost = main.sim_host
	# The minefield of the edit test: hidden mines, nobody knows them.
	_check(host.all_mines_count() > 0, "the map's minefield has no mines in the match")
	# The strongpoint marker became neutral works in the first tick
	# (prompt 052).
	for i in 120:
		if host.current_tick() > 1:
			break
		await get_tree().process_frame
	var works := host.field_works()
	_check(works.filter(func(w: Dictionary) -> bool: return w.kind == "trench").size() >= 8,
		"the map's strongpoint has %d works in the match" % works.size())
	_check(host.known_mines().is_empty(), "the map's hidden mines are known")
	_check(host.map_name() == MAP_NAME, "match runs on '%s'" % host.map_name())
	_check(host.map_hash() == map_hash, "match map hash %s, editor check %s" % [host.map_hash(), map_hash])
	var weather: Dictionary = host.weather_info()
	_check(weather.get("weather") == "fog" and weather.get("daytime") == "evening", "match weather %s, map default fog in the evening" % weather)
	var ids := host.unit_ids()
	var owners := host.unit_owners()
	var own := PackedInt64Array()
	for i in ids.size():
		if owners[i] == host.local_player():
			own.append(ids[i])
	var positions := host.current_positions()
	_check(not own.is_empty() and Vector2(positions[0].x - 20, positions[0].z - 70).length() < 30.0, "first unit at %s, start at (20, 70)" % positions[0])
	host.move_units(own, 20.0, 20.0)
	var tick := host.current_tick()
	await _frames(240)
	_check(host.current_tick() > tick + 60, "the match does not run (tick %d)" % host.current_tick())
	var moved := 0
	var now := host.current_positions()
	for i in ids.size():
		if owners[i] == host.local_player() and now[i].distance_to(positions[i]) > 2.0:
			moved += 1
	_check(moved >= 4, "only %d tanks drove" % moved)
	print("editor self-test: match on '%s' ok (map hash %s, %s in the %s, %d tanks drove, tick %d)" % [MAP_NAME, map_hash, weather.get("weather"), weather.get("daytime"), moved, host.current_tick()])


func _finish() -> void:
	set_process(false)
	_delete_map()
	var ok := _errors.is_empty()
	print("editor self-test %s: %s" % ["PASSED" if ok else "FAILED", "menu, tools, undo/redo, check, save, single-player match ok" if ok else " ".join(_errors)])
	get_tree().quit(0 if ok else 1)


func _delete_map() -> void:
	MapPreview.invalidate(MAP_NAME)
	var dir := GamePaths.user_maps_dir().path_join(MAP_NAME)
	if not DirAccess.dir_exists_absolute(dir):
		return
	for file in DirAccess.get_files_at(dir):
		DirAccess.remove_absolute(dir.path_join(file))
	DirAccess.remove_absolute(dir)


func _check(condition: bool, message: String) -> void:
	if not condition:
		_errors.append(message + ".")
		push_error("editor self-test: " + message)


## Ground points (with height) of map points.
func _points(points: Array[Vector2], editor: MapEditor) -> Array:
	var out := []
	for p in points:
		out.append(Vector3(p.x, editor.height_at(p.x, p.y), p.y))
	return out


func _line(a: Vector2, b: Vector2, step: float, editor: MapEditor) -> Array:
	var points: Array[Vector2] = []
	var n := maxi(ceili(a.distance_to(b) / step), 1)
	for k in n + 1:
		points.append(a.lerp(b, float(k) / n))
	return _points(points, editor)


## Waits for the scene `scene_name` (a new instance, not `old`).
func _wait_scene(scene_name: String, old: Node = null) -> Node:
	for i in 600:
		var scene := get_tree().current_scene
		if scene != null and scene != old and is_instance_valid(scene) and scene.name == scene_name and scene.is_node_ready():
			await _frames(2)
			return scene
		await get_tree().process_frame
	_check(false, "scene %s did not appear" % scene_name)
	return null


func _frames(count: int) -> void:
	for i in count:
		await get_tree().process_frame
