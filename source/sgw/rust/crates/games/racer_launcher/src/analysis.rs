// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::analyser::{Lap, Replay, fmt_time, py_sum, sector_times, untimed};
use crate::graphs::{GraphView, MapView, fmt_f};

#[derive(Clone, Debug)]
pub struct LapRow {
    pub lap: Lap,
    pub name: String,
    pub num: String,
    pub time: String,
    pub tone: u8,
}

pub struct Analysis {
    pub rep: Replay,
    pub rows: Vec<LapRow>,
    pub checked: Vec<bool>,
    pub show_ai: bool,
    pub show_unf: bool,
    pub graphs: GraphView,
    pub map: MapView,
    pub map_full: MapView,
    pub speed_mode: bool,
    pub anim_on: bool,
    pub anim_speed: usize,
}

pub fn row_hidden(r: &LapRow, show_ai: bool, show_unf: bool) -> bool {
    (r.lap.car != 0 && !show_ai) || (r.lap.time.is_none() && !show_unf)
}

impl Analysis {
    pub fn new(rep: Replay) -> Analysis {
        let best = rep.laps.iter().filter_map(|l| l.time).fold(None, |m: Option<f64>, x| Some(m.map_or(x, |m| m.min(x))));
        let mut all: Vec<Lap> = rep.laps.clone();
        all.extend(rep.unfinished.iter().cloned());
        all.sort_by_key(|l| (l.car, l.num, l.i0));
        let rows: Vec<LapRow> = all
            .into_iter()
            .map(|lp| {
                let time = match lp.time {
                    Some(t) => fmt_time(Some(t)) + if lp.start { "  (from the start)" } else { "" },
                    None => untimed(&lp),
                };
                let tone = match lp.time {
                    None => 1,
                    Some(t) if best.is_some_and(|b| (t - b).abs() < 1e-9) => 2,
                    _ => 0,
                };
                LapRow { name: lp.driver.clone() + if lp.clean { "" } else { "  (off track)" }, num: lp.num.to_string(), time, tone, lap: lp }
            })
            .collect();
        let laplen = rep.h.laplen;
        let mut a = Analysis {
            checked: vec![false; rows.len()],
            show_ai: !rows.iter().any(|r| r.lap.car == 0),
            show_unf: true,
            graphs: GraphView::new(laplen),
            map: MapView::default(),
            map_full: MapView::default(),
            speed_mode: false,
            anim_on: false,
            anim_speed: 1,
            rows,
            rep,
        };
        a.preselect();
        a
    }

    fn preselect(&mut self) {
        let same = |a: &LapRow, b: &LapRow| a.lap.car == b.lap.car && a.lap.num == b.lap.num && a.lap.i0 == b.lap.i0;
        let idx = |r: &Vec<LapRow>, f: &dyn Fn(&LapRow) -> bool| -> Vec<usize> { (0..r.len()).filter(|i| f(&r[*i])).collect() };
        let timed = |r: &LapRow| r.lap.time.is_some();
        let mine = |r: &LapRow| r.lap.car == 0;
        let pl: Vec<usize> = idx(&self.rows, &|r| timed(r) && mine(r));
        let pu: Vec<usize> = idx(&self.rows, &|r| !timed(r) && mine(r));
        let mut pre: Vec<usize> = vec![];
        let min_by = |v: &[usize], key: &dyn Fn(usize) -> f64| -> usize {
            let mut b = v[0];
            for i in &v[1..] {
                if key(*i) < key(b) {
                    b = *i;
                }
            }
            b
        };
        if !pl.is_empty() {
            pre.push(min_by(&pl, &|i| self.rows[i].lap.time.unwrap()));
        } else if !pu.is_empty() {
            pre.push(min_by(&pu, &|i| -self.rows[i].lap.reached));
        }
        let not_pre = |i: usize, pre: &Vec<usize>| !pre.iter().any(|p| same(&self.rows[*p], &self.rows[i]));
        let sorted = |mut v: Vec<usize>, key: &dyn Fn(usize) -> f64| -> Vec<usize> {
            v.sort_by(|a, b| key(*a).partial_cmp(&key(*b)).unwrap());
            v
        };
        let mut others = sorted(idx(&self.rows, &|r| timed(r) && mine(r)).into_iter().filter(|i| not_pre(*i, &pre)).collect(), &|i| self.rows[i].lap.time.unwrap());
        others.extend(sorted(idx(&self.rows, &|r| timed(r) && !mine(r)).into_iter().filter(|i| not_pre(*i, &pre)).collect(), &|i| self.rows[i].lap.time.unwrap()));
        others.extend(sorted(idx(&self.rows, &|r| !timed(r)).into_iter().filter(|i| not_pre(*i, &pre)).collect(), &|i| -self.rows[i].lap.reached));
        let take = 2usize.saturating_sub(pre.len());
        pre.extend(others.into_iter().take(take));
        if pre.iter().any(|i| self.rows[*i].lap.car != 0) {
            self.show_ai = true;
        }
        for i in pre {
            self.checked[i] = true;
        }
        self.apply_filter();
    }

