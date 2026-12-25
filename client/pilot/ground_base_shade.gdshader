shader_type spatial;
// The shadows of the parts of a base: each flattened on the ground along the light of the Sun. A spot
// already in the shade is not darkened twice.
render_mode unshaded, cull_disabled, blend_mix, depth_draw_never, shadows_disabled;
stencil_mode read, write, compare_not_equal, 1;

#include "res://pilot/ground_base_light.gdshaderinc"

void vertex() {
	vec3 place = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	vec3 ground = NODE_POSITION_WORLD;
	float above = dot(place - ground, up);
	float lowest = max(dot(sunward, up), 0.06);
	place -= sunward * above / lowest;
	place += up * unit * 0.35;
	POSITION = PROJECTION_MATRIX * VIEW_MATRIX * vec4(place, 1.0);
	VERTEX = (inverse(MODEL_MATRIX) * vec4(place, 1.0)).xyz;
}

void fragment() {
	ALBEDO = vec3(0.0);
	ALPHA = mix(0.88, 0.58, air) * smoothstep(0.0, 0.1, dot(sunward, up))
			* exp(-length(VERTEX) / unit / HAZE_M * air);
}
