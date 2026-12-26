// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::analog::*;
use crate::pointpad::WindowGrid;
use crate::{AnalogButton, AnalogRow, AnalogTableWindow, CornerMark, CorrectionView, FbPlace, FbRow, FileBrowserData, PadRing};
use iq_common::files::{Event as FbEvent, FileBrowser, Mode as FbMode, Outcome};
use iq_llm::PictureSetting;
use iq_pad::dev::PadEvent;
use iq_vision::calib::{Calibration, Surface};
use iq_vision::{Camera, Rgb};
use slint::{ComponentHandle, Image, Model, ModelRc, Rgb8Pixel, SharedPixelBuffer, VecModel};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Camera = 0,
    Calibrate = 1,
    PictureReading = 2,
    Corrections = 3,
    StickerSheet = 4,
    Game = 5,
}

pub const GAME_PREFIX: &str = "game:";

impl Page {
    pub const ALL: [Page; 5] = [Page::Camera, Page::Calibrate, Page::PictureReading, Page::Corrections, Page::StickerSheet];
    fn tab(self) -> ButtonSpec {
        let (id, text) = match self {
            Page::Camera => ("tab:camera", "Ca&mera"),
            Page::Calibrate => ("tab:calibrate", "Ca&librate"),
            Page::PictureReading => ("tab:reading", "&Picture reading"),
            Page::Corrections => ("tab:corrections", "Correc&tions"),
            Page::StickerSheet => ("tab:sheet", "Stic&ker sheet"),
            Page::Game => ("tab:game", "&Game"),
        };
        ButtonSpec::new(id, text)
    }
}

struct GamePageSpec {
    tab: String,
    title: String,
    text: String,
    buttons: Vec<ButtonSpec>,
}

fn prefixed(v: &[ButtonSpec]) -> Vec<ButtonSpec> {
    v.iter().map(|b| ButtonSpec { id: format!("{GAME_PREFIX}{}", b.id), ..b.clone() }).collect()
}

pub struct AnalogTableOptions {
    pub game_folder: Option<PathBuf>,
    pub home: Option<PathBuf>,
    pub surface: Surface,
    pub width_mm: f64,
    pub height_mm: f64,
    pub camera_height_mm: f64,
    pub devices: Vec<PathBuf>,
    pub proc_root: PathBuf,
    pub tracker_home: Option<PathBuf>,
    pub calibration_path: Option<PathBuf>,
    pub pictures_path: Option<PathBuf>,
    pub pages: Vec<Page>,
}

impl AnalogTableOptions {
    pub fn for_this_pc(surface: Surface, width_mm: f64, height_mm: f64, game_folder: Option<PathBuf>) -> AnalogTableOptions {
        let env = |k: &str| std::env::var(k).ok();
        AnalogTableOptions {
            game_folder,
            home: iq_common::files::home_dir(),
            surface,
            width_mm,
            height_mm,
            camera_height_mm: 700.0,
            devices: iq_vision::v4l2::list_devices(),
            proc_root: PathBuf::from("/proc"),
            tracker_home: iq_vision::ownership::default_head_tracker_home(),
            calibration_path: iq_vision::calib::path_with(&env),
            pictures_path: PictureSetting::path_with(&env),
            pages: Page::ALL.to_vec(),
        }
    }
}

struct State {
    opts: AnalogTableOptions,
    page: Page,
    setup: SetupModel,
    calib: CalibModel,
    reading: ReadingModel,
    rows: Vec<CorrectionRow>,
    browser: Option<FileBrowser>,
    sheet_msg: (String, bool),
    opener: Opener,
    grid: WindowGrid,
    accepted: Option<Calibration>,
    on_change: Option<Box<dyn FnMut(usize)>>,
    on_close: Option<Box<dyn FnMut()>>,
    on_start: Option<Box<dyn FnMut()>>,
    on_accept: Option<Box<dyn FnMut(&Calibration)>>,
    on_game: Option<Box<dyn FnMut(&str)>>,
    size_key: Option<Box<dyn FnMut(&str, bool, bool) -> bool>>,
    game_buttons: Vec<(Page, Vec<ButtonSpec>)>,
    game_page: Option<GamePageSpec>,
    game_picture: bool,
    counted: Option<Instant>,
}

