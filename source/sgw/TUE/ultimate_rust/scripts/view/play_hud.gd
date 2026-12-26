# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

class_name PlayHud
extends Control

const MAP_W := 300.0
const MAP_H := MAP_W * Field.WIDTH / Field.LENGTH
const TEAM_COLOURS := [Color(0.95, 0.95, 1.0), Color(0.75, 0.15, 0.2)]

var sim: UltimateMatch
var pad: Gamepad
var net_min := false
var map_d := 1.0:
	set(v):
		map_d = v
		map_fwd = Vector3(v, 0, 0)
var seats_mode := false
var view_team := -1
var side_words: Array = ["LIGHT", "DARK"]
var map_fwd := Vector3(1, 0, 0)
var marks: Array = []
var team_cols: Array = [Color(0.95, 0.95, 1.0), Color(0.75, 0.15, 0.2)]
const MAP_VW := 170.0
const MAP_VH := MAP_VW * Field.LENGTH / Field.WIDTH
var pad2: Gamepad
var swap_pads := false
var turn_label := ""
var replay: Replay
var fade: Texture2D
var aim := Vector3.ZERO
var aiming := false
var throw_text := ""
var pad_on := false
var keys: KeyThrow
var keys_note := ""
var fkeys := false
var keys_advanced := false
const FKEY_NAMES := {"1": "F1", "2": "F2", "3": "F3", "4": "F4", "5": "F5", "6": "F6", "7": "F7", "8": "F8", "9": "F9",
		"0": "F10", ".": "F11", "Ent": "F12", "/": "⇧F1", "*": "⇧F2", "-": "⇧F3", "+": "⇧F4", "Num": "F-keys"}
var throw_paused := false
var oob_warn := false
var font: Font
var banner := ""
var banner_sub := ""
var banner_left := 0.0
var watch_note := ""
var end_lines: Array = []
var _bottom: Array = []
const BOTTOM_FOOT := 40.0
var toast := ""
var toast_left := 0.0
const TOAST_TIME := 1.6
var _goals_seen := -1
var _hits_seen := -1
const BANNER_TIME := 2.2


func _ready() -> void:
	font = get_theme_default_font()
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	set_anchors_preset(Control.PRESET_FULL_RECT)


func _process(delta: float) -> void:
	size = get_viewport_rect().size
	var real := delta / maxf(Engine.time_scale, 0.05)
	banner_left = maxf(0.0, banner_left - real)
	toast_left = maxf(0.0, toast_left - real)
	if sim != null:
		var g: int = sim.stats.goals
		var h: int = sim.tp_hits_total() if sim.practice == "throw" else -1
		if _goals_seen >= 0 and g > _goals_seen and sim.holder != null:
			banner = "GOAL!"
			banner_sub = "%s #%d" % [sim.names[sim.holder.team], sim.holder.number]
			if sim.practice == "":
				banner_sub += "    %s %d – %d %s" % [sim.names[0], sim.score[0], sim.score[1], sim.names[1]]
			banner_left = BANNER_TIME
		elif _hits_seen >= 0 and h > _hits_seen:
			toast = "%s   %d this session" % ["In the basket!" if sim.tp_basket() else "Caught!", sim.pr_score.hits]
			toast_left = TOAST_TIME
		_goals_seen = g
		_hits_seen = h
	queue_redraw()

func _pad_label(seat: int) -> String:
	return "PAD %d" % ((seat + 1) if not swap_pads else (2 - seat))


