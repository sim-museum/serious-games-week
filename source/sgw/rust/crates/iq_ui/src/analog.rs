// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_llm::{PictureReading, PictureSetting};
use iq_vision::calib::{self, CalibError, Calibration, Surface};
use iq_vision::gridcount::LineCount;
use iq_vision::ownership::{self, Ownership, HEAD_TRACKER_MESSAGE};
use iq_vision::status::{light_hint, CameraState, CameraStatus, LightHint, Steadiness};
use iq_vision::{Camera, CameraError, Pt, Rgb};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub struct ButtonSpec {
    pub id: String,
    pub text: String,
    pub enabled: bool,
    pub primary: bool,
}

impl ButtonSpec {
    pub fn new(id: &str, text: &str) -> ButtonSpec {
        ButtonSpec { id: id.into(), text: text.into(), enabled: true, primary: false }
    }
    pub fn enabled(mut self, on: bool) -> ButtonSpec {
        self.enabled = on;
        self
    }
    pub fn primary(mut self, on: bool) -> ButtonSpec {
        self.primary = on;
        self
    }
    pub fn label(&self) -> String {
        let (a, b, c) = iq_common::palette::mnemonic_parts(&self.text);
        format!("{a}{b}{c}")
    }
    pub fn letter(&self) -> Option<char> {
        let (_, b, _) = iq_common::palette::mnemonic_parts(&self.text);
        b.chars().next().map(|c| c.to_ascii_lowercase())
    }
}

pub fn button_for_letter<'a>(buttons: impl IntoIterator<Item = &'a ButtonSpec>, text: &str) -> Option<String> {
    let mut it = text.chars();
    let c = it.next()?.to_ascii_lowercase();
    if it.next().is_some() {
        return None;
    }
    buttons.into_iter().find(|b| b.enabled && b.letter() == Some(c)).map(|b| b.id.clone())
}

pub const SETUP_GUIDE: &str = "Before you calibrate: put the camera 60 to 70 cm above the middle of the table, looking straight down. \
Turn the zoom until the board or the playing area just fills the picture, then the focus until the lines and the card \
corners are sharp. Then leave zoom and focus alone (a strip of tape on each ring helps): every change means calibrating again.";

#[derive(Clone, Debug, PartialEq)]
pub struct CameraChoice {
    pub device: PathBuf,
    pub owner: Ownership,
}

impl CameraChoice {
    pub fn label(&self, i: usize) -> String {
        let short = iq_vision::capture::short_name(&self.device);
        if short.is_empty() {
            format!("Camera {}", i + 1)
        } else {
            format!("Camera {} ({short})", i + 1)
        }
    }
    pub fn note(&self) -> String {
        match &self.owner {
            Ownership::Free => String::new(),
            Ownership::HeadTracker => "In use by the head tracker".into(),
            Ownership::OtherProgram { name, .. } => format!("In use by another program ({name})"),
        }
    }
}

pub fn find_cameras(devices: &[PathBuf], proc_root: &Path, tracker_home: Option<&Path>) -> Vec<CameraChoice> {
    devices.iter().map(|d| CameraChoice { device: d.clone(), owner: ownership::check(d, proc_root, tracker_home) }).collect()
}

pub type Opener = Box<dyn FnMut(&Path) -> Result<Box<dyn Camera>, CameraError>>;

pub struct SetupModel {
    pub cameras: Vec<CameraChoice>,
    pub selected: Option<usize>,
    camera: Option<Box<dyn Camera>>,
    pub status: CameraStatus,
    steady: Steadiness,
    pub last: Option<Rgb>,
    pub message: String,
    pub calibrated: bool,
}

impl Default for SetupModel {
    fn default() -> Self {
        SetupModel::new(Vec::new())
    }
}

impl SetupModel {
    pub fn new(cameras: Vec<CameraChoice>) -> SetupModel {
        SetupModel {
            cameras,
            selected: None,
            camera: None,
            status: CameraStatus::default(),
            steady: Steadiness::default(),
            last: None,
            message: String::new(),
            calibrated: false,
        }
    }

