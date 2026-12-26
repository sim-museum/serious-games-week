// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub use iq_sgwplay::screens::{pick, Candidate};

pub fn place_on(w: &slint::Window, screen: i64) -> bool {
    use slint::winit_030::{winit, WinitWindowAccessor};
    let lobby = iq_sgwplay::screens::monitors();
    w.with_winit_window(|ww: &winit::window::Window| {
        let handles: Vec<winit::monitor::MonitorHandle> = ww.available_monitors().collect();
        let cands: Vec<Candidate> = handles.iter().map(|m| (m.name().unwrap_or_default(), m.position().x, m.position().y)).collect();
        let m = &handles[pick(&lobby, screen.max(0) as usize, &cands)?];
        let (p, s, own) = (m.position(), m.size(), ww.outer_size());
        let x = p.x + ((s.width as i32 - own.width as i32) / 2).max(0);
        let y = p.y + ((s.height as i32 - own.height as i32) / 2).max(0);
        ww.set_outer_position(winit::dpi::PhysicalPosition::new(x, y));
        Some(())
    })
    .flatten()
    .is_some()
}

pub fn fullscreen_on(w: &slint::Window, screen: i64) -> bool {
    use slint::winit_030::{winit, WinitWindowAccessor};
    if screen < 0 {
        return w.with_winit_window(|ww: &winit::window::Window| ww.set_fullscreen(None)).is_some();
    }
    let lobby = iq_sgwplay::screens::monitors();
    w.with_winit_window(|ww: &winit::window::Window| {
        let handles: Vec<winit::monitor::MonitorHandle> = ww.available_monitors().collect();
        let cands: Vec<Candidate> = handles.iter().map(|m| (m.name().unwrap_or_default(), m.position().x, m.position().y)).collect();
        let i = pick(&lobby, screen.max(0) as usize, &cands)?;
        ww.set_fullscreen(Some(winit::window::Fullscreen::Borderless(Some(handles[i].clone()))));
        Some(())
    })
    .flatten()
    .is_some()
}

pub fn rect_of(w: &slint::Window, screen: i64) -> Option<(i32, i32, u32, u32)> {
    use slint::winit_030::{winit, WinitWindowAccessor};
    let lobby = iq_sgwplay::screens::monitors();
    w.with_winit_window(|ww: &winit::window::Window| {
        let handles: Vec<winit::monitor::MonitorHandle> = ww.available_monitors().collect();
        let cands: Vec<Candidate> = handles.iter().map(|m| (m.name().unwrap_or_default(), m.position().x, m.position().y)).collect();
        let m = pick(&lobby, screen.max(0) as usize, &cands).map(|i| handles[i].clone()).or_else(|| ww.current_monitor()).or_else(|| handles.first().cloned())?;
        let (p, s) = (m.position(), m.size());
        (s.width >= 320 && s.height >= 240).then_some((p.x, p.y, s.width, s.height))
    })
    .flatten()
}

pub fn move_to(w: &slint::Window, x: i32, y: i32) -> bool {
    use slint::winit_030::{winit, WinitWindowAccessor};
    w.with_winit_window(|ww: &winit::window::Window| ww.set_outer_position(winit::dpi::PhysicalPosition::new(x, y))).is_some()
}

pub const FIT_RESERVE_H: f32 = 80.0;

pub fn fit_rect(win: (i32, i32, u32, u32), mon: (i32, i32, u32, u32), reserve_h: u32) -> (i32, i32, u32, u32) {
    let (mx, my, mw, mh) = mon;
    let avail_h = mh.saturating_sub(reserve_h).max(mh / 2);
    let (w, h) = (win.2.min(mw), win.3.min(avail_h));
    let x = win.0.clamp(mx, mx + (mw - w) as i32);
    let y = win.1.clamp(my, my + (avail_h - h) as i32);
    (x, y, w, h)
}

// macOS: the monitor size includes the menu bar (top) and the Dock (bottom), and the size asked for excludes the title bar.
#[cfg(target_os = "macos")]
const MAC_TOP: f64 = 38.0;
#[cfg(target_os = "macos")]
const MAC_TITLE_AND_DOCK: f64 = 100.0;

pub fn fit_on_screen(w: &slint::Window) -> bool {
    use slint::winit_030::{winit, WinitWindowAccessor};
    let size = w.size();
    let reserve = (FIT_RESERVE_H * w.scale_factor()).round() as u32;
    let fit = w
        .with_winit_window(|ww: &winit::window::Window| {
            let m = ww.current_monitor().or_else(|| ww.primary_monitor())?;
            let (p, s) = (m.position(), m.size());
            if s.width < 320 || s.height < 240 {
                return None;
            }
            #[cfg(target_os = "macos")]
            let (p, s, reserve) = {
                let sf = ww.scale_factor();
                let top = (MAC_TOP * sf).round() as u32;
                (winit::dpi::PhysicalPosition::new(p.x, p.y + top as i32), winit::dpi::PhysicalSize::new(s.width, s.height.saturating_sub(top)), reserve.max((MAC_TITLE_AND_DOCK * sf).round() as u32))
            };
            let pos = ww.outer_position().ok();
            let (x0, y0) = pos.map_or((p.x, p.y), |q| (q.x, q.y));
            Some((pos.is_some(), (x0, y0), fit_rect((x0, y0, size.width, size.height), (p.x, p.y, s.width, s.height), reserve)))
        })
        .flatten();
    let Some((placed, (x0, y0), (x, y, nw, nh))) = fit else { return false };
    let mut changed = false;
    if (nw, nh) != (size.width, size.height) {
        w.set_size(slint::PhysicalSize::new(nw, nh));
        changed = true;
    }
    if placed && (x, y) != (x0, y0) {
        move_to(w, x, y);
        changed = true;
    }
    changed
}

#[cfg(test)]
mod fit_tests {
    use super::fit_rect;

    #[test]
    fn a_window_larger_than_its_monitor_is_fitted_and_moved_onto_it() {
        assert_eq!(fit_rect((0, 0, 2000, 1200), (0, 0, 1920, 1080), 100), (0, 0, 1920, 980));
        assert_eq!(fit_rect((10, 20, 1300, 600), (0, 0, 1366, 768), 120), (10, 20, 1300, 600));
        assert_eq!(fit_rect((500, 400, 1300, 600), (0, 0, 1366, 768), 120), (66, 48, 1300, 600));
        assert_eq!(fit_rect((1000, -50, 800, 600), (1920, 0, 1280, 720), 80), (1920, 0, 800, 600));
        assert_eq!(fit_rect((0, 0, 900, 900), (0, 0, 800, 300), 200), (0, 0, 800, 150));
    }
}
