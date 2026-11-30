shader_type canvas_item;
// A body at true size: the sphere in perspective, its equirectangular surface and
// the light of the Sun. Same computation as scripts/globe.gd.

uniform sampler2D surface : filter_linear_mipmap, repeat_enable;
uniform bool textured;
uniform vec4 plain_color : source_color;
// Local axes of the disc (right, up, away from the camera) in body coordinates.
uniform mat3 local_to_body;
// Distance of the centre in radii.
uniform float distance_radii;
// Direction of the Sun in body coordinates.
uniform vec3 sun;
uniform float night;
// Longitude at the middle of the image, in radians.
uniform float centre_longitude;
uniform float level;

void fragment() {
	vec2 at = vec2(2.0 * UV.x - 1.0, 1.0 - 2.0 * UV.y);
	float from_middle = length(at);
	float edge = clamp((1.0 - from_middle) / max(fwidth(from_middle), 1e-6) + 0.5, 0.0, 1.0);
	if (from_middle > 1.0) {
		at /= from_middle;
	}
	float tangent = 1.0 / sqrt(distance_radii * distance_radii - 1.0);
	vec3 ray = normalize(vec3(at * tangent, 1.0));
	float across = dot(ray.xy, ray.xy);
	float half_chord = sqrt(max(0.0, 1.0 - distance_radii * distance_radii * across));
	vec3 normal = vec3(ray.xy * (distance_radii * ray.z - half_chord),
			-distance_radii * across - half_chord * ray.z);
	vec3 body = normalize(local_to_body * normal);
	vec3 color = plain_color.rgb;
	if (textured) {
		float longitude = atan(body.y, body.x);
		vec2 where = vec2(fract(0.5 + (longitude - centre_longitude) / TAU),
				0.5 - asin(clamp(body.z, -1.0, 1.0)) / PI);
		color = textureLod(surface, where, level).rgb;
	}
	color *= night + (1.0 - night) * max(0.0, dot(body, sun));
	COLOR = vec4(color, edge);
}
