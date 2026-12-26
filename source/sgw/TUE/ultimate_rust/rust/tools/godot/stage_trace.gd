# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
extends SceneTree
var buf := StreamPeerBuffer.new()

func put_v(v: Vector3) -> void:
	buf.put_float(v.x); buf.put_float(v.y); buf.put_float(v.z)

func put_s(s: String) -> void:
	var b := s.to_utf8_buffer()
	buf.put_u16(b.size())
	buf.put_data(b)

func pid(p) -> int:
	return -1 if p == null else int(p.team) * 7 + int(p.idx)

func put_player_extras(p: PlayerState) -> void:
	put_s(p.cheer); buf.put_64(p.cheer_n); buf.put_double(p.lift); put_v(p.steer)
	buf.put_u8(1 if p.sprint else 0); buf.put_u8(1 if p.benched else 0); put_v(p.cheer_face)

func record(m: UltimateMatch, rngs: Array, tick: int, script: Variant, kind: String) -> PackedByteArray:
	buf.clear()
	buf.put_32(tick)
	buf.put_double(m.clock)
	buf.put_64(int(m.phase))
	buf.put_double(m.phase_time)
	buf.put_64(m.offence)
	buf.put_64(m.score[0])
	buf.put_64(m.score[1])
	buf.put_64(pid(m.holder))
	buf.put_64(pid(m.thrower))
	put_v(m.disc.pos); put_v(m.disc.vel); put_v(m.disc.normal); put_v(m.disc.ang)
	buf.put_double(m.disc.time)
	put_s(str(m.call.get("kind", "")))
	buf.put_64(m.calls_made)
	for r in rngs:
		buf.put_64(r.state)
	for team in m.teams:
		for p in team:
			put_v(p.pos); put_v(p.vel); put_v(p.goal)
			put_s(p.role)
			buf.put_double(p.timer); buf.put_double(p.energy); buf.put_double(p.air)
	for team in m.teams:
		for p in team:
			put_player_extras(p)
	buf.put_64(int(m.stats.throws)); buf.put_64(m.layouts); buf.put_double(m.windup_left)
	buf.put_64(m.cannot_catch.size())
	for p in m.cannot_catch:
		buf.put_64(pid(p))
	buf.put_u8(0 if m.release == null else 1)
	if m.release != null:
		buf.put_double(m.release.speed); buf.put_double(m.release.flight_time); put_v(m.release.arrival)
		buf.put_64(m.release.path.size())
	if kind == "demo":
		var d: DemoPlay = script
		buf.put_double(d.t); buf.put_u8(1 if d.thrown else 0); buf.put_double(d.caught_at); buf.put_u8(1 if d.done else 0)
		put_s(d.failed); put_v(d.nail); buf.put_double(d.bows[0]); buf.put_double(d.bows[1]); put_s(d.caption())
	else:
		var s: IntroPlay = script
		buf.put_double(s.t); buf.put_double(s.pre); buf.put_double(s.after); buf.put_double(s.walked)
		buf.put_double(s.laid_out); buf.put_double(s.huck_at); buf.put_double(s.pile_next); put_v(s.pile_at)
		put_s(s.stage); buf.put_u8(1 if s.frozen else 0); buf.put_u8(1 if s.done else 0); put_s(s.failed)
		buf.put_64(s.divers); buf.put_64(s.piled.size()); buf.put_64(s.bench_placed); buf.put_64(s.bench_kneel)
		buf.put_64(s.throws.size()); buf.put_64(s.runs.size()); buf.put_64(pid(s.pass_to)); buf.put_64(pid(s.off_balance))
		buf.put_64(s.chase.size()); buf.put_double(s.lead()); put_s(s.caption())
		buf.put_64(s.bench.size())
		for b in s.bench:
			put_v(b.pos); put_v(b.vel); put_v(b.goal); put_s(b.cheer); buf.put_64(b.cheer_n); buf.put_double(b.lift)
			buf.put_double(b.energy)
	return buf.data_array.duplicate()

func _init() -> void:
	var a := OS.get_cmdline_user_args()
	var kind: String = a[0]
	var seed_value := int(a[1])
	var human := int(a[2])
	var ticks := int(a[3])
	var hash_out := FileAccess.open(a[4], FileAccess.WRITE)
	var bin: FileAccess = null
	if a.size() > 5:
		bin = FileAccess.open(a[5], FileAccess.WRITE)
		bin.store_buffer("VST1".to_utf8_buffer())
	var m := UltimateMatch.new(seed_value, human)
	m.async_ai = false
	var script: Variant = DemoPlay.new(m) if kind == "demo" else IntroPlay.new(m)
	script.setup()
	var rngs := [m.rng, m.body_rng, m.pull_rng, m.pose_rng, m.poach_rng, m.box_rng, m.deflect_rng]
	var n := 0
	for t in ticks:
		script.tick(UltimateMatch.DT)
		if script.sim_steps():
			m.step(UltimateMatch.DT)
		var rec := record(m, rngs, t, script, kind)
		var hc := HashingContext.new()
		hc.start(HashingContext.HASH_SHA256)
		hc.update(rec)
		hash_out.store_line("%d %s" % [t, hc.finish().hex_encode().substr(0, 16)])
		if bin != null:
			bin.store_32(rec.size()); bin.store_buffer(rec)
		n += 1
		if script.done:
			script.restore()
			var rec2 := record(m, rngs, -1, script, kind)
			var hc2 := HashingContext.new()
			hc2.start(HashingContext.HASH_SHA256)
			hc2.update(rec2)
			hash_out.store_line("-1 %s" % hc2.finish().hex_encode().substr(0, 16))
			if bin != null:
				bin.store_32(rec2.size()); bin.store_buffer(rec2)
			break
	hash_out.store_line("end %d %s %s" % [n, script.done, script.failed])
	hash_out.close()
	print("stage_trace: ", kind, " seed ", seed_value, " ", n, " ticks, done ", script.done, " failed '", script.failed, "' score ", m.score)
	quit(0)
