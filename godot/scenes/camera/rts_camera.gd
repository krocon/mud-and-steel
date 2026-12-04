extends Node3D
## RTS camera rig: orbits a focus point on the ground.
##
## The rig node itself sits on the focus point. The camera is placed from four
## values: focus, distance (along the view ray), pitch (elevation above the
## horizon) and yaw (0 = looking north, i.e. -Z).
##
## The pitch is the zoom's curve plus the player's tilt (prompt 096):
## `pitch() = base_pitch() + tilt`, kept between `tilt_min_deg` and
## `tilt_max_deg`. With tilt 0 the view is the one the zoom gives. Yaw and
## tilt each have a target they follow smoothly (keys, clicks on the camera
## control); a drag (`orbit_by`) moves both at once, so nothing swings on
## after the release. Neither is stored: every match starts facing north
## with tilt 0.
##
## Tilted flatter than the zoom, the camera may look over the land to the
## horizon and a strip of sky above it (prompt 246, `tilt_min` and
## `sky_share`): shadows, far plane and haze then follow fixed upper limits
## instead of the ground at the upper screen edge, which is endless there.
##
## The optics come from the setting "camera_perspective" (prompt 217,
## `PERSPECTIVES`, `set_perspective`): "classic" is the narrow, nearly
## isometric view from steeply above, "wide" a wide field of view from a
## flat angle that looks steeply down on the near units and far over the
## land behind them.
##
## Presentation only: nothing here touches the simulation. All key bindings
## come from the input map in project.godot (actions named camera_*).

const GroundPick := preload("res://scenes/camera/ground_pick.gd")

## Emitted when the player moves the map by hand (keys, edge, drag, trackpad).
signal panned_by_hand

## Optics per value of the setting "camera_perspective" (prompt 217).
## "classic": a narrow field of view from steeply above, nearly isometric
## (the view spreads 15 degrees up and down from the screen center).
## "wide": a wide field of view from a flat angle. The lower screen edge
## looks down at 33 + 26 = 59 degrees on the near units, the upper edge at
## 33 - 26 = 7 degrees far over the land: steeper in front than behind,
## from the perspective alone (no bent ground).
## - fov: vertical field of view in degrees;
## - pitch_near, pitch_far: elevation at the closest and the farthest zoom;
## - pitch_hold: zoom level (0..1) up to which the near elevation holds;
## - tilt_min: flattest elevation (prompt 246): over flat ground the
##   horizon lies in the upper part of the screen, with about a fifth
##   (wide) or a tenth (classic) of the picture sky above it;
## - tilt_min_ground: flattest elevation without sky, the limit before
##   prompt 246 (the upper screen edge 6 degrees below the horizon in the
##   wide view, 10 in the classic one); it holds where no land surrounds
##   the map (quality low) and in the map editor (`set_sky_tilt`);
## - zoom: factor on the zoom distances, so that units are about as large
##   on the screen at the same zoom percent (tan 15 / tan 26 = 0.55);
## - haze: factor on the biome's haze range. The wide view shows ground 4
##   camera distances deep; its haze starts in the upper third of the
##   screen and thickens to the horizon (`world/atmosphere.gd`);
## - splits_4, split_2: shadow cascade splits as shares of the shadow
##   distance (four and two cascades); they put the cascades where the
##   ground is seen (about 0.8 to 1.5 camera distances), not near the camera
##   where there is only air. Without them (wide) the splits follow the view
##   angle, see `shadow_splits`: its shadows reach 5 camera distances close
##   up and 2 at the far zoom, no fixed shares fit both.
const PERSPECTIVES: Dictionary[String, Dictionary] = {
	"classic": {
		"fov": 30.0, "pitch_near": 45.0, "pitch_far": 65.0, "pitch_hold": 0.0, "tilt_min": 10.0, "tilt_min_ground": 25.0,
		"zoom": 1.0, "haze": 1.0, "splits_4": Vector3(0.45, 0.58, 0.75), "split_2": 0.55,
	},
	"wide": {
		"fov": 52.0, "pitch_near": 33.0, "pitch_far": 58.0, "pitch_hold": 0.5, "tilt_min": 16.0, "tilt_min_ground": 32.0,
		"zoom": 0.6, "haze": 1.6,
	},
}
## The shadow distance in use is on average this much more than wanted
## (the steps are a factor 1.41 apart).
const SHADOW_STEP_SLACK := 1.25

## Zoom steps of Shift + wheel, in percent of the start distance (100 % =
## `start_distance`, more = closer); the zoom limits are steps too.
const ZOOM_STEPS_PCT: Array[float] = [4.0, 8.0, 10.0, 25.0, 50.0, 75.0, 100.0, 150.0, 200.0, 300.0, 400.0]
## Shift + wheel takes one step per this many seconds (a trackpad sends a
## stream of small wheel events).
const ZOOM_STEP_PAUSE := 0.15

@export_group("Zoom")
## Closest distance from camera to focus point, in meters.
@export var min_distance := 15.0
## Farthest distance from camera to focus point, in meters.
@export var max_distance := 2000.0
## Start distance in meters.
@export var start_distance := 80.0
## Distance factor per mouse wheel notch (0.15 = 15 % closer or farther).
@export var zoom_step := 0.15
## How fast the distance follows the target (1/s, exponential smoothing).
@export var zoom_smoothing := 12.0

