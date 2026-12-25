// The light over a base on the ground, and the haze between it and the vessel.

// Towards the Sun, and the vertical of the base, in the scene.
uniform vec3 sunward = vec3(0.0, 1.0, 0.0);
uniform vec3 up = vec3(0.0, 1.0, 0.0);
// How much air there is over the base: 0 for none, 1 for that of the Earth.
uniform float air = 0.0;
uniform vec4 haze : source_color = vec4(0.6, 0.72, 0.88, 1.0);
// A metre in the scene.
uniform float unit = 1.0;

// How far the haze of the air of the Earth hides about two thirds of what stands there, in metres.
const float HAZE_M = 26000.0;

float daylight() {
	return smoothstep(-0.1, 0.12, dot(sunward, up));
}

vec3 sunlight() {
	float height = dot(sunward, up);
	vec3 low = mix(vec3(1.0, 0.55, 0.28), vec3(1.0, 0.96, 0.9), smoothstep(0.0, 0.35, height));
	return mix(vec3(1.0), low, air) * smoothstep(-0.02, 0.04, height);
}

// The light on a face turned to the Sun by `sun`, open to the sky by `open`.
vec3 lighted(float sun, float open) {
	vec3 sky = mix(vec3(0.05), haze.rgb * 0.62, air) * daylight() + vec3(0.012, 0.014, 0.02);
	return sunlight() * sun * 1.05 + sky * mix(0.45, 1.0, open);
}

vec3 hazed(vec3 colour, float metres_away) {
	return mix(colour, haze.rgb * daylight(), (1.0 - exp(-metres_away / HAZE_M)) * air);
}
