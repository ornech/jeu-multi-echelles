extends Node2D
## Authenticated one-room test using the prototype's renderer.

const Deck := preload("res://deck.gd")
const Ship := preload("res://ship.gd")

var options := {}
var status := Label.new()
var deck: Deck


func _ready() -> void:
	var args := OS.get_cmdline_user_args()
	for index in range(0, args.size() - 1, 2):
		options[args[index]] = args[index + 1]
	get_window().title = "Sillage — Essai des équipages"
	print("[essai équipage] Serveur ", options.get("--server", ""), " — en attente d’un compte")
	var background := ColorRect.new()
	background.color = Color("#101924")
	background.z_index = -100
	background.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(background)
	background.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	var layer := CanvasLayer.new()
	add_child(layer)
	var form := VBoxContainer.new()
	form.position = Vector2(32, 32)
	form.add_theme_constant_override("separation", 12)
	layer.add_child(form)
	var button := Button.new()
	button.text = "Se connecter à mon personnage"
	button.custom_minimum_size = Vector2(250, 48)
	button.pressed.connect(_connect_player)
	form.add_child(button)
	form.add_child(status)
	if OS.has_environment("SILLAGE_CHECK_DECK"):
		_verify.call_deferred()


func _connect_player() -> Dictionary:
	print("[essai équipage] Authentification du joueur et demande de la vue vessel")
	if is_instance_valid(deck):
		remove_child(deck)
		deck.queue_free()
		deck = null
	var output := []
	var arguments := PackedStringArray(["--key", options.get("--key", ""), "view", "vessel",
		"--server", options.get("--server", ""), "--trust", options.get("--trust", "")])
	var code := OS.execute(options.get("--agent", ""), arguments, output, true)
	var answer: Variant = JSON.parse_string(str(output[0])) if output.size() == 1 else null
	if code != 0 or not answer is Dictionary or answer.get("type") == "refusal":
		var reason: String = answer.get("reason", "") if answer is Dictionary else ""
		status.text = "Connexion refusée" if reason.is_empty() else "Connexion refusée (%s)" % reason
		printerr("[essai équipage] ", status.text, " (code agent ", code, ")")
		return {}
	var plan: Dictionary = answer.get("plan", {})
	var pieces: Array = plan.get("pieces", [])
	if answer.get("view") != "vessel" or pieces.size() != 1 or not plan.get("doors", []).is_empty():
		status.text = "Le serveur doit renvoyer un vaisseau d’une pièce."
		printerr("[essai équipage] ", status.text, " Pièces reçues : ", pieces.size())
		return {}
	var rect: Array = pieces[0].rect
	var room := Rect2(rect[0], rect[1], rect[2], rect[3])
	deck = Deck.new()
	deck.build(Ship.new(room))
	var size := room.size * Deck.PX
	var zoom := minf(820.0 / size.x, 700.0 / size.y)
	deck.scale = Vector2.ONE * zoom
	deck.position = Vector2(950, 450) - room.get_center() * Deck.PX * zoom
	add_child(deck)
	var lines := PackedStringArray([answer.name, "Passerelle"])
	for member: Dictionary in answer.get("crew", []):
		lines.append(member.name)
	status.text = "\n".join(lines)
	print("[essai équipage] Vaisseau ", answer.name,
		" (", int(answer.vessel), "), 1 pièce, équipage : ", ", ".join(lines.slice(2)))
	return answer


func _verify() -> void:
	var answer := _connect_player()
	if answer.is_empty() or deck.ship.pieces.size() != 1 \
			or status.text != "Aube\nPasserelle\nAlma\nAlice":
		printerr("Unexpected deck or crew for the connected player: ", status.text)
		get_tree().quit(1)
		return
	await get_tree().process_frame
	options["--key"] = OS.get_environment("SILLAGE_UNKNOWN_DEVICE")
	if not _connect_player().is_empty() or is_instance_valid(deck) \
			or not status.text.contains("auth.unknown_device"):
		printerr("Unexpected refused connection: ", status.text)
		get_tree().quit(1)
		return
	get_tree().quit(0)