@export_group("Pitch")
## Elevation angle at the closest zoom, in degrees.
@export var pitch_near_deg := 45.0
## Elevation angle at the farthest zoom, in degrees.
@export var pitch_far_deg := 65.0
## Maps zoom level (0 = near, 1 = far, logarithmic) to the pitch blend (0..1).
## Without a curve, smoothstep is used.
@export var pitch_curve: Curve
## Zoom level up to which the near elevation holds (smoothstep from here).
@export_range(0.0, 0.9) var pitch_hold := 0.0
## Flattest and steepest elevation the player's tilt may reach, in degrees
## (the perspective's `tilt_min` or `tilt_min_ground`, see `set_sky_tilt`).
## Below about 21 degrees (classic) the upper screen edge nears the
## horizon and the sky shows (prompt 246).
@export var tilt_min_deg := 10.0
@export var tilt_max_deg := 85.0
## Tilt per key press or wheel notch on the camera control, in degrees.
@export var tilt_step_deg := 10.0
## How fast the tilt follows its target (1/s, exponential smoothing).
@export var tilt_smoothing := 10.0
## Degrees of turn or tilt per pixel of an orbit drag on the map.
@export var orbit_deg_per_pixel := 0.3
## true: dragging up tilts flatter instead of steeper (a setting).
@export var tilt_inverted := false

@export_group("Pan")
## Keyboard and edge pan speed in meters per second per meter of distance,
## so panning feels the same at every zoom level.
@export var pan_speed := 1.2
## Scroll when the mouse touches the window border.
@export var edge_scroll_enabled := true
## Width of the scroll border in pixels.
@export var edge_scroll_margin := 8.0

@export_group("Rotation")
## How fast the yaw follows Q/E steps (1/s, exponential smoothing).
@export var rotate_smoothing := 10.0

@export_group("Rendering")
## Field of view in degrees. Small, so the view is only slightly perspective
## (the wide perspective sets 52, see `PERSPECTIVES`).
@export var fov_deg := 30.0
## Shadow distance as a multiple of the camera distance: the least the
## shadows must reach. The distance in use is the next step above it, see
## `shadow_distance_for`. (world/atmosphere.gd sets this factor.)
@export var shadow_distance_factor := 2.5
## Far plane as a multiple of the camera distance.
@export var far_factor := 4.0
## The camera stays at least this many meters above the ground below it.
@export var min_clearance := 3.0
## ... and this many meters above the roof of a building it is over.
@export var building_clearance := 1.5
## Light whose shadow distance follows the zoom. Optional.
@export var sun: DirectionalLight3D

@export_group("Trackpad and mouse")  # l10n-ignore (editor inspector)
## Screen pixels the map moves per unit of a trackpad two-finger pan gesture
## (macOS reports trackpad scrolling as InputEventPanGesture).
@export var trackpad_pan_scale := 40.0
## How fast the camera glides to a point centered by double click.
@export var glide_smoothing := 8.0

## Shadow distance steps (prompt 090): 50 m times a power of this ratio.
## A shadow distance that glides with the zoom changes the size of a shadow
## texel on the ground every frame, so every shadow edge crawls while
## zooming; between two steps the shadow maps stay the same.
const SHADOW_STEP_BASE := 50.0
const SHADOW_STEP_RATIO := 1.41421356
## A smaller step is taken only when it is this much more than needed, so
## zooming back and forth at a boundary does not switch every time.
const SHADOW_STEP_HYSTERESIS := 0.12
## Near plane as a share of the shadow distance step. The cascades start
## at the near plane, so it steps with them (at most 2 % of the distance).
const NEAR_PER_SHADOW_STEP := 0.02 / (SHADOW_STEP_RATIO * (1.0 + SHADOW_STEP_HYSTERESIS))

## Shadows and far plane reach this many times as far as the ground at the
## upper screen edge (`ground_reach`): the shadows fade out over the last
## fifth of their distance, and ground falling away lies deeper.
const SHADOW_PER_REACH := 1.3
const FAR_PER_REACH := 1.6
## The ground at the upper screen edge counts as at most this many degrees
## below the horizon (prompt 246): flatter, the edge reaches over the land
## to the horizon and the sky. Reach, shadows, haze and depth of field keep
## the values they have there or at the flattest tilt without sky
## (`ground_reach`, `reach_pitch`); while the upper edge rises the last
## `EDGE_BELOW_HORIZON_DEG` to the horizon the far plane reaches the end of
## the land around the map and the haze closes at the horizon (`sky_share`,
## `atmosphere.gd`).
const EDGE_BELOW_HORIZON_DEG := 6.0
## Upper limit of the shadow distance in meters (prompt 246): beyond it
## the shadows fade out in the haze. Only the farthest zoom tilted flat
## reaches it (classic 600 m at 25 degrees wanted 1 836 m).
const SHADOW_MAX_M := 1600.0
## With the sky in view the land ends in the haze at most this far from the
## camera (prompt 246, `land_end`), and the far plane with it: a flat view
## over a large town drew every house to the horizon (a third more draw
## calls at 2 km than at 1 km; the frame time hardly differs, the units in
## view cost more).
const HORIZON_MAX_M := 2000.0
## Leaves within this many meters of the camera dissolve when it is tilted
## flatter than the zoom (`foliage_fade`), fully from this tilt on.
const FOLIAGE_FADE_M := 14.0
const FOLIAGE_FADE_TILT_DEG := 8.0
const MapSurround := preload("res://scenes/terrain/map_surround.gd")

