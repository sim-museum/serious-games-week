// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
impl<'a> View<'a> {
    fn prect(&mut self, r: Rect, fill: &str, edge: &str, ew: f64) {
        self.p.set_pen(edge, ew);
        self.p.set_brush(fill);
        self.p.rect(r);
    }
    fn pgrect(&mut self, r: Rect, top: &str, bot: &str, horiz: bool, edge: &str, ew: f64) {
        self.p.gbox(r, top, bot, horiz, 0.0, edge, ew);
    }
    fn pline(&mut self, a: Pt, b: Pt, col: &str, w: f64) {
        self.p.set_pen(col, w);
        self.p.line(a, b);
    }
    fn ppath(&mut self, pts: &[Pt], col: &str, w: f64) {
        self.p.set_pen(col, w);
        self.p.no_brush();
        self.p.path(pts);
    }
    fn pdisc(&mut self, cx: f64, cy: f64, rx: f64, ry: f64, fill: &str, edge: &str, ew: f64) {
        self.p.set_pen(edge, ew);
        self.p.set_brush(fill);
        self.p.ellipse([cx, cy], rx, ry);
    }

    fn geninfo(&mut self, x: f64, y: f64, w: f64, h: f64) {
        let m = self.m;
        let wet = m.g("wet");
        let xp = m.gd("crossply", 0.0) > 0.5;
        let (laps, rl) = (m.g("laps"), m.g("racelaps"));
        let race = session_name(m) == "Race";
        let status = if m.ended {
            "Session over"
        } else if m.gd("wrecked", 0.0) > 0.5 {
            "Wrecked"
        } else if m.n == 0 {
            "Waiting for the game"
        } else if m.gd("ontrack", 1.0) > 0.5 {
            "On track"
        } else {
            "Off track"
        };
        let title = |s: &str| {
            s.replace('_', " ").split(' ').map(|w| { let mut c = w.chars(); c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + &c.as_str().to_lowercase()) }).collect::<Vec<_>>().join(" ")
        };
        let sess = format!("{}{}", session_name(m), if race && fin(laps) && fin(rl) { format!("  -  lap {} of {}", laps as i64 + 1, rl as i64) } else if fin(laps) { format!("  -  {} laps", laps as i64) } else { String::new() });
        let fuel = if fin(m.g("fuel")) { format!("{:.1} L{}", m.g("fuel"), if fin(m.g("fuelmax")) { format!(" of {:.0} L", m.g("fuelmax")) } else { String::new() }) } else { "---".into() };
        let rows: [(&str, String); 8] = [
            ("Track", if m.track.is_empty() { "---".into() } else { title(&m.track) }),
            ("Car", if m.car.is_empty() { "---".into() } else { m.car.clone() }),
            ("Setup", if m.setup.is_empty() { "default setup".into() } else { m.setup.clone() }),
            ("Session", sess),
            ("Status", status.into()),
            ("Tyres", format!("{}{}", if xp { "Period accurate" } else { "Modern" }, if fin(wet) && wet > 0.0 { format!("  -  wet {wet:.0}") } else { "  -  dry".into() })),
            ("Fuel", fuel),
            ("Run", format!("{} laps  {:.1} km  top {:.0} km/h", m.run_laps, m.km, m.vmax * 3.6)),
        ];
        let rh = (h - 4.0) / rows.len() as f64;
        for (k, (lab, val)) in rows.iter().enumerate() {
            let yy = y + 2.0 + k as f64 * rh;
            self.bx(x, yy, 122.0, rh - 3.0, "dark", 2.0);
            self.text(x + 6.0, yy, 112.0, rh - 3.0, lab, 13.0, &c(230, 232, 240), Al::L, false);
            self.bx(x + 126.0, yy, w - 126.0, rh - 3.0, "white", 2.0);
            self.text(x + 132.0, yy, w - 138.0, rh - 3.0, val, 14.0, &ink(), Al::L, true);
        }
    }

    fn gmeter(&mut self, x: f64, y: f64, w: f64, h: f64) {
        let m = self.m;
        let d = (h - 4.0).min(w * 0.52);
        let (cx, cy, r0, gmax) = (x + d / 2.0 + 2.0, y + h / 2.0, d / 2.0 - 4.0, 2.0);
        let pc = self.pt(cx, cy);
        let (rx, ry) = (r0 * self.s, r0 * self.s);
        self.pdisc(pc[0], pc[1], rx, ry, &c(18, 24, 34), &c(40, 44, 56), self.lw(1.4));
        for gg in [0.5, 1.0, 1.5] {
            self.p.set_pen(&c(80, 96, 120), self.lw(1.0));
            self.p.no_brush();
            self.p.ellipse(pc, rx * gg / gmax, ry * gg / gmax);
            self.text(cx + r0 * gg / gmax * 0.71, cy - r0 * gg / gmax * 0.71 - 8.0, 30.0, 12.0, &format!("{gg}"), 9.0, &c(150, 170, 200), Al::L, false);
        }
        self.pline([pc[0] - rx, pc[1]], [pc[0] + rx, pc[1]], &c(80, 96, 120), self.lw(1.0));
        self.pline([pc[0], pc[1] - ry], [pc[0], pc[1] + ry], &c(80, 96, 120), self.lw(1.0));
        let at = |lat: f64, lon: f64| -> Pt {
            let (mut dx, mut dy) = (-lat / gmax * rx, -lon / gmax * ry);
            let l = dx.hypot(dy);
            if l > rx {
                dx *= rx / l;
                dy *= rx / l;
            }
            [pc[0] + dx, pc[1] + dy]
        };
        if m.g_env.iter().cloned().fold(0.0, f64::max) > 0.05 {
            let env: Vec<Pt> = m.g_env.iter().enumerate().map(|(b, e)| { let a = (15.0 * b as f64 + 7.5).to_radians(); at(a.cos() * e, a.sin() * e) }).collect();
            self.p.set_pen(&c(70, 190, 250), self.lw(1.6));
            self.p.set_brush(&ca(70, 190, 250, 50));
            self.p.polygon(&env);
        }
        if m.g_trail.len() >= 2 {
            let tr: Vec<Pt> = m.g_trail.iter().map(|(_, a, b)| at(*a, *b)).collect();
            self.ppath(&tr, &c(250, 200, 60), self.lw(1.8));
        }
        let (ay, ax) = (m.g("ay") / 9.80665, m.g("ax") / 9.80665);
        if fin(ay) && fin(ax) {
            let q = at(ay, ax);
            self.pdisc(q[0], q[1], 6.0 * self.s, 6.0 * self.s, &c(240, 40, 40), &white(), self.lw(1.4));
        }
        self.tb(cx - 40.0, y + 2.0, 80.0, 14.0, "ACCEL", 9.5, &c(200, 210, 230));
        self.tb(cx - 40.0, y + h - 16.0, 80.0, 14.0, "BRAKE", 9.5, &c(200, 210, 230));
        self.tb(x + 2.0, cy - 22.0, 30.0, 14.0, "L", 10.0, &c(200, 210, 230));
        self.tb(x + d - 30.0, cy - 22.0, 30.0, 14.0, "R", 10.0, &c(200, 210, 230));
        let (bx, bw) = (x + d + 10.0, w - d - 10.0);
        let items = [
            ("Lateral g", if fin(ay) { ay.abs() } else { f64::NAN }, m.g_max[0], c(250, 200, 60)),
            ("Accel g", if fin(ax) { ax.max(0.0) } else { f64::NAN }, m.g_max[1], c(40, 200, 60)),
            ("Braking g", if fin(ax) { (-ax).max(0.0) } else { f64::NAN }, m.g_max[2], c(230, 40, 40)),
        ];
        let rh = (h - 36.0) / 3.0;
        for (k, (t, now, mx, col)) in items.iter().enumerate() {
            let yy = y + k as f64 * rh;
            self.text(bx, yy, bw * 0.5, 16.0, t, 12.0, &ink(), Al::L, true);
            self.text(bx + bw * 0.5, yy, bw * 0.5, 16.0, &format!("max {mx:.2}"), 11.0, &ink(), Al::R, false);
            let bar = self.r(bx, yy + 18.0, bw * 0.62, rh - 24.0);
            self.pgrect(bar, &c(170, 172, 180), &c(220, 222, 228), true, &c(70, 72, 84), self.lw(1.0));
            if fin(*now) {
                let fr = [bar[0], bar[1], bar[2] * (now / gmax).clamp(0.0, 1.0), bar[3]];
                self.pgrect(fr, &lighter(col, 140.0), col, true, "none", 0.0);
            }
            let mk = bar[0] + bar[2] * (mx / gmax).clamp(0.0, 1.0);
            self.pline([mk, bar[1]], [mk, bar[1] + bar[3]], &c(20, 20, 30), self.lw(2.0));
            self.cell(bx + bw * 0.64, yy + 18.0, bw * 0.36, rh - 24.0, &num(*now, "{:.2}"), "blue", &ink(), 0.62);
        }
        let gc = if fin(ax) && fin(ay) { ax.hypot(ay) } else { f64::NAN };
        self.text(bx, y + h - 34.0, bw * 0.55, 30.0, "Combined g", 12.0, &ink(), Al::L, true);
        self.cell(bx + bw * 0.55, y + h - 34.0, bw * 0.45, 30.0, &num(gc, "{:.2}"), "yellow", &ink(), 0.62);
    }

    fn tyrescope(&mut self, x: f64, y: f64, w: f64, h: f64) {
        let m = self.m;
        let hist = &m.tt_hist;
        let (lo_w, hi_w) = (m.g("tlo"), m.g("thi"));
        let vals: Vec<f64> = hist.iter().flat_map(|(_, su)| su.iter().flatten().copied()).filter(|v| fin(*v)).collect();
        let mut lo = (vals.iter().cloned().fold(f64::MAX, f64::min).min(if vals.is_empty() { 20.0 } else { f64::MAX }) / 10.0).floor() * 10.0;
        let mut hi = (vals.iter().cloned().fold(f64::MIN, f64::max).max(if vals.is_empty() { 120.0 } else { f64::MIN }) / 10.0).ceil() * 10.0;
        if fin(lo_w) {
            lo = lo.min(lo_w - 5.0);
            hi = hi.max((lo_w + 80.0).min((if fin(hi_w) { hi_w } else { lo_w + 60.0 }) + 5.0));
        }
        hi = hi.max(lo + 40.0);
        let rh = (h - 14.0) / 4.0;
        let t1 = hist.last().map_or(0.0, |l| l.0);
        let cols = [c(40, 90, 230), c(30, 170, 60), c(220, 40, 40)];
        for (i, wh) in WHEELS.iter().enumerate() {
            let yy = y + i as f64 * rh;
            self.bx(x, yy + 1.0, 40.0, rh - 4.0, "dark", 2.0);
            self.tb(x, yy + 1.0, 40.0, rh - 4.0, wh, 14.0, &white());
            let g = self.r(x + 44.0, yy + 1.0, w - 104.0, rh - 4.0);
            self.prect(g, &c(236, 240, 248), &c(70, 72, 84), self.lw(1.0));
            let yv = |v: f64| g[1] + g[3] - (v - lo) / (hi - lo) * g[3];
            for wv in [lo_w, hi_w] {
                if fin(wv) && lo < wv && wv < hi {
                    self.pline([g[0], yv(wv)], [g[0] + g[2], yv(wv)], &c(150, 120, 40), self.lw(1.0));
                }
            }
            for z in 0..3 {
                let pts: Vec<Pt> = hist.iter().filter(|(_, su)| fin(su[i][z])).map(|(t, su)| [g[0] + g[2] - (t1 - t) / 60.0 * g[2], yv(su[i][z])]).collect();
                if pts.len() >= 2 {
                    self.ppath(&pts, &cols[z], self.lw(1.6));
                }
            }
            let last = hist.last().map_or([f64::NAN; 3], |l| l.1[i]);
            for z in 0..3 {
                self.text(x + w - 58.0, yy + 1.0 + z as f64 * (rh - 4.0) / 3.0, 56.0, (rh - 4.0) / 3.0, &n0(last[z]), 11.0, &cols[z], Al::R, true);
            }
        }
        self.text(x + 44.0, y + h - 14.0, w - 104.0, 14.0, &format!("last 60 s, {lo:.0}-{hi:.0} C:  blue inner  green middle  red outer   dashed: the grip window"), 9.0, &ink(), Al::C, false);
    }

    fn map_fit(&self, x: f64, y: f64, w: f64, h: f64, pad: f64) -> Option<(f64, f64, f64, f64, f64)> {
        let mp = self.m.map.as_ref()?;
        if mp.xy.len() < 3 { return None }
        let (x0, x1) = mp.xy.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |a, p| (a.0.min(p.0), a.1.max(p.0)));
        let (z0, z1) = mp.xy.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |a, p| (a.0.min(p.1), a.1.max(p.1)));
        let r = self.r(x, y, w, h);
        let pd = pad * self.s;
        let sc = ((r[2] - 2.0 * pd) / (x1 - x0).max(1.0)).min((r[3] - 2.0 * pd) / (z1 - z0).max(1.0));
        Some((r[0] + r[2] / 2.0, r[1] + r[3] / 2.0, (x0 + x1) / 2.0, (z0 + z1) / 2.0, sc))
    }
    fn proj(f: &(f64, f64, f64, f64, f64), px: f64, pz: f64) -> Pt {
        [f.0 + (px - f.2) * f.4, f.1 - (pz - f.3) * f.4]
    }

    fn thick(&mut self, segs: &[(Pt, Pt)], w: f64, col: &str) {
        self.p.no_pen();
        self.p.set_brush(col);
        let hw = w / 2.0;
        for (a, b) in segs {
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let l = dx.hypot(dy);
            if l < 1e-9 { continue }
            let (nx, ny) = (-dy / l * hw, dx / l * hw);
            self.p.polygon(&[[a[0] + nx, a[1] + ny], [b[0] + nx, b[1] + ny], [b[0] - nx, b[1] - ny], [a[0] - nx, a[1] - ny]]);
        }
        for (a, b) in segs {
            self.p.ellipse(*a, hw, hw);
            self.p.ellipse(*b, hw, hw);
        }
    }

    fn map_line(&mut self, f: &(f64, f64, f64, f64, f64), width: f64, sectors: bool) {
        let Some(mp) = self.m.map.as_ref() else { return };
        let mut pts: Vec<Pt> = mp.xy.iter().map(|p| Self::proj(f, p.0, p.1)).collect();
        pts.push(pts[0]);
        let segs: Vec<(Pt, Pt)> = pts.windows(2).map(|w| (w[0], w[1])).collect();
        self.thick(&segs, ((width + 3.0) * self.s).max(2.0), &c(30, 32, 44));
        let road = (width * self.s).max(1.0);
        if !sectors || mp.secs.is_empty() {
            self.thick(&segs, road, &c(214, 216, 226));
            return;
        }
        let cols = [c(250, 220, 60), c(90, 200, 250), c(250, 120, 200), c(120, 230, 120), c(250, 160, 80)];
        let mut ss = mp.s.clone();
        ss.push(mp.l);
        let mut by: Vec<Vec<(Pt, Pt)>> = vec![vec![]; cols.len()];
        for (i, sg) in segs.iter().enumerate() {
            let sm = 0.5 * (ss[i] + ss[i + 1]);
            let k = (mp.secs.iter().filter(|b| **b <= sm).count() as i64 - 1).max(0) as usize;
            by[k % cols.len()].push(*sg);
        }
        for (k, g) in by.iter().enumerate() {
            if !g.is_empty() {
                self.thick(g, road, &cols[k]);
            }
        }
    }

    fn car_dot(&mut self, f: &(f64, f64, f64, f64, f64)) {
        let (x, z) = (self.m.g("x"), self.m.g("z"));
        if !(fin(x) && fin(z)) { return }
        let q = Self::proj(f, x, z);
        let rr = 6.5 * self.s;
        self.pdisc(q[0], q[1], rr, rr, &c(230, 20, 20), &white(), (1.5 * self.s).max(1.0));
    }

    fn trainer_mod(&mut self, x: f64, y: f64, w: f64, h: f64) {
        let m = self.m;
        let mw = 176.0;
        let f = self.map_fit(x, y, mw, h - 36.0, 6.0);
        let r = self.r(x, y, mw, h - 36.0);
        self.prect(r, &c(236, 236, 226), &edge_d(), self.s.max(1.0));
        if let Some(f) = &f {
            self.map_line(f, 3.0, false);
        }
        let tr = match &m.trainer {
            Some(t) if !t.pts.is_empty() => t,
            _ => {
                self.text(x + mw + 6.0, y, w - mw - 6.0, h - 36.0, "Waiting for the game's start points...", 13.0, &ink(), Al::C, true);
                self.text(x, y + h - 34.0, w, 32.0, "Shift-Tab: the next display module", 11.0, &ink(), Al::C, false);
                return;
            }
        };
        let (n, armed) = (tr.pts.len() as i64, tr.armed);
        if let Some(f) = &f {
            for k in 2..=n {
                let Some(q) = m.map_at(tr.pts[k as usize - 1].1) else { continue };
                let cc = Self::proj(f, q.0, q.1);
                let rr = 5.5 * self.s;
                let on = k == armed;
                self.pdisc(cc[0], cc[1], rr, rr, &if on { c(40, 220, 60) } else { c(250, 250, 250) }, &c(20, 20, 30), self.s.max(1.0));
                self.hot.push(([cc[0] / self.sx - 7.0, cc[1] / self.sy - 7.0, 14.0, 14.0], Hot::Go(k as usize)));
            }
            self.car_dot(f);
        }
        let (lx, lw) = (x + mw + 4.0, w - mw - 4.0);
        let rh = 19.0f64.min((h - 38.0) / (n.max(1) as f64));
        for k in 1..=n {
            let (name, sp, _sec) = &tr.pts[k as usize - 1];
            let yy = y + (k - 1) as f64 * rh;
            let on = k == armed || (k == 1 && armed <= 1);
            self.bx(lx, yy, lw, rh - 1.5, if on { "green" } else { "white" }, 2.0);
            self.led(lx + 9.0, yy + (rh - 1.5) / 2.0, 5.0, if on { "green" } else { "off" });
            self.text(lx + 18.0, yy, 22.0, rh - 1.5, &k.to_string(), 11.5, &ink(), Al::C, true);
            let nm = if k > 1 { name.clone() } else { format!("{name}  (off: R in the pits)") };
            self.text(lx + 42.0, yy, lw - 120.0, rh - 1.5, &nm, 12.0, &ink(), Al::L, true);
            self.text(lx + lw - 78.0, yy, 74.0, rh - 1.5, &if k > 1 { format!("{} m", thousands(*sp)) } else { String::new() }, 11.5, &ink(), Al::R, true);
            self.hot.push(([lx, yy, lw, rh - 1.5], Hot::Go(k as usize)));
        }
        let sy = y + h - 34.0;
        if !tr.allowed {
            self.bx(x, sy, w, 32.0, "red", 3.0);
            self.text_o(x, sy, w, 32.0, "Practice sessions only: no start points in a race or a replay", 13.0, &white(), Al::C, true, Some(c(90, 0, 0)));
            return;
        }
        let ld = m.g("lapdist");
        self.bx(x, sy, w, 32.0, "cream", 3.0);
        if (2..=n).contains(&armed) {
            let cur = &tr.pts[armed as usize - 1];
            let info = if fin(ld) {
                format!("{}   {} m   now {} m", if !cur.2.is_empty() && cur.2 != cur.0 { format!("{}  -  {}", cur.0, cur.2) } else { cur.0.clone() }, thousands(cur.1), thousands(ld))
            } else {
                String::new()
            };
            self.text(x + 6.0, sy, w - 12.0, 16.0, &info, 11.5, &ink(), Al::L, true);
            self.text(x + 6.0, sy + 15.0, w - 12.0, 16.0, "R in the game: start here again    Enter: again    Ctrl-N: the next point", 10.5, &ink(), Al::L, false);
        } else {
            self.text(x + 6.0, sy, w - 12.0, 32.0, "Ctrl-N (or a click) puts the car at a start point; R then restarts there", 12.0, &ink(), Al::L, false);
        }
    }

    fn trackimage(&mut self, x: f64, y: f64, w: f64, h: f64) {
        let m = self.m;
        let mw = w * 0.60;
        let r = self.r(x, y, mw, h);
        self.prect(r, &c(52, 70, 56), &edge_d(), self.s.max(1.0));
        match self.map_fit(x, y, mw, h, 10.0) {
            None => self.text(x, y, mw, h, "Waiting for the track map...", 13.0, &white(), Al::C, true),
            Some(f) => {
                self.map_line(&f, 4.0, true);
                let secs = m.map.as_ref().map(|mp| mp.secs.clone()).unwrap_or_default();
                for (j, b) in secs.iter().enumerate() {
                    if let Some(q) = m.map_at(*b) {
                        let cc = Self::proj(&f, q.0, q.1);
                        self.pdisc(cc[0], cc[1], 4.0 * self.s, 4.0 * self.s, &white(), &c(20, 20, 20), self.s.max(1.0));
                        self.text_o(cc[0] / self.sx + 4.0, cc[1] / self.sy - 16.0, 30.0, 14.0, &format!("S{}", j + 1), 10.0, &white(), Al::L, true, Some(c(20, 20, 20)));
                    }
                }
                self.car_dot(&f);
            }
        }
        let nsr = m.gd("nsec", 3.0);
        let ns = (if fin(nsr) { nsr as i64 } else { 3 }).clamp(1, 5) as usize;
        let cs = m.gd("cursec", 0.0);
        let cur = if fin(cs) { cs as i64 } else { 0 };
        let (tx, tw) = (x + mw + 6.0, w - mw - 6.0);
        let rh = 30.0f64.min((h - 22.0) / (ns as f64 + 1.0));
        self.text(tx, y, tw * 0.3, 18.0, "Sector", 11.0, &ink(), Al::L, true);
        self.text(tx + tw * 0.3, y, tw * 0.36, 18.0, "time", 11.0, &ink(), Al::C, true);
        self.text(tx + tw * 0.66, y, tw * 0.34, 18.0, "+/-", 11.0, &ink(), Al::C, true);
        for j in 1..=ns {
            let yy = y + 20.0 + (j - 1) as f64 * rh;
            let (tnow, tl, dd) = (m.g(&format!("sn{j}")), m.g(&format!("sl{j}")), m.g(&format!("sd{j}")));
            let t = if fin(tnow) { tnow } else { tl };
            let curj = j as i64 == cur;
            self.bx(tx, yy, tw * 0.28, rh - 3.0, if curj { "yellow" } else { "dark" }, 2.0);
            self.text(tx, yy, tw * 0.28, rh - 3.0, &format!("S{j}"), 13.0, &if curj { ink() } else { white() }, Al::C, true);
            self.cell(tx + tw * 0.3, yy, tw * 0.34, rh - 3.0, &if fin(t) { fmt_sec(t) } else { String::new() }, "white", &ink(), 0.6);
            let col = if !fin(dd) { "grey" } else if dd <= 0.0 { "green" } else { "yellow" };
            self.cell(tx + tw * 0.66, yy, tw * 0.34, rh - 3.0, &if fin(dd) { format!("{dd:+.3}") } else { String::new() }, col, &ink(), 0.6);
        }
        let yy = y + 20.0 + ns as f64 * rh;
        let dl = m.g("delta");
        let ok = m.gd("dvalid", 0.0) > 0.5 && fin(dl);
        self.text(tx, yy, tw * 0.3, rh - 3.0, "Delta", 12.0, &ink(), Al::L, true);
        self.cell(tx + tw * 0.3, yy, tw * 0.7, rh - 3.0, &if ok { format!("{dl:+.2}") } else { String::new() }, if !ok { "grey" } else if dl <= 0.0 { "green" } else { "red" }, &ink(), 0.6);
    }

    fn debugmod(&mut self, x: f64, y: f64, w: f64, h: f64) {
        let m = self.m;
        let rows = [
            format!("samples {}   last sample at {} s", m.n, num(m.g("t"), "{:.1}")),
            format!("schema {} fields   {} / {} / {}", m.names.len(), if m.track.is_empty() { "-" } else { &m.track }, if m.car.is_empty() { "-" } else { &m.car }, if m.setup.is_empty() { "-" } else { &m.setup }),
            format!("sim time {} s   seq {}   session {}", num(m.g("t"), "{:.1}"), n0(m.g("seq")), session_name(m)),
            format!("part lap {}", if m.gd("tvoid", 0.0) > 0.5 { "yes" } else { "no" }),
            format!("canvas {:.0} x {:.0} px   scale {:.2}", DW * self.sx, DH * self.sy, self.s),
        ];
        let rh = h / rows.len() as f64;
        for (k, r) in rows.iter().enumerate() {
            self.bx(x, y + k as f64 * rh, w, rh - 3.0, "white", 2.0);
            self.text(x + 6.0, y + k as f64 * rh, w - 12.0, rh - 3.0, r, 11.5, &ink(), Al::L, false);
        }
    }

    fn tyre_pic(&mut self, x: f64, y: f64, w: f64, h: f64, lost: bool) {
        let r = self.r(x, y, w, h);
        let (x0, y0, x1, y1, cw, ch) = (r[0], r[1], r[0] + r[2], r[1] + r[3], r[2], r[3]);
        let mut pts: Vec<Pt> = vec![[x0, y1], [x0, y0 + ch * 0.42]];
        let cubic = |v: &mut Vec<Pt>, a: Pt, b: Pt, cc: Pt, d: Pt| {
            for k in 1..=8 {
                let t = k as f64 / 8.0;
                let u = 1.0 - t;
                v.push([u * u * u * a[0] + 3.0 * u * u * t * b[0] + 3.0 * u * t * t * cc[0] + t * t * t * d[0], u * u * u * a[1] + 3.0 * u * u * t * b[1] + 3.0 * u * t * t * cc[1] + t * t * t * d[1]]);
            }
        };
        cubic(&mut pts, [x0, y0 + ch * 0.42], [x0, y0 + ch * 0.02], [x0 + cw * 0.12, y0], [x0 + cw * 0.5, y0]);
        cubic(&mut pts, [x0 + cw * 0.5, y0], [x1 - cw * 0.12, y0], [x1, y0 + ch * 0.02], [x1, y0 + ch * 0.42]);
        pts.push([x1, y1]);
        if lost { self.grad_poly(&pts, r, &c(255, 120, 255), &c(236, 0, 236), &c(120, 0, 120), self.lw(1.0)); }
        else { self.grad_poly(&pts, r, &c(190, 190, 210), &c(14, 14, 28), &c(20, 20, 30), self.lw(1.0)); }
        let n = 9;
        for k in -n..=n {
            let fx = 0.5 + k as f64 / (2 * n) as f64;
            let side = if k >= 0 { 1.0 } else { -1.0 };
            let fe = |o: f64| (fx + side * o).clamp(0.02, 0.98);
            let mut g: Vec<Pt> = vec![[x0 + cw * fx, y0 + ch * 0.06]];
            cubic(&mut g, [x0 + cw * fx, y0 + ch * 0.06], [x0 + cw * fx, y0 + ch * 0.25], [x0 + cw * fe(0.10), y0 + ch * 0.45], [x0 + cw * fe(0.16), y0 + ch * 0.62]);
            self.ppath(&g, &ca(20, 22, 40, 210), (cw * 0.022).max(1.0));
        }
    }

    fn chip(&mut self, x: f64, y: f64, w: f64, h: f64, green: bool) {
        for k in 0..5 {
            let yy = y + h * (0.12 + 0.19 * k as f64);
            for (a, b) in [(x - 10.0, x), (x + w, x + w + 10.0)] {
                self.pline(self.pt(a, yy), self.pt(b, yy), &c(220, 222, 226), self.lw(2.5));
            }
        }
        let r = self.r(x, y, w, h);
        self.p.gbox(r, &c(232, 206, 132), &c(150, 120, 60), true, 4.0 * self.s, &c(80, 60, 20), self.lw(1.0));
        let lab = self.r(x + w * 0.22, y + h * 0.22, w * 0.56, h * 0.66);
        self.prect(lab, &c(238, 236, 226), &c(60, 50, 30), self.lw(0.8));
        self.p.set_font(7.0, true);
        self.p.set_pen(&c(30, 30, 30), 1.0);
        self.p.text_r(lab, ALIGN_CENTER, "1967");
        self.led(x + w / 2.0, y + h * 0.11, 4.5, if green { "green" } else { "red" });
    }

    fn tyres(&mut self, x: f64, y: f64, w: f64, h: f64) {
        let m = self.m;
        self.panel(x, y, w, h, "Temperatures and Pressures", None);
        let (avg_s, avg_c) = if m.avg_mode { m.tyre_avg().map_or((None, None), |(a, b)| (Some(a), Some(b))) } else { (None, None) };
        let adv = if m.avg_mode { m.advice() } else { [None; 4] };
        let (lo, hi) = (m.g("tlo"), m.g("thi"));
        let tcol = move |v: f64| -> &'static str {
            if !fin(v) || !fin(lo) { "blue" } else if v < lo { "blue" } else if v > hi { "red" } else { "green" }
        };
        let (gw, ch) = (164.0, 44.0);
        let cwid = gw / 3.0;
        let gx = [x + 6.0, x + w - 6.0 - gw];
        let cxm = x + w / 2.0;
        let (ty_f, ty_r) = (y + 22.0, y + h - 100.0);
        let (r_ff, r_fc, r_g, r_rc, r_rf) = (y + 120.0, y + 188.0, y + 238.0, y + 286.0, y + h - 148.0);
        let (chx, chw) = (cxm - 15.0, 30.0);
        let (chy, chh) = (r_fc + 6.0, r_rc + ch - 6.0 - (r_fc + 6.0));
        let wire = c(238, 186, 64);
        let wire_d = c(120, 90, 30);
        let ww = self.lw(2.2);
        for side in 0..2 {
            for k in 0..3 {
                let cxk = gx[side] + (k as f64 + 0.5) * cwid;
                let kk = k as f64;
                let tip = if side == 0 { chx + 4.0 + 4.0 * kk } else { chx + chw - 4.0 - 4.0 * (2.0 - kk) };
                let lv = r_ff + ch + 7.0 + (if side == 0 { 2.0 - kk } else { kk }) * 5.0;
                let lv2 = r_rf - 7.0 - (if side == 0 { 2.0 - kk } else { kk }) * 5.0;
                let a = [self.pt(cxk, r_ff + ch), self.pt(cxk, lv), self.pt(tip, lv), self.pt(tip, chy)];
                let b = [self.pt(cxk, r_rf), self.pt(cxk, lv2), self.pt(tip, lv2), self.pt(tip, chy + chh)];
                for path in [&a[..], &b[..]] {
                    self.ppath(path, &wire_d, ww + 1.2 * self.s);
                    self.ppath(path, &wire, ww);
                }
            }
            for rk in [r_fc, r_rc] {
                let yy = rk + ch / 2.0;
                let (a, b) = if side == 0 { (gx[side] + gw, chx - 10.0) } else { (chx + chw + 10.0, gx[side]) };
                self.pline(self.pt(a, yy), self.pt(b, yy), &wire_d, ww + 1.2 * self.s);
                self.pline(self.pt(a, yy), self.pt(b, yy), &wire, ww);
            }
        }
        let live = self.live;
        self.chip(chx, chy, chw, chh, !live || m.ended);
        for (i, wh) in WHEELS.iter().enumerate() {
            let side = if i == 0 || i == 2 { 0 } else { 1 };
            let front = i < 2;
            let x0 = gx[side];
            let tyy = if front { ty_f } else { ty_r };
            self.tyre_pic(x0, tyy, gw, 96.0, !m.avg_mode && m.traction_lost(wh));
            let lab = c(205, 208, 222);
            self.text(x0 + 4.0, tyy + 44.0, 56.0, 14.0, "Setup", 11.0, &lab, Al::C, false);
            self.text(x0 + gw / 2.0 - 26.0, tyy + 58.0, 52.0, 14.0, "kPa", 11.0, &lab, Al::C, false);
            self.text(x0 + gw - 60.0, tyy + 44.0, 56.0, 14.0, "Live", 11.0, &lab, Al::C, false);
            let (pc, ph) = (m.w(wh, "pc"), m.w(wh, "ph"));
            self.digits(x0 + 2.0, tyy + 58.0, 60.0, 36.0, &n0(pc), &if fin(pc) { white() } else { dimink() }, 0.80, Al::C);
            if let Some(a) = adv[i] {
                self.cell(x0 + gw - 62.0, tyy + 58.0, 58.0, 36.0, &n0(ph), a, &ink(), 0.72);
            } else {
                self.bx(x0 + gw - 62.0, tyy + 58.0, 58.0, 36.0, "dark", 2.5);
                self.digits(x0 + gw - 62.0, tyy + 58.0, 58.0, 36.0, &n0(ph), &if fin(ph) { white() } else { dimink() }, 0.72, Al::C);
            }
            let mut surf: [f64; 3] = std::array::from_fn(|k| m.w(wh, ["si", "sm", "so"][k]));
            let mut carc: [f64; 3] = std::array::from_fn(|k| m.w(wh, ["ci", "cm", "co"][k]));
            if let (Some(a), Some(b)) = (&avg_s, &avg_c) {
                surf = a[i];
                carc = b[i];
            } else if m.avg_mode {
                surf = [f64::NAN; 3];
                carc = [f64::NAN; 3];
            }
            let order: [usize; 3] = if side == 0 { [2, 1, 0] } else { [0, 1, 2] };
            let (fr, cr) = (if front { r_ff } else { r_rf }, if front { r_fc } else { r_rc });
            for (k, z) in order.iter().enumerate() {
                let cx0 = x0 + k as f64 * cwid;
                let hint = match adv[i] {
                    Some("red") if *z == 1 => Some("red"),
                    Some("cyan") if *z == 1 => Some("cyan"),
                    Some("yellow") if *z != 1 => Some("yellow"),
                    _ => None,
                };
                self.cell(cx0 + 1.5, fr, cwid - 3.0, ch, &n0(surf[*z]), hint.unwrap_or_else(|| tcol(surf[*z])), &ink(), 0.68);
                self.cell(cx0 + 1.5, cr, cwid - 3.0, ch, &n0(carc[*z]), tcol(carc[*z]), &ink(), 0.68);
            }
            let (mu, wear) = (m.w(wh, "mu"), m.w(wh, "wear"));
            let wp = if fin(wear) { 100.0 * (1.0 - wear) } else { wear };
            self.text_o(x0 + 6.0, tyy + 24.0, gw - 12.0, 16.0, &format!("grip {}   wear {} %", num(mu, "{:.3}"), num(wp, "{:.1}")), 10.5, &white(), Al::C, true, Some(c(30, 30, 50)));
        }
        for fr in [r_ff, r_rf] {
            if m.avg_mode {
                let tag = ["Friction", "G-Force RIGHT", "G-Force LEFT", "G-Force L+R", "Power"][m.rec_mode];
                if m.rec_mode > 0 {
                    let r = self.r(cxm - 37.0, fr + 10.0, 74.0, ch - 20.0);
                    self.pgrect(r, &c(30, 10, 190), &c(30, 10, 190), false, "none", 0.0);
                    self.tb(cxm - 37.0, fr + 10.0, 74.0, ch - 20.0, tag, 11.0, &white());
                } else {
                    self.text_o(cxm - 37.0, fr, 74.0, ch, tag, 13.0, &white(), Al::C, true, Some(c(70, 74, 90)));
                }
            } else {
                self.text_o(cxm - 37.0, fr, 74.0, ch, "Live", 13.0, &white(), Al::C, true, Some(c(70, 74, 90)));
            }
        }
        let ab = [cxm - 37.0, y + 50.0, 74.0, 30.0];
        let armed = m.avg_mode && m.armed;
        self.box2(ab[0], ab[1], ab[2], ab[3], &g2((206, 208, 216), (170, 172, 182)), 1.0, Some(if armed { c(30, 190, 40) } else { edge_d() }));
        if armed {
            self.p.set_pen(&c(40, 220, 50), (3.0 * self.s).max(1.5));
            self.p.no_brush();
            let r = self.r(ab[0], ab[1], ab[2], ab[3]);
            self.p.rect(r);
        }
        let bxr = self.r(ab[0] + 6.0, ab[1] + 8.0, 14.0, 14.0);
        self.prect(bxr, &white(), &c(60, 60, 70), self.lw(1.0));
        if m.avg_mode {
            let pts = [[bxr[0] + bxr[2] * 0.2, bxr[1] + bxr[3] / 2.0], [bxr[0] + bxr[2] * 0.42, bxr[1] + bxr[3] * 0.8], [bxr[0] + bxr[2] * 0.85, bxr[1] + bxr[3] * 0.15]];
            self.ppath(&pts, &c(20, 20, 30), (2.2 * self.s).max(1.5));
        }
        self.text(ab[0] + 22.0, ab[1], 50.0, 30.0, "Avg.", 13.0, &ink(), Al::C, false);
        self.hot.push((ab, Hot::ToggleAvg));
        if m.avg_mode && !m.armed {
            self.text(cxm - 40.0, y + 82.0, 80.0, 30.0, &format!("from {:.0} C\nor {:.0} s", m.arm_temp(), (DashModel::ARM_S - m.run_s).max(0.0)), 9.0, &ink(), Al::C, false);
        } else if m.avg_mode {
            self.text(cxm - 40.0, y + 82.0, 80.0, 16.0, &format!("{:.0} s recorded", m.wsum[m.rec_mode]), 9.0, &ink(), Al::C, false);
        }
        let gs = m.gscore;
        let tot = gs[0] + gs[1];
        for (side, (title, v)) in [("G-SCORE RIGHT", gs[0]), ("G-SCORE LEFT", gs[1])].into_iter().enumerate() {
            let pct = if tot > 0.5 { format!("{:.0} %", 100.0 * v / tot) } else { "-- %".into() };
            if side == 0 {
                self.cell(gx[0], r_g, 92.0, 42.0, &format!("{v:.0}"), "magenta", &white(), 0.66);
                self.text(gx[0] + 94.0, r_g + 2.0, 86.0, 18.0, title, 10.5, &ink(), Al::L, true);
                self.text(gx[0] + 94.0, r_g + 21.0, 60.0, 18.0, &pct, 11.0, &ink(), Al::L, true);
            } else {
                self.cell(gx[1] + gw - 92.0, r_g, 92.0, 42.0, &format!("{v:.0}"), "magenta", &white(), 0.66);
                self.text(gx[1] + gw - 182.0, r_g + 2.0, 88.0, 18.0, title, 10.5, &ink(), Al::R, true);
                self.text(gx[1] + gw - 154.0, r_g + 21.0, 60.0, 18.0, &pct, 11.0, &ink(), Al::R, true);
            }
        }
        if fin(lo) {
            self.text(cxm - 40.0, y + h - 30.0, 80.0, 24.0, &format!("{lo:.0}-{hi:.0} C"), 10.0, &ink(), Al::C, false);
        }
    }

    fn pedals(&mut self, x: f64, y: f64, w: f64, h: f64) {
        let m = self.m;
        let r = self.r(x, y, w, h);
        self.p.gbox(r, &panel_c(), &panel_c(), false, 3.0 * self.s, &edge_d(), self.lw(1.0));
        let cols = [(m.g("throttle"), "T", c(40, 200, 60)), (m.g("brake"), "B", c(230, 40, 40)), (m.g("clutch"), "C", c(70, 120, 240))];
        let bw = (w - 8.0) / 3.0;
        for (k, (v, name, col)) in cols.iter().enumerate() {
            let bx = x + 4.0 + k as f64 * bw;
            self.cell(bx + 1.0, y + 6.0, bw - 2.0, 22.0, &n0(if fin(*v) { 100.0 * v } else { *v }), "white", &ink(), 0.62);
            let bar = self.r(bx + bw * 0.22, y + 34.0, bw * 0.56, h - 62.0);
            self.pgrect(bar, &c(170, 172, 180), &c(220, 222, 228), true, &c(70, 72, 84), self.lw(1.0));
            if fin(*v) {
                let f = v.clamp(0.0, 1.0);
                let fr = [bar[0], bar[1] + bar[3] - bar[3] * f, bar[2], bar[3] * f];
                self.pgrect(fr, &lighter(col, 140.0), col, true, "none", 0.0);
            }
            self.tb(bx, y + h - 26.0, bw, 20.0, name, 12.0, &ink());
        }
    }

    fn split(&mut self, x: f64, y: f64, w: f64, h: f64) {
        let m = self.m;
        self.panel(x, y, w, h, "Sector / Split", None);
        let nsec = m.gd("nsec", 3.0);
        let ns = (if fin(nsec) { nsec as i64 } else { 3 }).clamp(1, 5) as usize;
        let (x0, nw) = (x + 5.0, 92.0);
        let cw = (w - 10.0 - nw) / (ns + 1) as f64;
        let rh = 30.0;
        let cs = m.gd("cursec", 0.0);
        let cur = if fin(cs) { cs as i64 } else { 0 };
        let mut yy = y + 21.0;
        self.bx(x0, yy, nw - 2.0, rh, "white", 2.5);
        self.text(x0, yy, nw - 6.0, rh, "Sectors", 13.0, &ink(), Al::R, true);
        for k in 1..=ns {
            let (v, best) = (m.g(&format!("sn{k}")), m.g(&format!("sb{k}")));
            let xx = x0 + nw + (k - 1) as f64 * cw;
            if k as i64 == cur && !fin(v) {
                self.cell(xx, yy, cw - 2.0, rh, "-STOP-", "white", &ink(), 0.56);
                continue;
            }
            let col = if !fin(v) { "white" } else if fin(best) && v <= best + 1e-3 { "green" } else { "yellow" };
            self.cell(xx, yy, cw - 2.0, rh, &if fin(v) { fmt_sec(v) } else { "---".into() }, col, &ink(), 0.62);
        }
        self.cell(x0 + nw + ns as f64 * cw, yy, cw - 2.0, rh, &fmt_lap(m.g("laptime")), "white", &ink(), 0.62);
        yy += rh + 2.0;
        self.bx(x0, yy, nw - 2.0, rh, "white", 2.5);
        self.text(x0, yy, nw - 6.0, rh, "Best Sect.", 13.0, &ink(), Al::R, true);
        for k in 1..=ns {
            let v = m.g(&format!("sb{k}"));
            self.cell(x0 + nw + (k - 1) as f64 * cw, yy, cw - 2.0, rh, &if fin(v) { fmt_sec(v) } else { "---".into() }, "blue", &ink(), 0.62);
        }
        let bl = m.g("bestlap");
        self.cell(x0 + nw + ns as f64 * cw, yy, cw - 2.0, rh, &if fin(bl) { fmt_lap(bl) } else { "---".into() }, "blue", &ink(), 0.62);
        yy += rh + 2.0;
        self.bx(x0, yy, nw - 2.0, rh, "white", 2.5);
        self.text(x0, yy, nw - 6.0, rh, "+/-", 13.0, &ink(), Al::R, true);
        for k in 1..=ns {
            let d = m.g(&format!("sd{k}"));
            let col = if !fin(d) { "white" } else if d <= 0.0 { "green" } else { "yellow" };
            self.cell(x0 + nw + (k - 1) as f64 * cw, yy, cw - 2.0, rh, &num(d, "{:+.3}"), col, &ink(), 0.62);
        }
        let ll = m.g("lastlap");
        let d = if fin(ll) && fin(bl) && ll > 0.0 && bl > 0.0 { ll - bl } else { f64::NAN };
        self.cell(x0 + nw + ns as f64 * cw, yy, cw - 2.0, rh, &num(d, "{:+.3}"), if !fin(d) { "white" } else if d <= 0.0 { "green" } else { "yellow" }, &ink(), 0.62);
        yy += rh + 4.0;
        let lp = m.gd("laps", 0.0);
        let laps = if fin(lp) { lp as i64 } else { 0 };
        let rl = m.gd("racelaps", 0.0);
        let lapr = format!("{}/{}", laps + 1, if fin(rl) && rl > 0.0 { (rl as i64 - laps).to_string() } else { "-".into() });
        let items: [(&str, String, &str); 6] = [
            ("SpeedMax", if m.vmax > 0.0 { n0(m.vmax * 3.6) } else { "---".into() }, "white"),
            ("Lap/Remain", lapr, "white"),
            ("Run", m.run_laps.to_string(), "white"),
            ("Meter", n0(m.g("lapdist")), "white"),
            ("Total Kms", num(m.km, "{:.1}"), "white"),
            ("Best Lap", fmt_lap(bl), "cream"),
        ];
        let iw = (w - 10.0) / items.len() as f64;
        for (k, (t, v, col)) in items.iter().enumerate() {
            let xx = x0 + k as f64 * iw;
            self.bx(xx, yy, iw - 2.0, 18.0, if *col == "cream" { "cream" } else { "white" }, 2.5);
            self.text(xx, yy, iw - 2.0, 18.0, t, 11.5, &if v != "---" { ink() } else { dimink() }, Al::C, true);
            self.cell(xx, yy + 19.0, iw - 2.0, 30.0, v, col, &ink(), 0.62);
        }
    }

    fn techpanel(&mut self, x: f64, y: f64, w: f64, h: f64) {
        self.panel(x, y, w, h, TECH_MODULES[self.m.tech], Some(Hot::NextTech));
        let (x, y, w, h) = (x + 4.0, y + 20.0, w - 8.0, h - 24.0);
        match self.m.tech {
            0 => self.diffbrake(x, y, w, h),
            1 => self.gforce(x, y, w, h),
            2 => self.gearbox(x, y, w, h),
            3 => self.wheellock(x, y, w, h),
            _ => self.difflock(x, y, w, h),
        }
    }

    fn subpanel(&mut self, x: f64, y: f64, w: f64, h: f64, title: &str) {
        let r = self.r(x, y, w, h);
        self.prect(r, &c(150, 152, 164), &edge_d(), self.lw(1.0));
        let t = self.r(x + 8.0, y + 3.0, (w - 16.0).min(170.0), 22.0);
        self.prect(t, &c(84, 88, 100), &c(200, 202, 212), self.lw(1.0));
        self.text(x + 12.0, y + 3.0, (w - 20.0).min(166.0), 22.0, title, 14.0, &c(240, 240, 246), Al::L, false);
    }

    fn diff_pic(&mut self, cx: f64, cy: f64, rad: f64) {
        let c0 = self.pt(cx, cy);
        let u = rad / 40.0;
        let (sx, sy) = (self.sx * u, self.sy * u);
        let r = |x: f64, y: f64, w: f64, h: f64| -> Rect { [c0[0] + x * sx, c0[1] + y * sy, w * sx, h * sy] };
        let pt = |x: f64, y: f64| -> Pt { [c0[0] + x * sx, c0[1] + y * sy] };
        let lw = self.lw(1.0);
        for side in [-1.0f64, 1.0] {
            let rr = r(if side < 0.0 { -62.0 } else { 30.0 }, -5.0, 32.0, 10.0);
            self.pgrect(rr, &c(236, 238, 244), &c(120, 124, 136), false, &c(50, 52, 60), lw);
        }
        let case = r(-32.0, -30.0, 64.0, 60.0);
        self.p.gbox(case, &c(214, 218, 228), &c(110, 116, 132), false, 8.0 * sx, &c(40, 42, 52), self.lw(1.2));
        self.prect(r(-27.0, -24.0, 54.0, 48.0), &c(46, 48, 60), &c(30, 30, 40), lw);
        let flange = r(-40.0, -46.0, 13.0, 92.0);
        self.pgrect(flange, &c(120, 126, 140), &c(236, 240, 248), true, &c(40, 42, 52), lw);
        for k in 0..13 {
            let y0 = -46.0 + k as f64 * 92.0 / 13.0;
            self.p.set_pen(&c(40, 42, 52), lw);
            self.p.set_brush(&c(160, 166, 180));
            self.p.polygon(&[pt(-27.0, y0 + 2.0), pt(-23.0, y0 + 3.5), pt(-27.0, y0 + 5.0)]);
        }
        for yb in [-38.0, -20.0, 20.0, 38.0] {
            self.pdisc(pt(-36.0, yb)[0], pt(-36.0, yb)[1], 1.6 * sx, 1.6 * sy, &c(70, 72, 84), &c(40, 42, 52), lw);
        }
        self.p.set_pen(&c(110, 80, 0), lw);
        self.p.set_brush(&c(235, 200, 70));
        self.p.polygon(&[pt(-26.0, 34.0), pt(-14.0, 30.0), pt(-12.0, 44.0), pt(-24.0, 50.0)]);
        self.p.set_pen(&c(50, 52, 60), lw);
        self.p.set_brush(&c(180, 184, 196));
        self.p.polygon(&[pt(-21.0, 47.0), pt(-15.0, 45.0), pt(-8.0, 58.0), pt(-14.0, 60.0)]);
        for side in [-1.0f64, 1.0] {
            for k in 0..7 {
                let xk = if side < 0.0 { -25.0 + k as f64 * 2.4 } else { 25.0 - (k as f64 + 1.0) * 2.4 };
                let fr = k % 2 == 0;
                self.p.no_pen();
                self.p.set_brush(&if fr { c(214, 140, 52) } else { c(206, 210, 222) });
                self.p.rect(r(xk, if fr { -20.0 } else { -18.0 }, 2.0, if fr { 40.0 } else { 36.0 }));
            }
        }
        for x0 in [-8.5, 4.5] {
            self.pgrect(r(x0, -20.0, 4.0, 40.0), &c(150, 190, 236), &c(70, 110, 170), false, &c(30, 50, 80), lw);
        }
        self.p.set_pen(&c(20, 20, 30), lw);
        self.p.set_brush(&c(46, 48, 60));
        self.p.polygon(&[pt(-8.5, -4.0), pt(-4.5, 0.0), pt(-8.5, 4.0)]);
        self.p.polygon(&[pt(8.5, -4.0), pt(4.5, 0.0), pt(8.5, 4.0)]);
        for side in [-1.0f64, 1.0] {
            self.p.set_pen(&c(110, 80, 0), lw);
            self.p.set_brush(&c(235, 200, 70));
            self.p.polygon(&[pt(side * 10.5, -14.0), pt(side * 7.5, -9.0), pt(side * 7.5, 9.0), pt(side * 10.5, 14.0)]);
        }
        self.pgrect(r(-1.5, -18.0, 3.0, 36.0), &c(236, 238, 244), &c(120, 124, 136), false, &c(50, 52, 60), lw);
        for sgn in [-1.0f64, 1.0] {
            self.p.set_pen(&c(110, 80, 0), lw);
            self.p.set_brush(&c(235, 200, 70));
            self.p.polygon(&[pt(-5.0, sgn * 15.0), pt(5.0, sgn * 15.0), pt(3.0, sgn * 8.0), pt(-3.0, sgn * 8.0)]);
        }
    }

    fn disc_pic(&mut self, cx: f64, cy: f64, rad: f64) {
        let c0 = self.pt(cx, cy);
        let (rx, ry) = (rad * self.sx, rad * self.sy);
        self.pdisc(c0[0], c0[1], rx, ry, &c(52, 54, 62), &c(10, 10, 12), self.lw(1.0));
        self.p.set_pen(&c(20, 20, 24), 1.0);
        self.p.set_brush(&c(20, 20, 24));
        for k in 0..18 {
            let a = 2.0 * std::f64::consts::PI * k as f64 / 18.0;
            for rr in [0.72, 0.84] {
                self.p.ellipse([c0[0] + rx * rr * (a + rr).cos(), c0[1] + ry * rr * (a + rr).sin()], rx * 0.035, ry * 0.035);
            }
        }
        self.pdisc(c0[0], c0[1], rx * 0.45, ry * 0.45, &c(190, 194, 204), &c(40, 40, 46), self.lw(1.0));
        self.p.set_brush(&c(60, 62, 70));
        for k in 0..5 {
            let a = 2.0 * std::f64::consts::PI * k as f64 / 5.0 - std::f64::consts::FRAC_PI_2;
            self.p.ellipse([c0[0] + rx * 0.30 * a.cos(), c0[1] + ry * 0.30 * a.sin()], rx * 0.05, ry * 0.05);
        }
        let cal = [c0[0] + rx * 0.62, c0[1] - ry * 0.55, rx * 0.55, ry * 1.10];
        self.grad_poly(&[[cal[0], cal[1]], [cal[0] + cal[2], cal[1]], [cal[0] + cal[2], cal[1] + cal[3]], [cal[0], cal[1] + cal[3]]], cal, &c(236, 238, 242), &c(150, 154, 164), &c(50, 50, 58), self.lw(1.0));
    }

    fn drum_pic(&mut self, cx: f64, cy: f64, rad: f64) {
        let c0 = self.pt(cx, cy);
        let (rx, ry) = (rad * self.s, rad * self.s);
        let pp = |r: f64, a: f64| -> Pt { [c0[0] + rx * r * a.cos(), c0[1] + ry * r * a.sin()] };
        for k in 0..28 {
            let a = 2.0 * std::f64::consts::PI * k as f64 / 28.0;
            self.p.set_pen(&c(60, 62, 70), self.lw(0.6));
            self.p.set_brush(&c(172, 176, 186));
            self.p.polygon(&[pp(0.86, a - 0.05), pp(1.0, a - 0.035), pp(1.0, a + 0.035), pp(0.86, a + 0.05)]);
        }
        self.pdisc(c0[0], c0[1], rx * 0.88, ry * 0.88, &c(170, 174, 186), &c(40, 42, 50), self.lw(1.2));
        self.pdisc(c0[0], c0[1], rx * 0.78, ry * 0.78, &c(70, 72, 80), &c(30, 30, 36), self.lw(1.0));
        self.pdisc(c0[0], c0[1], rx * 0.72, ry * 0.72, &c(46, 48, 56), &c(30, 30, 36), self.lw(1.0));
        for side in [-1.0f64, 1.0] {
            let a0 = std::f64::consts::FRAC_PI_2 - side * std::f64::consts::FRAC_PI_2;
            let span = 66f64.to_radians();
            for (r_out, r_in, fill, edge) in [(0.70, 0.60, c(150, 92, 46), c(60, 30, 10)), (0.60, 0.52, c(196, 200, 210), c(40, 42, 50))] {
                let mut pts: Vec<Pt> = (0..=18).map(|q| pp(r_out, a0 - span + 2.0 * span * q as f64 / 18.0)).collect();
                pts.extend((0..=18).rev().map(|q| pp(r_in, a0 - span + 2.0 * span * q as f64 / 18.0)));
                self.p.set_pen(&edge, self.lw(1.0));
                self.p.set_brush(&fill);
                self.p.polygon(&pts);
            }
        }
        let wc = [c0[0] - rx * 0.20, c0[1] - ry * 0.70, rx * 0.40, ry * 0.12];
        let quad = |r: [f64; 4]| -> Vec<Pt> { vec![[r[0], r[1]], [r[0] + r[2], r[1]], [r[0] + r[2], r[1] + r[3]], [r[0], r[1] + r[3]]] };
        self.grad_poly(&quad(wc), wc, &c(240, 200, 120), &c(170, 110, 30), &c(30, 30, 36), self.lw(1.0));
        self.p.set_pen(&c(30, 30, 36), self.lw(1.0));
        self.p.set_brush(&c(150, 154, 164));
        self.p.polygon(&quad([c0[0] - rx * 0.12, c0[1] + ry * 0.58, rx * 0.24, ry * 0.12]));
        for yy in [-0.44, 0.44] {
            let pts: Vec<Pt> = (0..11).map(|q| [c0[0] + rx * (-0.30 + 0.6 * q as f64 / 10.0), c0[1] + ry * (yy + if q % 2 == 1 { 0.035 } else { -0.035 })]).collect();
            self.ppath(&pts, &c(220, 60, 50), self.lw(1.4));
        }
        self.pdisc(c0[0], c0[1], rx * 0.24, ry * 0.24, &c(200, 204, 212), &c(40, 40, 46), self.lw(1.0));
        self.p.set_brush(&c(60, 62, 70));
        for q in 0..4 {
            let a = 2.0 * std::f64::consts::PI * q as f64 / 4.0 + std::f64::consts::FRAC_PI_4;
            self.p.ellipse(pp(0.16, a), rx * 0.035, ry * 0.035);
        }
    }

    fn hits_cell(&mut self, x: f64, y: f64, w: f64, n: u32) {
        self.text(x, y, w, 14.0, "Hits", 10.0, &c(214, 216, 226), Al::C, false);
        self.cell(x, y + 14.0, w, 32.0, &n.to_string(), "blue", &ink(), 0.66);
    }

    fn diffbrake(&mut self, x: f64, y: f64, w: f64, h: f64) {
        let m = self.m;
        let half = w / 2.0;
        let (dx, bx) = (x, x + half + 2.0);
        self.subpanel(dx, y, half - 2.0, h, "Differential Control");
        self.subpanel(bx, y, half - 2.0, h, "Brake Control");
        let lsd = m.gd("lsd", 0.0) > 0.5;
        let on = |s: String| if lsd { s } else { "---".into() };
        let rows: [(&str, String, Option<String>); 3] = [
            ("POWER", on(n0(m.g("drp"))), Some(on(num(m.diff_lock_factor(false), "{:.3}")))),
            ("COAST", on(n0(m.g("drc"))), Some(on(num(m.diff_lock_factor(true), "{:.3}")))),
            ("DISK", on(n0(m.g("dpl"))), None),
        ];
        for (k, (name, v, dilo)) in rows.iter().enumerate() {
            let yy = y + 32.0 + k as f64 * 33.0;
            self.bx(dx + 8.0, yy, 80.0, 31.0, "white", 2.5);
            self.text(dx + 12.0, yy, 76.0, 31.0, name, 15.0, &ink(), Al::L, true);
            self.cell(dx + 88.0, yy, 46.0, 31.0, v, "blue", &ink(), 0.64);
            if let Some(d) = dilo {
                self.bx(dx + 138.0, yy, 50.0, 31.0, "white", 2.5);
                self.text(dx + 140.0, yy, 48.0, 31.0, "DiLo", 14.0, &ink(), Al::L, true);
                self.cell(dx + 188.0, yy, half - 2.0 - 196.0, 31.0, d, "blue", &ink(), 0.62);
            }
        }
        if !lsd {
            self.text(dx + 138.0, y + 98.0, half - 146.0, 31.0, "spool", 14.0, &ink(), Al::L, true);
        } else if fin(m.g("dpre")) {
            self.bx(dx + 138.0, y + 98.0, 50.0, 31.0, "white", 2.5);
            self.text(dx + 140.0, y + 98.0, 48.0, 31.0, "PRE", 14.0, &ink(), Al::L, true);
            self.cell(dx + 188.0, y + 98.0, half - 2.0 - 196.0, 31.0, &n0(m.g("dpre")), "blue", &ink(), 0.62);
        }
        let (ww, wh_) = (50.0, 118.0);
        let wy = y + h - wh_ - 10.0;
        self.diff_pic(dx + half / 2.0 - 3.0, wy + 38.0, 52.0);
        for side in 0..2usize {
            let wx = if side == 0 { dx + 14.0 } else { dx + half - 2.0 - 14.0 - ww };
            self.hits_cell(wx - 8.0, wy - 52.0, ww + 16.0, m.diff_hits[side]);
            self.wheel(wx, wy, ww, wh_, m.pink_diff[side]);
            let lx = if side == 0 { wx + ww + 9.0 } else { wx - 9.0 };
            self.led(lx, wy + wh_ / 2.0, 6.5, if DashModel::led_red(&m.diff_hits, side, 1 - side) { "red" } else { "green" });
        }
        let (bw_, bh_) = (50.0, 110.0);
        let hw = half - 2.0;
        for i in 0..4usize {
            let left = i == 0 || i == 2;
            let front = i < 2;
            let wx = if left { bx + 12.0 } else { bx + hw - 12.0 - bw_ };
            let wy2 = if front { y + 30.0 } else { y + h - bh_ - 8.0 };
            self.wheel(wx, wy2, bw_, bh_, m.pink_brake[i]);
        }
        for (ax_i, (a, b)) in [(0usize, 1usize), (2, 3)].into_iter().enumerate() {
            let yy = if ax_i == 0 { y + 30.0 + 55.0 } else { y + h - 8.0 - 55.0 };
            self.pline(self.pt(bx + 12.0 + bw_ + 10.0, yy), self.pt(bx + hw - 12.0 - bw_ - 10.0, yy), &c(110, 112, 124), (5.0 * self.s).max(2.0));
            self.led(bx + 12.0 + bw_ + 10.0, yy, 6.5, if DashModel::led_red(&m.brake_hits, a, b) { "red" } else { "green" });
            self.led(bx + hw - 12.0 - bw_ - 10.0, yy, 6.5, if DashModel::led_red(&m.brake_hits, b, a) { "red" } else { "green" });
        }
        if is_55(m) { self.drum_pic(bx + hw / 2.0 + 4.0, y + h / 2.0 + 4.0, 62.0) } else { self.disc_pic(bx + hw / 2.0 + 4.0, y + h / 2.0 + 4.0, 62.0) }
        for i in 0..4usize {
            let left = i == 0 || i == 2;
            let front = i < 2;
            let hx = if left { bx + 8.0 } else { bx + hw - 8.0 - 72.0 };
            let hy = if front { y + 30.0 + bh_ + 4.0 } else { y + h - 8.0 - bh_ - 52.0 };
            self.hits_cell(hx, hy, 72.0, m.brake_hits[i]);
        }
        let bias = m.g("bias");
        if fin(bias) {
            self.text(bx + 182.0, y + 4.0, hw - 188.0, 22.0, &format!("front {} %", num(100.0 * bias, "{:.1}")), 12.0, &ink(), Al::R, false);
        }
        let t = m.g("braket");
        if fin(t) {
            let col = if t <= 400.0 { "green" } else if t < 450.0 { "yellow" } else { "red" };
            self.cell(bx + hw / 2.0 - 40.0, y + h / 2.0 + 70.0, 88.0, 30.0, &format!("{t:.0}"), col, &ink(), 0.64);
            self.text(bx + hw / 2.0 - 60.0, y + h / 2.0 + 100.0, 128.0, 16.0, &format!("drums C  fade x{:.2}", m.gd("brakefade", 1.0)), 10.0, &ink(), Al::C, false);
        }
    }

    fn gforce(&mut self, x: f64, y: f64, w: f64, h: f64) {
        let m = self.m;
        let ngv = m.gd("ngears", 5.0);
        let ng = (if fin(ngv) { ngv as i64 } else { 5 }).clamp(4, 6) as usize;
        let aw = w * 0.66;
        let gw = aw / ng as f64;
        let gv = m.gd("gear", 0.0);
        let gear = if fin(gv) { gv as i64 } else { 0 };
        let ax = m.gd("ax", 0.0) / 9.80665;
        let top = m.gmax.iter().cloned().fold(0.8, f64::max);
        let (by0, by1) = (y + 34.0, y + h - 56.0);
        for g in 1..=ng {
            let gx0 = x + 6.0 + (g - 1) as f64 * gw;
            self.digits(gx0, y + 4.0, gw, 28.0, &g.to_string(), &if g as i64 != gear { ink() } else { c(30, 10, 190) }, 0.85, Al::C);
            let vals = [(m.gmax[g], c(230, 30, 30)), (if g as i64 == gear && ax > 0.0 { ax } else { 0.0 }, c(40, 70, 230))];
            for (k, (val, tip)) in vals.iter().enumerate() {
                let b = self.r(gx0 + gw * (0.14 + 0.38 * k as f64), by0, gw * 0.30, by1 - by0);
                self.pgrect(b, &c(176, 178, 188), &c(226, 228, 234), true, &c(70, 72, 84), self.lw(1.0));
                let hh = b[3] * (val / top).clamp(0.0, 1.0);
                self.pgrect([b[0], b[1] + b[3] - hh, b[2], hh], &c(120, 124, 140), &c(120, 124, 140), false, "none", 0.0);
                self.pgrect([b[0], b[1] + b[3] - hh - 4.0 * self.sy, b[2], 7.0 * self.sy], tip, tip, false, "none", 0.0);
            }
            self.cell(gx0 + 2.0, by1 + 4.0, gw - 4.0, 26.0, &format!("{:.2}", m.gmax[g]), "blue", &ink(), 0.62);
            if g < ng {
                let lc = match m.shift_led[g] { None => "off", Some(true) => "green", Some(false) => "red" };
                self.led(gx0 + gw, by0 + 10.0, 7.0, lc);
            }
        }
        self.text(x + 6.0, y + h - 22.0, aw, 18.0, "red tip: best pull in the gear   blue tip: now   lamp: the next gear kept the pull", 9.5, &ink(), Al::C, false);
        let (sx0, sw) = (x + aw + 18.0, w - aw - 24.0);
        let items = [("Last braking g", format!("{:.2}", m.brake_gmax), "yellow"), ("G-score lap", format!("{:.0}", m.glap_last), "blue"), ("Best G-score", format!("{:.0}", m.gbest), "blue"), ("Now g", format!("{ax:+.2}"), "white")];
        for (k, (t, v, col)) in items.iter().enumerate() {
            let yy = y + 6.0 + k as f64 * 88.0;
            self.text(sx0, yy, sw, 18.0, t, 12.5, &ink(), Al::C, true);
            self.cell(sx0, yy + 20.0, sw, 56.0, v, col, &ink(), 0.66);
        }
    }

    fn gearbox(&mut self, x: f64, y: f64, w: f64, h: f64) {
        let m = self.m;
        let ngv = m.gd("ngears", 5.0);
        let ng = if fin(ngv) { ngv as usize } else { 5 };
        let gv = m.gd("gear", 0.0);
        let gear = if fin(gv) { gv as usize } else { 0 };
        let heads = ["Gear", "Ratio", "Overall", "Top km/h", "Drop to", "Shifted at"];
        let cw = (w - 8.0) / heads.len() as f64;
        let rh = 46.0f64.min((h - 112.0) / ng.max(1) as f64);
        for (k, t) in heads.iter().enumerate() {
            self.bx(x + 4.0 + k as f64 * cw, y + 4.0, cw - 2.0, 22.0, "white", 2.5);
            self.text(x + 4.0 + k as f64 * cw, y + 4.0, cw - 2.0, 22.0, t, 12.0, &ink(), Al::C, true);
        }
        let (fnl, sh) = (m.g("final"), m.g("shiftrpm"));
        for g in 1..=ng {
            let yy = y + 28.0 + (g - 1) as f64 * (rh + 2.0);
            let gr = m.g(&format!("gr{g}"));
            let grn = if g < ng { m.g(&format!("gr{}", g + 1)) } else { f64::NAN };
            let drop = if [sh, gr, grn].iter().all(|v| fin(*v) && *v > 0.0) { sh * grn / gr } else { f64::NAN };
            let seen = m.shift_rpm_seen.get(&g).cloned().unwrap_or_default();
            let vals = [g.to_string(), num(gr, "{:.3}"), num(if fin(fnl) { gr * fnl } else { f64::NAN }, "{:.2}"), n0(m.top_speed_kmh(g)), n0(drop), if seen.is_empty() { "---".into() } else { n0(seen.iter().sum::<f64>() / seen.len() as f64) }];
            for (k, v) in vals.iter().enumerate() {
                self.cell(x + 4.0 + k as f64 * cw, yy, cw - 2.0, rh, v, if g == gear { "yellow" } else { "blue" }, &ink(), 0.62);
            }
        }
        let yy = y + 30.0 + ng as f64 * (rh + 2.0);
        self.text(x + 4.0, yy, w - 8.0, 20.0, &format!("final drive {}    shift light {} rpm    rev limit {} rpm", num(fnl, "{:.2}"), n0(sh), n0(m.g("revlimit"))), 12.0, &ink(), Al::L, false);
        let (rpm, lim) = (m.gd("rpm", 0.0), m.gd("revlimit", 9500.0));
        let bar = self.r(x + 4.0, yy + 24.0, w - 8.0, 34.0);
        self.pgrect(bar, &c(240, 240, 244), &c(200, 204, 214), false, &c(70, 72, 84), self.lw(1.0));
        if fin(rpm) && fin(lim) && lim > 0.0 {
            let f = (rpm / lim).min(1.0);
            let col = match m.rpm_state() { Some("red") => "red", Some(_) => "yellow", None => "green" };
            let gg = grad(col);
            self.pgrect([bar[0], bar[1], bar[2] * f, bar[3]], &gg.0, &gg.1, false, "none", 0.0);
        }
        self.digits(x + 4.0, yy + 24.0, w - 8.0, 34.0, &n0(rpm), &ink(), 0.70, Al::C);
    }

    fn wheellock(&mut self, x: f64, y: f64, w: f64, h: f64) {
        let m = self.m;
        let bw = (w - 8.0) / 4.0;
        for (i, wh) in WHEELS.iter().enumerate() {
            let x0 = x + 4.0 + i as f64 * bw;
            self.tb(x0, y + 2.0, bw, 22.0, wh, 16.0, &ink());
            let bar = [x0 + bw * 0.28, y + 28.0, bw * 0.44, h - 150.0];
            let k = m.w(wh, "kap");
            let locked = fin(k) && k < DashModel::LOCK_K;
            let g = if locked && m.gd("brake", 0.0) > 0.1 { pink() } else { g2((236, 238, 244), (204, 208, 220)) };
            self.box2(bar[0], bar[1], bar[2], bar[3], &g, 3.0, None);
            let br = self.r(bar[0], bar[1], bar[2], bar[3]);
            if fin(k) {
                let f = k.clamp(-1.0, 0.3);
                let y0 = br[1] + br[3] * 0.3 / 1.3;
                let yk = y0 - f / 1.3 * br[3];
                let col = if k < DashModel::LOCK_K { "red" } else if k < -0.08 { "yellow" } else { "green" };
                let gg = grad(col);
                self.pgrect([br[0] + 3.0, y0.min(yk), br[2] - 6.0, (yk - y0).abs()], &gg.0, &gg.1, true, "none", 0.0);
                self.pline([br[0] - 6.0, y0], [br[0] + br[2] + 6.0, y0], &ink(), self.lw(1.5));
            }
            self.text(x0, y + h - 118.0, bw, 16.0, "slip %", 11.0, &ink(), Al::C, false);
            self.cell(x0 + 6.0, y + h - 102.0, bw - 12.0, 34.0, &num(if fin(k) { 100.0 * k } else { k }, "{:+.0}"), "white", &ink(), 0.64);
            self.text(x0, y + h - 66.0, bw, 16.0, "locks", 11.0, &ink(), Al::C, false);
            self.cell(x0 + 6.0, y + h - 50.0, bw - 12.0, 34.0, &m.lock_hits[i].to_string(), "blue", &ink(), 0.64);
        }
        let bias = m.g("bias");
        self.text(x + 4.0, y + h - 14.0, w - 8.0, 14.0, &format!("brake bias front {} %   last stop {:.2} g   (more front locks: move the bias rearward; more rear: forward)", num(100.0 * bias, "{:.1}"), m.brake_gmax), 9.5, &ink(), Al::C, false);
    }

    fn difflock(&mut self, x: f64, y: f64, w: f64, h: f64) {
        let m = self.m;
        let lsd = m.gd("lsd", 0.0) > 0.5;
        let use_ = m.lock_use();
        let tin = m.gd("tin", 0.0);
        let dv = (m.w("RL", "spd") - m.w("RR", "spd")) * 3.6;
        let items = [
            ("transfer N m", if lsd { n0(m.g("tlsd")) } else { "---".into() }),
            ("capacity N m", if lsd { n0(m.g("tcap")) } else { "---".into() }),
            ("in use %", if lsd && fin(use_) { n0(100.0 * use_) } else { "---".into() }),
            ("RL-RR km/h", num(dv, "{:+.1}")),
        ];
        let iw = (w - 8.0) / 4.0;
        for (k, (t, v)) in items.iter().enumerate() {
            self.text(x + 4.0 + k as f64 * iw, y + 2.0, iw - 4.0, 18.0, t, 12.0, &ink(), Al::C, true);
            let col = if k != 2 || !(lsd && fin(use_)) { "blue" } else if use_ > 0.9 { "red" } else { "green" };
            self.cell(x + 4.0 + k as f64 * iw, y + 22.0, iw - 4.0, 44.0, v, col, &ink(), 0.64);
        }
        let pw = if m.lsd_time[0] > 1.0 { 100.0 * m.locked_time[0] / m.lsd_time[0] } else { f64::NAN };
        let cs = if m.lsd_time[1] > 1.0 { 100.0 * m.locked_time[1] / m.lsd_time[1] } else { f64::NAN };
        let line = if lsd {
            format!("{} side   locked: power {} %  coast {} %   DiLo power {} coast {}", if tin >= 0.0 { "POWER" } else { "COAST" }, n0(pw), n0(cs), num(m.diff_lock_factor(false), "{:.2}"), num(m.diff_lock_factor(true), "{:.2}"))
        } else {
            "spool: the rear axle is solid (no LSD in this setup) -- always 100 % locked".into()
        };
        self.text(x + 4.0, y + 70.0, w - 8.0, 18.0, &line, 11.5, &ink(), Al::L, false);
        let gr = self.r(x + 34.0, y + 94.0, w - 40.0, h - 118.0);
        self.prect(gr, &c(236, 240, 248), &c(70, 72, 84), self.lw(1.0));
        let hst = &m.diff_hist;
        if hst.len() >= 2 {
            let t1 = hst.last().unwrap().0;
            let dvmax = hst.iter().map(|v| v.1.abs()).filter(|v| fin(*v)).fold(5.0, f64::max);
            let tmax = hst.iter().flat_map(|v| [v.2.abs(), v.3]).filter(|v| fin(*v)).fold(1.0, f64::max);
            let line = |vals: Vec<(f64, f64)>, scale: f64, col: String, wd: f64, v: &mut View| {
                let pts: Vec<Pt> = vals.iter().filter(|(_, y)| fin(*y)).map(|(t, y)| [gr[0] + gr[2] - (t1 - t) / 30.0 * gr[2], gr[1] + gr[3] / 2.0 - y / scale * gr[3] / 2.0]).collect();
                if pts.len() >= 2 {
                    v.ppath(&pts, &col, (wd * v.s).max(1.0));
                }
            };
            line(hst.iter().map(|v| (v.0, v.3)).collect(), tmax, c(150, 150, 160), 1.2, self);
            line(hst.iter().map(|v| (v.0, -v.3)).collect(), tmax, c(150, 150, 160), 1.2, self);
            line(hst.iter().map(|v| (v.0, v.2)).collect(), tmax, c(230, 130, 30), 2.0, self);
            line(hst.iter().map(|v| (v.0, v.1)).collect(), dvmax, c(40, 90, 220), 2.0, self);
            self.text(x, y + 94.0, 32.0, 14.0, &format!("{dvmax:.0}"), 10.0, &c(40, 90, 220), Al::C, true);
            self.text(x, y + h - 38.0, 32.0, 14.0, &format!("-{dvmax:.0}"), 10.0, &c(40, 90, 220), Al::C, true);
        }
        self.pline([gr[0], gr[1] + gr[3] / 2.0], [gr[0] + gr[2], gr[1] + gr[3] / 2.0], &c(70, 72, 84), self.lw(1.0));
        self.text(x + 4.0, y + h - 20.0, w - 8.0, 18.0, "last 30 s:  blue RL-RR wheel speed km/h   orange torque passed across   grey the packs' capacity", 10.0, &ink(), Al::C, false);
    }

    fn alarm(&mut self, x: f64, y: f64, w: f64, h: f64) {
        let m = self.m;
        self.panel(x, y, w, h, "Alarm", None);
        let st = m.gd("t", 0.0) - m.session_t0.unwrap_or(0.0);
        let (hh, mm, ss) = ((st / 3600.0).floor() as i64, ((st % 3600.0) / 60.0).floor() as i64, (st % 60.0).floor() as i64);
        let (cw, rh, x0, y0) = ((w - 10.0) / 3.0, 46.0, x + 5.0, y + 24.0);
        let lwt = m.laps_with_tank();
        let plain = [("Fuel / Lap", num(m.fuel_per_lap(), "{:.2}")), ("Session", format!("{hh}:{mm:02}:{ss:02}")), ("Lap w/ Tank", num(lwt, "{:.1}"))];
        for (k, (t, v)) in plain.iter().enumerate() {
            let yy = y0 + k as f64 * (rh + 6.0);
            self.bx(x0, yy, cw * 0.54 - 2.0, rh, if *t == "Session" { "green" } else { "white" }, 2.5);
            self.text(x0, yy, cw * 0.54 - 6.0, rh, t, 13.0, &c(60, 62, 72), Al::R, true);
            self.cell(x0 + cw * 0.54, yy, cw * 0.46 - 6.0, rh, v, "white", &ink(), 0.62);
        }
        let rpm = m.gd("rpm", 0.0);
        let run = fin(rpm) && rpm > 200.0;
        struct Gd<'b> { t: &'b str, v: f64, vmax: f64, fmt: &'b str, bad: bool }
        let (fv, ov, oiv, wv) = (m.g("fuel"), m.g("oilp"), m.g("oilt"), m.g("watert"));
        let gauges: [Option<Gd>; 6] = [
            Some(Gd { t: "Fuel Press", v: m.g("fuelp"), vmax: 1.0, fmt: "{:.2}", bad: m.g("fuelp") < 0.5 && rpm > 500.0 }),
            None,
            Some(Gd { t: "Oil Press", v: ov, vmax: 6.0, fmt: "{:.2}", bad: ov < 1.0 && rpm > 600.0 }),
            Some(Gd { t: "Fuel", v: fv, vmax: m.gd("fuelmax", 100.0).max(1.0), fmt: "{:.1}", bad: fv < 5.0 || (fin(lwt) && lwt < 1.5) }),
            Some(Gd { t: "Oil Temp", v: oiv, vmax: 140.0, fmt: "{:.0}", bad: oiv > 120.0 }),
            Some(Gd { t: "Water Temp", v: wv, vmax: 120.0, fmt: "{:.0}", bad: wv > 105.0 }),
        ];
        for (k, gd) in gauges.iter().enumerate() {
            let (col_i, row) = (1 + k / 3, k % 3);
            let (xx, yy) = (x0 + col_i as f64 * cw, y0 + row as f64 * (rh + 6.0));
            let Some(gd) = gd else {
                self.lamp(xx + 2.0, yy, cw - 8.0, rh, "Contact", run, "green");
                continue;
            };
            let bad = fin(gd.v) && gd.bad;
            let lab = self.r(xx, yy, cw * 0.58 - 2.0, rh);
            let (dark, bright) = if !fin(gd.v) { (c(110, 112, 122), c(150, 152, 162)) } else if bad { (c(110, 10, 10), c(240, 40, 40)) } else { (c(10, 110, 20), c(40, 220, 60)) };
            self.prect(lab, &dark, &c(60, 60, 66), self.lw(1.0));
            let f = if fin(gd.v) { (gd.v / gd.vmax).clamp(0.0, 1.0) } else { 0.0 };
            self.pgrect([lab[0], lab[1], lab[2] * f, lab[3]], &lighter(&bright, 130.0), &bright, false, "none", 0.0);
            self.text_o(xx, yy, cw * 0.58 - 2.0, rh, gd.t, 14.0, &white(), Al::C, true, Some(c(20, 20, 20)));
            let vc = if !fin(gd.v) { "grey" } else if bad { "red" } else { "green" };
            self.cell(xx + cw * 0.58, yy, cw * 0.42 - 6.0, rh, &num(gd.v, gd.fmt), vc, &ink(), 0.62);
        }
    }
}

fn thousands(x: f64) -> String {
    if !x.is_finite() { return format!("{x}") }
    let s = format!("{:.0}", x.abs());
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 { out.push(','); }
        out.push(ch);
    }
    if x < 0.0 && s != "0" { format!("-{out}") } else { out }
}
