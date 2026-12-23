shader_type sky;
// The starry sky behind the windshield: a drawing, no value of the world. Stars are points of light
// of unequal brightness and colour, crowded along the band of the Milky Way.

const vec3 GALAXY_NORTH = vec3(0.36, 0.80, 0.48);
const vec3 GALAXY_CENTRE = vec3(-0.80, 0.0, 0.60);
// The apparent radius of a star, in radians.
const float STAR = 0.00055;

float hash(vec3 p) {
	p = fract(p * vec3(0.1031, 0.1030, 0.0973));
	p += dot(p, p.yxz + 33.33);
	return fract((p.x + p.y) * p.z);
}

float noise(vec3 p) {
	vec3 cell = floor(p);
	vec3 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(
			mix(mix(hash(cell), hash(cell + vec3(1, 0, 0)), f.x),
				mix(hash(cell + vec3(0, 1, 0)), hash(cell + vec3(1, 1, 0)), f.x), f.y),
			mix(mix(hash(cell + vec3(0, 0, 1)), hash(cell + vec3(1, 0, 1)), f.x),
				mix(hash(cell + vec3(0, 1, 1)), hash(cell + vec3(1, 1, 1)), f.x), f.y), f.z);
}

float clouds(vec3 p) {
	float sum = 0.0;
	float weight = 0.5;
	for (int octave = 0; octave < 5; octave++) {
		sum += weight * noise(p);
		p = p * 2.03 + 11.7;
		weight *= 0.5;
	}
	return sum;
}

// The stars of a grid of `cells` by `cells` on each face of a cube; `share` of the cells hold one.
vec3 stars(vec3 dir, float cells, float share, float power, float pixel) {
	vec3 a = abs(dir);
	float face;
	vec2 uv;
	float axis;
	if (a.x >= a.y && a.x >= a.z) {
		face = dir.x > 0.0 ? 0.0 : 1.0;
		uv = dir.yz / a.x;
	} else if (a.y >= a.z) {
		face = dir.y > 0.0 ? 2.0 : 3.0;
		uv = dir.xz / a.y;
	} else {
		face = dir.z > 0.0 ? 4.0 : 5.0;
		uv = dir.xy / a.z;
	}
	vec2 cell = floor((uv * 0.5 + 0.5) * cells);
	vec3 seed = vec3(cell, face * 7.0 + cells);
	if (hash(seed) > share) {
		return vec3(0.0);
	}
	vec2 at = (cell + 0.12 + 0.76 * vec2(hash(seed + 17.0), hash(seed + 31.0))) / cells * 2.0 - 1.0;
	float side = mod(face, 2.0) < 0.5 ? 1.0 : -1.0;
	vec3 star = face < 1.5 ? vec3(side, at) : face < 3.5 ? vec3(at.x, side, at.y) : vec3(at, side);
	float away = length(dir - normalize(star));
	// Never finer than a pixel, or it would twinkle as the view turns: it is dimmed instead.
	float radius = max(STAR, pixel * 0.75);
	float shine = exp(-away * away / (radius * radius)) * (STAR * STAR) / (radius * radius);
	float bright = power * (0.15 + 0.85 * pow(hash(seed + 47.0), 4.0));
	float warmth = hash(seed + 61.0);
	vec3 tint = warmth < 0.6 ? mix(vec3(0.68, 0.79, 1.0), vec3(1.0), warmth / 0.6)
			: mix(vec3(1.0), vec3(1.0, 0.72, 0.48), (warmth - 0.6) / 0.4);
	return tint * bright * shine;
}

void sky() {
	vec3 dir = EYEDIR;
	float pixel = length(fwidth(dir));
	float latitude = dot(dir, normalize(GALAXY_NORTH));
	float toward = dot(dir, normalize(GALAXY_CENTRE)) * 0.5 + 0.5;
	float width = mix(0.10, 0.24, toward * toward);
	float band = exp(-latitude * latitude / (width * width));
	vec3 colour = vec3(0.0025, 0.0032, 0.0055);
	if (band > 0.01) {
		float glow = clouds(dir * 6.0 + 3.0);
		// The dust gathers on the plane, in filaments, and splits the band in two.
		float wander = latitude + 0.10 * (clouds(dir * 3.0 + 21.0) - 0.48);
		float lane = exp(-wander * wander / (width * width * 0.05));
		float dust = clouds(dir * 14.0 + vec3(0.0, 40.0, 0.0));
		float veil = smoothstep(0.42, 0.80, dust * 0.75 + 0.42 * lane);
		float light = band * mix(0.40, 1.0, smoothstep(0.30, 0.70, glow)) * mix(0.35, 1.0, toward);
		vec3 tint = mix(vec3(0.62, 0.72, 1.0), vec3(1.0, 0.82, 0.62), toward * toward * band);
		colour += tint * light * 0.30 * (1.0 - 0.85 * veil);
	}
	if (!AT_CUBEMAP_PASS) {
		float crowd = 0.6 + 1.5 * band;
		colour += stars(dir, 190.0, 0.42 * crowd, 0.9, pixel);
		colour += stars(dir, 80.0, 0.34 * crowd, 2.0, pixel);
		colour += stars(dir, 28.0, 0.34, 6.0, pixel);
		colour += stars(dir, 9.0, 0.26, 18.0, pixel);
	}
	COLOR = colour;
}
