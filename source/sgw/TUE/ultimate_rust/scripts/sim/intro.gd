# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

class_name IntroPlay
extends RefCounted

var sim: UltimateMatch
var t := 0.0
var frozen := false
var done := false
var failed := ""
var after := 0.0
var d := 1
var who := {}
var stage := "punt"
var pre := 0.0
var punter: PlayerState
var deep_c: PlayerState
var walk_to := {}
var walked := 0.0
var human_was := 0
var throws_before := 0
var runs: Array = []
var throws: Array = []
var pass_to: PlayerState
var pass_spot := Vector3.ZERO
var laid_out := -1.0
var huck_at := -1.0
var off_balance: PlayerState
var chase := {}
var dir_was: Array = []
var piled: Array = []
var pile_next := 0.0
var pile_at := Vector3.ZERO
var divers := 0
var down_at := {}
var bench: Array = []
var bench_go := {}
var bench_spot := {}
var bench_kneel := 0
var bench_kind := {}
var bench_placed := 0

const ROLES := ["thrower", "dump", "swing", "layout", "cutter", "scorer", "arriving"]
const SPOTS_A := [Vector2(-31.3, -0.5), Vector2(-30.5, -11.0), Vector2(-29.0, 7.0), Vector2(-15.0, 3.0),
		Vector2(-13.0, -5.0), Vector2(-17.0, -8.0), Vector2(-22.0, 1.0)]
const PUNT_AT := 1.6
const PUNT_FROM := Vector2(-2.5, -0.5)
const PUNT_SPOT := Vector2(-34.0, 3.0)
const PUNT_FLOAT := 0.6
const DISC_REST := 0.03
const DISC_SLIDE := 2.2
const PICK_REACH := 0.7
const PICK_SHARE := 0.45
const WALK_SHARE := 0.3
const ZONE_JOG := 0.75
const WALK_NEAR := 1.0
const WALK_MAX := 9.0
const SNAP := 1.5
const HUCK_AT := 4.0
const PASS_AT := 9.9
const FINAL_AT := 16.1
const THROW_LATE := 3.0
const LAYOUT_NEAR := 2.4
const LAYOUT_LOW := 1.1
const HANDS := 1.3
const FLOAT_LATE := 0.5
const TURN_BACK := 0.6
const TURN_JOG := 0.4
const CHASE_AFTER := 0.7
const MARK_CLEAR := 5.0
const CHASE_TRAIL := 1.5
const CELEBRATE := 9.0
const PILE_DIVERS := 2
const DIVE_FROM := 1.0
const DIVE_LIFT := [0.22, 0.42]
const KNEEL_R := 0.9
const DOWN_AFTER := [0.5, 2.4]
const DOWN_SHARE := 0.6
const BENCH_X := [14.0, 30.0]
const BENCH_GO := [0.2, 0.9]
const BENCH_BACK := 4.5
const BENCH_KNEEL := 3
const LEAN_R := 1.75
const BENCH_JUMP := 2
const JUMP_R := 2.6
const ROOM := 0.8


func _init(m: UltimateMatch) -> void:
	sim = m

func A(a: float, r: float) -> Vector3:
	return Vector3(d * a, 0, d * r)

func setup() -> void:
	sim.scripted = true
	sim.calls_on = false
	sim.huddles = false
	sim.score = [13, 13]
	sim.set_wind(0.0, 0.0)
	sim.gust = 0.0
	dir_was = [sim.dir[0], sim.dir[1]]
	human_was = sim.human_team
	sim.dir[0] = -1
	sim.dir[1] = 1
	sim.defence = ["person", "zone"]
	sim.start_point(1)
	d = sim.dir[0]
	var o: Array = sim.teams[0]
	for i in UltimateMatch.PLAYERS:
		who[ROLES[i]] = o[i]
	for q: PlayerState in sim.teams[1]:
		if q.zone_role == "deep" and punter == null:
			punter = q
		elif q.zone_role == "cup" and deep_c == null:
			deep_c = q
	_punt_setup()
	bench = []
	var nums: Array = sim.bench_numbers(0)
	var br := RandomNumberGenerator.new()
	br.seed = 21
	for i in nums.size():
		var b := PlayerState.new(0, 100 + i, int(nums[i]))
		var along := lerpf(BENCH_X[0], BENCH_X[1], float(i) / maxf(1.0, nums.size() - 1.0)) + br.randf_range(-0.6, 0.6)
		b.pos = Vector3(d * along, 0, -(Field.HALF_W + BENCH_BACK + br.randf_range(-1.2, 0.4)))
		b.goal = b.pos
		bench.append(b)
		bench_go[b] = br.randf_range(BENCH_GO[0], BENCH_GO[1])

