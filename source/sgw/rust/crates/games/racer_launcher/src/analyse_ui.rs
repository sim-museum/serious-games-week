// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::Path;
use std::rc::Rc;

use slint::{ComponentHandle, Model, ModelRc, SharedString, StandardListViewItem, VecModel};

use crate::analyser::Replay;
use crate::analysis::Analysis;
use crate::charts::scene_of;
use crate::engine::{self, Curves};
use crate::graphs::*;
use crate::racegraphs::*;
use crate::scene::Painter;
use crate::ui::{AnalyseState, EngineState, Launcher, SRow, State};

pub const RACE_MODES: [&str; 3] = ["Race chart (position per lap, lapped cars)", "Race history (vs the winner's average lap)", "Lap chart (position per lap)"];
pub const REPORT_NAMES: [&str; 4] = ["Session summary", "Lap chart", "Lap by lap", "Speed report"];

pub struct AnalysisUi {
    pub an: Analysis,
    pub path: std::path::PathBuf,
    pub size: [(f64, f64); 5],
    pub drag: Option<(f64, f64)>,
    pub labels: BTreeMap<String, String>,
    pub chart: Option<RaceChart>,
    pub report: usize,
    pub race_mode: usize,
    pub timer: Rc<slint::Timer>,
}

#[derive(Default)]
pub struct AnalyseHolder {
    pub ui: Option<AnalysisUi>,
    pub labels: BTreeMap<String, String>,
    pub engine_wh: (f64, f64),
}

const G: usize = 0;
const M1: usize = 1;
const M2: usize = 2;
const TR: usize = 3;
const RC: usize = 4;

pub fn labels_from(data_root: Option<&Path>) -> BTreeMap<String, String> {
    let Some(root) = data_root else { return BTreeMap::new() };
    let Some(f) = racer_data::carset::ci_find(&root.join("Mods").join("GEM+"), "classic55.cst") else { return BTreeMap::new() };
    match std::fs::read(&f) {
        Ok(b) => car_labels(&String::from_utf8_lossy(&b), "55"),
        Err(_) => BTreeMap::new(),
    }
}

pub fn html_to_text(html: &str) -> String {
    let mut out = String::new();
    let mut rows: Vec<Vec<String>> = vec![];
    let (mut cell, mut row): (String, Vec<String>) = (String::new(), vec![]);
    let mut in_cell = false;
    let flush_table = |rows: &mut Vec<Vec<String>>, out: &mut String| {
        if rows.is_empty() {
            return;
        }
        let n = rows.iter().map(|r| r.len()).max().unwrap_or(0);
        let w: Vec<usize> = (0..n).map(|c| rows.iter().map(|r| r.get(c).map_or(0, |s| s.chars().count())).max().unwrap_or(0)).collect();
        for r in rows.iter() {
            let line: Vec<String> = (0..n).map(|c| format!("{:<w$}", r.get(c).map_or("", |s| s.as_str()), w = w[c])).collect();
            out.push_str(line.join("  ").trim_end());
            out.push('\n');
        }
        rows.clear();
    };
    let mut i = 0;
    let b = html.as_bytes();
    let dec = |s: &str| s.replace("&lt;", "<").replace("&gt;", ">").replace("&nbsp;", " ").replace("&amp;", "&");
    while i < b.len() {
        if b[i] == b'<' {
            let j = html[i..].find('>').map_or(html.len(), |k| i + k + 1);
            let tag = html[i + 1..j.saturating_sub(1)].trim().to_lowercase();
            let name = tag.trim_start_matches('/').split([' ', '/']).next().unwrap_or("").to_string();
            let closing = tag.starts_with('/');
            match (name.as_str(), closing) {
                ("td" | "th", false) => {
                    in_cell = true;
                    cell.clear();
                }
                ("td" | "th", true) => {
                    row.push(dec(cell.trim()));
                    in_cell = false;
                }
                ("tr", true) => rows.push(std::mem::take(&mut row)),
                ("table", true) => flush_table(&mut rows, &mut out),
                ("h2" | "h3" | "p", true) => out.push_str("\n"),
                ("h2" | "h3" | "p", false) => {
                    flush_table(&mut rows, &mut out);
                    if !out.is_empty() && !out.ends_with("\n\n") {
                        out.push('\n');
                    }
                }
                _ => {}
            }
            i = j;
        } else {
            let j = html[i..].find('<').map_or(html.len(), |k| i + k);
            if in_cell {
                cell.push_str(&html[i..j]);
            } else {
                out.push_str(&dec(&html[i..j]));
            }
            i = j;
        }
    }
    flush_table(&mut rows, &mut out);
    out
}

