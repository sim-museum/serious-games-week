# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

class_name Athlete
extends Node3D

const PLAYERS_DIR := "res://assets/players/"
const VARIANTS := ["as1", "as2", "as3", "as4", "as5", "w1", "w2", "w4", "w5"]
const PICKUP_VARIANTS := ["a", "b", "c", "d", "sa1", "se1", "me1", "om1", "sa2", "se2", "me2", "om2"]
const ROSTERS := [["as1", "as4", "as2", "w2", "as3", "as5", "as1"],
		["w4", "w2", "as3", "me1", "w2", "as2", "w4"]]
const HAIR_TINT := {"as1": Color(0.22, 0.2, 0.19), "as2": Color(0.3, 0.27, 0.25), "as3": Color(0.4, 0.37, 0.35),
		"as4": Color(0.22, 0.2, 0.19), "as5": Color(0.4, 0.37, 0.35), "c": Color(0.22, 0.2, 0.19),
		"sa1": Color(0.18, 0.16, 0.15), "sa2": Color(0.2, 0.18, 0.17), "se1": Color(0.2, 0.18, 0.17),
		"se2": Color(0.22, 0.2, 0.19), "me1": Color(0.28, 0.22, 0.18), "me2": Color(0.25, 0.2, 0.17),
		"om1": Color(0.75, 0.72, 0.68), "om2": Color(0.5, 0.48, 0.46),
		"w2": Color(0.45, 0.33, 0.22)}
const SKIN_TINT := {"sa1": Color(0.66, 0.5, 0.4), "sa2": Color(0.64, 0.48, 0.38), "se1": Color(0.9, 0.8, 0.68),
		"se2": Color(0.88, 0.77, 0.65), "me1": Color(0.86, 0.74, 0.62), "me2": Color(0.84, 0.72, 0.6)}
const HAIR_NODES := ["ponytail", "braid", "bob", "short0", "afro", "long0"]
const TURN_RATE := 9.0
const FACE_MOVE := 2.2
const STANCE_STILL := 2.5
const STANCE_EASE := 4.0
const CATCH_HIGH_FROM := 0.82
const CATCH_LOW_BELOW := 0.6
const THROW_LEAD := 0.15
const THROW_CLIPS := {"backhand": ["backhand_keyed"], "pull": ["backhand_keyed"], "pull_forehand": ["forehand"],
		"forehand": ["forehand"], "hammer": ["hammer"],
		"high_backhand": ["high_backhand"], "high_forehand": ["high_forehand"],
		"low_backhand": ["low_backhand"], "low_forehand": ["low_forehand_v"], "fake": ["fake"],
		"cloud": ["high_backhand"],
		"blade": ["backhand", "backhand2"], "scoober": ["scoober"], "push": ["forehand"],
		"upside_down_backhand": ["forehand"],
		"freestyle": ["freestyle"],
		"lefty_forehand": ["lefty_forehand"],
		"forehand_bounce": ["forehand_bounce"],
		"layout": ["layout2"],
		"drop_down": ["drop_down"], "pile_dive": ["pile_dive"], "pile_kneel": ["pile_kneel"], "knees_head": ["knees_head"], "pile_lean": ["pile_lean"],
		"cheer_jump": ["cheer_jump"],
		"pull_taps": ["pull_taps"]}
const CHEER_LOOPS := {"drop_down": "drop_down_after", "pile_dive": "pile_dive_after", "pile_kneel": "pile_kneel_after", "pile_lean": "pile_lean_after",
		"knees_head": "knees_head_after"}
const CHEER_LOOPED := ["cheer_jump"]

const FULL_CLIPS := {"backhand": "backhand_full", "forehand": "forehand_full", "low_forehand": "low_forehand_full",
		"forehand_bounce": "forehand_bounce_full"}
const FULL_MARGIN := 0.15
const UNHURRIED_REL := 0.6
const STEP_NEEDED := 0.8
const STEP_OUT_FROM := 14.5
const STEP_OUT_CLIP := "forehand_step_v"

static func step_out_forehand(sim: UltimateMatch) -> bool:
	if sim.windup_kind != "forehand" or sim.practice == "throw" or sim.pending == null or sim.pending.state == null \
			or sim.pending.bounce > 0.0:
		return false
	var a := sim.pending.arrival - sim.pending.state.pos
	return Vector2(a.x, a.z).length() >= STEP_OUT_FROM
const FACE_THROW := ["backhand_keyed", "backhand_full", "forehand", "forehand_full", "forehand_fake", "low_forehand", "low_forehand_v", "forehand_step_v", "low_forehand_full",
		"forehand_bounce", "forehand_bounce_full"]
