# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

class_name GameRecord
extends RefCounted

const VERSION := 1
const RATE := 15.0
const EVERY := 8
const EXT := "vugame"
const MIN_TIME := 30.0

var on := false
var frames: Array = []
var casts: Array = []
var header := {}
var _tick := 0
var _cast_key := ""
var _stats0 := {}

func begin(sim: UltimateMatch, mode: String, who: String) -> void:
	frames = []
	casts = []
	_tick = 0
	_cast_key = ""
	_stats0 = sim.stats.duplicate(true)
	sim.pstats = {}
	sim.point_log = []
	var w := sim.wind_base
	header = {"version": VERSION, "date": Time.get_datetime_string_from_system(false, true), "mode": mode,
			"names": sim.names.duplicate(), "who": who, "game_to": sim.game_to(), "rate": RATE,
			"wind": "%.0f m/s" % w.length() if w.length() > 0.1 else "no wind", "defence": sim.defence.duplicate()}
	on = true

func tick(sim: UltimateMatch) -> void:
	if not on:
		return
	var key := "%s %s %s %d %d" % [sim.pickup, str(sim.line_on), str(sim.squad_on), sim.pickup_changes, sim.line_changes]
	if key != _cast_key:
		_cast_key = key
		casts.append(cast(sim, frames.size()))
	_tick += 1
	if _tick % EVERY == 0:
		frames.append(frame(sim))

func length() -> float:
	return frames.size() / RATE


static func _idx(p: PlayerState) -> int:
	return -1 if p == null else p.team * UltimateMatch.PLAYERS + p.idx


static func _who(sim: UltimateMatch, i: int) -> PlayerState:
	return null if i < 0 else sim.teams[i / UltimateMatch.PLAYERS][i % UltimateMatch.PLAYERS]

static func frame(sim: UltimateMatch) -> Dictionary:
	var p := PackedFloat32Array()
	var roles := PackedStringArray()
	for t in 2:
		for q: PlayerState in sim.teams[t]:
			p.append_array([q.pos.x, q.pos.y, q.pos.z, q.vel.x, q.vel.z, q.air, 1.0 if q.benched else 0.0, q.knew_at])
			roles.append(q.role + "|" + q.zone_role)
	var d := sim.disc
	return {"p": p, "r": roles, "d": PackedFloat32Array([d.pos.x, d.pos.y, d.pos.z, d.vel.x, d.vel.y, d.vel.z,
			d.normal.x, d.normal.y, d.normal.z, d.time]),
			"ph": sim.phase, "h": _idx(sim.holder), "rc": _idx(sim.receiver), "pv": sim.pivot, "wb": _idx(sim.windup_by),
			"wk": sim.windup_kind, "wl": sim.windup_left, "c": PackedInt32Array([sim.windups, sim.fakes, sim.layouts, sim.jumps,
			sim.interceptions, sim.greatests, sim.stats.throws, sim.offence, 1 if sim.is_pull else 0, sim.score[0], sim.score[1],
			sim.dir[0], sim.dir[1]]), "lb": _idx(sim.layout_by), "jb": _idx(sim.jump_by), "ab": _idx(sim.air_by),
			"al": sim.air_left, "st": sim.stall, "mp": [sim.mark_pose[0], sim.mark_pose[1]], "clock": sim.clock}

static func cast(sim: UltimateMatch, at: int) -> Dictionary:
	var squads: Array = [[], []]
	for t in 2:
		for e: Dictionary in sim.squads[t]:
			squads[t].append({"look": e.get("look", ""), "style": e.get("style", ""), "height": e.get("height", 1.68),
					"lefty": e.get("lefty", false), "number": e.get("number", 0)})
	var players: Array = [[], []]
	for t in 2:
		for q: PlayerState in sim.teams[t]:
			players[t].append([q.number, q.height, q.lefty])
	return {"at": at, "pickup": sim.pickup, "line_on": sim.line_on.duplicate(), "squad_on": sim.squad_on.duplicate(true),
			"squads": squads, "players": players}

static func apply_cast(sim: UltimateMatch, c: Dictionary) -> void:
	sim.pickup = c.pickup
	sim.line_on = (c.line_on as Array).duplicate()
	sim.squad_on = (c.squad_on as Array).duplicate(true)
	sim.squads = (c.squads as Array).duplicate(true)
	for t in 2:
		for i in UltimateMatch.PLAYERS:
			var q: PlayerState = sim.teams[t][i]
			var a: Array = c.players[t][i]
			q.number = int(a[0])
			q.height = float(a[1])
			q.lefty = bool(a[2])
	sim.pickup_changes += 1
	sim.line_changes += 1

