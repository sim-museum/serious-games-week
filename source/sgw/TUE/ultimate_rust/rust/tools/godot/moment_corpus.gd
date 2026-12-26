# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
extends SceneTree
const WINDS := [Vector3(7.0, 0, 1.0), Vector3(-2.0, 0, 2.5), Vector3(-5.0, 0, 0.5), Vector3(0.4, 0, 3.4)]
var full := false

func hexf(x: float) -> String:
	return PackedFloat64Array([x]).to_byte_array().hex_encode()

func ser(v: Variant) -> String:
	match typeof(v):
		TYPE_INT: return "i%d" % v
		TYPE_FLOAT: return "f" + hexf(v)
		TYPE_BOOL: return "b1" if v else "b0"
		TYPE_STRING, TYPE_STRING_NAME: return "s%d:%s" % [String(v).length(), String(v)]
		TYPE_VECTOR2: return "v2" + PackedFloat32Array([v.x, v.y]).to_byte_array().hex_encode()
		TYPE_VECTOR3: return "v3" + PackedFloat32Array([v.x, v.y, v.z]).to_byte_array().hex_encode()
		TYPE_ARRAY:
			var p: Array = []
			for e in v:
				p.append(ser(e))
			return "[" + ",".join(PackedStringArray(p)) + "]"
		TYPE_DICTIONARY:
			var p: Array = []
			for k in v:
				p.append(ser(k) + "=" + ser(v[k]))
			return "{" + ",".join(PackedStringArray(p)) + "}"
		TYPE_NIL: return "nil"
	return "?%d" % typeof(v)

func fnv(s: String) -> int:
	var h := -3750763034362895579
	for b in s.to_utf8_buffer():
		h = (h ^ int(b)) * 0x100000001b3
	return h

func _init() -> void:
	var a := OS.get_cmdline_user_args()
	var ticks := int(a[1]) if a.size() > 1 else 6000
	full = OS.get_environment("FULL") != ""
	var out := FileAccess.open(a[0], FileAccess.WRITE)
	var runs := [["match", 1], ["match", 2], ["match", 3], ["match", 4], ["match", 5], ["match", 6], ["pickup", 1],
			["pickup", 2], ["pickup_small", 1]]
	var n := 0
	for run in runs:
		var m := UltimateMatch.new(int(run[1]), -1)
		m.async_ai = false
		if run[0] == "pickup":
			m.start_pickup(false)
		elif run[0] == "pickup_small":
			m.start_pickup(true)
		var k := 0
		for tick in ticks:
			m.step()
			if tick % 100 != 99:
				continue
			k += 1
			for team in 2:
				var saved := [m.wind, m.stall_called, m.defence[1 - m.offence], m.play[m.offence]]
				if k % 5 != 0:
					m.wind = WINDS[k % 5 - 1]
				if k % 7 == 3:
					m.stall_called = 7
				if k % 3 == 2:
					m.defence[1 - m.offence] = "zone"
				if k % 4 == 1:
					m.play[m.offence] = "horizontal"
				var info := Moment.read(m, team)
				var s := ser(info)
				var sizes := "%d %d %d %d %d %d" % [info.players.size(), info.options.size(), info.moves.size(), info.ideas.size(),
						info.drills.size(), info.blind.size()]
				out.store_line("%s %d %d %d %s %s" % [run[0], run[1], tick, team, sizes, s if full else "%016x" % fnv(s)])
				n += 1
				m.wind = saved[0]
				m.stall_called = saved[1]
				m.defence[1 - m.offence] = saved[2]
				m.play[m.offence] = saved[3]
	out.store_line("table " + ser(GameMenu.TEAM_LINES))
	out.close()
	print("moment_corpus: ", n, " reads")
	quit(0)
