// SPDX-License-Identifier: MPL-2.0

use crate::canvas::{Align, Canvas, CanvasSet};
use crate::sim::Sim;
use bevy::prelude::*;
use vu_sim::match_::consts::{self as k, Phase};
use vu_sim::match_::Match;
use vu_sim::player_state::kind_name;
use vu_sim::var::PId;
use iq_pad::hints::{self, Ctl, InputKind};

const MAP_W: f32 = 300.0;
const MAP_H: f32 = MAP_W * 37.0 / 100.0;
const MAP_VW: f32 = 170.0;
const MAP_VH: f32 = MAP_VW * 100.0 / 37.0;
const BOTTOM_FOOT: f32 = 40.0;
const LIMIT_TEXT: Color = Color::srgb(1.0, 0.6, 0.1);
const TOAST_TIME: f32 = 1.6;
const BANNER_TIME: f32 = 2.2;
const KEY_W: f32 = 50.0;
const KEY_H: f32 = 40.0;
const KEY_GAP: f32 = 4.0;

const L: f64 = 100.0;
const W: f64 = 37.0;
const HALF_L: f64 = 50.0;
const HALF_W: f64 = 18.5;
const GOAL_LINE: f64 = 32.0;
const ENDZONE: f64 = 18.0;

fn c(r: f32, g: f32, b: f32) -> Color {
    Color::srgb(r, g, b)
}
fn ca(r: f32, g: f32, b: f32, a: f32) -> Color {
    Color::srgba(r, g, b, a)
}
fn v2(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}
fn alpha(col: Color, a: f32) -> Color {
    col.with_alpha(a)
}
const WHITE: Color = Color::WHITE;
const BLACK: Color = Color::BLACK;

#[derive(Clone, Default)]
pub struct PadView {
    pub seat: i64,
    pub kind: InputKind,
    pub team: i64,
    pub simple: bool,
    pub path: bool,
    pub x_down: bool,
    pub y_down: bool,
    pub lb_down: bool,
    pub rb_down: bool,
    pub lt: f32,
    pub rt: f32,
    pub menu_open: bool,
    pub menu_defence: bool,
    pub menu_sel: usize,
    pub menu_items: Vec<String>,
    pub calls_open: bool,
    pub calls_ez: bool,
    pub calls_items: Vec<(String, String)>,
    pub snapped: Option<PId>,
    pub free: bool,
    pub screen_right: Vec3,
    pub screen_up: Vec3,
    pub no_disc: bool,
}

impl PadView {
    pub fn team_of(&self, sim: &Match) -> i64 {
        if self.team >= 0 {
            self.team
        } else if self.seat == 1 {
            sim.human_team2
        } else {
            sim.human_team
        }
    }
}

#[derive(Clone, Default)]
pub struct KeysView {
    pub arrow: Option<Arrow>,
    pub lb: bool,
    pub rb: bool,
    pub x: bool,
    pub y: bool,
    pub fake: bool,
    pub lt_level: i32,
    pub rt_level: i32,
    pub held: Vec<KeyCode>,
    pub high: bool,
    pub thrower: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct KeyCell {
    pub id: &'static str,
    pub cap: String,
    pub what: String,
    pub lit: bool,
    pub pips: i32,
}

pub(crate) fn keys_chart_up(m: &Match) -> bool {
    !(m.huddle_open || m.pull_aiming || (m.pickup && m.spirit_open) || !m.call.is_empty())
}

pub(crate) fn chart_keys(id: &str) -> &'static [KeyCode] {
    use KeyCode as K;
    match id {
        "0" => &[K::Numpad0, K::Insert],
        "1" => &[K::Numpad1],
        "2" => &[K::Numpad2],
        "3" => &[K::Numpad3],
        "4" => &[K::Numpad4],
        "5" => &[K::Numpad5],
        "6" => &[K::Numpad6],
        "7" => &[K::Numpad7],
        "8" => &[K::Numpad8],
        "9" => &[K::Numpad9],
        "." => &[K::NumpadDecimal],
        "-" => &[K::NumpadSubtract],
        "+" => &[K::NumpadAdd],
        "Ent" => &[K::NumpadEnter],
        "/" => &[K::NumpadDivide],
        "*" => &[K::NumpadMultiply],
        "Num" => &[K::NumLock],
        "up" => &[K::ArrowUp],
        "left" => &[K::ArrowLeft],
        "down" => &[K::ArrowDown],
        "right" => &[K::ArrowRight],
        "Tab" => &[K::Tab],
        "C" => &[K::KeyC],
        "T1" => &[K::Digit1],
        "T2" => &[K::Digit2],
        "T3" => &[K::Digit3],
        "T4" => &[K::Digit4],
        "T5" => &[K::Digit5],
        "T6" => &[K::Digit6],
        "T7" => &[K::Digit7],
        "T8" => &[K::Digit8],
        "T9" => &[K::Digit9],
        "H" => &[K::KeyH],
        "Q" => &[K::KeyQ],
        "E" => &[K::KeyE],
        "U" => &[K::KeyU],
        "N" => &[K::KeyN],
        "Shift" => &[K::ShiftLeft, K::ShiftRight],
        _ => &[],
    }
}

const TOP_ROW: [(&str, &str); 9] = [
    ("T1", "back-\nhand"),
    ("T2", "fore-\nhand"),
    ("T3", "ham-\nmer"),
    ("T4", "blade"),
    ("T5", "scoo-\nber"),
    ("T6", "push"),
    ("T7", "cloud"),
    ("T8", "lefty"),
    ("T9", "upside\ndown"),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Arrow {
    Up,
    Left,
    Down,
    Right,
}

impl KeysView {
    pub fn new() -> KeysView {
        KeysView { lt_level: -1, rt_level: -1, ..default() }
    }
    fn down(&self, k: KeyCode) -> bool {
        self.held.contains(&k)
    }
    fn held_id(&self, id: &str) -> bool {
        chart_keys(id).iter().any(|k| self.down(*k))
    }
}

#[derive(Clone, Default)]
pub struct ReplayView {
    pub playing: bool,
    pub label: String,
    pub dissolve: f32,
}

#[derive(Clone)]
pub struct Mark {
    pub pos: vu_gd::Vec3,
    pub col: Color,
    pub filled: bool,
    pub me: bool,
}

#[derive(Resource)]
pub struct PlayHud {
    pub net_min: bool,
    pub seats_game: bool,
    pub map_fwd: Vec3,
    pub seats_mode: bool,
    pub view_team: i64,
    pub side_words: [String; 2],
    pub marks: Vec<Mark>,
    pub team_cols: [Color; 2],
    pub swap_pads: bool,
    pub turn_label: String,
    pub turn_banner: String,
    pub turn_colour: String,
    pub turn_hint: String,
    pub turn_board: Vec<(String, String)>,
    pub aim: vu_gd::Vec3,
    pub aiming: bool,
    pub throw_text: String,
    pub pad_on: bool,
    pub kind: InputKind,
    pub btn_a: &'static str,
    pub faces: [&'static str; 4],
    pub pad: Option<PadView>,
    pub pad2: Option<PadView>,
    pub keys: Option<KeysView>,
    pub keys_note: String,
    pub chat_line: Option<String>,
    pub chat_log: Vec<String>,
    pub chat_since: Option<f32>,
    pub chat_hint: bool,
    pub fkeys: bool,
    pub keys_advanced: bool,
    pub keys_cutter: bool,
    pub throw_paused: bool,
    pub oob_warn: bool,
    pub aim_limit: bool,
    pub aim_size: f32,
    pub banner: String,
    pub banner_sub: String,
    pub banner_left: f32,
    pub watch_note: String,
    pub end_lines: Vec<String>,
    pub toast: String,
    pub toast_left: f32,
    pub dlg_rows: Vec<(String, String, bool)>,
    pub dlg_sel: usize,
    pub throw_panel: bool,
    pub tight: bool,
    pub intro_text: String,
    pub inner_card: bool,
    pub head_hint: String,
    pub replay: Option<ReplayView>,
    pub can_replay: bool,
    pub ui_dialog: bool,
    pub ui_replay: bool,
    pub ui_menu: bool,
    pub ui_watch: bool,
    pub ui_full: bool,
    goals_seen: i64,
    hits_seen: i64,
    bottom: Vec<(String, Color, i32)>,
}

impl Default for PlayHud {
    fn default() -> PlayHud {
        PlayHud {
            net_min: false,
            map_fwd: Vec3::X,
            seats_mode: false,
            seats_game: false,
            view_team: -1,
            side_words: ["LIGHT".into(), "DARK".into()],
            marks: vec![],
            team_cols: [c(0.95, 0.95, 1.0), c(0.75, 0.15, 0.2)],
            swap_pads: false,
            turn_label: String::new(),
            turn_banner: String::new(),
            turn_colour: String::new(),
            turn_hint: String::new(),
            turn_board: vec![],
            aim: vu_gd::Vec3::ZERO,
            aiming: false,
            throw_text: String::new(),
            pad_on: false,
            kind: InputKind::KeyboardMouse,
            btn_a: "A",
            faces: ["A", "B", "X", "Y"],
            pad: None,
            pad2: None,
            keys: None,
            keys_note: String::new(),
            chat_line: None,
            chat_log: vec![],
            chat_since: None,
            chat_hint: false,
            fkeys: false,
            keys_advanced: false,
            keys_cutter: false,
            throw_paused: false,
            oob_warn: false,
            aim_limit: false,
            aim_size: 1.0,
            banner: String::new(),
            banner_sub: String::new(),
            banner_left: 0.0,
            watch_note: String::new(),
            end_lines: vec![],
            toast: String::new(),
            toast_left: 0.0,
            dlg_rows: vec![],
            dlg_sel: 1,
            throw_panel: true,
            tight: false,
            intro_text: String::new(),
            inner_card: true,
            head_hint: String::new(),
            replay: None,
            can_replay: false,
            ui_dialog: false,
            ui_replay: false,
            ui_menu: false,
            ui_watch: false,
            ui_full: false,
            goals_seen: -1,
            hits_seen: -1,
            bottom: vec![],
        }
    }
}

pub struct PlayHudPlugin;

impl Plugin for PlayHudPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayHud>()
            .init_resource::<crate::command_sheet::SheetState>()
            .add_systems(Startup, probe)
            .add_systems(
                Update,
                (crate::command_sheet::sheet_input, feed, draw_hud, crate::variety::draw, crate::command_sheet::draw_sheet).chain().in_set(CanvasSet::Draw),
            );
    }
}

fn team_name(sim: &Match, t: i64) -> String {
    sim.names[t.clamp(0, 1) as usize].clone()
}

fn side_word(sim: &Match, t: i64) -> String {
    if sim.pickup {
        return (if t == 0 { "LIGHT" } else { "DARK" }).to_string();
    }
    team_name(sim, t).to_uppercase()
}

fn feed(
    mut forced: Local<bool>,
    mut hud: ResMut<PlayHud>,
    mut sim: NonSendMut<Sim>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    cam: Query<&Transform, With<crate::MainCam>>,
    human: Option<Res<crate::input::Human>>,
    ui: Option<NonSend<crate::ui::Ui>>,
    tracker: Option<Res<crate::tracker::TrackerReader>>,
) {
    if !*forced && sim.ticks >= crate::env_i64("VU_SHOT_TICK", 0).max(0) as u64 {
        *forced = true;
        force_state(&mut hud, &mut sim.m);
    }
    let m = &mut sim.m;
    let dt = time.delta_secs();
    hud.banner_left = (hud.banner_left - dt).max(0.0);
    hud.toast_left = (hud.toast_left - dt).max(0.0);
    let g = m.stats.at("goals").i();
    let h = if m.practice == "throw" { m.tp_hits_total() } else { -1 };
    if hud.goals_seen >= 0 && g > hud.goals_seen && m.holder.is_some() {
        let hp = m.holder.unwrap();
        hud.banner = "GOAL!".into();
        let (t, n) = (m.pl[hp].team, m.pl[hp].number);
        hud.banner_sub = format!("{} #{}", team_name(m, t), n);
        if m.practice.is_empty() {
            hud.banner_sub += &format!("    {} {} – {} {}", crate::padlayer::team_word(m, 0), m.score[0], m.score[1], crate::padlayer::team_word(m, 1));
        }
        hud.banner_left = BANNER_TIME;
    } else if hud.hits_seen >= 0 && h > hud.hits_seen {
        let basket = m.tp_basket();
        let hits = m.pr_score.at("hits").i();
        hud.toast = format!("{}   {} this session", if basket { "In the basket!" } else { "Caught!" }, hits);
        hud.toast_left = TOAST_TIME;
    }
    hud.goals_seen = g;
    hud.hits_seen = h;
    let dir = if (m.offence as usize) < m.dir.len() { m.dir[m.offence as usize] as f32 } else { 1.0 };
    hud.map_fwd = match cam.single() {
        Ok(t) => {
            let cf = t.forward();
            Vec3::new(cf.x, 0.0, cf.z)
        }
        Err(_) => Vec3::new(dir, 0.0, 0.0),
    };
    hud.team_cols = if m.pickup {
        [c(0.95, 0.95, 0.93), c(0.12, 0.12, 0.14)]
    } else {
        [c(0.95, 0.95, 1.0), c(0.55, 0.1, 0.15)]
    };
    hud.side_words = [side_word(m, 0), side_word(m, 1)];
    hud.view_team = m.human_team;
    hud.seats_game = m.multi() || ui.as_deref().is_some_and(|u| u.net.as_ref().is_some_and(|n| n.role.is_some()));
    if m.practice != "throw" {
        hud.net_min = true;
    }
    hud.aim = m.human_aim;
    if let Some(h) = human.as_deref() {
        feed_pads(&mut hud, h, m, &keys);
        hud.chat_line = h.chat.clone();
        let net = ui.as_deref().and_then(|u| u.net.as_ref());
        hud.chat_hint = h.chat_ok && h.chat.is_none() && h.keys_on();
        hud.chat_log = if h.chat_ok { net.map(|n| n.chat.clone()).unwrap_or_default() } else { vec![] };
        hud.chat_since = net.and_then(|n| n.chat_age);
        hud.inner_card = h.inner_card;
        let tracking = tracker.as_ref().is_some_and(|t| t.tracking());
        let t = h.pad.team_of(m);
        let thrower = crate::camera::CameraRig::head_player(m, m.human_team.max(0)) == m.holder;
        let kb = h.seat_kind(0, m.two_players() && h.remote2.is_none()).has_keyboard();
        hud.head_hint = head_hint(tracking, kb, t >= 0 && m.offence == t, thrower, h.head_stick, h.pad.camera_on_l3);
    } else if m.human_team < 0 {
        hud.keys = None;
    }
    hud.dlg_rows.clear();
    hud.replay = None;
    hud.watch_note.clear();
    if let Some(ui) = ui.as_deref() {
        hud.ui_dialog = ui.dialog_up;
        hud.ui_replay = ui.replay.playing || ui.replay.trans;
        hud.ui_watch = ui.watch.is_some();
        hud.ui_menu = ui.menu.visible;
        hud.ui_full = ui.calib.is_some();
        hud.intro_text = match ui.intro.as_ref().map(|r| &r.run) {
            Some(crate::ui::screens::Run::Intro(x)) => x.caption(m),
            Some(crate::ui::screens::Run::Demo(x)) => format!("{}   [{}{}]   {}", x.caption(), crate::ui::screens::DEMO_VIEWS[ui.intro.as_ref().map_or(0, |r| r.view)], if ui.intro.as_ref().is_some_and(|r| r.paused) { ", paused" } else { "" }, crate::ui::screens::demo_keys(hud.kind)),
            None => String::new(),
        };
    }
    hud.marks = match human.as_deref() {
        Some(h) => crate::pick::map_marks(h, m),
        None => vec![],
    };
    let _ = &mut sim;
}