func _draw() -> void:
	if sim == null:
		return
	_bottom = []
	if intro_text != "":
		var bw := 640.0
		var at := Vector2(size.x * 0.5 - bw * 0.5, size.y - 92)
		draw_rect(Rect2(at, Vector2(bw, 34)), Color(0.94, 0.94, 0.92, 0.92))
		draw_rect(Rect2(at, Vector2(8, 34)), Color(0.75, 0.12, 0.12))
		TextFit.draw(self, font, at + Vector2(20, 24), intro_text, HORIZONTAL_ALIGNMENT_LEFT, bw - 30, 17, Color(0.1, 0.1, 0.12))
		TextFit.draw(self, font, Vector2(size.x - 280, size.y - 24), "any key or button: skip", HORIZONTAL_ALIGNMENT_RIGHT, 260, 13,
				Color(1, 1, 1, 0.7))
		return
	if replay != null and replay.playing:
		_draw_replay()
		_draw_fade()
		return
	if watch_note != "":
		TextFit.draw(self, font, Vector2(24, 40), "%s %d  –  %d %s" % [sim.names[0], sim.score[0], sim.score[1], sim.names[1]],
				HORIZONTAL_ALIGNMENT_LEFT, -1, 30, Color.WHITE)
		draw_rect(Rect2(Vector2(0, size.y - 44), Vector2(size.x, 44)), Color(0, 0, 0, 0.5))
		TextFit.draw(self, font, Vector2(0, size.y - 16), watch_note, HORIZONTAL_ALIGNMENT_CENTER, size.x, 17, Color(1.0, 0.92, 0.6))
		return
	if not sim.ttb:
		_draw_map_v(Vector2.ZERO)
	var two := pad2 != null and sim.two_players() and not net_min
	var wheel := Vector2(size.x - 205.0, size.y - 350.0)
	if sim.ttb:
		wheel = Vector2(40.0, size.y - 560.0)
	if sim.human_team >= 0 and not (seats_mode and (pad == null or pad.team < 0)) and sim.phase != UltimateMatch.Phase.OVER:
		if dlg_rows.is_empty():
			_draw_throw(wheel, pad, pad.team if seats_mode and pad.team >= 0 else sim.human_team,
					"" if net_min else (_pad_label(0) + "  " + sim.names[sim.human_team] if two else turn_label))
	if two:
		_draw_throw(Vector2(size.x - 205 - 400, size.y - 350), pad2, sim.human_team2, _pad_label(1) + "  " + sim.names[sim.human_team2])
	if oob_warn and aiming:
		TextFit.draw(self, font, Vector2(size.x * 0.5 - 400, 190), "OUT OF BOUNDS" if net_min else "OUT OF BOUNDS: she would catch it out. Cancel the throw, or throw it anyway",
				HORIZONTAL_ALIGNMENT_CENTER, 800, 22, Color(1.0, 0.3, 0.25))
	if throw_paused:
		TextFit.draw(self, font, Vector2(size.x * 0.5 - 250, 150), "HELD" if net_min else "HELD STILL WHILE YOU MAKE THE THROW", HORIZONTAL_ALIGNMENT_CENTER,
				500, 20, Color(1.0, 0.9, 0.4))
	if not sim.ttb:
		_draw_wind(Vector2(size.x - 95, 200))
	for g: Gamepad in ([pad, pad2] if two else [pad]):
		if g != null and g.menu_open:
			_draw_menu(g)
		if g != null and g.calls_open:
			_draw_calls(g)
	if sim.d_human() >= 0 and not net_min and not sim.huddle_open and not (sim.phase == UltimateMatch.Phase.LINE_UP
			and sim.pulling_team() == sim.d_human()):
		_draw_defence(Vector2(size.x * 0.5, 222))
	if sim.pickup and sim.spirit_open:
		_draw_spirit()
	if sim.huddle_open and not (sim.pickup and sim.spirit_open):
		if two:
			var hw := minf(size.x * 0.48, 800.0 if sim.pickup else 640.0)
			_draw_huddle(sim.human_team, pad, size.x * 0.25, hw, _pad_label(0))
			_draw_huddle(sim.human_team2, pad2, size.x * 0.75, hw, _pad_label(1))
		else:
			_draw_huddle(view_team if view_team >= 0 else sim.human_team, pad, size.x * 0.5, 800.0 if sim.pickup else 640.0, "")
	elif sim.pull_aiming and sim.is_human(sim.pulling_team()):
		var pg: Gamepad = pad2 if two and sim.pulling_team() == sim.human_team2 else pad
		_draw_pull_menu(("%s, %s's PULL" % [_pad_label(pg.seat), sim.names[sim.pulling_team()]]) if two and pg != null else "YOUR PULL")
	if sim.ttb:
		pass
	elif sim.tp_preview:
		_draw_note("PREVIEW: each throw shows its flight as a blue ribbon      L3 again, R3 or G: throw for real", 0.0, Color(0.55, 0.75, 1.0))
	elif sim.practice == "throw" and sim.tp_basket():
		_draw_note("L3 (click the left stick) or G: preview the flight as a blue ribbon, without throwing", 0.0,
				Color(0.55, 0.75, 1.0, 0.75))
	var cp := sim.call_prompt()
	var ce := sim.call_explain()
	if ce != "" and not net_min:
		_draw_note(ce, 0.355, Color(1.0, 0.92, 0.75))
	if cp != "":
		_draw_note(cp, 0.30, Color(1.0, 0.8, 0.4))
	else:
		var lines: Array = []
		for g: Gamepad in ([pad, pad2] if two else [pad]):
			sim.acting = g.team_of(sim) if g != null and two else -1
			var can := sim.human_can_call()
			sim.acting = -1
			if can != "":
				var key := "Y" if g != null and g.scheme == "simple" else ("V" if keys != null and g == pad else "R3")
				lines.append((_pad_label(g.seat) + "  " if two else "") + "%s: %s" % [key, can])
		if not lines.is_empty():
			_draw_note("      ".join(lines), 0.30, Color(1.0, 0.8, 0.4))
		elif not two and not net_min:
			var ph := sim.practice_hint()
			if ph != "":
				_draw_note(ph, 0.30, Color(0.65, 0.95, 0.7))
	if sim.faking > 0.0 and sim.holder != null and sim.is_human(sim.offence) and sim.fake_kind != "":
		var what := {"huck": "FAKE: the huck", "pivot": "FAKE", "dump": "FAKE: the dump", "over": "FAKE: over the top",
				"the other way": "FAKE the other way"}
		_bottom.append([what.get(sim.fake_kind, "FAKE"), Color(1.0, 0.9, 0.3), 26])
	if banner_left > 0.0:
		_draw_banner()
	elif sim.practice != "" and sim.phase == UltimateMatch.Phase.GOAL and sim.pr_result != "":
		var col := Color(0.6, 1.0, 0.6) if sim.pr_result.begins_with("STOPPED") or sim.pr_result.begins_with("GOAL") \
				or sim.pr_result.begins_with("CAUGHT") else Color(1.0, 0.75, 0.5)
		_bottom.append([sim.pr_result, col, 26])
	if not dlg_rows.is_empty():
		_draw_dialog()
	if sim.phase == UltimateMatch.Phase.OVER and not end_lines.is_empty() and not net_min:
		_bottom.append(["FINAL:  %s %d  –  %d %s" % [sim.names[0], sim.score[0], sim.score[1], sim.names[1]], Color(1.0, 0.85, 0.3), 24])
		for l: String in end_lines:
			_bottom.append([l, Color.WHITE, 17])
	if toast_left > 0.0:
		var ta := clampf(toast_left / 0.3, 0.0, 1.0)
		_bottom.append([toast, Color(1.0, 0.9, 0.4, ta), 20])
	var sh := sim.shout_shown()
	if not sh.is_empty():
		var who: PlayerState = sh.by
		var fade := clampf(1.0 - (sim.clock - float(sh.t)) / UltimateMatch.SHOUT_SHOW, 0.0, 1.0)
		_bottom.append(["%s #%d: %s" % [String(sim.names[who.team]).to_upper(), who.number, String(sh.text).to_upper()],
				Color(1.0, 0.55, 0.3, 0.35 + 0.65 * fade), 30])
	_draw_bottom()
	_draw_fade()

func _draw_bottom() -> void:
	if _bottom.is_empty():
		return
	var left := 360.0 if size.x > 1100.0 else 20.0
	var right := size.x - (330.0 if size.x > 1100.0 else 20.0)
	var w := right - left
	var h := 12.0
	for e: Array in _bottom:
		h += float(e[2]) + 10.0
	var y0 := size.y - BOTTOM_FOOT - h
	draw_rect(Rect2(Vector2(left, y0), Vector2(w, h)), Color(0, 0, 0, 0.5))
	var y := y0 + 6.0
	for e: Array in _bottom:
		y += float(e[2]) + 4.0
		TextFit.draw(self, font, Vector2(left, y), String(e[0]), HORIZONTAL_ALIGNMENT_CENTER, w, int(e[2]), e[1])
		y += 6.0

var dlg_rows: Array = []
var dlg_sel := 1
var _dlg_rects: Array = []


func dlg_row_at(p: Vector2) -> int:
	for i in _dlg_rects.size():
		if (_dlg_rects[i] as Rect2).has_point(p):
			return i
	return -1

