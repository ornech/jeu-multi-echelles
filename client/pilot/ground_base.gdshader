shader_type spatial;
// The parts of a base on the ground (ground_base.gd): walls and their windows, containers, tanks,
// solar panels and domes, in the light of the Sun and of the sky, under the haze of the air.
render_mode unshaded;

#include "res://pilot/ground_base_light.gdshaderinc"

varying vec3 metres;
varying vec3 face;
varying vec3 facing;
varying flat vec3 made;
varying flat vec3 size;
varying flat vec3 paint;

float chance(vec3 cell) {
	vec3 p = fract(cell * vec3(0.1031, 0.1030, 0.0973));
	p += dot(p, p.yzx + 33.33);
	return fract((p.x + p.y) * p.z);
}

void vertex() {
	size = vec3(length(MODEL_MATRIX[0].xyz), length(MODEL_MATRIX[1].xyz), length(MODEL_MATRIX[2].xyz)) / unit;
	metres = VERTEX * size;
	face = NORMAL;
	facing = normalize(mat3(MODEL_MATRIX) * (NORMAL / (size * size)));
	made = INSTANCE_CUSTOM.xyz;
	paint = COLOR.rgb;
}

void fragment() {
	vec3 colour = paint;
	float kind = made.x;
	float seed = made.y * 97.0;
	vec3 glow = vec3(0.0);
	vec3 away = abs(face);
	bool wall = away.y < 0.5;
	// Along the wall, then its height from the ground.
	vec2 on = vec2(away.x > away.z ? metres.z : metres.x, metres.y + size.y * 0.5);
	float pixel = max(length(fwidth(metres)), 0.0001);
	// The panels of the walls, their dirt, streaked down.
	float panel = chance(vec3(floor(on / vec2(6.0, 3.6)), seed));
	colour *= mix(0.86 + 0.24 * panel, 1.0, smoothstep(2.0, 12.0, pixel));
	if (wall && kind < 1.5) {
		float streak = chance(vec3(floor(on.x * 1.7), seed, 3.0));
		colour *= 1.0 - 0.3 * streak * smoothstep(0.0, 1.0, on.y / size.y) * smoothstep(1.2, 0.2, pixel);
		colour *= mix(0.72, 1.0, smoothstep(0.0, 2.5, on.y));
	}
	float dark = 1.0 - daylight();
	if (kind == 1.0 && wall) {
		vec2 cell = on / vec2(3.0, 3.6);
		vec2 in_cell = fract(cell);
		float pane = smoothstep(0.14, 0.18, in_cell.x) * smoothstep(0.86, 0.82, in_cell.x)
				* smoothstep(0.30, 0.36, in_cell.y) * smoothstep(0.80, 0.74, in_cell.y);
		pane = mix(pane, 0.32, smoothstep(0.6, 2.4, pixel));
		float lit = step(0.5, chance(vec3(floor(cell), seed)));
		lit = mix(lit, 0.5, smoothstep(1.5, 5.0, pixel));
		colour = mix(colour, vec3(0.02, 0.03, 0.045), pane);
		glow = vec3(1.0, 0.72, 0.4) * pane * lit * dark * 1.3;
	} else if (kind == 2.0) {
		float rib = wall ? 0.5 + 0.5 * sin(on.x * 21.0) : 0.5 + 0.5 * sin(metres.x * 21.0);
		colour *= mix(0.72 + 0.4 * rib, 0.92, smoothstep(0.08, 0.3, pixel));
		// Its frame, darker, and the rust that starts from it.
		vec3 edge = size * 0.5 - abs(metres);
		vec3 border = mix(edge, vec3(9.0), step(vec3(0.5), away));
		float rim = min(border.x, min(border.y, border.z));
		colour *= mix(0.45, 1.0, smoothstep(0.08, 0.16 + pixel, rim));
		colour = mix(colour, vec3(0.09, 0.045, 0.025),
				0.45 * step(0.72, chance(floor(metres * 2.0) + seed)) * smoothstep(0.9, 0.2, pixel));
	} else if (kind == 3.0) {
		float hoop = smoothstep(0.1, 0.25, abs(fract(on.y / 3.2) - 0.5) * 3.2);
		colour *= mix(mix(0.6, 1.0, hoop), 0.95, smoothstep(0.4, 1.6, pixel));
	} else if (kind == 4.0) {
		vec2 grid = abs(fract(vec2(metres.x / 2.1, metres.z / 1.4)) - 0.5);
		float line = smoothstep(0.44, 0.48, max(grid.x, grid.y));
		colour = mix(colour, vec3(0.35), line * smoothstep(1.2, 0.2, pixel));
	} else if (kind == 5.0) {
		vec2 grid = abs(fract(vec2(atan(metres.x, metres.z) * 24.0 / TAU, metres.y / 3.0)) - 0.5);
		float line = smoothstep(0.38, 0.46, max(grid.x, grid.y)) * smoothstep(2.4, 0.4, pixel);
		float glazed = smoothstep(0.35, 0.75, metres.y / max(size.y, 0.1) * 1.4);
		colour = mix(colour, vec3(0.05, 0.075, 0.085), glazed * 0.85 * (1.0 - line));
		glow = vec3(1.0, 0.8, 0.55) * glazed * (1.0 - line) * dark * 0.5;
	}
	vec3 sight = normalize((INV_VIEW_MATRIX * vec4(VERTEX, 0.0)).xyz);
	vec3 out_of = normalize(facing);
	float sun = max(dot(out_of, sunward), 0.0);
	float sheen = kind == 3.0 || kind == 4.0 || kind == 5.0 ? 0.7 : 0.08;
	float shine = pow(max(dot(reflect(sight, out_of), sunward), 0.0), 40.0) * sheen;
	ALBEDO = hazed(colour * lighted(sun, 0.5 + 0.5 * dot(out_of, up)) + shine * sunlight() + glow,
			length(VERTEX) / unit);
}