static func apply(sim: UltimateMatch, f: Dictionary, g: Dictionary, u: float) -> void:
	var p: PackedFloat32Array = f.p
	var p2: PackedFloat32Array = g.p
	var roles: PackedStringArray = f.r
	var k := 0
	for t in 2:
		for q: PlayerState in sim.teams[t]:
			var o := k * 8
			q.pos = Vector3(p[o], p[o + 1], p[o + 2]).lerp(Vector3(p2[o], p2[o + 1], p2[o + 2]), u)
			q.vel = Vector3(p[o + 3], 0.0, p[o + 4])
			q.air = p[o + 5]
			q.benched = p[o + 6] > 0.5
			q.knew_at = p[o + 7]
			var rz := roles[k].split("|")
			q.role = rz[0]
			q.zone_role = rz[1] if rz.size() > 1 else ""
			k += 1
	var d: PackedFloat32Array = f.d
	var d2: PackedFloat32Array = g.d
	sim.disc.pos = Vector3(d[0], d[1], d[2]).lerp(Vector3(d2[0], d2[1], d2[2]), u)
	sim.disc.vel = Vector3(d[3], d[4], d[5])
	sim.disc.normal = Vector3(d[6], d[7], d[8]).lerp(Vector3(d2[6], d2[7], d2[8]), u).normalized()
	sim.disc.time = d[9]
	sim.phase = f.ph
	sim.holder = _who(sim, f.h)
	sim.receiver = _who(sim, f.rc)
	sim.pivot = f.pv
	sim.windup_by = _who(sim, f.wb)
	sim.windup_kind = f.wk
	sim.windup_left = f.wl
	sim.pending = null
	var c: PackedInt32Array = f.c
	sim.windups = c[0]
	sim.fakes = c[1]
	sim.layouts = c[2]
	sim.jumps = c[3]
	sim.interceptions = c[4]
	sim.greatests = c[5]
	sim.stats.throws = c[6]
	sim.offence = c[7]
	sim.is_pull = c[8] == 1
	sim.score = [c[9], c[10]] as Array[int]
	sim.dir = [c[11], c[12]] as Array[int]
	sim.layout_by = _who(sim, f.lb)
	sim.jump_by = _who(sim, f.jb)
	sim.air_by = _who(sim, f.ab)
	sim.air_left = f.al
	sim.stall = f.st
	sim.mark_pose = (f.mp as Array).duplicate()
	sim.clock = f.clock

func save(sim: UltimateMatch, dir_path: String, finished: bool) -> String:
	if not on:
		return ""
	on = false
	if length() < MIN_TIME or dir_path == "":
		return ""
	if DirAccess.make_dir_recursive_absolute(dir_path) != OK and not DirAccess.dir_exists_absolute(dir_path):
		return ""
	header["finished"] = finished
	header["score"] = sim.score.duplicate()
	header["length"] = length()
	var stamp := String(header.date).replace(":", "").replace("-", "").replace(" ", "_").substr(0, 13)
	var base := "%s_%s_%d-%d_%s" % [stamp, header.mode, sim.score[0], sim.score[1], "final" if finished else "unfinished"]
	var path := dir_path.path_join(base + "." + EXT)
	var fa := FileAccess.open_compressed(path, FileAccess.WRITE, FileAccess.COMPRESSION_ZSTD)
	if fa == null:
		return ""
	fa.store_var({"header": header, "casts": casts, "frames": frames})
	fa.close()
	var tf := FileAccess.open(dir_path.path_join(base + ".txt"), FileAccess.WRITE)
	if tf != null:
		tf.store_string(summary(sim))
		tf.close()
	return path


static func load_file(path: String) -> Dictionary:
	var fa := FileAccess.open_compressed(path, FileAccess.READ, FileAccess.COMPRESSION_ZSTD)
	if fa == null:
		return {}
	var v: Variant = fa.get_var()
	fa.close()
	if not v is Dictionary or not (v as Dictionary).has("frames") or (v.frames as Array).size() < 2:
		return {}
	return v

static func list(dir_path: String) -> Array:
	var out: Array = []
	var da := DirAccess.open(dir_path)
	if da == null:
		return out
	var names: Array = []
	for n in da.get_files():
		if n.ends_with("." + EXT):
			names.append(n)
	names.sort()
	names.reverse()
	for n: String in names:
		var bits := n.get_basename().split("_")
		var line := n.get_basename()
		if bits.size() >= 5:
			var d := bits[0]
			line = "%s-%s-%s %s:%s   %s   %s%s" % [d.substr(0, 4), d.substr(4, 2), d.substr(6, 2), bits[1].substr(0, 2),
					bits[1].substr(2, 2), bits[2], bits[3], "" if bits[4] == "final" else "  (unfinished)"]
		out.append([dir_path.path_join(n), line])
	return out