var throw_heading := Vector3.ZERO
var face_dir := Vector3.ZERO
var _drawn_step := Vector3.ZERO

static var _clips := {}
static var _scenes := {}
static var _tops := {}
const GRIP := 0.08
const DISC_R := 0.13
const OWF_GRIP := 0.09
const OWF_UNDER := 0.035
const OWF_TAKE := 0.3
const OWF_CLIPS := ["forehand_bounce", "forehand_bounce_full"]

var model: Node3D
var skeleton: Skeleton3D
var anim: AnimationPlayer
var tree: AnimationTree
var yaw := 0.0
var foot_lock: FootLock
var head_look: HeadLook
var hand_reach: HandReach
var hands_final: Array[Vector3] = [Vector3.ZERO, Vector3.ZERO]
var hands_seen := false
var arm_final := [Vector3.ZERO, Vector3.ZERO]
var disc_held := Vector3.ZERO
var drawn_h := 1.645
var body_k := 1.0
var lefty := false
var composure: Composure
var toes_final: Array[Vector3] = [Vector3.ZERO, Vector3.ZERO]
var shoulders_final := 0.0
var head_final := Vector3.ZERO
var _toes: Array = []
var hand_bone := -1
var off_hand_bone := -1
var number_back: Label3D
var throwing := ""
var throw_clock := 0.0
var _run_speed := 1.0
var stance := 0.0
var mark_pose := ""
var squat := 0.0
const SQUAT := 0.12
const UPRIGHT := 0.3
var drop := 0.0
var hips_final := 0.0
const MARK_DROP := 0.22
const TIGHT_DROP := 0.28
const DENY_DROP := 0.04
const CUP_DROP := 0.10
const LUNGE_DROP := 0.18
const DRIVE_DROP := 0.12
const READY_DROP := 0.05
const READY_SPEED := 1.5
const DROP_EASE := 0.8
var catch_clip := ""
var dive_lock := 0.0
var catching := 0.0
var _has_catch := false
var _has_stance := false
var _has_move := false
var _plant_seen := 0
var _drive_seen := 0
var _move_left := 0.0
var _move_kind := ""
var _move_face := Vector3.ZERO
const DEF_ROLES := ["guard", "mark", "zone", "cover"]
const MOVE_FADE_IN := 0.06
const MOVE_FADE_OUT := 0.18


static func clips() -> Dictionary:
	if _clips.is_empty():
		var f := FileAccess.open(PLAYERS_DIR + "clips.json", FileAccess.READ)
		_clips = JSON.parse_string(f.get_as_text())
	return _clips

func set_body(height: float, left: bool) -> void:
	var top: float = _tops.get(_variant, 0.0)
	if top <= 0.0:
		for m: MeshInstance3D in model.find_children("*", "MeshInstance3D", true, false):
			if String(m.name) == "Body":
				top = m.get_aabb().end.y
		_tops[_variant] = top
	body_k = height / top if top > 1.0 else 1.0
	drawn_h = height
	lefty = left
	model.scale = Vector3(-body_k if left else body_k, body_k, body_k)
	for l: Label3D in model.find_children("*", "Label3D", true, false):
		l.scale.x = -1.0 if left else 1.0

var _variant := ""


func setup(variant: String, kit: Dictionary, number: int) -> void:
	_variant = variant
	if not _scenes.has(variant):
		_scenes[variant] = load(PLAYERS_DIR + "athlete_%s.glb" % variant)
	model = (_scenes[variant] as PackedScene).instantiate()
	add_child(model)
	skeleton = model.find_children("*", "Skeleton3D", true, false)[0]
	anim = model.find_children("*", "AnimationPlayer", true, false)[0]
	hand_bone = skeleton.find_bone("RightHand")
	off_hand_bone = skeleton.find_bone("LeftHand")
	_tint(kit, variant)
	_build_tree(variant)
	composure = Composure.new()
	skeleton.add_child(composure)
	foot_lock = FootLock.new()
	skeleton.add_child(foot_lock)
	foot_lock.setup(skeleton, self)
	head_look = HeadLook.new()
	skeleton.add_child(head_look)
	head_look.setup(skeleton, self)
	hand_reach = HandReach.new()
	skeleton.add_child(hand_reach)
	hand_reach.setup(skeleton, self)
	grip = Grip.new()
	skeleton.add_child(grip)
	grip.setup(skeleton)
	_toes = [skeleton.find_bone("LeftToeBase"), skeleton.find_bone("RightToeBase")]
	skeleton.skeleton_updated.connect(_on_skeleton_updated)
	_add_numbers(number, kit)


