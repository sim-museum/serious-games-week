# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

class_name NetPlay
extends Node

const PORT := 47070
const DISCOVER_PORT := 47071
const BEACON_EVERY := 1.0
var host_name := ""
var _beacon: PacketPeerUDP
var _beacon_t := 0.0
const SEND_TICKS := 4
const NET_DEV_BASE := 1000
enum Msg { STATE = 1, INPUT = 2, HELLO = 3, CAM = 4, PAD = 5 }

var role := ""
var enet: ENetConnection
var status := ""

var remotes: Array = []
var state := NetState.new()
var _tick_acc := 0
var _next_n := 1
var upnp_note := "asking the router to open the port ..."
var _upnp: UPNP = null
var _upnp_thread: Thread = null
signal remote_input(r: Dictionary, ev: InputEvent)
signal remotes_changed

var host_peer: ENetPacketPeer
var connected := false
var got_state := false
var mirror := NetState.new()
var states_seen := 0
var join_address := ""
var _retry_at := 0.0
var tries := 0
var view := {}
var my_name := ""


func host(port: int = PORT) -> bool:
	enet = ENetConnection.new()
	var err := enet.create_host_bound("*", port, 8, 3)
	if err != OK:
		status = "could not host on port %d (error %d): is another copy running?" % [port, err]
		enet = null
		return false
	enet.compress(ENetConnection.COMPRESS_ZSTD)
	role = "host"
	status = "hosting on port %d: nobody joined yet" % port
	_upnp_thread = Thread.new()
	_upnp_thread.start(_upnp_open.bind(port))
	return true


func _upnp_open(port: int) -> void:
	var u := UPNP.new()
	var note := ""
	var err := u.discover(2000, 2)
	if err != UPNP.UPNP_RESULT_SUCCESS or u.get_gateway() == null or not u.get_gateway().is_valid_gateway():
		note = "the router did not answer (UPnP): use a private network app, or forward UDP %d to this computer" % port
	elif u.add_port_mapping(port, port, "Vancouver Ultimate", "UDP") != UPNP.UPNP_RESULT_SUCCESS:
		note = "the router would not open UDP %d (UPnP): use a private network app, or forward it by hand" % port
	else:
		note = "router opened UDP %d; outside address %s" % [port, u.query_external_address()]
		_upnp = u
	(func() -> void: upnp_note = note).call_deferred()

var local := false


func host_local() -> bool:
	role = "host"
	local = true
	status = ""
	return true


func join(address: String, name_: String, port: int = PORT) -> bool:
	enet = ENetConnection.new()
	var err := enet.create_host(1, 3)
	if err != OK:
		status = "could not start the network (error %d)" % err
		return false
	enet.compress(ENetConnection.COMPRESS_ZSTD)
	join_address = address
	host_peer = enet.connect_to_host(address, port, 3)
	if host_peer == null:
		status = "could not reach %s" % address
		return false
	host_peer.set_timeout(0, 3000, 6000)
	tries = 1
	role = "client"
	my_name = name_
	status = "joining %s ..." % address
	return true


func stop() -> void:
	if _beacon != null:
		_beacon.close()
		_beacon = null
	if _upnp_thread != null:
		_upnp_thread.wait_to_finish()
		_upnp_thread = null
	if _upnp != null:
		_upnp.delete_port_mapping(PORT, "UDP")
		_upnp = null
	if enet != null:
		for r: Dictionary in remotes:
			(r.peer as ENetPacketPeer).peer_disconnect_now()
		if host_peer != null:
			host_peer.peer_disconnect_now()
		enet.flush()
		enet.destroy()
	enet = null
	role = ""


func is_host() -> bool:
	return role == "host"

func beacon(delta: float) -> void:
	if role != "host" or local:
		return
	_beacon_t -= delta
	if _beacon_t > 0.0:
		return
	_beacon_t = BEACON_EVERY
	if _beacon == null:
		_beacon = PacketPeerUDP.new()
		_beacon.set_broadcast_enabled(true)
		_beacon.set_dest_address("255.255.255.255", DISCOVER_PORT)
	var msg := JSON.stringify({"game": "vancouver_ultimate", "name": host_name, "port": PORT, "joined": remotes.size()})
	_beacon.put_packet(msg.to_utf8_buffer())

