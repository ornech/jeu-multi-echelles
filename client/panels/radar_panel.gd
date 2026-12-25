extends Control
## RadarPanel: the radar screen (specs/noyau/radar-mfd.md, sections 3.3 to 3.5). The vessel of
## the character at the centre of a circle, the contacts within the scale around it,
## those whose course conflicts always, on its rim if need be. The other sub-page is the list of the
## contacts, the most dangerous first, and under it the vessel chosen, how it passes and what it takes
## to join it. A click chooses. It is drawn as the pages of the MFDs are: same square, same sizes of
## text, under the header the screen writes. Positions are kept as pairs of floats (64 bits): a two-dimensional vector holds 32 bits only, too coarse at 30 000 km.

## A contact came within the traffic distance.
signal traffic_entered

const Figures := preload("res://pilot/figures.gd")
const Texts := preload("res://scripts/texts.gd")
const Courses := preload("res://panels/courses.gd")
const Alarms := preload("res://pilot/alarms.gd")
const SETTINGS := "res://data/radar.json"
## The period assumed before a second image gives one, in ms.
const FIRST_PERIOD_MS := 1000
## The sub-pages: the circle, then the list and the vessel chosen.
const SUBS := ["circle", "target"]
## The drawing is laid out on the square of the MFD screen, then scaled to the control.
const SIDE := 600.0
const FONT_SIZE := 25
const TITLE_SIZE := 28
const MARGIN := 12.0
const CENTRE := Vector2(300.0, 344.0)
const RADIUS := 236.0
const LIST := Rect2(4.0, 56.0, 592.0, 152.0)
const ROW := 38.0
## How far from a contact a click still chooses it.
const REACH := 22.0
## The contacts the automatic scale shows when none is a danger nor chosen.
const SHOWN_AT_LEAST := 3
## The images a course is prolonged over at most, and the farthest passage told of the vessel chosen.
const IMAGES := 60.0
## A vessel joined is this close at most, in metres: both drift together.
const HELD_M := 50.0
const BLIP_RADIUS := 5.0
const COLOR_SCREEN := Color8(3, 8, 10)
const COLOR_RING := Color("#3f8f74")
const COLOR_BLIP := Color("#8ff0c8")
const COLOR_VECTOR := Color("#4fb08a")
const COLOR_OWN := Color("#f0e08f")
const COLOR_TEXT := Color("#b7e0cf")
const COLOR_CONVERGING := Color("#e8c070")
const COLOR_THREAT := Color("#ff6a4d")

var texts: Texts
## The sub-page shown.
var sub: String = SUBS[0]:
	set(name):
		sub = name
		queue_redraw()
## Scales offered, in km, and the one shown.
var scales: Array = []
var scale_index := 0
## Whether the scale follows what matters: the danger and the vessel chosen, else the nearest.
var automatic := true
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
## What the title line says: the scale, or why nothing is seen.
var status := ""
## The radar only listens: it shows the vessels whose transponder is on.
var passive := false:
	set(value):
		passive = value
		_show_status()
## The levels of alert, from `radar.json`.
var limits: Dictionary = {}
## World seconds per real second.
var time_rate := 1.0
## Near a station, where every course converges, no alert is given.
var quiet := false
## What `conflicts` found, and the attacker {registration, vessel_class, at, level}; empty when none.
var alerts: Array[Dictionary] = []
var threat: Dictionary = {}
## The stations near enough to be landmarks, each {name, from, to}, moved as the blips are.
var stations: Array[Dictionary] = []
## What it takes to join the vessel chosen: {duration_ms, fuel_kg, dry}; empty when it cannot be.
var meeting: Dictionary = {}
var font: Font
## The size of each text of the last image, and its box on the drawing.
var drawn := PackedStringArray()
var drawn_sizes := PackedInt32Array()
var drawn_boxes: Array[Rect2] = []
## The boxes of the names around the circle: none covers another.
var _taken: Array[Rect2] = []
## The circle around the vessel chosen, as `circle` of the MFD screen gives it; empty without one.
var circle: Dictionary = {}
## The vessel ours goes around: {registration, at}, `at` in metres from ours; empty without one. It
## is where the circle puts it, not one image late, and its course is no conflict.
var companion: Dictionary = {}
## The registration of the vessel chosen, empty when there is none, and the answer to the order to
## join it: {text, refused}.
var chosen := ""
var answer: Dictionary = {}
## The contacts that pass close, those known by name from the nearest, and those within the traffic
## distance: worked out once for each image.
var _passing: Array[Dictionary] = []
var _nearest: Array[Dictionary] = []
var _traffic := {}


