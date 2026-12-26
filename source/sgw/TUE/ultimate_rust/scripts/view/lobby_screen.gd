# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

class_name LobbyScreen
extends Control

var rows: Array = []
var monitors := ""
var font: Font

const DESIGN := Vector2(1600, 900)


func _ready() -> void:
	font = get_theme_default_font()
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE


func _process(_delta: float) -> void:
	if visible:
		size = get_viewport_rect().size
		queue_redraw()


func _draw() -> void:
	var k := minf(size.x / DESIGN.x, size.y / DESIGN.y)
	draw_set_transform((size - DESIGN * k) * 0.5, 0.0, Vector2(k, k))
	var w := 760.0
	var h := 182.0 + rows.size() * 64.0
	var o := Vector2((DESIGN.x - w) * 0.5, (DESIGN.y - h) * 0.5)
	draw_rect(Rect2(o, Vector2(w, h)), Color(0.03, 0.07, 0.05, 0.9))
	draw_rect(Rect2(o, Vector2(w, h)), Color(0.4, 1.0, 0.5, 0.7), false, 2.0)
	TextFit.draw(self, font, o + Vector2(0, 52), "WHO'S PLAYING", HORIZONTAL_ALIGNMENT_CENTER, w, 30, Color.WHITE)
	var blink := fmod(Time.get_ticks_msec() / 1000.0, 1.0) < 0.6
	for i in rows.size():
		var r: Dictionary = rows[i]
		var y := o.y + 92.0 + i * 64.0
		var on: bool = r.get("in", false)
		draw_rect(Rect2(Vector2(o.x + 24, y), Vector2(w - 48, 54)), Color(0.3, 0.9, 0.4, 0.22) if on else Color(1, 1, 1, 0.05))
		TextFit.draw(self, font, Vector2(o.x + 44, y + 35), str(r.device), HORIZONTAL_ALIGNMENT_LEFT, 200, 18, Color(0.75, 0.85, 0.78))
		if on:
			var nm := str(r.name)
			if str(r.src) == "keys" and blink:
				nm += "_"
			var arrows := "◀  " if str(r.src).begins_with("pad") else ""
			TextFit.draw(self, font, Vector2(o.x + 250, y + 37), arrows + nm + ("  ▶" if arrows != "" else ""),
					HORIZONTAL_ALIGNMENT_LEFT, w - 300, 28, Color(1.0, 0.92, 0.5))
		else:
			TextFit.draw(self, font, Vector2(o.x + 250, y + 36), "A to join" if str(r.src).begins_with("pad") else "Enter to join",
					HORIZONTAL_ALIGNMENT_LEFT, w - 300, 20, Color(1, 1, 1, 0.55))
	TextFit.draw(self, font, Vector2(o.x, o.y + h - 52), "Monitors: %s      Ctrl+M: change" % monitors,
			HORIZONTAL_ALIGNMENT_CENTER, w, 17, Color(0.8, 0.9, 1.0))
	TextFit.draw(self, font, Vector2(o.x, o.y + h - 22), "Start / Enter: play      Ctrl+H: host players elsewhere      Ctrl+J: join elsewhere",
			HORIZONTAL_ALIGNMENT_CENTER, w, 17, Color(0.6, 1.0, 0.6))
