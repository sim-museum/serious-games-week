# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

class_name TtbTable
extends Control

var sim: UltimateMatch
var pad: Gamepad
var keyboard := false
const KEY_HEADS := ["←", "→", "↑", "↓", "4", "6", "7", "9", "2", "8"]
var font: Font
const ROW_H := 21.0
const BAR := 46.0
const NAME := 300.0
const CW := 32.0
const GAP := 7.0
const KEYS := 112.0
const HEAD_H := 92.0
const FOOT_H := 82.0
const INK := Color(0.92, 0.94, 0.98)
const DIM := Color(0.55, 0.58, 0.62)
const DONE := Color(0.55, 0.9, 0.6)
const BLUE := Color(0.3, 0.6, 1.0)
const HEAD := Color(1.0, 0.9, 0.5)
const LIT := Color(1.0, 0.85, 0.3)
const COLS := [
	["◀", 0, Color(0.95, 0.6, 0.25)], ["▶", 0, Color(0.95, 0.6, 0.25)], ["▲", 0, Color(0.95, 0.6, 0.25)],
	["▼", 0, Color(0.95, 0.6, 0.25)],
	["LB", 1, Color(0.7, 0.5, 1.0)], ["RB", 1, Color(0.7, 0.5, 1.0)],
	["LT", 2, Color(0.3, 0.85, 0.95)], ["RT", 2, Color(0.3, 0.85, 0.95)],
	["X", 3, Color(0.35, 0.55, 1.0)], ["Y", 3, Color(1.0, 0.85, 0.25)],
]
const GROUPS := ["D-pad", "bumpers", "triggers", "buttons"]
const DPAD_OF := {"backhand": 0, "forehand": 1, "hammer": 2, "floater": 3, "dump": 3}


func _ready() -> void:
	font = get_theme_default_font()
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	set_anchors_preset(Control.PRESET_FULL_RECT)


func _process(_delta: float) -> void:
	size = get_viewport_rect().size
	visible = sim != null and sim.ttb
	if visible:
		queue_redraw()

const KB_KEYS := 420.0
const ARROW_OF := {"backhand": "←", "forehand": "→", "hammer": "↑", "floater": "↓", "dump": "↓"}


static func key_recipe(r: Dictionary) -> String:
	var b := String(r.get("button", ""))
	if b == "":
		return String(r.get("keys", ""))
	var lb: bool = r.get("lb", false)
	var rb: bool = r.get("rb", false)
	var bent := lb or rb
	var x: bool = r.get("x", false)
	var y: bool = r.get("y", false)
	var axis := String(r.get("axis", ""))
	var parts: Array = ["hold " + String(ARROW_OF.get(b, "?"))]
	if b == "hammer":
		if lb:
			parts.append("4 blade")
		if rb:
			parts.append("6 scoober")
		if y:
			parts.append("8 upside-down backhand")
	elif b == "floater":
		if y:
			parts.append("8 floater")
	else:
		if lb:
			parts.append("4 inside-out")
		if rb:
			parts.append("6 outside-in")
		if x:
			parts.append("2 low" if not (bent and axis == "lt") else "2 (with 7: the bounce)")
		if y:
			parts.append("8 high release")
	var sweep := ""
	match axis:
		"lt":
			var m7 := "touch to air bounce"
			if b == "hammer":
				m7 = "arc: low to high"
			elif bent and x:
				m7 = "air bounce"
			elif bent:
				m7 = "hook height"
			sweep = "7 " + m7
		"rt":
			var m9 := "more speed"
			if b == "hammer":
				m9 = "roll-over" if y else ("angle off vertical" if bent else "tilt")
			elif b == "floater":
				m9 = "float (all the way: the cloud)"
			elif bent:
				m9 = "more bend"
			sweep = "9 " + m9
		"both":
			sweep = "7 + 9 high release (or 8)"
	if sweep != "":
		parts.append(sweep + ("  +/− level" if ThrowBundle.is_band(r) else ""))
	return "  ·  ".join(parts)

static func col_x(c: int) -> float:
	return 14.0 + BAR + NAME + c * CW + int(COLS[c][1]) * GAP

static func width(keys: bool, kb: bool = false) -> float:
	if kb:
		return 14.0 + BAR + NAME + KB_KEYS + 14.0
	return col_x(COLS.size() - 1) + CW + (10.0 + KEYS if keys else 0.0) + 14.0

