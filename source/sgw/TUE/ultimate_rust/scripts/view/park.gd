# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

class_name Park
extends Node3D

const SHORE := -(Field.HALF_W + 44.0)
const WEST_SHORE := -(Field.HALF_L + 70.0)
const SAND := 20.0
const PATH_W := 3.2

var rng := RandomNumberGenerator.new()
var _spray: Array = []
var _leaf: Array = []
var _trunks: Array = []


func build() -> void:
	rng.seed = 4141
	_ground()
	_beach()
	_forest()
	_city()
	_sideline()
	_commit_trees()
	_guideway()

func _ground() -> void:
	var lawn := MeshInstance3D.new()
	var pm := PlaneMesh.new()
	var top := SHORE + SAND
	pm.size = Vector2(900, 450.0 - top)
	lawn.mesh = pm
	var mat := StandardMaterial3D.new()
	var tex := NoiseTexture2D.new()
	tex.width = 512
	tex.height = 512
	tex.seamless = true
	var n := FastNoiseLite.new()
	n.frequency = 0.012
	n.fractal_octaves = 5
	tex.noise = n
	var ramp := Gradient.new()
	ramp.set_color(0, Color(0.2, 0.36, 0.14))
	ramp.set_color(1, Color(0.33, 0.5, 0.2))
	ramp.add_point(0.55, Color(0.25, 0.43, 0.17))
	tex.color_ramp = ramp
	mat.albedo_texture = tex
	mat.uv1_scale = Vector3(30, 30, 1)
	mat.roughness = 0.95
	lawn.material_override = mat
	lawn.position = Vector3(0, -0.008, (450.0 + top) * 0.5)
	add_child(lawn)
	_box(Vector3(900, 0.03, PATH_W), Vector3(0, 0.0, SHORE + SAND + PATH_W * 0.5 + 0.5), Color(0.5, 0.5, 0.49))

func _beach() -> void:
	var sand := Color(0.74, 0.68, 0.56)
	_box(Vector3(450.0 - WEST_SHORE, 0.04, SAND + 1.0), Vector3((450.0 + WEST_SHORE) * 0.5, 0.0, SHORE + SAND * 0.5), sand)
	_box(Vector3(SAND + 1.0, 0.04, 450.0 - SHORE), Vector3(WEST_SHORE + SAND * 0.5, 0.0, (450.0 + SHORE) * 0.5), sand)
	var logs := 0
	var x := WEST_SHORE + SAND + 4.0
	while x < 150.0:
		var len := rng.randf_range(6.0, 13.0)
		var r := rng.randf_range(0.28, 0.5)
		var z := SHORE + SAND - rng.randf_range(3.0, 7.0) - (4.0 if logs % 3 == 1 else 0.0)
		var lg := MeshInstance3D.new()
		var cm := CylinderMesh.new()
		cm.top_radius = r * 0.85
		cm.bottom_radius = r
		cm.height = len
		cm.radial_segments = 10
		lg.mesh = cm
		lg.material_override = _material(Color(0.6, 0.56, 0.5).darkened(rng.randf_range(0.0, 0.18)), 1.0)
		lg.rotation = Vector3(0, rng.randf_range(-0.12, 0.12), PI * 0.5)
		lg.position = Vector3(x + len * 0.5, r, z)
		add_child(lg)
		logs += 1
		x += len + rng.randf_range(1.5, 6.0)
	var sea := MeshInstance3D.new()
	var sp := PlaneMesh.new()
	sp.size = Vector2(3000, 1300)
	sea.mesh = sp
	var sm := StandardMaterial3D.new()
	sm.albedo_color = Color(0.13, 0.28, 0.4)
	sm.roughness = 0.4
	sm.metallic = 0.0
	sm.metallic_specular = 0.3
	sea.material_override = sm
	sea.position = Vector3(0, -0.004, SHORE - 650.0)
	add_child(sea)
	var bay := MeshInstance3D.new()
	var bp := PlaneMesh.new()
	bp.size = Vector2(1500, 1100)
	bay.mesh = bp
	bay.material_override = sm
	bay.position = Vector3(WEST_SHORE - 750.0, -0.004, SHORE + 550.0)
	add_child(bay)

func _forest() -> void:
	var plan: Array = []
	for k in 170:
		var pos := Vector3(rng.randf_range(Field.HALF_L + 24, Field.HALF_L + 120), 0,
				rng.randf_range(SHORE + SAND + 8.0, Field.HALF_W + 45.0))
		plan.append([pos, rng.randf_range(24, 44), "fir"])
	for k in 18:
		var pos := Vector3(rng.randf_range(Field.HALF_L + 12, Field.HALF_L + 22), 0, rng.randf_range(-30, 40))
		plan.append([pos, rng.randf_range(10.0, 16.0), "maple"])
	for i in plan.size():
		var light := _light(plan, i)
		if plan[i][2] == "fir":
			_conifer(plan[i][0], plan[i][1], light)
		else:
			_maple(plan[i][0], plan[i][1], light)

