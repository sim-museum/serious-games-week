// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::{BTreeMap, BTreeSet};

use regex::Regex;

use crate::analyser::{Replay, py_sum};
use crate::scene::*;

pub const CAR_COLOURS: [&str; 8] = ["#e8443a", "#2f7fd8", "#3aa655", "#d89a2f", "#8e5bd0", "#2fb7b7", "#c75b9b", "#7a7a7a"];
pub const CHART_COLOURS: [&str; 9] = ["#2a78d6", "#eb6834", "#1baf7a", "#eda100", "#e87ba4", "#008300", "#6250d6", "#e34948", "#8a4b16"];
pub const CHART_BG: &str = "#1f3f8f";
pub const CHART_LEAD: &str = "#5a5e66";
pub const CHART_LAPPED: &str = "#b9bcc2";
pub const CHART_INK: &str = "#ffffff";
const RETIRE_STILL_S: f64 = 15.0;
const PLAYER_STILL_S: f64 = 3.0;
const STILL_M: f64 = 10.0;
const GONE_LANE: f64 = 500.0;

pub fn crossings(rep: &Replay) -> Vec<Vec<f64>> {
    let n = rep.h.ncar;
    let mut by: Vec<BTreeMap<i64, f64>> = vec![Default::default(); n];
    for lp in &rep.laps {
        by[lp.car].insert(lp.num, lp.t1);
    }
    for c in 0..n {
        let lap = rep.cars[c].get("lap").unwrap();
        for k in 1..rep.n {
            if lap[k] == lap[k - 1] + 1.0 {
                let m = lap[k] as i64;
                if m >= 1 {
                    by[c].entry(m).or_insert(rep.t[k]);
                }
            }
        }
    }
    by.iter()
        .map(|b| {
            let mut ts = vec![];
            let mut m = 1;
            while let Some(t) = b.get(&m) {
                ts.push(*t);
                m += 1;
            }
            ts
        })
        .collect()
}

pub fn lap_durations(rep: &Replay) -> Vec<Vec<f64>> {
    let n = rep.h.ncar;
    let mut by: Vec<BTreeMap<i64, f64>> = vec![Default::default(); n];
    for lp in &rep.laps {
        if let Some(t) = lp.time {
            by[lp.car].insert(lp.num, t);
        }
    }
    by.iter()
        .map(|b| {
            let mut ds = vec![];
            let mut m = 1;
            while let Some(t) = b.get(&m) {
                ds.push(*t);
                m += 1;
            }
            ds
        })
        .collect()
}

pub fn race_history(rep: &Replay) -> (Option<usize>, Vec<Vec<(i64, f64)>>) {
    let dur = lap_durations(rep);
    if dur.iter().all(|d| d.is_empty()) {
        return (None, vec![]);
    }
    let key = |c: usize| (-(dur[c].len() as i64), if dur[c].is_empty() { 1e18 } else { py_sum(dur[c].iter().copied()) });
    let mut win = 0;
    for c in 1..rep.h.ncar {
        let (a, b) = (key(c), key(win));
        if a.0 < b.0 || (a.0 == b.0 && a.1 < b.1) {
            win = c;
        }
    }
    let avg = py_sum(dur[win].iter().copied()) / dur[win].len() as f64;
    let hist = dur
        .iter()
        .map(|ds| {
            let mut t = 0.0;
            ds.iter()
                .enumerate()
                .map(|(i, d)| {
                    let k = i as i64 + 1;
                    t += d;
                    (k, t - k as f64 * avg)
                })
                .collect()
        })
        .collect();
    (Some(win), hist)
}

pub fn lap_positions(rep: &Replay, cums: &[Vec<f64>]) -> Vec<Vec<(i64, i64)>> {
    let n = rep.h.ncar;
    let cr = crossings(rep);
    let nl = cr.iter().map(|x| x.len()).max().unwrap_or(0);
    let mut pos: Vec<Vec<(i64, i64)>> = vec![vec![]; n];
    for k in 0..nl {
        let mut done: Vec<(f64, usize)> = (0..n).filter(|c| cr[*c].len() > k).map(|c| (cr[c][k], c)).collect();
        done.sort_by(|a, b| a.partial_cmp(b).unwrap());
        for (p, (_t, c)) in done.iter().enumerate() {
            pos[*c].push((k as i64 + 1, p as i64 + 1));
        }
    }
    let mut start: Vec<usize> = (0..n).collect();
    let key = |c: usize| -(cums[c].first().copied().unwrap_or(-1e18));
    start.sort_by(|a, b| key(*a).partial_cmp(&key(*b)).unwrap());
    for (p, c) in start.iter().enumerate() {
        pos[*c].insert(0, (0, p as i64 + 1));
    }
    pos
}