func _punt_setup() -> void:
	stage = "punt"
	sim.offence = 1
	sim.human_team = 1
	var wspot := {"thrower": A(-32.0, 1.6), "dump": A(-26.5, -9.0), "swing": A(-25.0, 7.0), "layout": A(-14.0, 4.0),
			"cutter": A(-3.8, -0.8), "scorer": A(-17.0, -7.0), "arriving": A(-21.0, 1.0)}
	for r: String in ROLES:
		_place(who[r], wspot[r])
	_place(punter, A(PUNT_FROM.x, PUNT_FROM.y))
	_place(deep_c, A(-31.0, 2.5))
	var guarded := ["dump", "swing", "layout", "scorer", "arriving"]
	var k := 0
	for q: PlayerState in sim.teams[1]:
		if q == punter or q == deep_c:
			continue
		_place(q, wspot[guarded[k]] + A(1.5, 0.6))
		k += 1
	sim.disc = DiscFlight.State.new(punter.pos + Vector3(0, 1, 0))
	sim.is_pull = false
	sim.set_phase(UltimateMatch.Phase.HOLD)
	sim._take(punter)
	sim.human = null
	sim.cannot_catch = sim.teams[0] + sim.teams[1]
	runs = []
	for p: PlayerState in sim.teams[0] + sim.teams[1]:
		if p != punter:
			runs.append([0.0, p, p.pos, 0.5])
	runs.append_array([
		[0.5, deep_c, A(-34.6, 3.6), 0.6],
		[0.5, who.thrower, A(-34.4, 2.6), 0.6],
	])

func _walk_setup() -> void:
	stage = "walk"
	walked = 0.0
	sim.disc.pos.y = DISC_REST
	sim.disc.vel.y = 0.0
	runs = []
	for i in ROLES.size():
		walk_to[who[ROLES[i]]] = A(SPOTS_A[i].x, SPOTS_A[i].y)
	_zone_targets()

func _zone_targets() -> void:
	var at := A(SPOTS_A[0].x, SPOTS_A[0].y)
	for q: PlayerState in sim.teams[1]:
		walk_to[q] = sim.zone_spot(q, at, d)

func _walk(dt: float) -> void:
	walked += dt
	var th: PlayerState = who.thrower
	if sim.holder == null:
		var hv := Vector3(sim.disc.vel.x, 0, sim.disc.vel.z) * exp(-DISC_SLIDE * dt)
		sim.disc.vel = hv
		sim.disc.pos += hv * dt
		sim.disc.pos.y = DISC_REST
		var lie := Vector3(sim.disc.pos.x, 0, sim.disc.pos.z)
		if hv.length() < 0.6 and Vector2(lie.x - th.pos.x, lie.z - th.pos.z).length() < PICK_REACH:
			sim.offence = 0
			sim.human_team = human_was
			sim._take(th)
			sim.set_phase(UltimateMatch.Phase.HOLD)
			sim.human = null
			_zone_targets()
		else:
			_walk_step(th, lie, PICK_SHARE)
	if sim.holder == th:
		sim.disc.pos = th.pos + Vector3(0, 1, 0)
		_walk_step(th, walk_to[th], WALK_SHARE)
	var set := sim.holder == th
	for p: PlayerState in sim.teams[0] + sim.teams[1]:
		if p != th:
			_walk_step(p, walk_to.get(p, p.pos), WALK_SHARE if p.team == 0 else ZONE_JOG)
		if (walk_to.get(p, p.pos) as Vector3).distance_to(p.pos) > WALK_NEAR:
			set = false
	for p: PlayerState in sim.teams[0] + sim.teams[1]:
		p.move(dt)
	if set or (sim.holder == th and walked > WALK_MAX):
		_play_setup()

