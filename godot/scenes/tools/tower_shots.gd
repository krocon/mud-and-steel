extends Node
## Pictures, camera heights, frame rate and the fight of the iron tower
## (prompt 135), started by `main.gd` on the map `tower_test`:
##
##     just tower-shots [dir]   (-- --tower-shots --out=<dir>)
##     just tower-bench         (-- --tower-bench)
##     just tower-fight [dir]   (-- --scenario=tower_fight.toml --tower-fight --out=<dir>)
##
## `--tower-shots` first prints (and writes to `<out>/camera_heights.txt`)
## the camera height over the ground at every zoom step and at the flattest,
## the normal and the steepest tilt, then saves pictures: every zoom step
## with the focus on the tower's foot (looking north through it), with the
## focus 180 m behind the tower (it stands between camera and focus) and
## from the side (the tower beside the line of sight, whole); a few own
## units stand under the tower and are selected (their rings show through).
## `--tower-bench` measures the frame rate at 35, 110, 350 m and the
## overview over the tower. `--tower-fight` lets the battery shell the
## tower's middle until it falls: a picture every few seconds, at the
## damaged stage, during the fall and of the band afterwards.
## Prompt 137: `--tower-id=<catalog id>` takes the tower of that kind (the
## chimney or the clock tower of `city_landmarks`, `just chimney-fight`)
## instead of the marker `tower`; the views scale with its band.

const WARMUP_FRAMES := 90
const MEASURE_FRAMES := 240
const SETTLE_FRAMES := 45
## The zoom steps of the camera (percent; 100 % = 80 m).
const ZOOMS: Array[float] = [400.0, 300.0, 200.0, 150.0, 100.0, 75.0, 50.0, 25.0]

var main: Node3D
var _out := "build/tower-shots"
## Prompt 137: the kind of tower to take ("": the iron tower at `tower`).
var _tower_id := ""


func _ready() -> void:
	_run()


func _run() -> void:
	get_window().size = Vector2i(1920, 1080)
	main.camera_rig.edge_scroll_enabled = false
	for arg in OS.get_cmdline_user_args():
		if arg.begins_with("--out="):
			_out = arg.trim_prefix("--out=")
		elif arg.begins_with("--tower-id="):
			_tower_id = arg.trim_prefix("--tower-id=")
	DirAccess.make_dir_recursive_absolute(_out)
	var args := OS.get_cmdline_user_args()
	await _frames(30)
	if "--tower-fight" in args:
		await _fight()
	elif "--tower-bench" in args:
		await _bench()
	else:
		await _shots()
	get_tree().quit()


func _tower() -> Vector3:
	var node := _tower_node()
	if _tower_id != "" and node != null:
		return node.base.origin
	var at: Variant = main.sim_host.map_marker("tower")
	var p: Vector3 = at if at != null else Vector3.ZERO
	p.y = main.sim_host.height_at(p.x, p.z)
	return p


## The tower's node (the one of kind `_tower_id`, else the last one).
func _tower_node() -> Node3D:
	var objects: Node3D = main.map_objects
	var found: Node3D = null
	for index: int in objects.towers:
		var node: Node3D = objects.towers[index]
		if _tower_id == "" or str(node.get("id")) == _tower_id:
			found = node
	return found


func _distance(pct: float) -> float:
	var rig: Node3D = main.camera_rig
	return rig.start_distance * 100.0 / pct


func _save(name: String) -> void:
	await _frames(SETTLE_FRAMES)
	var path := _out.path_join(name + ".png")
	get_viewport().get_texture().get_image().save_png(path)
	print("tower-shots: %s" % path)


