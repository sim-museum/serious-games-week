// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::{Ctl, MainWindow};
use biq_core::game::Phase;
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{EventLoopProxy, Platform, WindowAdapter};
use slint::{ComponentHandle, EventLoopError, PhysicalSize, PlatformError, Rgb8Pixel, SharedPixelBuffer, Timer, TimerMode};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

struct Queue {
    items: Mutex<VecDeque<Box<dyn FnOnce() + Send>>>,
    cv: Condvar,
    quit: AtomicBool,
}

struct Proxy(Arc<Queue>);

impl EventLoopProxy for Proxy {
    fn quit_event_loop(&self) -> Result<(), EventLoopError> {
        self.0.quit.store(true, Ordering::SeqCst);
        self.0.cv.notify_all();
        Ok(())
    }
    fn invoke_from_event_loop(&self, event: Box<dyn FnOnce() + Send>) -> Result<(), EventLoopError> {
        self.0.items.lock().unwrap().push_back(event);
        self.0.cv.notify_all();
        Ok(())
    }
}

struct HeadlessPlatform {
    win: Rc<MinimalSoftwareWindow>,
    q: Arc<Queue>,
    size: (u32, u32),
}

thread_local! {
    static SEPARATE_NEXT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static EXTRA: RefCell<Vec<Rc<MinimalSoftwareWindow>>> = const { RefCell::new(Vec::new()) };
}

pub fn separate_next() {
    SEPARATE_NEXT.with(|c| c.set(true));
}

pub fn extra_window(i: usize) -> Option<Rc<MinimalSoftwareWindow>> {
    EXTRA.with(|e| e.borrow().get(i).cloned())
}

pub fn extra_windows() -> usize {
    EXTRA.with(|e| e.borrow().len())
}

impl Platform for HeadlessPlatform {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
        if SEPARATE_NEXT.with(|c| c.replace(false)) {
            let w = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
            w.set_size(PhysicalSize::new(900, 700));
            EXTRA.with(|e| e.borrow_mut().push(w.clone()));
            return Ok(w);
        }
        Ok(self.win.clone())
    }
    fn new_event_loop_proxy(&self) -> Option<Box<dyn EventLoopProxy>> {
        Some(Box::new(Proxy(self.q.clone())))
    }
    fn run_event_loop(&self) -> Result<(), PlatformError> {
        self.q.quit.store(false, Ordering::SeqCst);
        let (w, h) = self.size;
        let mut buf = SharedPixelBuffer::<Rgb8Pixel>::new(w, h);
        loop {
            slint::platform::update_timers_and_animations();
            let items: Vec<_> = self.q.items.lock().unwrap().drain(..).collect();
            for it in items {
                it();
            }
            if self.q.quit.load(Ordering::SeqCst) {
                break;
            }
            self.win.draw_if_needed(|r| {
                r.render(buf.make_mut_slice(), w as usize);
            });
            let wait = slint::platform::duration_until_next_timer_update().unwrap_or(Duration::from_millis(50)).min(Duration::from_millis(20));
            let g = self.q.items.lock().unwrap();
            if g.is_empty() {
                let _ = self.q.cv.wait_timeout(g, wait);
            }
        }
        Ok(())
    }
}

pub fn install(w: u32, h: u32) -> Rc<MinimalSoftwareWindow> {
    if std::env::var_os("BIQ_BLUNDER_CHECK").is_none() {
        unsafe { std::env::set_var("BIQ_BLUNDER_CHECK", "0") };
    }
    if std::env::var_os("BIQ_SIGNAL_WARN").is_none() {
        unsafe { std::env::set_var("BIQ_SIGNAL_WARN", "0") };
    }
    let win = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    win.set_size(PhysicalSize::new(w, h));
    let q = Arc::new(Queue { items: Mutex::new(VecDeque::new()), cv: Condvar::new(), quit: AtomicBool::new(false) });
    slint::platform::set_platform(Box::new(HeadlessPlatform { win: win.clone(), q, size: (w, h) })).expect("platform already set");
    win
}