func _walk_step(p: PlayerState, at: Vector3, share: float) -> void:
	var to := Vector3(at.x - p.pos.x, 0, at.z - p.pos.z)
	p.goal = at
	p.steer = to.normalized() * minf(share, to.length() * 0.3) if to.length() > 0.35 else Vector3.ZERO


func _place(p: PlayerState, at: Vector3) -> void:
	p.pos = at
	p.goal = at
	p.vel = Vector3.ZERO
	p.steer = Vector3.ZERO
	p.role = "stack"
	p.energy = 1.0

func _play_setup() -> void:
	stage = "play"
	t = 0.0
	sim.offence = 0
	sim.human_team = human_was
	sim.cannot_catch = []
	var o: Array = sim.teams[0]
	for i in UltimateMatch.PLAYERS:
		var p: PlayerState = o[i]
		var at := A(SPOTS_A[i].x, SPOTS_A[i].y)
		if p.pos.distance_to(at) < SNAP:
			p.pos = at
		p.goal = p.pos
		p.vel = Vector3.ZERO
		p.steer = Vector3.ZERO
		p.role = "stack"
		p.energy = 1.0
		p.throw_k = maxf(p.throw_k, 1.0)
	var th: PlayerState = who.thrower
	if sim.holder != th:
		sim._take(th)
	sim.disc.pos = th.pos + Vector3(0, 1, 0)
	sim.disc.vel = Vector3.ZERO
	sim.is_pull = false
	sim.set_phase(UltimateMatch.Phase.HOLD)
	sim.human = null
	sim._defence_roles(1)
	for q: PlayerState in sim.teams[1]:
		var at := sim.zone_spot(q, th.pos, d)
		if q.pos.distance_to(at) < SNAP:
			q.pos = at
		q.goal = q.pos
		q.vel = Vector3.ZERO
		q.steer = Vector3.ZERO
		q.energy = 1.0
	_catchers([])
	throws_before = sim.stats.throws
	runs = []
	for i in ROLES.size():
		runs.append([0.0, who[ROLES[i]], A(SPOTS_A[i].x, SPOTS_A[i].y), 0.5])
	var plan := [
		[3.4, "layout", A(-6.0, 13.5), 1.0],
		[4.4, "cutter", A(5.0, 7.0), 0.95],
		[7.4, "cutter", A(-1.5, 11.5), 0.8],
		[9.3, "cutter", A(-3.0, 12.0), 0.6],
		[9.8, "cutter", A(16.0, 10.5), 1.0],
		[4.6, "scorer", A(33.5, -6.2), 0.92],
		[5.0, "arriving", A(31.0, -3.0), 0.8],
		[4.7, "swing", A(-8.0, 4.0), 0.75], [9.0, "swing", A(8.0, -2.0), 0.8],
		[4.6, "thrower", A(-20.0, -4.0), 0.5], [4.8, "dump", A(-16.0, -10.0), 0.55],
	]
	for r: Array in plan:
		runs.append([r[0], who[r[1]], r[2], r[3]])
	var end_spot := A(Field.GOAL_LINE + 1.5, -Field.HALF_W + 2.0 * Field.HALF_W / 3.0)
	throws = [
		[HUCK_AT, "thrower", "layout", "forehand", {"io": true, "hook": 0.6}, A(-4.5, 14.0)],
		[PASS_AT, "layout", "cutter", "backhand", {"floaty": 0.6}, A(10.5, 11.0)],
		[FINAL_AT, "cutter", "scorer", "forehand", {"floaty": 0.45, "space": false}, end_spot],
	]

func sim_steps() -> bool:
	return not frozen and stage != "walk"

func lead() -> float:
	return float(d) if stage == "play" else -float(d)

func restore() -> void:
	if dir_was.size() == 2:
		sim.dir[0] = int(dir_was[0])
		sim.dir[1] = int(dir_was[1])
	sim.human_team = human_was

