// SPDX-License-Identifier: MPL-2.0

use crate::input::Human;
use crate::netplay::{NetRole, NetStatus};
use crate::second_view::SecondView;
use crate::sim::Sim;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use vu_sim::match_::Match;

pub const TEAM_WORDS: [&str; 2] = ["Light team", "Dark team"];

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Tag {
    pub name: String,
    pub colour: String,
    pub team: Option<i64>,
    pub status: String,
}

impl Tag {
    pub fn text(&self) -> String {
        let team = self.team.and_then(|t| TEAM_WORDS.get(t.clamp(0, 1) as usize)).copied().unwrap_or("");
        iq_sgwplay::seats::window_label(&self.name, team)
    }

    pub fn color(&self) -> Option<Color> {
        crate::pick::player_colour(&self.colour)
    }

    pub fn label(&self) -> String {
        if self.status.is_empty() { self.name.clone() } else { format!("{}  ·  {}", self.name, self.status) }
    }
}

fn pick_words(m: &Match, pick: &Option<crate::pick::Entry>, hosting: bool) -> String {
    match pick {
        Some(e) => format!("ready as {}{}", crate::pick::entry_words(m, e), if hosting { "" } else { ", waiting for the host" }),
        None => "choosing a player".into(),
    }
}

fn playing_words(m: &Match, team: i64, p: Option<usize>) -> String {
    let t = team.clamp(0, 1);
    let name = m.names.get(t as usize).cloned().filter(|n| !n.is_empty()).unwrap_or_else(|| TEAM_WORDS[t as usize].to_string());
    let side = if m.offence == t { "offence" } else { "defence" };
    match p.filter(|&p| p < m.pl.len()) {
        Some(p) => format!("playing {name} #{} on {side}", m.pl[p].number),
        None => format!("playing {name} on {side}"),
    }
}

fn seat_words(m: &Match, seat: i64) -> String {
    let team = m.seats.at(seat).dict().at("team").i();
    match m.seat_player(seat) {
        Some(p) => playing_words(m, team, Some(p)),
        None => crate::pick::seat_words(m, seat),
    }
}

pub fn status_here(h: &Human, m: &Match, name: &str, index: usize) -> String {
    let leads: Vec<&crate::pick::PickHuman> = h.pick.humans.iter().filter(|x| x.lead == x.src).collect();
    let ph = leads.iter().find(|x| x.name.trim() == name).or_else(|| if index == 0 { leads.iter().find(|x| crate::pick::net_seat_of(x.src).is_none()) } else { None }).copied();
    if h.pick.on {
        return match ph {
            Some(x) => pick_words(m, &x.pick, h.pick.hosting),
            None => "watching".into(),
        };
    }
    if m.multi() {
        if let Some(x) = ph.filter(|x| x.seat >= 0 && (x.seat as usize) < m.seats.len()) {
            return seat_words(m, x.seat);
        }
        if ph.is_some() {
            return "watching".into();
        }
    }
    let team = if index == 0 { m.human_team } else { m.human_team2 };
    if team < 0 {
        return "watching".into();
    }
    let p = if index == 0 { m.human.filter(|&p| p < m.pl.len() && m.pl[p].team == team) } else { None };
    playing_words(m, team, p)
}

pub fn status_joined(h: &Human, n: &NetStatus, m: &Match) -> String {
    if n.my_seat < 0 {
        return "watching".into();
    }
    if h.pick.on {
        return match h.pick.humans.iter().find(|x| x.seat >= 0) {
            Some(x) => pick_words(m, &x.pick, false),
            None => "waiting for the host".into(),
        };
    }
    if m.human_team >= 0 {
        let t = m.human_team.clamp(0, 1) as usize;
        let p = m.teams[t].get(m.own_slot.clamp(0, 6) as usize).copied();
        return playing_words(m, m.human_team, p);
    }
    "waiting for the host".into()
}

#[derive(Resource, Default, Clone, Debug, PartialEq)]
pub struct WindowLabels {
    pub main: Vec<Tag>,
    pub second: Vec<Tag>,
}

