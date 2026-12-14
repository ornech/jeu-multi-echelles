extends "res://scripts/view_panel.gd"
## Panel of the local delivery contracts view.

const Amounts := preload("res://scripts/amounts.gd")

signal accept_requested(contract: int)
signal documents_requested(contract: int, destination: int, good: int, quantity: int, container: int)
signal complete_requested(contract: int)

func conforms(view: Dictionary) -> bool:
	if not is_view(view, "delivery_contracts", ["station", "payment_decimals", "contracts"]):
		return false
	if not is_count(view.station) or not is_count(view.payment_decimals) \
			or not view.contracts is Array:
		return false
	return view.contracts.all(_is_contract)


func _is_contract(contract: Variant) -> bool:
	if not contract is Dictionary:
		return false
	var required := ["contract", "destination", "destination_name", "good", "good_designation",
		"unit", "quantity", "payment", "status"]
	var fields := required + ["vessel", "container"]
	if contract.size() < required.size() or not contract.has_all(required):
		return false
	for field: String in contract:
		if not fields.has(field):
			return false
	return is_count(contract.contract) \
		and is_count(contract.destination) \
		and contract.destination_name is String \
		and _is_integer(contract.good) \
		and contract.good_designation is String \
		and contract.unit is String \
		and is_count(contract.quantity) \
		and is_count(contract.payment) \
		and is_name(contract.status) \
		and (not contract.has("vessel") or is_count(contract.vessel)) \
		and (not contract.has("container") or is_count(contract.container))


func _is_integer(value: Variant) -> bool:
	return (value is int or value is float) and value == floorf(value)


func display(view: Dictionary, texts: Texts) -> void:
	if view.contracts.is_empty():
		add_line(texts.text("view.delivery_contracts.empty"))
		return
	for contract: Dictionary in view.contracts:
		var row := HBoxContainer.new()
		row.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		var label := Label.new()
		label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		label.text = texts.text("view.delivery_contract", {
			"contract": int(contract.contract),
			"destination": contract.destination_name,
			"good": texts.text(contract.good_designation),
			"unit": texts.text(contract.unit),
			"quantity": int(contract.quantity),
			"payment": Amounts.credit(int(contract.payment), int(view.payment_decimals)),
			"status": texts.text("delivery.status." + contract.status),
		})
		row.add_child(label)
		if contract.status == "available":
			var accept := Button.new()
			accept.text = texts.text("view.delivery_contract.accept")
			accept.pressed.connect(func() -> void:
				accept_requested.emit(int(contract.contract)))
			row.add_child(accept)
		elif contract.status == "accepted" and contract.has("container"):
			var present := Button.new()
			present.text = texts.text("view.delivery_contract.present")
			present.pressed.connect(func() -> void:
				documents_requested.emit(int(contract.contract), int(contract.destination),
						int(contract.good), int(contract.quantity), int(contract.container)))
			row.add_child(present)
			var complete := Button.new()
			complete.text = texts.text("view.delivery_contract.complete")
			complete.pressed.connect(func() -> void:
				complete_requested.emit(int(contract.contract)))
			row.add_child(complete)
		lines.add_child(row)
