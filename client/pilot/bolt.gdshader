shader_type spatial;
render_mode unshaded, blend_add, depth_draw_never, cull_disabled, shadows_disabled, fog_disabled;
// A slug of molten metal thrown at great speed: a head at white heat, the matter it leaves behind,
// which cools from yellow to dark red, and the light around them. Drawn on a quad laid on the view
// over the way from `tail` to `head`, so that it shines as well seen from behind as from the side.

// Both in the world, in metres.
uniform vec3 head;
uniform vec3 tail;
// The half angle the head is seen under, in radians, and the share of its light it keeps.
uniform float angle = 0.003;
uniform float light = 1.0;
uniform vec3 hot : source_color = vec3(1.0, 0.62, 0.2);
uniform vec3 cold : source_color = vec3(0.9, 0.12, 0.02);

// How far the light reaches around the head, and the width of the end of the trail, in radii of
// the head.
const float REACH = 16.0;
const float END_WIDTH = 0.3;
const float NEAREST_M = 1.0;

// Along the way from the tail, and across it, in radii of the head.
varying vec2 at;
varying flat float way_length;

float hash(float n) {
	return fract(sin(n * 127.1) * 43758.5453);
}

float noise(float x) {
	return mix(hash(floor(x)), hash(floor(x) + 1.0), smoothstep(0.0, 1.0, fract(x)));
}

void vertex() {
	vec3 from = (VIEW_MATRIX * vec4(tail, 1.0)).xyz;
	vec3 to = (VIEW_MATRIX * vec4(head, 1.0)).xyz;
	if (from.z > -NEAREST_M && to.z > -NEAREST_M) {
		POSITION = vec4(0.0, 0.0, 2.0, 1.0);
	} else {
		// What is behind the eye is cut off.
		if (from.z > -NEAREST_M) {
			from = mix(to, from, (to.z + NEAREST_M) / (to.z - from.z));
		} else if (to.z > -NEAREST_M) {
			to = mix(from, to, (from.z + NEAREST_M) / (from.z - to.z));
		}
		vec2 start = from.xy / -from.z;
		vec2 end = to.xy / -to.z;
		float seen = distance(start, end);
		vec2 along = seen > 0.00001 ? (end - start) / seen : vec2(0.0, 1.0);
		way_length = seen / angle;
		at = vec2(mix(-REACH, way_length + REACH, VERTEX.y * 0.5 + 0.5), VERTEX.x * REACH);
		vec2 place = start + (along * at.x + vec2(-along.y, along.x) * at.y) * angle;
		POSITION = PROJECTION_MATRIX * vec4(place * -to.z, to.z, 1.0);
	}
}

void fragment() {
	// 0 at the end of the trail, 1 at the head.
	float heat = way_length > 0.5 ? clamp(at.x / way_length, 0.0, 1.0) : 1.0;
	float lumps = noise(heat * 26.0 + TIME * 60.0);
	float loose = 1.0 - smoothstep(0.55, 0.95, heat);
	float across = at.y + (noise(heat * 14.0 + TIME * 45.0) - 0.5) * 0.9 * loose;
	float width = mix(END_WIDTH, 1.0, heat * heat) * mix(1.0, 0.55 + 0.75 * lumps, loose);
	float apart = length(vec2(at.x - clamp(at.x, 0.0, way_length), across));
	float matter = 1.0 - smoothstep(width * 0.55, width * 1.25, apart);
	float glow = exp(-apart / (width * 1.7));
	float to_head = length(vec2(at.x - way_length, at.y)) / REACH;
	float halo = pow(max(1.0 - to_head, 0.0), 4.0);
	vec3 trail = mix(cold, hot, smoothstep(0.1, 0.7, heat));
	vec3 metal = mix(trail, vec3(1.0, 0.97, 0.88), smoothstep(0.35, 0.8, heat));
	float fade = smoothstep(0.0, 0.35, heat);
	ALBEDO = (metal * matter * 1.6 + trail * glow * 0.9) * fade * light + hot * halo * 0.75 * light;
}