## The optics in use, a key of `PERSPECTIVES`, and its factor on the zoom
## distances (`min_distance`, `max_distance`, `start_distance` carry it).
var perspective := "classic"
var zoom_scale := 1.0

## Area the focus point must stay in (x/z plane, meters).
var bounds := Rect2(-1000, -1000, 2000, 2000)

var focus := Vector3.ZERO
var distance := 80.0
var target_distance := 80.0
var yaw := 0.0
var target_yaw := 0.0
## The player's tilt in radians, added to the zoom's pitch (0 = as the zoom
## gives it, positive = steeper), and the value it glides to.
var tilt := 0.0
var target_tilt := 0.0

## false (`-- --no-shadow-steps`, for comparisons): the shadow distance
## glides with the zoom as before prompt 090.
var shadow_steps := true
## Shadow distance step in use (m), 0 before the first frame, and the
## shadow distance set on the sun: the step, at most `SHADOW_MAX_M`.
var shadow_step := 0.0
var shadow_distance := 0.0
## false: the flattest tilt is the perspective's `tilt_min_ground`, no sky
## (`set_sky_tilt`: quality low has no land around the map). `ground_only`
## keeps it false (the map editor).
var sky_tilt := true
var ground_only := false
## Shadow distance the cascade splits on the sun were last set for.
var _split_step := -1.0

var _zoom_anchor := Vector2.ZERO
## Time of the last Shift + wheel step (msec).
var _last_step_ms := -1000
var _dragging := false
## Point the focus glides to (double click on the ground), or null.
var _glide_target: Variant = null
## Follow mode (`track`, prompt 094): what is left of the way from where
## the focus was to the tracked point (x/z), and whether `track` was called
## since the last `_process`.
var _track_offset := Vector3.ZERO
var _tracked := false

@onready var camera: Camera3D = $Camera3D


func _ready() -> void:
	if DisplayServer.get_name() == "headless":
		edge_scroll_enabled = false
	shadow_steps = "--no-shadow-steps" not in OS.get_cmdline_user_args()
	focus = Vector3(global_position.x, 0.0, global_position.z)
	distance = clampf(start_distance, min_distance, max_distance)
	target_distance = distance
	camera.fov = fov_deg
	_zoom_anchor = get_viewport().get_visible_rect().size * 0.5
	_apply()


## Switches the optics to `PERSPECTIVES[id]`: field of view, elevations,
## tilt limit and zoom distances. The view keeps its zoom percent (the
## distance changes by the ratio of the zoom factors), focus, yaw and tilt.
func set_perspective(id: String) -> void:
	if id == perspective or not PERSPECTIVES.has(id):
		return
	var to: Dictionary = PERSPECTIVES[id]
	var scale := float(to.zoom) / zoom_scale
	perspective = id
	zoom_scale = float(to.zoom)
	fov_deg = to.fov
	pitch_near_deg = to.pitch_near
	pitch_far_deg = to.pitch_far
	pitch_hold = to.pitch_hold
	tilt_min_deg = to.tilt_min if sky_tilt else to.tilt_min_ground
	min_distance *= scale
	max_distance *= scale
	start_distance *= scale
	distance *= scale
	target_distance *= scale
	shadow_step = 0.0
	_split_step = -1.0
	if is_node_ready():
		camera.fov = fov_deg
		_apply()


## The values of the perspective in use (`PERSPECTIVES`).
func optics() -> Dictionary:
	return PERSPECTIVES[perspective]


## Whether the camera may tilt flat enough to show the sky (prompt 246):
## `world/atmosphere.gd` turns it off on quality low, where no land
## surrounds the map and its edge would stand against the sky; never with
## `ground_only` (the map editor). Sets `tilt_min_deg`.
func set_sky_tilt(on: bool) -> void:
	sky_tilt = on and not ground_only
	var limits: Dictionary = optics()
	tilt_min_deg = float(limits.tilt_min if sky_tilt else limits.tilt_min_ground)
	if is_node_ready():
		_apply()


## Places the camera immediately, without smoothing (for tests and screenshots).
func snap_to(new_focus: Vector3, new_distance: float, new_yaw := 0.0) -> void:
	focus = new_focus
	distance = clampf(new_distance, min_distance, max_distance)
	target_distance = distance
	yaw = new_yaw
	target_yaw = new_yaw
	# The tilt is the player's and stays; a glide to its target ends here.
	tilt = target_tilt
	# The same picture however the camera got here (tests, screenshots).
	shadow_step = 0.0
	_apply()


## Glides the focus smoothly to `point` (e.g. a double click on the ground).
## Any manual pan stops the glide.
func center_on(point: Vector3) -> void:
	_glide_target = point


