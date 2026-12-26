# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
extends SceneTree
const KEYS := [KEY_KP_0, KEY_KP_1, KEY_KP_2, KEY_KP_3, KEY_KP_4, KEY_KP_5, KEY_KP_6, KEY_KP_7, KEY_KP_8, KEY_KP_9,
		KEY_KP_ADD, KEY_KP_SUBTRACT, KEY_KP_PERIOD, KEY_KP_ENTER, KEY_LEFT, KEY_RIGHT, KEY_UP, KEY_DOWN, KEY_A, KEY_SPACE]

func state_line(k: KeyThrow, ret: String) -> String:
	var g := Gamepad.new()
	k.apply(g)
	return "%s arrow=%d lb=%s rb=%s x=%s y=%s fake=%s lt=%d rt=%d last=%s note=%s what=%s any=%s ltf=%s rtf=%s pad=%s,%s,%s,%s,%s,%s" % [
			ret, k.arrow, k.lb, k.rb, k.x, k.y, k.fake, k.lt_level, k.rt_level, k.last_trigger, k.note, k.what(), k.any(),
			var_to_str(k.lt()), var_to_str(k.rt()), g.lb_down, g.rb_down, g.x_down, g.y_down, var_to_str(g.lt), var_to_str(g.rt)]

func _init() -> void:
	var out := FileAccess.open(OS.get_cmdline_user_args()[0], FileAccess.WRITE)
	var consts: Array = []
	for key in KEYS:
		consts.append("%d:%s:%s:%s" % [key, str(KeyThrow.ARROWS.get(key, -1)), str(KeyThrow.BUTTONS.get(key, -1)), KeyThrow.NAMES.get(key, "")])
	out.store_line("keys " + " ".join(PackedStringArray(consts)))
	out.store_line("joy %s" % str([JOY_BUTTON_A, JOY_BUTTON_B, JOY_BUTTON_X, JOY_BUTTON_Y, JOY_BUTTON_LEFT_STICK,
			JOY_BUTTON_LEFT_SHOULDER, JOY_BUTTON_RIGHT_SHOULDER, JOY_BUTTON_DPAD_UP, JOY_BUTTON_DPAD_DOWN,
			JOY_BUTTON_DPAD_LEFT, JOY_BUTTON_DPAD_RIGHT]))
	out.store_line("levels %s thrown %s" % [str(KeyThrow.LEVELS), str(Gamepad.THROWS)])
	var r := RandomNumberGenerator.new()
	r.seed = 99
	for c in 60:
		var k := KeyThrow.new()
		out.store_line("seq %d %s" % [c, state_line(k, "-")])
		for s in 40:
			var key: int = KEYS[r.randi_range(0, KEYS.size() - 1)]
			var ret := "-"
			if r.randi_range(0, 3) == 0:
				k.arrow = key if KeyThrow.ARROWS.has(key) else 0
			else:
				ret = str(k.option(key))
			out.store_line("%d.%d %d %s" % [c, s, key, state_line(k, ret)])
	out.close()
	print("key_throw_corpus done")
	quit(0)
