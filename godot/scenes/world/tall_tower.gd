extends Node3D
## Tall towers that fall (prompts 135, 137, 139, 141) as nodes of their own:
## the iron tower, the clock tower, the power station chimney, the keep of the
## castle ruin, the lookout tower and the towers of the baroque church.
## Presentation only.
##
## `map_objects.gd` does not draw them in its MultiMeshes: they need a far
## mesh switched at its own distance (the iron tower), burn marks per stage,
## the band of debris laid into the fall direction, the collapse as a short
## motion and, for the masonry towers, the camera fade of env_tall.gdshader
## on their surfaces in place of env.gdshader. The simulation switches the
## stage in one tick; here the tower buckles and falls:
##
## - at once the stump (`Ruin`) stands, and the tower as it stood (`Intact`
##   or `Damaged`) is drawn above `break_m` only (instance uniform
##   `tower_clip`, the camera fade off) on a pivot at that height over the
##   middle;
## - it leans a few degrees for a moment, then tips over into the fall
##   direction faster and faster and sinks to the ground;
## - when it lies, the band of debris (`Debris`, centered where the
##   simulation's band lies, shortened where the band ends at a river)
##   takes its place, dust rises along the band and the crash is heard.
##
## The camera fade (the part above a height under the camera dissolves when
## the tower stands between the camera and the ground it looks at) is in the
## shaders (env_lattice.gdshader, env_tall.gdshaderinc) and needs nothing
## from here.

## Per kind: distance of the far mesh (0: none), height of the break above
## which the tower falls, half the spread of its feet (dust), the length of
## its `Debris` model, the seconds it buckles and falls, whether its
## surfaces take env_tall.gdshader.
const KINDS := {
	"env_tower_iron": {"far_m": 1100.0, "break_m": 50.0, "foot_m": 50.0, "band_m": 250.0,
		"buckle_s": 1.2, "fall_s": 4.6, "tall": false},
	"env_clock_tower": {"far_m": 0.0, "break_m": 24.0, "foot_m": 7.0, "band_m": 96.0,
		"buckle_s": 0.7, "fall_s": 3.4, "tall": true},
	"env_chimney_tall": {"far_m": 0.0, "break_m": 23.75, "foot_m": 6.0, "band_m": 95.0,
		"buckle_s": 0.6, "fall_s": 3.2, "tall": true, "smoke_h": 95.0, "smoke_kind": "chimney_smoke_heavy"},
	"env_chimney_brick": {"far_m": 0.0, "break_m": 13.0, "foot_m": 4.0, "band_m": 52.0,
		"buckle_s": 0.5, "fall_s": 2.6, "tall": true, "smoke_h": 52.0, "smoke_kind": "chimney_smoke_light"},
	# Prompt 139: the keep of the castle ruin and the lookout tower (short
	# enough to need no camera fade).
	"env_ruin_keep": {"far_m": 0.0, "break_m": 7.0, "foot_m": 5.0, "band_m": 28.0,
		"buckle_s": 0.5, "fall_s": 2.0, "tall": false},
	"env_lookout_tower": {"far_m": 0.0, "break_m": 6.75, "foot_m": 3.8, "band_m": 27.0,
		"buckle_s": 0.5, "fall_s": 2.0, "tall": false},
	# Prompt 141: a tower of the baroque church (56 m, the camera fade like the
	# clock tower).
	"env_cathedral_tower": {"far_m": 0.0, "break_m": 14.0, "foot_m": 5.5, "band_m": 56.0,
		"buckle_s": 0.6, "fall_s": 2.8, "tall": true},
}
## Burn marks (`env_char`) per stage.
const CHAR := {"intact": 0.0, "damaged": 0.45, "destroyed": 0.6}
const BUCKLE_DEG := 5.0
const ENV_SHADER := preload("res://assets/shaders/env.gdshader")
const TALL_SHADER := preload("res://assets/shaders/env_tall.gdshader")
const EffectLibrary := preload("res://scenes/world/effect_library.gd")
const GraphicsQuality := preload("res://scenes/world/graphics_quality.gd")
## env.gdshader material -> its env_tall.gdshader twin (shared).
static var _tall_materials: Dictionary = {}

