extends SceneTree
## Temporary: prints the reports of the Polo interior plan.

const DeckPlan := preload("res://deck/deck_plan.gd")


func _initialize() -> void:
	var scene := load("res://interieurs/polo.tscn") as PackedScene
	var interior := scene.instantiate()
	var settings: Dictionary = JSON.parse_string(
			FileAccess.get_file_as_string("res://data/bord.json"))
	var plan := DeckPlan.new(interior.aboard_plan(), settings, interior.layout())
	for report: String in plan.reports:
		print("REPORT: ", report)
	for prop: Dictionary in plan.props:
		print("PROP %s %s centre=%s size=%s solid=%s" % [prop.piece, prop.kind,
				prop.centre, prop.size, prop.solid])
	interior.free()
	quit()
