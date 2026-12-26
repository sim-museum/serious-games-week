// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker_ui::aids::{summary, summary_from_value};
use poker_ui::session::{Event, Session};
use slint::Model;

fn play_hand(s: &mut Session) {
    let mut ev = s.deal();
    for _ in 0..500 {
        ev = match ev {
            Event::Turn(snap) => match snap.to_act {
                Some(seat) if seat == poker_ui::session::HERO => s.act('c', 0),
                _ => s.go(),
            },
            _ => break,
        };
    }
    assert!(matches!(ev, Event::HandOver(_)));
}

type Flat = (String, Vec<(String, String, String, String, Vec<(String, String, String, bool, bool, u32, u32)>)>);

fn flat(head: String, streets: Vec<poker_ui::SumStreet>) -> Flat {
    (
        head,
        streets
            .iter()
            .map(|st| {
                let rows = st
                    .rows
                    .iter()
                    .map(|r| (r.name.to_string(), r.hand.to_string(), r.eq.to_string(), r.hero, r.active, r.bar.to_bits(), r.perceived.to_bits()))
                    .map(|(a, b, c, d, e, f, g)| (a, b, c, d, e, f, g))
                    .collect();
                (st.title.to_string(), st.board.to_string(), st.pot.to_string(), st.actions.to_string(), rows)
            })
            .collect(),
    )
}

#[test]
fn guest_stats_draw_what_the_host_draws() {
    hermetic_home();
    let (mut s, _) = Session::start(11);
    s.toggle_god(true);
    play_hand(&mut s);
    let payload = s.host_mut().summary();
    let (hh, hs) = summary(s.window());
    let (gh, gs) = summary_from_value(&payload);
    assert!(!hs.is_empty());
    let (a, b) = (flat(hh, hs), flat(gh, gs));
    assert_eq!(a.0, b.0, "head");
    assert_eq!(a.1.len(), b.1.len());
    for (x, y) in a.1.iter().zip(b.1.iter()) {
        assert_eq!((&x.0, &x.1, &x.2, &x.3), (&y.0, &y.1, &y.2, &y.3), "street {}", x.0);
        assert_eq!(x.4.len(), y.4.len());
        for (r, q) in x.4.iter().zip(y.4.iter()) {
            assert_eq!((&r.0, &r.2, r.3, r.4, r.5, r.6), (&q.0, &q.2, q.3, q.4, q.5, q.6), "row {}", r.0);
        }
    }
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}
