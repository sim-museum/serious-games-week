# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

class_name ThrowSolver
extends RefCounted

const MAX_SPEED := 27.0
const PULL_MAX_SPEED := 29.0
const MAX_REACH := 45.0
const MIN_SPEED := 5.0
const CATCH_HEIGHT := 1.3
static var body_k := 1.0
static var speed_k := 1.0
static var hand := 1.0
static var whole_step := false


static func for_thrower(p: PlayerState, whole := false) -> void:
	whole_step = whole
	body_k = p.height / PlayerState.HEIGHT if p != null else 1.0
	speed_k = p.throw_k if p != null else 1.0
	hand = p.hand() if p != null else 1.0

static var aim_height := CATCH_HEIGHT
static var rounds := 4
static var iters := 14
const SOLVE_DT := 1.0 / 60.0

const KINDS := {
	"backhand": [4.0, 3.0, -12.0, 1.0, -0.4],
	"forehand": [4.0, 3.0, 12.0, 0.9, 0.61],
	"hammer": [25.0, 4.0, 10.0, 2.0, 0.3],
	"pull": [13.0, 2.0, -8.0, 1.0, -0.4],
	"pull_forehand": [13.0, 2.0, 8.0, 0.9, 0.61],
	"high_backhand": [2.0, 3.0, -12.0, 1.5, -0.3],
	"high_forehand": [2.0, 3.0, 12.0, 1.5, 0.4],
	"cloud": [15.0, 5.0, -4.0, 1.5, -0.3],
	"blade": [18.0, 4.0, -60.0, 1.2, -0.3],
	"scoober": [30.0, 4.0, -10.0, 1.9, 0.0],
	"upside_down_backhand": [2.0, 6.0, -75.0, 1.1, 0.61],
	"push": [8.0, 6.0, 0.0, 1.1, 0.4],
	"lefty_forehand": [4.0, 3.0, -12.0, 0.9, -0.7],
	"low_backhand": [4.0, 3.0, -12.0, 0.55, -0.8],
	"low_forehand": [4.0, 3.0, 12.0, 0.55, 0.9],
}
const RELEASE_FORWARD := {"backhand": 1.0, "pull": 1.0, "forehand": 0.475, "pull_forehand": 0.475, "low_forehand": 0.7}
const RELEASE_STEP := [7.5, 17.0]


static func release_forward(kind: String, dist: float) -> float:
	if dist <= 0.0 or whole_step:
		dist = RELEASE_STEP[1]
	return float(RELEASE_FORWARD.get(kind, 0.0)) * smoothstep(RELEASE_STEP[0], RELEASE_STEP[1], dist) * body_k
const RANGE := {"cloud": 20.0, "blade": 15.0, "scoober": 15.0, "push": 12.0, "lefty_forehand": 25.0,
		"upside_down_backhand": 25.0}
const FLAT_LIKE := {"high_backhand": "backhand", "high_forehand": "forehand", "lefty_forehand": "backhand",
		"low_backhand": "backhand", "low_forehand": "forehand"}
const PROFILE := [[8.0, 17.0, 0.0, 3.0, 0.0], [12.0, 19.0, 0.0, 3.0, 0.0], [16.0, 20.0, 0.0, -2.0, -8.0],
		[20.0, 21.0, 0.0, -6.0, 0.0], [22.5, 22.0, 0.0, -6.0, 0.0], [25.0, 20.0, 9.0, -16.0, -48.0], [27.5, 20.0, 9.0, -16.0, -48.0],
		[30.0, 16.0, 5.0, -8.0, -8.0], [32.5, 17.0, 13.0, -16.0, -16.0], [35.0, 18.0, 11.0, -16.0, -16.0],
		[37.5, 19.0, 11.0, -16.0, -24.0], [40.0, 20.0, 9.0, -16.0, -32.0]]
const PROFILE_IO := [[8.0, 17.0, 0.0, 3.0, 4.0], [12.0, 18.0, 0.0, -2.0, 4.0], [16.0, 20.0, 0.0, 0.0, 4.0],
		[20.0, 21.0, 0.0, -4.0, 4.0], [25.0, 23.0, 0.0, -6.0, 4.0]]
const PROFILE_PULL := [[32.5, 17.0, 16.0, -13.0, -16.0], [33.5, 17.0, 12.0, -10.0, -16.0], [39.0, 19.0, 12.0, -16.0, -24.0]]
const PROFILE_TOUCH := [[8.0, 11.0, 0.0, 9.0, 0.0], [10.0, 13.0, 0.0, 6.0, -8.0], [12.0, 14.0, 0.0, 2.0, -4.0],
		[14.0, 15.0, 0.0, 0.0, 0.0], [16.0, 16.0, 4.0, -8.0, -4.0], [18.0, 17.0, 4.0, -8.0, -16.0],
		[20.0, 17.0, 2.0, -8.0, -12.0], [22.5, 18.0, 0.0, -6.0, 0.0], [25.0, 17.0, 2.0, -8.0, -4.0]]
const ADVANCE_TOUCH := 0.7
const PROFILE_CLOUD := [[8.0, 9.8, 62.0, -39.0, 4.0], [10.0, 11.1, 62.0, -42.0, 4.0], [12.0, 12.3, 62.0, -45.0, 4.0],
		[14.0, 13.4, 62.0, -48.0, 4.0], [17.0, 15.2, 62.0, -54.0, -12.0], [20.0, 18.0, 65.0, -60.0, -4.0]]