## Keeps `point` in the middle of the screen (follow mode, prompt 094); to
## be called every frame, after the units are placed. With `restart` the
## focus glides there from where it is; the rest of that way shrinks every
## frame, and once it is gone the focus sits on the point itself. So the
## camera does not trail behind a driving unit as a glide to its position
## would. Zoom and rotation stay free (the zoom goes to the screen center
## meanwhile); a hand pan is reported by `panned_by_hand` as always.
func track(point: Vector3, restart: bool, delta: float) -> void:
	_glide_target = null
	_tracked = true
	if restart:
		_track_offset = Vector3(focus.x - point.x, 0.0, focus.z - point.z)
	else:
		_track_offset *= exp(-glide_smoothing * delta)
		if _track_offset.length() < 0.05:
			_track_offset = Vector3.ZERO
	focus = point + _track_offset
	_apply()


## Whether the camera is still gliding to a point set by `center_on`.
func is_gliding() -> bool:
	return _glide_target != null


## The zoom as the HUD shows it: start distance / distance in percent
## (100 = the view a match starts with, 200 = twice as close); of the
## distance the camera is heading for.
func zoom_percent() -> int:
	return roundi(start_distance / maxf(target_distance, 0.001) * 100.0)


## One step of `ZOOM_STEPS_PCT` closer (`direction` > 0) or farther,
## towards the screen point `anchor`; the limits count as steps.
func step_zoom(direction: int, anchor: Vector2) -> void:
	var distances: Array[float] = [min_distance, max_distance]
	for pct in ZOOM_STEPS_PCT:
		var d := start_distance * 100.0 / pct
		if d > min_distance and d < max_distance:
			distances.append(d)
	distances.sort()
	var now := target_distance
	var next := now
	if direction > 0:
		for i in range(distances.size() - 1, -1, -1):
			if distances[i] < now * 0.98:
				next = distances[i]
				break
	else:
		for d in distances:
			if d > now * 1.02:
				next = d
				break
	target_distance = next
	_zoom_anchor = anchor


## Zoom level from 0 (closest) to 1 (farthest), logarithmic in the distance.
func zoom_level() -> float:
	return clampf(log(distance / min_distance) / log(max_distance / min_distance), 0.0, 1.0)


## Elevation angle above the horizon in radians: the zoom's angle plus the
## player's tilt, within the tilt limits.
func pitch() -> float:
	return clampf(base_pitch() + tilt, deg_to_rad(tilt_min_deg), deg_to_rad(tilt_max_deg))


## Elevation angle the zoom alone gives at `at_distance` meters (the
## current distance if negative), in radians.
func base_pitch(at_distance := -1.0) -> float:
	var t := zoom_level()
	if at_distance > 0.0:
		t = clampf(log(at_distance / min_distance) / log(max_distance / min_distance), 0.0, 1.0)
	var blend := pitch_curve.sample(t) if pitch_curve else smoothstep(pitch_hold, 1.0, t)
	return deg_to_rad(lerpf(pitch_near_deg, pitch_far_deg, blend))


## The tilts that reach the flattest and the steepest view at the zoom the
## camera is heading for (x = lowest, y = highest, radians).
func tilt_range() -> Vector2:
	var base := base_pitch(target_distance)
	return Vector2(deg_to_rad(tilt_min_deg) - base, deg_to_rad(tilt_max_deg) - base)


## Tilts by `steps` key steps (positive = steeper), smoothly.
func tilt_step(steps: float) -> void:
	var limits := tilt_range()
	target_tilt = clampf(target_tilt + deg_to_rad(tilt_step_deg) * steps, limits.x, limits.y)


## Turns by `turn` and tilts by `lift` radians at once (a drag): no glide,
## so nothing moves on after the release. A turn or tilt that is still
## gliding keeps its remaining way.
func orbit(turn: float, lift: float) -> void:
	yaw += turn
	target_yaw += turn
	var limits := tilt_range()
	var before := target_tilt
	target_tilt = clampf(target_tilt + lift, limits.x, limits.y)
	tilt += target_tilt - before
	_apply()


## An orbit drag of `pixels` on the map or on the camera control: the near
## side of the map follows the pointer sideways (as a turntable seen from
## the front), up is steeper (flatter with `tilt_inverted`).
func orbit_by(pixels: Vector2) -> void:
	var rate := deg_to_rad(orbit_deg_per_pixel)
	orbit(-pixels.x * rate, pixels.y * rate * (1.0 if tilt_inverted else -1.0))


## Turns smoothly, the shortest way, until the camera looks along `bearing`
## (radians clockwise from north: 0 north, PI / 2 east).
func face(bearing: float) -> void:
	target_yaw = yaw + angle_difference(yaw, -bearing)


## Back to north and to the tilt of the zoom, smoothly (the home button).
func home() -> void:
	face(0.0)
	target_tilt = 0.0


## Sets the tilt at once, within the limits (tests, pictures).
func snap_tilt(new_tilt: float) -> void:
	var limits := tilt_range()
	target_tilt = clampf(new_tilt, limits.x, limits.y)
	tilt = target_tilt
	shadow_step = 0.0
	_apply()


## How deep into the picture the ground at the upper screen edge lies, as a
## multiple of the camera distance (flat ground): 1.4 at 45 degrees, 2.4 at
## 25 (classic); 4.0 at 33 degrees with the wide field of view. Shadows and
## the far plane must reach at least this far. Flatter than `reach_pitch`
## (prompt 246) it stays what it is there: 2.35 classic, 4.6 wide.
func ground_reach() -> float:
	return edge_depths(maxf(pitch(), reach_pitch())).y


