extends Node
## Kenney's CC0 Sci-fi Sounds, kept in res://audio/kenney/ with the original license.

const FIRE := preload("res://audio/kenney/laserLarge_001.ogg")
const WALL := preload("res://audio/kenney/impactMetal_002.ogg")
const PERSON := preload("res://audio/kenney/explosionCrunch_000.ogg")

var _fire: AudioStreamPlayer
var _wall: AudioStreamPlayer
var _person: AudioStreamPlayer


func _ready() -> void:
	_fire = _player(FIRE)
	_wall = _player(WALL)
	_person = _player(PERSON)


func play_shot() -> void:
	_fire.volume_db = -2.0
	_fire.play()


## The sound follows the travelling projectile, at the same time as the visible impact.
func play_impact(kind: int, distance_m: float) -> void:
	var impact := _wall if kind == 1 else _person
	impact.volume_db = -8.0 - minf(distance_m * 1.2, 10.0)
	impact.play()


func _player(stream: AudioStream) -> AudioStreamPlayer:
	var player := AudioStreamPlayer.new()
	player.bus = &"Master"
	player.max_polyphony = 4
	player.stream = stream
	add_child(player)
	return player