    pub fn select(&mut self, i: usize, opener: &mut dyn FnMut(&Path) -> Result<Box<dyn Camera>, CameraError>) -> Result<(), String> {
        let Some(c) = self.cameras.get(i).cloned() else { return Err("There is no such camera".into()) };
        self.selected = Some(i);
        self.camera = None;
        self.last = None;
        self.steady = Steadiness::default();
        let refused = match &c.owner {
            Ownership::Free => None,
            Ownership::HeadTracker => {
                self.status.state = CameraState::UsedByHeadTracker;
                Some(HEAD_TRACKER_MESSAGE.to_string())
            }
            Ownership::OtherProgram { name, .. } => {
                self.status.state = CameraState::Busy(name.clone());
                Some(self.status.message())
            }
        };
        if let Some(m) = refused {
            self.message = m.clone();
            return Err(m);
        }
        match opener(&c.device) {
            Ok(cam) => {
                self.attach(cam);
                Ok(())
            }
            Err(e) => {
                self.status.state = CameraState::NoCamera;
                self.message = format!("The camera did not start: {e}");
                Err(self.message.clone())
            }
        }
    }

    pub fn attach(&mut self, cam: Box<dyn Camera>) {
        self.camera = Some(cam);
        self.message.clear();
        self.status.state = if self.calibrated { CameraState::Live } else { CameraState::NotCalibrated };
    }

    pub fn has_camera(&self) -> bool {
        self.camera.is_some()
    }

    pub fn camera_source(&self) -> Option<String> {
        self.camera.as_ref().map(|c| c.info().source)
    }

    pub fn take_camera(&mut self) -> Option<Box<dyn Camera>> {
        self.status.state = CameraState::NoCamera;
        self.camera.take()
    }

    pub fn set_calibrated(&mut self, on: bool) {
        self.calibrated = on;
        if self.camera.is_some() && matches!(self.status.state, CameraState::Live | CameraState::NotCalibrated) {
            self.status.state = if on { CameraState::Live } else { CameraState::NotCalibrated };
        }
    }

    pub fn set_paused(&mut self, on: bool) {
        if on {
            self.status.state = CameraState::Paused;
        } else if self.camera.is_some() {
            self.status.state = if self.calibrated { CameraState::Live } else { CameraState::NotCalibrated };
        }
    }

    pub fn tick(&mut self) -> bool {
        if self.status.state == CameraState::Paused {
            return false;
        }
        let Some(cam) = self.camera.as_mut() else { return false };
        let rgb = match cam.grab().and_then(|f| f.to_rgb()) {
            Ok(r) => r,
            Err(e) => {
                self.message = format!("No picture from the camera: {e}");
                return false;
            }
        };
        let g = rgb.to_gray();
        self.status.light = light_hint(&g);
        self.status.steady = self.steady.feed(&g);
        self.status.frames_seen += 1;
        self.last = Some(rgb);
        true
    }

    pub fn status_line(&self) -> String {
        self.status.message()
    }

    pub fn calib_warning(&self) -> String {
        if self.camera.is_none() {
            return "No camera is open: choose a camera on the Camera page first.".into();
        }
        if self.status.state == CameraState::Paused {
            return "The picture is paused: press Go on on the Camera page for a live picture.".into();
        }
        if self.last.is_none() {
            return "No picture from the camera yet: wait a moment. The corners can be marked once the picture shows.".into();
        }
        match self.status.light {
            LightHint::TooDark => return "The picture is too dark: add light over the board.".into(),
            LightHint::Glare => return "There is glare on the picture: move the lamp so the board shows clearly.".into(),
            LightHint::Good => {}
        }
        if !self.status.steady {
            return "The picture is moving: keep hands and shadows off the board and the camera still. You can mark the corners anyway.".into();
        }
        String::new()
    }