## The elevation below which the reach stays the same (radians): where the
## upper screen edge looks `EDGE_BELOW_HORIZON_DEG` below the horizon (21
## degrees classic, 32 wide), at least the flattest tilt without sky
## (`tilt_min_ground`: 25 classic), so shadows and haze cost no more than
## they did at the flattest view before prompt 246.
func reach_pitch() -> float:
	var edge := deg_to_rad(fov_deg) * 0.5 + deg_to_rad(EDGE_BELOW_HORIZON_DEG)
	return maxf(edge, deg_to_rad(float(optics().get("tilt_min_ground", 0.0))))


## How far the upper screen edge has risen to the horizon (prompt 246): 0
## while it looks `EDGE_BELOW_HORIZON_DEG` or more below it (every view
## before the prompt), 1 from the moment it reaches the horizon and the
## sky comes into view. The far plane and the haze follow it.
func sky_share() -> float:
	var below := pitch() - deg_to_rad(fov_deg) * 0.5
	return clampf(1.0 - below / deg_to_rad(EDGE_BELOW_HORIZON_DEG), 0.0, 1.0)


## Farthest the camera could see land (m): to the far corner of the map
## with the land around it (`MapSurround.RING_DIST`, prompt 222); the far
## plane with the sky in view never reaches beyond it.
func view_far() -> float:
	var reach: float = MapSurround.RING_DIST[MapSurround.RING_DIST.size() - 1]
	var land := bounds.grow(reach)
	var eye := Vector2(camera.global_position.x, camera.global_position.z)
	var far := 0.0
	for corner: Vector2 in [land.position, land.end, Vector2(land.position.x, land.end.y), Vector2(land.end.x, land.position.y)]:
		far = maxf(far, eye.distance_to(corner))
	return far


## Distance from the camera to the end of the land in the view (m, prompt
## 246): the end of the land around the map, the nearest of the screen's
## middle and its left and right edge looking along the ground, at most
## `HORIZON_MAX_M`. The haze is opaque before it (`atmosphere.gd`) and the
## far plane there, so land and sky meet in the haze's color wherever the
## camera stands (in the middle of a large map or at its edge).
func land_end() -> float:
	var reach: float = MapSurround.RING_DIST[MapSurround.RING_DIST.size() - 1]
	var land := bounds.grow(reach)
	var eye := Vector2(camera.global_position.x, camera.global_position.z)
	var size := get_viewport().get_visible_rect().size if is_inside_tree() else Vector2(16.0, 9.0)
	var half_wide := atan(tan(deg_to_rad(fov_deg) * 0.5) * size.x / maxf(size.y, 1.0))
	var nearest := INF
	for turn: float in [-half_wide, 0.0, half_wide]:
		# Looking north (-z) at yaw 0; yaw turns to the west (+x left).
		var dir := Vector2(0.0, -1.0).rotated(-yaw + turn)
		var t := INF
		if dir.x > 0.0001:
			t = minf(t, (land.end.x - eye.x) / dir.x)
		elif dir.x < -0.0001:
			t = minf(t, (land.position.x - eye.x) / dir.x)
		if dir.y > 0.0001:
			t = minf(t, (land.end.y - eye.y) / dir.y)
		elif dir.y < -0.0001:
			t = minf(t, (land.position.y - eye.y) / dir.y)
		nearest = minf(nearest, maxf(t, 0.0))
	return minf(nearest, HORIZON_MAX_M)


## How far from the camera a ground point may lie to move the map by a
## drag or to hold it under the pointer while zooming (m): the ground at the
## upper screen edge and a bit, never the land at the horizon (prompt 246),
## which would throw the map hundreds of meters per pixel.
func pick_reach() -> float:
	return distance * ground_reach() * FAR_PER_REACH


## View depth of the ground at the lower (x) and the upper (y) screen edge
## for a camera `elevation` radians above the horizon, as multiples of the
## camera distance (flat ground; the focus in the screen center is at 1).
## `fov`: vertical field of view in degrees, the rig's if negative. An upper
## edge less than 6 degrees below the horizon counts as 6.
func edge_depths(elevation: float, fov := -1.0) -> Vector2:
	var half := deg_to_rad(fov if fov > 0.0 else fov_deg) * 0.5
	var scale := sin(elevation) * cos(half)
	return Vector2(scale / sin(minf(elevation + half, PI * 0.5)), scale / sin(maxf(elevation - half, deg_to_rad(6.0))))


## How much farther the visible ground reaches in front of (x) and behind
## (y) the focus than with the tilt of the zoom: (1, 1) with tilt 0, about
## (1.7, 3.7) tilted flat at the closest zoom. Haze and depth of field
## (`world/atmosphere.gd`) stretch by it, so the screen edges look as hazy
## and as soft at every tilt.
func view_stretch() -> Vector2:
	var now := edge_depths(maxf(pitch(), reach_pitch()))
	var normal := edge_depths(base_pitch())
	return Vector2((1.0 - now.x) / maxf(1.0 - normal.x, 0.001), (now.y - 1.0) / maxf(normal.y - 1.0, 0.001))