const LIGHT_SECTORS := 12
const LIGHT_R := 14.0
const SUN_FROM := -40.0


func _light(plan: Array, i: int) -> Array:
	var me: Vector3 = plan[i][0]
	var h: float = plan[i][1]
	var shut: Array = []
	shut.resize(LIGHT_SECTORS)
	shut.fill(0.0)
	for j in plan.size():
		if j == i:
			continue
		var off: Vector3 = plan[j][0] - me
		var d := Vector2(off.x, off.z).length()
		if d >= LIGHT_R or d < 0.01:
			continue
		var block := (1.0 - d / LIGHT_R) * clampf(float(plan[j][1]) / h * 1.5, 0.0, 1.0)
		var ang := atan2(off.z, off.x)
		var half := atan2(4.0, d)
		for s in LIGHT_SECTORS:
			var a := TAU * s / LIGHT_SECTORS
			if absf(wrapf(a - ang, -PI, PI)) <= half + PI / LIGHT_SECTORS:
				shut[s] = minf(1.0, shut[s] + block)
	var sun := deg_to_rad(SUN_FROM)
	var sun_way := Vector2(-sin(sun), -cos(sun))
	var light: Array = []
	for s in LIGHT_SECTORS:
		var a := TAU * s / LIGHT_SECTORS
		var sunny := maxf(0.0, Vector2(cos(a), sin(a)).dot(sun_way))
		light.append((1.0 - shut[s]) * (0.8 + 0.2 * sunny))
	return light


static func _light_way(light: Array, yaw: float) -> float:
	return light[posmod(int(round(yaw / TAU * LIGHT_SECTORS)), LIGHT_SECTORS)]


static func _light_mean(light: Array) -> float:
	var m := 0.0
	for v: float in light:
		m += v / light.size()
	return m

const PRUNE := [1.8, 3.4]
const SHADE_RISE := 0.15
const LOW_BAND := 0.4
const EDGE_DENSE := 0.4
const EDGE_MORE := 2
const REACH_LIGHT := 0.6
const LOW_TIP := 0.3


func _conifer(base: Vector3, h: float, light: Array) -> void:
	var open := _light_mean(light)
	var crown: float = rng.randf_range(PRUNE[0], PRUNE[1]) + pow(1.0 - open, 1.3) * h * rng.randf_range(0.0, SHADE_RISE)
	var reach := h * rng.randf_range(0.15, 0.21)
	var green := Color(0.07, 0.16, 0.1).lerp(Color(0.12, 0.23, 0.14), rng.randf())
	var lean := Vector3(rng.randf_range(-0.02, 0.02), 1.0, rng.randf_range(-0.02, 0.02)).normalized()
	_trunks.append([Transform3D(Basis(Vector3.UP.cross(lean).normalized() if lean != Vector3.UP else Vector3.RIGHT,
			Vector3.UP.angle_to(lean)).scaled(Vector3(h * 0.011, h, h * 0.011)), base + lean * h * 0.5), Color(0.24, 0.17, 0.13)])
	var y := crown
	while y < h * 0.985:
		var t := (y - crown) / (h - crown)
		var low := t < LOW_BAND
		var whorl := rng.randi_range(4, 6) + (int(round(open * EDGE_MORE)) if low else 0)
		var turn := rng.randf() * TAU
		for j in whorl:
			if rng.randf() < 0.1:
				continue
			var yaw := turn + TAU * j / whorl + rng.randf_range(-0.35, 0.35)
			var lit := _light_way(light, yaw)
			if low and rng.randf() > 0.25 + 0.75 * lit:
				continue
			var r := reach * pow(1.0 - t, 0.8) * rng.randf_range(0.6, 1.15) + 0.35
			if low:
				r *= 1.0 - REACH_LIGHT * 0.5 + REACH_LIGHT * lit
			var droop := lerpf(0.75, 0.15, t) + rng.randf_range(-0.15, 0.15)
			if low:
				droop = lerpf(droop, 0.25, lit)
			r = minf(r, maxf(0.5, (y - LOW_TIP) / (0.5 * sin(droop) + 0.3)))
			var out := Vector3(cos(yaw), 0, sin(yaw))
			var b := Basis(Vector3.UP, -yaw) * Basis(Vector3(0, 0, 1), -droop)
			var c := green.lightened(rng.randf_range(-0.04, 0.1) + 0.12 * t)
			var at := base + lean * y + out * r * 0.42
			for cross in 2:
				var bb := b * Basis(Vector3(1, 0, 0), cross * PI * 0.5 + rng.randf_range(-0.25, 0.25))
				_spray.append([Transform3D(bb * Basis().scaled(Vector3(r, r * 0.7, 1.0)), at), c])
		y += rng.randf_range(0.6, 1.0) * (1.0 + t * 0.4) * (1.0 - EDGE_DENSE * open if low else 1.0)

