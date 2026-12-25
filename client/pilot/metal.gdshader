shader_type canvas_item;
// The metal of the cockpit, worn by use (specs/noyau/vue-pilote.md, 3.5): what is drawn gives the
// colour, the shader its grain, its stains, its scratches and the paint gone in places. What is drawn
// slightly transparent is paint or a bare edge: it goes in flakes.

// A drawing unit, in pixels, and what tells a plate from another.
uniform float zoom = 1.0;
uniform float seed = 0.0;

varying vec2 at;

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

// Scratches along `way`: long, thin, scarce.
float scratches(vec2 place, vec2 way) {
	vec2 turned = vec2(dot(place, way), dot(place, vec2(-way.y, way.x)));
	float lane = floor(turned.y / 1.4);
	float along = turned.x / (50.0 + 160.0 * chance(vec2(lane, 3.0))) + chance(vec2(lane, 7.0)) * 40.0;
	float there = step(0.982, chance(vec2(lane, floor(along))));
	return there * smoothstep(0.0, 0.25, fract(along)) * smoothstep(0.75, 0.4, fract(along));
}

void vertex() {
	at = VERTEX / zoom + seed;
}

void fragment() {
	float stains = noise(at / 130.0) * 0.6 + noise(at / 37.0) * 0.4;
	float grain = chance(floor(at * 1.3));
	float brushed = noise(vec2(at.x / 26.0, at.y * 1.1));
	vec3 metal = COLOR.rgb * (0.74 + 0.38 * stains + 0.07 * grain + 0.09 * brushed);
	float flakes = noise(at / 9.0) * 0.55 + noise(at / 2.6) * 0.45;
	float solid = step(0.985, COLOR.a);
	// Bare metal where the paint is gone, and scratches of both ways of the hand.
	float gone = smoothstep(0.80, 0.84, flakes * (0.72 + 0.42 * stains));
	metal = mix(metal, COLOR.rgb * 1.5 + 0.045, gone * 0.55 * solid);
	float scratched = max(scratches(at, normalize(vec2(1.0, 0.22))), scratches(at + 300.0,
			normalize(vec2(1.0, -0.55))));
	metal += (COLOR.rgb * 0.5 + 0.02) * scratched * solid;
	COLOR.rgb = metal;
	COLOR.a *= mix(smoothstep(0.22, 0.36, flakes), 1.0, solid);
}
