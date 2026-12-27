extends Control
## The client: the connection form, then the loading gauge (specs/noyau/vue-pilote.md, 3.6), then
## the aboard view and nothing else (specs/noyau/bord-du-vaisseau.md, 3.4). At the console of the
## bridge, E opens the pilot view (vue-pilote.md, 3.5): the other views are its MFD pages.

const Figures := preload("res://pilot/figures.gd")
const Repository := preload("res://scripts/repository.gd")
const Amounts := preload("res://scripts/amounts.gd")
const TraceLog := preload("res://scripts/trace_log.gd")
const Feed := preload("res://scripts/feed.gd")
const FollowFeed := preload("res://scripts/follow_feed.gd")
const PanelHost := preload("res://scripts/panel_host.gd")
const WatchFace := preload("res://panels/watch_face.gd")
const CounterDesk := preload("res://scripts/counter_desk.gd")
const PortInformationScene := preload("res://scripts/port_information.tscn")
const Texts := preload("res://scripts/texts.gd")
const ConnectionForm := preload("res://scripts/connection_form.gd")
const TalkLine := preload("res://panels/talk_line.gd")
const PositionPanel := preload("res://panels/position_panel.gd")
const AboardView := preload("res://deck/aboard_view.gd")
const MfdView := preload("res://deck/mfd_view.gd")
const PilotView := preload("res://pilot/pilot_view.gd")
const Combat := preload("res://pilot/combat.gd")
const Aftermath := preload("res://pilot/aftermath.gd")
## Between two sounds of the consequences of an attack.
const SOUND_GAP_S := 1.5
const RadarPanel := preload("res://panels/radar_panel.gd")
const PersonalStoragePanel := preload("res://panels/personal_storage_panel.gd")

var texts := Texts.new()
var feed := Feed.new()
var follow_feed := FollowFeed.new()
var _last_port_layout := {}
var aboard: AboardView
## The counter of the station: its clerk and its commercial terminal.
var counter_desk: CounterDesk
var port_information: Control
var personal_storage_panel: Control
var watch_face: Label
var _personal_carried_items: Array[Dictionary] = []
var _personal_stored_items: Array[Dictionary] = []
var _personal_storage_thread: Thread
var _personal_storage_action := ""
var _personal_storage_queue: Array = []
## The pilot view, over the aboard view.
var pilot: PilotView
## The attack on the vessel of the player: it goes on whatever the screen shown.
var combat: Combat
## A single MFD page on a specialized post, over the aboard view.
var mfd_view: Control
var talk_line: TalkLine
## The loading gauge, until every awaited type of data has come (3.6); null once it has.
var loading: Control
var gauge: ProgressBar
var loading_label: Label
## Why the loading stopped, under the gauge.
var loading_notice: Label
## The element loaded last, on a single line (3.6).
var loading_item: Label
## The texts of the elements loaded, in the order of arrival, kept once the gauge is gone.
var loaded: Array[String] = []
## The types still awaited.
var loading_waiting: Label
## Started with the agent: once out, the types still missing are named.
var patience := Timer.new()
## The types of data awaited, in order, and those received.
var awaited: Array = []
var received: Array[String] = []
## The name of the place of the position answer that opened the session.
var _place_name := ""
var connection_config_path := Repository.connection_config()
## The connection screen, until the connection succeeds.
var connection_form: ConnectionForm
## The certificate named at launch, for the server of this machine.
var _launch_trust := ""
## The identifier of the reason the connection failed.
var refusal := ""
var _last_pilot := {}
## The last `systems` message: it names the berth even when the character is not at the controls.
var _last_systems := {}
var _last_sky := {}
## The arguments after `--`; a test sets them before adding the node.
var arguments := PackedStringArray()
var _move_thread: Thread
var _depart_thread: Thread
var _order_thread: Thread
var _order_queue: Array = []
var _hit_thread: Thread
var _hit_queue: Array = []
var _move_next := ""
var _cargo_thread: Thread
var _cargo_kind := ""
var _cargo_queue: Array = []
const Datapad := preload("res://scripts/datapad.gd")
const DatapadView := preload("res://deck/datapad_view.gd")
const LogbookPanel := preload("res://panels/logbook_panel.gd")
const QuestTexts := preload("res://scripts/quest_texts.gd")
var datapad := Datapad.new()
var datapad_view: DatapadView
var _datapad_thread: Thread
var _datapad_clock := 0.0
## Due from the first frame after the loading: the band shows the money without waiting a whole period.
var _datapad_poll := INF
@export_range(0.1, 30.0, 0.1) var follow_retry_seconds := 2.0
var _follow_retry := Timer.new()


func _trace_connection(text: String) -> void:
	TraceLog.write("network", text)


func _ready() -> void:
	# The root covers the whole window: it lets the mouse through to the view aboard.
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	get_window().title = texts.text("window.title")
	_follow_retry.one_shot = true
	_follow_retry.timeout.connect(_retry_follow)
	add_child(_follow_retry)
	add_child(follow_feed)
	follow_feed.image.connect(_radar_image)
	follow_feed.aboard.connect(_aboard_message)
	follow_feed.port_layout.connect(_port_layout_message)
	follow_feed.sky.connect(_sky_message)
	follow_feed.pilot.connect(_pilot_message)
	follow_feed.systems.connect(_systems_message)
	follow_feed.heard.connect(_heard)
	follow_feed.ended.connect(_feed_ended)
	if arguments.is_empty():
		arguments = OS.get_cmdline_user_args()
	start()


## With `--agent` among the arguments, connects at once; otherwise shows the form.
func start() -> void:
	feed.configure(arguments)
	_launch_trust = feed.trust
	connection_form = ConnectionForm.new()
	add_child(connection_form)
	connection_form.setup(texts, connection_config_path)
	connection_form.submitted.connect(_connect_to_server)
	if feed.configured():
		connection_form.use_arguments(feed.agent, feed.server)
		_connect_to_server()


## Checks the connection with the position view, then enters the aboard view.
func _connect_to_server() -> void:
	feed.server = connection_form.server()
	feed.agent = connection_form.agent()
	feed.trust = _launch_trust
	feed.invitation = connection_form.invitation_code() if connection_form.invited else ""
	if feed.server.is_empty():
		_refuse_connection("client.connection_invitation_unreadable" if connection_form.invited
				else "client.connection_address_required")
		return
	if not FileAccess.file_exists(feed.agent):
		_refuse_connection("client.connection_agent_missing")
		return
	if connection_form.invited:
		feed.trust = connection_form.write_certificate()
		if feed.trust.is_empty():
			_refuse_connection("client.connection_certificate_unwritten")
			return
	var answer := feed.request("position")
	if answer.get("type") == "view" and answer.get("view") == "position":
		var panel := PositionPanel.new()
		var valid := panel.conforms(answer)
		panel.free()
		if valid:
			_place_name = str(answer.get("name", ""))
			connection_form.save_choice()
			_enter_aboard()
		else:
			_refuse_connection(PanelHost.INVALID_VIEW)
	elif answer.get("type") == "refusal":
		_refuse_connection(answer.get("reason"), answer.get("params", {}))
	else:
		_refuse_connection(PanelHost.INVALID_VIEW)


func _refuse_connection(id: String, params: Dictionary = {}) -> void:
	refusal = id
	connection_form.show_notice(texts.text(id, params))


