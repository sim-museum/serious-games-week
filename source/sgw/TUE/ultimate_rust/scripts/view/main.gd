# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

extends Node3D

const PIVOT_STEP := 0.55
const KITS := [
	{"jersey": Color(0.93, 0.93, 0.95), "shorts": Color(0.1, 0.13, 0.28), "sleeves": Color(0.08, 0.1, 0.2),
		"number": Color(0.1, 0.13, 0.3), "outline": Color(0.9, 0.9, 0.95), "ring": Color(0.85, 0.85, 0.95)},
	{"jersey": Color(0.42, 0.08, 0.12), "shorts": Color(0.06, 0.05, 0.06), "sleeves": Color(0.05, 0.04, 0.05),
		"number": Color(0.97, 0.97, 0.97), "outline": Color(0.1, 0.02, 0.03), "ring": Color(0.6, 0.12, 0.16)},
]
const LIGHTS := {
	"day": {"sun": [55.0, -30.0], "colour": Color(1, 1, 1), "energy": 1.1, "top": Color(0.32, 0.52, 0.82),
		"horizon": Color(0.72, 0.8, 0.88), "ambient": 1.0},
	"late": {"sun": [14.0, -150.0], "colour": Color(1.0, 0.8, 0.58), "energy": 1.45, "top": Color(0.3, 0.45, 0.72),
		"horizon": Color(0.95, 0.78, 0.6), "ambient": 0.7},
	"coast": {"sun": [34.0, -40.0], "colour": Color(0.93, 0.95, 1.0), "energy": 0.8, "top": Color(0.48, 0.58, 0.7),
		"horizon": Color(0.8, 0.84, 0.87), "ambient": 1.2},
}
const LIGHT_SHIRTS := [Color(0.95, 0.95, 0.95), Color(0.84, 0.85, 0.87), Color(0.96, 0.93, 0.82), Color(0.97, 0.9, 0.58),
		Color(0.72, 0.84, 0.95), Color(0.95, 0.8, 0.82)]
const DARK_SHIRTS := [Color(0.06, 0.06, 0.07), Color(0.1, 0.13, 0.3), Color(0.2, 0.21, 0.23), Color(0.1, 0.25, 0.15),
		Color(0.35, 0.07, 0.1), Color(0.22, 0.12, 0.3)]
const SHORTS := [Color(0.06, 0.06, 0.07), Color(0.12, 0.14, 0.3), Color(0.4, 0.4, 0.42), Color(0.62, 0.55, 0.4),
		Color(0.15, 0.28, 0.18), Color(0.6, 0.1, 0.1), Color(0.2, 0.35, 0.65)]
const LAYOUT_LEAD := 0.1
const OBSERVER_KIT := {"jersey": Color(1.0, 0.45, 0.08), "shorts": Color(0.06, 0.05, 0.06), "sleeves": Color(0.06, 0.05, 0.06),
		"number": Color.BLACK, "outline": Color.BLACK}
const OBSERVER_VARIANTS := ["w4", "as2"]
const OBSERVER_OFF := 2.5
const CAMERAS := ["thrower", "field", "tower", "sideline", "behind", "above", "head", "player", "upfield", "turn", "end"]
const HEAD_RATE := 2.6
const EASY_ALONE := 3.0
const MOUSE_YAW := 0.004
const TRACK_PORT := 4242
const TRACK_FRESH := 0.5
var cam_fixed := true
var head_yaw := 0.0
var head_stick := false
var track_yaw := 0.0
var track_pitch := 0.0
var track_at := -1e9
var _track: PacketPeerUDP
var head_tracker := false
var fkeys := false
const LOCAL_GROUPS := [
	{"label": "the keyboard and pad 1 one player, pad 2 another", "groups": [["pad1", "keys"], ["pad2"]]},
	{"label": "each its own player", "groups": [["pad1"], ["pad2"], ["keys"]]},
	{"label": "the keyboard and pad 2 one player, pad 1 another", "groups": [["pad1"], ["pad2", "keys"]]},
	{"label": "the keyboard one player, pads 1 and 2 another", "groups": [["pad1", "pad2"], ["keys"]]},
	{"label": "all three one player", "groups": [["pad1", "pad2", "keys"]]},
]
var local_groups := 0
var _group_active := {}
var keys_advanced := false
const SIMPLE_KEYS := {KEY_KP_1: [KEY_LEFT, "low"], KEY_KP_3: [KEY_RIGHT, "low"], KEY_KP_7: [KEY_LEFT, "hook"],
		KEY_KP_9: [KEY_RIGHT, "hook"]}
const SIMPLE_HOOK := 2
const FKEY_PAD := {KEY_F1: KEY_KP_1, KEY_F2: KEY_KP_2, KEY_F3: KEY_KP_3, KEY_F4: KEY_KP_4, KEY_F5: KEY_KP_5,
		KEY_F6: KEY_KP_6, KEY_F7: KEY_KP_7, KEY_F8: KEY_KP_8, KEY_F9: KEY_KP_9, KEY_F10: KEY_KP_0, KEY_F11: KEY_KP_PERIOD,
		KEY_F12: KEY_KP_ENTER}
const FKEY_SHIFT := {KEY_F1: KEY_KP_DIVIDE, KEY_F2: KEY_KP_MULTIPLY, KEY_F3: KEY_KP_SUBTRACT, KEY_F4: KEY_KP_ADD}
var _fk_down := {}
var _track_busy := false
const UP_BACK := [11.0, 32.0]
const UP_RISE := 0.55
const UP_AHEAD := 0.5
const UP_SPREAD := 0.7
const UP_EASE := 1.5
var up_back := 14.0
const PLANT_CROUCH := 0.8
const HOLD_CROUCH := 0.45
const THROWER_BACK := 6.0
const THROWER_UP := 4.2
const THROWER_LOOK := 12.0
const ABOVE_PITCH := 38.0
const ABOVE_FOV := 50.0
const ABOVE_MARGIN := 0.9
const ABOVE_TOP := 0.66
const ABOVE_BOTTOM := 0.7
const ABOVE_NEAREST := 6.0
const FIELD_GREEN := Color(0.2, 0.47, 0.22)
const GRASS := Color(0.16, 0.38, 0.18)
const LINE := Color(0.95, 0.95, 0.92)

var sim: UltimateMatch
var analysis: AnalysisScreen
var last_game_screen: LastGameScreen
var last_game := {}
var _timeline: Array = []
var _parked := {}
var bodies: Array = [[], []]
var subs: Array = []
var observers: Array = []
var windups_drawn := 0
var taps_drawn := -1
var _sim_acc := 0.0
var fakes_drawn := 0
var layouts_drawn := 0
var bites_drawn := 0
var interceptions_drawn := 0
var leaps_drawn := 0
var jumps_drawn := 0
var catch_drawn := -1
var tags: Array = [[], []]
var rings: Array = [[], []]
var arrows: Array = [[], []]
const ARROW_COLOUR := Color(0.2, 0.5, 1.0, 0.85)
const ARROW_MAX := 12.0
var disc_node: MeshInstance3D
var shadow: MeshInstance3D
var target_marker: MeshInstance3D
var recv_marker: MeshInstance3D
var catch_ring: MeshInstance3D
var catch_ring_mats: Array = []
var basket_node: Node3D
var wall_nodes: Array = []
var _glass_mat: StandardMaterial3D
var _post_mat: StandardMaterial3D
var play_hud: PlayHud
var menu: GameMenu
var pad_test: PadTest
var pad_win: Window
var pad_home: Node
var camera: Camera3D
var hud: Label
var help: Label
var help_box: CommandSheet
const HELP_HINT := "Start: the menu    ·    ? (or the menu's Help): all the commands"
const HELP_HINT_GAME := "Start: the calls    ·    Back held, Guide or Esc: the menu    ·    ?: all the commands"
const HELP_HINT_KEYS := "Esc: the menu    ·    ?: all the commands"
var card: Label
var log_label: Label
var pad := Gamepad.new()
var pad2 := _second_pad()
var players_arg := 1
var bindings := Bindings.new()
var bindings2 := Bindings.new()
var bind_msg := ""
var bind_slot := 1
var replay := Replay.new()
var _rp_look := Vector3.ZERO
var _rp_hidden: Array = []
var _rp_half := 0.0
var _rp_cam: Array = []
var _rp_wait := false
var trig := [0.0, 0.0]
var sticks_test: Array = []
var sticks2_test: Array = []
var joypads_test: Array = []
var swap_pads := false
var _turn_seen := 0
var kind := "backhand"
var high := false
var wind_arg := ""
var score_arg := ""
var stakes_arg := ""
var light := "day"
var sun: DirectionalLight3D
var sky_mat: ProceduralSkyMaterial
var env_res: Environment
var shot_path := ""
var shot_frames := 240
var frames := 0
var _rl_phase := -1
var _rl_thrower: PlayerState
var _rl_n := 0
var _fk_seen := 0
var _fk_frames := 99
var _fk_n := 0
var hand_cam := false
var _hand_side := 1.0
var cam_focus := Vector3.ZERO
var show_numbers := false
var keyboard_setting := false
var kb_auto_test := false
var key_chart := true
var keyboard: bool:
	get:
		return keyboard_setting or (_pad_device() < 0 and sticks_test.is_empty() and (not _under_test() or kb_auto_test))
	set(v):
		keyboard_setting = v
var pause_throw := false
var keys := KeyThrow.new()
var keys_note_left := 0.0
var net: NetPlay = null
var net_seats := ["pad1", "net1"]
const NET_SOURCES := ["pad1", "pad2", "keys", "net1", "net2", "net3", "none"]
const NET_DEV := 1000
const NET_KEYS := 999
const NET_LOCAL_KEYS := [KEY_ESCAPE, KEY_SLASH, KEY_C, KEY_I, KEY_L, KEY_R, KEY_F1, KEY_F2, KEY_F3, KEY_F4, KEY_F5,
		KEY_F6, KEY_F7, KEY_F8, KEY_F9, KEY_F10, KEY_F11, KEY_F12]
var _net_ctx: Variant = null
var _net_saved: Array = []
var humans: Array = []
var picking := false
var _pick_pending := false
var lobby: LobbyScreen
var _lobby_what := ""
var _lobby_done := false
var callsigns := {}
var callsign_pool: Array = []
var _roster: Array = []
var _lobby_axis := {}
var _signed_in := false
var _lobby_remotes := 0
var _signin_due := false
var signed_srcs: Array = []
var _pick_practice := ""
var _pick_note := ""
var _pick_nodes: Array = []
var _pick_label: RichTextLabel
var _pick_hint: Label
var _pick_huddle := false
var net_address := ""
var net_name := ""
static var _boot := {}
var _net_booted := false
var _join_file_addr := ""
var _join_file_name := ""
var _text_box: LineEdit
var _text_for := ""
var _over_logged := false
var _over_t := -1.0
const SPIRIT_SHOW := 9.0
const SCORE_SHOW := 6.0
var _ease_from := {}
var _ease_to := {}
var _ease_k := 1.0
var _ease_states := 0
var _ctx_h: Variant = null
const PICK_COLS := [Color(1.0, 0.85, 0.2), Color(0.3, 0.85, 1.0), Color(1.0, 0.45, 0.75), Color(0.55, 1.0, 0.4),
		Color(1.0, 0.6, 0.25), Color(0.75, 0.6, 1.0), Color(0.95, 0.95, 0.95), Color(0.4, 1.0, 0.85)]
var _net_ticks := 0
var _net_since := 0.0
var _net_label: Label
var lan_seek := NetPlay.LanSeek.new()
var _net_ready := false
var _net_pickup := false
var _net_cam_t := 0.0
var _net_esc_t := -10.0
var _net_motion: InputEventMouseMotion = null
var _net_join := ""
var _net_name := ""
var _net_host := false
var _net_local_busy := false
var _net_pad_t := 0.0
var _net_pad_last: Array = [[], []]
var _net_pad_idle: Array = [0.0, 0.0]
var _net_log_t := 0.0
var _net_drive := {}
var _net_poll_us := 0.0
var throw_paused := false
var intro: IntroPlay = null
var intro_on := false
var _huddles_wanted := false
var _intro_cam := Vector3.ZERO
var demo: DemoPlay = null
var _demo_cam := Vector3.ZERO
var _card_was := false
var key_mouse := Vector2.ZERO
var tight := false
const TIGHT_R := 12.0
const TIGHT_SPEED := 0.25
var mouse_drift := 0.0
const MOUSE_LET_GO := 40.0
var cam_mode := 0
var cam_pos := Vector3(0, 30, 46)
var casts_drawn := 0
var lines_drawn := [0, 0]
var breath_rumbled := -1
var game_rec := GameRecord.new()
var save_games := true
var save_dir := ""
var save_asked := false
var folder_dialog: FileDialog
var _folder_from := ""
var _game_stats0 := {}
const WATCH_SPEEDS := [0.5, 1.0, 2.0, 4.0]
const WATCH_SKIP := 10.0
var watching := false
var watch := {}
var watch_t := 0.0
var watch_speed := 1.0
var watch_paused := false
var _watch_cast := -1
var _watch_keep := {}
const SETTINGS := "user://settings.cfg"
var cast_rng := RandomNumberGenerator.new()
var socks: Array = []
var stadium_node: Stadium
var park: Node3D
var paint: Array = []
var pickup_drawn := 0
var pitch_drawn := 0
var pitch_nodes: Array = []
var goal_chalk := false
var auto_replays := false
var chalk: Node3D
var small_shown := false
var drawn_key: Array = [[], []]
var light_match := "day"
var ribbon: MeshInstance3D
var ribbon_end: MeshInstance3D
var previews_drawn := -1
var ttb_table: TtbTable
var ttb_mesh: MeshInstance3D
var ttb_drawn := -1
var ttb_verts := 0
var ttb_shown := ["", 0.0]
var ttb_keys_show := ["", 0.0]
var ttb_keys_left := 0.0
const TTB_KEYS_SHOW := 1.5
var _scheme_saved := ""
var two_pads := false
var monitors := 1
var two_view := "each"
var vista := false
const SOCK_OFF := 4.0
const SOCK_POLE := 4.0
const SOCK_LEN := 1.4
const SOCK_FULL := 8.0

const DESIGN := Vector2i(1600, 900)


func _fit_small_screen() -> void:
	if DisplayServer.get_name() == "headless":
		return
	var screen := DisplayServer.screen_get_size()
	var win := DisplayServer.window_get_size()
	var small := OS.has_feature("handheld") or screen.x < DESIGN.x or screen.y < DESIGN.y \
			or win.x < DESIGN.x or win.y < DESIGN.y
	if not small:
		return
	var w := get_tree().root
	w.content_scale_size = DESIGN
	w.content_scale_mode = Window.CONTENT_SCALE_MODE_CANVAS_ITEMS
	w.content_scale_aspect = Window.CONTENT_SCALE_ASPECT_EXPAND


func _ready() -> void:
	if OS.has_feature("handheld"):
		DisplayServer.window_set_mode(DisplayServer.WINDOW_MODE_FULLSCREEN)
	_fit_small_screen()
	var args := OS.get_cmdline_user_args()
	var seed_value := 1
	var autoplay := false
	var practice_arg := ""
	var menu_arg := false
	var level_arg := 1
	var padtest_arg := false
	var huddle_arg := false
	var pickup_arg := false
	for a in args:
		if a == "--autoplay":
			autoplay = true
		elif a.begins_with("--practice="):
			practice_arg = a.get_slice("=", 1)
		elif a == "--menu":
			menu_arg = true
		elif a == "--padtest":
			padtest_arg = true
		elif a == "--huddle":
			huddle_arg = true
		elif a == "--pickup":
			pickup_arg = true
		elif a == "--host":
			_net_host = true
		elif a.begins_with("--join="):
			_net_join = a.get_slice("=", 1)
		elif a.begins_with("--name="):
			_net_name = a.get_slice("=", 1)
		elif a.begins_with("--seats="):
			var ss := a.get_slice("=", 1).split(",")
			for i in mini(2, ss.size()):
				if ss[i] in NET_SOURCES and not (i == 0 and ss[i] == "none"):
					net_seats[i] = ss[i]
		elif a.begins_with("--players="):
			players_arg = clampi(int(a.get_slice("=", 1)), 1, 2)
		elif a.begins_with("--level="):
			level_arg = int(a.get_slice("=", 1))
		elif a.begins_with("--seed="):
			seed_value = int(a.split("=")[1])
		elif a.begins_with("--stakes="):
			stakes_arg = a.get_slice("=", 1)
		elif a.begins_with("--score="):
			score_arg = a.get_slice("=", 1)
		elif a.begins_with("--light="):
			light = a.get_slice("=", 1) if LIGHTS.has(a.get_slice("=", 1)) else "day"
		elif a.begins_with("--wind="):
			wind_arg = a.get_slice("=", 1)
		elif a.begins_with("--screenshot="):
			shot_path = a.split("=")[1]
		elif a.begins_with("--frames="):
			shot_frames = int(a.split("=")[1])
		elif a.begins_with("--cam="):
			var c := a.split("=")[1]
			vista = c == "vista"
			hand_cam = c == "hand"
			cam_mode = CAMERAS.find("behind") if c == "close" else maxi(0, CAMERAS.find(c))
	_net_read_join_file()
	sim = UltimateMatch.new(seed_value, -1 if autoplay else 0)
	sim.async_ai = OS.get_environment("ULT_SYNC_AI") == ""
	_load_settings()
	if net_address == "" and _join_file_addr != "":
		net_address = _join_file_addr
	if net_name == "" and _join_file_name != "":
		net_name = _join_file_name
	_load_scores()
	if not _under_test():
		_track_listen(head_tracker)
	_match_labels()
	Input.joy_connection_changed.connect(func(_d: int, _c: bool) -> void: _match_labels())
	if not _under_test() and not autoplay and shot_path == "" and OS.get_environment("ULT_NO_CALIB") == "" and _net_join == "":
		_calib_start(false)
	if autoplay or shot_path != "":
		sim.game_speed = 1.0
		sim.game_speed_d = 1.0
		sim.realism = 0.0
	else:
		sim.apply_wind_setting()
	sim.huddles = (not autoplay and shot_path == "" and practice_arg == "") or huddle_arg
	sim.huddle_open = sim.huddles and sim.phase == UltimateMatch.Phase.LINE_UP
	if stakes_arg != "":
		sim.stakes = float(stakes_arg)
	if score_arg != "":
		var sp := score_arg.split(",")
		sim.score = [int(sp[0]), int(sp[1]) if sp.size() > 1 else int(sp[0])]
	if wind_arg != "":
		var wp := wind_arg.split(",")
		sim.set_wind(float(wp[0]), float(wp[1]) if wp.size() > 1 else 90.0)
	_build_world()
	_build_field()
	stadium_node = Stadium.new()
	add_child(stadium_node)
	stadium_node.build()
	Park.build_mountains(self)
	park = Park.new()
	park.visible = false
	add_child(park)
	(park as Park).build()
	_build_windsocks()
	_build_players()
	_build_hud()
	_net_start()
	if pickup_arg:
		_start_pickup()
		if score_arg != "":
			var ps := score_arg.split(",")
			sim.score = [int(ps[0]), int(ps[1]) if ps.size() > 1 else int(ps[0])] as Array[int]
	if players_arg == 2 and not autoplay and practice_arg == "":
		_set_players(2)
	if practice_arg in ["offence", "defence", "defence_drill", "mark_drill", "leg_cut", "breakaway"] + UltimateMatch.CUT_DRILLS \
			+ UltimateMatch.SMALL_DRILLS:
		sim.start_practice(practice_arg)
		cam_mode = CAMERAS.find("above")
	elif practice_arg == "throw":
		_start_throw_practice(level_arg)
	elif practice_arg == "ttb":
		_start_ttb()
	elif practice_arg == "game4":
		sim.start_practice("game4")
		small_shown = true
		_set_scene(true)
		cam_mode = _default_cam()
	_huddles_wanted = sim.huddles
	if ((not autoplay and practice_arg == "" and shot_path == "" and not padtest_arg) or menu_arg) and _net_join == "":
		_open_menu()
		if (intro_on or OS.get_environment("ULT_INTRO") != "") and not menu_arg and OS.get_environment("ULT_NO_INTRO") == "" \
				and DisplayServer.get_name() != "headless":
			_start_intro()
		match OS.get_environment("ULT_MENU_PAGE"):
			"settings":
				menu.show_settings()
			"bindings":
				menu.show_bindings()
			"online":
				menu.show_online()
		if not save_asked and not menu_arg:
			menu.show_save_prompt(_short_dir(save_dir))
		elif _join_file_addr != "" and net == null:
			menu.show_online()
		_menu_labels()
		_signin_due = not menu_arg and _net_join == "" and not autoplay
	if padtest_arg:
		_menu_choose("pad_test")
	if OS.get_environment("ULT_MENU_CHOOSE") != "":
		(func() -> void: _menu_choose(OS.get_environment("ULT_MENU_CHOOSE"))).call_deferred()
	for a in OS.get_cmdline_user_args():
		if a == "--keyboard":
			keyboard = true
		if a == "--pause-throw":
			pause_throw = true
		if a.begins_with("--sheet"):
			if a == "--sheet=simple":
				pad.scheme = "simple"
			_show_help.call_deferred(true)


func _physics_process(delta: float) -> void:
	var want_scale := sim.time_scale()
	if intro != null:
		want_scale = 1.0
	if demo != null:
		want_scale = DemoPlay.SLOW
	if tight and not replay.playing and intro == null:
		want_scale = minf(want_scale, TIGHT_SPEED)
	if replay.playing:
		want_scale = replay.speed()
	if not is_equal_approx(Engine.time_scale, want_scale):
		Engine.time_scale = want_scale
	if net != null and net.is_client():
		_steer_markers(delta, net.got_state)
		return
	if picking:
		_pick_sticks()
		return
	if intro != null:
		_intro_step(delta)
		return
	if demo != null:
		_demo_step(delta)
		return
	if pad.paused or replay.playing or watching:
		return
	if net != null and net.is_host() and sim.multi():
		_steer_seats(delta / maxf(Engine.time_scale, 0.05))
	elif net != null and net.is_host():
		_steer_net(delta / maxf(Engine.time_scale, 0.05))
	else:
		_steer_human(delta / maxf(Engine.time_scale, 0.05))
	throw_paused = pause_throw and sim.offence == pad.team_of(sim) and _throw_hold()
	if throw_paused:
		_sim_acc = 0.0
		return
	_sim_acc += delta
	var n := 0
	while _sim_acc >= UltimateMatch.DT * 0.999 and n < 8:
		if n == 0:
			_disc_tick_from = sim.disc.pos
			_disc_tick_t = 0.0
			_disc_tick_flying = sim.phase in [UltimateMatch.Phase.FLIGHT, UltimateMatch.Phase.PULL]
		sim.step(UltimateMatch.DT)
		replay.record(sim)
		game_rec.tick(sim)
		_sim_acc -= UltimateMatch.DT
		n += 1
	_sim_acc = minf(_sim_acc, UltimateMatch.DT)
	_net_ticks += n

func _update_chalk() -> void:
	var show := goal_chalk and sim.pickup and sim.practice == "" and sim.is_human(1 - sim.offence) \
			and not sim.is_human(sim.offence) and intro == null
	if not show:
		if chalk != null:
			chalk.visible = false
		return
	if chalk == null:
		chalk = Node3D.new()
		add_child(chalk)
		var w := 0.12
		var ez := Field.HALF_L - Field.GOAL_LINE
		var chalk_c := Color(0.86, 0.86, 0.82)
		for z in [-Field.HALF_W, Field.HALF_W]:
			var b := _box(Vector3(ez + w, 0.012, w), Vector3(0, 0.008, z), chalk_c, false)
			b.reparent(chalk)
		for x in [-ez * 0.5, ez * 0.5]:
			var b2 := _box(Vector3(w, 0.012, Field.WIDTH + w), Vector3(x, 0.008, 0), chalk_c, false)
			b2.reparent(chalk)
	chalk.visible = true
	var d: int = sim.dir[sim.offence]
	chalk.position = Vector3(d * (Field.GOAL_LINE + Field.HALF_L) * 0.5, 0, 0)

const THROW_LOG := "user://throw_log.txt"
var _hlog_written := 0


func _write_throw_log() -> void:
	if sim.hlog_n < _hlog_written:
		_hlog_written = 0
	if sim.hlog_n == _hlog_written:
		return
	var fresh := mini(sim.hlog_n - _hlog_written, sim.human_log.size())
	_hlog_written = sim.hlog_n
	if _under_test():
		return
	var f := FileAccess.open(THROW_LOG, FileAccess.READ_WRITE if FileAccess.file_exists(THROW_LOG) else FileAccess.WRITE)
	if f == null:
		return
	f.seek_end()
	for i in range(sim.human_log.size() - fresh, sim.human_log.size()):
		f.store_line(Time.get_datetime_string_from_system() + "  " + UltimateMatch.hlog_line(sim.human_log[i]))
	f.close()

func _binds(dev: int) -> Bindings:
	var d2 := _pad2_device()
	return bindings2 if dev >= 0 and d2 >= 0 and dev == d2 and dev != _pad_device() else bindings


func _process(delta: float) -> void:
	if OS.get_environment("ULT_SHOT_AT") != "" and Time.get_ticks_msec() / 1000.0 > float(OS.get_environment("ULT_SHOT_AT").get_slice(",", 0)):
		get_viewport().get_texture().get_image().save_png(OS.get_environment("ULT_SHOT_AT").get_slice(",", 1))
		_quit()
		return
	_net_frame(delta)
	_lan_page()
	var over := (lobby != null and lobby.visible) or (last_game_screen != null and last_game_screen.visible)
	play_hud.visible = not over
	_signin_tick()
	_pick_watch()
	_net_over(delta)
	_fit_labels()
	if analysis != null and analysis.visible and not pad.paused:
		_hint_refresh -= delta / maxf(Engine.time_scale, 0.05)
		if _hint_refresh <= 0.0:
			_hint_refresh = 0.2
			analysis.refresh(sim)
	_calib_tick(delta / maxf(Engine.time_scale, 0.05))
	_track_read()
	_drill_view()
	var want_cap := head_mode() and keyboard and not menu.visible and not tracking() \
			and (sim.offence != pad.team_of(sim) or head_stick or _head_player(maxi(pad.team_of(sim), 0)) != sim.holder) \
			and not _under_test()
	var cap_mode := Input.MOUSE_MODE_CAPTURED if want_cap else Input.MOUSE_MODE_VISIBLE
	if Input.mouse_mode != cap_mode and (want_cap or Input.mouse_mode == Input.MOUSE_MODE_CAPTURED):
		Input.mouse_mode = cap_mode
	sim.note_help({"freeze": pause_throw, "path": pad.show_path, "simple": pad.scheme == "simple", "tight": tight,
			"fixed_cam": CAMERAS[cam_mode] == "upfield" and (sim.practice == "" or sim.pickup)})
	_update_chalk()
	_write_throw_log()
	_disc_tick_t += delta
	sim.pr_hold = sim.human_team >= 0 and shot_path == ""
	if sim.casts != casts_drawn:
		_recast()
	if sim.pickup_changes != pickup_drawn:
		_redraw_players()
	if Field.pitch_n != pitch_drawn:
		_draw_pitch()
	help.text = "Esc twice: leave    ·    ?: all the commands" if net != null and net.is_client() else HELP_HINT_KEYS if keyboard else (HELP_HINT if sim.practice != "" or sim.human_team < 0 else HELP_HINT_GAME)
	pad.release_throws = pause_throw and not keyboard
	pad2.release_throws = pause_throw
	for g: Gamepad in [pad, pad2]:
		if g.main_menu_req:
			g.main_menu_req = false
			_open_menu()
	if sim.pr_wait_start and not sim.ttb and _under_test() and OS.get_environment("ULT_DIALOG") == "":
		sim.pr_next()
	var dlg_up := sim.pr_dialog_on() and not pad.paused and not menu.visible and not replay.playing and not watching
	if dlg_up and not _dlg_was:
		dlg_sel = 1
	_dlg_was = dlg_up
	play_hud.dlg_rows = dialog_rows() if dlg_up else []
	play_hud.dlg_sel = dlg_sel
	if pad_win != null:
		_pad_test_tick()
	if sim.small_game != small_shown and not watching:
		small_shown = sim.small_game
		_set_scene(sim.pickup)
	if sim.previews != previews_drawn:
		_draw_ribbon()
	_ttb_view(delta / maxf(Engine.time_scale, 0.05))
	if sim.line_on != lines_drawn and not sim.pickup:
		_relines()
	_breath_rumble()
	if bindings.capturing != "":
		_bind_left -= delta / maxf(Engine.time_scale, 0.05)
		if _bind_left <= 0.0:
			bindings.cancel_capture()
			_menu_labels()
	if _rp_wait:
		if not replay.can_start(sim):
			_rp_wait = false
		elif replay.after_kept() >= Replay.AFTER or sim.phase_time > _pause_left_at():
			_rp_wait = false
			if replay.start(sim):
				_rp_cam = [cam_pos, cam_focus, camera.fov, camera.transform]
	if sim.phase != UltimateMatch.Phase.OVER:
		_over_logged = false
	if sim.practice == "" and not watching:
		var tot: int = sim.score[0] + sim.score[1]
		var had := int(_timeline[-1][1]) + int(_timeline[-1][2]) if not _timeline.is_empty() else 0
		if tot < had:
			_timeline = []
			had = 0
		if tot > had:
			_timeline.append([sim.clock, sim.score[0], sim.score[1]])
	if sim.phase == UltimateMatch.Phase.OVER and play_hud.end_lines.is_empty() and not watching and sim.practice == "" \
			and not _over_logged and not (net != null and net.is_client()):
		_over_logged = net != null
		play_hud.end_lines = GameRecord.screen_lines(sim, _game_stats0)
		for t in 2:
			if sim.is_human(t):
				var rp: Array = sim.game_report(t)
				play_hud.end_lines.append_array(rp)
				var ge := {"mode": "pickup" if sim.pickup else "match", "team": sim.names[t], "score": sim.game_score(t),
						"result": "%d-%d" % [sim.score[t], sim.score[1 - t]], "work_on": rp.slice(1),
						"when": Time.get_datetime_string_from_system(false, true)}
				game_log.append(ge)
				session_games.append(ge)
		_save_scores()
		_save_last_game()
	elif sim.phase != UltimateMatch.Phase.OVER and not play_hud.end_lines.is_empty():
		play_hud.end_lines = []
	if game_rec.on and sim.phase == UltimateMatch.Phase.OVER:
		_rec_end(true)
	if watching:
		_watch_step(delta / maxf(Engine.time_scale, 0.05))
	if intro == null and auto_replays and replay.can_start_goal(sim) and sim.phase_time >= Replay.GOAL_AT and not pad.paused \
			and shot_path == "" and not watching:
		if replay.start_goal(sim, 1 if sim.pickup else Replay.ANGLES.size()):
			_rp_cam = [cam_pos, cam_focus, camera.fov, camera.transform]
	if replay.need_grab:
		play_hud.fade = ImageTexture.create_from_image(get_viewport().get_texture().get_image())
		replay.after_grab()
	if replay.playing or replay.trans != "":
		replay.update(delta, delta / maxf(Engine.time_scale, 0.05))
	if replay.playing:
		if _rp_hidden.is_empty():
			for c: Control in [hud, help, card, log_label]:
				_rp_hidden.append([c, c.visible])
				c.visible = false
		if replay.rewound:
			replay.rewound = false
			_sync_drawn(false)
			_rp_look = _replay_target()
			_rp_half = 0.0
		target_marker.visible = false
		recv_marker.visible = false
	if replay.finished:
		replay.finished = false
		_sync_drawn(true)
		if not _rp_cam.is_empty():
			cam_pos = _rp_cam[0]
			cam_focus = _rp_cam[1]
			camera.fov = _rp_cam[2]
			camera.transform = _rp_cam[3]
			_rp_cam = []
		sim.phase_time = minf(sim.phase_time, _pause_total() - 1.0)
	if not replay.playing and not _rp_hidden.is_empty():
		for e: Array in _rp_hidden:
			(e[0] as Control).visible = e[1]
		_rp_hidden.clear()
	_update_players(delta)
	_update_count_ring()
	_update_socks(delta)
	_update_disc()
	_release_log()
	_throw_shots()
	_update_drill()
	_update_camera(delta / maxf(Engine.time_scale, 0.05))
	_set_gaze()
	_update_second_view(delta / maxf(Engine.time_scale, 0.05))
	_update_names()
	_update_hud()
	frames += 1
	if shot_path != "" and frames == shot_frames:
		var img := get_viewport().get_texture().get_image()
		img.save_png(shot_path)
		print("screenshot ", shot_path)
		if view2 != null:
			view2.get_texture().get_image().save_png(shot_path.get_basename() + "_2.png")
		_quit()

func _quit() -> void:
	if net != null:
		net.stop()
	_rec_end(false)
	sim.finish_tasks()
	get_tree().quit()


func _notification(what: int) -> void:
	if what == NOTIFICATION_WM_CLOSE_REQUEST and sim != null:
		_rec_end(false)
		sim.finish_tasks()

func _screen_axes() -> void:
	var b := camera.global_transform.basis
	var cr := Vector3(b.x.x, 0, b.x.z)
	var cu := Vector3(-b.z.x, 0, -b.z.z)
	if cr.length() > 0.01 and cu.length() > 0.01:
		pad.screen_right = cr.normalized()
		pad.screen_up = cu.normalized()

func _pad_device() -> int:
	return Gamepad.pick(_joypads(), func(d: int) -> String: return Input.get_joy_name(d),
			func(d: int) -> bool: return Input.is_joy_known(d))

func _pad2_device() -> int:
	if net != null and net.is_host():
		return _seat_device(1)
	return _pad2_real()


func _pad2_real() -> int:
	var first := _pad_device()
	var rest: Array = _joypads().filter(func(d: int) -> bool: return d != first)
	return Gamepad.pick(rest, func(d: int) -> String: return Input.get_joy_name(d),
			func(d: int) -> bool: return Input.is_joy_known(d))

func _joypads() -> Array:
	return joypads_test if not joypads_test.is_empty() else Array(Input.get_connected_joypads())


static func _second_pad() -> Gamepad:
	var g := Gamepad.new()
	g.seat = 1
	return g

func _set_players(n: int) -> bool:
	if n == 2 and _pad2_device() < 0 and sticks2_test.is_empty():
		return false
	sim.human_team2 = (1 - maxi(sim.human_team, 0)) if n == 2 else -1
	if n == 2 and sim.human_team < 0:
		sim.human_team = 0
	sim.switch_human()
	pad2.scheme = pad.scheme
	pad2.show_path = pad.show_path
	return true

func _seat_device(seat: int) -> int:
	if net != null and net.is_host():
		return _net_dev(net_seats[seat]) if seat < net_seats.size() else -1
	if not (sim.two_players() or sim.tp_turns()):
		return _pad_device() if seat == 0 else -1
	return _pad_device() if (seat == 0) != swap_pads else _pad2_device()

func _turn_label(seat: int) -> String:
	return "PAD %d" % ((seat + 1) if not swap_pads else (2 - seat))

func _pad_for(t: int) -> Gamepad:
	if sim.multi():
		var hp := _hold_pad()
		return hp if hp != null and t == sim.offence else pad
	if sim.two_players():
		return pad if pad.team_of(sim) == t else pad2
	return pad

func _throw_text() -> String:
	var tp := _pad_for(sim.offence)
	if tp.aiming and not tp.aim_set:
		return "NO TARGET (that cut is over): " + ("the mouse, or Enter for the next cut" if keyboard and tp == pad
				else "the left or right stick")
	if _pad_device() < 0 and not keyboard:
		return ("HIGH " if high and kind in ["backhand", "forehand"] else "") + kind.replace("_", " ").to_upper()
	var o := _pad_for(sim.offence).throw_opts()
	var parts: Array = []
	if o.get("oi", false):
		parts.append("INSIDE-OUT")
	elif o.get("io", false):
		parts.append("OUTSIDE-IN")
	if o.get("touch", false):
		parts.append("TOUCH")
	if o.has("bounce"):
		parts.append("AIR BOUNCE %d%%" % int(o.bounce * 100.0))
	if o.has("hook"):
		parts.append("HOOKED HIGH %d%%" % int(o.hook * 100.0))
	if o.has("more"):
		parts.append("MORE %d%%" % int(o.more * 100.0))
	if o.has("high"):
		parts.append("HIGH RELEASE")
	if o.get("fake_first", false):
		parts.append("FAKE FIRST")
	return ", ".join(parts) if parts.size() > 0 else "FLAT"

