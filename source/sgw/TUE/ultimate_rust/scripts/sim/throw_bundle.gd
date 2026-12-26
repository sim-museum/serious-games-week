# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

class_name ThrowBundle
extends RefCounted

static var udbh_on := false

const SLICES := 4
const SAMPLES := [0.0, 0.25, 0.5, 0.75, 1.0]

const ROWS := [
	{"id": "bh", "name": "Backhand", "pad": "D-pad ◀", "keys": "1, click", "button": "backhand"},
	{"id": "bh_more", "name": "Backhand, more speed", "pad": "RT (sweep) + D-pad ◀", "keys": "", "button": "backhand", "axis": "rt"},
	{"id": "bh_lt", "name": "Backhand, touch to air bounce", "pad": "LT (sweep) + D-pad ◀", "keys": "", "button": "backhand", "axis": "lt"},
	{"id": "bh_high", "name": "Backhand, high release", "pad": "LT + RT (sweep both) + D-pad ◀; Y held = full", "keys": "",
			"button": "backhand", "axis": "both"},
	{"id": "bh_low", "name": "Backhand, low release", "pad": "X held + D-pad ◀", "keys": "1 (advanced: ◀ with 2)", "button": "backhand", "x": true},
	{"id": "bh_hyzer", "name": "Backhand inside-out (hyzer)", "pad": "LB held + D-pad ◀, RT sweeps the bend", "keys": "",
			"button": "backhand", "lb": true, "axis": "rt"},
	{"id": "bh_anhyzer", "name": "Backhand outside-in (anhyzer)", "pad": "RB held + D-pad ◀, RT sweeps the bend", "keys": "",
			"button": "backhand", "rb": true, "axis": "rt"},
	{"id": "bh_hyzer_hook", "name": "Backhand inside-out, hooked high", "pad": "LB held + D-pad ◀, LT sweeps the hook", "keys": "",
			"button": "backhand", "lb": true, "axis": "lt"},
	{"id": "bh_anhyzer_hook", "name": "Backhand outside-in, hooked high", "pad": "RB held + D-pad ◀, LT sweeps the hook", "keys": "7 (advanced: ◀ with 6 and 7)",
			"button": "backhand", "rb": true, "axis": "lt"},
	{"id": "bh_hyzer_bounce", "name": "Backhand inside-out air bounce", "pad": "LB + X held + D-pad ◀, LT sweeps the bounce", "keys": "",
			"button": "backhand", "lb": true, "x": true, "axis": "lt"},
	{"id": "bh_anhyzer_bounce", "name": "Backhand outside-in air bounce", "pad": "RB + X held + D-pad ◀, LT sweeps the bounce", "keys": "",
			"button": "backhand", "rb": true, "x": true, "axis": "lt"},
	{"id": "fh", "name": "Forehand", "pad": "D-pad ▶", "keys": "2, click", "button": "forehand"},
	{"id": "fh_more", "name": "Forehand, more speed", "pad": "RT (sweep) + D-pad ▶", "keys": "", "button": "forehand", "axis": "rt"},
	{"id": "fh_lt", "name": "Forehand, touch to air bounce", "pad": "LT (sweep) + D-pad ▶", "keys": "", "button": "forehand", "axis": "lt"},
	{"id": "fh_high", "name": "Forehand, high release", "pad": "LT + RT (sweep both) + D-pad ▶; Y held = full", "keys": "",
			"button": "forehand", "axis": "both"},
	{"id": "fh_low", "name": "Forehand, low release", "pad": "X held + D-pad ▶", "keys": "3 (advanced: ▶ with 2)", "button": "forehand", "x": true},
	{"id": "fh_hyzer", "name": "Forehand inside-out (hyzer)", "pad": "LB held + D-pad ▶, RT sweeps the bend", "keys": "",
			"button": "forehand", "lb": true, "axis": "rt"},
	{"id": "fh_anhyzer", "name": "Forehand outside-in (anhyzer)", "pad": "RB held + D-pad ▶, RT sweeps the bend", "keys": "",
			"button": "forehand", "rb": true, "axis": "rt"},
	{"id": "fh_hyzer_hook", "name": "Forehand inside-out, hooked high", "pad": "LB held + D-pad ▶, LT sweeps the hook", "keys": "",
			"button": "forehand", "lb": true, "axis": "lt"},
	{"id": "fh_anhyzer_hook", "name": "Forehand outside-in, hooked high", "pad": "RB held + D-pad ▶, LT sweeps the hook", "keys": "9 (advanced: ▶ with 6 and 7)",
			"button": "forehand", "rb": true, "axis": "lt"},
	{"id": "fh_hyzer_bounce", "name": "Forehand inside-out air bounce", "pad": "LB + X held + D-pad ▶, LT sweeps the bounce", "keys": "",
			"button": "forehand", "lb": true, "x": true, "axis": "lt"},
	{"id": "fh_anhyzer_bounce", "name": "Forehand outside-in air bounce", "pad": "RB + X held + D-pad ▶, LT sweeps the bounce", "keys": "",
			"button": "forehand", "rb": true, "x": true, "axis": "lt"},
	{"id": "hammer", "name": "Hammer", "pad": "D-pad ▲", "keys": "3, click", "button": "hammer"},
	{"id": "hammer_lt", "name": "Hammer, low to arced high", "pad": "LT (sweep) + D-pad ▲", "keys": "",
			"button": "hammer", "axis": "lt"},
	{"id": "hammer_lb", "name": "Hammer short of vertical (blade)", "pad": "LB held + D-pad ▲, RT sweeps", "keys": "",
			"button": "hammer", "lb": true, "axis": "rt"},
	{"id": "hammer_rb", "name": "Upside-down forehand (scoober): past vertical", "pad": "RB held + D-pad ▲, RT sweeps the angle off vertical", "keys": "",
			"button": "hammer", "rb": true, "axis": "rt"},
	{"id": "udbh", "name": "Upside-down backhand: its plane held to rolled over", "pad": "Y held + D-pad ▲, RT sweeps the roll-over (LT its arc)",
			"keys": "9, click (rolled over)", "button": "hammer", "y": true, "axis": "rt"},
	{"id": "floater", "name": "Floater to cloud", "pad": "Y held + D-pad ▼, RT sweeps the float (all the way: the cloud)", "y": true, "keys": "7, click (the cloud)",
			"button": "floater", "axis": "rt"},
	{"id": "k_high_bh", "name": "High backhand (shoulder)", "pad": "", "keys": "H, 1, click", "kind": "high_backhand"},
	{"id": "k_high_fh", "name": "High forehand (shoulder)", "pad": "", "keys": "H, 2, click", "kind": "high_forehand"},
	{"id": "k_io_bh", "name": "Backhand bent back (break)", "pad": "", "keys": "1, Shift + click", "kind": "backhand", "io": true},
	{"id": "k_io_fh", "name": "Forehand bent back (break)", "pad": "", "keys": "2, Shift + click", "kind": "forehand", "io": true},
	{"id": "k_blade", "name": "Blade", "pad": "", "keys": "4, click", "kind": "blade"},
	{"id": "k_scoober", "name": "Upside-down forehand (scoober)", "pad": "", "keys": "5, click", "kind": "scoober"},
	{"id": "k_push", "name": "Push pass", "pad": "", "keys": "6, click", "kind": "push"},
	{"id": "k_lefty", "name": "Lefty forehand (off hand)", "pad": "", "keys": "8, click", "kind": "lefty_forehand"},
]


