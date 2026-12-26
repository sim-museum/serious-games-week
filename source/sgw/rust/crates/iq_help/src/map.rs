// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::bind::Binding;
use crate::layout::{Device, Layout};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lit {
    Body,
    Off,
    Live,
    Modifier,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MapPart {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub r: f32,
    pub hole: f32,
    pub label: String,
    pub lit: Lit,
    pub tag: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Callout {
    pub from: (f32, f32),
    pub to: (f32, f32),
    pub right: bool,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LegendRow {
    pub keys: String,
    pub action: String,
    pub head: bool,
    pub col: usize,
    pub row: usize,
}

#[derive(Clone, Debug)]
pub struct CommandMap {
    pub device: Device,
    pub w: f32,
    pub h: f32,
    pub parts: Vec<MapPart>,
    pub callouts: Vec<Callout>,
    pub legend: Vec<LegendRow>,
    pub legend_cols: usize,
    pub legend_rows: usize,
    pub missing: Vec<String>,
    pub note: String,
}

pub const CALLOUT_LINE: f32 = 0.62;

impl CommandMap {
    pub fn build(device: Device, bindings: &[Binding], legend_cols: usize) -> CommandMap {
        let layout = Layout::of(device);
        let mut parts: Vec<MapPart> = layout
            .parts
            .iter()
            .map(|p| MapPart { x: p.x, y: p.y, w: p.w, h: p.h, r: p.r, hole: if p.ids.contains(&"Steer") { 0.78 } else { 0.0 }, label: p.label.into(), lit: if p.is_body() { Lit::Body } else { Lit::Off }, tag: 0 })
            .collect();
        let mine: Vec<&Binding> = bindings.iter().filter(|b| b.device == device).collect();
        let mut missing = Vec::new();
        let mut on_part: Vec<Vec<String>> = vec![Vec::new(); parts.len()];
        let mut legend = Vec::new();
        let mut group = String::new();
        for (n, b) in mine.iter().enumerate() {
            if b.group != group && !b.group.is_empty() {
                legend.push(LegendRow { keys: String::new(), action: b.group.clone(), head: true, col: 0, row: 0 });
            }
            group = b.group.clone();
            legend.push(LegendRow { keys: b.keys_text(), action: b.action.clone(), head: false, col: 0, row: 0 });
            for chord in &b.keys {
                let one = Binding { keys: vec![chord.clone()], ..(*b).clone() };
                match one.control_ids() {
                    Err(e) => missing.push(e),
                    Ok(ids) => {
                        let mut callout_done = false;
                        for (id, modifier) in ids {
                            let hit = layout.parts_of(&id);
                            for &k in &hit {
                                let p = &mut parts[k];
                                if modifier {
                                    if p.lit != Lit::Live {
                                        p.lit = Lit::Modifier;
                                    }
                                } else {
                                    p.lit = Lit::Live;
                                    if p.tag == 0 {
                                        p.tag = n + 1;
                                    }
                                }
                            }
                            if !modifier && !callout_done {
                                callout_done = true;
                                if let Some(&k) = hit.first() {
                                    let line = format!("{}: {}", b.keys_text(), b.action);
                                    if !on_part[k].contains(&line) {
                                        on_part[k].push(line);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        let cols = legend_cols.max(1);
        let rows = legend.len().div_ceil(cols).max(1);
        for (i, r) in legend.iter_mut().enumerate() {
            r.col = i / rows;
            r.row = i % rows;
        }
        let callouts = if layout.callouts { place_callouts(&layout, &parts, &on_part) } else { Vec::new() };
        let h = callouts.iter().map(|c| c.to.1 - CALLOUT_LINE / 2.0 + c.text.lines().count() as f32 * CALLOUT_LINE).fold(layout.h, f32::max);
        let note = if mine.is_empty() { format!("Nothing on the {} works on this screen.", device.name().to_lowercase()) } else { String::new() };
        CommandMap { device, w: layout.w, h, parts, callouts, legend, legend_cols: cols, legend_rows: if mine.is_empty() { 0 } else { rows }, missing, note }
    }

    pub fn live(&self) -> impl Iterator<Item = &MapPart> {
        self.parts.iter().filter(|p| p.lit == Lit::Live)
    }
}

fn place_callouts(layout: &Layout, parts: &[MapPart], on_part: &[Vec<String>]) -> Vec<Callout> {
    let mid = (layout.label_x.0 + layout.label_x.1) / 2.0;
    let mut sides: [Vec<(f32, (f32, f32), String)>; 2] = [Vec::new(), Vec::new()];
    for (k, lines) in on_part.iter().enumerate() {
        if lines.is_empty() {
            continue;
        }
        let ring = layout.parts[k].ids.contains(&"Steer");
        let (cx, cy) = (parts[k].x + parts[k].w * if ring { 0.97 } else { 0.5 }, parts[k].y + parts[k].h / 2.0);
        let right = cx >= mid;
        sides[right as usize].push((cy, (cx, cy), lines.join("\n")));
    }
    let mut out = Vec::new();
    for (s, items) in sides.iter_mut().enumerate() {
        items.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut next_free = 0.0f32;
        for (cy, from, text) in items.iter() {
            let lines = text.lines().count().max(1) as f32;
            let h = lines * CALLOUT_LINE;
            let top = (cy - h / 2.0).max(next_free);
            next_free = top + h + 0.08;
            let y = top + CALLOUT_LINE / 2.0;
            let x = if s == 1 { layout.label_x.1 } else { layout.label_x.0 };
            out.push(Callout { from: *from, to: (x, y), right: s == 1, text: text.clone() });
        }
    }
    out
}
