extends RefCounted
## The view agent: launches the Rust client for one view and reads its single JSON line
## (specs/noyau/client-connexion.md, sections 3.1 to 3.3). No key, no signature, no protocol
## message is built here: the answer is the server's own message.

const TraceLog := preload("res://scripts/trace_log.gd")

const CONFIGURE := "client.feed_configure"
const FAILED := "client.feed_failed"
const UNREADABLE := "client.feed_unreadable"

var agent := ""
var key := ""
var trust := ""
## The code of the invitation to another player's server, that gives the agent its key.
var invitation := ""
var server := ""
var logbook := ""


## Reads the arguments that follow `--`. Unknown arguments are ignored.
func configure(args: PackedStringArray) -> void:
	var index := 0
	while index < args.size():
		var value := args[index + 1] if index + 1 < args.size() else ""
		match args[index]:
			"--agent":
				agent = value
			"--key":
				key = value
			"--trust":
				trust = value
			"--server":
				server = value
			"--logbook":
				logbook = value
		index += 2


## True when an agent is named, by `--agent` or by the connection form. Key and certificate are optional: without them, the agent uses
## the local ones (specs/noyau/connexion-locale.md, section 3.2).
func configured() -> bool:
	return not agent.is_empty()


## The key, or the code of the invitation that stands for it, only when given.
func _identity() -> PackedStringArray:
	var arguments := PackedStringArray()
	if not invitation.is_empty():
		arguments.append_array(["--invitation", invitation])
	elif not key.is_empty():
		arguments.append_array(["--key", key])
	return arguments


func _trust() -> PackedStringArray:
	var arguments := PackedStringArray()
	if not trust.is_empty():
		arguments.append_array(["--trust", trust])
	return arguments


## The arguments of the agent in following mode (specs/noyau/bord-du-vaisseau.md, section 3.3).
func follow_arguments() -> PackedStringArray:
	return _identity() + PackedStringArray(["follow"]) + _link()


func _link() -> PackedStringArray:
	var arguments := PackedStringArray()
	if not server.is_empty():
		arguments.append_array(["--server", server])
	arguments.append_array(_trust())
	return arguments


## Asks the character to walk to `room` (`client move`, specs/noyau/bord-du-vaisseau.md, 3.3):
## the result of the intent, or a refusal. Blocks while the agent runs: call it off the main thread.
func move(room: String) -> Dictionary:
	return _intent(PackedStringArray(["move", "--room", room]))


## Reports a hit on the numbered crew member; the server checks the shared room.
func projectile_hit(member: int) -> Dictionary:
	return _intent(PackedStringArray(["hit", "--member", str(member)]))


func clerk_hit(counter: int, issuer := 0) -> Dictionary:
	var args := PackedStringArray(["hit", "--counter", str(counter)])
	if issuer > 0:
		args.append_array(["--issuer", str(issuer)])
	return _intent(args)


func station_character_hit(handle: int) -> Dictionary:
	return _intent(PackedStringArray(["hit", "--station-member", str(handle)]))


func door_event(action: String, station: bool, first: String, second: String, side: int,
		generation: int) -> Dictionary:
	var args := PackedStringArray(["door", "--action", action, "--first", first,
			"--second", second, "--side", str(side), "--generation", str(generation)])
	if station:
		args.append("--station")
	return _intent(args)


func station_shot(module: int, x_mm: int, y_mm: int) -> Dictionary:
	return _intent(PackedStringArray(["station-shot", "--module", str(module),
			"--x-mm", str(x_mm), "--y-mm", str(y_mm)]))


func police_escort(module: int, x: int, y: int, arrived: bool) -> Dictionary:
	var args := PackedStringArray(["police-escort", "--module", str(module), "--x-mm", str(x), "--y-mm", str(y)])
	if arrived:
		args.append("--arrived")
	return _intent(args)


func clinic_care(module: int) -> Dictionary:
	return _intent(PackedStringArray(["clinic-care", "--module", str(module)]))