pub struct AnalogTable {
    pub win: AnalogTableWindow,
    st: Rc<RefCell<State>>,
}

fn button(b: &ButtonSpec) -> AnalogButton {
    let (pre, mn, post) = iq_common::palette::mnemonic_parts(&b.text);
    AnalogButton { id: b.id.clone().into(), label: b.label().into(), pre: pre.into(), mn: mn.into(), post: post.into(), enabled: b.enabled, primary: b.primary }
}

fn buttons(v: &[ButtonSpec]) -> Vec<AnalogButton> {
    v.iter().map(button).collect()
}

fn kept<T: Clone + PartialEq + 'static>(cur: ModelRc<T>, new: Vec<T>) -> Option<ModelRc<T>> {
    let Some(vm) = cur.as_any().downcast_ref::<VecModel<T>>() else { return Some(ModelRc::new(VecModel::from(new))) };
    let n = new.len();
    for (i, r) in new.into_iter().enumerate() {
        if i < vm.row_count() {
            if vm.row_data(i).as_ref() != Some(&r) {
                vm.set_row_data(i, r);
            }
        } else {
            vm.push(r);
        }
    }
    while vm.row_count() > n {
        vm.remove(vm.row_count() - 1);
    }
    None
}

macro_rules! keep {
    ($w:expr, $get:ident, $set:ident, $rows:expr) => {{
        let rows = $rows;
        if let Some(m) = kept($w.$get(), rows) {
            $w.$set(m);
        }
    }};
}

fn image_of(rgb: &Rgb) -> Image {
    Image::from_rgb8(SharedPixelBuffer::<Rgb8Pixel>::clone_from_slice(&rgb.data, rgb.width as u32, rgb.height as u32))
}

impl State {
    fn tabs(&self) -> Vec<ButtonSpec> {
        self.opts
            .pages
            .iter()
            .map(|p| {
                let t = p.tab().primary(*p == self.page);
                match (p, &self.game_page) {
                    (Page::Game, Some(g)) => ButtonSpec::new(&t.id, &g.tab).primary(t.primary),
                    _ => t,
                }
            })
            .collect()
    }
    fn setup_buttons(&self) -> Vec<ButtonSpec> {
        self.setup_buttons_when(self.setup.status.state == iq_vision::status::CameraState::Paused)
    }
    fn setup_buttons_when(&self, paused: bool) -> Vec<ButtonSpec> {
        vec![
            ButtonSpec::new("look", "Look &again"),
            ButtonSpec::new("pause", if paused { "Go &on" } else { "Pa&use" }).enabled(self.setup.has_camera()),
            ButtonSpec::new("to-calibrate", "&Next: calibrate").primary(true),
            ButtonSpec::new("close", "Close (&X)"),
        ]
    }
    fn nudges(&self) -> Vec<ButtonSpec> {
        let any = !self.calib.corners.is_empty();
        vec![
            ButtonSpec::new("left", "←").enabled(any),
            ButtonSpec::new("right", "→").enabled(any),
            ButtonSpec::new("up", "↑").enabled(any),
            ButtonSpec::new("down", "↓").enabled(any),
        ]
    }
    fn calib_buttons(&self) -> Vec<ButtonSpec> {
        let n = self.calib.corners.len();
        vec![
            ButtonSpec::new("undo", "&Undo last corner").enabled(n > 0),
            ButtonSpec::new("clear", "Res&et").enabled(n > 0),
            ButtonSpec::new("turn", "Tur&n table").enabled(n == 4),
            ButtonSpec::new("load", "Loa&d saved").enabled(self.opts.calibration_path.is_some()),
            ButtonSpec::new("accept", "&Accept").enabled(self.calib.calibration().is_some()).primary(true),
        ]
    }
    fn reading_buttons(&self) -> Vec<ButtonSpec> {
        vec![ButtonSpec::new("close", "Close (&X)")]
    }
    fn corr_buttons(&self) -> Vec<ButtonSpec> {
        vec![ButtonSpec::new("start", "&Start with the camera").enabled(self.accepted.is_some()).primary(true), ButtonSpec::new("close", "Close (&X)")]
    }
    fn sheet_buttons(&self) -> Vec<ButtonSpec> {
        vec![ButtonSpec::new("sheet", "&Write the sheet...").primary(true), ButtonSpec::new("close", "Close (&X)")]
    }
    fn game_buttons_on(&self, page: Page) -> Vec<ButtonSpec> {
        self.game_buttons.iter().find(|(p, _)| *p == page).map(|(_, v)| prefixed(v)).unwrap_or_default()
    }
    fn shared_on(&self, page: Page) -> Vec<ButtonSpec> {
        let mut v = self.tabs();
        v.extend(match page {
            Page::Camera => [self.setup_buttons_when(false), self.setup_buttons_when(true)].concat(),
            _ => self.shared_page_buttons(page),
        });
        v
    }
    fn shared_page_buttons(&self, page: Page) -> Vec<ButtonSpec> {
        match page {
            Page::Camera => self.setup_buttons(),
            Page::Calibrate => [self.nudges(), self.calib_buttons()].concat(),
            Page::PictureReading => {
                let mut v: Vec<ButtonSpec> =
                    reading_choices().iter().enumerate().map(|(i, (_, text, _))| ButtonSpec::new(&format!("choose:{i}"), text)).collect();
                v.extend(self.reading_buttons());
                v
            }
            Page::Corrections => self.corr_buttons(),
            Page::StickerSheet => self.sheet_buttons(),
            Page::Game => self.game_page.as_ref().map(|g| prefixed(&g.buttons)).unwrap_or_default(),
        }
    }
    fn page_buttons(&self) -> Vec<ButtonSpec> {
        let mut v = self.tabs();
        v.extend(self.shared_page_buttons(self.page));
        v.extend(self.game_buttons_on(self.page));
        v
    }
    fn count_lines(&mut self, retry: bool) -> bool {
        if !self.calib.wants_count() {
            return false;
        }
        let fresh = self.calib.counted_at != self.calib.corners;
        if !fresh && !(retry && self.counted.is_none_or(|t| t.elapsed() >= Duration::from_secs(1))) {
            return false;
        }
        let Some(rgb) = self.setup.last.as_ref().filter(|r| (r.width, r.height) == self.calib.picture) else { return false };
        let c = &self.calib.corners;
        let got = iq_vision::gridcount::count_lines(&rgb.to_gray(), &[c[0], c[1], c[2], c[3]]);
        let before = self.calib.lines();
        self.calib.take_count(got);
        self.counted = Some(Instant::now());
        self.calib.lines() != before
    }

