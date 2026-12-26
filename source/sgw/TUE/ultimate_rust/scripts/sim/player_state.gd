# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

class_name PlayerState
extends RefCounted

const SPRINT := 7.2
const ACCEL := 6.0
const STOP := 9.0
const PLANT_S := 0.28
const PLANT_FROM_SPEED := 5.8
const CUT_K := PLANT_FROM_SPEED / PLANT_S / STOP
const BURST_S := 0.6
const BURST_K := 1.6
const JOG := 0.55
const SPENT_SPEED := 0.8
const SPENT_ACCEL := 0.6
const HARD := 0.8
const HEIGHT := 1.68
const REACH_PER_M := 1.3
const HIST := 360
const TRAITS := {
	"": [ACCEL, STOP, 14.0, 14.0, 1.0, 0.4],
	"quick": [9.0, 10.0, 7.0, 12.0, 1.0, 0.4],
	"stamina": [5.5, 8.5, 32.0, 9.0, 0.97, 0.4],
	"shuttle": [7.0, 10.5, 18.0, 7.0, 0.98, 0.4],
	"leaper": [6.0, 9.0, 12.0, 12.0, 0.98, 0.65],
	"shifty": [7.5, 13.0, 12.0, 11.0, 0.95, 0.35],
}
const KIND_NAMES := {"": "", "quick": "quick first step", "stamina": "stamina", "shuttle": "repeat sprinter",
		"leaper": "leaper", "shifty": "low centre of gravity"}

var team: int
var idx: int
var number: int
var pos := Vector3.ZERO
var vel := Vector3.ZERO
var goal := Vector3.ZERO
var speed := SPRINT
var role := "stack"
var timer := 0.0
var mark: PlayerState
var zone_role := ""
var steer := Vector3.ZERO
var hbid := false
var sprint := false
var planting := false
var burst := 0.0
var jog := false
var air := 0.0
var cheer := ""
var cheer_n := 0
var cheer_face := Vector3.INF
var plant := 0
var drive := 0
var plant_way := Vector3.ZERO
var _braking := false
var _driving := false
var lift := 0.0
var kind := ""
var accel := ACCEL
var decel := STOP
var stamina := 14.0
var recover := 14.0
var energy := 1.0
var jump_h := 0.4
var legs: Array = []
var hist: PackedVector3Array = PackedVector3Array()
var hist_i := 0
var chain := 0
var knew_at := -1.0
var sold := 0.0
var line_plan := ""
var cut_n := 0
var was_cutting := false
var gaze := Vector3(1, 0, 0)
var gaze_held := false
var view_half := -1.0
var mark_unseen := 0.0
var glance_left := 0.0
var benched := false
var inner: Inner
var ethnicity := ""
var gender := "f"
var look := ""
var height := HEIGHT
var throw_k := 1.0
var drop_k := 1.0
var lefty := false


func _init(t: int, i: int, n: int) -> void:
	team = t
	idx = i
	number = n


func set_kind(k: String) -> void:
	var t: Array = TRAITS.get(k, TRAITS[""])
	kind = k
	accel = t[0]
	decel = t[1]
	stamina = t[2]
	recover = t[3]
	speed *= t[4]
	jump_h = t[5]

func reach_extra() -> float:
	return REACH_PER_M * (height - HEIGHT)

func hand() -> float:
	return -1.0 if lefty else 1.0

func top_speed() -> float:
	return speed * lerpf(SPENT_SPEED, 1.0, energy)


func move(dt: float) -> void:
	var want := Vector3.ZERO
	var top := top_speed()
	var acc := accel * lerpf(SPENT_ACCEL, 1.0, energy)
	if burst > 0.0:
		acc *= BURST_K
		burst -= dt
	if steer.length_squared() > 0.01:
		want = steer.limit_length(1.0) * top
	else:
		var to := Vector3(goal.x - pos.x, 0.0, goal.z - pos.z)
		var d := to.length()
		if d > 0.05:
			var t := top * (JOG if jog else 1.0)
			want = to / d * (t if sprint else minf(t, sqrt(2.0 * decel * d)))
	var dv := want - vel
	_body_cues(want)
	var a := decel if want.length() < vel.length() or want.dot(vel) < 0.0 else acc
	if (planting or want.dot(vel) < 0.0) and vel.length() > 1.0:
		a = decel * CUT_K
		if planting or role in ["guard", "seat"] or (steer.length_squared() > 0.01):
			burst = BURST_S
	if dv.length() > a * dt:
		dv = dv.normalized() * a * dt
	vel += dv
	pos += vel * dt
	pos.y = 0.0
	sprint = false
	jog = false
	planting = false
	_tire(dt)
	_remember()

const PLANT_FROM := 3.5
const DRIVE_FROM := 1.2
func _body_cues(want: Vector3) -> void:
	var s := vel.length()
	var braking := s > PLANT_FROM and want.dot(vel / s) < s / 3.0
	if braking and not _braking:
		plant += 1
		plant_way = vel / s
	_braking = braking if s > 1.0 else false
	var driving := s < DRIVE_FROM and want.length() > 0.6 * top_speed()
	if driving and not _driving:
		drive += 1
	_driving = driving or (_driving and s < 3.0)

func _tire(dt: float) -> void:
	var s := vel.length()
	if s > HARD * speed:
		energy = maxf(0.0, energy - dt / stamina)
	else:
		energy = minf(1.0, energy + dt / recover * (1.0 if s < 0.5 * speed else 0.5))


func _remember() -> void:
	if hist.size() < HIST:
		hist.resize(HIST)
		hist.fill(pos)
	hist[hist_i] = pos
	hist_i = (hist_i + 1) % HIST

func seen_at(ticks: int) -> Vector3:
	if hist.size() < HIST:
		return pos
	return hist[posmod(hist_i - 1 - clampi(ticks, 0, HIST - 2), HIST)]


func stop(dt: float) -> void:
	var s := vel.length()
	if s > 0.0:
		vel = vel.normalized() * maxf(0.0, s - STOP * dt)
	pos += vel * dt
	goal = pos
	_tire(dt)
	_remember()
