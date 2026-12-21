extends SceneTree

const CanteenSuite := preload("res://tests/canteen_suite.gd")


func _initialize() -> void:
	call_deferred("_run")


func _run() -> void:
	var suite := CanteenSuite.new()
	var result: int = await suite.run(self)
	print("canteen tests: OK" if result == 0 else "canteen tests: FAILED")
	quit(result)