const PROFILE_CLOUD_HIGH := [[10.0, 12.4, 68.0, -45.0, 4.0], [12.0, 13.5, 68.0, -51.0, -12.0], [14.0, 14.7, 68.0, -54.0, -12.0],
		[17.0, 16.3, 68.0, -57.0, -4.0], [20.0, 17.7, 65.0, -60.0, -12.0], [23.0, 18.4, 59.0, -54.0, -12.0]]
static var cloud_high := false

static func cloud_range(high := false) -> float:
	return float((PROFILE_CLOUD_HIGH if high else PROFILE_CLOUD)[-1][0])

const PROFILE_SHORT := [[3.0, 12.0, 2.0, 3.0, 0.0], [4.0, 12.0, 2.0, 0.0, 0.0], [5.0, 12.0, 0.0, 3.0, 0.0],
		[6.0, 13.0, 2.0, 3.0, 0.0], [7.0, 13.0, -2.0, 3.0, 0.0]]
const SHORT_AIM := 1.05
const TOUCH_KINDS := ["backhand", "forehand"]
const TOUCH_RANGE := 25.0
const SPEED_BAND := 0.15
const OI_BANK := 30.0
const IO_BANK := 15.0
const MORE_BANK := 20.0
const MORE_NOSE := 6.0
const MORE_SPEED := [0.12, 0.35]
const WIND_TILT := 1.5
const WIND_TILT_MAX := 12.0
const WIND_HYZER := 1.0
const WIND_HYZER_MAX := 8.0
const MORE_BANK_OI := 20.0
const MORE_BANK_IO := 30.0
const BEND_LOFT := [10.0, 3.0]
const BEND_BAND := [0.35, 1.3]
const HOOK_LOFT := [26.0, -1.0]
const HOOK_BANK := 5.0
const HAMMER_ROLL := 90.0
const HAMMER_TILT := 20.0
const BOUNCE_HEIGHT := 0.6
const OVERHAND_HEIGHT := 0.7
const OVERHAND_SIDE := 0.22
const OVERHAND_REACH := 0.6
const OVERHAND_STEP := 0.3
const OVERHAND_BAND := [0.45, 2.2]
const OVERHAND_PUSH := 24.0
const OVERHAND_BOUNCE := [-OVERHAND_PUSH, OVERHAND_PUSH + BOUNCE[0] + BOUNCE[1]]
const BOUNCE := [-6.0, 12.0]
const FLOAT_ELEV := [12.0, 4.0]
const FLOAT_HEIGHT := 1.4
const HIGH_HEIGHT := 1.8
const HIGH := [4.0, -5.0]
const SHAPED_BAND := [0.45, 1.3]
const ADVANCE := 0.5
const SPIN := {"backhand": -1.0, "forehand": 1.0, "hammer": 1.0, "pull": -1.0, "pull_forehand": 1.0, "high_backhand": -1.0,
		"high_forehand": 1.0, "cloud": -1.0, "blade": -1.0, "scoober": -1.0, "push": 0.4, "lefty_forehand": -1.0,
		"upside_down_backhand": -1.0,
		"low_backhand": -1.0, "low_forehand": 1.0}
const PULLS := ["pull", "pull_forehand"]
const HUCK_EXTRA := [3.0, 0.5]
const HUCK_OVER := 22.0
const FORCE_ROLL := [24.0, 40.0, 10.0]
const FLAT_LONG_ROW := [22.0, 0.0, -6.0, 0.0]
static var force_roll := 0.0
static var aim_fix := true

static func force_roll_for(dist: float) -> float:
	return float(FORCE_ROLL[2]) * clampf((dist - float(FORCE_ROLL[0])) / (float(FORCE_ROLL[1]) - float(FORCE_ROLL[0])), 0.0, 1.0)

static func solve_flat_long(thrower_pos: Vector3, target: Vector3, kind: String) -> Release:
	var dist := Vector2(target.x - thrower_pos.x, target.z - thrower_pos.z).length()
	force_roll = force_roll_for(dist)
	aim_fix = false
	var r := _solve(thrower_pos, target, kind, true, false, FLAT_LONG_ROW)
	aim_fix = true
	force_roll = 0.0
	r.reachable = true
	return r


class Release:
	extends RefCounted
	var kind: String
	var state: DiscFlight.State
	var speed: float
	var arrival: Vector3
	var flight_time: float
	var path: Array
	var reachable: bool
	var inside_out: bool
	var touch: bool
	var outside_in: bool
	var bounce: float
	var floaty: float
	var high: float
	var huck: bool
	var power: bool

static func profile(kind: String, inside_out: bool, dist: float) -> Variant:
	if kind == "cloud":
		return _interp(PROFILE_CLOUD_HIGH if cloud_high and dist >= PROFILE_CLOUD_HIGH[0][0] else PROFILE_CLOUD, dist)
	var table: Array = PROFILE_PULL if kind in PULLS else (PROFILE_IO if inside_out else (PROFILE_TOUCH if touch else PROFILE))
	if not (kind in ["backhand", "forehand"] or kind in PULLS or FLAT_LIKE.has(kind)):
		return null
	if not kind in PULLS and dist < table[0][0]:
		var last: Array = PROFILE_SHORT[-1]
		if dist <= last[0]:
			table = PROFILE_SHORT
		else:
			var f: float = (dist - last[0]) / (table[0][0] - last[0])
			var b: Array = table[0]
			return [lerpf(last[1], b[1], f), lerpf(last[2], b[2], f), lerpf(last[3], b[3], f), lerpf(last[4], b[4], f)]
	if dist <= table[0][0]:
		return table[0].slice(1)
	for i in range(1, table.size()):
		if dist <= table[i][0]:
			var a: Array = table[i - 1]
			var b: Array = table[i]
			var f: float = (dist - a[0]) / (b[0] - a[0])
			return [lerpf(a[1], b[1], f), lerpf(a[2], b[2], f), lerpf(a[3], b[3], f), lerpf(a[4], b[4], f)]
	return table[-1].slice(1)

