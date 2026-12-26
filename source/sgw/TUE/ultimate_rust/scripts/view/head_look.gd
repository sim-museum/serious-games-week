# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

class_name HeadLook
extends SkeletonModifier3D

const LIMIT := deg_to_rad(80.0)
const NECK_SHARE := 0.4
const EASE := 0.25

var target := Vector3.ZERO
var looking := false
var holder: Node3D
var _neck := -1
var _head := -1
var _w := 0.0


func setup(skel: Skeleton3D, owner_node: Node3D) -> void:
	holder = owner_node
	_neck = skel.find_bone("Neck")
	_head = skel.find_bone("Head")


func _process_modification_with_delta(delta: float) -> void:
	var skel := get_skeleton()
	if skel == null or _head < 0 or holder == null:
		return
	_w = move_toward(_w, 1.0 if looking else 0.0, delta / EASE)
	if _w <= 0.001:
		return
	var inv := skel.global_transform.affine_inverse()
	var up := (inv.basis * Vector3.UP).normalized()
	var fwd := inv.basis * holder.global_transform.basis.z
	var h := skel.get_bone_global_pose(_head).origin
	var to := inv * target - h
	fwd -= up * fwd.dot(up)
	to -= up * to.dot(up)
	if fwd.length() < 1e-4 or to.length() < 0.3:
		return
	var a := clampf(fwd.signed_angle_to(to, up), -LIMIT, LIMIT) * _w
	for b in ([[_neck, NECK_SHARE], [_head, 1.0 - NECK_SHARE]] if _neck >= 0 else [[_head, 1.0]]):
		var pose := skel.get_bone_global_pose(b[0])
		pose.basis = Basis(up, a * float(b[1])) * pose.basis
		skel.set_bone_global_pose(b[0], pose)
