// Map surround water (prompt 222): lightweight sea/river continuation beyond
// coastal and river map borders. Presentation only.
//
// No screen-texture refraction pass (zero extra screen copy): uses the biome's
// shallow/deep/shore colors and the same animated wind ripple normals as
// `water.gdshader` so ocean and river exits flow seamlessly out into the haze.
shader_type spatial;
render_mode blend_mix, depth_draw_always, cull_back, specular_schlick_ggx;

#include "res://assets/shaders/cloud_shadow.gdshaderinc"

global uniform float water_time;

uniform sampler2D normal_a : hint_normal, filter_linear_mipmap, repeat_enable;
uniform sampler2D normal_b : hint_normal, filter_linear_mipmap, repeat_enable;

uniform vec4 shallow_color : source_color = vec4(0.08, 0.30, 0.50, 1.0);
uniform vec4 deep_color : source_color = vec4(0.03, 0.14, 0.34, 1.0);
uniform vec4 shore_color : source_color = vec4(0.42, 0.66, 0.78, 1.0);
uniform float shore_depth = 1.2;
uniform float normal_tile = 7.0;
uniform float ripple_tile = 31.0;
uniform float normal_strength = 0.50;
uniform float surround_desat = 0.16;
uniform float surround_dim = 0.92;
// Industrial canal/harbor chop & sky reflection matching water.gdshader (0 = off).
uniform float quay_rim = 0.0;

varying vec3 v_world;
// x = outward distance from map border (m), y = water depth over surround bed (m)
varying vec2 v_dist_depth;

vec3 unpack(vec4 n) {
	return vec3(n.xy * 2.0 - 1.0, 0.0);
}

void vertex() {
	v_world = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	v_dist_depth = UV;
}

void fragment() {
	CLOUD_FRAGMENT(0.35)
	vec2 p = v_world.xz;
	float d = v_dist_depth.x;
	float depth = max(v_dist_depth.y, 0.0);

	// Two gentle wind-driven ripple layers (world-space coordinates only).
	vec3 n0 = unpack(texture(normal_a, p / normal_tile + water_time * vec2(0.018, 0.011)));
	vec3 n1 = unpack(texture(normal_b, p / ripple_tile - water_time * vec2(0.011, 0.007)));
	vec3 n = (n0 * 0.55 + n1 * 0.55) * normal_strength;
	float cam_dist = length(v_world - CAMERA_POSITION_WORLD);
	if (quay_rim > 0.001) {
		// Match factory_city's choppy canal wavelets seamlessly across the map border.
		vec2 p_rot1 = vec2(p.x * 0.80 - p.y * 0.60, p.x * 0.60 + p.y * 0.80);
		vec2 p_rot2 = vec2(p.x * 0.87 + p.y * 0.49, -p.x * 0.49 + p.y * 0.87);
		vec3 chop1 = unpack(textureLod(normal_a, p / 6.2 + water_time * vec2(0.032, -0.022), 0.3));
		vec3 chop2 = unpack(textureLod(normal_b, p_rot1 / 3.1 - water_time * vec2(0.054, 0.041), 0.6));
		vec3 chop3 = unpack(textureLod(normal_a, p_rot2 / 1.55 + water_time * vec2(-0.048, 0.068), 0.8));
		float far_calm = mix(1.0, 0.42, smoothstep(140.0, 750.0, d));
		vec3 n_chop = (n * 0.45 + (chop1 * 0.95 + chop2 * 1.05 + chop3 * 0.85) * far_calm) * normal_strength * 2.40;
		n = mix(n, n_chop, quay_rim);
	} else {
		// Calm ripples gently in the far distance against aliasing.
		n.xy *= mix(1.0, 0.35, smoothstep(120.0, 700.0, cam_dist));
	}
	vec3 world_n = normalize(vec3(n.x, 1.0, n.y));
	NORMAL = normalize((VIEW_MATRIX * vec4(world_n, 0.0)).xyz);

	float deep = 1.0 - exp(-depth / 1.2);
	vec3 water = mix(shallow_color.rgb, deep_color.rgb, deep);
	float shore = pow(1.0 - smoothstep(0.0, shore_depth, depth), 1.5) * 0.75;
	vec3 col = mix(water, shore_color.rgb, shore * (1.0 - 0.85 * quay_rim));
	vec3 refl_emission = vec3(0.0);
	if (quay_rim > 0.001) {
		float wave_slope = world_n.x * 1.15 + world_n.z * 0.92;
		float wave_mod = clamp(0.80 + wave_slope * 1.55, 0.50, 1.62);
		float glint = pow(max(world_n.x * 0.62 + world_n.z * 0.78, 0.0), 2.8);
		col = mix(col, col * wave_mod + vec3(0.030, 0.072, 0.084) * max(wave_mod - 1.0, 0.0)
			+ vec3(0.15, 0.23, 0.27) * glint, quay_rim);
		vec3 w_view = normalize(v_world - CAMERA_POSITION_WORLD);
		vec3 smooth_n = normalize(vec3(world_n.x * 0.26, 1.0, world_n.z * 0.26));
		vec3 w_refl = normalize(reflect(w_view, smooth_n));
		w_refl.y = max(w_refl.y, 0.06);
		vec3 sky_refl = mix(vec3(0.20, 0.39, 0.52), vec3(0.60, 0.71, 0.78), smoothstep(0.06, 0.52, 1.0 - w_refl.y));
		sky_refl *= clamp(0.74 + wave_slope * 1.15, 0.48, 1.48);
		float ndotv = max(dot(NORMAL, normalize(-VERTEX)), 0.0);
		float fresnel = clamp(0.20 + 0.70 * pow(1.0 - ndotv, 2.4), 0.20, 0.85);
		float refl_strength = fresnel * 0.48 * quay_rim;
		col *= (1.0 - refl_strength * 0.58);
		refl_emission = sky_refl * refl_strength + vec3(0.10, 0.16, 0.19) * glint * quay_rim;
	}

	// Slight calm desaturation beyond the border without a bright seam line.
	float out_fade = smoothstep(18.0, 96.0, d);
	float luma = dot(col, vec3(0.2126, 0.7152, 0.0722));
	col = mix(col, vec3(luma), surround_desat * out_fade);
	col *= mix(1.0, surround_dim, out_fade);

	ALBEDO = col;
	EMISSION = refl_emission;
	ROUGHNESS = mix(0.09, 0.14, quay_rim);
	METALLIC = 0.0;
	SPECULAR = mix(0.35, 0.95, quay_rim);
	ALPHA = 1.0;
}
