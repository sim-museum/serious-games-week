// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeSet;
use std::f64::consts::PI;

pub const SPLITS: [f64; 3] = [0.25, 0.50, 0.75];
pub const GRID_M: f64 = 5.0;
const UNFINISHED_MIN_M: f64 = 200.0;
const G: f64 = 9.81;

#[derive(Clone, Debug, Default)]
pub struct Car {
    pub x: Vec<f64>,
    pub z: Vec<f64>,
    pub heading: Vec<f64>,
    pub ch: Vec<(String, Vec<f64>)>,
    pub dist: Vec<f64>,
    pub l: f64,
}
impl Car {
    pub fn get(&self, name: &str) -> Option<&Vec<f64>> {
        self.ch.iter().find(|c| c.0 == name).map(|c| &c.1)
    }
    fn col(&self, name: &str) -> &Vec<f64> {
        self.get(name).unwrap_or_else(|| panic!("channel {name}"))
    }
}

#[derive(Clone, Debug, Default)]
pub struct Lap {
    pub car: usize,
    pub driver: String,
    pub num: i64,
    pub t0: f64,
    pub t1: f64,
    pub time: Option<f64>,
    pub i0: usize,
    pub i1: usize,
    pub dist: Vec<f64>,
    pub ch: Vec<(String, Vec<f64>)>,
    pub xs: Vec<f64>,
    pub zs: Vec<f64>,
    pub ds: Vec<f64>,
    pub splits: Vec<Option<f64>>,
    pub clean: bool,
    pub start: bool,
    pub reached: f64,
    pub full: bool,
}
impl Lap {
    pub fn chan(&self, name: &str) -> Option<&Vec<f64>> {
        self.ch.iter().find(|c| c.0 == name).map(|c| &c.1)
    }
    pub fn label(&self) -> String {
        match self.time {
            None => format!("{} \u{2014} lap {}  {}", self.driver, self.num, untimed(self)),
            Some(t) => format!("{} \u{2014} lap {}  {}{}", self.driver, self.num, fmt_time(Some(t)), if self.start { "  (from the start)" } else { "" }),
        }
    }
}

pub struct Header {
    pub ncar: usize,
    pub names: Vec<String>,
    pub laplen: f64,
    pub line_total: f64,
    pub track: String,
    pub fps: i64,
    pub race_laps: f64,
    pub refline: Vec<[f64; 2]>,
}

pub struct Replay {
    pub h: Header,
    pub n: usize,
    pub t: Vec<f64>,
    pub cars: Vec<Car>,
    pub race: bool,
    pub restarts: BTreeSet<usize>,
    pub laps: Vec<Lap>,
    pub unfinished: Vec<Lap>,
}

pub fn py_sum(it: impl IntoIterator<Item = f64>) -> f64 {
    let (mut f, mut c) = (0.0f64, 0.0f64);
    for x in it {
        let t = f + x;
        if !t.is_finite() {
            f = t;
            c = 0.0;
            continue;
        }
        if f.abs() >= x.abs() { c += (f - t) + x } else { c += (x - t) + f }
        f = t;
    }
    if c != 0.0 && c.is_finite() { f + c } else { f }
}

fn smooth(v: &[f64], r: usize) -> Vec<f64> {
    let n = v.len();
    (0..n)
        .map(|k| {
            let (a, b) = (k.saturating_sub(r), (k + r + 1).min(n));
            py_sum(v[a..b].iter().copied()) / (b - a) as f64
        })
        .collect()
}

pub fn interp(xs: &[f64], ys: &[f64], grid: &[f64]) -> Vec<f64> {
    let n = xs.len();
    let mut j = 0usize;
    let mut out = Vec::with_capacity(grid.len());
    for &g in grid {
        while (j as i64) < n as i64 - 2 && xs[j + 1] < g {
            j += 1;
        }
        let (x0, x1) = (xs[j], xs[(j + 1).min(n - 1)]);
        if x1 <= x0 || g <= x0 {
            out.push(if g <= x0 { ys[j] } else { ys[(j + 1).min(n - 1)] });
        } else {
            let f = ((g - x0) / (x1 - x0)).min(1.0);
            out.push(ys[j] + f * (ys[(j + 1).min(n - 1)] - ys[j]));
        }
    }
    out
}

