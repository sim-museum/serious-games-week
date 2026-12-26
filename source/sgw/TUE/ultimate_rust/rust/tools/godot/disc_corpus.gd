# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
extends SceneTree
var out: FileAccess
func f(x: float) -> String:
	return "f:" + PackedFloat64Array([x]).to_byte_array().hex_encode()
func v(x: Vector3) -> String:
	return "v:" + PackedFloat32Array([x.x, x.y, x.z]).to_byte_array().hex_encode()
func _init() -> void:
	out = FileAccess.open(OS.get_cmdline_user_args()[0], FileAccess.WRITE)
	var r := RandomNumberGenerator.new()
	r.seed = 4242
	for k in 240:
		var model := k % 4
		var heading := Vector3(r.randf_range(-1, 1), 0, r.randf_range(-1, 1)).normalized()
		var n := DiscFlight.attitude(heading, r.randf_range(-0.3, 0.4), r.randf_range(-0.8, 0.8))
		var speed := r.randf_range(4.0, 28.0)
		var vel := heading.rotated(heading.cross(Vector3.UP).normalized(), r.randf_range(-0.2, 0.5)) * speed
		var s := DiscFlight.State.new(Vector3(r.randf_range(-40, 40), r.randf_range(0.6, 1.8), r.randf_range(-15, 15)), vel, n)
		s.set_spin(r.randf_range(-90.0, 90.0))
		var wind := Vector3.ZERO
		if model == 2:
			s.power = true
			s.p_roll0 = r.randf_range(-1.0, 1.0)
			s.p_twist = r.randf_range(-0.8, 0.8)
			s.p_alpha = r.randf_range(0.0, 0.15)
		if model == 3:
			wind = Vector3(r.randf_range(-6, 6), 0, r.randf_range(-6, 6))
		DiscFlight.rigid = model != 1
		var path: Array
		var catch_h := 0.0 if k % 3 == 0 else 1.2
		if model == 3 and k % 8 == 3:
			path = DiscFlight.simulate_to(s, 1.0 / 120.0, s.pos, heading, r.randf_range(5, 60), 12.0, wind)
		else:
			path = DiscFlight.simulate(s, 1.0 / 120.0, catch_h, 12.0, wind)
		var toks := []
		for e in path:
			toks.append(f(e[0]))
			toks.append(v(e[1]))
		out.store_line("path %d %s %s %s %s %s %s | %s" % [k, v(heading), v(n), v(s.pos), v(s.vel), v(s.ang), v(wind), " ".join(PackedStringArray(toks))])
	DiscFlight.rigid = true
	out.close()
	quit(0)