pub fn render_png(win: &MinimalSoftwareWindow, w: u32, h: u32, path: &Path) -> Result<(), String> {
    let mut buf = SharedPixelBuffer::<Rgb8Pixel>::new(w, h);
    win.request_redraw();
    win.draw_if_needed(|r| {
        r.render(buf.make_mut_slice(), w as usize);
    });
    if let Some(p) = path.parent() {
        let _ = std::fs::create_dir_all(p);
    }
    let file = std::fs::File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w, h);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    let mut wr = enc.write_header().map_err(|e| e.to_string())?;
    wr.write_image_data(buf.as_bytes()).map_err(|e| e.to_string())?;
    Ok(())
}

#[derive(Clone, Debug, Default)]
pub struct Report {
    pub finished: bool,
    pub timed_out: bool,
    pub human_calls: usize,
    pub human_cards: usize,
    pub next_cards: usize,
    pub shots: Vec<PathBuf>,
    pub phase_seen_play: bool,
    pub title: String,
    pub detail: String,
    pub auction_cells: usize,
    pub ticks_while_thinking: usize,
}

pub fn play_board_as_south(win: &MainWindow, ctl: &Ctl, adapter: Rc<MinimalSoftwareWindow>, size: (u32, u32), shots: Option<PathBuf>, limit: Duration) -> Report {
    play_board(win, ctl, adapter, size, shots, limit, false)
}

pub fn press(win: &MainWindow, text: &str) {
    use slint::platform::WindowEvent;
    win.window().dispatch_event(WindowEvent::KeyPressed { text: text.into() });
    win.window().dispatch_event(WindowEvent::KeyReleased { text: text.into() });
}

pub fn play_board(win: &MainWindow, ctl: &Ctl, adapter: Rc<MinimalSoftwareWindow>, size: (u32, u32), shots: Option<PathBuf>, limit: Duration, keyboard: bool) -> Report {
    play_board_hooked(win, ctl, adapter, size, shots, limit, keyboard, None)
}

