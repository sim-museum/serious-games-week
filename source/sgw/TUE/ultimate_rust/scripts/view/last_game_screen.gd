# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

class_name LastGameScreen
extends Control

var data: Dictionary = {}
var font: Font

const BG := Color(0.04, 0.07, 0.06, 0.96)
const INK := Color(0.92, 0.95, 0.92)
const DIM := Color(0.62, 0.7, 0.64)
const GRID := Color(1, 1, 1, 0.12)
const DESIGN := Vector2(1600, 900)


func _ready() -> void:
	font = get_theme_default_font()
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_STOP


func show_game(d: Dictionary) -> void:
	data = d
	visible = true
	queue_redraw()


func _process(_delta: float) -> void:
	if visible:
		size = get_viewport_rect().size

func _bar_col(t: int) -> Color:
	var c := Color.html(str((data.get("cols", ["#eeeeee", "#8c1a26"]) as Array)[t]))
	if c.v < 0.3:
		c = Color(0.42, 0.44, 0.5)
	return c


func _text(at: Vector2, s: String, sz: int, col: Color, align := HORIZONTAL_ALIGNMENT_LEFT, w := -1.0) -> void:
	TextFit.draw(self, font, at, s, align, w, sz, col)


func _draw() -> void:
	var k := minf(size.x / DESIGN.x, size.y / DESIGN.y)
	draw_set_transform((size - DESIGN * k) * 0.5, 0.0, Vector2(k, k))
	draw_rect(Rect2(Vector2.ZERO, DESIGN), BG)
	if data.is_empty():
		_text(Vector2(0, 430), "No game finished yet", 34, INK, HORIZONTAL_ALIGNMENT_CENTER, DESIGN.x)
		_text(Vector2(0, 480), "any key: back", 16, DIM, HORIZONTAL_ALIGNMENT_CENTER, DESIGN.x)
		return
	var names: Array = data.names
	var score: Array = data.score
	_text(Vector2(0, 62), "%s %d  –  %d %s" % [names[0], score[0], score[1], names[1]], 40, INK, HORIZONTAL_ALIGNMENT_CENTER, DESIGN.x)
	_text(Vector2(0, 92), "%s  ·  %s" % [str(data.get("mode", "")).capitalize(), str(data.get("when", "")).replace("T", " ")], 15, DIM,
			HORIZONTAL_ALIGNMENT_CENTER, DESIGN.x)
	_goal_strip(Rect2(200, 112, 1200, 34))
	_teams(Rect2(40, 175, 740, 330))
	_turnovers(Rect2(820, 175, 740, 330))
	_players(Rect2(40, 535, 740, 335))
	_humans(Rect2(820, 535, 740, 335))
	_text(Vector2(0, 892), "any key or button: back", 13, DIM, HORIZONTAL_ALIGNMENT_CENTER, DESIGN.x)


func _panel(r: Rect2, title: String) -> void:
	draw_rect(r, Color(1, 1, 1, 0.04))
	draw_rect(r, Color(1, 1, 1, 0.15), false, 1.0)
	_text(r.position + Vector2(14, 26), title, 18, INK)

func _goal_strip(r: Rect2) -> void:
	var tl: Array = data.get("timeline", [])
	if tl.is_empty():
		return
	var n := tl.size()
	var w := minf(r.size.x / n, 60.0)
	var x0 := r.position.x + (r.size.x - w * n) * 0.5
	var prev := [0, 0]
	for i in n:
		var e: Array = tl[i]
		var t := 0 if int(e[1]) > int(prev[0]) else 1
		prev = [int(e[1]), int(e[2])]
		var cell := Rect2(Vector2(x0 + i * w + 2, r.position.y), Vector2(w - 4, r.size.y - 12))
		draw_rect(cell, _bar_col(t))
		_text(Vector2(cell.position.x, cell.end.y + 11), "%d-%d" % [prev[0], prev[1]], 10, DIM, HORIZONTAL_ALIGNMENT_CENTER, cell.size.x)