func canteen_meal(module: int) -> Dictionary:
	return _intent(PackedStringArray(["canteen-meal", "--module", str(module)]))


## A meal or a coffee finished aboard.
func meal_eat(coffee: bool) -> Dictionary:
	return _intent(PackedStringArray(["meal-eat", "--coffee"] if coffee else ["meal-eat"]))


func rest_change(asleep: bool) -> Dictionary:
	return _intent(PackedStringArray(["rest-change", "--asleep"] if asleep else ["rest-change"]))


func recover() -> Dictionary:
	return _intent(PackedStringArray(["recover"]))


## How the attack on the vessel ended, and the systems it put out of order.
func interception_resolve(outcome: String, damaged: PackedStringArray) -> Dictionary:
	var args := PackedStringArray(["interception-resolve", "--outcome", outcome])
	for system in damaged:
		args.append_array(["--damaged", system])
	return _intent(args)


func shop_item(module: int, offer: int) -> Dictionary:
	return _intent(PackedStringArray(["shop-item", "--module", str(module), "--offer", str(offer)]))


func shop_equipment(module: int, offer: int) -> Dictionary:
	return _intent(PackedStringArray(
			["shop-equipment", "--module", str(module), "--offer", str(offer)]))


func shop_vessel(module: int, offer: int, trade_in: bool) -> Dictionary:
	var args := PackedStringArray(["shop-vessel", "--module", str(module), "--offer", str(offer)])
	if trade_in:
		args.append("--trade-in")
	return _intent(args)


func command_vessel(module: int, vessel: int) -> Dictionary:
	return _intent(PackedStringArray(["switch-vessel", "--module", str(module),
			"--vessel", str(vessel)]))


## The gunner has launched a torpedo.
func torpedo_launch() -> Dictionary:
	return _intent(PackedStringArray(["torpedo-launch"]))


func police_bail() -> Dictionary:
	return _intent(PackedStringArray(["police-bail"]))


func police_contact(handle: int) -> Dictionary:
	return _intent(PackedStringArray(["police-contact", "--handle", str(handle)]))


func contact(kind: int, target: int, aux: int, room: String, station: bool,
		shot: bool, counter: bool) -> Dictionary:
	var args := PackedStringArray(["contact", "--kind", str(kind), "--target", str(target),
		"--aux", str(aux), "--room", room])
	if station:
		args.append("--station")
	if shot:
		args.append("--shot")
	if counter:
		args.append("--counter")
	return _intent(args)


func contact_repair(target: int, room: String, station: bool) -> Dictionary:
	var args := PackedStringArray(["contact-repair", "--target", str(target), "--room", room])
	if station:
		args.append("--station")
	return _intent(args)


func station_presence(module: int, x_mm: int, y_mm: int, armed: bool,
		present: bool) -> Dictionary:
	return _intent(PackedStringArray(["station-presence", "--module", str(module),
			"--x-mm", str(x_mm), "--y-mm", str(y_mm),
			"--armed", str(armed).to_lower(), "--present", str(present).to_lower()]))


func crew_invite(player: String) -> Dictionary:
	return _intent(PackedStringArray(["crew-invite", "--name", player]))


func crew_answer(accepted: bool) -> Dictionary:
	var args := PackedStringArray(["crew-answer"])
	if accepted:
		args.append("--accepted")
	return _intent(args)


func crew_leave() -> Dictionary:
	return _intent(PackedStringArray(["crew-leave"]))


func crew_dismiss(member: int) -> Dictionary:
	return _intent(PackedStringArray(["crew-dismiss", "--member", str(member)]))


func station_passer_hit(slot: int, x_mm: int, y_mm: int) -> Dictionary:
	return _intent(PackedStringArray(["station-passer-hit", "--slot", str(slot),
			"--x-mm", str(x_mm), "--y-mm", str(y_mm)]))


func uniform_take(member: int) -> Dictionary:
	return _intent(PackedStringArray(["uniform-take", "--member", str(member)]))


