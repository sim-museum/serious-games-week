# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
extends SceneTree
var out: FileAccess
var r := RandomNumberGenerator.new()
var toks: Array = []
const KS := ["backhand", "forehand", "hammer", "pull", "pull_forehand", "high_backhand", "high_forehand", "cloud", "blade",
		"scoober", "upside_down_backhand", "push", "lefty_forehand", "low_backhand", "low_forehand"]

func f(x: float) -> void:
	toks.append("f:" + PackedFloat64Array([x]).to_byte_array().hex_encode())
func v(x: Vector3) -> void:
	toks.append("v:" + PackedFloat32Array([x.x, x.y, x.z]).to_byte_array().hex_encode())
func b(x: bool) -> void:
	toks.append("b:1" if x else "b:0")
func n(x: int) -> void:
	toks.append("i:%d" % x)
func arr4(a: Variant) -> void:
	if a == null:
		n(-1)
		return
	n(a.size())
	for e in a:
		f(e)
func path_out(p: Array) -> void:
	n(p.size())
	for e in p:
		f(e[0])
		v(e[1])
func state_out(s: DiscFlight.State) -> void:
	v(s.pos); v(s.vel); v(s.normal); v(s.ang); f(s.time); b(s.power); f(s.p_roll0); f(s.p_twist); f(s.p_alpha); b(s.p_topped)
func rel_out(x: ThrowSolver.Release) -> void:
	f(x.speed); v(x.arrival); f(x.flight_time); b(x.reachable); b(x.inside_out); b(x.touch); b(x.outside_in)
	f(x.bounce); f(x.floaty); f(x.high); b(x.huck); b(x.power)
	state_out(x.state)
	path_out(x.path)
func opt() -> float:
	var u := r.randf()
	return u if r.randi_range(0, 2) == 0 else 0.0
func reset_statics() -> void:
	ThrowSolver.for_thrower(null, false)
	ThrowSolver.wind = Vector3.ZERO
	ThrowSolver.wind_tilt = Vector3.ZERO
	ThrowSolver.aim_height = ThrowSolver.CATCH_HEIGHT
	ThrowSolver.cloud_high = false
	ThrowSolver.force_roll = 0.0
	ThrowSolver.aim_fix = true
	ThrowSolver._row = null
	ThrowSolver.touch = false
	ThrowSolver.hammer_roll = ThrowSolver.HAMMER_ROLL
	ThrowSolver.shape = {}
	ThrowSolver.arc = 0.0
	ThrowSolver.roll_over = 0.0
	ThrowSolver.rounds = 4
	ThrowSolver.iters = 14
	DiscFlight.rigid = true

func _init() -> void:
	var args := OS.get_cmdline_user_args()
	out = FileAccess.open(args[0], FileAccess.WRITE)
	var cases := int(args[1]) if args.size() > 1 else 144
	r.seed = 777
	var t0 := Time.get_ticks_msec()
	for k in cases:
		do_case(k)
		if k % 12 == 11:
			printerr("case %d, %d ms" % [k, Time.get_ticks_msec() - t0])
	reset_statics()
	ThrowSolver._shape_memo.clear()
	out.close()
	quit(0)