func _load_settings() -> void:
	var cf := ConfigFile.new()
	var ok := cf.load(SETTINGS) == OK
	var sc: String = cf.get_value("controls", "scheme", "simple") if ok else "simple"
	pad.scheme = sc if sc in ["simple", "full"] else "simple"
	pad.show_path = bool(cf.get_value("play", "show_path", true)) if ok else true
	pad2.scheme = pad.scheme
	pad2.show_path = pad.show_path
	show_numbers = bool(cf.get_value("play", "numbers", false)) if ok else false
	var sp := float(cf.get_value("play", "speed", 1.0)) if ok else 1.0
	sim.game_speed = sp if sp in UltimateMatch.SPEEDS else 1.0
	var sd := float(cf.get_value("play", "speed_d", 1.0)) if ok else 1.0
	sim.game_speed_d = sd if sd in UltimateMatch.SPEEDS else 1.0
	var wm: String = cf.get_value("play", "wind", "none") if ok else "none"
	sim.wind_mode = wm if wm in UltimateMatch.WIND_MODES else "none"
	var wx := float(cf.get_value("play", "wind_max", 6.0)) if ok else 6.0
	sim.wind_max = wx if wx in UltimateMatch.WIND_MAXES else 6.0
	two_pads = bool(cf.get_value("play", "two_pads", false)) if ok else false
	var pw: String = cf.get_value("play", "pr_wind", "none") if ok else "none"
	sim.pr_wind_kind = pw if pw in UltimateMatch.PR_WINDS else "none"
	var mn := int(cf.get_value("play", "monitors", 1)) if ok else 1
	monitors = 2 if mn == 2 else 1
	var tv: String = cf.get_value("play", "two_view", "each") if ok else "each"
	two_view = tv if tv in ["shared", "each"] else "each"
	var rl := float(cf.get_value("play", "realism", 0.0)) if ok else 0.0
	sim.realism = rl if rl in UltimateMatch.REALISMS else 0.0
	var own := ok and DisplayServer.get_name() != "headless"
	keyboard_setting = bool(cf.get_value("controls", "keyboard", false)) if own else false
	pause_throw = bool(cf.get_value("play", "pause_throw", false)) if own else false
	intro_on = bool(cf.get_value("play", "intro_at_start", false)) if ok else false
	sim.own_slot = 3 if int(cf.get_value("play", "own_slot", 0)) == 3 else 0
	goal_chalk = bool(cf.get_value("play", "goal_chalk", false)) if ok else false
	auto_replays = bool(cf.get_value("play", "auto_replays", false)) if ok else false
	sim.thrower_ctrl = bool(cf.get_value("play", "thrower_ctrl", false)) if ok else false
	sim.pull_self = bool(cf.get_value("play", "pull_self", false)) if ok else false
	ThrowBundle.udbh_on = bool(cf.get_value("play", "udbh", false)) if ok else false
	key_chart = bool(cf.get_value("controls", "key_chart", true)) if ok else true
	cam_fixed = bool(cf.get_value("play", "cam_fixed", true)) if ok else true
	head_tracker = bool(cf.get_value("play", "head_tracker", false)) if ok else false
	fkeys = bool(cf.get_value("controls", "fkeys", false)) if ok else false
	local_groups = clampi(int(cf.get_value("controls", "local_groups", 0)) if ok else 0, 0, LOCAL_GROUPS.size() - 1)
	net_address = str(cf.get_value("net", "address", "")) if ok else ""
	net_name = str(cf.get_value("net", "name", "")) if ok else ""
	callsigns = cf.get_value("net", "callsigns", {}) if ok else {}
	callsign_pool = cf.get_value("net", "callsign_pool", []) if ok else []
	signed_srcs = cf.get_value("net", "signed_in", []) if ok else []
	keys_advanced = bool(cf.get_value("controls", "keys_advanced", false)) if ok else false
	var ol: String = cf.get_value("play", "own_line", "both") if ok else "both"
	sim.own_line = ol if ol in ["both", "o", "d"] else "both"
	var ct: float = float(cf.get_value("play", "cs_time", 10.0)) if ok else 10.0
	sim.cs_time = ct if ct in UltimateMatch.CS_TIMES else 10.0
	sim.own_want = true
	sim.pr_wind = true
	labels_done = str(cf.get_value("controls", "labels_done", "")) if ok else ""
	if ok and cf.has_section_key("controls", "bindings") and DisplayServer.get_name() != "headless":
		bindings.from_json(str(cf.get_value("controls", "bindings")))
		if cf.has_section_key("controls", "bindings2"):
			bindings2.from_json(str(cf.get_value("controls", "bindings2")))
	calibrated = str(cf.get_value("controls", "calibrated", "")) if ok else ""
	save_games = bool(cf.get_value("games", "save", true)) if ok else true
	save_dir = str(cf.get_value("games", "dir", "")) if ok else ""
	if save_dir == "":
		save_dir = _default_save_dir()
	save_asked = bool(cf.get_value("games", "asked", false)) if ok else false

func _under_test() -> bool:
	return DisplayServer.get_name() == "headless" or Engine.get_main_loop().get_script() != null


func _save_settings() -> void:
	if _under_test() or (net != null and net.is_client()):
		return
	var cf := ConfigFile.new()
	cf.load(SETTINGS)
	cf.set_value("controls", "scheme", pad.scheme)
	cf.set_value("controls", "bindings", bindings.to_json())
	cf.set_value("controls", "labels_done", labels_done)
	cf.set_value("controls", "bindings2", bindings2.to_json())
	cf.set_value("controls", "calibrated", calibrated)
	cf.set_value("play", "show_path", pad.show_path)
	cf.set_value("play", "numbers", show_numbers)
	cf.set_value("play", "speed", sim.game_speed)
	cf.set_value("play", "speed_d", sim.game_speed_d)
	cf.set_value("play", "wind", sim.wind_mode)
	cf.set_value("play", "wind_max", sim.wind_max)
	cf.set_value("play", "realism", sim.realism)
	cf.set_value("play", "two_pads", two_pads)
	cf.set_value("play", "pr_wind", sim.pr_wind_kind)
	cf.set_value("play", "two_view", two_view)
	cf.set_value("play", "monitors", monitors)
	cf.set_value("controls", "keyboard", keyboard_setting)
	cf.set_value("play", "pause_throw", pause_throw)
	cf.set_value("play", "intro_at_start", intro_on)
	cf.set_value("play", "own_slot", sim.own_slot)
	cf.set_value("play", "own_line", sim.own_line)
	cf.set_value("play", "cs_time", sim.cs_time)
	cf.set_value("play", "goal_chalk", goal_chalk)
	cf.set_value("play", "auto_replays", auto_replays)
	cf.set_value("play", "thrower_ctrl", sim.thrower_ctrl)
	cf.set_value("play", "pull_self", sim.pull_self)
	cf.set_value("play", "udbh", ThrowBundle.udbh_on)
	cf.set_value("controls", "key_chart", key_chart)
	cf.set_value("play", "cam_fixed", cam_fixed)
	cf.set_value("play", "head_tracker", head_tracker)
	cf.set_value("controls", "fkeys", fkeys)
	cf.set_value("controls", "local_groups", local_groups)
	cf.set_value("net", "address", net_address)
	cf.set_value("net", "name", net_name)
	cf.set_value("net", "callsigns", callsigns)
	cf.set_value("net", "callsign_pool", callsign_pool)
	cf.set_value("net", "signed_in", signed_srcs)
	cf.set_value("controls", "keys_advanced", keys_advanced)
	cf.set_value("games", "save", save_games)
	cf.set_value("games", "dir", save_dir)
	cf.set_value("games", "asked", save_asked)
	cf.save(SETTINGS)

func _default_save_dir() -> String:
	return OS.get_system_dir(OS.SYSTEM_DIR_DOCUMENTS).path_join("Vancouver Ultimate games")

func _short_dir(d: String) -> String:
	var home := OS.get_environment("HOME")
	return ("~" + d.substr(home.length())) if home != "" and d.begins_with(home) else d

func _choose_folder() -> void:
	if folder_dialog == null:
		folder_dialog = FileDialog.new()
		folder_dialog.file_mode = FileDialog.FILE_MODE_OPEN_DIR
		folder_dialog.access = FileDialog.ACCESS_FILESYSTEM
		folder_dialog.title = "Where to save your games"
		folder_dialog.dir_selected.connect(_on_folder)
		add_child(folder_dialog)
	_folder_from = menu.page
	DirAccess.make_dir_recursive_absolute(save_dir)
	folder_dialog.current_dir = save_dir
	folder_dialog.popup_centered_ratio(0.6)


func _on_folder(d: String) -> void:
	save_dir = d
	save_games = true
	save_asked = true
	_save_settings()
	if _folder_from == "save_prompt":
		menu.show_main()
	_menu_labels()

func _rec_begin(mode: String) -> void:
	_game_stats0 = sim.stats.duplicate(true)
	sim.pstats = {}
	sim.point_log = []
	play_hud.end_lines = []
	if save_games and sim.human_team >= 0 and shot_path == "" and not watching and not _under_test():
		game_rec.begin(sim, mode, _who_line())


func _who_line() -> String:
	if sim.two_players():
		return "two players: %s and %s" % [sim.names[sim.human_team], sim.names[sim.human_team2]]
	return "you played %s" % sim.names[sim.human_team] if sim.human_team >= 0 else "the computer on both sides"

func _start_watch(path: String) -> void:
	var g := GameRecord.load_file(path)
	if g.is_empty():
		menu.note = "Could not read " + path.get_file()
		return
	sim.finish_tasks()
	_watch_keep = {"human_team": sim.human_team, "human_team2": sim.human_team2, "cast": GameRecord.cast(sim, 0),
			"names": sim.names.duplicate(), "cam": cam_mode}
	watch = g
	watching = true
	watch_t = 0.0
	watch_speed = 1.0
	watch_paused = false
	_watch_cast = -1
	sim.human_team = -1
	sim.human_team2 = -1
	sim.huddle_open = false
	sim.pull_aiming = false
	sim.names = (g.header.names as Array).duplicate()
	_set_scene(String(g.header.mode) == "pickup")
	cam_mode = CAMERAS.find("above")
	menu.show_main()
	_close_menu()
	_watch_step(0.0)

func _stop_watch() -> void:
	if not watching:
		return
	watching = false
	play_hud.watch_note = ""
	GameRecord.apply_cast(sim, _watch_keep.cast)
	sim.names = _watch_keep.names
	sim.human_team = _watch_keep.human_team
	sim.human_team2 = _watch_keep.human_team2
	sim.pickup = false
	_set_scene(false)
	sim.start_practice("")
	sim.score = [0, 0]
	sim.start_point(1)
	cam_mode = int(_watch_keep.cam)


func _watch_step(real_dt: float) -> void:
	if pad.paused:
		return
	var fr: Array = watch.frames
	var end := (fr.size() - 1) / GameRecord.RATE
	if not watch_paused:
		watch_t += real_dt * watch_speed
	if watch_t >= end:
		watch_t = end
		watch_paused = true
	watch_t = maxf(watch_t, 0.0)
	var x := minf(watch_t * GameRecord.RATE, fr.size() - 1.001)
	var i := int(x)
	var ci := -1
	for k in (watch.casts as Array).size():
		if int(watch.casts[k].at) <= i:
			ci = k
	if ci != _watch_cast and ci >= 0:
		_watch_cast = ci
		GameRecord.apply_cast(sim, watch.casts[ci])
	GameRecord.apply(sim, fr[i], fr[i + 1], x - i)
	var t := int(watch_t)
	var e := int(end)
	play_hud.watch_note = "WATCHING  %s   %d:%02d / %d:%02d   x%s%s      A pause  ·  ◀ ▶ 10 s  ·  ▲ ▼ speed  ·  B back" % [
			String(watch.header.date).substr(0, 16), t / 60, t % 60, e / 60, e % 60, str(watch_speed),
			"   PAUSED" if watch_paused else ""]

func _watch_input(event: InputEvent) -> bool:
	var b := -1
	var k := -1
	if event is InputEventJoypadButton and event.pressed:
		b = event.button_index
	elif event is InputEventKey and event.pressed and not event.echo:
		k = event.physical_keycode
	else:
		return false
	if b == JOY_BUTTON_A or k == KEY_SPACE:
		watch_paused = not watch_paused
		if not watch_paused and watch_t >= ((watch.frames as Array).size() - 1) / GameRecord.RATE:
			watch_t = 0.0
	elif b == JOY_BUTTON_DPAD_LEFT or k == KEY_LEFT:
		watch_t -= WATCH_SKIP
	elif b == JOY_BUTTON_DPAD_RIGHT or k == KEY_RIGHT:
		watch_t += WATCH_SKIP
	elif b == JOY_BUTTON_DPAD_UP or k == KEY_UP:
		watch_speed = WATCH_SPEEDS[mini(WATCH_SPEEDS.find(watch_speed) + 1, WATCH_SPEEDS.size() - 1)]
	elif b == JOY_BUTTON_DPAD_DOWN or k == KEY_DOWN:
		watch_speed = WATCH_SPEEDS[maxi(WATCH_SPEEDS.find(watch_speed) - 1, 0)]
	elif b == JOY_BUTTON_B or k == KEY_BACKSPACE:
		_stop_watch()
		_open_menu()
	elif b == JOY_BUTTON_START or k == KEY_ESCAPE:
		_open_menu()
	elif b == JOY_BUTTON_BACK or k == KEY_C:
		cam_mode = (cam_mode + 1) % CAMERAS.size()
		_drill_view()
	else:
		return false
	return true

func _rec_end(finished: bool) -> void:
	if not game_rec.on:
		return
	game_rec.header["who"] = _who_line()
	var path := game_rec.save(sim, save_dir, finished)
	if path != "":
		play_hud.toast = "Game saved: " + _short_dir(path.get_basename()) + " (.%s, .txt)" % GameRecord.EXT
		play_hud.toast_left = 4.0

func _menu_labels() -> void:
	var l := {"path": "ON  (press a throw twice)" if pad.show_path else "OFF",
			"numbers": "ON" if show_numbers else "OFF",
			"speed": "%d%%" % int(round(sim.game_speed * 100.0)),
			"speed_d": "%d%%" % int(round(sim.game_speed_d * 100.0)),
			"wind": {"none": "none", "steady": "steady", "gusting": "gusting"}[sim.wind_mode],
			"wind_max": "%d m/s (%d km/h)" % [int(sim.wind_max), int(round(sim.wind_max * 3.6))],
			"realism": _realism_label(),
			"two_pads": "ON: a match, pickup and practice for two pads" if two_pads else "OFF",
			"two_view": "one monitor each (its own player)" if two_view == "each" else "shared, zoomed out to the play",
			"monitors": _monitors_label(),
			"save_games": "ON" if save_games else "OFF",
			"save_dir": _short_dir(save_dir),
			"face_xy": "traded" if bindings.swapped("x", "y") else ("as the pad sends them"
					if bindings.standard("x", "y") else "bound by hand"),
			"face_ab": "traded" if bindings.swapped("a", "b") else ("as the pad sends them"
					if bindings.standard("a", "b") else "bound by hand"),
			"controls": "SIMPLE" if pad.scheme == "simple" else "FULL",
			"keyboard": "ON  (in place of pad 1)" if keyboard_setting else ("ON  (no gamepad plugged in)" if keyboard else "OFF"),
			"pause_throw": ("ON  (" + ("an arrow held" if keyboard else "a throw's button held") + ")") if pause_throw else "OFF",
			"intro_start": "ON" if intro_on else "OFF",
			"own_slot": "a cutter, the team's puller" if sim.own_slot == 3 else "a handler",
			"own_line": {"both": "both (every point)", "o": "O line (the points you receive)", "d": "D line (the points you pull)"}[sim.own_line],
			"cs_time": "%.0f s with no throw: a miss" % sim.cs_time,
			"goal_chalk": "ON (pickup: while you defend)" if goal_chalk else "OFF",
			"auto_replays": "ON" if auto_replays else "OFF  (R or R3 for one when you want it)",
			"thrower_ctrl": ("unavailable: another human on your team" if _mates_human() else
					("ON: you play whoever has your team's disc" if sim.thrower_ctrl else "OFF: you play your own player")),
			"pull_self": "ON: aim it, left stick (the power grip's pull)" if sim.pull_self else "OFF: distance or rolling, aimed for you",
			"udbh": "ON: Y + D-pad up, key 9" if ThrowBundle.udbh_on else "OFF (a freestyle curiosity)",
			"key_chart": "ON (in keyboard mode)" if key_chart else "OFF",
			"local_groups": str(LOCAL_GROUPS[local_groups].label),
			"fkeys": "FUNCTION KEYS (F1-F9 = 1-9, F10 = 0, F11 = point, F12 = Enter, Shift+F1-F4 = / * - +)" if fkeys else "NUMBER PAD",
			"cam_fixed": "ON (easier)" if cam_fixed else ("OFF: your head (a tracker in use)" if tracking() else "OFF: your head (left stick or mouse)"),
			"head_tracker": ("ON, but port %d is in use by another program" % TRACK_PORT if _track_busy else \
					"ON: opentrack's UDP to 127.0.0.1 port %d" % TRACK_PORT) if head_tracker else "OFF (no network port opened)",
			"swap_pads": "pad 2 plays White" if swap_pads else "pad 1 plays White",
			"slot": "%d of %d%s" % [bind_slot, Bindings.SLOTS, "" if FileAccess.file_exists(Bindings.slot_path(bind_slot)) else "  (empty)"]}
	for c: Array in Bindings.CONTROLS:
		l["bind_" + c[0]] = "press..." if bindings.capturing == c[0] else bindings.describe(c[0])
	l["net_join"] = net_address if net_address != "" else "(set the address below first)"
	l["net_addr"] = (net_address if net_address != "" else "none") + "   (A / Enter: type it)"
	l["net_name"] = (net_name if net_name != "" else _default_name()) + "   (A / Enter: type it)"
	l["net_host"] = ("hosting now" if _net_real() and net.is_host() else "")
	l["net_off"] = "" if not _net_real() else ("now: hosting" if net.is_host() else "now: joined")
	menu.labels = l
	if menu.page == "bindings":
		menu.prompt = bindings.capture_note if bindings.capturing != "" else \
				(bind_msg if bind_msg != "" else "A on a control, then press its new button (Esc or wait: cancel)")
		menu.note = "profile file: " + ProjectSettings.globalize_path(Bindings.slot_path(bind_slot))
	else:
		menu.note = _pads_note()

func _relines() -> void:
	for t in 2:
		if sim.line_on[t] == lines_drawn[t]:
			continue
		lines_drawn[t] = sim.line_on[t]
		var n: int = Athlete.ROSTERS[t].size()
		var bench := sim.bench_numbers(t)
		var on_k: int = sim.line_on[t]
		for i in UltimateMatch.PLAYERS:
			var p: PlayerState = sim.teams[t][i]
			var old: Athlete = bodies[t][i]
			var b := Athlete.new()
			add_child(b)
			b.setup(Athlete.ROSTERS[t][(i + 3 * on_k) % n], KITS[t], p.number)
			b.set_body(p.height, p.lefty)
			b.position = old.position
			b.rotation = old.rotation
			bodies[t][i] = b
			old.queue_free()
			tags[t][i].text = str(p.number)
			var k := t * UltimateMatch.PLAYERS + i
			if k < subs.size():
				var so: Athlete = subs[k]
				var sb := Athlete.new()
				add_child(sb)
				sb.setup(Athlete.ROSTERS[t][(i + 3 * (1 - on_k)) % n], KITS[t], int(bench[i]))
				sb.set_body(UltimateMatch.MATCH_HEIGHTS[1 - t][i], false)
				sb.position = so.position
				sb.rotation = so.rotation
				subs[k] = sb
				so.queue_free()

func _breath_rumble() -> void:
	var dev := _pad_device()
	var dev2 := _pad2_device() if sim.two_players() else -1
	var held := (pad.x_down and dev >= 0) or (pad2.x_down and dev2 >= 0)
	if not sim.huddle_open or not held:
		breath_rumbled = -1
		return
	var k := int(sim.breath_time / UltimateMatch.BREATH)
	if k != breath_rumbled and k < UltimateMatch.BREATHS:
		breath_rumbled = k
		for pr: Array in [[pad, dev], [pad2, dev2]]:
			if pr[0].x_down and pr[1] >= 0:
				Input.start_joy_vibration(pr[1], 0.25, 0.0, UltimateMatch.BREATH_IN)

const DLG := ["replay", "next", "advance", "speed", "wind", "side"]
var dlg_sel := 1
var _dlg_was := false
var ttb_dev := -1


func dialog_rows() -> Array:
	var can_replay := not sim.pr_wait_start and replay.can_start(sim)
	var pair := sim.pr_pair()
	var nxt := ""
	var i := sim.session_index()
	if i >= 0 and i < UltimateMatch.SESSIONS.size() - 1:
		var was: Array = UltimateMatch.SESSIONS[i + 1]
		nxt = sim._session_title(("throw %d" % was[1]) if was[0] == "throw" else String(was[0]))
	elif sim.ttb:
		nxt = sim._session_title("throw 1")
	return [["Instant replay", "" if can_replay else "(after a play)", can_replay],
			["Next play", "", true],
			["Next practice", nxt + ("  (earned)" if sim.level_next else "  (%d of 3 wins)" % mini(int(sim.pr_score.hits), UltimateMatch.LEVEL_UP)),
					nxt != ""],
			["Speed (" + sim.speed_side() + ")", "%d%%" % int(round(sim.speed_now() * 100.0)), true],
			["Wind", sim.pr_wind_kind, true],
			["Offence / defence", sim.pr_side().to_upper() + ("" if pair != "" else "  (this drill has one side)"), pair != ""]]


func _dialog_input(event: InputEvent) -> bool:
	var b := -1
	var k := -1
	if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT:
		var row := play_hud.dlg_row_at(event.position)
		if row >= 0:
			dlg_sel = row
			return _dialog_input(_fake_key(KEY_ENTER))
		return true
	if event is InputEventMouseButton:
		return true
	if event is InputEventJoypadButton and event.pressed:
		b = event.button_index
	elif event is InputEventKey and event.pressed and not event.echo:
		k = event.physical_keycode
	else:
		return false
	var rows := dialog_rows()
	if b == JOY_BUTTON_DPAD_UP or k == KEY_UP or b == JOY_BUTTON_DPAD_DOWN or k == KEY_DOWN:
		var step := -1 if (b == JOY_BUTTON_DPAD_UP or k == KEY_UP) else 1
		for n in DLG.size():
			dlg_sel = posmod(dlg_sel + step, DLG.size())
			if bool(rows[dlg_sel][2]):
				break
		return true
	if k == KEY_R:
		if replay.can_start(sim) and not sim.pr_wait_start:
			_rp_wait = true
		return true
	var left := b == JOY_BUTTON_DPAD_LEFT or k == KEY_LEFT
	var right := b == JOY_BUTTON_DPAD_RIGHT or k == KEY_RIGHT
	var act := b == JOY_BUTTON_A or k in [KEY_ENTER, KEY_KP_ENTER, KEY_SPACE]
	if not (left or right or act):
		return b in [JOY_BUTTON_DPAD_UP, JOY_BUTTON_DPAD_DOWN, JOY_BUTTON_DPAD_LEFT, JOY_BUTTON_DPAD_RIGHT, JOY_BUTTON_A, \
				JOY_BUTTON_B, JOY_BUTTON_X, JOY_BUTTON_Y]
	var step2 := -1 if left else 1
	match DLG[dlg_sel]:
		"replay":
			if act and bool(rows[0][2]):
				_rp_wait = true
		"next":
			if act:
				_rp_wait = false
				sim.pr_next()
		"advance":
			if act and bool(rows[2][2]):
				_rp_wait = false
				sim.pr_advance()
				dlg_sel = 1
		"speed":
			var sp: Array = [0.25, 0.5, 0.75, 1.0]
			var at := sp.find(snappedf(sim.speed_now(), 0.25))
			sim.set_speed_now(float(sp[posmod((at if at >= 0 else 3) + step2, sp.size())]))
			_save_settings()
		"wind":
			var w: int = UltimateMatch.PR_WINDS.find(sim.pr_wind_kind)
			sim.pr_wind_kind = UltimateMatch.PR_WINDS[posmod(w + step2, UltimateMatch.PR_WINDS.size())]
			sim._pr_wind_roll()
			_save_settings()
		"side":
			var pr := sim.pr_pair()
			if pr != "":
				sim.start_practice(pr)
				dlg_sel = 1
	return true


func _fake_key(k: int) -> InputEventKey:
	var e := InputEventKey.new()
	e.physical_keycode = k
	e.pressed = true
	return e

const SCORES := "user://scores.cfg"
var game_log: Array = []
var run_log: Array = []

static func score_week() -> int:
	var now := Time.get_unix_time_from_system() + float(Time.get_time_zone_from_system().get("bias", 0)) * 60.0
	return int(floor((now - 4.0 * 86400.0) / (7.0 * 86400.0)))


func _load_scores() -> void:
	var cf := ConfigFile.new()
	if cf.load(SCORES) != OK:
		return
	if int(cf.get_value("scores", "week", -1)) != score_week():
		return
	sim.score_book = cf.get_value("scores", "book", {})
	game_log = cf.get_value("scores", "games", [])
	run_log = cf.get_value("scores", "runs", [])


func _save_scores() -> void:
	if _under_test() or (net != null and net.is_client()):
		return
	var cf := ConfigFile.new()
	cf.set_value("scores", "week", score_week())
	cf.set_value("scores", "book", sim.score_book)
	cf.set_value("scores", "games", game_log.slice(-20))
	cf.set_value("scores", "runs", run_log.slice(-20))
	cf.save(SCORES)

var session_games: Array = []


func _session_report() -> Array:
	var lines := sim.practice_report()
	for g: Dictionary in session_games:
		lines.append("%s (%s %s): %d of 100" % [String(g.get("mode", "")).capitalize(), g.get("team", ""), g.get("result", ""),
				int(g.get("score", 0))])
		var wo: Array = g.get("work_on", [])
		if not wo.is_empty() and String(wo[0]).begins_with("Work on"):
			lines.append("   " + String(wo[0]))
	if lines.is_empty():
		lines.append("Nothing scored yet this session")
	return lines

func _archive_run() -> void:
	var rp := sim.practice_report()
	if rp.is_empty():
		return
	run_log.append({"when": Time.get_datetime_string_from_system(false, true), "lines": rp})
	_save_scores()

func _book_lines() -> Dictionary:
	var out := {}
	for k: String in sim.score_book:
		var e: Dictionary = sim.score_book[k]
		out[sim._session_title(k)] = "best %d · last %d" % [int(e.get("best", 0)), int(e.get("last", 0))]
	return out

func _scores_page() -> Array:
	var lines: Array = []
	var rp := sim.practice_report()
	if not rp.is_empty():
		lines.append("THIS PRACTICE")
		lines.append_array(rp)
	if not sim.score_book.is_empty():
		lines.append("EACH SESSION: BEST · LAST · PLAYS")
		for i in UltimateMatch.SESSIONS.size():
			var sv: Array = UltimateMatch.SESSIONS[i]
			var key: String = ("throw %d" % sv[1]) if sv[0] == "throw" else String(sv[0])
			if sim.score_book.has(key):
				var e: Dictionary = sim.score_book[key]
				lines.append("%s: %d · %d · %d" % [sim._session_title(key), int(e.get("best", 0)), int(e.get("last", 0)), int(e.get("plays", 0))])
	if not game_log.is_empty():
		lines.append("LAST GAMES")
		for g: Dictionary in game_log.slice(-5):
			lines.append("%s %s (%s %s): %d of 100" % [String(g.get("when", "")).get_slice(" ", 0), g.get("mode", ""),
					g.get("team", ""), g.get("result", ""), int(g.get("score", 0))])
	if not run_log.is_empty():
		lines.append("LAST PRACTICE RUNS")
		for r: Dictionary in run_log.slice(-3):
			var ls: Array = r.get("lines", [])
			for l: String in ls:
				if l.begins_with("TOTAL"):
					lines.append("%s: %s" % [String(r.get("when", "")).get_slice(" ", 0), l])
	if lines.is_empty():
		lines.append("Nothing scored yet: play a practice, pickup or a match")
	return lines


func _open_menu() -> void:
	pad.paused = true
	menu.visible = true
	menu.session = sim.session_name()
	menu.records = sim.session_rec
	menu.report = _session_report()
	menu.scores = _book_lines()
	_save_scores()
	menu.note = _pads_note()
	_menu_labels()

var labels_done := ""


func _match_labels() -> void:
	if _under_test():
		return
	var dev := _pad_device()
	if dev < 0:
		return
	var guid := Input.get_joy_guid(dev)
	var info: Dictionary = Input.get_joy_info(dev)
	if guid in labels_done.split(";") or guid in calibrated.split(";") or not Gamepad.nintendo_layout(Input.get_joy_name(dev), str(info.get("raw_name", ""))):
		return
	var traded: Array = []
	for pair: Array in [["a", "b"], ["x", "y"]]:
		if bindings.standard(pair[0], pair[1]):
			bindings.swap(pair[0], pair[1])
			traded.append("%s / %s" % [String(pair[0]).to_upper(), String(pair[1]).to_upper()])
	labels_done += guid + ";"
	_save_settings()
	if not traded.is_empty():
		sim.say("Nintendo-layout pad: %s now as printed (Settings: Face buttons)" % " and ".join(traded))

const CALIB_STEPS := [["y", "the TOP face button"], ["b", "the RIGHT face button"], ["x", "the LEFT face button"],
		["a", "the BOTTOM face button"], ["up", "D-pad UP"], ["down", "D-pad DOWN"], ["left", "D-pad LEFT"],
		["right", "D-pad RIGHT"], ["lb", "the LEFT shoulder button"], ["rb", "the RIGHT shoulder button"],
		["lt", "the LEFT trigger (pull it all the way)"], ["rt", "the RIGHT trigger (pull it all the way)"],
		["back", "the small LEFT middle button (Back, View, Select or minus)"],
		["start", "the small RIGHT middle button (Start, Menu or plus)"],
		["guide", "the HOME / Guide button in the middle (if yours has one)"],
		["l3", "the LEFT stick pressed IN (L3)"], ["r3", "the RIGHT stick pressed IN (R3)"],
		["ls", "the LEFT stick (push it RIGHT, then DOWN)"], ["rs", "the RIGHT stick (push it RIGHT, then DOWN)"]]
const CALIB_SKIP := 7.0
const CALIB_GAP := 0.45
var calibrated := ""
var calib := {}
var calib_layer: CanvasLayer
var calib_text: Label


func _calib_start(every: bool) -> void:
	var pads: Array = []
	for d: int in [_pad_device(), _pad2_device()]:
		if d >= 0 and not d in pads and (every or not Input.get_joy_guid(d) in calibrated.split(";")):
			pads.append(d)
	if pads.is_empty():
		return
	calib = {"pads": pads, "i": -1, "step": 0, "t": 0.0, "gap": 0.0, "phase": "", "saved": [bindings.map.duplicate(true),
			bindings2.map.duplicate(true)], "done": []}
	if calib_layer == null:
		calib_layer = CanvasLayer.new()
		calib_layer.layer = 50
		add_child(calib_layer)
		var bg := ColorRect.new()
		bg.color = Color(0.03, 0.06, 0.08, 0.98)
		bg.set_anchors_preset(Control.PRESET_FULL_RECT)
		calib_layer.add_child(bg)
		calib_text = Label.new()
		calib_text.position = Vector2(80, 50)
		calib_text.add_theme_font_size_override("font_size", 22)
		calib_layer.add_child(calib_text)
	calib_layer.visible = true
	_calib_next_pad()


func _calib_binds() -> Bindings:
	return bindings if int(calib.i) == 0 or calib.pads[calib.i] == _pad_device() else bindings2


func _calib_next_pad() -> void:
	calib.i = int(calib.i) + 1
	if int(calib.i) >= (calib.pads as Array).size():
		_calib_end(true)
		return
	_calib_binds().defaults()
	calib.step = 0
	calib.phase = "steps"
	calib.done = []
	_calib_listen()


func _calib_listen() -> void:
	calib.t = 0.0
	calib.gap = CALIB_GAP
	_calib_binds().cancel_capture()


func _calib_tick(delta: float) -> void:
	if calib.is_empty():
		return
	var dev: int = calib.pads[calib.i]
	if float(calib.gap) > 0.0:
		calib.gap = float(calib.gap) - delta
		if float(calib.gap) <= 0.0 and calib.phase == "steps":
			_calib_binds().begin_capture(String(CALIB_STEPS[calib.step][0]), dev)
	else:
		calib.t = float(calib.t) + delta
		if calib.phase == "steps" and float(calib.t) >= CALIB_SKIP:
			_calib_advance(false)
	_calib_draw()


func _calib_advance(got: bool) -> void:
	(calib.done as Array).append([calib.step, got])
	calib.step = int(calib.step) + 1
	if int(calib.step) >= CALIB_STEPS.size():
		calib.phase = "letters"
		_calib_binds().cancel_capture()
		calib.t = 0.0
		calib.gap = CALIB_GAP
		return
	_calib_listen()


func _calib_input(raw: InputEvent) -> void:
	if raw is InputEventKey and raw.pressed and not raw.echo:
		if raw.physical_keycode == KEY_ESCAPE:
			_calib_end(false)
		elif raw.physical_keycode in [KEY_ENTER, KEY_KP_ENTER, KEY_SPACE]:
			if calib.phase == "steps":
				_calib_advance(false)
			else:
				_calib_next_pad()
		return
	if not (raw is InputEventJoypadButton or raw is InputEventJoypadMotion) or float(calib.gap) > 0.0:
		return
	var dev: int = calib.pads[calib.i]
	if raw.device != dev:
		return
	var b := _calib_binds()
	if calib.phase == "steps":
		if b.capturing != "" and b.capture(raw):
			calib.t = 0.0
			if b.capturing == "":
				_calib_advance(true)
	elif calib.phase == "letters" and raw is InputEventJoypadButton and raw.pressed:
		if int(b.map.get("b", {}).get("button", -2)) == raw.button_index:
			b.swap("a", "b")
			b.swap("x", "y")
			calib["traded"] = true
		_calib_next_pad()


func _calib_end(keep: bool) -> void:
	if not keep:
		bindings.map = calib.saved[0]
		bindings2.map = calib.saved[1]
	for d: int in calib.pads:
		var g := Input.get_joy_guid(d)
		if not g in calibrated.split(";"):
			calibrated += g + ";"
	calib = {}
	if calib_layer != null:
		calib_layer.visible = false
	_save_settings()
	_menu_labels()


func _calib_draw() -> void:
	if calib_text == null or calib.is_empty():
		return
	var dev: int = calib.pads[calib.i]
	var lines: Array = ["CONTROLLER CALIBRATION  ·  pad %d of %d: %s" % [int(calib.i) + 1, (calib.pads as Array).size(),
			Input.get_joy_name(dev)], ""]
	var done := {}
	for e: Array in calib.done:
		done[e[0]] = e[1]
	for k in CALIB_STEPS.size():
		var mark := "     "
		if done.has(k):
			mark = "  ✓  " if done[k] else "  –  "
		elif k == int(calib.step) and calib.phase == "steps":
			mark = "  ▶  "
		var line := mark + String(CALIB_STEPS[k][1])
		if k == int(calib.step) and calib.phase == "steps":
			var note := _calib_binds().capture_note
			line += "      " + ("press it now" if note == "" or not note.contains("DOWN") else "now push it DOWN")
		lines.append(line)
	lines.append("")
	if calib.phase == "letters":
		lines.append("  ▶  Last: press the button marked A (so the game's A is your pad's A)")
	lines.append("")
	lines.append("Enter (or %.0f s with nothing pressed) skips a control  ·  Esc keeps your old bindings" % CALIB_SKIP)
	calib_text.text = "\n".join(lines)


func _pads_note() -> String:
	var dev := _pad_device()
	if dev < 0:
		return "no gamepad: keyboard and mouse"
	var dev2 := _pad2_device()
	return "gamepad: " + Input.get_joy_name(dev) + (("    pad 2: " + Input.get_joy_name(dev2)) if dev2 >= 0 else "")

func _open_pad_test() -> void:
	pad_win = Window.new()
	pad_win.title = "Vancouver Ultimate: gamepad test"
	pad_win.unfocusable = true
	pad_win.size = Vector2i(1100, 680)
	var scr := get_window().current_screen
	var screens := DisplayServer.get_screen_count()
	var other := (scr + 1) % screens if screens > 1 else scr
	pad_win.position = DisplayServer.screen_get_position(other) + Vector2i(40, 40)
	get_window().gui_embed_subwindows = false
	pad_win.close_requested.connect(_close_pad_test)
	pad_win.always_on_top = true
	pad_win.window_input.connect(func(e: InputEvent) -> void: _unhandled_input(e))
	add_child(pad_win)
	pad_test.get_parent().remove_child(pad_test)
	pad_win.add_child(pad_test)
	pad_test.set_anchors_preset(Control.PRESET_FULL_RECT)
	pad_test.bindings = bindings
	pad_test.last = ""
	pad_test.visible = true
	_pad_test_tick()


func _close_pad_test() -> void:
	if pad_win == null:
		return
	pad_win.remove_child(pad_test)
	pad_test.visible = false
	pad_home.add_child(pad_test)
	pad_win.queue_free()
	pad_win = null


func _pad_test_tick() -> void:
	pad_test.device = _pad_device()
	pad_test.pad_name = Input.get_joy_name(pad_test.device) if pad_test.device >= 0 else ""
	var t := pad.team_of(sim)
	var playing := t >= 0 and not watching and sim.phase != UltimateMatch.Phase.OVER
	pad_test.side = ("o" if sim.offence == t else "d") if playing else ""

func _open_analysis() -> bool:
	var t := pad.team_of(sim)
	if watching or t < 0 or sim.phase == UltimateMatch.Phase.OVER or (sim.practice != "" and not sim.pickup):
		menu.note = "Analysis: in a match or pickup, during play"
		if not menu.visible:
			sim.say("Analysis (F4): in a match or pickup, during play")
		return false
	pad.paused = pause_throw
	analysis.open(sim, t)
	_hint_refresh = 0.0
	return true


var _hint_refresh := 0.0

func _hint_take() -> void:
	var num := analysis.picked_number()
	var t := int(analysis.info.get("team", -1))
	_close_analysis()
	if num < 0 or t < 0:
		return
	var p: PlayerState = null
	for q: PlayerState in sim.teams[t]:
		if q.number == num and not q.benched:
			p = q
	if p == null:
		return
	if sim.own_on():
		sim.say("Your own player all game (the setting): #%d's move is a hint" % num)
		return
	if sim.offence == t:
		sim.chosen[t] = null if p == sim.holder else p
		sim.say("You: #%d%s" % [p.number, " (she has the disc)" if p == sim.holder else ", yours to run"])
	else:
		sim.switch_to(p)
		sim.say("You: #%d on defence" % p.number)


func _close_analysis() -> void:
	analysis.visible = false
	pad.paused = menu.visible


