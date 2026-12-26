// SPDX-License-Identifier: MPL-2.0

use super::analysis::Analysis;
use super::canvas::{measure, Align, Canvas};
use super::*;
use bevy::prelude::{Color, Vec2, Vec3};
use vu_sim::demo::DemoPlay;
use vu_sim::intro::IntroPlay;
use vu_sim::match_::{Phase, DT};

fn rgb(r: f32, g: f32, b: f32) -> Color {
    Color::srgb(r, g, b)
}
fn rgba(r: f32, g: f32, b: f32, a: f32) -> Color {
    Color::srgba(r, g, b, a)
}

pub enum Run {
    Intro(Box<IntroPlay>),
    Demo(Box<DemoPlay>),
}

pub struct IntroRun {
    pub run: Run,
    huddles_was: bool,
    own_was: bool,
    look: Vec3,
    pos: Vec3,
    fov: f32,
    cam_was: usize,
    pub paused: bool,
    pub view: usize,
}

pub fn start_intro(ui: &mut Ui, c: &mut Ctx) {
    ui.rec_end(c, false);
    if ui.watch.is_some() {
        ui.stop_watch(c);
    }
    ui.close_menu(c);
    ui.menu.show_main();
    c.h.tight = false;
    let huddles_was = c.sim.m.huddles;
    let own_was = c.sim.m.own_want;
    c.sim.m.own_want = false;
    let mut x = Box::new(IntroPlay::new());
    x.setup(&mut c.sim.m);
    c.sim.m.huddle_open = false;
    let d = c.sim.m.disc.pos;
    add_bench_bodies(c, &x);
    ui.intro = Some(IntroRun { run: Run::Intro(x), huddles_was, own_was, look: Vec3::new(d.x, 0.0, 0.0), pos: c.cam.last.pos, fov: 27.0, cam_was: c.cam.mode, paused: false, view: 0 });
    c.h.menu_up = true;
}

fn add_bench_bodies(c: &mut Ctx, x: &IntroPlay) {
    use crate::athlete::{roster_variant, AthleteState};
    let n = c.sim.m.pl.len();
    c.sim.bodies.truncate(n);
    let line = c.sim.m.line_on.at(0).i();
    for (i, b) in x.bench.iter().enumerate() {
        let v = roster_variant(0, i, 1 - line);
        let h = vu_sim::match_::consts::MATCH_HEIGHTS[1][i % 7] as f32;
        let mut a = AthleteState::new(&c.sim.db, v, 0, b.number, h, false, 500 + i as u32);
        a.pos = crate::sim::gd(b.pos);
        a.prev_pos = a.pos;
        a.yaw = if x.d >= 0 { std::f32::consts::FRAC_PI_2 } else { -std::f32::consts::FRAC_PI_2 };
        c.sim.bodies.push(a);
    }
}

fn bench_bodies_tick(c: &mut Ctx, x: &IntroPlay) {
    use crate::athlete::Inputs;
    let n = c.sim.m.pl.len();
    let look = crate::sim::gd(c.sim.m.disc.pos);
    let db = c.sim.db.clone();
    static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let nf = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    if nf % 120 == 0 && std::env::var("VU_BENCH_LOG").is_ok() {
        let p0 = x.bench.first().map(|b| (b.pos.x, b.pos.z)).unwrap_or_default();
        eprintln!("vu_view: intro frame {} stage {} after {:.2} frozen {} bench {} first at {:.1},{:.1}", nf, x.stage, x.after, x.frozen, x.bench.len(), p0.0, p0.1);
    }
    for (k, b) in x.bench.iter().enumerate() {
        let Some(a) = c.sim.bodies.get_mut(n + k) else { break };
        let pv = crate::cues::player_view(b);
        a.visible = true;
        a.update(&db, &pv, &Inputs { look, ..Default::default() }, DT as f32);
    }
}

pub fn start_demo(ui: &mut Ui, c: &mut Ctx) {
    ui.rec_end(c, false);
    if ui.watch.is_some() {
        ui.stop_watch(c);
    }
    ui.close_menu(c);
    c.h.tight = false;
    let huddles_was = c.sim.m.huddles;
    let mut x = Box::new(DemoPlay::new());
    x.setup(&mut c.sim.m);
    c.sim.m.huddle_open = false;
    let r = crate::sim::gd(c.sim.m.pl[x.receiver].pos);
    ui.intro = Some(IntroRun { run: Run::Demo(x), huddles_was, own_was: c.sim.m.own_want, look: r, pos: c.cam.last.pos, fov: 50.0, cam_was: c.cam.mode, paused: false, view: 0 });
    c.h.menu_up = true;
}

pub fn demo_keys(kind: iq_pad::InputKind) -> String {
    use iq_pad::hints::{self, Ctl};
    let rows = [
        (Ctl::new("Space", "A"), "pause"),
        (Ctl::new("R", "Y"), "again"),
        (Ctl::new("\u{25c0} \u{25b6}", "\u{25c0} \u{25b6}"), "the other hand"),
        (Ctl::new("C", "Back"), "view"),
        (Ctl::new("Esc", "B"), "leave"),
    ];
    hints::legend_sep(kind, &rows, ": ", "   ")
}
pub const DEMO_VIEWS: [&str; 5] = ["behind the thrower", "the sideline", "from above", "the thrower's eyes", "the receiver's eyes"];

fn demo_again(ui: &mut Ui, c: &mut Ctx, lefty: Option<bool>) {
    let Some(r) = ui.intro.as_mut() else { return };
    let Run::Demo(x) = &mut r.run else { return };
    let m = &mut c.sim.m;
    x.restore(m);
    let hand = lefty.unwrap_or(x.lefty);
    let mut n = Box::new(DemoPlay::new());
    n.lefty = hand;
    n.setup(m);
    m.huddle_open = false;
    **x = *n;
    r.paused = false;
    r.look = crate::sim::gd(m.pl[x.receiver].pos);
}

pub fn intro_input(ui: &mut Ui, c: &mut Ctx, ev: MenuEv) {
    if matches!(ui.intro.as_ref().map(|r| &r.run), Some(Run::Demo(_))) {
        let (b, k) = match ev {
            MenuEv::Btn { index, .. } => (index, -1),
            MenuEv::Key { code, .. } => (-1, code),
            _ => return,
        };
        let lefty = ui.intro.as_ref().and_then(|r| if let Run::Demo(x) = &r.run { Some(x.lefty) } else { None }).unwrap_or(false);
        if k == KEY_ESCAPE || b == jb::B || b == jb::START {
            end_run(ui, c);
        } else if k == KEY_SPACE || b == jb::A {
            if let Some(r) = ui.intro.as_mut() {
                r.paused = !r.paused;
            }
        } else if k == KEY_R || b == jb::Y {
            demo_again(ui, c, None);
        } else if k == KEY_LEFT || k == KEY_RIGHT || b == jb::DPAD_LEFT || b == jb::DPAD_RIGHT {
            demo_again(ui, c, Some(!lefty));
        } else if k == KEY_C || b == jb::BACK {
            if let Some(r) = ui.intro.as_mut() {
                r.view = (r.view + 1) % DEMO_VIEWS.len();
            }
        }
        return;
    }
    if matches!(ev, MenuEv::Key { .. } | MenuEv::Btn { .. }) {
        end_run(ui, c);
    }
}

fn end_run(ui: &mut Ui, c: &mut Ctx) {
    let Some(mut r) = ui.intro.take() else { return };
    let n = c.sim.m.pl.len();
    c.sim.bodies.truncate(n);
    if let Run::Intro(x) = &r.run {
        if std::env::var("VU_BENCH_LOG").is_ok() {
            eprintln!("vu_view: intro over at {:.1} s (after goal {:.1} s; phase {:?} offence {} human {} huddles {} speed {} realism {}){}", x.t, x.after, c.sim.m.phase, c.sim.m.offence, c.sim.m.human_team, c.sim.m.huddles, c.sim.m.game_speed, c.sim.m.realism, if x.failed.is_empty() { String::new() } else { format!(": {}", x.failed) });
        }
    }
    let m = &mut c.sim.m;
    match &mut r.run {
        Run::Intro(x) => x.restore(m),
        Run::Demo(x) => x.restore(m),
    }
    m.scripted = false;
    m.calls_on = true;
    m.cannot_catch = vu_sim::var::Arr::new();
    m.pop = vu_sim::var::Dict::new();
    m.huddles = r.huddles_was;
    m.own_want = r.own_was;
    m.score = vec![0, 0];
    m.start_point(1);
    m.huddle_open = m.huddles && m.phase == Phase::LINE_UP;
    for p in m.pl.iter_mut() {
        p.steer = vu_gd::Vec3::ZERO;
        p.lift = 0.0;
        if !p.cheer.is_empty() {
            p.cheer.clear();
            p.cheer_n += 1;
        }
    }
    c.cam.vista = None;
    let _ = r.cam_was;
    c.cam.mode = c.cam.default_mode(c.sim.m.realism);
    c.sim.pose_only();
    ui.open_menu(c);
}

