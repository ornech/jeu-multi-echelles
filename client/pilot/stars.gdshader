shader_type sky;
// The starry sky behind the windshield: a drawing, no value of the world.

float hash(vec3 p) {
	p = fract(p * 0.3183099 + vec3(0.1, 0.2, 0.3));
	p *= 17.0;
	return fract(p.x * p.y * p.z * (p.x + p.y + p.z));
}

void sky() {
	vec3 colour = vec3(0.004, 0.006, 0.012);
	for (int layer = 0; layer < 2; layer++) {
		float scale = layer == 0 ? 90.0 : 210.0;
		vec3 p = EYEDIR * scale;
		vec3 cell = floor(p);
		float h = hash(cell + vec3(float(layer) * 31.0));
		if (h > 0.965) {
			vec3 at = cell + 0.25 + 0.5 * vec3(hash(cell + 1.0), hash(cell + 2.0), hash(cell + 3.0));
			float d = length(p - at);
			float power = (h - 0.965) / 0.035;
			vec3 tint = mix(vec3(0.7, 0.8, 1.0), vec3(1.0, 0.86, 0.7), hash(cell + 4.0));
			colour += tint * power * power * smoothstep(0.35, 0.05, d);
		}
	}
	COLOR = colour;
}