func _shots() -> void:
	var rig: Node3D = main.camera_rig
	var host: SimHost = main.sim_host
	main.fog_of_war.set_fog_enabled(false)
	var tower := _tower()
	# Camera heights over the ground at every zoom and tilt.
	var lines: Array[String] = ["zoom %   distance m   flattest / normal / steepest: camera height over the ground (m) and elevation (deg)"]
	for pct in [25.0, 50.0, 75.0, 100.0, 150.0, 200.0, 300.0, 400.0, 533.0]:
		var d := _distance(pct)
		var row := "%5.0f   %7.1f  " % [pct, clampf(d, rig.min_distance, rig.max_distance)]
		rig.snap_to(tower + Vector3(0, 0, 150), d, 0.0)
		var limits: Vector2 = rig.tilt_range()
		for tilt in [limits.x, 0.0, limits.y]:
			rig.snap_tilt(tilt)
			var cam: Vector3 = rig.camera.global_position
			var ground: float = host.height_at(cam.x, cam.z)
			row += "   %6.1f m %4.0f°" % [cam.y - ground, rad_to_deg(rig.pitch())]
		lines.append(row)
		rig.snap_tilt(0.0)
	var text := "\n".join(lines)
	print(text)
	var f := FileAccess.open(_out.path_join("camera_heights.txt"), FileAccess.WRITE)
	if f:
		f.store_string(text + "\n")
		f.close()
	# Own units under the tower, selected.
	var ids := host.unit_ids()
	var owners := host.unit_owners()
	var mine: Array[int] = []
	for i in ids.size():
		if owners[i] == host.local_player() and mine.size() < 6:
			mine.append(ids[i])
	main.selection.set_follow(false)
	host.move_units(PackedInt64Array(mine), tower.x, tower.z + 10.0)
	Engine.time_scale = 4.0
	await _frames(1800)
	Engine.time_scale = 1.0
	main.selection.set_selection(mine)
	main.selection.set_follow(false)
	for pct in ZOOMS:
		var d := _distance(pct)
		rig.snap_to(tower, d, 0.0)
		await _save("foot-%03d" % int(pct))
		# The focus beyond the tower: it stands between camera and focus.
		var horizontal := clampf(d, rig.min_distance, rig.max_distance) * cos(rig.base_pitch(d))
		rig.snap_to(tower + Vector3(0, 0, -0.45 * horizontal), d, 0.0)
		await _save("behind-%03d" % int(pct))
	# Beside the line of sight (no fade) and far away: the whole tower.
	# In front of the tower at the flattest tilt: it stands beyond the
	# ground the camera looks at, whole.
	for pct in [25.0, 50.0]:
		rig.snap_to(tower + Vector3(0, 0, 150 if pct < 30.0 else 100), _distance(pct), 0.0)
		rig.snap_tilt(rig.tilt_range().x)
		await _save("front-flat-%03d" % int(pct))
	rig.snap_tilt(0.0)
	rig.snap_to(tower + Vector3(0, 0, 90), 600.0, 0.0)
	await _save("far-600")
	# Flattest and steepest tilt at the start zoom, looking through it.
	var limits: Vector2 = rig.tilt_range()
	for t: Array in [["flat", limits.x], ["steep", limits.y]]:
		rig.snap_to(tower + Vector3(0, 0, -60), _distance(100.0), 0.0)
		rig.snap_tilt(t[1])
		await _save("tilt-%s-100" % t[0])
		rig.snap_to(tower + Vector3(0, 0, -60), _distance(25.0), 0.0)
		rig.snap_tilt(t[1])
		await _save("tilt-%s-025" % t[0])
	rig.snap_tilt(0.0)
	# Overview (Shift + O: up to 1200 m, steepest).
	rig.max_distance = 1200.0
	rig.snap_to(tower, 1200.0, 0.6)
	await _save("overview-1200")
	rig.max_distance = 600.0


func _bench() -> void:
	var rig: Node3D = main.camera_rig
	main.fog_of_war.set_fog_enabled(false)
	DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_DISABLED)
	var tower := _tower()
	print("tower-bench: map '%s', %s" % [main.sim_host.map_name(), RenderingServer.get_video_adapter_name()])
	for view: Array in [["foot", 35.0, Vector3.ZERO], ["behind", 110.0, Vector3(0, 0, -180)],
			["behind", 350.0, Vector3(0, 0, -180)], ["side", 110.0, Vector3(220, 0, 0)], ["overview", 600.0, Vector3.ZERO]]:
		var at: Vector3 = tower + view[2]
		rig.snap_to(at, view[1], 0.0)
		await _frames(WARMUP_FRAMES)
		var began := Time.get_ticks_usec()
		var worst := 0.0
		var last := began
		var draws := 0
		for i in MEASURE_FRAMES:
			var t := float(i) / MEASURE_FRAMES
			rig.snap_to(at + Vector3(0.3, 0.0, -0.25) * float(view[1]) * t, view[1], 0.3 * t)
			await get_tree().process_frame
			var now := Time.get_ticks_usec()
			worst = maxf(worst, (now - last) / 1000.0)
			last = now
			draws += RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_DRAW_CALLS_IN_FRAME)
		var seconds := (Time.get_ticks_usec() - began) / 1e6
		print("tower-bench: %-8s %4.0f m  %6.1f FPS  frame %5.2f ms (worst %5.2f)  %5d draw calls" % [
			view[0], view[1], MEASURE_FRAMES / seconds, seconds * 1000.0 / MEASURE_FRAMES, worst, draws / MEASURE_FRAMES])


