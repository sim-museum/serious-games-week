# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

class_name Gamepad
extends RefCounted

const DEADZONE := 0.2
const AIM_SPEED := 22.0
const AIM_START := 12.0
const AIM_MAX := 45.0

const THROWS := {JOY_BUTTON_DPAD_RIGHT: "forehand", JOY_BUTTON_DPAD_LEFT: "backhand", JOY_BUTTON_DPAD_UP: "hammer",
		JOY_BUTTON_DPAD_DOWN: "dump"}
const FLOAT_Y := 0.6
const TRIGGER_ON := 0.5
const TRIGGER_FEEL := 0.12
const TOUCH_TOP := 0.4
const SNAP_PUSH := 0.45
const SNAP_CONE := 0.5
const MENU_STEP := 0.25
const CALLS_TIME := 4.0
const BACK_HOLD := 0.4

const NOT_PADS := ["extreme 3d", "joystick", "throttle", "rudder", "pedal", "hotas", "flight", "wheel", "x52", "x56",
		"t.16000", "warthog"]

var seat := 0
var team := -1
var aim := Vector3.ZERO
var aiming := false
var holder_seen: PlayerState
var snapped: PlayerState
var snapped_cut := -1
var snapped_spot := false
var aim_set := true
var _snap_out := false
var paused := false
var last_action := ""
var screen_right := Vector3(1, 0, 0)
var screen_up := Vector3(0, 0, 1)
var lt := 0.0
var rt := 0.0
var lb_down := false
var rb_down := false
var fake_first := false
var menu_open := false
var menu_sel := 0
var menu_defence := false
var chosen_play := "iso"
var chosen_call := "force_forehand"
var _menu_wait := 0.0
var _pull_flick := false
var _right_out := false
var def_pick: PlayerState
var x_down := false
var l3_down := false
var r3_down := false
var sticks_chord := false
var r3_replay := false
var y_down := false
var calls_open := false
var wind_lock_note := false
var calls_left := 0.0
var calls_ez := false
var scheme := "full"
var a_down := false
var a_used := false
var back_down := false
var back_t := 0.0
var back_menu := false
var pull_aim_on := false
var _pull_key := ""
var show_path := false
var path_throw := ""
var _path_t := 0.0
const PATH_EVERY := 0.1
var ttb_held := ""
var main_menu_req := false
var release_throws := false
var held_btn := -1
var held_what := ""
var _ttb_key := ""
var _lt_on := false
var _rt_on := false

