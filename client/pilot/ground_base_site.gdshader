shader_type spatial;
// The ground a base is built on (ground_base.gd): the apron and its slabs, the pads and their marks,
// the yards and the streets, over the land around.
render_mode unshaded, blend_mix, depth_draw_never, shadows_disabled;

#include "res://pilot/ground_base_light.gdshaderinc"

// The surfaces of the structures (structure.gd): the slabs of the apron are the layer SLABS.
uniform sampler2DArray tone : source_color, repeat_enable, filter_linear_mipmap;
uniform sampler2DArray shape : repeat_enable, filter_linear_mipmap;
const float SLABS = 5.0;
const float SLABS_M = 32.0;

uniform vec4 apron : source_color = vec4(0.4, 0.4, 0.39, 1.0);
uniform int docks = 1;
uniform float pads_m = 130.0;
// The streets of the dwellings: half their width, where they start and where they end.
uniform vec3 streets = vec3(0.0);

varying vec2 at;

float chance(vec2 cell) {
	vec3 p = fract(cell.xyx * vec3(0.1031, 0.1030, 0.0973));
	p += dot(p, p.yzx + 33.33);
	return fract((p.x + p.y) * p.z);
}

float noise(vec2 place) {
	vec2 cell = floor(place);
	vec2 in_cell = smoothstep(0.0, 1.0, place - cell);
	return mix(mix(chance(cell), chance(cell + vec2(1, 0)), in_cell.x),
			mix(chance(cell + vec2(0, 1)), chance(cell + vec2(1, 1)), in_cell.x), in_cell.y);
}

// How far `place` is out of the rectangle from `low` to `high`, in metres.
float past(vec2 place, vec2 low, vec2 high) {
	vec2 out_of = max(low - place, place - high);
	return length(max(out_of, 0.0)) + min(max(out_of.x, out_of.y), 0.0);
}

// A line `wide` metres wide at `away` metres from its middle, `pixel` metres to a pixel.
float line(float away, float wide, float pixel) {
	return smoothstep(wide * 0.5 + pixel, wide * 0.5 - pixel * 0.5, abs(away)) * min(wide / pixel, 1.0);
}

void vertex() {
	at = VERTEX.xz + vec2(0.0, 700.0);
}