    fn sync_picture_size(&mut self) {
        if let Some(r) = &self.setup.last {
            self.calib.picture = (r.width, r.height);
        }
        if let Some(s) = self.setup.camera_source() {
            self.calib.camera = s;
        }
    }
}

fn check_letters(taken: &[ButtonSpec], added: &[ButtonSpec]) -> Result<(), String> {
    let mut seen: Vec<(char, String)> = taken.iter().filter_map(|b| b.letter().map(|c| (c, b.label()))).collect();
    for b in added {
        let Some(c) = b.letter() else { continue };
        if let Some((_, other)) = seen.iter().find(|(l, _)| *l == c) {
            return Err(format!("Alt+{} of \"{}\" is taken by \"{}\"", c.to_ascii_uppercase(), b.label(), other));
        }
        seen.push((c, b.label()));
    }
    Ok(())
}

impl AnalogTable {
    pub fn new(opts: AnalogTableOptions, opener: Opener) -> Result<AnalogTable, slint::PlatformError> {
        let win = AnalogTableWindow::new()?;
        let cameras = find_cameras(&opts.devices, &opts.proc_root, opts.tracker_home.as_deref());
        let mut calib = CalibModel::new(opts.surface.clone(), opts.width_mm, opts.height_mm, opts.camera_height_mm);
        let reading = ReadingModel::load(opts.pictures_path.clone());
        let page = opts.pages.first().copied().unwrap_or(Page::Camera);
        let st = State {
            opts,
            page,
            setup: SetupModel::new(cameras),
            calib,
            reading,
            rows: Vec::new(),
            browser: None,
            sheet_msg: (String::new(), false),
            opener,
            grid: WindowGrid::new(),
            accepted: None,
            on_change: None,
            on_close: None,
            on_start: None,
            on_accept: None,
            on_game: None,
            size_key: None,
            game_buttons: Vec::new(),
            game_page: None,
            game_picture: false,
            counted: None,
        };
        let t = AnalogTable { win, st: Rc::new(RefCell::new(st)) };
        t.wire();
        t.refresh();
        Ok(t)
    }

