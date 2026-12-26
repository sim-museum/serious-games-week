# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

class_name PadTest
extends Control

var device := -1
var pad_name := ""
var bindings: Bindings
var font: Font
var last := ""
var side := ""

func _j(off: String, def: String) -> String:
	var d := def.trim_prefix("defence: ")
	return d if side == "d" and d != "" and d != "-" else off

const FACE := [
	[JOY_BUTTON_Y, "Y", Vector2(0.80, 0.29), "high release (held); + D-pad v floater", "mark: tight and low; else Poach!"],
	[JOY_BUTTON_X, "X", Vector2(0.72, 0.42), "low release (held)", "mark: strike; else I've got deep!"],
	[JOY_BUTTON_B, "B", Vector2(0.88, 0.42), "play calls menu", "mark: deny high; else Switch!"],
	[JOY_BUTTON_A, "A", Vector2(0.80, 0.55), "fake (with D-pad)", "Up!"],
]
const DPAD := [
	[JOY_BUTTON_DPAD_UP, "up", Vector2(0, -1), "hammer", "read the hammer"],
	[JOY_BUTTON_DPAD_DOWN, "down", Vector2(0, 1), "dump; Y: floater", "read the dump"],
	[JOY_BUTTON_DPAD_LEFT, "left", Vector2(-1, 0), "backhand", "read the backhand"],
	[JOY_BUTTON_DPAD_RIGHT, "right", Vector2(1, 0), "forehand", "read the forehand"],
]
const DPAD_AT := Vector2(0.20, 0.42)
const CENTRE := [
	[JOY_BUTTON_BACK, "Back", Vector2(0.44, 0.36), "tap camera, hold plays", "tap camera, hold calls"],
	[JOY_BUTTON_START, "Start", Vector2(0.56, 0.36), "menu", "menu"],
	[JOY_BUTTON_GUIDE, "Guide", Vector2(0.50, 0.46), "menu (if seen)", ""],
]
const SHOULDERS := [
	[JOY_BUTTON_LEFT_SHOULDER, "LB", Vector2(0.21, 0.155), "inside-out: hyzer (held); hammer: a blade", "the next defender, nearer the disc"],
	[JOY_BUTTON_RIGHT_SHOULDER, "RB", Vector2(0.79, 0.155), "outside-in: anhyzer (held); hammer: scoober", "the next defender out (or the one picked)"],
]
const TRIGGERS := [
	[JOY_AXIS_TRIGGER_LEFT, "LT", Vector2(0.21, 0.075), "air bounce (light: touch); with RT: high release; with a bumper: hook high", "lay out (at the disc, else the stick's way)"],
	[JOY_AXIS_TRIGGER_RIGHT, "RT", Vector2(0.79, 0.075), "more: bank and bend with a bumper, speed flat, float on Y", "jump"],
]
const STICKS := [
	[JOY_AXIS_LEFT_X, JOY_AXIS_LEFT_Y, JOY_BUTTON_LEFT_STICK, "LEFT STICK", Vector2(0.36, 0.76), "aim at a point on the field",
			"run anywhere (part way: slower)", "click: aim back to 12 m; D: back on the mark"],
	[JOY_AXIS_RIGHT_X, JOY_AXIS_RIGHT_Y, JOY_BUTTON_RIGHT_STICK, "RIGHT STICK", Vector2(0.64, 0.76), "lock on a team-mate (practice: the basket)",
			"pick a team-mate (RB: switch to her)", "click: a call (foul, pick) when it lights"],
]
const LIT := Color(0.3, 1.0, 0.4)
const OFF := Color(0.32, 0.34, 0.38)
const DEF_TEXT := Color(0.75, 0.78, 0.82)


func _ready() -> void:
	font = get_theme_default_font()
	set_anchors_preset(Control.PRESET_FULL_RECT)


func _process(_delta: float) -> void:
	size = get_viewport_rect().size
	queue_redraw()


func _down(button: int) -> bool:
	if bindings != null:
		return device >= 0 and bindings.pressed(device, button)
	return device >= 0 and Input.is_joy_button_pressed(device, button)


func _axis(d: int, a: int) -> float:
	return bindings.axis(d, a) if bindings != null else Input.get_joy_axis(d, a)


func _at(f: Vector2) -> Vector2:
	return Vector2(f.x * size.x, f.y * size.y)

func _fs(n: float) -> int:
	return int(round(n * size.y / 900.0))


