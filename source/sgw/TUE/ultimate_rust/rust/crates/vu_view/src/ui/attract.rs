// SPDX-License-Identifier: MPL-2.0

use super::*;

#[derive(Clone, Debug)]
pub struct Attract {
    human_team: i64,
    human_team2: i64,
    huddles: bool,
}

const OVER_HOLD: f64 = 6.0;

pub fn begin(ui: &mut Ui, c: &mut Ctx) {
    if ui.attract.is_some() {
        return;
    }
    let m = &mut c.sim.m;
    ui.attract = Some(Attract { human_team: m.human_team, human_team2: m.human_team2, huddles: m.huddles });
    m.human_team = -1;
    m.human_team2 = -1;
    m.huddles = false;
    m.huddle_open = false;
    m.start_pickup(false);
    m.huddle_open = false;
    m.switch_human();
    c.h.attract = true;
    ui.want_scene = Some(true);
    if std::env::var("VU_UI_LOG").is_ok() {
        eprintln!("[attract] begin: pickup={} human_team={} bundle={}", m.pickup, m.human_team, m.bundle_on());
    }
}

pub fn end(ui: &mut Ui, c: &mut Ctx) {
    let Some(a) = ui.attract.take() else { return };
    c.h.attract = false;
    let m = &mut c.sim.m;
    m.human_team = a.human_team;
    m.human_team2 = a.human_team2;
    m.huddles = a.huddles;
    m.huddle_open = false;
    m.auto_def = [c.h.s.auto_def, c.h.s.auto_def2];
    m.switch_human();
    if std::env::var("VU_UI_LOG").is_ok() {
        eprintln!("[attract] end: human_team={}", m.human_team);
    }
}

pub fn ends_on(what: &str) -> bool {
    ["match", "match2", "pickup", "pickup2", "practice_go", "ttb", "ttb_adv", "multiplayer", "players", "intro", "demo", "resume_match", "watch"]
        .contains(&what)
        || ["level_", "p_", "p2_", "watch:", "lan:"].iter().any(|p| what.starts_with(p))
}

pub fn tick(ui: &mut Ui, c: &mut Ctx) {
    if ui.attract.is_none() {
        return;
    }
    {
        let m = &mut c.sim.m;
        if m.phase == vu_sim::match_::Phase::OVER && m.phase_time >= OVER_HOLD {
            m.start_pickup(false);
            m.huddle_open = false;
        }
    }
    if !ui.modal() && !c.h.pick.on {
        if std::env::var("VU_UI_LOG").is_ok() {
            eprintln!("[attract] the menu closed with nothing chosen: a pickup");
        }
        menu::choose(ui, c, "pickup");
    }
}

pub fn open_start(ui: &mut Ui, c: &mut Ctx) {
    let want = crate::settings::start_mode_or_default(&c.h.s.start_mode);
    if ui.menu.page == "main" && !ui.menu.guest {
        if let Some(i) = ui.menu.items.iter().position(|it| it.0 == want) {
            ui.menu.selected = i;
        }
    }
    begin(ui, c);
}

