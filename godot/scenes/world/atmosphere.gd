extends Node
## Lighting, atmosphere and biome look of the main scene (prompt 015).
##
## `main.gd` creates this node, calls `setup()` with the scene's
## WorldEnvironment, sun, camera rig and terrain, then `set_biome()` and
## `set_quality()`. It builds a fresh Environment from the BiomePreset
## (res://assets/biomes/<id>.tres) and the quality level (graphics_quality.gd)
## and every frame follows the camera distance:
##
## - haze (depth fog) starts and ends at multiples of the camera distance, so
##   the foreground stays clear at every zoom and the upper screen edge lies
##   in light haze;
## - SSAO radius grows with the distance: contact shadows up close, shading of
##   hollows from far away;
## - the snowfall volume (winter) is scaled around the camera focus.
## - tilt-shift depth of field (prompt 057): the ground in front of and behind
##   the focus blurs, so the upper and lower screen edges are soft like a
##   photo of a model. Setting "depth_of_field" (menu, `DOF_MODES`): "off"
##   (the default since prompt 217), "subtle" only at close zoom,
##   "miniature" strong, up to middle zoom and with stronger colours; never
##   on quality low. Prompt 183: the near blur fades
##   out as the camera tilts flat and the far blur then starts at a screen
##   row (`DOF_FLAT_*`), so the foreground, where the player's units stand,
##   stays sharp in a flat view.
##
## Shadows: the rig sets `directional_shadow_max_distance` from the camera
## distance (`shadow_distance_factor`), in steps (prompt 090: the next step
## above it, up to 1.6 times as far); the cascade splits are fractions of
## it and put the cascades where the ground is seen (about 0.8 to 1.5 camera
## distances), not near the camera where there is only air. The camera rig
## sets them (prompt 217, `rts_camera.gd` `shadow_splits`): fixed ones for
## the classic perspective, by the view angle for the wide one, whose
## shadows reach much farther. The perspective also gives a factor on the
## haze range: the wide view looks 4 camera distances deep, its haze starts
## in the upper third of the screen and thickens to the horizon.
##
## Cloud shadows (prompt 087): large soft patches drift with the wind of the
## simulation over the map and dim the direct sunlight of every world shader
## (`cloud_shadow.gdshaderinc`, global shader uniforms). Their position runs
## with the game time (`cloud_clock`, set by main.gd: they stand in the pause
## and follow replays and recordings); strength, cover, size and softness
## come from the preset (`WeatherLook.adjust`), the setting "cloud_shadows"
## turns them off. Without `cloud_clock` (map editor, tools) there are none.
##
## Sky (prompt 246): `sky.gdshader` instead of Godot's procedural sky. It
## draws the same gradient (so the ambient light from the sky stays what it
## was) and, in the picture only, the sun disk, clouds of the same noise,
## clock and wind as the cloud shadows (they stand where their shadows fall
## and in the pause; still without `cloud_clock`; the setting
## "cloud_shadows" does not touch them) and a band of the far haze at the
## horizon. Cover and colors per weather and time of day (`_sky_material`).
## Tilted flat enough to see the sky (`rts_camera.gd` `sky_share`), the
## haze closes towards the horizon: it reaches to the end of the land around
## the map and becomes opaque there (`HORIZON_HAZE`), so land and sky meet
## in the same color.
##
## Presentation only: nothing here reaches the simulation.

const BiomePreset := preload("res://assets/biomes/biome_preset.gd")
const GraphicsQuality := preload("res://scenes/world/graphics_quality.gd")
const WeatherLook := preload("res://scenes/world/weather_look.gd")
const Settings := preload("res://scenes/menu/settings.gd")