func update(sim: UltimateMatch, dt: float, left: Vector2, right: Vector2, bid: bool, keys: Vector2 = Vector2.ZERO,
		lt_now: float = 0.0, rt_now: float = 0.0) -> void:
	lt = lt_now
	rt = rt_now
	var on_o := sim.offence == team_of(sim)
	if held_btn >= 0 and (not on_o or sim.phase != UltimateMatch.Phase.HOLD or not aiming):
		held_btn = -1
		held_what = ""
	if back_down:
		back_t += dt
		if back_t >= BACK_HOLD and not back_menu and not menu_open:
			back_menu = true
			if sim.practice == "":
				main_menu_req = true
			else:
				_open_menu(sim)
				last_action = "menu"
	if sim.huddle_open:
		if x_down:
			sim.breathe(dt)
		return
	if sim.pull_aiming and team_of(sim) >= 0 and sim.pulling_team() == team_of(sim) and sim.pull_self and sim.pull_mine():
		if left.length() > 0.15:
			sim.aim_pull(on_ground(left) * UltimateMatch.PULL_AIM_SPEED * dt)
		return
	if sim.pull_aiming and team_of(sim) >= 0 and sim.pulling_team() == team_of(sim) and sim.pull_mine():
		var flick := left.x if absf(left.x) >= absf(left.y) else left.y
		if absf(flick) > 0.6 and not _pull_flick:
			sim.pull_choose(1 if flick > 0.0 else -1)
		_pull_flick = absf(flick) > 0.3
		return
	if sim.phase == UltimateMatch.Phase.LINE_UP and team_of(sim) >= 0 and sim.pulling_team() == team_of(sim):
		return
	if pull_aim_on:
		path_throw = ""
	pull_aim_on = false
	if calls_open:
		calls_left -= dt
		if calls_left <= 0.0 or not on_o:
			calls_open = false
	var lt_on := lt >= TRIGGER_ON
	var rt_on := rt >= TRIGGER_ON
	if not on_o and team_of(sim) >= 0 and scheme == "full":
		if lt_on and not _lt_on:
			var way := on_ground(left.limit_length(1.0)) if left.length() > DEADZONE else Vector3.ZERO
			if sim.human_dive(Vector3.ZERO, true) or sim.human_dive(way, false):
				last_action = "layout"
		if rt_on and not _rt_on:
			if sim.human_jump():
				last_action = "jump"
	_lt_on = lt_on
	_rt_on = rt_on
	if menu_open:
		_menu_stick(sim, dt, left)
		left = Vector2.ZERO
	var mine_d := not on_o or not sim.two_players()
	if sim.human != null and mine_d:
		var v := keys.limit_length(1.0)
		if left.length() > DEADZONE:
			v = left.limit_length(1.0)
		sim.human.steer = on_ground(v)
	var seat := sim.seat_for(team_of(sim)) if on_o else null
	if seat != null:
		var vc := keys.limit_length(1.0)
		if left.length() > DEADZONE:
			vc = left.limit_length(1.0)
		seat.steer = on_ground(vc)
	if mine_d:
		sim.human_bid = bid and not on_o
	if on_o or team_of(sim) < 0 or sim.human == null:
		def_pick = null
	elif def_pick != null and (def_pick.benched or def_pick == sim.human):
		def_pick = null
	if not on_o and right.length() > SNAP_PUSH and not _right_out and sim.human != null and team_of(sim) >= 0:
		var from_p: PlayerState = def_pick if def_pick != null else sim.human
		var mates: Array = sim.teams[team_of(sim)].filter(func(q: PlayerState) -> bool: return not q.benched and q != sim.human)
		if mates.is_empty():
			var att := _pick_toward(sim.teams[1 - team_of(sim)].filter(func(q: PlayerState) -> bool: return not q.benched),
					sim.human.pos, on_ground(right), null)
			if att != null:
				sim.choose_mark(att)
				last_action = "mark %d" % att.number
		else:
			var pick := _pick_toward(mates, from_p.pos, on_ground(right), from_p)
			if pick != null:
				def_pick = pick
				last_action = "pick #%d" % pick.number
	_right_out = right.length() > SNAP_PUSH
	var holding := sim.phase == UltimateMatch.Phase.HOLD and on_o and sim.holder != null and not sim.ai_holds() \
			and sim.acting_holds()
	if not holding:
		path_throw = ""
		aiming = false
		holder_seen = null
		snapped = null
		snapped_spot = false
		fake_first = false
		if (on_o or not sim.two_players()) and not (sim.multi() and sim.human_holds()):
			sim.human_aiming = false
		return
	if not aiming or holder_seen != sim.holder:
		reset_aim(sim)
	var right_on := right.length() > (DEADZONE if sim.practice == "throw" else SNAP_PUSH)
	if right_on and sim.no_lock() and scheme == "full":
		if not _snap_out:
			wind_lock_note = true
			var mate := _pick_toward(sim.teams[sim.offence].filter(func(q: PlayerState) -> bool: return not q.benched),
					sim.holder.pos, on_ground(right), sim.holder)
			if mate != null and sim.call_cut(mate):
				last_action = "cut #%d" % mate.number
	elif right_on:
		var was := snapped
		_snap(sim, on_ground(right))
		if snapped != null and (snapped != was or not _snap_out) and sim.call_cut(snapped):
			snapped_cut = snapped.cut_n
	_snap_out = right_on
	if scheme == "simple":
		if left.length() > SNAP_PUSH:
			var was2 := snapped
			_snap(sim, on_ground(left))
			if snapped != null and snapped != was2 and sim.call_cut(snapped):
				snapped_cut = snapped.cut_n
		left = Vector2.ZERO
	if snapped != null and (not sim.lockable(snapped) or snapped.cut_n != snapped_cut):
		snapped = null
		aim_set = false
	if snapped != null and scheme == "full" and sim.huck_length(snapped.pos):
		snapped = null
	if left.length() > DEADZONE:
		snapped = null
		snapped_spot = false
		aim_set = true
		aim += on_ground(left).limit_length(1.0) * AIM_SPEED * dt
	elif snapped != null:
		aim = sim.lead_for(snapped, sim.side_throw(snapped.pos), throw_opts())
	var from := Vector3(sim.holder.pos.x, 0, sim.holder.pos.z)
	if aim.distance_to(from) > AIM_MAX:
		aim = from + (aim - from).normalized() * AIM_MAX
	var out := UltimateMatch.LEAD_OUT if snapped != null else 0.0
	aim.x = clampf(aim.x, -Field.pitch_l - out, Field.pitch_l + out)
	aim.z = clampf(aim.z, -Field.pitch_w - out, Field.pitch_w + out)
	sim.human_aim = aim
	sim.human_aiming = true
	if path_throw != "" and not (sim.ttb and ttb_held == ""):
		_path_t -= dt
		if _path_t <= 0.0:
			_path_t = PATH_EVERY
			var key := _pull_path_key() + (" ready" if sim.ttb_ready() else "")
			if not sim.ttb or key != _ttb_key:
				_ttb_key = key
				if not _do_throw(sim, path_throw, true):
					sim.clear_preview()

func _pull_path_key() -> String:
	return "%s %s %s %s %s %s %.1f %.1f" % [path_throw, aim.snapped(Vector3.ONE * 0.5), lb_down, rb_down, x_down, y_down,
			snappedf(lt, 0.1), snappedf(rt, 0.1)]


func reset_aim(sim: UltimateMatch) -> void:
	aiming = true
	aim_set = true
	holder_seen = sim.holder
	snapped = null
	snapped_spot = false
	aim = Vector3(sim.holder.pos.x + sim.dir[sim.offence] * AIM_START, 0, sim.holder.pos.z)