func _draw_dialog() -> void:
	var w := 560.0
	var rh := 34.0
	var h := 148.0 + dlg_rows.size() * rh + 40.0
	var o := Vector2(size.x * 0.5 - w * 0.5, size.y * 0.16)
	if sim.ttb:
		o.x = 30.0
	draw_rect(Rect2(o, Vector2(w, h)), Color(0.04, 0.08, 0.06, 0.9))
	draw_rect(Rect2(o, Vector2(w, h)), Color(0.4, 1.0, 0.5, 0.8), false, 2.0)
	TextFit.draw(self, font, o + Vector2(0, 34), sim.session_name(), HORIZONTAL_ALIGNMENT_CENTER, w, 20, Color(1.0, 0.9, 0.5))
	var n := sim.pr_points.size()
	var line := ("This session: %d of 100 over %d play%s" % [sim.session_score(), n, "" if n == 1 else "s"]) if n > 0 \
			else "This session: not scored yet"
	TextFit.draw(self, font, o + Vector2(0, 62), line + ("" if sim.ttb else "   ·   a win scores %d now" % int(round(100.0 * sim.pr_difficulty()))),
			HORIZONTAL_ALIGNMENT_CENTER, w, 15, Color(0.85, 0.95, 0.85))
	if sim.pr_intro != "":
		draw_multiline_string(font, o + Vector2(20, 90), sim.pr_intro, HORIZONTAL_ALIGNMENT_CENTER, w - 40, 14, 2,
				Color(0.8, 0.85, 0.8))
	_dlg_rects = []
	for i in dlg_rows.size():
		var r: Array = dlg_rows[i]
		var y := o.y + 134.0 + i * rh
		var on := bool(r[2])
		_dlg_rects.append(Rect2(Vector2(o.x + 20, y), Vector2(w - 40, rh - 4)))
		if i == dlg_sel:
			draw_rect(Rect2(Vector2(o.x + 20, y), Vector2(w - 40, rh - 4)), Color(0.3, 0.9, 0.4, 0.35))
		var ink := (Color.WHITE if i == dlg_sel else Color(0.88, 0.88, 0.88)) if on else Color(0.5, 0.52, 0.55)
		TextFit.draw(self, font, Vector2(o.x + 36, y + rh * 0.66), String(r[0]), HORIZONTAL_ALIGNMENT_LEFT, w * 0.45, 19, ink)
		var val := String(r[1])
		if i >= 3 and on:
			val = "◀  " + val.to_upper() + "  ▶"
		TextFit.draw(self, font, Vector2(o.x + w * 0.42, y + rh * 0.66), val, HORIZONTAL_ALIGNMENT_RIGHT, w * 0.58 - 36, 17,
				Color(0.9, 0.95, 0.6) if on else Color(0.5, 0.52, 0.55))
	TextFit.draw(self, font, Vector2(o.x, o.y + h - 16), "▲▼ choose   ◀▶ change   A / Enter / click: do it   R: replay", HORIZONTAL_ALIGNMENT_CENTER,
			w, 14, Color(0.75, 0.8, 0.75))


func _draw_choice() -> void:
	var can := replay != null and replay.can_start(sim)
	_bottom.append([("◀  instant replay" if can else "") + "        next play  ▶" + ("        ▲  the next session" if sim.level_next
			else "") + "        (D-pad or arrows)", Color.WHITE, 20])

func _draw_replay() -> void:
	var w := 300.0
	var top := Rect2(Vector2((size.x - w) * 0.5, 16), Vector2(w, 40))
	draw_rect(top, Color(0, 0, 0, 0.45))
	TextFit.draw(self, font, Vector2(top.position.x, top.position.y + 28), "REPLAY", HORIZONTAL_ALIGNMENT_CENTER, w, 24,
			Color(1, 1, 1, 0.92))
	TextFit.draw(self, font, Vector2(top.position.x, top.position.y + 58), "R or R3 ends it" + ("  (or A)" if replay.label != "" else ""),
			HORIZONTAL_ALIGNMENT_CENTER, w, 14, Color(1, 1, 1, 0.6))
	if replay.label != "":
		draw_rect(Rect2(Vector2(24, size.y - 96), Vector2(420, 40)), Color(0, 0, 0, 0.45))
		TextFit.draw(self, font, Vector2(36, size.y - 68), replay.label, HORIZONTAL_ALIGNMENT_LEFT, 400, 22, Color(1.0, 0.9, 0.5))

func _draw_fade() -> void:
	if replay != null and replay.trans == "dissolve" and fade != null:
		draw_texture_rect(fade, Rect2(Vector2.ZERO, size), false,
				Color(1, 1, 1, clampf(1.0 - replay.trans_t / Replay.DISSOLVE, 0.0, 1.0)))

func _draw_banner() -> void:
	var a := clampf(banner_left / 0.4, 0.0, 1.0)
	_bottom.append([banner, Color(1.0, 0.85, 0.25, a), 44])
	if banner_sub != "":
		_bottom.append([banner_sub, Color(1, 1, 1, a), 18])

func _map_point(o: Vector2, p: Vector3) -> Vector2:
	return o + Vector2((p.x / Field.LENGTH + 0.5) * MAP_W, (0.5 - p.z / Field.WIDTH) * MAP_H)


func _draw_map(o: Vector2) -> void:
	draw_rect(Rect2(o - Vector2(4, 4), Vector2(MAP_W + 8, MAP_H + 8)), Color(0, 0, 0, 0.55))
	draw_rect(Rect2(o, Vector2(MAP_W, MAP_H)), Color(0.15, 0.45, 0.2, 0.85))
	var ez := Field.ENDZONE / Field.LENGTH * MAP_W
	draw_rect(Rect2(o, Vector2(ez, MAP_H)), Color(0.1, 0.35, 0.15, 0.9))
	draw_rect(Rect2(o + Vector2(MAP_W - ez, 0), Vector2(ez, MAP_H)), Color(0.1, 0.35, 0.15, 0.9))
	draw_rect(Rect2(o, Vector2(MAP_W, MAP_H)), Color(1, 1, 1, 0.7), false, 1.5)
	draw_line(o + Vector2(ez, 0), o + Vector2(ez, MAP_H), Color(1, 1, 1, 0.7), 1.5)
	draw_line(o + Vector2(MAP_W - ez, 0), o + Vector2(MAP_W - ez, MAP_H), Color(1, 1, 1, 0.7), 1.5)
	if sim.practice == "throw":
		for w: Dictionary in sim.walls:
			var half: Vector3 = Vector3(0, 0, -w.size.z * 0.5).rotated(Vector3.UP, w.yaw)
			draw_line(_map_point(o, w.c - half), _map_point(o, w.c + half), Color(0.7, 0.9, 1.0), 2.5)
		if sim.tp_basket():
			draw_circle(_map_point(o, sim.basket), 4.5, Color(1.0, 0.55, 0.1))
	for t in 2:
		for p: PlayerState in sim.teams[t]:
			if p.benched:
				continue
			var q := _map_point(o, p.pos)
			draw_circle(q, 4.0, TEAM_COLOURS[t])
			if p == sim.holder:
				draw_arc(q, 7.0, 0, TAU, 20, Color(1, 0.9, 0.2), 2.0)
			elif p == sim.human:
				draw_arc(q, 7.0, 0, TAU, 20, Color(1, 1, 1), 1.5)
	draw_circle(_map_point(o, sim.disc.pos), 2.5, Color(1, 1, 0.6))
	if aiming and sim.holder != null:
		var a := _map_point(o, aim)
		draw_line(_map_point(o, sim.holder.pos), a, Color(0.4, 1.0, 0.5, 0.8), 1.5)
		draw_arc(a, 5.0, 0, TAU, 16, Color(0.4, 1.0, 0.5), 2.0)
	var arrow := (sim.names[0] + " →") if sim.dir[0] > 0 else ("← " + sim.names[0])
	TextFit.draw(self, font, o + Vector2(0, -8), arrow, HORIZONTAL_ALIGNMENT_LEFT, -1, 14, Color.WHITE)

var throw_panel := true