static func row(id: String) -> Dictionary:
	for r: Dictionary in ROWS:
		if r.id == id:
			return r
	return {}

static func is_band(r: Dictionary) -> bool:
	return String(r.get("axis", "")) != ""


static func slices(r: Dictionary) -> int:
	return SLICES if is_band(r) else 1

static func slice_of(r: Dictionary, s: float) -> int:
	return clampi(int(s * SLICES), 0, SLICES - 1) if is_band(r) else 0

static func samples(r: Dictionary) -> Array:
	return SAMPLES if is_band(r) else [0.0]

static func made_with(r: Dictionary, device: String) -> bool:
	return String(r.get(device, "")) != ""

static func triggers(r: Dictionary, s: float) -> Array:
	match String(r.get("axis", "")):
		"rt":
			return [0.0, s]
		"lt":
			return [s, 0.0]
		"both":
			return [s, s]
	return [0.0, 0.0]

static func opts_for(r: Dictionary, s: float, side: String = "backhand", dist: float = 10.0) -> Array:
	if not made_with(r, "pad"):
		return [String(r.kind), {"io": r.get("io", false)}]
	var tr := triggers(r, s)
	if r.button == "floater":
		if tr[1] >= Gamepad.CLOUD_RT and dist <= float(ThrowSolver.RANGE.cloud):
			return ["cloud", {}]
		return [side, {"floaty": Gamepad.FLOAT_Y + (1.0 - Gamepad.FLOAT_Y) * clampf(tr[1], 0.0, 1.0)}]
	if r.button == "hammer" and r.get("y", false):
		return [ThrowSolver.UDBH, {"roll": clampf(tr[1], 0.0, 1.0)}]
	var bent: bool = r.get("lb", false) or r.get("rb", false)
	var o := Gamepad.bent_shape(tr[0], tr[1], r.get("x", false)) if bent and r.button != "hammer" else Gamepad.shape_of(tr[0], tr[1])
	if r.button == "hammer" and tr[0] >= Gamepad.TRIGGER_FEEL:
		o = {"arc": clampf(tr[0], 0.0, 1.0)}
	o["oi"] = r.get("lb", false)
	o["io"] = r.get("rb", false) and not r.get("lb", false)
	if r.get("x", false) and not o.has("bounce"):
		o["low"] = true
	if r.get("y", false):
		o["high"] = 1.0
		o.erase("touch")
		o.erase("bounce")
	return [String(r.button), o]