func summary(sim: UltimateMatch) -> String:
	var st := sim.stats
	var d := func(k: String) -> int: return int(st.get(k, 0)) - int(_stats0.get(k, 0))
	var n: Array = header.names
	var L: Array = []
	L.append("VANCOUVER ULTIMATE: %s %d - %d %s%s" % [n[0], sim.score[0], sim.score[1], n[1],
			"" if header.get("finished", false) else "  (left unfinished)"])
	L.append("%s, %s, game to %d, %s; %s" % [String(header.mode).capitalize(), header.date, int(header.game_to),
			header.wind, header.who])
	var secs := int(length())
	L.append("Played: %d:%02d" % [secs / 60, secs % 60])
	L.append("")
	L.append("POINTS")
	for i in sim.point_log.size():
		var e: Dictionary = sim.point_log[i]
		var len_s := int(float(e.end) - float(e.start))
		L.append("  %2d. %-8s %2d-%-2d  #%d from #%d   %d:%02d, %d throws, %d turnovers%s" % [i + 1, n[int(e.team)],
				e.score[0], e.score[1], int(e.by), int(e.from), len_s / 60, len_s % 60, int(e.throws), int(e.turnovers),
				("   (" + String(e.play) + ")") if String(e.play) != "" else ""])
	L.append("")
	L.append("TEAMS%s%-10s%-10s" % [" ".repeat(25), n[0], n[1]])
	var rows := [["Goals", "goals%d"], ["Throws", "throws%d"], ["Turnovers", "t_team%d"], ["Long throws (30 m+)", "len%d_long"],
			["Distance pulls", "pull_distance%d"], ["Rolling pulls", "pull_roll%d"]]
	for r: Array in rows:
		L.append("  %-28s%-10d%-10d" % [r[0], d.call(r[1] % 0), d.call(r[1] % 1)])
	var comp := [0, 0]
	var blocks := [0, 0]
	for k: String in sim.pstats:
		var t := int(k.get_slice("#", 0))
		comp[t] += int(sim.pstats[k].get("completions", 0))
		blocks[t] += int(sim.pstats[k].get("blocks", 0))
	var thr := [d.call("throws0"), d.call("throws1")]
	L.append("  %-28s%-10s%-10s" % ["Completed", "%d (%d%%)" % [comp[0], 100 * comp[0] / maxi(thr[0], 1)],
			"%d (%d%%)" % [comp[1], 100 * comp[1] / maxi(thr[1], 1)]])
	L.append("  %-28s%-10d%-10d" % ["Blocks (D)", blocks[0], blocks[1]])
	var causes := {}
	for k: String in st:
		for t in 2:
			var pre := "t%d_" % t
			if k.begins_with(pre):
				var c := k.substr(pre.length())
				if not causes.has(c):
					causes[c] = [0, 0]
				causes[c][t] += d.call(k)
	if not causes.is_empty():
		L.append("  Turnovers by how:")
		var says := {"on": "thrown away", "out": "out of bounds", "hand": "hand block", "cup": "cup block", "block": "blocked",
				"interception": "intercepted", "drop": "dropped", "dropped": "dropped", "stall": "stalled",
				"caught": "caught out of bounds", "foot": "foot block"}
		for c: String in causes:
			if causes[c][0] + causes[c][1] > 0:
				L.append("    %-26s%-10d%-10d" % [says.get(c, c), causes[c][0], causes[c][1]])
	for t in 2:
		L.append("")
		L.append("%s PLAYERS        goals assists catches throws completed turnovers drops blocks big-plays" % String(n[t]).to_upper())
		var keys: Array = sim.pstats.keys().filter(func(k: String) -> bool: return k.begins_with("%d#" % t))
		keys.sort_custom(func(a: String, b: String) -> bool: return int(a.get_slice("#", 1)) < int(b.get_slice("#", 1)))
		for k: String in keys:
			var e: Dictionary = sim.pstats[k]
			L.append("  #%-14s %5d %7d %7d %6d %9d %9d %5d %6d %9d" % [k.get_slice("#", 1), e.get("goals", 0), e.get("assists", 0),
					e.get("catches", 0), e.get("throws", 0), e.get("completions", 0), e.get("turnovers", 0) + e.get("stalled", 0),
					e.get("drops", 0), e.get("blocks", 0), e.get("big plays", 0)])
	return "\n".join(L) + "\n"

static func screen_lines(sim: UltimateMatch, stats0: Dictionary) -> Array:
	var out: Array = []
	for t in 2:
		var thr := int(sim.stats.get("throws%d" % t, 0)) - int(stats0.get("throws%d" % t, 0))
		var tov := int(sim.stats.get("t_team%d" % t, 0)) - int(stats0.get("t_team%d" % t, 0))
		var comp := 0
		var blk := 0
		var best := ""
		var best_n := 0
		for k: String in sim.pstats:
			if k.begins_with("%d#" % t):
				var e: Dictionary = sim.pstats[k]
				comp += int(e.get("completions", 0))
				blk += int(e.get("blocks", 0))
				var g := int(e.get("goals", 0)) + int(e.get("assists", 0))
				if g > best_n:
					best_n = g
					best = "#%s %d goals, %d assists" % [k.get_slice("#", 1), e.get("goals", 0), e.get("assists", 0)]
		out.append("%s %d:  %d throws, %d%% completed, %d turnovers, %d blocks%s" % [sim.names[t], sim.score[t], thr,
				100 * comp / maxi(thr, 1), tov, blk, ("   ·   " + best) if best != "" else ""])
	return out


func stats_at_start() -> Dictionary:
	return _stats0
