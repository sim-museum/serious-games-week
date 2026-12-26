# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

class_name Bindings
extends RefCounted

const SLOTS := 3
const PRESS := 0.6
const RELEASE := 0.4
const CONTROLS := [
	["a", "A (bottom face button)", "button", JOY_BUTTON_A],
	["b", "B (right face button)", "button", JOY_BUTTON_B],
	["x", "X (left face button)", "button", JOY_BUTTON_X],
	["y", "Y (top face button)", "button", JOY_BUTTON_Y],
	["lb", "LB (left bumper)", "button", JOY_BUTTON_LEFT_SHOULDER],
	["rb", "RB (right bumper)", "button", JOY_BUTTON_RIGHT_SHOULDER],
	["lt", "LT (left trigger)", "trigger", JOY_AXIS_TRIGGER_LEFT],
	["rt", "RT (right trigger)", "trigger", JOY_AXIS_TRIGGER_RIGHT],
	["up", "D-pad up", "button", JOY_BUTTON_DPAD_UP],
	["down", "D-pad down", "button", JOY_BUTTON_DPAD_DOWN],
	["left", "D-pad left", "button", JOY_BUTTON_DPAD_LEFT],
	["right", "D-pad right", "button", JOY_BUTTON_DPAD_RIGHT],
	["back", "Back / View", "button", JOY_BUTTON_BACK],
	["start", "Start / Menu", "button", JOY_BUTTON_START],
	["guide", "Guide", "button", JOY_BUTTON_GUIDE],
	["l3", "L3 (left stick click)", "button", JOY_BUTTON_LEFT_STICK],
	["r3", "R3 (right stick click)", "button", JOY_BUTTON_RIGHT_STICK],
	["ls", "Left stick", "stick", [JOY_AXIS_LEFT_X, JOY_AXIS_LEFT_Y]],
	["rs", "Right stick", "stick", [JOY_AXIS_RIGHT_X, JOY_AXIS_RIGHT_Y]],
]

var map := {}
var capturing := ""
var capture_step := 0
var capture_note := ""
var _held := {}
var _rest := {}


func _init() -> void:
	defaults()


func defaults() -> void:
	map = {}
	for c: Array in CONTROLS:
		match c[2]:
			"button":
				map[c[0]] = {"button": c[3]}
			"trigger":
				map[c[0]] = {"axis": c[3], "sign": 1}
			"stick":
				map[c[0]] = {"x": c[3][0], "sx": 1, "y": c[3][1], "sy": 1}

func swap(a: String, b: String) -> void:
	var t: Variant = map.get(a, {})
	map[a] = map.get(b, {})
	map[b] = t

func swapped(a: String, b: String) -> bool:
	var ba: Dictionary = map.get(a, {})
	var bb: Dictionary = map.get(b, {})
	return ba.get("button", -1) == control(b)[3] and bb.get("button", -1) == control(a)[3]

func standard(a: String, b: String) -> bool:
	return map.get(a, {}).get("button", -1) == control(a)[3] and map.get(b, {}).get("button", -1) == control(b)[3]


static func control(id: String) -> Array:
	for c: Array in CONTROLS:
		if c[0] == id:
			return c
	return []

func describe(id: String) -> String:
	var b: Dictionary = map.get(id, {})
	if b.is_empty():
		return "unbound"
	if b.has("button"):
		return "button %d" % int(b.button)
	if b.has("x"):
		return "axes %d %s / %d %s" % [int(b.x), "+" if int(b.sx) > 0 else "-", int(b.y), "+" if int(b.sy) > 0 else "-"]
	return "axis %d %s" % [int(b.axis), "+" if int(b.sign) > 0 else "-"]

func pressed(device: int, button: int) -> bool:
	for c: Array in CONTROLS:
		if c[2] == "button" and c[3] == button:
			return _down(device, map.get(c[0], {}))
	return false

func axis(device: int, a: int) -> float:
	for c: Array in CONTROLS:
		var b: Dictionary = map.get(c[0], {})
		if c[2] == "trigger" and c[3] == a:
			if b.has("button"):
				return 1.0 if Input.is_joy_button_pressed(device, int(b.button)) else 0.0
			if b.has("axis"):
				return clampf(Input.get_joy_axis(device, int(b.axis)) * float(b.sign), 0.0, 1.0)
			return 0.0
		if c[2] == "stick" and a in c[3] and b.has("x"):
			var x: bool = a == c[3][0]
			return Input.get_joy_axis(device, int(b.x if x else b.y)) * float(b.sx if x else b.sy)
	return 0.0