static func _interp(table: Array, dist: float) -> Array:
	if dist <= table[0][0]:
		return table[0].slice(1)
	for i in range(1, table.size()):
		if dist <= table[i][0]:
			var a: Array = table[i - 1]
			var b: Array = table[i]
			var f: float = (dist - a[0]) / (b[0] - a[0])
			return [lerpf(a[1], b[1], f), lerpf(a[2], b[2], f), lerpf(a[3], b[3], f), lerpf(a[4], b[4], f)]
	return table[-1].slice(1)

static func release_point(thrower_pos: Vector3, heading: Vector3, kind: String, dist := -1.0) -> Vector3:
	var k: Array = KINDS.get(kind, KINDS["backhand"])
	var right := heading.cross(Vector3.UP).normalized()
	return thrower_pos + Vector3(0.0, float(k[3]) * body_k, 0.0) + right * float(k[4]) * hand * body_k \
			+ heading.normalized() * release_forward(kind, dist)

static func overhand_point(thrower_pos: Vector3, heading: Vector3, dist := -1.0) -> Vector3:
	var right := heading.cross(Vector3.UP).normalized()
	var d := RELEASE_STEP[1] if dist <= 0.0 or whole_step else dist
	var ahead := OVERHAND_REACH + OVERHAND_STEP * smoothstep(RELEASE_STEP[0], RELEASE_STEP[1], d)
	return thrower_pos + Vector3(0.0, OVERHAND_HEIGHT * body_k, 0.0) + right * OVERHAND_SIDE * hand * body_k \
			+ heading.normalized() * ahead * body_k


static func release_state(thrower_pos: Vector3, heading: Vector3, kind: String, huck: bool,
		inside_out: bool, speed: float, dist: float = -1.0) -> DiscFlight.State:
	var k: Array = KINDS[kind]
	var el: float = deg_to_rad(k[0] + (HUCK_EXTRA[0] if huck else 0.0))
	var aoa: float = deg_to_rad(k[1] + (HUCK_EXTRA[1] if huck else 0.0))
	var bank: float = deg_to_rad(k[2] * (-1.0 if inside_out and kind != "hammer" else 1.0))
	var pr: Variant = null
	if DiscFlight.rigid and dist > 0.0 and profile(kind, inside_out, 10.0) != null:
		pr = _row if _row != null else profile(kind, inside_out, dist)
	if pr != null:
		el = deg_to_rad(pr[1])
		aoa = deg_to_rad(pr[2])
		bank = deg_to_rad(pr[3] * signf(float(SPIN[kind])) * -1.0)
	var right := heading.cross(Vector3.UP).normalized()
	var height: float = k[3]
	var advance := ADVANCE_TOUCH if touch or kind == "cloud" else ADVANCE
	var overhand := false
	if not shape.is_empty() and (kind in TOUCH_KINDS or FLAT_LIKE.has(kind)):
		var sg := signf(float(SPIN[kind])) * -1.0
		var more: float = shape.get("more", 0.0)
		var hook: float = shape.get("hook", 0.0)
		if shape.get("oi", false):
			bank = deg_to_rad(minf(rad_to_deg(bank) * sg, -(OI_BANK + MORE_BANK_OI * more + HOOK_BANK * hook)) * sg)
			el += deg_to_rad(BEND_LOFT[0] * more + HOOK_LOFT[0] * hook)
			aoa += deg_to_rad(BEND_LOFT[1] * more + HOOK_LOFT[1] * hook)
		elif inside_out and shape.get("io", false):
			bank = deg_to_rad(maxf(rad_to_deg(bank) * sg, IO_BANK + MORE_BANK_IO * more + HOOK_BANK * hook) * sg)
			el += deg_to_rad(BEND_LOFT[0] * more + HOOK_LOFT[0] * hook)
			aoa += deg_to_rad(BEND_LOFT[1] * more + HOOK_LOFT[1] * hook)
		elif more > 0.0:
			aoa -= deg_to_rad(MORE_NOSE * more)
		var a: float = shape.get("bounce", 0.0)
		var f: float = shape.get("floaty", 0.0)
		var h: float = shape.get("high", 0.0)
		var bn: Array = OVERHAND_BOUNCE if kind == "forehand" and a > 0.0 else BOUNCE
		el += deg_to_rad(float(bn[0]) * a + FLOAT_ELEV[0] * f + HIGH[0] * h)
		aoa += deg_to_rad(float(bn[1]) * a + FLOAT_ELEV[1] * f + HIGH[1] * h)
		bank *= (1.0 - 0.5 * a) * (1.0 - 0.7 * f)
		height = lerpf(lerpf(lerpf(height, BOUNCE_HEIGHT, a), FLOAT_HEIGHT, f), HIGH_HEIGHT, h)
		advance = lerpf(advance, ADVANCE_TOUCH, maxf(a, maxf(f, h)))
		overhand = kind == "forehand" and a > 0.0
		if overhand:
			height = OVERHAND_HEIGHT
	if force_roll != 0.0 and (kind in TOUCH_KINDS or FLAT_LIKE.has(kind)):
		bank += deg_to_rad(force_roll) * signf(float(SPIN[kind])) * -1.0
	var pos := thrower_pos + Vector3(0.0, height * body_k, 0.0) + right * float(k[4]) * hand * body_k \
			+ heading * release_forward(kind, dist)
	if overhand:
		pos = overhand_point(thrower_pos, heading, dist)
	if kind in ARC_KINDS:
		el += deg_to_rad(ARC_UP * float(ARC_SHARE[kind]) * arc)
	var vel := (heading * cos(el) + Vector3.UP * sin(el)) * speed
	if wind_tilt.length() > 0.5 and (kind in TOUCH_KINDS or FLAT_LIKE.has(kind)):
		var head := maxf(0.0, -wind_tilt.dot(heading))
		var sgw := signf(float(SPIN[kind])) * -1.0
		bank -= deg_to_rad(minf(WIND_HYZER * head, WIND_HYZER_MAX)) * sgw
	var n := DiscFlight.attitude(heading, el + aoa, bank)
	if kind == "hammer":
		n = DiscFlight.attitude(heading, el + aoa, -deg_to_rad(hammer_roll))
	if hand < 0.0:
		n = (n - 2.0 * n.dot(right) * right).normalized()
	if wind_tilt.length() > 0.5 and (kind in TOUCH_KINDS or FLAT_LIKE.has(kind)):
		var upwind := Vector3(-wind_tilt.x, 0.0, -wind_tilt.z).normalized()
		var axis := Vector3.UP.cross(upwind).normalized()
		n = n.rotated(axis, deg_to_rad(minf(WIND_TILT * wind_tilt.length(), WIND_TILT_MAX))).normalized()
	if kind == "scoober" or kind == UDBH:
		n = -n
	if kind == UDBH:
		advance = lerpf(UDBH_SNAP, UDBH_ROLL, roll_over)
	var st := DiscFlight.State.new(pos, vel, n)
	st.set_spin(float(SPIN[kind]) * hand * advance * 2.0 * speed / DiscFlight.H_D)
	return st

