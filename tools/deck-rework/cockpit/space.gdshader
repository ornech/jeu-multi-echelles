shader_type canvas_item;
// Throwaway mock-up: what the windshield shows. Directions and angular sizes come from the flight
// data; the surface patterns, the way Mars is turned and the direction of the sunlight are
// decoration.

uniform vec2 screen_size = vec2(1600.0, 900.0);
uniform vec2 view_centre = vec2(800.0, 215.0);
uniform float focal = 1040.0;
uniform vec3 forward = vec3(1.0, 0.0, 0.0);
uniform vec3 right = vec3(0.0, -1.0, 0.0);
uniform vec3 up = vec3(0.0, 0.0, 1.0);
// xyz: direction of the body; w: sine of its angular radius.
uniform vec4 mars = vec4(1.0, 0.0, 0.0, 0.0);
uniform vec4 phobos = vec4(1.0, 0.0, 0.0, 0.0);
uniform vec4 deimos = vec4(1.0, 0.0, 0.0, 0.0);
// Distances in kilometres, to hide the farther body behind the nearer one.
uniform vec3 distances = vec3(1.0e4, 1.0e4, 1.0e4);
uniform vec3 sun = vec3(-0.62, 0.66, 0.42);
// Equirectangular map of Mars, its pole taken square to the plane of the flight.
uniform sampler2D mars_map : filter_linear_mipmap, repeat_enable;
uniform bool mars_textured = false;

float hash(vec3 p) {
	p = fract(p * 0.3183099 + vec3(0.1, 0.2, 0.3));
	p *= 17.0;
	return fract(p.x * p.y * p.z * (p.x + p.y + p.z));
}

float noise(vec3 p) {
	vec3 i = floor(p);
	vec3 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(mix(hash(i), hash(i + vec3(1, 0, 0)), f.x),
			mix(hash(i + vec3(0, 1, 0)), hash(i + vec3(1, 1, 0)), f.x), f.y),
			mix(mix(hash(i + vec3(0, 0, 1)), hash(i + vec3(1, 0, 1)), f.x),
			mix(hash(i + vec3(0, 1, 1)), hash(i + vec3(1, 1, 1)), f.x), f.y), f.z);
}

float fbm(vec3 p) {
	float total = 0.0;
	float weight = 0.5;
	for (int i = 0; i < 5; i++) {
		total += weight * noise(p);
		p = p * 2.13 + vec3(1.7, 9.2, 3.3);
		weight *= 0.5;
	}
	return total;
}

vec3 stars(vec3 ray) {
	vec3 colour = vec3(0.004, 0.006, 0.012);
	float band = exp(-pow(dot(ray, normalize(vec3(0.25, -0.35, 0.9))) * 3.2, 2.0));
	colour += vec3(0.030, 0.028, 0.040) * band * (0.4 + fbm(ray * 7.0));
	for (int layer = 0; layer < 2; layer++) {
		float scale = layer == 0 ? 90.0 : 210.0;
		vec3 p = ray * scale;
		vec3 cell = floor(p);
		float h = hash(cell + vec3(float(layer) * 31.0));
		if (h > 0.965) {
			vec3 at = cell + 0.25 + 0.5 * vec3(hash(cell + 1.0), hash(cell + 2.0), hash(cell + 3.0));
			float d = length(p - at) / scale * focal;
			float power = (h - 0.965) / 0.035;
			vec3 tint = mix(vec3(0.7, 0.8, 1.0), vec3(1.0, 0.86, 0.7), hash(cell + 4.0));
			colour += tint * power * power * (layer == 0 ? 1.4 : 0.8) * smoothstep(1.8, 0.2, d);
		}
	}
	return colour;
}

