extends RefCounted
## Read-only index of observed and estimated decisions. No flight commands are generated here.

var events: Array[Dictionary] = []
var lanes: Array[Dictionary] = []
var functional_lanes: Array[Dictionary] = []
var duration_s := 0.0
var provenance := ""
var _time_rate := 1.0
const VisualAttitude := preload("res://calibrator/visual_attitude.gd")


func rebuild(state: RefCounted) -> void:
	_time_rate = state.time_rate()
	events.clear()
	lanes.clear()
	functional_lanes.clear()
	var samples: Array = state.playback_samples()
	if samples.is_empty():
		return
	provenance = "capture Godot" if state.capture_active else "noyau XYZ / orientation déduite" if not state.current_local_3d().is_empty() else "recalcul noyau / pilotage Godot rejoué"
	duration_s = state.current_real_seconds(samples.back())
	var segment_points := PackedVector2Array()
	var pitch_points := PackedVector2Array()
	var roll_points := PackedVector2Array()
	var yaw_points := PackedVector2Array()
	var target_points := PackedVector2Array()
	var target_pitch_points := PackedVector2Array()
	var target_roll_points := PackedVector2Array()
	var target_yaw_points := PackedVector2Array()
	var turn_limit_points := PackedVector2Array()
	var steering_rate_points := PackedVector2Array()
	var steering_roll_rate_points := PackedVector2Array()
	var steering_gain_points := PackedVector2Array()
	var angular_rate_points := PackedVector2Array()
	var angular_accel_points := PackedVector2Array()
	var previous_segment := -999999
	var previous_target: Variant = null
	var previous_aim_target := Vector2.ZERO
	var previous_reason := ""
	var previous_nose_trigger := ""
	var previous_horizon_trigger := ""
	var previous_phase := ""
	var previous_negative := false
	var previous_quaternion: Variant = null
	var previous_rate: Variant = null
	var previous_time := 0.0
	var route_decisions: Array = []
	if state.capture_active:
		route_decisions = state.imported_capture.get("metadata", {}).get("flight_at_departure", {}).get("route_decisions", [])
	else:
		route_decisions = [] if not state.current_local_3d().is_empty() else state.current_diagnostic().get("route_decisions", [])
	var route_by_segment: Dictionary = {}
	for route: Dictionary in route_decisions:
		var first_segment := int(route.get("first_segment_index", -1))
		if first_segment >= 0:
			route_by_segment[first_segment] = route
	for i in samples.size():
		var sample: Dictionary = samples[i]
		var frame: Dictionary = state.visual_frame(i)
		var t: float = state.current_real_seconds(sample)
		var segment := int(sample.get("segment_index", -1))
		if segment != previous_segment:
			segment_points.append(Vector2(t, segment))
			if route_by_segment.has(segment):
				var route: Dictionary = route_by_segment[segment]
				_add_event(i, t, "kernel", "Construction · %s" % str(route.get("branch", "branche inconnue")), str(route.get("source", "noyau · route")), route)
			previous_segment = segment
		var phase := str(sample.get("analysis_phase", sample.get("phase", "")))
		if phase != previous_phase and not phase.is_empty():
			_add_event(i, t, "phase", phase, "analyse · phase dérivée", {"phase": phase})
			previous_phase = phase
		if state.capture_active or frame.has("decision_trace"):
			var decisions: Dictionary = sample.get("pilot_decisions", {}) if state.capture_active else frame.decision_trace
			var steering: Dictionary = decisions.get("steering", {})
			if not state.capture_active:
				var target_xy: Array = steering.get("target_xy", [])
				if target_xy.size() == 2:
					var aim_target := Vector2(float(target_xy[0]), float(target_xy[1]))
					if i == 0 or (t < 15.0 and absf(rad_to_deg(previous_aim_target.angle_to(aim_target))) >= 3.0):
						_add_event(i, t, "target", "Visée de départ", "Godot · SkyState.aim / Windshield._steer", decisions)
					previous_aim_target = aim_target
			if steering.has("turn_limit_deg_s"):
				turn_limit_points.append(Vector2(t, float(steering.turn_limit_deg_s)))
			if steering.has("turn_rate_after_deg_s"):
				steering_rate_points.append(Vector2(t, float(steering.turn_rate_after_deg_s)))
			if steering.has("roll_rate_after_deg_s"):
				steering_roll_rate_points.append(Vector2(t, float(steering.roll_rate_after_deg_s)))
			if steering.has("angular_gain_deg_s2"):
				steering_gain_points.append(Vector2(t, float(steering.angular_gain_deg_s2)))
			var nose: Dictionary = decisions.get("nose", {})
			var nose_trigger := str(nose.get("trigger", ""))
			if not nose_trigger.is_empty() and nose_trigger != previous_nose_trigger:
				_add_event(i, t, "rule", "Nez · %s" % nose_trigger, str(nose.get("origin", "Nose.of")), nose)
				previous_nose_trigger = nose_trigger
			var horizon: Dictionary = decisions.get("horizon", {})
			var horizon_trigger := str(horizon.get("trigger", ""))
			if not horizon_trigger.is_empty() and horizon_trigger != previous_horizon_trigger:
				_add_event(i, t, "rule", "Horizon · %s" % horizon_trigger, str(horizon.get("origin", "SkyState._over_horizon")), horizon)
				previous_horizon_trigger = horizon_trigger
			if steering.has("roll_target_deg"):
				var target := float(steering.roll_target_deg)
				if previous_target == null or not is_equal_approx(target, float(previous_target)):
					target_points.append(Vector2(t, target))
				if previous_target != null and not is_equal_approx(target, float(previous_target)):
					_add_event(i, t, "target", "Roulis %.0f° → %.0f°" % [float(previous_target), target], "Godot · Windshield.level", steering)
				previous_target = target
			var reason := str(steering.get("roll_target_decision", {}).get("reason", ""))
			if not reason.is_empty() and reason != previous_reason:
				_add_event(i, t, "rule", reason, "Godot · Windshield.level", steering.get("roll_target_decision", {}))
				previous_reason = reason
			var departure_reverse := str(sample.get("departure_phase", "")) == "departure_clearance" and str(sample.get("departure_direction_classification", "")) == "reverse"
			var was_departure_reverse := i > 0 and str(samples[i - 1].get("departure_phase", "")) == "departure_clearance" and str(samples[i - 1].get("departure_direction_classification", "")) == "reverse"
			if departure_reverse and not was_departure_reverse:
				_add_event(i, t, "anomaly", "Départ en marche arrière", "capture · vitesse longitudinale", {"signed_longitudinal_speed_m_s": sample.get("signed_longitudinal_speed_m_s"), "forward_ground_dot_raw": sample.get("forward_ground_dot_raw"), "departure_phase": sample.get("departure_phase"), "velocity_reference": sample.get("velocity_reference")})
			var signed_speed: Variant = sample.get("signed_longitudinal_speed_m_s")
			var negative := signed_speed != null and float(signed_speed) < -0.001
			if negative and not previous_negative and not departure_reverse:
				_add_event(i, t, "observation", "Longitudinale négative · %s" % phase, "capture · vitesse longitudinale", {"signed_longitudinal_speed_m_s": signed_speed, "forward_ground_dot_raw": sample.get("forward_ground_dot_raw"), "departure_phase": sample.get("departure_phase"), "phase": phase, "velocity_reference": sample.get("velocity_reference")})
			previous_negative = negative
			if float(sample.get("altitude_m", 0.0)) < -0.001 and (i == 0 or float(samples[i - 1].get("altitude_m", 0.0)) >= -0.001):
				_add_event(i, t, "anomaly", "Altitude négative", "capture · altitude mesurée", {"altitude_m": sample.get("altitude_m")})
		var angles: Array = frame.get("vessel_angles", []) if not state.current_local_3d().is_empty() else frame.get("angles", [])
		var visual_quaternion: Variant = null
		if state.capture_active:
			var visual_up: Vector3 = frame.get("up", Vector3.ZERO)
			var vessel: Array = sample.get("visual_vessel_quaternion_xyzw", [])
			if vessel.size() == 4:
				var vessel_q := Quaternion(float(vessel[0]), float(vessel[1]), float(vessel[2]), float(vessel[3]))
				if vessel_q.length_squared() > 1.0e-12:
					visual_quaternion = vessel_q.normalized()
					angles = VisualAttitude.horizon_angles(Basis(vessel_q.normalized()), visual_up)
			var target_q_values: Array = sample.get("visual_vessel_target_quaternion_xyzw", [])
			if target_q_values.size() == 4:
				var target_q := Quaternion(float(target_q_values[0]), float(target_q_values[1]), float(target_q_values[2]), float(target_q_values[3]))
				if target_q.length_squared() > 1.0e-12:
					var target_angles: Array = VisualAttitude.horizon_angles(Basis(target_q.normalized()), visual_up)
					if target_angles.size() >= 2:
						target_pitch_points.append(Vector2(t, float(target_angles[0])))
						if target_angles[1] != null:
							target_roll_points.append(Vector2(t, float(target_angles[1])))
						if target_angles.size() >= 3 and target_angles[2] != null:
							target_yaw_points.append(Vector2(t, float(target_angles[2])))
		elif frame.has("basis") and not bool(frame.get("orientation_indeterminate", false)):
			var chosen_basis: Basis = frame.get("vessel_basis", frame.basis) if not state.current_local_3d().is_empty() else frame.basis
			visual_quaternion = chosen_basis.get_rotation_quaternion()
		if visual_quaternion != null and previous_quaternion != null and t > previous_time:
			var rate := rad_to_deg((previous_quaternion as Quaternion).angle_to(visual_quaternion as Quaternion)) / (t - previous_time)
			angular_rate_points.append(Vector2(t, rate))
			if previous_rate != null:
				angular_accel_points.append(Vector2(t, (rate - float(previous_rate)) / (t - previous_time)))
			previous_rate = rate
		if visual_quaternion != null:
			previous_quaternion = visual_quaternion
			previous_time = t
		if angles.size() >= 3:
			if angles[0] != null:
				pitch_points.append(Vector2(t, float(angles[0])))
			if angles[1] != null:
				roll_points.append(Vector2(t, float(angles[1])))
			if angles[2] != null:
				yaw_points.append(Vector2(t, float(angles[2])))
	segment_points.append(Vector2(duration_s, previous_segment))
	if previous_target != null:
		target_points.append(Vector2(duration_s, float(previous_target)))
	if not state.capture_active:
		var stages: Array = state.current_diagnostic().get("stages", [])
		for stage: Dictionary in stages:
			if str(stage.get("name", "")) == "physical_segment_end":
				continue
			var stage_t: float = float(stage.get("elapsed_ms", 0.0)) / (1000.0 * _time_rate)
			var nearest := 0
			for sample_index in samples.size():
				if state.current_real_seconds(samples[sample_index]) >= stage_t:
					nearest = sample_index
					break
			_add_event(nearest, stage_t, "phase", str(stage.get("name", "étape")), "noyau · étape diagnostique", stage)
	events.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return float(a.time_s) < float(b.time_s))
	lanes = [
		{"name": "Segments physiques", "points": segment_points, "color": Color("7d9bac"), "kind": "step"},
		{"name": "Phases / étapes", "points": PackedVector2Array(), "color": Color("8aa8ff"), "kind": "events"},
		{"name": "Cible roulis · Godot", "points": target_points, "color": Color("f3b45b"), "kind": "step"},
		{"name": "Cible tangage · visuel", "points": target_pitch_points, "color": Color("72b7ae"), "kind": "curve"},
		{"name": "Cible roulis · visuel", "points": target_roll_points, "color": Color("c59682"), "kind": "curve"},
		{"name": "Cible lacet · visuel", "points": target_yaw_points, "color": Color("a995bc"), "kind": "curve"},
		{"name": "Tangage · vaisseau visuel" if state.capture_active else "Tangage · caméra estimée", "points": pitch_points, "color": Color("65d6c6"), "kind": "curve"},
		{"name": "Roulis · vaisseau visuel" if state.capture_active else "Roulis · caméra estimée", "points": roll_points, "color": Color("e887a6"), "kind": "curve"},
		{"name": "Cap local visuel", "points": yaw_points, "color": Color("b698ef"), "kind": "curve"},
		{"name": "Rotation visuelle · quaternion", "points": angular_rate_points, "color": Color("f1d177"), "kind": "curve"},
		{"name": "Accél. rotation visuelle", "points": angular_accel_points, "color": Color("d49d73"), "kind": "curve"},
		{"name": "Limite virage · Godot", "points": turn_limit_points, "color": Color("8aa8ff"), "kind": "curve"},
		{"name": "Taux virage · Godot", "points": steering_rate_points, "color": Color("d5a5f0"), "kind": "curve"},
		{"name": "Taux roulis · Godot", "points": steering_roll_rate_points, "color": Color("e887a6"), "kind": "curve"},
		{"name": "Gain angulaire · Godot", "points": steering_gain_points, "color": Color("e4b899"), "kind": "curve"},
		{"name": "Décisions et anomalies", "points": PackedVector2Array(), "color": Color("ff6961"), "kind": "events"},
		{"name": "Attitude attendue · futur", "points": PackedVector2Array(), "color": Color("42505b"), "kind": "empty"},
		{"name": "Corrections · futur", "points": PackedVector2Array(), "color": Color("42505b"), "kind": "empty"},
	]
	_build_functional_lanes(state, samples, target_pitch_points, target_points, angular_rate_points)