func _analysis_input(event: InputEvent) -> void:
	var button := -1
	var key := -1
	if event is InputEventJoypadButton and event.pressed:
		button = event.button_index
	elif event is InputEventKey and event.pressed and not event.echo:
		key = event.physical_keycode
	if button == JOY_BUTTON_DPAD_UP or key == KEY_UP:
		analysis.move(-1)
	elif button == JOY_BUTTON_DPAD_DOWN or key == KEY_DOWN:
		analysis.move(1)
	elif button == JOY_BUTTON_RIGHT_SHOULDER or key in [KEY_TAB, KEY_RIGHT]:
		analysis.cycle(-1 if key == KEY_TAB and event is InputEventKey and event.shift_pressed else 1)
	elif button == JOY_BUTTON_LEFT_SHOULDER or key == KEY_LEFT:
		analysis.cycle(-1)
	elif button == JOY_BUTTON_A or key in [KEY_ENTER, KEY_KP_ENTER, KEY_SPACE, KEY_F4] or (fkeys and key == KEY_KP_4):
		_hint_take()
	elif button == JOY_BUTTON_X or key == KEY_P:
		var id := analysis.chosen()
		if id != "":
			_practice_from_match(id)
	elif button in [JOY_BUTTON_B, JOY_BUTTON_START] or key == KEY_ESCAPE:
		_close_analysis()

func _practice_from_match(id: String) -> void:
	analysis.visible = false
	sim.finish_tasks()
	_parked = {"sim": sim, "cam": cam_mode, "rec": game_rec.on, "players": 2 if sim.two_players() else 1}
	game_rec.on = false
	var fresh := UltimateMatch.new(randi(), 0)
	fresh.async_ai = sim.async_ai
	sim = fresh
	_rebind_sim()
	_load_settings()
	if not sim.pickup and park.visible:
		_set_scene(false)
	menu.extra_main = [["resume_match", "Back to your match (it waits where you left it)"]]
	_menu_choose(id)
	sim.say("Practice from your match: the menu's first line takes you back to it")


func _resume_parked() -> void:
	if _parked.is_empty():
		return
	sim.finish_tasks()
	Field.clear_pitch()
	sim = _parked.sim
	_rebind_sim()
	cam_mode = int(_parked.cam)
	game_rec.on = bool(_parked.rec)
	_set_scene(sim.pickup)
	_parked = {}
	menu.extra_main = []
	menu.show_main()
	menu.visible = false
	_open_analysis()

func _rebind_sim() -> void:
	play_hud.sim = sim
	ttb_table.sim = sim


func _close_menu() -> void:
	menu.visible = false
	pad.paused = false
	if _pick_pending:
		_pick_pending = false
		_pick_open()

func _menu_choose(what: String) -> void:
	if not _lobby_done and _lobby_wanted(what):
		_lobby_open(what)
		return
	if two_pads and what in ["match", "pickup", "practice"] and not _lobby_done and not _signed_in:
		what += "2"
	if (what in ["match2", "pickup2", "practice2"] or what.begins_with("p2_")) and _pad2_device() < 0 \
			and sticks2_test.is_empty():
		menu.note = "Two players: plug in a second gamepad"
		return
	var starts := what in ["match", "match2", "pickup", "pickup2", "p_offence", "p_defence", "p_defence_drill", "p_mark_drill",
			"ttb", "ttb_adv", "p2_throw"] or what.begins_with("level_") or what.begins_with("p2_") or what.begins_with("watch:")
	if (starts or what.begins_with("p_")) and net != null and net.is_host() and not what.begins_with("watch:"):
		_pick_pending = true
	if starts:
		_rec_end(false)
		if watching:
			_stop_watch()
	if what.begins_with("watch:"):
		_start_watch(what.substr(6))
		return
	if what in ["match", "match2", "pickup", "pickup2", "ttb", "ttb_adv"] or what.begins_with("p_") \
			or what.begins_with("level_") or what.begins_with("p2_"):
		sim.practice_two = what.begins_with("p2_")
	if what in ["match", "match2", "ttb", "ttb_adv"] or what.begins_with("p_") or what.begins_with("level_") \
			or what.begins_with("p2_"):
		_leave_pickup()
	if what == "p2_throw":
		_start_throw_practice(1)
		menu.show_main()
		_close_menu()
		return
	if what in ["p_game4", "p2_game4"]:
		_start_small_game(what == "p2_game4")
		return
	if what.begins_with("p2_"):
		sim.start_practice(what.substr(3))
		cam_mode = CAMERAS.find("above")
		menu.show_main()
		_close_menu()
		return
	if what in ["match", "match2", "pickup", "pickup2"] and not _parked.is_empty():
		_parked = {}
		menu.extra_main = []
	if what.begins_with("lan:"):
		net_address = what.substr(4)
		_save_settings()
		_net_reboot("join")
		return
	match what:
		"players":
			menu.visible = false
			_signed_in = false
			_lobby_open("")
		"last_game":
			menu.visible = false
			last_game_screen.show_game(last_game)
		"analysis":
			if not _open_analysis():
				return
			menu.show_main()
			menu.visible = false
		"resume_match":
			_resume_parked()
		"practice2":
			menu.show_two()
		"swap_pads":
			swap_pads = not swap_pads
			_menu_labels()
		"pickup", "pickup2":
			_archive_run()
			_start_pickup()
			_set_players(2 if what == "pickup2" else 1)
			_rec_begin("pickup")
			cam_mode = _default_cam()
			_close_menu()
		"settings":
			menu.show_settings()
		"online":
			menu.show_online()
		"net_join":
			if net_address == "":
				menu.note = "Type the host's address first (Address to join)"
			else:
				_net_reboot("join")
		"net_host":
			if not _net_real() or not net.is_host():
				_net_reboot("host")
		"net_off":
			if _net_real():
				_net_reboot("single")
		"net_addr":
			_text_ask("net_addr", "The host's address (their private network address, e.g. 100.x.y.z):", net_address)
		"net_name":
			_text_ask("net_name", "Your name (shown to the others):", net_name if net_name != "" else _default_name())
		"save_here":
			save_games = true
			save_asked = true
			DirAccess.make_dir_recursive_absolute(save_dir)
			_save_settings()
			menu.show_main()
		"save_choose", "save_dir":
			_choose_folder()
		"save_off":
			save_games = false
			save_asked = true
			_save_settings()
			menu.show_main()
		"face_xy", "face_ab":
			var pair: Array = ["x", "y"] if what == "face_xy" else ["a", "b"]
			if bindings.swapped(pair[0], pair[1]) or bindings.standard(pair[0], pair[1]):
				bindings.swap(pair[0], pair[1])
			else:
				var std := Bindings.new()
				bindings.map[pair[0]] = std.map[pair[0]]
				bindings.map[pair[1]] = std.map[pair[1]]
			_save_settings()
		"save_games":
			save_games = not save_games
			save_asked = true
			_save_settings()
		"watch":
			var games := GameRecord.list(save_dir)
			if games.is_empty():
				menu.note = "No saved games in " + _short_dir(save_dir)
			else:
				menu.show_watch(games)
		"path":
			pad.show_path = not pad.show_path
			pad.path_throw = ""
			pad2.show_path = pad.show_path
			pad2.path_throw = ""
			sim.clear_preview()
			_save_settings()
		"numbers":
			show_numbers = not show_numbers
			_save_settings()
		"keyboard":
			keyboard_setting = not keyboard_setting
			keys.clear()
			keys.arrow = 0
			pad.clear_held()
			_save_settings()
		"pause_throw":
			pause_throw = not pause_throw
			_save_settings()
		"intro_start":
			intro_on = not intro_on
			_save_settings()
		"own_slot":
			sim.own_slot = 0 if sim.own_slot == 3 else 3
			_save_settings()
		"own_line":
			sim.own_line = {"both": "o", "o": "d", "d": "both"}[sim.own_line]
			_save_settings()
		"cs_time":
			sim.cs_time = 15.0 if sim.cs_time < 15.0 else 10.0
			_save_settings()
		"goal_chalk":
			goal_chalk = not goal_chalk
			_save_settings()
		"auto_replays":
			auto_replays = not auto_replays
			_save_settings()
		"thrower_ctrl":
			if not _mates_human():
				sim.thrower_ctrl = not sim.thrower_ctrl
				_save_settings()
		"pull_self":
			sim.pull_self = not sim.pull_self
			_save_settings()
		"calibrate":
			_close_menu()
			_calib_start(true)
		"udbh":
			ThrowBundle.udbh_on = not ThrowBundle.udbh_on
			_save_settings()
		"key_chart":
			key_chart = not key_chart
			_save_settings()
		"fkeys":
			fkeys = not fkeys
			_save_settings()
		"local_groups":
			local_groups = (local_groups + 1) % LOCAL_GROUPS.size()
			_save_settings()
			_humans_sync()
		"cam_fixed":
			cam_fixed = not cam_fixed
			cam_mode = _default_cam()
			_save_settings()
		"head_tracker":
			head_tracker = not head_tracker
			_track_listen(head_tracker)
			_save_settings()
		"intro":
			_start_intro()
		"speed":
			sim.cycle_speed_of("offence")
			_save_settings()
		"speed_d":
			sim.cycle_speed_of("defence")
			_save_settings()
		"wind":
			sim.wind_mode = UltimateMatch.WIND_MODES[(UltimateMatch.WIND_MODES.find(sim.wind_mode) + 1) % UltimateMatch.WIND_MODES.size()]
			sim.apply_wind_setting()
			_save_settings()
		"wind_max":
			sim.wind_max = UltimateMatch.WIND_MAXES[(UltimateMatch.WIND_MAXES.find(sim.wind_max) + 1) % UltimateMatch.WIND_MAXES.size()]
			sim.apply_wind_setting()
			_save_settings()
		"realism":
			sim.cycle_realism()
			sim.apply_wind_setting()
			if sim.practice == "" and CAMERAS[cam_mode] in ["thrower", "head"]:
				cam_mode = _default_cam()
			_save_settings()
		"two_pads":
			two_pads = not two_pads
			_save_settings()
		"monitors":
			monitors = 1 if monitors == 2 else 2
			_save_settings()
		"two_view":
			two_view = "shared" if two_view == "each" else "each"
			if sim.practice == "" and CAMERAS[cam_mode] in ["thrower", "player"]:
				cam_mode = _default_cam()
			_save_settings()
		"bindings":
			menu.show_bindings()
		"slot":
			bind_slot = bind_slot % Bindings.SLOTS + 1
		"save":
			bind_msg = ("saved to profile %d" % bind_slot) if bindings.save_slot(bind_slot) else "could not save"
		"load":
			if bindings.load_slot(bind_slot):
				bind_msg = "profile %d loaded" % bind_slot
				_save_settings()
			else:
				bind_msg = "profile %d is empty" % bind_slot
		"defaults":
			bindings.defaults()
			bind_msg = "the standard pad's bindings"
			_save_settings()
		"resume":
			_close_menu()
		"match", "match2":
			_archive_run()
			sim.start_practice("")
			_set_players(2 if what == "match2" else 1)
			sim.score = [0, 0]
			sim.start_point(1)
			sim.apply_wind_setting()
			cam_mode = _default_cam()
			_rec_begin("match")
			_close_menu()
		"p_offence":
			sim.start_practice("offence")
			cam_mode = CAMERAS.find("above")
			menu.show_main()
			_close_menu()
		"p_defence":
			sim.start_practice("defence")
			cam_mode = CAMERAS.find("above")
			menu.show_main()
			_close_menu()
		"p_defence_drill":
			sim.start_practice("defence_drill")
			cam_mode = CAMERAS.find("above")
			menu.show_main()
			_close_menu()
		"p_mark_drill":
			sim.start_practice("mark_drill")
			cam_mode = CAMERAS.find("above")
			menu.show_main()
			_close_menu()
		"p_walk_def":
			sim.start_practice("walk_def")
			cam_mode = CAMERAS.find("turn")
			_wd_play = -1
			menu.show_main()
			_close_menu()
		"p_breakaway":
			sim.start_practice("breakaway")
			cam_mode = CAMERAS.find("above")
			menu.show_main()
			_close_menu()
		"p_you_cut", "p_deep_time", "p_moving_recv", "p_deep_def", "p_deep_cut", "p_swings", "p_cup_pop", "p_cup_def", \
				"p_wall", "p_wall_throw", "p_trap", "p_trap_o", "p_lanes", "p_lanes_o", "p_pepper", "p_triangle", \
				"p_gates", "p_gates_o", "p_box3", "p_box3_o", "p_cupmove", "p_cupmove_o", "p_wzone":
			sim.start_practice(what.substr(2))
			cam_mode = CAMERAS.find("above")
			menu.show_main()
			_close_menu()
		"p_leg_cut":
			sim.start_practice("leg_cut")
			cam_mode = CAMERAS.find("above")
			menu.show_main()
			_close_menu()
		"practice":
			menu.show_levels()
		"practice_adv":
			menu.show_advanced()
		"scores":
			menu.show_lines("scores", _scores_page())
		"noop":
			pass
		"ttb", "ttb_adv":
			_start_ttb(what == "ttb_adv")
			menu.show_main()
			_close_menu()
		"back":
			if menu.page == "bindings":
				bindings.cancel_capture()
				menu.show_settings(GameMenu.index_of(GameMenu.SETTINGS, "bindings"))
			elif menu.page == "scores":
				menu.show_settings(GameMenu.index_of(GameMenu.SETTINGS, "scores"))
			elif menu.page == "log":
				menu.show_help_page()
			elif menu.page == "advanced":
				menu.show_levels()
			elif menu.page == "online":
				menu.show_main()
			else:
				menu.show_main()
		"quit":
			_quit()
		"controls":
			pad.scheme = "full" if pad.scheme == "simple" else "simple"
			pad2.scheme = pad.scheme
			_save_settings()
		"help":
			menu.show_help_page()
		"help_sheet":
			_close_menu()
			_show_help(true)
		"log":
			var ev: Array = []
			for i in range(sim.events.size() - 1, -1, -1):
				var e: Dictionary = sim.events[i]
				ev.append("%d:%02d  %s" % [int(e.t) / 60, int(e.t) % 60, e.text])
			menu.show_lines("log", ev if not ev.is_empty() else ["Nothing in the log yet"])
		"demo":
			_start_demo()
		"pad_test":
			if pad_win != null:
				_close_pad_test()
			else:
				_open_pad_test()
			_close_menu()
		_:
			if what.begins_with("bind_"):
				bind_msg = ""
				bindings.begin_capture(what.substr(5), _pad_device())
				_bind_left = BIND_WAIT
			if what.begins_with("level_"):
				_start_throw_practice(int(what.get_slice("_", 1)))
				menu.show_main()
				_close_menu()

func _start_throw_practice(level: int) -> void:
	sim.start_practice("throw", level)
	cam_mode = CAMERAS.find("above")

func _start_ttb(advanced: bool = false) -> void:
	sim.start_ttb(advanced)
	cam_mode = CAMERAS.find("above")


const BIND_WAIT := 6.0
var _bind_left := 0.0

func _menu_input(event: InputEvent, raw: InputEvent = null) -> bool:
	if not menu.visible:
		return false
	if bindings.capturing != "":
		if raw != null and bindings.capture(raw):
			_bind_left = BIND_WAIT
			if bindings.capturing == "":
				_save_settings()
		elif event is InputEventKey and event.pressed and event.physical_keycode == KEY_ESCAPE:
			bindings.cancel_capture()
		_menu_labels()
		return true
	if event == null:
		return true
	var button := -1
	var key := -1
	if event is InputEventJoypadButton and event.pressed:
		button = event.button_index
	elif event is InputEventKey and event.pressed and not event.echo:
		key = event.physical_keycode
	else:
		return event is InputEventJoypadButton or event is InputEventKey
	if button == JOY_BUTTON_DPAD_UP or key == KEY_UP:
		menu.move(-1)
	elif button == JOY_BUTTON_DPAD_DOWN or key == KEY_DOWN:
		menu.move(1)
	elif button == JOY_BUTTON_A or key == KEY_ENTER or key == KEY_KP_ENTER or key == KEY_SPACE:
		_menu_choose(menu.chosen())
		_menu_labels()
	elif menu.page == "settings" and (button in [JOY_BUTTON_DPAD_LEFT, JOY_BUTTON_DPAD_RIGHT] or key in [KEY_LEFT, KEY_RIGHT]) \
			and not menu.chosen() in ["save_dir", "calibrate", "bindings", "scores", "back"]:
		_menu_choose(menu.chosen())
		_menu_labels()
	elif button == JOY_BUTTON_LEFT_SHOULDER or button == JOY_BUTTON_RIGHT_SHOULDER or key == KEY_BRACKETLEFT \
			or key == KEY_BRACKETRIGHT:
		if sim.step_session(1 if button == JOY_BUTTON_RIGHT_SHOULDER or key == KEY_BRACKETRIGHT else -1):
			cam_mode = CAMERAS.find("above")
			menu.session = sim.session_name()
	elif button == JOY_BUTTON_B or button == JOY_BUTTON_START or key == KEY_ESCAPE:
		if menu.page == "bindings":
			menu.show_settings(GameMenu.index_of(GameMenu.SETTINGS, "bindings"))
		elif menu.page == "scores":
			menu.show_settings(GameMenu.index_of(GameMenu.SETTINGS, "scores"))
		elif menu.page == "log":
			menu.show_help_page()
		elif menu.page == "advanced":
			menu.show_levels()
		elif menu.page != "main":
			menu.show_main()
		else:
			_close_menu()
		_menu_labels()
	return true

func _ask_replay() -> void:
	if replay.start(sim, true, 1):
		_rp_cam = [cam_pos, cam_focus, camera.fov, camera.transform]


func _pad_action(act: String, g: Gamepad = null) -> void:
	if g == null:
		g = pad
	match act:
		"replay":
			_ask_replay()
		"pause":
			if pad.paused:
				_open_menu()
			else:
				_close_menu()
		"camera":
			_next_cam()
		"again":
			if net != null:
				return
			_start_pickup()
			_rec_begin("pickup")
		"throw":
			target_marker.position = Vector3(g.aim.x, 0.08, g.aim.z)

var pad_live := false


func _keys_on() -> bool:
	return keyboard and not pad_live


func _note_device(raw: InputEvent) -> void:
	if not keyboard:
		return
	if (raw is InputEventJoypadButton and raw.pressed) or (raw is InputEventJoypadMotion and absf(raw.axis_value) > 0.5):
		pad_live = true
	elif (raw is InputEventKey and raw.pressed and not raw.echo) or (raw is InputEventMouseButton and raw.pressed):
		pad_live = false

func _fkey_pad(raw: InputEvent) -> InputEvent:
	if not fkeys or not raw is InputEventKey:
		return raw
	var k := (raw as InputEventKey).physical_keycode
	var to: int = -1
	if raw.is_pressed():
		if not (raw as InputEventKey).echo or not _fk_down.has(k):
			to = FKEY_SHIFT.get(k, -1) if (raw as InputEventKey).shift_pressed else -1
			if to < 0:
				to = FKEY_PAD.get(k, -1)
			if to >= 0:
				_fk_down[k] = to
		else:
			to = _fk_down[k]
	elif _fk_down.has(k):
		to = _fk_down[k]
		_fk_down.erase(k)
	if to < 0:
		return raw
	var e := raw.duplicate() as InputEventKey
	e.physical_keycode = to
	e.keycode = to
	e.shift_pressed = false
	return e


func _unhandled_input(raw: InputEvent) -> void:
	if lobby != null and lobby.visible:
		_lobby_input(raw)
		get_viewport().set_input_as_handled()
		return
	if last_game_screen != null and last_game_screen.visible:
		if (raw is InputEventJoypadButton or raw is InputEventKey or raw is InputEventMouseButton) and raw.is_pressed():
			last_game_screen.visible = false
			menu.visible = true
			get_viewport().set_input_as_handled()
		return
	if net != null and net.is_client():
		_net_client_input(raw)
		return
	if net != null and net.is_host() and _net_ctx == null and not _net_local_busy and not menu.visible \
			and raw is InputEventKey and raw.pressed and not raw.echo and raw.physical_keycode == KEY_C and _ctx_h == null \
			and (picking or _human_of_src("keys") == null or int(_human_of_src("keys").seat) < 0 or not keyboard):
		_next_cam()
		return
	if net != null and net.is_host() and _net_ctx == null and not _net_local_busy and not menu.visible \
			and not (raw is InputEventKey and raw.physical_keycode in [KEY_ESCAPE, KEY_SLASH]):
		var hl: Variant = _human_local(raw)
		if picking:
			if hl != null:
				_pick_input(_lead(hl), raw)
			elif raw is InputEventKey and raw.pressed and not raw.echo and raw.physical_keycode == KEY_G:
				_pick_start()
			return
		if sim.multi():
			if hl != null and int(hl.seat) >= 0:
				_human_event(hl, raw)
				return
			if raw is InputEventJoypadButton or raw is InputEventJoypadMotion:
				return
	if net != null and net.is_host() and _net_ctx == null and not _net_local_busy:
		if raw is InputEventKey and raw.pressed and not raw.echo and raw.ctrl_pressed \
				and raw.physical_keycode in [KEY_1, KEY_2]:
			_net_cycle_seat(0 if raw.physical_keycode == KEY_1 else 1)
			return
		if (raw is InputEventKey or raw is InputEventMouse) and net_seats[1] == "keys" and sim.two_players() \
				and not menu.visible:
			_net_local_busy = true
			_net_begin(1, null)
			_unhandled_input(raw)
			_net_end(1, null)
			_net_local_busy = false
			return
	raw = _fkey_pad(raw)
	_note_device(raw)
	if not calib.is_empty():
		_calib_input(raw)
		get_viewport().set_input_as_handled()
		return
	if intro != null:
		if (raw is InputEventJoypadButton or raw is InputEventKey or raw is InputEventMouseButton) and raw.is_pressed():
			_end_intro()
			get_viewport().set_input_as_handled()
		return
	if demo != null:
		if (raw is InputEventJoypadButton or raw is InputEventKey or raw is InputEventMouseButton) and raw.is_pressed():
			_end_demo()
			get_viewport().set_input_as_handled()
		return
	if help_box != null and help_box.visible:
		if (raw is InputEventJoypadButton or raw is InputEventKey or raw is InputEventMouseButton) and raw.is_pressed():
			_show_help(false)
			get_viewport().set_input_as_handled()
		return
	if raw is InputEventKey and raw.pressed and not raw.echo and raw.physical_keycode == KEY_SLASH and not menu.visible:
		_show_help(true)
		get_viewport().set_input_as_handled()
		return
	var event := _binds(raw.device).translate(raw) if (raw is InputEventJoypadButton or raw is InputEventJoypadMotion) \
			and raw.device < NetPlay.NET_DEV_BASE else raw
	if analysis != null and analysis.visible:
		_analysis_input(event)
		get_viewport().set_input_as_handled()
		return
	if event is InputEventKey and event.pressed and not event.echo and event.physical_keycode == KEY_F4 \
			and not menu.visible:
		_open_analysis()
		get_viewport().set_input_as_handled()
		return
	if raw is InputEventJoypadButton or raw is InputEventJoypadMotion:
		if _menu_input(event, raw):
			return
		if event == null:
			return
	if watching and not menu.visible and _watch_input(event):
		get_viewport().set_input_as_handled()
		return
	if replay.playing:
		if event is InputEventKey and event.pressed and not event.echo \
				and event.physical_keycode in [KEY_R, KEY_ESCAPE]:
			replay.stop()
		if event is InputEventJoypadButton and event.pressed and event.button_index in [JOY_BUTTON_A, JOY_BUTTON_B]:
			replay.stop()
		get_viewport().set_input_as_handled()
		return
	if sim.pr_dialog_on() and not pad.paused and not menu.visible:
		if _dialog_input(event):
			get_viewport().set_input_as_handled()
			return
	if event is InputEventKey and event.pressed and not event.echo and event.physical_keycode == KEY_R \
			and not pad.paused and replay.can_start(sim):
		_rp_wait = true
		return
	if event is InputEventKey and event.pressed and not event.echo and event.physical_keycode == KEY_R \
			and not pad.paused and sim.practice == "" and not menu.visible:
		_ask_replay()
		return
	if not (raw is InputEventJoypadButton or raw is InputEventJoypadMotion) and _menu_input(event):
		return
	if head_mode() and sim.offence == pad.team_of(sim) and sim.practice == "" and event is InputEventJoypadButton \
			and event.button_index == JOY_BUTTON_LEFT_STICK and event.pressed:
		head_stick = not head_stick
		sim.say("Left stick: " + ("your head" if head_stick else "the aim"))
		return
	if head_mode() and keyboard and event is InputEventKey and event.pressed and not event.echo \
			and event.physical_keycode == KEY_KP_PERIOD and sim.offence == pad.team_of(sim):
		head_stick = not head_stick
		sim.say("Mouse: " + ("your head" if head_stick else "the aim"))
		return
	if head_mode() and keyboard and event is InputEventMouseMotion and not menu.visible \
			and (sim.offence != pad.team_of(sim) or head_stick or _head_player(maxi(sim.human_team, 0)) != sim.holder) \
			and not tracking():
		head_yaw += event.relative.x * MOUSE_YAW
		return
	if event is InputEventJoypadButton and _ctx_h != null:
		_pad_action(pad.press(sim, event.button_index) if event.pressed else pad.release(sim, event.button_index), pad)
		return
	if event is InputEventJoypadButton:
		var g := pad
		if net != null and net.is_host() and raw.device != _seat_device(0) and raw.device != _seat_device(1):
			return
		if _keys_on() and not sim.two_players() and not sim.tp_turns() \
				and not event.button_index in [JOY_BUTTON_START, JOY_BUTTON_BACK]:
			return
		if sim.tp_turns():
			if raw.device != _seat_device(sim.tp_turn) and not (raw.device == _seat_device(1 - sim.tp_turn)
					and event.button_index == JOY_BUTTON_START):
				return
		elif sim.two_players():
			if raw.device == _seat_device(1):
				g = pad2 if event.button_index != JOY_BUTTON_START else pad
			elif raw.device != _seat_device(0):
				return
		if sim.ttb:
			if raw.device == _seat_device(1) and not two_pads:
				return
			g = pad
			ttb_dev = raw.device
		sim.acting = g.team_of(sim) if g == pad2 else -1
		_pad_action(g.press(sim, event.button_index) if event.pressed else g.release(sim, event.button_index), g)
		sim.acting = -1
		return
	if event is InputEventKey and event.pressed and not event.echo and _key_call_or_huddle(event.physical_keycode):
		return
	if keyboard and (event is InputEventKey or event is InputEventMouse) and _keyboard_input(event):
		get_viewport().set_input_as_handled()
		return
	if event is InputEventKey and event.pressed and not event.echo:
		match event.physical_keycode:
			KEY_1:
				kind = "backhand"
			KEY_2:
				kind = "forehand"
			KEY_3:
				kind = "hammer"
			KEY_4:
				kind = "blade"
			KEY_5:
				kind = "scoober"
			KEY_6:
				kind = "push"
			KEY_7:
				kind = "cloud"
			KEY_8:
				kind = "lefty_forehand"
			KEY_9:
				if ThrowBundle.udbh_on:
					kind = ThrowSolver.UDBH
			KEY_H:
				high = not high
			KEY_TAB:
				sim.tab_switch()
			KEY_P:
				var i := UltimateMatch.PLAYS.find(sim.play[0])
				sim.call_play(0, UltimateMatch.PLAYS[(i + 1) % UltimateMatch.PLAYS.size()])
			KEY_F:
				var j := UltimateMatch.FORCES.find(sim.force[0])
				sim.call_force(0, UltimateMatch.FORCES[(j + 1) % UltimateMatch.FORCES.size()])
			KEY_Z:
				var now: String = sim.defence_call[0] if sim.defence_call[0] != "" else sim.defence[0]
				sim.call_defence(0, "person" if now == "zone" else "zone")
			KEY_I:
				card.visible = not card.visible
			KEY_L:
				light = "late" if light == "day" else "day"
				_apply_light()
			KEY_C:
				_next_cam()
			KEY_F1:
				if not event.ctrl_pressed or sim.multi() or (net != null):
					return
				sim.human_team = -1 if sim.human_team == 0 else 0
				sim.human_team2 = -1
				sim.switch_human()
			KEY_ESCAPE:
				_open_menu()
	elif event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT:
		var spot: Variant = _ground_point(event.position)
		if sim.pull_aiming:
			sim.user_pull(spot if spot != null else Vector3.INF)
			return
		if spot != null:
			var huck := _kp(KEY_SPACE)
			var io := _kp(KEY_SHIFT)
			if sim.ttb:
				var ck := ThrowBundle.classify_keys(kind, high, io)
				sim.ttb_tries += 1
				sim.ttb_credit(ck[0], ck[1])
				ttb_keys_show = ck
				ttb_keys_left = TTB_KEYS_SHOW
			var k := ("high_" + kind) if high and (kind == "backhand" or kind == "forehand") else kind
			if (sim.user_throw_opts(spot, k, {"roll": 1.0}) if k == ThrowSolver.UDBH else sim.user_throw(spot, k, io, huck)):
				target_marker.position = Vector3(spot.x, 0.03, spot.z)
				target_marker.visible = true

func _keyboard_input(event: InputEvent) -> bool:
	if pad.paused or menu.visible:
		return false
	var on_o := sim.offence == pad.team_of(sim)
	if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_RIGHT:
		if on_o and pad.aiming and not sim.pull_aiming:
			var at: Variant = _ground_point(event.position)
			if at != null:
				_key_note(pad.snap_at(sim, at))
				mouse_drift = 0.0
			return true
		return false
	if event is InputEventMouse:
		key_mouse = event.position
	if event is InputEventMouseMotion or (event is InputEventMouseButton and event.pressed
			and event.button_index == MOUSE_BUTTON_LEFT):
		if sim.pull_aiming:
			return false
		if on_o and pad.aiming:
			if event is InputEventMouseMotion and (pad.snapped != null or pad.snapped_spot):
				mouse_drift += event.relative.length()
				if mouse_drift < MOUSE_LET_GO:
					return true
			var spot: Variant = _ground_point(event.position)
			if spot != null:
				pad.set_aim(spot)
			return true
		return event is InputEventMouseButton
	if not event is InputEventKey or event.echo:
		return false
	var k: int = event.physical_keycode
	if sim.huddle_open or not sim.call.is_empty() or (sim.pickup and sim.spirit_open) or sim.pull_aiming:
		var pb: int = KeyThrow.BUTTONS.get(k, KeyThrow.ARROWS.get(k, -1))
		if pb < 0 or (KeyThrow.ARROWS.has(k) and sim.pull_aiming):
			return false
		_pad_action(pad.press(sim, pb) if event.pressed else pad.release(sim, pb), pad)
		return true
	if KeyThrow.ARROWS.has(k):
		return _key_arrow(k, event.pressed, on_o)
	if on_o and not keys_advanced and SIMPLE_KEYS.has(k):
		return _key_simple(k, event.pressed, on_o)
	if not event.pressed:
		return false
	if on_o and k == KEY_KP_DIVIDE:
		keys_advanced = not keys_advanced
		keys.clear()
		keys.apply(pad)
		_key_note("keys: " + ("ADVANCED, every throw (/ again: the six)" if keys_advanced else "the six throws (/ again: advanced)"))
		_save_settings()
		return true
	if k == KEY_SPACE:
		tight = not tight
		_key_note("tight view, 25%: " + ("ON (Space again: off)" if tight else "off"))
		return true
	if k == KEY_KP_ENTER and on_o and pad.aiming and sim.no_lock():
		_wind_lock_note(true)
		return true
	if k == KEY_KP_ENTER and on_o and pad.aiming:
		_key_note(pad.cycle_cut(sim))
		mouse_drift = 0.0
		return true
	if k == KEY_INSERT:
		k = KEY_KP_0
	if not (k in [KEY_KP_ADD, KEY_KP_SUBTRACT, KEY_KP_PERIOD, KEY_KP_DIVIDE, KEY_KP_MULTIPLY] or (k >= KEY_KP_0 and k <= KEY_KP_9)):
		return false
	if on_o and k == KEY_KP_0 and keys.arrow != 0:
		keys.arrow = 0
		keys.clear()
		keys.apply(pad)
		pad.path_throw = ""
		pad.ttb_held = ""
		sim.clear_preview()
		_key_note("throw called off: letting the arrow go does nothing")
		return true
	if on_o:
		if pad.calls_open and k in [KEY_KP_8, KEY_KP_3, KEY_KP_5, KEY_KP_2]:
			_pad_action(pad.press(sim, KeyThrow.BUTTONS[k]), pad)
			return true
		if k == KEY_KP_PERIOD or k == KEY_KP_3:
			_pad_action(pad.press(sim, KeyThrow.BUTTONS[k]), pad)
			return true
		if k == KEY_KP_5 and keys.arrow == 0:
			if pad.aiming and sim.user_fake_away(keys.x):
				_key_note("pivot fake")
			return true
		if keys.option(k):
			keys_note_left = 2.0
			keys.apply(pad)
			_key_path()
		return true
	_key_defence(k)
	return true

const KEYS_D := {KEY_KP_DIVIDE: "straight up", KEY_KP_MULTIPLY: "zone", KEY_KP_SUBTRACT: "man", KEY_KP_ADD: "trap",
		KEY_KP_7: "lay out", KEY_KP_8: "tight and low", KEY_KP_9: "jump", KEY_KP_4: "force backhand",
		KEY_KP_5: "you: at the mouse", KEY_KP_6: "force forehand", KEY_KP_1: "Switch!", KEY_KP_2: "strike",
		KEY_KP_3: "deny high", KEY_KP_0: "Up!", KEY_KP_PERIOD: "back on the mark"}
func _key_defence(k: int) -> void:
	var t := pad.team_of(sim)
	if t < 0 or sim.offence == t:
		return
	match k:
		KEY_KP_7:
			if sim.human != null and (sim.human_dive(Vector3.ZERO, true) or sim.human_dive(sim.human.steer, false)):
				_key_note("layout")
		KEY_KP_9:
			if sim.human_jump():
				_key_note("jump")
		KEY_KP_8, KEY_KP_2, KEY_KP_3:
			if sim.holder == null:
				return
			if sim.human != sim._marker():
				sim.back_on_mark()
			var pose: String = {KEY_KP_8: "tight", KEY_KP_2: "strike", KEY_KP_3: "deny_high"}[k]
			_key_note("stance: " + sim.set_mark_pose(t, pose))
		KEY_KP_4, KEY_KP_6, KEY_KP_DIVIDE, KEY_KP_ADD:
			var f: String = {KEY_KP_4: "backhand", KEY_KP_6: "forehand", KEY_KP_DIVIDE: "straight", KEY_KP_ADD: "trap"}[k]
			sim.call_force(t, f)
			_key_note(KEYS_D[k])
		KEY_KP_MULTIPLY, KEY_KP_SUBTRACT:
			sim.call_defence_now(t, "zone" if k == KEY_KP_MULTIPLY else "person")
			_key_note(KEYS_D[k])
		KEY_KP_0:
			sim.call_up(t)
			_key_note("Up!")
		KEY_KP_1:
			sim.call_switch(t)
			_key_note("Switch!")
		KEY_KP_5:
			var at: Variant = _ground_point(key_mouse)
			var who: PlayerState = null
			if at != null:
				for q: PlayerState in sim.teams[t]:
					if not q.benched and (who == null or q.pos.distance_to(at) < who.pos.distance_to(at)):
						who = q
			if who != null:
				sim.switch_to(who)
				pad.def_pick = null
				_key_note("you: #%d" % who.number)
		KEY_KP_PERIOD:
			if sim.back_on_mark():
				_key_note("back on the mark")

func _key_path() -> void:
	if keys.arrow == 0 or sim.ttb or not pad.aiming:
		return
	var w := keys.what() if (pad.show_path or pause_throw) and not keys.fake else ""
	pad.path_throw = w
	if w == "":
		sim.clear_preview()
	elif not pad._do_throw(sim, w, true):
		sim.clear_preview()
	pad._path_t = Gamepad.PATH_EVERY

func _key_simple(k: int, pressed: bool, on_o: bool) -> bool:
	var e: Array = SIMPLE_KEYS[k]
	var arrow: int = e[0]
	if pressed:
		if keys.arrow != 0:
			return true
		keys.clear()
		if e[1] == "low":
			keys.x = true
		else:
			keys.rb = true
			keys.lt_level = SIMPLE_HOOK
			keys.last_trigger = "lt"
		return _key_arrow(arrow, true, on_o)
	if keys.arrow != arrow:
		return true
	var r := _key_arrow(arrow, false, on_o)
	keys.clear()
	keys.apply(pad)
	return r


func _key_arrow(k: int, pressed: bool, on_o: bool) -> bool:
	var b: int = KeyThrow.ARROWS[k]
	if not on_o:
		return true
	if not pad.aiming:
		return true
	if pressed:
		keys.arrow = k
		keys.apply(pad)
		var w := keys.what()
		if sim.ttb:
			pad.ttb_held = "floater" if w == "cloud" else w
			pad.ttb_credit(sim)
		else:
			_key_path()
		return true
	if keys.arrow != k:
		return true
	var what := keys.what()
	keys.arrow = 0
	keys.apply(pad)
	if sim.ttb:
		pad.ttb_held = ""
		return true
	pad.path_throw = ""
	var ok := false
	var act := ""
	if keys.fake:
		ok = sim.user_fake_throw(Gamepad.THROWS[b], keys.x)
		act = "fake"
	else:
		ok = pad._do_throw(sim, what, false)
		act = "throw"
	if ok:
		keys.clear()
		keys.apply(pad)
		_pad_action(act, pad)
	else:
		sim.clear_preview()
		_key_note("no target: the mouse, or Enter for the next cut" if not pad.aim_set else "not thrown")
	return true


func _key_note(what: String) -> void:
	if what != "":
		keys.note = what
		keys_note_left = 2.0

func _throw_hold() -> bool:
	if keyboard:
		return keys.arrow != 0 and pad.aiming and sim.phase == UltimateMatch.Phase.HOLD
	return pad.composing(sim)

