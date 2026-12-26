# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
extends SceneTree

var out: FileAccess


func put_v(v: Vector3) -> void:
	out.store_float(v.x)
	out.store_float(v.y)
	out.store_float(v.z)


func put_s(s: String) -> void:
	var b := s.to_utf8_buffer()
	out.store_16(b.size())
	out.store_buffer(b)


func pid(p) -> int:
	return -1 if p == null else int(p.team) * 7 + int(p.idx)

func hs(a: int, b: int) -> int:
	var x := (a * 48271 + b * 69621 + 12345) % 2147483647
	return (x * 48271 + 7) % 2147483647


func ground(k: int, n: int) -> Vector3:
	var ang := deg_to_rad(float(k % 360))
	var mag := minf(1.0, 0.4 + float(n % 7) / 10.0)
	return Vector3(cos(ang) * mag, 0.0, sin(ang) * mag)


func drive(m: UltimateMatch, s0: int, t: int) -> void:
	if m.human_team < 0:
		return
	if m.multi():
		for i in m.seats.size():
			if m.seat_plays(i) or m.huddle_open:
				m.seat_in(i)
				drive_one(m, s0 + i * 100003, t, int(m.seats[i].team))
				m.seat_out()
	elif m.two_players():
		for tm: int in [m.human_team, m.human_team2]:
			m.acting = tm
			drive_one(m, s0 + tm * 100003, t, tm)
		m.acting = -1
	else:
		drive_one(m, s0, t, m.human_team)