static func classify(button: String, lb: bool, rb: bool, x: bool, y: bool, lt: float, rt: float) -> Array:
	var feel := Gamepad.TRIGGER_FEEL
	match button:
		"floater":
			return ["floater", rt]
		"dump":
			if y:
				return ["floater", rt]
		"hammer":
			if lb:
				return ["hammer_lb", rt]
			if rb:
				return ["hammer_rb", rt]
			if y and udbh_on:
				return ["udbh", rt]
			if lt >= feel:
				return ["hammer_lt", lt]
			return ["hammer", 0.0]
		"backhand", "forehand":
			var k := "bh" if button == "backhand" else "fh"
			if x and (lb or rb) and lt >= feel:
				return [k + ("_hyzer" if lb else "_anhyzer") + "_bounce", lt]
			if x:
				return [k + "_low", 0.0]
			if lb or rb:
				var b := k + ("_hyzer" if lb else "_anhyzer")
				return [b + "_hook", lt] if lt >= feel else [b, rt]
			if y:
				return [k + "_high", 1.0]
			if lt >= feel and rt >= feel:
				return [k + "_high", minf(lt, rt)]
			if lt >= feel:
				return [k + "_lt", lt]
			if rt >= feel:
				return [k + "_more", rt]
			return [k, 0.0]
	return ["", 0.0]

static func classify_keys(kind: String, high: bool, shift: bool) -> Array:
	if high and kind in ["backhand", "forehand"]:
		return ["k_high_" + ("bh" if kind == "backhand" else "fh"), 0.0]
	if shift and kind in ["backhand", "forehand"]:
		return ["k_io_" + ("bh" if kind == "backhand" else "fh"), 0.0]
	match kind:
		"backhand":
			return ["bh", 0.0]
		"forehand":
			return ["fh", 0.0]
		"hammer":
			return ["hammer", 0.0]
		"cloud":
			return ["floater", 1.0]
		"blade":
			return ["k_blade", 0.0]
		"scoober":
			return ["k_scoober", 0.0]
		"upside_down_backhand":
			return ["udbh", 1.0]
		"push":
			return ["k_push", 0.0]
		"lefty_forehand":
			return ["k_lefty", 0.0]
	return ["", 0.0]