pub fn fmt_time(s: Option<f64>) -> String {
    match s {
        Some(s) if s.is_finite() => {
            let r = s % 60.0;
            let m = ((s - r) / 60.0).round();
            format!("{}:{:06.3}", m as i64, r)
        }
        _ => "\u{2014}".into(),
    }
}

pub fn untimed(lp: &Lap) -> String {
    if lp.full { "untimed".into() } else { format!("unfinished, {:.0} m", lp.reached) }
}

pub fn jrt_path(jmr: &str) -> String {
    jmr.strip_suffix(".jmr").map_or(jmr.to_string(), |s| format!("{s}.jrt"))
}

pub fn sector_times(lp: &Lap) -> Vec<f64> {
    let mut pts = vec![0.0];
    pts.extend(lp.splits.iter().map(|s| s.unwrap_or(f64::NAN)));
    pts.push(lp.time.unwrap_or(f64::NAN));
    pts.windows(2).map(|w| w[1] - w[0]).collect()
}
pub fn delta(a: &Lap, b: &Lap) -> Vec<f64> {
    a.chan("time").unwrap().iter().zip(b.chan("time").unwrap()).map(|(ta, tb)| tb - ta).collect()
}

type Crossing = (usize, Option<f64>, Option<i64>, bool);

pub fn lapfix_on() -> bool {
    std::env::var("RACER_ANALYSE_LAPFIX").map_or(true, |v| v.trim() != "0")
}

pub fn repair_player_laps(car: &mut Car, refline: &[[f64; 2]], laplen: f64) -> bool {
    let n = car.x.len();
    let (Some(ld), Some(_)) = (car.get("lapdist"), car.get("lap")) else { return false };
    let flat = ld.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |m, v| (m.0.min(*v), m.1.max(*v)));
    let moved = (1..n).map(|k| (car.x[k] - car.x[k - 1]).hypot(car.z[k] - car.z[k - 1])).filter(|d| *d < 60.0).sum::<f64>();
    let m = refline.len();
    if n < 2 || m < 3 || flat.1 - flat.0 > 1.0 || moved < 200.0 {
        return false;
    }
    let mut cum = vec![0.0; m + 1];
    for i in 0..m {
        let (a, b) = (refline[i], refline[(i + 1) % m]);
        cum[i + 1] = cum[i] + (b[0] - a[0]).hypot(b[1] - a[1]);
    }
    let total = cum[m];
    if total <= 0.0 {
        return false;
    }
    let scale = if laplen > 0.0 { laplen / total } else { 1.0 };
    let foot = |x: f64, z: f64, i: usize| -> (f64, f64, f64) {
        let (a, b) = (refline[i], refline[(i + 1) % m]);
        let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
        let l2 = (dx * dx + dz * dz).max(1e-12);
        let t = (((x - a[0]) * dx + (z - a[1]) * dz) / l2).clamp(0.0, 1.0);
        let (px, pz) = (a[0] + t * dx, a[1] + t * dz);
        let d2 = (x - px).powi(2) + (z - pz).powi(2);
        let side = (dx * (z - pz) - dz * (x - px)) / l2.sqrt();
        (d2, cum[i] + t * l2.sqrt(), side)
    };
    let (mut lap, mut dist, mut lat) = (vec![0.0; n], vec![0.0; n], vec![0.0; n]);
    let (mut hint, mut prev, mut laps): (Option<usize>, f64, i64) = (None, f64::NAN, 0);
    for k in 0..n {
        let (x, z) = (car.x[k], car.z[k]);
        let jump = k > 0 && (x - car.x[k - 1]).hypot(z - car.z[k - 1]) > 60.0;
        let range: Vec<usize> = match hint {
            Some(h) if !jump => (0..=40).map(|d| (h + m - 20 + d) % m).collect(),
            _ => (0..m).collect(),
        };
        let (mut best, mut bi) = ((f64::INFINITY, 0.0, 0.0), 0);
        for i in range {
            let f = foot(x, z, i);
            if f.0 < best.0 {
                best = f;
                bi = i;
            }
        }
        hint = Some(bi);
        let s = best.1;
        if prev.is_finite() && !jump {
            if s - prev < -0.5 * total {
                laps += 1;
            } else if s - prev > 0.5 * total {
                laps -= 1;
            }
        }
        prev = s;
        lap[k] = laps as f64;
        dist[k] = s * scale;
        lat[k] = best.2;
    }
    for (name, v) in [("lap", lap), ("lapdist", dist.clone()), ("lateral", lat)] {
        if let Some(c) = car.ch.iter_mut().find(|c| c.0 == name) {
            c.1 = v;
        }
    }
    car.dist = dist;
    true
}