func tick(dt: float) -> void:
	if done:
		return
	pre += dt
	if stage == "punt":
		_punt_tick()
		return
	if stage == "walk":
		_walk(dt)
		return
	t += dt
	if frozen:
		celebrate(dt)
		return
	if sim.phase == UltimateMatch.Phase.GOAL:
		frozen = true
		after = 0.0
		var sc: PlayerState = sim.holder
		var way := Vector3(sc.vel.x, 0, sc.vel.z)
		way = way.normalized() if way.length() > 0.5 else Vector3(d, 0, 0)
		pile_at = sc.pos + way * 0.5
		_cheer(sc, "drop_down", sc.pos + way)
		pile_next = 0.9
		var r := RandomNumberGenerator.new()
		r.seed = 14
		for q: PlayerState in sim.teams[1]:
			q.steer = Vector3.ZERO
			if r.randf() < DOWN_SHARE:
				down_at[q] = r.randf_range(DOWN_AFTER[0], DOWN_AFTER[1])
		return
	if sim.phase in [UltimateMatch.Phase.PICKUP, UltimateMatch.Phase.DEAD, UltimateMatch.Phase.OVER] or sim.offence != 0:
		failed = "the disc went down at %.1f s" % t
		done = true
		return
	_steer()
	_defend()
	var huck_up: bool = sim.phase == UltimateMatch.Phase.FLIGHT and sim.stats.throws == throws_before + 1
	if huck_up:
		if huck_at < 0.0:
			huck_at = t
		var lp: PlayerState = who.layout
		lp.steer = _toward(lp, _catch_point(), 1.0)
		var flat := Vector2(sim.disc.pos.x - lp.pos.x, sim.disc.pos.z - lp.pos.z).length()
		if sim.disc.time > 1.0 and sim.disc.vel.y < 0.0 and sim.disc.pos.y < LAYOUT_LOW and flat < LAYOUT_NEAR:
			_layout(lp)
	elif sim.phase == UltimateMatch.Phase.FLIGHT and pass_to != null:
		if pass_to == who.scorer:
			_catchers([] if not Field.in_attacking_endzone(pass_to.pos, d) else [pass_to])
		if pass_to == who.cutter:
			var late: bool = sim.disc.time >= sim.release.flight_time - FLOAT_LATE
			_catchers([pass_to] if late else [])
			_take_it(pass_to, Vector3(sim.release.arrival.x, 0, sim.release.arrival.z), late)
		else:
			_take_it(pass_to, _reach_point(pass_to))
	if throws.size() > 0 and sim.phase == UltimateMatch.Phase.HOLD and sim.windup_left <= 0.0:
		var th: Array = throws[0]
		if t >= float(th[0]) and sim.holder == who[th[1]]:
			var rc: PlayerState = who[th[2]]
			var opts: Dictionary = (th[4] as Dictionary).duplicate()
			opts["to"] = rc
			if not opts.has("space"):
				opts["space"] = true
			var spot: Vector3 = th[5]
			if OS.get_environment("ULT_INTRO_SAY") != "":
				print("INTRO throw %s -> %s at %.2f: spot %s, from %s, her at %s, %s" % [th[1], th[2], t, spot, sim.holder.pos, rc.pos, opts])
			if sim.user_throw_opts(spot, String(th[3]), opts):
				if OS.get_environment("ULT_INTRO_SAY") != "" and sim.release != null:
					print("  solved: speed %.1f reachable %s time %.2f arrival %s power %s floaty %.2f" % [sim.release.speed, sim.release.reachable, sim.release.flight_time, sim.release.arrival, sim.release.power, sim.release.floaty])
				throws.pop_front()
				pass_to = null if th[2] == "layout" else rc
				pass_spot = spot
				_catchers([] if th[2] == "layout" else [rc])
				_stop(rc)
				_stop(who[th[1]])
		elif t >= float(th[0]) + THROW_LATE:
			failed = "no throw for %s at %.1f s" % [th[1], t]
			done = true