func _unhandled_input(event: InputEvent) -> void:
	var wheel := event as InputEventMouseButton
	if wheel != null and wheel.pressed and wheel.shift_pressed and wheel.button_index in [
			MOUSE_BUTTON_WHEEL_UP, MOUSE_BUTTON_WHEEL_DOWN, MOUSE_BUTTON_WHEEL_LEFT, MOUSE_BUTTON_WHEEL_RIGHT]:
		# Shift + wheel: zoom in steps. macOS turns Shift + wheel of a mouse
		# into a sideways wheel, so left counts as up and right as down.
		if Time.get_ticks_msec() - _last_step_ms >= ZOOM_STEP_PAUSE * 1000.0:
			_last_step_ms = Time.get_ticks_msec()
			var closer := wheel.button_index in [MOUSE_BUTTON_WHEEL_UP, MOUSE_BUTTON_WHEEL_LEFT]
			step_zoom(1 if closer else -1, wheel.position)
		get_viewport().set_input_as_handled()
		return
	if event.is_action_pressed("camera_zoom_in"):
		_zoom_by(1.0 / (1.0 + zoom_step * _wheel_factor(event)), event)
	elif event.is_action_pressed("camera_zoom_out"):
		_zoom_by(1.0 + zoom_step * _wheel_factor(event), event)
	elif event is InputEventMagnifyGesture:
		_zoom_by(1.0 / (event as InputEventMagnifyGesture).factor, event)
	elif event is InputEventPanGesture:
		# Two fingers on the trackpad: the map follows the fingers.
		var pan := event as InputEventPanGesture
		_drag_by(pan.position, -pan.delta * trackpad_pan_scale)
	elif event.is_action_pressed("camera_rotate_left"):
		target_yaw += PI / 4.0
	elif event.is_action_pressed("camera_rotate_right"):
		target_yaw -= PI / 4.0
	elif event.is_action_pressed("camera_reset_north"):
		# Turn the shortest way back to a multiple of a full turn.
		target_yaw = roundf(yaw / TAU) * TAU
	elif event.is_action_pressed("camera_tilt_up", true, true):
		tilt_step(1.0)
	elif event.is_action_pressed("camera_tilt_down", true, true):
		tilt_step(-1.0)
	elif event.is_action_pressed("camera_drag"):
		_dragging = true
	elif event.is_action_released("camera_drag"):
		_dragging = false
	elif event is InputEventMouseMotion and (_dragging or (event as InputEventMouseMotion).alt_pressed):
		var motion := event as InputEventMouseMotion
		if motion.shift_pressed:
			# With Shift: turn and tilt around the screen center.
			orbit_by(motion.relative)
		else:
			# Middle mouse button held, or Option/Alt held: grab the map.
			_drag_by(motion.position, motion.relative)
	else:
		return
	get_viewport().set_input_as_handled()


func _process(delta: float) -> void:
	# Followed since the last frame: the zoom must not push the focus away.
	var tracking := _tracked
	_tracked = false
	var direction := Input.get_vector(
		"camera_pan_left", "camera_pan_right", "camera_pan_forward", "camera_pan_back"
	)
	if direction == Vector2.ZERO and edge_scroll_enabled:
		direction = _edge_direction()
	if direction != Vector2.ZERO:
		_glide_target = null
		panned_by_hand.emit()
		var step := direction * pan_speed * distance * delta
		focus += Vector3(step.x, 0.0, step.y).rotated(Vector3.UP, yaw)
	elif _glide_target != null:
		var target := _glide_target as Vector3
		focus = focus.lerp(target, _smooth(glide_smoothing, delta))
		if Vector2(focus.x - target.x, focus.z - target.z).length() < 0.05:
			focus = target
			_glide_target = null

	yaw = lerpf(yaw, target_yaw, _smooth(rotate_smoothing, delta))
	if absf(yaw - target_yaw) < 0.0001:
		yaw = target_yaw
	# Zooming moves the limits: the target stays what the player set, the
	# view itself is clamped in `pitch`.
	tilt = lerpf(tilt, target_tilt, _smooth(tilt_smoothing, delta))
	if absf(tilt - target_tilt) < 0.0001:
		tilt = target_tilt

	var did_apply := false
	if distance != target_distance:
		var anchor_before: Variant = _grab_point(_zoom_anchor)
		# Interpolate in log space so every wheel notch feels the same.
		distance = exp(lerpf(log(distance), log(target_distance), _smooth(zoom_smoothing, delta)))
		if absf(distance - target_distance) < 0.001:
			distance = target_distance
		_apply()
		did_apply = true
		# Keep the ground point under the cursor where it was.
		var anchor_after: Variant = _grab_point(_zoom_anchor)
		# (Not while following a unit: it stays in the screen center.)
		if not tracking and anchor_before != null and anchor_after != null:
			focus += (anchor_before as Vector3) - (anchor_after as Vector3)
			did_apply = false

	# Prompt 208: skip _apply() (2-5 terrain/object queries + look_at) while camera is still.
	if not did_apply and (_applied_focus != focus or _applied_yaw != yaw or _applied_tilt != tilt \
			or _applied_distance != distance or _applied_fov != fov_deg or _applied_bounds != bounds):
		_apply()