impl Replay {
    pub fn load(path: &std::path::Path) -> Result<Replay, String> {
        let raw = std::fs::read(path).map_err(|e| e.to_string())?;
        let nl = raw.iter().position(|b| *b == b'\n').ok_or("no header line")?;
        let h: serde_json::Value = serde_json::from_slice(&raw[..nl]).map_err(|e| e.to_string())?;
        Replay::from_parts(&h, &raw[nl + 1..])
    }

    pub fn from_parts(h: &serde_json::Value, body: &[u8]) -> Result<Replay, String> {
        let strs = |k: &str| -> Vec<String> { h[k].as_array().map(|a| a.iter().map(|x| x.as_str().unwrap_or("").to_string()).collect()).unwrap_or_default() };
        let ncar = h["ncar"].as_u64().ok_or("ncar")? as usize;
        let laplen = h["laplen"].as_f64().ok_or("laplen")?;
        let line_total = h["line_total"].as_f64().filter(|v| *v != 0.0).unwrap_or(laplen);
        let fictional = h["names_fictional"].as_bool().unwrap_or(false);
        let names: Vec<String> = strs("names").iter().enumerate().map(|(i, n)| racer_data::names::scrub_recorded_in(i, n, fictional)).collect();
        let (tp, ta) = (strs("tele_player"), strs("tele_ai"));
        let npose = 1 + 4 * ncar;
        let ntele = tp.len() + ta.len() * (ncar - 1);
        let fr = npose + ntele;
        let n = body.len() / (4 * fr);
        let val = |k: usize, j: usize| -> f64 { let o = 4 * (k * fr + j); f32::from_le_bytes(body[o..o + 4].try_into().unwrap()) as f64 };
        let t: Vec<f64> = (0..n).map(|k| val(k, 0)).collect();
        let mut cars = vec![];
        for c in 0..ncar {
            let o = 1 + 4 * c;
            let mut car = Car { x: (0..n).map(|k| val(k, o)).collect(), z: (0..n).map(|k| val(k, o + 2)).collect(), heading: (0..n).map(|k| val(k, o + 3)).collect(), ..Default::default() };
            if c == 0 {
                for (j, name) in tp.iter().enumerate() {
                    car.ch.push((name.clone(), (0..n).map(|k| val(k, npose + j)).collect()));
                }
                car.dist = car.col("lapdist").clone();
                car.l = laplen;
            } else {
                let base = npose + tp.len() + ta.len() * (c - 1);
                for (j, name) in ta.iter().enumerate() {
                    car.ch.push((name.clone(), (0..n).map(|k| val(k, base + j)).collect()));
                }
                car.dist = car.col("s").clone();
                car.l = line_total;
            }
            let (v, th) = (car.col("speed").clone(), car.heading.clone());
            let (mut along, mut alat) = (vec![0.0; n], vec![0.0; n]);
            for k in 1..n.saturating_sub(1) {
                let dt = t[k + 1] - t[k - 1];
                if dt <= 1e-6 {
                    continue;
                }
                along[k] = (v[k + 1] - v[k - 1]) / dt / G;
                let dth = (th[k + 1] - th[k - 1] + PI).rem_euclid(2.0 * PI) - PI;
                alat[k] = v[k] * dth / dt / G;
            }
            car.ch.push(("glong".into(), smooth(&along, 2)));
            car.ch.push(("glat".into(), smooth(&alat, 2)));
            cars.push(car);
        }
        let refline: Vec<[f64; 2]> = h["refline"].as_array().map(|a| a.iter().filter_map(|p| Some([p.get(0)?.as_f64()?, p.get(1)?.as_f64()?])).collect()).unwrap_or_default();
        if ncar > 0 && lapfix_on() {
            repair_player_laps(&mut cars[0], &refline, laplen);
        }
        let h2 = Header { ncar, names, laplen, line_total, track: h["track"].as_str().unwrap_or("").to_string(), fps: h["fps"].as_f64().map_or(15, |f| f as i64),
            race_laps: h["race_laps"].as_f64().unwrap_or(0.0),
            refline };
        let race = ncar > 0 && n > 0 && cars[0].get("race").is_some_and(|r| r[0] > 0.5);
        let mut restarts = BTreeSet::new();
        if ncar > 0 {
            for k in 1..n {
                if ((cars[0].x[k] - cars[0].x[k - 1]).hypot(cars[0].z[k] - cars[0].z[k - 1])) > 60.0 {
                    restarts.insert(k);
                }
            }
        }
        let mut rep = Replay { h: h2, n, t, cars, race, restarts, laps: vec![], unfinished: vec![] };
        for c in 0..ncar {
            let (done, cut) = rep.laps_of(c);
            rep.laps.extend(done);
            rep.unfinished.extend(cut);
        }
        Ok(rep)
    }

