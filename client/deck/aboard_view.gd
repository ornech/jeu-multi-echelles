extends SubViewportContainer
## The aboard view (specs/noyau/bord-du-vaisseau.md, 3.4): the character in its vessel, seen from
## above as in `tools/deck`, drawn from the plan of the last `aboard` message. The character walks
## freely in its room; that position is display only. Crossing a door into another room asks the
## server to move there (`move_requested`); the world knows only the room. No genre, class nor room
## is named here: all come from the message and from `client/data/bord.json`.

signal canteen_meal_requested(module: int)
signal clinic_care_requested(module: int)
signal shop_item_requested(module: int, offer: int)
signal vessel_order_requested(module: int, offer: int, trade_in: bool)
signal vessel_command_requested(module: int, vessel: int)
signal equipment_order_requested(module: int, offer: int)

signal move_requested(room: String)
## An interactive piece of the plan was used: its interaction identifier, the screen it opens
## (empty when it opens none), its rank among the objects of that interaction, and the page of
## that screen when it names one.
signal interaction_used(interaction_id: String, screen: String, index: int, page: String,
		subject: String)
signal personal_storage_requested
signal inventory_requested
signal cargo_delivery_requested(container: int, quantity: int)
## Handling tasks of the vessel as the server reports them (task, actor, container, direction, slot).
var handling: Array = []

## The character sets a staged container down on the numbered hold slot (R9 of B5).
signal container_placement_requested(container: int, slot: int)
## The player commands the cargo ramp from inside the cargo room (R key; true opens).
## An order to the crew member numbered `member` (specs/noyau/marche-de-l-equipage.md, 3.7):
## `room` only for an order that names one, empty otherwise.
signal order_requested(member: int, kind: String, room: String)
signal intercom_order_requested(member: int, kind: String, room: String)
signal projectile_hit_requested(member: int, name: String)
signal clerk_hit_requested(counter: int)
signal faction_clerk_hit_requested(counter: int, issuer: int)
signal station_npc_hit_requested(handle: int)
signal contact_requested(kind: int, target: int, aux: int, room: String,
		station: bool, shot: bool, counter: bool)
signal object_repair_requested(target: int, room: String, station: bool)
signal police_contact_reached(handle: int)
signal police_escort_progressed(module: int, x_mm: int, y_mm: int, arrived: bool)
signal police_bail_requested()
signal station_shot_fired(module: int, x_mm: int, y_mm: int)
signal door_event_requested(action: String, station: bool, first: String, second: String,
		side: int, generation: int)
signal station_presence_changed(module: int, x_mm: int, y_mm: int, armed: bool, present: bool)
signal station_passer_hit_requested(slot: int, x_mm: int, y_mm: int)
signal station_uniform_take_requested(handle: int)
signal uniform_take_requested(member: int)
signal outfit_wear_requested(uniform: int)
## Takes, puts down or gives a personal item; `to` is the receiver's crew number for "give".
signal personal_item_transfer_requested(item: int, target: String, to: int)
## Accept or deliver a perceived parcel request (quete-du-colis-personnel.md): `kind` is
## `quest_accept` or `quest_deliver`, `handle` the rank the server gave.
signal quest_requested(kind: String, handle: int)
## The quests of each aboard image and its tick, for the Datapad.
signal quests_received(quests: Array, tick: int)
## The authorities that want the character, for the Datapad.
signal wanted_received(wanted: Array)
## The character finished what the galley served: a coffee, or else a meal.
signal meal_eaten(coffee: bool)
signal rest_changed(asleep: bool)
signal recovery_requested
## What this game tells those of the players at hand.
signal told(kind: String, payload: Dictionary)
## The player asks for `action` (invite, answer, leave, dismiss) with its argument, null without.
signal crew_requested(action: String, argument: Variant)
## A player comes to the port, joins the crew or leaves it: the words that tell it.
signal players_changed(text: String)

const PoliceEscort := preload("res://deck/police_escort.gd")
const NeedsView := preload("res://deck/needs_view.gd")
const PlayerBand := preload("res://deck/player_band.gd")
const ActionPrompt := preload("res://deck/action_prompt.gd")
const ActionIcons := preload("res://deck/action_icons.gd")
const Amounts := preload("res://scripts/amounts.gd")
const QuestTexts := preload("res://scripts/quest_texts.gd")
const TraceLog := preload("res://scripts/trace_log.gd")
const DeckPlan := preload("res://deck/deck_plan.gd")
const PortPlan := preload("res://deck/port_plan.gd")
const DockedShip := preload("res://deck/docked_ship.tscn")
const DeckDrawing := preload("res://deck/deck_drawing.gd")
const SkyState := preload("res://pilot/sky_state.gd")
const JumpPassage := preload("res://pilot/jump_passage.gd")
const Combat := preload("res://pilot/combat.gd")
const Starfield := preload("res://deck/starfield.gd")
const Flight := preload("res://pilot/mfd/flight.gd")
const DeckLights := preload("res://deck/deck_lights.gd")
const LightMap := preload("res://deck/light_map.gd")
const Door := preload("res://deck/door.gd")
const WalkGrid := preload("res://deck/walk_grid.gd")
const DoorMaintenance := preload("res://deck/door_maintenance.gd")
const ObjectMaintenance := preload("res://deck/object_maintenance.gd")
const Avatar := preload("res://deck/avatar.gd")
const Layer := preload("res://deck/layer.gd")
const Texts := preload("res://scripts/texts.gd")
const CargoPage := preload("res://pilot/mfd/cargo_page.gd")
const TarmacMarks := preload("res://deck/tarmac_marks.gd")
const LoadingGround := preload("res://deck/loading_ground.gd")
const StraddleCarrier := preload("res://deck/straddle_carrier.gd")
const Staging := preload("res://deck/staging.gd")
const STATION_CATALOG := "res://data/stations.json"
const PROVISIONAL_STATION := "res://data/station_provisional.json"
const Crowd := preload("res://deck/crowd.gd")
const Places := preload("res://deck/places.gd")
const Stroll := preload("res://deck/stroll.gd")
const Bubble := preload("res://deck/bubble.gd")
const OtherPlayers := preload("res://deck/other_players.gd")
const RampSound := preload("res://deck/ramp_sound.gd")
const Gangway := preload("res://deck/gangway.gd")
const ProjectileVisual := preload("res://deck/projectile_visual.gd")
const ShotSound := preload("res://deck/shot_sound.gd")
const StationAmbience := preload("res://deck/station_ambience.gd")
const VesselAmbience := preload("res://deck/vessel_ambience.gd")
const TrainingTarget := preload("res://deck/training_target.gd")
const Wardrobe := preload("res://deck/wardrobe.gd")
const PoliceProjectiles := preload("res://deck/police_projectiles.gd")
const PoliceDeployment := preload("res://deck/police_deployment.gd")
const PortPassers := preload("res://deck/port_passers.gd")
const PortSigns := preload("res://deck/port_signs.gd")
const PortSignsScene := preload("res://deck/port_signs.tscn")

const SETTINGS := "res://data/bord.json"
## The settings of the cockpit, for the pace of a jump (`jump_effect_ms`).
const PILOT_SETTINGS := "res://data/pilote.json"
## The interior scenes of the classes (specs/noyau/amenagement-des-classes.md, 3.3).
const INTERIORS := "res://interieurs"
const PX := 96.0
enum AccessState { DOCKED, HOLDING, FLIGHT }
const SPEED := 2.8
const DOOR_REACH := 1.5
const DOOR_LEAVE := 1.9
const DOOR_CELL := 4.0  # side of the squares the doors are sorted into, metres
## Distance to the console's desk under which E opens its screens, in metres (3.5).
const CONSOLE_REACH := 1.0
## Provisional wide view for checking the complete port and its docked ships.
const ZOOM_MIN := 0.1
const ZOOM_MAX := 1.8
const ZOOM_START := 1.0
const SHOT_RANGE := 8.0
const SHOT_STEP := 0.05
const SHOT_FLASH := 0.16
const SHOT_SPEED := 9.0
const IMPACT_FLASH := 0.40
const IMPACT_MARK := 1.0
const SHOT_COOLDOWN := 0.25
const SHOT_TARGET_RADIUS := 0.25
const PUNCH_RANGE := 1.15
const PUNCH_STEP := 0.05
const PISTOL_MAGAZINE := 12
const PISTOL_RESERVE := 48
const PISTOL_RELOAD_SECONDS := 1.0
const CORPSE_LIFETIME_SECONDS := 120.0
const AMBIENT := Color(0.44, 0.49, 0.60)
## The light of the vessel while a danger lasts, as in a submarine.
const RED_AMBIENT := Color(0.72, 0.17, 0.14)
## The client function of a carried lamp, and the metres its beam lights around the character.
const LIGHT := "eclairer"
const HAND_LAMP_RADIUS := 4.0
const CREW_SUITS: Array[Color] = [Color("4a7f9c"), Color("8a6d4a"), Color("5f7d55"),
		Color("7a5a7f"), Color("9c5a4a")]

## Minimum visible length; placement extends it when the port would cover the vessel.
@export_range(2.0, 20.0, 0.5) var port_gangway_length_m := 6.0

var texts: Texts
## `waiting`, `aboard`, `ashore` or `ended`.
var state := "waiting"
var plan: DeckPlan
## Where the character is drawn, in metres.
var position_m := Vector2.ZERO
## The room the character is drawn in.
var shown_room := ""
## The room the server last gave, empty while the character walks.
var server_room := ""
## The room a move was asked for and not yet reached; the room it left.
var pending := ""
var left_room := ""
## The translated reason of the last refused move, shown on one line.
var notice := ""
## The parcel requests the server lets the character perceive, with their handles.
var quests: Array = []
## The authorities that want the character, with the bail each asks for.
var wanted: Array = []
## What the vessel knows of its transponder, of the attack on it and of its damage.
var interception: Dictionary = {}
## Requests refused by the player: the refusal stays in the client (QC-R8).
var _refused_quests := {}
## No walking while the screens of the console are open.
var frozen := false
var avatar: Avatar
var station_clerk: Avatar
## QC-R7: the requesters of the open offers, waiting in the public hall with their parcel, by
## request id (`_quest_id`): one person per offer.
var quest_requesters := {}
## The room each requester waits in, by offer.
var _requester_rooms := {}
## How far each requester has spoken to the player in reach: "near" (hail) or "contact" (offer).
var _requester_heard := {}
## The requesters whose offer was taken, walking out of the port: avatar and remaining path.
var _leaving_requesters: Array[Dictionary] = []
## Distance in metres under which a requester turns to the player (display only).
const REQUESTER_NOTICE_M := 3.0
## A person is named when the character is this near, or the mouse this near.
const NAME_REACH_M := 3.0
## Seconds between two words on the place of the character, when it moves and when it does not.
const TELL_MOVE_S := 0.2
## Seconds before dozing off again once the world has refused it.
const DOZE_REFUSED_S := 30.0
const TELL_STILL_S := 2.0
const NAME_POINTED_M := 0.5
## Distance in metres under which a requester can be answered: in contact, like a counter.
const REQUESTER_REACH_M := 1.0
## What each requester says over its head, by request id: a hail within notice, the offer and the
## choices in contact.
var quest_bubbles := {}
var _requester_watch := 0.0
var _trade_counters: Array = []
var _trade_clerks := {}
var _shop_attendants := {}
var _trade_subjects := {}
var _clerk_counter := 0
## Avatars of the other crew members, by name.
var crew_avatars := {}
## The crew members walking (specs/noyau/marche-de-l-equipage.md), by name.
var crowd: Crowd
var _maintenance: DoorMaintenance
var _object_maintenance
## The server's view of each door, by key, and the door the character is repairing.
var _door_states := {}
var _repair_door: Node2D
const REPAIR_REACH := 1.1
## How many entries of a long list the digits pick from at a time.
const PAGE := 9
## The menu of the orders (3.7): closed (empty), the kinds, or the rooms of an order that names one.
var order_menu := ""
## The name of the crew member the menu of the orders speaks to.
var order_to := ""
var order_by_intercom := false
## The first entry shown of a list longer than the digits.
var _page_from := 0
## The last entry of each crew member in the message `aboard`, by name.
var _crew_entries := {}
var _crew_handles := {}
var _station_npc_handles := {}
var _port_passers: PortPassers
var _last_port_presence := {}
## The other players at hand, as last received, and their characters on the deck.
var players := {}
var other_players: OtherPlayers
## The notice of the invitation held, removed with it.
var _invitation_notice := ""
## The names of the players of the crew by crew number, and those met since the vessel docked.
var _crew_players := {}
var _met := {}
var _own_bubble: Bubble
var _told_place := {}
var _told_since := INF
var cargo := []
## The contract containers the station has put on its drop zone for the character (R17): drawn
## at the foot of the cargo ramp, as many as received.
var drop_zone := []
var market := []
var outside := false
var carrying_container := -1
## Where the character looks: the carried container is held in front of it.
var facing_m := Vector2.DOWN
## Local presentation state; the server does not yet know about the pistol.
var pistol_drawn := false
var cuffed := false
var _cuff_pending := false
var _cuff_retry_left := 0.0
var dead := false
var knocked_out := false
var _contacts: Array = []
var _broken_props := {}
var _door_box_punches := {}
var _contact_tick := 0
## Services whose reserved doors the character opens, from the server (`me.services`).
var _services: Array = []
## Carried items that can be taken in hand, by item id, with the primitives each allows.
var _hand_items: Dictionary = {}
## Client functions of the carried items, from the server (`me.functions`).
var _functions: Array = []
## The beam of a carried lamp around the character: lit while an item gives `eclairer`.
var _hand_lamp: PointLight2D
## The faint light around the character.
var _glow: PointLight2D
## The carried item in hand, zero when the hand is empty: an action needs it to allow it.
var _hand_item := 0
var _punch_cooldown := 0.0
var _npc_counter_left := {}
var _npc_counter_tick := {}
var _police_status := {}
var _police_projectiles: PoliceProjectiles
var _police_seen := {}
var _police_follow_left := 0.0
var _presence_left := 0.0
var _player_projectile := ProjectileVisual.new()
var pistol_loaded := PISTOL_MAGAZINE
var pistol_reserve := PISTOL_RESERVE
var pistol_reload_left := 0.0
@export var server_hit_reporting := false
## Clothing and crew fatalities follow the server projection in a connected game.
var wardrobe: Wardrobe = Wardrobe.new()
var _uniform_handles := {}
var _uniform_order: Array[int] = []
## Personal items the character carries and those on the floor of its room, as the player sees
## them: the server's lists with the player's own moves not yet reflected there.
var _carried_items: Array = []
var _floor_items: Array = []
var _hand_items_server: Dictionary = {}
var _carried_server: Array = []
var _floor_server: Array = []
## The player's moves the server has not reflected yet: item -> {to, entry, until_ms}, `to` being
## "carried", "floor" or "gone" (given, or put in a locker).
var _item_moves := {}
## The actions of each item ever seen carried, so an item taken back is usable at once.
var _item_actions := {}
const ITEM_MOVE_SECONDS := 15.0
## Where each item on the floor is drawn, in metres: the world knows only the room, so the point
## where the player put it down, or a spot near the room's centre. Display only.
var _floor_points := {}
## The icons of personal items by sprite, loaded once: null for a sprite without an image.
var _item_icons := {}
## The port module whose floor the server lists, or -1 when it is the floor of the server room.
var _floor_module := -1
const FLOOR_ITEM_SIZE_M := 0.45
## The action the player picked with the wheel, by its key; empty for the default one.
var _selected_action := ""
## The radial menu of the actions within reach: the wheel opens it on the action E runs, a left
## click opens it with nothing pointed; the mouse, the arrows or the wheel point a sector; a left
## click, a click of the wheel or Enter runs it; a left click at the centre, a right click or Escape
## closes it. The character stands still while it is open. No key is held, so a
## touchpad the system turns off while a key is down keeps moving the pointer.
var _radial_open := false
var _radial_actions: Array = []
## The items are open: the menu shows what can be done with them, one step back leads to the actions.
var _radial_in_items := false
var _radial_pick := -1
## Pixels the mouse travelled since the wheel or the arrows pointed a sector: a hand shaking on the
## wheel does not move the choice.
var _radial_travel := 0.0
const RADIAL_MOUSE_TRAVEL_PX := 16.0
var _radial_layer: Layer
## The menu is a ring of this width around a hole that holds the name of the pointed action.
const RADIAL_RING_PX := 54.0
const RADIAL_HOLE_PX := 56.0
const RADIAL_TEXT_PX := 130.0
const RADIAL_FONT_SIZE := 14
const RADIAL_ICON_PX := 26.0
const RADIAL_DEADZONE_PX := 28.0
var _npc_hp := {}
var _dead_npcs := {}
var _corpse_positions := {}
var _corpse_uniforms := {}
var _corpse_types := {}
var _corpse_looks := {}
var _corpse_age := {}
var _server_corpses := {}
var _corpse_avatars := {}
## A brief local shot trace. Damage needs a world intent and is not decided by this view.
var _shot_from := Vector2.ZERO
var _shot_to := Vector2.ZERO
var _shot_flash_left := 0.0
var _shot_travel_duration := SHOT_FLASH
var _shot_distance := 0.0
var _shot_max_distance := 0.0
var _shot_impact_left := 0.0
var _shot_mark_left := 0.0
## 0: nothing reached; 1: the deck; 2: a visible character.
var _shot_impact_kind := 0
var _shot_direction := Vector2.ZERO
var _shot_visual_seed := 0
var _shot_cooldown_left := 0.0
var _shot_layer: Layer
var _shot_sound: ShotSound
## How red the light is, 0 to 1.
var red_share := 0.0:
	set(share):
		red_share = share
		if _ambient != null:
			_ambient.color = AMBIENT.lerp(RED_AMBIENT, share)
		if _light_map != null:
			_light_map.ambient = AMBIENT.lerp(RED_AMBIENT, share)
		if _drawing != null:
			_drawing.redden(share)
var _ambient: CanvasModulate
var _light_map: LightMap
var _station_ambience: StationAmbience
var _vessel_ambience := VesselAmbience.new()
var _port_signs: PortSigns
var _shot_hit_avatar: Avatar
var _shot_hit_left := 0.0
var _training_target: TrainingTarget
var _training_target_room := ""
var _training_target_hits := 0
var cargo_positions := {}
var cargo_piece := ""
var _staging := Staging.new()
var _ground_key: Array = []  # what the loading ground was last computed from
var _carrier: StraddleCarrier
var _dock_layer: Layer
var _dock_drawn: Array = []  # what the ground markings were last drawn from
var _airlock_lamp_drawn: Array = []
var _door_cells := {}  # Vector2i -> indices of the doors that can be opened from there
var _shown_interaction := {}  # what E does, as the prompt of this frame states it
## The gangway of the berth, none without a station; `_gangway_open` is what the player wants of it.
var _gangway: Gangway
var _gangway_open := true
var _airlock_door: Door
var _dock_door: Door
var _gangway_sound: Node
var _airlock_indicator_layer: Layer
var _cargo_layer: Layer
var _ramp_layer: Layer
## What the last drawing of the ramp and of the containers around the hatch showed.
var _ramp_drawn := -1.0
var _cargo_drawn: Array = []
var _label_layer: Layer
var _slot_layer: Layer
var _drawing: DeckDrawing
## The flight and the world clock, to show the jets of the engines.
var _sky := SkyState.new()
var _interaction_layer: Layer
var _interaction_time := 0.0
## Cargo ramp state sent by the world (0 closed, 1 opening, 2 open, 3 closing) and the opening
## fraction drawn from it. PROVISIONAL representation in primitives (specs/noyau/manutention-et-chargement.md,
## section 8): the articulated ramp model comes from the artists.
const RAMP_OPEN_SECONDS := 2.8
## Share of the movement spent opening the hatch door before the ramp slides out.
const RAMP_DOOR_SHARE := 0.3
## Size of a room of the default rendering, in metres.
const DEFAULT_ROOM := Vector2i(8, 6)

## Length of the ramp plate once out of the hull, in metres.
const RAMP_LENGTH_M := 1.8
## Hazard marking colour: a worn ochre, not a bright yellow (JF, 2026-12-11).
const HAZARD_OCHRE := Color("#9c8248")
var ramp := 0
## Whether the first view has told the state of the ramp.
var _ramp_known := false
## How many commands moved the ramp, and the gangway: the games of a crew follow the highest count.
var _hull_turns := {"ramp": 0, "gangway": 0}
var _ramp_fraction := 0.0
var _ramp_sound: Node
var _vessel_plan: DeckPlan
var _composite_grid: WalkGrid
var _vessel_grid: WalkGrid
var _station_drawing: DeckDrawing
var _station_map_transform := Transform2D.IDENTITY
var _station_plan: DeckPlan
var _portals: Array = []
var _escort: PoliceEscort
## How long the port stays closed to the character after an expulsion, in world milliseconds.
var _port_closed_ms := 0.0
## What the officers decided, kept on screen for a while.
var _police_verdict := ""
var _police_verdict_left := 0.0
var _wanted_read := false
var _bail_pending := false
var _police_deployment: PoliceDeployment
var _port_dock_markings: Array = []
var _docked_ships_layer: Node2D
var _docked_ship_nodes: Dictionary = {}
var _starfield: Starfield
var _passage := JumpPassage.new()
var _jump_effect_ms: Dictionary = JSON.parse_string(
		FileAccess.get_file_as_string(PILOT_SETTINGS)).jump_effect_ms
var _background_fill: ColorRect
var docked := true
var access_state: AccessState = AccessState.DOCKED
var dock_name := ""
var _port_layout := {}
var _port_dock := 0
## The berth whose station rooms are joined to the plan being shown; empty when the plan is the
## vessel alone (in flight, or holding before the docking).
var _joined_berth := ""
## Where the character is walking to through the cargo hatch; infinite when it is not crossing.
## The placements shown before the server has answered, by container: slot and the item drawn.
## Several can wait at once, the next crate being set down while the answer to the last comes.
var _presumed := {}
## Refusals that only say the server is busy with the crate or its equipment.
const BUSY_REASONS := ["handling_container_busy", "handling_equipment_busy", "handling_task_unknown"]
## Crates the server accepted onto a slot while it still moves them: shown on the slot, locked,
## and no longer on the apron, until a view holds them in the hold.
var _placed := {}
## The crate just set down on the apron, shown there at once; the server answer confirms or reverts.
var _presumed_delivery := {}
## Containers this view delivered to their destination: received, no longer "ready" for loading.
var _received_ids: Array[int] = []
var _airlock_indicator_time := 0.0
var doors: Array = []
var camera: Camera2D

var _settings: Dictionary
var _viewport: SubViewport
var _world: Node2D
var _plan_key := ""
## The name drawn over each crew member, upright whatever its heading.
var _crew_tags := {}
## The speech bubble over each crew member who spoke, by name.
var bubbles := {}
## Local attitude indicators, separate from server speech.
var activity_bubbles := {}
var _activity_bubble_pose := {}
## The place of each crew member's task, and its moves around it, by name (3.3, 3.10).
var homes := {}
## The place of each crew member's task by name, kept across a rebuild of the plan: a crew member
## does not change place because the station was joined or the same plan came again (3.3).
var _place_of := {}
var strolls := {}
## The room of each crew member, by name, as it is drawn (`display_fallback` applied).
var rooms := {}
## The room the world gives each crew member, by name: the only one that counts for an order.
var server_rooms := {}
## The activity the world gives each crew member, by name (display only).
var activities := {}
## The character sits on a piece of furniture; only display, the world knows nothing of it.
var sitting := false
## What the character holds from the galley (a key of `galley.items` in bord.json, empty when
## nothing), the room where it was served and the seconds still to eat or drink it while seated.
## Display only, like the seat: the world knows nothing of it (specs/noyau/repas-et-cafe-du-joueur.md).
var holding := ""
var _paid_meal := false
var _meal_pending := false
var _port_offers: Array = []
## The vessels the shipyard of this port sells, and those the character owns at its docks.
var _vessel_offers: Array = []
var _equipment_offers: Array = []
## World time the shipyard still needs our vessel for.
var _fitting_left_ms := 0.0
var _owned_vessels: Array = []
## The vessel offer whose price is being settled.
var _vessel_offer := {}
var _shop_shown := ""
var _shop_pending := false
var _meal_order_room := ""
var _dining_seat: Dictionary = {}
## Where the character stood before lying down, under "approach"; empty when it is up.
var _lying: Dictionary = {}
var _needs: NeedsView
## Successive messages in which the server shows a sleeper that is up here.
var _asleep_elsewhere := 0
## Asleep where it is, out of exhaustion, and the seconds the character has been left alone.
var _dozing := false
var _idle_s := 0.0
## Where the character stood before sitting down.
var _seat_from := Vector2.INF
var _recovery_asked := false
var _holding_room := ""
var _holding_left := 0.0
var _places: Places
var _status: Label
var _place: Label
var _prompt: ActionPrompt
var _band: PlayerBand
## The interior scene of each class, by designation.
var interiors := {}
## The problems of the interiors already reported, each once.
var _reported := {}
var _vessel_pieces := {}
var _aboard_source := {}
var _vessel_source := {}


func _trace_connection(text: String) -> void:
	if OS.get_environment("POLO_TRACE") == "1":
		print("[polo.trace] " + text)


## The hands and the surroundings of the character, for the traces.
func _hands_state() -> String:
	var slots := []
	for item: Dictionary in cargo:
		slots.append("%s@%s" % [item.get("id", "?"), item.get("slot", "?")])
	var staged := []
	for item: Dictionary in drop_zone:
		staged.append(int(item.get("id", -1)))
	return "carrying=%d staged_in_hands=%s free_slot=%d outside=%s pos=(%.2f,%.2f) facing=(%.1f,%.1f) drop_zone=%s hold=%s presumed=%s handling=%d" % [
			carrying_container, _carrying_staged(), _free_slot_near(), outside, position_m.x,
			position_m.y, facing_m.x, facing_m.y, staged, slots, _presumed.keys(), handling.size()]


## Draws the deck, or spares the drawing under a view that hides it. The life aboard goes on.
func draw_deck(wanted: bool) -> void:
	_viewport.render_target_update_mode = \
			SubViewport.UPDATE_WHEN_VISIBLE if wanted else SubViewport.UPDATE_DISABLED


func _ready() -> void:
	stretch = true
	wardrobe.start("equipage")
	_settings = JSON.parse_string(FileAccess.get_file_as_string(SETTINGS))
	_find_interiors(INTERIORS)
	_viewport = SubViewport.new()
	_viewport.handle_input_locally = false
	# The sheets of the light map are on the same world, for its own viewports only.
	_viewport.canvas_cull_mask = 1
	add_child(_viewport)
	_shot_sound = ShotSound.new()
	add_child(_shot_sound)
	add_child(_vessel_ambience)
	_needs = NeedsView.new()
	_needs.configure(texts, _settings.needs)
	add_child(_needs)
	_status = _label(Vector2(24, 20), 18)
	_place = _label(Vector2(24, 20), 18)
	_band = PlayerBand.new()
	_band.configure(texts)
	add_child(_band)
	_prompt = ActionPrompt.new()
	add_child(_prompt)
	_show_state()


func _notification(what: int) -> void:
	if what == NOTIFICATION_PREDELETE:
		for interior: Node in interiors.values():
			interior.free()


func _label(at: Vector2, size_px: int) -> Label:
	var label := Label.new()
	label.position = at
	label.add_theme_font_size_override("font_size", size_px)
	label.add_theme_color_override("font_color", Color("c8d2dd"))
	label.add_theme_color_override("font_outline_color", Color("05080c"))
	label.add_theme_constant_override("outline_size", 5)
	add_child(label)
	return label


## Takes one `aboard` message of the server.
func receive(message: Dictionary) -> void:
	var world_ms := float(message.get("world_time_ms", 0))
	_fitting_left_ms = float(message.get("fitting_until_ms", world_ms)) - world_ms
	TraceLog.tick = int(message.get("tick", TraceLog.tick))
	quests = message.get("quests", [])
	quests_received.emit(quests, int(message.get("tick", 0)))
	_receive_wanted(message.get("wanted", []))
	wanted_received.emit(wanted)
	interception = message.get("interception", {})
	_trace_connection("view.receive tick=%s state=%s room=%s shown=%s pending=%s" % [
		message.get("tick", "?"), message.get("state", "?"),
		message.get("me", {}).get("room", "?"), shown_room, pending])
	if message.get("state") != "aboard":
		state = "ashore"
		cargo.clear()
		market.clear()
		_aboard_source = {}
		_joined_berth = ""
		_clear_world()
		_show_state()
		return
	_sky.stopped = false
	_set_access(str(message.get("access", "docked")))
	_door_states.clear()
	for entry: Dictionary in message.get("doors", []):
		_door_states[int(entry.door)] = entry
	_sync_doors()
	var clerk: Dictionary = message.get("clerk", {})
	var incoming_counter := int(clerk.get("counter", 0))
	if _clerk_counter > 0 and incoming_counter != _clerk_counter:
		_forget_clerk()
	_clerk_counter = incoming_counter
	var class_key := str(message.get("vessel_class", ""))
	var vessel_received := _interior_plan(message.plan, class_key)
	var former_trade := _trade_layout_key()
	_trade_counters = message.get("trade_counters", []).duplicate(true)
	var trade_changed := former_trade != _trade_layout_key()
	var key := JSON.stringify([class_key, vessel_received])
	var first := plan == null or class_key != str(_vessel_source.get("vessel_class", ""))
	var rebuild := key != _plan_key
	# Taking the command of another vessel from a port room leaves the character in that room.
	var ashore: bool = first and plan != null and _joined_berth == dock_name \
			and plan.piece_named(shown_room).get("local_only", false)
	var kept_player := _player_display_state() if not first or ashore else {}
	if rebuild:
		_trace_connection("view.receive rebuild_plan")
		_vessel_source = {
			"vessel_class": class_key,
			"plan": vessel_received.duplicate(true),
		}
		var received_plan: Dictionary = vessel_received
		# Docked at a known berth: the station rooms join the vessel plan so the walk can leave
		# through the airlock.
		if access_state == AccessState.DOCKED and not dock_name.is_empty():
			received_plan = _combined_plan(received_plan)
		else:
			_joined_berth = ""
		_build(received_plan, class_key)
		_plan_key = key
		if not kept_player.is_empty():
			_restore_player_display(kept_player)
			ashore = ashore and shown_room == str(kept_player.room)
	elif trade_changed:
		_refresh_trade_furniture()
	state = "aboard"
	_aboard_source = message.duplicate(true)
	_sync_trade_clerks()
	_sync_docked_ships(message.get("docked_vessels", []))
	if not clerk.is_empty() and station_clerk != null:
		var clerk_hp := int(clerk.get("hp", 3))
		_npc_hp["delivery_clerk"] = clerk_hp
		if clerk_hp <= 0:
			_declare_npc_dead(station_clerk)
			if not bool(clerk.get("corpse_visible", true)):
				_expire_corpse("delivery_clerk")
	var me: Dictionary = message.get("me", {})
	_services = me.get("services", [])
	_functions = me.get("functions", [])
	_sync_hand_lamp()
	_hand_items_server = hand_items_of(me)
	for item: int in _hand_items_server:
		_item_actions[item] = _hand_items_server[item]
	# The server leaves an empty list out: an absent list is an empty one, not an unchanged one.
	_carried_server = me.get("carried", [])
	_floor_server = me.get("floor", [])
	_floor_module = int(me.get("floor_module", -1))
	_reconcile_items()
	var known := (_floor_items + _carried_items).map(
			func(item: Dictionary) -> int: return int(item.get("item", 0)))
	for item: int in _floor_points.keys():
		if not known.has(item):
			_floor_points.erase(item)
	_sync_pistol()
	_contact_tick = int(message.get("tick", 0))
	_contacts = message.get("contacts", [])
	if _maintenance != null:
		_maintenance.set_contacts(_contacts, _contact_tick)
	if _object_maintenance != null:
		_object_maintenance.set_contacts(_contacts)
	knocked_out = _contacts.any(func(state: Dictionary) -> bool:
		return int(state.get("kind", 0)) == 8 and bool(state.get("target_is_me", false)) \
				and int(state.get("until", 0)) > _contact_tick)
	var broken_props := {}
	for contact: Dictionary in _contacts:
		if int(contact.get("kind", 0)) == 7 and bool(contact.get("broken", false)):
			broken_props[int(contact.get("target", 0))] = true
	_broken_props = broken_props
	if _drawing != null:
		_drawing.set_broken_props(_broken_props)
	if _station_drawing != null:
		_station_drawing.set_broken_props(_broken_props)
	dead = int(me.get("hp", 1)) == 0
	var was_cuffed := cuffed
	cuffed = bool(me.get("cuffed", false))
	if was_cuffed and not cuffed:
		notice = ""
	if cuffed:
		sitting = false
		if avatar != null:
			avatar.seated = false
		pistol_drawn = false
		pistol_reload_left = 0
		_cuff_pending = false
	_police_status = message.get("port_police", {})
	_port_closed_ms = float(message.get("port_closed_until_ms", world_ms)) - world_ms
	if avatar != null:
		avatar.dead = dead
		avatar.knocked_out = knocked_out
		avatar.cuffed = cuffed
	_follow_needs(me)
	var affiliation := str(me.get("affiliation", ""))
	if not affiliation.is_empty() and wardrobe.true_affiliation == "equipage":
		wardrobe.start(affiliation, str(me.get("affiliation_type", "")))
		_apply_outfit()
	if me.has("outfit"):
		_uniform_handles.clear()
		_uniform_order.clear()
		for uniform: Dictionary in me.get("uniforms", []):
			var handle := int(uniform.get("handle", 0))
			_uniform_handles[str(uniform.get("name", ""))] = handle
			_uniform_order.append(handle)
		wardrobe.sync(me.get("uniforms", []), str(me.get("outfit", "")),
				str(me.get("outfit_type", "")))
		_apply_outfit()
	var previous_server_room := server_room
	server_room = str(me.get("room", ""))
	if ashore:
		pending = ""
	elif first:
		pending = ""
		_trace_connection("view.receive initial_place room=%s" % server_room)
		_place_in(server_room)
	elif not server_room.is_empty() \
			and not plan.piece_named(shown_room).get("local_only", false):
		if not pending.is_empty() and server_room != pending \
				and server_room != previous_server_room:
			# Another request (the locker's) put the character elsewhere: the asked move will
			# never be confirmed, and waiting for it would stop every later move.
			_trace_connection("view.receive pending_superseded pending=%s server=%s" % [
				pending, server_room])
			pending = ""
		if not pending.is_empty() and server_room == pending:
			pending = ""
			if shown_room != server_room:
				_ask(shown_room, server_room)
		elif pending.is_empty() and server_room != shown_room:
			if server_room != previous_server_room:
				# The server itself moved the character: it is drawn there.
				_trace_connection("view.receive sync_place from=%s to=%s" % [shown_room, server_room])
				_place_in(server_room)
			else:
				# The server has not moved: the walk is ahead of it. Never snap the character
				# back; ask the move again, the answer decides.
				_trace_connection("view.receive ahead_of_server shown=%s server=%s" % [
						shown_room, server_room])
				_ask(shown_room, server_room)
	_crew_entries.clear()
	_crew_handles.clear()
	_station_npc_handles.clear()
	_take_players(message)
	cargo = message.get("cargo", [])
	handling = message.get("handling", [])
	_keep_presumed_placement()
	_keep_placed()
	var staged: Array = message.get("drop_zone", [])
	staged = _with_presumed_delivery(staged)
	# R18: the containers made available are announced on the status line until the Datapad (B8).
	# The announcement stays until the zone is emptied, whatever result clears the line.
	var announced := _standing_notice()
	drop_zone = staged
	_release_vanished_container()
	if notice.is_empty() or notice == announced:
		notice = _standing_notice()
	# The ramp belongs to the client: the first view only tells the state found on boarding.
	if not _ramp_known:
		_ramp_known = true
		ramp = int(message.get("ramp", 0))
		_ramp_fraction = 1.0 if ramp == 2 else 0.0
	market = message.get("market", [])
	_sync_cargo_positions()
	_follow_staging()
	if _slot_layer != null:
		_slot_layer.queue_redraw()
	for member: Dictionary in message.get("crew", []):
		var crew_key := _crew_key(member, message.get("crew", []))
		_crew_handles[crew_key] = int(member.get("handle", 0))
		if int(member.get("hp", 1)) > 0:
			_crew_entries[crew_key] = member
	_stay_out_of_the_port()
	_show_aboard_people(message)
	_show_police_events(int(message.get("tick", 0)))
	_show_speech(message.get("speech", []), message.get("crew", []))
	_sync_quest_requesters()
	_show_state()


func _show_aboard_people(message: Dictionary) -> void:
	_station_npc_handles.clear()
	var played: Array = players.get("crew", [])
	var visible_people: Array = message.get("crew", []).filter(func(member: Dictionary) -> bool:
		return not played.has(member.get("handle"))).duplicate(true)
	for npc: Dictionary in message.get("station_npcs", []):
		var person: Dictionary = npc.duplicate(true)
		person["activity"] = "station_guard"
		visible_people.append(person)
		_station_npc_handles[_crew_key(person, visible_people)] = int(npc.get("handle", 0))
	_sync_police_escort()
	_show_crew(visible_people)
	if _port_passers != null:
		_port_passers.sync(message.get("passers", []), message.get("port_shot", {}),
				int(message.get("tick", -1)))
		_port_passers.set_contacts(_contacts, _contact_tick, knocked_out)


## Whether the game of another player may hear this one.
func has_players_at_hand() -> bool:
	return not players.get("crew", []).is_empty() or not players.get("port", []).is_empty()


## Whether a menu of the deck takes the keys.
func menu_open() -> bool:
	return _radial_open or not order_menu.is_empty()


## Whether the vessel is commanded by another player.
func is_guest() -> bool:
	return bool(players.get("guest", false))


## The players at hand: those of the crew stand in their room, those of the port where they were
## last seen, until their own games tell better.
func _take_players(message: Dictionary) -> void:
	var before := players
	var invited: bool = not before.get("invitation", {}).is_empty()
	players = message.get("players", {})
	_tell_changes(before, message)
	var known := {}
	for person: Dictionary in players.get("port", []):
		known[str(person.name)] = Vector2.INF if _port_passers == null else \
				_port_passers.point_from_local("port_%d_room" % int(person.module),
						int(person.x_mm), int(person.y_mm))
	for member: Dictionary in message.get("crew", []):
		if players.get("crew", []).has(member.get("handle")):
			var room := str(member.get("room", ""))
			known[str(member.name)] = Vector2.INF if plan.piece_named(room).is_empty() \
					else plan.centre_of(room)
	if other_players != null:
		other_players.sync(known)
	var invitation: Dictionary = players.get("invitation", {})
	if not invitation.is_empty() and not invited:
		notice = texts.text("client.crew.invited", {
				"captain": invitation.captain, "vessel": invitation.vessel})
		_invitation_notice = notice
	elif invited and invitation.is_empty() and notice == _invitation_notice:
		notice = ""