func _snap(sim: UltimateMatch, toward: Vector3) -> void:
	var from := Vector3(sim.holder.pos.x, 0, sim.holder.pos.z)
	var best: Array = []
	var best_s := -1e9
	var targets := sim.snap_targets()
	if sim.practice == "throw" and targets.size() == 1:
		best = targets[0]
		if _too_far(sim, best):
			return
		snapped = best[1]
		snapped_spot = best[1] == null
		snapped_cut = snapped.cut_n if snapped != null else -1
		aim = sim.lead_for(snapped) if snapped != null else Vector3(best[0].x, 0, best[0].z)
		aim_set = true
		return
	for pass_cuts in [true, false]:
		for t: Array in targets:
			if pass_cuts and not (t.size() > 2 and t[2]):
				continue
			var off: Vector3 = Vector3(t[0].x, 0, t[0].z) - from
			if off.length() < 1.0:
				continue
			var c := off.normalized().dot(toward.normalized())
			if c < SNAP_CONE:
				continue
			var sc := c - 0.004 * off.length()
			if sc > best_s:
				best_s = sc
				best = t
		if not best.is_empty():
			break
	if best.is_empty() or _too_far(sim, best):
		return
	snapped = best[1]
	snapped_spot = best[1] == null
	snapped_cut = snapped.cut_n if snapped != null else -1
	aim = sim.lead_for(snapped) if snapped != null else Vector3(best[0].x, 0, best[0].z)
	aim_set = true

func cycle_cut(sim: UltimateMatch) -> String:
	if not aiming or sim.holder == null:
		return ""
	var targets := sim.snap_targets()
	var list: Array = targets.filter(func(t: Array) -> bool: return t.size() > 2 and t[2])
	if list.is_empty():
		list = targets
	if list.is_empty():
		return ""
	var hp := sim.holder.pos
	var d: int = sim.dir[sim.offence]
	var across := func(t: Array) -> float:
		return atan2((t[0].z - hp.z) * -d, (t[0].x - hp.x) * d)
	list.sort_custom(func(a: Array, b: Array) -> bool: return across.call(a) > across.call(b))
	var i := -1
	for j in list.size():
		if list[j][1] == snapped and (snapped != null or snapped_spot):
			i = j
	var t: Array = list[(i + 1) % list.size()]
	snapped = t[1]
	snapped_spot = t[1] == null
	if snapped != null:
		sim.call_cut(snapped)
		snapped_cut = snapped.cut_n
		aim = sim.lead_for(snapped)
	else:
		snapped_cut = -1
		aim = Vector3(t[0].x, 0, t[0].z)
	aim_set = true
	return ("pick #%d" % snapped.number) if snapped != null else "pick"

const SNAP_NEAR := 6.0
func snap_at(sim: UltimateMatch, spot: Vector3) -> String:
	if not aiming or sim.holder == null:
		return ""
	var from := Vector3(sim.holder.pos.x, 0, sim.holder.pos.z)
	var at := Vector3(spot.x, 0, spot.z)
	var best: Array = []
	var best_d := SNAP_NEAR
	for t: Array in sim.snap_targets():
		var d := at.distance_to(Vector3(t[0].x, 0, t[0].z))
		if t[1] != null:
			d = minf(d, at.distance_to(Vector3(t[1].pos.x, 0, t[1].pos.z)))
		if d < best_d:
			best_d = d
			best = t
	last_action = ""
	if sim.no_lock() and scheme == "full":
		var mate: PlayerState = best[1] if not best.is_empty() else _pick_toward(
				sim.teams[sim.offence].filter(func(q: PlayerState) -> bool: return not q.benched), from, at - from, sim.holder)
		if mate != null and sim.call_cut(mate):
			return "cut #%d (wind: no lock)" % mate.number
		return ""
	_snap_out = false
	if best.is_empty():
		if (at - from).length() < 1.0:
			return ""
		_snap(sim, at - from)
	elif not _too_far(sim, best):
		snapped = best[1]
		snapped_spot = best[1] == null
		snapped_cut = snapped.cut_n if snapped != null else -1
		aim = sim.lead_for(snapped) if snapped != null else Vector3(best[0].x, 0, best[0].z)
		aim_set = true
	if snapped != null:
		sim.call_cut(snapped)
		snapped_cut = snapped.cut_n
		return "pick #%d" % snapped.number
	if snapped_spot:
		return "basket"
	return last_action

func set_aim(spot: Vector3) -> void:
	if not aiming:
		return
	snapped = null
	snapped_spot = false
	aim = Vector3(spot.x, 0, spot.z)
	aim_set = true

func composing(sim: UltimateMatch) -> bool:
	return aiming and sim.offence == team_of(sim) and sim.phase == UltimateMatch.Phase.HOLD \
			and (lb_down or rb_down or x_down or y_down or a_down or lt >= TRIGGER_FEEL or rt >= TRIGGER_FEEL or held_btn >= 0)

func _too_far(sim: UltimateMatch, t: Array) -> bool:
	if scheme != "full" or not sim.huck_length(Vector3(t[0].x, 0, t[0].z)):
		return false
	snapped = null
	snapped_spot = false
	if not _snap_out and t[1] != null and sim.call_cut(t[1]):
		last_action = "cut #%d" % t[1].number
	return true

func _pick_toward(people: Array, from: Vector3, toward: Vector3, skip: PlayerState) -> PlayerState:
	var best: PlayerState = null
	var best_s := -1e9
	for q: PlayerState in people:
		if q == skip:
			continue
		var off := Vector3(q.pos.x - from.x, 0, q.pos.z - from.z)
		if off.length() < 0.5:
			continue
		var c := off.normalized().dot(toward.normalized())
		if c >= SNAP_CONE and c - 0.004 * off.length() > best_s:
			best_s = c - 0.004 * off.length()
			best = q
	return best

