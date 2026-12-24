extends Control
## RadarPanel: the radar screen (specs/noyau/radar-mfd.md, sections 3.3 and 3.4). The vessel of
## the character at the centre, distance rings, the blips within the scale with their motion
## vector, and the labels of the nearest. Positions are kept as pairs of floats (64 bits): a
## two-dimensional vector holds 32 bits only, too coarse at 100 000 km.

const Texts := preload("res://scripts/texts.gd")
const SETTINGS := "res://data/radar.json"
## The period assumed before a second image gives one, in ms.
const FIRST_PERIOD_MS := 1000
const MARGIN := 24.0
const BLIP_RADIUS := 3.0
const COLOR_SCREEN := Color("#08130f")
const COLOR_RING := Color("#3f8f74")
const COLOR_BLIP := Color("#8ff0c8")
const COLOR_VECTOR := Color("#4fb08a")
const COLOR_OWN := Color("#f0e08f")
const COLOR_TEXT := Color("#b7e0cf")
const COLOR_CONVERGING := Color("#e8c070")
const COLOR_THREAT := Color("#ff6a4d")

var texts: Texts
## Scales offered, in km, and the one shown.
var scales: Array = []
var scale_index := 0
var labelled := 0
## What the labels show, each step adding to the one before: 0 nothing, then the registration,
## the class, the velocity vector (mfd-pilote.md, 3.6).
var labels := 1
## `on`, `off`, `unavailable`, `ended`, or empty before the first image.
var state := ""
## The blips of the last image: registration, class key, start and end of the move, and the
## vector (an empty array when none).
var blips: Array[Dictionary] = []
## Where each registration was in the last image, in metres.
var last_image := {}
var arrived_ms := -1
var duration_ms := FIRST_PERIOD_MS
var status := Label.new()
## When a contact is told as converging, from `radar.json`.
var watch: Dictionary = {}
## What `first_converging` found, and the attacker {registration, vessel_class, at}; empty when none.
var converging: Dictionary = {}
var threat: Dictionary = {}
## The registration of the vessel chosen, empty when there is none, and the answer to the order to
## join it: {text, refused}.
var chosen := ""
var answer: Dictionary = {}


func _init() -> void:
	clip_contents = true
	var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(SETTINGS))
	scales = settings["scales_km"]
	scale_index = scales.find(settings["start_km"])
	labelled = int(settings["labelled"])
	labels = int(settings["start_labels"])
	watch = settings["watch"]
	add_child(status)


func _ready() -> void:
	_show_status()


func set_scale_index(index: int) -> void:
	scale_index = clampi(index, 0, scales.size() - 1)
	_show_status()
	queue_redraw()


## The scale after the one shown; after the last, the first.
func next_scale() -> void:
	set_scale_index((scale_index + 1) % scales.size())


## One more thing on the labels; after the vector, nothing.
func next_labels() -> void:
	labels = (labels + 1) % 4
	queue_redraw()


func scale_m() -> float:
	return float(scales[scale_index]) * 1000.0


## The vessels that can be chosen, nearest first, whatever the scale: a mute one cannot.
func targets() -> Array[Dictionary]:
	var known: Array[Dictionary] = blips.filter(
			func(blip: Dictionary) -> bool: return not blip.registration.is_empty())
	known.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return _away(a) < _away(b))
	return known


## The vessel chosen as last seen, empty when the radar has lost it.
func target() -> Dictionary:
	for blip: Dictionary in blips:
		if not chosen.is_empty() and blip.registration == chosen:
			return blip
	return {}


## Chooses the next vessel farther away (1) or nearer (-1); first of all the nearest.
func choose(by: int) -> void:
	var known := targets()
	answer = {}
	if known.is_empty():
		return
	var at_now := known.find_custom(
			func(blip: Dictionary) -> bool: return blip.registration == chosen)
	chosen = known[posmod(at_now + by, known.size()) if at_now >= 0 else 0].registration
	queue_redraw()


## Metres from the vessel to where `blip` was last seen.
func _away(blip: Dictionary) -> float:
	return sqrt(blip.to[0] * blip.to[0] + blip.to[1] * blip.to[1])


