// The surfaces of vessels, stations and bases (structure.gd): the tone of their paint, their bare
// metal, their windows and their relief, drawn by tools/build_structure_textures.py.

uniform sampler2DArray tone : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2DArray shape : repeat_enable, filter_linear_mipmap_anisotropic;
// The light of the windows.
uniform vec3 lamps : source_color = vec3(1.0, 0.79, 0.52);

varying flat vec2 made;
varying vec3 painted;

struct Surface {
	vec3 colour;
	vec3 normal;
	float metal;
	float rough;
	float hollow;
	vec3 shine;
};

Surface surface_at(vec2 place, vec3 normal, vec3 along, vec3 up) {
	Surface found;
	vec4 seen = texture(tone, vec3(place, made.x));
	vec3 relief = texture(shape, vec3(place, made.x)).xyz;
	vec2 slope = (relief.xy * 2.0 - 1.0) * 1.25;
	found.normal = normalize(normal + along * slope.x + up * slope.y);
	found.hollow = relief.z;
	found.metal = seen.g;
	found.rough = clamp(seen.a, 0.12, 1.0);
	found.colour = mix(painted, vec3(0.55, 0.54, 0.52), seen.g * 0.75) * seen.r * mix(0.45, 1.0, relief.z);
	found.shine = lamps * seen.b * 1.6 + painted * made.y;
	return found;
}