static var wind := Vector3.ZERO
static var wind_tilt := Vector3.ZERO


static func _fly(s: DiscFlight.State, to_ground: bool = false) -> Array:
	return DiscFlight.simulate(s, SOLVE_DT, 0.0 if to_ground else aim_height, 12.0, wind)

static func _fly_pass(s: DiscFlight.State, from: Vector3, heading: Vector3, dist: float) -> Array:
	return DiscFlight.simulate_to(s, SOLVE_DT, from, heading, dist, 12.0, wind)

static func _crossing(path: Array, from: Vector3, heading: Vector3, dist: float) -> Array:
	var o := Vector3(from.x, 0.0, from.z)
	for i in range(1, path.size()):
		var q: Vector3 = path[i][1]
		var along := (Vector3(q.x, 0.0, q.z) - o).dot(heading)
		if along >= dist:
			var q0: Vector3 = path[i - 1][1]
			var a0 := (Vector3(q0.x, 0.0, q0.z) - o).dot(heading)
			var f := clampf((dist - a0) / maxf(along - a0, 1e-6), 0.0, 1.0)
			return [lerpf(path[i - 1][0], path[i][0], f), q0.lerp(q, f)]
	return []

static func _to_crossing(path: Array, from: Vector3, heading: Vector3, dist: float) -> Array:
	var c := _crossing(path, from, heading, dist)
	if c.is_empty():
		return path
	var out: Array = []
	for e in path:
		if e[0] >= c[0]:
			break
		out.append(e)
	out.append(c)
	return out


static func solve(thrower_pos: Vector3, target: Vector3, kind: String, huck: bool = false,
		inside_out: bool = false) -> Release:
	var r := _solve(thrower_pos, target, kind, huck, inside_out, null)
	if r.reachable or not DiscFlight.rigid or profile(kind, inside_out, 10.0) == null:
		return r
	var table: Array = PROFILE_PULL if kind in PULLS else (PROFILE_IO if inside_out else (PROFILE_TOUCH if touch else PROFILE))
	var dist := Vector2(target.x - thrower_pos.x, target.z - thrower_pos.z).length()
	var best := r
	var best_miss := Vector3(r.arrival.x, 0, r.arrival.z).distance_to(Vector3(target.x, 0, target.z))
	for row: Array in table:
		if absf(row[0] - dist) > 12.0:
			continue
		var t := _solve(thrower_pos, target, kind, huck, inside_out, row.slice(1))
		var miss := Vector3(t.arrival.x, 0, t.arrival.z).distance_to(Vector3(target.x, 0, target.z))
		if (t.reachable and not best.reachable) or (t.reachable == best.reachable and miss < best_miss):
			best = t
			best_miss = miss
			if t.reachable:
				break
	return best

static func _dips(path: Array, from: Vector3, heading: Vector3, dist: float) -> bool:
	var top := -1e9
	var low := 1e9
	for e in path:
		var q: Vector3 = e[1]
		if Vector3(q.x - from.x, 0.0, q.z - from.z).dot(heading) >= dist:
			break
		top = maxf(top, q.y)
		if top - q.y >= 0.3:
			low = minf(low, q.y)
		if low < 1e8 and q.y - low >= 0.3:
			return true
	return false

