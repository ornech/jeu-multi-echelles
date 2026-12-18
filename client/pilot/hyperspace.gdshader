shader_type canvas_item;
// The jump seen from the cockpit. A drawing, no value of the world.
// `warp` 0..1 bends the real sky behind the glass and draws its stars into streaks: it gathers
// ahead, blue at the centre, red and dim at the edges. `veil` 0..1 covers it with the transit:
// dark, streaks of light flowing out from ahead, slow rings behind them. `glow` 0..1 is the soft
// light of the emergence. At 0, 0, 0 the sky is untouched, so the effect opens and closes
// without a cut.

uniform float warp = 0.0;
uniform float veil = 0.0;
uniform float glow = 0.0;
uniform float clock = 0.0;
// Width over height of the glass, and its size as a share of the screen.
uniform float aspect = 1.0;
uniform vec2 span = vec2(1.0);
uniform sampler2D screen : hint_screen_texture, filter_linear;

const int SMEAR = 8;

vec3 sky(vec2 uv, vec2 from_uv, vec2 to_uv) {
	if (to_uv.x < 0.0 || to_uv.x > 1.0 || to_uv.y < 0.0 || to_uv.y > 1.0) {
		return vec3(0.0);
	}
	return texture(screen, uv + (to_uv - from_uv) * span).rgb;
}

// The real sky at `p`, gathered by `gather` and drawn inward into a streak `stretch` long:
// each star leaves a fading trail towards the centre.
vec3 streaked(vec2 uv, vec2 from_uv, vec2 p, vec2 scale, float gather, float stretch) {
	vec3 light = vec3(0.0);
	for (int i = 0; i < SMEAR; i++) {
		float back = float(i) / float(SMEAR - 1);
		vec2 at = p * (1.0 + gather) * (1.0 - stretch * back);
		light = max(light, sky(uv, from_uv, 0.5 + at / scale) * (1.0 - 0.7 * back));
	}
	return light;
}

float hash(float n) {
	return fract(sin(n * 127.1) * 43758.5453);
}

// Streaks of light flowing out from ahead, in `lanes` sectors around the centre: each lane holds
// one, at its own pace, longer and brighter as it nears the edge. The sectors follow the shape of
// the glass (`half`: its half size), so the streaks reach its sides and corners as well as its top.
float flow(vec2 p, vec2 half, float lanes, float seed) {
	vec2 q = p / half;
	float radius = length(q);
	float turn = (atan(q.y, q.x) / TAU + 0.5) * lanes;
	float lane = floor(turn);
	float offset = hash(lane + seed);
	float pace = 0.12 + 0.18 * hash(lane * 1.7 + seed + 3.1);
	float middle = ((lane + 0.5 + (hash(lane * 2.3 + seed) - 0.5) * 0.6) / lanes - 0.5) * TAU;
	vec2 course = normalize(vec2(cos(middle), sin(middle)) * half);
	float side = course.x * p.y - course.y * p.x;
	float depth = fract(offset * 7.0 + clock * pace);
	float head = 0.05 / (1.0 + 0.05 / 1.5 - depth);
	float tail = head * (0.55 + 0.25 * offset);
	float along = smoothstep(tail, head, radius) * (1.0 - smoothstep(head, head * 1.02, radius));
	float width = 0.0012 + 0.004 * depth;
	return along * exp(-side * side / (width * width)) * depth * depth;
}


void fragment() {
	vec2 scale = vec2(aspect, 1.0);
	vec2 p = (UV - 0.5) * scale;
	float radius = length(p);
	float angle = atan(p.y, p.x);
	// The corners of the glass, and the radius as a share of it: the effect fills the whole glass.
	float reach = length(scale * 0.5);
	float reached = radius / reach;

	// The sky gathers ahead and its stars stretch: each point shows what lies further out, a
	// little more for blue.
	float pull = warp * 0.9 * reached;
	float stretch = warp * 0.45;
	vec3 bent;
	bent.r = streaked(SCREEN_UV, UV, p, scale, pull * 0.85, stretch).r;
	bent.g = streaked(SCREEN_UV, UV, p, scale, pull, stretch).g;
	bent.b = streaked(SCREEN_UV, UV, p, scale, pull * 1.15, stretch).b;
	vec3 shift = mix(vec3(0.75, 0.9, 1.25), vec3(1.15, 0.6, 0.45), smoothstep(0.0, 0.6, reached));
	bent *= mix(vec3(1.0), shift, warp);
	bent *= mix(1.0, 1.0 - 0.6 * smoothstep(0.5, 1.0, reached), warp);
	bent += vec3(0.5, 0.7, 1.0) * exp(-radius * 9.0) * warp * 0.35;

	// The transit: dark, streaks flowing outward, faint rings drifting behind them.
	float sway = 1.5 * sin(angle * 3.0 + clock * 0.25) + 0.8 * sin(angle * 5.0 - clock * 0.17);
	float wave = 0.5 + 0.5 * sin(radius * 36.0 - clock * 0.9 + sway);
	float ring = pow(wave, 14.0) * smoothstep(0.03, 0.15, radius) * (1.0 - smoothstep(0.5, 1.0, reached));
	vec3 hue = mix(vec3(0.95, 0.62, 0.3), vec3(0.25, 0.75, 0.72), 0.5 + 0.5 * sin(angle * 2.0 + clock * 0.12));
	vec3 transit = vec3(0.008, 0.012, 0.018) + hue * ring * 0.08;
	vec2 half = scale * 0.5;
	float streaks = flow(p, half, 140.0, 0.0) + 0.7 * flow(p, half, 230.0, 11.0)
			+ 0.5 * flow(p, half, 360.0, 23.0);
	streaks *= smoothstep(0.02, 0.14, radius);
	transit += mix(vec3(0.75, 0.85, 1.0), vec3(1.0, 0.85, 0.7), smoothstep(0.2, 0.7, reached)) * streaks * 1.3;
	transit += vec3(1.0, 0.85, 0.65) * exp(-radius * 22.0) * (0.25 + 0.05 * sin(clock * 0.7));

	vec3 light = mix(bent, transit, veil);
	light += vec3(0.8, 0.88, 1.0) * glow * exp(-radius * 2.5);
	COLOR = vec4(light, 1.0);
}
