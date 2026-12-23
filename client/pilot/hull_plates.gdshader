shader_type spatial;
render_mode cull_disabled;
// Painted plates: staggered panels with their seams and rivets, uneven tones and streaks of wear.
// The seams fade out when they get thinner than a pixel.

uniform vec3 tint : source_color = vec3(1.0);

varying vec3 at;
varying vec3 facing;

float hash(vec2 cell) {
	return fract(sin(dot(cell, vec2(127.1, 311.7))) * 43758.5453);
}

float noise(vec2 where) {
	vec2 cell = floor(where);
	vec2 share = smoothstep(0.0, 1.0, fract(where));
	return mix(mix(hash(cell), hash(cell + vec2(1.0, 0.0)), share.x),
			mix(hash(cell + vec2(0.0, 1.0)), hash(cell + vec2(1.0, 1.0)), share.x), share.y);
}

// How much of a line `width` wide, `away` from here, covers a pixel `pixel` wide.
float line(float away, float width, float pixel) {
	return (1.0 - smoothstep(width, width + pixel, away)) * clamp(width * 2.0 / pixel, 0.0, 1.0);
}

void vertex() {
	at = VERTEX;
	facing = abs(NORMAL);
}

void fragment() {
	vec2 where = facing.y > max(facing.x, facing.z) ? at.zx : (facing.x > facing.z ? at.zy : at.xy);
	float pixel = max(length(fwidth(where)), 0.0005);
	float row = floor(where.y / 0.8);
	vec2 panel = vec2(1.5, 0.8);
	vec2 local = vec2(where.x + hash(vec2(row, 3.0)) * 1.5, where.y);
	vec2 cell = floor(local / panel);
	// Some panels are cut in two.
	if (hash(cell + 17.0) > 0.6) {
		panel.x = 0.75;
		cell = floor(local / panel) + 91.0;
	}
	vec2 inside = mod(local, panel);
	vec2 edge = min(inside, panel - inside);
	float seam = line(min(edge.x, edge.y), 0.009, pixel);
	vec2 along = abs(mod(inside, 0.1) - 0.05);
	float rivets = max(line(length(vec2(edge.y - 0.05, along.x)), 0.009, pixel),
			line(length(vec2(edge.x - 0.05, along.y)), 0.009, pixel)) * 0.45;
	float wear = noise(vec2(where.x * 0.7, where.y * 5.0)) * 0.6 + noise(where * 9.0) * 0.4;
	float tone = mix(0.86, 1.06, hash(cell)) * mix(0.80, 1.06, wear);
	ALBEDO = COLOR.rgb * tint * tone * (1.0 - 0.72 * seam) * (1.0 - rivets);
	ROUGHNESS = mix(0.48, 0.8, wear);
	METALLIC = 0.25;
	SPECULAR = 0.4;
}