var id := "env_tower_iron"
var kind: Dictionary = KINDS["env_tower_iron"]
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
var fall_seconds := 5.8
var _shown: Node3D
var _band: Node3D
var _fall: Node3D
var _smoke: GPUParticles3D
var _smoke_quality := ""


func setup(objects_node: Node3D, entry: Dictionary, map_variant: String, kind_id := "env_tower_iron") -> void:
	objects = objects_node
	sim_host = objects.sim_host
	id = kind_id
	kind = KINDS.get(id, KINDS["env_tower_iron"])
	fall_seconds = float(kind.buckle_s) + float(kind.fall_s)
	index = int(entry.object)
	var heading := deg_to_rad(float(entry.heading_deg))
	base = Transform3D(Basis(Vector3.UP, -heading), entry.position)
	name = "TallTower_%d" % index
	stage = {"Damaged": "damaged", "Ruin": "destroyed"}.get(map_variant, "intact")
	_show(stage)
	sync_smoke()


## Draws the stage of `state` (a dictionary of `take_object_events` /
## `changed_objects`); `animate` lets a destroyed tower fall.
func set_state(state: Dictionary, animate: bool) -> void:
	var next := str(state.stage)
	if next == stage and not (next == "destroyed" and _band == null):
		return
	var before := _shown
	var was := stage
	stage = next
	sync_smoke()
	if next == "destroyed" and animate and before != null and was != "destroyed":
		remove_child(before)
		_shown = null
		_show(next, false)
		_start_fall(before, int(state.fall_deg))
		return
	_show(next)


## Purely visual factory chimney smoke plumes (prompt 250): active on intact
## industrial stacks in the `factory` look, thinned/off on quality `low`, and
## stopped immediately when the chimney is damaged or destroyed.
func sync_smoke() -> void:
	if not kind.has("smoke_h") or objects == null:
		return
	var quality: String = objects._quality()
	var active: bool = stage == "intact" and not falling and objects.biome == "factory" and quality != "low"
	# On medium brick stacks emit selectively (every second chimney deterministically
	# by map index, plus tall stacks always) so the skyline matches the reference
	# without shrouding the south works.
	if active and id == "env_chimney_brick" and (index % 2 != 0):
		active = false
	if not active:
		if _smoke != null:
			_smoke.emitting = false
			_smoke.queue_free()
			_smoke = null
			_smoke_quality = ""
		return
	if _smoke != null and _smoke_quality == quality:
		_smoke.emitting = true
		return
	if _smoke != null:
		_smoke.queue_free()
		_smoke = null
	var q: Dictionary = GraphicsQuality.settings(quality)
	var factor := float(q.get("fx_particles", 1.0))
	var soft := bool(q.get("fx_soft", true))
	var wind := Vector2(3.6, -2.2)
	if objects.atmosphere != null and objects.atmosphere.get("preset") != null:
		var wd: Vector2 = objects.atmosphere.preset.wind_direction
		if wd.length() > 0.05:
			wind = wd.normalized() * 4.2
	_smoke = EffectLibrary.build(str(kind.smoke_kind), factor, soft, wind)
	_smoke.position = base.origin + Vector3(0.0, float(kind.smoke_h), 0.0)
	_smoke.preprocess = 10.0
	_smoke.emitting = true
	_smoke_quality = quality
	add_child(_smoke)


func _show(which: String, with_band := true) -> void:
	if _shown != null:
		_shown.queue_free()
		_shown = null
	var variant: String = {"intact": "Intact", "damaged": "Damaged", "destroyed": "Ruin"}[which]
	_shown = _variant(variant, which != "destroyed")
	_tall(_shown)
	_set_char(_shown, CHAR[which])
	add_child(_shown)
	if which == "destroyed" and with_band:
		_lay_band()


