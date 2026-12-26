// SPDX-License-Identifier: MPL-2.0

use crate::canvas::{Align, Canvas, CanvasSet};
use crate::input::Human;
use crate::sim::Sim;
use bevy::prelude::*;
use vu_sim::match_::{Match, Phase};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CommandSet {
    Thrower,
    Receiver,
    Mark,
    Defender,
}

impl CommandSet {
    pub fn name(self) -> &'static str {
        match self {
            CommandSet::Thrower => "Thrower",
            CommandSet::Receiver => "Receiver",
            CommandSet::Mark => "Mark",
            CommandSet::Defender => "Defender",
        }
    }
}

pub fn command_set(m: &mut Match) -> Option<CommandSet> {
    if !m.practice.is_empty() || m.human_team < 0 || !(m.phase == Phase::HOLD || m.phase == Phase::FLIGHT) || m.is_pull {
        return None;
    }
    let team = m.human_team;
    if m.offence == team {
        if m.phase == Phase::HOLD && m.holder.is_some() && !m.ai_holds() {
            Some(CommandSet::Thrower)
        } else {
            Some(CommandSet::Receiver)
        }
    } else {
        let mk = m.marker_();
        if m.phase == Phase::HOLD && m.human.is_some() && m.human == mk {
            Some(CommandSet::Mark)
        } else {
            Some(CommandSet::Defender)
        }
    }
}

pub fn rows(set: CommandSet) -> Vec<(&'static str, &'static str, &'static str)> {
    match set {
        CommandSet::Thrower => vec![
            ("Pivot on your foot (about half a turn, on to face downfield)", "L3 held + right stick left / right", "Q / E"),
            ("Pivot straight again", "L3 held + right stick down", "Q + E"),
            ("Fake the throw (looks the same as the throw)", "A held + D-pad", "Shift + an arrow"),
            ("Low fake", "A + X held + D-pad ◀ ▶", "2, then Shift + ← →"),
            ("Pivot fake", "A alone (X held: low)", "5 (2 on: low)"),
            ("Aim anywhere: the target moves freely", "left stick", "mouse"),
            ("Snap the target to a team-mate (she cuts)", "right stick", "right click"),
            ("Dump: to the target when it is behind you", "D-pad down", "arrow down"),
        ],
        CommandSet::Receiver => vec![
            ("Run", "left stick", "arrows / WASD"),
            ("Go to the disc in the air (sprint to where you can meet it)", "A", "U"),
            ("Jump for the disc in the air", "RT", "9"),
            ("Dive for the disc in the air (the way you steer)", "LT", "7"),
        ],
        CommandSet::Mark => vec![
            ("Stay one disc space off: closer is a foul, the count restarts", "", ""),
            ("Low and close (again: off)", "Y", "8"),
            ("Strike, the force side", "X", "2"),
            ("Deny high; jump to stop a hammer", "B / RT", "3 / 9"),
            ("Lay out left or right", "LT + left stick", "7 + arrows"),
            ("Force: home, away, straight up, trap, forehand, backhand", "Back held, menu", "F (each press the next)"),
        ],
        CommandSet::Defender => vec![
            ("Front: play in front of your receiver", "", "T"),
            ("Prevent: play deep of your receiver", "", "G"),
            ("Jump", "RT", "9"),
            ("Dive (the way you steer)", "LT", "7"),
            ("Move your defender: only you move her (Settings: Computer runs my defender)", "left stick", "arrows / WASD"),
        ],
    }
}

pub fn lines(set: CommandSet, keyboard: bool) -> Vec<String> {
    rows(set)
        .into_iter()
        .map(|(what, pad, key)| {
            let how = if keyboard { key } else { pad };
            if how.is_empty() {
                what.to_string()
            } else {
                format!("{how}: {what}")
            }
        })
        .collect()
}

pub fn lines_now(m: &mut Match, set: CommandSet, keyboard: bool) -> Vec<String> {
    let mut l = lines(set, keyboard);
    if set == CommandSet::Receiver {
        let team = m.human_team;
        let runs = m.multi() || (team >= 0 && m.seat_for(team).is_some());
        let air = m.recv_may_();
        let all = rows(set);
        l = l
            .into_iter()
            .zip(all.iter())
            .filter(|(_, (what, _, _))| if *what == "Run" { runs } else { air })
            .map(|(line, _)| line)
            .collect();
        if l.is_empty() {
            l.push("No player of yours to run: you throw when your team catches the disc".to_string());
        }
    }
    l
}