    fn laps_of(&self, c: usize) -> (Vec<Lap>, Vec<Lap>) {
        let car = &self.cars[c];
        let (lap, d, l, t) = (car.col("lap"), &car.dist, car.l, &self.t);
        let mut crossings: Vec<Crossing> = vec![];
        if self.n > 10 {
            crossings.push((0, if self.race { Some(t[0]) } else { None }, Some(lap[0] as i64), true));
        }
        for k in 1..self.n {
            if lap[k] == lap[k - 1] + 1.0 {
                let (a, b) = (l - d[k - 1], d[k]);
                let f = if (a + b) > 0.0 && 0.0 <= a && a < 0.5 * l && 0.0 <= b && b < 0.5 * l { a / (a + b) } else { 0.5 };
                crossings.push((k, Some(t[k - 1] + f * (t[k] - t[k - 1])), Some(lap[k] as i64), false));
            } else if lap[k] < lap[k - 1] || self.restarts.contains(&k) {
                crossings.push((k, None, Some(lap[k] as i64), true));
            }
        }
        crossings.push((self.n, None, None, false));
        if crossings.len() >= 3 && crossings[0].3 && crossings[0].1.is_some() && d[0] > 0.5 * l && crossings[1].1.is_some() && !crossings[1].3 {
            let k1 = crossings[1].0;
            let wraps = (1..=k1).filter(|k| d[*k] - d[*k - 1] < -0.5 * l).count();
            if wraps <= 1 {
                crossings.remove(1);
            }
        }
        let (mut laps, mut cut) = (vec![], vec![]);
        for w in crossings.windows(2) {
            let ((k0, ta, la, fresh), (k1, tb, _, _)) = (w[0], w[1]);
            if k1 - k0 < 10 || la.is_none() {
                continue;
            }
            let mut lp = Lap { car: c, driver: self.h.names.get(c).cloned().unwrap_or_else(|| format!("car {c}")), num: la.unwrap() + 1, start: fresh, i0: k0, ..Default::default() };
            if let (Some(ta), Some(tb)) = (ta, tb) {
                lp.t0 = ta;
                lp.t1 = tb;
                lp.time = Some(tb - ta);
                lp.i1 = k1;
                self.resample(&mut lp, car);
                laps.push(lp);
            } else {
                lp.t0 = ta.unwrap_or(t[k0]);
                lp.time = None;
                lp.i1 = k1 - 1;
                self.resample(&mut lp, car);
                lp.t1 = t[lp.i1];
                if lp.reached >= UNFINISHED_MIN_M {
                    cut.push(lp);
                }
            }
        }
        (laps, cut)
    }

