# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

class_name CommandSheet
extends Control

var pad: Gamepad
var keyboard := false
const KBD_HEADS := {"L": "←", "R": "→", "U": "↑", "D": "↓", "LB": "4", "RB": "6", "LT": "7", "RT": "9", "A": "5",
		"B": "3", "X": "2", "Y": "8", "LS": "ms", "RS": "RMB", "L3": ".", "R3": "V", "Back": "C", "Start": "Esc",
		"Guide": "—"}
const KBD_GROUPS := ["arrows", "number pad", "number pad", "mouse · right button · . · V", "C · Esc"]
const KBD_ROWS := {
	"Pick a team-mate (she cuts, aim locks)": [{"RS": "h"}, "num Enter: next"],
	"Run your defender": [{}, "WASD"],
	"Pick a team-mate, RB: switch to her": [{}, "Tab"],
	"Lay out (the left stick: which way)": [{"LT": "h"}, "WASD: which way"],
	"Set plays: Back held, ▲▼, B runs": [{}, "P (the play)"],
	"Calls menu: Back held, ▲▼, B calls": [{}, "F force · Z zone"],
	"Throw practice: L3 ribbon, again throws it": [{"L3": "h"}, "G too"],
	"End a goal's replay": [{}, "R · Esc"],
	"Instant replay (a game: R3, no call to make)": [{"R3": "h"}, "R"],
	"Huddle: a slow breath (held)": [{"X": "h"}, "2 held, B held"],
	"Huck past 32 m (LB hyzer, RT angle)": [{"LS": "h", "L": "o", "R": "o", "LB": "h", "RT": "s"}, ""],
	"Pull: distance or rolling": [{"L": "o", "R": "o", "U": "o", "D": "o", "LB": "o", "RB": "o"}, "arrows"],
	"Camera (tap)": [{"Back": "h"}, "C"],
	"Floater to cloud": [{}, "↓+9 cloud, +8 high"],
	"Dump (thrown for you, to the dump)": [{"D": "h"}, "(only back)"],
}
const KBD_DEFENCE := [
	["#", "DEFENCE (keys, each at once)"],
	["Tight view at 25%, on / off (O or D)", {}, "Space"],
	["Run your defender", {}, "arrows / WASD"],
	["You: the defender the mouse points at", {}, "mouse + 5"],
	["You: the next defender (each Tab another)", {}, "Tab"],
	["Back on the thrower's mark", {}, "."],
	["On the mark: tight and low (again: off)", {}, "8"],
	["On the mark: strike, the force side", {}, "2"],
	["On the mark: deny high", {}, "3"],
	["Force backhand · force forehand", {}, "4 · 6"],
	["Straight up · trap", {}, "/ · +"],
	["Zone · man", {}, "* · −"],
	["Up! (team-mates turn to the disc)", {}, "0"],
	["Switch!", {}, "1"],
	["Lay out (the arrows: which way)", {}, "7"],
	["Jump", {}, "9"],
	["A call when lit", {}, "V"],
]
var font: Font
const ROW_H := 18.0
const NAME := 240.0
const CW := 25.0
const GAP := 6.0
const KEYS := 108.0
const HEAD_H := 64.0
const SEC_H := 22.0
const FOOT_H := 46.0
const PANEL_GAP := 18.0
const INK := Color(0.92, 0.94, 0.98)
const DIM := Color(0.6, 0.63, 0.67)
const HEAD := Color(1.0, 0.9, 0.5)
const SEC := Color(0.55, 0.9, 0.6)
const DPAD_C := Color(0.95, 0.6, 0.25)
const BUMP_C := Color(0.7, 0.5, 1.0)
const TRIG_C := Color(0.3, 0.85, 0.95)
const STICK_C := Color(0.55, 0.85, 0.45)
const MID_C := Color(0.8, 0.8, 0.85)
const COLS := [
	["L", "◀", 0, DPAD_C], ["R", "▶", 0, DPAD_C], ["U", "▲", 0, DPAD_C], ["D", "▼", 0, DPAD_C],
	["LB", "LB", 1, BUMP_C], ["RB", "RB", 1, BUMP_C], ["LT", "LT", 1, TRIG_C], ["RT", "RT", 1, TRIG_C],
	["A", "A", 2, Color(0.35, 0.85, 0.35)], ["B", "B", 2, Color(0.95, 0.35, 0.3)], ["X", "X", 2, Color(0.35, 0.55, 1.0)],
	["Y", "Y", 2, Color(1.0, 0.85, 0.25)],
	["LS", "LS", 3, STICK_C], ["RS", "RS", 3, STICK_C], ["L3", "L3", 3, STICK_C], ["R3", "R3", 3, STICK_C],
	["Back", "Bk", 4, MID_C], ["Start", "St", 4, MID_C], ["Guide", "Gd", 4, MID_C],
]
const GROUPS := ["D-pad", "shoulders", "face buttons", "sticks (3: click)", "centre"]

