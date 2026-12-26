# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

class_name FootLock
extends SkeletonModifier3D

const FEET := [["LeftUpLeg", "LeftLeg", "LeftFoot"], ["RightUpLeg", "RightLeg", "RightFoot"]]
const PLANT := 0.06
const LIFT := 0.09
const STRIDE := 0.45
const EASE := 0.04

var targets: Array[Node3D] = []
var poles: Array[Node3D] = []
var locked: Array[bool] = [false, false]
var lock_at: Array[Vector3] = [Vector3.ZERO, Vector3.ZERO]
var weight: Array[float] = [0.0, 0.0]
var stand_h: Array[float] = [0.0, 0.0]
var bones: Array = []
var ik: TwoBoneIK3D
var holder: Node3D
var drop := 0.0
var hips := -1

func setup(skel: Skeleton3D, owner_node: Node3D) -> void:
	holder = owner_node
	ik = TwoBoneIK3D.new()
	ik.set_setting_count(FEET.size())
	skel.add_child(ik)
	for i in FEET.size():
		var b: Array = FEET[i]
		bones.append([skel.find_bone(b[0]), skel.find_bone(b[1]), skel.find_bone(b[2])])
		stand_h[i] = skel.get_bone_global_rest(bones[i][2]).origin.y
		var t := Node3D.new()
		var p := Node3D.new()
		holder.add_child(t)
		holder.add_child(p)
		targets.append(t)
		poles.append(p)
		ik.set_root_bone_name(i, b[0])
		ik.set_middle_bone_name(i, b[1])
		ik.set_end_bone_name(i, b[2])
		ik.set_target_node(i, ik.get_path_to(t))
		ik.set_pole_node(i, ik.get_path_to(p))
	hips = skel.find_bone("Hips")


func _process_modification_with_delta(delta: float) -> void:
	var skel := get_skeleton()
	if skel == null or bones.is_empty():
		return
	var xf := skel.global_transform
	var fwd := holder.global_transform.basis.z if holder != null else Vector3.BACK
	fwd = Vector3(fwd.x, 0, fwd.z).normalized()
	var drop_s := 0.0
	if drop > 0.001 and hips >= 0:
		var k := xf.basis.y.length()
		drop_s = drop / maxf(k, 0.01)
		skel.set_bone_pose_position(hips, skel.get_bone_pose_position(hips) - Vector3(0, drop_s, 0))
	for i in FEET.size():
		var foot_s := skel.get_bone_global_pose(bones[i][2]).origin + Vector3(0, drop_s, 0)
		var foot: Vector3 = xf * foot_s
		var knee: Vector3 = xf * skel.get_bone_global_pose(bones[i][1]).origin
		var above := foot_s.y - stand_h[i]
		if not locked[i] and above < PLANT:
			locked[i] = true
			lock_at[i] = foot
		elif locked[i]:
			var drift := Vector2(foot.x - lock_at[i].x, foot.z - lock_at[i].z).length()
			if above > LIFT or drift > STRIDE:
				locked[i] = false
		weight[i] = move_toward(weight[i], 1.0 if locked[i] else 0.0, delta / EASE)
		var held := Vector3(lock_at[i].x, foot.y, lock_at[i].z)
		targets[i].global_position = foot.lerp(held, weight[i])
		poles[i].global_position = knee + fwd * 0.6 + Vector3(0, 0.1, 0)

func correction(i: int) -> float:
	var skel := get_skeleton()
	var foot: Vector3 = skel.global_transform * skel.get_bone_global_pose(bones[i][2]).origin
	return Vector2(targets[i].global_position.x - foot.x, targets[i].global_position.z - foot.z).length()
