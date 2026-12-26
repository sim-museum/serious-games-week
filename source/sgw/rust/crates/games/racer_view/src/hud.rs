// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_sim::world::World;
use std::collections::HashMap;

pub const FONT_META: &str = include_str!("../assets/font18.txt");
pub const FONT_A8: &[u8] = include_bytes!("../assets/font18.a8");
pub const FONT32_META: &str = include_str!("../assets/font32.txt");
pub const FONT32_A8: &[u8] = include_bytes!("../assets/font32.a8");

pub struct Font { pub w: usize, pub h: usize, pub lineh: f32, a8: &'static [u8], glyphs: HashMap<char, [f32; 7]> }

impl Font {
    pub fn load() -> Font { Font::from_atlas(FONT_META, FONT_A8) }
    pub fn load32() -> Font { Font::from_atlas(FONT32_META, FONT32_A8) }
    pub fn from_atlas(meta: &'static str, a8: &'static [u8]) -> Font {
        let mut lines = meta.lines();
        let head: Vec<usize> = lines.next().unwrap().split_whitespace().map(|x| x.parse().unwrap()).collect();
        let mut glyphs = HashMap::new();
        for l in lines {
            let f: Vec<f32> = l.split_whitespace().map(|x| x.parse().unwrap()).collect();
            if f.len() == 8 { glyphs.insert(char::from_u32(f[0] as u32).unwrap(), [f[1], f[2], f[3], f[4], f[5], f[6], f[7]]); }
        }
        assert_eq!(a8.len(), head[0] * head[1]);
        Font { w: head[0], h: head[1], lineh: head[2] as f32, a8, glyphs }
    }
    fn glyph(&self, c: char) -> Option<&[f32; 7]> { self.glyphs.get(&c).or_else(|| self.glyphs.get(&'?')) }
    pub fn width(&self, s: &str) -> f32 { s.chars().filter_map(|c| self.glyph(c)).map(|g| g[6]).sum() }
    fn sample(&self, u: f32, v: f32) -> f32 {
        let (x, y) = (u - 0.5, v - 0.5);
        let (x0, y0) = (x.floor(), y.floor());
        let (fx, fy) = (x - x0, y - y0);
        let at = |xi: f32, yi: f32| self.a8[(yi.clamp(0.0, self.h as f32 - 1.0) as usize) * self.w + xi.clamp(0.0, self.w as f32 - 1.0) as usize] as f32 / 255.0;
        let a = at(x0, y0) * (1.0 - fx) + at(x0 + 1.0, y0) * fx;
        let b = at(x0, y0 + 1.0) * (1.0 - fx) + at(x0 + 1.0, y0 + 1.0) * fx;
        a * (1.0 - fy) + b * fy
    }
}

pub fn seg_font() -> &'static Font { static F: std::sync::OnceLock<Font> = std::sync::OnceLock::new(); F.get_or_init(Font::load32) }

pub type Rgb = (f32, f32, f32);

pub struct Canvas { pub w: usize, pub h: usize, pub(crate) px: Vec<[f32; 4]>,
    pub(crate) clip: [f32; 4] }

impl Canvas {
    pub fn new(w: usize, h: usize) -> Canvas { Canvas { w, h, px: vec![[0.0; 4]; w * h], clip: [0.0, 0.0, w as f32, h as f32] } }
    pub fn clear(&mut self) { self.px.iter_mut().for_each(|p| *p = [0.0; 4]); }
    pub(crate) fn blend(&mut self, x: usize, y: usize, c: Rgb, src: f32, a: f32) {
        let p = &mut self.px[y * self.w + x];
        let k = 1.0 - a;
        *p = [c.0 * src + p[0] * k, c.1 * src + p[1] * k, c.2 * src + p[2] * k, a + p[3] * k];
    }
    pub fn quad(&mut self, x: f32, y: f32, w: f32, h: f32, c: Rgb) {
        let (x0, x1) = (((x - 0.5).ceil().max(0.0)) as usize, (((x + w - 0.5).ceil()).max(0.0) as usize).min(self.w));
        let (y0, y1) = (((y - 0.5).ceil().max(0.0)) as usize, (((y + h - 0.5).ceil()).max(0.0) as usize).min(self.h));
        for yy in y0..y1 { for xx in x0..x1 { self.blend(xx, yy, c, 1.0, 1.0); } }
    }
    pub fn text(&mut self, f: &Font, x: f32, y: f32, s: &str, c: Rgb, scale: f32) -> f32 {
        let mut pen = x;
        for ch in s.chars() {
            let Some(g) = f.glyph(ch) else { continue };
            let [gx, gy, gw, gh, xo, yo, adv] = *g;
            let (qx0, qy0) = (pen + xo * scale, y + yo * scale);
            let (qx1, qy1) = (qx0 + gw * scale, qy0 + gh * scale);
            let px0 = ((qx0 - 0.5).ceil().max(0.0)) as usize; let px1 = ((qx1 - 0.5).ceil().max(0.0) as usize).min(self.w);
            let py0 = ((qy0 - 0.5).ceil().max(0.0)) as usize; let py1 = ((qy1 - 0.5).ceil().max(0.0) as usize).min(self.h);
            for yy in py0..py1 {
                let v = gy + (yy as f32 + 0.5 - qy0) / (qy1 - qy0) * gh;
                for xx in px0..px1 {
                    let u = gx + (xx as f32 + 0.5 - qx0) / (qx1 - qx0) * gw;
                    let a = f.sample(u, v);
                    if a > 0.0 { self.blend(xx, yy, c, a * a, a); }
                }
            }
            pen += adv * scale;
        }
        pen
    }
    pub fn rgba8(&self) -> Vec<u8> {
        let mut o = Vec::with_capacity(self.px.len() * 4);
        for p in &self.px {
            if p[3] <= 0.0 { o.extend_from_slice(&[0, 0, 0, 0]); continue; }
            let q = |v: f32| ((v / p[3]).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
            o.extend_from_slice(&[q(p[0]), q(p[1]), q(p[2]), (p[3].clamp(0.0, 1.0) * 255.0 + 0.5) as u8]);
        }
        o
    }
    pub fn at(&self, x: usize, y: usize) -> [f32; 4] { self.px[y * self.w + x] }
}

const SEG7: [u8; 10] = [63, 6, 91, 79, 102, 109, 125, 7, 127, 111];

pub fn digit(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, t: f32, d: i32, col: Rgb) {
    let m = if d < 0 { 84 } else if (0..=9).contains(&d) { SEG7[d as usize] } else { return };
    let vl = (h - 3.0 * t) / 2.0;
    if m & 1 != 0 { c.quad(x + t, y, w - 2.0 * t, t, col); }
    if m & 32 != 0 { c.quad(x, y + t, t, vl, col); }
    if m & 2 != 0 { c.quad(x + w - t, y + t, t, vl, col); }
    if m & 64 != 0 { c.quad(x + t, y + t + vl, w - 2.0 * t, t, col); }
    if m & 16 != 0 { c.quad(x, y + 2.0 * t + vl, t, vl, col); }
    if m & 4 != 0 { c.quad(x + w - t, y + 2.0 * t + vl, t, vl, col); }
    if m & 8 != 0 { c.quad(x + t, y + h - t, w - 2.0 * t, t, col); }
}

pub fn number(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, t: f32, n: f64, col: Rgb) {
    let s = format!("{}", n.round().max(0.0) as i64);
    for (i, ch) in s.chars().enumerate() { digit(c, x + i as f32 * (w + 2.0 * t), y, w, h, t, ch as i32 - 48, col); }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextK(pub f32);
impl Default for TextK { fn default() -> Self { TextK(1.0) } }

pub const TEXT_SIZE_ENV: &str = "RACER_TEXT_SIZE";

pub fn parse_text_size(v: Option<&str>) -> f32 {
    v.and_then(|v| v.trim().parse::<f32>().ok()).filter(|k| k.is_finite() && (0.5..=2.5).contains(k)).unwrap_or(1.0)
}

pub fn text_size() -> f32 {
    static K: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
    *K.get_or_init(|| parse_text_size(std::env::var(TEXT_SIZE_ENV).ok().as_deref()))
}

pub fn grow(base: f32, k: f32, fit: f32) -> f32 {
    if k <= 1.0 { base * k } else { (base * k).min(fit).max(base) }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Hud {
    pub kmh: f64, pub rpm: f64, pub revlim: f64, pub gear: i64, pub manual: bool,
    pub is_race: bool, pub go: bool, pub done: bool,
    pub t: f64, pub lap_t0: f64, pub best: f64, pub last: f64,
    pub laps: i64, pub laps_r: i64, pub nai: usize, pub lap_len: f64,
    pub secs: Vec<f64>, pub sec_now: Vec<f64>, pub sec_last: Vec<f64>, pub sec_dnow: Vec<f64>, pub sec_dlast: Vec<f64>, pub sec_best: Vec<f64>,
    pub lasts: f64, pub delta: f64, pub dvalid: bool,
    pub stand: Vec<(i64, f64)>,
    pub smoke: bool,
    pub drivers: Vec<String>,
    pub meatball: bool,
    pub flag: u8, pub board: bool, pub countdown: Option<f64>,
    pub start_prompt: Option<f64>,
    pub band: bool,
    pub tc: [[f64; 3]; 4], pub ring: [[f64; 3]; 4],
    pub tyre: Option<[i8; 4]>,
    pub patch: Option<[[f64; 2]; 2]>,
    pub patch_k: Option<[f64; 4]>,
    pub line: Option<racer_sim::world::MapLine>, pub cars: Vec<(i64, f64, f64)>, pub you_xz: (f64, f64),
    pub inc: i64, pub lastdone: i64, pub sec_delta: f64,
    pub lapdist: f64, pub seg_name: Option<String>,
    pub wrecked: bool,
    pub fps: Option<String>,
    pub map_zoom: u8,
    pub steady: Option<String>, pub notice: Option<String>,
    pub gpu_warn: Vec<String>,
    pub lamp: u8, pub brkpct: i32, pub lamp_at: (f64, f64),
    pub engine_c: Option<(f64, f64)>,
    pub pad: bool, pub pit_stop: bool,
    pub pit_left: i64, pub restored: bool,
    pub pit_own: bool, pub pit_hint: bool, pub pit_aborted: bool,
    pub wheel_off: bool, pub instant: bool, pub replay: bool,
    pub band_hidden: bool,
    pub pitin: Option<(i32, i32, i32)>,
    pub label: String, pub label_rgb: Option<Rgb>, pub you: String,
    pub driver_rgb: Vec<Option<Rgb>>,
    pub people: Option<crate::live::People>,
    pub rank: racer_sim::world::Rank,
    pub follow: Option<(String, Option<Rgb>)>,
    pub text_k: TextK,
}

impl Hud {
    pub fn tk(&self) -> f32 { self.text_k.0 }
}

fn row_rgb(h: &Hud, slot: u8, other: Rgb) -> Rgb { h.driver_rgb.get(slot as usize - 1).copied().flatten().unwrap_or(other) }

pub fn band_on() -> bool { static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *ON.get_or_init(|| std::env::var("RACER_HUD_BAND").map_or(true, |v| v != "0")) }

pub fn default_drivers() -> Vec<String> {
    [("D Gurnley", "Eagle"), ("C Amond", "Ferrari"), ("J Brabbin", "Brabham"), ("J Bonnevik", "Cooper"), ("J Surtell", "Honda"), ("J Stewell", "BRM")]
        .iter().enumerate().map(|(i, (n, c))| racer_data::names::standings_label(i + 1, n, c)).collect()
}

pub const REV_LIMIT: f64 = 9500.0;
static REV_SCALE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0x3FF0000000000000);
pub fn set_rev_scale(k: f64) { REV_SCALE.store(k.to_bits(), std::sync::atomic::Ordering::Relaxed); }
pub fn rev_limit() -> f64 { REV_LIMIT * f64::from_bits(REV_SCALE.load(std::sync::atomic::Ordering::Relaxed)) }
static LAMP_AT: std::sync::Mutex<(f64, f64)> = std::sync::Mutex::new((45.0, 0.51));
pub fn set_lamp_at(a: (f64, f64)) { if let Ok(mut g) = LAMP_AT.lock() { *g = a; } }
pub fn lamp_at() -> (f64, f64) { LAMP_AT.lock().map_or((45.0, 0.51), |g| *g) }
fn fade_pct_on() -> bool { static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *ON.get_or_init(|| std::env::var("JM_BAND_FADEPCT").map_or(true, |v| v != "0")) }
pub fn lamp_of(drums: Option<f64>) -> (u8, i32) {
    match drums {
        Some(t) if t.is_finite() => {
            let band = if t <= 400.0 { 1 } else if t < 450.0 { 2 } else { 3 };
            let f = if t <= 450.0 { 1.0 } else { (1.0 - 0.011 * (t - 450.0)).max(0.45) };
            (band, if fade_pct_on() { (100.0 * f * f).round_ties_even() as i32 } else { -1 })
        }
        _ => (0, -1),
    }
}

fn ex(w: &World, k: &str) -> Option<f64> { w.extra.iter().find(|(n, _)| n == k).map(|e| e.1) }
fn exv(w: &World, p: &str, n: usize) -> Vec<f64> { (1..=n).map(|k| ex(w, &format!("{p}_{k}")).unwrap_or(f64::NAN)).collect() }

fn map_cars(w: &World, stand: &[i64]) -> Vec<(i64, f64, f64)> {
    let mut v = vec![(0, w.you.x, w.you.z)];
    let ids: Vec<i64> = if stand.is_empty() { (1..=w.poses.len() as i64).collect() } else { stand.iter().cloned().filter(|&i| i != 0).collect() };
    for id in ids { if let Some(q) = w.poses.get(id as usize - 1) { if q.x.is_finite() && q.z.is_finite() { v.push((id, q.x, q.z)); } } }
    v
}

impl Hud {
    pub fn from_world(w: &World, lap_len: Option<f64>) -> Hud {
        let nai = ex(w, "rc.cfg.nai").map_or(w.ai.len(), |v| v as usize);
        let nsec = (1..).take_while(|k| ex(w, &format!("rc.lc.secs_{k}")).is_some()).count();
        let mut stand = Vec::new();
        for k in 1..=nai + 1 { if let (Some(i), Some(p)) = (ex(w, &format!("rc.stand_id_{k}")), ex(w, &format!("rc.stand_pp_{k}"))) { stand.push((i as i64, p)); } }
        let stand_ids: Vec<i64> = stand.iter().map(|e| e.0).collect();
        let g = |n: &str| exv(w, &format!("rc.lc.{n}"), nsec);
        Hud {
            kmh: w.you.v * 3.6, rpm: w.you.rpm, revlim: rev_limit(), gear: w.you.gear, manual: !w.input.autoshift,
            is_race: ex(w, "rc.cfg.is_race").map_or(false, |v| v != 0.0), go: w.session.go, done: w.session.done,
            t: w.you.t, lap_t0: w.lap.t0, best: w.lap.best, last: w.lap.last,
            laps: w.you.laps, laps_r: ex(w, "rc.cfg.laps_r").map_or(0, |v| v as i64), nai,
            lap_len: lap_len.or(ex(w, "rc.cfg.cl_total")).unwrap_or(1.0),
            secs: g("secs"), sec_now: g("sec_now"), sec_last: g("sec_last"), sec_dnow: g("sec_dnow"), sec_dlast: g("sec_dlast"), sec_best: g("sec_best"),
            lasts: ex(w, "rc.lc.lasts").unwrap_or(0.0), delta: ex(w, "rc.lc.delta").unwrap_or(0.0), dvalid: ex(w, "rc.lc.dvalid").map_or(false, |v| v != 0.0),
            stand, smoke: false, meatball: w.view.meatball, flag: 0, board: false, countdown: None, start_prompt: None, drivers: default_drivers(),
            lamp: lamp_of(w.view.drums).0, brkpct: lamp_of(w.view.drums).1, lamp_at: lamp_at(), engine_c: w.view.engine_c,
            band: band_on(), tc: w.view.tc, ring: w.view.ring, tyre: w.view.tyre, patch: w.view.patch, patch_k: w.view.patch_k, line: w.view.line.clone(), you_xz: (w.you.x, w.you.z),
            cars: map_cars(w, &stand_ids), inc: w.inc_points.get(&0).map_or(0, |v| *v as i64), lastdone: ex(w, "rc.lc.lastdone").map_or(0, |v| v as i64), sec_delta: f64::NAN, lapdist: w.you.lapdist, seg_name: w.view.net_wait.clone(), wrecked: w.wrecked, fps: None, map_zoom: 0, steady: None, notice: None, gpu_warn: Vec::new(),
            pad: w.view.pad, pit_stop: w.view.pit_state == 1,
            pit_left: (w.view.pit_secs - (w.you.t - w.view.pit_t0)).ceil().max(0.0) as i64, restored: !w.view.pad && w.view.pit_state == 2 && w.you.t - w.view.pit_t0 < 4.0,
            pit_own: w.view.pit_own, pit_hint: w.view.pit_own && w.view.pit_hint, pit_aborted: w.view.pit_own && w.view.pit_state == 0 && w.you.t - w.view.pit_abort_t < 4.0,
            wheel_off: w.view.wheels_off.iter().any(|&o| o), instant: false, replay: false, band_hidden: false, pitin: None, label: String::new(), label_rgb: None, you: String::new(), driver_rgb: Vec::new(), people: None,
            rank: w.view.rank,
            follow: w.view.follow.as_ref().map(|(l, c)| (l.clone(), c.map(|c| (c.0 as f32 / 255.0, c.1 as f32 / 255.0, c.2 as f32 / 255.0)))),
            text_k: TextK(text_size()),
        }
    }
}

pub const ENGINE_C_OFF: (f64, f64) = (75.0, 70.0);

impl Hud {
    pub fn engine_c(&self) -> (f64, f64) { self.engine_c.unwrap_or(ENGINE_C_OFF) }
    pub fn you_name(&self) -> String { if self.you.trim().is_empty() { "You".to_string() } else { self.you.trim().to_string() } }
}

const WHITE: Rgb = (0.90, 0.95, 1.0);
const AMBER: Rgb = (1.0, 0.82, 0.35);
const GREEN: Rgb = (0.42, 0.82, 0.42);
const RED: Rgb = (0.95, 0.35, 0.30);

pub fn lapfmt(t: f64) -> String {
    if t <= 0.0 { return "--:--.--".into(); }
    let m = (t / 60.0).floor() as i64; let sr = t - 60.0 * m as f64; let sec = sr.floor() as i64;
    let cc = (((sr - sec as f64) * 100.0).floor() as i64).clamp(0, 99);
    format!("{m:02}:{sec:02}.{cc:02}")
}
pub fn fmt2(x: f64) -> String { let c = (x.abs() * 100.0).round() as i64; format!("{}{}.{:02}", if x < 0.0 && c > 0 { "-" } else { "" }, c / 100, c % 100) }
fn secfmt(t: f64) -> String { if t.is_nan() || t <= 0.0 { "--.--".into() } else if t >= 60.0 { format!("{}:{:0>5}", (t / 60.0).floor() as i64, fmt2(t % 60.0)) } else { fmt2(t) } }

pub fn band_rows(h: &Hud) -> usize { if h.is_race && h.nai > 0 { 3usize.max(7usize.min(1 + h.nai) + 1) } else { 3 } }
pub fn band_px(f: &Font, h: &Hud) -> f32 { band_rows(h) as f32 * f.lineh + 12.0 }

pub type Rect = [f32; 4];
pub fn overlaps(a: Rect, b: Rect) -> bool {
    a[2] > 0.0 && a[3] > 0.0 && b[2] > 0.0 && b[3] > 0.0 && a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3]
}

pub const STAND_ROWS: usize = 7;

pub fn stand_window(n: usize, me: Option<usize>, rows: usize) -> usize {
    if n <= rows { return 0; }
    me.unwrap_or(0).saturating_sub(rows / 2).min(n - rows)
}

fn stand_name(h: &Hud, id: i64) -> String { if id == 0 { h.you_name() } else { h.drivers.get(id as usize - 1).cloned().unwrap_or_else(|| format!("Car {id}")) } }

#[derive(Clone, Debug)]
pub struct SegPlace { pub lines: Vec<(String, f32, f32)>, pub sc: f32, pub rect: Rect }

#[derive(Clone, Debug)]
pub struct Classic {
    pub k: f32, pub band_h: f32, pub fy: f32, pub lh: f32,
    pub laps: Rect, pub timing: Option<Rect>, pub tx0: f32, pub colw: f32,
    pub stand: Option<Rect>, pub gx: f32, pub first: usize, pub nrows: usize,
    pub delta: Option<Rect>, pub dcx: f32, pub dy: f32, pub dw: f32,
    pub seg: Option<SegPlace>,
    pub speed: Rect, pub rpm: Rect, pub gear: Rect, pub gear_lamp: Rect,
}

fn seg_fit(sf: &Font, lines: &[&str], r: Rect, cx: f32, kmax: f32) -> Option<SegPlace> {
    if r[2] <= 8.0 || r[3] <= 4.0 || lines.is_empty() { return None; }
    let tw = lines.iter().map(|l| sf.width(l)).fold(0.0, f32::max).max(1.0);
    let sc = kmax.min((r[2] - 4.0) / tw).min(r[3] / (lines.len() as f32 * sf.lineh));
    if sc <= 0.0 { return None; }
    let (bw, bh) = (tw * sc, lines.len() as f32 * sf.lineh * sc);
    let x = (cx - bw / 2.0).min(r[0] + r[2] - 2.0 - bw).max(r[0] + 2.0);
    let y0 = r[1] + (r[3] - bh) / 2.0;
    let lines = lines.iter().enumerate().map(|(i, l)| (l.to_string(), x + (bw - sf.width(l) * sc) / 2.0, y0 + i as f32 * sf.lineh * sc)).collect();
    Some(SegPlace { lines, sc, rect: [x, y0, bw, bh] })
}

pub fn classic_layout(w: f32, hh: f32, f: &Font, h: &Hud) -> Classic {
    let racing = h.is_race && h.nai > 0;
    let nsec = h.secs.len();
    let colw0 = (w / 24.0).clamp(60.0, 92.0);
    let tend0 = if nsec > 0 { 170.0 + nsec as f32 * colw0 + 110.0 } else { 160.0 };
    let n = h.stand.len();
    let first = if racing { stand_window(n, h.stand.iter().position(|e| e.0 == 0), STAND_ROWS) } else { 0 };
    let nrows = if racing { n.saturating_sub(first).min(STAND_ROWS) } else { 0 };
    let nw = h.stand.iter().enumerate().skip(first).take(nrows).map(|(i, e)| f.width(&format!("{} {}", i + 1, stand_name(h, e.0)))).fold(0.0, f32::max);
    let gx0 = 190.0f32.max(nw + 16.0);
    let sw0 = if racing { 300.0f32.max(gx0 + 110.0) } else { 0.0 };
    let need = tend0 + 12.0 + if racing { sw0 } else { 170.0 } + 8.0;
    let k = (w / need).min(1.0);
    let (lh, fy, band_h) = (f.lineh * k, 6.0 * k, band_px(f, h) * k);
    let laps = [8.0 * k, fy, f.width("I  00:00.00").max(f.width("B  --:--.--")) * k, 3.0 * lh];
    let timing = (nsec > 0).then(|| [170.0 * k, fy, (nsec as f32 * colw0 + 110.0) * k, 3.0 * lh]);
    let tend = timing.map_or(160.0 * k, |r| r[0] + r[2]);
    let stand = racing.then(|| [w - 8.0 * k - sw0 * k, fy, sw0 * k, (nrows + 1) as f32 * lh]);
    let (mx0, mx1) = (tend + 12.0 * k, stand.map_or(w - 8.0 * k, |r| r[0] - 12.0 * k));
    let dt = f.width("+00.00") * k; let dwmax = (500.0 * k).min(0.26 * w);
    let in_mid = mx1 - mx0 >= 88.0 * k + dt || !racing;
    let (dcx, dy, dw) = if in_mid {
        let dw = dwmax.min(mx1 - mx0 - 8.0 * k - dt).max(20.0 * k);
        ((w / 2.0).max(mx0 + dw / 2.0).min(mx1 - 8.0 * k - dt - dw / 2.0), fy, dw)
    } else {
        let (bx0, bx1) = (8.0 * k, mx1);
        let dw = dwmax.min(bx1 - bx0 - 8.0 * k - dt).max(20.0 * k);
        ((bx0 + bx1 - 8.0 * k - dt) / 2.0, fy + 3.0 * lh + 4.0 * k, dw)
    };
    let shown = h.dvalid && h.go && !h.done;
    let delta = shown.then(|| [dcx - dw / 2.0 - k, dy - 3.0 * k, dw + 8.0 * k + dt + k, lh]);
    let seg = h.seg_name.as_ref().and_then(|msg| {
        let sf = seg_font();
        let one = [msg.as_str()];
        let two: Vec<&str> = msg.split(" - ").map(str::trim).filter(|s| !s.is_empty()).collect();
        let ay = fy + lh;
        let mut cands = vec![([mx0, ay, mx1 - mx0, band_h - 2.0 * k - ay], if in_mid { dcx } else { (mx0 + mx1) / 2.0 })];
        if let Some(s) = stand {
            let by = fy + 3.0 * lh + 4.0 * k + if shown && !in_mid { lh + 2.0 * k } else { 0.0 };
            cands.push(([8.0 * k, by, s[0] - 12.0 * k - 8.0 * k, band_h - 2.0 * k - by], (8.0 * k + s[0] - 12.0 * k) / 2.0));
        }
        let mut best: Option<SegPlace> = None;
        for (r, cx) in cands {
            for lines in [&one[..], &two[..]] {
                if lines.len() > 1 && best.as_ref().is_some_and(|b| b.sc >= 0.75 * k) { continue; }
                if let Some(p) = seg_fit(sf, lines, r, cx, k) { if best.as_ref().map_or(true, |b| p.sc > b.sc + 1e-4) { best = Some(p); } }
            }
            if best.as_ref().is_some_and(|b| b.sc >= 0.999 * k) { break; }
        }
        if stand.is_none() && best.as_ref().map_or(true, |b| b.sc < 0.5 * k) {
            let by = fy + 3.0 * lh + 2.0 * k;
            if let Some(p) = seg_fit(sf, &one, [8.0 * k, by, w - 16.0 * k, 2.0 * lh], w / 2.0, k) { if best.as_ref().map_or(true, |b| p.sc > b.sc) { best = Some(p); } }
        }
        best
    });
    let band_h = seg.as_ref().map_or(band_h, |s| band_h.max(s.rect[1] + s.rect[3] + 4.0 * k));
    Classic {
        k, band_h, fy, lh, laps, timing, tx0: 170.0 * k, colw: colw0 * k, stand, gx: gx0 * k, first, nrows, delta, dcx, dy, dw, seg,
        speed: [40.0, hh - 104.0, 3.0 * 62.0 - 22.0, 76.0], rpm: [40.0, hh - 176.0, 5.0 * 40.0 - 14.0, 48.0],
        gear: [w - 92.0, hh - 150.0, 40.0, 76.0], gear_lamp: [w - 100.0, hh - 164.0, 12.0, 12.0],
    }
}

pub fn top_h(w: f32, hh: f32, f: &Font, h: &Hud) -> f32 {
    if h.band { if h.band_hidden { 0.0 } else { crate::band::height(hh as usize) as f32 } } else { classic_layout(w, hh, f, h).band_h }
}

pub fn fps_rect(w: f32, hh: f32, f: &Font, h: &Hud) -> Option<Rect> {
    h.fps.as_ref().map(|t| { let s = fps_scale(w, f, h, t); let (bw, bh) = (f.width(t) * s + 16.0, f.lineh * s + 8.0); [w - bw - 8.0, hh - bh - 8.0, bw, bh] })
}

fn fps_scale(w: f32, f: &Font, h: &Hud, t: &str) -> f32 { grow(1.0, h.tk(), (w / 3.0) / f.width(t).max(1.0)) }

pub fn notes_rects(w: f32, hh: f32, f: &Font, h: &Hud) -> Vec<(Rect, f32, String, Rgb)> {
    let x0 = if h.band { 8.0 } else { 240.0 };
    let fps = fps_rect(w, hh, f, h);
    let (mut right, mut y) = (fps.map_or(w - 8.0, |r| r[0] - 8.0), hh - 8.0);
    let tw = [&h.steady, &h.notice].iter().filter_map(|t| t.as_ref().map(|t| f.width(t))).fold(1.0, f32::max);
    if let Some(r) = fps.filter(|_| (right - x0 - 16.0) / tw < 0.7) { y = r[1] - 4.0; right = if h.band { w - 8.0 } else { w - 108.0 }; }
    let mut v = Vec::new();
    for (t, col) in [(&h.steady, (1.0, 0.78, 0.25)), (&h.notice, (0.95, 0.95, 0.95))] {
        let Some(t) = t else { continue };
        let sc = ((right - x0 - 16.0) / f.width(t).max(1.0)).min(h.tk()).max(0.2);
        let (bw, bh) = (f.width(t) * sc + 16.0, f.lineh * sc + 8.0);
        y -= bh;
        v.push(([x0, y, bw, bh], sc, t.clone(), col));
        y -= 4.0;
    }
    v
}

pub fn flag(c: &mut Canvas, f: &Font, h: &Hud, kind: u8) {
    let (w, hh) = (c.w as f32, c.h as f32);
    let fw = (0.11 * w).round(); let fh = (0.62 * fw).round(); let fx = (0.05 * w).round();
    let fy = (0.45 * hh - fh / 2.0).round();
    c.quad(fx - 10.0, fy - 6.0, 6.0, fh * 2.2, (0.55, 0.45, 0.30));
    let nx = if kind == 6 { 6 } else if kind == 3 { 24 } else { 8 };
    let ny = if kind == 6 { 4 } else { 1 };
    let (sw, sh) = (fw / nx as f32, fh / ny as f32);
    let t = h.t as f32;
    for i in 0..nx {
        let ph = std::f32::consts::TAU * (1.6 * t - i as f32 / nx as f32);
        let dy = 0.05 * fh * ph.sin() * (i as f32 / nx as f32);
        let sd = 0.96 + 0.04 * ph.cos();
        for j in 0..ny {
            let col = match kind {
                2 => (0.98 * sd, 0.84 * sd, 0.08),
                3 => (0.05, 0.05, 0.05),
                1 => (0.08, 0.30 * sd, 0.88 * sd),
                4 => (0.04 * sd, 0.04 * sd, 0.04 * sd),
                _ => if kind == 5 || (i + j) % 2 == 0 { (sd, sd, sd) } else { (0.06, 0.06, 0.06) },
            };
            c.quad(fx + i as f32 * sw, fy + j as f32 * sh + dy, sw + 1.0, sh, col);
        }
        if kind == 3 {
            let r = 0.30 * fh; let dxc = fx + (i as f32 + 0.5) * sw - (fx + fw / 2.0);
            if dxc.abs() < r { let hq = (r * r - dxc * dxc).sqrt(); c.quad(fx + i as f32 * sw, fy + fh / 2.0 - hq + dy, sw + 1.0, 2.0 * hq, (1.0 * sd, 0.45 * sd, 0.05 * sd)); }
        }
    }
    if kind == 3 && notice_lines(h).is_empty() {
        let m = if h.pit_own { MEATBALL_OWN_TEXT } else { meatball_text(h.pad) };
        let s = msg_scale(w, f, h, &[m]);
        let my = msg_y(c, h, 0.22 * hh) + 2.2 * f.lineh * s; let bw = f.width(m) * s + 40.0;
        c.quad(w / 2.0 - bw / 2.0, my - 14.0, bw, f.lineh * s + 28.0, (0.06, 0.06, 0.08));
        c.text(f, w / 2.0 - f.width(m) * s / 2.0, my, m, (1.0, 0.55, 0.15), s);
    }
}

pub fn meatball_text(pad: bool) -> &'static str {
    if pad { "MEATBALL FLAG -- your car is damaged: stop in the pit box at the centre for repairs" }
    else { "MEATBALL FLAG -- your car is damaged: stop in your pit box for repairs" }
}

pub const MEATBALL_OWN_TEXT: &str = "MEATBALL FLAG -- your car is damaged: stop in your marked pit box for repairs";
pub fn repair_text(left: i64) -> String { format!("Repairing: {} s -- stay stopped", left.max(0)) }
pub const REPAIR_LEAVE_TEXT: &str = "Driving off ends the repair (the damage stays)";
pub const REPAIRED_TEXT: &str = "Damage repaired -- go!";
pub const REPAIR_ABORTED_TEXT: &str = "Repair stopped -- the damage stays";
pub const PIT_HINT_TEXT: &str = "Pit box ahead: stop in your marked box to repair";

pub const PAD_WRECK_TEXT: [&str; 2] = ["CAR WRECKED -- engine and gearbox out", "Shift+R: a fresh car in the pit at the centre     R: restart"];
pub const PAD_PIT_TEXT: &str = "PIT STOP -- repairs and new tyres: stay stopped, 8 s";

pub const WRECK_TEXT: &str = "CAR WRECKED -- engine and gearbox out";
pub const WRECK_WAY: &str = "SHIFT+R: back onto the track     R: restart the race";
pub const WHEEL_OFF_WAY: &str = "A wheel has come off -- R: restart the race";
pub const PAD_WHEEL_OFF_TEXT: [&str; 2] = [PAD_WRECK_TEXT[0], WHEEL_OFF_WAY];
pub const INSTANT_WAY: &str = "     I or left arrow: instant replay";
pub fn pit_service_text(left: i64) -> String { format!("PIT STOP -- repairs, new tyres, fuel: {} s -- stay stopped", left.max(0)) }
pub const RESTORED_TEXT: &str = "CAR RESTORED -- go!";

const NOTE_AMBER: Rgb = (1.0, 0.82, 0.25);
const NOTE_WHITE: Rgb = (0.92, 0.92, 0.92);

pub fn notice_lines(h: &Hud) -> Vec<(String, Rgb)> {
    if h.replay { return Vec::new(); }
    if h.pad {
        let lines: &[&str] = if h.wrecked && h.wheel_off { &PAD_WHEEL_OFF_TEXT } else if h.wrecked { &PAD_WRECK_TEXT }
            else if h.pit_stop { std::slice::from_ref(&PAD_PIT_TEXT) } else { return Vec::new() };
        return lines.iter().enumerate().map(|(i, m)| (m.to_string(), if i == 0 { NOTE_AMBER } else { NOTE_WHITE })).collect();
    }
    if h.wrecked {
        let way = format!("{}{}", if h.wheel_off { WHEEL_OFF_WAY } else { WRECK_WAY }, if h.instant { INSTANT_WAY } else { "" });
        vec![(WRECK_TEXT.to_string(), NOTE_AMBER), (way, NOTE_WHITE)]
    } else if h.pit_own && h.pit_stop { vec![(repair_text(h.pit_left), NOTE_WHITE), (REPAIR_LEAVE_TEXT.to_string(), NOTE_WHITE)] }
    else if h.pit_own && h.restored { vec![(REPAIRED_TEXT.to_string(), NOTE_WHITE)] }
    else if h.pit_aborted { vec![(REPAIR_ABORTED_TEXT.to_string(), NOTE_AMBER)] }
    else if h.pit_hint { vec![(PIT_HINT_TEXT.to_string(), NOTE_AMBER)] }
    else if h.pit_stop { vec![(pit_service_text(h.pit_left), NOTE_WHITE)] }
    else if h.restored { vec![(RESTORED_TEXT.to_string(), NOTE_WHITE)] }
    else { Vec::new() }
}

pub fn msg_scale(w: f32, f: &Font, h: &Hud, lines: &[&str]) -> f32 {
    let tw = lines.iter().map(|m| f.width(m)).fold(0.0, f32::max).max(1.0);
    grow(1.0, h.tk(), (w - 60.0) / tw)
}

pub fn msg_y(c: &Canvas, h: &Hud, old: f32) -> f32 {
    if h.band && !h.band_hidden { crate::band::layout(c.w as f32, crate::band::height(c.h) as f32).mirror[1] + 10.0 } else { old }
}

pub fn gpu_warn_box(c: &mut Canvas, f: &Font, h: &Hud) {
    if h.gpu_warn.is_empty() { return; }
    let w = c.w as f32;
    let tw = h.gpu_warn.iter().map(|m| f.width(m)).fold(0.0, f32::max);
    let sc = ((w - 60.0) / tw.max(1.0)).min(h.tk());
    let lh = 1.4 * f.lineh * sc;
    let bw = tw * sc + 40.0;
    let y0 = 0.30 * c.h as f32;
    c.quad(w / 2.0 - bw / 2.0 - 3.0, y0 - 17.0, bw + 6.0, lh * h.gpu_warn.len() as f32 + 34.0, (0.95, 0.65, 0.10));
    c.quad(w / 2.0 - bw / 2.0, y0 - 14.0, bw, lh * h.gpu_warn.len() as f32 + 28.0, (0.08, 0.06, 0.04));
    for (i, m) in h.gpu_warn.iter().enumerate() {
        let col = if i < 2 { (1.0, 0.75, 0.2) } else { (0.95, 0.95, 0.95) };
        c.text(f, w / 2.0 - f.width(m) * sc / 2.0, y0 + lh * i as f32, m, col, sc);
    }
}

pub fn notice(c: &mut Canvas, f: &Font, h: &Hud) {
    let lines = notice_lines(h);
    if lines.is_empty() { return; }
    let (w, hh) = (c.w as f32, c.h as f32);
    let s = msg_scale(w, f, h, &lines.iter().map(|l| l.0.as_str()).collect::<Vec<_>>());
    let lh = f.lineh * s;
    let my = if h.wrecked { msg_y(c, h, 0.30 * hh) } else { msg_y(c, h, 0.22 * hh) + 2.2 * lh }; let bw = lines.iter().map(|m| f.width(&m.0) * s).fold(0.0, f32::max) + 40.0;
    let n = lines.len() as f32;
    c.quad(w / 2.0 - bw / 2.0, my - 14.0, bw, (1.4 * n - 0.4) * lh + 28.0, (0.06, 0.06, 0.08));
    for (i, (m, col)) in lines.iter().enumerate() {
        c.text(f, w / 2.0 - f.width(m) * s / 2.0, my + 1.4 * i as f32 * lh, m, *col, s);
    }
}

pub const START_PROMPT_TEXT: &str = "Shift up or down to start the lights";
pub fn start_prompt(c: &mut Canvas, f: &Font, t: f64, k: f32) {
    let w = c.w as f32;
    let puls = 0.55 + 0.45 * (std::f64::consts::TAU * t).sin() as f32;
    let (bw, bh) = (300.0f32, 110.0f32);
    let (bx, by) = ((w / 2.0 - bw / 2.0).floor(), 10.0f32);
    c.quad(bx - 6.0, by - 6.0, bw + 12.0, bh + 12.0, (0.16, 0.18, 0.22));
    c.quad(bx, by, bw, bh, (0.07, 0.07, 0.08));
    for k in 0..3 {
        let (lx, ly) = (bx + 30.0 + 90.0 * k as f32, by + 20.0);
        c.quad(lx - 4.0, ly - 4.0, 78.0, 78.0, (0.18, 0.18, 0.2));
        c.quad(lx, ly, 70.0, 70.0, (RED.0 * puls, 0.08 * puls, 0.08 * puls));
    }
    let sc = ((w - 40.0) / f.width(START_PROMPT_TEXT).max(1.0)).min(k);
    let (tw, ty) = (f.width(START_PROMPT_TEXT) * sc, by + bh + 14.0);
    c.quad(w / 2.0 - tw / 2.0 - 12.0, ty - 6.0, tw + 24.0, f.lineh * sc + 12.0, (0.04, 0.04, 0.06));
    c.text(f, w / 2.0 - tw / 2.0, ty, START_PROMPT_TEXT, (1.0, 0.82, 0.35), sc);
}

pub fn start_lights(c: &mut Canvas, countdown: f64) {
    let w = c.w as f32;
    let n = countdown.ceil() as i64;
    let lit = if n > 0 { (6 - n).clamp(1, 4) } else { 4 };
    let (bw, bh) = (390.0f32, 110.0f32);
    let (bx, by) = ((w / 2.0 - bw / 2.0).floor(), 10.0f32);
    c.quad(bx - 6.0, by - 6.0, bw + 12.0, bh + 12.0, (0.16, 0.18, 0.22));
    c.quad(bx, by, bw, bh, (0.07, 0.07, 0.08));
    for k in 0..4 {
        let (lx, ly) = (bx + 30.0 + 90.0 * k as f32, by + 20.0);
        c.quad(lx - 4.0, ly - 4.0, 78.0, 78.0, (0.18, 0.18, 0.2));
        c.quad(lx, ly, 70.0, 70.0, if n <= 0 { GREEN } else if k < lit { RED } else { (0.12, 0.05, 0.05) });
    }
}

pub fn board(c: &mut Canvas, f: &Font, h: &Hud) {
    let (r, sc, rows, slots, _me) = board_place(c.w as f32, c.h as f32, f, h);
    let [bx, by, bw, bh] = r; let lh = f.lineh;
    c.quad(bx, by, bw, bh, (0.04, 0.04, 0.06)); c.quad(bx, by, 6.0, bh, (1.0, 0.82, 0.25));
    for (k, r) in rows.iter().enumerate() {
        let col = if k == 0 { (1.0, 0.82, 0.25) } else if k == 1 { (0.95, 0.95, 0.95) } else if k >= 2 && slots[k] == 0 { h.label_rgb.unwrap_or((1.0, 0.82, 0.35)) } else if slots[k] > 0 { row_rgb(h, slots[k], (0.80, 0.82, 0.86)) } else { (0.80, 0.82, 0.86) };
        let y = by + 12.0 + k as f32 * sc * lh;
        c.text(f, bx + 18.0, y, r, col, sc);
    }
}

pub fn board_place(w: f32, hh: f32, f: &Font, h: &Hud) -> (Rect, f32, Vec<String>, Vec<u8>, usize) {
    let lh = f.lineh;
    let me = h.stand.iter().position(|e| e.0 == 0).map_or(1, |p| p + 1);
    let togo = (h.laps_r - h.laps).max(0);
    let mut rows = vec![format!("LAP {} OF {}   -   {} TO GO", (h.laps + 1).min(h.laps_r), h.laps_r, togo), format!("POSITION {} OF {}", me, h.stand.len().max(1))];
    let mut slots = vec![0u8, 0u8];
    let (bx, by) = (24.0f32, if h.band { crate::band::height(hh as usize) as f32 } else { classic_layout(w, hh, f, h).band_h } + 24.0);
    let bottom = if h.band { hh - 8.0 - 2.0 * (lh * h.tk() + 12.0) - 8.0 } else { hh - 176.0 - 8.0 };
    let fit = (((bottom - by - 24.0) / (0.6 * lh)).floor() as usize).saturating_sub(2).clamp(1, 8);
    let first = stand_window(h.stand.len().min(8.max(me)), Some(me - 1), fit);
    for (i, e) in h.stand.iter().enumerate().skip(first).take(fit) {
        rows.push(format!("{}  {}", i + 1, stand_name(h, e.0)));
        slots.push(e.0 as u8);
    }
    let right = w - 8.0;
    let rw1 = rows.iter().map(|r| f.width(r)).fold(0.0, f32::max);
    let sc = (1.3 * h.tk()).min((bottom - by - 24.0) / (rows.len() as f32 * lh)).min((right - bx - 32.0) / rw1.max(1.0)).max(0.1);
    let bw = rows.iter().map(|r| f.width(r) * sc).fold(0.0, f32::max) + 32.0; let bh = rows.len() as f32 * sc * lh + 24.0;
    ([bx, by, bw, bh], sc, rows, slots, me)
}

#[cfg(test)]
mod fps_tests {
    use super::*;
    #[test]
    fn the_readout_text() {
        assert_eq!(fps_text(60.0, 16.6667, 22.4), "60 fps 16.7 ms (max 22)");
        assert_eq!(fps_text(144.0, 6.94, 9.0), "144 fps 6.9 ms (max 9)");
    }
    #[test]
    fn f_toggles_the_meter_by_press_not_hold() {
        let mut m = FpsMeter::default();
        assert!(m.text().is_none(), "default off");
        m.key(true); m.key(true); m.key(true);
        assert!(m.show, "a held key switches once");
        m.key(false); m.key(true);
        assert!(!m.show && m.text().is_none(), "the next press switches it off");
        m.key(false); m.key(true);
        assert!(m.show);
        for _ in 0..30 { m.frame(1.0 / 60.0); }
        assert_eq!(m.text().as_deref(), Some("60 fps 16.7 ms (max 17)"));
    }
    #[test]
    fn the_own_stall_rule_words() {
        let lines = |h: Hud| notice_lines(&h).into_iter().map(|l| l.0).collect::<Vec<_>>();
        let own = Hud { pit_own: true, ..Default::default() };
        assert_eq!(lines(Hud { pit_stop: true, pit_left: 9, ..own.clone() }), vec!["Repairing: 9 s -- stay stopped".to_string(), REPAIR_LEAVE_TEXT.to_string()]);
        assert_eq!(lines(Hud { restored: true, ..own.clone() }), vec![REPAIRED_TEXT.to_string()]);
        assert_eq!(lines(Hud { pit_aborted: true, ..own.clone() }), vec![REPAIR_ABORTED_TEXT.to_string()]);
        assert_eq!(lines(Hud { pit_hint: true, ..own.clone() }), vec![PIT_HINT_TEXT.to_string()]);
        assert!(lines(own.clone()).is_empty());
        assert_eq!(lines(Hud { pit_stop: true, pit_left: 6, ..Default::default() }), vec![pit_service_text(6)], "Julia's stop keeps Julia's words");
        for t in [PIT_HINT_TEXT, REPAIR_LEAVE_TEXT, REPAIRED_TEXT, REPAIR_ABORTED_TEXT, MEATBALL_OWN_TEXT] { for k in ["key", "button", "press", "Shift", "pad"] { assert!(!t.contains(k), "{t}"); } }
        let f = Font::load();
        let shown = |h: Hud| { let mut c = Canvas::new(1280, 720); notice(&mut c, &f, &h); c.px };
        assert!(shown(Hud { pit_hint: true, ..own.clone() }) != vec![[0.0f32; 4]; 1280 * 720]);
    }
    #[test]
    fn the_notices_name_the_way_out_on_the_pad_and_on_a_track() {
        assert!(meatball_text(false).contains("stop in your pit box"), "a track keeps its words");
        let m = meatball_text(true);
        assert!(m.contains("pit box at the centre"), "{m}");
        assert!(PAD_WRECK_TEXT[1].contains("Shift+R") && PAD_WRECK_TEXT[1].contains("pit at the centre") && PAD_WRECK_TEXT[1].contains("R: restart"));
        let f = Font::load();
        let hud = |pad: bool, wrecked: bool, pit_stop: bool| Hud { pad, wrecked, pit_stop, pit_left: 6, ..Default::default() };
        let shown = |h: Hud| { let mut c = Canvas::new(1280, 720); notice(&mut c, &f, &h); c.px };
        let blank = vec![[0.0f32; 4]; 1280 * 720];
        assert!(shown(hud(true, true, false)) != blank && shown(hud(true, false, true)) != blank, "a wreck and a stop on the pad show their notices");
        assert!(shown(hud(true, true, false)) != shown(hud(true, false, true)));
        assert!(shown(hud(true, false, false)) == blank && shown(hud(false, false, false)) == blank, "nothing without a wreck or a stop");
        let lines = |h: Hud| notice_lines(&h).into_iter().map(|l| l.0).collect::<Vec<_>>();
        assert_eq!(lines(hud(false, true, false)), vec![WRECK_TEXT.to_string(), WRECK_WAY.to_string()]);
        assert_eq!(lines(Hud { instant: true, ..hud(false, true, false) })[1], "SHIFT+R: back onto the track     R: restart the race     I or left arrow: instant replay");
        assert_eq!(lines(Hud { wheel_off: true, ..hud(false, true, false) })[1], "A wheel has come off -- R: restart the race");
        assert_eq!(lines(hud(false, false, true)), vec!["PIT STOP -- repairs, new tyres, fuel: 6 s -- stay stopped".to_string()]);
        assert_eq!(lines(Hud { restored: true, ..hud(false, false, false) }), vec!["CAR RESTORED -- go!".to_string()]);
        assert!(lines(Hud { replay: true, ..hud(false, true, false) }).is_empty(), "no notice in a replay");
        assert!(shown(hud(false, true, false)) != blank && shown(hud(false, false, true)) != blank && shown(hud(false, true, false)) != shown(hud(true, true, false)));
        let words = |h: Hud| { let mut c = Canvas::new(1280, 720); flag(&mut c, &f, &h, 3); c.px };
        assert!(words(hud(true, false, false)) != words(hud(false, false, false)));
        assert!(words(hud(true, true, false)) != words(hud(true, false, false)) && words(hud(true, false, true)) != words(hud(true, false, false)));
        assert!(words(hud(true, true, false)) == words(hud(true, false, true)), "only the cloth: no words under either notice");
        assert!(words(hud(false, true, false)) == words(hud(true, true, false)) && words(hud(false, false, true)) == words(hud(true, true, false)), "a track too");
    }
    #[test]
    fn no_label_outside_the_band() {
        let f = Font::load();
        for (w, hh) in [(1920usize, 1080usize), (1280, 720), (640, 480)] {
            for (band, hidden) in [(true, false), (true, true), (false, false)] {
                let base = Hud { band, band_hidden: hidden, label_rgb: Some((0.9, 0.62, 0.0)), is_race: true, nai: 6, stand: (0..7).map(|i| (i, 1.0 - 0.01 * i as f64)).collect(), you: "side2".into(), ..Default::default() };
                let lab = Hud { label: "side2: Lotus".into(), ..base.clone() };
                let pic = |h: &Hud| { let mut c = Canvas::new(w, hh); if band { draw_overlay(&mut c, &f, h) } else { draw(&mut c, &f, h) }; c };
                assert!(pic(&base).px == pic(&lab).px, "{w}x{hh} band {band} hidden {hidden}: the label is drawn outside the band");
            }
        }
        assert_eq!(Hud { label: "Ann: Lotus".into(), you: "Ann".into(), ..Default::default() }.you_name(), "Ann");
        assert_eq!(Hud::default().you_name(), "You");
    }
    #[test]
    fn the_box_draws_only_when_on() {
        let f = Font::load();
        let (mut a, mut b) = (Canvas::new(640, 360), Canvas::new(640, 360));
        fps_box(&mut a, &f, &Hud::default());
        assert!(a.px.iter().all(|p| p[3] == 0.0), "off: 0 px");
        fps_box(&mut b, &f, &Hud { fps: Some(fps_text(60.0, 16.6, 22.0)), ..Default::default() });
        assert!(b.px.iter().any(|p| p[3] > 0.0));
        assert!(b.at(0, 0)[3] == 0.0 && b.at(639, 359)[3] == 0.0, "a corner box that leaves the rest alone");
    }
}

pub fn fps_text(fps: f64, ms: f64, max_ms: f64) -> String { format!("{:.0} fps {:.1} ms (max {:.0})", fps, ms, max_ms) }

pub fn fps_box(c: &mut Canvas, f: &Font, h: &Hud) {
    let (Some(t), Some([x, y, w, bh])) = (&h.fps, fps_rect(c.w as f32, c.h as f32, f, h)) else { return };
    c.quad(x, y, w, bh, (0.04, 0.04, 0.06));
    c.text(f, x + 8.0, y + 4.0, t, (0.55, 1.0, 0.55), fps_scale(c.w as f32, f, h, t));
}

#[derive(Default)]
pub struct FpsMeter { pub show: bool, key_down: bool, acc: f64, n: u32, worst: f64, text: Option<String> }
impl FpsMeter {
    pub fn new(show: bool) -> FpsMeter { FpsMeter { show, ..Default::default() } }
    pub fn key(&mut self, down: bool) {
        if down && !self.key_down { self.show = !self.show; self.reset(); }
        self.key_down = down;
    }
    fn reset(&mut self) { self.acc = 0.0; self.n = 0; self.worst = 0.0; self.text = None; }
    pub fn frame(&mut self, dt: f64) {
        if !self.show { return; }
        self.acc += dt; self.n += 1; self.worst = self.worst.max(dt);
        if self.acc >= 0.5 || (self.text.is_none() && self.n >= 5) {
            let ms = self.acc / self.n as f64 * 1000.0;
            self.text = Some(fps_text(1000.0 / ms.max(1e-6), ms, self.worst * 1000.0));
            self.acc = 0.0; self.n = 0; self.worst = 0.0;
        }
    }
    pub fn text(&self) -> Option<String> { if self.show { self.text.clone().or_else(|| Some("-- fps".into())) } else { None } }
}

pub fn notes_box(c: &mut Canvas, f: &Font, h: &Hud) {
    for ([x, y, w, bh], sc, t, col) in notes_rects(c.w as f32, c.h as f32, f, h) {
        c.quad(x, y, w, bh, (0.04, 0.04, 0.06));
        c.text(f, x + 8.0, y + 4.0, &t, col, sc);
    }
}

pub fn pit_in_board(f: &Font, bw: f32) -> (Canvas, f32, f32) {
    let (w, h, ox, oy) = pit_in_frame(bw);
    let mut c = Canvas::new(w, h);
    pit_in_draw(&mut c, f, bw, ox, oy);
    (c, ox, oy)
}

pub fn pit_in_frame(bw: f32) -> (usize, usize, f32, f32) {
    let bh = 0.42 * bw;
    let (ox, oy) = ((0.54 * bw).ceil() + 1.0, (bh + 0.04 * bw).ceil() + 1.0);
    ((2.0 * ox) as usize, (oy + 1.3 * bh).ceil() as usize + 2, ox, oy)
}

pub fn pit_in_draw(c: &mut Canvas, f: &Font, bw: f32, sx: f32, sy: f32) {
    let bh = 0.42 * bw;
    c.quad(sx - 0.42 * bw, sy, 0.035 * bw, 1.3 * bh, (0.25, 0.25, 0.25));
    c.quad(sx + 0.385 * bw, sy, 0.035 * bw, 1.3 * bh, (0.25, 0.25, 0.25));
    c.quad(sx - bw / 2.0 - 0.04 * bw, sy - bh - 0.04 * bw, bw + 0.08 * bw, bh + 0.08 * bw, (0.05, 0.05, 0.05));
    c.quad(sx - bw / 2.0, sy - bh, bw, bh, (0.98, 0.84, 0.10));
    let (t, sc) = ("PIT IN", 0.62 * bh / 18.0);
    c.text(f, sx - f.width(t) * sc / 2.0, sy - 0.81 * bh, t, (0.02, 0.02, 0.02), sc);
}

pub fn pit_in_width(d: f32, win_w: f32) -> Option<f32> { (d <= 400.0).then(|| (3000.0 / d.max(1.0)).clamp(48.0, 0.22 * win_w)) }

pub fn draw_overlay(c: &mut Canvas, f: &Font, h: &Hud) {
    c.clear();
    if let Some((x, y, bw)) = h.pitin { pit_in_draw(c, f, bw as f32, x as f32, y as f32); }
    fps_box(c, f, h);
    notes_box(c, f, h);
    let kind = if matches!(h.flag, 4 | 5 | 6) { h.flag } else if h.meatball { 3 } else { h.flag };
    if kind != 0 { flag(c, f, h, kind); }
    notice(c, f, h);
    if h.board { board(c, f, h); }
    if let Some(cd) = h.countdown { start_lights(c, cd); } else if let Some(t) = h.start_prompt { start_prompt(c, f, t, h.tk()); }
    gpu_warn_box(c, f, h);
}

pub fn draw(c: &mut Canvas, f: &Font, h: &Hud) {
    c.clear();
    if let Some((x, y, bw)) = h.pitin { pit_in_draw(c, f, bw as f32, x as f32, y as f32); }
    fps_box(c, f, h);
    notes_box(c, f, h);
    let (w, hh) = (c.w as f32, c.h as f32);
    let l = classic_layout(w, hh, f, h);
    let (k, lh, fy, fx) = (l.k, l.lh, l.fy, l.laps[0]);
    c.quad(0.0, 0.0, w, l.band_h, (0.0, 0.0, 0.0));
    let cur = if h.go && !h.done { h.t - h.lap_t0 } else if h.smoke { 23.27 } else { 0.0 };
    c.text(f, fx, fy, &format!("I  {}", lapfmt(cur)), (1.0, 0.45, 1.0), k);
    c.text(f, fx, fy + lh, &format!("B  {}", lapfmt(if h.smoke { 92.1 } else { h.best })), (0.75, 0.75, 0.75), k);
    c.text(f, fx, fy + 2.0 * lh, &format!("L  {}", lapfmt(if h.smoke { 94.3 } else { h.last })), (0.45, 0.95, 0.45), k);
    let mut pos = 0usize;
    if let Some([tx, ..]) = l.stand {
        let ppy = h.stand.iter().find(|e| e.0 == 0).map_or(0.0, |e| e.1);
        c.text(f, tx, fy, &format!("Track Position ({}L)", if h.stand.is_empty() { 1 } else { h.laps + 1 }), (0.95, 0.95, 0.95), k);
        for (i, e) in h.stand.iter().enumerate() {
            if e.0 == 0 { pos = i + 1; }
            if i < l.first || i >= l.first + l.nrows { continue; }
            let gap = ((e.1 - ppy) * h.lap_len).round() as i64;
            let col = if e.0 == 0 { h.label_rgb.unwrap_or((1.0, 0.82, 0.35)) } else { row_rgb(h, e.0 as u8, (0.95, 0.95, 0.95)) };
            let y = fy + (i - l.first + 1) as f32 * lh;
            c.text(f, tx, y, &format!("{} {}", i + 1, stand_name(h, e.0)), col, k);
            c.text(f, tx + l.gx, y, &format!("{}{}m", if gap >= 0 { "+" } else { "" }, gap), col, k);
        }
    }
    if !h.secs.is_empty() {
        let lapn = if h.is_race { (h.laps + 1).min(h.laps_r) } else { h.laps + 1 };
        let lapn_r = if h.is_race { h.laps_r } else { 0 };
        let (pos, nfield) = match h.rank { racer_sim::world::Rank::Own => (pos, 1 + h.nai), racer_sim::world::Rank::Hidden => (0, 1 + h.nai), racer_sim::world::Rank::Of { pos, field, .. } => (pos, field) };
        timing_cols(c, f, h, l.tx0, fy, lapn, lapn_r, pos, nfield, l.colw, k);
    }
    if l.delta.is_some() { delta_bar(c, f, l.dcx, l.dy, l.dw, lh - 6.0 * k, h.delta, k); }
    if let Some(s) = &l.seg { for (t, x, y) in &s.lines { c.text(seg_font(), *x, *y, t, (0.95, 0.95, 0.95), s.sc); } }
    number(c, 40.0, hh - 104.0, 40.0, 76.0, 11.0, h.kmh, WHITE);
    digit(c, w - 92.0, hh - 150.0, 40.0, 76.0, 11.0, if h.gear <= 0 { -1 } else { h.gear.clamp(1, 9) as i32 }, AMBER);
    c.quad(w - 100.0, hh - 164.0, 12.0, 12.0, if h.manual { AMBER } else { GREEN });
    let rc = if h.rpm >= 0.95 * h.revlim { RED } else if h.rpm >= 0.80 * h.revlim { AMBER } else { WHITE };
    number(c, 40.0, hh - 176.0, 26.0, 48.0, 7.0, h.rpm, rc);
    let kind = if matches!(h.flag, 4 | 5 | 6) { h.flag } else if h.meatball { 3 } else { h.flag };
    if kind != 0 { flag(c, f, h, kind); }
    notice(c, f, h);
    if h.board { board(c, f, h); }
    if let Some(cd) = h.countdown { start_lights(c, cd); } else if let Some(t) = h.start_prompt { start_prompt(c, f, t, h.tk()); }
    gpu_warn_box(c, f, h);
}

fn delta_bar(c: &mut Canvas, f: &Font, cx: f32, y: f32, w: f32, h: f32, delta: f64, k: f32) {
    c.quad(cx - w / 2.0, y, w, h, (0.16, 0.16, 0.18));
    let fl = ((delta.abs() / 2.0).clamp(0.0, 1.0) as f32) * (w / 2.0);
    if delta > 0.0 { c.quad(cx - fl, y, fl, h, (0.86, 0.12, 0.10)); } else if delta < 0.0 { c.quad(cx, y, fl, h, (0.15, 0.78, 0.22)); }
    c.quad(cx - k, y - 2.0 * k, 2.0 * k, h + 4.0 * k, (0.9, 0.9, 0.9));
    let msg = format!("{}{}", if delta >= 0.0 { "+" } else { "-" }, fmt2(delta.abs()));
    c.text(f, cx + w / 2.0 + 8.0 * k, y + (h - f.lineh * k) / 2.0, &msg, if delta > 0.0 { (1.0, 0.45, 0.40) } else { (0.45, 1.0, 0.45) }, k);
}

#[allow(clippy::too_many_arguments)]
fn timing_cols(c: &mut Canvas, f: &Font, h: &Hud, x0: f32, y0: f32, lapn: i64, lap_n: i64, pos: usize, nfield: usize, colw: f32, k: f32) -> f32 {
    let lh = f.lineh * k; let mut x = x0;
    let cur_sec = (1..h.secs.len()).fold(0, |k, j| if h.lasts >= h.secs[j] { j } else { k }) + 1;
    for j in 0..h.secs.len() {
        c.text(f, x, y0, &format!("S{}", j + 1), if j + 1 == cur_sec { (1.0, 0.82, 0.35) } else { (0.75, 0.75, 0.75) }, k);
        let done = !h.sec_now[j].is_nan();
        let d = if done { h.sec_now[j] } else { h.sec_last[j] };
        c.text(f, x, y0 + lh, &secfmt(d), if done { (0.95, 0.95, 0.95) } else { (0.55, 0.55, 0.55) }, k);
        let dd = if done { h.sec_dnow[j] } else { h.sec_dlast[j] };
        if !d.is_nan() && !dd.is_nan() {
            let sg = if dd > 0.0005 { "+" } else if dd < -0.0005 { "-" } else { " " };
            c.text(f, x, y0 + 2.0 * lh, &format!("{sg}{}", fmt2(dd.abs())), if dd > 0.0005 { (1.0, 0.45, 0.40) } else { (0.45, 1.0, 0.45) }, k);
        }
        x += colw;
    }
    let opt = if h.sec_best.iter().any(|v| v.is_nan()) { 0.0 } else { h.sec_best.iter().sum() };
    c.text(f, x, y0, &if lap_n > 0 { format!("Lap {lapn}/{lap_n}") } else { format!("Lap {lapn}") }, (0.95, 0.95, 0.95), k);
    if pos > 0 { c.text(f, x, y0 + lh, &format!("P{pos} of {nfield}"), (1.0, 0.82, 0.35), k); }
    c.text(f, x, y0 + 2.0 * lh, &format!("O  {}", lapfmt(opt)), (0.75, 0.75, 0.95), k);
    x + 120.0 * k
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pit_in_board_stands_on_two_posts_and_is_sized_by_distance() {
        assert_eq!(pit_in_width(1000.0, 1280.0), None);
        assert_eq!(pit_in_width(300.0, 1280.0), Some(48.0));
        assert_eq!(pit_in_width(30.0, 1280.0), Some(100.0));
        assert!((pit_in_width(2.0, 1280.0).unwrap() - 0.22 * 1280.0).abs() < 1e-3);
        let f = Font::load();
        let (c, ox, oy) = pit_in_board(&f, 200.0);
        let px = |x: f32, y: f32| { let p = c.at(x as usize, y as usize); (p[0], p[1], p[2], p[3]) };
        let yellow = |p: (f32, f32, f32, f32)| p.3 > 0.99 && p.0 > 0.9 && p.1 > 0.75 && p.2 < 0.2;
        assert!(yellow(px(ox - 90.0, oy - 5.0)) && yellow(px(ox + 90.0, oy - 80.0)), "the board's corners are yellow");
        let row = oy - 0.81 * 84.0 + 0.5 * 0.62 * 84.0;
        assert!((0..c.w).any(|x| { let p = c.at(x, row as usize); p[3] > 0.99 && p[0] < 0.3 }), "dark words on the board");
        assert!(px(ox - 0.42 * 200.0 + 3.0, oy + 50.0).3 > 0.99 && px(ox + 0.385 * 200.0 + 3.0, oy + 50.0).3 > 0.99, "two posts below it");
        assert!(px(ox, oy + 50.0).3 == 0.0, "nothing between the posts");
    }

    fn sample() -> Hud {
        Hud { kmh: 137.6, rpm: 8000.0, revlim: REV_LIMIT, gear: 2, manual: false, is_race: true, go: true, done: false, t: 40.0, lap_t0: 14.47, best: 0.0, last: 0.0,
              laps: 0, laps_r: 1, nai: 6, lap_len: 5757.0, secs: vec![0.0, 1971.0, 2720.0, 3772.0, 4905.0], sec_now: vec![f64::NAN; 5], sec_last: vec![f64::NAN; 5],
              sec_dnow: vec![f64::NAN; 5], sec_dlast: vec![f64::NAN; 5], sec_best: vec![f64::NAN; 5], lasts: 100.0, delta: 0.0, dvalid: false,
              stand: vec![(5, 1.02), (0, 1.0), (6, 0.998), (1, 0.994), (2, 0.988), (3, 0.982), (4, 0.975)], smoke: true, meatball: false, flag: 0, board: false, countdown: None, drivers: default_drivers(), ..Default::default() }
    }

    #[test]
    fn formats_match_julia() {
        assert_eq!(lapfmt(92.1), "01:32.09");
        assert_eq!(lapfmt(0.0), "--:--.--");
        assert_eq!(fmt2(-0.004), "0.00"); assert_eq!(fmt2(-1.239), "-1.24"); assert_eq!(fmt2(12.3), "12.30");
        assert_eq!(secfmt(75.5), "1:15.50"); assert_eq!(secfmt(f64::NAN), "--.--");
    }

    #[test]
    fn band_height_follows_the_field() {
        let f = Font::load(); let mut h = sample();
        assert_eq!(band_px(&f, &h), 8.0 * 22.0 + 12.0);
        h.nai = 0; assert_eq!(band_px(&f, &h), 3.0 * 22.0 + 12.0);
    }

    #[test]
    fn digits_sit_where_julia_puts_them() {
        let f = Font::load(); let mut c = Canvas::new(1280, 720); draw(&mut c, &f, &sample());
        assert!(c.at(75, 616 + 11 + 5)[3] > 0.99 && c.at(75, 616 + 11 + 5)[0] > 0.85, "1 of the speed");
        assert_eq!(c.at(45, 640)[3], 0.0, "the left of a 1 is empty");
        let d = c.at(1186, 560); assert!(d[1] > 0.8 && d[0] < 0.5, "auto dot {d:?}");
        assert_eq!(c.at(600, 100), [0.0, 0.0, 0.0, 1.0]); assert_eq!(c.at(600, 300)[3], 0.0);
    }

    #[test]
    fn text_is_drawn_in_the_band() {
        let f = Font::load(); let mut c = Canvas::new(1280, 720); draw(&mut c, &f, &sample());
        let lit = |x0: usize, x1: usize, y0: usize, y1: usize| (y0..y1).any(|y| (x0..x1).any(|x| c.at(x, y)[0] > 0.3 || c.at(x, y)[1] > 0.3));
        assert!(lit(8, 120, 6, 28), "I row"); assert!(lit(170, 220, 6, 28), "S1"); assert!(lit(972, 1200, 6, 28), "Track Position");
        assert!(lit(972, 1200, 6 + 7 * 22, 6 + 8 * 22), "the 7th line of the list");
        assert!(!lit(400, 600, 100, 187), "the band is empty between the columns and the list");
    }
}
#[cfg(test)]
mod cost {
    use super::*;
    #[test]
    fn the_rev_readout_turns_amber_and_red_by_the_cars_own_rev_limit() {
        let c = racer_launcher::engine::Curves::load();
        assert_eq!(c.k_r("Lotus"), 1.0);
        let k = c.k_r("Ferrari");
        assert!(k > 1.0 && 0.95 * 9500.0 * k > 9032.0, "kR {k}");
        set_rev_scale(k);
        assert!((rev_limit() - 9500.0 * k).abs() < 1e-9);
        set_rev_scale(1.0);
    }
    #[test]
    fn a_frame_of_hud_is_cheap() {
        let f = Font::load(); let mut c = Canvas::new(1280, 720);
        let h = Hud { stand: (0..7).map(|i| (i, 1.0 - i as f64 * 0.01)).collect(), secs: vec![0.0; 5], sec_now: vec![1.0; 5], sec_last: vec![1.0; 5], sec_dnow: vec![0.1; 5], sec_dlast: vec![0.1; 5], sec_best: vec![1.0; 5], is_race: true, nai: 6, lap_len: 5000.0, kmh: 123.0, rpm: 7000.0, gear: 3, ..Default::default() };
        let t0 = std::time::Instant::now();
        for _ in 0..50 { draw(&mut c, &f, &h); let _ = c.rgba8(); }
        let ms = t0.elapsed().as_secs_f64() * 1000.0 / 50.0;
        eprintln!("hud frame: {ms:.2} ms");
        assert!(ms < 40.0);
    }
}
