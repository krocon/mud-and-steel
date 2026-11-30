// Sky of the world (prompt 246): the gradient of Godot's
// ProceduralSkyMaterial (the same terms, so the ambient light and the
// reflections stay what they were), and in the picture itself, not in the
// radiance map, a horizon band in the color of the far haze, a sun disk and
// clouds.
//
// The radiance map (AT_CUBEMAP_PASS) gets only the gradient and the sun's
// glow, exactly as the procedural sky drew them: the ambient light of every
// view stays as before. Its uniforms change only with biome, weather and
// time of day; what moves every frame (cloud drift, the camera) comes from
// global uniforms, which do not make Godot render the radiance map again.
//
// Clouds: the noise of the cloud shadows (`cloud_shadow.gdshaderinc`,
// `atmosphere.gd`) on a plane `cloud_height` meters up, in patches four
// times as large; they drift with the same clock, wind and speed as the
// shadows and stand in the pause. Cover, softness and colors per weather
// (`atmosphere.gd` `_sky_material`).
// Presentation only.
shader_type sky;
render_mode use_debanding;

global uniform sampler2D cloud_shadow_tex : filter_linear_mipmap, repeat_enable;
// Offsets of the two noise layers (in texture repeats), like
// `cloud_shadow_offset` for the sky's larger patches.
global uniform vec4 sky_cloud_offset;
// xyz: the camera's position (m), set by atmosphere.gd every frame.
global uniform vec3 sky_eye;

// The gradient of the procedural sky (sRGB colors as in the biome preset).
uniform vec4 sky_top_color : source_color = vec4(0.385, 0.454, 0.55, 1.0);
uniform vec4 sky_horizon_color : source_color = vec4(0.646, 0.656, 0.67, 1.0);
uniform float sky_curve : hint_range(0, 1) = 0.15;
uniform vec4 ground_bottom_color : source_color = vec4(0.2, 0.169, 0.133, 1.0);
uniform vec4 ground_horizon_color : source_color = vec4(0.646, 0.656, 0.67, 1.0);
uniform float ground_curve : hint_range(0, 1) = 0.02;
// Glow around the sun (radians) and its curve.
uniform float sun_angle_max = 0.1396;
uniform float sun_curve : hint_range(0, 1) = 0.15;

// Picture only: the color of the far haze at the horizon and below it,
// and how high the band reaches (sine of the elevation).
uniform vec4 horizon_haze : source_color = vec4(0.7, 0.76, 0.82, 1.0);
uniform float horizon_band = 0.06;
// Radius of the sun disk (radians) and its brightness on the light's.
uniform float sun_disk = 0.0045;
uniform float sun_disk_energy = 4.0;
// Clouds: texture repeats per meter, height (m), noise level above which
// there is cloud and half the soft range, share of the sky's light, lit
// and shaded color, how much they hide the sun.
uniform float cloud_repeat = 0.000625;
uniform float cloud_height = 1500.0;
uniform float cloud_bend = 0.15;
uniform float cloud_threshold = 0.6;
uniform float cloud_softness = 0.08;
uniform float cloud_opacity = 0.9;
uniform vec4 cloud_lit : source_color = vec4(0.95, 0.95, 0.95, 1.0);
uniform vec4 cloud_shade : source_color = vec4(0.62, 0.65, 0.7, 1.0);

vec3 gradient(vec3 dir, vec3 light_dir, vec3 light_color, bool light_on) {
	float v_angle = acos(clamp(dir.y, -1.0, 1.0));
	float c = 1.0 - v_angle / (PI * 0.5);
	vec3 sky = mix(sky_horizon_color.rgb, sky_top_color.rgb, clamp(1.0 - pow(1.0 - c, 1.0 / sky_curve), 0.0, 1.0));
	if (light_on) {
		float sun_angle = acos(clamp(dot(light_dir, dir), -1.0, 1.0));
		if (sun_angle < sun_angle_max) {
			float c2 = sun_angle / sun_angle_max;
			sky = mix(light_color, sky, clamp(1.0 - pow(1.0 - c2, 1.0 / sun_curve), 0.0, 1.0));
		}
	}
	c = (v_angle - PI * 0.5) / (PI * 0.5);
	vec3 ground = mix(ground_horizon_color.rgb, ground_bottom_color.rgb, clamp(1.0 - pow(1.0 - c, 1.0 / ground_curve), 0.0, 1.0));
	return mix(ground, sky, step(0.0, dir.y));
}

void sky() {
	vec3 light = LIGHT0_COLOR * LIGHT0_ENERGY;
	vec3 color = gradient(EYEDIR, LIGHT0_DIRECTION, light, LIGHT0_ENABLED);
	if (!AT_CUBEMAP_PASS) {
		float up = EYEDIR.y;
		// Sun disk (behind the clouds).
		if (LIGHT0_ENABLED && up > 0.0) {
			float angle = acos(clamp(dot(LIGHT0_DIRECTION, EYEDIR), -1.0, 1.0));
			color = mix(color, light * sun_disk_energy, 1.0 - smoothstep(sun_disk * 0.8, sun_disk, angle));
		}
		// Clouds on a plane above the map.
		if (up > 0.002 && cloud_opacity > 0.0) {
			// A plane bent down towards the horizon (`cloud_bend`): far
			// clouds stay round instead of thin streaks.
			float t = max(cloud_height - sky_eye.y, 100.0) / (up + cloud_bend);
			vec2 uv = (sky_eye.xz + EYEDIR.xz * t) * cloud_repeat;
			float a = texture(cloud_shadow_tex, uv + sky_cloud_offset.xy).r;
			float b = texture(cloud_shadow_tex, uv * 1.7 + vec2(0.37, 0.61) + sky_cloud_offset.zw).r;
			float n = a * 0.62 + b * 0.38;
			float cover = smoothstep(cloud_threshold - cloud_softness, cloud_threshold + cloud_softness, n);
			// Thick cores darker, the edges lit; towards the sun brighter.
			float core = smoothstep(cloud_threshold, cloud_threshold + 0.2, n);
			vec3 cloud = mix(cloud_lit.rgb, cloud_shade.rgb, core);
			if (LIGHT0_ENABLED) {
				float toward = max(dot(LIGHT0_DIRECTION, EYEDIR), 0.0);
				cloud += light * 0.12 * pow(toward, 6.0) * (1.0 - core);
			}
			// Thinner towards the horizon, where they would crowd.
			cover *= cloud_opacity * smoothstep(0.0, 0.05, up);
			color = mix(color, cloud, cover);
		}
		// The far land fades into this; so does the sky just above it.
		color = mix(horizon_haze.rgb, color, smoothstep(0.0, horizon_band, up));
	}
	COLOR = color;
}
