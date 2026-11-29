// Iron lattice of the iron tower (prompt 135), slot `Lattice`.
//
// The bracing between the chords is not geometry: quads whose UV counts
// panels (one UV unit = one panel with its frame and its cross, tiling).
// The pattern is drawn here, procedurally, and cut out (alpha test with a
// screen dither, so lines thinner than a pixel keep their mean coverage
// instead of flickering). Kinds (vertex color A, tools/blender/kit/tower.py):
// 0 crossed panels, 1 the arcade frieze of the first platform, 2 fine mesh
// (railings, arch girders), 3 solid painted iron (chords, decks, cabins).
// Faces whose U is shifted by 10 000 are painted dark iron (prompt 137).
//
// Camera fade (prompt 135, docs/ARCHITECTURE.md "Iron tower"): when the tower
// stands between the camera and the ground it looks at, the part above a
// height under the camera dissolves softly (a low camera: under its line of
// sight to the ground, so the platforms do not hide it; a high one: just
// under itself), so a close view looks through the tower onto the square;
// a camera beside the tower or above it sees it whole. Shadow passes draw the whole tower (with wider lines).
shader_type spatial;
render_mode blend_mix, depth_draw_opaque, cull_disabled, diffuse_burley, specular_schlick_ggx;

#include "res://assets/shaders/cloud_shadow.gdshaderinc"
#include "res://assets/shaders/env_common.gdshaderinc"
#include "res://assets/shaders/relief.gdshaderinc"

// Paint of 1907 to 1954: yellow-brown (catalog source), linear.
uniform vec3 paint : source_color = vec3(0.56, 0.42, 0.26);
// Camera fade: horizontal distance (m) of the tower's axis from the line of
// sight at which the fade is full / ends.
uniform float fade_near_m = 90.0;
uniform float fade_far_m = 170.0;
// The tower is drawn up to the cut and gone `fade_band_m` above it; a high
// camera cuts so that it is gone this far below itself.
uniform float fade_below_m = 10.0;
uniform float fade_band_m = 30.0;
// A camera lower than fade_low_m cuts the tower so that it is gone
// fade_ray_m under its line of sight where that passes the tower (the
// lowest fade_keep_m always stay: feet and arches); above fade_high_m only
// just below itself.
uniform float fade_ray_m = 10.0;
uniform float fade_keep_m = 22.0;
uniform float fade_low_m = 120.0;
uniform float fade_high_m = 260.0;
// Around the camera itself everything this close dissolves (m).
uniform float fade_camera_m = 30.0;
// Presentation of the collapse (tall_tower.gd): everything below this
// height above the tower's foot is not drawn (-1: nothing), and the fade
// is off (1: the falling top).
instance uniform float tower_clip = -1.0;
instance uniform float tower_nofade = 0.0;

varying vec3 v_world;
varying float v_kind;
varying float v_near;
varying float v_cut;
varying float v_base;
varying float v_height;

void vertex() {
	v_world = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	// Height above the foot in the model (the falling top keeps its own).
	v_height = VERTEX.y;
	v_kind = floor((1.0 - COLOR.a) * 4.0 + 0.5);
	vec3 base = MODEL_MATRIX[3].xyz;
	v_base = base.y;
	vec3 cam = CAMERA_POSITION_WORLD;
	vec3 fwd = -normalize(INV_VIEW_MATRIX[2].xyz);
	// The ground point the camera looks at (the view axis on the plane of
	// the tower's foot), and the distance of the tower's axis from the
	// line between the camera and that point.
	float t = (cam.y - base.y) / max(-fwd.y, 0.05);
	vec2 a = cam.xz;
	vec2 ab = (cam + fwd * t).xz - a;
	float s_raw = dot(base.xz - a, ab) / max(dot(ab, ab), 1e-3);
	float s = clamp(s_raw, 0.0, 1.0);
	// Beyond the ground point the tower hides only what lies behind it:
	// the farther beyond, the less it fades.
	float beyond = max(s_raw - 1.0, 0.0) * length(ab);
	float d = max(length(base.xz - (a + ab * s)), beyond * 1.5);
	v_near = (1.0 - smoothstep(fade_near_m, fade_far_m, d)) * (1.0 - tower_nofade);
	// The cut: a low camera cuts where its line of sight passes the tower
	// (less a margin, at least the feet stay), so the platforms do not
	// hide the ground it looks at; a high one just below itself, so from
	// above the camera's height the tower stands whole.
	float above = cam.y - base.y;
	float by_camera = above - fade_below_m - fade_band_m;
	float by_ray = max(above * (1.0 - s) - fade_ray_m - fade_band_m, fade_keep_m);
	v_cut = min(by_camera, mix(by_ray, by_camera, smoothstep(fade_low_m, fade_high_m, above)));
}

// 4 x 4 ordered dither threshold in 0..1.
float dither(vec2 frag) {
	ivec2 p = ivec2(mod(frag, vec2(4.0)));
	int m[16] = {0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5};
	return (float(m[p.y * 4 + p.x]) + 0.5) / 16.0;
}