func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), Color(0.03, 0.06, 0.05))
	var u := size.y / 900.0
	draw_line(_at(Vector2(0.5, 0.0)), _at(Vector2(0.5, 0.19)), Color(0.1, 0.1, 0.1), 10.0 * u)
	TextFit.draw(self, font, _at(Vector2(0.505, 0.04)), "USB cable", HORIZONTAL_ALIGNMENT_LEFT, -1, _fs(14), Color(0.6, 0.6, 0.6))
	_body(u)
	for t in TRIGGERS:
		_trigger(t, u)
	for s in SHOULDERS:
		_shoulder(s, u)
	_dpad(u)
	for f in FACE:
		_face(f, u)
	for c in CENTRE:
		_centre(c, u)
	for st in STICKS:
		_stick(st, u)
	var who := pad_name if device >= 0 else "no gamepad found: plug one in"
	var whose: String = {"o": "OFFENCE: your team has the disc", "d": "DEFENCE: they have the disc"}.get(side,
			"large: offence (you hold the disc), small: defence")
	TextFit.draw(self, font, Vector2(0, size.y * 0.985), "GAMEPAD TEST  ·  " + who + "  ·  " + whose + "  ·  close this window to leave it",
			HORIZONTAL_ALIGNMENT_CENTER, size.x, _fs(15), Color(0.8, 0.9, 0.8))
	if last != "":
		TextFit.draw(self, font, Vector2(0, size.y * 0.62), last, HORIZONTAL_ALIGNMENT_CENTER, size.x, _fs(26), LIT)


func _body(u: float) -> void:
	var pts := PackedVector2Array()
	var outline := [Vector2(0.10, 0.20), Vector2(0.90, 0.20), Vector2(0.96, 0.32), Vector2(0.97, 0.55), Vector2(0.95, 0.80),
			Vector2(0.90, 0.95), Vector2(0.80, 0.97), Vector2(0.74, 0.90), Vector2(0.66, 0.92), Vector2(0.50, 0.93),
			Vector2(0.34, 0.92), Vector2(0.26, 0.90), Vector2(0.20, 0.97), Vector2(0.10, 0.95), Vector2(0.05, 0.80),
			Vector2(0.03, 0.55), Vector2(0.04, 0.32)]
	for p in outline:
		pts.append(_at(p))
	draw_colored_polygon(pts, Color(0.15, 0.17, 0.19))
	pts.append(pts[0])
	draw_polyline(pts, Color(0.5, 0.55, 0.6), 3.0 * u)

func _two(c: Vector2, w: float, off: String, def: String, big: int, ink: Color) -> void:
	if side != "":
		off = _j(off, def) if side == "d" else off
		def = ""
		draw_multiline_string(font, Vector2(c.x - w * 0.5, c.y), off, HORIZONTAL_ALIGNMENT_CENTER, w, _fs(big), 2, ink)
		return
	TextFit.draw(self, font, Vector2(c.x - w * 0.5, c.y), off, HORIZONTAL_ALIGNMENT_CENTER, w, _fs(big), ink)
	if def != "" and def != off:
		TextFit.draw(self, font, Vector2(c.x - w * 0.5, c.y + _fs(big) * 1.1), def, HORIZONTAL_ALIGNMENT_CENTER, w, _fs(maxf(big * 0.8, 11.0)),
				DEF_TEXT if ink != Color.BLACK else Color(0.1, 0.25, 0.1))


func _trigger(t: Array, u: float) -> void:
	var c := _at(t[2])
	var w := size.x * 0.30
	var h := size.y * 0.062
	var v := _axis(device, t[0]) if device >= 0 else 0.0
	var r := Rect2(c - Vector2(w, h) * 0.5, Vector2(w, h))
	draw_rect(r, OFF)
	draw_rect(Rect2(r.position, Vector2(w * clampf(v, 0.0, 1.0), h)), LIT if v >= Gamepad.TRIGGER_FEEL else Color(0.5, 0.5, 0.55))
	draw_rect(r, Color(0.6, 0.65, 0.7), false, 2.0 * u)
	TextFit.draw(self, font, r.position + Vector2(10 * u, h * 0.62), t[1], HORIZONTAL_ALIGNMENT_LEFT, -1, _fs(22), Color.WHITE)
	_two(c + Vector2(20 * u, -h * 0.08), w - 60 * u, t[3], (t[4] if t[1] == "LT" else "defence: " + t[4]) if t[4] != "-" else "", 15, Color.WHITE)
	if device >= 0 and _axis(device, JOY_AXIS_TRIGGER_LEFT) >= Gamepad.TRIGGER_FEEL \
			and _axis(device, JOY_AXIS_TRIGGER_RIGHT) >= Gamepad.TRIGGER_FEEL and t[1] == "LT":
		last = "LT + RT: the high release over the mark" if side != "d" else "LT + RT: lay out and jump"
	elif v >= Gamepad.TRIGGER_FEEL:
		last = "%s %d%%: %s" % [t[1], int(v * 100.0), _j(t[3], t[4])]


func _shoulder(s: Array, u: float) -> void:
	var c := _at(s[2])
	var w := size.x * 0.30
	var h := size.y * 0.055
	var down := _down(s[0])
	var r := Rect2(c - Vector2(w, h) * 0.5, Vector2(w, h))
	draw_rect(r, LIT if down else OFF)
	draw_rect(r, Color(0.6, 0.65, 0.7), false, 2.0 * u)
	var ink := Color.BLACK if down else Color.WHITE
	TextFit.draw(self, font, r.position + Vector2(10 * u, h * 0.65), s[1], HORIZONTAL_ALIGNMENT_LEFT, -1, _fs(22), ink)
	_two(c + Vector2(20 * u, -h * 0.05), w - 60 * u, s[3], s[4] if s[4] != "-" else "", 15, ink)
	if down:
		last = "%s: %s" % [s[1], _j(s[3], s[4])]