func _punt_tick() -> void:
	_steer()
	if sim.phase == UltimateMatch.Phase.HOLD and sim.holder == punter and pre >= PUNT_AT and sim.windup_left <= 0.0:
		var spot := A(PUNT_SPOT.x, PUNT_SPOT.y)
		if sim.user_throw_opts(spot, "backhand", {"to": deep_c, "space": true, "floaty": PUNT_FLOAT}):
			if OS.get_environment("ULT_INTRO_SAY") != "" and sim.release != null:
				print("INTRO punt at %.2f: speed %.1f time %.2f arrival %s" % [pre, sim.release.speed, sim.release.flight_time, sim.release.arrival])
			_zone_targets()
			var back := {}
			for i in ROLES.size():
				back[who[ROLES[i]]] = A(SPOTS_A[i].x, SPOTS_A[i].y)
			var keep := [deep_c, who.thrower]
			runs = runs.filter(func(r: Array) -> bool: return keep.has(r[1]))
			for q: PlayerState in sim.teams[1]:
				if q != deep_c:
					runs.append([pre + 0.4, q, walk_to[q], ZONE_JOG])
			for p: PlayerState in sim.teams[0]:
				if p != who.thrower:
					runs.append([pre + 0.6, p, back[p], WALK_SHARE])
	elif sim.phase == UltimateMatch.Phase.FLIGHT:
		if sim.disc.time > 1.0 and sim.disc.pos.y + sim.disc.vel.y * UltimateMatch.DT * 2.0 < DISC_REST:
			_walk_setup()
	elif sim.phase != UltimateMatch.Phase.HOLD:
		failed = "the punt went wrong at %.1f s" % pre
		done = true
	elif pre > PUNT_AT + THROW_LATE:
		failed = "no punt at %.1f s" % pre
		done = true

func _layout(p: PlayerState) -> void:
	laid_out = t
	sim.layouts += 1
	sim.layout_by = p
	sim.layout_aim = Vector3(sim.disc.pos.x, 0, sim.disc.pos.z)
	sim.layout_aim_n = sim.layouts
	_stop(p)
	var to := Vector3(sim.disc.pos.x - p.pos.x, 0, sim.disc.pos.z - p.pos.z)
	p.vel = to.normalized() * 2.0 if to.length() > 0.05 else p.vel * 0.3
	sim._caught(p, "")
	if off_balance != null:
		off_balance.steer = Vector3.ZERO
		off_balance.vel *= 0.25
	sim.say("Layout! #%d has it" % p.number)

func _defend() -> void:
	if huck_at < 0.0 or t < huck_at + TURN_BACK:
		return
	var def: Array = sim.teams[1]
	if laid_out < 0.0 or t < laid_out + CHASE_AFTER:
		if off_balance == null:
			var best: PlayerState = null
			for q: PlayerState in def:
				if best == null or q.pos.distance_to(_catch_point()) < best.pos.distance_to(_catch_point()):
					best = q
			off_balance = best
		for q: PlayerState in def:
			if q == off_balance and laid_out < 0.0:
				q.steer = _toward(q, _catch_point(), 0.95)
			elif q == off_balance:
				q.steer = Vector3.ZERO
				q.goal = q.pos
			else:
				q.steer = Vector3(-d, 0, 0) * TURN_JOG
		return
	var busy := _with_disc()
	if chase.is_empty():
		var free: Array = sim.teams[0].filter(func(a: PlayerState) -> bool: return a != busy)
		for q: PlayerState in def:
			if free.is_empty():
				free = sim.teams[0].filter(func(a: PlayerState) -> bool: return a != busy)
			var best: PlayerState = null
			for a: PlayerState in free:
				if best == null or q.pos.distance_to(a.pos) < q.pos.distance_to(best.pos):
					best = a
			free.erase(best)
			chase[q] = best
	for q: PlayerState in def:
		if chase[q] == busy and busy != null:
			chase[q] = _deeper(q, busy)
		var a: PlayerState = chase[q]
		var av := Vector3(a.vel.x, 0, a.vel.z)
		var aim := a.pos - (av.normalized() * CHASE_TRAIL if av.length() > 1.0 else Vector3(d * CHASE_TRAIL, 0, 0))
		var to := Vector3(aim.x - q.pos.x, 0, aim.z - q.pos.z)
		if busy != null:
			var off := Vector3(aim.x - busy.pos.x, 0, aim.z - busy.pos.z)
			if off.length() < MARK_CLEAR:
				aim = busy.pos + (off.normalized() if off.length() > 0.1 else Vector3(d, 0, 0)) * MARK_CLEAR
				to = Vector3(aim.x - q.pos.x, 0, aim.z - q.pos.z)
		q.steer = to.normalized() * clampf(to.length() / 3.0, 0.12, 1.0)

func _with_disc() -> PlayerState:
	if sim.holder != null:
		return sim.holder
	return sim.thrower if sim.phase == UltimateMatch.Phase.FLIGHT else null

