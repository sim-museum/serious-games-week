# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
extends SceneTree

var out: FileAccess


func f(x: float) -> String:
	return "f:" + PackedFloat64Array([x]).to_byte_array().hex_encode()


func v(x: Vector3) -> String:
	return "v:" + PackedFloat32Array([x.x, x.y, x.z]).to_byte_array().hex_encode()


func w(x: Vector2) -> String:
	return "w:" + PackedFloat32Array([x.x, x.y]).to_byte_array().hex_encode()


func i(x: int) -> String:
	return "i:" + str(x)


func rec(op: String, ins: Array, outs: Array) -> void:
	out.store_line(op + " " + " ".join(PackedStringArray(ins)) + " | " + " ".join(PackedStringArray(outs)))


func _init() -> void:
	var args := OS.get_cmdline_user_args()
	out = FileAccess.open(args[0], FileAccess.WRITE)
	for s in [1, 5, 11, 10, 12345678901, -3, 0, 1 * 13 + 5]:
		var r := RandomNumberGenerator.new()
		r.seed = s
		var toks: Array = []
		for n in 400:
			toks.append(f(r.randf()))
			toks.append(f(r.randf_range(0.93, 1.0)))
			toks.append(f(r.randf_range(-2.5, 3.7)))
			toks.append(f(r.randfn(0.0, 1.0)))
			toks.append(f(r.randfn(1.2, 0.3)))
			toks.append(i(r.randi_range(0, 6)))
			toks.append(i(r.randi_range(10, -3)))
			toks.append(i(r.randi()))
		rec("rng", [i(s)], toks)
	var src := RandomNumberGenerator.new()
	src.seed = 99
	var scal: Array = [0.0, -0.0, 1.0, -1.0, 0.5, 1e-7, -3.25, 100.0, 0.1, 2.0 / 3.0, PI, -PI / 2.0]
	for n in 300:
		scal.append(src.randf_range(-60.0, 60.0) * src.randf())
		scal.append(src.randfn(0.0, 3.0))
	var vecs: Array = [Vector3.ZERO, Vector3.UP, Vector3(1e-6, 0, 0), Vector3(3, 4, 0), Vector3(-0.0, 2, -5)]
	for n in 300:
		vecs.append(Vector3(src.randf_range(-50, 50), src.randf_range(-1, 8), src.randf_range(-60, 60)))
	for k in vecs.size():
		var a: Vector3 = vecs[k]
		var b: Vector3 = vecs[(k * 7 + 3) % vecs.size()]
		var s: float = scal[k % scal.size()]
		var t: float = scal[(k * 5 + 1) % scal.size()]
		var ax := Vector3(b.x, b.y + 0.3, b.z).normalized()
		if ax == Vector3.ZERO:
			ax = Vector3.UP
		rec("v3", [v(a), v(b), f(s), f(t), v(ax)], [
			f(a.length()), f(a.length_squared()), v(a.normalized()), f(a.distance_to(b)), f(a.dot(b)),
			v(a.cross(b)), v(a.rotated(Vector3.UP, s)), v(a.rotated(ax, t)), v(a.lerp(b, t)),
			v(a.limit_length(absf(s))), f(a.signed_angle_to(b, Vector3.UP)), f(a.angle_to(b)),
			v(a.snapped(Vector3(0.5, 0.25, 0.1))), v(a.move_toward(b, absf(s))), v(a.direction_to(b)),
			v(a * s), v(a / (t if t != 0.0 else 1.5)), v(s * a), v(a + b), v(a - b), v(a * b), f(a.distance_squared_to(b)),
			v(-a)])
		var a2 := Vector2(a.x, a.z)
		var b2 := Vector2(b.x, b.y)
		rec("v2", [w(a2), w(b2), f(s), f(t)], [
			f(a2.length()), w(a2.normalized()), f(a2.angle()), w(a2.rotated(s)), f(a2.dot(b2)), f(a2.cross(b2)),
			f(a2.distance_to(b2)), f(a2.angle_to(b2)), w(a2.limit_length(absf(t))), w(a2.lerp(b2, t)),
			w(a2 * s), w(a2 + b2), w(a2 - b2), w(Vector2.from_angle(s))])
	for k in scal.size():
		var a: float = scal[k]
		var b: float = scal[(k * 3 + 2) % scal.size()]
		var c: float = scal[(k * 11 + 5) % scal.size()]
		rec("sc", [f(a), f(b), f(c)], [
			f(clampf(a, minf(b, c), maxf(b, c))), f(maxf(a, b)), f(minf(a, b)), f(signf(a)), f(lerpf(a, b, c)),
			f(deg_to_rad(a)), f(rad_to_deg(a)), f(wrapf(a, -PI, PI)), f(smoothstep(b, c, a)),
			f(move_toward(a, b, absf(c))), f(snappedf(a, 0.25)), f(fposmod(a, 3.0)), i(posmod(int(a * 10.0), 7)),
			i(roundi(a)), f(sin(a)), f(cos(a)), f(atan2(a, b)), f(sqrt(absf(a))), f(exp(clampf(a, -30, 30))),
			f(asin(clampf(a, -1, 1))), f(acos(clampf(b, -1, 1))), f(pow(absf(a), 0.7)), f(log(absf(a) + 1.0)),
			i(int(a)), f(absf(a)), f(fmod(a, 2.5)), f(round(a))])
	out.close()
	print("gd_math_corpus: written ", args[0])
	quit(0)