func _build_functional_lanes(state: RefCounted, samples: Array, target_pitch: PackedVector2Array,
		target_roll: PackedVector2Array, angular_rate: PackedVector2Array) -> void:
	var phase_blocks: Array[Dictionary] = []
	var phase_key := ""
	var phase_start := 0.0
	for sample: Dictionary in samples:
		var key := str(sample.get("analysis_phase", sample.get("phase", "")))
		if str(sample.get("departure_phase", "")) == "departure_clearance":
			key = "departure_clearance"
		if key == phase_key:
			continue
		var time_s: float = state_time(sample, samples)
		if not phase_key.is_empty():
			phase_blocks.append({"start_s": phase_start, "end_s": time_s,
				"title": _phase_title(phase_key), "source": "classification analytique"})
		phase_key = key
		phase_start = time_s
	if not phase_key.is_empty():
		phase_blocks.append({"start_s": phase_start, "end_s": duration_s,
			"title": _phase_title(phase_key), "source": "classification analytique"})
	var maneuver_blocks: Array[Dictionary] = []
	var targets: Array = events.filter(func(event: Dictionary) -> bool: return event.kind == "target" and str(event.title).begins_with("Roulis"))
	var aim_blocks: Array[Dictionary] = []
	for event: Dictionary in events:
		if event.kind == "target" and str(event.title).begins_with("Visée"):
			aim_blocks.append({"start_s": float(event.time_s), "end_s": float(event.time_s) + 0.1,
				"title": str(event.title), "event": event, "source": str(event.source)})
	for target_index in targets.size():
		var target: Dictionary = targets[target_index]
		var start_index := int(target.index)
		var stop_index := int(targets[target_index + 1].index) if target_index + 1 < targets.size() else samples.size() - 1
		var target_deg := float(target.detail.get("roll_target_deg", 0.0))
		var reached := false
		var end_index := stop_index
		for sample_index in range(start_index, stop_index + 1):
			var steering: Dictionary = samples[sample_index].get("pilot_decisions", {}).get("steering", {}) if state.capture_active else state.visual_frame(sample_index).get("decision_trace", {}).get("steering", {})
			if steering.has("roll_after_deg") and absf(wrapf(float(steering.roll_after_deg) - target_deg, -180.0, 180.0)) <= 1.0:
				end_index = sample_index
				reached = true
				break
		var before: Dictionary = samples[maxi(0, start_index - 1)].get("pilot_decisions", {}).get("steering", {}) if state.capture_active else state.visual_frame(maxi(0, start_index - 1)).get("decision_trace", {}).get("steering", {})
		var old_target := float(before.get("roll_target_deg", target_deg))
		var turn := "Retournement" if absf(wrapf(target_deg - old_target, -180.0, 180.0)) >= 135.0 else "Roulis"
		maneuver_blocks.append({"start_s": float(target.time_s), "end_s": state_time(samples[end_index], samples),
			"title": "%s %.0f° → %.0f°" % [turn, old_target, target_deg],
			"event": target, "complete": reached, "source": "consigne Godot enregistrée"})
	if not phase_blocks.is_empty():
		functional_lanes.append({"name": "PHASES", "kind": "blocks", "blocks": phase_blocks, "color": Color("285b66")})
	if not aim_blocks.is_empty():
		functional_lanes.append({"name": "VISÉE", "kind": "blocks", "blocks": aim_blocks, "color": Color("4d796f")})
	if not maneuver_blocks.is_empty():
		functional_lanes.append({"name": "MANŒUVRES", "kind": "blocks", "blocks": maneuver_blocks, "color": Color("425f78")})
	else:
		functional_lanes.append({"name": "CONSIGNES", "kind": "note",
			"note": "Aucune décision d’attitude enregistrée : trajectoire du noyau et caméra estimée." if provenance != "capture Godot" else "Aucun changement de consigne enregistré dans cette capture."})
	if not target_pitch.is_empty():
		functional_lanes.append({"name": "TANGAGE CIBLE", "kind": "curve", "points": target_pitch, "unit": "°", "color": Color("65d6c6")})
	if not target_roll.is_empty():
		functional_lanes.append({"name": "ROULIS DEMANDÉ", "kind": "step", "points": target_roll, "unit": "°", "color": Color("b995de")})
	if not angular_rate.is_empty():
		functional_lanes.append({"name": "ROTATION VISUELLE", "kind": "curve", "points": angular_rate,
			"unit": "°/s", "color": Color("f1d177")})
	var anomalies: Array[Dictionary] = []
	for event: Dictionary in events:
		if event.kind == "anomaly":
			anomalies.append({"start_s": float(event.time_s), "end_s": float(event.time_s),
				"title": str(event.title), "event": event, "source": str(event.source)})
	if not anomalies.is_empty():
		functional_lanes.append({"name": "ANOMALIES", "kind": "blocks", "blocks": anomalies, "color": Color("cc696b")})


func state_time(sample: Dictionary, samples: Array) -> float:
	if provenance == "capture Godot":
		return float(sample.get("real_elapsed_s", 0.0))
	return float(sample.get("elapsed_ms", 0.0)) / (1000.0 * _time_rate)


func _phase_title(key: String) -> String:
	match key:
		"departure_clearance": return "Dégagement enregistré"
		"outside_distance_thresholds": return "Hors seuils d’approche"
		"within_brake_distance": return "Dans le seuil de freinage"
		"within_final_distance": return "Dans le seuil de finale"
		_: return key.replace("_", " ")


func _add_event(index: int, time_s: float, kind: String, title: String, source: String, detail: Dictionary) -> void:
	events.append({"index": index, "time_s": time_s, "kind": kind, "title": title, "source": source, "detail": detail.duplicate(true)})


func next_event(index: int, direction: int) -> Dictionary:
	var ordered := events.duplicate()
	if direction < 0:
		ordered.reverse()
	for event: Dictionary in ordered:
		if (int(event.index) - index) * direction > 0 and event.kind in ["target", "rule", "anomaly", "kernel"]:
			return event
	return {}