pub fn label_text(tags: &[Tag]) -> String {
    tags.iter().map(Tag::text).collect::<Vec<_>>().join("   ·   ")
}

pub fn title(tags: &[Tag], game: &str) -> String {
    let l = label_text(tags);
    if l.is_empty() { game.to_string() } else { format!("{l} - {game}") }
}

fn team_now(h: &Human, m: &Match, name: &str, lobby_team: i64) -> Option<i64> {
    if let Some(ph) = h.pick.humans.iter().find(|p| p.name == name) {
        if h.pick.on {
            if let Some(e) = &ph.pick {
                return Some(e.team.clamp(0, 1));
            }
        } else if m.multi() && ph.seat >= 0 && (ph.seat as usize) < m.seats.len() {
            return Some(m.seats.at(ph.seat).dict().at("team").i().clamp(0, 1));
        }
    }
    (0..2).contains(&lobby_team).then_some(lobby_team)
}

pub fn window_tags(h: &Human, net: Option<&NetStatus>, m: &Match, window: usize, second_open: bool) -> Vec<Tag> {
    if let Some(n) = net.filter(|n| n.role == Some(NetRole::Join)) {
        if window > 0 {
            return vec![];
        }
        let team = (n.my_seat >= 0 && m.human_team >= 0).then_some(m.human_team);
        let name = if n.my_name.trim().is_empty() { "You".to_string() } else { n.my_name.trim().to_string() };
        return vec![Tag { name, colour: n.my_colour.clone(), team, status: status_joined(h, n, m) }];
    }
    let here = &h.here_players;
    if here.is_empty() {
        return match net.filter(|n| n.role == Some(NetRole::Host) && window == 0 && !n.my_name.trim().is_empty()) {
            Some(n) => {
                let status = status_here(h, m, n.my_name.trim(), 0);
                vec![Tag { name: n.my_name.trim().to_string(), colour: n.my_colour.clone(), team: team_now(h, m, n.my_name.trim(), -1), status }]
            }
            None => vec![],
        };
    }
    let which: Vec<usize> = match (window, second_open && here.len() >= 2) {
        (0, true) => vec![0],
        (0, false) => (0..here.len()).collect(),
        (1, true) => vec![1],
        _ => vec![],
    };
    which
        .into_iter()
        .filter_map(|i| here.get(i).map(|p| (i, p)))
        .filter(|(_, p)| !p.0.trim().is_empty())
        .map(|(i, p)| Tag { name: p.0.trim().to_string(), colour: p.1.clone(), team: team_now(h, m, p.0.trim(), p.2), status: status_here(h, m, p.0.trim(), i) })
        .collect()
}

fn update(
    sim: NonSend<Sim>,
    human: Option<Res<Human>>,
    ui: Option<NonSend<crate::ui::Ui>>,
    sv: Option<Res<SecondView>>,
    mut labels: ResMut<WindowLabels>,
    primary: Query<Entity, With<PrimaryWindow>>,
    mut windows: Query<&mut Window>,
) {
    let Some(h) = human.as_deref() else { return };
    let net = ui.as_deref().and_then(|u| u.net.as_ref());
    let second = sv.as_deref().and_then(|s| s.window);
    let now = WindowLabels { main: window_tags(h, net, &sim.m, 0, second.is_some()), second: window_tags(h, net, &sim.m, 1, second.is_some()) };
    if *labels != now {
        *labels = now;
    }
    let mut set = |e: Entity, t: String| {
        if let Ok(mut w) = windows.get_mut(e) {
            if w.title != t {
                w.title = t;
            }
        }
    };
    if let Ok(p) = primary.single() {
        set(p, title(&labels.main, "Ultimate"));
    }
    if let Some(w) = second {
        let t = if labels.second.is_empty() { crate::second_view::TITLE.to_string() } else { title(&labels.second, "Ultimate") };
        set(w, t);
    }
}

pub struct LabelsPlugin;

impl Plugin for LabelsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WindowLabels>().add_systems(Update, update);
    }
}

