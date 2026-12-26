// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub const RACE_OPTS: &[(&str, bool)] = &[
    ("--track", true), ("--laps", true), ("--ai", true), ("--set", true), ("--tyre", true), ("--mode", true), ("--qual", false),
    ("--ai-pct", true), ("--wet", true), ("--ai-style", true), ("--ai-aggr", true), ("--inc-limit", true), ("--inc-max", true), ("--pit-repairs", true),
    ("--practice-min", true), ("--field-car", true), ("--field-skip", true),
];
pub const INFO_OPTS: &[&str] = &["--host-name", "--humans", "--your-car"];

pub type Settings = Vec<(String, Option<String>)>;

fn takes_value(k: &str) -> Option<bool> { RACE_OPTS.iter().find(|(o, _)| *o == k).map(|(_, v)| *v) }

pub fn from_args(args: &[String]) -> Settings {
    let mut out: Settings = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match takes_value(&args[i]) {
            Some(true) => {
                if let Some(v) = args.get(i + 1) { set(&mut out, &args[i], Some(v)); }
                i += 2;
            }
            Some(false) => { set(&mut out, &args[i], None); i += 1; }
            None => i += 1,
        }
    }
    out
}

pub fn set(s: &mut Settings, k: &str, v: Option<&str>) {
    let v = v.map(|x| x.to_string());
    match s.iter_mut().find(|e| e.0 == k) { Some(e) => e.1 = v, None => s.push((k.to_string(), v)) }
}

pub fn get<'a>(s: &'a Settings, k: &str) -> Option<&'a str> { s.iter().find(|e| e.0 == k).map(|e| e.1.as_deref().unwrap_or("")) }

pub fn has(s: &Settings, k: &str) -> bool { s.iter().any(|e| e.0 == k) }

pub fn to_text(s: &Settings) -> String {
    s.iter().map(|(k, v)| match v { Some(v) => format!("{k} {v}\n"), None => format!("{k}\n") }).collect()
}

pub fn parse(text: &str) -> Settings {
    let mut out = Settings::new();
    for l in text.lines() {
        let l = l.trim();
        let (k, v) = match l.split_once(' ') { Some((k, v)) => (k, Some(v.trim())), None => (l, None) };
        let ok = match takes_value(k) { Some(true) => v.is_some(), Some(false) => v.is_none(), None => INFO_OPTS.contains(&k) && v.is_some() };
        if ok { set(&mut out, k, v); }
    }
    out
}

