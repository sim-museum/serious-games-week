# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

class_name Grip
extends SkeletonModifier3D

const CURL := deg_to_rad(85.0)
const STRAIGHT := deg_to_rad(-15.0)
const EASE := 0.15

var grip := ""
var axis := Vector3.RIGHT
var _finger := -1
var _w := 0.0
var _last := ""


func setup(skel: Skeleton3D) -> void:
	_finger = skel.find_bone("RightHandFinger1")
	var a := OS.get_environment("ULT_GRIP_AXIS")
	if a != "":
		var sg := -1.0 if a.begins_with("-") else 1.0
		axis = {"x": Vector3.RIGHT, "y": Vector3.UP, "z": Vector3.BACK}.get(a.trim_prefix("-"), Vector3.RIGHT) * sg


func _process_modification_with_delta(delta: float) -> void:
	var skel := get_skeleton()
	if skel == null or _finger < 0:
		return
	if grip != "":
		_last = grip
	_w = move_toward(_w, 1.0 if grip != "" else 0.0, delta / EASE)
	if _w <= 0.001:
		return
	var a := (CURL if _last == "fist" else STRAIGHT) * _w
	var pose := skel.get_bone_pose_rotation(_finger)
	skel.set_bone_pose_rotation(_finger, pose * Quaternion(axis, a))