static func resample(path: PackedVector3Array, n: int) -> PackedVector3Array:
	var out := PackedVector3Array()
	if path.size() < 2:
		return path
	var cum := PackedFloat32Array([0.0])
	for i in range(1, path.size()):
		cum.append(cum[i - 1] + path[i].distance_to(path[i - 1]))
	var total := cum[cum.size() - 1]
	var j := 1
	for k in n:
		var want := total * float(k) / float(n - 1)
		while j < path.size() - 1 and cum[j] < want:
			j += 1
		var seg := maxf(cum[j] - cum[j - 1], 1e-6)
		out.append(path[j - 1].lerp(path[j], clampf((want - cum[j - 1]) / seg, 0.0, 1.0)))
	return out

const AI_FAMILIES := [
	["bh", 0.0], ["bh_more", 1.0], ["bh_lt", 0.25], ["bh_lt", 1.0], ["bh_high", 1.0], ["bh_low", 0.0],
	["bh_hyzer", 0.0], ["bh_hyzer", 1.0], ["bh_anhyzer", 0.0], ["bh_anhyzer", 1.0], ["bh_hyzer_hook", 1.0],
	["bh_anhyzer_hook", 1.0], ["bh_hyzer_bounce", 1.0], ["bh_anhyzer_bounce", 1.0],
	["fh", 0.0], ["fh_more", 1.0], ["fh_lt", 0.25], ["fh_lt", 1.0], ["fh_high", 1.0], ["fh_low", 0.0],
	["fh_hyzer", 0.0], ["fh_hyzer", 1.0], ["fh_anhyzer", 0.0], ["fh_anhyzer", 1.0], ["fh_hyzer_hook", 1.0],
	["fh_anhyzer_hook", 1.0], ["fh_hyzer_bounce", 1.0], ["fh_anhyzer_bounce", 1.0],
	["hammer", 0.0], ["hammer_lt", 1.0], ["hammer_lb", 0.0], ["hammer_rb", 0.0], ["udbh", 1.0], ["floater", 0.5], ["floater", 1.0],
	["k_high_bh", 0.0], ["k_high_fh", 0.0], ["k_io_bh", 0.0], ["k_io_fh", 0.0], ["k_lefty", 0.0], ["k_blade", 0.0],
	["k_scoober", 0.0], ["k_push", 0.0],
]
const AI_LONG := 24.0
const AI_LONG_FAMILIES := ["bh", "fh", "bh_hyzer", "fh_hyzer", "hammer"]

static func family_key(f: Array) -> String:
	return "%s@%.2f" % [f[0], f[1]]

const BLOCK_GROUND := 0.2
const BLOCK_LOW := 0.45
const BLOCK_SHOULDER := 0.82
const BLOCK_OVER := 1.2
const BLOCK_JUMP := 1.55
const BLOCK_REACH := [0.55, 1.0, 0.75, 0.45]
const BLOCK_DELAY := [0.2, 0.0, 0.3, 0.45]
const POSE_REACH := {"": [1.0, 1.0, 1.0, 1.0], "tight": [1.3, 1.3, 0.0, 0.0], "deny_high": [0.4, 0.7, 1.4, 1.4]}

const SHIELD_R := 0.35
const SHIELD_TOP := 1.9
const SHIELD_K := 0.25

static func round_body(a: Vector3, b: Vector3, c: Vector3, r: float = SHIELD_R) -> float:
	var a2 := Vector2(a.x, a.z)
	var b2 := Vector2(b.x, b.z)
	var c2 := Vector2(c.x, c.z)
	var ab := b2 - a2
	var l2 := ab.length_squared()
	var direct := sqrt(l2)
	if l2 < 1e-6:
		return direct
	var u := (c2 - a2).dot(ab) / l2
	if u <= 0.0 or u >= 1.0:
		return direct
	var near := a2 + ab * u
	var off := near - c2
	var perp := off.length()
	if perp >= r:
		return direct
	var n := off / perp if perp > 1e-4 else Vector2(-ab.y, ab.x).normalized()
	var x := c2 + n * r
	return (x - a2).length() + (b2 - x).length()


