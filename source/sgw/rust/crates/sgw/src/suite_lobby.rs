// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_sgwplay::discovery::parse_address;
use iq_sgwplay::seats::{Plan, Rules};

pub fn rules_for(i: usize) -> Option<Rules> {
    let mut r = rules_of(i)?;
    r.one_device_per_seat = true;
    if (0..=6).contains(&i) {
        r.names_required = true;
    }
    r.controllers = matches!(i, 5 | 6);
    r.host_seat_fixed = !matches!(i, 2..=4);
    r.title = crate::week::WEEK.get(i)?.title().to_string();
    Some(r)
}

fn rules_of(i: usize) -> Option<Rules> {
    Some(match i {
        0 => poker_ui::hubapp::rules(),
        1 => Rules { max_here: 2, ..Rules::new("ultimate", "Vancouver Ultimate", &["Player 1", "Player 2", "Player 3", "Player 4", "Player 5", "Player 6", "Player 7", "Player 8"], crate::ports::ULTIMATE_PORT as i64) },
        2 => kramnik::together::rules(),
        3 => go_ui::together_ui::rules(),
        4 => Rules::new("bridgeiq", "bridgeIQ", &["North", "East", "South", "West"], crate::ports::BRIDGE_PORT as i64),
        5 => Rules { max_here: 2, one_device_per_seat: true, watch_join: true, ..Rules::new("racer", "Sim Racing", &["Car 1", "Car 2", "Car 3", "Car 4"], racer_net::codec::DEFAULT_PORT as i64) },
        6 => Rules { max_here: 2, ..Rules::new("bob", bob::TITLE, &["Pilot 1", "Pilot 2", "Pilot 3", "Pilot 4"], bob::BOB_PORT) },
        _ => return None,
    })
}

pub fn plan_env(code: &str, plan: &Plan) -> Vec<(String, String)> {
    let mut env = vec![("SGW_PLAN".to_string(), plan.to_json())];
    if let Some(s) = plan.seats.iter().find(|s| s.kind == "here") {
        env.extend(iq_sgwplay::sound::env_for(&s.sound));
    }
    let mut push = |k: &str, v: String| env.push((k.to_string(), v));
    let (ult, racer) = (crate::ports::ULTIMATE_PORT as i64, racer_net::codec::DEFAULT_PORT as i64);
    match code {
        "TUE" => match plan.mode.as_str() {
            "host" => {
                push("ULT_HOST", "1".into());
                if plan.port > 0 && plan.port != ult {
                    push("ULT_PORT", plan.port.to_string());
                }
            }
            "join" => {
                let (h, p) = parse_address(&plan.address, ult);
                if let Some(h) = h {
                    push("ULT_JOIN", h);
                }
                if let Some(p) = p.filter(|p| *p != ult) {
                    push("ULT_PORT", p.to_string());
                }
            }
            _ => {}
        },
        "SAT" => match plan.mode.as_str() {
            "host" => {
                push("JM_NET", "host".into());
                push("JM_NET_PORT", if plan.port > 0 { plan.port } else { racer }.to_string());
                if !plan.password.is_empty() {
                    push("JM_NET_PASSWORD", plan.password.clone());
                }
            }
            "join" => {
                let (h, p) = parse_address(&plan.address, racer);
                if let (Some(h), Some(p)) = (h, p) {
                    push("JM_NET", "join".into());
                    push("JM_NET_HOST", h);
                    push("JM_NET_PORT", p.to_string());
                    if !plan.password.is_empty() {
                        push("JM_NET_PASSWORD", plan.password.clone());
                    }
                }
            }
            _ => {}
        },
        _ => {}
    }
    env
}

pub fn player_name() -> String {
    let n = std::env::var("SGW_NAME").ok().filter(|v| !v.is_empty()).or_else(|| std::env::var("USER").ok().filter(|v| !v.is_empty())).unwrap_or_else(|| "Player".into());
    n.chars().take(12).collect()
}