func _dpad(u: float) -> void:
	var c := _at(DPAD_AT)
	var arm := size.y * 0.095
	var half := size.y * 0.06
	draw_rect(Rect2(c - Vector2(half, half), Vector2(half, half) * 2.0), OFF)
	for b in DPAD:
		var dirv: Vector2 = b[2]
		var mid: Vector2 = c + dirv * arm * 1.15
		var ext := Vector2(half * 2.6, half * 1.7) if dirv.x != 0.0 else Vector2(half * 2.1, half * 1.7)
		var r := Rect2(mid - ext * 0.5, ext)
		var down := _down(b[0])
		draw_rect(r, LIT if down else OFF)
		draw_rect(r, Color(0.6, 0.65, 0.7), false, 2.0 * u)
		var ink := Color.BLACK if down else Color.WHITE
		_two(mid + Vector2(0, -ext.y * 0.08), ext.x - 6 * u, String(b[3]).to_upper(), String(b[4]).trim_prefix("read the ").to_upper() if side == "d" else b[4], 17, ink)
		if down:
			last = "D-pad %s: %s" % [b[1], _j(b[3], b[4])]
	TextFit.draw(self, font, c + Vector2(-110 * u, arm * 2.35), "D-pad: read the throw" if side == "d" else "D-pad: throws", HORIZONTAL_ALIGNMENT_CENTER, 220 * u, _fs(15), DEF_TEXT)


func _face(f: Array, u: float) -> void:
	var c := _at(f[2])
	var r := size.y * 0.072
	var cols := {"A": Color(0.2, 0.62, 0.3), "B": Color(0.8, 0.22, 0.22), "X": Color(0.2, 0.42, 0.85), "Y": Color(0.85, 0.7, 0.1)}
	var down := _down(f[0])
	draw_circle(c, r, LIT if down else cols[f[1]].darkened(0.35))
	draw_arc(c, r, 0, TAU, 40, cols[f[1]], 3.0 * u)
	var ink := Color.BLACK if down else Color.WHITE
	TextFit.draw(self, font, c + Vector2(-r, -r * 0.18), f[1], HORIZONTAL_ALIGNMENT_CENTER, r * 2.0, _fs(24), ink)
	_two(c + Vector2(0, r * 0.32), r * 2.1, f[3], f[4] if f[4] != "-" else "", 13, ink)
	if down:
		last = "%s: %s" % [f[1], _j(f[3], f[4])]


func _centre(cb: Array, u: float) -> void:
	var c := _at(cb[2])
	var ext := Vector2(size.x * 0.085, size.y * 0.075)
	var down := _down(cb[0])
	var r := Rect2(c - ext * 0.5, ext)
	draw_rect(r, LIT if down else Color(0.42, 0.44, 0.48))
	draw_rect(r, Color(0.65, 0.7, 0.75), false, 2.0 * u)
	var ink := Color.BLACK if down else Color.WHITE
	TextFit.draw(self, font, Vector2(r.position.x, r.position.y + ext.y * 0.32), cb[1], HORIZONTAL_ALIGNMENT_CENTER, ext.x, _fs(15), ink)
	_two(c + Vector2(0, ext.y * 0.2), ext.x - 4 * u, cb[3], cb[4], 12, ink)
	if down:
		last = "%s: %s" % [cb[1], _j(cb[3], cb[4])]


func _stick(st: Array, u: float) -> void:
	var c := _at(st[4])
	var r := size.y * 0.15
	var clicked := _down(st[2])
	draw_circle(c, r, Color(0.08, 0.08, 0.1))
	draw_arc(c, r, 0, TAU, 48, LIT if clicked else Color(0.6, 0.6, 0.65), 3.0 * u)
	var v := Vector2.ZERO
	if device >= 0:
		v = Vector2(_axis(device, st[0]), _axis(device, st[1]))
	var pushed := v.length() > Gamepad.DEADZONE
	draw_circle(c + v.limit_length(1.0) * r * 0.62, r * 0.3, LIT if pushed else Color(0.45, 0.45, 0.5))
	TextFit.draw(self, font, c + Vector2(-r, -r * 0.55), st[3], HORIZONTAL_ALIGNMENT_CENTER, r * 2.0, _fs(16), Color(0.85, 0.85, 0.9))
	_two(c + Vector2(0, r * 0.55), r * 1.9, st[5], st[6], 15, Color.WHITE)
	if st[7] != "":
		TextFit.draw(self, font, c + Vector2(-r, r * 1.16), st[7], HORIZONTAL_ALIGNMENT_CENTER, r * 2.0, _fs(12), DEF_TEXT)
	if pushed:
		last = "%s: %s" % [String(st[3]).to_lower(), _j(st[5], st[6])]
	elif clicked:
		last = "%s %s" % [String(st[3]).to_lower(), st[7]]
