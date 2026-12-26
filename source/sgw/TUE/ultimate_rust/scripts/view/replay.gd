# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

class_name Replay
extends RefCounted

const KEEP := 12.0
const BEFORE := 0.8
const AFTER := 1.2
const LONGEST := 6.0
const SHORTEST := 2.0
const ANGLES := [["END ZONE CAMERA", 0.8], ["SIDELINE", 0.55], ["REVERSE ANGLE", 0.45]]
var n_angles := ANGLES.size()
const HOLD := 0.3
const DISSOLVE := 0.27

var frames: Array = []
var playing := false
var angle := 0
var cursor := 0.0
var clip_from := 0
var clip_to := 0
var end_at := 0
var hold_left := 0.0
var trans := ""
var trans_t := 0.0
var need_grab := false
var _due := ""
var rewound := false
var finished := false
var key_spot := Vector3.ZERO
var key_player: PlayerState = null
var throw_from := Vector3.ZERO
var dir := 1
var _live: Dictionary = {}
var _last_phase := -1
var _last_practice := ""
var _after_n := 0
var _sim: UltimateMatch
const GOAL_AT := 1.3
var label := ""
var best_clip := {}
var _pending: Array = []
var _total := 0
var _hl_seen := 0
var _goal_shown := false
var _live_frames: Array = []

func record(sim: UltimateMatch) -> void:
	_sim = sim
	if sim.practice != _last_practice:
		frames.clear()
	_last_practice = sim.practice
	if sim.practice == "":
		_record_match(sim)
		return
	if _last_phase == UltimateMatch.Phase.GOAL and sim.phase != UltimateMatch.Phase.GOAL:
		frames.clear()
	_last_phase = sim.phase
	_after_n = _after_n + 1 if sim.phase == UltimateMatch.Phase.GOAL else 0
	if _after_n > int((AFTER + 0.5) / UltimateMatch.DT):
		return
	frames.append(capture(sim))
	if frames.size() > int(KEEP / UltimateMatch.DT):
		frames.pop_front()

func _record_match(sim: UltimateMatch) -> void:
	if sim.phase == UltimateMatch.Phase.LINE_UP and _last_phase != UltimateMatch.Phase.LINE_UP:
		frames.clear()
		best_clip = {}
		_pending.clear()
		_goal_shown = false
	_last_phase = sim.phase
	frames.append(capture(sim))
	_total += 1
	if frames.size() > int(KEEP / UltimateMatch.DT):
		frames.pop_front()
	if sim.highlight_n > _hl_seen:
		for h: Dictionary in sim.highlights:
			if int(h.n) > _hl_seen:
				_pending.append({"abs": _total - 1, "h": h})
		_hl_seen = sim.highlight_n
	var after := int(AFTER / UltimateMatch.DT)
	while not _pending.is_empty() and _total - 1 - int(_pending[0].abs) >= after:
		_cut(_pending.pop_front())

func _cut(pe: Dictionary) -> void:
	var h: Dictionary = pe.h
	if not best_clip.is_empty() and float(h.score) < float(best_clip.score):
		return
	var dt := UltimateMatch.DT
	var e := int(pe.abs) - (_total - frames.size())
	if e < 1 or e >= frames.size():
		return
	var st := -1
	for i in range(e, 0, -1):
		if frames[i].windups != frames[i - 1].windups:
			st = i
			break
	var from := (st - int(BEFORE / dt)) if st >= 0 else e - int(SHORTEST / dt)
	from = clampi(from, maxi(0, e - int(LONGEST / dt)), e)
	var to := mini(frames.size() - 1, e + int(AFTER / dt))
	best_clip = {"frames": frames.slice(from, to + 1), "end": e - from, "by": h.by, "spot": h.spot, "dir": h.dir,
			"kind": h.kind, "score": h.score, "st": st - from if st >= from else -1}

func can_start_goal(sim: UltimateMatch) -> bool:
	return not playing and sim.practice == "" and sim.phase == UltimateMatch.Phase.GOAL and not _goal_shown \
			and _pending.is_empty() and not best_clip.is_empty() and float(best_clip.score) >= UltimateMatch.OUTSTANDING

