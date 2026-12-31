extends Control
## Shared real-time cursor; sampled curves and event markers only, never discrete invented orders.

signal seek_requested(index: int)
signal event_selected(event: Dictionary)

var state: RefCounted
var index: RefCounted
var mode := "functional"
var zoom := 1.0
var scroll := 0.0
var dragging := false
var lane_height := 60.0
var header_width := 220.0
var track_top := 38.0
var vertical_scroll := 0.0
var vertical_bar: VScrollBar
var _event_boxes: Array[Dictionary] = []
const FONT_COLOR := Color("a9c2ce")


func _ready() -> void:
	header_width = 220.0 if mode == "functional" else 320.0
	mouse_filter = Control.MOUSE_FILTER_STOP
	clip_contents = true
	custom_minimum_size.y = maxf(custom_minimum_size.y, 175.0)
	vertical_bar = VScrollBar.new()
	vertical_bar.name = "PistesScrollBar"
	vertical_bar.step = 1.0
	vertical_bar.value_changed.connect(func(value: float) -> void:
		vertical_scroll = value
		queue_redraw())
	add_child(vertical_bar)
	resized.connect(_update_scrollbar)
	_update_scrollbar()


func _update_scrollbar() -> void:
	if vertical_bar == null:
		return
	vertical_bar.position = Vector2(maxf(size.x - 20.0, 0.0), track_top)
	vertical_bar.size = Vector2(20.0, maxf(size.y - track_top, 1.0))
	vertical_bar.max_value = maxf(float(_lanes().size()) * _lane_height(), 1.0) if index != null else 1.0
	vertical_bar.page = maxf(size.y - track_top, 1.0)
	vertical_bar.visible = vertical_bar.max_value > vertical_bar.page
	vertical_bar.set_value_no_signal(clampf(vertical_scroll, 0.0, maxf(0.0, vertical_bar.max_value - vertical_bar.page)))
	vertical_scroll = vertical_bar.value
	queue_redraw()


func _process(_delta: float) -> void:
	queue_redraw()


func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), Color("0a1720"))
	if state == null or index == null or size.x < header_width + 100:
		return
	if mode == "functional":
		_draw_functional()
		return
	_update_scrollbar_if_needed()
	var width := size.x - header_width - 26.0
	var duration: float = maxf(index.duration_s, 0.001)
	var visible_duration := duration / zoom
	scroll = clampf(scroll, 0.0, maxf(0.0, duration - visible_duration))
	var left := scroll
	var right := left + visible_duration
	_event_boxes.clear()
	for tick in 9:
		var t := lerpf(left, right, float(tick) / 8.0)
		var x := header_width + width * float(tick) / 8.0
		draw_line(Vector2(x, 24), Vector2(x, size.y), Color("243948"), 1.0)
		_text(Vector2(x + 3, 19), "%.1f s" % t)
	for lane_idx in index.lanes.size():
		var lane: Dictionary = index.lanes[lane_idx]
		var y: float = track_top + lane_idx * lane_height - vertical_scroll
		if y > size.y:
			break
		if y + lane_height < track_top:
			continue
		draw_rect(Rect2(0, y, size.x, lane_height), Color("10222e") if lane_idx % 2 == 0 else Color("0b1923"))
		_text(Vector2(8, y + 34), str(lane.name))
		var points: PackedVector2Array = lane.points
		if points.size() > 0:
			var low := INF
			var high := -INF
			for point in points:
				low = minf(low, point.y)
				high = maxf(high, point.y)
			_text(Vector2(header_width - 70.0, y + 15.0), "%.1f" % high)
			_text(Vector2(header_width - 70.0, y + lane_height - 7.0), "%.1f" % low)
			var span := maxf(high - low, 1.0)
			var previous := Vector2.ZERO
			var have_previous := false
			var stride := 1 if lane.kind == "step" else maxi(1, int(ceil(float(points.size()) / maxf(width, 1.0))))
			for point_index in range(0, points.size(), stride):
				var point: Vector2 = points[point_index]
				var p := Vector2(header_width + width * (point.x - left) / visible_duration,
					y + lane_height - 9.0 - (lane_height - 18.0) * (point.y - low) / span)
				if stride > 1 and lane.kind != "step":
					var bucket_low := p.y
					var bucket_high := p.y
					for extra in range(point_index + 1, mini(point_index + stride, points.size())):
						var py := y + lane_height - 9.0 - (lane_height - 18.0) * (points[extra].y - low) / span
						bucket_low = minf(bucket_low, py)
						bucket_high = maxf(bucket_high, py)
					if p.x >= header_width and p.x <= size.x:
						draw_line(Vector2(p.x, bucket_low), Vector2(p.x, bucket_high), lane.color, 1.5)
				if have_previous and (p.x >= header_width and previous.x <= size.x):
					if lane.kind == "step":
						draw_line(previous, Vector2(p.x, previous.y), lane.color, 1.5)
						draw_line(Vector2(p.x, previous.y), p, lane.color, 1.5)
					else:
						draw_line(previous, p, lane.color, 1.5)
				previous = p
				have_previous = true
	for event: Dictionary in index.events:
		var t: float = float(event.time_s)
		if t < left or t > right:
			continue
		var x := header_width + width * (t - left) / visible_duration
		var lane_number: int = index.lanes.size() - 3
		match str(event.kind):
			"kernel": lane_number = 0
			"phase": lane_number = 1
			"target": lane_number = 2
		var y: float = track_top + lane_number * lane_height - vertical_scroll + lane_height * 0.5
		if y < track_top or y > size.y:
			continue
		var color := Color("ff6961") if event.kind == "anomaly" else Color("f3b45b") if event.kind in ["target", "rule"] else Color("65d6c6") if event.kind == "kernel" else Color("8aa8ff")
		draw_circle(Vector2(x, y), 5.0, color)
		_event_boxes.append({"rect": Rect2(x - 8, y - 13, 16, 26), "event": event})
	var samples: Array = state.playback_samples()
	if not samples.is_empty():
		var t: float = state.current_real_seconds(samples[clampi(state.current_sample, 0, samples.size() - 1)])
		var x := header_width + width * (t - left) / visible_duration
		if x >= header_width and x <= size.x:
			draw_line(Vector2(x, 24), Vector2(x, size.y), Color.WHITE, 1.5)
	draw_line(Vector2(header_width, 0), Vector2(header_width, size.y), Color("456074"))
	draw_rect(Rect2(size.x - 20.0, 0, 20.0, track_top), Color("0a1720"))