pub fn car_labels(cst: &str, set: &str) -> BTreeMap<String, String> {
    let blocks = Regex::new(r"(?s)\[Car(\d+)\](.*?)(?:\n\[|\z)").unwrap();
    let name = Regex::new(r"(?mi)^\s*Name\s*=\s*(.*?)\s*$").unwrap();
    blocks
        .captures_iter(cst)
        .map(|m| {
            let nm = name.captures(&m[2]).map(|x| x[1].to_string()).filter(|s| !s.is_empty());
            (format!("{set}s{}", m[1].parse::<i64>().unwrap_or(0)), nm.unwrap_or_else(|| format!("car {}", &m[1])))
        })
        .collect()
}

pub fn display_names(rep: &Replay, labels: &BTreeMap<String, String>) -> Vec<String> {
    let re = Regex::new(r"^(.*?) \((\d\ds\d+)\)$").unwrap();
    let ncar = rep.h.ncar;
    (0..ncar)
        .map(|c| {
            let nm = rep.h.names.get(c).cloned().unwrap_or_else(|| format!("car {c}"));
            if c == 0 {
                return "You".to_string();
            }
            match re.captures(&nm) {
                Some(m) => match labels.get(&m[2]) {
                    Some(l) => format!("{} ({})", &m[1], l),
                    None => m[1].to_string(),
                },
                None => nm,
            }
        })
        .collect()
}

fn session_cum(rep: &Replay, c: usize, k0: usize) -> Vec<f64> {
    let car = &rep.cars[c];
    let l = car.l;
    let s = if l > 0.0 { rep.h.laplen / l } else { 1.0 };
    let d = &car.dist;
    let lapc = car.get("lap").unwrap();
    let lap0 = if k0 > 0 { 0.0 } else { lapc[0] };
    let mut x = if lap0 == 0.0 && d[k0] > 0.5 * l { d[k0] - l } else { d[k0] + lap0 * l };
    let mut out = vec![x * s];
    for k in k0 + 1..rep.n {
        let step = (d[k] - d[k - 1] + 0.5 * l).rem_euclid(l) - 0.5 * l;
        x += step;
        out.push(x * s);
    }
    out
}

#[derive(Clone, Debug, Default)]
pub struct RaceChart {
    pub names: Vec<String>,
    pub nlaps: usize,
    pub grid: Vec<usize>,
    pub pos: Vec<Vec<(i64, i64)>>,
    pub lapped: Vec<BTreeSet<i64>>,
    pub nlapped: Vec<i64>,
    pub status: Vec<&'static str>,
    pub done: Vec<usize>,
    pub cross: Vec<Vec<f64>>,
    pub final_: Vec<usize>,
    pub laps_down: Vec<usize>,
    pub race_laps: i64,
    pub track: String,
    pub ncar: usize,
    pub lapped_cols: BTreeSet<i64>,
}