// Returns the surface colour, and in alpha 1 when the ray meets the sphere.
vec4 body(vec3 ray, vec4 place, int kind) {
	float s = place.w;
	if (s <= 0.0) {
		return vec4(0.0);
	}
	float b = dot(ray, place.xyz);
	float pixel = 1.0 / focal;
	if (s < pixel * 1.2) {
		// Too small to resolve: a point of light.
		float d = length(ray - place.xyz) / pixel;
		return vec4(vec3(0.85, 0.80, 0.72), b > 0.0 ? smoothstep(2.2, 0.4, d) : 0.0);
	}
	float disc = b * b - (1.0 - s * s);
	if (disc <= 0.0 || b <= 0.0) {
		return vec4(0.0);
	}
	vec3 n = (ray * (b - sqrt(disc)) - place.xyz) / s;
	vec3 colour;
	if (kind == 0 && mars_textured) {
		vec2 at = vec2(fract(0.5 + atan(n.y, n.x) / TAU), 0.5 - asin(clamp(n.z, -1.0, 1.0)) / PI);
		// The level whose width matches the circumference shown on screen.
		float level = max(0.0, log2(float(textureSize(mars_map, 0).x) / (TAU * s * focal)));
		colour = textureLod(mars_map, at, level).rgb;
	} else if (kind == 0) {
		float broad = fbm(n * 2.3);
		float fine = fbm(n * 11.0 + broad * 2.0);
		colour = mix(vec3(0.47, 0.20, 0.09), vec3(0.80, 0.46, 0.24), smoothstep(0.30, 0.70, broad));
		colour = mix(colour, vec3(0.26, 0.13, 0.09), smoothstep(0.52, 0.66, fbm(n * 3.7 + 4.0)));
		colour *= 0.78 + 0.45 * fine;
		float craters = noise(n * 34.0);
		colour *= 1.0 - 0.18 * smoothstep(0.62, 0.80, craters);
		colour = mix(colour, vec3(0.90, 0.88, 0.86),
				smoothstep(0.86, 0.90, abs(n.z) + 0.06 * (fine - 0.5)));
	} else {
		colour = vec3(0.34, 0.30, 0.27) * (0.6 + 0.8 * fbm(n * 6.0));
		colour *= 1.0 - 0.35 * smoothstep(0.55, 0.75, noise(n * 9.0));
	}
	float day = dot(n, normalize(sun));
	float light = smoothstep(-0.12, 0.35, day) * (0.25 + 0.85 * max(day, 0.0));
	colour *= light + 0.025;
	if (kind == 0) {
		float limb = pow(1.0 - max(dot(n, -ray), 0.0), 3.0);
		colour += vec3(0.85, 0.52, 0.40) * limb * smoothstep(-0.2, 0.5, day) * 0.75;
	}
	return vec4(colour, 1.0);
}

void fragment() {
	vec2 p = UV * screen_size - view_centre;
	vec3 ray = normalize(forward * focal + right * p.x - up * p.y);
	vec3 colour = stars(ray);
	// Halo of the Martian atmosphere.
	if (mars.w > 0.0) {
		float angle = acos(clamp(dot(ray, mars.xyz), -1.0, 1.0));
		float radius = asin(min(mars.w, 0.999));
		float above = (angle - radius) / radius;
		if (above > 0.0) {
			vec3 limb = normalize(ray - mars.xyz * dot(ray, mars.xyz));
			float lit = smoothstep(-0.4, 0.6, dot(limb, normalize(sun)));
			colour += vec3(0.75, 0.42, 0.32) * exp(-above * 45.0) * lit * 0.7;
		}
	}
	// Farther bodies first, so that nearer ones cover them.
	float limit = 1.0e12;
	for (int pass = 0; pass < 3; pass++) {
		float best = -1.0;
		int kind = -1;
		for (int i = 0; i < 3; i++) {
			float d = distances[i];
			if (d < limit && d > best) {
				best = d;
				kind = i;
			}
		}
		if (kind < 0) {
			break;
		}
		limit = best;
		vec4 found = body(ray, kind == 0 ? mars : (kind == 1 ? phobos : deimos), kind);
		colour = mix(colour, found.rgb, found.a);
	}
	// Faint reflections on the glass.
	float streak = smoothstep(0.012, 0.0, abs(UV.x * 0.55 + UV.y - 0.46)) * 0.025
			+ smoothstep(0.03, 0.0, abs(UV.x * 0.55 + UV.y - 0.52)) * 0.015;
	COLOR = vec4(colour + vec3(0.5, 0.7, 0.9) * streak, 1.0);
}