func stick(device: int, id: String) -> Vector2:
	var c := control(id)
	return Vector2(axis(device, c[3][0]), axis(device, c[3][1]))


func _down(device: int, b: Dictionary) -> bool:
	if b.has("button"):
		return Input.is_joy_button_pressed(device, int(b.button))
	if b.has("axis"):
		return Input.get_joy_axis(device, int(b.axis)) * float(b.sign) >= PRESS
	return false

func translate(event: InputEvent) -> InputEvent:
	if event is InputEventJoypadButton:
		for c: Array in CONTROLS:
			if c[2] == "button" and map.get(c[0], {}).get("button", -1) == event.button_index:
				var e := InputEventJoypadButton.new()
				e.device = event.device
				e.button_index = c[3]
				e.pressed = event.pressed
				e.pressure = event.pressure
				return e
		return null
	if event is InputEventJoypadMotion:
		for c: Array in CONTROLS:
			var b: Dictionary = map.get(c[0], {})
			if c[2] != "button" or not b.has("axis") or int(b.axis) != event.axis:
				continue
			var v: float = event.axis_value * float(b.sign)
			var was: bool = _held.get(c[0], false)
			if not was and v >= PRESS or was and v < RELEASE:
				_held[c[0]] = not was
				var e := InputEventJoypadButton.new()
				e.device = event.device
				e.button_index = c[3]
				e.pressed = not was
				return e
		return null
	return event

func begin_capture(id: String, device: int) -> void:
	capturing = id
	capture_step = 0
	_rest = {}
	if device >= 0:
		for a in 10:
			_rest[a] = Input.get_joy_axis(device, a)
	var c := control(id)
	if c[2] == "stick":
		capture_note = "%s: push it RIGHT" % c[1]
	else:
		capture_note = "%s: press it now" % c[1]


func cancel_capture() -> void:
	capturing = ""
	capture_note = ""

func capture(event: InputEvent) -> bool:
	if capturing == "":
		return false
	var c := control(capturing)
	var got := {}
	if event is InputEventJoypadButton and event.pressed and c[2] != "stick":
		got = {"button": event.button_index}
	elif event is InputEventJoypadMotion:
		var v: float = event.axis_value - float(_rest.get(event.axis, 0.0))
		if absf(v) < PRESS:
			return false
		got = {"axis": event.axis, "sign": 1 if v > 0.0 else -1}
	if got.is_empty():
		return false
	if c[2] == "stick":
		var b: Dictionary = map.get(capturing, {}).duplicate()
		if capture_step == 0:
			b["x"] = got.axis
			b["sx"] = got.sign
			map[capturing] = b
			capture_step = 1
			capture_note = "%s: now push it DOWN" % c[1]
			return true
		if int(got.axis) == int(b.get("x", -1)):
			return false
		b["y"] = got.axis
		b["sy"] = got.sign
		map[capturing] = b
	else:
		_bind_swapping(capturing, got)
	capturing = ""
	capture_note = ""
	return true

func _bind_swapping(id: String, got: Dictionary) -> void:
	var old: Dictionary = map.get(id, {})
	for k: String in map.keys():
		if k != id and _same(map[k], got):
			map[k] = old
	map[id] = got


static func _same(a: Dictionary, b: Dictionary) -> bool:
	if a.has("button") and b.has("button"):
		return int(a.button) == int(b.button)
	if a.has("axis") and b.has("axis"):
		return int(a.axis) == int(b.axis) and int(a.sign) == int(b.sign)
	return false

static func slot_path(slot: int) -> String:
	return "user://bindings_%d.json" % slot


func to_json() -> String:
	return JSON.stringify(map, "  ")

func from_json(text: String) -> bool:
	var d: Variant = JSON.parse_string(text)
	if not d is Dictionary:
		return false
	var m := {}
	for c: Array in CONTROLS:
		var b: Variant = d.get(c[0], null)
		if b is Dictionary:
			var nb := {}
			for k: String in b:
				nb[k] = int(b[k])
			m[c[0]] = nb
	if m.is_empty():
		return false
	defaults()
	for k: String in m:
		map[k] = m[k]
	return true


func save_slot(slot: int) -> bool:
	var f := FileAccess.open(slot_path(slot), FileAccess.WRITE)
	if f == null:
		return false
	f.store_string(to_json())
	return true


func load_slot(slot: int) -> bool:
	if not FileAccess.file_exists(slot_path(slot)):
		return false
	var f := FileAccess.open(slot_path(slot), FileAccess.READ)
	return f != null and from_json(f.get_as_text())
