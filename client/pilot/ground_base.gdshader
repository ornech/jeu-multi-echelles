shader_type spatial;
// The parts of a base on the ground (ground_base.gd), of the same surfaces as the stations, in the
// light of the Sun, of the sky and of the ground, under the haze of the air.
render_mode unshaded;

#include "res://pilot/structure_light.gdshaderinc"
#include "res://pilot/ground_base_light.gdshaderinc"

varying float height;

void vertex() {
	made = UV2;
	painted = COLOR.rgb;
	height = dot((MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz - NODE_POSITION_WORLD, up) / unit;
}

void fragment() {
	Surface here = surface_at(UV, normalize(NORMAL), normalize(TANGENT), normalize(BINORMAL));
	mat3 to_scene = mat3(INV_VIEW_MATRIX);
	vec3 out_of = to_scene * here.normal;
	vec3 flat_out = to_scene * normalize(NORMAL);
	float rises = dot(out_of, up);
	// Near the ground and in the hollows, less of the sky.
	float open = (0.5 + 0.5 * rises) * here.hollow * mix(0.55, 1.0, smoothstep(0.0, 9.0, height));
	float sun = max(dot(out_of, sunward), 0.0) * smoothstep(-0.02, 0.1, dot(flat_out, sunward));
	vec3 light = lighted(sun, open);
	// Without air, the bare ground alone lights what is turned away from the Sun.
	light += sunlight() * max(dot(sunward, up), 0.0) * (0.5 - 0.5 * rises) * mix(0.62, 0.13, air);
	vec3 half_way = normalize(sunward + to_scene * VIEW);
	float tight = mix(90.0, 6.0, here.rough);
	float sheen = pow(max(dot(out_of, half_way), 0.0), tight) * mix(0.5, 0.05, here.rough) * step(0.001, sun);
	// At night, floodlights at the foot of the walls.
	light += vec3(1.0, 0.76, 0.48) * (1.0 - daylight()) * here.hollow * (1.0 - 0.75 * max(rises, 0.0))
			* (0.75 * exp(-height / 14.0) + 0.08);
	// By day the lamps are drowned.
	vec3 shine = here.shine * mix(1.0, 0.55, daylight());
	ALBEDO = hazed(here.colour * light * mix(1.7, 1.25, air) + sheen * sunlight() + shine, length(VERTEX) / unit);
}
