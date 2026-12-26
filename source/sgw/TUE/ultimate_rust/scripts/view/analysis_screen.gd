# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

class_name AnalysisScreen
extends Control

const OPEN := Color(0.3, 0.95, 0.4)
const TIGHT := Color(1.0, 0.78, 0.25)
const COVERED := Color(0.95, 0.35, 0.3)
const MINE := Color(0.35, 0.6, 1.0)
const THEIRS := Color(0.95, 0.4, 0.35)

var info: Dictionary = {}
var selected := 0
var pick := 0
const GOOD := 0.6
var font: Font


func _ready() -> void:
	font = get_theme_default_font()
	set_anchors_preset(Control.PRESET_FULL_RECT)
	visible = false


func _process(_delta: float) -> void:
	if visible:
		size = get_viewport_rect().size
		queue_redraw()


func open(sim: UltimateMatch, t: int) -> void:
	info = Moment.read(sim, t)
	selected = 0
	pick = 0
	visible = true

func refresh(sim: UltimateMatch) -> void:
	var num := picked_number()
	info = Moment.read(sim, int(info.team))
	var mv: Array = info.get("moves", [])
	pick = 0
	for i in mv.size():
		if int(mv[i].number) == num:
			pick = i

func cycle(step: int) -> void:
	var n := _good().size()
	if n > 0:
		pick = (pick + step + n) % n

func _good() -> Array:
	var mv: Array = info.get("moves", [])
	if mv.is_empty():
		return []
	var top := float(mv[0].value)
	return mv.filter(func(m: Dictionary) -> bool: return m == mv[0] or float(m.value) >= top * GOOD)

func picked_number() -> int:
	var g := _good()
	return int(g[pick].number) if pick < g.size() else -1


func move(step: int) -> void:
	var n: int = (info.get("drills", []) as Array).size()
	if n > 0:
		selected = (selected + step + n) % n

func chosen() -> String:
	var d: Array = info.get("drills", [])
	return d[selected][0] if selected < d.size() else ""

func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), Color(0.02, 0.05, 0.04, 1.0))
	if info.is_empty():
		return
	var pad := 28.0
	var fw := size.x * 0.74 - pad * 1.5
	var fh := fw * Field.WIDTH / Field.LENGTH
	var fo := Vector2(pad, 96.0)
	var room_h := size.y - fo.y - 96.0
	if fh > room_h:
		fh = room_h
		fw = fh * Field.LENGTH / Field.WIDTH
	TextFit.draw(self, font, Vector2(pad, 52), "HINT: THIS MOMENT", HORIZONTAL_ALIGNMENT_LEFT, -1, 30, Color.WHITE)
	var hl := TextFit.wrap(font, _headline(), size.x - 2 * pad, 18)
	for i in hl.size():
		TextFit.draw(self, font, Vector2(pad, 80 + 22 * i), hl[i], HORIZONTAL_ALIGNMENT_LEFT, size.x - 2 * pad, 18, Color(1.0, 0.9, 0.55))
	fo.y += 22.0 * (hl.size() - 1)
	_draw_field(fo, Vector2(fw, fh))
	TextFit.draw(self, font, Vector2(pad, fo.y + fh + 30),
			"Tab / LB / RB: the next player   Enter / A / F4: take her   Esc / B: back as you were   Up / Down, P / X: practise",
			HORIZONTAL_ALIGNMENT_LEFT, fw, 15, Color(0.85, 0.95, 0.85))
	_draw_text(Vector2(fo.x + fw + pad, 110.0), size.x - fw - 3.0 * pad)


func _headline() -> String:
	var s: Array = info.score
	var side := "on offence" if info.on_offence else "on defence"
	var w := " · wind: %s" % info.wind if str(info.wind) != "" else ""
	var st := " · stall %d" % info.stall if int(info.stall) > 0 else ""
	return "%s %d - %d %s · you are %s%s%s" % [info.names[0], s[0], s[1], info.names[1], side, st, w]

