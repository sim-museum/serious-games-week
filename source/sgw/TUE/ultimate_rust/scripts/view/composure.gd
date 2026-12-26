# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

class_name Composure
extends SkeletonModifier3D

const SHOULDERS := 14.0
const BREATH := [0.22, 0.6]
const BREATH_DEPTH := [2.0, 1.0]
const HEAD_DROP := 28.0

var nerves := 0.0
var slump := 0.0
var _phase := 0.0
var _b := {}


func _ready() -> void:
	var skel := get_skeleton()
	for n in ["LeftShoulder", "RightShoulder", "Spine1", "Neck1"]:
		_b[n] = skel.find_bone(n)


func _process_modification_with_delta(delta: float) -> void:
	var skel := get_skeleton()
	if skel == null or _b.is_empty():
		return
	var rate := lerpf(BREATH[0], BREATH[1], nerves)
	_phase = fmod(_phase + delta * rate * TAU, TAU)
	var breath := 0.5 - 0.5 * cos(_phase)
	var depth := lerpf(BREATH_DEPTH[0], BREATH_DEPTH[1], nerves)
	_rotate_global(skel, _b["Spine1"], Vector3.RIGHT, -deg_to_rad(depth * breath))
	var up := deg_to_rad(SHOULDERS * nerves + 1.5 * breath)
	_rotate_global(skel, _b["LeftShoulder"], Vector3.BACK, up)
	_rotate_global(skel, _b["RightShoulder"], Vector3.BACK, -up)
	if slump > 0.0:
		_rotate_global(skel, _b["Neck1"], Vector3.RIGHT, deg_to_rad(HEAD_DROP * slump))

func _rotate_global(skel: Skeleton3D, b: int, axis: Vector3, angle: float) -> void:
	if b < 0 or absf(angle) < 1e-5:
		return
	var g := skel.get_bone_global_pose(b)
	g.basis = Basis(axis, angle) * g.basis
	skel.set_bone_global_pose(b, g)