    fn wire(&self) {
        let w = self.win.as_weak();
        let st = self.st.clone();
        macro_rules! with {
            ($body:expr) => {{
                let (w, st) = (w.clone(), st.clone());
                move |a| {
                    if let Some(win) = w.upgrade() {
                        let t = AnalogTable { win, st: st.clone() };
                        #[allow(clippy::redundant_closure_call)]
                        let _ = ($body)(&t, a);
                    }
                }
            }};
        }
        self.win.on_pressed(with!(|t: &AnalogTable, id: slint::SharedString| t.press(&id)));
        self.win.on_pick(with!(|t: &AnalogTable, i: i32| t.pick(i.max(0) as usize)));
        self.win.on_choose(with!(|t: &AnalogTable, i: i32| t.choose(i.max(0) as usize)));
        self.win.on_change(with!(|t: &AnalogTable, i: i32| t.change(i.max(0) as usize)));
        {
            let (w, st) = (w.clone(), st.clone());
            self.win.on_mark(move |x, y| {
                if let Some(win) = w.upgrade() {
                    AnalogTable { win, st: st.clone() }.mark(x as f64, y as f64);
                }
            });
        }
        {
            let (w, st) = (w.clone(), st.clone());
            self.win.on_key(move |text, ctrl, alt| {
                w.upgrade().is_some_and(|win| AnalogTable { win, st: st.clone() }.key(&text, ctrl, alt))
            });
        }
        {
            let st = st.clone();
            self.win.on_size_key(move |text, ctrl, alt| {
                let f = st.borrow_mut().size_key.take();
                let Some(mut f) = f else { return false };
                let used = f(&text, ctrl, alt);
                st.borrow_mut().size_key.get_or_insert(f);
                used
            });
        }
        {
            let (w, st) = (w.clone(), st.clone());
            self.win.on_fb(move |ev, i, text| {
                if let Some(win) = w.upgrade() {
                    AnalogTable { win, st: st.clone() }.browser_event(&ev, i, &text);
                }
            });
        }
    }

