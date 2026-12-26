# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

class_name DiscFlight
extends RefCounted

const RHO := 1.23
const AREA := 0.0568
const MASS := 0.175
const CL0 := 0.1
const CLA := 1.4
const CD0 := 0.08
const CDA := 2.72
const ALPHA0 := -4.0 * PI / 180.0
const G := Vector3(0.0, -9.81, 0.0)
const RADIUS := 0.137

static var rigid := true
const COEF_SETS := {"hummel": [0.3331, 1.9124, 0.1769, 0.685, -0.0821, 0.4338],
		"potts": [0.2, 2.96, 0.08, 2.72, -0.02, 0.13]}
static var coef: Array = COEF_SETS["potts"]
const H_CL0 := 0.3331
const H_CLA := 1.9124
const H_CD0 := 0.1769
const H_CDA := 0.685
const H_CM0 := -0.0821
const H_CMA := 0.4338
const H_CMQ := -1.44e-2
const H_CRR := 0.00171
const H_CRP := -1.25e-2
const H_CNR := -3.41e-5
const H_AREA := 0.057
const H_D := 0.269
const IZZ := 0.00235
const IXX := 0.00122

const POWER_TWIST := 45.0
const POWER_TWIST_V := 27.0
const POWER_LEVEL := 1.2
static var POWER_HOVER := 0.97
const POWER_ALPHA_MAX := 10.0


class State:
	extends RefCounted
	var pos: Vector3
	var vel: Vector3
	var normal: Vector3
	var ang := Vector3.ZERO
	var time := 0.0
	var power := false
	var p_roll0 := 0.0
	var p_twist := 0.0
	var p_alpha := 0.0
	var p_topped := false

	func _init(p: Vector3 = Vector3.ZERO, v: Vector3 = Vector3.ZERO, n: Vector3 = Vector3.UP) -> void:
		pos = p
		vel = v
		normal = n.normalized()

	func set_spin(w: float) -> void:
		ang = normal * (w * IZZ)

	func spin() -> float:
		return ang.dot(normal) / IZZ

	func turn(yaw: float) -> void:
		vel = vel.rotated(Vector3.UP, yaw)
		normal = normal.rotated(Vector3.UP, yaw)
		ang = ang.rotated(Vector3.UP, yaw)

	func copy() -> State:
		var s := State.new(pos, vel, normal)
		s.ang = ang
		s.time = time
		s.power = power
		s.p_roll0 = p_roll0
		s.p_twist = p_twist
		s.p_alpha = p_alpha
		s.p_topped = p_topped
		return s


static func angle_of_attack(vel: Vector3, normal: Vector3) -> float:
	if vel.length_squared() < 1e-6:
		return 0.0
	return -asin(clampf(vel.normalized().dot(normal), -1.0, 1.0))


static func acceleration(vel: Vector3, normal: Vector3, wind: Vector3 = Vector3.ZERO) -> Vector3:
	var air := vel - wind
	var v2 := air.length_squared()
	if v2 < 1e-6:
		return G
	var vhat := air / sqrt(v2)
	var alpha := -asin(clampf(vhat.dot(normal), -1.0, 1.0))
	var q := 0.5 * RHO * v2 * AREA
	var lift_dir := normal - normal.dot(vhat) * vhat
	var lift := Vector3.ZERO
	if lift_dir.length_squared() > 1e-9:
		lift = lift_dir.normalized() * q * (CL0 + CLA * alpha)
	var drag := -vhat * q * (CD0 + CDA * (alpha - ALPHA0) * (alpha - ALPHA0))
	return G + (lift + drag) / MASS

static func omega(ang: Vector3, n: Vector3) -> Vector3:
	var along := ang.dot(n)
	return (ang - n * along) / IXX + n * (along / IZZ)

