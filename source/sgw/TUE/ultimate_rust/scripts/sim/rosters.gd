# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

class_name Rosters
extends RefCounted

const WHITE := [[2, "east_asian"], [3, "east_asian"], [6, "east_asian"], [8, "east_asian"], [9, "east_asian"],
		[14, "east_asian"], [16, "east_asian"], [20, "east_asian"], [26, "east_asian"], [31, "east_asian"],
		[4, "white"], [7, "white"], [18, "white"], [40, "white"], [77, "white"]]
const MAROON := [[1, "white"], [5, "white"], [15, "white"], [21, "white"], [25, "white"], [29, "white"], [30, "white"],
		[34, "white"], [42, "white"], [50, "white"], [13, "east_asian"], [23, "east_asian"], [37, "east_asian"]]
const LOOKS := {"east_asian": ["as1", "as2", "as3", "as4", "as5"], "white": ["w2", "w4"], "black": ["w1", "w5"]}

static func of(t: int) -> Array:
	return WHITE if t == 0 else MAROON

static func draw(roster: Array, n: int, rng: RandomNumberGenerator) -> Array:
	var pool := roster.duplicate()
	var out: Array = []
	for i in mini(n, pool.size()):
		var k := rng.randi_range(0, pool.size() - 1)
		out.append(pool[k])
		pool.remove_at(k)
	return out

static func variant_for(ethnicity: String, rng: RandomNumberGenerator) -> String:
	var v: Array = LOOKS.get(ethnicity, LOOKS["white"])
	return v[rng.randi_range(0, v.size() - 1)]

const PICKUP_MIX := [["east_asian", 80.0], ["european", 11.0], ["south_asian", 4.0], ["southeast_asian", 4.0],
		["middle_eastern", 0.4], ["indigenous", 0.2], ["latin_american", 0.2], ["multiracial", 0.2]]
const PICKUP_LOOKS := {
	"european": [["w2", "w4", "om1"], ["b", "d"]],
	"east_asian": [["as1", "as2", "as3", "as4", "as5"], ["c", "se2", "om2"]],
	"south_asian": [["sa1"], ["sa2"]],
	"southeast_asian": [["se1"], ["se2"]],
	"middle_eastern": [["me1"], ["me2"]],
	"indigenous": [["me1"], ["me2"]],
	"latin_american": [["me1"], ["me2"]],
	"african": [["w1", "w5"], ["a"]],
	"multiracial": [["me1", "sa1"], ["me2", "sa2"]],
}

static func pickup_group(rng: RandomNumberGenerator) -> String:
	var total := 0.0
	for g in PICKUP_MIX:
		total += g[1]
	var r := rng.randf() * total
	for g in PICKUP_MIX:
		r -= g[1]
		if r <= 0.0:
			return g[0]
	return PICKUP_MIX[0][0]

static func pickup_look(group: String, gender: String, rng: RandomNumberGenerator) -> String:
	var v: Array = PICKUP_LOOKS[group][0 if gender == "f" else 1]
	return v[rng.randi_range(0, v.size() - 1)]