## The model `variant` at the tower's place; with `far`, the far mesh of
## `Intact` beyond the kind's `far_m` (and the near meshes up to it).
func _variant(variant: String, far: bool) -> Node3D:
	var node: Node3D = objects._variant_node(id, variant, base)
	var far_m: float = kind.far_m
	if far and variant == "Intact" and far_m > 0.0:
		for mesh: GeometryInstance3D in node.find_children("*", "GeometryInstance3D", true, false):
			mesh.visibility_range_end = far_m
			mesh.visibility_range_end_margin = far_m * 0.1
			mesh.visibility_range_fade_mode = GeometryInstance3D.VISIBILITY_RANGE_FADE_SELF
		for part: Dictionary in objects._parts(id, variant):
			if part.lod != "far":
				continue
			var mesh := MeshInstance3D.new()
			mesh.name = "Far"
			mesh.mesh = part.mesh
			mesh.transform = part.transform
			mesh.visibility_range_begin = far_m
			mesh.visibility_range_begin_margin = far_m * 0.1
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
		# A band that ends at a river (prompt 137) is shorter than the model.
		var squeeze := clampf(float(band.get("length", kind.band_m)) / float(kind.band_m), 0.0, 1.0)
		if squeeze < 0.05:
			return
		var basis := Basis(Vector3.UP, -heading) * Basis.from_scale(Vector3(1.0, 1.0, squeeze))
		_band = objects._variant_node(id, "Debris", Transform3D(basis, band.center))
		_band.name = "Band"
		_tall(_band)
		_set_char(_band, CHAR["destroyed"])
		add_child(_band)
		return


func _set_char(node: Node, amount: float) -> void:
	for mesh: GeometryInstance3D in node.find_children("*", "GeometryInstance3D", true, false):
		mesh.set_instance_shader_parameter(&"env_char", amount)


func _set_param(node: Node, param: StringName, value: float) -> void:
	for mesh: GeometryInstance3D in node.find_children("*", "GeometryInstance3D", true, false):
		mesh.set_instance_shader_parameter(param, value)


## The surfaces of a masonry tower take env_tall.gdshader (camera fade,
## clip) in place of env.gdshader.
func _tall(node: Node) -> void:
	if not kind.tall:
		return
	for mesh: MeshInstance3D in node.find_children("*", "MeshInstance3D", true, false):
		if mesh.mesh == null:
			continue
		for i in mesh.mesh.get_surface_count():
			var mat := mesh.get_active_material(i) as ShaderMaterial
			if mat == null or mat.shader != ENV_SHADER:
				continue
			if not _tall_materials.has(mat):
				var twin := mat.duplicate() as ShaderMaterial
				twin.shader = TALL_SHADER
				_tall_materials[mat] = twin
			mesh.set_surface_override_material(i, _tall_materials[mat])


## The tower as it stood (`standing`, taken out of the tree) falls towards
## `fall_deg`: drawn above `break_m` only, on a pivot at that height.
func _start_fall(standing: Node3D, fall_deg: int) -> void:
	falling = true
	var BREAK_M: float = kind.break_m
	var BUCKLE_S: float = kind.buckle_s
	var FALL_S: float = kind.fall_s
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
		var p := base.origin + base.basis * Vector3(corner.x, 0.0, corner.y) * float(kind.foot_m)
		p.y = sim_host.height_at(p.x, p.z)
		feet.append(p)
	if objects.effects != null and objects.effects.has_method("tower_dust"):
		objects.effects.tower_dust(feet, 0.6)
	_sound(base.origin, 4.0 if id == "env_tower_iron" else 2.0, 0.7 if id == "env_tower_iron" else 0.85)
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
	var band_m: float = kind.band_m
	falling = false
	if _fall != null:
		_fall.queue_free()
		_fall = null
	_lay_band()
	var points: Array = []
	for k in 7:
		var p := base.origin + direction * (band_m * (0.08 + 0.144 * k))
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