    pub fn light_line(&self) -> String {
        if self.last.is_none() {
            return String::new();
        }
        let light = match self.status.light {
            LightHint::Good => "Light: good",
            LightHint::TooDark => "Light: too dark, add light",
            LightHint::Glare => "Light: glare, move the lamp or use matt cards",
        };
        let steady = if self.status.steady { "steady" } else { "moving" };
        let mut s = format!("{light}. The picture is {steady}. Pictures seen: {}", self.status.frames_seen);
        if !self.calibrated {
            s.push('\n');
            s.push_str(SETUP_GUIDE);
        }
        s
    }
}

pub fn default_calibration_path() -> Option<PathBuf> {
    calib::path_with(&|k| std::env::var(k).ok())
}

#[derive(Clone, Debug)]
pub struct CalibModel {
    pub camera: String,
    pub surface: Surface,
    pub width_mm: f64,
    pub height_mm: f64,
    pub camera_height_mm: f64,
    pub picture: (usize, usize),
    pub corners: Vec<Pt>,
    pub result: Option<Result<Calibration, CalibError>>,
    pub note: String,
    pub game_lines: Option<u8>,
    pub counted: Option<LineCount>,
    pub counted_at: Vec<Pt>,
    pub chosen_lines: bool,
}

pub const CORNER_NAMES: [&str; 4] = ["far left", "far right", "near right", "near left"];

pub fn same_kind(a: &Surface, b: &Surface) -> bool {
    match (a, b) {
        (Surface::GoBoard { lines: x }, Surface::GoBoard { lines: y }) => x == y,
        _ => std::mem::discriminant(a) == std::mem::discriminant(b),
    }
}

pub fn grid_path(cal: &Calibration) -> String {
    let n = match cal.surface {
        Surface::GoBoard { lines } => lines as usize,
        Surface::ChessBoard => 9,
        _ => return String::new(),
    };
    if n < 2 {
        return String::new();
    }
    let (w, h) = (cal.width_mm, cal.height_mm);
    let mut s = String::new();
    let mut seg = |a: Pt, b: Pt| {
        let (p, q) = (cal.picture_point(a), cal.picture_point(b));
        s.push_str(&format!("M {:.1} {:.1} L {:.1} {:.1} ", p.x, p.y, q.x, q.y));
    };
    for i in 0..n {
        let f = i as f64 / (n - 1) as f64;
        seg(Pt::new(f * w, 0.0), Pt::new(f * w, h));
        seg(Pt::new(0.0, f * h), Pt::new(w, f * h));
    }
    s.trim_end().to_string()
}

impl CalibModel {
    pub fn new(surface: Surface, width_mm: f64, height_mm: f64, camera_height_mm: f64) -> CalibModel {
        let game_lines = match surface {
            Surface::GoBoard { lines } => Some(lines),
            _ => None,
        };
        CalibModel {
            camera: String::new(),
            surface,
            width_mm,
            height_mm,
            camera_height_mm,
            picture: (640, 480),
            corners: Vec::new(),
            result: None,
            note: String::new(),
            game_lines,
            counted: None,
            counted_at: Vec::new(),
            chosen_lines: false,
        }
    }

    pub fn lines(&self) -> Option<u8> {
        match self.surface {
            Surface::GoBoard { lines } => Some(lines),
            _ => None,
        }
    }

    pub fn set_lines(&mut self, n: u8) {
        let Some(old) = self.lines() else { return };
        if old == n || n < 2 {
            return;
        }
        let k = (n - 1) as f64 / (old.max(2) - 1) as f64;
        self.width_mm *= k;
        self.height_mm *= k;
        self.surface = Surface::GoBoard { lines: n };
        self.redo();
    }

    pub fn wants_count(&self) -> bool {
        self.lines().is_some()
            && self.corners.len() == 4
            && (self.counted_at != self.corners || self.counted.as_ref().is_none_or(|c| c.lines().is_none()))
    }

