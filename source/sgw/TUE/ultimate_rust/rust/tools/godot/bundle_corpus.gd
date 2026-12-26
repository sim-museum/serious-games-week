# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
extends SceneTree
var out: FileAccess
var r := RandomNumberGenerator.new()
var toks: Array = []
const POOL_N := 12
var pool: Array = []
const SPECIAL_S := [0.0, 0.05, 0.12, 0.119999, 0.3, 0.4, 0.5, 0.9, 0.899999, 1.0]
const BUTTONS := ["backhand", "forehand", "hammer", "floater", "dump", "bogus", "backhand"]
const POSES := ["", "tight", "deny_high", "bogus"]
const FAM_SPECIAL := [0.125, 0.375, 0.005, 0.015, 2.675, 1.005, 0.994999, 0.5]
const KEYKINDS := ["backhand", "forehand", "hammer", "cloud", "blade", "scoober", "upside_down_backhand", "push", "lefty_forehand", "zzz"]

func rf(a: float, b: float) -> float:
	return r.randf_range(a, b)
func ri(a: int, b: int) -> int:
	return r.randi_range(a, b)

func ser(x: Variant) -> void:
	match typeof(x):
		TYPE_NIL:
			toks.append("n")
		TYPE_BOOL:
			toks.append("b:1" if x else "b:0")
		TYPE_INT:
			toks.append("i:%d" % x)
		TYPE_FLOAT:
			toks.append("f:" + PackedFloat64Array([x]).to_byte_array().hex_encode())
		TYPE_STRING, TYPE_STRING_NAME:
			x = String(x)
			toks.append("s:" + x.to_utf8_buffer().hex_encode())
		TYPE_VECTOR3:
			toks.append("v:" + PackedFloat32Array([x.x, x.y, x.z]).to_byte_array().hex_encode())
		TYPE_VECTOR2:
			toks.append("w:" + PackedFloat32Array([x.x, x.y]).to_byte_array().hex_encode())
		TYPE_ARRAY:
			toks.append("[%d" % x.size())
			for e in x:
				ser(e)
		TYPE_DICTIONARY:
			toks.append("{%d" % x.size())
			for k in x:
				ser(k)
				ser(x[k])
		TYPE_PACKED_VECTOR3_ARRAY:
			toks.append("pv%d" % x.size())
			for e in x:
				ser(e)
		_:
			toks.append("?%d" % typeof(x))

func _init() -> void:
	var args := OS.get_cmdline_user_args()
	out = FileAccess.open(args[0], FileAccess.WRITE)
	var cases := int(args[1]) if args.size() > 1 else 300
	r.seed = 4242
	make_pool()
	var t0 := Time.get_ticks_msec()
	for k in cases:
		do_case(k)
		if k % 20 == 19:
			printerr("case %d, %d ms" % [k, Time.get_ticks_msec() - t0])
	ThrowBundle.udbh_on = false
	ThrowBundle.overhead_edge_on = true
	out.close()
	quit(0)

func make_pool() -> void:
	ThrowSolver.for_thrower(null, false)
	DiscFlight.rigid = true
	var kinds := ["backhand", "forehand", "hammer", "high_backhand"]
	for i in POOL_N:
		var tp := Vector3(rf(-30.0, 30.0), 0.0, rf(-10.0, 10.0))
		var ang := rf(-PI, PI)
		var dist := rf(8.0, 35.0)
		var ki := ri(0, 3)
		var huck := ri(0, 1) == 1
		var io := ri(0, 1) == 1
		var target := tp + Vector3(cos(ang), 0.0, sin(ang)) * dist
		var rel := ThrowSolver.solve(tp, target, kinds[ki], huck, io)
		pool.append(rel.path)

func gen_path() -> Array:
	var use_pool := ri(0, 1) == 0
	var pidx := ri(0, POOL_N - 1)
	var dx := rf(-20.0, 20.0)
	var dz := rf(-10.0, 10.0)
	var p0 := Vector3(rf(-30.0, 30.0), rf(0.8, 2.0), rf(-15.0, 15.0))
	var spd := rf(8.0, 25.0)
	var ang := rf(-PI, PI)
	var el := rf(-0.1, 0.6)
	var path: Array = []
	if use_pool:
		for e in pool[pidx]:
			path.append([e[0], e[1] + Vector3(dx, 0.0, dz)])
		return path
	var vx := spd * cos(el) * cos(ang)
	var vy := spd * sin(el)
	var vz := spd * cos(el) * sin(ang)
	for i in 120:
		var t := float(i) / 30.0
		var pos := Vector3(p0.x + vx * t, p0.y + vy * t - 4.9 * t * t, p0.z + vz * t)
		path.append([t, pos])
		if pos.y < 0.0:
			break
	return path

