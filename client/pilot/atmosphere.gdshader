shader_type spatial;
// The atmosphere of a body in the windshield: the sunlight its air scatters along each line of
// sight, from outside as from within, thinning with the altitude. Hence a blue sky white at its
// horizon, a red dusk, a haze over the ground and a halo beyond the disc.
render_mode unshaded, blend_premul_alpha, cull_front, depth_draw_never, shadows_disabled;

// The share of each colour one crossing of the air scatters, straight up.
uniform vec4 colour : source_color = vec4(0.18, 0.41, 1.0, 1.0);
uniform float depth = 0.27;
// The same for the dust, which scatters every colour of `dust_colour`, mostly forward.
uniform vec4 dust_colour : source_color = vec4(1.0, 1.0, 1.0, 1.0);
uniform float dust = 0.03;
// How much of the light the dust throws ahead rather than all around, below 1.
uniform float forward_share = 0.6;
// How far the brightest air turns white, rather than keep its hue.
uniform float whitening = 0.35;
uniform float strength = 10.0;
// Thickness of the shell, in radii of the body.
uniform float thickness = 0.03;
// Towards the root of the sky, in the scene.
uniform vec3 sunward = vec3(0.0, 0.0, 1.0);
// How far, in the scene, what stands on the ground is before the haze.
uniform float clear = 0.0;

const int STEPS = 24;
// Heights over which the air thins by a factor e, in the thickness of the shell.
const float HEIGHTS = 6.0;
// What the light really loses on its way to the air and on its way to the eye: the rest, scattered
// aside, comes back from the air around.
const float LOST_FROM_SUN = 0.9;
const float LOST_TO_EYE = 0.3;
// The drawn ground, a faceted sphere, lies nowhere below this many radii.
const float GROUND = 0.9999;

// The air crossed towards the sun, in vertical crossings, from a height of `x` scale heights
// from the centre, the sun at the cosine `up` from the zenith (Chapman function, approximated).
float crossed(float x, float up) {
	float c = sqrt(PI / 2.0 * x);
	float above = c / ((c - 1.0) * abs(up) + 1.0);
	if (up >= 0.0) {
		return above;
	}
	float low = sqrt(max(1.0 - up * up, 0.0));
	return 2.0 * c * exp(min(x * (1.0 - low), 40.0)) - above;
}

void fragment() {
	float radius = length(MODEL_MATRIX[0].xyz);
	vec3 eye = CAMERA_POSITION_WORLD;
	vec3 ray = normalize((INV_VIEW_MATRIX * vec4(VERTEX, 1.0)).xyz - eye);
	vec3 from = (eye - NODE_POSITION_WORLD) / radius;
	float top = 1.0 + thickness * 0.99;

	float middle = -dot(from, ray);
	vec3 nearest = from + ray * middle;
	float away = dot(nearest, nearest);
	if (away >= top * top) {
		discard;
	}
	float half_way = sqrt(top * top - away);
	float start = max(middle - half_way, 0.0);
	float end = middle + half_way;
	bool ground = away < GROUND * GROUND && middle > 0.0;
	if (ground) {
		end = middle - sqrt(GROUND * GROUND - away);
	}
	if (end <= start) {
		discard;
	}

	float height = thickness / HEIGHTS;
	vec3 air = colour.rgb * depth;
	vec3 grains = dust_colour.rgb * dust;
	vec3 sun = normalize(sunward);
	float along = dot(ray, sun);
	float even = 0.75 * (1.0 + along * along);
	float forward = (1.0 - forward_share * forward_share)
			/ pow(1.0 + forward_share * forward_share - 2.0 * forward_share * along, 1.5);

	// From within, the steps are short near the eye, where the air is dense.
	float gather = start > 0.0 ? 1.0 : 2.0;
	vec3 light = vec3(0.0);
	float seen = 0.0;
	float before = start;
	for (int i = 1; i <= STEPS; i++) {
		float next = start + (end - start) * pow(float(i) / float(STEPS), gather);
		float at = (before + next) / 2.0;
		vec3 place = nearest + ray * (at - middle);
		float far = length(place);
		float density = exp(-max(far - 1.0, 0.0) / height);
		float amount = density * (next - before) / height;
		float lit = density * crossed(far / height, dot(place, sun) / far);
		// The dust stops every colour alike: what it does not throw back, it keeps.
		vec3 kept = exp(-(air + dust)
				* (LOST_FROM_SUN * lit + LOST_TO_EYE * (seen + amount / 2.0)));
		light += kept * amount * (air * even + grains * forward);
		seen += amount;
		before = next;
	}
	light *= strength / (4.0 * PI);
	float most = max(light.r, max(light.g, light.b)) + 1e-6;
	light = mix(light / most * (1.0 - exp(-most)), 1.0 - exp(-light), whitening);

	// The light of the air adds to what stands behind and, where bright, hides it: the stars by
	// day, the ground far away.
	float bright = max(light.r, max(light.g, light.b));
	ALBEDO = light;
	ALPHA = ground ? bright * bright : 1.0 - pow(1.0 - bright, 5.0);

	// The far side of the shell is drawn, at the depth where the air begins; over a ground drawn on a
	// pane, before that pane, however far below the air begins.
	float drawn_at = clear > 0.0 ? clear : max(start * radius, 0.02);
	vec4 clip = PROJECTION_MATRIX * VIEW_MATRIX * vec4(eye + ray * drawn_at, 1.0);
	// The compatibility renderer gives the clip space from -1 to 1, and the depth from 0 to 1.
	DEPTH = clip.z / clip.w * 0.5 + 0.5;
}
