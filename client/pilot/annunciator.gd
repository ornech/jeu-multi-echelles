extends RefCounted
## What the alert strip of the MFDs shows (specs/noyau/radar-mfd.md, 3.5): one thing at a time, the
## most pressing, as names of parameters and their values, never as a sentence.

const Figures := preload("res://pilot/figures.gd")
const RadarPanel := preload("res://panels/radar_panel.gd")
const Combat := preload("res://pilot/combat.gd")
const Amounts := preload("res://scripts/amounts.gd")
const Alarms := preload("res://pilot/alarms.gd")
const SYSTEMS: Array[String] = ["propulsion", "turret", "radar"]
## An outcome that leaves the vessel wanted by the State whose navy it met.
const WANTED: Array[String] = [Combat.REPELLED, Combat.ESCAPED]

var texts: RefCounted
var combat: Combat
var radar: RadarPanel


func _init(catalogue: RefCounted) -> void:
	texts = catalogue


## The level of alert, 0 to 3, the cells to show, each [name, value], and whether they only tell
## that all is quiet. `dry`: the flight has run out of fuel. `braking`: the braking point of a flight
## by hand, near or behind, {in_s, missed}; empty without one. `ground`: the body the vessel falls on,
## {in_s} before it is braked, or {tug} once a tug holds it; empty without one.
func read(dry := false, braking := {}, ground := {}) -> Dictionary:
	if combat != null and combat.fighting():
		return _said(Alarms.CAUTION if combat.approaching() or combat.warned() else Alarms.DANGER,
				_fight())
	if combat != null and combat.showing() and combat.outcome() != "":
		return _said(0, _outcome())
	if ground.has("in_s"):
		return _said(Alarms.DANGER, [_cell("collision", _t("body")),
				_cell("braking", _s(ground.in_s))])
	if dry:
		return _said(Alarms.DANGER, [_cell("fuel", Figures.mass(texts, 0.0))])
	if radar != null and not radar.alerts.is_empty():
		var alert: Dictionary = radar.alerts[0]
		return _said(alert.level, [_cell(str(int(alert.level)), alert.blip.registration),
				_cell("distance", _km(alert.distance_m)), _cell("pass", _km(alert.miss_m)),
				_cell("time", _s(alert.in_s))])
	if not braking.is_empty():
		return _said(Alarms.CAUTION, [_cell("braking", _t("missed") if braking.missed
				else _s(braking.in_s))])
	if ground.has("tug"):
		return _said(0, [_cell("tug", _t("engaged"))])
	if combat != null and combat.summoned_by != "":
		return _said(Alarms.CAUTION, [_cell("summons", combat.summoned_by),
				_cell("transponder", _t("off")), _cell("delay", _s(combat.summons_s))])
	var broken := broken_systems()
	if not broken.is_empty():
		var cells := []
		for system: String in broken:
			cells.append([texts.text("client.combat.system." + system), _t("out")])
		return _said(Alarms.CAUTION, cells + [_cell("repair", _s(combat.repaired_in_s))])
	if radar != null and radar.state == "on":
		if radar.quiet:
			return _said(0, [_cell("0", _t("port"))], true)
		var near := radar.traffic()
		if not near.is_empty():
			return _said(Alarms.TRAFFIC, [_cell("1", near.registration),
					_cell("distance", _km(near.distance_m))])
	if combat != null and not combat.fined.is_empty():
		return _said(0, [_cell("fine", Amounts.credit(int(combat.fined.due),
				int(combat.fined.decimals))), _cell("navy", str(combat.fined.state))])
	if combat != null and not combat.inspection.is_empty():
		return _said(0, _inspection())
	if radar != null and radar.passive and radar.state == "on":
		return _said(0, [_cell("radar", _t("passive"))], true)
	return _said(0, [_cell("0", _t("none"))], true)


## The words of the key that gives the cargo up, pays the navy or lets the customs aboard; empty
## without a fight.
func yielding() -> String:
	if combat == null or not combat.fighting():
		return ""
	return _t("yield" if combat.navy() == "" else "inspect" if combat.customs() else "pay")


## The systems out of order.
func broken_systems() -> Array[String]:
	return SYSTEMS.filter(func(system: String) -> bool:
		return combat != null and combat.damage.get(system, false))


func _fight() -> Array:
	var who := _cell("attacker", str(combat.attack.get("registration", ""))) \
			if combat.navy() == "" else _cell(_authority(), combat.navy())
	var metres := _km(combat.attacker.length())
	if combat.warned():
		return [who, _cell("distance", metres), _cell("fire" if combat.navy() != "" else "reply",
				_s(combat.warning_s))]
	if combat.approaching():
		return [who, _cell("distance", metres), _cell("fire", _s(combat.contact_s))]
	return [who, _cell("hull", _t("pct", str(ceili(combat.our_hull)))),
			_cell("enemy", _t("pct", str(ceili(combat.their_hull)))),
			_cell("flight", _s(maxf(combat.left_s, 0.0)))]


func _outcome() -> Array:
	var cells := [_cell("fight", _t("outcome." + combat.outcome()))]
	if combat.navy() != "" and combat.outcome() in WANTED:
		cells.append(_cell("status", _t("suspect" if combat.customs() else "wanted")))
	return cells


## What the last inspection of the customs found.
func _inspection() -> Array:
	var found := combat.inspection
	var cells := [_cell("customs", str(found.state)),
			_cell("seized", str(int(found.seized)) if int(found.seized) > 0 else _t("none"))]
	if found.has("fine"):
		cells.append(_cell("fine", Amounts.credit(int(found.fine.due), int(found.fine.decimals))))
	if found.has("closed_until_ms"):
		cells.append(_cell("ports", _t("closed")))
	return cells


func _authority() -> String:
	return "customs" if combat.customs() else "navy"


func _said(level: int, cells: Array, idle := false) -> Dictionary:
	return {"level": level, "cells": cells, "idle": idle}


func _cell(name: String, value: String) -> Array:
	return [_t("name." + name), value]


func _t(key: String, value := "") -> String:
	return texts.text("client.alert." + key, {} if value == "" else {"v": value})


func _km(metres: float) -> String:
	return Figures.kilometres(texts, metres)


func _s(seconds: float) -> String:
	return _t("s", str(ceili(seconds)))