func station_uniform_take(handle: int) -> Dictionary:
	return _intent(PackedStringArray(["uniform-take", "--station-member", str(handle)]))


func outfit_wear(uniform: int) -> Dictionary:
	return _intent(PackedStringArray(["outfit-wear", "--uniform", str(uniform)]))


## Accepts (`quest_accept`) or delivers (`quest_deliver`) a perceived parcel request by its handle.
func quest(kind: String, handle: int) -> Dictionary:
	return _intent(PackedStringArray([kind.replace("_", "-"), "--quest", str(handle)]))


## Gives an order to the crew member numbered `member` (`client order`,
## specs/noyau/marche-de-l-equipage.md, 3.9); `room` only when the order names one. The result of
## the intent, or a refusal. Blocks while the agent runs: call it off the main thread.
func order(member: int, kind: String, room: String, intercom := false) -> Dictionary:
	var command := PackedStringArray(["order", "--member", str(member), "--kind", kind])
	if not room.is_empty():
		command.append_array(["--room", room])
	if intercom:
		command.append("--intercom")
	return _intent(command)


## Orders the vessel to leave for the station `to` (`client depart`,
## specs/noyau/ordre-de-depart.md, 3.5): the result of the intent, or a refusal. Blocks while the
## agent runs: call it off the main thread.
func depart(to: String, acceleration_mm_s2: int) -> Dictionary:
	return _intent(PackedStringArray(["depart", "--to", to, "--acceleration",
			str(acceleration_mm_s2)]))


## Resets the nav computer (`client nav-reset`): cuts the thrust of a flight, the vessel drifts.
## The result of the intent, or a refusal. Blocks: call it off the main thread.
func nav_reset() -> Dictionary:
	return _intent(PackedStringArray(["nav-reset"]))


## Switches the transponder of the vessel (`client transponder`). The result of the intent, or a
## refusal. Blocks: call it off the main thread.
func transponder(on: bool) -> Dictionary:
	return _intent(PackedStringArray(["transponder"] if on else ["transponder", "--off"]))


## Lets the radar of the vessel send, or only listen (`client radar`). The result of the intent, or a
## refusal. Blocks: call it off the main thread.
func radar(on: bool) -> Dictionary:
	return _intent(PackedStringArray(["radar"] if on else ["radar", "--off"]))


## Leaves to join the drifting vessel of another player. Blocks: call it off the main thread.
func vessel_join(registration: String, acceleration_mm_s2: int) -> Dictionary:
	return _intent(PackedStringArray(["vessel-join", "--registration", registration,
			"--acceleration", str(acceleration_mm_s2)]))


## Goes around the vessel joined, under thrust. Blocks: call it off the main thread.
func vessel_circle(radius_m: int, lap_s: int, retrograde: bool) -> Dictionary:
	return _intent(PackedStringArray(["vessel-circle", "--radius", str(radius_m),
			"--lap", str(lap_s)] + (["--retrograde"] if retrograde else [])))


## Gives fuel to the vessel of another player alongside. Blocks: call it off the main thread.
func fuel_give(registration: String, quantity_kg: int) -> Dictionary:
	return _intent(PackedStringArray(["fuel-give", "--registration", registration,
			"--quantity", str(quantity_kg)]))


## Calls a tanker to the vessel in flight. Blocks: call it off the main thread.
func refuel_request() -> Dictionary:
	return _intent(PackedStringArray(["refuel-request"]))


## Orders the clearance towards the station of a later jump (specs/noyau/saut-et-emergence.md,
## rule 1 bis): the result of the intent, or a refusal. Blocks: call it off the main thread.
func clearance(to: String, acceleration_mm_s2: int, distance_m: int) -> Dictionary:
	return _intent(PackedStringArray(["clearance", "--to", to, "--acceleration",
			str(acceleration_mm_s2), "--distance", str(distance_m)]))