func _tint(kit: Dictionary, variant: String) -> void:
	for m: MeshInstance3D in model.find_children("*", "MeshInstance3D", true, false):
		var n := String(m.name)
		if HAIR_TINT.has(variant) and HAIR_NODES.any(func(h): return n.contains(h)):
			var hm := m.get_active_material(0)
			if hm is BaseMaterial3D:
				var dup := (hm as BaseMaterial3D).duplicate() as BaseMaterial3D
				dup.albedo_color = HAIR_TINT[variant]
				m.material_override = dup
			continue
		if SKIN_TINT.has(variant) and n == "Body":
			var sm := m.get_active_material(0)
			if sm is BaseMaterial3D:
				var sk := (sm as BaseMaterial3D).duplicate() as BaseMaterial3D
				sk.albedo_color = SKIN_TINT[variant]
				m.material_override = sk
			continue
		var c := Color.TRANSPARENT
		if n.begins_with("Jersey"):
			c = kit["jersey"]
		elif n.begins_with("Shorts"):
			c = kit["shorts"]
		elif n.begins_with("Sleeves") or n.begins_with("KneeSleeves") or n.begins_with("Headband"):
			c = kit["sleeves"]
		if c.a == 0.0:
			continue
		var mat := StandardMaterial3D.new()
		mat.albedo_color = c
		mat.roughness = 0.85
		m.material_override = mat


func _build_tree(variant: String) -> void:
	var info: Dictionary = clips()["clips"]
	var lib_names := anim.get_animation_list()
	var bs := AnimationNodeBlendSpace2D.new()
	bs.min_space = Vector2(-4.0, -3.0)
	bs.max_space = Vector2(4.0, 8.0)
	bs.blend_mode = AnimationNodeBlendSpace2D.BLEND_MODE_INTERPOLATED
	for name: String in info:
		var c: Dictionary = info[name]
		if not c["loop"]:
			continue
		var a_name := _anim_name(lib_names, name)
		if a_name == "":
			continue
		anim.get_animation(a_name).loop_mode = Animation.LOOP_LINEAR
		var node := AnimationNodeAnimation.new()
		node.animation = a_name
		var v: Dictionary = c["velocity"].get(variant, c["velocity"].values()[0])
		var pos := Vector2(v["right"], v["forward"])
		if name == "idle":
			pos = Vector2.ZERO
		bs.add_blend_point(node, pos, -1, StringName(a_name))
		if pos.y > _run_speed:
			_run_speed = pos.y
	var bt := AnimationNodeBlendTree.new()
	bt.add_node("loco", bs)
	var scale := AnimationNodeTimeScale.new()
	bt.add_node("scale", scale)
	bt.connect_node("scale", 0, "loco")
	var throw_anim := AnimationNodeAnimation.new()
	throw_anim.animation = _anim_name(lib_names, "backhand")
	bt.add_node("throw_anim", throw_anim)
	var seek := AnimationNodeTimeSeek.new()
	bt.add_node("seek", seek)
	bt.connect_node("seek", 0, "throw_anim")
	var shot := AnimationNodeOneShot.new()
	shot.fadein_time = 0.08
	shot.fadeout_time = 0.35
	bt.add_node("throw", shot)
	var under := "scale"
	var plant_name := _anim_name(lib_names, "plant")
	if plant_name != "" and _anim_name(lib_names, "drive") != "":
		var m_anim := AnimationNodeAnimation.new()
		m_anim.animation = plant_name
		bt.add_node("move_anim", m_anim)
		var m_seek := AnimationNodeTimeSeek.new()
		bt.add_node("move_seek", m_seek)
		bt.connect_node("move_seek", 0, "move_anim")
		var m_shot := AnimationNodeOneShot.new()
		m_shot.fadein_time = MOVE_FADE_IN
		m_shot.fadeout_time = MOVE_FADE_OUT
		bt.add_node("move", m_shot)
		bt.connect_node("move", 0, "scale")
		bt.connect_node("move", 1, "move_seek")
		under = "move"
		_has_move = true
	var stance_name := _anim_name(lib_names, "mark")
	if stance_name != "":
		anim.get_animation(stance_name).loop_mode = Animation.LOOP_LINEAR
		var st_anim := AnimationNodeAnimation.new()
		st_anim.animation = stance_name
		bt.add_node("stance_anim", st_anim)
		var st := AnimationNodeBlend2.new()
		bt.add_node("stance", st)
		bt.connect_node("stance", 0, under)
		bt.connect_node("stance", 1, "stance_anim")
		under = "stance"
		_has_stance = true
	var hold := AnimationNodeTimeScale.new()
	bt.add_node("throw_ts", hold)
	bt.connect_node("throw_ts", 0, "seek")
	bt.connect_node("throw", 0, under)
	bt.connect_node("throw", 1, "throw_ts")
	var catch_name := _anim_name(lib_names, "catch")
	if catch_name != "":
		var c_anim := AnimationNodeAnimation.new()
		c_anim.animation = catch_name
		bt.add_node("catch_anim", c_anim)
		var c_seek := AnimationNodeTimeSeek.new()
		bt.add_node("catch_seek", c_seek)
		bt.connect_node("catch_seek", 0, "catch_anim")
		var c_shot := AnimationNodeOneShot.new()
		c_shot.fadein_time = 0.06
		c_shot.fadeout_time = 0.25
		c_shot.filter_enabled = true
		var sk_path := String(model.get_path_to(skeleton))
		for i in skeleton.get_bone_count():
			var bn := skeleton.get_bone_name(i)
			if bn in ["LowerBack", "Spine", "Spine1", "Neck", "Neck1", "Head"] or bn.contains("Shoulder") \
					or bn.contains("Arm") or bn.contains("Hand") or bn.contains("Finger") or bn.contains("Thumb"):
				c_shot.set_filter_path(NodePath(sk_path + ":" + bn), true)
		bt.add_node("catch", c_shot)
		bt.connect_node("catch", 0, "throw")
		bt.connect_node("catch", 1, "catch_seek")
		bt.connect_node("output", 0, "catch")
		_has_catch = true
	else:
		bt.connect_node("output", 0, "throw")
	tree = AnimationTree.new()
	tree.tree_root = bt
	model.add_child(tree)
	tree.anim_player = tree.get_path_to(anim)
	tree.active = true