const BIOMES_DIR := "res://assets/biomes/"
const BIOMES: Array[String] = ["forest", "desert", "winter", "mediterranean"]
## Shadow distance as a multiple of the camera distance (the visible ground
## ends at about 1.5 distances; the rest keeps shadows of hills off screen).
const SHADOW_DISTANCE_FACTOR := 1.8
## Cascade splits as fractions of the shadow distance (4 and 2 cascades)
## for a rig that does not set them itself (`rts_camera.gd` does).
const SPLITS_4 := Vector3(0.45, 0.58, 0.75)
const SPLIT_2 := 0.55
## Tilt-shift depth of field per setting "depth_of_field" ("off" has no
## entry). zoom: full below the first camera distance (m), none above the
## second; sharp band from `near` to `far` camera distances along the view,
## blurred over `transition` distances beyond; amount: blur size; shape and
## blur_quality: RenderingServer DOFBokehShape / DOFBlurQuality; saturation
## and contrast: factors on the biome's, fading out with the blur.
## "subtle" (prompt 057) only softens the screen edges at close zoom.
## "miniature" is the look of a photo of a model railway: a narrow sharp band
## across the screen up to middle zoom, and stronger colours.
const DOF_MODES: Dictionary[String, Dictionary] = {
	"subtle": {
		"zoom": Vector2(30.0, 60.0), "near": 0.86, "far": 1.1, "transition": 0.22, "amount": 0.09,
		# Cheapest blur: the blurred band is ground texture, no bokeh highlights.
		"shape": RenderingServer.DOF_BOKEH_BOX, "blur_quality": RenderingServer.DOF_BLUR_QUALITY_VERY_LOW,
		"saturation": 1.0, "contrast": 1.0,
	},
	"miniature": {
		"zoom": Vector2(150.0, 350.0), "near": 0.95, "far": 1.05, "transition": 0.2, "amount": 0.22,
		"shape": RenderingServer.DOF_BOKEH_HEXAGON, "blur_quality": RenderingServer.DOF_BLUR_QUALITY_MEDIUM,
		"saturation": 1.18, "contrast": 1.05,
	},
}
## View angle rule of the depth of field (prompt 183), in degrees of camera
## elevation: the near blur is full at `DOF_FLAT_DEG.y` and steeper and none
## at `DOF_FLAT_DEG.x` and flatter (smoothstep between). 45 degrees is the
## zoom's own angle at close zoom, where "subtle" is on, so the default view
## does not change; the flattest angle in a match (25) has no near blur. A
## flat camera sees the ground below the focus close to it, so a near blur
## there covered the lower half of the screen and the player's own units.
const DOF_FLAT_DEG := Vector2(30.0, 45.0)
## In a flat view the far blur starts at the ground seen this far up the
## screen (0 = lower edge, 1 = upper edge) and is full at the second row,
## unless the band of the mode already reaches farther: everything below
## the middle stays sharp, only the upper part of the picture is soft.
const DOF_FLAT_ROWS := Vector2(0.6, 0.85)
## Cloud shadows (prompt 087): meters of ground per repeat of the noise
## texture at `cloud_shadow_scale` 1, its size in pixels and the noise
## frequency per pixel (patches of about 100-400 m), and the drift speed in
## m/s of game time: 10 m/s plus 4 s per (m/s) of simulation wind, at most
## 20 (calm but visible; real low clouds move 5-15 m/s, at the time factor 2
## that would be 10-30).
const CLOUD_REPEAT_M := 1600.0
const CLOUD_TEX_SIZE := 256
const CLOUD_FREQUENCY := 0.022
const CLOUD_SPEED := Vector2(10.0, 20.0)
const CLOUD_SPEED_PER_WIND := 4.0
## The second noise layer drifts this much slower and turned by this angle,
## so the patches change their shape as they go.
const CLOUD_SECOND_SPEED := 0.7
const CLOUD_SECOND_TURN_DEG := 25.0
## SSAO radius in meters: distance * factor, clamped.
const SSAO_RADIUS_FACTOR := 0.025
const SSAO_RADIUS_RANGE := Vector2(0.6, 10.0)
## Environment materials whose wind parameters follow the preset.
const WIND_MATERIALS: Array[String] = [
	"res://assets/materials/env/bark.tres",
	"res://assets/materials/env/foliage.tres",
	# the roof snow lies thicker on the lee side (prompt 080)
	"res://assets/materials/env/roof.tres",
	"res://assets/materials/env/metal.tres",
	"res://assets/materials/env/plaster.tres",
	"res://assets/materials/env/meadow_tuft.tres",
	"res://assets/materials/env/tall_grass.tres",
	"res://assets/materials/env/ground_scatter.tres",
]
const VIGNETTE_SHADER: Shader = preload("res://assets/shaders/vignette.gdshader")
const SKY_SHADER: Shader = preload("res://assets/shaders/sky.gdshader")
## Clouds in the sky (prompt 246): height of their plane in meters, share
## of the sky they hide at their core, clear and overcast.
const SKY_CLOUD_HEIGHT := 1500.0
## ... and how much larger their patches are than those of the shadows
## (cumulus of some hundred meters to two kilometers).
const SKY_CLOUD_SCALE := 4.0
const SKY_CLOUD_OPACITY := Vector2(0.85, 0.97)
## The haze with the sky in view (prompt 246, `sky_share` 1): opaque at
## this share of the distance to the end of the land around the map in
## the view (`rts_camera.gd` `land_end`).
const HORIZON_HAZE := 1.0
const HORIZON_HAZE_END := 0.8
## Minimum zoom percentage at which water surfaces animate; below 50 % zoom
## `water_time` stays frozen at its current phase to avoid distant shimmer.
const WATER_MOTION_MIN_ZOOM_PCT := 50

var preset: BiomePreset
## Shadow blur of the sun (prompt 057: 2 for softer edges, was 1).
var shadow_blur := 2.0
var quality := GraphicsQuality.DEFAULT
## Weather and time of day of the match (prompt 040, `set_weather`): the
## preset is the biome's as it looks then (`WeatherLook.adjust`).
var weather := "clear"
var daytime := "day"
## Look of the map on top of its biome (prompt 122, `look_from`); set
## before `set_biome`.
var look := ""
var _biome_preset: BiomePreset

