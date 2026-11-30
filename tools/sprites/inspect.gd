extends SceneTree
## Prints the node tree and the size of the models the renderer uses.
## Run: godot --path tools/sprites --script res://inspect.gd -- --pack <glb dir>

const FILES := [
	"FloorTile_Basic.glb", "FloorTile_Basic2.glb", "FloorTile_Empty.glb",
	"Wall_1.glb", "Wall_2.glb", "Wall_3.glb", "Wall_Empty.glb",
	"Door_Single.glb", "Door_Double.glb", "DoorSingle_Wall_SideA.glb",
	"Props_Computer.glb", "Props_ComputerSmall.glb",
]


func _initialize() -> void:
	var pack := ""
	var args := OS.get_cmdline_user_args()
	for i in args.size():
		if args[i] == "--pack" and i + 1 < args.size():
			pack = args[i + 1]
	for file in FILES:
		var node := _glb(pack.path_join(file))
		if node == null:
			print(file, ": cannot load")
			continue
		root.add_child(node)
		var box := _box(node, Transform3D.IDENTITY)
		print("%s: aabb position=%s size=%s" % [file, box.position, box.size])
		_tree(node, 0)
		node.queue_free()
	quit(0)


func _glb(path: String) -> Node3D:
	var doc := GLTFDocument.new()
	var state := GLTFState.new()
	if doc.append_from_file(path, state) != OK:
		return null
	return doc.generate_scene(state)


func _tree(node: Node, depth: int) -> void:
	var extra := ""
	if node is MeshInstance3D:
		extra = "  mesh=%s" % node.mesh.get_class()
	print("  ".repeat(depth), node.name, " (", node.get_class(), ")", extra)
	for child in node.get_children():
		_tree(child, depth + 1)


func _box(node: Node, rel: Transform3D) -> AABB:
	if node is MeshInstance3D:
		return rel * node.get_aabb()
	if node is Node3D:
		rel = rel * node.transform
	var box := AABB()
	var first := true
	for child in node.get_children():
		var b := _box(child, rel)
		if b.size == Vector3.ZERO:
			continue
		if first:
			box = b
			first = false
		else:
			box = box.merge(b)
	return box