func _move_cues(p: PlayerState, dt: float) -> void:
	_move_left -= dt
	if not _has_move:
		return
	var busy := is_throwing() or p.cheer != "" or catching < 0.4
	if p.plant != _plant_seen:
		_plant_seen = p.plant
		if not busy:
			_start_move("plant", p.plant_way)
	if p.drive != _drive_seen:
		_drive_seen = p.drive
		if not busy:
			var d_kind := "def_drive" if p.role in DEF_ROLES and _anim_name(anim.get_animation_list(), "def_drive") != "" else "drive"
			_start_move(d_kind, Vector3.ZERO)


func _start_move(kind: String, face: Vector3) -> void:
	var a_name := _anim_name(anim.get_animation_list(), kind)
	if a_name == "":
		return
	var node := (tree.tree_root as AnimationNodeBlendTree).get_node("move_anim") as AnimationNodeAnimation
	node.animation = a_name
	tree.set("parameters/move_seek/seek_request", 0.0)
	tree.set("parameters/move/request", AnimationNodeOneShot.ONE_SHOT_REQUEST_FIRE)
	_move_kind = kind
	_move_face = face
	_move_left = anim.get_animation(a_name).length


func _anim_name(names: PackedStringArray, want: String) -> String:
	if want in names:
		return want
	for n in names:
		if n.begins_with(want):
			return n
	return ""

func _add_numbers(number: int, kit: Dictionary) -> void:
	var spine := skeleton.find_bone("Spine1")
	if spine < 0 or number <= 0:
		return
	var att := BoneAttachment3D.new()
	att.bone_name = "Spine1"
	skeleton.add_child(att)
	var rest := skeleton.get_bone_global_rest(spine)
	var back_h := rest.origin.y
	for side in [-1.0, 1.0]:
		var l := Label3D.new()
		l.text = str(number)
		l.font_size = 96 if side < 0 else 48
		l.pixel_size = 0.0028
		l.outline_size = 6
		l.modulate = kit["number"]
		l.outline_modulate = kit["outline"]
		l.double_sided = false
		var want := Transform3D(Basis(Vector3.UP, PI if side < 0 else 0.0),
				Vector3(0.0, back_h - 0.02, 0.14 * side))
		l.transform = rest.affine_inverse() * want
		att.add_child(l)
		if side < 0:
			number_back = l