    pub fn take_count(&mut self, c: LineCount) {
        let same = self.counted_at == self.corners;
        if same && c.lines().is_none() && self.counted.as_ref().is_some_and(|o| o.lines().is_some()) {
            return;
        }
        self.counted_at = self.corners.clone();
        let want = c.lines().map(|n| n as u8).or(self.game_lines);
        self.counted = Some(c);
        if let (false, Some(n)) = (self.chosen_lines, want) {
            self.set_lines(n);
        }
    }

    pub fn choose_lines(&mut self, n: u8) {
        self.chosen_lines = true;
        self.set_lines(n);
    }

    pub fn count_again(&mut self) {
        self.chosen_lines = false;
        self.counted = None;
        self.counted_at.clear();
        if let Some(n) = self.game_lines {
            self.set_lines(n);
        }
    }

    pub fn count_line(&self) -> String {
        let (Some(n), Some(game)) = (self.lines(), self.game_lines) else { return String::new() };
        if self.corners.len() < 4 {
            return String::new();
        }
        let differs = if n != game {
            format!(" The board has {n} lines; the game is set to {n} x {n} (the New Game settings stay {game} x {game}).")
        } else {
            String::new()
        };
        let counted = self.counted.as_ref().filter(|_| self.counted_at == self.corners);
        if self.chosen_lines {
            let cam = match counted.and_then(|c| c.lines()) {
                Some(c) if c != n as usize => format!(" The camera counts {c} lines."),
                _ => String::new(),
            };
            return format!("You chose a {n} x {n} board ({n} lines each way).{cam}{differs}");
        }
        match counted {
            None => String::new(),
            Some(c) if c.lines().is_some() => format!("{}{differs}", c.words()),
            Some(_) => format!(
                "The camera could not count the lines: using the game's size, {n} x {n}. If the board has another size, press Other board size (or choose the size in the New Game settings)."
            ),
        }
    }

    fn redo(&mut self) {
        self.note.clear();
        self.result = (self.corners.len() == 4).then(|| {
            let c = [self.corners[0], self.corners[1], self.corners[2], self.corners[3]];
            calib::calibrate(&self.camera, self.surface.clone(), c, self.picture, self.width_mm, self.height_mm, self.camera_height_mm)
        });
    }

    pub fn mark(&mut self, fx: f64, fy: f64) -> bool {
        if self.corners.len() >= 4 {
            self.note = "All four corners are marked: press Accept, or Clear to start again".into();
            return false;
        }
        let (w, h) = (self.picture.0 as f64, self.picture.1 as f64);
        self.corners.push(Pt::new(fx.clamp(0.0, 1.0) * w, fy.clamp(0.0, 1.0) * h));
        self.redo();
        true
    }

    pub fn nudge(&mut self, dx: f64, dy: f64) -> bool {
        let (w, h) = (self.picture.0 as f64, self.picture.1 as f64);
        let Some(p) = self.corners.last_mut() else { return false };
        *p = Pt::new((p.x + dx).clamp(0.0, w), (p.y + dy).clamp(0.0, h));
        self.redo();
        true
    }

    pub fn step(&self) -> f64 {
        (self.picture.0 as f64 * 0.005).max(1.0)
    }

    pub fn undo(&mut self) {
        self.corners.pop();
        self.redo();
    }

    pub fn clear(&mut self) {
        self.corners.clear();
        self.redo();
    }

    pub fn turn(&mut self) {
        if self.corners.len() == 4 {
            self.corners.rotate_left(1);
            self.redo();
        }
    }

    pub fn calibration(&self) -> Option<&Calibration> {
        self.result.as_ref().and_then(|r| r.as_ref().ok())
    }