## After the connection: the loading gauge, then the aboard view, fed by the agent in following
## mode. The aboard view is built at once, hidden and still until everything has come.
func _enter_aboard() -> void:
	_trace_connection("_enter_aboard")
	refusal = ""
	if connection_form != null:
		connection_form.queue_free()
		connection_form = null
	aboard = AboardView.new()
	aboard.texts = texts
	if not _last_port_layout.is_empty():
		aboard.take_port_layout(_last_port_layout)
	if not _last_sky.is_empty():
		aboard.take_sky(_last_sky)
	if not _last_systems.is_empty():
		aboard.take_systems(_last_systems)
	if not _last_pilot.is_empty():
		aboard.take_pilot(_last_pilot)
	add_child(aboard)
	aboard.set_process_unhandled_input(false)
	aboard.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	aboard.move_requested.connect(_move)
	aboard.server_hit_reporting = true
	aboard.projectile_hit_requested.connect(_report_projectile_hit)
	aboard.clerk_hit_requested.connect(_report_clerk_hit)
	aboard.faction_clerk_hit_requested.connect(_report_faction_clerk_hit)
	aboard.station_npc_hit_requested.connect(_report_station_npc_hit)
	aboard.contact_requested.connect(_report_contact)
	aboard.object_repair_requested.connect(_report_contact_repair)
	aboard.station_shot_fired.connect(_report_station_shot)
	aboard.door_event_requested.connect(_report_door_event)
	aboard.station_presence_changed.connect(_report_station_presence)
	aboard.police_contact_reached.connect(_report_police_contact)
	aboard.police_escort_progressed.connect(_report_police_escort)
	aboard.police_bail_requested.connect(_pay_police_bail)
	aboard.station_passer_hit_requested.connect(_report_station_passer_hit)
	aboard.uniform_take_requested.connect(_take_uniform)
	aboard.station_uniform_take_requested.connect(_take_station_uniform)
	aboard.outfit_wear_requested.connect(_wear_outfit)
	aboard.personal_item_transfer_requested.connect(_transfer_item)
	aboard.quest_requested.connect(_quest)
	aboard.canteen_meal_requested.connect(_order_canteen_meal)
	aboard.meal_eaten.connect(_order_need.bind("meal_eat"))
	aboard.rest_changed.connect(_order_need.bind("rest_change"))
	aboard.told.connect(follow_feed.tell)
	aboard.crew_requested.connect(_ask_crew)
	aboard.players_changed.connect(_announce)
	aboard.recovery_requested.connect(_order_need.bind(true, "recover"))
	aboard.clinic_care_requested.connect(_order_clinic_care)
	aboard.shop_item_requested.connect(_order_shop_item)
	aboard.vessel_order_requested.connect(_order_vessel)
	aboard.vessel_command_requested.connect(_command_vessel)
	aboard.equipment_order_requested.connect(_order_equipment)
	aboard.quests_received.connect(_quests_received)
	aboard.wanted_received.connect(func(list: Array) -> void: datapad.wanted = list)
	aboard.order_requested.connect(_order)
	aboard.intercom_order_requested.connect(_intercom_order)
	aboard.cargo_delivery_requested.connect(_deliver_cargo)
	aboard.container_placement_requested.connect(_place_container)
	aboard.interaction_used.connect(_use_interaction)
	aboard.personal_storage_requested.connect(_open_personal_storage)
	aboard.inventory_requested.connect(_open_inventory)
	aboard.hide()
	watch_face = WatchFace.new()
	watch_face.texts = texts
	aboard.add_child(watch_face)
	watch_face.set_anchors_and_offsets_preset(Control.PRESET_TOP_RIGHT)
	watch_face.grow_horizontal = Control.GROW_DIRECTION_BEGIN
	watch_face.position.y += 8
	watch_face.position.x -= 12
	_sync_game_controls()
	pilot = PilotView.new(texts)
	add_child(pilot)
	pilot.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	if not _last_sky.is_empty():
		pilot.take_sky(_last_sky)
	if not _last_pilot.is_empty():
		pilot.take_pilot(_last_pilot, Time.get_ticks_msec())
	combat = Combat.new()
	add_child(combat)
	combat.began.connect(_attack_began)
	combat.reached.connect(_attacker_reached)
	combat.fired.connect(_shot_heard)
	combat.struck.connect(_impact_heard)
	combat.launched.connect(_torpedo_away)
	combat.blown.connect(_blast_heard)
	combat.resolved.connect(_attack_resolved)
	combat.concluded.connect(_attack_concluded)
	combat.told.connect(_tell_crew)
	combat.failed.connect(_system_failed)
	combat.repaired.connect(_systems_repaired)
	combat.settled.connect(_attack_settled)
	pilot.watch_combat(combat)
	pilot.closed.connect(close_pilot)
	pilot.depart_asked.connect(_depart)
	pilot.jump_asked.connect(_jump)
	pilot.clearance_asked.connect(_clearance)
	pilot.nav_reset_asked.connect(_nav_reset)
	pilot.transponder_asked.connect(_switch_transponder)
	pilot.radar_asked.connect(_switch_radar)
	pilot.join_asked.connect(_join_vessel)
	pilot.circle_asked.connect(_circle_vessel)
	pilot.fuel_gift_asked.connect(_give_fuel)
	pilot.refuel_asked.connect(_request_refuel)
	pilot.thrust_asked.connect(func(setpoint: int, backward: bool) -> void:
		_command_thrust({"setpoint": setpoint, "backward": backward}))
	pilot.auto_asked.connect(_command_thrust.bind({}))
	pilot.hide()
	mfd_view = MfdView.new(texts)
	mfd_view.screen.aboard = aboard
	for unit in pilot.units:
		unit.screen.aboard = aboard
	add_child(mfd_view)
	mfd_view.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	mfd_view.closed.connect(_close_mfd)
	mfd_view.hide()
	talk_line = TalkLine.new()
	talk_line.texts = texts
	add_child(talk_line)
	talk_line.set_anchors_and_offsets_preset(Control.PRESET_CENTER_BOTTOM)
	talk_line.grow_horizontal = Control.GROW_DIRECTION_BOTH
	talk_line.grow_vertical = Control.GROW_DIRECTION_BEGIN
	talk_line.position.y -= 120
	talk_line.said.connect(aboard.say)
	talk_line.closed.connect(_sync_game_controls)
	awaited = pilot.settings.loading
	_build_loading()
	for path: String in [Texts.PATH, AboardView.SETTINGS, PilotView.SETTINGS, RadarPanel.SETTINGS]:
		_detail(texts.text("client.loading.file", {"file": path.get_file()}))
	_detail(texts.text("client.loading.position", {"place": _place_name}))
	patience.one_shot = true
	patience.wait_time = float(pilot.settings.get("loading_patience_s", 10))
	patience.timeout.connect(_impatient)
	add_child(patience)
	if follow_feed.start(feed.agent, feed.follow_arguments()):
		_received("agent", [])
		patience.start()
	else:
		_feed_ended()


## The gauge, its label and the line for a failure (3.6).
func _build_loading() -> void:
	loading = ColorRect.new()
	(loading as ColorRect).color = Color("#101924")
	add_child(loading)
	loading.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	var center := CenterContainer.new()
	loading.add_child(center)
	center.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	var column := VBoxContainer.new()
	column.custom_minimum_size.x = 472
	column.add_theme_constant_override("separation", 12)
	center.add_child(column)
	var title := Label.new()
	title.text = texts.text("client.loading.title")
	title.add_theme_font_size_override("font_size", 24)
	column.add_child(title)
	gauge = ProgressBar.new()
	gauge.max_value = awaited.size()
	gauge.show_percentage = false
	gauge.custom_minimum_size.y = 22
	column.add_child(gauge)
	loading_label = Label.new()
	loading_label.add_theme_color_override("font_color", Color("#b7c9da"))
	column.add_child(loading_label)
	loading_item = Label.new()
	loading_item.clip_text = true
	loading_item.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	loading_item.add_theme_font_size_override("font_size", 13)
	loading_item.add_theme_color_override("font_color", Color("#9fd8c2"))
	column.add_child(loading_item)
	loading_waiting = Label.new()
	loading_waiting.add_theme_color_override("font_color", Color("#7f9aab"))
	column.add_child(loading_waiting)
	loading_notice = Label.new()
	loading_notice.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	loading_notice.add_theme_color_override("font_color", Color("#ffb3a0"))
	column.add_child(loading_notice)
	_show_waiting()


## One more element loaded: it replaces the previous one on the single line.
func _detail(text: String) -> void:
	if loading_item == null:
		return
	loading_item.text = texts.text("client.loading.done", {"item": text})
	loaded.append(loading_item.text)


## The texts of the lines of the list, in order.
func loading_lines() -> Array[String]:
	return loaded.duplicate()


## The types awaited and not yet received.
func missing() -> Array[String]:
	var found: Array[String] = []
	for kind: String in awaited:
		if not kind in received:
			found.append(kind)
	return found


func _kinds(kinds: Array[String]) -> String:
	return ", ".join(kinds.map(func(kind: String) -> String:
		return texts.text("client.loading.kind." + kind)))


func _show_waiting() -> void:
	var left := missing()
	loading_waiting.text = "" if left.is_empty() \
			else texts.text("client.loading.waiting", {"kinds": _kinds(left)})


