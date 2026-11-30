extends Control
## The bodies drawn at true size, one node each, farthest first. Each shows its
## surface through shaders/globe.gdshader.

const MapView := preload("res://scripts/map_view.gd")
const Globe := preload("res://scripts/globe.gd")
const SHADER := preload("res://shaders/globe.gdshader")

var state: RefCounted
## Images already loaded by path; null for one that cannot be read.
var _images := {}


func _init(map_state: RefCounted) -> void:
	state = map_state
	mouse_filter = Control.MOUSE_FILTER_IGNORE


## A body drawn at true size; stations and vessels keep their symbol.
static func is_body_disc(map_state: RefCounted, marker: Dictionary) -> bool:
	return marker.get("true_size", false) and map_state.model.bodies.has(marker.get("id", ""))


## Takes the markers of the view, front first.
func show_markers(markers: Array) -> void:
	var discs: Array = markers.filter(
			func(marker: Dictionary) -> bool: return is_body_disc(state, marker))
	discs.reverse()
	while get_child_count() < discs.size():
		var node := ColorRect.new()
		node.mouse_filter = Control.MOUSE_FILTER_IGNORE
		node.material = ShaderMaterial.new()
		node.material.shader = SHADER
		add_child(node)
	var view: Dictionary = MapView.camera(state, size)
	for index in get_child_count():
		var node: ColorRect = get_child(index)
		node.visible = index < discs.size()
		if node.visible:
			_fill(node, discs[index], view)


func _fill(node: ColorRect, marker: Dictionary, view: Dictionary) -> void:
	node.size = Vector2.ONE * marker.diameter
	node.position = marker.position - node.size / 2.0
	var found: Dictionary = Globe.disc(state, view, marker.id)
	var surface: Dictionary = state.surfaces.of(state.model, marker.id)
	var image: Texture2D = null if surface.kind == "plain" else _image(surface.path)
	var material: ShaderMaterial = node.material
	material.set_shader_parameter("local_to_body", Basis(
			_vector(found.frame[0]), _vector(found.frame[1]), _vector(found.frame[2])))
	material.set_shader_parameter("distance_radii", found.k)
	material.set_shader_parameter("sun", _vector(found.sun))
	material.set_shader_parameter("night", found.night)
	material.set_shader_parameter("textured", image != null)
	material.set_shader_parameter("surface", image)
	material.set_shader_parameter("plain_color",
			Color(state.settings.markers[marker.type].color))
	material.set_shader_parameter("centre_longitude",
			deg_to_rad(surface.centre_longitude_deg))
	# The level whose width matches the circumference shown on screen.
	var level := 0.0
	if image != null:
		level = maxf(0.0, log(image.get_width() / (PI * marker.diameter)) / log(2.0))
	material.set_shader_parameter("level", level)


func _image(path: String) -> Texture2D:
	if not _images.has(path):
		var image := Image.load_from_file(path)
		if image != null:
			image.generate_mipmaps()
		_images[path] = null if image == null else ImageTexture.create_from_image(image)
	return _images[path]


static func _vector(values: PackedFloat64Array) -> Vector3:
	return Vector3(values[0], values[1], values[2])