pub fn race_chart(rep: &Replay, labels: &BTreeMap<String, String>) -> Option<RaceChart> {
    let (n, l, nc) = (rep.n, rep.h.laplen, rep.h.ncar);
    if n < 2 || nc == 0 {
        return None;
    }
    let k0 = rep.restarts.iter().max().copied().unwrap_or(0);
    let t = &rep.t[k0..];
    let m = t.len();
    let cums: Vec<Vec<f64>> = (0..nc).map(|c| session_cum(rep, c, k0)).collect();
    let gone: Vec<Option<usize>> = (0..nc)
        .map(|c| {
            let lane = if c > 0 { rep.cars[c].get("lane") } else { None };
            lane.and_then(|lane| if lane.is_empty() { None } else { (k0..n).find(|k| lane[*k].abs() > GONE_LANE).map(|k| k - k0) })
        })
        .collect();
    let mut cross: Vec<Vec<f64>> = vec![];
    for c in 0..nc {
        let cu = &cums[c];
        let mut ts = vec![];
        let mut lap = 1.0;
        let end = gone[c].unwrap_or(m);
        for k in 1..end {
            while cu[k] >= lap * l && cu[k - 1] < cu[k] {
                let f = if cu[k - 1] < lap * l { (lap * l - cu[k - 1]) / (cu[k] - cu[k - 1]) } else { 0.0 };
                ts.push(t[k - 1] + f.clamp(0.0, 1.0).max(0.0) * (t[k] - t[k - 1]));
                lap += 1.0;
            }
        }
        cross.push(ts);
    }
    let race_laps = rep.h.race_laps as i64;
    let flag_t = if race_laps > 0 { cross.iter().filter(|x| x.len() as i64 >= race_laps).map(|x| x[race_laps as usize - 1]).fold(None, |a: Option<f64>, v| Some(a.map_or(v, |a| a.min(v)))) } else { None };
    let mut flagged = vec![false; nc];
    for c in 0..nc {
        if let Some(ft) = flag_t {
            if let Some(j) = cross[c].iter().position(|tc| *tc >= ft - 1e-9) {
                cross[c].truncate(j + 1);
                flagged[c] = true;
            }
        }
    }
    let done: Vec<usize> = cross.iter().map(|x| x.len()).collect();
    let nl = *done.iter().max().unwrap();
    let mut grid: Vec<usize> = (0..nc).collect();
    grid.sort_by(|a, b| (-cums[*a][0]).partial_cmp(&(-cums[*b][0])).unwrap());
    let mut pos: Vec<Vec<(i64, i64)>> = (0..nc).map(|c| vec![(0, grid.iter().position(|g| *g == c).unwrap() as i64 + 1)]).collect();
    let mut lapped: Vec<BTreeSet<i64>> = vec![Default::default(); nc];
    let mut nlapped = vec![0i64; nl + 1];
    for lap in 1..=nl {
        let lead_next = (0..nc).filter(|c| done[*c] > lap).map(|c| cross[c][lap]).fold(None, |a: Option<f64>, v| Some(a.map_or(v, |a| a.min(v))));
        let mut order: Vec<(f64, usize)> = (0..nc).filter(|c| done[*c] >= lap).map(|c| (cross[c][lap - 1], c)).collect();
        order.sort_by(|a, b| a.partial_cmp(b).unwrap());
        for (p, (tc, c)) in order.iter().enumerate() {
            pos[*c].push((lap as i64, p as i64 + 1));
            if lead_next.is_some_and(|ln| *tc > ln) {
                lapped[*c].insert(lap as i64);
                nlapped[lap] += 1;
            }
        }
    }
    let still = |c: usize, secs: f64| -> bool {
        let cu = &cums[c];
        let kw = (0..m).rev().find(|k| t[m - 1] - t[*k] >= secs);
        kw.is_some_and(|kw| cu[m - 1] - cu[kw] < STILL_M)
    };
    let mut status: Vec<&'static str> = vec![];
    for c in 0..nc {
        let others = (0..nc).any(|o| o != c && gone[o].is_none() && !still(o, PLAYER_STILL_S));
        let st = if flagged[c] {
            "F"
        } else if gone[c].is_some() {
            "DNF"
        } else if c == 0 {
            if race_laps != 0 || (still(0, PLAYER_STILL_S) && others) { "DNF" } else { "" }
        } else if still(c, RETIRE_STILL_S) && others {
            "DNF"
        } else {
            ""
        };
        status.push(st);
    }
    let key = |c: usize| -> (i32, f64, f64) {
        if status[c] == "F" { (0, -(done[c] as f64), *cross[c].last().unwrap()) } else { (1, -cums[c][m - 1], 0.0) }
    };
    let mut final_: Vec<usize> = (0..nc).collect();
    final_.sort_by(|a, b| key(*a).partial_cmp(&key(*b)).unwrap());
    let laps_down = done.iter().map(|d| nl.saturating_sub(*d)).collect();
    let lapped_cols = (0..=nl as i64).filter(|k| nlapped[*k as usize] != 0).collect();
    Some(RaceChart { names: display_names(rep, labels), nlaps: nl, grid, pos, lapped, nlapped, status, done, cross, final_, laps_down, race_laps, track: rep.h.track.clone(), ncar: nc, lapped_cols })
}