func start_goal(sim: UltimateMatch, angles: int = ANGLES.size()) -> bool:
	if not can_start_goal(sim):
		return false
	n_angles = angles
	_goal_shown = true
	_sim = sim
	_live_frames = frames
	frames = best_clip.frames
	clip_from = 0
	clip_to = frames.size() - 1
	end_at = int(best_clip.end)
	key_spot = best_clip.spot
	key_player = best_clip.by
	dir = int(best_clip.dir)
	var st := int(best_clip.st)
	throw_from = frames[st].p[_index(frames[st].windup_by)][0] if st >= 0 and frames[st].windup_by != null else key_spot
	label = "%s  #%d" % [best_clip.kind, key_player.number] if key_player != null else String(best_clip.kind)
	_live = capture(sim)
	playing = true
	angle = 0
	cursor = 0.0
	hold_left = HOLD
	trans = ""
	_due = "in"
	need_grab = true
	return true

func after_kept() -> float:
	var n := 0
	for i in range(frames.size() - 1, -1, -1):
		if frames[i].phase != UltimateMatch.Phase.GOAL:
			break
		n += 1
	return n * UltimateMatch.DT

func can_start(sim: UltimateMatch, asked: bool = false) -> bool:
	if asked and sim.practice == "":
		return not playing and frames.size() > 30
	return not playing and sim.practice != "" and sim.phase == UltimateMatch.Phase.GOAL and frames.size() > 30

func start(sim: UltimateMatch, asked: bool = false, angles: int = ANGLES.size()) -> bool:
	if not can_start(sim, asked):
		return false
	n_angles = angles
	_sim = sim
	var dt := UltimateMatch.DT
	var e := frames.size() - 1
	while e > 0 and frames[e].phase == UltimateMatch.Phase.GOAL:
		e -= 1
	if frames[e].phase == UltimateMatch.Phase.GOAL:
		return false
	end_at = e
	var s := -1
	for i in range(e, 0, -1):
		if frames[i].windups != frames[i - 1].windups:
			s = i
			break
	var from := (s - int(BEFORE / dt)) if s >= 0 else e - int(SHORTEST / dt)
	clip_from = clampi(from, maxi(0, e - int(LONGEST / dt)), e)
	clip_to = mini(frames.size() - 1, e + int(AFTER / dt))
	var last: Dictionary = frames[clip_to]
	var at_end: Dictionary = frames[e]
	key_spot = at_end.disc[0]
	dir = int(sim.dir[int(at_end.offence)])
	throw_from = frames[s].p[_index(frames[s].windup_by)][0] if s >= 0 and frames[s].windup_by != null else key_spot
	key_player = last.holder
	if key_player == null:
		var best := 1e9
		for t in 2:
			for p: PlayerState in sim.teams[t]:
				var q: Array = last.p[_index(p)]
				if not q[5] and Vector3(q[0].x, 0, q[0].z).distance_to(Vector3(key_spot.x, 0, key_spot.z)) < best:
					best = Vector3(q[0].x, 0, q[0].z).distance_to(Vector3(key_spot.x, 0, key_spot.z))
					key_player = p
	label = ""
	_live = capture(sim)
	playing = true
	angle = 0
	cursor = 0.0
	hold_left = HOLD
	trans = ""
	_due = "in"
	need_grab = true
	return true

func stop() -> void:
	if playing and _due != "out":
		_due = "out"
		need_grab = true

func after_grab() -> void:
	need_grab = false
	match _due:
		"in", "next":
			if _due == "next":
				angle += 1
			cursor = 0.0
			hold_left = HOLD
			apply(_sim, frames[clip_from])
			rewound = true
		"out":
			apply(_sim, _live)
			finished = true
			playing = false
			if not _live_frames.is_empty():
				frames = _live_frames
				_live_frames = []
	_due = ""
	trans = "dissolve"
	trans_t = 0.0

func speed() -> float:
	return float(ANGLES[mini(angle, ANGLES.size() - 1)][1])


func angle_name() -> String:
	return ANGLES[mini(angle, ANGLES.size() - 1)][0]