fn painter_scene(f: impl FnOnce(&mut Painter)) -> crate::ui::SScene {
    let mut p = Painter::new();
    f(&mut p);
    scene_of(&p)
}

impl AnalysisUi {
    pub fn new(rep: Replay, path: &Path, labels: BTreeMap<String, String>) -> AnalysisUi {
        let chart = race_chart(&rep, &labels);
        AnalysisUi { an: Analysis::new(rep), path: path.to_path_buf(), size: [(0.0, 0.0); 5], drag: None, labels, chart, report: 0, race_mode: 0, timer: Rc::new(slint::Timer::default()) }
    }

    fn big(&self, k: usize) -> bool {
        self.size[k].0 >= 4.0 && self.size[k].1 >= 4.0
    }
    pub fn graphs_scene(&self) -> crate::ui::SScene {
        let (w, h) = self.size[G];
        painter_scene(|p| draw_graphs(p, &self.an.selected(), &self.an.graphs, w, h))
    }
    pub fn map_scene(&self, small: bool) -> crate::ui::SScene {
        let k = if small { M1 } else { M2 };
        let (w, h) = self.size[k];
        let mv = if small { &self.an.map } else { &self.an.map_full };
        painter_scene(|p| draw_map(p, &self.an.rep, &self.an.selected(), mv, w, h))
    }
    pub fn traction_scene(&self) -> crate::ui::SScene {
        let (w, h) = self.size[TR];
        painter_scene(|p| draw_traction(p, &self.an.selected(), w, h))
    }
    pub fn race_scene(&self) -> crate::ui::SScene {
        let (w, h) = self.size[RC];
        painter_scene(|p| {
            if self.race_mode == 0 {
                draw_race_chart(p, [0.0, 0.0, w, h], self.chart.as_ref(), &self.an.rep.track_name());
            } else {
                draw_graph_mode(p, &self.an.rep, self.race_mode, w, h);
            }
        })
    }
    pub fn report_text(&self) -> String {
        let r = &self.an.rep;
        let html = match self.report {
            0 => r.race_summary(),
            1 => r.lap_chart(),
            2 => r.lap_by_lap(),
            _ => r.speed_report(),
        };
        html_to_text(&html)
    }
}

fn rows_model(a: &Analysis) -> ModelRc<SRow> {
    let sel = a.selected_rows();
    ModelRc::new(VecModel::from(
        a.rows
            .iter()
            .enumerate()
            .map(|(i, r)| {
                let k = sel.iter().position(|s| *s == i);
                SRow {
                    checked: a.checked[i],
                    hidden: a.is_hidden(i),
                    name: SharedString::from(r.name.as_str()),
                    num: SharedString::from(r.num.as_str()),
                    time: SharedString::from(r.time.as_str()),
                    tone: r.tone as i32,
                    swatch: slint::Color::from_rgb_u8(0x8a, 0xa0, 0xb2).with_alpha(1.0),
                }
                .with_swatch(k)
            })
            .collect::<Vec<_>>(),
    ))
}

trait Swatch {
    fn with_swatch(self, k: Option<usize>) -> Self;
}
impl Swatch for SRow {
    fn with_swatch(mut self, k: Option<usize>) -> SRow {
        if let Some(k) = k {
            let c = LAP_COLOURS[k % LAP_COLOURS.len()];
            let v = |i: usize| u8::from_str_radix(&c[1 + 2 * i..3 + 2 * i], 16).unwrap();
            self.swatch = slint::Color::from_rgb_u8(v(0), v(1), v(2));
        }
        self
    }
}