fn draw_hud(mut cv: ResMut<Canvas>, mut hud: ResMut<PlayHud>, mut sim: NonSendMut<Sim>, sheet: Res<crate::command_sheet::SheetState>, labels: Option<Res<crate::labels::WindowLabels>>) {
    if sheet.visible || hud.ui_full {
        return;
    }
    let hud = &mut *hud;
    let cv = &mut *cv;
    let m = &mut sim.m;
    if !hud.ui_replay {
        draw_top(cv, hud, m);
        if let Some(l) = labels.as_deref().filter(|_| hud.intro_text.is_empty()) {
            draw_window_label(cv, &l.main);
        }
    }
    if hud.ui_menu {
        return;
    }
    hud.draw(cv, m);
    if !hud.ui_replay {
        draw_turns(cv, hud);
    }
}

fn draw_turns(cv: &mut Canvas, hud: &PlayHud) {
    if hud.turn_banner.is_empty() {
        return;
    }
    let fs = 24.0;
    let col = crate::pick::player_colour(&hud.turn_colour);
    let w = cv.text_width(&hud.turn_banner, fs) + if col.is_some() { 22.0 } else { 0.0 };
    let x = ((cv.size.x - w) * 0.5).max(0.0);
    let y = 48.0;
    if let Some(c) = col {
        cv.circle(v2(x + 8.0, y + 2.0 + 0.6 * fs), 9.0, BLACK);
        cv.circle(v2(x + 8.0, y + 2.0 + 0.6 * fs), 7.0, c);
    }
    outlined(cv, v2(x + if col.is_some() { 22.0 } else { 0.0 }, y), &hud.turn_banner, fs, col.unwrap_or(WHITE), 6.0);
    if hud.turn_board.is_empty() {
        return;
    }
    let lf = 22.0;
    let title = "Scores in this practice";
    let mut bw = cv.text_width(title, lf);
    for (t, _) in &hud.turn_board {
        bw = bw.max(cv.text_width(t, lf));
    }
    if !hud.turn_hint.is_empty() {
        bw = bw.max(cv.text_width(&hud.turn_hint, 18.0));
    }
    let pad = 18.0;
    let rows = hud.turn_board.len() as f32 + 1.0;
    let bh = pad * 2.0 + rows * (lf + 10.0) + if hud.turn_hint.is_empty() { 0.0 } else { 34.0 };
    let (bx, by) = ((cv.size.x - bw) * 0.5 - pad, cv.size.y * 0.3);
    cv.rect(v2(bx, by), v2(bw + 2.0 * pad, bh), Color::srgba(0.05, 0.06, 0.09, 0.82));
    let mut ty = by + pad;
    outlined(cv, v2(bx + pad, ty), title, lf, WHITE, 5.0);
    ty += lf + 10.0;
    for (t, ck) in &hud.turn_board {
        outlined(cv, v2(bx + pad, ty), t, lf, crate::pick::player_colour(ck).unwrap_or(WHITE), 5.0);
        ty += lf + 10.0;
    }
    if !hud.turn_hint.is_empty() {
        outlined(cv, v2(bx + pad, ty + 8.0), &hud.turn_hint, 18.0, Color::srgb(0.6, 0.95, 0.65), 4.0);
    }
}

fn outlined(cv: &mut Canvas, top_left: Vec2, text: &str, fs: f32, col: Color, outline: f32) {
    let base = top_left + v2(0.0, 1.069 * fs);
    let r = outline * 0.25;
    for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0), (-0.7, -0.7), (0.7, -0.7), (-0.7, 0.7), (0.7, 0.7)] {
        cv.string(base + v2(dx * r, dy * r), text, Align::Left, -1.0, fs, BLACK);
    }
    cv.string(base, text, Align::Left, -1.0, fs, col);
}

fn draw_window_label(cv: &mut Canvas, tags: &[crate::labels::Tag]) {
    if tags.is_empty() {
        return;
    }
    let fs = 20.0;
    let gap = 36.0;
    let parts: Vec<(String, Color, bool)> = tags.iter().map(|t| (t.label(), t.color().unwrap_or(WHITE), t.color().is_some())).collect();
    let widths: Vec<f32> = parts.iter().map(|p| cv.text_width(&p.0, fs) + if p.2 { 18.0 } else { 0.0 }).collect();
    let total: f32 = widths.iter().sum::<f32>() + gap * (parts.len() as f32 - 1.0);
    let (pad, hh) = (4.0, 1.4 * fs + 6.0);
    let want = v2(((cv.size.x - total) * 0.5).max(0.0) - pad, 14.0 - 3.0);
    let Some(at) = cv.place(want, v2(total + 2.0 * pad, hh)) else { return };
    let mut x = at.x + pad;
    let y = at.y + 3.0;
    for (p, w) in parts.iter().zip(widths) {
        if p.2 {
            cv.circle(v2(x + 6.0, y + 2.0 + 0.6 * fs), 7.0, BLACK);
            cv.circle(v2(x + 6.0, y + 2.0 + 0.6 * fs), 5.5, p.1);
        }
        outlined(cv, v2(x + if p.2 { 18.0 } else { 0.0 }, y), &p.0, fs, p.1, 5.0);
        x += w + gap;
    }
}

fn draw_top(cv: &mut Canvas, hud: &PlayHud, m: &mut Match) {
    if !hud.intro_text.is_empty() {
        return;
    }
    let headset = crate::headset::on();
    let mine = headset && m.holder.is_some() && crate::headset::who() == m.holder;
    let stall_txt = if m.practice.is_empty() {
        beside_score(m.phase == Phase::HOLD && m.holder.is_some(), m.stall_called, headset, mine, m.turn_shown())
    } else {
        String::new()
    };
    let mut text;
    if m.practice == "throw" && !m.ttb && !m.tp_turns() {
        let st = score_text(m);
        let first = st.split("   ").next().unwrap_or("").to_lowercase();
        text = format!("Throws {}   ·   {}   ·   streak {}", m.tp_level, first, m.tp_stats.at("streak").i());
    } else if m.practice == "throw" && m.ttb {
        let tc = m.ttb_count();
        text = format!("THE THROW BUNDLE  ·  {} of {} throws made  ·  rounds cleared {}", tc.at(0).i(), tc.at(1).i(), m.ttb_rounds);
    } else if !m.practice.is_empty() {
        let label = score_text(m).split("   ").next().unwrap_or("").to_lowercase();
        text = format!("{}   ·   {}", drill_title(m), label);
    } else {
        text = format!("{} {}  –  {} {}{}", crate::padlayer::team_word(m, 0), m.score[0], m.score[1], crate::padlayer::team_word(m, 1), stall_txt);
        if m.pickup && m.human_team >= 0 {
            let t = if hud.view_team >= 0 { hud.view_team } else { m.human_team };
            let mut w = side_word(m, t);
            if t >= 0 {
                w += &format!(" – {}", if m.dir[t as usize] as f64 > 0.0 { "forest" } else { "city" });
            }
            text = format!("{}      {}", w, text);
        }
    }
    outlined(cv, v2(20.0, 14.0), &text, 26.0, WHITE, 6.0);
    let tw = cv.text_width(&text, 26.0);
    cv.keep_out(v2(16.0, 10.0), v2(tw + 8.0, 1.4 * 26.0 + 2.0));
    outlined(cv, v2(20.0, cv.size.y - 30.0), &corner_hint(hud.kind), 14.0, WHITE, 4.0);
    if hud.inner_card && m.practice == "throw" && !m.ttb && m.tp_turns() {
        if let Some(lines) = inner_card_text(m) {
            for (k, l) in lines.iter().enumerate() {
                outlined(cv, v2(cv.size.x - 430.0, 14.0 + k as f32 * 25.0), l, 18.0, WHITE, 5.0);
            }
            cv.keep_out(v2(cv.size.x - 434.0, 10.0), v2(430.0, 3.0 * 25.0 + 8.0));
        }
    }
}

pub fn beside_score(held: bool, stall_called: i64, headset: bool, mine: bool, turn: bool) -> String {
    let mut s = String::new();
    if turn {
        s += "    Turnover";
    }
    if held && if headset { mine } else { stall_called > 0 } {
        s += &format!("    Stalling {stall_called}");
    }
    s
}

fn inner_card_text(m: &Match) -> Option<[String; 3]> {
    let p = m.holder.or(m.human)?;
    let inn = m.pl[p].inner.as_ref()?.borrow();
    let n = ((inn.nerves * 10.0).round() as i64).clamp(0, 10) as usize;
    let who = format!("{} #{}", m.names[m.pl[p].team as usize], m.pl[p].number);
    let state = if inn.firefighter > 0.1 && inn.firefighter >= inn.manager {
        "firefighter blended: can't bear to wait"
    } else if inn.manager > 0.1 {
        "manager blended: playing it safe"
    } else {
        "Self-led"
    };
    Some([
        format!("{}   Self {}%", who, (inn.self_energy * 100.0) as i64),
        format!("nerves  {}{}", "■".repeat(n), "□".repeat(10 - n)),
        state.to_string(),
    ])
}

pub fn head_hint(tracking: bool, keyboard: bool, on_o: bool, thrower: bool, head_stick: bool, camera_on_l3: bool) -> String {
    if tracking {
        return "YOUR HEAD TRACKER TURNS YOUR HEAD".into();
    }
    if keyboard {
        if on_o && thrower {
            return format!("MOUSE: {} (. switches)", if head_stick { "YOUR HEAD" } else { "THE AIM" });
        }
        return "MOUSE: TURN YOUR HEAD".into();
    }
    if on_o {
        let sw = crate::pad::look_switch_ctl(camera_on_l3).pad.unwrap_or("L3");
        return format!("LEFT STICK: {} ({sw} switches)", if head_stick { "YOUR HEAD" } else if thrower { "THE AIM" } else { "RUN" });
    }
    "LEFT STICK: TURN YOUR HEAD · RIGHT STICK: RUN".into()
}

#[cfg(test)]
mod head_hint_tests {
    use super::head_hint;

    #[test]
    fn hint_words_for_each_case() {
        for win in [false, true] {
            assert_eq!(head_hint(true, true, true, true, true, win), "YOUR HEAD TRACKER TURNS YOUR HEAD");
            assert_eq!(head_hint(false, true, true, true, true, win), "MOUSE: YOUR HEAD (. switches)");
            assert_eq!(head_hint(false, true, true, true, false, win), "MOUSE: THE AIM (. switches)");
            assert_eq!(head_hint(false, true, true, false, false, win), "MOUSE: TURN YOUR HEAD");
            assert_eq!(head_hint(false, false, false, false, false, win), "LEFT STICK: TURN YOUR HEAD · RIGHT STICK: RUN");
        }
        assert_eq!(head_hint(false, false, true, true, true, false), "LEFT STICK: YOUR HEAD (L3 switches)");
        assert_eq!(head_hint(false, false, true, true, false, false), "LEFT STICK: THE AIM (L3 switches)");
        assert_eq!(head_hint(false, false, true, false, false, false), "LEFT STICK: RUN (L3 switches)");
        assert_eq!(head_hint(false, false, true, true, true, true), "LEFT STICK: YOUR HEAD (L3 held switches)");
        assert_eq!(head_hint(false, false, true, false, false, true), "LEFT STICK: RUN (L3 held switches)");
    }
}

fn drill_title(m: &Match) -> String {
    let key = format!("p_{}", m.practice);
    if let Some((_, line)) = crate::ui::menu::TEAM_LINES.iter().find(|(id, _)| *id == key) {
        return line.split(':').next().unwrap_or(line).to_string();
    }
    m.practice
        .split('_')
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut ch = w.chars();
            ch.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + ch.as_str())
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn score_text(m: &mut Match) -> String {
    let label = match m.practice.as_str() {
        "throw" => {
            if m.tp_basket() {
                "in"
            } else {
                "caught"
            }
        }
        "offence" => "goals",
        "defence" | "defence_drill" | "deep_def" | "cup_def" | "wall" | "cupmove" => "stopped",
        "mark_drill" | "trap" | "lanes" | "gates" | "box3" => "held",
        "leg_cut" | "you_cut" | "moving_recv" | "deep_cut" | "pepper" | "triangle" => "caught",
        "breakaway" => "chains",
        "deep_time" => "on time",
        "walk_def" => "saw both",
        "swings" => "laps",
        "cup_pop" => "pops",
        "wall_throw" | "gates_o" | "box3_o" => "through",
        "trap_o" => "out",
        "lanes_o" => "gained",
        "cupmove_o" | "wzone" => "goals",
        _ => "hits",
    };
    let hits = m.pr_score.at("hits").i();
    let secs = m.session_time as i64;
    let mut t = format!("{} {}   ·   {}:{:02} in this session", label.to_uppercase(), hits, secs / 60, secs % 60);
    let i = m.session_index();
    if i >= 0 {
        t += &if m.level_next {
            "   (next session open: ^ after a play, or keep practising)".to_string()
        } else {
            format!("   (next session at {})", k::LEVEL_UP)
        };
    }
    t
}

