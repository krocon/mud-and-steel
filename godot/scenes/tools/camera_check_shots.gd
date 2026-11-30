extends Node
## Camera check on a map with walls and gorges (prompt 149) as PNG files,
## started by `main.gd` with `-- --camera-check-shots=<dir>`
## (`just camera-check-shots`; every unit holds fire): own units are sent to
## the spots of `--spots=x,y;x,y;...` (map meters; squads and vehicles in
## turn), then each is looked at from every zoom step of `DISTANCES` and
## every quarter turn, with the hidden-unit silhouettes on. Each view is
## saved (`<prefix>_<spot>_<distance>_<yaw>.png`) and the unit is picked at
## its drawn screen position as a click would (`selection._unit_at`; a unit
## in a tunnel at its marker on the surface above it, prompt 150); the
## result per view goes to the log ("picked" / "missed") and a summary per
## spot. Extra arguments (`--map=`, `--daytime=`) pick the scene; `--prefix=`
## names the files. Needs a window. Quits when done.

const Settings := preload("res://scenes/menu/settings.gd")

## Camera distances (m): close, the default, far, the farthest.
const DISTANCES := [30.0, 80.0, 220.0, 600.0]
## Quarter turns of the view (radians).
const YAWS := [0.0, PI * 0.5, PI, PI * 1.5]

var main: Node3D
var dir := ""
var prefix := "check"
var spots: Array[Vector2] = []


func _ready() -> void:
	for arg in OS.get_cmdline_user_args():
		if arg.begins_with("--camera-check-shots="):
			dir = arg.trim_prefix("--camera-check-shots=")
		if arg.begins_with("--prefix="):
			prefix = arg.trim_prefix("--prefix=")
		if arg.begins_with("--spots="):
			for pair in arg.trim_prefix("--spots=").split(";", false):
				var xy := pair.split(",")
				spots.append(Vector2(float(xy[0]), float(xy[1])))
	DirAccess.make_dir_recursive_absolute(dir)
	_run()


func _run() -> void:
	await _frames(20)
	var host: SimHost = main.sim_host
	var squads := _own(host, true)
	var vehicles := _own(host, false)
	var units: Array[int] = []
	for k in spots.size():
		var pool := squads if k % 2 == 1 else vehicles
		if pool.is_empty():
			pool = vehicles if pool == squads else squads
		if pool.is_empty():
			push_error("camera check shots: not enough own units")
			get_tree().quit(1)
			return
		units.append(pool.pop_back())
	for k in spots.size():
		host.move_units(PackedInt64Array([units[k]]), spots[k].x, spots[k].y)
	host.speed = 4.0
	for i in 60:
		await _frames(60)
		var done := true
		for k in spots.size():
			var p := _position(units[k])
			if Vector2(p.x - spots[k].x, p.z - spots[k].y).length() > 12.0:
				done = false
		if done:
			break
	host.speed = 1.0
	await _frames(20)
	Settings.set_value("hidden_units", "own_allies")
	var selection: Node = main.get("selection")
	for k in spots.size():
		var picked := 0
		var p := _position(units[k])
		var tunnel: bool = Array(host.units_in_tunnel()).has(units[k])
		print("camera check: spot %d (%.0f, %.0f): unit %d at (%.0f, %.0f), %.1f m%s" % [
			k, spots[k].x, spots[k].y, units[k], p.x, p.z, p.y,
			", in a tunnel, surface %.1f m" % host.surface_height_at(p.x, p.z) if tunnel else ""])
		for d: float in DISTANCES:
			for yaw: float in YAWS:
				main.camera_rig.snap_to(_position(units[k]), d, yaw)
				await _frames(12)
				var at := _position(units[k])
				if tunnel:
					at.y = host.surface_height_at(at.x, at.z) + 1.2
				var screen: Vector2 = main.camera.unproject_position(at + Vector3.UP * 1.0)
				var hit: int = selection.call("_unit_at", screen, true) if selection != null else -1
				var ok := hit == units[k]
				picked += 1 if ok else 0
				print("camera check: spot %d, %.0f m, yaw %d: %s" % [k, d, roundi(rad_to_deg(yaw)), "picked" if ok else "missed (%d)" % hit])
				await _save("%s_%d_%03d_%03d.png" % [prefix, k, roundi(d), roundi(rad_to_deg(yaw))])
		print("camera check: spot %d picked in %d of %d views" % [k, picked, DISTANCES.size() * YAWS.size()])
	get_tree().quit()


## Living own squads (`squads`) or vehicles, not base buildings.
func _own(host: SimHost, squads: bool) -> Array[int]:
	var ids := host.unit_ids()
	var owners := host.unit_owners()
	var stances := host.unit_stances()
	var alive := host.unit_alive()
	var result: Array[int] = []
	var base_view: Node = main.get("base_view")
	for i in ids.size():
		if owners[i] != host.local_player() or alive[i] == 0 or host.unit_is_crew(ids[i]):
			continue
		if base_view != null and base_view.structures.has(ids[i]):
			continue
		if (stances[i] >= 0) == squads:
			result.append(ids[i])
	return result


func _position(id: int) -> Vector3:
	var host: SimHost = main.sim_host
	var k := Array(host.unit_ids()).find(id)
	return host.current_positions()[k] if k >= 0 else Vector3.ZERO


func _save(file: String) -> void:
	await RenderingServer.frame_post_draw
	var image := get_viewport().get_texture().get_image()
	image.save_png(dir.path_join(file))


func _frames(count: int) -> void:
	for i in count:
		await get_tree().process_frame
