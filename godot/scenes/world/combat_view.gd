extends Node3D
## Combat presentation (prompt 017): tracers for projectiles in flight,
## health bars, wrecks and turrets turned by the simulation's aim.
##
## Everything comes from SimHost; nothing here decides anything. Created by
## `main.gd`. The event stream (`SimHost.take_combat_events`) is read every
## frame and kept as counters and `recent_events`, so effects (prompt 019)
## and sound can hook in through the `combat_event` signal.
##
## Prompt 105: state marks over the units (`hud/state_marks.gd`, beside the
## health bars), and a round that bounces off armor flies away as a short
## tracer at the angle of reflection (shot direction from the shooter, the
## hit face of the target; a little upward kick and spread from the
## projectile id, the same in every replay).
##
## Prompt 199: tracers are light, not bars: a soft, additive streak held
## between a few pixels on screen (`light_streak.gd`), the same look as the
## shells of indirect fire.

signal combat_event(event: Dictionary)

const RelationColors := preload("res://scenes/hud/relation_colors.gd")
const Settings := preload("res://scenes/menu/settings.gd")
const StateMarks := preload("res://scenes/hud/state_marks.gd")
const KillSequence := preload("res://scenes/world/kill_sequence.gd")
const LightStreak := preload("res://scenes/world/light_streak.gd")

## How fast turrets follow the simulation's aim (presentation only).
const TURRET_TURN_RATE := 10.0
## Tracer length per m/s of projectile speed (seconds of flight shown).
const TRACER_SECONDS := 0.012
const TRACER_MIN_LENGTH := 2.0
## Tracer thickness per mm of caliber, meters, held on screen between
## TRACER_MIN_PX and TRACER_MAX_PX (at 1080 lines; prompt 199).
const TRACER_WIDTH_PER_MM := 0.004
const TRACER_MIN_PX := 1.4
const TRACER_MAX_PX := 3.0
const TRACER_COLOR := Color(1.0, 0.75, 0.3)
## Brightness (HDR: above 1.1 it glows).
const TRACER_ENERGY := 3.5
## Darkening over wrecks.
const WRECK_TINT := Color(0.05, 0.04, 0.03, 0.72)
const RECENT_EVENTS := 64
## Tracers start at the model's muzzle (prompt 077): the drawn shell is
## shifted from the simulation's muzzle to the socket by an offset that
## fades over this flight distance (m); the simulated path is untouched.
const MUZZLE_BLEND_M := 40.0
## A shell that hits within the tick it is fired (closer than one tick of
## flight: 75 m for a 750 m/s gun since prompt 097 halved the ranges) never
## appears in a snapshot; it is drawn as a tracer from the muzzle to the
## hit for this long (seconds).
const QUICK_TRACER_S := 0.07
## Ricochets (prompt 105): from this caliber (mm), flying this fast (m/s,
## drawn), for this long (s), with a tail of this length (m).
const RICOCHET_MIN_MM := 20.0
const RICOCHET_SPEED := 160.0
const RICOCHET_S := 0.35
const RICOCHET_TAIL_M := 4.0

## Time of the last `_process` in microseconds, effects of the events
## included (benchmark, prompt 016).
var process_usec := 0
## Turret node per unit id (null: none).
var _turrets: Dictionary[int, Node3D] = {}
var main: Node3D
var sim_host: SimHost
## Counters of all events since the start, for tools and the self-test.
var shots := 0
var hits := 0
var penetrations := 0
var destroyed := 0
var recent_events: Array[Dictionary] = []
## Ids of units drawn as wrecks (or hidden, for infantry).
var wrecks: Dictionary[int, bool] = {}
var health_bars: Control
## State marks over the units (prompt 105).
var state_marks: Control
## Ricochet tracers started since the start (self-test).
var ricochets := 0

## Tracers drawn from a model's muzzle since the start (self-test).
var tracers_from_muzzle := 0

var _tracers: Array[MeshInstance3D] = []
## Tracers of shells that hit in the tick they were fired:
## {node, from, to, width, until (msec)}.
var _quick: Array[Dictionary] = []
## Ricochet tracers: {node, from, dir, width, born (msec)}.
var _ricochets: Array[Dictionary] = []
## Projectile id -> {from (socket), offset (socket - simulation muzzle),
## sim (simulation muzzle), frame (last seen), seen} (prompt 077).
var _muzzles: Dictionary[int, Dictionary] = {}
var _tracer_mesh: QuadMesh
var _tracer_material: ShaderMaterial
var _wreck_material: StandardMaterial3D
var _frame := 0


