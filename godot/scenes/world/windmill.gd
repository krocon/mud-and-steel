extends Node3D
## The windmill (prompt 151) as a node of its own. Presentation only.
##
## `map_objects.gd` does not draw `env_windmill` in its MultiMeshes: the
## sails of an intact mill (`<Variant>_Sails`, whose pivot is the hub; the
## windshaft runs along the model's Y, Godot's Z) turn slowly. They stop for
## good at the first damage (the object's hit points below their maximum),
## and the node shows the damaged or ruin model (`Damaged`, `Ruin`, or
## `PolderDamaged`, `PolderRuin` for the polder mill) when the simulation
## switches the stage.

## Seconds per turn of the sails (a working mill turns its sails some 12 to
## 20 times a minute; slower here, at the game's time factor of 2, so that
## the turning reads as calm from the game's camera).
const TURN_S := 9.0
## Burn marks (`env_char`) per stage.
const CHAR := {"intact": 0.0, "damaged": 0.35, "destroyed": 0.6}

var objects: Node3D
var sim_host: Object
var id := "env_windmill"
var index := -1
var base := Transform3D.IDENTITY
## The design of the map variant ("" for the gallery mill, "Polder").
var design := ""
## The stage drawn now ("intact", "damaged", "destroyed").
var stage := "intact"
## False once it was hit (tools and the self-test).
var turning := true
## The sails' angle (radians).
var angle := 0.0
var _shown: Node3D
var _sails: MeshInstance3D
var _sails_rest := Transform3D.IDENTITY
var _check := 0.0


func setup(objects_node: Node3D, entry: Dictionary, map_variant: String, kind_id := "env_windmill") -> void:
	objects = objects_node
	sim_host = objects.sim_host
	id = kind_id
	index = int(entry.object)
	var heading := deg_to_rad(float(entry.heading_deg))
	base = Transform3D(Basis(Vector3.UP, -heading), entry.position)
	name = "Windmill_%d" % index
	design = "Polder" if map_variant.begins_with("Polder") else ""
	var tail := map_variant.trim_prefix(design)
	stage = {"Damaged": "damaged", "Ruin": "destroyed"}.get(tail, "intact")
	turning = stage == "intact"
	# a different start angle for every mill
	angle = fposmod(float(index) * 0.53, TAU)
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


func _variant(which: String) -> String:
	var tail: String = {"intact": "", "damaged": "Damaged", "destroyed": "Ruin"}[which]
	if design.is_empty():
		return "Intact" if tail.is_empty() else tail
	return design + tail


func _show(which: String) -> void:
	if _shown != null:
		_shown.queue_free()
	_sails = null
	_shown = objects._variant_node(id, _variant(which), base)
	for mesh: GeometryInstance3D in _shown.find_children("*", "GeometryInstance3D", true, false):
		mesh.set_instance_shader_parameter(&"env_char", CHAR[which])
	add_child(_shown)
	if which != "intact":
		return
	var variant := _variant(which)
	for mesh: MeshInstance3D in _shown.find_children("*", "MeshInstance3D", true, false):
		var n := str(mesh.name)
		# The importer may name the sails (the only part with a pivot of
		# its own) after their variant, like the big wheel's wheel.
		if n.ends_with("_Sails") or n == variant:
			_sails = mesh
			_sails_rest = mesh.transform
	_place()


func _process(delta: float) -> void:
	if stage != "intact" or _sails == null:
		return
	_check -= delta
	if _check <= 0.0 and turning and sim_host != null and sim_host.has_method(&"object_state"):
		_check = 0.5
		var state: Dictionary = sim_host.object_state(index)
		if int(state.get("hp", 1)) < int(state.get("max_hp", 0)):
			turning = false
	if not turning:
		return
	angle = fposmod(angle - delta * TAU / TURN_S, TAU)
	_place()


## The sails at `angle` about the windshaft (the model's Y is Godot's Z).
func _place() -> void:
	if _sails == null:
		return
	_sails.transform = _sails_rest * Transform3D(Basis(Vector3.BACK, angle))
