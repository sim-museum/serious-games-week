# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

class_name TextFit
extends RefCounted
const EDGE := 8.0
const MIN_K := 0.7

static var watch := false
static var cut := {}
static var _widths := {}


static func width_of(font: Font, text: String, fs: int) -> float:
	var key := "%d|%d|%s" % [font.get_instance_id(), fs, text]
	var w: Variant = _widths.get(key)
	if w == null:
		if _widths.size() > 20000:
			_widths.clear()
		w = font.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, fs).x
		_widths[key] = w
	return w


static func draw(ci: CanvasItem, font: Font, pos: Vector2, text: String, align := HORIZONTAL_ALIGNMENT_LEFT,
		width := -1.0, fs := 16, col := Color.WHITE) -> void:
	if text == "":
		return
	var xf := ci.get_global_transform_with_canvas()
	var sc: float = xf.get_scale().x if xf.get_scale().x > 0.01 else 1.0
	var gx: float = (xf * pos).x
	var vw: float = ci.get_viewport_rect().size.x
	var lo := EDGE
	var hi := vw - EDGE
	var room := width
	if width <= 0.0:
		room = (hi - gx) / sc if align == HORIZONTAL_ALIGNMENT_LEFT else -1.0
	elif align == HORIZONTAL_ALIGNMENT_LEFT:
		room = minf(width, (hi - gx) / sc)
	elif align == HORIZONTAL_ALIGNMENT_CENTER:
		var mid := gx + width * 0.5 * sc
		room = minf(width, 2.0 * minf(mid - lo, hi - mid) / sc)
	else:
		room = minf(width, (gx + width * sc - lo) / sc)
	var f := fs
	if room > 0.0:
		var tw := width_of(font, text, fs)
		if tw > room:
			f = maxi(int(floor(fs * room / tw)), int(ceil(fs * MIN_K)))
			if watch and width_of(font, text, f) > room + 0.5:
				var key := "%s: %s" % [ci.get_script().resource_path.get_file() if ci.get_script() else ci.name, text.left(80)]
				cut[key] = maxf(float(cut.get(key, 0.0)), width_of(font, text, f) - room)
	ci.draw_string(font, pos, text, align, width, f, col)

static func wrap(font: Font, text: String, width: float, fs: int) -> Array:
	var lines: Array = []
	for para in text.split("\n"):
		var line := ""
		for word in para.split(" ", false):
			var tryl := word if line == "" else line + " " + word
			if line != "" and width_of(font, tryl, fs) > width:
				lines.append(line)
				line = word
			else:
				line = tryl
		lines.append(line)
	return lines

static func fit_label(lb: Label, base: int, right := 0.0) -> void:
	if lb == null or not lb.visible:
		return
	var font := lb.get_theme_font("font")
	var room: float = lb.get_viewport_rect().size.x - lb.get_global_rect().position.x - EDGE - right
	var widest := 0.0
	for l in lb.text.split("\n"):
		widest = maxf(widest, width_of(font, l, base))
	var f := base
	if widest > room and room > 0.0:
		f = maxi(int(floor(base * room / widest)), int(ceil(base * MIN_K)))
		if watch and widest * f / base > room + 0.5:
			cut["label %s: %s" % [lb.name, lb.text.split("\n")[0].left(80)]] = widest * f / base - room
	if lb.get_theme_font_size("font_size") != f:
		lb.add_theme_font_size_override("font_size", f)
