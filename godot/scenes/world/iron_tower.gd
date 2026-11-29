extends Node3D
## The iron tower (prompt 135) as a node of its own. Presentation only.
##
## `map_objects.gd` does not draw `env_tower_iron` in its MultiMeshes: the
## tower needs a far mesh switched at its own distance, burn marks per
## stage, the band of debris laid into the fall direction and the collapse
## as a short motion. The simulation switches the stage in one tick; here
## the tower buckles and falls over about 6 s:
##
## - at once the four stumps (`Ruin`) stand, and the tower as it stood
##   (`Intact` or `Damaged`) is drawn above 50 m only (instance uniform
##   `tower_clip` of `env_lattice.gdshader`, the camera fade off) on a pivot
##   at 50 m over the middle;
## - it leans a few degrees for a moment (the legs give), then tips over
##   into the fall direction faster and faster and sinks to the ground;
## - when it lies, the band of debris (`Debris`, centered where the
##   simulation's band lies) takes its place, dust rises along the band and
##   the crash is heard.
##
## The camera fade (the part above a height under the camera dissolves when
## the tower stands between the camera and the ground it looks at) is in the
## shader and needs nothing from here.

const ID := "env_tower_iron"
## Distance (m) from which the far mesh (no chords, coarse panels) is drawn.
const FAR_M := 1100.0
## Burn marks (`env_char` of the lattice shader) per stage.
const CHAR := {"intact": 0.0, "damaged": 0.45, "destroyed": 0.6}
## The collapse: buckling, then the fall (seconds), the angle it buckles to
## and the height of the break above which the tower falls.
const BUCKLE_S := 1.2
const FALL_S := 4.6
const BUCKLE_DEG := 5.0
const BREAK_M := 50.0

var objects: Node3D
var sim_host: Object
## Map object index and the transform the map places it at.
var index := -1
var base := Transform3D.IDENTITY
## The stage drawn now ("intact", "damaged", "destroyed").
var stage := "intact"
## True while it falls (tools and the self-test).
var falling := false
## Seconds from the fall's start until the band lies (tools).
var fall_seconds := BUCKLE_S + FALL_S
var _shown: Node3D
var _band: Node3D
var _fall: Node3D


func setup(objects_node: Node3D, entry: Dictionary, map_variant: String) -> void:
	objects = objects_node
	sim_host = objects.sim_host
	index = int(entry.object)
	var heading := deg_to_rad(float(entry.heading_deg))
	base = Transform3D(Basis(Vector3.UP, -heading), entry.position)
	name = "IronTower_%d" % index
	stage = {"Damaged": "damaged", "Ruin": "destroyed"}.get(map_variant, "intact")
	_show(stage)


## Draws the stage of `state` (a dictionary of `take_object_events` /
## `changed_objects`); `animate` lets a destroyed tower fall.
func set_state(state: Dictionary, animate: bool) -> void:
	var next := str(state.stage)
	if next == stage and not (next == "destroyed" and _band == null):
		return
	var before := _shown
	var was := stage
	stage = next
	if next == "destroyed" and animate and before != null and was != "destroyed":
		remove_child(before)
		_shown = null
		_show(next, false)
		_start_fall(before, int(state.fall_deg))
		return
	_show(next)


func _show(which: String, with_band := true) -> void:
	if _shown != null:
		_shown.queue_free()
		_shown = null
	var variant: String = {"intact": "Intact", "damaged": "Damaged", "destroyed": "Ruin"}[which]
	_shown = _variant(variant, which != "destroyed")
	_set_char(_shown, CHAR[which])
	add_child(_shown)
	if which == "destroyed" and with_band:
		_lay_band()


## The model `variant` at the tower's place; with `far`, the far mesh of
## `Intact` beyond FAR_M (and the near meshes up to it).
func _variant(variant: String, far: bool) -> Node3D:
	var node: Node3D = objects._variant_node(ID, variant, base)
	if far and variant == "Intact":
		for mesh: GeometryInstance3D in node.find_children("*", "GeometryInstance3D", true, false):
			mesh.visibility_range_end = FAR_M
			mesh.visibility_range_end_margin = FAR_M * 0.1
			mesh.visibility_range_fade_mode = GeometryInstance3D.VISIBILITY_RANGE_FADE_SELF
		for part: Dictionary in objects._parts(ID, variant):
			if part.lod != "far":
				continue
			var mesh := MeshInstance3D.new()
			mesh.name = "Far"
			mesh.mesh = part.mesh
			mesh.transform = part.transform
			mesh.visibility_range_begin = FAR_M
			mesh.visibility_range_begin_margin = FAR_M * 0.1
			mesh.visibility_range_fade_mode = GeometryInstance3D.VISIBILITY_RANGE_FADE_SELF
			objects._apply_look(mesh)
			node.add_child(mesh)
	return node