func update_from(p: PlayerState, look: Vector3, dt: float, step := Vector3.ZERO, crouch := 0.0) -> void:
	if p.cheer_n != _cheer_seen:
		_cheer_seen = p.cheer_n
		start_cheer(p.cheer, p.cheer_face, p.pos)
	throw_clock += dt * _throw_rate
	if _cheer_hold >= 0.0 and throw_clock >= _cheer_hold:
		_cheer_hold = -1.0
		if not _cheer_loop(String(CHEER_LOOPS.get(throwing, ""))):
			tree.set("parameters/throw_ts/scale", 0.0)
	_lift = lerpf(_lift, p.lift, 1.0 - exp(-5.0 * dt))
	_move_cues(p, dt)
	if _throw_wait > 0.0:
		_throw_wait -= dt
		if _throw_wait <= 0.0:
			_fire_throw(0.0)
	if hand_reach != null:
		hand_reach.clock = throw_clock
	if _fake_stop >= 0.0:
		_fake_stop -= dt
		if _fake_stop < 0.0:
			_throw_wait = 0.0
			tree.set("parameters/throw_ts/scale", 0.0)
			tree.set("parameters/throw/request", AnimationNodeOneShot.ONE_SHOT_REQUEST_FADE_OUT)
	catching += dt
	dive_lock = maxf(0.0, dive_lock - dt)
	var facing := throw_heading != Vector3.ZERO and is_throwing()
	if not facing and throw_heading != Vector3.ZERO and throw_clock > 0.5:
		throw_heading = Vector3.ZERO
	if facing:
		step = Vector3.ZERO
		crouch = 0.0
	var flick_still := hand_reach != null and hand_reach.flick and _throw_wait > 0.0
	if flick_still:
		step = _drawn_step
	_drawn_step = _drawn_step.lerp(step, 1.0 - exp(-14.0 * dt))
	position = Vector3(p.pos.x + _drawn_step.x, _lift, p.pos.z + _drawn_step.z)
	var v := Vector3(p.vel.x, 0.0, p.vel.z)
	var speed := v.length()
	var want := yaw
	if facing:
		want = atan2(throw_heading.x, throw_heading.z)
	elif speed > FACE_MOVE:
		want = atan2(v.x, v.z)
	else:
		var to := Vector3(look.x - p.pos.x, 0.0, look.z - p.pos.z)
		if to.length() > 0.5:
			want = atan2(to.x, to.z)
		elif speed > 0.3:
			want = atan2(v.x, v.z)
	if _move_left > 0.0 and not facing:
		if _move_kind == "plant" and _move_face != Vector3.ZERO:
			want = atan2(_move_face.x, _move_face.z)
		elif _move_kind == "drive" and speed > 0.3:
			want = atan2(v.x, v.z)
	if face_dir != Vector3.ZERO and not facing:
		want = atan2(face_dir.x, face_dir.z)
	var d := wrapf(want - yaw, -PI, PI)
	if dive_lock <= 0.0 and not flick_still:
		yaw += clampf(d, -TURN_RATE * dt, TURN_RATE * dt)
	rotation = Vector3(0.0, yaw, 0.0)
	var f := Vector3(sin(yaw), 0.0, cos(yaw))
	var r := Vector3(-cos(yaw), 0.0, sin(yaw))
	var b := Vector2(v.dot(r), v.dot(f))
	var s := 1.0
	if b.length() > _run_speed:
		s = b.length() / _run_speed
		b = b / s
	tree.set("parameters/loco/blend_position", b)
	tree.set("parameters/scale/scale", s)
	if p.inner != null:
		composure.nerves = p.inner.nerves
		composure.slump = p.inner.slump()
	var want_stance := 0.0
	if p.role == "mark" or (p.role == "zone" and p.zone_role == "cup"):
		want_stance = clampf(1.0 - speed / STANCE_STILL, 0.0, 1.0)
	var mark_drop := MARK_DROP
	if p.role == "mark" and mark_pose == "tight":
		mark_drop = TIGHT_DROP
	elif p.role == "mark" and mark_pose == "deny_high":
		want_stance = minf(want_stance, UPRIGHT)
		mark_drop = DENY_DROP
	var want_drop := 0.0
	if p.role == "mark":
		want_drop = mark_drop * want_stance
	elif p.role == "zone" and p.zone_role == "cup":
		want_drop = CUP_DROP * want_stance
	want_drop = maxf(want_drop, LUNGE_DROP * clampf(crouch, 0.0, 1.0))
	if p.burst > 0.0:
		want_drop = maxf(want_drop, DRIVE_DROP)
	if not _cheering and p.cheer == "" and not p.benched and speed < READY_SPEED:
		want_drop = maxf(want_drop, READY_DROP * (1.0 - speed / READY_SPEED))
	if is_throwing() or catching < 0.6 or dive_lock > 0.0:
		want_drop = 0.0
	drop = move_toward(drop, want_drop * body_k, DROP_EASE * dt)
	if foot_lock != null:
		foot_lock.drop = drop
	want_stance = maxf(want_stance, clampf(crouch, 0.0, 1.0))
	stance = move_toward(stance, want_stance, STANCE_EASE * dt)
	squat = 0.0
	model.scale.y = body_k
	if _has_stance:
		tree.set("parameters/stance/blend_amount", stance)

