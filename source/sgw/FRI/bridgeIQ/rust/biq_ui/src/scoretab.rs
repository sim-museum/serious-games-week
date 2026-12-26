// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::rooms::BoardRun;
use biq_core::models::*;
use biq_core::scoring::diff_to_imps;

pub const NAME_SLOTS: [&str; 6] = ["N", "E", "S", "W", "NS", "EW"];

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub board_number: i64,
    pub pavlicek: String,
    pub dealer: Seat,
    pub vul: Vulnerability,
    pub contract: Option<Contract>,
    pub declarer: Option<Seat>,
    pub tricks: i64,
    pub ns: i64,
    pub ew: i64,
    pub ns_system: String,
    pub ew_system: String,
    pub imps: Option<i32>,
    pub mp: Option<f64>,
    pub closed: bool,
    pub run: Option<BoardRun>,
}

pub fn dealer_vul(number: i64) -> (Seat, Vulnerability) {
    use Vulnerability::*;
    const V: [Vulnerability; 16] = [None, NS, EW, Both, NS, EW, Both, None, EW, Both, None, NS, Both, None, NS, EW];
    let i = (number - 1).rem_euclid(16) as usize;
    (((number - 1).rem_euclid(4)) as Seat, V[i])
}

impl Row {
    pub fn from_run(run: &BoardRun, closed: bool, dealer: Seat, vul: Vulnerability) -> Row {
        Row {
            board_number: run.board_number,
            pavlicek: run.pavlicek_id.clone(),
            dealer,
            vul,
            contract: run.contract,
            declarer: run.contract.map(|c| c.declarer),
            tricks: run.declarer_tricks,
            ns: run.ns_score,
            ew: run.ew_score,
            ns_system: if run.ns_system.is_empty() { "BEN-NN".into() } else { run.ns_system.clone() },
            ew_system: if run.ew_system.is_empty() { "BEN-NN".into() } else { run.ew_system.clone() },
            imps: None,
            mp: None,
            closed,
            run: Some(run.clone()),
        }
    }

