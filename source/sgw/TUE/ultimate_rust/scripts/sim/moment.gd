# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

class_name Moment
extends RefCounted

const OPEN_SEP := 2.5
const TIGHT_SEP := 1.2
const WINDUP := 0.3

static func read(sim: UltimateMatch, t: int) -> Dictionary:
	var o := sim.offence
	var d := 1 - o
	var dirx := float(sim.dir[t])
	var info := {"team": t, "on_offence": o == t, "score": [sim.score[t], sim.score[1 - t]],
			"names": [sim.names[t], sim.names[1 - t]], "stall": sim.stall_called, "phase": sim.phase,
			"defence": sim.defence[d], "force": sim.force[d], "play": sim.play[o], "pickup": sim.pickup,
			"dir": dirx, "players": [], "options": [], "holder": -1, "wind": "", "zone": ""}
	for tt in 2:
		for q: PlayerState in sim.teams[tt]:
			if q.benched:
				continue
			info.players.append([tt, q.number, q.pos.x, q.pos.z, q == sim.holder, q.role, q.gaze.x, q.gaze.z,
					q.mark == null or q.mark_unseen <= 0.0])
	info.blind = []
	for q: PlayerState in sim.teams[d]:
		if q.benched or q.mark == null or q.role == "mark" or sim.defence[d] == "zone":
			continue
		var back_to_disc := sim.holder != null and not sim.in_view(q, sim.holder.pos)
		if q.mark_unseen > 0.0 or back_to_disc:
			info.blind.append([q.mark.number, back_to_disc])
	var h := sim.holder
	if h != null:
		info.holder = h.number
		info.holder_team = h.team
		info.holder_at = Vector2(h.pos.x, h.pos.z)
		info.to_goal = Field.GOAL_LINE - h.pos.x * float(sim.dir[h.team])
		info.sideline = Field.HALF_W - absf(h.pos.z)
		info.options = options(sim, h)
	info.wind = wind_word(sim.wind, float(sim.dir[o]))
	info.moves = moves(sim, t, info.options)
	info.ideas = ideas(info)
	info.drills = drills(info)
	return info

static func moves(sim: UltimateMatch, t: int, opts: Array) -> Array:
	var out: Array = []
	var dirx := float(sim.dir[sim.offence])
	var h := sim.holder
	var by_num := {}
	for op: Dictionary in opts:
		by_num[int(op.number)] = op
	if sim.offence == t:
		for q: PlayerState in sim.teams[t]:
			if q.benched:
				continue
			if q == h:
				if opts.is_empty():
					out.append({"number": q.number, "idx": q.idx, "text": "Hold on: pivot and look again", "value": 1.0})
				else:
					var b: Dictionary = opts[0]
					out.append({"number": q.number, "idx": q.idx, "value": maxf(float(b.value), 1.0),
							"text": "Throw to #%d: %s, %+d m, %.0f m clear%s" % [b.number, b.kind, int(b.gain), b.sep,
							", a break" if b.brk else ""]})
				continue
			if h == null:
				continue
			var mine := 99.0
			var def_at := Vector3.INF
			for r: PlayerState in sim.teams[1 - t]:
				if not r.benched and r.pos.distance_to(q.pos) < mine:
					mine = r.pos.distance_to(q.pos)
					def_at = r.pos
			var open_z := -signf(sim.mark_side().z) if absf(sim.mark_side().z) > 0.1 else signf(-q.pos.z)
			var cuts := {"deep": Vector3(dirx * 14.0, 0, 0), "under": Vector3(-dirx * 8.0, 0, open_z * 2.0),
					"across": Vector3(dirx * 3.0, 0, open_z * 9.0)}
			var best_c := ""
			var best_v := -1e9
			var best_room := 0.0
			for c: String in cuts:
				var at: Vector3 = q.pos + cuts[c]
				if absf(at.z) > Field.pitch_w - 1.5 or absf(at.x) > Field.pitch_l - 1.0:
					continue
				var room := 99.0
				for r: PlayerState in sim.teams[1 - t]:
					if not r.benched:
						room = minf(room, r.pos.distance_to(at))
				var gain := (at.x - h.pos.x) * dirx
				var v := minf(room, 10.0) * 1.5 + clampf(gain, -10.0, 30.0) * 0.3
				if v > best_v:
					best_v = v
					best_c = c
					best_room = room
			var op: Dictionary = by_num.get(q.number, {})
			if not op.is_empty() and op.kind == "open":
				out.append({"number": q.number, "idx": q.idx, "value": float(op.value) * 0.9,
						"text": "She is open now (%+d m): be ready for it, then go on" % int(op.gain)})
			elif best_c != "":
				out.append({"number": q.number, "idx": q.idx, "value": best_v,
						"text": "Cut %s: %.0f m of room there, her defender %.0f m off now" % [best_c, best_room, mine]})
	else:
		for q: PlayerState in sim.teams[t]:
			if q.benched:
				continue
			if q.role == "mark" and h != null:
				out.append({"number": q.number, "idx": q.idx, "value": 4.0 + (2.0 if not opts.is_empty() and opts[0].kind == "open" else 0.0),
						"text": "Mark the thrower #%d: force %s, a hand on the break" % [h.number, sim.force_now(t)]})
				continue
			var a: PlayerState = q.mark
			if sim.defence[t] == "zone" or a == null:
				out.append({"number": q.number, "idx": q.idx, "value": 2.0,
						"text": "Hold your zone spot (%s): close on whoever comes into it" % (q.zone_role if q.zone_role != "" else "zone")})
				continue
			var op: Dictionary = by_num.get(a.number, {})
			var off_d := q.pos.distance_to(a.pos)
			if not op.is_empty() and op.kind != "covered":
				out.append({"number": q.number, "idx": q.idx, "value": float(op.value) + off_d,
						"text": "Close down #%d: %s for the thrower (%+d m), you %.0f m off" % [a.number, op.kind, int(op.gain), off_d]})
			else:
				out.append({"number": q.number, "idx": q.idx, "value": off_d * 0.5,
						"text": "Stay goal side of #%d (%.0f m off)" % [a.number, off_d]})
	out.sort_custom(func(x: Dictionary, y: Dictionary) -> bool: return float(x.value) > float(y.value))
	return out