var _world_env: WorldEnvironment
var _env: Environment
var _sun: DirectionalLight3D
var _rig: Node3D
var _terrain: Node
var _vignette: ShaderMaterial
var _snow_root: Node3D
var _snow: GPUParticles3D
var _drizzle_root: Node3D
var _drizzle: GPUParticles3D
var _dof: CameraAttributesPractical
## Mode whose bokeh shape and blur quality are set (they are global).
var _dof_mode := ""
## false: the depth of field ignores the view angle, as before prompt 183
## (only for the comparison pictures of `tools/dof_shots.gd`).
var dof_view_angle := true
## Focus distance in meters and camera elevation in radians for the depth
## of field when the camera is not where the rig would put it (the free
## camera of `tools/trailer_shots.gd`); negative: the rig's.
var dof_focus := -1.0
var dof_elevation := -1.0
## Game time in seconds and simulation wind (m/s, x east, y south) for the
## cloud shadows: `func() -> Vector3(seconds, wind.x, wind.y)`; empty: none.
var cloud_clock := Callable()
## Values of the last frame (self-test): offsets and shape as set.
var cloud_offset := Vector4.ZERO
## ... and of the clouds in the sky (prompt 246).
var sky_cloud_offset := Vector4.ZERO
## Radius of the dissolved leaves around the camera last set (prompt 246).
var _foliage_fade := 0.0
var cloud_shape := Vector4.ZERO
## Accumulated water animation time in seconds (global shader uniform `water_time`);
## frozen when zoomed out below `WATER_MOTION_MIN_ZOOM_PCT`.
var water_time := 0.0
## Noise levels (sorted samples of the texture) to turn a cover share into
## a threshold.
static var _cloud_levels := PackedFloat32Array()
static var _cloud_texture: ImageTexture
## `--no-cloud-shadows` (measurements, prompt 087): off whatever the setting.
static var _no_clouds_arg := "--no-cloud-shadows" in OS.get_cmdline_user_args()


func setup(world_env: WorldEnvironment, sun: DirectionalLight3D, camera_rig: Node3D, terrain: Node) -> void:
	# No cloud shadows until a match sets them (a previous match may have).
	RenderingServer.global_shader_parameter_set(&"cloud_shadow_shape", Vector4(0.0, 0.0, 0.6, 0.08))
	water_time = 0.0
	RenderingServer.global_shader_parameter_set(&"water_time", 0.0)
	_world_env = world_env
	_sun = sun
	_rig = camera_rig
	_terrain = terrain
	if "shadow_distance_factor" in _rig:
		_rig.shadow_distance_factor = SHADOW_DISTANCE_FACTOR

	var layer := CanvasLayer.new()
	layer.name = "Vignette"
	layer.layer = 0
	var rect := ColorRect.new()
	rect.set_anchors_preset(Control.PRESET_FULL_RECT)
	rect.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_vignette = ShaderMaterial.new()
	_vignette.shader = VIGNETTE_SHADER
	rect.material = _vignette
	layer.add_child(rect)
	add_child(layer)


## The biome named by `--biome=<id>`, else `map_biome` (from map.toml), else
## forest.
static func biome_from(map_biome: String) -> String:
	for arg in OS.get_cmdline_user_args():
		if arg.begins_with("--biome="):
			var id := arg.trim_prefix("--biome=")
			if id in BIOMES:
				return id
			push_warning("unknown biome '%s', using the map's" % id)
	return map_biome if map_biome in BIOMES else "forest"


## The look named by `--look=<id>` (`--look=plain`: none), else `map_look`
## (from map.toml, prompt 122): "" or `vivid`.
static func look_from(map_look: String) -> String:
	for arg in OS.get_cmdline_user_args():
		if arg.begins_with("--look="):
			var id := arg.trim_prefix("--look=")
			return "" if id == "plain" else id
	return map_look


## The preset of biome `id`; with a `look` (prompt 122) its variant
## `<id>_<look>.tres` when there is one (other biomes keep their plain look).
static func load_preset(id: String, look := "") -> BiomePreset:
	if not look.is_empty():
		var variant := BIOMES_DIR + id + "_" + look + ".tres"
		if ResourceLoader.exists(variant):
			return load(variant) as BiomePreset
	var path := BIOMES_DIR + id + ".tres"
	if ResourceLoader.exists(path):
		return load(path) as BiomePreset
	push_warning("no biome preset %s" % path)
	return BiomePreset.new()


func set_biome(id: String) -> void:
	_biome_preset = load_preset(id, look)
	preset = WeatherLook.adjust(_biome_preset, weather, daytime)
	_apply()


## Weather and time of day (prompt 040); applies at once if a biome is set.
func set_weather(weather_name: String, daytime_name: String) -> void:
	weather = weather_name
	daytime = daytime_name
	if _biome_preset:
		preset = WeatherLook.adjust(_biome_preset, weather, daytime)
		_apply()


func set_quality(level: String) -> void:
	quality = level if level in GraphicsQuality.LEVELS else GraphicsQuality.DEFAULT
	_apply()