#[allow(clippy::too_many_arguments)]
pub fn play_board_hooked(win: &MainWindow, ctl: &Ctl, adapter: Rc<MinimalSoftwareWindow>, size: (u32, u32), shots: Option<PathBuf>, limit: Duration, keyboard: bool, mid_play: Option<Rc<dyn Fn(Rc<std::cell::Cell<bool>>)>>) -> Report {
    use slint::platform::WindowEvent;
    let hook_busy = Rc::new(std::cell::Cell::new(false));
    win.window().dispatch_event(WindowEvent::WindowActiveChanged(true));
    let rep = Rc::new(RefCell::new(Report::default()));
    let shot = {
        let rep = rep.clone();
        let adapter = adapter.clone();
        let shots = shots.clone();
        move |name: &str| {
            if let Some(dir) = &shots {
                let p = dir.join(format!("{name}.png"));
                if render_png(&adapter, size.0, size.1, &p).is_ok() {
                    rep.borrow_mut().shots.push(p);
                }
            }
        }
    };
    shot("rust_1_empty_table");
    let t0 = Instant::now();
    let did_mid_auction = Rc::new(RefCell::new(false));
    let did_mid_auction_late = Rc::new(RefCell::new(false));
    let did_mid_play = Rc::new(RefCell::new(false));
    let did_score = Rc::new(RefCell::new(false));
    let first_call_made = Rc::new(RefCell::new(false));
    let timer = Timer::default();
    let w = win.as_weak();
    let ctl2 = ctl.clone();
    let rep2 = rep.clone();
    ctl.start();
    timer.start(TimerMode::Repeated, Duration::from_millis(30), move || {
        let Some(win) = w.upgrade() else { return };
        if t0.elapsed() > limit {
            rep2.borrow_mut().timed_out = true;
            let _ = slint::quit_event_loop();
            return;
        }
        let (phase, tricks, thinking) = ctl2.info();
        if hook_busy.get() {
            return;
        }
        if thinking {
            rep2.borrow_mut().ticks_while_thinking += 1;
            return;
        }
        match phase {
            Some(Phase::Bidding) if win.get_bidding_open() && win.get_can_pass() => {
                let buttons = win.get_bid_buttons();
                use slint::Model;
                let first = (0..buttons.row_count()).filter_map(|i| buttons.row_data(i)).find(|b| b.enabled);
                let calls = ctl2.shared.lock().unwrap().game.as_ref().map(|g| g.board.auction.len()).unwrap_or(0);
                let made = rep2.borrow().human_calls;
                if (!*did_mid_auction.borrow() && made >= 1) || (made >= 1 && calls >= 2 && !*did_mid_auction_late.borrow()) {
                    if calls >= 2 {
                        *did_mid_auction_late.borrow_mut() = true;
                    }
                    *did_mid_auction.borrow_mut() = true;
                    rep2.borrow_mut().auction_cells = win.get_auction().row_count();
                    shot("rust_2_mid_auction");
                }
                if !*first_call_made.borrow() {
                    *first_call_made.borrow_mut() = true;
                    if let Some(b) = first {
                        rep2.borrow_mut().human_calls += 1;
                        if keyboard {
                            press(&win, &b.level.to_string());
                            press(&win, ["s", "h", "d", "c", "n"][b.strain as usize]);
                        } else {
                            win.invoke_bid(b.level, b.strain);
                        }
                        return;
                    }
                }
                rep2.borrow_mut().human_calls += 1;
                if keyboard {
                    press(&win, "p");
                } else {
                    win.invoke_pass();
                }
            }
            Some(Phase::Play) if win.get_can_next_card() => {
                rep2.borrow_mut().next_cards += 1;
                if keyboard {
                    press(&win, " ");
                } else {
                    win.invoke_next_card();
                }
            }
            Some(Phase::Play) if win.get_play_south() || win.get_play_north() => {
                use slint::Model;
                rep2.borrow_mut().phase_seen_play = true;
                let hand = if win.get_play_south() { win.get_south() } else { win.get_north() };
                let card = (0..hand.row_count()).filter_map(|i| hand.row_data(i)).find(|c| c.legal);
                if tricks >= 2 && !*did_mid_play.borrow() {
                    *did_mid_play.borrow_mut() = true;
                    shot("rust_3_mid_play");
                    if let Some(h) = &mid_play {
                        hook_busy.set(true);
                        h(hook_busy.clone());
                        return;
                    }
                }
                if let Some(c) = card {
                    let n = {
                        let mut r = rep2.borrow_mut();
                        r.human_cards += 1;
                        r.human_cards
                    };
                    if keyboard {
                        if n % 2 == 0 {
                            use slint::platform::Key;
                            press(&win, &String::from(char::from(Key::RightArrow)));
                            press(&win, "\n");
                        } else {
                            let card = biq_core::models::Card::from_code52(c.code as u8);
                            press(&win, ["s", "h", "d", "c"][card.suit as usize]);
                            let r = match biq_core::models::rank_to_char(card.rank) {
                                'T' => "t".to_string(),
                                x => x.to_ascii_lowercase().to_string(),
                            };
                            press(&win, &r);
                        }
                    } else {
                        win.invoke_card_clicked(c.code);
                    }
                }
            }
            Some(Phase::Done) => {
                if !*did_score.borrow() {
                    *did_score.borrow_mut() = true;
                    shot("rust_4_score");
                    let mut r = rep2.borrow_mut();
                    r.finished = true;
                    r.title = win.get_result_title().to_string();
                    r.detail = win.get_result_detail().to_string();
                    drop(r);
                    let _ = slint::quit_event_loop();
                }
            }
            _ => {}
        }
    });
    slint::run_event_loop().expect("event loop");
    drop(timer);
    let r = rep.borrow().clone();
    r
}
