shader_type spatial;
// The surface of a body in the windshield: its map, then, under the finest detail of the map, a grain
// repeated at four sizes (tools/build_ground_detail.py), which fades away with the distance. For a
// body that has them, its clouds and their shadow, the shine of its seas and its lights at night.
//
// Drawn on a sphere from afar; near the ground (`low`), on a pane before the camera whose lines of
// sight are carried to the true sphere, in metres from the base nearby: no facet, and a grain, coasts
// and parcels down to the metre.

uniform sampler2D map : source_color, repeat_enable, filter_linear_mipmap_anisotropic;
uniform vec3 colour : source_color = vec3(1.0);
uniform bool mapped = false;
// What its light turns the map into: a tint, how bright, and the share of its hue kept.
uniform vec3 map_tint : source_color = vec3(1.0);
uniform float map_light = 1.0;
uniform float map_hue = 1.0;
uniform sampler2D detail : repeat_enable, filter_linear_mipmap;
uniform float relief = 0.0;
// Tiles of the widest grain to a radius of the body: under what its map shows.
uniform float widest = 60.0;
uniform bool water = false;
uniform bool parcels = false;
uniform sampler2D clouds : repeat_enable, filter_linear_mipmap;
uniform bool cloudy = false;
uniform sampler2D lights : repeat_enable, filter_linear_mipmap;
uniform bool inhabited = false;
// The slopes of the measured heights, to the east and to the north (tools/build_relief.py), and how
// many times steeper than they are they show: 0 without them.
uniform sampler2D slopes : repeat_enable, filter_linear_mipmap_anisotropic;
uniform float raised = 0.0;
// Towards the Sun, in the frame of the body.
uniform vec3 sunward = vec3(0.0, 0.0, 1.0);

uniform bool low = false;
// From the view to the land under the vessel (east, up, south), then to the frame of the body.
uniform mat3 to_land;
uniform mat3 to_body;
uniform float height_m = 0.0;
uniform float radius_m = 1.0;
// Where the vessel is from the base: metres to the east, to the north.
uniform vec2 from_base = vec2(0.0);
// The grain of the land shows whole near a base, and goes between two.
uniform float whole = 1.0;
// The finest that shows on the land for the way the vessel makes over it from one image to the next,
// in metres.
uniform float travelled = 0.0;
// How far it is drawn, in the scene: behind all that stands on it.
uniform float behind = 1.0;

// From one size of the grain to the next.
const float FINER = 5.3;
// The width of a tile on the screen, in pixels, under which its grain is gone, for its repetition
// not to show, and over which it is whole.
const vec2 WIDTHS = vec2(70.0, 300.0);
const vec3 LIGHTS = vec3(1.0, 0.72, 0.38);
// How far from under a cloud its shadow falls, in radii of the body, more than the real one.
const float CLOUD_HEIGHT = 0.0025;
// The heights, in metres, between which the drawn clouds open under a vessel coming down.
const vec2 CLOUD_BASE = vec2(4000.0, 60000.0);
// The grain of the land: the widest tile, in metres, and how many sizes.
const float LAND_TILE = 3800.0;
const int LAND_SIZES = 5;
// How far the outlines of the map are bent, in metres, by the two widest grains, then by the land's.
const vec3 BENT = vec3(9000.0, 5000.0, 1200.0);
// The size of a parcel, in metres.
const float PARCEL = 640.0;
// The ground a base stands on is dry between these distances from it, in metres, whatever the map says.
const vec2 DRY = vec2(3500.0, 9000.0);
// The swell of the sea: the widest tile of its waves, in metres, and their slope.
const float SWELL = 420.0;
const float SWELL_SLOPE = 0.5;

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

float chance(vec2 cell) {
	vec3 p = fract(cell.xyx * vec3(0.1031, 0.1030, 0.0973));
	p += dot(p, p.yzx + 33.33);
	return fract((p.x + p.y) * p.z);
}

// The tint of the parcels at `place`, in metres, `pixel` metres to a pixel: 1 without them.
float parcelled(vec2 place, float pixel) {
	vec2 laid = mat2(vec2(0.921, 0.39), vec2(-0.39, 0.921)) * place / PARCEL;
	vec2 cell = floor(laid);
	laid -= cell;
	float cut = 0.3 + 0.4 * chance(cell + 7.0);
	bool upright = chance(cell) > 0.5;
	float along = upright ? laid.x : laid.y;
	float side = step(cut, along);
	float edge = min(min(laid.x, 1.0 - laid.x), min(laid.y, 1.0 - laid.y));
	edge = min(edge, abs(along - cut)) * PARCEL;
	float tint = 0.72 + 0.56 * chance(cell * 2.0 + side + 3.0);
	tint *= mix(1.0, 0.72, (1.0 - smoothstep(4.0, 7.0 + pixel, edge)) * min(12.0 / pixel, 1.0));
	return mix(tint, 1.0, smoothstep(PARCEL * 0.12, PARCEL * 0.5, pixel));
}