func _apply() -> void:
	if preset == null or _world_env == null:
		return
	var q := GraphicsQuality.settings(quality)
	# Without land around the map (quality low) its edge would stand
	# against the sky: the camera keeps the old flattest tilt (prompt 246).
	if _rig.has_method(&"set_sky_tilt"):
		_rig.set_sky_tilt(bool(q.get("surround", true)))
	_apply_sun(q)
	_env = _build_environment(q)
	_world_env.environment = _env
	_apply_viewport(q)
	_vignette.set_shader_parameter("amount", preset.vignette)
	# Clay roofs and biome look (prompts 122, 208, 223).
	var roof := preset.roof_tint
	RenderingServer.global_shader_parameter_set(&"env_roof_tint", Vector4(roof.r, roof.g, roof.b, roof.a))
	EnvLook.apply_global(preset.env_biome, preset.autumn_foliage)
	for path in WIND_MATERIALS:
		var mat := load(path) as ShaderMaterial
		if mat:
			mat.set_shader_parameter("wind_strength", preset.wind_strength)
			mat.set_shader_parameter("wind_direction", preset.wind_direction)
			mat.set_shader_parameter("wind_speed", preset.wind_speed)
			mat.set_shader_parameter("tree_sway", preset.tree_sway)
			mat.set_shader_parameter("leaf_flutter", preset.leaf_flutter)
	if _terrain and _terrain.has_method("apply_biome"):
		_terrain.apply_biome(preset)
	if _terrain and _terrain.has_method("set_quality"):
		_terrain.set_quality(quality)
	_build_snow(int(q.snow_particles) if preset.snowfall > 0.0 else 0)
	_build_drizzle(int(q.snow_particles) if preset.rainfall > 0.0 and weather != "rain" else 0)
	_follow_camera()


func _apply_sun(q: Dictionary) -> void:
	var el := deg_to_rad(preset.sun_elevation_deg)
	var az := deg_to_rad(preset.sun_azimuth_deg)
	# Direction towards the sun: bearing 0 = north (-Z), 90 = east (+X).
	var to_sun := Vector3(sin(az) * cos(el), sin(el), -cos(az) * cos(el))
	_sun.basis = Basis.looking_at(-to_sun, Vector3.UP)
	# Meadow relief and its fake clump shadows (prompt 191), by quality;
	# the shadows are weaker in weak or soft sun.
	var sun_k := clampf(preset.sun_energy / 2.0, 0.0, 1.0) * preset.shadow_opacity
	if not bool(q.ground_shadows):
		sun_k = 0.0
	RenderingServer.global_shader_parameter_set(&"ground_sun", Vector4(to_sun.x, to_sun.y, to_sun.z, sun_k))
	RenderingServer.global_shader_parameter_set(&"ground_relief", 1.0 if bool(q.ground_relief) else 0.0)
	_sun.light_color = preset.sun_color
	_sun.light_energy = preset.sun_energy
	_sun.light_angular_distance = 0.0
	_sun.shadow_enabled = true
	_sun.shadow_opacity = preset.shadow_opacity
	# Softer shadow edges (prompt 057): the PCF kernel of the soft filters
	# grows with the blur; hard shadows (low) stay hard.
	_sun.shadow_blur = shadow_blur
	_sun.shadow_bias = 0.05
	_sun.shadow_normal_bias = 1.0
	_sun.directional_shadow_blend_splits = int(q.cascades) == 4
	_sun.directional_shadow_fade_start = 0.9
	if int(q.cascades) == 4:
		_sun.directional_shadow_mode = DirectionalLight3D.SHADOW_PARALLEL_4_SPLITS
		_sun.directional_shadow_split_1 = SPLITS_4.x
		_sun.directional_shadow_split_2 = SPLITS_4.y
		_sun.directional_shadow_split_3 = SPLITS_4.z
	else:
		_sun.directional_shadow_mode = DirectionalLight3D.SHADOW_PARALLEL_2_SPLITS
		_sun.directional_shadow_split_1 = SPLIT_2
	# The camera's perspective knows its splits (prompt 217).
	if _rig.has_method(&"apply_shadow_splits") and _rig.get("sun") == _sun:
		_rig.apply_shadow_splits()
	RenderingServer.directional_shadow_atlas_set_size(int(q.shadow_size), true)
	RenderingServer.directional_soft_shadow_filter_set_quality(int(q.shadow_filter))


## The values of the camera's perspective (`rts_camera.gd` `PERSPECTIVES`);
## empty for a rig without.
func _optics() -> Dictionary:
	return _rig.optics() if _rig != null and _rig.has_method(&"optics") else {}


func _build_environment(q: Dictionary) -> Environment:
	var e := Environment.new()
	var has_surround := bool(q.get("surround", true))
	var sky := Sky.new()
	sky.sky_material = _sky_material(has_surround)
	e.background_mode = Environment.BG_SKY
	e.sky = sky
	e.ambient_light_source = Environment.AMBIENT_SOURCE_SKY
	e.ambient_light_sky_contribution = preset.ambient_sky_contribution
	e.ambient_light_color = preset.sky_horizon
	e.ambient_light_energy = preset.ambient_energy
	e.reflected_light_source = Environment.REFLECTION_SOURCE_SKY

	e.tonemap_mode = Environment.TONE_MAPPER_AGX
	e.tonemap_exposure = preset.exposure
	e.tonemap_white = preset.white

	e.adjustment_enabled = true
	e.adjustment_contrast = preset.contrast
	e.adjustment_saturation = preset.saturation
	if preset.color_correction:
		var tex := GradientTexture1D.new()
		tex.gradient = preset.color_correction
		tex.width = 256
		e.adjustment_color_correction = tex

	e.fog_enabled = preset.haze_amount > 0.0
	e.fog_mode = Environment.FOG_MODE_DEPTH
	e.fog_density = preset.haze_amount
	e.fog_depth_curve = preset.haze_curve
	e.fog_light_color = preset.haze_color
	e.fog_light_energy = 1.0
	e.fog_sun_scatter = 0.08
	e.fog_aerial_perspective = preset.aerial_perspective
	e.fog_sky_affect = 0.4 if has_surround else 0.72

	e.ssao_enabled = int(q.ssao) >= 0
	e.ssao_intensity = 1.6
	e.ssao_power = 1.4
	e.ssao_detail = 0.6
	e.ssao_horizon = 0.06
	e.ssao_sharpness = 0.98
	e.ssao_light_affect = 0.15
	e.ssao_ao_channel_affect = 0.3
	if e.ssao_enabled:
		RenderingServer.environment_set_ssao_quality(int(q.ssao), bool(q.ssao_half), 0.5, 2, 50.0, 300.0)
	e.ssil_enabled = bool(q.ssil)

	e.glow_enabled = bool(q.glow)
	e.glow_intensity = 0.35
	e.glow_strength = 0.9
	e.glow_bloom = 0.0
	e.glow_hdr_threshold = 1.1
	e.glow_blend_mode = Environment.GLOW_BLEND_MODE_SOFTLIGHT
	return e