func _zoom_by(factor: float, event: InputEvent) -> void:
	target_distance = clampf(target_distance * factor, min_distance, max_distance)
	var mouse := event as InputEventMouse
	_zoom_anchor = (
		mouse.position if mouse else get_viewport().get_visible_rect().size * 0.5
	)


## Grab-the-ground drag: the ground point that was at `position - relative`
## (screen pixels) moves to `position`, i.e. the map follows the pointer.
func _drag_by(position: Vector2, relative: Vector2) -> void:
	_glide_target = null
	panned_by_hand.emit()
	var before: Variant = _grab_point(position - relative)
	var after: Variant = _grab_point(position)
	if before != null and after != null:
		focus += (before as Vector3) - (after as Vector3)
		_apply()


## Radius around the camera in which leaves and needles dissolve (m,
## prompt 246, `env_foliage.gdshader`, set by `atmosphere.gd`): 0 at the
## zoom's tilt and steeper, growing to `FOLIAGE_FADE_M` over the first
## `FOLIAGE_FADE_TILT_DEG` flatter. Low and flat over a wood the camera
## stood in the crowns; lifting it over them made a flat view steep.
func foliage_fade() -> float:
	return FOLIAGE_FADE_M * flat_view()


## How far the camera is tilted flatter than the zoom, 0..1 (full at
## `FOLIAGE_FADE_TILT_DEG`; prompt 246): far tree crowns are lit as seen
## from the side by it (`env_foliage.gdshader`).
func flat_view() -> float:
	return clampf(-tilt / deg_to_rad(FOLIAGE_FADE_TILT_DEG), 0.0, 1.0)


## Whether `point` lies beyond `pick_reach` from the camera (prompt 246):
## health bars and state marks are left out there, so they do not crowd
## along the horizon of a flat view. (Only units above the upper screen
## edge lie that far in a view without sky.)
func beyond_marks(point: Vector3) -> bool:
	var eye := camera.global_position
	return Vector2(point.x - eye.x, point.z - eye.z).length() > pick_reach()


## The ground under a screen point for a drag or a zoom anchor, also outside
## the map; null in the sky or beyond `pick_reach` (prompt 246): the drag
## then does nothing, the zoom goes to the screen center.
func _grab_point(screen: Vector2) -> Variant:
	var hit: Variant = GroundPick.from_screen_any(camera, screen)
	if hit == null:
		return null
	var eye := camera.global_position
	if Vector2((hit as Vector3).x - eye.x, (hit as Vector3).z - eye.z).length() > pick_reach():
		return null
	return hit


func _edge_direction() -> Vector2:
	if not DisplayServer.window_is_focused():
		return Vector2.ZERO
	var size := get_viewport().get_visible_rect().size
	var mouse := get_viewport().get_mouse_position()
	if mouse.x < 0.0 or mouse.y < 0.0 or mouse.x > size.x or mouse.y > size.y:
		return Vector2.ZERO
	var direction := Vector2.ZERO
	if mouse.x <= edge_scroll_margin:
		direction.x = -1.0
	elif mouse.x >= size.x - edge_scroll_margin:
		direction.x = 1.0
	if mouse.y <= edge_scroll_margin:
		direction.y = -1.0
	elif mouse.y >= size.y - edge_scroll_margin:
		direction.y = 1.0
	return direction.normalized()


## Cached state of the last `_apply()` call (prompt 208).
var _applied_focus := Vector3.INF
var _applied_yaw := NAN
var _applied_tilt := NAN
var _applied_distance := -1.0
var _applied_fov := -1.0
var _applied_bounds := Rect2()


## Clamps the focus and places the camera from focus, distance, pitch and yaw.
func _apply() -> void:
	focus.x = clampf(focus.x, bounds.position.x, bounds.end.x)
	focus.z = clampf(focus.z, bounds.position.y, bounds.end.y)
	focus.y = GroundPick.height_at(focus.x, focus.z)
	_applied_focus = focus
	_applied_yaw = yaw
	_applied_tilt = tilt
	_applied_distance = distance
	_applied_fov = fov_deg
	_applied_bounds = bounds
	global_position = focus

	var elevation := pitch()
	var back := Vector3(0.0, sin(elevation), cos(elevation)).rotated(Vector3.UP, yaw)
	camera.global_position = focus + back * distance
	# Close to a hillside the camera would end up inside the ground: lift it.
	var ground := GroundPick.height_at(camera.global_position.x, camera.global_position.z)
	camera.global_position.y = maxf(camera.global_position.y, ground + min_clearance)
	if tilt < 0.0:
		# Tilted flat, a rise between camera and focus would hide the focus
		# (or cut through the near plane): the camera rises until the view
		# ray to the focus clears the ground under it.
		for part: float in [0.25, 0.5, 0.75]:
			var under := focus + back * (distance * part)
			var needed := GroundPick.height_at(under.x, under.z) + min_clearance * part - focus.y
			camera.global_position.y = maxf(camera.global_position.y, focus.y + needed / part)
	# Never inside a building (prompt 078): at the closest zoom the camera
	# is about 11 m up, below the roofs of apartment blocks, church and
	# town hall. Within 2 m of a building it rises over its roof.
	var top := GroundPick.object_top_at(camera.global_position.x, camera.global_position.z, 2.0)
	camera.global_position.y = maxf(camera.global_position.y, top + building_clearance)
	camera.look_at(focus, Vector3.UP)

	if shadow_steps:
		shadow_step = shadow_step_for(distance * shadow_reach(), shadow_step)
		camera.near = near_for(shadow_step)
	else:
		shadow_step = distance * shadow_reach()
		camera.near = maxf(0.05, distance * 0.02)
	shadow_distance = minf(shadow_step, SHADOW_MAX_M)
	# A flat view looks farther (prompt 096): with the tilt at 0 both
	# factors are the exported ones, as before. With the sky in view
	# (prompt 246) it reaches the end of the land around the map.
	camera.far = distance * maxf(far_factor, ground_reach() * FAR_PER_REACH)
	if sky_share() > 0.0:
		camera.far = maxf(camera.far, land_end())
	if sun:
		sun.directional_shadow_max_distance = shadow_distance
		# The splits change only with the shadow distance: between two steps
		# the shadow maps stay the same (prompt 090).
		if shadow_step != _split_step:
			apply_shadow_splits()


