shader_type spatial;
// The atmosphere of a body in the windshield: a glowing shell, bright at its rim seen from outside,
// a haze over the sky seen from within, both on the lit side only.
render_mode unshaded, blend_add, cull_disabled, depth_draw_never, shadows_disabled;

uniform vec4 colour : source_color = vec4(0.45, 0.65, 1.0, 1.0);
uniform float strength = 1.0;
// Towards the root of the sky, in the scene.
uniform vec3 sunward = vec3(0.0, 0.0, 1.0);
// 1.0 when the camera stands within the shell.
uniform float inside = 0.0;

varying vec3 outward;

void vertex() {
	outward = normalize((MODEL_MATRIX * vec4(VERTEX, 0.0)).xyz);
}

void fragment() {
	float facing = abs(dot(normalize(NORMAL), VIEW));
	float rim = FRONT_FACING ? pow(1.0 - facing, 3.0) * (1.0 - inside) : 0.0;
	float haze = FRONT_FACING ? 0.0 : inside * (0.25 + 0.75 * pow(1.0 - facing, 2.0));
	float lit = smoothstep(-0.25, 0.35, dot(outward, normalize(sunward)));
	ALBEDO = colour.rgb * (rim + haze) * lit * strength;
}