## Tells what has changed among the players since `before`: who is in the port, who is in the crew.
func _tell_changes(before: Dictionary, message: Dictionary) -> void:
	var told_changes: Array[String] = []
	var crew := {}
	for member: Dictionary in message.get("crew", []):
		if players.get("crew", []).has(member.get("handle")):
			crew[int(member.handle)] = str(member.name)
	if not before.is_empty() and is_guest() != bool(before.get("guest", false)):
		# Another vessel: its crew tells the state of its hull.
		_hull_turns = {"ramp": 0, "gangway": 0}
		_ramp_known = false
		if is_guest():
			told_changes.append(texts.text("client.crew.entered", {
					"vessel": str(before.get("invitation", {}).get("vessel", ""))}))
		else:
			told_changes.append(texts.text("client.crew.left"))
	elif not before.is_empty():
		for handle: int in crew:
			if not _crew_players.has(handle):
				told_changes.append(texts.text("client.crew.joined_by", {"name": crew[handle]}))
		for handle: int in _crew_players:
			if not crew.has(handle):
				told_changes.append(texts.text("client.crew.left_by", {"name": _crew_players[handle]}))
	_crew_players = crew
	if not docked:
		_met.clear()
	for person: Dictionary in players.get("port", []):
		var name := str(person.name)
		if not _met.has(name) and not crew.values().has(name):
			told_changes.append(texts.text("client.talk.met", {"name": name}))
		_met[name] = true
	if not told_changes.is_empty():
		players_changed.emit(" ".join(told_changes))


## What the game of another player tells.
func hear(message: Dictionary) -> void:
	if other_players == null or state != "aboard":
		return
	var name := str(message.get("from", ""))
	var payload: Dictionary = message.get("payload", {})
	match str(message.get("kind", "")):
		"move":
			var of_crew := _crew_players.values().has(name)
			other_players.place(name, _point_told(payload, of_crew), payload)
			if of_crew:
				_take_hull(payload.get("hull", {}))
		"say":
			other_players.say(name, str(payload.get("text", "")))


## A place told relative to its room, on this deck: the rooms of a port stand elsewhere on the
## deck of another vessel. The loading ground is the one of the vessel: only its crew shares it.
func _point_told(told_place: Dictionary, of_crew: bool) -> Vector2:
	var room := str(told_place.get("room", ""))
	var x := int(told_place.get("x", 0))
	var y := int(told_place.get("y", 0))
	if bool(told_place.get("outside", false)):
		return Vector2(x, y) / 1000.0 if of_crew else Vector2.INF
	if room.begins_with("port_"):
		return Vector2.INF if _port_passers == null else _port_passers.point_from_local(room, x, y)
	var piece := plan.piece_named(room)
	return Vector2.INF if piece.is_empty() else piece.rect.position + Vector2(x, y) / 1000.0


## Tells the players at hand where the character stands and how it looks.
func _tell_place(delta: float) -> void:
	_told_since += delta
	if not has_players_at_hand() or _told_since < TELL_MOVE_S:
		return
	var room := "" if outside else shown_room
	var local := Vector2i.ZERO
	if outside:
		local = Vector2i((position_m * 1000.0).round())
	elif room.begins_with("port_"):
		local = _port_passers.local_from_point(room, position_m) if _port_passers != null \
				else Vector2i(-1, -1)
		if local.x < 0:
			room = ""
	elif not room.is_empty():
		local = Vector2i(((position_m - plan.piece_named(room).rect.position) * 1000.0).round())
	var place := {"room": room, "outside": outside, "x": local.x, "y": local.y,
			"facing": [snappedf(facing_m.x, 0.01), snappedf(facing_m.y, 0.01)],
			"carrying": _in_hands(), "hull": _hull_told(), "armed": pistol_drawn,
			"seated": sitting, "down": knocked_out or dead, "uniform": wardrobe.worn_uniform,
			"uniform_type": wardrobe.worn_type}
	if place == _told_place and _told_since < TELL_STILL_S:
		return
	_told_place = place
	_told_since = 0.0
	told.emit("move", place)


## The container this game holds: carried, or set down and not yet confirmed by the server.
func _in_hands() -> int:
	if carrying_container >= 0:
		return carrying_container
	if not _presumed.is_empty():
		return int(_presumed.keys()[0])
	if not bool(_presumed_delivery.get("confirmed", true)):
		return int(_presumed_delivery.id)
	return -1


## The ramp and the gangway as this game last knew them commanded.
func _hull_told() -> Dictionary:
	return {"ramp": [_hull_turns.ramp, _ramp_wanted()],
			"gangway": [_hull_turns.gangway, _gangway_open]}


## The last command given to the ramp or the gangway holds for the whole crew. Of two commands given
## at once, the one that opens prevails. Who gives a command checks that nobody is in the way: the
## other games follow it, and never answer with a command of their own.
func _take_hull(hull: Dictionary) -> void:
	var known := _hull_told()
	for part: String in known:
		var told_part: Array = hull.get(part, [-1, false])
		var turn := int(told_part[0])
		var open := bool(told_part[1])
		if turn < int(known[part][0]) or (turn == int(known[part][0]) and not open):
			continue
		_hull_turns[part] = turn
		if open == bool(known[part][1]):
			continue
		if part == "ramp":
			_move_ramp(open)
		else:
			_gangway_open = open
			if _gangway != null:
				_gangway.request(open)


## The player speaks to those at hand.
func say(words: String) -> void:
	told.emit("say", {"text": words})
	_show_own_bubble(words)


func _show_own_bubble(words: String) -> void:
	if _world == null:
		return
	if _own_bubble == null:
		_own_bubble = Bubble.new(_settings.bubble)
		_world.add_child(_own_bubble)
	_own_bubble.text = words
	_own_bubble.left = Bubble.seconds_for(words, _settings.bubble)


func _follow_own_bubble(delta: float) -> void:
	if _own_bubble == null:
		return
	_own_bubble.position = position_m * PX - Vector2(0, float(_settings.bubble.lift))
	_own_bubble.left -= delta
	if _own_bubble.left <= 0.0:
		_own_bubble.queue_free()
		_own_bubble = null


## What the character can do about its crew: answer an invitation, invite the player beside it or
## dismiss them, leave the vessel of another.
func _crew_actions() -> Array:
	var actions: Array = []
	var invitation: Dictionary = players.get("invitation", {})
	if not invitation.is_empty():
		for accepted: bool in [true, false]:
			actions.append({"action": "crew_accept" if accepted else "crew_decline",
					"captain": invitation.captain, "vessel": invitation.vessel,
					"distance": NAME_REACH_M, "priority": 70})
	if is_guest():
		var leave := {"action": "crew_leave", "passive": true, "apart": true,
				"distance": 1.0e6, "priority": 0}
		if not docked:
			leave["refused"] = "client.actions.not_docked"
		actions.append(leave)
		return actions
	var beside := "" if other_players == null else other_players.nearest(position_m, NAME_REACH_M)
	if beside.is_empty() or not docked:
		return actions
	var member := int(_crew_handles.get(beside, 0))
	var action := {"action": "crew_dismiss" if member > 0 else "crew_invite", "name": beside,
			"member": member, "point": other_players.position_of(beside),
			"distance": position_m.distance_to(other_players.position_of(beside)), "priority": 20}
	if member > 0:
		action["passive"] = true
		action["apart"] = true
	actions.append(action)
	return actions


## A carried container that no view shows any more (set down by an answer that came late, taken
## by a task of the server) is not in the hands: no key could set it down or put it back.
func _release_vanished_container() -> void:
	if carrying_container < 0 or _presumed.has(carrying_container) \
			or int(_presumed_delivery.get("id", -1)) == carrying_container:
		return
	if not _staged_by_id(carrying_container).is_empty() \
			or not _cargo_by_id(carrying_container).is_empty():
		return
	TraceLog.write("action", "view shows no container %d: hands freed (%s)" % [carrying_container, _hands_state()])
	carrying_container = -1


## The feed of the server has ended.
func end() -> void:
	state = "ended"
	_sky.stopped = true
	_show_state()


## The R18 announcement of the containers waiting on the drop zone, or "" when it is empty.
func _standing_notice() -> String:
	var ready := 0
	for item: Dictionary in drop_zone:
		if not _is_received(item):
			ready += 1
	if ready == 0 or texts == null:
		return ""
	return texts.text("client.aboard.containers_available", {"count": ready})


## A container on the drop zone that was unloaded at its destination is received, not prepared for
## loading: it is not announced as ready.
func _is_received(item: Dictionary) -> bool:
	if int(item.get("id", -1)) in _received_ids:
		return true
	var destination := str(item.get("destination", ""))
	return not destination.is_empty() and destination == dock_name


## The request the player can answer here, from the person in contact nearest the player: an offer
## not refused, from its requester (QC-R6, QC-R7), or an accepted request, from its recipient (QC-R11).
func current_quest() -> Dictionary:
	var nearest := {}
	var best := INF
	for quest: Dictionary in quests:
		if not _quest_met_here(quest) or _quest_refused(quest):
			continue
		var requester: Avatar = quest_requesters.get(_quest_person_id(quest))
		var distance := INF if requester == null or not requester.visible \
				else position_m.distance_to(requester.position / PX)
		if distance < REQUESTER_REACH_M and (nearest.is_empty() or distance < best):
			nearest = quest
			best = distance
	return nearest


## An offer is made here by its requester; what an accepted request asks for is handed over here.
static func _quest_met_here(quest: Dictionary) -> bool:
	return quest.get("stage") in ["offered", "accepted", "answered"] and bool(quest.get("here", false))


## An offer the player turned down here; an accepted request is never refused.
func _quest_refused(quest: Dictionary) -> bool:
	return quest.get("stage") == "offered" and _refused_quests.has(_quest_id(quest))


## The person of a request in the port: its requester, or the recipient of its parcel. A requester who
## asked for an item stays where it is until the item comes; one who waits for a reply is met anew.
static func _quest_person_id(quest: Dictionary) -> String:
	var id := _quest_id(quest)
	if quest.get("stage") == "answered":
		return "return|" + id
	return "recipient|" + id if QuestTexts.meets_recipient(quest) else id


## QC-R7: each offer open here has its own requester, standing still with a parcel in hand,
## or empty-handed when it asks for an item, watching the room; it turns to the player who comes near.
## Each waits in its own public room, a bar or the canteen first, drawn from its offer, never an airlock nor a closed room. The recipient
## of an accepted request waits the same way at its station (QC-R11), empty-handed.
func _sync_quest_requesters() -> void:
	var open := {}
	var at_counter := _has_police_counter()
	for quest: Dictionary in quests:
		if _quest_met_here(quest) and not (at_counter and QuestTexts.is_hunt(quest)):
			open[_quest_person_id(quest)] = quest.get("stage") == "offered" \
					and QuestTexts.entrusts_parcel(quest)
	if not docked or _port_passers == null:
		open.clear()
		for leaving: Dictionary in _leaving_requesters:
			if is_instance_valid(leaving.avatar):
				(leaving.avatar as Avatar).queue_free()
		_leaving_requesters.clear()
	for id: String in quest_requesters.keys():
		var gone: Avatar = quest_requesters[id]
		if not open.has(id) or not is_instance_valid(gone):
			if is_instance_valid(gone):
				var route := PackedVector2Array() if not docked or _port_passers == null \
						else _port_passers.exit_route(gone.position / PX)
				if route.size() > 1:
					gone.pose = ""
					_leaving_requesters.append({"avatar": gone, "path": route})
				else:
					gone.queue_free()
			quest_requesters.erase(id)
			_requester_rooms.erase(id)
			_requester_heard.erase(id)
			if quest_bubbles.has(id):
				quest_bubbles[id].queue_free()
				quest_bubbles.erase(id)
	if open.is_empty():
		return
	var taken := [] if station_clerk == null else [station_clerk.position / PX]
	for requester: Avatar in quest_requesters.values():
		taken.append(requester.position / PX)
	var rooms := _port_passers.requester_rooms()
	var preferred := _port_passers.preferred_count(rooms)
	var ids := open.keys()
	ids.sort()
	for id: String in ids:
		if quest_requesters.has(id):
			continue
		var free_preferred: Array[String] = []
		var free_others: Array[String] = []
		for index in rooms.size():
			if not _requester_rooms.values().has(rooms[index]):
				(free_preferred if index < preferred else free_others).append(rooms[index])
		var choices := free_preferred if not free_preferred.is_empty() else free_others
		var spot := Vector2.INF
		var room := ""
		var draw := ("quest-requester:%s" % id).sha256_text().left(8).hex_to_int()
		for offset in choices.size():
			room = choices[(draw + offset) % choices.size()]
			spot = _port_passers.free_floor_in(room,
					func(point: Vector2) -> bool: return _room_for_place(point, taken))
			if spot != Vector2.INF:
				break
		if spot == Vector2.INF:
			continue
		var requester := _add_avatar(Color("6e5a48") if open[id] else Color("4f5e6e"))
		requester.name = "QuestRequester" if open[id] else "QuestRecipient"
		requester.greyscale = true
		requester.pose = "waiting" if open[id] else ""
		requester.position = spot * PX
		quest_requesters[id] = requester
		_requester_rooms[id] = room
		taken.append(spot)


## The requesters look slowly from side to side, and at the player within reach.
func _watch_as_requesters(delta: float) -> void:
	_requester_watch += delta
	_walk_out_requesters(delta)
	for requester: Avatar in quest_requesters.values():
		var player := position_m - requester.position / PX
		if player.length() < REQUESTER_NOTICE_M and player != Vector2.ZERO:
			requester.facing = player
		else:
			requester.facing = Vector2.DOWN.rotated(sin(_requester_watch * 0.45) * 1.1)
		requester.advance(delta, Vector2.ZERO)
	_speak_as_requesters(delta)


## A requester whose offer was taken walks out of the port, and leaves the scene on arrival.
func _walk_out_requesters(delta: float) -> void:
	if _port_passers == null:
		return
	for index in range(_leaving_requesters.size() - 1, -1, -1):
		var leaving: Dictionary = _leaving_requesters[index]
		var walker: Avatar = leaving.avatar
		var path: PackedVector2Array = leaving.path
		if not is_instance_valid(walker) or path.is_empty():
			if is_instance_valid(walker):
				walker.queue_free()
			_leaving_requesters.remove_at(index)
			continue
		var here := walker.position / PX
		var next := here.move_toward(path[0], _port_passers.walking_speed * delta)
		walker.position = next * PX
		walker.advance(delta, (next - here).normalized())
		if next.distance_to(path[0]) < 0.03:
			path.remove_at(0)
			leaving.path = path


## A requester hails the player coming near; in contact, it makes its offer, with the choices.
## A recipient does the same, and asks for its parcel. The hail stays a short while; the offer stays
## as long as the contact; both go when the player walks away.
func _speak_as_requesters(delta: float) -> void:
	var answered := current_quest()
	for quest: Dictionary in quests:
		if not _quest_met_here(quest):
			continue
		var id := _quest_person_id(quest)
		var requester: Avatar = quest_requesters.get(id)
		if requester == null:
			continue
		var distance := position_m.distance_to(requester.position / PX)
		var phase := ""
		if requester.visible and not _quest_refused(quest) and distance < REQUESTER_NOTICE_M:
			phase = "contact" if distance < REQUESTER_REACH_M else "near"
		var bubble: Bubble = quest_bubbles.get(id)
		var heard := str(_requester_heard.get(id, ""))
		if phase.is_empty():
			_requester_heard.erase(id)
			if bubble != null:
				bubble.visible = false
			continue
		if bubble == null:
			bubble = Bubble.new(_settings.bubble)
			bubble.z_index = 14
			_world.add_child(bubble)
			quest_bubbles[id] = bubble
		var said := QuestTexts.contact(texts, quest) if answered == quest \
				else QuestTexts.hail(texts, quest)
		if bubble.text != said:
			bubble.text = said
		bubble.position = requester.position - Vector2(0, float(_settings.bubble.lift))
		if phase != heard:
			_requester_heard[id] = phase
			if phase == "contact" or heard.is_empty():
				bubble.left = float(_settings.bubble.requester_seconds)
			else:
				bubble.left = 0.0
		elif phase == "near":
			bubble.left -= delta
		bubble.visible = bubble.left > 0.0


## Y accepts an offer or hands over what is carried for it, N refuses an offer.
func _quest_key(event: InputEventKey) -> bool:
	var quest := current_quest()
	if quest.is_empty():
		return false
	var key := _event_key(event)
	if key == KEY_Y and (quest.stage == "offered" or QuestTexts.ready(quest)):
		quest_requested.emit("quest_accept" if quest.stage == "offered" else "quest_deliver",
				int(quest.handle))
		return true
	if key == KEY_N and quest.stage == "offered":
		_refused_quests[_quest_id(quest)] = true
		_show_state()
		return true
	return false


static func _quest_id(quest: Dictionary) -> String:
	return "%s|%s|%s" % [quest.get("requester", ""), quest.get("recipient", ""),
			quest.get("recipient_station", "")]


## B8 R8: a Datapad notification takes the status line; `clear_notification` hands it back to the
## standing announcement.
func show_notification(text: String) -> void:
	notice = text
	_show_state()


func clear_notification(text: String) -> void:
	if notice == text:
		notice = _standing_notice()
		_show_state()


## The result of an order asked by `order_requested`: an accepted result shows nothing, the
## acknowledgement comes as speech; a refusal is shown, translated, on one line.
func order_result(answer: Dictionary) -> void:
	if answer.get("type") == "intent.result" and answer.get("outcome") == "accepted":
		notice = _standing_notice()
	else:
		notice = _refusal_text(answer)
	_show_state()


## The text of a refusal. A refusal with no reason, or with a reason the locale does not know, is
## never shown as an empty identifier: it reads as the failure of the feed.
func _refusal_text(answer: Dictionary) -> String:
	var reason := str(answer.get("reason", ""))
	if reason.is_empty():
		reason = "client.feed_failed"
	return texts.text(reason, answer.get("params", {}))


## The server's answer to a door event: only the character's own repair is announced.
func door_result(action: String, answer: Dictionary) -> void:
	if action != "repair" or answer.get("outcome") == "accepted":
		return
	_repair_door = null
	show_action_refusal(answer)


func _sync_doors() -> void:
	for door: Node2D in doors:
		door.server = _door_states.get(door.key, {})
		door.set_fault(int(door.server.get("broken", 0)), int(door.server.get("generation", 0)))


func _door_station(door: Node2D) -> bool:
	return str(door.get_meta("between_first", "")).begins_with("port_") \
			or str(door.get_meta("between_second", "")).begins_with("port_")


func _report_door(door: Node2D, action: String, side: int) -> void:
	door_event_requested.emit(action, _door_station(door),
			str(door.get_meta("between_first")), str(door.get_meta("between_second")),
			side, door.generation)


func _on_door_event(action: String, door: Node2D, side: int) -> void:
	_report_door(door, action, side)


## The door and side whose intact control box lies where a shot passes, or (-1, 0).
func _door_box_at(at: Vector2) -> Vector2i:
	for index in doors.size():
		var door: Node2D = doors[index]
		if at.distance_to(door.centre) > 1.5:
			continue
		var side: int = door.box_side_at(at, 0.12)
		if side >= 0 and door.broken & (1 << side) == 0:
			return Vector2i(index, side)
	return Vector2i(-1, 0)


## E near a broken door starts the repair; walking away cancels it.
func _try_repair_door() -> bool:
	if state != "aboard" or plan == null or frozen or dead or cuffed or _repair_door != null:
		return false
	for door: Node2D in doors:
		if door.broken == 0:
			continue
		for side in 2:
			if position_m.distance_to(door.box_centre(side)) < REPAIR_REACH:
				_repair_door = door
				_report_door(door, "repair", 0)
				return true
	return false


func _follow_repair() -> void:
	if _repair_door == null:
		return
	if _repair_door.broken == 0:
		_repair_door = null
	elif position_m.distance_to(_repair_door.box_centre(0)) > REPAIR_REACH * 1.6 \
			and position_m.distance_to(_repair_door.box_centre(1)) > REPAIR_REACH * 1.6:
		_report_door(_repair_door, "cancel", 0)
		_repair_door = null


func _add_technician() -> Node2D:
	var technician := _add_avatar(Color("e6c229"))
	technician.accent = Color("2a2a2a")
	technician.helmet_color = Color("fff000")
	technician.pose = "toolbox"
	return technician


func _on_object_maintenance_status(broken: Dictionary, in_service: Dictionary) -> void:
	if _drawing != null:
		_drawing.set_broken_props(broken)
		_drawing.set_maintenance_props(in_service)
	if _station_drawing != null:
		_station_drawing.set_broken_props(broken)
		_station_drawing.set_maintenance_props(in_service)


func object_repair_result(target: int, answer: Dictionary) -> void:
	if _object_maintenance != null:
		_object_maintenance.repair_result(target, answer.get("outcome") == "accepted")


func show_action_refusal(answer: Dictionary) -> void:
	notice = _refusal_text(answer)
	_show_state()


## The nearest visible crew member in the room the character is walking through. If the server
## still places either character in another room, F sends the order by intercom instead.
func listener() -> String:
	if plan == null or crowd == null:
		return ""
	var reach := float(_settings.orders.reach)
	var found := ""
	for name: String in crowd.walkers:
		if int(_crew_handles.get(name, 0)) <= 0:
			continue
		var shown: Avatar = crew_avatars.get(name)
		if shown == null or not shown.visible or str(rooms.get(name, "")) != shown_room:
			continue
		var apart: float = crowd.walkers[name].position_m.distance_to(position_m)
		if apart < reach:
			reach = apart
			found = name
	return found


## The drawn room of a crew member: its own, except that a cramped room's crew is moved elsewhere
## for the display (bord.json, `display_fallback`). The character's room is never involved: neither
## its crew nor another room's crew moved into it. What is drawn around the character is exactly
## the crew the world puts there, so an order offered always has a chance to be accepted.
func crew_display_room(room: String) -> String:
	var fallback: Dictionary = _settings.places.get("display_fallback", {})
	var source := plan.piece_named(room)
	if bool(source.get("private_to_captain", false)):
		for piece: Dictionary in plan.pieces:
			if str(piece.get("kind", "")) == str(source.get("kind", "")) \
					and not bool(piece.get("private_to_captain", false)):
				return str(piece.get("piece", room))
		for piece: Dictionary in plan.pieces:
			if not bool(piece.get("private_to_captain", false)):
				return str(piece.get("piece", room))
	if source.is_empty() or str(source.get("kind", "")) != str(fallback.get("from", "")) \
			or room == server_room:
		return room
	for piece: Dictionary in plan.pieces:
		if str(piece.get("kind", "")) != str(fallback.get("to", "")):
			continue
		var target := str(piece.get("piece", room))
		return room if target == server_room else target
	return room


## The living crew members the view knows (y) and those of them in a room of the vessel plan (x),
## for the pre-departure checklist of PROG (specs/noyau/mfd-prog.md, 3.3).
func crew_aboard() -> Vector2i:
	var aboard := 0
	for member: Dictionary in _crew_entries.values():
		var room = member.get("room")
		if room != null and plan != null and not plan.piece_named(str(room)).is_empty():
			aboard += 1
	return Vector2i(aboard, _crew_entries.size())


## The key `code` in the menu of the orders, whether it was used: F opens or closes it, Escape
## closes it, digits choose.
func _order_key(code: Key) -> bool:
	if code == KEY_F:
		if not order_menu.is_empty():
			order_menu = ""
		elif not listener().is_empty():
			order_to = listener()
			order_by_intercom = str(server_rooms.get(order_to, "")) != server_room
			order_menu = "kinds"
		else:
			return false
		_show_state()
		return true
	if order_menu.is_empty():
		return false
	if code == KEY_ESCAPE:
		order_menu = ""
		_show_state()
		return true
	if code < KEY_0 or code > KEY_9:
		return false
	_choose(int(code - KEY_0))
	_show_state()
	return true


## Serves what the galley menu lists at `digit`: the character holds it, in its hand, in this room.
func _serve(digit: int) -> void:
	var items: Array = _settings.galley.items
	order_menu = ""
	if digit < 1 or digit > items.size():
		return
	holding = str(items[digit - 1])
	_holding_room = shown_room
	_holding_left = float(_settings.galley.consume_s)
	_paid_meal = false
	if avatar != null:
		avatar.pose = holding


## Eats or drinks while seated; the item is lost when the character leaves the room it was served in.
func _tick_holding(delta: float) -> void:
	if holding.is_empty():
		return
	if shown_room != _holding_room and not _paid_meal:
		_drop_holding()
	elif sitting:
		_holding_left = maxf(0.0, _holding_left - delta)
		if _holding_left <= 0.0 and not _paid_meal:
			meal_eaten.emit(holding == "coffee")
			_drop_holding()
	if _paid_meal and avatar != null:
		avatar.carrying = true
		avatar.pose = "meal" if sitting else ""
		avatar.tray_food = clampf(_holding_left / maxf(float(_settings.galley.consume_s), 0.001), 0.0, 1.0)


func _drop_holding() -> void:
	holding = ""
	_paid_meal = false
	if avatar != null:
		avatar.pose = ""
		avatar.carrying = false
		avatar.tray_food = 1.0


func _open_intercom_menu() -> void:
	order_menu = "intercom_members"
	order_to = ""
	order_by_intercom = true
	_page_from = 0
	_show_state()


func _event_key(event: InputEventKey) -> Key:
	return event.physical_keycode if event.physical_keycode != KEY_NONE else event.keycode


func _choose(digit: int) -> void:
	var orders: Dictionary = _settings.orders
	if order_menu == "canteen":
		order_menu = ""
		if digit == 1 and not _meal_pending and holding.is_empty():
			_meal_pending = true
			_meal_order_room = shown_room
			canteen_meal_requested.emit(_port_module_of(shown_room))
		_show_state()
		return
	if order_menu == "shop":
		var offers := _shop_offers(_shop_shown)
		order_menu = ""
		if digit >= 1 and digit <= offers.size() and not _shop_pending:
			_shop_pending = true
			shop_item_requested.emit(_port_module_of(shown_room), int(offers[digit - 1].offer))
		return
	if order_menu == "hunts":
		var hunts := _hunts_offered()
		order_menu = ""
		if digit >= 1 and digit <= hunts.size():
			quest_requested.emit("quest_accept", int(hunts[digit - 1].handle))
		_show_state()
		return
	if order_menu == "shipyard":
		_choose_vessel(digit)
		return
	if order_menu == "shipyard_parts":
		var parts := _parts_sold_in(_shop_shown)
		var index := _pick(digit, parts.size())
		if index < 0:
			return
		order_menu = ""
		if not _shop_pending:
			_shop_pending = true
			equipment_order_requested.emit(_port_module_of(shown_room), int(parts[index].offer))
		return
	if order_menu == "shipyard_deal":
		order_menu = ""
		var traded := _price_with_trade_in(int(_vessel_offer.price_credits), _commanded_vessel()) > 0
		if (digit == 1 or digit == 2 and traded) and not _shop_pending:
			_shop_pending = true
			vessel_order_requested.emit(_port_module_of(shown_room), int(_vessel_offer.offer),
					digit == 2)
		return
	if order_menu == "galley":
		_serve(digit)
		return
	if order_menu == "intercom_members":
		var members := _crew_entries.keys()
		members.sort()
		if digit == 0:
			order_to = "*"
			order_menu = "kinds"
		elif digit >= 1 and digit <= members.size():
			order_to = str(members[digit - 1])
			order_menu = "kinds"
		return
	elif order_menu == "kinds":
		var kinds := _kinds()
		if digit < 1 or digit > kinds.size():
			return
		var kind: String = kinds[digit - 1]
		if kind == str(orders.with_room):
			order_menu = "rooms"
			_page_from = 0
			return
		_send(kind, "")
	elif order_menu == "rooms":
		var index := _pick(digit, plan.pieces.size())
		if index >= 0:
			_send(str(orders.with_room), str(plan.pieces[index].piece))


## The index `digit` picks in a list of `count` entries shown nine at a time, -1 for none: 0 turns
## the page.
func _pick(digit: int, count: int) -> int:
	if digit == 0:
		_page_from = _page_from + PAGE if _page_from + PAGE < count else 0
		return -1
	var index := _page_from + digit - 1
	return index if index < count else -1


## The page shown of a list, each entry with its digit.
func _page_lines(entries: PackedStringArray) -> PackedStringArray:
	var lines := PackedStringArray()
	for index in range(_page_from, mini(_page_from + PAGE, entries.size())):
		lines.append("%d : %s" % [index - _page_from + 1, entries[index]])
	if entries.size() > PAGE:
		lines.append(texts.text("client.aboard.order_more"))
	return lines


func _send(kind: String, room: String) -> void:
	var entry: Dictionary = _crew_entries.get(order_to, {})
	order_menu = ""
	if order_by_intercom and order_to == "*":
		for member: Dictionary in _crew_entries.values():
			intercom_order_requested.emit(int(member.get("handle", 0)), kind, room)
	elif not entry.is_empty():
		if order_by_intercom:
			intercom_order_requested.emit(int(entry.get("handle", 0)), kind, room)
		else:
			order_requested.emit(int(entry.get("handle", 0)), kind, room)
	order_to = ""
	order_by_intercom = false


## The kinds of the menu: the follow order becomes the release of a member who follows.
func _kinds() -> Array:
	var orders: Dictionary = _settings.orders
	var entry: Dictionary = _crew_entries.get(order_to, {})
	var kinds: Array = orders.kinds.duplicate()
	if str(entry.get("activity", "")) == str(orders.following):
		kinds[kinds.find(orders.following)] = orders.release
	return kinds


func _order_lines() -> PackedStringArray:
	if order_menu == "canteen":
		return PackedStringArray([texts.text("client.canteen.title"),
			texts.text("client.canteen.confirm", {"price": int(_port_layout.get("canteen_price_credits", 0))}),
			texts.text("client.aboard.order_cancel")])
	if order_menu == "shop":
		var listed := PackedStringArray([texts.text("client.shop.title", {"shop": _shop_shown})])
		var offers := _shop_offers(_shop_shown)
		for i in offers.size():
			listed.append("%d : %s" % [i + 1, texts.text("client.shop.offer", {
				"item": texts.text(str(offers[i].designation)),
				"price": int(offers[i].price_credits)})])
		listed.append(texts.text("client.aboard.order_cancel"))
		return listed
	if order_menu == "hunts":
		return _hunt_lines()
	if order_menu == "shipyard":
		return _shipyard_lines()
	if order_menu == "shipyard_deal":
		return _vessel_deal_lines()
	if order_menu == "shipyard_parts":
		return _parts_lines()
	if order_menu == "galley":
		var served := PackedStringArray([texts.text("client.galley.title")])
		var items: Array = _settings.galley.items
		for i in items.size():
			served.append("%d : %s" % [i + 1, texts.text("client.galley." + str(items[i]))])
		served.append(texts.text("client.aboard.order_cancel"))
		return served
	var lines := PackedStringArray([texts.text("client.aboard.order_title", {"name": order_to})])
	if order_menu == "intercom_members":
		var members := _crew_entries.keys()
		members.sort()
		lines.append("0 : " + texts.text("client.aboard.order_all"))
		for i in members.size():
			lines.append("%d : %s" % [i + 1, str(members[i])])
	elif order_menu == "kinds":
		var kinds := _kinds()
		for i in kinds.size():
			lines.append("%d : %s" % [i + 1, texts.text("client.aboard.order." + str(kinds[i]))])
	else:
		var rooms := PackedStringArray()
		for piece: Dictionary in plan.pieces:
			rooms.append(room_name(str(piece.piece)))
		lines.append_array(_page_lines(rooms))
	lines.append(texts.text("client.aboard.order_cancel"))
	return lines


## The result of a move asked by `move_requested`: an `intent.result` or a refusal.
func move_result(answer: Dictionary) -> void:
	if answer.get("type") == "intent.result" and answer.get("outcome") == "accepted":
		notice = _standing_notice()
		return
	notice = _refusal_text(answer)
	var asked := pending
	pending = ""
	# The server already holds the character in the room it asked for: nothing to undo.
	if str(answer.get("reason", "")) == "presence.same_room":
		_trace_connection("move_result same_room ignored shown=%s server=%s" % [shown_room, server_room])
		_show_state()
		return
	# A refusal that answers no move in progress is stale: it never moves the character.
	if asked.is_empty():
		_trace_connection("move_result stale refusal ignored shown=%s" % shown_room)
		_show_state()
		return
	# Back to the room the server holds the character in (the room it left).
	var back := server_room if not server_room.is_empty() else left_room
	_trace_connection("move_result refused room=%s back_to=%s shown=%s" % [asked, back, shown_room])
	_place_in(back)
	_show_state()


## What is shown is the near-truth: the crate leaves the hold and stands on the apron, the hands
## are free, as soon as the character sets it down; the server answer confirms or reverts it.
func _presume_delivery(id: int) -> void:
	var item := _cargo_by_id(id).duplicate()
	if item.is_empty():
		return
	item["slot"] = 0
	item["locked"] = false
	_presumed_delivery = {"id": id, "item": item, "confirmed": false}
	_staging.unload(id)
	carrying_container = -1
	cargo = cargo.filter(func(entry: Dictionary) -> bool: return int(entry.get("id", 0)) != id)
	drop_zone = _with_presumed_delivery(drop_zone)
	_redraw_slots()


## The drop zone as shown: a crate set down but not yet seen by the server stays on the apron, and
## it is no longer in the hold. The presumption ends once the server shows the crate on the zone, or
## shows it nowhere after having accepted the delivery.
func _with_presumed_delivery(staged: Array) -> Array:
	if _presumed_delivery.is_empty():
		return staged
	var id := int(_presumed_delivery.id)
	for entry: Dictionary in staged:
		if int(entry.get("id", 0)) == id:
			_presumed_delivery = {}
			return staged
	var still_in_hold := not _cargo_by_id(id).is_empty()
	if not still_in_hold and bool(_presumed_delivery.confirmed):
		_presumed_delivery = {}
		return staged
	cargo = cargo.filter(func(entry: Dictionary) -> bool: return int(entry.get("id", 0)) != id)
	var shown := staged.duplicate()
	shown.append(_presumed_delivery.item)
	return shown


func _revert_presumed_delivery() -> void:
	if _presumed_delivery.is_empty():
		return
	var id := int(_presumed_delivery.id)
	var item: Dictionary = _presumed_delivery.item
	_presumed_delivery = {}
	_staging.unload(id, true)
	drop_zone = drop_zone.filter(func(entry: Dictionary) -> bool: return int(entry.get("id", 0)) != id)
	cargo = cargo.filter(func(entry: Dictionary) -> bool: return int(entry.get("id", 0)) != id)
	item["slot"] = int(_cargo_by_id(id).get("slot", item.get("slot", 0)))
	cargo.append(item)
	if carrying_container < 0:
		carrying_container = id
	_redraw_slots()


func _redraw_slots() -> void:
	if _slot_layer != null:
		_slot_layer.queue_redraw()


## The server answer to the automatic delivery of one caisson: accepted, it is received at its
## destination; refused, the crate is back in the character's hands.
func delivery_result(answer: Dictionary) -> void:
	var id := int(answer.get("container", -1))
	TraceLog.write("action", "delivery answer container=%d outcome=%s reason=%s (%s)" % [
			id, answer.get("outcome", answer.get("type", "?")), answer.get("reason", ""),
			_hands_state()])
	if answer.get("type") == "intent.result" and answer.get("outcome") == "accepted":
		if not _presumed_delivery.is_empty():
			_presumed_delivery.confirmed = true
			_received_ids.append(int(_presumed_delivery.id))
			_follow_staging()
		# Only the hands of this crate are freed: the next one may already be carried.
		if carrying_container == id or id < 0:
			carrying_container = -1
		notice = texts.text("client.aboard.container_received", {}) if texts != null else ""
	else:
		_revert_presumed_delivery()
		notice = _refusal_text(answer)
	_show_state()


## What is shown is the near-truth: the crate is drawn on its slot, locked, as soon as the
## character sets it down; the server's answer then confirms it or the display is reverted.
func _presume_placement(id: int, slot: int) -> void:
	var item := _staged_by_id(id).duplicate()
	if item.is_empty():
		item = _cargo_by_id(id).duplicate()
	item["id"] = id
	item["slot"] = slot
	item["locked"] = true
	_presumed[id] = {"id": id, "slot": slot, "item": item}
	carrying_container = -1
	cargo = cargo.filter(func(entry: Dictionary) -> bool: return int(entry.get("id", 0)) != id)
	cargo.append(item)
	if _slot_layer != null:
		_slot_layer.queue_redraw()


## A view received before the server's answer does not yet hold the crate: it stays shown.
func _keep_presumed_placement() -> void:
	for id: int in _presumed:
		if _cargo_by_id(id).is_empty():
			cargo = cargo.duplicate()
			cargo.append(_presumed[id].item)


## A crate whose placement was accepted stays on its slot while the server's handling still moves
## it: an older view lists it on the apron, but it cannot be taken again (that would be refused as
## busy and the crate would jump back to where it was set down).
func _keep_placed() -> void:
	var moving := {}
	for task: Dictionary in handling:
		moving[int(task.get("container", -1))] = true
	for id: int in _placed.keys():
		if not _cargo_by_id(id).is_empty() or not moving.has(id):
			_placed.erase(id)
		else:
			cargo = cargo.duplicate()
			cargo.append(_placed[id])


## The crate comes back to the hands only when they are free; otherwise it stays on the drop zone,
## where the next view shows it, and the character keeps the one it holds.
func _revert_presumed_placement(id: int) -> void:
	if not _presumed.has(id):
		return
	cargo = cargo.filter(func(entry: Dictionary) -> bool: return int(entry.get("id", 0)) != id)
	if carrying_container < 0:
		carrying_container = id
	_presumed.erase(id)
	if _slot_layer != null:
		_slot_layer.queue_redraw()


## Outcome of a container placement: the character lets go of it once the server accepts.
func placement_result(answer: Dictionary) -> void:
	var id := int(answer.get("container", -1))
	if id < 0 and not _presumed.is_empty():
		id = int(_presumed.keys()[0])
	TraceLog.write("action", "placement answer container=%d outcome=%s reason=%s (%s)" % [
			id, answer.get("outcome", answer.get("type", "?")), answer.get("reason", ""),
			_hands_state()])
	if answer.get("type") == "intent.result" and answer.get("outcome") == "accepted":
		# Only the hands of this crate are freed: the next one may already be carried.
		if carrying_container == id:
			carrying_container = -1
		if _presumed.has(id):
			_placed[id] = _presumed[id].item
		_presumed.erase(id)
		# The crate rests on its slot: it is no longer on the apron, whatever an older view says.
		drop_zone = drop_zone.filter(func(entry: Dictionary) -> bool: return int(entry.get("id", 0)) != id)
		notice = _standing_notice()
	elif _presumed.has(id) and str(answer.get("reason", "")) in BUSY_REASONS:
		# The server is still moving this crate (or its equipment is busy): that is its own pace, not
		# a refusal of what the character did. The crate stays on its slot, never back in the hands.
		_placed[id] = _presumed[id].item
		_presumed.erase(id)
		drop_zone = drop_zone.filter(func(entry: Dictionary) -> bool: return int(entry.get("id", 0)) != id)
		_redraw_slots()
	else:
		_revert_presumed_placement(id)
		notice = _refusal_text(answer)
	_show_state()


