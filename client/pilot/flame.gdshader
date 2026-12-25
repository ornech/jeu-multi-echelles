shader_type spatial;
render_mode unshaded, blend_add, cull_disabled, depth_draw_never;
// The jet of an engine, along the Y axis of its cone, the nozzle at the bottom: bright at its mouth
// and in its thickness, lost at its tip and its edges.

uniform vec3 colour : source_color = vec3(1.0);
uniform float strength = 1.0;
uniform float half_length = 1.0;

varying float share;

void vertex() {
	share = clamp(VERTEX.y / half_length * 0.5 + 0.5, 0.0, 1.0);
}

void fragment() {
	float thick = abs(dot(normalize(NORMAL), normalize(VIEW)));
	ALBEDO = colour;
	ALPHA = min(strength * 2.0 * pow(1.0 - share, 2.0) * thick * thick, 1.0);
}