void fragment() {
	vec2 place = vec2(0.0);
	float metre = 0.0;
	vec3 up = normalize(at);
	vec2 uv = UV;
	// Written on every path: a depth left out is undefined, and the body goes or is riddled with holes.
	DEPTH = FRAGCOORD.z;
	if (low) {
		vec3 ray = normalize(VERTEX);
		vec3 sight = to_land * ray;
		float h = height_m / radius_m;
		float sunk = -sight.y * (1.0 + h);
		float over = h * (2.0 + h);
		float under = sunk * sunk - over;
		if (sunk <= 0.0 || under <= 0.0) {
			discard;
		}
		// Written so that a few metres of height are not lost in the radius.
		float reach = over / (sunk + sqrt(under));
		up = normalize(to_body * vec3(sight.x * reach, 1.0 + h + sight.y * reach, sight.z * reach));
		place = from_base + vec2(sight.x, -sight.z) * reach * radius_m;
		vec4 clip = PROJECTION_MATRIX * vec4(ray * behind, 1.0);
		DEPTH = clamp(clip.z / clip.w * 0.5 + 0.5, 0.0, 1.0);
		// Of the sight, not of `place`, whose last digits tremble far from the base. What goes by faster
		// than the images come is blurred, as an eye would: its grain would only flicker.
		float pixel = sqrt(length(dFdx(ray)) * length(dFdy(ray)));
		metre = max(reach * radius_m * pixel / sqrt(max(sqrt(under), 0.001)), travelled);
		uv = vec2(atan(up.x, up.z) / TAU, acos(clamp(up.y, -1.0, 1.0)) / PI);
	}
	vec3 share = pow(abs(up), vec3(6.0));
	share /= share.x + share.y + share.z;
	vec4 all = vec4(0.0);
	vec3 bent = vec3(0.0);
	if (relief > 0.0) {
		// Between the two sides of the pixel, very unlike at a grazing angle.
		float pixel = low ? metre / radius_m : sqrt(length(dFdx(at)) * length(dFdy(at)));
		float size = widest;
		for (int i = 0; i < 4; i++) {
			if (low && i > 1) {
				break;
			}
			float level = log2(max(size * pixel * float(textureSize(detail, 0).x), 1.0));
			vec4 one = grain(up * size, share, level)
					* smoothstep(WIDTHS.x, WIDTHS.y, 1.0 / (size * pixel));
			all += one;
			if (i < 2) {
				bent += one.xyz * (i == 0 ? BENT.x : BENT.y);
			}
			size *= FINER;
		}
	}
	float wood = 0.0;
	if (low && relief > 0.0) {
		vec3 east = to_body[0];
		vec3 north = -to_body[2];
		float tile = LAND_TILE;
		vec2 laid = place;
		for (int i = 0; i < LAND_SIZES; i++) {
			float level = log2(max(metre / tile * float(textureSize(detail, 0).x), 1.0));
			vec3 one = (textureLod(detail, laid / tile, level).rgb - 0.502)
					* smoothstep(WIDTHS.x, WIDTHS.y, tile / metre) * whole;
			all += vec4(east * one.x + north * one.y, one.z);
			if (i == 0) {
				bent += (east * one.x + north * one.y) * BENT.z;
			}
			if (i < 3) {
				wood += one.z;
			}
			tile /= FINER;
			laid = mat2(vec2(0.8, 0.6), vec2(-0.6, 0.8)) * laid;
		}
	}
	vec2 on_map = uv;
	if (low && mapped) {
		vec3 there = normalize(up + bent / radius_m);
		on_map = vec2(atan(there.x, there.z) / TAU, acos(clamp(there.y, -1.0, 1.0)) / PI);
	}
	vec2 wide = dFdx(on_map);
	vec2 tall = dFdy(on_map);
	wide.x -= round(wide.x);
	tall.x -= round(tall.x);
	vec3 ground = mapped ? textureGrad(map, on_map, wide, tall).rgb : colour;
	float sea = water ? smoothstep(0.02, 0.08, ground.b - ground.r)
			* smoothstep(-0.02, 0.03, ground.b - ground.g) : 0.0;
	if (low && water) {
		// The outline of the coast, blurred on the map, drawn sharp from near.
		float near = smoothstep(1500.0, 200.0, metre);
		float shore = smoothstep(0.5 - 0.5 / (1.0 + 12.0 * near), 0.5 + 0.5 / (1.0 + 12.0 * near), sea);
		sea = mix(sea, shore, near);
		float dry = 1.0 - smoothstep(DRY.x, DRY.y, length(place) + wood * 9000.0);
		sea *= 1.0 - dry * whole;
		vec3 soil = vec3(ground.r, ground.g, min(ground.b, (ground.r + ground.g) * 0.42));
		// Where the map shows the sea around a base, the soil of a low coast.
		soil = mix(soil, vec3(0.16, 0.15, 0.09), smoothstep(0.02, -0.02, ground.r + ground.g - ground.b * 1.6));
		ground = mix(ground, mix(soil, vec3(0.012, 0.045, 0.09), sea), near);
		if (parcels) {
			// Fields and woods where the map is green; a bare steppe elsewhere.
			float green = smoothstep(-0.05, 0.01, ground.g - ground.r);
			float worked = smoothstep(-0.06, 0.02, wood) * (1.0 - sea);
			ground *= mix(1.0, parcelled(place, metre), worked * near * mix(0.12, 0.6, green));
			// The woods, darker, between the parcels.
			ground = mix(ground, ground * vec3(0.55, 0.72, 0.5),
					(1.0 - worked) * near * (1.0 - sea) * mix(0.25, 0.8, green));
		}
	}
	ground = mix(vec3(dot(ground, vec3(0.3, 0.59, 0.11))), ground, map_hue) * map_tint * map_light;
	float cover = 0.0;
	if (cloudy) {
		// The map of the clouds is a thin veil: its thick parts are drawn opaque, its thinnest go.
		cover = smoothstep(0.08, 0.62, textureGrad(clouds, uv, wide, tall).r);
		// Broken up at their edge, where the map of the clouds turns blurred.
		cover = clamp(cover + all.w * 1.2 * cover * (1.0 - cover) * 4.0, 0.0, 1.0);
		if (low) {
			cover *= smoothstep(CLOUD_BASE.x, CLOUD_BASE.y, height_m);
		}
	}
	ground *= 1.0 + all.w * 1.3 * (1.0 - sea);
	float day = dot(up, sunward);
	if (cloudy) {
		vec3 east = normalize(vec3(up.z, 0.0, -up.x));
		vec3 aside = (sunward - up * day) * CLOUD_HEIGHT / max(day, 0.15);
		vec2 shift = vec2(dot(aside, east) / max(length(up.xz), 0.05) / TAU, -aside.y / PI);
		float shaded = textureGrad(clouds, uv + shift, wide, tall).r;
		if (low) {
			shaded *= smoothstep(CLOUD_BASE.x, CLOUD_BASE.y, height_m);
		}
		ground *= 1.0 - 0.55 * shaded * smoothstep(0.0, 0.2, day);
	}
	vec3 slope = (all.xyz - up * dot(all.xyz, up)) * 2.0 * relief;
	if (raised > 0.0) {
		vec2 rise = textureGrad(slopes, on_map, wide, tall).rg * 255.0 / 127.0 - 1.0;
		rise *= abs(rise) * raised;
		if (low) {
			// A base stands on level ground.
			rise *= 1.0 - whole * (1.0 - smoothstep(DRY.x, DRY.y * 3.0, length(place)));
		}
		vec3 east = normalize(vec3(up.z, 0.0, -up.x));
		slope += east * rise.x + cross(up, east) * rise.y;
	}
	slope *= (1.0 - sea) * (1.0 - cover);
	if (low && sea > 0.0) {
		vec2 waves = vec2(0.0);
		float tile = SWELL;
		for (int i = 0; i < 3; i++) {
			float level = log2(max(metre / tile * float(textureSize(detail, 0).x), 1.0));
			waves += (textureLod(detail, place / tile, level).rg - 0.502)
					* smoothstep(WIDTHS.x * 0.3, WIDTHS.y * 0.3, tile / metre);
			tile /= FINER;
		}
		slope += (to_body[0] * waves.x - to_body[2] * waves.y) * SWELL_SLOPE * sea;
	}
	if (low) {
		NORMAL = normalize(transpose(to_land) * (transpose(to_body) * (up - slope)));
	} else {
		NORMAL = normalize((VIEW_MATRIX * MODEL_MATRIX * vec4(up - slope, 0.0)).xyz);
	}
	ALBEDO = mix(ground, vec3(0.93), cover);
	float shine = sea * (1.0 - cover) * smoothstep(0.0, 0.3, day);
	ROUGHNESS = mix(1.0, 0.38, shine);
	SPECULAR = mix(0.1, low ? 0.22 : 0.5, shine);
	if (inhabited) {
		float lit = textureGrad(lights, uv, wide, tall).r;
		EMISSION = LIGHTS * lit * lit * 1.6 * (1.0 - 0.8 * cover) * smoothstep(0.05, -0.12, day);
	}
}