## Whether the character stands close enough to the console to use it (3.5).
func near_console() -> bool:
	if plan == null or plan.console.is_empty():
		return false
	var rect: Rect2 = plan.console.rect
	if not _broken_props.is_empty():
		for prop: Dictionary in plan.props:
			if str(prop.get("kind", "")) in ["console", "cockpit_console"] \
					and prop.rect == rect and _broken_props.has(_prop_contact_id(prop)):
				return false
	return position_m.clamp(rect.position, rect.end).distance_to(position_m) < CONSOLE_REACH


func cargo_index_near() -> int:
	if plan == null or outside or carrying_container >= 0:
		return -1
	var props: Array = plan.props.filter(
			func(prop: Dictionary) -> bool: return prop.get("interaction_id", "") == "cargo_container")
	if not props.is_empty():
		cargo_piece = str(props[0].get("piece", ""))
	# The reach is measured from the edge of the crate, like a console's, not from its centre:
	# a crate is wider than the reach, and the hold is wider than a crate.
	var nearest := -1
	var distance := CONSOLE_REACH
	for index in props.size():
		var rect: Rect2 = props[index].rect
		var apart := position_m.clamp(rect.position, rect.end).distance_to(position_m)
		if apart < distance:
			distance = apart
			nearest = index
	return nearest


func _sync_cargo_positions() -> void:
	if plan == null:
		return
	var props: Array = plan.props.filter(
			func(prop: Dictionary) -> bool: return prop.get("interaction_id", "") == "cargo_container")
	for index in cargo.size():
		var id := int(cargo[index].get("id", 0))
		if not cargo_positions.has(id) and index < props.size():
			cargo_positions[id] = props[index].rect.get_center()


func _cargo_id_near() -> int:
	if outside or carrying_container >= 0:
		return -1
	var index := cargo_index_near()
	return int(_cargo_in_slot(index).get("id", -1)) if _can_take_from_slot(index) else -1


## A crate set on a slot can be taken again once the server has confirmed it; before, it is only
## presumed there and the placement request is still in flight.
func _can_take_from_slot(index: int) -> bool:
	var item := _cargo_in_slot(index)
	var id := int(item.get("id", 0))
	return not item.is_empty() and not _presumed.has(id) and not _held_by_other(id)


## The container set on the slot of prop `index` (slots are numbered from 1, as drawn), whatever
## its rank in the vessel view; empty when the slot is free.
func _cargo_in_slot(index: int) -> Dictionary:
	if index < 0:
		return {}
	for item: Dictionary in cargo:
		if int(item.get("slot", 0)) == index + 1:
			return item
	return {}


func _cargo_by_id(id: int) -> Dictionary:
	for item: Dictionary in cargo:
		if int(item.get("id", 0)) == id:
			return item
	return {}


func _cargo_door_near() -> bool:
	if plan == null:
		return false
	# A carried crate keeps the character a crate-length away from the hatch frame.
	var reach := CONSOLE_REACH + (1.0 if carrying_container >= 0 else 0.0)
	for hatch: Dictionary in _cargo_hatches():
		if hatch.rect.get_center().distance_to(position_m) < reach:
			return true
	return false


## The interaction E triggers: the one picked with the wheel, otherwise the nearest active one.
## The caller uses the returned action for both the prompt and the key dispatch, so an object
## cannot advertise one action and trigger another.
func interaction_near() -> Dictionary:
	return _default_action(actions_near())


func _default_action(actions: Array) -> Dictionary:
	if not _selected_action.is_empty():
		for action: Dictionary in actions:
			if action.key == _selected_action:
				return action
		_selected_action = ""
	for action: Dictionary in actions:
		if not bool(action.get("passive", false)) and not action.has("refused"):
			return action
	return {}


## Every action within reach, in the order the wheel goes through them: the world's interactions
## nearest first, then what the character can do with its own items and clothes. A passive action
## is never the default one: it runs only once picked with the wheel.
func actions_near() -> Array:
	var actions := _world_interactions()
	actions.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		if not is_equal_approx(float(a.distance), float(b.distance)):
			return float(a.distance) < float(b.distance)
		return int(a.priority) > int(b.priority))
	if actions.is_empty() or str(actions[0].action) != "stand":
		actions.append_array(_personal_actions())
	for action: Dictionary in actions:
		action["key"] = "%s:%s:%s:%s:%s:%s" % [action.action, action.get("interaction_id", ""),
				action.get("index", ""), action.get("slot", ""), action.get("item", ""),
				action.get("uniform", action.get("target_piece", ""))]
	return actions


## What the character can do with the items it carries, those on the floor, a fallen body's
## uniform and its own clothes. Hands holding a container can do none of it.
func _personal_actions() -> Array:
	var actions: Array = []
	if plan == null or state != "aboard" or frozen or knocked_out or sitting or outside:
		return actions
	actions.append_array(_crew_actions())
	var busy := carrying_container >= 0
	var corpse := _corpse_near()
	if not corpse.is_empty():
		actions.append({"action": "take_uniform", "subject": corpse,
				"faction": str(_corpse_uniforms[corpse]), "priority": 60,
				"distance": position_m.distance_to(_corpse_positions[corpse])})
	var on_floor := _floor_visible()
	if on_floor:
		for item: Dictionary in _floor_items:
			var point := floor_point(int(item.get("item", 0)))
			actions.append({"action": "take_item", "item": int(item.get("item", 0)),
					"designation": str(item.get("designation", "")), "point": point,
					"distance": position_m.distance_to(point), "priority": 30})
	var receiver := listener()
	var member := int(_crew_handles.get(receiver, 0))
	for item: Dictionary in _carried_items:
		var drop := {"action": "drop_item", "item": int(item.get("item", 0)),
				"designation": str(item.get("designation", "")), "passive": true,
				"distance": 1.0e6, "priority": 0}
		if not _can_put_down():
			drop["refused"] = "client.actions.no_floor"
		actions.append(drop)
		if member > 0:
			actions.append({"action": "give_item", "item": int(item.get("item", 0)),
					"designation": str(item.get("designation", "")), "to": member,
					"name": receiver, "passive": true, "distance": 1.0e6, "priority": 0})
	if server_hit_reporting:
		for uniform: int in _uniform_order:
			if uniform != int(_uniform_handles.get(wardrobe.worn_uniform, 0)):
				actions.append({"action": "wear", "uniform": uniform, "passive": true,
						"faction": str(_uniform_handles.find_key(uniform)),
						"distance": 1.0e6, "priority": 0})
		if not wardrobe.worn_uniform.is_empty():
			actions.append({"action": "wear", "uniform": 0, "passive": true,
					"distance": 1.0e6, "priority": 0})
	elif not wardrobe.worn_uniform.is_empty():
		actions.append({"action": "wear", "uniform": 0, "passive": true,
				"distance": 1.0e6, "priority": 0})
	elif not wardrobe.last_uniform.is_empty():
		actions.append({"action": "wear", "uniform": -1, "passive": true,
				"faction": wardrobe.last_uniform, "distance": 1.0e6, "priority": 0})
	if busy:
		for action: Dictionary in actions:
			action["refused"] = "client.actions.hands_busy"
	return actions


## Takes the radial menu's input: the wheel or the left click that opens it, then every key and
## button while it is open, and the wheel button, which runs the chosen action. With Ctrl held, or
## with nothing within reach, the wheel zooms. Returns true when the event is consumed here.
func _radial_input(event: InputEvent) -> bool:
	if _radial_open:
		return _input_in_radial(event)
	if not (event is InputEventMouseButton and event.pressed) \
			or event.button_index not in [MOUSE_BUTTON_LEFT, MOUSE_BUTTON_MIDDLE,
					MOUSE_BUTTON_WHEEL_UP, MOUSE_BUTTON_WHEEL_DOWN]:
		return false
	var wheel: bool = event.button_index in [MOUSE_BUTTON_WHEEL_UP, MOUSE_BUTTON_WHEEL_DOWN]
	if wheel and event.ctrl_pressed:
		return false
	if state != "aboard" or plan == null or frozen or dead or cuffed or knocked_out \
			or not order_menu.is_empty() or actions_near().is_empty():
		return false
	if event.button_index == MOUSE_BUTTON_MIDDLE:
		_dispatch_action()
		return true
	_radial_actions = _radial_ring()
	_radial_pick = -1
	if wheel:
		var proposed := str(interaction_near().get("key", ""))
		_radial_pick = maxi(0, _radial_actions.find_custom(func(action: Dictionary) -> bool:
			return action.key == proposed or action.get("entries", []).any(
					func(entry: Dictionary) -> bool: return entry.key == proposed)))
		_radial_travel = 0.0
	_radial_open = true
	_redraw_radial()
	return true


func _input_in_radial(event: InputEvent) -> bool:
	if event is InputEventMouseMotion:
		_radial_travel += event.relative.length()
		if _radial_pick >= 0 and _radial_travel < RADIAL_MOUSE_TRAVEL_PX:
			return false
		_radial_pick = radial_sector(make_input_local(event).position - _radial_centre(),
				_radial_actions.size())
		_redraw_radial()
		return false
	if event is InputEventMouseButton:
		if not event.pressed:
			return true
		match event.button_index:
			MOUSE_BUTTON_LEFT, MOUSE_BUTTON_MIDDLE:
				_run_radial_pick()
			MOUSE_BUTTON_RIGHT:
				_leave_radial_ring()
			MOUSE_BUTTON_WHEEL_UP:
				_step_radial_pick(-1)
			MOUSE_BUTTON_WHEEL_DOWN:
				_step_radial_pick(1)
		return true
	if event is InputEventKey:
		if not event.pressed or event.echo:
			return true
		match _event_key(event):
			KEY_LEFT, KEY_UP:
				_step_radial_pick(-1)
			KEY_RIGHT, KEY_DOWN:
				_step_radial_pick(1)
			KEY_ENTER, KEY_KP_ENTER, KEY_E:
				_run_radial_pick()
			KEY_ESCAPE:
				_leave_radial_ring()
		return true
	return false


## The actions within reach as the menu shows them: what the character can do with its own items and
## clothes holds in a single entry, which opens them. An action marked `apart` keeps its own entry.
func _radial_ring() -> Array:
	var ring: Array = []
	var items: Array = []
	for action: Dictionary in actions_near():
		var own := bool(action.get("passive", false)) and not bool(action.get("apart", false))
		(items if own else ring).append(action)
	if items.size() < 2:
		return ring + items
	var group := {"action": "items", "key": "items", "entries": items}
	if items.all(func(entry: Dictionary) -> bool: return entry.has("refused")):
		group["refused"] = items[0].refused
	ring.append(group)
	return ring


## Goes back from the items to the actions, or closes the menu.
func _leave_radial_ring() -> void:
	if not _radial_in_items:
		_close_radial()
		return
	_radial_in_items = false
	_radial_actions = _radial_ring()
	_radial_pick = _radial_actions.find_custom(func(action: Dictionary) -> bool:
		return action.action == "items")
	_radial_travel = 0.0
	_redraw_radial()


## Points the next sector clockwise (`step` 1) or the previous one; from the centre, the first or the
## last.
func _step_radial_pick(step: int) -> void:
	var count := _radial_actions.size()
	_radial_pick = posmod(_radial_pick + step, count) if _radial_pick >= 0 \
			else (0 if step > 0 else count - 1)
	_radial_travel = 0.0
	_redraw_radial()


## Runs the pointed sector's action and closes the menu; the items open in its place; at the centre,
## only closes it.
func _run_radial_pick() -> void:
	var picked := _radial_pick >= 0 and _radial_pick < _radial_actions.size()
	if picked and _radial_actions[_radial_pick].has("entries"):
		_radial_actions = _radial_actions[_radial_pick].entries
		_radial_in_items = true
		_radial_pick = 0
		_radial_travel = 0.0
		_redraw_radial()
		return
	if picked:
		_selected_action = str(_radial_actions[_radial_pick].key)
	_close_radial()
	if picked:
		_dispatch_action()


## Runs what E runs now, the chosen action first.
func _dispatch_action() -> void:
	var key := InputEventKey.new()
	key.pressed = true
	key.keycode = KEY_E
	handle_game_input(key)


func _close_radial() -> void:
	_radial_open = false
	_radial_in_items = false
	_radial_actions = []
	_radial_pick = -1
	_redraw_radial()


func _redraw_radial() -> void:
	if _radial_layer != null:
		_radial_layer.queue_redraw()
	_show_state()


## The character on screen: the world is drawn in the inner viewport, through its camera.
func _radial_centre() -> Vector2:
	return _viewport.get_canvas_transform() * (position_m * PX)


## Closes the radial menu when the character can no longer act.
func _tick_radial() -> void:
	if _radial_open and (state != "aboard" or frozen or dead or cuffed or knocked_out):
		_close_radial()


## The sector of a radial menu of `count` actions pointed at by `offset` (screen pixels from the
## character), the first one at the top and the next ones clockwise; -1 inside the dead zone.
static func radial_sector(offset: Vector2, count: int) -> int:
	if count <= 0 or offset.length() < RADIAL_DEADZONE_PX:
		return -1
	var step := TAU / count
	return int(round(fposmod(offset.angle() + PI / 2.0, TAU) / step)) % count


## The radial menu around the character: one icon per action, the pointed one lit and named at the
## centre, the refused ones greyed with their reason. Drawn at a constant screen size whatever the
## zoom; the hole is wide enough for every name, so the ring keeps still while the choice moves.
func _paint_radial(c: CanvasItem) -> void:
	if not _radial_open or _radial_actions.is_empty():
		return
	var zoom_scale := 1.0 / maxf(camera.zoom.x, 0.01) if camera != null else 1.0
	c.draw_set_transform(position_m * PX, 0.0, Vector2.ONE * zoom_scale)
	var count := _radial_actions.size()
	var step := TAU / count
	var font := ThemeDB.fallback_font
	var names := _radial_actions.map(_radial_text)
	names.append(texts.text("client.aboard.radial.cancel"))
	var hole := radial_hole(font, names)
	var radius := hole + RADIAL_RING_PX
	c.draw_circle(Vector2.ZERO, radius + 6.0, Color(0.02, 0.05, 0.08, 0.72))
	for index in count:
		var action: Dictionary = _radial_actions[index]
		var middle := -PI / 2.0 + index * step
		var picked := index == _radial_pick
		var refused := action.has("refused")
		var wedge := PackedVector2Array()
		for k in 17:
			wedge.append(Vector2.from_angle(middle + step * 0.46 * (k / 8.0 - 1.0)) * radius)
		for k in 17:
			wedge.append(Vector2.from_angle(middle - step * 0.46 * (k / 8.0 - 1.0)) * hole)
		var fill := Color(0.35, 0.9, 1.0, 0.45) if picked else Color(0.2, 0.35, 0.42, 0.55)
		if refused:
			fill = Color(0.4, 0.4, 0.42, 0.5 if picked else 0.3)
		c.draw_colored_polygon(wedge, fill)
		wedge.append(wedge[0])
		c.draw_polyline(wedge, Color(0.55, 1.0, 1.0, 0.9 if picked else 0.35), 2.0, true)
		ActionIcons.paint(c, str(action.action),
				Vector2.from_angle(middle) * (hole + radius) * 0.5, RADIAL_ICON_PX,
				Color("6b7784") if refused else (Color.WHITE if picked else Color("c8e6ea")))
	var pointed: bool = _radial_pick >= 0
	var lines := wrap_text(font, names[_radial_pick if pointed else count])
	var first := (lines.size() - 1) * -0.6 + 0.35
	for index in lines.size():
		c.draw_string(font, Vector2(-RADIAL_TEXT_PX, (first + index * 1.2) * RADIAL_FONT_SIZE),
				lines[index], HORIZONTAL_ALIGNMENT_CENTER, RADIAL_TEXT_PX * 2.0, RADIAL_FONT_SIZE,
				Color.WHITE if pointed else Color("c8e6ea"))
	c.draw_set_transform(Vector2.ZERO)


## What one sector of the radial menu says: the action, and the reason when it is refused.
func _radial_text(action: Dictionary) -> String:
	var text := _interaction_line(action).trim_prefix("E : ").replace("\nE : ", " · ")
	if action.has("refused"):
		text += "\n" + texts.text(str(action.refused))
	return text


## The lines of `text` once cut between words to hold in the width of the menu's centre.
static func wrap_text(font: Font, text: String) -> PackedStringArray:
	var lines := PackedStringArray()
	for paragraph in text.split("\n"):
		var line := ""
		for word in paragraph.split(" ", false):
			var longer := word if line.is_empty() else line + " " + word
			if not line.is_empty() and _radial_width(font, longer) > RADIAL_TEXT_PX:
				lines.append(line)
				longer = word
			line = longer
		lines.append(line)
	return lines


static func _radial_width(font: Font, line: String) -> float:
	return font.get_string_size(line, HORIZONTAL_ALIGNMENT_LEFT, -1, RADIAL_FONT_SIZE).x


## The radius of the menu's hole that covers every one of `names`, whichever is pointed.
static func radial_hole(font: Font, names: Array) -> float:
	var hole := RADIAL_HOLE_PX
	for name: String in names:
		var lines := wrap_text(font, name)
		for index in lines.size():
			var height := (absf(index - (lines.size() - 1) * 0.5) * 1.2 + 0.6) * RADIAL_FONT_SIZE
			hole = maxf(hole, Vector2(_radial_width(font, lines[index]) * 0.5, height).length() + 8.0)
	return hole


## The seat the character sits in, when that seat gives a screen (a pilot seat); empty otherwise.
func _seat_with_screen() -> Dictionary:
	var nearest := {}
	var best := CONSOLE_REACH
	for prop: Dictionary in plan.props:
		if str(prop.get("piece", "")) != shown_room or str(prop.get("action", "")) != "sit":
			continue
		var apart := position_m.distance_to(prop.rect.get_center())
		if apart < best:
			best = apart
			nearest = prop
	return nearest if not str(nearest.get("screen", "")).is_empty() else {}


## The world's interactions within reach, unsorted.
func _world_interactions() -> Array:
	if plan == null or state != "aboard" or frozen or knocked_out:
		return []
	if sitting:
		var seated: Array = [{"action": "stand", "distance": 0.0, "priority": 100,
				"interaction_id": "stand", "screen": "", "index": -1, "page": ""}]
		var seat := _seat_with_screen()
		if not seat.is_empty():
			seated.append({"action": "screen", "distance": 0.0, "priority": 90,
					"interaction_id": str(seat.interaction_id), "screen": str(seat.screen),
					"index": int(seat.get("index", -1)), "page": str(seat.get("page", ""))})
		return seated
	var candidates: Array = []
	# Interior objects remain usable during flight. Station-only interactions are still gated by
	# station_accessible() through the outside branch; the previous outer gate accidentally
	# disabled every E interaction as soon as the vessel left the dock.
	if station_accessible() or not outside:
		if outside:
			if carrying_container >= 0 and _carrying_staged():
				candidates.append({"action": "release", "distance": 1.0e6, "priority": 20})
			if carrying_container >= 0 and not _carrying_staged() and _delivery_near():
				candidates.append({"action": "delivery", "distance":
						position_m.distance_to(_loading_ground().pad.get_center()), "priority": 80})
			elif carrying_container < 0 and _staged_near() >= 0:
				candidates.append({"action": "pickup", "distance": 0.0, "priority": 85})
			elif _cargo_door_near():
				candidates.append({"action": "cargo_door", "distance":
						_cargo_hatch_distance(), "priority": 75})
		else:
			for portal: Dictionary in _portals:
				if str(portal.get("piece", "")) != shown_room:
					continue
				var portal_distance := position_m.distance_to(Vector2(portal.at))
				if portal_distance < CONSOLE_REACH:
					candidates.append({"action": "port_lift", "distance": portal_distance,
						"priority": 70, "target": portal.target,
						"target_piece": portal.target_piece, "point": portal.at})
			if _port_passers != null:
				for seat: Dictionary in _port_passers.available_dining_seats(shown_room):
					var distance := position_m.distance_to(seat.approach)
					if distance < CONSOLE_REACH:
						candidates.append({"action": "canteen_sit", "seat_key": str(seat.key), "interaction_id": str(seat.key),
							"point": seat.approach, "distance": distance, "priority": 56})
				var clinic_state: Dictionary = _port_passers.clinic_player_state()
				if clinic_state.is_empty():
					for seat: Dictionary in _port_passers.available_clinic_seats(shown_room):
						var distance := position_m.distance_to(Vector2(seat.approach))
						if distance < CONSOLE_REACH:
							candidates.append({"action": "clinic_wait", "seat_key": str(seat.key),
								"point": Vector2(seat.approach), "distance": distance, "priority": 57})
				elif str(clinic_state.phase) == "player_follow" and not clinic_state.bed.is_empty():
					var distance := position_m.distance_to(Vector2(clinic_state.bed.approach))
					if distance < CONSOLE_REACH:
						candidates.append({"action": "clinic_lie", "point": Vector2(clinic_state.bed.approach),
							"distance": distance, "priority": 57})
			# Every piece of furniture the plan declares interactive is offered under its own
			# identifier and screen; the client never names a piece of the world.
			var console_declared := false
			var interactive_props: Array = plan.props.duplicate()
			if _station_plan != null:
				interactive_props.append_array(_station_plan.props)
			for prop: Dictionary in interactive_props:
				if str(prop.get("piece", "")) != shown_room:
					continue
				if not _broken_props.is_empty() and _broken_props.has(_prop_contact_id(prop)):
					continue
				var declared := str(prop.get("interaction_id", ""))
				if declared == "personal_locker" and shown_room != captain_private_room():
					continue
				if declared == "delivery_clerk" and not clerk_available():
					continue
				if declared.begins_with("trade_clerk_") and not faction_clerk_available(
						int(prop.get("subject", "0"))):
					continue
				var shop := _shop_of(prop) if declared.is_empty() else ""
				var police := declared.is_empty() and _is_police_counter(prop) and _police_receives()
				if (declared.is_empty() and shop.is_empty() and not police) \
						or declared == "cargo_container":
					continue
				var point: Vector2 = prop.rect.get_center()
				# Wide service desks are usable along their surface, not only opposite their centre.
				if police or str(prop.get("kind", "")) in ["counter", "service_counter", "berth"] \
						or (str(prop.get("kind", "")) == "console" \
							and not str(prop.get("service_id", "")).is_empty()):
					point = position_m.clamp(prop.rect.position, prop.rect.end)
				var apart := position_m.distance_to(point)
				if apart >= CONSOLE_REACH:
					continue
				var screen := str(prop.get("screen", ""))
				var action := str(prop.get("action", ""))
				if action == "canteen_order":
					if _paid_meal and _holding_left <= 0.0:
						action = "canteen_return"
					elif not holding.is_empty() or _meal_pending or int(_port_layout.get("canteen_price_credits", 0)) <= 0:
						continue
				if not shop.is_empty():
					if _shop_pending:
						continue
					action = "shop_order"
				if police:
					action = "hunts"
				if action.is_empty():
					action = "screen" if not screen.is_empty() else ""
				if action.is_empty():
					continue
				console_declared = console_declared or screen == "pilot"
				candidates.append({"action": action, "distance": apart, "priority": 55,
						"interaction_id": declared, "screen": screen, "index": -1,
						"page": str(prop.get("page", "")),
						"subject": str(prop.get("subject", "")), "shop": shop, "point": point,
						"rect": prop.rect})
			for door in doors:
				if not door.manual:
					continue
				var door_distance: float = position_m.distance_to(door.centre)
				if door_distance < CONSOLE_REACH:
					candidates.append({"action": "private_door", "distance": door_distance,
						"priority": 60, "door_key": door.key, "open": door.wanted_open,
						"point": door.centre})
			# Plans without a declared console still offer the one their genre carries.
			if not console_declared and near_console():
				candidates.append({"action": "screen", "distance":
						position_m.distance_to(plan.console.point), "priority": 50,
						"interaction_id": "", "screen": "pilot", "index": -1, "page": "",
						"point": plan.console.point})
			# In flight a crate is only read (its label); it is taken in the hands only when docked.
			var cargo_index := cargo_index_near()
			if station_accessible() and _can_take_from_slot(cargo_index):
				var holds: Array = plan.props.filter(
						func(prop: Dictionary) -> bool:
							return prop.get("interaction_id", "") == "cargo_container")
				var crate: Rect2 = holds[cargo_index].rect
				candidates.append({"action": "cargo", "distance":
						position_m.clamp(crate.position, crate.end).distance_to(position_m),
						"priority": 60, "index": cargo_index,
						"point": holds[cargo_index].rect.get_center()})
			var ramp_button := _ramp_button_point()
			if station_accessible() and ramp_button.x > -1.0e8 \
					and position_m.distance_to(ramp_button) < CONSOLE_REACH:
				candidates.append({"action": "ramp_button", "distance":
						position_m.distance_to(ramp_button), "priority": 65, "point": ramp_button})
			var slot := _free_slot_near()
			if carrying_container >= 0 and _carrying_staged() and slot > 0:
				candidates.append({"action": "place", "distance": 0.0, "priority": 90,
						"slot": slot})
			if carrying_container >= 0:
				candidates.append({"action": "release", "distance": 1.0e6, "priority": 20})
			# The ramp and the gangway only move while docked; in flight they stay shut.
			if station_accessible() and _cargo_door_near():
				candidates.append({"action": "cargo_door", "distance":
						_cargo_hatch_distance(), "priority": 75})
			var gangway_door := _gangway_door_near()
			if gangway_door != null:
				candidates.append({"action": "airlock_door", "distance":
						position_m.distance_to(gangway_door.centre), "priority": 70,
						"open": _gangway_open, "point": gangway_door.centre})
	return candidates


## The room of the captain's personal storage, as the plan declares it.
func captain_private_room() -> String:
	if plan == null:
		return ""
	for piece: Dictionary in plan.pieces:
		if bool(piece.get("private_to_captain", false)):
			return str(piece.get("piece", ""))
	return ""


## The prompt of an interaction declared by the plan: its own translated label when the catalogue
## has one, a generic one otherwise. The console a genre carries keeps its own label.
func _interaction_text(interaction: Dictionary) -> String:
	var identifier := str(interaction.get("interaction_id", ""))
	if identifier.is_empty():
		return texts.text("client.aboard.use_console")
	var key := "client.interaction." + identifier
	if String(texts.translation.get_message(key)).is_empty():
		return texts.text("client.aboard.use_object")
	return texts.text(key)


## Distance from the character to the nearest hatch of the cargo hold.
func _cargo_hatch_distance() -> float:
	var nearest := INF
	for hatch: Dictionary in _cargo_hatches():
		nearest = minf(nearest, hatch.rect.get_center().distance_to(position_m))
	return nearest


func _delivery_near() -> bool:
	var ground := _loading_ground() if outside else null
	return ground != null and (ground.pad.grow(0.6).has_point(position_m)
			or ground.pad.has_point(_carried_centre()))


func _process(delta: float) -> void:
	if _port_signs != null and not outside:
		_port_signs.set_player_position(position_m)
	_punch_cooldown = maxf(0.0, _punch_cooldown - delta)
	_presence_left = maxf(0, _presence_left - delta)
	_follow_police_target(delta)
	if _port_passers != null:
		_port_passers.shown_area = _seen_area().grow(2.0 * PX)
		_port_passers.advance(delta, position_m, shown_room, _openness())
	_watch_as_requesters(delta)
	_age_corpses(delta * _sky.time_rate)
	_sync_pistol()
	if pistol_reload_left > 0.0:
		pistol_reload_left = maxf(0.0, pistol_reload_left - delta)
		if pistol_reload_left <= 0.0:
			var loaded := mini(PISTOL_MAGAZINE - pistol_loaded, pistol_reserve)
			pistol_loaded += loaded
			pistol_reserve -= loaded
	var had_shot := _shot_flash_left > 0.0 or _shot_impact_left > 0.0 \
			or _shot_mark_left > 0.0
	_shot_impact_left = maxf(0.0, _shot_impact_left - delta)
	_shot_mark_left = maxf(0.0, _shot_mark_left - delta)
	_shot_cooldown_left = maxf(0.0, _shot_cooldown_left - delta)
	_tick_shot_reaction(delta)
	if _shot_layer != null and (had_shot or not _corpse_uniforms.is_empty()):
		_shot_layer.queue_redraw()
	_tick_holding(delta)
	if _light_map != null:
		_light_map.shown_area = _seen_area()
	if _drawing != null:
		_drawing.set_thrust(thrust_share(Time.get_ticks_msec()))
	_airlock_indicator_time += delta
	var lamp := [docked, _gangway_open, _gangway_moving(), _airlock_lamp_lit()]
	if _airlock_indicator_layer != null and lamp != _airlock_lamp_drawn:
		_airlock_lamp_drawn = lamp
		_airlock_indicator_layer.queue_redraw()
	_interaction_time += delta
	var ramp_target := 1.0 if _ramp_wanted() else 0.0
	var ramp_moving := not is_equal_approx(_ramp_fraction, ramp_target)
	if not ramp_moving:
		if ramp == 1:
			ramp = 2
		elif ramp == 3:
			ramp = 0
	if ramp_moving:
		_ramp_fraction = move_toward(_ramp_fraction, ramp_target, delta / RAMP_OPEN_SECONDS)
	_follow_ramp_sound(ramp_moving, ramp_target > 0.5, delta)
	if _carrier != null and docked:
		_carrier.advance(delta, position_m if outside else Vector2.INF)
	if _interaction_layer != null:
		_interaction_layer.queue_redraw()
	_tick_radial()
	if _label_layer != null:
		_label_layer.queue_redraw()
	if docked and _dock_layer != null:
		var ground := [dock_name, _port_dock, cargo_piece]
		if ground != _dock_drawn:
			_dock_drawn = ground
			_dock_layer.queue_redraw()
	if not docked and _starfield != null:
		_follow_sky(delta)
	var heading := Vector2.ZERO
	if not frozen and not dead and not knocked_out and not cuffed and not _radial_open \
			and has_focus_in_tree():
		heading = _input_heading()
	advance(delta, heading)
	_follow_cargo_drawing()
	_sync_port_presence()
	if plan != null and state == "aboard":
		_tell_place(delta)
		other_players.advance(delta)
		_follow_own_bubble(delta)
	_check_police_contact(delta)
	_advance_shot(delta)
	_age_bubbles(delta)
	if avatar != null:
		_band.suit = avatar.suit
		_band.accent = avatar.accent
	_place_prompt()
	if _station_ambience != null:
		_station_ambience.follow(position_m, shown_room, docked and state == "aboard", delta)
	_follow_vessel_ambience(delta)


## Draws the ramp and the containers around the hatch again when one of them has changed.
func _follow_cargo_drawing() -> void:
	if _cargo_layer == null:
		return
	if _ramp_fraction != _ramp_drawn:
		_ramp_drawn = _ramp_fraction
		_ramp_layer.queue_redraw()
	var shown := [_ramp_fraction, ramp, _resting_crates(), _carried_crates()]
	if shown != _cargo_drawn:
		_cargo_drawn = shown
		_cargo_layer.queue_redraw()


## The containers in the hands of the character and of the others of its crew, and where each is held.
func _carried_crates() -> Array[Dictionary]:
	var found: Array[Dictionary] = []
	if carrying_container >= 0:
		found.append({"item": _container_by_id(carrying_container), "centre": _carried_centre()})
	if other_players == null:
		return found
	for hands: Dictionary in other_players.loaded():
		var item := _container_by_id(hands.container)
		if not item.is_empty():
			found.append({"item": item, "centre": _held_centre(hands.at, hands.facing)})
	return found


func _container_by_id(id: int) -> Dictionary:
	var item := _cargo_by_id(id)
	return _staged_by_id(id) if item.is_empty() else item


## Whether another player of the crew carries this container.
func _held_by_other(id: int) -> bool:
	return other_players != null and other_players.carries(id)


## Walking into the open cargo hatch crosses it, in either direction, with or without a crate:
## no key is needed, and the character never moves but by the keyboard.
func _cross_cargo_hatch(heading: Vector2) -> void:
	if heading == Vector2.ZERO:
		return
	if ramp != 2 or not station_accessible() or state != "aboard" or _port_closed_ms > 0.0:
		return
	for hatch: Dictionary in _cargo_hatches():
		var outward := _hatch_outward(hatch)
		var centre: Vector2 = hatch.rect.get_center()
		if outside:
			if heading.dot(outward) < -0.5 and _gangway_rect(hatch).has_point(position_m) \
					and (position_m - centre).dot(outward) < 0.3:
				outside = false
				position_m = _inside_the_hatch(hatch, outward)
		elif heading.dot(outward) > 0.5 and _cargo_door_near():
			outside = true
		return


## The nearest free point inside the room behind `hatch`, on the line the character came along:
## the hatch frame is the thickness of the wall, outside every room, where no step is possible.
## The search stays within arm's reach of the hatch: never a jump into the ship.
func _inside_the_hatch(hatch: Dictionary, outward: Vector2) -> Vector2:
	var open := []
	open.resize(plan.doors.size())
	open.fill(1.0)
	var hatches_open: Dictionary = plan.hatch_open
	plan.hatch_open = {}
	for index in plan.hatches.size():
		plan.hatch_open[index] = true
	var found := position_m
	for k in range(0, 12):
		var point := position_m - outward * (0.1 * k)
		if (plan.piece_named(hatch.piece).rect as Rect2).has_point(point) \
				and plan.is_free(point, open):
			found = point
			break
	plan.hatch_open = hatches_open
	return found


## The strip of ground in front of a cargo hatch, from inside the hatch frame to the apron: the
## character crosses the hatch on it without any jump.
func _gangway_rect(hatch: Dictionary) -> Rect2:
	var outward := _hatch_outward(hatch)
	var centre: Vector2 = hatch.rect.get_center()
	var a := centre - outward * 2.5 - outward.orthogonal() * 0.9
	var b := centre + outward * 1.5 + outward.orthogonal() * 0.9
	return Rect2(a, Vector2.ZERO).expand(b)


func has_focus_in_tree() -> bool:
	var focused := get_viewport().gui_get_focus_owner()
	return focused == null or not focused is LineEdit


## One frame: the character walks along `heading`, doors open at its approach, and crossing into
## another room asks the server to move there.
func advance(delta: float, heading: Vector2) -> void:
	if cuffed:
		heading = Vector2.ZERO
	if plan == null:
		return
	_follow_doze(delta, heading)
	_advance_gangway(delta)
	_cross_cargo_hatch(heading)
	var carried_inside := carrying_container >= 0 and not outside and _carrying_staged()
	if heading != Vector2.ZERO and not (carried_inside and not _crate_fits(
			position_m, heading.normalized(), plan, _openness())):
		facing_m = heading.normalized()
	if outside:
		if heading != Vector2.ZERO:
			_walk_outside(heading * _walk_speed() * delta)
		avatar.position = position_m * PX
		avatar.advance(delta, heading)
		camera.position = camera.position.lerp(position_m * PX, 1.0 - exp(-5.0 * delta))
		_update_hatch_state()
		_show_state()
		return
	var navigation: DeckPlan = _vessel_plan if access_state == AccessState.FLIGHT else plan
	var openness := _player_openness()
	if access_state == AccessState.FLIGHT:
		openness = []
		openness.resize(navigation.doors.size())
		openness.fill(1.0)
	if sitting:
		if heading != Vector2.ZERO:
			_stand()
		heading = Vector2.ZERO
	if heading != Vector2.ZERO:
		var before := position_m
		var next := navigation.step(position_m, heading * _walk_speed() * delta, openness)
		# A carried container is solid: the step is refused where it would push it into a wall
		# (unless it already overlaps one, so that nothing ever traps the character).
		if carried_inside and _crate_fits(position_m, facing_m, navigation, openness) \
				and not _crate_fits(next, facing_m, navigation, openness):
			var slid := position_m
			for axis: Vector2 in [Vector2(next.x - position_m.x, 0.0),
					Vector2(0.0, next.y - position_m.y)]:
				if _crate_fits(slid + axis, facing_m, navigation, openness) \
						and navigation.is_free(slid + axis, openness):
					slid += axis
			next = slid
		# The character has the right of way (3.5): the crew steps aside, it is never stopped by
		# them. A narrow passage may leave no room for the step aside; the character still goes.
		crowd.lets_character_pass(before, next)
		position_m = next
		if position_m.is_equal_approx(before):
			heading = Vector2.ZERO
	if cuffed and _escort != null and not knocked_out:
		_escort.advance(delta, openness, crowd, bool(_police_status.get("detained", false)))
		position_m = _escort.walker.position_m
		heading = _escort.walker.heading
		if heading != Vector2.ZERO:
			facing_m = heading
	for name: String in strolls:
		var fight_target := _combat_target_for_name(name)
		if not fight_target.is_empty() and str(rooms.get(name, "")) == shown_room \
				and (_contact_fighting(int(fight_target.kind),
				int(fight_target.target), 0) or _contact_ko(int(fight_target.kind),
				int(fight_target.target), 0)):
			continue
		if _station_npc_handles.has(name) and not _police_status.is_empty() \
				and not bool(_police_status.get("closed", false)):
			continue
		var stroller = crowd.walkers.get(name)
		if stroller != null:
			strolls[name].advance(delta, stroller, _standing_near(name))
	_start_talks()
	_update_npc_fights(delta)
	crowd.advance(delta, openness, position_m, true)
	_move_crew(delta)
	# A door opens for anyone near it, the character or a crew member (3.6).
	var approached := _approached_doors()
	for index in doors.size():
		var door: Door = doors[index]
		if door == _airlock_door or (door == _dock_door and not _gangway.is_open()):
			continue
		var was_open: bool = door.wanted_open
		if door.manual:
			door.advance(delta, door.wanted_open)
		else:
			door.advance(delta, approached.has(index) or (may_pass(door, _services)
					and position_m.distance_to(door.centre) < _door_reach(door)))
		_hear_door(door, was_open)
	if _maintenance != null:
		_maintenance.advance(delta, doors, _openness(), position_m, shown_room)
	if _object_maintenance != null:
		_object_maintenance.advance(delta, _openness())
	_follow_repair()
	var here: String = navigation.piece_at(position_m).get("piece", "")
	if not here.is_empty() and here != shown_room:
		var from := shown_room
		if _port_passers != null and not _port_passers.clinic_player_state().is_empty():
			_port_passers.cancel_clinic_player()
		shown_room = here
		if pending.is_empty() and here != server_room:
			_ask(here, from)
	avatar.position = position_m * PX
	avatar.advance(delta, heading)
	camera.position = camera.position.lerp(position_m * PX, 1.0 - exp(-5.0 * delta))
	_update_hatch_state()
	_show_state()