static func block_reach(h: float, tall: float) -> Array:
	if h < BLOCK_GROUND or h > BLOCK_JUMP * tall:
		return [0.0, 1e9]
	var band := 0
	if h >= BLOCK_LOW * tall:
		band = 1
	if h >= BLOCK_SHOULDER * tall:
		band = 2
	if h >= BLOCK_OVER * tall:
		band = 3
	return [float(BLOCK_REACH[band]), float(BLOCK_DELAY[band]), band]

static func catch_reach(h: float, top: float, reach: float) -> float:
	return reach if h >= 0.3 and h <= top else 0.0

const RECV_ADJUST := 1.5
const PROX := 1.5
const CONTEST := 0.05
const NEAR_D_W := 2.0
const NEAR_R_CAP := 1.5
const AT_CATCH := 0.15
const AT_CATCH_W := 0.3

const LUNGE := 1.8
const IN_STRIDE := 4.0
const TRAIL_COS := -0.3
const TRAIL_K := 0.2
static func trailing(c: Vector3, rc: Vector3, v: Vector3, q: Vector3) -> bool:
	var vf := Vector2(v.x, v.z)
	if vf.length() < IN_STRIDE:
		return false
	var u := vf.normalized()
	var off := Vector2(c.x - rc.x, c.z - rc.z)
	if off.length() < 0.05 or off.normalized().dot(u) > TRAIL_COS:
		return false
	return Vector2(q.x - rc.x, q.z - rc.z).dot(u) >= -0.3

static func _recv_speed(recv: Dictionary, t: float) -> float:
	if not recv.has("acc"):
		return float(recv.pace)
	return minf(float(recv.v0) + float(recv.acc) * t, float(recv.vmax))

static func _recv_run(recv: Dictionary, t: float) -> float:
	if not recv.has("acc"):
		return float(recv.pace) * t
	var v0 := float(recv.v0)
	var vmax := float(recv.vmax)
	var acc := float(recv.acc)
	var t1 := maxf(vmax - v0, 0.0) / acc
	if t <= t1:
		return v0 * t + 0.5 * acc * t * t
	return v0 * t1 + 0.5 * acc * t1 * t1 + vmax * (t - t1)