static func rigid_rates(v: Vector3, n: Vector3, L: Vector3, wind: Vector3) -> Array:
	var air := v - wind
	var v2 := air.length_squared()
	var w := omega(L, n)
	var w_spin := w.dot(n)
	if v2 < 1e-6:
		return [G, n * (H_CNR * w_spin)]
	var vm := sqrt(v2)
	var vhat := air / vm
	var vn := air.dot(n)
	var vp := air - n * vn
	var vp_len := vp.length()
	var alpha := atan2(-vn, vp_len)
	var q := 0.5 * RHO * v2 * H_AREA
	var u_vp := vp / vp_len if vp_len > 1e-6 else Vector3.ZERO
	var u_pitch := u_vp.cross(n)
	var cl: float = coef[0] + coef[1] * alpha
	var a0: float = -coef[0] / coef[1]
	var cd: float = coef[2] + coef[3] * (alpha - a0) * (alpha - a0)
	var lift_dir := u_pitch.cross(vhat)
	var acc := G + (lift_dir * (cl * q) - vhat * (cd * q)) / MASS
	var roll := q * H_D * (sqrt(H_D / 9.81) * H_CRR * (-w_spin) + H_CRP * w.dot(u_vp))
	var pitch: float = q * H_D * (coef[4] + coef[5] * alpha + H_CMQ * w.dot(u_pitch))
	var torque := u_vp * roll + u_pitch * pitch + n * (H_CNR * w_spin)
	return [acc, torque]

static func rigid_step(s: State, dt: float, wind: Vector3) -> void:
	var p0 := s.pos
	var v0 := s.vel
	var n0 := s.normal
	var l0 := s.ang
	var k1 := rigid_rates(v0, n0, l0, wind)
	var nd1 := omega(l0, n0).cross(n0)
	var v1: Vector3 = v0 + k1[0] * (dt * 0.5)
	var n1 := (n0 + nd1 * (dt * 0.5)).normalized()
	var l1: Vector3 = l0 + k1[1] * (dt * 0.5)
	var k2 := rigid_rates(v1, n1, l1, wind)
	var nd2 := omega(l1, n1).cross(n1)
	var v2: Vector3 = v0 + k2[0] * (dt * 0.5)
	var n2 := (n0 + nd2 * (dt * 0.5)).normalized()
	var l2: Vector3 = l0 + k2[1] * (dt * 0.5)
	var k3 := rigid_rates(v2, n2, l2, wind)
	var nd3 := omega(l2, n2).cross(n2)
	var v3: Vector3 = v0 + k3[0] * dt
	var n3 := (n0 + nd3 * dt).normalized()
	var l3: Vector3 = l0 + k3[1] * dt
	var k4 := rigid_rates(v3, n3, l3, wind)
	var nd4 := omega(l3, n3).cross(n3)
	s.pos = p0 + (v0 + v1 * 2.0 + v2 * 2.0 + v3) * (dt / 6.0)
	s.vel = v0 + (k1[0] + k2[0] * 2.0 + k3[0] * 2.0 + k4[0]) * (dt / 6.0)
	s.normal = (n0 + (nd1 + nd2 * 2.0 + nd3 * 2.0 + nd4) * (dt / 6.0)).normalized()
	s.ang = l0 + (k1[1] + k2[1] * 2.0 + k3[1] * 2.0 + k4[1]) * (dt / 6.0)
	s.time += dt

static func power_normal(s: State, air: Vector3, t: float, alpha: float) -> Vector3:
	var vhat := air.normalized()
	var up := Vector3.UP - vhat * vhat.y
	if up.length_squared() < 1e-9:
		up = Vector3.RIGHT
	up = up.normalized()
	var roll := s.p_roll0 + s.p_twist * smoothstep(0.0, POWER_LEVEL, t)
	return (up.rotated(vhat, roll) * cos(alpha) - vhat * sin(alpha)).normalized()