fn lookup(table: &[(&str, &str)], key: &str) -> String {
    table.iter().find(|(k, _)| *k == key).map(|(_, v)| v.to_string()).unwrap_or_default()
}

fn kind_of(m: &Match, p: PId) -> String {
    let n = kind_name(&m.pl[p].kind);
    if !m.pl[p].kind.is_empty() && !n.is_empty() {
        format!(" ({})", n)
    } else if !m.pl[p].kind.is_empty() {
        " ()".into()
    } else {
        String::new()
    }
}

fn gv(v: vu_gd::Vec3) -> (f32, f32, f32) {
    (v.x, v.y, v.z)
}

impl PlayHud {
    fn pad_label(&self, seat: i64) -> String {
        format!("PAD {}", if !self.swap_pads { seat + 1 } else { 2 - seat })
    }

    fn note(&mut self, text: &str, col: Color) {
        self.bottom.push((text.to_string(), col, 20));
    }

    #[cfg(test)]
    pub fn draw_for_test(&mut self, cv: &mut Canvas, m: &mut Match) {
        self.draw(cv, m);
    }

    pub(crate) fn draw(&mut self, cv: &mut Canvas, m: &mut Match) {
        let size = cv.size;
        self.bottom.clear();
        if !self.intro_text.is_empty() {
            let bw = 640.0;
            let at = v2(size.x * 0.5 - bw * 0.5, size.y - 92.0);
            cv.rect(at, v2(bw, 34.0), ca(0.94, 0.94, 0.92, 0.92));
            cv.rect(at, v2(8.0, 34.0), c(0.75, 0.12, 0.12));
            cv.fit(at + v2(20.0, 24.0), &self.intro_text.clone(), Align::Left, bw - 30.0, 17, c(0.1, 0.1, 0.12));
            cv.fit(v2(size.x - 280.0, size.y - 24.0), hints::pick(self.kind, "any key: skip", "any button: skip"), Align::Right, 260.0, 13, ca(1.0, 1.0, 1.0, 0.7));
            return;
        }
        if self.ui_replay || self.replay.as_ref().is_some_and(|r| r.playing) {
            if self.replay.is_some() {
                self.draw_replay(cv);
            }
            return;
        }
        if self.ui_watch && self.watch_note.is_empty() {
            let line = format!("{} {}  –  {} {}", crate::padlayer::team_word(m, 0), m.score[0], m.score[1], crate::padlayer::team_word(m, 1));
            cv.fit(v2(24.0, 40.0), &line, Align::Left, -1.0, 30, WHITE);
            return;
        }
        if !self.watch_note.is_empty() {
            let line = format!("{} {}  –  {} {}", crate::padlayer::team_word(m, 0), m.score[0], m.score[1], crate::padlayer::team_word(m, 1));
            cv.fit(v2(24.0, 40.0), &line, Align::Left, -1.0, 30, WHITE);
            cv.rect(v2(0.0, size.y - 44.0), v2(size.x, 44.0), ca(0.0, 0.0, 0.0, 0.5));
            cv.fit(v2(0.0, size.y - 16.0), &self.watch_note.clone(), Align::Center, size.x, 17, c(1.0, 0.92, 0.6));
            return;
        }
        let vr = crate::headset::on();
        if !m.ttb && !vr {
            self.draw_map_v(cv, m);
        }
        let two = self.pad2.is_some() && m.two_players() && !self.net_min;
        let mut wheel = v2(size.x - 205.0, size.y - 350.0);
        if m.ttb {
            wheel = v2(40.0, size.y - 560.0);
        }
        let seat_no_team = self.seats_mode && self.pad.as_ref().is_none_or(|p| p.team < 0);
        if m.human_team >= 0 && !seat_no_team && m.phase != Phase::OVER && self.dlg_rows.is_empty() && !self.ui_dialog && !vr {
            let team = match &self.pad {
                Some(p) if self.seats_mode && p.team >= 0 => p.team,
                _ => m.human_team,
            };
            let title = if self.net_min {
                String::new()
            } else if two {
                format!("{}  {}", self.pad_label(0), team_name(m, m.human_team))
            } else {
                self.turn_label.clone()
            };
            self.draw_throw(cv, m, wheel, 0, team, &title);
        }
        if two && !vr {
            let t2 = m.human_team2;
            let title = format!("{}  {}", self.pad_label(1), team_name(m, t2));
            self.draw_throw(cv, m, v2(size.x - 205.0 - 400.0, size.y - 350.0), 1, t2, &title);
        }
        if self.oob_warn && self.aiming && !vr {
            let t = if self.net_min { "OUT OF BOUNDS" } else { "OUT OF BOUNDS: she would catch it out. Cancel the throw, or throw it anyway" };
            cv.fit(v2(size.x * 0.5 - 400.0, 190.0), t, Align::Center, 800.0, 22, c(1.0, 0.3, 0.25));
        }
        if self.aim_limit && self.aiming && !vr {
            let far = m.holder.map_or(0.0, |h| {
                let p = m.pl[h].pos;
                ((self.aim.x - p.x).powi(2) + (self.aim.z - p.z).powi(2)).sqrt()
            });
            let t = if self.net_min {
                format!("MAX RANGE {far:.0} m")
            } else {
                format!("MAX RANGE: the target stops where this throw reaches ({far:.0} m)")
            };
            cv.fit(v2(size.x * 0.5 - 400.0, 214.0), &t, Align::Center, 800.0, 20, LIMIT_TEXT);
        }
        if self.throw_paused {
            let t = if self.net_min { "HELD" } else { "HELD STILL WHILE YOU MAKE THE THROW" };
            cv.fit(v2(size.x * 0.5 - 250.0, 150.0), t, Align::Center, 500.0, 20, c(1.0, 0.9, 0.4));
        }
        if !m.ttb && !vr {
            self.draw_wind(cv, m, v2(size.x - 95.0, 200.0));
        }
        for gi in 0..(if two { 2 } else { 1 }) {
            let g = if gi == 0 { self.pad.clone() } else { self.pad2.clone() };
            if let Some(g) = g {
                if g.menu_open {
                    self.draw_menu(cv, &g);
                }
                if g.calls_open {
                    self.draw_calls(cv, &g);
                }
            }
        }
        if m.d_human() >= 0
            && !self.net_min
            && !m.huddle_open
            && !(m.phase == Phase::LINE_UP && m.pulling_team() == m.d_human())
            && !vr
        {
            self.draw_defence(cv, m, v2(size.x * 0.5, 222.0));
        }
        if m.pickup && m.spirit_open {
            self.draw_spirit(cv, m);
        }
        if m.huddle_open && !(m.pickup && m.spirit_open) {
            if two {
                let hw = (size.x * 0.48).min(if m.pickup { 800.0 } else { 640.0 });
                let (t1, t2) = (m.human_team, m.human_team2);
                let (l1, l2) = (self.pad_label(0), self.pad_label(1));
                self.draw_huddle(cv, m, t1, self.pad.clone(), size.x * 0.25, hw, &l1);
                self.draw_huddle(cv, m, t2, self.pad2.clone(), size.x * 0.75, hw, &l2);
            } else {
                let t = if self.view_team >= 0 { self.view_team } else { m.human_team };
                self.draw_huddle(cv, m, t, self.pad.clone(), size.x * 0.5, if m.pickup { 800.0 } else { 640.0 }, "");
            }
        } else if m.pull_aiming && m.is_human(m.pulling_team()) {
            let pt = m.pulling_team();
            let pg = if two && pt == m.human_team2 { self.pad2.clone() } else { self.pad.clone() };
            let who = if two && pg.is_some() {
                format!("{}, {}'s PULL", self.pad_label(pg.as_ref().unwrap().seat), team_name(m, pt))
            } else {
                "YOUR PULL".to_string()
            };
            self.draw_pull_menu(cv, m, &who);
        }
        if m.ttb {
        } else if m.tp_preview {
            self.note(&preview_note(true, self.kind), c(0.55, 0.75, 1.0));
        } else if m.practice == "throw" && m.tp_basket() {
            self.note(&preview_note(false, self.kind), ca(0.55, 0.75, 1.0, 0.75));
        }
        let cp = m.call_prompt_with(call_keys(self.kind));
        let ce = m.call_explain();
        if !ce.is_empty() && !self.net_min {
            self.note(&ce, c(1.0, 0.92, 0.75));
        }
        if !cp.is_empty() {
            self.note(&cp, c(1.0, 0.8, 0.4));
        } else {
            let mut lines: Vec<String> = vec![];
            let pads: Vec<Option<PadView>> = if two { vec![self.pad.clone(), self.pad2.clone()] } else { vec![self.pad.clone()] };
            for g in pads.iter() {
                m.acting = match g {
                    Some(g) if two => g.team_of(m),
                    _ => -1,
                };
                let can = m.human_can_call();
                m.acting = -1;
                if !can.is_empty() {
                    let kind = if two { g.as_ref().map_or(self.kind, |g| g.kind) } else { self.kind };
                    let key = if kind.has_keyboard() {
                        "V"
                    } else if g.as_ref().is_some_and(|g| g.simple) {
                        "Y"
                    } else {
                        "R3"
                    };
                    let pre = if two { format!("{}  ", self.pad_label(g.as_ref().map(|g| g.seat).unwrap_or(0))) } else { String::new() };
                    lines.push(format!("{}{}: {}", pre, key, can));
                }
            }
            if !lines.is_empty() {
                self.note(&lines.join("      "), c(1.0, 0.8, 0.4));
            } else if !two && !self.net_min {
                let ph = m.practice_hint();
                if !ph.is_empty() {
                    self.note(&ph, c(0.65, 0.95, 0.7));
                }
            }
        }
        if m.faking > 0.0 && m.holder.is_some() && m.is_human(m.offence) && !m.fake_kind.is_empty() {
            let what = match m.fake_kind.as_str() {
                "huck" => "FAKE: the huck",
                "pivot" => "FAKE",
                "dump" => "FAKE: the dump",
                "over" => "FAKE: over the top",
                "the other way" => "FAKE the other way",
                _ => "FAKE",
            };
            self.bottom.push((what.into(), c(1.0, 0.9, 0.3), 26));
        }
        if self.banner_left > 0.0 {
            self.draw_banner();
        }
        if let Some((what, next)) = m.stop_shown() {
            static SAID: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(-1);
            if std::env::var_os("VU_UI_LOG").is_some() && SAID.swap(m.stop_n, std::sync::atomic::Ordering::Relaxed) != m.stop_n {
                eprintln!("[stop] clock={:.2} {what} | {next}", m.clock);
            }
            let col = if what.starts_with("Goal") || what.starts_with("Callahan") || what.starts_with("Stopped") || what.starts_with("Reset") { c(0.6, 1.0, 0.6) } else { c(1.0, 0.75, 0.5) };
            self.bottom.push((what, col, 24));
            if !next.is_empty() {
                let who = if !crate::netplay::not_joiner() && !m.practice.is_empty() && m.phase == Phase::GOAL && m.pr_hold { "  (the host starts it)" } else { "" };
                self.bottom.push((format!("{next}{who}"), WHITE, 19));
            }
        } else if self.banner_left <= 0.0 && !m.practice.is_empty() && m.phase == Phase::GOAL && !m.pr_result.is_empty() {
            let r = m.pr_result.clone();
            let col = if r.starts_with("STOPPED") || r.starts_with("GOAL") || r.starts_with("CAUGHT") { c(0.6, 1.0, 0.6) } else { c(1.0, 0.75, 0.5) };
            self.bottom.push((r, col, 26));
        }
        if !self.dlg_rows.is_empty() {
            self.draw_dialog(cv, m);
        }
        if m.phase == Phase::OVER && !self.end_lines.is_empty() && !self.net_min {
            self.bottom.push((format!("FINAL:  {} {}  –  {} {}", crate::padlayer::team_word(m, 0), m.score[0], m.score[1], crate::padlayer::team_word(m, 1)), c(1.0, 0.85, 0.3), 24));
            for l in self.end_lines.clone() {
                self.bottom.push((l, WHITE, 17));
            }
        }
        if self.toast_left > 0.0 {
            let ta = (self.toast_left / 0.3).clamp(0.0, 1.0);
            self.bottom.push((self.toast.clone(), c(1.0, 0.9, 0.4).with_alpha(ta), 20));
        }
        let sh = m.shout_shown();
        if !sh.is_empty() {
            if let Some(who) = sh.at("by").p() {
                let fade = (1.0 - (m.clock - sh.at("t").f()) / k::SHOUT_SHOW).clamp(0.0, 1.0) as f32;
                let (t, n) = (m.pl[who].team, m.pl[who].number);
                self.bottom.push((
                    format!("{} #{}: {}", team_name(m, t).to_uppercase(), n, sh.at("text").s().to_uppercase()),
                    c(1.0, 0.55, 0.3).with_alpha(0.35 + 0.65 * fade),
                    30,
                ));
            }
        }
        self.draw_bottom(cv);
        self.draw_chat_log(cv);
        if let Some(t) = self.chat_line.clone() {
            let bw = 640.0f32.min(size.x - 32.0);
            let at = v2(size.x * 0.5 - bw * 0.5, size.y - 140.0);
            cv.rect(at, v2(bw, 34.0), ca(0.0, 0.0, 0.0, 0.72));
            cv.fit(at + v2(12.0, 23.0), &format!("Say: {t}_"), Align::Left, bw - 24.0, 17, WHITE);
            cv.fit(at + v2(12.0, 48.0), "Enter: send  ·  Esc: never mind", Align::Right, bw - 24.0, 12, ca(1.0, 1.0, 1.0, 0.75));
        }
    }

    fn draw_chat_log(&mut self, cv: &mut Canvas) {
        let size = cv.size;
        let bw = 560.0f32.min(size.x - 32.0);
        let show = !self.chat_log.is_empty() && (self.chat_line.is_some() || self.chat_since.is_some_and(|s| s < 30.0));
        if show {
            let n = self.chat_log.len() as f32;
            let bh = 26.0 + n * 20.0;
            let want = v2(size.x * 0.5 - bw * 0.5, 92.0);
            let at = cv.place(want, v2(bw, bh)).unwrap_or(want);
            cv.rect(at, v2(bw, bh), ca(0.0, 0.0, 0.0, 0.6));
            cv.fit(at + v2(10.0, 17.0), "CHAT", Align::Left, -1.0, 13, c(0.75, 0.95, 0.8));
            for (k, l) in self.chat_log.clone().iter().enumerate() {
                cv.fit(at + v2(10.0, 37.0 + k as f32 * 20.0), l, Align::Left, bw - 20.0, 16, WHITE);
            }
        }
        if self.chat_hint {
            cv.fit(v2(size.x * 0.5 + bw * 0.5, 84.0), "Enter: chat", Align::Right, -1.0, 13, ca(1.0, 1.0, 1.0, 0.7));
        }
    }

