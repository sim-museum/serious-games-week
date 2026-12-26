// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::carphys::car_phys;

pub const ALL67: [(&str, &str); 7] = [
    ("Lotus", "J Clarkin"), ("Eagle", "D Gurnley"), ("Ferrari", "C Amond"), ("Brabham", "J Brabbin"),
    ("Cooper", "J Bonnevik"), ("Honda", "J Surtell"), ("BRM", "J Stewell"),
];

pub fn player_chassis(name: &str) -> &'static str {
    let l = name.trim().to_lowercase();
    ALL67.iter().find(|(c, _)| c.to_lowercase() == l).map(|(c, _)| *c).unwrap_or("Lotus")
}

pub fn aispecs(player: &str) -> Vec<(&'static str, &'static str)> {
    let p = player_chassis(player);
    ALL67.iter().filter(|(c, _)| *c != p).cloned().collect()
}

pub fn field(player: &str, n: usize) -> Vec<(&'static str, &'static str)> {
    let sp = aispecs(player);
    (0..n).map(|i| sp[i % sp.len()]).collect()
}

pub fn field_skip(player: &str, skip: &[&str], n: usize) -> Vec<(&'static str, &'static str)> {
    let sp: Vec<_> = aispecs(player).into_iter().filter(|(c, _)| !skip.iter().any(|k| k.eq_ignore_ascii_case(c))).collect();
    if sp.is_empty() { return field(player, n); }
    (0..n).map(|i| sp[i % sp.len()]).collect()
}

fn round2(x: f64) -> f64 { (x * 100.0).round_ties_even() / 100.0 }

pub fn brake_k(m_lotus: f64, chassis: &str) -> f64 {
    let dm = match crate::xply::classic55_fig(chassis) { Some(x) => x.mass - 501.0, None => car_phys(chassis).dm };
    round2(racer_phys::jmath::expo::pow(m_lotus / (m_lotus + dm), 1.2))
}

pub const ALL55: [(&str, &str, &str); 9] = [
    ("55s0", "Vanwall VW55", "M Hawthorpe"), ("55s1", "Gordini T16", "R Manzet"), ("55s2", "Connaught Type B", "T Brookman"),
    ("55s3", "Maserati 250F", "J Behran"), ("55s4", "Ferrari 555 SS", "N Farinetti"), ("55s5", "Lancia D50", "A Ascardi"),
    ("55s6", "Mercedes-Benz W196", "J Fangini"), ("55s7", "Mercedes-Benz W196 SL", "K Klingen"), ("55s8", "Ferrari 625", "J Gonzalvo"),
];
pub const MAX_AI_55: usize = 8;

pub fn car55_key(name: &str) -> Option<&'static str> {
    let l = name.trim().to_lowercase();
    ALL55.iter().find(|(k, c, _)| k.to_lowercase() == l || c.to_lowercase() == l || k[3..] == l).map(|e| e.0)
}

pub fn car_display(car: &str) -> String {
    let c = car.trim();
    ALL55.iter().find(|e| e.0.eq_ignore_ascii_case(c)).map_or_else(|| c.to_string(), |e| e.1.to_string())
}

pub fn player_chassis55(name: &str) -> &'static str { car55_key(name).unwrap_or(ALL55[0].0) }

pub fn field55(player: &str, n: usize) -> Vec<(&'static str, &'static str)> {
    let p = player_chassis55(player);
    ALL55.iter().filter(|e| e.0 != p).take(n.min(MAX_AI_55)).map(|e| (e.0, e.2)).collect()
}

pub fn field55_skip(player: &str, skip: &[&str], n: usize) -> Vec<(&'static str, &'static str)> {
    let p = player_chassis55(player);
    let skip: Vec<&str> = skip.iter().filter_map(|k| car55_key(k)).collect();
    ALL55.iter().filter(|e| e.0 != p && !skip.contains(&e.0)).take(n.min(MAX_AI_55)).map(|e| (e.0, e.2)).collect()
}