func setup(main_node: Node3D, hud: CanvasLayer) -> void:
	main = main_node
	sim_host = main.sim_host
	_tracer_mesh = LightStreak.mesh()
	_tracer_material = LightStreak.material(TRACER_COLOR, TRACER_ENERGY, TRACER_MIN_PX, TRACER_MAX_PX, 0.35)
	_wreck_material = StandardMaterial3D.new()
	_wreck_material.albedo_color = WRECK_TINT
	_wreck_material.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	health_bars = HealthBars.new()
	health_bars.view = self
	health_bars.name = "HealthBars"
	hud.add_child(health_bars)
	hud.move_child(health_bars, 0)
	state_marks = StateMarks.new()
	state_marks.view = self
	state_marks.name = "StateMarks"
	hud.add_child(state_marks)
	hud.move_child(state_marks, 1)


func _process(delta: float) -> void:
	if sim_host == null:
		return
	var began := Time.get_ticks_usec()
	_frame += 1
	if _frame % 240 == 0:
		_prune_caches()
	_read_events()
	_draw_tracers()
	_draw_quick_tracers()
	_draw_ricochets()
	_update_units(delta)
	process_usec = Time.get_ticks_usec() - began


## Removes cached turret and health-bar state for freed unit nodes (prompt 206).
func _prune_caches() -> void:
	if main == null:
		return
	var unit_nodes: Dictionary = main._unit_nodes
	for id: int in _turrets.keys():
		var node: Variant = unit_nodes.get(id)
		if node == null or not is_instance_valid(node):
			_turrets.erase(id)
	if health_bars != null:
		for key: int in health_bars._max_hp.keys():
			var uid := key / 256
			var node: Variant = unit_nodes.get(uid)
			if node == null or not is_instance_valid(node):
				health_bars._max_hp.erase(key)


func _read_events() -> void:
	for event: Dictionary in sim_host.take_combat_events():
		match event["type"]:
			"shot":
				shots += 1
			"hit":
				hits += 1
				_quick_tracer(event)
				if event["penetrated"] and event["surface"] == "unit":
					penetrations += 1
				elif event["surface"] == "unit":
					ricochet(event)
			"destroyed":
				destroyed += 1
		recent_events.append(event)
		if recent_events.size() > RECENT_EVENTS:
			recent_events.pop_front()
		combat_event.emit(event)


## The shell `projectile` leaves the model's muzzle at `from`, the
## simulation fired it at `sim_from` (effects.gd, prompt 077).
func note_muzzle(projectile: int, from: Vector3, sim_from: Vector3) -> void:
	_muzzles[projectile] = {"from": from, "offset": from - sim_from, "sim": sim_from,
		"frame": Engine.get_process_frames(), "seen": false}


## A shell that hit before any snapshot showed it in flight: a short-lived
## tracer from the model's muzzle to the hit.
func _quick_tracer(event: Dictionary) -> void:
	var muzzle: Dictionary = _muzzles.get(int(event["projectile"]), {})
	if muzzle.is_empty() or muzzle.seen:
		return
	muzzle.seen = true
	tracers_from_muzzle += 1
	var tracer := LightStreak.node(_tracer_mesh, _tracer_material)
	add_child(tracer)
	var width := maxf(0.03, float(event.get("caliber_mm", 0.0)) * TRACER_WIDTH_PER_MM)
	_quick.append({"node": tracer, "from": muzzle.from, "to": event["position"], "width": width,
		"born": Time.get_ticks_msec()})


func _draw_quick_tracers() -> void:
	var now := Time.get_ticks_msec()
	var keep: Array[Dictionary] = []
	for q in _quick:
		var age := float(now - int(q.born)) / 1000.0
		var tracer: MeshInstance3D = q.node
		if age >= QUICK_TRACER_S:
			tracer.queue_free()
			continue
		keep.append(q)
		# The shell runs from the muzzle to the hit over the drawing time.
		var from: Vector3 = q.from
		var to: Vector3 = q.to
		var span := to - from
		var total := span.length()
		if total < 0.01:
			tracer.visible = false
			continue
		var direction := span / total
		var head := from + span * clampf(age / QUICK_TRACER_S + 0.3, 0.0, 1.0)
		tracer.visible = _visible_at(head)
		if not tracer.visible:
			continue
		var length := minf(maxf(TRACER_MIN_LENGTH, total * 0.3), (head - from).length())
		tracer.transform = LightStreak.transform(head, head - direction * length, q.width)
	_quick = keep