## The agent runs and a type is still missing after the patience: the server is named.
func _impatient() -> void:
	if loading != null and follow_feed.running() and not missing().is_empty():
		loading_notice.text = texts.text("client.loading.silent", {"kinds": _kinds(missing())})


## One more type of data received: the gauge moves and the lines of `details` are listed on its
## first reception only; once every awaited type has come, the aboard view replaces it.
func _received(kind: String, details: Array) -> void:
	if loading == null or not kind in awaited or kind in received:
		return
	_trace_connection("_received kind=%s before=%s/%s" % [kind, received.size(), awaited.size()])
	received.append(kind)
	for line: String in details:
		_detail(line)
	_show_waiting()
	gauge.value = received.size()
	loading_label.text = texts.text("client.loading.progress", {
		"label": texts.text("client.loading." + kind),
		"done": received.size(),
		"total": awaited.size(),
	})
	if received.size() < awaited.size():
		return
	patience.stop()
	loading.queue_free()
	loading = null
	loading_item = null
	aboard.show()
	_sync_game_controls()
	_trace_connection("loading_complete")


## Opens the pilot view over the aboard view (3.5).
func open_pilot() -> void:
	if pilot == null or loading != null or (mfd_view != null and mfd_view.visible):
		return
	pilot.show()
	_sync_game_controls()


## Opens the same view from the gunner's post.
func open_turret() -> void:
	open_pilot()
	if pilot != null and pilot.visible:
		pilot.man_turret(true)


func close_pilot() -> void:
	if pilot == null or not pilot.visible:
		return
	if pilot.manned:
		pilot.man_turret(false)
	pilot.hide()
	_sync_game_controls()


## An interaction declared by the plan opens its screen, when the client has one: the mapping is
## the client's, the identifier, the screen and the page come from the data.
func _use_interaction(_interaction_id: String, screen: String, index: int, page: String,
		subject: String) -> void:
	match screen:
		"pilot":
			open_pilot()
		"turret":
			open_turret()
		"mfd":
			_open_mfd(page, subject)
		"delivery_contracts":
			_open_counter("dialogue", subject.to_int())
		"commercial_terminal":
			_open_counter("terminal", subject.to_int())
		"port_information":
			_open_port_information()
		_:
			pass


## I opens the character's inventory anywhere aboard: the storage panel without its locker zone.
## The server shows personal items only at the locker, so the list is what the deck view carries,
## with the details the last locker visit gave.
func _open_inventory() -> void:
	if aboard == null or aboard.outside:
		return
	var known := {}
	for entry: Dictionary in _personal_carried_items:
		known[str(entry.get("id", ""))] = entry
	var carried: Array[Dictionary] = []
	for item: Dictionary in aboard.carried_items():
		var id := str(int(item.get("item", 0)))
		if known.has(id):
			carried.append(known[id])
			continue
		var key := str(item.get("designation", ""))
		carried.append({"id": id, "designation": texts.text(key), "designation_key": key,
				"sprite": str(item.get("sprite", "")),
				"description": texts.text(key + ".description") if not key.is_empty() else ""})
	_ensure_personal_storage_panel()
	personal_storage_panel.set_locker_shown(false)
	personal_storage_panel.configure(carried, [] as Array[Dictionary])
	personal_storage_panel.show()
	_sync_game_controls()


func _ensure_personal_storage_panel() -> void:
	if personal_storage_panel == null:
		personal_storage_panel = PersonalStoragePanel.new()
		personal_storage_panel.transfer_requested.connect(_on_personal_storage_transfer)
		personal_storage_panel.equip_requested.connect(_on_personal_storage_equip)
		personal_storage_panel.closed.connect(_close_personal_storage)
		add_child(personal_storage_panel)
		personal_storage_panel.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)


func _open_personal_storage() -> void:
	if aboard == null or aboard.outside:
		return
	_ensure_personal_storage_panel()
	personal_storage_panel.set_locker_shown(true)
	personal_storage_panel.configure(_personal_carried_items, _personal_stored_items)
	personal_storage_panel.show()
	_sync_game_controls()
	var room := aboard.captain_private_room()
	_personal_storage_run("query", func() -> Dictionary:
		return feed.personal_items_in(room))


func _on_personal_storage_transfer(item_id: String, target: String) -> void:
	if not item_id.is_valid_int():
		return
	var source := _personal_stored_items if target == "carried" else _personal_carried_items
	var index := source.find_custom(func(entry: Dictionary) -> bool: return entry.get("id") == item_id)
	if index < 0:
		return
	var room := aboard.captain_private_room()
	var moved: Dictionary = source[index]
	var equipped := bool(moved.get("equipped", false))
	# The item moves at once; the world's answer only corrects it if it refuses.
	source.remove_at(index)
	(_personal_carried_items if target == "carried" else _personal_stored_items).append(moved)
	personal_storage_panel.configure(_personal_carried_items, _personal_stored_items)
	if target == "carried":
		aboard.expect_item_move(int(item_id), "carried", {"item": int(item_id),
				"designation": str(moved.get("designation_key", "")), "sprite": str(moved.get("sprite", ""))})
	else:
		aboard.expect_item_move(int(item_id), "gone")
	_personal_storage_run("transfer", func() -> Dictionary:
		return feed.transfer_personal_item_in(room, int(item_id), target, equipped))


func _on_personal_storage_equip(item_id: String) -> void:
	if not item_id.is_empty() and not item_id.is_valid_int():
		return
	for entry: Dictionary in _personal_carried_items + _personal_stored_items:
		entry["equipped"] = not item_id.is_empty() and entry.get("id") == item_id
	personal_storage_panel.configure(_personal_carried_items, _personal_stored_items)
	var room := aboard.captain_private_room()
	_personal_storage_run("equip", func() -> Dictionary:
		return feed.unequip_personal_item() if item_id.is_empty() \
			else feed.equip_personal_item_in(room, int(item_id)))


## Runs the storage requests one after the other: a request made while another is on its way waits.
func _personal_storage_run(action: String, work: Callable) -> void:
	if _personal_storage_thread != null:
		_personal_storage_queue.append([action, work])
		return
	_personal_storage_action = action
	_personal_storage_thread = Thread.new()
	_personal_storage_thread.start(func() -> void:
		_personal_storage_done.call_deferred(action, work.call()))


func _personal_storage_done(action: String, answer: Dictionary) -> void:
	if _personal_storage_thread != null:
		_personal_storage_thread.wait_to_finish()
		_personal_storage_thread = null
	_personal_storage_action = ""
	if action in ["transfer", "equip"]:
		if answer.get("type") != "intent.result" or answer.get("outcome") != "accepted":
			if personal_storage_panel != null:
				personal_storage_panel.show_notice(texts.text(
						str(answer.get("reason", "log.write_refused")), answer.get("params", {})))
		# Once every move is answered, the server's lists become the truth again.
		if _personal_storage_queue.is_empty():
			_personal_storage_queue.append(["query", func() -> Dictionary:
				return feed.request("personal_items")])
	elif _personal_storage_queue.is_empty():
		_personal_storage_received(answer)
	if not _personal_storage_queue.is_empty():
		var next: Array = _personal_storage_queue.pop_front()
		_personal_storage_run(str(next[0]), next[1])


func _personal_storage_received(answer: Dictionary) -> void:
	if personal_storage_panel == null:
		return
	if answer.get("type") != "view" or answer.get("view") != "personal_items":
		personal_storage_panel.show_notice(texts.text(
						str(answer.get("reason", "client.feed_failed")), answer.get("params", {})))
		return
	_personal_carried_items.clear()
	_personal_stored_items.clear()
	for instance: Variant in answer.get("items", []):
		if not instance is Dictionary:
			continue
		var key := str(instance.get("designation", ""))
		var entry := _personal_item_entry(instance, texts.text(key), answer.get("equipped"))
		entry["designation_key"] = key
		entry["description"] = texts.text(key + ".description") if not key.is_empty() else ""
		entry["use_lines"] = _personal_item_use_lines(instance.get("uses", []))
		var location: Dictionary = instance.get("location", {})
		if location.get("kind", "") == "locker":
			_personal_stored_items.append(entry)
		else:
			_personal_carried_items.append(entry)
	personal_storage_panel.set_capacities(int(answer.get("carried_capacity", 0)),
			int(answer.get("locker_capacity", 0)))
	personal_storage_panel.configure(_personal_carried_items, _personal_stored_items)