const COUNT_IN := 0.86
const COUNT_OUT := 1.08
var count_ring: MeshInstance3D
var _count_drawn := -1


func _build_count_ring() -> void:
	count_ring = MeshInstance3D.new()
	count_ring.mesh = ImmediateMesh.new()
	var m := StandardMaterial3D.new()
	m.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	m.vertex_color_use_as_albedo = true
	m.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	m.cull_mode = BaseMaterial3D.CULL_DISABLED
	count_ring.material_override = m
	count_ring.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	count_ring.visible = false
	add_child(count_ring)


func _update_count_ring() -> void:
	var on := sim.practice == "" and not sim.ttb and sim.phase == UltimateMatch.Phase.HOLD and sim.holder != null and intro == null \
			and not replay.playing
	count_ring.visible = on
	if not on:
		_count_drawn = -1
		return
	count_ring.position = Vector3(sim.holder.pos.x, 0.05, sim.holder.pos.z)
	var n := int(sim.stall)
	var key := n * 2 + (1 if sim.dir[sim.offence] > 0 else 0)
	if key == _count_drawn:
		return
	_count_drawn = key
	var d := float(sim.dir[sim.offence])
	var im := count_ring.mesh as ImmediateMesh
	im.clear_surfaces()
	im.surface_begin(Mesh.PRIMITIVE_TRIANGLES)
	var seg := TAU / 10.0
	for i in 10:
		var col := Color(1, 1, 1, 0.28)
		if i < n:
			col = Color(1.0, 0.22, 0.18, 0.95) if i >= 5 else Color(1.0, 0.85, 0.25, 0.95)
		var a0 := i * seg + 0.05
		var a1 := (i + 1) * seg - 0.05
		for j in 5:
			var b0 := lerpf(a0, a1, j / 5.0)
			var b1 := lerpf(a0, a1, (j + 1) / 5.0)
			var p := [Vector3(cos(b0) * d, 0, sin(b0)), Vector3(cos(b1) * d, 0, sin(b1))]
			var q := [p[0] * COUNT_IN, p[0] * COUNT_OUT, p[1] * COUNT_IN, p[1] * COUNT_OUT]
			for v in [q[0], q[1], q[3], q[0], q[3], q[2]]:
				im.surface_set_color(col)
				im.surface_add_vertex(v)
	im.surface_end()


func _ground_point(screen: Vector2) -> Variant:
	if _net_ctx != null:
		return _net_ctx.ground
	var o := camera.project_ray_origin(screen)
	var n := camera.project_ray_normal(screen)
	if absf(n.y) < 1e-4:
		return null
	var t := -o.y / n.y
	if t < 0.0:
		return null
	return o + n * t


func _steer_human(delta: float) -> void:
	var v := Vector2.ZERO
	var arrows := not keyboard or (sim.offence != pad.team_of(sim) and not sim.huddle_open and not sim.pull_aiming) \
			or sim.seat_for(pad.team_of(sim)) != null
	if _kp(KEY_W) or (arrows and _kp(KEY_UP)):
		v.y -= 1
	if _kp(KEY_S) or (arrows and _kp(KEY_DOWN)):
		v.y += 1
	if _kp(KEY_A) or (arrows and _kp(KEY_LEFT)):
		v.x -= 1
	if _kp(KEY_D) or (arrows and _kp(KEY_RIGHT)):
		v.x += 1
	var dev := _seat_device(0) if sim.two_players() else _pad_device()
	if sim.tp_turns():
		dev = _seat_device(sim.tp_turn)
		if sim.tp_turn != _turn_seen:
			pad.clear_held()
			_turn_seen = sim.tp_turn
	else:
		_turn_seen = 0
	var left := Vector2.ZERO
	var right := Vector2.ZERO
	if sticks_test.size() >= 2:
		left = sticks_test[0]
		right = sticks_test[1]
		if sticks_test.size() == 4:
			trig = [sticks_test[2], sticks_test[3]]
	elif _keys_on() and not sim.two_players() and not sim.tp_turns():
		var keys_o := sim.offence == pad.team_of(sim) and not sim.huddle_open
		if keys_o:
			keys.apply(pad)
		trig = [keys.lt(), keys.rt()] if keys_o else [0.0, 0.0]
	elif dev >= 0 and calib.is_empty():
		var bd := _binds(dev)
		left = bd.stick(dev, "ls")
		right = bd.stick(dev, "rs")
		trig = [bd.axis(dev, JOY_AXIS_TRIGGER_LEFT), bd.axis(dev, JOY_AXIS_TRIGGER_RIGHT)]
	if head_mode() and not tracking():
		var on_d := sim.offence != pad.team_of(sim)
		var turn := 0.0
		if on_d:
			turn = left.x
			left = right
			right = Vector2.ZERO
		elif head_stick:
			turn = left.x
			left = Vector2.ZERO
		if absf(turn) > 0.15:
			head_yaw += turn * HEAD_RATE * delta
	_screen_axes()
	if sim.huddle_open and _kp(KEY_B):
		sim.breathe(delta)
	pad.update(sim, delta, left, right, false, v, trig[0], trig[1])
	var pad_on := dev >= 0 or sticks_test.size() >= 2 or keyboard
	if sim.two_players():
		var dev2 := _seat_device(1)
		var l2 := Vector2.ZERO
		var r2 := Vector2.ZERO
		var tr2 := [0.0, 0.0]
		if sticks2_test.size() >= 2:
			l2 = sticks2_test[0]
			r2 = sticks2_test[1]
			if sticks2_test.size() == 4:
				tr2 = [sticks2_test[2], sticks2_test[3]]
		elif dev2 >= 0:
			l2 = _binds(dev2).stick(dev2, "ls")
			r2 = _binds(dev2).stick(dev2, "rs")
			tr2 = [_binds(dev2).axis(dev2, JOY_AXIS_TRIGGER_LEFT), _binds(dev2).axis(dev2, JOY_AXIS_TRIGGER_RIGHT)]
		pad2.screen_right = pad.screen_right
		pad2.screen_up = pad.screen_up
		sim.acting = sim.human_team2
		pad2.update(sim, delta, l2, r2, false, Vector2.ZERO, tr2[0], tr2[1])
		sim.acting = -1
		pad_on = pad_on or dev2 >= 0 or sticks2_test.size() >= 2
	_steer_markers(delta, pad_on)

func _steer_markers(delta: float, pad_on: bool) -> void:
	var op := _pad_for(sim.pulling_team() if sim.pull_aiming else sim.offence)
	var dp := _pad_for(1 - sim.offence)
	var oob: bool = op.aiming and pad_on and op.aim_set and op.snapped != null and sim.lead_out(op.snapped)
	(target_marker.material_override as StandardMaterial3D).albedo_color = OOB_COLOUR if oob else TARGET_COLOUR
	if ribbon != null and not sim.ttb:
		(ribbon.material_override as StandardMaterial3D).albedo_color = OOB_COLOUR if oob else RIBBON_COLOUR
		(ribbon_end.material_override as StandardMaterial3D).albedo_color = OOB_COLOUR if oob else RIBBON_COLOUR
	play_hud.oob_warn = oob
	if sim.pull_aiming and sim.pull_self and sim.pull_spot != Vector3.INF:
		target_marker.position = Vector3(sim.pull_spot.x, 0.08, sim.pull_spot.z)
		target_marker.visible = true
		recv_marker.visible = false
	elif op.aiming and pad_on and op.aim_set:
		target_marker.position = Vector3(op.aim.x, 0.08, op.aim.z)
		target_marker.visible = true
		var to: PlayerState = op.snapped if op.snapped != null else \
				(null if op.snapped_spot or (sim.practice == "throw" and sim.tp_basket()) else sim._nearest(sim.offence, op.aim, sim.holder))
		recv_marker.visible = to != null
		if to != null:
			recv_marker.position = to.pos + Vector3(0, 2.7, 0)
	elif dp.def_pick != null and not replay.playing:
		recv_marker.visible = true
		recv_marker.position = dp.def_pick.pos + Vector3(0, 2.7, 0)
	else:
		recv_marker.visible = false
	var br: Dictionary = sim.bk_ring
	catch_ring.visible = sim.practice == "breakaway" and not br.is_empty() and not replay.playing \
			and (sim.clock - float(br.t) < UltimateMatch.BK_RING_SHOW or sim.phase == UltimateMatch.Phase.GOAL)
	if catch_ring.visible:
		var cp: Vector3 = (br.by as PlayerState).pos
		catch_ring.position = Vector3(cp.x, 0.06, cp.z)
		catch_ring.material_override = catch_ring_mats[0 if br.clear else 1]
	if pad.wind_lock_note or pad2.wind_lock_note:
		pad.wind_lock_note = false
		pad2.wind_lock_note = false
		_wind_lock_note(false)
	play_hud.pad_on = pad_on
	play_hud.pad2 = pad2 if sim.two_players() else null
	play_hud.swap_pads = swap_pads
	play_hud.turn_label = (_turn_label(sim.tp_turn) + "'S THROW") if sim.tp_turns() else ""
	play_hud.aiming = op.aiming and pad_on and op.aim_set
	play_hud.keys = keys if keyboard else null
	play_hud.fkeys = fkeys
	play_hud.keys_advanced = keys_advanced
	play_hud.throw_panel = key_chart
	keys_note_left -= delta
	play_hud.keys_note = keys.note if keys_note_left > 0.0 else ""
	play_hud.throw_paused = throw_paused
	play_hud.tight = tight
	play_hud.aim = op.aim
	play_hud.throw_text = _throw_text()

func _material(c: Color, unshaded: bool = false) -> StandardMaterial3D:
	var m := StandardMaterial3D.new()
	m.albedo_color = c
	if unshaded:
		m.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	if c.a < 1.0:
		m.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	return m


func _box(size: Vector3, pos: Vector3, c: Color, unshaded: bool = false) -> MeshInstance3D:
	var b := MeshInstance3D.new()
	var mesh := BoxMesh.new()
	mesh.size = size
	b.mesh = mesh
	b.material_override = _material(c, unshaded)
	b.position = pos
	add_child(b)
	return b


func _apply_light() -> void:
	var l: Dictionary = LIGHTS[light]
	sun.rotation_degrees = Vector3(-l["sun"][0], l["sun"][1], 0)
	sun.light_color = l["colour"]
	sun.light_energy = l["energy"]
	sky_mat.sky_top_color = l["top"]
	sky_mat.sky_horizon_color = l["horizon"]
	env_res.ambient_light_energy = l["ambient"]


func _build_world() -> void:
	var env := WorldEnvironment.new()
	var e := Environment.new()
	e.background_mode = Environment.BG_SKY
	var sky := Sky.new()
	var sm := ProceduralSkyMaterial.new()
	sky_mat = sm
	sm.ground_horizon_color = Color(0.3, 0.45, 0.3)
	sm.ground_bottom_color = Color(0.14, 0.3, 0.15)
	sky.sky_material = sm
	e.sky = sky
	e.ambient_light_source = Environment.AMBIENT_SOURCE_SKY
	e.tonemap_mode = Environment.TONE_MAPPER_FILMIC
	env.environment = e
	env_res = e
	add_child(env)
	sun = DirectionalLight3D.new()
	sun.shadow_enabled = true
	sun.directional_shadow_max_distance = 220.0
	add_child(sun)
	_apply_light()
	camera = Camera3D.new()
	camera.fov = 42.0
	camera.far = 1400.0
	add_child(camera)
	camera.position = Vector3(0, 34, 52)
	camera.look_at(Vector3.ZERO)


func _build_field() -> void:
	_box(Vector3(900, 0.1, 900), Vector3(0, -0.06, 0), GRASS)
	paint.append(_box(Vector3(Field.LENGTH, 0.02, Field.WIDTH), Vector3(0, 0.0, 0), FIELD_GREEN))
	for s in [-1, 1]:
		paint.append(_box(Vector3(Field.ENDZONE, 0.025, Field.WIDTH), Vector3(s * (Field.GOAL_LINE + Field.ENDZONE / 2), 0.0, 0),
				Color(0.24, 0.52, 0.27)))
	var w := 0.12
	for z in [-Field.HALF_W, Field.HALF_W]:
		paint.append(_box(Vector3(Field.LENGTH + w, 0.04, w), Vector3(0, 0.01, z), LINE, true))
	for x in [-Field.HALF_L, -Field.GOAL_LINE, Field.GOAL_LINE, Field.HALF_L]:
		paint.append(_box(Vector3(w, 0.04, Field.WIDTH + w), Vector3(x, 0.01, 0), LINE, true))
	for s in [-1, 1]:
		var bx: float = s * (Field.GOAL_LINE - Field.BRICK)
		paint.append(_box(Vector3(1.0, 0.04, w), Vector3(bx, 0.01, 0), LINE, true))
		paint.append(_box(Vector3(w, 0.04, 1.0), Vector3(bx, 0.01, 0), LINE, true))
	for x in [-Field.HALF_L, -Field.GOAL_LINE, Field.GOAL_LINE, Field.HALF_L]:
		for z in [-Field.HALF_W, Field.HALF_W]:
			var c := MeshInstance3D.new()
			var cm := CylinderMesh.new()
			cm.top_radius = 0.03
			cm.bottom_radius = 0.15
			cm.height = 0.35
			c.mesh = cm
			c.material_override = _material(Color(1.0, 0.5, 0.1))
			c.position = Vector3(x, 0.17, z)
			add_child(c)

const PITCH_TAPE := Color(0.86, 0.86, 0.82)
func _draw_pitch() -> void:
	pitch_drawn = Field.pitch_n
	for n in pitch_nodes:
		(n as Node3D).queue_free()
	pitch_nodes = []
	if not Field.small_pitch():
		return
	var w := 0.1
	var l := Field.pitch_l
	var hw := Field.pitch_w
	var segs: Array = [[Vector3(-l, 0, -hw), Vector3(l, 0, -hw)], [Vector3(-l, 0, hw), Vector3(l, 0, hw)]]
	for x in [-l, -Field.pitch_goal, Field.pitch_goal, l]:
		segs.append([Vector3(x, 0, -hw), Vector3(x, 0, hw)])
	segs.append_array(Field.pitch_lines)
	for sg: Array in segs:
		var a: Vector3 = sg[0]
		var b: Vector3 = sg[1]
		var size := Vector3(absf(b.x - a.x) + w, 0.012, absf(b.z - a.z) + w)
		pitch_nodes.append(_box(size, (a + b) * 0.5 + Vector3(0, 0.008, 0), PITCH_TAPE, false))
	for x in [-l, -Field.pitch_goal, Field.pitch_goal, l]:
		for z in [-hw, hw]:
			var c := MeshInstance3D.new()
			var cm := CylinderMesh.new()
			cm.top_radius = 0.03
			cm.bottom_radius = 0.15
			cm.height = 0.35
			c.mesh = cm
			c.material_override = _material(Color(1.0, 0.5, 0.1))
			c.position = Vector3(x, 0.17, z)
			add_child(c)
			pitch_nodes.append(c)


func _build_windsocks() -> void:
	var pole_mat := _material(Color(0.85, 0.85, 0.85))
	var orange := _material(Color(1.0, 0.42, 0.08))
	var white := _material(Color(0.97, 0.97, 0.97))
	for x in [-Field.GOAL_LINE, 0.0, Field.GOAL_LINE]:
		for zs in [-1.0, 1.0]:
			var base := Vector3(x, 0, zs * (Field.HALF_W + SOCK_OFF))
			var pole := MeshInstance3D.new()
			var pm := CylinderMesh.new()
			pm.top_radius = 0.035
			pm.bottom_radius = 0.05
			pm.height = SOCK_POLE + 0.3
			pole.mesh = pm
			pole.material_override = pole_mat
			pole.position = base + Vector3(0, (SOCK_POLE + 0.3) * 0.5, 0)
			add_child(pole)
			var pivot := Node3D.new()
			pivot.position = base + Vector3(0, SOCK_POLE, 0)
			add_child(pivot)
			for k in 5:
				var band := MeshInstance3D.new()
				var bm := CylinderMesh.new()
				var r0 := lerpf(0.24, 0.1, k / 5.0)
				var r1 := lerpf(0.24, 0.1, (k + 1) / 5.0)
				bm.bottom_radius = r0
				bm.top_radius = r1
				bm.height = SOCK_LEN / 5.0
				bm.cap_top = false
				bm.cap_bottom = false
				band.mesh = bm
				band.material_override = orange if k % 2 == 0 else white
				band.rotation = Vector3(0, 0, -PI / 2)
				band.position = Vector3(SOCK_LEN / 5.0 * (k + 0.5), 0, 0)
				pivot.add_child(band)
			socks.append(pivot)

func _update_socks(_delta: float) -> void:
	var w := Vector3(sim.wind.x, 0, sim.wind.z)
	var sp := w.length()
	var yaw := atan2(-w.z, w.x) if sp > 0.05 else 0.0
	var droop := lerpf(deg_to_rad(82.0), deg_to_rad(4.0), clampf(sp / SOCK_FULL, 0.0, 1.0))
	for i in socks.size():
		var flutter := 0.06 * sin(sim.clock * 5.3 + i * 1.7) * clampf(sp / 3.0, 0.0, 1.0)
		(socks[i] as Node3D).basis = Basis(Vector3.UP, yaw + flutter) * Basis(Vector3.BACK, -droop + 0.5 * flutter)

func _recast() -> void:
	casts_drawn = sim.casts
	cast_rng.seed = sim.casts * 7919 + 17
	for t in 2:
		for i in UltimateMatch.PLAYERS:
			var p: PlayerState = sim.teams[t][i]
			if p.ethnicity == "":
				continue
			var old: Athlete = bodies[t][i]
			var b := Athlete.new()
			add_child(b)
			b.setup(Rosters.variant_for(p.ethnicity, cast_rng), KITS[t], p.number)
			b.set_body(p.height, p.lefty)
			b.position = old.position
			b.rotation = old.rotation
			bodies[t][i] = b
			old.queue_free()
			tags[t][i].text = str(p.number)

func _build_subs() -> void:
	for s in subs:
		(s as Node).queue_free()
	subs = []
	for t in 2:
		if sim.pickup:
			var bench := sim.pickup_bench(t)
			for j in bench.size():
				var s := Athlete.new()
				add_child(s)
				s.setup(bench[j].look, _pickup_kit(t, bench[j].style), 0)
				s.set_body(bench[j].height, bench[j].lefty)
				var x: float = (-16.0 if t == 0 else 9.0) + j * 1.6 + randf_range(-0.3, 0.3)
				s.position = Vector3(x, 0, Stadium.SIDE * (Field.HALF_W + 3.2 + randf_range(-0.4, 0.4)))
				s.rotation.y = (0.0 if Stadium.SIDE < 0.0 else PI) + randf_range(-0.4, 0.4)
				subs.append(s)
			continue
		var numbers := sim.bench_numbers(t)
		var n: int = Athlete.ROSTERS[t].size()
		for i in numbers.size():
			var s := Athlete.new()
			add_child(s)
			s.setup(Athlete.ROSTERS[t][(i + 3 * (1 - sim.line_on[t])) % n], KITS[t], int(numbers[i]))
			s.set_body(UltimateMatch.MATCH_HEIGHTS[1 - t][i % UltimateMatch.PLAYERS], false)
			var x: float = (-24.0 if t == 0 else 8.0) + i * 2.4 + randf_range(-0.4, 0.4)
			s.position = Vector3(x, 0, Stadium.SIDE * (Field.HALF_W + Stadium.TEAM_AREA + randf_range(-0.6, 0.9)))
			s.rotation.y = 0.0 if Stadium.SIDE < 0.0 else PI
			subs.append(s)


func _pickup_kit(t: int, style: int) -> Dictionary:
	var shirts: Array = LIGHT_SHIRTS if t == 0 else DARK_SHIRTS
	var shorts: Color = SHORTS[(style / 7) % SHORTS.size()]
	return {"jersey": shirts[style % shirts.size()], "shorts": shorts, "sleeves": shorts, "number": Color.BLACK,
			"outline": Color.BLACK}

func _redraw_players() -> void:
	pickup_drawn = sim.pickup_changes
	for t in 2:
		var n: int = Athlete.ROSTERS[t].size()
		for i in UltimateMatch.PLAYERS:
			var p: PlayerState = sim.teams[t][i]
			var variant: String = Athlete.ROSTERS[t][(i + 3 * sim.line_on[t]) % n]
			var kit: Dictionary = KITS[t]
			var number := p.number
			if sim.pickup and i >= sim.squad_on[t].size():
				continue
			if sim.pickup:
				var e: Dictionary = sim.squads[t][sim.squad_on[t][i]]
				variant = e.look
				kit = _pickup_kit(t, e.style)
				number = 0
			var key := "%s/%s/%d/%.3f/%s" % [variant, kit.jersey, number, p.height, p.lefty]
			if i < drawn_key[t].size() and drawn_key[t][i] == key:
				continue
			var old: Athlete = bodies[t][i]
			var b := Athlete.new()
			add_child(b)
			b.setup(variant, kit, number)
			b.set_body(p.height, p.lefty)
			b.position = old.position
			b.rotation = old.rotation
			bodies[t][i] = b
			old.queue_free()
			drawn_key[t][i] = key
			tags[t][i].text = "" if sim.pickup else str(p.number)
	lines_drawn = sim.line_on.duplicate()
	_build_subs()


func _build_players() -> void:
	_build_subs()
	for k in 2:
		var o := Athlete.new()
		add_child(o)
		o.setup(OBSERVER_VARIANTS[k], OBSERVER_KIT, 0)
		var st := PlayerState.new(-1, k, 0)
		st.speed = 5.0
		st.pos = Vector3(0, 0, (Field.HALF_W + OBSERVER_OFF) * (1.0 if k == 0 else -1.0))
		st.goal = st.pos
		observers.append([o, st])
	for t in 2:
		for i in UltimateMatch.PLAYERS:
			var p := Athlete.new()
			add_child(p)
			p.setup(Athlete.ROSTERS[t][i % Athlete.ROSTERS[t].size()], KITS[t], sim.teams[t][i].number)
			p.set_body(sim.teams[t][i].height, sim.teams[t][i].lefty)
			bodies[t].append(p)
			drawn_key[t].append("")
			var tag := Label3D.new()
			tag.text = str(sim.teams[t][i].number)
			tag.billboard = BaseMaterial3D.BILLBOARD_ENABLED
			tag.font_size = 72
			tag.outline_size = 12
			tag.pixel_size = 0.01
			tag.no_depth_test = true
			add_child(tag)
			tags[t].append(tag)
			var ring := MeshInstance3D.new()
			var tm := TorusMesh.new()
			tm.inner_radius = 0.62
			tm.outer_radius = 0.78
			ring.mesh = tm
			ring.scale = Vector3(1, 0.15, 1)
			ring.material_override = _material(Color.WHITE, true)
			ring.visible = false
			add_child(ring)
			rings[t].append(ring)
			var arrow := MeshInstance3D.new()
			arrow.mesh = ImmediateMesh.new()
			arrow.material_override = _material(ARROW_COLOUR, true)
			(arrow.material_override as StandardMaterial3D).cull_mode = BaseMaterial3D.CULL_DISABLED
			arrow.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
			arrow.visible = false
			add_child(arrow)
			arrows[t].append(arrow)
	_build_count_ring()
	disc_node = MeshInstance3D.new()
	disc_node.mesh = _disc_mesh()
	var dmat := _material(Color(0.98, 0.98, 0.95))
	dmat.cull_mode = BaseMaterial3D.CULL_DISABLED
	dmat.roughness = 0.45
	disc_node.material_override = dmat
	disc_node.scale = Vector3(DISC_FAR, DISC_FAR, DISC_FAR)
	add_child(disc_node)
	shadow = MeshInstance3D.new()
	var sh := CylinderMesh.new()
	sh.top_radius = 0.25
	sh.bottom_radius = 0.25
	sh.height = 0.01
	shadow.mesh = sh
	shadow.material_override = _material(Color(0, 0, 0, 0.35), true)
	add_child(shadow)
	target_marker = MeshInstance3D.new()
	var tmk := TorusMesh.new()
	tmk.inner_radius = 0.8
	tmk.outer_radius = 1.0
	target_marker.mesh = tmk
	target_marker.scale = Vector3(1, 0.1, 1)
	target_marker.material_override = _material(TARGET_COLOUR, true)
	target_marker.visible = false
	add_child(target_marker)
	for rr in [[1.5, 1.7, 0.7], [2.3, 2.45, 0.45]]:
		var ring := MeshInstance3D.new()
		var tm2 := TorusMesh.new()
		tm2.inner_radius = rr[0]
		tm2.outer_radius = rr[1]
		ring.mesh = tm2
		ring.material_override = _material(Color(0.3, 1.0, 0.4, rr[2]), true)
		target_marker.add_child(ring)
	recv_marker = MeshInstance3D.new()
	var cone := CylinderMesh.new()
	cone.top_radius = 0.35
	cone.bottom_radius = 0.0
	cone.height = 0.5
	recv_marker.mesh = cone
	recv_marker.material_override = _material(Color(1.0, 0.9, 0.2), true)
	recv_marker.visible = false
	add_child(recv_marker)
	catch_ring = MeshInstance3D.new()
	var cr := TorusMesh.new()
	cr.inner_radius = UltimateMatch.BK_CLEAR - 0.1
	cr.outer_radius = UltimateMatch.BK_CLEAR
	catch_ring.mesh = cr
	catch_ring.scale = Vector3(1, 0.15, 1)
	catch_ring_mats = [_material(Color(0.2, 0.95, 0.3), true), _material(Color(1.0, 0.2, 0.15), true)]
	catch_ring.visible = false
	add_child(catch_ring)


func _build_hud() -> void:
	var layer := CanvasLayer.new()
	add_child(layer)
	hud = Label.new()
	hud.position = Vector2(20, 14)
	hud.add_theme_font_size_override("font_size", 26)
	hud.add_theme_color_override("font_outline_color", Color.BLACK)
	hud.add_theme_constant_override("outline_size", 6)
	layer.add_child(hud)
	log_label = Label.new()
	log_label.position = Vector2(20, 156)
	log_label.add_theme_font_size_override("font_size", 17)
	log_label.add_theme_color_override("font_outline_color", Color.BLACK)
	log_label.add_theme_constant_override("outline_size", 5)
	layer.add_child(log_label)
	help = Label.new()
	help.anchor_top = 1.0
	help.anchor_bottom = 1.0
	help.position = Vector2(20, -30)
	help.add_theme_font_size_override("font_size", 14)
	help.add_theme_color_override("font_outline_color", Color.BLACK)
	help.add_theme_constant_override("outline_size", 4)
	help.text = HELP_HINT
	layer.add_child(help)
	help_box = CommandSheet.new()
	help_box.pad = pad
	help_box.visible = false
	var top := CanvasLayer.new()
	top.layer = 50
	add_child(top)
	top.add_child(help_box)
	card = Label.new()
	card.anchor_left = 1.0
	card.anchor_right = 1.0
	card.position = Vector2(-430, 14)
	card.add_theme_font_size_override("font_size", 18)
	card.add_theme_color_override("font_outline_color", Color.BLACK)
	card.add_theme_constant_override("outline_size", 5)
	layer.add_child(card)
	play_hud = PlayHud.new()
	play_hud.sim = sim
	play_hud.pad = pad
	play_hud.replay = replay
	layer.add_child(play_hud)
	analysis = AnalysisScreen.new()
	ttb_table = TtbTable.new()
	ttb_table.sim = sim
	ttb_table.pad = pad
	ttb_table.visible = false
	layer.add_child(ttb_table)
	var hint_layer := CanvasLayer.new()
	hint_layer.layer = 30
	add_child(hint_layer)
	hint_layer.add_child(analysis)
	lobby = LobbyScreen.new()
	lobby.visible = false
	hint_layer.add_child(lobby)
	last_game_screen = LastGameScreen.new()
	last_game_screen.visible = false
	hint_layer.add_child(last_game_screen)
	_load_last_game()
	menu = GameMenu.new()
	menu.visible = false
	layer.add_child(menu)
	pad_test = PadTest.new()
	pad_test.visible = false
	layer.add_child(pad_test)
	pad_home = layer

func _update_drill() -> void:
	var on := sim.practice == "throw"
	if basket_node == null:
		basket_node = Node3D.new()
		add_child(basket_node)
		var metal := _material(Color(0.75, 0.77, 0.8))
		var band := _material(Color(1.0, 0.55, 0.1))
		var parts := [[0.03, 0.03, 1.5, 0.75, metal], [0.3, 0.27, 0.22, UltimateMatch.BASKET_LOW, metal],
				[0.27, 0.27, 0.05, UltimateMatch.BASKET_TOP + 0.05, band]]
		for pr in parts:
			var m := MeshInstance3D.new()
			var cm := CylinderMesh.new()
			cm.top_radius = pr[0]
			cm.bottom_radius = pr[1]
			cm.height = pr[2]
			m.mesh = cm
			m.material_override = pr[4]
			m.position = Vector3(0, pr[3], 0)
			basket_node.add_child(m)
		for i in 12:
			var c := MeshInstance3D.new()
			var cm2 := CylinderMesh.new()
			cm2.top_radius = 0.008
			cm2.bottom_radius = 0.008
			cm2.height = UltimateMatch.BASKET_TOP - UltimateMatch.BASKET_LOW - 0.1
			c.mesh = cm2
			c.material_override = metal
			var a := TAU * i / 12.0
			c.position = Vector3(cos(a) * 0.2, (UltimateMatch.BASKET_TOP + UltimateMatch.BASKET_LOW) * 0.5 + 0.05, sin(a) * 0.2)
			basket_node.add_child(c)
	basket_node.visible = on and sim.tp_basket()
	basket_node.position = sim.basket
	while wall_nodes.size() < sim.walls.size():
		var w := MeshInstance3D.new()
		w.mesh = BoxMesh.new()
		if _glass_mat == null:
			_glass_mat = _material(Color(0.6, 0.85, 1.0, 0.28), true)
			_glass_mat.cull_mode = BaseMaterial3D.CULL_DISABLED
			_post_mat = _material(Color(0.8, 0.95, 1.0))
		w.material_override = _glass_mat
		var edge := MeshInstance3D.new()
		edge.name = "edge"
		w.add_child(edge)
		var low := MeshInstance3D.new()
		low.name = "low"
		w.add_child(low)
		add_child(w)
		wall_nodes.append(w)
	for i in wall_nodes.size():
		var node: MeshInstance3D = wall_nodes[i]
		node.visible = on and i < sim.walls.size()
		if not node.visible:
			continue
		var wd: Dictionary = sim.walls[i]
		(node.mesh as BoxMesh).size = wd.size
		node.position = wd.c
		node.rotation = Vector3(0, wd.yaw, 0)
		var post: bool = wd.get("post", false)
		node.material_override = _post_mat if post else _glass_mat
		node.get_node("edge").visible = not post
		if post:
			node.get_node("low").visible = false
			continue
		var edge: MeshInstance3D = node.get_node("edge")
		if edge.mesh == null or (edge.mesh as BoxMesh).size.y != 0.06:
			var em := BoxMesh.new()
			em.size = Vector3(wd.size.x + 0.04, 0.06, wd.size.z + 0.04)
			edge.mesh = em
			edge.material_override = _material(Color(0.8, 0.95, 1.0), true)
		(edge.mesh as BoxMesh).size = Vector3(wd.size.x + 0.04, 0.06, wd.size.z + 0.04)
		edge.position = Vector3(0, wd.size.y * 0.5, 0)
		var low: MeshInstance3D = node.get_node("low")
		low.visible = wd.c.y - wd.size.y * 0.5 > 0.05
		if low.visible:
			if low.mesh == null:
				low.mesh = BoxMesh.new()
				low.material_override = edge.material_override
			(low.mesh as BoxMesh).size = Vector3(wd.size.x + 0.04, 0.06, wd.size.z + 0.04)
			low.position = Vector3(0, -wd.size.y * 0.5, 0)


var _gripping: Athlete


func _update_players(delta: float) -> void:
	if sim.windups != windups_drawn and sim.windup_by != null:
		var at := sim.pending.state.pos if sim.pending != null and sim.pending.state != null else Vector3.INF
		var hk := sim.pending != null and sim.pending.huck
		var hd := sim.pending.state.vel if sim.pending != null and sim.pending.state != null else Vector3.ZERO
		if at == Vector3.INF and sim.phase == UltimateMatch.Phase.LINE_UP:
			hd = sim.pull_heading()
			at = ThrowSolver.release_point(sim.windup_by.pos, hd, sim.windup_kind)
		var wb: Athlete = bodies[sim.windup_by.team][sim.windup_by.idx]
		var vk := sim.windup_kind
		if vk == "forehand" and sim.pending != null and sim.pending.bounce > 0.0 and not hk:
			vk = "forehand_bounce"
		wb.start_throw(vk, _release_in(), at, hk, hd, sim.windup_by.pos, false, Athlete.step_out_forehand(sim))
		var pw := sim.pending != null and sim.pending.power
		wb.grip.grip = ("fist" if sim.windup_kind == "backhand" else "fingers") if pw else ""
		_gripping = wb if pw else null
	if _gripping != null and sim.pending == null and sim.windup_left <= 0.0 and sim.phase != UltimateMatch.Phase.HOLD:
		_gripping.grip.grip = ""
		_gripping = null
	windups_drawn = sim.windups
	if sim.phase == UltimateMatch.Phase.LINE_UP and not sim.pull_aiming and not sim.pull_stands() \
			and sim.phase_time >= UltimateMatch.PULL_AT - sim.pull_windup() - UltimateMatch.PULL_TAPS_T \
			and taps_drawn != int(sim.stats.pulls) and sim.windup_by == null and not replay.playing:
		taps_drawn = int(sim.stats.pulls)
		var pp: PlayerState = sim.teams[sim.pulling_team()][3]
		var hb: Athlete = bodies[pp.team][pp.idx]
		if hb.clips()["clips"].has("pull_taps"):
			hb.start_throw("pull_taps", 0.0)
	if sim.phase == UltimateMatch.Phase.LINE_UP and sim.windup_by != null:
		var pb: Athlete = bodies[sim.windup_by.team][sim.windup_by.idx]
		if pb.hand_reach.aim != Vector3.INF:
			pb.hand_reach.aim = ThrowSolver.release_point(sim.windup_by.pos, sim.pull_heading(), sim.windup_kind)
	if sim.fakes != fakes_drawn and sim.holder != null:
		(bodies[sim.holder.team][sim.holder.idx] as Athlete).start_fake(sim.fake_throw_kind, UltimateMatch.FAKE_TIME,
				sim.fake_release, sim.fake_heading, UltimateMatch.FAKE_STOP, sim.holder.pos)
	fakes_drawn = sim.fakes
	if sim.bites != bites_drawn and sim.bite_by != null and sim.bitten == "lunge":
		(bodies[sim.bite_by.team][sim.bite_by.idx] as Athlete).start_catch(0.25, 0.8)
	bites_drawn = sim.bites
	if sim.layouts != layouts_drawn and sim.layout_by != null:
		var to := sim.layout_aim if sim.layout_aim_n == sim.layouts else sim.disc.pos
		(bodies[sim.layout_by.team][sim.layout_by.idx] as Athlete).dive_toward(to, LAYOUT_LEAD)
	layouts_drawn = sim.layouts
	var cl := Athlete.catch_lead(sim)
	var catch_key: int = sim.stats.throws * 2 + (1 if sim.phase == UltimateMatch.Phase.PULL else 0)
	if cl >= 0.0 and catch_drawn != catch_key:
		catch_drawn = catch_key
		var rc: PlayerState = sim.receiver
		var near := sim._nearest(1 - rc.team, rc.pos, null)
		var easy := sim.phase == UltimateMatch.Phase.PULL or near == null or near.pos.distance_to(rc.pos) > EASY_ALONE
		(bodies[rc.team][rc.idx] as Athlete).start_catch(cl, Athlete.catch_height(sim, cl), easy)
	if sim.interceptions != interceptions_drawn and sim.holder != null:
		(bodies[sim.holder.team][sim.holder.idx] as Athlete).start_catch(0.0, sim.disc.pos.y)
	interceptions_drawn = sim.interceptions
	if sim.jumps != jumps_drawn and sim.jump_by != null:
		(bodies[sim.jump_by.team][sim.jump_by.idx] as Athlete).start_catch(0.0, maxf(sim.disc.pos.y, 2.0))
	jumps_drawn = sim.jumps
	if sim.leaps != leaps_drawn and sim.air_by != null:
		(bodies[sim.air_by.team][sim.air_by.idx] as Athlete).start_catch(sim.leap_lead, sim.leap_catch_y)
	leaps_drawn = sim.leaps
	for ob in observers:
		var st: PlayerState = ob[1]
		var level := clampf(sim.disc.pos.x, -Field.HALF_L + 4.0, Field.HALF_L - 4.0)
		if absf(level - st.pos.x) > 3.0:
			st.goal = Vector3(level, 0, st.pos.z)
		st.move(delta)
		(ob[0] as Athlete).update_from(st, sim.disc.pos, delta)
	if intro != null and not sim.pickup:
		for k in mini(intro.bench.size(), subs.size()):
			(subs[k] as Athlete).update_from(intro.bench[k], sim.disc.pos, delta)
	for t in 2:
		for i in UltimateMatch.PLAYERS:
			var p: PlayerState = sim.teams[t][i]
			var b: Athlete = bodies[t][i]
			var look := sim.disc.pos
			if p == sim.holder:
				look = p.pos + Vector3(sim.dir[t] * 10.0, 0, 0)
			b.visible = not p.benched and not (sim.practice == "walk_def" and p == sim.human and head_mode()
					and not replay.playing)
			var whole := sim.practice == "walk_def" and p == sim.human
			b.face_dir = Vector3(p.gaze.x, 0, p.gaze.z) if whole and p.gaze.length() > 0.1 else Vector3.ZERO
			b.mark_pose = String(sim.mark_pose[t]) if p.role == "mark" else ""
			tags[t][i].visible = show_numbers and not p.benched
			if p.benched:
				rings[t][i].visible = false
				continue
			if p == sim.holder and sim.phase == UltimateMatch.Phase.HOLD:
				if sim.pivot.length() > 0.05:
					look = p.pos + sim.pivot.normalized() * 10.0
				b.update_from(p, look, delta, sim.pivot * PIVOT_STEP, maxf(HOLD_CROUCH, sim.pivot.length()))
			else:
				var low := PLANT_CROUCH if sim.planting(p) else 0.0
				if intro != null and intro.frozen and p.team != sim.offence and intro.after > 0.6 and p.vel.length() < 0.5:
					low = 1.0
				b.update_from(p, look, delta, Vector3.ZERO, low)
			if p == sim.air_by:
				b.position.y = UltimateMatch.leap_lift(sim.air_left)
			elif p.air > 0.0:
				var fj := clampf(p.air / UltimateMatch.JUMP_AIR, 0.0, 1.0)
				b.position.y = p.jump_h * 4.0 * fj * (1.0 - fj)
			tags[t][i].position = p.pos + Vector3(0, 2.3, 0)
			tags[t][i].visible = show_numbers and not p.benched
			if b.head_look != null:
				b.head_look.target = sim.disc.pos
				b.head_look.looking = p != sim.holder and sim.knows_up(p) and sim.phase in [UltimateMatch.Phase.HOLD,
						UltimateMatch.Phase.FLIGHT, UltimateMatch.Phase.PULL, UltimateMatch.Phase.PICKUP]
				if p != sim.holder and p.gaze.length() > 0.1 and sim.phase in [UltimateMatch.Phase.HOLD,
						UltimateMatch.Phase.FLIGHT, UltimateMatch.Phase.PULL, UltimateMatch.Phase.PICKUP]:
					b.head_look.target = p.pos + p.gaze * 10.0 + Vector3(0, p.height - 0.1, 0)
					b.head_look.looking = true
				if whole:
					b.head_look.looking = false
			var am: MeshInstance3D = arrows[t][i]
			var dest: Variant = sim.open_cut_dest(p) if sim.is_human(t) and sim.offence == t \
					and sim.phase == UltimateMatch.Phase.HOLD and not replay.playing else null
			am.visible = dest != null and intro == null and demo == null
			if dest != null:
				_draw_arrow(am.mesh as ImmediateMesh, p.pos, dest)
			var ring: MeshInstance3D = rings[t][i]
			var colour := Color.TRANSPARENT
			if p == sim.holder:
				colour = Color(1, 0.9, 0.2).lerp(Color(1.0, 0.2, 0.15), clampf(sim.stall / 10.0, 0.0, 1.0))
			elif p == sim.receiver:
				colour = Color(0.3, 1.0, 0.9)
			elif p == sim.human or sim._is_seat(p):
				colour = Color(1, 1, 1)
			ring.visible = colour.a > 0.0 and intro == null and demo == null
			if ring.visible:
				ring.position = p.pos + Vector3(0, 0.04, 0)
				(ring.material_override as StandardMaterial3D).albedo_color = colour