fn intro_tick(ui: &mut Ui, c: &mut Ctx) {
    let Some(r) = ui.intro.as_mut() else { return };
    let m = &mut c.sim.m;
    let steps;
    let done;
    match &mut r.run {
        Run::Intro(x) => {
            x.tick(m, DT);
            steps = x.sim_steps();
            done = x.done;
        }
        Run::Demo(x) => {
            if !r.paused {
                x.tick(m, DT);
            }
            steps = x.sim_steps() && !r.paused;
            done = x.done;
        }
    }
    if steps {
        c.sim.tick();
    } else {
        c.sim.pose_only();
    }
    if let Some(IntroRun { run: Run::Intro(x), .. }) = ui.intro.as_ref() {
        bench_bodies_tick(c, x);
    }
    if done {
        end_run(ui, c);
        return;
    }
    let r = ui.intro.as_mut().unwrap();
    let m = &c.sim.m;
    let dt = DT as f32;
    match &r.run {
        Run::Intro(x) => {
            let d = x.d as f32;
            let (up0, back0, fov0) = (9.0f32, 17.0f32, 27.0f32);
            let dp = crate::sim::gd(m.disc.pos);
            let mut want = Vec3::new(dp.x + x.lead() as f32 * 3.0, 0.0, (dp.z * 0.35).clamp(-6.0, 6.0));
            let (mut fov, mut up, mut at_z) = (fov0, up0, vu_sim::field::HALF_W as f32 + back0);
            let frozen = x.frozen && m.holder.is_some();
            if frozen {
                want = Vec3::new(x.pile_at.x, x.pile_at.y, x.pile_at.z);
                fov = 34.0;
                up = 4.2;
                at_z = x.pile_at.z + 6.5;
            }
            r.look = r.look.lerp(want, (dt * 1.6).clamp(0.0, 1.0));
            r.fov += (fov - r.fov) * (dt * 1.5).clamp(0.0, 1.0);
            let k = (dt * if x.frozen { 1.2 } else { 3.0 }).clamp(0.0, 1.0);
            let target = Vec3::new(r.look.x + if x.frozen { d * 8.0 } else { 0.0 }, up, at_z);
            r.pos = r.pos.lerp(target, k);
            let at = r.look + Vec3::new(0.0, if x.frozen { 0.5 } else { 0.8 }, 0.0);
            c.cam.vista = Some([r.pos.x, r.pos.y, r.pos.z, at.x, at.y, at.z, r.fov]);
        }
        Run::Demo(x) => {
            let rv = crate::sim::gd(m.pl[x.receiver].pos);
            let th = crate::sim::gd(m.pl[x.thrower].pos);
            let line = Vec3::new(rv.x - th.x, 0.0, rv.z - th.z).normalize_or_zero();
            let at = th - line * 7.0 + Vec3::new(0.0, 7.5, 0.0);
            let mid = th.lerp(rv, 0.5) + Vec3::new(0.0, 0.6, 0.0);
            let look = if m.phase == Phase::FLIGHT { mid.lerp(crate::sim::gd(m.disc.pos), 0.25) } else { mid };
            let hw = vu_sim::field::HALF_W as f32;
            let (at, look, fov) = match r.view {
                1 => (Vec3::new(mid.x, 3.0, hw + 9.0), look, 50.0),
                2 => (mid + Vec3::new(0.0, 34.0, 4.0), mid, 50.0),
                v @ (3 | 4) => {
                    let (me, other) = if v == 3 { (x.thrower, x.receiver) } else { (x.receiver, x.thrower) };
                    let eye = crate::camera::CameraRig::eye(m, me);
                    let aim = if m.phase == Phase::FLIGHT { crate::sim::gd(m.disc.pos) } else { crate::sim::gd(m.pl[other].pos) + Vec3::new(0.0, 1.2, 0.0) };
                    (eye, aim, 70.0)
                }
                _ => (at, look, 50.0),
            };
            let eyes = r.view >= 3;
            r.pos = if eyes { at } else { r.pos.lerp(at, (dt * 3.0).clamp(0.0, 1.0)) };
            r.look = if eyes { look } else { r.look.lerp(look, (dt * 4.0).clamp(0.0, 1.0)) };
            c.cam.vista = Some([r.pos.x, r.pos.y, r.pos.z, r.look.x, r.look.y, r.look.z, fov]);
        }
    }
}

pub fn screens_tick(ui: &mut Ui, c: &mut Ctx) {
    if let Some(want) = ui.want_scene.take() {
        ui.scene_pickup = want;
    }
    if ui.intro.is_some() {
        intro_tick(ui, c);
        return;
    }
    if ui.bind_left > 0.0 && !c.h.bind1.capturing.is_empty() {
        ui.bind_left -= DT;
        if ui.bind_left <= 0.0 {
            c.h.bind1.cancel_capture();
            menu::labels(ui, c);
        }
    }
    if ui.watch.is_some() {
        if !ui.menu.visible {
            ui.watch_step(c, DT);
        }
        return;
    }
    if c.h.out.replay != ui.replay_seen {
        ui.replay_seen = c.h.out.replay;
        let m = &mut c.sim.m;
        if !m.practice.is_empty() && !m.pickup {
            if ui.replay.can_start(m, false) {
                ui.replay.wait = true;
            }
        } else if ui.replay.start(m, true, 1) {
            c.h.pad.clear_held();
        }
    }
    if ui.replay.wait {
        let m = &mut c.sim.m;
        let after_kept = ui.replay.frames.iter().rev().take_while(|f| f.ph == Phase::GOAL).count() as f64 * DT;
        if !ui.replay.can_start(m, false) {
            ui.replay.wait = false;
        } else if after_kept >= super::record::AFTER || m.phase_time > pause_total(m) * 0.7 {
            ui.replay.wait = false;
            ui.replay.start(m, false, 3);
        }
    }
    crate::headset::set_replaying(ui.replay.playing);
    if ui.replay.playing || ui.replay.trans {
        let m = &mut c.sim.m;
        ui.replay.update(m, DT);
        if ui.replay.playing {
            let (p, t, f) = ui.replay.camera(m, DT as f32);
            c.cam.vista = Some([p[0], p[1], p[2], t[0], t[1], t[2], f]);
            c.sim.pose_only();
        }
    }
    if ui.replay.finished {
        ui.replay.finished = false;
        c.cam.vista = None;
        c.sim.pose_only();
        let m = &mut c.sim.m;
        m.phase_time = m.phase_time.min(pause_total(m) - 1.0);
    }
    if ui.replay.playing {
        ui.dialog_tick(c);
        return;
    }
    if c.sim.ticks != ui.last_ticks {
        ui.last_ticks = c.sim.ticks;
        ui.rec.tick(&c.sim.m);
        let m = &mut c.sim.m;
        ui.replay.record(m);
    }
    let m = &mut c.sim.m;
    if m.phase != Phase::OVER {
        ui.over_logged = false;
    }
    if m.phase == Phase::OVER && !ui.over_logged && m.practice.is_empty() && ui.watch.is_none() && ui.attract.is_none() {
        ui.over_logged = true;
        game_over(ui, c);
    }
    let m = &mut c.sim.m;
    if ui.rec.on && m.phase == Phase::OVER {
        ui.rec_end(c, true);
    }
    let m = &mut c.sim.m;
    if c.h.s.auto_replays && ui.replay.can_start_goal(m) && m.phase_time >= super::record::GOAL_AT && !c.h.pad.paused && !crate::args::config().shot {
        let n = if m.pickup { 1 } else { 3 };
        ui.replay.start_goal(m, n);
    }
    ui.dialog_tick(c);
}

fn pause_total(m: &vu_sim::match_::Match) -> f64 {
    use vu_sim::match_::consts::*;
    if m.practice.is_empty() {
        GOAL_PAUSE
    } else if m.practice == "throw" {
        TP_WAIT
    } else if m.practice == "defence_drill" || m.practice == "mark_drill" {
        TP_WAIT.max(PR_PAUSE * 0.8)
    } else {
        PR_PAUSE
    }
}

