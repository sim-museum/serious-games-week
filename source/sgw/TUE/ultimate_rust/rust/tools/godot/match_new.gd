# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
extends SceneTree

func bits(f: float) -> int:
	var b := PackedByteArray()
	b.resize(8)
	b.encode_double(0, f)
	return b.decode_u64(0)


func dump(tag: String, m) -> void:
	for n in ["rng", "body_rng", "pull_rng", "pose_rng", "poach_rng", "box_rng", "deflect_rng"]:
		print("%s %s %d" % [tag, n, m.get(n).state])
	for t in 2:
		for i in 7:
			print("%s speed %d %d" % [tag, t * 7 + i, bits(m.teams[t][i].speed)])


func _init() -> void:
	var src := FileAccess.get_file_as_string("res://scripts/sim/match.gd")
	src = src.replace("class_name UltimateMatch\n", "")
	var a := src.find("\tstart_point(1)")
	if a < 0:
		printerr("start_point(1) not found")
		quit(1)
		return
	src = src.substr(0, a) + "\tpass" + src.substr(a + "\tstart_point(1)".length())
	var s := GDScript.new()
	s.source_code = src
	if s.reload() != OK:
		printerr("reload failed")
		quit(1)
		return
	dump("pre", s.new(5, -1))
	dump("full", UltimateMatch.new(5, -1))
	quit(0)