func _draw_field(o: Vector2, sz: Vector2) -> void:
	var flip := float(info.dir) < 0.0
	var to := func(x: float, z: float) -> Vector2:
		var u := (x if not flip else -x) / Field.LENGTH + 0.5
		var v := z / Field.WIDTH + 0.5
		return o + Vector2(u * sz.x, v * sz.y)
	draw_rect(Rect2(o, sz), Color(0.18, 0.42, 0.22))
	var ez := sz.x * Field.ENDZONE / Field.LENGTH
	draw_rect(Rect2(o, Vector2(ez, sz.y)), Color(0.16, 0.36, 0.2))
	draw_rect(Rect2(o + Vector2(sz.x - ez, 0), Vector2(ez, sz.y)), Color(0.22, 0.5, 0.26))
	draw_rect(Rect2(o, sz), Color.WHITE, false, 2.0)
	draw_line(o + Vector2(ez, 0), o + Vector2(ez, sz.y), Color.WHITE, 2.0)
	draw_line(o + Vector2(sz.x - ez, 0), o + Vector2(sz.x - ez, sz.y), Color.WHITE, 2.0)
	TextFit.draw(self, font, o + Vector2(sz.x - 160, -8), "your attack →", HORIZONTAL_ALIGNMENT_RIGHT, 160, 14,
			Color(0.8, 1.0, 0.8))
	var mine: int = info.team
	var opts := {}
	for op: Dictionary in info.options:
		opts[int(op.number)] = op
	var h: Vector2 = info.get("holder_at", Vector2.INF)
	var holder_mine: bool = info.has("holder_team") and int(info.holder_team) == mine
	if h != Vector2.INF:
		for pl: Array in info.players:
			if int(pl[0]) != int(info.get("holder_team", -1)) or pl[4]:
				continue
			var op: Dictionary = opts.get(int(pl[1]), {})
			if op.is_empty():
				continue
			var col: Color = {"open": OPEN, "tight": TIGHT}.get(op.kind, COVERED)
			col.a = 0.85 if op.kind == "open" else 0.55
			draw_line(to.call(h.x, h.y), to.call(pl[2], pl[3]), col, 3.0 if op.kind == "open" else 2.0, true)
	for pl: Array in info.players:
		if pl.size() < 9 or int(pl[0]) == int(info.get("holder_team", -1)) or pl[5] == "mark":
			continue
		var g := Vector2(float(pl[6]) * (-1.0 if flip else 1.0), float(pl[7]))
		if g.length() < 0.1:
			continue
		var p0: Vector2 = to.call(pl[2], pl[3])
		var k := sz.x / Field.LENGTH * 6.0
		var wc := Color(1, 1, 1, 0.22) if pl[8] else Color(1.0, 0.3, 0.3, 0.3)
		var a := g.angle()
		draw_colored_polygon(PackedVector2Array([p0, p0 + Vector2.from_angle(a - 0.6) * k, p0 + Vector2.from_angle(a) * k * 1.1,
				p0 + Vector2.from_angle(a + 0.6) * k]), wc)
	for pl: Array in info.players:
		var p: Vector2 = to.call(pl[2], pl[3])
		var col := MINE if int(pl[0]) == mine else THEIRS
		var r := 11.0
		draw_circle(p, r, col)
		if pl[4]:
			draw_arc(p, r + 5, 0, TAU, 32, Color(1.0, 0.9, 0.3), 3.0, true)
			draw_circle(p + Vector2(r * 0.9, -r * 0.9), 5.0, Color.WHITE)
		TextFit.draw(self, font, p + Vector2(-12, 5), str(pl[1]), HORIZONTAL_ALIGNMENT_CENTER, 24, 12, Color.WHITE)
	var good := _good()
	for i in good.size():
		var m: Dictionary = good[i]
		for pl: Array in info.players:
			if int(pl[0]) == mine and int(pl[1]) == int(m.number):
				var at: Vector2 = to.call(pl[2], pl[3])
				var lit := i == pick
				draw_arc(at, 20.0 if lit else 16.0, 0, TAU, 40, Color(1.0, 0.9, 0.3) if lit else Color(0.4, 1.0, 0.5, 0.8),
						4.0 if lit else 2.0, true)
				if lit:
					var tw := minf(font.get_string_size(str(m.text), HORIZONTAL_ALIGNMENT_LEFT, -1, 16).x + 20, 420.0)
					var bx := Vector2(clampf(at.x + 26, o.x, o.x + sz.x - tw), clampf(at.y - 34, o.y, o.y + sz.y - 30))
					draw_rect(Rect2(bx, Vector2(tw, 28)), Color(0.05, 0.05, 0.05, 0.85))
					draw_rect(Rect2(bx, Vector2(tw, 28)), Color(1.0, 0.9, 0.3), false, 1.5)
					TextFit.draw(self, font, bx + Vector2(10, 20), "#%d: %s" % [m.number, m.text], HORIZONTAL_ALIGNMENT_LEFT,
							tw - 14, 16, Color.WHITE)


