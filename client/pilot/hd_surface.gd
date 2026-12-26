extends RefCounted
## The high-definition surface of the body the vessel is close to (specs/noyau/carte-textures.md,
## 3.3): read, scaled down in mipmaps and compressed on another thread while the light surface
## stays shown, and let go once the vessel is far. One body at a time.

## The distance to the centre of a body, in radii, under which its surface is loaded.
var near_radii: float
## The distance past which it is let go: farther, so that a vessel around the first one does not
## load again and again.
var far_radii: float
## The body whose surface is held or being read, empty without one, and that surface once ready.
var key := ""
var texture: ImageTexture
## The slopes of its heights, as fine, null without them.
var slopes: ImageTexture
var _task := -1
## Written by the thread, read once its task is over.
var _read: Dictionary = {}


func _init(display: Dictionary) -> void:
	near_radii = float(display.near_radii)
	far_radii = float(display.far_radii)


## Follows the vessel: `distances` gives the bodies around, in radii from their centres, and
## `files` the high-definition files of those that have some: the surface, then the slopes of its
## heights, empty without them. True when the surface held changed.
func follow(distances: Dictionary, files: Dictionary) -> bool:
	if _task >= 0:
		if not WorkerThreadPool.is_task_completed(_task):
			return false
		_finish()
		if _read.has("image"):
			texture = ImageTexture.create_from_image(_read.image)
		if _read.has("slopes"):
			slopes = ImageTexture.create_from_image(_read.slopes)
		_read.clear()
		return texture != null
	var nearest := ""
	for body: String in files:
		if distances.get(body, INF) < distances.get(nearest, near_radii):
			nearest = body
	if key != "" and (distances.get(key, INF) > far_radii or nearest not in ["", key]):
		var held := texture != null
		key = ""
		texture = null
		slopes = null
		return held
	if key == "" and nearest != "":
		key = nearest
		_task = WorkerThreadPool.add_task(_load.bind(files[nearest], _read), false, "hd surface")
	return false


static func _load(paths: PackedStringArray, read: Dictionary) -> void:
	_compress(paths[0], "image", Image.COMPRESS_SOURCE_SRGB, read)
	if paths[1] != "" and read.has("image"):
		_compress(paths[1], "slopes", Image.COMPRESS_SOURCE_NORMAL, read)


static func _compress(path: String, as_key: String, source: Image.CompressSource,
		read: Dictionary) -> void:
	var image := Image.load_from_file(path)
	if image == null:
		return
	image.generate_mipmaps()
	# About a third of the memory; an uncompressed image does as well where it cannot be done.
	# By the processor: from another thread, the compression by the graphics card ends the client
	# (compress_with_gpu in project.godot).
	image.compress(Image.COMPRESS_S3TC, source)
	read[as_key] = image


func _finish() -> void:
	WorkerThreadPool.wait_for_task_completion(_task)
	_task = -1


func _notification(what: int) -> void:
	if what == NOTIFICATION_PREDELETE and _task >= 0:
		WorkerThreadPool.wait_for_task_completion(_task)