## A door already open closes a little further than where it opens, so that nobody standing at
## the limit makes it flap.
## Tells the ambience of the station or of the vessel that `door` starts to open or to shut.
func _hear_door(door: Door, was_open: bool) -> void:
	if door.wanted_open == was_open:
		return
	if _station_ambience != null \
			and (str(door.get_meta("between_first", "")).begins_with("port_") \
				or str(door.get_meta("between_second", "")).begins_with("port_")):
		_station_ambience.door_changed(door.centre, door.wanted_open)
	else:
		_vessel_ambience.door_changed(door.centre.distance_to(position_m))


func _door_reach(door: Door) -> float:
	return DOOR_LEAVE if door.wanted_open else DOOR_REACH


## The doors, by index, that a crew member or a passer-by has come close enough to open. Each
## person only meets the few doors of its own cell, not all those of the station.
func _approached_doors() -> Dictionary:
	if _door_cells.is_empty():
		for index in doors.size():
			var centre: Vector2 = doors[index].centre
			var first := _door_cell(centre - Vector2.ONE * DOOR_LEAVE)
			var last := _door_cell(centre + Vector2.ONE * DOOR_LEAVE)
			for x in range(first.x, last.x + 1):
				for y in range(first.y, last.y + 1):
					_door_cells.get_or_add(Vector2i(x, y), []).append(index)
	var people := PackedVector2Array()
	for walker in crowd.walkers.values():
		people.append(walker.position_m)
	if _port_passers != null:
		people.append_array(_port_passers.standing_points())
	if other_players != null:
		people.append_array(other_players.standing_points())
	var found := {}
	for at in people:
		for index: int in _door_cells.get(_door_cell(at), []):
			if not found.has(index) and at.distance_to(doors[index].centre) < _door_reach(doors[index]):
				found[index] = true
	return found


static func _door_cell(at: Vector2) -> Vector2i:
	return Vector2i((at / DOOR_CELL).floor())


func _ask(room: String, from: String) -> void:
	if plan.piece_named(room).get("local_only", false):
		pending = ""
		return
	pending = room
	left_room = from
	move_requested.emit(room)


func _unhandled_input(event: InputEvent) -> void:
	handle_game_input(event)


## The interface owner routes gameplay before GUI buttons consume keyboard events.
func handle_game_input(event: InputEvent) -> void:
	if (event is InputEventKey or event is InputEventMouseButton) and event.pressed:
		_idle_s = 0.0
		if _dozing:
			# The world still holds the character asleep: the key that wakes it does nothing else.
			_wake_from_doze()
			get_viewport().set_input_as_handled()
			return
	if _radial_input(event):
		get_viewport().set_input_as_handled()
		return
	if state == "aboard" and not frozen and not dead and not cuffed and event is InputEventKey \
			and event.pressed and not event.echo and _quest_key(event):
		get_viewport().set_input_as_handled()
		return
	if cuffed and not dead and not frozen and state == "aboard" \
			and bool(_police_status.get("detained", false)) and not _bail_pending \
			and event is InputEventKey and event.pressed and not event.echo \
			and _event_key(event) == KEY_E:
		_bail_pending = true
		police_bail_requested.emit()
		get_viewport().set_input_as_handled()
		return
	if dead or cuffed or knocked_out:
		return
	if event is InputEventKey and event.pressed and not event.echo \
			and _event_key(event) == KEY_T and state == "aboard" and plan != null \
			and not frozen and pistol_drawn:
		_reload_pistol()
		get_viewport().set_input_as_handled()
		return
	if event is InputEventKey and event.pressed and not event.echo \
			and _event_key(event) == KEY_G and state == "aboard" and plan != null \
			and not frozen and order_menu.is_empty():
		_toggle_pistol()
		get_viewport().set_input_as_handled()
		return
	if event is InputEventKey and event.pressed and not event.echo \
			and _event_key(event) == KEY_SPACE and state == "aboard" \
			and plan != null and not frozen and not dead and not knocked_out and not cuffed \
			and _hands_free_for_pistol():
		var aim: Vector2 = _viewport.get_canvas_transform().affine_inverse() \
				* get_local_mouse_position() / PX
		if pistol_drawn:
			_fire_at(aim)
		else:
			_punch_at(aim)
		get_viewport().set_input_as_handled()
		return
	if event is InputEventKey and event.pressed and not event.echo \
			and _event_key(event) == KEY_E:
		if plan == null or frozen:
			TraceLog.write("action", "E ignored: plan=%s frozen=%s" % [plan != null, frozen])
		else:
			var candidate := interaction_near()
			TraceLog.write("action", "E → %s (%s)" % [
					str(candidate.get("action", "nothing in reach")), _hands_state()])
	if plan == null or frozen:
		return
	# Only a key press needs the interaction: mouse motion would otherwise rebuild it every event.
	var interaction := interaction_near() \
			if event is InputEventKey and event.pressed and not event.echo else {}
	if event is InputEventKey and event.pressed and not event.echo \
			and _order_key(_event_key(event)):
		get_viewport().set_input_as_handled()
	elif event is InputEventKey and event.pressed and not event.echo \
			and _event_key(event) == KEY_I:
		inventory_requested.emit()
		get_viewport().set_input_as_handled()
	elif event is InputEventKey and event.pressed and not event.echo \
			and _event_key(event) == KEY_E and _try_repair_door():
		get_viewport().set_input_as_handled()
	elif event is InputEventKey and event.pressed and not event.echo \
			and _event_key(event) == KEY_E and _run_personal_action(interaction):
		get_viewport().set_input_as_handled()
	elif event is InputEventKey and event.pressed and not event.echo \
			and _event_key(event) == KEY_E \
			and str(interaction.get("action", "")) == "personal_storage":
		personal_storage_requested.emit()
		get_viewport().set_input_as_handled()
	elif event is InputEventKey and event.pressed and not event.echo \
			and _event_key(event) == KEY_E \
			and str(interaction.get("action", "")) == "private_door":
		for door in doors:
			if door.manual and int(door.key) == int(interaction.get("door_key", -1)):
				door.advance(0.0, not door.wanted_open)
		get_viewport().set_input_as_handled()
	elif event is InputEventKey and event.pressed and not event.echo \
			and _event_key(event) == KEY_E \
			and str(interaction.get("action", "")) == "port_lift":
		position_m = Vector2(interaction.target)
		shown_room = str(interaction.target_piece)
		avatar.position = position_m * PX
		camera.position = avatar.position
		get_viewport().set_input_as_handled()
	elif event is InputEventKey and event.pressed and not event.echo \
			and _event_key(event) == KEY_E and interaction.get("action", "") == "screen":
		interaction_used.emit(str(interaction.get("interaction_id", "")),
				str(interaction.get("screen", "")), int(interaction.get("index", -1)),
				str(interaction.get("page", "")), str(interaction.get("subject", "")))
		get_viewport().set_input_as_handled()
	elif event is InputEventKey and event.pressed and not event.echo \
			and _event_key(event) == KEY_E and interaction.get("action", "") == "intercom":
		_open_intercom_menu()
		get_viewport().set_input_as_handled()
	elif event is InputEventKey and event.pressed and not event.echo and _event_key(event) == KEY_E and interaction.get("action", "") in ["canteen_order", "canteen_return", "canteen_sit", "shop_order", "hunts"]:
		match str(interaction.action):
			"canteen_order": order_menu = "canteen"
			"hunts": order_menu = "hunts"
			"shop_order":
				_shop_shown = str(interaction.shop)
				order_menu = "shop" if _vessels_sold_in(_shop_shown).is_empty() else "shipyard"
			"canteen_return": _drop_holding()
			"canteen_sit": _sit_canteen(str(interaction.seat_key))
		_show_state()
		get_viewport().set_input_as_handled()
	elif event is InputEventKey and event.pressed and not event.echo and _event_key(event) == KEY_E and interaction.get("action", "") in ["clinic_wait", "clinic_lie"]:
		if interaction.action == "clinic_wait":
			var seat: Dictionary = _port_passers.reserve_clinic_seat(shown_room, str(interaction.seat_key), avatar)
			if not seat.is_empty():
				position_m = Vector2(seat.centre)
				avatar.position = position_m * PX
				avatar.seated = true
				sitting = true
		else:
			var bed: Vector2 = _port_passers.clinic_player_lie()
			if bed.is_finite():
				position_m = bed
				avatar.position = position_m * PX
				sitting = true
				if _clinic_price() > 0:
					clinic_care_requested.emit(_port_module_of(shown_room))
		_show_state()
		get_viewport().set_input_as_handled()
	elif event is InputEventKey and event.pressed and not event.echo \
			and _event_key(event) == KEY_E and interaction.get("action", "") == "galley":
		order_menu = "galley"
		_show_state()
		get_viewport().set_input_as_handled()
	elif event is InputEventKey and event.pressed and not event.echo \
			and _event_key(event) == KEY_E and interaction.get("action", "") == "sleep":
		_lie_down(interaction)
		get_viewport().set_input_as_handled()
	elif event is InputEventKey and event.pressed and not event.echo \
			and _event_key(event) == KEY_E and interaction.get("action", "") == "sit":
		_sit(interaction)
		if not str(interaction.get("screen", "")).is_empty():
			interaction_used.emit(str(interaction.get("interaction_id", "")),
					str(interaction.screen), int(interaction.get("index", -1)),
					str(interaction.get("page", "")), str(interaction.get("subject", "")))
		get_viewport().set_input_as_handled()
	elif event is InputEventKey and event.pressed and not event.echo \
			and _event_key(event) == KEY_E and interaction.get("action", "") == "stand":
		_stand()
		get_viewport().set_input_as_handled()
	elif event is InputEventKey and event.pressed and not event.echo \
			and _event_key(event) == KEY_E and interaction.get("action", "") == "cargo":
		var id := _cargo_id_near()
		var item := _cargo_by_id(id)
		if int(item.get("quantity_kg", 0)) > 0:
			carrying_container = id
			if _slot_layer != null:
				_slot_layer.queue_redraw()
		get_viewport().set_input_as_handled()
	elif event is InputEventKey and event.pressed and not event.echo \
			and _event_key(event) == KEY_R and station_accessible() \
			and _cargo_door_near():
		# Opens when closed or closing, closes when open or opening.
		_request_ramp()
		get_viewport().set_input_as_handled()
	elif event is InputEventKey and event.pressed and not event.echo \
			and _event_key(event) == KEY_E and interaction.get("action", "") == "ramp_button":
		_request_ramp()
		get_viewport().set_input_as_handled()
	elif event is InputEventKey and event.pressed and not event.echo \
			and _event_key(event) == KEY_E and interaction.get("action", "") == "cargo_door":
		_request_ramp()
		get_viewport().set_input_as_handled()
	elif event is InputEventKey and event.pressed and not event.echo \
			and _event_key(event) == KEY_E and interaction.get("action", "") == "pickup":
		var staged := _staged_near()
		if staged >= 0 and staged < drop_zone.size():
			carrying_container = int(drop_zone[staged].get("id", -1))
		get_viewport().set_input_as_handled()
	elif event is InputEventKey and event.pressed and not event.echo \
			and _event_key(event) == KEY_E and interaction.get("action", "") == "release":
		carrying_container = -1
		if _slot_layer != null:
			_slot_layer.queue_redraw()
		get_viewport().set_input_as_handled()
	elif event is InputEventKey and event.pressed and not event.echo \
			and _event_key(event) == KEY_E and interaction.get("action", "") == "place":
		var placed := carrying_container
		var slot_number := int(interaction.get("slot", 0))
		_presume_placement(placed, slot_number)
		container_placement_requested.emit(placed, slot_number)
		get_viewport().set_input_as_handled()
	elif event is InputEventKey and event.pressed and not event.echo \
			and _event_key(event) == KEY_E and interaction.get("action", "") == "airlock_door":
		_request_gangway(not _gangway_open)
		get_viewport().set_input_as_handled()
	elif event is InputEventKey and event.pressed and not event.echo \
			and _event_key(event) == KEY_E and interaction.get("action", "") == "delivery":
		var id := carrying_container
		var quantity := int(_cargo_by_id(id).get("quantity_kg", 0))
		_presume_delivery(id)
		cargo_delivery_requested.emit(id, quantity)
		get_viewport().set_input_as_handled()
	elif event is InputEventMouseButton and event.pressed:
		var factor := 0.0
		if event.button_index == MOUSE_BUTTON_WHEEL_UP:
			factor = 1.2
		elif event.button_index == MOUSE_BUTTON_WHEEL_DOWN:
			factor = 1.0 / 1.2
		if factor > 0.0:
			camera.zoom = Vector2.ONE * clampf(camera.zoom.x * factor, ZOOM_MIN, ZOOM_MAX)


## Starts a projectile at the visible muzzle. Its path is tested as it travels, so a moving
## character is hit only if it is still in the projectile's way.
func _sync_port_presence(force := false) -> void:
	if _port_passers == null or not docked or cuffed:
		return
	var parts := shown_room.split("_")
	if parts.size() != 3 or parts[0] != "port":
		if bool(_last_port_presence.get("present", false)):
			station_presence_changed.emit(int(_last_port_presence.module),
					int(_last_port_presence.x_mm), int(_last_port_presence.y_mm), false, false)
			_last_port_presence.clear()
		return
	var local := _port_passers.local_from_point(shown_room, position_m)
	if local.x < 0:
		return
	var module := int(parts[1])
	if force or _last_port_presence.is_empty() \
			or int(_last_port_presence.get("module", -1)) != module \
			or bool(_last_port_presence.get("armed", false)) != pistol_drawn \
			or (_presence_left <= 0 and bool(_police_status.get("addressed_to_me", false)) \
				and Vector2(local).distance_to(Vector2(int(_last_port_presence.get("x_mm", 0)), int(_last_port_presence.get("y_mm", 0)))) >= 250):
		station_presence_changed.emit(module, local.x, local.y, pistol_drawn, true)
		_presence_left = 0.5
		_last_port_presence = {"module": module, "x_mm": local.x, "y_mm": local.y,
			"armed": pistol_drawn, "present": true}


func _contact_state(kind: int, target: int, aux: int) -> Dictionary:
	for state: Dictionary in _contacts:
		if int(state.get("kind", 0)) == kind and int(state.get("target", -1)) == target \
				and int(state.get("aux", 0)) == aux:
			return state
	return {}


func _contact_ko(kind: int, target: int, aux: int) -> bool:
	return int(_contact_state(kind, target, aux).get("until", 0)) > _contact_tick


func _contact_fighting(kind: int, target: int, aux: int) -> bool:
	var state := _contact_state(kind, target, aux)
	return int(state.get("hits", 0)) > 0 and int(state.get("until", 0)) == 0 \
			and bool(state.get("attacker_is_me", false))


func _combat_target_for_name(name: String) -> Dictionary:
	if _station_npc_handles.has(name):
		return {"kind": 2, "target": int(_station_npc_handles[name]), "aux": 0,
				"room": shown_room}
	if _crew_handles.has(name):
		return {"kind": 1, "target": int(_crew_handles[name]), "aux": 0,
				"room": shown_room}
	return {}


func _on_passer_counter(slot: int, room: String) -> void:
	if knocked_out or dead or room != shown_room:
		return
	_report_contact_at({"kind": 3, "target": slot, "aux": 0, "room": room}, false, true)


func _on_technician_counter(door: Node2D, room: String) -> void:
	if knocked_out or dead or room != shown_room:
		return
	_report_contact_at({"kind": 6, "target": int(door.key), "aux": 0, "room": room},
			false, true)


func _counter_if_near(actor: Avatar, target: Dictionary, delta: float) -> void:
	if cuffed or knocked_out or dead or target.is_empty() or actor == null or actor.dead \
			or actor.knocked_out or str(target.room) != shown_room:
		return
	var at := actor.position / PX
	if at.distance_to(position_m) > PUNCH_RANGE \
			or plan == null or not plan.clear_melee(at, position_m, _openness()):
		return
	var key := "%d:%d:%d" % [int(target.kind), int(target.target), int(target.aux)]
	var left := maxf(0.0, float(_npc_counter_left.get(key, 0.0)) - delta)
	if left <= 0.0:
		left = 1.0
		actor.punch()
		if int(_npc_counter_tick.get(key, -1)) != _contact_tick:
			_npc_counter_tick[key] = _contact_tick
			_report_contact_at(target, false, true)
	_npc_counter_left[key] = left


func _update_npc_fights(delta: float) -> void:
	for name: String in crew_avatars:
		var target := _combat_target_for_name(name)
		if target.is_empty():
			continue
		var actor: Avatar = crew_avatars[name]
		actor.knocked_out = _contact_ko(int(target.kind), int(target.target), 0)
		var walker = crowd.walkers.get(name)
		if actor.knocked_out:
			if walker != null:
				walker.stop()
			continue
		if _station_npc_handles.has(name) and bool(_police_status.get("addressed_to_me", false)) \
				and not bool(_police_status.get("closed", false)):
			continue # The arrest handles the officer's melee contacts.
		if not _contact_fighting(int(target.kind), int(target.target), 0) \
				or str(rooms.get(name, "")) != shown_room:
			continue
		if walker != null and str(rooms.get(name, "")) == shown_room:
			actor.seated = false
			actor.pose = ""
			var here: Vector2 = walker.position_m
			if here.distance_to(position_m) > 0.8:
				walker.go_to(position_m.move_toward(here, 0.8))
			else:
				walker.stop()
			actor.facing = (position_m - here).normalized()
		_counter_if_near(actor, target, delta)
	if station_clerk != null and _clerk_counter > 0:
		var clerk_target := {"kind": 4, "target": _clerk_counter, "aux": 0, "room": shown_room}
		station_clerk.knocked_out = _contact_ko(4, _clerk_counter, 0)
		if _contact_fighting(4, _clerk_counter, 0):
			station_clerk.pose = ""
			station_clerk.facing = (position_m - station_clerk.position / PX).normalized()
			_counter_if_near(station_clerk, clerk_target, delta)
	for name: String in _trade_clerks:
		var entry: Dictionary = _trade_subjects.get(name, {})
		if entry.is_empty():
			continue
		var actor: Avatar = _trade_clerks[name]
		var counter := int(entry.counter)
		var issuer := int(entry.issuer)
		actor.knocked_out = _contact_ko(5, counter, issuer)
		if _contact_fighting(5, counter, issuer):
			actor.pose = ""
			actor.facing = (position_m - actor.position / PX).normalized()
			_counter_if_near(actor, {"kind": 5, "target": counter, "aux": issuer,
					"room": shown_room}, delta)


func _prop_contact_id(prop: Dictionary) -> int:
	return DeckPlan.prop_contact_id(prop)


func _object_at(at: Vector2) -> Dictionary:
	var source: DeckPlan = _station_plan if shown_room.begins_with("port_") else _vessel_plan
	if source == null:
		return {}
	for prop: Dictionary in source.props:
		if str(prop.get("piece", "")) != shown_room or str(prop.get("kind", "")) \
				in ["shopfront", "shop_wall", "marking"]:
			continue
		var rect: Rect2 = prop.rect
		if at.clamp(rect.position, rect.end).distance_to(at) <= DeckPlan.RADIUS + 0.02:
			return prop
	return {}


func _contact_for_avatar(shown: Avatar) -> Dictionary:
	if shown == null or shown.dead or shown.knocked_out:
		return {}
	if _port_passers != null:
		var slot := _port_passers.slot_of_avatar(shown)
		if slot >= 0:
			return {"kind": 3, "target": slot, "aux": 0,
					"room": _port_passers.room_of_avatar(shown)}
	var name := _npc_name(shown)
	if _trade_subjects.has(name):
		var entry: Dictionary = _trade_subjects[name]
		return {"kind": 5, "target": int(entry.counter), "aux": int(entry.issuer),
				"room": shown_room}
	if shown == station_clerk and _clerk_counter > 0:
		return {"kind": 4, "target": _clerk_counter, "aux": 0, "room": shown_room}
	if _station_npc_handles.has(name):
		return {"kind": 2, "target": int(_station_npc_handles[name]), "aux": 0,
				"room": shown_room}
	if _crew_handles.has(name):
		return {"kind": 1, "target": int(_crew_handles[name]), "aux": 0,
				"room": shown_room}
	if _maintenance != null:
		var door: Node2D = _maintenance.door_of_avatar(shown)
		if door != null:
			return {"kind": 6, "target": int(door.key), "aux": 0, "room": shown_room}
	return {}


func _report_contact_at(target: Dictionary, shot := false, counter := false) -> void:
	if target.is_empty():
		return
	var room := str(target.get("room", shown_room))
	if room != shown_room:
		return
	var station := room.begins_with("port_")
	if station:
		_sync_port_presence(true)
	contact_requested.emit(int(target.kind), int(target.target), int(target.get("aux", 0)),
			room, station, shot, counter)


func _punch_at(aim: Vector2) -> void:
	if _punch_cooldown > 0.0 or plan == null or avatar == null or sitting:
		return
	var direction := (aim - position_m).normalized()
	if direction == Vector2.ZERO:
		return
	_punch_cooldown = 0.45
	avatar.punch()
	avatar.facing = direction
	for step in range(7, ceili(PUNCH_RANGE / PUNCH_STEP) + 1):
		var at := position_m + direction * float(step) * PUNCH_STEP
		if str(plan.piece_at(at).get("piece", "")) != shown_room:
			return
		var hit := _shot_character_at(at)
		if hit != null:
			_report_contact_at(_contact_for_avatar(hit))
			return
		if _port_passers != null:
			var slot := _port_passers.hit_at(at)
			if slot >= 0:
				_report_contact_at({"kind": 3, "target": slot, "aux": 0,
						"room": shown_room})
				return
		var box_door := _door_box_at(at)
		if box_door.x >= 0:
			var door: Node2D = doors[box_door.x]
			var key := "%d:%d" % [int(door.key), box_door.y]
			var hits := int(_door_box_punches.get(key, 0)) + 1
			_door_box_punches[key] = hits
			if hits >= 5:
				_door_box_punches.erase(key)
				_report_door(door, "hit", box_door.y)
			return
		var prop := _object_at(at)
		if not prop.is_empty():
			_report_contact_at({"kind": 7, "target": _prop_contact_id(prop), "aux": 0,
					"room": shown_room})
			return
		if not plan.is_free(at, _openness()):
			return


func _fire_at(aim: Vector2) -> void:
	if dead or cuffed or not _lying.is_empty() or not pistol_drawn or not _hand_allows("shoot") or not _hands_free_for_pistol() or _shot_cooldown_left > 0.0 \
			or pistol_reload_left > 0.0 or pistol_loaded <= 0 \
			or _world == null or camera == null:
		return
	var direction := (aim - position_m).normalized()
	if direction == Vector2.ZERO:
		return
	direction = direction.rotated(_needs.aim_error())
	pistol_loaded -= 1
	if _maintenance != null:
		_maintenance.shot_fired()
	facing_m = direction
	avatar.facing = direction
	avatar.rotation = direction.angle() + PI * 0.5
	# Use the same local point as the drawn barrel tip, after turning the avatar toward the aim.
	_shot_from = _world.to_local(avatar.to_global(Avatar.PISTOL_MUZZLE)) / PX
	_shot_direction = direction
	_shot_visual_seed += 1
	_shot_distance = 0.0
	_shot_max_distance = maxf(0.0, SHOT_RANGE - position_m.distance_to(_shot_from))
	_shot_to = _shot_from + direction * _shot_max_distance
	_shot_impact_kind = 0
	_shot_travel_duration = _shot_max_distance / SHOT_SPEED
	_shot_flash_left = _shot_travel_duration
	_shot_impact_left = 0.0
	_shot_mark_left = 0.0
	_shot_cooldown_left = _shot_travel_duration + 0.05
	_shot_sound.play_shot()
	if _station_ambience != null and shown_room.begins_with("port_"):
		_station_ambience.react_to_shot()
	if _port_passers != null and shown_room.begins_with("port_"):
		_sync_port_presence(true)
		var local := _port_passers.local_from_point(shown_room, position_m)
		var parts := shown_room.split("_")
		if local.x >= 0 and parts.size() == 3:
			station_shot_fired.emit(int(parts[1]), local.x, local.y)
			_port_passers.on_shot(position_m, shown_room)
	if _shot_layer != null:
		_shot_layer.queue_redraw()


## Checks every short segment traversed this frame against current walls, doors and avatars.
func _advance_shot(delta: float) -> void:
	if _shot_flash_left <= 0.0 or plan == null:
		return
	var next_distance := minf(_shot_max_distance, _shot_distance + SHOT_SPEED * delta)
	var openness := _openness()
	var steps := ceili((next_distance - _shot_distance) / SHOT_STEP)
	for i in range(1, steps + 1):
		var distance := minf(next_distance, _shot_distance + float(i) * SHOT_STEP)
		var at := _shot_from + _shot_direction * distance
		if _training_target != null and _training_target.active() \
				and str(plan.piece_at(at).get("piece", "")) == _training_target_room \
				and at.distance_to(_training_target.position / PX) < 0.55:
			_finish_shot(3, at)
			_training_target.hit()
			_training_target_hits = _training_target.hits
			return
		var box_door := _door_box_at(at)
		if box_door.x >= 0:
			_finish_shot(1, at)
			_report_door(doors[box_door.x], "hit", box_door.y)
			return
		var struck_prop := _object_at(at)
		if not struck_prop.is_empty():
			_finish_shot(1, at)
			_report_contact_at({"kind": 7, "target": _prop_contact_id(struck_prop),
					"aux": 0, "room": shown_room}, true)
			return
		if not plan.is_free(at, openness):
			# Walking clearance stops at a character radius from a solid. Put the molten
			# splash near the visible surface, while keeping it in front of the muzzle.
			var surface_distance := distance if plan.piece_at(at).is_empty() \
					else distance + DeckPlan.RADIUS
			_finish_shot(1, _shot_from + _shot_direction * surface_distance)
			return
		var hit := _shot_character_at(at)
		if hit != null:
			_finish_shot(2, at, hit)
			return
		if _port_passers != null:
			var slot := _port_passers.hit_at(at)
			if slot >= 0:
				_finish_shot(2, at, _port_passers.avatar_of(slot))
				return
	_shot_distance = next_distance
	_shot_flash_left = maxf(0.0, _shot_travel_duration - _shot_distance / SHOT_SPEED)
	if _shot_distance >= _shot_max_distance:
		_finish_shot(0, _shot_to)
	if _shot_layer != null:
		_shot_layer.queue_redraw()


func _finish_shot(kind: int, at: Vector2, hit: Avatar = null) -> void:
	_shot_flash_left = 0.0
	_shot_to = at
	_shot_impact_kind = kind
	_shot_cooldown_left = SHOT_COOLDOWN
	if kind != 0:
		_shot_impact_left = IMPACT_FLASH
		_shot_mark_left = IMPACT_MARK if kind == 1 else 0.0
		_shot_sound.play_impact(kind, _shot_from.distance_to(at))
	if hit != null:
		_shot_hit_avatar = hit
		_shot_hit_left = 0.18
		_hit_reaction_color()
		var name := _npc_name(hit)
		var passer_slot := _port_passers.slot_of_avatar(hit) if _port_passers != null else -1
		var member := int(_crew_entries.get(name, {}).get("handle", 0))
		var technician_door: Node2D = _maintenance.door_of_avatar(hit) \
				if _maintenance != null else null
		if technician_door != null:
			_report_door(technician_door, "worker-hit", 0)
		elif server_hit_reporting:
			if _trade_subjects.has(name):
				var entry: Dictionary = _trade_subjects[name]
				faction_clerk_hit_requested.emit(int(entry.counter), int(entry.issuer))
			elif passer_slot >= 0:
				var target_room := _port_passers.room_of_avatar(hit)
				var local := _port_passers.local_from_point(target_room, at)
				if local.x >= 0:
					station_passer_hit_requested.emit(passer_slot, local.x, local.y)
			elif hit == station_clerk and _clerk_counter > 0:
				clerk_hit_requested.emit(_clerk_counter)
			elif _station_npc_handles.has(name):
				station_npc_hit_requested.emit(int(_station_npc_handles[name]))
			elif hit != station_clerk and member > 0:
				projectile_hit_requested.emit(member, name)
		else:
			_damage_npc(hit)
	if _shot_layer != null:
		_shot_layer.queue_redraw()


## Applies local presentation damage only after the server accepted the reported hit.
func confirm_projectile_hit(name: String) -> void:
	var shown: Avatar = crew_avatars.get(name)
	if shown != null:
		_damage_npc(shown)


func _tick_shot_reaction(delta: float) -> void:
	if _shot_hit_left <= 0.0:
		return
	_shot_hit_left = maxf(0.0, _shot_hit_left - delta)
	_hit_reaction_color()


func _hit_reaction_color() -> void:
	if not is_instance_valid(_shot_hit_avatar):
		_shot_hit_avatar = null
		_shot_hit_left = 0.0
		return
	_shot_hit_avatar.modulate = Color(1.0, 0.68, 0.45).lerp(Color.WHITE,
			1.0 - _shot_hit_left / 0.18)
	if _shot_hit_left <= 0.0:
		_shot_hit_avatar = null


func _hands_free_for_pistol() -> bool:
	return not cuffed and not sitting and carrying_container < 0 and holding.is_empty()


func _reload_pistol() -> void:
	if pistol_reload_left > 0.0 or pistol_loaded >= PISTOL_MAGAZINE or pistol_reserve <= 0:
		return
	pistol_reload_left = PISTOL_RELOAD_SECONDS
	_show_state()


## JSON numbers arrive as floats: item ids are keyed by their integer.
static func hand_items_of(me: Dictionary) -> Dictionary:
	var items := {}
	for entry: Variant in me.get("items", []):
		if entry is Dictionary:
			items[int(entry.get("item", 0))] = Array(entry.get("actions", []))
	return items


## The first carried item allowing `action`, zero if none does.
static func item_allowing(items: Dictionary, action: String) -> int:
	for item: int in items:
		if (items[item] as Array).has(action):
			return item
	return 0


## The items the player sees carried, pending moves included: the inventory opened by I lists them.
func carried_items() -> Array:
	return _carried_items.duplicate(true)


## Moves `item` at once where the player put it: into the hands ("carried"), onto the floor, or out
## of the character's reach ("gone"). The server's lists keep it there until they agree, or until
## the world refuses the move. `entry` describes an item the view does not list yet.
func expect_item_move(item: int, to: String, entry: Dictionary = {}) -> void:
	for listed: Dictionary in _carried_items + _floor_items:
		if int(listed.get("item", 0)) == item:
			entry = listed
	if entry.is_empty():
		return
	# Taken back before the server even showed it put down: its list must first show the item
	# elsewhere, or the old list would pass for the answer.
	var server_place := _server_place(item)
	_item_moves[item] = {"to": to, "entry": entry, "away_first": server_place == to,
			"until_ms": Time.get_ticks_msec() + int(ITEM_MOVE_SECONDS * 1000.0)}
	_reconcile_items()
	_sync_pistol()
	_show_state()


## The world refused moving `item`: the server's lists are the truth again for it.
func item_move_refused(item: int) -> void:
	_item_moves.erase(item)
	_floor_points.erase(item)
	_reconcile_items()
	_sync_pistol()
	_show_state()


## Where the server's lists put `item`: "carried", "floor" or "gone".
func _server_place(item: int) -> String:
	var listed := func(entry: Dictionary) -> bool: return int(entry.get("item", 0)) == item
	if _carried_server.any(listed):
		return "carried"
	if _floor_server.any(listed):
		return "floor"
	return "gone"


## The server's lists with the player's moves applied over them; a move leaves once the server
## shows it, or once it is too old to be still on its way.
func _reconcile_items() -> void:
	_carried_items = _carried_server.duplicate()
	_floor_items = _floor_server.duplicate()
	_hand_items = _hand_items_server.duplicate()
	var now := Time.get_ticks_msec()
	for item: int in _item_moves.keys():
		var move: Dictionary = _item_moves[item]
		var server_place := _server_place(item)
		if server_place != move.to:
			move.away_first = false
		elif not move.away_first:
			_item_moves.erase(item)
			continue
		if now > int(move.until_ms):
			_item_moves.erase(item)
			continue
		var held := func(listed: Dictionary) -> bool: return int(listed.get("item", 0)) != item
		_carried_items = _carried_items.filter(held)
		_floor_items = _floor_items.filter(held)
		_hand_items.erase(item)
		if move.to == "carried":
			_carried_items.append(move.entry)
			_hand_items[item] = _item_actions.get(item, [])
		elif move.to == "floor":
			_floor_items.append(move.entry)


func _hand_allows(action: String) -> bool:
	return (_hand_items.get(_hand_item, []) as Array).has(action)


## Drawing takes a carried shooting item in hand; without one there is nothing to draw.
func _toggle_pistol() -> void:
	if cuffed:
		return
	if not pistol_drawn:
		if not _hands_free_for_pistol():
			return
		_hand_item = item_allowing(_hand_items, "shoot")
		if _hand_item == 0:
			return
	pistol_drawn = not pistol_drawn
	_sync_pistol()
	_show_state()


## The pistol is put away as soon as the character sits, takes something else in hand or no
## longer carries it (left in the locker).
func _sync_hand_lamp() -> void:
	if _hand_lamp != null:
		_hand_lamp.visible = _functions.has(LIGHT)


func _sync_pistol() -> void:
	if pistol_drawn and (not _hands_free_for_pistol() or not _hand_allows("shoot")):
		pistol_drawn = false
	if not pistol_drawn:
		_hand_item = 0
	if avatar != null:
		avatar.pistol_drawn = pistol_drawn


func _shot_character_at(at: Vector2) -> Avatar:
	for other: Avatar in crew_avatars.values():
		if other.visible and at.distance_to(other.position / PX) < SHOT_TARGET_RADIUS:
			return other
	if station_clerk != null and station_clerk.visible \
			and at.distance_to(station_clerk.position / PX) < SHOT_TARGET_RADIUS:
		return station_clerk
	for person: Avatar in _trade_clerks.values():
		if person.visible and not person.dead and at.distance_to(person.position / PX) < SHOT_TARGET_RADIUS:
			return person
	if _maintenance != null:
		for technician: Avatar in _maintenance.avatars():
			if at.distance_to(technician.position / PX) < SHOT_TARGET_RADIUS:
				return technician
	return null


func _apply_outfit() -> void:
	if avatar != null:
		avatar.wear_uniform(wardrobe.worn_uniform, wardrobe.worn_type)
	_show_state()


func _npc_name(shown: Avatar) -> String:
	for name: String in _trade_clerks:
		if _trade_clerks[name] == shown:
			return name
	for name: String in crew_avatars:
		if crew_avatars[name] == shown:
			return name
	return "delivery_clerk" if shown == station_clerk else ""


func _damage_npc(shown: Avatar) -> void:
	var name := _npc_name(shown)
	if name.is_empty() or _dead_npcs.has(name):
		return
	var entry: Dictionary = _crew_entries.get(name, {})
	var hp := int(_npc_hp.get(name, maxi(1, int(entry.get("hp", 3))))) - 1
	_npc_hp[name] = hp
	if hp > 0:
		return
	_declare_npc_dead(shown)


func _forget_clerk() -> void:
	var name := "delivery_clerk"
	_npc_hp.erase(name)
	_dead_npcs.erase(name)
	_corpse_positions.erase(name)
	_corpse_uniforms.erase(name)
	_corpse_types.erase(name)
	_corpse_looks.erase(name)
	_corpse_age.erase(name)
	if station_clerk != null:
		station_clerk.visible = docked
	if _corpse_avatars.has(name):
		_corpse_avatars[name].queue_free()
		_corpse_avatars.erase(name)
	if _shot_layer != null:
		_shot_layer.queue_redraw()


func _declare_npc_dead(shown: Avatar) -> void:
	var name := _npc_name(shown)
	if name.is_empty() or _dead_npcs.has(name):
		return
	_npc_hp[name] = 0
	_dead_npcs[name] = true
	_corpse_positions[name] = shown.position / PX
	_corpse_uniforms[name] = shown.uniform_faction
	_corpse_types[name] = shown.uniform_type
	_corpse_looks[name] = {"suit": shown.suit, "accent": shown.accent,
			"badge": shown.badge, "emblem": shown.emblem,
			"faction": shown.uniform_faction, "greyscale": shown.greyscale,
			"rotation": shown.rotation, "helmet_color": shown.helmet_color}
	_corpse_age[name] = 0.0
	shown.visible = false
	_spawn_corpse(name)
	if crowd != null:
		crowd.forget(name)
	if _police_deployment != null:
		_police_deployment.forget(name)
	if _crew_tags.has(name):
		_crew_tags[name].visible = false
	if _shot_layer != null:
		_shot_layer.queue_redraw()
	_show_state()


func _spawn_corpse(name: String) -> void:
	if _world == null or _corpse_avatars.has(name) or not _corpse_positions.has(name):
		return
	var look: Dictionary = _corpse_looks.get(name, {})
	var body := Avatar.new()
	body.wear_uniform(str(look.get("faction", "")))
	body.suit = look.get("suit", Color("72828c"))
	body.accent = look.get("accent", Color("bbc5c8"))
	body.badge = look.get("badge", Color("e2a04b"))
	body.emblem = str(look.get("emblem", "bar"))
	body.greyscale = bool(look.get("greyscale", false))
	body.helmet_color = look.get("helmet_color", body.helmet_color)
	body.dead = true
	body.rotation = float(look.get("rotation", 0.0)) + 0.45
	body.position = _corpse_positions[name] * PX
	body.z_index = 9
	body.light_mask = 2
	body.self_modulate = Color(0.84, 0.84, 0.86)
	_world.add_child(body)
	_corpse_avatars[name] = body
	if name == "delivery_clerk":
		body.visible = docked


func _age_corpses(delta: float) -> void:
	for name: String in _corpse_age.keys():
		if _server_corpses.has(name):
			continue
		_corpse_age[name] += delta
		if _corpse_age[name] < CORPSE_LIFETIME_SECONDS:
			continue
		_expire_corpse(name)


func _expire_corpse(name: String) -> void:
	_server_corpses.erase(name)
	_corpse_age.erase(name)
	_corpse_positions.erase(name)
	_corpse_uniforms.erase(name)
	_corpse_types.erase(name)
	_corpse_looks.erase(name)
	if _corpse_avatars.has(name):
		_corpse_avatars[name].queue_free()
		_corpse_avatars.erase(name)
	if _shot_layer != null:
		_shot_layer.queue_redraw()
	_show_state()


func _corpse_near() -> String:
	var nearest := ""
	var distance := 1.0
	for name: String in _corpse_uniforms:
		if str(_corpse_uniforms[name]).is_empty():
			continue
		var at: Vector2 = _corpse_positions[name]
		var apart := position_m.distance_to(at)
		if apart < distance:
			nearest = name
			distance = apart
	return nearest