static func shape_of(l: float, r: float) -> Dictionary:
	if l >= TRIGGER_FEEL and r >= TRIGGER_FEEL:
		return {"high": clampf(minf(l, r), 0.0, 1.0)}
	if l >= TRIGGER_FEEL:
		if l < TOUCH_TOP:
			return {"touch": true}
		return {"bounce": remap(clampf(l, TOUCH_TOP, 1.0), TOUCH_TOP, 1.0, 0.3, 1.0)}
	if r >= TRIGGER_FEEL:
		return {"more": clampf(r, 0.0, 1.0)}
	return {}

static func bent_shape(l: float, r: float, low := false) -> Dictionary:
	var o := {}
	if low and l >= TRIGGER_FEEL:
		o["bounce"] = remap(clampf(l, TRIGGER_FEEL, 1.0), TRIGGER_FEEL, 1.0, 0.3, 1.0)
	elif l >= TRIGGER_FEEL:
		o["hook"] = clampf(l, 0.0, 1.0)
	if r >= TRIGGER_FEEL:
		o["more"] = clampf(r, 0.0, 1.0)
	return o

func throw_opts() -> Dictionary:
	var bent := lb_down or rb_down
	var o := bent_shape(lt, rt, x_down) if bent else shape_of(lt, rt)
	if lt >= TRIGGER_FEEL:
		o["arc"] = clampf(lt, 0.0, 1.0)
	o["oi"] = lb_down
	o["io"] = rb_down and not lb_down
	o["fake_first"] = fake_first
	if x_down and not (bent and o.has("bounce")):
		o["low"] = true
	if y_down:
		o["high"] = 1.0
		o.erase("touch")
		o.erase("bounce")
	if snapped_spot:
		o["basket"] = true
	if scheme == "simple":
		o["no_force"] = true
	return o