const OFFENCE := [
	["#", "OFFENCE: aim and pick"],
	["Aim the throw (the target)", {"LS": "h"}, "mouse"],
	["Pick a team-mate (she cuts, aim locks)", {"RS": "h"}, ""],
	["Aim back to 12 m upfield", {"L3": "h"}, ""],
	["No disc: run your player (match)", {"LS": "h"}, "arrows"],
	["#", "OFFENCE: the throws (as the throw bundle's)"],
	["*throws"],
	["Huck past 32 m (LB hyzer, RT angle)", {"LS": "h", "L": "o", "R": "o", "LB": "h", "RT": "s"}, "Space + click"],
	["Dump (thrown for you, to the dump)", {"D": "h"}, ""],
	["#", "OFFENCE: fakes and calls"],
	["Fake that throw (A held + D-pad)", {"A": "h", "L": "o", "R": "o", "U": "o", "D": "o"}, ""],
	["Low fake", {"A": "h", "X": "h", "L": "o", "R": "o", "U": "o", "D": "o"}, ""],
	["Pivot fake (A alone)", {"A": "h"}, ""],
	["Play calls: B, then Y / B / A / X", {"B": "h", "A": "o", "X": "o", "Y": "o"}, "P (the play)"],
	["Set plays: Back held, ▲▼, B runs", {"Back": "h", "U": "o", "D": "o", "LS": "o", "B": "h"}, ""],
	["A call when lit (a foul, a pick…); else the replay", {"R3": "h"}, "V · R replay"],
	["#", "OFFENCE: keys only"],
	["Run one of your own (each Tab the next)", {}, "Tab"],
	["High release toggle (shoulder)", {}, "H"],
	["Bent back (inside-out break)", {}, "Shift + click"],
	["Blade · upside-down forehand (scoober) · push pass", {}, "4 · 5 · 6, click"],
	["Lefty forehand (off hand)", {}, "8, click"],
]
const DEFENCE := [
	["#", "DEFENCE"],
	["Run your defender", {"LS": "h"}, "WASD / arrows"],
	["Next defender nearer the disc", {"LB": "h"}, "Tab"],
	["Next defender further from the disc", {"RB": "h"}, "Tab"],
	["Pick a team-mate, RB: switch to her", {"RS": "h", "RB": "h"}, ""],
	["Back on the thrower's mark", {"L3": "h"}, ""],
	["Read: ◀bh ▶fh ▲hammer ▼dump", {"L": "o", "R": "o", "U": "o", "D": "o"}, ""],
	["On the mark: tight and low (again: off)", {"Y": "h"}, ""],
	["On the mark: strike, the force side", {"X": "h"}, ""],
	["On the mark: deny high", {"B": "h"}, ""],
	["Off the mark: Poach!", {"Y": "h"}, ""],
	["Off the mark: I've got deep!", {"X": "h"}, ""],
	["Off the mark: Switch!", {"B": "h"}, ""],
	["Up! (team-mates turn to the disc)", {"A": "h"}, ""],
	["Lay out (the left stick: which way)", {"LT": "h", "LS": "o"}, ""],
	["Jump", {"RT": "h"}, ""],
	["Calls menu: Back held, ▲▼, B calls", {"Back": "h", "U": "o", "D": "o", "LS": "o", "B": "h"}, "F force · Z zone"],
	["A call when lit; else the replay", {"R3": "h"}, "V · R replay"],
	["#", "BETWEEN POINTS"],
	["Huddle: the line", {"LB": "o", "RB": "o"}, "[ ]"],
	["Huddle: Y zone / ho · B person / vert", {"Y": "o", "B": "o"}, "Z · P"],
	["Huddle force: ◀fh ▶bh ▲up ▼trap", {"L": "o", "R": "o", "U": "o", "D": "o"}, "F"],
	["Huddle: a slow breath (held)", {"X": "h"}, "B held"],
	["Huddle: ready", {"A": "h"}, "Enter"],
	["Pull: distance or rolling", {"L": "o", "R": "o", "U": "o", "D": "o", "LB": "o", "RB": "o", "LS": "o"}, "arrows"],
	["Pull: pull it", {"A": "h"}, "Enter, click"],
	["A call: A no contest · B contest", {"A": "o", "B": "o"}, "Y · N · Backspace"],
	["#", "ANY TIME"],
	["Camera (tap)", {"Back": "h"}, "C"],
	["Menu and pause", {"Start": "h"}, "Esc"],
	["Practice dialog: ▲▼ line, ◀▶ switch, A", {"U": "o", "D": "o", "L": "o", "R": "o", "A": "h"}, "arrows, Enter · R"],
	["Throw practice: L3 ribbon, again throws it", {"L3": "o", "R3": "o"}, ""],
	["End a goal's replay", {"A": "o", "B": "o"}, ""],
	["Instant replay (a game: R3, no call to make)", {"R3": "o"}, ""],
	["Spirit circle: another game", {"A": "h"}, "Enter"],
	["Inner world · light · speed · autoplay", {}, "I · L · - · F1"],
	["This help", {}, "?"],
]
const SIMPLE_OFFENCE := [
	["#", "OFFENCE (Simple)"],
	["Pick a team-mate (she cuts)", {"LS": "h"}, "mouse"],
	["Throw to her", {"A": "h"}, "click"],
	["Dump", {"B": "h"}, ""],
	["Fake", {"X": "h"}, ""],
	["Huck to the deepest cutter", {"Y": "h"}, "Space + click"],
	["A call when lit", {"Y": "o", "R3": "o"}, "V"],
	["#", "DEFENCE (Simple)"],
	["Run", {"LS": "h"}, "WASD / arrows"],
	["Play the disc (jump, dive, block)", {"A": "h"}, ""],
	["The defender nearest the disc", {"B": "h"}, "Tab"],
	["Switch!", {"X": "h"}, ""],
	["A call when lit", {"Y": "o", "R3": "o"}, "V"],
]
const SIMPLE_OTHER := [
	["#", "ANY TIME (Simple)"],
	["Camera", {"Back": "h"}, "C"],
	["Menu and pause", {"Start": "h"}, "Esc"],
	["Huddle: ready", {"A": "h"}, "Enter"],
	["Pull: distance or rolling, A pulls", {"L": "o", "R": "o", "A": "h"}, "arrows, Enter"],
	["Practice dialog: ▲▼ line, ◀▶ switch, A", {"U": "o", "D": "o", "L": "o", "R": "o", "A": "h"}, "arrows, Enter"],
	["This help", {}, "?"],
]