func _apply_viewport(q: Dictionary) -> void:
	var vp := get_viewport()
	vp.msaa_3d = int(q.msaa) as Viewport.MSAA
	vp.screen_space_aa = Viewport.SCREEN_SPACE_AA_FXAA if bool(q.fxaa) else Viewport.SCREEN_SPACE_AA_DISABLED


func _process(delta: float) -> void:
	_follow_camera()
	_update_clouds()
	_update_water_time(delta)


## Advances the global `water_time` shader clock while zoomed in to at least
## `WATER_MOTION_MIN_ZOOM_PCT` (50 %); below 50 % zoom water freezes at its
## current phase without snapping.
func _update_water_time(delta: float) -> void:
	if not _water_moves():
		return
	water_time += delta
	RenderingServer.global_shader_parameter_set(&"water_time", water_time)


func _water_moves() -> bool:
	if _rig == null:
		return true
	if "start_distance" in _rig and "distance" in _rig:
		var pct := roundi(float(_rig.start_distance) / maxf(float(_rig.distance), 0.001) * 100.0)
		return pct >= WATER_MOTION_MIN_ZOOM_PCT
	return true


## The sky (prompt 246): the gradient of the procedural sky it replaces,
## with the same colors; the clouds by the weather's cover
## (`cloud_shadow_cover`: few light ones on a clear day, a closed grey
## deck in rain); the band at the horizon in the color of the far haze.
## `surround` false (quality low, prompt 222 variant c): the lower half
## blends towards the haze, so the map edge fades more calmly.
func _sky_material(surround: bool) -> ShaderMaterial:
	var mat := ShaderMaterial.new()
	mat.shader = SKY_SHADER
	mat.set_shader_parameter("sky_top_color", preset.sky_top)
	mat.set_shader_parameter("sky_horizon_color", preset.sky_horizon)
	mat.set_shader_parameter("ground_horizon_color", preset.ground_horizon if surround else preset.ground_horizon.lerp(preset.haze_color, 0.55))
	mat.set_shader_parameter("ground_bottom_color", preset.ground_bottom if surround else preset.ground_bottom.lerp(preset.ground_horizon, 0.35))
	mat.set_shader_parameter("sun_angle_max", deg_to_rad(8.0))
	# Far haze: the haze color with the sky's share of aerial perspective.
	var far := preset.haze_color.lerp(preset.sky_horizon.lerp(preset.ground_horizon, 0.5), preset.aerial_perspective)
	mat.set_shader_parameter("horizon_haze", far)
	_make_cloud_texture()
	var cover := clampf(preset.cloud_shadow_cover, 0.0, 1.0)
	mat.set_shader_parameter("cloud_repeat", 1.0 / (CLOUD_REPEAT_M * preset.cloud_shadow_scale * SKY_CLOUD_SCALE))
	mat.set_shader_parameter("cloud_height", SKY_CLOUD_HEIGHT)
	mat.set_shader_parameter("cloud_threshold", cloud_threshold(cover))
	mat.set_shader_parameter("cloud_softness", maxf(preset.cloud_shadow_softness, 0.05))
	mat.set_shader_parameter("cloud_opacity", lerpf(SKY_CLOUD_OPACITY.x, SKY_CLOUD_OPACITY.y, smoothstep(0.3, 0.9, cover)))
	# Lit by the sun on a clear day, grey and darker the more they cover;
	# as dark as the sky at night.
	var light := clampf(preset.sun_energy / 2.0, 0.12, 1.0)
	var heavy := smoothstep(0.5, 1.0, cover)
	var lit := Color.WHITE.lerp(preset.sun_color, 0.25).lerp(preset.sky_horizon, 0.25 + 0.45 * heavy)
	var shade := preset.sky_horizon.lerp(preset.sky_top, 0.35).darkened(0.18 + 0.22 * heavy)
	mat.set_shader_parameter("cloud_lit", Color(lit.r * light, lit.g * light, lit.b * light))
	mat.set_shader_parameter("cloud_shade", Color(shade.r * light, shade.g * light, shade.b * light))
	return mat