func press(sim: UltimateMatch, button: int) -> String:
	var on_o := sim.offence == team_of(sim)
	last_action = ""
	if menu_open and button in [JOY_BUTTON_DPAD_UP, JOY_BUTTON_DPAD_DOWN, JOY_BUTTON_B, JOY_BUTTON_GUIDE]:
		match button:
			JOY_BUTTON_DPAD_UP:
				_menu_move(-1)
			JOY_BUTTON_DPAD_DOWN:
				_menu_move(1)
			JOY_BUTTON_B:
				var items := menu_items()
				if menu_defence:
					chosen_call = items[menu_sel]
				else:
					chosen_play = items[menu_sel]
				menu_open = false
				last_action = _run_chosen(sim)
			JOY_BUTTON_GUIDE:
				menu_open = false
				last_action = "menu"
		return last_action
	if calls_open and button in [JOY_BUTTON_Y, JOY_BUTTON_B, JOY_BUTTON_A, JOY_BUTTON_X]:
		calls_open = false
		var key: String = {JOY_BUTTON_Y: "Y", JOY_BUTTON_B: "B", JOY_BUTTON_A: "A", JOY_BUTTON_X: "X"}[button]
		var what := sim.call_offence(team_of(sim), key) if on_o else ""
		last_action = "call " + what
		return last_action
	if sim.pickup and sim.spirit_open and button == JOY_BUTTON_A:
		last_action = "again"
		return last_action
	if not sim.call.is_empty() and button in [JOY_BUTTON_A, JOY_BUTTON_B]:
		if sim.human_answers():
			sim.answer_call(button == JOY_BUTTON_A)
			last_action = "no contest" if button == JOY_BUTTON_A else "contest"
		elif button == JOY_BUTTON_B and sim.retract_call():
			last_action = "retract"
		return last_action
	if sim.huddle_open and not button in [JOY_BUTTON_BACK, JOY_BUTTON_START, JOY_BUTTON_GUIDE]:
		return _huddle_press(sim, button)
	if sim.pull_aiming and team_of(sim) >= 0 and sim.pulling_team() == team_of(sim) and sim.pull_mine():
		match button:
			JOY_BUTTON_DPAD_LEFT, JOY_BUTTON_DPAD_UP, JOY_BUTTON_LEFT_SHOULDER:
				sim.pull_choose(-1)
				last_action = sim.pull_style
				return last_action
			JOY_BUTTON_DPAD_RIGHT, JOY_BUTTON_DPAD_DOWN, JOY_BUTTON_RIGHT_SHOULDER:
				sim.pull_choose(1)
				last_action = sim.pull_style
				return last_action
			JOY_BUTTON_A:
				last_action = "pull" if sim.user_pull() else ""
				return last_action
		if not button in [JOY_BUTTON_BACK, JOY_BUTTON_START]:
			return ""
	if sim.phase == UltimateMatch.Phase.LINE_UP and team_of(sim) >= 0 and sim.pulling_team() == team_of(sim) \
			and not button in [JOY_BUTTON_BACK, JOY_BUTTON_START]:
		match button:
			JOY_BUTTON_LEFT_SHOULDER:
				lb_down = true
			JOY_BUTTON_RIGHT_SHOULDER:
				rb_down = true
			JOY_BUTTON_X:
				x_down = true
			JOY_BUTTON_Y:
				y_down = true
		return ""
	if sim.practice == "throw" and sim.tp_basket() and button in [JOY_BUTTON_LEFT_STICK, JOY_BUTTON_RIGHT_STICK]:
		var shown := sim.tp_preview and not sim.last_preview.is_empty()
		var done := sim.preview_again() if button == JOY_BUTTON_LEFT_STICK else sim.set_tp_preview(false)
		last_action = ("preview" if sim.tp_preview else ("thrown" if shown and button == JOY_BUTTON_LEFT_STICK else "throwing")) if done else ""
		return last_action
	if scheme == "simple" and not button in [JOY_BUTTON_BACK, JOY_BUTTON_START, JOY_BUTTON_GUIDE]:
		return _simple_press(sim, button, on_o)
	match button:
		JOY_BUTTON_BACK:
			back_down = true
			back_t = 0.0
			back_menu = false
		JOY_BUTTON_START:
			if sim.practice == "" and team_of(sim) >= 0 and not sim.huddle_open and not paused:
				if menu_open:
					menu_open = false
				else:
					_open_menu(sim)
				last_action = "menu"
			else:
				paused = not paused
				last_action = "pause"
		JOY_BUTTON_GUIDE:
			if on_o and aiming:
				if sim.ttb:
					ttb_held = "floater"
					ttb_credit(sim)
				last_action = throw_button(sim, "floater")
			else:
				paused = true
				last_action = "pause"
		JOY_BUTTON_LEFT_STICK:
			l3_down = true
			if r3_down:
				sticks_chord = true
				r3_replay = false
				return last_action
			if aiming:
				reset_aim(sim)
				last_action = "aim"
			elif not on_o and sim.back_on_mark():
				last_action = "mark"
		JOY_BUTTON_RIGHT_STICK:
			r3_down = true
			if l3_down:
				sticks_chord = true
				return last_action
			var c := sim.human_call()
			last_action = ("call " + c) if c != "" else ""
			r3_replay = c == "" and sim.practice == ""
		JOY_BUTTON_LEFT_SHOULDER:
			lb_down = true
			if not on_o and team_of(sim) >= 0:
				var p := sim.cycle_human(-1)
				last_action = ("you #%d" % p.number) if p != null else ""
				def_pick = null
		JOY_BUTTON_RIGHT_SHOULDER:
			rb_down = true
			if not on_o and team_of(sim) >= 0 and def_pick != null:
				sim.switch_to(def_pick)
				last_action = "you #%d" % def_pick.number
				def_pick = null
			elif not on_o and team_of(sim) >= 0:
				var p := sim.cycle_human(1)
				last_action = ("you #%d" % p.number) if p != null else ""
		JOY_BUTTON_A:
			if on_o and aiming:
				a_down = true
				a_used = false
			elif not on_o and team_of(sim) >= 0:
				sim.call_up(team_of(sim))
				last_action = "up"
		JOY_BUTTON_X:
			if on_o:
				x_down = true
				last_action = "low"
			elif _marking(sim):
				last_action = "stance " + sim.set_mark_pose(team_of(sim), "strike")
			elif team_of(sim) >= 0:
				sim.call_deep(team_of(sim))
				last_action = "deep"
		JOY_BUTTON_Y:
			if on_o:
				y_down = true
				last_action = "high"
			elif _marking(sim):
				last_action = "stance " + sim.set_mark_pose(team_of(sim), "tight")
			elif team_of(sim) >= 0:
				sim.call_poach(team_of(sim))
				last_action = "poach"
		JOY_BUTTON_B:
			if on_o and held_btn >= 0:
				clear_throw(sim)
				last_action = "clear"
			elif on_o:
				calls_open = true
				calls_left = CALLS_TIME
				calls_ez = sim.in_red_zone()
				last_action = "calls"
			elif _marking(sim):
				last_action = "stance " + sim.set_mark_pose(team_of(sim), "deny_high")
			elif team_of(sim) >= 0:
				sim.call_switch(team_of(sim))
				last_action = "switch"
		_:
			if THROWS.has(button):
				if on_o and a_down and aiming:
					a_used = true
					last_action = ("fake " + THROWS[button]) if sim.user_fake_throw(THROWS[button], x_down) else ""
				elif on_o:
					var what: String = THROWS[button]
					if button == JOY_BUTTON_DPAD_DOWN and y_down:
						what = "floater"
					if sim.ttb:
						ttb_held = what
						ttb_credit(sim)
						last_action = throw_button(sim, what)
					elif release_throws and aiming:
						held_btn = button
						held_what = what
						path_throw = what if _do_throw(sim, what, true) else ""
						_path_t = PATH_EVERY
						last_action = "path"
					else:
						last_action = throw_button(sim, what)
				else:
					last_action = _read_for(sim, button)
	return last_action

