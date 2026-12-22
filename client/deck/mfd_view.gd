extends Control
## A single MFD page on a specialized post (specs/noyau/bord-du-vaisseau.md, 3.4): the screen of a
## piece of furniture that declares `screen = "mfd"` and names its `page`. Display only, read-only:
## every value comes from the pushed messages, and E or Échap closes it. The bridge console keeps
## the full pilot view; this is the plain screen of an engineering or data station.

signal closed

const MfdScreen := preload("res://pilot/mfd/mfd_screen.gd")
const BACK := Color("0a1017")

var screen := MfdScreen.new()
var texts: RefCounted
var _back := ColorRect.new()
var _hint := Label.new()


func _init(catalogue: RefCounted) -> void:
	texts = catalogue
	mouse_filter = Control.MOUSE_FILTER_STOP
	_back.color = BACK
	add_child(_back)
	screen.clip_contents = true
	screen.texts = texts
	add_child(screen)
	_hint.text = texts.text("client.aboard.close_screens")
	_hint.add_theme_color_override("font_color", Color("#7f9aab"))
	add_child(_hint)
	hide()


## Shows `page` alone, fed by `sky` and `settings`; false when the client has no such page.
func show_page(page: String, sky: Variant, settings: Dictionary, subject := "") -> bool:
	if not MfdScreen.PAGES.has(page):
		return false
	screen.page = page
	screen.sky = sky
	sky.route_settings = settings.get("route", {})
	screen.settings = settings
	screen.subject = subject
	screen.queue_redraw()
	visible = true
	_lay_out()
	return true


## Closes the screen; the aboard view is given back its keys by the caller.
func close() -> void:
	if not visible:
		return
	hide()
	closed.emit()


func _notification(what: int) -> void:
	if what == NOTIFICATION_RESIZED:
		_lay_out()


func _lay_out() -> void:
	_back.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	var side := maxf(minf(size.x, size.y) * 0.82, 40.0)
	screen.position = (size - Vector2(side, side)) * 0.5
	screen.size = Vector2(side, side)
	_hint.position = Vector2(16.0, size.y - 28.0)


func _unhandled_input(event: InputEvent) -> void:
	if not visible or not event is InputEventKey or not event.pressed or event.echo:
		return
	var code: Key = event.physical_keycode if event.physical_keycode != 0 else event.keycode
	if code == KEY_E or code == KEY_ESCAPE:
		close()
		get_viewport().set_input_as_handled()
