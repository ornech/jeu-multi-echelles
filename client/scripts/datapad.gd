extends RefCounted
## Model of the Datapad (specs/noyau/datapad.md, datapad-et-notifications.md): what the character
## holds about their delivery contracts, the notifications derived from it, the network the
## device reaches. Pure data, no node: the views read it. The client receives views, never facts,
## so a notification is derived from the change between two readings of the contracts view; its
## key (contract, kind, value) plays the part of the fact identifier and never repeats.

const SETTINGS := "res://data/datapad.json"
const QuestTexts := preload("res://scripts/quest_texts.gd")
const ENDED := ["completed", "failed", "defaulted", "seized", "expired"]
## Readings without effect after which an asked close is taken back.
const CLOSE_READINGS := 2

var settings: Dictionary
## Last known state of each contract of the character: {contract: row}.
var contracts := {}
## Notifications already produced, by key.
var seen := {}
## History, newest last, bounded (display aid only).
var history: Array = []
## Contracts whose close was asked and not yet reconciled: {contract: readings since the ask}.
var closing := {}
## True once a reading was received; the screen tells "reading" before, not "no contract".
var loaded := false
## Reason of the last refused reading, empty when the last reading was received.
var refusal := ""
## Decimals of the payment amounts, as the last reading gave them.
var payment_decimals := 0
## Rows of the Logbook page from the last `logbook` reading, kept when a later reading fails; the
## reason of the last refused reading is empty when it was received (never read: no rows).
var logbook_lines: Array[String] = []
var logbook_refusal := ""
## The own balance and what can be spent, as the last `balance` reading gave them, in thousandths
## of a credit at the scale that reading declared. Never read: `balance_read` is false and the
## screen shows no figure, not zero. A refused reading keeps the last figures and says why.
var balance_read := false
var balance := 0
var available := 0
var balance_decimals := 0
## Unpaid fines, taken by the server as soon as the credits suffice.
var fines := 0
## The authorities that want the character, as the aboard image gives them.
var wanted: Array = []
var balance_refusal := ""
var _baseline := false
## Accepted personal parcel requests, as the aboard image gives them (quete-du-colis-personnel.md,
## section 4).
var quests: Array = []
var _quests_read := false


func _init(source: Dictionary = {}) -> void:
	settings = source if not source.is_empty() \
			else JSON.parse_string(FileAccess.get_file_as_string(SETTINGS))


func pages() -> Array:
	return settings.pages


## Reads the quests of one aboard image. Returns the notifications of the change: an engagement
## taken, a reply to bring back, an engagement ended (delivered or failed), a hunt fulfilled, which
## alone ends one before its term `due`; none at the first reading.
func ingest_quests(list: Array, tick := 0) -> Array:
	var accepted := list.filter(func(quest: Dictionary) -> bool: return quest.get("stage") != "offered")
	var fresh: Array = []
	if _quests_read:
		var before := {}
		for quest: Dictionary in quests:
			before[_quest_key(quest)] = quest
		var now := {}
		for quest: Dictionary in accepted:
			now[_quest_key(quest)] = quest
			if not before.has(_quest_key(quest)):
				fresh.append({"kind": "quest_accepted", "params": quest})
			elif quest.get("stage") != before[_quest_key(quest)].get("stage"):
				fresh.append({"kind": "quest_answered", "params": quest})
		for key: String in before:
			if not now.has(key):
				var gone: Dictionary = before[key]
				var fulfilled := QuestTexts.is_hunt(gone) and tick < int(gone.get("due", 0))
				fresh.append({"kind": "quest_hunt_fulfilled" if fulfilled else "quest_ended",
						"params": gone})
	quests = accepted
	_quests_read = true
	return fresh


static func _quest_key(quest: Dictionary) -> String:
	return "%s|%s|%s" % [quest.get("requester", ""), quest.get("recipient", ""),
			quest.get("recipient_station", "")]


## Reads one `delivery_contracts` view. Returns the notifications produced by the change, none at
## the first reading (the state held on connection or reconnection is not news).
func ingest(view: Dictionary) -> Array:
	var fresh: Array = []
	loaded = true
	refusal = ""
	payment_decimals = int(view.get("payment_decimals", 0))
	var tick := int(view.get("tick", 0))
	var rows := {}
	for item: Dictionary in view.get("contracts", []):
		if str(item.get("status", "")) == "available":
			continue
		rows[int(item.contract)] = item
	for id: int in rows:
		var item: Dictionary = rows[id]
		var before: Dictionary = contracts.get(id, {})
		if _baseline:
			_derive(fresh, id, item, before, tick)
		if closing.has(id):
			if item.status in ENDED:
				closing.erase(id)
			else:
				closing[id] += 1
				if closing[id] > CLOSE_READINGS:
					closing.erase(id)
					_add(fresh, id, "close_failed", tick, {"good": item.good_designation})
		contracts[id] = {"item": item, "received": int(item.get("received", 0)),
				"status": str(item.status)}
	_baseline = true
	for notice: Dictionary in fresh:
		seen[notice.key] = true
		history.append(notice)
	while history.size() > int(settings.history_limit):
		history.pop_front()
	return fresh


