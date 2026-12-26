# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

class_name DemoPlay
extends RefCounted

const THROW_AT := 1.4
const AFTER := 2.5
const SLOW := 0.5
const PASS_BY := 1.1
const D_AT := [0.33, 0.72]

var sim: UltimateMatch
var t := 0.0
var done := false
var failed := ""
var thrower: PlayerState
var receiver: PlayerState
var defenders: Array = []
var spots := {}
var nail := Vector3.ZERO
var d := 1
var dir_was: Array = []
var human_was := 0
var thrown := false
var caught_at := -1.0
var lefty_was := false
var bows: Array = [0.0, 0.0]


func _init(m: UltimateMatch) -> void:
	sim = m


func setup() -> void:
	sim.scripted = true
	sim.calls_on = false
	sim.huddles = false
	sim.set_wind(0.0, 0.0)
	sim.gust = 0.0
	dir_was = [sim.dir[0], sim.dir[1]]
	human_was = sim.human_team
	sim.dir[0] = 1
	sim.dir[1] = -1
	sim.start_point(1)
	d = sim.dir[0]
	sim.offence = 0
	sim.human_team = 0
	thrower = sim.teams[0][0]
	receiver = sim.teams[0][1]
	lefty_was = thrower.lefty
	thrower.lefty = false
	defenders = [sim.teams[1][0], sim.teams[1][1]]
	for tm in 2:
		for p: PlayerState in sim.teams[tm]:
			p.benched = p != thrower and p != receiver and not p in defenders
	var g := Field.goal_line_x(d)
	_stand(thrower, Vector3(g - d * 17.0, 0, -5.0))
	_stand(receiver, Vector3(g + d * 4.0, 0, 2.0))
	var face := (thrower.pos - receiver.pos).normalized()
	nail = receiver.pos + face * 0.4 + Vector3(0, ThrowSolver.CATCH_HEIGHT, 0)
	sim.disc = DiscFlight.State.new(thrower.pos + Vector3(0, 1, 0))
	sim.is_pull = false
	sim.set_phase(UltimateMatch.Phase.HOLD)
	sim._take(thrower)
	sim.human = null
	_place_defenders()
	var others: Array = []
	for tm in 2:
		for p: PlayerState in sim.teams[tm]:
			if p != receiver:
				others.append(p)
	sim.cannot_catch = others

func _place_defenders() -> void:
	ThrowSolver.for_thrower(thrower)
	ThrowSolver.roll_over = 1.0
	var r := ThrowSolver.solve(thrower.pos, nail, ThrowSolver.UDBH)
	ThrowSolver.roll_over = 0.0
	ThrowSolver.for_thrower(null)
	var a := Vector3(thrower.pos.x, 0, thrower.pos.z)
	var b := Vector3(nail.x, 0, nail.z)
	var line := (b - a).normalized()
	var side := line.cross(Vector3.UP).normalized()
	var length := a.distance_to(b)
	for k in 2:
		var want: float = D_AT[k] * length
		var off := 0.0
		for e in r.path:
			var q: Vector3 = Vector3(e[1].x, 0, e[1].z) - a
			if q.dot(line) >= want:
				off = q.dot(side)
				break
		bows[k] = off
		var lean := off - signf(off) * PASS_BY if absf(off) > PASS_BY else -signf(off) * maxf(PASS_BY - absf(off), 0.0)
		_stand(defenders[k], a + line * want + side * lean)


func _stand(p: PlayerState, at: Vector3) -> void:
	p.pos = at
	p.goal = at
	p.vel = Vector3.ZERO
	p.steer = Vector3.ZERO
	p.role = "stack"
	p.energy = 1.0
	spots[p] = at


func sim_steps() -> bool:
	return true

func restore() -> void:
	if dir_was.size() == 2:
		sim.dir[0] = int(dir_was[0])
		sim.dir[1] = int(dir_was[1])
	sim.human_team = human_was
	thrower.lefty = lefty_was
	for tm in 2:
		for p: PlayerState in sim.teams[tm]:
			p.benched = false
	sim.cannot_catch = []

func tick(dt: float) -> void:
	if done:
		return
	t += dt
	for p: PlayerState in spots:
		if p == sim.holder:
			continue
		var to: Vector3 = spots[p] - p.pos
		to.y = 0.0
		p.steer = to.normalized() * (0.4 if to.length() > 0.3 else 0.12) if to.length() > 0.05 else Vector3(0.001 * d, 0, 0)
	if not thrown and t >= THROW_AT and sim.phase == UltimateMatch.Phase.HOLD and sim.windup_left <= 0.0:
		if not sim.user_throw_opts(nail, ThrowSolver.UDBH, {"roll": 1.0}):
			failed = "the throw was not made"
			done = true
			return
		thrown = true
	if thrown and caught_at < 0.0 and sim.holder == receiver:
		caught_at = t
	elif thrown and caught_at < 0.0 and sim.phase in [UltimateMatch.Phase.DEAD, UltimateMatch.Phase.PICKUP]:
		failed = "it came down (%s)" % UltimateMatch.Phase.keys()[sim.phase]
		done = true
	if caught_at >= 0.0 and t - caught_at >= AFTER:
		done = true
	if t > THROW_AT + 12.0:
		failed = "nothing came of it"
		done = true

func caption() -> String:
	if not thrown:
		return "The upside-down backhand: turned over, near vertical (half speed)"
	if caught_at >= 0.0:
		return "Caught: round one, rolled over, round the other"
	return "Out round the first, rolls over, back round the second"