    fn resample(&self, lp: &mut Lap, car: &Car) {
        let l = car.l;
        let scale = if l > 0.0 { self.h.laplen / l } else { 1.0 };
        let first = if lp.start { lp.i0 } else { lp.i0 - 1 };
        let mut idx: Vec<usize> = (first..=lp.i1).collect();
        let (d, v, t) = (&car.dist, car.col("speed"), &self.t);
        let k0 = idx[0];
        let mut x = if k0 < lp.i0 || (lp.start && d[k0] > 0.5 * l) { d[k0] - l } else { d[k0] };
        let mut ds = vec![(x * scale).max(-1e9)];
        let mut prev = ds[0];
        for w in idx.windows(2) {
            let (a, k) = (w[0], w[1]);
            let mut step = (d[k] - d[a] + 0.5 * l).rem_euclid(l) - 0.5 * l;
            if step.abs() > 20.0 + 2.0 * v[a].max(v[k]) * (t[k] - t[a]).max(0.0) {
                if lp.time.is_none() {
                    break;
                }
                step = 0.0;
            }
            x += step;
            let dk = (x * scale).max(prev);
            ds.push(dk);
            prev = dk;
        }
        idx.truncate(ds.len());
        if lp.time.is_none() {
            lp.i1 = *idx.last().unwrap();
        }
        let ts: Vec<f64> = idx.iter().map(|k| t[*k] - lp.t0).collect();
        let mut grid: Vec<f64> = (0..=((self.h.laplen / GRID_M).floor() as usize)).map(|i| i as f64 * GRID_M).collect();
        let names: Vec<&str> = ["speed", "throttle", "brake", "steer", "gear", "rpm", "lateral", "lane", "glong", "glat"].into_iter().filter(|n| car.get(n).is_some()).collect();
        let mut cols: Vec<(String, Vec<f64>)> = names.iter().map(|n| (n.to_string(), idx.iter().map(|k| car.col(n)[*k]).collect())).collect();
        cols.push(("time".into(), ts.clone()));
        if lp.time.is_none() {
            lp.reached = ds.last().copied().unwrap_or(0.0);
            lp.full = lp.reached >= 0.98 * self.h.laplen;
            let g2: Vec<f64> = grid.iter().copied().filter(|g| *g <= lp.reached).collect();
            grid = if g2.is_empty() { vec![0.0] } else { g2 };
        } else {
            lp.reached = self.h.laplen;
            lp.full = true;
        }
        lp.ch = cols.iter().map(|(n, c)| (n.clone(), interp(&ds, c, &grid))).collect();
        if let Some(sp) = lp.chan("speed") {
            let kmh: Vec<f64> = sp.iter().map(|v| v * 3.6).collect();
            lp.ch.push(("kmh".into(), kmh));
        }
        if lp.chan("lane").is_some() && lp.chan("lateral").is_none() {
            let lane = lp.chan("lane").unwrap().clone();
            lp.ch.push(("lateral".into(), lane));
        }
        lp.dist = grid;
        lp.xs = idx.iter().map(|k| car.x[*k]).collect();
        lp.zs = idx.iter().map(|k| car.z[*k]).collect();
        lp.splits = SPLITS.iter().map(|s| if s * self.h.laplen <= lp.reached { Some(interp(&ds, &ts, &[s * self.h.laplen])[0]) } else { None }).collect();
        lp.clean = car.get("ontrack").map_or(true, |o| idx.iter().all(|k| o[*k] > 0.5));
        lp.ds = ds;
    }

    pub fn cum(&self, c: usize) -> Vec<f64> {
        let car = &self.cars[c];
        let l = car.l;
        let s = if l > 0.0 { self.h.laplen / l } else { 1.0 };
        let d = &car.dist;
        if d.is_empty() {
            return vec![];
        }
        let lap = car.col("lap");
        let mut x = if lap[0] == 0.0 && d[0] > 0.5 * l { d[0] - l } else { d[0] + lap[0] * l };
        let mut out = vec![x * s];
        for k in 1..d.len() {
            let step = (d[k] - d[k - 1] + 0.5 * l).rem_euclid(l) - 0.5 * l;
            x += step;
            out.push(x * s);
        }
        out
    }
    fn order(cums: &[Vec<f64>], k: usize) -> Vec<usize> {
        let mut o: Vec<usize> = (0..cums.len()).collect();
        o.sort_by(|a, b| (-cums[*a][k]).partial_cmp(&(-cums[*b][k])).unwrap());
        o
    }
    pub fn track_name(&self) -> String {
        match self.h.track.as_str() {
            "zandvoort" => "Zandvoort".into(),
            "nurburgring" => "N\u{fc}rburgring".into(),
            "watglen" => "Watkins Glen".into(),
            "monza" => "Monza".into(),
            "spa" => "Spa".into(),
            "skidpad" => "Skidpad".into(),
            o => o.to_string(),
        }
    }