## Takes a `balance` reading: a view replaces the figures, a refusal keeps them and gives its
## reason. The client computes nothing from them.
func ingest_balance(answer: Dictionary) -> void:
	if answer.get("type") == "view" and answer.get("view") == "balance":
		balance_read = true
		balance = int(answer.balance)
		available = int(answer.available)
		fines = int(answer.get("fines", 0))
		balance_decimals = int(answer.get("payment_decimals", 0))
		balance_refusal = ""
	else:
		balance_refusal = str(answer.get("reason", answer.get("type", "")))


func _derive(fresh: Array, id: int, item: Dictionary, before: Dictionary, tick: int) -> void:
	var received := int(item.get("received", 0))
	var quantity := int(item.quantity)
	var status := str(item.status)
	var old_received := int(before.get("received", 0))
	var old_status := str(before.get("status", ""))
	if received > old_received and received < quantity:
		_add(fresh, id, "short", received, {"received": received, "quantity": quantity,
				"good": item.good_designation})
	if status == "completed" and old_status != "completed":
		_add(fresh, id, "completed", 0, {"good": item.good_designation,
				"destination": item.destination_name})
	var due := int(item.get("due_at", 0))
	if status == "accepted" and due > 0 and tick > due:
		_add(fresh, id, "late", due, {"good": item.good_designation})


func _add(fresh: Array, id: int, kind: String, value: int, params: Dictionary) -> void:
	var key := "%d:%s:%d" % [id, kind, value]
	if seen.has(key):
		return
	fresh.append({"key": key, "kind": kind, "contract": id, "params": params})


## The rows of the Contracts page: accepted or closed contracts, with their state.
func rows() -> Array:
	var out: Array = []
	for id: int in contracts:
		var item: Dictionary = contracts[id].item
		out.append({
			"contract": id, "good": item.good_designation, "unit": item.unit,
			"origin": str(item.get("origin_name", "")),
			"destination": item.destination_name, "quantity": int(item.quantity),
			"received": int(item.get("received", 0)), "due_at": int(item.get("due_at", 0)),
			"payment": int(item.payment), "state": state_of(id, item),
			"closable": can_close(id)})
	return out


## The Contracts page: contracts still running, oldest first.
func active_rows() -> Array:
	return rows().filter(func(row: Dictionary) -> bool: return not _ended(row))


## The history page: contracts that ended (closed or lost), most recent first.
func history_rows() -> Array:
	var out := rows().filter(func(row: Dictionary) -> bool: return _ended(row))
	out.reverse()
	return out


func _ended(row: Dictionary) -> bool:
	return row.state in ["closed", "expired"]


## A reading was refused (no link, agent missing, answer unreadable): the screen shows why
## instead of an empty list.
func fail(reason: String) -> void:
	refusal = reason


func state_of(id: int, item: Dictionary) -> String:
	if closing.has(id):
		return "closing"
	match str(item.status):
		"completed":
			return "closed"
		"failed", "defaulted", "seized", "expired":
			return "expired"
	return "partial" if int(item.get("received", 0)) > 0 else "active"


## R6: the close command exists for an active contract with something received.
func can_close(id: int) -> bool:
	if not contracts.has(id) or closing.has(id):
		return false
	var item: Dictionary = contracts[id].item
	return str(item.status) in ["accepted", "allotted"] and int(item.get("received", 0)) > 0


## R7: shows the close at once ("en clôture"); `release` restores the row when it is refused.
func begin_close(id: int) -> void:
	if can_close(id):
		closing[id] = 0


func release(id: int) -> void:
	closing.erase(id)


## Adds a notification of the player's own making (a refusal), without a fact behind it.
func remember(notice: Dictionary) -> void:
	history.append(notice)
	while history.size() > int(settings.history_limit):
		history.pop_front()


## The networks the device reaches (datapad.md, R7 to R10). `where`: aboard (bool), docked (bool),
## in_space (bool: outside any vessel and any place with a network). Empty: nothing is received
## nor sent.
static func networks(where: Dictionary) -> Array:
	var out: Array = []
	if where.get("aboard", false):
		out.append("vessel")
		if where.get("docked", false):
			out.append("place")
	elif not where.get("in_space", false):
		out.append("place")
	return out


## The simulated throughput, 0 without a network (R12 to R14): a smooth deterministic wave of the
## elapsed seconds, between the settings' bounds. Nothing is emitted.
func throughput(reached: Array, seconds: float) -> int:
	if reached.is_empty():
		return 0
	var span: Dictionary = settings.throughput
	var wave := 0.5 + 0.5 * sin(TAU * seconds / float(span.period_seconds))
	return int(span.min) + roundi(wave * (int(span.max) - int(span.min)))