func _update_scrollbar_if_needed() -> void:
	if vertical_bar != null and index != null and not is_equal_approx(vertical_bar.max_value, float(_lanes().size()) * _lane_height()):
		_update_scrollbar()


func _lanes() -> Array:
	if index == null:
		return []
	return index.functional_lanes if mode == "functional" else index.lanes


func _lane_height() -> float:
	return 58.0 if mode == "functional" else lane_height


func _draw_functional() -> void:
	_update_scrollbar_if_needed()
	var lanes: Array = _lanes()
	var width := size.x - header_width - 26.0
	var visible_duration: float = maxf(index.duration_s, 0.001) / zoom
	scroll = clampf(scroll, 0.0, maxf(0.0, index.duration_s - visible_duration))
	var left := scroll
	var right := left + visible_duration
	_event_boxes.clear()
	for tick in 9:
		var t := lerpf(left, right, float(tick) / 8.0)
		var x := header_width + width * float(tick) / 8.0
		draw_line(Vector2(x, 20), Vector2(x, size.y), Color("29404a"), 1.0)
		_text(Vector2(x + 3.0, 17.0), "%.1f s" % t)
	for lane_index in lanes.size():
		var lane: Dictionary = lanes[lane_index]
		var y: float = track_top + float(lane_index) * _lane_height() - vertical_scroll
		if y > size.y:
			break
		if y + _lane_height() < track_top:
			continue
		draw_rect(Rect2(0, y, size.x - 20.0, _lane_height()), Color("152b37") if lane_index % 2 == 0 else Color("0d202b"))
		_text(Vector2(8, y + 22), str(lane.name))
		if lane.kind == "note":
			_text(Vector2(header_width + 12.0, y + 32.0), str(lane.note))
		elif lane.kind == "blocks":
			for block: Dictionary in lane.blocks:
				var start: float = float(block.start_s)
				var end: float = float(block.end_s)
				if end < left or start > right:
					continue
				var x0 := header_width + width * (start - left) / visible_duration
				var x1 := header_width + width * (end - left) / visible_duration
				var rect := Rect2(maxf(x0, header_width), y + 7.0, maxf(7.0, minf(x1, size.x - 21.0) - maxf(x0, header_width)), _lane_height() - 14.0)
				draw_rect(rect, lane.color)
				if rect.size.x > 45.0:
					draw_string(ThemeDB.fallback_font, Vector2(rect.position.x + 7.0, y + 32.0),
						str(block.title), HORIZONTAL_ALIGNMENT_LEFT, rect.size.x - 12.0, 13, Color("e8f1f3"))
				var selected: Dictionary = block.get("event", {})
				if selected.is_empty():
					selected = {"kind": "phase", "index": _sample_index_at(start), "time_s": start,
						"title": str(block.title), "source": str(block.source), "detail": {"classification": str(block.title)}}
				_event_boxes.append({"rect": rect, "event": selected})
		else:
			_draw_functional_curve(lane, y, left, right, width)
	var samples: Array = state.playback_samples()
	if not samples.is_empty():
		var current: float = state.current_real_seconds(samples[clampi(state.current_sample, 0, samples.size() - 1)])
		var cursor_x := header_width + width * (current - left) / visible_duration
		if cursor_x >= header_width and cursor_x <= size.x - 20.0:
			draw_line(Vector2(cursor_x, 20), Vector2(cursor_x, size.y), Color.WHITE, 2.0)
	draw_line(Vector2(header_width, 0), Vector2(header_width, size.y), Color("53717d"))
	draw_rect(Rect2(size.x - 20.0, 0, 20.0, track_top), Color("0a1720"))