## JSON numbers arrive as floats: the id is written from its integer, or the panel would send "7.0".
static func _personal_item_entry(instance: Dictionary, name: String,
		equipped_id: Variant) -> Dictionary:
	var entry: Dictionary = instance.duplicate(true)
	entry["id"] = str(int(instance.get("id", 0)))
	entry["designation"] = name
	entry["sprite"] = str(instance.get("sprite", ""))
	entry["equipable"] = bool(instance.get("equipable", false))
	entry["equipped"] = _personal_item_is_equipped(int(instance.get("id", 0)), equipped_id)
	return entry


## Each catalogue function becomes one translated line; a service parameter is a translated name.
func _personal_item_use_lines(uses: Variant) -> PackedStringArray:
	var lines := PackedStringArray()
	if not uses is Array:
		return lines
	for use: Variant in uses:
		if not use is Dictionary:
			continue
		var params: Dictionary = {}
		for name: String in use.get("params", {}):
			var value: Variant = use.params[name]
			params[name] = texts.text("service." + str(value)) if name == "service" \
					else str(int(value)) if value is float and value == floorf(value) else str(value)
		lines.append(texts.text("item.use." + str(use.get("name", "")), params))
	return lines


static func _personal_item_is_equipped(item_id: int, equipped_id: Variant) -> bool:
	return equipped_id != null and item_id == int(equipped_id)


func _close_personal_storage() -> void:
	if personal_storage_panel != null:
		personal_storage_panel.hide()
	if aboard != null:
		_sync_game_controls()


func _open_counter(start: String, issuer := 0) -> void:
	if counter_desk != null or aboard == null or aboard.outside:
		return
	var available := aboard.faction_clerk_available(issuer) if issuer > 0 else aboard.clerk_available()
	if start == "dialogue" and not available:
		return
	counter_desk = CounterDesk.new()
	counter_desk.feed = feed
	counter_desk.texts = texts
	counter_desk.clerk_available = available
	# Every faction's counter at this station opens the station-wide contract view.
	counter_desk.issuer = issuer
	add_child(counter_desk)
	counter_desk.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	counter_desk.closed.connect(_close_counter)
	counter_desk.open(start)


func _close_counter() -> void:
	if counter_desk != null:
		counter_desk.queue_free()
		counter_desk = null


func _open_port_information() -> void:
	if port_information != null or aboard == null or aboard.outside:
		return
	var image := aboard.port_information_data()
	if image.layout.is_empty():
		return
	port_information = PortInformationScene.instantiate()
	port_information.texts = texts
	port_information.configure(image.layout, image.vessels, image.room, int(image.dock), image.player_position)
	add_child(port_information)
	port_information.closed.connect(_close_port_information)
	_sync_game_controls()


func _close_port_information() -> void:
	if port_information != null:
		port_information.queue_free()
		port_information = null
	if aboard != null:
		_sync_game_controls()


func _open_mfd(page: String, subject := "") -> void:
	if mfd_view == null or pilot == null or aboard == null or page.is_empty():
		return
	if not mfd_view.show_page(page, pilot.sky, pilot.settings, subject):
		return
	_sync_game_controls()


func _close_mfd() -> void:
	if aboard != null and (pilot == null or not pilot.visible):
		_sync_game_controls()


## Cargo operations (ramp, placement, delivery) run one at a time off the main thread; one asked
## meanwhile waits its turn, none is refused or lost.
func _cargo_run(kind: String, work: Callable) -> void:
	if _cargo_thread != null:
		_cargo_queue.append([kind, work])
		TraceLog.write("action", "cargo %s queued behind %s (%d waiting)" % [
				kind, _cargo_kind, _cargo_queue.size()])
		return
	_cargo_kind = kind
	_cargo_thread = Thread.new()
	_cargo_thread.start(func() -> void:
		TraceLog.write("action", "cargo %s started" % kind)
		_cargo_done.call_deferred(work.call()))


## Unloads the carried container from its slot to the drop zone: a handling task of direction 1,
## one transfer (specs/noyau/manutention-et-chargement.md, R18).
func _deliver_cargo(container: int, _quantity: int) -> void:
	_cargo_run("delivery", func() -> Dictionary:
		return _about(container, _unload(container)))


func _unload(container: int) -> Dictionary:
	return feed.handling_transfer(container, 1, 0)


## `answer` marked with the container it is about: several cargo operations can follow one
## another, and the view must give each answer to the right crate.
func _about(container: int, answer: Dictionary) -> Dictionary:
	var marked := answer.duplicate()
	marked["container"] = container
	return marked


## Puts the carried container on a hold slot: one transfer, one fact (R9).
func _place_container(container: int, slot: int) -> void:
	_cargo_run("placement", func() -> Dictionary:
		return _about(container, feed.handling_transfer(container, 0, slot)))


func _cargo_done(answer: Dictionary) -> void:
	if _cargo_thread != null:
		_cargo_thread.wait_to_finish()
		_cargo_thread = null
	var kind := _cargo_kind
	_cargo_kind = ""
	TraceLog.write("action", "cargo %s done: container=%s %s %s" % [kind,
			answer.get("container", "?"), answer.get("outcome", answer.get("type", "?")),
			answer.get("reason", answer.get("code", ""))])
	if aboard != null:
		if kind == "placement":
			aboard.placement_result(answer)
		elif kind == "delivery":
			aboard.delivery_result(answer)
	if not _cargo_queue.is_empty():
		var next: Array = _cargo_queue.pop_front()
		_cargo_run(str(next[0]), next[1])


## The aboard view is frozen exactly while a view covers it; derived each frame, so that no
## opening or closing path can leave it frozen.
func _process(delta: float) -> void:
	if aboard == null:
		return
	_datapad_clock += delta
	_datapad_poll += delta
	if loading == null and _datapad_poll >= float(datapad.settings.poll_seconds):
		_datapad_poll = 0.0
		_read_datapad()
	if datapad_view != null:
		datapad_view.seconds = _datapad_clock
		datapad_view.where = _datapad_where()
	_sync_game_controls()


func _sync_game_controls() -> void:
	if aboard == null:
		return
	aboard.frozen = loading != null \
		or (pilot != null and pilot.visible) \
		or (mfd_view != null and mfd_view.visible) \
		or (datapad_view != null and datapad_view.visible) \
		or (counter_desk != null and counter_desk.visible) \
		or (port_information != null and port_information.visible) \
		or (personal_storage_panel != null and personal_storage_panel.visible) \
		or (talk_line != null and talk_line.visible)
	if pilot != null:
		aboard.draw_deck(not pilot.visible)
		aboard.red_share = pilot.red_share
		pilot.covered = loading != null or (datapad_view != null and datapad_view.visible)
	if not aboard.frozen:
		var focused := get_viewport().gui_get_focus_owner()
		if focused != null:
			focused.release_focus()


## Tab opens the Datapad even when a button holds the focus (the GUI would otherwise take Tab to move
## the focus and the key would never reach `_unhandled_input`).
func _input(event: InputEvent) -> void:
	if event is InputEventKey and event.pressed and not event.echo and aboard != null:
		if talk_line != null and talk_line.visible:
			if event.keycode == KEY_ESCAPE:
				talk_line.close()
				get_viewport().set_input_as_handled()
			return
		if event.keycode in [KEY_ENTER, KEY_KP_ENTER] and _can_talk():
			talk_line.open()
			get_viewport().set_input_as_handled()
			_sync_game_controls()
			return
		# The alarm is heard all over the vessel: its key works everywhere.
		if event.physical_keycode == KEY_K and pilot != null and pilot.alarms.sounding > 0 \
				and not pilot.typing() and not get_viewport().gui_get_focus_owner() is LineEdit:
			pilot.silence_alarm()
			get_viewport().set_input_as_handled()
			return
		if event.keycode == KEY_TAB:
			_toggle_datapad()
			get_viewport().set_input_as_handled()
			_sync_game_controls()
			return
		elif event.keycode == KEY_ESCAPE and datapad_view != null:
			_toggle_datapad()
			get_viewport().set_input_as_handled()
			_sync_game_controls()
			return
		if mfd_view != null and mfd_view.visible \
				and (event.keycode == KEY_ESCAPE or event.physical_keycode == KEY_E):
			mfd_view.close()
			_sync_game_controls()
			get_viewport().set_input_as_handled()
			return
		# Closing and pilot shortcuts must also work while a GUI button holds focus.
		_unhandled_input(event)
		if get_viewport().is_input_handled():
			_sync_game_controls()
			return
		_sync_game_controls()
		if not aboard.frozen:
			aboard.handle_game_input(event)