func _pair_rows(r: Rect2, rows: Array, top: float) -> void:
	var lw := 150.0
	var bw := r.size.x - lw - 90.0
	var rh := minf(46.0, (r.size.y - top - 14.0) / maxf(rows.size(), 1))
	for i in rows.size():
		var row: Array = rows[i]
		var y := r.position.y + top + i * rh
		_text(Vector2(r.position.x + 14, y + rh * 0.5 + 6), str(row[0]), 15, INK)
		var mx := maxf(maxf(float(row[1]), float(row[2])), 0.001)
		if row.size() > 3:
			mx = float(row[3])
		for t in 2:
			var v := float(row[1 + t])
			var by := y + 4 + t * (rh * 0.5 - 2)
			var bh := rh * 0.5 - 6
			draw_rect(Rect2(r.position.x + lw, by, bw, bh), GRID)
			draw_rect(Rect2(r.position.x + lw, by, bw * clampf(v / mx, 0.0, 1.0), bh), _bar_col(t))
			var shown := ("%d%%" % int(round(v))) if row.size() > 3 else str(int(round(v)))
			_text(Vector2(r.position.x + lw + bw + 8, by + bh - 2), shown, 13, INK)


func _teams(r: Rect2) -> void:
	_panel(r, "The two teams")
	var tm: Array = data.teams
	_legend(Vector2(r.end.x - 260, r.position.y + 24))
	_pair_rows(r, [["Goals", tm[0].goals, tm[1].goals], ["Throws", tm[0].throws, tm[1].throws],
			["Completed", tm[0].comp_pct, tm[1].comp_pct, 100.0], ["Turnovers", tm[0].turnovers, tm[1].turnovers],
			["Blocks", tm[0].blocks, tm[1].blocks]], 44.0)


func _legend(at: Vector2) -> void:
	var names: Array = data.names
	for t in 2:
		draw_rect(Rect2(at + Vector2(t * 130, -12), Vector2(14, 14)), _bar_col(t))
		_text(at + Vector2(t * 130 + 20, 0), str(names[t]), 14, INK)


func _turnovers(r: Rect2) -> void:
	_panel(r, "Turnovers, by how")
	_legend(Vector2(r.end.x - 260, r.position.y + 24))
	var tm: Array = data.teams
	var causes := {}
	for t in 2:
		for c: String in (tm[t].causes as Dictionary):
			causes[c] = true
	var rows: Array = []
	for c: String in causes:
		rows.append([CAUSE_NAMES.get(c, c), int(tm[0].causes.get(c, 0)), int(tm[1].causes.get(c, 0))])
	rows.sort_custom(func(a: Array, b: Array) -> bool: return a[1] + a[2] > b[1] + b[2])
	if rows.is_empty():
		_text(r.position + Vector2(14, 80), "None", 16, DIM)
		return
	_pair_rows(r, rows.slice(0, 6), 44.0)


const CAUSE_NAMES := {"block": "Blocked", "drop": "Dropped", "dropped": "Dropped", "out": "Out of bounds",
		"on": "On the ground", "stall": "Stalled", "t_hand": "Hand block", "hand": "Hand block", "interception": "Intercepted",
		"cup": "Cup block", "callahan": "Callahan"}