func _draw_throw(o: Vector2, g: Gamepad, team: int, title: String) -> void:
	if keys != null and g == pad and not throw_panel:
		return
	if keys != null and g == pad:
		_draw_keys(o, g, team)
		return
	var c := o + Vector2(75, 85)
	draw_circle(c, 78.0, Color(0, 0, 0, 0.5))
	draw_arc(c, 78.0, 0, TAU, 48, Color(0.4, 0.8, 1.0, 0.7), 2.0)
	if title != "":
		TextFit.draw(self, font, Vector2(o.x - 150, o.y - 78), title, HORIZONTAL_ALIGNMENT_RIGHT, 300, 18, Color(0.6, 1.0, 0.6))
	var on_o := sim.offence == team
	draw_rect(Rect2(c - Vector2(13, 48), Vector2(26, 96)), Color(0.25, 0.25, 0.28))
	draw_rect(Rect2(c - Vector2(48, 13), Vector2(96, 26)), Color(0.25, 0.25, 0.28))
	var arms := [["hammer", "read hammer", Vector2(0, -60)], ["dump", "read dump", Vector2(0, 68)],
			["backhand", "read bh", Vector2(-62, 4)], ["forehand", "read fh", Vector2(62, 4)]]
	for a in arms:
		var lit: bool = not on_o and sim.mark_guess == a[0]
		var label: String = a[0] if on_o else a[1]
		if on_o and a[0] == "dump" and g != null and g.y_down:
			label = "floater"
		TextFit.draw(self, font, c + a[2] - Vector2(50, 0), label, HORIZONTAL_ALIGNMENT_CENTER, 100, 13,
				Color(1.0, 0.85, 0.3) if lit else Color.WHITE)
	if not on_o:
		var t := team
		var f := sim.force_now(t)
		var what := "zone" if sim.defence[t] == "zone" else ("man, " + ("trap" if f == "trap" else
				("straight up" if f == "straight" else "force " + f)))
		if net_min:
			return
		TextFit.draw(self, font, Vector2(o.x - 150, o.y - 34), "Defence: " + what, HORIZONTAL_ALIGNMENT_RIGHT, 300, 18, Color.WHITE)
		var on := ("  poach ON" if sim.poach[t] else "") + ("  no deep ON" if sim.no_deep[t] else "") \
				+ ("  I've got deep" if sim.deep_by[t] != null else "")
		var simple: bool = g != null and g.scheme == "simple"
		var marking := sim.human != null and sim.human == sim._marker()
		var keys := "A play the disc  B nearest  X switch!" if simple else ("Y tight  X strike  B deny high  A up!   LB/RB defender"
				if marking else "A up!  B switch!  X I've got deep  Y poach  LB/RB defender")
		var kx := minf(c.x, size.x - 208.0)
		TextFit.draw(self, font, Vector2(kx - 200, c.y + 116), keys + on, HORIZONTAL_ALIGNMENT_CENTER, 400, 13, Color.WHITE)
		TextFit.draw(self, font, Vector2(kx - 200, c.y + 134), ("Back held: the calls" if simple else
				"LT lay out  RT jump  LB/RB defender  L3 the mark  Back held: calls"),
				HORIZONTAL_ALIGNMENT_CENTER, 400, 12, Color(0.8, 0.85, 0.8))
		return
	if g != null:
		for i in 2:
			var v: float = g.lt if i == 0 else g.rt
			var bx := c.x - 78.0 + i * 120.0
			draw_rect(Rect2(Vector2(bx, c.y + 104), Vector2(36, 8)), Color(0.15, 0.15, 0.18))
			draw_rect(Rect2(Vector2(bx, c.y + 104), Vector2(36.0 * v, 8)), Color(0.4, 1.0, 0.5))
			var lt_name := ("LT bent bounce" if g.x_down else "LT hook high") if g.lb_down or g.rb_down else "LT bounce"
			if not net_min:
				TextFit.draw(self, font, Vector2(bx - 10, c.y + 126), lt_name if i == 0 else "RT more", HORIZONTAL_ALIGNMENT_LEFT, -1, 12, Color.WHITE)
		var holding := sim.phase == UltimateMatch.Phase.HOLD and not sim.huddle_open and sim.offence == team
		if g.x_down and holding:
			TextFit.draw(self, font, Vector2(c.x - 60, c.y + 144), "X: LOW RELEASE", HORIZONTAL_ALIGNMENT_CENTER, 120, 14, Color(1.0, 0.9, 0.3))
		elif g.y_down and holding:
			TextFit.draw(self, font, Vector2(c.x - 60, c.y + 144), "Y: HIGH RELEASE", HORIZONTAL_ALIGNMENT_CENTER, 120, 14, Color(1.0, 0.9, 0.3))
	if net_min:
		return
	TextFit.draw(self, font, Vector2(o.x - 150, o.y - 34), "Throw: " + throw_text, HORIZONTAL_ALIGNMENT_RIGHT, 300, 18, Color.WHITE)
	if g != null and g.snapped != null:
		var q := g.snapped
		TextFit.draw(self, font, Vector2(o.x - 250, o.y - 56), "locked: #%d%s, %s" % [q.number,
				(" (%s)" % PlayerState.KIND_NAMES[q.kind]) if q.kind != "" else "", "cutting" if sim.is_cutting(q) else "open"],
				HORIZONTAL_ALIGNMENT_RIGHT, 400, 15, Color(0.7, 1.0, 0.9))

const KEY_W := 50.0
const KEY_H := 40.0
const KEY_GAP := 4.0


func _key_box(at: Vector2, w: float, h: float, cap: String, what: String, lit: bool, pips := -2) -> void:
	var r := Rect2(at, Vector2(w, h))
	draw_rect(r, Color(1.0, 0.85, 0.3, 0.85) if lit else Color(0.12, 0.13, 0.16, 0.82))
	draw_rect(r, Color(0.6, 0.65, 0.7, 0.9), false, 1.0)
	var ink := Color(0.05, 0.05, 0.05) if lit else Color.WHITE
	if fkeys:
		var first := cap.split(" ")[0]
		if FKEY_NAMES.has(first):
			cap = FKEY_NAMES[first] + cap.substr(first.length())
	TextFit.draw(self, font, at + Vector2(4, 13), cap, HORIZONTAL_ALIGNMENT_LEFT, w - 6, 12, Color(ink, 0.75))
	var lines := what.split("\n")
	for i in lines.size():
		TextFit.draw(self, font, at + Vector2(0, 26 + i * 11), lines[i], HORIZONTAL_ALIGNMENT_CENTER, w, 10, ink)
	if pips >= -1:
		for i in 4:
			var on := i <= pips
			draw_rect(Rect2(at + Vector2(w - 9, h - 7 - i * 7), Vector2(5, 5)),
					Color(0.1, 0.5, 0.2) if on else Color(ink, 0.25))


var tight := false
var intro_text := ""