const FREE_ARM_TOP := 1.3


func start_throw(kind: String, lead: float, release_point := Vector3.INF, huck := false, heading := Vector3.ZERO,
		pivot := Vector3.INF, is_fake := false, step_out := false) -> void:
	_fake_stop = -1.0
	var options: Array = THROW_CLIPS.get(kind, THROW_CLIPS["backhand"])
	var clip: String = options[randi() % options.size()]
	var full: String = FULL_CLIPS.get(kind, "")
	if full != "" and clips()["clips"].has(full) and lead >= float(clips()["clips"][full]["release"]) - FULL_MARGIN:
		clip = full
	if is_fake and kind == "forehand":
		clip = "forehand_fake"
	var step_part := 1.0
	var step_full := float(ThrowSolver.RELEASE_FORWARD.get(kind, 0.0)) * ThrowSolver.body_k
	if step_full > 0.0 and release_point != Vector3.INF and heading.length() > 0.01:
		step_part = (release_point - (pivot if pivot != Vector3.INF else global_position)).dot(Vector3(heading.x, 0, heading.z).normalized()) / step_full
	if clip == "backhand_keyed" and step_part < STEP_NEEDED:
		clip = ["backhand", "backhand2", "backhand_v"][randi() % 3]
	if step_out and kind == "forehand" and not is_fake and step_part >= STEP_NEEDED and clips()["clips"].has(STEP_OUT_CLIP):
		clip = STEP_OUT_CLIP
	throw_heading = Vector3(heading.x, 0, heading.z).normalized() if clip in FACE_THROW and heading.length() > 0.01 \
			else Vector3.ZERO
	var node := (tree.tree_root as AnimationNodeBlendTree).get_node("throw_anim") as AnimationNodeAnimation
	node.animation = _anim_name(anim.get_animation_list(), clip)
	var rel := float(clips()["clips"][clip]["release"])
	throwing = clip
	_throw_rate = 1.0
	if lead > rel and not is_fake and rel > 0.05:
		_throw_rate = rel / lead
		_throw_wait = 0.0
		throw_clock = 0.0
		_fire_throw(0.0)
	else:
		_throw_wait = maxf(0.0, lead - rel)
		throw_clock = rel - lead
		if _throw_wait <= 0.0:
			_fire_throw(maxf(0.0, rel - lead))
	if hand_reach != null:
		hand_reach.clock = throw_clock
		hand_reach.own_windup = clip in FACE_THROW
		hand_reach.clip_reaches = clip in FACE_THROW and step_part >= STEP_NEEDED
		hand_reach.flick = clip in ["forehand", "forehand_full"]
		var high_rel := release_point != Vector3.INF and release_point.y - global_position.y > FREE_ARM_TOP * body_k
		hand_reach.free_arm = clip in ["backhand_keyed", "backhand_full", "forehand", "forehand_full"] \
				and step_part >= STEP_NEEDED and not high_rel
		if release_point != Vector3.INF and OS.get_environment("ULT_NO_REACH") == "":
			var to_middle := GRIP * body_k + (-DISC_R if kind in HandReach.TRAILS else DISC_R)
			if clip in OWF_CLIPS:
				to_middle = OWF_GRIP * body_k
			hand_reach.reach(release_point, rel, clip == "lefty_forehand", false, kind, heading, to_middle, lefty)
		else:
			hand_reach.clear()


var _throw_wait := 0.0
var grip: Grip
var _throw_rate := 1.0
const CHEER_HOLD_BACK := 0.45
var _cheer_seen := 0
var _cheer_hold := -1.0
var _cheering := false
var _lift := 0.0

