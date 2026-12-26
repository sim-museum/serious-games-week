# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

class_name HandReach
extends SkeletonModifier3D

const ARMS := [["RightArm", "RightForeArm", "RightHand"], ["LeftArm", "LeftForeArm", "LeftHand"]]
const LEAD_IN := 0.3
const LEAD_OUT := 0.25
const OWN_LEAD := 0.12
const OWN_OUT := 0.1
const SNAP := 0.07
const TRAILS := ["backhand", "pull"]
const FLICK_BACK := 0.16
const FLICK_TURN := 0.08
const FLICK_FAR := 40.0
const FLICK_OUT := 0.3
const SWING := 0.35
const SWING_SHORT := 0.2
const BACK_SHORT := 0.6
const REACH_K := 0.96
const LEAN_MAX := 0.6

var ik: TwoBoneIK3D
var holder: Node3D
var target: Node3D
var pole: Node3D
var bones: Array = []
var arm_len: Array[float] = []
var hips := -1
var arm := 0
var aim := Vector3.INF
var rel_at := 0.0
var clock := 0.0
var huck := false
var kind := ""
var heading := Vector3.ZERO
var grip := 0.21
var stop_at := INF
var own_windup := false
var free_arm := false
var flick := false
var last_miss := Vector3.ZERO
var clip_reaches := false
var mirrored := false


func setup(skel: Skeleton3D, owner_node: Node3D) -> void:
	holder = owner_node
	for a in ARMS:
		var bb := [skel.find_bone(a[0]), skel.find_bone(a[1]), skel.find_bone(a[2])]
		bones.append(bb)
		var s0 := skel.get_bone_global_rest(bb[0]).origin
		var s1 := skel.get_bone_global_rest(bb[1]).origin
		var s2 := skel.get_bone_global_rest(bb[2]).origin
		arm_len.append(s0.distance_to(s1) + s1.distance_to(s2))
	hips = skel.find_bone("Hips")
	ik = TwoBoneIK3D.new()
	ik.set_setting_count(1)
	skel.add_child(ik)
	target = Node3D.new()
	pole = Node3D.new()
	holder.add_child(target)
	holder.add_child(pole)
	_bind(0)
	ik.influence = 0.0


func _bind(i: int) -> void:
	arm = i
	ik.set_end_bone_name(0, "")
	ik.set_middle_bone_name(0, "")
	ik.set_root_bone_name(0, ARMS[i][0])
	ik.set_middle_bone_name(0, ARMS[i][1])
	ik.set_end_bone_name(0, ARMS[i][2])
	ik.set_target_node(0, ik.get_path_to(target))
	ik.set_pole_node(0, ik.get_path_to(pole))

func reach(point: Vector3, release_clock: float, left: bool, is_huck := false, throw_kind := "",
		throw_heading := Vector3.ZERO, to_middle := 0.21, lefty := false) -> void:
	heading = Vector3(throw_heading.x, 0, throw_heading.z).normalized() if throw_heading.length() > 0.01 else Vector3.ZERO
	grip = to_middle
	mirrored = lefty
	stop_at = INF
	if (1 if left else 0) != arm:
		_bind(1 if left else 0)
	aim = point
	rel_at = release_clock
	huck = is_huck
	kind = throw_kind


func clear() -> void:
	aim = Vector3.INF

func weight() -> float:
	if aim == Vector3.INF or free_arm:
		return 0.0
	if clock > stop_at:
		var c := clock
		clock = stop_at
		var w0 := weight()
		clock = c
		return w0 * (1.0 - smoothstep(stop_at, stop_at + LEAD_OUT, clock))
	var t := clock - rel_at
	var lead := _lead()
	var start := lead + _swing()
	if t < -start or t > _out():
		return 0.0
	if _swing() > 0.0 and t <= 0.0:
		return smoothstep(-start, -lead, t)
	return smoothstep(-lead, 0.0, t) if t <= 0.0 else 1.0 - smoothstep(0.0, _out(), t)

func _flick_angle() -> float:
	var t := minf(clock, stop_at) - rel_at
	if t <= -FLICK_BACK or t >= FLICK_OUT:
		return 0.0
	if t < -FLICK_TURN:
		return FLICK_FAR * smoothstep(-FLICK_BACK, -FLICK_TURN, t)
	if t < 0.0:
		return lerpf(FLICK_FAR, -FLICK_FAR, (t + FLICK_TURN) / FLICK_TURN)
	return -FLICK_FAR * (1.0 - smoothstep(0.0, FLICK_OUT, t))