func _init() -> void:
	clip_contents = true
	var settings: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(SETTINGS))
	scales = settings["scales_km"]
	scale_index = scales.find(settings["start_km"])
	labelled = int(settings["labelled"])
	labels = int(settings["start_labels"])
	limits = settings["alerts"]


func _ready() -> void:
	_show_status()


func set_scale_index(index: int) -> void:
	automatic = false
	_set_scale(clampi(index, 0, scales.size() - 1))


func _set_scale(index: int) -> void:
	scale_index = index
	_show_status()
	queue_redraw()


## The automatic scale, then each scale from the closest; after the last, the automatic one.
func next_scale() -> void:
	if automatic:
		set_scale_index(0)
	elif scale_index + 1 < scales.size():
		set_scale_index(scale_index + 1)
	else:
		automatic = true
		_follow_scale(Time.get_ticks_msec())
		_show_status()


## Takes the closest scale that shows what matters. It closes in only once well inside, so as not
## to hesitate between two.
func _follow_scale(now_ms: int) -> void:
	if not automatic or state != "on":
		return
	var needed := 0.0
	if not threat.is_empty():
		needed = Courses.away(threat.at)
	elif not alerts.is_empty():
		needed = float(alerts[0].distance_m)
	var known := target()
	if threat.is_empty() and not known.is_empty():
		needed = maxf(needed, Courses.away(at(known, now_ms)))
	if needed <= 0.0 and not _nearest.is_empty():
		needed = _away(_nearest[mini(SHOWN_AT_LEAST, _nearest.size()) - 1])
	if needed <= 0.0:
		return
	var wanted := scales.size() - 1
	for index in scales.size():
		var room := 0.8 if index < scale_index else 1.0
		if needed <= float(scales[index]) * 1000.0 * room:
			wanted = index
			break
	if wanted != scale_index:
		_set_scale(wanted)


## One more thing on the labels; after the vector, nothing.
func next_labels() -> void:
	labels = (labels + 1) % 4
	queue_redraw()


func scale_m() -> float:
	return float(scales[scale_index]) * 1000.0


## The vessels that can be chosen: those on a conflicting course, the most pressing first, then the
## others from the nearest. A scale set by hand leaves out those beyond it, but for the one chosen;
## the automatic one follows the choice. A mute one cannot be chosen.
func targets() -> Array[Dictionary]:
	var known: Array[Dictionary] = []
	for alert: Dictionary in alerts:
		known.append(alert.blip)
	for blip: Dictionary in _nearest:
		if level_of(blip) == 0 and (automatic or _away(blip) <= scale_m()
				or blip.registration == chosen):
			known.append(blip)
	return known


## The level of alert of `blip`, 0 when its course does not conflict.
func level_of(blip: Dictionary) -> int:
	for alert: Dictionary in alerts:
		if alert.blip.registration == blip.registration:
			return alert.level
	return 0


## The level shown: that of the attacker or of the worst conflict, else traffic nearby.
func level() -> int:
	if not threat.is_empty():
		return threat.level
	var worst := Alarms.TRAFFIC if not _traffic.is_empty() and not quiet else 0
	for alert: Dictionary in alerts:
		worst = maxi(worst, alert.level)
	return worst


## The nearest contact within the traffic distance: {registration, distance_m}; empty without one.
func traffic() -> Dictionary:
	for blip: Dictionary in _nearest:
		if _traffic.has(blip.registration):
			return {"registration": blip.registration,
					"distance_m": Courses.away(at(blip, Time.get_ticks_msec()))}
	return {}


## The vessel chosen as last seen, empty when the radar has lost it.
func target() -> Dictionary:
	for blip: Dictionary in blips:
		if not chosen.is_empty() and blip.registration == chosen:
			return blip
	return {}


## Chooses the next vessel of the list (1) or the one before (-1); first of all the first.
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
	return Courses.away(blip.to)