fn times_model(a: &Analysis) -> ModelRc<ModelRc<StandardListViewItem>> {
    let (_, rows) = a.times_table();
    ModelRc::new(VecModel::from(
        rows.into_iter()
            .map(|r| ModelRc::new(VecModel::from(r.into_iter().map(|c| StandardListViewItem::from(SharedString::from(c))).collect::<Vec<_>>())))
            .collect::<Vec<_>>(),
    ))
}

pub fn push_all(ui: &AnalysisUi, win: &Launcher) {
    let s = win.global::<AnalyseState>();
    let a = &ui.an;
    s.set_title(SharedString::from(format!("Analyse \u{2014} {}", ui.path.file_stem().map(|f| f.to_string_lossy().to_string()).unwrap_or_default())));
    s.set_heading(SharedString::from(a.heading()));
    s.set_show_ai(a.show_ai);
    s.set_show_unf(a.show_unf);
    s.set_chan_names(ModelRc::new(VecModel::from(GRAPH_CHANNELS.iter().map(|c| SharedString::from(c.1)).collect::<Vec<_>>())));
    s.set_report_names(ModelRc::new(VecModel::from(REPORT_NAMES.iter().map(|c| SharedString::from(*c)).collect::<Vec<_>>())));
    s.set_race_modes(ModelRc::new(VecModel::from(RACE_MODES.iter().map(|c| SharedString::from(*c)).collect::<Vec<_>>())));
    s.set_times(times_model(a));
    s.set_report_index(ui.report as i32);
    s.set_race_mode(ui.race_mode as i32);
    s.set_speed_mode(a.map_full.speed_diff);
    s.set_anim_on(a.anim_on);
    s.set_anim_speed(a.anim_speed as i32);
    s.set_note(SharedString::from("Not in this window: adding a second replay, the coaching summary and the track guide."));
    push_selection(ui, win);
    s.set_report_text(SharedString::from(ui.report_text()));
    push_race(ui, win);
}

pub fn push_selection(ui: &AnalysisUi, win: &Launcher) {
    let s = win.global::<AnalyseState>();
    s.set_rows(rows_model(&ui.an));
    s.set_hint(SharedString::from(ui.an.hint()));
    s.set_chan_on(ModelRc::new(VecModel::from(ui.an.graphs.enabled.clone())));
    push_graphs(ui, win);
    push_maps(ui, win);
    if ui.big(TR) {
        s.set_traction(ui.traction_scene());
    }
    push_anim(ui, win);
}
pub fn push_graphs(ui: &AnalysisUi, win: &Launcher) {
    if ui.big(G) {
        win.global::<AnalyseState>().set_graphs(ui.graphs_scene());
    }
}
pub fn push_maps(ui: &AnalysisUi, win: &Launcher) {
    let s = win.global::<AnalyseState>();
    if ui.big(M1) {
        s.set_map_small(ui.map_scene(true));
    }
    if ui.big(M2) {
        s.set_map_full(ui.map_scene(false));
    }
}
pub fn push_race(ui: &AnalysisUi, win: &Launcher) {
    if ui.big(RC) {
        win.global::<AnalyseState>().set_race(ui.race_scene());
    }
}
pub fn push_anim(ui: &AnalysisUi, win: &Launcher) {
    let s = win.global::<AnalyseState>();
    let t = ui.an.map_full.anim_t.unwrap_or(0.0);
    let len = ui.an.anim_len();
    let lab = crate::analyser::fmt_time(Some(t));
    s.set_anim_label(SharedString::from(&lab[..lab.len() - 1]));
    s.set_anim_pos(if len > 0.0 { (1000.0 * t / len) as i32 } else { 0 });
    s.set_anim_on(ui.an.anim_on);
}

fn anim_set(ui: &mut AnalysisUi, t: f64) {
    let len = ui.an.anim_len();
    ui.an.map_full.anim_t = Some(t.clamp(0.0, len));
}