    pub fn apply_filter(&mut self) {
        for (i, r) in self.rows.iter().enumerate() {
            if row_hidden(r, self.show_ai, self.show_unf) {
                self.checked[i] = false;
            }
        }
    }

    pub fn is_hidden(&self, i: usize) -> bool {
        row_hidden(&self.rows[i], self.show_ai, self.show_unf)
    }

    pub fn tick(&mut self, i: usize, on: bool) -> bool {
        if on && self.checked.iter().filter(|c| **c).count() >= 5 && !self.checked[i] {
            return false;
        }
        self.checked[i] = on;
        true
    }

    pub fn selected(&self) -> Vec<&Lap> {
        self.rows.iter().zip(&self.checked).filter(|(_, c)| **c).map(|(r, _)| &r.lap).collect()
    }
    pub fn selected_rows(&self) -> Vec<usize> {
        (0..self.rows.len()).filter(|i| self.checked[*i]).collect()
    }

    pub fn hint(&self) -> String {
        let sel = self.selected();
        (if self.rep.laps.is_empty() { "No lap was completed: unfinished laps are drawn as far as they got. " } else { "" }).to_string()
            + if sel.len() >= 2 { "Time difference is lap 2 minus lap 1 (above zero: lap 2 behind). " } else { "" }
            + "Tick up to five laps. Wheel zooms, drag pans, double-click resets."
    }

    pub fn heading(&self) -> String {
        let nt = self.rep.laps.len();
        let nun = self.rep.unfinished.len();
        let best = self.rep.laps.iter().filter_map(|l| l.time).fold(None, |m: Option<f64>, x| Some(m.map_or(x, |m| m.min(x))));
        format!("{nt} timed lap{}{} \u{b7} {} car(s) \u{b7} best {}", if nt == 1 { "" } else { "s" }, if nun > 0 { format!(" + {nun} unfinished") } else { String::new() }, self.rep.h.ncar, fmt_time(best))
    }

    pub fn anim_len(&self) -> f64 {
        crate::graphs::anim_len(&self.selected())
    }

    pub fn times_table(&self) -> (Vec<String>, Vec<Vec<String>>) {
        let heads = ["Driver", "Lap", "Time", "S1 (0\u{2013}25 %)", "S2 (25\u{2013}50 %)", "S3 (50\u{2013}75 %)", "S4 (75\u{2013}100 %)"].map(String::from).to_vec();
        let mut laps: Vec<&Lap> = self.rep.laps.iter().collect();
        laps.sort_by_key(|l| (l.car, l.num));
        let mut rows = vec![];
        let mut best: Vec<(String, [f64; 4])> = vec![];
        for lp in laps {
            let secs = sector_times(lp);
            let mut r = vec![lp.driver.clone(), lp.num.to_string(), fmt_time(lp.time)];
            r.extend(secs.iter().map(|s| fmt_f(*s, 3)));
            rows.push(r);
            let b = match best.iter().position(|(d, _)| *d == lp.driver) {
                Some(i) => i,
                None => {
                    best.push((lp.driver.clone(), [f64::INFINITY; 4]));
                    best.len() - 1
                }
            };
            for (j, s) in secs.iter().enumerate() {
                if *s < best[b].1[j] {
                    best[b].1[j] = *s;
                }
            }
        }
        for (drv, b) in best {
            let mut r = vec![drv, "best sectors".to_string(), fmt_time(Some(py_sum(b.iter().copied())))];
            r.extend(b.iter().map(|s| fmt_f(*s, 3)));
            rows.push(r);
        }
        (heads, rows)
    }
}