func drive_one(m: UltimateMatch, s: int, t: int, ht: int) -> void:
	if m.phase == UltimateMatch.Phase.PICKUP and m.phase_time >= 5.0 and m.receiver != null and t % 30 == 0:
		m.receiver.goal = Vector3(m.disc.pos.x, 0, m.disc.pos.z)
	if m.huddle_open:
		var u := t % 300
		if u >= 10 and u < 110:
			m.breathe(UltimateMatch.DT)
		if u == 20:
			m.huddle_line(1 if hs(s, t) % 2 == 0 else -1)
		if u == 40:
			m.huddle_choose("Y" if hs(s, t + 1) % 2 == 0 else "B")
		if u == 150:
			m.huddle_ready()
		return
	var on_o: bool = m.offence == ht
	var k1 := hs(s, t / 90 + 1000)
	var stick := Vector3.ZERO if k1 % 5 == 0 else ground(k1, k1 / 7)
	if m.human != null and not on_o:
		m.human.steer = stick
		m.human_bid = k1 % 3 == 0
		if t % 150 == 70:
			if m.human_dive(Vector3.ZERO, true) or m.human_dive(stick, false):
				pass
		if t % 150 == 110:
			m.human_jump()
	else:
		m.human_bid = false
	if on_o:
		var seat: PlayerState = m.seat_for(ht)
		if seat != null:
			seat.steer = stick
	if m.phase == UltimateMatch.Phase.LINE_UP and m.pull_aiming and m.pulling_team() == ht and m.pull_mine():
		if t % 20 == 0:
			m.pull_choose(1 if hs(s, t / 20) % 2 == 0 else -1)
		if m.pull_self:
			m.aim_pull(ground(k1, 3) * 0.05)
		if t % 97 == 0:
			var k2 := hs(s, t)
			m.user_pull(Vector3.INF if k2 % 2 == 0 else Vector3(30.0 * float(k2 % 3 - 1), 0.0, 10.0 * float(k2 % 5 - 2)))
	var holding: bool = m.phase == UltimateMatch.Phase.HOLD and on_o and m.holder != null and not m.ai_holds() \
			and m.acting_holds()
	if on_o and m.holder != null and t % 75 == 37:
		var cands: Array = []
		for q: PlayerState in m.teams[m.offence]:
			if not q.benched and q != m.holder:
				cands.append(q)
		if not cands.is_empty():
			m.call_cut(cands[hs(s, t) % cands.size()])
	if not holding:
		m.human_aiming = false
	else:
		var near: PlayerState = null
		var nd := 1.0e30
		for q: PlayerState in m.teams[m.offence]:
			if not q.benched and q != m.holder and m.lockable(q):
				var d := q.pos.distance_to(m.holder.pos)
				if d < nd:
					nd = d
					near = q
		var kv := hs(s, t)
		var aim := Vector3.ZERO
		var o := {}
		var kind := ""
		if m.practice == "throw" and m.tp_basket():
			aim = m.basket
			kind = ["backhand", "forehand", "hammer", "blade"][kv % 4]
			o = {"low": kv % 7 == 0}
		elif near != null:
			var opts := {}
			aim = m.lead_for(near, m.side_throw(near.pos), opts)
			var from := Vector3(m.holder.pos.x, 0, m.holder.pos.z)
			if aim.distance_to(from) > 60.0:
				aim = from + (aim - from).normalized() * 60.0
			aim.x = clampf(aim.x, -Field.pitch_l - UltimateMatch.LEAD_OUT, Field.pitch_l + UltimateMatch.LEAD_OUT)
			aim.z = clampf(aim.z, -Field.pitch_w - UltimateMatch.LEAD_OUT, Field.pitch_w + UltimateMatch.LEAD_OUT)
			kind = m.side_throw(aim)
			var w := (kv / 24) % 12
			o = {"to": near}
			if w == 1:
				o["floaty"] = 0.7
			elif w == 2:
				o["high"] = 1.0
			elif w == 3:
				o["low"] = true
			elif w == 4:
				kind = "cloud"
			elif w == 5:
				kind = "hammer"
			elif w == 6:
				o["fake_first"] = true
			elif w == 7:
				o["huck"] = true
			elif w == 8:
				var dt: Array = m.dump_throw()
				if not dt.is_empty():
					aim = dt[0]
					kind = dt[1]
					o = dt[2]
			elif w == 9:
				var over: Array = m.cloud_dump(aim, near)
				if not over.is_empty():
					aim = over[0]
					kind = "cloud"
					o = {"fake_first": false}
					if over[1] != null:
						o["to"] = over[1]
			elif w == 10:
				kind = "scoober"
			elif w == 11:
				m.user_fake_throw(["backhand", "forehand", "hammer"][kv % 3], kv % 2 == 0)
		if kind != "":
			m.human_aim = aim
			m.human_aiming = true
			if m.phase_time >= 0.5 and (kv % 24 == 0 or m.phase_time >= 5.0):
				if kv % 9 == 0 and m.phase_time < 5.0:
					m.user_fake_away(false)
				else:
					m.user_throw_opts(aim, kind, o)
	var kc := hs(s, t + 77)
	if not on_o:
		if t % 173 == 11:
			m.set_mark_pose(ht, ["strike", "tight", "deny_high"][kc % 3])
		if t % 401 == 13:
			m.call_deep(ht)
		if t % 409 == 17:
			m.call_poach(ht)
		if t % 419 == 19:
			m.call_switch(ht)
		if t % 197 == 3:
			m.call_up(ht)
		if t % 503 == 5:
			m.back_on_mark()
		if t % 331 == 7:
			m.call_force(ht, UltimateMatch.FORCES[kc % 4])
		if t % 757 == 9:
			m.call_defence_now(ht, "zone" if kc % 2 == 0 else "person")
		if t % 241 == 21:
			m.force_now(ht)
		if t % 263 == 23:
			m.human_to_nearest()
		if t % 457 == 25:
			m.cycle_human(1 if kc % 2 == 0 else -1)
		if t % 521 == 27 and m.human != null:
			var atts: Array = m.teams[1 - ht].filter(func(q: PlayerState) -> bool: return not q.benched)
			if not atts.is_empty():
				m.choose_mark(atts[kc % atts.size()])
		if t % 613 == 29:
			m.run_set_play(ht, UltimateMatch.DEF_CALLS[kc % UltimateMatch.DEF_CALLS.size()])
	else:
		if t % 311 == 5:
			m.call_offence(ht, ["Y", "B", "A", "X"][kc % 4])
		if t % 1021 == 3:
			m.retract_call()
		if t % 701 == 31:
			m.run_set_play(ht, UltimateMatch.SET_PLAYS[kc % 4])
		if t % 907 == 33:
			m.call_play(ht, UltimateMatch.PLAYS[kc % 4])
		if t % 997 == 35:
			m.call_defence(1 - ht, "zone" if kc % 2 == 0 else "person")
	if t % 400 == 200:
		m.human_call()
	if m.human_answers() and t % 13 == 0:
		m.answer_call(hs(s, t / 13) % 3 != 0)
	if t % 1500 == 700:
		m.switch_human()


