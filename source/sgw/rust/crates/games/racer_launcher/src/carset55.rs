// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_data::carset::{ci_find, ini_get};
use std::path::Path;

fn section<'a>(txt: &'a str, name: &str) -> Option<&'a str> {
    let head = format!("[{name}]");
    let i = txt.find(&head)? + head.len();
    let rest = &txt[i..];
    Some(rest.find("\n[").map_or(rest, |j| &rest[..j]))
}

pub fn cars55(gamedata: &Path) -> Option<Vec<(String, String)>> {
    let cst = ci_find(&ci_find(&ci_find(gamedata, "Mods")?, "GEM+")?, "classic55.cst")?;
    let txt = String::from_utf8_lossy(&std::fs::read(cst).ok()?).into_owned();
    let head = section(&txt, "Carset")?;
    let cardir = ini_get(head, "CarDir", false);
    if cardir.is_empty() || ci_find(&ci_find(gamedata, "cars")?, &cardir).is_none() {
        return None;
    }
    let mut lead: std::collections::BTreeMap<i64, (i64, String)> = Default::default();
    let dfile = ini_get(head, "DriverFile", false);
    if let Some(p) = (!dfile.is_empty()).then(|| ci_find(gamedata, &format!("{dfile}.ini"))).flatten() {
        let d = String::from_utf8_lossy(&std::fs::read(p).unwrap_or_default()).into_owned();
        for blk in d.split("\n[").filter(|b| b.trim_start_matches('[').trim_start().to_lowercase().starts_with("driver_")) {
            let body = blk.split_once(']').map_or("", |x| x.1);
            let Ok(t) = ini_get(body, "team_number", false).trim().parse::<i64>() else { continue };
            let o = ini_get(body, "team_order", false).trim().parse::<i64>().unwrap_or(9);
            if lead.get(&t).is_none_or(|l| o < l.0) { lead.insert(t, (o, ini_get(body, "last_name", false))); }
        }
    }
    let mut out = Vec::new();
    for blk in txt.split("\n[").skip(1) {
        let Some((tag, body)) = blk.split_once(']') else { continue };
        let Some(s) = tag.strip_prefix("Car").and_then(|n| n.parse::<i64>().ok()) else { continue };
        let name = ini_get(body, "Name", false);
        let name = if name.is_empty() { format!("car {s}") } else { name };
        let label = match lead.get(&s) { Some((_, d)) if racer_data::names::show_names() => format!("{name} ({d})"), _ => name };
        out.push((label, format!("55s{s}")));
    }
    (!out.is_empty()).then_some(out)
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_1955_set_is_found_in_the_game_data() {
        let g = std::path::PathBuf::from(std::env::var("RACER_DATA_ROOT_GAMEDATA").unwrap_or_else(|_| "/home/user/sgw/SAT/jrpkg/data/gamedata".into()));
        if !g.join("cars").is_dir() { eprintln!("SKIPPED: no game data at {}", g.display()); return; }
        let cars = super::cars55(&g).expect("the 1955 mod is in the game data");
        assert!(cars.len() >= 8, "{cars:?}");
        assert!(cars.iter().all(|c| c.1.starts_with("55s")), "{cars:?}");
        if racer_data::names::show_names() { assert!(cars.iter().all(|c| c.0.contains(" (")), "a driver named by default: {cars:?}"); }
        else { assert!(cars.iter().all(|c| !c.0.contains('(')), "RACER_DRIVER_NAMES=0: no driver named: {cars:?}"); }
        assert!(super::cars55(&std::env::temp_dir()).is_none(), "no set without the mod");
    }
}
