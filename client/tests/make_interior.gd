extends SceneTree
## Creates the interior scene of one class from its sheet, with the genre's furniture turned into
## nodes that can be moved: `-- <class>`.

const Interior := preload("res://deck/interior.gd")
const DeckPlan := preload("res://deck/deck_plan.gd")
const Prop := preload("res://deck/interior_prop.gd")


func _initialize() -> void:
	var vessel_class: String = OS.get_cmdline_user_args()[0]
	var root := Interior.new()
	root.name = "Amenagement"
	root.vessel_class = vessel_class
	root.reload()
	var model := DeckPlan.new(root.aboard_plan(), root.settings())
	for piece in root.pieces():
		var room: Rect2 = model.piece_named(str(piece.name)).rect
		var props := model.props.filter(func(p: Dictionary) -> bool: return p.piece == str(piece.name))
		if props.is_empty():
			continue
		piece.furnished = true
		var count := {}
		for p: Dictionary in props:
			var item := Prop.new()
			count[p.kind] = int(count.get(p.kind, 0)) + 1
			item.name = "%s_%d" % [p.kind, count[p.kind]]
			item.kind = p.kind
			item.size = (p.rect as Rect2).size
			item.position = ((p.rect as Rect2).get_center() - room.position) * 96.0
			item.solid = p.solid
			item.variant = p.variant
			item.console = model.console.get("piece", "") == piece.name \
					and (model.console.rect as Rect2) == p.rect
			piece.add_child(item)
			item.owner = root
	var scene := PackedScene.new()
	scene.pack(root)
	var path := "res://interieurs/%s.tscn" % vessel_class
	print(ResourceSaver.save(scene, path), " ", path)
	root.free()
	quit(0)
