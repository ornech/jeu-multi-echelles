extends ScrollContainer
## ViewPanel: the base of a panel. A panel says whether a view conforms to its schema
## (`schemas/views/`), then shows it. It fills its area: text wraps, what overflows scrolls.

const Texts := preload("res://scripts/texts.gd")

var lines := VBoxContainer.new()


func _init() -> void:
	horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	lines.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	add_child(lines)


## Whether `view` conforms to the schema of the view this panel shows.
func conforms(_view: Dictionary) -> bool:
	return false


## Shows a view that conforms.
func display(_view: Dictionary, _texts: Texts) -> void:
	pass


## One line of text, shown as it is: a label interprets no markup.
func add_line(text: String) -> void:
	var label := Label.new()
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	label.text = text
	lines.add_child(label)


## An object with exactly these fields.
static func has_exactly(value: Variant, fields: Array) -> bool:
	return value is Dictionary and value.size() == fields.size() and value.has_all(fields)


## The envelope every view carries, with exactly the fields `own` besides.
static func is_view(view: Dictionary, name: String, own: Array) -> bool:
	return has_exactly(view, ["type", "request", "view"] + own) \
			and is_constant(view.type, "view") and is_count(view.request) \
			and is_constant(view.view, name)


static func is_constant(value: Variant, expected: String) -> bool:
	return value is String and value == expected


## A whole number, zero or more; JSON numbers may be read as floats.
static func is_count(value: Variant) -> bool:
	return (value is int or value is float) and value >= 0 and value == floorf(value)


## A text of at least one character.
static func is_name(value: Variant) -> bool:
	return value is String and not value.is_empty()