func gen_scene(path: Array) -> Dictionary:
	var w := rf(0.0, 0.8)
	var kfrac := rf(0.6, 1.0)
	var piv := Vector3.ZERO
	var piv_t := 0.0
	if path.size() > 0:
		var pe: Array = path[clampi(int(float(path.size()) * kfrac) - 1, 0, path.size() - 1)]
		piv_t = pe[0]
		piv = pe[1]
	var ang := rf(-PI, PI)
	var stop := rf(2.0, 12.0)
	var lagv := rf(0.0, 0.6)
	var has_lag := ri(0, 1) == 1
	var has_who := ri(0, 1) == 1
	var who := ri(0, 6)
	var use_acc := ri(0, 1) == 1
	var pace := rf(3.0, 8.0)
	var v0 := rf(0.0, 6.0)
	var vmax := rf(6.0, 9.0)
	var acc := rf(2.0, 8.0)
	var back := rf(0.0, 4.0)
	var jx := rf(-2.0, 2.0)
	var jz := rf(-2.0, 2.0)
	var top := rf(2.0, 4.0)
	var reach := rf(0.5, 1.2)
	var dir := Vector3(cos(ang), 0.0, sin(ang))
	var recv := {"pos": Vector3.ZERO, "dir": dir, "stop": stop, "top": top, "reach": reach}
	if has_lag:
		recv["lag"] = lagv
	if has_who:
		recv["who"] = who
	if use_acc:
		recv["v0"] = v0
		recv["vmax"] = vmax
		recv["acc"] = acc
	else:
		recv["pace"] = pace
	var run_p := minf(ThrowBundle._recv_run(recv, maxf(w + piv_t - float(recv.get("lag", 0.0)), 0.0)), stop)
	recv["pos"] = Vector3(piv.x, 0.0, piv.z) - dir * (run_p + back - 2.0) + Vector3(jx, 0.0, jz)
	var defs: Array = []
	var nd := ri(0, 4)
	for i in nd:
		var ox := rf(-9.0, 9.0)
		var oz := rf(-9.0, 9.0)
		var vx := rf(-4.0, 4.0)
		var vz := rf(-4.0, 4.0)
		var speed := rf(2.0, 6.0)
		var tall := rf(1.5, 1.95)
		var mark := ri(0, 2) == 0
		var has_leap := ri(0, 4) == 0
		var leap := rf(0.0, 0.6)
		var pose_i := ri(0, 4)
		var has_of := ri(0, 2) == 0
		var of := ri(0, 6)
		var has_vel := ri(0, 3) != 0
		var d := {"pos": Vector3(piv.x + ox, 0.0, piv.z + oz), "speed": speed, "tall": tall, "mark": mark}
		if has_vel or not mark:
			d["vel"] = Vector3(vx, 0.0, vz)
		if has_leap:
			d["leap"] = leap
		if pose_i < 4:
			d["pose"] = POSES[pose_i]
		if has_of:
			d["of"] = of
		defs.append(d)
	var react := rf(0.1, 0.5)
	var rw := rf(0.0, 0.9)
	var use_rw := ri(0, 1) == 1
	var mk := rf(0.0, 1.5)
	var use_mk := ri(0, 2) == 0
	return {"recv": recv, "defs": defs, "w": w, "react": react, "rw": rw if use_rw else -1.0, "mk": mk if use_mk else 1.0}

func ids() -> Array:
	var a: Array = []
	for row in ThrowBundle.ROWS:
		a.append(row.id)
	return a

func rand_rows(maxn: int, maxc: int) -> Dictionary:
	var id_list := ids()
	var rows := {}
	var nrows := ri(0, maxn)
	for i in nrows:
		rows[id_list[ri(0, id_list.size() - 1)]] = ri(0, maxc)
	return rows

func pick_variants(weighed: Array, rows: Dictionary) -> void:
	var nh := ri(0, 8)
	var history: Array = []
	for i in nh:
		var f: Array = ThrowBundle.AI_FAMILIES[ri(0, ThrowBundle.AI_FAMILIES.size() - 1)]
		history.append(ThrowBundle.family_key(f))
	history.append("zz@0.00")
	var variants := [[true, "", {}], [false, "", {}], [true, "match", rows], [false, "match", rows], [true, "show", rows], [true, "show", {}], [true, "match", {}]]
	for edge in [true, false]:
		ThrowBundle.overhead_edge_on = edge
		for v in variants:
			ser(ThrowBundle.pick(weighed, history, v[0], v[1], v[2]))
		ser(ThrowBundle._mix_cost(weighed, rows))
		ser(ThrowBundle._pick_show(weighed, history, rows))
	ThrowBundle.overhead_edge_on = true

