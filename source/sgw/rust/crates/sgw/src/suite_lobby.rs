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

