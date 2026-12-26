# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

class_name NetState
extends RefCounted

const REF := "\u0001r"

static var _classes := {}
static var _names := {}
static var unknown := {}


static func _setup() -> void:
	if not _classes.is_empty():
		return
	for e: Array in [["UltimateMatch", UltimateMatch], ["PlayerState", PlayerState], ["DiscState", DiscFlight.State],
			["Release", ThrowSolver.Release], ["Inner", Inner], ["Gamepad", Gamepad], ["KeyThrow", KeyThrow],
			["Moment", Moment]]:
		_classes[e[0]] = e[1]
		_names[e[1]] = e[0]


static func _make(cls: String) -> Object:
	match cls:
		"PlayerState":
			return PlayerState.new(0, 0, 0)
		"Inner":
			return Inner.new(RandomNumberGenerator.new())
		"UltimateMatch":
			return UltimateMatch.new(1, -1)
	var s: Variant = _classes.get(cls)
	return s.new() if s != null else null

const SKIP := {
	"UltimateMatch": ["human_log", "_ai_snap", "ai_plan", "ai_task", "pull_task", "pull_job", "_ttb_memo", "_fav_cache",
			"_fav_cache_n", "fav_mem", "learned", "learned_to"],
	"PlayerState": ["hist", "hist_i"],
}

var _ids := {}
var _next := 1
var _seen := {}
var _queue: Array = []
var _props := {}
var _sizes := {}


func _init() -> void:
	_setup()


func _prop_names(o: Object) -> Array:
	var s: Script = o.get_script()
	if _props.has(s):
		return _props[s]
	var out: Array = []
	var cls: String = _names.get(s, "")
	var skip: Array = SKIP.get(cls, [])
	for p: Dictionary in o.get_property_list():
		if int(p.usage) & PROPERTY_USAGE_SCRIPT_VARIABLE and not String(p.name) in skip:
			var t := int(p.type)
			if t in [TYPE_CALLABLE, TYPE_SIGNAL, TYPE_RID]:
				continue
			out.append(String(p.name))
	_props[s] = out
	return out


func _id_of(o: Object) -> int:
	var k := o.get_instance_id()
	if not _ids.has(k):
		_ids[k] = _next
		_next += 1
	var id: int = _ids[k]
	if not _seen.has(id):
		_seen[id] = o
		_queue.append(o)
	return id


func _enc(v: Variant) -> Variant:
	match typeof(v):
		TYPE_OBJECT:
			if v == null or not is_instance_valid(v):
				return null
			if not _names.has((v as Object).get_script()):
				if (v as Object).get_script() != null:
					unknown[str((v as Object).get_script().resource_path) + ":" + str(v)] = true
				return null
			return {REF: _id_of(v)}
		TYPE_ARRAY:
			var a: Array = []
			a.resize((v as Array).size())
			var i := 0
			for x: Variant in v:
				a[i] = _enc(x)
				i += 1
			return a
		TYPE_DICTIONARY:
			var d := {}
			for k: Variant in v:
				d[_enc(k)] = _enc(v[k])
			return d
		TYPE_CALLABLE, TYPE_SIGNAL, TYPE_RID:
			return null
	return v

var _snap := {}


func capture(roots: Dictionary, statics: Dictionary, sizes := false) -> void:
	_seen.clear()
	_queue.clear()
	var r := {}
	for n: String in roots:
		r[n] = _id_of(roots[n]) if roots[n] != null else 0
	var objs := {}
	var hs := {}
	var qi := 0
	while qi < _queue.size():
		var o: Object = _queue[qi]
		qi += 1
		var id: int = _ids[o.get_instance_id()]
		var vals := {}
		var h := {}
		for n: String in _prop_names(o):
			var raw: Variant = o.get(n)
			if typeof(raw) == TYPE_OBJECT and raw != null and not _names.has((raw as Object).get_script()):
				continue
			var e: Variant = _enc(raw)
			vals[n] = e
			h[n] = hash(e)
			if sizes:
				_sizes[_names.get(o.get_script(), "?") + "." + n] = var_to_bytes(e).size()
		objs[id] = [_names.get(o.get_script(), ""), vals]
		hs[id] = h
	for k: int in _ids.keys():
		if not _seen.has(_ids[k]):
			_ids.erase(k)
	_snap = {"r": r, "o": objs, "h": hs, "s": statics}

static func new_peer() -> Dictionary:
	return {"last": {}}