static func weigh(path: Array, w: float, defs: Array, recv: Dictionary, react: float, react_wind: float = -1.0,
		mark_k: float = 1.0) -> Dictionary:
	var out := {"ok": false, "why": "never in her reach", "catch": -1.0, "near_d": 0.0, "near_r": 0.0, "score": -1e9}
	if path.size() < 2:
		return out
	var t_catch := -1.0
	var near_d := 0.0
	var near_r := 0.0
	var first_def := 1e9
	var contested := false
	var lo := Vector2(INF, INF)
	var hi := Vector2(-INF, -INF)
	for e in path:
		var pq: Vector3 = e[1]
		lo = Vector2(minf(lo.x, pq.x), minf(lo.y, pq.z))
		hi = Vector2(maxf(hi.x, pq.x), maxf(hi.y, pq.z))
	var t_end: float = path[-1][0]
	var near_defs: Array = []
	for d: Dictionary in defs:
		var dp := Vector2(d.pos.x, d.pos.z)
		var gap := (dp - dp.clamp(lo, hi)).length()
		var vel: Vector3 = d.get("vel", Vector3.ZERO)
		if gap <= BLOCK_REACH[1] + PROX + float(d.speed) * t_end + vel.length() * (w + maxf(react, react_wind)) + float(d.get("leap", 0.0)):
			near_defs.append(d)
	var prev_t := 0.0
	for e in path:
		var t: float = e[0]
		var q: Vector3 = e[1]
		var dt := t - prev_t
		prev_t = t
		var tau := w + t
		var run := minf(_recv_run(recv, maxf(tau - float(recv.get("lag", 0.0)), 0.0)), float(recv.stop))
		var rc: Vector3 = recv.pos + recv.dir * run
		var rr := catch_reach(q.y, recv.top, recv.reach)
		var r_in := rr > 0.0 and Vector2(q.x - rc.x, q.z - rc.z).length() <= rr + RECV_ADJUST * maxf(tau - float(recv.get("lag", 0.0)), 0.0)
		if r_in:
			if t_catch < 0.0:
				t_catch = t
			near_r += dt
		if t_catch >= 0.0 and t > t_catch + 0.6:
			break
		if t_catch >= 0.0 and first_def < t_catch - CONTEST:
			break
		if t_catch >= 0.0 and (t > t_catch + AT_CATCH or contested):
			continue
		if t_catch < 0.0 and first_def < 1e8:
			continue
		for d: Dictionary in near_defs:
			var br := block_reach(q.y - float(d.get("leap", 0.0)), float(d.tall))
			if float(br[0]) <= 0.0:
				continue
			var c: Vector3
			var r: float
			if d.mark:
				br[0] = float(br[0]) * float(POSE_REACH.get(String(d.get("pose", "")), POSE_REACH[""])[int(br[2])]) * mark_k
				if float(br[0]) <= 0.0:
					continue
				c = d.pos
				r = float(br[0]) + float(d.speed) * maxf(0.0, t - react) if t >= float(br[1]) else float(d.speed) * maxf(0.0, t - react)
			else:
				var re := react_wind - w if react_wind >= 0.0 and d.get("of") != null and d.get("of") == recv.get("who") else react
				c = d.pos + d.vel * (w + minf(t, re))
				r = float(br[0]) * LUNGE + float(d.speed) * maxf(0.0, t - re - float(br[1]))
			var flat := Vector2(q.x - c.x, q.z - c.z).length()
			var way := flat
			if not d.mark and q.y < SHIELD_TOP:
				way = round_body(c, q, rc)
			var m := way - r
			if t_catch >= 0.0:
				if m <= 0.0 and way <= flat + 1e-3:
					contested = true
					var tr := maxf(tau - float(recv.get("lag", 0.0)), 0.0)
					var vr := Vector3(recv.dir) * (_recv_speed(recv, tr) if run < float(recv.stop) else 0.0)
					near_d += AT_CATCH_W * (TRAIL_K if not d.mark and trailing(c, rc, vr, q) else 1.0)
				continue
			if m <= 0.0:
				first_def = minf(first_def, t)
			elif m < PROX:
				near_d += dt * (1.0 - m / PROX)
	if t_catch < 0.0:
		return out
	out.catch = t_catch
	out.contested = contested
	out.near_d = near_d
	out.near_r = near_r
	if first_def < t_catch - CONTEST:
		out.why = "a defender gets to it first"
		return out
	out.ok = true
	out.why = ""
	out.score = minf(near_r, NEAR_R_CAP) - NEAR_D_W * near_d
	return out

const TIE := 0.1

const OVERHEAD := ["hammer", "hammer_lt", "hammer_lb", "hammer_rb", "udbh", "floater", "k_blade", "k_scoober", "k_push"]

const OVERHEAD_EDGE := 1.0
static var overhead_edge_on := true

const HELD_BACK := ["hammer", "hammer_lt", "hammer_rb", "udbh", "k_scoober", "k_push"]

const MATCH_MIX := {"backhand": 0.39, "forehand": 0.57, "blade": 0.01, "floater": 0.02, "push": 0.0, "lefty": 0.01,
		"hammer": 0.0, "scoober": 0.0, "udbh": 0.0}
const MIX_W := 0.4
const SHOW_TIE := 2.0
const MATCH_TIE := 0.5

static func mix_group(row_id: String) -> String:
	if row_id in ["hammer_lb", "k_blade"]:
		return "blade"
	if row_id.begins_with("hammer"):
		return "hammer"
	if row_id == "k_scoober":
		return "scoober"
	if row_id == "udbh":
		return "udbh"
	if row_id == "floater":
		return "floater"
	if row_id == "k_push":
		return "push"
	if row_id == "k_lefty":
		return "lefty"
	if row_id.begins_with("fh") or row_id in ["k_high_fh", "k_io_fh"]:
		return "forehand"
	return "backhand"