func _draw_arrow(im: ImmediateMesh, a: Vector3, b: Vector3) -> void:
	im.clear_surfaces()
	var f := Vector3(b.x - a.x, 0, b.z - a.z)
	var n := f.length()
	if n < 1.5:
		return
	f /= n
	if n > ARROW_MAX:
		b = a + f * ARROW_MAX
		n = ARROW_MAX
	var side := f.cross(Vector3.UP)
	var y := Vector3(0, 0.07, 0)
	var s0 := Vector3(a.x, 0, a.z) + f * 0.9 + y
	var head := minf(1.2, n * 0.4)
	var s1 := Vector3(b.x, 0, b.z) - f * head + y
	var tip := Vector3(b.x, 0, b.z) + y
	var w := 0.12
	var hw := 0.55
	im.surface_begin(Mesh.PRIMITIVE_TRIANGLES)
	for v: Vector3 in [s0 - side * w, s0 + side * w, s1 + side * w, s0 - side * w, s1 + side * w, s1 - side * w,
			s1 - side * hw, s1 + side * hw, tip]:
		im.surface_set_normal(Vector3.UP)
		im.surface_add_vertex(v)
	im.surface_end()

var _tc_body: Athlete
var _tc_heading := Vector3.FORWARD
var _tc_seen := 0
var _tc_n := 0
var _tc_frames := -1
var _pt_hold := 0.0
var _pt_i := 0


var _disc_tick_from := Vector3.ZERO
var _disc_tick_flying := false
var _disc_tick_t := 0.0
var _tr_body: Athlete
var _tr_hd := Vector3.FORWARD
var _tr_o := Vector3.ZERO
var _tr_after := 0


func _throw_trace() -> void:
	var want := OS.get_environment("ULT_THROW_TRACE")
	if want == "":
		return
	if sim.phase == UltimateMatch.Phase.FLIGHT and _tr_body != null and _tr_after < 45:
		_tr_after += 1
		var wf: Vector3 = _tr_body.hands_final[0]
		print("AFTER n=%d wr=%.3f wr_right=%.3f wr_h=%.3f disc=%.3f disc_right=%.3f disc_h=%.3f" % [_tr_after, (wf - _tr_o).dot(_tr_hd),
				(wf - _tr_o).dot(_tr_hd.cross(Vector3.UP)), wf.y, (disc_node.position - _tr_o).dot(_tr_hd),
				(disc_node.position - _tr_o).dot(_tr_hd.cross(Vector3.UP)), disc_node.position.y])
		return
	if sim.phase != UltimateMatch.Phase.HOLD or sim.windup_by == null or sim.windup_kind != want \
			or sim.pending == null or sim.pending.state == null:
		return
	_tr_after = 0
	var b: Athlete = bodies[sim.windup_by.team][sim.windup_by.idx]
	var v: Vector3 = sim.pending.state.vel
	var hd := Vector3(v.x, 0, v.z).normalized()
	var sh: Vector3 = b.arm_final[0]
	var el: Vector3 = b.arm_final[1]
	var wr: Vector3 = b.hands_final[0]
	var o: Vector3 = sim.windup_by.pos
	_tr_body = b
	_tr_hd = hd
	_tr_o = o
	var along := func(p: Vector3) -> float: return (p - o).dot(hd)
	var mi: Vector3 = b.hand_reach.last_miss
	var rt := hd.cross(Vector3.UP)
	print("TR2 left=%.3f wr_right=%.3f disc_right=%.3f rel_right=%.3f disc_h=%.3f rel_h=%.3f" % [sim.windup_left, (wr - o).dot(rt), (b.disc_held - o).dot(rt),
			(sim.pending.state.pos - o).dot(rt), b.disc_held.y, sim.pending.state.pos.y])
	print("TRACE left=%.3f sh=%.2f el=%.2f wr=%.2f disc=%.2f rel=%.2f wr_h=%.2f straight=%.2f w=%.2f miss_along=%.3f miss_right=%.3f miss_up=%.3f clip=%s" % [sim.windup_left,
			along.call(sh), along.call(el), along.call(wr), along.call(b.disc_held),
			along.call(sim.pending.state.pos), wr.y, sh.distance_to(wr) / (sh.distance_to(el) + el.distance_to(wr)),
			b.hand_reach.weight(), mi.dot(hd), mi.dot(hd.cross(Vector3.UP)), mi.y, b.throwing])


func _throw_shots() -> void:
	_throw_trace()
	var auto := OS.get_environment("ULT_PRACTICE_THROWS")
	if auto != "" and sim.practice == "throw" and sim.phase == UltimateMatch.Phase.HOLD and sim.holder != null:
		_pt_hold += get_process_delta_time()
		if _pt_hold > 1.5 and sim.windup_by == null:
			var ks := auto.split(",")
			var k: String = ks[_pt_i % ks.size()]
			var low := k.begins_with("low_")
			if sim.user_throw_opts(sim.basket, k.trim_prefix("low_"), {"low": low}):
				_pt_i += 1
				_pt_hold = 0.0
	else:
		_pt_hold = 0.0
	var spec := OS.get_environment("ULT_THROW_SHOTS").split(":")
	if spec.size() < 2:
		return
	var most := int(spec[2]) if spec.size() > 2 else 3
	if sim.windups != _tc_seen:
		_tc_seen = sim.windups
		if sim.windup_by != null and sim.windup_kind == spec[1] and _tc_n < most and _tc_frames < 0:
			_tc_n += 1
			_tc_frames = 0
			_tc_body = bodies[sim.windup_by.team][sim.windup_by.idx]
			var v: Vector3 = sim.pending.state.vel if sim.pending != null and sim.pending.state != null else Vector3(sim.dir[sim.windup_by.team], 0, 0)
			_tc_heading = Vector3(v.x, 0, v.z).normalized()
	var span := int(spec[3]) if spec.size() > 3 else 66
	var every := int(spec[4]) if spec.size() > 4 else 2
	if _tc_frames >= 0:
		if _tc_frames % every == 0:
			get_viewport().get_texture().get_image().save_png("%s/%s%d_%03d.png" % [spec[0], spec[1], _tc_n, _tc_frames])
		_tc_frames += 1
		if _tc_frames > span:
			_tc_frames = -1
			_tc_body = null
			if _tc_n >= most:
				print("throw shots done")
				_quit()

func _release_log() -> void:
	if OS.get_environment("ULT_RELEASE_LOG") == "":
		return
	if sim.phase == UltimateMatch.Phase.HOLD and sim.holder != null:
		_rl_thrower = sim.holder
	var ph := int(sim.phase)
	if ph == UltimateMatch.Phase.FLIGHT and _rl_phase == UltimateMatch.Phase.HOLD and _rl_thrower != null and sim.release != null:
		var b: Athlete = bodies[_rl_thrower.team][_rl_thrower.idx]
		var hand: Vector3 = b.hands_final[0]
		print("REL %s kind=%s rel=%s wrist=%s disc_held_miss=%.3f wrist_back=%.2f h=%.2f lefty=%s w=%.2f" % [b.name,
				sim.release.kind, sim.release.state.pos, hand, b.disc_held.distance_to(sim.release.state.pos),
				hand.distance_to(sim.release.state.pos), _rl_thrower.height, _rl_thrower.lefty, b.hand_reach.weight()])
		_rl_n += 1
		var want := int(OS.get_environment("ULT_SHOT_REL"))
		if want > 0 and _rl_n == want and shot_path != "":
			get_viewport().get_texture().get_image().save_png(shot_path)
			print("screenshot ", shot_path)
	_rl_phase = ph
	var fd := OS.get_environment("ULT_FAKE_SHOTS")
	if fd != "":
		if sim.fakes != _fk_seen:
			_fk_seen = sim.fakes
			_fk_frames = 0
			_fk_n += 1
		if _fk_n > 0 and _fk_n <= 3 and _fk_frames <= 27:
			if _fk_frames % 3 == 0:
				get_viewport().get_texture().get_image().save_png("%s/fake%d_%02d.png" % [fd, _fk_n, _fk_frames])
			_fk_frames += 1
	var bd := OS.get_environment("ULT_BITE_SHOTS")
	if bd != "":
		if int(sim.clock) / 30 != _bt_tick:
			_bt_tick = int(sim.clock) / 30
			printerr("BITES t %.0f fakes %d bites %d throws %d" % [sim.clock, sim.fakes, sim.bites, sim.stats.throws])
		if sim.bites != _bt_seen:
			_bt_seen = sim.bites
			_bt_frames = 0
			_bt_n += 1
		if _bt_n > 0 and _bt_n <= 4 and _bt_frames <= 72:
			if _bt_frames % 4 == 0:
				get_viewport().get_texture().get_image().save_png("%s/bite%d_%s_%02d.png" % [bd, _bt_n, sim.bitten, _bt_frames])
			_bt_frames += 1


var _bt_seen := 0
var _bt_frames := 0
var _bt_n := 0
var _bt_tick := -1

func _release_in() -> float:
	if sim.phase == UltimateMatch.Phase.LINE_UP:
		return maxf(0.0, UltimateMatch.PULL_AT - sim.phase_time)
	return sim.windup_left

const DISC_PROFILE := [[0.0, 0.0050], [0.04, 0.0048], [0.08, 0.0040], [0.105, 0.0028], [0.120, 0.0012],
		[0.128, -0.0008], [0.1330, -0.0035], [0.1360, -0.0075], [0.1370, -0.0120], [0.1365, -0.0175],
		[0.1350, -0.0225], [0.1325, -0.0258], [0.1290, -0.0272], [0.1255, -0.0262], [0.1235, -0.0230],
		[0.1228, -0.0160], [0.1222, -0.0090], [0.1200, -0.0040], [0.1150, -0.0010], [0.0900, 0.0012],
		[0.0500, 0.0024], [0.0, 0.0028]]
const DISC_SEGMENTS := 72
const DISC_FAR := 1.6
const DISC_NEAR := [6.0, 25.0]


func _disc_mesh() -> ArrayMesh:
	var prof: Array = DISC_PROFILE
	var nrm: Array = []
	for j in prof.size():
		var a: Array = prof[maxi(j - 1, 0)]
		var b: Array = prof[mini(j + 1, prof.size() - 1)]
		var t := Vector2(b[0] - a[0], b[1] - a[1]).normalized()
		nrm.append(Vector2(-t.y, t.x))
	var st := SurfaceTool.new()
	st.begin(Mesh.PRIMITIVE_TRIANGLES)
	for i in DISC_SEGMENTS:
		var a0 := TAU * i / DISC_SEGMENTS
		var a1 := TAU * (i + 1) / DISC_SEGMENTS
		for j in prof.size() - 1:
			var quad := [[a0, j], [a1, j + 1], [a1, j], [a0, j], [a0, j + 1], [a1, j + 1]]
			for v: Array in quad:
				var ang: float = v[0]
				var pr: Array = prof[v[1]]
				var nn: Vector2 = nrm[v[1]]
				var c := cos(ang)
				var sn := sin(ang)
				st.set_normal(Vector3(nn.x * c, nn.y, nn.x * sn).normalized())
				st.add_vertex(Vector3(float(pr[0]) * c, float(pr[1]), float(pr[0]) * sn))
	return st.commit()


var _disc_follower: Athlete


func _update_disc() -> void:
	var s := sim.disc
	disc_node.position = s.pos
	if _disc_tick_flying and not replay.playing and sim.phase in [UltimateMatch.Phase.FLIGHT, UltimateMatch.Phase.PULL]:
		disc_node.position = _disc_tick_from.lerp(s.pos, clampf(_disc_tick_t / UltimateMatch.DT, 0.0, 1.0))
	var follow: Athlete = null
	if sim.holder != null and sim.phase in [UltimateMatch.Phase.HOLD, UltimateMatch.Phase.PICKUP, UltimateMatch.Phase.GOAL]:
		follow = bodies[sim.holder.team][sim.holder.idx] as Athlete
		disc_node.position = follow.hand_position()
	elif sim.phase == UltimateMatch.Phase.LINE_UP:
		follow = bodies[sim.pulling_team()][3] as Athlete
		disc_node.position = follow.hand_position()
	elif sim.phase == UltimateMatch.Phase.DEAD and sim.d_take() != null:
		follow = bodies[sim.d_take().team][sim.d_take().idx] as Athlete
		disc_node.position = follow.hand_position()
	if follow != _disc_follower:
		if _disc_follower != null and is_instance_valid(_disc_follower):
			_disc_follower.disc_follow = null
		_disc_follower = follow
	if follow != null and not follow.is_lefty_throwing():
		follow.disc_follow = disc_node
	elif follow != null:
		follow.disc_follow = null
	var n := s.normal if sim.phase in [UltimateMatch.Phase.FLIGHT, UltimateMatch.Phase.PULL] else Vector3.UP
	if sim.phase == UltimateMatch.Phase.HOLD and sim.holder != null and sim.pending != null and sim.pending.state != null:
		var hr: HandReach = (bodies[sim.holder.team][sim.holder.idx] as Athlete).hand_reach
		var hw := maxf(hr.weight(), hr.snap())
		n = Vector3.UP.slerp(sim.pending.state.normal.normalized(), hw)
	var axis := Vector3.UP.cross(n)
	var k := lerpf(1.0, DISC_FAR, smoothstep(DISC_NEAR[0], DISC_NEAR[1], camera.global_position.distance_to(disc_node.position)))
	if axis.length() > 1e-4:
		disc_node.basis = Basis(axis.normalized(), Vector3.UP.angle_to(n)).scaled(Vector3.ONE * k)
	else:
		disc_node.basis = (Basis.IDENTITY if n.y > 0 else Basis(Vector3.RIGHT, PI)).scaled(Vector3.ONE * k)
	shadow.position = Vector3(s.pos.x, 0.02, s.pos.z)
	if sim.phase != UltimateMatch.Phase.FLIGHT and not (play_hud.aiming and play_hud.pad_on) and not (sim.pull_aiming and sim.pull_self):
		target_marker.visible = false


var _cam_phase := -1


func _update_camera(delta: float) -> void:
	if replay.playing and replay.angle < Replay.ANGLES.size():
		_replay_camera(delta)
		return
	if vista:
		camera.fov = 50.0
		camera.position = Vector3(-30.0, 6.0, Field.HALF_W + 9.0)
		camera.look_at(Vector3(-60.0, 18.0, -300.0))
		var vs := OS.get_environment("ULT_VISTA").split_floats(",")
		if vs.size() >= 6:
			camera.position = Vector3(vs[0], vs[1], vs[2])
			camera.look_at(Vector3(vs[3], vs[4], vs[5]))
			if vs.size() >= 7:
				camera.fov = vs[6]
		return
	if _tc_body != null and OS.get_environment("ULT_THROW_CAM") != "":
		var hd := _tc_heading
		var rt := hd.cross(Vector3.UP)
		var at := _tc_body.global_position + Vector3(0, 0.95, 0)
		camera.fov = 38.0
		match OS.get_environment("ULT_THROW_CAM"):
			"front":
				camera.position = at + hd * 4.2 - rt * 2.4 + Vector3(0, 0.15, 0)
			"side":
				camera.position = at - rt * 4.6 + Vector3(0, 0.1, 0)
			_:
				camera.position = at - hd * 4.6 - rt * 0.9 + Vector3(0, 0.45, 0)
		camera.look_at(at)
		return
	if hand_cam and sim.holder != null:
		var hb: Athlete = bodies[sim.holder.team][sim.holder.idx]
		var fwd := Vector3(sim.dir[sim.offence], 0, 0)
		var side := fwd.cross(Vector3.UP) * float(OS.get_environment("ULT_HAND_SIDE") if OS.get_environment("ULT_HAND_SIDE") != "" else "1")
		camera.fov = 40.0
		camera.position = hb.global_position + side * 3.2 + fwd * 1.2 + Vector3(0, 1.4, 0)
		camera.look_at(hb.global_position + Vector3(0, 1.05, 0))
		return
	if intro != null:
		_intro_camera(delta)
		return
	if demo != null:
		_demo_camera(delta)
		return
	_key_cams()
	var k := clampf(delta * 1.8, 0.0, 1.0)
	var disc_g := Vector3(sim.disc.pos.x, 0, sim.disc.pos.z)
	var snap := sim.phase == UltimateMatch.Phase.LINE_UP and _cam_phase != UltimateMatch.Phase.LINE_UP
	_cam_phase = sim.phase
	if snap:
		k = 1.0
	if tight:
		_frame_above(clampf(delta * 3.0, 0.0, 1.0), TIGHT_R)
		return
	match CAMERAS[cam_mode]:
		"thrower":
			var dt := _attack_dir()
			var who := sim.holder.pos if sim.holder != null else disc_g
			camera.fov = 55.0
			cam_focus = cam_focus.lerp(Vector3(who.x, 0, who.z), 1.0 if snap else clampf(delta * 2.2, 0.0, 1.0))
			var want := _thrower_zoom_for(cam_focus, dt) if sim.holder != null or snap else thrower_zoom
			thrower_zoom = want if snap else lerpf(thrower_zoom, want, clampf(delta * THROWER_ZOOM_EASE, 0.0, 1.0))
			cam_pos = cam_pos.lerp(_thrower_cam_spot(cam_focus, dt, thrower_zoom), k)
			camera.position = cam_pos
			camera.look_at(cam_focus + Vector3(dt * THROWER_LOOK, 0, -cam_focus.z * 0.15))
		"above":
			_frame_above(k)
		"end":
			_end_camera(delta, snap)
		"head":
			_head_camera(camera, maxi(sim.human_team, 0), delta)
		"player":
			_head_camera(camera, maxi(sim.human_team, 0), delta, true)
		"turn":
			_turn_camera(delta, snap)
		"upfield":
			var ht: int = sim.human_team if sim.human_team >= 0 else sim.offence
			var d := float(sim.dir[ht])
			var play := Vector3(sim.holder.pos.x, 0, sim.holder.pos.z) if sim.holder != null else disc_g
			cam_focus = play if snap else cam_focus.lerp(play, clampf(delta * 2.0, 0.0, 1.0))
			var spread := 0.0
			if sim.human != null and not sim.human.benched:
				spread = Vector3(sim.human.pos.x - cam_focus.x, 0, sim.human.pos.z - cam_focus.z).length()
			if sim.holder != null and sim.offence == ht:
				for q: PlayerState in sim.teams[ht]:
					if q != sim.holder and not q.benched and (q.pos.x - sim.holder.pos.x) * d < 0.0:
						spread = maxf(spread, Vector3(q.pos.x - cam_focus.x, 0, q.pos.z - cam_focus.z).length())
			var want := clampf(UP_BACK[0] + spread * UP_SPREAD, UP_BACK[0], UP_BACK[1])
			up_back = want if snap else lerpf(up_back, want, clampf(delta * UP_EASE, 0.0, 1.0))
			camera.fov = 55.0
			cam_pos = cam_focus + Vector3(-d * up_back, up_back * UP_RISE, 0)
			camera.position = cam_pos
			camera.look_at(cam_focus + Vector3(d * up_back * UP_AHEAD, 0, 0))
		"behind":
			var d := _attack_dir()
			camera.fov = 42.0
			cam_focus = cam_focus.lerp(disc_g, k)
			cam_pos = cam_pos.lerp(cam_focus + Vector3(-d * 10.0, 5.0, 2.5), k)
			camera.position = cam_pos
			camera.look_at(cam_focus + Vector3(d * 12.0, 0.8, 0))
		"tower":
			camera.fov = 40.0
			cam_focus = cam_focus.lerp(Vector3(clampf(disc_g.x, -32.0, 32.0), 0, clampf(disc_g.z * 0.3, -4.0, 4.0)), k)
			cam_pos = Vector3(cam_focus.x, 18.0, Field.HALF_W + 18.0)
			camera.position = cam_pos
			camera.look_at(cam_focus + Vector3(0, 0, -1.0))
		"sideline":
			camera.fov = 28.0
			cam_focus = cam_focus.lerp(disc_g, clampf(delta * 2.5, 0.0, 1.0))
			cam_pos = Vector3(cam_focus.x, 10.0, Field.HALF_W + 14.0)
			camera.position = cam_pos
			camera.look_at(cam_focus + Vector3(0, 0.8, 0))
		_:
			camera.fov = 42.0
			var focus := Vector3(clampf(disc_g.x, -38.0, 38.0), 0, clampf(disc_g.z * 0.5, -6.0, 6.0))
			cam_focus = cam_focus.lerp(focus, k)
			cam_pos = cam_focus + Vector3(0, 30, 46)
			camera.position = cam_pos
			camera.look_at(cam_focus + Vector3(0, 0, -2))
	if not CAMERAS[cam_mode] in ["head", "player", "turn"] and not replay.playing:
		var tm := _view_team() if view2 != null and _view2_h != null else -1
		_keep_in_view(camera, _local_spots(tm), _keep_main, delta, get_viewport().get_visible_rect().size,
				END_KEEP_MAX if CAMERAS[cam_mode] == "end" else 30.0)


var _keep_main := {}

func _start_intro() -> void:
	_rec_end(false)
	if watching:
		_stop_watch()
	_close_menu()
	menu.show_main()
	tight = false
	_card_was = card.visible
	card.visible = false
	intro = IntroPlay.new(sim)
	intro.setup()
	sim.huddle_open = false
	_intro_cam = Vector3(sim.disc.pos.x, 0, 0)
	_sim_acc = 0.0


func _intro_step(delta: float) -> void:
	_sim_acc += delta
	var n := 0
	while _sim_acc >= UltimateMatch.DT * 0.999 and n < 8 and intro != null:
		if n == 0:
			_disc_tick_from = sim.disc.pos
			_disc_tick_t = 0.0
			_disc_tick_flying = sim.phase in [UltimateMatch.Phase.FLIGHT, UltimateMatch.Phase.PULL]
		intro.tick(UltimateMatch.DT)
		if intro != null and intro.sim_steps():
			sim.step(UltimateMatch.DT)
		_sim_acc -= UltimateMatch.DT
		n += 1
		if intro.done:
			_end_intro()
	_sim_acc = minf(_sim_acc, UltimateMatch.DT)

func _end_intro() -> void:
	if intro == null:
		return
	intro.restore()
	intro = null
	sim.scripted = false
	sim.calls_on = true
	sim.cannot_catch = []
	sim.pop = {}
	sim.huddles = _huddles_wanted
	sim.score = [0, 0]
	sim.start_point(1)
	sim.huddle_open = sim.huddles and sim.phase == UltimateMatch.Phase.LINE_UP
	for t in 2:
		for p: PlayerState in sim.teams[t]:
			p.steer = Vector3.ZERO
			p.lift = 0.0
			if p.cheer != "":
				p.cheer = ""
				p.cheer_n += 1
	_build_subs()
	cam_mode = _default_cam()
	card.visible = _card_was
	_open_menu()

func _start_demo() -> void:
	_rec_end(false)
	if watching:
		_stop_watch()
	_close_menu()
	tight = false
	_card_was = card.visible
	card.visible = false
	demo = DemoPlay.new(sim)
	demo.setup()
	sim.huddle_open = false
	_demo_cam = demo.receiver.pos
	_sim_acc = 0.0
	_redraw_players()


func _demo_step(delta: float) -> void:
	_sim_acc += delta
	var n := 0
	while _sim_acc >= UltimateMatch.DT * 0.999 and n < 8 and demo != null:
		if n == 0:
			_disc_tick_from = sim.disc.pos
			_disc_tick_t = 0.0
			_disc_tick_flying = sim.phase == UltimateMatch.Phase.FLIGHT
		demo.tick(UltimateMatch.DT)
		if demo.sim_steps():
			sim.step(UltimateMatch.DT)
		_sim_acc -= UltimateMatch.DT
		n += 1
		if demo.done:
			if demo.failed != "":
				push_warning("demo: " + demo.failed)
			_end_demo()
	_sim_acc = minf(_sim_acc, UltimateMatch.DT)


func _end_demo() -> void:
	if demo == null:
		return
	demo.restore()
	demo = null
	sim.scripted = false
	sim.calls_on = true
	sim.pop = {}
	sim.huddles = _huddles_wanted
	sim.score = [0, 0]
	sim.start_point(1)
	sim.huddle_open = sim.huddles and sim.phase == UltimateMatch.Phase.LINE_UP
	_redraw_players()
	cam_mode = _default_cam()
	card.visible = _card_was
	_open_menu()

func _demo_camera(delta: float) -> void:
	var r := demo.receiver.pos
	var th := demo.thrower.pos
	var line := Vector3(r.x - th.x, 0, r.z - th.z).normalized()
	camera.fov = 50.0
	var at := th - line * 7.0 + Vector3(0, 7.5, 0)
	var mid := th.lerp(r, 0.5) + Vector3(0, 0.6, 0)
	var look := mid.lerp(sim.disc.pos, 0.25) if sim.phase == UltimateMatch.Phase.FLIGHT else mid
	camera.position = camera.position.lerp(at, clampf(delta * 3.0, 0.0, 1.0))
	_demo_cam = _demo_cam.lerp(look, clampf(delta * 4.0, 0.0, 1.0))
	camera.look_at(_demo_cam)

const INTRO_UP := 9.0
const INTRO_BACK := 17.0
const INTRO_FOV := 27.0
const INTRO_PILE_UP := 4.2
const INTRO_PILE_BACK := 6.5
const INTRO_PILE_ALONG := 8.0
func _intro_camera(delta: float) -> void:
	var d := float(intro.d)
	var want := Vector3(sim.disc.pos.x + intro.lead() * 3.0, 0, clampf(sim.disc.pos.z * 0.35, -6.0, 6.0))
	var fov := INTRO_FOV
	var up := INTRO_UP
	var back := INTRO_BACK
	var at_z := Field.HALF_W + back
	if intro.frozen and sim.holder != null:
		want = intro.pile_at
		fov = 34.0
		up = INTRO_PILE_UP
		at_z = intro.pile_at.z + INTRO_PILE_BACK
	_intro_cam = _intro_cam.lerp(want, clampf(delta * 1.6, 0.0, 1.0))
	camera.fov = lerpf(camera.fov, fov, clampf(delta * 1.5, 0.0, 1.0))
	var k := clampf(delta * (1.2 if intro.frozen else 3.0), 0.0, 1.0)
	camera.position = camera.position.lerp(Vector3(_intro_cam.x + (float(intro.d) * INTRO_PILE_ALONG if intro.frozen else 0.0), up, at_z), k)
	camera.look_at(_intro_cam + Vector3(0, 0.5 if intro.frozen else 0.8, 0))

var key_cam_d := -1
var key_cam_o := -1
var _key_cam_on_o := true
var _key_cam_pr := "-"

func _cam_by_setting() -> bool:
	return (sim.practice == "" or sim.pickup) and not watching and sim.realism < 1.0 \
			and not (sim.two_players() and two_view == "shared")

func _next_cam() -> void:
	if view2 != null and _view2_h != null and _ctx_h != null and int(_ctx_h.seat) >= 0 and int(_view2_h.seat) >= 0 \
			and int(sim.seats[int(_ctx_h.seat)].team) == int(sim.seats[int(_view2_h.seat)].team):
		cam_mode2 = (cam_mode2 + 1) % VIEW2_CAMS.size()
		return
	if sim.practice == "" or sim.multi():
		var i := GAME_CAMS.find(CAMERAS[cam_mode])
		cam_mode = CAMERAS.find(GAME_CAMS[(i + 1) % GAME_CAMS.size()])
		return
	cam_mode = (cam_mode + 1) % CAMERAS.size()
	_drill_view()


func _key_cams() -> void:
	if net != null:
		return
	var t := pad.team_of(sim)
	if sim.practice != _key_cam_pr:
		_key_cam_pr = sim.practice
		key_cam_o = -1
		key_cam_d = -1
		_key_cam_on_o = t >= 0 and sim.offence == t
		return
	if not keyboard or t < 0 or sim.two_players() or sim.practice == "throw" or sim.ttb or _cam_by_setting():
		return
	var on_o := sim.offence == t
	if on_o == _key_cam_on_o:
		return
	_key_cam_on_o = on_o
	if on_o:
		key_cam_d = cam_mode
		cam_mode = key_cam_o if key_cam_o >= 0 else cam_mode
	else:
		key_cam_o = cam_mode
		cam_mode = key_cam_d if key_cam_d >= 0 else _default_cam()

func _default_cam() -> int:
	if net != null:
		return CAMERAS.find("end")
	if sim.realism >= 1.0:
		return CAMERAS.find("head")
	if sim.two_players() and two_view == "shared":
		return 0
	if sim.practice == "" or sim.pickup:
		return CAMERAS.find("upfield" if cam_fixed else "turn")
	return CAMERAS.find("player")


func _realism_label() -> String:
	if sim.realism <= 0.0:
		return "0%  (the settings as they are)"
	if sim.realism >= 1.0:
		return "100%  (full speed, wind, the player's own view)"
	return "%d%%  (no slower than that, wind)" % int(round(sim.realism * 100.0))

const HEAD_BACK := 0.35
const PLAYER_BACK := 8.0
const PLAYER_UP := 4.0
const PLAYER_FOV := 62.0
const PLAYER_FOOT := 9.0
const PLAYER_AIM := 0.35
const HEAD_UP := 0.3
const HEAD_FOV := 70.0
const HEAD_TURN := 6.0
var _heads := {}

func _head_player(t: int) -> PlayerState:
	if sim.multi() and not humans.is_empty():
		if _ctx_h != null and int(_ctx_h.seat) >= 0:
			var mine := sim.seat_player(int(_ctx_h.seat))
			if mine != null and mine.team == t:
				return mine
		for e: Dictionary in _controlled():
			if e.local and int(e.team) == t:
				return e.p
	if sim.phase == UltimateMatch.Phase.LINE_UP and t == sim.pulling_team():
		return sim.teams[t][3]
	if sim.cutter_seat != null and sim.cutter_seat.team == t:
		return sim.cutter_seat
	if sim.own_of(t) != null:
		return sim.own_of(t)
	if sim.pick_of(t) != null:
		return sim.pick_of(t)
	if sim.offence == t and not (sim.phase == UltimateMatch.Phase.PULL and sim.is_pull):
		if sim.holder != null:
			return sim.holder
		if sim.phase == UltimateMatch.Phase.FLIGHT and sim.thrower != null and sim.thrower.team == t:
			return sim.thrower
	elif sim.human != null and sim.human.team == t and not sim.human.benched:
		return sim.human
	return sim._nearest(t, sim.disc.pos, null)

var _wd_play := -1


func _drill_view() -> void:
	if sim == null or sim.practice != "walk_def" or replay.playing:
		return
	cam_mode = CAMERAS.find("turn")
	if sim.pr_plays != _wd_play and sim.holder != null and sim.human != null:
		_wd_play = sim.pr_plays
		var to := sim.holder.pos - sim.human.pos
		head_yaw = atan2(to.z, to.x)

var _gaze_by: PlayerState


func _set_gaze() -> void:
	var p: PlayerState = null
	var fwd := Vector3.ZERO
	var t := pad.team_of(sim)
	if t >= 0 and sim.offence != t and sim.human != null and not sim.human.benched and not replay.playing:
		if head_mode():
			p = sim.human
			fwd = Vector3(cos(head_yaw), 0, sin(head_yaw))
		elif CAMERAS[cam_mode] == "head":
			p = sim.human
			var b := camera.global_transform.basis
			fwd = Vector3(-b.z.x, 0, -b.z.z)
	if _gaze_by != null and _gaze_by != p:
		_gaze_by.gaze_held = false
		_gaze_by.view_half = -1.0
	_gaze_by = p
	if p != null and fwd.length() > 0.01:
		p.gaze = fwd.normalized()
		p.gaze_held = true
		var aspect := float(get_viewport().get_visible_rect().size.x) / maxf(1.0, float(get_viewport().get_visible_rect().size.y))
		p.view_half = atan(tan(deg_to_rad(camera.fov) * 0.5) * aspect)

func _head_hint() -> String:
	if tracking():
		return "YOUR HEAD TRACKER TURNS YOUR HEAD"
	var t := pad.team_of(sim)
	var on_o := t >= 0 and sim.offence == t
	var thrower := _head_player(maxi(sim.human_team, 0)) == sim.holder
	if keyboard:
		if on_o and thrower:
			return "MOUSE: " + ("YOUR HEAD" if head_stick else "THE AIM") + " (. switches)"
		return "MOUSE: TURN YOUR HEAD"
	if on_o:
		return "LEFT STICK: " + ("YOUR HEAD" if head_stick else ("THE AIM" if thrower else "RUN")) + " (L3 switches)"
	return "LEFT STICK: TURN YOUR HEAD · RIGHT STICK: RUN"

func _fit_labels() -> void:
	TextFit.fit_label(hud, 26)
	TextFit.fit_label(log_label, 17)
	TextFit.fit_label(help, 14)
	TextFit.fit_label(card, 18)
	TextFit.fit_label(calib_text, 22)
	TextFit.fit_label(view2_label, 26)

const EYE_DROP := 0.15
const EYE_EASE := 12.0
var _eye_off := {}


func _eye_point(p: PlayerState, body: Athlete) -> Vector3:
	var stand := Vector3(0, p.height - 0.08, 0)
	var want := stand
	var hw := body.head_world()
	if hw != Vector3.ZERO:
		var drawn := hw - body.global_position - Vector3(0, 0.08, 0)
		if drawn.y < stand.y - EYE_DROP:
			want = Vector3(drawn.x, maxf(drawn.y, 0.25), drawn.z)
	var was: Vector3 = _eye_off.get(p, want)
	var off := was.lerp(want, clampf(get_process_delta_time() * EYE_EASE, 0.0, 1.0))
	_eye_off[p] = off
	return body.global_position + off

func head_mode() -> bool:
	return CAMERAS[cam_mode] == "turn" and sim.human_team >= 0

func _track_read() -> void:
	if _track == null:
		return
	while _track.get_available_packet_count() > 0:
		var pk := _track.get_packet()
		if pk.size() >= 48:
			track_yaw = pk.decode_double(24)
			track_pitch = pk.decode_double(32)
			track_at = Time.get_ticks_msec() / 1000.0

func _track_listen(on: bool) -> void:
	if _track != null:
		_track.close()
	_track = null
	_track_busy = false
	track_at = -1e9
	if not on:
		return
	_track = PacketPeerUDP.new()
	if _track.bind(TRACK_PORT, "127.0.0.1") != OK:
		_track = null
		_track_busy = true


func tracking() -> bool:
	return Time.get_ticks_msec() / 1000.0 - track_at < TRACK_FRESH