pub fn open(st: &Rc<RefCell<State>>, win: &Launcher, path: &Path) -> Result<(), String> {
    let rep = Replay::load(path)?;
    let labels = st.borrow().analysis.labels.clone();
    let mut ui = AnalysisUi::new(rep, path, labels);
    if let Some(old) = st.borrow().analysis.ui.as_ref() {
        ui.size = old.size;
    }
    push_all(&ui, win);
    st.borrow_mut().analysis.ui = Some(ui);
    Ok(())
}

pub fn auto_open_on() -> bool {
    std::env::var("RACER_ANALYSE_AUTO").map_or(true, |v| v.trim() != "0")
}

pub fn show_empty(win: &Launcher, why: &str) {
    let s = win.global::<AnalyseState>();
    s.set_title(SharedString::from("Analyse"));
    s.set_heading(SharedString::from(why));
    s.set_rows(ModelRc::default());
    s.set_times(ModelRc::default());
    s.set_hint(SharedString::default());
    s.set_report_text(SharedString::default());
    s.set_note(SharedString::from("Every race you drive is recorded. Pick a recording on the Replays page and press \u{201c}Analyse\u{2026}\u{201d}, or come back to this tab after a race."));
}

pub fn shown(st: &Rc<RefCell<State>>, win: &Launcher) {
    if !auto_open_on() {
        return;
    }
    let (want, have) = {
        let s = st.borrow();
        (s.replays.as_ref().and_then(|r| r.current_jrt()), s.analysis.ui.as_ref().map(|u| u.path.clone()))
    };
    match want {
        Some(p) if have.as_ref() != Some(&p) => {
            if let Err(e) = open(st, win, &p) {
                show_empty(win, &format!("Could not read {}: {e}", p.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default()));
            }
        }
        None if have.is_none() => {
            let any = st.borrow().replays.as_ref().is_some_and(|r| !r.files.is_empty());
            show_empty(win, if any { "The recording selected on the Replays page has no analysis data (it was recorded before 2026-10-07)." } else { "No recording to analyse yet." });
        }
        _ => {}
    }
}

