shader_type canvas_item;
// The glass of an MFD, over its screen: the light of the windshield on its upper corner, the lines of
// the image, the dark of its edges and the marks left by the fingers. Faint: the figures come first.

uniform vec2 room = vec2(600.0);

float chance(vec2 cell) {
	vec3 p = fract(cell.xyx * vec3(0.1031, 0.1030, 0.0973));
	p += dot(p, p.yzx + 33.33);
	return fract((p.x + p.y) * p.z);
}

float noise(vec2 place) {
	vec2 cell = floor(place);
	vec2 part = smoothstep(0.0, 1.0, place - cell);
	return mix(mix(chance(cell), chance(cell + vec2(1.0, 0.0)), part.x),
			mix(chance(cell + vec2(0.0, 1.0)), chance(cell + vec2(1.0, 1.0)), part.x), part.y);
}

void fragment() {
	vec2 from_edge = min(UV, 1.0 - UV) * room;
	float edge = 1.0 - smoothstep(0.0, 26.0, min(from_edge.x, from_edge.y));
	float dark = 0.42 * edge * edge + 0.10 * step(0.5, fract(UV.y * room.y / 3.0));
	float slant = UV.x * 0.55 + UV.y;
	float glare = smoothstep(0.52, 0.0, slant) * 0.055 + smoothstep(0.02, 0.0, abs(slant - 0.62)) * 0.012;
	glare += 0.02 * smoothstep(0.62, 0.9, noise(UV * vec2(5.0, 7.0) + 3.0)) * noise(UV * room / 3.0);
	float cover = dark + glare;
	COLOR = vec4(vec3(0.72, 0.85, 0.9) * glare / max(cover, 0.001), cover);
}