## Sets the cloud uniforms for this frame (prompts 087, 246): where the
## pattern lies (sky and shadows), and the shadows' strength.
func _update_clouds() -> void:
	if _rig != null and _rig.get("camera") != null:
		var eye: Vector3 = (_rig.camera as Camera3D).global_position
		RenderingServer.global_shader_parameter_set(&"sky_eye", eye)
	if preset == null or not cloud_clock.is_valid():
		if cloud_shape.y != 0.0:
			cloud_shape = Vector4.ZERO
			RenderingServer.global_shader_parameter_set(&"cloud_shadow_shape", Vector4(0.0, 0.0, 0.6, 0.08))
		return
	var strength := 0.0
	if Settings.get_value("cloud_shadows") and not _no_clouds_arg:
		strength = preset.cloud_shadow_strength
	_make_cloud_texture()
	var clock: Vector3 = cloud_clock.call()
	var wind := Vector2(clock.y, clock.z)
	var dir := wind.normalized() if wind.length() > 0.01 else preset.wind_direction.normalized()
	var speed := clampf(CLOUD_SPEED.x + wind.length() * CLOUD_SPEED_PER_WIND, CLOUD_SPEED.x, CLOUD_SPEED.y)
	var repeat := CLOUD_REPEAT_M * preset.cloud_shadow_scale
	var t := clock.x
	# The pattern moves downwind: its texture coordinate moves upwind.
	var first := -dir * speed * t / repeat
	var second := -dir.rotated(deg_to_rad(CLOUD_SECOND_TURN_DEG)) * speed * CLOUD_SECOND_SPEED * t * 1.7 / repeat
	cloud_offset = Vector4(fposmod(first.x, 1.0), fposmod(first.y, 1.0), fposmod(second.x, 1.0), fposmod(second.y, 1.0))
	RenderingServer.global_shader_parameter_set(&"cloud_shadow_offset", cloud_offset)
	# The sky's patches are larger: the same meters per second are fewer
	# texture repeats.
	var sky := Vector4(first.x, first.y, second.x, second.y) / SKY_CLOUD_SCALE
	sky_cloud_offset = Vector4(fposmod(sky.x, 1.0), fposmod(sky.y, 1.0), fposmod(sky.z, 1.0), fposmod(sky.w, 1.0))
	RenderingServer.global_shader_parameter_set(&"sky_cloud_offset", sky_cloud_offset)
	if strength <= 0.0:
		if cloud_shape.y != 0.0:
			cloud_shape = Vector4.ZERO
			RenderingServer.global_shader_parameter_set(&"cloud_shadow_shape", Vector4(0.0, 0.0, 0.6, 0.08))
		return
	cloud_shape = Vector4(1.0 / repeat, strength, cloud_threshold(preset.cloud_shadow_cover), preset.cloud_shadow_softness)
	RenderingServer.global_shader_parameter_set(&"cloud_shadow_shape", cloud_shape)


## Noise level above which a share `cover` of the ground lies in cloud
## shadow (the two layers mixed as in the shader, from the texture).
static func cloud_threshold(cover: float) -> float:
	_make_cloud_texture()
	var n := _cloud_levels.size()
	return _cloud_levels[clampi(int((1.0 - clampf(cover, 0.0, 1.0)) * (n - 1)), 0, n - 1)]


## The tileable noise of the cloud shadows, made once per run (the same
## every time: fixed seed); also measures its levels for `cloud_threshold`.
static func _make_cloud_texture() -> void:
	if _cloud_texture != null:
		return
	var noise := FastNoiseLite.new()
	noise.seed = 87
	noise.noise_type = FastNoiseLite.TYPE_SIMPLEX_SMOOTH
	noise.frequency = CLOUD_FREQUENCY
	noise.fractal_type = FastNoiseLite.FRACTAL_FBM
	noise.fractal_octaves = 4
	var image := noise.get_seamless_image(CLOUD_TEX_SIZE, CLOUD_TEX_SIZE, false, false, 0.1, true)
	image.convert(Image.FORMAT_L8)
	image.generate_mipmaps()
	_cloud_texture = ImageTexture.create_from_image(image)
	RenderingServer.global_shader_parameter_set(&"cloud_shadow_tex", _cloud_texture)
	# Levels of the mix the shader samples (a: uv, b: uv × 1.7), every
	# second pixel.
	var levels := PackedFloat32Array()
	var size := CLOUD_TEX_SIZE
	for y in range(0, size, 2):
		for x in range(0, size, 2):
			var a := image.get_pixel(x, y).r
			var bx := int(fposmod(x * 1.7 + 0.37 * size, size))
			var by := int(fposmod(y * 1.7 + 0.61 * size, size))
			var b := image.get_pixel(bx, by).r
			levels.append(a * 0.62 + b * 0.38)
	levels.sort()
	_cloud_levels = levels


