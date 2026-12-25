extends RefCounted
## DATA LINK: the vessels of the other players within reach, how far they are and what they do. A
## vessel in space can be joined; once alongside, the one that joined can give the other fuel
## (docs/decisions/2026-12-24-equipage-de-joueurs.md). Below, the tanker that can be called in
## flight: what it brings, when and for how much, then its approach and the filling
## (specs/noyau/service-de-depannage.md, section 3.11).

const PlanPage := preload("res://pilot/mfd/plan_page.gd")
const NavPage := preload("res://pilot/mfd/nav_page.gd")
const Amounts := preload("res://scripts/amounts.gd")
## The list shows this many vessels at once and scrolls with the choice.
const LISTED := 6


static func subs(_screen: Control) -> Array:
	return ["links", "refuel"]


static func paint(screen: Control) -> void:
	if screen.sub() == "refuel":
		_paint_refuel(screen)
	else:
		_paint_links(screen)
	PlanPage.paint_answer(screen)


static func _paint_links(screen: Control) -> void:
	var links := found(screen)
	screen.title(screen.t("data.link_title", {"n": links.size()}))
	if links.is_empty():
		screen.text(12, screen.TOP, screen.t("data.link_no_targets"), screen.LABEL)
		return
	var at := chosen_index(screen)
	var first := clampi(at - LISTED / 2, 0, maxi(links.size() - LISTED, 0))
	var y: float = screen.TOP
	for each in range(first, mini(first + LISTED, links.size())):
		y = screen.choice(y, str(links[each].name),
				NavPage.distance(screen, float(links[each].distance_m)), each == at)
	y += 16.0
	var link: Dictionary = links[at]
	y = screen.row(y, screen.t("data.state"), screen.t("data.status." + str(link.status)))
	y = screen.row(y, screen.t("data.fuel"), screen.t("unit.kg_value", {"v": int(link.fuel_kg)}))
	y = screen.row(y, screen.t("data.room"), screen.t("unit.kg_value", {"v": int(link.room_kg)}))
	if can_give(screen):
		screen.row(y, screen.t("data.gift"), screen.t("unit.kg_value", {"v": gift_kg(screen)}),
				screen.YELLOW)


static func _paint_refuel(screen: Control) -> void:
	var tanker := refuel(screen)
	screen.title(screen.t("data.refuel.title"))
	if tanker.is_empty():
		screen.row(screen.TOP, screen.t("data.refuel.tanker"), screen.t("data.refuel.none"))
		return
	var left: String = screen.span(maxf(float(tanker.get("ends_ms", 0)) - screen.time_ms(), 0.0)) \
			if tanker.has("ends_ms") else screen.t("data.refuel.unknown")
	var y: float = screen.TOP
	if not str(tanker.get("name", "")).is_empty():
		y = screen.row(y, screen.t("data.refuel.tanker"), str(tanker.name))
	y = screen.row(y, screen.t("data.state"), screen.t("data.refuel." + str(tanker.status)))
	y = screen.row(y, screen.t("data.refuel.done" if tanker.status == "filling"
			else "data.refuel.arrival"), left)
	if tanker.status != "offered":
		return
	y = screen.row(y, screen.t("data.refuel.quantity"), screen.t("unit.kg_value",
			{"v": int(tanker.fuel_kg)}))
	y = screen.row(y, screen.t("data.refuel.price"), Amounts.credit(int(tanker.price),
			int(tanker.price_decimals)))
	if screen.refuel_armed:
		y = screen.row(y + 16.0, screen.t("data.refuel.engines"), screen.t("data.refuel.cut"),
				screen.YELLOW)
		screen.row(y, screen.t("data.refuel.cancel"), screen.t("data.refuel.impossible"),
				screen.YELLOW)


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
	return chosen(screen).get("status") in ["adrift", "underway", "joining", "circling"] \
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