func _deeper(q: PlayerState, busy: PlayerState) -> PlayerState:
	var best: PlayerState = null
	var any: PlayerState = null
	for a: PlayerState in sim.teams[0]:
		if a == busy:
			continue
		if any == null or q.pos.distance_to(a.pos) < q.pos.distance_to(any.pos):
			any = a
		if (a.pos.x - busy.pos.x) * d > 0.0 and (best == null or q.pos.distance_to(a.pos) < q.pos.distance_to(best.pos)):
			best = a
	return best if best != null else any

func _take_it(p: PlayerState, at: Vector3, now := true) -> void:
	p.steer = _toward(p, at, 1.0)
	if now and sim.disc.time > UltimateMatch.CATCH_FROM and sim.disc.pos.y < 2.4 and sim.disc.pos.y > 0.3 \
			and (p != who.scorer or (Field.in_attacking_endzone(sim.disc.pos, d) and Field.in_attacking_endzone(p.pos, d))) \
			and Vector2(sim.disc.pos.x - p.pos.x, sim.disc.pos.z - p.pos.z).length() < HANDS:
		p.steer = Vector3.ZERO
		sim._caught(p, "")

func _catchers(ok: Array) -> void:
	sim.cannot_catch = sim.teams[0].filter(func(p: PlayerState) -> bool: return not ok.has(p))

func _reach_point(p: PlayerState) -> Vector3:
	var best := pass_spot
	var best_d := 1e9
	for e in sim.release.path:
		var q: Vector3 = e[1]
		if float(e[0]) < sim.disc.time or q.y < 0.5 or q.y > 2.3:
			continue
		if p == who.scorer and not Field.in_attacking_endzone(q, d):
			continue
		var dd := Vector2(q.x - p.pos.x, q.z - p.pos.z).length()
		if dd < best_d:
			best_d = dd
			best = Vector3(q.x, 0, q.z)
	return best

func _catch_point() -> Vector3:
	if sim.release == null:
		return Vector3(sim.disc.pos.x, 0, sim.disc.pos.z)
	var last := sim.release.arrival
	for e in sim.release.path:
		var q: Vector3 = e[1]
		if float(e[0]) > sim.disc.time and q.y < LAYOUT_LOW and float(e[0]) > 1.0:
			return Vector3(q.x, 0, q.z)
	return Vector3(last.x, 0, last.z)


func _toward(p: PlayerState, at: Vector3, share: float) -> Vector3:
	var to := Vector3(at.x - p.pos.x, 0, at.z - p.pos.z)
	return to.normalized() * (share if to.length() > 0.8 else 0.12)

func _steer() -> void:
	var huck_up: bool = stage == "play" and sim.phase == UltimateMatch.Phase.FLIGHT and sim.stats.throws == throws_before + 1
	var now := t if stage == "play" else pre
	for p: PlayerState in sim.teams[0] + (sim.teams[1] if stage == "punt" else []):
		if p == sim.holder or p == pass_to or (huck_up and p == who.layout):
			continue
		var run: Array = []
		for r: Array in runs:
			if now >= float(r[0]) and r[1] == p and (run.is_empty() or float(r[0]) > float(run[0])):
				run = r
		if run.is_empty():
			continue
		var to: Vector3 = run[2] - p.pos
		to.y = 0.0
		p.steer = to.normalized() * (0.12 if to.length() < 0.8 else float(run[3]))

func _stop(p: PlayerState) -> void:
	if p == null:
		return
	p.steer = Vector3.ZERO
	runs = runs.filter(func(r: Array) -> bool: return r[1] != p or float(r[0]) > t)