    fn draw_bottom(&mut self, cv: &mut Canvas) {
        if self.bottom.is_empty() {
            return;
        }
        let size = cv.size;
        let left = if size.x > 1100.0 { 360.0 } else { 20.0 };
        let right = size.x - if size.x > 1100.0 { 330.0 } else { 20.0 };
        let w = right - left;
        let mut h = 12.0;
        for e in &self.bottom {
            h += e.2 as f32 + 10.0;
        }
        let y0 = size.y - BOTTOM_FOOT - h;
        cv.rect(v2(left, y0), v2(w, h), ca(0.0, 0.0, 0.0, 0.5));
        cv.keep_out(v2(left, y0), v2(w, h));
        let mut y = y0 + 6.0;
        for e in self.bottom.clone() {
            y += e.2 as f32 + 4.0;
            cv.fit(v2(left, y), &e.0, Align::Center, w, e.2, e.1);
            y += 6.0;
        }
    }

    fn draw_dialog(&mut self, cv: &mut Canvas, m: &mut Match) {
        let size = cv.size;
        let w = 560.0;
        let rh = 34.0;
        let h = 148.0 + self.dlg_rows.len() as f32 * rh + 40.0;
        let mut o = v2(size.x * 0.5 - w * 0.5, size.y * 0.16);
        if m.ttb {
            o.x = 30.0;
        }
        cv.rect(o, v2(w, h), ca(0.04, 0.08, 0.06, 0.9));
        cv.rect_outline(o, v2(w, h), ca(0.4, 1.0, 0.5, 0.8), 2.0);
        let name = m.session_name();
        cv.fit(o + v2(0.0, 34.0), &name, Align::Center, w, 20, c(1.0, 0.9, 0.5));
        let n = m.pr_points.len();
        let line = if n > 0 {
            format!("This session: {} of 100 over {} play{}", m.session_score(), n, if n == 1 { "" } else { "s" })
        } else {
            "This session: not scored yet".to_string()
        };
        let tail = if m.ttb { String::new() } else { format!("   ·   a win scores {} now", (100.0 * m.pr_difficulty()).round() as i64) };
        cv.fit(o + v2(0.0, 62.0), &(line + &tail), Align::Center, w, 15, c(0.85, 0.95, 0.85));
        if !m.pr_intro.is_empty() {
            let t = m.pr_intro.clone();
            cv.multiline(o + v2(20.0, 90.0), &t, Align::Center, w - 40.0, 14.0, 2, c(0.8, 0.85, 0.8));
        }
        for (i, r) in self.dlg_rows.clone().iter().enumerate() {
            let y = o.y + 134.0 + i as f32 * rh;
            let on = r.2;
            if i == self.dlg_sel {
                cv.rect(v2(o.x + 20.0, y), v2(w - 40.0, rh - 4.0), ca(0.3, 0.9, 0.4, 0.35));
            }
            let ink = if on {
                if i == self.dlg_sel { WHITE } else { c(0.88, 0.88, 0.88) }
            } else {
                c(0.5, 0.52, 0.55)
            };
            cv.fit(v2(o.x + 36.0, y + rh * 0.66), &r.0, Align::Left, w * 0.45, 19, ink);
            let mut val = r.1.clone();
            if i >= 3 && on {
                val = format!("◀  {}  ▶", val.to_uppercase());
            }
            cv.fit(v2(o.x + w * 0.42, y + rh * 0.66), &val, Align::Right, w * 0.58 - 36.0, 17, if on { c(0.9, 0.95, 0.6) } else { c(0.5, 0.52, 0.55) });
        }
        cv.fit(v2(o.x, o.y + h - 16.0), &dialog_foot(self.kind), Align::Center, w, 14, c(0.75, 0.8, 0.75));
    }

    #[allow(dead_code)]
    pub fn draw_choice(&mut self, m: &Match) {
        let t = format!(
            "{}        next play  ▶{}        ({})",
            if self.can_replay { "◀  instant replay" } else { "" },
            if m.level_next { "        ▲  the next session" } else { "" },
            hints::hint(&hints::act::MOVE, self.kind)
        );
        self.bottom.push((t, WHITE, 20));
    }

    fn draw_replay(&mut self, cv: &mut Canvas) {
        let size = cv.size;
        let r = self.replay.clone().unwrap_or_default();
        let w = 300.0;
        let top = v2((size.x - w) * 0.5, 16.0);
        cv.rect(top, v2(w, 40.0), ca(0.0, 0.0, 0.0, 0.45));
        cv.fit(v2(top.x, top.y + 28.0), "REPLAY", Align::Center, w, 24, ca(1.0, 1.0, 1.0, 0.92));
        let note = replay_note(!r.label.is_empty(), self.kind);
        cv.fit(v2(top.x, top.y + 58.0), &note, Align::Center, w, 14, ca(1.0, 1.0, 1.0, 0.6));
        if !r.label.is_empty() {
            cv.rect(v2(24.0, size.y - 96.0), v2(420.0, 40.0), ca(0.0, 0.0, 0.0, 0.45));
            cv.fit(v2(36.0, size.y - 68.0), &r.label, Align::Left, 400.0, 22, c(1.0, 0.9, 0.5));
        }
    }

    fn draw_banner(&mut self) {
        let a = (self.banner_left / 0.4).clamp(0.0, 1.0);
        self.bottom.push((self.banner.clone(), c(1.0, 0.85, 0.25).with_alpha(a), 44));
        if !self.banner_sub.is_empty() {
            self.bottom.push((self.banner_sub.clone(), WHITE.with_alpha(a), 18));
        }
    }

    fn draw_map_v(&mut self, cv: &mut Canvas, m: &mut Match) {
        let size = cv.size;
        let mut f = self.map_fwd;
        if f.x.abs() >= f.z.abs() {
            f = Vec3::new(if f.x != 0.0 { f.x.signum() } else { 1.0 }, 0.0, 0.0);
        } else {
            f = Vec3::new(0.0, 0.0, f.z.signum());
        }
        let r = Vec3::new(-f.z, 0.0, f.x);
        let along = if f.x != 0.0 { L } else { W } as f32;
        let across = if f.x != 0.0 { W } else { L } as f32;
        let (mw, mh);
        if f.x != 0.0 {
            mh = MAP_VH.min(size.y - 200.0);
            mw = mh * across / along;
        } else {
            mw = MAP_W;
            mh = mw * along / across;
        }
        let o = v2(20.0, size.y - 30.0 - mh);
        crate::pick::screen_map(o, mw, mh, r, f, across, along);
        let pt = |p: vu_gd::Vec3| -> Vec2 {
            let p = Vec3::new(p.x, p.y, p.z);
            o + v2((0.5 + p.dot(r) / across) * mw, (0.5 - p.dot(f) / along) * mh)
        };
        let quad = |cv: &mut Canvas, x0: f64, x1: f64, col: Color| {
            let pts = [
                pt(vu_gd::Vec3::new(x0, 0.0, -HALF_W)),
                pt(vu_gd::Vec3::new(x1, 0.0, -HALF_W)),
                pt(vu_gd::Vec3::new(x1, 0.0, HALF_W)),
                pt(vu_gd::Vec3::new(x0, 0.0, HALF_W)),
            ];
            cv.polygon(&pts, col);
        };
        cv.rect(o - v2(4.0, 4.0), v2(mw + 8.0, mh + 8.0), ca(0.0, 0.0, 0.0, 0.5));
        cv.keep_out(o - v2(4.0, 4.0), v2(mw + 8.0, mh + 8.0));
        cv.rect(o, v2(mw, mh), ca(0.15, 0.45, 0.2, 0.85));
        quad(cv, -HALF_L, -GOAL_LINE, ca(0.1, 0.35, 0.15, 0.9));
        quad(cv, GOAL_LINE, HALF_L, ca(0.1, 0.35, 0.15, 0.9));
        cv.rect_outline(o, v2(mw, mh), ca(1.0, 1.0, 1.0, 0.7), 1.5);
        for gx in [-GOAL_LINE, GOAL_LINE] {
            cv.line(pt(vu_gd::Vec3::new(gx, 0.0, -HALF_W)), pt(vu_gd::Vec3::new(gx, 0.0, HALF_W)), ca(1.0, 1.0, 1.0, 0.7), 1.5);
        }
        if m.practice == "throw" {
            for w in m.walls.items() {
                let w = w.dict();
                let sz = w.at("size").v3();
                let half = vu_gd::Vec3::new(0.0, 0.0, -(sz.z as f64) * 0.5).rotated(vu_gd::Vec3::UP, w.at("yaw").f());
                let cc = w.at("c").v3();
                cv.line(pt(cc - half), pt(cc + half), c(0.7, 0.9, 1.0), 2.5);
            }
            if m.tp_basket() {
                cv.circle(pt(m.basket), 4.5, c(1.0, 0.55, 0.1));
            }
        }
        for t in 0..2 {
            for &p in &m.teams[t] {
                if m.pl[p].benched {
                    continue;
                }
                let q = pt(m.pl[p].pos);
                let col = self.team_cols[t];
                cv.circle(q, 4.5, col);
                let sc = col.to_srgba();
                if sc.red.max(sc.green).max(sc.blue) < 0.4 {
                    cv.arc(q, 4.5, 0.0, std::f32::consts::TAU, 12, ca(1.0, 1.0, 1.0, 0.6), 1.0);
                }
            }
        }
        for mk in self.marks.clone() {
            let mut q = pt(mk.pos);
            q = v2(q.x.clamp(o.x - 10.0, o.x + mw + 10.0), q.y.clamp(o.y - 10.0, o.y + mh + 10.0));
            if mk.filled {
                cv.arc(q, if mk.me { 8.0 } else { 7.0 }, 0.0, std::f32::consts::TAU, 20, mk.col, if mk.me { 3.0 } else { 2.5 });
            } else {
                cv.arc(q, 9.0, 0.0, std::f32::consts::TAU, 20, alpha(mk.col, 0.7), 1.5);
            }
        }
        if self.marks.is_empty() {
            if let Some(h) = m.human {
                if !m.pl[h].benched {
                    cv.arc(pt(m.pl[h].pos), 7.0, 0.0, std::f32::consts::TAU, 20, WHITE, 1.5);
                }
            }
        }
        if let Some(h) = m.holder {
            cv.arc(pt(m.pl[h].pos), 11.0, 0.0, std::f32::consts::TAU, 20, c(1.0, 0.9, 0.2), 1.5);
        }
        cv.circle(pt(m.disc.pos), 3.0, c(1.0, 1.0, 0.6));
        if self.aiming {
            if let Some(h) = m.holder {
                let a = pt(self.aim);
                let (lc, rc) = if self.aim_limit { (ca(1.0, 0.6, 0.1, 0.8), LIMIT_TEXT) } else { (ca(0.4, 1.0, 0.5, 0.8), c(0.4, 1.0, 0.5)) };
                cv.line(pt(m.pl[h].pos), a, lc, 1.5);
                cv.arc(a, 5.0, 0.0, std::f32::consts::TAU, 16, rc, 2.0);
            }
        }
    }

    fn draw_menu(&mut self, cv: &mut Canvas, g: &PadView) {
        let size = cv.size;
        let items = &g.menu_items;
        let w = 360.0;
        let h = 70.0 + items.len() as f32 * 34.0;
        let o = v2(size.x * 0.5 - w * 0.5, size.y * 0.5 - h * 0.5);
        cv.rect(o, v2(w, h), ca(0.04, 0.1, 0.07, 0.9));
        cv.rect_outline(o, v2(w, h), ca(0.4, 1.0, 0.5, 0.8), 2.0);
        cv.fit(o + v2(0.0, 32.0), if g.menu_defence { "CALLS" } else { "SET PLAYS" }, Align::Center, w, 22, WHITE);
        for (i, it) in items.iter().enumerate() {
            let y = o.y + 52.0 + i as f32 * 34.0;
            if i == g.menu_sel {
                cv.rect(v2(o.x + 20.0, y), v2(w - 40.0, 30.0), ca(0.3, 0.9, 0.4, 0.35));
            }
            let name = lookup(if g.menu_defence { k::DEF_NAMES } else { k::SET_NAMES }, it);
            cv.fit(v2(o.x, y + 22.0), &name, Align::Center, w, 18, WHITE);
        }
        cv.fit(v2(o.x, o.y + h - 6.0), if crate::pad::CAMERA_ON_L3 { "left stick: choose   B: run it   Back: close" } else { "left stick: choose   B: run it   Guide or Back: close" }, Align::Center, w, 12, c(0.75, 0.8, 0.75));
    }

    fn draw_calls(&mut self, cv: &mut Canvas, g: &PadView) {
        let size = cv.size;
        let cc = v2(size.x * 0.5, size.y * 0.42);
        let spot = |b: &str| match b {
            "Y" => v2(0.0, -70.0),
            "X" => v2(-150.0, 0.0),
            "B" => v2(150.0, 0.0),
            _ => v2(0.0, 70.0),
        };
        let col = |b: &str| match b {
            "Y" => c(0.95, 0.8, 0.2),
            "X" => c(0.3, 0.55, 1.0),
            "B" => c(0.95, 0.3, 0.25),
            _ => c(0.35, 0.85, 0.35),
        };
        cv.rect(cc - v2(300.0, 125.0), v2(600.0, 250.0), ca(0.04, 0.1, 0.07, 0.88));
        cv.rect_outline(cc - v2(300.0, 125.0), v2(600.0, 250.0), ca(0.4, 1.0, 0.5, 0.8), 2.0);
        cv.fit(cc + v2(-300.0, -100.0), if g.calls_ez { "END ZONE SETS" } else { "PLAY CALLS" }, Align::Center, 600.0, 20, WHITE);
        for it in &g.calls_items {
            let p = cc + spot(&it.0);
            cv.circle(p, 17.0, col(&it.0));
            cv.fit(p + v2(-17.0, 7.0), &it.0, Align::Center, 34.0, 18, BLACK);
            cv.fit(p + v2(-110.0, 40.0), &it.1, Align::Center, 220.0, 16, WHITE);
        }
    }