## Orders the vessel to jump to the station `to` at the overdrive `overdrive_pct`, in percent
## (`client jump`, specs/noyau/saut-et-emergence.md), or to a body to orbit as `orbit` says,
## {altitude_m, retrograde}: the result of the intent, or a refusal.
## Blocks while the agent runs: call it off the main thread.
func jump(to: String, overdrive_pct: int, orbit: Dictionary) -> Dictionary:
	return _intent(jump_options(to, overdrive_pct, orbit))


static func jump_options(to: String, overdrive_pct: int, orbit: Dictionary) -> PackedStringArray:
	var options := PackedStringArray(["jump", "--to", to, "--overdrive", str(overdrive_pct)])
	if not orbit.is_empty():
		options.append_array(["--altitude", str(int(orbit.altitude_m))])
		if bool(orbit.retrograde):
			options.append("--retrograde")
	return options


func vessel_thrust(order: Dictionary) -> Dictionary:
	return _intent(thrust_options(order))


## `order`: {setpoint, backward} to fly by hand, empty to give the thrust back to the autopilot.
static func thrust_options(order: Dictionary) -> PackedStringArray:
	var options := PackedStringArray(["vessel-thrust"])
	if not order.is_empty():
		options.append_array(["--setpoint", str(int(order.setpoint))])
		if bool(order.backward):
			options.append("--backward")
	return options


## Transfers a container by one gesture: direction 0 loads it onto `slot`, 1 unloads it.
func handling_transfer(container: int, direction: int, slot: int) -> Dictionary:
	return _intent(PackedStringArray(["handling-transfer", "--container", str(container),
			"--direction", str(direction), "--slot", str(slot)]))


func delivery_complete(contract: int) -> Dictionary:
	return _intent(PackedStringArray(["delivery-complete", "--contract", str(contract)]))


## The character steps up to the counter `counter` (specs/noyau/comptoir-et-terminal-commercial.md).
func counter_enter(counter: int, issuer := 0) -> Dictionary:
	var command := PackedStringArray(["counter-enter", "--counter", str(counter)])
	if issuer > 0:
		command.append_array(["--issuer", str(issuer)])
	return _intent(command)


func counter_leave() -> Dictionary:
	return _intent(PackedStringArray(["counter-leave"]))


func terminal_open() -> Dictionary:
	return _intent(PackedStringArray(["terminal-open"]))


## Submits the basket in one batch: each line is {contract, container, quantity?}.
func basket_submit(vessel: int, lines: Array) -> Dictionary:
	var command := PackedStringArray(["basket-submit", "--vessel", str(vessel)])
	for line: Dictionary in lines:
		var text := "%d:%s" % [int(line["contract"]),
				str(int(line["container"])) if line.has("container") else ""]
		if line.has("quantity"):
			text += ":%d" % int(line["quantity"])
		command.append_array(["--line", text])
	return _intent(command)


## Requests an authoritative inventory transfer; the caller refreshes its view afterward.
## The personal storage answers only in the captain's private room: the move there is confirmed
## first, so a walk the server has not followed yet never refuses the locker.
func personal_items_in(room: String) -> Dictionary:
	_confirm_room(room)
	return request("personal_items")


## The kernel refuses to store an equipped item: one dropped into the locker is unequipped first.
func transfer_personal_item_in(room: String, item_id: int, target: String,
		equipped := false) -> Dictionary:
	_confirm_room(room)
	if equipped and target == "locker":
		var released := unequip_personal_item()
		if released.get("outcome") != "accepted":
			return released
	return transfer_personal_item(item_id, target)


func equip_personal_item_in(room: String, item_id: int) -> Dictionary:
	_confirm_room(room)
	return equip_personal_item(item_id)


## A move to the room the character already holds is refused as the same room: harmless.
func _confirm_room(room: String) -> void:
	if not room.is_empty():
		move(room)