func do_case(k: int) -> void:
	toks = []
	var m := k % 10
	toks.append("m%d" % m)
	var id_list := ids()
	if m == 0:
		var s := rf(-0.3, 1.4)
		for id in id_list:
			var row := ThrowBundle.row(id)
			ser(row)
			ser(ThrowBundle.is_band(row))
			ser(ThrowBundle.slices(row))
			ser(ThrowBundle.slice_of(row, s))
			ser(ThrowBundle.slice_of(row, 0.25))
			ser(ThrowBundle.slice_of(row, 1.0))
			ser(ThrowBundle.samples(row))
			ser(ThrowBundle.made_with(row, "pad"))
			ser(ThrowBundle.made_with(row, "keys"))
			ser(ThrowBundle.triggers(row, s))
		ser(ThrowBundle.row(""))
		ser(ThrowBundle.row("nope"))
		ser(ThrowBundle.ROWS.size())
	elif m == 1:
		for id in id_list:
			var row := ThrowBundle.row(id)
			var idx := ri(0, 10)
			var v := rf(0.0, 1.0)
			var s1: float = SPECIAL_S[idx] if idx < 10 else v
			var side: String = ["backhand", "forehand"][ri(0, 1)]
			var dist := rf(3.0, 30.0)
			var s2 := rf(0.0, 1.0)
			ser(ThrowBundle.opts_for(row, s1, side, dist))
			ser(ThrowBundle.opts_for(row, s2, side, dist))
			ser(ThrowBundle.opts_for(row, s1))
			ser(ThrowBundle.opts_for(row, 1.0, side, dist))
	elif m == 2:
		for i in 60:
			var bt: String = BUTTONS[ri(0, 6)]
			var lb := ri(0, 1) == 1
			var rb := ri(0, 1) == 1
			var x := ri(0, 1) == 1
			var y := ri(0, 1) == 1
			var li := ri(0, 4)
			var lrand := rf(0.0, 1.0)
			var ti := ri(0, 4)
			var trand := rf(0.0, 1.0)
			var lt: float = [0.0, 0.05, 0.12, lrand, 1.0][li]
			var rt: float = [0.0, 0.05, 0.12, trand, 1.0][ti]
			ThrowBundle.udbh_on = ri(0, 1) == 1
			ser(ThrowBundle.classify(bt, lb, rb, x, y, lt, rt))
		ThrowBundle.udbh_on = false
	elif m == 3:
		for kind in KEYKINDS:
			for hs in [[false, false], [true, false], [false, true], [true, true]]:
				ser(ThrowBundle.classify_keys(kind, hs[0], hs[1]))
		for i in 12:
			var row: String = id_list[ri(0, id_list.size() - 1)]
			var idx := ri(0, 8)
			var v := rf(0.0, 1.0)
			var fv: float = FAM_SPECIAL[idx] if idx < 8 else v
			toks.append("s:" + ThrowBundle.family_key([row, fv]).to_utf8_buffer().hex_encode())
		for f in ThrowBundle.AI_FAMILIES:
			toks.append("s:" + ThrowBundle.family_key(f).to_utf8_buffer().hex_encode())
		for id in id_list:
			ser(ThrowBundle.mix_group(id))
		for id in ["zzz", "", "hammer_x", "k_high_bh", "k_io_bh", "k_io_fh", "fhx", "udbh2"]:
			ser(ThrowBundle.mix_group(id))
	elif m == 4:
		for i in 6:
			var path := gen_path()
			var pts := PackedVector3Array()
			var dup := ri(0, 3) == 0
			var cut := ri(0, 4)
			for e in path:
				pts.append(e[1])
				if dup:
					pts.append(e[1])
			if cut == 0:
				pts = PackedVector3Array()
			elif cut == 1 and pts.size() > 0:
				pts = pts.slice(0, 1)
			elif cut == 2 and pts.size() > 1:
				pts = pts.slice(0, 2)
			var n := ri(2, 12)
			ser(ThrowBundle.resample(pts, n))
		for i in 20:
			var a := Vector3(rf(-10.0, 10.0), rf(0.0, 2.0), rf(-10.0, 10.0))
			var same := ri(0, 9) == 0
			var b := a + Vector3(rf(-6.0, 6.0), rf(-1.0, 1.0), rf(-6.0, 6.0))
			if same:
				b = a
			var onl := ri(0, 4) == 0
			var u := rf(0.1, 0.9)
			var cn := Vector3(rf(-0.6, 0.6), rf(0.0, 1.5), rf(-0.6, 0.6))
			var cfar := Vector3(rf(-10.0, 10.0), rf(0.0, 1.5), rf(-10.0, 10.0))
			var c := a.lerp(b, u) + cn
			if onl:
				c = a + (b - a) * u
			var far := ri(0, 4) == 0
			if far:
				c = cfar
			var rr := rf(0.1, 1.0)
			var use_r := ri(0, 1) == 1
			ser(ThrowBundle.round_body(a, b, c, rr) if use_r else ThrowBundle.round_body(a, b, c))
		for i in 20:
			var h := rf(-0.1, 3.2)
			var tall := rf(1.4, 2.0)
			ser(ThrowBundle.block_reach(h, tall))
		for i in 20:
			var h := rf(0.0, 3.0)
			var top := rf(1.5, 3.0)
			var reach := rf(0.3, 1.2)
			ser(ThrowBundle.catch_reach(h, top, reach))
		for i in 30:
			var a := rf(-PI, PI)
			var sp := rf(0.0, 8.0)
			var rc := Vector3(rf(-10.0, 10.0), 0.0, rf(-10.0, 10.0))
			var dirv := Vector3(cos(a), 0.0, sin(a))
			var back := rf(0.0, 3.0)
			var j1 := rf(-1.0, 1.0)
			var j2 := rf(-1.0, 1.0)
			var ahead := rf(-1.0, 4.0)
			var j3 := rf(-1.0, 1.0)
			var j4 := rf(-1.0, 1.0)
			var c := rc - dirv * back + Vector3(j1, 0.0, j2)
			var q := rc + dirv * ahead + Vector3(j3, rf(0.5, 2.0), j4)
			ser(ThrowBundle.trailing(c, rc, dirv * sp, q))
		for i in 10:
			var recv := {"pace": rf(3.0, 8.0)}
			var accv := ri(0, 1) == 1
			var v0 := rf(0.0, 6.0)
			var vmax := rf(0.0, 9.0)
			var acc := rf(2.0, 8.0)
			var t := rf(-0.2, 4.0)
			if accv:
				recv = {"pace": 5.0, "v0": v0, "vmax": vmax, "acc": acc}
			ser(ThrowBundle._recv_run(recv, t))
			ser(ThrowBundle._recv_speed(recv, t))
	elif m <= 7:
		var ok_n := 0
		var caught := 0
		var cont := 0
		for rep in 4:
			for i in 6:
				var path := gen_path()
				var sc := gen_scene(path)
				var c := (i % 3)
				var res: Dictionary
				if c == 0:
					res = ThrowBundle.weigh(path, sc.w, sc.defs, sc.recv, sc.react)
				elif c == 1:
					res = ThrowBundle.weigh(path, sc.w, sc.defs, sc.recv, sc.react, sc.rw, sc.mk)
				else:
					res = ThrowBundle.weigh(path, sc.w, sc.defs, sc.recv, sc.react, sc.rw)
				ser(res)
				if res.ok:
					ok_n += 1
				if res.catch >= 0.0:
					caught += 1
				if res.get("contested", false):
					cont += 1
		printerr("weigh case %d: %d ok, %d caught, %d contested of 24" % [k, ok_n, caught, cont])
	elif m == 8:
		var weighed: Array = []
		for f in ThrowBundle.AI_FAMILIES:
			var path := gen_path()
			var sc := gen_scene(path)
			var res := ThrowBundle.weigh(path, sc.w, sc.defs, sc.recv, sc.react, sc.rw, sc.mk)
			weighed.append([f.duplicate(), res])
		var rows := rand_rows(6, 8)
		pick_variants(weighed, rows)
	else:
		var weighed: Array = []
		for f in ThrowBundle.AI_FAMILIES:
			var okv := ri(0, 3) != 0
			var sc := float(ri(-8, 8)) * 0.25
			var res := {"ok": okv, "why": "", "catch": 1.0, "near_d": 0.0, "near_r": 0.5, "score": sc if okv else -1e9}
			weighed.append([f.duplicate(), res])
		var rows := rand_rows(8, 6)
		pick_variants(weighed, rows)
		ser(ThrowBundle.row("floater"))
	out.store_line("case %d %s" % [k, " ".join(PackedStringArray(toks))])