    pub fn refresh(&self) {
        let st = self.st.borrow();
        let w = &self.win;
        w.set_page(st.page as i32);
        keep!(w, get_tabs, set_tabs, buttons(&st.tabs()));
        let rows: Vec<AnalogRow> = st
            .setup
            .cameras
            .iter()
            .enumerate()
            .map(|(i, c)| AnalogRow {
                label: c.label(i).into(),
                pre: Default::default(),
                mn: Default::default(),
                post: Default::default(),
                note: c.note().into(),
                chosen: st.setup.selected == Some(i),
                enabled: true,
            })
            .collect();
        keep!(w, get_cameras, set_cameras, rows);
        match &st.setup.last {
            Some(r) => {
                w.set_preview(image_of(r));
                w.set_has_preview(true);
                w.set_pic_w(r.width as i32);
                w.set_pic_h(r.height as i32);
            }
            None => {
                w.set_preview(Image::default());
                w.set_has_preview(false);
                w.set_pic_w(st.calib.picture.0 as i32);
                w.set_pic_h(st.calib.picture.1 as i32);
            }
        }
        w.set_status_line(st.setup.status_line().into());
        w.set_light_line(st.setup.light_line().into());
        w.set_setup_message(st.setup.message.clone().into());
        keep!(w, get_setup_buttons, set_setup_buttons, buttons(&st.setup_buttons()));
        let (pw, ph) = (st.calib.picture.0.max(1) as f64, st.calib.picture.1.max(1) as f64);
        let marks: Vec<CornerMark> = st
            .calib
            .corners
            .iter()
            .enumerate()
            .map(|(i, p)| CornerMark { fx: (p.x / pw) as f32, fy: (p.y / ph) as f32, label: format!("{}", i + 1).into() })
            .collect();
        keep!(w, get_corners, set_corners, marks);
        w.set_outline(st.calib.outline().into());
        w.set_instruction(st.calib.instruction().into());
        w.set_calib_warning(st.setup.calib_warning().into());
        w.set_grid(st.calib.calibration().map(grid_path).unwrap_or_default().into());
        w.set_game_picture(st.game_picture && st.setup.last.is_some());
        w.set_game_grid(st.accepted.as_ref().or(st.calib.calibration()).map(grid_path).unwrap_or_default().into());
        w.set_size_line(st.calib.size_line().into());
        let (line, kind) = st.calib.result_line();
        w.set_calib_result(line.into());
        w.set_calib_kind(kind);
        keep!(w, get_nudges, set_nudges, buttons(&st.nudges()));
        keep!(w, get_calib_buttons, set_calib_buttons, buttons(&st.calib_buttons()));
        let choices: Vec<AnalogRow> = reading_choices()
            .iter()
            .map(|(r, text, note)| {
                let (pre, mn, post) = iq_common::palette::mnemonic_parts(text);
                AnalogRow {
                    label: format!("{pre}{mn}{post}").into(),
                    pre: pre.into(),
                    mn: mn.into(),
                    post: post.into(),
                    note: (*note).into(),
                    chosen: st.reading.setting.reading == *r,
                    enabled: true,
                }
            })
            .collect();
        keep!(w, get_choices, set_choices, choices);
        w.set_explanation(READING_EXPLANATION.into());
        w.set_reading_note(NOTHING_STORED.into());
        w.set_reading_message(st.reading.message.clone().into());
        keep!(w, get_reading_buttons, set_reading_buttons, buttons(&st.reading_buttons()));
        let rows: Vec<CorrectionView> =
            st.rows.iter().map(|r| CorrectionView { what: r.what.clone().into(), read: r.read.clone().into(), unsure: r.unsure }).collect();
        keep!(w, get_corr_rows, set_corr_rows, rows);
        keep!(w, get_corr_buttons, set_corr_buttons, buttons(&st.corr_buttons()));
        w.set_sheet_explanation(SHEET_EXPLANATION.into());
        let start = sheet_start_folder(st.opts.game_folder.as_deref(), st.opts.home.as_deref());
        w.set_sheet_folder(format!("The sheet is saved as a PDF and a picture. The folder chooser starts in {}", start.display()).into());
        w.set_sheet_message(st.sheet_msg.0.clone().into());
        w.set_sheet_bad(st.sheet_msg.1);
        keep!(w, get_sheet_buttons, set_sheet_buttons, buttons(&st.sheet_buttons()));
        if let Some(g) = &st.game_page {
            w.set_game_title(g.title.clone().into());
            w.set_game_text(g.text.clone().into());
            keep!(w, get_game_page_buttons, set_game_page_buttons, buttons(&prefixed(&g.buttons)));
        }
        keep!(w, get_game_buttons, set_game_buttons, buttons(&st.game_buttons_on(st.page)));
        match &st.browser {
            Some(b) => {
                w.set_browser(crate::file_browser_data!(b, FileBrowserData, FbRow, FbPlace));
                w.set_browser_open(true);
            }
            None => w.set_browser_open(false),
        }
        let rings: Vec<PadRing> = st
            .grid
            .rings(&self.win, None)
            .into_iter()
            .map(|r| PadRing { x: r.x, y: r.y, w: r.w, h: r.h, colour: r.colour, label: r.label, kind: r.kind })
            .collect();
        keep!(w, get_pad_rings, set_pad_rings, rings);
        w.set_pad_hint(if st.grid.open() { st.grid.hint(&self.win, None).into() } else { Default::default() });
    }

    pub fn page(&self) -> Page {
        self.st.borrow().page
    }

    pub fn show_page(&self, p: Page) {
        self.st.borrow_mut().page = p;
        self.refresh();
    }