## Zoom-dependent values: haze range, SSAO radius, snow volume.
func _follow_camera() -> void:
	if _env == null or _rig == null:
		return
	var d: float = _rig.distance
	# A camera tilted flat (prompt 096) sees ground far behind the focus:
	# the haze reaches as much farther, so the upper screen edge is as hazy
	# as with the tilt of the zoom. (Never nearer: a steep view keeps it.)
	var stretch := Vector2.ONE
	var haze_reach := 1.0
	if _rig.has_method(&"view_stretch"):
		stretch = _rig.view_stretch()
		haze_reach = maxf(_rig.ground_reach() / _rig.edge_depths(_rig.base_pitch()).y, 1.0)
	# The wide perspective looks far at every tilt (prompt 217).
	haze_reach *= float(_optics().get("haze", 1.0))
	_env.fog_depth_begin = d * preset.haze_begin * haze_reach
	_env.fog_depth_end = d * preset.haze_end * haze_reach
	_env.fog_density = preset.haze_amount
	# With the sky in view (prompt 246) the haze closes at the horizon.
	var sky_share: float = _rig.sky_share() if _rig.has_method(&"sky_share") else 0.0
	if sky_share > 0.0:
		var horizon: float = _rig.land_end() * HORIZON_HAZE_END
		_env.fog_depth_end = lerpf(_env.fog_depth_end, maxf(_env.fog_depth_end, horizon), sky_share)
		_env.fog_density = lerpf(preset.haze_amount, maxf(preset.haze_amount, HORIZON_HAZE), sky_share)
	_env.ssao_radius = clampf(d * SSAO_RADIUS_FACTOR, SSAO_RADIUS_RANGE.x, SSAO_RADIUS_RANGE.y)
	# Leaves around a camera tilted flat dissolve (prompt 246).
	var fade: float = _rig.foliage_fade() if _rig.has_method(&"foliage_fade") else 0.0
	if fade != _foliage_fade:
		_foliage_fade = fade
		RenderingServer.global_shader_parameter_set(&"camera_foliage_fade", fade)
		RenderingServer.global_shader_parameter_set(&"camera_flat_view", _rig.flat_view())
	if _snow_root:
		_snow_root.global_position = _rig.focus
		_snow_root.scale = Vector3.ONE * clampf(d / 60.0, 0.4, 10.0)
	if _drizzle_root:
		_drizzle_root.global_position = _rig.focus
		_drizzle_root.scale = Vector3.ONE * clampf(d / 60.0, 0.4, 10.0)
	_follow_dof(d if dof_focus <= 0.0 else dof_focus, stretch)


## Tilt-shift depth of field around the focus distance (`DOF_MODES`), with
## the mode's stronger colours as far as the blur is on. `stretch`: how much
## farther the ground reaches before and behind the focus than with the
## tilt of the zoom; the sharp band and the transitions widen with it.
## The view angle rule (prompt 183, `dof_flat_share`): the flatter the
## camera, the less near blur (off when flat) and the farther up the screen
## the far blur starts (`DOF_FLAT_ROWS`).
func _follow_dof(d: float, stretch := Vector2.ONE) -> void:
	var camera: Camera3D = _rig.get("camera")
	if camera == null:
		return
	var mode_name: String = Settings.get_value("depth_of_field")
	var mode: Dictionary = DOF_MODES.get(mode_name, {})
	var amount := 0.0
	if not mode.is_empty() and quality != "low":
		var zoom: Vector2 = mode.zoom
		amount = 1.0 - smoothstep(zoom.x, zoom.y, d)
	_env.adjustment_saturation = preset.saturation * lerpf(1.0, float(mode.get("saturation", 1.0)), amount)
	_env.adjustment_contrast = preset.contrast * lerpf(1.0, float(mode.get("contrast", 1.0)), amount)
	if amount <= 0.0:
		if camera.attributes == _dof and _dof != null:
			camera.attributes = null
		return
	if _dof == null:
		_dof = CameraAttributesPractical.new()
		_dof.dof_blur_far_enabled = true
	if _dof_mode != mode_name:
		_dof_mode = mode_name
		RenderingServer.camera_attributes_set_dof_blur_bokeh_shape(int(mode.shape) as RenderingServer.DOFBokehShape)
		RenderingServer.camera_attributes_set_dof_blur_quality(int(mode.blur_quality) as RenderingServer.DOFBlurQuality, false)
	if camera.attributes != _dof:
		camera.attributes = _dof
	var flat := 0.0
	var far_rows := Vector2.ONE
	if dof_view_angle and _rig.has_method(&"pitch"):
		var elevation: float = _rig.pitch() if dof_elevation < 0.0 else dof_elevation
		flat = dof_flat_share(elevation)
		var fov := deg_to_rad(camera.fov)
		far_rows = Vector2(row_depth(elevation, fov, DOF_FLAT_ROWS.x), row_depth(elevation, fov, DOF_FLAT_ROWS.y))
	var transition := d * float(mode.transition)
	_dof.dof_blur_amount = float(mode.amount) * amount
	# Near: the blurred depths shrink towards the camera and are gone when
	# flat; off then, so the near pass is skipped.
	var near_keep := 1.0 - flat
	_dof.dof_blur_near_enabled = near_keep > 0.0
	_dof.dof_blur_near_distance = d * (1.0 - (1.0 - float(mode.near)) * stretch.x) * near_keep
	_dof.dof_blur_near_transition = transition * stretch.x * near_keep
	# Far: from the band of the mode towards the screen rows, never nearer.
	var far := d * (1.0 + (float(mode.far) - 1.0) * stretch.y)
	var far_transition := transition * stretch.y
	var row_far := maxf(far, d * far_rows.x)
	var row_transition := maxf(far_transition, d * (far_rows.y - far_rows.x))
	_dof.dof_blur_far_distance = lerpf(far, row_far, flat)
	_dof.dof_blur_far_transition = lerpf(far_transition, row_transition, flat)