func _maple(base: Vector3, h: float, light: Array) -> void:
	var open := _light_mean(light)
	var fork := h * rng.randf_range(0.2, 0.32) * (1.0 - 0.3 * open)
	_trunks.append([Transform3D(Basis().scaled(Vector3(0.32, fork, 0.32)), base + Vector3(0, fork * 0.5, 0)),
			Color(0.26, 0.21, 0.17)])
	var tone: Color = [Color(0.25, 0.4, 0.16), Color(0.3, 0.45, 0.18), Color(0.82, 0.62, 0.18),
			Color(0.78, 0.4, 0.14)][rng.randi_range(0, 3)]
	var centre := base + Vector3(0, h * (0.62 - 0.08 * open), 0)
	var crx := h * rng.randf_range(0.32, 0.42)
	var cry := h * rng.randf_range(0.28, 0.34) * (1.0 + 0.25 * open)
	var ends: Array = []
	var limbs := rng.randi_range(4, 6)
	for j in limbs:
		var yaw := TAU * j / limbs + rng.randf_range(-0.4, 0.4)
		var tip := centre + Vector3(cos(yaw) * crx * 0.7, rng.randf_range(-0.1, 0.5) * cry, sin(yaw) * crx * 0.7)
		var root := base + Vector3(0, fork, 0)
		var dir := tip - root
		var len := dir.length()
		var axis := Vector3.UP.cross(dir.normalized())
		var basis := Basis(axis.normalized(), Vector3.UP.angle_to(dir.normalized())) if axis.length() > 0.001 else Basis()
		_trunks.append([Transform3D(basis.scaled(Vector3(0.16, len, 0.16)), root + dir * 0.5), Color(0.27, 0.22, 0.18)])
		ends.append(tip)
	for tip in ends:
		for q in 3:
			_clump(tip + Vector3(rng.randf_range(-1, 1), rng.randf_range(-0.6, 1), rng.randf_range(-1, 1)) * 1.2,
					rng.randf_range(1.6, 2.6), tone)
	for q in 14:
		var d := Vector3(rng.randf_range(-1, 1), rng.randf_range(-0.6, 1), rng.randf_range(-1, 1))
		if d.length() > 1.0:
			d = d.normalized()
		_clump(centre + Vector3(d.x * crx, d.y * cry, d.z * crx) * 0.8, rng.randf_range(1.8, 3.0), tone)
	for q in int(round(open * 6.0)):
		var yaw := rng.randf() * TAU
		for tries in 3:
			if rng.randf() < _light_way(light, yaw):
				break
			yaw = rng.randf() * TAU
		var low := centre + Vector3(cos(yaw) * crx * 0.85, -cry * rng.randf_range(0.55, 0.8), sin(yaw) * crx * 0.85)
		low.y = maxf(low.y, base.y + 1.6)
		_clump(low, rng.randf_range(1.4, 2.2), tone)
	for q in 340:
		var d := Vector3(rng.randf_range(-1, 1), rng.randf_range(-0.7, 1), rng.randf_range(-1, 1)).normalized()
		var p := centre + Vector3(d.x * crx, d.y * cry, d.z * crx) * rng.randf_range(0.85, 1.08)
		var b := Basis(Vector3.UP, rng.randf() * TAU) * Basis(Vector3(1, 0, 0), rng.randf_range(-0.8, 0.8))
		var shade := 0.8 + 0.25 * d.y
		_leaf.append([Transform3D(b * Basis().scaled(Vector3.ONE * rng.randf_range(1.0, 1.7)), p),
				(tone * shade).lightened(rng.randf_range(-0.06, 0.1))])


var _clumps: Array = []


func _clump(at: Vector3, size: float, tone: Color) -> void:
	var b := Basis(Vector3(rng.randf(), rng.randf(), rng.randf()).normalized(), rng.randf() * TAU)
	b = b.scaled(Vector3(size * rng.randf_range(0.85, 1.2), size * rng.randf_range(0.7, 0.95), size * rng.randf_range(0.85, 1.2)))
	_clumps.append([Transform3D(b, at), tone.lightened(rng.randf_range(-0.08, 0.06))])