    pub fn press(&self, id: &str) {
        let mut close = false;
        let mut start = false;
        let mut accepted = None;
        let mut game = None;
        {
            let mut st = self.st.borrow_mut();
            let step = st.calib.step();
            match id {
                "tab:camera" => st.page = Page::Camera,
                "tab:calibrate" | "to-calibrate" => {
                    st.sync_picture_size();
                    st.page = Page::Calibrate;
                }
                "tab:reading" => st.page = Page::PictureReading,
                "tab:corrections" => st.page = Page::Corrections,
                "tab:sheet" => st.page = Page::StickerSheet,
                "tab:game" if st.game_page.is_some() => st.page = Page::Game,
                g if g.starts_with(GAME_PREFIX) => game = Some(g[GAME_PREFIX.len()..].to_string()),
                "look" => {
                    let devices = st.opts.devices.clone();
                    st.setup.cameras = find_cameras(&devices, &st.opts.proc_root, st.opts.tracker_home.as_deref());
                    st.setup.message.clear();
                }
                "pause" => {
                    let paused = st.setup.status.state == iq_vision::status::CameraState::Paused;
                    st.setup.set_paused(!paused);
                }
                "left" => {
                    st.calib.nudge(-step, 0.0);
                }
                "right" => {
                    st.calib.nudge(step, 0.0);
                }
                "up" => {
                    st.calib.nudge(0.0, -step);
                }
                "down" => {
                    st.calib.nudge(0.0, step);
                }
                "undo" => st.calib.undo(),
                "clear" => st.calib.clear(),
                "turn" => st.calib.turn(),
                "load" => {
                    if let Some(p) = st.opts.calibration_path.clone() {
                        let _ = st.calib.load(&p);
                    }
                }
                "accept" if st.count_lines(true) => {
                    let n = st.calib.lines().unwrap_or(0);
                    st.calib.note = format!("The camera now counts {n} lines each way: check the blue lines, then press Accept again.");
                }
                "accept" => {
                    let path = st.opts.calibration_path.clone();
                    let ok = match path {
                        Some(p) => st.calib.save(&p).is_ok(),
                        None => st.calib.calibration().is_some(),
                    };
                    if ok {
                        st.accepted = st.calib.calibration().cloned();
                        st.setup.set_calibrated(true);
                        accepted = st.accepted.clone();
                    }
                }
                "sheet" => {
                    let start = sheet_start_folder(st.opts.game_folder.as_deref(), st.opts.home.as_deref()).join(format!("{SHEET_NAME}.pdf"));
                    let places = iq_common::files::places(st.opts.home.as_deref(), st.opts.game_folder.as_deref().map(|g| ("Game folder", g)), &[]);
                    st.browser = Some(FileBrowser::new(FbMode::Save, "Save the sticker sheet", &start, &["pdf"], places));
                }
                "start" => start = st.accepted.is_some(),
                c if c.starts_with("choose:") => {
                    if let Some((r, _, _)) = c[7..].parse::<usize>().ok().and_then(|i| reading_choices().get(i).copied()) {
                        let _ = st.reading.choose(r);
                    }
                }
                "close" => close = true,
                _ => {}
            }
            if id != "accept" {
                st.count_lines(true);
            }
        }
        self.refresh();
        if let Some(cal) = accepted {
            self.call(|s| &mut s.on_accept, |f| f(&cal));
        }
        if let Some(id) = game {
            self.call(|s| &mut s.on_game, |f| f(&id));
        }
        if close {
            self.call(|s| &mut s.on_close, |f| f());
        }
        if start {
            self.call(|s| &mut s.on_start, |f| f());
        }
    }

    fn call<F: ?Sized>(&self, slot: impl Fn(&mut State) -> &mut Option<Box<F>>, run: impl FnOnce(&mut Box<F>)) {
        let f = slot(&mut self.st.borrow_mut()).take();
        if let Some(mut f) = f {
            run(&mut f);
            slot(&mut self.st.borrow_mut()).get_or_insert(f);
        }
    }

    pub fn pick(&self, i: usize) -> Result<(), String> {
        let r = {
            let mut guard = self.st.borrow_mut();
            let st = &mut *guard;
            let r = st.setup.select(i, &mut st.opener);
            if r.is_ok() {
                st.setup.tick();
                st.sync_picture_size();
            }
            r
        };
        self.refresh();
        r
    }

    pub fn mark(&self, fx: f64, fy: f64) {
        {
            let mut st = self.st.borrow_mut();
            st.calib.mark(fx, fy);
            st.count_lines(true);
        }
        self.refresh();
    }

    pub fn choose(&self, i: usize) {
        if let Some((r, _, _)) = reading_choices().get(i) {
            let _ = self.st.borrow_mut().reading.choose(*r);
        }
        self.refresh();
    }

    fn change(&self, i: usize) {
        self.call(|s| &mut s.on_change, |f| f(i));
    }

