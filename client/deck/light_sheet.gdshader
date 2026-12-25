shader_type canvas_item;
// One sheet of the light map (deck/light_map.gd): what the lamps bring at each point of the deck,
// without the ambient light, halved so that several lamps fit in a channel.

// False: the light, in colour. True: where it comes from, weighted by its strength and biased.
uniform bool directions = false;
uniform vec3 ambient = vec3(1.0);

void fragment() {
	// The modulation of the canvas multiplies this colour: it is divided out.
	COLOR = vec4(directions ? vec3(0.5, 0.5, 0.0) / ambient : vec3(0.0), 1.0);
}

void light() {
	vec3 brought = LIGHT_COLOR.rgb * LIGHT_ENERGY;
	if (directions) {
		vec3 way = LIGHT_DIRECTION * max(max(brought.r, brought.g), brought.b);
		LIGHT = vec4(way.xy * 0.25, way.z * 0.5, LIGHT_COLOR.a);
	} else {
		LIGHT = vec4(brought * 0.5, LIGHT_COLOR.a);
	}
}