## A round bounced off a unit (`hit` event, not penetrated): a short tracer
## flies away at the angle of reflection off the hit face. Infantry and
## small arms give none; nothing where the player does not see.
func ricochet(event: Dictionary) -> void:
	var caliber := float(event.get("caliber_mm", 0.0))
	var at: Vector3 = event["position"]
	if caliber < RICOCHET_MIN_MM or not _visible_at(at):
		return
	var ids := sim_host.unit_ids()
	var target := ids.find(int(event.get("target", -1)))
	if target < 0 or (sim_host.unit_type_ids()[target] as String).contains("_inf_"):
		return
	var shooter := ids.find(int(event.get("shooter", -1)))
	var from: Vector3 = sim_host.current_positions()[shooter] + Vector3.UP * 1.8 if shooter >= 0 \
		else event.get("from", at - Vector3.FORWARD * 50.0)
	var projectile := int(event.get("projectile", 0))
	var tick := int(event.get("tick", 0))
	var direction := ricochet_direction(at - from, str(event.get("face", "")), sim_host.unit_facing_yaws()[target],
		KillSequence.roll(projectile, tick, 7), KillSequence.roll(projectile, tick, 8))
	var tracer := LightStreak.node(_tracer_mesh, _tracer_material)
	tracer.visible = false
	add_child(tracer)
	_ricochets.append({"node": tracer, "from": at, "dir": direction,
		"width": maxf(0.03, caliber * TRACER_WIDTH_PER_MM * 0.8), "born": Time.get_ticks_msec()})
	ricochets += 1


## Where a round coming along `incoming` flies after bouncing off face
## `face` ("front", "side", "rear", "top") of a hull turned to `yaw`
## (Godot yaw of a model facing -Z): mirrored at the face, kicked upwards
## and spread a little by the rolls `a` and `b` (0..1).
static func ricochet_direction(incoming: Vector3, face: String, yaw: float, a: float, b: float) -> Vector3:
	var d := incoming.normalized() if incoming.length() > 0.001 else Vector3.FORWARD
	var forward := Vector3(-sin(yaw), 0.0, -cos(yaw))
	var normal := Vector3.UP
	match face:
		"front":
			normal = forward
		"rear":
			normal = -forward
		"side":
			normal = forward.cross(Vector3.UP)
	if normal.dot(d) > 0.0:
		normal = -normal
	var out := d - 2.0 * d.dot(normal) * normal
	out.y = absf(out.y) + 0.15 + 0.3 * a
	return out.normalized().rotated(Vector3.UP, (b - 0.5) * 0.6)


func _draw_ricochets() -> void:
	var now := Time.get_ticks_msec()
	for i in range(_ricochets.size() - 1, -1, -1):
		var r: Dictionary = _ricochets[i]
		var age := float(now - int(r.born)) / 1000.0
		var tracer: MeshInstance3D = r.node
		if age >= RICOCHET_S:
			tracer.queue_free()
			_ricochets.remove_at(i)
			continue
		var direction: Vector3 = r.dir
		var flown := RICOCHET_SPEED * age
		var length := minf(RICOCHET_TAIL_M, maxf(flown, 0.05))
		var head: Vector3 = r.from + direction * flown
		tracer.visible = true
		tracer.transform = LightStreak.transform(head, head - direction * length, r.width)


## Whether the local player sees `at` (fog of war, `effects.visible_at`).
func _visible_at(at: Vector3) -> bool:
	var effects: Node = main.effects
	return effects == null or effects.visible_at.call(at)