func do_case(k: int) -> void:
	reset_statics()
	toks = []
	var m := k % 12
	var ti := r.randi_range(0, 4)
	var hgt := r.randf_range(1.5, 1.95)
	var tk := r.randf_range(0.9, 1.2)
	var lefty := r.randi_range(0, 1) == 1
	var whole := r.randi_range(0, 3) == 0
	var wx := r.randf_range(-5.0, 5.0)
	var wz := r.randf_range(-5.0, 5.0)
	var wmode := r.randi_range(0, 3)
	var low_aim := r.randi_range(0, 5) == 0
	var point_mass := r.randi_range(0, 7) == 0
	var fast := r.randi_range(0, 1) == 1
	var tp := Vector3(r.randf_range(-40.0, 40.0), 0.0, r.randf_range(-15.0, 15.0))
	var ang := r.randf_range(-PI, PI)
	var dist := r.randf_range(3.0, 58.0)
	var ki := r.randi_range(0, 14)
	var huck := r.randi_range(0, 1) == 1
	var io := r.randi_range(0, 2) == 0
	var oi := r.randi_range(0, 1) == 1
	var bounce := opt()
	var floaty := opt()
	var high := opt()
	var more := opt()
	var hook := opt()
	var more_p := r.randf()
	var dialed := r.randi_range(0, 2) != 0
	var anhyz := r.randf_range(0.0, 45.0) if r.randi_range(0, 2) == 0 else 0.0
	var bend := r.randi_range(0, 3) == 0
	var pull_oi := r.randi_range(0, 2) == 0
	var roll := r.randi_range(0, 3) == 0
	var lift := r.randf_range(-4.0, 4.0)
	var cloud_high := r.randi_range(0, 2) == 0
	var arc := r.randf() if r.randi_range(0, 1) == 1 else 0.0
	var roll_over := r.randf()
	var spd := r.randf_range(8.0, 27.0)
	var force_roll := r.randf_range(-10.0, 10.0)
	var set_shape := r.randi_range(0, 1) == 1
	var kind: String = KS[ki]
	var bf: String = "backhand" if ki % 2 == 0 else "forehand"
	var pf: String = "pull" if ki % 2 == 0 else "pull_forehand"
	if ti == 0:
		ThrowSolver.for_thrower(null, whole)
	else:
		var p := PlayerState.new(0, 0, 1)
		p.height = hgt
		p.throw_k = tk
		p.lefty = lefty
		ThrowSolver.for_thrower(p, whole)
	if wmode == 1:
		ThrowSolver.wind = Vector3(wx, 0.0, wz)
		ThrowSolver.wind_tilt = ThrowSolver.wind
	elif wmode == 2:
		ThrowSolver.wind_tilt = Vector3(wx, 0.0, wz)
	if low_aim:
		ThrowSolver.aim_height = 0.9
	DiscFlight.rigid = not point_mass
	if fast:
		ThrowSolver.rounds = 2
		ThrowSolver.iters = 8
	ThrowSolver.cloud_high = cloud_high
	ThrowSolver.arc = arc
	ThrowSolver.roll_over = roll_over
	if m != 4 and m != 7 and m != 0:
		dist = minf(dist, 36.0)
	var target := tp + Vector3(cos(ang), 0.0, sin(ang)) * dist
	var heading := Vector3(cos(ang), 0.0, sin(ang))
	toks.append("m%d" % m)
	v(tp); v(target)
	match m:
		0:
			rel_out(ThrowSolver.solve(tp, target, kind, huck, io))
		1:
			rel_out(ThrowSolver.solve_auto(tp, target, kind, io))
		2:
			rel_out(ThrowSolver.solve_touch(tp, target, bf))
		3:
			rel_out(ThrowSolver.solve_shaped(tp, target, kind, io, oi, bounce, floaty, high, more, hook))
		4:
			rel_out(ThrowSolver.solve_power(tp, target, bf, more_p, dialed, anhyz, bend))
		5:
			rel_out(ThrowSolver.solve_pull(tp, target, pf, pull_oi, more_p, roll, lift))
		6:
			rel_out(ThrowSolver.solve_hammer(tp, target, io, oi, more))
		7:
			rel_out(ThrowSolver.solve_flat_long(tp, target, bf))
		8, 9:
			if set_shape:
				ThrowSolver.shape = {"oi": oi, "io": io, "bounce": bounce, "floaty": floaty, "high": high, "more": more, "hook": hook}
			ThrowSolver.force_roll = force_roll
			ThrowSolver.touch = (k % 3 == 0)
			var kinds := [kind, KS[(ki + 7) % 15], bf, "cloud", "hammer"]
			for kk: String in kinds:
				state_out(ThrowSolver.release_state(tp, heading, kk, huck, io, spd, dist))
				state_out(ThrowSolver.release_state(tp, heading, kk, not huck, not io, spd, -1.0))
				v(ThrowSolver.release_point(tp, heading, kk, dist))
				v(ThrowSolver.release_point(tp, heading, kk))
				f(ThrowSolver.release_forward(kk, dist))
				arr4(ThrowSolver.profile(kk, io, dist))
				arr4(ThrowSolver.profile(kk, not io, 10.0))
			v(ThrowSolver.overhand_point(tp, heading, dist))
			v(ThrowSolver.overhand_point(tp, heading))
			f(ThrowSolver.cloud_range(cloud_high))
			f(ThrowSolver.cloud_range(not cloud_high))
			f(ThrowSolver.force_roll_for(dist))
			f(ThrowSolver.power_nose(dist))
			f(ThrowSolver.power_twist(spd))
			f(ThrowSolver.power_hyzer(spd, more_p))
			f(ThrowSolver.power_reach())
			b(ThrowSolver._shaped()); b(ThrowSolver._bent()); b(ThrowSolver._bouncing())
			v(ThrowSolver._across(kind, heading, target - tp))
			b(ThrowSolver.is_power(tp, target, bf, io))
			arr4(ThrowSolver._interp(ThrowSolver.PROFILE_CLOUD, dist))
		10:
			rel_out(ThrowSolver.solve(tp, target, pf, huck, io))
		11:
			rel_out(ThrowSolver.solve_shaped(tp, target, bf, io, oi, bounce, floaty, high, more, hook))
	if m == 9:
		var st := ThrowSolver.release_state(tp, heading, bf, huck, false, spd, dist)
		var p1 := ThrowSolver._fly(st)
		var p2 := ThrowSolver._fly_pass(st, tp, heading, dist)
		var p3 := ThrowSolver._fly(st, true)
		path_out(p1); path_out(p2); path_out(p3)
		for dd in [dist, dist * 0.5, dist * 2.0, 1000.0]:
			var c := ThrowSolver._crossing(p1, tp, heading, dd)
			n(c.size())
			if not c.is_empty():
				f(c[0]); v(c[1])
			path_out(ThrowSolver._to_crossing(p1, tp, heading, dd))
			b(ThrowSolver._dips(p1, tp, heading, dd))
			b(ThrowSolver._dips(p2, tp, heading, dd))
			b(ThrowSolver._backs(p1, tp, heading))
			b(ThrowSolver._backs(p3, tp, heading))
		f(ThrowSolver.tilt_late(st, bf))
		f(ThrowSolver.tilt_late(st, "hammer"))
		var ps := ThrowSolver.power_state(tp, heading, bf, spd, dist, more_p * 40.0 - 10.0)
		state_out(ps)
		var pp := ThrowSolver._power_fly(ps, tp, dist)
		path_out(pp)
		b(ThrowSolver._power_out(pp, tp, dist))
		state_out(ThrowSolver.power_state(tp, heading, pf, spd, dist, anhyz, 12.0, -1.0))
	out.store_line("case %d %s" % [k, " ".join(PackedStringArray(toks))])