fn game_over(ui: &mut Ui, c: &mut Ctx) {
    let m = &mut c.sim.m;
    let hex = |col: [f32; 3]| format!("#{:02x}{:02x}{:02x}", (col[0] * 255.0) as u8, (col[1] * 255.0) as u8, (col[2] * 255.0) as u8);
    let s0 = &ui.rec.stats0;
    let st = |m: &vu_sim::match_::Match, k: &str| m.stats.get(k, 0i64).i() - s0.iter().find(|(a, _)| a == k).map_or(0, |x| x.1);
    let mut teams: Vec<serde_json::Value> = Vec::new();
    let mut players: Vec<serde_json::Value> = Vec::new();
    for t in 0..2usize {
        let mut causes = serde_json::Map::new();
        let pre = format!("t{t}_");
        for (k, v) in m.stats.items() {
            if let (vu_sim::var::Key::S(k), vu_sim::var::Var::Int(i)) = (k, v) {
                if let Some(rest) = k.strip_prefix(&pre) {
                    let n = i - s0.iter().find(|(a, _)| **a == *k).map_or(0, |x| x.1);
                    if n > 0 {
                        causes.insert(rest.to_string(), n.into());
                    }
                }
            }
        }
        teams.push(serde_json::json!({"goals": m.score[t], "throws": st(m, &format!("throws{t}")), "turnovers": st(m, &format!("t_team{t}")),
            "completions": 0, "blocks": 0, "causes": causes}));
    }
    for (k, v) in m.pstats.items() {
        if let (vu_sim::var::Key::S(k), vu_sim::var::Var::Dict(e)) = (k, v) {
            let mut it = k.split('#');
            let t: usize = it.next().and_then(|x| x.parse().ok()).unwrap_or(0).min(1);
            let num: i64 = it.next().and_then(|x| x.parse().ok()).unwrap_or(0);
            let g = |s: &str| e.get(s, 0i64).i();
            players.push(serde_json::json!({"team": t, "number": num, "goals": g("goals"), "assists": g("assists"), "blocks": g("blocks"), "completions": g("completions")}));
            teams[t]["completions"] = (teams[t]["completions"].as_i64().unwrap_or(0) + g("completions")).into();
            teams[t]["blocks"] = (teams[t]["blocks"].as_i64().unwrap_or(0) + g("blocks")).into();
        }
    }
    for t in teams.iter_mut() {
        let pct = 100.0 * t["completions"].as_f64().unwrap_or(0.0) / t["throws"].as_f64().unwrap_or(0.0).max(1.0);
        t["comp_pct"] = pct.into();
    }
    let mut humans: Vec<serde_json::Value> = Vec::new();
    for t in 0..2i64 {
        if !m.is_human(t) {
            continue;
        }
        let mut sk: Vec<serde_json::Value> = Vec::new();
        if let vu_sim::var::Var::Dict(book) = m.game_skills.get(t, vu_sim::var::Var::Nil) {
            for (k, v) in book.items() {
                if let (vu_sim::var::Key::S(k), vu_sim::var::Var::Arr(a)) = (k, v) {
                    sk.push(serde_json::json!([k.to_string(), a.at(0).i(), a.at(1).i()]));
                }
            }
        }
        let score = m.game_score(t);
        humans.push(serde_json::json!({"team": t, "name": m.names[t as usize], "score": score, "skills": sk}));
        let rp = m.game_report(t);
        let _ = rp;
        ui.game_log.push(serde_json::json!({"mode": if m.pickup { "pickup" } else { "match" }, "team": m.names[t as usize], "score": score,
            "result": format!("{}-{}", m.score[t as usize], m.score[1 - t as usize]), "when": crate::ui::record_now()}));
        ui.session_games.push(format!("{} ({} {}-{}): {} of 100", menu::capitalize(if m.pickup { "pickup" } else { "match" }), m.names[t as usize], m.score[t as usize], m.score[1 - t as usize], score));
    }
    let aid_lines = crate::aids::report_lines();
    ui.session_games.extend(aid_lines.iter().cloned());
    let timeline = serde_json::json!([[m.clock, m.score[0], m.score[1]]]);
    let mut lg = serde_json::json!({"when": crate::ui::record_now(), "mode": if m.pickup { "pickup" } else { "match" }, "names": m.names, "score": m.score,
        "cols": [hex(crate::athlete::KITS[0].jersey), hex(crate::athlete::KITS[1].jersey)], "timeline": ui.timeline_json(timeline), "teams": teams, "players": players, "humans": humans});
    if !aid_lines.is_empty() {
        lg["aids"] = aid_lines.into();
    }
    if c.h.persist {
        let _ = std::fs::create_dir_all(&ui.dir);
        let _ = std::fs::write(ui.dir.join("last_game.json"), lg.to_string());
    }
    ui.last_game = Some(lg);
    ui.save_scores(c);
}

const BG: Color = Color::srgba(0.04, 0.07, 0.06, 0.96);
const INK: Color = Color::srgb(0.92, 0.95, 0.92);
const DIM: Color = Color::srgb(0.62, 0.7, 0.64);
const GRID: Color = Color::srgba(1.0, 1.0, 1.0, 0.12);

fn bar_col(d: &serde_json::Value, t: usize) -> Color {
    let h = d["cols"][t].as_str().unwrap_or(if t == 0 { "#eeeeee" } else { "#8c1a26" }).trim_start_matches('#').to_string();
    let p = |i: usize| u8::from_str_radix(h.get(i..i + 2).unwrap_or("80"), 16).unwrap_or(128) as f32 / 255.0;
    let (r, g, b) = (p(0), p(2), p(4));
    if r.max(g).max(b) < 0.3 {
        return rgb(0.42, 0.44, 0.5);
    }
    rgb(r, g, b)
}

fn good(f: f32) -> Color {
    let (a, b) = (Vec3::new(0.9, 0.35, 0.3), Vec3::new(0.35, 0.85, 0.45));
    let v = a.lerp(b, ((f - 0.4) / 0.5).clamp(0.0, 1.0));
    rgb(v.x, v.y, v.z)
}

const CAUSES: [(&str, &str); 11] = [("block", "Blocked"), ("drop", "Dropped"), ("dropped", "Dropped"), ("out", "Out of bounds"), ("on", "On the ground"),
    ("stall", "Stalled"), ("t_hand", "Hand block"), ("hand", "Hand block"), ("interception", "Intercepted"), ("cup", "Cup block"), ("callahan", "Callahan")];