func _turn_camera(_delta: float, snap: bool) -> void:
	var t: int = _view_team() if sim.multi() and not humans.is_empty() else maxi(sim.human_team, 0)
	var p := _head_player(t)
	if p == null:
		return
	if snap:
		head_yaw = 0.0 if float(sim.dir[t]) > 0.0 else PI
		head_stick = false
	var body: Athlete = bodies[p.team][p.idx]
	var head := _eye_point(p, body)
	var yaw := head_yaw
	var pitch := deg_to_rad(-8.0)
	if tracking():
		var bf := body.global_transform.basis.z
		yaw = atan2(bf.z, bf.x) + deg_to_rad(track_yaw)
		pitch = deg_to_rad(clampf(track_pitch, -60.0, 60.0) - 8.0)
		head_yaw = yaw
	var fwd := Vector3(cos(yaw), 0, sin(yaw))
	camera.fov = HEAD_FOV
	camera.position = head - fwd * HEAD_BACK + Vector3(0, HEAD_UP, 0)
	if sim.practice == "walk_def" and p == sim.human:
		camera.position = head + fwd * 0.1 + Vector3(0, 0.05, 0)
	camera.look_at(camera.position + fwd * cos(pitch) + Vector3.UP * sin(pitch))


func _head_camera(cam: Camera3D, t: int, delta: float, chase: bool = false) -> void:
	var p := _head_player(t)
	if p == null:
		return
	var body: Athlete = bodies[p.team][p.idx]
	var head := _eye_point(p, body)
	var at: Vector3
	var g := _pad_for(t)
	if chase and sim.offence == t and (p == sim.holder or sim.phase == UltimateMatch.Phase.LINE_UP):
		var down := Vector3(_attack_dir(), 0, 0)
		if g.aiming and p == sim.holder:
			var to_aim := Vector3(g.aim.x - p.pos.x, 0, g.aim.z - p.pos.z)
			if to_aim.length() > 1.0:
				down = (down + to_aim.normalized() * PLAYER_AIM / (1.0 - PLAYER_AIM)).normalized()
		at = p.pos + down * 20.0 + Vector3(0, 1.2, 0)
	elif p == sim.holder and sim.offence == t and g.aiming:
		at = Vector3(g.aim.x, 1.2, g.aim.z)
	elif p == sim.holder or (sim.phase == UltimateMatch.Phase.LINE_UP and t == sim.pulling_team()):
		at = p.pos + Vector3(_attack_dir() * 20.0, 1.2, 0)
	elif sim.offence != t and sim.holder != null:
		at = sim.holder.pos + Vector3(0, 1.3, 0)
	else:
		at = sim.disc.pos
	var h: Dictionary = _heads.get(t, {})
	if h.get("who") != p or not h.has("at"):
		h = {"who": p, "at": at}
	h.at = (h.at as Vector3).lerp(at, clampf(delta * HEAD_TURN, 0.0, 1.0))
	_heads[t] = h
	var look: Vector3 = h.at
	var fwd := Vector3(look.x - head.x, 0, look.z - head.z)
	if fwd.length() < 0.3:
		fwd = Vector3(_attack_dir(), 0, 0)
		look = head + fwd * 10.0
	fwd = fwd.normalized()
	if chase:
		cam.fov = PLAYER_FOV
		cam.position = head - fwd * PLAYER_BACK + Vector3(0, PLAYER_UP, 0)
		var feet_down := rad_to_deg(atan2(cam.position.y - body.global_position.y, PLAYER_BACK))
		var to_look := look - cam.position
		var look_down := rad_to_deg(atan2(-to_look.y, Vector2(to_look.x, to_look.z).length()))
		var pitch := deg_to_rad(maxf(look_down, feet_down - PLAYER_FOV * 0.5 + PLAYER_FOOT))
		cam.look_at(cam.position + fwd * cos(pitch) + Vector3.DOWN * sin(pitch))
		return
	cam.fov = HEAD_FOV
	cam.position = head - fwd * HEAD_BACK + Vector3(0, HEAD_UP, 0)
	cam.look_at(look if look.distance_to(cam.position) > 0.5 else cam.position + fwd)

var view2: Window
var cam2: Camera3D
var view2_label: Label


func _second_view_wanted() -> bool:
	if DisplayServer.get_name() == "headless":
		return false
	if _view2_human() != null:
		return true
	return sim.two_players() and sim.practice == "" \
			and ((sim.realism >= 1.0 and CAMERAS[cam_mode] == "head")
				or (two_view == "each" and monitors == 2 and CAMERAS[cam_mode] == "player"))

func _view2_human() -> Variant:
	if monitors < 2 or humans.is_empty() or not sim.multi() or DisplayServer.get_screen_count() < 2 or picking:
		return null
	var t1 := _view_team()
	for h: Dictionary in humans:
		if int(h.seat) >= 0 and int(h.seat) < sim.seats.size() and not str(h.src).begins_with("net") and not _is_follower(h) \
				and int(sim.seats[int(h.seat)].team) != t1:
			return h
	return null


const VIEW2_CAMS := ["end", "upfield", "head"]
const GAME_CAMS := ["end", "upfield", "thrower", "turn"]
var cam_mode2 := 0
var _end2 := {}
var hud2: PlayHud
var _view2_h: Variant = null


func _update_second_view(delta: float) -> void:
	var want := _second_view_wanted()
	if want and view2 == null:
		view2 = Window.new()
		view2.title = "Vancouver Ultimate: the other side"
		view2.unfocusable = true
		var screens := DisplayServer.get_screen_count()
		var here := get_window().current_screen
		var other := (here + 1) % screens if screens > 1 else here
		view2.size = get_window().size
		view2.position = DisplayServer.screen_get_position(other) + (DisplayServer.screen_get_size(other) - view2.size) / 2
		get_window().gui_embed_subwindows = false
		if screens > 1:
			view2.borderless = true
			view2.position = DisplayServer.screen_get_position(other)
			view2.size = DisplayServer.screen_get_size(other)
		add_child(view2)
		cam2 = Camera3D.new()
		view2.add_child(cam2)
		cam2.current = true
		view2_label = Label.new()
		view2_label.position = Vector2(24, 16)
		view2_label.add_theme_font_size_override("font_size", 26)
		view2_label.add_theme_color_override("font_outline_color", Color.BLACK)
		view2_label.add_theme_constant_override("outline_size", 6)
		view2.add_child(view2_label)
		hud2 = PlayHud.new()
		hud2.sim = sim
		hud2.replay = replay
		view2.add_child(hud2)
		_end2 = {}
	elif not want and view2 != null:
		view2.queue_free()
		view2 = null
		cam2 = null
		view2_label = null
		hud2 = null
	if view2 == null:
		return
	var h2: Variant = _view2_human()
	_view2_h = h2
	if h2 == null:
		var t := sim.human_team2
		_head_camera(cam2, t, delta, CAMERAS[cam_mode] == "player")
		view2_label.text = "PAD 2 · %s · %s   %d - %d" % [sim.names[t].to_upper(), "OFFENCE" if sim.offence == t else "DEFENCE",
				sim.score[t], sim.score[1 - t]]
		hud2.visible = false
		return
	var t2 := int(sim.seats[int(h2.seat)].team)
	var snap: bool = sim.phase == UltimateMatch.Phase.LINE_UP and int(_end2.get("phase", -1)) != UltimateMatch.Phase.LINE_UP
	_end2["phase"] = sim.phase
	match VIEW2_CAMS[cam_mode2]:
		"end":
			_end_cam(cam2, t2, _end2, delta, snap, view2.size)
		"upfield":
			_upfield_cam(cam2, t2, _end2, delta, snap)
		"player":
			_head_camera(cam2, t2, delta, true)
		"head":
			_head_camera(cam2, t2, delta)
	if VIEW2_CAMS[cam_mode2] in ["end", "upfield"]:
		_keep_in_view(cam2, _local_spots(t2), _end2, delta, Vector2(view2.size), END_KEEP_MAX if VIEW2_CAMS[cam_mode2] == "end" else 30.0)
	view2_label.text = _side_head(t2) + "      %s %d  –  %d %s" % [sim.names[0], sim.score[0], sim.score[1], sim.names[1]]
	hud2.view_team = t2
	hud2.side_words = [_side_word(0), _side_word(1)]
	hud2.visible = not replay.playing
	hud2.net_min = true
	hud2.seats_mode = true
	hud2.team_cols = _team_cols()
	var cf := -cam2.global_transform.basis.z
	hud2.map_fwd = Vector3(cf.x, 0, cf.z)
	var g: Gamepad = h2.gp
	hud2.pad = g
	hud2.keys = (h2.kt as KeyThrow) if not _is_pad_human(h2) and key_chart else null
	hud2.fkeys = fkeys
	hud2.pad_on = true
	hud2.aiming = g.aiming and g.aim_set
	hud2.aim = g.aim
	hud2.throw_text = ""
	hud2.banner = play_hud.banner
	hud2.banner_sub = play_hud.banner_sub
	hud2.banner_left = play_hud.banner_left
	var mm: Array = []
	for m: Dictionary in _pick_view(h2).marks:
		mm.append({"pos": _pick_pos(m.e), "col": m.col, "filled": str(m.kind) != "point", "me": m.me})
	hud2.marks = mm

func _thrower_cam_spot(focus: Vector3, dt: float, z: float) -> Vector3:
	var look := focus + Vector3(dt * THROWER_LOOK, 0, -focus.z * 0.15)
	var near := focus + Vector3(-dt * THROWER_BACK, THROWER_UP, 0)
	return look + (near - look) * z

func _thrower_zoom_for(focus: Vector3, dt: float) -> float:
	var pts: Array[Vector3] = []
	var others: Array = sim._others() if sim.holder != null else []
	var dump: PlayerState = others[0] if others.size() > 0 else null
	for t in 2:
		for p: PlayerState in sim.teams[t]:
			if p.benched or p == sim.holder or dump == null or not (p == dump or p.mark == dump):
				continue
			if (p.pos.x - focus.x) * dt < 0.0:
				pts.append(Vector3(p.pos.x, 0.05, p.pos.z))
				pts.append(Vector3(p.pos.x, p.height, p.pos.z))
	if pts.is_empty():
		return 1.0
	var keep := camera.global_transform
	var vp := get_viewport().get_visible_rect().size
	var inset := vp * THROWER_EDGE
	var look := focus + Vector3(dt * THROWER_LOOK, 0, -focus.z * 0.15)
	var z := 1.0
	while z < THROWER_ZOOM_MAX:
		camera.global_transform = Transform3D(Basis.IDENTITY, _thrower_cam_spot(focus, dt, z))
		camera.look_at(look)
		var all_in := true
		for q in pts:
			if camera.is_position_behind(q):
				all_in = false
				break
			var sp := camera.unproject_position(q)
			if sp.x < inset.x or sp.x > vp.x - inset.x or sp.y > vp.y * (1.0 - THROWER_FOOT) or sp.y < 0.0:
				all_in = false
				break
		if all_in:
			break
		z += THROWER_ZOOM_STEP
	camera.global_transform = keep
	return minf(z, THROWER_ZOOM_MAX)


const THROWER_ZOOM_MAX := 4.0
const THROWER_ZOOM_STEP := 0.1
const THROWER_ZOOM_EASE := 1.5
const THROWER_EDGE := 0.04
const THROWER_FOOT := 0.14
var thrower_zoom := 1.0

func _attack_dir() -> float:
	if sim.phase == UltimateMatch.Phase.LINE_UP or (sim.phase == UltimateMatch.Phase.PULL and sim.is_pull):
		return float(sim.dir[sim.pulling_team()])
	return float(sim.dir[sim.offence])

func _pause_left_at() -> float:
	return _pause_total() * 0.7

func _pause_total() -> float:
	if sim.practice == "":
		return UltimateMatch.GOAL_PAUSE
	if sim.practice == "throw":
		return UltimateMatch.TP_WAIT
	if sim.practice in ["defence_drill", "mark_drill"]:
		return maxf(UltimateMatch.TP_WAIT, UltimateMatch.PR_PAUSE * 0.8)
	return UltimateMatch.PR_PAUSE

func _sync_drawn(live: bool) -> void:
	windups_drawn = sim.windups
	fakes_drawn = sim.fakes
	bites_drawn = sim.bites
	layouts_drawn = sim.layouts
	interceptions_drawn = sim.interceptions
	jumps_drawn = sim.jumps
	leaps_drawn = sim.leaps
	catch_drawn = sim.stats.throws * 2 + (1 if sim.phase == UltimateMatch.Phase.PULL else 0) \
			if live or sim.phase == UltimateMatch.Phase.HOLD else -1

func _replay_target() -> Vector3:
	if sim.holder != null:
		return sim.holder.pos + Vector3(0, 1.1, 0)
	var d := sim.disc.pos
	return Vector3(d.x, clampf(d.y, 0.6, 3.5), d.z)

const RP_WIDE := 2.2
func _replay_camera(delta: float) -> void:
	var look := _replay_target()
	var sep := 0.0
	if replay.key_player != null:
		var kp := replay.key_player.pos + Vector3(0, 1.0, 0)
		sep = Vector2(kp.x - look.x, kp.z - look.z).length()
		look = look.lerp(kp, 0.5)
	var ease := 1.0 - exp(-5.0 * delta)
	_rp_look = _rp_look.lerp(look, ease)
	var aim := _rp_look
	var d := float(replay.dir)
	var pos: Vector3
	var least := 3.0
	match replay.angle:
		0:
			pos = Vector3(d * (Field.HALF_L + 10.0), 14.0, clampf(replay.key_spot.z * 0.4, -8.0, 8.0))
			least = 6.0
		1:
			pos = Vector3((replay.throw_from.x + replay.key_spot.x) * 0.5, 1.8, Field.HALF_W + 1.0)
			least = 2.8
			if replay.key_player != null:
				var kc := replay.key_player.pos + Vector3(0, 1.0, 0)
				aim = _rp_look.lerp(kc, 0.8)
			sep *= 0.15
		_:
			pos = Vector3(replay.key_spot.x - d * 14.0, 4.0, -(Field.HALF_W + 4.0))
			var w := smoothstep(0.6, 0.95, replay.progress())
			if replay.key_player != null:
				aim = aim.lerp(replay.key_player.pos + Vector3(0, 1.0, 0), w)
			least = lerpf(3.0, 1.5, w)
			sep *= 0.25 * (1.0 - w)
	var want := clampf(sep * 0.32 + 1.2, least, 12.0) * RP_WIDE
	_rp_half = want if _rp_half <= 0.0 else lerpf(_rp_half, want, ease)
	var dist := maxf(pos.distance_to(aim), 1.0)
	camera.fov = clampf(rad_to_deg(2.0 * atan(_rp_half / dist)), 6.0, 50.0)
	camera.position = pos
	cam_pos = pos
	camera.look_at(aim)

func _frame_above(k: float, tight_r := 0.0) -> void:
	var d := float(sim.dir[sim.offence])
	var ht := pad.team_of(sim)
	if ht >= 0 and ht != sim.offence and not sim.two_players():
		d = float(sim.dir[ht])
	var pts: Array = []
	var at := Vector3(sim.disc.pos.x, 0, sim.disc.pos.z)
	for t in 2:
		for p: PlayerState in sim.teams[t]:
			if not p.benched and (tight_r <= 0.0 or p.pos.distance_to(at) <= tight_r):
				pts.append(p.pos)
				pts.append(p.pos + Vector3(0, 1.9, 0))
	pts.append(sim.disc.pos)
	if tight_r > 0.0:
		pts.append(at + Vector3(-tight_r * 0.5, 0, -tight_r * 0.5))
		pts.append(at + Vector3(tight_r * 0.5, 0, tight_r * 0.5))
	if target_marker.visible and (tight_r <= 0.0 or target_marker.position.distance_to(at) <= tight_r * 1.5):
		pts.append(target_marker.position)
	if sim.practice == "throw" and sim.tp_basket():
		pts.append(sim.basket)
		pts.append(sim.basket + Vector3(0, 1.5, 0))
	if sim.ttb:
		for row: Dictionary in sim.ttb_rows:
			for path: PackedVector3Array in row.paths:
				for j in range(0, path.size(), 12):
					pts.append(path[j])
	var pitch := deg_to_rad(ABOVE_PITCH)
	var f := Vector3(d * cos(pitch), -sin(pitch), 0)
	if sim.ttb:
		f = f.rotated(Vector3.UP, deg_to_rad(TTB_YAW))
	var r := f.cross(Vector3.UP).normalized()
	var u := r.cross(f)
	var size := get_viewport().get_visible_rect().size
	var t := tan(deg_to_rad(ABOVE_FOV) * 0.5)
	var t_up := t * ABOVE_TOP
	var t_dn := t * ABOVE_BOTTOM
	var tx := t * ABOVE_MARGIN * size.x / maxf(size.y, 1.0)
	var tx_r := tx * (1.0 - 2.0 * TTB_HIDE) if sim.ttb else tx
	var lo_r := 1e9
	var hi_r := -1e9
	var lo_u := 1e9
	var hi_u := -1e9
	var near := 1e9
	for q: Vector3 in pts:
		lo_r = minf(lo_r, q.dot(r) + tx * q.dot(f))
		hi_r = maxf(hi_r, q.dot(r) - tx_r * q.dot(f))
		lo_u = minf(lo_u, q.dot(u) + t_dn * q.dot(f))
		hi_u = maxf(hi_u, q.dot(u) - t_up * q.dot(f))
		near = minf(near, q.dot(f))
	var cf := minf(minf((lo_r - hi_r) / (tx + tx_r), (lo_u - hi_u) / (t_up + t_dn)), near - ABOVE_NEAREST)
	var cr := ((lo_r - tx * cf) + (hi_r + tx_r * cf)) * 0.5
	var cu := ((hi_u + t_up * cf) + (lo_u - t_dn * cf)) * 0.5
	var want := r * cr + u * cu + f * cf
	camera.fov = ABOVE_FOV
	cam_focus = cam_focus.lerp(want + f * 20.0, k)
	cam_pos = cam_pos.lerp(want, k)
	camera.position = cam_pos
	camera.look_at(cam_pos + f)

func _update_card() -> void:
	if not card.visible:
		return
	var p: PlayerState = sim.holder if sim.holder != null else sim.human
	if p == null:
		card.text = ""
		return
	var inn: Inner = p.inner
	var n := int(round(inn.nerves * 10.0))
	var who := "%s #%d" % [sim.names[p.team], p.number]
	var state := "Self-led"
	if inn.firefighter > 0.1 and inn.firefighter >= inn.manager:
		state = "firefighter blended: can't bear to wait"
	elif inn.manager > 0.1:
		state = "manager blended: playing it safe"
	card.text = "%s   Self %d%%\nnerves  %s\n%s" % [who, int(inn.self_energy * 100.0), "■".repeat(n) + "□".repeat(10 - n), state]


func _update_hud() -> void:
	var cf := -camera.global_transform.basis.z
	play_hud.map_fwd = Vector3(cf.x, 0, cf.z)
	play_hud.team_cols = _team_cols()
	play_hud.intro_text = intro.caption() if intro != null else (demo.caption() if demo != null else "")
	hud.visible = intro == null and demo == null
	log_label.visible = false
	help.visible = intro == null and demo == null
	var stall_txt := ""
	if sim.phase == UltimateMatch.Phase.HOLD and sim.stall_called > 0 and sim.practice == "":
		stall_txt = "    Stalling %d" % sim.stall_called
	var who: String = sim.names[sim.offence]
	var arrow := "→" if sim.dir[sim.offence] > 0 else "←"
	var mode := "autoplay" if sim.human_team < 0 else ("you throw: " + ("high " if high and kind in ["backhand", "forehand"] else "") + kind.replace("_", " ") if sim.offence == 0 else "you defend")
	var two_txt := ""
	if sim.two_players():
		var n_o := (1 if sim.offence == sim.human_team else 2) if not swap_pads else (2 if sim.offence == sim.human_team else 1)
		two_txt = "TWO PLAYERS: %s pad %d throws, %s pad %d defends" % [sim.names[sim.offence], n_o,
				sim.names[1 - sim.offence], 3 - n_o]
		mode = two_txt
	var call: String = sim.defence[0] + (" (next point: %s)" % sim.defence_call[0] if sim.defence_call[0] != "" else "")
	if not sim.two_players():
		mode += "        your defence: " + call + ", force " + sim.force[0] + "        your play: " + sim.play[0]
	if sim.wind_base != Vector3.ZERO:
		mode += "        wind %.0f m/s" % sim.wind.length()
	var st: String = sim.stage()
	if sim.practice == "throw":
		var ts: Dictionary = sim.tp_stats
		mode = "THROW PRACTICE  ·  level %d: %s  ·  streak %d (best %d)%s\n%s" % [sim.tp_level, sim.tp_name(),
				ts.streak, ts.best, ("  ·  " + sim.tp_last) if sim.tp_last != "" else "", _score_text()]
		if sim.tp_turns():
			var each: Array = []
			for k in 2:
				var e: Dictionary = sim.tp_of(k)
				each.append("%s%s: %d in, streak %d (best %d)" % [_turn_label(k), "  (throwing)" if k == sim.tp_turn else "",
						e["in"], e.streak, e.best])
			var sc := _score_text()
			var cut := sc.find("·")
			mode = "THROW PRACTICE FOR TWO  ·  level %d: %s%s\n%s   ·   %s" % [sim.tp_level, sim.tp_name(),
					("  ·  " + sim.tp_last) if sim.tp_last != "" else "", "      ".join(each),
					sc.substr(cut + 1).strip_edges() if cut >= 0 else sc]
		if sim.wind_base != Vector3.ZERO:
			mode += "  ·  wind %.0f m/s%s" % [sim.wind.length(), " gusting" if sim.gust > 0.0 else ""]
		if sim.wall_edge > 0.0:
			mode += ("  ·  under the wall on the forehand side only (%.2f m up): X low forehand" if sim.wall_fh
					else "  ·  under the wall (%.2f m up): LT air bounce or X low release") % sim.wall_edge
		if sim.ttb:
			var tc := sim.ttb_count()
			mode = "THE THROW BUNDLE  ·  %d of %d throws made  ·  rounds cleared %d" % [tc[0], tc[1], sim.ttb_rounds]
		hud.text = "Throw practice: %s for the menu and the levels\n" % ("Esc" if keyboard else "Start") + mode
		if not sim.ttb and not sim.tp_turns():
			hud.text = "Throws %d   ·   %s   ·   streak %d" % [sim.tp_level, _score_text().get_slice("   ", 0).to_lower(),
					int(sim.tp_stats.streak)]
			help.text = "Esc  ·  ?"
			card.visible = false
		_update_card()
		_update_log()
		return
	if sim.practice != "":
		var ps: Dictionary = sim.practice_stats
		var what := {"offence": "OFFENCE", "defence": "DEFENCE", "defence_drill": "DEFENCE DRILL", "mark_drill": "MARK DRILL",
				"walk_def": "WALKING, DEFENCE"}
		mode = "PRACTICE %s: %d caught · %d goals · %d turnovers\n%s" % [what.get(sim.practice, sim.practice.to_upper()),
				ps.completions, ps.goals, ps.turnovers, _score_text()]
		if head_mode() and not replay.playing:
			mode += "   ·   " + _head_hint()
		if sim.practice == "defence":
			mode += "   ·   their offence: %s   ·   you: %s" % [sim.play[sim.offence],
					"cup" if sim.defence[sim.human_team] == "zone" else "person"]
		if two_txt != "":
			var at := mode.find("\n")
			var n_o := (1 if sim.offence == sim.human_team else 2) if not swap_pads else (2 if sim.offence == sim.human_team else 1)
			mode = mode.insert(at if at >= 0 else mode.length(), "   ·   pad %d attacks, pad %d defends" % [n_o, 3 - n_o])
	hud.text = "%s %d  –  %d %s        %s on offence %s%s%s\n%s" % [sim.names[0], sim.score[0], sim.score[1],
			sim.names[1], who, arrow, stall_txt, ("        " + st.to_upper()) if st != "" else "", mode]
	play_hud.net_min = true
	play_hud.seats_mode = sim.multi() and not humans.is_empty()
	play_hud.team_cols = _team_cols()
	card.visible = false
	help.text = "Esc  ·  ?"
	if sim.practice != "":
		var label := _score_text().get_slice("   ", 0).to_lower()
		hud.text = "%s   ·   %s" % [_drill_title(), label]
	else:
		hud.text = "%s %d  –  %d %s%s" % [sim.names[0], sim.score[0], sim.score[1], sim.names[1], stall_txt]
	if view2 != null and _view2_h != null:
		hud.text = _side_head(_view_team()) + "      " + hud.text
	elif sim.pickup and sim.practice == "" and sim.human_team >= 0:
		hud.text = _side_head(_view_team() if sim.multi() and not humans.is_empty() else sim.human_team) + "      " + hud.text
	play_hud.view_team = _view_team() if sim.multi() and not humans.is_empty() else sim.human_team
	play_hud.side_words = [_side_word(0), _side_word(1)]
	if net != null:
		help.visible = false
		var me: Variant = _local_me()
		if picking:
			play_hud.pad = null
			play_hud.keys = null
		elif me != null:
			play_hud.pad = me.gp
			play_hud.keys = (me.kt as KeyThrow) if not _is_pad_human(me) and key_chart else null
		else:
			play_hud.pad = pad
	_update_log()
	return

func _save_last_game() -> void:
	var cols := _team_cols()
	var lg := {"when": Time.get_datetime_string_from_system(false, true), "mode": "pickup" if sim.pickup else "match",
			"names": [sim.names[0], sim.names[1]], "score": [sim.score[0], sim.score[1]],
			"cols": [(cols[0] as Color).to_html(false), (cols[1] as Color).to_html(false)], "timeline": _timeline.duplicate(),
			"teams": [], "players": [], "humans": []}
	var s0 := _game_stats0
	for t in 2:
		var thr := int(sim.stats.get("throws%d" % t, 0)) - int(s0.get("throws%d" % t, 0))
		var e := {"goals": sim.score[t], "throws": thr, "turnovers": int(sim.stats.get("t_team%d" % t, 0)) - int(s0.get("t_team%d" % t, 0)),
				"completions": 0, "blocks": 0, "causes": {}}
		for k: String in sim.stats:
			var pre := "t%d_" % t
			if k.begins_with(pre):
				var n := int(sim.stats[k]) - int(s0.get(k, 0))
				if n > 0:
					e.causes[k.substr(pre.length())] = n
		lg.teams.append(e)
	for k: String in sim.pstats:
		var ps: Dictionary = sim.pstats[k]
		var t := k.get_slice("#", 0).to_int()
		var pe := {"team": t, "number": k.get_slice("#", 1).to_int(), "goals": int(ps.get("goals", 0)),
				"assists": int(ps.get("assists", 0)), "blocks": int(ps.get("blocks", 0)), "completions": int(ps.get("completions", 0))}
		lg.players.append(pe)
		lg.teams[t].completions += pe.completions
		lg.teams[t].blocks += pe.blocks
	for t in 2:
		lg.teams[t]["comp_pct"] = 100.0 * float(lg.teams[t].completions) / maxf(float(lg.teams[t].throws), 1.0)
	for t in 2:
		if not sim.is_human(t):
			continue
		var who: Array = []
		for h: Dictionary in humans:
			if int(h.seat) >= 0 and int(h.seat) < sim.seats.size() and int(sim.seats[int(h.seat)].team) == t and not _is_follower(h):
				who.append(str(h.name))
		var sk: Array = []
		var book: Dictionary = sim.game_skills.get(t, {})
		for name: String in book:
			sk.append([name, int(book[name][0]), int(book[name][1])])
		lg.humans.append({"team": t, "name": ", ".join(who) if not who.is_empty() else str(sim.names[t]),
				"score": sim.game_score(t), "skills": sk})
	last_game = lg
	if _under_test():
		return
	var f := FileAccess.open("user://last_game.json", FileAccess.WRITE)
	if f != null:
		f.store_string(JSON.stringify(lg))


func _load_last_game() -> void:
	if not FileAccess.file_exists("user://last_game.json"):
		return
	var f := FileAccess.open("user://last_game.json", FileAccess.READ)
	if f == null:
		return
	var v: Variant = JSON.parse_string(f.get_as_text())
	if v is Dictionary:
		last_game = v

func _mates_human() -> bool:
	if not sim.multi():
		return false
	var per := [0, 0]
	for e: Dictionary in sim.seats:
		per[int(e.team)] += 1
	return per[0] > 1 or per[1] > 1

func _side_head(t: int) -> String:
	var w := _side_word(t)
	if sim.pickup and t >= 0:
		w += " – " + ("forest" if float(sim.dir[t]) > 0.0 else "city")
	return w

func _side_word(t: int) -> String:
	if sim.pickup:
		return "LIGHT" if t == 0 else "DARK"
	return str(sim.names[clampi(t, 0, 1)]).to_upper()

func _signin_tick() -> void:
	if lobby != null and lobby.visible and _net_real() and net.remotes.size() != _lobby_remotes:
		_lobby_remotes = net.remotes.size()
		_lobby_open(_lobby_what)
	if not _signin_due or intro != null or (lobby != null and lobby.visible):
		return
	if menu.visible and menu.page != "main":
		return
	_signin_due = false
	if _under_test() or OS.get_environment("ULT_NO_LOBBY") != "" or (net != null and net.is_client()):
		return
	if _pad_device() < 0 and not _net_real():
		return
	_lobby_open("")

func _pick_watch() -> void:
	if picking or net == null or not net.is_host() or sim.practice == "" or _pick_practice == "" or menu.visible:
		return
	if sim.practice != _pick_practice and humans.filter(func(h: Dictionary) -> bool: return not _is_follower(h)).size() >= 2:
		_pick_open()

func _lan_page() -> void:
	var on := menu.visible and menu.page == "online" and not _net_real()
	if not on:
		if not menu.online_found.is_empty():
			menu.online_found = []
		lan_seek.close()
		return
	lan_seek.start()
	if lan_seek.poll() or menu.online_found.size() != lan_seek.found.size():
		var rows: Array = []
		for ip: String in lan_seek.found:
			var g: Dictionary = lan_seek.found[ip]
			rows.append(["lan:" + ip, "Join %s's game  (%s, on this network%s)" % [g.name if str(g.name) != "" else "a",
					ip, (", %d joined" % int(g.joined)) if int(g.joined) > 0 else ""]])
		var sel := menu.selected
		menu.online_found = rows
		menu.show_online(clampi(sel, 0, rows.size() + GameMenu.ONLINE.size() - 1))
		_menu_labels()

func _team_cols() -> Array:
	if sim.pickup:
		return [Color(0.95, 0.95, 0.93), Color(0.12, 0.12, 0.14)]
	return [KITS[0].jersey, Color(0.55, 0.1, 0.15)]

func _drill_title() -> String:
	for it: Array in GameMenu.TEAM_LINES:
		if it[0] == "p_" + sim.practice:
			return String(it[1]).get_slice(":", 0)
	return sim.practice.replace("_", " ").capitalize()

func _wind_lock_note(_keys_on: bool) -> void:
	play_hud.toast = "Lock on disabled due to wind"
	play_hud.toast_left = 3.0

func _score_text() -> String:
	var label := {"throw": "in" if sim.tp_basket() else "caught", "offence": "goals", "defence": "stopped",
			"defence_drill": "stopped", "mark_drill": "held", "leg_cut": "caught", "breakaway": "chains",
			"you_cut": "caught", "deep_time": "on time", "moving_recv": "caught", "walk_def": "saw both", "deep_def": "stopped", "deep_cut": "caught",
			"swings": "laps", "cup_pop": "pops", "cup_def": "stopped", "wall": "stopped", "wall_throw": "through",
			"trap": "held", "trap_o": "out", "lanes": "held", "lanes_o": "gained", "pepper": "caught", "triangle": "caught",
			"gates": "held", "gates_o": "through", "box3": "held", "box3_o": "through", "cupmove": "stopped",
			"cupmove_o": "goals", "wzone": "goals"}
	var hits: int = sim.pr_score.hits
	var secs := int(sim.session_time)
	var t := "%s %d   ·   %d:%02d in this session" % [String(label.get(sim.practice, "hits")).to_upper(), hits,
			secs / 60, secs % 60]
	var i := sim.session_index()
	if i >= 0 and i < UltimateMatch.SESSIONS.size() - 1:
		t += "   (next session open: ^ after a play, or keep practising)" if sim.level_next else "   (next session at %d)" % UltimateMatch.LEVEL_UP
	if sim.rep_speed < 1.0:
		t += "   ·   SLOW MOTION %d%% (faster after each success)" % int(round(sim.rep_speed * 100.0))
	if sim.speed_now() < 1.0:
		t += "   ·   SPEED %d%% (settings, or -)" % int(round(sim.speed_now() * 100.0))
	return t


func _update_log() -> void:
	var lines: Array = []
	for e in sim.events.slice(-6):
		lines.append(e.text)
	log_label.text = "\n".join(lines)

func _key_call_or_huddle(key: int) -> bool:
	if key == KEY_G and sim.practice == "throw" and sim.tp_basket():
		sim.preview_again()
		return true
	if key == KEY_MINUS:
		sim.cycle_speed()
		_save_settings()
		return true
	if sim.pickup and sim.spirit_open and key in [KEY_ENTER, KEY_KP_ENTER]:
		_start_pickup()
		_rec_begin("pickup")
		return true
	if sim.pull_aiming and sim.is_human(sim.pulling_team()) and not sim.huddle_open:
		match key:
			KEY_LEFT, KEY_UP:
				sim.pull_choose(-1)
				return true
			KEY_RIGHT, KEY_DOWN:
				sim.pull_choose(1)
				return true
			KEY_ENTER, KEY_KP_ENTER, KEY_SPACE:
				sim.user_pull()
				return true
	if sim.huddle_open:
		match key:
			KEY_ENTER, KEY_KP_ENTER:
				sim.huddle_ready()
				return true
			KEY_BRACKETLEFT, KEY_BRACKETRIGHT:
				sim.huddle_line(1 if key == KEY_BRACKETRIGHT else -1)
				return true
	if not sim.call.is_empty():
		if sim.human_answers() and key in [KEY_Y, KEY_N]:
			sim.answer_call(key == KEY_Y)
			return true
		if key == KEY_BACKSPACE:
			sim.retract_call()
			return true
	if key == KEY_V:
		sim.human_call()
		return true
	return false

func _show_help(on: bool) -> void:
	if help_box == null:
		return
	help_box.visible = on
	help_box.keyboard = keyboard
	pad.paused = on

func _start_pickup() -> void:
	sim.start_pickup()
	if sim.human_team >= 0 and shot_path == "":
		sim.apply_wind_setting()
	_set_scene(true)

func _start_small_game(two: bool) -> void:
	sim.start_practice("game4")
	small_shown = true
	if sim.human_team >= 0 and shot_path == "":
		sim.apply_wind_setting()
	_set_scene(true)
	_set_players(2 if two else 1)
	_rec_begin("pickup")
	cam_mode = _default_cam()
	menu.show_main()
	_close_menu()


func _leave_pickup() -> void:
	if sim.pickup:
		sim.end_pickup()
		_set_scene(false)


func _set_scene(pickup_on: bool) -> void:
	stadium_node.visible = not pickup_on
	park.visible = pickup_on
	for n in paint:
		(n as Node3D).visible = not pickup_on
	for ob in observers:
		(ob[0] as Node3D).visible = not pickup_on
	if pickup_on and light != "coast":
		light_match = light
		light = "coast"
	elif not pickup_on and light == "coast":
		light = light_match
	_apply_light()

const TTB_N := 48
const TTB_YAW := 35.0
const TTB_HIDE := 0.43
const TTB_NOW := Color(1.0, 0.92, 0.35, 0.95)
const TTB_NOW_RIBBON := Color(0.55, 1.0, 1.0, 0.9)


func _ttb_view(dt: float) -> void:
	if sim.ttb:
		sim.ttb_device = "pad" if _pad_device() >= 0 or sticks_test.size() >= 2 or keyboard else "keys"
		ttb_table.keyboard = keyboard
		if pad.scheme == "simple":
			_scheme_saved = "simple"
			pad.scheme = "full"
		sim.ttb_work(dt, sim.async_ai)
		card.modulate.a = 0.0
		if pad.ttb_held != "" and not pad.paused:
			var dev := ttb_dev if ttb_dev >= 0 else _pad_device()
			if sticks_test.size() == 4:
				pad.lt = sticks_test[2]
				pad.rt = sticks_test[3]
			elif keyboard:
				keys.apply(pad)
			elif dev >= 0:
				pad.lt = bindings.axis(dev, JOY_AXIS_TRIGGER_LEFT)
				pad.rt = bindings.axis(dev, JOY_AXIS_TRIGGER_RIGHT)
			pad.ttb_sweep(sim)
		var show: Array = pad.ttb_now() if not pad.paused else ["", 0.0]
		ttb_keys_left -= dt
		if show[0] == "" and ttb_keys_left > 0.0:
			show = ttb_keys_show
		if show[0] != ttb_shown[0] or absf(float(show[1]) - float(ttb_shown[1])) > 0.004:
			ttb_shown = show
			ttb_drawn = -1
	elif _scheme_saved != "":
		pad.scheme = _scheme_saved
		_scheme_saved = ""
	if not sim.ttb:
		card.modulate.a = 1.0
	if sim.ttb_changes != ttb_drawn or (not sim.ttb and ttb_mesh != null and ttb_mesh.visible):
		_draw_ttb()

func ttb_ribbon_path(id: String, s: float) -> PackedVector3Array:
	var i := -1
	for j in ThrowBundle.ROWS.size():
		if ThrowBundle.ROWS[j].id == id:
			i = j
	if i < 0 or i >= sim.ttb_rows.size():
		return PackedVector3Array()
	var r: Dictionary = ThrowBundle.ROWS[i]
	var paths: Array = sim.ttb_rows[i].paths
	if not ThrowBundle.is_band(r):
		var p0: PackedVector3Array = paths[0]
		return ThrowBundle.resample(p0, TTB_N) if p0.size() >= 2 else PackedVector3Array()
	var x := clampf(s, 0.0, 1.0) * ThrowBundle.SLICES
	var k := mini(int(x), ThrowBundle.SLICES - 1)
	var f := x - k
	if id == "floater" and s >= ThrowBundle.SAMPLES[ThrowBundle.SLICES - 1]:
		k = ThrowBundle.SLICES - 1
		f = 1.0 if s >= Gamepad.CLOUD_RT else 0.0
	var pa: PackedVector3Array = paths[k]
	var pb: PackedVector3Array = paths[k + 1]
	if pa.size() < 2 or pb.size() < 2:
		var one := pa if pa.size() >= 2 else pb
		return ThrowBundle.resample(one, TTB_N) if one.size() >= 2 else PackedVector3Array()
	var a := ThrowBundle.resample(pa, TTB_N)
	var b := ThrowBundle.resample(pb, TTB_N)
	var out := PackedVector3Array()
	for j in TTB_N:
		out.append(a[j].lerp(b[j], f))
	return out