static func options(sim: UltimateMatch, h: PlayerState) -> Array:
	var out: Array = []
	var dirx := float(sim.dir[h.team])
	for q: PlayerState in sim.teams[h.team]:
		if q == h or q.benched:
			continue
		var sep := 99.0
		for r: PlayerState in sim.teams[1 - h.team]:
			if not r.benched:
				sep = minf(sep, r.pos.distance_to(q.pos))
		var gain := (q.pos.x - h.pos.x) * dirx
		var dist := Vector2(q.pos.x - h.pos.x, q.pos.z - h.pos.z).length()
		var lane := sim.lane_open(h.pos, q.pos, WINDUP)
		var brk := sim.is_break(h.pos, q.pos)
		var kind := "covered"
		if lane and sep >= OPEN_SEP:
			kind = "open"
		elif lane or sep >= TIGHT_SEP * 2.0:
			kind = "tight"
		var value := clampf(gain, -12.0, 40.0) * 0.6 + minf(sep, 6.0) * 2.0 + (6.0 if lane else -6.0) \
				- maxf(dist - 30.0, 0.0) * 0.4 - (3.0 if brk else 0.0)
		out.append({"number": q.number, "x": q.pos.x, "z": q.pos.z, "gain": gain, "dist": dist, "sep": sep,
				"lane": lane, "brk": brk, "kind": kind, "value": value})
	out.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return a.value > b.value)
	return out

static func wind_word(w: Vector3, dirx: float) -> String:
	var s := Vector2(w.x, w.z).length()
	if s < 1.5:
		return ""
	var along := w.x * dirx
	var how := "strong " if s >= 6.0 else ("light " if s < 3.0 else "")
	if absf(along) >= absf(w.z):
		return how + ("downwind" if along > 0 else "upwind")
	return how + "crosswind"

