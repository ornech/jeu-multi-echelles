extends RefCounted
## PanelRegistry: the scene of the panel of each view. The only place that names the panels.

const PANELS := {
	"logbook": preload("res://panels/logbook_panel.tscn"),
	"position": preload("res://panels/position_panel.tscn"),
	"radar": preload("res://panels/radar_panel.tscn"),
	"vessel": preload("res://panels/vessel_panel.tscn"),
	"delivery_contracts": preload("res://panels/delivery_contracts_panel.tscn"),
}