void fragment() {
	float pixel = max(sqrt(length(dFdx(at)) * length(dFdy(at))), 0.01);
	float rough = noise(at / 9.0) * 0.5 + noise(at / 41.0) * 0.9 + noise(at / 2.3) * 0.2;
	float last = -pads_m * float(docks - 1);

	// What is paved: the pads, the front of the hall, the yards, the hangars.
	float paved = past(at, vec2(-80.0, last - 62.0), vec2(80.0, 146.0));
	paved = min(paved, past(at, vec2(-150.0 - 100.0, 40.0), vec2(250.0, 98.0)));
	paved = min(paved, past(at, vec2(-160.0, last - 235.0), vec2(200.0, last - 60.0)));
	paved = min(paved, past(at, vec2(-300.0, 90.0), vec2(-80.0, 200.0)));
	float slab = smoothstep(4.0 + pixel, -pixel, paved);

	// The roads: to the dwellings, around, and the streets between the blocks.
	float road = max(abs(at.x) - 5.0, max(120.0 - at.y, at.y - streets.z));
	vec2 middle = vec2(0.0, (last - 330.0 + streets.z + 60.0) * 0.5);
	vec2 half_way = vec2(max(streets.x + 40.0, 330.0), (streets.z + 60.0 - last + 330.0) * 0.5);
	road = min(road, abs(past(at, middle - half_way, middle + half_way)) - 4.5);
	float in_town = past(at, vec2(-streets.x, streets.y - 8.0), vec2(streets.x, streets.z));
	float row = abs(fract((at.y - streets.y + 31.0) / 62.0) - 0.5) * 62.0;
	float lane = abs(fract(at.x / 148.0) - 0.5) * 148.0;
	road = min(road, max(min(row, lane) - 3.6, in_town));
	float tarred = smoothstep(0.7 + pixel, -pixel, road) * (1.0 - slab);

	// The land cleared around, worn out at its edge.
	float cleared = smoothstep(150.0, -40.0, past(at, middle - half_way, middle + half_way)
			+ (rough - 0.8) * 190.0);

	vec3 colour = mix(apron.rgb * vec3(1.08, 1.03, 0.97) * (0.62 + 0.36 * rough), apron.rgb * 0.45
			* (0.8 + 0.4 * rough), tarred);
	vec2 joint = abs(fract(at / 9.0) - 0.5) * 9.0;
	vec3 concrete = apron.rgb * (0.78 + 0.26 * rough) * (0.92 + 0.16 * chance(floor(at / 9.0)));
	vec3 found = vec3(at / SLABS_M, SLABS);
	vec4 laid = texture(tone, found);
	vec3 relief = texture(shape, found).xyz;
	concrete *= (0.45 + 1.1 * laid.r) * mix(0.6, 1.0, relief.z);
	concrete *= 1.0 - 0.35 * max(line(4.5 - joint.x, 0.12, pixel), line(4.5 - joint.y, 0.12, pixel));
	colour = mix(colour, concrete, slab);
	float opaque = max(max(cleared * 0.82, tarred), slab);

	// The pads: burnt by the drives, a ring, a cross of guides and hatched corners.
	float along = clamp(floor(-at.y / pads_m + 0.5), 0.0, float(docks - 1));
	vec2 pad = vec2(at.x, at.y + along * pads_m);
	float away = length(pad);
	float ray = atan(pad.y, pad.x);
	colour = mix(colour, apron.rgb * 0.62, smoothstep(43.0 + pixel, 43.0 - pixel, away));
	colour *= 1.0 - 0.72 * smoothstep(34.0, 3.0, away) * (0.55 + 0.5 * noise(vec2(ray * 9.0, away * 0.12)));
	vec3 white = vec3(0.62, 0.62, 0.58) * (0.7 + 0.35 * rough);
	vec3 yellow = vec3(0.72, 0.42, 0.05) * (0.7 + 0.35 * rough);
	colour = mix(colour, white, line(away - 40.0, 1.6, pixel) * 0.9);
	colour = mix(colour, yellow, line(away - 28.0, 0.9, pixel) * step(0.35, fract(ray * 24.0 / TAU)) * 0.9);
	float guide = max(line(pad.x, 0.8, pixel) * smoothstep(9.0, 10.0, abs(pad.y)),
			line(pad.y, 0.8, pixel) * smoothstep(9.0, 10.0, abs(pad.x)));
	colour = mix(colour, white, guide * smoothstep(41.0, 40.0, away) * 0.85);
	// The way a vessel comes, painted along the apron, and the lanes of the yards.
	float yard = past(at, vec2(-250.0, 44.0), vec2(250.0, 94.0));
	colour = mix(colour, yellow, line(yard, 0.7, pixel) * slab * 0.8);
	float hatch = step(0.5, fract((at.x + at.y) / 5.0));
	colour = mix(colour, yellow, hatch * line(at.y - 41.0, 2.4, pixel) * slab * 0.7 * smoothstep(3.0, 0.5, pixel));

	// The pools of light under the lamps, at night.
	float night = 1.0 - daylight();
	vec2 slope = (relief.xy * 2.0 - 1.0) * slab;
	vec3 rises = normalize(up + mat3(MODEL_MATRIX) * vec3(slope.x, 0.0, -slope.y) / unit);
	vec3 lit = lighted(max(dot(sunward, rises), 0.0), 1.0) * mix(1.35, 1.0, air);
	lit += vec3(1.0, 0.8, 0.52) * night * (0.5 * exp(-away * away / 2600.0) + 0.42 * slab + 0.10 * cleared
			+ 0.36 * smoothstep(12.0, -60.0, in_town) + 0.3 * tarred);
	float metres_away = length(VERTEX) / unit;
	ALBEDO = hazed(colour * lit, metres_away);
	ALPHA = opaque;
}
