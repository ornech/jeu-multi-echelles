extends RefCounted
## The places of the crew in a room by activity (specs/noyau/marche-de-l-equipage.md, 3.3): free
## points along the edges of the furniture of the genres the settings give for the activity.

const DeckPlan := preload("res://deck/deck_plan.gd")

var plan: DeckPlan
var settings: Dictionary
var _all_open := []
var _placements := {}


func _init(deck: DeckPlan, places: Dictionary) -> void:
	plan = deck
	settings = places
	_all_open.resize(plan.doors.size())
	_all_open.fill(1.0)


## The places of `activity` in `room`: those of the first genre of its list present there.
func of(room: String, activity: String) -> Array:
	for genre: String in settings.by_activity.get(activity, []):
		var found := of_genre(room, genre)
		if not found.is_empty():
			return found
	return []


## Every place in `room` of every genre of the list of `activity`.
func all_of(room: String, activity: String) -> Array:
	var found := []
	for genre: String in settings.by_activity.get(activity, []):
		found.append_array(of_genre(room, genre))
	return found


## Candidate places depend on geometry and activity, not on the next server tick.
func placements(room: String, activity: String) -> Array:
	if not _placements.has(room):
		_placements[room] = {}
	if not _placements[room].has(activity):
		var found := of(room, activity)
		var centre := plan.centre_of(room)
		for ring in range(1, 8):
			found.append_array(floor_near(room, centre, float(settings.spacing) * ring))
		_placements[room][activity] = found
	return _placements[room][activity]


## The places along the furniture of `genre` in `room`: the centre of a piece one walks on,
## otherwise points spaced along each edge facing free floor.
func of_genre(room: String, genre: String) -> Array:
	var found := []
	for prop: Dictionary in plan.props:
		if prop.piece != room or prop.kind != genre:
			continue
		var rect: Rect2 = prop.rect
		if not prop.solid:
			_keep(found, room, rect.get_center())
			continue
		var step := DeckPlan.RADIUS + float(settings.step)
		var grown := rect.grow(step)
		var corners := [grown.position, Vector2(grown.end.x, grown.position.y), grown.end,
				Vector2(grown.position.x, grown.end.y)]
		for side in 4:
			var a: Vector2 = corners[side]
			var b: Vector2 = corners[(side + 1) % 4]
			var length := a.distance_to(b) - 2.0 * step
			var count := maxi(1, floori(length / float(settings.spacing)) + 1)
			for k in count:
				var t := 0.5 if count == 1 else step / a.distance_to(b) + (1.0 - 2.0 * step / a.distance_to(b)) * k / (count - 1)
				_keep(found, room, a.lerp(b, t))
	return found


## Free floor points of `room` within `radius` of `around`.
func floor_near(room: String, around: Vector2, radius: float) -> Array:
	var found := []
	for k in 8:
		_keep(found, room, around + Vector2.from_angle(TAU * k / 8) * radius)
	return found


func _keep(found: Array, room: String, point: Vector2) -> void:
	if plan.piece_at(point).get("piece") == room and plan.is_free(point, _all_open):
		found.append(point)


## The way from `point` to the nearest solid furniture of `room` within the reach of the settings
## (3.10), or zero when there is none.
func face(room: String, point: Vector2) -> Vector2:
	var best := float(settings.face_reach)
	var way := Vector2.ZERO
	for prop: Dictionary in plan.props:
		if prop.piece != room or not prop.solid:
			continue
		var rect: Rect2 = prop.rect
		var nearest := point.clamp(rect.position, rect.end)
		var apart := point.distance_to(nearest)
		if apart > 0.0 and apart < best:
			best = apart
			way = (nearest - point) / apart
	return way
