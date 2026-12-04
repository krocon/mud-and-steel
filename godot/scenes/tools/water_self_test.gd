extends RefCounted
## Self-test part for water and bridges (prompt 014), run by `self_test.gd`
## with its helpers (`_check`, `_frames`, `_ids_of`, `_positions_of`,
## `_moving`).
##
## - The water mesh exists, its level lies between the river bed and the
##   bridge decks.
## - Every bridge model stands with its deck (glTF extra `deck_height_m`) at
##   the simulation's deck height.
## - A tank drives over the stone bridge to the other bank and stands on the
##   deck at the deck height of the simulation while it crosses.

const MapObjects := preload("res://scenes/world/map_objects.gd")
const TIME_SCALE := 4.0


func run(test: Node) -> void:
	var main: Node3D = test.main
	var sim_host: SimHost = main.sim_host
	var bridges: Array[Dictionary] = sim_host.bridges()
	test._check(bridges.size() >= 2, "expected bridges on '%s', got %d" % [sim_host.map_name(), bridges.size()])
	test._check(main.water.triangle_count > 0, "no water mesh")
	_check_colors(test)
	await _check_zoom_motion(test)
	var stone: Dictionary = {}
	for b in bridges:
		if b.kind == "env_bridge_stone" and stone.is_empty():
			stone = b
		var c: Vector3 = b.center
		var level := sim_host.water_level_at(c.x, c.z)
		var ground := _ground(sim_host, c)
		test._check(level > ground and level < c.y - 0.5,
			"bridge %s: water level %.2f not between bed %.2f and deck %.2f" % [b.variant, level, ground, c.y])
		_check_model(test, main, b)
	if stone.is_empty():
		return

	# Drive a tank to the west end, then over the bridge to the east.
	# An own tank that is still alive.
	var tank: int = -1
	var alive: PackedByteArray = sim_host.unit_alive()
	var all_ids := sim_host.unit_ids()
	for id: int in test._ids_of(true):
		for i in all_ids.size():
			if all_ids[i] == id and alive[i] != 0 and tank < 0:
				tank = id
	if tank < 0:
		test._check(false, "no own tank left for the bridge drive")
		return
	var tanks: Array[int] = [tank]
	var axis := _axis(stone)
	var center: Vector3 = stone.center
	var west: Vector3 = center - axis * (stone.half_length + 24.0)
	var east: Vector3 = center + axis * (stone.half_length + 20.0)
	Engine.time_scale = TIME_SCALE
	await _drive(test, tanks, west)
	var on_deck := 0
	var worst := 0.0
	sim_host.move_units(PackedInt64Array(tanks), east.x, east.z)
	var deadline := sim_host.current_tick() + 20 * 120
	var started := false
	while sim_host.current_tick() < deadline:
		await test.get_tree().process_frame
		var p: Vector3 = test._positions_of(tanks)[0]
		var local := _local(stone, p)
		if absf(local.x) < stone.half_length - 1.0 and absf(local.y) < stone.half_width:
			on_deck += 1
			var t: float = (local.x + stone.half_length) / (2.0 * stone.half_length)
			# The surface is the deck, never below the ground (abutments).
			var deck: float = maxf(lerpf(stone.height_start, stone.height_end, t), _ground(sim_host, p))
			worst = maxf(worst, absf(p.y - deck))
		var moving: bool = test._moving(tanks)
		started = started or moving
		if started and not moving:
			break
	Engine.time_scale = 1.0
	var end: Vector3 = test._positions_of(tanks)[0]
	test._check(on_deck > 0, "tank never drove on the stone bridge deck")
	test._check(worst < 0.01, "tank %.3f m off the deck height" % worst)
	test._check(Vector2(end.x, end.z).distance_to(Vector2(east.x, east.z)) < 3.0,
		"tank stopped at %s, expected %s beyond the bridge" % [end, east])
	print("self-test: water and bridges ok (%d bridges, %d water triangles, %d frames on the deck, %s)" % [
		bridges.size(), main.water.triangle_count, on_deck, end
	])


func _drive(test: Node, tanks: Array[int], target: Vector3) -> void:
	var sim_host: SimHost = test.main.sim_host
	sim_host.move_units(PackedInt64Array(tanks), target.x, target.z)
	var deadline := sim_host.current_tick() + 20 * 120
	var started := false
	while sim_host.current_tick() < deadline:
		await test.get_tree().process_frame
		var moving: bool = test._moving(tanks)
		started = started or moving
		if started and not moving:
			return


## Unit vector along the deck (sim heading: clockwise from north = -Z).
func _axis(bridge: Dictionary) -> Vector3:
	var h := deg_to_rad(float(bridge.heading_deg))
	return Vector3(sin(h), 0.0, -cos(h))


## Position along (x) and across (y) the deck, relative to its center.
func _local(bridge: Dictionary, p: Vector3) -> Vector2:
	var axis := _axis(bridge)
	var center: Vector3 = bridge.center
	var d: Vector3 = p - center
	return Vector2(d.x * axis.x + d.z * axis.z, d.x * -axis.z + d.z * axis.x)