static func _clump_mesh() -> ArrayMesh:
	var sm := SphereMesh.new()
	sm.radius = 1.0
	sm.height = 2.0
	sm.radial_segments = 22
	sm.rings = 14
	var arr := sm.get_mesh_arrays()
	var verts: PackedVector3Array = arr[Mesh.ARRAY_VERTEX]
	var noise := FastNoiseLite.new()
	noise.frequency = 1.6
	noise.seed = 5
	var cols := PackedColorArray()
	for i in verts.size():
		var v := verts[i]
		var bump := 1.0 + 0.3 * noise.get_noise_3dv(v * 1.3) + 0.12 * noise.get_noise_3dv(v * 4.1 + Vector3(7, 3, 1))
		verts[i] = v * bump
		var shade := clampf(0.55 + 0.45 * (v.y * 0.5 + 0.5), 0.0, 1.0)
		cols.append(Color(shade, shade, shade))
	arr[Mesh.ARRAY_VERTEX] = verts
	arr[Mesh.ARRAY_COLOR] = cols
	arr[Mesh.ARRAY_NORMAL] = null
	var st := SurfaceTool.new()
	var mesh := ArrayMesh.new()
	mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arr)
	st.create_from(mesh, 0)
	st.generate_normals()
	return st.commit()


func _commit_trees() -> void:
	var quad := QuadMesh.new()
	quad.size = Vector2(1, 1)
	_multimesh(quad, _spray, _card_material(_spray_texture()))
	_multimesh(quad, _leaf, _card_material(_leaf_texture()))
	var cm := StandardMaterial3D.new()
	cm.vertex_color_use_as_albedo = true
	cm.vertex_color_is_srgb = true
	cm.roughness = 0.9
	_multimesh(_clump_mesh(), _clumps, cm)
	var cyl := CylinderMesh.new()
	cyl.top_radius = 0.6
	cyl.bottom_radius = 1.0
	cyl.height = 1.0
	cyl.radial_segments = 8
	var tm := StandardMaterial3D.new()
	tm.vertex_color_use_as_albedo = true
	tm.vertex_color_is_srgb = true
	tm.roughness = 1.0
	_multimesh(cyl, _trunks, tm)


func _multimesh(mesh: Mesh, items: Array, mat: Material) -> void:
	var mm := MultiMesh.new()
	mm.transform_format = MultiMesh.TRANSFORM_3D
	mm.use_colors = true
	mm.mesh = mesh
	mm.instance_count = items.size()
	for i in items.size():
		mm.set_instance_transform(i, items[i][0])
		mm.set_instance_color(i, items[i][1])
	var mi := MultiMeshInstance3D.new()
	mi.multimesh = mm
	mi.material_override = mat
	add_child(mi)


func _card_material(tex: Texture2D) -> StandardMaterial3D:
	var m := StandardMaterial3D.new()
	m.albedo_texture = tex
	m.vertex_color_use_as_albedo = true
	m.vertex_color_is_srgb = true
	m.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA_SCISSOR
	m.alpha_scissor_threshold = 0.5
	m.cull_mode = BaseMaterial3D.CULL_DISABLED
	m.roughness = 0.9
	return m

func _spray_texture() -> ImageTexture:
	var w := 256
	var hgt := 128
	var img := Image.create(w, hgt, false, Image.FORMAT_RGBA8)
	img.fill(Color(0, 0, 0, 0))
	var r := RandomNumberGenerator.new()
	r.seed = 77
	var mid := hgt * 0.5
	for x in range(4, w - 4):
		_dot(img, x, int(mid), 1, Color(0.55, 0.5, 0.45))
	var x0 := 6.0
	while x0 < w - 10:
		var side := -1.0 if r.randf() < 0.5 else 1.0
		var reach := (1.0 - x0 / w) * mid * r.randf_range(0.55, 0.95) + 6.0
		var ang := r.randf_range(0.5, 0.9)
		for s in int(reach):
			var px := x0 + cos(ang) * s
			var py := mid + side * sin(ang) * s
			var shade := r.randf_range(0.7, 1.0)
			_dot(img, int(px), int(py), 1, Color(shade, shade, shade))
			if s % 2 == 0:
				for side2 in [-1.0, 1.0]:
					for q in 7:
						var nx := px + q * 0.8
						var ny: float = py + side2 * q * 0.9
						_dot(img, int(nx), int(ny), 0, Color(shade * 0.9, shade * 0.95, shade * 0.9))
		x0 += r.randf_range(2.5, 4.5)
	img.generate_mipmaps()
	return ImageTexture.create_from_image(img)