## One light streak per projectile, from its position along its flight,
## advanced by the time since the last tick; it starts at the model's
## muzzle and never reaches back behind it.
func _draw_tracers() -> void:
	var positions := sim_host.projectile_positions()
	var velocities := sim_host.projectile_velocities()
	var calibers := sim_host.projectile_calibers()
	var ids := sim_host.projectile_ids() if not _muzzles.is_empty() else PackedInt64Array()
	var frame := Engine.get_process_frames()
	var ahead := sim_host.interpolation_alpha() / float(sim_host.tick_rate())
	while _tracers.size() < positions.size():
		var tracer := LightStreak.node(_tracer_mesh, _tracer_material)
		add_child(tracer)
		_tracers.append(tracer)
	for i in _tracers.size():
		var tracer := _tracers[i]
		tracer.visible = i < positions.size()
		if not tracer.visible:
			continue
		var velocity := velocities[i]
		var speed := velocity.length()
		if speed < 0.001:
			tracer.visible = false
			continue
		var head := positions[i] + velocity * ahead
		# Only where the local player sees (prompt 098): a tracer in the
		# fog would give the shooter away.
		if not _visible_at(head):
			tracer.visible = false
			continue
		var length := maxf(TRACER_MIN_LENGTH, speed * TRACER_SECONDS)
		var width := maxf(0.03, calibers[i] * TRACER_WIDTH_PER_MM)
		var direction := velocity / speed
		if i < ids.size() and _muzzles.has(ids[i]):
			var muzzle: Dictionary = _muzzles[ids[i]]
			if not muzzle.seen:
				muzzle.seen = true
				tracers_from_muzzle += 1
			muzzle.frame = frame
			var flown: float = (head - muzzle.sim).length()
			head += (muzzle.offset as Vector3) * clampf(1.0 - flown / MUZZLE_BLEND_M, 0.0, 1.0)
			length = minf(length, maxf(0.05, (head - (muzzle.from as Vector3)).dot(direction)))
		tracer.transform = LightStreak.transform(head, head - direction * length, width)
	# Shells that are gone (hit or out of range) drop their muzzle.
	if frame % 30 == 0:
		for id: int in _muzzles.keys():
			if frame - int(_muzzles[id].frame) > 30:
				_muzzles.erase(id)


## Turrets follow the aim, wrecks are darkened, dead infantry disappears.
func _update_units(delta: float) -> void:
	var ids := sim_host.unit_ids()
	var alive := sim_host.unit_alive()
	var facings := sim_host.unit_facing_yaws()
	var aims := sim_host.unit_aim_yaws()
	var turn := clampf(delta * TURRET_TURN_RATE, 0.0, 1.0)
	for i in ids.size():
		var node: Node3D = main._unit_nodes.get(ids[i])
		if node == null:
			continue
		if alive[i] == 0:
			if not wrecks.has(ids[i]):
				_make_wreck(node, (sim_host.unit_type_ids()[i] as String).contains("_inf_"))
				wrecks[ids[i]] = true
				main.selection.selected.erase(ids[i])
			continue
		var turret := _turret_of(ids[i], node)
		if turret != null:
			if not turret.has_meta(&"rest_yaw"):
				turret.set_meta(&"rest_yaw", turret.rotation.y)
			var cur_yaw := turret.rotation.y
			var target := float(turret.get_meta(&"rest_yaw")) + wrapf(aims[i] - facings[i], -PI, PI)
			# Prompt 208: skip writing unchanged turret transforms at rest.
			if absf(angle_difference(cur_yaw, target)) > 1e-4:
				turret.rotation.y = lerp_angle(cur_yaw, target, turn)


## The model's turret, searched once per unit: a recursive search every
## frame went through the hundreds of skeleton nodes of every squad
## (prompt 016).
func _turret_of(id: int, node: Node3D) -> Node3D:
	if not _turrets.has(id):
		var turret := node.find_child("Turret", true, false) as Node3D
		if turret == null:
			# Towed AA guns rotate their upper carriage ("Mount", prompt 204).
			turret = node.find_child("Mount", true, false) as Node3D
		_turrets[id] = turret
	return _turrets[id]


func _make_wreck(node: Node3D, infantry: bool) -> void:
	(node.get_node("SelectionRing") as Node3D).visible = false
	# Fallen soldiers stay on the field (prompt 022, `infantry_view.gd`).
	if infantry:
		return
	_tint(node, _wreck_material)


func _tint(node: Node, material: Material) -> void:
	var mesh := node as MeshInstance3D
	if mesh != null and node.name != "SelectionRing":
		mesh.material_overlay = material
	for child in node.get_children():
		_tint(child, material)