static func pick(weighed: Array, history: Array, over_alone := true, style := "", rows := {}) -> Array:
	if style == "show":
		return _pick_show(weighed, history, rows)
	if style == "match" and not rows.is_empty():
		weighed = _mix_cost(weighed, rows)
	var best := -1e9
	var best_flat := -1e9
	for x: Array in weighed:
		if x[1].ok:
			best = maxf(best, float(x[1].score))
			if not String(x[0][0]) in HELD_BACK:
				best_flat = maxf(best_flat, float(x[1].score))
	if best <= -1e8:
		return []
	if overhead_edge_on and best_flat <= -1e8 and not over_alone:
		return []
	if overhead_edge_on and best_flat > -1e8 and best < best_flat + OVERHEAD_EDGE:
		var flat_only: Array = []
		for x: Array in weighed:
			if not String(x[0][0]) in HELD_BACK:
				flat_only.append(x)
		weighed = flat_only
		best = best_flat
	var under := {}
	var n := 0
	if style == "match":
		for k in rows:
			n += int(rows[k])
		if n >= 5:
			for g in MATCH_MIX:
				under[g] = float(MATCH_MIX[g])
			for k in rows:
				var g := mix_group(String(k))
				under[g] = float(under.get(g, 0.0)) - float(rows[k]) / float(n)
	var tie := MATCH_TIE if not under.is_empty() else TIE
	var choice: Array = []
	var choice_rank := -1.0
	for x: Array in weighed:
		if not x[1].ok or float(x[1].score) < best - tie:
			continue
		var k := family_key(x[0])
		var at := history.rfind(k)
		var age := history.size() + 1 if at < 0 else history.size() - at
		var rank := float(age + (0 if String(x[0][0]) in OVERHEAD else 1000))
		if not under.is_empty():
			if float(MATCH_MIX.get(mix_group(String(x[0][0])), 0.0)) <= 0.0:
				continue
			rank += 1.0e6 * float(under.get(mix_group(String(x[0][0])), 0.0))
		if rank > choice_rank or (rank == choice_rank and float(x[1].score) > float(choice[1].score)):
			choice = x
			choice_rank = rank
	if choice.is_empty() and not under.is_empty():
		return pick(weighed, history, over_alone, "", {})
	return choice

static func _pick_show(weighed: Array, history: Array, rows: Dictionary) -> Array:
	var best := -1e9
	for x: Array in weighed:
		if x[1].ok:
			best = maxf(best, float(x[1].score))
	if best <= -1e8:
		return []
	var least := 1 << 30
	for x: Array in weighed:
		if x[1].ok and float(x[1].score) >= best - SHOW_TIE:
			least = mini(least, int(rows.get(String(x[0][0]), 0)))
	var pool: Array = []
	for x: Array in weighed:
		if x[1].ok and float(x[1].score) >= best - SHOW_TIE and int(rows.get(String(x[0][0]), 0)) == least:
			pool.append(x)
	var keep := overhead_edge_on
	overhead_edge_on = false
	var r := pick(pool, history)
	overhead_edge_on = keep
	return r

static func _mix_cost(weighed: Array, rows: Dictionary) -> Array:
	var by := {}
	var n := 0
	for k in rows:
		var g := mix_group(String(k))
		by[g] = int(by.get(g, 0)) + int(rows[k])
		n += int(rows[k])
	if n < 5:
		return weighed
	var out: Array = []
	for x: Array in weighed:
		if not x[1].ok:
			out.append(x)
			continue
		var g := mix_group(String(x[0][0]))
		var over := float(by.get(g, 0)) / float(n) - float(MATCH_MIX.get(g, 0.0))
		if over > 0.0:
			var res: Dictionary = (x[1] as Dictionary).duplicate()
			res.score = float(res.score) - MIX_W * over * 10.0
			out.append([x[0], res] + x.slice(2))
		else:
			out.append(x)
	return out
