shader_type spatial;
// The shadow the rings of a body cast on it, laid over its surface.
render_mode unshaded, blend_mix, depth_draw_never, shadows_disabled;

uniform sampler2D profile : source_color, repeat_disable, filter_linear_mipmap;
uniform float inner = 1.2;
uniform float outer = 2.3;
uniform vec3 sunward = vec3(0.0, 0.0, 1.0);
// The rest of the light under the darkest ring: that of the sky around.
uniform float darkest = 0.85;

varying vec3 at;

void vertex() {
	at = VERTEX;
}

void fragment() {
	float up = dot(normalize(at), sunward);
	float way = abs(sunward.y) < 0.0001 ? -1.0 : -at.y / sunward.y;
	if (up <= 0.0 || way <= 0.0) {
		discard;
	}
	float radius = length((at + sunward * way).xz);
	if (radius < inner || radius > outer) {
		discard;
	}
	float opacity = textureLod(profile, vec2((radius - inner) / (outer - inner), 0.5), 3.0).a;
	float depth = -log(1.0 - min(opacity, 0.998));
	ALBEDO = vec3(0.0);
	ALPHA = darkest * (1.0 - exp(-depth / max(abs(sunward.y), 0.02))) * smoothstep(0.0, 0.1, up);
}