## Takes a radar message received at `now_ms`; one that does not conform is skipped.
func receive(message: Dictionary, now_ms: int) -> bool:
	if not conforms(message):
		return false
	state = message["state"]
	if state != "on":
		blips.clear()
		last_image.clear()
		arrived_ms = -1
		_show_status()
		queue_redraw()
		return true
	var shown := {}
	for blip: Dictionary in blips:
		if not blip.registration.is_empty():
			shown[blip.registration] = at(blip, now_ms)
	var image := {}
	var next: Array[Dictionary] = []
	for raw: Dictionary in message["blips"]:
		var to := [float(raw["dx_m"]), float(raw["dy_m"])]
		var registration: String = raw["registration"]
		var vector := []
		if not registration.is_empty() and last_image.has(registration) \
				and not image.has(registration):
			vector = [to[0] - last_image[registration][0], to[1] - last_image[registration][1]]
		var from: Array = shown.get(registration, to) if not registration.is_empty() else to
		next.append({
			"registration": registration,
			"vessel_class": raw["vessel_class"],
			"band": raw.get("band", ""),
			"from": from,
			"to": to,
			"vector": vector,
		})
		if not registration.is_empty() and not image.has(registration):
			image[registration] = to
	duration_ms = maxi(now_ms - arrived_ms, 1) if arrived_ms >= 0 else FIRST_PERIOD_MS
	arrived_ms = now_ms
	blips = next
	last_image = image
	_show_status()
	queue_redraw()
	return true


## The agent has ended: nothing more will come.
func end() -> void:
	state = "ended"
	blips.clear()
	_show_status()
	queue_redraw()


## Where `blip` is shown at `now_ms`, in metres: on the straight line from its start to its end.
func at(blip: Dictionary, now_ms: int) -> Array:
	var t := clampf(float(now_ms - arrived_ms) / float(duration_ms), 0.0, 1.0)
	return [
		blip.from[0] + (blip.to[0] - blip.from[0]) * t,
		blip.from[1] + (blip.to[1] - blip.from[1]) * t,
	]


## The contact that will first pass close to the vessel if both keep their course, as {blip,
## distance_m, in_s}: where it will pass, and in how many real seconds. Empty when none does.
func first_converging(now_ms: int) -> Dictionary:
	var first := {}
	var close := float(watch.miss_km) * 1000.0
	for blip: Dictionary in blips:
		var p := at(blip, now_ms)
		var v := [(blip.to[0] - blip.from[0]) / duration_ms, (blip.to[1] - blip.from[1]) / duration_ms]
		var speed2: float = v[0] * v[0] + v[1] * v[1]
		if speed2 <= 0.0 or p[0] * p[0] + p[1] * p[1] <= close * close:
			continue
		var in_ms: float = -(p[0] * v[0] + p[1] * v[1]) / speed2
		if in_ms <= 0.0 or in_ms > float(watch.within_s) * 1000.0:
			continue
		var x: float = p[0] + v[0] * in_ms
		var y: float = p[1] + v[1] * in_ms
		var miss := sqrt(x * x + y * y)
		if miss <= close and (first.is_empty() or in_ms / 1000.0 < first.in_s):
			first = {"blip": blip, "distance_m": miss, "in_s": in_ms / 1000.0}
	return first


## What a frame shows at `now_ms`: the blips within the scale, nearest first, with their shown
## position, vector and, for the nearest, their label.
func frame(now_ms: int) -> Array[Dictionary]:
	var limit := scale_m()
	var seen: Array[Dictionary] = []
	for blip: Dictionary in blips:
		# The attacker is drawn where it attacks from.
		if not threat.is_empty() and blip.registration == threat.registration:
			continue
		var p := at(blip, now_ms)
		var distance := sqrt(p[0] * p[0] + p[1] * p[1])
		if distance <= limit:
			seen.append({"at": p, "distance": distance, "blip": blip})
	seen.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return a.distance < b.distance)
	var named := 0
	for item: Dictionary in seen:
		var blip: Dictionary = item.blip
		item["vector"] = blip.vector if labels >= 3 else []
		item["label"] = ""
		if labels >= 1 and named < labelled and not blip.registration.is_empty():
			item["label"] = blip.registration if labels == 1 else texts.text(
					"client.radar.label", {"class": texts.text(blip.vessel_class),
					"registration": blip.registration})
			named += 1
	return seen


func _process(_delta: float) -> void:
	if state == "on":
		queue_redraw()