func start_cheer(clip: String, face: Vector3, at: Vector3) -> void:
	if clip == "" or not clips()["clips"].has(clip):
		if _cheering:
			_cheering = false
			_cheer_hold = -1.0
			dive_lock = 0.0
			tree.set("parameters/throw_ts/scale", 1.0)
			tree.set("parameters/throw/request", AnimationNodeOneShot.ONE_SHOT_REQUEST_FADE_OUT)
		return
	if face != Vector3.INF:
		var to := Vector3(face.x - at.x, 0.0, face.z - at.z)
		if to.length() > 0.05:
			yaw = atan2(to.x, to.z)
			rotation = Vector3(0.0, yaw, 0.0)
	start_throw(clip, 0.0)
	throw_heading = Vector3.ZERO
	_cheering = true
	dive_lock = 1e6
	if clip in CHEER_LOOPED:
		_set_looping(clip)
		_cheer_hold = -1.0
		return
	_cheer_hold = maxf(0.0, float(clips()["clips"][clip]["length"]) - CHEER_HOLD_BACK)

func _cheer_loop(loop: String) -> bool:
	if loop == "" or not clips()["clips"].has(loop):
		return false
	var node := (tree.tree_root as AnimationNodeBlendTree).get_node("throw_anim") as AnimationNodeAnimation
	node.animation = _anim_name(anim.get_animation_list(), loop)
	_set_looping(loop)
	throwing = loop
	tree.set("parameters/seek/seek_request", 0.0)
	tree.set("parameters/throw_ts/scale", 1.0)
	return true


func _set_looping(clip: String) -> void:
	var a_name := _anim_name(anim.get_animation_list(), clip)
	if a_name != "":
		anim.get_animation(a_name).loop_mode = Animation.LOOP_LINEAR
var disc_follow: Node3D
var _fake_stop := -1.0

func start_fake(kind: String, lead: float, release_point: Vector3, heading: Vector3, short: float,
		pivot := Vector3.INF) -> void:
	start_throw(kind, lead, release_point, false, heading, pivot, true)
	_fake_stop = maxf(0.05, lead - short)
	if hand_reach != null and hand_reach.aim != Vector3.INF:
		hand_reach.stop_at = hand_reach.rel_at - short


func _fire_throw(at: float) -> void:
	tree.set("parameters/seek/seek_request", at)
	tree.set("parameters/throw_ts/scale", _throw_rate)
	tree.set("parameters/throw/request", AnimationNodeOneShot.ONE_SHOT_REQUEST_FIRE)

const EASY_LOW := 0.35
const EASY_HIGH := 1.08
func start_catch(lead: float, height: float = 1.3, easy := false) -> void:
	if not _has_catch:
		return
	var clip := "catch"
	if easy and height >= EASY_LOW * drawn_h and height <= EASY_HIGH * drawn_h:
		clip = "catch"
	elif height >= CATCH_HIGH_FROM * drawn_h:
		clip = "catch_high" if height > drawn_h + 0.1 and randf() < 0.5 else "catch_high2"
	elif height < CATCH_LOW_BELOW * drawn_h:
		clip = "catch_low"
	if not clips()["clips"].has(clip):
		clip = "catch"
	var node := (tree.tree_root as AnimationNodeBlendTree).get_node("catch_anim") as AnimationNodeAnimation
	node.animation = _anim_name(anim.get_animation_list(), clip)
	catch_clip = clip
	var rel: float = float(clips()["clips"][clip]["release"])
	tree.set("parameters/catch_seek/seek_request", maxf(0.0, rel - lead))
	tree.set("parameters/catch/request", AnimationNodeOneShot.ONE_SHOT_REQUEST_FIRE)
	catching = 0.0

func dive_toward(target: Vector3, lead: float) -> void:
	var to := Vector3(target.x - global_position.x, 0.0, target.z - global_position.z)
	if to.length() > 0.1:
		yaw = atan2(to.x, to.z)
		rotation = Vector3(0.0, yaw, 0.0)
	dive_lock = float(clips()["clips"]["layout"]["length"]) if clips()["clips"].has("layout") else 1.5
	start_throw("layout", lead)

static func catch_lead(sim: UltimateMatch) -> float:
	if not sim.phase in [UltimateMatch.Phase.FLIGHT, UltimateMatch.Phase.PULL] or sim.receiver == null or sim.disc.time < 0.1:
		return -1.0
	var r: PlayerState = sim.receiver
	if sim.phase == UltimateMatch.Phase.PULL and sim._pull_wait(r):
		var t_fall := (sim.disc.pos.y - r.height * UltimateMatch.PULL_CHEST) / maxf(-sim.disc.vel.y, 0.5)
		return t_fall if t_fall >= 0.0 and t_fall < 0.25 else -1.0
	var to := Vector3(r.pos.x - sim.disc.pos.x, 0, r.pos.z - sim.disc.pos.z)
	var v := Vector3(sim.disc.vel.x, 0, sim.disc.vel.z)
	var closing := v.dot(to.normalized()) if to.length() > 0.01 else v.length()
	if closing < 1.0:
		return -1.0
	var t := maxf(to.length() - UltimateMatch.REACH, 0.0) / closing
	return t if t < 0.25 else -1.0

