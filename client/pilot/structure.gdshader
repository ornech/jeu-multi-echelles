shader_type spatial;
// What is built in space, in the light of the Sun and in the shade of its own parts.
render_mode diffuse_burley, specular_schlick_ggx;

#include "res://pilot/structure_light.gdshaderinc"

// How much of its hue a paint keeps, bleached and sooted by its years in space.
const float KEPT = 0.4;

void vertex() {
	made = UV2;
	// What shines by itself keeps the whole of its colour.
	vec3 grey = dot(COLOR.rgb, vec3(0.3, 0.59, 0.11)) * vec3(0.95, 1.0, 1.05);
	painted = mix(grey, COLOR.rgb, made.y > 0.0 ? 1.0 : KEPT);
}

void fragment() {
	Surface here = surface_at(UV, normalize(NORMAL), normalize(TANGENT), normalize(BINORMAL));
	NORMAL = here.normal;
	ALBEDO = here.colour;
	METALLIC = here.metal * 0.35;
	ROUGHNESS = here.rough;
	SPECULAR = 0.55;
	AO = here.hollow;
	EMISSION = here.shine;
}