func _ready() -> void:
	font = get_theme_default_font()
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	set_anchors_preset(Control.PRESET_FULL_RECT)


func _process(_delta: float) -> void:
	size = get_viewport_rect().size
	if visible:
		queue_redraw()

static func throw_rows() -> Array:
	var out: Array = []
	for r: Dictionary in ThrowBundle.ROWS:
		if not ThrowBundle.made_with(r, "pad"):
			continue
		var cells := {}
		for c in TtbTable.COLS.size():
			var k := TtbTable.cell(r, c)
			if k != "":
				cells[["L", "R", "U", "D", "LB", "RB", "LT", "RT", "X", "Y"][c]] = \
						{"hold": "h", "sweep": "s", "alt": "o"}[k]
		out.append([r.name, cells, String(r.keys)])
	return out

static func expand(rows: Array, keys: bool = true, kbd: bool = false) -> Array:
	var all: Array = []
	var skipping := false
	for r: Array in rows:
		if r[0] == "#":
			skipping = kbd and (String(r[1]).ends_with("keys only") or r[1] == "DEFENCE")
			if kbd and r[1] == "DEFENCE":
				all.append_array(KBD_DEFENCE)
		if skipping:
			continue
		if kbd and KBD_ROWS.has(r[0]):
			r = [r[0], KBD_ROWS[r[0]][0], KBD_ROWS[r[0]][1]]
		elif kbd and r.size() > 2 and String(r[2]) == "WASD / arrows":
			r = [r[0], r[1], "WASD"]
		if r[0] == "*throws":
			var tr := throw_rows()
			if kbd:
				for t: Array in tr:
					t[2] = String(KBD_ROWS[t[0]][1]) if KBD_ROWS.has(t[0]) else ""
			all.append_array(tr)
		elif keys or r[0] == "#" or not (r[1] as Dictionary).is_empty():
			all.append(r)
	var out: Array = []
	for j in all.size():
		var r: Array = all[j]
		if r[0] == "#" and (j + 1 >= all.size() or all[j + 1][0] == "#"):
			continue
		out.append(r)
	return out