## How flat the camera is for the depth of field (prompt 183): 0 at
## `DOF_FLAT_DEG.y` and steeper (the tilt-shift look as before), 1 at
## `DOF_FLAT_DEG.x` and flatter (no near blur, far blur only up the screen).
static func dof_flat_share(elevation: float) -> float:
	return 1.0 - smoothstep(DOF_FLAT_DEG.x, DOF_FLAT_DEG.y, rad_to_deg(elevation))


## View depth of flat ground seen at screen row `row` (0 = lower edge, 1 =
## upper edge) by a camera `elevation` radians above the horizon with a
## vertical field of view `fov`, in camera distances (the focus in the
## screen center is at 1). Rays that would meet the ground less than 1
## degree below the horizon count as meeting it there.
static func row_depth(elevation: float, fov: float, row: float) -> float:
	var up := atan((row * 2.0 - 1.0) * tan(fov * 0.5))
	return sin(elevation) * cos(up) / sin(maxf(elevation - up, deg_to_rad(1.0)))


## Snowfall: a box of falling flakes around the camera focus, in local
## coordinates of a node that is scaled with the camera distance, so the
## flakes stay visible at every zoom.
func _build_snow(amount: int) -> void:
	if _snow_root:
		_snow_root.queue_free()
		_snow_root = null
		_snow = null
	if amount <= 0:
		return
	_snow_root = Node3D.new()
	_snow_root.name = "Snowfall"
	add_child(_snow_root)
	_snow = GPUParticles3D.new()
	_snow.amount = int(amount * preset.snowfall)
	_snow.lifetime = 12.0
	_snow.preprocess = 12.0
	_snow.local_coords = true
	_snow.position = Vector3(0, 32, 0)
	_snow.visibility_aabb = AABB(Vector3(-70, -60, -70), Vector3(140, 100, 140))
	_snow.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	var pm := ParticleProcessMaterial.new()
	pm.emission_shape = ParticleProcessMaterial.EMISSION_SHAPE_BOX
	pm.emission_box_extents = Vector3(60, 2, 60)
	pm.direction = Vector3(0, -1, 0)
	pm.spread = 15.0
	pm.initial_velocity_min = 2.0
	pm.initial_velocity_max = 3.0
	pm.gravity = Vector3(preset.wind_direction.x, -0.6, preset.wind_direction.y) * 0.8
	pm.turbulence_enabled = true
	pm.turbulence_noise_strength = 1.5
	pm.turbulence_noise_scale = 6.0
	pm.scale_min = 0.6
	pm.scale_max = 1.4
	_snow.process_material = pm
	var quad := QuadMesh.new()
	quad.size = Vector2(0.09, 0.09)
	var mat := StandardMaterial3D.new()
	mat.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	mat.billboard_mode = BaseMaterial3D.BILLBOARD_PARTICLES
	mat.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	mat.albedo_color = Color(1, 1, 1, 0.85)
	quad.material = mat
	_snow.draw_pass_1 = quad
	_snow_root.add_child(_snow)


## Purely visual light drizzle streaks for a look preset (`BiomePreset.rainfall`,
## prompt 223): finer and softer than simulation heavy rain (`weather_look.gd`),
## skipped when `weather == "rain"` already draws rainfall or on `low` quality.
func _build_drizzle(amount: int) -> void:
	if _drizzle_root:
		_drizzle_root.queue_free()
		_drizzle_root = null
		_drizzle = null
	var count := int(float(amount) * preset.rainfall * 1.1)
	if count <= 0:
		return
	_drizzle_root = Node3D.new()
	_drizzle_root.name = "Drizzle"
	add_child(_drizzle_root)
	_drizzle = GPUParticles3D.new()
	_drizzle.amount = count
	_drizzle.lifetime = 2.0
	_drizzle.preprocess = 2.0
	_drizzle.local_coords = true
	_drizzle.position = Vector3(0, 32, 0)
	_drizzle.visibility_aabb = AABB(Vector3(-70, -60, -70), Vector3(140, 100, 140))
	_drizzle.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	var pm := ParticleProcessMaterial.new()
	pm.emission_shape = ParticleProcessMaterial.EMISSION_SHAPE_BOX
	pm.emission_box_extents = Vector3(62, 3, 62)
	var wd := preset.wind_direction.normalized()
	pm.direction = Vector3(wd.x * 0.14, -1.0, wd.y * 0.14).normalized()
	pm.spread = 2.0
	pm.initial_velocity_min = 15.0
	pm.initial_velocity_max = 19.0
	pm.gravity = Vector3(0, -3.0, 0)
	pm.scale_min = 0.75
	pm.scale_max = 1.15
	_drizzle.process_material = pm
	var quad := QuadMesh.new()
	quad.size = Vector2(0.012, 0.72)
	var mat := StandardMaterial3D.new()
	mat.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	mat.billboard_mode = BaseMaterial3D.BILLBOARD_FIXED_Y
	mat.billboard_keep_scale = true
	mat.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	mat.albedo_color = Color(0.76, 0.80, 0.86, 0.14)
	mat.distance_fade_mode = BaseMaterial3D.DISTANCE_FADE_PIXEL_ALPHA
	mat.distance_fade_min_distance = 3.0
	mat.distance_fade_max_distance = 12.0
	quad.material = mat
	_drizzle.draw_pass_1 = quad
	_drizzle_root.add_child(_drizzle)
