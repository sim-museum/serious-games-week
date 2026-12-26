# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

class_name Inner
extends RefCounted

const RISE := 1.5
const SETTLE := 0.08
const BUFFER := 0.7
const BLEND_AT := 0.35
const SUB_ACUTE_FIRE := 0.3
const ACUTE := 0.9
const FIRE_FROM := 0.45
const OWN_ERROR := 0.25
const TOUCH := 0.06
const HUDDLE := 0.5
const CALMING := 2.0
const CALM_NEAR := 8.0
const SLUMP := 1.6
const BLOCKED_POINTS := 6
const BLOCKED_STIR := 0.35

var self_energy := 0.7
var sensitivity := 1.0
var firefighter_lean := 0.3
var nerves := 0.0
var manager := 0.0
var firefighter := 0.0
var pressure := 0.0
var slump_left := 0.0
var calm_near := 0.0
var blocked_left := 0


func _init(rng: RandomNumberGenerator) -> void:
	self_energy = rng.randf_range(0.5, 0.85)
	sensitivity = rng.randf_range(0.8, 1.2)
	firefighter_lean = rng.randf_range(0.1, 0.6)

func update(dt: float, p: float) -> void:
	pressure = p
	slump_left = maxf(0.0, slump_left - dt)
	var stirred := clampf(p * sensitivity * (1.0 - BUFFER * self_energy) + (BLOCKED_STIR if blocked_left > 0 else 0.0),
			0.0, 1.0)
	var settle := SETTLE * (1.0 + CALMING * calm_near)
	nerves = move_toward(nerves, stirred, (RISE if stirred > nerves else settle) * dt)
	var over := clampf((nerves - BLEND_AT) / (1.0 - BLEND_AT), 0.0, 1.0)
	var fire_t := clampf((p - FIRE_FROM) / (ACUTE - FIRE_FROM), 0.0, 1.0)
	var lean := lerpf(firefighter_lean * SUB_ACUTE_FIRE, 1.0, fire_t)
	firefighter = over * lean
	manager = over * (1.0 - lean)


func blocked() -> void:
	blocked_left = BLOCKED_POINTS
	own_error()

func new_point() -> void:
	blocked_left = maxi(0, blocked_left - 1)


func own_error() -> void:
	nerves = minf(1.0, nerves + OWN_ERROR)
	slump_left = SLUMP

func slump() -> float:
	return clampf(slump_left / 0.4, 0.0, 1.0)


func touch() -> void:
	nerves = maxf(0.0, nerves - TOUCH)

func huddle(team_self: float = 1.0) -> void:
	nerves *= lerpf(1.0, HUDDLE, clampf(team_self / 0.7, 0.0, 1.0))

func shake() -> float:
	return 1.0 + 1.5 * nerves
