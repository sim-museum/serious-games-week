# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

class_name KeyThrow
extends RefCounted
const LEVELS := [0.2, 0.45, 0.7, 1.0]
const ARROWS := {KEY_LEFT: JOY_BUTTON_DPAD_LEFT, KEY_RIGHT: JOY_BUTTON_DPAD_RIGHT, KEY_UP: JOY_BUTTON_DPAD_UP,
		KEY_DOWN: JOY_BUTTON_DPAD_DOWN}
const BUTTONS := {KEY_KP_4: JOY_BUTTON_LEFT_SHOULDER, KEY_KP_6: JOY_BUTTON_RIGHT_SHOULDER, KEY_KP_5: JOY_BUTTON_A,
		KEY_KP_3: JOY_BUTTON_B, KEY_KP_2: JOY_BUTTON_X, KEY_KP_8: JOY_BUTTON_Y, KEY_KP_PERIOD: JOY_BUTTON_LEFT_STICK}
const NAMES := {KEY_KP_7: "LT", KEY_KP_8: "Y", KEY_KP_9: "RT", KEY_KP_4: "LB", KEY_KP_5: "A", KEY_KP_6: "RB",
		KEY_KP_2: "X", KEY_KP_3: "B", KEY_KP_PERIOD: "L3", KEY_KP_ENTER: "RS"}

var arrow := 0
var lb := false
var rb := false
var x := false
var y := false
var fake := false
var lt_level := -1
var rt_level := -1
var last_trigger := ""
var note := ""


func clear() -> void:
	lb = false
	rb = false
	x = false
	y = false
	fake = false
	lt_level = -1
	rt_level = -1
	last_trigger = ""


func lt() -> float:
	return float(LEVELS[lt_level]) if lt_level >= 0 else 0.0


func rt() -> float:
	return float(LEVELS[rt_level]) if rt_level >= 0 else 0.0

func any() -> bool:
	return lb or rb or x or y or fake or lt_level >= 0 or rt_level >= 0

func apply(g: Gamepad) -> void:
	g.lb_down = lb
	g.rb_down = rb
	g.x_down = x
	g.y_down = y
	g.lt = lt()
	g.rt = rt()

func what() -> String:
	var b: int = ARROWS.get(arrow, -1)
	if b < 0:
		return ""
	if b == JOY_BUTTON_DPAD_DOWN and rt_level >= 0:
		return "cloud"
	if b == JOY_BUTTON_DPAD_DOWN and y:
		return "floater"
	return Gamepad.THROWS[b]

func option(key: int) -> bool:
	match key:
		KEY_KP_4:
			lb = not lb
			note = "inside-out (LB) " + ("on" if lb else "off")
		KEY_KP_6:
			rb = not rb
			note = "outside-in (RB) " + ("on" if rb else "off")
		KEY_KP_2:
			x = not x
			note = "low release (X) " + ("on" if x else "off")
		KEY_KP_8:
			y = not y
			note = "high release (Y) " + ("on" if y else "off")
		KEY_KP_5:
			fake = not fake
			note = "fake that throw (A) " + ("on" if fake else "off")
		KEY_KP_7:
			lt_level = -1 if lt_level >= 0 else 3
			last_trigger = "lt" if lt_level >= 0 else ("rt" if rt_level >= 0 else "")
			note = ("LT %d" % lt_level) if lt_level >= 0 else "LT off"
		KEY_KP_9:
			rt_level = -1 if rt_level >= 0 else 3
			last_trigger = "rt" if rt_level >= 0 else ("lt" if lt_level >= 0 else "")
			note = ("RT %d" % rt_level) if rt_level >= 0 else "RT off"
		KEY_KP_ADD, KEY_KP_SUBTRACT:
			var step := 1 if key == KEY_KP_ADD else -1
			if last_trigger == "lt" and lt_level >= 0:
				lt_level = clampi(lt_level + step, 0, 3)
				note = "LT %d" % lt_level
			elif last_trigger == "rt" and rt_level >= 0:
				rt_level = clampi(rt_level + step, 0, 3)
				note = "RT %d" % rt_level
			else:
				note = "+ and -: a trigger's level (7 or 9 first)"
		KEY_KP_0:
			clear()
			note = "options cleared"
		_:
			return false
	return true