class LanSeek:
	var found := {}
	var _udp: PacketPeerUDP

	func start() -> bool:
		if _udp != null:
			return true
		_udp = PacketPeerUDP.new()
		if _udp.bind(DISCOVER_PORT) != OK:
			_udp = null
			return false
		return true

	func close() -> void:
		if _udp != null:
			_udp.close()
			_udp = null

	func poll() -> bool:
		var changed := false
		var now := Time.get_ticks_msec() / 1000.0
		while _udp != null and _udp.get_available_packet_count() > 0:
			var pkt := _udp.get_packet()
			var ip := _udp.get_packet_ip()
			var v: Variant = JSON.parse_string(pkt.get_string_from_utf8())
			if v is Dictionary and str(v.get("game", "")) == "vancouver_ultimate":
				if not found.has(ip):
					changed = true
				found[ip] = {"name": str(v.get("name", "")), "port": int(v.get("port", PORT)), "joined": int(v.get("joined", 0)), "seen": now}
		for ip: String in found.keys():
			if now - float(found[ip].seen) > 4.0:
				found.erase(ip)
				changed = true
		return changed


func is_client() -> bool:
	return role == "client"

func poll(roots: Dictionary = {}) -> void:
	if enet == null:
		return
	if is_client() and not connected and _retry_at > 0.0 and Time.get_ticks_msec() / 1000.0 >= _retry_at:
		_retry_at = 0.0
		tries += 1
		host_peer = enet.connect_to_host(join_address, PORT, 3)
		if host_peer != null:
			host_peer.set_timeout(0, 3000, 6000)
	for guard in 200:
		var ev: Array = enet.service(0)
		var t: int = ev[0]
		if t == ENetConnection.EVENT_NONE:
			break
		if t == ENetConnection.EVENT_ERROR:
			status = "network error"
			break
		var peer: ENetPacketPeer = ev[1]
		match t:
			ENetConnection.EVENT_CONNECT:
				if is_host():
					var r := {"peer": peer, "n": _next_n, "name": "player %d" % _next_n, "net": NetState.new_peer(),
							"full": true, "keys": {}, "ground": null, "ax_r": Vector3(1, 0, 0), "ax_u": Vector3(0, 0, -1),
							"kt": KeyThrow.new(), "drift": 0.0, "key_mouse": Vector2.ZERO,
							"pads": {}}
					_next_n += 1
					remotes.append(r)
					_host_status()
					remotes_changed.emit()
				else:
					connected = true
					status = "connected: waiting for the game"
					_send_client(Msg.HELLO, {"name": my_name})
			ENetConnection.EVENT_DISCONNECT:
				if is_host():
					for r: Dictionary in remotes.duplicate():
						if r.peer == peer:
							remotes.erase(r)
					_host_status()
					remotes_changed.emit()
				else:
					status = ("lost the host: trying again" if connected else
							("cannot reach the host at %s (try %d). Check: your private network app is on, the host's computer "
							+ "is in its list, and the host has the game hosting. Trying again ...") % [join_address, tries])
					connected = false
					got_state = false if not connected else got_state
					_retry_at = Time.get_ticks_msec() / 1000.0 + 3.0
			ENetConnection.EVENT_RECEIVE:
				var pk := peer.get_packet()
				if pk.size() < 1:
					continue
				var kind := pk[0]
				var body := pk.slice(1)
				if is_host():
					_host_receive(peer, kind, body)
				elif kind == Msg.STATE:
					var extra: Dictionary = mirror.apply(body, roots)
					states_seen += 1
					NetState.statics_set(extra.get("st", {}))
					view = extra.get("v", {})
					got_state = true


func _host_status() -> void:
	if remotes.is_empty():
		status = "hosting on port %d: nobody joined yet" % PORT
	else:
		status = "joined: " + ", ".join(remotes.map(func(r: Dictionary) -> String: return "%s (net%d)" % [r.name, r.n]))


func remote(n: int) -> Variant:
	for r: Dictionary in remotes:
		if r.n == n:
			return r
	return null