pub fn draw_last_game(ui: &Ui, cv: &mut Canvas, kind: iq_pad::InputKind) {
    let back = iq_pad::hints::pick(kind, "any key: back", "any button: back");
    let design = Vec2::new(1600.0, 900.0);
    cv.rect(0.0, 0.0, cv.size.x, cv.size.y, BG);
    cv.fit_design(design);
    cv.rect(0.0, 0.0, design.x, design.y, BG);
    let Some(d) = &ui.last_game else {
        cv.fit(0.0, 430.0, "No game finished yet", Align::Center, design.x, 34.0, INK);
        cv.fit(0.0, 480.0, back, Align::Center, design.x, 16.0, DIM);
        return;
    };
    let names = [d["names"][0].as_str().unwrap_or(""), d["names"][1].as_str().unwrap_or("")];
    cv.fit(0.0, 62.0, &format!("{} {}  –  {} {}", names[0], d["score"][0], d["score"][1], names[1]), Align::Center, design.x, 40.0, INK);
    cv.fit(0.0, 92.0, &format!("{}  ·  {}", menu::capitalize(d["mode"].as_str().unwrap_or("")), d["when"].as_str().unwrap_or("").replace('T', " ")), Align::Center, design.x, 15.0, DIM);
    if let Some(tl) = d["timeline"].as_array() {
        let n = tl.len();
        if n > 0 {
            let w = (1200.0 / n as f32).min(60.0);
            let x0 = 200.0 + (1200.0 - w * n as f32) * 0.5;
            let mut prev = [0i64; 2];
            for (i, e) in tl.iter().enumerate() {
                let (a, b) = (e[1].as_i64().unwrap_or(0), e[2].as_i64().unwrap_or(0));
                let t = if a > prev[0] { 0 } else { 1 };
                prev = [a, b];
                cv.rect(x0 + i as f32 * w + 2.0, 112.0, w - 4.0, 22.0, bar_col(d, t));
                cv.fit(x0 + i as f32 * w + 2.0, 145.0, &format!("{a}-{b}"), Align::Center, w - 4.0, 10.0, DIM);
            }
        }
    }
    let panel = |cv: &mut Canvas, x: f32, y: f32, w: f32, h: f32, title: &str| {
        cv.rect(x, y, w, h, rgba(1.0, 1.0, 1.0, 0.04));
        cv.frame(x, y, w, h, rgba(1.0, 1.0, 1.0, 0.15), 1.0);
        cv.text(x + 14.0, y + 26.0, -1.0, title, 18.0, INK, Align::Left);
    };
    let legend = |cv: &mut Canvas, x: f32, y: f32| {
        for t in 0..2 {
            cv.rect(x + t as f32 * 130.0, y - 12.0, 14.0, 14.0, bar_col(d, t));
            cv.text(x + t as f32 * 130.0 + 20.0, y, -1.0, names[t], 14.0, INK, Align::Left);
        }
    };
    let pair_rows = |cv: &mut Canvas, r: (f32, f32, f32, f32), rows: &[(String, f64, f64, Option<f64>)], top: f32| {
        let (lw, bw) = (150.0, r.2 - 150.0 - 90.0);
        let rh = 46f32.min((r.3 - top - 14.0) / (rows.len().max(1) as f32));
        for (i, row) in rows.iter().enumerate() {
            let y = r.1 + top + i as f32 * rh;
            cv.text(r.0 + 14.0, y + rh * 0.5 + 6.0, -1.0, &row.0, 15.0, INK, Align::Left);
            let mx = row.3.unwrap_or(row.1.max(row.2).max(0.001)) as f32;
            for t in 0..2 {
                let v = if t == 0 { row.1 } else { row.2 } as f32;
                let by = y + 4.0 + t as f32 * (rh * 0.5 - 2.0);
                let bh = rh * 0.5 - 6.0;
                cv.rect(r.0 + lw, by, bw, bh, GRID);
                cv.rect(r.0 + lw, by, bw * (v / mx).clamp(0.0, 1.0), bh, bar_col(d, t));
                let shown = if row.3.is_some() { format!("{}%", v.round() as i64) } else { format!("{}", v.round() as i64) };
                cv.text(r.0 + lw + bw + 8.0, by + bh - 2.0, -1.0, &shown, 13.0, INK, Align::Left);
            }
        }
    };
    let tm = &d["teams"];
    let f = |t: usize, k: &str| tm[t][k].as_f64().unwrap_or(0.0);
    panel(cv, 40.0, 175.0, 740.0, 330.0, "The two teams");
    legend(cv, 780.0 - 260.0, 175.0 + 24.0);
    pair_rows(cv, (40.0, 175.0, 740.0, 330.0), &[
        ("Goals".into(), f(0, "goals"), f(1, "goals"), None), ("Throws".into(), f(0, "throws"), f(1, "throws"), None),
        ("Completed".into(), f(0, "comp_pct"), f(1, "comp_pct"), Some(100.0)), ("Turnovers".into(), f(0, "turnovers"), f(1, "turnovers"), None),
        ("Blocks".into(), f(0, "blocks"), f(1, "blocks"), None)], 44.0);
    panel(cv, 820.0, 175.0, 740.0, 330.0, "Turnovers, by how");
    legend(cv, 1560.0 - 260.0, 175.0 + 24.0);
    let mut causes: Vec<String> = Vec::new();
    for t in 0..2 {
        if let Some(o) = tm[t]["causes"].as_object() {
            for k in o.keys() {
                if !causes.contains(k) {
                    causes.push(k.clone());
                }
            }
        }
    }
    let mut rows: Vec<(String, f64, f64, Option<f64>)> = causes.iter().map(|k| {
        let name = CAUSES.iter().find(|(a, _)| a == k).map_or(k.clone(), |x| x.1.to_string());
        (name, tm[0]["causes"][k].as_f64().unwrap_or(0.0), tm[1]["causes"][k].as_f64().unwrap_or(0.0), None)
    }).collect();
    rows.sort_by(|a, b| (b.1 + b.2).partial_cmp(&(a.1 + a.2)).unwrap());
    if rows.is_empty() {
        cv.text(834.0, 255.0, -1.0, "None", 16.0, DIM, Align::Left);
    } else {
        rows.truncate(6);
        pair_rows(cv, (820.0, 175.0, 740.0, 330.0), &rows, 44.0);
    }
    panel(cv, 40.0, 535.0, 740.0, 335.0, "Players: goals, assists, blocks");
    let keys = [("goals", 1.0f32), ("assists", 0.65), ("blocks", 0.35)];
    for (i, (k, a)) in keys.iter().enumerate() {
        let (ax, ay) = (780.0 - 330.0 + i as f32 * 105.0, 535.0 + 24.0);
        cv.rect(ax, ay - 12.0, 14.0, 14.0, rgba(0.92, 0.95, 0.92, *a));
        cv.text(ax + 20.0, ay, -1.0, k, 13.0, INK, Align::Left);
    }
    let pl: Vec<&serde_json::Value> = d["players"].as_array().map(|a| a.iter().collect()).unwrap_or_default();
    let col_w = (740.0 - 40.0) * 0.5;
    let n = |e: &serde_json::Value, k: &str| e[k].as_i64().unwrap_or(0);
    for t in 0..2usize {
        let mut mine: Vec<&serde_json::Value> = pl.iter().copied().filter(|e| n(e, "team") == t as i64 && n(e, "goals") + n(e, "assists") + n(e, "blocks") > 0).collect();
        mine.sort_by_key(|e| -(n(e, "goals") * 3 + n(e, "assists") * 2 + n(e, "blocks")));
        let x = 40.0 + 14.0 + t as f32 * (col_w + 12.0);
        cv.text(x, 535.0 + 60.0, -1.0, names[t], 15.0, bar_col(d, t), Align::Left);
        let mx = mine.iter().map(|e| n(e, "goals") + n(e, "assists") + n(e, "blocks")).max().unwrap_or(1).max(1) as f32;
        let rh = 30f32.min((335.0 - 80.0) / (mine.len().max(1) as f32));
        for (i, e) in mine.iter().take(9).enumerate() {
            let y = 535.0 + 72.0 + i as f32 * rh;
            cv.text(x, y + rh - 8.0, -1.0, &format!("#{}", n(e, "number")), 13.0, INK, Align::Left);
            let mut bx = x + 44.0;
            let bw = col_w - 90.0;
            let c0 = bar_col(d, t).to_srgba();
            for (k, a) in keys.iter() {
                let v = n(e, k) as f32;
                if v <= 0.0 {
                    continue;
                }
                let w = bw * v / mx;
                cv.rect(bx, y + 3.0, w - 1.0, rh - 8.0, rgba(c0.red, c0.green, c0.blue, *a));
                bx += w;
            }
            cv.text(bx + 6.0, y + rh - 8.0, -1.0, &format!("{}/{}/{}", n(e, "goals"), n(e, "assists"), n(e, "blocks")), 12.0, DIM, Align::Left);
        }
        if mine.is_empty() {
            cv.text(x, 535.0 + 92.0, -1.0, "—", 14.0, DIM, Align::Left);
        }
    }
    panel(cv, 820.0, 535.0, 740.0, 335.0, "Your game");
    let hs: Vec<&serde_json::Value> = d["humans"].as_array().map(|a| a.iter().collect()).unwrap_or_default();
    if hs.is_empty() {
        cv.text(834.0, 615.0, -1.0, "Nobody played this one (the computer against itself)", 15.0, DIM, Align::Left);
    } else {
        let col_w = (740.0 - 40.0) / hs.len() as f32;
        for (i, h) in hs.iter().enumerate() {
            let x = 820.0 + 14.0 + i as f32 * (col_w + 12.0);
            let y = 535.0 + 58.0;
            cv.text(x, y, -1.0, h["name"].as_str().unwrap_or(""), 16.0, bar_col(d, n(h, "team") as usize), Align::Left);
            let sc = h["score"].as_f64().unwrap_or(0.0) as f32;
            cv.rect(x, y + 10.0, col_w - 70.0, 18.0, GRID);
            cv.rect(x, y + 10.0, (col_w - 70.0) * (sc / 100.0).clamp(0.0, 1.0), 18.0, good(sc / 100.0));
            cv.text(x + col_w - 64.0, y + 25.0, -1.0, &format!("{}", sc as i64), 18.0, INK, Align::Left);
            let mut sk: Vec<(String, f32, f32)> = h["skills"].as_array().map(|a| a.iter().map(|e| (e[0].as_str().unwrap_or("").to_string(), e[1].as_f64().unwrap_or(0.0) as f32, e[2].as_f64().unwrap_or(0.0) as f32)).collect()).unwrap_or_default();
            sk.sort_by(|a, b| (a.2 / a.1.max(1.0)).partial_cmp(&(b.2 / b.1.max(1.0))).unwrap());
            let rh = 26f32.min((335.0 - 110.0) / (sk.len().max(1) as f32));
            for (j, e) in sk.iter().take(9).enumerate() {
                let yy = y + 44.0 + j as f32 * rh;
                let share = e.2 / e.1.max(1.0);
                cv.fit(x, yy + rh - 8.0, &e.0, Align::Left, col_w * 0.42, 12.0, INK);
                let (bx, bw) = (x + col_w * 0.44, col_w * 0.4);
                cv.rect(bx, yy + 4.0, bw, rh - 9.0, GRID);
                cv.rect(bx, yy + 4.0, bw * share, rh - 9.0, good(share));
                cv.text(bx + bw + 6.0, yy + rh - 8.0, -1.0, &format!("{}/{}", e.2 as i64, e.1 as i64), 11.0, DIM, Align::Left);
            }
        }
    }
    let aids: Vec<String> = d["aids"].as_array().map(|a| a.iter().filter_map(|l| l.as_str()).filter(|l| !l.contains(" had ") && !l.contains("did not tell")).map(|l| l.trim_start_matches("Aids: ").to_string()).collect()).unwrap_or_default();
    if !aids.is_empty() {
        cv.fit(0.0, 876.0, &format!("Aids: {}", aids.join("   ·   ")), Align::Center, design.x, 13.0, INK);
    }
    cv.fit(0.0, 892.0, back, Align::Center, design.x, 13.0, DIM);
}