## Takes, puts down, stows or gives an item; `to` is the receiver's crew number for "give".
func transfer_personal_item(item_id: int, target: String, to := 0) -> Dictionary:
	if not target in ["carried", "locker", "floor", "give"] or (target == "give") != (to > 0):
		return _refusal("client.bad_param")
	var args := PackedStringArray(["personal-item-transfer", "--item", str(item_id),
			"--target", target])
	if to > 0:
		args.append_array(["--to", str(to)])
	return _intent(args)


func equip_personal_item(item_id: int) -> Dictionary:
	if item_id <= 0:
		return _refusal("client.bad_param")
	return _intent(PackedStringArray(["personal-item-equip", "--item", str(item_id)]))


func unequip_personal_item() -> Dictionary:
	return _intent(PackedStringArray(["personal-item-equip"]))


## Runs the agent with `command` and gives its single line, an intent result or a refusal.
func _intent(command: PackedStringArray) -> Dictionary:
	if not FileAccess.file_exists(agent):
		return _refusal(FAILED)
	var arguments := _identity() + command + _link()
	var output := []
	TraceLog.write("intent-sent", " ".join(command))
	var code := OS.execute(agent, arguments, output, true)
	_trace(arguments, output, code)
	if code < 0 or output.size() != 1:
		TraceLog.write("intent-sent", "%s → no answer (code %d)" % [" ".join(command), code])
		return _refusal(FAILED)
	var json := JSON.new()
	if json.parse(str(output[0]).strip_edges()) != OK or not json.data is Dictionary \
			or not (json.data.get("type") in ["intent.result", "refusal", "basket.revised"]):
		TraceLog.write("intent-sent", "%s → unreadable answer" % " ".join(command))
		return _refusal(UNREADABLE)
	TraceLog.write("intent-sent", "%s → %s" % [" ".join(command), _outcome(json.data)])
	return json.data


## The outcome of an answer in one word for the log: the refusal's reason, or the result.
func _outcome(answer: Dictionary) -> String:
	if answer.get("type") == "refusal":
		return "refused %s" % answer.get("reason", "?")
	return "%s %s" % [answer.get("type", "?"), answer.get("outcome", answer.get("code", ""))]


## The answer to `view`: a view, or a refusal with its reason and parameters. Never a partial
## answer: a launch that gives no line, or several, is a failure.
func request(view: String) -> Dictionary:
	if agent.is_empty():
		return _refusal(CONFIGURE)
	if not FileAccess.file_exists(agent):
		return _refusal(FAILED)
	var arguments := _identity() + PackedStringArray(["view", view]) + _link()
	if not logbook.is_empty():
		arguments.append_array(["--logbook", logbook])
	var output := []
	TraceLog.write("query", "view %s" % view)
	var code := OS.execute(agent, arguments, output, true)
	_trace(arguments, output, code)
	if code < 0 or output.size() != 1:
		TraceLog.write("query", "view %s → no answer (code %d)" % [view, code])
		return _refusal(FAILED)
	var text: String = str(output[0]).strip_edges()
	if text.is_empty() or text.contains("\n"):
		return _refusal(FAILED)
	var json := JSON.new()
	if json.parse(text) != OK or not json.data is Dictionary:
		return _refusal(UNREADABLE)
	var answer: Dictionary = json.data
	if not (answer.get("type") in ["view", "refusal"]):
		return _refusal(UNREADABLE)
	TraceLog.write("query", "view %s → %s" % [view, _outcome(answer)])
	return answer


func _refusal(id: String) -> Dictionary:
	return {"type": "refusal", "reason": id}


## Prints the agent's command line, its exit code and every line it wrote, when `POLO_TRACE=1`.
## Godot takes the process' stdout and stderr into an array and echoes neither, so the engine's
## verbose log shows nothing of this conversation without this trace
## (`specs/noyau/client-connexion.md`, section 3.1).
func _trace(arguments: PackedStringArray, output: Array, code: int) -> void:
	if OS.get_environment("POLO_TRACE") != "1":
		return
	print("[polo.trace] agent %s %s → code %d" % [agent, String(" ").join(arguments), code])
	for line: Variant in output:
		print("[polo.trace]   " + str(line))
