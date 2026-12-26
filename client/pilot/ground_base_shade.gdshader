shader_type spatial;
// The shadows of the parts of a base: each flattened on the ground along the light of the Sun. A spot
// already in the shade is not darkened twice. That of a bar goes before it is thinner than a pixel, where
// it would only flicker.
render_mode unshaded, cull_disabled, blend_mix, depth_draw_never, shadows_disabled;
stencil_mode read, write, compare_not_equal, 1;

#include "res://pilot/ground_base_light.gdshaderinc"

// The breadth of the widest bar told in the alpha of its colour (structure.gd), in metres; and how broad a
// bar is for its distance when its shadow is gone, and when it is whole.
const float BAR_M = 3.0;
const vec2 SEEN = vec2(0.0012, 0.0035);

varying float bar;

void vertex() {
	bar = COLOR.a;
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
	float metres_away = length(VERTEX) / unit;
	float seen = bar > 0.99 ? 1.0 : smoothstep(SEEN.x, SEEN.y, bar * BAR_M / metres_away);
	if (seen < 0.02) {
		discard;
	}
	ALBEDO = vec3(0.0);
	ALPHA = seen * mix(0.88, 0.58, air) * smoothstep(0.0, 0.1, dot(sunward, up))
			* exp(-metres_away / HAZE_M * air);
}
