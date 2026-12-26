# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

class_name GameMenu
extends Control

const MAIN := [["practice", "Practice"], ["pickup", "Pickup in the park"], ["match", "Play a match"],
		["online", "Play online: host or join"], ["players", "Who's playing (sign in)"], ["last_game", "The last game"],
		["analysis", "Analysis: this moment (F4)"],
		["watch", "Replay"], ["settings", "Settings"], ["help", "Help"], ["quit", "Quit"]]
const ONLINE := [["net_join", "Join by address"], ["net_addr", "Address to join"], ["net_name", "Your name"],
		["net_host", "Host a game (others join this computer)"], ["net_off", "Play on this computer only"], ["back", "Back"]]
const HELP := [["help_sheet", "All the commands"], ["demo", "The disc physics demo"], ["pad_test", "Gamepad test"], ["log", "The log: what has happened"],
		["back", "Back"]]
const SETTINGS := [["path", "Show flight path"], ["numbers", "Player numbers overhead"], ["speed", "Speed on offence"], ["speed_d", "Speed on defence"], ["wind", "Wind"], ["wind_max", "Max wind"],
		["realism", "Realism"], ["two_pads", "Two game pads"], ["monitors", "Monitors"], ["two_view", "Two players' view"], ["save_games", "Save each game (replay + stats)"],
		["save_dir", "Saved games folder"],
		["face_xy", "Face buttons X / Y"], ["face_ab", "Face buttons A / B"],
		["controls", "Controls"], ["keyboard", "Keyboard (arrows + number pad, the mouse aims)"],
		["pause_throw", "Pause while throwing"], ["intro_start", "The intro as the game opens"], ["own_slot", "Your player in a match"], ["own_line", "Your line in a match"], ["cs_time", "You cut: time to get open"], ["goal_chalk", "Pickup: chalk round the attack's end zone"], ["auto_replays", "Instant replays after a goal"], ["thrower_ctrl", "Always control the thrower"], ["pull_self", "Pull: aim it yourself"], ["calibrate", "Calibrate the controllers"], ["udbh", "The upside-down backhand"], ["key_chart", "Keyboard chart on screen"], ["fkeys", "Keyboard: number pad or function keys"], ["local_groups", "This computer's players (hosting)"], ["cam_fixed", "Camera: up and down the field"], ["head_tracker", "Head tracker"], ["bindings", "Gamepad bindings"],
		["scores", "Your scores"], ["back", "Back"]]
const TEAM_LINES := [["p_defence_drill", "Defence 1: a thrower and a receiver"],
		["p_mark_drill", "Mark: keep the thrower to the open side"], ["p_leg_cut", "Cuts: throw the leg that is open"],
		["p_you_cut", "You cut: deep, under, across; get open"],
		["p_deep_time", "You cut: time the deep cut to her catch"],
		["p_walk_def", "Walking, defence: see the thrower and your receiver"],
		["p_moving_recv", "You receive: walk to where the mark is not"],
		["p_breakaway", "Breakaway: three on three, throw on the catch"],
		["p_swings", "Swings: forehands out, backhands back"],
		["p_cup_pop", "Against the cup: get it to the popper"],
		["p_cup_def", "In the cup: keep it from the popper"],
		["p_wall", "The wall: how far apart, and still stop it"],
		["p_wall_throw", "Through the wall: find the gap"],
		["p_deep_def", "Deep defence: play off her, still make the play"],
		["p_deep_cut", "Deep cut: beat the defender playing off you"],
		["p_trap", "Sideline trap: hold it on the line"],
		["p_trap_o", "Out of the trap: off the line and across"],
		["p_lanes", "In the lanes: keep the disc behind you"],
		["p_lanes_o", "Up the line: gain ground past the lanes"],
		["p_pepper", "Peppermill: back under, or away"],
		["p_triangle", "Triangle cuts: three cutters, hit the open one"],
		["p_gates", "Gates: two against three, hold till the third"],
		["p_gates_o", "Through the gates: beat the two before the third"],
		["p_box3", "Three boxes: held to your box, slow them as one"],
		["p_box3_o", "Past the boxes: a defender in each box"],
		["p_game4", "Beginners' game: four a side, a small pitch"],
		["p_cupmove", "Cup movement: across with it, trap it again"],
		["p_cupmove_o", "Out of the trap: off the line, keep it moving"],
		["p_wzone", "Whole zone game: seven a side, wait for the zone"],
		["p_defence", "Defence 2: two whole teams"], ["p_offence", "Offence: two whole teams"]]