pub fn open_analysis(ui: &mut Ui, c: &mut Ctx) -> bool {
    let t = c.h.pad.team_of(&c.sim.m);
    let m = &mut c.sim.m;
    if ui.watch.is_some() || t < 0 || m.phase == Phase::OVER || (!m.practice.is_empty() && !m.pickup) {
        ui.menu.note = "Analysis: in a match or pickup, during play".into();
        if !ui.menu.visible {
            ui.say("Analysis: in a match or pickup, during play");
        }
        return false;
    }
    c.h.pad.paused = c.h.pause_throw;
    ui.analysis = Some(Analysis::open(m, t));
    true
}

pub(crate) fn close_analysis(ui: &mut Ui, c: &mut Ctx) {
    ui.analysis = None;
    c.h.pad.paused = ui.menu.visible;
}

pub fn analysis_input(ui: &mut Ui, c: &mut Ctx, ev: MenuEv) {
    let (b, k, shift, alt) = match ev {
        MenuEv::Btn { index, .. } => (index, -1, false, false),
        MenuEv::Key { code, shift, alt, .. } => (-1, code, shift, alt),
        _ => return,
    };
    if (alt && k == super::ai::KEY_A) || b == jb::DPAD_RIGHT {
        super::ai::toggle(ui);
        return;
    }
    if (b == jb::B || k == KEY_ESCAPE) && super::ai::cancel(ui) {
        return;
    }
    let Some(a) = ui.analysis.as_mut() else { return };
    let fk = c.h.fkeys;
    if b == jb::DPAD_UP || k == KEY_UP {
        a.mv(-1);
    } else if b == jb::DPAD_DOWN || k == KEY_DOWN {
        a.mv(1);
    } else if b == jb::RIGHT_SHOULDER || k == KEY_TAB || k == KEY_RIGHT {
        a.cycle(if k == KEY_TAB && shift { -1 } else { 1 });
    } else if b == jb::LEFT_SHOULDER || k == KEY_LEFT {
        a.cycle(-1);
    } else if b == jb::A || [KEY_ENTER, KEY_KP_ENTER, KEY_SPACE, KEY_F4].contains(&k) || (fk && k == KEY_KP_4) {
        hint_take(ui, c);
    } else if b == jb::X || k == KEY_P {
        let id = a.chosen();
        if !id.is_empty() {
            practice_from_match(ui, c, &id);
        }
    } else if b == jb::B || b == jb::START || k == KEY_ESCAPE {
        close_analysis(ui, c);
    }
}

pub struct Parked {
    m: vu_sim::match_::Match,
    cam: usize,
    rec: bool,
}

fn match_line(m: &vu_sim::match_::Match) -> String {
    format!("score={:?} clock={:.3} phase={:?} holder={:?} offence={} pickup={} two={}", m.score, m.clock, m.phase, m.holder, m.offence, m.pickup, m.two_players())
}

fn practice_from_match(ui: &mut Ui, c: &mut Ctx, id: &str) {
    ui.analysis = None;
    ui.menu.visible = false;
    c.h.pad.paused = false;
    let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.subsec_nanos() as i64).unwrap_or(1);
    let mut fresh = vu_sim::match_::Match::new(seed, 0);
    fresh.async_ai = false;
    crate::input::setup_match(&mut fresh);
    let mut old = c.sim.swap_match(fresh);
    old.finish_tasks();
    if std::env::var("VU_UI_LOG").is_ok() {
        eprintln!("[ui] parked: {}", match_line(&old));
    }
    ui.parked = Some(Parked { m: old, cam: c.cam.mode, rec: ui.rec.on });
    ui.rec.on = false;
    if ui.scene_pickup {
        ui.want_scene = Some(false);
    }
    ui.menu.extra_main = vec![("resume_match".into(), "Back to your match (it waits where you left it)".into())];
    menu::choose(ui, c, id);
    ui.say("Practice from your match: the menu's first line takes you back to it");
}

pub fn resume_parked(ui: &mut Ui, c: &mut Ctx) {
    let Some(p) = ui.parked.take() else { return };
    c.sim.m.finish_tasks();
    let _ = c.sim.swap_match(p.m);
    if std::env::var("VU_UI_LOG").is_ok() {
        eprintln!("[ui] resumed: {}", match_line(&c.sim.m));
    }
    c.cam.mode = p.cam;
    ui.rec.on = p.rec;
    ui.want_scene = Some(c.sim.m.pickup);
    c.h.pad.clear_held();
    ui.menu.extra_main.clear();
    ui.menu.show_main();
    ui.menu.visible = false;
    open_analysis(ui, c);
    c.h.pad.paused = true;
}

fn hint_take(ui: &mut Ui, c: &mut Ctx) {
    let Some(a) = ui.analysis.as_ref() else { return };
    let num = a.picked_number();
    let t = a.info.team;
    close_analysis(ui, c);
    if num < 0 || t < 0 {
        return;
    }
    let m = &mut c.sim.m;
    let p = m.teams[t as usize].iter().copied().find(|&q| m.pl[q].number == num && !m.pl[q].benched);
    let Some(p) = p else { return };
    if m.own_on() {
        ui.say(&format!("Your own player all game (the setting): #{num}'s move is a hint"));
        return;
    }
    if m.offence == t {
        m.chosen.set(t, if m.holder == Some(p) { vu_sim::var::Var::Nil } else { vu_sim::var::Var::P(p) });
        ui.say(&format!("You: #{}{}", num, if m.holder == Some(p) { " (she has the disc)" } else { ", yours to run" }));
    } else {
        m.switch_to(Some(p));
        ui.say(&format!("You: #{num} on defence"));
    }
}

const OPEN: Color = Color::srgb(0.3, 0.95, 0.4);
const TIGHT: Color = Color::srgb(1.0, 0.78, 0.25);
const COVERED: Color = Color::srgb(0.95, 0.35, 0.3);
const MINE: Color = Color::srgb(0.35, 0.6, 1.0);
const THEIRS: Color = Color::srgb(0.95, 0.4, 0.35);

pub fn wrapped(cv: &mut Canvas, text: &str, x: f32, y0: f32, w: f32, fs: f32, col: Color) -> f32 {
    let mut line = String::new();
    let mut y = y0;
    for word in text.split(' ') {
        let t = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
        if measure(&t, fs) > w && !line.is_empty() {
            cv.fit(x, y, &line, Align::Left, w, fs, col);
            y += fs + 6.0;
            line = word.to_string();
        } else {
            line = t;
        }
    }
    if !line.is_empty() {
        cv.fit(x, y, &line, Align::Left, w, fs, col);
        y += fs + 6.0;
    }
    y
}

pub fn ask_rect(size: Vec2) -> (f32, f32, f32, f32) {
    (size.x - 28.0 - 420.0, 30.0, 420.0, 30.0)
}

