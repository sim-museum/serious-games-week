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

#[cfg(test)]
mod tests {
    use super::*;

    fn human(players: &[(&str, &str, i64)], share: bool) -> Human {
        let mut h = Human::new(crate::args::init(true));
        h.here_players = players.iter().map(|p| (p.0.to_string(), p.1.to_string(), p.2)).collect();
        h.here_share = share;
        h
    }

    #[test]
    fn window_labels_carry_the_players_names() {
        let m = Match::new(1, -1);
        let h = human(&[("Ann", "orange", 0)], true);
        let t = window_tags(&h, None, &m, 0, false);
        assert_eq!(label_text(&t), "Ann: Light team");
        assert_eq!(title(&t, "Ultimate"), "Ann: Light team - Ultimate");
        assert_eq!(t[0].color(), Some(Color::srgb_u8(230, 159, 0)), "her label in her colour");
        assert!(window_tags(&h, None, &m, 1, true).is_empty());
        let h = human(&[("Ann", "orange", 0), ("Bob", "sky", 1)], false);
        assert_eq!(label_text(&window_tags(&h, None, &m, 0, true)), "Ann: Light team");
        assert_eq!(label_text(&window_tags(&h, None, &m, 1, true)), "Bob: Dark team");
        assert_eq!(label_text(&window_tags(&h, None, &m, 0, false)), "Ann: Light team   ·   Bob: Dark team");
        let mut h = h;
        h.pick.on = true;
        h.pick.humans = vec![crate::pick::PickHuman { src: "pad1", name: "Bob".into(), lead: "pad1", pick: Some(crate::pick::Entry { team: 0, slot: 2, line: "both" }), seat: -1, ..Default::default() }];
        assert_eq!(label_text(&window_tags(&h, None, &m, 1, true)), "Bob: Light team");
        let h = human(&[], true);
        assert!(window_tags(&h, None, &m, 0, false).is_empty());
        assert_eq!(title(&[], "Ultimate"), "Ultimate");
        let st = NetStatus { role: Some(NetRole::Join), my_name: "Cleo".into(), my_colour: "green".into(), my_seat: 1, ..Default::default() };
        let mut m2 = Match::new(1, -1);
        m2.human_team = 1;
        let t = window_tags(&h, Some(&st), &m2, 0, false);
        assert_eq!((label_text(&t), t[0].colour.as_str()), ("Cleo: Dark team".to_string(), "green"));
    }

