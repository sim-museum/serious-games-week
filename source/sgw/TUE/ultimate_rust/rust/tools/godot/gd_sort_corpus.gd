# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
extends SceneTree
func _init() -> void:
	var out := FileAccess.open(OS.get_cmdline_user_args()[0], FileAccess.WRITE)
	var r := RandomNumberGenerator.new()
	r.seed = 7
	for n in range(0, 300, 1):
		var keys := 2 + n % 9 if n % 3 != 0 else 1000
		var a: Array = []
		for i in n:
			a.append([r.randi_range(0, keys), i])
		var b := a.duplicate()
		b.sort_custom(func(x, y): return x[0] < y[0])
		var ks := PackedStringArray()
		var ids := PackedStringArray()
		for e in a:
			ks.append(str(e[0]))
		for e in b:
			ids.append(str(e[1]))
		out.store_line(",".join(ks) + "|" + ",".join(ids))
	out.close()
	quit(0)