pub fn draw_analysis(ui: &Ui, cv: &mut Canvas, kind: iq_pad::InputKind) {
    let Some(a) = &ui.analysis else { return };
    let i = &a.info;
    let size = cv.size;
    cv.rect(0.0, 0.0, size.x, size.y, rgb(0.02, 0.05, 0.04));
    let pad = 28.0;
    let (len, wid, ez) = (vu_sim::field::LENGTH as f32, vu_sim::field::WIDTH as f32, vu_sim::field::ENDZONE as f32);
    let mut fw = size.x * 0.74 - pad * 1.5;
    let mut fh = fw * wid / len;
    let mut fo = Vec2::new(pad, 96.0);
    let room_h = size.y - fo.y - 96.0;
    if fh > room_h {
        fh = room_h;
        fw = fh * len / wid;
    }
    cv.text(pad, 52.0, -1.0, "HINT: THIS MOMENT", 30.0, Color::WHITE, Align::Left);
    let (ax, ay, aw, ah) = ask_rect(size);
    cv.fit(ax, ay + ah - 8.0, &super::ai::hint(kind), Align::Right, aw, 16.0, rgb(0.6, 1.0, 0.6));
    let side = if i.on_offence { "on offence" } else { "on defence" };
    let wind = if i.wind.is_empty() { String::new() } else { format!(" · wind: {}", i.wind) };
    let stall = if i.stall > 0 { format!(" · stall {}", i.stall) } else { String::new() };
    let head = format!("{} {} - {} {} · you are {}{}{}", i.names[0], i.score[0], i.score[1], i.names[1], side, stall, wind);
    let y = wrapped(cv, &head, pad, 80.0, size.x - 2.0 * pad, 18.0, rgb(1.0, 0.9, 0.55));
    fo.y += y - 80.0 - 24.0;
    let flip = i.dir < 0.0;
    let to = |x: f32, z: f32| -> Vec2 {
        let u = (if flip { -x } else { x }) / len + 0.5;
        let v = z / wid + 0.5;
        fo + Vec2::new(u * fw, v * fh)
    };
    cv.rect(fo.x, fo.y, fw, fh, rgb(0.18, 0.42, 0.22));
    let ezw = fw * ez / len;
    cv.rect(fo.x, fo.y, ezw, fh, rgb(0.16, 0.36, 0.2));
    cv.rect(fo.x + fw - ezw, fo.y, ezw, fh, rgb(0.22, 0.5, 0.26));
    cv.frame(fo.x, fo.y, fw, fh, Color::WHITE, 2.0);
    cv.line(fo + Vec2::new(ezw, 0.0), fo + Vec2::new(ezw, fh), Color::WHITE, 2.0);
    cv.line(fo + Vec2::new(fw - ezw, 0.0), fo + Vec2::new(fw - ezw, fh), Color::WHITE, 2.0);
    cv.text(fo.x + fw - 160.0, fo.y - 8.0, 160.0, "your attack →", 14.0, rgb(0.8, 1.0, 0.8), Align::Right);
    let mine = i.team;
    let kind_col = |k: &str| match k { "open" => OPEN, "tight" => TIGHT, _ => COVERED };
    if let Some(h) = i.holder_at {
        for p in i.players.iter().filter(|p| p.team == i.holder_team && !p.holder) {
            if let Some(op) = i.options.iter().find(|o| o.number == p.number) {
                let col = kind_col(&op.kind).to_srgba();
                let col = rgba(col.red, col.green, col.blue, if op.kind == "open" { 0.85 } else { 0.55 });
                cv.line(to(h.x, h.y), to(p.x, p.z), col, if op.kind == "open" { 3.0 } else { 2.0 });
            }
        }
    }
    for p in i.players.iter().filter(|p| p.team != i.holder_team && p.role != "mark") {
        let g = Vec2::new(p.gaze.x * if flip { -1.0 } else { 1.0 }, p.gaze.y);
        if g.length() < 0.1 {
            continue;
        }
        let p0 = to(p.x, p.z);
        let k = fw / len * 6.0;
        let a0 = g.y.atan2(g.x);
        let dirv = |ang: f32| Vec2::new(ang.cos(), ang.sin());
        let wc = if p.sees { rgba(1.0, 1.0, 1.0, 0.22) } else { rgba(1.0, 0.3, 0.3, 0.3) };
        cv.polygon(&[p0, p0 + dirv(a0 - 0.6) * k, p0 + dirv(a0) * k * 1.1, p0 + dirv(a0 + 0.6) * k], wc);
    }
    for p in &i.players {
        let at = to(p.x, p.z);
        let col = if p.team == mine { MINE } else { THEIRS };
        let r = 11.0;
        cv.disc(at, r, col);
        if p.holder {
            cv.ring(at, r + 5.0, rgb(1.0, 0.9, 0.3), 3.0);
            cv.disc(at + Vec2::new(r * 0.9, -r * 0.9), 5.0, Color::WHITE);
        }
        cv.text(at.x - 12.0, at.y + 5.0, 24.0, &format!("{}", p.number), 12.0, Color::WHITE, Align::Center);
    }
    let good = a.good();
    for (n, m) in good.iter().enumerate() {
        if let Some(p) = i.players.iter().find(|p| p.team == mine && p.number == m.number) {
            let at = to(p.x, p.z);
            let lit = n == a.pick;
            cv.ring(at, if lit { 20.0 } else { 16.0 }, if lit { rgb(1.0, 0.9, 0.3) } else { rgba(0.4, 1.0, 0.5, 0.8) }, if lit { 4.0 } else { 2.0 });
            if lit {
                let tw = (measure(&m.text, 16.0) + 20.0).min(420.0);
                let bx = Vec2::new((at.x + 26.0).clamp(fo.x, fo.x + fw - tw), (at.y - 34.0).clamp(fo.y, fo.y + fh - 30.0));
                cv.rect(bx.x, bx.y, tw, 28.0, rgba(0.05, 0.05, 0.05, 0.85));
                cv.frame(bx.x, bx.y, tw, 28.0, rgb(1.0, 0.9, 0.3), 1.5);
                cv.fit(bx.x + 10.0, bx.y + 20.0, &format!("#{}: {}", m.number, m.text), Align::Left, tw - 14.0, 16.0, Color::WHITE);
            }
        }
    }
    cv.fit(pad, fo.y + fh + 30.0, &analysis_keys(kind), Align::Left, fw, 15.0, rgb(0.85, 0.95, 0.85));
    let mut x = pad;
    let ky = fo.y + fh + 60.0;
    for (col, name) in [(MINE, "your team"), (THEIRS, "the other team"), (OPEN, "open lane"), (TIGHT, "tight"), (COVERED, "covered"), (rgb(1.0, 0.45, 0.45), "wedge: where a defender looks (red: lost her player)")] {
        cv.disc(Vec2::new(x + 8.0, ky - 5.0), 7.0, col);
        cv.text(x + 20.0, ky, -1.0, name, 15.0, rgb(0.85, 0.9, 0.85), Align::Left);
        x += 30.0 + measure(name, 15.0) + 16.0;
    }
    let mut y = ky + 36.0;
    let force = if i.defence == "person" { format!(", forcing {}", i.force) } else { String::new() };
    y = wrapped(cv, &format!("Offence: {} stack. Defence: {}{}.", i.play, i.defence, force), pad, y, size.x * 0.55, 17.0, rgb(0.9, 0.95, 0.9)) + 3.0;
    if let Some(g) = i.to_goal {
        y = wrapped(cv, &format!("The disc is {} m from the goal line it attacks, {} m from the nearer sideline.", g.max(0.0) as i64, i.sideline as i64), pad, y, size.x * 0.55, 17.0, rgb(0.9, 0.95, 0.9)) + 3.0;
    }
    if !i.options.is_empty() {
        y += 8.0;
        let whose = if i.on_offence { "YOUR THROWER'S OPTIONS" } else { "THEIR THROWER'S OPTIONS (THE DANGER)" };
        cv.text(pad, y, -1.0, whose, 17.0, rgb(0.6, 1.0, 0.6), Align::Left);
        y += 26.0;
        for op in i.options.iter().take(4) {
            let txt = format!("#{}: {}, {}{} m {}, {:.0} m from a defender{}", op.number, op.kind, if op.gain >= 0 { "+" } else { "" }, op.gain,
                if op.gain >= 0 { "upfield" } else { "(back)" }, op.sep, if op.brk { ", a break" } else { "" });
            y = wrapped(cv, &txt, pad + 10.0, y, size.x * 0.54, 16.0, kind_col(&op.kind)) + 2.0;
        }
    }
    let tx = fo.x + fw + pad;
    let w = size.x - fw - 3.0 * pad;
    let mut y = 110.0;
    cv.text(tx, y, -1.0, "YOUR PLAYERS' MOVES", 20.0, rgb(0.6, 1.0, 0.6), Align::Left);
    y += 30.0;
    for (n, m) in good.iter().take(6).enumerate() {
        y = wrapped(cv, &format!("#{} {}", m.number, m.text), tx, y, w, 15.0, if n == a.pick { rgb(1.0, 0.9, 0.3) } else { rgb(0.85, 0.92, 0.85) }) + 4.0;
    }
    y += 14.0;
    if let Some(p) = &a.ai {
        cv.text(tx, y, -1.0, "THE AI COACH ON THIS MOMENT", 18.0, rgb(0.6, 1.0, 0.6), Align::Left);
        y += 30.0;
        for line in super::ai::lines(p, kind) {
            y = wrapped(cv, &line, tx, y, w, 14.0, rgb(0.92, 0.95, 0.92)) + 3.0;
            if y > size.y - 260.0 {
                break;
            }
        }
    } else {
        cv.text(tx, y, -1.0, "WHAT GOOD TEAMS DO HERE", 18.0, rgb(0.6, 1.0, 0.6), Align::Left);
        y += 30.0;
        for (h, t) in &i.ideas {
            y = wrapped(cv, h, tx, y, w, 18.0, rgb(1.0, 0.9, 0.55));
            y = wrapped(cv, t, tx + 10.0, y, w - 10.0, 15.0, rgb(0.88, 0.92, 0.88)) + 12.0;
            if y > size.y - 260.0 {
                break;
            }
        }
    }
    y = (y + 10.0).max(size.y - 250.0);
    cv.text(tx, y, -1.0, "PRACTISE THIS (your match waits)", 20.0, rgb(0.6, 1.0, 0.6), Align::Left);
    y += 14.0;
    for (k, d) in i.drills.iter().enumerate() {
        let ry = y + 10.0 + k as f32 * 40.0;
        if k == a.selected {
            cv.rect(tx - 6.0, ry, w, 34.0, rgba(0.3, 0.9, 0.4, 0.35));
        }
        cv.fit(tx + 6.0, ry + 24.0, &d.1, Align::Left, w - 12.0, 18.0, if k == a.selected { Color::WHITE } else { rgb(0.85, 0.85, 0.85) });
    }
    cv.fit(tx, size.y - 8.0, &analysis_drill_keys(kind), Align::Left, w, 14.0, rgb(0.75, 0.8, 0.75));
}