static func _backs(path: Array, from: Vector3, _heading: Vector3 = Vector3.ZERO) -> bool:
	var most := -1e9
	for e in path:
		var q: Vector3 = e[1]
		var a := Vector3(q.x - from.x, 0.0, q.z - from.z).length()
		most = maxf(most, a)
		if most - a >= 0.3:
			return true
	return false


static var _row: Variant = null
static var touch := false
static var hammer_roll := HAMMER_ROLL
static var shape := {}


static func _solve(thrower_pos: Vector3, target: Vector3, kind: String, huck: bool, inside_out: bool,
		fixed: Variant) -> Release:
	_row = fixed
	var flat_target := Vector3(target.x, 0.0, target.z)
	var to_target := flat_target - Vector3(thrower_pos.x, 0.0, thrower_pos.z)
	var dist := to_target.length()
	var yaw := atan2(to_target.z, to_target.x)
	var top := (PULL_MAX_SPEED if kind in PULLS else MAX_SPEED) * speed_k
	var speed := top
	var path: Array = []
	var hooks := kind == "hammer" or kind == UDBH or float(shape.get("hook", 0.0)) > 0.0
	var aim := SHORT_AIM if aim_height == CATCH_HEIGHT and not kind in PULLS and dist <= PROFILE_SHORT[-1][0] else aim_height
	for _round in (maxi(rounds, 8) if hooks else rounds):
		var heading := Vector3(cos(yaw), 0.0, sin(yaw))
		var lo := MIN_SPEED
		var hi := top
		var pr: Variant = (fixed if fixed != null else profile(kind, inside_out, dist)) if DiscFlight.rigid else null
		if pr != null:
			var band: Array = SHAPED_BAND if _shaped() or kind == "cloud" else [1.0 - SPEED_BAND, 1.0 + SPEED_BAND]
			if _bent() and (shape.get("more", 0.0) > 0.0 or shape.get("hook", 0.0) > 0.0):
				band = BEND_BAND
			if kind == "forehand" and float(shape.get("bounce", 0.0)) > 0.0:
				band = OVERHAND_BAND
			var zip: float = shape.get("more", 0.0)
			if zip > 0.0 and not _bent() and shape.get("bounce", 0.0) <= 0.0 and shape.get("floaty", 0.0) <= 0.0 \
					and shape.get("high", 0.0) <= 0.0:
				band = [1.0 + MORE_SPEED[0] * zip, 1.0 + MORE_SPEED[1] * zip]
			lo = maxf(MIN_SPEED, pr[0] * band[0])
			hi = minf(top, pr[0] * band[1] * speed_k)
		var passing := (pr != null or kind == UDBH) and not kind in PULLS and float(shape.get("hook", 0.0)) <= 0.0
		for _i in iters:
			var mid := 0.5 * (lo + hi)
			var st := release_state(thrower_pos, heading, kind, huck, inside_out, mid, dist)
			var p := _fly_pass(st, thrower_pos, _across(kind, heading, to_target), dist) if passing else _fly(st)
			if passing:
				var c := _crossing(p, thrower_pos, _across(kind, heading, to_target), dist)
				if c.is_empty() or c[1].y < aim or (_dips(p, thrower_pos, _across(kind, heading, to_target), dist) and not _bouncing() and kind != UDBH):
					lo = mid
				else:
					hi = mid
				continue
			var end: Vector3 = p[-1][1]
			var flat_end := Vector3(end.x, 0.0, end.z) - Vector3(thrower_pos.x, 0.0, thrower_pos.z)
			var along := flat_end.length() if hooks else flat_end.dot(heading)
			if along < dist and not _backs(p, thrower_pos, heading):
				lo = mid
			else:
				hi = mid
		speed = 0.5 * (lo + hi)
		var st2 := release_state(thrower_pos, heading, kind, huck, inside_out, speed, dist)
		path = _fly_pass(st2, thrower_pos, _across(kind, heading, to_target), dist) if passing else _fly(st2)
		if passing:
			path = _to_crossing(path, thrower_pos, _across(kind, heading, to_target), dist)
		var arrival: Vector3 = path[-1][1]
		var got := Vector3(arrival.x, 0.0, arrival.z) - Vector3(thrower_pos.x, 0.0, thrower_pos.z)
		if aim_fix:
			yaw += wrapf(atan2(to_target.z, to_target.x) - atan2(got.z, got.x), -PI, PI)
	var heading := Vector3(cos(yaw), 0.0, sin(yaw))
	var r := Release.new()
	r.kind = kind
	r.huck = huck
	r.touch = touch
	r.inside_out = inside_out
	r.outside_in = shape.get("oi", false)
	r.bounce = shape.get("bounce", 0.0)
	r.floaty = shape.get("floaty", 0.0)
	r.high = shape.get("high", 0.0)
	r.speed = speed
	r.state = release_state(thrower_pos, heading, kind, huck, inside_out, speed, dist)
	var pr_end: Variant = (fixed if fixed != null else profile(kind, inside_out, dist)) if DiscFlight.rigid else null
	var passing_end := (pr_end != null or kind == UDBH) and not kind in PULLS and float(shape.get("hook", 0.0)) <= 0.0
	r.path = _fly_pass(r.state, thrower_pos, _across(kind, heading, to_target), dist) if passing_end else _fly(r.state)
	if passing_end:
		r.path = _to_crossing(r.path, thrower_pos, _across(kind, heading, to_target), dist)
	r.arrival = r.path[-1][1]
	r.flight_time = r.path[-1][0]
	r.reachable = dist <= float(RANGE.get(kind, 1e9)) \
			and Vector3(r.arrival.x, 0.0, r.arrival.z).distance_to(flat_target) < 1.5 \
			and (not passing_end or (r.arrival.y > 0.3 and r.arrival.y < 2.6)) \
			and not (passing_end and not _bouncing() and kind != UDBH and _dips(r.path, thrower_pos, heading, dist - 0.5))
	_row = null
	return r