func packet_for(peer: Dictionary, full := false, extra: Variant = null, alias := {}) -> PackedByteArray:
	if full:
		peer.last = {}
	var last: Dictionary = peer.last
	var objs := {}
	for id: int in _snap.o:
		var h: Dictionary = _snap.h[id]
		var before: Dictionary = last.get(id, {})
		var fresh := before.is_empty()
		var vals: Dictionary = _snap.o[id][1]
		var changed := {}
		for n: String in h:
			if fresh or before.get(n, -1) != h[n]:
				changed[n] = vals[n]
		last[id] = h
		if fresh or not changed.is_empty():
			objs[id] = [_snap.o[id][0], changed]
	var gone: Array = []
	for id: int in last.keys():
		if not _snap.o.has(id):
			gone.append(id)
			last.erase(id)
	var r: Dictionary = _snap.r
	if not alias.is_empty():
		r = r.duplicate()
		for k: String in alias:
			r[k] = _snap.r.get(alias[k], 0)
	return var_to_bytes({"r": r, "o": objs, "g": gone, "s": _snap.s if extra == null else extra, "full": full})

func encode(roots: Dictionary, statics: Dictionary, peer: Dictionary, full := false) -> PackedByteArray:
	capture(roots, statics, full)
	return packet_for(peer, full)

func biggest(n: int) -> Array:
	var ks: Array = _sizes.keys()
	ks.sort_custom(func(a: String, b: String) -> bool: return _sizes[a] > _sizes[b])
	return ks.slice(0, n).map(func(k: String) -> String: return "%s %d" % [k, _sizes[k]])

var _objs := {}
var last_roots := {}

func root(n: String) -> Object:
	return _objs.get(int(last_roots.get(n, 0)))

func apply(bytes: PackedByteArray, roots: Dictionary) -> Dictionary:
	var pk: Variant = bytes_to_var(bytes)
	if typeof(pk) != TYPE_DICTIONARY:
		return {}
	if pk.get("full", false):
		_objs.clear()
	last_roots = pk.r
	for n: String in pk.r:
		var id: int = pk.r[n]
		if id > 0 and roots.has(n) and roots[n] != null:
			_objs[id] = roots[n]
	for id: int in pk.o:
		if not _objs.has(id):
			var made := _make(pk.o[id][0])
			if made != null:
				_objs[id] = made
	for id: int in pk.o:
		var o: Object = _objs.get(id)
		if o == null:
			continue
		var ch: Dictionary = pk.o[id][1]
		for n: String in ch:
			_assign(o, n, _dec(ch[n]))
	for id: int in pk.g:
		_objs.erase(id)
	return pk.s


func _dec(v: Variant) -> Variant:
	match typeof(v):
		TYPE_DICTIONARY:
			if (v as Dictionary).size() == 1 and (v as Dictionary).has(REF):
				return _objs.get(int(v[REF]))
			var d := {}
			for k: Variant in v:
				d[_dec(k)] = _dec(v[k])
			return d
		TYPE_ARRAY:
			var a: Array = []
			a.resize((v as Array).size())
			var i := 0
			for x: Variant in v:
				a[i] = _dec(x)
				i += 1
			return a
	return v

static func _assign(o: Object, n: String, v: Variant) -> void:
	var cur: Variant = o.get(n)
	if typeof(cur) == TYPE_ARRAY and typeof(v) == TYPE_ARRAY and (cur as Array).is_typed():
		var c: Array = cur
		v = Array(v, c.get_typed_builtin(), c.get_typed_class_name(), c.get_typed_script())
	elif typeof(cur) == TYPE_DICTIONARY and typeof(v) == TYPE_DICTIONARY and (cur as Dictionary).is_typed():
		var cd: Dictionary = cur
		v = Dictionary(v, cd.get_typed_key_builtin(), cd.get_typed_key_class_name(), cd.get_typed_key_script(),
				cd.get_typed_value_builtin(), cd.get_typed_value_class_name(), cd.get_typed_value_script())
	elif typeof(cur) == TYPE_FLOAT and typeof(v) == TYPE_INT:
		v = float(v)
	o.set(n, v)

static func statics_now() -> Dictionary:
	return {"pl": Field.pitch_l, "pw": Field.pitch_w, "pg": Field.pitch_goal, "plines": Field.pitch_lines,
			"pn": Field.pitch_n, "udbh": ThrowBundle.udbh_on}


static func statics_set(s: Dictionary) -> void:
	if s.is_empty():
		return
	Field.pitch_l = s.pl
	Field.pitch_w = s.pw
	Field.pitch_goal = s.pg
	Field.pitch_lines = s.plines
	Field.pitch_n = s.pn
	ThrowBundle.udbh_on = s.udbh