## Runs a personal action picked in the list, or explains why the chosen action is refused;
## false for the world's interactions, which the caller dispatches.
func _run_personal_action(action: Dictionary) -> bool:
	var kind := str(action.get("action", ""))
	if not kind in ["take_uniform", "take_item", "drop_item", "give_item", "wear",
			"crew_accept", "crew_decline", "crew_invite", "crew_dismiss", "crew_leave"] \
			and not action.has("refused"):
		return false
	_selected_action = ""
	if action.has("refused"):
		notice = texts.text(str(action.refused))
	else:
		match kind:
			"crew_accept", "crew_decline":
				crew_requested.emit("answer", kind == "crew_accept")
			"crew_invite":
				crew_requested.emit("invite", str(action.name))
			"crew_dismiss":
				crew_requested.emit("dismiss", int(action.member))
			"crew_leave":
				crew_requested.emit("leave", null)
			"take_uniform":
				_loot_uniform_near()
			"take_item":
				expect_item_move(int(action.item), "carried")
				personal_item_transfer_requested.emit(int(action.item), "carried", 0)
			"drop_item":
				_floor_points[int(action.item)] = position_m
				expect_item_move(int(action.item), "floor")
				personal_item_transfer_requested.emit(int(action.item), "floor", 0)
			"give_item":
				expect_item_move(int(action.item), "gone")
				personal_item_transfer_requested.emit(int(action.item), "give", int(action.to))
			"wear":
				if server_hit_reporting:
					outfit_wear_requested.emit(int(action.uniform))
				else:
					wardrobe.toggle_civilian()
					_apply_outfit()
	_show_state()
	return true


func _loot_uniform_near() -> void:
	var name := _corpse_near()
	if name.is_empty():
		return
	if server_hit_reporting:
		var member := int(_crew_handles.get(name, 0))
		if member > 0:
			uniform_take_requested.emit(member)
		elif _station_npc_handles.has(name):
			station_uniform_take_requested.emit(int(_station_npc_handles[name]))
		return
	var affiliation := str(_corpse_uniforms[name])
	if wardrobe.take_from_dead(affiliation, _dead_npcs.has(name),
			str(_corpse_types.get(name, ""))):
		wardrobe.wear(affiliation)
		if _corpse_avatars.has(name):
			var body: Avatar = _corpse_avatars[name]
			body.wear_uniform("")
			var look: Dictionary = _corpse_looks[name]
			look["faction"] = ""
			look["suit"] = body.suit
			look["accent"] = body.accent
			look["emblem"] = body.emblem
		_corpse_uniforms.erase(name)
		_corpse_types.erase(name)
		if _shot_layer != null:
			_shot_layer.queue_redraw()
		_apply_outfit()


func _paint_shot(canvas: CanvasItem) -> void:
	for name: String in _corpse_positions:
		if _corpse_uniforms.has(name) and not str(_corpse_uniforms[name]).is_empty():
			_draw_interaction_ring(canvas, _corpse_positions[name] * PX)
	_player_projectile.origin = _shot_from
	_player_projectile.endpoint = _shot_to
	_player_projectile.direction = _shot_direction
	_player_projectile.distance = _shot_distance
	_player_projectile.flight_left = _shot_flash_left
	_player_projectile.impact_left = _shot_impact_left
	_player_projectile.mark_left = _shot_mark_left
	_player_projectile.kind = _shot_impact_kind
	_player_projectile.seed = _shot_visual_seed
	_player_projectile.paint(canvas)


## Sits the character on the furniture of `interaction`, at its centre or at a free point beside a
## solid one: display only, the world knows only the room. Pressing E again, or walking, stands it
## up (`_stand`).
func _sit(interaction: Dictionary) -> void:
	if avatar == null:
		return
	var centre: Vector2 = interaction.get("point", position_m)
	var target := centre
	var openness := _openness()
	if not plan.is_free(centre, openness):
		for k in 8:
			var beside := centre + Vector2.from_angle(TAU * k / 8.0) * (DeckPlan.RADIUS + 0.18)
			if plan.is_free(beside, openness):
				target = beside
				break
	if not sitting:
		_seat_from = position_m
	sitting = true
	position_m = target
	avatar.position = position_m * PX
	avatar.seated = true
	_show_state()


## Lies down on the berth, the head on its pillow; the server says when the night is over.
func _lie_down(interaction: Dictionary) -> void:
	if avatar == null or not _lying.is_empty():
		return
	if not holding.is_empty():
		_drop_holding()
	var berth: Rect2 = interaction.rect
	_lying = {"approach": position_m}
	sitting = true
	position_m = berth.get_center()
	facing_m = Vector2.LEFT if berth.size.x >= berth.size.y else Vector2.UP
	_draw_lying()
	rest_changed.emit(true)
	_show_state()


func _draw_lying() -> void:
	avatar.position = position_m * PX
	avatar.facing = facing_m
	avatar.pose = "rest"
	avatar.seated = false
	_needs.lying = true


## Leaves the berth without telling the server: it already knows, or refused the rest.
func _leave_berth() -> void:
	if _lying.is_empty():
		return
	position_m = _lying.approach
	_lying.clear()
	sitting = false
	_needs.lying = false
	if avatar != null:
		avatar.pose = ""
		avatar.position = position_m * PX


## What the server says of the hunger, tiredness and sleep of the character, and what follows:
## waking at the end of the night or when hurt, standing up again after being put down.
func _follow_needs(me: Dictionary) -> void:
	var before := _needs.hp
	var news := _needs.ingest(me)
	_band.show_gauges(_needs.gauges, {"hunger": _needs.hunger, "tiredness": _needs.tiredness},
			_needs.wounded)
	if not news.is_empty() and not dead:
		show_notification(news)
	if dead or cuffed or knocked_out:
		_leave_berth()
		_wake_from_doze()
	elif _dozing and _needs.hp < before:
		_wake_from_doze()
	elif not _lying.is_empty() and ((_needs.asleep and _needs.rested) or _needs.hp < before):
		_stand()
		show_notification(texts.text(
				"client.needs.hurt_awake" if _needs.hp < before else "client.needs.awake"))
	_asleep_elsewhere = _asleep_elsewhere + 1 \
			if _needs.asleep and _lying.is_empty() and not _dozing and not dead else 0
	if _asleep_elsewhere == 3:
		_asleep_elsewhere = 0
		rest_changed.emit(false)
	if not dead:
		_recovery_asked = false
	elif bool(me.get("can_recover", false)) and not _recovery_asked:
		_recovery_asked = true
		recovery_requested.emit()


## The answer to a refused meal, rest or recovery.
func need_refused(kind: String, answer: Dictionary) -> void:
	if kind == "rest_change" and _dozing:
		_end_doze()
		_idle_s = -DOZE_REFUSED_S
		return
	if kind == "rest_change":
		_leave_berth()
	elif kind == "recover":
		_recovery_asked = false
		return
	show_action_refusal(answer)


func _walk_speed() -> float:
	return SPEED * _needs.walk_factor()


## Stands the character up, wherever it was sitting or lying.
func _stand() -> void:
	if not _lying.is_empty():
		_leave_berth()
		rest_changed.emit(false)
	if _port_passers != null and not _port_passers.clinic_player_state().is_empty():
		var clinic_approach: Vector2 = _port_passers.clinic_player_stand()
		if clinic_approach.is_finite():
			position_m = clinic_approach
			avatar.position = position_m * PX
			avatar.pose = ""
	if not _dining_seat.is_empty():
		position_m = _dining_seat.approach
		if _port_passers != null:
			_port_passers.release_player_seat(str(_dining_seat.key))
		_dining_seat.clear()
		if avatar != null:
			avatar.position = position_m * PX
	elif sitting and _seat_from.is_finite() and plan != null \
			and not plan.is_free(position_m, _openness()):
		# A seat hemmed in by solid furniture: no step is possible from it.
		position_m = _seat_from
		if avatar != null:
			avatar.position = position_m * PX
	_seat_from = Vector2.INF
	sitting = false
	if avatar != null:
		avatar.seated = false
	_show_state()


## Exhausted, the character nods off where it is as soon as it is left alone. It is no night's
## sleep: a little vigour comes back, up to `doze_until`, and moving or any key ends it.
func _follow_doze(delta: float, heading: Vector2) -> void:
	var able: bool = state == "aboard" and not frozen and not dead and not knocked_out \
			and not cuffed and not _radial_open and _lying.is_empty() and holding.is_empty() \
			and order_menu.is_empty() and heading == Vector2.ZERO and has_focus_in_tree() \
			and (_port_passers == null or _port_passers.clinic_player_state().is_empty())
	if _dozing:
		if not able or float(_needs.gauges.get("vigour", 0.0)) >= float(_settings.needs.doze_until):
			_wake_from_doze()
			return
		avatar.dozing = true
		_show_own_bubble(texts.text("client.needs.dozing"))
		return
	_idle_s = _idle_s + delta if able else 0.0
	if avatar != null and _needs.tiredness == "critical" and _idle_s >= float(_settings.needs.doze_after_s):
		_dozing = true
		avatar.dozing = true
		rest_changed.emit(true)


func _wake_from_doze() -> void:
	if not _dozing:
		return
	_end_doze()
	rest_changed.emit(false)


## Ends the doze on the screen only.
func _end_doze() -> void:
	_dozing = false
	_idle_s = 0.0
	if avatar != null:
		avatar.dozing = false
	if _own_bubble != null:
		_own_bubble.left = 0.0


func _input_heading() -> Vector2:
	var heading := Vector2.ZERO
	# Physical keys: WASD positions, which are ZQSD on a French keyboard.
	if Input.is_physical_key_pressed(KEY_D) or Input.is_physical_key_pressed(KEY_RIGHT):
		heading.x += 1.0
	if Input.is_physical_key_pressed(KEY_A) or Input.is_physical_key_pressed(KEY_LEFT):
		heading.x -= 1.0
	if Input.is_physical_key_pressed(KEY_S) or Input.is_physical_key_pressed(KEY_DOWN):
		heading.y += 1.0
	if Input.is_physical_key_pressed(KEY_W) or Input.is_physical_key_pressed(KEY_UP):
		heading.y -= 1.0
	return heading.normalized()


func _openness() -> Array:
	var found := []
	for door in doors:
		found.append(door.openness)
	return found


## Whether the character passes `door` with the services `services`: a door reserved to a service
## absent from them stays a wall for the character alone, a local collision
## (specs/noyau/capacites-des-objets.md, rule 4).
static func may_pass(door, services: Array) -> bool:
	return door.service.is_empty() or services.has(door.service)


## The openness of each door as the character's own steps see it.
func _player_openness() -> Array:
	var found := []
	for door in doors:
		found.append(door.openness if may_pass(door, _services) else 0.0)
	if _port_closed_ms > 0.0 and not cuffed:
		for index in found.size():
			if _joins_the_port(plan.doors[index]):
				found[index] = 0.0
	return found


func _place_in(room: String) -> void:
	if plan == null or plan.piece_named(room).is_empty():
		return
	_trace_connection("place_in room=%s from=%s position=%s" % [room, shown_room, position_m])
	position_m = _public_port_position(room, plan.centre_of(room))
	shown_room = room
	_trace_connection("place_in done room=%s position=%s" % [shown_room, position_m])
	if avatar != null:
		avatar.position = position_m * PX
	if camera != null:
		camera.position = position_m * PX


## A room centre or a saved point may now be inside a staffed kiosk. Public arrivals and
## restored player positions stay in the same room, on free floor outside those enclosures.
func _public_port_position(room: String, preferred: Vector2) -> Vector2:
	var kiosks: Array = plan.props.filter(func(prop: Dictionary) -> bool:
		return str(prop.piece) == room and str(prop.kind) == "shopfront")
	if kiosks.is_empty():
		return preferred
	if plan.is_free(preferred, _openness()) \
			and not kiosks.any(func(prop: Dictionary) -> bool: return prop.rect.has_point(preferred)):
		return preferred
	var span: Vector2 = plan.piece_named(room).rect.size
	for step in range(1, ceili(span.length() / DeckPlan.RADIUS)):
		for point: Vector2 in _places.floor_near(room, preferred, step * DeckPlan.RADIUS):
			if not kiosks.any(func(prop: Dictionary) -> bool: return prop.rect.has_point(point)):
				return point
	return preferred


func _vessel_room() -> String:
	if plan == null:
		return ""
	var hatch := _airlock_hatch()
	if not hatch.is_empty():
		return str(hatch.get("piece", ""))
	for piece: Dictionary in plan.pieces:
		if not bool(piece.get("local_only", false)):
			return str(piece.get("piece", ""))
	return ""


# ---------------------------------------------------------------- the crew

## Each other crew member walks to a place in its room, apart from the others (3.1, 3.2). Seen
## for the first time, it stands there already (TS3); when its room changes, it walks there.
func _show_crew(crew: Array) -> void:
	var seen := {}
	var taken := {}
	var ordered := crew.duplicate()
	ordered.sort_custom(func(x, y): return int(x.get("handle", 0)) < int(y.get("handle", 0)))
	for member: Dictionary in ordered:
		var name := _crew_key(member, crew)
		if member.has("hp"):
			_npc_hp[name] = int(member.get("hp", 0))
			if int(member.get("hp", 0)) == 0:
				if not _dead_npcs.has(name):
					var fallen: Avatar = crew_avatars.get(name)
					if fallen == null:
						fallen = _add_avatar(CREW_SUITS[crew_avatars.size() % CREW_SUITS.size()])
						crew_avatars[name] = fallen
						var death_room := crew_display_room(str(member.get("room", "")))
						var death_at := _station_officer_home(death_room, []) \
							if _station_npc_handles.has(name) else Vector2.INF
						fallen.position = (death_at if death_at.is_finite() else \
							_place_for(name, death_room, "", [])) * PX
						fallen.wear_uniform(str(member.get("affiliation", wardrobe.true_affiliation)),
								str(member.get("affiliation_type", wardrobe.true_type)))
					if _station_npc_handles.has(name):
						fallen.helmet_color = Color("111820")
					_declare_npc_dead(fallen)
				_server_corpses[name] = true
				if not bool(member.get("corpse_visible", false)) and _corpse_positions.has(name):
					_expire_corpse(name)
		if _dead_npcs.has(name):
			if bool(member.get("corpse_visible", false)) and _corpse_positions.has(name) \
					and not _corpse_avatars.has(name):
				_spawn_corpse(name)
			if member.has("uniform_available") and not bool(member.get("uniform_available", false)):
				_corpse_uniforms.erase(name)
				_corpse_types.erase(name)
				if _corpse_looks.has(name):
					_corpse_looks[name]["faction"] = ""
				if _corpse_avatars.has(name):
					_corpse_avatars[name].wear_uniform("")
			seen[name] = true
			if crew_avatars.has(name):
				crew_avatars[name].visible = false
			if _crew_tags.has(name):
				_crew_tags[name].visible = false
			continue
		var source_room := str(member.get("room", ""))
		var room := crew_display_room(source_room)
		var activity := str(member.get("activity", ""))
		# A crew member whose room the plan does not draw waits where it stands, hidden, and comes
		# back when its room does: no teleport, no walker lost and rebuilt in place (3.3).
		if plan.piece_named(source_room).is_empty():
			seen[name] = true
			rooms[name] = room
			server_rooms[name] = source_room
			activities[name] = activity
			if crowd.walkers.has(name):
				crowd.walkers[name].stop()
			if crew_avatars.has(name):
				crew_avatars[name].visible = false
			if _crew_tags.has(name):
				_crew_tags[name].visible = false
			continue
		if not taken.has(room):
			taken[room] = []
		var at := _station_officer_home(room, taken[room]) \
			if _station_npc_handles.has(name) else Vector2.INF
		if not at.is_finite():
			at = _place_for(name, room, activity, taken[room])
		taken[room].append(at)
		var handle := int(member.get("handle", 0))
		var police_visible := true
		if _station_npc_handles.has(name) and _police_deployment != null:
			var post_points := _police_deployment.post_points(str(_police_status.get("escort_post", "")))
			if post_points.is_empty() and cuffed and _escort != null:
				post_points = [_escort.destination]
			if bool(_police_status.get("cuffed", false)) and not knocked_out and not post_points.is_empty():
				var guard_goal: Vector2 = post_points[(handle - 1) % mini(2, post_points.size())]
				police_visible = _police_deployment.escort(name, handle, at, guard_goal)
				at = guard_goal
			else:
				police_visible = _police_deployment.sync(name, handle, at,
					not _police_status.is_empty() and not bool(_police_status.get("closed", false)))
			homes[name] = at
		elif not crowd.walkers.has(name) or not homes.get(name, at + Vector2.ONE).is_equal_approx(at):
			crowd.send(name, handle, at, at)
			homes[name] = at
			var near: Array = [] if activity in _settings.stroll.still \
					else _places.floor_near(room, at, float(_settings.stroll.wander))
			strolls[name] = Stroll.new(handle, at, _spots(room, activity, at), near, _settings.stroll,
					func(point: Vector2) -> Vector2: return _places.face(room, point), activity, room)
		else:
			crowd.walkers[name].handle = handle
		rooms[name] = room
		server_rooms[name] = source_room
		activities[name] = activity
		var shown: Avatar = crew_avatars.get(name)
		if shown == null:
			shown = _add_avatar(CREW_SUITS[crew_avatars.size() % CREW_SUITS.size()])
			crew_avatars[name] = shown
			var tag := Label.new()
			tag.text = texts.text("client.port.police_tag", {"name": str(member.get("name", name))}) \
				if _station_npc_handles.has(name) else str(member.get("name", name))
			tag.size = Vector2(160, 22)
			tag.z_index = 6
			tag.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
			tag.add_theme_font_size_override("font_size", 16)
			tag.add_theme_color_override("font_outline_color", Color("05080c"))
			tag.add_theme_constant_override("outline_size", 6)
			_world.add_child(tag)
			_crew_tags[name] = tag
		else:
			shown.visible = true
		shown.wear_uniform(str(member.get("affiliation", wardrobe.true_affiliation)),
				str(member.get("affiliation_type", wardrobe.true_type)))
		if _station_npc_handles.has(name):
			shown.helmet_color = Color("111820")
			shown.pistol_drawn = not _police_status.is_empty() \
				and not bool(_police_status.get("closed", false)) and not bool(_police_status.get("cuffed", false))
			shown.visible = docked and police_visible
		if _crew_tags.has(name):
			_crew_tags[name].visible = shown.visible
		seen[name] = true
	for name: String in crew_avatars.keys():
		if not seen.has(name):
			crew_avatars[name].queue_free()
			crew_avatars.erase(name)
			if _crew_tags.has(name):
				_crew_tags[name].queue_free()
				_crew_tags.erase(name)
			crowd.forget(name)
			if _police_deployment != null:
				_police_deployment.forget(name)
			homes.erase(name)
			strolls.erase(name)
			if activity_bubbles.has(name):
				activity_bubbles[name].queue_free()
				activity_bubbles.erase(name)
			_activity_bubble_pose.erase(name)
			rooms.erase(name)
			server_rooms.erase(name)
			activities.erase(name)
			_place_of.erase(name)
	_move_crew(0.0)


## The handle distinguishes homonyms while preserving existing labels for unique names.
func _crew_key(member: Dictionary, crew: Array) -> String:
	var name := str(member.get("name", ""))
	var duplicate := 0
	for other: Dictionary in crew:
		if str(other.get("name", "")) == name:
			duplicate += 1
	return "%s [%d]" % [name, int(member.get("handle", 0))] if duplicate > 1 else name


## Each crew member's avatar, name and bubble where it walks.
func _move_crew(delta: float) -> void:
	for name: String in crew_avatars:
		var walker = crowd.walkers.get(name)
		if walker == null:
			continue
		var at: Vector2 = walker.position_m * PX
		crew_avatars[name].position = at
		var stroll = strolls.get(name)
		if stroll != null:
			var fight_target := _combat_target_for_name(name)
			if fight_target.is_empty() or not _contact_fighting(int(fight_target.kind),
					int(fight_target.target), 0):
				crew_avatars[name].pose = stroll.shown_pose()
				crew_avatars[name].facing = stroll.shown_facing()
		if _station_npc_handles.has(name) and crew_avatars[name].pistol_drawn:
			var source := _police_target_point()
			if source.is_finite():
				crew_avatars[name].pose = ""
				crew_avatars[name].facing = (source - walker.position_m).normalized()
		var in_fight := not _combat_target_for_name(name).is_empty() and _contact_fighting(
				int(_combat_target_for_name(name).kind), int(_combat_target_for_name(name).target), 0)
		crew_avatars[name].seated = (str(activities.get(name, "")) \
				in _settings.places.get("seated", []) or \
				crew_avatars[name].pose in _settings.stroll.get("seated_poses", [])) \
				and not walker.walking() and not crew_avatars[name].knocked_out and not in_fight
		crew_avatars[name].advance(delta, walker.heading)
		_crew_tags[name].position = at + Vector2(-80, -58)
		if bubbles.has(name):
			bubbles[name].position = at - Vector2(0, float(_settings.bubble.lift))
			bubbles[name].visible = _bubble_in_reach(name, walker.position_m)
		_update_activity_bubble(name, at, walker)
	var hand := _viewport.get_canvas_transform().affine_inverse() * get_local_mouse_position() / PX
	_show_names(position_m, hand)


## Names only the person nearest `here` and the one under the mouse, at `pointed` on the deck.
func _show_names(here: Vector2, pointed: Vector2) -> void:
	var named := [_person_near(here, NAME_REACH_M), _person_near(pointed, NAME_POINTED_M)]
	for name: String in _crew_tags:
		_crew_tags[name].visible = name in named


## The visible member of the crew or police officer nearest `at`, within `reach` metres.
func _person_near(at: Vector2, reach: float) -> String:
	var nearest := ""
	for name: String in _crew_tags:
		if not crowd.walkers.has(name) or not crew_avatars[name].visible:
			continue
		var distance: float = at.distance_to(crowd.walkers[name].position_m)
		if distance <= reach:
			reach = distance
			nearest = name
	return nearest


func _bubble_in_reach(name: String, at: Vector2) -> bool:
	if _station_npc_handles.has(name):
		return crew_avatars.has(name) and crew_avatars[name].visible \
			and str(plan.piece_at(at).get("piece", "")) == shown_room
	return str(server_rooms.get(name, "")) == server_room \
			and at.distance_to(position_m) <= float(_settings.bubble.reach)


func _update_activity_bubble(name: String, at: Vector2, walker) -> void:
	var pose := str(crew_avatars[name].pose)
	var indicator := str(_settings.stroll.get("indicators", {}).get(pose, ""))
	var local: Bubble = activity_bubbles.get(name) as Bubble
	if indicator.is_empty() or walker.walking() or not _bubble_in_reach(name, walker.position_m):
		if local != null:
			local.visible = false
		return
	if _activity_bubble_pose.get(name, "") != pose:
		if local == null:
			local = Bubble.new(_settings.bubble)
			_world.add_child(local)
			activity_bubbles[name] = local
		local.text = texts.text("activity." + indicator)
		local.left = INF
		_activity_bubble_pose[name] = pose
	if local != null:
		local.position = at - Vector2(0, float(_settings.bubble.lift))
		local.visible = true


## The positions, by name, of the crew members standing still in the room of `name`.
func _standing_near(name: String) -> Dictionary:
	var found := {}
	for other: String in rooms:
		var walker = crowd.walkers.get(other)
		var shown: Avatar = crew_avatars.get(other)
		if other != name and rooms[other] == rooms[name] and walker != null and not walker.walking() \
				and shown != null and shown.visible:
			found[other] = walker.position_m
	return found


## A crew member arrived by its partner to talk: the partner turns to it and talks back (3.11).
func _start_talks() -> void:
	var reach := float(_settings.stroll.talk_distance) + float(_settings.walk.gap)
	for name: String in strolls:
		var stroll = strolls[name]
		var partner: String = stroll.partner
		if partner.is_empty() or not strolls.has(partner) or crowd.walkers[name].walking():
			continue
		var talker: Vector2 = crowd.walkers[name].position_m
		var listener: Vector2 = crowd.walkers[partner].position_m
		if not crowd.walkers[partner].walking() and talker.distance_to(listener) <= reach:
			strolls[partner].listen(talker, listener, stroll.time_left())


## What is said in the character's room (specs/noyau/paroles-de-l-equipage.md, 3.5): each
## utterance in a bubble over its speaker, translated from its key and variant; no sentence is
## made up here.
func _show_speech(speech: Array, crew: Array) -> void:
	var names := {}
	for member: Dictionary in crew:
		names[int(member.get("handle", 0))] = _crew_key(member, crew)
	for line: Dictionary in speech:
		var name: String = names.get(int(line.get("from", 0)), "")
		if name.is_empty() or not _crew_tags.has(name):
			continue
		var params: Dictionary = line.get("params", {}).duplicate()
		if params.has("room"):
			params.room = room_name(str(params.room))
		if params.has("kind"):
			params.kind = texts.text("speech.kind." + str(params.kind))
		var id := "speech.%s.%d" % [str(line.get("key", "")), int(line.get("variant", 1))]
		var bubble = bubbles.get(name)
		if bubble == null:
			bubble = Bubble.new(_settings.bubble)
			_world.add_child(bubble)
			bubbles[name] = bubble
		bubble.text = texts.text(id, params)
		bubble.left = Bubble.seconds_for(bubble.text, _settings.bubble)
		bubble.visible = _bubble_in_reach(name, crowd.walkers[name].position_m)
	_move_crew(0.0)


## Bubbles fade out once their time is spent.
func _age_bubbles(delta: float) -> void:
	_police_verdict_left = maxf(0.0, _police_verdict_left - delta)
	for name: String in bubbles.keys():
		bubbles[name].left -= delta
		if bubbles[name].left <= 0.0:
			bubbles[name].queue_free()
			bubbles.erase(name)


## The place of a crew member doing `activity` in `room` (3.3): the first place of its activity
## not `taken`, otherwise a free point of the floor near the centre of the room.
## The place of the crew member `name` in `room` for `activity`, apart from `taken`: the place it
## already had if the plan still gives it, otherwise the first free place along the furniture, or
## the nearest free floor. Never in the embrasure of a door, where it would block the passage.
func _place_for(name: String, room: String, activity: String, taken: Array) -> Vector2:
	var candidates := _places.placements(room, activity)
	var centre := plan.centre_of(room)
	var kept: Dictionary = _place_of.get(name, {})
	var remembered := Vector2.INF
	if str(kept.get("room", "")) == room and str(kept.get("activity", "")) == activity:
		var point: Vector2 = kept.get("point", Vector2.INF)
		for at: Vector2 in candidates:
			if at.distance_to(point) < 0.01:
				remembered = at
				break
		if remembered.is_finite() and _room_for_place(remembered, taken):
			return remembered
	for at: Vector2 in candidates:
		if _room_for_place(at, taken):
			_place_of[name] = {"room": room, "activity": activity, "point": at}
			return at
	_place_of[name] = {"room": room, "activity": activity, "point": centre}
	return centre


## Where the officers lead the character: their post, or its own vessel when they expel it.
func _escort_destination() -> Vector2:
	if _police_status.get("escort_post") != null:
		var points := _police_deployment.post_points(str(_police_status.escort_post))
		return Vector2.INF if points.is_empty() else points.back()
	var way := _vessel_doorway()
	if way.is_empty():
		return Vector2.INF
	# The gangway belongs to no module of the port: the walk ends at the dock before it.
	for door: Dictionary in plan.doors:
		if door != way and "port_gangway" in door.between and "port_gangway" in way.between:
			return _beside_doorway(door, true)
	return _beside_doorway(way, true)


## The door between the vessel and its dock, none while the vessel is not docked.
func _vessel_doorway() -> Dictionary:
	for door: Dictionary in plan.doors:
		if _joins_the_port(door):
			return door
	return {}


func _joins_the_port(door: Dictionary) -> bool:
	return bool(plan.piece_named(str(door.between[0])).get("local_only", false)) \
			!= bool(plan.piece_named(str(door.between[1])).get("local_only", false))


## A step away from the door of the vessel, on the side of the port or of the vessel.
func _beside_doorway(door: Dictionary, port_side: bool) -> Vector2:
	for room: String in door.between:
		var piece := plan.piece_named(room)
		if room == "port_gangway" or bool(piece.get("local_only", false)) != port_side:
			continue
		var inward: Vector2 = (piece.rect.get_center() - door.centre).normalized()
		for distance: float in [0.8, 1.1, 1.4]:
			for point: Vector2 in _places.floor_near(room, door.centre + inward * distance, 0.3):
				return point
		return piece.rect.get_center()
	return Vector2.INF


func _bring_guards(at: Vector2) -> void:
	var goal := _escort_destination()
	for name: String in _station_npc_handles:
		if not _dead_npcs.has(name) and _police_deployment.visible(name):
			_police_deployment.forget(name)
			_police_deployment.escort(name, int(_station_npc_handles[name]), at, goal)


## Whoever the port no longer admits stands on the vessel side of its door.
func _stay_out_of_the_port() -> void:
	if _port_closed_ms <= 0.0 or cuffed or plan == null:
		return
	if outside or bool(plan.piece_named(shown_room).get("local_only", false)):
		outside = false
		_place_in(_vessel_room())
		var way := _vessel_doorway()
		if not way.is_empty():
			position_m = _beside_doorway(way, false)
			shown_room = str(plan.piece_at(position_m).get("piece", shown_room))


## Contact uses the existing interaction reach; the server checks the assigned officer and target.
func _sync_police_escort() -> void:
	if not cuffed:
		_escort = null
		_bail_pending = false
		return
	if _escort != null or _police_deployment == null or _port_passers == null:
		return
	var goal := _escort_destination()
	var target: Dictionary = _police_status.get("target_pose", {})
	if not goal.is_finite() or target.is_empty():
		return
	var start := _port_passers.point_from_local(str(target.room), int(target.x_mm), int(target.y_mm))
	if not start.is_finite():
		return
	position_m = start
	shown_room = str(target.room)
	_escort = PoliceEscort.new(plan, _composite_grid, _port_passers, _settings.walk, start, goal,
			_portals)
	_escort.lifted.connect(_bring_guards)
	_escort.progressed.connect(func(module: int, x: int, y: int, arrived: bool) -> void:
		police_escort_progressed.emit(module, x, y, arrived))


func police_custody_result(kind: String, answer: Dictionary) -> void:
	if kind == "station_police_bail":
		_bail_pending = false
	elif answer.get("outcome") != "accepted" and _escort != null:
		# An invalid progression must resume from the last position accepted by the server.
		_escort = null
		_sync_police_escort()


func _check_police_contact(delta: float) -> void:
	_cuff_retry_left = maxf(0, _cuff_retry_left - delta)
	if cuffed or dead or _cuff_pending or _cuff_retry_left > 0 \
			or not bool(_police_status.get("addressed_to_me", false)) \
			or not bool(_police_status.get("arrest", false)) \
			or bool(_police_status.get("closed", false)):
		return
	for name: String in _station_npc_handles:
		var walker = crowd.walkers.get(name)
		var handle := int(_station_npc_handles[name])
		var officer: Avatar = crew_avatars.get(name)
		if walker != null and not _dead_npcs.has(name) and officer != null and officer.visible \
				and not officer.knocked_out and not _contact_ko(2, handle, 0) \
				and str(plan.piece_at(walker.position_m).get("piece", "")) == shown_room \
				and walker.position_m.distance_to(position_m) <= (CONSOLE_REACH if knocked_out else PUNCH_RANGE) \
				and plan.clear_melee(walker.position_m, position_m, _openness()):
			officer.pistol_drawn = false
			officer.facing = (position_m - walker.position_m).normalized()
			if not knocked_out:
				_counter_if_near(officer, _combat_target_for_name(name), delta)
				return
			_sync_port_presence(true)
			_cuff_pending = true
			police_contact_reached.emit(handle)
			return


func police_contact_result(answer: Dictionary) -> void:
	if answer.get("outcome", "") != "accepted":
		_cuff_pending = false
		_cuff_retry_left = 1.0


func _police_target_point() -> Vector2:
	if bool(_police_status.get("addressed_to_me", false)):
		return position_m
	var target: Dictionary = _police_status.get("target_pose", _aboard_source.get("port_shot", {}))
	if target.is_empty() or _port_passers == null:
		return Vector2.INF
	return _port_passers.point_from_local(str(target.room), int(target.x_mm), int(target.y_mm))


func _follow_police_target(delta: float) -> void:
	_police_follow_left = maxf(0, _police_follow_left - delta)
	if _police_follow_left > 0 or _police_deployment == null or _police_status.is_empty() \
			or bool(_police_status.get("closed", false)) or bool(_police_status.get("cuffed", false)):
		return
	_police_follow_left = 0.5
	var target := _police_target_point()
	if not target.is_finite():
		return
	var room := str(plan.piece_at(target).get("piece", ""))
	var taken: Array = []
	for name: String in _station_npc_handles:
		if _dead_npcs.has(name):
			continue
		var point := _station_officer_home(room, taken)
		if point.is_finite():
			taken.append(point)
			if not homes.has(name) or (homes[name] as Vector2).distance_to(point) > 0.25:
				_police_deployment.sync(name, int(_station_npc_handles[name]), point, true)
				homes[name] = point
				rooms[name] = room


## A new notice is told once; the counters it closes stay named in the band.
func _receive_wanted(list: Array) -> void:
	var known := wanted.map(func(entry: Dictionary) -> String: return str(entry.authority))
	wanted = list
	if not _wanted_read:
		_wanted_read = true
		return
	for entry: Dictionary in wanted:
		if not known.has(str(entry.authority)):
			_police_verdict = texts.text("client.police.wanted", _wanted_values(entry))
			if entry.get("navy", false):
				_police_verdict += " " + texts.text("client.police.wanted_navy")
			_police_verdict_left = 20.0


func _wanted_values(entry: Dictionary) -> Dictionary:
	return {"authority": str(entry.authority),
		"amount": Amounts.credit(int(entry.bail), int(entry.decimals))}


## The reinforcements are announced before they reach the target.
func _announce_wave() -> void:
	var wave := int(_police_status.get("wave", 0))
	if wave <= int(_police_seen.get("wave", 0)):
		return
	_police_seen["wave"] = wave
	_police_seen["warnings"] = 0
	if bool(_police_status.get("addressed_to_me", false)):
		_police_verdict = texts.text("client.police.reinforcements" if wave == 1 \
				else "client.police.intervention")
		_police_verdict_left = 10.0


func _show_police_events(now: int) -> void:
	if _police_status.is_empty():
		return
	var alert := int(_police_status.get("alert_tick", 0))
	var closed := bool(_police_status.get("closed", false))
	# An incident closed before this view opened is an old story.
	if closed and (int(_police_seen.get("alert", -1)) != alert or _police_seen.has("closed")):
		return
	var leader := ""
	var number := 2147483647
	for name: String in _station_npc_handles:
		if not _dead_npcs.has(name) and crew_avatars.has(name) and crew_avatars[name].visible \
				and int(_station_npc_handles[name]) < number:
			leader = name
			number = int(_station_npc_handles[name])
	if closed:
		_police_seen["closed"] = true
		if _police_status.get("fine") != null and bool(_police_status.get("addressed_to_me", false)):
			_announce_verdict(leader, "client.police.expelled" if _port_closed_ms > 0.0 \
					else "client.police.reminder" if int(_police_status.fine) == 0 \
					else "client.police.fined")
		return
	if int(_police_seen.get("alert", -1)) != alert:
		_police_seen = {"alert": alert, "warnings": 0, "shots": 0, "unarmed": false, "cuffed": false}
	_announce_wave()
	if leader.is_empty():
		return
	if bool(_police_status.get("wanted", false)) and not _police_seen.has("wanted"):
		_police_seen["wanted"] = true
		_police_say(leader, "client.police.wanted_arrest")
	var warnings := int(_police_status.get("warnings", 0))
	var unarmed := not bool(_police_status.get("target_pose", {}).get("armed", true))
	if warnings > int(_police_seen.warnings) and warnings in [1, 2, 3]:
		# Reinforcements warn only once.
		_police_say(leader, "client.police.warning_%d" % (3 if int(_police_seen.get("wave", 0)) > 0 \
				else warnings))
		_police_seen.warnings = warnings
	if unarmed and not bool(_police_seen.unarmed):
		_police_say(leader, "client.police.arrest_order" \
				if bool(_police_status.get("arrest", false)) else "client.police.weapon_away")
	_police_seen.unarmed = unarmed
	if bool(_police_status.get("cuffed", false)) and not bool(_police_seen.cuffed):
		if _police_status.get("escort_post") != null:
			_police_say(leader, "client.police.cuffed")
		_police_seen.cuffed = true
	# Handcuffs without a post: a fine, then the way back to the vessel.
	if bool(_police_status.get("cuffed", false)) and _police_status.get("escort_post") == null \
			and not _police_seen.has("expulsion"):
		_police_seen["expulsion"] = true
		_announce_verdict(leader, "client.police.expulsion")
	if bool(_police_status.get("detained", false)) and not bool(_police_seen.get("detained", false)):
		_police_say(leader, "client.police.detained")
		_police_seen["detained"] = true
	var shots := int(_police_status.get("shots", 1 if bool(_police_status.get("fired", false)) else 0))
	if shots > int(_police_seen.shots):
		var recent := _police_status.get("shot_tick") != null and now - int(_police_status.shot_tick) <= 1
		if recent and _police_projectiles != null:
			var shooter := leader
			for name: String in _station_npc_handles:
				if int(_station_npc_handles[name]) == int(_police_status.get("firing_officer", number)):
					shooter = name
			var target := _police_target_point()
			var actor: Avatar = crew_avatars[shooter]
			actor.facing = (target - actor.position / PX).normalized()
			actor.rotation = actor.facing.angle() + PI * 0.5
			var muzzle := _world.to_local(actor.to_global(Avatar.PISTOL_MUZZLE)) / PX
			_police_projectiles.play_shot(muzzle, target, shots)
		_police_seen.shots = shots
	_move_crew(0.0)


## An officer says what was decided; the text stays readable in the band as well.
func _announce_verdict(leader: String, key: String) -> void:
	var decimals := int(_police_status.get("bail_decimals", 0))
	var parts := PackedStringArray([texts.text(key, {
		"amount": Amounts.credit(int(_police_status.get("fine", 0)), decimals),
		"left": _hours(maxf(0.0, _port_closed_ms))})])
	if int(_police_status.get("owed", 0)) > 0 and key != "client.police.expelled":
		parts.append(texts.text("client.police.owed", {
			"amount": Amounts.credit(int(_police_status.owed), decimals)}))
	_police_verdict = " ".join(parts)
	_police_verdict_left = 20.0
	if not leader.is_empty():
		_police_say(leader, key, _police_verdict)


func _police_say(name: String, key: String, said := "") -> void:
	var bubble: Bubble = bubbles.get(name)
	if bubble == null:
		bubble = Bubble.new(_settings.bubble)
		bubble.z_index = 14
		_world.add_child(bubble)
		bubbles[name] = bubble
	bubble.text = texts.text(key) if said.is_empty() else said
	bubble.left = Bubble.seconds_for(bubble.text, _settings.bubble)
	bubble.visible = true


static func _is_police_counter(prop: Dictionary) -> bool:
	return str(prop.get("service_id", "")) in ["police", "police_poste"] \
			and str(prop.get("kind", "")) in ["service_counter", "desk"]


func _has_police_counter() -> bool:
	return _station_plan != null and _station_plan.props.any(_is_police_counter)