static func solve_auto(thrower_pos: Vector3, target: Vector3, kind: String, inside_out: bool = false) -> Release:
	if is_power(thrower_pos, target, kind, inside_out):
		return solve_power(thrower_pos, target, kind)
	var r := solve(thrower_pos, target, kind, false, inside_out)
	if kind == UDBH:
		return r
	if not r.reachable or r.speed > HUCK_OVER:
		var h := solve(thrower_pos, target, kind, true, inside_out)
		if h.reachable or not r.reachable:
			return h
	return r

static func solve_touch(thrower_pos: Vector3, target: Vector3, kind: String) -> Release:
	if not (kind in TOUCH_KINDS) or not DiscFlight.rigid \
			or Vector2(target.x - thrower_pos.x, target.z - thrower_pos.z).length() > TOUCH_RANGE:
		var no := solve(thrower_pos, target, kind)
		no.reachable = false
		return no
	touch = true
	var r := solve(thrower_pos, target, kind)
	touch = false
	return r

static func _shaped() -> bool:
	return aim_height < CATCH_HEIGHT or shape.get("more", 0.0) > 0.0 or shape.get("oi", false) or shape.get("io", false) or shape.get("bounce", 0.0) > 0.0 or shape.get("floaty", 0.0) > 0.0 or shape.get("high", 0.0) > 0.0

static func _bent() -> bool:
	return shape.get("oi", false) or shape.get("io", false)

static func _across(kind: String, heading: Vector3, to_target: Vector3) -> Vector3:
	var bent_far := _bent() and float(shape.get("more", 0.0)) > 0.0
	return to_target.normalized() if (kind == UDBH or bent_far) and to_target.length() > 0.1 else heading


static func _bouncing() -> bool:
	return shape.get("bounce", 0.0) > 0.05 or shape.get("high", 0.0) > 0.05

const SHAPE_SCALES := [1.0, 0.5, 0.0]
static var _shape_memo := {}

static func _thrower_key() -> String:
	return "%.3f %.3f %.0f %.2f %s %s %.2f %s %s %.1f" % [body_k, speed_k, hand, force_roll, wind.snapped(Vector3.ONE * 0.1),
			wind_tilt.snapped(Vector3.ONE * 0.1), aim_height, DiscFlight.rigid, touch, hammer_roll]


static func solve_shaped(thrower_pos: Vector3, target: Vector3, kind: String, inside_out: bool, oi: bool,
		bounce: float, floaty: float, high: float, more: float = 0.0, hook: float = 0.0) -> Release:
	if not oi and not inside_out:
		hook = 0.0
	if kind == "hammer":
		return solve_hammer(thrower_pos, target, inside_out, oi, more)
	if not (kind in TOUCH_KINDS or FLAT_LIKE.has(kind)) or (not oi and not inside_out and bounce <= 0.0 and floaty <= 0.0 \
			and high <= 0.0 and more <= 0.0 and hook <= 0.0):
		return solve_auto(thrower_pos, target, kind, inside_out)
	var key := "%s %d %s %s %.2f %.2f %.2f %.2f %.2f %s" % [kind, roundi(Vector2(target.x - thrower_pos.x, target.z - thrower_pos.z).length()),
			oi, inside_out, bounce, floaty, high, more, hook, _thrower_key()]
	_flip_lock.lock()
	var start: int = _shape_memo.get(key, 0)
	_flip_lock.unlock()
	for i in range(start, SHAPE_SCALES.size()):
		var k: float = SHAPE_SCALES[i]
		shape = {"oi": oi and not inside_out, "io": inside_out, "bounce": bounce * k, "floaty": floaty * k,
				"high": high * k, "more": more * k, "hook": hook * k}
		var q := _solve(thrower_pos, target, kind, false, inside_out, null)
		if q.reachable:
			_flip_lock.lock()
			_shape_memo[key] = i
			_flip_lock.unlock()
			shape = {}
			return q
	shape = {"oi": oi and not inside_out, "io": inside_out, "bounce": bounce, "floaty": floaty, "high": high, "more": more,
			"hook": hook}
	var r := solve(thrower_pos, target, kind, false, inside_out)
	for scale in [0.5, 0.0]:
		if r.reachable or not _shaped():
			break
		shape = {"oi": shape.oi, "io": shape.io, "bounce": bounce * scale, "floaty": floaty * scale, "high": high * scale,
				"more": more * scale, "hook": hook * scale}
		r = solve(thrower_pos, target, kind, false, inside_out)
	if not r.reachable:
		r = solve(thrower_pos, target, kind, true, inside_out)
	shape = {}
	return r


static var _flip_lock := Mutex.new()

const POWER_EL := -4.0
const POWER_NOSE := [[35.0, 1.0], [45.0, 1.0], [52.5, 0.0], [60.0, -0.5]]
const POWER_RT_HYZER := 45.0
const POWER_FROM := Field.GOAL_LINE
const HALF_FIELD := Field.GOAL_LINE
const POWER_MIN_SPEED := 8.0