    pub fn key(&self, text: &str, ctrl: bool, alt: bool) -> bool {
        if ctrl {
            return false;
        }
        let (page, browser) = {
            let st = self.st.borrow();
            (st.page, st.browser.is_some())
        };
        if browser {
            return false;
        }
        if alt {
            let id = button_for_letter(&self.st.borrow().page_buttons(), text);
            if let Some(id) = id {
                self.press(&id);
                return true;
            }
            return false;
        }
        let arrow = |k: slint::platform::Key| text.chars().next() == Some(char::from(k)) && text.chars().count() == 1;
        use slint::platform::Key as K;
        if page == Page::Calibrate {
            for (k, id) in [(K::LeftArrow, "left"), (K::RightArrow, "right"), (K::UpArrow, "up"), (K::DownArrow, "down")] {
                if arrow(k) {
                    self.press(id);
                    return true;
                }
            }
        }
        if arrow(K::Escape) {
            self.press("close");
            return true;
        }
        false
    }

    fn browser_event(&self, ev: &str, i: i32, text: &str) {
        let out = {
            let mut st = self.st.borrow_mut();
            let Some(b) = st.browser.as_mut() else { return };
            let e = match ev {
                "select" | "open" | "place" => crate::filebrowser::event_for(ev, i),
                "up" => FbEvent::Up,
                "navigate" => FbEvent::Navigate(i),
                "activate" => FbEvent::Activate,
                "choose" => FbEvent::Accept,
                "name" => FbEvent::NameEdited(text.to_string()),
                "yes" => FbEvent::ConfirmYes,
                "no" => FbEvent::ConfirmNo,
                _ => {
                    st.browser = None;
                    drop(st);
                    self.refresh();
                    return;
                }
            };
            b.handle(e)
        };
        if let Outcome::Chosen(p) = out {
            self.write_sheet(&p);
        }
        self.refresh();
    }

    pub fn write_sheet(&self, base: &Path) {
        let mut st = self.st.borrow_mut();
        st.browser = None;
        st.sheet_msg = match write_sticker_sheet(base) {
            Ok((pdf, png)) => (sheet_written_line(&pdf, &png), false),
            Err(e) => (e, true),
        };
        drop(st);
        self.refresh();
    }

    pub fn browser_open(&self) -> bool {
        self.st.borrow().browser.is_some()
    }

    pub fn browser(&self, ev: &str, i: i32, text: &str) {
        self.browser_event(ev, i, text);
    }

    pub fn tick(&self) -> bool {
        let got = {
            let mut st = self.st.borrow_mut();
            let got = st.setup.tick();
            if got && st.page == Page::Calibrate {
                st.count_lines(true);
            }
            got
        };
        let grid = self.st.borrow_mut().grid.tick(&self.win, None, Instant::now());
        if got || grid {
            self.refresh();
        }
        got
    }

    pub fn start_timer(&self) -> slint::Timer {
        let t = slint::Timer::default();
        let (w, st) = (self.win.as_weak(), self.st.clone());
        t.start(slint::TimerMode::Repeated, Duration::from_millis(140), move || {
            if let Some(win) = w.upgrade() {
                AnalogTable { win, st: st.clone() }.tick();
            }
        });
        t
    }

    pub fn pad(&self, e: &PadEvent, colour: u32) -> bool {
        let mut grid = std::mem::take(&mut self.st.borrow_mut().grid);
        let took = grid.feed(&self.win, None, e, colour, Instant::now());
        self.st.borrow_mut().grid = grid;
        self.refresh();
        took
    }

    pub fn set_corrections(&self, title: &str, rows: Vec<CorrectionRow>) {
        self.win.set_corr_title(title.into());
        self.st.borrow_mut().rows = rows;
        self.refresh();
    }

    pub fn set_row(&self, i: usize, row: CorrectionRow) {
        if let Some(r) = self.st.borrow_mut().rows.get_mut(i) {
            *r = row;
        }
        self.refresh();
    }

    pub fn rows(&self) -> Vec<CorrectionRow> {
        self.st.borrow().rows.clone()
    }

    pub fn on_change(&self, f: impl FnMut(usize) + 'static) {
        self.st.borrow_mut().on_change = Some(Box::new(f));
    }

    pub fn on_close(&self, f: impl FnMut() + 'static) {
        self.st.borrow_mut().on_close = Some(Box::new(f));
    }

    pub fn on_start(&self, f: impl FnMut() + 'static) {
        self.st.borrow_mut().on_start = Some(Box::new(f));
    }