    #[test]
    fn the_status_label_says_what_she_is_doing() {
        use crate::pick::{Entry, PickHuman};
        use vu_net::proto::PickWire;
        let mut m = Match::new(1, -1);
        let num = |m: &Match, t: usize, s: usize| m.pl[m.teams[t][s]].number;
        let mut h = human(&[], true);
        let st = NetStatus { role: Some(NetRole::Join), my_name: "guest".into(), my_colour: "green".into(), my_seat: 1, ..Default::default() };
        let w = |name: &str, pick: Option<(i8, i8, u8)>| PickWire { name: name.into(), pick, ring: pick, colour: String::new() };
        h.pick_from_net(true, 1, String::new(), vec![w("host", Some((0, 3, 0))), w("guest", None)]);
        let t = window_tags(&h, Some(&st), &m, 0, false);
        assert_eq!(t[0].label(), "guest  ·  choosing a player");
        h.pick_from_net(true, 1, String::new(), vec![w("host", Some((0, 3, 0))), w("guest", Some((1, 2, 0)))]);
        let t = window_tags(&h, Some(&st), &m, 0, false);
        assert_eq!(t[0].label(), format!("guest  ·  ready as {} #{}, waiting for the host", m.names[1], num(&m, 1, 2)));
        assert!(!t[0].label().contains("watching"));
        h.pick_from_net(false, -1, String::new(), vec![]);
        m.human_team = 1;
        m.own_slot = 2;
        m.offence = 1;
        assert_eq!(window_tags(&h, Some(&st), &m, 0, false)[0].status, format!("playing {} #{} on offence", m.names[1], num(&m, 1, 2)));
        m.offence = 0;
        assert!(window_tags(&h, Some(&st), &m, 0, false)[0].status.ends_with("on defence"));
        m.human_team = -1;
        assert_eq!(window_tags(&h, Some(&st), &m, 0, false)[0].status, "waiting for the host");
        let spectator = NetStatus { my_seat: -1, ..st.clone() };
        assert_eq!(window_tags(&h, Some(&spectator), &m, 0, false)[0].status, "watching");
        let mut m = Match::new(1, -1);
        let mut h = human(&[("host", "orange", 0), ("second", "sky", 1)], true);
        h.pick.hosting = true;
        let ph = |src: &'static str, name: &str, pick: Option<Entry>| PickHuman { src, name: name.into(), lead: src, pick, seat: -1, ..Default::default() };
        h.pick.humans = vec![ph("pad1", "host", Some(Entry { team: 0, slot: 3, line: "both" })), ph("pad2", "second", None), ph("net1", "guest", Some(Entry { team: 1, slot: 2, line: "both" }))];
        h.pick.on = true;
        let host = NetStatus { role: Some(NetRole::Host), my_name: "host".into(), my_seat: 0, ..Default::default() };
        let t = window_tags(&h, Some(&host), &m, 0, false);
        assert_eq!(t.iter().map(|t| t.status.clone()).collect::<Vec<_>>(), vec![format!("ready as {} #{}", m.names[0], num(&m, 0, 3)), "choosing a player".to_string()]);
        h.pick_start(&mut m);
        let t = window_tags(&h, Some(&host), &m, 0, false);
        assert!(t.iter().all(|t| t.status.starts_with("playing ")), "{t:?}");
        assert!(t[0].status.contains(&format!("{} #{}", m.names[0], num(&m, 0, 3))), "{t:?}");
        let mut m = Match::new(1, -1);
        let h = human(&[("Ann", "orange", 0), ("Bob", "sky", 1)], true);
        m.human_team = 0;
        m.human_team2 = 1;
        let t = window_tags(&h, None, &m, 0, false);
        assert!(t[0].status.starts_with(&format!("playing {}", m.names[0])) && t[1].status.starts_with(&format!("playing {}", m.names[1])), "{t:?}");
        m.human_team = -1;
        m.human_team2 = -1;
        assert!(window_tags(&h, None, &m, 0, false).iter().all(|t| t.status == "watching"));
    }

    #[test]
    fn network_carries_the_colours() {
        use vu_net::proto::{Msg, RosterEntry};
        let b = Msg::Join { name: "Cleo".into(), colour: "orange".into() }.encode();
        assert_eq!(Msg::decode(&b), Some(Msg::Join { name: "Cleo".into(), colour: "orange".into() }));
        assert_eq!(Msg::decode(&b[..b.len() - 7]), Some(Msg::Join { name: "Cleo".into(), colour: String::new() }));
        let mut cfg = crate::netplay::NetConfig::basic(NetRole::Host, "Ann", "");
        cfg.colour = "orange".into();
        cfg.colours_here = vec!["orange".into(), "sky".into()];
        let taken = crate::netplay::host_taken(&cfg, &["green".into()]);
        assert_eq!(taken, vec!["orange", "sky", "green"]);
        assert_eq!(crate::netplay::give_colour("pink", &taken), ("pink".to_string(), false));
        assert_eq!(crate::netplay::give_colour("orange", &taken), ("yellow".to_string(), true), "taken: the first free one, and she is told");
        assert_eq!(crate::netplay::give_colour("", &taken), ("yellow".to_string(), false));
        let r = Msg::Roster { you: 1, host_name: "Ann".into(), entries: vec![RosterEntry { n: 1, name: "Cleo".into(), seat: 1, colour: "yellow".into() }], seats: 2 };
        assert_eq!(Msg::decode(&r.encode()), Some(r));
        let mut s = vu_net::snapshot::Snapshot::default();
        s.feet = vec![(3, [230, 159, 0]), (9, [86, 180, 233])];
        assert_eq!(vu_net::snapshot::Snapshot::decode(&s.encode()).unwrap().feet, s.feet);
    }
}