## Enter opens the talk line unless a menu or a screen already takes that key.
func _can_talk() -> bool:
	return (aboard.has_players_at_hand() or not pilot.linked_vessels().is_empty()) \
			and not aboard.menu_open() and loading == null \
			and (not aboard.frozen or pilot.visible) \
			and not (mfd_view.visible or datapad_view != null)


func _unhandled_input(event: InputEvent) -> void:
	if event is InputEventKey and event.pressed and not event.echo \
			and event.keycode == KEY_ESCAPE and port_information != null:
		_close_port_information()
		get_viewport().set_input_as_handled()
		return
	if event is InputEventKey and event.pressed and not event.echo \
			and event.keycode == KEY_ESCAPE and counter_desk != null:
		counter_desk.leave()
		get_viewport().set_input_as_handled()
		return
	# The view aboard does not listen by itself: the mouse reaches it here, once the buttons and
	# the views above it have had their turn.
	if event is InputEventMouse and aboard != null and not aboard.frozen:
		aboard.handle_game_input(event)
		return
	if pilot == null or not pilot.visible:
		return
	if event is InputEventKey and event.pressed and pilot.take_key(event):
		get_viewport().set_input_as_handled()
		return
	if event is InputEventKey and event.pressed and not event.echo \
			and event.physical_keycode == KEY_V and not pilot.manned:
		pilot.turn_eyes()
		get_viewport().set_input_as_handled()
	elif event is InputEventKey and event.pressed and not event.echo \
			and (event.keycode == KEY_ESCAPE or event.physical_keycode == KEY_E):
		if not (event.keycode == KEY_ESCAPE and not pilot.manned and pilot.look_outside()):
			close_pilot()
		get_viewport().set_input_as_handled()


## Asks the agent to move the character, off the main thread; the result goes to the aboard view.
## A move asked while another runs waits for it (only the latest waits): the main thread never
## blocks on the agent.
func _move(room: String) -> void:
	if _move_thread != null:
		_move_next = room
		return
	_move_thread = Thread.new()
	_move_thread.start(func() -> void: _move_done.call_deferred(feed.move(room)))


func _move_done(answer: Dictionary) -> void:
	if _move_thread != null:
		_move_thread.wait_to_finish()
		_move_thread = null
	if aboard != null:
		aboard.move_result(answer)
	if not _move_next.is_empty():
		var next := _move_next
		_move_next = ""
		_move(next)


func _report_projectile_hit(member: int, name: String) -> void:
	_hit_queue.append(["crew", member, name])
	_send_next_hit()


func _report_clerk_hit(counter: int) -> void:
	_hit_queue.append(["clerk", counter, ""])
	_send_next_hit()


func _report_faction_clerk_hit(counter: int, issuer: int) -> void:
	_hit_queue.append(["faction_clerk", counter, issuer])
	_send_next_hit()


func _report_station_npc_hit(handle: int) -> void:
	_hit_queue.append(["station_npc", handle, ""])
	_send_next_hit()


func _report_contact(kind: int, target: int, aux: int, room: String,
		station: bool, shot: bool, counter: bool) -> void:
	_hit_queue.append(["contact", kind, target, aux, room, station, shot, counter])
	_send_next_hit()


func _report_contact_repair(target: int, room: String, station: bool) -> void:
	_hit_queue.append(["contact_repair", target, room, station])
	_send_next_hit()


func _report_door_event(action: String, station: bool, first: String, second: String,
		side: int, generation: int) -> void:
	_hit_queue.append(["door", action, station, first, second, side, generation])
	_send_next_hit()


func _report_station_shot(module: int, x_mm: int, y_mm: int) -> void:
	_hit_queue.append(["station_shot", module, x_mm, y_mm])
	_send_next_hit()


func _report_police_escort(module: int, x: int, y: int, arrived: bool) -> void:
	_hit_queue.append(["station_police_escort", module, x, y, arrived])
	_send_next_hit()


func _pay_police_bail() -> void:
	_hit_queue.append(["station_police_bail"])
	_send_next_hit()


func _report_police_contact(handle: int) -> void:
	_hit_queue.append(["station_police_contact", handle])
	_send_next_hit()


func _report_station_presence(module: int, x_mm: int, y_mm: int, armed: bool,
		present: bool) -> void:
	_hit_queue.append(["station_presence", module, x_mm, y_mm, armed, present])
	_send_next_hit()


func _report_station_passer_hit(slot: int, x_mm: int, y_mm: int) -> void:
	_hit_queue.append(["station_passer", slot, x_mm, y_mm])
	_send_next_hit()


func _take_uniform(member: int) -> void:
	_hit_queue.append(["take", member, ""])
	_send_next_hit()


func _take_station_uniform(handle: int) -> void:
	_hit_queue.append(["station_take", handle, ""])
	_send_next_hit()


func _transfer_item(item: int, target: String, to: int) -> void:
	_hit_queue.append(["transfer", item, target, to])
	_send_next_hit()


func _wear_outfit(uniform: int) -> void:
	_hit_queue.append(["wear", uniform, ""])
	_send_next_hit()


func _order_clinic_care(module: int) -> void:
	_hit_queue.append(["clinic_care", module])
	_send_next_hit()


func _order_need(value: bool, kind: String) -> void:
	_hit_queue.append([kind, value])
	_send_next_hit()


func _order_canteen_meal(module: int) -> void:
	_hit_queue.append(["canteen_meal", module])
	_send_next_hit()


func _order_shop_item(module: int, offer: int) -> void:
	_hit_queue.append(["shop_item", module, offer])
	_send_next_hit()


func _order_vessel(module: int, offer: int, trade_in: bool) -> void:
	_hit_queue.append(["shop_vessel", module, offer, trade_in])
	_send_next_hit()


func _order_equipment(module: int, offer: int) -> void:
	_hit_queue.append(["shop_equipment", module, offer])
	_send_next_hit()


func _command_vessel(module: int, vessel: int) -> void:
	_hit_queue.append(["command_vessel", module, vessel])
	_send_next_hit()


func _quest(kind: String, handle: int) -> void:
	_hit_queue.append([kind, handle, ""])
	_send_next_hit()


func _quests_received(quests: Array, tick: int) -> void:
	var fresh := datapad.ingest_quests(quests, tick)
	_refresh_datapad()
	for notice: Dictionary in fresh:
		_notify(notice)