static func col_x(c: int) -> float:
	return NAME + c * CW + int(COLS[c][2]) * GAP


static func panel_w(keys: bool = true) -> float:
	return col_x(COLS.size() - 1) + CW + (8.0 + KEYS if keys else 0.0)


static func rows_h(rows: Array) -> float:
	var h := 0.0
	for r: Array in rows:
		h += SEC_H if r[0] == "#" else ROW_H
	return h


func _draw_cell(at: Vector2, kind: String, col: Color) -> void:
	var box := Rect2(at + Vector2(2.5, -13), Vector2(CW - 5, 13))
	match kind:
		"h":
			draw_rect(box, col)
		"s":
			draw_rect(box, Color(col, 0.18))
			draw_colored_polygon(PackedVector2Array([box.position + Vector2(0, box.size.y), box.end,
					box.position + Vector2(box.size.x, 0)]), col)
		"o":
			draw_rect(box, col, false, 1.5)
		_:
			draw_rect(box, Color(1, 1, 1, 0.045))


func _draw_heads(o: Vector2, keys: bool) -> void:
	for g in GROUPS.size():
		var x0 := INF
		var x1 := -INF
		for i in COLS.size():
			if int(COLS[i][2]) == g:
				x0 = minf(x0, col_x(i))
				x1 = maxf(x1, col_x(i) + CW)
		TextFit.draw(self, font, o + Vector2(x0 - 10, 0), (KBD_GROUPS if keyboard else GROUPS)[g], HORIZONTAL_ALIGNMENT_CENTER, x1 - x0 + 20, 10, DIM)
		draw_line(o + Vector2(x0 + 2, 4), o + Vector2(x1 - 2, 4), Color(DIM, 0.6), 1.0)
	for i in COLS.size():
		TextFit.draw(self, font, o + Vector2(col_x(i) - 4, 20), KBD_HEADS[COLS[i][0]] if keyboard else COLS[i][1],
				HORIZONTAL_ALIGNMENT_CENTER, CW + 8, 12, Color(1.0, 0.9, 0.5) if keyboard else INK)
	TextFit.draw(self, font, o + Vector2(0, 20), "Command", HORIZONTAL_ALIGNMENT_LEFT, NAME, 14, INK)
	if keys:
		TextFit.draw(self, font, o + Vector2(col_x(COLS.size() - 1) + CW + 8.0, 20), "Keys", HORIZONTAL_ALIGNMENT_LEFT, KEYS, 14, INK)


