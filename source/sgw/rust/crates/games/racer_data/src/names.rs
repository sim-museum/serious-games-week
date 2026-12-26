// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Names {
    Off,
    Fictional,
    AsWritten,
}

static FORCE: AtomicU8 = AtomicU8::new(0);

pub static TEST_SWITCH: std::sync::Mutex<()> = std::sync::Mutex::new(());
pub fn test_switch() -> std::sync::MutexGuard<'static, ()> { TEST_SWITCH.lock().unwrap_or_else(|e| e.into_inner()) }

pub fn force_mode(v: Option<Names>) { FORCE.store(match v { None => 0, Some(Names::Off) => 1, Some(Names::Fictional) => 2, Some(Names::AsWritten) => 3 }, Ordering::Relaxed); }

pub fn force_show(v: Option<bool>) { force_mode(v.map(|on| if on { Names::AsWritten } else { Names::Off })); }

pub fn mode_from(v: Option<&str>) -> Names {
    match v.map(|s| s.trim().to_ascii_lowercase()).as_deref() {
        Some("0") | Some("off") | Some("no") | Some("false") => Names::Off,
        Some("all") => Names::AsWritten,
        _ => Names::Fictional,
    }
}

pub fn mode() -> Names {
    match FORCE.load(Ordering::Relaxed) {
        1 => Names::Off,
        2 => Names::Fictional,
        3 => Names::AsWritten,
        _ => mode_from(std::env::var("RACER_DRIVER_NAMES").ok().as_deref()),
    }
}

pub fn show_names() -> bool { mode() != Names::Off }

pub fn driver_label(id: usize, name: &str, car: &str) -> String { driver_label_with(show_names(), id, name, car) }

pub fn driver_label_with(show: bool, id: usize, name: &str, car: &str) -> String {
    match (show, car.is_empty()) {
        (true, false) => format!("{name} ({car})"),
        (true, true) => name.to_string(),
        (false, false) => format!("Driver {id} ({car})"),
        (false, true) => format!("Driver {id}"),
    }
}

pub fn standings_label(id: usize, name: &str, car: &str) -> String { if show_names() { name.to_string() } else { driver_label_with(false, id, name, car) } }

pub fn scrub_recorded(id: usize, raw: &str) -> String { scrub_recorded_in(id, raw, false) }

pub fn scrub_recorded_in(id: usize, raw: &str, fictional: bool) -> String {
    if id == 0 { return raw.to_string(); }
    match mode() {
        Names::AsWritten => return raw.to_string(),
        Names::Fictional if fictional => return raw.to_string(),
        _ => {}
    }
    let t = raw.trim();
    let placeholder = |s: &str| {
        let l = s.trim().to_ascii_lowercase();
        l.strip_prefix("car ").or_else(|| l.strip_prefix("ai ")).or_else(|| l.strip_prefix("driver ")).is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
    };
    match t.strip_suffix(')').and_then(|s| s.rsplit_once(" (")) {
        Some((who, car)) => if placeholder(who) { raw.to_string() } else { driver_label_with(false, id, who, car) },
        None => if placeholder(t) { raw.to_string() } else { driver_label_with(false, id, t, "") },
    }
}

pub const TEST_SURNAMES: [&str; 26] = ["Clarkin", "Gurnley", "Amond", "Bonnevik", "Surtell", "Stewell", "Hawthorpe", "Manzet", "Brookman", "Behran", "Farinetti", "Ascardi", "Fangini",
    "Klingen", "Gonzalvo", "Hulmer", "Mossford", "Hilliard", "Rindl", "Hobbley", "Rodrigal", "Siffard", "Ickel", "Spenley", "Bandelli", "Courtage"];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn labels_with_and_without_the_name() {
        assert_eq!(driver_label_with(false, 4, "J Behran", "Maserati 250F"), "Driver 4 (Maserati 250F)");
        assert_eq!(driver_label_with(true, 4, "J Behran", "Maserati 250F"), "J Behran (Maserati 250F)");
        assert_eq!(driver_label_with(false, 2, "J Stewell", ""), "Driver 2");
    }
    #[test]
    fn the_names_are_on_by_default_and_zero_switches_them_off() {
        assert_eq!(mode_from(None), Names::Fictional);
        assert_eq!(mode_from(Some("1")), Names::Fictional);
        assert_eq!(mode_from(Some("0")), Names::Off);
        assert_eq!(mode_from(Some(" off ")), Names::Off);
        assert_eq!(mode_from(Some("all")), Names::AsWritten);
        let _turn = test_switch();
        force_mode(Some(Names::Fictional));
        assert!(show_names());
        assert_eq!(driver_label(4, "J Behran", "Maserati 250F"), "J Behran (Maserati 250F)");
        assert_eq!(standings_label(4, "J Behran", "Maserati 250F"), "J Behran");
        force_mode(Some(Names::Off));
        assert!(!show_names());
        assert_eq!(driver_label(4, "J Behran", "Maserati 250F"), "Driver 4 (Maserati 250F)");
        assert_eq!(standings_label(4, "J Behran", "Maserati 250F"), "Driver 4 (Maserati 250F)");
        force_mode(None);
    }
    #[test]
    fn recorded_names_are_scrubbed() {
        let _turn = test_switch();
        force_show(Some(false));
        assert_eq!(scrub_recorded(0, "You (Brabham)"), "You (Brabham)");
        assert_eq!(scrub_recorded(2, "J Stewell (BRM)"), "Driver 2 (BRM)");
        assert_eq!(scrub_recorded(3, "M Hawthorpe (55s0)"), "Driver 3 (55s0)");
        assert_eq!(scrub_recorded(3, "D Gurnley"), "Driver 3");
        assert_eq!(scrub_recorded(3, "car 3"), "car 3");
        assert_eq!(scrub_recorded(1, "Driver 1 (Honda)"), "Driver 1 (Honda)");
        assert_eq!(scrub_recorded_in(2, "J Stewell (BRM)", true), "Driver 2 (BRM)");
        force_show(Some(true));
        assert_eq!(scrub_recorded(2, "J Stewell (BRM)"), "J Stewell (BRM)");
        force_mode(Some(Names::Fictional));
        assert_eq!(scrub_recorded_in(2, "J Stewell (BRM)", true), "J Stewell (BRM)");
        assert_eq!(scrub_recorded_in(2, "J Stewell (BRM)", false), "Driver 2 (BRM)");
        assert_eq!(scrub_recorded(2, "J Stewell (BRM)"), "Driver 2 (BRM)");
        assert_eq!(scrub_recorded_in(0, "You (BRM)", false), "You (BRM)");
        force_show(None);
    }
}