## Takes a radar message received at `now_ms`; one that does not conform is skipped.
func receive(message: Dictionary, now_ms: int) -> bool:
	if not conforms(message):
		return false
	state = message["state"]
	if state != "on":
		blips.clear()
		last_image.clear()
		_sort_out(true)
		arrived_ms = -1
		_show_status()
		queue_redraw()
		return true
	var opening := arrived_ms < 0
	var shown := {}
	var vectors := {}
	for blip: Dictionary in blips:
		if not blip.registration.is_empty():
			shown[blip.registration] = at(blip, now_ms)
			vectors[blip.registration] = blip.vector
	var image := {}
	var next: Array[Dictionary] = []
	for raw: Dictionary in message["blips"]:
		var to := [float(raw["dx_m"]), float(raw["dy_m"])]
		var registration: String = raw["registration"]
		var vector := []
		if not registration.is_empty() and last_image.has(registration) \
				and not image.has(registration):
			vector = [to[0] - last_image[registration][0], to[1] - last_image[registration][1]]
		var before: Array = vectors.get(registration, [])
		var bend := [0.0, 0.0]
		if not vector.is_empty() and not before.is_empty():
			bend = [vector[0] - before[0], vector[1] - before[1]]
		var from: Array = shown.get(registration, to) if not registration.is_empty() else to
		next.append({
			"registration": registration,
			"vessel_class": raw["vessel_class"],
			"band": raw.get("band", ""),
			"from": from,
			"to": to,
			"vector": vector,
			"bend": bend,
		})
		if not registration.is_empty() and not image.has(registration):
			image[registration] = to
	duration_ms = maxi(now_ms - arrived_ms, 1) if arrived_ms >= 0 else FIRST_PERIOD_MS
	arrived_ms = now_ms
	blips = next
	last_image = image
	_sort_out(opening)
	_show_status()
	queue_redraw()
	return true


## Vessels at exactly the same place, as those that wait at one station, make one contact: its
## `group` is their number, that of the others 0. It bears the name of the one chosen or gone around,
## else of the first by registration; pirates and mute ones stay apart.
func _group() -> void:
	var together := {}
	for blip: Dictionary in blips:
		blip["group"] = 1
		if blip.registration.is_empty() or blip.band != "":
			continue
		if not together.has(blip.to):
			together[blip.to] = []
		together[blip.to].append(blip)
	var singled := [companion.get("registration", ""), chosen]
	for members: Array in together.values():
		if members.size() < 2:
			continue
		var head: Dictionary = members[0]
		for blip: Dictionary in members:
			blip.group = 0
			var rank := singled.find(blip.registration)
			var best := singled.find(head.registration)
			if rank > best or rank == best and blip.registration < head.registration:
				head = blip
		head.group = members.size()


## Works out, once for each image, who passes close, who is near and who has just come near.
func _sort_out(opening: bool) -> void:
	_passing.clear()
	_group()
	var named := blips.filter(
			func(blip: Dictionary) -> bool: return not blip.registration.is_empty())
	_nearest = named.filter(func(blip: Dictionary) -> bool: return blip.group > 0)
	_nearest.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return _away(a) < _away(b))
	var last := minf(float(limits.within_s) * 1000.0 / duration_ms, IMAGES)
	var miss_m := float(limits.miss_km) * 1000.0
	var slow_m := float(limits.slow_m_s) * duration_ms / 1000.0 * time_rate
	var near := {}
	var entered := false
	for blip: Dictionary in named:
		var slow: bool = blip.vector.is_empty() or Courses.away(blip.vector) < slow_m
		if blip.registration == companion.get("registration", "") \
				or slow and _away(blip) <= HELD_M:
			continue
		# One that leaves is forgotten a little farther than where it came in.
		var known: bool = _traffic.has(blip.registration)
		if _away(blip) <= float(limits.traffic_km) * 1000.0 * (1.1 if known else 1.0):
			near[blip.registration] = true
			entered = entered or not known
		if slow or blip.group == 0 or not Courses.may_reach(blip, miss_m, last):
			continue
		var passage := Courses.closest(blip, -1.0, last)
		if passage.miss_m <= miss_m:
			_passing.append({"blip": blip, "n": passage.n, "miss_m": passage.miss_m})
	_traffic = near
	if entered and not opening and not quiet:
		traffic_entered.emit()