pub fn analysis_keys(kind: iq_pad::InputKind) -> String {
    use iq_pad::hints::{self, act, Ctl};
    let rows = [
        (Ctl::new("Tab", "LB / RB"), "the next player"),
        (act::CONFIRM, "take her"),
        (act::BACK, "back as you were"),
        (Ctl::new("Up / Down, P", "D-pad up/down, X"), "practise"),
    ];
    hints::legend_sep(kind, &rows, ": ", "   ")
}

pub fn analysis_drill_keys(kind: iq_pad::InputKind) -> String {
    use iq_pad::hints::{self, act, Ctl};
    hints::legend_sep(kind, &[(act::UP_DOWN, "choose"), (Ctl::new("P", "X"), "practise it")], ": ", "   ")
}

const HELP_CAMERA: &str = if crate::pad::CAMERA_ON_L3 { "L3 (tap)" } else { "Guide" };
const HELP_EYES: &str = if crate::pad::CAMERA_ON_L3 { "right stick (R3 held a second: recentre the head tracker)" } else { "right stick (both sticks in: recentre the head tracker)" };
const _: () = assert!(crate::pad::RECENTRE.pad.is_some());
const HELP_SWITCH: &str = crate::pad::pad_words(crate::pad::LOOK_SWITCH);

pub(crate) const HELP_ROWS: [(&str, &str, &str); 18] = [
    ("Move", "left stick", "W A S D"), ("Aim: move the target anywhere", "left stick (with the disc; further: faster)", "the mouse"), ("Snap the aim to a team-mate", "right stick (with the disc)", "right click"), ("Throw (dump: to a target behind you)", "D-pad: backhand, forehand, hammer, dump", "arrows, number pad; 1-8 at the target"),
    ("Low / high release", "X / Y held", "2 / 8"), ("Bend: hyzer / anhyzer", "LB / RB held", "4 / 6"), ("Trigger throws", "LT / RT", "7 / 9"),
    ("Fake (that throw · pivot fake)", "A held + D-pad · A alone (X held: low)", "Shift + arrow · 5 (2 on: low)"), ("Calls menu", "B", "V"), ("Switch player", "RB (defence)", "Tab"), ("Camera; the last view is your own eyes", HELP_CAMERA, "C"),
    ("Your own eyes: look round", HELP_EYES, "the mouse (Home: recentre the head tracker)"), ("Your own eyes, offence: the left stick (the mouse) your head or the aim", HELP_SWITCH, "."), ("Instant replay", "R3", "R"), ("Analysis: this moment", "Y", "menu"), ("Menu", "Start", "Esc"), ("Speed: 100, 75, 50, 25 %", "-", "-"),
    ("Your defender: a window of its own", "menu", "F4"),
];

pub const HELP_TITLE: &str = "ALL THE COMMANDS: THE GAMEPAD AND THE KEYBOARD COMPARED";

pub fn help_sub(kind: iq_pad::InputKind) -> String {
    format!("your controls: the {} column", if kind.is_pad() { "Gamepad" } else { "Keyboard" })
}

pub fn draw_help(ui: &Ui, c: &Ctx, cv: &mut Canvas) {
    let _ = ui;
    let size = cv.size;
    cv.rect(0.0, 0.0, size.x, size.y, rgba(0.03, 0.06, 0.08, 0.97));
    cv.fit(0.0, 70.0, HELP_TITLE, Align::Center, size.x, 36.0, Color::WHITE);
    cv.fit(0.0, 100.0, &help_sub(c.h.hint_kind()), Align::Center, size.x, 16.0, rgb(0.8, 0.9, 0.8));
    let (x0, w) = (size.x * 0.5 - 520.0, 1040.0);
    cv.text(x0 + 10.0, 150.0, -1.0, "What", 18.0, rgb(1.0, 0.9, 0.5), Align::Left);
    cv.text(x0 + 330.0, 150.0, -1.0, "Gamepad", 18.0, rgb(1.0, 0.9, 0.5), Align::Left);
    cv.text(x0 + 780.0, 150.0, -1.0, "Keyboard", 18.0, rgb(1.0, 0.9, 0.5), Align::Left);
    for (i, (a, b, k)) in HELP_ROWS.iter().enumerate() {
        let y = 190.0 + i as f32 * 36.0;
        if i % 2 == 1 {
            cv.rect(x0, y - 23.0, w, 34.0, rgba(1.0, 1.0, 1.0, 0.05));
        }
        cv.fit(x0 + 10.0, y, a, Align::Left, 310.0, 19.0, Color::WHITE);
        cv.fit(x0 + 330.0, y, b, Align::Left, 440.0, 17.0, rgb(0.85, 0.92, 0.85));
        cv.fit(x0 + 780.0, y, k, Align::Left, 250.0, 17.0, rgb(0.9, 0.95, 0.6));
    }
    cv.fit(0.0, size.y - 56.0, &format!("{}.  (Settings)", crate::variety::HELP_LINE), Align::Center, size.x, 15.0, rgb(1.0, 0.86, 0.35));
    cv.fit(0.0, size.y - 30.0, "any key or button: back to the menu", Align::Center, size.x, 15.0, rgb(0.75, 0.8, 0.75));
}

pub fn draw_overlays(ui: &mut Ui, c: &mut Ctx, cv: &mut Canvas) -> bool {
    let mut any = false;
    let (w, h) = (cv.size.x, cv.size.y);
    if let Some(wt) = &ui.watch {
        cv.rect(0.0, h - 44.0, w, 44.0, rgba(0.0, 0.0, 0.0, 0.6));
        cv.fit(0.0, h - 16.0, &wt.note, Align::Center, w, 18.0, Color::WHITE);
        any = true;
    }
    if ui.replay.playing || ui.replay.trans {
        super::record::draw_replay(ui, cv, c.h.hint_kind());
        any = true;
    }
    if ui.dialog_up && !ui.replay.playing && !ui.replay.trans {
        draw_dialog(ui, c, cv);
        any = true;
    }
    any
}

const DLG: [&str; 6] = ["replay", "next", "advance", "speed", "wind", "side"];

pub fn dialog_rows(ui: &Ui, c: &mut Ctx) -> Vec<(String, String, bool)> {
    let m = &mut c.sim.m;
    let can_replay = !m.pr_wait_start && ui.replay.can_start(m, false);
    let pair = m.pr_pair();
    let i = m.session_index();
    let mut nxt = String::new();
    let n = vu_sim::match_::consts::SESSIONS.len() as i64;
    if i >= 0 && i < n - 1 {
        let (name, lvl) = vu_sim::match_::consts::SESSIONS[(i + 1) as usize];
        nxt = m.session_title_(&if name == "throw" { format!("throw {lvl}") } else { name.to_string() });
    } else if m.ttb {
        nxt = m.session_title_("throw 1");
    }
    let wins = (m.pr_score.get("hits", 0i64).f() as i64).min(vu_sim::match_::consts::LEVEL_UP);
    vec![
        ("Instant replay".into(), if can_replay { String::new() } else { "(after a play)".into() }, can_replay),
        ("Next play".into(), String::new(), true),
        ("Next practice".into(), format!("{}{}", nxt, if m.level_next { "  (earned)".to_string() } else { format!("  ({} of 3 wins)", wins) }), !nxt.is_empty()),
        (format!("Speed ({})", m.speed_side()), format!("{}%", (m.speed_now() * 100.0).round() as i64), true),
        ("Wind".into(), m.pr_wind_kind.clone(), true),
        ("Offence / defence".into(), format!("{}{}", m.pr_side().to_uppercase(), if pair.is_empty() { "  (this drill has one side)" } else { "" }), !pair.is_empty()),
    ]
}

impl Ui {
    pub fn dialog_place(&mut self, c: &Ctx) {
        let m = &c.sim.m;
        self.dlg_place = (m.ttb, m.pr_wait_start && crate::practice_card::card_for(&m.practice).is_some());
    }

    pub fn dialog_tick(&mut self, c: &mut Ctx) {
        let m = &mut c.sim.m;
        let up = m.pr_dialog_on() && !c.h.pick.on && crate::netplay::not_joiner() && !c.h.pad.paused && !self.menu.visible && !self.replay.playing && !self.replay.trans && self.watch.is_none() && self.intro.is_none();
        if up && !self.dialog_up {
            self.dlg_sel = 1;
            self.dlg_page = crate::env_i64("VU_CARD_PAGE", 0).clamp(0, crate::practice_card::PAGES as i64 - 1) as usize;
        }
        self.dialog_place(c);
        self.dialog_up = up;
        c.h.dialog_up = up;
    }
}