func _ground(sim_host: SimHost, p: Vector3) -> float:
	return sim_host.ground_height_at(p.x, p.z)


## The model of `bridge` stands with its deck on the simulation's deck: the
## instance (from `object_groups`, as `map_objects.gd` uses it) stands at the
## deck height, and every part of the model is lowered by its own deck
## height. (Headless runs have no MultiMesh data to read back.)
func _check_model(test: Node, main: Node3D, bridge: Dictionary) -> void:
	var sim_host: SimHost = main.sim_host
	var c: Vector3 = bridge.center
	var kinds := sim_host.object_kinds()
	var kind := kinds.find("%s:%s" % [bridge.kind, bridge.variant])
	var instance := false
	for group: Dictionary in sim_host.object_groups(128.0):
		if group.kind != kind:
			continue
		var buffer: PackedFloat32Array = group.buffer
		for o in range(0, buffer.size(), 12):
			if Vector2(buffer[o + 3], buffer[o + 11]).distance_to(Vector2(c.x, c.z)) < 0.5:
				instance = true
				test._check(absf(buffer[o + 7] - c.y) < 0.01,
					"bridge %s placed at %.3f, deck at %.3f" % [bridge.variant, buffer[o + 7], c.y])
	test._check(instance, "no instance of bridge %s %s" % [bridge.kind, bridge.variant])
	var model := (load("res://assets/models/neutral/%s.glb" % bridge.kind) as PackedScene).instantiate()
	var deck_height := MapObjects._deck_height(EnvLook.variant_node(model, bridge.variant))
	model.free()
	var parts: Array = main.map_objects._parts(bridge.kind, bridge.variant)
	test._check(deck_height > 0.0 and not parts.is_empty(), "bridge %s: no parts or deck height" % bridge.variant)
	for part: Dictionary in parts:
		var t: Transform3D = part.transform
		test._check(absf(t.origin.y + deck_height) < 0.01,
			"bridge %s part %s lowered by %.3f, deck height %.3f" % [bridge.variant, part.name, -t.origin.y, deck_height])


## Prompt 091: in every biome the water is blue (shallow, deep and the band
## along the banks), the band is lighter than the shallow water and the
## deep water darker; red light is absorbed first.
func _check_colors(test: Node) -> void:
	for biome: String in ["forest", "desert", "winter", "mediterranean"]:
		var preset: Resource = load("res://assets/biomes/%s.tres" % biome)
		for field: String in ["water_shallow", "water_deep", "water_shore"]:
			var c: Color = preset.get(field)
			test._check(c.b > c.r and c.b > c.g, "%s: %s %s is not blue" % [biome, field, c])
		var shallow: Color = preset.water_shallow
		var deep: Color = preset.water_deep
		var shore: Color = preset.water_shore
		test._check(shore.get_luminance() > shallow.get_luminance() * 1.5,
			"%s: the shore band is not lighter than the shallow water" % biome)
		test._check(deep.get_luminance() < shallow.get_luminance(), "%s: deep water is not darker than shallow" % biome)
		var absorb: Vector3 = preset.water_absorb
		test._check(absorb.x < absorb.y and absorb.y <= absorb.z, "%s: water does not absorb red first" % biome)


## Water animates at zoom >= 50 % and stays frozen without jumping at zoom < 50 %.
func _check_zoom_motion(test: Node) -> void:
	var main: Node3D = test.main
	var rig: Node3D = main.camera_rig
	var atmos: Node = main.atmosphere
	var saved_focus: Vector3 = rig.focus
	var saved_distance: float = rig.distance
	var saved_yaw: float = rig.yaw
	# At 50 % zoom (distance = 2 * start_distance), water_time advances.
	rig.snap_to(saved_focus, rig.start_distance * 2.0, saved_yaw)
	await test.get_tree().process_frame
	var t_at_50: float = atmos.water_time
	for _i in 3:
		await test.get_tree().process_frame
	test._check(atmos.water_time > t_at_50,
		"water did not animate at 50 %% zoom (%.4f -> %.4f)" % [t_at_50, atmos.water_time])
	# Below 50 % zoom (49 %, right across the boundary), water_time freezes.
	rig.snap_to(saved_focus, rig.start_distance * 100.0 / 49.0, saved_yaw)
	await test.get_tree().process_frame
	var t_frozen: float = atmos.water_time
	for _i in 4:
		await test.get_tree().process_frame
	test._check(is_equal_approx(atmos.water_time, t_frozen),
		"water moved below 50 %% zoom (%.4f -> %.4f)" % [t_frozen, atmos.water_time])
	# Zooming back in to 100 % resumes from the frozen phase (no jump back to 0).
	rig.snap_to(saved_focus, rig.start_distance, saved_yaw)
	await test.get_tree().process_frame
	for _i in 3:
		await test.get_tree().process_frame
	test._check(atmos.water_time > t_frozen,
		"water did not resume after zooming back in (%.4f -> %.4f)" % [t_frozen, atmos.water_time])
	rig.snap_to(saved_focus, saved_distance, saved_yaw)