## The counter serves whoever the police is not dealing with.
func _police_receives() -> bool:
	return docked and not cuffed and (_police_status.is_empty() \
			or bool(_police_status.get("closed", false)))


## The hunting contracts the State of this port offers at its police counters.
func _hunts_offered() -> Array:
	return quests.filter(func(quest: Dictionary) -> bool:
		return quest.get("stage") == "offered" and _quest_met_here(quest) \
				and QuestTexts.is_hunt(quest))


func _hunt_lines() -> PackedStringArray:
	var hunts := _hunts_offered()
	if hunts.is_empty():
		return PackedStringArray([texts.text("client.police.no_hunt"),
				texts.text("client.aboard.order_cancel")])
	var listed := PackedStringArray([texts.text("client.police.hunts",
			{"state": str(hunts[0].get("asking_state", ""))})])
	for hunt: Dictionary in hunts:
		listed.append("%d : %s" % [listed.size(),
				texts.text("client.police.hunt", QuestTexts.params(texts, hunt))])
	listed.append(texts.text("client.police.hunt_terms"))
	listed.append(texts.text("client.aboard.order_cancel"))
	return listed


## Spawn behind the local counter; only the connected floor is considered for deployment.
func _police_posts() -> Array:
	var posts: Array = []
	if _station_plan == null:
		return posts
	for prop: Dictionary in _station_plan.props:
		if not _is_police_counter(prop):
			continue
		var room := str(prop.piece)
		var front := Vector2.DOWN.rotated(float(prop.get("turns", 0)) * PI * 0.5)
		var preferred: Vector2 = prop.rect.get_center() - front * 0.85
		var points: Array = []
		for distance in [0.2, 0.6, 1.0]:
			for at: Vector2 in _places.floor_near(room, preferred, distance):
				var free := true
				for other: Vector2 in points:
					free = free and at.distance_to(other) >= float(_settings.walk.gap)
				if free:
					points.append(at)
				if points.size() == 3:
					break
			if points.size() == 3:
				break
		if not points.is_empty():
			posts.append({"room": room, "points": points})
	return posts


## The desk comes from the room scene; rotating the module also rotates its public side.
func _station_officer_home(room: String, taken: Array) -> Vector2:
	if _station_plan == null:
		return Vector2.INF
	var source := _police_target_point()
	if not _police_status.is_empty() and not bool(_police_status.get("closed", false)) \
			and source.is_finite() and str(plan.piece_at(source).get("piece", "")) == room:
		var away := (plan.centre_of(room) - source).normalized()
		if away == Vector2.ZERO:
			away = Vector2.DOWN
		var approaching := not cuffed or knocked_out
		var distances := [0.65, 0.8, 0.9]
		for distance: float in distances:
			for point: Vector2 in _places.floor_near(room, source + away * distance, 0.15):
				if _room_for_place(point, taken) and (not approaching \
						or (source.distance_to(point) <= CONSOLE_REACH \
							and _composite_grid.is_clear(source, point))):
					return point
		# A wall may hide every point toward the room centre. Stand on another side
		# with a clear contact instead of stopping across that wall or returning to the desk.
		for distance: float in distances:
			for point: Vector2 in _places.floor_near(room, source, distance):
				if _room_for_place(point, taken) and _composite_grid.is_clear(source, point):
					return point
	var public_room := "port_%d_room" % PortPlan.public_hall(_port_layout)
	var service := "police" if room == public_room else "police_poste"
	for prop: Dictionary in _station_plan.props:
		if str(prop.get("piece", "")) != room or str(prop.get("service_id", "")) != service:
			continue
		if str(prop.get("kind", "")) in ["shopfront", "shop_wall"]:
			continue
		var direction := Vector2.DOWN.rotated(float(prop.get("turns", 0)) * PI * 0.5)
		var preferred: Vector2 = prop.rect.get_center() + direction * 1.15
		for distance in [0.2, 0.55, 0.9]:
			for point: Vector2 in _places.floor_near(room, preferred, distance):
				if _room_for_place(point, taken):
					return point
	return Vector2.INF


## Whether a crew member may take its place at `at`: apart from `taken`, and out of the embrasure
## of a door, where standing would block the passage.
func _room_for_place(at: Vector2, taken: Array) -> bool:
	var spacing := float(_settings.places.spacing)
	for other: Vector2 in taken:
		if at.distance_to(other) < spacing:
			return false
	var door_gap := float(_settings.walk.gap)
	for door: Dictionary in plan.doors:
		if at.distance_to(door.centre) < door_gap:
			return false
	return true


## Where a crew member at `home` may walk for a while (3.10): the other places of its activity in
## the room, otherwise free floor within reach; nowhere when its activity keeps it still.
func _spots(room: String, activity: String, home: Vector2) -> Array:
	var stroll: Dictionary = _settings.stroll
	if activity in stroll.still:
		return []
	var spots := []
	for at: Vector2 in _places.all_of(room, activity):
		if at.distance_to(home) >= float(_settings.places.spacing):
			spots.append(at)
	if spots.is_empty():
		spots = _places.floor_near(room, home, float(stroll.wander))
	return spots


func _add_avatar(suit: Color) -> Avatar:
	var found := Avatar.new()
	# People cross above both interior doors (4) and the wall layer carrying exterior hatches (8).
	found.z_index = 9
	found.light_mask = 2
	found.self_modulate = Color(0.84, 0.84, 0.86)
	found.rotation = -PI * 0.5
	found.suit = suit
	found.accent = suit.lightened(0.25)
	found.lamp = Color("ffb347")
	_world.add_child(found)
	return found


func _add_station_clerk() -> void:
	if _station_plan == null:
		return
	for prop: Dictionary in _station_plan.props:
		if prop.get("interaction_id", "") != "delivery_clerk":
			continue
		station_clerk = _add_avatar(Color("395b72"))
		station_clerk.wear_uniform("station")
		station_clerk.name = "DeliveryClerk"
		station_clerk.greyscale = true
		station_clerk.z_index = 9
		var public_side := Vector2.DOWN.rotated(float(prop.get("turns", 0)) * PI * 0.5)
		station_clerk.position = (prop.rect.get_center() - public_side * 0.75) * PX
		station_clerk.facing = public_side
		station_clerk.pose = "tablet"
		station_clerk.visible = not _dead_npcs.has("delivery_clerk")
		return


## Where a seller stands: against the long side of its counter turned away from the room's centre.
func _behind_counter(counter: Rect2, room_centre: Vector2) -> Vector2:
	var centre := counter.get_center()
	var across := Vector2.RIGHT if counter.size.y > counter.size.x else Vector2.DOWN
	var side := -1.0 if (room_centre - centre).dot(across) > 0.0 else 1.0
	return centre + across * side * (counter.size.dot(across) * 0.5 + 0.35)


## Adds a visible, non-interactive attendant to each fixed shop without an existing clerk.
func _add_shop_attendants() -> void:
	if _station_plan == null:
		return
	var counters := {}
	for prop: Dictionary in _station_plan.props:
		if str(prop.get("kind", "")) != "service_counter":
			continue
		var service := str(prop.get("service_id", ""))
		if service.is_empty():
			continue
		var key := "%s:%s" % [str(prop.get("piece", "")), service]
		if not counters.has(key):
			counters[key] = prop
	var seen := {}
	for shop: Dictionary in _station_plan.props:
		if str(shop.get("kind", "")) != "shopfront":
			continue
		var service := str(shop.get("service_id", ""))
		var name := "%s:%s" % [str(shop.get("piece", "")), service]
		if service.is_empty() or not counters.has(name):
			continue
		var counter: Dictionary = counters[name]
		var interaction := str(counter.get("interaction_id", ""))
		if not interaction.is_empty() and interaction != "delivery_clerk":
			continue
		var front := Vector2.DOWN.rotated(float(counter.get("turns", 0)) * PI * 0.5)
		var position_px: Vector2 = (counter.rect.get_center() - front * 0.75) * PX
		if interaction == "delivery_clerk" and station_clerk != null \
				and station_clerk.position.distance_squared_to(position_px) < 0.01:
			continue
		seen[name] = true
		var actor: Avatar = _shop_attendants.get(name)
		if actor == null:
			actor = _add_avatar(Color("395b72"))
			actor.name = "ShopAttendant_" + service
			actor.greyscale = true
			actor.pose = "tablet"
			_shop_attendants[name] = actor
		actor.position = position_px
		actor.facing = front
		actor.visible = docked
	for counter: Dictionary in _station_plan.props:
		if _vessels_sold_in(_shop_of(counter)).is_empty():
			continue
		var name := "%s:vessels" % str(counter.piece)
		seen[name] = true
		var actor: Avatar = _shop_attendants.get(name)
		if actor == null:
			actor = _add_avatar(Color("395b72"))
			actor.name = "ShopAttendant_vessels"
			actor.greyscale = true
			actor.pose = "tablet"
			_shop_attendants[name] = actor
		var room_centre: Vector2 = _station_plan.centre_of(str(counter.piece))
		var behind := _behind_counter(counter.rect, room_centre)
		actor.position = behind * PX
		actor.facing = (counter.rect.get_center() - behind).normalized()
		actor.visible = docked
	for name: String in _shop_attendants.keys():
		if not seen.has(name):
			_shop_attendants[name].queue_free()
			_shop_attendants.erase(name)


func clerk_available() -> bool:
	return station_clerk != null and station_clerk.visible \
			and not _dead_npcs.has("delivery_clerk") \
			and not _contact_ko(4, _clerk_counter, 0)


func _refresh_trade_furniture() -> void:
	if _station_plan == null or _port_layout.is_empty():
		return
	var source := _port_layout.duplicate(false)
	source["trade_counters"] = _trade_counters
	var reception := PortPlan.reception(source, _station_map_transform)
	var room_props := DeckPlan.new(reception, _settings)
	var changed_rooms: Array[String] = []
	for piece: Dictionary in room_props.pieces:
		var room := str(piece.piece)
		changed_rooms.append(room)
		var props: Array = room_props.props.filter(func(prop: Dictionary) -> bool: return prop.piece == room)
		plan.replace_furniture(room, props)
		_station_plan.replace_furniture(room, props)
		_composite_grid.refresh_obstacles(piece.rect)
	_station_drawing.refresh_furniture()
	for walker in crowd.walkers.values():
		walker.replan(_settings.walk)
	if _escort != null:
		_escort.walker.replan(_settings.walk)
	_port_passers.refresh_navigation()
	if station_clerk != null:
		station_clerk.queue_free()
		station_clerk = null
	_add_station_clerk()
	if station_clerk != null:
		station_clerk.visible = docked and not _dead_npcs.has("delivery_clerk")
	_add_trade_clerks()
	_add_shop_attendants()
	if shown_room in changed_rooms and not outside:
		position_m = _public_port_position(shown_room, position_m)
		avatar.position = position_m * PX
	# A new counter may occupy the character's former standing point; stay in this room.
	if shown_room in changed_rooms and not outside and _lying.is_empty() and not plan.is_free(position_m, _openness()):
		for step in range(1, ceili((plan.piece_named(shown_room).rect as Rect2).size.length() / DeckPlan.RADIUS)):
			var free := _places.floor_near(shown_room, position_m, step * DeckPlan.RADIUS)
			if not free.is_empty():
				position_m = free[0]
				avatar.position = position_m * PX
				break


func _trade_layout_key() -> Array:
	var key: Array = []
	for entry: Dictionary in _trade_counters:
		key.append([entry.issuer, entry.faction, entry.kind, entry.counter])
	return key


func faction_clerk_available(issuer: int) -> bool:
	for name: String in _trade_subjects:
		if int(_trade_subjects[name].issuer) == issuer:
			var actor: Avatar = _trade_clerks[name]
			return actor.visible and not actor.dead and not actor.knocked_out
	return false


func _add_trade_clerks() -> void:
	if _station_plan == null:
		return
	var seen := {}
	for prop: Dictionary in _station_plan.props:
		if not str(prop.get("interaction_id", "")).begins_with("trade_clerk_"):
			continue
		var issuer := int(prop.get("subject", "0"))
		for entry: Dictionary in _trade_counters:
			if int(entry.issuer) != issuer:
				continue
			var name := "trade_%d_%d" % [int(entry.counter), issuer]
			seen[name] = true
			var actor: Avatar = _trade_clerks.get(name)
			if actor == null:
				actor = _add_avatar(Color("395b72"))
			actor.wear_uniform(str(entry.faction), str(entry.kind))
			var front := Vector2.DOWN.rotated(float(prop.get("turns", 0)) * PI * 0.5)
			actor.position = (prop.rect.get_center() - front * 0.75) * PX
			actor.facing = front
			actor.pose = "tablet"
			actor.greyscale = true
			_trade_clerks[name] = actor
			_trade_subjects[name] = entry
	for name: String in _trade_clerks.keys():
		if not seen.has(name):
			_trade_clerks[name].queue_free()
			_trade_clerks.erase(name)
			_trade_subjects.erase(name)
	_sync_trade_clerks()


func _sync_trade_clerks() -> void:
	for entry: Dictionary in _trade_counters:
		var name := "trade_%d_%d" % [int(entry.counter), int(entry.issuer)]
		if not _trade_clerks.has(name):
			continue
		_trade_subjects[name] = entry
		_npc_hp[name] = int(entry.get("hp", 3))
		var actor: Avatar = _trade_clerks[name]
		if int(entry.get("hp", 3)) == 0:
			_declare_npc_dead(actor)
			_server_corpses[name] = true
			if not bool(entry.get("corpse_visible", false)):
				_expire_corpse(name)
		else:
			actor.visible = docked


func port_information_data() -> Dictionary:
	return {"layout": _port_layout.duplicate(true),
		"vessels": _aboard_source.get("docked_vessels", []).duplicate(true),
		"room": shown_room, "dock": _port_dock,
		"player_position": _station_map_transform.affine_inverse() * position_m \
			if shown_room.begins_with("port_") and shown_room != "port_gangway" else Vector2.INF}


## Mounts one practice plate on a clear wall of the largest cargo room of this vessel.
func _add_training_target() -> void:
	if _vessel_plan == null:
		return
	var target_kind := str(_settings.get("training", {}).get("room_kind", ""))
	if target_kind.is_empty():
		return
	var selected: Dictionary = {}
	var largest := 0.0
	for piece: Dictionary in _vessel_plan.pieces:
		if str(piece.get("kind", "")) != target_kind:
			continue
		var rect: Rect2 = piece.rect
		var area := rect.size.x * rect.size.y
		if area > largest:
			largest = area
			selected = piece
	if selected.is_empty():
		return
	var room := str(selected.piece)
	var rect: Rect2 = selected.rect
	var centre := rect.get_center()
	var options := [
		[Vector2(rect.end.x - 0.3, centre.y), Vector2.RIGHT],
		[Vector2(centre.x, rect.position.y + 0.3), Vector2.UP],
		[Vector2(centre.x, rect.end.y - 0.3), Vector2.DOWN],
		[Vector2(rect.position.x + 0.3, centre.y), Vector2.LEFT],
	]
	for option: Array in options:
		var at: Vector2 = option[0]
		var normal: Vector2 = option[1]
		if not plan.is_free(at - normal * 0.8, _openness()):
			continue
		var near_door := false
		for door: Dictionary in plan.doors:
			if door.centre.distance_to(at) < 1.2:
				near_door = true
				break
		if near_door:
			continue
		_training_target = TrainingTarget.new()
		_training_target.hits = _training_target_hits
		_training_target.position = at * PX
		_training_target.z_index = 5
		var material := CanvasItemMaterial.new()
		material.light_mode = CanvasItemMaterial.LIGHT_MODE_UNSHADED
		_training_target.material = material
		_world.add_child(_training_target)
		_training_target_room = room
		return


# ---------------------------------------------------------------- the scene

func _player_display_state() -> Dictionary:
	var display_position: Vector2 = _dining_seat.get("approach", position_m)
	return {"room": shown_room, "position": display_position, "facing": facing_m,
		"port_position": _station_map_transform.affine_inverse() * display_position \
			if shown_room.begins_with("port_") and shown_room != "port_gangway" else Vector2.INF,
		"zoom": camera.zoom if camera != null else Vector2.ONE * ZOOM_START,
		"pistol": pistol_drawn, "sitting": sitting and _dining_seat.is_empty(), "holding": holding,
		"holding_room": _holding_room, "holding_left": _holding_left, "paid_meal": _paid_meal,
		"outside": outside, "carrying": carrying_container, "lying": _lying.duplicate(),
		"seat_from": _seat_from}


func _restore_player_display(saved: Dictionary) -> void:
	var room := str(saved.get("room", ""))
	var piece := plan.piece_named(room)
	if piece.is_empty() or (bool(piece.get("local_only", false)) and not station_accessible()):
		return
	shown_room = room
	position_m = saved.position
	if bool(piece.get("local_only", false)) and (saved.port_position as Vector2).is_finite():
		position_m = _station_map_transform * (saved.port_position as Vector2)
	position_m = _public_port_position(room, position_m)
	facing_m = saved.facing
	pistol_drawn = bool(saved.pistol) and _hand_allows("shoot")
	sitting = bool(saved.sitting)
	_seat_from = saved.get("seat_from", Vector2.INF)
	holding = str(saved.holding)
	_holding_room = str(saved.holding_room)
	_holding_left = float(saved.holding_left)
	_paid_meal = bool(saved.get("paid_meal", false))
	outside = bool(saved.outside)
	carrying_container = int(saved.carrying)
	avatar.position = position_m * PX
	avatar.facing = facing_m
	avatar.pistol_drawn = pistol_drawn
	avatar.seated = sitting
	_lying = (saved.get("lying", {}) as Dictionary).duplicate()
	if not _lying.is_empty():
		_draw_lying()
	camera.position = avatar.position
	camera.zoom = saved.zoom


func _clear_world() -> void:
	other_players = null
	_own_bubble = null
	_told_place = {}
	_dining_seat.clear()
	_lying.clear()
	_needs.lying = false
	_paid_meal = false
	_station_ambience = null
	_ambient = null
	_light_map = null
	_port_signs = null
	_police_projectiles = null
	_police_deployment = null
	_escort = null
	_trade_clerks.clear()
	_shop_attendants.clear()
	_trade_subjects.clear()
	_maintenance = null
	_object_maintenance = null
	_repair_door = null
	_port_passers = null
	_last_port_presence.clear()
	_docked_ship_nodes.clear()
	_docked_ships_layer = null
	if is_instance_valid(_shot_hit_avatar):
		_shot_hit_avatar.modulate = Color.WHITE
	_shot_hit_avatar = null
	_shot_hit_left = 0.0
	quest_requesters.clear()
	quest_bubbles.clear()
	_requester_rooms.clear()
	_requester_heard.clear()
	_leaving_requesters.clear()
	_training_target = null
	_training_target_room = ""
	pistol_drawn = false
	_shot_layer = null
	_shot_flash_left = 0.0
	_shot_travel_duration = SHOT_FLASH
	_shot_distance = 0.0
	_shot_max_distance = 0.0
	_shot_impact_left = 0.0
	_shot_mark_left = 0.0
	_shot_impact_kind = 0
	_shot_cooldown_left = 0.0
	_corpse_avatars.clear()
	_end_doze()
	if _world != null:
		_world.queue_free()
		_world = null
	plan = null
	sitting = false
	holding = ""
	_vessel_plan = null
	_composite_grid = null
	_vessel_grid = null
	crowd = null
	_plan_key = ""
	_vessel_pieces.clear()
	doors.clear()
	_door_cells.clear()
	crew_avatars.clear()
	_crew_tags.clear()
	bubbles.clear()
	activity_bubbles.clear()
	_activity_bubble_pose.clear()
	homes.clear()
	strolls.clear()
	rooms.clear()
	server_rooms.clear()
	activities.clear()
	avatar = null
	station_clerk = null
	camera = null
	_drawing = null
	_station_drawing = null
	_station_plan = null
	_dock_layer = null
	_dock_drawn = []
	_airlock_lamp_drawn = []
	_gangway = null
	_airlock_door = null
	_dock_door = null
	_airlock_indicator_layer = null
	_cargo_layer = null
	_ramp_layer = null
	_cargo_drawn = []
	_carrier = null
	_label_layer = null
	_slot_layer = null
	_starfield = null
	_background_fill = null
	outside = false
	carrying_container = -1
	cargo_positions.clear()
	cargo_piece = ""


## Indexes the interior scenes of `folder` by their designation, in the order of the file names;
## of two scenes with one designation, the first is kept and the other reported.
func _find_interiors(folder: String) -> void:
	interiors.clear()
	var names := Array(DirAccess.get_files_at(folder))
	names.sort()
	for file: String in names:
		if not (file.ends_with(".tscn") or file.ends_with(".tscn.remap")):
			continue
		var scene := load(folder.path_join(file.trim_suffix(".remap"))) as PackedScene
		if scene == null:
			continue
		var interior := scene.instantiate()
		var designation := str(interior.get("designation"))
		if interiors.has(designation):
			_report("interior: %s repeats the designation %s" % [file, designation])
			interior.free()
			continue
		interiors[designation] = interior


## The edited class scene owns its visible geometry as well as its furniture. This keeps an
## existing local world's old class fact from stretching a redesigned room back to its former
## rectangle. Server-only piece metadata is retained by identifier.
func _interior_plan(source: Dictionary, vessel_class: String) -> Dictionary:
	if not interiors.has(vessel_class):
		return _default_plan(source)
	var visible: Dictionary = interiors[vessel_class].aboard_plan()
	var server_pieces := {}
	for piece: Dictionary in source.get("pieces", []):
		server_pieces[str(piece.get("piece", piece.get("id", "")))] = piece
	var drawn := {}
	for piece: Dictionary in visible.get("pieces", []):
		drawn[str(piece.get("piece", ""))] = true
	for id: String in server_pieces:
		if not drawn.has(id):
			_report("interior %s: the piece %s of the server is not in the scene" % [vessel_class, id])
	for piece: Dictionary in visible.get("pieces", []):
		var server: Dictionary = server_pieces.get(str(piece.get("piece", "")), {})
		for key: Variant in server:
			if not ["piece", "id", "kind", "rect"].has(str(key)):
				piece[key] = server[key]
	return visible


## The default rendering of a class without a scene (docs/decisions/2026-12-13-plan-de-pont-source-
## unique-client.md, PS6): the pieces in the order of their identifiers, on a grid of touching
## rooms, a door on each wall shared by two neighbours. It carries no value of the world.
func _default_plan(source: Dictionary) -> Dictionary:
	var ids: Array = []
	var received := {}
	for piece: Dictionary in source.get("pieces", []):
		var id := str(piece.get("piece", ""))
		ids.append(id)
		received[id] = piece
	ids.sort()
	var columns := ceili(sqrt(float(ids.size())))
	var cell := Vector2i(DEFAULT_ROOM.x, DEFAULT_ROOM.y)
	var pieces: Array = []
	var doors: Array = []
	for index in ids.size():
		var column := index % columns
		var row := index / columns
		var at := Vector2i(column * cell.x, row * cell.y)
		var piece: Dictionary = received[ids[index]].duplicate(true)
		piece["rect"] = [at.x, at.y, cell.x, cell.y]
		pieces.append(piece)
		if column > 0:
			doors.append({"between": [ids[index - 1], ids[index]],
					"rect": [at.x, at.y + cell.y / 2 - 1, 1, 2]})
		if row > 0:
			doors.append({"between": [ids[index - columns], ids[index]],
					"rect": [at.x + cell.x / 2 - 1, at.y, 2, 1]})
	return {"pieces": pieces, "doors": doors, "exterior_doors": []}


## The ground a cargo ramp unloads onto, in metres: from the hatch outward over the ramp, the
## drop zone and the width of the hatch (specs/noyau/placement-a-quai.md, PQ-R3).
func ramp_zone() -> Rect2:
	var hatches := _cargo_hatches() if plan != null else []
	if hatches.is_empty():
		return Rect2()
	var hatch: Dictionary = hatches[0]
	var outward := _hatch_outward(hatch)
	var across := Vector2(absf(outward.y), absf(outward.x))
	var start: Vector2 = hatch.rect.get_center() + outward * absf(hatch.rect.size.dot(outward)) * 0.5
	var reach: float = RAMP_LENGTH_M + 0.6 + absf(outward.x) * _crate_size_m().x + absf(outward.y) * _crate_size_m().y
	var half_width: float = (absf(across.x) * hatch.rect.size.x + absf(across.y) * hatch.rect.size.y) * 0.5
	return Rect2(start, Vector2.ZERO).expand(start + outward * reach).grow_individual(
			half_width * across.x, half_width * across.y, half_width * across.x, half_width * across.y)


## A station room on the ground of the ramp is a defect of the scenes, reported and left as it is.
func _report_ramp_overlap(vessel_class: String) -> void:
	var zone := ramp_zone()
	if zone.size == Vector2.ZERO:
		return
	for piece: Dictionary in _station_plan.pieces:
		if piece.rect.intersects(zone) and not bool(piece.get("open_deck", false)):
			_report("berth %s, class %s: the room %s lies on the ground of the cargo ramp"
					% [dock_name, vessel_class, piece.piece])


func _report(problem: String) -> void:
	if not _reported.has(problem):
		_reported[problem] = true
		printerr(problem)


func _build(received: Dictionary, vessel_class := "") -> void:
	var vessel_pieces := _vessel_pieces.duplicate()
	var kept_passers := _port_passers.snapshot() if _port_passers != null else {}
	# The crew goes on walking where it is: a plan joined to its station, or the same plan received
	# again, must not reset it, hide it or send it back to a first place (3.3).
	var kept := {}
	if crowd != null:
		for name: String in crowd.walkers:
			kept[name] = crowd.walkers[name]
	var kept_strolls := strolls.duplicate()
	var kept_homes := homes.duplicate()
	var kept_rooms := rooms.duplicate()
	var kept_server_rooms := server_rooms.duplicate()
	var kept_activities := activities.duplicate()
	_clear_world()
	_vessel_pieces = vessel_pieces
	_apply_port_style()
	var layout := {}
	if interiors.has(vessel_class):
		layout = interiors[vessel_class].layout()
	plan = DeckPlan.new(received, _settings, layout)
	_portals = received.get("portals", [])
	var station_source := _station_source_for(dock_name,
		_vessel_source.get("plan", received))
	_station_map_transform = station_source.get("map_transform", Transform2D.IDENTITY)
	_station_plan = DeckPlan.new(station_source, _settings)
	_port_dock_markings = station_source.get("dock_markings", [])
	for problem: String in plan.reports:
		_report("interior %s: %s" % [vessel_class, problem])
	var walk: Dictionary = _settings.walk
	var centres: Array = []
	for door: Dictionary in plan.doors:
		centres.append(door.centre)
	_composite_grid = WalkGrid.new(plan, float(walk.cell))
	_port_passers = PortPassers.new()
	_port_passers.counter_requested.connect(_on_passer_counter)
	_port_passers.configure(plan, _composite_grid, _port_layout, _station_map_transform)
	_port_passers.restore(kept_passers)
	crowd = Crowd.new(_composite_grid, walk, centres)
	for name: String in kept:
		crowd.adopt(name, kept[name])
	strolls = kept_strolls
	homes = kept_homes
	rooms = kept_rooms
	server_rooms = kept_server_rooms
	activities = kept_activities
	_places = Places.new(plan, _settings.places)
	_police_deployment = PoliceDeployment.new(plan, crowd, _police_posts())
	_world = Node2D.new()
	_viewport.add_child(_world)
	_world.add_child(_port_passers)
	_police_projectiles = PoliceProjectiles.new()
	_police_projectiles.speed = SHOT_SPEED
	_world.add_child(_police_projectiles)
	_police_projectiles.impacted.connect(func(_point: Vector2) -> void:
		if bool(_police_status.get("addressed_to_me", false)):
			_shot_hit_avatar = avatar
			_shot_hit_left = 0.18)
	_background()
	_ambient = CanvasModulate.new()
	_world.add_child(_ambient)
	var drawing := DeckDrawing.new()
	_drawing = drawing
	_world.add_child(drawing)
	var vessel_plan := received.duplicate(true)
	if not _vessel_pieces.is_empty():
		vessel_plan["pieces"] = received.get("pieces", []).filter(
				func(piece: Dictionary) -> bool: return _vessel_pieces.has(str(piece.get("piece", ""))))
		vessel_plan["doors"] = received.get("doors", []).filter(
				func(door: Dictionary) -> bool:
					return _vessel_pieces.has(str(door.between[0])) \
							and _vessel_pieces.has(str(door.between[1])))
	_vessel_plan = DeckPlan.new(vessel_plan, _settings, layout)
	_vessel_grid = WalkGrid.new(_vessel_plan, float(walk.cell))
	_vessel_plan.build_shell()
	_starfield.bow = _vessel_plan.bow()
	drawing.build(_vessel_plan)
	red_share = red_share
	_interaction_layer = Layer.new()
	_interaction_layer.z_index = 4
	_interaction_layer.painter = _paint_interaction
	var interaction_material := CanvasItemMaterial.new()
	interaction_material.light_mode = CanvasItemMaterial.LIGHT_MODE_UNSHADED
	_interaction_layer.material = interaction_material
	_world.add_child(_interaction_layer)
	_radial_layer = Layer.new()
	_radial_layer.z_index = 50
	_radial_layer.painter = _paint_radial
	_radial_layer.material = interaction_material
	_world.add_child(_radial_layer)
	_station_drawing = DeckDrawing.new()
	_world.add_child(_station_drawing)
	_station_drawing.drawn_apart = _gangway_piece()
	_station_drawing.build(_station_plan)
	if not _port_layout.is_empty():
		_viewport.audio_listener_enable_2d = true
		_station_ambience = StationAmbience.new()
		_station_ambience.configure(_station_plan, _port_layout)
		_world.add_child(_station_ambience)
	if not _port_layout.is_empty():
		var signs: PortSigns = PortSignsScene.instantiate() as PortSigns
		if signs == null:
			push_error("PortSignsScene must attach res://deck/port_signs.gd")
		else:
			_port_signs = signs
			_port_signs.configure(_port_layout, texts, _station_plan)
			_port_signs.z_index = 3
			_world.add_child(_port_signs)
	_report_ramp_overlap(vessel_class)
	_add_station_clerk()
	_add_trade_clerks()
	_add_shop_attendants()
	for data: Dictionary in plan.doors:
		var door := Door.new()
		_world.add_child(door)
		var trim: Texture2D
		for side: String in data.between:
			trim = plan.piece_named(side).get("look", {}).get("wall_cap_texture")
			if trim != null:
				break
		door.setup(data, trim)
		var first_piece := plan.piece_named(str(data.between[0]))
		var second_piece := plan.piece_named(str(data.between[1]))
		door.manual = bool(first_piece.get("private_to_captain", false)) \
				or bool(second_piece.get("private_to_captain", false))
		door.set_meta("between_first", str(data.between[0]))
		door.set_meta("between_second", str(data.between[1]))
		door.moved.connect(_on_door_moved.bind(door))
		doors.append(door)
	_maintenance = DoorMaintenance.new()
	_maintenance.configure(plan, crowd, func() -> Node2D: return _add_technician())
	_maintenance.event_requested.connect(_on_door_event)
	_maintenance.counter_requested.connect(_on_technician_counter)
	_object_maintenance = ObjectMaintenance.new()
	_object_maintenance.configure(plan, crowd, func() -> Node2D: return _add_technician())
	_object_maintenance.repair_requested.connect(func(target: int, room: String,
			station: bool) -> void: object_repair_requested.emit(target, room, station))
	_object_maintenance.status_changed.connect(_on_object_maintenance_status)
	_sync_doors()
	_add_training_target()
	if not plan.console.is_empty() and not plan.piece_named(str(plan.console.piece)) \
			.get("look", {}).has("cockpit_texture"):
		var halo := Layer.new()
		halo.z_index = 3
		var point: Vector2 = plan.console.point * PX
		halo.painter = func(c: CanvasItem) -> void:
			c.draw_arc(point, PX * 0.38, 0.0, TAU, 40, Color(0.37, 0.88, 0.94, 0.4), 2.0, true)
			c.draw_circle(point, PX * 0.3, Color(0.37, 0.88, 0.94, 0.06))
		_world.add_child(halo)
	DeckLights.light_rooms(_world, plan, _settings.get("default", {}).get("light", "#ffffff"), layout)
	_remove_open_deck_lights()
	other_players = OtherPlayers.new(PX, SPEED, _settings.bubble)
	_world.add_child(other_players)
	avatar = _add_avatar(Color("a7b1bb"))
	avatar.wear_uniform(wardrobe.worn_uniform, wardrobe.worn_type)
	avatar.accent = Color("c8893b")
	avatar.lamp = Color("5fe0f0")
	_glow = DeckLights.lamp(Vector2.ZERO, 1.5, Color("dfeaff"), 0.35, false)
	_glow.range_item_cull_mask = 1
	avatar.add_child(_glow)
	_hand_lamp = DeckLights.lamp(Vector2.ZERO, HAND_LAMP_RADIUS, Color("fff1d6"), 0.9)
	avatar.add_child(_hand_lamp)
	_sync_hand_lamp()
	_shot_layer = Layer.new()
	_shot_layer.z_index = 10
	_shot_layer.painter = _paint_shot
	var shot_material := CanvasItemMaterial.new()
	shot_material.light_mode = CanvasItemMaterial.LIGHT_MODE_UNSHADED
	_shot_layer.material = shot_material
	_world.add_child(_shot_layer)
	for name: String in _corpse_positions:
		_spawn_corpse(name)
	camera = Camera2D.new()
	camera.zoom = Vector2.ONE * ZOOM_START
	_world.add_child(camera)
	camera.make_current()
	_dock_layer = Layer.new()
	_dock_layer.z_index = -12
	_dock_layer.painter = _paint_dock
	_world.add_child(_dock_layer)
	_docked_ships_layer = Node2D.new()
	_docked_ships_layer.z_index = -11
	_world.add_child(_docked_ships_layer)
	_add_gangway()
	_airlock_indicator_layer = Layer.new()
	# The status lamp belongs to the hatch frame and must not cover someone in the airlock.
	_airlock_indicator_layer.z_index = 8
	_airlock_indicator_layer.painter = _paint_airlock_indicator
	var indicator_material := CanvasItemMaterial.new()
	indicator_material.light_mode = CanvasItemMaterial.LIGHT_MODE_UNSHADED
	_airlock_indicator_layer.material = indicator_material
	_world.add_child(_airlock_indicator_layer)
	_cargo_layer = Layer.new()
	_cargo_layer.z_index = 10
	_cargo_layer.painter = _paint_external_cargo
	_world.add_child(_cargo_layer)
	# The ramp plate lies on the ground: the character and the crate it carries walk over it.
	_ramp_layer = Layer.new()
	_ramp_layer.z_index = -11
	_ramp_layer.painter = _paint_ramp_plates
	_cargo_layer.add_child(_ramp_layer)
	_carrier = StraddleCarrier.new()
	_carrier.z_index = 11
	_carrier.paint_crate = func(c: CanvasItem, rect: Rect2, item: Dictionary) -> void:
		_paint_crate(c, rect, _fill_of(item))
	_carrier.moved.connect(_redraw_slots)
	_world.add_child(_carrier)
	_staging.take_carrier(_carrier)
	_slot_layer = Layer.new()
	_slot_layer.z_index = 2
	_slot_layer.painter = _paint_cargo_slots
	_world.add_child(_slot_layer)
	_label_layer = Layer.new()
	_label_layer.z_index = 12
	_label_layer.painter = _paint_labels
	_world.add_child(_label_layer)
	_map_lights()
	_set_docked(station_accessible())
	if _airlock_door != null and docked:
		_airlock_door.advance(1.0, _gangway_open)
	_update_hatch_state()


func _combined_plan(vessel: Dictionary) -> Dictionary:
	_joined_berth = dock_name
	var combined := vessel.duplicate(true)
	var station := _station_source_for(dock_name, vessel)
	_vessel_pieces.clear()
	for piece: Dictionary in vessel.get("pieces", []):
		var piece_name := str(piece.get("piece", piece.get("id", "")))
		if not piece_name.is_empty():
			_vessel_pieces[piece_name] = true
	combined.get("pieces", []).append_array(station.get("pieces", []))
	combined.get("doors", []).append_array(station.get("doors", []))
	combined["portals"] = station.get("portals", [])
	return combined


## The station plan of the berth, moved so that its joining door lies right under the exterior
## door of the vessel room it names: the gangway meets the airlock whatever the vessel layout.
func _station_source_for(berth: String, vessel: Dictionary) -> Dictionary:
	if not _port_layout.is_empty() and _port_dock > 0:
		var layout := _port_layout.duplicate(true)
		layout["trade_counters"] = _trade_counters
		var generated := PortPlan.attach(PortPlan.build(layout, _port_dock, vessel), vessel,
			port_gangway_length_m)
		if not generated.is_empty():
			return generated
	var catalog: Dictionary = JSON.parse_string(
			FileAccess.get_file_as_string(STATION_CATALOG))
	var path := str(catalog.get(berth, PROVISIONAL_STATION))
	var source: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
	if not source is Dictionary:
		return {"pieces": [], "doors": []}
	var shift := _station_shift(source, vessel)
	if shift != Vector2.ZERO:
		for item: Dictionary in source.get("pieces", []) + source.get("doors", []):
			var rect: Array = item.get("rect", [])
			if rect.size() == 4:
				item["rect"] = [float(rect[0]) + shift.x, float(rect[1]) + shift.y, rect[2], rect[3]]
	return source


## The plan is injected by the network owner. The next aboard projection rebuilds the view.
func take_port_layout(message: Dictionary) -> void:
	var incoming: Dictionary = message.get("layout", {})
	if incoming.is_empty() or int(message.get("dock", 0)) <= 0:
		return
	_port_offers = message.get("shops", [])
	_vessel_offers = message.get("vessel_offers", [])
	_equipment_offers = message.get("equipment_offers", [])
	_owned_vessels = message.get("owned_vessels", [])
	if _port_dock == int(message.dock) and _port_layout == incoming:
		return
	_port_layout = incoming.duplicate(true)
	_port_dock = int(message.dock)
	_plan_key = ""


func _apply_port_style() -> void:
	if _port_layout.is_empty():
		return
	var style: Dictionary = _port_layout.get("style", {})
	if style.is_empty():
		return
	var materials: Dictionary = _settings.get("materials", {})
	var seed_value := str(_port_layout.get("id", "")).hash()
	var wear := float(style.get("wear", 0))
	materials["port_floor"] = {"base": str(style.get("floor", "#303840")),
		"pattern": "plates", "size": 96, "grime": 0.02 + wear / 1000.0,
		"seed": seed_value}
	materials["port_wall"] = {"base": str(style.get("walls", "#c7d4d1")),
		"pattern": "plates", "size": 48, "grime": 0.02 + wear / 1000.0,
		"seed": seed_value + 1}
	_settings["materials"] = materials