func progress() -> float:
	return clampf(cursor / maxf((clip_to - clip_from) * UltimateMatch.DT, 0.01), 0.0, 1.0)

func update(game_dt: float, real_dt: float) -> void:
	if trans == "dissolve":
		trans_t += real_dt
		if trans_t >= DISSOLVE:
			trans = ""
	if not playing or need_grab:
		return
	var n := clip_to - clip_from
	apply(_sim, frames[clip_from + mini(int(cursor / UltimateMatch.DT), n)])
	if cursor < n * UltimateMatch.DT:
		cursor += game_dt
	else:
		hold_left -= real_dt
		if hold_left <= 0.0:
			_due = "next" if angle + 1 < mini(n_angles, ANGLES.size()) else "out"
			need_grab = true

func frame() -> Dictionary:
	if frames.is_empty():
		return {}
	return frames[clip_from + mini(int(cursor / UltimateMatch.DT), clip_to - clip_from)]


func _index(p: PlayerState) -> int:
	return p.team * UltimateMatch.PLAYERS + p.idx

static func capture(sim: UltimateMatch) -> Dictionary:
	var ps: Array = []
	for t in 2:
		for p: PlayerState in sim.teams[t]:
			ps.append([p.pos, p.vel, p.role, p.zone_role, p.air, p.benched, p.knew_at, p.gaze])
	var ws: Array = []
	for w: Dictionary in sim.walls:
		ws.append(w.c)
	return {"p": ps, "disc": [sim.disc.pos, sim.disc.vel, sim.disc.normal, sim.disc.time], "phase": sim.phase,
			"holder": sim.holder, "receiver": sim.receiver, "pivot": sim.pivot, "windup_by": sim.windup_by,
			"windup_kind": sim.windup_kind, "windup_left": sim.windup_left, "pending": sim.pending, "windups": sim.windups, "fakes": sim.fakes,
			"layouts": sim.layouts, "layout_by": sim.layout_by, "jumps": sim.jumps, "jump_by": sim.jump_by,
			"interceptions": sim.interceptions, "greatests": sim.greatests, "leaps": sim.leaps, "leap_y": sim.leap_catch_y, "leap_lead": sim.leap_lead, "air_by": sim.air_by,
			"air_left": sim.air_left, "throws": sim.stats.throws, "stall": sim.stall, "offence": sim.offence,
			"human": sim.human, "is_pull": sim.is_pull, "walls": ws}

static func apply(sim: UltimateMatch, f: Dictionary) -> void:
	var k := 0
	for t in 2:
		for p: PlayerState in sim.teams[t]:
			var q: Array = f.p[k]
			p.pos = q[0]
			p.vel = q[1]
			p.role = q[2]
			p.zone_role = q[3]
			p.air = q[4]
			p.benched = q[5]
			p.knew_at = q[6]
			if q.size() > 7:
				p.gaze = q[7]
			k += 1
	sim.disc.pos = f.disc[0]
	sim.disc.vel = f.disc[1]
	sim.disc.normal = f.disc[2]
	sim.disc.time = f.disc[3]
	sim.phase = f.phase
	sim.holder = f.holder
	sim.receiver = f.receiver
	sim.pivot = f.pivot
	sim.windup_by = f.windup_by
	sim.windup_kind = f.windup_kind
	sim.pending = f.get("pending", null)
	sim.windup_left = f.windup_left
	sim.windups = f.windups
	sim.fakes = f.fakes
	sim.layouts = f.layouts
	sim.layout_by = f.layout_by
	sim.jumps = f.jumps
	sim.jump_by = f.jump_by
	sim.interceptions = f.interceptions
	sim.greatests = f.greatests
	sim.leaps = f.get("leaps", sim.leaps)
	sim.leap_catch_y = f.get("leap_y", sim.leap_catch_y)
	sim.leap_lead = f.get("leap_lead", sim.leap_lead)
	sim.air_by = f.air_by
	sim.air_left = f.air_left
	sim.stats.throws = f.throws
	sim.stall = f.stall
	sim.offence = f.offence
	sim.human = f.human
	sim.is_pull = f.is_pull
	for i in mini(sim.walls.size(), f.walls.size()):
		sim.walls[i].c = f.walls[i]