func _leaf_texture() -> ImageTexture:
	var sz := 128
	var img := Image.create(sz, sz, false, Image.FORMAT_RGBA8)
	img.fill(Color(0, 0, 0, 0))
	var r := RandomNumberGenerator.new()
	r.seed = 91
	for k in 60:
		var a := r.randf() * TAU
		var d := pow(r.randf(), 0.7) * sz * 0.36
		var cx := sz * 0.5 + cos(a) * d
		var cy := sz * 0.5 + sin(a) * d
		var ang := r.randf() * TAU
		var ln := r.randf_range(9.0, 15.0)
		var wd := ln * r.randf_range(0.45, 0.6)
		var shade := r.randf_range(0.65, 1.0)
		var ax := Vector2(cos(ang), sin(ang))
		var ay := Vector2(-ax.y, ax.x)
		for py in range(int(cy - ln), int(cy + ln) + 1):
			for px in range(int(cx - ln), int(cx + ln) + 1):
				if px < 0 or py < 0 or px >= sz or py >= sz:
					continue
				var q := Vector2(px - cx, py - cy)
				var u := q.dot(ax) / ln
				var v := q.dot(ay) / wd
				var half := (1.0 - u * u) * (1.0 - 0.35 * u)
				if absf(u) <= 1.0 and absf(v) <= half:
					var vein := 0.88 if absf(v) < 0.06 else 1.0
					img.set_pixel(px, py, Color(shade * vein, shade * vein, shade * vein))
	img.generate_mipmaps()
	return ImageTexture.create_from_image(img)


func _dot(img: Image, x: int, y: int, rad: int, c: Color) -> void:
	for dy in range(-rad, rad + 1):
		for dx in range(-rad, rad + 1):
			if dx * dx + dy * dy > rad * rad + rad:
				continue
			var px := x + dx
			var py := y + dy
			if px >= 0 and py >= 0 and px < img.get_width() and py < img.get_height():
				img.set_pixel(px, py, c)

func _city() -> void:
	var img := Image.create(16, 64, false, Image.FORMAT_RGBA8)
	for y in 64:
		for x in 16:
			var floor_line := y % 4 == 0
			var win := (x % 4 != 0) and not floor_line
			img.set_pixel(x, y, Color(0.75, 0.8, 0.82) if win else Color(1, 1, 1))
	img.generate_mipmaps()
	var tex := ImageTexture.create_from_image(img)
	var items: Array = []
	for k in 110:
		var tall := rng.randf() < 0.55
		var h := rng.randf_range(32, 110) if tall else rng.randf_range(10, 26)
		var w := rng.randf_range(10, 18)
		var x := rng.randf_range(-1150, -720)
		var z := rng.randf_range(-320, 280)
		var col: Color = [Color(0.9, 0.9, 0.87), Color(0.82, 0.83, 0.82), Color(0.55, 0.68, 0.72), Color(0.95, 0.92, 0.85)][rng.randi_range(0, 3)]
		items.append([Transform3D(Basis().scaled(Vector3(w, h, w * rng.randf_range(0.7, 1.2))), Vector3(x, h * 0.5, z)), col])
	for k in 90:
		var h := rng.randf_range(6, 18)
		var w := rng.randf_range(12, 26)
		var x := rng.randf_range(-700, 700)
		var z := rng.randf_range(430, 560)
		var col: Color = [Color(0.78, 0.76, 0.72), Color(0.66, 0.64, 0.6), Color(0.72, 0.7, 0.62), Color(0.58, 0.6, 0.62)][rng.randi_range(0, 3)]
		items.append([Transform3D(Basis().scaled(Vector3(w, h, w * rng.randf_range(0.6, 1.0))), Vector3(x, h * 0.5, z)), col])
	var box := BoxMesh.new()
	box.size = Vector3.ONE
	var m := StandardMaterial3D.new()
	m.albedo_texture = tex
	m.vertex_color_use_as_albedo = true
	m.vertex_color_is_srgb = true
	m.uv1_scale = Vector3(3, 8, 1)
	m.roughness = 0.5
	_multimesh(box, items, m)

func _sideline() -> void:
	var bags := [Color(0.15, 0.2, 0.5), Color(0.6, 0.15, 0.12), Color(0.1, 0.1, 0.1), Color(0.2, 0.45, 0.3),
			Color(0.75, 0.6, 0.2)]
	for k in 12:
		var x := rng.randf_range(-22, 22)
		var z := -(Field.HALF_W + rng.randf_range(4.2, 5.5))
		_box(Vector3(0.55, 0.3, 0.32), Vector3(x, 0.15, z), bags[k % bags.size()]).rotation.y = rng.randf_range(0, PI)
		if k % 3 == 0:
			var bottle := MeshInstance3D.new()
			var cm := CylinderMesh.new()
			cm.top_radius = 0.04
			cm.bottom_radius = 0.04
			cm.height = 0.24
			bottle.mesh = cm
			bottle.material_override = _material(Color(0.3, 0.6, 0.85), 0.4)
			bottle.position = Vector3(x + 0.5, 0.12, z + 0.2)
			add_child(bottle)
	_box(Vector3(2.0, 0.08, 0.45), Vector3(-30.0, 0.45, -(Field.HALF_W + 6.0)), Color(0.45, 0.3, 0.18))
	for lx in [-30.8, -29.2]:
		_box(Vector3(0.08, 0.45, 0.4), Vector3(lx, 0.22, -(Field.HALF_W + 6.0)), Color(0.2, 0.2, 0.2))