func release(sim: UltimateMatch, button: int) -> String:
	last_action = ""
	if button == JOY_BUTTON_LEFT_STICK or button == JOY_BUTTON_RIGHT_STICK:
		if button == JOY_BUTTON_LEFT_STICK:
			l3_down = false
		else:
			r3_down = false
			if r3_replay and not sticks_chord:
				last_action = "replay"
			r3_replay = false
		if not l3_down and not r3_down:
			sticks_chord = false
		return last_action
	if release_throws and THROWS.has(button) and button == held_btn:
		var w := held_what
		if button == JOY_BUTTON_DPAD_DOWN and y_down:
			w = "floater"
		held_btn = -1
		held_what = ""
		path_throw = ""
		if sim.offence == team_of(sim) and aiming:
			last_action = "throw" if _do_throw(sim, w, false) else ""
			if last_action == "":
				sim.clear_preview()
		return last_action
	if (THROWS.has(button) and THROWS[button] == ttb_held) \
			or (button in [JOY_BUTTON_GUIDE, JOY_BUTTON_DPAD_DOWN] and ttb_held == "floater"):
		ttb_held = ""
	if button == JOY_BUTTON_A and a_down:
		a_down = false
		if not a_used and aiming and sim.offence == team_of(sim):
			last_action = "fake" if sim.user_fake_away(x_down) else ""
		return last_action
	if button == JOY_BUTTON_BACK and back_down:
		back_down = false
		if not back_menu:
			last_action = "camera"
		back_menu = false
		return last_action
	if button == JOY_BUTTON_LEFT_SHOULDER:
		lb_down = false
	elif button == JOY_BUTTON_RIGHT_SHOULDER:
		rb_down = false
	elif button == JOY_BUTTON_X:
		x_down = false
	elif button == JOY_BUTTON_Y:
		y_down = false
	return last_action

func calls_items() -> Array:
	var c: Dictionary = UltimateMatch.EZ_CALLS if calls_ez else UltimateMatch.CALLS
	var names: Dictionary = UltimateMatch.EZ_NAMES if calls_ez else UltimateMatch.CALL_NAMES
	var out: Array = []
	for b in ["Y", "B", "A", "X"]:
		out.append([b, names[c[b]]])
	return out

func throw(sim: UltimateMatch, kind: String, look := false) -> bool:
	if not aiming or (not aim_set and kind != "dump"):
		return false
	var o := throw_opts()
	var at := aim
	if kind == "hammer" and y_down and ThrowBundle.udbh_on:
		kind = ThrowSolver.UDBH
		o = {"roll": clampf(rt, 0.0, 1.0), "fake_first": fake_first}
		if lt >= TRIGGER_FEEL:
			o["arc"] = clampf(lt, 0.0, 1.0)
	if kind == "dump":
		var over := sim.cloud_dump(aim, snapped)
		if not over.is_empty():
			at = over[0]
			kind = "cloud"
			o = {"fake_first": fake_first}
			if over[1] != null:
				o["to"] = over[1]
		else:
			var dt := sim.dump_throw()
			if dt.is_empty():
				if not look:
					last_action = "no dump behind her"
				return false
			at = dt[0]
			kind = dt[1]
			o = dt[2]
			o["fake_first"] = fake_first
			aim = Vector3(at.x, 0, at.z)
			sim.human_aim = aim
	elif snapped != null:
		o["to"] = snapped
	if look:
		o["preview"] = true
	var ok := sim.user_throw_opts(at, kind, o)
	if ok and not look:
		fake_first = false
	return ok

func throw_button(sim: UltimateMatch, what: String) -> String:
	if sim.ttb:
		path_throw = ""
		return "path"
	if show_path and path_throw != what:
		if _do_throw(sim, what, true):
			path_throw = what
			_path_t = PATH_EVERY
			return "path"
		return ""
	path_throw = ""
	return "throw" if _do_throw(sim, what, false) else ""


func _do_throw(sim: UltimateMatch, what: String, look: bool) -> bool:
	match what:
		"floater":
			return floater(sim, look)
		"cloud":
			return cloud(sim, look, y_down)
		"huck":
			return _simple_huck(sim, look)
		"simple":
			if not aiming or sim.holder == null or not aim_set:
				return false
			var o := {}
			if sim.is_break(sim.holder.pos, aim):
				o["high"] = 1.0
			if snapped != null:
				o["to"] = snapped
			if look:
				o["preview"] = true
			return sim.user_throw_opts(aim, sim.side_throw(aim), o)
	return throw(sim, what, look)

const CLOUD_RT := 0.9


func floater(sim: UltimateMatch, look := false) -> bool:
	if not aiming or not aim_set:
		return false
	var o := {"floaty": FLOAT_Y + (1.0 - FLOAT_Y) * clampf(rt, 0.0, 1.0), "fake_first": fake_first}
	if snapped_spot:
		o["basket"] = true
	if snapped != null:
		o["to"] = snapped
	if look:
		o["preview"] = true
	var kind := sim.side_throw(aim)
	if rt >= CLOUD_RT and not sim.pull_aiming and sim.holder != null \
			and Vector2(aim.x - sim.holder.pos.x, aim.z - sim.holder.pos.z).length() <= float(ThrowSolver.RANGE.cloud):
		kind = "cloud"
		o = {"fake_first": fake_first, "preview": look, "basket": snapped_spot}
		if snapped != null:
			o["to"] = snapped
	var ok := sim.user_throw_opts(aim, kind, o)
	if ok and not look:
		fake_first = false
	return ok