    pub fn race_summary(&self) -> String {
        let cums: Vec<Vec<f64>> = (0..self.h.ncar).map(|c| self.cum(c)).collect();
        let last = self.n - 1;
        let order = Self::order(&cums, last);
        let lead = &cums[order[0]];
        let mut rows: Vec<Vec<String>> = vec![];
        for (pos, &c) in order.iter().enumerate() {
            let pos = pos + 1;
            let times: Vec<f64> = self.laps.iter().filter(|l| l.car == c).map(|l| l.time.unwrap()).collect();
            let best = times.iter().copied().fold(None, |m: Option<f64>, x| Some(m.map_or(x, |m| m.min(x))));
            let avg = if times.is_empty() { None } else { Some(py_sum(times.iter().copied()) / times.len() as f64) };
            let sd = if times.len() > 1 { Some((py_sum(times.iter().map(|t| (t - avg.unwrap()).powi(2))) / times.len() as f64).sqrt()) } else { None };
            let gap = if pos == 1 {
                "\u{2014}".to_string()
            } else {
                let target = cums[c][last];
                let k = (0..self.n).find(|k| lead[*k] >= target).unwrap_or(last);
                let g = self.t[last] - self.t[k];
                let down = ((lead[last] - target) / self.h.laplen).floor() as i64;
                if down >= 1 { format!("+{down} lap{}", if down > 1 { "s" } else { "" }) } else { format!("+{g:.1} s") }
            };
            rows.push(vec![pos.to_string(), self.h.names[c].clone(), (self.cars[c].col("lap")[last] as i64).to_string(), fmt_time(best), gap, fmt_time(avg), sd.map_or("\u{2014}".into(), |s| format!("{s:.3} s"))]);
        }
        let mut fast: Vec<&Lap> = self.laps.iter().collect();
        fast.sort_by(|a, b| a.time.unwrap().partial_cmp(&b.time.unwrap()).unwrap());
        fast.truncate(10);
        let frows: Vec<Vec<String>> = fast.iter().enumerate().map(|(i, lp)| vec![(i + 1).to_string(), lp.driver.clone(), lp.num.to_string(), fmt_time(lp.time)]).collect();
        [
            "<h2>Session summary</h2>".to_string(),
            format!("<p>{} \u{b7} {} car(s) \u{b7} {} recorded</p>", self.track_name(), self.h.ncar, fmt_time(Some(self.t[last]))),
            "<h3>Classification</h3>".into(),
            table(&["Pos", "Driver", "Laps", "Best lap", "Gap", "Average lap", "Consistency (\u{3c3})"], &rows),
            "<h3>Fastest laps</h3>".into(),
            table(&["#", "Driver", "Lap", "Time"], &frows),
        ]
        .join("\n")
    }

    pub fn lap_chart(&self) -> String {
        let mut by: std::collections::BTreeMap<i64, Vec<(f64, String)>> = Default::default();
        for lp in &self.laps {
            by.entry(lp.num).or_default().push((lp.t1, lp.driver.clone()));
        }
        for c in 0..self.h.ncar {
            let lap = self.cars[c].col("lap");
            for k in 1..self.n {
                if lap[k] == lap[k - 1] + 1.0 {
                    let n = lap[k] as i64;
                    if n >= 1 && !by.get(&n).is_some_and(|v| v.iter().any(|(_, d)| *d == self.h.names[c])) {
                        by.entry(n).or_default().push((self.t[k], self.h.names[c].clone()));
                    }
                }
            }
        }
        let mut rows: Vec<Vec<String>> = vec![];
        for (n, v) in &mut by {
            v.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let mut r = vec![format!("Lap {n}")];
            r.extend(v.iter().map(|x| x.1.clone()));
            rows.push(r);
        }
        let w = rows.iter().map(|r| r.len()).max().unwrap_or(1);
        let mut heads = vec!["Lap".to_string()];
        heads.extend((1..w).map(|i| format!("P{i}")));
        let heads: Vec<&str> = heads.iter().map(|s| s.as_str()).collect();
        for r in &mut rows {
            r.resize(w, String::new());
        }
        format!("<h2>Lap chart</h2><p>Order in which the cars completed each lap.</p>{}", table(&heads, &rows))
    }