## The contacts that will pass too close if both keep their course, the most pressing first, each
## {blip, level, in_s, miss_m, distance_m}: in how many real seconds they pass, how far, and where
## they are now.
func conflicts(now_ms: int) -> Array[Dictionary]:
	var found: Array[Dictionary] = []
	if quiet or state != "on":
		return found
	for passage: Dictionary in _passing:
		var in_s := _until(float(passage.n), now_ms)
		if in_s <= 0.0 or in_s > float(limits.within_s):
			continue
		var distance := Courses.away(at(passage.blip, now_ms))
		var close: bool = distance <= float(limits.danger_km) * 1000.0 \
				or in_s <= float(limits.danger_s)
		found.append({"blip": passage.blip, "in_s": in_s, "miss_m": passage.miss_m,
				"distance_m": distance, "level": Alarms.DANGER if close else Alarms.CAUTION})
	found.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
			return a.level > b.level or a.level == b.level and a.in_s < b.in_s)
	return found


## The real seconds before the image `n` is shown: what is shown runs one image late.
func _until(n: float, now_ms: int) -> float:
	return (n - _shown(now_ms) + 1.0) * duration_ms / 1000.0


## How much of the move of the last image is shown, 0 to 1.
func _shown(now_ms: int) -> float:
	return clampf(float(now_ms - arrived_ms) / float(duration_ms), 0.0, 1.0)


## The agent has ended: nothing more will come.
func end() -> void:
	state = "ended"
	blips.clear()
	_sort_out(true)
	_show_status()
	queue_redraw()


## Takes the stations of the next image, each {name, at}: they move from where they were.
func take_stations(near: Array[Dictionary]) -> void:
	var before := {}
	for station: Dictionary in stations:
		before[station.name] = station.to
	stations.clear()
	for station: Dictionary in near:
		stations.append({"name": station.name, "to": station.at,
				"from": before.get(station.name, station.at)})


## Where `blip` is shown at `now_ms`, in metres: on the straight line from its start to its end.
func at(blip: Dictionary, now_ms: int) -> Array:
	if not companion.is_empty() and blip.get("registration", "") == companion.registration:
		return companion.at
	var t := _shown(now_ms)
	return [
		blip.from[0] + (blip.to[0] - blip.from[0]) * t,
		blip.from[1] + (blip.to[1] - blip.from[1]) * t,
	]


## What a frame shows at `now_ms`: the blips within the scale, nearest first, with their shown
## position, vector and, for the nearest, their label.
func frame(now_ms: int) -> Array[Dictionary]:
	var limit := scale_m()
	var seen: Array[Dictionary] = []
	for blip: Dictionary in blips:
		# The attacker is drawn where it attacks from.
		if blip.group == 0 or not threat.is_empty() and blip.registration == threat.registration:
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
			item["label"] = name_of(blip) if labels == 1 else texts.text(
					"client.radar.label", {"class": texts.text(blip.vessel_class),
					"registration": name_of(blip)})
			named += 1
	return seen


## The registration of `blip` and how many others are at the same place.
func name_of(blip: Dictionary) -> String:
	return blip.registration if blip.group < 2 else texts.text("client.radar.group",
			{"registration": blip.registration, "n": blip.group - 1})


func _process(_delta: float) -> void:
	if state == "on":
		_follow_scale(Time.get_ticks_msec())
		queue_redraw()


func _zoom() -> float:
	return maxf(minf(size.x, size.y), 1.0) / SIDE


func _origin() -> Vector2:
	return (size - Vector2(SIDE, SIDE) * _zoom()) / 2.0


## Where `metres` is drawn: on the rim, in its direction, when it is beyond the scale.
func spot(metres: Array) -> Vector2:
	var distance := Courses.away(metres)
	var out := minf(distance / scale_m(), 1.0) * RADIUS
	return CENTRE if distance <= 0.0 \
			else CENTRE + Vector2(metres[0] / distance, -metres[1] / distance) * out


func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseButton and event.pressed \
			and event.button_index == MOUSE_BUTTON_LEFT:
		pick((event.position - _origin()) / _zoom())
		accept_event()


## A click at `point` of the drawing chooses the vessel of the row or of the blip under it.
func pick(point: Vector2) -> void:
	if state != "on":
		return
	var found := ""
	if sub == "target":
		if not LIST.has_point(point):
			return
		var at_row := int((point.y - LIST.position.y) / ROW)
		var shown := rows()
		if at_row < shown.size():
			found = shown[at_row].registration
	else:
		var nearest := REACH
		for blip: Dictionary in targets():
			var metres := at(blip, Time.get_ticks_msec())
			if Courses.away(metres) > scale_m() and level_of(blip) == 0:
				continue
			var apart := point.distance_to(spot(metres))
			if apart < nearest:
				nearest = apart
				found = blip.registration
	if not found.is_empty():
		chosen = found
		answer = {}
		queue_redraw()