func _fight() -> void:
	var host: SimHost = main.sim_host
	var rig: Node3D = main.camera_rig
	main.fog_of_war.set_fog_enabled(false)
	var tower := _tower()
	var ids := host.unit_ids()
	var owners := host.unit_owners()
	var guns: Array[int] = []
	for i in ids.size():
		if owners[i] == host.local_player():
			guns.append(ids[i])
	host.set_hold_fire(PackedInt64Array(ids), true)
	main.selection.set_follow(false)
	var tower_node := _tower_node()
	var index: int = tower_node.index if tower_node else 0
	# the views scale with the band (250 m for the iron tower)
	var k_band := 1.0
	var radius := 30
	if tower_node != null and "kind" in tower_node:
		k_band = clampf(float(tower_node.kind.band_m) / 250.0, 0.4, 1.0)
		radius = 30 if tower_node.id == "env_tower_iron" else 6
	print("tower-fight: tower %d, guns %s" % [index, guns])
	Engine.time_scale = 4.0
	var shot := 0
	var stage := "intact"
	var fallen_at := -1
	var view := func(d: float, yaw: float, at := Vector3.INF) -> void:
		rig.snap_to(tower if at == Vector3.INF else at, d, yaw)
	for step in 4000:
		if step % 150 == 0 and stage != "destroyed":
			host.barrage(PackedInt64Array(guns), tower.x, tower.z, radius, 12, false)
		await _frames(6)
		var state: Dictionary = host.object_state(index)
		var now := str(state.get("stage", ""))
		var changed := now != stage
		stage = now
		if changed and now == "destroyed":
			fallen_at = step
			Engine.time_scale = 1.0
		if fallen_at >= 0:
			# The fall: pictures every half second from the south-east.
			var k := step - fallen_at
			if k % 5 == 0 and k <= 60:
				# From the south-west, flat: it falls to the left.
				view.call(600.0 * k_band, -0.785, tower + Vector3(-40, 0, -40) * k_band)
				rig.snap_tilt(rig.tilt_range().x)
				await _frames(2)
				get_viewport().get_texture().get_image().save_png(_out.path_join("%03d-falling-%02d.png" % [shot, k / 5]))
				shot += 1
			if k > 80:
				break
			continue
		if changed and now == "damaged":
			# The broken top, seen from the side.
			view.call(600.0 * k_band, 0.0, tower + Vector3(0, 0, 90) * k_band)
			await _frames(SETTLE_FRAMES)
			get_viewport().get_texture().get_image().save_png(_out.path_join("%03d-damaged-far.png" % shot))
			shot += 1
		if changed or step % 60 == 0:
			var hp: int = state.get("hp", 0)
			view.call(420.0 * k_band, 0.9)
			await _frames(3)
			get_viewport().get_texture().get_image().save_png(_out.path_join("%03d-%s-hp%d.png" % [shot, now, hp]))
			print("tower-fight: step %d %s hp %d" % [step, now, hp])
			shot += 1
	Engine.time_scale = 1.0
	rig.snap_tilt(0.0)
	await _frames(240)
	# the band's middle and end, wherever it fell
	var dir := Vector3(-0.707, 0.0, -0.707)
	for band: Dictionary in host.debris_bands():
		if int(band.object) == index:
			var h := deg_to_rad(float(band.heading_deg))
			dir = Vector3(sin(h), 0.0, -cos(h))
	var reach := 250.0 * k_band
	for v: Array in [["band-overview", 450.0 * k_band, 0.9, tower + dir * reach * 0.5], ["band-near", 120.0 * k_band, 2.4, tower + dir * reach * 0.5],
			["stumps", 90.0 * k_band, 0.5, Vector3.INF], ["band-end", 80.0 * k_band, 1.4, tower + dir * reach * 0.85]]:
		view.call(v[1], v[2], v[3])
		await _frames(SETTLE_FRAMES)
		get_viewport().get_texture().get_image().save_png(_out.path_join("%03d-%s.png" % [shot, v[0]]))
		shot += 1
	var health := host.unit_health()
	print("tower-fight: unit health after the fall %s" % [health])


func _frames(count: int) -> void:
	for i in count:
		if not DisplayServer.window_can_draw():
			RenderingServer.force_draw(false)
		await get_tree().process_frame