    pub fn has_played_run(&self) -> bool {
        self.run.as_ref().map(|r| r.played).unwrap_or(false)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Group {
    pub open: Option<usize>,
    pub closed: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Imp,
    Mp,
    CrossImp,
    ThreeWay,
}

impl View {
    pub const ALL: [View; 4] = [View::Imp, View::Mp, View::CrossImp, View::ThreeWay];
    pub fn label(self) -> &'static str {
        match self {
            View::Imp => "Teams IMP (open vs closed)",
            View::Mp => "Pairs MP",
            View::CrossImp => "Cross-IMP",
            View::ThreeWay => "3-way Teams",
        }
    }
    pub fn heads(self) -> (&'static str, &'static str) {
        match self {
            View::Imp => ("Open IMP", "Closed IMP"),
            View::Mp => ("Open MP", "Closed MP"),
            View::CrossImp => ("Open xIMP", "Closed xIMP"),
            View::ThreeWay => ("Open IMP-3w", "Closed IMP-3w"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Metric {
    None,
    Int(i64),
    Float(f64),
}

impl Metric {
    pub fn text(self) -> String {
        match self {
            Metric::None => String::new(),
            Metric::Int(v) => format!("{v:+}"),
            Metric::Float(v) => format!("{v:+.1}"),
        }
    }
    pub fn sign(self) -> i32 {
        let v = match self {
            Metric::None => return 0,
            Metric::Int(v) => v as f64,
            Metric::Float(v) => v,
        };
        if v > 0.0 { 1 } else if v < 0.0 { -1 } else { 0 }
    }
}

pub fn round_py(v: f64, nd: i32) -> f64 {
    let k = 10f64.powi(nd);
    let x = v * k;
    let f = x - x.trunc();
    let r = if f.abs() == 0.5 { 2.0 * (x / 2.0).round() } else { x.round() };
    r / k
}

const IMP_TABLE: [(i64, i64); 25] = [
    (20, 0), (50, 1), (90, 2), (130, 3), (170, 4), (220, 5), (270, 6), (320, 7), (370, 8), (430, 9), (500, 10), (600, 11), (750, 12), (900, 13),
    (1100, 14), (1300, 15), (1500, 16), (1750, 17), (2000, 18), (2250, 19), (2500, 20), (3000, 21), (3500, 22), (4000, 23), (i64::MAX, 24),
];

#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    pub method: String,
    pub date: String,
    pub names: [String; 6],
    pub comments: Vec<String>,
    pub rows: Vec<Row>,
    pub field: std::collections::BTreeMap<i64, Vec<i64>>,
}

impl Default for Table {
    fn default() -> Self {
        Table { method: "Teams".into(), date: String::new(), names: Default::default(), comments: vec![], rows: vec![], field: Default::default() }
    }
}

fn py_strip(s: &str) -> &str {
    s.trim()
}

pub fn parse_contract(s: &str, declarer: Seat) -> Option<Contract> {
    let s = s.trim();
    let mut ch = s.chars();
    let level = ch.next()?.to_digit(10)? as u8;
    if !(1..=7).contains(&level) {
        return None;
    }
    let rest: String = ch.collect();
    let (suit, tail) = if let Some(t) = rest.strip_prefix("NT") {
        (NOTRUMP, t)
    } else {
        let c = rest.chars().next()?;
        if !"SHDC".contains(c) {
            return None;
        }
        (suit_from_char(c)?, &rest[1..])
    };
    let (doubled, redoubled) = match tail {
        "" => (false, false),
        "X" => (true, false),
        "XX" => (false, true),
        _ => return None,
    };
    Some(Contract { level, suit, doubled, redoubled, declarer })
}

impl Table {
    pub fn recalc(&mut self) {
        match self.method.as_str() {
            "Pairs" => {
                let mut by_board: std::collections::BTreeMap<i64, Vec<i64>> = Default::default();
                for r in &self.rows {
                    by_board.entry(r.board_number).or_default().push(r.ns);
                }
                for (b, f) in &self.field {
                    by_board.entry(*b).or_default().extend(f.iter().copied());
                }
                for r in &mut self.rows {
                    let scores = &by_board[&r.board_number];
                    let better = scores.iter().filter(|&&s| r.ns > s).count() as f64;
                    let equal = scores.iter().filter(|&&s| r.ns == s).count() as f64 - 1.0;
                    r.mp = Some(better + equal / 2.0);
                }
            }
            "Teams" => {
                let mut groups: std::collections::BTreeMap<i64, (Option<usize>, Option<usize>)> = Default::default();
                for (i, r) in self.rows.iter().enumerate() {
                    let g = groups.entry(r.board_number).or_default();
                    if r.closed {
                        g.1 = Some(i);
                    } else if g.0.is_none() {
                        g.0 = Some(i);
                    } else {
                        g.1 = Some(i);
                    }
                }
                for r in &mut self.rows {
                    r.imps = None;
                }
                for (_, (o, c)) in groups {
                    if let (Some(o), Some(c)) = (o, c) {
                        let imps = diff_to_imps(self.rows[o].ns - self.rows[c].ns);
                        self.rows[o].imps = Some(imps);
                        self.rows[c].imps = Some(-imps);
                    }
                }
            }
            _ => {}
        }
    }

    pub fn ns_mp_total(&self) -> f64 {
        self.groups().iter().filter_map(|g| g.open).filter_map(|i| self.rows[i].mp).sum()
    }

    pub fn to_qss(&self) -> String {
        let mut l: Vec<String> = vec!["# BridgeIQ score sheet".into(), ".version = 17.1".into(), format!(".date = {}", self.date), format!("scoring.method = {}", self.method)];
        for c in &self.comments {
            l.push(format!("# {c}"));
        }
        for (slot, name) in NAME_SLOTS.iter().zip(&self.names) {
            if !name.is_empty() {
                l.push(format!("player.{slot} = {name}"));
            }
        }
        l.push(String::new());
        for (i, r) in self.rows.iter().enumerate() {
            let i = i + 1;
            l.push(format!("board.{i}.number = {}", r.board_number));
            l.push(format!("board.{i}.pavlicek = {}", r.pavlicek));
            if let Some(c) = &r.contract {
                l.push(format!("board.{i}.contract = {}", c.to_str()));
                l.push(format!("board.{i}.declarer = {}", r.declarer.map(|d| seat_to_char(d).to_string()).unwrap_or_default()));
            }
            l.push(format!("board.{i}.tricks = {}", r.tricks));
            l.push(format!("board.{i}.ns_score = {}", r.ns));
            l.push(format!("board.{i}.ew_score = {}", r.ew));
            l.push(format!("board.{i}.ns_system = {}", r.ns_system));
            l.push(format!("board.{i}.ew_system = {}", r.ew_system));
            if let Some(v) = r.imps {
                l.push(format!("board.{i}.imps = {v}"));
            }
            if let Some(v) = r.mp {
                l.push(format!("board.{i}.mp = {v:?}"));
            }
            l.push(String::new());
        }
        l.join("\n")
    }

    pub fn from_qss(text: &str) -> Result<Table, String> {
        let mut t = Table::default();
        let mut boards: Vec<(String, std::collections::BTreeMap<String, String>)> = vec![];
        for line in text.lines() {
            let line = py_strip(line);
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else { continue };
            let (key, value) = (py_strip(key), py_strip(value));
            if key == "scoring.method" {
                if ["Rubber", "Chicago", "Pairs", "Teams"].contains(&value) {
                    t.method = value.to_string();
                }
            } else if key == ".date" {
                t.date = value.to_string();
            } else if key.starts_with("player.") {
                let slot = key.split_once('.').map(|x| x.1).unwrap_or("").trim().to_uppercase();
                if let Some(i) = NAME_SLOTS.iter().position(|s| *s == slot) {
                    t.names[i] = value.to_string();
                }
            } else if key.starts_with("board.") {
                let parts: Vec<&str> = key.split('.').collect();
                if parts.len() == 3 {
                    let (idx, field) = (parts[1], parts[2]);
                    let pos = match boards.iter().position(|(i, _)| i == idx) {
                        Some(p) => p,
                        None => {
                            boards.push((idx.to_string(), Default::default()));
                            boards.len() - 1
                        }
                    };
                    boards[pos].1.insert(field.to_string(), value.to_string());
                }
            }
        }
        let mut keyed: Vec<(i64, std::collections::BTreeMap<String, String>)> = vec![];
        for (idx, d) in boards {
            let n: i64 = idx.trim().parse().map_err(|_| format!("board index {idx:?} is not a number"))?;
            keyed.push((n, d));
        }
        keyed.sort_by_key(|(n, _)| *n);
        let int = |d: &std::collections::BTreeMap<String, String>, k: &str| -> Result<i64, String> {
            match d.get(k) {
                None => Ok(0),
                Some(v) => v.trim().parse::<i64>().map_err(|_| format!("{k} = {v:?} is not a number")),
            }
        };
        for (_, d) in keyed {
            let board_number = int(&d, "number")?;
            let (dealer, vul) = dealer_vul(board_number);
            let declarer = d.get("declarer").and_then(|s| s.trim().chars().next()).and_then(seat_from_char).unwrap_or(NORTH);
            let contract = d.get("contract").and_then(|c| parse_contract(c, declarer));
            t.rows.push(Row {
                board_number,
                pavlicek: d.get("pavlicek").cloned().unwrap_or_default(),
                dealer,
                vul,
                contract,
                declarer: contract.map(|c| c.declarer),
                tricks: int(&d, "tricks")?,
                ns: int(&d, "ns_score")?,
                ew: int(&d, "ew_score")?,
                ns_system: d.get("ns_system").cloned().unwrap_or_else(|| "BEN-NN".into()),
                ew_system: d.get("ew_system").cloned().unwrap_or_else(|| "BEN-NN".into()),
                imps: match d.get("imps") {
                    Some(v) => Some(v.trim().parse::<i32>().map_err(|_| format!("imps = {v:?} is not a number"))?),
                    None => None,
                },
                mp: match d.get("mp") {
                    Some(v) => Some(v.trim().parse::<f64>().map_err(|_| format!("mp = {v:?} is not a number"))?),
                    None => None,
                },
                closed: false,
                run: None,
            });
        }
        Ok(t)
    }

    pub fn groups(&self) -> Vec<Group> {
        let mut groups: Vec<Group> = vec![];
        let mut latest: std::collections::HashMap<i64, usize> = Default::default();
        for (i, r) in self.rows.iter().enumerate() {
            let g = match latest.get(&r.board_number) {
                Some(&g) if r.closed || !(groups[g].open.is_some() && groups[g].closed.is_some()) => g,
                _ => {
                    groups.push(Group::default());
                    latest.insert(r.board_number, groups.len() - 1);
                    groups.len() - 1
                }
            };
            if r.closed {
                groups[g].closed = Some(i);
            } else if groups[g].open.is_none() {
                groups[g].open = Some(i);
            } else {
                groups[g].closed = Some(i);
            }
        }
        groups
    }

    pub fn ns_imps_total(&self) -> i64 {
        self.groups().iter().filter_map(|g| g.open).filter_map(|i| self.rows[i].imps).map(|v| v as i64).sum()
    }

    pub fn ns_total(&self) -> i64 {
        self.rows.iter().map(|r| r.ns).sum()
    }

    pub fn cross_imps_for(&self, i: usize) -> Option<f64> {
        let r = &self.rows[i];
        let same: Vec<usize> = (0..self.rows.len()).filter(|&j| self.rows[j].board_number == r.board_number).collect();
        if same.len() < 2 {
            return None;
        }
        let others: Vec<&Row> = same.iter().filter(|&&j| j != i).map(|&j| &self.rows[j]).collect();
        let avg = others.iter().map(|o| o.ns as f64).sum::<f64>() / others.len() as f64;
        let diff = r.ns as f64 - avg;
        let sign = if diff >= 0.0 { 1.0 } else { -1.0 };
        let ad = diff.abs();
        for (k, &(th, imps)) in IMP_TABLE.iter().enumerate() {
            if ad < th as f64 {
                let (pt, pi) = if k == 0 { (0, 0) } else { IMP_TABLE[k - 1] };
                let span = (th - pt).max(1) as f64;
                let frac = (ad - pt as f64) / span;
                let interp = pi as f64 + frac * (imps - pi) as f64;
                return Some(sign * round_py(interp, 2));
            }
        }
        Some(sign * 24.0)
    }

    pub fn metric(&self, i: usize, view: View) -> Metric {
        let r = &self.rows[i];
        match view {
            View::Imp => r.imps.map(|v| Metric::Int(v as i64)).unwrap_or(Metric::None),
            View::Mp => r.mp.map(Metric::Float).unwrap_or(Metric::None),
            View::CrossImp => self.cross_imps_for(i).map(Metric::Float).unwrap_or(Metric::None),
            View::ThreeWay => {
                let imps: Vec<i32> = (0..self.rows.len()).filter(|&j| j != i && self.rows[j].board_number == r.board_number).map(|j| diff_to_imps(r.ns - self.rows[j].ns)).collect();
                if imps.is_empty() {
                    Metric::None
                } else {
                    Metric::Float(round_py(imps.iter().sum::<i32>() as f64 / imps.len() as f64, 1))
                }
            }
        }
    }

    pub fn board_pairs(&self) -> Vec<(i64, i64, i64)> {
        self.groups().iter().filter_map(|g| Some((self.rows[g.open?].board_number, self.rows[g.open?].ns, self.rows[g.closed?].ns))).collect()
    }
}

pub fn contract_cell(r: &Row) -> String {
    let (c, diff) = match &r.contract {
        None => ("Pass".to_string(), String::new()),
        Some(c) => {
            let decl = r.declarer.map(|d| seat_to_char(d).to_string()).unwrap_or_default();
            let d = r.tricks - c.target_tricks() as i64;
            (format!("{decl} {}", c.to_str()), if d > 0 { format!("+{d}") } else if d == 0 { "=".to_string() } else { d.to_string() })
        }
    };
    format!("{c} {diff}")
}

pub fn board_cell(r: &Row) -> String {
    let (d, v) = (r.dealer, r.vul);
    format!("{}  Dlr {}  Vul {}", r.board_number, seat_to_char(d), v.value()).trim().to_string()
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

pub fn export_html(t: &Table) -> String {
    let teams = t.method == "Teams";
    let pairs = t.method == "Pairs";
    let mut h: Vec<String> = vec![
        "<!DOCTYPE html>".into(),
        "<html><head>".into(),
        "<title>BridgeIQ Scoring Table</title>".into(),
        "<style>".into(),
        "body { font-family: Arial, sans-serif; margin: 20px; }".into(),
        "table { border-collapse: collapse; width: 100%; }".into(),
        "th, td { border: 1px solid #ddd; padding: 8px; text-align: center; }".into(),
        "th { background-color: #4CAF50; color: white; }".into(),
        "tr:nth-child(even) { background-color: #f2f2f2; }".into(),
        ".positive { color: green; }".into(),
        ".negative { color: red; }".into(),
        "</style>".into(),
        "</head><body>".into(),
        "<h1>BridgeIQ Scoring Table</h1>".into(),
        format!("<p>Scoring: {}</p>", t.method),
        format!("<p>Boards: {}</p>", t.rows.len()),
    ];
    if t.names.iter().any(|n| !n.is_empty()) {
        let labels = ["North", "East", "South", "West", "N/S team", "E/W team"];
        let parts: Vec<String> = labels.iter().zip(&t.names).filter(|(_, n)| !n.is_empty()).map(|(l, n)| format!("{l}: {}", esc(n))).collect();
        h.push(format!("<p>{}</p>", parts.join(", ")));
    }
    h.push("<table>".into());
    h.push("<tr><th>Board</th><th>Contract</th><th>By</th><th>Result</th><th>N/S</th><th>E/W</th>".into());
    if teams {
        h.push("<th>IMPs</th>".into());
    } else if pairs {
        h.push("<th>MP</th>".into());
    }
    h.push("</tr>".into());
    let cls = |v: i64| if v > 0 { "positive" } else if v < 0 { "negative" } else { "" };
    for r in &t.rows {
        let contract = r.contract.map(|c| c.to_str()).unwrap_or_else(|| "Passed".into());
        let declarer = r.declarer.map(|d| seat_to_char(d).to_string()).unwrap_or_default();
        let result = if r.contract.is_some() { r.tricks.to_string() } else { String::new() };
        h.push("<tr>".into());
        h.push(format!("<td>{}</td>", r.board_number));
        h.push(format!("<td>{contract}</td>"));
        h.push(format!("<td>{declarer}</td>"));
        h.push(format!("<td>{result}</td>"));
        h.push(format!("<td class='{}'>{}</td>", cls(r.ns), r.ns));
        h.push(format!("<td class='{}'>{}</td>", cls(r.ew), r.ew));
        if teams {
            match r.imps {
                Some(i) => h.push(format!("<td class='{}'>{:+}</td>", cls(i as i64), i)),
                None => h.push("<td></td>".into()),
            }
        } else if pairs {
            match r.mp {
                Some(m) => h.push(format!("<td>{m:.1}</td>")),
                None => h.push("<td></td>".into()),
            }
        }
        h.push("</tr>".into());
    }
    h.extend(["</table>".into(), "<p><em>Generated by BridgeIQ</em></p>".into(), "</body></html>".into()]);
    h.join("\n")
}

pub fn next_match_name(dir: &std::path::Path) -> String {
    let mut best = 0u32;
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().into_owned();
            if let Some(num) = n.strip_prefix("match-").and_then(|r| r.strip_suffix(".qss")).and_then(|d| d.parse::<u32>().ok()) {
                best = best.max(num);
            }
        }
    }
    format!("match-{:03}.qss", best + 1)
}

pub fn today() -> String {
    let p = iq_common::localtime::local_now();
    format!("{:04}-{:02}-{:02}", p[0], p[1], p[2])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contract_round_trip() {
        for s in ["1C", "2D", "3H", "4S", "7NT", "4SX", "3NTXX"] {
            let c = parse_contract(s, EAST).unwrap();
            assert_eq!(c.to_str(), s);
        }
        assert!(parse_contract("8S", NORTH).is_none());
        assert!(parse_contract("", NORTH).is_none());
        assert!(parse_contract("2H?", NORTH).is_none());
    }

    #[test]
    fn dealer_cycle() {
        assert_eq!(dealer_vul(1), (NORTH, Vulnerability::None));
        assert_eq!(dealer_vul(2), (EAST, Vulnerability::NS));
        assert_eq!(dealer_vul(16), (WEST, Vulnerability::EW));
        assert_eq!(dealer_vul(17), (NORTH, Vulnerability::None));
    }

    #[test]
    fn py_round() {
        assert_eq!(round_py(0.25, 1), 0.2);
        assert_eq!(round_py(0.125, 2), 0.12);
        assert_eq!(round_py(2.5, 0), 2.0);
    }
}