func _send_next_hit() -> void:
	if _hit_thread != null or _hit_queue.is_empty():
		return
	var next: Array = _hit_queue.pop_front()
	_hit_thread = Thread.new()
	_hit_thread.start(func() -> void:
		var answer: Dictionary
		match str(next[0]):
			"contact": answer = feed.contact(int(next[1]), int(next[2]), int(next[3]),
					str(next[4]), bool(next[5]), bool(next[6]), bool(next[7]))
			"contact_repair": answer = feed.contact_repair(int(next[1]), str(next[2]),
					bool(next[3]))
			"station_presence": answer = feed.station_presence(int(next[1]), int(next[2]),
					int(next[3]), bool(next[4]), bool(next[5]))
			"station_police_escort": answer = feed.police_escort(int(next[1]), int(next[2]), int(next[3]), bool(next[4]))
			"station_police_bail": answer = feed.police_bail()
			"meal_eat": answer = feed.meal_eat(bool(next[1]))
			"rest_change": answer = feed.rest_change(bool(next[1]))
			"recover": answer = feed.recover()
			"crew_invite": answer = feed.crew_invite(str(next[1]))
			"crew_answer": answer = feed.crew_answer(bool(next[1]))
			"crew_leave": answer = feed.crew_leave()
			"crew_dismiss": answer = feed.crew_dismiss(int(next[1]))
			"interception": answer = feed.interception_resolve(str(next[1]), next[2])
			"torpedo": answer = feed.torpedo_launch()
			"canteen_meal":
				answer = feed.canteen_meal(int(next[1]))
				if answer.get("outcome") == "accepted":
					answer["balance_reading"] = feed.request("balance")
			"clinic_care":
				answer = feed.clinic_care(int(next[1]))
				if answer.get("outcome") == "accepted":
					answer["balance_reading"] = feed.request("balance")
			"shop_item":
				answer = feed.shop_item(int(next[1]), int(next[2]))
				if answer.get("outcome") == "accepted":
					answer["balance_reading"] = feed.request("balance")
			"shop_vessel":
				answer = feed.shop_vessel(int(next[1]), int(next[2]), bool(next[3]))
				if answer.get("outcome") == "accepted":
					answer["balance_reading"] = feed.request("balance")
			"shop_equipment":
				answer = feed.shop_equipment(int(next[1]), int(next[2]))
				if answer.get("outcome") == "accepted":
					answer["balance_reading"] = feed.request("balance")
			"command_vessel": answer = feed.command_vessel(int(next[1]), int(next[2]))
			"station_police_contact": answer = feed.police_contact(int(next[1]))
			"door": answer = feed.door_event(str(next[1]), bool(next[2]), str(next[3]),
					str(next[4]), int(next[5]), int(next[6]))
			"station_shot": answer = feed.station_shot(int(next[1]), int(next[2]), int(next[3]))
			"station_passer": answer = feed.station_passer_hit(int(next[1]), int(next[2]), int(next[3]))
			"clerk": answer = feed.clerk_hit(int(next[1]))
			"faction_clerk": answer = feed.clerk_hit(int(next[1]), int(next[2]))
			"station_npc": answer = feed.station_character_hit(int(next[1]))
			"take": answer = feed.uniform_take(int(next[1]))
			"station_take": answer = feed.station_uniform_take(int(next[1]))
			"wear": answer = feed.outfit_wear(int(next[1]))
			"transfer": answer = feed.transfer_personal_item(int(next[1]), str(next[2]), int(next[3]))
			"quest_accept", "quest_deliver": answer = feed.quest(str(next[0]), int(next[1]))
			_: answer = feed.projectile_hit(int(next[1]))
		var done_kind := "contact_counter" if next[0] == "contact" and bool(next[7]) \
				else str(next[0]) if next[0] != "door" else "door_" + str(next[1])
		if next[0] == "contact_repair":
			done_kind = "contact_repair:%d" % int(next[1])
		_hit_done.call_deferred(done_kind, answer))


func _hit_done(kind: String, answer: Dictionary) -> void:
	_hit_thread.wait_to_finish()
	_hit_thread = null
	if aboard != null and kind == "command_vessel":
		aboard.vessel_shop_result(answer, false)
	if aboard != null and kind in ["canteen_meal", "clinic_care", "shop_item", "shop_vessel", "shop_equipment"]:
		if kind == "shop_item":
			aboard.shop_item_result(answer)
		elif kind == "shop_vessel":
			aboard.vessel_shop_result(answer, true)
		elif kind == "shop_equipment":
			aboard.equipment_shop_result(answer)
		elif kind == "clinic_care":
			aboard.clinic_care_result(answer)
		else:
			aboard.canteen_meal_result(answer)
		if answer.get("outcome") == "accepted":
			datapad.ingest_balance(answer.get("balance_reading", {}))
			_refresh_datapad()
	if aboard != null and kind in ["station_police_escort", "station_police_bail"]:
		aboard.police_custody_result(kind, answer)
	if aboard != null and kind.begins_with("door_"):
		aboard.door_result(kind.trim_prefix("door_"), answer)
	if aboard != null and kind == "station_police_contact":
		aboard.police_contact_result(answer)
	if aboard != null and kind.begins_with("contact_repair:"):
		aboard.object_repair_result(int(kind.trim_prefix("contact_repair:")), answer)
	if aboard != null and kind.begins_with("transfer:") and answer.get("outcome") != "accepted":
		aboard.item_move_refused(int(kind.trim_prefix("transfer:")))
		aboard.show_action_refusal(answer)
	if aboard != null and kind == "contact" and answer.get("outcome") != "accepted":
		aboard.show_action_refusal(answer)
	if aboard != null and (kind in ["take", "station_take", "wear", "quest_accept", "quest_deliver"] or kind.begins_with("station_")) \
			and answer.get("outcome") != "accepted":
		aboard.show_action_refusal(answer)
	if aboard != null and kind.begins_with("crew_"):
		if answer.get("outcome") != "accepted":
			aboard.show_action_refusal(answer)
		elif kind == "crew_invite":
			_announce(texts.text("client.crew.invitation_sent"))
	if aboard != null and kind in ["meal_eat", "rest_change", "recover"] \
			and answer.get("outcome") != "accepted":
		aboard.need_refused(kind, answer)
	_send_next_hit()


## Sends an order to a crew member, off the main thread; the answer goes to the aboard view.
func _order(member: int, kind: String, room: String) -> void:
	_send_order(member, kind, room, false)


## Sends an order selected at an intercom. It is the same server intention with the intercom
## marker; the kernel, not the client, decides whether the member can receive it.
func _intercom_order(member: int, kind: String, room: String) -> void:
	_send_order(member, kind, room, true)


## One order at a time reaches the agent; the others wait their turn, none is lost.
func _send_order(member: int, kind: String, room: String, intercom: bool) -> void:
	if _order_thread != null:
		_order_queue.append([member, kind, room, intercom])
		return
	_order_thread = Thread.new()
	_order_thread.start(func() -> void:
		_order_done.call_deferred(feed.order(member, kind, room, intercom)))


func _order_done(answer: Dictionary) -> void:
	if _order_thread != null:
		_order_thread.wait_to_finish()
		_order_thread = null
	if aboard != null:
		aboard.order_result(answer)
	if not _order_queue.is_empty():
		var next: Array = _order_queue.pop_front()
		_send_order(int(next[0]), str(next[1]), str(next[2]), bool(next[3]))


## Sends the departure order, off the main thread; the answer goes to the PLAN pages.
func _depart(to: String, acceleration_mm_s2: int) -> void:
	if _depart_thread != null:
		return
	_depart_thread = Thread.new()
	_depart_thread.start(func() -> void:
		_depart_done.call_deferred(feed.depart(to, acceleration_mm_s2)))


## Sends the clearance order, off the main thread; the answer goes to the PLAN pages.
func _clearance(to: String, acceleration_mm_s2: int, distance_m: int) -> void:
	if _depart_thread != null:
		return
	_depart_thread = Thread.new()
	_depart_thread.start(func() -> void:
		_depart_done.call_deferred(feed.clearance(to, acceleration_mm_s2, distance_m)))


## Sends RESET NAV, off the main thread; the answer goes to the PLAN pages.
func _nav_reset() -> void:
	if _depart_thread != null:
		return
	_depart_thread = Thread.new()
	_depart_thread.start(func() -> void:
		_depart_done.call_deferred(feed.nav_reset()))


## Switches the transponder, off the main thread; the answer goes to the pages.
func _switch_transponder(on: bool) -> void:
	if _depart_thread != null:
		return
	_depart_thread = Thread.new()
	_depart_thread.start(func() -> void:
		_depart_done.call_deferred(feed.transponder(on)))


## Lets the radar send or only listen, off the main thread; the answer goes to the pages.
func _switch_radar(on: bool) -> void:
	if _depart_thread != null:
		return
	_depart_thread = Thread.new()
	_depart_thread.start(func() -> void:
		_depart_done.call_deferred(feed.radar(on)))


## Sends the order to join the vessel of another player, off the main thread; the answer goes to the
## pages, as that of a departure.
func _join_vessel(registration: String, acceleration_mm_s2: int) -> void:
	if _depart_thread != null:
		return
	_depart_thread = Thread.new()
	_depart_thread.start(func() -> void:
		_depart_done.call_deferred(feed.vessel_join(registration, acceleration_mm_s2)))


## Sends the order to go around the vessel joined, off the main thread; the answer goes to the pages.
func _circle_vessel(radius_m: int, lap_s: int, retrograde: bool) -> void:
	if _depart_thread != null:
		return
	_depart_thread = Thread.new()
	_depart_thread.start(func() -> void:
		_depart_done.call_deferred(feed.vessel_circle(radius_m, lap_s, retrograde)))


