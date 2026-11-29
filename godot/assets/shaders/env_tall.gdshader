// Opaque environment material of tall masonry towers (prompt 137: clock
// tower, chimney): env.gdshader with the camera fade of the iron tower and the
// clip of a falling tower (env_tall.gdshaderinc). world/tall_tower.gd puts
// it on the towers' surfaces in place of env.gdshader.
//
// Opaque environment material: buildings, props, rocks, trunks, fortifications.
//
// One ShaderMaterial per slot (godot/assets/materials/env/*.tres, assigned on
// import by assets/import/unit_post_import.gd for models with env_kit_version).
// Each slot has up to four material kinds (vertex color A, see
// tools/blender/kit/env.py SLOT_KINDS); all patterns are procedural, there are
// no texture files. Biome look via instance uniforms (EnvLook.apply()).
shader_type spatial;
render_mode blend_mix, depth_draw_opaque, cull_back, diffuse_burley, specular_schlick_ggx;

#define ENV_TALL
#include "res://assets/shaders/env_body.gdshaderinc"