func _draw_key(at: Vector2) -> void:
	var items := [[MINE, "your team"], [THEIRS, "the other team"], [OPEN, "open lane"], [TIGHT, "tight"],
			[COVERED, "covered"], [Color(1.0, 0.45, 0.45), "wedge: where a defender looks (red: lost her player)"]]
	var x := at.x
	for it: Array in items:
		draw_circle(Vector2(x + 8, at.y - 5), 7, it[0])
		TextFit.draw(self, font, Vector2(x + 20, at.y), it[1], HORIZONTAL_ALIGNMENT_LEFT, -1, 15, Color(0.85, 0.9, 0.85))
		x += 30 + font.get_string_size(it[1], HORIZONTAL_ALIGNMENT_LEFT, -1, 15).x + 16
	var y := at.y + 36
	var off: bool = info.on_offence
	var lines: Array = []
	lines.append("Offence: %s stack. Defence: %s%s." % [info.play, info.defence,
			", forcing " + str(info.force) if info.defence == "person" else ""])
	if info.has("to_goal"):
		lines.append("The disc is %d m from the goal line it attacks, %d m from the nearer sideline."
				% [maxi(0, int(info.to_goal)), int(info.sideline)])
	for l: String in lines:
		y = _wrapped(l, Vector2(at.x, y), size.x * 0.55, 17, Color(0.9, 0.95, 0.9)) + 3
	var opts: Array = info.options
	if not opts.is_empty():
		y += 8
		var whose := "Your thrower's options" if off else "Their thrower's options (the danger)"
		TextFit.draw(self, font, Vector2(at.x, y), whose.to_upper(), HORIZONTAL_ALIGNMENT_LEFT, -1, 17, Color(0.6, 1.0, 0.6))
		y += 26
		for k in mini(4, opts.size()):
			var op: Dictionary = opts[k]
			var col: Color = {"open": OPEN, "tight": TIGHT}.get(op.kind, COVERED)
			var gain := int(op.gain)
			var txt := "#%d: %s, %s%d m %s, %.0f m from a defender%s" % [op.number, op.kind,
					"+" if gain >= 0 else "", gain, "upfield" if gain >= 0 else "(back)", op.sep,
					", a break" if op.brk else ""]
			y = _wrapped(txt, Vector2(at.x + 10, y), size.x * 0.54, 16, col) + 2


func _draw_text(at: Vector2, w: float) -> void:
	var y := at.y
	TextFit.draw(self, font, Vector2(at.x, y), "YOUR PLAYERS' MOVES", HORIZONTAL_ALIGNMENT_LEFT, -1, 20, Color(0.6, 1.0, 0.6))
	y += 30
	var good := _good()
	for i in mini(good.size(), 6):
		var m: Dictionary = good[i]
		y = _wrapped("#%d %s" % [m.number, m.text], Vector2(at.x, y), w, 15,
				Color(1.0, 0.9, 0.3) if i == pick else Color(0.85, 0.92, 0.85)) + 4
	y += 14
	TextFit.draw(self, font, Vector2(at.x, y), "WHAT GOOD TEAMS DO HERE", HORIZONTAL_ALIGNMENT_LEFT, -1, 18, Color(0.6, 1.0, 0.6))
	y += 30
	for idea: Array in info.ideas:
		y = _wrapped(str(idea[0]), Vector2(at.x, y), w, 18, Color(1.0, 0.9, 0.55))
		y = _wrapped(str(idea[1]), Vector2(at.x + 10, y), w - 10, 15, Color(0.88, 0.92, 0.88)) + 12
		if y > size.y - 260:
			break
	y = maxf(y + 10, size.y - 250)
	TextFit.draw(self, font, Vector2(at.x, y), "PRACTISE THIS (your match waits)", HORIZONTAL_ALIGNMENT_LEFT, -1, 20,
			Color(0.6, 1.0, 0.6))
	y += 14
	var drills: Array = info.get("drills", [])
	for k in drills.size():
		var ry := y + 10 + k * 40
		if k == selected:
			draw_rect(Rect2(Vector2(at.x - 6, ry), Vector2(w, 34)), Color(0.3, 0.9, 0.4, 0.35))
		TextFit.draw(self, font, Vector2(at.x + 6, ry + 24), str(drills[k][1]), HORIZONTAL_ALIGNMENT_LEFT, w - 12, 18,
				Color.WHITE if k == selected else Color(0.85, 0.85, 0.85))
	TextFit.draw(self, font, Vector2(at.x, size.y - 8),
			"Up / Down: choose   P / X: practise it",
			HORIZONTAL_ALIGNMENT_LEFT, w, 14, Color(0.75, 0.8, 0.75))

func _wrapped(text: String, at: Vector2, w: float, fs: int, col: Color) -> float:
	var words := text.split(" ")
	var line := ""
	var y := at.y
	for word in words:
		var tryl := word if line == "" else line + " " + word
		if font.get_string_size(tryl, HORIZONTAL_ALIGNMENT_LEFT, -1, fs).x > w and line != "":
			TextFit.draw(self, font, Vector2(at.x, y), line, HORIZONTAL_ALIGNMENT_LEFT, w, fs, col)
			y += fs + 6
			line = word
		else:
			line = tryl
	if line != "":
		TextFit.draw(self, font, Vector2(at.x, y), line, HORIZONTAL_ALIGNMENT_LEFT, w, fs, col)
		y += fs + 6
	return y