    pub fn instruction(&self) -> String {
        let what = match self.surface {
            Surface::GoBoard { .. } => "the outer lines of the board".to_string(),
            Surface::ChessBoard => "the 8 x 8 squares of the board".to_string(),
            _ => format!("the {}", self.surface_word()),
        };
        let mut order = format!("Click the four corners of {what}: far left, far right, near right, near left.");
        if let Some(n) = self.game_lines {
            order.push_str(&format!(" The camera then counts the board's lines (the game is set to {n} x {n})."));
        }
        match self.corners.len() {
            n @ 0..=3 => format!("{order} Now corner {} of 4, the {} corner.", n + 1, CORNER_NAMES[n]),
            _ if self.calibration().is_none() => {
                "All four corners are marked, but they do not fit: see the problem below, then Undo last corner or Reset.".into()
            }
            _ => match self.surface {
                Surface::GoBoard { .. } => {
                    let count = self.count_line();
                    let count = if count.is_empty() { String::new() } else { format!(" {count}") };
                    format!("All four corners are marked.{count} Check that the blue lines lie on the board's lines, then press Accept.")
                }
                Surface::ChessBoard => {
                    "All four corners are marked. Check that the blue lines lie on the board's lines, then press Accept.".into()
                }
                _ => "All four corners are marked. Check the yellow outline, then press Accept.".into(),
            },
        }
    }

    fn surface_word(&self) -> &'static str {
        match self.surface {
            Surface::ChessBoard | Surface::GoBoard { .. } => "board",
            Surface::CardTable { .. } | Surface::PokerTable { .. } => "playing area",
        }
    }

    pub fn size_line(&self) -> String {
        let w = self.surface_word();
        let mut s = w[..1].to_uppercase();
        s.push_str(&w[1..]);
        format!("{s}: {:.0} x {:.0} mm, camera about {:.0} mm above it", self.width_mm, self.height_mm, self.camera_height_mm)
    }

    pub fn result_line(&self) -> (String, i32) {
        if !self.note.is_empty() {
            let bad = self.note.starts_with("Not ") || self.note.starts_with("The calibration could not");
            return (self.note.clone(), if bad { 2 } else { 1 });
        }
        match &self.result {
            None => (String::new(), 0),
            Some(Ok(c)) => {
                let share = 100.0 * iq_vision::geom::area(&c.corners_px) / (self.picture.0 * self.picture.1).max(1) as f64;
                (format!("Calibrated: the {} fills {share:.0} percent of the picture. Press Accept to keep it.", self.surface_word()), 1)
            }
            Some(Err(e)) => (e.to_string(), 2),
        }
    }

    pub fn outline(&self) -> String {
        if self.corners.len() < 2 {
            return String::new();
        }
        let mut s = String::new();
        for (i, p) in self.corners.iter().enumerate() {
            s.push_str(&format!("{} {:.1} {:.1} ", if i == 0 { "M" } else { "L" }, p.x, p.y));
        }
        if self.corners.len() == 4 {
            s.push('Z');
        }
        s.trim_end().to_string()
    }

    pub fn save(&mut self, path: &Path) -> Result<(), String> {
        let Some(c) = self.calibration().cloned() else {
            self.note = "Not calibrated yet: mark the four corners first".into();
            return Err(self.note.clone());
        };
        match calib::save(path, &c) {
            Ok(()) => {
                self.note = "Calibration saved".into();
                Ok(())
            }
            Err(e) => {
                self.note = format!("The calibration could not be saved: {e}");
                Err(self.note.clone())
            }
        }
    }

    pub fn load(&mut self, path: &Path) -> Result<(), String> {
        match calib::load(path) {
            Ok(c) if !same_kind(&c.surface, &self.surface) => {
                self.note = "Not loaded: the saved calibration is for another board or table. Mark the four corners again".into();
                Err(self.note.clone())
            }
            Ok(c) => {
                self.surface = c.surface.clone();
                self.width_mm = c.width_mm;
                self.height_mm = c.height_mm;
                self.camera_height_mm = c.camera_height_mm;
                self.corners = c.corners_px.to_vec();
                self.redo();
                self.note = if c.camera == self.camera || self.camera.is_empty() {
                    "Saved calibration loaded".into()
                } else {
                    "Saved calibration loaded (it was made with another camera: check the outline)".into()
                };
                Ok(())
            }
            Err(_) if !path.exists() => {
                self.note = "Not found: there is no saved calibration yet".into();
                Err(self.note.clone())
            }
            Err(e) => {
                self.note = format!("The calibration could not be read: {e}");
                Err(self.note.clone())
            }
        }
    }
}