func celebrate(dt: float) -> void:
	after += dt
	var sc: PlayerState = sim.holder
	for p: PlayerState in sim.teams[0]:
		p.steer = Vector3.ZERO
		if p == sc or piled.has(p):
			p.goal = p.pos
			p.vel = Vector3.ZERO
		else:
			var from := Vector3(p.pos.x - pile_at.x, 0, p.pos.z - pile_at.z)
			var dist := from.length()
			var out := from / dist if dist > 0.05 else Vector3(-d, 0, 0)
			if divers < PILE_DIVERS and pile_next <= 0.0 and dist < DIVE_FROM:
				piled.append(p)
				p.lift = DIVE_LIFT[divers]
				divers += 1
				_cheer(p, "pile_dive", pile_at)
				pile_next = 0.35
			elif divers >= PILE_DIVERS and dist < KNEEL_R + 0.6 and (p.pos.distance_to(p.goal) < 0.8 or p.vel.length() < 1.0):
				piled.append(p)
				_cheer(p, "pile_kneel", pile_at)
			else:
				if divers < PILE_DIVERS:
					p.goal = pile_at + out * (0.0 if pile_next <= 0.0 else DIVE_FROM)
				else:
					var spot := pile_at + out * KNEEL_R
					for _k in 8:
						var clear := true
						for k: PlayerState in piled:
							if k.lift == 0.0 and k.pos.distance_to(spot) < 0.85:
								clear = false
						if clear:
							break
						out = out.rotated(Vector3.UP, deg_to_rad(40.0))
						spot = pile_at + out * KNEEL_R
					p.goal = spot
				p.sprint = true
		p.move(dt)
	for q: PlayerState in sim.teams[1]:
		q.steer = Vector3.ZERO
		q.goal = q.pos
		q.move(dt)
		if down_at.has(q) and after >= float(down_at[q]) and q.cheer == "":
			_cheer(q, "knees_head", q.pos + Vector3(-d, 0, 0) + q.vel)
	for b: PlayerState in bench:
		_bench_tick(b)
		b.move(dt)
	pile_next -= dt
	if after >= CELEBRATE:
		done = true

func _bench_tick(b: PlayerState) -> void:
	b.steer = Vector3.ZERO
	if b.cheer != "" or after < float(bench_go[b]):
		b.goal = b.pos
		return
	if not bench_spot.has(b) and b.pos.distance_to(pile_at) < JUMP_R + 4.0:
		var out := Vector3(b.pos.x - pile_at.x, 0, b.pos.z - pile_at.z).normalized()
		var kind := "lean"
		var spot := Vector3.INF
		if bench_placed >= bench.size() - BENCH_JUMP:
			kind = "jump"
			spot = _free_spot(b, out, JUMP_R)
		else:
			if bench_kneel < BENCH_KNEEL:
				spot = _free_spot(b, out, KNEEL_R)
				if spot != Vector3.INF:
					kind = "kneel"
					bench_kneel += 1
			if spot == Vector3.INF:
				spot = _free_spot(b, out, LEAN_R)
		if spot == Vector3.INF:
			spot = pile_at + out * (LEAN_R + 0.8)
		bench_spot[b] = spot
		bench_kind[b] = kind
		bench_placed += 1
	b.goal = bench_spot.get(b, pile_at)
	b.sprint = b.pos.distance_to(b.goal) > 2.5
	if bench_spot.has(b) and b.pos.distance_to(b.goal) < 0.4:
		_cheer(b, {"kneel": "pile_kneel", "lean": "pile_lean", "jump": "cheer_jump"}[bench_kind[b]], pile_at)
		b.goal = b.pos
		b.vel = Vector3.ZERO

func _free_spot(b: PlayerState, out: Vector3, r: float) -> Vector3:
	for k in 15:
		var turn := deg_to_rad(24.0 * ceilf(k / 2.0) * (1.0 if k % 2 == 0 else -1.0))
		var spot := pile_at + out.rotated(Vector3.UP, turn) * r
		var clear := true
		for q in _round_pile():
			if q != b and (q as PlayerState).lift == 0.0 and (q as PlayerState).pos.distance_to(spot) < ROOM:
				clear = false
		for o in bench_spot.values():
			if (o as Vector3).distance_to(spot) < ROOM:
				clear = false
		if clear:
			return spot
	return Vector3.INF


func _round_pile() -> Array:
	return sim.teams[0] + bench

func _cheer(p: PlayerState, clip: String, face: Vector3) -> void:
	p.cheer = clip
	p.cheer_n += 1
	p.cheer_face = face

func caption() -> String:
	return "UNIVERSE POINT      %s %d  -  %d %s      GAME TO 14" % [sim.names[0].to_upper(), sim.score[0], sim.score[1],
			sim.names[1].to_upper()]