static func ideas(info: Dictionary) -> Array:
	var out: Array = []
	var off: bool = info.on_offence
	var zone: bool = info.defence == "zone"
	var blind: Array = info.get("blind", [])
	if off and not zone:
		var nums := blind.map(func(b: Array) -> String: return "#%d" % b[0])
		out.append(["Watch the defenders' heads" if nums.is_empty() else "Lost: %s" % ", ".join(nums),
				("A defender sees in front of her, not behind. When she looks at the disc, her cutter behind her is "
				+ "out of sight: cut then, into the side her back is to. When she looks round for her cutter, the "
				+ "thrower is out of sight: throw into the space.") if nums.is_empty() else
				("These cutters' defenders cannot see them (lines on the field show where each defender looks): "
				+ "cut now, into the side her back is to; the thrower leads them into the space.")])
	elif not off and not zone:
		out.append(["See both: the disc and your attacker", "Stand off the line between them, side on, so your eyes take "
				+ "in the thrower and your attacker together. Turn your back on either and she walks behind you, or "
				+ "the throw goes into the space."])
	if off:
		if int(info.stall) >= 6:
			out.append(["Stall %d: reset" % info.stall, "Late in the count, take the safe throw: the dump steps behind or "
					+ "across the mark, the thrower pivots to her. Do not force the long one."])
		if zone:
			out.append(["Against the zone: move it side to side", "Each swing makes the cup run. Swing early and often; "
					+ "the popper in the gap behind the cup opens as the cup shifts, and a hammer over it is the last resort."])
			out.append(["Hit the popper", "Look through the cup first: a quick inside throw to the popper gains more than "
					+ "any swing, before the cup can close."])
		else:
			if info.play == "vertical":
				out.append(["Cut from the stack, one at a time", "The front of the stack cuts into the open lane, then "
						+ "clears out of the way so the next cutter has room. Fake one way, cut the other."])
			elif info.play == "horizontal":
				out.append(["Ho stack: attack the space in front", "Cutters go under and away from the handlers; the "
						+ "handlers swing to change the angle and keep the cutters' lanes open."])
			out.append(["Throw to the open side", "The mark forces %s: the open side is the easy one. A break "
					% info.force + "throw (around the mark) is for when the open side is shut."])
		if info.has("sideline") and float(info.sideline) < 5.0:
			out.append(["On the sideline", "Trapped against the line, swing back to the middle at once, or go up the "
					+ "line before the trap closes."])
		if info.has("to_goal") and float(info.to_goal) < 15.0 and float(info.to_goal) > 0.0:
			out.append(["Near the end zone", "Short and patient: an isolation or a side stack, one cutter at a time "
					+ "into a cleared space; no hucks."])
	else:
		if zone:
			out.append(["In the cup: keep it from the popper", "Close the gap the popper wants as the disc swings; the "
					+ "wings shut the sideline throw, the deep takes anything long."])
		else:
			out.append(["Mark: hold the force", "Stay on the force side, a step off, arms wide and low to stop the break; "
					+ "count steadily. Let the open-side throw go, not the break."])
			out.append(["Deep defence: stay between her and the goal", "Play a step off your cutter on the goal side; "
					+ "give the short cut, take the deep one away, and still make the play on the disc."])
		if info.has("sideline") and float(info.sideline) < 5.0:
			out.append(["Trap them on the line", "The disc is near the sideline: force it there and the field is half "
					+ "as wide; the cutters can only come back toward the middle."])
	if str(info.wind) != "":
		var w := str(info.wind)
		if w.ends_with("upwind"):
			out.append(["Upwind", "Low, flat, short throws; fewer hucks. The disc rises into the wind: aim lower."])
		elif w.ends_with("downwind"):
			out.append(["Downwind", "The disc floats and carries: a huck goes far, so lead the receiver less and do not "
					+ "over-throw."])
		else:
			out.append(["Crosswind", "Throw so the wind carries the disc back to the receiver, not away from her."])
	return out

static func drills(info: Dictionary) -> Array:
	var ids: Array = []
	var off: bool = info.on_offence
	if info.defence == "zone":
		ids += (["p_cup_pop", "p_swings", "p_wall_throw", "p_cupmove_o"] if off else ["p_cup_def", "p_wall", "p_cupmove"])
	else:
		if off:
			ids += ["p_leg_cut", "p_you_cut", "p_triangle"] if info.play != "horizontal" else ["p_triangle", "p_moving_recv"]
			if int(info.stall) >= 6:
				ids.push_front("p_moving_recv")
		else:
			ids += ["p_walk_def", "p_mark_drill", "p_deep_def", "p_defence_drill"]
	if info.has("sideline") and float(info.sideline) < 5.0:
		ids.push_front("p_trap_o" if off else "p_trap")
	if info.has("to_goal") and float(info.to_goal) > 40.0 and off:
		ids.append("p_deep_cut")
	var out: Array = []
	for id in ids:
		if out.size() >= 3:
			break
		var name := ""
		for row: Array in GameMenu.TEAM_LINES:
			if row[0] == id:
				name = row[1]
		if name != "" and not out.any(func(r: Array) -> bool: return r[0] == id):
			out.append([id, name])
	return out