func cloud(sim: UltimateMatch, look := false, high := false) -> bool:
	if not aiming or not aim_set or sim.holder == null:
		return false
	if Vector2(aim.x - sim.holder.pos.x, aim.z - sim.holder.pos.z).length() > ThrowSolver.cloud_range(high):
		if not look:
			last_action = "too far for a cloud (%d m)" % int(ThrowSolver.cloud_range(high))
		return false
	var o := {"fake_first": fake_first, "basket": snapped_spot}
	if high:
		o["high"] = 1.0
	if snapped != null:
		o["to"] = snapped
	if look:
		o["preview"] = true
	var ok := sim.user_throw_opts(aim, "cloud", o)
	if ok and not look:
		fake_first = false
	return ok

func menu_items() -> Array:
	return (UltimateMatch.DEF_CALLS + ["zone", "person"]) if menu_defence else UltimateMatch.SET_PLAYS


func _open_menu(sim: UltimateMatch) -> void:
	menu_open = true
	menu_defence = sim.offence != team_of(sim)
	menu_sel = maxi(0, menu_items().find(chosen_call if menu_defence else chosen_play))

func _huddle_press(sim: UltimateMatch, button: int) -> String:
	var t := team_of(sim)
	match button:
		JOY_BUTTON_A:
			last_action = "ready" if sim.huddle_ready() else ""
		JOY_BUTTON_LEFT_SHOULDER, JOY_BUTTON_RIGHT_SHOULDER:
			sim.huddle_line(1 if button == JOY_BUTTON_RIGHT_SHOULDER else -1)
			last_action = "line %d" % (sim.line_on[t] + 1)
		JOY_BUTTON_Y, JOY_BUTTON_B:
			last_action = sim.huddle_choose("Y" if button == JOY_BUTTON_Y else "B")
		JOY_BUTTON_X:
			x_down = true
			last_action = "breathe"
		JOY_BUTTON_DPAD_LEFT, JOY_BUTTON_DPAD_RIGHT, JOY_BUTTON_DPAD_UP, JOY_BUTTON_DPAD_DOWN:
			if sim.offence != t:
				var f: String = {JOY_BUTTON_DPAD_LEFT: "forehand", JOY_BUTTON_DPAD_RIGHT: "backhand",
						JOY_BUTTON_DPAD_UP: "straight", JOY_BUTTON_DPAD_DOWN: "trap"}[button]
				sim.call_force(t, f)
				last_action = "force " + f
	return last_action

func _simple_press(sim: UltimateMatch, button: int, on_o: bool) -> String:
	if button == JOY_BUTTON_RIGHT_STICK or (button == JOY_BUTTON_Y and sim.human_can_call() != ""):
		var c := sim.human_call()
		last_action = ("call " + c) if c != "" else ("replay" if button == JOY_BUTTON_RIGHT_STICK and sim.practice == "" else "")
		return last_action
	if on_o:
		match button:
			JOY_BUTTON_A:
				last_action = throw_button(sim, "simple")
			JOY_BUTTON_B:
				last_action = throw_button(sim, "dump")
			JOY_BUTTON_X:
				last_action = "fake" if aiming and sim.user_fake_away(x_down) else ""
			JOY_BUTTON_Y:
				last_action = throw_button(sim, "huck")
		return last_action
	if team_of(sim) < 0:
		return ""
	match button:
		JOY_BUTTON_A:
			last_action = _simple_play_disc(sim)
		JOY_BUTTON_B:
			last_action = "you #%d" % sim.human.number if sim.human_to_nearest() else ""
		JOY_BUTTON_X:
			sim.call_switch(team_of(sim))
			last_action = "switch"
	return last_action

func _simple_huck(sim: UltimateMatch, look := false) -> bool:
	if not aiming or sim.holder == null:
		return false
	var d: int = sim.dir[sim.offence]
	var best: PlayerState = null
	for q: PlayerState in sim.teams[sim.offence]:
		if q != sim.holder and not q.benched and (best == null or q.pos.x * d > best.pos.x * d):
			best = q
	if best == null:
		return false
	var at := sim.lead_for(best, sim.side_throw(best.pos))
	return sim.user_throw_opts(at, sim.side_throw(at), {"huck": true, "preview": look, "no_force": true})

func _simple_play_disc(sim: UltimateMatch) -> String:
	if sim.phase == UltimateMatch.Phase.FLIGHT and not sim.is_pull:
		var me := sim.human
		if me != null and sim.disc.pos.y > 2.0 and Vector2(sim.disc.pos.x - me.pos.x, sim.disc.pos.z - me.pos.z).length() < 3.0:
			return "jump" if sim.human_jump() else ""
		if sim.human_dive(Vector3.ZERO, true):
			return "layout"
		return "jump" if sim.human_jump() else ""
	if sim.phase == UltimateMatch.Phase.HOLD and sim.human != null and sim.human == sim._marker():
		var f := sim.force_now(team_of(sim))
		var k := f if f in ["forehand", "backhand"] else "forehand"
		if sim.guess_lock > 0.0:
			return "clawing the air"
		return ("read " + k) if sim.guess_throw(k) else ""
	return ""

func _marking(sim: UltimateMatch) -> bool:
	return team_of(sim) >= 0 and sim.human != null and sim.human == sim._marker() and sim.holder != null