func _draw_keys(o: Vector2, g: Gamepad, team: int) -> void:
	var on_o := sim.offence == team
	var k := keys
	var base := Vector2(size.x - 4.0 * (KEY_W + KEY_GAP) - 20.0, o.y - 20.0)
	if sim.ttb:
		base = Vector2(3.0 * (KEY_W + KEY_GAP) + 46.0, size.y - 5.0 * (KEY_H + KEY_GAP) - 60.0)
	var cell := func(col: int, row: int) -> Vector2:
		return base + Vector2(col * (KEY_W + KEY_GAP), row * (KEY_H + KEY_GAP))
	draw_rect(Rect2(base - Vector2(3.0 * (KEY_W + KEY_GAP) + 26, 26), Vector2(7.0 * (KEY_W + KEY_GAP) + 36,
			5.0 * (KEY_H + KEY_GAP) + 34)), Color(0, 0, 0, 0.45))
	if not net_min:
		TextFit.draw(self, font, base + Vector2(-3.0 * (KEY_W + KEY_GAP) - 18, -9), (("KEYBOARD: the six throws, a key each (hold, let go); %s: every throw" % ("Shift+F1" if fkeys else "num /"))
			if not keys_advanced else ("KEYBOARD: the arrows throw (hold, let go), the %s the pad" % ("F-keys" if fkeys else "number pad")))
			if on_o else ("KEYBOARD: the arrows run, the %s defend (at once)" % ("F-keys" if fkeys else "number pad keys")), HORIZONTAL_ALIGNMENT_LEFT, -1, 12,
			Color(0.75, 0.95, 0.8))
	var bump := k.lb or k.rb
	var floater := k.y and on_o
	var dn := "floater" if floater else "dump"
	if k.rt_level >= 0 and on_o:
		dn = "high\ncloud" if k.y else "cloud"
	var t: Dictionary
	if on_o:
		t = {"7": ["LT", "hook\nhigh" if bump else "bounce", k.lt_level >= 0, k.lt_level],
			"8": ["Y", "high", k.y, -2], "9": ["RT", "▼: cloud" if k.arrow == KEY_DOWN or floater else "more", k.rt_level >= 0, k.rt_level],
			"4": ["LB", "inside-\nout", k.lb, -2], "5": ["A", "fake" if k.arrow != 0 or k.fake else "pivot\nfake", k.fake, -2],
			"6": ["RB", "outside-\nin", k.rb, -2], "1": ["", "", false, -2], "2": ["X", "low", k.x, -2],
			"3": ["B", "calls", g.calls_open, -2], "0": ["", "clear", false, -2], ".": ["L3", "aim\n12 m", false, -2],
			"-": ["", "level\n−", false, -2], "+": ["", "level\n+", false, -2], "Ent": ["RS", "next\ncut", false, -2]}
	else:
		var pose := String(sim.mark_pose[team]) if team >= 0 else ""
		var f := sim.force_now(team) if team >= 0 else ""
		var zone := team >= 0 and sim.defence[team] == "zone"
		t = {"7": ["", "lay out", false, -2], "8": ["", "tight\nand low", pose == "tight", -2],
			"9": ["", "jump", false, -2], "4": ["", "force\nbackhand", not zone and f == "backhand", -2],
			"5": ["", "take\nmouse's", false, -2], "6": ["", "force\nforehand", not zone and f == "forehand", -2],
			"1": ["", "Switch!", false, -2], "2": ["", "strike", pose == "strike", -2],
			"3": ["", "deny\nhigh", pose == "deny_high", -2], "0": ["", "Up!", false, -2],
			".": ["", "the\nmark", false, -2], "-": ["", "man", team >= 0 and not zone, -2],
			"+": ["", "trap", not zone and f == "trap", -2], "Ent": ["", "", false, -2],
			"/": ["", "straight\nup", not zone and f == "straight", -2], "*": ["", "zone", zone, -2]}
	var simple := on_o and not keys_advanced
	if simple:
		var held := func(kk: int) -> bool: return Input.is_physical_key_pressed(kk)
		for kk in t:
			t[kk] = ["", "", false, -2]
		t["1"] = ["", "low\nbackhand", held.call(KEY_KP_1), -2]
		t["3"] = ["", "low\nforehand", held.call(KEY_KP_3), -2]
		t["7"] = ["", "o-in hook\nbackhand", held.call(KEY_KP_7), -2]
		t["9"] = ["", "o-in hook\nforehand", held.call(KEY_KP_9), -2]
		t["/"] = ["", "Advanced", false, -2]
	elif on_o:
		t["/"] = ["", "the six", false, -2]
	var place := {"7": [0, 1], "8": [1, 1], "9": [2, 1], "4": [0, 2], "5": [1, 2], "6": [2, 2], "1": [0, 3], "2": [1, 3],
		"3": [2, 3], ".": [2, 4], "-": [3, 0]}
	for key: String in place:
		var e: Array = t[key]
		var at: Vector2 = cell.call(place[key][0], place[key][1])
		_key_box(at, KEY_W, KEY_H, key + ("  " + e[0] if e[0] != "" else ""), e[1], e[2], e[3])
	_key_box(cell.call(0, 4), 2 * KEY_W + KEY_GAP, KEY_H, "0", t["0"][1], false)
	_key_box(cell.call(3, 1), KEY_W, 2 * KEY_H + KEY_GAP, "+", t["+"][1], t["+"][2])
	_key_box(cell.call(3, 3), KEY_W, 2 * KEY_H + KEY_GAP, "Ent" + ("  RS" if on_o else ""), t["Ent"][1], false)
	for i in 3:
		var nk: String = ["Num", "/", "*"][i]
		var ne: Array = t.get(nk, ["", "", false])
		_key_box(cell.call(i, 0), KEY_W, KEY_H, nk, ne[1], ne[2])
	var ax := base.x - 3.0 * (KEY_W + KEY_GAP) - 14.0
	var ay := base.y + 3.0 * (KEY_H + KEY_GAP)
	var arrows := [[KEY_UP, "▲", ("" if simple else "hammer") if on_o else "run", 1, 0], [KEY_LEFT, "◀", "backhand" if on_o else "run", 0, 1],
		[KEY_DOWN, "▼", ("" if simple else dn) if on_o else "run", 1, 1], [KEY_RIGHT, "▶", "forehand" if on_o else "run", 2, 1]]
	for a in arrows:
		var at := Vector2(ax + a[3] * (KEY_W + KEY_GAP), ay + a[4] * (KEY_H + KEY_GAP))
		var lit: bool = k.arrow == a[0] or (not on_o and Input.is_physical_key_pressed(a[0]))
		_key_box(at, KEY_W, KEY_H, a[1], a[2], lit)
	_key_box(Vector2(ax, ay), KEY_W, KEY_H, "Tab", "next\nplayer", Input.is_physical_key_pressed(KEY_TAB))
	_key_box(Vector2(ax + 2.0 * (KEY_W + KEY_GAP), ay), KEY_W, KEY_H, "C", "camera", Input.is_physical_key_pressed(KEY_C))
	if net_min:
		if keys_note != "":
			TextFit.draw(self, font, Vector2(base.x - 400, base.y + 5.0 * (KEY_H + KEY_GAP) + 8.0), keys_note,
					HORIZONTAL_ALIGNMENT_RIGHT, 600, 14, Color(1.0, 0.9, 0.4))
		return
	if on_o:
		TextFit.draw(self, font, Vector2(ax, ay - 46), "mouse: aim", HORIZONTAL_ALIGNMENT_LEFT, -1, 12, Color(0.8, 0.85, 0.8))
	TextFit.draw(self, font, Vector2(ax, ay - 30), "right-click: lock on" if on_o else ("mouse + F5: take that player" if fkeys else "mouse + 5: take that player"),
			HORIZONTAL_ALIGNMENT_LEFT, -1, 12, Color(0.8, 0.85, 0.8))
	if on_o:
		TextFit.draw(self, font, Vector2(ax, ay - 14), "F12: next cut" if fkeys else "num Ent: next cut", HORIZONTAL_ALIGNMENT_LEFT, -1, 12,
				Color(0.8, 0.85, 0.8))
	TextFit.draw(self, font, Vector2(ax, ay - 62 if on_o else ay - 46), "SPACE: TIGHT VIEW, 25%  ON" if tight else "Space: tight view, 25%",
			HORIZONTAL_ALIGNMENT_LEFT, -1, 12 if not tight else 14, Color(1.0, 0.85, 0.3) if tight else Color(0.8, 0.85, 0.8))
	var foot := base.y + 5.0 * (KEY_H + KEY_GAP) + 4.0
	if keys_note != "":
		TextFit.draw(self, font, Vector2(base.x - 400, foot + 4), keys_note, HORIZONTAL_ALIGNMENT_RIGHT, 600, 14, Color(1.0, 0.9, 0.4))
	if on_o:
		TextFit.draw(self, font, Vector2(base.x - 400, base.y - 34), "Throw: " + throw_text, HORIZONTAL_ALIGNMENT_RIGHT, 600, 18, Color.WHITE)
	else:
		var f := sim.force_now(team)
		var what := "zone" if sim.defence[team] == "zone" else ("man, " + ("trap" if f == "trap" else
				("straight up" if f == "straight" else "force " + f)))
		TextFit.draw(self, font, Vector2(base.x - 400, base.y - 34), "Defence: " + what, HORIZONTAL_ALIGNMENT_RIGHT, 600, 18, Color.WHITE)