## Shadow distance wanted per meter of camera distance: the exported factor,
## more when the tilt shows ground beyond it.
func shadow_reach() -> float:
	return maxf(shadow_distance_factor, ground_reach() * SHADOW_PER_REACH)


## Cascade splits as shares of the shadow distance for the view now (x, y,
## z: four cascades; y alone: two). The perspective's fixed ones, else
## (wide, prompt 217) spread evenly in the logarithm between the ground at
## the lower screen edge and the shadow distance: close up and flat the
## first cascade ends a sixth of the way (one camera distance deep, so the
## foreground keeps its shadow resolution), at the far zoom two fifths.
func shadow_splits() -> Vector3:
	var fixed: Dictionary = optics()
	if fixed.has("splits_4"):
		var four: Vector3 = fixed.splits_4
		return Vector3(four.x, float(fixed.split_2), four.z) if _two_cascades() else four
	var share := edge_depths(pitch()).x / (shadow_reach() * SHADOW_STEP_SLACK)
	# Shadows cut at `SHADOW_MAX_M`: the same depths are a larger share.
	if shadow_distance > 0.0 and shadow_distance < shadow_step:
		share *= shadow_step / shadow_distance
	share = clampf(share, 0.02, 0.6)
	return Vector3(pow(share, 0.75), pow(share, 0.5), pow(share, 0.25))


## Sets the cascade splits of the sun (`shadow_splits`); `world/
## atmosphere.gd` calls it after it set the number of cascades.
func apply_shadow_splits() -> void:
	if sun == null:
		return
	_split_step = shadow_step
	var splits := shadow_splits()
	if _two_cascades():
		sun.directional_shadow_split_1 = splits.y
	else:
		sun.directional_shadow_split_1 = splits.x
		sun.directional_shadow_split_2 = splits.y
		sun.directional_shadow_split_3 = splits.z


func _two_cascades() -> bool:
	return sun != null and sun.directional_shadow_mode == DirectionalLight3D.SHADOW_PARALLEL_2_SPLITS


## Factor on a distance to `camera` for detail levels tuned in meters for
## the classic 30 degrees field of view (prompt 217): with a wider one a
## thing is as small on the screen as that much farther away with 30
## degrees (1.8 at 52 degrees). So soldiers turn into their far forms at
## the same size on the screen in every perspective.
static func detail_distance_factor(camera: Camera3D) -> float:
	return tan(deg_to_rad(camera.fov) * 0.5) / tan(deg_to_rad(15.0))


## The smallest step that reaches `wanted` meters (0 = no step yet).
static func shadow_step_above(wanted: float) -> float:
	var n := ceili(log(maxf(wanted, 1.0) / SHADOW_STEP_BASE) / log(SHADOW_STEP_RATIO) - 0.0001)
	return SHADOW_STEP_BASE * pow(SHADOW_STEP_RATIO, n)


## The shadow distance step for `wanted` meters when `current` is in use:
## up at once when the shadows would end too early, down only when the
## smaller step still has `SHADOW_STEP_HYSTERESIS` to spare.
static func shadow_step_for(wanted: float, current: float) -> float:
	var step := shadow_step_above(wanted)
	if current <= 0.0 or step > current:
		return step
	if shadow_step_above(wanted * (1.0 + SHADOW_STEP_HYSTERESIS)) < current:
		return shadow_step_above(wanted * (1.0 + SHADOW_STEP_HYSTERESIS))
	return current


## Near plane for a shadow distance step: between 1.3 % and 2 % of the
## camera distance, and the same for as long as the step is.
func near_for(step: float) -> float:
	return maxf(0.05, step * NEAR_PER_SHADOW_STEP / maxf(shadow_reach(), 0.001))


static func _smooth(rate: float, delta: float) -> float:
	return 1.0 - exp(-rate * delta)


static func _wheel_factor(event: InputEvent) -> float:
	var button := event as InputEventMouseButton
	# Trackpads send fractional wheel events through `factor`; mice send 0 or 1.
	if button and button.factor > 0.0:
		return button.factor
	return 1.0