## The contacts the list shows, as many as it holds, the vessel chosen always among them.
func rows() -> Array[Dictionary]:
	var known := targets()
	var room := int(LIST.size.y / ROW)
	var at_now := known.find_custom(
			func(blip: Dictionary) -> bool: return blip.registration == chosen)
	var first := maxi(at_now - room + 1, 0)
	return known.slice(first, first + room)


static func level_colour(of: int) -> Color:
	return COLOR_THREAT if of >= Alarms.DANGER else COLOR_CONVERGING if of == Alarms.CAUTION \
			else COLOR_BLIP


func _draw() -> void:
	if font == null:
		font = get_theme_default_font()
	drawn.clear()
	drawn_sizes.clear()
	drawn_boxes.clear()
	_taken.clear()
	draw_set_transform(_origin(), 0.0, Vector2(_zoom(), _zoom()))
	draw_rect(Rect2(0.0, 48.0, SIDE, SIDE - 48.0), COLOR_SCREEN)
	if state != "on" or sub == "circle":
		_say(Vector2(MARGIN, 80.0), status, COLOR_TEXT if state in ["", "on"] else COLOR_CONVERGING,
				TITLE_SIZE)
	if state != "on" and state != "":
		return
	if sub == "circle":
		_draw_circle_page(Time.get_ticks_msec())
	elif state == "on":
		_draw_list(Time.get_ticks_msec())
		_draw_target()


func _draw_circle_page(now: int) -> void:
	for fraction: float in [0.25, 0.5, 1.0]:
		draw_arc(CENTRE, RADIUS * fraction, 0.0, TAU, 96, COLOR_RING, 1.5, true)
	var half := texts.text("client.radar.ring", {"km": Figures.whole(scales[scale_index] * 0.5)})
	_name(CENTRE + Vector2(-_width(half) / 2.0, RADIUS * 0.5 - 6.0), half, Color(COLOR_TEXT, 0.9))
	draw_colored_polygon(PackedVector2Array([CENTRE + Vector2(0, -12), CENTRE + Vector2(9, 9),
			CENTRE + Vector2(-9, 9)]), COLOR_OWN)
	_taken.append(Rect2(CENTRE - Vector2(12, 12), Vector2(24, 24)))
	if state != "on":
		return
	for alert: Dictionary in alerts:
		_draw_course(alert.blip, now, level_colour(alert.level))
	if not target().is_empty() and level_of(target()) == 0:
		_draw_course(target(), now, Color(COLOR_OWN, 0.7))
	_draw_threat()
	_draw_contacts(now)
	_draw_stations(now)
	if not target().is_empty():
		var far := Figures.kilometres(texts, Courses.away(at(target(), now)))
		_say(Vector2(SIDE - MARGIN - _width(far), 80.0), far, COLOR_OWN)


func _say(at_point: Vector2, words: String, colour: Color, height := FONT_SIZE) -> void:
	drawn.append(words)
	drawn_sizes.append(height)
	drawn_boxes.append(Rect2(at_point.x, at_point.y - height, _width(words, height), height))
	draw_string(font, at_point, words, HORIZONTAL_ALIGNMENT_LEFT, -1, height, colour,
			TextServer.JUSTIFICATION_NONE, TextServer.DIRECTION_AUTO, TextServer.ORIENTATION_HORIZONTAL,
			_zoom())


## Writes a name of the circle where it covers no other and stays on the screen; else not at all.
func _name(at_point: Vector2, words: String, colour: Color) -> void:
	var room := _width(words)
	var left := at_point.x if at_point.x + room <= SIDE - MARGIN else at_point.x - room - 24.0
	var box := Rect2(left, at_point.y - FONT_SIZE, room, FONT_SIZE + 4.0)
	if left < MARGIN or box.position.y < 86.0 or box.end.y > SIDE:
		return
	for other: Rect2 in _taken:
		if box.intersects(other):
			return
	_taken.append(box)
	_say(Vector2(left, at_point.y), words, colour)


## The stations around, as landmarks.
func _draw_stations(now_ms: int) -> void:
	for station: Dictionary in stations:
		var metres := at(station, now_ms)
		if Courses.away(metres) > scale_m():
			continue
		var point := spot(metres)
		draw_rect(Rect2(point - Vector2(6, 6), Vector2(12, 12)), COLOR_RING, false, 2.0)
		_name(point + Vector2(12, 22), station.name, COLOR_RING)