func _players(r: Rect2) -> void:
	_panel(r, "Players: goals, assists, blocks")
	var keys := [["goals", 1.0], ["assists", 0.65], ["blocks", 0.35]]
	for i in keys.size():
		var at := Vector2(r.end.x - 330 + i * 105, r.position.y + 24)
		draw_rect(Rect2(at + Vector2(0, -12), Vector2(14, 14)), Color(INK, float(keys[i][1])))
		_text(at + Vector2(20, 0), str(keys[i][0]), 13, INK)
	var pl: Array = data.get("players", [])
	var col_w := (r.size.x - 40) * 0.5
	for t in 2:
		var mine: Array = pl.filter(func(e: Dictionary) -> bool: return int(e.team) == t and int(e.goals) + int(e.assists) + int(e.blocks) > 0)
		mine.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
			return int(a.goals) * 3 + int(a.assists) * 2 + int(a.blocks) > int(b.goals) * 3 + int(b.assists) * 2 + int(b.blocks))
		var x := r.position.x + 14 + t * (col_w + 12)
		_text(Vector2(x, r.position.y + 60), str(data.names[t]), 15, _bar_col(t))
		var mx := 1.0
		for e: Dictionary in mine:
			mx = maxf(mx, int(e.goals) + int(e.assists) + int(e.blocks))
		var rh := minf(30.0, (r.size.y - 80.0) / maxf(mine.size(), 1))
		for i in mini(mine.size(), 9):
			var e: Dictionary = mine[i]
			var y := r.position.y + 72 + i * rh
			_text(Vector2(x, y + rh - 8), "#%d" % int(e.number), 13, INK)
			var bx := x + 44
			var bw := col_w - 90
			var c := _bar_col(t)
			for kk in keys.size():
				var v := float(e[keys[kk][0]])
				if v <= 0.0:
					continue
				var w := bw * v / mx
				draw_rect(Rect2(bx, y + 3, w - 1, rh - 8), Color(c, float(keys[kk][1])))
				bx += w
			_text(Vector2(bx + 6, y + rh - 8), "%d/%d/%d" % [int(e.goals), int(e.assists), int(e.blocks)], 12, DIM)
		if mine.is_empty():
			_text(Vector2(x, r.position.y + 92), "—", 14, DIM)

func _humans(r: Rect2) -> void:
	_panel(r, "Your game")
	var hs: Array = data.get("humans", [])
	if hs.is_empty():
		_text(r.position + Vector2(14, 80), "Nobody played this one (the computer against itself)", 15, DIM)
		return
	var col_w := (r.size.x - 40) / hs.size()
	for i in hs.size():
		var h: Dictionary = hs[i]
		var x := r.position.x + 14 + i * (col_w + 12)
		var y := r.position.y + 58
		_text(Vector2(x, y), str(h.name), 16, _bar_col(int(h.team)))
		var sc := float(h.score)
		draw_rect(Rect2(x, y + 10, col_w - 70, 18), GRID)
		draw_rect(Rect2(x, y + 10, (col_w - 70) * clampf(sc / 100.0, 0.0, 1.0), 18), _good(sc / 100.0))
		_text(Vector2(x + col_w - 64, y + 25), "%d" % int(sc), 18, INK)
		var sk: Array = h.get("skills", [])
		sk.sort_custom(func(a: Array, b: Array) -> bool: return float(a[2]) / maxf(a[1], 1) < float(b[2]) / maxf(b[1], 1))
		var rh := minf(26.0, (r.size.y - 110.0) / maxf(sk.size(), 1))
		for j in mini(sk.size(), 9):
			var e: Array = sk[j]
			var yy := y + 44 + j * rh
			var share := float(e[2]) / maxf(float(e[1]), 1.0)
			_text(Vector2(x, yy + rh - 8), str(e[0]), 12, INK, HORIZONTAL_ALIGNMENT_LEFT, col_w * 0.42)
			var bx := x + col_w * 0.44
			var bw := col_w * 0.4
			draw_rect(Rect2(bx, yy + 4, bw, rh - 9), GRID)
			draw_rect(Rect2(bx, yy + 4, bw * share, rh - 9), _good(share))
			_text(Vector2(bx + bw + 6, yy + rh - 8), "%d/%d" % [int(e[2]), int(e[1])], 11, DIM)


func _good(f: float) -> Color:
	return Color(0.9, 0.35, 0.3).lerp(Color(0.35, 0.85, 0.45), clampf((f - 0.4) / 0.5, 0.0, 1.0))