    pub fn on_accept(&self, f: impl FnMut(&Calibration) + 'static) {
        self.st.borrow_mut().on_accept = Some(Box::new(f));
    }

    pub fn on_game_button(&self, f: impl FnMut(&str) + 'static) {
        self.st.borrow_mut().on_game = Some(Box::new(f));
    }

    pub fn set_game_buttons(&self, page: Page, buttons: Vec<ButtonSpec>) -> Result<(), String> {
        {
            let mut st = self.st.borrow_mut();
            check_letters(&st.shared_on(page), &buttons)?;
            st.game_buttons.retain(|(p, _)| *p != page);
            if !buttons.is_empty() {
                st.game_buttons.push((page, buttons));
            }
        }
        self.refresh();
        Ok(())
    }

    pub fn set_game_page(&self, tab: &str, title: &str, text: &str, buttons: Vec<ButtonSpec>) -> Result<(), String> {
        {
            let mut st = self.st.borrow_mut();
            let tab_button = ButtonSpec::new("tab:game", tab);
            let mut pages = st.opts.pages.clone();
            pages.retain(|p| *p != Page::Game);
            for p in pages {
                let mut taken: Vec<ButtonSpec> = st.shared_on(p).into_iter().filter(|b| b.id != "tab:game").collect();
                taken.extend(st.game_buttons_on(p));
                check_letters(&taken, std::slice::from_ref(&tab_button))?;
            }
            let mut tabs: Vec<ButtonSpec> = st.tabs().into_iter().filter(|b| b.id != "tab:game").collect();
            tabs.push(tab_button);
            check_letters(&tabs, &buttons)?;
            st.game_page = Some(GamePageSpec { tab: tab.into(), title: title.into(), text: text.into(), buttons });
            if !st.opts.pages.contains(&Page::Game) {
                st.opts.pages.push(Page::Game);
            }
        }
        self.refresh();
        Ok(())
    }

    pub fn on_size_key(&self, f: impl FnMut(&str, bool, bool) -> bool + 'static) {
        self.st.borrow_mut().size_key = Some(Box::new(f));
    }

    pub fn set_game_picture(&self, on: bool) {
        self.st.borrow_mut().game_picture = on;
        self.refresh();
    }

    pub fn set_calib_note(&self, text: &str) {
        self.st.borrow_mut().calib.note = text.into();
        self.refresh();
    }

    pub fn calib_warning(&self) -> String {
        self.st.borrow().setup.calib_warning()
    }

    pub fn choose_lines(&self, n: usize) {
        self.st.borrow_mut().calib.choose_lines(n.clamp(2, 19) as u8);
        self.refresh();
    }

    pub fn count_again(&self) {
        {
            let mut st = self.st.borrow_mut();
            st.calib.count_again();
            st.counted = None;
            st.count_lines(true);
        }
        self.refresh();
    }

    pub fn lines(&self) -> Option<usize> {
        self.st.borrow().calib.lines().map(usize::from)
    }

    pub fn line_count(&self) -> Option<iq_vision::gridcount::LineCount> {
        let st = self.st.borrow();
        st.calib.counted.clone().filter(|_| st.calib.counted_at == st.calib.corners)
    }

    pub fn count_line(&self) -> String {
        self.st.borrow().calib.count_line()
    }

    pub fn calibration(&self) -> Option<Calibration> {
        self.st.borrow().accepted.clone()
    }

    pub fn take_camera(&self) -> Option<Box<dyn Camera>> {
        let c = self.st.borrow_mut().setup.take_camera();
        self.refresh();
        c
    }

    pub fn status_line(&self) -> String {
        self.st.borrow().setup.status_line()
    }
    pub fn setup_message(&self) -> String {
        self.st.borrow().setup.message.clone()
    }
    pub fn calib_result(&self) -> (String, i32) {
        self.st.borrow().calib.result_line()
    }
    pub fn corners(&self) -> Vec<iq_vision::Pt> {
        self.st.borrow().calib.corners.clone()
    }
    pub fn reading(&self) -> iq_llm::PictureReading {
        self.st.borrow().reading.setting.reading
    }
    pub fn sheet_message(&self) -> (String, bool) {
        self.st.borrow().sheet_msg.clone()
    }
    pub fn page_buttons(&self) -> Vec<ButtonSpec> {
        self.st.borrow().page_buttons()
    }
}