    fn draw_defence(&mut self, cv: &mut Canvas, m: &mut Match, at: Vec2) {
        let Some(me) = m.human else { return };
        let t = m.pl[me].team;
        let tu = t as usize;
        let mut parts: Vec<String> = vec![];
        let mut mine = format!("you #{}{}, {}% fresh", m.pl[me].number, kind_of(m, me), (m.pl[me].energy * 100.0).round() as i64);
        let on = if m.pl[me].role == "mark" && m.holder.is_some() { m.holder } else { m.pl[me].mark };
        if let Some(o) = on {
            mine += &format!(" on #{}{}", m.pl[o].number, kind_of(m, o));
        }
        parts.push(mine);
        match m.hd_who(me) {
            Some(true) => parts.push("COMPUTER RUNS YOU (STICK: TAKE OVER)".into()),
            Some(false) if m.auto_def_for(me) => parts.push("YOURS: THE COMPUTER TAKES OVER WHEN YOU LET GO".into()),
            Some(false) => parts.push("YOU MOVE ONLY WITH THE STICK OR ARROWS".into()),
            None => {}
        }
        if m.phase == Phase::FLIGHT && !m.is_pull && m.offence != t {
            parts.push(if m.up_called.at(t).b() { "UP!".into() } else { format!("({}: call UP!)", hints::hint(&up_call(self.fkeys), self.kind)) });
        }
        if m.defence[tu] == "zone" {
            parts.push("ZONE".into());
        }
        if m.poach.at(t).b() {
            parts.push("POACH".into());
        }
        if m.no_deep.at(t).b() {
            parts.push("NO DEEP".into());
        }
        if m.no_break.at(t).b() {
            parts.push("NO BREAK".into());
        }
        if m.strike_left.at(t).f() > 0.0 {
            parts.push("STRIKE!".into());
        }
        if m.deep_by.at(t).p() == Some(me) {
            parts.push("I'VE GOT DEEP".into());
        }
        if m.human_bid {
            parts.push("LAYOUT".into());
        }
        let marking = m.human_marking_();
        if marking {
            let pose = m.mark_pose_now();
            parts.push(if !pose.is_empty() { format!("STANCE: {}", lookup(k::POSE_NAMES, &pose).to_uppercase()) } else { "STANCE: ORDINARY".into() });
            if (m.mark_side().z as f64).abs() > 0.1 {
                let a = m.mark_around();
                parts.push(format!("MARK: {}", if a > 0.67 { "THE AROUND" } else if a < 0.33 { "THE INSIDE" } else { "BETWEEN" }));
            }
        }
        if !m.mark_guess.is_empty() {
            parts.push(format!("READING THE {}", m.mark_guess.to_uppercase()));
        }
        if m.guess_lock > 0.0 {
            parts.push("CLAWING THE AIR".into());
        }
        if m.pick_left > 0.0 || m.pick_pending {
            parts.push("PICK: play stopped".into());
        }
        cv.fit(at + v2(-500.0, 0.0), &parts.join("   ·   "), Align::Center, 1000.0, 18, c(1.0, 0.95, 0.6));
        let hc = m.help_call_shown();
        if !hc.is_empty() {
            if let Some(by) = hc.at("by").p() {
                let side = hc.at("side").i();
                let txt = format!(
                    "{}{}#{}: {}{}",
                    if side < 0 { "◀  " } else { "" },
                    "",
                    m.pl[by].number,
                    hc.at("text").s().to_uppercase(),
                    if side > 0 { "  ▶" } else { "" }
                );
                let a = (1.0 - (m.clock - hc.at("t").f()) / k::HELP_SHOW).clamp(0.0, 1.0) as f32;
                self.bottom.push((txt, c(1.0, 0.55, 0.3).with_alpha(a), 30));
            }
        }
    }

    fn draw_wind(&mut self, cv: &mut Canvas, m: &mut Match, cc: Vec2) {
        let wl = (m.wind.length()) as f32;
        if wl < 0.1 {
            return;
        }
        let f = self.map_fwd;
        let (right, up) = match &self.pad {
            Some(p) if p.screen_right != Vec3::ZERO => (p.screen_right, p.screen_up),
            _ => (Vec3::new(-f.z, 0.0, f.x), f),
        };
        let wv = Vec3::new(m.wind.x, m.wind.y, m.wind.z);
        let v = v2(wv.dot(right), -wv.dot(up)).normalize_or_zero();
        cv.circle(cc, 38.0, ca(0.0, 0.0, 0.0, 0.5));
        cv.keep_out(cc - v2(60.0, 44.0), v2(120.0, 108.0));
        if !m.practice.is_empty() && m.pr_windy {
            cv.arc(cc, 42.0, 0.0, std::f32::consts::TAU, 48, c(1.0, 0.85, 0.2), 6.0);
            cv.circle(cc, 38.0, ca(1.0, 0.85, 0.2, 0.25));
        }
        let col = c(0.7, 0.9, 1.0);
        let orth = v2(v.y, -v.x);
        cv.line(cc - v * 26.0, cc + v * 26.0, col, 4.0);
        cv.line(cc + v * 26.0, cc + v * 12.0 + orth * 9.0, col, 4.0);
        cv.line(cc + v * 26.0, cc + v * 12.0 - orth * 9.0, col, 4.0);
        let from = vu_sim::field::wind_from(m.wind).map_or(String::new(), |d| format!(" from {}", vu_sim::field::compass_short(d)));
        cv.fit(cc + v2(-60.0, 58.0), &format!("wind {:.0} m/s{from}", wl), Align::Center, 120.0, 14, WHITE);
    }