pub fn wire(st: &Rc<RefCell<State>>, win: &Launcher) {
    let g = win.global::<AnalyseState>();
    fn with(st: &Rc<RefCell<State>>, wk: &slint::Weak<Launcher>, f: impl FnOnce(&mut AnalysisUi, &Launcher)) {
        if let Some(w) = wk.upgrade() {
            if let Some(ui) = st.borrow_mut().analysis.ui.as_mut() {
                f(ui, &w);
            }
        }
    }
    let wk = win.as_weak();
    macro_rules! cb {
        ($on:ident, |$ui:ident, $w:ident $(, $a:ident)*| $body:block) => {{
            let (st, wk) = (st.clone(), wk.clone());
            g.$on(move |$($a),*| with(&st, &wk, |$ui, $w| $body));
        }};
    }
    cb!(on_tick, |ui, w, i, on| {
        if !ui.an.tick(i as usize, on) {
            ui.an.checked[i as usize] = false;
        }
        push_selection(ui, w);
    });
    cb!(on_filter, |ui, w, ai, unf| {
        ui.an.show_ai = ai;
        ui.an.show_unf = unf;
        ui.an.apply_filter();
        push_selection(ui, w);
    });
    cb!(on_chan, |ui, w, i, on| {
        ui.an.graphs.enabled[i as usize] = on;
        push_graphs(ui, w);
        w.global::<AnalyseState>().set_chan_on(ModelRc::new(VecModel::from(ui.an.graphs.enabled.clone())));
    });
    cb!(on_graphs_resized, |ui, w, wd, ht| {
        if ui.size[G] == (wd as f64, ht as f64) {
            return;
        }
        ui.size[G] = (wd as f64, ht as f64);
        push_graphs(ui, w);
    });
    cb!(on_graphs_pointer, |ui, w, k, x, _y, down| {
        let (x, gw) = (x as f64, ui.size[G].0);
        match k {
            1 => ui.drag = Some((x, 0.0)),
            2 => ui.drag = None,
            _ => {
                if let (Some((from, _)), true) = (ui.drag, down) {
                    ui.an.graphs.pan(from, x, gw);
                    ui.drag = Some((x, 0.0));
                }
                ui.an.graphs.hover(x, gw);
                ui.an.map.cursor_d = ui.an.graphs.cursor;
                push_maps(ui, w);
            }
        }
        push_graphs(ui, w);
    });
    cb!(on_graphs_scrolled, |ui, w, x, _y, dy| {
        let gw = ui.size[G].0;
        ui.an.graphs.wheel(x as f64, gw, dy > 0.0);
        push_graphs(ui, w);
    });
    cb!(on_graphs_reset, |ui, w| {
        ui.an.graphs.reset_window();
        push_graphs(ui, w);
    });
    cb!(on_map_small_resized, |ui, w, wd, ht| {
        if ui.size[M1] == (wd as f64, ht as f64) {
            return;
        }
        ui.size[M1] = (wd as f64, ht as f64);
        push_maps(ui, w);
    });
    cb!(on_map_full_resized, |ui, w, wd, ht| {
        if ui.size[M2] == (wd as f64, ht as f64) {
            return;
        }
        ui.size[M2] = (wd as f64, ht as f64);
        push_maps(ui, w);
    });
    for small in [true, false] {
        let (st2, wk2) = (st.clone(), wk.clone());
        let pointer = move |k: i32, x: f32, y: f32, down: bool| {
            with(&st2, &wk2, |ui, w| {
                let (x, y) = (x as f64, y as f64);
                match k {
                    1 => ui.drag = Some((x, y)),
                    2 => ui.drag = None,
                    _ => {
                        if let (Some((fx, fy)), true) = (ui.drag, down) {
                            let mv = if small { &mut ui.an.map } else { &mut ui.an.map_full };
                            mv.pan[0] += x - fx;
                            mv.pan[1] += y - fy;
                            ui.drag = Some((x, y));
                            push_maps(ui, w);
                        }
                    }
                }
            })
        };
        let (st3, wk3) = (st.clone(), wk.clone());
        let scrolled = move |_x: f32, _y: f32, dy: f32| {
            with(&st3, &wk3, |ui, w| {
                let mv = if small { &mut ui.an.map } else { &mut ui.an.map_full };
                mv.wheel(dy > 0.0);
                push_maps(ui, w);
            })
        };
        let (st4, wk4) = (st.clone(), wk.clone());
        let reset = move || {
            with(&st4, &wk4, |ui, w| {
                let mv = if small { &mut ui.an.map } else { &mut ui.an.map_full };
                mv.reset();
                push_maps(ui, w);
            })
        };
        if small {
            g.on_map_small_pointer(pointer);
            g.on_map_small_scrolled(scrolled);
            g.on_map_small_reset(reset);
        } else {
            g.on_map_full_pointer(pointer);
            g.on_map_full_scrolled(scrolled);
            g.on_map_full_reset(reset);
        }
    }
    cb!(on_traction_resized, |ui, w, wd, ht| {
        if ui.size[TR] == (wd as f64, ht as f64) {
            return;
        }
        ui.size[TR] = (wd as f64, ht as f64);
        w.global::<AnalyseState>().set_traction(ui.traction_scene());
    });
    cb!(on_race_resized, |ui, w, wd, ht| {
        if ui.size[RC] == (wd as f64, ht as f64) {
            return;
        }
        ui.size[RC] = (wd as f64, ht as f64);
        push_race(ui, w);
    });
    cb!(on_race_mode_changed, |ui, w, i| {
        ui.race_mode = i.max(0) as usize;
        push_race(ui, w);
    });
    cb!(on_report_changed, |ui, w, i| {
        ui.report = i.max(0) as usize;
        w.global::<AnalyseState>().set_report_text(SharedString::from(ui.report_text()));
    });
    cb!(on_speed_changed, |ui, w, on| {
        ui.an.map_full.speed_diff = on;
        push_maps(ui, w);
    });
    cb!(on_anim_speed_changed, |ui, _w, i| {
        ui.an.anim_speed = i.max(0) as usize;
    });
    cb!(on_anim_seek, |ui, w, v| {
        let len = ui.an.anim_len();
        anim_set(ui, v as f64 / 1000.0 * len);
        push_maps(ui, w);
        push_anim(ui, w);
    });
    {
        let (st, wk) = (st.clone(), wk.clone());
        g.on_anim_toggle(move |on| {
            let Some(w) = wk.upgrade() else { return };
            let (timer, st2, wk2) = {
                let mut s = st.borrow_mut();
                let Some(ui) = s.analysis.ui.as_mut() else { return };
                ui.an.anim_on = on;
                if on {
                    let len = ui.an.anim_len();
                    if ui.an.map_full.anim_t.is_none_or(|t| t >= len) {
                        anim_set(ui, 0.0);
                    }
                } else {
                    ui.timer.stop();
                }
                (ui.timer.clone(), st.clone(), wk.clone())
            };
            if on {
                timer.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(33), move || {
                    with(&st2, &wk2, |ui, w| {
                        let k = [1.0, 2.0, 4.0, 8.0][ui.an.anim_speed.min(3)];
                        let t = ui.an.map_full.anim_t.unwrap_or(0.0) + 0.033 * k;
                        anim_set(ui, t);
                        if t >= ui.an.anim_len() {
                            ui.an.anim_on = false;
                            ui.timer.stop();
                        }
                        push_maps(ui, w);
                        push_anim(ui, w);
                    });
                });
            }
            if let Some(ui) = st.borrow().analysis.ui.as_ref() {
                push_anim(ui, &w);
            }
        });
    }
    {
        let (st, wk) = (st.clone(), wk.clone());
        g.on_shown(move || {
            if let Some(w) = wk.upgrade() {
                shown(&st, &w);
            }
        });
    }
    {
        let wk = wk.clone();
        g.on_close(move || {
            if let Some(w) = wk.upgrade() {
                w.set_page("replays".into());
            }
        });
    }
}