const TWO_LINES := [["ttb", "The throw bundle: forehand, backhand, each low, each outside-in hook (either pad)"],
		["ttb_adv", "The throw bundle, advanced: every throw (either pad)"],
		["p2_throw", "Throws: take turns, a throw each"], ["p2_offence", "Offence: pad 1 attacks, pad 2 defends"],
		["p2_defence_drill", "Defence 1: pad 2 throws to her receiver, pad 1 guards"],
		["p2_mark_drill", "Mark: pad 2 throws, pad 1 marks"],
		["p2_leg_cut", "Cuts: pad 1 throws, pad 2 guards the cutter"],
		["p2_you_cut", "You cut: pad 1 cuts, pad 2 guards her"],
		["p2_deep_time", "Deep timing: pad 1 cuts, pad 2 marks the thrower"],
		["p2_moving_recv", "Moving receiver: pad 1 receives, pad 2 marks"],
		["p2_breakaway", "Breakaway: pad 1 attacks, pad 2 chases"],
		["p2_swings", "Swings: take turns, a lap each"],
		["p2_cup_pop", "Against the cup: pad 1 handles, pad 2 is in the cup"],
		["p2_cup_def", "In the cup: pad 1 is in the cup, pad 2 handles"],
		["p2_wall", "The wall: pad 1 is its middle, pad 2 throws"],
		["p2_wall_throw", "Through the wall: pad 1 throws, pad 2 is its middle"],
		["p2_deep_def", "Deep defence: pad 1 defends, pad 2 cuts deep"],
		["p2_deep_cut", "Deep cut: pad 1 cuts deep, pad 2 defends"],
		["p2_trap", "Sideline trap: pad 1 defends, pad 2 handles"],
		["p2_trap_o", "Out of the trap: pad 1 handles, pad 2 defends"],
		["p2_lanes", "In the lanes: pad 1 defends, pad 2 handles"],
		["p2_lanes_o", "Up the line: pad 1 handles, pad 2 defends"],
		["p2_pepper", "Peppermill: pad 1 throws, pad 2 marks"],
		["p2_triangle", "Triangle cuts: pad 1 throws, pad 2 marks"],
		["p2_gates", "Gates: pad 1 defends, pad 2 attacks"],
		["p2_gates_o", "Through the gates: pad 1 attacks, pad 2 defends"],
		["p2_box3", "Three boxes: pad 1 defends a box, pad 2 attacks"],
		["p2_box3_o", "Past the boxes: pad 1 attacks, pad 2 defends a box"],
		["p2_game4", "Beginners' game: pad 1 against pad 2"],
		["p2_cupmove", "Cup movement: pad 1 in the zone, pad 2 attacks"],
		["p2_cupmove_o", "Out of the trap: pad 1 attacks, pad 2 in the zone"],
		["p2_wzone", "Whole zone game: pad 1 against pad 2"],
		["p2_defence", "Defence 2: pad 2 attacks, pad 1 defends"],
		["swap_pads", "Swap pads (who plays White)"], ["back", "Back"]]
const W := 620.0
const ROWS := 13

var items: Array = MAIN
var extra_main: Array = []
var page := "main"
var levels := false
var selected := 1
var note := ""
var session := ""
var records := {}
var labels := {}
var prompt := ""
var report: Array = []
var scores := {}
var font: Font
var _top := 0


func _ready() -> void:
	font = get_theme_default_font()
	set_anchors_preset(Control.PRESET_FULL_RECT)


func _process(_delta: float) -> void:
	size = get_viewport_rect().size
	queue_redraw()

const SIMPLE_PRACTICE := ["p_defence_drill", "p_breakaway"]


func show_levels() -> void:
	items = [["ttb", TTB_SIMPLE]]
	items.append(["level_1", "Throws 1: %s" % UltimateMatch.TP_LEVELS[0][0]])
	for l: Array in TEAM_LINES:
		if l[0] in SIMPLE_PRACTICE:
			items.append(l)
	items.append(["practice_adv", "Advanced: every throw, every drill"])
	items.append(["back", "Back"])
	_page("levels", 0)


const TTB_SIMPLE := "The throw bundle: forehand, backhand, each low, each outside-in hook"


func show_advanced() -> void:
	items = [["ttb_adv", "The throw bundle, advanced: every throw"]]
	for l: Array in TEAM_LINES:
		if not l[0] in SIMPLE_PRACTICE:
			items.append(l)
	items.append(["back", "Back"])
	_page("advanced", 0)

