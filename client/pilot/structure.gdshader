shader_type spatial;
// What is built in space, in the light of the Sun and in the shade of its own parts.
render_mode diffuse_burley, specular_schlick_ggx;

#include "res://pilot/structure_light.gdshaderinc"

void vertex() {
	made = UV2;
	painted = COLOR.rgb;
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