## Health bars over damaged and selected units, drawn on the HUD; the
## setting "Health bars" limits them to selected units or hides them.
class HealthBars:
	extends Control
	## Short health bars over units (prompts 031, 167). Setting
	## `health_bars`: `damaged` (damaged and marked units), `selected`
	## (marked units only), `never`. Own units are marked when selected
	## (yellow), under the pointer or while the show-all key is held (the
	## hover blue of `unit_highlight.gd`); damaged ones show the own color.
	## Own squads show one bar per man (at most `MAX_BARS`, men grouped
	## beyond), stacked like stairs; vehicles, guns and other players' units
	## one bar. Allies' bars have a light rim, so they never read as own
	## bars (blue in the standard palette, yellow in `red_green`). A bar fades
	## out in `FADE_S` when it is no longer wanted.

	const HudTheme := preload("res://scenes/hud/hud_theme.gd")
	## Bar size and the stair step between a squad's bars (pixels at HUD
	## scale 1).
	const WIDTH := 30.0
	const HEIGHT := 3.5
	const STEP_X := 3.0
	const GAP := 1.5
	const MAX_BARS := 6
	## Meters above the ground.
	const LIFT := 3.6
	## Seconds to fade in and out.
	const FADE_IN_S := 0.1
	const FADE_S := 0.3
	const EMPTY := Color(0.16, 0.16, 0.16, 0.85)
	const RIM := Color(0.0, 0.0, 0.0, 0.85)
	const ALLY_RIM := Color(0.92, 0.92, 0.92, 0.8)
	## Selected own units.
	const SELECTED := Color(1.0, 0.84, 0.18)

	var view: Node3D
	## Units with bars drawn in the last frame (for the self-test), and per
	## unit id its bar color and number of bars.
	var drawn := 0
	var bars_of: Dictionary[int, Array] = {}
	## Per unit id: bar opacity (fading) and its last color; per soldier key
	## the highest hit points seen (no maximum in the snapshot); bar values
	## of own squads, when they were built.
	var _alpha: Dictionary[int, float] = {}
	var _color: Dictionary[int, Color] = {}
	var _max_hp: Dictionary[int, int] = {}
	var _squad_values: Dictionary[int, PackedFloat32Array] = {}
	var _values_tick := -1
	var _delta := 0.0
	var _fading := false
	var _draw_key := []

	func _ready() -> void:
		mouse_filter = Control.MOUSE_FILTER_IGNORE
		set_anchors_preset(Control.PRESET_FULL_RECT)

	func _process(delta: float) -> void:
		_delta = delta
		if view == null or view.sim_host == null or view.main == null:
			return
		var mode: String = Settings.get_value("health_bars")
		var highlight: Node = view.main.unit_highlight
		var hovered: int = highlight.nearest if highlight != null else -1
		var show_all: bool = highlight != null and highlight.show_all
		var sel_hash: int = view.main.selection.selected.hash()
		var key := [
			view.sim_host.current_tick(),
			view.main.camera.global_transform,
			sel_hash, hovered, show_all, mode, RelationColors.palette, RelationColors.by_player, HudTheme.scale,
		]
		# Prompt 208: skip redraw while bars are settled and view/state did not change.
		if not _fading and key == _draw_key:
			return
		_draw_key = key
		queue_redraw()

	func _draw() -> void:
		drawn = 0
		bars_of = {}
		_fading = false
		var mode: String = Settings.get_value("health_bars")
		if mode == "never":
			_alpha.clear()
			return
		var damaged_too := mode != "selected"
		var sim_host: SimHost = view.sim_host
		var camera: Camera3D = view.main.camera
		# Far units at the horizon of a flat view carry no bar (prompt 246).
		var rig: Node3D = view.main.camera_rig
		var selection: Control = view.main.selection
		var highlight: Node = view.main.unit_highlight
		var hovered: int = highlight.nearest if highlight != null else -1
		var show_all: bool = highlight != null and highlight.show_all
		var mark: Color = highlight.own_mark_color() if highlight != null else RelationColors.own()
		var ids := sim_host.unit_ids()
		var health := sim_host.unit_health()
		var alive := sim_host.unit_alive()
		var owners := sim_host.unit_owners()
		var stances := sim_host.unit_stances()
		var me := sim_host.local_player()
		if sim_host.current_tick() != _values_tick:
			_values_tick = sim_host.current_tick()
			_build_squad_values(owners, ids, me)
		var width := HudTheme.px(WIDTH)
		var height := HudTheme.px(HEIGHT)
		var seen: Dictionary[int, bool] = {}
		for i in ids.size():
			var id := ids[i]
			if alive[i] == 0:
				continue
			var own := owners[i] == me
			var selected: bool = selection.is_selected(id)
			var marked := own and (selected or id == hovered or show_all)
			var want := marked or selected or (damaged_too and health[i] < 1.0)
			var alpha: float = _alpha.get(id, 0.0)
			if want:
				alpha = minf(alpha + _delta / FADE_IN_S, 1.0)
				if not own and RelationColors.by_player:
					# Prompt 143: the owner's player color.
					_color[id] = RelationColors.player_color(owners[i])
				elif not own:
					_color[id] = RelationColors.ally_or(Color(0.35, 0.6, 1.0)) if sim_host.relation(owners[i]) == 1 \
							else RelationColors.enemy_or(Color(0.95, 0.3, 0.2))
				elif selected:
					_color[id] = SELECTED
				elif marked:
					_color[id] = mark
				else:
					_color[id] = RelationColors.own_or(Color(0.3, 0.9, 0.3))
			else:
				alpha -= _delta / FADE_S
			if alpha <= 0.0:
				continue
			if (want and alpha < 1.0) or not want:
				_fading = true
			_alpha[id] = alpha
			seen[id] = true
			var node: Node3D = view.main._unit_nodes.get(id)
			if node == null or not node.visible:
				continue
			var world := node.global_position + Vector3.UP * LIFT
			if camera.is_position_behind(world) or rig.beyond_marks(world):
				continue
			var values := PackedFloat32Array([health[i]])
			if own and stances[i] >= 0 and _squad_values.has(id):
				values = _squad_values[id]
			var rim := RIM if own or sim_host.relation(owners[i]) != 1 else ALLY_RIM
			var color: Color = _color.get(id, RelationColors.own())
			var origin := camera.unproject_position(world) - Vector2(width * 0.5, 0.0)
			for b in values.size():
				var at := origin + Vector2(HudTheme.px(STEP_X) * b, -(height + HudTheme.px(GAP)) * b)
				_bar(at, width, height, values[b], color, rim, alpha)
			drawn += 1
			bars_of[id] = [color, values.size()]
		for id: int in _alpha.keys():
			if not seen.has(id):
				_alpha.erase(id)

	func _bar(at: Vector2, width: float, height: float, value: float, color: Color, rim: Color,
			alpha: float) -> void:
		draw_rect(Rect2(at - Vector2(1, 1), Vector2(width + 2, height + 2)), Color(rim, rim.a * alpha))
		draw_rect(Rect2(at, Vector2(width, height)), Color(EMPTY, EMPTY.a * alpha))
		var fill := clampf(value, 0.0, 1.0)
		if fill > 0.0:
			draw_rect(Rect2(at, Vector2(width * fill, height)), Color(color, alpha))

	## Bar values of every own squad: one per man (his hit points against
	## the most he had), grouped into at most MAX_BARS bars.
	func _build_squad_values(owners: PackedInt32Array, ids: PackedInt64Array, me: int) -> void:
		var sim_host: SimHost = view.sim_host
		var own := {}
		for i in ids.size():
			if owners[i] == me:
				own[ids[i]] = true
		var units := sim_host.soldier_units()
		var indices := sim_host.soldier_indices()
		var hp := sim_host.soldier_hp()
		var men := {}
		for k in units.size():
			if not own.has(units[k]):
				continue
			var key := units[k] * 256 + indices[k]
			var most := maxi(int(_max_hp.get(key, 0)), hp[k])
			_max_hp[key] = most
			(men.get_or_add(units[k], []) as Array).append([maxi(hp[k], 0), most])
		_squad_values.clear()
		for unit: int in men:
			var list: Array = men[unit]
			var per_bar := ceili(list.size() / float(MAX_BARS))
			var values := PackedFloat32Array()
			for start in range(0, list.size(), per_bar):
				var got := 0
				var most := 0
				for m in range(start, mini(start + per_bar, list.size())):
					got += int(list[m][0])
					most += int(list[m][1])
				values.append(float(got) / float(most) if most > 0 else 0.0)
			_squad_values[unit] = values