func _draw_functional_curve(lane: Dictionary, y: float, left: float, right: float, width: float) -> void:
	var points: PackedVector2Array = lane.points
	if points.is_empty():
		return
	var low := INF
	var high := -INF
	for point in points:
		low = minf(low, point.y)
		high = maxf(high, point.y)
	var span := maxf(high - low, 1.0)
	var unit := str(lane.get("unit", ""))
	_text(Vector2(header_width - 67.0, y + 17.0), "%.1f%s" % [high, unit])
	_text(Vector2(header_width - 67.0, y + 49.0), "%.1f%s" % [low, unit])
	var stride := 1 if lane.kind == "step" else maxi(1, int(ceil(float(points.size()) / maxf(width, 1.0))))
	var previous := Vector2.ZERO
	var have_previous := false
	for point_index in range(0, points.size(), stride):
		var point: Vector2 = points[point_index]
		var p := Vector2(header_width + width * (point.x - left) / (right - left), y + 46.0 - 34.0 * (point.y - low) / span)
		if have_previous and p.x >= header_width and previous.x <= size.x - 20.0:
			if lane.kind == "step":
				draw_line(previous, Vector2(p.x, previous.y), lane.color, 2.0)
				draw_line(Vector2(p.x, previous.y), p, lane.color, 2.0)
			else:
				draw_line(previous, p, lane.color, 2.0)
		previous = p
		have_previous = true


func _sample_index_at(time_s: float) -> int:
	var samples: Array = state.playback_samples()
	var lo := 0
	var hi := samples.size() - 1
	while lo < hi:
		var mid := (lo + hi) / 2
		if state.current_real_seconds(samples[mid]) < time_s:
			lo = mid + 1
		else:
			hi = mid
	return lo


func _gui_input(event: InputEvent) -> void:
	if index == null:
		return
	if event is InputEventMouseButton:
		if event.button_index == MOUSE_BUTTON_MIDDLE:
			dragging = event.pressed
		elif event.pressed and event.button_index in [MOUSE_BUTTON_WHEEL_UP, MOUSE_BUTTON_WHEEL_DOWN]:
			if event.shift_pressed:
				vertical_bar.value = clampf(vertical_bar.value + (-_lane_height() if event.button_index == MOUSE_BUTTON_WHEEL_UP else _lane_height()), 0.0, maxf(0.0, vertical_bar.max_value - vertical_bar.page))
				accept_event()
				return
			var old_duration: float = maxf(index.duration_s, 0.001) / zoom
			var fraction := clampf((event.position.x - header_width) / maxf(size.x - header_width - 26.0, 1.0), 0.0, 1.0)
			var anchor := scroll + fraction * old_duration
			zoom = clampf(zoom * (1.3 if event.button_index == MOUSE_BUTTON_WHEEL_UP else 1.0 / 1.3), 1.0, 500.0)
			scroll = maxf(0.0, anchor - fraction * maxf(index.duration_s, 0.001) / zoom)
		elif event.pressed and event.button_index == MOUSE_BUTTON_LEFT and event.position.x > header_width and event.position.x < size.x - 20.0:
			for hit: Dictionary in _event_boxes:
				if hit.rect.has_point(event.position):
					seek_requested.emit(int(hit.event.index))
					event_selected.emit(hit.event)
					accept_event()
					return
			var t: float = scroll + (event.position.x - header_width) / maxf(size.x - header_width - 26.0, 1.0) * maxf(index.duration_s, 0.001) / zoom
			var samples: Array = state.playback_samples()
			var lo := 0
			var hi := samples.size() - 1
			while lo < hi:
				var mid := (lo + hi) / 2
				if state.current_real_seconds(samples[mid]) < t:
					lo = mid + 1
				else:
					hi = mid
			seek_requested.emit(lo)
			var visible_lanes := _lanes()
			var lane_number := int(floor((event.position.y - track_top + vertical_scroll) / _lane_height()))
			var lane_name := str(visible_lanes[lane_number].name) if lane_number >= 0 and lane_number < visible_lanes.size() else "chronologie"
			var sample: Dictionary = samples[lo] if lo < samples.size() else {}
			var detail: Dictionary = sample.get("pilot_decisions", {}).duplicate(true) if state.capture_active else {"segment_index": sample.get("segment_index"), "phase": sample.get("phase"), "altitude_m": sample.get("altitude_m")}
			detail["segment_index"] = sample.get("segment_index", "indisponible")
			detail["phase"] = sample.get("analysis_phase", sample.get("phase", "indisponible"))
			event_selected.emit({"index": lo, "time_s": state.current_real_seconds(sample), "kind": "sample", "title": "Échantillon · " + lane_name, "source": index.provenance, "detail": detail})
		accept_event()
	elif event is InputEventMouseMotion and dragging:
		scroll -= event.relative.x / maxf(size.x - header_width - 26.0, 1.0) * maxf(index.duration_s, 0.001) / zoom
		accept_event()


func _text(at: Vector2, value: String) -> void:
	draw_string(ThemeDB.fallback_font, at, value, HORIZONTAL_ALIGNMENT_LEFT, -1,
		17 if mode == "technical" else 11, FONT_COLOR)
