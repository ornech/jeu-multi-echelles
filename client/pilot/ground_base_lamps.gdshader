shader_type spatial;
// The lamps of a base: a halo that faces the eye, never smaller than a pixel or so.
render_mode unshaded, blend_add, depth_draw_never, cull_disabled, shadows_disabled;

#include "res://pilot/ground_base_light.gdshaderinc"

varying vec2 across;
varying float strength;

void vertex() {
	vec4 centre = VIEW_MATRIX * vec4(MODEL_MATRIX[3].xyz, 1.0);
	float wide = length(MODEL_MATRIX[0].xyz);
	float least = -centre.z * 2.6 / (PROJECTION_MATRIX[0][0] * VIEWPORT_SIZE.x);
	float shown = max(wide, least);
	strength = mix(1.0, 0.35, daylight()) * clamp(wide / least, 0.12, 1.0);
	across = VERTEX.xy;
	POSITION = PROJECTION_MATRIX * (centre + vec4(VERTEX.xy * shown, 0.0, 0.0));
}

void fragment() {
	float away = length(across);
	float halo = pow(max(1.0 - away, 0.0), 2.0) + smoothstep(0.35, 0.15, away);
	ALBEDO = COLOR.rgb * halo * strength;
}
