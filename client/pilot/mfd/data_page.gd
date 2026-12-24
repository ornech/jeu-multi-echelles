extends RefCounted
## DATA LINK: the vessels of the other players within reach, how far they are and what they do. A
## vessel adrift can be joined; once alongside, the one that joined can give the other fuel
## (docs/decisions/2026-12-24-equipage-de-joueurs.md). Below, the tanker that can be called in
## flight: what it brings, when and for how much, then its approach and the filling
## (specs/noyau/service-de-depannage.md, section 3.11).

const PlanPage := preload("res://pilot/mfd/plan_page.gd")
const NavPage := preload("res://pilot/mfd/nav_page.gd")
const Amounts := preload("res://scripts/amounts.gd")
const TOP := 96.0
## Where the tanker is written, below the list.
const REFUEL_TOP := 400.0


static func paint(screen: Control) -> void:
	screen.text(8, 62, screen.t("data.link_title"), screen.GREEN)
	var links := found(screen)
	if links.is_empty():
		screen.text(8, TOP, screen.t("data.link_no_targets"), screen.GREY_DIM)
	var at := chosen_index(screen)
	var y := TOP
	for each in links.size():
		var link: Dictionary = links[each]
		var colour: Color = screen.YELLOW if each == at else screen.GREEN
		screen.text(8, y, ("▶ " if each == at else "  ") + str(link.name), colour)
		screen.right(screen.SIDE - 8, y, NavPage.distance(screen, float(link.distance_m)), colour)
		screen.text(28, y + screen.LINE, screen.t("data.status." + str(link.status)),
				colour.darkened(0.3))
		screen.right(screen.SIDE - 8, y + screen.LINE, screen.t("data.fuel",
				{"v": int(link.fuel_kg), "room": int(link.room_kg)}), colour.darkened(0.3))
		y += screen.LINE * 2.0 + 8.0
	if can_give(screen):
		screen.text(8, y + 16, screen.t("data.gift", {"v": gift_kg(screen)}), screen.GREEN)
	_paint_refuel(screen)
	PlanPage.paint_answer(screen)


static func _paint_refuel(screen: Control) -> void:
	var tanker := refuel(screen)
	screen.text(8, REFUEL_TOP, screen.t("data.refuel.title"), screen.GREEN)
	var y: float = REFUEL_TOP + screen.LINE * 1.5
	if tanker.is_empty():
		screen.text(8, y, screen.t("data.refuel.none"), screen.GREY_DIM)
		return
	var left: String = screen.span(maxf(float(tanker.get("ends_ms", 0)) - screen.time_ms(), 0.0)) \
			if tanker.has("ends_ms") else screen.t("data.refuel.unknown")
	screen.text(8, y, screen.t("data.refuel." + str(tanker.status),
			{"name": tanker.get("name", ""), "time": left}), screen.GREEN)
	if tanker.status != "offered":
		return
	screen.text(8, y + screen.LINE, screen.t("data.refuel.price", {"v": int(tanker.fuel_kg),
			"price": Amounts.credit(int(tanker.price), int(tanker.price_decimals))}), screen.GREEN)
	if screen.refuel_armed:
		screen.text(8, y + screen.LINE * 2.5, screen.t("data.refuel.warning"), screen.YELLOW)


## The tanker that can come, comes or is alongside; empty when none can.
static func refuel(screen: Control) -> Dictionary:
	return screen.vessel().get("refuel", {})


static func found(screen: Control) -> Array:
	return screen.vessel().get("links", [])


## The vessel chosen, or the nearest; -1 without any.
static func chosen_index(screen: Control) -> int:
	var links := found(screen)
	for at in links.size():
		if links[at].registration == screen.linked:
			return at
	return mini(0, links.size() - 1)


static func chosen(screen: Control) -> Dictionary:
	var at := chosen_index(screen)
	return found(screen)[at] if at >= 0 else {}


static func can_join(screen: Control) -> bool:
	return chosen(screen).get("status") == "adrift" \
			and screen.sky.operational(screen.subject).get("flight", {}).is_empty() \
			and PlanPage.acceleration(screen) > 0


static func can_give(screen: Control) -> bool:
	return chosen(screen).get("status") == "alongside" and gift_kg(screen) > 0


## The share of its own tank the pilot chose to give, within what it holds and what the other can
## take, in kg.
static func gift_kg(screen: Control) -> int:
	var shares: Array = screen.settings.get("fuel_gift_shares_pct", [])
	if shares.is_empty():
		return 0
	var vessel: Dictionary = screen.vessel()
	var wanted := int(vessel.get("tank_capacity_kg", 0)) * int(shares[screen.gift_at % shares.size()]) / 100
	return mini(wanted, mini(int(vessel.get("fuel_kg", 0)), int(chosen(screen).get("room_kg", 0))))