func _box(sz: Vector3, pos: Vector3, c: Color) -> MeshInstance3D:
	var m := MeshInstance3D.new()
	var bm := BoxMesh.new()
	bm.size = sz
	m.mesh = bm
	m.material_override = _material(c, 0.9)
	m.position = pos
	add_child(m)
	return m


func _material(c: Color, rough: float) -> StandardMaterial3D:
	var m := StandardMaterial3D.new()
	m.albedo_color = c
	m.roughness = rough
	return m

static func build_mountains(parent: Node3D) -> void:
	var noise := FastNoiseLite.new()
	noise.fractal_type = FastNoiseLite.FRACTAL_RIDGED
	noise.fractal_octaves = 5
	var layers := [[-720.0, 14.0, 70.0, Color(0.13, 0.21, 0.22), Color(0.2, 0.29, 0.31), 999.0, 3, 0.0026],
			[-980.0, 25.0, 130.0, Color(0.26, 0.34, 0.41), Color(0.36, 0.44, 0.52), 112.0, 7, 0.0021],
			[-1260.0, 40.0, 170.0, Color(0.44, 0.51, 0.6), Color(0.56, 0.62, 0.7), 138.0, 11, 0.0017]]
	var snow := Color(0.88, 0.9, 0.94)
	for L in layers:
		noise.seed = L[6]
		noise.frequency = L[7]
		var st := SurfaceTool.new()
		st.begin(Mesh.PRIMITIVE_TRIANGLES)
		var n := 500
		var top: Array = []
		for i in n + 1:
			var x := -2200.0 + 4400.0 * i / n
			var v := clampf(noise.get_noise_1d(x) * 0.5 + 0.5, 0.0, 1.0)
			top.append(Vector3(x, lerpf(L[1], L[2], pow(v, 1.6)), L[0] + 30.0 * sin(x * 0.004)))
		for i in n:
			var a: Vector3 = top[i]
			var b: Vector3 = top[i + 1]
			var a0 := Vector3(a.x, -5.0, a.z)
			var b0 := Vector3(b.x, -5.0, b.z)
			var am := Vector3(a.x, minf(a.y, L[5]), a.z)
			var bm := Vector3(b.x, minf(b.y, L[5]), b.z)
			var rock_a: Color = (L[3] as Color).lerp(L[4], clampf(am.y / L[2], 0.0, 1.0))
			var rock_b: Color = (L[3] as Color).lerp(L[4], clampf(bm.y / L[2], 0.0, 1.0))
			var ca: Color = snow if a.y > L[5] else rock_a
			var cb: Color = snow if b.y > L[5] else rock_b
			var foot: Color = L[3]
			for tri in [[a0, foot, am, rock_a, bm, rock_b], [a0, foot, bm, rock_b, b0, foot],
					[am, rock_a, a, ca, b, cb], [am, rock_a, b, cb, bm, rock_b]]:
				for k in 3:
					st.set_color(tri[k * 2 + 1])
					st.add_vertex(tri[k * 2])
		var mi := MeshInstance3D.new()
		mi.mesh = st.commit()
		var mat := StandardMaterial3D.new()
		mat.vertex_color_use_as_albedo = true
		mat.vertex_color_is_srgb = true
		mat.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
		mat.cull_mode = BaseMaterial3D.CULL_DISABLED
		mi.material_override = mat
		mi.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		parent.add_child(mi)

const GUIDE_Z := Field.HALF_W + 80.0
const GUIDEWAY := [Vector3(720, 10, GUIDE_Z + 30.0), Vector3(320, 9, GUIDE_Z + 2.0), Vector3(0, 9, GUIDE_Z),
		Vector3(-220, 9, GUIDE_Z + 4.0), Vector3(-520, 12, GUIDE_Z + 40.0), Vector3(-920, 14, GUIDE_Z + 90.0)]
const DECK_W := 8.4
const DECK_D := 1.8
const TRACK := 2.1
const PIER_EVERY := 38.0
const CAR_LEN := 17.0
const CAR_GAP := 0.7
const CARS := 4
const TRAIN_SPEED := 19.5
const TRAIN_GAP := [60.0, 180.0]
const SIGN_W := "WATERFRONT"
const SIGN_E := "KING GEORGE"
var _way := Curve3D.new()
var _trains: Array = []
var _train_rng := RandomNumberGenerator.new()