func _draw_panel(o: Vector2, rows: Array, keys: bool) -> void:
	var w := panel_w(keys)
	var y := o.y
	var stripe := 0
	for r: Array in rows:
		if r[0] == "#":
			y += SEC_H
			TextFit.draw(self, font, Vector2(o.x, y - 4), r[1], HORIZONTAL_ALIGNMENT_LEFT, w, 12, SEC)
			draw_line(Vector2(o.x, y - 1), Vector2(o.x + w, y - 1), Color(SEC, 0.35), 1.0)
			stripe = 0
			continue
		y += ROW_H
		if stripe % 2 == 1:
			draw_rect(Rect2(Vector2(o.x - 4, y - ROW_H + 2), Vector2(w + 8, ROW_H)), Color(1, 1, 1, 0.035))
		stripe += 1
		var cells: Dictionary = r[1]
		TextFit.draw(self, font, Vector2(o.x, y - 3), r[0], HORIZONTAL_ALIGNMENT_LEFT, NAME - 6, 12,
				INK if not cells.is_empty() else DIM)
		for i in COLS.size():
			_draw_cell(Vector2(o.x + col_x(i), y), String(cells.get(COLS[i][0], "")), COLS[i][3])
		if keys:
			TextFit.draw(self, font, Vector2(o.x + col_x(COLS.size() - 1) + CW + 8.0, y - 3), r[2], HORIZONTAL_ALIGNMENT_LEFT, KEYS, 11,
					INK if String(r[2]) != "" else DIM)


func _draw() -> void:
	var simple := pad != null and pad.scheme == "simple"
	var keys := Input.get_connected_joypads().is_empty() or keyboard
	if keyboard:
		simple = false
	var left := expand(SIMPLE_OFFENCE if simple else OFFENCE, keys, keyboard)
	var right := expand(SIMPLE_OTHER if simple else DEFENCE, keys, keyboard)
	var pw := panel_w(keys)
	var w := 24.0 + pw * 2.0 + PANEL_GAP + 24.0
	var h := HEAD_H + maxf(rows_h(left), rows_h(right)) + FOOT_H
	var k := minf(1.0, minf((size.x - 24.0) / w, (size.y - 24.0) / h))
	var at := Vector2((size.x - w * k) * 0.5, (size.y - h * k) * 0.5)
	draw_set_transform(at, 0.0, Vector2(k, k))
	draw_rect(Rect2(Vector2.ZERO, Vector2(w, h)), Color(0.03, 0.06, 0.1, 0.985))
	draw_rect(Rect2(Vector2.ZERO, Vector2(w, h)), Color(0.4, 1.0, 0.5, 0.8), false, 2.0)
	TextFit.draw(self, font, Vector2(24, 26), ("EVERY COMMAND, KEYBOARD MODE   (each column the key for the pad's: the number pad laid out as a pad, 7 LT 8 Y 9 RT / 4 LB 5 A 6 RB / 2 X 3 B; Settings to change)"
			if keyboard else "EVERY COMMAND   (%s controls: Start, Controls to change)" % ("Simple" if simple else "Full")),
			HORIZONTAL_ALIGNMENT_LEFT, w - 48, 17, HEAD)
	for p in 2:
		_draw_heads(Vector2(24.0 + p * (pw + PANEL_GAP), 42), keys)
	_draw_panel(Vector2(24, HEAD_H), left, keys)
	_draw_panel(Vector2(24.0 + pw + PANEL_GAP, HEAD_H), right, keys)
	var ly := h - FOOT_H + 20.0
	var lx := 24.0
	for e in [["h", "pressed (held, for a throw's modifiers)"], ["s", "swept from none to full"], ["o", "any one of these, or instead"]]:
		_draw_cell(Vector2(lx, ly), e[0], INK)
		TextFit.draw(self, font, Vector2(lx + CW + 2, ly - 2), e[1], HORIZONTAL_ALIGNMENT_LEFT, -1, 12, INK)
		lx += CW + 16.0 + font.get_string_size(e[1], HORIZONTAL_ALIGNMENT_LEFT, -1, 12).x
	TextFit.draw(self, font, Vector2(lx + 8, ly - 2), ("A throw: hold the arrow, the number pad's options on (once on, again off; 7 and 9 at 3, + and - the level 0-3), let the arrow go."
			if keyboard else "A throw: hold its modifiers, then the D-pad (the triggers as it goes)."),
			HORIZONTAL_ALIGNMENT_LEFT, -1, 12, DIM)
	TextFit.draw(self, font, Vector2(24, h - 10), "Two pads: pad 1 White, pad 2 the other team, each its own side's commands.   Any button or key: close.",
			HORIZONTAL_ALIGNMENT_LEFT, w - 48, 12, DIM)
	draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)