fn flag(p: &mut Painter, x: f64, y: f64, w: f64, h: f64) {
    p.no_pen();
    let (cw, chh) = (w / 4.0, h / 3.0);
    for i in 0..4 {
        for j in 0..3 {
            p.set_brush(if (i + j) % 2 == 0 { "#ffffff" } else { "#000000" });
            p.rect([x + i as f64 * cw, y + j as f64 * chh, cw, chh]);
        }
    }
    p.no_brush();
    p.set_pen("#ffffff", 1.0);
    p.rect([x, y, w, h]);
}

const AL_L_VC: u32 = ALIGN_LEFT | ALIGN_VCENTER;
const AL_R_VC: u32 = ALIGN_RIGHT | ALIGN_VCENTER;

pub fn draw_race_chart(p: &mut Painter, rect: Rect, ch: Option<&RaceChart>, track_name: &str) {
    p.save();
    let (w, h, x0, y0) = (rect[2], rect[3], rect[0], rect[1]);
    p.fill_rect(rect, CHART_BG);
    let fs = 7.0f64.max((w / 70.0).min(h / 40.0).min(11.0));
    p.set_pen(CHART_INK, 1.0);
    p.set_font(fs, true);
    let mut title = "Sim Racing \u{2014} race chart".to_string();
    if !track_name.is_empty() {
        title += &format!(" \u{b7} {track_name}");
    }
    if let Some(c) = ch {
        if c.race_laps != 0 {
            title += &format!(" \u{b7} {} lap{}", c.race_laps, if c.race_laps != 1 { "s" } else { "" });
        }
    }
    p.text_r([x0, y0 + 0.4 * fs, w, 2.2 * fs], ALIGN_CENTER, &title);
    let Some(ch) = ch else {
        p.set_font(fs, false);
        p.text_r(rect, ALIGN_CENTER, "The recording is too short.");
        p.restore();
        return;
    };
    let nc = ch.ncar;
    let nl = ch.nlaps.max(1);
    let names = &ch.names;
    p.set_font(fs, false);
    let mut listw = names.iter().map(|nm| p.advance(&format!("{nc}. ")) + p.advance(nm)).fold(0.0, f64::max) + 3.2 * fs + 10.0;
    listw = listw.min(0.42 * w);
    let endw = names.iter().map(|nm| p.advance(nm.split(" (").next().unwrap())).fold(0.0, f64::max) + 1.5 * fs;
    let panel = [x0 + listw + 8.0, y0 + 4.6 * fs, w - listw - 16.0 - endw, h - 4.6 * fs - 5.4 * fs];
    if panel[2] < 40.0 || panel[3] < 40.0 {
        p.restore();
        return;
    }
    let (pl, pt_, pw, ph) = (panel[0], panel[1], panel[2], panel[3]);
    let pb = pt_ + ph;
    let (dx, dy) = (pw / (nl as f64 + 1.0), ph / nc as f64);
    let xf = |lap: f64| pl + (lap + 0.5) * dx;
    let yf = |pos: f64| pt_ + (pos - 0.5) * dy;
    p.fill_rect(panel, CHART_LEAD);
    for lap in 1..=nl {
        let k = ch.nlapped.get(lap).copied().unwrap_or(0);
        if k != 0 {
            let ranked = (0..nc).filter(|c| ch.pos[*c].iter().any(|(l_, _)| *l_ == lap as i64)).count() as f64;
            let top = yf(ranked - k as f64 + 1.0) - dy / 2.0;
            p.fill_rect([xf(lap as f64) - dx / 2.0, top, dx, pb - top], CHART_LAPPED);
        }
    }
    p.set_pen("#000000/60", 1.0);
    for pos in 1..nc {
        let y = pt_ + pos as f64 * dy;
        p.line([pl, y], [pl + pw, y]);
    }
    p.set_pen(CHART_INK, 1.0);
    let need = p.advance("88") + 4.0;
    let step = [1usize, 2, 5, 10, 20, 50].into_iter().find(|s| dx * *s as f64 >= need).unwrap_or(50);
    p.text_r([pl - listw, pt_ - 2.2 * fs, listw - 6.0, 2.0 * fs], AL_R_VC, "Lap");
    for lap in 0..=nl {
        if lap % step == 0 {
            p.text_r([xf(lap as f64) - dx, pt_ - 2.2 * fs, 2.0 * dx, 2.0 * fs], ALIGN_CENTER, &if lap == 0 { "S".to_string() } else { lap.to_string() });
        }
    }
    for (i, &c) in ch.grid.iter().enumerate() {
        let y = yf(i as f64 + 1.0);
        let colr = CHART_COLOURS[c % CHART_COLOURS.len()];
        p.set_pen(CHART_INK, 1.0);
        p.set_font(fs, c == 0);
        p.text_r([x0 + 4.0, y - dy / 2.0, 2.2 * fs, dy], AL_R_VC, &format!("{}.", i + 1));
        let st = ch.status[c];
        let mx = x0 + 4.0 + 2.6 * fs;
        if st == "F" {
            flag(p, mx, y - 0.4 * fs, 1.2 * fs, 0.8 * fs);
        } else if st == "DNF" {
            p.set_pen("#ff8a80", 1.0);
            p.set_font(fs, false);
            p.text_r([mx - 0.2 * fs, y - dy / 2.0, 2.6 * fs, dy], ALIGN_VCENTER, "\u{2715}");
        }
        p.set_pen(colr, 3.0f64.max(0.45 * fs));
        let sx = mx + 1.6 * fs;
        p.line([sx, y], [sx + 1.0 * fs, y]);
        p.set_pen(CHART_INK, 1.0);
        p.set_font(fs, c == 0);
        let room = pl - sx - 1.4 * fs - 4.0;
        let nm = p.elided(&names[c], room.trunc());
        p.text_r([sx + 1.4 * fs, y - dy / 2.0, room, dy], AL_L_VC, &nm);
    }
    p.set_font(fs, false);
    p.text_r([x0 + 4.0, pb + 0.2 * fs, 2.2 * fs, 1.8 * fs], AL_R_VC, "Pos");
    let lw = 3.0f64.max((dx.min(dy) * 0.16).max(0.5 * fs));
    let order: Vec<usize> = (0..nc).filter(|c| *c != 0).chain(std::iter::once(0)).collect();
    p.save();
    p.clip([pl - lw, pt_ - lw, pw + 2.0 * lw, ph + 2.0 * lw]);
    for c in order {
        let ps = &ch.pos[c];
        let pts: Vec<Pt> = ps.iter().map(|(lap, q)| [xf(*lap as f64), yf(*q as f64)]).collect();
        p.no_brush();
        p.set_pen_round("#111111", lw + 2.5);
        p.path(&pts);
        p.set_pen_round(CHART_COLOURS[c % CHART_COLOURS.len()], lw);
        p.path(&pts);
        if ps.len() == 1 {
            p.point([xf(0.0), yf(ps[0].1 as f64)]);
        }
        if ch.status[c] == "DNF" {
            let (ex, ey) = (xf(ps.last().unwrap().0 as f64), yf(ps.last().unwrap().1 as f64));
            let r = 0.9 * lw + 2.0;
            p.set_pen("#ffffff", 2.0f64.max(lw * 0.45));
            p.line([ex - r, ey - r], [ex + r, ey + r]);
            p.line([ex - r, ey + r], [ex + r, ey - r]);
        }
    }
    p.restore();
    p.set_pen(CHART_INK, 1.0);
    for c in 0..nc {
        let (lap, q) = *ch.pos[c].last().unwrap();
        let txt = names[c].split(" (").next().unwrap().to_string() + &if ch.status[c] == "F" && ch.laps_down[c] != 0 { format!(" +{}L", ch.laps_down[c]) } else { String::new() };
        if lap == ch.nlaps as i64 && lap > 0 {
            p.set_font(fs, c == 0);
            p.text_r([pl + pw + 6.0, yf(q as f64) - dy / 2.0, endw + 40.0, dy], AL_L_VC, &txt);
        } else if ch.status[c] != "DNF" && lap > 0 {
            p.set_font(fs, false);
            p.set_pen(if ch.lapped_cols.contains(&(lap + 1)) { "#000000" } else { CHART_INK }, 1.0);
            let room = dx - lw - 4.0;
            let t2 = p.elided(&txt, room.trunc());
            p.text_r([xf(lap as f64) + lw + 3.0, yf(q as f64) - dy / 2.0, room, dy], AL_L_VC, &t2);
            p.set_pen(CHART_INK, 1.0);
        }
    }
    p.set_font(fs, false);
    let (ky, bs) = (pb + 2.4 * fs, 1.1 * fs);
    let keyw = 2.0 * (bs + 3.0) + 1.5 * fs + 6.0 * fs + 1.2 * fs + ["=On lead lap", "=Lapped", "=Finished", "=Retired / did not finish"].iter().map(|t| p.advance(t)).sum::<f64>();
    let mut kx = (x0 + 8.0).max(pl.min(x0 + w - 8.0 - keyw));
    for (colr, label) in [(CHART_LEAD, "=On lead lap"), (CHART_LAPPED, "=Lapped")] {
        p.fill_rect([kx, ky, bs, bs], colr);
        p.set_pen("#000000", 1.0);
        p.rect([kx, ky, bs, bs]);
        p.set_pen(CHART_INK, 1.0);
        p.text([kx + bs + 3.0, ky + bs - 1.0], label);
        kx += bs + 3.0 + p.advance(label) + 2.0 * fs;
    }
    flag(p, kx, ky + 0.1 * fs, 1.2 * fs, 0.8 * fs);
    p.set_pen(CHART_INK, 1.0);
    p.text([kx + 1.5 * fs, ky + bs - 1.0], "=Finished");
    kx += 1.5 * fs + p.advance("=Finished") + 2.0 * fs;
    p.set_pen("#ff8a80", 1.0);
    p.text([kx, ky + bs - 1.0], "\u{2715}");
    p.set_pen(CHART_INK, 1.0);
    p.text([kx + 1.2 * fs, ky + bs - 1.0], "=Retired / did not finish");
    p.restore();
}