func _draw_contacts(now_ms: int) -> void:
	for item: Dictionary in frame(now_ms):
		var point := spot(item.at)
		if not item.vector.is_empty():
			draw_line(point, spot([item.at[0] + item.vector[0], item.at[1] + item.vector[1]]),
					COLOR_VECTOR, 2.0)
		var danger := level_of(item.blip)
		draw_circle(point, BLIP_RADIUS + (2.5 if danger > 0 else 0.0), level_colour(danger)
				if danger > 0 or item.blip.band == "" else COLOR_THREAT)
		if not item.label.is_empty():
			_name(point + Vector2(12.0, -6.0), item.label, level_colour(danger) if danger > 0
					else COLOR_OWN if item.blip.registration == chosen else COLOR_TEXT)
	# Beyond the scale, only a danger has a mark on the rim, in its direction.
	for alert: Dictionary in alerts:
		var metres := at(alert.blip, now_ms)
		if Courses.away(metres) > scale_m():
			var point := spot(metres)
			draw_line(point, point + (point - CENTRE).normalized() * 16.0,
					level_colour(alert.level), 5.0)
	if not target().is_empty() and Courses.away(at(target(), now_ms)) <= scale_m():
		draw_rect(Rect2(spot(at(target(), now_ms)) - Vector2(13, 13), Vector2(26, 26)), COLOR_OWN,
				false, 2.5)


## The way `blip` will go beside the vessel until it is the closest, and a cross there.
func _draw_course(blip: Dictionary, now_ms: int, colour: Color) -> void:
	if blip.vector.is_empty() or Courses.away(blip.vector) == 0.0:
		return
	var from := _shown(now_ms) - 1.0
	var passage := Courses.closest(blip, from, from + IMAGES)
	if passage.n <= from:
		return
	var before := at(blip, now_ms)
	for step in range(1, 25):
		var next := Courses.place(blip, lerpf(from, passage.n, step / 24.0))
		if Courses.away(before) <= scale_m() and Courses.away(next) <= scale_m() and step % 2 == 1:
			draw_line(spot(before), spot(next), colour, 2.5, true)
		before = next
	if passage.miss_m <= scale_m():
		var cross := spot(before)
		for arm: Vector2 in [Vector2(7, 7), Vector2(7, -7)]:
			draw_line(cross - arm, cross + arm, colour, 2.5, true)


func _draw_threat() -> void:
	if threat.is_empty():
		return
	# Beyond the scale, the attacker stays on the rim in its direction.
	var point := spot(threat.at)
	var colour := level_colour(threat.level)
	draw_dashed_line(point, CENTRE, colour, 2.0, 6.0)
	draw_circle(point, BLIP_RADIUS + 3.0, colour)
	_name(point + Vector2(14.0, -6.0), threat.registration, colour)


func _draw_list(now_ms: int) -> void:
	var y := LIST.position.y
	for blip: Dictionary in rows():
		var danger := level_of(blip)
		var colour := level_colour(danger) if danger > 0 \
				else COLOR_THREAT if blip.band != "" else COLOR_TEXT
		if blip.registration == chosen:
			draw_rect(Rect2(LIST.position.x, y, LIST.size.x, ROW - 2.0), Color(COLOR_OWN, 0.22))
		if danger > 0:
			_say(Vector2(MARGIN, y + 27.0), "!", colour)
		_say(Vector2(MARGIN + 20.0, y + 27.0), name_of(blip), colour)
		var far := Figures.kilometres(texts, Courses.away(at(blip, now_ms)))
		_say(Vector2(SIDE - MARGIN - _width(far), y + 27.0), far, colour)
		y += ROW


func _draw_target() -> void:
	draw_line(Vector2(0.0, LIST.end.y + 4.0), Vector2(SIDE, LIST.end.y + 4.0), COLOR_RING, 2.0)
	var y := LIST.end.y + 36.0
	for row: Array in target_cells():
		for cell: Array in row:
			_say(Vector2(MARGIN, y), cell[0], Color(COLOR_TEXT, 0.9))
			var value := str(cell[1])
			while _width(value) > SIDE - 3.0 * MARGIN - _width(cell[0]):
				value = value.left(-2) + "…"
			_say(Vector2(SIDE - MARGIN - _width(value), y), value, cell[2])
			y += ROW