pub fn screens() -> i64 {
    std::env::var("SGW_SCREENS").ok().and_then(|v| v.trim().parse::<i64>().ok()).unwrap_or_else(|| iq_sgwplay::screens::labels().len() as i64).max(1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use iq_sgwplay::seats::default_plan;

    #[test]
    fn every_day_has_rules() {
        for i in 0..7 {
            let r = rules_for(i).unwrap();
            assert!(!r.seat_names.is_empty() && r.port > 0);
        }
        assert!(rules_for(7).is_none());
        assert_eq!(rules_for(2).unwrap().title, "Kramnik Chess");
        assert_eq!(rules_for(1).unwrap().title, "Ultimate");
        assert_eq!(rules_for(0).unwrap().title, "Poker");
        let racer = rules_for(5).unwrap();
        assert_eq!((racer.max_here, racer.title.as_str()), (2, "Sim Racing"), "item 52: two players at one computer");
        let bob = rules_for(6).unwrap();
        assert_eq!((bob.max_here, bob.seat_names.len()), (2, 4), "items 52, 68: seats to open for network players, two at one computer");
        let mut p = default_plan(&bob);
        assert!(iq_sgwplay::seats::problems(&p, &bob, 1, &[]).iter().any(|t| t.starts_with("Type a name")));
        p.seats[0].name = "Ann".into();
        p.seats[0].colour = "sky".into();
        assert!(iq_sgwplay::seats::problems(&p, &bob, 1, &[]).is_empty(), "single player starts once named");
        p.mode = "host".into();
        p.seats[1].kind = "net".into();
        assert!(iq_sgwplay::seats::problems(&p, &bob, 1, &[]).is_empty(), "item 68: the host can host");
        for i in 0..=6 {
            let r = rules_for(i).unwrap();
            assert!(r.names_required, "day {i}");
            let mut p = default_plan(&r);
            assert!(iq_sgwplay::seats::problems(&p, &r, 1, &[]).iter().any(|t| t.starts_with("Type a name")), "day {i}");
            p.seats[0].name = "Ann".into();
            p.seats[0].colour = "sky".into();
            assert!(!iq_sgwplay::seats::problems(&p, &r, 1, &[]).iter().any(|t| t.contains("name") || t.contains("colour")), "day {i}");
        }
    }

    #[test]
    fn translations() {
        let mut p = default_plan(&rules_for(1).unwrap());
        assert_eq!(plan_env("TUE", &p).len(), 1);
        p.mode = "host".into();
        p.port = 47071;
        let e = plan_env("TUE", &p);
        assert!(e.contains(&("ULT_HOST".into(), "1".into())) && e.contains(&("ULT_PORT".into(), "47071".into())));
        p.mode = "join".into();
        p.address = "100.64.0.7".into();
        let e = plan_env("TUE", &p);
        assert!(e.contains(&("ULT_JOIN".into(), "100.64.0.7".into())) && !e.iter().any(|(k, _)| k == "ULT_PORT"));
        let mut q = default_plan(&rules_for(5).unwrap());
        q.mode = "join".into();
        q.address = "10.0.0.2:47705".into();
        let e = plan_env("SAT", &q);
        assert!(e.contains(&("JM_NET".into(), "join".into())) && e.contains(&("JM_NET_HOST".into(), "10.0.0.2".into())) && e.contains(&("JM_NET_PORT".into(), "47705".into())));
        assert_eq!(plan_env("FRI", &q).len(), 1);
    }

    #[test]
    fn the_game_plays_to_its_own_seats_sound_output() {
        let rules = rules_for(3).unwrap();
        let mut p = default_plan(&rules);
        assert!(!plan_env("THU", &p).iter().any(|(k, _)| k == "PIPEWIRE_NODE"), "no choice: the default output");
        p.seats[0].sound = "alsa_output.usb-headset".into();
        let e = plan_env("THU", &p);
        assert!(e.contains(&("PIPEWIRE_NODE".into(), "alsa_output.usb-headset".into())) && e.contains(&("PULSE_SINK".into(), "alsa_output.usb-headset".into())));
    }
}