func _draw() -> void:
	var centre := size / 2.0
	var radius := maxf(minf(size.x, size.y) / 2.0 - MARGIN, 1.0)
	var font := get_theme_default_font()
	draw_rect(Rect2(Vector2.ZERO, size), COLOR_SCREEN)
	for fraction: float in [0.25, 0.5, 1.0]:
		draw_arc(centre, radius * fraction, 0.0, TAU, 96, COLOR_RING, 1.0)
		draw_string(font, centre + Vector2(4.0, radius * fraction + 14.0),
				texts.text("client.radar.ring", {"km": _km(scales[scale_index] * fraction)}),
				HORIZONTAL_ALIGNMENT_LEFT, -1, 12, COLOR_TEXT)
	draw_colored_polygon(PackedVector2Array([centre + Vector2(0, -7), centre + Vector2(5, 5),
			centre + Vector2(-5, 5)]), COLOR_OWN)
	if state != "on":
		return
	var per_metre := radius / scale_m()
	for item: Dictionary in frame(Time.get_ticks_msec()):
		var point := centre + Vector2(item.at[0], -item.at[1]) * per_metre
		if not item.vector.is_empty():
			draw_line(point, point + Vector2(item.vector[0], -item.vector[1]) * per_metre,
					COLOR_VECTOR, 1.0)
		var coming: bool = not converging.is_empty() \
				and is_same(converging.blip, item.blip)
		draw_circle(point, BLIP_RADIUS, COLOR_CONVERGING if coming
				else COLOR_THREAT if item.blip.band != "" else COLOR_BLIP)
		if coming:
			draw_dashed_line(point, centre, COLOR_CONVERGING, 1.0)
		if not item.label.is_empty():
			draw_string(font, point + Vector2(6.0, -4.0), item.label,
					HORIZONTAL_ALIGNMENT_LEFT, -1, 12, COLOR_TEXT)
	_draw_target(centre, radius, font)
	if not threat.is_empty():
		# Beyond the scale, the attacker stays on the rim in its direction.
		var way := Vector2(threat.at[0], -threat.at[1]) * per_metre
		var point := centre + way.limit_length(radius)
		draw_dashed_line(point, centre, COLOR_THREAT, 1.0)
		draw_circle(point, BLIP_RADIUS + 1.0, COLOR_THREAT)
		draw_string(font, point + Vector2(6.0, -4.0), threat.registration,
				HORIZONTAL_ALIGNMENT_LEFT, -1, 12, COLOR_THREAT)


## Frames the vessel chosen, on the rim in its direction when it is beyond the scale, and tells who
## it is.
func _draw_target(centre: Vector2, radius: float, font: Font) -> void:
	var known := target()
	if not known.is_empty():
		var p := at(known, Time.get_ticks_msec())
		var point := centre + (Vector2(p[0], -p[1]) * radius / scale_m()).limit_length(radius)
		draw_rect(Rect2(point - Vector2(8, 8), Vector2(16, 16)), COLOR_OWN, false, 1.5)
	var y := size.y - 10.0
	var lines := target_lines()
	for index in range(lines.size() - 1, -1, -1):
		draw_string(font, Vector2(8.0, y), lines[index][0], HORIZONTAL_ALIGNMENT_LEFT, size.x - 16.0,
				13, lines[index][1])
		y -= 17.0


## What is written of the vessel chosen, each [text, colour]: its class and registration, the
## pirates it is reported to belong to, its distance, then the answer to the order to join it.
func target_lines() -> Array:
	var lines := []
	var known := target()
	if not known.is_empty():
		lines.append([texts.text("client.radar.target", {"vessel": texts.text("client.radar.label", {
				"class": texts.text(known.vessel_class), "registration": known.registration}),
				"km": _km(_away(known) / 1000.0)}), COLOR_OWN])
		if known.band != "":
			lines.append([texts.text("client.radar.band", {"band": known.band}), COLOR_THREAT])
	elif chosen != "":
		lines.append([texts.text("client.radar.lost", {"registration": chosen}), COLOR_TEXT])
	if not answer.is_empty():
		lines.append([answer.text, COLOR_THREAT if answer.refused else COLOR_BLIP])
	return lines


func _show_status() -> void:
	if texts == null:
		return
	match state:
		"off":
			status.text = texts.text("client.radar.off")
		"unavailable":
			status.text = texts.text("client.radar.unavailable")
		"ended":
			status.text = texts.text("client.radar.feed_ended")
		_:
			status.text = texts.text("client.radar.scale", {"km": _km(scales[scale_index])})


func _km(value: float) -> String:
	return String.num_int64(int(round(value)))


## Whether `message` is a radar message as `schemas/protocol/radar.schema.json` describes it.
static func conforms(message: Dictionary) -> bool:
	if message.size() != 4 or not message.has_all(["type", "tick", "state", "blips"]):
		return false
	if message["type"] != "radar" or not message["state"] in ["on", "off", "unavailable"]:
		return false
	var tick: Variant = message["tick"]
	if not (tick is int or tick is float) or tick < 0 or tick != floorf(tick):
		return false
	if not message["blips"] is Array or (message["state"] != "on" and not message["blips"].is_empty()):
		return false
	for blip: Variant in message["blips"]:
		if not blip is Dictionary or blip.size() != (5 if blip.has("band") else 4) \
				or not blip.has_all(["dx_m", "dy_m", "vessel_class", "registration"]):
			return false
		for field: String in ["dx_m", "dy_m"]:
			if not (blip[field] is int or blip[field] is float):
				return false
		if not blip["vessel_class"] is String or not blip["registration"] is String \
				or not blip.get("band", "") is String:
			return false
	return true