static func power_nose(dist: float) -> float:
	if dist <= POWER_NOSE[0][0]:
		return POWER_NOSE[0][1]
	for i in range(1, POWER_NOSE.size()):
		if dist <= POWER_NOSE[i][0]:
			var a: Array = POWER_NOSE[i - 1]
			var b: Array = POWER_NOSE[i]
			return lerpf(a[1], b[1], (dist - a[0]) / (b[0] - a[0]))
	return POWER_NOSE[-1][1]

static func power_twist(speed: float) -> float:
	return DiscFlight.POWER_TWIST * speed / DiscFlight.POWER_TWIST_V

static func power_hyzer(speed: float, more: float) -> float:
	var tw := power_twist(speed)
	return lerpf(tw, maxf(tw, POWER_RT_HYZER), clampf(more, 0.0, 1.0))

static func power_state(thrower_pos: Vector3, heading: Vector3, kind: String, speed: float, dist: float,
		hyzer: float, el: float = POWER_EL, nose: float = INF) -> DiscFlight.State:
	var e := deg_to_rad(el)
	var pos := release_point(thrower_pos, heading, kind, dist)
	var s := DiscFlight.State.new(pos, (heading * cos(e) + Vector3.UP * sin(e)) * speed, Vector3.UP)
	s.power = true
	var sg := -signf(float(SPIN[kind])) * hand
	s.p_roll0 = -deg_to_rad(hyzer) * sg
	s.p_twist = deg_to_rad(power_twist(speed)) * sg
	s.p_alpha = deg_to_rad(power_nose(dist) if nose == INF else nose)
	s.normal = DiscFlight.power_normal(s, s.vel - wind, 0.0, s.p_alpha)
	s.set_spin(float(SPIN[kind]) * hand * ADVANCE * 2.0 * speed / DiscFlight.H_D)
	return s

static func _power_fly(s0: DiscFlight.State, from: Vector3, dist: float) -> Array:
	var s := s0.copy()
	var o := Vector2(from.x, from.z)
	var path: Array = [[0.0, s.pos]]
	while s.time < 10.0:
		var prev := s.pos
		DiscFlight.step(s, SOLVE_DT, wind)
		var a0 := Vector2(prev.x, prev.z).distance_to(o)
		var a1 := Vector2(s.pos.x, s.pos.z).distance_to(o)
		if a1 >= dist:
			var f := clampf((dist - a0) / maxf(a1 - a0, 1e-6), 0.0, 1.0)
			path.append([s.time - SOLVE_DT * (1.0 - f), prev.lerp(s.pos, f)])
			break
		path.append([s.time, s.pos])
		if s.pos.y <= 0.0:
			break
	return path

static func _power_out(path: Array, from: Vector3, dist: float) -> bool:
	var q: Vector3 = path[-1][1]
	return Vector2(q.x - from.x, q.z - from.z).length() >= dist - 0.01


static func solve_power(thrower_pos: Vector3, target: Vector3, kind: String, more := 0.0, dialed := true,
		anhyzer := 0.0, bend := false) -> Release:
	var hz := func(v: float) -> float: return power_hyzer(v, 0.0) - anhyzer if bend else power_hyzer(v, more)
	var flat_target := Vector3(target.x, 0.0, target.z)
	var to_target := flat_target - Vector3(thrower_pos.x, 0.0, thrower_pos.z)
	var dist := to_target.length()
	var yaw := atan2(to_target.z, to_target.x)
	var top := MAX_SPEED * speed_k
	var speed := top
	var aim := aim_height
	for _round in 3:
		var heading := Vector3(cos(yaw), 0.0, sin(yaw))
		var lo := POWER_MIN_SPEED
		var hi := top
		for _i in iters:
			var mid := 0.5 * (lo + hi)
			var p := _power_fly(power_state(thrower_pos, heading, kind, mid, dist, hz.call(mid)), thrower_pos, dist)
			if not _power_out(p, thrower_pos, dist) or p[-1][1].y < aim:
				lo = mid
			else:
				hi = mid
		speed = 0.5 * (lo + hi)
		var path := _power_fly(power_state(thrower_pos, heading, kind, speed, dist, hz.call(speed)), thrower_pos, dist)
		var got: Vector3 = path[-1][1] - Vector3(thrower_pos.x, 0.0, thrower_pos.z)
		yaw += wrapf(atan2(to_target.z, to_target.x) - atan2(got.z, got.x), -PI, PI)
	var hyzer: float = hz.call(speed)
	if not dialed and not bend:
		yaw = atan2(to_target.z, to_target.x)
		hyzer = -anhyzer
	var heading := Vector3(cos(yaw), 0.0, sin(yaw))
	var r := Release.new()
	r.kind = kind
	r.huck = true
	r.power = true
	r.outside_in = dialed and not bend
	r.inside_out = anhyzer > 0.0
	r.speed = speed
	r.state = power_state(thrower_pos, heading, kind, speed, dist, hyzer)
	r.path = _power_fly(r.state, thrower_pos, dist)
	r.arrival = r.path[-1][1]
	r.flight_time = r.path[-1][0]
	r.reachable = (dialed or bend) and Vector3(r.arrival.x, 0.0, r.arrival.z).distance_to(flat_target) < 1.5 \
			and r.arrival.y > 0.3 and r.arrival.y < 2.6
	return r