func apply_flags(m: UltimateMatch, fl: String) -> void:
	m.pull_self = "p" in fl
	m.thrower_ctrl = "t" in fl
	m.own_want = "o" in fl
	m.own_slot = 3 if "O" in fl else 0
	m.realism = 0.5 if "r" in fl else (1.0 if "R" in fl else 0.0)
	m.game_speed = 0.5 if "f" in fl else 1.0
	if "N" in fl:
		m.ttb_ai = false
	if "G" in fl:
		m.ttb_gate = false
	if "w" in fl or "g" in fl:
		m.wind_mode = "gusting" if "g" in fl else "steady"
		m.wind_max = 2.0 if "l" in fl else (12.0 if "H" in fl else 8.0)
		m.apply_wind_setting()
	m.huddles = "h" in fl
	m.huddle_open = m.huddles and m.phase == UltimateMatch.Phase.LINE_UP
	if "2" in fl:
		m.human_team2 = 1 - maxi(m.human_team, 0)
		m.switch_human()

func drive_ttb(m: UltimateMatch, s: int, t: int) -> void:
	if not m.ttb or t % 15 != 3:
		return
	var kv := hs(s, t / 15 + 4000)
	var mode := kv % 6
	if m.ttb_done:
		if (kv / 6) % 4 == 0:
			m.pr_next()
		elif (kv / 6) % 4 == 1 and (kv / 24) % 3 == 0:
			m.pr_advance()
		return
	if mode <= 2 and m.ttb_ready():
		var pool: Array = []
		for i in m.ttb_rows.size():
			if m.ttb_goal(i) and not m.ttb_row_clear(i):
				pool.append(i)
		if not pool.is_empty():
			var i: int = pool[(kv / 6) % pool.size()]
			var r: Dictionary = ThrowBundle.ROWS[i]
			var live: Array = m.ttb_live(i)
			var ks: Array = []
			for k in live.size():
				if live[k] and not m.ttb_rows[i].done[k]:
					ks.append(k)
			var kk: int = ks[(kv / 77) % ks.size()]
			m.ttb_tries += 1
			if mode == 2 and ThrowBundle.is_band(r):
				m.ttb_credit_range(r.id, float(kk) / 4.0, float(kk + 1) / 4.0)
			else:
				m.ttb_credit(r.id, (float(kk) + 0.5) / 4.0 if ThrowBundle.is_band(r) else 0.0)
			return
	if mode == 3:
		var btn: String = ["backhand", "forehand", "hammer", "floater", "dump"][(kv / 6) % 5]
		var b := kv / 30
		var lt := float((b / 7) % 5) * 0.25
		var rt := float((b / 11) % 5) * 0.25
		var c: Array = ThrowBundle.classify(btn, b % 4 == 0, b % 4 == 1, (b / 4) % 3 == 0, (b / 12) % 7 == 0, lt, rt)
		m.ttb_tries += 1
		m.ttb_credit(c[0], c[1])
		if c[0] != "" and b % 3 == 0:
			m.ttb_credit_range(c[0], float((b / 13) % 5) * 0.25, c[1])
	elif mode == 4:
		var kinds := ["backhand", "forehand", "hammer", "cloud", "blade", "scoober", "upside_down_backhand", "push", "lefty_forehand"]
		var ck: Array = ThrowBundle.classify_keys(kinds[(kv / 6) % kinds.size()], (kv / 60) % 3 == 0, (kv / 180) % 3 == 0)
		m.ttb_tries += 1
		m.ttb_credit(ck[0], ck[1])
	else:
		if m.holder != null and m.phase == UltimateMatch.Phase.HOLD:
			m.user_throw_opts(m.basket, ["backhand", "forehand", "hammer"][(kv / 6) % 3], {"low": (kv / 18) % 2 == 0})