pub struct Axes {
    r: Rect,
    x0: f64,
    x1: f64,
    y0: f64,
    y1: f64,
    yinv: bool,
}
impl Axes {
    pub fn x(&self, x: f64) -> f64 {
        self.r[0] + (x - self.x0) / (self.x1 - self.x0).max(1e-9) * self.r[2]
    }
    pub fn y(&self, y: f64) -> f64 {
        if self.yinv { self.r[1] + (y - self.y0) / (self.y1 - self.y0).max(1e-9) * self.r[3] } else { self.r[1] + self.r[3] - (y - self.y0) / (self.y1 - self.y0).max(1e-9) * self.r[3] }
    }
}

#[allow(clippy::too_many_arguments)]
fn axes(p: &mut Painter, r: Rect, x0: f64, x1: f64, y0: f64, y1: f64, xlab: &str, ylab: &str, yinv: bool, yticks: &[i64]) -> Axes {
    let ax = Axes { r, x0, x1, y0, y1, yinv };
    let bottom = r[1] + r[3];
    p.set_pen("#888888", 1.0);
    p.rect(r);
    p.set_font(8.0, false);
    for k in x0 as i64..=x1 as i64 {
        let xk = ax.x(k as f64);
        p.set_pen("#e4e4e4", 1.0);
        p.line([xk, r[1]], [xk, bottom]);
        p.set_pen("#444444", 1.0);
        p.text([xk - 4.0, bottom + 14.0], &k.to_string());
    }
    for y in yticks {
        let yy = ax.y(*y as f64);
        p.set_pen("#e4e4e4", 1.0);
        p.line([r[0], yy], [r[0] + r[2], yy]);
        p.set_pen("#444444", 1.0);
        p.text([r[0] - 34.0, yy + 4.0], &y.to_string());
    }
    p.set_pen("#222222", 1.0);
    p.text([r[0] + r[2] / 2.0 - 10.0, bottom + 34.0], xlab);
    p.save();
    p.translate(r[0] - 50.0, r[1] + r[3] / 2.0 + 40.0);
    p.rotate(-90.0);
    p.text([0.0, 0.0], ylab);
    p.restore();
    ax
}