const PULL_EL := 24.0
const PULL_NOSE := 0.5
const PULL_OI_ANHYZER := 15.0
const PULL_OI_MORE := 15.0
const PULL_OI_EL := 12.0
const PULL_OI_NOSE := -1.0
const PULL_ROLL_ANHYZER := 60.0
const PULL_ROLL_EL := 14.0
const PULL_ROLL_NOSE := -3.0
const ROLL_GROUND := 0.15


static func solve_pull(thrower_pos: Vector3, target: Vector3, kind: String, outside_in := false, more := 0.0,
		roll := false, lift := 0.0) -> Release:
	var flat_target := Vector3(target.x, 0.0, target.z)
	var to_target := flat_target - Vector3(thrower_pos.x, 0.0, thrower_pos.z)
	var dist := to_target.length()
	var yaw := atan2(to_target.z, to_target.x)
	var top := PULL_MAX_SPEED * speed_k
	var el := PULL_ROLL_EL if roll else (PULL_OI_EL if outside_in else PULL_EL) + lift
	var nose := PULL_ROLL_NOSE if roll else (PULL_OI_NOSE if outside_in else PULL_NOSE)
	var hz := func(v: float) -> float:
		if roll:
			return -PULL_ROLL_ANHYZER
		return -(PULL_OI_ANHYZER + PULL_OI_MORE * more) if outside_in else power_hyzer(v, more)
	var speed := top
	for _round in 3:
		var heading := Vector3(cos(yaw), 0.0, sin(yaw))
		var lo := POWER_MIN_SPEED
		var hi := top
		for _i in iters:
			var mid := 0.5 * (lo + hi)
			var p := _power_fly(power_state(thrower_pos, heading, kind, mid, dist, hz.call(mid), el, nose), thrower_pos, dist)
			if not _power_out(p, thrower_pos, dist) or p[-1][1].y < (ROLL_GROUND if roll else aim_height):
				lo = mid
			else:
				hi = mid
		speed = 0.5 * (lo + hi)
		var path := _power_fly(power_state(thrower_pos, heading, kind, speed, dist, hz.call(speed), el, nose), thrower_pos, dist)
		var got: Vector3 = path[-1][1] - Vector3(thrower_pos.x, 0.0, thrower_pos.z)
		yaw += wrapf(atan2(to_target.z, to_target.x) - atan2(got.z, got.x), -PI, PI)
	var r := Release.new()
	r.kind = kind
	r.huck = true
	r.power = true
	r.outside_in = not outside_in
	r.inside_out = outside_in
	r.speed = speed
	r.state = power_state(thrower_pos, Vector3(cos(yaw), 0.0, sin(yaw)), kind, speed, dist, hz.call(speed), el, nose)
	r.path = _power_fly(r.state, thrower_pos, dist)
	r.arrival = r.path[-1][1]
	r.flight_time = r.path[-1][0]
	r.reachable = Vector3(r.arrival.x, 0.0, r.arrival.z).distance_to(flat_target) < 2.0
	return r

static func is_power(thrower_pos: Vector3, target: Vector3, kind: String, inside_out := false) -> bool:
	return kind in TOUCH_KINDS and not inside_out and DiscFlight.rigid \
			and Vector2(target.x - thrower_pos.x, target.z - thrower_pos.z).length() >= POWER_FROM

const POWER_REACH := 62.0

static func power_reach() -> float:
	return POWER_REACH * speed_k

static func tilt_late(s0: DiscFlight.State, kind: String) -> float:
	var s := s0.copy()
	var heading := Vector3(s.vel.x, 0.0, s.vel.z).normalized()
	var hyzer_side := heading.cross(Vector3.UP).normalized() * (signf(float(SPIN[kind])) if kind in SPIN else 1.0) * hand
	var tilts: Array = []
	var t := 0.0
	while s.pos.y > 0.0 and t < 10.0:
		tilts.append(rad_to_deg(asin(clampf(s.normal.dot(hyzer_side), -1.0, 1.0))))
		DiscFlight.step(s, 1.0 / 60.0, Vector3.ZERO)
		t += 1.0 / 60.0
	if tilts.size() < 4:
		return 0.0
	var sum := 0.0
	for i in range(tilts.size() / 2, tilts.size()):
		sum += tilts[i]
	return sum / (tilts.size() - tilts.size() / 2)

const ARC_KINDS := ["hammer", "scoober", "blade", "upside_down_backhand"]
const ARC_UP := 22.0
const ARC_SHARE := {"hammer": 1.0, "scoober": 0.35, "blade": 0.35, "upside_down_backhand": 0.5}
static var arc := 0.0

const UDBH := "upside_down_backhand"
const UDBH_SNAP := 0.4
const UDBH_ROLL := 0.15
static var roll_over := 0.0


static func solve_hammer(thrower_pos: Vector3, target: Vector3, inside_out: bool, oi: bool, more: float) -> Release:
	var tilt := (HAMMER_TILT + MORE_BANK * more) * (1.0 if inside_out else (-1.0 if oi else 0.0))
	var r: Release = null
	for scale in [1.0, 0.5, 0.0]:
		hammer_roll = HAMMER_ROLL + tilt * scale
		r = solve(thrower_pos, target, "hammer")
		if r.reachable:
			break
	r.outside_in = oi
	r.inside_out = inside_out
	hammer_roll = HAMMER_ROLL
	return r