static func power_alpha(s: State, air: Vector3) -> float:
	if not s.p_topped:
		return s.p_alpha
	var q := 0.5 * RHO * air.length_squared() * H_AREA
	var a0: float = -coef[0] / coef[1]
	if q < 1e-6:
		return deg_to_rad(POWER_ALPHA_MAX)
	var cl := POWER_HOVER * MASS * 9.81 / q
	return clampf((cl - float(coef[0])) / float(coef[1]), a0, deg_to_rad(POWER_ALPHA_MAX))

static func power_acc(s: State, v: Vector3, t: float, wind: Vector3) -> Vector3:
	var air := v - wind
	var v2 := air.length_squared()
	if v2 < 1e-6:
		return G
	var alpha := power_alpha(s, air)
	var n := power_normal(s, air, t, alpha)
	var vhat := air / sqrt(v2)
	var lift_dir := n - vhat * n.dot(vhat)
	if lift_dir.length_squared() > 1e-9:
		lift_dir = lift_dir.normalized()
	var a0: float = -coef[0] / coef[1]
	var q := 0.5 * RHO * v2 * H_AREA
	var cl: float = coef[0] + coef[1] * alpha
	var cd: float = coef[2] + coef[3] * (alpha - a0) * (alpha - a0)
	return G + (lift_dir * (cl * q) - vhat * (cd * q)) / MASS

static func power_step(s: State, dt: float, wind: Vector3) -> void:
	var a1 := power_acc(s, s.vel, s.time, wind)
	var v_mid := s.vel + a1 * (dt * 0.5)
	var a2 := power_acc(s, v_mid, s.time + dt * 0.5, wind)
	s.pos += v_mid * dt
	var was_up := s.vel.y > 0.0
	s.vel += a2 * dt
	s.time += dt
	if not s.p_topped and was_up and s.vel.y <= 0.0:
		s.p_topped = true
	var w := s.spin()
	var air := s.vel - wind
	if air.length_squared() > 1e-6:
		s.normal = power_normal(s, air, s.time, power_alpha(s, air))
	s.ang = s.normal * (w * IZZ)

static func step(s: State, dt: float, wind: Vector3 = Vector3.ZERO) -> void:
	if s.power:
		power_step(s, dt, wind)
		return
	if rigid:
		rigid_step(s, dt, wind)
		return
	var a1 := acceleration(s.vel, s.normal, wind)
	var v_mid := s.vel + a1 * (dt * 0.5)
	var a2 := acceleration(v_mid, s.normal, wind)
	s.pos += v_mid * dt
	s.vel += a2 * dt
	s.time += dt

static func attitude(heading: Vector3, pitch: float, roll: float) -> Vector3:
	var right := heading.cross(Vector3.UP).normalized()
	var n := Vector3.UP.rotated(right, pitch)
	return n.rotated(heading, roll).normalized()

static func simulate(s0: State, dt: float = 1.0 / 120.0, catch_height: float = 0.0,
		max_time: float = 12.0, wind: Vector3 = Vector3.ZERO) -> Array:
	var s := s0.copy()
	var path: Array = [[0.0, s.pos]]
	while s.time < max_time:
		var prev := s.pos
		step(s, dt, wind)
		path.append([s.time, s.pos])
		if s.pos.y <= catch_height and s.vel.y < 0.0 and prev.y > catch_height:
			break
		if s.pos.y <= 0.0:
			break
	return path

static func simulate_to(s0: State, dt: float, from: Vector3, heading: Vector3, dist: float,
		max_time: float = 12.0, wind: Vector3 = Vector3.ZERO) -> Array:
	var s := s0.copy()
	var path: Array = [[0.0, s.pos]]
	var o := Vector3(from.x, 0.0, from.z)
	while s.time < max_time:
		step(s, dt, wind)
		path.append([s.time, s.pos])
		if s.pos.y <= 0.0 or (Vector3(s.pos.x, 0.0, s.pos.z) - o).dot(heading) >= dist:
			break
	return path