func _host_receive(peer: ENetPacketPeer, kind: int, body: PackedByteArray) -> void:
	var r: Variant = null
	for x: Dictionary in remotes:
		if x.peer == peer:
			r = x
	if r == null:
		return
	var m: Variant = bytes_to_var(body)
	if typeof(m) != TYPE_DICTIONARY:
		return
	match kind:
		Msg.HELLO:
			r.name = str(m.get("name", r.name)).left(24)
			_host_status()
			remotes_changed.emit()
		Msg.CAM:
			r.ax_r = m.get("r", r.ax_r)
			r.ax_u = m.get("u", r.ax_u)
		Msg.PAD:
			var d := clampi(int(m.get("d", 0)), 0, 1)
			var fresh: bool = not (r.pads as Dictionary).has(d)
			if fresh:
				r.pads[d] = {"ls": Vector2.ZERO, "rs": Vector2.ZERO, "lt": 0.0, "rt": 0.0}
			if m.get("t", "") == "js":
				r.pads[d] = {"ls": m.get("ls", Vector2.ZERO), "rs": m.get("rs", Vector2.ZERO), "lt": float(m.get("lt", 0.0)),
						"rt": float(m.get("rt", 0.0))}
			if fresh:
				remotes_changed.emit()
			if m.get("t", "") == "jb":
				var b := InputEventJoypadButton.new()
				b.device = NET_DEV_BASE + d
				b.button_index = int(m.get("b", 0)) as JoyButton
				b.pressed = bool(m.get("p", false))
				b.set_meta("pad", d)
				remote_input.emit(r, b)
		Msg.INPUT:
			if m.has("g"):
				r.ground = m.g
			if m.has("km"):
				r.key_mouse = m.km
			var ev := _event_from(m, r)
			if ev != null:
				remote_input.emit(r, ev)

func host_send(ticks: int, roots: Dictionary, view_for: Callable, force := false) -> bool:
	if not is_host() or remotes.is_empty():
		return false
	_tick_acc += ticks
	var due := force or _tick_acc >= SEND_TICKS
	for r: Dictionary in remotes:
		if r.full:
			due = true
	if not due:
		return false
	_tick_acc = 0
	state.capture(roots, {})
	var st := NetState.statics_now()
	for r: Dictionary in remotes:
		var full: bool = r.full
		r.full = false
		var out := PackedByteArray([Msg.STATE])
		var v: Dictionary = view_for.call(r)
		var alias: Dictionary = v.get("alias", {"mykeys": "keys%d" % int(v.seat)} if int(v.get("seat", -1)) >= 0 else {})
		out.append_array(state.packet_for(r.net, full, {"st": st, "v": v}, alias))
		(r.peer as ENetPacketPeer).send(0, out, ENetPacketPeer.FLAG_RELIABLE)
	return true

func _send_client(kind: int, m: Dictionary) -> void:
	if host_peer == null or not connected:
		return
	var out := PackedByteArray([kind])
	out.append_array(var_to_bytes(m))
	host_peer.send(1, out, ENetPacketPeer.FLAG_RELIABLE)

func send_event(ev: InputEvent, ground: Variant) -> void:
	var m := {}
	if ev is InputEventKey:
		var k := ev as InputEventKey
		if k.echo:
			return
		m = {"t": "k", "pk": int(k.physical_keycode), "kc": int(k.keycode), "p": k.pressed, "sh": k.shift_pressed,
				"ct": k.ctrl_pressed, "al": k.alt_pressed, "g": ground}
	elif ev is InputEventMouseButton:
		var b := ev as InputEventMouseButton
		m = {"t": "mb", "b": int(b.button_index), "p": b.pressed, "g": ground}
	elif ev is InputEventMouseMotion:
		m = {"t": "mm", "rel": (ev as InputEventMouseMotion).relative, "g": ground}
	else:
		return
	_send_client(Msg.INPUT, m)

func send_pad_button(d: int, button: int, pressed: bool) -> void:
	_send_client(Msg.PAD, {"t": "jb", "d": d, "b": button, "p": pressed})


func send_pad_sticks(d: int, ls: Vector2, rs: Vector2, lt: float, rt: float) -> void:
	_send_client(Msg.PAD, {"t": "js", "d": d, "ls": ls, "rs": rs, "lt": lt, "rt": rt})


func send_cam(right: Vector3, up: Vector3) -> void:
	_send_client(Msg.CAM, {"r": right, "u": up})

func _event_from(m: Dictionary, r: Dictionary) -> InputEvent:
	match str(m.get("t", "")):
		"k":
			var e := InputEventKey.new()
			e.physical_keycode = int(m.pk) as Key
			e.keycode = int(m.kc) as Key
			e.pressed = bool(m.p)
			e.shift_pressed = bool(m.get("sh", false))
			e.ctrl_pressed = bool(m.get("ct", false))
			e.alt_pressed = bool(m.get("al", false))
			if e.pressed:
				r.keys[e.physical_keycode] = true
			else:
				r.keys.erase(e.physical_keycode)
			return e
		"mb":
			var b := InputEventMouseButton.new()
			b.button_index = int(m.b) as MouseButton
			b.pressed = bool(m.p)
			return b
		"mm":
			var mm := InputEventMouseMotion.new()
			mm.relative = m.get("rel", Vector2.ZERO)
			return mm
	return null