## Sends fuel to the vessel alongside, off the main thread; the answer goes to the pages.
func _give_fuel(registration: String, quantity_kg: int) -> void:
	if _depart_thread != null:
		return
	_depart_thread = Thread.new()
	_depart_thread.start(func() -> void:
		_depart_done.call_deferred(feed.fuel_give(registration, quantity_kg)))


## Calls a tanker, off the main thread; the answer goes to the pages.
func _request_refuel() -> void:
	if _depart_thread != null:
		return
	_depart_thread = Thread.new()
	_depart_thread.start(func() -> void:
		_depart_done.call_deferred(feed.refuel_request()))


## Sends the jump order, off the main thread; the answer goes to the PLAN pages as a departure's.
func _jump(to: String, overdrive_pct: int, orbit: Dictionary) -> void:
	if _depart_thread != null:
		return
	_depart_thread = Thread.new()
	_depart_thread.start(func() -> void:
		_depart_done.call_deferred(feed.jump(to, overdrive_pct, orbit)))


var _thrust_thread: Thread
## The last order of the lever given while another was on its way; null without one.
var _thrust_waiting: Variant = null


## Sends an order of the thrust lever, off the main thread. While one is on its way, only the last
## given waits for its turn: the others are already out of date.
func _command_thrust(order: Dictionary) -> void:
	if _thrust_thread != null:
		_thrust_waiting = order
		return
	_thrust_thread = Thread.new()
	_thrust_thread.start(func() -> void:
		_thrust_done.call_deferred(feed.vessel_thrust(order)))


func _thrust_done(answer: Dictionary) -> void:
	if _thrust_thread != null:
		_thrust_thread.wait_to_finish()
		_thrust_thread = null
	if _thrust_waiting != null:
		var order: Dictionary = _thrust_waiting
		_thrust_waiting = null
		_command_thrust(order)
	elif pilot != null:
		pilot.thrust_result(answer)


func _depart_done(answer: Dictionary) -> void:
	if _depart_thread != null:
		_depart_thread.wait_to_finish()
		_depart_thread = null
	if pilot != null:
		pilot.depart_result(answer)


func _exit_tree() -> void:
	if _personal_storage_thread != null:
		_personal_storage_thread.wait_to_finish()
		_personal_storage_thread = null
	if _move_thread != null:
		_move_thread.wait_to_finish()
		_move_thread = null
	if _depart_thread != null:
		_depart_thread.wait_to_finish()
		_depart_thread = null
	if _thrust_thread != null:
		_thrust_thread.wait_to_finish()
		_thrust_thread = null
	if _order_thread != null:
		_order_thread.wait_to_finish()
		_order_thread = null
	if _hit_thread != null:
		_hit_thread.wait_to_finish()
		_hit_thread = null


func _aboard_message(message: Dictionary) -> void:
	_trace_connection("aboard tick=%s state=%s room=%s" % [
		message.get("tick", "?"), message.get("state", "?"),
		message.get("me", {}).get("room", "?")])
	if aboard != null:
		if aboard.state == "ended":
			_trace_connection("follow resumed on aboard tick=%s" % message.get("tick", "?"))
		_follow_retry.stop()
		var before: Dictionary = aboard.interception
		var kept_out: bool = before.get("kept_out", false)
		aboard.receive(message)
		if aboard.interception.get("kept_out", false) and not kept_out:
			_announce(texts.text("client.pilot.kept_out_mute" if aboard.interception.get("mute", false)
					else "client.pilot.kept_out_navy"))
		_tell_summons(before, aboard.interception)
		_tell_inspection(before.get("inspection", {}), aboard.interception.get("inspection", {}))
		watch_face.receive(message)
		combat.following = aboard.is_guest()
		combat.take(message, pilot.sky.time_rate)
		if port_information != null:
			if message.get("state", "") == "aboard":
				port_information.update_vessels(message.get("docked_vessels", []))
				var location := aboard.port_information_data()
				port_information.update_player(location.room, location.player_position)
			else:
				_close_port_information()
		if counter_desk != null:
			counter_desk.set_clerk_available(aboard.faction_clerk_available(counter_desk.issuer)
				if counter_desk.issuer > 0 else aboard.clerk_available())
		if loading != null and not "aboard" in received:
			_received("aboard", _aboard_details(message))


func _radar_image(message: Dictionary) -> void:
	if pilot != null and pilot.take_radar(message):
		var line := texts.text("client.loading.blips", {"count": message.blips.size()}) \
				if message.state == "on" else texts.text("client.radar." + str(message.state))
		_received("radar", [line])


func _sky_message(message: Dictionary) -> void:
	_last_sky = message.duplicate(true)
	if aboard != null:
		aboard.take_sky(_last_sky)
	if pilot != null:
		pilot.take_sky(message)
		var lines := []
		for body: Dictionary in message.get("bodies", []):
			lines.append(texts.text("client.loading.body", {"body": texts.text(str(body.body)),
				"km": Figures.whole(float(body.radius_m) / 1000.0)}))
		_received("sky", lines)


func _pilot_message(message: Dictionary) -> void:
	_trace_connection("pilot tick=%s state=%s flight=%s berth=%s" % [
		message.get("tick", "?"), message.get("state", "?"),
		not message.get("flight", {}).is_empty(),
		message.get("vessel", {}).get("berth", "?")])
	if message.get("state") == "on":
		_last_pilot = message.duplicate(true)
	if aboard != null:
		aboard.take_pilot(message)
	if pilot != null:
		pilot.take_pilot(message, Time.get_ticks_msec())
		_received("pilot", _pilot_details(message))


func _port_layout_message(message: Dictionary) -> void:
	_last_port_layout = message.duplicate(true)
	if aboard != null:
		aboard.take_port_layout(message)


func _systems_message(message: Dictionary) -> void:
	_trace_connection("systems tick=%s state=%s flight=%s" % [
		message.get("tick", "?"), message.get("state", "?"),
		not message.get("flight", {}).is_empty()])
	if message.get("state") == "on":
		_last_systems = message.duplicate(true)
	if aboard != null:
		aboard.take_systems(message)
	if pilot != null:
		pilot.take_systems(message, Time.get_ticks_msec())
		pilot.take_radar({
			"type": "radar",
			"tick": message.get("tick", 0),
			"state": message.get("radar", "unavailable"),
			"blips": message.get("blips", []),
		})


## The lines of the first `aboard` message: plan, crew, room of the character.
func _aboard_details(message: Dictionary) -> Array:
	if message.get("state") != "aboard":
		return [texts.text("client.aboard.ashore")]
	var plan: Dictionary = message.get("plan", {})
	return [
		texts.text("client.loading.plan", {"pieces": plan.get("pieces", []).size()}),
		texts.text("client.loading.crew", {"count": message.get("crew", []).size()}),
		texts.text("client.loading.room",
			{"room": aboard.room_name(str(message.get("me", {}).get("room", "")))}),
	]


## The lines of the first `pilot` message: central body, flight.
func _pilot_details(message: Dictionary) -> Array:
	if message.get("state") != "on":
		return [texts.text("client.radar.unavailable")]
	var flight: Dictionary = message.get("flight", {})
	return [
		texts.text("client.loading.frame", {"body": texts.text(str(message.get("frame", "")))}),
		texts.text("client.loading.flight", {"from": texts.place(flight.from),
				"to": texts.place(flight.to)})
				if not flight.is_empty() else texts.text("client.pilot.no_flight"),
	]


## The agent has ended: the aboard view and the pilot view say so; while loading, the gauge
## stays, the reason under it.
func _feed_ended() -> void:
	_trace_connection("follow ended; retry in %.1f s" % follow_retry_seconds)
	if aboard != null:
		aboard.end()
	if pilot != null:
		pilot.end()
	if loading != null:
		loading_notice.text = texts.text("client.feed_ended")
	if aboard != null and feed.configured():
		_follow_retry.start(follow_retry_seconds)


func _retry_follow() -> void:
	if aboard == null or follow_feed.running() or not feed.configured():
		return
	_trace_connection("follow retry")
	if not follow_feed.start(feed.agent, feed.follow_arguments()):
		_follow_retry.start(follow_retry_seconds)


## The Datapad opens at any time (B8): Tab shows or hides it.
func _toggle_datapad() -> void:
	if datapad_view != null:
		datapad_view.queue_free()
		datapad_view = null
		return
	datapad_view = DatapadView.new()
	datapad_view.setup(datapad, texts)
	datapad_view.where = _datapad_where()
	datapad_view.close_requested.connect(_close_partial)
	add_child(datapad_view)
	# A portable terminal, centred on the screen.
	datapad_view.set_anchors_and_offsets_preset(Control.PRESET_CENTER)
	_read_datapad()


