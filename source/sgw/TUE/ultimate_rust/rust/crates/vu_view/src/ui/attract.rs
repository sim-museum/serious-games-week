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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::Human;

    fn world() -> (Ui, Human, crate::sim::Sim, crate::camera::CameraRig) {
        static HERMETIC: std::sync::Once = std::sync::Once::new();
        HERMETIC.call_once(|| {
            let cfg_home = std::env::temp_dir().join(format!("vu_attract_cfg_{}", std::process::id()));
            std::fs::create_dir_all(&cfg_home).unwrap();
            unsafe { std::env::set_var("XDG_CONFIG_HOME", &cfg_home) };
        });
        let cfg = crate::args::init(true);
        let dir = std::env::temp_dir().join(format!("vu_attract_{}_{:?}", std::process::id(), std::thread::current().id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut ui = Ui::new(dir);
        ui.size = bevy::prelude::Vec2::new(1600.0, 900.0);
        let mut h = Human::new(cfg);
        h.persist = false;
        let mut sim = crate::sim::build_sim(1);
        sim.m.human_team = 0;
        (ui, h, sim, crate::camera::CameraRig::default())
    }

    #[test]
    fn a_fresh_settings_file_starts_on_pickup() {
        let s = crate::settings::Settings::default();
        assert_eq!(s.start_mode, "pickup", "the first run: pickup");
        let cf = crate::settings::ConfigFile::default();
        assert_eq!(crate::settings::Settings::from_config(&cf, true).start_mode, "pickup", "a settings file without the key");
        assert_eq!(crate::settings::start_mode_or_default("bogus"), "pickup");
        let mut s2 = s.clone();
        s2.start_mode = "match".into();
        let back = crate::settings::Settings::from_config(&s2.to_config(), true);
        assert_eq!(back.start_mode, "match", "the remembered choice wins");
        let (mut ui, mut h, mut sim, mut cam) = world();
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        c.h.s.start_mode = crate::settings::START_MODE_DEFAULT.into();
        start_menu(&mut ui, &mut c);
        assert_eq!(ui.menu.chosen(), "pickup", "a fresh file: Pickup in the park is chosen");
        menu::choose_then_labels(&mut ui, &mut c, "match");
        assert_eq!(c.h.s.start_mode, "match", "the player's choice is remembered");
        let (mut ui, mut h, mut sim, mut cam) = world();
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        c.h.s.start_mode = "match".into();
        start_menu(&mut ui, &mut c);
        assert_eq!(ui.menu.chosen(), "match", "then the next start has it chosen");
    }

    #[test]
    fn the_background_is_a_computers_pickup_that_records_nothing() {
        let (mut ui, mut h, mut sim, mut cam) = world();
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        c.h.s.auto_def = true;
        c.h.pad.variety.on = true;
        c.sim.m.huddles = true;
        let human_was = c.sim.m.human_team;
        start_menu(&mut ui, &mut c);
        assert!(ui.attract.is_some() && c.h.attract && ui.menu.visible);
        {
            let m = &mut c.sim.m;
            assert!(m.pickup && m.practice.is_empty(), "pickup rules (match.mode: pickup)");
            assert_eq!((m.human_team, m.human_team2), (-1, -1), "the computer plays both sides");
            assert!(m.bundle_on(), "the whole throw bundle");
            assert!(m.pk_mix || !m.realism_1217, "pickup's matchups and switches");
            assert!(!m.huddles);
        }
        let t0 = c.sim.ticks;
        let games = ui.game_log.len();
        for _ in 0..1200 {
            let hold = c.h.drive(&mut c.sim.m);
            ui.pump(&mut c);
            if !(hold || c.h.hold || (c.h.pad.paused && !c.h.attract) || c.h.ext_hold) {
                c.sim.tick();
            }
        }
        assert!(c.sim.ticks > t0 + 1000, "the background game moves with the menu up ({} ticks)", c.sim.ticks - t0);
        assert_eq!(c.sim.m.auto_def, [false, false], "no Computer runs my defender");
        assert!(!c.sim.m.one_player);
        assert!((c.h.time_scale - 1.0).abs() < 1e-9, "the normal pace");
        assert!(!ui.rec.on, "no recording");
        c.sim.m.phase = vu_sim::match_::Phase::OVER;
        c.sim.m.phase_time = 0.0;
        ui.pump(&mut c);
        assert_eq!(ui.game_log.len(), games, "no game log");
        assert!(ui.last_game.is_none() || ui.last_game.as_ref().is_some_and(|g| g["mode"] != "pickup" || g["humans"].as_array().is_some_and(|a| !a.is_empty())), "no last game");
        assert!(!ui.dir.join("last_game.json").exists());
        menu::back(&mut ui, &mut c);
        ui.pump(&mut c);
        assert!(ui.attract.is_none() && !c.h.attract);
        assert!(c.sim.m.pickup && c.sim.m.human_team == human_was && human_was == 0, "her pickup ({})", c.sim.m.human_team);
        assert!(c.sim.m.huddles, "her own huddles back");
        assert!(ui.rec.on, "her game is recorded");
        assert!(!ui.menu.visible);
    }

    #[test]
    fn choosing_a_match_ends_the_background_and_starts_the_match() {
        let (mut ui, mut h, mut sim, mut cam) = world();
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        start_menu(&mut ui, &mut c);
        menu::choose_then_labels(&mut ui, &mut c, "practice");
        assert!(ui.attract.is_some() && ui.menu.visible, "a page of the menu: the background plays on");
        menu::back(&mut ui, &mut c);
        menu::choose_then_labels(&mut ui, &mut c, "match");
        ui.pump(&mut c);
        assert!(ui.attract.is_none());
        assert!(!c.sim.m.pickup && c.sim.m.human_team >= 0, "the match, the player in it");
    }

    #[test]
    fn the_play_menu_has_pickup_chosen_on_a_fresh_file() {
        let (mut ui, mut h, mut sim, mut cam) = world();
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        c.h.s.start_mode = crate::settings::START_MODE_DEFAULT.into();
        crate::padlayer::open_head(&mut ui, &mut c, crate::padlayer::Head::Play, false);
        assert_eq!(ui.menu.chosen(), "pickup", "Play, then Enter: a pickup");
        c.h.s.start_mode = "practice".into();
        crate::padlayer::open_head(&mut ui, &mut c, crate::padlayer::Head::Play, false);
        assert_eq!(ui.menu.chosen(), "practice", "the remembered choice wins");
    }

    #[test]
    fn mode_lines_say_pickup_and_match_in_one_line_each() {
        for id in ["pickup", "match", "practice"] {
            let l = menu::mode_line(id).unwrap();
            assert!(!l.contains('\n') && l.len() < 110, "{id}: {l}");
        }
        assert!(menu::mode_line("settings").is_none());
    }

    fn start_menu(ui: &mut Ui, c: &mut Ctx) {
        ui.open_menu(c);
        open_start(ui, c);
    }
}