func _guideway() -> void:
	for i in GUIDEWAY.size():
		var a: Vector3 = GUIDEWAY[maxi(i - 1, 0)]
		var b: Vector3 = GUIDEWAY[mini(i + 1, GUIDEWAY.size() - 1)]
		var h := (b - a) * 0.22
		_way.add_point(GUIDEWAY[i], -h, h)
	_way.bake_interval = 1.0
	var length := _way.get_baked_length()
	var concrete := Color(0.7, 0.7, 0.68)
	var beam := PackedVector2Array([Vector2(-2.5, -DECK_D), Vector2(2.5, -DECK_D), Vector2(DECK_W * 0.5, -0.3),
			Vector2(DECK_W * 0.5, 0.9), Vector2(DECK_W * 0.5 - 0.25, 0.9), Vector2(DECK_W * 0.5 - 0.25, 0.0),
			Vector2(-DECK_W * 0.5 + 0.25, 0.0), Vector2(-DECK_W * 0.5 + 0.25, 0.9), Vector2(-DECK_W * 0.5, 0.9),
			Vector2(-DECK_W * 0.5, -0.3)])
	var st := SurfaceTool.new()
	st.begin(Mesh.PRIMITIVE_TRIANGLES)
	_sweep(st, beam, true, concrete, length)
	for side in [-1.0, 1.0]:
		_sweep(st, PackedVector2Array([Vector2(side * TRACK + 0.8, 0.12), Vector2(side * TRACK - 0.8, 0.12)]), false,
				Color(0.27, 0.26, 0.25), length)
	var beam_mi := MeshInstance3D.new()
	beam_mi.mesh = st.commit()
	var bm := StandardMaterial3D.new()
	bm.vertex_color_use_as_albedo = true
	bm.vertex_color_is_srgb = true
	bm.roughness = 0.85
	bm.cull_mode = BaseMaterial3D.CULL_DISABLED
	beam_mi.material_override = bm
	add_child(beam_mi)
	var piers: Array = []
	var s := 0.0
	s = PIER_EVERY * 0.5
	while s < length:
		var at := _way.sample_baked(s)
		var basis: Basis = _frame(s)[1]
		var top := at.y - DECK_D
		piers.append([Transform3D(Basis().scaled(Vector3(1.7, top + 1.0, 1.7)), Vector3(at.x, (top - 1.0) * 0.5, at.z)), concrete.darkened(0.08)])
		piers.append([Transform3D(basis * Basis.from_scale(Vector3(4.4, 1.1, 2.0)), Vector3(at.x, top - 0.55, at.z)), concrete])
		s += PIER_EVERY
	var box := BoxMesh.new()
	box.size = Vector3.ONE
	var m := StandardMaterial3D.new()
	m.vertex_color_use_as_albedo = true
	m.vertex_color_is_srgb = true
	m.roughness = 0.85
	_multimesh(box, piers, m)
	_train_rng.randomize()
	for way in [1, -1]:
		var cars: Array = []
		for c in CARS:
			cars.append(_car(c == 0, c == CARS - 1, SIGN_W if way > 0 else SIGN_E))
		_trains.append({"way": way, "cars": cars, "s": -1.0, "wait": _train_rng.randf_range(10.0, 60.0)})
	var at_env := OS.get_environment("ULT_TRAIN")
	if at_env != "":
		_trains[0].s = float(at_env)
		_trains[0].wait = 0.0
	if OS.get_environment("ULT_TRAIN_E") != "":
		_trains[1].s = float(OS.get_environment("ULT_TRAIN_E"))
		_trains[1].wait = 0.0
	for tr: Dictionary in _trains:
		_place_train(tr)

func _sweep(st: SurfaceTool, shape: PackedVector2Array, closed: bool, colour: Color, length: float) -> void:
	var step := 2.0
	var n := int(ceil(length / step))
	var edges := shape.size() if closed else shape.size() - 1
	var prev: Array = []
	for k in n + 1:
		var f := _frame(minf(k * step, length))
		var b: Basis = f[1]
		var ring: Array = []
		for q in shape:
			ring.append((f[0] as Vector3) + b.x * q.x + b.y * q.y)
		if k > 0:
			for e in edges:
				var e2 := (e + 1) % shape.size()
				var a0: Vector3 = prev[e]
				var a1: Vector3 = prev[e2]
				var b0: Vector3 = ring[e]
				var b1: Vector3 = ring[e2]
				var nrm := (a1 - a0).cross(b0 - a0).normalized()
				st.set_color(colour.darkened(0.12 * (1.0 - absf(nrm.y))))
				st.set_normal(nrm)
				for v in [a0, a1, b1, a0, b1, b0]:
					st.add_vertex(v)
		prev = ring