func _draw_menu(g: Gamepad) -> void:
	var items := g.menu_items()
	var w := 360.0
	var h := 70.0 + items.size() * 34.0
	var o := Vector2(size.x * 0.5 - w * 0.5, size.y * 0.5 - h * 0.5)
	draw_rect(Rect2(o, Vector2(w, h)), Color(0.04, 0.1, 0.07, 0.9))
	draw_rect(Rect2(o, Vector2(w, h)), Color(0.4, 1.0, 0.5, 0.8), false, 2.0)
	TextFit.draw(self, font, o + Vector2(0, 32), "CALLS" if g.menu_defence else "SET PLAYS", HORIZONTAL_ALIGNMENT_CENTER, w, 22, Color.WHITE)
	for i in items.size():
		var y := o.y + 52.0 + i * 34.0
		if i == g.menu_sel:
			draw_rect(Rect2(Vector2(o.x + 20, y), Vector2(w - 40, 30)), Color(0.3, 0.9, 0.4, 0.35))
		var name: String = (UltimateMatch.DEF_NAMES if g.menu_defence else UltimateMatch.SET_NAMES)[items[i]]
		TextFit.draw(self, font, Vector2(o.x, y + 22), name, HORIZONTAL_ALIGNMENT_CENTER, w, 18, Color.WHITE)
	TextFit.draw(self, font, Vector2(o.x, o.y + h - 6), "left stick: choose   B: run it   Guide or Back: close", HORIZONTAL_ALIGNMENT_CENTER, w, 12,
			Color(0.75, 0.8, 0.75))

func _draw_calls(g: Gamepad) -> void:
	var c := Vector2(size.x * 0.5, size.y * 0.42)
	var spots := {"Y": Vector2(0, -70), "X": Vector2(-150, 0), "B": Vector2(150, 0), "A": Vector2(0, 70)}
	var colours := {"Y": Color(0.95, 0.8, 0.2), "X": Color(0.3, 0.55, 1.0), "B": Color(0.95, 0.3, 0.25), "A": Color(0.35, 0.85, 0.35)}
	draw_rect(Rect2(c - Vector2(300, 125), Vector2(600, 250)), Color(0.04, 0.1, 0.07, 0.88))
	draw_rect(Rect2(c - Vector2(300, 125), Vector2(600, 250)), Color(0.4, 1.0, 0.5, 0.8), false, 2.0)
	TextFit.draw(self, font, c + Vector2(-300, -100), "END ZONE SETS" if g.calls_ez else "PLAY CALLS", HORIZONTAL_ALIGNMENT_CENTER, 600, 20, Color.WHITE)
	for it: Array in g.calls_items():
		var p: Vector2 = c + spots[it[0]]
		draw_circle(p, 17.0, colours[it[0]])
		TextFit.draw(self, font, p + Vector2(-17, 7), it[0], HORIZONTAL_ALIGNMENT_CENTER, 34, 18, Color.BLACK)
		TextFit.draw(self, font, p + Vector2(-110, 40), it[1], HORIZONTAL_ALIGNMENT_CENTER, 220, 16, Color.WHITE)

func _draw_defence(at: Vector2) -> void:
	var me := sim.human
	if me == null:
		return
	var t := me.team
	var parts: Array = []
	var mine := "you #%d%s, %d%% fresh" % [me.number, (" (%s)" % PlayerState.KIND_NAMES[me.kind]) if me.kind != "" else "",
			int(round(me.energy * 100.0))]
	var on: PlayerState = sim.holder if me.role == "mark" and sim.holder != null else me.mark
	if on != null:
		mine += " on #%d%s" % [on.number, (" (%s)" % PlayerState.KIND_NAMES[on.kind]) if on.kind != "" else ""]
	parts.append(mine)
	if sim.phase == UltimateMatch.Phase.FLIGHT and not sim.is_pull and sim.offence != t:
		parts.append("UP!" if sim.up_called[t] else "(RB: call UP!)")
	if sim.defence[t] == "zone":
		parts.append("ZONE")
	if sim.poach[t]:
		parts.append("POACH")
	if sim.no_deep[t]:
		parts.append("NO DEEP")
	if sim.no_break[t]:
		parts.append("NO BREAK")
	if sim.strike_left[t] > 0.0:
		parts.append("STRIKE!")
	if sim.deep_by[t] == me:
		parts.append("I'VE GOT DEEP")
	if sim.human_bid:
		parts.append("LAYOUT")
	if sim._human_marking():
		var pose := sim.mark_pose_now()
		parts.append("STANCE: " + (UltimateMatch.POSE_NAMES[pose] as String).to_upper() if pose != "" else "STANCE: ORDINARY")
	if sim._human_marking() and absf(sim.mark_side().z) > 0.1:
		var a := sim.mark_around()
		parts.append("MARK: " + ("THE AROUND" if a > 0.67 else ("THE INSIDE" if a < 0.33 else "BETWEEN")))
	if sim.mark_guess != "":
		parts.append("READING THE " + sim.mark_guess.to_upper())
	if sim.guess_lock > 0.0:
		parts.append("CLAWING THE AIR")
	if sim.pick_left > 0.0 or sim.pick_pending:
		parts.append("PICK: play stopped")
	TextFit.draw(self, font, at + Vector2(-500, 0), "   ·   ".join(parts), HORIZONTAL_ALIGNMENT_CENTER, 1000, 18, Color(1.0, 0.95, 0.6))
	var hc := sim.help_call_shown()
	if not hc.is_empty():
		var by: PlayerState = hc.by
		var side := int(hc.side)
		var txt := "%s#%d: %s%s" % ["◀  " if side < 0 else "", by.number, String(hc.text).to_upper(), "  ▶" if side > 0 else ""]
		var a := clampf(1.0 - (sim.clock - float(hc.t)) / UltimateMatch.HELP_SHOW, 0.0, 1.0)
		_bottom.append([txt, Color(1.0, 0.55, 0.3, a), 30])