func _init() -> void:
	var a := OS.get_cmdline_user_args()
	var seed_value := int(a[0])
	var ticks := int(a[1])
	var mode: String = a[3] if a.size() > 3 else "match"
	out = FileAccess.open(a[2], FileAccess.WRITE)
	out.big_endian = false
	out.store_buffer("VUT3".to_utf8_buffer())
	var mp := mode.split(":")
	var side := -1
	var scripted := false
	if mp[0] == "human":
		side = int(mp[1])
		scripted = true
	elif mp[0] == "hpickup" or mp[0] == "hpickup_small":
		side = int(mp[1])
		scripted = true
	elif mp[0] == "seats":
		side = 0
		scripted = true
	elif mp[0] == "practices" or mp[0] == "practices2":
		side = 0
		scripted = true
	elif mp[0] == "ttb":
		side = int(mp[1])
		scripted = true
	elif mp[0] == "practice2":
		side = 0
		scripted = true
	elif mp[0] == "practice":
		side = 0
		if mp.size() > 3 and mp[3] != "ai":
			side = int(mp[3])
		scripted = not (mp.size() > 3 and mp[3] == "ai")
	var m := UltimateMatch.new(seed_value, side)
	m.async_ai = false
	if mp[0] == "human" and mp.size() > 2:
		apply_flags(m, mp[2])
	elif mp[0] == "wmatch":
		apply_flags(m, mp[1])
	elif (mp[0] == "hpickup" or mp[0] == "hpickup_small") and mp.size() > 2:
		apply_flags(m, mp[2])
	elif mp[0] == "ttb" and mp.size() > 2:
		m.ttb_device = "keys" if "k" in mp[2] else "pad"
		apply_flags(m, mp[2].replace("A", "").replace("k", ""))
	if mp[0] == "practice2" or mp[0] == "practices2":
		m.practice_two = true
	if mode == "pickup":
		m.start_pickup(false)
	elif mode == "pickup_small":
		m.start_pickup(true)
	elif mp[0] == "hpickup" or mp[0] == "hpickup_small":
		m.start_pickup(mp[0] == "hpickup_small")
	elif mp[0] == "seats":
		var lay: Array = {
			"a": [[0, 0, "both"], [1, 3, "both"]],
			"b": [[0, 1, "o"], [0, 3, "d"], [1, 1, "o"], [1, 3, "d"]],
			"c": [[0, 0, "both"], [0, 2, "both"], [0, 3, "both"], [1, 1, "both"], [1, 4, "both"], [1, 6, "both"]],
		}[mp[1]]
		var seats: Array = []
		for e: Array in lay:
			seats.append({"team": e[0], "slot": e[1], "line": e[2]})
		m.huddles = mp.size() > 2 and "h" in mp[2]
		m.huddle_open = m.huddles and m.phase == UltimateMatch.Phase.LINE_UP
		m.human_team = 0
		m.human_team2 = 1
		m.own_want = true
		m.seats = seats
		m.refresh_seats()
		m.switch_human()
	elif mp[0] == "practice" or mp[0] == "practice2":
		m.start_practice(mp[1], int(mp[2]))
	elif mp[0] == "ttb":
		m.start_ttb(mp.size() > 2 and "A" in mp[2])
	var every := int(mp[2]) if mp[0] == "practices" or mp[0] == "practices2" else 1
	var kinds: PackedStringArray = mp[3].split(",") if mp[0] == "practices" or mp[0] == "practices2" else PackedStringArray()
	var rngs := [m.rng, m.body_rng, m.pull_rng, m.pose_rng, m.poach_rng, m.box_rng, m.deflect_rng]
	for t in ticks:
		if (mp[0] == "practices" or mp[0] == "practices2") and t % every == 0:
			var kl := kinds[(t / every) % kinds.size()].split("@")
			m.start_practice(kl[0], int(kl[1]) if kl.size() > 1 else int(mp[1]))
		if mp[0] == "ttb":
			m.ttb_work(UltimateMatch.DT, false)
		if scripted:
			drive(m, seed_value, t)
		if mp[0] == "ttb":
			drive_ttb(m, seed_value, t)
		m.step()
		out.store_32(t)
		out.store_double(m.clock)
		out.store_64(int(m.phase))
		out.store_double(m.phase_time)
		out.store_64(m.offence)
		out.store_64(m.score[0])
		out.store_64(m.score[1])
		out.store_64(pid(m.holder))
		out.store_64(pid(m.thrower))
		put_v(m.disc.pos)
		put_v(m.disc.vel)
		put_v(m.disc.normal)
		put_v(m.disc.ang)
		out.store_double(m.disc.time)
		put_s(str(m.call.get("kind", "")))
		out.store_64(m.calls_made)
		for r in rngs:
			out.store_64(r.state)
		for team in m.teams:
			for p in team:
				put_v(p.pos)
				put_v(p.vel)
				put_v(p.goal)
				put_s(p.role)
				out.store_double(p.timer)
				out.store_double(p.energy)
				out.store_double(p.air)
		out.store_64(pid(m.human))
		out.store_64((1 if m.huddle_open else 0) | (2 if m.pull_aiming else 0) | (4 if m.human_aiming else 0)
				| (8 if m.pickup else 0) | (16 if m.two_players() else 0))
		out.store_64(m.practice_stats.get("completions", 0))
		out.store_64(m.practice_stats.get("turnovers", 0))
		out.store_64(m.practice_stats.get("goals", 0))
		out.store_64(m.pr_score.get("hits", 0))
		out.store_64(m.pr_score.get("misses", 0))
		out.store_double(m.session_time)
		put_s(m.practice)
		put_v(m.wind)
		out.store_double(m.gust)
		out.store_64(m.tp_turn)
		out.store_64(m.tp_scores.size())
		out.store_64((1 if m.ttb else 0) | (2 if m.ttb_done else 0) | (4 if m.level_next else 0) | (8 if m.ttb_advanced else 0))
		out.store_64(m.ttb_tries)
		out.store_64(m.ttb_rounds)
		out.store_64(m.ttb_changes)
		out.store_64(m.ttb_todo.size())
		out.store_double(m.ttb_next_in)
		var n_done := 0
		var n_live := 0
		for e: Dictionary in m.ttb_rows:
			for d: bool in e.done:
				if d:
					n_done += 1
			for pth: PackedVector3Array in e.paths:
				if not pth.is_empty():
					n_live += 1
		out.store_64(n_done)
		out.store_64(n_live)
		out.store_64(m.pr_points.size())
		var sum_pts := 0.0
		for q in m.pr_points:
			sum_pts += float(q)
		out.store_double(sum_pts)
		out.store_64(m.tp_hits_total())
		put_s(m.ttb_last)
	out.close()
	print("sim_trace: seed ", seed_value, " ", ticks, " ticks, score ", m.score, " clock ", m.clock)
	quit(0)