func _width(words: String, height := FONT_SIZE) -> float:
	return font.get_string_size(words, HORIZONTAL_ALIGNMENT_LEFT, -1, height).x


## What is written of the vessel chosen, in rows of cells [name of the parameter, value, colour]:
## who it is; how far, how fast it comes closer (a negative speed) or goes away and how it passes;
## what it takes to join it, or the refusal of the order. Alongside or around it, the circle, its
## thrust and what it burns instead.
func target_cells() -> Array:
	var known := target()
	if known.is_empty():
		return [[_cell("target", "—" if chosen == "" else chosen, COLOR_TEXT)] + ([] if chosen == ""
				else [_cell("state", texts.text("client.radar.lost"), COLOR_THREAT)])]
	var now := Time.get_ticks_msec()
	var who := [_cell("target", known.registration, COLOR_OWN),
			_cell("class", texts.text(known.vessel_class), COLOR_TEXT)]
	if known.group > 1:
		who.append(_cell("group", str(known.group), COLOR_TEXT))
	if known.band != "":
		who.append(_cell("band", known.band, COLOR_THREAT))
	var rows := [who, _course_cells(known, now) if circle.is_empty() else [
			_cell("circle", Figures.kilometres(texts, circle.radius_m),
					COLOR_TEXT),
			_cell("lap", _span(circle.lap_ms), COLOR_TEXT),
			_cell("thrust", _unit("m_s2", Figures.decimal(circle.thrust_m_s2, 2)),
					COLOR_TEXT if circle.get("possible", true) else COLOR_THREAT)]]
	if answer.get("refused", false):
		rows.append([_cell("order", answer.text, COLOR_THREAT)])
	elif not circle.is_empty():
		rows.append([_cell("flow", _unit("kg_h", Figures.whole(circle.flow_kg_h)), COLOR_TEXT),
				_cell("left", _span(circle.left_ms), COLOR_TEXT)])
	elif not meeting.is_empty():
		rows.append([_cell("meeting", _span(meeting.duration_ms), COLOR_TEXT),
				_cell("fuel", Figures.mass(texts, meeting.fuel_kg),
				COLOR_THREAT if meeting.dry else COLOR_TEXT)])
	return rows


func _cell(parameter: String, value: String, colour: Color) -> Array:
	return [texts.text("client.radar.name." + parameter), value, colour]


func _unit(unit: String, value: String) -> String:
	return texts.text("client.alert." + unit, {"v": value})


## Where the vessel chosen is and how it moves; its passage only when it comes closer.
func _course_cells(known: Dictionary, now_ms: int) -> Array:
	var metres := at(known, now_ms)
	var distance := maxf(Courses.away(metres), 1.0)
	var colour := level_colour(level_of(known)) if level_of(known) > 0 else COLOR_TEXT
	var cells := [_cell("distance", Figures.kilometres(texts, distance), colour)]
	if known.vector.is_empty():
		return cells
	var parting: float = (metres[0] * known.vector[0] + metres[1] * known.vector[1]) / distance \
			/ (duration_ms / 1000.0 * time_rate)
	var speed := snappedf(parting / 1000.0, 0.1)
	cells.append(_cell("speed", _unit("km_s", Figures.decimal(speed, 1, true)), colour))
	var from := _shown(now_ms) - 1.0
	var passage := Courses.closest(known, from, from + IMAGES)
	if parting < 0.0 and passage.n < from + IMAGES - 0.5:
		cells.append(_cell("pass", Figures.kilometres(texts, passage.miss_m), colour))
		cells.append(_cell("time", _unit("s", str(ceili(_until(passage.n, now_ms)))), colour))
	return cells


func _show_status() -> void:
	if texts == null:
		return
	match state:
		"off":
			status = texts.text("client.radar.off")
		"unavailable":
			status = texts.text("client.radar.unavailable")
		"ended":
			status = texts.text("client.radar.feed_ended")
		_:
			status = texts.text("client.radar.passive") if passive \
					else texts.text("client.radar.scale_auto" if automatic
					else "client.radar.scale", {"km": Figures.whole(scales[scale_index])})


## World time as the other pages write it.
static func _span(length_ms: float) -> String:
	var seconds := ceili(length_ms / 1000.0)
	return "%02d:%02d:%02d" % [seconds / 3600, seconds / 60 % 60, seconds % 60]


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
