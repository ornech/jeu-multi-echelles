shader_type canvas_item;
// A layer of the deck lit by the light map (deck/light_map.gd) instead of by every lamp in reach at
// every pixel. The torch of the character, which moves and casts shadows, still lights it directly.

uniform sampler2D light_map : filter_linear, repeat_disable;
uniform sampler2D direction_map : filter_linear, repeat_disable;
// The part of the deck the maps cover, in pixels of the deck: corner, then size.
uniform vec4 covered = vec4(0.0, 0.0, 1.0, 1.0);
uniform vec3 ambient = vec3(1.0);
// The glow the character carries: its place and its reach in pixels of the deck, its height, its
// colour times its strength. It has no shadow, and costs less here than as a lamp of the engine.
uniform vec2 glow_at = vec2(0.0);
uniform float glow_reach = 0.0;
uniform float glow_height = 55.0;
uniform vec3 glow_colour = vec3(0.0);

varying vec2 at;
varying vec4 surface;
varying float relief;

// The sheen of the materials (deck/materials.gd): colour and shininess.
const vec4 SHEEN = vec4(0.45, 0.5, 0.55, 0.55);
// Several lamps read as one would shine more than each alone.
const float MAP_SHEEN = 0.35;

float sheen(vec3 normal, vec3 way) {
	float power = exp2(15.0 * SHEEN.a + 1.0) * 0.25;
	float half_way = max(dot(normal, normalize(way + vec3(0.0, 0.0, 1.0))), 0.0);
	float shine = pow(half_way, power) * (power + 8.0) / (8.0 * PI);
	return shine / max(4.0 * max(dot(normal, way), 0.0) * normal.z, 0.75);
}

// The fading of the round texture of the lamps (deck/deck_lights.gd).
float fading(float share) {
	return share < 0.35 ? mix(1.0, 0.65, share / 0.35)
			: share < 0.7 ? mix(0.65, 0.18, (share - 0.35) / 0.35)
			: max(mix(0.18, 0.0, (share - 0.7) / 0.3), 0.0);
}

vec3 under_lamp(vec3 colour, vec3 normal, vec3 way) {
	return relief < 0.5 ? colour
			: colour * max(dot(normal, way), 0.0) + SHEEN.rgb * sheen(normal, way);
}

void vertex() {
	at = (MODEL_MATRIX * vec4(VERTEX, 0.0, 1.0)).xy;
}

void fragment() {
	surface = COLOR;
	// Only the materials have a normal map; a plain shape takes the light flat.
	relief = textureSize(NORMAL_TEXTURE, 0).x > 16 ? 1.0 : 0.0;
	vec2 uv = (at - covered.xy) / covered.zw;
	if (uv == clamp(uv, vec2(0.0), vec2(1.0))) {
		vec3 brought = texture(light_map, uv).rgb * 2.0;
		vec3 lit = brought * COLOR.rgb;
		if (relief > 0.5) {
			vec3 way = texture(direction_map, uv).rgb;
			way = vec3((way.xy - 0.5) * 4.0, way.z * 2.0);
			float strength = max(max(brought.r, brought.g), brought.b);
			vec3 tint = brought / max(strength, 0.001);
			lit = tint * (COLOR.rgb * max(dot(NORMAL, way), 0.0)
					+ SHEEN.rgb * strength * MAP_SHEEN * sheen(NORMAL, normalize(way + vec3(0.0, 0.0, 0.001))));
		}
		COLOR.rgb += lit / ambient;
	}
	vec2 to_glow = glow_at - at;
	if (dot(to_glow, to_glow) < glow_reach * glow_reach) {
		COLOR.rgb += glow_colour * fading(length(to_glow) / glow_reach) / ambient
				* under_lamp(surface.rgb, NORMAL, normalize(vec3(to_glow, glow_height)));
	}
}

void light() {
	LIGHT = vec4(LIGHT_COLOR.rgb * LIGHT_ENERGY * under_lamp(surface.rgb, NORMAL, LIGHT_DIRECTION),
			LIGHT_COLOR.a);
}
