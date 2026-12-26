# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

class_name Field
extends RefCounted

const LENGTH := 100.0
const WIDTH := 37.0
const ENDZONE := 18.0
const BRICK := 18.0

const HALF_L := LENGTH / 2.0
const HALF_W := WIDTH / 2.0
const GOAL_LINE := HALF_L - ENDZONE

static var pitch_l := HALF_L
static var pitch_w := HALF_W
static var pitch_goal := GOAL_LINE
static var pitch_lines: Array = []
static var pitch_n := 0


static func set_pitch(half_l: float, half_w: float, goal: float, lines: Array = []) -> void:
	pitch_l = half_l
	pitch_w = half_w
	pitch_goal = goal
	pitch_lines = lines
	pitch_n += 1


static func clear_pitch() -> void:
	if small_pitch() or not pitch_lines.is_empty():
		set_pitch(HALF_L, HALF_W, GOAL_LINE)


static func small_pitch() -> bool:
	return pitch_l < HALF_L or pitch_w < HALF_W


static func in_bounds(p: Vector3) -> bool:
	return absf(p.x) < pitch_l and absf(p.z) < pitch_w

static func in_attacking_endzone(p: Vector3, dir: int) -> bool:
	return in_bounds(p) and p.x * dir > pitch_goal


static func goal_line_x(dir: int) -> float:
	return GOAL_LINE * dir


static func brick(dir: int) -> Vector3:
	return Vector3(-dir * (GOAL_LINE - BRICK), 0.0, 0.0)

static func restart_point(exit: Vector3) -> Vector3:
	return Vector3(clampf(exit.x, -pitch_l + 0.5, pitch_l - 0.5), 0.0, clampf(exit.z, -pitch_w + 0.5, pitch_w - 0.5))

static func clamp_restart(p: Vector3, dir: int) -> Vector3:
	var q := Vector3(p.x, 0.0, clampf(p.z, -pitch_w + 0.5, pitch_w - 0.5))
	if q.x * dir < -pitch_goal:
		q.x = -pitch_goal * dir
	return q