## The band of debris where the simulation lies it (its middle and the
## fall direction).
func _lay_band() -> void:
	if _band != null:
		_band.queue_free()
		_band = null
	for band: Dictionary in sim_host.debris_bands():
		if int(band.object) != index:
			continue
		var heading := deg_to_rad(float(band.heading_deg))
		_band = objects._variant_node(ID, "Debris", Transform3D(Basis(Vector3.UP, -heading), band.center))
		_band.name = "Band"
		_set_char(_band, CHAR["destroyed"])
		add_child(_band)
		return


func _set_char(node: Node, amount: float) -> void:
	for mesh: GeometryInstance3D in node.find_children("*", "GeometryInstance3D", true, false):
		mesh.set_instance_shader_parameter(&"env_char", amount)


func _set_param(node: Node, param: StringName, value: float) -> void:
	for mesh: GeometryInstance3D in node.find_children("*", "GeometryInstance3D", true, false):
		mesh.set_instance_shader_parameter(param, value)


## The tower as it stood (`standing`, taken out of the tree) falls towards
## `fall_deg`: drawn above BREAK_M only, on a pivot at that height.
func _start_fall(standing: Node3D, fall_deg: int) -> void:
	falling = true
	# The bases and the rubble at the feet stay with the stumps.
	for part in standing.get_children():
		if str(part.name).ends_with("Floor") or str(part.name).ends_with("Debris"):
			part.queue_free()
	_set_param(standing, &"tower_clip", BREAK_M)
	_set_param(standing, &"tower_nofade", 1.0)
	var pivot := Node3D.new()
	pivot.name = "Falling"
	pivot.position = base.origin + Vector3.UP * BREAK_M
	standing.transform = Transform3D(base.basis, Vector3.DOWN * BREAK_M)
	pivot.add_child(standing)
	add_child(pivot)
	_fall = pivot
	var heading := deg_to_rad(float(fall_deg))
	var direction := Vector3(sin(heading), 0.0, -cos(heading))
	var axis := Vector3.UP.cross(direction).normalized()
	var feet: Array = []
	for corner: Vector2 in [Vector2(1, 1), Vector2(-1, 1), Vector2(1, -1), Vector2(-1, -1)]:
		var p := base.origin + base.basis * Vector3(corner.x * 50.0, 0.0, corner.y * 50.0)
		p.y = sim_host.height_at(p.x, p.z)
		feet.append(p)
	if objects.effects != null and objects.effects.has_method("tower_dust"):
		objects.effects.tower_dust(feet, 0.6)
	_sound(base.origin, 4.0, 0.7)
	var tip := func(t: float) -> void:
		# t: 0..1 over buckling and fall
		var buckle := BUCKLE_S / (BUCKLE_S + FALL_S)
		var angle: float
		var sink := 0.0
		if t < buckle:
			angle = deg_to_rad(BUCKLE_DEG) * smoothstep(0.0, 1.0, t / buckle)
		else:
			var f := (t - buckle) / (1.0 - buckle)
			angle = deg_to_rad(BUCKLE_DEG + (88.0 - BUCKLE_DEG) * f * f)
			sink = BREAK_M * f * f * f
		if is_instance_valid(pivot):
			pivot.basis = Basis(axis, angle)
			pivot.position = base.origin + Vector3.UP * (BREAK_M - sink)
	var tween := pivot.create_tween()
	tween.tween_method(tip, 0.0, 1.0, BUCKLE_S + FALL_S)
	tween.finished.connect(_landed.bind(direction))


func _landed(direction: Vector3) -> void:
	falling = false
	if _fall != null:
		_fall.queue_free()
		_fall = null
	_lay_band()
	var points: Array = []
	for k in 7:
		var p := base.origin + direction * (20.0 + 36.0 * k)
		p.y = sim_host.height_at(p.x, p.z)
		points.append(p)
	if objects.effects != null and objects.effects.has_method("tower_dust"):
		objects.effects.tower_dust(points, 1.0)
	for k in [1, 3, 5]:
		_sound(points[k], 6.0, 0.6 + 0.05 * k)


func _sound(at: Vector3, gain_db: float, pitch: float) -> void:
	var sound: Node = objects.battle_sound
	if sound != null and sound.has_method("play_far"):
		sound.play_far("building_collapse", at, gain_db, pitch)