func _draw_ttb() -> void:
	ttb_drawn = sim.ttb_changes
	if ttb_mesh == null:
		ttb_mesh = MeshInstance3D.new()
		ttb_mesh.mesh = ImmediateMesh.new()
		var m := StandardMaterial3D.new()
		m.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
		m.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
		m.vertex_color_use_as_albedo = true
		m.cull_mode = BaseMaterial3D.CULL_DISABLED
		ttb_mesh.material_override = m
		ttb_mesh.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		add_child(ttb_mesh)
	var im := ttb_mesh.mesh as ImmediateMesh
	im.clear_surfaces()
	ttb_mesh.visible = sim.ttb and not sim.ttb_rows.is_empty()
	if not ttb_mesh.visible:
		return
	var tris := PackedVector3Array()
	var cols := PackedColorArray()
	var path := ttb_ribbon_path(String(ttb_shown[0]), float(ttb_shown[1]))
	if path.size() >= 2:
		_ttb_ribbon(tris, cols, path, RIBBON_W, TTB_NOW_RIBBON)
	ttb_verts = tris.size()
	if tris.is_empty():
		return
	im.surface_begin(Mesh.PRIMITIVE_TRIANGLES)
	for v in tris.size():
		im.surface_set_color(cols[v])
		im.surface_add_vertex(tris[v])
	im.surface_end()


static func _ttb_quad(tris: PackedVector3Array, cols: PackedColorArray, a0: Vector3, b0: Vector3, a1: Vector3, b1: Vector3,
		c: Color) -> void:
	for v in [a0, b0, a1, a1, b0, b1]:
		tris.append(v)
		cols.append(c)

static func _ttb_ribbon(tris: PackedVector3Array, cols: PackedColorArray, path: PackedVector3Array, half: float, c: Color) -> void:
	var prev_l := Vector3.ZERO
	var prev_r := Vector3.ZERO
	for i in path.size():
		var a: Vector3 = path[maxi(i - 1, 0)]
		var b: Vector3 = path[mini(i + 1, path.size() - 1)]
		var along := Vector3(b.x - a.x, 0, b.z - a.z)
		var side := along.cross(Vector3.UP).normalized() * half if along.length() > 1e-4 else Vector3.RIGHT * half
		var l := path[i] - side
		var rr := path[i] + side
		if i > 0:
			_ttb_quad(tris, cols, prev_l, prev_r, l, rr, c)
		prev_l = l
		prev_r = rr

const RIBBON_W := 0.14
const RIBBON_COLOUR := Color(0.25, 0.55, 1.0, 0.75)
const TARGET_COLOUR := Color(0.3, 1.0, 0.4)
const OOB_COLOUR := Color(1.0, 0.2, 0.15, 0.85)


func _draw_ribbon() -> void:
	previews_drawn = sim.previews
	if ribbon == null:
		ribbon = MeshInstance3D.new()
		ribbon.mesh = ImmediateMesh.new()
		var m := _material(RIBBON_COLOUR, true)
		m.cull_mode = BaseMaterial3D.CULL_DISABLED
		ribbon.material_override = m
		ribbon.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		add_child(ribbon)
		ribbon_end = MeshInstance3D.new()
		var tm := TorusMesh.new()
		tm.inner_radius = 0.45
		tm.outer_radius = 0.6
		ribbon_end.mesh = tm
		ribbon_end.scale = Vector3(1, 0.15, 1)
		ribbon_end.material_override = _material(RIBBON_COLOUR, true)
		add_child(ribbon_end)
	var rc := TTB_NOW if sim.ttb else (OOB_COLOUR if play_hud.oob_warn else RIBBON_COLOUR)
	(ribbon.material_override as StandardMaterial3D).albedo_color = rc
	(ribbon_end.material_override as StandardMaterial3D).albedo_color = rc
	var im := ribbon.mesh as ImmediateMesh
	im.clear_surfaces()
	var path := sim.preview_path
	ribbon.visible = path.size() >= 2
	ribbon_end.visible = ribbon.visible
	if not ribbon.visible:
		return
	im.surface_begin(Mesh.PRIMITIVE_TRIANGLE_STRIP)
	for i in path.size():
		var a: Vector3 = path[maxi(i - 1, 0)]
		var b: Vector3 = path[mini(i + 1, path.size() - 1)]
		var along := Vector3(b.x - a.x, 0, b.z - a.z)
		var side := along.cross(Vector3.UP).normalized() * RIBBON_W * 0.5 if along.length() > 1e-4 else Vector3.RIGHT * RIBBON_W * 0.5
		im.surface_add_vertex(path[i] - side)
		im.surface_add_vertex(path[i] + side)
	im.surface_end()
	var last: Vector3 = path[path.size() - 1]
	ribbon_end.position = Vector3(last.x, 0.05, last.z)

func _net_read_join_file() -> void:
	if not _boot.is_empty():
		var b := _boot
		_boot = {}
		_net_host = b.mode == "host"
		_net_join = str(b.get("addr", "")) if b.mode == "join" else ""
		_net_name = str(b.get("name", ""))
		_net_booted = true
		return
	if OS.get_environment("ULT_HOST") != "":
		_net_host = true
	if OS.get_environment("ULT_JOIN") != "":
		_net_join = OS.get_environment("ULT_JOIN")
	if _net_join != "" or _net_host:
		return
	for f in ["res://join.txt", OS.get_executable_path().get_base_dir().path_join("join.txt"), "user://join.txt"]:
		if FileAccess.file_exists(f):
			var lines := FileAccess.get_file_as_string(f).strip_edges().split("\n")
			if lines.size() > 0 and lines[0].strip_edges() != "":
				_join_file_addr = lines[0].strip_edges()
				if lines.size() > 1:
					_join_file_name = lines[1].strip_edges()
				return


func _net_start() -> void:
	if not _net_host and _net_join == "":
		return
	net = NetPlay.new()
	add_child(net)
	_net_ui()
	auto_replays = false
	_net_start_role()

func _net_ui() -> void:
	if _net_label != null:
		return
	_net_label = Label.new()
	_net_label.anchor_top = 1.0
	_net_label.anchor_bottom = 1.0
	_net_label.position = Vector2(220, -34)
	_net_label.add_theme_font_size_override("font_size", 16)
	_net_label.add_theme_color_override("font_color", Color(0.75, 1.0, 0.8))
	_net_label.add_theme_color_override("font_outline_color", Color.BLACK)
	_net_label.add_theme_constant_override("outline_size", 4)
	pad_home.add_child(_net_label)
	_pick_hint = Label.new()
	_pick_hint.anchor_top = 1.0
	_pick_hint.anchor_bottom = 1.0
	_pick_hint.position = Vector2(220, -92)
	_pick_hint.add_theme_font_size_override("font_size", 17)
	_pick_hint.add_theme_color_override("font_color", Color(1.0, 0.95, 0.6))
	_pick_hint.add_theme_color_override("font_outline_color", Color.BLACK)
	_pick_hint.add_theme_constant_override("outline_size", 5)
	_pick_hint.visible = false
	pad_home.add_child(_pick_hint)


func _net_start_role() -> void:
	if _net_host:
		net.host(int(OS.get_environment("ULT_PORT")) if OS.get_environment("ULT_PORT") != "" else NetPlay.PORT)
		net.host_name = _host_callsign()
		net.remote_input.connect(_net_remote_event)
		net.remotes_changed.connect(func() -> void: _net_apply_seats(false))
		net.remotes_changed.connect(_humans_sync)
		Input.joy_connection_changed.connect(func(_d: int, _c: bool) -> void: _humans_sync())
		_net_apply_seats(false)
		_humans_sync()
		if OS.get_environment("ULT_PICK_TEST") != "":
			(func() -> void: _close_menu(); _pick_open()).call_deferred()
		if OS.get_environment("ULT_NET_GO") != "":
			(func() -> void: _close_menu()).call_deferred()
	else:
		if _net_name == "":
			_net_name = OS.get_environment("USER") if OS.get_environment("USER") != "" else OS.get_environment("USERNAME")
		keyboard_setting = true
		cam_mode = CAMERAS.find("end")
		fkeys = true
		menu.visible = false
		sim.huddles = false
		net.join(_net_join, _net_name)

func _kp(k: int) -> bool:
	if _net_ctx != null:
		return (_net_ctx.keys as Dictionary).has(k)
	return Input.is_physical_key_pressed(k)


func _net_dev(src: String) -> int:
	match src:
		"pad1":
			return _pad_device()
		"pad2":
			return _pad2_real()
		"keys":
			return NET_KEYS
		"none":
			return -1
	return NET_DEV + src.get_slice(":", 0).substr(3).to_int() if src.begins_with("net") else -1


func _net_remote(src: String) -> Variant:
	if net == null or not src.begins_with("net"):
		return null
	return net.remote(src.get_slice(":", 0).substr(3).to_int())

func _net_begin(seat: int, ctx: Variant) -> void:
	_net_saved = [pad, pad2, keys, keyboard_setting, mouse_drift, key_mouse, keys_note_left]
	if seat == 1:
		var p0 := pad
		pad = pad2
		pad2 = p0
	keyboard_setting = true
	if ctx != null:
		keys = ctx.kt
		mouse_drift = ctx.drift
		keys_note_left = ctx.get("note_left", 0.0)
	_net_ctx = ctx
	sim.acting = pad.team_of(sim) if seat == 1 else -1


func _net_end(_seat: int, ctx: Variant) -> void:
	if ctx != null:
		ctx.drift = mouse_drift
		ctx.note_left = keys_note_left
	pad = _net_saved[0]
	pad2 = _net_saved[1]
	keys = _net_saved[2]
	keyboard_setting = _net_saved[3]
	mouse_drift = _net_saved[4]
	key_mouse = _net_saved[5]
	if ctx != null:
		keys_note_left = _net_saved[6]
	_net_ctx = null
	sim.acting = -1

func _steer_net(delta: float) -> void:
	var b := camera.global_transform.basis
	var hr := Vector3(b.x.x, 0, b.x.z)
	var hu := Vector3(-b.z.x, 0, -b.z.z)
	hr = hr.normalized() if hr.length() > 0.01 else Vector3(1, 0, 0)
	hu = hu.normalized() if hu.length() > 0.01 else Vector3(0, 0, -1)
	var seats := 2 if sim.two_players() else 1
	for seat in seats:
		var src: String = net_seats[seat]
		var g: Gamepad = pad if seat == 0 else pad2
		g.screen_right = hr
		g.screen_up = hu
		var left := Vector2.ZERO
		var right := Vector2.ZERO
		var lt := 0.0
		var rt := 0.0
		var v := Vector2.ZERO
		var ctx: Variant = _net_remote(src)
		if src.begins_with("pad"):
			var dev := _seat_device(seat)
			if dev >= 0 and calib.is_empty():
				var bd := _binds(dev)
				left = bd.stick(dev, "ls")
				right = bd.stick(dev, "rs")
				lt = bd.axis(dev, JOY_AXIS_TRIGGER_LEFT)
				rt = bd.axis(dev, JOY_AXIS_TRIGGER_RIGHT)
		elif src == "keys" or ctx != null:
			_net_begin(seat, ctx)
			var t := pad.team_of(sim)
			var arrows := (sim.offence != t and not sim.huddle_open and not sim.pull_aiming) or sim.seat_for(t) != null
			if _kp(KEY_W) or (arrows and _kp(KEY_UP)):
				v.y -= 1
			if _kp(KEY_S) or (arrows and _kp(KEY_DOWN)):
				v.y += 1
			if _kp(KEY_A) or (arrows and _kp(KEY_LEFT)):
				v.x -= 1
			if _kp(KEY_D) or (arrows and _kp(KEY_RIGHT)):
				v.x += 1
			var keys_o := sim.offence == t and not sim.huddle_open
			if keys_o:
				keys.apply(pad)
			lt = keys.lt() if keys_o else 0.0
			rt = keys.rt() if keys_o else 0.0
			if sim.huddle_open and _kp(KEY_B):
				sim.breathe(delta)
			if ctx != null:
				g.screen_right = ctx.ax_r
				g.screen_up = ctx.ax_u
			_net_end(seat, ctx)
		sim.acting = g.team_of(sim) if seat == 1 else -1
		g.update(sim, delta, left, right, false, v, lt, rt)
		sim.acting = -1
	_steer_markers(delta, true)

func _net_remote_event(r: Dictionary, ev: InputEvent) -> void:
	var hr: Variant = _human_of_src("net%d" % r.n)
	if ev is InputEventJoypadButton and ev.has_meta("pad"):
		hr = _human_of_src("net%d:p%d" % [r.n, int(ev.get_meta("pad"))])
	if picking:
		if hr != null:
			_pick_input(hr, ev)
		return
	if sim.multi():
		if hr != null and int(hr.seat) >= 0 and not (ev is InputEventKey and (ev as InputEventKey).physical_keycode in NET_LOCAL_KEYS) \
				and not menu.visible:
			_human_event(hr, ev)
		return
	var seat := net_seats.find("net%d" % r.n)
	if seat < 0 or (seat == 1 and not sim.two_players()):
		return
	if ev is InputEventKey and (ev as InputEventKey).physical_keycode in NET_LOCAL_KEYS:
		return
	if menu.visible or pad_win != null or not calib.is_empty() or intro != null or demo != null:
		return
	_net_begin(seat, r)
	_unhandled_input(ev)
	_net_end(seat, r)

func _net_cycle_seat(seat: int) -> void:
	var opts: Array = NET_SOURCES.duplicate()
	if seat == 0:
		opts.erase("none")
	var i := opts.find(net_seats[seat])
	net_seats[seat] = opts[(i + 1) % opts.size()]
	_net_apply_seats(true)


func _net_seat_name(src: String) -> String:
	match src:
		"pad1":
			return "pad 1"
		"pad2":
			return "pad 2"
		"keys":
			return "this keyboard"
		"none":
			return "the computer"
	var r: Variant = _net_remote(src)
	return (str(r.name) if r != null else "nobody yet") + " (" + src + ")"


func _net_apply_seats(say: bool) -> void:
	if net == null or not net.is_host():
		return
	two_pads = net_seats[1] != "none"
	if net_seats[1] == "none" and sim.human_team2 >= 0:
		sim.human_team2 = -1
		sim.switch_human()
	elif net_seats[1] != "none" and sim.human_team2 < 0 and sim.practice == "" and sim.human_team >= 0:
		_set_players(2)
	for r: Dictionary in net.remotes:
		r.full = true
	if say:
		sim.say("Seats: %s plays %s; %s plays %s" % [_net_seat_name(net_seats[0]), sim.names[maxi(sim.human_team, 0)],
				_net_seat_name(net_seats[1]), sim.names[1 - maxi(sim.human_team, 0)]])


func _net_view_for(r: Dictionary) -> Dictionary:
	var seat := net_seats.find("net%d" % r.n)
	var hv: Variant = _human_of_src("net%d" % r.n) if r.has("n") else null
	if r.has("n") and (hv == null or int(hv.seat) < 0):
		for d in 2:
			var hp: Variant = _human_of_src("net%d:p%d" % [r.n, d])
			if hp != null and int(hp.seat) >= 0:
				hv = hp
				break
	var alias := {"mypad": "pad2" if seat == 1 else "pad", "otherpad": "pad" if seat == 1 else "pad2",
			"mykeys": "keys%d" % maxi(seat, 0)}
	var me_text := ""
	if hv != null and sim.multi():
		var hi := humans.find(hv)
		alias = {"mypad": "g%d" % hi, "otherpad": "pad2" if hv.gp != pad2 else "pad", "mykeys": "k%d" % hi}
		seat = 0 if int(hv.seat) >= 0 else -1
		me_text = _human_seat_text(hv)
	return {"alias": alias, "me": me_text, "pk": _pick_view(hv), "me_pad": hv != null and _is_pad_human(hv), "hold": "g%d" % _hold_index(), "seat": seat, "tight": tight, "light": light, "tp": throw_paused, "note": r.get("note_left", 0.0),
			"status": net.status, "seats": "%s: %s   ·   %s: %s" % [sim.names[maxi(sim.human_team, 0)],
			_net_seat_name(net_seats[0]), sim.names[1 - maxi(sim.human_team, 0)], _net_seat_name(net_seats[1])]}

var _net_addrs: Array = []
func _net_local_addresses() -> Array:
	if _net_addrs.is_empty():
		for a: String in IP.get_local_addresses():
			if a.contains(":") or a.begins_with("127.") or a.begins_with("169.254."):
				continue
			_net_addrs.append(a)
		_net_addrs.sort_custom(func(x: String, y: String) -> bool: return x.begins_with("100.") and not y.begins_with("100."))
	return _net_addrs


func _net_keys_of(seat: int) -> KeyThrow:
	var r: Variant = _net_remote(net_seats[seat])
	return r.kt if r != null else keys


func _net_frame(delta: float) -> void:
	if net == null:
		if OS.get_environment("ULT_BOOT_TEST") != "" and Time.get_ticks_msec() > 4000 and not _net_booted:
			_net_booted = true
			net_address = OS.get_environment("ULT_BOOT_TEST")
			_net_reboot("join")
		return
	if OS.get_environment("ULT_NET_LOG") != "":
		_net_log_t += delta
		if _net_log_t >= 1.0:
			_net_log_t = 0.0
			var p0: PlayerState = sim.teams[0][0]
			print("NETLOG %s wall %.1f fps %d clock %.2f phase %d score %s holder %d p0 %s off %d h2 %d human %s" % [net.role, Time.get_ticks_msec() / 1000.0, Engine.get_frames_per_second(), sim.clock,
					sim.phase, sim.score, sim.holder.number if sim.holder != null else -1, str(p0.pos.snapped(Vector3.ONE * 0.01)),
					sim.offence, sim.human_team2, str(sim.human.pos.snapped(Vector3.ONE * 0.01)) + " #%d" % sim.human.number
					if sim.human != null else "-"])
			if net.is_host():
				print("NETLOG upnp: ", net.upnp_note, " addrs ", _net_local_addresses())
				var hs: Array = []
				for h: Dictionary in humans:
					var sp: PlayerState = sim.seat_player(int(h.seat)) if int(h.seat) >= 0 else null
					hs.append(("[ls %s steer %s] " % [str(_remote_pad(h).get("ls", Vector2.ZERO)), str(sp.steer.snapped(Vector3.ONE * 0.1)) if sp != null else "-"]
							if str(h.src).contains(":p") else "") + "%s=%s%s" % [h.name, _pick_text(h.pick) if picking else (_human_seat_text(h) if int(h.seat) >= 0 else "watch"),
							(" @" + str(sp.pos.snapped(Vector3.ONE * 0.1))) if sp != null else ""])
				print("NETLOG seats picking=%s multi=%s hum=%d %s | note %s | rings %s" % [picking, sim.multi(), sim._hum.size(), "; ".join(hs),
						_pick_note, str(humans.map(func(h): return _pick_text(h.ring) if not (h.ring as Dictionary).is_empty() else "-"))])
				if picking and OS.get_environment("ULT_PICK_GO") != "" and Time.get_ticks_msec() / 1000.0 > float(OS.get_environment("ULT_PICK_GO")):
					_pick_start()
			else:
				print("NETLOG poll %.2f ms" % (_net_poll_us / 1000.0))
		if net.is_client() and OS.get_environment("ULT_NET_DRIVE") != "":
			var now := Time.get_ticks_msec() / 1000.0
			var fake_ls := Vector2.ZERO
			for item in OS.get_environment("ULT_NET_DRIVE").split(","):
				var kn := item.get_slice("@", 0)
				var span := item.get_slice("@", 1).split("-")
				if kn.begins_with("PAD_"):
					var on := now >= float(span[0]) and now < float(span[1])
					var sticks := {"PAD_LX+": Vector2(1, 0), "PAD_LX-": Vector2(-1, 0), "PAD_LY-": Vector2(0, -1), "PAD_LY+": Vector2(0, 1)}
					if sticks.has(kn):
						if on:
							fake_ls = sticks[kn]
						continue
					var btn: int = {"PAD_A": JOY_BUTTON_A, "PAD_B": JOY_BUTTON_B, "PAD_START": JOY_BUTTON_START,
							"PAD_DUP": JOY_BUTTON_DPAD_UP, "PAD_DDOWN": JOY_BUTTON_DPAD_DOWN, "PAD_DLEFT": JOY_BUTTON_DPAD_LEFT,
							"PAD_DRIGHT": JOY_BUTTON_DPAD_RIGHT}.get(kn, -1)
					var key := "pad%d" % btn
					if btn >= 0 and on != _net_drive.has(key):
						if on:
							_net_drive[key] = true
						else:
							_net_drive.erase(key)
						net.send_pad_button(0, btn, on)
					continue
				var code := OS.find_keycode_from_string(kn)
				var want := now >= float(span[0]) and now < float(span[1])
				if want != _net_drive.has(code):
					var e := InputEventKey.new()
					e.physical_keycode = code
					e.keycode = code
					e.pressed = want
					if want:
						_net_drive[code] = true
					else:
						_net_drive.erase(code)
					_net_client_input(e)
			if OS.get_environment("ULT_NET_DRIVE").contains("PAD_"):
				net.send_pad_sticks(0, fake_ls, Vector2.ZERO, 0.0, 0.0)
		if OS.get_environment("ULT_NET_QUIT") != "" and Time.get_ticks_msec() / 1000.0 > float(OS.get_environment("ULT_NET_QUIT")):
			net.stop()
			_quit()
			return
	if net.is_host():
		net.beacon(delta)
		net.poll()
		_net_since += delta
		var roots := {"sim": sim, "pad": pad, "pad2": pad2, "keys0": _net_keys_of(0), "keys1": _net_keys_of(1)}
		for hi in humans.size():
			roots["g%d" % hi] = humans[hi].gp
			roots["k%d" % hi] = humans[hi].kt
		if net.host_send(_net_ticks, roots, _net_view_for, _net_since > 0.1):
			_net_since = 0.0
		_net_ticks = 0
		_net_label.text = "" if net.local else (("HOSTING at %s: nobody has joined yet" % ", ".join(_net_local_addresses().slice(0, 1))) \
				if net.remotes.is_empty() else "HOSTING: %d joined" % net.remotes.size())
		_pick_draw(_pick_view(_local_me()))
		return
	var _t0 := Time.get_ticks_usec()
	_ease_pre()
	net.poll({"sim": sim, "mypad": pad, "otherpad": pad2, "mykeys": keys})
	_ease_post(delta)
	_net_poll_us = 0.9 * _net_poll_us + 0.1 * float(Time.get_ticks_usec() - _t0)
	if _net_motion != null:
		net.send_event(_net_motion, _ground_point(_net_motion.position))
		_net_motion = null
	_net_pad_t -= delta
	if _net_pad_t <= 0.0:
		_net_pad_t = 1.0 / 30.0
		for d in 2:
			var dev := _pad_device() if d == 0 else _pad2_real()
			if dev < 0:
				continue
			var bd := _binds(dev)
			var st := [bd.stick(dev, "ls"), bd.stick(dev, "rs"), bd.axis(dev, JOY_AXIS_TRIGGER_LEFT), bd.axis(dev, JOY_AXIS_TRIGGER_RIGHT)]
			if st != _net_pad_last[d] or _net_pad_idle[d] > 1.0:
				net.send_pad_sticks(d, st[0], st[1], st[2], st[3])
				_net_pad_last[d] = st
				_net_pad_idle[d] = 0.0
			else:
				_net_pad_idle[d] += 1.0 / 30.0
	_net_cam_t -= delta
	if _net_cam_t <= 0.0 and camera != null:
		_net_cam_t = 0.1
		var b := camera.global_transform.basis
		var cr := Vector3(b.x.x, 0, b.x.z)
		var cu := Vector3(-b.z.x, 0, -b.z.z)
		if cr.length() > 0.01 and cu.length() > 0.01:
			net.send_cam(cr.normalized(), cu.normalized())
	var v: Dictionary = net.view
	if net.got_state:
		if not _net_ready:
			_net_ready = true
			casts_drawn = -1
			pickup_drawn = -1
			pitch_drawn = -1
			lines_drawn = [-1, -1]
		tight = bool(v.get("tight", false))
		throw_paused = bool(v.get("tp", false))
		keys_note_left = float(v.get("note", 0.0))
		if sim.pickup != _net_pickup:
			_net_pickup = sim.pickup
			_set_scene(sim.pickup)
		if str(v.get("light", light)) != light:
			light = str(v.light)
			_apply_light()
	_pick_draw(v.get("pk", {}))
	keyboard_setting = not bool(v.get("me_pad", false))
	if not net.connected:
		_net_label.text = net.status
		_net_label.add_theme_font_size_override("font_size", 22)
		return
	_net_label.add_theme_font_size_override("font_size", 16)
	if (v.get("pk", {}) as Dictionary).get("on", false):
		_net_label.text = "NETWORK: connected · choosing players    (Esc twice: leave)"
		return
	var seat := int(v.get("seat", -1))
	if str(v.get("me", "")) != "":
		_net_label.text = "NETWORK: %s · you: %s    (Esc twice: leave)" % ["connected" if net.got_state else net.status, v.me]
		return
	var you := "watching" if seat < 0 else ("you play " + str(sim.names[sim.human_team if seat == 0 else sim.human_team2])
			if sim.human_team >= 0 and (seat == 0 or sim.human_team2 >= 0) else "watching")
	_net_label.text = "NETWORK: %s · %s\n%s    (Esc twice: leave)" % [net.status if not net.got_state else "connected",
			you, str(v.get("seats", ""))]

func _net_client_input(raw: InputEvent) -> void:
	raw = _fkey_pad(raw)
	if help_box != null and help_box.visible:
		if (raw is InputEventKey or raw is InputEventMouseButton) and raw.is_pressed():
			_show_help(false)
		return
	if raw is InputEventKey and raw.pressed and not raw.echo:
		match (raw as InputEventKey).physical_keycode:
			KEY_ESCAPE:
				var now := Time.get_ticks_msec() / 1000.0
				if now - _net_esc_t < 2.0:
					_net_reboot("single")
				else:
					_net_esc_t = now
					_key_note("Esc again to leave the game")
				return
			KEY_SLASH:
				_show_help(true)
				return
			KEY_C:
				_next_cam()
				return
			KEY_I:
				card.visible = not card.visible
				return
	if raw is InputEventMouseMotion:
		if _net_motion == null:
			_net_motion = raw.duplicate()
		else:
			_net_motion.relative += (raw as InputEventMouseMotion).relative
			_net_motion.position = (raw as InputEventMouseMotion).position
		return
	if raw is InputEventKey or raw is InputEventMouseButton:
		var at: Vector2 = (raw as InputEventMouse).position if raw is InputEventMouse else get_viewport().get_mouse_position()
		net.send_event(raw, _ground_point(at))
		return
	if raw is InputEventJoypadButton:
		var d := 0 if raw.device == _pad_device() else (1 if raw.device == _pad2_real() else -1)
		if d < 0:
			return
		var ev: InputEvent = _binds(raw.device).translate(raw)
		if ev is InputEventJoypadButton:
			net.send_pad_button(d, ev.button_index, ev.pressed)

func _humans_sync() -> void:
	if net == null or not net.is_host():
		return
	var want: Array = []
	if not _roster.is_empty():
		for e: Dictionary in _roster:
			if not str(e.src).begins_with("net") and (e.src != "pad1" or _pad_device() >= 0) \
					and (e.src != "pad2" or _pad2_real() >= 0):
				want.append([e.src, e.name])
	else:
		if _pad_device() >= 0:
			want.append(["pad1", "pad 1"])
		if _pad2_real() >= 0:
			want.append(["pad2", "pad 2"])
		want.append(["keys", "this keyboard"])
	for r: Dictionary in net.remotes:
		want.append(["net%d" % r.n, str(r.name)])
		for d: int in (r.get("pads", {}) as Dictionary).keys():
			want.append(["net%d:p%d" % [r.n, d], "%s pad %d" % [r.name, d + 1]])
	var old := {}
	for h: Dictionary in humans:
		old[h.src] = h
	humans = []
	var locals := 0
	for w: Array in want:
		var h: Dictionary = old.get(w[0], {})
		if h.is_empty():
			h = {"src": w[0], "pick": {}, "ring": {}, "seat": -1, "flick": false, "drift": 0.0, "note_left": 0.0}
		h.name = w[1]
		h.r = _net_remote(w[0])
		if not str(w[0]).begins_with("net"):
			h.gp = pad if locals == 0 else (pad2 if locals == 1 else h.get("gp", Gamepad.new()))
			h.kt = keys if locals == 0 else h.get("kt", KeyThrow.new())
			locals += 1
		else:
			if not h.has("gp") or h.gp == pad or h.gp == pad2:
				h.gp = Gamepad.new()
			if str(w[0]).contains(":p"):
				h.kt = h.get("kt", KeyThrow.new())
			else:
				h.kt = h.r.kt if h.r != null else h.get("kt", KeyThrow.new())
		h.col = PICK_COLS[humans.size() % PICK_COLS.size()]
		h.lead = h.src
		humans.append(h)
	var here := {}
	for h: Dictionary in humans:
		if h.src in ["pad1", "pad2", "keys"]:
			here[h.src] = h
	for g: Array in (LOCAL_GROUPS[local_groups].groups if _roster.is_empty() else []):
		var in_g: Array = g.filter(func(s: String) -> bool: return here.has(s))
		if in_g.is_empty():
			continue
		(here[in_g[0]] as Dictionary).name = " + ".join(in_g.map(func(s: String) -> String: return str(here[s].name)))
		for s: String in in_g:
			(here[s] as Dictionary).lead = in_g[0]

func _lead(h: Dictionary) -> Dictionary:
	var l: Variant = _human_of_src(str(h.get("lead", h.src)))
	return l if l != null else h


func _is_follower(h: Dictionary) -> bool:
	return str(h.get("lead", h.src)) != str(h.src)


func _is_pad_human(h: Dictionary) -> bool:
	return str(h.src).begins_with("pad") or str(h.src).contains(":p")

func _remote_pad(h: Dictionary) -> Dictionary:
	if h.r == null:
		return {}
	return (h.r.get("pads", {}) as Dictionary).get(str(h.src).get_slice(":p", 1).to_int(), {})


func _human_of_src(src: String) -> Variant:
	for h: Dictionary in humans:
		if h.src == src:
			return h
	return null

func _human_local(raw: InputEvent) -> Variant:
	if raw is InputEventJoypadButton or raw is InputEventJoypadMotion:
		if raw.device == _pad_device():
			return _human_of_src("pad1")
		if raw.device == _pad2_real():
			return _human_of_src("pad2")
		return null
	if raw is InputEventKey or raw is InputEventMouse:
		return _human_of_src("keys")
	return null

func _ctx_begin(h: Dictionary) -> void:
	_ctx_h = h
	_net_saved = [pad, pad2, keys, keyboard_setting, mouse_drift, key_mouse, keys_note_left]
	pad = h.gp
	keys = h.kt
	keyboard_setting = not _is_pad_human(h)
	mouse_drift = float(h.drift)
	keys_note_left = float(h.note_left)
	_net_ctx = h.r if not _is_pad_human(h) else null
	if sim.multi() and int(h.seat) >= 0:
		sim.seat_in(int(h.seat))
	else:
		sim.acting = (h.gp as Gamepad).team_of(sim)


func _ctx_end(h: Dictionary) -> void:
	_ctx_h = null
	h.drift = mouse_drift
	h.note_left = keys_note_left
	pad = _net_saved[0]
	pad2 = _net_saved[1]
	keys = _net_saved[2]
	keyboard_setting = _net_saved[3]
	mouse_drift = _net_saved[4]
	key_mouse = _net_saved[5]
	keys_note_left = _net_saved[6]
	_net_ctx = null
	if sim.multi():
		sim.seat_out()
	else:
		sim.acting = -1

func _human_event(h: Dictionary, raw: InputEvent) -> void:
	if not sim.seat_plays(int(h.seat)) and not sim.huddle_open:
		return
	if raw is InputEventJoypadMotion:
		return
	if (raw is InputEventKey or raw is InputEventMouseButton or raw is InputEventJoypadButton) and raw.is_pressed():
		_group_active[str(h.get("lead", h.src))] = h.src
	_net_local_busy = true
	_ctx_begin(h)
	_unhandled_input(raw)
	_ctx_end(h)
	_net_local_busy = false

func _keys_vec(delta: float) -> Array:
	var v := Vector2.ZERO
	var t := pad.team_of(sim)
	var arrows := (sim.offence != t and not sim.huddle_open and not sim.pull_aiming) or sim.seat_for(t) != null
	if sim.multi() and sim.cur_seat >= 0:
		var me := sim.seat_player(sim.cur_seat)
		arrows = arrows or (me != null and me != sim.holder and not sim.huddle_open and not sim.pull_aiming)
	if _kp(KEY_W) or (arrows and _kp(KEY_UP)):
		v.y -= 1
	if _kp(KEY_S) or (arrows and _kp(KEY_DOWN)):
		v.y += 1
	if _kp(KEY_A) or (arrows and _kp(KEY_LEFT)):
		v.x -= 1
	if _kp(KEY_D) or (arrows and _kp(KEY_RIGHT)):
		v.x += 1
	var keys_o := sim.offence == t and not sim.huddle_open
	if keys_o:
		keys.apply(pad)
	if sim.huddle_open and _kp(KEY_B):
		sim.breathe(delta)
	return [v, keys.lt() if keys_o else 0.0, keys.rt() if keys_o else 0.0]

func _steer_seats(delta: float) -> void:
	var b := camera.global_transform.basis
	var hr := Vector3(b.x.x, 0, b.x.z)
	var hu := Vector3(-b.z.x, 0, -b.z.z)
	hr = hr.normalized() if hr.length() > 0.01 else Vector3(1, 0, 0)
	hu = hu.normalized() if hu.length() > 0.01 else Vector3(0, 0, -1)
	for h: Dictionary in humans:
		var si := int(h.seat)
		if si < 0 or not sim.seat_plays(si):
			continue
		var g: Gamepad = h.gp
		g.screen_right = hr
		g.screen_up = hu
		if cam2 != null and _view2_h != null and si < sim.seats.size() and _view2_h.seat >= 0 \
				and int(sim.seats[si].team) == int(sim.seats[int(_view2_h.seat)].team) and not str(h.src).begins_with("net"):
			var b2 := cam2.global_transform.basis
			var r2 := Vector3(b2.x.x, 0, b2.x.z)
			var u2 := Vector3(-b2.z.x, 0, -b2.z.z)
			g.screen_right = r2.normalized() if r2.length() > 0.01 else hr
			g.screen_up = u2.normalized() if u2.length() > 0.01 else hu
		var left := Vector2.ZERO
		var right := Vector2.ZERO
		var lt := 0.0
		var rt := 0.0
		var v := Vector2.ZERO
		if str(h.src).begins_with("pad"):
			var dev := _pad_device() if h.src == "pad1" else _pad2_real()
			if dev >= 0 and calib.is_empty():
				var bd := _binds(dev)
				left = bd.stick(dev, "ls")
				right = bd.stick(dev, "rs")
				lt = bd.axis(dev, JOY_AXIS_TRIGGER_LEFT)
				rt = bd.axis(dev, JOY_AXIS_TRIGGER_RIGHT)
		elif _is_pad_human(h):
			var st: Dictionary = _remote_pad(h)
			left = st.get("ls", Vector2.ZERO)
			right = st.get("rs", Vector2.ZERO)
			lt = float(st.get("lt", 0.0))
			rt = float(st.get("rt", 0.0))
			if h.r != null:
				g.screen_right = h.r.ax_r
				g.screen_up = h.r.ax_u
		else:
			_ctx_begin(h)
			var kv := _keys_vec(delta)
			_ctx_end(h)
			v = kv[0]
			lt = kv[1]
			rt = kv[2]
			if h.r != null:
				g.screen_right = h.r.ax_r
				g.screen_up = h.r.ax_u
		var lead := str(h.get("lead", h.src))
		if left.length() > 0.25 or right.length() > 0.25 or v != Vector2.ZERO or lt > 0.1 or rt > 0.1:
			_group_active[lead] = h.src
		if str(_group_active.get(lead, lead)) != str(h.src):
			continue
		sim.seat_in(si)
		g.update(sim, delta, left, right, false, v, lt, rt)
		sim.seat_out()
	_steer_markers(delta, true)

func _hold_pad() -> Gamepad:
	if net != null and net.is_client():
		var o: Object = net.mirror.root(str(net.view.get("hold", "")))
		return o as Gamepad
	var i := _hold_index()
	return humans[i].gp if i >= 0 else null


func _hold_index() -> int:
	var s := sim.seat_of(sim.holder)
	if s < 0:
		return -1
	for i in humans.size():
		if int(humans[i].seat) == s:
			return i
	return -1


func _human_seat_text(h: Dictionary) -> String:
	if int(h.seat) < 0:
		return "watching"
	var e: Dictionary = sim.seats[int(h.seat)]
	var num: int = (sim.teams[int(e.team)][int(e.slot)] as PlayerState).number
	if e.line != "both" and sim.lines[int(e.team)].size() > 1:
		num = int(sim.lines[int(e.team)][0 if e.line == "o" else 1][int(e.slot)].number)
	var line: String = {"o": "O line", "d": "D line", "both": "every point"}[e.line]
	return "%s #%d, %s%s" % [sim.names[int(e.team)], num, line, "" if sim.seat_plays(int(h.seat)) else " (resting this point)"]