func show_lines(p: String, lines: Array) -> void:
	items = []
	for l: String in lines:
		items.append(["noop", l])
	items.append(["back", "Back"])
	_page(p, items.size() - 1 if p == "scores" else 0)


func show_two() -> void:
	items = TWO_LINES
	_page("two", 0)

func show_main() -> void:
	items = MAIN.slice(0, 3) + extra_main + MAIN.slice(3)
	_page("main", 0)


var online_found: Array = []


func show_online(at := 0) -> void:
	items = online_found + ONLINE
	_page("online", at)


func show_help_page() -> void:
	items = HELP
	_page("help", 0)

static func index_of(list: Array, id: String) -> int:
	for i in list.size():
		if list[i][0] == id:
			return i
	return -1

func show_save_prompt(folder: String) -> void:
	items = [["save_here", "Save games in " + folder], ["save_choose", "Choose another folder..."],
			["save_off", "Don't save games"]]
	_page("save_prompt", 0)
	note = "Each game you play can be saved: a replay to watch again and a text summary of its stats"

func show_watch(games: Array) -> void:
	items = []
	for e: Array in games:
		items.append(["watch:" + String(e[0]), e[1]])
	items.append(["back", "Back"])
	_page("watch", 0)


func show_settings(at := 0) -> void:
	items = SETTINGS
	_page("settings", at)


func show_bindings() -> void:
	items = []
	for c: Array in Bindings.CONTROLS:
		items.append(["bind_" + c[0], c[1]])
	items.append_array([["slot", "Profile"], ["save", "Save these bindings to the profile"],
			["load", "Load the profile's bindings"], ["defaults", "Back to the standard pad's bindings"],
			["back", "Back"]])
	_page("bindings", 0)


func _page(p: String, at: int) -> void:
	page = p
	levels = p in ["levels", "advanced"]
	selected = at
	_top = 0
	prompt = ""

func move(step: int) -> void:
	selected = posmod(selected + step, items.size())


func chosen() -> String:
	return items[selected][0]