func _tight_steer(sim: UltimateMatch) -> Vector3:
	var me := sim.human
	var a: PlayerState = me.mark
	var toward := Vector3(sim.disc.pos.x - a.pos.x, 0, sim.disc.pos.z - a.pos.z)
	var spot := a.pos + (toward.normalized() if toward.length() > 0.1 else Vector3.ZERO) * 1.0
	var off := Vector3(spot.x - me.pos.x, 0, spot.z - me.pos.z)
	return (off / 1.5).limit_length(1.0)


func _menu_move(step: int) -> void:
	menu_sel = posmod(menu_sel + step, menu_items().size())


func _menu_stick(_sim: UltimateMatch, dt: float, left: Vector2) -> void:
	_menu_wait -= dt
	if absf(left.y) < 0.5:
		_menu_wait = 0.0
		return
	if _menu_wait <= 0.0:
		_menu_move(1 if left.y > 0.0 else -1)
		_menu_wait = MENU_STEP

var ttb_read := ""
var _ttb_prev := ["", 0.0]


func ttb_credit(sim: UltimateMatch) -> bool:
	sim.ttb_tries += 1
	var c := ttb_now()
	_ttb_prev = c
	ttb_read = _read_words(c)
	return sim.ttb_credit(c[0], c[1])

func ttb_sweep(sim: UltimateMatch) -> void:
	if ttb_held == "":
		_ttb_prev = ["", 0.0]
		return
	var c := ttb_now()
	var prev_id: String = _ttb_prev[0]
	if prev_id != "" and prev_id != c[0]:
		var pr := ThrowBundle.row(prev_id)
		var axis := String(pr.get("axis", ""))
		var low := (axis == "rt" and rt < TRIGGER_FEEL) or (axis == "lt" and lt < TRIGGER_FEEL) \
				or (axis == "both" and minf(lt, rt) < TRIGGER_FEEL)
		if low and String(pr.get("button", "")) == ttb_held:
			sim.ttb_credit_range(prev_id, float(_ttb_prev[1]), 0.0)
	var from: float = _ttb_prev[1] if prev_id == c[0] else c[1]
	if c[0] != "":
		sim.ttb_credit_range(c[0], from, c[1])
	_ttb_prev = c

func _read_words(c: Array) -> String:
	var held: Array = []
	if lb_down:
		held.append("LB")
	if rb_down:
		held.append("RB")
	if x_down:
		held.append("X")
	if y_down:
		held.append("Y")
	held.append({"backhand": "◀", "forehand": "▶", "hammer": "▲", "dump": "▼", "floater": "▼"}.get(ttb_held, ttb_held))
	var t := "  LT %.2f  RT %.2f" % [lt, rt]
	if c[0] == "":
		return " + ".join(held) + t + "  ->  nothing in the bundle (the dump)"
	var r := ThrowBundle.row(c[0])
	var q := ("  quarter %d" % (ThrowBundle.slice_of(r, c[1]) + 1)) if ThrowBundle.is_band(r) else ""
	return " + ".join(held) + t + "  ->  " + String(r.name) + q

func ttb_now() -> Array:
	if ttb_held == "":
		return ["", 0.0]
	return ThrowBundle.classify(ttb_held, lb_down, rb_down, x_down, y_down, lt, rt)

func clear_throw(sim: UltimateMatch) -> void:
	held_btn = -1
	held_what = ""
	path_throw = ""
	sim.clear_preview()

func clear_held() -> void:
	ttb_held = ""
	held_btn = -1
	held_what = ""
	lb_down = false
	rb_down = false
	x_down = false
	y_down = false
	a_down = false
	a_used = false
	back_down = false
	back_menu = false
	path_throw = ""
	fake_first = false
	aiming = false
	snapped = null
	snapped_spot = false
	menu_open = false
	calls_open = false

func team_of(sim: UltimateMatch) -> int:
	if team >= 0:
		return team
	return sim.human_team2 if seat == 1 else sim.human_team


func _run_chosen(sim: UltimateMatch) -> String:
	var t := team_of(sim)
	if t < 0:
		return ""
	if sim.offence == t:
		sim.run_set_play(t, chosen_play)
		return "set " + chosen_play
	sim.run_set_play(t, chosen_call)
	return "call " + chosen_call

func _read_for(sim: UltimateMatch, button: int) -> String:
	if sim.guess_lock > 0.0:
		return "clawing the air"
	var g: String = THROWS[button]
	return ("read " + g) if sim.guess_throw(g) else ""

const NINTENDO_NAMES := ["switch", "nintendo", "magic ns", "pro controller", "joy-con", "joycon"]


static func nintendo_layout(name: String, raw_name: String) -> bool:
	var n := (name + " " + raw_name).to_lower()
	for w: String in NINTENDO_NAMES:
		if w in n:
			return true
	return false

static func pick(devices: Array, name_of: Callable, known: Callable) -> int:
	var fallback := -1
	for d: int in devices:
		var n: String = String(name_of.call(d)).to_lower()
		var excluded := false
		for w: String in NOT_PADS:
			if w in n:
				excluded = true
		if excluded:
			continue
		if known.call(d):
			return d
		if fallback < 0:
			fallback = d
	return fallback

func on_ground(v: Vector2) -> Vector3:
	return screen_right * v.x - screen_up * v.y