func _datapad_where() -> Dictionary:
	return {"aboard": not aboard.outside, "docked": aboard.docked, "in_space": aboard.outside and not aboard.docked}


## Reads the contracts off the main thread; the Datapad derives its notifications from the reading.
func _read_datapad() -> void:
	if not feed.configured():
		datapad.fail(texts.text("client.datapad.contracts.no_link"))
		_refresh_datapad()
		return
	if _datapad_thread != null:
		return
	_datapad_thread = Thread.new()
	var with_logbook := datapad_view != null
	_datapad_thread.start(func() -> void:
		var contracts := feed.request("delivery_contracts")
		var book := feed.request("logbook") if with_logbook else {}
		var balance := feed.request("balance")
		_datapad_read.call_deferred(contracts, book, balance))


func _datapad_read(answer: Dictionary, book: Dictionary = {}, balance: Dictionary = {}) -> void:
	if _datapad_thread != null:
		_datapad_thread.wait_to_finish()
		_datapad_thread = null
	if not balance.is_empty():
		datapad.ingest_balance(balance)
	if book.get("type") == "view":
		datapad.logbook_refusal = ""
		datapad.logbook_lines = LogbookPanel.entry_lines(book, texts)
	elif book.get("type") == "refusal":
		datapad.logbook_refusal = str(book.get("reason", ""))
	if answer.get("type") != "view":
		datapad.fail(str(answer.get("reason", answer.get("type", ""))))
		_refresh_datapad()
		return
	var fresh := datapad.ingest(answer)
	_refresh_datapad()
	for notice: Dictionary in fresh:
		_notify(notice)


func _refresh_datapad() -> void:
	if datapad_view != null:
		datapad_view.refresh()
	if aboard != null and datapad.balance_read:
		aboard.show_balance(Amounts.credit(datapad.available, datapad.balance_decimals))


func _attack_began() -> void:
	if Combat.joined(combat.attack):
		_alert(texts.text("client.combat.surprise", {"seconds": ceili(combat.warning_s)})
				if combat.warned() else texts.text("client.combat.expected"))
		return
	_alert(texts.text("client.combat.detected", {"seconds": ceili(combat.contact_s)})
			if combat.approaching() and combat.navy() == ""
			else texts.text(combat.wording("began"), {"state": combat.navy()}))


## The attacker seen coming is now in range.
func _attacker_reached() -> void:
	if combat.navy() == "":
		_alert(texts.text("client.combat.began"))


func _shot_heard(ours: bool) -> void:
	if ours:
		pilot.sound.play("bolt")


func _impact_heard(ours: bool, _at: Vector3) -> void:
	if ours:
		pilot.sound.play("impact")


## The one launched here is taken off the vessel by the kernel.
func _torpedo_away(from_here: bool) -> void:
	pilot.sound.play("torpedo")
	if from_here:
		_hit_queue.append(["torpedo"])
		_send_next_hit()


func _blast_heard(_at: Vector3) -> void:
	pilot.sound.play("blast")


func _attack_concluded(outcome: String) -> void:
	_alert(texts.text(combat.wording("outcome." + outcome)))


## The fight is told to the players of the crew only.
func _tell_crew(payload: Dictionary) -> void:
	if not aboard.players.get("crew", []).is_empty():
		follow_feed.tell("combat", payload)


## What the game of another player tells: its part of the fight, or its character's doings. What
## is said out of the character's sight is written on the status line.
func _heard(message: Dictionary) -> void:
	if aboard == null:
		return
	var payload: Dictionary = message.get("payload", {})
	if message.get("kind") == "combat":
		combat.hear(payload)
		return
	var name := str(message.get("from", ""))
	if message.has("vessel"):
		_announce(texts.text("client.talk.radio", {"name": name, "vessel": str(message.vessel),
				"words": str(payload.get("text", ""))}))
		return
	aboard.hear(message)
	if message.get("kind") == "say" and (pilot.visible or not aboard.other_players.in_sight(name)):
		_announce(texts.text("client.talk.heard", {"name": name, "words": str(payload.get("text", ""))}))


func _ask_crew(action: String, argument: Variant) -> void:
	_hit_queue.append(["crew_" + action, argument])
	_send_next_hit()


## The end of the fight as played here goes to the server, which draws the consequences.
func _attack_resolved(outcome: String, damaged: PackedStringArray) -> void:
	_hit_queue.append(["interception", outcome, damaged])
	_send_next_hit()


func _system_failed(system: String) -> void:
	pilot.sound.play("failure")
	_alert(texts.text("client.combat.damaged", {
			"systems": texts.text("client.combat.system." + system)}))


func _systems_repaired() -> void:
	pilot.sound.play("repaired")
	_alert(texts.text("client.combat.repaired"))


## Tells once the summons of a navy to a mute vessel, then the fine of a commander who left it
## unanswered. The strips of the MFDs show them by themselves.
func _tell_summons(before: Dictionary, now: Dictionary) -> void:
	if now.has("summons") and now.summons != before.get("summons"):
		_alert(texts.text("client.pilot.summons", {"state": str(now.summons.state)}))
	if now.has("fined") and now.fined != before.get("fined"):
		var decimals := int(now.fined.decimals)
		var rest := int(now.fined.due) - int(now.fined.paid)
		_alert(texts.text("client.pilot.fined" if rest <= 0 else "client.pilot.fined_debt", {
				"state": str(now.fined.state), "due": Amounts.credit(int(now.fined.due), decimals),
				"rest": Amounts.credit(rest, decimals)}))


## Tells once what the customs found aboard.
func _tell_inspection(before: Dictionary, now: Dictionary) -> void:
	if not now.is_empty() and now.ended_ms != before.get("ended_ms"):
		_announce(Aftermath.inspection(now, texts))


## What the attack cost and brought, as the server settled it; its sounds follow one another.
func _attack_settled(aftermath: Dictionary) -> void:
	# Without a fight nothing else tells it; the end of one that was seen coming is told by itself.
	if aftermath.get("outcome") in ["fled", "lost"]:
		if not combat.fighting():
			_announce(texts.text("client.combat.outcome." + str(aftermath.outcome)))
		return
	var told := Aftermath.lines(aftermath, texts)
	if told.is_empty():
		return
	_announce("   ".join(told.values()))
	var wait := 0.0
	for sound: String in told:
		get_tree().create_timer(wait).timeout.connect(
				func() -> void: if pilot != null: pilot.sound.play(sound))
		wait += SOUND_GAP_S


func _notify(notice: Dictionary) -> void:
	var params: Dictionary = notice.get("params", {})
	if str(notice.kind).begins_with("quest_"):
		params = QuestTexts.params(texts, params)
	_announce(texts.text("client.datapad.notice." + str(notice.kind), params),
			texts.text("client.pilot.notice." + str(notice.kind), params))


## Tells `text` aboard, and at the controls `brief`: a parameter and its value.
func _announce(text: String, brief := text) -> void:
	if pilot != null:
		pilot.show_notice(brief)
	_alert(text, brief)


## Tells an alert out of the cockpit, whose strips show it by themselves.
func _alert(text: String, brief := text) -> void:
	aboard.show_notification(text)
	get_tree().create_timer(float(datapad.settings.notice_seconds)).timeout.connect(
			_forget_announcement.bind(text, brief))


func _forget_announcement(text: String, brief: String) -> void:
	if aboard != null:
		aboard.clear_notification(text)
	if pilot != null:
		pilot.clear_notice(brief)


func _close_partial(contract: int) -> void:
	datapad.begin_close(contract)
	datapad_view.refresh()
	var answer: Dictionary = await _run_close(contract)
	if answer.get("type") != "intent.result" or answer.get("outcome") != "accepted":
		datapad.release(contract)
		_notify({"kind": "close_refused", "params": {}})
		if datapad_view != null:
			datapad_view.refresh()


func _run_close(contract: int) -> Dictionary:
	var result := []
	var thread := Thread.new()
	thread.start(func() -> void: result.append(feed.delivery_complete(contract)))
	while result.is_empty():
		await get_tree().process_frame
	thread.wait_to_finish()
	return result[0]