func shown_rows() -> Array:
	var out: Array = []
	for i in ThrowBundle.ROWS.size():
		if not sim.ttb_advanced and not ThrowBundle.ROWS[i].id in UltimateMatch.TTB_BASIC:
			continue
		if sim.ttb_device != "pad" or ThrowBundle.made_with(ThrowBundle.ROWS[i], "pad"):
			out.append(i)
	return out

static func cell(r: Dictionary, c: int) -> String:
	if not ThrowBundle.made_with(r, "pad"):
		return ""
	var axis := String(r.get("axis", ""))
	match c:
		0, 1, 2, 3:
			return "hold" if DPAD_OF.get(String(r.button), -1) == c else ""
		4:
			return "hold" if r.get("lb", false) else ""
		5:
			return "hold" if r.get("rb", false) else ""
		6:
			return "sweep" if axis in ["lt", "both"] else ""
		7:
			return "sweep" if axis in ["rt", "both"] else ""
		8:
			return "hold" if r.get("x", false) else ""
		9:
			if r.get("y", false):
				return "hold"
			return "alt" if axis == "both" else ""
	return ""

func held(c: int) -> float:
	if pad == null:
		return 0.0
	match c:
		0, 1, 2, 3:
			return 1.0 if DPAD_OF.get(pad.ttb_held, -1) == c else 0.0
		4:
			return 1.0 if pad.lb_down else 0.0
		5:
			return 1.0 if pad.rb_down else 0.0
		6:
			return pad.lt
		7:
			return pad.rt
		8:
			return 1.0 if pad.x_down else 0.0
		9:
			return 1.0 if pad.y_down else 0.0
	return 0.0

func _kb_held() -> String:
	if pad == null:
		return ""
	var out: Array = []
	if pad.ttb_held != "":
		out.append(String(ARROW_OF.get(pad.ttb_held, pad.ttb_held)))
	if pad.lb_down:
		out.append("4")
	if pad.rb_down:
		out.append("6")
	if pad.x_down:
		out.append("2")
	if pad.y_down:
		out.append("8")
	if pad.lt > 0.0:
		out.append("7 at %d" % KeyThrow.LEVELS.find(snappedf(pad.lt, 0.05)) if KeyThrow.LEVELS.has(snappedf(pad.lt, 0.05)) else "7")
	if pad.rt > 0.0:
		out.append("9 at %d" % KeyThrow.LEVELS.find(snappedf(pad.rt, 0.05)) if KeyThrow.LEVELS.has(snappedf(pad.rt, 0.05)) else "9")
	return "  ·  ".join(out)


func _draw_cell(at: Vector2, kind: String, col: Color, live: bool) -> void:
	var box := Rect2(at + Vector2(3, -15), Vector2(CW - 6, 15))
	if not live:
		col = col.darkened(0.55)
	match kind:
		"hold":
			draw_rect(box, col)
		"sweep":
			draw_rect(box, Color(col, 0.18))
			draw_colored_polygon(PackedVector2Array([box.position + Vector2(0, box.size.y), box.end,
					box.position + Vector2(box.size.x, 0)]), col)
		"alt":
			draw_rect(box, col, false, 1.5)
		_:
			draw_rect(box, Color(1, 1, 1, 0.04))