func _draw_wind(c: Vector2) -> void:
	if sim.wind.length() < 0.1:
		return
	var right := pad.screen_right if pad != null else Vector3(1, 0, 0)
	var up := pad.screen_up if pad != null else Vector3(0, 0, -1)
	var v := Vector2(sim.wind.dot(right), -sim.wind.dot(up)).normalized()
	draw_circle(c, 38.0, Color(0, 0, 0, 0.5))
	if sim.practice != "" and sim.pr_windy:
		draw_arc(c, 42.0, 0.0, TAU, 48, Color(1.0, 0.85, 0.2, 1.0), 6.0)
		draw_circle(c, 38.0, Color(1.0, 0.85, 0.2, 0.25))
	draw_line(c - v * 26.0, c + v * 26.0, Color(0.7, 0.9, 1.0), 4.0)
	draw_line(c + v * 26.0, c + v * 12.0 + v.orthogonal() * 9.0, Color(0.7, 0.9, 1.0), 4.0)
	draw_line(c + v * 26.0, c + v * 12.0 - v.orthogonal() * 9.0, Color(0.7, 0.9, 1.0), 4.0)
	TextFit.draw(self, font, c + Vector2(-50, 58), "wind %.0f m/s" % sim.wind.length(), HORIZONTAL_ALIGNMENT_CENTER, 100, 14, Color.WHITE)

func _draw_note(text: String, _y: float = 0.0, col: Color = Color(1.0, 0.9, 0.4)) -> void:
	_bottom.append([text, col, 20])

func _draw_pull_menu(who: String) -> void:
	var w := 640.0
	var o := Vector2(size.x * 0.5 - w * 0.5, size.y * 0.3)
	draw_rect(Rect2(o, Vector2(w, 170)), Color(0.04, 0.07, 0.12, 0.9))
	draw_rect(Rect2(o, Vector2(w, 170)), Color(0.4, 0.7, 1.0, 0.8), false, 2.0)
	TextFit.draw(self, font, o + Vector2(0, 36), who, HORIZONTAL_ALIGNMENT_CENTER, w, 24, Color(1.0, 0.9, 0.5))
	var about := {"distance": "a backhand, up high on its hyzer, levelling out and hovering down",
			"roll": "outside in, it flies halfway, lands on its edge and rolls on (the hand to suit the wind)"}
	for i in UltimateMatch.PULL_STYLES.size():
		var st: String = UltimateMatch.PULL_STYLES[i]
		var on := sim.pull_style == st
		var box := Rect2(o + Vector2(20 + i * (w - 40) * 0.5, 54), Vector2((w - 40) * 0.5 - 10, 72))
		draw_rect(box, Color(0.2, 0.45, 0.9, 0.6) if on else Color(0.15, 0.17, 0.2, 0.6))
		if on:
			draw_rect(box, Color(1.0, 0.9, 0.5), false, 2.0)
		TextFit.draw(self, font, box.position + Vector2(0, 28), UltimateMatch.PULL_STYLE_NAMES[st], HORIZONTAL_ALIGNMENT_CENTER,
				box.size.x, 20, Color.WHITE if on else Color(0.7, 0.72, 0.75))
		var ab := TextFit.wrap(font, about[st], box.size.x - 16, 12)
		for li in mini(ab.size(), 2):
			TextFit.draw(self, font, box.position + Vector2(8, 47 + 15 * li), ab[li], HORIZONTAL_ALIGNMENT_CENTER, box.size.x - 16, 12,
					Color(0.85, 0.88, 0.92) if on else Color(0.55, 0.58, 0.62))
	TextFit.draw(self, font, o + Vector2(0, 156), "D-pad / left stick / bumpers: choose     A: pull     (keys: arrows, Enter)",
			HORIZONTAL_ALIGNMENT_CENTER, w, 15, Color(0.75, 0.8, 0.9))

func _draw_huddle(t: int, g: Gamepad, cx: float, w: float, who: String) -> void:
	var h := 340.0 if sim.pickup else 300.0
	var o := Vector2(cx - w * 0.5, size.y * 0.28)
	draw_rect(Rect2(o, Vector2(w, h)), Color(0.04, 0.1, 0.07, 0.9))
	draw_rect(Rect2(o, Vector2(w, h)), Color(0.4, 1.0, 0.5, 0.8), false, 2.0)
	var pulling := sim.pulling_team() == t
	var title := "%s  ·  you %s" % [side_words[t] if t >= 0 and t < side_words.size() else "HUDDLE", "pull" if pulling else "receive"]
	if who != "":
		title = "%s  ·  %s %s%s" % [who, sim.names[t], "pull" if pulling else "receive", "  ·  READY" if sim.huddle_in[t] else ""]
	TextFit.draw(self, font, o + Vector2(0, 36), title, HORIZONTAL_ALIGNMENT_CENTER, w, 24, Color.WHITE)
	var numbers := ", ".join(sim.teams[t].map(func(q: PlayerState) -> String: return "#%d" % q.number))
	var kb := keys != null and who == ""
	var rows: Array = [["num 4 / 6" if kb else "LB / RB", "line %d:  %s" % [sim.line_on[t] + 1, numbers]]]
	if sim.pickup:
		rows = [["", "three women, two men on the field   rolling subs"]]
		if sim.pickup_tip != "":
			rows.append(["", sim.pickup_tip])
	if pulling:
		var f := sim.force[t]
		rows.append(["num 8 / 3" if kb else "Y / B", "zone or person:  " + ("ZONE" if sim.defence[t] == "zone" else "PERSON")])
		rows.append(["arrows" if kb else "D-pad", "force:  < forehand  > backhand  ^ straight up  v trap      now: " + f])
	else:
		rows.append(["num 8 / 3" if kb else "Y / B", "horizontal or vertical:  " + sim.play[t].to_upper()])
	rows.append(["num 2 held" if kb else "X held", "breathe together (%d of %d)" % [sim.breaths_done, UltimateMatch.BREATHS]])
	rows.append(["Enter" if kb else "A", "ready"])
	for i in rows.size():
		var y := o.y + 80.0 + i * 36.0
		TextFit.draw(self, font, Vector2(o.x + 30, y), rows[i][0], HORIZONTAL_ALIGNMENT_LEFT, 110, 17, Color(0.6, 1.0, 0.6))
		TextFit.draw(self, font, Vector2(o.x + 140, y), rows[i][1], HORIZONTAL_ALIGNMENT_LEFT, w - 160, 17, Color.WHITE)
	if g != null and g.x_down:
		var ph := sim.breath_phase()
		var c := Vector2(o.x + w - 70, o.y + h - 70)
		draw_circle(c, 14.0 + 36.0 * ph, Color(0.5, 0.85, 1.0, 0.35))
		TextFit.draw(self, font, c + Vector2(-60, 62), "in" if fmod(sim.breath_time, UltimateMatch.BREATH) < UltimateMatch.BREATH_IN
				else "out", HORIZONTAL_ALIGNMENT_CENTER, 120, 16, Color.WHITE)