func _humans_line() -> String:
	var parts: Array = []
	for h: Dictionary in humans:
		if _is_follower(h):
			continue
		var what := "watching"
		if picking and not (h.pick as Dictionary).is_empty():
			what = _pick_text(h.pick)
		elif not picking and int(h.seat) >= 0:
			what = _human_seat_text(h)
		elif not picking and not sim.multi() and net_seats.find(h.src) >= 0:
			var k := net_seats.find(h.src)
			var tm := sim.human_team if k == 0 else sim.human_team2
			if tm >= 0:
				what = "plays " + str(sim.names[tm])
		parts.append("%s: %s" % [h.name, what])
	return "   ·   ".join(parts) + ("    (G or Start: begin)" if picking else "")

func _pick_mode() -> String:
	if sim.pickup:
		return "pickup"
	return "match" if sim.practice == "" else "practice"


func _pick_open() -> void:
	_humans_sync()
	if not picking:
		_pick_huddle = sim.huddle_open
		sim.huddle_open = false
	picking = true
	cam_mode = CAMERAS.find("end")
	var can := _pickables()
	for h: Dictionary in humans:
		h.ring = {}
		if _is_follower(h):
			h.pick = {}
		if not (h.pick as Dictionary).is_empty() and not can.any(func(e: Dictionary) -> bool: return _pick_same(h.pick, e)):
			h.pick = {}
	_pick_note = ""
	if sim.multi():
		sim.seats = []
		sim.refresh_seats()
	if _pick_mode() == "practice" and sim.practice == _pick_practice and _pick_practice != "" \
			and humans.filter(func(h: Dictionary) -> bool: return not _is_follower(h) and not (h.pick as Dictionary).is_empty()).size() >= 2:
		(func() -> void: if picking: _pick_start()).call_deferred()
		return
	if OS.get_environment("ULT_PICK_AUTO") != "":
		var can2 := _pickables()
		var k := 0
		for h: Dictionary in humans:
			if _is_follower(h):
				continue
			var side: Array = can2.filter(func(e: Dictionary) -> bool: return int(e.team) == k % 2)
			if side.size() > 2 + k / 2:
				h.pick = side[2 + k / 2]
			k += 1
		get_tree().create_timer(1.0).timeout.connect(_pick_start)

func _pickables() -> Array:
	var out: Array = []
	var mode := _pick_mode()
	for t in 2:
		for i in UltimateMatch.PLAYERS:
			var p: PlayerState = sim.teams[t][i]
			if p.benched:
				continue
			out.append({"team": t, "slot": i, "line": "o" if mode == "match" else "both"})
	if mode == "match" and subs.size() == 2 * UltimateMatch.PLAYERS:
		for k in subs.size():
			out.append({"team": k / UltimateMatch.PLAYERS, "slot": k % UltimateMatch.PLAYERS, "line": "d"})
	return out


func _pick_pos(e: Dictionary) -> Vector3:
	if e.is_empty():
		return Vector3.ZERO
	if e.line == "d" and subs.size() == 2 * UltimateMatch.PLAYERS:
		return (subs[int(e.team) * UltimateMatch.PLAYERS + int(e.slot)] as Node3D).position
	return (sim.teams[int(e.team)][int(e.slot)] as PlayerState).pos


func _pick_same(a: Dictionary, b: Dictionary) -> bool:
	return not a.is_empty() and not b.is_empty() and int(a.team) == int(b.team) and int(a.slot) == int(b.slot) \
			and str(a.line) == str(b.line)


func _pick_text(e: Dictionary) -> String:
	if e.is_empty():
		return "watching"
	var num: int = (sim.teams[int(e.team)][int(e.slot)] as PlayerState).number
	if e.line == "d" and int(e.team) < 2:
		var bn: Array = sim.bench_numbers(int(e.team))
		num = int(bn[int(e.slot)]) if int(e.slot) < bn.size() else num
	var where: String = {"o": " O line", "d": " D line", "both": ""}[e.line]
	return "%s #%d%s" % [sim.names[int(e.team)], num, where]


func _pick_nearest(at: Vector3, within: float, h: Variant = null) -> Dictionary:
	var best := {}
	var bd := within
	for e: Dictionary in _pickables():
		if h != null and _pick_taken(e, h):
			continue
		var d := Vector3(at.x, 0, at.z).distance_to(Vector3(_pick_pos(e).x, 0, _pick_pos(e).z))
		if d < bd:
			bd = d
			best = e
	return best

func _pick_move(h: Dictionary, dir: Vector2) -> void:
	var g: Gamepad = h.gp
	var r: Variant = h.r
	var sr: Vector3 = r.ax_r if r != null else g.screen_right
	var su: Vector3 = r.ax_u if r != null else g.screen_up
	if r == null:
		var b := camera.global_transform.basis
		sr = Vector3(b.x.x, 0, b.x.z).normalized()
		su = Vector3(-b.z.x, 0, -b.z.z).normalized()
	var want := (sr * dir.x - su * dir.y).normalized()
	var from := _pick_pos(h.ring) if not (h.ring as Dictionary).is_empty() else Vector3.ZERO
	if (h.ring as Dictionary).is_empty():
		h.ring = _pick_nearest(from, 1e9, h)
		return
	var best := {}
	var bs := 1e9
	for e: Dictionary in _pickables():
		if _pick_same(e, h.ring) or _pick_taken(e, h):
			continue
		var to := _pick_pos(e) - from
		to.y = 0
		var d := to.length()
		if d < 0.1:
			continue
		var c := to.normalized().dot(want)
		if c < 0.5:
			continue
		var score := d * (2.0 - c)
		if score < bs:
			bs = score
			best = e
	if not best.is_empty():
		h.ring = best

func _pick_taken(e: Dictionary, h: Dictionary) -> bool:
	for o: Dictionary in humans:
		if o != h and not _is_follower(o) and _pick_same(o.pick, e):
			return true
	return false


func _pick_take(h: Dictionary) -> void:
	var e: Dictionary = h.ring
	if e.is_empty():
		return
	for o: Dictionary in humans:
		if o != h and _pick_same(o.pick, e):
			_pick_note = "%s is taken" % _pick_text(e)
			return
	h.pick = e.duplicate()
	_pick_note = "%s: %s" % [h.name, _pick_text(e)]

func _pick_input(h: Dictionary, raw: InputEvent) -> void:
	if raw is InputEventMouseMotion or (raw is InputEventMouseButton and raw.pressed and raw.button_index == MOUSE_BUTTON_LEFT):
		var was: Variant = _net_ctx
		_net_ctx = h.r
		var at: Variant = _ground_point((raw as InputEventMouse).position)
		_net_ctx = was
		if at != null:
			var near := _pick_nearest(at, 3.0, h)
			if not near.is_empty():
				h.ring = near
		if raw is InputEventMouseButton:
			_pick_take(h)
		return
	if raw is InputEventKey and raw.pressed and not raw.echo:
		match (raw as InputEventKey).physical_keycode:
			KEY_UP:
				_pick_move(h, Vector2(0, -1))
			KEY_DOWN:
				_pick_move(h, Vector2(0, 1))
			KEY_LEFT:
				_pick_move(h, Vector2(-1, 0))
			KEY_RIGHT:
				_pick_move(h, Vector2(1, 0))
			KEY_ENTER, KEY_KP_ENTER, KEY_SPACE:
				if (h.ring as Dictionary).is_empty():
					_pick_move(h, Vector2.ZERO)
				_pick_take(h)
			KEY_BACKSPACE, KEY_DELETE:
				h.pick = {}
			KEY_G:
				if h.r == null:
					_pick_start()
		return
	if raw is InputEventJoypadButton and raw.pressed:
		var ev: InputEvent = _binds(raw.device).translate(raw) if raw.device < NetPlay.NET_DEV_BASE else raw
		if ev == null or not ev is InputEventJoypadButton:
			return
		match ev.button_index:
			JOY_BUTTON_DPAD_UP:
				_pick_move(h, Vector2(0, -1))
			JOY_BUTTON_DPAD_DOWN:
				_pick_move(h, Vector2(0, 1))
			JOY_BUTTON_DPAD_LEFT:
				_pick_move(h, Vector2(-1, 0))
			JOY_BUTTON_DPAD_RIGHT:
				_pick_move(h, Vector2(1, 0))
			JOY_BUTTON_A:
				if (h.ring as Dictionary).is_empty():
					_pick_move(h, Vector2.ZERO)
				_pick_take(h)
			JOY_BUTTON_B:
				h.pick = {}
			JOY_BUTTON_START:
				_pick_start()

func _pick_sticks() -> void:
	for h: Dictionary in humans:
		if not _is_pad_human(h):
			continue
		var l := Vector2.ZERO
		if str(h.src).contains(":p"):
			l = _remote_pad(h).get("ls", Vector2.ZERO)
		else:
			var dev := _pad_device() if h.src == "pad1" else _pad2_real()
			if dev < 0:
				continue
			l = _binds(dev).stick(dev, "ls")
		if l.length() > 0.6 and not h.flick:
			_pick_move(_lead(h), l.normalized())
		h.flick = l.length() > 0.3

func _pick_start() -> void:
	if not picking:
		return
	picking = false
	_pick_practice = sim.practice if _pick_mode() == "practice" else ""
	sim.huddle_open = _pick_huddle and sim.phase == UltimateMatch.Phase.LINE_UP
	_pick_note = ""
	var mode := _pick_mode()
	for h: Dictionary in humans:
		h.seat = -1
		(h.gp as Gamepad).team = -1
	var seats: Array = []
	var teams_in := [false, false]
	_group_active = {}
	for h: Dictionary in humans:
		if _is_follower(h):
			h.pick = {}
		if not (h.pick as Dictionary).is_empty():
			teams_in[int(h.pick.team)] = true
	if mode == "practice" and (teams_in[0] or teams_in[1]):
		sim.seats = []
		sim.practice_two = teams_in[0] and teams_in[1] and sim.practice in UltimateMatch.TWO_PRACTICES
		sim.start_practice(sim.practice)
	for h: Dictionary in humans:
		if (h.pick as Dictionary).is_empty():
			continue
		h.seat = seats.size()
		seats.append({"team": int(h.pick.team), "slot": int(h.pick.slot), "line": str(h.pick.line)})
		(h.gp as Gamepad).team = int(h.pick.team)
		(h.gp as Gamepad).scheme = pad.scheme
		(h.gp as Gamepad).show_path = pad.show_path
	for h: Dictionary in humans:
		if _is_follower(h):
			var l := _lead(h)
			h.seat = int(l.seat)
			if h.seat >= 0:
				(h.gp as Gamepad).team = int(l.pick.team)
				(h.gp as Gamepad).scheme = pad.scheme
				(h.gp as Gamepad).show_path = pad.show_path
	if mode == "practice":
		var ht := maxi(sim.human_team, 0)
		sim.human_team = ht
		sim.human_team2 = (1 - ht) if teams_in[1 - ht] else -1
	else:
		sim.human_team = 0 if teams_in[0] else (1 if teams_in[1] else -1)
		sim.human_team2 = 1 if teams_in[0] and teams_in[1] else -1
	if mode == "match":
		sim.own_want = true
	sim.seats = seats
	sim.refresh_seats()
	sim.switch_human()
	lines_drawn = [-1, -1]
	pad.paused = false
	cam_mode = CAMERAS.find("end")
	if net != null:
		for r: Dictionary in net.remotes:
			r.full = true
	sim.say("Play: " + _humans_line())

func _pick_view(me: Variant) -> Dictionary:
	var marks: Array = []
	for h: Dictionary in humans:
		if _is_follower(h):
			continue
		var mine: bool = me != null and (h == me or _lead(me) == h)
		if picking:
			if not (h.pick as Dictionary).is_empty():
				marks.append({"e": h.pick, "col": h.col, "name": h.name, "kind": "pick", "me": mine})
			if not (h.ring as Dictionary).is_empty() and not _pick_same(h.ring, h.pick):
				marks.append({"e": h.ring, "col": h.col, "name": h.name, "kind": "point", "me": mine})
		elif int(h.seat) >= 0 and int(h.seat) < sim.seats.size():
			var e: Dictionary = sim.seats[int(h.seat)]
			var plays := sim.seat_plays(int(h.seat))
			marks.append({"e": {"team": e.team, "slot": e.slot, "line": "d" if not plays and e.line != "both" else "o"},
					"col": h.col, "name": h.name, "kind": "seat" if plays else "rest", "me": mine})
	var legend: Array = []
	for h: Dictionary in humans:
		if _is_follower(h):
			continue
		var what := "watching"
		if picking and not (h.pick as Dictionary).is_empty():
			what = _pick_text(h.pick)
		elif not picking and int(h.seat) >= 0:
			what = _human_seat_text(h)
		legend.append({"name": h.name, "col": h.col, "what": what, "me": me != null and (h == me or _lead(me) == h)})
	return {"on": picking, "mode": _pick_mode(), "marks": marks, "legend": legend, "note": _pick_note}

func _pick_draw(pk: Dictionary) -> void:
	var used := 0
	var map_marks: Array = []
	var marks: Array = pk.get("marks", [])
	var pulse := 0.85 + 0.15 * sin(Time.get_ticks_msec() / 160.0)
	for m: Dictionary in marks:
		var at := _pick_pos(m.e)
		var col: Color = m.col
		match str(m.kind):
			"point":
				_pick_node(used, at, Color(col, 0.75), "", 0.75 * pulse)
			"pick":
				_pick_node(used, at, col, str(m.name), 1.0)
			"seat":
				_pick_node(used, at, col, "", 1.0 if not m.me else 1.0 + 0.12 * pulse)
			"rest":
				_pick_node(used, at, Color(col, 0.8), str(m.name), 0.9)
		used += 1
		map_marks.append({"pos": at, "col": col, "filled": str(m.kind) != "point", "me": m.me})
	for i in range(used, _pick_nodes.size()):
		(_pick_nodes[i][0] as Node3D).visible = false
		(_pick_nodes[i][1] as Node3D).visible = false
	play_hud.marks = map_marks
	var legend: Array = pk.get("legend", [])
	if _pick_label == null:
		_pick_label = RichTextLabel.new()
		_pick_label.bbcode_enabled = true
		_pick_label.fit_content = true
		_pick_label.scroll_active = false
		_pick_label.anchor_left = 1.0
		_pick_label.anchor_right = 1.0
		_pick_label.position = Vector2(-330, 70)
		_pick_label.size = Vector2(320, 10)
		_pick_label.add_theme_font_size_override("normal_font_size", 15)
		_pick_label.add_theme_color_override("font_outline_color", Color.BLACK)
		_pick_label.add_theme_constant_override("outline_size", 5)
		pad_home.add_child(_pick_label)
	_pick_label.visible = not legend.is_empty()
	var txt := ""
	for e: Dictionary in legend:
		txt += "[color=#%s]●[/color] %s%s\n" % [(e.col as Color).to_html(false), "[b]" + str(e.name) + "[/b]" if e.me else str(e.name),
				(": " + str(e.what)) if pk.get("on", false) else ""]
	_pick_label.text = txt
	if pk.get("on", false):
		_pick_hint.visible = true
		_pick_hint.text = "CHOOSE YOUR PLAYER  ·  A / click: take  ·  Start / G: play" + ("\n" + str(pk.get("note", ""))
				if str(pk.get("note", "")) != "" else "")
	else:
		_pick_hint.visible = false


func _pick_node(i: int, at: Vector3, col: Color, text: String, size: float) -> void:
	while _pick_nodes.size() <= i:
		var ring := MeshInstance3D.new()
		var tm := TorusMesh.new()
		tm.inner_radius = 0.75
		tm.outer_radius = 0.95
		ring.mesh = tm
		ring.material_override = _material(Color.WHITE, true)
		add_child(ring)
		var lb := Label3D.new()
		lb.billboard = BaseMaterial3D.BILLBOARD_ENABLED
		lb.font_size = 48
		lb.outline_size = 10
		lb.no_depth_test = true
		add_child(lb)
		_pick_nodes.append([ring, lb])
	var rg: MeshInstance3D = _pick_nodes[i][0]
	var lb2: Label3D = _pick_nodes[i][1]
	rg.visible = true
	rg.position = Vector3(at.x, 0.05, at.z)
	rg.scale = Vector3.ONE * size
	(rg.material_override as StandardMaterial3D).albedo_color = col
	lb2.visible = text != ""
	lb2.text = text
	lb2.modulate = col
	lb2.position = Vector3(at.x, 2.6, at.z)

const END_PITCH := 58.0
const END_FOV := 50.0
const END_MARGIN := 6.0
var _end_dist := 60.0
var _end_shift := 0.0

func _local_me() -> Variant:
	for h: Dictionary in humans:
		if int(h.seat) >= 0 and not str(h.src).begins_with("net"):
			return h
	return null


func _view_team() -> int:
	if net != null and net.is_client():
		return pad.team if pad.team >= 0 else 0
	for h: Dictionary in humans:
		if int(h.seat) >= 0 and not str(h.src).begins_with("net"):
			return int((h.gp as Gamepad).team)
	return maxi(sim.human_team, 0)


func _end_camera(delta: float, snap: bool) -> void:
	_end_cam(camera, _view_team(), _end_main, delta, snap, get_viewport().get_visible_rect().size)
	cam_focus = _end_main.focus
	cam_pos = camera.position


var _end_main := {}
var _over_shots := {}

const END_UP := 6.7
const END_BACK := 8.0
const END_SPREAD := 8.0
const END_AHEAD := 26.0
const END_FOV2 := 42.0
const END_KEEP_MAX := 10.0


func _end_cam(cam: Camera3D, t: int, st: Dictionary, delta: float, snap: bool, _vr: Vector2) -> void:
	var tm := maxi(t, 0)
	var d := float(sim.dir[tm])
	var sum := Vector3.ZERO
	var n := 0
	for p: PlayerState in sim.teams[tm]:
		if p.benched:
			continue
		sum += p.pos
		n += 1
	var mid := sum / maxf(n, 1)
	var back_x := mid.x * d - END_SPREAD
	var z := mid.z
	var own: Array = _local_spots(tm)
	if not own.is_empty():
		var oz := 0.0
		for q: Vector3 in own:
			back_x = minf(back_x, q.x * d - 5.0)
			oz += q.z
		z = lerpf(z, oz / own.size(), 0.5)
	var focus := Vector3(back_x * d, 0, clampf(z, -Field.HALF_W + 8.0, Field.HALF_W - 8.0))
	var f0: Vector3 = st.get("focus", focus)
	var fnow := focus if snap or not st.has("focus") else f0.lerp(focus, clampf(delta * 1.5, 0.0, 1.0))
	st["focus"] = fnow
	cam.fov = END_FOV2
	cam.position = fnow + Vector3(-d * END_BACK, END_UP, 0)
	cam.look_at(fnow + Vector3(d * END_AHEAD, 0, 0), Vector3.UP)

func _upfield_cam(cam: Camera3D, t: int, st: Dictionary, delta: float, snap: bool) -> void:
	var d := float(sim.dir[maxi(t, 0)])
	var play := Vector3(sim.holder.pos.x, 0, sim.holder.pos.z) if sim.holder != null else Vector3(sim.disc.pos.x, 0, sim.disc.pos.z)
	var f0: Vector3 = st.get("ufocus", play)
	var f := play if snap else f0.lerp(play, clampf(delta * 2.0, 0.0, 1.0))
	st["ufocus"] = f
	var back: float = UP_BACK[1]
	cam.fov = 55.0
	cam.position = f + Vector3(-d * back, back * UP_RISE, 0)
	cam.look_at(f + Vector3(d * back * UP_AHEAD, 0, 0))

func _local_spots(t: int) -> Array:
	var out: Array = []
	for e: Dictionary in _controlled():
		if not e.local or (t >= 0 and int(e.team) != t):
			continue
		var p: PlayerState = e.p
		out.append(Vector3(p.pos.x, 0.05, p.pos.z))
		out.append(Vector3(p.pos.x, p.height + 0.3, p.pos.z))
	return out

func _keep_in_view(cam: Camera3D, pts: Array, st: Dictionary, delta: float, vr: Vector2, cap := 120.0) -> void:
	var keep: float = st.get("keep", 0.0)
	var back := cam.global_transform.basis.z
	cam.position += back * keep
	if pts.is_empty():
		st["keep"] = lerpf(keep, 0.0, clampf(delta * 1.5, 0.0, 1.0))
		return
	var worst := 0.0
	for q: Vector3 in pts:
		if cam.is_position_behind(q):
			worst = 2.0
			continue
		var sp := cam.unproject_position(q)
		worst = maxf(worst, maxf(absf(sp.x - vr.x * 0.5) / (vr.x * 0.5 * 0.92), absf(sp.y - vr.y * 0.5) / (vr.y * 0.5 * 0.88)))
	var want := keep
	if worst > 1.0:
		want = keep + clampf((worst - 1.0) * 40.0, 2.0, 30.0)
	elif worst < 0.75:
		want = maxf(0.0, keep - 6.0)
	st["keep"] = clampf(lerpf(keep, want, clampf(delta * 3.0, 0.0, 1.0)), 0.0, cap)

func _controlled() -> Array:
	var out: Array = []
	if sim.multi() and not humans.is_empty():
		for h: Dictionary in humans:
			if _is_follower(h) or int(h.seat) < 0 or int(h.seat) >= sim.seats.size():
				continue
			var p := sim.seat_player(int(h.seat))
			if p != null and not p.benched:
				out.append({"p": p, "name": str(h.name), "team": p.team, "local": not str(h.src).begins_with("net"),
						"src": str(h.src)})
				for f: Dictionary in humans:
					if f != h and _is_follower(f) and _lead(f) == h:
						out.append({"p": p, "name": str(h.name), "team": p.team, "local": true, "src": str(f.src), "dup": true})
		return out
	if sim.human_team >= 0:
		var p := _head_player(sim.human_team)
		if p != null and not p.benched:
			out.append({"p": p, "name": _solo_name(0), "team": p.team, "local": true, "src": "keys"})
			out.append({"p": p, "name": _solo_name(0), "team": p.team, "local": true, "src": "pad1", "dup": true})
	if sim.two_players():
		var p2 := _head_player(sim.human_team2)
		if p2 != null and not p2.benched:
			out.append({"p": p2, "name": _solo_name(1), "team": p2.team, "local": true, "src": "pad2"})
	return out

func _solo_name(seat: int) -> String:
	if seat == 0 and _roster.size() == 1:
		return str(_roster[0].name)
	var src := "pad2" if seat == 1 else ("keys" if keyboard and not pad_live else "pad1")
	return str(callsigns.get(src, _host_callsign() if seat == 0 else "Player 2"))

var _name_nodes: Array = []

func _names_held() -> Array:
	var out: Array = []
	if menu.visible or (_text_box != null and _text_box.visible) or (lobby != null and lobby.visible):
		return out
	if OS.get_environment("ULT_NAMES") != "":
		return ["keys", "pad1", "pad2"]
	if Input.is_physical_key_pressed(KEY_N) and not (sim.huddle_open and sim.human_answers()):
		out.append("keys")
	var devs := [_pad_device(), _pad2_real()]
	for i in 2:
		var d: int = devs[i]
		if d >= 0 and _binds(d).pressed(d, JOY_BUTTON_LEFT_STICK) and _binds(d).pressed(d, JOY_BUTTON_RIGHT_STICK):
			out.append("pad%d" % (i + 1))
	return out


func _update_names() -> void:
	var asked: Array = _names_held() if not replay.playing else []
	var seen := {}
	var list: Array = []
	for e: Dictionary in _controlled():
		if asked.has(str(e.get("src", ""))) and not seen.has(e.p):
			seen[e.p] = true
			list.append(e)
	var cols := _team_cols()
	while _name_nodes.size() < list.size():
		var lb := Label3D.new()
		lb.billboard = BaseMaterial3D.BILLBOARD_ENABLED
		lb.font_size = 64
		lb.outline_size = 14
		lb.no_depth_test = true
		lb.fixed_size = true
		lb.pixel_size = 0.0007
		lb.offset = Vector2(0, 50)
		add_child(lb)
		_name_nodes.append(lb)
	for i in _name_nodes.size():
		var lb: Label3D = _name_nodes[i]
		lb.visible = i < list.size()
		if not lb.visible:
			continue
		var e: Dictionary = list[i]
		var p: PlayerState = e.p
		var c: Color = cols[int(e.team)]
		lb.text = str(e.name)
		lb.modulate = c
		lb.outline_modulate = Color(0.05, 0.05, 0.05) if c.v > 0.5 else Color(0.95, 0.95, 0.95)
		lb.position = Vector3(p.pos.x, p.height + 0.9, p.pos.z)
		var near := 0
		for j in i:
			if ((list[j] as Dictionary).p as PlayerState).pos.distance_to(p.pos) < 3.0:
				near += 1
		lb.offset = Vector2(0, 50 + 46 * near)

func _net_over(delta: float) -> void:
	if watching or intro != null or demo != null or (_under_test() and net == null):
		return
	if sim.phase != UltimateMatch.Phase.OVER or sim.practice != "":
		_over_t = -1.0
		return
	if _over_t < 0.0:
		_over_t = 0.0
	_over_t += delta / maxf(Engine.time_scale, 0.05)
	play_hud.end_lines = []
	var circle := SPIRIT_SHOW if sim.pickup else 0.0
	if _over_t >= circle and _over_t < circle + SCORE_SHOW + 30.0:
		var w := 0 if sim.score[0] > sim.score[1] else 1
		play_hud.banner = "%s %d  –  %d %s" % [sim.names[0], sim.score[0], sim.score[1], sim.names[1]]
		play_hud.banner_sub = "FINAL SCORE  ·  %s win" % sim.names[w]
		play_hud.banner_left = 1.0
	var probe := OS.get_environment("ULT_OVER_SHOTS")
	if probe != "" and not _over_shots.has(int(_over_t)) and int(_over_t) in [3, int(circle) + 2]:
		_over_shots[int(_over_t)] = true
		get_viewport().get_texture().get_image().save_png("%s_over%d.png" % [probe, int(_over_t)])
	if (net == null or net.is_host()) and _over_t >= circle + SCORE_SHOW and not menu.visible and _over_t < 1e8:
		_over_t = 1e9
		_open_menu()
		if probe != "":
			_menu_choose("last_game")
			get_tree().create_timer(1.0).timeout.connect(func() -> void:
				get_viewport().get_texture().get_image().save_png("%s_charts.png" % probe)
				_quit())

func _ease_pre() -> void:
	_ease_states = net.states_seen


func _ease_post(delta: float) -> void:
	if not net.got_state:
		return
	var fresh := net.states_seen != _ease_states
	var all: Array = []
	for t in 2:
		all.append_array(sim.teams[t])
	if fresh:
		for p: PlayerState in all:
			_ease_from[p] = _ease_shown(p)
			_ease_to[p] = p.pos
		_ease_k = 0.0
	_ease_k = minf(1.0, _ease_k + delta / (float(NetPlay.SEND_TICKS) * UltimateMatch.DT))
	for p: PlayerState in all:
		if _ease_to.has(p):
			var a: Vector3 = _ease_from.get(p, _ease_to[p])
			var b: Vector3 = _ease_to[p]
			p.pos = b if a.distance_to(b) > 6.0 else a.lerp(b, _ease_k)


func _ease_shown(p: PlayerState) -> Vector3:
	if not _ease_to.has(p):
		return p.pos
	var a: Vector3 = _ease_from.get(p, _ease_to[p])
	var b: Vector3 = _ease_to[p]
	return b if a.distance_to(b) > 6.0 else a.lerp(b, _ease_k)

func _net_reboot(mode: String) -> void:
	_save_settings()
	_boot = {"mode": mode, "addr": net_address, "name": net_name if net_name != "" else _default_name()}
	if net != null:
		net.stop()
	_rec_end(false)
	sim.finish_tasks()
	get_tree().reload_current_scene()


func _default_name() -> String:
	var n := OS.get_environment("USER")
	return n if n != "" else OS.get_environment("USERNAME")

func _text_ask(what: String, prompt: String, now: String) -> void:
	if _text_box == null:
		_text_box = LineEdit.new()
		_text_box.anchor_left = 0.5
		_text_box.anchor_right = 0.5
		_text_box.anchor_top = 0.5
		_text_box.anchor_bottom = 0.5
		_text_box.position = Vector2(-300, 120)
		_text_box.size = Vector2(600, 44)
		_text_box.add_theme_font_size_override("font_size", 22)
		pad_home.add_child(_text_box)
		_text_box.text_submitted.connect(_text_done)
		_text_box.gui_input.connect(func(ev: InputEvent) -> void:
			if ev is InputEventKey and ev.pressed and ev.physical_keycode == KEY_ESCAPE:
				_text_box.visible = false
				_text_box.release_focus()
				_text_box.accept_event())
	_text_for = what
	menu.note = prompt + "   (Enter: keep it, Esc: leave it)"
	_text_box.text = now
	_text_box.visible = true
	_text_box.grab_focus()
	_text_box.select_all()


func _text_done(t: String) -> void:
	t = t.strip_edges()
	if _text_for == "net_addr":
		net_address = t
	elif _text_for == "net_name":
		net_name = t
	_text_box.visible = false
	_text_box.release_focus()
	menu.note = ""
	_save_settings()
	_menu_labels()

func _net_real() -> bool:
	return net != null and not net.local

func _lobby_wanted(what: String) -> bool:
	if _under_test() or OS.get_environment("ULT_NO_LOBBY") != "" or _signed_in:
		return false
	if not (what in ["match", "pickup", "practice_go"] or (what.begins_with("p_") and what != "p_game4_menu")):
		return false
	if net != null and net.is_client():
		return false
	return _net_real() or _pad_device() >= 0

func _host_callsign() -> String:
	if net_name != "":
		return net_name
	var u := _default_name()
	return u.capitalize() if u.length() >= 3 else "Player 1"


func _lobby_open(what: String) -> void:
	_lobby_what = what
	menu.visible = false
	var rows: Array = []
	var old := {}
	for r: Dictionary in lobby.rows:
		old[r.src] = r
	var devs: Array = [["keys", "Keyboard"]]
	if _pad_device() >= 0:
		devs.append(["pad1", "Pad 1"])
	if _pad2_real() >= 0:
		devs.append(["pad2", "Pad 2"])
	for d: Array in devs:
		var was: Dictionary = old.get(d[0], {})
		var nm := str(callsigns.get(d[0], ""))
		if _generic_name(nm):
			nm = ""
		rows.append({"src": d[0], "device": d[1], "name": nm, "in": was.get("in", signed_srcs.has(d[0])), "remote": false})
	if _net_real():
		for r: Dictionary in net.remotes:
			rows.append({"src": "net%d" % r.n, "device": "joined", "name": str(r.name), "in": true, "remote": true})
			if not callsign_pool.has(str(r.name)):
				callsign_pool.append(str(r.name))
	for r: Dictionary in rows:
		if r.in and str(r.name) == "":
			r.name = _lobby_free_name(rows, r)
	lobby.rows = rows
	lobby.monitors = _monitors_label()
	lobby.visible = true
	pad.paused = true
	if OS.get_environment("ULT_LOBBY_AUTO") != "":
		for src in OS.get_environment("ULT_LOBBY_AUTO").split(","):
			var r: Variant = _lobby_row(src)
			if r != null:
				_lobby_in(r)
		get_tree().create_timer(1.0).timeout.connect(_lobby_start)

func _lobby_free_name(rows: Array, r: Dictionary) -> String:
	var used := {}
	for q: Dictionary in rows:
		if q != r and str(q.name) != "":
			used[str(q.name)] = true
	if net_name != "" and not used.has(net_name):
		return net_name
	var n := 1
	while used.has("Player %d" % n):
		n += 1
	return "Player %d" % n

static func _generic_name(n: String) -> bool:
	return n == "" or (n.begins_with("Player ") and n.substr(7).is_valid_int())

func _lobby_in(r: Dictionary) -> void:
	if r.in:
		return
	r.in = true
	var used := lobby.rows.any(func(q: Dictionary) -> bool: return q != r and q.in and str(q.name) == str(r.name))
	if _generic_name(str(r.name)) or used:
		r.name = _lobby_free_name(lobby.rows.filter(func(q: Dictionary) -> bool: return q.in), r)


func _monitors_label() -> String:
	if monitors == 2:
		return "two: the light team here, the dark team on the other" + (
				"" if DisplayServer.get_screen_count() >= 2 else " (only one is connected)")
	return "one: everyone on this one"


func _lobby_row(src: String) -> Variant:
	for r: Dictionary in lobby.rows:
		if r.src == src:
			return r
	return null

func _lobby_cycle(r: Dictionary, step: int) -> void:
	var names: Array = [net_name] if net_name != "" else []
	for c: String in callsign_pool:
		if not names.has(c):
			names.append(c)
	for k in range(1, 5):
		names.append("Player %d" % k)
	var used := {}
	for q: Dictionary in lobby.rows:
		if q != r:
			used[str(q.name)] = true
	var i := names.find(str(r.name))
	for _n in names.size():
		i = posmod(i + step, names.size())
		if not used.has(names[i]):
			r.name = names[i]
			return


func _lobby_input(raw: InputEvent) -> void:
	if raw is InputEventKey and raw.pressed and not raw.echo:
		var r: Dictionary = _lobby_row("keys")
		var k: int = raw.physical_keycode
		if k == KEY_M and raw.ctrl_pressed:
			monitors = 1 if monitors == 2 else 2
			lobby.monitors = _monitors_label()
			_save_settings()
			return
		if k == KEY_ESCAPE:
			lobby.visible = false
			pad.paused = false
			_open_menu()
			return
		if k in [KEY_H, KEY_J] and raw.ctrl_pressed:
			signed_srcs = lobby.rows.filter(func(q: Dictionary) -> bool: return q.in and not q.remote).map(func(q: Dictionary) -> String: return str(q.src))
			_save_settings()
			lobby.visible = false
			if k == KEY_H:
				if not _net_real():
					_net_reboot("host")
			else:
				_open_menu()
				menu.show_online()
				_menu_labels()
			return
		if k in [KEY_ENTER, KEY_KP_ENTER]:
			if not r.in:
				_lobby_in(r)
			else:
				_lobby_start()
			return
		if not r.in:
			if k == KEY_SPACE:
				_lobby_in(r)
			return
		if k == KEY_BACKSPACE:
			r.name = str(r.name).left(-1)
			return
		if k == KEY_DELETE:
			r.in = false
			return
		var ch := char(raw.unicode) if raw.unicode >= 32 else ""
		if ch != "" and str(r.name).length() < 14:
			r.name = str(r.name) + ch
		return
	var src := ""
	if raw is InputEventJoypadButton or raw is InputEventJoypadMotion:
		if raw.device == _pad_device():
			src = "pad1"
		elif raw.device == _pad2_real():
			src = "pad2"
	if src == "":
		return
	var row: Variant = _lobby_row(src)
	if row == null:
		return
	var event := _binds(raw.device).translate(raw)
	if event is InputEventJoypadMotion:
		var a: int = event.axis
		if a == JOY_AXIS_LEFT_X:
			var was: bool = _lobby_axis.get(src, false)
			if absf(event.axis_value) > 0.6 and not was and row.in:
				_lobby_cycle(row, 1 if event.axis_value > 0.0 else -1)
			_lobby_axis[src] = absf(event.axis_value) > 0.4
		return
	if not (event is InputEventJoypadButton and event.pressed):
		return
	match event.button_index:
		JOY_BUTTON_A:
			_lobby_in(row)
		JOY_BUTTON_B:
			row.in = false
		JOY_BUTTON_DPAD_LEFT:
			if row.in:
				_lobby_cycle(row, -1)
		JOY_BUTTON_DPAD_RIGHT:
			if row.in:
				_lobby_cycle(row, 1)
		JOY_BUTTON_START:
			_lobby_in(row)
			_lobby_start()

func _lobby_start() -> void:
	var ins: Array = lobby.rows.filter(func(r: Dictionary) -> bool: return r.in)
	if ins.is_empty():
		return
	for r: Dictionary in ins:
		if str(r.name).strip_edges() == "":
			r.name = _lobby_free_name(lobby.rows, r)
		if not r.remote:
			if _generic_name(str(r.name)):
				callsigns.erase(r.src)
			else:
				callsigns[r.src] = str(r.name)
				if not callsign_pool.has(str(r.name)):
					callsign_pool.append(str(r.name))
	callsign_pool = callsign_pool.filter(func(c: String) -> bool: return not _generic_name(c)).slice(-12)
	signed_srcs = ins.filter(func(r: Dictionary) -> bool: return not r.remote).map(func(r: Dictionary) -> String: return str(r.src))
	_signed_in = true
	_roster = ins.map(func(r: Dictionary) -> Dictionary: return {"src": r.src, "name": str(r.name)})
	lobby.visible = false
	pad.paused = false
	_save_settings()
	if not _net_real():
		if ins.size() >= 2:
			_net_local_on()
		else:
			_net_local_off()
	_humans_sync()
	if _lobby_what == "":
		_open_menu()
		return
	_lobby_done = true
	_menu_choose(_lobby_what)
	_lobby_done = false

func _net_local_on() -> void:
	if net != null:
		return
	net = NetPlay.new()
	add_child(net)
	net.host_local()
	_net_ui()
	cam_mode = CAMERAS.find("end")


func _net_local_off() -> void:
	if net == null or not net.local:
		return
	net.queue_free()
	net = null
	humans = []
	sim.seats = []
	sim.refresh_seats()
	if _pick_hint != null:
		_pick_hint.visible = false
	if _pick_label != null:
		_pick_label.visible = false
	for n: Array in _pick_nodes:
		(n[0] as Node3D).visible = false
		(n[1] as Node3D).visible = false
	play_hud.marks = []
	cam_mode = _default_cam()
