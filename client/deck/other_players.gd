extends Node2D
## OtherPlayers: the characters of the other players, drawn on the deck where their own games show
## them. Each game tells its character's place a few times a second; between two words the
## character walks there. Without a word, it stands where the server last knew it.

const Avatar := preload("res://deck/avatar.gd")
const Bubble := preload("res://deck/bubble.gd")

## Seconds without a word after which the server's knowledge of the place prevails.
const SILENCE_S := 5.0
## Beyond this distance a character is put at its place instead of walking to it.
const WALK_AT_MOST_M := 3.0
## A character lagging behind its place hurries by this factor, so as never to fall further back.
const HURRY := 1.3
const NAME_LIFT_PX := 34.0
const SUIT := Color("3f6f8f")

var _px: float
var _walk_speed: float
var _bubble_look: Dictionary
var _people := {}


func _init(px: float, walk_speed: float, bubble_look: Dictionary) -> void:
	_px = px
	_walk_speed = walk_speed
	_bubble_look = bubble_look


## The players the server names, `{name: point in metres}`: those it no longer names and who say
## nothing are gone. A point that is not finite is a place this deck does not draw.
func sync(known: Dictionary) -> void:
	for name: String in known:
		if not _people.has(name):
			_people[name] = {"target": Vector2.INF, "silence": INF}
		var person: Dictionary = _people[name]
		if float(person.silence) > SILENCE_S:
			person.target = known[name]
			person["moving"] = false
	for name: String in _people.keys():
		if not known.has(name) and float(_people[name].silence) > SILENCE_S:
			_forget(name)


## What the game of `name` tells of its character, `at` in metres on this deck (not finite when
## out of sight).
func place(name: String, at: Vector2, told: Dictionary) -> void:
	if not _people.has(name):
		_people[name] = {}
	var person: Dictionary = _people[name]
	person["target"] = at
	person["silence"] = 0.0
	person["container"] = int(told.get("carrying", -1))
	var shown := _avatar_of(name)
	var facing: Array = told.get("facing", [])
	if facing.size() == 2:
		person["facing"] = Vector2(float(facing[0]), float(facing[1]))
	shown.pistol_drawn = bool(told.get("armed", false))
	shown.seated = bool(told.get("seated", false))
	shown.knocked_out = bool(told.get("down", false))
	shown.wear_uniform(str(told.get("uniform", "")), str(told.get("uniform_type", "")))


## Shows what `name` says over its character; false when it is not in sight.
func say(name: String, words: String) -> bool:
	if not in_sight(name):
		return false
	var person: Dictionary = _people[name]
	if person.get("bubble") == null:
		person["bubble"] = Bubble.new(_bubble_look)
		add_child(person.bubble)
	person.bubble.text = words
	person.bubble.left = Bubble.seconds_for(words, _bubble_look)
	_follow_labels(person)
	return true


func in_sight(name: String) -> bool:
	return _people.has(name) and _people[name].get("avatar") != null \
			and _people[name].avatar.visible


func position_of(name: String) -> Vector2:
	return _people[name].avatar.position / _px if in_sight(name) else Vector2.INF


## The player in sight nearest `at`, within `reach` metres; "" when there is none.
func nearest(at: Vector2, reach: float) -> String:
	var found := ""
	for name: String in _people:
		var apart := position_of(name).distance_to(at)
		if apart <= reach:
			reach = apart
			found = name
	return found


## Where the players in sight stand, in metres.
func standing_points() -> PackedVector2Array:
	var points := PackedVector2Array()
	for name: String in _people:
		if in_sight(name):
			points.append(position_of(name))
	return points


## The containers in the hands of the players in sight: `{"container", "at", "facing"}`, in metres.
func loaded() -> Array[Dictionary]:
	var found: Array[Dictionary] = []
	for name: String in _people:
		if int(_people[name].get("container", -1)) >= 0 and in_sight(name):
			found.append({"container": int(_people[name].container), "at": position_of(name),
					"facing": _people[name].avatar.facing})
	return found


## Whether one of them carries this container.
func carries(container: int) -> bool:
	return loaded().any(func(hands: Dictionary) -> bool: return hands.container == container)


func anyone_in(area: Rect2) -> bool:
	for name: String in _people:
		if in_sight(name) and area.has_point(position_of(name)):
			return true
	return false


func advance(delta: float) -> void:
	for name: String in _people:
		var person: Dictionary = _people[name]
		person.silence = float(person.silence) + delta
		var target: Vector2 = person.target
		var shown := _avatar_of(name)
		var was_hidden := not shown.visible
		shown.visible = target.is_finite()
		if shown.visible:
			var goal := target * _px
			var apart := shown.position.distance_to(goal)
			var heading := Vector2.ZERO
			if was_hidden or apart > WALK_AT_MOST_M * _px:
				shown.position = goal
			elif apart > 0.5:
				heading = shown.position.direction_to(goal)
				shown.position = shown.position.move_toward(goal,
						_walk_speed * HURRY * _px * delta)
			shown.advance(delta, heading)
		var bubble: Bubble = person.get("bubble")
		if bubble != null:
			bubble.left -= delta
			if bubble.left <= 0.0:
				bubble.queue_free()
				person.bubble = null
		_follow_labels(person)


func _follow_labels(person: Dictionary) -> void:
	var shown: Avatar = person.avatar
	var tag: Label = person.tag
	tag.visible = shown.visible
	tag.position = shown.position + Vector2(-tag.size.x / 2.0, NAME_LIFT_PX)
	if person.get("bubble") != null:
		person.bubble.visible = shown.visible
		person.bubble.position = shown.position - Vector2(0, float(_bubble_look.lift))


func _avatar_of(name: String) -> Avatar:
	var person: Dictionary = _people[name]
	if person.get("avatar") != null:
		return person.avatar
	var shown := Avatar.new()
	# The same plane as the rest of the crew: above the doors and the walls' hatches.
	shown.z_index = 9
	shown.light_mask = 2
	shown.suit = SUIT
	shown.accent = SUIT.lightened(0.25)
	shown.visible = false
	add_child(shown)
	person["avatar"] = shown
	var tag := Label.new()
	tag.text = name
	tag.z_index = 10
	tag.add_theme_font_size_override("font_size", 16)
	tag.add_theme_color_override("font_outline_color", Color.BLACK)
	tag.add_theme_constant_override("outline_size", 5)
	tag.visible = false
	add_child(tag)
	person["tag"] = tag
	return shown


func _forget(name: String) -> void:
	for part: String in ["avatar", "tag", "bubble"]:
		var node: Node = _people[name].get(part)
		if node != null:
			node.queue_free()
	_people.erase(name)