func _panel(title: String, lines: Array, foot: String) -> void:
	var w := 640.0
	var h := 120.0 + lines.size() * 34.0
	var o := Vector2(size.x * 0.5 - w * 0.5, size.y * 0.28)
	draw_rect(Rect2(o, Vector2(w, h)), Color(0.04, 0.1, 0.07, 0.9))
	draw_rect(Rect2(o, Vector2(w, h)), Color(0.4, 1.0, 0.5, 0.8), false, 2.0)
	TextFit.draw(self, font, o + Vector2(0, 38), title, HORIZONTAL_ALIGNMENT_CENTER, w, 24, Color.WHITE)
	for i in lines.size():
		TextFit.draw(self, font, Vector2(o.x + 30, o.y + 80.0 + i * 34.0), lines[i], HORIZONTAL_ALIGNMENT_LEFT, w - 60, 17,
				Color.WHITE)
	TextFit.draw(self, font, Vector2(o.x, o.y + h - 18), foot, HORIZONTAL_ALIGNMENT_CENTER, w, 16, Color(0.6, 1.0, 0.6))

func _draw_spirit() -> void:
	if net_min:
		TextFit.draw(self, font, Vector2(0, 90), "SPIRIT CIRCLE", HORIZONTAL_ALIGNMENT_CENTER, size.x, 26, Color(1, 1, 1, 0.9))
		return
	_bottom.append(["SPIRIT CIRCLE", Color.WHITE, 22])
	for l: String in sim.spirit_lines:
		_bottom.append([l, Color(0.9, 0.95, 0.9), 16])
	if not net_min:
		_bottom.append(["A: another game    Start: the menu", Color(0.6, 1.0, 0.6), 16])

func _draw_map_v(_o: Vector2) -> void:
	var f := map_fwd
	if absf(f.x) >= absf(f.z):
		f = Vector3(signf(f.x) if f.x != 0.0 else 1.0, 0, 0)
	else:
		f = Vector3(0, 0, signf(f.z))
	var r := Vector3(-f.z, 0, f.x)
	var along := Field.LENGTH if f.x != 0.0 else Field.WIDTH
	var across := Field.WIDTH if f.x != 0.0 else Field.LENGTH
	var mh: float
	var mw: float
	if f.x != 0.0:
		mh = minf(MAP_VH, size.y - 200.0)
		mw = mh * across / along
	else:
		mw = MAP_W
		mh = mw * along / across
	var o := Vector2(20, size.y - 30 - mh)
	var pt := func(p: Vector3) -> Vector2:
		return o + Vector2((0.5 + p.dot(r) / across) * mw, (0.5 - p.dot(f) / along) * mh)
	var quad := func(x0: float, x1: float, col: Color) -> void:
		var pts := PackedVector2Array([pt.call(Vector3(x0, 0, -Field.HALF_W)), pt.call(Vector3(x1, 0, -Field.HALF_W)),
				pt.call(Vector3(x1, 0, Field.HALF_W)), pt.call(Vector3(x0, 0, Field.HALF_W))])
		draw_colored_polygon(pts, col)
	draw_rect(Rect2(o - Vector2(4, 4), Vector2(mw + 8, mh + 8)), Color(0, 0, 0, 0.5))
	draw_rect(Rect2(o, Vector2(mw, mh)), Color(0.15, 0.45, 0.2, 0.85))
	quad.call(-Field.HALF_L, -Field.GOAL_LINE, Color(0.1, 0.35, 0.15, 0.9))
	quad.call(Field.GOAL_LINE, Field.HALF_L, Color(0.1, 0.35, 0.15, 0.9))
	draw_rect(Rect2(o, Vector2(mw, mh)), Color(1, 1, 1, 0.7), false, 1.5)
	for gx: float in [-Field.GOAL_LINE, Field.GOAL_LINE]:
		draw_line(pt.call(Vector3(gx, 0, -Field.HALF_W)), pt.call(Vector3(gx, 0, Field.HALF_W)), Color(1, 1, 1, 0.7), 1.5)
	if sim.practice == "throw":
		for w: Dictionary in sim.walls:
			var half: Vector3 = Vector3(0, 0, -w.size.z * 0.5).rotated(Vector3.UP, w.yaw)
			draw_line(pt.call(w.c - half), pt.call(w.c + half), Color(0.7, 0.9, 1.0), 2.5)
		if sim.tp_basket():
			draw_circle(pt.call(sim.basket), 4.5, Color(1.0, 0.55, 0.1))
	for t in 2:
		for p: PlayerState in sim.teams[t]:
			if p.benched:
				continue
			draw_circle(pt.call(p.pos), 4.5, team_cols[t])
			if team_cols[t].v < 0.4:
				draw_arc(pt.call(p.pos), 4.5, 0, TAU, 12, Color(1, 1, 1, 0.6), 1.0)
	for m: Dictionary in marks:
		var q: Vector2 = pt.call(m.pos)
		q = Vector2(clampf(q.x, o.x - 10.0, o.x + mw + 10.0), clampf(q.y, o.y - 10.0, o.y + mh + 10.0))
		var col: Color = m.col
		if m.filled:
			draw_arc(q, 8.0 if m.me else 7.0, 0, TAU, 20, col, 3.0 if m.me else 2.5)
		else:
			draw_arc(q, 9.0, 0, TAU, 20, Color(col, 0.7), 1.5)
	if marks.is_empty() and sim.human != null and not sim.human.benched:
		draw_arc(pt.call(sim.human.pos), 7.0, 0, TAU, 20, Color(1, 1, 1), 1.5)
	if sim.holder != null:
		draw_arc(pt.call(sim.holder.pos), 11.0, 0, TAU, 20, Color(1, 0.9, 0.2), 1.5)
	draw_circle(pt.call(sim.disc.pos), 3.0, Color(1, 1, 0.6))
	if aiming and sim.holder != null:
		var a: Vector2 = pt.call(aim)
		draw_line(pt.call(sim.holder.pos), a, Color(0.4, 1.0, 0.5, 0.8), 1.5)
		draw_arc(a, 5.0, 0, TAU, 16, Color(0.4, 1.0, 0.5), 2.0)