## Offset that puts the station door leading to a vessel room just outside that room's exterior
## door; zero when the station names no vessel room or the vessel has no such door.
func _station_shift(station: Dictionary, vessel: Dictionary) -> Vector2:
	var own := {}
	for piece: Dictionary in station.get("pieces", []):
		own[str(piece.get("piece", ""))] = true
	for door: Dictionary in station.get("doors", []):
		for side: Variant in door.get("between", []):
			if own.has(str(side)):
				continue
			for exit: Dictionary in vessel.get("exterior_doors", []):
				if str(exit.get("piece", "")) != str(side):
					continue
				var to: Array = exit.rect
				var from: Array = door.rect
				return Vector2(float(to[0]) - float(from[0]),
						float(to[1]) + float(to[3]) - float(from[1]))
	return Vector2.ZERO


func _background() -> void:
	var layer := CanvasLayer.new()
	layer.layer = -5
	_world.add_child(layer)
	_background_fill = ColorRect.new()
	_background_fill.color = Color("#192931")
	_background_fill.position = Vector2(-500, -500)
	_background_fill.size = Vector2(4000, 4000)
	_background_fill.mouse_filter = Control.MOUSE_FILTER_IGNORE
	layer.add_child(_background_fill)
	_starfield = Starfield.new()
	_starfield.visible = false
	layer.add_child(_starfield)


func _remove_open_deck_lights() -> void:
	for child: Node in _world.get_children():
		if not child is PointLight2D:
			continue
		var at: Vector2 = child.position / PX
		for piece: Dictionary in _station_plan.pieces:
			if bool(piece.get("open_deck", false)) and piece.rect.has_point(at):
				child.queue_free()
				break


## Lights the layers as large as the deck by a map drawn once, not lamp by lamp at every pixel.
func _map_lights() -> void:
	var lamps: Array[PointLight2D] = []
	for child: Node in _world.get_children():
		if child is PointLight2D and not child.is_queued_for_deletion():
			lamps.append(child)
	_light_map = LightMap.new()
	_light_map.configure(_viewport.world_2d, _deck_area(), lamps)
	_world.visibility_layer = _light_map.visibility_layer
	_world.add_child(_light_map)
	_light_map.ambient = _ambient.color
	_hand_lamp.range_item_cull_mask |= LightMap.LAYER_LIGHTS
	_light_map.carry_glow(_glow)
	for owner_of_layers: Node in [_world, _drawing, _station_drawing, _cargo_layer, _gangway]:
		if owner_of_layers == null:
			continue
		for child: Node in owner_of_layers.get_children():
			if child is Layer and child.material == null:
				_light_map.light_layer(child)


## The rooms and what the lamps light around them, in pixels.
func _deck_area() -> Rect2:
	var area: Rect2 = plan.pieces[0].rect if not plan.pieces.is_empty() else Rect2()
	for piece: Dictionary in plan.pieces:
		area = area.merge(piece.rect)
	area = area.grow(2.0)
	return Rect2(area.position * PX, area.size * PX)


func _on_door_moved(door: Door) -> void:
	_light_map.touch(door.position)


## What the view shows of the deck, in pixels.
func _seen_area() -> Rect2:
	return _viewport.get_canvas_transform().affine_inverse() \
			* Rect2(Vector2.ZERO, Vector2(_viewport.size))


## The stars follow the flight and the jump of the last `pilot` message.
func _follow_sky(delta: float) -> void:
	_starfield.under_way = not _sky.pilot.get("flight", {}).is_empty()
	var jump: Dictionary = _sky.pilot.get("vessel", {}).get("jump", {})
	var shown := _passage.at(jump, _sky.world_ms(Time.get_ticks_msec()), _sky.time_rate, _jump_effect_ms)
	_starfield.show_jump(shown[0], shown[1])
	_starfield.advance(delta)


func station_accessible() -> bool:
	return access_state == AccessState.DOCKED


func _set_access(value: String) -> void:
	var was_docked := station_accessible()
	match value:
		"docked":
			access_state = AccessState.DOCKED
		"holding":
			access_state = AccessState.HOLDING
		_:
			access_state = AccessState.FLIGHT
	if was_docked and not station_accessible():
		_lock_station_access()
	else:
		_set_docked(station_accessible())


## The server owns occupancy. Reuse unchanged silhouettes while its next tick updates the list.
func _sync_docked_ships(vessels: Array) -> void:
	if _docked_ships_layer == null:
		return
	var marks := {}
	for marking: Dictionary in _port_dock_markings:
		marks[int(marking.get("number", 0))] = marking
	var present := {}
	if docked and not _port_layout.is_empty():
		for vessel: Dictionary in vessels:
			var dock := int(vessel.get("dock", 0))
			if dock <= 0 or dock == _port_dock or not marks.has(dock) or present.has(dock):
				continue
			var ship: Node2D = _docked_ship_nodes.get(dock)
			if ship == null:
				ship = DockedShip.instantiate()
			if not ship.configure(vessel, marks[dock]):
				if ship.get_parent() == null:
					ship.free()
				else:
					ship.queue_free()
				_docked_ship_nodes.erase(dock)
				continue
			if ship.get_parent() == null:
				_docked_ships_layer.add_child(ship)
			_docked_ship_nodes[dock] = ship
			present[dock] = true
	for dock: int in _docked_ship_nodes.keys():
		if not present.has(dock):
			_docked_ship_nodes[dock].queue_free()
			_docked_ship_nodes.erase(dock)


func _set_docked(value: bool) -> void:
	if docked and not value:
		_shut_for_flight()
	docked = value
	if value:
		access_state = AccessState.DOCKED
	elif access_state == AccessState.DOCKED:
		access_state = AccessState.FLIGHT
	if crowd != null:
		crowd.grid = _composite_grid if value else _vessel_grid
	if _station_drawing != null:
		_station_drawing.visible = docked
	if station_clerk != null:
		station_clerk.visible = docked and not _dead_npcs.has("delivery_clerk")
	for name: String in _trade_clerks:
		(_trade_clerks[name] as Avatar).visible = docked and not _dead_npcs.has(name)
		if _corpse_avatars.has(name):
			_corpse_avatars[name].visible = docked
	if _corpse_avatars.has("delivery_clerk"):
		_corpse_avatars["delivery_clerk"].visible = docked
	if _dock_layer != null:
		_dock_layer.visible = docked
	if _docked_ships_layer != null:
		_docked_ships_layer.visible = docked
	if _gangway != null:
		_gangway.visible = docked
		if not docked:
			_gangway.settle(true)
	if _cargo_layer != null:
		_cargo_layer.visible = docked
		_carrier.visible = docked
	if _background_fill != null:
		_background_fill.visible = docked
	if _starfield != null:
		_starfield.visible = not docked
	for door: Door in doors:
		var first := plan.piece_named(str(door.get_meta("between_first", "")))
		var second := plan.piece_named(str(door.get_meta("between_second", "")))
		if not first.is_empty() and not second.is_empty():
			door.visible = docked or (not bool(first.get("local_only", false))
					and not bool(second.get("local_only", false)))
	for name: String in crew_avatars:
		var room := plan.piece_named(rooms.get(name, ""))
		var visible := not _dead_npcs.has(name) and (docked or not bool(room.get("local_only", false)))
		if _station_npc_handles.has(name) and _police_deployment != null:
			visible = visible and _police_deployment.visible(name)
		crew_avatars[name].visible = visible
		if _crew_tags.has(name):
			_crew_tags[name].visible = visible


func _lock_station_access() -> void:
	outside = false
	carrying_container = -1
	if plan != null and not shown_room.is_empty():
		var current := plan.piece_named(shown_room)
		if bool(current.get("local_only", false)):
			_place_in(_vessel_room())
	for door: Door in doors:
		door.wanted_open = false
		door.advance(1.0, false)
	_set_docked(false)
	_update_hatch_state()


## Only the pace of the world clock is kept from the `sky` message.
func take_sky(message: Dictionary) -> void:
	_sky.time_rate = float(message.get("time_rate", 1))


## The part of the highest thrust the engines give at `now_ms`, for the jets drawn at the nozzles.
func thrust_share(now_ms: int) -> float:
	var vessel: Dictionary = _sky.pilot.get("vessel", {})
	return Flight.thrust_share(_sky.pilot.get("flight", {}), _sky.world_ms(now_ms),
			float(vessel.get("max_acceleration_mm_s2", 0)))


## The berth of the vessel comes with the `systems` message as with the pilot one, whoever is at
## the controls: the character may stand in the airlock with no pilot message at all.
func take_systems(message: Dictionary) -> void:
	take_pilot(message)


func take_pilot(message: Dictionary) -> void:
	_trace_connection("view.take_pilot tick=%s state=%s flight=%s berth=%s access=%s" % [
		message.get("tick", "?"), message.get("state", "?"),
		not message.get("flight", {}).is_empty(),
		message.get("vessel", {}).get("berth", "?"), access_state])
	if message.get("state") != "on" or not message.has("vessel"):
		return
	var vessel: Dictionary = message.get("vessel", {})
	var flight: Dictionary = message.get("flight", {})
	_sky.take_pilot(message.duplicate(true), Time.get_ticks_msec())
	dock_name = str(vessel.get("berth", ""))
	# The access regime comes from `aboard.access`; a flight is the one case the pilot message
	# settles by itself. The berth alone never proves a docking: it is also sent while holding.
	if not flight.is_empty():
		_set_access("in_flight")
	var at_dock: bool = access_state == AccessState.DOCKED and not dock_name.is_empty()
	# The berth can be learnt while holding, before the docking: the station rooms join the plan
	# when the vessel is docked and the plan shown does not hold them yet.
	if at_dock and dock_name != _joined_berth and not _vessel_source.is_empty():
		var kept_player := _player_display_state()
		var saved_server_room := server_room
		var saved_pending := pending
		var saved_cargo := cargo.duplicate(true)
		var saved_market := market.duplicate(true)
		_plan_key = ""
		_build(_combined_plan(_vessel_source.get("plan", {})),
				str(_vessel_source.get("vessel_class", "")))
		_plan_key = JSON.stringify([str(_vessel_source.get("vessel_class", "")),
			_vessel_source.get("plan", {})])
		server_room = saved_server_room
		pending = saved_pending
		cargo = saved_cargo
		market = saved_market
		_set_docked(true)
		_restore_player_display(kept_player)
		if not _aboard_source.is_empty():
			_show_aboard_people(_aboard_source)
			_sync_quest_requesters()
		_update_hatch_state()
		return
	if at_dock:
		_set_docked(true)
	_update_hatch_state()


func _paint_dock(c: CanvasItem) -> void:
	var cfg := TarmacMarks.config()
	if _port_layout.is_empty():
		var tarmac := _px_rect(Rect2(-40, -40, 80, 80))
		c.draw_rect(tarmac, Color("#aeb6b0"))
		for x in range(int(tarmac.position.x) + 192, int(tarmac.end.x), 384):
			c.draw_line(Vector2(x, tarmac.position.y),
				Vector2(x, tarmac.end.y), Color("#858f8d", 0.55), 2.0)
		for y in range(int(tarmac.position.y) + 192, int(tarmac.end.y), 384):
			c.draw_line(Vector2(tarmac.position.x, y),
				Vector2(tarmac.end.x, y), Color("#858f8d", 0.55), 2.0)
	_paint_port_footprints(c, cfg)
	_paint_tarmac_marks(c)
	var ground := _loading_ground()
	if ground != null:
		c.draw_rect(_px_rect(ground.pad), Color(str(cfg.colors.delivery_fill), 0.65))
		c.draw_rect(_px_rect(ground.pad), Color(str(cfg.colors.delivery_outline)), false, 3.0)


## The same tarmac recipe draws every numbered stand, including unoccupied ones.
func _paint_port_footprints(c: CanvasItem, cfg: Dictionary) -> void:
	var paint := Color(str(cfg.colors.main))
	var stop_paint := Color(str(cfg.colors.stop))
	var width := maxf(2.0, float(cfg.line_m) * PX)
	for mark: Dictionary in _port_dock_markings:
		var dimensions: Array = mark.get("footprint", [])
		if dimensions.size() != 4:
			continue
		var hull := Rect2(float(dimensions[0]), float(dimensions[1]),
			float(dimensions[2]), float(dimensions[3]))
		var geometry := TarmacMarks.compute(hull, Vector2(mark.nose), {}, {}, cfg)
		var frame := _px_rect(geometry.frame)
		c.draw_rect(frame, paint, false, width)
		for corner: Vector2 in [frame.position, Vector2(frame.end.x, frame.position.y),
				frame.end, Vector2(frame.position.x, frame.end.y)]:
			c.draw_circle(corner, width * 2.0, paint)
		var axis: Array = geometry.axis
		c.draw_dashed_line((axis[0] as Vector2) * PX, (axis[1] as Vector2) * PX,
			paint, width, width * 4.0)
		var nose: Vector2 = geometry.axis[1] - geometry.axis[0]
		nose = nose.normalized()
		var side := Vector2(absf(nose.y), absf(nose.x))
		var arrow := float(cfg.arrow_m) * PX
		var tip := (axis[1] as Vector2) * PX - nose * float(cfg.margin_m) * PX * 0.5
		for wing: float in [-1.0, 1.0]:
			c.draw_line(tip, tip - nose * arrow + side * arrow * 0.5 * wing,
				paint, width)
		var bar: Array = geometry.stop_bar
		c.draw_line((bar[0] as Vector2) * PX, (bar[1] as Vector2) * PX,
			stop_paint, width * 3.0)
		c.draw_string(ThemeDB.fallback_font,
			(bar[1] as Vector2) * PX + Vector2(8.0, 8.0),
			texts.text("client.aboard.tarmac.stop"), HORIZONTAL_ALIGNMENT_LEFT, -1.0, 28,
			stop_paint)
		_paint_hatched(c, geometry.exclusion, stop_paint,
			Color(str(cfg.colors.light)), cfg)


func _airlock_hatch() -> Dictionary:
	if plan == null:
		return {}
	var airlock_piece := ""
	for door: Dictionary in plan.doors:
		var first := plan.piece_named(str(door.between[0]))
		var second := plan.piece_named(str(door.between[1]))
		if bool(first.get("local_only", false)) and not bool(second.get("local_only", false)):
			airlock_piece = str(second.get("piece", ""))
		elif bool(second.get("local_only", false)) and not bool(first.get("local_only", false)):
			airlock_piece = str(first.get("piece", ""))
		if not airlock_piece.is_empty():
			break
	if airlock_piece.is_empty():
		return {}
	var found := {}
	for hatch: Dictionary in plan.hatches:
		if hatch.piece == airlock_piece and (found.is_empty()
				or hatch.rect.get_center().y > found.rect.get_center().y):
			found = hatch
	return found


func _paint_airlock_indicator(c: CanvasItem) -> void:
	var hatch := _airlock_hatch()
	if hatch.is_empty():
		return
	var at: Vector2 = hatch.rect.get_center() + Vector2(0.0, -0.34)
	var point := at * PX
	c.draw_rect(Rect2(point - Vector2(13.0, 9.0), Vector2(26.0, 18.0)),
			Color("#172026", 0.95))
	var colour := Color("#4fe58b")
	var intensity := 1.0
	if not docked:
		colour = Color("#b54a4a")
		intensity = 0.38
	elif _gangway_moving():
		colour = Color("#d89a1a")
	elif not _gangway_open:
		colour = Color("#c0392b")
	else:
		intensity = 1.0 if _airlock_lamp_lit() else 0.22
	c.draw_circle(point, 11.0, Color(colour, 0.18 * intensity))
	c.draw_circle(point, 5.5, Color(colour, intensity))


## The local piece that joins the airlock to the dock, "" when the vessel touches no station.
func _gangway_piece() -> String:
	for room: String in _vessel_doorway().get("between", []):
		var piece := plan.piece_named(room)
		if bool(piece.get("local_only", false)) and bool(piece.get("open_deck", false)):
			return room
	return ""


func _add_gangway() -> void:
	var name := _gangway_piece()
	if name.is_empty():
		return
	for index in doors.size():
		if name in plan.doors[index].between:
			if _joins_the_port(plan.doors[index]):
				_airlock_door = doors[index]
			else:
				_dock_door = doors[index]
	if _dock_door == null:
		_airlock_door = null
		_report("the gangway %s leads to no dock" % name)
		return
	var piece := plan.piece_named(name)
	_gangway = Gangway.new()
	_world.add_child(_gangway)
	_gangway.configure(piece.rect, _dock_door.centre - _airlock_door.centre,
			_station_drawing.materials.texture(str(piece.look.get("floor", ""))), _gangway_open)


## The door of the gangway the character can command from where it stands, on either side; none
## from the gangway itself, nor while someone stands on it.
func _gangway_door_near() -> Door:
	if _gangway == null or not station_accessible() or _gangway_taken():
		return null
	for door: Door in [_airlock_door, _dock_door]:
		if position_m.distance_to(door.centre) < CONSOLE_REACH:
			return door
	return null


## Whether anybody stands on the gangway or in one of its doorways.
func _gangway_taken() -> bool:
	if not outside and _gangway.holds(position_m, DeckPlan.RADIUS):
		return true
	for name: String in crowd.walkers:
		if _gangway.holds(crowd.walkers[name].position_m, DeckPlan.RADIUS):
			return true
	return other_players.anyone_in(_gangway.passage.grow(DeckPlan.RADIUS))


func _request_gangway(open: bool) -> void:
	if _gangway == null or (not open and _gangway_taken()):
		return
	_gangway_open = open
	_hull_turns.gangway += 1
	_gangway.request(open)


func _gangway_doors_shut() -> bool:
	return _airlock_door.openness <= 0.0 and _dock_door.openness <= 0.0


func _gangway_moving() -> bool:
	return _gangway != null and _gangway.is_moving(_gangway_doors_shut())


## The airlock door stands open as long as the gangway is laid; the door of the dock then opens on
## approach like any other. Both shut before the gangway moves, and whoever steps in between
## makes them open again.
func _advance_gangway(delta: float) -> void:
	if _gangway == null or not docked:
		return
	if not _gangway_open and _gangway.is_moving(_gangway_doors_shut()) and _gangway_taken():
		_request_gangway(true)
	_gangway.advance(delta, _gangway_doors_shut())
	var was_open: bool = _airlock_door.wanted_open
	_airlock_door.advance(delta, _gangway.is_open())
	_hear_door(_airlock_door, was_open)
	if not _gangway.is_open():
		was_open = _dock_door.wanted_open
		_dock_door.advance(delta, false)
		_hear_door(_dock_door, was_open)
	if _gangway_sound == null and _gangway.is_sliding() and is_inside_tree():
		_gangway_sound = RampSound.new()
		add_child(_gangway_sound)
	if _gangway_sound != null:
		_gangway_sound.follow(_gangway.is_sliding(), _gangway_open,
				position_m.distance_to(_airlock_door.centre), delta)


func _airlock_lamp_lit() -> bool:
	return fposmod(_airlock_indicator_time, 0.9) < 0.58


func _dock_mark() -> String:
	if not _port_layout.is_empty() and _port_dock > 0:
		return "D%d" % _port_dock
	var digits := ""
	for character in dock_name:
		if character >= "0" and character <= "9":
			digits += character
	return "" if digits.is_empty() else "D" + digits


## Bounding rectangle of the vessel pieces, in metres; empty when no vessel is at the dock.
func hull_rect() -> Rect2:
	var hull := Rect2()
	var first := true
	if plan == null:
		return hull
	for piece: Dictionary in plan.pieces:
		if not _vessel_pieces.has(str(piece.get("piece", ""))):
			continue
		hull = piece.rect if first else hull.merge(piece.rect)
		first = false
	return hull


## Markings of the stand of the docked vessel (marquages-du-tarmac R1-R5); {} when none.
func tarmac_marks() -> Dictionary:
	var hull := hull_rect()
	if not docked or plan == null or hull.size == Vector2.ZERO:
		return {}
	var cargo := {}
	for hatch: Dictionary in _cargo_hatches():
		if _vessel_pieces.has(str(hatch.piece)):
			cargo = {"rect": hatch.rect, "outward": _hatch_outward(hatch)}
			break
	var gangway := {}
	var airlock := _airlock_hatch()
	if not airlock.is_empty() and _vessel_pieces.has(str(airlock.piece)):
		gangway = {"rect": airlock.rect, "outward": _hatch_outward(airlock)}
	var nose := TarmacMarks.nose_direction(hull, plan.nose)
	var marks := TarmacMarks.compute(hull, nose, cargo, gangway, TarmacMarks.config(), plan.nose)
	marks["nose"] = nose
	return marks


func _paint_tarmac_marks(c: CanvasItem) -> void:
	var marks := tarmac_marks()
	if marks.is_empty():
		return
	var cfg := TarmacMarks.config()
	var width := maxf(2.0, float(cfg.line_m) * PX)
	var paint := Color(str(cfg.colors.main))
	var stop_paint := Color(str(cfg.colors.stop))
	var frame := _px_rect(marks.frame)
	c.draw_rect(frame, paint, false, width)
	var nose: Vector2 = marks.nose
	var axis: Array = marks.axis
	var from: Vector2 = axis[0] * PX
	var to: Vector2 = axis[1] * PX
	c.draw_dashed_line(from, to, paint, width, width * 4.0)
	var arrow := float(cfg.arrow_m) * PX
	var side := Vector2(nose.y, nose.x).abs()
	var tip := (axis[1] as Vector2) * PX - nose * float(cfg.margin_m) * PX * 0.5
	for wing: float in [-1.0, 1.0]:
		c.draw_line(tip, tip - nose * arrow + side * arrow * 0.5 * wing, paint, width)
	for corner: Vector2 in [frame.position, Vector2(frame.end.x, frame.position.y),
			frame.end, Vector2(frame.position.x, frame.end.y)]:
		c.draw_circle(corner, width * 2.0, paint)
	var bar: Array = marks.stop_bar
	c.draw_line((bar[0] as Vector2) * PX, (bar[1] as Vector2) * PX, stop_paint, width * 3.0)
	var stop_text := texts.text("client.aboard.tarmac.stop")
	c.draw_string(ThemeDB.fallback_font, (bar[1] as Vector2) * PX + Vector2(8.0, 8.0),
			stop_text, HORIZONTAL_ALIGNMENT_LEFT, -1.0, 28, stop_paint)
	_paint_hatched(c, marks.handling, paint, Color(str(cfg.colors.handling_background)), cfg)
	_paint_hatched(c, marks.gangway, Color(str(cfg.colors.gangway)),
		Color(str(cfg.colors.light)), cfg)
	_paint_hatched(c, marks.exclusion, stop_paint, Color(str(cfg.colors.light)), cfg)
	var number_at: Vector2 = marks.number_at
	var mark := _dock_mark()
	var font := ThemeDB.fallback_font
	var number_size := font.get_string_size(mark, HORIZONTAL_ALIGNMENT_LEFT, -1.0, int(cfg.number_px))
	var name_size := font.get_string_size(dock_name, HORIZONTAL_ALIGNMENT_LEFT, -1.0, int(cfg.designation_px))
	# The text starts beyond the nose and runs away from the vessel, whatever way the bow points.
	var run := Vector2(absf(nose.x), absf(nose.y))
	var anchor := number_at * PX + nose * maxf(number_size.dot(run), name_size.dot(run)) * 0.5
	if not mark.is_empty():
		c.draw_string(font, anchor + Vector2(-number_size.x * 0.5, 0.0), mark,
				HORIZONTAL_ALIGNMENT_LEFT, -1.0, int(cfg.number_px), Color(paint, 0.85))
	c.draw_string(font, anchor + Vector2(-name_size.x * 0.5, 44.0), dock_name,
			HORIZONTAL_ALIGNMENT_LEFT, -1.0, int(cfg.designation_px),
			Color(str(cfg.colors.designation), 0.85))


func _paint_hatched(c: CanvasItem, area: Rect2, one: Color, two: Color, cfg: Dictionary) -> void:
	if area.size == Vector2.ZERO:
		return
	var r := _px_rect(area)
	c.draw_rect(r, Color(two, 0.25))
	var step := float(cfg.hatch_step_m) * PX
	var offset := 0.0
	while offset < r.size.x + r.size.y:
		var a := Vector2(r.position.x + minf(offset, r.size.x), r.position.y + maxf(0.0, offset - r.size.x))
		var b := Vector2(r.position.x + maxf(0.0, offset - r.size.y), r.position.y + minf(offset, r.size.y))
		c.draw_line(a, b, Color(one, 0.8), 6.0)
		offset += step
	c.draw_rect(r, one, false, 3.0)


func _px_rect(rect: Rect2) -> Rect2:
	return Rect2(rect.position * PX, rect.size * PX)


func _cargo_hatches() -> Array[Dictionary]:
	var found: Array[Dictionary] = []
	var piece_name := cargo_piece
	if piece_name.is_empty() and plan != null:
		for prop: Dictionary in plan.props:
			if prop.get("interaction_id", "") == "cargo_container":
				piece_name = str(prop.get("piece", ""))
				break
	for hatch: Dictionary in plan.hatches:
		var is_cargo: bool = hatch.piece == piece_name and not piece_name.is_empty()
		if piece_name.is_empty():
			is_cargo = hatch.axis == "h" and hatch.rect.size.x > 1.2
		if is_cargo:
			found.append(hatch)
	return found


## Numbered floor slots of the hold: an inset floor plate, yellow corner brackets, a large
## faded slot number and the HM-T12 lock light (provisional primitives).
## The crates drawn on slot `number`: a crate in the hands is no longer on its slot.
func _crates_on_slot(number: int) -> Array:
	return cargo.filter(func(item: Dictionary) -> bool:
			var id := int(item.get("id", 0))
			return int(item.get("slot", 0)) == number and id != carrying_container \
					and not _held_by_other(id))


func _paint_cargo_slots(c: CanvasItem) -> void:
	if plan == null:
		return
	_paint_hold_lights(c)
	var number := 0
	var amber := Color(HAZARD_OCHRE, 0.7)
	for prop: Dictionary in plan.props:
		if prop.get("interaction_id", "") != "cargo_container":
			continue
		number += 1
		var rect := _px_rect(prop.rect).grow(14.0)
		# Floor plate: dark inset with a lighter bevel, so the slot reads as a docking cradle.
		c.draw_rect(rect.grow(6.0), Color("#0d1417", 0.55))
		c.draw_rect(rect, Color("#1c262b", 0.9))
		c.draw_rect(rect, Color("#46555c"), false, 2.0)
		c.draw_rect(rect.grow(-6.0), Color("#0f171a", 0.7), false, 2.0)
		for step in range(1, 4):
			var y := rect.position.y + rect.size.y * step / 4.0
			c.draw_line(Vector2(rect.position.x + 8.0, y), Vector2(rect.end.x - 8.0, y),
					Color("#2b393f", 0.8), 2.0)
		var arm := minf(rect.size.x, rect.size.y) * 0.24
		for corner in [rect.position, Vector2(rect.end.x, rect.position.y),
				rect.end, Vector2(rect.position.x, rect.end.y)]:
			var sx := 1.0 if corner.x == rect.position.x else -1.0
			var sy := 1.0 if corner.y == rect.position.y else -1.0
			c.draw_line(corner - Vector2(2.0 * sx, 0.0), corner + Vector2(arm * sx, 0.0), amber, 4.0)
			c.draw_line(corner, corner + Vector2(0.0, arm * sy), amber, 4.0)
		# HM-T12: a container on the slot shows a lock light on itself, green when locked, red
		# when not.
		for item: Dictionary in _crates_on_slot(number):
			_paint_crate(c, rect.grow(-4.0), float(item.get("quantity_kg", 0))
					/ maxf(1.0, float(item.get("capacity_kg", 1))))
			var light := Color("#38d66b") if bool(item.get("locked", false)) else Color("#e5483b")
			var spot := rect.get_center()
			c.draw_circle(spot, 15.0, Color(light, 0.25))
			c.draw_circle(spot, 9.0, light)
		var label := str(number)
		var font := ThemeDB.fallback_font
		var size := int(rect.size.y * 0.62)
		var width := font.get_string_size(label, HORIZONTAL_ALIGNMENT_LEFT, -1, size).x
		c.draw_string(font, rect.get_center() + Vector2(-width * 0.5, size * 0.35), label,
				HORIZONTAL_ALIGNMENT_LEFT, -1, size, Color(0.8, 0.82, 0.83, 0.5))


## Warm white strip lights along the long walls of the hold with a faint halo (provisional primitive).
func _paint_hold_lights(c: CanvasItem) -> void:
	if plan == null:
		return
	for piece: Dictionary in plan.pieces:
		if str(piece.piece) != cargo_piece_name():
			continue
		var rect := _px_rect(piece.rect)
		for side in [0, 1]:
			var x := rect.position.x + 10.0 if side == 0 else rect.end.x - 10.0
			for step in range(1, 6):
				var y := rect.position.y + rect.size.y * step / 6.0
				var half := Vector2(0.0, 26.0)
				for halo in 4:
					c.draw_line(Vector2(x, y) - half, Vector2(x, y) + half,
							Color("#d8c3a0", 0.03), 26.0 - halo * 6.0)
				c.draw_line(Vector2(x, y) - half, Vector2(x, y) + half, Color("#e3dccd", 0.85), 4.0)


func cargo_piece_name() -> String:
	if not cargo_piece.is_empty():
		return cargo_piece
	if plan != null:
		for prop: Dictionary in plan.props:
			if prop.get("interaction_id", "") == "cargo_container":
				return str(prop.get("piece", ""))
	return ""


## Worn ochre and black diagonal hazard stripes clipped to `rect`. The stripes are anchored at
## `anchor` (the rectangle's corner by default), so that stripes painted on a moving part move with it.
func _hazard(c: CanvasItem, rect: Rect2, width: float = 18.0, anchor: Vector2 = Vector2.INF) -> void:
	c.draw_rect(rect, HAZARD_OCHRE)
	if rect.size.x < 1.0 or rect.size.y < 1.0:
		return
	if anchor == Vector2.INF:
		anchor = rect.position
	# A stripe is the band where x + y lies between `edge` and `edge + width`.
	var first := rect.position.x + rect.position.y
	var last := rect.end.x + rect.end.y
	var edge := anchor.x + anchor.y - ceilf((anchor.x + anchor.y - first) / (width * 2.0) + 1.0) * width * 2.0
	var outline := PackedVector2Array([rect.position, Vector2(rect.end.x, rect.position.y), rect.end,
			Vector2(rect.position.x, rect.end.y)])
	while edge < last:
		var top := rect.position.y
		var bottom := rect.end.y
		var quad := PackedVector2Array([Vector2(edge - top, top), Vector2(edge + width - top, top),
				Vector2(edge + width - bottom, bottom), Vector2(edge - bottom, bottom)])
		for piece: PackedVector2Array in Geometry2D.intersect_polygons(quad, outline):
			# Clipping a stripe against a barely extended plate leaves slivers that cannot be triangulated.
			if piece.size() >= 3 and absf(_signed_area(piece)) >= 0.5:
				c.draw_colored_polygon(piece, Color("#1a1e20"))
		edge += width * 2.0


## Shoelace area of a polygon, positive when counter-clockwise.
func _signed_area(points: PackedVector2Array) -> float:
	var area := 0.0
	for i in points.size():
		area += points[i].cross(points[(i + 1) % points.size()])
	return area * 0.5


## One step on the apron: the apron itself or the strip in front of a cargo hatch, never beyond.
func _walk_outside(step: Vector2) -> void:
	for attempt: Vector2 in [step, Vector2(step.x, 0.0), Vector2(0.0, step.y)]:
		var target := position_m + attempt
		if _on_apron(target) and _outside_free(target):
			position_m = target
			return
	var ground := _loading_ground()
	if ground != null and not _on_apron(position_m):
		position_m = position_m.clamp(ground.walkable.position, ground.walkable.end)


## The ramp is in and shut in flight; the gangway of the next dock is laid on arrival.
func _shut_for_flight() -> void:
	ramp = 0
	_ramp_fraction = 0.0
	_gangway_open = true
	for part: String in _hull_turns:
		_hull_turns[part] += 1


func _on_apron(point: Vector2) -> bool:
	var ground := _loading_ground()
	if ground != null and ground.covers(point):
		return true
	for hatch: Dictionary in _cargo_hatches():
		if _gangway_rect(hatch).has_point(point) \
				and (ramp == 2 or _is_beyond(hatch, point)):
			return true
	return false


## Whether `point` is on the ground side of a cargo hatch, clear of its door.
func _is_beyond(hatch: Dictionary, point: Vector2) -> bool:
	var outward := _hatch_outward(hatch)
	return (point - hatch.rect.get_center()).dot(outward) \
			>= absf(hatch.rect.size.dot(outward)) * 0.5 + DeckPlan.RADIUS


## Whether the character can stand at `point` on the apron. Containers waiting on the drop zone
## are solid, except for one already carried or already being moved into the hold; so is the
## carrier. Nothing holds back a character already against or under one of them.
func _outside_free(point: Vector2) -> bool:
	var solids: Array[Rect2] = []
	var size := _crate_size_m()
	for crate: Dictionary in _resting_crates():
		solids.append(Rect2(crate.centre - size * 0.5, size))
	if _carrier != null and _carrier.body().has_area():
		solids.append(_carrier.body())
	for rect in solids:
		var kept := rect.grow(DeckPlan.RADIUS)
		if kept.has_point(point) and not kept.has_point(position_m):
			return false
	return true


## True while someone stands in the doorway of a cargo hatch or on its ramp: it is never closed on
## them. The hold behind the hatch is not in the way: the ramp is commanded from there.
func _ramp_taken() -> bool:
	for hatch: Dictionary in _cargo_hatches():
		var way := _hatch_outward(hatch)
		var passage: Rect2 = hatch.rect
		passage = passage.expand(passage.get_center() + way * RAMP_LENGTH_M)
		if passage.has_point(position_m) \
				or other_players != null and other_players.anyone_in(passage):
			return true
	return false


## Whether the ramp is open or opening.
func _ramp_wanted() -> bool:
	return ramp == 1 or ramp == 2


## Starts the movement of the ramp: it opens when shut or closing, and closes otherwise.
func _request_ramp() -> void:
	var open := not _ramp_wanted()
	if not open and _ramp_taken():
		return
	_move_ramp(open)
	_hull_turns.ramp += 1


## Whoever was about to walk out of the hold stays in it when the ramp closes.
func _move_ramp(open: bool) -> void:
	ramp = 1 if open else 3
	if open or not outside:
		return
	for hatch: Dictionary in _cargo_hatches():
		if (plan.piece_named(hatch.piece).rect as Rect2).has_point(position_m):
			outside = false
			position_m = _inside_the_hatch(hatch, _hatch_outward(hatch))
			return


## The wall button that actuates the ramp, left of the cargo hatch (provisional primitive);
## far off-grid when the plan has no cargo hatch.
func _ramp_button_point() -> Vector2:
	if plan == null:
		return Vector2(-1.0e9, -1.0e9)
	for hatch: Dictionary in _cargo_hatches():
		return Vector2(hatch.rect.position.x - 0.4, hatch.rect.get_center().y)
	return Vector2(-1.0e9, -1.0e9)


## Housing, push button and status light: red closed, amber moving, green open.
func _paint_ramp_button(c: CanvasItem) -> void:
	var point := _ramp_button_point()
	if point.x < -1.0e8:
		return
	var centre := point * PX
	# Flush wall plate, the size of a real hatch control: an LED above a recessed push button.
	var plate := Rect2(centre - Vector2(7, 11), Vector2(14, 22))
	c.draw_rect(plate, Color("#262f33"))
	c.draw_rect(plate, Color("#47545a"), false, 1.0)
	var light := Color("#c0392b")
	if ramp == 2:
		light = Color("#2fbf5f")
	elif ramp == 1 or ramp == 3:
		light = Color("#d89a1a")
	c.draw_circle(centre + Vector2(0, -5), 4.0, Color(light, 0.25))
	c.draw_circle(centre + Vector2(0, -5), 2.0, light)
	c.draw_circle(centre + Vector2(0, 5), 3.5, Color("#11161a"))
	c.draw_circle(centre + Vector2(0, 5), 2.5, Color("#7d898f"))


## The ramp plate, of fixed length, slid out of the hatch by `out` (0 to 1) towards `outward`: only
## the part outside the hull is drawn, and its treads, side stripes and lip move with it.
func _paint_ramp_plate(c: CanvasItem, hatch_rect: Rect2, outward: Vector2, out: float) -> void:
	if out <= 0.0:
		return
	var across := Vector2(absf(outward.y), absf(outward.x))
	var half := absf(hatch_rect.size.dot(across)) * 0.5 - 4.0
	var base := hatch_rect.get_center() + outward * absf(hatch_rect.size.dot(outward)) * 0.5
	var length := PX * RAMP_LENGTH_M
	var reach := length * out
	# Plate coordinate p (0 at its inner end) is drawn at distance reach - length + p from the hull.
	var start := reach - length
	var band := func(s0: float, s1: float, t0: float, t1: float) -> Rect2:
		var p0 := base + outward * s0 + across * t0
		var p1 := base + outward * s1 + across * t1
		return Rect2(p0.min(p1), (p1 - p0).abs())
	c.draw_rect(band.call(0.0, reach + 5.0, -half - 5.0, half + 5.0), Color("#05080a", 0.55))
	c.draw_rect(band.call(0.0, reach, -half, half), Color("#353d41"))
	var anchor := base + outward * start
	var rail := 12.0
	_hazard(c, band.call(0.0, reach, -half, -half + rail), 12.0, anchor)
	_hazard(c, band.call(0.0, reach, half - rail, half), 12.0, anchor)
	var p := 14.0
	while p < length - 10.0:
		var s := start + p
		if s > 1.0 and s < reach - 1.0:
			var a := base + outward * s + across * (-half + rail + 6.0)
			var b := base + outward * s + across * (half - rail - 6.0)
			c.draw_line(a, b, Color("#20272a"), 4.0)
			c.draw_line(a + outward * 3.0, b + outward * 3.0, Color("#4d585d"), 1.0)
		p += 15.0
	if reach > 8.0:
		c.draw_rect(band.call(reach - 8.0, reach, -half, half), Color("#5a666b"))
	c.draw_rect(band.call(0.0, reach, -half, half), Color("#252d31"), false, 2.0)


## The sounds of the vessel, heard in its own rooms while this view is the one shown.
func _follow_vessel_ambience(delta: float) -> void:
	var room: Dictionary = plan.piece_named(shown_room) if plan != null else {}
	var heard := is_visible_in_tree() and state == "aboard" and not outside \
			and not room.is_empty() and not shown_room.begins_with("port_")
	_vessel_ambience.follow(str(room.get("kind", "")), thrust_share(Time.get_ticks_msec()),
			heard, delta)


## Plays the actuator while the ramp moves, softer as the player stands further from the hatch.
func _follow_ramp_sound(moving: bool, opening: bool, delta: float) -> void:
	if _ramp_sound == null:
		if not moving or not is_inside_tree():
			return
		_ramp_sound = RampSound.new()
		add_child(_ramp_sound)
	var distance := 0.0
	for hatch: Dictionary in _cargo_hatches():
		distance = hatch.rect.get_center().distance_to(position_m)
	_ramp_sound.follow(moving, opening, distance, delta)