pub fn draw_graph_mode(p: &mut Painter, rep: &Replay, mode: usize, w: f64, h: f64) {
    p.fill_rect([0.0, 0.0, w, h], "#ffffff");
    let r = [84.0, 72.0, w - 84.0 - 170.0, h - 72.0 - 44.0];
    if r[2] < 50.0 || r[3] < 50.0 {
        return;
    }
    let cums: Vec<Vec<f64>> = (0..rep.h.ncar).map(|c| rep.cum(c)).collect();
    let name = |c: usize| rep.h.names.get(c).cloned().unwrap_or_else(|| format!("car {c}"));
    if mode == 1 {
        let (win, hist) = race_history(rep);
        p.set_pen("#222222", 1.0);
        p.set_font(9.0, true);
        if hist.iter().all(|h| h.is_empty()) {
            p.text_r(r, ALIGN_CENTER, "No completed laps in this recording.");
        } else {
            p.text([r[0], r[1] - 14.0], &format!("Race history: time behind a driver lapping at the winner's ({}) average lap -- up = ahead", name(win.unwrap())));
            let pts: Vec<(i64, f64)> = hist.iter().flatten().copied().collect();
            let nl = pts.iter().map(|x| x.0).max().unwrap();
            let gmax = pts.iter().map(|x| x.1).fold(f64::MIN, f64::max);
            let gmin = pts.iter().map(|x| x.1).fold(f64::MAX, f64::min).min(0.0);
            let span = (gmax - gmin).max(1.0);
            let step = [1i64, 2, 5, 10, 20, 30, 60, 120, 300].into_iter().find(|s| span / *s as f64 <= 10.0).unwrap_or(300);
            let (lo, hi) = (((gmin / step as f64).floor() as i64) * step, (((gmax / step as f64).floor() as i64) + 2) * step);
            let ticks: Vec<i64> = (lo..hi).step_by(step as usize).collect();
            let ax = axes(p, r, 0.0, nl as f64, ticks[0] as f64, *ticks.last().unwrap() as f64, "lap", "seconds behind", true, &ticks);
            p.set_pen("#999999", 1.0);
            p.line([r[0], ax.y(0.0)], [r[0] + r[2], ax.y(0.0)]);
            for (c, hh) in hist.iter().enumerate() {
                if hh.is_empty() {
                    continue;
                }
                p.set_pen(CAR_COLOURS[c % CAR_COLOURS.len()], if c == 0 { 2.4 } else { 1.6 });
                let mut prev = [ax.x(0.0), ax.y(0.0)];
                for (k, g) in hh {
                    let q = [ax.x(*k as f64), ax.y(*g)];
                    p.line(prev, q);
                    p.ellipse(q, 2.5, 2.5);
                    prev = q;
                }
            }
        }
    } else {
        let pos = lap_positions(rep, &cums);
        p.set_pen("#222222", 1.0);
        p.set_font(9.0, true);
        let nl = pos.iter().flatten().map(|x| x.0).max().unwrap_or(0);
        if nl == 0 {
            p.text_r(r, ALIGN_CENTER, "No completed laps in this recording.");
        } else {
            p.text([r[0], r[1] - 14.0], "Lap chart: running position at the end of each lap (lap 0 = the grid)");
            let yt: Vec<i64> = (1..=rep.h.ncar as i64).collect();
            let ax = axes(p, r, 0.0, nl as f64, 1.0, rep.h.ncar as f64, "lap", "position", true, &yt);
            for (c, ps) in pos.iter().enumerate() {
                p.set_pen(CAR_COLOURS[c % CAR_COLOURS.len()], if c == 0 { 3.0 } else { 2.0 });
                for wv in ps.windows(2) {
                    p.line([ax.x(wv[0].0 as f64), ax.y(wv[0].1 as f64)], [ax.x(wv[1].0 as f64), ax.y(wv[1].1 as f64)]);
                }
                for (k, q) in ps {
                    p.ellipse([ax.x(*k as f64), ax.y(*q as f64)], 3.0, 3.0);
                }
            }
        }
    }
    let lr = [r[0] + r[2] + 14.0, r[1], 150.0, r[3]];
    p.set_font(9.0, false);
    for c in 0..rep.h.ncar {
        let y = lr[1] + 8.0 + 20.0 * c as f64;
        p.set_pen(CAR_COLOURS[c % CAR_COLOURS.len()], 3.0);
        p.line([lr[0], y], [lr[0] + 22.0, y]);
        p.set_pen("#222222", 1.0);
        p.text([lr[0] + 28.0, y + 4.0], &name(c));
    }
}