pub fn splice(args: &[String], host: &Settings) -> Vec<String> {
    let mut out = Vec::with_capacity(args.len() + 2 * host.len());
    let mut i = 0;
    while i < args.len() {
        match takes_value(&args[i]) {
            Some(true) => i += 2,
            Some(false) => i += 1,
            None => { out.push(args[i].clone()); i += 1; }
        }
    }
    for (k, v) in host.iter().filter(|(k, _)| takes_value(k).is_some()) {
        out.push(k.clone());
        if let Some(v) = v { out.push(v.clone()); }
    }
    out
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CarBook {
    pub set: Vec<String>,
    pub taken: Vec<String>,
    pub given: Vec<(std::net::SocketAddr, String)>,
}

impl CarBook {
    pub fn new(set: &[&str], host_car: &str) -> CarBook {
        let set: Vec<String> = set.iter().map(|c| c.to_string()).collect();
        let host = set.iter().find(|c| c.eq_ignore_ascii_case(host_car)).cloned().unwrap_or_else(|| host_car.to_string());
        CarBook { set, taken: vec![host], given: Vec::new() }
    }

    fn busy(&self, car: &str) -> bool { self.taken.iter().chain(self.given.iter().map(|g| &g.1)).any(|t| t.eq_ignore_ascii_case(car)) }

    pub fn assign(&mut self, who: std::net::SocketAddr, want: &str) -> String {
        if let Some(g) = self.given.iter().find(|g| g.0 == who) { return g.1.clone(); }
        let mine = self.set.iter().find(|c| c.eq_ignore_ascii_case(want.trim())).cloned();
        let free = self.set.iter().find(|c| !self.busy(c)).cloned();
        let pick = match mine {
            Some(c) if !self.busy(&c) => c,
            m => free.or(m).or_else(|| self.set.iter().find(|c| !self.taken.first().is_some_and(|h| h.eq_ignore_ascii_case(c))).cloned()).unwrap_or_else(|| want.to_string()),
        };
        self.given.push((who, pick.clone()));
        pick
    }

    pub fn skip(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for (_, c) in &self.given { if !out.iter().any(|o| o.eq_ignore_ascii_case(c)) && !self.taken.first().is_some_and(|h| h.eq_ignore_ascii_case(c)) { out.push(c.clone()); } }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sv(v: &[&str]) -> Vec<String> { v.iter().map(|s| s.to_string()).collect() }

    #[test]
    fn the_hosts_race_replaces_the_joiners_and_its_car_stays() {
        let host = from_args(&sv(&["racer", "--track", "zandvort", "--laps", "3", "--ai", "7", "--set", "55", "--car", "55s0", "--qual", "--host", "47700", "--ai-pct", "60"]));
        assert_eq!(get(&host, "--laps"), Some("3"));
        assert!(has(&host, "--qual") && get(&host, "--car").is_none());
        let mut h = host.clone(); set(&mut h, "--host-name", Some("Ann")); set(&mut h, "--field-car", Some("55s0"));
        let back = parse(&to_text(&h));
        assert_eq!(back, h);
        let j = splice(&sv(&["racer", "--track", "monza", "--laps", "1", "--ai", "3", "--car", "55s5", "--join", "10.0.0.1:47700", "--wet", "4", "--name", "Bo"]), &back);
        let s = j.join(" ");
        assert!(s.contains("--car 55s5") && s.contains("--join 10.0.0.1:47700") && s.contains("--name Bo"), "{s}");
        assert!(s.contains("--track zandvort") && s.contains("--laps 3") && s.contains("--ai 7") && s.contains("--set 55") && s.contains("--qual") && s.contains("--field-car 55s0"), "{s}");
        assert!(!s.contains("monza") && !s.contains("--laps 1") && !s.contains("--wet") && !s.contains("--host-name"), "{s}");
    }

    #[test]
    fn every_joiner_gets_a_car_no_one_else_has() {
        let a = |p: u16| std::net::SocketAddr::from(([127, 0, 0, 1], p));
        let set = ["55s0", "55s1", "55s2", "55s3", "55s4", "55s5", "55s6", "55s7", "55s8"];
        let mut b = CarBook::new(&set, "55S0");
        assert_eq!(b.assign(a(1), "55s5"), "55s5");
        assert_eq!(b.assign(a(2), "55s0"), "55s1");
        assert_eq!(b.assign(a(3), "55s5"), "55s2");
        assert_eq!(b.assign(a(1), "55s7"), "55s5");
        assert_eq!(b.skip(), vec!["55s5", "55s1", "55s2"]);
        b.taken.extend(["55s3", "55s4", "55s6", "55s7"].map(String::from));
        assert_eq!(b.assign(a(4), "55s4"), "55s8");
        assert_eq!(b.assign(a(5), "55s4"), "55s4");
        let mut c = CarBook::new(&["Lotus", "Eagle"], "Lotus");
        assert_eq!(c.assign(a(1), "lotus"), "Eagle");
        assert_eq!(c.assign(a(2), "Mystery"), "Eagle");
    }

    #[test]
    fn unknown_lines_are_left_out() {
        let s = parse("--laps 3\n--car 55s1\nrm -rf /\n--qual\n--qual yes\n--humans 2\n");
        assert_eq!(s, vec![("--laps".to_string(), Some("3".to_string())), ("--qual".to_string(), None), ("--humans".to_string(), Some("2".to_string()))]);
    }
}