func _paint_ramp_plates(c: CanvasItem) -> void:
	for hatch: Dictionary in _cargo_hatches():
		var slide := clampf((_ramp_fraction - RAMP_DOOR_SHARE * 0.8) / (1.0 - RAMP_DOOR_SHARE * 0.8), 0.0, 1.0)
		_paint_ramp_plate(c, _px_rect(hatch.rect), _hatch_outward(hatch), smoothstep(0.0, 1.0, slide))


func _paint_external_cargo(c: CanvasItem) -> void:
	_paint_ramp_button(c)
	for hatch: Dictionary in _cargo_hatches():
		var hatch_rect := _px_rect(hatch.rect)
		var door_rect := hatch_rect.grow(10.0)
		var outward := _hatch_outward(hatch)
		# The door slides into the hull first, then the ramp plate slides out of it.
		var door_share := clampf(_ramp_fraction / RAMP_DOOR_SHARE, 0.0, 1.0)
		c.draw_rect(door_rect, Color("#0b0f11", 0.55))
		c.draw_rect(door_rect, Color("#59676e"), false, 10.0)
		c.draw_rect(door_rect.grow(-5.0), Color("#8d9ba2"), false, 2.0)
		c.draw_rect(hatch_rect, Color("#11181c", 0.95))
		# The door panel slides sideways into the hull, its grip handle moving with it.
		var shift := smoothstep(0.0, 1.0, door_share)
		var panel := hatch_rect
		if hatch.axis == "h":
			panel.position.x += hatch_rect.size.x * shift
		else:
			panel.position.y += hatch_rect.size.y * shift
		var covered := panel.intersection(hatch_rect)
		if covered.has_area():
			c.draw_rect(covered, Color("#2a3338"))
			c.draw_rect(covered, Color("#3d4a50"), false, 3.0)
			var grip := Rect2(panel.position + Vector2(6.0, 6.0), Vector2(8.0, panel.size.y - 12.0))
			if hatch.axis != "h":
				grip = Rect2(panel.position + Vector2(6.0, 6.0), Vector2(panel.size.x - 12.0, 8.0))
			grip = grip.intersection(covered)
			if grip.has_area():
				c.draw_rect(grip, Color("#66737a"))
		_hazard(c, Rect2(door_rect.position.x, door_rect.position.y - 6.0, door_rect.size.x, 6.0), 10.0)
	for crate: Dictionary in _resting_crates():
		_paint_crate(c, _crate_rect(crate.centre), _fill_of(crate.item))
	for carried: Dictionary in _carried_crates():
		_paint_crate(c, _crate_rect(carried.centre), _fill_of(carried.item))


func _fill_of(item: Dictionary) -> float:
	return float(item.get("quantity_kg", 0)) / maxf(1.0, float(item.get("capacity_kg", 1)))


## The container whose label is shown: the carried one, else the one on the drop zone within
## reach, else the one in the hold within reach. `item` is empty when there is none.
func label_target() -> Dictionary:
	if plan == null:
		return {}
	if carrying_container >= 0:
		var held := _cargo_by_id(carrying_container)
		if held.is_empty():
			held = _staged_by_id(carrying_container)
		return {"item": held, "centre": _carried_centre()} if not held.is_empty() else {}
	var staged := _staged_near()
	if staged >= 0 and staged < drop_zone.size():
		return {"item": drop_zone[staged], "centre": drop_zone_points()[staged]}
	var props: Array = plan.props.filter(
			func(prop: Dictionary) -> bool: return prop.get("interaction_id", "") == "cargo_container")
	var near := cargo_index_near()
	var in_slot := _cargo_in_slot(near)
	if near < props.size() and not in_slot.is_empty():
		return {"item": in_slot, "centre": props[near].rect.get_center()}
	return {}


func _paint_labels(c: CanvasItem) -> void:
	_paint_quest_markers(c)
	_paint_container_label(c)


## The person who offers the player a request, or awaits its parcel, stands out in the hall.
func _paint_quest_markers(c: CanvasItem) -> void:
	for at: Vector2 in quest_markers():
		var tip := at + Vector2(0, -40)
		var diamond := PackedVector2Array([tip + Vector2(0, -11), tip + Vector2(8, 0),
				tip + Vector2(0, 11), tip + Vector2(-8, 0)])
		c.draw_colored_polygon(diamond, HAZARD_OCHRE)
		diamond.append(diamond[0])
		c.draw_polyline(diamond, Color("#0b0f11"), 2.0, true)


## Where the persons to meet here for a request stand, in pixels of the deck.
func quest_markers() -> Array[Vector2]:
	var points: Array[Vector2] = []
	for quest: Dictionary in quests:
		if not _quest_met_here(quest) or _quest_refused(quest):
			continue
		var person: Avatar = quest_requesters.get(_quest_person_id(quest))
		if person != null and person.visible:
			points.append(person.position)
	return points


## The label card of the targeted container, above it (specs/noyau/mfd-cargo.md R2).
func _paint_container_label(c: CanvasItem) -> void:
	var target := label_target()
	if target.is_empty() or texts == null:
		return
	var lines := CargoPage.lines_of(texts, market, target.item)
	var font := ThemeDB.fallback_font
	var size := 15
	var width := 0.0
	for line in lines:
		width = maxf(width, font.get_string_size(line, HORIZONTAL_ALIGNMENT_LEFT, -1, size).x)
	var height := lines.size() * (size + 4.0) + 10.0
	var top_left: Vector2 = target.centre * PX - Vector2(width * 0.5 + 6.0,
			_crate_size_m().y * PX * 0.5 + height + 8.0)
	var card := Rect2(top_left, Vector2(width + 12.0, height))
	c.draw_rect(card, Color("#0b0f11", 0.88))
	c.draw_rect(card, Color(HAZARD_OCHRE, 0.9), false, 2.0)
	for index in lines.size():
		c.draw_string(font, card.position + Vector2(6.0, 5.0 + (index + 1) * (size + 4.0) - 4.0),
				lines[index], HORIZONTAL_ALIGNMENT_LEFT, -1, size, Color("#d7dfe3"))


## A container seen from above, as large as a hold slot: ribbed lid, reinforced corner castings,
## an accent band and a lamp whose fill bar shows how loaded it is.
func _paint_crate(c: CanvasItem, rect: Rect2, fill := 0.0) -> void:
	var steel := Color("#3b4a52")
	c.draw_rect(rect.grow(5.0), Color("#05090b", 0.45))
	c.draw_rect(rect, steel)
	var lid := rect.grow(-10.0)
	c.draw_rect(lid, Color("#52646d"))
	c.draw_rect(lid, Color("#2a363c"), false, 2.0)
	var along_x := rect.size.x >= rect.size.y
	var ribs := 6
	for step in range(1, ribs):
		var share := float(step) / ribs
		if along_x:
			var x := lid.position.x + lid.size.x * share
			c.draw_line(Vector2(x, lid.position.y + 3.0), Vector2(x, lid.end.y - 3.0), Color("#33424a"), 3.0)
			c.draw_line(Vector2(x + 3.0, lid.position.y + 3.0), Vector2(x + 3.0, lid.end.y - 3.0),
					Color("#6d818b", 0.6), 1.0)
		else:
			var y := lid.position.y + lid.size.y * share
			c.draw_line(Vector2(lid.position.x + 3.0, y), Vector2(lid.end.x - 3.0, y), Color("#33424a"), 3.0)
			c.draw_line(Vector2(lid.position.x + 3.0, y + 3.0), Vector2(lid.end.x - 3.0, y + 3.0),
					Color("#6d818b", 0.6), 1.0)
	# Accent band across the middle, in the same ochre as the slot corners.
	var band := Rect2(lid.position + lid.size * Vector2(0.38, 0.0) if along_x
			else lid.position + lid.size * Vector2(0.0, 0.38),
			Vector2(lid.size.x * 0.24, lid.size.y) if along_x else Vector2(lid.size.x, lid.size.y * 0.24))
	c.draw_rect(band, Color(HAZARD_OCHRE, 0.85))
	c.draw_rect(band, Color("#1c262b"), false, 2.0)
	# Corner castings.
	var cast := minf(rect.size.x, rect.size.y) * 0.2
	for corner in [rect.position, Vector2(rect.end.x - cast, rect.position.y),
			Vector2(rect.position.x, rect.end.y - cast), rect.end - Vector2(cast, cast)]:
		var block := Rect2(corner, Vector2(cast, cast))
		c.draw_rect(block, Color("#1c262b"))
		c.draw_rect(block, Color("#8d9ba2"), false, 2.0)
		c.draw_circle(block.get_center(), cast * 0.18, Color("#8d9ba2"))
	# Fill gauge along the long edge, and a calm status lamp.
	var gauge := Rect2(lid.position + Vector2(6.0, lid.size.y - 12.0), Vector2(lid.size.x * 0.3, 6.0)) \
			if along_x else Rect2(lid.position + Vector2(lid.size.x - 12.0, 6.0), Vector2(6.0, lid.size.y * 0.3))
	c.draw_rect(gauge, Color("#0f171a"))
	var filled := gauge
	if along_x:
		filled.size.x *= clampf(fill, 0.0, 1.0)
	else:
		filled.size.y *= clampf(fill, 0.0, 1.0)
	c.draw_rect(filled, Color("#38b6a6"))
	c.draw_circle(rect.position + Vector2(cast * 1.4, cast * 0.5), 4.0, Color("#38d66b"))
	c.draw_rect(rect, Color("#8d9ba2"), false, 2.0)


## A hold slot is a prop rectangle; a container fills it with the margin the slot plate leaves.
func _crate_size_m() -> Vector2:
	if plan != null:
		for prop: Dictionary in plan.props:
			if prop.get("interaction_id", "") == "cargo_container":
				return prop.rect.size + Vector2.ONE * (28.0 / PX)
	return Vector2(2.0, 1.4)


func _crate_rect(centre_m: Vector2) -> Rect2:
	var size := _crate_size_m() * PX
	return Rect2(centre_m * PX - size * 0.5, size)


## Where the carried container is held: in front of the character, along its heading.
func _carried_centre() -> Vector2:
	return _held_centre(position_m, facing_m)


func _held_centre(at: Vector2, facing: Vector2) -> Vector2:
	var size := _crate_size_m()
	var reach := absf(facing.x) * size.x * 0.5 + absf(facing.y) * size.y * 0.5
	return at + facing * (reach + 0.35)


## Whether a container held in front of `at`, towards `facing`, stands clear of walls and doors.
func _crate_fits(at: Vector2, facing: Vector2, navigation: DeckPlan, openness: Array) -> bool:
	var size := _crate_size_m()
	var centre := _held_centre(at, facing)
	var half := size * 0.5 - Vector2.ONE * 0.08
	for corner: Vector2 in [Vector2(-1, -1), Vector2(1, -1), Vector2(-1, 1), Vector2(1, 1),
			Vector2(0, -1), Vector2(0, 1), Vector2(-1, 0), Vector2(1, 0)]:
		if not navigation.is_free(centre + corner * half, openness):
			return false
	return true


func _staged_by_id(id: int) -> Dictionary:
	for item: Dictionary in drop_zone:
		if int(item.get("id", 0)) == id:
			return item
	return {}


## Whether the carried container still waits on the drop zone for the server to take it. A crate
## just set on a slot is only presumed there: until the server answers it is in no one's hands and
## cannot be placed a second time (the second placement would be refused and the crate would jump).
func _carrying_staged() -> bool:
	return carrying_container >= 0 and not _presumed.has(carrying_container) \
			and _cargo_by_id(carrying_container).is_empty() \
			and not _staged_by_id(carrying_container).is_empty()


## Index in the drop zone of the container the character can take, or -1.
func _staged_near() -> int:
	var points := drop_zone_points()
	var best := -1
	var best_distance := CONSOLE_REACH
	var size := _crate_size_m()
	for index in points.size():
		# A crate set on a slot, not yet confirmed, is no longer on the apron.
		# Nor is a crate the hold already holds, whatever an older view still says of the apron.
		if index < drop_zone.size():
			var staged_id := int(drop_zone[index].get("id", 0))
			if _presumed.has(staged_id) or not _cargo_by_id(staged_id).is_empty() \
					or _held_by_other(staged_id) \
					or not _staging.takeable(staged_id):
				continue
		# Reach is measured from the visible edge of the crate, not from its centre. Otherwise the
		# long side can be under one metre from the character while E still offers nothing.
		var rect := Rect2(points[index] - size * 0.5, size)
		var apart := position_m.clamp(rect.position, rect.end).distance_to(position_m)
		if apart < best_distance:
			best_distance = apart
			best = index
	return best


## Number (1-based, as drawn) of the free hold slot the carried container is held over, or 0.
func _free_slot_near() -> int:
	if plan == null:
		return 0
	var number := 0
	var reach := _crate_size_m().length() * 0.5 + 0.4
	for prop: Dictionary in plan.props:
		if prop.get("interaction_id", "") != "cargo_container":
			continue
		number += 1
		var taken := false
		for item: Dictionary in cargo:
			if int(item.get("slot", 0)) == number:
				taken = true
		if not taken and prop.rect.get_center().distance_to(_carried_centre()) < reach:
			return number
	return 0


## Direction away from the hold through a cargo hatch, so the ramp unfolds outside the hull.
func _hatch_outward(hatch: Dictionary) -> Vector2:
	var outward := Vector2.ZERO
	for piece: Dictionary in plan.pieces:
		if piece.piece == hatch.piece:
			outward = (hatch.rect.get_center() - piece.rect.get_center())
	if hatch.axis == "h":
		return Vector2(0.0, signf(outward.y) if outward.y != 0.0 else 1.0)
	return Vector2(signf(outward.x) if outward.x != 0.0 else 1.0, 0.0)


## The ground at the foot of the first cargo ramp, computed again when the plan or its hatch changes;
## null without a cargo hatch.
func _loading_ground() -> LoadingGround:
	if plan == null:
		return null
	var key := [plan.get_instance_id(), plan.hatches.size(), plan.props.size(), plan.pieces.size(),
			cargo_piece]
	if key == _ground_key:
		return _staging.ground
	_ground_key = key
	var hatches := _cargo_hatches()
	if hatches.is_empty():
		_staging.take_ground(null)
		return null
	var solids: Array[Rect2] = []
	for piece: Dictionary in plan.pieces:
		solids.append(piece.rect)
	_staging.take_ground(LoadingGround.new(hatches[0].rect, _hatch_outward(hatches[0]),
			RAMP_LENGTH_M, _crate_size_m(), _slot_count(), solids))
	return _staging.ground


func _slot_count() -> int:
	return plan.props.filter(func(prop: Dictionary) -> bool:
		return prop.get("interaction_id", "") == "cargo_container").size()


## Where the drop zone containers stand, in metres: one point per container received (CT-T13),
## each keeping its place as long as it is there.
func drop_zone_points() -> Array[Vector2]:
	var points: Array[Vector2] = []
	if drop_zone.is_empty() or _loading_ground() == null:
		return points
	for item: Dictionary in drop_zone:
		points.append(_staging.spot(int(item.get("id", 0))))
	return points


## The containers that rest on the ground, as {"item", "centre"}: those of the drop zone that are
## neither carried, loaded, nor on the carrier, and those it has not fetched yet.
func _resting_crates() -> Array[Dictionary]:
	var found: Array[Dictionary] = []
	if _loading_ground() == null:
		return found
	for item: Dictionary in drop_zone:
		var id := int(item.get("id", 0))
		if id != carrying_container and not _presumed.has(id) and _cargo_by_id(id).is_empty() \
				and not _held_by_other(id) and _staging.on_ground(id):
			found.append({"item": item, "centre": _staging.spot(id)})
	if _carrier != null:
		for job in _carrier.resting():
			if _staged_by_id(job.id).is_empty():
				found.append({"item": job.item, "centre": job.at})
	return found


## Tells the staging what the last view holds, so that the carrier brings and fetches containers.
func _follow_staging() -> void:
	if not docked or _loading_ground() == null:
		return
	var held := {}
	for item: Dictionary in cargo:
		held[int(item.get("id", 0))] = true
	for id: int in _presumed:
		held[id] = true
	for task: Dictionary in handling:
		held[int(task.get("container", -1))] = true
	if carrying_container >= 0:
		held[carrying_container] = true
	if other_players != null:
		for hands: Dictionary in other_players.loaded():
			held[hands.container] = true
	_staging.follow(drop_zone, held, _is_collected)


## A container the station has received for good: at its destination or emptied, once the server
## has confirmed it. The others stay at hand, whoever unloaded them.
func _is_collected(item: Dictionary) -> bool:
	if int(_presumed_delivery.get("id", -1)) == int(item.get("id", 0)) \
			and not bool(_presumed_delivery.confirmed):
		return false
	return not dock_name.is_empty() and str(item.get("destination", "")) == dock_name \
			or int(item.get("quantity_kg", 0)) <= 0


## The same expanding ring marks interactive objects and corpses with a uniform to take.
func _paint_interaction(c: CanvasItem) -> void:
	if plan == null or state != "aboard":
		return
	if _floor_visible():
		for item: Dictionary in _floor_items:
			_draw_floor_item(c, item)
	if frozen or outside or cuffed:
		return
	if _shown_interaction.has("point"):
		_draw_interaction_ring(c, _shown_interaction.point * PX)


## The listed floor is the one shown: the server room's, or the port module the character is
## reported in.
func _floor_visible() -> bool:
	if _floor_module < 0:
		return shown_room == server_room
	return _port_module_of(shown_room) == _floor_module


## Where the world will lay an item put down now: the server room, or a port module once the
## character's presence there is reported.
func _can_put_down() -> bool:
	if shown_room == server_room:
		return true
	var module := _port_module_of(shown_room)
	return module >= 0 and bool(_last_port_presence.get("present", false)) \
			and int(_last_port_presence.get("module", -1)) == module


## The module id of a port room `port_<module>_<piece>`, or -1 for any other room.
func _port_module_of(room: String) -> int:
	var parts := room.split("_")
	if parts.size() != 3 or parts[0] != "port" or not parts[1].is_valid_int():
		return -1
	return int(parts[1])


## What the shops called `shop` sell in this port, as the server listed it.
func _shop_offers(shop: String) -> Array:
	return _port_offers.filter(func(entry: Dictionary) -> bool: return str(entry.shop) == shop)


## The vessels a shop called `shop` sells: only a shipyard has any.
func _vessels_sold_in(shop: String) -> Array:
	return _vessel_offers.filter(func(entry: Dictionary) -> bool: return str(entry.shop) == shop)


## The parts a shop called `shop` can fit to our vessel now: none while it works on it.
func _parts_sold_in(shop: String) -> Array:
	if _fitting_left_ms > 0.0:
		return []
	return _equipment_offers.filter(func(entry: Dictionary) -> bool: return str(entry.shop) == shop)


func _hours(world_ms: float) -> String:
	var minutes := ceili(world_ms / 60000.0)
	@warning_ignore("integer_division")
	return texts.text("client.shipyard.hours", {
		"hours": minutes / 60, "minutes": "%02d" % (minutes % 60)})


## The vessel the character commands, when it owns it and it lies at this port; else empty.
func _commanded_vessel() -> Dictionary:
	for owned: Dictionary in _owned_vessels:
		if bool(owned.commanded):
			return owned
	return {}


func _vessels_left_docked() -> Array:
	return _owned_vessels.filter(func(owned: Dictionary) -> bool: return not bool(owned.commanded))


## The price left once the vessel handed over has paid half of what its class sells for new; 0
## when the shipyard does not sell that class, or when it is worth more than the new vessel.
func _price_with_trade_in(price: int, handed_over: Dictionary) -> int:
	for sold: Dictionary in _vessel_offers:
		if str(sold.vessel_class) == str(handed_over.get("vessel_class", "")):
			@warning_ignore("integer_division")
			return maxi(price - int(sold.price_credits) / 2, 0)
	return 0


func _choose_vessel(digit: int) -> void:
	var offers := _vessels_sold_in(_shop_shown)
	var docked_here := _vessels_left_docked()
	order_menu = ""
	if digit < 1 or _shop_pending:
		return
	if digit <= offers.size():
		_vessel_offer = offers[digit - 1]
		order_menu = "shipyard_deal"
	elif digit <= offers.size() + docked_here.size():
		_shop_pending = true
		vessel_command_requested.emit(_port_module_of(shown_room),
				int(docked_here[digit - offers.size() - 1].vessel))
	elif digit == offers.size() + docked_here.size() + 1 \
			and not _parts_sold_in(_shop_shown).is_empty():
		order_menu = "shipyard_parts"
		_page_from = 0


func _shipyard_lines() -> PackedStringArray:
	var listed := PackedStringArray([texts.text("client.shipyard.title")])
	for sold: Dictionary in _vessels_sold_in(_shop_shown):
		listed.append("%d : %s" % [listed.size(), texts.text("client.shipyard.offer", {
			"vessel_class": texts.text(str(sold.vessel_class)),
			"role": texts.text(str(sold.vessel_class) + ".role"),
			"length": int(sold.length_m), "price": int(sold.price_credits)})])
	for owned: Dictionary in _vessels_left_docked():
		listed.append("%d : %s" % [listed.size(), texts.text("client.shipyard.command", {
			"name": str(owned.name), "vessel_class": texts.text(str(owned.vessel_class)),
			"dock": int(owned.dock)})])
	if _fitting_left_ms > 0.0:
		listed.append(texts.text("client.shipyard.fitting", {"left": _hours(_fitting_left_ms)}))
	elif not _parts_sold_in(_shop_shown).is_empty():
		listed.append("%d : %s" % [listed.size(), texts.text("client.shipyard.improve", {
			"name": str(_commanded_vessel().get("name", ""))})])
	listed.append(texts.text("client.aboard.order_cancel"))
	return listed


func _parts_lines() -> PackedStringArray:
	var parts := PackedStringArray()
	for sold: Dictionary in _parts_sold_in(_shop_shown):
		var changes := PackedStringArray()
		for change: Dictionary in sold.changes:
			changes.append(texts.text("client.shipyard.change", {
				"property": texts.text(str(change.designation)), "before": int(change.before),
				"after": int(change.after), "unit": texts.text("client." + str(change.unit))}))
			if change.designation == "property.cannon_rate":
				var grade := Combat.lock_grade(float(change.after))
				changes.append(texts.text("client.shipyard.lock", {
					"seconds": String.num(grade.acquire_s, 1).replace(".", ","),
					"spread": String.num(grade.spread_deg, 1).replace(".", ",")}))
		var named := texts.text(str(sold.designation))
		if int(sold.parts) > 1:
			named = texts.text("client.shipyard.several", {"parts": int(sold.parts), "name": named})
		parts.append(texts.text("client.shipyard.part", {
			"name": named, "changes": ", ".join(changes), "price": int(sold.price_credits),
			"delay": _hours(float(sold.fitting_ms))}))
	var listed := PackedStringArray([texts.text("client.shipyard.parts")])
	listed.append_array(_page_lines(parts))
	listed.append(texts.text("client.aboard.order_cancel"))
	return listed


func _vessel_deal_lines() -> PackedStringArray:
	var price := int(_vessel_offer.price_credits)
	var lines := PackedStringArray([
		texts.text("client.shipyard.deal", {
			"vessel_class": texts.text(str(_vessel_offer.vessel_class))}),
		"1 : " + texts.text("client.shipyard.buy", {"price": price})])
	var handed_over := _commanded_vessel()
	var left := _price_with_trade_in(price, handed_over)
	if left > 0:
		lines.append("2 : " + texts.text("client.shipyard.trade_in", {
			"price": left, "name": str(handed_over.name)}))
	lines.append(texts.text("client.aboard.order_cancel"))
	return lines


## The answer to a vessel bought, or taken command of, at the shipyard.
func vessel_shop_result(answer: Dictionary, bought: bool) -> void:
	_shop_pending = false
	if answer.get("outcome") != "accepted":
		show_action_refusal(answer)
		return
	notice = texts.text("client.shipyard.bought" if bought else "client.shipyard.commanded")
	_show_state()


## The answer to the parts ordered at the shipyard.
func equipment_shop_result(answer: Dictionary) -> void:
	_shop_pending = false
	if answer.get("outcome") != "accepted":
		show_action_refusal(answer)
		return
	notice = texts.text("client.shipyard.fitting_started")
	_show_state()


## The shop whose counter is `prop`, or "" when it is no counter or its shop sells nothing. A
## market place holds several shops, each with the counter of its rank.
func _shop_of(prop: Dictionary) -> String:
	if _port_offers.is_empty() and _vessel_offers.is_empty() \
			or not str(prop.get("kind", "")) in ["counter", "service_counter"]:
		return ""
	var id := _port_module_of(str(prop.get("piece", "")))
	for module: Dictionary in _port_layout.get("modules", []):
		if int(module.id) != id:
			continue
		var shop := str(module.get("function", ""))
		var places: Array = module.get("places", [])
		if not places.is_empty():
			var rank := str(prop.get("service_id", "")).trim_prefix("hall_counter_")
			if not rank.is_valid_int() or int(rank) >= places.size():
				return ""
			shop = str(places[int(rank)])
		return "" if _shop_offers(shop).is_empty() and _vessels_sold_in(shop).is_empty() else shop
	return ""


## Where the item `item` lies on the floor of the character's room, in metres.
func floor_point(item: int) -> Vector2:
	if _floor_points.has(item):
		return _floor_points[item]
	var index := 0
	for listed: Dictionary in _floor_items:
		if int(listed.get("item", 0)) == item:
			break
		index += 1
	return plan.centre_of(shown_room if _floor_visible() else server_room) \
			+ Vector2(float(index % 3 - 1), float(index / 3)) * FLOOR_ITEM_SIZE_M * 1.5


## The icon of a personal item's sprite, loaded the first time only; null without an image.
func item_icon(sprite: String) -> Texture2D:
	if not _item_icons.has(sprite):
		var path := "res://assets/personal_items/%s.png" % sprite
		_item_icons[sprite] = load(path) as Texture2D \
				if not sprite.is_empty() and ResourceLoader.exists(path) else null
	return _item_icons[sprite]


func _draw_floor_item(c: CanvasItem, item: Dictionary) -> void:
	var centre := floor_point(int(item.get("item", 0))) * PX
	var side := FLOOR_ITEM_SIZE_M * PX
	var box := Rect2(centre - Vector2(side, side) * 0.5, Vector2(side, side))
	var icon := item_icon(str(item.get("sprite", "")))
	if icon != null:
		c.draw_texture_rect(icon, box, false)
	else:
		c.draw_rect(box, Color("30434c"))
		c.draw_rect(box, Color("73b7ad"), false, 2.0)


func _draw_interaction_ring(c: CanvasItem, centre: Vector2) -> void:
	var pulse := (sin(_interaction_time * TAU * 1.8) + 1.0) * 0.5
	var radius := PX * lerpf(0.24, 0.52, pulse)
	var alpha := lerpf(0.68, 0.08, pulse)
	c.draw_circle(centre, radius, Color(0.35, 0.9, 1.0, alpha * 0.18))
	c.draw_arc(centre, radius, 0.0, TAU, 40,
			Color(0.55, 1.0, 1.0, alpha), 3.0, true)


func _update_hatch_state() -> void:
	if _drawing == null or plan == null:
		return
	var open := {}
	var airlock := _airlock_hatch() if _airlock_door != null else {}
	var station_connected: bool = bool(plan.piece_at(position_m).get("local_only", false))
	for index in plan.hatches.size():
		var hatch: Dictionary = plan.hatches[index]
		var near: bool = hatch.rect.get_center().distance_to(position_m) < DOOR_REACH
		var allowed: bool = hatch.piece != cargo_piece_name() or carrying_container >= 0 or near
		var ramp_ready: bool = hatch.piece != cargo_piece_name() or ramp == 2
		open[index] = docked and allowed and ramp_ready \
				and (near or station_connected or (outside and hatch.piece != cargo_piece_name()))
		if hatch == airlock:
			open[index] = docked and _airlock_door.openness > 0.0
	plan.hatch_open = open
	_drawing.set_hatches_open(open)


# ---------------------------------------------------------------- texts

## What the player can spend, as written in the band.
func show_balance(amount: String) -> void:
	_band.balance = amount


## The keys that serve now, besides those of the object at hand.
func _band_keys(actions: Array) -> Array[Dictionary]:
	var keys: Array[Dictionary] = [_band_key("client.band.key_tab", "client.band.datapad")]
	if order_menu.is_empty() and _hands_free_for_pistol():
		if pistol_drawn:
			keys.append(_band_key("client.band.key_space", "client.band.fire"))
			keys.append(_band_key("client.band.key_pistol", "client.band.holster"))
			var ammo := "client.band.ammo"
			if pistol_reload_left > 0.0:
				ammo = "client.band.reloading"
			elif pistol_loaded == 0 and pistol_reserve == 0:
				ammo = "client.band.empty"
			keys.append(_band_key("client.band.key_reload", ammo,
					{"loaded": pistol_loaded, "reserve": pistol_reserve}))
		elif item_allowing(_hand_items, "shoot") != 0:
			keys.append(_band_key("client.band.key_pistol", "client.band.pistol"))
	if not actions.is_empty():
		keys.append(_band_key("client.band.key_wheel", "client.band.actions"))
	return keys


func _band_key(key: String, label: String, params := {}) -> Dictionary:
	return {"key": texts.text(key), "label": texts.text(label, params)}


## Shows what the keys do beside the object concerned, or beside the character.
func _place_prompt() -> void:
	if not _prompt.visible:
		return
	var point := position_m
	if order_menu.is_empty():
		var concerned: Vector2 = _shown_interaction.get("point", position_m)
		if concerned.is_finite():
			point = concerned
	var area := Rect2(Vector2.ONE * 10.0, Vector2(size.x - 20.0, _band.covered().position.y - 20.0))
	_prompt.place_beside(_viewport.get_canvas_transform() * (point * PX), area)


func _show_state() -> void:
	_status.visible = state != "aboard"
	_place.visible = state == "aboard"
	_prompt.visible = state == "aboard"
	_band.visible = state == "aboard"
	match state:
		"waiting":
			_status.text = texts.text("client.aboard.waiting")
		"ashore":
			_status.text = texts.text("client.aboard.ashore")
		"ended":
			_status.visible = true
			_status.position.y = 84
			_status.text = texts.text("client.aboard.feed_ended")
	_shown_interaction = {}
	if state != "aboard" and state != "ended":
		return
	var lines := PackedStringArray([room_name(shown_room).to_upper()])
	if not notice.is_empty():
		lines.append(notice)
	if _police_verdict_left > 0.0:
		lines.append(_police_verdict)
	elif _port_closed_ms > 0.0 and docked:
		lines.append(texts.text("client.police.port_closed", {"left": _hours(_port_closed_ms)}))
	else:
		for entry: Dictionary in wanted:
			if bool(entry.get("here", false)):
				lines.append(texts.text("client.police.wanted_here", _wanted_values(entry)))
	if dead:
		lines.append(texts.text("client.aboard.dead"))
	elif cuffed:
		lines.append(texts.text("police.handcuffed"))
	elif bool(_police_status.get("addressed_to_me", false)) \
			and not bool(_police_status.get("closed", false)):
		if bool(_police_status.get("fired", false)):
			lines.append(texts.text("client.aboard.police_fired"))
		elif int(_police_status.get("warnings", 0)) > 0:
			lines.append(texts.text("client.aboard.police_warning", {
				"number": int(_police_status.warnings)}))
	if _police_status.get("observed") != null and shown_room == str(_police_status.get("room", "")):
		lines.append(texts.text("client.aboard.police_report", {
			"count": int(_police_status.observed)}))
	if cuffed:
		if bool(_police_status.get("detained", false)) and _police_status.get("bail_amount") != null:
			lines.append(texts.text("client.police.bail_hint", {"amount": Amounts.credit(
				int(_police_status.bail_amount), int(_police_status.get("bail_decimals", 0)))}))
		else:
			lines.append(texts.text("client.police.escorting" \
					if _police_status.get("escort_post") != null \
					else "client.police.escorting_out"))
		_place.text = "\n".join(lines)
		_band.keys = _band_keys([])
		_prompt.text = ""
		_prompt.visible = false
		return
	var actions := actions_near()
	_shown_interaction = _default_action(actions)
	_band.keys = _band_keys(actions if order_menu.is_empty() else [])
	_place.text = "\n".join(lines)
	# One line per key: what E does here on the first, what F does on the second. An open order
	# menu replaces both.
	var shown := PackedStringArray()
	if not order_menu.is_empty():
		shown = _order_lines()
	else:
		if not _shown_interaction.is_empty():
			var line := _interaction_line(_shown_interaction)
			if _shown_interaction.has("refused"):
				line += " — " + texts.text(str(_shown_interaction.refused))
			shown.append(line)
		var near_member := listener()
		if not near_member.is_empty():
			shown.append(texts.text("client.aboard.order_prompt", {"name": near_member}))
	_prompt.text = "\n".join(shown)
	_prompt.visible = _prompt.visible and not _radial_open


## The line that names what E does with `interaction`, empty when it takes no key.
func _interaction_line(interaction: Dictionary) -> String:
	match str(interaction.get("action", "")):
		"screen":
			return _interaction_text(interaction)
		"items":
			return texts.text("client.actions.items")
		"cargo":
			return texts.text("client.aboard.use_cargo")
		"ramp_button":
			return texts.text("client.cargo.ramp_close" if _ramp_wanted()
					else "client.cargo.ramp_open").replace("R :", "E :")
		"cargo_door":
			var ramp_key := "client.cargo.ramp_close" if _ramp_wanted() \
					else "client.cargo.ramp_open"
			return texts.text("client.cargo.open_door") + "\n" + texts.text(ramp_key)
		"delivery":
			return texts.text("client.cargo.deliver")
		"pickup":
			return texts.text("client.cargo.pickup")
		"release":
			return texts.text("client.cargo.release")
		"place":
			return texts.text("client.cargo.place", {"slot": int(interaction.get("slot", 0))})
		"airlock_door":
			return texts.text("client.aboard.airlock_door.close" if interaction.open \
					else "client.aboard.airlock_door.open")
		"port_lift":
			return texts.text("client.port.use_lift")
		"private_door":
			return texts.text("client.aboard.private_door.close" if interaction.open \
					else "client.aboard.private_door.open")
		"intercom":
			return texts.text("client.interaction.intercom")
		"personal_storage":
			return texts.text("client.aboard.use_object")
		"shop_order":
			if not _vessels_sold_in(str(interaction.shop)).is_empty():
				return texts.text("client.shipyard.consult")
			return texts.text("client.shop.order", {"shop": str(interaction.shop)})
		"hunts":
			return texts.text("client.police.consult")
		"canteen_order":
			return texts.text("client.canteen.order")
		"canteen_return":
			return texts.text("client.canteen.return")
		"canteen_sit":
			return texts.text("client.canteen.sit")
		"clinic_wait":
			return texts.text("client.clinic.wait")
		"clinic_lie":
			if _clinic_price() > 0:
				return texts.text("client.clinic.lie_paid", {"price": _clinic_price()})
			return texts.text("client.clinic.lie")
		"galley":
			return texts.text("client.interaction.galley")
		"sit":
			return texts.text("client.interaction.seat")
		"sleep":
			return texts.text("client.interaction.berth")
		"stand":
			if not _lying.is_empty():
				return texts.text("client.needs.wake")
			if _port_passers != null and str(_port_passers.clinic_player_state().get("phase", "")) == "player_follow":
				return texts.text("client.clinic.called")
			return texts.text("client.aboard.stand")
		"take_uniform":
			return texts.text("client.actions.take_uniform", {"faction": interaction.faction})
		"take_item":
			return texts.text("client.actions.take", {"item": texts.text(interaction.designation)})
		"drop_item":
			return texts.text("client.actions.drop", {"item": texts.text(interaction.designation)})
		"give_item":
			return texts.text("client.actions.give", {
					"item": texts.text(interaction.designation), "name": interaction.name})
		"crew_accept", "crew_decline":
			return texts.text("client.actions." + str(interaction.action), {
					"captain": interaction.captain, "vessel": interaction.vessel})
		"crew_invite", "crew_dismiss":
			return texts.text("client.actions." + str(interaction.action),
					{"name": interaction.name})
		"crew_leave":
			return texts.text("client.actions.crew_leave")
		"wear":
			if int(interaction.uniform) == 0:
				return texts.text("client.actions.civilian")
			return texts.text("client.actions.wear", {"faction": interaction.faction})
	return ""


## The translated name of a room, from the label template of its genre in the settings.
func room_name(room: String) -> String:
	if plan == null:
		return ""
	if not _port_layout.is_empty() and room == "port_%d_room" % PortPlan.public_hall(_port_layout):
		return texts.text("client.port_info.sign_hall")
	var parts := room.split("_")
	if parts.size() == 3 and parts[0] == "port" and parts[2] == "room":
		for module: Dictionary in _port_layout.get("modules", []):
			if int(module.id) == int(parts[1]) and not str(module.get("function", "")).is_empty():
				return str(module.function).capitalize()
	var piece := plan.piece_named(room)
	if piece.is_empty():
		return ""
	var look: Dictionary = piece.look
	var template := str(look.get("label", _settings.get("default", {}).get("label", "")))
	var field := template.get_slice("{", 1).get_slice("}", 0) if template.contains("{") else ""
	if not field.is_empty() and str(piece.get(field, "")).is_empty():
		return texts.text(str(look.get("label_empty", "")))
	return texts.text(template.replace("{" + field + "}", str(piece.get(field, ""))))


## The answer to an order placed at a shop counter; the item itself waits in the inventory.
func shop_item_result(answer: Dictionary) -> void:
	_shop_pending = false
	if answer.get("outcome") != "accepted":
		show_action_refusal(answer)
		return
	notice = texts.text("client.shop.bought")
	_show_state()


func _clinic_price() -> int:
	return int(_port_layout.get("clinic_price_credits", 0))


## The care itself goes on whatever the answer: only a refused payment is worth a word.
func clinic_care_result(answer: Dictionary) -> void:
	if answer.get("outcome") != "accepted":
		show_action_refusal(answer)


## Only the network owner can confirm a paid order; the view never edits the balance.
func canteen_meal_result(answer: Dictionary) -> void:
	if not _meal_pending:
		return
	_meal_pending = false
	if answer.get("outcome") != "accepted":
		show_action_refusal(answer)
		return
	holding = "meal"
	_paid_meal = true
	_holding_room = _meal_order_room
	_holding_left = float(_settings.galley.consume_s)
	if avatar != null:
		avatar.carrying = true
		avatar.tray_food = 1.0
	_show_state()


func _sit_canteen(key: String) -> void:
	if _port_passers == null or avatar == null:
		return
	var seat: Dictionary = _port_passers.reserve_player_seat(shown_room, key)
	if seat.is_empty():
		return
	_dining_seat = seat
	position_m = seat.sitting
	facing_m = seat.facing
	sitting = true
	avatar.position = position_m * PX
	avatar.rotation = facing_m.angle() + PI * 0.5
	avatar.facing = facing_m
	avatar.seated = true
	avatar.meal_tray_offset = (Vector2(seat.tray) * PX - avatar.position).rotated(-avatar.rotation)