pub fn engine_view(st: &State) -> (String, String, Option<engine::Summary>, String) {
    let Some(g) = st.garage.as_ref() else {
        return ("Engine curves".into(), "The garage is not available, so there is no setup to draw the engine for.".into(), None, "Lotus".into());
    };
    let car = engine::curve_name(&g.car_key);
    let gears = g.k.get("gears").map(|v| v.flist()).unwrap_or_default();
    let final_ = g.k.get("final_drive").map(|v| v.f()).unwrap_or(0.0);
    let rpm_r = g.data.param("rpm_r").f();
    let s = (!gears.is_empty() && final_ > 0.0).then(|| engine::summary(&Curves::load(), car, &gears, final_, rpm_r));
    let title = format!("Engine curves \u{2014} {car}, final drive {final_:.2}");
    let note = if g.car_key != car.to_lowercase() { format!("The curves are the Lotus's: {} has no curve of its own here.", g.car_key) } else { "Torque and power versus rpm, and the 90 % bands per gear, for the car and gears set on the Garage page.".into() };
    (title, note, s, car.to_string())
}

pub fn engine_push(st: &State, win: &Launcher) {
    let (title, note, s, car) = engine_view(st);
    let e = win.global::<EngineState>();
    e.set_title(SharedString::from(title));
    e.set_note(SharedString::from(note));
    let (w, h) = st.analysis.engine_wh;
    if w >= 4.0 && h >= 4.0 {
        e.set_scene(painter_scene(|p| engine::draw(p, &car, s.as_ref(), w, h)));
    }
}

pub fn wire_engine(st: &Rc<RefCell<State>>, win: &Launcher) {
    let (st2, wk) = (st.clone(), win.as_weak());
    win.global::<EngineState>().on_resized(move |w, h| {
        if st2.borrow().analysis.engine_wh == (w as f64, h as f64) {
            return;
        }
        st2.borrow_mut().analysis.engine_wh = (w as f64, h as f64);
        if let Some(win) = wk.upgrade() {
            engine_push(&st2.borrow(), &win);
        }
    });
    let (st2, wk) = (st.clone(), win.as_weak());
    win.global::<EngineState>().on_shown(move || {
        if let Some(win) = wk.upgrade() {
            engine_push(&st2.borrow(), &win);
        }
    });
}