func _lead() -> float:
	if flick and not huck:
		return FLICK_BACK
	return OWN_LEAD if clip_reaches and not huck else LEAD_IN


func _out() -> float:
	return OWN_OUT if clip_reaches and not huck else LEAD_OUT

func trailing() -> float:
	if aim == Vector3.INF or kind not in TRAILS or rel_at <= 0.0:
		return 0.0
	return clampf(clock / (rel_at * 0.3), 0.0, 1.0)

func snap() -> float:
	if aim == Vector3.INF:
		return 0.0
	return smoothstep(-SNAP, 0.0, minf(clock, stop_at) - rel_at)

func _swing() -> float:
	if huck:
		return SWING
	if own_windup or flick:
		return 0.0
	return SWING_SHORT if kind in ["backhand", "forehand", "high_backhand", "high_forehand", "pull", "pull_forehand"] else 0.0

func _backswing(shoulder: Vector3) -> Vector3:
	var to := Vector3(aim.x - shoulder.x, 0.0, aim.z - shoulder.z)
	var fwd := heading if heading != Vector3.ZERO else (to.normalized() if to.length() > 0.05 else Vector3.FORWARD)
	var right := fwd.cross(Vector3.UP).normalized() * (-1.0 if mirrored else 1.0)
	var k := 1.0 if huck else BACK_SHORT
	if kind.contains("forehand"):
		return shoulder + right * 0.45 - fwd * 0.45 * k + Vector3.DOWN * 0.45 * k
	return shoulder - right * 0.5 * maxf(k, 0.8) - fwd * 0.35 * k + Vector3.DOWN * 0.5 * k


func _process_modification_with_delta(_delta: float) -> void:
	var skel := get_skeleton()
	if skel == null or bones.is_empty():
		return
	if flick:
		var deg := _flick_angle() * (-1.0 if mirrored else 1.0)
		if deg != 0.0:
			var hb: int = bones[arm][2]
			var p := skel.get_bone_global_pose(hb)
			p.basis = Basis((skel.global_transform.basis.inverse() * Vector3.UP).normalized(), deg_to_rad(-deg)) * p.basis
			skel.set_bone_global_pose(hb, p)
		if clock - rel_at > FLICK_OUT:
			flick = false
	var w := weight()
	ik.influence = w
	if w <= 0.0:
		if aim != Vector3.INF and (clock - rel_at > _out() or clock > stop_at + LEAD_OUT):
			aim = Vector3.INF
			stop_at = INF
		return
	var xf := skel.global_transform
	var b: Array = bones[arm]
	var shoulder: Vector3 = xf * skel.get_bone_global_pose(b[0]).origin
	var wrist := aim - heading * grip if heading != Vector3.ZERO else aim
	var goal := wrist
	var t := minf(clock, stop_at) - rel_at
	if _swing() > 0.0 and t < 0.0:
		goal = _backswing(shoulder).lerp(wrist, smoothstep(-LEAD_IN, 0.0, t))
	var short := shoulder.distance_to(goal) - arm_len[arm] * REACH_K * xf.basis.x.length()
	if short > 0.0 and hips >= 0:
		var shift := (goal - shoulder).normalized() * minf(short, LEAN_MAX) * w
		var hp := skel.get_bone_global_pose(hips)
		hp.origin += xf.basis.inverse() * shift
		skel.set_bone_global_pose(hips, hp)
		shoulder = xf * skel.get_bone_global_pose(b[0]).origin
	var elbow: Vector3 = xf * skel.get_bone_global_pose(b[1]).origin
	var hand: Vector3 = xf * skel.get_bone_global_pose(b[2]).origin
	target.global_position = goal
	last_miss = goal - hand
	var mid := (shoulder + goal) * 0.5
	var out := elbow - (shoulder + hand) * 0.5
	out.y = minf(out.y, 0.0)
	pole.global_position = mid + (out.normalized() * 0.3 if out.length() > 1e-3 else Vector3.ZERO) + Vector3.DOWN * 0.35
