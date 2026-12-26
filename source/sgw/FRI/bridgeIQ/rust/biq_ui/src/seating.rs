// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::models::Seat;
use iq_sgwplay::seats::{Plan, Rules, plan_from_env};

pub const DEFAULT_PORT: i64 = 7777;

pub fn rules() -> Rules {
    let mut r = Rules::new("bridgeiq", "Bridge", &["North", "East", "South", "West"], DEFAULT_PORT);
    r.max_here = 4;
    r.layout = "own_screen".into();
    r.one_device_per_seat = true;
    iq_sgwplay::seats::require_names(r)

}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seating {
    pub seat: Seat,
    pub partner_human: bool,
    pub partner_computer: bool,
}

pub fn from_plan(plan: &Plan) -> Option<Seating> {
    let main = plan.main_seat()?;
    if !(0..4).contains(&main.index) {
        return None;
    }
    let seat = main.index as Seat;
    let partner = (seat + 2) % 4;
    let partner_ai = plan.seats.iter().any(|s| s.index == partner as i64 && s.kind == "ai");
    let partner_human = partner_ai || plan.window_seats().iter().any(|s| s.index == partner as i64);
    Some(Seating { seat, partner_human, partner_computer: partner_ai })
}

pub fn from_env() -> Option<Seating> {
    from_plan(&plan_from_env()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use iq_sgwplay::seats::{Seat as PSeat, default_plan};

    fn plan(kinds: [&str; 4]) -> Plan {
        let seats = kinds.iter().enumerate().map(|(i, k)| PSeat::with(i as i64, k, if *k == "here" { "keyboard" } else { "" }, 0)).collect();
        Plan::new("bridgeiq", "local", seats)
    }

    #[test]
    fn the_here_seat_is_the_persons() {
        assert_eq!(from_plan(&plan(["ai", "ai", "here", "ai"])), Some(Seating { seat: 2, partner_human: true, partner_computer: true }));
        assert_eq!(from_plan(&plan(["ai", "ai", "ai", "here"])), Some(Seating { seat: 3, partner_human: true, partner_computer: true }));
        assert_eq!(from_plan(&plan(["here", "ai", "ai", "ai"])), Some(Seating { seat: 0, partner_human: true, partner_computer: true }));
        assert_eq!(from_plan(&plan(["ai", "here", "ai", "ai"])), Some(Seating { seat: 1, partner_human: true, partner_computer: true }));
        assert_eq!(from_plan(&plan(["ai", "ai", "ai", "ai"])), None);
    }

    #[test]
    fn a_partner_on_the_same_keyboard_shares_the_window() {
        let mut p = plan(["here", "here", "ai", "ai"]);
        p.seats[1].device = "pad1".into();
        assert_eq!(from_plan(&p), Some(Seating { seat: 0, partner_human: true, partner_computer: true }), "North and East are opponents; North's partner South is the computer");
        let mut p = plan(["here", "ai", "here", "ai"]);
        p.seats[2].device = "pad1".into();
        assert_eq!(from_plan(&p), Some(Seating { seat: 0, partner_human: true, partner_computer: false }), "North's partner South is on this monitor");
        p.seats[2].screen = 1;
        assert_eq!(from_plan(&p), Some(Seating { seat: 0, partner_human: false, partner_computer: false }), "a partner on another monitor has a window of its own");
    }

    #[test]
    fn the_default_plan_seats_north() {
        assert_eq!(from_plan(&default_plan(&rules())).map(|s| s.seat), Some(0));
    }
}

#[cfg(test)]
mod names_tests {
    use super::*;
    use iq_sgwplay::lobby::LobbyModel;

    #[test]
    fn start_needs_a_name_and_a_colour() {
        assert!(rules().names_required);
        let mut m = LobbyModel::new(rules(), None, "ann-account", vec![], 1);
        m.set_mode_key("host");
        assert!(!m.view().ok_enabled, "no silent default name (the account name is not used): Start stays off");
        assert!(m.accept().is_err());
        m.set_name(0, "Ann");
        assert!(m.view().ok_enabled, "name, and the colour given: Start is on: {:?}", m.view().trouble);
        let plan = m.accept().expect("a plan");
        assert_eq!(plan.main_seat().map(|s| s.name.clone()), Some("Ann".to_string()));
        assert_eq!(plan.main_seat().map(|s| s.colour.clone()), Some(iq_sgwplay::seats::PLAYER_COLOURS[0].0.to_string()));
    }

    #[test]
    fn a_joiner_is_given_a_free_colour() {
        let mut m = LobbyModel::new(rules(), None, "", vec![], 1);
        m.set_mode_key("join");
        m.set_join_name("Bob");
        m.set_address("127.0.0.1");
        m.set_taken_elsewhere(vec![iq_sgwplay::seats::PLAYER_COLOURS[0].0.to_string()]);
        m.set_join_colour(0);
        let v = m.view();
        assert_eq!(m.plan.colour, iq_sgwplay::seats::PLAYER_COLOURS[1].0, "the next free one; the host's is not picked");
        assert_eq!(v.join_pcolours, "-a-----", "the colour given is shown, no choice");
        assert!(!v.trouble.contains("taken"), "{}", v.trouble);
    }
}