    pub fn lap_by_lap(&self) -> String {
        let cums: Vec<Vec<f64>> = (0..self.h.ncar).map(|c| self.cum(c)).collect();
        let step = (self.h.fps).max(1) as usize;
        let ks: Vec<usize> = (0..self.n).step_by(step).collect();
        if ks.len() < 3 {
            return "<h2>Lap by lap</h2><p>The recording is too short.</p>".into();
        }
        let pn = |o: &[usize]| o.iter().enumerate().map(|(i, c)| format!("P{} {}", i + 1, self.h.names[*c])).collect::<Vec<_>>().join(", ");
        let mut lines = vec!["<h2>Lap by lap</h2>".to_string(), format!("<p><b>Start:</b> {}</p>", pn(&Self::order(&cums, ks[0])))];
        let mut prev = Self::order(&cums, ks[0]);
        let mut events = 0;
        for w in ks[1..].windows(2) {
            let (a, b) = (w[0], w[1]);
            let cur = Self::order(&cums, a);
            if cur != prev && Self::order(&cums, b) == cur {
                for (i, &c) in cur.iter().enumerate() {
                    let j = prev.iter().position(|x| *x == c).unwrap();
                    if j > i {
                        let passed: Vec<String> = prev[i..j].iter().filter(|x| cur.iter().position(|y| y == *x).unwrap() > i).map(|x| self.h.names[*x].clone()).collect();
                        if !passed.is_empty() {
                            let lap = self.cars[c].col("lap")[a] as i64 + 1;
                            let d = cums[c][a].rem_euclid(self.h.laplen);
                            lines.push(format!("<p>{} \u{b7} lap {lap}, {d:.0} m: <b>{}</b> passes {} for P{}</p>", fmt_time(Some(self.t[a])), self.h.names[c], passed.join(", "), i + 1));
                            events += 1;
                        }
                    }
                }
                prev = cur;
            }
        }
        lines.push(format!("<p><b>Order at the end:</b> {}</p>", pn(&Self::order(&cums, self.n - 1))));
        if events == 0 {
            lines.insert(2, "<p>No changes of position.</p>".into());
        }
        lines.join("\n")
    }

    pub fn speed_report(&self) -> String {
        let mut rows = vec![];
        for c in 0..self.h.ncar {
            let car = &self.cars[c];
            let (l, v) = (car.l, car.col("speed"));
            let mut sect = [0.0f64; 4];
            let mut vals: Vec<f64> = vec![];
            for k in 0..self.n {
                if v[k] < 1.0 {
                    continue;
                }
                let f = if l > 0.0 { car.dist[k].rem_euclid(l) / l } else { 0.0 };
                let j = SPLITS.iter().filter(|sp| f >= **sp).count();
                sect[j] = sect[j].max(v[k] * 3.6);
                vals.push(v[k] * 3.6);
            }
            if vals.is_empty() {
                continue;
            }
            let mut r = vec![self.h.names[c].clone()];
            r.extend(sect.iter().map(|x| format!("{x:.0}")));
            r.push(format!("{:.0}", vals.iter().cloned().fold(f64::MIN, f64::max)));
            r.push(format!("{:.0}", vals.iter().cloned().fold(f64::MAX, f64::min)));
            r.push(format!("{:.0}", py_sum(vals.iter().copied()) / vals.len() as f64));
            rows.push(r);
        }
        format!("<h2>Speed report (km/h)</h2>{}", table(&["Driver", "S1 top", "S2 top", "S3 top", "S4 top", "Top", "Lowest", "Average"], &rows))
    }
}

fn table(heads: &[&str], rows: &[Vec<String>]) -> String {
    let th: String = heads.iter().map(|h| format!("<th style='text-align:left;padding:4px 10px;border-bottom:1px solid #3e5468'>{h}</th>")).collect();
    let tr: String = rows.iter().map(|r| format!("<tr>{}</tr>", r.iter().map(|v| format!("<td style='padding:3px 10px'>{v}</td>")).collect::<String>())).collect();
    format!("<table cellspacing='0'><tr>{th}</tr>{tr}</table>")
}