// Coverage of the lattice pattern of `kind` at panel coordinates `uv`;
// `wide` widens every line (shadow passes).
float lattice(vec2 uv, float kind, float wide) {
	vec2 f = fract(uv);
	float frame_u = min(f.x, 1.0 - f.x);
	float frame_v = min(f.y, 1.0 - f.y);
	if (kind < 0.5) {
		// frame, the main cross, a lighter cross of the half panels
		float d1 = abs(f.x - f.y) * 0.7071;
		float d2 = abs(f.x + f.y - 1.0) * 0.7071;
		vec2 h = fract(uv * 2.0);
		float d3 = min(abs(h.x - h.y), abs(h.x + h.y - 1.0)) * 0.3536;
		float c = max(aa_line(frame_u, 0.07 * wide), aa_line(frame_v, 0.05 * wide));
		c = max(c, max(aa_line(d1, 0.045 * wide), aa_line(d2, 0.045 * wide)));
		return max(c, aa_line(d3, 0.014 * wide) * 0.9);
	} else if (kind < 1.5) {
		// arcade frieze: bands at top and bottom, an arch in every panel,
		// pillars between
		float band = max(1.0 - smoothstep(0.1, 0.1 + fwidth(f.y), f.y),
			smoothstep(0.8 - fwidth(f.y), 0.8, f.y));
		vec2 q = (f - vec2(0.5, 0.42)) * vec2(1.0, 1.3);
		float ring = abs(length(q) - 0.36);
		float arch = aa_line(ring, 0.05 * wide) * step(0.42, f.y);
		float pillar = aa_line(frame_u, 0.09 * wide);
		float cross = aa_line(abs(f.x - f.y) * 0.7071, 0.02 * wide) * (1.0 - step(0.42, f.y));
		return max(max(band, arch), max(pillar, cross));
	} else if (kind < 2.5) {
		// fine mesh: a grid of four by three with a diagonal
		vec2 g = fract(uv * vec2(4.0, 3.0));
		float gu = min(g.x, 1.0 - g.x);
		float gv = min(g.y, 1.0 - g.y);
		float diag = abs(g.x - g.y) * 0.7071;
		float c = max(aa_line(gu, 0.09 * wide), aa_line(gv, 0.09 * wide));
		c = max(c, aa_line(diag, 0.06 * wide));
		return max(c, max(aa_line(frame_v, 0.06 * wide), aa_line(frame_u, 0.04 * wide)));
	}
	return 1.0;
}

void fragment() {
	CLOUD_FRAGMENT(0.35)
	float h = v_world.y - v_base;
	if (tower_clip >= 0.0 && v_height < tower_clip) {
		discard;
	}
	bool shadow_pass = PROJECTION_MATRIX[3][3] > 0.5;
	float lines = lattice(UV, v_kind, shadow_pass ? 1.8 : 1.0);
	// Prompt 137: dark fine mesh is glazing (station roofs): the panes
	// cover half (dithered, light passes through them in the shadow pass).
	bool glazed = UV.x > 5000.0 && v_kind > 1.5 && v_kind < 2.5;
	float cov = glazed && !shadow_pass ? max(lines, 0.55) : lines;
	if (!shadow_pass) {
		float fade = v_near * smoothstep(v_cut, v_cut + fade_band_m, h);
		fade = max(fade, 1.0 - smoothstep(fade_camera_m * 0.5, fade_camera_m, distance(v_world, CAMERA_POSITION_WORLD)));
		cov *= 1.0 - fade;
		if (cov < dither(FRAGCOORD.xy)) {
			discard;
		}
	} else if (cov < 0.5) {
		discard;
	}
	vec3 wn = normalize((INV_VIEW_MATRIX * vec4(NORMAL, 0.0)).xyz);
	if (!FRONT_FACING) {
		NORMAL = -NORMAL;
		wn = -wn;
	}
	vec4 vc = COLOR;
	float ao = vc.r;
	// weathered paint: large blotches and darker towards the foot
	float n = fbm3(v_world * 0.09);
	// Prompt 137: U shifted by 10 000 (kit/city_landmarks.py LATTICE_DARK)
	// marks dark-painted iron (railings, glazing bars, spokes).
	vec3 base_paint = UV.x > 5000.0 ? vec3(0.075, 0.075, 0.08) : paint;
	vec3 albedo = base_paint * (0.82 + 0.3 * n);
	if (glazed) {
		albedo = mix(vec3(0.46, 0.53, 0.57) * (0.9 + 0.2 * n), albedo, step(0.5, lines));
	}
	albedo *= mix(0.78, 1.0, smoothstep(0.0, 40.0, h));
	if (v_kind > 2.5) {
		albedo *= 0.9;
	}
	float rough = 0.72;
	float dust = env_dust * (0.35 + 0.65 * max(wn.y, 0.0));
	albedo = mix(albedo, vec3(0.70, 0.38, 0.15), clamp(dust, 0.0, 0.6));
	albedo = snow_cover(albedo, rough, wn, v_world, env_snow);
	// burn marks of a damaged tower (tall_tower.gd sets env_char): soot in
	// patches, not everywhere
	float soot = env_char * smoothstep(0.35, 0.7, fbm3(v_world * 0.05 + vec3(3.1, 0.0, 1.7)));
	albedo = charred(albedo, soot * 1.4);
	ALBEDO = albedo;
	// lattice members are open to the sky: the bake shades them too much
	AO = mix(1.0, ao * mix(0.45, 1.0, ao), v_kind > 2.5 ? 1.0 : 0.4);
	AO_LIGHT_AFFECT = 0.6;
	ROUGHNESS = rough;
	METALLIC = 0.0;
	SPECULAR = 0.35;
	cloud_specular = 0.35;
}