static func catch_height(sim: UltimateMatch, lead: float) -> float:
	return clampf(sim.disc.pos.y + sim.disc.vel.y * lead, 0.0, UltimateMatch.CATCH_TOP)

func throw_now(kind: String = "backhand") -> void:
	start_throw(kind, THROW_LEAD)

func is_lefty_throwing() -> bool:
	return throwing == "lefty_forehand" and is_throwing()


func is_throwing() -> bool:
	return bool(tree.get("parameters/throw/active"))

func hand_position() -> Vector3:
	var left := throwing == "lefty_forehand" and is_throwing()
	if hands_seen:
		return disc_held if not left else hands_final[1]
	var b := off_hand_bone if left else hand_bone
	if b < 0:
		return global_position + Vector3(0, 1.0, 0)
	return skeleton.global_transform * skeleton.get_bone_global_pose(b).origin


func blend_position() -> Vector2:
	return tree.get("parameters/loco/blend_position")

func head_world() -> Vector3:
	return skeleton.global_transform * head_final if head_final != Vector3.ZERO else Vector3.ZERO

func _on_skeleton_updated() -> void:
	for k in 2:
		toes_final[k] = skeleton.global_transform * skeleton.get_bone_global_pose(_toes[k]).origin
	var la := skeleton.find_bone("LeftArm")
	var ra := skeleton.find_bone("RightArm")
	shoulders_final = 0.5 * (skeleton.get_bone_global_pose(la).origin.y + skeleton.get_bone_global_pose(ra).origin.y)
	var hd := skeleton.get_bone_global_pose(skeleton.find_bone("Head"))
	head_final = hd.origin + hd.basis.y * 0.2
	hips_final = skeleton.get_bone_global_pose(skeleton.find_bone("Hips")).origin.y
	if hand_bone >= 0:
		hands_final[0] = skeleton.global_transform * skeleton.get_bone_global_pose(hand_bone).origin
	if off_hand_bone >= 0:
		hands_final[1] = skeleton.global_transform * skeleton.get_bone_global_pose(off_hand_bone).origin
	if hand_bone >= 0:
		var hb := skeleton.get_bone_global_pose(hand_bone)
		var y := (skeleton.global_transform.basis * hb.basis.y).normalized()
		var flat := Vector3(y.x, 0.0, y.z)
		if flat.length() < 0.2:
			flat = global_transform.basis.z
		var along_hand := flat.normalized()
		var trail := hand_reach.trailing() if hand_reach != null else 0.0
		if trail > 0.0 and hand_reach.heading != Vector3.ZERO:
			var fwd_part := along_hand.dot(hand_reach.heading)
			if fwd_part > 0.0:
				along_hand = along_hand.lerp(-hand_reach.heading, fwd_part * trail).normalized()
		var hold := y * GRIP * body_k + along_hand * DISC_R
		if throwing in OWF_CLIPS and is_throwing() and hand_reach != null and hand_reach.rel_at > 0.0:
			var palm := y * OWF_GRIP * body_k + Vector3.DOWN * OWF_UNDER * body_k
			hold = hold.lerp(palm, smoothstep(0.0, OWF_TAKE * hand_reach.rel_at, throw_clock))
		var w := hand_reach.snap() if hand_reach != null else 0.0
		if w > 0.0 and hand_reach.heading != Vector3.ZERO:
			var to_aim: Vector3 = hand_reach.aim - hands_final[0] if hand_reach.free_arm else hand_reach.heading * hand_reach.grip
			if trail > 0.0 and hand_reach.rel_at >= UNHURRIED_REL:
				to_aim += hand_reach.heading * (hold.dot(hand_reach.heading) - to_aim.dot(hand_reach.heading))
			hold = hold.lerp(to_aim, w)
		disc_held = hands_final[0] + hold
		if disc_follow != null:
			disc_follow.global_position = disc_held
	if hand_bone >= 0:
		var pa: int = skeleton.get_bone_parent(hand_bone)
		arm_final = [skeleton.global_transform * skeleton.get_bone_global_pose(skeleton.get_bone_parent(pa)).origin,
				skeleton.global_transform * skeleton.get_bone_global_pose(pa).origin]
	hands_seen = true