func _draw() -> void:
	if sim == null or not sim.ttb or sim.ttb_rows.is_empty():
		return
	var rows := ThrowBundle.ROWS
	var keys := sim.ttb_device != "pad"
	var shown := shown_rows()
	var more := 0.0 if sim.ttb_advanced else 18.0
	var h := HEAD_H + shown.size() * ROW_H + FOOT_H + more
	var kb := keyboard and sim.ttb_device == "pad"
	var w := width(keys, kb)
	var k := minf(1.0, minf((size.y - 24.0) / h, size.x * 0.5 / w))
	draw_set_transform(Vector2(size.x - w * k - 12.0, 12.0), 0.0, Vector2(k, k))
	draw_rect(Rect2(Vector2.ZERO, Vector2(w, h)), Color(0.03, 0.06, 0.12, 0.86))
	draw_rect(Rect2(Vector2.ZERO, Vector2(w, h)), Color(0.35, 0.6, 1.0, 0.7), false, 2.0)
	var c := sim.ttb_count()
	var head := "THE THROW BUNDLE   %d of %d made" % [c[0], c[1]]
	if not sim.ttb_todo.is_empty():
		head = "THE THROW BUNDLE   working out the throws… %d left" % sim.ttb_todo.size()
	elif sim.ttb_next_in > 0.0:
		head = "EVERY THROW MADE!   a new basket next"
	TextFit.draw(self, font, Vector2(14, 26), head, HORIZONTAL_ALIGNMENT_LEFT, w - 28, 18, HEAD)
	var dev := ("the keyboard (the arrows and the number pad)" if keyboard else "the gamepad") if sim.ttb_device == "pad" \
			else "the keyboard (no gamepad)"
	var dist := 0.0
	if sim.holder != null:
		dist = Vector2(sim.basket.x - sim.holder.pos.x, sim.basket.z - sim.holder.pos.z).length()
	TextFit.draw(self, font, Vector2(14, 46), "Goals: the throws %s makes  ·  %.0f m to the basket (right stick locks on)  ·  rounds cleared %d" % [dev, dist, sim.ttb_rounds],
			HORIZONTAL_ALIGNMENT_LEFT, w - 28, 13, DIM)
	if kb:
		TextFit.draw(self, font, Vector2(14 + BAR, 86), "Throw   (✗ out of reach)", HORIZONTAL_ALIGNMENT_LEFT, NAME, 15, INK)
		TextFit.draw(self, font, Vector2(14 + BAR + NAME, 86), "Keys: hold the arrow, tap the number pad's keys, let the arrow go",
				HORIZONTAL_ALIGNMENT_LEFT, KB_KEYS, 13, INK)
		var held_now := _kb_held()
		TextFit.draw(self, font, Vector2(14 + BAR + NAME, 66), ("On now:  " + held_now) if held_now != "" else "On now:  nothing",
				HORIZONTAL_ALIGNMENT_LEFT, KB_KEYS, 13, LIT if held_now != "" else DIM)
	for g in (GROUPS.size() if not kb else 0):
		var first := -1
		var last := -1
		for i in COLS.size():
			if int(COLS[i][1]) == g:
				last = i
				if first < 0:
					first = i
		var x0 := col_x(first)
		var x1 := col_x(last) + CW
		TextFit.draw(self, font, Vector2(x0, 64), (["arrows", "LB · RB", "LT · RT", "X · Y"] if keyboard else GROUPS)[g],
				HORIZONTAL_ALIGNMENT_CENTER, x1 - x0, 11, DIM)
		draw_line(Vector2(x0 + 2, 68), Vector2(x1 - 2, 68), Color(DIM, 0.6), 1.0)
	if not kb:
		TextFit.draw(self, font, Vector2(14 + BAR, 86), "Throw   (✗ out of reach)", HORIZONTAL_ALIGNMENT_LEFT, NAME, 15, INK)
	for i in (COLS.size() if not kb else 0):
		var x := col_x(i)
		var v := held(i)
		var r := Rect2(Vector2(x + 1, 72), Vector2(CW - 2, 19))
		if v > 0.0:
			if i in [6, 7]:
				draw_rect(Rect2(r.position + Vector2(0, r.size.y * (1.0 - v)), Vector2(r.size.x, r.size.y * v)), Color(LIT, 0.75))
			else:
				draw_rect(r, Color(LIT, 0.75))
		TextFit.draw(self, font, Vector2(x, 87), KEY_HEADS[i] if keyboard else COLS[i][0], HORIZONTAL_ALIGNMENT_CENTER, CW, 14,
				Color.BLACK if v >= 0.5 else INK)
	var kx := col_x(COLS.size() - 1) + CW + 10.0
	if keys:
		TextFit.draw(self, font, Vector2(kx, 86), "Keys", HORIZONTAL_ALIGNMENT_LEFT, KEYS, 15, INK)
	var now: Array = pad.ttb_now() if pad != null else ["", 0.0]
	draw_line(Vector2(10, HEAD_H), Vector2(w - 10, HEAD_H), Color(0.35, 0.6, 1.0, 0.5), 1.0)
	for n_row in shown.size():
		var i: int = shown[n_row]
		var r: Dictionary = rows[i]
		var y := HEAD_H + (n_row + 1) * ROW_H
		var goal := sim.ttb_goal(i)
		var clear := goal and sim.ttb_row_clear(i)
		if r.id == sim.ttb_last:
			draw_rect(Rect2(Vector2(6, y - ROW_H + 3), Vector2(w - 12, ROW_H)), Color(0.3, 0.55, 1.0, 0.3))
		elif n_row % 2 == 1:
			draw_rect(Rect2(Vector2(6, y - ROW_H + 3), Vector2(w - 12, ROW_H)), Color(1, 1, 1, 0.03))
		var live := sim.ttb_live(i)
		var n := live.size()
		var bw := (BAR - 12.0) / n
		for s in n:
			var col := Color(0.25, 0.27, 0.3)
			if goal and live[s]:
				col = DONE if sim.ttb_rows[i].done[s] else BLUE
			draw_rect(Rect2(Vector2(12 + s * bw, y - 14), Vector2(bw - 2, 11)), col)
		if r.id == now[0]:
			var ks := ThrowBundle.slice_of(r, float(now[1]))
			draw_rect(Rect2(Vector2(12 + ks * bw - 1.5, y - 15.5), Vector2(bw + 1, 14)), Color.WHITE, false, 2.0)
		var ink := INK if goal and not clear else (DONE if clear else DIM)
		var name: String = r.name
		if not ThrowBundle.made_with(r, sim.ttb_device):
			name += "  (%s)" % ("keys" if sim.ttb_device == "pad" else "pad")
		elif sim.ttb_ready() and not goal:
			name = "✗ " + name
		TextFit.draw(self, font, Vector2(14 + BAR, y - 3), name, HORIZONTAL_ALIGNMENT_LEFT, NAME - 6, 13, ink)
		if kb:
			TextFit.draw(self, font, Vector2(14 + BAR + NAME, y - 3), key_recipe(r), HORIZONTAL_ALIGNMENT_LEFT, KB_KEYS - 6, 12,
					ink if goal else DIM)
		for j in (COLS.size() if not kb else 0):
			_draw_cell(Vector2(col_x(j), y), cell(r, j), COLS[j][2], goal or not ThrowBundle.made_with(r, "pad"))
		if keys:
			TextFit.draw(self, font, Vector2(kx, y - 3), String(r.keys), HORIZONTAL_ALIGNMENT_LEFT, KEYS, 12,
					ink if String(r.keys) != "" else DIM)
	var fh := h - more
	var ly := fh - FOOT_H + 20.0
	var lx := 14.0
	if kb:
		TextFit.draw(self, font, Vector2(14, ly - 3), "Number pad: 4 LB  6 RB  7 LT  9 RT  2 X  8 Y  5 fake  0 clears.  Tap once on, again off; 7 and 9 come on at full,",
				HORIZONTAL_ALIGNMENT_LEFT, w - 28, 12, INK)
	for e in ([["hold", "held as it throws"], ["sweep", "swept from none to full"], ["alt", "or instead"]] if not kb else []):
		_draw_cell(Vector2(lx, ly), e[0], INK, true)
		TextFit.draw(self, font, Vector2(lx + CW + 2, ly - 3), e[1], HORIZONTAL_ALIGNMENT_LEFT, -1, 12, INK)
		lx += CW + 12.0 + font.get_string_size(e[1], HORIZONTAL_ALIGNMENT_LEFT, -1, 12).x
	TextFit.draw(self, font, Vector2(14, fh - 43), ("+ and − step the last one a quarter: one of the row's four boxes. Each row says what its keys do."
			if keyboard else "Hold the buttons, press the D-pad last; still holding it, move the trigger through its travel."),
			HORIZONTAL_ALIGNMENT_LEFT, w - 28, 12, DIM)
	if pad != null and pad.ttb_read != "":
		TextFit.draw(self, font, Vector2(14, fh - 26), "Last read: " + pad.ttb_read, HORIZONTAL_ALIGNMENT_LEFT, w - 28, 12, INK)
	TextFit.draw(self, font, Vector2(14, fh - 9), "Every other command: %s, then Help." % ("Esc" if keyboard else "Start"),
			HORIZONTAL_ALIGNMENT_LEFT, w - 28, 13, HEAD)
	if more > 0.0:
		TextFit.draw(self, font, Vector2(14, h - 9), "Every other throw: %s, Practice, \"The throw bundle, advanced\"." % ("Esc" if keyboard else "Start"),
				HORIZONTAL_ALIGNMENT_LEFT, w - 28, 13, HEAD)
	draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)
