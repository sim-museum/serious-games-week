// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_common::zoom::Screen;
use iq_pad::dev::PadEvent;
use iq_pad::focus::Point;
use iq_pad::screen::{Dispatcher, PadScreen};
use slint::ComponentHandle;
use std::time::Instant;

use crate::pad::{ring_views, RingView};

pub struct ScanPad<'a, W: ComponentHandle> {
    pub root: &'a W,
    pub under: Option<&'a str>,
}

impl<W: ComponentHandle> PadScreen for ScanPad<'_, W> {
    fn screen(&self) -> Screen {
        let s = self.root.window().size().to_logical(self.root.window().scale_factor());
        Screen::new(s.width.round() as i32, s.height.round() as i32)
    }
    fn points(&self) -> Vec<Point> {
        crate::pointscan::scan(self.root, self.under)
    }
    fn activate(&mut self, _seat: i64, point: &str) {
        crate::pointscan::click_id(self.root.window(), point);
    }
}

#[derive(Default)]
pub struct WindowGrid {
    pads: Vec<(String, Dispatcher)>,
}

impl WindowGrid {
    pub fn new() -> WindowGrid {
        WindowGrid::default()
    }

    pub fn open(&self) -> bool {
        self.pads.iter().any(|(_, d)| d.grid_open())
    }

    pub fn feed<W: ComponentHandle>(&mut self, root: &W, under: Option<&str>, e: &PadEvent, colour: u32, now: Instant) -> bool {
        let i = match self.pads.iter().position(|(p, _)| *p == e.pad) {
            Some(i) => i,
            None => {
                self.pads.push((e.pad.clone(), Dispatcher::new_pointing(self.pads.len() as i64, true, colour, "You", iq_pad::buttons::DEFAULT)));
                self.pads.len() - 1
            }
        };
        let d = &mut self.pads[i].1;
        let was_open = d.grid_open();
        let relevant = was_open || e.button() == Some(d.buttons.open);
        if !relevant {
            return false;
        }
        let mut g = ScanPad { root, under };
        d.press(&mut g, e, now);
        was_open || d.grid_open()
    }

    pub fn tick<W: ComponentHandle>(&mut self, root: &W, under: Option<&str>, now: Instant) -> bool {
        let mut g = ScanPad { root, under };
        let mut changed = false;
        for (_, d) in self.pads.iter_mut() {
            changed |= d.tick(&mut g, now);
        }
        changed
    }

    pub fn rings<W: ComponentHandle>(&self, root: &W, under: Option<&str>) -> Vec<RingView> {
        let g = ScanPad { root, under };
        let rings: Vec<_> = self.pads.iter().flat_map(|(_, d)| d.rings(&g)).collect();
        ring_views(&rings)
    }

    pub fn hint<W: ComponentHandle>(&self, root: &W, under: Option<&str>) -> String {
        let g = ScanPad { root, under };
        self.pads.iter().find(|(_, d)| d.grid_open()).map_or_else(|| iq_pad::grid::HINT_OPEN.to_string(), |(_, d)| d.hint(&g))
    }
}
