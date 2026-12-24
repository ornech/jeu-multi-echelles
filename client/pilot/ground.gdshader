shader_type spatial;
// The surface of a body in the windshield: its map, then, under the finest detail of the map, a grain
// repeated at four sizes (tools/build_ground_detail.py), which fades away with the distance. For a
// body that has them, its clouds and their shadow, the shine of its seas and its lights at night.

uniform sampler2D map : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
uniform vec3 colour : source_color = vec3(1.0);
uniform bool mapped = false;
uniform sampler2D detail : repeat_enable, filter_linear_mipmap;
uniform float relief = 0.0;
// Tiles of the widest grain to a radius of the body: under what its map shows.
uniform float widest = 60.0;
uniform bool water = false;
uniform sampler2D clouds : repeat_enable, filter_linear_mipmap;
uniform bool cloudy = false;
uniform sampler2D lights : repeat_enable, filter_linear_mipmap;
uniform bool inhabited = false;
// Towards the Sun, in the frame of the body.
uniform vec3 sunward = vec3(0.0, 0.0, 1.0);

// From one size of the grain to the next.
const float FINER = 5.3;
// The width of a tile on the screen, in pixels, under which its grain is gone, for its repetition
// not to show, and over which it is whole.
const vec2 WIDTHS = vec2(70.0, 300.0);
const vec3 LIGHTS = vec3(1.0, 0.72, 0.38);
// How far from under a cloud its shadow falls, in radii of the body, more than the real one.
const float CLOUD_HEIGHT = 0.0025;

varying vec3 at;

void vertex() {
	at = VERTEX;
}

// The slope of the grain in the frame of the body, and its tint, at `place` in tiles: the three faces
// of a cube, blended by `share`, at the mipmap `level`.
vec4 grain(vec3 place, vec3 share, float level) {
	vec3 x = textureLod(detail, place.zy, level).rgb - 0.502;
	vec3 y = textureLod(detail, place.xz + 0.37, level).rgb - 0.502;
	vec3 z = textureLod(detail, place.xy + 0.71, level).rgb - 0.502;
	return vec4(vec3(0.0, x.y, x.x) * share.x + vec3(y.x, 0.0, y.y) * share.y
			+ vec3(z.x, z.y, 0.0) * share.z, dot(share, vec3(x.z, y.z, z.z)));
}

void fragment() {
	vec3 up = normalize(at);
	vec3 ground = mapped ? texture(map, UV).rgb : colour;
	float sea = water ? smoothstep(0.02, 0.08, ground.b - ground.r)
			* smoothstep(-0.02, 0.03, ground.b - ground.g) : 0.0;
	float cover = 0.0;
	vec4 all = vec4(0.0);
	if (relief > 0.0) {
		vec3 share = pow(abs(up), vec3(6.0));
		share /= share.x + share.y + share.z;
		// Between the two sides of the pixel, very unlike at a grazing angle.
		float pixel = sqrt(length(dFdx(at)) * length(dFdy(at)));
		float size = widest;
		for (int i = 0; i < 4; i++) {
			float level = log2(max(size * pixel * float(textureSize(detail, 0).x), 1.0));
			all += grain(up * size, share, level)
					* smoothstep(WIDTHS.x, WIDTHS.y, 1.0 / (size * pixel));
			size *= FINER;
		}
	}
	if (cloudy) {
		cover = texture(clouds, UV).r;
		// Broken up at their edge, where the map of the clouds turns blurred.
		cover = clamp(cover + all.w * 1.2 * cover * (1.0 - cover) * 4.0, 0.0, 1.0);
	}
	ground *= 1.0 + all.w * 1.3 * (1.0 - sea);
	float day = dot(up, sunward);
	if (cloudy) {
		vec3 east = normalize(vec3(up.z, 0.0, -up.x));
		vec3 aside = (sunward - up * day) * CLOUD_HEIGHT / max(day, 0.15);
		vec2 shift = vec2(dot(aside, east) / max(length(up.xz), 0.05) / TAU, -aside.y / PI);
		float shaded = textureGrad(clouds, UV + shift, dFdx(UV), dFdy(UV)).r;
		ground *= 1.0 - 0.55 * shaded * smoothstep(0.0, 0.2, day);
	}
	vec3 slope = (all.xyz - up * dot(all.xyz, up)) * 2.0 * relief * (1.0 - sea) * (1.0 - cover);
	NORMAL = normalize((VIEW_MATRIX * MODEL_MATRIX * vec4(up - slope, 0.0)).xyz);
	ALBEDO = mix(ground, vec3(0.93), cover);
	float shine = sea * (1.0 - cover) * smoothstep(0.0, 0.3, day);
	ROUGHNESS = mix(1.0, 0.38, shine);
	SPECULAR = mix(0.1, 0.5, shine);
	if (inhabited) {
		float lit = texture(lights, UV).r;
		EMISSION = LIGHTS * lit * lit * 1.6 * (1.0 - 0.8 * cover) * smoothstep(0.05, -0.12, day);
	}
}