pub fn reading_choices() -> [(PictureReading, &'static str, &'static str); 3] {
    [
        (PictureReading::Off, "O&ff", "No pictures are read by a model. The camera's own matching and your corrections are used."),
        (PictureReading::Local, "On this &computer", "A model running on this computer reads pictures. Nothing leaves this computer."),
        (
            PictureReading::Online,
            "O&nline",
            "When the camera is unsure, a picture of the table goes to the online model to be read. It shows cards, pieces or stones and may show hands or people.",
        ),
    ]
}

pub const READING_EXPLANATION: &str = "Picture reading is on by default. Now and then the camera is unsure about a card, \
piece or stone; then a picture of the table goes to the online model, which reads it. It is separate from the analysis \
setting. To send no pictures, choose Off here.";

pub const NOTHING_STORED: &str = "Nothing is stored unless you ask for it.";

#[derive(Clone, Debug)]
pub struct ReadingModel {
    pub setting: PictureSetting,
    pub path: Option<PathBuf>,
    pub message: String,
}

impl ReadingModel {
    pub fn load(path: Option<PathBuf>) -> ReadingModel {
        let setting = path.as_deref().map(PictureSetting::read).unwrap_or_default();
        ReadingModel { setting, path, message: String::new() }
    }

    pub fn choose(&mut self, r: PictureReading) -> Result<(), String> {
        self.setting.reading = r;
        let Some(p) = &self.path else {
            self.message = "The setting holds until the game closes (no settings folder)".into();
            return Ok(());
        };
        match self.setting.save(p) {
            Ok(()) => {
                self.message = match r {
                    PictureReading::Off => "Picture reading is off".into(),
                    PictureReading::Local => "Pictures are read on this computer only".into(),
                    PictureReading::Online => "When the camera is unsure, a picture of the table goes to the online model".into(),
                };
                Ok(())
            }
            Err(e) => {
                self.message = format!("The setting could not be saved: {e}");
                Err(self.message.clone())
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CorrectionRow {
    pub what: String,
    pub read: String,
    pub unsure: bool,
}

impl CorrectionRow {
    pub fn new(what: &str, read: &str, unsure: bool) -> CorrectionRow {
        CorrectionRow { what: what.into(), read: read.into(), unsure }
    }
}

pub const SHEET_DPI: f64 = 300.0;

pub fn sheet_start_folder(game_folder: Option<&Path>, home: Option<&Path>) -> PathBuf {
    game_folder.or(home).map(Path::to_path_buf).unwrap_or_else(|| PathBuf::from("."))
}

pub const SHEET_NAME: &str = "sticker_sheet";

pub fn write_sticker_sheet(base: &Path) -> Result<(PathBuf, PathBuf), String> {
    let pdf = base.with_extension("pdf");
    let png = base.with_extension("png");
    if let Some(d) = pdf.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(d).map_err(|e| format!("The folder could not be made: {e}"))?;
    }
    std::fs::write(&pdf, iq_vision::sheet::render_pdf()).map_err(|e| format!("The sheet could not be written: {e}"))?;
    std::fs::write(&png, iq_vision::sheet::render_png(SHEET_DPI).to_png()).map_err(|e| format!("The sheet could not be written: {e}"))?;
    Ok((pdf, png))
}

pub fn sheet_written_line(pdf: &Path, png: &Path) -> String {
    format!(
        "Sticker sheet written: {} and {}. Print the PDF at full size (100 percent, no fitting to the page).",
        pdf.display(),
        png.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default()
    )
}

pub const SHEET_EXPLANATION: &str = "The sticker sheet holds the markers the camera reads: one for each piece and four for the \
corners of the board. Print it on matt paper at full size, cut the stickers out and stick them on the tops of the pieces and on \
the board's corners.";