    fn draw_pull_menu(&mut self, cv: &mut Canvas, m: &mut Match, who: &str) {
        let size = cv.size;
        let w = 640.0;
        let o = v2(size.x * 0.5 - w * 0.5, size.y * 0.3);
        cv.rect(o, v2(w, 170.0), ca(0.04, 0.07, 0.12, 0.9));
        cv.rect_outline(o, v2(w, 170.0), ca(0.4, 0.7, 1.0, 0.8), 2.0);
        cv.fit(o + v2(0.0, 36.0), who, Align::Center, w, 24, c(1.0, 0.9, 0.5));
        for (i, st) in k::PULL_STYLES.iter().enumerate() {
            let about = match *st {
                "distance" => "a backhand, up high on its hyzer, levelling out and hovering down",
                _ => "outside in, it flies halfway, lands on its edge and rolls on (the hand to suit the wind)",
            };
            let on = m.pull_style == *st;
            let bpos = o + v2(20.0 + i as f32 * (w - 40.0) * 0.5, 54.0);
            let bsz = v2((w - 40.0) * 0.5 - 10.0, 72.0);
            cv.rect(bpos, bsz, if on { ca(0.2, 0.45, 0.9, 0.6) } else { ca(0.15, 0.17, 0.2, 0.6) });
            if on {
                cv.rect_outline(bpos, bsz, c(1.0, 0.9, 0.5), 2.0);
            }
            cv.fit(bpos + v2(0.0, 28.0), &lookup(k::PULL_STYLE_NAMES, st), Align::Center, bsz.x, 20, if on { WHITE } else { c(0.7, 0.72, 0.75) });
            let ab = cv.wrap(about, bsz.x - 16.0, 12.0);
            for (li, l) in ab.iter().take(2).enumerate() {
                cv.fit(bpos + v2(8.0, 47.0 + 15.0 * li as f32), l, Align::Center, bsz.x - 16.0, 12, if on { c(0.85, 0.88, 0.92) } else { c(0.55, 0.58, 0.62) });
            }
        }
        cv.fit(o + v2(0.0, 156.0), &pull_menu_hint(self.kind, self.btn_a), Align::Center, w, 15, c(0.75, 0.8, 0.9));
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_huddle(&mut self, cv: &mut Canvas, m: &mut Match, t: i64, g: Option<PadView>, cx: f32, w: f32, who: &str) {
        let size = cv.size;
        let h = if m.pickup { 340.0 } else { 300.0 };
        let o = v2(cx - w * 0.5, size.y * 0.28);
        cv.rect(o, v2(w, h), ca(0.04, 0.1, 0.07, 0.9));
        cv.rect_outline(o, v2(w, h), ca(0.4, 1.0, 0.5, 0.8), 2.0);
        let tu = t.clamp(0, 1) as usize;
        let pulling = m.pulling_team() == t;
        let word = if t >= 0 && (t as usize) < self.side_words.len() { self.side_words[t as usize].clone() } else { "HUDDLE".into() };
        let mut title = format!("{}  ·  you {}", word, if pulling { "pull" } else { "receive" });
        if !who.is_empty() {
            title = format!(
                "{}  ·  {} {}{}",
                who,
                m.names[tu],
                if pulling { "pull" } else { "receive" },
                if m.huddle_in[tu] { "  ·  READY" } else { "" }
            );
        }
        cv.fit(o + v2(0.0, 36.0), &title, Align::Center, w, 24, WHITE);
        let numbers: Vec<String> = m.teams[tu].iter().map(|&q| format!("#{}", m.pl[q].number)).collect();
        let numbers = numbers.join(", ");
        let kb = if who.is_empty() { self.kind } else { g.as_ref().map_or(InputKind::Pad, |g| g.kind) }.has_keyboard();
        let kk = |a: &'static str, b: &'static str| if kb { a } else { b };
        let mut rows: Vec<(String, String)> = vec![if self.seats_game || m.multi() {
            (String::new(), format!("line {}:  {}   (the players chosen stay on)", m.line_on.at(t).i() + 1, numbers))
        } else {
            (kk("num 4 / 6", "LB / RB").into(), format!("line {}:  {}", m.line_on.at(t).i() + 1, numbers))
        }];
        if m.pickup {
            rows = vec![(String::new(), "three women, two men on the field   rolling subs".into())];
            if !m.pickup_tip.is_empty() {
                rows.push((String::new(), m.pickup_tip.clone()));
            }
        }
        if pulling {
            let f = m.force[tu].clone();
            rows.push((kk("num 8 / 3", "Y / B").into(), format!("zone or person:  {}", if m.defence[tu] == "zone" { "ZONE" } else { "PERSON" })));
            rows.push((
                kk("arrows", "D-pad").into(),
                format!("force:  < forehand  > backhand  ^ straight up  v trap      now: {}", f),
            ));
        } else {
            rows.push((kk("num 8 / 3", "Y / B").into(), format!("horizontal or vertical:  {}", m.play[tu].to_uppercase())));
        }
        rows.push((kk("num 2 held", "X held").into(), format!("breathe together ({} of {})", m.breaths_done, k::BREATHS)));
        rows.push((kk("Space", "A").into(), "ready".into()));
        for (i, r) in rows.iter().enumerate() {
            let y = o.y + 80.0 + i as f32 * 36.0;
            cv.fit(v2(o.x + 30.0, y), &r.0, Align::Left, 110.0, 17, c(0.6, 1.0, 0.6));
            cv.fit(v2(o.x + 140.0, y), &r.1, Align::Left, w - 160.0, 17, WHITE);
        }
        if g.as_ref().is_some_and(|g| g.x_down) {
            let ph = m.breath_phase() as f32;
            let cc = v2(o.x + w - 70.0, o.y + h - 70.0);
            cv.circle(cc, 14.0 + 36.0 * ph, ca(0.5, 0.85, 1.0, 0.35));
            let word = if (m.breath_time % k::BREATH) < k::BREATH_IN { "in" } else { "out" };
            cv.fit(cc + v2(-60.0, 62.0), word, Align::Center, 120.0, 16, WHITE);
        }
    }

    fn draw_spirit(&mut self, cv: &mut Canvas, m: &mut Match) {
        if self.net_min {
            let sx = cv.size.x;
            cv.fit(v2(0.0, 90.0), "SPIRIT CIRCLE", Align::Center, sx, 26, ca(1.0, 1.0, 1.0, 0.9));
            return;
        }
        self.bottom.push(("SPIRIT CIRCLE".into(), WHITE, 22));
        for l in m.spirit_lines.items() {
            self.bottom.push((l.s().to_string(), c(0.9, 0.95, 0.9), 16));
        }
        self.bottom.push((spirit_hint(self.kind, self.btn_a), c(0.6, 1.0, 0.6), 16));
    }

    pub(crate) fn pad_cutter_lines(&self, m: &mut Match, team: i64) -> Vec<String> {
        let mut v = vec![];
        let runs = m.multi() || m.seat_for(team).is_some();
        v.push(if runs { "left stick: run".to_string() } else { "team-mates run".to_string() });
        if m.recv_may_() {
            v.push("LT: dive".to_string());
            v.push("RT: jump".to_string());
            v.push(format!("{}: to the disc", self.faces[0]));
        }
        v
    }

    fn draw_pad_cutter(&mut self, cv: &mut Canvas, m: &mut Match, o: Vec2, title: &str) {
        let team = m.offence;
        let cc = o + v2(75.0, 85.0);
        cv.keep_out(cc - v2(90.0, 110.0), v2(180.0, 200.0));
        cv.circle(cc, 78.0, ca(0.0, 0.0, 0.0, 0.5));
        cv.arc(cc, 78.0, 0.0, std::f32::consts::TAU, 48, ca(0.4, 0.8, 1.0, 0.4), 2.0);
        if !title.is_empty() {
            cv.fit(v2(o.x - 150.0, o.y - 78.0), title, Align::Right, 300.0, 18, c(0.6, 1.0, 0.6));
        }
        let lines = self.pad_cutter_lines(m, team);
        let top = cc.y - 9.0 * lines.len() as f32;
        cv.fit(v2(cc.x - 65.0, top - 8.0), "NO DISC", Align::Center, 130.0, 14, c(1.0, 0.9, 0.5));
        for (i, l) in lines.iter().enumerate() {
            cv.fit(v2(cc.x - 65.0, top + 12.0 + 18.0 * i as f32), l, Align::Center, 130.0, 13, WHITE);
        }
        if !self.net_min {
            cv.fit(v2(o.x - 150.0, o.y - 34.0), "Cutter", Align::Right, 300.0, 18, WHITE);
        }
    }

    fn draw_throw(&mut self, cv: &mut Canvas, m: &mut Match, o: Vec2, gi: usize, team: i64, title: &str) {
        let g = if gi == 0 { self.pad.clone() } else { self.pad2.clone() };
        let size = cv.size;
        if self.keys.is_some() && gi == 0 {
            if !self.throw_panel || !keys_chart_up(m) {
                return;
            }
            self.draw_keys(cv, m, o, g.as_ref(), team);
            return;
        }
        if !keys_chart_up(m) {
            return;
        }
        if m.offence == team && g.as_ref().is_some_and(|g| g.no_disc) {
            self.draw_pad_cutter(cv, m, o, title);
            return;
        }
        let cc = o + v2(75.0, 85.0);
        cv.keep_out(cc - v2(90.0, 110.0), v2(180.0, 200.0));
        cv.circle(cc, 78.0, ca(0.0, 0.0, 0.0, 0.5));
        cv.arc(cc, 78.0, 0.0, std::f32::consts::TAU, 48, ca(0.4, 0.8, 1.0, 0.7), 2.0);
        if !title.is_empty() {
            cv.fit(v2(o.x - 150.0, o.y - 78.0), title, Align::Right, 300.0, 18, c(0.6, 1.0, 0.6));
        }
        let on_o = m.offence == team;
        cv.rect(cc - v2(13.0, 48.0), v2(26.0, 96.0), c(0.25, 0.25, 0.28));
        cv.rect(cc - v2(48.0, 13.0), v2(96.0, 26.0), c(0.25, 0.25, 0.28));
        let arms = [("hammer", "read hammer", v2(0.0, -60.0)), ("dump", "read dump", v2(0.0, 68.0)), ("backhand", "read bh", v2(-62.0, 4.0)), ("forehand", "read fh", v2(62.0, 4.0))];
        for a in arms {
            let lit = !on_o && m.mark_guess == a.0;
            let mut label = if on_o { a.0 } else { a.1 };
            if on_o && a.0 == "dump" && g.as_ref().is_some_and(|g| g.y_down) {
                label = "floater";
            }
            cv.fit(cc + a.2 - v2(50.0, 0.0), label, Align::Center, 100.0, 13, if lit { c(1.0, 0.85, 0.3) } else { WHITE });
        }
        if !on_o {
            let tu = team.clamp(0, 1) as usize;
            let f = m.force_now(team);
            let what = if m.defence[tu] == "zone" {
                "zone".to_string()
            } else {
                format!("man, {}", if f == "trap" { "trap".to_string() } else if f == "straight" { "straight up".to_string() } else { format!("force {}", f) })
            };
            if self.net_min {
                return;
            }
            cv.fit(v2(o.x - 150.0, o.y - 34.0), &format!("Defence: {}", what), Align::Right, 300.0, 18, WHITE);
            let on = format!(
                "{}{}{}",
                if m.poach.at(team).b() { "  poach ON" } else { "" },
                if m.no_deep.at(team).b() { "  no deep ON" } else { "" },
                if m.deep_by.at(team).p().is_some() { "  I've got deep" } else { "" }
            );
            let simple = g.as_ref().is_some_and(|g| g.simple);
            let mk = m.marker_();
            let marking = m.human.is_some() && m.human == mk;
            let keys = if simple {
                "A play the disc  B nearest  X switch!"
            } else if marking {
                "Y tight  X strike  B deny high  A up!   LB/RB defender"
            } else {
                "A up!  B switch!  X I've got deep  Y poach  LB/RB defender"
            };
            let kx = cc.x.min(size.x - 208.0);
            cv.fit(v2(kx - 200.0, cc.y + 116.0), &format!("{}{}", keys, on), Align::Center, 400.0, 13, WHITE);
            cv.fit(
                v2(kx - 200.0, cc.y + 134.0),
                if simple { "LT lay out  RT jump  Back held: the calls" } else { "LT lay out  RT jump  LB/RB defender  L3 the mark  Back held: calls" },
                Align::Center,
                400.0,
                12,
                c(0.8, 0.85, 0.8),
            );
            return;
        }
        if let Some(g) = &g {
            for i in 0..2 {
                let v = if i == 0 { g.lt } else { g.rt };
                let bx = cc.x - 78.0 + i as f32 * 120.0;
                cv.rect(v2(bx, cc.y + 104.0), v2(36.0, 8.0), c(0.15, 0.15, 0.18));
                cv.rect(v2(bx, cc.y + 104.0), v2(36.0 * v, 8.0), c(0.4, 1.0, 0.5));
                let lt_name = if g.lb_down || g.rb_down { if g.x_down { "LT bent bounce" } else { "LT hook high" } } else { "LT bounce" };
                if !self.net_min {
                    cv.fit(v2(bx - 10.0, cc.y + 126.0), if i == 0 { lt_name } else { "RT more" }, Align::Left, -1.0, 12, WHITE);
                }
            }
            let holding = m.phase == Phase::HOLD && !m.huddle_open && m.offence == team;
            if g.x_down && holding {
                cv.fit(v2(cc.x - 60.0, cc.y + 144.0), &format!("{}: LOW RELEASE", self.faces[2]), Align::Center, 120.0, 14, c(1.0, 0.9, 0.3));
            } else if g.y_down && holding {
                cv.fit(v2(cc.x - 60.0, cc.y + 144.0), &format!("{}: HIGH RELEASE", self.faces[3]), Align::Center, 120.0, 14, c(1.0, 0.9, 0.3));
            }
        }
        if self.net_min {
            return;
        }
        cv.fit(v2(o.x - 150.0, o.y - 34.0), &format!("Throw: {}", self.throw_text), Align::Right, 300.0, 18, WHITE);
        let simple = g.as_ref().is_some_and(|g| g.simple);
        let path = g.as_ref().is_some_and(|g| g.path);
        let kx = cc.x.min(size.x - 258.0);
        cv.fit(v2(kx - 250.0, cc.y + 162.0), &dpad_line(simple, &self.faces), Align::Center, 500.0, 12, c(0.8, 0.85, 0.8));
        cv.fit(v2(kx - 250.0, cc.y + 178.0), if path { DPAD_RELEASE } else { DPAD_PRESS }, Align::Center, 500.0, 12, c(0.8, 0.85, 0.8));
        if g.as_ref().is_some_and(|g| g.free) {
            cv.fit(v2(o.x - 250.0, o.y - 56.0), "target: a free spot (left stick), the throw goes there", Align::Right, 400.0, 15, c(0.7, 1.0, 0.9));
        } else if g.as_ref().is_some_and(|g| g.snapped.is_none()) {
            cv.fit(v2(o.x - 350.0, o.y - 56.0), STICKS_LINE, Align::Right, 500.0, 13, c(0.8, 0.85, 0.8));
        }
        if let Some(q) = g.as_ref().and_then(|g| g.snapped) {
            let cutting = m.is_cutting(Some(q));
            let t = format!("locked: #{}{}, {}", m.pl[q].number, if !m.pl[q].kind.is_empty() { format!(" ({})", kind_name(&m.pl[q].kind)) } else { String::new() }, if cutting { "cutting" } else { "open" });
            cv.fit(v2(o.x - 250.0, o.y - 56.0), &t, Align::Right, 400.0, 15, c(0.7, 1.0, 0.9));
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn key_box(&self, cv: &mut Canvas, at: Vec2, w: f32, h: f32, cap: &str, what: &str, lit: bool, pips: i32, fk_cap: bool) {
        const FKEY: &[(&str, &str)] = &[("1", "F1"), ("2", "F2"), ("3", "F3"), ("4", "F4"), ("5", "F5"), ("6", "F6"), ("7", "F7"), ("8", "F8"), ("9", "F9"), ("0", "F10"), (".", "F11"), ("Ent", "F12"), ("/", "⇧F1"), ("*", "⇧F2"), ("-", "⇧F3"), ("+", "⇧F4"), ("Num", "F-keys")];
        cv.rect(at, v2(w, h), if lit { ca(1.0, 0.85, 0.3, 0.85) } else { ca(0.12, 0.13, 0.16, 0.82) });
        cv.rect_outline(at, v2(w, h), ca(0.6, 0.65, 0.7, 0.9), 1.0);
        let ink = if lit { c(0.05, 0.05, 0.05) } else { WHITE };
        let mut cap = cap.to_string();
        if self.fkeys && fk_cap {
            let first = cap.split(' ').next().unwrap_or("").to_string();
            if let Some((_, f)) = FKEY.iter().find(|(k, _)| *k == first) {
                cap = format!("{}{}", f, &cap[first.len()..]);
            }
        }
        cv.fit(at + v2(4.0, 13.0), &cap, Align::Left, w - 6.0, 12, alpha(ink, 0.75));
        for (i, l) in what.split('\n').enumerate() {
            cv.fit(at + v2(0.0, 26.0 + i as f32 * 11.0), l, Align::Center, w, 10, ink);
        }
        if pips >= -1 {
            for i in 0..4 {
                let on = i <= pips;
                cv.rect(at + v2(w - 9.0, h - 7.0 - i as f32 * 7.0), v2(5.0, 5.0), if on { c(0.1, 0.5, 0.2) } else { alpha(ink, 0.25) });
            }
        }
    }

    pub(crate) fn key_cells(&self, m: &mut Match, kv: &KeysView, g: Option<&PadView>, team: i64) -> Vec<KeyCell> {
        fn set(v: &mut Vec<KeyCell>, id: &'static str, what: &str, lit: bool, pips: i32) {
            let c = KeyCell { id, cap: String::new(), what: what.to_string(), lit, pips };
            match v.iter_mut().find(|o| o.id == id) {
                Some(o) => *o = c,
                None => v.push(c),
            }
        }
        let on_o = m.offence == team;
        let mut v: Vec<KeyCell> = vec![];
        let recv = on_o && m.recv_may_();
        if on_o && self.keys_cutter {
            for a in ["up", "left", "down", "right"] {
                set(&mut v, a, "run", false, -2);
            }
            if recv {
                set(&mut v, "7", "dive", false, -2);
                set(&mut v, "9", "jump", false, -2);
                set(&mut v, "U", "to the\ndisc", false, -2);
            }
        } else if on_o {
            let bump = kv.lb || kv.rb;
            let floater = kv.y;
            set(&mut v, "7", if recv { "dive" } else if bump { "hook\nhigh" } else { "bounce" }, !recv && kv.lt_level >= 0, if recv { -2 } else { kv.lt_level });
            set(&mut v, "8", "high", kv.y, -2);
            set(&mut v, "9", if recv { "jump" } else if kv.arrow == Some(Arrow::Down) || floater { "▼: cloud" } else { "more" }, !recv && kv.rt_level >= 0, if recv { -2 } else { kv.rt_level });
            set(&mut v, "4", "inside-\nout", kv.lb, -2);
            set(&mut v, "5", if kv.arrow.is_some() || kv.fake { "fake" } else { "pivot\nfake" }, kv.fake, -2);
            set(&mut v, "6", "outside-\nin", kv.rb, -2);
            set(&mut v, "1", "", false, -2);
            set(&mut v, "2", "low", kv.x, -2);
            set(&mut v, "3", "calls", g.is_some_and(|g| g.calls_open), -2);
            set(&mut v, "0", "clear", false, -2);
            set(&mut v, ".", "aim\n12 m", false, -2);
            set(&mut v, "-", "level\n−", false, -2);
            set(&mut v, "+", "level\n+", false, -2);
            set(&mut v, "Ent", "next\ncut", false, -2);
            set(&mut v, "N", "next\ncut", false, -2);
            set(&mut v, "Num", "", false, -2);
            set(&mut v, "/", "the six", false, -2);
            set(&mut v, "*", "", false, -2);
            if !self.keys_advanced {
                set(&mut v, "1", "low\nbackhand", false, -2);
                set(&mut v, "3", "low\nforehand", false, -2);
                if !recv {
                    set(&mut v, "7", "o-in hook\nbackhand", false, -2);
                    set(&mut v, "9", "o-in hook\nforehand", false, -2);
                }
                set(&mut v, "-", "", false, -2);
                set(&mut v, "+", "", false, -2);
                set(&mut v, "/", "Advanced", false, -2);
            }
            let dn = if kv.rt_level >= 0 { if kv.y { "high\ncloud" } else { "cloud" } } else if floater { "floater" } else { "dump" };
            set(&mut v, "up", "hammer", kv.arrow == Some(Arrow::Up), -2);
            set(&mut v, "left", "backhand", kv.arrow == Some(Arrow::Left), -2);
            set(&mut v, "down", dn, kv.arrow == Some(Arrow::Down), -2);
            set(&mut v, "right", "forehand", kv.arrow == Some(Arrow::Right), -2);
            for (id, what) in TOP_ROW {
                let on = id != "T9" || vu_sim::throw_bundle::udbh_on();
                set(&mut v, id, if on { what } else { "" }, false, -2);
            }
            set(&mut v, "H", "high", kv.high, -2);
            set(&mut v, "Shift", "bent back\n+arrow: fake", false, -2);
            if vu_sim::fixes::thrower_pivot() {
                set(&mut v, "Q", "pivot", false, -2);
                set(&mut v, "E", "pivot", false, -2);
            }
            if recv {
                set(&mut v, "U", "to the\ndisc", false, -2);
            }
            if !kv.thrower {
                for id in ["up", "left", "down", "right", "5", ".", "Ent", "N", "Shift", "Q", "E"] {
                    set(&mut v, id, "", false, -2);
                }
                for (id, _) in TOP_ROW {
                    set(&mut v, id, "", false, -2);
                }
                if !self.keys_advanced {
                    for id in ["1", "3"] {
                        set(&mut v, id, "", false, -2);
                    }
                    if !recv {
                        for id in ["7", "9"] {
                            set(&mut v, id, "", false, -2);
                        }
                    }
                }
            }
        } else {
            let tu = team.clamp(0, 1) as usize;
            let pose = if team >= 0 { m.mark_pose.at(team).s().to_string() } else { String::new() };
            let f = if team >= 0 { m.force_now(team) } else { String::new() };
            let zone = team >= 0 && m.defence[tu] == "zone";
            set(&mut v, "7", "lay out", false, -2);
            set(&mut v, "8", "tight\nand low", pose == "tight", -2);
            set(&mut v, "9", "jump", false, -2);
            set(&mut v, "4", "force\nbackhand", !zone && f == "backhand", -2);
            set(&mut v, "5", "take\nmouse's", false, -2);
            set(&mut v, "6", "force\nforehand", !zone && f == "forehand", -2);
            set(&mut v, "1", "Switch!", false, -2);
            set(&mut v, "2", "strike", pose == "strike", -2);
            set(&mut v, "3", "deny\nhigh", pose == "deny_high", -2);
            set(&mut v, "0", "Up!", false, -2);
            set(&mut v, ".", "the\nmark", false, -2);
            set(&mut v, "-", "man", team >= 0 && !zone, -2);
            set(&mut v, "+", "trap", !zone && f == "trap", -2);
            set(&mut v, "Ent", "", false, -2);
            set(&mut v, "Num", "", false, -2);
            set(&mut v, "/", "straight\nup", !zone && f == "straight", -2);
            set(&mut v, "*", "zone", zone, -2);
            for a in ["up", "left", "down", "right"] {
                set(&mut v, a, "run", false, -2);
            }
            if m.holder.is_none() {
                for id in ["8", "2", "3"] {
                    set(&mut v, id, "", false, -2);
                }
            }
        }
        set(&mut v, "Tab", "next\nplayer", false, -2);
        set(&mut v, "C", "camera", false, -2);
        for c in v.iter_mut() {
            c.cap = match c.id {
                "up" => "▲".into(),
                "left" => "◀".into(),
                "down" => "▼".into(),
                "right" => "▶".into(),
                id if id.starts_with('T') && id.len() == 2 => id[1..].to_string(),
                id => id.to_string(),
            };
            c.lit |= kv.held_id(c.id) && !c.what.is_empty();
        }
        v
    }

    fn draw_keys(&mut self, cv: &mut Canvas, m: &mut Match, o: Vec2, g: Option<&PadView>, team: i64) {
        let size = cv.size;
        let cutter = m.offence == team && self.keys_cutter;
        let kv = self.keys.clone().unwrap_or_else(KeysView::new);
        let waiting = m.offence == team && !cutter && !kv.thrower;
        let on_o = m.offence == team && !cutter && !waiting;
        let (kw, kh, kg) = (KEY_W, KEY_H, KEY_GAP);
        let mut base = v2(size.x - 4.0 * (kw + kg) - 20.0, o.y - 20.0);
        if m.ttb {
            base = v2(3.0 * (kw + kg) + 46.0, size.y - 5.0 * (kh + kg) - 60.0);
        }
        let top_h = if on_o { kh + 8.0 } else { 0.0 };
        let cell = |col: f32, row: f32| base + v2(col * (kw + kg), row * (kh + kg));
        let bg_at = base - v2(3.0 * (kw + kg) + 26.0, 26.0 + top_h);
        let bg_size = v2(7.0 * (kw + kg) + 36.0, 5.0 * (kh + kg) + 34.0 + top_h);
        cv.rect(bg_at, bg_size, ca(0.0, 0.0, 0.0, 0.45));
        cv.keep_out(bg_at, bg_size);
        let fk = self.fkeys;
        if !self.net_min {
            let t = if cutter && m.recv_may_() {
                "KEYBOARD: you are a cutter: the arrows run you, 7 dives, 9 jumps, U runs to the disc".to_string()
            } else if cutter {
                "KEYBOARD: you are a cutter: the arrows run you".to_string()
            } else if waiting {
                format!("KEYBOARD: your team's disc, not in your hands: the {} set your next throw", if fk { "F-keys" } else { "number pad's keys" })
            } else if on_o {
                if !self.keys_advanced {
                    let how = if crate::input::press_throws() { "a press" } else { "hold, let go" };
                    format!("KEYBOARD: the six throws, a key each ({how}); {}: every throw", if fk { "Shift+F1" } else { "num /" })
                } else {
                    let how = if crate::input::press_throws() { "a press, the options first" } else { "hold, let go" };
                    format!("KEYBOARD: the arrows throw ({how}), the {} set the throw", if fk { "F-keys" } else { "number pad's keys" })
                }
            } else {
                format!("KEYBOARD: the arrows run, the {} defend (at once)", if fk { "F-keys" } else { "number pad keys" })
            };
            cv.fit(base + v2(-3.0 * (kw + kg) - 18.0, -9.0), &t, Align::Left, -1.0, 12, c(0.75, 0.95, 0.8));
        }
        let cells = self.key_cells(m, &kv, g, team);
        let get = |id: &str| cells.iter().find(|c| c.id == id).cloned().unwrap_or(KeyCell { id: "", cap: id.to_string(), what: String::new(), lit: false, pips: -2 });
        let place: [(&str, f32, f32); 14] = [
            ("7", 0.0, 1.0),
            ("8", 1.0, 1.0),
            ("9", 2.0, 1.0),
            ("4", 0.0, 2.0),
            ("5", 1.0, 2.0),
            ("6", 2.0, 2.0),
            ("1", 0.0, 3.0),
            ("2", 1.0, 3.0),
            ("3", 2.0, 3.0),
            (".", 2.0, 4.0),
            ("-", 3.0, 0.0),
            ("Num", 0.0, 0.0),
            ("/", 1.0, 0.0),
            ("*", 2.0, 0.0),
        ];
        for (key, cx, cy) in place {
            let en = get(key);
            self.key_box(cv, cell(cx, cy), kw, kh, &en.cap, &en.what, en.lit, en.pips, true);
        }
        let z = get("0");
        self.key_box(cv, cell(0.0, 4.0), 2.0 * kw + kg, kh, "0", &z.what, z.lit, -2, true);
        let p = get("+");
        self.key_box(cv, cell(3.0, 1.0), kw, 2.0 * kh + kg, "+", &p.what, p.lit, -2, true);
        let en = get("Ent");
        self.key_box(cv, cell(3.0, 3.0), kw, 2.0 * kh + kg, "Ent", &en.what, en.lit, -2, true);
        let ax = base.x - 3.0 * (kw + kg) - 14.0;
        let ay = base.y + 3.0 * (kh + kg);
        for (id, cx, cy) in [("up", 1.0, 0.0), ("left", 0.0, 1.0), ("down", 1.0, 1.0), ("right", 2.0, 1.0), ("Tab", 0.0, 0.0), ("C", 2.0, 0.0)] {
            let a = get(id);
            self.key_box(cv, v2(ax + cx * (kw + kg), ay + cy * (kh + kg)), kw, kh, &a.cap, &a.what, a.lit, -2, false);
        }
        for (i, id) in ["Q", "E", "U"].iter().enumerate() {
            if let Some(q) = cells.iter().find(|c| c.id == *id) {
                self.key_box(cv, v2(ax + i as f32 * (kw + kg), base.y), kw, kh, &q.cap, &q.what, q.lit, -2, false);
            }
        }
        if let Some(q) = cells.iter().find(|c| c.id == "N") {
            self.key_box(cv, v2(ax, base.y + kh + kg), kw, kh, &q.cap, &q.what, q.lit, -2, false);
        }
        if on_o {
            let x0 = base.x - 3.0 * (kw + kg) - 20.0;
            let wtot = 7.0 * (kw + kg) + 24.0;
            let gap = 3.0;
            let unit = (wtot - 10.0 * gap) / 11.8;
            let y = bg_at.y + 4.0;
            let mut x = x0;
            for (id, _) in TOP_ROW.iter().chain([("H", ""), ("Shift", "")].iter()) {
                let w = if *id == "Shift" { 1.8 * unit } else { unit };
                let t = get(id);
                self.key_box(cv, v2(x, y), w, kh, &t.cap, &t.what, t.lit, -2, false);
                x += w + gap;
            }
        }
        if self.net_min {
            if !self.keys_note.is_empty() {
                cv.fit(v2(base.x - 400.0, base.y + 5.0 * (kh + kg) + 8.0), &self.keys_note.clone(), Align::Right, 600.0, 14, c(1.0, 0.9, 0.4));
            }
            return;
        }
        let dim = c(0.8, 0.85, 0.8);
        if on_o {
            cv.fit(v2(ax, ay - 46.0), "mouse: aim", Align::Left, -1.0, 12, dim);
        }
        if !cutter && !waiting {
            cv.fit(
                v2(ax, ay - 30.0),
                if on_o { "right-click: lock on" } else if fk { "mouse + F5: take that player" } else { "mouse + 5: take that player" },
                Align::Left,
                -1.0,
                12,
                dim,
            );
        }
        if on_o {
            cv.fit(v2(ax, ay - 14.0), if fk { "F12 or N: next cut" } else { "num Ent or N: next cut" }, Align::Left, -1.0, 12, dim);
        }
        cv.fit(
            v2(ax, if on_o { ay - 62.0 } else { ay - 46.0 }),
            if self.tight { "SPACE: TIGHT VIEW, 25%  ON" } else { "Space: tight view, 25%" },
            Align::Left,
            -1.0,
            if self.tight { 14 } else { 12 },
            if self.tight { c(1.0, 0.85, 0.3) } else { dim },
        );
        let foot = base.y + 5.0 * (kh + kg) + 4.0;
        if !self.keys_note.is_empty() {
            cv.fit(v2(base.x - 400.0, foot + 4.0), &self.keys_note.clone(), Align::Right, 600.0, 14, c(1.0, 0.9, 0.4));
        }
        if cutter {
            cv.fit(v2(base.x - 400.0, base.y - 34.0 - top_h), "You cut: get open for the disc", Align::Right, 600.0, 18, WHITE);
        } else if on_o {
            cv.fit(v2(base.x - 400.0, base.y - 34.0 - top_h), &format!("Throw: {}", self.throw_text), Align::Right, 600.0, 18, WHITE);
        } else {
            let tu = team.clamp(0, 1) as usize;
            let f = m.force_now(team);
            let what = if m.defence[tu] == "zone" {
                "zone".to_string()
            } else {
                format!("man, {}", if f == "trap" { "trap".to_string() } else if f == "straight" { "straight up".to_string() } else { format!("force {}", f) })
            };
            cv.fit(v2(base.x - 400.0, base.y - 34.0 - top_h), &format!("Defence: {}", what), Align::Right, 600.0, 18, WHITE);
        }
        let _ = gv;
        let _ = (ENDZONE, size);
    }
}

fn probe(mut sim: NonSendMut<Sim>) {
    let Some(n) = std::env::var("VU_HUD_PROBE").ok().and_then(|v| v.parse::<u64>().ok()) else { return };
    let mut last = String::new();
    for _ in 0..n {
        sim.tick();
        let m = &mut sim.m;
        let cp = m.call_prompt();
        let s = format!(
            "phase {} huddle {} pull_aiming {} spirit {} offence {} call '{}' goals {}",
            m.phase,
            m.huddle_open,
            m.pull_aiming,
            m.spirit_open,
            m.offence,
            cp,
            m.stats.at("goals").i()
        );
        if s != last {
            eprintln!("probe tick {}: {}", sim.ticks, s);
            last = s;
        }
    }
    std::process::exit(0);
}

fn force_state(hud: &mut PlayHud, m: &mut Match) {
    let Ok(what) = std::env::var("VU_HUD_FORCE") else { return };
    let mut pad = PadView { team: -1, ..default() };
    for what in what.split(',') {
    match what {
        "stall" => {
            m.stall = 7.0;
            m.stall_called = 7;
        }
        "huddle" => {
            m.huddles = true;
            m.huddle_open = true;
        }
        "pull" => {
            m.huddle_open = false;
            m.pull_self = true;
            m.open_pull_menu_();
        }
        "call" => {
            let (f, by) = (m.teams[m.human_team.max(0) as usize][0], m.teams[1 - m.human_team.max(0) as usize][0]);
            let d = vu_sim::var::Dict::new();
            d.set("fouled", vu_sim::var::Var::P(f));
            d.set("by", vu_sim::var::Var::P(by));
            d.set("caller", 1 - m.human_team.max(0));
            m.call = d;
        }
        "calls" => {
            pad.calls_open = true;
            pad.calls_items = k::CALLS
                .iter()
                .map(|(b, id)| (b.to_string(), lookup(k::CALL_NAMES, id)))
                .collect();
        }
        "menu" => {
            pad.menu_open = true;
            pad.menu_sel = 1;
            pad.menu_items = k::SET_PLAYS.iter().map(|s| s.to_string()).collect();
        }
        "wheel" => {
            pad.lt = 0.4;
            pad.rt = 0.8;
            hud.net_min = false;
            hud.throw_text = "INSIDE-OUT, AIR BOUNCE".into();
        }
        "wind" => {
            m.wind = vu_gd::Vec3::new(4.0, 0.0, 2.5);
            m.wind_base = m.wind;
        }
        _ => {}
    }
    if matches!(what, "calls" | "menu" | "wheel") {
        hud.pad = Some(pad.clone());
        hud.keys = None;
    }
    }
}

fn pad_view(g: &crate::pad::Gamepad) -> PadView {
    let v = |a: vu_gd::Vec3| Vec3::new(a.x, a.y, a.z);
    PadView {
        seat: g.seat,
        kind: InputKind::Pad,
        team: g.team,
        simple: g.scheme == "simple",
        path: g.release_throws,
        x_down: g.x_down,
        y_down: g.y_down,
        lb_down: g.lb_down,
        rb_down: g.rb_down,
        lt: g.lt as f32,
        rt: g.rt as f32,
        menu_open: g.menu_open,
        menu_defence: g.menu_defence,
        menu_sel: g.menu_sel,
        menu_items: if g.menu_open { g.menu_items() } else { vec![] },
        calls_open: g.calls_open,
        calls_ez: g.calls_ez,
        calls_items: if g.calls_open { g.calls_items() } else { vec![] },
        snapped: g.snapped,
        free: g.free_aim,
        screen_right: v(g.screen_right),
        screen_up: v(g.screen_up),
        no_disc: false,
    }
}

pub(crate) fn feed_pads(hud: &mut PlayHud, h: &crate::input::Human, m: &mut Match, bevy_keys: &ButtonInput<KeyCode>) {
    use crate::pad::Gamepad;
    let two = m.two_players();
    let dev = h.pad_device();
    let dev2 = if two { h.seat_device(m, 1) } else { -1 };
    let pad_on = dev >= 0 || h.keyboard || dev2 >= 0;
    let off = if m.pull_aiming { m.pulling_team() } else { m.offence };
    let op: &Gamepad = if two && h.pad.team_of(m) != off { &h.pad2 } else { &h.pad };
    let mut aiming = op.aiming && pad_on && op.aim_set;
    let joiner_aim = !crate::netplay::not_joiner() && m.human_aiming && m.holder.is_some_and(|p| m.pl[p].team == m.human_team);
    aiming |= joiner_aim && pad_on;
    hud.pad_on = pad_on;
    hud.btn_a = h.btn("a");
    hud.faces = [h.btn("a"), h.btn("b"), h.btn("x"), h.btn("y")];
    hud.aiming = aiming;
    hud.oob_warn = aiming && op.snapped.is_some() && m.lead_out(op.snapped);
    hud.aim_limit = aiming && m.human_aim_limit;
    hud.aim_size = if joiner_aim { m.human_aim_size } else { op.aim_size };
    hud.kind = h.hint_kind();
    let two_here = two && h.remote2.is_none();
    let thrower1 = if crate::netplay::not_joiner() && !h.mirror { h.pad.aiming } else { h.keys_thrower(m) };
    let no_disc1 = m.offence == h.pad.team_of(m) && !thrower1;
    let no_disc2 = two && m.offence == h.pad2.team_of(m) && !h.pad2.aiming;
    hud.pad = Some(PadView { kind: h.seat_kind(0, two_here), no_disc: no_disc1, ..pad_view(&h.pad) });
    hud.pad2 = if two { Some(PadView { kind: if h.remote2.is_some() { InputKind::Pad } else { h.seat_kind(1, two_here) }, no_disc: no_disc2, ..pad_view(&h.pad2) }) } else { None };
    hud.swap_pads = h.swap_pads && h.remote2.is_none();
    hud.turn_label = if m.tp_turns() { format!("PAD {}'S THROW", m.tp_turn + 1) } else { String::new() };
    hud.turn_banner = h.turns.banner();
    hud.turn_colour = h.turns.current().map(|p| p.colour.clone()).unwrap_or_default();
    hud.turn_hint = h.turns.pass_hint(h.hint_kind());
    hud.turn_board = if h.turns.between > 0.0 { h.turns.board() } else { vec![] };
    hud.fkeys = h.fkeys;
    hud.keys_advanced = h.keys_advanced;
    hud.keys_cutter = h.keys_cutter(m);
    hud.throw_panel = h.s.key_chart;
    hud.throw_paused = h.throw_paused;
    hud.tight = h.tight;
    hud.aim = if joiner_aim { m.human_aim } else { op.aim };
    hud.keys_note = if h.keys_note_left > 0.0 { keyboard_note(&h.keys.note) } else { String::new() };
    hud.throw_text = throw_text(h, m, op);
    hud.keys = if h.keys_on() && m.human_team >= 0 {
        let kt = &h.keys;
        let mut held: Vec<KeyCode> = bevy_keys.get_pressed().cloned().collect();
        for code in h.held.iter() {
            let pad_key = if h.fkeys { crate::input::fkey_pad(*code, h.shift_held()) } else { None };
            for kc in [crate::input::bevy_key(*code), pad_key.and_then(crate::input::bevy_key)].into_iter().flatten() {
                if !held.contains(&kc) {
                    held.push(kc);
                }
            }
        }
        if h.fkeys {
            for kc in bevy_keys.get_pressed() {
                let code = crate::input::godot_key(*kc).and_then(|c| crate::input::fkey_pad(c, h.shift_held())).and_then(crate::input::bevy_key);
                if let Some(pk) = code.filter(|pk| !held.contains(pk)) {
                    held.push(pk);
                }
            }
        }
        use vu_sim::key_throw::keys as gk;
        Some(KeysView {
            arrow: match kt.arrow {
                a if a == gk::UP => Some(Arrow::Up),
                a if a == gk::LEFT => Some(Arrow::Left),
                a if a == gk::DOWN => Some(Arrow::Down),
                a if a == gk::RIGHT => Some(Arrow::Right),
                _ => None,
            },
            lb: kt.lb,
            rb: kt.rb,
            x: kt.x,
            y: kt.y,
            fake: kt.fake,
            lt_level: kt.lt_level as i32,
            rt_level: kt.rt_level as i32,
            held,
            high: h.high,
            thrower: h.keys_thrower(m),
        })
    } else {
        None
    };
}

pub(crate) fn throw_text(h: &crate::input::Human, m: &mut Match, tp: &crate::pad::Gamepad) -> String {
    if tp.aiming && !tp.aim_set {
        let two_here = m.two_players() && h.remote2.is_none();
        let how = if h.seat_kind(0, two_here).has_keyboard() && std::ptr::eq(tp, &h.pad) { "the mouse, or num Enter for the next cut" } else { "the left or right stick" };
        return format!("NO TARGET (that cut is over): {}", how);
    }
    if h.pad_device() < 0 && !h.keyboard {
        return String::new();
    }
    let _ = m;
    let o = tp.throw_opts();
    let mut parts: Vec<String> = vec![];
    if o.get("oi", false).b() {
        parts.push("INSIDE-OUT".into());
    } else if o.get("io", false).b() {
        parts.push("OUTSIDE-IN".into());
    }
    if o.get("touch", false).b() {
        parts.push("TOUCH".into());
    }
    if o.has("bounce") {
        parts.push(format!("AIR BOUNCE {}%", (o.at("bounce").f() * 100.0) as i64));
    }
    if o.has("hook") {
        parts.push(format!("HOOKED HIGH {}%", (o.at("hook").f() * 100.0) as i64));
    }
    if o.has("more") {
        parts.push(format!("MORE {}%", (o.at("more").f() * 100.0) as i64));
    }
    if o.has("high") {
        parts.push("HIGH RELEASE".into());
    }
    if o.get("fake_first", false).b() {
        parts.push("FAKE FIRST".into());
    }
    if parts.is_empty() { "FLAT".into() } else { parts.join(", ") }
}

#[cfg(test)]
mod inner_card_tests {
    use super::inner_card_text;
    use vu_sim::match_::Match;

    #[test]
    fn the_player_card_reads_the_holders_inner_world() {
        let mut m = Match::new(1, 0);
        let p = m.teams[0][2];
        m.holder = Some(p);
        {
            let mut inn = m.pl[p].inner.as_ref().expect("a player has an inner world").borrow_mut();
            inn.nerves = 0.34;
            inn.self_energy = 0.8;
            inn.firefighter = 0.0;
            inn.manager = 0.3;
        }
        let t = inner_card_text(&m).expect("a card for the holder");
        assert_eq!(t[0], format!("{} #{}   Self 80%", m.names[0], m.pl[p].number));
        assert_eq!(t[1], "nerves  ■■■□□□□□□□");
        assert_eq!(t[2], "manager blended: playing it safe");
    }
}

#[cfg(test)]
mod drill_title_tests {
    use super::drill_title;
    use vu_sim::match_::Match;

    #[test]
    fn titles_as_the_menu_says_them() {
        let mut m = Match::new(1, 0);
        m.practice = "cup_pop".into();
        assert_eq!(drill_title(&m), "Against the cup");
        m.practice = "breakaway".into();
        assert_eq!(drill_title(&m), "Breakaway");
        m.practice = "no_such_drill".into();
        assert_eq!(drill_title(&m), "No Such Drill");
    }
}

#[cfg(test)]
mod beside_score_tests {
    use super::beside_score;

    #[test]
    fn the_stall_count_and_the_turnover_note_beside_the_score() {
        assert_eq!(beside_score(true, 4, false, false, false), "    Stalling 4");
        assert_eq!(beside_score(true, 0, false, false, false), "");
        assert_eq!(beside_score(false, 4, false, false, false), "", "no disc held: no count");
        assert_eq!(beside_score(true, 4, true, true, false), "    Stalling 4");
        assert_eq!(beside_score(true, 0, true, true, false), "    Stalling 0", "her disc, no count yet: still the cue");
        assert_eq!(beside_score(true, 4, true, false, false), "", "a team-mate's or the other team's disc: hidden");
        assert_eq!(beside_score(false, 0, true, false, false), "");
        assert_eq!(beside_score(false, 0, false, false, true), "    Turnover");
        assert_eq!(beside_score(false, 0, true, false, true), "    Turnover");
        assert_eq!(beside_score(true, 2, true, true, true), "    Turnover    Stalling 2");
        assert_eq!(beside_score(true, 2, true, false, true), "    Turnover");
    }
}

pub fn corner_hint(kind: InputKind) -> String {
    hints::legend_sep(kind, &[(hints::act::MENU, ""), (crate::practice_card::SHEET, "")], "", "  ·  ")
}

pub fn preview_note(on: bool, kind: InputKind) -> String {
    if on {
        let again = hints::pick(kind, "G again", "L3 again or R3");
        format!("PREVIEW: each throw shows its flight as a blue ribbon      {again}: throw for real")
    } else {
        let k = hints::pick(kind, "G", "L3 (the left stick pressed in)");
        format!("{k}: preview the flight as a blue ribbon, without throwing")
    }
}

pub fn dialog_foot(kind: InputKind) -> String {
    hints::pick(kind, "▲▼ choose   ◀▶ change   Space, Enter or a click: do it   R: replay", "▲▼ choose   ◀▶ change   A: do it").to_string()
}

pub fn replay_note(goal: bool, kind: InputKind) -> String {
    match (kind.is_pad(), goal) {
        (false, false) => "R ends it".into(),
        (false, true) => "R ends it  (or Esc)".into(),
        (true, false) => "R3 ends it".into(),
        (true, true) => "R3 ends it  (or A)".into(),
    }
}

pub fn up_call(fkeys: bool) -> Ctl {
    Ctl::new(if fkeys { "F10" } else { "num 0" }, "RB")
}

pub fn call_keys(kind: InputKind) -> [&'static str; 3] {
    if kind.is_pad() { ["A", "B", "B"] } else { ["Y", "N", "Backspace"] }
}

pub fn keyboard_note(note: &str) -> String {
    let n = note.replace(" (LB)", "").replace(" (RB)", "").replace(" (X)", "").replace(" (Y)", "").replace(" (A)", "");
    let n = n.replace("a trigger's level", "the level");
    if let Some(r) = n.strip_prefix("LT ") {
        format!("bounce {r}")
    } else if let Some(r) = n.strip_prefix("RT ") {
        format!("more {r}")
    } else {
        n
    }
}

pub fn pull_menu_hint(kind: InputKind, btn_a: &'static str) -> String {
    hints::legend_sep(
        kind,
        &[(Ctl::new("arrows", "D-pad / left stick / bumpers"), "choose"), (Ctl::new("Space", btn_a), "pull")],
        ": ",
        "     ",
    )
}

pub fn spirit_hint(kind: InputKind, btn_a: &'static str) -> String {
    hints::legend_sep(kind, &[(Ctl::new("Space", btn_a), "another game"), (hints::act::MENU, "the menu")], ": ", "    ")
}

pub const STICKS_LINE: &str = "Left stick: move the target anywhere   Right stick: snap it to a team-mate";
pub const DPAD_PRESS: &str = "One press throws  (Settings: Throw on press)";
pub const DPAD_RELEASE: &str = "Hold a throw to see its path and reach; let go to throw  (Settings: Throw on press)";

pub fn dpad_line(simple: bool, faces: &[&str; 4]) -> String {
    let f = |i: usize| faces[i];
    if simple {
        format!("D-pad throws: up hammer, left backhand, right forehand, down dump    {}: the throw chosen for you   {}: dump   {}: huck", f(0), f(1), f(3))
    } else {
        format!("D-pad throws: up hammer, left backhand, right forehand, down dump    LB, RB, {}, {} held first change the throw", f(2), f(3))
    }
}

#[cfg(test)]
mod dpad_line_tests {
    #[test]
    fn the_wheel_says_what_the_dpad_throws_in_each_control_set() {
        let faces = ["A", "B", "X", "Y"];
        let s = super::dpad_line(true, &faces);
        assert!(s.starts_with("D-pad throws: up hammer, left backhand, right forehand, down dump") && s.contains("A: the throw chosen for you") && s.contains("Y: huck"), "{s}");
        let f = super::dpad_line(false, &faces);
        assert!(f.starts_with("D-pad throws: up hammer") && f.contains("LB, RB, X, Y held first"), "{f}");
    }
}

#[cfg(test)]
mod keyboard_chart_tests {
    use super::{feed_pads, PlayHud};
    use bevy::prelude::{ButtonInput, KeyCode};
    use vu_sim::match_::Match;

    #[test]
    fn the_keyboard_chart_is_for_the_keyboard_player_only() {
        let keys = ButtonInput::<KeyCode>::default();
        let mut m = Match::new(1, 0);
        m.human_team = 0;
        let chart = |h: &crate::input::Human, m: &mut Match| {
            let mut hud = PlayHud::default();
            feed_pads(&mut hud, h, m, &keys);
            hud.keys.is_some()
        };
        let mut h = crate::input::Human::new(crate::args::init(true));
        h.keyboard = true;
        assert!(chart(&h, &mut m), "keyboard mode, the keys in use: the chart");
        h.pad_live = true;
        assert!(!chart(&h, &mut m), "a pad pressed since the last key: no chart");
        h.pad_live = false;
        h.keyboard = false;
        assert!(!chart(&h, &mut m), "pad mode: no chart");
        let mut plan = iq_sgwplay::seats::Plan::new("ultimate", "local", vec![iq_sgwplay::seats::Seat::with(0, "here", "gilrs:0", 0), iq_sgwplay::seats::Seat::new(1)]);
        plan.seats[0].name = "Ann".into();
        h.s.keyboard = true;
        h.keyboard = true;
        h.apply_here_plan(&plan);
        assert!(!chart(&h, &mut m), "the pad's seat: no chart");
        let mut plan = iq_sgwplay::seats::Plan::new("ultimate", "local", vec![iq_sgwplay::seats::Seat::with(0, "here", "keyboard", 0), iq_sgwplay::seats::Seat::with(1, "here", "gilrs:0", 1)]);
        plan.seats[0].name = "Ann".into();
        plan.seats[1].name = "Bo".into();
        let mut h = crate::input::Human::new(crate::args::init(true));
        h.devices.push(crate::input::Dev { id: 0, name: "pad 0".into(), raw: Default::default(), entity: None });
        h.apply_here_plan(&plan);
        h.note_device(&crate::input::RawEv::Pad(crate::bindings::PadEvent::Button { device: 0, index: 0, pressed: true }));
        assert!(chart(&h, &mut m), "the keyboard's seat keeps its chart");
    }
}
