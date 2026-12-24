shader_type spatial;
// The rings of a body, a flat disc in the plane of its equator: the sunlight they scatter, towards
// the lit side as through them, under the shadow of the body.
render_mode unshaded, blend_premul_alpha, cull_disabled, depth_draw_never, shadows_disabled;

// Colour, and share of the light stopped straight through, from `inner` to `outer`.
uniform sampler2D profile : source_color, repeat_disable, filter_linear_mipmap;
// In radii of the body.
uniform float inner = 1.2;
uniform float outer = 2.3;
// Towards the Sun, in the frame of the body.
uniform vec3 sunward = vec3(0.0, 0.0, 1.0);
uniform vec3 ambient : source_color = vec3(0.05);
uniform float strength = 2.2;

// Half-width of the edge of the shadow, in radii of the body.
const float PENUMBRA = 0.004;

varying vec3 at;
varying vec3 eye;

void vertex() {
	at = VERTEX;
	eye = (inverse(MODEL_MATRIX) * vec4(CAMERA_POSITION_WORLD, 1.0)).xyz;
}

void fragment() {
	float radius = length(at.xz);
	if (radius < inner || radius > outer) {
		discard;
	}
	vec4 ring = texture(profile, vec2((radius - inner) / (outer - inner), 0.5));
	vec3 out_way = normalize(eye - at);
	float depth = -log(1.0 - min(ring.a, 0.998));
	float seen = max(abs(out_way.y), 0.02);
	float lit = max(abs(sunward.y), 0.02);
	float opacity = 1.0 - exp(-depth / seen);
	// Light scattered once: back from the lit side, through the rings on the other.
	float light;
	if (out_way.y * sunward.y > 0.0) {
		light = lit / (lit + seen) * (1.0 - exp(-depth * (1.0 / lit + 1.0 / seen)));
	} else {
		float gap = abs(seen - lit) < 0.001 ? 0.001 : seen - lit;
		light = lit / gap * (exp(-depth / (lit + gap)) - exp(-depth / lit));
	}
	float along = dot(at, sunward);
	float aside = length(at - along * sunward);
	float sun = along > 0.0 ? 1.0 : smoothstep(1.0 - PENUMBRA, 1.0 + PENUMBRA, aside);
	ALBEDO = ring.rgb * (light * sun * strength + ambient * opacity);
	ALPHA = opacity;
}
