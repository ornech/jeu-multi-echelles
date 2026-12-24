shader_type canvas_item;
// The sky under the deck: a drawing, no value of the world. It has no edge: the stars are drawn from
// the place of each pixel. They run along `axis`, from the bow to the stern. `warp` 0..1 draws them
// into streaks, `veil` 0..1 covers them with the transit of a jump.

uniform vec2 axis = vec2(1.0, 0.0);
uniform vec2 pixels = vec2(1600.0, 900.0);
// How far the stars have run, in pixels.
uniform float run = 0.0;
uniform float warp = 0.0;
uniform float veil = 0.0;
uniform float glow = 0.0;
uniform float clock = 0.0;

float hash(vec2 p) {
	vec3 q = fract(vec3(p.xyx) * vec3(0.1031, 0.1030, 0.0973));
	q += dot(q, q.yzx + 33.33);
	return fract((q.x + q.y) * q.z);
}

// One layer of stars, one in `share` of the cells of `cell` pixels; `depth` is its share of the run.
vec3 stars(vec2 at, vec2 cell, float share, float depth, float size) {
	at.x -= run * depth;
	vec2 index = floor(at / cell);
	vec2 seed = index + cell * 3.7;
	if (hash(seed) > share) {
		return vec3(0.0);
	}
	float streak = warp * cell.x * 0.36;
	vec2 place = vec2(mix(0.5, 0.06 + 0.88 * hash(seed + 17.3), 1.0 - warp), 0.12 + 0.76 * hash(seed + 31.7));
	vec2 away = at - (index + place) * cell;
	away.x = max(abs(away.x) - streak, 0.0);
	float bright = hash(seed + 5.1);
	float radius = size * (0.6 + bright * bright * 1.3);
	float light = 1.0 - smoothstep(radius - 0.6, radius + 0.7, length(away));
	vec3 hue = mix(vec3(0.72, 0.82, 1.0), vec3(1.0, 0.9, 0.78), step(0.8, hash(seed + 9.9)));
	return hue * light * (0.2 + 0.7 * bright);
}

// Streaks of the transit, one to a lane, each at its own pace towards the stern.
float lanes(vec2 at, float width, float length_px, float seed) {
	float lane = floor(at.y / width);
	float offset = hash(vec2(lane, seed));
	float along = fract((at.x - clock * (500.0 + 900.0 * offset)) / length_px + offset * 7.0);
	float across = (fract(at.y / width) - 0.5) * width;
	float head = smoothstep(0.55, 0.97, along) * (1.0 - smoothstep(0.97, 1.0, along));
	return head * exp(-across * across / 1.6) * (0.25 + 0.75 * hash(vec2(lane, seed + 4.0)));
}

void fragment() {
	vec2 p = (UV - 0.5) * pixels;
	vec2 at = vec2(dot(p, axis), dot(p, vec2(-axis.y, axis.x)));
	vec3 night = vec3(0.012, 0.020, 0.039);
	vec3 sky = night
			+ stars(at, vec2(74.0, 74.0), 0.42, 0.45, 0.8)
			+ stars(at, vec2(131.0, 131.0), 0.45, 0.7, 1.05)
			+ stars(at, vec2(263.0, 263.0), 0.5, 1.0, 1.5);
	sky *= mix(vec3(1.0), vec3(0.8, 1.0, 1.35), warp);
	vec3 transit = vec3(0.008, 0.014, 0.024)
			+ vec3(0.55, 0.75, 1.0) * lanes(at, 23.0, 1300.0, 1.0)
			+ vec3(1.0, 0.82, 0.62) * lanes(at + 7.0, 41.0, 1900.0, 2.0) * 0.7
			+ vec3(0.4, 0.85, 0.85) * lanes(at + 3.0, 13.0, 900.0, 3.0) * 0.35;
	COLOR = vec4(mix(sky, transit, veil) + vec3(0.8, 0.88, 1.0) * glow * 0.35, 1.0);
}