func _frame(s: float) -> Array:
	var length := _way.get_baked_length()
	var at := _way.sample_baked(clampf(s, 0.0, length))
	var ahead := _way.sample_baked(clampf(s + 1.0, 0.0, length)) - _way.sample_baked(clampf(s - 1.0, 0.0, length))
	var z := ahead.normalized() if ahead.length() > 0.01 else Vector3.FORWARD
	var x := z.cross(Vector3.UP).normalized()
	var y := x.cross(z).normalized()
	return [at, Basis(x, y, z)]

func _car(front: bool, back: bool, sign: String) -> Node3D:
	var car := Node3D.new()
	var parts := [[Vector3(2.65, 2.6, CAR_LEN), Vector3(0, 1.75, 0), Color(0.94, 0.95, 0.96)],
			[Vector3(2.5, 0.45, CAR_LEN - 1.0), Vector3(0, 0.3, 0), Color(0.3, 0.31, 0.33)],
			[Vector3(2.68, 0.85, CAR_LEN - 1.2), Vector3(0, 2.1, 0), Color(0.12, 0.14, 0.17)],
			[Vector3(2.68, 0.22, CAR_LEN - 0.4), Vector3(0, 1.5, 0), Color(0.1, 0.3, 0.66)],
			[Vector3(2.68, 0.07, CAR_LEN - 0.4), Vector3(0, 1.33, 0), Color(0.96, 0.78, 0.12)]]
	var ends: Array = ([1.0] if front else []) + ([-1.0] if back else [])
	for end_s in ends:
		parts.append([Vector3(2.2, 1.1, 0.1), Vector3(0, 2.05, end_s * CAR_LEN * 0.5), Color(0.08, 0.09, 0.11)])
	for pt in parts:
		var mi := MeshInstance3D.new()
		var bm := BoxMesh.new()
		bm.size = pt[0]
		mi.mesh = bm
		mi.position = pt[1]
		mi.material_override = _material(pt[2], 0.45)
		mi.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		car.add_child(mi)
	for end_s in ends:
		var lb := Label3D.new()
		lb.text = sign
		lb.font_size = 56
		lb.pixel_size = 0.006
		lb.modulate = Color(1.0, 0.7, 0.15)
		lb.outline_size = 0
		lb.no_depth_test = false
		lb.shaded = false
		lb.double_sided = false
		lb.position = Vector3(0, 2.82, end_s * (CAR_LEN * 0.5 + 0.06))
		lb.rotation.y = 0.0 if end_s > 0.0 else PI
		car.add_child(lb)
	for side in [1.0, -1.0]:
		var sl := Label3D.new()
		sl.text = sign
		sl.font_size = 64
		sl.pixel_size = 0.008
		sl.modulate = Color(1.0, 0.7, 0.15)
		sl.outline_size = 0
		sl.shaded = false
		sl.double_sided = false
		sl.position = Vector3(side * 1.35, 2.75, 0)
		sl.rotation.y = side * PI * 0.5
		sl.scale = Vector3(-1, 1, 1)
		car.add_child(sl)
	car.visible = false
	add_child(car)
	return car


func _process(delta: float) -> void:
	if not is_visible_in_tree() or _trains.is_empty():
		return
	var length := _way.get_baked_length()
	for tr: Dictionary in _trains:
		var way: int = tr.way
		if float(tr.s) < 0.0:
			tr.wait = float(tr.wait) - delta
			if float(tr.wait) <= 0.0:
				tr.s = 0.0
		else:
			tr.s = float(tr.s) + TRAIN_SPEED * delta
			if float(tr.s) - CARS * (CAR_LEN + CAR_GAP) > length:
				tr.s = -1.0
				tr.wait = _train_rng.randf_range(TRAIN_GAP[0], TRAIN_GAP[1])
		_place_train(tr)

func _place_train(tr: Dictionary) -> void:
	var length := _way.get_baked_length()
	var way: int = tr.way
	var cars: Array = tr.cars
	for i in cars.size():
		var car: Node3D = cars[i]
		var run := float(tr.s) - (i * (CAR_LEN + CAR_GAP) + CAR_LEN * 0.5)
		var mid := run if way > 0 else length - run
		car.visible = float(tr.s) >= 0.0 and mid > CAR_LEN * 0.5 and mid < length - CAR_LEN * 0.5
		if not car.visible:
			continue
		var f := _frame(mid)
		var b: Basis = f[1]
		var wb := b if way > 0 else Basis(-b.x, b.y, -b.z)
		car.transform = Transform3D(wb, (f[0] as Vector3) + wb.x * TRACK + b.y * 0.2)
