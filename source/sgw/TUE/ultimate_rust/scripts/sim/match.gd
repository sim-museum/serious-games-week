# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

class_name UltimateMatch
extends RefCounted

const PLAYERS := 7
const GAME_TO := 15
const STALL := 10
const REACH := 1.1
const DEF_REACH := 0.9
const DEF_SURE := 0.45
const DEF_CHANCE := 0.06
const LAYOUT_REACH := 2.4
const LAYOUT_TOP := 1.0
const LAYOUT_CHANCE := 0.05
const HUMAN_BID := 6.0
const PR_BID := 4.0
const PR_BID_TOP := 1.5
const DEF_LAYOUT_BIG := 3.0
const JUMP_FROM := 2.0
const JUMP_REACH := 1.3
const JUMP_AIR := 0.55
const JUMP_H := 0.4
const DEF_TIGHT := 0.6
const DEF_SEE := 0.3
const HUCK_ERR_FROM := 25.0
const HUCK_ERR_PER := 0.5
const HUCK_ERR_WIND := 4.0
const POWER_ERR := 1.5
const HUCK_CONVERGE := 0.6
const PR_DEF_REACH := 1.8
const PR_DEF_FULL := 1.0
const PR_DEF_CHANCE := 0.1
const PR_CONTEST := 0.4
const PR_REACT := 0.5
const PR_REPATH := 0.05
const BID_REACH := 1.6
const BID_CHANCE := 0.2
const REACT := 0.35
const HAND_BLOCK := 0.04
const DROP := 0.003
const DROP_CONTEST := 0.01
const DROP_FAST := 0.006
const FAST_FROM := 16.0
const DROP_HIGH := 0.012
const DROP_LOW := 0.01
const DROP_STRETCH := 0.05
const DROP_DIVE := 0.12
const DROP_WIND := 0.002
const DROP_HAMMER := 0.12
const DROP_SCOOBER := 0.06
const DROP_STRIDE_V := 6.0
const CATCH_OVERHEAD := 1.75
const CATCH_KNEES := 0.8
const DROP_NERVES := 2.0
const PRESSURE_BASE := 0.3
const OPENING := 0.5
const OPENING_POINTS := 4.0
const UNIVERSE := 0.75
const GAME_POINT := 0.45
const CLOSE_LATE := 0.3
const STALL_PRESSURE := 0.25
const STALL_FELT := 6.0
const DEEP_SPACE := 12.0
const HOPE := 6.0
const HUCK_URGE := 16.0
const BACK_MOST := 10.0
const BACK_COST := 2.5
const DUMP_BACK := 3.0
const DUMP_REACH := 25.0
const DUMP_FLOAT := 0.35
const DUMP_SIDE := 5.0
const QUICK_LOOK := 0.45
const WIDE_OPEN := 1.0
const SWING_GAIN := 2.0
const OPEN_HIGH := 0.2
const IO_NEAR := 4.0
const IO_HAND := 0.8
const BREAK_LOW := 0.45
const BREAK_HIGH := 0.3
const LEFTY_SHARE := 0.25
const BREAK_HIGH_TIGHT := 0.75
const OPEN_HIGH_TIGHT := 0.5
const BREAK_LOW_DENY := 1.6
const BREAK_CARE := 1.5
const OVER_BLADE := 0.45
const OVER_HAMMER := 0.25
const OVER_HIGH := 0.2
const BLADE_RANGE := 10.0
const FAKE_TIME := 0.4
const FAKE_LATEST := 8.5
const AUTO_FAKE_EVERY := [0.9, 2.0]
const AUTO_FAKES := 5
const BIG_GAIN := 10.0
const HUCK_FAKE_RUN := 2.5
const DUMP_FAKE_AT := 6.0
const HUCK_FAKE_FROM := 10.0
const SET_PLAYS := ["iso", "give_and_go", "deep_shot", "dump_swing"]
const SET_NAMES := {"iso": "Iso", "give_and_go": "Give and go", "deep_shot": "Deep shot", "dump_swing": "Dump-swing reset"}
const DEF_CALLS := ["force_forehand", "force_backhand", "force_middle", "straight_up", "trap", "strike", "no_break",
		"switch", "poach", "no_deep", "deep", "pick"]
const DEF_NAMES := {"force_forehand": "Force forehand", "force_backhand": "Force backhand", "force_middle": "Force middle",
		"straight_up": "Straight up", "trap": "Force the sideline (trap)", "strike": "Strike!", "no_break": "No break!", "switch": "Switch! (trade marks)",
		"poach": "Poach! (again: off)", "no_deep": "No deep! (again: off)", "deep": "I've got deep! (again: off)",
		"pick": "Pick!",
		"zone": "Zone (next point)", "person": "Person (next point)"}
const SET_HOLD := 3.5
const RED_ZONE := 20.0
const CALLS := {"Y": "horizontal", "B": "vertical", "A": "clear", "X": "reset"}
const EZ_CALLS := {"Y": "horizontal", "B": "vertical", "A": "iso", "X": "side"}
const CALL_NAMES := {"horizontal": "Horizontal stack", "vertical": "Vertical stack", "clear": "Clear!", "reset": "Dump! Reset!",
		"iso": "Iso", "side": "Side stack"}
const EZ_NAMES := {"horizontal": "Ho set", "vertical": "End zone stack", "iso": "Iso", "side": "Side stack"}
const CLEAR_SHORT := 18.0
const CLEAR_LANE := 6.0
const SIDE_IN := 3.0
const STRIKE_TIME := 2.5
const NO_BREAK_HAND := 1.6
const PICK_STOP := 2.0
const PICK_NEAR := 2.0
const DEEP_PAST := 6.0
const POACH_ALONG := 0.45
const LOW_HAND := 0.6
const DISH := 4.0
const GO_AHEAD := 12.0
const PIVOT_AIM := 0.5
const PIVOT_FOLLOW := 0.6
const FAKE_SHIFT := 0.5
const CATCH_TOP := 2.7
const CATCH_FROM := 0.12
const DEF_FROM := 0.25
const MARK_DIST := 0.65
const DISC_SPACE := 0.55
const ARM := 1.0
const DOUBLE_TEAM := 3.0
const ROUND := 1.6
const COUNT_RANGE := 3.0
const DT := 1.0 / 120.0
const WINDUP := {"backhand": 0.4, "forehand": FLICK_WINDUP, "hammer": 0.45, "pull": 0.6, "pull_forehand": 0.6, "high_backhand": 0.45,
		"high_forehand": 0.35, "cloud": 0.45, "blade": 0.4, "scoober": 0.4, "push": 0.25, "upside_down_backhand": 0.4,
		"lefty_forehand": FLICK_WINDUP, "low_backhand": 0.4, "low_forehand": 0.4}
const FLICK_WINDUP := 0.2
const FOREHAND_HUCK := 0.3
const LEFTY_RANGE := 18.0
const RUN_THROUGH := 2.0
const READ_ATTACK := 0.15
const READ_BACK := 1.0
var catch_spare := 0.0
var catch_dir := Vector3.ZERO
var attacking: Array = []
const ATTACK := 3.0
const LED_FROM := 2.0
const LEFTY_GAIN := 1.0
const LEFTY_HAND := 0.5
const LEFTY_ERROR := 1.4
const LOOK_AGAIN := 0.15
const LANE_MIN := 20.0
const ZONE_LANE_FROM := 1.0
const ZONE_LANE_MIN := 8.0
const LANE_FROM := 3.0
const LANE_TO := 16.0
const LANE_SPEED := 18.0
const HANDLERS := 3
const GUST := 0.35
const GUST_TURN := 0.9
const WIND_RISK := 0.25
const HIGH_RELEASE := 0.4
const CLOUD_RANGE := 15.0
const OVER_RANGE := 25.0
const OVER_SCOOBER := 0.3
const OVER_TOP_HIGH := 0.15
const ZONE_SHORT := 3.0
const ZONE_LOOK := 0.6
const ZONE_POPPER := 0.6
const ZONE_CONTINUE := 1.6
const THROUGH_RANGE := 15.0
const THROUGH_GAP := 0.5
const THROUGH_RISK := 0.3
const THROUGH_LOW := 0.55
const THROUGH_BLOCK_K := 0.6
const THROUGH_NEED := 0.5
const THROUGH_RING := 3.0
const ZONE_THROUGH := 1.8
const ZONE_CUP_TURN := 0.35
const ZONE_OVER_SWING := 10.0
const ZONE_OVER_SPARE := -0.9
const ZONE_OVER_SHARE := 0.15
const ZONE_MARGIN := 0.5
var zone_no_shut := false
const ZONE_ROLES := ["deep", "wing_l", "wing_r", "middle", "cup", "cup", "cup"]
const CLAMP_AFTER := 2.0
const CUP_ACROSS := [1.2, 3.6]
const CUP_FRONT := [3.4, 1.0]
const PRACTICE_FROM := 12.0
const HO_HANDLER := 9.0
const HO_DEPTH := 10.0
const HO_DEEP := 0.5
const PEPPER_SHARE := 0.6
const HO_LANES := [-13.5, -4.5, 4.5, 13.5]
const HO_FOLLOW := 0.5
const ISO_CLEAR := 9.0
const CAGGER_BACK := 5.0
const CAGGER_SIDE := 3.0
const SWING_ACROSS := 15.0
const SWING_BACK := 3.0
const ZONE_MIDDLE := 3.0
const CUP_RANGE := 7.0
const HOLE_SEARCH := 6.0
const HOLE_EVERY := 0.7
const HOLE_SEEN := 3.0
const CUP_REACH := 1.1

enum Phase { LINE_UP, PULL, PICKUP, HOLD, FLIGHT, GOAL, OVER, DEAD }

var rng := RandomNumberGenerator.new()
var teams: Array = [[], []]
var dir: Array[int] = [1, -1]
var score: Array[int] = [0, 0]
var names: Array[String] = ["White", "Maroon"]
var offence := 0
var phase := Phase.LINE_UP
var phase_time := 0.0
var clock := 0.0
var human_team := 0
var human: PlayerState
var human_bid := false:
	set(v):
		human_bid = v
		if human != null:
			human.hbid = v
var human_team2 := -1
var cutter_seat: PlayerState = null
var cut_only: Array = []
const SEAT_AHEAD := 4.0
var acting := -1
var practice_two := false
const TWO_PRACTICES := ["offence", "defence", "defence_drill", "mark_drill", "leg_cut", "breakaway", "you_cut", "deep_time",
		"moving_recv", "deep_def", "deep_cut", "wall", "wall_throw", "cup_pop", "cup_def", "trap", "trap_o", "lanes", "lanes_o",
		"pepper", "triangle", "gates", "gates_o", "box3", "box3_o", "cupmove", "cupmove_o", "wzone"]
const CUT_DRILLS := ["you_cut", "deep_time", "moving_recv"]
const DEF_COUNT := ["defence_drill", "defence", "mark_drill", "cup_def", "trap", "lanes", "gates", "box3", "cupmove"]
var tp_turn := 0
var tp_scores: Array = []


func tp_turns() -> bool:
	return practice in ["throw", "swings"] and practice_two

func tp_of(who: int) -> Dictionary:
	if not tp_turns() or who == tp_turn or tp_scores.size() < 2:
		var d := tp_stats.duplicate()
		d["in"] = pr_score.hits
		return d
	var e: Dictionary = tp_scores[who]
	var d2: Dictionary = e.stats.duplicate()
	d2["in"] = e.score.hits
	return d2

func tp_hits_total() -> int:
	var h: int = tp_stats.hits
	if tp_turns() and tp_scores.size() == 2:
		h += int(tp_scores[1 - tp_turn].stats.hits)
	return h

func _tp_next_turn() -> void:
	tp_scores[tp_turn] = {"stats": tp_stats, "score": pr_score}
	tp_turn = 1 - tp_turn
	tp_stats = tp_scores[tp_turn].stats
	pr_score = tp_scores[tp_turn].score
	say("Next throw: the other player's")

func is_human(t: int) -> bool:
	return t >= 0 and (t == human_team or t == human_team2)

func ai_holds() -> bool:
	if cs_throwing or holder == null:
		return false
	if multi():
		return not _hum.has(holder)
	if cutter_seat != null:
		return holder != cutter_seat
	var pk := pick_of(holder.team)
	if pk != null:
		return holder != pk
	if own_on() and is_human(holder.team):
		var mine := own_of(holder.team)
		return mine == null or holder != mine
	return false

var own_want := false
var own_slot := 0
var thrower_ctrl := false


func own_on() -> bool:
	return own_want and practice == "" and human_team >= 0 and not thrower_ctrl

var own_line := "both"
var point_pull := 1
func own_plays(t: int) -> bool:
	return own_line == "both" or (own_line == "o") == (point_pull != t)

func own_of(t: int) -> PlayerState:
	if multi():
		return seat_player(cur_seat) if cur_seat >= 0 and int(seats[cur_seat].team) == t else null
	return teams[t][own_slot] if t >= 0 and own_on() and is_human(t) and own_plays(t) else null

var seats: Array = []
var _hum := {}
var cur_seat := -1


func multi() -> bool:
	return not seats.is_empty() and human_team >= 0

func seat_plays(i: int) -> bool:
	if i < 0 or i >= seats.size():
		return false
	var e: Dictionary = seats[i]
	return e.line == "both" or (e.line == "o") == (point_pull != int(e.team))

func seat_player(i: int) -> PlayerState:
	return teams[int(seats[i].team)][int(seats[i].slot)] if seat_plays(i) else null

func _is_h(p: PlayerState) -> bool:
	if p == null:
		return false
	return _hum.has(p) if multi() else p == human

func seat_of(p: PlayerState) -> int:
	return int(_hum.get(p, -1)) if p != null else -1


func seat_in(i: int) -> void:
	cur_seat = i
	acting = int(seats[i].team)
	var me := seat_player(i)
	human = me if me != null and offence != me.team else null


func seat_out() -> void:
	cur_seat = -1
	acting = -1
	human = _step_human()

func _step_human() -> PlayerState:
	var m := _marker()
	return m if m != null and _hum.has(m) else null

func seat_switch(i: int, step: int) -> PlayerState:
	if i < 0 or i >= seats.size():
		return null
	var me := seat_player(i)
	if me == null:
		return null
	var t := me.team
	var at := Vector3(disc.pos.x, 0, disc.pos.z)
	var free: Array = teams[t].filter(func(q: PlayerState) -> bool: return not q.benched and (q == me or not _hum.has(q)))
	if free.size() < 2:
		return null
	free.sort_custom(func(a: PlayerState, b: PlayerState) -> bool: return a.pos.distance_to(at) < b.pos.distance_to(at))
	var nxt: PlayerState = free[posmod(free.find(me) + step, free.size())]
	me.steer = Vector3.ZERO
	seats[i].slot = teams[t].find(nxt)
	refresh_seats()
	if cur_seat == i:
		seat_in(i)
	say("%s: #%d" % [names[t], nxt.number])
	return nxt


func refresh_seats() -> void:
	_hum.clear()
	if not multi():
		return
	for t in 2:
		var has_od := false
		for e: Dictionary in seats:
			if int(e.team) == t and e.line != "both":
				has_od = true
		if has_od:
			put_line(t, 0 if point_pull != t else 1)
	for i in seats.size():
		var e: Dictionary = seats[i]
		if seat_plays(i):
			var t: int = int(e.team)
			var p: PlayerState = teams[t][int(e.slot)]
			_hum[p] = i
			if e.line == "both" and not lines[t].is_empty():
				var le: Dictionary = lines[t][0][int(e.slot)]
				if p.number != int(le.number):
					p.number = le.number
					p.speed = le.speed
					p.set_kind(le.kind)
					p.inner = le.inner

func human_holds() -> bool:
	return holder != null and _is_h(holder) if multi() else holder != null and not ai_holds()

func acting_holds() -> bool:
	return not multi() or (holder != null and cur_seat >= 0 and holder == seat_player(cur_seat))

func pull_mine() -> bool:
	return not multi() or (cur_seat >= 0 and seat_player(cur_seat) != null and seat_player(cur_seat) == teams[pulling_team()][3])

func _own_slot_ident(t: int) -> void:
	if not own_on() or not is_human(t) or multi():
		return
	if lines[t].is_empty():
		_make_lines()
	var k: int = line_on[t]
	var e: Dictionary = lines[t][0][own_slot] if own_plays(t) else lines[t][1 if k == 0 else k][own_slot]
	var p: PlayerState = teams[t][own_slot]
	if p.number == int(e.number):
		return
	p.number = e.number
	p.speed = e.speed
	p.set_kind(e.kind)
	p.inner = e.inner

var chosen: Array = [null, null]
func pick_of(t: int) -> PlayerState:
	if t < 0 or own_on() or multi() or cutter_seat != null or not is_human(t):
		return null
	var p: PlayerState = chosen[t]
	return p if p != null and not p.benched else null

func cycle_chosen(t: int) -> String:
	if t < 0 or own_on() or cutter_seat != null:
		return ""
	var mates: Array = []
	for q: PlayerState in teams[t]:
		if not q.benched:
			mates.append(q)
	var i := mates.find(chosen[t])
	chosen[t] = mates[i + 1] if i + 1 < mates.size() else null
	if chosen[t] == null:
		say("You: whoever has the disc (Tab: a player of your own)")
	else:
		var c: PlayerState = chosen[t]
		say("You: #%d%s, yours to run (Tab: the next)" % [c.number, " (she has the disc)" if c == holder else ""])
	return "you"

func seat_for(t: int) -> PlayerState:
	if multi():
		var me := own_of(t)
		return me if me != null and t == offence and me != holder else null
	if cutter_seat != null and cutter_seat.team == t:
		return cutter_seat
	var pk := pick_of(t)
	if pk != null:
		return pk if t == offence and pk != holder else null
	var mine := own_of(t)
	return mine if mine != null and t == offence and mine != holder else null


func _is_seat(p: PlayerState) -> bool:
	if multi():
		return p.team == offence and p != holder and _hum.has(p)
	return p == cutter_seat or (p.team == offence and p != holder and (p == own_of(p.team) or p == pick_of(p.team)))

func two_players() -> bool:
	return human_team >= 0 and human_team2 >= 0

func acting_team() -> int:
	return acting if acting >= 0 else human_team

func d_human() -> int:
	return 1 - offence if is_human(1 - offence) else -1

var disc := DiscFlight.State.new()
var holder: PlayerState
var thrower: PlayerState
var receiver: PlayerState
var release: ThrowSolver.Release
var stakes := 0.95
var pivot := Vector3.ZERO
var faking := 0.0
var fake_kind := ""
var fake_shift := Vector3.ZERO
var fake_then: Array = []
var auto_fake_in := 0.0
var auto_fakes := 0
var huck_fake := false
var last_break := false
var last_gain := 0.0
var human_aim := Vector3.ZERO
var human_aiming := false
var human_threw := false
var set_play := ""
var set_left := 0.0
var set_by: PlayerState
var dishing := false
var dump_faked := false
var fake_side := 0.0
var fakes := 0
var fakes_left := 0
var look_again := 0.0
var look_quiet := false
var last_block := {}
var catch_vel := Vector3.ZERO
var last_miss := {}
var recv_closest := 1e9
var recv_closest_at := []
var aim_spot := Vector3.ZERO
var last_band := ""
var last_aim := {}
var is_pull := false
var last_in := Vector3.ZERO
var stall := 0.0
var stall_called := 0
var hold_time := 0.0
var wind := Vector3.ZERO
var gust := GUST
var wind_base := Vector3.ZERO

const SMALL_MARGIN := 0.0
var tune := {"margin": 0.8, "react": REACT, "def_chance": DEF_CHANCE, "def_reach": DEF_REACH,
		"hand_block": HAND_BLOCK, "break_penalty": 2.0, "late": -0.15, "swing": 4.0, "lean": 0.0, "goal_side": 2.5,
		"zone_swing": 2.0, "swing_margin": 0.15, "cup_block": 0.25,
		"zone_area": 7.0, "zone_shade": 0.4, "zone_hand": 0.25, "lane_penalty": 3.0, "huck_urge": HUCK_URGE,
		"def_see": DEF_SEE, "anticipate": 0.15, "tight": 0.6, "tight_near": 0.4, "shade": 0.8, "under_gap": 0.4,
		"chase": 1.0}
var defence: Array[String] = ["person", "zone"]
var defence_call: Array[String] = ["", ""]
var force: Array[String] = ["forehand", "forehand"]
var play: Array[String] = ["vertical", "vertical"]
var o_points := [0, 0]
const PLAYS := ["vertical", "horizontal", "iso", "side"]
const FORCES := ["forehand", "backhand", "middle", "straight"]
var pending: ThrowSolver.Release
var pending_to: PlayerState
var windup_left := 0.0
var windup_kind := ""
var windup_by: PlayerState
var practice := ""
var practice_stats := {"completions": 0, "turnovers": 0, "goals": 0}
var casts := 0
const SPOT_EZ := 4.0
const SPOT_SIDE := 3.0
var spot_kind := ""
var _pr_base := {}
const LEVEL_UP := 3
const PR_CUP := 0.5
var pr_stack_n := 0
const SESSIONS := [["throw", 1], ["defence_drill", 1], ["mark_drill", 1], ["leg_cut", 1], ["you_cut", 1], ["deep_time", 1], ["walk_def", 1], ["moving_recv", 1],
		["breakaway", 1], ["swings", 1], ["cup_pop", 1], ["cup_def", 1], ["wall", 1], ["wall_throw", 1], ["deep_def", 1],
		["deep_cut", 1], ["trap", 1], ["trap_o", 1], ["lanes", 1], ["lanes_o", 1], ["pepper", 1], ["triangle", 1],
		["gates", 1], ["gates_o", 1], ["box3", 1], ["box3_o", 1], ["game4", 1], ["cupmove", 1], ["cupmove_o", 1],
		["wzone", 1], ["defence", 1], ["offence", 1]]
var pr_score := {"hits": 0, "misses": 0}
var level_ups := 0
var level_next := false
var level_go := false
var strike_left := [0.0, 0.0]
var no_break := [false, false]
var deep_by: Array = [null, null]
var pick_left := 0.0
var pick_pending := false
var drop_why := {}
var interceptions := 0
var layouts := 0
var jumps := 0
var jump_by: PlayerState
var jumped: Array = []
var layout_by: PlayerState
var windups := 0
var events: Array = []
var stats := {"throws": 0, "catches": 0, "turnovers": 0, "goals": 0, "pulls": 0, "stalls": 0, "blocks": 0}


func _init(seed_value: int = 1, human_side: int = 0) -> void:
	Field.clear_pitch()
	rng.seed = seed_value
	body_rng.seed = seed_value * 7 + 3
	pull_rng.seed = seed_value * 13 + 5
	pose_rng.seed = seed_value * 17 + 3
	poach_rng.seed = seed_value * 19 + 7
	box_rng.seed = seed_value * 23 + 11
	deflect_rng.seed = seed_value * 29 + 7
	human_team = human_side
	var env := OS.get_environment("ULT_TUNE")
	if env != "":
		var extra = JSON.parse_string(env)
		if extra is Dictionary:
			for k in extra:
				tune[k] = float(extra[k])
	var env_w := OS.get_environment("ULT_WIND")
	if env_w != "":
		var wp := env_w.split(",")
		set_wind(float(wp[0]), float(wp[1]) if wp.size() > 1 else 0.0)
	var env_d := OS.get_environment("ULT_DEFENCE")
	if env_d != "":
		var parts := env_d.split(",")
		for t in mini(2, parts.size()):
			defence[t] = parts[t].strip_edges()
	var numbers := [[4, 7, 10, 12, 21, 23, 88], [2, 5, 9, 14, 17, 31, 44]]
	for t in 2:
		for i in PLAYERS:
			var p := PlayerState.new(t, i, numbers[t][i])
			p.speed = PlayerState.SPRINT * rng.randf_range(0.93, 1.0)
			p.set_kind(KINDS[t][i])
			p.inner = Inner.new(rng)
			p.height = MATCH_HEIGHTS[t][i]
			teams[t].append(p)
	if OS.get_environment("ULT_STAKES") != "":
		stakes = float(OS.get_environment("ULT_STAKES"))
	start_point(1)

const MATCH_HEIGHTS := [[1.70, 1.64, 1.73, 1.66, 1.62, 1.75, 1.68], [1.67, 1.72, 1.63, 1.69, 1.76, 1.65, 1.70]]

const KINDS := [["shifty", "quick", "stamina", "leaper", "shuttle", "quick", "stamina"],
		["stamina", "shifty", "quick", "shuttle", "leaper", "stamina", "quick"]]

func moment_pressure() -> float:
	var played := float(score[0] + score[1])
	var opening := OPENING * maxf(0.0, 1.0 - played / OPENING_POINTS)
	var hi := maxi(score[0], score[1])
	var to := game_to()
	var late := 0.0
	if score[0] == to - 1 and score[1] == to - 1:
		late = UNIVERSE
	elif hi == to - 1:
		late = GAME_POINT
	elif hi >= late_from() and absi(score[0] - score[1]) <= 1:
		late = CLOSE_LATE
	return clampf(stakes * (PRESSURE_BASE + maxf(opening, late)), 0.0, 1.0)

func stage() -> String:
	var to := game_to()
	if score[0] == to - 1 and score[1] == to - 1:
		return "universe point"
	if maxi(score[0], score[1]) == to - 1:
		return "game point"
	if score[0] + score[1] < OPENING_POINTS and stakes > 0.7:
		return "opening"
	return ""

func set_wind(speed: float, deg: float) -> void:
	wind_base = Vector3(cos(deg_to_rad(deg)), 0, sin(deg_to_rad(deg))) * speed
	wind = wind_base
	ThrowSolver.wind = wind_base


func say(text: String) -> void:
	events.append({"t": clock, "text": text})
	if _intro_pending and practice != "":
		pr_intro = text
		_intro_pending = false
	if events.size() > 60:
		events.pop_front()

func call_play(t: int, kind: String) -> void:
	if kind in PLAYS:
		play[t] = kind
		say("%s call: %s stack" % [names[t], kind] if kind != "iso" else "%s call: iso" % names[t])

func call_force(t: int, kind: String) -> void:
	if kind in FORCES or kind == "trap":
		force[t] = kind
		force_hold[t] = ""
		say("%s force %s" % [names[t], kind] if kind != "straight" else "%s straight up" % names[t])

const TRAP_FROM := 9.0
var force_hold: Array[String] = ["", ""]


func force_now(t: int) -> String:
	var f: String = force_hold[t] if force_hold[t] != "" else force[t]
	if f in ["forehand", "backhand"] and t != offence and holder != null and defence[t] != "zone" and not is_human(t):
		var side := fav_side(fav(t, holder))
		if side == f:
			return "backhand" if f == "forehand" else "forehand"
	return f


func _trap_check(t: int) -> void:
	force_hold[t] = ""
	if holder != null and absf(holder.pos.z) > Field.pitch_w - TRAP_FROM and force[t] != "straight":
		force_hold[t] = "trap"


func call_defence(t: int, kind: String) -> void:
	defence_call[t] = kind
	say("%s will play %s defence from the next pull" % [names[t], "zone" if kind == "zone" else "person-to-person"])

func in_red_zone() -> bool:
	var x: float = holder.pos.x if holder != null else disc.pos.x
	return Field.pitch_goal - x * dir[offence] < RED_ZONE

func call_offence(t: int, button: String) -> String:
	var ez := in_red_zone()
	var what: String = (EZ_CALLS if ez else CALLS).get(button, "")
	match what:
		"clear", "reset":
			run_set_play(t, what)
		"":
			return ""
		_:
			play[t] = what
			say("%s call: %s" % [names[t], (EZ_NAMES if ez else CALL_NAMES)[what]])
	return what

func call_defence_now(t: int, kind: String) -> void:
	var was := defence[t]
	defence[t] = kind
	defence_call[t] = ""
	say("%s: %s!" % [names[t], "Zone" if kind == "zone" else "Man"])
	if was != kind:
		_defence_roles(t)

func _defence_roles(t: int) -> void:
	if t == offence or phase not in [Phase.HOLD, Phase.PICKUP, Phase.FLIGHT]:
		return
	if defence[t] == "zone":
		var nearest: PlayerState = null
		for q: PlayerState in teams[t]:
			q.role = "zone"
			if holder != null and q.zone_role == "cup" and not q.benched \
					and (nearest == null or q.pos.distance_to(holder.pos) < nearest.pos.distance_to(holder.pos)):
				nearest = q
		if nearest != null and phase == Phase.HOLD:
			nearest.role = "mark"
	else:
		for q: PlayerState in teams[t]:
			q.role = "mark" if holder != null and phase == Phase.HOLD and q.mark == holder else "guard"
	if is_human(t) and phase == Phase.HOLD:
		_pick_human()

const GUESSES := ["forehand", "backhand", "hammer", "dump", "floater"]
const GUESS_PAST := 0.75
const GUESS_LOCK := 2.0
const STRAIGHT_OI_PAST := 0.75
var mark_guess := ""
var guess_lock := 0.0
var guess_last := ""


func guess_throw(kind: String) -> bool:
	if d_human() < 0 or acting_team() != d_human() or human == null or guess_lock > 0.0 or not kind in GUESSES:
		return false
	mark_guess = kind
	say("#%d reads the %s" % [human.number, kind])
	return true

func o_throw_of(r: ThrowSolver.Release, from: Vector3, to: PlayerState) -> String:
	var at := r.arrival
	if (at.x - from.x) * dir[offence] < 0.0 and Vector3(at.x - from.x, 0, at.z - from.z).length() < 15.0:
		return "dump"
	if r.floaty >= 0.3:
		return "floater"
	if r.kind in ["hammer", "blade", "scoober", "upside_down_backhand"]:
		return "hammer"
	if r.kind.contains("forehand"):
		return "forehand"
	if r.kind.contains("backhand"):
		return "backhand"
	var side := float(ThrowSolver.KINDS[r.kind][4]) if ThrowSolver.KINDS.has(r.kind) else 0.0
	return "forehand" if side > 0.0 else "backhand"

func _human_marking() -> bool:
	var m := _marker()
	return m != null and m == human and holder != null and m.pos.distance_to(holder.pos) < COUNT_RANGE

func _guess_bites() -> void:
	if mark_guess == "" or d_human() < 0 or not _human_marking():
		return
	mark_guess = ""
	guess_lock = GUESS_LOCK
	guess_last = "clawing"
	say("#%d bites on the fake, clawing the air" % human.number)

func _guess_blocks(r: ThrowSolver.Release, who: PlayerState, o_class: String, marking: bool, blockable: bool = true,
		straight: bool = false) -> bool:
	if mark_guess == "" or d_human() < 0:
		return false
	var g := mark_guess
	mark_guess = ""
	if not marking:
		guess_last = ""
		return false
	if g != o_class:
		guess_last = "wrong"
		say("#%d read the %s: wrong" % [human.number, g])
		return false
	if not blockable:
		guess_last = "with the force"
		say("#%d read the %s, but it goes with the force" % [human.number, g])
		return false
	if straight and r.inside_out and rng.randf() < STRAIGHT_OI_PAST:
		guess_last = "past"
		say("#%d read the %s, but it bends round her" % [human.number, g])
		return false
	var shaped := r.bounce > 0.0 or r.high > 0.0 or r.touch or r.kind.begins_with("high_") or r.kind.begins_with("low_")
	if shaped and rng.randf() < GUESS_PAST:
		guess_last = "past"
		say("#%d read the %s, but it gets past" % [human.number, g])
		return false
	var reach := minf(1.0, float(POSE_HAND[mark_pose_now()][mark_class(r)]))
	if rng.randf() >= reach:
		guess_last = "past"
		say("#%d read the %s, but %s" % [human.number, g, "it goes over her shoulder" if reach <= 0.0 else "it gets by her"])
		return false
	var foot := r.kind.begins_with("low_") or r.bounce > 0.0
	guess_last = "foot" if foot else "hand"
	stats.blocks += 1
	say("%s #%d read the %s: a %s block" % [names[1 - offence], human.number, g, guess_last])
	_highlight("Read it: a %s block" % guess_last, human, HL_HAND)
	_pstat(human, "blocks")
	_blocked(who)
	_turnover(Vector3(who.pos.x, 0, who.pos.z) + mark_side(), guess_last + " block")
	return true

func _blocked(who: PlayerState) -> void:
	if who != null and who.inner != null:
		who.inner.blocked()

func choose_mark(a: PlayerState) -> void:
	var me := human
	if me == null or a == null or a.team == me.team or a == me.mark:
		return
	var old := me.mark
	for q: PlayerState in teams[me.team]:
		if q != me and not q.benched and q.mark == a:
			q.mark = old
			_def_role(q)
	me.mark = a
	_def_role(me)
	say("#%d marks #%d" % [me.number, a.number])

func _def_role(q: PlayerState) -> void:
	if phase != Phase.HOLD or q.team == offence:
		return
	if _is_h(q) or defence[q.team] != "zone":
		q.role = "mark" if q.mark == holder else "guard"
	if q.role == "mark" and q.mark != holder:
		q.role = "guard"

func call_switch(t: int) -> void:
	var me := human
	if me == null or me.team != t:
		return
	var mate: PlayerState = null
	for q: PlayerState in teams[t]:
		if q != me and not q.benched and q.mark != null and (mate == null or q.pos.distance_to(me.pos) < mate.pos.distance_to(me.pos)):
			mate = q
	if mate != null:
		var m := me.mark
		me.mark = mate.mark
		mate.mark = m
		_def_role(me)
		_def_role(mate)
		say("Switch! #%d takes #%d" % [me.number, me.mark.number if me.mark else 0])
		return
	for a: PlayerState in teams[1 - t]:
		if not a.benched and a != me.mark:
			choose_mark(a)
			say("Switch!")
			return

func call_strike(t: int) -> void:
	strike_left[t] = STRIKE_TIME
	say("%s: Strike!" % names[t])

func call_no_break(t: int) -> void:
	no_break[t] = not no_break[t]
	say("%s: No break!" % names[t] if no_break[t] else "%s: the break is back on" % names[t])

func call_pick(t: int) -> bool:
	var me := human
	if me == null or me.team != t or offence == t:
		return false
	var blocker := false
	for tt in 2:
		for q: PlayerState in teams[tt]:
			if q != me and q != me.mark and not q.benched and q.pos.distance_to(me.pos) < PICK_NEAR:
				blocker = true
	if not blocker:
		say("No pick: nobody in #%d's way" % me.number)
		return false
	if phase == Phase.HOLD:
		pick_left = PICK_STOP
		say("Pick! Play stops; #%d catches up" % me.number)
	else:
		pick_pending = true
		say("Pick! Play stops at the catch")
	return true

func call_deep(t: int) -> void:
	if human == null or human.team != t:
		return
	deep_by[t] = null if deep_by[t] == human else human
	say("#%d: I've got deep!" % human.number if deep_by[t] != null else "#%d back on her mark" % human.number)
	if deep_by[t] != null:
		_shout(human, "I've got deep!")

const SHOUT_SHOW := 2.0
var shout := {}
var shouted := {}


func _shout(by: PlayerState, text: String) -> void:
	shout = {"text": text, "by": by, "t": clock}
	say("#%d: %s" % [by.number, text])

func _shout_once(by: PlayerState, text: String, team := false) -> void:
	var k := "%s#%s" % [text, ("t%d" % by.team) if team else str(by.get_instance_id())]
	if shouted.has(k):
		return
	shouted[k] = true
	_shout(by, text)


func shout_shown() -> Dictionary:
	if shout.is_empty() or clock - float(shout.t) > SHOUT_SHOW:
		return {}
	return shout

const POACH_FROM := 12.0
const POACH_OFF := 5.0
const POACH_SAG := 0.7
const NO_DEEP := 3.0
var poach := [false, false]
var no_deep := [false, false]


func call_poach(t: int) -> void:
	poach[t] = not poach[t]
	say("%s: Poach!" % names[t] if poach[t] else "%s: back on your marks" % names[t])

const POACH_AI_SHARE := 0.35
var poach_rng := RandomNumberGenerator.new()


func _ai_poach() -> void:
	for t in 2:
		if t == human_team or t == human_team2 or defence[t] != "person":
			continue
		poach[t] = (pickup_d[t] == "poach") if pickup and practice == "" else poach_rng.randf() < POACH_AI_SHARE


func call_no_deep(t: int) -> void:
	no_deep[t] = not no_deep[t]
	say("%s: No deep!" % names[t] if no_deep[t] else "%s: the deep is back on" % names[t])

func _calls_over() -> void:
	shouted = {}
	poach = [false, false]
	no_deep = [false, false]
	no_break = [false, false]
	deep_by = [null, null]
	strike_left = [0.0, 0.0]
	_ai_poach()
	pick_left = 0.0
	pick_pending = false
	mark_pose = ["", ""]
	help_call = {}


func pulling_team() -> int:
	return 1 - offence

var half_done := false
var first_puller := 0
var first_dirs: Array = [1, -1]


func half_at() -> int:
	return int(ceil(game_to() / 2.0))


func start_point(puller: int) -> void:
	if score[0] == 0 and score[1] == 0:
		half_done = false
		first_puller = puller
		first_dirs = [dir[0], dir[1]]
	human_kept = false
	from_pull = false
	_dive_end()
	if pull_task >= 0:
		WorkerThreadPool.wait_for_task_completion(pull_task)
		pull_task = -1
	pull_job = {}
	_pull_preview_drop()
	_calls_over()
	offence = 1 - puller
	point_pull = puller
	refresh_seats()
	for t in 2:
		if own_on() and is_human(t) and not multi():
			_own_slot_ident(t)
			if own_line != "both":
				say(("%s: you play this point (your %s line)" if own_plays(t) else "%s: your %s line rests this point")
						% [names[t], "O" if own_line == "o" else "D"])
	for t in 2:
		var team_self := 0.0
		for q: PlayerState in teams[t]:
			team_self += q.inner.self_energy / PLAYERS
		for q: PlayerState in teams[t]:
			q.inner.huddle(team_self)
			q.inner.new_point()
	for t in 2:
		if defence_call[t] != "":
			defence[t] = defence_call[t]
			defence_call[t] = ""
	if practice == "":
		var rt := 1 - puller
		if not is_human(rt):
			o_points[rt] += 1
			call_play(rt, "horizontal" if o_points[rt] % 2 == 0 else "vertical")
	if pickup and practice == "":
		_pickup_tactics()
	_ai_poach()
	holder = null
	receiver = null
	thrower = null
	is_pull = false
	rolling = false
	windup_by = null
	highlights = []
	point_start = clock
	point_throws = stats.throws
	point_turnovers = stats.turnovers
	for t in 2:
		var x := -Field.pitch_goal * dir[t]
		var on_n := 0
		for q: PlayerState in teams[t]:
			on_n += 0 if q.benched and pickup else 1
		var on_k := 0
		for i in PLAYERS:
			var p: PlayerState = teams[t][i]
			if p.benched and pickup:
				continue
			p.pos = Vector3(x, 0.0, -15.0 + 5.0 * i)
			if Field.small_pitch():
				var gap := minf(5.0, (2.0 * Field.pitch_w - 3.0) / maxf(on_n - 1, 1))
				p.pos.z = (on_k - (on_n - 1) * 0.5) * gap
			on_k += 1
			if t == puller:
				p.pos.x -= dir[t] * (PULL_BEHIND + _runup() if i == 3 else LINE_BACK)
			p.vel = Vector3.ZERO
			p.goal = p.pos
			p.role = "line"
			p.steer = Vector3.ZERO
			p.energy = 1.0
			p.legs = []
	for t in 2:
		for i in PLAYERS:
			teams[t][i].mark = teams[1 - t][i]
			teams[t][i].zone_role = ZONE_ROLES[i]
		if pickup:
			_pickup_zone_roles(t)
	disc = DiscFlight.State.new(teams[puller][3].pos + Vector3(0, 1, 0))
	set_phase(Phase.LINE_UP)
	three_cut.clear()
	_choose_pull()
	if pull_stands():
		teams[puller][3].pos = pull_from()
		teams[puller][3].goal = teams[puller][3].pos
	_pick_human()
	callable = {}
	call = {}
	pull_aiming = false
	pull_spot = Vector3.INF
	pull_aimed = Vector3.INF
	huddle_open = huddles and human_team >= 0 and practice == ""
	huddle_in = [false, false] as Array[bool]
	if pickup and human_team >= 0:
		pickup_tip = _pickup_tip(puller)
		_pk_last = stats.duplicate()
	breath_time = 0.0
	breaths_done = 0
	say("%s pull to %s.  %s %d, %s %d" % [names[puller], names[offence], names[0], score[0], names[1], score[1]])


func set_phase(p: Phase) -> void:
	phase = p
	phase_time = 0.0
	if p != Phase.HOLD:
		clear_preview()
		pending = null
		pending_to = null
		windup_left = 0.0


func _pick_human() -> void:
	if human_team < 0:
		human = null
		return
	if human != null:
		human.steer = Vector3.ZERO
	if multi():
		human = seat_player(cur_seat) if cur_seat >= 0 and seat_player(cur_seat) != null \
				and seat_player(cur_seat).team != offence else _step_human()
		return
	if own_on():
		var dt_h := d_human()
		human = own_of(dt_h) if dt_h >= 0 else null
		return
	var ht := d_human()
	if ht < 0:
		human_kept = false
	elif human_kept and human != null and human.team == ht and not human.benched:
		return
	human = null
	if ht < 0:
		return
	if phase == Phase.LINE_UP and pulling_team() == ht:
		human = teams[ht][3]
		return
	if holder != null and holder.team == offence:
		human = _marker()
		if human != null:
			return
	var best := 1e9
	for p: PlayerState in teams[ht]:
		if p.benched:
			continue
		var d := p.pos.distance_to(Vector3(disc.pos.x, 0, disc.pos.z))
		if d < best:
			best = d
			human = p


func switch_human() -> void:
	_pick_human()

func tab_switch() -> void:
	if multi():
		seat_switch(cur_seat, 1)
		return
	var t := acting_team()
	if t >= 0 and offence == t and not own_on() and cutter_seat == null:
		cycle_chosen(t)
		return
	if t >= 0 and offence != t and not own_on():
		var mates: Array = []
		for q: PlayerState in teams[t]:
			if not q.benched:
				mates.append(q)
		if not mates.is_empty():
			var i := mates.find(human)
			switch_to(mates[(i + 1) % mates.size()])
			return
	_pick_human()


func step(dt: float = DT) -> void:
	if multi() and cur_seat < 0:
		human = _step_human()
	if hlog_open.get("released", false) and phase == Phase.HOLD and holder != null and holder.team == int(hlog_open.team):
		_hlog_close("caught" if holder != hlog_open.get("by") else "back to the thrower")
	if pr_wait_start and not ttb:
		return
	if phase == Phase.OVER:
		if pickup and spirit_open:
			_spirit_walk(dt)
		return
	clock += dt
	ThrowSolver.for_thrower(holder if holder != null else (teams[pulling_team()][3] if phase == Phase.LINE_UP else null),
			practice == "throw")
	_calls_step()
	if not call.is_empty():
		return
	if not flip.is_empty() and flip.open:
		return
	if huddle_open:
		return
	if practice != "":
		session_time += dt / maxf(time_scale(), 0.05)
		session_rec[session_name()] = {"points": pr_score.hits, "time": session_time}
	if practice == "throw":
		_tp_walls(dt)
	if wind_base != Vector3.ZERO:
		var g := 1.0 + gust * (0.6 * sin(clock * 0.53) + 0.4 * sin(clock * 1.71 + 1.3))
		var turn := 0.15 * sin(clock * 0.31) + GUST_TURN * maxf(gust - GUST, 0.0) * (0.6 * sin(clock * 0.47 + 0.7) + 0.4 * sin(clock * 1.13 + 2.1))
		wind = wind_base.rotated(Vector3.UP, turn) * g
	ThrowSolver.wind = wind_base
	ThrowSolver.wind_tilt = wind_base
	for t in 2:
		strike_left[t] = maxf(0.0, strike_left[t] - dt)
	if pick_left > 0.0 and pick_left - dt <= 0.0 and stall_called >= 6:
		stall_called = 5
		stall = 5.0
	pick_left = maxf(0.0, pick_left - dt)
	if phase == Phase.HOLD and practice != "throw":
		_ai_mark_pose(dt)
		_help_calls(dt)
	guess_lock = maxf(0.0, guess_lock - dt)
	air_left = maxf(0.0, air_left - dt)
	if air_left <= 0.0:
		air_by = null
	var mp := moment_pressure()
	for t in 2:
		for q: PlayerState in teams[t]:
			var own := STALL_PRESSURE * maxf(stall - STALL_FELT, 0.0) / (10.0 - STALL_FELT) if q == holder else 0.0
			var calm := 0.0
			for o: PlayerState in teams[t]:
				if o != q and o.inner.nerves < 0.2 and o.pos.distance_to(q.pos) < Inner.CALM_NEAR:
					calm = maxf(calm, o.inner.self_energy)
			q.inner.calm_near = calm
			q.inner.update(dt, clampf(mp + own, 0.0, 1.0))
	phase_time += dt
	if ai_task >= 0 and (phase != Phase.HOLD or holder != ai_plan.get("holder")) and WorkerThreadPool.is_task_completed(ai_task):
		WorkerThreadPool.wait_for_task_completion(ai_task)
		ai_task = -1
		ai_plan = {}
	if set_left > 0.0:
		set_left -= dt
		if set_left <= 0.0:
			set_play = ""
	match phase:
		Phase.LINE_UP:
			if pull_aiming:
				phase_time = 0.0
				_pull_preview_step()
				_move_players(dt)
				return
			_pull_runup(dt)
			if windup_by == null and phase_time > PULL_AT - pull_windup():
				windup_by = teams[pulling_team()][3]
				windup_kind = pull_kind
				windups += 1
			if async_ai and pull_job.is_empty():
				pull_job = {"from": pull_from(), "target": _pull_target_now(), "kind": pull_kind,
						"opts": pull_opts}
				pull_task = WorkerThreadPool.add_task(_pull_solve.bind(pull_job))
			if phase_time > PULL_AT:
				if pull_task >= 0:
					if not WorkerThreadPool.is_task_completed(pull_task):
						phase_time = PULL_AT
						_move_players(dt)
						return
					WorkerThreadPool.wait_for_task_completion(pull_task)
					pull_task = -1
				_throw_pull()
		Phase.FLIGHT, Phase.PULL:
			_fly(dt)
		Phase.PICKUP:
			_pickup(dt)
		Phase.DEAD:
			_dead_step(dt)
			return
		Phase.HOLD:
			_hold(dt)
		Phase.GOAL:
			if practice == "throw":
				if holder != null:
					disc.pos = holder.pos + Vector3(0, 1.0, 0)
				elif not tp_in and disc.pos.y > 0.0:
					disc.vel += DiscFlight.G * dt
					disc.pos += disc.vel * dt
					disc.pos.y = maxf(disc.pos.y, 0.0)
				if (phase_time > TP_WAIT and not pr_hold) or pr_go:
					practice_reset()
					return
			if practice != "" and ((not pr_hold and phase_time > (maxf(TP_WAIT, PR_PAUSE * 0.8)
					if practice in ["defence_drill", "mark_drill"] else PR_PAUSE)) or pr_go):
				practice_reset()
				return
			if phase_time > GOAL_PAUSE and practice == "":
				if score[0] >= game_to() or score[1] >= game_to():
					set_phase(Phase.OVER)
					var w := 0 if score[0] > score[1] else 1
					say("%s win %d-%d" % [names[w], score[w], score[1 - w]])
					if pickup:
						_spirit_start()
					return
				if pickup:
					_pickup_rotate()
				if not half_done and maxi(score[0], score[1]) >= half_at():
					half_done = true
					say("Half time: %d-%d" % [score[0], score[1]])
					dir[0] = -int(first_dirs[0])
					dir[1] = -int(first_dirs[1])
					start_point(1 - first_puller)
					return
				dir[0] = -dir[0]
				dir[1] = -dir[1]
				start_point(offence)
				return
	_move_players(dt)
	_give_way(dt)

func _throw_pull() -> void:
	var puller: PlayerState = teams[pulling_team()][3]
	puller.pos = pull_from()
	if pull_job.has("r"):
		release = pull_job.r
	else:
		release = _pull_release(puller.pos, _pull_target_now(), pull_kind, pull_opts)
	pull_job = {}
	release.path = DiscFlight.simulate(release.state, ThrowSolver.SOLVE_DT, 0.0, 12.0, wind)
	release.arrival = release.path[-1][1]
	_release(puller, release, null)
	is_pull = true
	from_pull = true
	stats.pulls += 1
	stats["pull_%s%d" % [pull_style if pull_kind in ThrowSolver.PULLS else "other", pulling_team()]] = \
			stats.get("pull_%s%d" % [pull_style if pull_kind in ThrowSolver.PULLS else "other", pulling_team()], 0) + 1
	set_phase(Phase.PULL)
	for p: PlayerState in teams[pulling_team()]:
		p.role = "cover"
	var line := 0.0
	var n_line := 0
	for p: PlayerState in teams[offence]:
		p.role = "wait"
		if not p.benched:
			line += p.pos.x
			n_line += 1
	pull_line0 = line / maxf(n_line, 1)
	_receiver_for_pull()


var pull_task := -1
const RUN_UP := 4.5
const RUN_UP_SHORT := 2.0
var pull_line0 := 0.0
const PULL_TAPS_T := 0.9
const PULL_STANDS := ["pull_forehand", "forehand", "hammer", "scoober", "blade"]
var pull_job := {}

const PULL_SET_NEAR := 4.0
const PULL_SET_MAX := 5.0
var from_pull := false

func _d_set() -> bool:
	var d: int = dir[offence]
	for e: PlayerState in teams[1 - offence]:
		if e.benched:
			continue
		var at: Vector3
		if e.role == "mark" or (e.mark == holder and e.role != "zone"):
			at = holder.pos
		elif e.role == "zone":
			at = zone_spot(e, holder.pos, d)
		elif e.mark != null:
			at = e.mark.pos
		else:
			continue
		if Vector2(e.pos.x - at.x, e.pos.z - at.z).length() > PULL_SET_NEAR + (DISC_SPACE if at == holder.pos else 0.0):
			return false
	return true

const PULL_YAW := 12.0
const PULL_LIFT := 4.0
const PULL_ROLL_LIFT := 2.0
func _pull_target() -> Vector3:
	var d: int = dir[pulling_team()]
	var from := pull_from()
	var yaw := deg_to_rad(rng.randf_range(-PULL_YAW, PULL_YAW))
	var dist: float
	if Field.small_pitch():
		pull_opts.erase("roll")
		dist = PULL_BEHIND + Field.pitch_goal + rng.randf_range(0.0, Field.pitch_goal - 2.0)
	elif pull_opts.get("roll", false):
		dist = rng.randf_range(ROLL_LAND[0], ROLL_LAND[1])
		pull_opts["lift"] = rng.randf_range(-PULL_ROLL_LIFT, PULL_ROLL_LIFT)
	else:
		var near := Field.pitch_goal - (24.0 if DiscFlight.rigid else 24.0)
		var far := Field.pitch_goal - (14.0 if DiscFlight.rigid else 6.0)
		dist = rng.randf_range(near, far) + Field.pitch_goal + PULL_BEHIND
		if pull_kind in ThrowSolver.PULLS:
			pull_opts["lift"] = rng.randf_range(-PULL_LIFT, PULL_LIFT)
	var to := from + Vector3(d * cos(yaw), 0.0, sin(yaw)) * dist
	to.z = clampf(to.z, -Field.pitch_w + 4.0, Field.pitch_w - 4.0)
	return Vector3(to.x, 0.0, to.z)


func _pull_solve(job: Dictionary) -> void:
	job["r"] = _pull_release(job.from, job.target, job.get("kind", "pull"), job.get("opts", {}))

const PULL_FOREHAND := 0.2
const PULL_OI_SHARE := 0.1
const PULL_RUNUP := 8.0
const PULL_BEHIND := 0.4
const PULL_RUN_T := 1.6
const LINE_BACK := 4.0
const TEAM_RUN_T := 1.3
const PULL_AT := 2.5
const PICKUP_ODD_PULL := 0.15
const PICKUP_FOREHAND := 0.3
const ODD_PULLS := [["backhand", {}], ["forehand", {}], ["hammer", {}], ["blade", {}], ["scoober", {}],
		["high_backhand", {}], ["backhand", {"floaty": 1.0}], ["forehand", {"floaty": 0.6}]]
var pull_kind := "pull"
var pull_opts := {}
var pull_rng := RandomNumberGenerator.new()
var pose_rng := RandomNumberGenerator.new()
const PULL_STYLES := ["distance", "roll"]
const PULL_STYLE_NAMES := {"distance": "Distance pull", "roll": "Rolling pull"}
const PULL_ROLL_SHARE := 0.1
const PULL_ROLL_HEAD := 0.4
const PULL_HEADWIND := 4.0
var pull_style := "distance"
var pull_pref := "distance"

func _choose_pull() -> void:
	pull_kind = "pull"
	pull_opts = {}
	pull_style = "distance"
	var odd := pull_rng.randf()
	var fh := pull_rng.randf()
	var pick := pull_rng.randi_range(0, ODD_PULLS.size() - 1)
	var head := -wind_base.dot(Vector3(dir[pulling_team()], 0, 0))
	var roll_k := PULL_ROLL_HEAD if head >= PULL_HEADWIND else PULL_ROLL_SHARE
	if pickup and odd < PICKUP_ODD_PULL:
		pull_kind = ODD_PULLS[pick][0]
		pull_opts = (ODD_PULLS[pick][1] as Dictionary).duplicate()
	elif pull_rng.randf() < roll_k:
		_set_pull("roll")
	elif fh < (PICKUP_FOREHAND if pickup else PULL_FOREHAND):
		pull_kind = "pull_forehand"
	elif pull_rng.randf() < PULL_OI_SHARE:
		pull_opts = {"io": true}

func _set_pull(style: String) -> void:
	pull_style = style
	pull_kind = "pull"
	pull_opts = {}
	if style == "roll":
		pull_kind = _roll_kind()
		pull_opts = {"roll": true}
	if phase == Phase.LINE_UP:
		var pp: PlayerState = teams[pulling_team()][3]
		var d0: int = dir[pulling_team()]
		pp.pos = pull_from() if pull_stands() else Vector3(-(Field.pitch_goal + PULL_BEHIND + _runup()) * d0, 0.0, pp.pos.z)
		pp.goal = pp.pos

const ROLL_FH_WIND := 2.5


func _roll_kind() -> String:
	var t := pulling_team()
	var right := Vector3(dir[t], 0, 0).cross(Vector3.UP)
	var hand: float = teams[t][3].hand()
	return "pull_forehand" if wind_base.dot(right) * hand >= ROLL_FH_WIND else "pull"

var pull_preview_task := -1
var pull_preview_job := {}
var pull_preview_next := {}


func _show_pull_preview(job: Dictionary) -> void:
	var r: ThrowSolver.Release = job.r
	preview_path = PackedVector3Array()
	for e in DiscFlight.simulate(r.state, DT, 0.0, 12.0, wind):
		preview_path.append(e[1])
	previews += 1

func _pull_preview_step() -> void:
	if pull_preview_task < 0 or not WorkerThreadPool.is_task_completed(pull_preview_task):
		return
	WorkerThreadPool.wait_for_task_completion(pull_preview_task)
	pull_preview_task = -1
	if pull_aiming:
		_show_pull_preview(pull_preview_job)
	pull_preview_job = {}
	if not pull_preview_next.is_empty() and pull_aiming:
		pull_preview_job = pull_preview_next
		pull_preview_next = {}
		pull_preview_task = WorkerThreadPool.add_task(_pull_solve.bind(pull_preview_job))

func _pull_preview_drop() -> void:
	if pull_preview_task >= 0:
		WorkerThreadPool.wait_for_task_completion(pull_preview_task)
		pull_preview_task = -1
	pull_preview_job = {}
	pull_preview_next = {}

func finish_tasks() -> void:
	ttb_stop()
	_pull_preview_drop()
	if pull_task >= 0:
		WorkerThreadPool.wait_for_task_completion(pull_task)
		pull_task = -1
	if ai_task >= 0:
		WorkerThreadPool.wait_for_task_completion(ai_task)
		ai_task = -1


func _pull_release(from: Vector3, target: Vector3, kind: String, opts: Dictionary) -> ThrowSolver.Release:
	if kind in ThrowSolver.PULLS:
		var r := ThrowSolver.solve_pull(from, target, "backhand" if kind == "pull" else "forehand",
				opts.get("io", false), float(opts.get("more", 0.0)), opts.get("roll", false), float(opts.get("lift", 0.0)))
		r.kind = kind
		return r
	var o := opts.duplicate()
	o["no_force"] = true
	return _user_release(from, target, kind, o)

func pull_windup() -> float:
	if pull_kind in ThrowSolver.PULLS:
		return float(WINDUP.pull)
	var w := float(WINDUP.get(pull_kind, 0.4))
	return w * HUCK_WINDUP if pull_kind in ["backhand", "forehand"] else w

func pull_from() -> Vector3:
	var t := pulling_team()
	return Vector3(-(Field.pitch_goal + PULL_BEHIND) * dir[t], 0.0, teams[t][3].pos.z)

func _pull_runup(_dt: float) -> void:
	var t := pulling_team()
	var d: int = dir[t]
	var line := -Field.pitch_goal * d
	if pull_aiming:
		return
	var p: PlayerState = teams[t][3]
	if pull_stands():
		p.pos = pull_from()
		p.vel = Vector3.ZERO
		p.goal = p.pos
		return
	var dur := PULL_RUN_T + pull_windup()
	var t0 := PULL_AT - dur
	var start := Vector3(-(Field.pitch_goal + PULL_BEHIND + _runup()) * d, 0.0, p.pos.z)
	var end := pull_from()
	var u := clampf((phase_time - t0) / dur, 0.0, 1.0)
	p.pos = start.lerp(end, u * u * (3.0 - 2.0 * u))
	p.vel = (end - start) * (6.0 * u * (1.0 - u) / dur)
	p.goal = end

func _pull_lineup_goal(q: PlayerState) -> void:
	if q == teams[pulling_team()][3] or pull_aiming or phase_time < PULL_AT - TEAM_RUN_T:
		return
	var d: int = dir[q.team]
	q.goal = Vector3((-Field.pitch_goal + 6.0) * d, 0.0, q.pos.z)
	q.sprint = true

func pull_stands() -> bool:
	return pull_kind in PULL_STANDS

func _runup() -> float:
	return minf(PULL_RUNUP, Field.pitch_l - Field.pitch_goal - PULL_BEHIND - 0.5)

func pull_running() -> bool:
	return phase == Phase.LINE_UP and not pull_aiming and phase_time >= PULL_AT - PULL_RUN_T - pull_windup()

func pull_heading() -> Vector3:
	var from: Vector3 = pull_from()
	var to: Vector3 = pull_job.target if pull_job.has("target") else (pull_spot if pull_spot != Vector3.INF else Vector3.INF)
	if to == Vector3.INF or Vector2(to.x - from.x, to.z - from.z).length() < 1.0:
		return Vector3(dir[pulling_team()], 0, 0)
	return Vector3(to.x - from.x, 0, to.z - from.z).normalized()

func pull_choose(step: int, style := "") -> bool:
	if not pull_aiming or phase != Phase.LINE_UP:
		return false
	if style != "":
		pull_style = style
	else:
		pull_style = PULL_STYLES[posmod(PULL_STYLES.find(pull_style) + step, PULL_STYLES.size())]
	if pull_self and pull_spot != Vector3.INF:
		_ask_pull_preview()
	return true

func _open_pull_menu() -> void:
	pull_aiming = true
	pull_spot = Vector3.INF
	pull_style = pull_pref
	if pull_self:
		var d: int = dir[pulling_team()]
		pull_spot = pull_clamp(pull_from() + Vector3(d * PULL_SELF_AT, 0, -pull_from().z * 0.5))
		_ask_pull_preview()
		say(("%s's pull" % names[pulling_team()] if two_players() else "Your pull") + ": aim it (left stick), distance or rolling (D-pad), A pulls")
		return
	say(("%s's pull" % names[pulling_team()] if two_players() else "Your pull") + ": distance or rolling?")

var pull_self := false
var pull_aimed := Vector3.INF
const PULL_SELF_AT := 42.0
const PULL_AIM_SPEED := 14.0
var _pull_preview_at := Vector3.INF


func aim_pull(move: Vector3) -> void:
	if not pull_self or not pull_aiming or pull_spot == Vector3.INF:
		return
	pull_spot = pull_clamp(pull_spot + move)
	if _pull_preview_at == Vector3.INF or pull_spot.distance_to(_pull_preview_at) > 0.75:
		_ask_pull_preview()


func _pull_target_now() -> Vector3:
	return pull_aimed if pull_aimed != Vector3.INF else _pull_target()

func _ask_pull_preview() -> void:
	_pull_preview_at = pull_spot
	var kind := _roll_kind() if pull_style == "roll" else "pull"
	var job := {"from": pull_from(), "target": pull_spot, "kind": kind, "opts": {"roll": true} if pull_style == "roll" else {}}
	if pull_preview_task < 0:
		pull_preview_job = job
		pull_preview_task = WorkerThreadPool.add_task(_pull_solve.bind(job))
	else:
		pull_preview_next = job


func _receiver_for_pull() -> void:
	var land := Vector3(release.arrival.x, 0, release.arrival.z)
	var best := 1e9
	for p: PlayerState in teams[offence]:
		if multi() and _hum.has(p) and teams[offence].any(func(q: PlayerState) -> bool: return not q.benched and not _hum.has(q)):
			continue
		var dd := p.pos.distance_to(land)
		if dd < best:
			best = dd
			receiver = p
	receiver.role = "receive"
	receiver.goal = Field.restart_point(land)

const LEARN_N := 12
const LEARN_FULL := 3.0
const LEARN_POSE := 0.6
const LEARN_TIGHT := 0.6
const LEARN_DEEP := 3.0
const LEARN_JUMP := 2.0
const LEARN_REACT := 0.5
const LEARN_MARK := 0.8
const LEARN_DUMP := 0.6
const LEARN_CHEAT := 2.5
const LEARN_CUP := 0.35
const MIX_COST := 0.4
var learned: Array = [[], []]

func _play_tags(kind: String, from: Vector3, to: Vector3, d: int, long: bool, brk: bool) -> Array:
	var tags: Array = []
	var gain := (to.x - from.x) * d
	var across := absf(to.z - from.z)
	if kind in ["hammer", "scoober", "blade", "upside_down_backhand"]:
		tags.append("overhead")
	if long:
		tags.append("huck")
	elif gain < -1.0:
		tags.append("dump")
	elif gain < 4.0 and across > 6.0:
		tags.append("swing")
	else:
		tags.append("forward")
	if brk:
		tags.append("break")
	return tags


func _learn(p: PlayerState, r: ThrowSolver.Release, to: PlayerState = null) -> void:
	if is_pull or practice != "" and practice != "offence" and practice != "defence":
		return
	var mem: Array = learned[1 - offence]
	var flat_len := Vector2(r.arrival.x - p.pos.x, r.arrival.z - p.pos.z).length()
	var tags := _play_tags(r.kind, p.pos, r.arrival, dir[offence], (flat_len >= HUCK_BAND) if huck_tag_now else last_band.ends_with("long"), last_break)
	_fav_learn(p, r, flat_len)
	if to != null and play[offence] == "vertical" and _others().find(to) == 1:
		var run := to.vel.x * dir[offence]
		var past := (r.arrival.x - to.pos.x) * dir[offence]
		var deep_one := run > 1.0 or (run >= -1.0 and past > FRONT_DEEP_PAST)
		tags.append("front_deep" if deep_one else "front_under")
	mem.append(tags)
	while mem.size() > LEARN_N:
		mem.pop_front()
	var who: Array = learned_to[1 - offence]
	who.append(to)
	while who.size() > LEARN_N:
		who.pop_front()

const FRONT_DEEP_PAST := 3.0
const FRONT_AFTER := 2.0
var learned_to: Array = [[], []]

func learned_count(t: int, k: String) -> int:
	var n := 0
	for tags: Array in learned[t]:
		if k in tags:
			n += 1
	return n

func hot(a: PlayerState) -> float:
	if a == null:
		return 0.0
	var n := 0
	var who: Array = learned_to[1 - a.team]
	for q in who:
		if q == a:
			n += 1
	return minf(float(n) / float(LEARN_N) * LEARN_FULL, 1.0)

func front_k(t: int) -> float:
	var k := minf(float(learned_count(t, "front_under")) / FRONT_AFTER, 1.0)
	return maxf(0.0, k - leaning(t, "front_deep"))

func learned_share(t: int, k: String) -> float:
	var n := 0
	for tags: Array in learned[t]:
		if k in tags:
			n += 1
	return float(n) / float(LEARN_N)

func leaning(t: int, k: String) -> float:
	return minf(learned_share(t, k) * LEARN_FULL, 1.0)


const HUCK_BAND := 30.0
var huck_tag_now := OS.get_environment("ULT_HUCK_NOW") != ""

const FAV_N := 8
const FAV_MIN := 2
const FAV_FULL := 4.0
const FAV_HUCK := 25.0
const FAV_FORCE_AT := 0.5
const FAV_HAND := 1.5
const FAV_AREA := 15.0
const FAV_SHIFT := 4.0
const FAV_HELP := 2.0
var fav_mem: Array = [{}, {}]
var fav_n := 0
var fav_on := OS.get_environment("ULT_NO_FAV") == ""
var hand_dbg := false
var ring_dbg := false
var ring_n := [0, 0, 0]
var fav_told: Array = [{}, {}]
var _fav_cache: Array = [{}, {}]
var _fav_cache_n := -1

static func fav_key(kind: String, oi_bend: bool, io_bend: bool, long: bool) -> String:
	var k := kind.trim_prefix("low_").trim_prefix("high_").replace("_", " ")
	if k == "pull forehand":
		k = "forehand"
	return ("outside-in " if oi_bend else ("inside-out " if io_bend else "")) + k + (" huck" if long else "")


func _fav_learn(p: PlayerState, r: ThrowSolver.Release, flat_len: float) -> void:
	var t := 1 - offence
	var d: int = dir[offence]
	var fh := (Vector3(d, 0, 0).cross(Vector3.UP) * p.hand()).z
	var key := fav_key(r.kind, r.inside_out, r.outside_in and r.kind != "hammer", flat_len >= FAV_HUCK)
	var mem: Array = fav_mem[t].get(_fav_who(p), [])
	mem.append([key, Vector2((r.arrival.x - p.pos.x) * d, (r.arrival.z - p.pos.z) * fh)])
	while mem.size() > FAV_N:
		mem.pop_front()
	fav_mem[t][_fav_who(p)] = mem
	fav_n += 1
	var fv := fav(t, p)
	if not fv.is_empty() and float(fv.lean) >= FAV_FORCE_AT and fav_told[t].get(p, "") != fv.key and not is_human(t):
		fav_told[t][p] = fv.key
		var side := fav_side(fv)
		say("%s have read #%d's %s%s" % [names[t], p.number, fv.key,
				(": forcing her %s" % ("backhand" if side == "forehand" else "forehand")) if side != "" and defence[t] != "zone"
				and force[t] == side else ""])

func _fav_who(p: PlayerState) -> Variant:
	return p.team if is_human(p.team) and not pickup and practice == "" else p

func fav(t: int, p: PlayerState) -> Dictionary:
	if p == null or not fav_on or not fav_mem[t].has(_fav_who(p)):
		return {}
	var main := OS.get_thread_caller_id() == OS.get_main_thread_id()
	if main and _fav_cache_n != fav_n:
		_fav_cache = [{}, {}]
		_fav_cache_n = fav_n
	if main and _fav_cache[t].has(p):
		return _fav_cache[t][p]
	var mem: Array = fav_mem[t][_fav_who(p)]
	var n := {}
	var best := ""
	for e: Array in mem:
		n[e[0]] = int(n.get(e[0], 0)) + 1
		if best == "" or int(n[e[0]]) > int(n[best]):
			best = e[0]
	var out := {}
	if best != "" and int(n[best]) >= FAV_MIN:
		var sum := Vector2.ZERO
		for e: Array in mem:
			if e[0] == best:
				sum += e[1]
		sum /= float(n[best])
		out = {"key": best, "lean": minf(float(n[best]) / FAV_FULL, 1.0), "fwd": sum.x, "across": sum.y}
	if main:
		_fav_cache[t][p] = out
	return out

func fav_side(fv: Dictionary) -> String:
	if fv.is_empty() or float(fv.lean) < FAV_FORCE_AT:
		return ""
	var k := String(fv.key)
	if k.contains("lefty") or k.contains("upside down"):
		return "backhand"
	if k.contains("forehand"):
		return "forehand"
	if k.contains("backhand"):
		return "backhand"
	return ""

func _fav_thrower() -> PlayerState:
	if phase == Phase.HOLD and holder != null:
		return holder
	if phase == Phase.FLIGHT and not is_pull and receiver != null and receiver.team == offence and release != null \
			and Vector2(release.arrival.x - release.state.pos.x, release.arrival.z - release.state.pos.z).length() < FAV_HUCK:
		return receiver
	return null

func fav_spot(t: int) -> Vector3:
	var th := _fav_thrower()
	if th == null or is_human(t) or t == offence:
		return Vector3.INF
	var fv := fav(t, th)
	if fv.is_empty():
		return Vector3.INF
	var base := th.pos if th == holder else Vector3(release.arrival.x, 0, release.arrival.z)
	var fh := (Vector3(dir[offence], 0, 0).cross(Vector3.UP) * th.hand()).z
	return Vector3(clampf(base.x + dir[offence] * float(fv.fwd), -Field.pitch_l, Field.pitch_l), 0,
			clampf(base.z + fh * float(fv.across), -Field.pitch_w, Field.pitch_w))


var fav_help: Array = [null, null]
var fav_help_for: Array = ["", ""]

func _fav_lean(p: PlayerState, spot: Vector3, near: Vector3) -> Vector3:
	var at := fav_spot(p.team)
	if at == Vector3.INF:
		return spot
	var th := _fav_thrower()
	var fv := fav(p.team, th)
	var to := Vector3(at.x - spot.x, 0, at.z - spot.z)
	var poss := "%d|%d|%d|%d" % [offence, score[0] + score[1], int(stats.turnovers), int(stats.pulls)]
	if fav_help_for[p.team] != poss or fav_help[p.team] == null or (fav_help[p.team] as PlayerState).role == "mark" \
			or (fav_help[p.team] as PlayerState).benched:
		var help: PlayerState = null
		var d: int = dir[offence]
		for q: PlayerState in teams[p.team]:
			if q.benched or q.role == "mark" or _is_h(q):
				continue
			if help == null or q.pos.x * d > help.pos.x * d:
				help = q
		fav_help[p.team] = help
		fav_help_for[p.team] = poss
	if fav_help[p.team] == p:
		p.sprint = p.sprint or to.length() > 3.0
		return spot + to * minf(FAV_HELP * float(fv.lean), 1.0)
	var dn := Vector2(near.x - at.x, near.z - at.z).length()
	if dn > FAV_AREA:
		return spot
	var mv := minf(FAV_SHIFT * float(fv.lean) * (1.0 - dn / FAV_AREA), to.length() * 0.5)
	return spot + (to.normalized() * mv if to.length() > 0.01 else Vector3.ZERO)


func _release(p: PlayerState, r: ThrowSolver.Release, to: PlayerState) -> void:
	_deflect_clear()
	_learn(p, r, to)
	if stack_dbg_on and to != null and not is_pull and to.team == offence:
		var oth := _others()
		var cf: Array = _cut_from.get(to, [-1, false, -99.0, ""])
		stack_dbg.append({"at": "release", "play": play[offence], "defence": defence[1 - offence], "k_now": oth.find(to),
				"role": to.role, "k_cut": cf[0], "deep": cf[1], "since": clock - float(cf[2]),
				"gain": (r.arrival.x - p.pos.x) * dir[offence], "n": oth.size(), "front_fronted": _fronted(oth),
				"three": three_cut.has(to), "legs_left": to.legs.size()})
	if not hlog_open.is_empty() and hlog_open.get("by") == p:
		hlog_open["released"] = true
		hlog_open["clock"] = clock
	_layouts_at_release = layouts
	up_by = _marker() if holder != null else null
	for t in 2:
		up_called[t] = false
		for q: PlayerState in teams[t]:
			q.knew_at = -1.0
	if d_human() >= 0 and clock - up_pressed < UP_EARLY:
		up_called[d_human()] = true
	disc = r.state.copy()
	disc.time = 0.0
	thrower = p
	receiver = to
	holder = null
	jumped = []
	attacking = []
	last_in = Vector3(disc.pos.x, 0, disc.pos.z)
	recv_closest = 1e9
	recv_closest_at = [0.0, 0.0, 0.0, 0.0]
	set_judged = false
	_draw_estimates(r)
	aim_spot = Vector3(r.arrival.x, 0, r.arrival.z)
	stall = 0.0
	stall_called = 0
	_count_by = null
	_infraction = ""

func lane_open(from: Vector3, to: Vector3, w: float, cup_only: bool = false) -> bool:
	var v := Vector3(to.x - from.x, 0, to.z - from.z)
	var n := v.length()
	if n < 0.1:
		return true
	v /= n
	var zone := defence[1 - offence] == "zone"
	for q: PlayerState in teams[1 - offence]:
		if q.role == "mark" or (cup_only and (q.zone_role != "cup" or q.benched)):
			continue
		var s := ZONE_LANE_FROM if zone else LANE_FROM
		var late := float(tune.react) + blind_late(q, from)
		while s <= minf(LANE_TO, n - (2.0 if cup_only else 5.0)):
			var t := w + s / LANE_SPEED
			var reach := q.speed * maxf(t - late, 0.0) + float(tune.def_reach)
			if q.pos.distance_to(from + v * s) <= reach:
				return false
			s += 1.0
	return true

func path_open(from: Vector3, r: ThrowSolver.Release, w: float) -> bool:
	var target := Vector3(r.arrival.x, 0, r.arrival.z).distance_to(Vector3(from.x, 0, from.z))
	for e in r.path:
		var q: Vector3 = e[1]
		var out := Vector3(q.x - from.x, 0, q.z - from.z).length()
		if out < LANE_FROM or q.y > CATCH_TOP:
			continue
		if out > target - 3.0:
			break
		var t: float = w + e[0]
		for d: PlayerState in teams[1 - offence]:
			if d.role == "mark":
				continue
			var reach := d.speed * maxf(t - float(tune.react) - blind_late(d, from), 0.0) + float(tune.def_reach)
			if Vector3(d.pos.x - q.x, 0, d.pos.z - q.z).length() <= reach:
				return false
	return true

func user_throw(target: Vector3, kind: String, inside_out: bool = false, huck: bool = false, touch: bool = false) -> bool:
	return user_throw_opts(target, kind, {"io": inside_out, "huck": huck, "touch": touch})

func user_throw_opts(target: Vector3, kind: String, opts: Dictionary) -> bool:
	if pr_dialog_on() and not cs_throwing:
		return false
	if pull_aiming and acting_team() >= 0 and pulling_team() == acting_team():
		return false
	if phase != Phase.HOLD or offence != acting_team() or holder == null or windup_left > 0.0 or pick_left > 0.0 \
			or ai_holds():
		return false
	var look_only: bool = opts.get("preview", false) or (practice == "throw" and tp_basket() and (tp_preview or ttb))
	var asked := [target, kind, opts.duplicate()]
	if ttb and look_only and not ttb_ready():
		return true
	if opts.get("low", false) and kind in ["backhand", "forehand"]:
		var rt := Vector3(dir[offence], 0, 0).cross(Vector3.UP)
		if not look_only:
			pivot = (rt * (1.0 if kind == "forehand" else -1.0) * holder.hand() + Vector3(dir[offence] * 0.3, 0, 0)).normalized()
		kind = "low_" + kind
	if opts.get("fake_first", false) and not look_only:
		var later := opts.duplicate()
		later.erase("fake_first")
		fake_then = [target, kind, later]
		var side := float(ThrowSolver.KINDS[kind][4]) * holder.hand() if ThrowSolver.KINDS.has(kind) else 0.0
		_fake("the other way", -signf(side) if side != 0.0 else 1.0)
		return true
	faking = 0.0
	fake_then = []
	var to: PlayerState = opts.get("to", null)
	var mate := to != null and to.team == offence and to != holder
	var space: bool = opts.get("space", false)
	var stick_at := target
	if mate and not space:
		target = lead_for(to, kind, opts)
	var r := _user_release(holder.pos, target, kind, opts)
	var lead_cut := false
	if mate and not space and not look_only and _other_throw(r, opts):
		for f in LEAD_CUTS:
			var t2: Vector3 = to.pos.lerp(target, f)
			var r2 := _user_release(holder.pos, t2, kind, opts)
			if not _other_throw(r2, opts):
				r = r2
				target = t2
				lead_cut = true
				break
	if mate and not space and not lead_cut and not _meet(r, to, windup_of(kind)):
		var again := _lead_at(to, windup_of(kind) + r.flight_time)
		if again.distance_to(Vector3(r.arrival.x, 0, r.arrival.z)) > 0.5:
			r = _user_release(holder.pos, again, kind, opts)
			target = again
			_meet(r, to, windup_of(kind))
	if look_only:
		if opts.get("basket", false) and practice == "throw" and tp_basket():
			_into_basket(r)
		preview_path = PackedVector3Array()
		for e in DiscFlight.simulate(r.state, DT, 0.0, 12.0, wind):
			preview_path.append(e[1])
			if practice == "throw" and _tp_in_basket(e[1]):
				break
		previews += 1
		last_preview = asked
		return true
	if practice == "throw" and tp_basket():
		basket_locked = opts.get("basket", false)
		if basket_locked:
			_into_basket(r)
		_start_throw(r, null)
		return true
	human_threw = true
	free_throw = not mate
	aimed_at = null
	_hlog_start(asked, target, r, stick_at, lead_cut)
	if not mate:
		var at := _nearest(offence, target, holder)
		if at != null and Vector3(at.pos.x - target.x, 0, at.pos.z - target.z).length() < AIM_AT:
			aimed_at = at
			to = at
			mate = true
	_start_throw(r, to if mate else _best_receiver(r, holder))
	return true

var human_log: Array = []
var hlog_open := {}
var hlog_n := 0
const HLOG_MAX := 400

const LEAD_CUTS := [0.6, 0.3, 0.0]


func _other_throw(r: ThrowSolver.Release, opts: Dictionary) -> bool:
	return (r.huck and not opts.get("huck", false)) or r.power or not r.reachable


func _hlog_start(asked: Array, target: Vector3, r: ThrowSolver.Release, stick_at := Vector3.INF, lead_cut := false) -> void:
	if not hlog_open.is_empty():
		_hlog_close("not released")
	var o: Dictionary = asked[2]
	var notes: Array = []
	var ak: String = asked[1]
	var want_k := ("low_" + ak) if o.get("low", false) and ak in ["backhand", "forehand"] else ak
	if r.kind != want_k:
		notes.append("kind %s -> %s" % [want_k, r.kind])
	for f: String in ["bounce", "floaty", "high"]:
		var a := float(o.get(f, 0.0))
		var got := float(r.get(f))
		if a > 0.05 and got < a - 0.05:
			notes.append("%s %.2f -> %.2f" % [f, a, got])
	if o.get("io", false) and not r.inside_out:
		notes.append("outside-in (RB) lost")
	if o.get("oi", false) and not r.outside_in and r.kind != "hammer":
		notes.append("inside-out (LB) lost")
	if o.get("touch", false) and not r.touch:
		notes.append("touch lost")
	if r.huck and not o.get("huck", false):
		notes.append("made a huck")
	if r.power:
		notes.append("power grip")
	if not r.reachable:
		notes.append("out of reach: falls short")
	var flat_t := Vector3(target.x, 0, target.z)
	var off := Vector3(r.arrival.x, 0, r.arrival.z).distance_to(flat_t)
	if off > 1.5:
		notes.append("lands %.1f m from its target" % off)
	if lead_cut:
		notes.append("lead cut back to where this throw reaches")
	var aim_d := Vector3(stick_at.x - holder.pos.x, 0, stick_at.z - holder.pos.z).length() if stick_at != Vector3.INF else -1.0
	var led_d := Vector3(target.x - holder.pos.x, 0, target.z - holder.pos.z).length()
	var shape: Array = []
	for f: String in ["bounce", "floaty", "high", "more", "hook", "arc", "roll"]:
		if float(o.get(f, 0.0)) > 0.0:
			shape.append("%s %.2f" % [f, float(o[f])])
	for f: String in ["io", "oi", "touch", "low", "huck", "fake_first"]:
		if o.get(f, false):
			shape.append(f)
	var to: PlayerState = o.get("to", null)
	var who := "%s #%d%s arm %.2f" % [names[offence], holder.number, " lefty" if holder.hand() < 0.0 else "", ThrowSolver.speed_k]
	hlog_open = {"t": clock, "team": offence, "who": who, "by": holder, "asked": ak + ((" (" + ", ".join(shape) + ")") if not shape.is_empty() else ""),
			"thrown": r.kind + (" huck" if r.huck else "") + (" touch" if r.touch else "") + (" io" if r.inside_out else "") \
					+ (" oi" if r.outside_in else "") + (" bounce %.2f" % r.bounce if r.bounce > 0.0 else "") \
					+ (" float %.2f" % r.floaty if r.floaty > 0.0 else "") + (" high %.2f" % r.high if r.high > 0.0 else ""),
			"to": ("#%d (picked)" % to.number) if to != null else "a spot", "dist": Vector3(r.arrival.x - holder.pos.x, 0, r.arrival.z - holder.pos.z).length(),
			"aim_d": aim_d, "led_d": led_d,
			"notes": notes, "released": false}


func _hlog_close(outcome: String) -> void:
	if hlog_open.is_empty():
		return
	hlog_open["outcome"] = outcome
	hlog_open["after"] = (clock - float(hlog_open.get("clock", clock))) if hlog_open.get("released", false) else -1.0
	hlog_open.erase("by")
	human_log.append(hlog_open)
	hlog_n += 1
	if human_log.size() > HLOG_MAX:
		human_log.pop_front()
	hlog_open = {}

static func hlog_line(e: Dictionary) -> String:
	return ("%s  " % e.who if e.has("who") else "") + "%7.1f s  asked: %s  ->  thrown: %s  to %s (aimed %.0f m, led to %.0f m, lands %.0f m)  |  %s%s%s" % [float(e.t), e.asked, e.thrown, e.to,
			float(e.get("aim_d", -1.0)), float(e.get("led_d", -1.0)), float(e.dist),
			e.outcome, (" %.2f s after the release" % float(e.after)) if float(e.get("after", -1.0)) >= 0.0 else "",
			("  near: " + String(e.defender)) if String(e.get("defender", "")) != "" else ""] \
			+ (("  CHANGED: " + "; ".join(e.notes)) if not (e.notes as Array).is_empty() else "")


const AIM_AT := 3.0
var aimed_at: PlayerState

func _best_receiver(r: ThrowSolver.Release, skip: PlayerState) -> PlayerState:
	var best: PlayerState = null
	var best_late := 1e9
	for q: PlayerState in teams[offence]:
		if q == skip or q.benched:
			continue
		var late := _late_to(q, r)
		if late < best_late:
			best_late = late
			best = q
	return best

func _late_to(p: PlayerState, r: ThrowSolver.Release) -> float:
	var now := disc.time if phase in [Phase.FLIGHT, Phase.PULL] else -float(WINDUP.get(r.kind, 0.35))
	var start_lag := 0.3 * (1.0 - clampf(p.vel.length() / p.speed, 0.0, 1.0))
	var best := 1e9
	for e in r.path:
		var t: float = e[0] - now
		var q: Vector3 = e[1]
		if t < 0.05 or q.y > CATCH_TOP - 0.2 or q.y < 0.3:
			continue
		var late := (p.pos.distance_to(Vector3(q.x, 0, q.z)) - REACH * 0.6) / p.speed + start_lag - t
		best = minf(best, late)
	return best

const SEE_COS := -0.3
const UP_NEAR := 5.0
const UP_DELAY := 0.25
const UP_LATE := 0.9
const UP_EARLY := 0.4
var up_called := [false, false]
var up_by: PlayerState
var up_pressed := -1e9

func call_up(t: int) -> bool:
	if offence == t:
		return false
	if phase == Phase.FLIGHT and not is_pull:
		if not up_called[t]:
			up_called[t] = true
			say("%s: Up!" % names[t])
		return true
	up_pressed = clock
	return phase == Phase.HOLD and pending != null


func knows_up(q: PlayerState) -> bool:
	return q.team == offence or is_pull or phase != Phase.FLIGHT or q.knew_at >= 0.0

func _reacting(q: PlayerState) -> bool:
	var k := 1.0 - LEARN_REACT * leaning(q.team, "overhead") if release != null and release.kind in ["hammer", "scoober", "blade", "upside_down_backhand"] else 1.0
	return phase == Phase.FLIGHT and release != null and q.knew_at >= 0.0 \
			and disc.time - q.knew_at > float(tune.react) * PR_REACT * k


func _awareness() -> void:
	if is_pull or phase != Phase.FLIGHT:
		return
	var d := 1 - offence
	if practice == "throw" or practice == "defence_drill":
		up_called[d] = true
	if not up_called[d]:
		var marker_calls := up_by != null and not (is_human(d) and _is_h(up_by))
		if (marker_calls and disc.time >= UP_DELAY) or disc.time >= UP_LATE:
			up_called[d] = true
			say("%s: Up!" % names[d])
	for q: PlayerState in teams[d]:
		if q.benched or q.knew_at >= 0.0:
			continue
		var to_d := Vector3(disc.pos.x - q.pos.x, 0, disc.pos.z - q.pos.z)
		var sees := to_d.length() < UP_NEAR or in_view(q, disc.pos)
		if sees or up_called[d]:
			q.knew_at = disc.time

const VIEW_HALF := deg_to_rad(80.0)
const HEAD_TWIST := deg_to_rad(27.0)
const NEAR_SEE := 1.5
const GAZE_RATE := deg_to_rad(450.0)
const GLANCE_AFTER := 0.8
const GLANCE_FOR := 0.35
const BLIND_CARRY := 0.5
const BLIND_GO := 0.35


func in_view(p: PlayerState, at: Vector3) -> bool:
	var to := Vector3(at.x - p.pos.x, 0, at.z - p.pos.z)
	if to.length() < NEAR_SEE:
		return true
	var half := p.view_half if p.view_half > 0.0 else VIEW_HALF
	return p.gaze.dot(to.normalized()) >= cos(half)


func _look(dt: float) -> void:
	for t in 2:
		for p: PlayerState in teams[t]:
			if p.benched:
				continue
			var defending := t != offence and not is_pull
			if not p.gaze_held:
				var at := _gaze_at(p, defending, dt)
				var want := Vector3(at.x - p.pos.x, 0, at.z - p.pos.z)
				var v := Vector3(p.vel.x, 0, p.vel.z)
				if want.length() > 0.05:
					want = want.normalized()
					if v.length() >= 1.5:
						var head := v.normalized()
						var ang := head.signed_angle_to(want, Vector3.UP)
						want = head.rotated(Vector3.UP, clampf(ang, -HEAD_TWIST, HEAD_TWIST))
					var turn := p.gaze.signed_angle_to(want, Vector3.UP)
					p.gaze = p.gaze.rotated(Vector3.UP, clampf(turn, -GAZE_RATE * dt, GAZE_RATE * dt)).normalized()
			if defending and p.mark != null and not p.mark.benched:
				p.mark_unseen = 0.0 if in_view(p, p.mark.pos) else p.mark_unseen + dt
			else:
				p.mark_unseen = 0.0

func _gaze_at(p: PlayerState, defending: bool, dt: float) -> Vector3:
	var d := Vector3(disc.pos.x, 0, disc.pos.z)
	if p == holder:
		return p.pos + Vector3(dir[p.team] * 10.0, 0, 0)
	if not defending or p.mark == null or p.mark.benched or defence[p.team] == "zone" or p.role == "mark":
		return d
	if phase == Phase.FLIGHT and p.knew_at >= 0.0:
		p.glance_left = 0.0
		return d
	p.glance_left = maxf(0.0, p.glance_left - dt)
	if p.glance_left <= 0.0 and p.mark_unseen >= GLANCE_AFTER:
		p.glance_left = GLANCE_FOR
	return p.mark.pos if p.glance_left > 0.0 else d

func blind_late(q: PlayerState, from: Vector3) -> float:
	if q.benched or in_view(q, from):
		return 0.0
	var up := UP_DELAY if _marker() != null else UP_LATE
	return minf(q.glance_left, up) if not q.gaze_held and q.glance_left > 0.0 else up

func defender_of(p: PlayerState) -> PlayerState:
	for q: PlayerState in teams[1 - p.team]:
		if q.mark == p and not q.benched and q.role != "mark":
			return q
	return null

func _blind_cut(p: PlayerState, base: Vector3, d: int) -> bool:
	if defence[1 - offence] == "zone" or phase != Phase.HOLD or holder == null:
		return false
	var q := defender_of(p)
	if q == null or q.mark_unseen < BLIND_GO:
		return false
	var back := -q.gaze
	var deep := back.x * d > 0.5
	var side := signf(back.z) if absf(back.z) > 0.3 else (-signf(mark_side().z) if absf(mark_side().z) > 0.1 else 1.0)
	p.chain = 0
	pepper.erase(p)
	_plan_cut(p, base, d, deep, side)
	return true

const CHASE_EVERY := 0.15
const CHASE_SWITCH := 0.25
const CHASE_TOO := 0.35
var free_throw := false
var chase_in := 0.0


func _free_chase(dt: float) -> void:
	if not free_throw or is_pull or release == null or phase != Phase.FLIGHT:
		return
	chase_in -= dt
	if chase_in > 0.0:
		return
	chase_in = CHASE_EVERY
	var lates := {}
	for q: PlayerState in teams[offence]:
		if q != thrower and not q.benched:
			lates[q] = _late_to(q, release)
	var best: PlayerState = receiver
	for q: PlayerState in lates:
		if best == null or float(lates[q]) < float(lates.get(best, 1e9)) - CHASE_SWITCH:
			best = q
	if aimed_at != null and aimed_at.role != "receive":
		aimed_at.role = "receive"
		aimed_at.legs = []
	if best != receiver and best != null:
		if receiver != null and receiver.role == "receive":
			receiver.role = "stack"
		receiver = best
	if receiver != null:
		receiver.role = "receive"
		receiver.legs = []
		for q: PlayerState in lates:
			if q != receiver and float(lates[q]) < float(lates[receiver]) + CHASE_TOO and q.role != "receive":
				q.role = "receive"
				q.legs = []

func _user_release(from: Vector3, target: Vector3, kind: String, opts: Dictionary, ai: bool = false) -> ThrowSolver.Release:
	ThrowSolver.arc = clampf(float(opts.get("arc", 0.0)), 0.0, 1.0) if kind in ThrowSolver.ARC_KINDS else 0.0
	ThrowSolver.roll_over = clampf(float(opts.get("roll", 0.0)), 0.0, 1.0) if kind == ThrowSolver.UDBH else 0.0
	var saved := ThrowSolver.wind
	if not ai and (practice == "throw" or wind_on()) and not (opts.has("to") and not no_lock()):
		ThrowSolver.wind = Vector3.ZERO
		if tp_basket():
			ThrowSolver.aim_height = BASKET_AIM
	var r: ThrowSolver.Release = null
	var io: bool = opts.get("io", false)
	var oi: bool = opts.get("oi", false) and not io
	var bounce: float = opts.get("bounce", 0.0)
	var floaty: float = opts.get("floaty", 0.0)
	var high: float = opts.get("high", 0.0)
	var more: float = opts.get("more", 0.0)
	var hook: float = opts.get("hook", 0.0) if io or oi else 0.0
	var dist := Vector2(target.x - from.x, target.z - from.z).length()
	var pk: String = ThrowSolver.FLAT_LIKE.get(kind, kind) if kind.begins_with("low_") else kind
	var simple_huck: bool = opts.get("huck", false)
	var no_force: bool = opts.get("no_force", false)
	if pk in ThrowSolver.TOUCH_KINDS and DiscFlight.rigid and (dist > ThrowSolver.HALF_FIELD \
			or (dist >= HUCK_LEN and (simple_huck or (oi and bounce <= 0.0 and floaty <= 0.0 and high <= 0.0 and hook <= 0.0)))):
		r = ThrowSolver.solve_power(from, target, pk, more, oi or simple_huck or no_force,
				(ThrowSolver.IO_BANK + ThrowSolver.MORE_BANK_IO * more) if io else 0.0, io)
		if not ai:
			ThrowSolver.wind = saved
			ThrowSolver.aim_height = ThrowSolver.CATCH_HEIGHT
		return r
	if dist > ThrowSolver.HALF_FIELD:
		target = from + Vector3(target.x - from.x, 0.0, target.z - from.z).normalized() * ThrowSolver.HALF_FIELD + Vector3(0, target.y, 0)
		dist = ThrowSolver.HALF_FIELD
	var forced: bool = not ai and dist > HUCK_LEN and kind in ThrowSolver.TOUCH_KINDS and not opts.get("no_force", false)
	if forced and not io and not oi and bounce <= 0.0 and floaty <= 0.0 and high <= 0.0:
		r = ThrowSolver.solve_flat_long(from, target, kind)
	elif forced:
		ThrowSolver.force_roll = ThrowSolver.force_roll_for(dist)
	if r == null and kind == "hammer" and (io or oi or more > 0.0):
		r = ThrowSolver.solve_hammer(from, target, io, oi, more)
	if r == null and opts.get("touch", false) and not opts.get("huck", false) and not io and not oi:
		r = ThrowSolver.solve_touch(from, target, kind)
		if not r.reachable:
			r = null
	if r == null and oi and kind in ThrowSolver.TOUCH_KINDS and bounce <= 0.0 and floaty <= 0.0 and high <= 0.0 \
			and hook <= 0.0 and _needs_huck(from, target, kind):
		r = ThrowSolver.solve_power(from, target, kind, more)
	if r == null and kind == "cloud":
		ThrowSolver.cloud_high = high > 0.0
		r = ThrowSolver.solve(from, target, kind)
		ThrowSolver.cloud_high = false
	if r == null and (oi or bounce > 0.0 or floaty > 0.0 or high > 0.0 or more > 0.0 or (io and kind in ThrowSolver.TOUCH_KINDS)):
		r = ThrowSolver.solve_shaped(from, target, kind, io, oi, bounce, floaty, high, more, hook)
	if r == null:
		r = ThrowSolver.solve(from, target, kind, true, io) if opts.get("huck", false) \
				else ThrowSolver.solve_auto(from, target, kind, io)
	if not ai:
		ThrowSolver.wind = saved
		ThrowSolver.aim_height = ThrowSolver.CATCH_HEIGHT
		ThrowSolver.force_roll = 0.0
	ThrowSolver.arc = 0.0
	ThrowSolver.roll_over = 0.0
	return r

const DUMP_BEHIND := 1.0
func dump_target() -> PlayerState:
	if holder == null or practice == "throw":
		return null
	var spot := _dump_spot(holder.pos, dir[offence])
	var best: PlayerState = null
	for q: PlayerState in teams[offence]:
		if q == holder or q.benched or not _behind(q.pos):
			continue
		if best == null or q.pos.distance_to(spot) < best.pos.distance_to(spot):
			best = q
	return best if best != null and best.pos.distance_to(holder.pos) < DUMP_REACH else null

const DUMP_CUTTING := 2.0
const DUMP_OPEN := 2.5
const DUMP_SEP := 1.5
const DUMP_LEAD := 3.0


func dump_throw() -> Array:
	var dump := dump_target()
	if dump == null:
		return []
	var m: PlayerState = null
	for q: PlayerState in teams[1 - offence]:
		if not q.benched and q.mark == dump and q.role != "mark":
			m = q
	var near := _nearest(1 - offence, dump.pos, null)
	if m == null:
		m = near
	var open := near == null or near.pos.distance_to(dump.pos) > DUMP_OPEN
	var run := Vector2(dump.vel.x, dump.vel.z).length()
	if open and run >= DUMP_CUTTING:
		var lead := lead_for(dump, side_throw(dump.pos), {"io": true})
		if _behind(lead):
			return [lead, side_throw(lead), {"io": true, "to": dump}]
	var spot := dump.pos
	if m != null:
		var away := Vector3(dump.pos.x - m.pos.x, 0, dump.pos.z - m.pos.z)
		var d := Vector3.ZERO
		if away.length() >= DUMP_SEP:
			d = away.normalized()
		else:
			var far := Vector3(m.pos.x - holder.pos.x, 0, m.pos.z - holder.pos.z).normalized()
			var side := away - far * away.dot(far)
			if side.length() < 0.2:
				side = Vector3(0, 0, -signf(dump.pos.z) if absf(dump.pos.z) > 0.5 else 1.0)
			d = (far + side.normalized()).normalized()
		spot = dump.pos + d * DUMP_LEAD
	var d: int = dir[offence]
	if not _behind(spot):
		spot.x = holder.pos.x - d * DUMP_BEHIND
	spot = Vector3(clampf(spot.x, -Field.pitch_l + 1.0, Field.pitch_l - 1.0), 0, clampf(spot.z, -Field.pitch_w + 1.0, Field.pitch_w - 1.0))
	return [spot, side_throw(spot), {"floaty": DUMP_FLOAT, "to": dump, "space": true}]

func _behind(spot: Vector3) -> bool:
	return holder != null and (spot.x - holder.pos.x) * dir[offence] <= -DUMP_BEHIND

func side_throw(spot: Vector3) -> String:
	var who := holder
	var d: int = dir[offence]
	if who == null and pull_aiming and phase == Phase.LINE_UP:
		who = teams[pulling_team()][3]
		d = dir[pulling_team()]
	var right := Vector3(d, 0, 0).cross(Vector3.UP)
	return "forehand" if who != null and (spot - who.pos).dot(right) * who.hand() > 0.0 else "backhand"

func lead_for(p: PlayerState, kind: String = "backhand", opts: Dictionary = {}) -> Vector3:
	if holder == null:
		return p.pos
	var wind_up := windup_of(kind)
	var t := wind_up + 0.15 + p.pos.distance_to(holder.pos) / 15.0
	var spot := p.pos
	for i in 3:
		spot = _lead_at(p, t)
		t = wind_up + flight_time(kind, opts, Vector2(spot.x - holder.pos.x, spot.z - holder.pos.z).length())
	spot = _lead_at(p, t)
	_lead_out[p] = not Field.in_bounds(spot)
	return spot

const LEAD_OUT := 4.0
var _lead_out := {}
func _lead_at(p: PlayerState, t: float) -> Vector3:
	var spot := p.pos + Vector3(p.vel.x, 0, p.vel.z) * t
	if p.team == offence and p != holder and not p.legs.is_empty():
		spot = _run_ahead(p, t)
	return Vector3(clampf(spot.x, -Field.pitch_l - LEAD_OUT, Field.pitch_l + LEAD_OUT), 0,
			clampf(spot.z, -Field.pitch_w - LEAD_OUT, Field.pitch_w + LEAD_OUT))

func lead_out(p: PlayerState) -> bool:
	return p != null and bool(_lead_out.get(p, false))

const AHEAD_DT := 1.0 / 30.0
const AHEAD_MAX := 4.5
var _ahead := {}
func _run_ahead(p: PlayerState, t: float) -> Vector3:
	var got: Array = _ahead.get(p, [])
	if got.is_empty() or float(got[0]) != clock:
		got = [clock, _run_ahead_path(p)]
		_ahead[p] = got
	var pts: Array = got[1]
	var f := clampf(t / AHEAD_DT, 0.0, pts.size() - 1.0)
	var i := mini(int(f), pts.size() - 2)
	var past: float = t - (pts.size() - 1) * AHEAD_DT
	if past > 0.0:
		var a: Vector3 = pts[-2]
		var b: Vector3 = pts[-1]
		return b + (b - a) / AHEAD_DT * past
	return (pts[i] as Vector3).lerp(pts[i + 1], f - i)


func _run_ahead_path(p: PlayerState) -> Array:
	var q := PlayerState.new(p.team, -1, 0)
	q.pos = p.pos
	q.vel = p.vel
	q.speed = p.speed
	q.accel = p.accel
	q.decel = p.decel
	q.energy = p.energy
	q.stamina = p.stamina
	q.recover = p.recover
	var legs: Array = p.legs.duplicate(true)
	var pts: Array = [q.pos]
	var steps := int(AHEAD_MAX / AHEAD_DT)
	for _k in steps:
		q.steer = Vector3.ZERO
		while not legs.is_empty() and not (legs[0] as Dictionary).has("to") and not (legs[0] as Dictionary).get("plant", false) \
				and float((legs[0] as Dictionary).get("hold", 0.0)) <= 0.0:
			legs.pop_front()
		if legs.is_empty():
			q.goal = p.goal if p.pos.distance_to(p.goal) > 1.0 and pts.size() == 1 else q.pos + Vector3(q.vel.x, 0, q.vel.z) * 0.15
		else:
			var leg: Dictionary = legs[0]
			if leg.get("plant", false):
				q.goal = q.pos
				q.planting = true
				if Vector3(q.vel.x, 0, q.vel.z).length() <= PLANT_SPEED:
					legs.pop_front()
			elif float(leg.get("hold", 0.0)) > 0.0:
				q.goal = q.pos
				leg["hold"] = float(leg.hold) - AHEAD_DT
			else:
				q.goal = leg.to
				q.sprint = legs.size() > 1 or q.pos.distance_to(leg.to) > CUT_SLOW
				if q.pos.distance_to(leg.to) < (1.0 if legs.size() > 1 else 0.3):
					legs.pop_front()
		q.move(AHEAD_DT)
		pts.append(q.pos)
	return pts

func flight_time(kind: String, opts: Dictionary, dist: float) -> float:
	var row: Variant = ThrowSolver.profile(kind if ThrowSolver.KINDS.has(kind) else "backhand", false, dist)
	var v := 18.0 if row == null else float(row[0])
	var pace := 0.8
	if opts.get("touch", false):
		pace = 0.6
	var soft: float = maxf(float(opts.get("floaty", 0.0)), maxf(float(opts.get("bounce", 0.0)), float(opts.get("high", 0.0))))
	if soft > 0.0:
		pace = lerpf(0.65, 0.4, soft)
	if opts.get("huck", false):
		pace = 0.75
	if opts.get("io", false) or opts.get("oi", false):
		pace = minf(pace, lerpf(0.68, 0.40, clampf(float(opts.get("hook", 0.0)), 0.0, 1.0)))
	return dist / maxf(v * pace, 4.0)

func _meet(r: ThrowSolver.Release, p: PlayerState, wind_up: float) -> bool:
	for k: float in MEET_PACE:
		var s0 := r.state.copy()
		s0.vel *= k
		s0.ang *= k
		if _meet_with(r, s0, p, wind_up):
			r.speed *= k
			return true
	return false


const MEET_PACE := [1.0, 0.97, 1.03, 0.94, 1.06, 0.91, 1.09]
const BASKET_PACE := [0.55, 1.4]
const BASKET_TRIES := 12
var basket_locked := false

func _into_basket(r: ThrowSolver.Release) -> void:
	var c := Vector3(r.state.pos.x, 0, r.state.pos.z)
	var to := Vector3(basket.x, 0, basket.z)
	var reach := c.distance_to(to)
	var lo: float = BASKET_PACE[0]
	var hi: float = BASKET_PACE[1]
	var k := 1.0
	for i in BASKET_TRIES:
		var st := r.state.copy()
		st.vel *= k
		st.ang *= k
		var path := DiscFlight.simulate(st, DT, 0.0, 12.0, Vector3.ZERO)
		var cross := Vector3.INF
		for j in range(1, path.size()):
			var b: Vector3 = path[j][1]
			if Vector3(b.x, 0, b.z).distance_to(c) >= reach:
				var a: Vector3 = path[j - 1][1]
				var da := Vector3(a.x, 0, a.z).distance_to(c)
				var db := Vector3(b.x, 0, b.z).distance_to(c)
				cross = a.lerp(b, clampf((reach - da) / maxf(db - da, 1e-6), 0.0, 1.0))
				break
		if cross == Vector3.INF:
			lo = k
		else:
			st.turn((Vector3(cross.x, 0, cross.z) - c).signed_angle_to(to - c, Vector3.UP) if reach > 0.1 else 0.0)
			var turned := DiscFlight.simulate(st, DT, 0.0, 12.0, Vector3.ZERO)
			for e in turned:
				if _tp_in_basket(e[1]):
					r.state = st
					r.speed *= k
					r.path = turned
					r.arrival = turned[-1][1]
					return
			if cross.y > BASKET_AIM:
				hi = k
			else:
				lo = k
		k = (lo + hi) * 0.5


func _meet_with(r: ThrowSolver.Release, st: DiscFlight.State, p: PlayerState, wind_up: float) -> bool:
	var c := Vector3(st.pos.x, 0, st.pos.z)
	var wnd := Vector3.ZERO if practice == "throw" else ThrowSolver.wind
	var full := DiscFlight.simulate(st, ThrowSolver.SOLVE_DT, 0.0, 12.0, wnd)
	for e in full:
		var tau: float = e[0]
		var q: Vector3 = e[1]
		if tau < CATCH_FROM or q.y < 0.5 or q.y > CATCH_TOP - 0.2:
			continue
		var her := _lead_at(p, wind_up + tau)
		var flat := Vector3(q.x, 0, q.z)
		var gap := flat.distance_to(c) - her.distance_to(c)
		if gap < 0.0:
			continue
		if gap > 1.0 or her.distance_to(c) < 1.0:
			return false
		var a := (flat - c).signed_angle_to(her - c, Vector3.UP)
		st.turn(a)
		r.state = st
		var path: Array = []
		for f in full:
			if f[0] > tau:
				break
			var at: Vector3 = f[1]
			var turned := c + (Vector3(at.x, 0, at.z) - c).rotated(Vector3.UP, a)
			path.append([f[0], Vector3(turned.x, at.y, turned.z)])
		r.path = path
		r.arrival = path[-1][1]
		r.flight_time = tau
		return true
	return false

func snap_targets() -> Array:
	var out: Array = []
	if practice == "throw" and tp_basket():
		out.append([basket, null])
		return out
	var drill := practice == "throw" or practice == "defence_drill"
	for q: PlayerState in teams[offence]:
		if q != holder and not q.benched and (lockable(q) or not drill):
			var arrow: Variant = open_cut_dest(q)
			out.append([lead_for(q) if arrow != null else q.pos, q, arrow != null])
	return out

const ARROW_COVER := 2.5
func open_cut_dest(p: PlayerState) -> Variant:
	if p == null or holder == null or p.team != offence or p == holder or p.benched or not is_cutting(p):
		return null
	var dest := p.goal
	if practice == "throw" or practice == "defence_drill":
		if tp_cut.is_empty() or tp_cut.stage != "cut":
			return null
		dest = tp_cut.to
	elif not p.legs.is_empty():
		if p.legs.size() > 1:
			return null
		dest = p.legs[0].to
	dest = Vector3(dest.x, 0, dest.z)
	if dest.distance_to(Vector3(p.pos.x, 0, p.pos.z)) < 2.0:
		return null
	for q: PlayerState in teams[1 - offence]:
		if not q.benched and q.pos.distance_to(p.pos) < ARROW_COVER:
			return null
	return dest


const LOCK_OPEN := 2.5
const LOCK_SOON := 1.0

func lockable(p: PlayerState) -> bool:
	if is_cutting(p):
		return true
	if p == null or p.benched or p.team != offence or p == holder:
		return false
	var mk := _marker()
	var soon := p.pos + Vector3(p.vel.x, 0, p.vel.z) * LOCK_SOON
	var now_open := true
	var soon_open := true
	for q: PlayerState in teams[1 - offence]:
		if q.benched or q == mk:
			continue
		if q.pos.distance_to(p.pos) < LOCK_OPEN:
			now_open = false
		if (q.pos + Vector3(q.vel.x, 0, q.vel.z) * LOCK_SOON).distance_to(soon) < LOCK_OPEN:
			soon_open = false
	return now_open or soon_open

const CUT_ROLES := ["cut", "set_go", "set_deep", "set_dish", "set_dump", "set_swing", "dump"]

func is_cutting(p: PlayerState) -> bool:
	if p == null or p.benched or p.team != offence or p == holder:
		return false
	if practice == "throw" or practice == "defence_drill":
		return holder != null and not tp_cut.is_empty() and tp_cut.stage in ["stand", "read", "sell", "plant", "jab", "cut", "open"]
	return p.role in CUT_ROLES

var human_kept := false
func switch_to(p: PlayerState) -> void:
	if own_on() or multi():
		return
	if p == null or p.team != acting_team() or offence == acting_team() or p.benched:
		return
	if human != null:
		human.steer = Vector3.ZERO
	human = p
	human_kept = p.role != "mark"
	say("You: #%d" % p.number + ("" if human_kept else " (the mark)"))

func user_fake() -> bool:
	if phase != Phase.HOLD or offence != acting_team() or holder == null or windup_left > 0.0 or faking > 0.0 \
			or ai_holds():
		return false
	_fake("pivot", 1.0 if fakes % 2 == 1 else -1.0)
	return true

func _fake(what: String, side: float, low := false) -> void:
	_guess_bites()
	fakes += 1
	hold_fakes += 1
	faking = FAKE_TIME
	fake_kind = what
	fake_side = side
	fake_low = low and what in ["pivot", "the other way", "dump"]
	var d: int = dir[offence]
	var right := Vector3(d, 0, 0).cross(Vector3.UP)
	match what:
		"huck":
			fake_shift = Vector3(d * HUCK_FAKE_RUN, 0, 0)
		"dump":
			fake_shift = Vector3(-d * FAKE_SHIFT, 0, 0) + right * side * FAKE_SHIFT
		"over":
			fake_shift = Vector3(-d * FAKE_SHIFT, 0, 0)
		_:
			fake_shift = right * side * FAKE_SHIFT
	_fake_pick(what, side)
	_bite_check()

const FAKE_STOP := 0.06
const FAKE_LEAD := 0.6
const FAKE_IMAGINED := [9.0, 12.0]
const FAKE_SIGHT := 0.8
const FAKE_CUP := 2.0
const FAKE_PROMPT := 0.5
const FAKE_PROMPT_DELAY := [0.1, 0.35]
const FAKE_GAP_MEAN := 1.5
const FAKE_GAP_MIN := 0.4
var fake_to: PlayerState
var fake_at := Vector3.ZERO
var fake_throw_kind := "backhand"
var fake_release := Vector3.INF
var fake_heading := Vector3.ZERO
var _cut_seen := {}
var prompt_to: PlayerState
var prompt_in := 0.0

func fake_gap(u: float) -> float:
	return maxf(FAKE_GAP_MIN, -log(maxf(1.0 - u, 1e-4)) * FAKE_GAP_MEAN)

func _fake_lane_open(to: Vector3) -> bool:
	var lane := Vector3(to.x - holder.pos.x, 0, to.z - holder.pos.z)
	if lane.length() < 3.0:
		return false
	var m := _marker()
	if m != null:
		var at_m := Vector3(m.pos.x - holder.pos.x, 0, m.pos.z - holder.pos.z)
		if at_m.length() > 0.2 and lane.normalized().dot(at_m.normalized()) > FAKE_SIGHT:
			return false
	if defence[1 - offence] == "zone":
		for q: PlayerState in teams[1 - offence]:
			if q.zone_role == "cup" and q != m and not q.benched:
				var t := clampf((q.pos - holder.pos).dot(lane.normalized()), 0.0, lane.length())
				var near := holder.pos + lane.normalized() * t
				if Vector2(q.pos.x - near.x, q.pos.z - near.z).length() < FAKE_CUP:
					return false
	return true

func _fake_pick(what: String, side: float) -> void:
	if holder == null:
		return
	var d: int = dir[offence]
	var fwd := Vector3(d, 0, 0)
	var right := fwd.cross(Vector3.UP)
	var kind := ""
	var at := Vector3.INF
	var to: PlayerState = null
	match what:
		"huck":
			at = holder.pos + fwd * 32.0 + right * (side if side != 0.0 else 1.0) * 5.0
		"over":
			at = holder.pos + fwd * 12.0 - right * signf(holder.pos.z if holder.pos.z != 0.0 else 1.0) * 10.0
			kind = "hammer"
		"dump":
			at = _dump_spot(holder.pos, d)
	if at == Vector3.INF:
		var best_s := -1e9
		var mates: Array = [prompt_to] if prompt_to != null else []
		for q: PlayerState in teams[offence]:
			if q != holder and not q.benched and not q in mates:
				mates.append(q)
		for q: PlayerState in mates:
			if q == null or q == holder or q.benched:
				continue
			var spot := q.pos + Vector3(q.vel.x, 0, q.vel.z) * FAKE_LEAD
			var off := spot - holder.pos
			if side != 0.0 and signf(off.dot(right)) != signf(side):
				continue
			if off.length() > 35.0 or not _fake_lane_open(spot):
				continue
			var sc := q.vel.length() - 0.05 * off.length() + (5.0 if q == prompt_to else 0.0)
			if sc > best_s:
				best_s = sc
				to = q
				at = spot
	if at == Vector3.INF:
		var sd := side if side != 0.0 else (1.0 if body_rng.randf() < 0.5 else -1.0)
		for k in 2:
			var tries := holder.pos + right * sd * body_rng.randf_range(FAKE_IMAGINED[0] * 0.7, FAKE_IMAGINED[0]) \
					+ fwd * body_rng.randf_range(FAKE_IMAGINED[1] * 0.5, FAKE_IMAGINED[1])
			at = tries
			if _fake_lane_open(tries):
				break
			sd = -sd
	at.x = clampf(at.x, -Field.pitch_l, Field.pitch_l)
	at.z = clampf(at.z, -Field.pitch_w, Field.pitch_w)
	if kind == "":
		kind = side_throw(at)
	if fake_low and kind in ["backhand", "forehand"]:
		kind = "low_" + kind
	fake_to = to
	fake_at = at
	fake_throw_kind = kind
	fake_heading = Vector3(at.x - holder.pos.x, 0, at.z - holder.pos.z).normalized()
	fake_release = ThrowSolver.release_point(holder.pos, fake_heading, kind)
	var ks: float = float(ThrowSolver.KINDS[kind][4]) * holder.hand() if ThrowSolver.KINDS.has(kind) else 0.0
	if what in ["pivot", "the other way"] and ks != 0.0:
		fake_side = signf(ks)

func _fake_prompted(dt: float) -> bool:
	for q: PlayerState in teams[offence]:
		if q == holder or q.benched:
			continue
		var was: int = _cut_seen.get(q, q.cut_n)
		_cut_seen[q] = q.cut_n
		if q.cut_n != was and prompt_to == null and body_rng.randf() < FAKE_PROMPT:
			prompt_to = q
			prompt_in = body_rng.randf_range(FAKE_PROMPT_DELAY[0], FAKE_PROMPT_DELAY[1])
	if prompt_to == null:
		return false
	prompt_in -= dt
	return prompt_in <= 0.0

const SELL_CUTTER := 0.3
const SELL_CUTTING := 0.2
const SELL_OPEN := 0.15
const SELL_IMAGINED := 0.1
const SELL_PLAY := 0.15
const SELL_DUMP := 0.25
const SELL_LOW := 0.15
const SELL_SEEN := 0.1
const SELL_FIRE := 0.2
const SELL_NOISE := 0.15
const BITE := 0.65
const BITE_LAYOUT := 0.85
const BITE_LUNGE := 1.5
const BITE_OFF := 0.7
const BITE_UP := 0.4
const BITE_CLEAR := 0.9
const FAKE_LOW := 0.25
var fake_low := false
var fake_sell := 0.0
var bitten := ""
var bite_left := 0.0
var bite_by: PlayerState
var bite_shift := Vector3.ZERO
var bites := 0
var hold_fakes := 0

func mark_off() -> bool:
	return bite_left > 0.0 and bite_by != null and bite_by == _marker()

func fake_sells(m: PlayerState) -> float:
	var s := SELL_IMAGINED
	if fake_to != null:
		s = SELL_CUTTER + (SELL_CUTTING if is_cutting(fake_to) else 0.0) + (SELL_OPEN if _open_at(fake_at) else 0.0)
	if fake_kind == "dump":
		s += SELL_DUMP if stall >= DUMP_FAKE_AT else 0.0
	elif defence[1 - offence] == "zone":
		s += SELL_PLAY if fake_kind == "over" else 0.0
	elif play[offence] == "horizontal" or not is_break(holder.pos, fake_at):
		s += SELL_PLAY
	if fake_low:
		s += SELL_LOW
	s -= SELL_SEEN * maxf(hold_fakes - 1, 0)
	if m.inner != null:
		s += SELL_FIRE * (m.inner.firefighter - m.inner.manager)
	return clampf(s, 0.0, 1.0)

func _bite_check() -> void:
	var m := _marker()
	fake_sell = 0.0
	if holder == null or m == null or _is_h(m) or fake_kind == "huck" or mark_off() \
			or m.pos.distance_to(holder.pos) > COUNT_RANGE or m.air > 0.0 or m == dive_by:
		return
	fake_sell = fake_sells(m)
	var s := fake_sell + body_rng.randf_range(-SELL_NOISE, SELL_NOISE)
	if s < BITE:
		return
	var rel := fake_release if fake_release != Vector3.INF else holder.pos + fake_heading
	bite_by = m
	bites += 1
	look_again = 0.0
	if fake_low and s >= BITE_LAYOUT and dive_by == null:
		var spot := Vector3(rel.x, 0, rel.z) + fake_heading * 1.0 + Vector3(dir[offence] * 0.5, 0, 0)
		var d := spot - Vector3(m.pos.x, 0, m.pos.z)
		if d.length() < 0.3:
			d = fake_heading
		dive_dir = d.normalized()
		dive_by = m
		dive_len = clampf(d.length(), 1.0, DIVE_DIST)
		dive_left = dive_len / (DIVE_DIST / DIVE_TIME)
		reach_left = DIVE_TIME
		down_left = DIVE_DOWN
		layouts += 1
		layout_by = m
		layout_aim = Vector3(m.pos.x, 0, m.pos.z) + dive_dir * dive_len
		layout_aim_n = layouts
		bitten = "layout"
		bite_left = dive_left + DIVE_DOWN + BITE_UP
		bite_shift = Vector3.ZERO
		stats.bite_layouts = stats.get("bite_layouts", 0) + 1
		say("%s #%d lays out on the fake" % [names[m.team], m.number])
		return
	var hp := Vector3(holder.pos.x, 0, holder.pos.z)
	var stand := hp + mark_side() * MARK_DIST
	var spot := Vector3(rel.x, 0, rel.z) + Vector3(dir[offence] * 0.7, 0, 0)
	if (spot - stand).length() > BITE_LUNGE:
		spot = stand + (spot - stand).normalized() * BITE_LUNGE
	if (spot - hp).length() < BITE_CLEAR:
		var away := spot - hp if (spot - hp).length() > 0.05 else Vector3(dir[offence], 0, 0)
		spot = hp + away.normalized() * BITE_CLEAR
	bite_shift = spot - stand
	bitten = "lunge"
	bite_left = maxf(BITE_OFF, FAKE_TIME)
	stats.bites = stats.get("bites", 0) + 1
	say("%s #%d bites on the fake" % [names[m.team], m.number])


func _bite_tick(dt: float) -> void:
	if bite_left > 0.0:
		bite_left -= dt
		if bite_left <= 0.0:
			bitten = ""
			bite_by = null

func _auto_fake(dt: float) -> void:
	var m := _marker()
	var late := stall >= DUMP_FAKE_AT and not dump_faked
	if m == null or m.pos.distance_to(holder.pos) > (HUCK_FAKE_FROM if huck_fake else COUNT_RANGE) \
			or stall >= FAKE_LATEST or (auto_fakes >= AUTO_FAKES and not late) or not fake_then.is_empty():
		return
	var prompted := _fake_prompted(dt)
	auto_fake_in -= dt
	if auto_fake_in > 0.0 and not prompted:
		return
	auto_fake_in = fake_gap(rng.randf())
	if prompted and not huck_fake and not late:
		var cs := signf((prompt_to.pos - holder.pos).dot(Vector3(dir[offence], 0, 0).cross(Vector3.UP)))
		auto_fakes += 1
		_fake("pivot", cs if cs != 0.0 else 1.0, body_rng.randf() < FAKE_LOW)
		prompt_to = null
		return
	var d: int = dir[offence]
	var right := Vector3(d, 0, 0).cross(Vector3.UP)
	var looking := 0.0
	if human_aiming:
		looking = signf((human_aim - holder.pos).dot(right))
	var mark_on_it := looking != 0.0 and signf((m.pos - holder.pos).dot(right)) == looking
	var to_move := not mark_on_it and m.pos.distance_to(holder.pos) < COUNT_RANGE and body_rng.randf() < 0.5
	if to_move:
		looking = -signf((m.pos - holder.pos).dot(right)) if absf((m.pos - holder.pos).dot(right)) > 0.1 else 1.0
		mark_on_it = true
	if not (huck_fake or late or defence[1 - offence] == "zone" or mark_on_it):
		return
	auto_fakes += 1
	if huck_fake:
		huck_fake = false
		_fake("huck", 0.0)
		say("#%d fakes the huck" % holder.number)
	elif late:
		dump_faked = true
		var dump := _dump_spot(holder.pos, d)
		_fake("dump", signf((dump - holder.pos).dot(right)))
	elif defence[1 - offence] == "zone" and rng.randf() < 0.5:
		_fake("over", 0.0)
	elif mark_on_it:
		_fake("pivot", -looking, body_rng.randf() < FAKE_LOW)
	else:
		auto_fakes -= 1

func run_set_play(t: int, what: String) -> void:
	if what in DEF_CALLS or what in ["zone", "person"]:
		match what:
			"force_forehand":
				call_force(t, "forehand")
			"force_backhand":
				call_force(t, "backhand")
			"force_middle":
				call_force(t, "middle")
			"straight_up":
				call_force(t, "straight")
			"trap":
				call_force(t, "trap")
			"strike":
				call_strike(t)
			"no_break":
				call_no_break(t)
			"switch":
				call_switch(t)
			"poach":
				call_poach(t)
			"no_deep":
				call_no_deep(t)
			"deep":
				call_deep(t)
			"pick":
				call_pick(t)
			"zone", "person":
				call_defence(t, what)
		return
	if not (what in SET_PLAYS or what in ["clear", "reset"]) or offence != t:
		return
	if what == "iso":
		call_play(t, "iso")
		return
	set_play = what
	set_left = SET_HOLD
	set_by = holder
	var others := _others()
	if others.is_empty() or holder == null:
		return
	var d: int = dir[t]
	var open := -signf(mark_side().z) if absf(mark_side().z) > 0.1 else 1.0
	match what:
		"give_and_go":
			var dish: PlayerState = others[0]
			dish.role = "set_dish"
			dish.goal = holder.pos + Vector3(-d * 1.0, 0, open * DISH)
		"deep_shot":
			var deep: PlayerState = others[-1]
			for q: PlayerState in others:
				if (q.pos.x - holder.pos.x) * d > (deep.pos.x - holder.pos.x) * d:
					deep = q
			deep.role = "set_deep"
			deep.timer = 0.8
			deep.goal = deep.pos - Vector3(d * 4.0, 0, 0) + Vector3(0, 0, open * 2.0)
		"clear":
			_clear_out(t)
			return
		"reset":
			var dump: PlayerState = others[0]
			for q: PlayerState in others:
				if q.pos.distance_to(_dump_spot(holder.pos, d)) < dump.pos.distance_to(_dump_spot(holder.pos, d)):
					dump = q
			dump.role = "set_dump"
			dump.goal = _dump_spot(holder.pos, d)
			say("%s: Dump! Reset!" % names[t])
			return
		"dump_swing":
			var dump: PlayerState = others[0]
			dump.role = "set_dump"
			dump.goal = _dump_spot(holder.pos, d)
			if others.size() > 1:
				var swing: PlayerState = others[1]
				swing.role = "set_swing"
				var sz := clampf(dump.goal.z + signf(dump.goal.z - holder.pos.z) * SWING_ACROSS, -Field.pitch_w + 2.0, Field.pitch_w - 2.0)
				swing.goal = Vector3(dump.goal.x, 0, sz)
	say("%s set play: %s" % [names[t], SET_NAMES[what]])

func _clear_out(t: int) -> void:
	var d: int = dir[t]
	var hp := Vector3(holder.pos.x, 0, holder.pos.z)
	var aim := Vector3(human_aim.x, 0, human_aim.z) if human_aiming and is_human(t) else hp + Vector3(d * 15.0, 0, 0)
	var short := aim.distance_to(hp) < CLEAR_SHORT
	var away := -signf(aim.z - hp.z) if absf(aim.z - hp.z) > 1.0 else (-signf(hp.z) if absf(hp.z) > 1.0 else 1.0)
	var seg := aim - hp
	var n := 0
	var others := _others()
	for q: PlayerState in others:
		if q == others[0] or q.benched:
			continue
		var a := Vector3(q.pos.x, 0, q.pos.z)
		var f := clampf((a - hp).dot(seg) / maxf(seg.length_squared(), 0.01), 0.0, 1.0)
		if a.distance_to(hp + seg * f) > CLEAR_LANE and a.distance_to(hp) > 10.0:
			continue
		q.role = "set_clear"
		if short:
			q.goal = _in_field(Vector3(maxf(a.x * d, aim.x * d + 14.0) * d, 0, a.z))
		else:
			q.goal = _in_field(Vector3(a.x, 0, away * (Field.pitch_w - SIDE_IN)))
		q.sprint = true
		n += 1
	say("%s: %s (%d clearing)" % [names[t], "Clear deep!" if short else "Clear side!", n])

func start_practice(kind: String, level: int = 1) -> void:
	if kind == "game4":
		start_pickup(true)
		return
	if kind != "" and pickup and small_game:
		end_pickup()
	var was := practice
	practice = kind
	ttb_stop()
	ttb = false
	ttb_rows = []
	ttb_todo = []
	tp_preview = false
	preview_path = PackedVector3Array()
	previews += 1
	practice_stats = {"completions": 0, "turnovers": 0, "goals": 0}
	pr_score = {"hits": 0, "misses": 0}
	session_time = 0.0
	level_next = false
	_pr_base = {}
	if human_team < 0:
		human_team = 0
	human_team2 = (1 - human_team) if practice_two and kind in TWO_PRACTICES else -1
	if kind != "":
		huddle_open = false
	set_play = ""
	set_left = 0.0
	_calls_over()
	if was in ["throw", "defence_drill", "mark_drill", "leg_cut", "breakaway"] + CUT_DRILLS + SMALL_DRILLS and kind != was:
		_tp_leave()
	cutter_seat = null
	cut_only = []
	zone_no_shut = false
	pr_plays = 0
	pr_windy = false
	pr_points = []
	pr_wait_start = pr_hold and kind != "" and kind != "game4"
	pr_intro = ""
	_intro_pending = kind != ""
	if kind == "":
		game_skills = {}
		end_practice_run()
	Field.clear_pitch()
	if kind != "":
		cast_practice()
	if kind == "throw":
		_tp_start(level)
	elif kind == "defence_drill":
		_dd_start()
	elif kind == "mark_drill":
		_md_start()
	elif kind == "leg_cut":
		_lc_start()
	elif kind == "breakaway":
		_bk_start()
	elif kind in CUT_DRILLS:
		_cs_start()
	elif kind in SMALL_DRILLS:
		_sd_start()
	elif kind != "":
		practice_reset()
	if kind == "" and was != "":
		apply_wind_setting()
	_set_rep_speed()

func cast_practice() -> void:
	for t in 2:
		var picks: Array = Rosters.draw(Rosters.of(t), PLAYERS, rng)
		for i in PLAYERS:
			var p: PlayerState = teams[t][i]
			p.number = picks[i][0]
			p.ethnicity = picks[i][1]
	casts += 1

func practice_spot(t: int) -> Vector3:
	var d: int = dir[t]
	var x := 0.0 if rng.randf() < 0.5 else d * (Field.pitch_goal - SPOT_EZ)
	var z := 0.0
	if rng.randf() < 0.5:
		z = (Field.pitch_w - SPOT_SIDE) * (1.0 if rng.randf() < 0.5 else -1.0)
	spot_kind = ("midfield" if x == 0.0 else "outside the end zone") + (", in the middle" if z == 0.0 else ", by the sideline")
	return Vector3(x, 0, z)

func practice_reset() -> void:
	pr_result = ""
	pr_go = false
	human_kept = false
	if human_team < 0:
		human_team = 0
	_dive_end()
	if _level_up():
		return
	_pr_fresh()
	_set_rep_speed()
	pr_plays += 1
	if pr_wind and not ttb and practice != "":
		_pr_wind_roll()
	if practice == "throw":
		_tp_reset()
		return
	var t := human_team if _human_attacks() else 1 - human_team
	offence = t
	holder = null
	receiver = null
	thrower = null
	is_pull = false
	rolling = false
	windup_by = null
	pending = null
	windup_left = 0.0
	release = null
	var d: int = dir[t]
	var base := practice_spot(t)
	_calls_over()
	if practice == "defence_drill":
		_dd_reset(base)
		return
	if practice == "mark_drill":
		_md_reset(base)
		return
	if practice == "leg_cut":
		_lc_reset(base)
		return
	if practice == "breakaway":
		_bk_reset(base)
		return
	if practice in CUT_DRILLS:
		_cs_reset(base)
		return
	if practice in SMALL_DRILLS:
		_sd_reset(base)
		return
	var room := (Field.pitch_l - 2.0) - base.x * d
	var gap := clampf((room - 6.0) / 6.0, 1.5, 3.0)
	var in_z := -signf(base.z) * 5.0 if absf(base.z) > ZONE_MIDDLE else 5.0
	for i in PLAYERS:
		var p: PlayerState = teams[t][i]
		p.vel = Vector3.ZERO
		p.steer = Vector3.ZERO
		p.pos = base if i == 0 else Vector3(base.x + d * (4.0 + gap * i), 0, base.z * 0.5 if i > 1 else base.z + in_z)
		p.goal = p.pos
		teams[t][i].mark = teams[1 - t][i]
		teams[1 - t][i].mark = teams[t][i]
	for i in PLAYERS:
		var q: PlayerState = teams[1 - t][i]
		q.vel = Vector3.ZERO
		q.steer = Vector3.ZERO
		q.zone_role = ZONE_ROLES[i]
		q.pos = q.mark.pos + Vector3(d * 1.5, 0, -1.0)
		q.goal = q.pos
	disc.pos = base + Vector3(0, 1, 0)
	disc.vel = Vector3.ZERO
	disc.time = 0.0
	_take(teams[t][0])
	if defence[1 - t] == "zone":
		for q: PlayerState in teams[1 - t]:
			q.pos = zone_spot(q, base, d)
			q.goal = q.pos
		var mk := _marker()
		if mk != null:
			mk.pos = base + mark_side() * MARK_DIST
	else:
		var mk := _marker()
		if mk != null:
			mk.pos = base + mark_side() * MARK_DIST
	_pick_human()
	if practice == "defence":
		say("Practice defence: %s's disc, %s; %s offence, you're in %s" % [names[t], spot_kind, play[t],
				"a cup" if defence[1 - t] == "zone" else "person to person"])
	else:
		say("Practice %s: %s's disc, %s%s" % [practice, names[t], spot_kind, ("; against a cup" if defence[1 - t] == "zone" else
				"; person to person, %s stack" % play[t]) if practice == "offence" else ""])

func _pr_fresh() -> void:
	if _pr_base.is_empty():
		_pr_base = {"defence": defence.duplicate(), "force": force.duplicate(), "play": play.duplicate()}
	else:
		defence.assign(_pr_base.defence)
		force.assign(_pr_base.force)
		play.assign(_pr_base.play)
	if practice == "defence":
		play[1 - human_team] = PLAYS[rng.randi_range(0, PLAYS.size() - 1)]
		defence[human_team] = "zone" if rng.randf() < PR_CUP else "person"
	if practice == "offence":
		defence[1 - human_team] = "zone" if rng.randf() < PR_CUP else "person"
		if defence[1 - human_team] == "person":
			play[human_team] = "vertical" if pr_stack_n % 2 == 0 else "horizontal"
			pr_stack_n += 1
	defence_call = ["", ""]
	set_play = ""
	set_left = 0.0
	set_by = null
	dishing = false
	mark_guess = ""
	guess_lock = 0.0
	_calls_over()

const PR_PAUSE := 2.5
const PR_CHOICE_FROM := 0.4
var pr_hold := false
var pr_go := false


func pr_choosing() -> bool:
	return pr_hold and practice != "" and phase == Phase.GOAL and phase_time >= PR_CHOICE_FROM

var pr_wait_start := false
var pr_intro := ""
var _intro_pending := false


func pr_dialog_on() -> bool:
	if ttb:
		return ttb_done
	return pr_wait_start or pr_choosing()


func pr_next() -> void:
	if ttb and ttb_done:
		ttb_done = false
		ttb_tries = 0
		ttb_next_in = 0.05
		return
	if pr_wait_start:
		pr_wait_start = false
	elif pr_choosing():
		pr_go = true

func pr_advance() -> void:
	if ttb and ttb_done:
		ttb_done = false
		go_session(0)
		return
	if session_index() >= 0 and session_index() < SESSIONS.size() - 1:
		level_next = true
	if pr_wait_start and level_next:
		pr_wait_start = false
		level_go = true
		go_session(session_index() + 1)
		return
	if pr_choosing() and level_next:
		level_go = true
		pr_go = true
var pr_result := ""


func _practice_result(text: String) -> void:
	pr_result = text
	say(text)
	holder = null
	receiver = null
	pending = null
	disc.vel = Vector3.ZERO
	disc.pos = Vector3(disc.pos.x, maxf(0.05, minf(disc.pos.y, 0.05)), disc.pos.z)
	for t in 2:
		for q: PlayerState in teams[t]:
			q.role = "hold"
			q.legs = []
			q.steer = Vector3.ZERO
	set_phase(Phase.GOAL)


func _pr_count(hit: bool) -> void:
	pr_score["hits" if hit else "misses"] += 1
	pr_points.append(100.0 * pr_difficulty() if hit else 0.0)
	help_used = {}
	var sc := session_score()
	var book: Dictionary = score_book.get(_book_key(), {"best": 0, "last": 0, "plays": 0})
	book["last"] = sc
	book["best"] = maxi(int(book.get("best", 0)), sc) if pr_points.size() >= SCORE_MIN_PLAYS else int(book.get("best", 0))
	book["plays"] = int(book.get("plays", 0)) + 1
	score_book[_book_key()] = book
	pr_run[_book_key()] = sc
	_skill(String(PR_SKILL.get(practice, "practice")), hit, true)
	if hit and _has_motion():
		ramp[practice] = int(ramp.get(practice, 0)) + 1
	if hit and pr_score.hits >= LEVEL_UP and session_index() >= 0 and session_index() < SESSIONS.size() - 1:
		level_next = true

const SPEED_K := {0.25: 0.55, 0.5: 0.7, 0.75: 0.85, 1.0: 1.0}
const WIND_K := {"none": 0.85, "weak": 0.92, "strong": 0.95, "gusting": 1.0}
const WIND_MAX_FULL := 8.0
const HELP_K := {"freeze": 0.8, "path": 0.9, "simple": 0.85, "slow": 0.85, "tight": 0.85, "fixed_cam": 0.9}
var help_on := {}
var help_used := {}
const SCORE_MIN_PLAYS := 5
var pr_points: Array = []
var score_book := {}
var pr_run := {}
var pr_skills := {}
var game_skills := {}
const PR_SKILL := {"throw": "accuracy", "offence": "team offence", "defence": "defence", "defence_drill": "defence",
		"mark_drill": "marking", "leg_cut": "reading the cut", "you_cut": "cuts", "deep_time": "cuts",
		"moving_recv": "cuts", "breakaway": "flow", "swings": "swings", "cup_pop": "beating a zone",
		"cup_def": "zone defence", "wall": "zone defence", "wall_throw": "breaking the mark", "deep_def": "defence", "walk_def": "defence",
		"deep_cut": "cuts", "trap": "defence", "trap_o": "handler movement", "lanes": "defence",
		"lanes_o": "handler movement", "pepper": "reading the cut", "triangle": "reading the cut", "gates": "defence",
		"gates_o": "small-sided offence", "box3": "defence", "box3_o": "small-sided offence", "cupmove": "zone defence",
		"cupmove_o": "beating a zone", "wzone": "beating a zone"}
const ADVICE := {"forehand": "your forehand", "backhand": "your backhand", "overheads": "overhead throws (hammer, blade)",
		"floaters": "floaters and the cloud", "breaking the mark": "breaking the mark (low and high releases, pivots)",
		"hucks": "hucks: the long throw", "catching": "catching: eyes on the disc, two hands",
		"cuts": "cuts: sell, plant, explode, and time them", "reading the cut": "reading the cut: throw to the open leg",
		"defence": "defence: body position, read the thrower", "marking": "marking: keep her to the open side",
		"zone defence": "zone defence: move as a unit", "beating a zone": "beating a zone: swing, then pop and go",
		"flow": "flow: throw on the catch", "swings": "swings along the handler line",
		"handler movement": "handler movement: dumps, swings, up the line", "accuracy": "throwing accuracy",
		"team offence": "team offence: spacing and clears", "small-sided offence": "attacking in a small space",
		"the throws' commands": "the throws' commands: each one's buttons, first time"}
const SCORE_SHOWN := 3
const SKILL_MIN := 3


func pr_difficulty() -> float:
	var sp := 1.0
	for k: float in SPEED_K:
		if absf(speed_now() - k) < 0.01:
			sp = SPEED_K[k]
	var wk := ""
	if practice != "":
		wk = pr_wind_kind if pr_wind else ("none" if wind_base.length() < 0.1 else "strong")
	else:
		var wm := wind_mode_now()
		wk = "none" if wm == "none" else ("gusting" if wm == "gusting" else "strong")
	var wmax := 1.0 if practice != "" or wk == "none" else lerpf(0.92, 1.0, clampf((wind_max_now() - 2.0) / (WIND_MAX_FULL - 2.0), 0.0, 1.0))
	var help := 1.0
	var used := help_used.duplicate()
	for k: String in help_on:
		if help_on[k]:
			used[k] = true
	if practice != "" and rep_speed < 1.0:
		used["slow"] = true
	for k: String in used:
		if used[k]:
			help *= float(HELP_K.get(k, 1.0))
	return sp * float(WIND_K.get(wk, 0.85)) * wmax * help

func note_help(on: Dictionary) -> void:
	help_on = on
	for k: String in on:
		if on[k]:
			help_used[k] = true

const PR_PAIRS := {"trap": "trap_o", "trap_o": "trap", "lanes": "lanes_o", "lanes_o": "lanes", "cup_pop": "cup_def",
		"cup_def": "cup_pop", "wall": "wall_throw", "wall_throw": "wall", "deep_def": "deep_cut", "deep_cut": "deep_def",
		"gates": "gates_o", "gates_o": "gates", "box3": "box3_o", "box3_o": "box3", "cupmove": "cupmove_o",
		"cupmove_o": "cupmove", "offence": "defence", "defence": "offence", "walk_def": "moving_recv", "moving_recv": "walk_def"}


func pr_pair() -> String:
	return String(PR_PAIRS.get(practice, ""))

func pr_side() -> String:
	if practice == "throw":
		return "offence"
	return "offence" if _human_attacks() else "defence"

var sk_pending: Array = []


func _throw_skills(r: ThrowSolver.Release, to: PlayerState) -> Array:
	var k := String(r.kind)
	var out: Array = []
	if k in ["hammer", "blade", "scoober", "upside_down_backhand"]:
		out.append("overheads")
	elif k == "cloud" or k.contains("float"):
		out.append("floaters")
	elif k.contains("forehand") or k == "push":
		out.append("forehand")
	elif k.contains("backhand"):
		out.append("backhand")
	if holder != null and to != null and is_break(holder.pos, to.pos):
		out.append("breaking the mark")
	if r.huck:
		out.append("hucks")
	return out


func _sk_resolve(ok: bool) -> void:
	for k: String in sk_pending:
		_skill(k, ok, false, offence)
	sk_pending = []

func _human_body(p: PlayerState) -> bool:
	if multi():
		return _hum.has(p)
	return p != null and (p == cutter_seat or (own_on() and own_of(p.team) == p) or p == pick_of(p.team))


func session_score() -> int:
	if pr_points.is_empty():
		return 0
	var t := 0.0
	for v: float in pr_points:
		t += v
	return int(round(t / pr_points.size()))

func _book_key() -> String:
	if ttb:
		return "ttb"
	return ("throw %d" % tp_level) if practice == "throw" else practice


func _skill(k: String, ok: bool, practice_only: bool = false, team: int = -1) -> void:
	if practice_only and practice == "":
		return
	var book: Dictionary = pr_skills
	if practice == "":
		if team < 0 or not is_human(team):
			return
		if not game_skills.has(team):
			game_skills[team] = {}
		book = game_skills[team]
	var e: Array = book.get(k, [0, 0])
	book[k] = [int(e[0]) + 1, int(e[1]) + (1 if ok else 0)]

func end_practice_run() -> void:
	pr_run = {}
	pr_skills = {}

static func diagnosis(book: Dictionary) -> Array:
	var rows: Array = []
	for k: String in book:
		var e: Array = book[k]
		if int(e[0]) >= SKILL_MIN:
			rows.append([float(e[1]) / float(e[0]), k, int(e[1]), int(e[0])])
	rows.sort_custom(func(a: Array, b: Array) -> bool: return a[0] < b[0])
	var out: Array = []
	for i in mini(SCORE_SHOWN, rows.size()):
		var r: Array = rows[i]
		if float(r[0]) >= 0.8:
			break
		out.append("Work on %s (%d of %d)" % [ADVICE.get(r[1], r[1]), r[2], r[3]])
	if not rows.is_empty() and float(rows[-1][0]) >= 0.6:
		var b: Array = rows[-1]
		out.append("Strongest: %s (%d of %d)" % [String(b[1]), b[2], b[3]])
	if out.is_empty():
		out.append("Not enough plays yet to say what to work on")
	return out

func practice_report() -> Array:
	if pr_run.is_empty():
		return []
	var lines: Array = []
	var tot := 0
	for k: String in pr_run:
		lines.append("%s: %d" % [_session_title(k), int(pr_run[k])])
		tot += int(pr_run[k])
	lines.append("TOTAL %d over %d session%s (average %d of 100)" % [tot, pr_run.size(), "" if pr_run.size() == 1 else "s",
			int(round(float(tot) / pr_run.size()))])
	lines.append_array(diagnosis(pr_skills))
	return lines


func _session_title(k: String) -> String:
	if k == "ttb":
		return "The throw bundle"
	if k.begins_with("throw "):
		return "Throws %s" % k.get_slice(" ", 1)
	for i in SESSIONS.size():
		if SESSIONS[i][0] == k:
			var was := practice
			practice = k
			var n := session_name()
			practice = was
			return n.get_slice(":", 0)
	return k

func game_score(t: int) -> int:
	var parts: Array = []
	var mine_sk: Dictionary = game_skills.get(t, {})
	var thr := [0, 0]
	for k: String in ["forehand", "backhand", "overheads", "floaters"]:
		var e: Array = mine_sk.get(k, [0, 0])
		thr[0] += int(e[0])
		thr[1] += int(e[1])
	if thr[0] > 0:
		parts.append([35.0, float(thr[1]) / thr[0]])
	for kk: Array in [["catching", 15.0], ["defence", 30.0]]:
		var e2: Array = mine_sk.get(kk[0], [0, 0])
		if int(e2[0]) > 0:
			parts.append([kk[1], float(e2[1]) / int(e2[0])])
	if t >= 0:
		var mine := score[t]
		var theirs := score[1 - t]
		parts.append([20.0, 1.0 if mine > theirs else clampf(0.5 + 0.5 * float(mine - theirs) / maxf(game_to(), 1.0), 0.0, 0.9)])
	var wsum := 0.0
	var v := 0.0
	for p: Array in parts:
		wsum += float(p[0])
		v += float(p[0]) * float(p[1])
	return int(round(100.0 * v / wsum * pr_difficulty())) if wsum > 0.0 else 0

func game_report(t: int) -> Array:
	var lines: Array = ["%s: YOUR SCORE %d of 100" % [names[t], game_score(t)]]
	lines.append_array(diagnosis(game_skills.get(t, {})))
	return lines

const RAMP := [0.25, 0.5, 0.75, 1.0]
var ramp := {}
var rep_speed := 1.0


func _has_motion() -> bool:
	if practice == "throw":
		var lv: Array = TP_LEVELS[clampi(tp_level - 1, 0, TP_LEVELS.size() - 1)]
		return bool(lv[2]) or bool(lv[3])
	return practice != ""

func _set_rep_speed() -> void:
	rep_speed = 1.0

func session_index() -> int:
	if ttb:
		return -1
	if pickup and small_game:
		for i in SESSIONS.size():
			if SESSIONS[i][0] == "game4":
				return i
	for i in SESSIONS.size():
		if SESSIONS[i][0] == practice and (practice != "throw" or SESSIONS[i][1] == tp_level):
			return i
	return -1

func go_session(i: int) -> void:
	var s: Array = SESSIONS[clampi(i, 0, SESSIONS.size() - 1)]
	start_practice(s[0], s[1])


var session_time := 0.0
var session_rec := {}

func step_session(step: int) -> bool:
	var i := session_index()
	var j := (0 if step > 0 else SESSIONS.size() - 1) if i < 0 else clampi(i + step, 0, SESSIONS.size() - 1)
	if j == i:
		return false
	go_session(j)
	return true

func _level_up() -> bool:
	if not (level_next and level_go):
		return false
	level_next = false
	level_go = false
	level_ups += 1
	go_session(session_index() + 1)
	say("Next: %s" % session_name())
	return true

func session_name() -> String:
	if ttb:
		return "The throw bundle: make every throw"
	if pickup and small_game:
		return "Beginners' game: four a side, a small pitch"
	match practice:
		"throw":
			return "Throws %d: %s" % [tp_level, tp_name()]
		"offence":
			return "Offence: two whole teams"
		"defence_drill":
			return "Defence 1: a thrower and a receiver"
		"mark_drill":
			return "Mark: keep the thrower to the open side"
		"leg_cut":
			return "Cuts: throw the leg that is open"
		"breakaway":
			return "Breakaway: three on three, throw on the catch"
		"you_cut":
			return "You cut: deep, under, across; get open"
		"deep_time":
			return "You cut: time the deep cut to her catch"
		"moving_recv":
			return "You receive: walk to where the mark is not"
		"swings":
			return "Swings: forehands out, backhands back"
		"cup_pop":
			return "Against the cup: get it to the popper"
		"cup_def":
			return "In the cup: keep it from the popper"
		"wall":
			return "The wall: how far apart, and still stop it"
		"wall_throw":
			return "Through the wall: find the gap"
		"trap":
			return "Sideline trap: hold it on the line"
		"trap_o":
			return "Out of the trap: off the line and across"
		"lanes":
			return "In the lanes: keep the disc behind you"
		"lanes_o":
			return "Up the line: gain ground past the lanes"
		"pepper":
			return "Peppermill: back under, or away"
		"triangle":
			return "Triangle cuts: three cutters, hit the open one"
		"gates":
			return "Gates: two against three, hold till the third"
		"gates_o":
			return "Through the gates: beat the two before the third"
		"box3":
			return "Three boxes: held to your box, slow them as one"
		"box3_o":
			return "Past the boxes: a defender in each box"
		"game4":
			return "Beginners' game: four a side, a small pitch"
		"cupmove":
			return "Cup movement: across with it, trap it again"
		"cupmove_o":
			return "Out of the trap: off the line, keep it moving"
		"wzone":
			return "Whole zone game: seven a side, wait for the zone"
		"deep_def":
			return "Deep defence: play off her, still make the play"
		"walk_def":
			return "Walking, defence: see the thrower and your receiver"
		"deep_cut":
			return "Deep cut: beat the defender playing off you"
		"defence":
			return "Defence 2: two whole teams"
	return ""

func mark_side() -> Vector3:
	var d: int = dir[offence]
	var right := Vector3(d, 0, 0).cross(Vector3.UP)
	var f: String = "middle" if defence[1 - offence] == "zone" else force_now(1 - offence)
	var hz := holder.pos.z if holder != null else disc.pos.z
	var lateral := Vector3.ZERO
	if (strike_left[1 - offence] > 0.0 or (mark_pose_now() == "strike" and defence[1 - offence] != "zone")) and f != "straight":
		var forced := mark_side_force(f, right, hz)
		return (Vector3(d, 0, 0) - forced * 0.6).normalized()
	match f:
		"forehand":
			lateral = -right
		"backhand":
			lateral = right
		"middle":
			lateral = Vector3(0, 0, signf(hz)) if absf(hz) > ZONE_MIDDLE else _middle_mark(right)
		"straight":
			return Vector3(d, 0, 0)
		"trap":
			lateral = Vector3(0, 0, -signf(hz)) if hz != 0.0 else -right
	return (Vector3(d * 0.6, 0, 0) + lateral * 1.4).normalized()

func mark_side_force(f: String, right: Vector3, hz: float) -> Vector3:
	match f:
		"forehand":
			return -right
		"backhand":
			return right
		"middle":
			return Vector3(0, 0, signf(hz)) if absf(hz) > ZONE_MIDDLE else _middle_mark(right)
		"trap":
			return Vector3(0, 0, -signf(hz)) if hz != 0.0 else -right
	return Vector3.ZERO

const MID_HANDLER := 20.0
var _mid_holder: PlayerState = null
var _mid_lat := Vector3.ZERO
func _middle_mark(right: Vector3) -> Vector3:
	if defence[1 - offence] == "zone" or holder == null:
		return -right
	if _mid_holder == holder:
		return _mid_lat
	_mid_holder = holder
	_mid_lat = -right
	var d: int = dir[offence]
	var best: PlayerState = null
	for q: PlayerState in teams[offence]:
		if q == holder or q.benched or (q.pos.x - holder.pos.x) * d > 3.0 or q.pos.distance_to(holder.pos) > MID_HANDLER:
			continue
		if best == null or q.pos.distance_to(holder.pos) < best.pos.distance_to(holder.pos):
			best = q
	if best != null and absf(best.pos.z - holder.pos.z) > 1.0:
		_mid_lat = Vector3(0, 0, -signf(best.pos.z - holder.pos.z))
	return _mid_lat

func is_break(from: Vector3, to: Vector3) -> bool:
	var m := _marker()
	if m == null or m.pos.distance_to(from) > COUNT_RANGE or mark_off():
		return false
	var v := Vector3(to.x - from.x, 0, to.z - from.z)
	var side := Vector3(0, 0, signf(mark_side().z))
	return v.length() > 0.1 and v.normalized().dot(side) > 0.45

func mark_straight() -> bool:
	return absf(mark_side().z) < 0.1

func mark_can_block(r: ThrowSolver.Release) -> bool:
	if holder == null:
		return false
	var ms := mark_side()
	if absf(ms.z) < 0.1:
		return true
	var side := float(ThrowSolver.KINDS[r.kind][4]) * holder.hand() if ThrowSolver.KINDS.has(r.kind) else 0.0
	var right := Vector3(dir[offence], 0, 0).cross(Vector3.UP)
	return (right * signf(side)).z * ms.z > 0.0

const AROUND_DEG := [40.0, 90.0]
const COVER_K := [0.4, 1.6]
const POSE_DIST := {"": MARK_DIST, "tight": DISC_SPACE, "strike": MARK_DIST, "deny_high": 2.6}
const POSE_HAND := {"": {"flat": 1.0, "low": 0.6, "float": 0.5, "high": 0.4},
		"tight": {"flat": 1.6, "low": 1.6, "float": 0.8, "high": 0.0},
		"strike": {"flat": 1.0, "low": 0.6, "float": 0.5, "high": 0.4},
		"deny_high": {"flat": 0.5, "low": 0.2, "float": 1.6, "high": 1.6}}
const POSE_NAMES := {"": "ordinary", "tight": "Tight and low", "strike": "Strike: the force side",
		"deny_high": "Deny high: stepped back"}
const POSE_EVERY := 3.0
const POSE_SHARE := {"tight": 0.2, "strike": 0.15, "deny_high": 0.15}
var mark_pose := ["", ""]
var _pose_t := 0.0

func mark_pose_now() -> String:
	var m := _marker()
	return "" if m == null else String(mark_pose[m.team])

func mark_pose_seen() -> String:
	return mark_pose_now()

func mark_dist() -> float:
	return float(POSE_DIST.get(mark_pose_now(), MARK_DIST))

static func mark_class(r: ThrowSolver.Release) -> String:
	if r.kind.begins_with("high_") or r.kind in ["hammer", "blade", "scoober", "upside_down_backhand"] or r.high > 0.3:
		return "high"
	if r.kind == "cloud" or r.floaty > 0.0 or r.touch:
		return "float"
	if r.kind.begins_with("low_") or r.bounce > 0.0:
		return "low"
	return "flat"

func set_mark_pose(t: int, pose: String) -> String:
	if t < 0 or offence == t:
		return ""
	mark_pose[t] = "" if mark_pose[t] == pose else pose
	say("#%d: %s" % [human.number if human != null else 0, POSE_NAMES[mark_pose[t]]])
	return String(mark_pose[t])

const HELP_EVERY := 0.5
const HELP_OPEN := 3.0
const HELP_RANGE := 22.0
const HELP_COMING := 1.5
const HELP_HOLD := 1.5
const HELP_AGAIN := 4.0
const HELP_GAP := 1.5
const HELP_SHOW := 2.0
var help_call := {}
var _help_t := 0.0
var _help_said := {}


func _help_calls(dt: float) -> void:
	_help_t -= dt
	if _help_t > 0.0:
		return
	_help_t = HELP_EVERY
	var m := _marker()
	if m == null or holder == null or defence[m.team] == "zone" or m.pos.distance_to(holder.pos) > COUNT_RANGE:
		return
	if not help_call.is_empty() and clock - float(help_call.t) < HELP_GAP:
		return
	var d: int = dir[offence]
	var ms := mark_side()
	var brk := signf(ms.z)
	var face := Vector3(holder.pos.x - m.pos.x, 0, holder.pos.z - m.pos.z)
	if face.length() < 0.1:
		return
	var m_right := face.normalized().cross(Vector3.UP)
	var best: PlayerState = null
	var best_free := HELP_OPEN
	for q: PlayerState in teams[offence]:
		if q == holder or q.benched or q.pos.distance_to(holder.pos) > HELP_RANGE or (q.pos.x - holder.pos.x) * d < -2.0:
			continue
		var free := 1e9
		for o: PlayerState in teams[m.team]:
			if not o.benched:
				free = minf(free, o.pos.distance_to(q.pos))
		if free > best_free:
			best_free = free
			best = q
	if best == null:
		return
	var text := ""
	var side := 0
	var lat := (best.pos.z - holder.pos.z) * brk
	var to_thrower := Vector3(holder.pos.x - best.pos.x, 0, holder.pos.z - best.pos.z)
	var coming := to_thrower.length() > 0.1 and best.vel.dot(to_thrower.normalized()) >= HELP_COMING
	if brk != 0.0 and lat >= INSIDE_W and mark_around() < 0.6:
		text = "No around!"
	elif coming:
		side = 1 if (best.pos - m.pos).dot(m_right) > 0.0 else -1
		text = "Coming up on your %s!" % ("right" if side > 0 else "left")
	if text == "" or clock - float(_help_said.get(text, -1e9)) < HELP_AGAIN:
		return
	var by: PlayerState = null
	for o: PlayerState in teams[m.team]:
		if o != m and not o.benched and (by == null or o.pos.distance_to(best.pos) < by.pos.distance_to(best.pos)):
			by = o
	if by == null:
		return
	_help_said[text] = clock
	help_call = {"text": text, "side": side, "by": by, "t": clock}
	say("#%d: %s" % [by.number, text])
	if not _is_h(m) or not is_human(m.team):
		var want := 1.0
		if side != 0:
			var on_break := (best.pos.z - holder.pos.z) * brk > 1.0
			if not on_break:
				return
			want = 1.0 if lat >= INSIDE_W else -1.0
		mark_lean[m.team] = want
		_lean_t = HELP_HOLD

func help_call_shown() -> Dictionary:
	if help_call.is_empty() or clock - float(help_call.t) > HELP_SHOW or human == null or human != _marker():
		return {}
	return help_call

func _ai_mark_pose(dt: float) -> void:
	var m := _marker()
	if m == null or phase != Phase.HOLD:
		return
	if _is_h(m) and is_human(m.team):
		return
	_pose_t -= dt
	if _pose_t > 0.0:
		return
	_pose_t = POSE_EVERY
	var u := pose_rng.randf()
	var pose := ""
	var shares: Dictionary = POSE_SHARE.duplicate()
	var over := leaning(m.team, "overhead")
	if over > 0.0:
		var more := LEARN_POSE * over
		shares["deny_high"] = float(shares["deny_high"]) + more
		shares["tight"] = maxf(0.0, float(shares["tight"]) - more * 0.5)
	for k: String in shares:
		u -= float(shares[k])
		if u < 0.0:
			pose = k
			break
	if pose == "deny_high" and defence[m.team] == "zone":
		pose = ""
	mark_pose[m.team] = pose
const MARK_LEAN := 20.0
const LEAN_EVERY := 0.6
const INSIDE_W := 6.0
const THREAT_RANGE := 25.0
var mark_lean := [0.0, 0.0]
var _lean_t := 0.0

func mark_around() -> float:
	var m := _marker()
	if m == null or holder == null:
		return 0.5
	var ms := mark_side()
	if absf(ms.z) < 0.1:
		return 0.5
	var off := Vector3(m.pos.x - holder.pos.x, 0, m.pos.z - holder.pos.z)
	if off.length() < 0.3:
		return 0.5
	var ang := rad_to_deg(atan2(off.z * signf(ms.z), off.x * dir[offence]))
	return clampf((ang - AROUND_DEG[0]) / (AROUND_DEG[1] - AROUND_DEG[0]), 0.0, 1.0)

func cover_k(inside: bool) -> float:
	var a := mark_around()
	return lerpf(COVER_K[0], COVER_K[1], (1.0 - a) if inside else a)

func _mark_leaned(p: PlayerState, dt: float) -> Vector3:
	var ms := mark_side()
	if absf(ms.z) < 0.1 or _is_h(p) or holder == null or defence[p.team] == "zone":
		return ms
	_lean_t -= dt
	if _lean_t <= 0.0:
		_lean_t = LEAN_EVERY
		var d: int = dir[offence]
		var brk := signf(ms.z)
		var inside := 0.0
		var around := 0.0
		for q: PlayerState in teams[offence]:
			if q == holder or q.benched or q.pos.distance_to(holder.pos) > THREAT_RANGE:
				continue
			var lat := (q.pos.z - holder.pos.z) * brk
			if lat < 1.0 or (q.pos.x - holder.pos.x) * d < -2.0:
				continue
			var free := 8.0
			for o: PlayerState in teams[p.team]:
				if o != p and not o.benched:
					free = minf(free, o.pos.distance_to(q.pos))
			if lat < INSIDE_W:
				inside += free
			else:
				around += free
		var want := 0.0 if inside + around < 0.5 else (around - inside) / (around + inside)
		mark_lean[p.team] = want
	var lean := deg_to_rad(MARK_LEAN * float(mark_lean[p.team]))
	var f := Vector3(dir[offence], 0, 0)
	var l := Vector3(0, 0, signf(ms.z))
	var ang := atan2(ms.dot(l), ms.dot(f)) + lean
	return (f * cos(ang) + l * sin(ang)).normalized()


func _throw(r: ThrowSolver.Release, to: PlayerState) -> void:
	_pop_on_swing(r, to)
	var pressure := 1.0
	var marker := _marker()
	var human_marked := _human_marking()
	var o_class := o_throw_of(r, holder.pos, to)
	var breaking := is_break(holder.pos, r.arrival)
	var blockable := mark_can_block(r)
	var straight := mark_straight()
	var marked := marker != null and marker.pos.distance_to(holder.pos) < COUNT_RANGE and not mark_off()
	last_break = breaking
	last_gain = (r.arrival.x - holder.pos.x) * dir[offence]
	if marked:
		pressure = 2.2 if breaking else 1.6
	if r.kind == "lefty_forehand":
		pressure *= LEFTY_ERROR
	pressure *= holder.inner.shake()
	var aim_len := r.arrival.distance_to(holder.pos)
	var long_k := 1.0 + maxf(aim_len - HUCK_ERR_FROM, 0.0) / 10.0 * HUCK_ERR_PER * (1.0 + wind.length() / HUCK_ERR_WIND)
	if r.power:
		long_k *= POWER_ERR
	var yaw_err := rng.randfn(0.0, deg_to_rad(1.0) * pressure * long_k)
	var speed_err := 1.0 + rng.randfn(0.0, 0.015 * pressure * long_k)
	if practice == "throw" and tp_basket() and basket_locked:
		yaw_err = 0.0
		speed_err = 1.0
	if scripted:
		yaw_err = 0.0
		speed_err = 1.0
	basket_locked = false
	var aimed := r.arrival.distance_to(holder.pos)
	var aimed_at := Vector3(r.arrival.x, 0, r.arrival.z)
	var s := r.state
	var s0 := s.copy()
	s.turn(yaw_err)
	s.vel *= speed_err
	r.path = DiscFlight.simulate(s, ThrowSolver.SOLVE_DT, 0.0, 12.0, wind)
	var flat_to := Vector3(aimed_at.x - holder.pos.x, 0, aimed_at.z - holder.pos.z)
	if flat_to.length() > 0.1 and ThrowSolver._dips(r.path, holder.pos, flat_to.normalized(), aimed - 0.5):
		s = s0
		s.turn(yaw_err)
		r.path = DiscFlight.simulate(s, ThrowSolver.SOLVE_DT, 0.0, 12.0, wind)
	r.arrival = r.path[-1][1]
	var who := holder
	release = r
	if free_throw and human_threw and not is_pull and aimed_at == null:
		var again := _best_receiver(r, who)
		if again != null and again != to:
			if to != null and to.role == "receive":
				to.role = "stack"
			to = again
		chase_in = CHASE_EVERY
	_release(who, r, to)
	aim_spot = aimed_at
	if to != null:
		last_aim = {"recv_d": to.pos.distance_to(aimed_at), "recv_v": to.vel.length(), "flight": r.flight_time}
	stats.throws += 1
	_pstat(who, "throws")
	stats["throws%d" % offence] = stats.get("throws%d" % offence, 0) + 1
	stats["k%d_%s" % [offence, r.kind]] = stats.get("k%d_%s" % [offence, r.kind], 0) + 1
	for f: String in (["touch"] if r.touch else []) + (["io"] if r.inside_out else []):
		stats["k%d_%s" % [offence, f]] = stats.get("k%d_%s" % [offence, f], 0) + 1
	var band := "len%d_%s" % [offence, "short" if aimed < 15.0 else ("medium" if aimed < 30.0 else "long")]
	stats[band] = stats.get(band, 0) + 1
	last_band = band
	stats["hold%d" % offence] = stats.get("hold%d" % offence, 0.0) + hold_time
	if not scripted and _guess_blocks(r, who, o_class, human_marked, blockable, straight):
		return
	if defence[1 - offence] == "zone":
		var cup := cup_blocker(who.pos, r.path)
		var cup_k := THROUGH_BLOCK_K if r.kind.begins_with("low_") or r.inside_out else 1.0
		if cup != null and not scripted and rng.randf() < float(tune.cup_block) * cup_k:
			stats.blocks += 1
			say("%s #%d blocks it in the cup" % [names[1 - offence], cup.number])
			_pstat(cup, "blocks")
			_blocked(who)
			_turnover(Vector3(cup.pos.x, 0, cup.pos.z), "cup block")
			return
	var hand := float(tune.hand_block) * (float(tune.zone_hand) if defence[1 - offence] == "zone" else 1.0)
	var pose := mark_pose_now() if marked else ""
	var cls := mark_class(r)
	hand *= float(POSE_HAND[pose][cls])
	if cls == "high" and defence[1 - offence] == "zone":
		hand *= 1.0 + LEARN_JUMP * leaning(1 - offence, "overhead")
	if r.inside_out:
		hand *= 0.0 if straight else IO_HAND * cover_k(true)
	elif r.kind == "lefty_forehand":
		hand *= LEFTY_HAND
	if not r.inside_out and not straight:
		hand *= cover_k(false)
	if no_break_on():
		hand *= NO_BREAK_HAND
	if not is_human(1 - offence):
		var fv := fav(1 - offence, who)
		var fl := Vector2(r.arrival.x - who.pos.x, r.arrival.z - who.pos.z).length()
		if not fv.is_empty() and fv.key == fav_key(r.kind, r.inside_out, r.outside_in and r.kind != "hammer", fl >= FAV_HUCK):
			hand *= 1.0 + FAV_HAND * float(fv.lean)
	var inside_brk := breaking and r.inside_out and not straight and not blockable
	var striking := false
	if hand_dbg:
		print("HAND #%d kind %s io %s marked %s blockable %s breaking %s inside_brk %s straight %s hand %.3f" % [who.number, r.kind, r.inside_out, marked, blockable, breaking, inside_brk, straight, hand])
	if marked and not scripted and (blockable or inside_brk) and rng.randf() < hand:
		stats.blocks += 1
		say("%s #%d gets a hand to the %s" % [names[1 - offence], marker.number, "throw to the force side" if striking else "break throw"])
		_highlight("Hand block", marker, HL_HAND)
		_pstat(marker, "blocks")
		_blocked(who)
		_turnover(Vector3(who.pos.x, 0, who.pos.z) + mark_side(), "hand block")
		return
	var dished := dishing
	dishing = false
	set_phase(Phase.FLIGHT)
	if to != null:
		to.role = "receive"
		to.goal = _catch_spot(to, r)
	if not dished and to != null and not is_human(offence) and who.idx < HANDLERS and o_style(offence) == "handler" \
			and defence[1 - offence] != "zone" and set_play == "" and aimed < GIVE_GO_LEN and not is_pull:
		var open2 := -signf(mark_side().z) if absf(mark_side().z) > 0.1 else 1.0
		who.role = "cut"
		who.legs = [{"to": _in_field(Vector3(who.pos.x + dir[offence] * GO_AHEAD * 0.75, 0, who.pos.z + open2 * 3.0)),
				"t": LEG_MAX}]
		who.goal = who.legs[0].to
		who.timer = rng.randf_range(OPEN_AFTER[0], OPEN_AFTER[1])
		stats["give_go"] = stats.get("give_go", 0) + 1
	if dished:
		var open := -signf(mark_side().z) if absf(mark_side().z) > 0.1 else 1.0
		who.role = "set_go"
		who.timer = 3.0
		who.goal = Vector3(clampf(who.pos.x + dir[offence] * GO_AHEAD, -Field.pitch_l + 2.0, Field.pitch_l - 2.0), 0,
				clampf(who.pos.z + open * 3.0, -Field.pitch_w + 2.0, Field.pitch_w - 2.0))
		set_left = 3.0
	say("%s #%d %s to #%d" % [names[offence], who.number, r.kind if r.speed < ThrowSolver.HUCK_OVER else r.kind + " huck",
			to.number if to else 0])

func cup_blocker(from: Vector3, path: Array) -> PlayerState:
	for q: PlayerState in teams[1 - offence]:
		if q.role == "mark" or q.pos.distance_to(from) > CUP_RANGE:
			continue
		if _through_cup_at(q.pos, from, path):
			return q
	return null

static func _through_cup_at(at_q: Vector3, from: Vector3, path: Array, reach: float = CUP_REACH) -> bool:
	for e in path:
		var at: Vector3 = e[1]
		var flat := Vector3(at.x, 0, at.z)
		if flat.distance_to(Vector3(from.x, 0, from.z)) > CUP_RANGE + CUP_REACH:
			break
		if at.y < 2.4 and flat.distance_to(Vector3(at_q.x, 0, at_q.z)) < reach:
			return true
	return false

const CUP_READ := 0.4
func _cup_snapshot() -> Array:
	var out: Array = []
	if defence[1 - offence] != "zone" or holder == null:
		return out
	for q: PlayerState in teams[1 - offence]:
		if not q.benched and q.role != "mark" and q.pos.distance_to(holder.pos) <= CUP_RANGE + 1.0:
			out.append(Vector3(q.pos.x + q.vel.x * 0.35, 0, q.pos.z + q.vel.z * 0.35))
	return out

func _ttb_weigh_one(plan: Dictionary, path: Array, w: float, mark_k: float = 1.0, kind: String = "") -> Dictionary:
	var extra := float(plan.get("extra", 0.0))
	var rw := float(plan.get("react_wind", -1.0))
	var res := ThrowBundle.weigh(path, w + extra, plan.defs, plan.recv, plan.react, rw + extra if rw >= 0.0 else rw, mark_k)
	if res.ok and kind in ["hammer", "scoober"]:
		var rv: Dictionary = plan.recv
		var run := clampf(maxf(float(rv.get("v0", 0.0)), float(rv.get("pace", 0.0)) if not rv.has("acc") else 0.0) / DROP_STRIDE_V, 0.0, 1.0)
		res.score = float(res.score) - 2.0 * ThrowBundle.NEAR_D_W * (DROP_HAMMER if kind == "hammer" else DROP_SCOOBER) * run
	if res.ok:
		for c: Vector3 in plan.get("cup", []):
			if _through_cup_at(c, plan.from, path, CUP_REACH + CUP_READ):
				res.ok = false
				res.why = "through the cup"
				break
	return res

func cloud_dump(aim: Vector3, picked: PlayerState = null) -> Array:
	if holder == null or defence[1 - offence] != "zone":
		return []
	if _behind(aim) and through_cup(holder.pos, aim):
		var to := picked
		if to == null:
			var near := _nearest(offence, aim, holder)
			if near != null and Vector3(near.pos.x, 0, near.pos.z).distance_to(Vector3(aim.x, 0, aim.z)) < AIM_AT:
				to = near
		return [aim, to]
	var dump := dump_target()
	if dump != null and through_cup(holder.pos, dump.pos):
		return [dump.pos, dump]
	return []

func through_cup(from: Vector3, spot: Vector3) -> bool:
	var a := Vector3(from.x, 0, from.z)
	var v := Vector3(spot.x, 0, spot.z) - a
	var n := v.length()
	if n < 0.1:
		return false
	for q: PlayerState in teams[1 - offence]:
		if q.role == "mark" or q.pos.distance_to(a) > CUP_RANGE:
			continue
		var along := clampf((q.pos - a).dot(v / n), 0.0, minf(n, CUP_RANGE))
		if (a + v / n * along).distance_to(q.pos) < CUP_REACH + 0.3:
			return true
	return false

func _ring_through(spot: Vector3) -> bool:
	if holder == null or (spot.x - holder.pos.x) * dir[offence] < 3.0 or spot.distance_to(holder.pos) > THROUGH_RANGE:
		return false
	var g := cup_gap(holder.pos, spot)
	return g >= THROUGH_GAP and g < THROUGH_RING

func _over_family(f: Variant) -> bool:
	if not f is Array:
		return false
	var k := String(ThrowBundle.opts_for(ThrowBundle.row(String(f[0])), float(f[1]))[0])
	return k in ["hammer", "scoober", "blade", "cloud", "upside_down_backhand"] or k.begins_with("high_") \
			or String(f[0]) == "floater"

func _through_family(f: Variant) -> bool:
	if not f is Array:
		return false
	var ko: Array = ThrowBundle.opts_for(ThrowBundle.row(String(f[0])), float(f[1]))
	var o: Dictionary = ko[1]
	return String(ko[0]).begins_with("low_") or o.get("io", false) or float(o.get("bounce", 0.0)) > 0.0

func cup_gap(from: Vector3, spot: Vector3) -> float:
	var a := Vector3(from.x, 0, from.z)
	var v := Vector3(spot.x, 0, spot.z) - a
	var n := v.length()
	var gap := 99.0
	if n < 0.1:
		return gap
	for q: PlayerState in teams[1 - offence]:
		if q.role == "mark" or q.benched or q.pos.distance_to(a) > CUP_RANGE:
			continue
		var along := clampf((q.pos - a).dot(v / n), 0.0, minf(n, CUP_RANGE))
		gap = minf(gap, (a + v / n * along).distance_to(Vector3(q.pos.x, 0, q.pos.z)))
	return gap

func _catch_spot(p: PlayerState, r: ThrowSolver.Release) -> Vector3:
	return _box_spot(p, _catch_spot_read(p, r))

const EST_SURE := 0.3
const EST_WIND := 0.12
const EST_GUST := 1.0
const EST_FADE := 1.0
const EST_LAST := 0.25
const BOX_R := 0.8
const BOX_THERE := 0.5
const BOX_HOLD := 1.6
var box_first: Array = []
var box_holding := {}
var box_at := Vector3.INF
var est_err := {}
var box_rng := RandomNumberGenerator.new()
var est_on := true


func _box_spot(p: PlayerState, spot: Vector3) -> Vector3:
	box_holding.erase(p)
	if est_err.is_empty() or is_pull or not est_err.has(p):
		return spot
	var left := (release.flight_time - disc.time) if release != null and phase == Phase.FLIGHT else EST_FADE
	var to_box := Vector2(p.pos.x - box_at.x, p.pos.z - box_at.z).length() if box_at != Vector3.INF else INF
	if not ((to_box / p.speed < left - 0.3 or to_box < BOX_HOLD) and _box_contested(p)):
		return spot
	spot = box_at + est_err[p] * clampf(left / EST_FADE, EST_LAST, 1.0)
	box_holding[p] = true
	if box_first.is_empty() and Vector2(p.pos.x - spot.x, p.pos.z - spot.z).length() < BOX_THERE:
		box_first = [p]
	if not box_first.is_empty():
		var q: PlayerState = box_first[0]
		if q != p and q.team != p.team:
			var off := Vector3(spot.x - q.pos.x, 0, spot.z - q.pos.z)
			if off.length() < BOX_R:
				var mine := Vector3(p.pos.x - q.pos.x, 0, p.pos.z - q.pos.z)
				mine = mine.normalized() if mine.length() > 0.1 else Vector3(1, 0, 0)
				var way := mine
				if release != null and release.path.size() > 2:
					var a: Vector3 = release.path[-2][1]
					var b: Vector3 = release.path[-1][1]
					if Vector2(b.x - a.x, b.z - a.z).length() > 0.01:
						way = Vector3(b.x - a.x, 0, b.z - a.z).normalized()
				var side := (mine - way * mine.dot(way))
				spot = q.pos + (way + side.normalized() * 0.35 if side.length() > 0.05 else way).normalized() * BOX_R
	return spot

const BOX_NEAR := 3.0
func _box_contested(p: PlayerState) -> bool:
	if receiver == null or not _settled(receiver) or Vector2(receiver.pos.x - box_at.x, receiver.pos.z - box_at.z).length() > BOX_NEAR:
		return false
	for q: PlayerState in teams[1 - p.team]:
		if not q.benched and Vector2(q.pos.x - box_at.x, q.pos.z - box_at.z).length() < BOX_NEAR:
			return true
	return false

const BOX_Y := 2.0
func _draw_estimates(r: ThrowSolver.Release) -> void:
	est_err.clear()
	box_first = []
	box_holding.clear()
	box_at = Vector3.INF
	if r == null or is_pull or r.flight_time < SET_HANG or practice == "throw" or not est_on:
		return
	box_at = Vector3(r.arrival.x, 0, r.arrival.z)
	for i in range(1, r.path.size()):
		var a: Vector3 = r.path[i - 1][1]
		var b: Vector3 = r.path[i][1]
		if a.y > BOX_Y and b.y <= BOX_Y:
			box_at = Vector3(b.x, 0, b.z)
			break
	var sigma := EST_SURE + EST_WIND * wind_base.length() * (1.0 + EST_GUST * gust)
	for t in 2:
		for q: PlayerState in teams[t]:
			if not q.benched:
				var a := box_rng.randf() * TAU
				est_err[q] = Vector3(cos(a), 0, sin(a)) * absf(box_rng.randfn(0.0, sigma))

func _turn_cost(p: PlayerState, at: Vector3) -> float:
	var v := Vector3(p.vel.x, 0, p.vel.z)
	var to := Vector3(at.x - p.pos.x, 0, at.z - p.pos.z)
	if v.length() < ThrowBundle.IN_STRIDE or to.length() < 0.3:
		return 0.0
	var dir := to.normalized()
	var along := v.dot(dir)
	return ((v - dir * along).length() + maxf(0.0, -along)) / p.decel


func _catch_spot_read(p: PlayerState, r: ThrowSolver.Release) -> Vector3:
	var now := disc.time if phase in [Phase.FLIGHT, Phase.PULL] else 0.0
	var start_lag := 0.3 * (1.0 - clampf(p.vel.length() / p.speed, 0.0, 1.0))
	if not is_pull and last_band.ends_with("long"):
		return Vector3(r.arrival.x, 0, r.arrival.z)
	var best := Vector3(r.arrival.x, 0, r.arrival.z)
	var best_late := 1e9
	catch_spare = 0.0
	catch_dir = Vector3.ZERO
	var prev_q := Vector3.INF
	var top := p.height * PULL_CHEST + 0.1 if is_pull else CATCH_TOP - 0.2
	for e in r.path:
		var t: float = e[0] - now
		var q: Vector3 = e[1]
		var was := prev_q
		prev_q = q
		if t < 0.05 or q.y > top or q.y < 0.3:
			continue
		var flat := Vector3(q.x, 0, q.z)
		var late := (p.pos.distance_to(flat) - REACH * 0.6) / p.speed + start_lag + _turn_cost(p, flat) - t
		if late <= 0.0:
			catch_spare = -late
			if was != Vector3.INF:
				catch_dir = Vector3(q.x - was.x, 0, q.z - was.z).normalized()
			return flat
		if late < best_late:
			best_late = late
			best = flat
	return best

func _fly(dt: float) -> void:
	if rolling:
		_roll_step(dt)
		return
	var prev := disc.pos
	if not pop.is_empty():
		if _pop_step(dt):
			return
	else:
		DiscFlight.step(disc, dt, wind)
	if practice == "throw" and _tp_fly():
		return
	if Field.in_bounds(disc.pos):
		last_in = Vector3(disc.pos.x, 0, disc.pos.z)
	_free_chase(dt)
	_awareness()
	if receiver != null and disc.pos.y < CATCH_TOP and disc.time > 0.25:
		var rd := Vector2(receiver.pos.x - disc.pos.x, receiver.pos.z - disc.pos.z).length()
		if rd < recv_closest:
			recv_closest = rd
			recv_closest_at = [disc.pos.y, disc.time, receiver.vel.length(), disc.vel.length()]
	if not deflect.is_empty() and int(deflect.n) < 2 and disc.time >= float(deflect.until) and cannot_catch.has(deflect.by):
		cannot_catch.erase(deflect.by)
	if _greatest_check():
		return
	if _set_block():
		return
	if disc.time > CATCH_FROM and disc.pos.y >= CATCH_TOP and not is_pull:
		_jumps()
		var hi := _leap_catch()
		if hi != null and (scripted and (hi.team != offence or cannot_catch.has(hi))):
			hi = null
		if hi != null and _over_out() and (hi.team != offence or not Field.in_bounds(hi.pos)):
			hi = null
		if hi != null and not _glass_between(hi):
			if hi.team == offence:
				_caught(hi, "")
			else:
				def_how = "leap"
				_defended(hi)
			return
	var layouts_before := layouts
	if disc.time > CATCH_FROM and disc.pos.y < CATCH_TOP and disc.pos.y > 0.05:
		var over := _over_out()
		var no_d := over or scripted
		var off_c := _catcher(offence)
		if over and off_c != null and not Field.in_bounds(off_c.pos):
			off_c = null
		var def_c: PlayerState = null if is_pull or disc.time < DEF_FROM or no_d else _catcher(1 - offence)
		def_how = "catcher"
		if def_c == null and not is_pull and not no_d and disc.time >= DEF_FROM and _dive_reaches():
			def_c = dive_by
			def_how = "hdive"
		var pr := practice != "" and not is_pull
		var eff := not is_pull and not no_d
		var bid_top := PR_BID_TOP if pr else LAYOUT_TOP
		_jumps()
		if off_c == null and not over and disc.vel.y < 0.0 and disc.pos.y < bid_top:
			off_c = _layout(offence, LAYOUT_CHANCE * (PR_BID if pr else 1.0))
			if off_c != null:
				say("Layout! #%d" % off_c.number)
				layouts += 1
				layout_by = off_c
		if off_c == null and receiver != null and not is_pull and disc.pos.y < CATCH_TOP - 0.3 \
				and Vector2(receiver.pos.x - disc.pos.x, receiver.pos.z - disc.pos.z).length() < BID_REACH \
				and _passing(receiver) and (not over or Field.in_bounds(receiver.pos)) and not cannot_catch.has(receiver) \
				and rng.randf() < BID_CHANCE:
			off_c = receiver
		if off_c == null and not over:
			off_c = _last_bid()
		if def_c == null and eff and disc.time >= DEF_FROM and disc.pos.y < CATCH_TOP - 0.3:
			def_c = _pr_def_stretch()
			def_how = "stretch"
			_def_dive(def_c, off_c)
		if def_c == null and eff and disc.time >= DEF_FROM and disc.pos.y >= CATCH_TOP - 0.3:
			def_c = _jump_bat()
			def_how = "bat"
		if def_c == null and not is_pull and not no_d and disc.vel.y < 0.0 and disc.pos.y < LAYOUT_TOP:
			def_c = _layout(1 - offence, LAYOUT_CHANCE * 0.5 * _def_layout_k())
			def_how = "layout"
			if def_c != null and off_c == null:
				layouts += 1
				layout_by = def_c
		if off_c != null and def_c != null and _def_rd(def_c) < _flat_d(off_c):
			off_c = null
		if off_c != null and def_c == null and eff and disc.time >= DEF_FROM:
			def_c = _jump_ball(off_c)
			if def_c != null:
				def_how = "jump ball"
				off_c = null
		if off_c != null and def_c == null and eff and disc.time >= DEF_FROM:
			def_c = _pr_contest()
			def_how = "contest"
			if def_c != null:
				_def_dive(def_c, null)
				off_c = null
		if off_c != null:
			_caught(off_c, "dive" if off_c == layout_by and layouts > layouts_before else
					("stretch" if off_c == receiver and _flat_d(off_c) > REACH else ""))
			return
		if def_c != null:
			_defended(def_c)
			return
		if _tip_away():
			return
	if disc.pos.y <= 0.0:
		disc.pos.y = 0.0
		_grounded(prev)

const SET_HANG := 1.5
const SET_MOVED := 2.5
const BOX_WIN := 0.7
const BOX_ROUND := 1.0
var set_judged := false
var set_blocks := 0
var box_catches := 0
var box_log := false
var set_rule := true
func _set_block() -> bool:
	if set_judged or not set_rule or is_pull or scripted or receiver == null or practice == "throw" or disc.time < SET_HANG \
			or disc.vel.y >= 0.0 or disc.pos.y > CATCH_TOP or _over_out():
		return false
	var best: PlayerState = null
	for q: PlayerState in teams[1 - offence]:
		if q.benched or not knows_up(q) or not _settled(q) or _flat_d(q) > float(tune.def_reach) + 0.3 + BOX_ROUND:
			continue
		if best == null or _flat_d(q) < _flat_d(best):
			best = q
	if _flat_d(receiver) > REACH + 0.3 and (best == null or _flat_d(best) > float(tune.def_reach) + 0.3):
		return false
	set_judged = true
	if box_log:
		print("BOX recv #%d %.2f m settled %s role %s goal-off %.2f; def %s; y %.2f; first %s; box_at off %.2f" % [receiver.number, _flat_d(receiver), _settled(receiver), receiver.role, receiver.goal.distance_to(box_at) if box_at != Vector3.INF else -1.0, ("%.2f m" % _flat_d(best)) if best else "none", disc.pos.y, "none" if box_first.is_empty() else ("recv" if box_first[0] == receiver else "def"), Vector2(disc.pos.x - box_at.x, disc.pos.z - box_at.z).length() if box_at != Vector3.INF else -1.0])
	if best == null or not _settled(receiver) or _flat_d(receiver) > REACH + 0.5 + BOX_ROUND:
		return false
	if _def_rd(best) > float(tune.def_reach) + BOX_ROUND:
		return false
	var d_first := _flat_d(best) <= _flat_d(receiver)
	var d_wins := (box_rng.randf() < BOX_WIN) == d_first
	if d_wins:
		set_blocks += 1
		say("#%d, %s, gets a hand to it" % [best.number, "boxing out" if d_first else "round her"])
		def_how = "set"
		_defended(best)
	else:
		box_catches += 1
		_caught(receiver, "")
	return true

func _settled(p: PlayerState) -> bool:
	var then := p.seen_at(SETTLED_TICKS)
	return Vector2(p.pos.x - then.x, p.pos.z - then.z).length() < SET_MOVED


const SETTLED_TICKS := 106

func _over_out() -> bool:
	return not is_pull and not Field.in_bounds(Vector3(disc.pos.x, 0, disc.pos.z))

const GREATEST_REACH := 2.6
const GREATEST_LINE := 2.0
const GREATEST_OUT := 2.0
const GREATEST_TOP := 2.4
const GREATEST_FLIP := 0.25
const GREATEST_MATE := 20.0
const GREATEST_CHANCE := 0.3
const GREATEST_AIR := 0.75
const GREATEST_H := 9.8 * GREATEST_AIR * GREATEST_AIR / 8.0
const GREATEST_HANDS := 1.2
const GREATEST_FLY := 7.0
const GREATEST_RISE := [0.15, 0.45]
var leap_lead := 0.0
var greatests := 0
var leaps := 0
var leap_catch_y := 0.0
var air_by: PlayerState
var air_left := 0.0

static func leap_lift(left: float) -> float:
	var f := clampf(left / GREATEST_AIR, 0.0, 1.0)
	return GREATEST_H * 4.0 * f * (1.0 - f)

func _path_at(t: float) -> Vector3:
	if release == null:
		return Vector3.INF
	for e in release.path:
		if float(e[0]) >= t:
			return e[1]
	return Vector3.INF


func _greatest_check() -> bool:
	if is_pull or disc.time < CATCH_FROM:
		return false
	if air_by != null:
		var p := air_by
		if holder != null or air_left < GREATEST_FLIP + 0.05 or disc.pos.y < 0.4 \
				or disc.pos.y > GREATEST_TOP + 0.3 or _flat_d(p) > GREATEST_HANDS:
			return false
		var mate := _greatest_mate_of(p)
		if mate == null:
			return false
		_greatest(p, mate)
		return true
	if release == null:
		return false
	for p: PlayerState in teams[offence]:
		if p == thrower or p.benched or p.air > 0.0 or p == dive_by or not Field.in_bounds(p.pos):
			continue
		var inside := minf(Field.pitch_l - absf(p.pos.x), Field.pitch_w - absf(p.pos.z))
		if inside > GREATEST_LINE:
			continue
		var meet := {}
		for e in release.path:
			var tau: float = e[0] - disc.time
			if tau < GREATEST_RISE[0]:
				continue
			if tau > GREATEST_RISE[1]:
				break
			var at: Vector3 = e[1]
			var flat := Vector3(at.x, 0, at.z)
			if Field.in_bounds(flat) or at.y > GREATEST_TOP or at.y < 0.4 \
					or maxf(absf(at.x) - Field.pitch_l, absf(at.z) - Field.pitch_w) > GREATEST_OUT:
				continue
			var to := Vector3(flat.x - p.pos.x, 0, flat.z - p.pos.z)
			if to.length() <= GREATEST_FLY * tau + GREATEST_HANDS * 0.8:
				meet = {"tau": tau, "at": at, "to": to}
				break
		if meet.is_empty():
			continue
		var planned := p.role == "receive" and p.line_plan == "greatest"
		if not planned and rng.randf() > GREATEST_CHANCE:
			continue
		if _greatest_mate_of(p) == null:
			continue
		var to: Vector3 = meet.to
		var tau: float = meet.tau
		leaps += 1
		leap_lead = tau
		leap_catch_y = meet.at.y - leap_lift(GREATEST_AIR - tau)
		air_by = p
		air_left = GREATEST_AIR
		p.air = GREATEST_AIR
		p.steer = Vector3.ZERO
		var fly := maxf(0.0, to.length() - GREATEST_HANDS * 0.6)
		p.vel = to.normalized() * minf(fly / tau, GREATEST_FLY)
		return false
	return false

func _greatest_mate_of(p: PlayerState) -> PlayerState:
	var mate: PlayerState = null
	for q: PlayerState in teams[offence]:
		if q != p and not q.benched and Field.in_bounds(q.pos) and q.pos.distance_to(p.pos) < GREATEST_MATE \
				and (mate == null or q.pos.distance_to(p.pos) < mate.pos.distance_to(p.pos)):
			mate = q
	return mate


func _greatest(p: PlayerState, mate: PlayerState) -> void:
	greatests += 1
	_highlight("The greatest", p, HL_GREATEST)
	say("The greatest! #%d leaps out, catches it in the air and throws it back in" % p.number)
	stats["greatests"] = stats.get("greatests", 0) + 1
	_take(p)
	var target := lead_for(mate, "backhand")
	var kind := side_throw(target)
	var from := p.pos + Vector3(p.vel.x, 0, p.vel.z) * GREATEST_FLIP + Vector3(0, leap_lift(air_left - GREATEST_FLIP), 0)
	var r := ThrowSolver.solve_auto(from, target, kind)
	_start_throw(r, mate)
	windup_left = GREATEST_FLIP

func _passing(p: PlayerState) -> bool:
	var off := Vector2(disc.pos.x - p.pos.x, disc.pos.z - p.pos.z)
	var rel := Vector2(disc.vel.x - p.vel.x, disc.vel.z - p.vel.z)
	return off.dot(rel) >= 0.0


func _flat_d(p: PlayerState) -> float:
	return Vector2(p.pos.x - disc.pos.x, p.pos.z - disc.pos.z).length()

func _def_d(q: PlayerState) -> float:
	if receiver == null or receiver.team == q.team or q.team == offence or is_pull or disc.pos.y > ThrowBundle.SHIELD_TOP:
		return _flat_d(q)
	return ThrowBundle.round_body(q.pos, disc.pos, receiver.pos)

func _def_rd(q: PlayerState, lift: float = 0.0) -> float:
	var hk := float(ThrowBundle.block_reach(disc.pos.y - lift, q.height)[0]) / float(ThrowBundle.BLOCK_REACH[1])
	return _def_d(q) / hk if hk > 0.01 else INF

func _round_k(q: PlayerState) -> float:
	return ThrowBundle.SHIELD_K if _def_d(q) > _flat_d(q) + 1e-3 else 1.0

func _def_layout_k() -> float:
	var k := 1.0
	if big_point():
		k = DEF_LAYOUT_BIG
	for q: PlayerState in teams[1 - offence]:
		if not q.benched and _flat_d(q) < LAYOUT_REACH and Field.in_attacking_endzone(q.pos, dir[offence]):
			k = DEF_LAYOUT_BIG
	return k

const DEF_DIVE_SHARE := 0.08
func _def_dive(q: PlayerState, off_c: PlayerState) -> void:
	if q == null or q == dive_by or off_c != null or _flat_d(q) < float(tune.def_reach) or disc.pos.y > LAYOUT_TOP + 0.3:
		return
	if rng.randf() < minf(DEF_DIVE_SHARE * _def_layout_k(), 0.7):
		layouts += 1
		layout_by = q
		say("Layout D! #%d" % q.number)

func big_point() -> bool:
	if practice != "":
		return false
	var hi := maxi(score[0], score[1])
	return hi == game_to() - 1 or (hi >= late_from() and absi(score[0] - score[1]) <= 1)

func _jumps() -> void:
	if disc.pos.y < JUMP_FROM or disc.pos.y > CATCH_TOP + 0.3 + LEAP_MORE + TALL_MORE or disc.time < DEF_FROM:
		return
	for t in 2:
		for q: PlayerState in teams[t]:
			if q.benched or q.air > 0.0 or q == thrower or jumped.has(q) or _flat_d(q) > JUMP_REACH:
				continue
			if disc.pos.y > CATCH_TOP + 0.3 + (q.jump_h - JUMP_H) + q.reach_extra():
				continue
			if t == offence and q != receiver:
				continue
			if (_over_out() or scripted) and (t != offence or not Field.in_bounds(q.pos) or cannot_catch.has(q)):
				continue
			if _is_h(q) and t != offence:
				continue
			if not knows_up(q):
				continue
			if t == offence and not _jump_now(q):
				continue
			jumped.append(q)
			q.air = JUMP_AIR
			jumps += 1
			jump_by = q

func _jump_now(q: PlayerState) -> bool:
	if release == null or release.path.is_empty():
		return true
	var top := CATCH_TOP + (q.jump_h - JUMP_H) + (LEAP_MORE if q.jump_h > JUMP_H + 0.1 else 0.0) + q.reach_extra()
	for e in release.path:
		var t: float = e[0] - disc.time
		var at: Vector3 = e[1]
		if t < 0.0 or Vector2(at.x - q.pos.x, at.z - q.pos.z).length() > REACH:
			continue
		if at.y > top:
			continue
		if at.y < CATCH_TOP - JUMP_H:
			return false
		return t <= JUMP_AIR * 0.5 + 0.02
	return false

const LEAP_MORE := 0.25
const TALL_MORE := 0.5
func _leap_catch() -> PlayerState:
	for t in [1 - offence, offence]:
		for q: PlayerState in teams[t]:
			if q.benched or q.air <= 0.0 or q == thrower or disc.pos.y > CATCH_TOP + (q.jump_h - JUMP_H) + q.reach_extra():
				continue
			if t == offence and q == receiver and _flat_d(q) < REACH and not _milking(q) and rng.randf() < 0.35:
				return q
			if t != offence and _def_rd(q, LEAP_MORE + maxf(q.reach_extra(), 0.0) + q.jump_h - JUMP_H) < float(tune.def_reach) \
					and rng.randf() < PR_DEF_CHANCE * 2.0:
				return q
	return null

func _jump_bat() -> PlayerState:
	if disc.pos.y > CATCH_TOP + 0.2 + TALL_MORE:
		return null
	for q: PlayerState in teams[1 - offence]:
		if disc.pos.y > CATCH_TOP + 0.2 + maxf(q.reach_extra(), 0.0):
			continue
		if q.air > 0.0 and _def_rd(q) < tune.def_reach and rng.randf() < PR_DEF_CHANCE * 2.0:
			return q
	return null

func _pr_def_stretch() -> PlayerState:
	for q: PlayerState in teams[1 - offence]:
		if q.benched or _def_rd(q) > PR_DEF_REACH or not _passing(q) or not knows_up(q) or _cup_decided(q):
			continue
		if rng.randf() < PR_DEF_CHANCE * _round_k(q) * _trail_k(q):
			return q
	return null

func _trail_k(q: PlayerState) -> float:
	if receiver == null or q.team == receiver.team:
		return 1.0
	return ThrowBundle.TRAIL_K if ThrowBundle.trailing(q.pos, receiver.pos, Vector3(receiver.vel.x, 0, receiver.vel.z), disc.pos) else 1.0

const JUMP_BALL_REACH := 1.5
const JUMP_BALL_CROWD := 0.5
const JUMP_BALL_ONE := 0.35
const OVERHEAD_KINDS := ["hammer", "scoober", "blade", "upside_down_backhand"]
var _jump_judged := -1


func _jump_ball(off_c: PlayerState) -> PlayerState:
	if release == null or not release.kind in OVERHEAD_KINDS or off_c != receiver or _jump_judged == stats.throws:
		return null
	_jump_judged = stats.throws
	var near: Array = []
	for q: PlayerState in teams[1 - offence]:
		if not q.benched and knows_up(q) and _def_rd(q) < JUMP_BALL_REACH:
			near.append(q)
	if near.is_empty():
		return null
	near.sort_custom(func(a: PlayerState, b: PlayerState) -> bool: return _def_rd(a) < _def_rd(b))
	return near[0] if rng.randf() < (JUMP_BALL_CROWD if near.size() >= 2 else JUMP_BALL_ONE) else null

func _pr_contest() -> PlayerState:
	var best: PlayerState = null
	for q: PlayerState in teams[1 - offence]:
		if not q.benched and knows_up(q) and _def_rd(q) < PR_DEF_REACH and (best == null or _def_rd(q) < _def_rd(best)):
			best = q
	if best == null:
		return null
	var k := clampf((PR_DEF_REACH - _def_rd(best)) / (PR_DEF_REACH - PR_DEF_FULL), 0.0, 1.0)
	return best if rng.randf() < PR_CONTEST * k * _round_k(best) * _trail_k(best) else null

const DIVE_DIST := LAYOUT_REACH
const DIVE_TIME := 0.3
const DIVE_DOWN := 0.9
const DIVE_TOP := 1.6
const DIVE_LOOK := 0.6
var dive_left := 0.0
var down_left := 0.0
var dive_dir := Vector3.ZERO
var dive_by: PlayerState
var dive_len := DIVE_DIST
var reach_left := 0.0
var layout_aim := Vector3.ZERO
var layout_aim_n := -1

func dive_busy() -> bool:
	return dive_by != null and dive_by == human


func _dive_end() -> void:
	dive_left = 0.0
	reach_left = 0.0
	down_left = 0.0
	dive_by = null

func human_dive(toward: Vector3, at_disc: bool) -> bool:
	var me := human
	if me == null or acting_team() < 0 or offence == acting_team() or dive_busy() or me.air > 0.0:
		return false
	var flying := phase == Phase.FLIGHT and not is_pull and release != null
	var spot := Vector3.INF
	var length := DIVE_DIST
	if flying:
		var speed := DIVE_DIST / DIVE_TIME
		var reach := float(tune.def_reach)
		var near := Vector3.INF
		var near_d := 1e9
		for e in release.path:
			var t: float = e[0] - disc.time
			var q: Vector3 = e[1]
			if t < 0.0 or q.y > DIVE_TOP:
				continue
			if t > DIVE_LOOK:
				break
			var dq := Vector2(q.x - me.pos.x, q.z - me.pos.z).length()
			var need := maxf(dq - reach, 0.0) / speed
			if dq <= DIVE_DIST + reach and need <= minf(t, DIVE_TIME):
				spot = Vector3(q.x, 0, q.z)
				length = clampf(dq, 0.5, DIVE_DIST)
				break
			if dq < near_d:
				near_d = dq
				near = Vector3(q.x, 0, q.z)
		if spot == Vector3.INF and near_d <= DIVE_DIST + reach:
			spot = near
			length = clampf(near_d, 0.5, DIVE_DIST)
		if spot == Vector3.INF and _flat_d(me) <= DIVE_DIST + reach:
			spot = Vector3(disc.pos.x, 0, disc.pos.z)
	var d := Vector3.ZERO
	if at_disc:
		if spot == Vector3.INF:
			return false
		d = spot - Vector3(me.pos.x, 0, me.pos.z)
	elif toward.length() > 0.1:
		d = Vector3(toward.x, 0, toward.z)
	elif spot != Vector3.INF:
		d = spot - Vector3(me.pos.x, 0, me.pos.z)
	elif Vector2(me.vel.x, me.vel.z).length() > 0.5:
		d = Vector3(me.vel.x, 0, me.vel.z)
	elif holder != null:
		d = Vector3(holder.pos.x - me.pos.x, 0, holder.pos.z - me.pos.z)
	if d.length() < 0.05:
		d = Vector3(dir[offence], 0, 0)
	dive_dir = d.normalized()
	dive_by = me
	dive_len = length if (at_disc or toward.length() <= 0.1) and spot != Vector3.INF else DIVE_DIST
	dive_left = dive_len / (DIVE_DIST / DIVE_TIME)
	reach_left = DIVE_TIME
	down_left = DIVE_DOWN
	layouts += 1
	layout_by = me
	layout_aim = Vector3(me.pos.x, 0, me.pos.z) + dive_dir * dive_len
	layout_aim_n = layouts
	say("Layout D! #%d" % me.number if flying else "#%d lays out" % me.number)
	return true

func human_jump() -> bool:
	var me := human
	if me == null or acting_team() < 0 or offence == acting_team() or dive_busy() or me.air > 0.0:
		return false
	me.air = JUMP_AIR
	jumps += 1
	jump_by = me
	if not jumped.has(me):
		jumped.append(me)
	return true

func _dive_move(p: PlayerState, dt: float) -> void:
	p.steer = Vector3.ZERO
	reach_left -= dt
	if dive_left > 0.0:
		var step := minf(dt, dive_left)
		p.vel = dive_dir * (DIVE_DIST / DIVE_TIME)
		p.pos += p.vel * step
		p.pos.x = clampf(p.pos.x, -Field.pitch_l - 3.0, Field.pitch_l + 3.0)
		p.pos.z = clampf(p.pos.z, -Field.pitch_w - 3.0, Field.pitch_w + 3.0)
		dive_left -= dt
	else:
		p.vel = Vector3.ZERO
		down_left -= dt
		if down_left <= 0.0:
			_dive_end()
	p.goal = p.pos

func _dive_reaches() -> bool:
	return dive_by != null and reach_left > 0.0 and dive_by.team != offence and disc.pos.y <= DIVE_TOP \
			and _flat_d(dive_by) <= float(tune.def_reach)

const LAST_BID := 0.5
func _last_bid() -> PlayerState:
	var p := receiver
	if p == null or is_pull or p == thrower or p.air > 0.0 or p == dive_by or disc.time < CATCH_FROM or cannot_catch.has(p) \
			or disc.pos.y > CATCH_TOP - 0.3 or disc.pos.y < 0.1 or not _passing(p):
		return null
	var d := _flat_d(p)
	var nxt := Vector2(disc.pos.x + disc.vel.x * DT - p.pos.x, disc.pos.z + disc.vel.z * DT - p.pos.z).length()
	if d > LAYOUT_REACH or nxt <= LAYOUT_REACH or d <= REACH:
		return null
	if not knows_up(p) or _glass_between(p) or _milking(p):
		return null
	layouts += 1
	layout_by = p
	stats["bids"] = stats.get("bids", 0) + 1
	if rng.randf() < LAST_BID:
		say("Layout! #%d" % p.number)
		return p
	say("#%d lays out - just short" % p.number)
	return null

func _layout(t: int, chance: float) -> PlayerState:
	var huck := not is_pull and release != null and receiver != null and last_band.ends_with("long")
	for p: PlayerState in teams[t]:
		if p == thrower and not is_pull:
			continue
		if huck and t == offence and p != receiver:
			continue
		if p == dive_by or cannot_catch.has(p):
			continue
		if not knows_up(p):
			continue
		var d := _def_d(p) if t != offence else _flat_d(p)
		var c := chance * (HUMAN_BID if (p.hbid if multi() else (p == human and human_bid)) and _is_h(p) else 1.0) * (_round_k(p) if t != offence else 1.0)
		if d < LAYOUT_REACH and rng.randf() < c:
			return p
	return null

func _cup_decided(p: PlayerState) -> bool:
	return defence[p.team] == "zone" and p.zone_role == "cup" and thrower != null and not is_pull \
			and Vector2(disc.pos.x - thrower.pos.x, disc.pos.z - thrower.pos.z).length() < CUP_RANGE + 1.0


func _catcher(t: int) -> PlayerState:
	var best: PlayerState = null
	var on_d := t != offence
	var best_d: float = tune.def_reach if on_d else REACH
	var huck := not is_pull and release != null and receiver != null and last_band.ends_with("long")
	for p: PlayerState in teams[t]:
		if p == thrower and not is_pull:
			continue
		if huck and not on_d and p != receiver:
			continue
		if cannot_catch.has(p):
			continue
		if on_d and _cup_decided(p):
			continue
		if _glass_between(p) or _milking(p):
			continue
		var d := _def_rd(p) if on_d else _flat_d(p)
		if is_pull and not on_d and _pull_wait(p):
			continue
		var rk := _round_k(p) if on_d else 1.0
		var sure := (DEF_SURE if rk >= 1.0 else 0.0) if on_d else 0.6
		var chance: float = tune.def_chance * rk if on_d else 0.35
		if d < best_d and (d < sure or rng.randf() < chance):
			best_d = d
			best = p
	return best

const PULL_CHEST := 0.75
func _pull_wait(p: PlayerState) -> bool:
	var chest := p.height * PULL_CHEST
	if disc.pos.y <= chest:
		return false
	var fall := (disc.pos.y - chest) / maxf(-disc.vel.y, 0.5)
	var at := Vector2(disc.pos.x + disc.vel.x * fall - p.pos.x, disc.pos.z + disc.vel.z * fall - p.pos.z)
	return at.length() < REACH * 0.8

const FOOT_IN := 0.25
const LINE_REACH := 0.85
const MILK_LOW := 0.55
const MILK_NEAR := 2.0
const LATE_DIVE := 0.2

func _foot_in(v: Vector3, into := 0) -> Vector3:
	var x := clampf(v.x, -Field.pitch_l + FOOT_IN, Field.pitch_l - FOOT_IN)
	if into != 0:
		x = maxf(x * into, Field.pitch_goal + FOOT_IN) * into
	return Vector3(x, 0, clampf(v.z, -Field.pitch_w + FOOT_IN, Field.pitch_w - FOOT_IN))

const READ_SAFE := 0.5
func _uncontested(p: PlayerState, spot: Vector3, t_disc: float) -> bool:
	for q: PlayerState in teams[1 - p.team]:
		if q.benched:
			continue
		var t_q := maxf(Vector2(q.pos.x - spot.x, q.pos.z - spot.z).length() - float(tune.def_reach), 0.0) / q.speed + float(tune.react)
		if t_q < t_disc + READ_SAFE:
			return false
	return true


func _read_alone(p: PlayerState, spot: Vector3) -> bool:
	return _uncontested(p, spot, catch_spare + maxf(Vector2(p.pos.x - spot.x, p.pos.z - spot.z).length() - REACH * 0.6, 0.0) / p.speed)

func _stop_room(p: PlayerState) -> float:
	var v := Vector3(p.vel.x, 0, p.vel.z).length()
	return v * v / (2.0 * p.decel) + 0.3

func _foot_down(p: PlayerState) -> Vector3:
	if p.air <= 0.0:
		return p.pos
	return p.pos + Vector3(p.vel.x, 0, p.vel.z) * p.air

func _milking(p: PlayerState) -> bool:
	if p.role != "receive" or p.line_plan != "milk" or Field.in_attacking_endzone(p.pos, dir[offence]):
		return false
	if disc.pos.y < MILK_LOW:
		return false
	for q: PlayerState in teams[1 - offence]:
		if not q.benched and _flat_d(q) < MILK_NEAR:
			return false
	return true

func _line_plan(p: PlayerState, r: ThrowSolver.Release, plain: Vector3) -> Dictionary:
	if is_pull or p.team != offence or r.path.is_empty():
		return {}
	var d: int = dir[offence]
	var now := disc.time if phase in [Phase.FLIGHT, Phase.PULL] else 0.0
	var lag := 0.3 * (1.0 - clampf(p.vel.length() / p.speed, 0.0, 1.0))
	var ez := {}
	var inb := {}
	var close_in := false
	var greatest := {}
	var prev := Vector3.INF
	for e in r.path:
		var t: float = e[0] - now
		var q: Vector3 = e[1]
		var was := prev
		prev = q
		if t < 0.05 or q.y < 0.3:
			continue
		var flat := Vector3(q.x, 0, q.z)
		if q.y <= CATCH_TOP - 0.2:
			var stand := _foot_in(flat)
			var in_reach := stand.distance_to(flat) <= REACH * LINE_REACH
			var late := (p.pos.distance_to(stand) - REACH * 0.6) / p.speed + lag - t
			if in_reach and late <= LATE_DIVE:
				close_in = true
			if in_reach and late <= 0.0 and inb.is_empty():
				inb = {"spot": stand, "spare": -late, "from": was, "at": q}
			if ez.is_empty() and q.x * d > Field.pitch_goal - REACH * LINE_REACH:
				var inside := _foot_in(flat, d)
				var to_ez := (inside - Vector3(p.pos.x, 0, p.pos.z)).normalized()
				var against := maxf(0.0, -Vector3(p.vel.x, 0, p.vel.z).dot(to_ez))
				var late_ez := (p.pos.distance_to(inside) - REACH * 0.6) / p.speed + lag + against / p.decel - t
				if inside.distance_to(flat) <= REACH * LINE_REACH and late_ez <= 0.0:
					ez = {"spot": inside, "spare": -late_ez, "from": was, "at": q, "t": t}
		if greatest.is_empty() and not Field.in_bounds(flat) and q.y >= 0.4 and q.y <= GREATEST_TOP:
			var past := maxf(absf(q.x) - Field.pitch_l, absf(q.z) - Field.pitch_w)
			var off := _foot_in(flat)
			var take_off := Vector3(clampf(off.x, -Field.pitch_l + 0.6, Field.pitch_l - 0.6), 0,
					clampf(off.z, -Field.pitch_w + 0.6, Field.pitch_w - 0.6))
			var to_off := (take_off - Vector3(p.pos.x, 0, p.pos.z)).normalized()
			var turn := maxf(0.0, -Vector3(p.vel.x, 0, p.vel.z).dot(to_off)) / p.decel
			if past <= GREATEST_OUT and take_off.distance_to(flat) <= GREATEST_REACH \
					and (p.pos.distance_to(take_off) - REACH * 0.6) / p.speed + lag + turn - t <= 0.0:
				greatest = {"spot": take_off}
	var use := {}
	var kind := ""
	if not ez.is_empty() and not Field.in_attacking_endzone(plain, d) and _uncontested(p, ez.spot, float(ez.t)) \
			and not r.kind in ["hammer", "scoober"]:
		use = ez
		kind = "milk"
	elif not ez.is_empty() and Field.in_attacking_endzone(plain, d):
		return {}
	elif not inb.is_empty():
		if Field.in_bounds(plain) and _foot_in(plain).distance_to(plain) < 0.01:
			return {}
		use = inb
		kind = "in"
	elif not close_in and not greatest.is_empty() and _greatest_mate(p):
		return {"kind": "greatest", "spot": greatest.spot}
	elif not Field.in_bounds(Vector3(r.arrival.x, 0, r.arrival.z)) and not close_in:
		return {"kind": "hopeless"}
	else:
		return {}
	catch_spare = use.spare
	catch_dir = Vector3.ZERO
	if use.from != Vector3.INF:
		catch_dir = Vector3(use.at.x - use.from.x, 0, use.at.z - use.from.z).normalized()
	return {"kind": kind, "spot": use.spot}

func _greatest_mate(p: PlayerState) -> bool:
	for q: PlayerState in teams[offence]:
		if q != p and not q.benched and Field.in_bounds(q.pos) and q.pos.distance_to(p.pos) < GREATEST_MATE:
			return true
	return false

func _glass_between(p: PlayerState) -> bool:
	if walls.is_empty():
		return false
	var hand := Vector3(p.pos.x, disc.pos.y, p.pos.z)
	for w: Dictionary in walls:
		var a: Vector3 = (hand - w.c).rotated(Vector3.UP, -w.yaw)
		var b: Vector3 = (disc.pos - w.c).rotated(Vector3.UP, -w.yaw)
		if a.x * b.x >= 0.0:
			continue
		var at: Vector3 = a.lerp(b, a.x / (a.x - b.x))
		var hs: Vector3 = w.size * 0.5
		if absf(at.z) <= hs.z and absf(at.y) <= hs.y:
			return true
	return false

func drop_chance(p: PlayerState, how: String) -> Array:
	var why := {}
	var nd := 1e9
	for q: PlayerState in teams[1 - p.team]:
		nd = minf(nd, _def_d(q) if p == receiver and phase == Phase.FLIGHT else q.pos.distance_to(p.pos))
	why["with her defender on her"] = DROP_CONTEST * clampf(1.0 - (nd - 0.5) / 1.0, 0.0, 1.0)
	var rel := (disc.vel - Vector3(p.vel.x, 0, p.vel.z)).length()
	why["on a fast disc"] = DROP_FAST * maxf(rel - FAST_FROM, 0.0) / 5.0
	why["over her head"] = DROP_HIGH * clampf((disc.pos.y - CATCH_OVERHEAD) / (CATCH_TOP - CATCH_OVERHEAD), 0.0, 1.0)
	why["at her knees"] = DROP_LOW if disc.pos.y < CATCH_KNEES else 0.0
	why["at full stretch"] = DROP_STRETCH if how == "stretch" else 0.0
	why["laid out"] = DROP_DIVE if how == "dive" else 0.0
	why["in the wind"] = DROP_WIND * wind.length()
	if release != null and not is_pull and release.kind in ["hammer", "scoober"]:
		var run := clampf(Vector2(p.vel.x, p.vel.z).length() / DROP_STRIDE_V, 0.0, 1.0)
		why["a hammer on the run" if release.kind == "hammer" else "a scoober on the run"] = \
				(DROP_HAMMER if release.kind == "hammer" else DROP_SCOOBER) * run
	var c := DROP
	var top := ""
	var top_v := 0.0
	for k: String in why:
		c += why[k]
		if why[k] > top_v:
			top_v = why[k]
			top = k
	var nerves := DROP_NERVES * p.inner.nerves
	if nerves * c > top_v and nerves > 0.5:
		top = "nerves"
	return [c * (1.0 + nerves) * p.drop_k, top]


const DROP_OFF := 0.8
const DEFLECT_E := 0.3
const DEFLECT_KEEP := 0.35
const DEFLECT_SIDE := 1.5
const DEFLECT_UP := [0.5, 2.0]
const DEFLECT_OFF := 0.8
const DEFLECT_TILT := [0.3, 0.9]
const DEFLECT_LOCK := 0.25
const DROP_JUGGLE := 0.4
const KNOCK_KEEP := 0.5
const KNOCK_SIDE := 2.5
const KNOCK_UP := [0.0, 0.8]
const KNOCK_TILT := [0.8, 1.4]
var deflect := {}
var deflects := 0
var deflect_rng := RandomNumberGenerator.new()

const TIP_CHANCE := 0.3
var tip_judged := false


func _tip_away() -> bool:
	if tip_judged or receiver == null or is_pull or scripted or receiver.team != offence or practice == "throw" \
			or cannot_catch.has(receiver) or disc.time <= CATCH_FROM or disc.pos.y > CATCH_TOP - 0.3 or disc.pos.y < 0.3:
		return false
	var rd := _flat_d(receiver)
	if recv_closest >= BID_REACH or recv_closest <= REACH or rd <= recv_closest + 0.05 or rd > BID_REACH + 0.5:
		return false
	tip_judged = true
	if deflect_rng.randf() >= TIP_CHANCE:
		return false
	_deflect(receiver, true)
	deflect = {"by": receiver, "why": "off her fingertips", "until": disc.time + DEFLECT_LOCK, "n": 1}
	cannot_catch.append(receiver)
	say("#%d gets a hand to it: knocked away" % receiver.number)
	return true


func _deflect_clear() -> void:
	if not deflect.is_empty() and cannot_catch.has(deflect.by):
		cannot_catch.erase(deflect.by)
	deflect = {}
	tip_judged = false

func _deflect(p: PlayerState, knock := false) -> void:
	deflects += 1
	var n := Vector3(disc.pos.x - p.pos.x, 0, disc.pos.z - p.pos.z)
	if n.length() < 0.01:
		n = -Vector3(disc.vel.x, 0, disc.vel.z)
	n = n.normalized() if n.length() > 0.01 else _out_way(p)
	var v := disc.vel
	var vn := v.dot(n)
	if vn < 0.0:
		v -= n * vn * (1.0 + DEFLECT_E)
	var keep := KNOCK_KEEP if knock else DEFLECT_KEEP
	v = Vector3(v.x * keep, v.y * 0.3, v.z * keep)
	var up: Array = KNOCK_UP if knock else DEFLECT_UP
	var side := KNOCK_SIDE if knock else DEFLECT_SIDE
	v += n.cross(Vector3.UP) * deflect_rng.randf_range(-side, side) \
			+ Vector3(0, deflect_rng.randf_range(up[0], up[1]), 0) + n * DEFLECT_OFF
	disc.vel = v
	var axis := Vector3(deflect_rng.randf_range(-1.0, 1.0), 0, deflect_rng.randf_range(-1.0, 1.0))
	if axis.length() > 0.01 and disc.normal.length() > 0.01:
		var tilt: Array = KNOCK_TILT if knock else DEFLECT_TILT
		disc.normal = disc.normal.rotated(axis.normalized(), deflect_rng.randf_range(tilt[0], tilt[1])).normalized()
	disc.power = false
	if phase in [Phase.FLIGHT, Phase.PULL] and release != null:
		var t0 := disc.time
		var path := DiscFlight.simulate(disc, ThrowSolver.SOLVE_DT, 0.0, 6.0, wind)
		for e: Array in path:
			e[0] = float(e[0]) + t0
		release.path = path
		release.arrival = path[-1][1]
		release.flight_time = float(path[-1][0])


func _caught(p: PlayerState, how: String = "") -> void:
	three_cut.erase(p)
	if stack_dbg_on and not is_pull and p.team == offence and thrower != null:
		var cf: Array = _cut_from.get(p, [-1, false, -99.0, ""])
		stack_dbg.append({"at": "catch", "play": play[offence], "defence": defence[1 - offence], "k": cf[0], "deep": cf[1],
				"since": clock - float(cf[2]), "gain": (p.pos.x - thrower.pos.x) * dir[offence], "role": p.role,
				"kind": p.kind, "t": clock})
	if not is_pull and not scripted:
		var dc := drop_chance(p, how)
		if not deflect.is_empty() and how != "dive":
			dc = [maxf(float(dc[0]), DROP_JUGGLE), "it was spinning away"]
		if rng.randf() < dc[0]:
			var why: String = dc[1]
			var near_d: PlayerState = _nearest(1 - p.team, p.pos, null)
			_contact(p, near_d)
			drop_why[why] = drop_why.get(why, 0) + 1
			if practice == "" or practice in ["offence", "defence"]:
				var again := not deflect.is_empty()
				var knock := how in ["stretch", "dive"] or why in ["on a fast disc", "over her head", "with her defender on her"]
				_deflect(p, knock)
				deflect = {"by": p, "why": why, "until": disc.time + DEFLECT_LOCK, "n": int(deflect.get("n", 0)) + 1}
				if not cannot_catch.has(p):
					cannot_catch.append(p)
				say("#%d %s" % [p.number, ("knocks it away" if knock else "can't hold it: it spins away") if not again
						else "can't hold it again"])
				return
			disc.vel = Vector3(p.vel.x, 0, p.vel.z) * 0.3 + Vector3(0, 1.5, 0)
			var off := Vector3(disc.pos.x - p.pos.x, 0, disc.pos.z - p.pos.z)
			var out := off.normalized() if off.length() > 0.01 else _out_way(p)
			disc.vel += out * DROP_OFF
			disc.power = false
			_sk_resolve(true)
			if _human_body(p):
				_skill("catching", false, false, p.team)
			_turnover(Field.restart_point(Vector3(disc.pos.x, 0, disc.pos.z)),
					"#%d drops it%s" % [p.number, (" (" + why + ")") if why != "" else ""], p)
			return
	if practice == "throw":
		if wall_hit:
			_tp_result(false, "off the glass, but #%d catches it" % p.number)
		else:
			_tp_result(true, "#%d catches it" % p.number)
		holder = p
		disc.vel = Vector3.ZERO
		disc.pos = p.pos + Vector3(0, 1.0, 0)
		return
	stats.catches += 1
	catch_vel = Vector3(p.vel.x, 0, p.vel.z)
	if not is_pull:
		_catch_highlight(p, how)
		_pstat(p, "catches")
		_pstat(thrower, "completions")
	if not is_pull:
		p.inner.touch()
		if thrower != null:
			thrower.inner.touch()
	if not is_pull:
		stats["air%d" % offence] = stats.get("air%d" % offence, 0.0) + disc.time
		stats["airn%d" % offence] = stats.get("airn%d" % offence, 0) + 1
	var foot := _foot_down(p)
	if not Field.in_bounds(foot):
		_turnover(Field.restart_point(foot), "caught out of bounds")
		return
	if not is_pull:
		_sk_resolve(true)
		if _human_body(p):
			_skill("catching", true, false, p.team)
	if not is_pull:
		stats["caught_" + last_band] = stats.get("caught_" + last_band, 0) + 1
	if is_pull:
		is_pull = false
		say("%s #%d catches the pull" % [names[offence], p.number])
		_take(p)
		return
	if practice in SMALL_DRILLS and _sd_caught(p):
		return
	if Field.in_attacking_endzone(foot, dir[offence]):
		if practice == "" and is_human(1 - offence):
			_skill("defence", false, false, 1 - offence)
		score[offence] += 1
		stats.goals += 1
		_pstat(p, "goals")
		_pstat(thrower, "assists")
		if practice == "":
			var hb := best_highlight()
			point_log.append({"team": offence, "by": p.number, "from": thrower.number if thrower else 0,
					"start": point_start, "end": clock, "score": score.duplicate(), "throws": stats.throws - point_throws,
					"turnovers": stats.turnovers - point_turnovers,
					"play": ("%s #%d" % [hb.kind, hb.by.number]) if not hb.is_empty() else ""})
		for q: PlayerState in teams[offence]:
			q.inner.touch()
			q.inner.touch()
		stats["goals%d" % offence] = stats.get("goals%d" % offence, 0) + 1
		if practice != "":
			practice_stats["goals"] += 1
			score[offence] -= 1
			_pr_count(practice in ["offence", "breakaway"] if practice != "mark_drill" else not last_break)
			pr_result = "GOAL: %s #%d, from #%d" % [names[offence], p.number, thrower.number if thrower else 0]
			if practice == "breakaway":
				bk_chain += BK_GOAL
				bk_best = maxi(bk_best, bk_chain)
				pr_result = "GOAL: a chain of %d with the goal's %d (best %d)" % [bk_chain, BK_GOAL, bk_best]
		_end_possession()
		say("GOAL %s #%d (from #%d).  %s %d, %s %d" % [names[offence], p.number, thrower.number,
				names[0], score[0], names[1], score[1]])
		holder = p
		disc.pos = p.pos + Vector3(0, 1, 0)
		set_phase(Phase.GOAL)
		return
	say("#%d catches" % p.number)
	if practice != "":
		practice_stats["completions"] += 1
	if practice == "mark_drill":
		_pr_count(not last_break)
		pr_result = ("BROKEN: #%d catches the break" if last_break else "HELD: #%d catches on the open side") % p.number
		holder = p
		disc.pos = p.pos + Vector3(0, 1, 0)
		disc.vel = Vector3.ZERO
		_end_possession()
		set_phase(Phase.GOAL)
		return
	if practice == "breakaway":
		var near := 1e9
		for q: PlayerState in teams[1 - offence]:
			if not q.benched:
				near = minf(near, q.pos.distance_to(p.pos))
		bk_ring = {"by": p, "clear": near >= BK_CLEAR, "t": clock}
		if near < BK_CLEAR:
			_pr_count(bk_chain > 0)
			bk_best = maxi(bk_best, bk_chain)
			pr_result = "CAUGHT UP WITH: a chaser within %.0f m at the catch. A chain of %d (best %d)" % [BK_CLEAR, bk_chain, bk_best]
			holder = p
			disc.pos = p.pos + Vector3(0, 1, 0)
			disc.vel = Vector3.ZERO
			_end_possession()
			set_phase(Phase.GOAL)
			return
		bk_chain += 1
		say("%d clear (no chaser within %.0f m as she caught it): throw on!" % [bk_chain, BK_CLEAR])
		_take(p)
		bk_lanes()
		return
	if practice in CUT_DRILLS and _cs_caught(p):
		return
	if practice == "leg_cut":
		var leg := lc_now
		_pr_count(true)
		lc_points += int(LC_POINTS[leg])
		pr_result = "CAUGHT on the %s leg: %d (%d in all)" % [LC_NAMES[leg], int(LC_POINTS[leg]), lc_points]
		holder = p
		disc.pos = p.pos + Vector3(0, 1, 0)
		disc.vel = Vector3.ZERO
		_end_possession()
		set_phase(Phase.GOAL)
		return
	if practice == "defence_drill":
		pr_result = "CAUGHT: #%d catches it" % p.number
		holder = p
		disc.pos = p.pos + Vector3(0, 1, 0)
		disc.vel = Vector3.ZERO
		_end_possession()
		set_phase(Phase.GOAL)
		return
	_take(p)

const OUTSTANDING := 2.5
const HL_GREATEST := 4.0
const HL_LAYOUT_D := 3.5
const HL_SKY_D := 3.0
const HL_LAYOUT := 3.0
const HL_SKY := 3.0
const HL_SKY_ALONE := 2.0
const HL_HAND := 2.5
const HL_HUCK := 2.0
const HL_HUCK_LEN := 35.0
const HL_GOAL_MORE := 1.0
const HL_OVER := 1.5
const GOAL_PAUSE := 2.5
var highlights: Array = []
var pstats := {}
var point_log: Array = []
var point_start := 0.0
var point_throws := 0
var point_turnovers := 0


func _pstat(p: PlayerState, key: String) -> void:
	if p == null or practice != "":
		return
	var k := "%d#%d" % [p.team, p.number]
	if not pstats.has(k):
		pstats[k] = {}
	pstats[k][key] = int(pstats[k].get(key, 0)) + 1
var highlight_n := 0
var _layouts_at_release := 0


func _highlight(kind: String, by: PlayerState, sc: float) -> void:
	if practice != "" or by == null:
		return
	if sc >= OUTSTANDING:
		_pstat(by, "big plays")
	highlight_n += 1
	highlights.append({"kind": kind, "by": by, "score": sc, "t": clock, "spot": Vector3(disc.pos.x, 0, disc.pos.z),
			"team": by.team, "dir": dir[offence], "n": highlight_n})

func _catch_highlight(p: PlayerState, how: String) -> void:
	var goal := Field.in_attacking_endzone(_foot_down(p), dir[offence])
	var kind := ""
	var sc := 0.0
	if how == "dive" or (p == layout_by and layouts > _layouts_at_release):
		kind = "Layout catch"
		sc = HL_LAYOUT
	elif p.air > 0.0:
		var over := false
		for q: PlayerState in teams[1 - offence]:
			if not q.benched and Vector2(q.pos.x - p.pos.x, q.pos.z - p.pos.z).length() < HL_OVER:
				over = true
		kind = "Skied over her defender" if over else "Up for it"
		sc = HL_SKY if over else HL_SKY_ALONE
	elif thrower != null and Vector2(p.pos.x - thrower.pos.x, p.pos.z - thrower.pos.z).length() >= HL_HUCK_LEN:
		kind = "The huck"
		sc = HL_HUCK
	if kind == "":
		return
	if goal:
		kind += " for the goal"
		sc += HL_GOAL_MORE
	_highlight(kind, p, sc)

func best_highlight() -> Dictionary:
	var best := {}
	for h: Dictionary in highlights:
		if float(h.score) >= OUTSTANDING and (best.is_empty() or float(h.score) >= float(best.score)):
			best = h
	return best

var def_how := ""
var last_def_how := ""
var last_geo := ""
var last_src := ""
const INTERCEPT_NEAR := 0.9
const INTERCEPT_FAST := 20.0
const INTERCEPT_AT_HER := 0.85
const INTERCEPT_SHARE := 0.2


func _defended(p: PlayerState) -> void:
	last_def_how = def_how
	if receiver != null:
		var rd := Vector2(disc.pos.x - receiver.pos.x, disc.pos.z - receiver.pos.z)
		var qd := Vector2(p.pos.x - receiver.pos.x, p.pos.z - receiver.pos.z)
		last_geo = "flat %.2f round %.2f rd %.2f y %.2f recv-disc %.2f def-recv %.2f angle %.0f" % [_flat_d(p), _def_d(p), _def_rd(p), disc.pos.y,
				rd.length(), qd.length(), rad_to_deg(rd.angle_to(qd)) if rd.length() > 0.01 and qd.length() > 0.01 else 0.0]
	if practice == "throw":
		disc.vel = Vector3(disc.vel.x, 0, disc.vel.z) * 0.15 + Vector3(0, -1.0, 0)
		disc.power = false
		_tp_result(false, "#%d blocks it" % p.number)
		return
	stats.blocks += 1
	var dv := Vector3(disc.vel.x, 0, disc.vel.z).normalized()
	last_block = {"marks_receiver": receiver != null and p.mark == receiver, "role": p.role, "zone_role": p.zone_role,
			"frac": disc.time / maxf(release.path[-1][0], 0.01) if release != null and release.path.size() > 0 else 0.0,
			"flight": release.path[-1][0] if release != null and release.path.size() > 0 else 0.0,
			"recv_d": Vector2(receiver.pos.x - disc.pos.x, receiver.pos.z - disc.pos.z).length() if receiver != null else -1.0,
			"def_d": Vector2(p.pos.x - disc.pos.x, p.pos.z - disc.pos.z).length(),
			"from_behind": (Vector3(p.pos.x - disc.pos.x, 0, p.pos.z - disc.pos.z)).dot(dv) < 0.0,
			"height": disc.pos.y, "length": thrower.pos.distance_to(release.arrival) if thrower != null and release != null else 0.0,
			"kind": release.kind if release != null else "", "hold": hold_time, "stall": stall}
	var spot := Field.clamp_restart(Vector3(p.pos.x, 0, p.pos.z), dir[1 - offence])
	_pstat(p, "blocks")
	if p == layout_by and layouts > _layouts_at_release:
		_highlight("Layout D", p, HL_LAYOUT_D)
	elif p.air > 0.0:
		_highlight("Skied for the block", p, HL_SKY_D)
	if receiver != null and receiver.team == offence:
		_contact(receiver, p)
	var at_her := _flat_d(p) < INTERCEPT_NEAR and disc.pos.y > p.height * 0.45 and disc.pos.y < p.height * 1.1 \
			and disc.vel.length() < INTERCEPT_FAST and def_how in ["catcher", "contest"]
	var pick := rng.randf() if practice == "" else 1.0
	if practice == "" and (pick < INTERCEPT_SHARE or (at_her and pick < INTERCEPT_AT_HER)) and Field.in_bounds(p.pos):
		say("%s #%d intercepts" % [names[1 - offence], p.number])
		_count_turnover("interception")
		interceptions += 1
		if thrower != null:
			thrower.inner.own_error()
		_dead_start({"take": p})
	else:
		say("%s #%d blocks it" % [names[1 - offence], p.number])
		_deflect(p)
		_turnover(spot, "block")


func _grounded(prev: Vector3) -> void:
	var spot := Vector3(disc.pos.x, 0, disc.pos.z)
	if is_pull and pull_opts.get("roll", false) and not rolling and Field.in_bounds(spot):
		_roll_start()
		return
	if is_pull:
		is_pull = false
		if not Field.in_bounds(spot):
			spot = Field.brick(dir[offence])
			say("Pull out of bounds: brick")
		disc.pos = spot
		disc.vel = Vector3.ZERO
		_pickup_by(offence, spot)
		return
	last_miss = {"out": not Field.in_bounds(spot), "recv_closest": recv_closest, "kind": release.kind if release else "",
			"aim_len": thrower.pos.distance_to(aim_spot) if thrower else 0.0, "aim_in": Field.in_bounds(aim_spot),
			"aim_edge": Field.pitch_w - absf(aim_spot.z), "past": (spot - aim_spot).length(), "time": disc.time,
			"wind": wind.length(), "at": recv_closest_at, "aim": last_aim.duplicate()}
	var dropper: PlayerState = deflect.get("by", null)
	if dropper != null and dropper.team == offence:
		_sk_resolve(true)
		if _human_body(dropper):
			_skill("catching", false, false, dropper.team)
		var why := String(deflect.why)
		_turnover(Field.restart_point(last_in if not Field.in_bounds(spot) else spot),
				"#%d drops it%s" % [dropper.number, (" (" + why + ")") if why != "" else ""], dropper)
		return
	if not Field.in_bounds(spot):
		_turnover(Field.restart_point(last_in), "out of bounds")
	else:
		_turnover(spot, "dropped" if _near_any(offence, spot, 2.0) else "on the ground")

const ROLL_LAND := [32.0, 36.0]
const ROLL_KEEP := 0.5
const ROLL_DECEL := 1.25
const ROLL_TURN := 0.0
const ROLL_STRAIGHT := 0.15
const ROLL_LEAN := 15.0
const ROLL_SHORT := 6.0
const ROLL_STOP := 1.0
const ROLL_GRAB := 30.0
const ROLL_FIELD := 4.5
var rolling := false
var roll_vel := Vector3.ZERO
var roll_side := 1.0
var roll_end := Vector3.ZERO


func _roll_start() -> void:
	rolling = true
	var g := Vector3(disc.vel.x, 0, disc.vel.z)
	if g.length() < 0.5:
		g = Vector3(dir[pulling_team()], 0, 0) * 0.5
	var v := g.length() * ROLL_KEEP
	var right := g.normalized().cross(Vector3.UP)
	roll_side = signf(disc.normal.dot(right)) if absf(disc.normal.dot(right)) > 0.01 else 1.0
	var d: int = dir[pulling_team()]
	g = _roll_way(g, d)
	var room := maxf(0.5, (Field.pitch_goal - ROLL_SHORT) - disc.pos.x * d) / maxf(absf(g.normalized().x), 0.3)
	v = minf(v, sqrt(2.0 * ROLL_DECEL * room))
	roll_vel = g.normalized() * v
	disc.pos.y = DiscFlight.H_D * 0.5
	roll_end = _roll_predict()
	if receiver != null:
		receiver.goal = Field.restart_point(roll_end)
	say("It rolls")

func _roll_way(g: Vector3, d: int) -> Vector3:
	var gn := Vector3(g.x, 0, g.z).normalized() if Vector2(g.x, g.z).length() > 0.01 else Vector3(d, 0, 0)
	if gn.x * d < 0.1:
		gn = Vector3(d, 0, gn.z).normalized()
	return Vector3(gn.x, 0, gn.z * ROLL_STRAIGHT).normalized() * g.length()

func _roll_meet(p: PlayerState) -> Vector3:
	var at := Vector3(disc.pos.x, 0, disc.pos.z)
	var v := roll_vel
	var t := 0.0
	var top := maxf(p.top_speed(), 4.0)
	while v.length() > 0.05 and t < 20.0:
		var sp := maxf(0.0, v.length() - ROLL_DECEL * DT)
		v = v.normalized() * sp
		at += v * DT
		t += DT
		if not Field.in_bounds(at):
			break
		var run := Vector2(at.x - p.pos.x, at.z - p.pos.z).length() / top + 0.15
		if run <= t:
			return at
	return at

func _roll_predict() -> Vector3:
	var p := Vector3(disc.pos.x, 0, disc.pos.z)
	var v := roll_vel
	var t := 0.0
	while v.length() > 0.05 and t < 20.0:
		var sp := maxf(0.0, v.length() - ROLL_DECEL * DT)
		v = v.normalized().rotated(Vector3.UP, -ROLL_TURN * roll_side * DT) * sp
		p += v * DT
		t += DT
		if not Field.in_bounds(p):
			break
	return p


func _roll_step(dt: float) -> void:
	var sp := maxf(0.0, roll_vel.length() - ROLL_DECEL * dt)
	roll_vel = roll_vel.normalized().rotated(Vector3.UP, -ROLL_TURN * roll_side * dt) * sp
	disc.pos += roll_vel * dt
	disc.pos.y = DiscFlight.H_D * 0.5
	disc.vel = roll_vel
	disc.time += dt
	if sp > 0.05:
		var right := roll_vel.normalized().cross(Vector3.UP)
		disc.normal = (right * roll_side * cos(deg_to_rad(ROLL_LEAN)) - Vector3.UP * sin(deg_to_rad(ROLL_LEAN))).normalized()
	var spot := Vector3(disc.pos.x, 0, disc.pos.z)
	var stopper: PlayerState = null
	if sp <= ROLL_GRAB:
		for q: PlayerState in teams[offence]:
			if not q.benched and Vector2(q.pos.x - spot.x, q.pos.z - spot.z).length() <= ROLL_STOP:
				stopper = q
				break
	if not Field.in_bounds(spot) or sp <= 0.05 or stopper != null:
		rolling = false
		is_pull = false
		if not Field.in_bounds(spot):
			spot = Field.restart_point(spot)
			say("The pull rolls out of bounds")
		elif stopper != null:
			say("#%d stops the rolling pull" % stopper.number)
		disc.pos = spot
		disc.vel = Vector3.ZERO
		disc.normal = Vector3.UP
		_pickup_by(offence, spot)

func _count_turnover(cause: String) -> void:
	stats.turnovers += 1
	stats["t_team%d" % offence] = stats.get("t_team%d" % offence, 0) + 1
	stats["t_" + cause] = stats.get("t_" + cause, 0) + 1
	stats["t%d_%s" % [offence, cause]] = stats.get("t%d_%s" % [offence, cause], 0) + 1
	if release != null and phase in [Phase.FLIGHT, Phase.HOLD] and cause != "stall":
		stats["after_%s_%s" % [release.kind, cause]] = stats.get("after_%s_%s" % [release.kind, cause], 0) + 1
	_end_possession()


func _end_possession() -> void:
	var k := "poss%d" % offence
	stats[k] = stats.get(k, 0) + 1


func _turnover(spot: Vector3, why: String, culprit: PlayerState = null) -> void:
	if not hlog_open.is_empty():
		var near_d: PlayerState = _nearest(1 - int(hlog_open.team), spot, null)
		hlog_open["defender"] = ("%s %.1f m" % [near_d.role, near_d.pos.distance_to(Vector3(spot.x, 0, spot.z))]) if near_d != null else ""
		_hlog_close(why)
	_count_turnover(why.get_slice(" ", 0) if not why.begins_with("#") else "drop")
	_sk_resolve(false)
	if practice == "" and is_human(1 - offence):
		_skill("defence", true, false, 1 - offence)
	var c := culprit if culprit != null else thrower
	if practice == "" and c != null:
		_pstat(c, "drops" if why.begins_with("#") else ("stalled" if why == "stall" else "turnovers"))
	if c != null and c.team == offence:
		c.inner.own_error()
	if practice == "throw":
		_tp_result(false, why)
		return
	if practice == "wzone":
		practice_stats["turnovers"] += 1
		wz_wait = true
		wz_t = clock + DEAD_TIME
	elif practice != "":
		practice_stats["turnovers"] += 1
		var what := why
		if events.size() > 0 and float(events[-1].t) >= clock - 0.05 and not String(events[-1].text).begins_with("Turnover"):
			what = events[-1].text
		say("Turnover (%s)" % why)
		_pr_count(not _human_attacks())
		if practice in SMALL_DRILLS:
			what += _sd_turnover()
		_practice_result(("TURNOVER: " if practice == "offence" else "STOPPED: ") + what)
		return
	say("Turnover (%s): %s's disc" % [why, names[1 - offence]])
	_dead_start({"spot": spot, "why": why})

func _callahan(p: PlayerState) -> void:
	score[offence] += 1
	stats.goals += 1
	stats["callahans"] = stats.get("callahans", 0) + 1
	_pstat(p, "goals")
	_highlight("Callahan", p, HL_GREATEST)
	point_log.append({"team": offence, "by": p.number, "from": 0, "start": point_start, "end": clock,
			"score": score.duplicate(), "throws": stats.throws - point_throws, "turnovers": stats.turnovers - point_turnovers,
			"play": "Callahan #%d" % p.number})
	stats["goals%d" % offence] = stats.get("goals%d" % offence, 0) + 1
	for q: PlayerState in teams[offence]:
		q.inner.touch()
	_end_possession()
	say("CALLAHAN! %s #%d intercepts it in the end zone.  %s %d, %s %d" % [names[offence], p.number,
			names[0], score[0], names[1], score[1]])
	holder = p
	disc.pos = p.pos + Vector3(0, 1, 0)
	set_phase(Phase.GOAL)

const DEAD_TIME := 1.0
var dead := {}


func _dead_start(d: Dictionary) -> void:
	dead = d
	if holder != null and not d.has("take"):
		var side := _out_way(holder).cross(Vector3.UP)
		disc.pos = holder.pos + Vector3(0, 1.0, 0) + side * clear_r(holder)
		disc.vel = Vector3.ZERO
	holder = null
	receiver = null
	set_phase(Phase.DEAD)


func _dead_step(dt: float) -> void:
	if d_take() != null:
		var p: PlayerState = dead.take
		disc.pos = p.pos + Vector3(0, 1.2, 0)
		disc.vel = Vector3.ZERO
	elif disc.pos.y > 0.0:
		disc.vel += DiscFlight.G * dt
		disc.vel.x *= exp(-DEAD_DRAG * dt)
		disc.vel.z *= exp(-DEAD_DRAG * dt)
		disc.pos += disc.vel * dt
		if disc.pos.y <= 0.0:
			disc.pos.y = 0.0
			disc.vel = Vector3.ZERO
	for t in 2:
		for p: PlayerState in teams[t]:
			if not p.benched:
				p.steer = Vector3.ZERO
				if p.air > 0.0:
					p.air = maxf(0.0, p.air - dt)
					if p == air_by:
						p.pos += Vector3(p.vel.x, 0, p.vel.z) * dt
						continue
				p.stop(dt)
	_keep_apart()
	if d_take() == null:
		_clear_bodies(null, dt)
	if phase_time >= DEAD_TIME and (disc.pos.y <= 0.0 or d_take() != null):
		_dead_end()


const DEAD_DRAG := 2.0

const BODY_R := 0.17
const CLEAR_SLIDE := 3.0
const BODY_OUT := 1.0
const BODY_GAP := 2.0 * DiscFlight.RADIUS

func clear_r(p: PlayerState) -> float:
	return BODY_R * p.height / PlayerState.HEIGHT + DiscFlight.RADIUS + BODY_GAP

func _out_way(p: PlayerState) -> Vector3:
	var v := Vector3(p.vel.x, 0, p.vel.z)
	if v.length() > 0.3:
		return v.normalized()
	var g := Vector3(p.gaze.x, 0, p.gaze.z)
	return g.normalized() if g.length() > 0.01 else Vector3(1, 0, 0)

const GIVE_LOOK := 0.5
const GIVE_SPEED := 2.5
const GIVE_PLAYING := 3.0
var give_on := OS.get_environment("ULT_NO_GIVE") == ""
var gave_way := 0
var gave_late := 0
var gave_late_m: Array = []


func _give_way(dt: float) -> void:
	if not give_on:
		return
	var path: Array = []
	var now := 0.0
	var who: PlayerState = null
	if phase in [Phase.FLIGHT, Phase.PULL] and release != null and not rolling and pop.is_empty() and not wall_hit:
		path = release.path
		now = disc.time
		who = thrower if disc.time < 0.3 else null
	elif phase == Phase.HOLD and pending != null and windup_left > 0.0 and windup_left < GIVE_LOOK:
		path = pending.path
		now = -windup_left
		who = holder
	if path.size() < 2:
		return
	var step_t: float = float(path[1][0]) - float(path[0][0])
	if step_t <= 0.0:
		return
	var i0 := maxi(0, int((now - float(path[0][0])) / step_t))
	var i1 := mini(path.size() - 1, int((now + GIVE_LOOK - float(path[0][0])) / step_t) + 1)
	var to: PlayerState = receiver if phase in [Phase.FLIGHT, Phase.PULL] else pending_to
	if to != null:
		var best_i := path.size() - 1
		var best_d := 1e9
		for i in range(i0, path.size()):
			var q: Vector3 = path[i][1]
			var dd := Vector2(q.x - to.pos.x, q.z - to.pos.z).length()
			if dd < best_d:
				best_d = dd
				best_i = i
			elif dd > best_d + 3.0:
				break
		i1 = mini(i1, best_i + 1)
	var end_at: Vector3 = path[i1][1]
	if i0 >= i1:
		return
	var q0: Vector3 = path[i0][1]
	var reach := 1.0 + Vector3(path[i1][1] - q0).length()
	for t in 2:
		for p: PlayerState in teams[t]:
			if p.benched or p == who or p == holder or p == receiver:
				continue
			if phase != Phase.HOLD and ((p.team != offence and p.mark != null and p.mark == receiver)
					or Vector2(p.goal.x - end_at.x, p.goal.z - end_at.z).length() < GIVE_PLAYING):
				continue
			if phase == Phase.HOLD and p.role != "mark":
				continue
			if Vector2(p.pos.x - q0.x, p.pos.z - q0.z).length() > reach:
				continue
			var r := clear_r(p)
			var need := [0.0, 0.0]
			var away := [Vector3.ZERO, Vector3.ZERO]
			for i in range(i0, i1):
				var q: Vector3 = path[i][1]
				if q.y <= 0.0 or q.y > p.height + 0.05:
					continue
				var off := Vector3(p.pos.x - q.x, 0, p.pos.z - q.z)
				if off.length() >= r:
					continue
				var nx: Vector3 = path[i + 1][1]
				var d := Vector3(nx.x - q.x, 0, nx.z - q.z)
				d = d.normalized() if d.length() > 1e-4 else Vector3(1, 0, 0)
				var along := off.dot(d)
				var perp := off - d * along
				var side := perp.normalized() if perp.length() > 0.01 else d.cross(Vector3.UP)
				var n := sqrt(maxf(r * r - along * along, 0.0)) - perp.length()
				var k := 0 if float(path[i][0]) - now < 2.0 * dt else 1
				if n > need[k]:
					need[k] = n
					away[k] = side
			if need[0] <= 0.0 and need[1] <= 0.0:
				continue
			var was := p.pos
			if need[0] > 0.0:
				p.pos += away[0] * need[0]
				if need[0] > GIVE_SPEED * dt:
					gave_late += 1
					gave_late_m.append(need[0])
			else:
				p.pos += away[1] * minf(need[1], GIVE_SPEED * dt)
			if holder != null and p != holder:
				var keep := DISC_SPACE if p.role == "mark" else ARM
				var off_h := Vector3(p.pos.x - holder.pos.x, 0, p.pos.z - holder.pos.z)
				if off_h.length() < keep and Vector3(was.x - holder.pos.x, 0, was.z - holder.pos.z).length() >= keep - 0.01:
					p.pos = Vector3(holder.pos.x, p.pos.y, holder.pos.z) + (off_h.normalized() if off_h.length() > 0.01 else away[0]) * keep
			gave_way += 1

func _clear_bodies(skip: PlayerState = null, dt := 0.0) -> void:
	for t in 2:
		for p: PlayerState in teams[t]:
			if p.benched or p == skip or disc.pos.y > p.height + 0.05:
				continue
			var off := Vector3(disc.pos.x - p.pos.x, 0, disc.pos.z - p.pos.z)
			var r := clear_r(p)
			if off.length() >= r:
				continue
			var out := off.normalized() if off.length() > 0.01 else _out_way(p)
			var mv := r - off.length() if dt <= 0.0 else minf(r - off.length(), CLEAR_SLIDE * dt)
			disc.pos += out * mv
			var v_in := disc.vel.dot(out)
			if v_in < BODY_OUT:
				disc.vel += out * (BODY_OUT - v_in)


func d_take() -> PlayerState:
	return dead.get("take", null) if not dead.is_empty() else null


func _dead_end() -> void:
	var d := dead
	dead = {}
	_calls_over()
	offence = 1 - offence
	if d.has("take"):
		var tk: PlayerState = d.take
		if practice == "" and Field.in_attacking_endzone(Vector3(tk.pos.x, 0, tk.pos.z), dir[offence]) and Field.in_bounds(tk.pos):
			_callahan(tk)
			return
		if tk.pos.x * dir[offence] < -Field.pitch_goal:
			tk.pos.x = -Field.pitch_goal * dir[offence] + dir[offence] * 0.3
			tk.vel = Vector3.ZERO
			tk.goal = tk.pos
		_take(d.take)
		_pick_human()
		return
	var spot: Vector3 = d.spot
	var rest := Vector3(disc.pos.x, 0, disc.pos.z)
	if Field.in_bounds(rest) and not String(d.why).begins_with("out") and not String(d.why).ends_with("out of bounds"):
		spot = rest
	spot = Field.clamp_restart(spot, dir[offence])
	disc.pos = spot
	disc.vel = Vector3.ZERO
	_pickup_by(offence, spot)
	_pick_human()

func _pickup_by(t: int, spot: Vector3) -> void:
	holder = null
	receiver = _nearest(t, spot, own_of(t)) if own_of(t) != null else _nearest(t, spot, null)
	if multi() and _hum.has(receiver):
		var best := 1e9
		for q: PlayerState in teams[t]:
			if not q.benched and not _hum.has(q) and q.pos.distance_to(spot) < best:
				best = q.pos.distance_to(spot)
				receiver = q
	receiver.role = "fetch"
	receiver.goal = spot
	for q: PlayerState in teams[t]:
		if q != receiver:
			q.role = "stack"
			q.timer = rng.randf_range(1.0, 3.0)
	for q: PlayerState in teams[1 - t]:
		q.role = "zone" if defence[1 - t] == "zone" else "guard"
	set_phase(Phase.PICKUP)


func _pickup(_dt: float) -> void:
	if multi():
		for q: PlayerState in teams[offence]:
			if _hum.has(q) and q != receiver and q.pos.distance_to(Vector3(disc.pos.x, 0, disc.pos.z)) < 0.5:
				_take(q)
				return
	var mine := own_of(offence)
	if mine != null and mine != receiver and mine.pos.distance_to(Vector3(disc.pos.x, 0, disc.pos.z)) < 0.5:
		_take(mine)
		return
	if receiver.pos.distance_to(Vector3(disc.pos.x, 0, disc.pos.z)) < 0.5:
		_take(receiver)


func _take(p: PlayerState) -> void:
	three_cut.erase(p)
	pop = {}
	holder = p
	receiver = null
	p.role = "hold"
	p.steer = Vector3.ZERO
	disc.vel = Vector3.ZERO
	stall = 0.0
	stall_called = 0
	_count_by = null
	_infraction = ""
	hold_time = 0.0
	look_again = 0.0
	faking = 0.0
	fake_then = []
	pivot = Vector3.ZERO
	fakes_left = rng.randi_range(1, 2)
	auto_fakes = 0
	ai_fakes = 0
	hold_fakes = 0
	bitten = ""
	bite_left = 0.0
	bite_by = null
	bite_shift = Vector3.ZERO
	ai_fake_in = fake_gap(body_rng.randf())
	look_left = 0.0
	dump_faked = false
	auto_fake_in = fake_gap(rng.randf())
	prompt_to = null
	_cut_seen = {}
	huck_fake = last_break and last_gain >= BIG_GAIN and thrower != null and thrower.team == p.team
	if huck_fake:
		auto_fake_in = 0.35
	last_break = false
	set_phase(Phase.HOLD)
	if pick_pending:
		pick_pending = false
		pick_left = PICK_STOP
	var cont: PlayerState = null
	var cont_room := -1.0
	cont_go.clear()
	for q: PlayerState in teams[offence]:
		if q != p and run_on and _runs_on(q, p):
			continue
		q.legs = []
		q.chain = 0
		if q != p:
			q.role = "stack"
			q.timer = rng.randf_range(0.8, 2.8)
			var room := 1e9
			for x: PlayerState in teams[1 - offence]:
				if not x.benched:
					room = minf(room, x.pos.distance_to(q.pos))
			if room > cont_room and not q.benched:
				cont_room = room
				cont = q
	if cont != null:
		cont.timer = rng.randf_range(0.2, 0.5)
		if run_on:
			cont_go[cont] = true
	_zone_continuation(p)
	_trap_check(1 - offence)
	_defence_roles(1 - offence)

const RUN_ON_SPEED := 4.0
const RUN_ON_CLEAR := 5.0
var cont_go := {}
var run_on := true
func _runs_on(q: PlayerState, catcher: PlayerState) -> bool:
	if q.role != "cut" or q.benched or q.legs.is_empty() or Vector2(q.vel.x, q.vel.z).length() < RUN_ON_SPEED:
		return false
	var l0: Dictionary = q.legs[0]
	if l0.get("fake", false) or l0.get("plant", false) or l0.get("read", false) or l0.get("bite", false):
		return false
	var end: Vector3 = q.legs[-1].to
	return end.distance_to(Vector3(catcher.pos.x, 0, catcher.pos.z)) >= RUN_ON_CLEAR \
			and (end.x - catcher.pos.x) * dir[offence] > -3.0


func _marker() -> PlayerState:
	for q: PlayerState in teams[1 - offence]:
		if q.benched:
			continue
		if q.role == "mark" or (q.mark == holder and defence[1 - offence] == "person"):
			return q
	return null

const PICKUP_COUNT := 1.5

const DS_SLACK := 0.05
const RUN_ACROSS := 3.0
const DT_SLACK := 0.15
const GUARD_NEAR := 6.0
const CUP_MARGIN := 0.35
var _count_by: PlayerState
var _infraction := ""


func _count_legal(m: PlayerState) -> bool:
	if m != _count_by:
		if _count_by != null and stall_called > 0:
			say("Stalling one: a new marker")
		_count_by = m
		stall = 0.0
		stall_called = 0
	var gap := Vector2(m.pos.x - holder.pos.x, m.pos.z - holder.pos.z).length()
	if gap >= COUNT_RANGE:
		if stall_called > 0 or stall > 0.0:
			stall = 0.0
			stall_called = 0
		_infraction = ""
		return false
	var bad := marking_infraction(m)
	if bad == "":
		_infraction = ""
		return true
	if _infraction == "":
		_infraction = bad
		stats["marking"] = int(stats.get("marking", 0)) + 1
		var back := maxi(stall_called - 1, 0)
		say("\"%s\": the count back to %d" % [bad.capitalize(), back])
		stall = float(back)
		stall_called = back - 1 if back > 0 else 0
	return false

func marking_infraction(m: PlayerState) -> String:
	if holder == null or m == null:
		return ""
	var to_m := Vector3(m.pos.x - holder.pos.x, 0, m.pos.z - holder.pos.z)
	if to_m.length() < DISC_SPACE - DS_SLACK:
		var thrower_in := Vector3(holder.vel.x, 0, holder.vel.z).dot(to_m.normalized() if to_m.length() > 0.01 else Vector3.ZERO)
		if thrower_in < 0.5:
			return "disc space"
	for q: PlayerState in teams[1 - offence]:
		if q == m or q.benched or q.pos.distance_to(holder.pos) >= DOUBLE_TEAM - DT_SLACK:
			continue
		var sp := Vector2(q.vel.x, q.vel.z).length()
		if sp >= RUN_ACROSS or (sp > 0.8 and q.goal.distance_to(holder.pos) >= DOUBLE_TEAM - DT_SLACK):
			continue
		var guarding := q.mark != null and q.mark != holder and q.mark.team == offence and q.mark.pos.distance_to(q.pos) < GUARD_NEAR
		if not guarding:
			return "double team"
	return ""


func count_every() -> float:
	return PICKUP_COUNT if pickup else 1.0

func ai_stall() -> float:
	return stall * count_every()


func _hold(dt: float) -> void:
	if practice in CUT_DRILLS and _cs_hold(dt):
		return
	if practice in SMALL_DRILLS and _sd_hold(dt):
		return
	if pickup and small_game:
		_ss_throw()
	if practice == "leg_cut" and holder == teams[offence][0] and not teams[offence][1].legs.is_empty():
		lc_now = lc_leg(teams[offence][1])
	if practice == "leg_cut" and hold_time > LC_TIME and pr_result == "":
		_pr_count(false)
		pr_result = "NO THROW: all three legs gone by"
		_end_possession()
		set_phase(Phase.GOAL)
		return
	disc.pos = holder.pos + Vector3(0.3, 1.0, 0.0)
	if pick_left > 0.0:
		return
	if practice == "mark_drill" and not is_human(offence) and hold_time < MD_WAIT:
		hold_time += dt
		return
	hold_time += dt
	_bite_tick(dt)
	var m := _marker()
	if practice in DEF_COUNT and not is_human(offence) and hold_time > 0.8:
		stall += dt / count_every()
		var nc := int(stall)
		if nc > stall_called and nc >= 1:
			stall_called = nc
			if nc >= STALL:
				stats.stalls += 1
				say("\"Ten\": stall")
				_turnover(holder.pos, "stall", holder)
				return
			say("Stalling %d" % nc)
	elif practice != "":
		if (not is_human(offence) or ai_holds()) and hold_time > 0.8:
			stall = minf(stall + dt, 7.0 if cutter_seat != null else STALL - 1.0)
	elif m != null and hold_time > 0.8 and _count_legal(m):
		stall += dt / count_every()
		var n := int(stall)
		if n > stall_called and n >= 1:
			stall_called = n
			if n >= STALL:
				stats.stalls += 1
				say("\"Ten\": stall")
				_turnover(holder.pos, "stall", holder)
				return
			say("Stalling %d" % n)
	_holder_body(dt)
	if windup_left > 0.0:
		windup_left -= dt
		if windup_left <= 0.0:
			var r := pending
			var to := pending_to
			pending = null
			pending_to = null
			_throw(r, to)
		return
	if not is_human(offence) or ai_holds():
		_ai_throw()
	elif faking > 0.0:
		faking -= dt
		if faking <= 0.0 and not fake_then.is_empty():
			var f: Array = fake_then
			fake_then = []
			user_throw_opts(f[0], f[1], f[2])
	else:
		_auto_fake(dt)
		if human_aiming:
			var to_aim := Vector3(human_aim.x - holder.pos.x, 0, human_aim.z - holder.pos.z)
			pivot = to_aim.normalized() * PIVOT_AIM if to_aim.length() > 2.0 else Vector3.ZERO

func _start_throw(r: ThrowSolver.Release, to: PlayerState) -> void:
	from_pull = false
	if not is_human(offence) or ai_holds():
		human_threw = false
		free_throw = false
		aimed_at = null
	if practice == "you_cut" and cutter_seat != null:
		cs_vel = cutter_seat.vel
	if practice == "moving_recv" and cutter_seat != null and _marker() != null:
		mr_angle = mr_angle_now()
	if to != null:
		to.legs = []
	r = _rub_it_in(r, to)
	pending = r
	pending_to = to
	clear_preview()
	dishing = set_play == "give_and_go" and to != null and to.role == "set_dish"
	if to != null:
		to.role = "receive"
	windup_kind = r.kind
	windup_by = holder
	windup_left = windup_for(r)
	windups += 1
	sk_pending = _throw_skills(r, to) if is_human(offence) and not ai_holds() and not cs_throwing else []

func _over_time(dist: float) -> float:
	return 0.4 + 0.085 * dist if dist <= BLADE_RANGE else 0.55 + 0.14 * dist

func _open_at(spot: Vector3) -> bool:
	var nd: PlayerState = _nearest(1 - offence, spot, null)
	return nd == null or nd.pos.distance_to(spot) >= IO_NEAR

var async_ai := false
var ai_task := -1
var ai_plan := {}
var ai_delay := 0.1


var zone_look_log := false
var zone_look := {}
var zone_dbg_on := false
var zone_dbg: Array = []
var _zd_holder: PlayerState = null
var _zd_best := {}
func _ai_throw() -> void:
	if from_pull and hold_time < PULL_SET_MAX and not _d_set():
		return
	var fire := holder.inner.firefighter
	var mgr := holder.inner.manager
	var hurried := fire > 0.1
	if ai_task >= 0:
		if not WorkerThreadPool.is_task_completed(ai_task):
			return
		WorkerThreadPool.wait_for_task_completion(ai_task)
		ai_task = -1
		var done := ai_plan
		ai_plan = {}
		ai_delay = lerpf(ai_delay, (Time.get_ticks_msec() - int(done.t0)) / 1000.0, 0.3)
		if done.holder == holder and faking <= 0.0:
			_ai_finish(done)
		return
	if hold_time < (0.3 if hurried else QUICK_LOOK):
		return
	if faking > 0.0:
		faking -= DT
		return
	if look_again > 0.0:
		look_again -= DT
		if not look_quiet:
			_ai_look_fake()
		return
	look_quiet = false
	var d: int = dir[offence]
	var zone := defence[1 - offence] == "zone"
	var w := 0.5 * (float(WINDUP.backhand) + float(WINDUP.forehand))
	var best: PlayerState = null
	var best_score := -1e9
	var best_margin := -1e9
	var best_spot := Vector3.ZERO
	var best_kind := ""
	var safe: PlayerState = null
	var safe_margin := -1e9
	var safe_spot := Vector3.ZERO
	var zk := _others()
	var swung := zone and last_gain < 3.0 and hold_time < 2.5
	var cands: Array = []
	var seen_pose := mark_pose_seen()
	for p: PlayerState in teams[offence]:
		if p == holder or p.benched or (not cut_only.is_empty() and not p in cut_only):
			continue
		var zrole := _zone_slot(zk.find(p)) if zone else ""
		for space in ([0.0] if practice == "moving_recv" else [0.0, 4.0, DEEP_SPACE] if hurried else [0.0, 4.0]):
			var spot := p.pos
			var t := 0.8 + w
			for _k in 2:
				var to_goal := Vector3(p.goal.x - p.pos.x, 0, p.goal.z - p.pos.z)
				var ahead := Vector3.ZERO
				if to_goal.length() > 0.1:
					var pace := maxf(p.vel.length(), 0.8 * p.speed if p.role == "cut" else 2.0)
					ahead = to_goal.normalized() * minf(to_goal.length(), pace * t)
				ahead += Vector3(d * float(space), 0, 0)
				spot = p.pos + ahead
				spot = Vector3(clampf(spot.x, -Field.pitch_l + 1.0, Field.pitch_l - 1.0), 0,
						clampf(spot.z, -Field.pitch_w + 1.5, Field.pitch_w - 1.5))
				t = w + 0.3 + spot.distance_to(holder.pos) / 16.0
			var dist := spot.distance_to(holder.pos)
			if dist < (ZONE_SHORT if zone else MR_NEAR if practice == "moving_recv" else 5.0) or dist > ThrowSolver.MAX_REACH:
				continue
			if spot.x * d < -Field.pitch_goal + 1.0 or (spot.x - holder.pos.x) * d < -BACK_MOST:
				continue
			var r_t := p.pos.distance_to(spot) / (p.speed * 0.85) + 0.45
			var d_t := 1e9
			for q: PlayerState in teams[1 - offence]:
				if q.role == "mark":
					continue
				var turn := ZONE_CUP_TURN if zone and q.zone_role == "cup" and (spot.x - q.pos.x) * d > 0.5 else 0.0
				d_t = minf(d_t, maxf(q.pos.distance_to(spot) - tune.def_reach, 0.0) / (q.speed * 0.85) + 0.25 + turn)
			var breaking := is_break(holder.pos, spot)
			var lane_shut := (dist >= (ZONE_LANE_MIN if zone else LANE_MIN) or not zone) and not lane_open(holder.pos, spot, w)
			var cup := zone and through_cup(holder.pos, spot)
			var cand_kind := ""
			if cup and not breaking and dist <= THROUGH_RANGE and cup_gap(holder.pos, spot) >= THROUGH_GAP:
				var t_thr := w + 0.3 + dist / 16.0
				var t_ovr := w + 0.2 + _over_time(dist)
				if d_t - maxf(t_thr, r_t) >= d_t - maxf(t_ovr, r_t):
					cand_kind = "through"
					cup = false
					lane_shut = false
					t = t_thr
			if cand_kind == "through":
				pass
			elif cup and not breaking and dist <= CLOUD_RANGE:
				cand_kind = "cloud"
				cup = false
				t = w + 0.2 + _over_time(dist)
			elif cup and not breaking and dist <= OVER_RANGE:
				cand_kind = "over"
				cup = false
				t = w + 0.2 + _over_time(dist)
			elif breaking and holder.idx < HANDLERS and dist <= LEFTY_RANGE \
					and (spot - holder.pos).dot(Vector3(d, 0, 0).cross(Vector3.UP)) < 0.0 \
					and (spot.x - holder.pos.x) * d > LEFTY_GAIN:
				cand_kind = "lefty"
			elif breaking:
				cand_kind = "high"
			var margin := d_t - maxf(t, r_t)
			var blocked := breaking or cup or lane_shut
			if zone and zone_no_shut and not cand_kind in ["cloud", "over"] and dist >= ZONE_SHORT \
					and not lane_open(holder.pos, spot, w, true):
				continue
			if zone_look_log and zone:
				var key := "%s%s%s" % [zrole, ("/" + cand_kind) if cand_kind != "" else "", "/shut" if lane_shut else ""]
				zone_look[key] = maxf(float(zone_look.get(key, -9.0)), margin)
			if margin > safe_margin and not blocked:
				safe_margin = margin
				safe = p
				safe_spot = spot
			if r_t > t + float(tune.late) + (HOPE * fire if dist >= 30.0 else 0.0):
				continue
			var progress := (spot.x - holder.pos.x) * d
			if progress < 0.0:
				progress *= BACK_COST
			var wind_cost := WIND_RISK * wind_base.length() * maxf(t - w, 0.0)
			var sc := clampf(margin, -2.0, 2.0) * 3.0 * (1.0 - minf(1.0, 2.0 * fire)) \
					+ 0.06 * (1.0 - 0.6 * mgr) * progress \
					- (1.0 if dist > 40.0 else 0.0) - wind_cost
			if dist >= 30.0:
				sc += float(tune.huck_urge) * fire
			if blocked:
				var over_k := 0.5
				if cand_kind == "high":
					over_k = {"tight": 0.3, "deny_high": 0.8}.get(seen_pose, 0.5)
				sc -= float(tune.break_penalty) * (over_k if cand_kind in ["high", "lefty"] else 1.0) * (1.0 + mgr) \
						* (2.0 if no_break_on() else 1.0) * (BREAK_CARE if breaking else 1.0)
			if lane_shut:
				sc -= float(tune.lane_penalty) * (1.0 - minf(1.0, 3.0 * fire))
			if Field.in_attacking_endzone(spot, d):
				sc += 2.0
			if cand_kind == "through":
				sc -= THROUGH_RISK
			if zone:
				if zrole == "popper":
					sc += ZONE_POPPER
				if not cand_kind in ["cloud", "over"] and _ring_through(spot):
					sc += ZONE_THROUGH
				if swung and zrole in ["popper", "deep"] and progress > 5.0:
					sc += ZONE_CONTINUE
			if not zone and p.idx < HANDLERS and holder.idx >= HANDLERS and o_style(offence) == "handler":
				sc += HANDLER_TOUCH
			cands.append([sc, p, spot, margin, progress, zrole, cand_kind, blocked])
			if zone and ring_dbg and (cand_kind == "through" or _ring_through(spot)):
				ring_n[0] += 1
			if sc > best_score:
				best_score = sc
				best = p
				best_margin = margin
				best_spot = spot
				best_kind = cand_kind
	if zone_dbg_on and zone:
		if _zd_holder != holder:
			_zd_holder = holder
			_zd_best = {}
		for c: Array in cands:
			if float(c[4]) >= 5.0 and float(c[3]) > float(_zd_best.get("margin", -99.0)):
				_zd_best = {"margin": c[3], "gain": c[4], "role": c[5], "kind": c[6], "blocked": c[7], "at": hold_time,
						"score": c[0]}
	var swing_at := (float(tune.zone_swing) if zone else float(tune.swing)) - 2.0 * mgr
	if not zone and o_style(offence) == "cutter":
		swing_at = maxf(swing_at, RESET_LATE - 2.0 * mgr)
	var swinging := false
	if ai_stall() >= swing_at and (best == null or best_margin < float(tune.margin) * (ZONE_MARGIN if zone else 1.0)) and safe != null \
			and safe_margin >= float(tune.swing_margin):
		best = safe
		best_spot = safe_spot
		best_margin = safe_margin
		best_kind = ""
		swinging = true
	if zone and ring_dbg:
		ring_n[1] += 1
		if best != null and (best_kind == "through" or _ring_through(best_spot)):
			ring_n[2] += 1
	if best == null:
		return
	var need := float(tune.margin) * (ZONE_MARGIN if zone else 1.0)
	if best_kind == "through" or (zone and _ring_through(best_spot)):
		need *= THROUGH_NEED
	if Field.small_pitch():
		need = SMALL_MARGIN
	var gate := false
	if best_margin < need - 4.0 * fire and ai_stall() < 8.0 and not swinging:
		if not (ttb_gate and practice == "" and ttb_ai):
			return
		gate = true
	if hold_time < (ZONE_LOOK if zone else 1.0) and not hurried and (best_margin < tune.margin + WIDE_OPEN or best_kind != ""):
		return
	var right := Vector3(d, 0, 0).cross(Vector3.UP)
	var side := (best_spot - holder.pos).dot(right) * holder.hand()
	var flat := "forehand" if side > 0.0 else "backhand"
	var kind := flat
	var io := false
	var touch := false
	var marker0 := _marker()
	var marked := marker0 != null and marker0.pos.distance_to(holder.pos) < COUNT_RANGE
	var b_dist := best_spot.distance_to(holder.pos)
	var b_gain := (best_spot.x - holder.pos.x) * d
	if best_kind == "cloud":
		var u := rng.randf()
		if b_dist > BLADE_RANGE:
			u = OVER_BLADE + u * (1.0 - OVER_BLADE)
		if u < OVER_BLADE:
			kind = "blade"
		elif u < OVER_BLADE + OVER_HAMMER:
			kind = "hammer"
		elif u < OVER_BLADE + OVER_HAMMER + OVER_HIGH:
			kind = "high_" + flat
		else:
			kind = "cloud"
	elif best_kind == "high":
		var give_around := 2.0 * (1.0 - mark_around())
		var u := rng.randf()
		var seen := mark_pose_seen()
		var low_k := BREAK_LOW * give_around * (BREAK_LOW_DENY if seen == "deny_high" else 1.0)
		var high_k := BREAK_HIGH_TIGHT if seen == "tight" else (0.0 if seen == "deny_high" else BREAK_HIGH)
		if seen == "tight":
			low_k = 0.0
		if flat == "backhand" and not holder.lefty and holder.idx < HANDLERS and b_dist <= LEFTY_RANGE \
				and seen != "tight" and rng.randf() < LEFTY_SHARE * give_around:
			kind = "lefty_forehand"
		elif u < low_k:
			kind = "low_" + flat
		elif u < low_k + high_k:
			kind = "high_" + flat
		else:
			kind = "backhand" if flat == "forehand" else "forehand"
			io = true
	elif best_kind == "lefty":
		kind = "lefty_forehand"
	elif best_kind == "through":
		if rng.randf() < THROUGH_LOW:
			kind = "low_" + flat
		else:
			kind = "backhand" if flat == "forehand" else "forehand"
			io = true
	elif best_kind == "over":
		var u2 := rng.randf()
		if u2 < OVER_SCOOBER and b_dist <= float(ThrowSolver.RANGE.scoober):
			kind = "scoober"
		elif u2 < OVER_SCOOBER + OVER_TOP_HIGH:
			kind = "high_" + flat
		else:
			kind = "hammer"
	elif zone and absf((best_spot - holder.pos).dot(right)) >= ZONE_OVER_SWING \
			and best_margin - maxf(_over_time(b_dist) - (0.3 + b_dist / 16.0), 0.0) > ZONE_OVER_SPARE \
			and rng.randf() < ZONE_OVER_SHARE:
		var u3 := rng.randf()
		if u3 < 0.4 and b_dist <= float(ThrowSolver.RANGE.cloud):
			kind = "cloud"
		elif u3 < 0.6 and b_dist <= BLADE_RANGE:
			kind = "blade"
		elif u3 < 0.8:
			kind = "hammer"
		else:
			kind = "high_" + flat
	elif b_gain > SWING_GAIN and b_dist <= ThrowSolver.TOUCH_RANGE and _open_at(best_spot):
		touch = true
	elif marked and mark_pose_seen() != "deny_high" and rng.randf() < (OPEN_HIGH_TIGHT if mark_pose_seen() == "tight" else OPEN_HIGH):
		kind = "high_" + flat
	else:
		var nd: PlayerState = _nearest(1 - offence, best_spot, null)
		if nd != null and nd.pos.distance_to(best_spot) < IO_NEAR:
			var throw_right := (best_spot - holder.pos).normalized().cross(Vector3.UP)
			var off := (nd.pos - best_spot).dot(throw_right)
			io = (off < 0.0) if flat == "backhand" else (off > 0.0)
	if zone_dbg_on and zone:
		var fw := {}
		for c: Array in cands:
			if float(c[4]) >= 5.0 and float(c[3]) > float(fw.get("margin", -99.0)):
				fw = {"margin": c[3], "gain": c[4], "role": c[5], "kind": c[6], "blocked": c[7], "score": c[0]}
		zone_dbg.append({"gain": (best_spot.x - holder.pos.x) * d, "margin": best_margin, "score": best_score,
				"role": _zone_slot(zk.find(best)), "kind": kind, "swinging": swinging, "swung": swung, "hold": hold_time,
				"stall": ai_stall(), "fw_now": fw, "fw_hold": _zd_best.duplicate(), "hurried": hurried, "gate": gate})
	var plan := {"from": holder.pos, "spot": best_spot, "kind": kind, "io": io, "touch": touch, "flat": flat,
			"to_pos": best.pos, "to_goal": _cut_end(best), "to_vel": best.vel, "extra": 0.0, "best": best,
			"best_kind": best_kind, "side": side, "swinging": swinging, "hurried": hurried, "zone": zone, "fire": fire,
			"stall": ai_stall(),
			"mgr": mgr, "holder": holder, "place": _place(best), "gate": gate}
	if practice == "" and ttb_ai:
		_ttb_plan(plan, best, w)
		if gate:
			cands.sort_custom(func(a, b): return a[0] > b[0])
			var alts: Array = []
			var seen := {}
			for c in cands:
				var cp: PlayerState = c[1]
				if seen.has(cp):
					continue
				seen[cp] = true
				var csp: Vector3 = c[2]
				var cside := (csp - holder.pos).dot(right) * holder.hand()
				alts.append({"best": cp, "spot": csp, "to_pos": cp.pos, "to_goal": _cut_end(cp), "to_vel": cp.vel, "side": cside,
						"flat": "forehand" if cside > 0.0 else "backhand", "place": _place(cp), "recv": _ttb_recv(cp, csp),
						"recv_src": _recv_src(cp),
						"best_kind": best_kind if cp == best else ""})
				if alts.size() >= GATE_LOOKS:
					break
			plan["alts"] = alts
	if async_ai:
		plan["extra"] = ai_delay
		plan["t0"] = Time.get_ticks_msec()
		ai_plan = plan
		ai_task = WorkerThreadPool.add_task(_ai_solve.bind(plan))
		return
	_ai_solve(plan)
	_ai_finish(plan)

func _ai_solve(plan: Dictionary) -> void:
	if plan.get("ttb", false) and plan.get("gate", false):
		var alts: Array = plan.get("alts", [])
		var pool: Array = []
		var t0 := Time.get_ticks_usec()
		for i in alts.size():
			for k in alts[i]:
				plan[k] = alts[i][k]
			for e: Array in _ttb_weigh(plan, t0):
				if e[1].ok and float(e[1].near_d) <= GATE_NEAR:
					pool.append(e + [i])
		if bool(plan.get("zone", false)) and not String(plan.get("best_kind", "")) in ["cloud", "over", "high"]:
			var flat_f := pool.filter(func(e: Array) -> bool: return not _over_family(e[0]))
			if not flat_f.is_empty():
				pool = flat_f
		if String(plan.get("best_kind", "")) == "through":
			var thr := pool.filter(func(e: Array) -> bool: return _through_family(e[0]))
			if not thr.is_empty():
				pool = thr
		_mix_cost(pool, plan)
		for _try in TTB_TRIES:
			var choice := ThrowBundle.pick(pool, plan.history, _over_alone(plan), plan.get("style", ""), plan.get("rows", {}))
			if choice.is_empty():
				break
			var alt: Dictionary = alts[int(choice[4])]
			for k in alt:
				plan[k] = alt[k]
			if _ttb_solve_pick(plan, choice, alt.spot) and float(plan.ttb_near) <= GATE_NEAR:
				return
			plan.erase("r")
			pool.erase(choice)
		plan["gate_none"] = true
		return
	if plan.get("ttb", false):
		_ai_ttb(plan)
		if plan.has("r"):
			return
		plan["ttb_none"] = true
	var kind: String = plan.kind
	var io: bool = plan.io
	var touch: bool = plan.touch
	var flat: String = plan.flat
	var from: Vector3 = plan.from
	var best_spot: Vector3 = plan.spot + plan.get("place", Vector3.ZERO)
	var r: ThrowSolver.Release
	if touch:
		r = ThrowSolver.solve_touch(from, best_spot, kind)
		touch = r.reachable
	if not touch:
		r = ThrowSolver.solve_auto(from, best_spot, kind, io)
	if not r.reachable and (kind != flat or io):
		kind = flat
		io = false
		r = ThrowSolver.solve_auto(from, best_spot, kind)
	var t_real := float(WINDUP.get(kind, 0.35)) + r.flight_time + float(plan.extra)
	var to_pos: Vector3 = plan.to_pos
	var to_goal3: Vector3 = plan.to_goal
	var to_vel: Vector3 = plan.to_vel
	var to_goal := Vector3(to_goal3.x - to_pos.x, 0, to_goal3.z - to_pos.z)
	if to_goal.length() > 0.1 and to_vel.length() > 1.0:
		var lead := to_pos + to_goal.normalized() * minf(to_goal.length(), to_vel.length() * t_real)
		lead = Vector3(clampf(lead.x, -Field.pitch_l + 1.0, Field.pitch_l - 1.0), 0,
				clampf(lead.z, -Field.pitch_w + 1.5, Field.pitch_w - 1.5))
		lead += plan.get("place", Vector3.ZERO)
		if lead.distance_to(best_spot) > 1.0 and lead.distance_to(from) > 5.0:
			var r2 := ThrowSolver.solve_touch(from, lead, kind) if touch \
					else ThrowSolver.solve_auto(from, lead, kind, io)
			if r2.reachable:
				r = r2
	plan["r"] = r
	plan["kind"] = kind
	plan["io"] = io
	plan["touch"] = touch

func _ai_finish(plan: Dictionary) -> void:
	if plan.get("gate_none", false):
		stats["gate_waits"] = stats.get("gate_waits", 0) + 1
		look_again = LOOK_AGAIN
		look_quiet = true
		return
	if plan.get("gate", false):
		stats["gate_throws"] = stats.get("gate_throws", 0) + 1
	if plan.get("ttb_none", false) and not plan.hurried and ai_stall() < 7.0 and ttb_gate:
		stats["none_waits"] = stats.get("none_waits", 0) + 1
		look_again = LOOK_AGAIN
		look_quiet = true
		return
	if async_ai and plan.get("ttb", false) and plan.has("r") and not plan.hurried and ai_stall() < 7.0:
		var r0: ThrowSolver.Release = plan.r
		var live := _ttb_snapshot(plan.best, Vector3(r0.arrival.x, 0, r0.arrival.z))
		live["from"] = plan.from
		if not _ttb_weigh_one(live, r0.path, windup_for(r0), LEFTY_HAND if r0.kind == "lefty_forehand" else 1.0).ok:
			stats["stale_waits"] = stats.get("stale_waits", 0) + 1
			look_again = LOOK_AGAIN
			look_quiet = true
			return
	last_src = "%s%s near %.2f stall %.1f%s" % ["gate" if plan.get("gate", false) else "read", "/none" if plan.get("ttb_none", false) else "",
			float(plan.get("ttb_near", -1.0)), ai_stall(), "/swing" if plan.swinging else ""]
	var r: ThrowSolver.Release = plan.r
	var kind: String = plan.kind
	var best: PlayerState = plan.best
	var best_kind: String = plan.best_kind
	var best_spot: Vector3 = plan.spot
	var side: float = plan.side
	var swinging: bool = plan.swinging
	var hurried: bool = plan.hurried
	var zone: bool = plan.zone
	var fire: float = plan.fire
	var mgr: float = plan.mgr
	var meet := Vector3(r.arrival.x, 0, r.arrival.z)
	var r_meet := best.pos.distance_to(meet) / (best.speed * 0.85) + 0.45
	if not zone and not hurried and ai_stall() < 7.0 and r_meet > float(WINDUP.get(kind, 0.35)) + r.flight_time - float(tune.late):
		stats["late_waits"] = stats.get("late_waits", 0) + 1
		look_again = LOOK_AGAIN
		return
	if not zone and not hurried and ai_stall() < 7.0 and not path_open(holder.pos, r, float(WINDUP.get(kind, 0.35))):
		stats["lane_waits"] = stats.get("lane_waits", 0) + 1
		look_again = LOOK_AGAIN
		return
	var marker := _marker()
	if best_kind in ["high", "lefty"] and fakes_left > 0 and not hurried and ai_stall() < FAKE_LATEST \
			and marker != null and marker.pos.distance_to(holder.pos) < COUNT_RANGE:
		fakes_left -= 1
		_fake("pivot", -signf(side) if side != 0.0 else 1.0, body_rng.randf() < FAKE_LOW)
		return
	var tk: String = plan.get("ttb_pick", "")
	if plan.get("ttb", false):
		var picks: Dictionary = stats.get("ttb_picks", {})
		var pk := tk if tk != "" else "(none: %s)" % String(plan.get("ttb_why", ""))
		picks[pk] = int(picks.get(pk, 0)) + 1
		stats["ttb_picks"] = picks
		stats["ttb_ms"] = stats.get("ttb_ms", []) + [float(plan.get("ttb_ms", 0.0))]
		if tk != "":
			var rid := tk.get_slice("@", 0)
			ai_rows[offence][rid] = int(ai_rows[offence].get(rid, 0)) + 1
			ai_recent[offence].append(tk)
			if ai_recent[offence].size() > AI_RECENT:
				ai_recent[offence].pop_front()
	if fire > 0.1 and best_spot.distance_to(holder.pos) >= 30.0:
		say("#%d can't wait: the huck" % holder.number)
	elif mgr > 0.3 and swinging:
		say("#%d plays it safe" % holder.number)
	_start_throw(r, best)

const AI_RECENT := 8
const AI_TTB_NEW := 6
var _ttb_rot := 0
const AI_TTB_ROUNDS := [1, 7]
var ai_recent: Array = [[], []]
var ai_rows: Array = [{}, {}]
var _ttb_memo := {}
var ttb_ai := true

func _ttb_plan(plan: Dictionary, best: PlayerState, _w: float) -> void:
	plan.merge(_ttb_snapshot(best, plan.spot), true)
	plan["ttb"] = true
	var lv := {}
	for tg in ["overhead", "huck", "dump", "swing"]:
		lv[tg] = leaning(1 - offence, tg)
	plan["leans"] = lv
	var fv := fav(1 - offence, holder)
	plan["fav"] = fv if float(fv.get("lean", 0.0)) > 0.0 else {}
	plan["ttb_rot"] = _ttb_rot
	_ttb_rot += AI_TTB_NEW
	plan["history"] = ai_recent[offence].duplicate()
	plan["style"] = "show" if pickup else "match"
	plan["rows"] = (ai_rows[offence] as Dictionary).duplicate()
	plan["handler"] = holder.idx < HANDLERS
	plan["udbh_ok"] = _mark_on_left()

const UDBH_RUB := 0.5
const UDBH_OPEN := 6.0


func _rub_it_in(r: ThrowSolver.Release, to: PlayerState) -> ThrowSolver.Release:
	if not pickup or practice != "" or to == null or is_human(offence) and not ai_holds() or r.kind == ThrowSolver.UDBH:
		return r
	var at := Vector3(r.arrival.x, 0, r.arrival.z)
	var dd := Vector2(at.x - holder.pos.x, at.z - holder.pos.z).length()
	if not Field.in_attacking_endzone(at, dir[offence]) or not _wide_open(at) or dd < 12.0 or dd > 25.0 \
			or rng.randf() >= UDBH_RUB:
		return r
	var u := _user_release(holder.pos, Vector3(at.x, ThrowSolver.CATCH_HEIGHT, at.z), ThrowSolver.UDBH, {"roll": 1.0}, true)
	return u if u.reachable else r


func _wide_open(spot: Vector3) -> bool:
	var nd: PlayerState = _nearest(1 - offence, spot, null)
	return nd == null or Vector2(nd.pos.x - spot.x, nd.pos.z - spot.z).length() >= UDBH_OPEN

func _mark_on_left() -> bool:
	if holder == null:
		return false
	var right := Vector3(dir[offence], 0, 0).cross(Vector3.UP)
	for q: PlayerState in teams[1 - offence]:
		if not q.benched and q.role == "mark" and q.pos.distance_to(holder.pos) < COUNT_RANGE:
			return (q.pos - holder.pos).dot(right) * holder.hand() < -0.3
	return true

func _ttb_snapshot(best: PlayerState, spot: Vector3) -> Dictionary:
	var defs: Array = []
	for q: PlayerState in teams[1 - offence]:
		if q.benched:
			continue
		defs.append({"pos": Vector3(q.pos.x, 0, q.pos.z), "vel": Vector3(q.vel.x, 0, q.vel.z), "speed": q.speed,
				"tall": q.height, "mark": q.role == "mark" and q.pos.distance_to(holder.pos) < COUNT_RANGE, "of": q.mark,
				"leap": (LEAP_MORE if q.jump_h > JUMP_H + 0.1 else 0.0) + maxf(q.reach_extra(), 0.0) + (q.jump_h - JUMP_H),
				"pose": mark_pose_seen()})
	return {"defs": defs, "recv": _ttb_recv(best, spot), "recv_src": _recv_src(best), "react": float(tune.react),
			"react_wind": float(tune.react) * PR_REACT,
			"cup": _cup_snapshot()}

func _ttb_recv(best: PlayerState, spot: Vector3) -> Dictionary:
	return _recv_at(_recv_src(best), spot)

func _cut_end(p: PlayerState) -> Vector3:
	if p.role == "cut" and not p.legs.is_empty():
		return p.legs[-1].to
	return p.goal

func _recv_src(best: PlayerState) -> Dictionary:
	return {"pos": Vector3(best.pos.x, 0, best.pos.z), "vel": Vector3(best.vel.x, 0, best.vel.z), "goal": _cut_end(best),
			"cut": best.role == "cut", "speed": best.speed, "vmax": best.top_speed(), "acc": best.accel, "decel": best.decel,
			"top": CATCH_TOP + best.reach_extra(), "who": best}

static func _recv_at(src: Dictionary, spot: Vector3) -> Dictionary:
	var pos: Vector3 = src.pos
	var v: Vector3 = src.vel
	var goal: Vector3 = src.goal
	var run := Vector3(spot.x - pos.x, 0, spot.z - pos.z)
	var dir := run.normalized() if run.length() > 0.1 else Vector3.ZERO
	var on := Vector3(goal.x - pos.x, 0, goal.z - pos.z).dot(dir)
	return {"pos": pos, "dir": dir, "lag": maxf(0.0, -v.dot(dir)) / float(src.decel),
			"pace": maxf(v.length(), 0.8 * float(src.speed) if src.cut else 2.0),
			"v0": maxf(v.dot(dir), 0.0), "vmax": src.vmax, "acc": src.acc,
			"stop": maxf(run.length(), on), "who": src.who, "speed": src.speed, "top": src.top, "reach": REACH}

const PLACE := 0.6
const PLACE_NEAR := 3.0
const GATE_LOOKS := 3
const GATE_NEAR := 0.1
var ttb_gate := true
func _place(p: PlayerState) -> Vector3:
	var nd: PlayerState = null
	var nd_d := PLACE_NEAR
	for q: PlayerState in teams[1 - offence]:
		if q.benched or q.role == "mark":
			continue
		var dd := Vector2(q.pos.x - p.pos.x, q.pos.z - p.pos.z).length()
		if dd < nd_d:
			nd_d = dd
			nd = q
	if nd == null:
		return Vector3.ZERO
	var away := Vector3(p.pos.x - nd.pos.x, 0, p.pos.z - nd.pos.z)
	return away.normalized() * PLACE if away.length() > 0.05 else Vector3.ZERO

func _ai_ttb(plan: Dictionary) -> void:
	var weighed := _ttb_weigh(plan, Time.get_ticks_usec())
	_mix_cost(weighed, plan)
	for _try in TTB_TRIES:
		var choice := ThrowBundle.pick(weighed, plan.history, _over_alone(plan), plan.get("style", ""), plan.get("rows", {}))
		if choice.is_empty():
			plan["ttb_why"] = "none ok" if _try == 0 and not weighed.is_empty() else ("none solved" if _try == 0 else "none ok in full")
			return
		if _ttb_solve_pick(plan, choice, plan.spot):
			return
		weighed.erase(choice)
	plan["ttb_why"] = "none ok in full"

const OVER_ALONE_STALL := 6.0
func _over_alone(plan: Dictionary) -> bool:
	return plan.get("hurried", false) or float(plan.get("stall", 0.0)) >= OVER_ALONE_STALL

func _mix_cost(weighed: Array, plan: Dictionary) -> void:
	var leans: Dictionary = plan.get("leans", {})
	var fv: Dictionary = plan.get("fav", {})
	if leans.is_empty() and fv.is_empty():
		return
	var from: Vector3 = plan.from
	var d: int = dir[offence]
	for i in weighed.size():
		var x: Array = weighed[i]
		if not x[1].ok:
			continue
		var sp: Vector3 = x[3]
		var kind: String = String(x[2].get("kind", "")) if x[2] is Dictionary else ""
		var tags := _play_tags(kind, from, sp, d, Vector2(sp.x - from.x, sp.z - from.z).length() >= HUCK_LEN, false)
		var cost := 0.0
		for tg: String in tags:
			cost = maxf(cost, float(leans.get(tg, 0.0)))
		if not fv.is_empty() and x[0] is Array:
			var ko: Array = ThrowBundle.opts_for(ThrowBundle.row(String(x[0][0])), float(x[0][1]))
			var o: Dictionary = ko[1]
			var long := Vector2(sp.x - from.x, sp.z - from.z).length() >= FAV_HUCK
			if fav_key(String(ko[0]), o.get("io", false), o.get("oi", false) and not o.get("io", false), long) == fv.key:
				cost = maxf(cost, float(fv.lean))
		if cost > 0.0:
			var res: Dictionary = (x[1] as Dictionary).duplicate()
			res.score = float(res.score) - MIX_COST * cost
			x[1] = res

func _ttb_weigh(plan: Dictionary, t0: int) -> Array:
	var from: Vector3 = plan.from
	var spot0: Vector3 = plan.spot
	var place: Vector3 = plan.get("place", Vector3.ZERO)
	var spots: Array = [spot0 + place]
	var windy := ThrowSolver.wind.length() > 0.5
	var saved := [ThrowSolver.rounds, ThrowSolver.iters]
	ThrowSolver.rounds = AI_TTB_ROUNDS[0]
	ThrowSolver.iters = AI_TTB_ROUNDS[1]
	if _ttb_memo.size() > 6000:
		_ttb_memo.clear()
	var weighed: Array = []
	var skipped := 0
	for spot: Vector3 in spots:
		var to := Vector3(spot.x - from.x, 0, spot.z - from.z)
		var dist := to.length()
		if dist < 1.0:
			continue
		var yaw := atan2(to.z, to.x)
		var fams: Array = ThrowBundle.AI_FAMILIES
		var rot := int(plan.get("ttb_rot", 0)) % fams.size()
		for fi in fams.size():
			var f: Array = fams[(fi + rot) % fams.size()]
			if dist > ThrowBundle.AI_LONG and not f[0] in ThrowBundle.AI_LONG_FAMILIES:
				continue
			var ko := ThrowBundle.opts_for(ThrowBundle.row(f[0]), f[1], plan.flat, dist)
			var kind: String = ko[0]
			var opts: Dictionary = ko[1].duplicate()
			if ThrowSolver.RANGE.has(kind) and dist > float(ThrowSolver.RANGE[kind]):
				continue
			if kind == "lefty_forehand" and not plan.handler:
				continue
			if kind == ThrowSolver.UDBH and not (ThrowBundle.udbh_on and plan.get("udbh_ok", false)):
				continue
			if opts.get("low", false) and kind in ["backhand", "forehand"]:
				kind = "low_" + kind
			var key := "%s|%d|%.0f|%s" % [ThrowBundle.family_key(f), roundi(dist), ThrowSolver.hand, ThrowSolver.wind.snapped(Vector3.ONE * 0.5)]
			if windy:
				key += "|%d" % roundi(rad_to_deg(yaw) / 15.0)
			var m: Variant = _ttb_memo.get(key)
			if m == null:
				if int(plan.get("ttb_new", 0)) >= AI_TTB_NEW:
					skipped += 1
					continue
				plan["ttb_new"] = int(plan.get("ttb_new", 0)) + 1
				var r := _user_release(from, spot, kind, opts, true)
				if not r.reachable:
					_ttb_memo[key] = {"ok": false}
					continue
				var full := DiscFlight.simulate(r.state, ThrowSolver.SOLVE_DT, 0.0, r.flight_time + 0.8, ThrowSolver.wind)
				var local: Array = []
				for e in full:
					var p: Vector3 = e[1] - from
					local.append([e[0], Vector3(p.x, p.y, p.z).rotated(Vector3.UP, yaw)])
				m = {"ok": true, "kind": r.kind, "path": local, "d": dist, "ft": r.flight_time, "w": windup_for(r),
						"mark_k": LEFTY_HAND if r.kind in ["lefty_forehand", ThrowSolver.UDBH] else 1.0}
				_ttb_memo[key] = m
			if not m.ok:
				continue
			var k := dist / float(m.d)
			var path: Array = []
			for e in m.path:
				var lp: Vector3 = e[1]
				var wp := Vector3(lp.x * k, lp.y, lp.z * k).rotated(Vector3.UP, -yaw)
				path.append([e[0], from + wp])
			var res := _ttb_weigh_one(plan, path, float(m.get("w", WINDUP.get(m.kind, 0.35))), float(m.get("mark_k", 1.0)), String(m.kind))
			weighed.append([f, res, m, spot])
	ThrowSolver.rounds = saved[0]
	ThrowSolver.iters = saved[1]
	plan["ttb_ms"] = (Time.get_ticks_usec() - t0) / 1000.0
	plan["ttb_n"] = weighed.size()
	plan["ttb_skipped"] = skipped
	plan["ttb_weighed"] = weighed
	return weighed


const TTB_TRIES := 3
func _ttb_solve_pick(plan: Dictionary, choice: Array, spot0: Vector3) -> bool:
	var from: Vector3 = plan.from
	var f: Array = choice[0]
	var spot: Vector3 = choice[3]
	var dist := Vector3(spot.x - from.x, 0, spot.z - from.z).length()
	plan["ttb_near"] = float(choice[1].near_d)
	var ko2 := ThrowBundle.opts_for(ThrowBundle.row(f[0]), f[1], plan.flat, dist)
	var kind2: String = ko2[0]
	var opts2: Dictionary = ko2[1].duplicate()
	if opts2.get("low", false) and kind2 in ["backhand", "forehand"]:
		kind2 = "low_" + kind2
	var target := spot
	var t_real := float(choice[2].get("w", WINDUP.get(choice[2].kind, 0.35))) + float(choice[2].ft) + float(plan.extra)
	var to_pos: Vector3 = plan.to_pos
	var to_goal := Vector3(plan.to_goal.x - to_pos.x, 0, plan.to_goal.z - to_pos.z)
	var to_vel: Vector3 = plan.to_vel
	if to_goal.length() > 0.1 and to_vel.length() > 1.0:
		var lead := to_pos + to_goal.normalized() * minf(to_goal.length(), to_vel.length() * t_real)
		lead = Vector3(clampf(lead.x, -Field.pitch_l + 1.0, Field.pitch_l - 1.0), 0,
				clampf(lead.z, -Field.pitch_w + 1.5, Field.pitch_w - 1.5))
		lead += spot - spot0
		if lead.distance_to(spot) > 1.0 and lead.distance_to(from) > 5.0:
			target = lead
	var r2 := _user_release(from, target, kind2, opts2, true)
	if not r2.reachable and target != spot:
		r2 = _user_release(from, spot, kind2, opts2, true)
	if not r2.reachable:
		plan["ttb_why"] = "the pick did not get there in full"
		return false
	var as_thrown := plan
	if target != spot and plan.has("recv_src"):
		as_thrown = plan.duplicate()
		as_thrown["recv"] = _recv_at(plan.recv_src, target)
	var res2 := _ttb_weigh_one(as_thrown, r2.path, windup_for(r2), LEFTY_HAND if r2.kind == "lefty_forehand" else 1.0, r2.kind)
	if not res2.ok or float(res2.near_d) > float(choice[1].near_d) + GATE_NEAR:
		return false
	plan["ttb_near"] = float(res2.near_d)
	plan["r"] = r2
	plan["kind"] = r2.kind
	plan["io"] = r2.inside_out
	plan["touch"] = r2.touch
	plan["ttb_pick"] = ThrowBundle.family_key(f)
	return true

func _move_players(dt: float) -> void:
	_look(dt)
	for t in 2:
		for p: PlayerState in teams[t]:
			if p.benched:
				continue
			p.air = maxf(0.0, p.air - dt)
			p.sold = maxf(0.0, p.sold - dt)
			if p == air_by and p.air > 0.0:
				p.pos += Vector3(p.vel.x, 0, p.vel.z) * dt
				p._remember()
				continue
			var cutting := is_cutting(p)
			if cutting and not p.was_cutting:
				p.cut_n += 1
			p.was_cutting = cutting
			if p == dive_by:
				_dive_move(p, dt)
				continue
			if pull_running() and p == teams[pulling_team()][3]:
				p._remember()
				continue
			if practice != "" and practice != "throw" and phase == Phase.GOAL:
				p.steer = Vector3.ZERO
				p.stop(dt)
				_off_glass(p)
				continue
			if p == holder or (pick_left > 0.0 and phase == Phase.HOLD and p.team == offence) \
					or (practice == "throw" and p == teams[offence][0]) \
					or (phase == Phase.LINE_UP and p == teams[pulling_team()][3]):
				p.stop(dt)
				_off_glass(p)
				continue
			if p == cutter_seat and practice == "moving_recv":
				p.steer = p.steer.limit_length(MR_WALK)
			if _is_seat(p) and p.steer.length_squared() >= 0.01:
				p.goal = _in_field(p.pos + p.steer.normalized() * SEAT_AHEAD)
				p.sprint = p.steer.length() > 0.7
			elif _is_seat(p) and not p.role in ["receive", "fetch"]:
				p.goal = p.pos
				p.sprint = false
			elif multi() and _hum.has(p) and p.steer.length_squared() < 0.01:
				p.goal = p.pos
				p.sprint = false
			elif p.steer.length_squared() < 0.01:
				if practice == "throw" or (practice == "defence_drill" and p.team == offence):
					_tp_goal(p, dt)
				elif phase == Phase.HOLD and deep_by[p.team] == p and (_is_h(p) or not is_human(p.team)):
					p.goal = _deep_spot(p)
				else:
					_ai_goal(p, dt)
				if practice in ["cup_pop", "cup_def"]:
					_cp_clamp(p)
				elif practice in GB_DRILLS:
					_gb_clamp(p)
				if holder != null and p.role != "mark":
					_round_thrower(p)
			if phase == Phase.LINE_UP and p.team == pulling_team() and not p.benched:
				_pull_lineup_goal(p)
			p.move(dt)
			if practice in GB_DRILLS:
				_gb_keep(p)
			if phase == Phase.LINE_UP and p.team == pulling_team():
				var line := -Field.pitch_goal * dir[p.team]
				if p.pos.x * dir[p.team] > line * dir[p.team] - 0.05:
					p.pos.x = line - dir[p.team] * 0.05
			_off_glass(p)
	if holder != null:
		for t in 2:
			for p: PlayerState in teams[t]:
				if p != holder and not p.benched and not (practice == "throw" and p == teams[offence][0]):
					_keep_off_thrower(p)
	_keep_apart()

const APART := 0.6
const APART_PASSES := 6
const YIELD_BY := 0.3


func _keep_apart() -> void:
	if scripted:
		return
	var on: Array = []
	for t in 2:
		for q: PlayerState in teams[t]:
			if not q.benched:
				on.append(q)
	for _pass in APART_PASSES:
		var moved := false
		for i in on.size():
			var a: PlayerState = on[i]
			for j in range(i + 1, on.size()):
				var b: PlayerState = on[j]
				if holder != null and (a == holder or b == holder):
					continue
				var off := Vector3(b.pos.x - a.pos.x, 0, b.pos.z - a.pos.z)
				var dd := off.length()
				if dd >= APART:
					continue
				var n := off / dd if dd > 0.001 else Vector3(0, 0, 1)
				var in_a := a.vel.dot(n)
				var in_b := -b.vel.dot(n)
				var share_a := 0.5
				if in_a > in_b + YIELD_BY:
					share_a = 1.0
				elif in_b > in_a + YIELD_BY:
					share_a = 0.0
				if dive_by != null and (a == dive_by or b == dive_by):
					share_a = 0.0 if a == dive_by else 1.0
				var push := APART - dd
				moved = true
				a.pos -= n * push * share_a
				b.pos += n * push * (1.0 - share_a)
				if share_a > 0.0 and in_a > 0.0:
					a.vel -= n * in_a
					if _pass == 0:
						a.vel = (a.vel + _around(a, n) * in_a * AROUND).limit_length(maxf(a.vel.length(), in_a))
				if share_a < 1.0 and in_b > 0.0:
					b.vel += n * in_b
					if _pass == 0:
						b.vel = (b.vel + _around(b, -n) * in_b * AROUND).limit_length(maxf(b.vel.length(), in_b))
		if not moved:
			break

const AROUND := 0.8
func _around(q: PlayerState, n: Vector3) -> Vector3:
	var side := n.cross(Vector3.UP)
	var to_goal := Vector3(q.goal.x - q.pos.x, 0, q.goal.z - q.pos.z)
	return side if to_goal.dot(side) >= 0.0 else -side

const GLASS_BODY := 0.35
const GLASS_SLIDE := 3.0


func _off_glass(p: PlayerState) -> void:
	for w: Dictionary in walls:
		var hs: Vector3 = w.size * 0.5
		var local: Vector3 = (p.pos - w.c).rotated(Vector3.UP, -w.yaw)
		var in_x: float = hs.x + GLASS_BODY - absf(local.x)
		var in_z: float = hs.z + GLASS_BODY - absf(local.z)
		if in_x <= 0.0 or in_z <= 0.0:
			continue
		var n := Vector3(cos(w.yaw), 0, -sin(w.yaw))
		var along := Vector3(sin(w.yaw), 0, cos(w.yaw))
		if in_x < in_z:
			var sd := signf(local.x) if local.x != 0.0 else 1.0
			p.pos += n * sd * in_x
			var vn := p.vel.dot(n)
			if vn * sd < 0.0:
				p.vel -= n * vn
			if absf(p.vel.dot(along)) < 1.0:
				p.vel += along * (signf(local.z) if local.z != 0.0 else 1.0) * GLASS_SLIDE
		else:
			var sz := signf(local.z) if local.z != 0.0 else 1.0
			p.pos += along * sz * in_z
			var va := p.vel.dot(along)
			if va * sz < 0.0:
				p.vel -= along * va

func _deep_spot(p: PlayerState) -> Vector3:
	var d: int = dir[offence]
	var deepest := -1e9
	for a: PlayerState in teams[offence]:
		if not a.benched:
			deepest = maxf(deepest, a.pos.x * d)
	var hz: float = holder.pos.z if holder != null else 0.0
	var x := clampf(d * (deepest + DEEP_PAST), -Field.pitch_l + 1.5, Field.pitch_l - 1.5)
	return Vector3(x, 0, clampf(hz * 0.4, -Field.pitch_w + 2.0, Field.pitch_w - 2.0))

func _round_thrower(p: PlayerState) -> void:
	var hp := Vector3(holder.pos.x, 0, holder.pos.z)
	if p.team != offence:
		var guarding := p.mark != null and p.role != "zone" and p.mark.pos.distance_to(hp) < DOUBLE_TEAM + ARM
		var off := Vector3(p.goal.x - hp.x, 0, p.goal.z - hp.z)
		if not guarding and off.length() < DOUBLE_TEAM:
			p.goal = hp + (off.normalized() if off.length() > 0.1 else Vector3(-dir[offence], 0, 0)) * DOUBLE_TEAM
	var a := Vector3(p.pos.x, 0, p.pos.z)
	var seg := Vector3(p.goal.x, 0, p.goal.z) - a
	var len2 := seg.length_squared()
	if len2 < 0.01:
		return
	var t := clampf((hp - a).dot(seg) / len2, 0.0, 1.0)
	var near := a + seg * t
	var miss := near - hp
	if miss.length() >= ROUND or t <= 0.0 or t >= 1.0:
		return
	var side := miss.normalized() if miss.length() > 0.05 else seg.normalized().cross(Vector3.UP)
	p.goal = hp + side * (ROUND + 0.4) + seg.normalized() * 0.8

func _keep_off_thrower(p: PlayerState) -> void:
	var r := DISC_SPACE if p.role == "mark" else ARM
	var off := Vector3(p.pos.x - holder.pos.x, 0, p.pos.z - holder.pos.z)
	var dd := off.length()
	if dd >= r:
		return
	var n := off / dd if dd > 0.01 else Vector3(-dir[offence], 0, 0)
	p.pos = Vector3(holder.pos.x, 0, holder.pos.z) + n * r
	var inward := p.vel.dot(n)
	if inward < 0.0:
		p.vel -= n * inward


func _ai_goal(p: PlayerState, dt: float) -> void:
	var on_o: bool = p.team == offence
	var d: int = dir[offence]
	if practice in SMALL_DRILLS and _sd_goal(p, dt):
		return
	if pickup and small_game and p.team == offence and _ss_goal(p, dt):
		return
	if practice == "moving_recv" and not on_o and p.mark == holder and holder != null:
		_mr_mark(p, dt)
		return
	if practice == "breakaway" and on_o and p != holder and not p.benched and p.role in ["stack", "cut", "lane"]:
		if holder != null:
			bk_stack_tick()
			p.goal = bk_stack_spot(p)
			p.sprint = bk_cutter == p or p.pos.distance_to(p.goal) > 2.0
		else:
			p.goal = bk_lane.get(p, p.pos)
			p.sprint = true
		return
	if practice == "mark_drill" and on_o and p != holder and p.role in ["stack", "cut"]:
		_md_receiver(p, dt)
		return
	match p.role:
		"line":
			p.goal = p.pos
		"wait":
			var line_x := pull_line0 + d * RUN_UP * phase_time
			if release != null:
				var stop_x: float = release.arrival.x - d * RUN_UP_SHORT
				if (line_x - stop_x) * d > 0.0:
					line_x = stop_x
			if (line_x - p.pos.x) * d < 0.0:
				line_x = p.pos.x
			p.goal = Vector3(line_x, 0, p.pos.z)
			p.sprint = false
		"cover":
			if defence[p.team] == "zone" and release != null:
				p.goal = zone_spot(p, Vector3(release.arrival.x, 0, release.arrival.z), d)
			else:
				p.goal = p.mark.pos + Vector3(d * 2.0, 0, 0)
			p.sprint = p.pos.distance_to(p.goal) > _stop_room(p)
		"receive":
			if phase == Phase.PULL and rolling:
				p.goal = _in_field(_roll_meet(p))
				p.sprint = p.pos.distance_to(p.goal) > 1.0
				return
			if phase == Phase.PULL and release != null and pull_opts.get("roll", false):
				var land := Vector3(release.arrival.x, 0, release.arrival.z)
				var way := Vector3(-d, 0, 0)
				if release.path.size() > 2:
					var a: Vector3 = release.path[-2][1]
					var b: Vector3 = release.path[-1][1]
					if Vector2(b.x - a.x, b.z - a.z).length() > 0.01:
						way = _roll_way(Vector3(b.x - a.x, 0, b.z - a.z), -d).normalized()
				p.goal = _in_field(land + way * ROLL_FIELD)
				p.sprint = p.pos.distance_to(p.goal) > _stop_room(p)
				return
			if phase in [Phase.FLIGHT, Phase.PULL] and release != null:
				p.goal = _catch_spot(p, release)
				var plan := _line_plan(p, release, p.goal)
				p.line_plan = plan.get("kind", "")
				if p.line_plan == "hopeless":
					p.goal = _foot_in(p.pos)
					return
				if p.line_plan == "greatest":
					p.goal = plan.spot
					p.sprint = p.pos.distance_to(p.goal) > _stop_room(p)
					return
				if plan.has("spot"):
					p.goal = plan.spot
				var spot := p.goal
				if box_holding.has(p):
					p.sprint = p.pos.distance_to(spot) > 2.5
					return
				if not is_pull and catch_spare > READ_ATTACK and not attacking.has(p) and _read_alone(p, spot):
					p.goal = spot + catch_dir * READ_BACK
				elif not is_pull:
					if not attacking.has(p):
						attacking.append(p)
					var through := Vector3(spot.x - p.pos.x, 0, spot.z - p.pos.z)
					if through.length() > 0.5:
						p.goal += through.normalized() * RUN_THROUGH
					elif catch_dir.length() > 0.1:
						p.goal -= catch_dir * RUN_THROUGH
				p.sprint = true
				if not is_pull and p.team == offence:
					var kept := _foot_in(p.goal)
					if kept.distance_to(p.goal) > 0.01:
						p.goal = kept
						p.sprint = p.pos.distance_to(p.goal) > _stop_room(p)
			elif phase == Phase.HOLD and holder != null and (human_threw or practice in DEEP_DRILLS) and pending != null \
					and pending_to == p:
				p.goal = _foot_in(Vector3(pending.arrival.x, 0, pending.arrival.z))
				p.sprint = p.pos.distance_to(p.goal) > 2.0
			elif phase == Phase.HOLD and holder != null and pending != null and pending_to == p \
					and Field.in_attacking_endzone(Vector3(pending.arrival.x, 0, pending.arrival.z), d):
				p.goal = _foot_in(Vector3(pending.arrival.x, 0, pending.arrival.z), d)
				p.sprint = p.pos.distance_to(p.goal) > _stop_room(p)
			elif phase == Phase.HOLD and holder != null and pending != null and pending_to == p \
					and Vector2(pending.arrival.x - p.pos.x, pending.arrival.z - p.pos.z).length() > LED_FROM:
				p.goal = _foot_in(Vector3(pending.arrival.x, 0, pending.arrival.z))
				p.sprint = true
			elif phase == Phase.HOLD and holder != null:
				var to_thrower := Vector3(holder.pos.x - p.pos.x, 0, holder.pos.z - p.pos.z)
				p.goal = p.pos + to_thrower.normalized() * minf(ATTACK, maxf(to_thrower.length() - 4.0, 0.0))
				p.sprint = true
		"fetch":
			pass
		"hold":
			p.goal = p.pos
		"mark":
			var hp := holder.pos if holder != null else Vector3(disc.pos.x, 0, disc.pos.z)
			p.goal = hp + _mark_leaned(p, dt) * mark_dist()
			var dl := leaning(p.team, "dump")
			if dl > 0.0 and holder != null and not is_human(p.team) and defence[p.team] != "zone":
				p.goal += Vector3(-dir[offence] * LEARN_MARK * dl, 0, 0)
			if bitten == "lunge" and bite_by == p:
				p.goal += bite_shift
			elif faking > 0.0:
				p.goal += fake_shift
			if pivot.length() > 0.05 and pivot_follow:
				p.goal += Vector3(0, 0, pivot.z) * PIVOT_FOLLOW
		"guard", "chase":
			_defend(p)
		"zone":
			_zone(p)
		_:
			if on_o:
				_offence_goal(p, dt)
			else:
				_defend(p)

func _defend(p: PlayerState) -> void:
	var a: PlayerState = p.mark
	var d: int = dir[offence]
	if phase == Phase.FLIGHT and fav_help[p.team] == p and not is_pull and release != null and not is_human(p.team) \
			and Vector2(release.arrival.x - release.state.pos.x, release.arrival.z - release.state.pos.z).length() >= FAV_HUCK \
			and fav_on and not fav(p.team, thrower).is_empty():
		p.goal = _catch_spot(p, release)
		p.sprint = true
		return
	if _reacting(p):
		var land := Vector3(release.arrival.x, 0, release.arrival.z)
		var left: float = release.path[-1][0] - disc.time if release.path.size() > 0 else 0.0
		var reach_t := maxf(p.pos.distance_to(land) - float(tune.def_reach), 0.0) / p.speed
		var hangs := release.flight_time >= SET_HANG
		var huck := (last_band.ends_with("long") or hangs) and reach_t < left + HUCK_CONVERGE
		if a == receiver or huck:
			p.goal = _catch_spot(p, release)
			if box_holding.has(p):
				p.sprint = p.pos.distance_to(p.goal) > 2.5
				return
			var through := Vector3(p.goal.x - p.pos.x, 0, p.goal.z - p.pos.z)
			if through.length() > 0.2:
				p.goal += through.normalized() * RUN_THROUGH
			p.sprint = true
			return
		if p.pos.distance_to(land) < 6.0:
			p.goal = land
			p.sprint = true
			return
	if phase == Phase.HOLD and pending != null and pending_to == a and holder != null \
			and float(WINDUP.get(pending.kind, 0.35)) - windup_left > float(tune.react) * PR_REACT:
		var at := Vector3(pending.arrival.x, 0, pending.arrival.z)
		var back := Vector3(holder.pos.x - at.x, 0, holder.pos.z - at.z)
		p.goal = at + (back.normalized() if back.length() > 0.1 else Vector3.ZERO)
		p.sprint = true
		return
	var seen := _seen(p, a)
	var sv := _seen_vel(p, a)
	var seen_now := seen
	seen += Vector3(sv.x, 0, sv.z) * float(tune.anticipate)
	var to_disc := (Vector3(disc.pos.x, 0, disc.pos.z) - seen)
	var lean := to_disc.normalized() * float(tune.lean) if to_disc.length() > 0.5 else Vector3.ZERO
	var deep_k: float = float(tune.goal_side) * float(tune.tight)
	var in_range := holder != null and seen.distance_to(holder.pos) < IN_RANGE
	var shade := Vector3.ZERO
	if in_range:
		deep_k = float(tune.goal_side) * float(tune.tight_near)
		var open := -signf(mark_side().z) if absf(mark_side().z) > 0.1 else 0.0
		shade = Vector3(0, 0, open * float(tune.shade))
	var under := -sv.x * d
	if under > 2.0:
		deep_k = lerpf(deep_k, float(tune.under_gap), clampf((under - 2.0) / 3.0, 0.0, 1.0))
	deep_k *= 1.0 - LEARN_TIGHT * leaning(p.team, "overhead")
	deep_k *= 1.0 - LEARN_TIGHT * hot(a)
	deep_k += LEARN_DEEP * leaning(p.team, "huck")
	if front_stack(p):
		deep_k += LEARN_DEEP * leaning(p.team, "front_deep")
	if holder != null and phase == Phase.HOLD:
		if (seen.x - holder.pos.x) * d > 4.0:
			var brk_side := signf(mark_side().z) if absf(mark_side().z) > 0.1 else 0.0
			shade += Vector3(0, 0, brk_side * LEARN_CHEAT * leaning(p.team, "swing"))
	if no_deep[p.team]:
		deep_k += NO_DEEP
		lean = Vector3.ZERO
		shade = Vector3.ZERO
	p.goal = seen + Vector3(d * deep_k, 0, 0) + lean + shade
	p.goal = _fav_lean(p, p.goal, seen)
	if holder != null and phase == Phase.HOLD and (seen.x - holder.pos.x) * d < -1.0:
		var to_h := Vector3(holder.pos.x - seen.x, 0, holder.pos.z - seen.z)
		var front := seen + (to_h.normalized() * 1.5 if to_h.length() > 1.5 else Vector3.ZERO)
		p.goal = p.goal.lerp(front, LEARN_DUMP * leaning(p.team, "dump"))
	if float(tune.chase) > 0.0 and (sv.length() > CHASE_PACE or p.pos.distance_to(p.goal) > 1.2):
		p.sprint = true
	var fk := front_k(p.team) if front_stack(p) else 0.0
	if fk > 0.0 and not no_deep[p.team]:
		var ahead := seen_now + Vector3(sv.x, 0, sv.z) * float(tune.anticipate) if -sv.x * d > 0.0 else seen_now
		var dv := Vector3(holder.pos.x - ahead.x, 0, holder.pos.z - ahead.z)
		var fronted := ahead + (dv.normalized() * FRONT_OFF if dv.length() > 0.5 else Vector3(-d * FRONT_OFF, 0, 0))
		p.goal = p.goal.lerp(fronted, fk)
	if poach[p.team] and phase == Phase.HOLD and holder != null and a != pending_to:
		var off := Vector3(holder.pos.x - a.pos.x, 0, holder.pos.z - a.pos.z)
		if off.length() > POACH_FROM:
			p.goal = p.goal.lerp(a.pos + off.normalized() * POACH_OFF, POACH_SAG)
			if p.pos.distance_to(a.pos) > POACH_OFF * 0.6:
				_shout_once(a, "Poach!", true)


const ANTICIPATE := 0.15
const IN_RANGE := 25.0
const TIGHT := 0.6
const TIGHT_NEAR := 0.4
const SHADE := 0.8
const CHASE_PACE := 2.5
const UNDER_GAP := 0.4

func _seen_vel(p: PlayerState, a: PlayerState) -> Vector3:
	var lag := float(tune.react) * float(tune.def_see) * (0.8 if p.kind == "shifty" else 1.0) + a.sold
	lag += p.mark_unseen if a == p.mark else 0.0
	var n := int(lag / DT)
	return (a.seen_at(n) - a.seen_at(n + 6)) / (6.0 * DT)

const FRONT_OFF := 1.2

func _fronted(oth: Array) -> bool:
	if oth.size() < 2 or holder == null:
		return false
	var f: PlayerState = oth[1]
	for q: PlayerState in teams[1 - offence]:
		if q.mark == f and q.role != "mark":
			return q.pos.distance_to(holder.pos) < f.pos.distance_to(holder.pos)
	return false


func front_stack(p: PlayerState) -> bool:
	if play[offence] != "vertical" or phase != Phase.HOLD or holder == null or p.mark == null or set_play != "":
		return false
	var others := _others()
	return others.size() > 2 and others[1] == p.mark

func _seen(p: PlayerState, a: PlayerState) -> Vector3:
	var lag := float(tune.react) * float(tune.def_see) * (0.8 if p.kind == "shifty" else 1.0) + a.sold
	var blind := p.mark_unseen if a == p.mark else 0.0
	var n := int((lag + blind) / DT)
	var then := a.seen_at(n)
	var before := a.seen_at(n + 6)
	return then + (then - before) / (6.0 * DT) * (lag + minf(blind, BLIND_CARRY))

func _zone(p: PlayerState) -> void:
	var d: int = dir[offence]
	var base := holder.pos if holder != null else Vector3(disc.pos.x, 0, disc.pos.z)
	if phase == Phase.FLIGHT and release != null:
		var land := Vector3(release.arrival.x, 0, release.arrival.z)
		var left: float = release.path[-1][0] - disc.time if release.path.size() > 0 else 0.0
		var reach_t := maxf(p.pos.distance_to(land) - tune.def_reach, 0.0) / p.speed
		var conv := HUCK_CONVERGE if last_band.ends_with("long") else 0.3
		if (p.pos.distance_to(land) < 7.0 or reach_t < left + conv) and _reacting(p):
			p.goal = _catch_spot(p, release)
			p.sprint = true
			return
		if not _reacting(p) or disc.time - p.knew_at < tune.react:
			return
		base = land
	p.goal = zone_spot(p, base, d)
	if p.zone_role == "deep" and phase == Phase.HOLD and not is_human(p.team) and p.pos.distance_to(p.goal) < 6.0:
		_shout_once(p, "I've got deep!")

const PICKUP_DEEP := 16.0
const PICKUP_DEEP_MAX := 20.0
const ZONE_DEEP_AREA := 15.0
const ZONE_DEEP_SHADE := 0.85


const CUP_SHADE := 0.3
const MIDDLE_SHADE := 0.45

func _crasher_near(spot: Vector3, base: Vector3, d: int, r: float = 5.0) -> PlayerState:
	var best: PlayerState = null
	for a: PlayerState in teams[offence]:
		if a == holder or a.benched:
			continue
		var ahead := (a.pos.x - base.x) * d
		if ahead < 0.0 or ahead > 12.0 or a.pos.distance_to(spot) > r:
			continue
		if best == null or a.pos.distance_to(spot) < best.pos.distance_to(spot):
			best = a
	return best

func zone_spot(p: PlayerState, base: Vector3, d: int) -> Vector3:
	var clamp_k := 0.75 if holder != null and hold_time > CLAMP_AFTER else 1.0
	var shade := clampf(base.z, -Field.pitch_w, Field.pitch_w)
	var spot := base
	match p.zone_role:
		"cup":
			var cups: Array = []
			for q: PlayerState in teams[p.team]:
				if q.zone_role == "cup" and q.role != "mark" and not q.benched:
					cups.append(q)
			var open := -signf(mark_side().z)
			var across := base + Vector3(d * CUP_ACROSS[0], 0, open * CUP_ACROSS[1] * (1.0 + LEARN_CUP * leaning(p.team, "swing"))) * clamp_k
			var front := base + Vector3(d * CUP_FRONT[0], 0, open * CUP_FRONT[1]) * clamp_k
			across = base + (across - base).normalized() * maxf((across - base).length(), DOUBLE_TEAM + CUP_MARGIN)
			front = base + (front - base).normalized() * maxf((front - base).length(), DOUBLE_TEAM + CUP_MARGIN)
			spot = across
			if cups.size() == 2:
				var o: PlayerState = cups[1] if cups[0] == p else cups[0]
				var straight := p.pos.distance_to(across) + o.pos.distance_to(front)
				var crossed := p.pos.distance_to(front) + o.pos.distance_to(across)
				spot = across if straight <= crossed else front
			var crasher := _crasher_near(spot, base, d)
			if crasher != null:
				var lane := crasher.pos + (base - crasher.pos).normalized() * 1.2
				spot = spot.lerp(lane, CUP_SHADE)
				if spot.distance_to(base) < DOUBLE_TEAM + CUP_MARGIN:
					spot = base + (spot - base).normalized() * (DOUBLE_TEAM + CUP_MARGIN)
			return _zone_spot_in(spot)
		"middle":
			spot = base + Vector3(d * 9.0, 0, 0)
			spot.z = shade * 0.5
			var pop_a := _crasher_near(spot, base, d, 10.0)
			if pop_a != null:
				return _zone_spot_in(spot.lerp(pop_a.pos + (base - pop_a.pos).normalized() * 1.0, MIDDLE_SHADE))
		"wing_l", "wing_r":
			var side := -1.0 if p.zone_role == "wing_l" else 1.0
			spot = base + Vector3(d * 12.0, 0, 0)
			spot.z = side * 11.0 + shade * 0.35
		"deep":
			spot = base + Vector3(d * (PICKUP_DEEP if pickup else 26.0), 0, 0)
			spot.z = shade * 0.3
	if p.zone_role != "cup":
		var threat: PlayerState = null
		var area := ZONE_DEEP_AREA if p.zone_role == "deep" else float(tune.zone_area)
		for a: PlayerState in teams[1 - p.team]:
			if a == holder:
				continue
			var deeper := p.zone_role == "deep" and (a.pos.x - spot.x) * d > 0.0
			if not deeper and a.pos.distance_to(spot) > area:
				continue
			if threat == null or a.pos.x * d > threat.pos.x * d:
				threat = a
		if threat != null:
			var guard := threat.pos + Vector3(d * 1.5, 0, 0) + (base - threat.pos).normalized() * 1.0
			spot = spot.lerp(guard, ZONE_DEEP_SHADE if p.zone_role == "deep" else float(tune.zone_shade))
		if pickup and p.zone_role == "deep" and (spot.x - base.x) * d > PICKUP_DEEP_MAX:
			spot.x = base.x + d * PICKUP_DEEP_MAX
	if p.zone_role != "cup":
		spot = _fav_lean(p, spot, spot)
	var back := Field.pitch_l - 1.5
	spot.x = clampf(spot.x, -back, back)
	spot.z = clampf(spot.z, -Field.pitch_w + 1.0, Field.pitch_w - 1.0)
	return spot


func _offence_goal(p: PlayerState, dt: float) -> void:
	var d: int = dir[offence]
	var base := holder.pos if holder != null else Vector3(disc.pos.x, 0, disc.pos.z)
	if phase == Phase.PULL or phase == Phase.LINE_UP:
		return
	if phase == Phase.FLIGHT and release != null:
		base = Vector3(release.arrival.x, 0, release.arrival.z)
		if p != receiver and thrower != null \
				and Vector2(release.arrival.x - thrower.pos.x, release.arrival.z - thrower.pos.z).length() >= HUCK_LEN:
			p.sprint = true
	p.timer -= dt
	if defence[1 - offence] == "zone" and p.role in ["stack", "cut", "clear"] and _run_legs(p, dt):
		return
	if defence[1 - offence] == "zone" and p.role in ["stack", "cut", "clear"]:
		var spot := _zone_offence_spot(p, base, d)
		if _is_zone_handler(p):
			p.goal = spot
		elif p.role == "cut":
			p.goal = spot
		else:
			var covered := _near_any(1 - offence, p.pos, LOCK_OPEN)
			if p.timer <= 0.0 or phase == Phase.FLIGHT or (covered and p.timer < HOLE_EVERY):
				var hole := _hole_near(spot, d)
				p.timer = HOLE_EVERY * (1.0 if covered else 2.0)
				if covered and hole.distance_to(p.pos) > 2.0 and phase == Phase.HOLD:
					p.legs = [{"to": hole, "t": 1.5}]
				else:
					p.goal = hole
		return
	match p.role:
		"stack":
			p.goal = _stack_spot(p, base, d)
			var behind: bool = holder != null and p != _others()[0] and ((holder.pos.x - p.pos.x) * d > STRAGGLE
					or ((p.pos.x - holder.pos.x) * d < CUT_FROM and p.pos.distance_to(holder.pos) < CUT_NEAR))
			if behind:
				p.sprint = p.pos.distance_to(p.goal) > _stop_room(p)
			var eager := p.inner.firefighter > 0.1
			if not behind and holder != null and _cutters() < 3 and _may_cut(p) and _blind_cut(p, base, d):
				pass
			elif not behind and (p.timer <= 0.0 or eager) and holder != null and _cutters() < (3 if eager else CUTTERS) and _may_cut(p):
				var base_deep := HO_DEEP if play[offence] == "horizontal" else (0.6 if _o_drill() == "deep_time" else 0.3)
				var deep := rng.randf() < base_deep + (0.15 if p.kind == "leaper" else 0.0) + 2.0 * p.inner.firefighter
				var open := -signf(mark_side().z) if absf(mark_side().z) > 0.1 else (1.0 if rng.randf() < 0.5 else -1.0)
				var side := open if rng.randf() < 0.65 or play[offence] == "iso" else -open
				p.chain = 0
				pepper.erase(p)
				var three_k := 1.0 if _o_drill() == "three_cuts" else (0.2 if _o_drill() != "" else THREE_CUTS)
				if play[offence] == "vertical" and three_cuts_on and rng.randf() < three_k:
					_plan_three_cuts(p, base, d)
				elif deep and not _deep_earned(p):
					_plan_earned_deep(p, base, d, side)
				else:
					if deep:
						_deep_stat("straight")
					_plan_cut(p, base, d, deep, side)
				if not deep and play[offence] == "horizontal" and rng.randf() < (1.0 if _o_drill() == "pepper" else PEPPER_SHARE):
					_pepper_pair(p)
			elif pepper.has(p):
				_pepper_go(p, base, d)
		"cut":
			if _run_legs(p, dt):
				pass
			elif _covered(p) and p.chain < RECUT_MAX and holder != null and set_play == "" and phase == Phase.HOLD:
				p.chain += 1
				var back_deep := (p.pos.x - base.x) * d >= 18.0
				var to := _cut_target(p, base, d, back_deep, -signf(p.pos.z - base.z) if absf(p.pos.z - base.z) > 3.0 else 1.0)
				if (p.pos.x - base.x) * d >= THREE_LEG_DEEP or p.chain == 2:
					var open := -signf(mark_side().z) if absf(mark_side().z) > 0.1 else 1.0
					to = base + (Vector3(d * LC_UNDER.x, 0, open * LC_UNDER.y) if p.chain == 1 else Vector3(d * LC_ACROSS.x, 0, -open * LC_ACROSS.y))
					p.legs = [{"to": p.pos, "plant": true, "t": PLANT_MAX}, {"to": _in_field(to), "t": LEG_MAX}]
				else:
					p.legs = [{"to": p.pos, "plant": true, "t": PLANT_MAX}, {"to": _in_field(to), "t": LEG_MAX}]
				p.goal = p.legs[0].to
				p.timer = rng.randf_range(OPEN_AFTER[0], OPEN_AFTER[1])
			elif p.timer <= 0.0 or (_covered(p) and phase == Phase.HOLD):
				if p.kind == "stamina" and p.chain < CHAIN_MAX and holder != null and set_play == "":
					p.chain += 1
					var deep2 := (p.pos.x - base.x) * d < 18.0
					_plan_cut(p, base, d, deep2, -signf(p.pos.z - base.z) if absf(p.pos.z - base.z) > 3.0 else 1.0)
				else:
					_clear_lane(p, base, d)
		"clear":
			if not _run_legs(p, dt):
				p.goal = _stack_spot(p, base, d)
			if p.timer <= 0.0:
				p.role = "stack"
				p.timer = rng.randf_range(2.0, 4.0)
		"dump":
			p.goal = _dump_spot(base, d)
		"set_dish", "set_dump", "set_swing", "set_clear":
			if set_play == "":
				p.role = "stack"
		"set_go":
			p.sprint = true
			if p.timer <= 0.0:
				p.role = "clear"
				p.timer = 1.5
		"set_deep":
			if p.timer <= 0.0 and p.timer > -dt * 1.5:
				p.goal = Vector3(clampf(base.x + d * 35.0, -Field.pitch_l + 2.0, Field.pitch_l - 2.0), 0,
						clampf(p.pos.z, -Field.pitch_w + 4.0, Field.pitch_w - 4.0))
			if p.timer < 0.0:
				p.sprint = true
			if p.timer < -3.5:
				p.role = "clear"
				p.timer = 1.5

static var zone_few_mode := "wing"
const WING_AHEAD := 10.0
func _zone_offence_spot(p: PlayerState, base: Vector3, d: int) -> Vector3:
	var others := _others()
	var k := others.find(p)
	var spot := base
	if zone_few_mode == "wing" and k == 3 and others.size() <= 4:
		var far := -clampf(base.z / 5.0, -1.0, 1.0)
		if absf(far) < 0.2:
			far = 1.0
		if p.role == "cut":
			p.role = "stack"
		return _zone_spot_in(Vector3(base.x + d * WING_AHEAD, 0, far * (Field.pitch_w - 3.0)))
	match k:
		0:
			var mid := -signf(base.z) if absf(base.z) > ZONE_MIDDLE else 1.0
			spot = Vector3(base.x - d * CAGGER_BACK, 0, base.z + mid * CAGGER_SIDE)
		1:
			var far := -signf(base.z) if absf(base.z) > ZONE_MIDDLE else -1.0
			spot = Vector3(base.x - d * SWING_BACK, 0, clampf(base.z + far * SWING_ACROSS, -Field.pitch_w + 2.5, Field.pitch_w - 2.5))
		2, 3:
			var side := -1.0 if k == 2 else 1.0
			var cur: Array = zone_moves.get(p, [])
			if holder != null and not cur.is_empty() and cur[0] == "pop" and clock < float(cur[1]) and zone_pop_at.has(p):
				p.role = "cut"
				p.sprint = true
				return zone_pop_at[p]
			if holder != null and _popping_other(p):
				if p.role == "cut":
					p.role = "stack"
				return _zone_spot_in(base + Vector3(d * SOFT_SPOT, 0, clampf(-base.z * 0.5, -4.0, 4.0)))
			var home := base + Vector3(d * (POP_AHEAD if k == 2 else SOFT_SPOT), 0, clampf(base.z * 0.4 if k == 2 else -base.z * 0.3, -6.0, 6.0))
			var mv := _zone_move(p, ["crash", "slide", "under", "set"], POP_WEIGHTS)
			if holder != null and mv != "set":
				var open := -signf(mark_side().z) if absf(mark_side().z) > 0.1 else side
				var at: Vector3 = {"crash": base + Vector3(d * POP_IN, 0, clampf(base.z * 0.3, -3.0, 3.0) - signf(base.z) * 1.5),
						"slide": home + Vector3(0, 0, -side * 3.0),
						"under": home + Vector3(-d * 2.0, 0, open * 3.0)}[mv]
				spot = _hole_near_r(at, d, POP_SEARCH)
				p.role = "cut"
				p.sprint = true
				return _zone_spot_in(spot)
			spot = home
			if p.role == "cut":
				p.role = "stack"
		_:
			var side := -1.0 if k == 4 else 1.0
			spot = Vector3(base.x + d * 19.0, 0, clampf(base.z * 0.3, -6.0, 6.0) + side * 7.0)
			var dmv := _zone_move(p, ["set", "under", "deep"], DEEP_WEIGHTS)
			if holder != null and dmv in ["set", "deep"] and _fist_near(spot):
				dmv = "under"
				zone_moves[p] = ["under", clock + rng.randf_range(POP_CHOOSE[0], POP_CHOOSE[1])]
			if holder != null and dmv == "under":
				p.role = "cut"
				p.sprint = true
				return _zone_spot_in(_hole_near_r(base + Vector3(d * 12.0, 0, side * 5.0), d, POP_SEARCH))
			if holder != null and dmv == "deep":
				p.role = "cut"
				p.sprint = true
				return _zone_spot_in(Vector3(base.x + d * 30.0, 0, clampf(base.z * 0.3, -6.0, 6.0) + side * 9.0))
			if p.role == "cut":
				p.role = "stack"
	return _zone_spot_in(spot)

const POP_AHEAD := 8.0
const POP_MID := 2.0
const POP_HOLD := 2.5
const SOFT_SPOT := 14.0
var zone_pop_at := {}


func _pop_on_swing(r: ThrowSolver.Release, to: PlayerState) -> void:
	if to == null or r == null or holder == null or defence[1 - offence] != "zone" or not practice in ["", "cup_pop", "cup_def"]:
		return
	var zk := _others()
	if not _zone_slot(zk.find(to)) in ["cagger", "swing"]:
		return
	var d: int = dir[offence]
	var catch_at := Vector3(r.arrival.x, 0, r.arrival.z)
	var best: PlayerState = null
	for q: PlayerState in zk:
		if q == to or q.benched or _zone_slot(zk.find(q)) != "popper":
			continue
		if best == null or q.pos.distance_to(catch_at) < best.pos.distance_to(catch_at):
			best = q
	if best == null:
		return
	var mid := -signf(catch_at.z) if absf(catch_at.z) > 1.0 else 0.0
	zone_pop_at[best] = _zone_spot_in(catch_at + Vector3(d * POP_AHEAD, 0, mid * POP_MID))
	zone_moves[best] = ["pop", clock + r.flight_time + POP_HOLD]
	stats["zone_pops"] = stats.get("zone_pops", 0) + 1

func _popping_other(p: PlayerState) -> bool:
	for q in zone_moves:
		if q != p and (q as PlayerState).team == p.team and zone_moves[q][0] == "pop" and clock < float(zone_moves[q][1]):
			return true
	return false

const PICKUP_O := {"vertical": [0.7, "vertical stack (one cuts at a time from a line down the middle, then clears)"],
		"horizontal": [0.2, "horizontal stack (cutters spread in lanes, deep or under)"],
		"iso": [0.05, "isolation (the stack clears; one cutter has the open side)"],
		"side": [0.05, "side stack (cutters on one line, the middle open to cut into)"]}
const PICKUP_D := {"person": [0.75, "person (each takes one; force forehand)"],
		"trap": [0.08, "sideline trap (forced to the line, then the cup closes)"],
		"zone": [0.07, "zone (a cup of three, a middle, a deep: space, not people)"],
		"poach": [0.1, "poach the lanes (far defenders sag into the throwing lanes)"]}
const PICKUP_ZONE_WIND := 4.0
var pickup_d := ["person", "person"]
const PICKUP_O_DRILLS := {
		"three_cuts": ["vertical", "three cuts: deep, under to the open side, across to the break side, clear", "Cuts", 0.25],
		"deep_time": ["vertical", "the deep cut timed to the catch: under, then deep as she catches it", "You cut: time the deep cut", 0.15],
		"pepper": ["horizontal", "the peppermill: one comes under, the next goes deep behind her", "The peppermill", 0.15],
		"give_go": ["vertical", "give and go: the handler passes and goes straight for it back", "Triangle cuts", 0.15],
		"iso": ["iso", "isolation: the stack clears, one cutter has the open side", "Deep cut", 0.15],
		"side": ["side", "side stack: the middle open to cut into, up the line", "Up the line", 0.15]}
const PICKUP_D_DRILLS := {
		"person": ["person: force forehand, front the stack once she cuts back", "Defence 1, Mark", 0.35],
		"deep_def": ["person, one of you the last one back, off her as far as she dares", "Deep defence", 0.15],
		"lanes": ["the lanes: the far defenders sag into the throwing lanes", "In the lanes", 0.15],
		"trap": ["the sideline trap: no ground, no swing back", "The sideline trap", 0.15],
		"zone": ["the cup: three round the disc, keep it from the popper", "In the cup", 0.1],
		"cupmove": ["the cup on the move: trap it on the line, move across as one when it gets out", "Cup movement", 0.1]}
var o_drill := ["", ""]
var d_drill := ["", ""]
var drills_run := [{}, {}]

func _next_drill(t: int, table: Dictionary, side: String) -> String:
	var run: Dictionary = drills_run[t]
	var n := 0
	for k in table:
		n += int(run.get(side + k, 0))
	var best := ""
	var best_gap := -1e9
	for k in table:
		var share: float = float(table[k][-1])
		var gap := share * (n + 1) - float(run.get(side + k, 0)) + rng.randf() * 0.01
		if gap > best_gap:
			best_gap = gap
			best = k
	run[side + best] = int(run.get(side + best, 0)) + 1
	return best


func _pickup_tactics() -> void:
	for t in 2:
		if small_game:
			pickup_d[t] = "person"
			defence[t] = "person"
			force[t] = "forehand"
			force_hold[t] = ""
			continue
		if is_human(t):
			pickup_d[t] = "zone" if defence[t] == "zone" else ("poach" if poach[t] else "person")
			continue
		var dd := _next_drill(t, PICKUP_D_DRILLS, "d")
		d_drill[t] = dd
		var dk: String = {"person": "person", "deep_def": "person", "lanes": "poach", "trap": "trap", "zone": "zone",
				"cupmove": "zone"}[dd]
		pickup_d[t] = dk
		defence[t] = "zone" if dk == "zone" else "person"
		force[t] = "forehand"
		force_hold[t] = ""
		if dk == "trap" or dd == "cupmove":
			call_force(t, "trap")
		deep_by[t] = null
		if dd == "deep_def":
			deep_by[t] = teams[t][PLAYERS - 1] if not teams[t][PLAYERS - 1].benched else null
			if deep_by[t] == null:
				for q: PlayerState in teams[t]:
					if not q.benched:
						deep_by[t] = q
		var od := _next_drill(t, PICKUP_O_DRILLS, "o")
		o_drill[t] = od
		play[t] = PICKUP_O_DRILLS[od][0]

func _weighted(table: Dictionary, zone_k: float) -> String:
	var tot := 0.0
	for k in table:
		tot += float(table[k][0]) * (zone_k if k == "zone" else 1.0)
	var u := rng.randf() * tot
	for k in table:
		u -= float(table[k][0]) * (zone_k if k == "zone" else 1.0)
		if u <= 0.0:
			return k
	return table.keys()[0]

func tactic_line() -> String:
	if not pickup:
		return ""
	var o: String = play[offence]
	var od: Array = PICKUP_O.get(o, [0, o])
	var dk: String = pickup_d[1 - offence]
	var dd: Array = PICKUP_D.get(dk, [0, dk])
	var o_text: String = od[1]
	var d_text: String = dd[1]
	if defence[1 - offence] == "zone" and not is_human(offence):
		o_text = "against the zone: swing it, the popper behind the cup, the wing round it (practice: Swings, Against the cup)"
	elif o_drill[offence] != "" and not is_human(offence):
		var e: Array = PICKUP_O_DRILLS[o_drill[offence]]
		o_text = "%s (practice: %s)" % [e[1], e[2]]
	if d_drill[1 - offence] != "" and not is_human(1 - offence):
		var f: Array = PICKUP_D_DRILLS[d_drill[1 - offence]]
		d_text = "%s (practice: %s)" % [f[0], f[1]]
	return "%s attack: %s   ·   %s defend: %s" % [names[offence], o_text, names[1 - offence], d_text]

func _fist_near(spot: Vector3) -> bool:
	for q: PlayerState in teams[1 - offence]:
		if not q.benched and q.zone_role == "deep" and defence[1 - offence] == "zone" and q.pos.distance_to(spot) < FOG_NEAR:
			return true
	return false

func _zone_continuation(p: PlayerState) -> void:
	if defence[1 - offence] != "zone" or last_gain >= 3.0:
		return
	var others := _others()
	var cands: Array = []
	for q: PlayerState in others:
		var k := others.find(q)
		if q == p or q.benched or k < 2:
			continue
		var room := 1e9
		for x: PlayerState in teams[1 - offence]:
			if not x.benched:
				room = minf(room, x.pos.distance_to(q.pos))
		cands.append([room, q, k])
	cands.sort_custom(func(a: Array, b: Array) -> bool: return a[0] > b[0])
	for i in mini(CONT_CUTS, cands.size()):
		var q: PlayerState = cands[i][1]
		var mv: String = "under" if int(cands[i][2]) >= 4 else ["crash", "slide", "under"][rng.randi() % 3]
		if i == 0:
			zone_moves[q] = [mv, clock + rng.randf_range(POP_CHOOSE[0], POP_CHOOSE[1])]
		else:
			zone_moves[q] = ["set", clock + CONT_GAP * i]
			zone_next[q] = [mv, clock + CONT_GAP * i]
	stats["zone_conts"] = stats.get("zone_conts", 0) + 1


func _zone_spot_in(spot: Vector3) -> Vector3:
	var back := Field.pitch_l - 1.5
	spot.x = clampf(spot.x, -back, back)
	spot.z = clampf(spot.z, -Field.pitch_w + 1.5, Field.pitch_w - 1.5)
	return spot

const POP_CHOOSE := [0.8, 1.7]
const POP_WEIGHTS := [0.4, 0.25, 0.25, 0.1]
const DEEP_WEIGHTS := [0.5, 0.35, 0.15]
const FOG_NEAR := 9.0
const CONT_CUTS := 3
const CONT_GAP := 0.55
var zone_next := {}
const POP_IN := 4.5
var zone_moves := {}

func _zone_move(p: PlayerState, moves: Array, weights: Array) -> String:
	var cur: Array = zone_moves.get(p, [])
	var nx: Array = zone_next.get(p, [])
	if not nx.is_empty() and clock >= float(nx[1]):
		zone_next.erase(p)
		if moves.has(nx[0]):
			cur = [nx[0], clock + rng.randf_range(POP_CHOOSE[0], POP_CHOOSE[1])]
			zone_moves[p] = cur
			return cur[0]
	if cur.is_empty() or clock >= float(cur[1]) or not moves.has(cur[0]):
		var u := rng.randf()
		var mv: String = moves[-1]
		for i in moves.size():
			u -= float(weights[i])
			if u < 0.0:
				mv = moves[i]
				break
		cur = [mv, clock + rng.randf_range(POP_CHOOSE[0], POP_CHOOSE[1])]
		zone_moves[p] = cur
	return cur[0]

func _zone_slot(k: int) -> String:
	match k:
		0:
			return "cagger"
		1:
			return "swing"
		2, 3:
			return "popper"
	return "deep" if k >= 4 else ""
const POP_SEARCH := 3.0

func _is_zone_handler(p: PlayerState) -> bool:
	var k := 0
	for q: PlayerState in teams[offence]:
		if q == p:
			return k < 2
		if q != holder:
			k += 1
	return false

func _hole_near(spot: Vector3, d: int) -> Vector3:
	return _hole_near_r(spot, d, HOLE_SEARCH)


func _hole_near_r(spot: Vector3, d: int, search: float) -> Vector3:
	var best := spot
	var best_score := -1e9
	var steps := 4
	for i in range(-steps, steps + 1):
		for j in range(-steps, steps + 1):
			var c := spot + Vector3(i, 0, j) * (search / steps)
			if absf(c.z) > Field.pitch_w - 1.5 or absf(c.x) > Field.pitch_l - 1.5:
				continue
			var near := 1e9
			for q: PlayerState in teams[1 - offence]:
				near = minf(near, q.pos.distance_to(c))
			var sc := minf(near, 8.0) - 0.2 * c.distance_to(spot) + 0.05 * (c.x - spot.x) * d
			if holder != null and through_cup(holder.pos, c):
				sc -= HOLE_SEEN
			if sc > best_score:
				best_score = sc
				best = c
	return best

const CUTTERS := 2
const FAKE_DEEP := 1.5
const FAKE_UNDER := 1.5
const SHUTTLE := 10.0
const SHUTTLES := 2
const QUICK_STAND := [0.3, 0.6]
const JAB := 1.8
const LEG_MAX := 3.5
const FAKE_BITE := 0.3
const CHAIN_MAX := 2
const OPEN_AFTER := [0.8, 1.4]
const RECUT_MAX := 2
const STRAGGLE := 5.0
const CUT_FROM := 4.0
const CUT_NEAR := 8.0
const COVER_TIGHT := 1.8

func _covered(p: PlayerState) -> bool:
	for q: PlayerState in teams[1 - offence]:
		if q.mark == p and not q.benched and q.pos.distance_to(p.pos) < COVER_TIGHT:
			return true
	return false

const CUT_DEPTHS := {true: [28.0, 34.0, 40.0], false: [7.0, 11.0, 15.0]}
const CUT_WIDTHS := [6.0, 9.0, 12.0]
const CUT_OPEN_SIDE := 1.5
func _cut_target(p: PlayerState, base: Vector3, d: int, deep: bool, side: float, lane: float = NAN) -> Vector3:
	var own: PlayerState = null
	for q: PlayerState in teams[1 - offence]:
		if q.mark == p and defence[1 - offence] != "zone":
			own = q
	if own == null:
		own = _nearest(1 - offence, p.pos, null)
	var mk := _marker()
	var best := Vector3.ZERO
	var best_s := -1e9
	for ahead: float in CUT_DEPTHS[deep]:
		for sd: float in [side, -side]:
			for w: float in CUT_WIDTHS:
				var x := clampf(base.x + d * ahead, -Field.pitch_l + 2.0, Field.pitch_l - 2.0)
				var z := base.z + sd * w
				if play[offence] == "horizontal":
					z = p.pos.z + sd * (w - 6.0) * 0.5
					if not is_nan(lane):
						z = lane + sd * (w - 6.0) * 0.25
				var c := Vector3(x, 0, clampf(z, -Field.pitch_w + 2.0, Field.pitch_w - 2.0))
				var room := 12.0
				for q: PlayerState in teams[1 - offence]:
					if q != mk and not q.benched:
						room = minf(room, q.pos.distance_to(c))
				var spacing := 8.0
				for q: PlayerState in teams[offence]:
					if q != p and q != holder and not q.benched:
						spacing = minf(spacing, (q.goal if q.role == "cut" else q.pos).distance_to(c))
				var beat := 0.0
				if own != null:
					beat = clampf(own.pos.distance_to(c) - p.pos.distance_to(c), -6.0, 6.0)
				var sc := room + 0.5 * beat + 0.3 * spacing + (CUT_OPEN_SIDE if sd == side else 0.0) \
						- 0.05 * p.pos.distance_to(c) + rng.randf() * 1.0
				if sc > best_s:
					best_s = sc
					best = c
	return best

const CLEAR_OUT := 5.0
func _clear_lane(p: PlayerState, base: Vector3, d: int) -> void:
	three_cut.erase(p)
	p.role = "clear"
	p.timer = 1.5
	var line := Vector3(p.pos.x - base.x, 0, p.pos.z - base.z)
	if line.length() < 1.0:
		p.legs = []
		return
	var across := line.normalized().cross(Vector3.UP)
	var brk := signf(mark_side().z) if absf(mark_side().z) > 0.1 else signf(p.pos.z - base.z)
	if across.z * brk < 0.0:
		across = -across
	p.legs = [{"to": _in_field(p.pos + across * CLEAR_OUT), "t": 1.5}]

const THREE_CUTS := 0.6
static var three_cuts_on := true
var three_cut := {}
func _plan_three_cuts(p: PlayerState, base: Vector3, d: int) -> void:
	p.role = "cut"
	var open := -signf(mark_side().z) if absf(mark_side().z) > 0.1 else (1.0 if rng.randf() < 0.5 else -1.0)
	var deep_to := p.pos + Vector3(d * LC_LEG_DEEP, 0, open * 1.5)
	var under_to := base + Vector3(d * LC_UNDER.x, 0, open * LC_UNDER.y)
	var across_to := base + Vector3(d * LC_ACROSS.x, 0, -open * LC_ACROSS.y)
	p.legs = [{"to": _in_field(deep_to), "t": LEG_MAX},
			{"to": p.pos, "plant": true, "t": PLANT_MAX},
			{"to": _in_field(under_to), "t": LEG_MAX},
			{"to": p.pos, "plant": true, "t": PLANT_MAX},
			{"to": _in_field(across_to), "t": LEG_MAX}]
	p.goal = p.legs[0].to
	p.chain = RECUT_MAX
	p.timer = rng.randf_range(OPEN_AFTER[0], OPEN_AFTER[1])
	three_cut[p] = true
	if stack_dbg_on:
		_cut_from[p] = [_others().find(p), true, clock, "three"]

var stack_dbg_on := false
var stack_dbg: Array = []
var _cut_from := {}
func _plan_cut(p: PlayerState, base: Vector3, d: int, deep: bool, side: float, lane: float = NAN) -> void:
	if stack_dbg_on:
		_cut_from[p] = [_others().find(p), deep, clock, p.role]
	p.role = "cut"
	var to := _cut_target(p, base, d, deep, side, lane)
	var fwd := Vector3(d, 0, 0)
	var at := Vector3(p.pos.x, 0, p.pos.z)
	var legs: Array = []
	var no_fake := cont_go.has(p)
	cont_go.erase(p)
	match "(continuation)" if no_fake else p.kind:
		"(continuation)":
			pass
		"quick":
			legs.append({"to": at, "hold": rng.randf_range(QUICK_STAND[0], QUICK_STAND[1])})
		"shifty":
			var lat := Vector3(0, 0, -side if side != 0.0 else 1.0)
			legs.append({"to": at + lat * JAB, "fake": true})
			legs.append({"to": at - lat * JAB * 0.6, "fake": true})
		"shuttle":
			var way := fwd if not deep else -fwd
			for k in SHUTTLES:
				legs.append({"to": at + way * SHUTTLE, "fake": true})
				legs.append({"to": at, "fake": true})
		_:
			var sell := rng.randf_range(CUT_SELL[0], CUT_SELL[1]) if rng.randf() < CUT_DOUBLE else (FAKE_UNDER if deep else FAKE_DEEP)
			legs.append({"to": at + (-fwd if deep else fwd) * sell, "fake": true})
	if not no_fake:
		legs.append({"to": legs[-1].to if not legs.is_empty() else at, "read": true})
	legs.append({"to": to})
	for l: Dictionary in legs:
		l["to"] = _in_field(l.to)
		l["t"] = CUT_READ if l.get("read", false) else LEG_MAX
	p.legs = legs
	p.goal = legs[0].to
	p.timer = rng.randf_range(OPEN_AFTER[0], OPEN_AFTER[1])

const RESET_LATE := 5.0
const HANDLER_TOUCH := 0.4
const GIVE_GO_LEN := 15.0
func _o_drill() -> String:
	return o_drill[offence] if pickup and practice == "" and not is_human(offence) else ""


func o_style(t: int) -> String:
	if pickup and practice == "" and o_drill[t] == "give_go" and not is_human(t):
		return "handler"
	var tall := 0
	var quick := 0
	for q: PlayerState in teams[t]:
		if q.benched:
			continue
		if q.kind == "leaper":
			tall += 1
		elif q.kind in ["quick", "shifty"]:
			quick += 1
	return "cutter" if tall > quick else "handler"

var pepper := {}


func _pepper_pair(p: PlayerState) -> void:
	var others := _others()
	var k := others.find(p) - 2
	if k < 0 or k >= HO_LANES.size():
		return
	var open := -signf(mark_side().z) if absf(mark_side().z) > 0.1 else 1.0
	var best: PlayerState = null
	for j in [k - 1, k + 1]:
		if j < 0 or j >= HO_LANES.size() or j + 2 >= others.size():
			continue
		var q: PlayerState = others[j + 2]
		if q.role != "stack" or pepper.has(q) or not _may_cut(q):
			continue
		if best == null or signf(float(HO_LANES[j]) - float(HO_LANES[k])) == open:
			best = q
	if best != null:
		pepper[best] = [p, float(HO_LANES[k])]


func _pepper_go(p: PlayerState, base: Vector3, d: int) -> void:
	var mate: PlayerState = pepper[p][0]
	if mate.role != "cut" or holder == null or play[offence] != "horizontal" or set_play != "":
		pepper.erase(p)
		return
	if mate.legs.size() > 1:
		return
	var lane: float = pepper[p][1]
	pepper.erase(p)
	p.chain = 0
	_plan_cut(p, base, d, true, signf(lane - p.pos.z) if absf(lane - p.pos.z) > 0.5 else 1.0, lane)
	stats["peppermills"] = stats.get("peppermills", 0) + 1

func _run_legs(p: PlayerState, dt: float) -> bool:
	if p.legs.is_empty():
		return false
	var leg: Dictionary = p.legs[0]
	leg.t -= dt
	if leg.get("plant", false):
		p.goal = p.pos
		p.planting = true
		if Vector3(p.vel.x, 0, p.vel.z).length() <= PLANT_SPEED or leg.t <= 0.0:
			p.legs.pop_front()
		return true
	if leg.get("bite", false):
		var qb := _cut_defender(p)
		var fw := Vector3(dir[offence], 0, 0)
		p.goal = p.pos
		if qb == null or qb.vel.dot(-fw) > BITE_SPEED or (qb.pos.x - p.pos.x) * dir[offence] < -0.5:
			p.legs.pop_front()
			_deep_stat("earned")
		elif leg.t <= 0.0:
			p.legs = [{"to": leg.under, "t": LEG_MAX}]
			_deep_stat("not earned: under")
		return true
	if leg.get("read", false):
		p.goal = p.pos + Vector3(p.vel.x, 0, p.vel.z) * 0.15
		var next: Vector3 = p.legs[1].to if p.legs.size() > 1 else p.pos
		var along := Vector3(next.x - p.pos.x, 0, next.z - p.pos.z).normalized()
		var q := _cut_defender(p)
		var ready := holder != null and phase == Phase.HOLD and windup_left <= 0.0
		if ready and (next.x - p.pos.x) * dir[offence] > DEEP_TIMED and hold_time < QUICK_LOOK:
			ready = false
			leg.t += dt
		if (ready and (q == null or q.vel.dot(along) < 0.5)) or leg.t <= 0.0:
			p.legs.pop_front()
		return true
	var hold: float = leg.get("hold", 0.0)
	if hold > 0.0:
		leg["hold"] = hold - dt
		p.goal = p.pos
		if leg.hold <= 0.0:
			p.legs.pop_front()
		return true
	p.goal = leg.to
	var last := p.legs.size() == 1
	p.sprint = not last or p.pos.distance_to(leg.to) > CUT_SLOW
	if p.pos.distance_to(leg.to) < (1.0 if not last else 1.5) or leg.t <= 0.0:
		if leg.get("fake", false):
			var q := _nearest(1 - offence, p.pos, null)
			p.sold = FAKE_BITE * (0.5 if q != null and q.kind == "shifty" else 1.0)
		p.legs.pop_front()
		if p.legs.is_empty():
			p.goal = leg.to
		elif leg.get("fake", false):
			p.legs.push_front({"to": p.pos, "plant": true, "t": PLANT_MAX})
	return true

const DEEP_ROOM := 4.0
const DEEP_SIZE := 0.1
const EARN_SELL := 5.0
const BITE_WAIT := 0.8
const BITE_SPEED := 1.5


func _deep_earned(p: PlayerState) -> bool:
	if defence[1 - offence] != "person":
		return true
	var q := _cut_defender(p)
	if q == null:
		return true
	var d: int = dir[offence]
	if (q.pos.x - p.pos.x) * d < -1.0 or q.pos.distance_to(p.pos) > DEEP_ROOM:
		return true
	return (p.height + p.jump_h) - (q.height + q.jump_h) >= DEEP_SIZE


func _plan_earned_deep(p: PlayerState, base: Vector3, d: int, side: float) -> void:
	p.role = "cut"
	var under := _in_field(_cut_target(p, base, d, false, side))
	var deep := _in_field(_cut_target(p, base, d, true, side))
	var at := Vector3(p.pos.x, 0, p.pos.z)
	var way := Vector3(under.x - at.x, 0, under.z - at.z)
	var sell := _in_field(at + way.normalized() * minf(way.length(), EARN_SELL)) if way.length() > 0.5 else at
	p.legs = [{"to": sell, "fake": true, "t": LEG_MAX}, {"to": sell, "bite": true, "under": under, "t": BITE_WAIT},
			{"to": deep, "t": LEG_MAX}]
	p.goal = sell
	p.timer = rng.randf_range(OPEN_AFTER[0], OPEN_AFTER[1])


func _deep_stat(k: String) -> void:
	var ds: Dictionary = stats.get("deep_cuts", {})
	ds[k] = int(ds.get(k, 0)) + 1
	stats["deep_cuts"] = ds

func _cut_defender(p: PlayerState) -> PlayerState:
	for q: PlayerState in teams[1 - offence]:
		if q.mark == p and not q.benched:
			return q
	return _nearest(1 - offence, p.pos, null)

func call_cut(p: PlayerState) -> bool:
	if p == null or p.team != offence or p == holder or p.benched or holder == null or phase != Phase.HOLD:
		return false
	if practice == "throw" or practice == "defence_drill":
		if not tp_cut.is_empty() and tp_cut.stage == "set":
			tp_cut.stage = "jab"
			tp_cut.t = CUT_JAB
		return true
	if is_cutting(p) or p.role.begins_with("set_"):
		return false
	var d: int = dir[offence]
	var q := _nearest(1 - offence, p.pos, null)
	var deep := q == null or (q.pos.x - p.pos.x) * d < 0.0
	var open := -signf(mark_side().z) if absf(mark_side().z) > 0.1 else (1.0 if p.pos.z < holder.pos.z else -1.0)
	p.chain = 0
	_plan_cut(p, holder.pos, d, deep, open)
	p.cut_n += 1
	p.was_cutting = true
	return true


func _may_cut(p: PlayerState) -> bool:
	if set_play != "" or p.benched:
		return false
	var k := _others().find(p)
	match play[offence]:
		"iso", "side":
			return k == _others().size() - 1
		"horizontal":
			return k >= 2
	return k != 0


func _others() -> Array:
	var others: Array = []
	for q: PlayerState in teams[offence]:
		if q != holder and not (q.benched and pickup):
			others.append(q)
	return others


func _stack_spot(p: PlayerState, base: Vector3, d: int) -> Vector3:
	var others := _others()
	var k := others.find(p)
	var red := Field.pitch_goal - base.x * d < RED_ZONE
	if play[offence] == "horizontal" and others.size() >= 6 and red and k >= 2 and k - 2 < HO_LANES.size():
		var gx := maxf(Field.pitch_goal + 1.0, base.x * d + 6.0)
		return Vector3(clampf(d * gx, -Field.pitch_l + 2.0, Field.pitch_l - 2.0), 0, HO_LANES[k - 2])
	if play[offence] == "side" and others.size() >= 2 and k >= 1:
		var sd := signf(base.z) if absf(base.z) > ZONE_MIDDLE else signf(mark_side().z if absf(mark_side().z) > 0.1 else 1.0)
		if k == others.size() - 1:
			return _in_field(Vector3(base.x + d * 10.0, 0, -sd * 4.0))
		var room3 := (Field.pitch_l - 2.0) - base.x * d
		var gap3 := clampf((room3 - 4.0) / float(maxi(others.size() - 2, 1)), 1.8, 3.5)
		return _in_field(Vector3(base.x + d * (4.0 + gap3 * (k - 1)), 0, sd * (Field.pitch_w - SIDE_IN)))
	if play[offence] == "horizontal" and others.size() >= 6:
		if k <= 1:
			var s1 := -signf(base.z) if absf(base.z) > ZONE_MIDDLE else (1.0 if k == 0 else -1.0)
			var zz := base.z + (s1 * HO_HANDLER if k == 0 else -s1 * HO_HANDLER)
			if absf(zz) > Field.pitch_w - 2.0:
				zz = base.z + s1 * 2.0 * HO_HANDLER
			return Vector3(clampf(base.x - d * 1.0, -Field.pitch_l + 1, Field.pitch_l - 1), 0,
					clampf(zz, -Field.pitch_w + 2.0, Field.pitch_w - 2.0))
		var lane: float = clampf(HO_LANES[mini(k - 2, HO_LANES.size() - 1)] + base.z * HO_FOLLOW,
				-Field.pitch_w + 2.0, Field.pitch_w - 2.0)
		var hx := clampf(base.x + d * (HO_DEPTH + 4.0 * maxi(k - 1 - HO_LANES.size(), 0)), -Field.pitch_l + 2.0, Field.pitch_l - 2.0)
		return Vector3(hx, 0, lane)
	if k == 0:
		return _dump_spot(base, d)
	if play[offence] == "iso":
		var ms := signf(mark_side().z) if absf(mark_side().z) > 0.1 else 1.0
		if k == others.size() - 1:
			return Vector3(clampf(base.x + d * 14.0, -Field.pitch_l + 2.0, Field.pitch_l - 2.0), 0,
					clampf(base.z - ms * 6.0, -Field.pitch_w + 2.0, Field.pitch_w - 2.0))
		var room2 := (Field.pitch_l - 2.0) - base.x * d
		var x2 := clampf(base.x + d * (clampf(room2 * 0.25, 3.0, 8.0) + 3.0 * (k - 1)), -Field.pitch_l + 1.0, Field.pitch_l - 1.0)
		return Vector3(x2, 0, clampf(base.z + ms * ISO_CLEAR, -Field.pitch_w + 1.5, Field.pitch_w - 1.5))
	var room := (Field.pitch_l - 2.0) - base.x * d
	var start := minf(clampf(room * 0.25, STACK_OFF[0], STACK_OFF[1]),
			maxf(3.0, room - STACK_SQUEEZE * float(maxi(others.size() - 2, 0)) - 1.0))
	var gap := clampf((room - start) / float(maxi(others.size() - 1, 1)),
			STACK_SQUEEZE if start < STACK_OFF[0] else STACK_GAP[0], STACK_GAP[1])
	var x := clampf(base.x + d * (start + gap * (k - 1)), -Field.pitch_l + 1.0, Field.pitch_l - 1.0)
	var brk := signf(mark_side().z) if absf(mark_side().z) > 0.1 else 0.0
	return Vector3(x, 0, clampf(base.z + brk * STACK_BREAK, -Field.pitch_w + STACK_IN, Field.pitch_w - STACK_IN))


const STACK_OFF := [7.3, 10.0]
const STACK_GAP := [2.7, 4.6]
const STACK_SQUEEZE := 1.8
const STACK_BREAK := 2.0
const STACK_IN := 4.0

func _dump_spot(base: Vector3, d: int) -> Vector3:
	var x := base.x - d * DUMP_BACK
	if x * d < -Field.pitch_goal + 1.0:
		x = d * (-Field.pitch_goal + 1.0)
	var sd := -signf(base.z) if absf(base.z) > ZONE_MIDDLE else (signf(mark_side().z) if absf(mark_side().z) > 0.1 else 1.0)
	return Vector3(clampf(x, -Field.pitch_l + 1, Field.pitch_l - 1), 0, clampf(base.z + sd * DUMP_SIDE, -Field.pitch_w + 1.5, Field.pitch_w - 1.5))


func _cutters() -> int:
	var n := 0
	for q: PlayerState in teams[offence]:
		if q.role == "cut":
			n += 1
	return n


func _nearest(t: int, spot: Vector3, skip: PlayerState) -> PlayerState:
	var best: PlayerState = null
	var bd := 1e9
	for p: PlayerState in teams[t]:
		if p == skip or p.benched:
			continue
		var dd := p.pos.distance_to(Vector3(spot.x, 0, spot.z))
		if dd < bd:
			bd = dd
			best = p
	return best


func _near_any(t: int, spot: Vector3, r: float) -> bool:
	for p: PlayerState in teams[t]:
		if p.pos.distance_to(spot) < r:
			return true
	return false

const TP_LEVELS := [
	["Disc golf: the basket", 0, false, false, false, 0.0, 0.0, false],
	["Glass walls", 2, false, false, false, 0.0, 0.0, false],
	["The wall: air bounce or low", 1, false, false, false, 0.0, 0.0, true],
	["Moving walls", 2, true, false, false, 0.0, 0.0, false],
	["A moving receiver", 2, true, true, false, 0.0, 0.0, false],
	["A marked receiver", 1, true, true, true, 0.0, 0.0, false],
	["Steady wind", 1, true, true, true, 5.0, 0.0, false],
	["Gusting wind", 1, true, true, true, 6.0, 0.7, false],
]
const WALL_AHEAD := 1.2
const WALL_WIDE := 8.0
const WALL_TOP := 3.0
const WALL_OVER := 0.2
const WALL_LEG := 0.12
const WALL_FH_SHARE := 0.5
const WALL_SIDE := 0.02
const WALL_GAP := 0.08
const WALL_TRIES := [["low_backhand", {}], ["low_forehand", {}], ["backhand", {"bounce": 1.0}], ["forehand", {"bounce": 1.0}],
		["backhand", {}], ["forehand", {}], ["backhand", {"touch": true}], ["forehand", {"touch": true}],
		["backhand", {"io": true}], ["forehand", {"oi": true}], ["lefty_forehand", {}], ["push", {}], ["hammer", {}]]
var wall_edge := 0.0
var wall_fh := false
const TP_FROM := 15.0
const TP_WAIT := 1.6
const BASKET_LOW := 0.6
const BASKET_TOP := 1.35
const BASKET_R := 0.4
const BASKET_AIM := 1.0
const TP_RANGE := [10.0, 24.0]
const TP_RANGE_1 := [8.0, 16.0]
const TP_SPREAD := 0.9
const WALL_THICK := 0.12
const WALL_IN := 0.5
const TP_DEF_LEAD := 0.3
const TP_DEF_PACE := 0.92
const TP_BITE := 0.4
const TP_BITE_STEP := 2.0
const TP_TRIES := [["backhand", {}], ["forehand", {}], ["backhand", {"io": true}], ["forehand", {"oi": true}],
		["backhand", {"bounce": 1.0}], ["backhand", {"floaty": 1.0}], ["forehand", {"high": 1.0}], ["hammer", {}],
		["blade", {}]]

var tp_level := 1
var basket := Vector3.ZERO
var walls: Array = []
var tp_stats := {"throws": 0, "hits": 0, "streak": 0, "best": 0}
var tp_last := ""
var tp_ok := false
var tp_in := false
var wall_hit := false
var tp_repath_in := 0.0
var tp_pane: Dictionary = {}
var tp_spot := Vector3.ZERO
var tp_ways: Array = []
var _tp_saved := {}


func tp_basket() -> bool:
	return not TP_LEVELS[clampi(tp_level, 1, TP_LEVELS.size()) - 1][3]

static func under_wall(kind: String, opts: Dictionary) -> bool:
	return kind.begins_with("low_") or float(opts.get("bounce", 0.0)) > 0.0


func tp_name() -> String:
	return TP_LEVELS[clampi(tp_level, 1, TP_LEVELS.size()) - 1][0]

func _tp_save() -> void:
	if _tp_saved.is_empty():
		var speeds: Array = []
		for tt in 2:
			for p: PlayerState in teams[tt]:
				speeds.append(p.speed)
		_tp_saved = {"wind": wind_base, "gust": gust, "defence": defence.duplicate(), "speeds": speeds}

func _in_field(v: Vector3) -> Vector3:
	return Vector3(clampf(v.x, -Field.pitch_l + 1.5, Field.pitch_l - 1.5), 0, clampf(v.z, -Field.pitch_w + 1.5, Field.pitch_w - 1.5))

func _dd_start() -> void:
	_tp_save()
	var t := 1 - human_team
	offence = t
	defence[human_team] = "person"
	for tt in 2:
		for p: PlayerState in teams[tt]:
			p.benched = true
			p.mark = null
			p.steer = Vector3.ZERO
			p.vel = Vector3.ZERO
			p.pos = Vector3(-30.0 + 4.0 * p.idx, 0, (Field.HALF_W + 40.0) * (1.0 if tt == 0 else -1.0))
			p.goal = p.pos
	for p: PlayerState in [teams[t][0], teams[t][1], teams[human_team][0]]:
		p.benched = false
	teams[human_team][0].mark = teams[t][1]
	teams[t][1].mark = teams[human_team][0]
	practice_reset()
	say("Defence drill: a Maroon thrower and receiver; the right stick chooses whom you mark")


func _dd_reset(base: Vector3) -> void:
	var t := offence
	var d: int = dir[t]
	var th: PlayerState = teams[t][0]
	var r: PlayerState = teams[t][1]
	var me: PlayerState = teams[human_team][0]
	tp_spot = base
	th.pos = base
	r.pos = _in_field(base + Vector3(d * 12.0, 0, 6.0 if base.z <= 0.0 else -6.0))
	me.mark = r
	r.mark = me
	tp_cut = {}
	for p: PlayerState in [th, r, me]:
		p.vel = Vector3.ZERO
		p.steer = Vector3.ZERO
		p.timer = 0.0
		p.role = "stack" if p == r else p.role
	disc.pos = base + Vector3(0, 1, 0)
	disc.vel = Vector3.ZERO
	disc.time = 0.0
	_take(th)
	human = me
	me.pos = base + mark_side() * MARK_DIST if me.mark == th else me.mark.pos + Vector3(d * 1.5, 0, 0)
	me.goal = me.pos
	r.goal = r.pos
	th.goal = th.pos
	say("Defence drill: %s's disc, %s" % [names[t], spot_kind])

const MD_DEPTH := [8.0, 14.0]
const MD_WIDE := 8.0
const MD_EVERY := [1.2, 2.2]
const MD_WAIT := 2.0


func _md_start() -> void:
	_tp_save()
	var t := 1 - human_team
	offence = t
	defence[human_team] = "person"
	for tt in 2:
		for p: PlayerState in teams[tt]:
			p.benched = true
			p.mark = null
			p.steer = Vector3.ZERO
			p.vel = Vector3.ZERO
			p.pos = Vector3(-30.0 + 4.0 * p.idx, 0, (Field.HALF_W + 40.0) * (1.0 if tt == 0 else -1.0))
			p.goal = p.pos
	for p: PlayerState in [teams[t][0], teams[t][1], teams[t][2], teams[human_team][0], teams[human_team][1]]:
		p.benched = false
	practice_reset()
	say("Mark drill: take the break away (square to her side, the around; further in front, the inside)")


func _md_reset(base: Vector3) -> void:
	var t := offence
	var d: int = dir[t]
	base.x = d * clampf(base.x * d, -22.0, -12.0)
	tp_spot = base
	var th: PlayerState = teams[t][0]
	var me: PlayerState = teams[human_team][0]
	var mate: PlayerState = teams[human_team][1]
	th.pos = base
	th.vel = Vector3.ZERO
	disc.pos = base + Vector3(0, 1, 0)
	disc.vel = Vector3.ZERO
	disc.time = 0.0
	_take(th)
	var open := -signf(mark_side().z) if absf(mark_side().z) > 0.1 else 1.0
	for i in [1, 2]:
		var r: PlayerState = teams[t][i]
		var side := open if i == 1 else -open
		r.pos = _in_field(base + Vector3(d * MD_DEPTH[0], 0, side * MD_WIDE))
		r.vel = Vector3.ZERO
		r.steer = Vector3.ZERO
		r.role = "stack"
		r.timer = rng.randf_range(0.3, MD_EVERY[0])
		r.goal = r.pos
		r.legs = []
	me.mark = th
	th.mark = me
	mate.mark = teams[t][1]
	teams[t][1].mark = mate
	teams[t][2].mark = null
	human = me
	me.pos = base + mark_side() * MARK_DIST
	me.goal = me.pos
	me.vel = Vector3.ZERO
	me.steer = Vector3.ZERO
	mate.pos = teams[t][1].pos + Vector3(d * 1.5, 0, 0)
	mate.goal = mate.pos
	mate.vel = Vector3.ZERO
	th.goal = th.pos
	say("Mark drill: %s's disc; the break side's receiver is free" % names[t])

const CS_TIMES := [10.0, 15.0]
var cs_time := 10.0
const CS_CUT_SPEED := 3.0
const CS_CUT_FOR := 0.3
var cs_cut_t := 0.0
const DT_WINDOW := 0.5
const DT_WAIT := 2.5
const DT_FAST := 2.5
const DT_TURN := 0.5
const MR_WALK := 0.22
const MR_SEE := 0.2
const MR_NEAR := 3.0
var mr_lane_deg := 20.0
const MR_LANE_EASY := 20.0
const MR_LANE_HARD := 25.0
const MR_HARD_AT := 3
const MR_RESETS := 0.6
var mr_reset_left := 0.0
var mr_spot := Vector3.INF
var mr_angle := 180.0
var cs_vel := Vector3.ZERO
var cs_throwing := false
const DT_LOOK := 0.6
var cs_open := 1.0
var dt_turned := false
var dt_catch := -1.0
var dt_away := -1.0
var dt_was_fast := false
var mr_seen := Vector3.ZERO


func _cs_start() -> void:
	_tp_save()
	var t := human_team
	offence = t
	defence[1 - t] = "person"
	for tt in 2:
		for p: PlayerState in teams[tt]:
			p.benched = true
			p.mark = null
			p.steer = Vector3.ZERO
			p.vel = Vector3.ZERO
			p.pos = Vector3(-30.0 + 4.0 * p.idx, 0, (Field.HALF_W + 40.0) * (1.0 if tt == 0 else -1.0))
			p.goal = p.pos
	var ins: Array = [teams[t][0], teams[t][1], teams[1 - t][0]]
	if practice == "you_cut":
		ins.append(teams[1 - t][1])
	if practice == "deep_time":
		ins.append(teams[t][2])
	for p: PlayerState in ins:
		p.benched = false
	practice_reset()
	say({"you_cut": "You cut: away first, looking back; not thrown, plant and come under to the open side; then across to the break side",
			"deep_time": "You cut: come under while she cuts; as she catches, turn and go deep",
			"moving_recv": "You receive: the mark stands between you and the thrower, and steps across each time you move. Walk so she is not in the line: the thrower passes the moment she is off it"}[practice])


func _cs_reset(base: Vector3) -> void:
	cs_cut_t = 0.0
	var t := offence
	var d: int = dir[t]
	base = Vector3(d * (-22.0 if practice == "deep_time" else clampf(base.x * d, -14.0, -6.0)), 0, 0.0)
	tp_spot = base
	force[1 - t] = "forehand" if rng.randf() < 0.5 else "backhand"
	var th: PlayerState = teams[t][0]
	var me: PlayerState = teams[t][1]
	var mk: PlayerState = teams[1 - t][0]
	th.pos = base
	th.vel = Vector3.ZERO
	th.goal = base
	disc.pos = base + Vector3(0, 1, 0)
	disc.vel = Vector3.ZERO
	disc.time = 0.0
	_take(th)
	cs_open = -signf(mark_side().z) if absf(mark_side().z) > 0.1 else 1.0
	mk.mark = th
	th.mark = mk
	mk.pos = base + mark_side() * MARK_DIST
	cutter_seat = me
	me.role = "seat"
	me.legs = []
	me.vel = Vector3.ZERO
	me.steer = Vector3.ZERO
	me.chain = RECUT_MAX
	cut_only = [me]
	human = null
	match practice:
		"you_cut":
			var df: PlayerState = teams[1 - t][1]
			me.pos = base + Vector3(d * rng.randf_range(8.0, 15.0), 0, rng.randf_range(-1.5, 1.5))
			df.pos = me.pos - Vector3(d * 1.5, 0, 0)
			df.mark = me
			me.mark = df
			human = df if human_team2 >= 0 else null
		"deep_time":
			var b: PlayerState = teams[t][2]
			b.pos = base + Vector3(d * rng.randf_range(10.0, 12.0), 0, -cs_open * 3.0)
			me.pos = base + Vector3(d * rng.randf_range(13.0, 15.0), 0, cs_open * 2.0)
			b.vel = Vector3.ZERO
			b.steer = Vector3.ZERO
			b.role = "cut"
			b.chain = RECUT_MAX
			var away := _in_field(b.pos + Vector3(d * 7.0, 0, 0))
			var under := _in_field(base + Vector3(d * 7.0, 0, cs_open * 5.0))
			b.legs = [{"to": away, "t": 2.5}, {"to": away, "plant": true, "t": PLANT_MAX}, {"to": under, "t": 2.5}]
			b.goal = away
			cut_only = [b]
			dt_turned = false
			dt_catch = -1.0
			dt_away = -1.0
			dt_was_fast = false
			human = mk if human_team2 >= 0 else null
		"moving_recv":
			me.pos = base + Vector3(d * rng.randf_range(3.0, 8.0), 0, rng.randf_range(-3.0, 3.0))
			mr_seen = me.pos
			mr_lane_deg = MR_LANE_HARD if int(pr_score.hits) >= MR_HARD_AT else MR_LANE_EASY
			mr_reset_left = 1.0 / MR_RESETS
			mr_spot = base + Vector3(me.pos.x - base.x, 0, me.pos.z - base.z).normalized() * MARK_DIST
			mk.pos = mr_spot
			human = mk if human_team2 >= 0 else null
	for q: PlayerState in teams[1 - t]:
		if not q.benched:
			q.vel = Vector3.ZERO
			q.steer = Vector3.ZERO
			q.goal = q.pos
	if practice == "moving_recv":
		say("Get more than %.0f degrees off the mark's line and the pass comes" % mr_lane_deg)
	else:
		say("Force %s: the open side is the %s" % [force[1 - t], "left" if cs_open * d > 0.0 else "right"])

func _cs_hold(dt: float) -> bool:
	if pr_result != "" or (multi() and _hum.has(holder)):
		return false
	var me := cutter_seat
	if me == null:
		return false
	var d: int = dir[offence]
	if practice == "deep_time":
		var fast := me.vel.x * d > DT_FAST
		var going := me.vel.x * d > DT_TURN
		if going and not dt_was_fast:
			dt_away = clock
		dt_was_fast = going
		var b: PlayerState = teams[offence][2]
		if holder == teams[offence][0]:
			dt_turned = dt_turned or b.legs.size() <= 1
			if not dt_turned:
				hold_time += dt
				disc.pos = holder.pos + Vector3(0.3, 1.0, 0.0)
				return true
		elif holder == b:
			cut_only = [me]
			if fast and hold_time >= DT_LOOK and windup_left <= 0.0 and pending == null:
				var kind := side_throw(me.pos)
				cs_throwing = true
				user_throw_opts(lead_for(me, kind, {}), kind, {"to": me})
				cs_throwing = false
				return false
			if not fast:
				if clock - dt_catch > DT_WAIT:
					_pr_count(false)
					_cs_over("NOBODY DEEP: turn and cut away as she catches")
					return true
				hold_time += dt
				disc.pos = holder.pos + Vector3(0.3, 1.0, 0.0)
				return true
	if pending != null or windup_left > 0.0:
		return false
	if practice == "moving_recv" and holder != me and hold_time <= cs_time:
		if mr_angle_now() > mr_lane_deg and hold_time >= QUICK_LOOK and windup_left <= 0.0 and pending == null \
				and me.pos.distance_to(holder.pos) >= MR_NEAR:
			var kind := side_throw(me.pos)
			cs_throwing = true
			user_throw_opts(lead_for(me, kind, {}), kind, {"to": me})
			cs_throwing = false
			return false
		hold_time += dt
		disc.pos = holder.pos + Vector3(0.3, 1.0, 0.0)
		return true
	if practice == "you_cut" and holder != me and hold_time <= cs_time:
		var going := Vector3(me.vel.x, 0, me.vel.z).length() >= CS_CUT_SPEED
		if cs_cut_t < CS_CUT_FOR:
			cs_cut_t = cs_cut_t + dt if going else 0.0
		if cs_cut_t < CS_CUT_FOR or hold_time < QUICK_LOOK:
			hold_time += dt
			disc.pos = holder.pos + Vector3(0.3, 1.0, 0.0)
			return true
	if hold_time > cs_time + (DT_WAIT if practice == "deep_time" else 0.0):
		_pr_count(false)
		_cs_over({"you_cut": "NOT OPEN: no throw in %.0f s" % cs_time, "deep_time": "NO THROW",
				"moving_recv": "COVERED: the mark kept the lane for %.0f s" % cs_time}[practice])
		return true
	return false


func _cs_over(text: String) -> void:
	pr_result = text
	_end_possession()
	set_phase(Phase.GOAL)

func _cs_caught(p: PlayerState) -> bool:
	var d: int = dir[offence]
	if practice == "deep_time" and p == teams[offence][2]:
		dt_catch = clock
		_take(p)
		return true
	if p != cutter_seat:
		return false
	var text := "CAUGHT"
	var hit := true
	match practice:
		"you_cut":
			var v := cs_vel
			var cut := "standing"
			if v.length() > 1.5:
				if v.x * d > 0.5 * v.length():
					cut = "away"
				elif v.z * cs_open >= 0.0:
					cut = "under, to the open side"
				else:
					cut = "across, to the break side"
			text = "CAUGHT on your %s cut" % cut
		"deep_time":
			var lag := dt_away - dt_catch if dt_away >= 0.0 and dt_catch >= 0.0 else INF
			hit = absf(lag) <= DT_WINDOW
			if lag == INF:
				text = "CAUGHT, but no cut away to time"
			elif hit:
				text = "CAUGHT deep: your cut %.1f s %s her catch: on time" % [absf(lag), "after" if lag >= 0.0 else "before"]
			elif lag < 0.0:
				text = "CAUGHT, but your cut went %.1f s before her catch: early (the space runs out)" % -lag
			else:
				text = "CAUGHT, but your cut went %.1f s after her catch: late (she waits, the defence comes)" % lag
		"moving_recv":
			hit = mr_angle > mr_lane_deg
			text = ("CAUGHT: you were where the mark was not (%.0f degrees off her)" % mr_angle) if hit else \
					("CAUGHT, but through the mark (%.0f degrees off her): walk to where she is not" % mr_angle)
	_pr_count(hit)
	holder = p
	disc.pos = p.pos + Vector3(0, 1, 0)
	disc.vel = Vector3.ZERO
	_cs_over(text)
	return true

func _mr_mark(p: PlayerState, dt: float) -> void:
	var me := cutter_seat
	if me == null:
		return
	mr_seen = mr_seen.lerp(me.pos, clampf(dt / MR_SEE, 0.0, 1.0))
	mr_reset_left -= dt
	if mr_reset_left <= 0.0:
		mr_reset_left = 1.0 / MR_RESETS
		var to := Vector3(mr_seen.x - holder.pos.x, 0, mr_seen.z - holder.pos.z)
		if to.length() > 0.1:
			mr_spot = holder.pos + to.normalized() * MARK_DIST
	if mr_spot != Vector3.INF:
		p.goal = mr_spot
		p.sprint = p.pos.distance_to(p.goal) > 1.0

func mr_angle_now() -> float:
	var mk := _marker()
	if cutter_seat == null or mk == null or holder == null:
		return 180.0
	var to_r := Vector3(cutter_seat.pos.x - holder.pos.x, 0, cutter_seat.pos.z - holder.pos.z)
	var to_m := Vector3(mk.pos.x - holder.pos.x, 0, mk.pos.z - holder.pos.z)
	return rad_to_deg(to_r.angle_to(to_m)) if to_r.length() > 0.1 and to_m.length() > 0.1 else 180.0

const BK_GAP := 8.0
const BK_BEHIND := 4.0
const BK_SOURCE := 2.0
const BK_SOURCE_AT := 3
const BK_AHEAD := 15.0
const BK_SIDE := 9.0
const BK_SIDE_AHEAD := 6.0
const BK_CLEAR := 2.0
const BK_GOAL := 3
var bk_chain := 0
var bk_best := 0
var bk_lane := {}
var bk_left := {}
var bk_ring := {}
const BK_RING_SHOW := 1.5
const BK_RECUT := 1.6


func _bk_start() -> void:
	_tp_save()
	var t := human_team
	offence = t
	defence[1 - t] = "person"
	for tt in 2:
		for p: PlayerState in teams[tt]:
			p.benched = true
			p.mark = null
			p.steer = Vector3.ZERO
			p.vel = Vector3.ZERO
			p.pos = Vector3(-30.0 + 4.0 * p.idx, 0, (Field.HALF_W + 40.0) * (1.0 if tt == 0 else -1.0))
			p.goal = p.pos
	for i in 3:
		teams[t][i].benched = false
		teams[1 - t][i].benched = false
	bk_best = 0
	practice_reset()
	say("Breakaway: you have the disc; your team-mates run ahead. Throw before the chasers catch up: a catch with no chaser within %.0f m and you throw on; a chaser that close at the catch ends it" % BK_CLEAR)


func _bk_reset(base: Vector3) -> void:
	bk_ring = {}
	var t := offence
	var d: int = dir[t]
	base = Vector3(d * -4.0, 0, 0.0)
	tp_spot = base
	bk_chain = 0
	for i in 3:
		var a: PlayerState = teams[t][i]
		var c: PlayerState = teams[1 - t][i]
		a.pos = base + Vector3(0, 0, (i - 1) * BK_GAP)
		a.vel = Vector3(d * 2.0, 0, 0)
		a.steer = Vector3.ZERO
		a.role = "lane"
		a.legs = []
		c.pos = a.pos - Vector3(d * (BK_SOURCE if bk_best >= BK_SOURCE_AT else BK_BEHIND), 0, 0)
		c.vel = Vector3(d * 2.0, 0, 0)
		c.steer = Vector3.ZERO
		c.mark = a
		a.mark = c
		c.goal = c.pos
	var th: PlayerState = teams[t][1]
	disc.pos = th.pos + Vector3(0, 1, 0)
	disc.vel = Vector3.ZERO
	disc.time = 0.0
	_take(th)
	human = teams[1 - t][0] if human_team2 >= 0 else null
	bk_lanes()

const BK_APART := 7.0
const BK_H_APART := 12.0
const BK_V_FRONT := 8.0
const BK_V_BACK := 16.0
const BK_H_AHEAD := 12.0
const BK_SWITCH := 6.0
var bk_stack := "vertical"
var bk_since := 0.0
var bk_turn_at := 0.0
var bk_cutter: PlayerState
var bk_cuts := 0


func _bk_pair() -> Array:
	var two: Array = teams[offence].filter(func(q: PlayerState) -> bool: return not q.benched and q != holder)
	two.sort_custom(func(a: PlayerState, b: PlayerState) -> bool: return a.idx < b.idx)
	return two


func bk_stack_tick() -> void:
	if clock - bk_since >= BK_SWITCH:
		bk_stack = "horizontal" if bk_stack == "vertical" else "vertical"
		bk_since = clock
		bk_cuts = 0
		say("%s!" % bk_stack.capitalize())
	if bk_cutter == null or bk_cutter == holder or bk_cutter.benched or clock - bk_turn_at >= BK_RECUT:
		var two := _bk_pair()
		if two.is_empty():
			return
		var k := two.find(bk_cutter)
		bk_cutter = two[(k + 1) % two.size()] if k >= 0 else two[0]
		bk_turn_at = clock
		bk_cuts += 1

func bk_stack_spot(p: PlayerState) -> Vector3:
	var d: int = dir[offence]
	var hp := holder.pos
	var open := -signf(hp.z) if absf(hp.z) > 3.0 else (1.0 if hp.z <= 0.0 else -1.0)
	var two := _bk_pair()
	var me := two.find(p)
	var other: PlayerState = two[1 - me] if two.size() == 2 and me >= 0 else null
	var cutting := p == bk_cutter
	var at: Vector3
	if bk_stack == "vertical":
		var lane_z := hp.z + open * 3.0
		if cutting:
			at = hp + Vector3(d * 10.0, 0, open * 9.0) if bk_cuts % 2 == 0 else Vector3(hp.x + d * 22.0, 0, lane_z + open * 4.0)
		else:
			at = Vector3(hp.x + d * BK_V_BACK, 0, lane_z)
	else:
		var mid := hp.z + open * 4.0
		var my_z := mid + (-0.5 if me == 0 else 0.5) * BK_H_APART
		if cutting:
			at = Vector3(hp.x + d * (6.0 if bk_cuts % 2 == 0 else 20.0), 0, my_z)
		else:
			at = Vector3(hp.x + d * BK_H_AHEAD, 0, my_z)
	at = _in_field(at)
	if other != null:
		var o_at: Vector3 = other.goal
		var gap := Vector3(at.x - o_at.x, 0, at.z - o_at.z)
		if gap.length() < BK_APART:
			var push := gap.normalized() if gap.length() > 0.1 else Vector3(0, 0, open)
			at = _in_field(o_at + push * BK_APART)
	return at

func bk_lanes() -> void:
	bk_since = clock
	bk_turn_at = clock
	bk_cutter = null
	bk_cuts = 0
	if holder == null:
		return
	var d: int = dir[offence]
	var hp := holder.pos
	var others: Array = teams[offence].filter(func(q: PlayerState) -> bool: return not q.benched and q != holder)
	others.sort_custom(func(a: PlayerState, b: PlayerState) -> bool: return a.pos.distance_to(hp) < b.pos.distance_to(hp))
	var room := -signf(hp.z) if absf(hp.z) > 2.0 else 1.0
	for k in others.size():
		var q: PlayerState = others[k]
		q.role = "lane"
		q.legs = []
		var at := hp + (Vector3(d * BK_AHEAD, 0, clampf(q.pos.z - hp.z, -3.0, 3.0)) if k == 0
				else Vector3(d * BK_SIDE_AHEAD, 0, room * BK_SIDE))
		bk_lane[q] = _in_field(at)
		bk_left[q] = BK_RECUT

const SMALL_DRILLS := ["walk_def", "swings", "cup_pop", "cup_def", "wall", "wall_throw", "deep_def", "deep_cut", "trap", "trap_o",
		"lanes", "lanes_o", "pepper", "triangle", "gates", "gates_o", "box3", "box3_o", "cupmove", "cupmove_o", "wzone"]
const O_DRILLS := ["swings", "cup_pop", "wall_throw", "deep_cut", "trap_o", "lanes_o", "pepper", "triangle", "gates_o",
		"box3_o", "cupmove_o", "wzone"]
var sd_t0 := 0.0
const DEEP_DRILLS := ["deep_def", "deep_cut"]

func _human_attacks() -> bool:
	return practice in ["offence", "leg_cut", "breakaway"] + CUT_DRILLS + O_DRILLS

func _sd_cast(ins: Array) -> void:
	for tt in 2:
		for p: PlayerState in teams[tt]:
			p.benched = true
			p.mark = null
			p.steer = Vector3.ZERO
			p.vel = Vector3.ZERO
			p.legs = []
			p.pos = Vector3(-30.0 + 4.0 * p.idx, 0, (Field.HALF_W + 40.0) * (1.0 if tt == 0 else -1.0))
			p.goal = p.pos
	for p: PlayerState in ins:
		p.benched = false

func _sd_throw(to: PlayerState, kind: String = "") -> void:
	if holder == null or pending != null or windup_left > 0.0:
		return
	var k := kind if kind != "" else side_throw(to.pos)
	var opts := {}
	if to.pos.distance_to(holder.pos) > HUCK_LEN * 0.6:
		opts = {"huck": true}
	var r := _user_release(holder.pos, lead_for(to, k, opts), k, opts, true)
	if r == null:
		return
	_meet(r, to, windup_of(k))
	_start_throw(r, to)


func _sd_start() -> void:
	_tp_save()
	var t := human_team if _human_attacks() else 1 - human_team
	offence = t
	defence[1 - t] = "person"
	match practice:
		"walk_def":
			_sd_cast([teams[t][0], teams[t][1], teams[1 - t][0]])
		"deep_def", "deep_cut":
			_sd_cast([teams[t][0], teams[t][1], teams[1 - t][0]])
			dp_best = 0.0
		"wall", "wall_throw":
			_sd_cast([teams[t][0], teams[t][1], teams[1 - t][0], teams[1 - t][1], teams[1 - t][2]])
			wl_spread = WL_SPREAD
			wl_best = 0.0
		"cup_pop", "cup_def":
			defence[1 - t] = "zone"
			zone_no_shut = true
			_sd_cast(teams[t].slice(0, 4) + teams[1 - t].slice(0, 3))
		"trap", "trap_o", "lanes", "lanes_o":
			_sd_cast(teams[t].slice(0, 3) + teams[1 - t].slice(0, 3))
		"pepper":
			_sd_cast(teams[t].slice(0, 3) + teams[1 - t].slice(0, 3))
		"triangle":
			_sd_cast(teams[t].slice(0, 4) + teams[1 - t].slice(0, 4))
		"gates", "gates_o", "box3", "box3_o":
			_sd_cast(teams[t].slice(0, 3) + teams[1 - t].slice(0, 3))
			_gb_pitch()
			gb_rep = 0
		"cupmove", "cupmove_o":
			defence[1 - t] = "zone"
			_sd_cast(teams[t] + teams[1 - t])
		"wzone":
			defence = ["zone", "zone"] as Array[String]
			_sd_cast(teams[t] + teams[1 - t])
			wz_rep = 0
		"swings":
			_sd_cast(teams[t].slice(0, 4))
			tp_stats = {"throws": 0, "hits": 0, "streak": 0, "best": 0}
			tp_turn = 0
			tp_scores = []
			if practice_two:
				tp_scores = [{"stats": tp_stats, "score": pr_score},
						{"stats": {"throws": 0, "hits": 0, "streak": 0, "best": 0}, "score": {"hits": 0, "misses": 0}}]
	practice_reset()
	say({"swings": "Swings: four handlers across the field. Swing it along with forehands, then back with backhands",
			"cup_pop": "Against the cup: three handlers, a cup of three, a popper downfield. Swing it, and get it to the popper",
			"cup_def": "In the cup: three of you round the disc. Keep it from the popper downfield",
			"wall": "The wall: you are its middle. The receiver goes to any gap; a block spreads the wall, a catch closes it",
			"wall_throw": "Through the wall: find the gap to your receiver. A block spreads the wall, a catch closes it",
			"trap": "The sideline trap: three of you against three handlers. When the disc reaches a sideline, trap it there: no ground, no swing back",
			"trap_o": "Out of the trap: three handlers against three. Gain ground, or work it off the trapped sideline and across the full width",
			"lanes": "In the lanes: the mark and two in the lanes in front. Keep the disc from getting ahead of you",
			"lanes_o": "Up the line: three handlers against the mark and two in the lanes. Gain ground with your cuts up the line",
			"pepper": "The peppermill: two cutters. Let the first cuts go; throw the one coming back under, or the one going away",
			"triangle": "Triangle cuts: three cutters running the pattern. Every cut is a throw on: hit the open one",
			"gates": "Gates: two of you against three, a third in at halfway. Hold them off till she comes, or get the turn",
			"gates_o": "Through the gates: three of you against two, a third in once the disc is past halfway. Get it over the finish",
			"box3": "Three boxes: each of you held to your box. Work as one to slow them; a turn if you can",
			"box3_o": "Past the boxes: three of you, a defender held in each box. Get it over the finish",
			"cupmove": "Cup movement: a zone, the disc trapped on the line. When it gets out, move across as a cup to keep it from the middle, and trap it again",
			"cupmove_o": "Out of the trap: against a zone, trapped on the line. Get it off the line and keep it moving: don't get trapped again",
			"wzone": "The whole zone game: seven a side, both in the zone. After a turnover, wait till their zone is set",
			"walk_def": "Walking, defence: you guard the receiver, seen from your own eyes. She walks to get behind you; keep her and the thrower both in sight. Turn away from the thrower and it goes into the space",
			"deep_def": "Deep defence: you are the last one back. Push in towards the thrower, as far off her as you dare; when it goes up, get back and make the play",
			"deep_cut": "Deep cut: her defender plays in front of you. Go deep when you are ready: the throw comes as you go"}[practice])


func _sd_reset(base: Vector3) -> void:
	sd_t0 = clock
	match practice:
		"walk_def":
			_wd_reset(base)
		"deep_def", "deep_cut":
			_dp_reset()
		"wall", "wall_throw":
			_wl_reset()
		"cup_pop", "cup_def":
			_cp_reset()
		"swings":
			_bs_reset()
		"trap", "trap_o", "lanes", "lanes_o":
			_hd_reset()
		"pepper", "triangle":
			_pt_reset()
		"gates", "gates_o", "box3", "box3_o":
			_gb_reset()
		"cupmove", "cupmove_o":
			_cm_reset()
		"wzone":
			_wz_reset()

func _sd_hold(dt: float) -> bool:
	if pr_result != "" or (multi() and _hum.has(holder)):
		return false
	if practice == "walk_def":
		return _wd_hold(dt)
	if practice in DEEP_DRILLS:
		return _dp_hold(dt)
	if practice in ["wall", "wall_throw"]:
		return _wl_hold(dt)
	if practice in ["cup_pop", "cup_def"]:
		return _cp_hold(dt)
	if practice in HD_DRILLS:
		return _hd_hold(dt)
	if practice in PT_DRILLS:
		return _pt_hold(dt)
	if practice in GB_DRILLS:
		return _gb_hold(dt)
	if practice in CM_DRILLS:
		return _cm_hold(dt)
	if practice == "wzone":
		return _wz_hold(dt)
	return false

func _sd_goal(p: PlayerState, dt: float) -> bool:
	if practice == "walk_def":
		return _wd_goal(p)
	if practice in DEEP_DRILLS:
		return _dp_goal(p, dt)
	if practice in ["wall", "wall_throw"]:
		return _wl_goal(p, dt)
	if practice == "swings":
		return _bs_goal(p, dt)
	if practice in HD_DRILLS:
		return _hd_goal(p, dt)
	if practice in PT_DRILLS:
		return _pt_goal(p, dt)
	if practice in GB_DRILLS:
		return _gb_goal(p, dt)
	return false

func _sd_caught(p: PlayerState) -> bool:
	if practice == "walk_def":
		_pr_count(false)
		pr_result = {"behind": "CAUGHT: she walked behind you, out of your sight. Stand so you see her and the thrower both",
				"turned": "CAUGHT: you turned to her, and it went into the space. Keep the thrower in sight too"}.get(wd_why, "CAUGHT")
		holder = p
		disc.pos = p.pos + Vector3(0, 1, 0)
		disc.vel = Vector3.ZERO
		_end_possession()
		set_phase(Phase.GOAL)
		return true
	if practice in DEEP_DRILLS:
		var hit := practice == "deep_cut"
		_pr_count(hit)
		pr_result = ("CAUGHT deep: her defender was %.0f m off you as it went up" if hit
				else "CAUGHT: you were %.0f m off her as it went up") % dp_gap
		if not hit and dp_best > 0.0:
			pr_result += " (your best D: from %.0f m)" % dp_best
		holder = p
		disc.pos = p.pos + Vector3(0, 1, 0)
		disc.vel = Vector3.ZERO
		_end_possession()
		set_phase(Phase.GOAL)
		return true
	if practice in ["wall", "wall_throw"]:
		var s0 := wl_spread
		wl_spread = maxf(WL_MIN, wl_spread - WL_STEP)
		_pr_count(practice == "wall_throw")
		pr_result = "CAUGHT through the wall at %.1f m apart: it closes to %.1f m" % [s0, wl_spread]
		holder = p
		disc.pos = p.pos + Vector3(0, 1, 0)
		disc.vel = Vector3.ZERO
		_end_possession()
		set_phase(Phase.GOAL)
		return true
	if practice in ["cup_pop", "cup_def"] and p == teams[offence][3]:
		_pr_count(practice == "cup_pop")
		pr_result = "POPPED: the popper has it" if practice == "cup_pop" else "THROUGH: the popper has it"
		holder = p
		disc.pos = p.pos + Vector3(0, 1, 0)
		disc.vel = Vector3.ZERO
		_end_possession()
		set_phase(Phase.GOAL)
		return true
	if practice == "swings":
		_bs_caught(p)
		return true
	if practice in HD_DRILLS:
		_hd_caught(p)
		return true
	if practice in PT_DRILLS:
		_pt_caught(p)
		return true
	if practice in GB_DRILLS:
		_gb_caught(p)
		return true
	if practice in CM_DRILLS + ["wzone"]:
		if _sd_scored(p):
			return true
		if practice in CM_DRILLS:
			_cm_caught(p)
		return false
	return false

func _sd_turnover() -> String:
	if practice == "deep_def":
		dp_best = maxf(dp_best, dp_gap)
		return " (you were %.0f m off her as it went up; your best: %.0f m)" % [dp_gap, dp_best]
	if practice == "deep_cut":
		return " (her defender was %.0f m off you as it went up)" % dp_gap
	if practice in CM_DRILLS:
		return _cm_tally()
	if practice in ["wall", "wall_throw"]:
		var s0 := wl_spread
		wl_best = maxf(wl_best, s0)
		wl_spread = minf(WL_MAX, wl_spread + WL_STEP)
		return " (the wall %.1f m apart: it spreads to %.1f m)" % [s0, wl_spread]
	if practice == "swings" and tp_turns():
		_tp_next_turn()
	return ""

const WD_AT := [6.0, 10.0]
const WD_ROOM := [4.0, 14.0]
const WD_BEHIND := 3.0
const WD_ROUND := 2.5
const WD_OFF := 3.0
const WD_UNSEEN := 0.5
const WD_TURNED := 0.4
const WD_SPACE := 6.0
const WD_TIME := 10.0
const WD_SET := 1.0
var wd_unseen := 0.0
var wd_turned := 0.0
var wd_why := ""


func _wd_reset(base: Vector3) -> void:
	var t := offence
	var d: int = dir[t]
	base = Vector3(d * -10.0, 0, clampf(base.z, -6.0, 6.0) * 0.5 + rng.randf_range(-3.0, 3.0))
	tp_spot = base
	var th: PlayerState = teams[t][0]
	var r: PlayerState = teams[t][1]
	var me: PlayerState = teams[1 - t][0]
	th.pos = base
	th.goal = base
	disc.pos = base + Vector3(0, 1, 0)
	disc.vel = Vector3.ZERO
	disc.time = 0.0
	_take(th)
	r.pos = _in_field(base + Vector3(d * rng.randf_range(WD_AT[0], WD_AT[1]), 0, rng.randf_range(-4.0, 4.0)))
	r.role = "stack"
	r.legs = []
	r.chain = RECUT_MAX
	me.mark = r
	r.mark = me
	me.role = "guard"
	var line := Vector3(r.pos.x - th.pos.x, 0, r.pos.z - th.pos.z).normalized()
	me.pos = _in_field(r.pos + line * WD_OFF)
	me.gaze = Vector3(th.pos.x - me.pos.x, 0, th.pos.z - me.pos.z).normalized()
	me.glance_left = 0.0
	me.mark_unseen = 0.0
	for p: PlayerState in [th, r, me]:
		p.vel = Vector3.ZERO
		p.steer = Vector3.ZERO
		p.goal = p.pos
	cutter_seat = null
	cut_only = [r]
	human = me
	wd_unseen = 0.0
	wd_turned = 0.0
	wd_why = ""
	say("Watch them both: the thrower and your receiver")


func _wd_hold(dt: float) -> bool:
	if pending != null or windup_left > 0.0:
		return false
	var r: PlayerState = teams[offence][1]
	var me: PlayerState = teams[1 - offence][0]
	hold_time += dt
	disc.pos = holder.pos + Vector3(0.3, 1.0, 0.0)
	if hold_time < WD_SET:
		r.steer = Vector3.ZERO
		r.goal = r.pos
		return true
	var behind := me.pos - me.gaze * WD_BEHIND
	var to_b := Vector3(behind.x - r.pos.x, 0, behind.z - r.pos.z)
	var to_me := Vector3(me.pos.x - r.pos.x, 0, me.pos.z - r.pos.z)
	if to_b.length() > 0.5 and to_me.dot(to_b.normalized()) > 0.0 \
			and (to_me - to_b.normalized() * to_me.dot(to_b.normalized())).length() < WD_ROUND:
		var side := me.gaze.cross(Vector3.UP)
		side *= 1.0 if side.dot(r.pos - me.pos) >= 0.0 else -1.0
		behind = me.pos + side * WD_ROUND - me.gaze * 1.0
	var off := Vector3(behind.x - holder.pos.x, 0, behind.z - holder.pos.z)
	if off.length() < 0.1:
		off = Vector3(dir[offence], 0, 0)
	off = off.normalized() * clampf(off.length(), WD_ROOM[0], WD_ROOM[1])
	var to := _in_field(holder.pos + off) - r.pos
	to.y = 0.0
	r.steer = to.normalized() * MR_WALK * clampf(to.length(), 0.5, 1.0) if to.length() > 0.3 else Vector3.ZERO
	if r.steer.length_squared() < 0.01:
		r.steer = Vector3.ZERO
		r.goal = r.pos
	wd_unseen = 0.0 if in_view(me, r.pos) else wd_unseen + dt
	wd_turned = 0.0 if in_view(me, holder.pos) else wd_turned + dt
	if wd_turned >= WD_TURNED:
		var away := Vector3(r.pos.x - me.pos.x, 0, r.pos.z - me.pos.z)
		away = away.normalized() if away.length() > 0.3 else Vector3(dir[offence], 0, 0)
		var spot := _in_field(r.pos + away * WD_SPACE)
		wd_why = "turned"
		r.steer = Vector3.ZERO
		var k := side_throw(spot)
		var rel := _user_release(holder.pos, spot, k, {}, true)
		if rel != null:
			_meet(rel, r, windup_of(k))
			_start_throw(rel, r)
			return false
	if wd_unseen >= WD_UNSEEN and r.pos.distance_to(holder.pos) >= MR_NEAR:
		wd_why = "behind"
		r.steer = Vector3.ZERO
		_sd_throw(r)
		return false
	if hold_time > WD_TIME:
		_pr_count(true)
		pr_result = "YOU SAW THEM BOTH for %.0f s: no throw was on" % WD_TIME
		r.steer = Vector3.ZERO
		_end_possession()
		set_phase(Phase.GOAL)
		return true
	return true

func _wd_goal(p: PlayerState) -> bool:
	if phase != Phase.HOLD or holder == null:
		return false
	if _is_h(p) or (p == teams[offence][1] and p.role != "receive"):
		p.goal = p.pos
		p.sprint = false
		return true
	return false

const DP_BASE := -28.0
const DP_AT := [18.0, 24.0]
const DP_START := 3.0
const DP_SET := 3.0
const DP_RUN := 32.0
const DP_LOOK := 0.6
const DP_GO := 3.0
const DP_WAIT := 4.0
const DP_DARE := [5.0, 12.0]
var dp_gap := 0.0
var dp_best := 0.0
var dp_run_t := -1.0
var dp_dare := 0.0


func _dp_reset() -> void:
	var t := offence
	var d: int = dir[t]
	var base := Vector3(d * DP_BASE, 0, rng.randf_range(-3.0, 3.0))
	tp_spot = base
	var th: PlayerState = teams[t][0]
	var b: PlayerState = teams[t][1]
	var df: PlayerState = teams[1 - t][0]
	th.pos = base
	th.goal = base
	disc.pos = base + Vector3(0, 1, 0)
	disc.vel = Vector3.ZERO
	disc.time = 0.0
	_take(th)
	b.pos = _in_field(base + Vector3(d * rng.randf_range(DP_AT[0], DP_AT[1]), 0, rng.randf_range(-5.0, 5.0)))
	b.role = "stack"
	b.chain = RECUT_MAX
	b.legs = []
	dp_dare = rng.randf_range(DP_DARE[0], DP_DARE[1])
	df.pos = _in_field(b.pos - Vector3(d * (DP_START if practice == "deep_def" else dp_dare), 0, signf(b.pos.z) * 1.0))
	df.mark = b
	b.mark = df
	df.role = "guard"
	for p: PlayerState in [th, b, df]:
		p.vel = Vector3.ZERO
		p.steer = Vector3.ZERO
		p.goal = p.pos
	dp_run_t = -1.0
	dp_gap = 0.0
	cutter_seat = null
	cut_only = [b]
	human = null
	if practice == "deep_def":
		human = df
		if human_team2 >= 0:
			cutter_seat = b
			b.role = "seat"
	else:
		cutter_seat = b
		b.role = "seat"
		human = df if human_team2 >= 0 else null
	say("Set up: %.0f s" % DP_SET)


func _dp_hold(dt: float) -> bool:
	if pending != null or windup_left > 0.0:
		return false
	var d: int = dir[offence]
	var b: PlayerState = teams[offence][1]
	var df: PlayerState = teams[1 - offence][0]
	hold_time += dt
	disc.pos = holder.pos + Vector3(0.3, 1.0, 0.0)
	var since := hold_time - DP_SET
	if since < 0.0:
		return true
	if dp_run_t < 0.0:
		if b == cutter_seat:
			if b.vel.x * d > DP_GO:
				dp_run_t = clock
		else:
			dp_run_t = clock
			b.role = "cut"
			b.legs = [{"to": _in_field(b.pos + Vector3(d * DP_RUN, 0, signf(b.pos.z - df.pos.z) * 3.0)), "t": 6.0}]
			b.goal = b.legs[0].to
			say("She goes deep")
	if (dp_run_t >= 0.0 and clock - dp_run_t >= DP_LOOK) or since > DP_WAIT:
		dp_gap = Vector3(df.pos.x - b.pos.x, 0, df.pos.z - b.pos.z).length()
		_sd_throw(b)
		return false
	return true

func _dp_goal(p: PlayerState, dt: float) -> bool:
	if phase != Phase.HOLD or holder == null:
		return false
	var d: int = dir[offence]
	var b: PlayerState = teams[offence][1]
	if p == b and p.role != "receive":
		if not _run_legs(p, dt):
			p.goal = p.pos
		return true
	if _is_h(p) and practice == "deep_def":
		p.goal = p.pos
		p.sprint = false
		return true
	if p == teams[1 - offence][0] and practice == "deep_cut":
		p.goal = _in_field(b.pos - Vector3(d * dp_dare, 0, signf(b.pos.z) * 1.0))
		p.sprint = p.pos.distance_to(p.goal) > 1.0
		return true
	return false

const WL_AT := 10.0
const WL_LINE := 0.5
const WL_SPREAD := 3.0
const WL_STEP := 0.5
const WL_MIN := 1.5
const WL_MAX := 8.0
const WL_MOVE := [0.8, 1.6]
const WL_CLEAR := 2.2
const WL_REACT := 0.25
const WL_TIME := 4.0
var wl_spread := WL_SPREAD
var wl_best := 0.0
var wl_left := 0.0
var wl_off := 0.0
var wl_mid_z := 0.0
var wl_reset_left := 0.0
var wl_x := 0.0


func _wl_reset() -> void:
	var t := offence
	var d: int = dir[t]
	var base := Vector3(d * -10.0, 0, rng.randf_range(-3.0, 3.0))
	tp_spot = base
	var th: PlayerState = teams[t][0]
	var b: PlayerState = teams[t][1]
	th.pos = base
	disc.pos = base + Vector3(0, 1, 0)
	disc.vel = Vector3.ZERO
	disc.time = 0.0
	_take(th)
	b.pos = base + Vector3(d * WL_AT, 0, 0)
	b.role = "stack"
	b.legs = []
	wl_mid_z = base.z
	wl_reset_left = 1.0 / MR_RESETS
	wl_x = base.x + d * WL_AT * WL_LINE
	for k in 3:
		var q: PlayerState = teams[1 - t][k]
		q.pos = Vector3(wl_x, 0, base.z + (k - 1) * wl_spread)
		q.mark = b
	for p: PlayerState in [th, b, teams[1 - t][0], teams[1 - t][1], teams[1 - t][2]]:
		p.vel = Vector3.ZERO
		p.steer = Vector3.ZERO
		p.goal = p.pos
	wl_left = 0.0
	wl_off = 0.0
	cut_only = [b]
	human = null
	if practice == "wall" or human_team2 >= 0:
		human = teams[1 - t][1]
	say("The wall: %.1f m apart" % wl_spread)

func _wl_mid() -> PlayerState:
	return teams[1 - offence][1]


func _wl_goal(p: PlayerState, dt: float) -> bool:
	if phase == Phase.FLIGHT and p.team != offence and teams[1 - offence].find(p) < 3:
		if _is_h(p) and p.steer.length_squared() >= 0.01:
			return false
		var through := (disc.pos.x - wl_x) * dir[offence] > 0.3
		p.goal = p.pos
		p.sprint = false
		if not through and release != null and disc.time >= WL_REACT:
			var cross := _wl_cross()
			if cross != Vector3.INF and absf(cross.z - p.pos.z) < 3.0:
				p.goal = Vector3(wl_x, 0, cross.z)
				p.sprint = true
		return true
	if phase != Phase.HOLD or holder == null:
		return false
	var b: PlayerState = teams[offence][1]
	var mid := _wl_mid()
	if p == b:
		if p.role == "receive":
			return false
		wl_left -= dt
		if wl_left <= 0.0:
			wl_left = rng.randf_range(WL_MOVE[0], WL_MOVE[1])
			var offs := [-1.5, -0.5, 0.5, 1.5]
			offs.erase(wl_off / maxf(wl_spread, 0.1))
			wl_off = float(offs[rng.randi() % offs.size()]) * wl_spread
		var at_wall := mid.pos.z + wl_off
		var z := holder.pos.z + (at_wall - holder.pos.z) / WL_LINE
		p.goal = _in_field(Vector3(holder.pos.x + dir[offence] * WL_AT, 0, z))
		p.sprint = p.pos.distance_to(p.goal) > 1.5
		return true
	if p.team != offence and teams[1 - offence].find(p) < 3:
		if p == mid:
			if _is_h(p):
				p.goal = p.pos
				p.sprint = false
				return true
			wl_reset_left -= dt
			if wl_reset_left <= 0.0:
				wl_reset_left = 1.0 / MR_RESETS
				wl_mid_z = holder.pos.z + (b.pos.z - holder.pos.z) * WL_LINE
			p.goal = Vector3(wl_x, 0, wl_mid_z)
		else:
			var side := -1.0 if p == teams[1 - offence][0] else 1.0
			p.goal = Vector3(wl_x, 0, mid.pos.z + side * wl_spread)
		p.goal = _in_field(p.goal)
		p.sprint = p.pos.distance_to(p.goal) > 1.0
		return true
	return false

func _wl_cross() -> Vector3:
	var d: int = dir[offence]
	for e in release.path:
		var at: Vector3 = e[1]
		if (at.x - wl_x) * d >= 0.0:
			return Vector3(at.x, 0, at.z)
	return Vector3.INF

func _wl_lane(b: PlayerState) -> float:
	var a := Vector3(holder.pos.x, 0, holder.pos.z)
	var e := Vector3(b.pos.x, 0, b.pos.z)
	var best := INF
	for k in 3:
		var q: PlayerState = teams[1 - offence][k]
		var c := Vector3(q.pos.x, 0, q.pos.z)
		var seg := e - a
		var u := clampf((c - a).dot(seg) / maxf(seg.length_squared(), 0.01), 0.0, 1.0)
		best = minf(best, c.distance_to(a + seg * u))
	return best


func _wl_hold(dt: float) -> bool:
	if is_human(offence) or pending != null or windup_left > 0.0:
		return false
	hold_time += dt
	disc.pos = holder.pos + Vector3(0.3, 1.0, 0.0)
	var b: PlayerState = teams[offence][1]
	if hold_time >= QUICK_LOOK and (_wl_lane(b) >= WL_CLEAR or hold_time > WL_TIME):
		_sd_throw(b)
		return false
	return true

const CP_BOX := [10.0, 15.0]
const CP_BOX_W := 8.0
const CP_TIME := 20.0
var cp_line := 0.0


func _cp_reset() -> void:
	var t := offence
	var d: int = dir[t]
	var side := 1.0 if rng.randf() < 0.5 else -1.0
	cp_line = d * -8.0
	var a: PlayerState = teams[t][0]
	a.pos = Vector3(cp_line, 0, side * (Field.pitch_w - 2.0))
	teams[t][1].pos = Vector3(cp_line - d * 2.0, 0, side * 2.0)
	teams[t][2].pos = Vector3(cp_line, 0, -side * 12.0)
	teams[t][3].pos = Vector3(cp_line + d * (CP_BOX[0] + CP_BOX[1]) * 0.5, 0, 0)
	tp_spot = a.pos
	for k in 4:
		var p: PlayerState = teams[t][k]
		p.role = "stack"
		p.legs = []
	for k in 3:
		var q: PlayerState = teams[1 - t][k]
		q.zone_role = "cup"
		q.role = "zone"
		q.mark = null
		q.pos = a.pos + Vector3(d * 3.0, 0, (k - 1) * 2.0)
	disc.pos = a.pos + Vector3(0, 1, 0)
	disc.vel = Vector3.ZERO
	disc.time = 0.0
	_take(a)
	for k in 3:
		var q: PlayerState = teams[1 - t][k]
		q.pos = a.pos + mark_side() * MARK_DIST if q.role == "mark" else zone_spot(q, a.pos, d)
	for p: PlayerState in teams[t].slice(0, 4) + teams[1 - t].slice(0, 3):
		p.vel = Vector3.ZERO
		p.steer = Vector3.ZERO
		p.goal = p.pos
	cut_only = []
	human = null
	last_gain = 99.0
	_pick_human()

func _cp_clamp(p: PlayerState) -> void:
	if p != teams[offence][3] or p.role == "receive":
		return
	var d: int = dir[offence]
	var lo := cp_line + d * CP_BOX[0]
	var hi := cp_line + d * CP_BOX[1]
	p.goal = Vector3(clampf(p.goal.x, minf(lo, hi), maxf(lo, hi)), 0, clampf(p.goal.z, -CP_BOX_W, CP_BOX_W))


func _cp_hold(dt: float) -> bool:
	if clock - sd_t0 > CP_TIME:
		_pr_count(practice == "cup_def")
		pr_result = "THE CUP HOLDS: no pop in %.0f s" % CP_TIME
		_end_possession()
		set_phase(Phase.GOAL)
		return true
	return false

const BS_Z := [16.0, 5.5]
const BS_AHEAD := 3.0
var bs_way := 1
var bs_at := 0
var bs_good := 0
var bs_spots: Array = []


func _bs_reset() -> void:
	var t := offence
	var d: int = dir[t]
	var right := Vector3(d, 0, 0).cross(Vector3.UP)
	var x := d * -8.0
	bs_spots = []
	for k in 4:
		var z: float = [-BS_Z[0], -BS_Z[1], BS_Z[1], BS_Z[0]][k]
		var ahead := BS_AHEAD if k == 0 or k == 3 else 0.0
		bs_spots.append(Vector3(x + d * ahead, 0, 0) + right * z)
	for k in 4:
		var p: PlayerState = teams[t][k]
		p.pos = bs_spots[k]
		p.vel = Vector3.ZERO
		p.steer = Vector3.ZERO
		p.goal = p.pos
		p.role = "stack"
		p.legs = []
	tp_spot = bs_spots[0]
	disc.pos = bs_spots[0] + Vector3(0, 1, 0)
	disc.vel = Vector3.ZERO
	disc.time = 0.0
	_take(teams[t][0])
	bs_way = 1
	bs_at = 0
	bs_good = 0
	cut_only = []
	human = null
	say("Swing it along: forehands out, backhands back")


func _bs_goal(p: PlayerState, dt: float) -> bool:
	if p.team != offence or p.role == "receive" or p == holder or bs_spots.is_empty():
		return false
	var k: int = teams[offence].find(p)
	if k < 0 or k > 3:
		return false
	p.goal = bs_spots[k]
	p.sprint = p.pos.distance_to(p.goal) > 2.0
	return true

func _bs_caught(p: PlayerState) -> void:
	var k: int = teams[offence].find(p)
	var kind: String = release.kind if release != null else ""
	var right_hand := "forehand" if bs_way > 0 else "backhand"
	var next := k == bs_at + bs_way
	var good := next and (kind == right_hand or kind == "low_" + right_hand)
	if good:
		bs_good += 1
		say("%d: a %s swing" % [bs_good, right_hand])
	elif not next:
		say("Not counted: to the next one along")
	else:
		say("Not counted: %s, a %s" % ["out it's forehands" if bs_way > 0 else "back it's backhands", right_hand])
	bs_at = k
	if bs_way > 0 and bs_at >= 3:
		bs_way = -1
		say("Now back: backhands")
	if bs_way < 0 and bs_at <= 0:
		var hit := bs_good >= 6
		_pr_count(hit)
		pr_result = ("A LAP: all six swings the right throw" if hit else "A LAP: %d of the six swings the right throw" % bs_good)
		holder = p
		disc.pos = p.pos + Vector3(0, 1, 0)
		disc.vel = Vector3.ZERO
		_end_possession()
		set_phase(Phase.GOAL)
		if tp_turns():
			_tp_next_turn()
		return
	_take(p)

const HD_DRILLS := ["trap", "trap_o", "lanes", "lanes_o"]
const HD_LANES := [-14.0, 0.0, 14.0]
const HD_GAIN := 8.0
const HD_TIME := 25.0
const HD_LINE := 5.0
const HD_UPLINE := 8.0
const HD_DUMP := Vector2(4.0, 4.0)
const HD_SWING := 11.0
const HD_CUT_EVERY := [1.5, 3.0]
var hd_x0 := 0.0
var hd_trap := 0
var hd_cut := {}
var hd_cutting := {}


func _hd_trap() -> bool:
	return practice in ["trap", "trap_o"]


func _hd_reset() -> void:
	var t := offence
	var d: int = dir[t]
	hd_x0 = d * -10.0
	hd_trap = 0
	hd_cut = {}
	hd_cutting = {}
	force[1 - t] = "trap" if _hd_trap() else "forehand"
	for k in 3:
		var a: PlayerState = teams[t][k]
		a.pos = Vector3(hd_x0 - (d * 1.0 if k != 1 else 0.0), 0, HD_LANES[k])
		a.role = "stack"
		a.legs = []
		hd_cut[a] = clock + rng.randf_range(HD_CUT_EVERY[0], HD_CUT_EVERY[1])
	var h: PlayerState = teams[t][1]
	for k in 3:
		var q: PlayerState = teams[1 - t][k]
		q.mark = teams[t][k]
		teams[t][k].mark = q
		q.pos = teams[t][k].pos + Vector3(d * 3.0, 0, 0)
	tp_spot = h.pos
	disc.pos = h.pos + Vector3(0, 1, 0)
	disc.vel = Vector3.ZERO
	disc.time = 0.0
	_take(h)
	teams[1 - t][1].pos = h.pos + mark_side() * MARK_DIST
	for p: PlayerState in teams[t].slice(0, 3) + teams[1 - t].slice(0, 3):
		p.vel = Vector3.ZERO
		p.steer = Vector3.ZERO
		p.goal = p.pos
	cut_only = []
	human = null
	_pick_human()

func _hd_on(p: PlayerState) -> void:
	var dd: Array = teams[1 - offence].slice(0, 3)
	dd.sort_custom(func(a: PlayerState, b: PlayerState) -> bool: return a.pos.distance_to(p.pos) < b.pos.distance_to(p.pos))
	var rest: Array = teams[offence].slice(0, 3).filter(func(q: PlayerState) -> bool: return q != p)
	dd[0].mark = p
	p.mark = dd[0]
	for k in 2:
		dd[k + 1].mark = rest[k]
		rest[k].mark = dd[k + 1]

func _hd_goal(p: PlayerState, dt: float) -> bool:
	if phase != Phase.HOLD or holder == null:
		return false
	var d: int = dir[offence]
	var h := holder.pos
	if p.team == offence:
		if p.role == "receive" or teams[offence].find(p) > 2:
			return false
		if hd_cutting.has(p):
			var to: Vector3 = hd_cutting[p]
			p.goal = to
			p.sprint = true
			if p.pos.distance_to(to) < 1.0 or clock > float(hd_cut[p]) + 2.0:
				hd_cutting.erase(p)
				hd_cut[p] = clock + rng.randf_range(HD_CUT_EVERY[0], HD_CUT_EVERY[1])
			return true
		var rest: Array = teams[offence].slice(0, 3).filter(func(q: PlayerState) -> bool: return q != holder)
		var inward: float = -signf(h.z) if absf(h.z) > 3.0 else signf(rest[0].pos.z + rest[1].pos.z - 2.0 * h.z + 0.01)
		var dump := Vector3(h.x - d * HD_DUMP.x, 0, h.z + inward * HD_DUMP.y)
		var swing := Vector3(h.x - d * 1.0, 0, h.z + inward * HD_SWING)
		var other: PlayerState = rest[1] if rest[0] == p else rest[0]
		var mine_dump: bool = p.pos.distance_to(dump) + other.pos.distance_to(swing) \
				<= p.pos.distance_to(swing) + other.pos.distance_to(dump)
		p.goal = _in_field(dump if mine_dump else swing)
		p.sprint = p.pos.distance_to(p.goal) > 2.0
		if clock >= float(hd_cut.get(p, 0.0)) and p.pos.distance_to(p.goal) < 2.0:
			hd_cutting[p] = _in_field(p.pos + Vector3(d * HD_UPLINE, 0, 0))
		return true
	if teams[1 - offence].find(p) > 2 or p.role == "mark":
		return false
	if _is_h(p) and p.steer.length_squared() >= 0.01:
		return false
	var spot := Vector3.INF
	var a: PlayerState = p.mark
	if _hd_trap():
		var side := signf(h.z)
		if absf(h.z) > Field.pitch_w - HD_LINE:
			var line := Vector3(h.x + d * 5.0, 0, side * (Field.pitch_w - 2.5))
			var inside := Vector3(h.x + d * 7.0, 0, h.z - side * 6.0)
			spot = line if _hd_nearer(p, line, inside) else inside
		else:
			var l := Vector3(h.x + d * 4.0, 0, h.z - 5.0)
			var r := Vector3(h.x + d * 4.0, 0, h.z + 5.0)
			spot = l if _hd_nearer(p, l, r) else r
	else:
		if a != null and (a.pos.x - h.x) * d > 2.0:
			spot = a.pos + Vector3(d * 1.2, 0, signf(h.z - a.pos.z) * 0.6)
		elif a != null:
			var up := a.pos + Vector3(d * 6.0, 0, 0)
			spot = h + (up - h) * 0.5
	if spot == Vector3.INF:
		return false
	p.goal = _in_field(spot)
	p.sprint = p.pos.distance_to(p.goal) > 1.0
	return true

func _hd_nearer(p: PlayerState, x: Vector3, y: Vector3) -> bool:
	var o: PlayerState = null
	for q: PlayerState in teams[1 - offence].slice(0, 3):
		if q != p and q.role != "mark":
			o = q
	if o == null:
		return true
	return p.pos.distance_to(x) + o.pos.distance_to(y) <= p.pos.distance_to(y) + o.pos.distance_to(x)


func _hd_hold(dt: float) -> bool:
	if clock - sd_t0 > HD_TIME:
		_pr_count(not _human_attacks())
		pr_result = "HELD: no ground in %.0f s" % HD_TIME
		_end_possession()
		set_phase(Phase.GOAL)
		return true
	return false

func _hd_caught(p: PlayerState) -> void:
	var d: int = dir[offence]
	var gain := (p.pos.x - hd_x0) * d
	var near_line := absf(p.pos.z) > Field.pitch_w - HD_LINE
	var full := _hd_trap() and hd_trap != 0 and near_line and signf(p.pos.z) != float(hd_trap)
	if gain >= HD_GAIN or full:
		_pr_count(_human_attacks())
		pr_result = ("GROUND: caught %.0f m up the field" % gain) if gain >= HD_GAIN else "THE FULL WIDTH: off the trap and across"
		holder = p
		disc.pos = p.pos + Vector3(0, 1, 0)
		disc.vel = Vector3.ZERO
		_end_possession()
		set_phase(Phase.GOAL)
		return
	if near_line:
		hd_trap = int(signf(p.pos.z))
	_hd_on(p)
	_take(p)

const GB_DRILLS := ["gates", "gates_o", "box3", "box3_o"]
const GT_SQ := [8.0, 6.0]
const BX_SQ := [8.5, 6.0]
const BX_SPLIT_SQ := 1.5
const GB_STRIP := 2.0
var gb_scale := 1.5

func _gb_dims() -> Array:
	var sq: Array = GT_SQ if _gb_gates() else BX_SQ
	return [(float(sq[0]) + GB_STRIP) * gb_scale, float(sq[1]) * gb_scale, float(sq[0]) * gb_scale]


func _gb_split() -> float:
	return BX_SPLIT_SQ * gb_scale
const GB_TIME := 40.0
const GB_RECUT := 1.0
const GB_SELL := 2.5
const GB_AHEAD := [5.0, 11.0]
const GB_ACROSS := [6.0, 9.0]
const GB_LOOK := 1.0
const GB_OPEN := [SMALL_MARGIN, SMALL_MARGIN - 0.2]
const GB_LATE := 5.0
var gb_rep := 0
var gt_in := false
var gb_lane := {}
var gb_left := {}
var gb_think := 0.0
var gb_thrown := 0


func _gb_gates() -> bool:
	return practice in ["gates", "gates_o"]

func _ss_on() -> bool:
	return practice in GB_DRILLS or (pickup and small_game)


func _ss_att() -> Array:
	return teams[offence].slice(0, 3) if practice in GB_DRILLS else teams[offence].filter(func(q: PlayerState) -> bool: return not q.benched)


func _ss_def() -> Array:
	if practice in GB_DRILLS:
		var dd: Array = teams[1 - offence].slice(0, 3)
		if _gb_gates() and not gt_in:
			dd.remove_at(2)
		return dd
	return teams[1 - offence].filter(func(q: PlayerState) -> bool: return not q.benched)


func _gb_pitch() -> void:
	var d: float = dir[offence]
	if _gb_gates():
		var g := _gb_dims()
		Field.set_pitch(g[0], g[1], g[2], [[Vector3(0, 0, -float(g[1])), Vector3(0, 0, float(g[1]))]])
	else:
		var b := _gb_dims()
		var w: float = b[1]
		var sp := _gb_split()
		Field.set_pitch(b[0], w, b[2], [[Vector3(d * sp, 0, -w), Vector3(d * sp, 0, w)],
				[Vector3(-d * float(b[2]), 0, 0), Vector3(d * sp, 0, 0)]])

func _gb_box(k: int) -> Array:
	var d: float = dir[offence]
	var bd := _gb_dims()
	var w: float = bd[1]
	var x0: float = -float(bd[2]) if k < 2 else _gb_split()
	var x1: float = _gb_split() if k < 2 else float(bd[2])
	var z0 := -w
	var z1 := w
	if k < 2:
		var left := (k == 0) == (d > 0.0)
		z0 = -w if left else 0.0
		z1 = 0.0 if left else w
	return [minf(x0 * d, x1 * d), maxf(x0 * d, x1 * d), z0, z1]


func _gb_box_dist(k: int, v: Vector3) -> float:
	var b := _gb_box(k)
	var dx := maxf(maxf(float(b[0]) - v.x, v.x - float(b[1])), 0.0)
	var dz := maxf(maxf(float(b[2]) - v.z, v.z - float(b[3])), 0.0)
	return Vector2(dx, dz).length()


func _gb_in_box(k: int, v: Vector3, inset: float) -> Vector3:
	var b := _gb_box(k)
	return Vector3(clampf(v.x, float(b[0]) + inset, float(b[1]) - inset), v.y, clampf(v.z, float(b[2]) + inset, float(b[3]) - inset))


func _gb_reset() -> void:
	var t := offence
	var d: float = dir[t]
	gb_rep += 1
	gt_in = false
	gb_lane = {}
	gb_left = {}
	gb_think = 0.0
	var start: float = -float(_gb_dims()[2]) + 1.0
	for k in 3:
		var a: PlayerState = teams[t][k]
		a.pos = Vector3(d * start, 0, (k - 1) * 6.0)
		a.role = "stack"
		a.legs = []
	var dd: Array = teams[1 - t].slice(0, 3)
	for k in 3:
		var q: PlayerState = dd[k]
		if _gb_gates():
			q.pos = Vector3(-d * 4.0, 0, -4.0 if k == 0 else 4.0) if k < 2 else Vector3(0, 0, Field.pitch_w + 2.0)
		else:
			var b := _gb_box(k)
			q.pos = Vector3((float(b[0]) + float(b[1])) * 0.5, 0, (float(b[2]) + float(b[3])) * 0.5)
		q.mark = teams[t][k]
	for p: PlayerState in teams[t].slice(0, 3) + dd:
		p.vel = Vector3.ZERO
		p.steer = Vector3.ZERO
		p.goal = p.pos
	var h: PlayerState = teams[t][1]
	tp_spot = h.pos
	disc.pos = h.pos + Vector3(0, 1, 0)
	disc.vel = Vector3.ZERO
	disc.time = 0.0
	cut_only = []
	human = null
	_take(h)
	if not _human_attacks() or human_team2 >= 0:
		human = dd[0] if _gb_gates() else dd[(gb_rep - 1) % 3]
		human_kept = true
		if not _gb_gates():
			say("Box %d is yours" % ((gb_rep - 1) % 3 + 1))
	else:
		_pick_human()
	_gb_assign()

func _gb_assign() -> void:
	if holder == null:
		return
	var t := offence
	var d: float = dir[t]
	var att: Array = teams[t].slice(0, 3)
	var dd: Array = teams[1 - t].slice(0, 3)
	if _gb_gates():
		var free: Array = dd.filter(func(q: PlayerState) -> bool: return gt_in or q != dd[2])
		var targets: Array = att.filter(func(a: PlayerState) -> bool: return a != holder)
		if free.size() >= 3:
			targets.append(holder)
		var hums: Array = free.filter(func(q: PlayerState) -> bool: return _is_h(q)) if multi() \
				else ([human] if human != null and human in free else [])
		for hp: PlayerState in hums:
			if targets.is_empty():
				break
			var mine: PlayerState = targets[0]
			for a: PlayerState in targets:
				if a.pos.distance_to(hp.pos) < mine.pos.distance_to(hp.pos):
					mine = a
			hp.mark = mine
			targets.erase(mine)
			free.erase(hp)
		_gb_pair(free, targets)
		if not gt_in:
			dd[2].mark = att[0] if att[0] != holder else att[2]
	else:
		var claimed := {}
		for k in 3:
			var q: PlayerState = dd[k]
			var best: PlayerState = null
			var bs := 1e9
			for a: PlayerState in att:
				var dist := _gb_box_dist(k, a.pos)
				var sc := dist + (3.0 if claimed.has(a) else 0.0) + (4.0 if a == holder and dist > 0.0 else 0.0) \
						- 0.05 * a.pos.x * d
				if sc < bs:
					bs = sc
					best = a
			q.mark = best
			claimed[best] = true
	for q: PlayerState in dd:
		_def_role(q)

func _gb_pair(free: Array, targets: Array) -> void:
	if free.is_empty() or targets.is_empty():
		return
	var best: Array = []
	var best_cost := 1e18
	for perm: Array in _gb_perms(targets):
		var cost := 0.0
		for i in mini(free.size(), perm.size()):
			cost += (free[i] as PlayerState).pos.distance_to((perm[i] as PlayerState).pos)
		if cost < best_cost:
			best_cost = cost
			best = perm
	for i in free.size():
		var q: PlayerState = free[i]
		if i < best.size():
			q.mark = best[i]
		else:
			var near: PlayerState = targets[0]
			for a: PlayerState in targets:
				if a.pos.distance_to(q.pos) < near.pos.distance_to(q.pos):
					near = a
			q.mark = near


func _gb_perms(a: Array) -> Array:
	if a.size() <= 1:
		return [a.duplicate()]
	var out: Array = []
	for i in a.size():
		var rest := a.duplicate()
		rest.remove_at(i)
		for r: Array in _gb_perms(rest):
			out.append([a[i]] + r)
	return out

func _gb_goal(p: PlayerState, dt: float) -> bool:
	var d: float = dir[offence]
	if p.team != offence:
		if _gb_gates() and not gt_in and p == teams[1 - offence][2]:
			if disc.pos.x * d > 0.0:
				gt_in = true
				say("The third defender is in")
				_gb_assign()
				return false
			p.goal = Vector3(0, 0, Field.pitch_w + 2.0)
			p.sprint = false
			return true
		return false
	return _ss_goal(p, dt)

func _ss_goal(p: PlayerState, dt: float) -> bool:
	var d: float = dir[offence]
	if phase != Phase.HOLD or holder == null or p == holder or p.role == "receive" or not p in _ss_att():
		return false
	if _is_h(p) and p.steer.length_squared() >= 0.01:
		return false
	if not p.legs.is_empty():
		_run_legs(p, dt)
		return true
	var at: Vector3 = gb_lane.get(p, Vector3.INF)
	gb_left[p] = float(gb_left.get(p, 0.0)) - dt
	if at == Vector3.INF or float(gb_left[p]) <= 0.0:
		var other: PlayerState = null
		var ahead := true
		for q: PlayerState in _ss_att():
			if q != p and q != holder:
				if other == null or q.goal.distance_to(p.pos) < other.goal.distance_to(p.pos):
					other = q
				if q.pos.x * d > p.pos.x * d:
					ahead = false
		at = _gb_space(p, ahead, other)
		at = _in_field(at)
		gb_lane[p] = at
		gb_left[p] = GB_RECUT * rng.randf_range(0.8, 1.2)
		var u := Vector3(at.x - p.pos.x, 0, at.z - p.pos.z)
		var sell := _in_field(p.pos - u.normalized() * GB_SELL) if u.length() > 0.5 else p.pos
		p.legs = [{"to": sell, "t": 0.7, "fake": true}, {"to": at, "t": LEG_MAX}]
		_run_legs(p, dt)
		return true
	p.goal = at
	p.sprint = false
	return true

func _gb_space(p: PlayerState, ahead: bool, other: PlayerState) -> Vector3:
	var d: float = dir[offence]
	var h := holder.pos
	var best := p.pos
	var bs := -1e9
	var hw := Field.pitch_w - 1.5
	for i in 14:
		var c := Vector3.ZERO
		if ahead:
			c = h + Vector3(d * rng.randf_range(GB_AHEAD[0], GB_AHEAD[1]), 0, 0)
			c.z = rng.randf_range(-hw, hw)
		else:
			c = h + Vector3(d * rng.randf_range(-1.0, 4.0), 0, (1.0 if rng.randf() < 0.5 else -1.0) * rng.randf_range(GB_ACROSS[0], GB_ACROSS[1]))
		c = _in_field(c)
		var n := c.distance_to(h)
		if n < 5.0 or n > 15.0:
			continue
		var v := (c - h) / n
		var room := 1e9
		var lane := 1e9
		for x: PlayerState in _ss_def():
			room = minf(room, x.pos.distance_to(c))
			var s := clampf((x.pos - h).dot(v), 0.0, n)
			lane = minf(lane, x.pos.distance_to(h + v * s))
		var sc := room - 0.5 * p.pos.distance_to(c) + 0.5 * minf(lane, 3.0) + 0.15 * (c.x - h.x) * d
		if other != null and other.goal.distance_to(c) < 5.0:
			sc -= 3.0
		if sc > bs:
			bs = sc
			best = c
	return best

func _gb_clamp(p: PlayerState) -> void:
	if _gb_gates() or p.team == offence:
		return
	var k: int = teams[1 - offence].find(p)
	if k >= 0 and k < 3:
		p.goal = _gb_in_box(k, p.goal, 0.4)

func _gb_keep(p: PlayerState) -> void:
	if _gb_gates() or p.team == offence:
		return
	var k: int = teams[1 - offence].find(p)
	if k >= 0 and k < 3:
		p.pos = _gb_in_box(k, p.pos, 0.2)


func _gb_hold(dt: float) -> bool:
	if clock - sd_t0 > GB_TIME:
		_pr_count(not _human_attacks())
		pr_result = "HELD: no finish in %.0f s" % GB_TIME
		_end_possession()
		set_phase(Phase.GOAL)
		return true
	gb_think -= dt
	if gb_think <= 0.0:
		gb_think = 0.5
		_gb_assign()
	_ss_throw()
	return false

func _ss_throw() -> void:
	if multi() and _hum.has(holder):
		return
	if (not is_human(offence) or ai_holds()) and holder != null and hold_time >= GB_LOOK and pending == null \
			and windup_left <= 0.0:
		var need: float = GB_OPEN[0] if hold_time < GB_LATE else GB_OPEN[1]
		var d: float = dir[offence]
		var best: PlayerState = null
		var best_at := Vector3.ZERO
		var bs := -1e9
		for q: PlayerState in _ss_att():
			if q == holder or q.pos.distance_to(holder.pos) < 4.0:
				continue
			if q.legs.size() > 1:
				continue
			var at: Vector3 = lead_for(q, side_throw(q.pos)) if q.legs.size() == 1 else q.pos
			var k := side_throw(at)
			var w := windup_of(k)
			var t_disc := w + 0.3 + at.distance_to(holder.pos) / 16.0
			var t_r := q.pos.distance_to(at) / (q.speed * 0.85) + 0.45
			var t_d := 1e9
			for x: PlayerState in _ss_def():
				t_d = minf(t_d, maxf(x.pos.distance_to(at) - tune.def_reach, 0.0) / (x.speed * 0.85) + 0.25)
			var margin := t_d - maxf(t_disc, t_r)
			if margin < need or not _gb_line_clear(holder.pos, at, w) or not Field.in_bounds(at):
				continue
			var sc := margin * 3.0 + 0.3 * (at.x - holder.pos.x) * d
			if sc > bs:
				bs = sc
				best = q
				best_at = at
		if best != null:
			_gb_throw(best, best_at)
			gb_thrown += 1

func _gb_throw(to: PlayerState, at: Vector3) -> void:
	var k := side_throw(at)
	var r := _user_release(holder.pos, at, k, {}, true)
	if r == null:
		return
	_meet(r, to, windup_of(k))
	_start_throw(r, to)

func _gb_line_clear(from: Vector3, to: Vector3, w: float) -> bool:
	var v := Vector3(to.x - from.x, 0, to.z - from.z)
	var n := v.length()
	if n < 0.1:
		return true
	v /= n
	for q: PlayerState in _ss_def():
		if q.role == "mark":
			continue
		var s := 1.5
		while s <= n - 3.0:
			var t := w + s / LANE_SPEED
			var reach := q.speed * maxf(t - float(tune.react), 0.0) + float(tune.def_reach)
			if q.pos.distance_to(from + v * s) <= reach:
				return false
			s += 1.0
	return true

func _gb_caught(p: PlayerState) -> void:
	if Field.in_attacking_endzone(p.pos, dir[offence]):
		_pr_count(_human_attacks())
		pr_result = "OVER THE LINE: #%d catches it past the finish in %.0f s" % [p.number, clock - sd_t0]
		holder = p
		disc.pos = p.pos + Vector3(0, 1, 0)
		disc.vel = Vector3.ZERO
		_end_possession()
		set_phase(Phase.GOAL)
		return
	_take(p)
	_gb_assign()

const CM_DRILLS := ["cupmove", "cupmove_o"]
const CM_X := -15.0
const CM_TIME := 45.0
const CM_OUT := 8.0
var cm_out := false
var cm_traps := 0


func _cm_reset() -> void:
	var t := offence
	var d: float = dir[t]
	var side := 1.0 if rng.randf() < 0.5 else -1.0
	var w := Field.pitch_w
	var at := [Vector2(CM_X, side * (w - 1.0)), Vector2(CM_X - 4.0, side * (w - 7.0)), Vector2(CM_X + 2.0, side * 1.0),
			Vector2(CM_X + 1.0, -side * (w - 5.0)), Vector2(CM_X + 12.0, side * 2.0), Vector2(CM_X + 18.0, side * (w - 4.0)),
			Vector2(CM_X + 19.0, -side * 3.0)]
	force[1 - t] = "trap"
	_sd_lineup(t, at)
	cm_out = false
	cm_traps = 0

func _sd_lineup(t: int, at: Array) -> void:
	var d: float = dir[t]
	for k in PLAYERS:
		var a: PlayerState = teams[t][k]
		a.pos = Vector3(d * float(at[k].x), 0, float(at[k].y))
		a.role = "stack"
		a.legs = []
		a.mark = teams[1 - t][k]
	var h: PlayerState = teams[t][0]
	tp_spot = h.pos
	disc.pos = h.pos + Vector3(0, 1, 0)
	disc.vel = Vector3.ZERO
	disc.time = 0.0
	cut_only = []
	human = null
	for k in PLAYERS:
		var q: PlayerState = teams[1 - t][k]
		q.zone_role = ZONE_ROLES[k]
		q.mark = teams[t][k]
	_take(h)
	for k in PLAYERS:
		var q: PlayerState = teams[1 - t][k]
		q.pos = zone_spot(q, h.pos, int(d))
	var mk := _marker()
	if mk != null:
		mk.pos = h.pos + mark_side() * MARK_DIST
	for tt in 2:
		for p: PlayerState in teams[tt]:
			p.vel = Vector3.ZERO
			p.steer = Vector3.ZERO
			p.goal = p.pos
	_pick_human()

func _cm_caught(p: PlayerState) -> void:
	var w := Field.pitch_w
	if not cm_out and absf(p.pos.z) < w - CM_OUT:
		cm_out = true
		say("Out of the trap: the cup moves across, to keep it from the middle")
	elif cm_out and absf(p.pos.z) > w - HD_LINE:
		cm_out = false
		cm_traps += 1
		say("Trapped again on the line")


func _cm_hold(_dt: float) -> bool:
	if clock - sd_t0 > CM_TIME:
		_pr_count(not _human_attacks())
		pr_result = "HELD: no goal in %.0f s%s" % [CM_TIME, _cm_tally()]
		_end_possession()
		set_phase(Phase.GOAL)
		return true
	return false


func _cm_tally() -> String:
	return (" (trapped again %d time%s)" % [cm_traps, "" if cm_traps == 1 else "s"]) if cm_traps > 0 else ""

const WZ_SET := 2.5
const WZ_WAIT := 8.0
var wz_rep := 0
var wz_wait := false
var wz_t := 0.0


func _wz_reset() -> void:
	wz_rep += 1
	var t := human_team if wz_rep % 2 == 1 else 1 - human_team
	offence = t
	defence = ["zone", "zone"] as Array[String]
	force = ["forehand", "forehand"] as Array[String]
	wz_wait = false
	_sd_lineup(t, [Vector2(-20.0, 0.0), Vector2(-22.0, -9.0), Vector2(-22.0, 9.0), Vector2(-10.0, -5.0),
			Vector2(-10.0, 5.0), Vector2(2.0, -14.0), Vector2(2.0, 14.0)])
	say("%s attack, %s set the zone" % [names[t], names[1 - t]])

func _wz_hold(_dt: float) -> bool:
	if not wz_wait or holder == null:
		return false
	var d: int = dir[offence]
	var set_up := true
	for q: PlayerState in teams[1 - offence]:
		if q.pos.distance_to(zone_spot(q, holder.pos, d)) > WZ_SET:
			set_up = false
	if set_up or clock - wz_t > WZ_WAIT:
		wz_wait = false
		say("The zone is set: play on")
		return false
	pick_left = maxf(pick_left, 0.05)
	return false

func _sd_scored(p: PlayerState) -> bool:
	if not Field.in_attacking_endzone(p.pos, dir[offence]):
		return false
	var mine := offence == human_team if practice == "wzone" else _human_attacks()
	_pr_count(mine)
	pr_result = "GOAL: %s #%d, from #%d%s" % [names[offence], p.number, thrower.number if thrower else 0,
			_cm_tally() if practice in CM_DRILLS else ""]
	holder = p
	disc.pos = p.pos + Vector3(0, 1, 0)
	disc.vel = Vector3.ZERO
	_end_possession()
	set_phase(Phase.GOAL)
	return true

const PT_DRILLS := ["pepper", "triangle"]
const PT_PHASE := 2.4
var pt_phase := -1
var pt_until := 0.0
var pt_open := 1.0
var pt_cut := {}
var pt_cont := false


func _pt_cutters() -> Array:
	return teams[offence].slice(1, 3 if practice == "pepper" else 4)


func _pt_reset() -> void:
	var t := offence
	var d: int = dir[t]
	var base := Vector3(d * -12.0, 0, 0.0)
	tp_spot = base
	force[1 - t] = "forehand" if rng.randf() < 0.5 else "backhand"
	var th: PlayerState = teams[t][0]
	th.pos = base
	disc.pos = base + Vector3(0, 1, 0)
	disc.vel = Vector3.ZERO
	disc.time = 0.0
	var cs := _pt_cutters()
	for k in cs.size():
		var c: PlayerState = cs[k]
		c.mark = teams[1 - t][k + 1]
		teams[1 - t][k + 1].mark = c
	teams[1 - t][0].mark = th
	th.mark = teams[1 - t][0]
	_take(th)
	pt_open = -signf(mark_side().z) if absf(mark_side().z) > 0.1 else 1.0
	if practice == "pepper":
		cs[0].pos = base + Vector3(d * 10.0, 0, pt_open * 4.0)
		cs[1].pos = base + Vector3(d * 10.0, 0, -pt_open * 4.0)
	else:
		cs[0].pos = base + Vector3(d * 12.0, 0, 0.0)
		cs[1].pos = base + Vector3(d * 8.0, 0, pt_open * 7.0)
		cs[2].pos = base + Vector3(d * 8.0, 0, -pt_open * 7.0)
	for c: PlayerState in cs:
		c.role = "cut"
		c.chain = RECUT_MAX
		c.legs = []
		var df: PlayerState = c.mark
		df.pos = c.pos + Vector3(-d * 1.0, 0, -signf(c.pos.z) * 0.5)
	teams[1 - t][0].pos = base + mark_side() * MARK_DIST
	for p: PlayerState in [th] + cs + teams[1 - t].slice(0, cs.size() + 1):
		p.vel = Vector3.ZERO
		p.steer = Vector3.ZERO
		p.goal = p.pos
	pt_phase = -1
	pt_until = clock + 0.8
	pt_cut = {}
	pt_cont = false
	cut_only = []
	human = null
	_pick_human()
	say("Force %s: the open side is the %s" % [force[1 - t], "left" if pt_open * d > 0.0 else "right"])

func _pt_phase_legs(k: int) -> Array:
	var d: int = dir[offence]
	var th: Vector3 = teams[offence][0].pos
	var cs := _pt_cutters()
	var o := pt_open
	if practice == "pepper":
		match k:
			0:
				return [[cs[0], cs[0].pos + Vector3(d * 7.0, 0, 0), "away (clearing)", false],
						[cs[1], th + Vector3(d * 5.0, 0, -o * 3.0), "under on the break side (clearing)", false]]
			1:
				return [[cs[0], th + Vector3(d * 6.0, 0, o * 7.0), "back under to the open side", true],
						[cs[1], cs[1].pos + Vector3(d * 13.0, 0, -o * 2.0), "away, from the break side's under", true]]
		return []
	match k:
		0:
			return [[cs[0], cs[0].pos + Vector3(d * 9.0, 0, 0), "away", true],
					[cs[1], th + Vector3(d * 9.0, 0, o * 2.0), "across into the lane", true]]
		1:
			return [[cs[0], th + Vector3(d * 7.0, 0, o * 7.0), "away, then under to the open side", true],
					[cs[1], cs[1].pos + Vector3(d * 10.0, 0, o * 3.0), "across, then away", true],
					[cs[2], th + Vector3(d * 11.0, 0, 0.0), "into the middle (the break side freed)", false]]
		2:
			return [[cs[0], th + Vector3(d * 8.0, 0, -o * 8.0), "across to the break side", true],
					[cs[1], th + Vector3(d * 7.0, 0, o * 7.0), "away, then under to the open side", true],
					[cs[2], cs[2].pos + Vector3(d * 10.0, 0, 0), "away", true]]
		3:
			return [[cs[0], cs[0].pos + Vector3(d * 10.0, 0, 0), "deep again", true],
					[cs[1], th + Vector3(d * 8.0, 0, -o * 7.0), "to the break side", true],
					[cs[2], th + Vector3(d * 6.0, 0, -o * 3.0), "under", true]]
	return []


const PT_CONT := 4.0


func _pt_hold(dt: float) -> bool:
	if pt_cont:
		if clock - pt_until > PT_CONT:
			pr_result = "CAUGHT on the under; no continuation thrown"
			_end_possession()
			set_phase(Phase.GOAL)
			return true
		return false
	if clock >= pt_until:
		pt_phase += 1
		var legs := _pt_phase_legs(pt_phase)
		if legs.is_empty():
			_pr_count(false)
			pr_result = "NO THROW: the pattern ran through"
			_end_possession()
			set_phase(Phase.GOAL)
			return true
		pt_cut = {}
		for e: Array in legs:
			var c: PlayerState = e[0]
			c.legs = [{"to": _in_field(e[1]), "t": PT_PHASE - PLANT_MAX}, {"to": _in_field(e[1]), "plant": true, "t": PLANT_MAX}]
			c.goal = c.legs[0].to
			pt_cut[c] = [e[2], e[3]]
		pt_until = clock + PT_PHASE
	return false


func _pt_goal(p: PlayerState, dt: float) -> bool:
	if phase != Phase.HOLD or holder == null or p.team != offence or p == holder or p.role == "receive":
		return false
	if not p in _pt_cutters():
		return false
	if not _run_legs(p, dt):
		p.goal = p.pos
	return true

func _pt_caught(p: PlayerState) -> void:
	var cut: Array = pt_cut.get(p, ["", false])
	if pt_cont:
		_pr_count(true)
		pr_result = "AND ON: the continuation to the one going away"
	elif not bool(cut[1]):
		_pr_count(false)
		pr_result = "NOT COUNTED: caught on the %s; throw the cuts that follow" % cut[0] if cut[0] != "" \
				else "NOT COUNTED: caught before the cuts"
	elif practice == "pepper" and p == _pt_cutters()[0]:
		_pr_count(true)
		say("CAUGHT on her %s: now on to the one going away" % cut[0])
		pt_cont = true
		pt_until = clock
		cut_only = [_pt_cutters()[1]]
		_take(p)
		return
	else:
		_pr_count(true)
		pr_result = "CAUGHT on her %s" % cut[0]
	holder = p
	disc.pos = p.pos + Vector3(0, 1, 0)
	disc.vel = Vector3.ZERO
	_end_possession()
	set_phase(Phase.GOAL)

const THREE_LEG_DEEP := 12.0
const LC_DEEP := [8.0, 15.0]
const LC_LEG_DEEP := 9.0
const LC_UNDER := Vector2(7.0, 7.0)
const LC_ACROSS := Vector2(4.0, 8.0)
const LC_TIME := 6.5
const LC_POINTS := [2, 1, 3]
const LC_NAMES := ["deep", "open side's under", "break"]
var lc_points := 0


func _lc_start() -> void:
	_tp_save()
	var t := human_team
	offence = t
	defence[1 - t] = "person"
	for tt in 2:
		for p: PlayerState in teams[tt]:
			p.benched = true
			p.mark = null
			p.steer = Vector3.ZERO
			p.vel = Vector3.ZERO
			p.pos = Vector3(-30.0 + 4.0 * p.idx, 0, (Field.HALF_W + 40.0) * (1.0 if tt == 0 else -1.0))
			p.goal = p.pos
	for p: PlayerState in [teams[t][0], teams[t][1], teams[1 - t][0], teams[1 - t][1]]:
		p.benched = false
	lc_points = 0
	practice_reset()
	say("Cuts: she runs deep, then under to the open side, then across to the break side: throw the open leg")


func _lc_reset(base: Vector3) -> void:
	var t := offence
	var d: int = dir[t]
	base = Vector3(d * clampf(base.x * d, -14.0, -6.0), 0, 0.0)
	tp_spot = base
	force[1 - t] = "forehand" if rng.randf() < 0.5 else "backhand"
	var th: PlayerState = teams[t][0]
	var c: PlayerState = teams[t][1]
	var mk: PlayerState = teams[1 - t][0]
	var df: PlayerState = teams[1 - t][1]
	th.pos = base
	th.vel = Vector3.ZERO
	disc.pos = base + Vector3(0, 1, 0)
	disc.vel = Vector3.ZERO
	disc.time = 0.0
	_take(th)
	c.pos = base + Vector3(d * rng.randf_range(LC_DEEP[0], LC_DEEP[1]), 0, rng.randf_range(-1.5, 1.5))
	c.vel = Vector3.ZERO
	c.steer = Vector3.ZERO
	c.role = "cut"
	c.chain = RECUT_MAX
	c.timer = LC_TIME
	var open := -signf(mark_side().z) if absf(mark_side().z) > 0.1 else 1.0
	var deep := _in_field(c.pos + Vector3(d * LC_LEG_DEEP, 0, 0))
	var under := _in_field(base + Vector3(d * LC_UNDER.x, 0, open * LC_UNDER.y))
	var across := _in_field(base + Vector3(d * LC_ACROSS.x, 0, -open * LC_ACROSS.y))
	c.legs = [{"to": deep, "t": 2.5}, {"to": deep, "plant": true, "t": PLANT_MAX}, {"to": under, "t": 2.5},
			{"to": under, "plant": true, "t": PLANT_MAX}, {"to": across, "t": 2.5}]
	c.goal = deep
	lc_legs_at = c.legs.size()
	lc_now = 0
	mk.mark = th
	th.mark = mk
	df.mark = c
	c.mark = df
	mk.pos = base + mark_side() * MARK_DIST
	df.pos = c.pos - Vector3(d * 1.5, 0, 0)
	for q: PlayerState in [mk, df]:
		q.vel = Vector3.ZERO
		q.steer = Vector3.ZERO
		q.goal = q.pos
	human = df if human_team2 >= 0 else null
	th.goal = th.pos
	say("Cuts: force %s; the open side is the %s" % [force[1 - t], "left" if open * d > 0.0 else "right"])


var lc_legs_at := 5
var lc_now := 0
func lc_leg(p: PlayerState) -> int:
	var left := p.legs.size()
	if left >= lc_legs_at - 1:
		return 0
	if left >= lc_legs_at - 3:
		return 1
	return 2

func _md_receiver(p: PlayerState, dt: float) -> void:
	var th := holder.pos if holder != null else tp_spot
	var d: int = dir[offence]
	p.timer -= dt
	if p.timer <= 0.0:
		p.timer = rng.randf_range(MD_EVERY[0], MD_EVERY[1])
		var open := -signf(mark_side().z) if absf(mark_side().z) > 0.1 else 1.0
		var side := open if p.idx == 1 else -open
		var short := (p.pos.x - th.x) * d > (MD_DEPTH[0] + MD_DEPTH[1]) * 0.5
		var depth: float = MD_DEPTH[0] if short else MD_DEPTH[1]
		p.goal = _in_field(th + Vector3(d * depth, 0, side * (MD_WIDE + rng.randf_range(-2.0, 2.0))))
	p.sprint = p.pos.distance_to(p.goal) > 1.5


func _tp_start(level: int) -> void:
	_tp_save()
	tp_level = clampi(level, 1, TP_LEVELS.size())
	var lv: Array = TP_LEVELS[tp_level - 1]
	tp_stats = {"throws": 0, "hits": 0, "streak": 0, "best": 0}
	tp_last = ""
	tp_ok = false
	tp_turn = 0
	tp_scores = []
	if practice_two:
		tp_scores = [{"stats": tp_stats, "score": pr_score},
				{"stats": {"throws": 0, "hits": 0, "streak": 0, "best": 0}, "score": {"hits": 0, "misses": 0}}]
	var t := human_team
	offence = t
	defence[1 - t] = "person"
	var d: int = dir[t]
	var k := 0
	for tt in 2:
		for p: PlayerState in teams[tt]:
			p.benched = true
			p.mark = null
			p.steer = Vector3.ZERO
			p.vel = Vector3.ZERO
			p.speed = _tp_saved.speeds[k]
			p.pos = Vector3(-30.0 + 4.0 * (k % PLAYERS), 0, (Field.HALF_W + 40.0) * (1.0 if tt == 0 else -1.0))
			p.goal = p.pos
			k += 1
	teams[t][0].benched = false
	if lv[3]:
		teams[t][1].benched = false
	if lv[4]:
		var q: PlayerState = teams[1 - t][1]
		q.benched = false
		q.mark = teams[t][1]
		q.speed = teams[t][1].speed * TP_DEF_PACE
	var tw: float = lv[5]
	pr_plays = 1
	pr_windy = tw > 0.0
	set_wind(tw, rng.randf_range(0.0, 360.0) if tw > 0.0 else 0.0)
	gust = lv[6]
	if pr_wind:
		_pr_wind_roll()
	human = null
	_tp_reset(true)
	say("Throw practice, level %d: %s" % [tp_level, tp_name()])

func _tp_leave() -> void:
	var k := 0
	for tt in 2:
		for p: PlayerState in teams[tt]:
			p.benched = false
			if not _tp_saved.is_empty():
				p.speed = _tp_saved.speeds[k]
			k += 1
	if not _tp_saved.is_empty():
		wind_base = _tp_saved.wind
		wind = wind_base
		ThrowSolver.wind = wind_base
		gust = _tp_saved.gust
		defence = _tp_saved.defence
	_tp_saved = {}
	walls.clear()

func _tp_reset(fresh: bool = false) -> void:
	if not fresh and tp_turns() and tp_scores.size() == 2:
		_tp_next_turn()
	preview_path = PackedVector3Array()
	previews += 1
	var t := human_team
	offence = t
	var d: int = dir[t]
	tp_spot = practice_spot(t)
	var lv: Array = TP_LEVELS[tp_level - 1]
	if lv[3]:
		var r: PlayerState = teams[t][1]
		r.pos = _in_field(tp_spot + Vector3(d * 15.0, 0, 6.0 if tp_spot.z <= 0.0 else -6.0))
		r.vel = Vector3.ZERO
		r.goal = r.pos
		r.role = "stack"
		tp_cut = {}
		if lv[4]:
			var q: PlayerState = teams[1 - t][1]
			q.pos = r.pos + Vector3(d * 1.5, 0, 0)
			q.vel = Vector3.ZERO
			q.goal = q.pos
	var th: PlayerState = teams[t][0]
	th.pos = tp_spot
	th.vel = Vector3.ZERO
	th.goal = tp_spot
	holder = null
	receiver = null
	thrower = null
	is_pull = false
	rolling = false
	windup_by = null
	pending = null
	windup_left = 0.0
	release = null
	wall_hit = false
	tp_pane = {}
	tp_in = false
	if tp_basket():
		_tp_new_basket()
	_tp_place_walls()
	disc.pos = tp_spot + Vector3(0, 1, 0)
	disc.vel = Vector3.ZERO
	disc.time = 0.0
	_take(th)
	pivot = Vector3.ZERO


func _tp_new_basket() -> void:
	var d: int = dir[offence]
	var a := rng.randf_range(-TP_SPREAD, TP_SPREAD)
	var rg: Array = TP_RANGE_1 if tp_level == 1 else TP_RANGE
	var dist := rng.randf_range(rg[0], rg[1])
	basket = tp_spot + Vector3(d * cos(a), 0, sin(a)) * dist
	basket = Vector3(clampf(basket.x, -Field.pitch_l + 2.0, Field.pitch_l - 2.0), 0,
			clampf(basket.z, -Field.pitch_w + 2.0, Field.pitch_w - 2.0))


func _tp_place_walls() -> void:
	walls.clear()
	tp_ways = []
	wall_edge = 0.0
	var lv: Array = TP_LEVELS[tp_level - 1]
	var n: int = lv[1]
	if n == 0:
		return
	if lv[7]:
		var fh := rng.randf() < WALL_FH_SHARE
		for attempt in 12:
			if _tp_place_wall(fh):
				return
			_tp_new_basket()
		return
	var d: int = dir[offence]
	var target := basket if tp_basket() else _in_field(tp_spot + Vector3(d * 18.0, 0, 0))
	var to := Vector3(target.x - tp_spot.x, 0, target.z - tp_spot.z)
	var dist := to.length()
	var u := to / dist
	var across := u.cross(Vector3.UP)
	var yaw := atan2(-u.z, u.x)
	if lv[2]:
		for i in n:
			var along: float = dist * rng.randf_range(0.25, 0.7) if tp_basket() else rng.randf_range(5.0, 14.0)
			var off := rng.randf_range(-1.5, 1.5) if tp_basket() else rng.randf_range(-10.0, 10.0)
			var c := tp_spot + u * along + across * off
			var h := rng.randf_range(1.6, 3.2)
			_add_wall(c, Vector3(WALL_THICK, h, rng.randf_range(1.5, 3.0)), yaw,
					across * rng.randf_range(1.5, 3.5) * (1.0 if tp_basket() else 1.8), rng.randf_range(0.15, 0.35))
		return
	var ways := _tp_candidates(target)
	for attempt in 60:
		walls.clear()
		for i in n:
			match rng.randi_range(0, 2):
				0:
					var s := 1.0 if rng.randf() < 0.5 else -1.0
					_add_wall(tp_spot + u * 1.3 + across * s * 0.75, Vector3(WALL_THICK, 2.0, 1.0), yaw)
				1:
					_add_wall(tp_spot + u * dist * rng.randf_range(0.35, 0.6), Vector3(WALL_THICK, rng.randf_range(1.3, 1.6),
							rng.randf_range(3.0, 5.0)), yaw)
				_:
					_add_wall(tp_spot + u * dist * rng.randf_range(0.35, 0.6) + across * rng.randf_range(-0.4, 0.4),
							Vector3(WALL_THICK, 4.0, rng.randf_range(0.8, 1.4)), yaw)
		var flat_past := false
		tp_ways = []
		for w: Dictionary in ways:
			if not _tp_path_blocked(w.path):
				tp_ways.append([w.kind, w.opts])
				if w.flat:
					flat_past = true
		if not tp_ways.is_empty() and not flat_past:
			return
	tp_ways = []
	for w: Dictionary in ways:
		if not _tp_path_blocked(w.path):
			tp_ways.append([w.kind, w.opts])

func _tp_place_wall(fh: bool = false) -> bool:
	wall_fh = false
	var to := Vector3(basket.x - tp_spot.x, 0, basket.z - tp_spot.z)
	var u := to.normalized()
	var yaw := atan2(-u.z, u.x)
	var across := u.cross(Vector3.UP)
	var lows: Array = []
	var rest: Array = []
	for w: Dictionary in _tp_candidates(basket, WALL_TRIES):
		var h := -1.0
		var side := 0.0
		for e in w.path:
			if (e[1] - tp_spot).dot(u) >= WALL_AHEAD:
				h = e[1].y
				side = (e[1] - tp_spot).dot(across)
				break
		if h < 0.0:
			continue
		(lows if under_wall(w.kind, w.opts) else rest).append([w.kind, w.opts, h, w.path, side])
	if lows.is_empty():
		return false
	var lo := 0.0
	for c: Array in lows:
		lo = maxf(lo, c[2])
	var hi := 1e9
	var top := 0.0
	var hammer := false
	for c: Array in rest:
		hi = minf(hi, c[2])
		top = maxf(top, c[2] + WALL_OVER)
		hammer = hammer or c[0] == "hammer"
	if not hammer:
		top = maxf(top, WALL_TOP)
	if hi - lo < 2.0 * WALL_GAP:
		return false
	wall_edge = (lo + hi) * 0.5
	_add_wall(tp_spot + u * WALL_AHEAD, Vector3(WALL_THICK, top - wall_edge, WALL_WIDE), yaw, Vector3.ZERO, 0.0,
			wall_edge)
	var pane: Dictionary = walls[-1]
	for sd: float in [-1.0, 1.0]:
		var at: Vector3 = pane.c + across * sd * (WALL_WIDE - WALL_LEG) * 0.5
		walls.append({"c": Vector3(at.x, wall_edge * 0.5, at.z), "c0": Vector3(at.x, wall_edge * 0.5, at.z),
				"size": Vector3(WALL_LEG, wall_edge, WALL_LEG), "yaw": yaw, "amp": Vector3.ZERO, "freq": 0.0, "ph": 0.0,
				"post": true})
	if fh:
		var reach := DiscFlight.RADIUS * 0.7 + WALL_SIDE
		var fh_in := 1e9
		var others := -1e9
		for c: Array in lows:
			if c[0] == "low_forehand":
				fh_in = minf(fh_in, c[4])
			else:
				others = maxf(others, c[4])
		if fh_in - others < 2.0 * reach:
			walls.clear()
			wall_edge = 0.0
			return false
		var split := (fh_in + others) * 0.5
		var pc: float = (pane.c - tp_spot).dot(across)
		var left := pc - WALL_WIDE * 0.5
		var low_c: Vector3 = pane.c + across * ((left + split) * 0.5 - pc)
		low_c.y = wall_edge * 0.5
		var pt: Vector3 = pane.c + across * (split - WALL_LEG * 0.5 - pc)
		walls.append({"c": low_c, "c0": low_c, "size": Vector3(WALL_THICK, wall_edge, split - left), "yaw": yaw,
				"amp": Vector3.ZERO, "freq": 0.0, "ph": 0.0})
		walls.append({"c": Vector3(pt.x, wall_edge * 0.5, pt.z), "c0": Vector3(pt.x, wall_edge * 0.5, pt.z),
				"size": Vector3(WALL_LEG, wall_edge, WALL_LEG), "yaw": yaw, "amp": Vector3.ZERO, "freq": 0.0, "ph": 0.0,
				"post": true})
		wall_fh = true
		for c: Array in lows:
			if c[0] != "low_forehand" and not _tp_path_blocked(c[3]):
				walls.clear()
				wall_edge = 0.0
				wall_fh = false
				return false
	for c: Array in rest:
		if not _tp_path_blocked(c[3]):
			walls.clear()
			wall_edge = 0.0
			return false
	tp_ways = []
	for c: Array in lows:
		if not _tp_path_blocked(c[3]):
			tp_ways.append([c[0], c[1]])
	if tp_ways.is_empty():
		walls.clear()
		wall_edge = 0.0
		wall_fh = false
		return false
	return true


func _add_wall(c: Vector3, size: Vector3, yaw: float, amp: Vector3 = Vector3.ZERO, freq: float = 0.0,
		bottom: float = 0.0) -> void:
	var hs := size * 0.5
	var ext := Vector2(absf(cos(yaw)) * hs.x + absf(sin(yaw)) * hs.z, absf(sin(yaw)) * hs.x + absf(cos(yaw)) * hs.z)
	var room := Vector2(Field.pitch_l - WALL_IN - ext.x, Field.pitch_w - WALL_IN - ext.y)
	for i in 2:
		var lim: float = maxf(room[i], 0.0)
		var a := absf(amp.x if i == 0 else amp.z)
		if a > lim:
			var f := lim / a
			amp *= f
			a = lim
		var ci: float = clampf(c.x if i == 0 else c.z, -(lim - a), lim - a)
		if i == 0:
			c.x = ci
		else:
			c.z = ci
	var centre := Vector3(c.x, bottom + size.y * 0.5, c.z)
	walls.append({"c": centre, "c0": centre, "size": size, "yaw": yaw, "amp": amp, "freq": freq,
			"ph": rng.randf_range(0.0, TAU)})

func _tp_candidates(target: Vector3, tries: Array = TP_TRIES) -> Array:
	var out: Array = []
	var saved := ThrowSolver.wind
	ThrowSolver.wind = Vector3.ZERO
	ThrowSolver.aim_height = BASKET_AIM
	for c: Array in tries:
		var o: Dictionary = c[1]
		var shaped := o.has("oi") or o.has("io") or o.has("bounce") or o.has("floaty") or o.has("high")
		ThrowSolver.shape = {"oi": o.get("oi", false), "io": o.get("io", false), "bounce": o.get("bounce", 0.0),
				"floaty": o.get("floaty", 0.0), "high": o.get("high", 0.0)} if shaped else {}
		ThrowSolver.touch = o.get("touch", false)
		ThrowSolver.rounds = 2
		ThrowSolver.iters = 9
		var r := ThrowSolver._solve(tp_spot, target, c[0], false, o.get("io", false), null)
		ThrowSolver.rounds = 4
		ThrowSolver.iters = 14
		ThrowSolver.shape = {}
		ThrowSolver.touch = false
		var path := DiscFlight.simulate(r.state, DT, 0.0, 12.0, Vector3.ZERO)
		var cut: Array = []
		for e in path:
			cut.append(e)
			if _tp_in_basket(e[1]):
				out.append({"kind": c[0], "opts": o, "flat": o.is_empty() and c[0] in ["backhand", "forehand"], "path": cut})
				break
	ThrowSolver.wind = saved
	ThrowSolver.aim_height = ThrowSolver.CATCH_HEIGHT
	return out


func _tp_path_blocked(path: Array) -> bool:
	for e in path:
		for w: Dictionary in walls:
			if _tp_in_wall(w, e[1]):
				return true
	return false


func _tp_in_wall(w: Dictionary, p: Vector3) -> bool:
	var local: Vector3 = (p - w.c).rotated(Vector3.UP, -w.yaw)
	var hs: Vector3 = w.size * 0.5
	var m := DiscFlight.RADIUS * 0.7
	return absf(local.x) < hs.x + m and absf(local.y) < hs.y + 0.02 and absf(local.z) < hs.z + m


func _tp_in_basket(p: Vector3) -> bool:
	return Vector2(p.x - basket.x, p.z - basket.z).length() < BASKET_R and p.y > BASKET_LOW and p.y < BASKET_TOP

func _tp_repath() -> void:
	tp_repath_in = PR_REPATH
	if release == null:
		return
	release.path = DiscFlight.simulate(disc, ThrowSolver.SOLVE_DT, 0.0, disc.time + 8.0, wind)
	release.arrival = release.path[-1][1]

func _tp_walls(_dt: float) -> void:
	for w: Dictionary in walls:
		if w.freq > 0.0:
			w.c = w.c0 + w.amp * sin(TAU * w.freq * clock + w.ph)

func _tp_fly() -> bool:
	if phase != Phase.FLIGHT:
		return false
	for w: Dictionary in walls:
		if w != tp_pane and _tp_in_wall(w, disc.pos):
			wall_hit = true
			tp_pane = w
			var n := Vector3(cos(w.yaw), 0, -sin(w.yaw))
			var vn := disc.vel.dot(n)
			disc.vel = (disc.vel - n * vn * 1.4) * 0.3
			disc.vel.y = minf(disc.vel.y, 0.0)
			if tp_basket() or receiver == null:
				_tp_result(false, "off the glass")
				return true
			say("Off the glass!")
			_tp_repath()
			return false
	tp_repath_in -= DT
	if tp_repath_in <= 0.0:
		_tp_repath()
	if tp_basket() and _tp_in_basket(disc.pos):
		tp_in = true
		disc.pos = Vector3(basket.x, BASKET_LOW + 0.12, basket.z)
		disc.vel = Vector3.ZERO
		_tp_result(true, "in the basket!")
		return true
	return false


func _tp_result(ok: bool, why: String) -> void:
	if phase == Phase.GOAL:
		return
	tp_ok = ok
	tp_stats.throws += 1
	tp_cut = {}
	if ok:
		tp_stats.hits += 1
		tp_stats.streak += 1
		tp_stats.best = maxi(tp_stats.best, tp_stats.streak)
	else:
		tp_stats.streak = 0
	tp_last = ("IN: " if ok else "MISS: ") + why
	pr_result = "" if ok else tp_last
	say(tp_last)
	holder = null
	set_phase(Phase.GOAL)
	_pr_count(ok)

func _tp_goal(p: PlayerState, dt: float) -> void:
	if p.team == offence:
		if p.role == "receive":
			_ai_goal(p, dt)
			return
		_tp_cutting(p, dt)
		return
	var a := p.mark
	if a == null:
		return
	if _reacting(p):
		p.goal = _catch_spot(p, release)
		var through := Vector3(p.goal.x - p.pos.x, 0, p.goal.z - p.pos.z)
		if through.length() > 0.2:
			p.goal += through.normalized() * RUN_THROUGH
		p.sprint = true
		return
	if phase == Phase.HOLD and pending != null and pending_to == a \
			and float(WINDUP.get(pending.kind, 0.35)) - windup_left > float(tune.react) * PR_REACT:
		var at := Vector3(pending.arrival.x, 0, pending.arrival.z)
		var from_th := holder.pos if holder != null else tp_spot
		var back := Vector3(from_th.x - at.x, 0, from_th.z - at.z)
		p.goal = at + (back.normalized() * 1.0 if back.length() > 0.1 else Vector3.ZERO)
		p.sprint = true
		return
	p.timer -= dt
	if not tp_cut.is_empty() and tp_cut.stage in ["jab", "sell"] and not tp_cut.get("bit", false):
		tp_cut["bit"] = true
		var along: Vector3 = (tp_cut.to - tp_cut.from).normalized()
		p.goal = a.pos - along * TP_BITE_STEP
		p.sprint = true
		p.timer = tune.react + TP_BITE
		return
	if p.timer <= 0.0:
		p.timer = tune.react
		var from := holder.pos if holder != null else tp_spot
		var to_thrower := Vector3(from.x - a.pos.x, 0, from.z - a.pos.z).normalized()
		p.goal = a.pos + Vector3(a.vel.x, 0, a.vel.z) * TP_DEF_LEAD + to_thrower * 0.8


func _tp_defender() -> PlayerState:
	for q: PlayerState in teams[1 - offence]:
		if not q.benched:
			return q
	return null

const CUT_NEXT := {"": ["in", "deep", "dump", "strike", "lateral"], "in": ["deep", "dump", "strike", "lateral"],
		"deep": ["in", "in", "strike", "lateral"], "dump": ["strike", "in", "lateral"], "strike": ["in", "dump", "lateral"],
		"lateral": ["deep", "in", "strike"]}
const CUT_GIVEN := {"deep": ["deep", "strike"], "under": ["in", "lateral", "dump"]}
const CUT_GIVEN_SHARE := 0.75
const CUT_DOUBLE := 0.35
const CUT_SELL := [4.0, 6.0]
const CUT_READ := 0.4
const DEEP_TIMED := 8.0
const PLANT_SPEED := 2.0
const PLANT_MAX := 0.5
const CUT_CLEAR := [6.0, 9.0]
const CLEAR_MAX := 1.8
const CUT_JAB := 0.35
const CUT_STEP := 1.5
const CUT_OPEN := [0.8, 1.4]
const CUT_SLOW := 2.5
const SET_FAKE := 4.0
var tp_cut := {}


func _tp_cutting(p: PlayerState, dt: float) -> void:
	if tp_cut.is_empty():
		_tp_next_cut(p)
	var c := tp_cut
	var along: Vector3 = (c.to - c.from).normalized()
	c.t -= dt
	match c.stage:
		"set":
			var through := Vector3(c.from.x - p.pos.x, 0, c.from.z - p.pos.z)
			p.goal = c.from + (through.normalized() * 3.0 if through.length() > 0.5 else Vector3.ZERO)
			p.sprint = true
			if not c.has("run"):
				c["run"] = p.pos.distance_to(c.from)
			if p.pos.distance_to(c.from) < 1.0 or c.t <= 0.0:
				if p.kind == "quick" and not c.get("stood", false):
					c["stood"] = true
					c.stage = "stand"
					c.t = rng.randf_range(QUICK_STAND[0], QUICK_STAND[1])
				else:
					c.stage = "read"
					c.t = CUT_READ
		"read":
			p.goal = p.pos + Vector3(p.vel.x, 0, p.vel.z) * 0.15
			var q := _tp_defender()
			var ready := holder != null and windup_left <= 0.0
			if (ready and (q == null or q.vel.dot(along) < 0.5)) or c.t <= 0.0:
				if q != null and not c.has("sell") and q.pos.distance_to(p.pos) < 7.0 and (q.pos - p.pos).dot(along) > 1.0:
					var other := _cut_in(p.pos - along * c.from.distance_to(c.to))
					if other.distance_to(p.pos) >= 6.0:
						c.to = other
						c.kind = {"in": "deep", "deep": "in"}.get(c.kind, c.kind)
				if c.has("sell"):
					c.stage = "sell"
					c.t = 1.6
				elif float(c.run) >= SET_FAKE and p.kind != "shifty":
					c.stage = "plant"
					c.t = PLANT_MAX
				else:
					c.stage = "jab"
					c.t = CUT_JAB
		"sell":
			p.goal = c.sell
			p.sprint = true
			if p.pos.distance_to(c.sell) < 1.0 or c.t <= 0.0:
				c.stage = "plant"
				c.t = PLANT_MAX
		"plant":
			p.goal = p.pos
			if Vector3(p.vel.x, 0, p.vel.z).length() <= PLANT_SPEED or c.t <= 0.0:
				c.stage = "cut"
				c.t = 6.0
		"stand":
			p.goal = p.pos
			if c.t <= 0.0:
				c.stage = "read"
				c.t = CUT_READ
		"jab":
			p.goal = c.from - along * CUT_STEP
			p.sprint = true
			if c.t <= 0.0:
				c.stage = "cut"
				c.t = 6.0
		"cut":
			p.goal = c.to
			p.sprint = p.pos.distance_to(c.to) > CUT_SLOW
			if p.pos.distance_to(c.to) < 1.0 or c.t <= 0.0:
				c.stage = "open"
				c.t = rng.randf_range(CUT_OPEN[0], CUT_OPEN[1])
		"open":
			p.goal = p.pos + Vector3(p.vel.x, 0, p.vel.z) * 0.25
			if c.t <= 0.0:
				_tp_clear(p)
		"clear":
			p.goal = c.clear
			p.sprint = true
			if p.pos.distance_to(c.clear) < 1.0 or c.t <= 0.0:
				_tp_next_cut(p)

func _tp_next_cut(p: PlayerState) -> void:
	var last: String = tp_cut.get("kind", "")
	var opts: Array = CUT_NEXT.get(last, CUT_NEXT[""])
	var th := holder.pos if holder != null else tp_spot
	var d: int = dir[offence]
	var sd := -signf(th.z) if absf(th.z) > 3.0 else (1.0 if rng.randf() < 0.5 else -1.0)
	var q := _tp_defender()
	if q != null and q.pos.distance_to(p.pos) < 8.0 and rng.randf() < CUT_GIVEN_SHARE:
		var given: Array = CUT_GIVEN["deep" if (q.pos.x - p.pos.x) * d < 0.0 else "under"].filter(func(k: String) -> bool: return k != last)
		if not given.is_empty():
			opts = given
	for attempt in 6:
		var kind: String = opts[rng.randi_range(0, opts.size() - 1)] if attempt < 5 else "in"
		var a := Vector3.ZERO
		var b := Vector3.ZERO
		match kind:
			"in":
				a = th + Vector3(d * rng.randf_range(18.0, 24.0), 0, sd * rng.randf_range(2.0, 6.0))
				b = th + Vector3(d * rng.randf_range(7.0, 10.0), 0, sd * rng.randf_range(4.0, 8.0))
			"deep":
				a = th + Vector3(d * rng.randf_range(9.0, 13.0), 0, sd * rng.randf_range(3.0, 7.0))
				b = th + Vector3(d * rng.randf_range(24.0, 32.0), 0, sd * rng.randf_range(4.0, 9.0))
			"dump":
				a = th + Vector3(d * rng.randf_range(2.0, 5.0), 0, -sd * rng.randf_range(6.0, 8.0))
				b = th + Vector3(-d * rng.randf_range(3.0, 5.0), 0, -sd * rng.randf_range(3.0, 5.0))
			"strike":
				a = th + Vector3(d * rng.randf_range(-2.0, 2.0), 0, sd * rng.randf_range(7.0, 10.0))
				b = a + Vector3(d * rng.randf_range(14.0, 20.0), 0, 0)
			"lateral":
				var upfield := d * rng.randf_range(8.0, 12.0)
				a = th + Vector3(upfield, 0, sd * rng.randf_range(8.0, 11.0))
				b = th + Vector3(upfield, 0, -sd * rng.randf_range(2.0, 5.0))
		a = _cut_in(a)
		b = _cut_in(b)
		if a.distance_to(b) >= 6.0 or attempt == 5:
			tp_cut = {"kind": kind, "stage": "set", "from": a, "to": b, "t": 5.0}
			if kind in ["in", "deep"] and rng.randf() < CUT_DOUBLE:
				tp_cut["sell"] = _cut_in(a - (b - a).normalized() * rng.randf_range(CUT_SELL[0], CUT_SELL[1]))
			p.cut_n += 1
			if p.pos.distance_to(a) < 2.0:
				tp_cut["run"] = 0.0
				tp_cut.stage = "read"
				tp_cut.t = CUT_READ
			return

func _tp_clear(p: PlayerState) -> void:
	var th := holder.pos if holder != null else tp_spot
	var lane := Vector3(p.pos.x - th.x, 0, p.pos.z - th.z)
	var across := Vector3(-lane.z, 0, lane.x).normalized() if lane.length() > 0.5 else Vector3(0, 0, 1)
	if across.z * p.pos.z > 0.0:
		across = -across
	tp_cut.stage = "clear"
	tp_cut["clear"] = _cut_in(p.pos + across * rng.randf_range(CUT_CLEAR[0], CUT_CLEAR[1]))
	tp_cut.t = CLEAR_MAX

func planting(p: PlayerState) -> bool:
	if not p.legs.is_empty() and p.legs[0].get("plant", false):
		return true
	return (practice == "throw" or practice == "defence_drill") and p.team == offence and p != holder \
			and not tp_cut.is_empty() and tp_cut.stage == "plant"


func _cut_in(v: Vector3) -> Vector3:
	return Vector3(clampf(v.x, -Field.pitch_l + 4.5, Field.pitch_l - 4.5), 0, clampf(v.z, -Field.pitch_w + 2.5, Field.pitch_w - 2.5))

var fake_throw := ""


func user_fake_throw(kind: String, low := false) -> bool:
	if phase != Phase.HOLD or offence != acting_team() or holder == null or windup_left > 0.0 or faking > 0.0 \
			or ai_holds():
		return false
	var d: int = dir[offence]
	var right := Vector3(d, 0, 0).cross(Vector3.UP)
	match kind:
		"forehand":
			_fake("pivot", holder.hand(), low)
		"backhand":
			_fake("pivot", -holder.hand(), low)
		"hammer":
			_fake("over", 0.0)
		"dump":
			var dump := _dump_spot(holder.pos, d)
			_fake("dump", signf((dump - holder.pos).dot(right)))
		_:
			return false
	fake_throw = kind
	return true

func user_fake_away(low := false) -> bool:
	if phase != Phase.HOLD or offence != acting_team() or holder == null or windup_left > 0.0 or faking > 0.0 \
			or ai_holds():
		return false
	var right := Vector3(dir[offence], 0, 0).cross(Vector3.UP)
	var looking := signf((human_aim - holder.pos).dot(right)) if human_aiming else 0.0
	_fake("pivot", -looking if looking != 0.0 else (1.0 if fakes % 2 == 0 else -1.0), low)
	fake_throw = ""
	return true

const CONTACT := 0.6
const CALL_WINDOW := 2.0
const CALL_AI_AFTER := 0.6
const CALL_THINK := 1.2
const CALL_ANSWER := 6.0
const CALL_CLEAR := 0.45
var calls_on := true
var scripted := false
var cannot_catch: Array = []
var pop := {}


func start_pop(to: Vector3, time: float, by: PlayerState) -> void:
	pop = {"from": disc.pos, "to": to, "time": time, "t": 0.0, "by": by}
	disc.normal = Vector3.UP


func _pop_step(dt: float) -> bool:
	pop.t += dt
	var f := clampf(float(pop.t) / float(pop.time), 0.0, 1.0)
	var a: Vector3 = pop.from
	var b: Vector3 = pop.to
	var h := 9.8 * float(pop.time) * float(pop.time) / 8.0
	var was := disc.pos
	disc.pos = a.lerp(b, f) + Vector3(0, 4.0 * h * f * (1.0 - f), 0)
	disc.vel = (disc.pos - was) / maxf(dt, 1e-4)
	disc.time += dt
	if f >= 1.0:
		var by: PlayerState = pop.by
		pop = {}
		_caught(by, "")
		return true
	return false
var callable := {}
var call := {}
var calls_made := 0

func _contact(fouled: PlayerState, by: PlayerState) -> void:
	if not calls_on or practice != "" or fouled == null or by == null or is_pull:
		return
	if Vector2(fouled.pos.x - by.pos.x, fouled.pos.z - by.pos.z).length() > CONTACT:
		return
	var from := thrower.pos if thrower != null else fouled.pos
	if release != null and release.state != null:
		from = Vector3(release.state.pos.x, 0, release.state.pos.z)
	callable = {"kind": "foul", "team": fouled.team, "fouled": fouled, "by": by, "thrower": thrower,
			"from": from, "spot": Vector3(fouled.pos.x, 0, fouled.pos.z), "snap": stats.duplicate(true),
			"until": clock + CALL_WINDOW, "ai_at": clock + CALL_AI_AFTER,
			"d": Vector2(fouled.pos.x - by.pos.x, fouled.pos.z - by.pos.z).length()}

func pick_possible() -> bool:
	var me := human
	if me == null or me.team != acting_team() or offence == acting_team() or pick_left > 0.0:
		return false
	for tt in 2:
		for q: PlayerState in teams[tt]:
			if q != me and q != me.mark and not q.benched and q.pos.distance_to(me.pos) < PICK_NEAR:
				return true
	return false

func human_call() -> String:
	var t := acting_team()
	if t < 0 or not call.is_empty():
		return ""
	if not callable.is_empty() and callable.team == t and clock <= float(callable.until):
		_make_call(t)
		return "foul"
	if pick_possible():
		return "pick" if call_pick(t) else ""
	return ""

func human_can_call() -> String:
	var t := acting_team()
	if t < 0 or not call.is_empty():
		return ""
	if not callable.is_empty() and callable.team == t and clock <= float(callable.until):
		return "Foul!"
	if pick_possible():
		return "Pick!"
	return ""


func _make_call(t: int) -> void:
	call = callable.duplicate()
	callable = {}
	call["caller"] = t
	call["answer_at"] = clock + CALL_THINK
	call["asked"] = clock
	calls_made += 1
	stats["calls"] = stats.get("calls", 0) + 1
	var f: PlayerState = call.fouled
	var by: PlayerState = call.by
	say("%s #%d: Foul! (on %s #%d) Play stops" % [names[f.team], f.number, names[by.team], by.number])
	for tt in 2:
		for q: PlayerState in teams[tt]:
			q.vel = Vector3.ZERO
			q.steer = Vector3.ZERO
	disc.vel = Vector3.ZERO
	_dive_end()

func human_answers() -> bool:
	return not call.is_empty() and acting_team() >= 0 and int(call.caller) != acting_team()

func _human_answers_any() -> bool:
	return not call.is_empty() and is_human(1 - int(call.caller))


func answer_call(accept: bool) -> bool:
	if not human_answers():
		return false
	_settle(accept, "")
	return true

func retract_call() -> bool:
	if call.is_empty() or acting_team() < 0 or int(call.caller) != acting_team():
		return false
	var f: PlayerState = call.fouled
	say("#%d retracts the call: the turnover stands" % f.number)
	stats["calls_retracted"] = stats.get("calls_retracted", 0) + 1
	call = {}
	return true

func _ai_accepts() -> bool:
	var by: PlayerState = call.by
	return float(call.d) <= CALL_CLEAR and by.inner.nerves < Inner.BLEND_AT


func _settle(accept: bool, why: String) -> void:
	var f: PlayerState = call.fouled
	var th: PlayerState = call.thrower
	var snap: Dictionary = call.snap
	stats = snap.duplicate(true)
	stats["calls"] = snap.get("calls", 0) + 1
	var key := "calls_accepted" if accept else "calls_contested"
	stats[key] = snap.get(key, 0) + 1
	_calls_over()
	dead = {}
	offence = f.team
	var spot: Vector3 = call.spot
	if accept or th == null:
		say("No contest%s: #%d's disc where she was fouled" % [why, f.number])
		f.pos = spot
		disc.pos = spot + Vector3(0, 1.0, 0)
		call = {}
		_take(f)
	else:
		say("Contested%s: the disc goes back to #%d" % [why, th.number])
		th.pos = call.from
		disc.pos = th.pos + Vector3(0, 1.0, 0)
		call = {}
		_take(th)
	_pick_human()

func _calls_step() -> void:
	if not callable.is_empty():
		if clock > float(callable.until):
			callable = {}
		elif not is_human(int(callable.team)) and clock >= float(callable.ai_at):
			_make_call(int(callable.team))
	if call.is_empty():
		return
	if _human_answers_any():
		if clock >= float(call.asked) + CALL_ANSWER:
			_settle(_ai_accepts(), " (your player answers)")
	elif clock >= float(call.answer_at):
		_settle(_ai_accepts(), "")

func practice_hint() -> String:
	if practice != "" or human_team < 0 or phase not in [Phase.HOLD, Phase.FLIGHT]:
		return ""
	var t := human_team
	if offence == t:
		var mine := pick_of(t)
		if mine != null and mine != holder:
			if defence[1 - t] == "zone":
				return "Against the zone (Against the cup): find the hole behind the cup, pop into it as the swing goes"
			return "Three cuts (Cuts): deep, plant, under to the open side, plant, across to the break side, then clear"
		if holder != null and holder.team == t and not ai_holds():
			if defence[1 - t] == "zone":
				return "Against the zone (Swings): dump, swing, and look downfield the moment the swing is caught"
			return "Read the cut (Cuts): throw the leg her defender has not taken"
		return ""
	var me := human
	if me == null or me.benched:
		return ""
	if defence[t] == "zone":
		return "The cup (In the cup): move as one, keep it off the popper behind you"
	if me == _marker():
		return "Marking (Mark): a step off, on the force side; stop the break, give the open side"
	if front_stack(me) and front_k(t) > 0.0:
		return "Front her (Defence 1): she has been coming back under; take that away"
	if deep_by[t] == me:
		return "Deep defence: as far off her as you dare, still make the play when it goes up"
	return "Walking, defence: keep her and the thrower both in sight"


func call_prompt() -> String:
	if not call.is_empty():
		var f: PlayerState = call.fouled
		var by: PlayerState = call.by
		if two_players():
			return "%s #%d calls a foul on #%d.   %s, A: no contest   B: contest  (%s, B: retract)" % [names[f.team],
					f.number, by.number, names[by.team], names[f.team]]
		if human_answers():
			return "%s #%d calls a foul on #%d.   A: no contest   B: contest" % [names[f.team], f.number, by.number]
		if human_team >= 0 and int(call.caller) == human_team:
			return "You call a foul on %s #%d: waiting for their answer.   B: retract" % [names[by.team], by.number]
		return "%s #%d calls a foul on #%d" % [names[f.team], f.number, by.number]
	return ""

const BREATH := 6.0
const BREATH_IN := 2.5
const BREATH_KEEP := 0.6
const BREATHS := 3
const BENCH_NUMBERS := [[1, 3, 8, 11, 15, 19, 27], [6, 10, 13, 20, 22, 33, 50]]
const LINE_KINDS := [["quick", "stamina", "shifty", "shuttle", "leaper", "stamina", "quick"],
		["shuttle", "quick", "leaper", "stamina", "shifty", "quick", "stamina"]]
var huddles := false
var huddle_open := false
var breath_time := 0.0
var breaths_done := 0
var pull_aiming := false
var pull_spot := Vector3.INF
var lines: Array = [[], []]
var line_on := [0, 0]
var line_changes := 0


func _make_lines() -> void:
	for t in 2:
		var first: Array = []
		for p: PlayerState in teams[t]:
			var mult: float = PlayerState.TRAITS.get(p.kind, PlayerState.TRAITS[""])[4]
			first.append({"number": p.number, "speed": p.speed / mult, "kind": p.kind, "inner": p.inner})
		var second: Array = []
		for i in PLAYERS:
			second.append({"number": BENCH_NUMBERS[t][i], "speed": PlayerState.SPRINT * rng.randf_range(0.93, 1.0),
					"kind": LINE_KINDS[t][i], "inner": Inner.new(rng)})
		lines[t] = [first, second]

func put_line(t: int, k: int) -> void:
	if lines[t].is_empty():
		_make_lines()
	k = posmod(k, lines[t].size())
	if k == line_on[t]:
		return
	var out: Array = lines[t][line_on[t]]
	var keep := own_of(t)
	for i in PLAYERS:
		if teams[t][i] != keep:
			out[i].inner = teams[t][i].inner
	var into: Array = lines[t][k]
	for i in PLAYERS:
		var p: PlayerState = teams[t][i]
		if p == keep:
			continue
		p.number = into[i].number
		p.speed = into[i].speed
		p.set_kind(into[i].kind)
		p.inner = into[i].inner
	line_on[t] = k
	line_changes += 1
	_own_slot_ident(t)
	say("%s: line %d on (%s)" % [names[t], k + 1, ", ".join(teams[t].map(func(q: PlayerState) -> String: return "#%d" % q.number))])

func bench_numbers(t: int) -> Array:
	if lines[t].is_empty():
		return BENCH_NUMBERS[t]
	var other: Array = lines[t][(line_on[t] + 1) % lines[t].size()]
	return other.map(func(e: Dictionary) -> int: return e.number)


func huddle_line(step_by: int) -> void:
	if multi():
		return
	if huddle_open and not pickup:
		put_line(acting_team(), line_on[acting_team()] + step_by)

func huddle_choose(button: String) -> String:
	if not huddle_open:
		return ""
	var t := acting_team()
	if offence == t:
		var kind := "horizontal" if button == "Y" else "vertical"
		call_play(t, kind)
		return kind
	var dk := "zone" if button == "Y" else "person"
	defence[t] = dk
	defence_call[t] = ""
	say("%s: %s this point" % [names[t], "a zone" if dk == "zone" else "person to person"])
	return dk

func breathe(dt: float) -> void:
	if not huddle_open or breaths_done >= BREATHS:
		return
	breath_time += dt
	if breath_time >= BREATH * (breaths_done + 1):
		breaths_done += 1
		for q: PlayerState in teams[acting_team()]:
			q.inner.nerves *= BREATH_KEEP
		say("%s breathe together (%d)" % [names[acting_team()], breaths_done])

func breath_phase() -> float:
	var t := fmod(breath_time, BREATH)
	return t / BREATH_IN if t < BREATH_IN else 1.0 - (t - BREATH_IN) / (BREATH - BREATH_IN)

var huddle_in: Array[bool] = [false, false]
func huddle_ready() -> bool:
	if not huddle_open:
		return false
	if two_players():
		huddle_in[acting_team()] = true
		if not (huddle_in[0] and huddle_in[1]):
			say("%s ready: waiting for %s" % [names[acting_team()], names[1 - acting_team()]])
			return true
	huddle_in = [false, false] as Array[bool]
	huddle_open = false
	phase_time = 0.0
	if multi():
		if _hum.has(teams[pulling_team()][3]):
			_open_pull_menu()
	elif is_human(pulling_team()) and (not own_on() or (own_slot == 3 and own_of(pulling_team()) != null)):
		_open_pull_menu()
	return true

const PULL_AIM := [20.0, 48.0]
func pull_clamp(spot: Vector3) -> Vector3:
	var d: int = dir[pulling_team()]
	var near := (PULL_AIM[0] - Field.pitch_goal) if DiscFlight.rigid else Field.pitch_goal - 24.0
	var far := (PULL_AIM[1] - Field.pitch_goal) if DiscFlight.rigid else Field.pitch_goal - 6.0
	if Field.small_pitch():
		near = 0.0
		far = Field.pitch_goal - 1.0
	return Vector3(d * clampf(spot.x * d, near, far), 0.0, clampf(spot.z, -Field.pitch_w + 3.0, Field.pitch_w - 3.0))

func user_pull(spot: Vector3 = Vector3.INF) -> bool:
	if not pull_aiming or phase != Phase.LINE_UP:
		return false
	if pull_self and spot != Vector3.INF:
		pull_spot = pull_clamp(spot)
	pull_aimed = pull_spot if pull_self else Vector3.INF
	pull_aiming = false
	pull_spot = Vector3.INF
	pull_pref = pull_style
	_set_pull(pull_style)
	pull_job = {}
	say("%s: %s" % [names[pulling_team()], String(PULL_STYLE_NAMES[pull_style]).to_lower()])
	_pull_preview_drop()
	clear_preview()
	phase_time = PULL_AT - pull_windup() - PULL_RUN_T
	return true

var human_stance := ""

func no_break_on() -> bool:
	if no_break[1 - offence]:
		return true
	return false

func cycle_human(step: int) -> PlayerState:
	if multi():
		return seat_switch(cur_seat, step) if offence != acting_team() else null
	var t := acting_team()
	if t < 0 or offence == t:
		return null
	var at := Vector3(disc.pos.x, 0, disc.pos.z)
	var ds: Array = teams[t].filter(func(q: PlayerState) -> bool: return not q.benched)
	if ds.is_empty():
		return null
	ds.sort_custom(func(a: PlayerState, b: PlayerState) -> bool: return a.pos.distance_to(at) < b.pos.distance_to(at))
	var i := ds.find(human)
	var p: PlayerState = ds[posmod(i + step, ds.size())] if i >= 0 else ds[0]
	switch_to(p)
	human_kept = p != _marker()
	return p

func back_on_mark() -> bool:
	if acting_team() < 0 or offence == acting_team():
		return false
	human_kept = false
	_pick_human()
	return human != null

func human_to_nearest() -> bool:
	if acting_team() < 0 or offence == acting_team():
		return false
	var p := _nearest(acting_team(), disc.pos, null)
	if p == null:
		return false
	switch_to(p)
	human_kept = true
	return true

const PICKUP_ON := 5
const G4_ON := 4
const G4_SLOTS := ["f", "m", "f", "m"]
const G4_PITCH := [15.0, 9.0, 9.0]
var pickup_on := PICKUP_ON
var pickup_slots: Array = PICKUP_SLOTS
var small_game := false
const PICKUP_SQUAD := [4, 3]
const PICKUP_SLOTS := ["f", "m", "f", "m", "f"]
const PICKUP_STAKES := 0.3
const PICKUP_TO := 5
const PICKUP_KINDS := ["quick", "stamina", "shifty", "shuttle", "leaper"]
const PICKUP_HEIGHT := {"f": [1.645, 0.065, 1.50, 1.82], "m": [1.78, 0.07, 1.62, 1.98]}
const MEN_THROW := 1.15
const MEN_JUMP := 0.1
const MEN_DROPS := 1.5
const LEFTY_SHARE_POP := 0.106
const PICKUP_ZONE := ["deep", "middle", "cup", "cup", "cup"]
const TALL := 1.83
const TALL_DEEP := 0.65
const TALL_CUP := 0.75
const SPIRIT_RADIUS := 4.5
const SPIRIT_STRIDE := 1.5
var pickup := false
var squads: Array = [[], []]
var squad_on: Array = [[], []]
var pickup_changes := 0
var flip := {}
var pickup_tip := ""
var _pk_last := {}
var spirit_open := false
var spirit_lines: Array = []
var _match_saved := {}

func start_pickup(small: bool = false) -> void:
	var side := human_team
	var side2 := human_team2
	start_practice("")
	small_game = small
	pickup_on = G4_ON if small else PICKUP_ON
	pickup_slots = G4_SLOTS if small else PICKUP_SLOTS
	if small:
		Field.set_pitch(G4_PITCH[0], G4_PITCH[1], G4_PITCH[2])
	human_team = side
	human_team2 = side2
	if not pickup:
		var keep: Array = [[], []]
		for t in 2:
			for p: PlayerState in teams[t]:
				var mult: float = PlayerState.TRAITS.get(p.kind, PlayerState.TRAITS[""])[4]
				keep[t].append({"number": p.number, "speed": p.speed / mult, "kind": p.kind, "inner": p.inner,
						"gender": p.gender, "look": p.look, "ethnicity": p.ethnicity, "height": p.height,
						"lefty": p.lefty, "throw_k": p.throw_k, "drop_k": p.drop_k})
		_match_saved = {"teams": keep, "names": names.duplicate(), "stakes": stakes, "defence": defence.duplicate()}
	pickup = true
	names = ["Lights", "Darks"] as Array[String]
	stakes = PICKUP_STAKES
	defence = ["person", "person"] as Array[String]
	defence_call = ["", ""] as Array[String]
	score = [0, 0] as Array[int]
	help_used = {}
	var ends := 1 if rng.randf() < 0.5 else -1
	dir = [ends, -ends] as Array[int]
	spirit_open = false
	spirit_lines = []
	flip = {}
	_make_squads()
	for t in 2:
		for i in PLAYERS:
			var q: PlayerState = teams[t][i]
			q.benched = i >= pickup_on
			if q.benched:
				q.pos = Vector3(-30.0 + 4.0 * i, 0, (Field.HALF_W + 40.0) * (1.0 if t == 0 else -1.0))
				q.goal = q.pos
				q.vel = Vector3.ZERO
	for t in 2:
		_pickup_line(t)
	pickup_changes += 1
	_pk_last = stats.duplicate()
	var receive := rng.randi() % 2
	start_point(1 - receive)
	say("Pickup: the %s receive, the %s pull (chosen at random)" % [names[receive], names[1 - receive]])

func end_pickup() -> void:
	if not pickup:
		return
	pickup = false
	spirit_open = false
	flip = {}
	small_game = false
	pickup_on = PICKUP_ON
	pickup_slots = PICKUP_SLOTS
	Field.clear_pitch()
	for t in 2:
		for q: PlayerState in teams[t]:
			q.benched = false
	names = _match_saved.names
	stakes = _match_saved.stakes
	defence = _match_saved.defence
	for t in 2:
		for i in PLAYERS:
			var e: Dictionary = _match_saved.teams[t][i]
			var p: PlayerState = teams[t][i]
			p.number = e.number
			p.speed = e.speed
			p.set_kind(e.kind)
			p.inner = e.inner
			p.gender = e.gender
			p.look = e.look
			p.ethnicity = e.ethnicity
			p.height = e.height
			p.lefty = e.lefty
			p.throw_k = e.throw_k
			p.drop_k = e.drop_k
	pickup_changes += 1


func _make_squads() -> void:
	for t in 2:
		squads[t] = []
		var n := 1
		for g in 2:
			for k in PICKUP_SQUAD[g]:
				var gender := "f" if g == 0 else "m"
				var group := Rosters.pickup_group(rng)
				var hh: Array = PICKUP_HEIGHT[gender]
				squads[t].append({"number": n, "gender": gender, "group": group,
						"look": Rosters.pickup_look(group, gender, rng), "style": rng.randi() % 997,
						"speed": PlayerState.SPRINT * rng.randf_range(0.93, 1.0),
						"kind": PICKUP_KINDS[(n + 2 * t) % PICKUP_KINDS.size()], "inner": Inner.new(rng),
						"points": 0, "sat": 0,
						"height": clampf(rng.randfn(hh[0], hh[1]), hh[2], hh[3]),
						"lefty": rng.randf() < LEFTY_SHARE_POP})
				n += 1
		squad_on[t] = []


func _pickup_apply(t: int, i: int, k: int) -> void:
	var e: Dictionary = squads[t][k]
	var p: PlayerState = teams[t][i]
	p.number = e.number
	p.speed = e.speed
	p.set_kind(e.kind)
	p.inner = e.inner
	p.gender = e.gender
	p.look = e.look
	p.ethnicity = e.group
	p.height = e.height
	p.lefty = e.lefty
	var man: bool = e.gender == "m"
	p.throw_k = MEN_THROW if man else 1.0
	p.drop_k = MEN_DROPS if man else 1.0
	if man:
		p.jump_h += MEN_JUMP

func pickup_bench(t: int) -> Array:
	var out: Array = []
	for k in squads[t].size():
		if not k in squad_on[t]:
			out.append(squads[t][k])
	return out

func _pickup_rotate() -> void:
	for t in 2:
		for k in squads[t].size():
			if k in squad_on[t]:
				squads[t][k].points += 1
			else:
				squads[t][k].sat += 1
		var before: Array = squad_on[t].duplicate()
		_pickup_line(t)
		var came: Array = []
		var went: Array = []
		for k in squad_on[t]:
			if not k in before:
				came.append("#%d" % squads[t][k].number)
		for k in before:
			if not k in squad_on[t]:
				went.append("#%d" % squads[t][k].number)
		if not came.is_empty():
			say("%s: %s on for %s" % [names[t], ", ".join(came), ", ".join(went)])
	pickup_changes += 1

func _pickup_line(t: int) -> void:
	var slots: Array = pickup_slots
	var need := {"f": slots.count("f"), "m": slots.count("m")}
	var chosen := {}
	var keep := {}
	for i in slots.size():
		if i < squad_on[t].size() and int(squad_on[t][i]) >= 0 \
				and ((multi() and _hum.has(teams[t][i])) or (not multi() and own_on() and is_human(t) and i == own_slot)):
			var kk: int = squad_on[t][i]
			keep[kk] = i
			chosen[kk] = true
			need[squads[t][kk].gender] = maxi(0, int(need[squads[t][kk].gender]) - 1)
	for g in ["f", "m"]:
		var cand: Array = []
		for k in squads[t].size():
			if squads[t][k].gender == g and not keep.has(k):
				cand.append(k)
		cand.sort_custom(func(a: int, b: int) -> bool: return (squads[t][a].sat > squads[t][b].sat
				or (squads[t][a].sat == squads[t][b].sat and (squads[t][a].points < squads[t][b].points
				or (squads[t][a].points == squads[t][b].points and a < b)))))
		for j in mini(need[g], cand.size()):
			chosen[cand[j]] = true
	var old: Array = squad_on[t]
	var on: Array = []
	on.resize(slots.size())
	on.fill(-1)
	var placed := {}
	for i in slots.size():
		if i < old.size() and chosen.has(old[i]) and squads[t][old[i]].gender == slots[i]:
			on[i] = old[i]
			placed[old[i]] = true
	for i in slots.size():
		if on[i] >= 0:
			continue
		for k in chosen:
			if not placed.has(k) and squads[t][k].gender == slots[i]:
				on[i] = k
				placed[k] = true
				break
	for i in slots.size():
		if i < old.size() and old[i] >= 0 and old[i] != on[i]:
			squads[t][old[i]].inner = teams[t][i].inner
	for k in squads[t].size():
		if k in on and not k in old:
			squads[t][k].sat = 0
		elif not k in on and k in old:
			squads[t][k].points = 0
	squad_on[t] = on
	for i in slots.size():
		if i >= old.size() or old[i] != on[i]:
			_pickup_apply(t, i, on[i])

func _pickup_zone_roles(t: int) -> void:
	var on: Array = []
	for q: PlayerState in teams[t]:
		q.zone_role = ""
		if not q.benched:
			on.append(q)
	if on.is_empty():
		return
	for i in range(on.size() - 1, 0, -1):
		var j := rng.randi_range(0, i)
		var tmp: PlayerState = on[i]
		on[i] = on[j]
		on[j] = tmp
	var tall: Array = on.filter(func(q: PlayerState) -> bool: return q.gender == "m" and q.height >= TALL)
	tall.sort_custom(func(a: PlayerState, b: PlayerState) -> bool: return a.height > b.height)
	var roles := {}
	if not tall.is_empty() and rng.randf() < TALL_DEEP:
		roles[tall[0]] = "deep"
	var cups := 0
	for q: PlayerState in tall:
		if not roles.has(q) and cups < 3 and rng.randf() < TALL_CUP:
			roles[q] = "cup"
			cups += 1
	var left: Array = PICKUP_ZONE.duplicate()
	for q in roles:
		left.erase(roles[q])
	for q: PlayerState in on:
		if not roles.has(q) and not left.is_empty():
			roles[q] = left.pop_front()
	for q: PlayerState in on:
		q.zone_role = roles.get(q, "cup")

func _spirit_start() -> void:
	spirit_open = true
	var w := 0 if score[0] > score[1] else 1
	spirit_lines = ["%s win %d-%d. Good game, everyone." % [names[w], score[w], score[1 - w]]]
	if human != null:
		human.steer = Vector3.ZERO
	for t in 2:
		for i in PLAYERS:
			var p: PlayerState = teams[t][i]
			if p.benched:
				continue
			var at := spirit_spot(t, i)
			p.pos = at + at.normalized() * SPIRIT_STRIDE
			p.vel = Vector3.ZERO
			p.goal = at
	disc.pos = Vector3(0.0, 0.02, 0.0)
	disc.vel = Vector3.ZERO

func spirit_spot(t: int, i: int) -> Vector3:
	var a := TAU * float(i * 2 + t) / float((pickup_on if pickup else PLAYERS) * 2)
	return Vector3(cos(a), 0.0, sin(a)) * SPIRIT_RADIUS


func _spirit_walk(dt: float) -> void:
	for t in 2:
		for i in PLAYERS:
			var p: PlayerState = teams[t][i]
			if p.benched:
				continue
			p.steer = Vector3.ZERO
			p.goal = spirit_spot(t, i)
			p.jog = false
			p.move(dt)

func game_to() -> int:
	return PICKUP_TO if pickup else GAME_TO

func late_from() -> int:
	var to := game_to()
	return to - maxi(1, roundi(4.0 * to / GAME_TO))

const TIPS := {
	"drop": ["Two hands on anything you can reach: clap it between your palms.",
			"Watch the disc all the way into your hands before you look upfield."],
	"stall": ["At stall six, look for the dump: a reset beats a forced throw.",
			"Pivot early: the throw is easier from a step out past the mark."],
	"turnover": ["Turnovers happen. Find your player fast and the next one is ours.",
			"Short and sure beats long and lucky: take the open pass."],
	"scored": ["Nice point! Same again: spread wide and keep the lanes open.",
			"That was the dump working. Keep looking back to the handlers."],
	"conceded": ["Shake it off. Run the pull down hard and stay goal side of your player.",
			"Talk on defence: call the switches and 'up!' when it goes deep."],
	"pulling": ["On the mark, take the side the force says: the rest of us take the other.",
			"Watch her hips, not the disc: the hips tell you where it goes.",
			"Run down on the pull together: no one ahead, no gaps."],
	"receiving": ["Cut to open space, away from your defender: slow, then go.",
			"After a cut, clear out of the lane: the space you leave is the next pass.",
			"The dump is always there: when nothing is open upfield, look back."],
}


func _pickup_tip(puller: int) -> String:
	var t := human_team
	var d := func(k: String) -> int: return int(stats.get(k, 0)) - int(_pk_last.get(k, 0))
	var kind := ""
	if score[0] + score[1] > 0:
		if d.call("t%d_dropped" % t) + d.call("t%d_drop" % t) > 0:
			kind = "drop"
		elif d.call("t%d_stall" % t) > 0:
			kind = "stall"
		elif d.call("t_team%d" % t) > 0 and rng.randf() < 0.6:
			kind = "turnover"
		elif rng.randf() < 0.5:
			kind = "scored" if puller == t else "conceded"
	if kind == "":
		kind = "pulling" if puller == t else "receiving"
	var mates: Array = teams[t].filter(func(q: PlayerState) -> bool: return q != human and not q.benched)
	var who: PlayerState = mates[rng.randi_range(0, mates.size() - 1)]
	var pool: Array = TIPS[kind]
	return "#%d: \"%s\"" % [who.number, pool[rng.randi_range(0, pool.size() - 1)]]

func call_explain() -> String:
	if not pickup:
		return ""
	if not call.is_empty():
		return "A foul: a defender's body hit the receiver as the disc came. No contest: she has it where it was. Contest: it goes back to the thrower."
	var can := human_can_call()
	if can == "Foul!":
		return "Hit as the disc arrived? Call it: play stops and the other side answers (it's on your honour)."
	if can == "Pick!":
		return "Someone blocked your way to your player: call it, play stops while you catch up."
	return ""

var tp_preview := false
var preview_path := PackedVector3Array()
var previews := 0

func clear_preview() -> void:
	if not preview_path.is_empty():
		preview_path = PackedVector3Array()
		previews += 1


func set_tp_preview(on: bool) -> bool:
	if practice != "throw" or not tp_basket() or tp_preview == on:
		return false
	tp_preview = on
	preview_path = PackedVector3Array()
	last_preview = []
	previews += 1
	say("Preview: throws show their flight (G or L3 again: throw it)" if on else "Throwing for real")
	return true

var last_preview: Array = []
func preview_again() -> bool:
	if not tp_preview:
		return set_tp_preview(true)
	if last_preview.is_empty():
		return set_tp_preview(false)
	var asked: Array = last_preview
	set_tp_preview(false)
	var o: Dictionary = (asked[2] as Dictionary).duplicate()
	o.erase("preview")
	return user_throw_opts(asked[0], asked[1], o)

const TTB_NEXT := 2.5
var ttb := false
var ttb_device := "pad"
var ttb_rows: Array = []
var ttb_todo: Array = []
var ttb_changes := 0
var ttb_last := ""
var ttb_rounds := 0
var ttb_next_in := 0.0
var ttb_tries := 0
var ttb_done := false

const TTB_BASIC := ["fh", "bh", "fh_low", "bh_low", "fh_anhyzer_hook", "bh_anhyzer_hook"]
var ttb_advanced := false


func start_ttb(advanced: bool = false) -> void:
	start_practice("throw", 1)
	ttb = true
	ttb_advanced = advanced
	set_wind(0.0, 0.0)
	gust = 0.0
	pr_windy = false
	pr_wait_start = false
	ttb_done = false
	ttb_tries = 0
	ttb_rounds = 0
	_ttb_new()
	say("The throw bundle%s: every throw to the basket in blue, in still air; make each one's command until none is left"
			% ("" if advanced else ": the backhand, the forehand, the hammer"))
	pr_intro = "Every throw to the basket in blue: make each one's command once. Scored on the presses it takes"

func _ttb_new() -> void:
	ttb_rows = []
	ttb_todo = []
	ttb_last = ""
	ttb_next_in = 0.0
	for i in ThrowBundle.ROWS.size():
		var r: Dictionary = ThrowBundle.ROWS[i]
		var n := ThrowBundle.samples(r).size()
		var paths: Array = []
		paths.resize(n)
		for k in n:
			paths[k] = PackedVector3Array()
			if ttb_advanced or r.id in TTB_BASIC:
				ttb_todo.append([i, k])
		var done: Array = []
		done.resize(ThrowBundle.slices(r))
		done.fill(false)
		ttb_rows.append({"paths": paths, "done": done})
	ttb_changes += 1

var _ttb_task := -1
var _ttb_lock := Mutex.new()
var _ttb_out: Array = []
var _ttb_cancel := false


func ttb_work(dt: float = 0.0, threaded: bool = true) -> void:
	if not ttb:
		return
	if _ttb_task >= 0 and WorkerThreadPool.is_task_completed(_ttb_task):
		WorkerThreadPool.wait_for_task_completion(_ttb_task)
		_ttb_task = -1
	_ttb_drain()
	if ttb_next_in > 0.0:
		ttb_next_in -= dt
		if ttb_next_in <= 0.0 and _ttb_task < 0:
			_tp_reset()
			_ttb_new()
		return
	if holder == null or ttb_todo.is_empty():
		return
	if not threaded:
		_ttb_solve_all(ttb_todo.duplicate())
		_ttb_drain()
		return
	if _ttb_task < 0:
		_ttb_cancel = false
		_ttb_task = WorkerThreadPool.add_task(_ttb_solve_all.bind(ttb_todo.duplicate()))


func _ttb_solve_all(jobs: Array) -> void:
	var saved := [ThrowSolver.rounds, ThrowSolver.iters]
	ThrowSolver.rounds = AI_TTB_ROUNDS[0]
	ThrowSolver.iters = AI_TTB_ROUNDS[1]
	for job: Array in jobs:
		if _ttb_cancel:
			break
		var r: Dictionary = ThrowBundle.ROWS[job[0]]
		var p := _ttb_flight(r, ThrowBundle.samples(r)[job[1]])
		_ttb_lock.lock()
		_ttb_out.append([job[0], job[1], p])
		_ttb_lock.unlock()
	ThrowSolver.rounds = saved[0]
	ThrowSolver.iters = saved[1]


func _ttb_drain() -> void:
	_ttb_lock.lock()
	var got := _ttb_out
	_ttb_out = []
	_ttb_lock.unlock()
	for x: Array in got:
		if x[0] < ttb_rows.size():
			ttb_rows[x[0]].paths[x[1]] = x[2]
		ttb_todo.erase([x[0], x[1]])
	if not got.is_empty():
		ttb_changes += 1
		_ttb_check_all()

func ttb_stop() -> void:
	if _ttb_task >= 0:
		_ttb_cancel = true
		WorkerThreadPool.wait_for_task_completion(_ttb_task)
		_ttb_task = -1
	_ttb_lock.lock()
	_ttb_out = []
	_ttb_lock.unlock()


func ttb_ready() -> bool:
	return ttb and ttb_todo.is_empty() and _ttb_task < 0

func _ttb_flight(r: Dictionary, s: float) -> PackedVector3Array:
	var dist := Vector2(basket.x - holder.pos.x, basket.z - holder.pos.z).length()
	var ko := ThrowBundle.opts_for(r, s, side_throw(basket), dist)
	var rel := bundle_release(basket, ko[0], ko[1], true)
	var out := PackedVector3Array()
	if rel == null:
		return out
	for e in DiscFlight.simulate(rel.state, DT, 0.0, 12.0, wind):
		out.append(e[1])
		if _tp_in_basket(e[1]):
			return out
	return PackedVector3Array()

func bundle_release(target: Vector3, kind: String, opts: Dictionary, basket_lock: bool = false) -> ThrowSolver.Release:
	if holder == null:
		return null
	if opts.get("low", false) and kind in ["backhand", "forehand"]:
		kind = "low_" + kind
	var r := _user_release(holder.pos, target, kind, opts)
	if basket_lock and practice == "throw" and tp_basket():
		_into_basket(r)
	return r

func ttb_live(i: int) -> Array:
	var r: Dictionary = ThrowBundle.ROWS[i]
	var paths: Array = ttb_rows[i].paths
	var out: Array = []
	if not ThrowBundle.is_band(r):
		out.append(not (paths[0] as PackedVector3Array).is_empty())
		return out
	for k in ThrowBundle.SLICES:
		out.append(not (paths[k] as PackedVector3Array).is_empty() and not (paths[k + 1] as PackedVector3Array).is_empty())
	return out

func ttb_goal(i: int) -> bool:
	if not ttb_advanced and not ThrowBundle.ROWS[i].id in TTB_BASIC:
		return false
	if ThrowBundle.ROWS[i].id == "udbh" and not ThrowBundle.udbh_on:
		return false
	return ThrowBundle.made_with(ThrowBundle.ROWS[i], ttb_device) and ttb_live(i).has(true)

func ttb_count() -> Array:
	var goals := 0
	var cleared := 0
	for i in ttb_rows.size():
		if not ttb_goal(i):
			continue
		goals += 1
		if ttb_row_clear(i):
			cleared += 1
	return [cleared, goals]


func ttb_row_clear(i: int) -> bool:
	var live := ttb_live(i)
	for k in live.size():
		if live[k] and not ttb_rows[i].done[k]:
			return false
	return true

func ttb_credit(id: String, s: float) -> bool:
	if not ttb or id == "" or ttb_next_in > 0.0:
		return false
	var i := -1
	for j in ThrowBundle.ROWS.size():
		if ThrowBundle.ROWS[j].id == id:
			i = j
	if i < 0 or i >= ttb_rows.size():
		return false
	if ttb_last != id:
		ttb_last = id
		ttb_changes += 1
	var k := ThrowBundle.slice_of(ThrowBundle.ROWS[i], s)
	if ttb_rows[i].done[k]:
		return false
	ttb_rows[i].done[k] = true
	ttb_changes += 1
	_ttb_check_all()
	return ttb_live(i)[k]

func ttb_credit_range(id: String, s0: float, s1: float) -> bool:
	var i := -1
	for j in ThrowBundle.ROWS.size():
		if ThrowBundle.ROWS[j].id == id:
			i = j
	if i < 0:
		return false
	var r: Dictionary = ThrowBundle.ROWS[i]
	var a := ThrowBundle.slice_of(r, minf(s0, s1))
	var b := ThrowBundle.slice_of(r, maxf(s0, s1))
	var got := false
	for k in range(a, b + 1):
		got = ttb_credit(id, (k + 0.5) / float(ThrowBundle.SLICES) if ThrowBundle.is_band(r) else 0.0) or got
	return got

func _ttb_check_all() -> void:
	if ttb_next_in > 0.0 or not ttb_todo.is_empty():
		return
	var c := ttb_count()
	if c[1] > 0 and c[0] == c[1] and not ttb_done:
		ttb_rounds += 1
		var pts := 100.0 * float(c[1]) / maxf(float(ttb_tries), float(c[1]))
		pr_score.hits += 1
		pr_points.append(pts)
		var sc := session_score()
		var book: Dictionary = score_book.get("ttb", {"best": 0, "last": 0, "plays": 0})
		book["last"] = sc
		book["best"] = maxi(int(book.get("best", 0)), sc)
		book["plays"] = int(book.get("plays", 0)) + 1
		score_book["ttb"] = book
		pr_run["ttb"] = sc
		_skill("the throws' commands", pts >= 90.0)
		level_next = true
		ttb_done = true
		say("Every throw made: %d of %d in %d presses, %d of 100. Next play: a new basket" % [c[0], c[1], ttb_tries, int(round(pts))])

const HUCK_WINDUP := 1.6

const UNHURRIED := {"backhand": 0.9, "forehand": 0.3, "low_forehand": 0.66}
func windup_of(kind: String) -> float:
	if practice == "throw" and UNHURRIED.has(kind):
		return float(UNHURRIED[kind])
	return float(WINDUP.get(kind, 0.35))

const OVERHAND_WINDUP := [0.45, 0.62]
func windup_for(r: ThrowSolver.Release) -> float:
	if r.kind == "forehand" and r.bounce > 0.0 and not r.huck:
		return float(OVERHAND_WINDUP[1 if practice == "throw" else 0])
	if practice == "throw" and UNHURRIED.has(r.kind) and not r.huck:
		return float(UNHURRIED[r.kind])
	var w := float(WINDUP.get(r.kind, 0.35))
	if r.huck and r.kind == "forehand":
		w = FOREHAND_HUCK
	return w * HUCK_WINDUP if r.huck and r.kind in ["backhand", "forehand", "pull", "pull_forehand"] else w

const HUCK_LEN := Field.GOAL_LINE

func huck_length(target: Vector3) -> bool:
	return holder != null and Vector2(target.x - holder.pos.x, target.z - holder.pos.z).length() > HUCK_LEN


func _needs_huck(from: Vector3, target: Vector3, kind: String) -> bool:
	var r := ThrowSolver.solve(from, target, kind, false, false)
	return not r.reachable or r.speed > ThrowSolver.HUCK_OVER

const LOOK_HOLD := [0.45, 1.1]
const LOOK_STEP := [0.35, 0.9]
const LOOK_MIDDLE := 0.2
const FAKE_STEP := 1.0
const WINDUP_STEP := 0.6
const PIVOT_EASE := 6.0
const AI_FAKE_EVERY := [1.0, 2.2]
const AI_FAKES := 4
var look_left := 0.0
var pivot_follow := true
var look_to := Vector3.ZERO
var look_sign := 1.0
var ai_fakes := 0
var ai_fake_in := 1.5
var body_rng := RandomNumberGenerator.new()


func _holder_body(dt: float) -> void:
	if holder == null:
		return
	var d: int = dir[offence]
	var fwd := Vector3(d, 0, 0)
	var right := fwd.cross(Vector3.UP)
	var want := pivot
	if windup_left > 0.0 and pending != null:
		var side := signf(float(ThrowSolver.KINDS[pending.kind][4])) * holder.hand() if ThrowSolver.KINDS.has(pending.kind) else 0.0
		if pending.kind.begins_with("low_"):
			return
		want = right * side * WINDUP_STEP + fwd * 0.2
		pivot_follow = true
	elif faking > 0.0:
		pivot_follow = true
		match fake_kind:
			"huck":
				want = fwd * FAKE_STEP * 0.8
			"over":
				want = fwd * FAKE_STEP * 0.5
			_:
				want = right * fake_side * FAKE_STEP + fwd * (0.3 if fake_low else 0.15)
	elif is_human(offence) and human_aiming:
		pivot_follow = true
		return
	else:
		pivot_follow = false
		look_left -= dt
		if look_left <= 0.0:
			look_left = body_rng.randf_range(LOOK_HOLD[0], LOOK_HOLD[1])
			if body_rng.randf() < LOOK_MIDDLE:
				look_to = fwd * 0.15
			else:
				look_sign = -look_sign
				var step := body_rng.randf_range(LOOK_STEP[0], LOOK_STEP[1])
				look_to = right * look_sign * step + fwd * 0.15 * step
		want = look_to
	pivot = pivot.lerp(want, 1.0 - exp(-PIVOT_EASE * dt))

func _ai_look_fake() -> void:
	var m := _marker()
	if m == null or faking > 0.0 or ai_fakes >= AI_FAKES or ai_stall() >= FAKE_LATEST \
			or m.pos.distance_to(holder.pos) > COUNT_RANGE:
		return
	var prompted := _fake_prompted(DT)
	ai_fake_in -= DT
	if ai_fake_in > 0.0 and not prompted:
		return
	ai_fake_in = fake_gap(body_rng.randf())
	ai_fakes += 1
	var right := Vector3(dir[offence], 0, 0).cross(Vector3.UP)
	if prompted:
		var cs := signf((prompt_to.pos - holder.pos).dot(right))
		_fake("pivot", cs if cs != 0.0 else 1.0, body_rng.randf() < FAKE_LOW)
		prompt_to = null
		return
	var side := (m.pos - holder.pos).dot(right)
	_fake("pivot", -signf(side) if absf(side) > 0.1 else (1.0 if ai_fakes % 2 == 0 else -1.0), body_rng.randf() < FAKE_LOW)

const SPEEDS := [1.0, 0.75, 0.5, 0.25]
const WIND_MODES := ["none", "steady", "gusting"]
const WIND_MAXES := [2.0, 4.0, 6.0, 8.0, 10.0, 12.0]
const GUSTING := 0.5
var game_speed := 1.0
var game_speed_d := 1.0
var wind_mode := "none"
var wind_max := 6.0
const REALISMS := [0.0, 0.25, 0.5, 0.75, 1.0]
var realism := 0.0


func cycle_realism() -> float:
	var i := REALISMS.find(realism)
	realism = REALISMS[(i + 1) % REALISMS.size()]
	return realism

func wind_mode_now() -> String:
	return "gusting" if wind_mode == "none" and realism > 0.0 else wind_mode


func wind_max_now() -> float:
	return wind_max * realism if wind_mode == "none" and realism > 0.0 else wind_max

func speed_side() -> String:
	var on_d := (human_team >= 0 and offence != human_team) or (human_team2 >= 0 and offence != human_team2)
	var on_o := (human_team >= 0 and offence == human_team) or (human_team2 >= 0 and offence == human_team2)
	return "defence" if on_d and not on_o else "offence"

func speed_now() -> float:
	return game_speed_d if speed_side() == "defence" else game_speed


func set_speed_now(v: float) -> void:
	if speed_side() == "defence":
		game_speed_d = v
	else:
		game_speed = v

func cycle_speed() -> float:
	var i := SPEEDS.find(speed_now())
	set_speed_now(SPEEDS[(i + 1) % SPEEDS.size()])
	say("Speed on %s %d%%" % [speed_side(), int(round(speed_now() * 100.0))])
	return speed_now()

func cycle_speed_of(side: String) -> float:
	if side == "defence":
		game_speed_d = SPEEDS[(SPEEDS.find(game_speed_d) + 1) % SPEEDS.size()]
		return game_speed_d
	game_speed = SPEEDS[(SPEEDS.find(game_speed) + 1) % SPEEDS.size()]
	return game_speed

func time_scale() -> float:
	return maxf(speed_now() * (rep_speed if practice != "" else 1.0), realism)

func apply_wind_setting() -> void:
	if practice == "throw":
		return
	var top := wind_max_now()
	match wind_mode_now():
		"steady":
			set_wind(top, rng.randf_range(0.0, 360.0))
			gust = 0.0
		"gusting":
			set_wind(top / (1.0 + GUSTING), rng.randf_range(0.0, 360.0))
			gust = GUSTING
		_:
			set_wind(0.0, 0.0)
			gust = GUST

func wind_on() -> bool:
	if practice != "":
		return wind_base.length() > 0.1
	return wind_mode_now() != "none"

func no_lock() -> bool:
	return wind_on()

const TP_WIND_EARLY := 3.0
const PR_WIND := 4.0
const PR_CALM := 2
const PR_WIND_SHARE := 0.25
var pr_wind := false
var pr_plays := 0
var pr_windy := false

const PR_WINDS := ["none", "weak", "strong", "gusting"]
const PR_WIND_SPEED := {"none": 0.0, "weak": 3.0, "strong": 6.0, "gusting": 6.0}
const PR_WIND_GUST := {"none": 0.0, "weak": 0.0, "strong": 0.0, "gusting": 0.7}
var pr_wind_kind := "none"


func _pr_wind_roll() -> void:
	var w: float = PR_WIND_SPEED.get(pr_wind_kind, 0.0)
	pr_windy = w > 0.0
	set_wind(w, rng.randf_range(0.0, 360.0) if pr_windy else 0.0)
	gust = float(PR_WIND_GUST.get(pr_wind_kind, 0.0))