#[derive(Resource, Default)]
pub struct CommandSetState {
    pub set: Option<CommandSet>,
    pub left: f32,
}

pub struct CommandSetPlugin;

impl Plugin for CommandSetPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CommandSetState>().add_systems(Update, draw_commands.in_set(CanvasSet::Draw));
    }
}

const SHOW_SECONDS: f32 = 7.0;

fn draw_commands(mut cv: ResMut<Canvas>, mut st: ResMut<CommandSetState>, time: Res<Time<Real>>, h: Option<Res<Human>>, mut sim: NonSendMut<Sim>, sheet: Res<crate::command_sheet::SheetState>) {
    let Some(h) = h else { return };
    let set = command_set(&mut sim.m);
    if set != st.set {
        st.set = set;
        st.left = if set.is_some() { SHOW_SECONDS } else { 0.0 };
    }
    st.left = (st.left - time.delta_secs()).max(0.0);
    let Some(set) = set else { return };
    if sheet.visible || h.menu_up || h.dialog_up || h.card_up || sim.m.ttb {
        return;
    }
    let keyboard = h.hint_kind().has_keyboard();
    let size = cv.size;
    let fs = 14.0;
    let ink = Color::srgb(0.95, 0.96, 0.99);
    if st.left > 0.0 {
        let ls = lines_now(&mut sim.m, set, keyboard);
        let w = (size.x * 0.4).min(520.0);
        let hgt = 30.0 + ls.len() as f32 * 19.0;
        let at = Vec2::new(212.0, size.y - hgt - 30.0);
        cv.rect(at, Vec2::new(w, hgt), Color::srgba(0.03, 0.06, 0.1, 0.82));
        cv.string(at + Vec2::new(10.0, 20.0), &format!("Your commands: {}", set.name()), Align::Left, w - 20.0, 16.0, Color::srgb(1.0, 0.9, 0.5));
        for (i, l) in ls.iter().enumerate() {
            cv.fit(at + Vec2::new(10.0, 42.0 + i as f32 * 19.0), l, Align::Left, w - 20.0, fs as i32, ink);
        }
    }
    let first = lines_now(&mut sim.m, set, keyboard).into_iter().nth(if set == CommandSet::Thrower { 0 } else { 0 }).unwrap_or_default();
    let line = format!("{}: {}", set.name(), first);
    cv.fit(Vec2::new(212.0, size.y - 12.0), &line, Align::Left, size.x * 0.5, 12, ink.with_alpha(0.7));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_set_has_its_own_card_for_both_devices() {
        for set in [CommandSet::Thrower, CommandSet::Receiver, CommandSet::Mark, CommandSet::Defender] {
            for kbd in [false, true] {
                let l = lines(set, kbd);
                assert!(l.len() >= 4, "{set:?} has a card");
            }
        }
        assert_ne!(lines(CommandSet::Mark, true), lines(CommandSet::Defender, true));
        assert!(lines(CommandSet::Receiver, true).iter().any(|l| l.contains("Go to the disc")));
        assert!(lines(CommandSet::Defender, false).iter().any(|l| l.contains("Front")));
    }

    #[test]
    fn the_set_follows_her_role() {
        vu_sim::fixes::set("own_player_stays", false);
        let mut found = std::collections::HashSet::new();
        for seed in 1..12 {
            let mut m = Match::new(seed, 0);
            m.async_ai = false;
            m.own_want = seed % 2 == 0;
            m.one_player = m.own_want;
            for _ in 0..(120.0 / vu_sim::match_::consts::DT) as usize {
                m.step(vu_sim::match_::consts::DT);
                if let Some(s) = command_set(&mut m) {
                    found.insert(s);
                }
            }
        }
        assert!(found.len() == 4, "{found:?}");
        let mut m = Match::new(5, 0);
        assert!(command_set(&mut m).is_none() || m.phase == Phase::HOLD || m.phase == Phase::FLIGHT);
    }
}
