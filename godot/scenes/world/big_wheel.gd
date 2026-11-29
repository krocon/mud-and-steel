extends Node3D
## The big wheel (prompt 137) as a node of its own. Presentation only.
##
## `map_objects.gd` does not draw `env_big_wheel` in its MultiMeshes: the
## intact wheel turns slowly about its axle (`Intact_Wheel`, whose pivot is
## the axle) and its wagons hang upright round it (one MultiMesh of the
## model's `Intact_Wagon` per wagon, placed each frame; `Intact_Wagons`, all
## wagons in one mesh for still pictures, is left out). The wheel stops for good at the
## first damage (the object's hit points below their maximum) and shows the
## `Damaged` or `Ruin` model when the simulation switches the stage.

## Seconds per turn: a rim speed of about 0.75 m/s on the 61 m wheel at the
## game's time factor of 2.
const TURN_S := 130.0
## Sizes of the generator (tools/blender/kit/city_landmarks.py `big_wheel`)
## when the model carries no `wheel_*` extras.
const AXLE_M := 34.3
const RADIUS_M := 30.1
const WAGONS := 30
## Burn marks (`env_char`) per stage.
const CHAR := {"intact": 0.0, "damaged": 0.35, "destroyed": 0.55}

var objects: Node3D
var sim_host: Object
var id := "env_big_wheel"
var index := -1
var base := Transform3D.IDENTITY
## The stage drawn now ("intact", "damaged", "destroyed").
var stage := "intact"
## False once it was hit (tools and the self-test).
var turning := true
## The wheel's angle (radians).
var angle := 0.0
var _shown: Node3D
var _wheel: MeshInstance3D
var _wheel_rest := Transform3D.IDENTITY
var _wagons: Array[MeshInstance3D] = []
var _axle := AXLE_M
var _radius := RADIUS_M
var _count := WAGONS
var _check := 0.0


func setup(objects_node: Node3D, entry: Dictionary, map_variant: String, kind_id := "env_big_wheel") -> void:
	objects = objects_node
	sim_host = objects.sim_host
	id = kind_id
	index = int(entry.object)
	var heading := deg_to_rad(float(entry.heading_deg))
	base = Transform3D(Basis(Vector3.UP, -heading), entry.position)
	name = "BigWheel_%d" % index
	stage = {"Damaged": "damaged", "Ruin": "destroyed"}.get(map_variant, "intact")
	turning = stage == "intact"
	# a different start angle for every wheel
	angle = fposmod(float(index) * 0.37, TAU)
	_show(stage)


## Draws the stage of `state` (a dictionary of `take_object_events` /
## `changed_objects`).
func set_state(state: Dictionary, _animate: bool) -> void:
	var next := str(state.stage)
	if int(state.get("hp", 1)) < int(state.get("max_hp", 0)):
		turning = false
	if next == stage:
		return
	stage = next
	turning = false
	_show(next)


func _show(which: String) -> void:
	if _shown != null:
		_shown.queue_free()
	_wheel = null
	_wagons.clear()
	var variant: String = {"intact": "Intact", "damaged": "Damaged", "destroyed": "Ruin"}[which]
	_shown = objects._variant_node(id, variant, base)
	for mesh: GeometryInstance3D in _shown.find_children("*", "GeometryInstance3D", true, false):
		mesh.set_instance_shader_parameter(&"env_char", CHAR[which])
	add_child(_shown)
	if which != "intact":
		return
	_read_sizes()
	for mesh: MeshInstance3D in _shown.find_children("*", "MeshInstance3D", true, false):
		var n := str(mesh.name)
		# The importer names the wheel (the only part with a pivot of its
		# own) after its variant.
		if n.ends_with("_Wheel") or n == "Intact":
			_wheel = mesh
			_wheel_rest = mesh.transform
		elif n.ends_with("_Wagons"):
			mesh.queue_free()
		elif n.ends_with("_Wagon"):
			for k in _count:
				var wagon := MeshInstance3D.new()
				wagon.name = "Wagon_%d" % k
				wagon.mesh = mesh.mesh
				wagon.cast_shadow = mesh.cast_shadow
				objects._apply_look(wagon)
				_shown.add_child(wagon)
				_wagons.append(wagon)
			mesh.queue_free()
	_place()


## Axle height, wagon radius and count from the model's extras.
func _read_sizes() -> void:
	var model: Node = objects._model(id)
	if model == null:
		return
	for node: Node in model.find_children("*_Wheel", "", true, false):
		if node.has_meta(&"extras"):
			var extras: Dictionary = node.get_meta(&"extras")
			_axle = float(extras.get("wheel_axle_m", AXLE_M))
			_radius = float(extras.get("wheel_radius_m", RADIUS_M))
			_count = int(extras.get("wheel_wagons", WAGONS))
		return


func _process(delta: float) -> void:
	if stage != "intact" or _wheel == null:
		return
	_check -= delta
	if _check <= 0.0 and turning and sim_host != null and sim_host.has_method(&"object_state"):
		_check = 0.5
		var state: Dictionary = sim_host.object_state(index)
		if int(state.get("hp", 1)) < int(state.get("max_hp", 0)):
			turning = false
	if not turning:
		return
	angle = fposmod(angle + delta * TAU / TURN_S, TAU)
	_place()


## The wheel at `angle` and every wagon upright at its place on the rim
## (wagon k at `angle` + k / count of a turn from the bottom).
func _place() -> void:
	if _wheel == null:
		return
	_wheel.transform = _wheel_rest * Transform3D(Basis(Vector3.RIGHT, angle))
	var bottom := Vector3(0.0, _axle - _radius, 0.0)
	for k in _wagons.size():
		var a := -PI / 2.0 + TAU * float(k) / float(_wagons.size()) + angle
		var at := Vector3(0.0, _axle + _radius * sin(a), -_radius * cos(a))
		_wagons[k].position = at - bottom
