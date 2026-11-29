// Camera fade and clip of tall masonry towers (prompt 137), for
// env_tall.gdshader; the rule of the iron tower's lattice (prompt 135,
// env_lattice.gdshader, docs/ARCHITECTURE.md "Iron tower") with sizes for a
// slender tower of about 95 m: when the tower stands between the camera and
// the ground it looks at, the part above a height under the camera
// dissolves softly (dithered), so a close view looks past it onto the units
// behind; a camera beside or above it sees it whole. Shadow passes draw the
// whole tower.

// Horizontal distance (m) of the tower's axis from the line of sight at
// which the fade is full / ends.
uniform float fade_near_m = 18.0;
uniform float fade_far_m = 45.0;
// Gone this far above the cut; a high camera cuts this far below itself.
uniform float fade_below_m = 10.0;
uniform float fade_band_m = 14.0;
// A low camera (below fade_low_m) cuts fade_ray_m under its line of sight
// where it passes the tower; the lowest fade_keep_m always stay.
uniform float fade_ray_m = 6.0;
uniform float fade_keep_m = 12.0;
uniform float fade_low_m = 120.0;
uniform float fade_high_m = 260.0;
// Around the camera itself everything this close dissolves (m).
uniform float fade_camera_m = 25.0;
// The collapse (tall_tower.gd): below this height above the tower's foot
// nothing is drawn (-1: everything), and the fade is off (1: the falling top).
instance uniform float tower_clip = -1.0;
instance uniform float tower_nofade = 0.0;

varying float v_tall_near;
varying float v_tall_cut;
varying float v_tall_base;
varying float v_tall_height;

// Fills the varyings (assigned in vertex(): helper functions may not).
void tall_vertex(vec3 local, mat4 model, vec3 cam, mat4 inv_view, out float near, out float cut,
		out float base_y, out float height) {
	height = local.y;
	vec3 base = model[3].xyz;
	base_y = base.y;
	vec3 fwd = -normalize(inv_view[2].xyz);
	float t = (cam.y - base.y) / max(-fwd.y, 0.05);
	vec2 a = cam.xz;
	vec2 ab = (cam + fwd * t).xz - a;
	float s_raw = dot(base.xz - a, ab) / max(dot(ab, ab), 1e-3);
	float s = clamp(s_raw, 0.0, 1.0);
	float beyond = max(s_raw - 1.0, 0.0) * length(ab);
	float d = max(length(base.xz - (a + ab * s)), beyond * 1.5);
	near = (1.0 - smoothstep(fade_near_m, fade_far_m, d)) * (1.0 - tower_nofade);
	float above = cam.y - base.y;
	float by_camera = above - fade_below_m - fade_band_m;
	float by_ray = max(above * (1.0 - s) - fade_ray_m - fade_band_m, fade_keep_m);
	cut = min(by_camera, mix(by_ray, by_camera, smoothstep(fade_low_m, fade_high_m, above)));
}

float tall_dither(vec2 frag) {
	ivec2 p = ivec2(mod(frag, vec2(4.0)));
	int m[16] = {0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5};
	return (float(m[p.y * 4 + p.x]) + 0.5) / 16.0;
}

bool tall_discard(vec3 world, vec2 frag, bool shadow_pass, vec3 cam) {
	if (tower_clip >= 0.0 && v_tall_height < tower_clip) {
		return true;
	}
	if (shadow_pass) {
		return false;
	}
	float h = world.y - v_tall_base;
	float fade = v_tall_near * smoothstep(v_tall_cut, v_tall_cut + fade_band_m, h);
	fade = max(fade, (1.0 - smoothstep(fade_camera_m * 0.5, fade_camera_m, distance(world, cam))) * (1.0 - tower_nofade));
	return 1.0 - fade < tall_dither(frag);
}