pub fn dialog_input(ui: &mut Ui, c: &mut Ctx, ev: MenuEv) {
    let (b, k) = match ev {
        MenuEv::Btn { index, .. } => (index, -1),
        MenuEv::Key { code, .. } => (-1, code),
        _ => return,
    };
    let rows = dialog_rows(ui, c);
    if b == jb::DPAD_UP || k == KEY_UP || b == jb::DPAD_DOWN || k == KEY_DOWN {
        let step: i64 = if b == jb::DPAD_UP || k == KEY_UP { -1 } else { 1 };
        for _ in 0..DLG.len() {
            ui.dlg_sel = (ui.dlg_sel as i64 + step).rem_euclid(DLG.len() as i64) as usize;
            if rows[ui.dlg_sel].2 {
                break;
            }
        }
        return;
    }
    if k == KEY_TAB || b == jb::LEFT_SHOULDER || b == jb::RIGHT_SHOULDER {
        if c.sim.m.pr_wait_start && crate::practice_card::card_for(&c.sim.m.practice).is_some() {
            ui.dlg_page = (ui.dlg_page + 1) % crate::practice_card::PAGES;
        }
        return;
    }
    if k == KEY_R {
        if ui.replay.can_start(&c.sim.m, false) && !c.sim.m.pr_wait_start {
            ui.replay.wait = true;
        }
        return;
    }
    let left = b == jb::DPAD_LEFT || k == KEY_LEFT;
    let right = b == jb::DPAD_RIGHT || k == KEY_RIGHT;
    let act = b == jb::A || [KEY_ENTER, KEY_KP_ENTER, KEY_SPACE].contains(&k);
    if !(left || right || act) {
        return;
    }
    let step2: i64 = if left { -1 } else { 1 };
    match DLG[ui.dlg_sel] {
        "replay" => {
            if act && rows[0].2 {
                ui.replay.wait = true;
            }
        }
        "next" => {
            if act {
                ui.replay.wait = false;
                c.sim.m.pr_next();
            }
        }
        "advance" => {
            if act && rows[2].2 {
                ui.replay.wait = false;
                c.sim.m.pr_advance();
                ui.dlg_sel = 1;
            }
        }
        "speed" => {
            let sp = [0.25, 0.5, 0.75, 1.0];
            let cur = c.sim.m.speed_now();
            let at = sp.iter().position(|s| (*s - (cur * 4.0).round() / 4.0).abs() < 1e-9).map_or(3, |p| p as i64);
            c.sim.m.set_speed_now(sp[(at + step2).rem_euclid(4) as usize]);
            ui.save_settings(c);
        }
        "wind" => {
            let w = vu_sim::match_::consts::PR_WINDS.iter().position(|x| *x == c.sim.m.pr_wind_kind).unwrap_or(0) as i64;
            c.sim.m.pr_wind_kind = vu_sim::match_::consts::PR_WINDS[(w + step2).rem_euclid(4) as usize].to_string();
            c.sim.m.pr_wind_roll_();
            ui.save_settings(c);
        }
        "side" => {
            let pr = c.sim.m.pr_pair();
            if !pr.is_empty() {
                c.sim.m.start_practice(&pr, 1);
                ui.dlg_sel = 1;
            }
        }
        _ => {}
    }
}

pub fn dialog_rows_top(card: bool) -> f32 {
    if card { 98.0 } else { 134.0 }
}

pub fn dialog_geo(size: Vec2, ttb: bool, pr_wait_start: bool, rows: usize) -> (Vec2, f32, f32, f32) {
    let w = 560.0;
    let rh = 34.0;
    let h = 148.0 - (134.0 - dialog_rows_top(pr_wait_start)) + rows as f32 * rh + 40.0;
    let mut o = Vec2::new(size.x * 0.5 - w * 0.5, size.y * 0.16);
    if ttb {
        o.x = 30.0;
    }
    if pr_wait_start {
        o.x = 30.0;
    }
    (o, w, rh, h)
}

pub fn dialog_rects(size: Vec2, ttb: bool, pr_wait_start: bool, has_card: bool) -> Vec<(f32, f32, f32, f32)> {
    let (o, w, rh, _) = dialog_geo(size, ttb, pr_wait_start && has_card, DLG.len());
    let top = dialog_rows_top(pr_wait_start && has_card);
    (0..DLG.len()).map(|i| (o.x + 20.0, o.y + top + i as f32 * rh, w - 40.0, rh - 4.0)).collect()
}

pub fn dialog_click(ui: &mut Ui, c: &mut Ctx, i: usize) {
    if i >= DLG.len() {
        return;
    }
    ui.dlg_sel = i;
    let index = if i == 3 || i == 4 { jb::DPAD_RIGHT } else { jb::A };
    dialog_input(ui, c, MenuEv::Btn { dev: 0, index });
}

fn draw_dialog(ui: &Ui, c: &mut Ctx, cv: &mut Canvas) {
    let rows = dialog_rows(ui, c);
    let has_card = c.sim.m.pr_wait_start && crate::practice_card::card_for(&c.sim.m.practice).is_some();
    let (o, w, rh, h) = dialog_geo(cv.size, c.sim.m.ttb, has_card, rows.len());
    if c.sim.m.pr_wait_start {
        if let Some(pc) = crate::practice_card::card_for(&c.sim.m.practice) {
            let cx = o.x + w + 20.0;
            let keyboard = c.h.hint_kind().has_keyboard();
            crate::practice_card::draw_ui(cv, cx, 20.0, (cv.size.x - cx - 30.0).max(300.0), cv.size.y - 40.0, pc, keyboard, ui.dlg_page);
        }
    }
    cv.rect(o.x, o.y, w, h, rgba(0.04, 0.08, 0.06, 0.9));
    cv.frame(o.x, o.y, w, h, rgba(0.4, 1.0, 0.5, 0.8), 2.0);
    let name = c.sim.m.session_name();
    cv.fit(o.x, o.y + 34.0, &name, Align::Center, w, 20.0, rgb(1.0, 0.9, 0.5));
    let n = c.sim.m.pr_points.len();
    let line = if n > 0 { format!("This session: {} of 100 over {} play{}", c.sim.m.session_score(), n, if n == 1 { "" } else { "s" }) } else { "This session: not scored yet".into() };
    let extra = if c.sim.m.ttb { String::new() } else { format!("   ·   a win scores {} now", (100.0 * c.sim.m.pr_difficulty()).round() as i64) };
    cv.fit(o.x, o.y + 62.0, &format!("{line}{extra}"), Align::Center, w, 15.0, rgb(0.85, 0.95, 0.85));
    let intro = if has_card { String::new() } else { c.sim.m.pr_intro.clone() };
    if !intro.is_empty() {
        wrapped_c(cv, &intro, o.x + 20.0, o.y + 90.0, w - 40.0, 14.0, rgb(0.8, 0.85, 0.8));
    }
    for (i, r) in rows.iter().enumerate() {
        let y = o.y + dialog_rows_top(has_card) + i as f32 * rh;
        if i == ui.dlg_sel {
            cv.rect(o.x + 20.0, y, w - 40.0, rh - 4.0, rgba(0.3, 0.9, 0.4, 0.35));
        }
        let off = rgb(0.5, 0.52, 0.55);
        let ink = if r.2 { if i == ui.dlg_sel { Color::WHITE } else { rgb(0.88, 0.88, 0.88) } } else { off };
        cv.fit(o.x + 36.0, y + rh * 0.66, &r.0, Align::Left, w * 0.45, 19.0, ink);
        let mut val = r.1.clone();
        if i >= 3 && r.2 {
            val = format!("◀  {}  ▶", val.to_uppercase());
        }
        cv.fit(o.x + w * 0.42, y + rh * 0.66, &val, Align::Right, w * 0.58 - 36.0, 17.0, if r.2 { rgb(0.9, 0.95, 0.6) } else { off });
    }
    cv.fit(o.x, o.y + h - 16.0, &crate::play_hud::dialog_foot(c.h.hint_kind()), Align::Center, w, 14.0, rgb(0.75, 0.8, 0.75));
}

fn wrapped_c(cv: &mut Canvas, text: &str, x: f32, y0: f32, w: f32, fs: f32, col: Color) {
    let mut line = String::new();
    let mut y = y0;
    let mut n = 0;
    for word in text.split(' ') {
        let t = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
        if measure(&t, fs) > w && !line.is_empty() && n < 1 {
            cv.fit(x, y, &line, Align::Center, w, fs, col);
            y += fs + 4.0;
            n += 1;
            line = word.to_string();
        } else {
            line = t;
        }
    }
    cv.fit(x, y, &line, Align::Center, w, fs, col);
}