func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), Color(0, 0, 0, 0.45))
	var shown := mini(items.size(), ROWS)
	var row := 48.0 if shown <= 8 else 38.0
	var h := 190.0 + shown * row
	var o := (size - Vector2(W, h)) * 0.5
	if selected < _top:
		_top = selected
	elif selected >= _top + shown:
		_top = selected - shown + 1
	draw_rect(Rect2(o, Vector2(W, h)), Color(0.05, 0.12, 0.08, 0.92))
	draw_rect(Rect2(o, Vector2(W, h)), Color(0.4, 1.0, 0.5, 0.8), false, 2.0)
	var title: String = {"levels": "PRACTICE", "advanced": "PRACTICE: ADVANCED", "two": "TWO PLAYERS: PRACTICE", "settings": "SETTINGS", "bindings": "GAMEPAD BINDINGS",
			"save_prompt": "SAVING YOUR GAMES", "watch": "REPLAY A SAVED GAME", "scores": "YOUR SCORES", "help": "HELP", "log": "THE LOG (NEWEST FIRST)"}.get(page, "VANCOUVER ULTIMATE")
	TextFit.draw(self, font, o + Vector2(0, 46), title, HORIZONTAL_ALIGNMENT_CENTER, W, 34, Color.WHITE)
	TextFit.draw(self, font, o + Vector2(0, 76), note, HORIZONTAL_ALIGNMENT_CENTER, W, 15, Color(0.8, 0.9, 0.8))
	for k in shown:
		var i := _top + k
		var y := o.y + 110.0 + k * row
		if i == selected:
			draw_rect(Rect2(Vector2(o.x + 30, y - 4), Vector2(W - 60, row - 8)), Color(0.3, 0.9, 0.4, 0.35))
		var ink := Color.WHITE if i == selected else Color(0.85, 0.85, 0.85)
		var rec: Dictionary = records.get(items[i][1], {})
		var sc_name: String = String(items[i][1]).get_slice(":", 0)
		if levels and scores.has(sc_name):
			TextFit.draw(self, font, Vector2(o.x + 40, y + row * 0.5), items[i][1], HORIZONTAL_ALIGNMENT_LEFT, W - 220, 18, ink)
			TextFit.draw(self, font, Vector2(o.x + W - 210, y + row * 0.5), scores[sc_name], HORIZONTAL_ALIGNMENT_RIGHT, 170, 15,
					Color(0.9, 0.95, 0.6))
		elif page in ["scores", "log"] and items[i][0] == "noop":
			var head := String(items[i][1]) == String(items[i][1]).to_upper()
			TextFit.draw(self, font, Vector2(o.x + 40, y + row * 0.5), items[i][1], HORIZONTAL_ALIGNMENT_LEFT, W - 80, 16 if not head else 17,
					Color(0.6, 1.0, 0.6) if head else ink)
		elif levels and not rec.is_empty():
			TextFit.draw(self, font, Vector2(o.x + 40, y + row * 0.5), items[i][1], HORIZONTAL_ALIGNMENT_LEFT, W - 200, 18, ink)
			var t := int(rec.time)
			TextFit.draw(self, font, Vector2(o.x + W - 190, y + row * 0.5), "%d scored · %d:%02d" % [rec.points, t / 60, t % 60],
					HORIZONTAL_ALIGNMENT_RIGHT, 150, 15, Color(0.9, 0.95, 0.6))
		elif labels.has(items[i][0]):
			var val := String(labels[items[i][0]])
			var vw := minf(font.get_string_size(val, HORIZONTAL_ALIGNMENT_LEFT, -1, 19).x, (W - 88) * 0.5)
			TextFit.draw(self, font, Vector2(o.x + 44, y + row * 0.5), items[i][1], HORIZONTAL_ALIGNMENT_LEFT, W - 88 - vw - 16, 19, ink)
			TextFit.draw(self, font, Vector2(o.x + W - 44 - vw, y + row * 0.5), val, HORIZONTAL_ALIGNMENT_RIGHT,
					vw, 19, Color(0.9, 0.95, 0.6) if i == selected else Color(0.8, 0.9, 0.6))
		else:
			TextFit.draw(self, font, Vector2(o.x, y + row * 0.5), items[i][1], HORIZONTAL_ALIGNMENT_CENTER, W, 22 if row > 40 else 20, ink)
	if items.size() > shown:
		TextFit.draw(self, font, Vector2(o.x + W - 60, o.y + 100), "▲" if _top > 0 else "", HORIZONTAL_ALIGNMENT_LEFT, 30, 14, Color(0.7, 0.9, 0.7))
		TextFit.draw(self, font, Vector2(o.x + W - 60, o.y + 110 + shown * row), "▼" if _top + shown < items.size() else "",
				HORIZONTAL_ALIGNMENT_LEFT, 30, 14, Color(0.7, 0.9, 0.7))
	if not report.is_empty() and page == "main":
		var rw := minf(560.0, size.x - (o.x + W) - 40.0)
		var rx := o.x + W + 20.0
		if rw < 300.0:
			rw = W
			rx = o.x
		var rh := 54.0 + report.size() * 24.0
		var ry := o.y if rx > o.x else o.y + h + 12.0
		draw_rect(Rect2(Vector2(rx, ry), Vector2(rw, rh)), Color(0.05, 0.12, 0.08, 0.92))
		draw_rect(Rect2(Vector2(rx, ry), Vector2(rw, rh)), Color(1.0, 0.85, 0.4, 0.8), false, 2.0)
		TextFit.draw(self, font, Vector2(rx, ry + 32), "YOUR SCORES THIS SESSION", HORIZONTAL_ALIGNMENT_CENTER, rw, 22, Color(1.0, 0.9, 0.5))
		for n in report.size():
			var l: String = report[n]
			var c := Color(1.0, 0.75, 0.5) if l.begins_with("Work on") else (Color(0.6, 1.0, 0.6) if l.begins_with("TOTAL") or l.begins_with("Strongest") else Color.WHITE)
			TextFit.draw(self, font, Vector2(rx + 16, ry + 60 + n * 24), l, HORIZONTAL_ALIGNMENT_LEFT, rw - 32, 16, c)
	if prompt != "":
		TextFit.draw(self, font, Vector2(o.x, o.y + h - 56), prompt, HORIZONTAL_ALIGNMENT_CENTER, W, 17, Color(1.0, 0.85, 0.4))
	TextFit.draw(self, font, Vector2(o.x, o.y + h - 32), ("Now: " + session if session != "" else "Not in practice")
			+ "   LB / RB: previous / next session", HORIZONTAL_ALIGNMENT_CENTER, W, 13, Color(0.9, 0.95, 0.6))
	TextFit.draw(self, font, Vector2(o.x, o.y + h - 12), ("▲ ▼: move   ◀ ▶, A or Enter: change it   B / Start (Esc): back" if page == "settings" else
			"D-pad / arrows: move   A / Enter: choose   B / Start: " + ("close" if page == "main" else "back")),
			HORIZONTAL_ALIGNMENT_CENTER, W, 13, Color(0.75, 0.8, 0.75))
