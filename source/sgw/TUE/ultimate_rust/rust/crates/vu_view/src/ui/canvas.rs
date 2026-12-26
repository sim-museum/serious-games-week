// SPDX-License-Identifier: MPL-2.0

use bevy::prelude::*;
use bevy::text::{FontSize, FontSource, Justify, LineBreak, TextLayout};
use bevy::ui::UiTransform;
use std::hash::{Hash, Hasher};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Align {
    Left,
    Center,
    Right,
}

#[derive(Clone, Debug)]
pub enum Item {
    Rect { x: f32, y: f32, w: f32, h: f32, c: Color },
    Frame { x: f32, y: f32, w: f32, h: f32, c: Color, t: f32 },
    Text { x: f32, y: f32, w: f32, s: String, size: f32, c: Color, a: Align, b: bool },
    Round { x: f32, y: f32, w: f32, h: f32, c: Color, r: f32, bc: Color, t: f32 },
    Line { a: Vec2, b: Vec2, c: Color, t: f32 },
    Disc { p: Vec2, r: f32, c: Color },
    Ring { p: Vec2, r: f32, c: Color, t: f32 },
}

#[derive(Clone, Debug)]
pub struct Canvas {
    pub items: Vec<Item>,
    pub size: Vec2,
    ofs: Vec2,
    k: f32,
    bk: f32,
}

impl Canvas {
    pub fn new(size: Vec2) -> Canvas {
        Canvas { items: Vec::new(), size, ofs: Vec2::ZERO, k: 1.0, bk: 1.0 }
    }

    pub fn scaled(real: Vec2) -> Canvas {
        let bk = crate::canvas::ui_scale(real).max(0.1);
        Canvas { items: Vec::new(), size: real / bk, ofs: Vec2::ZERO, k: 1.0, bk }
    }

    pub fn real_size(&self) -> Vec2 {
        self.size * self.bk
    }

    pub fn set_transform(&mut self, ofs: Vec2, k: f32) {
        self.ofs = ofs;
        self.k = k;
    }

    pub fn fit_design(&mut self, design: Vec2) -> f32 {
        let k = (self.size.x / design.x).min(self.size.y / design.y);
        self.set_transform((self.size - design * k) * 0.5, k);
        k
    }

    fn p(&self, x: f32, y: f32) -> Vec2 {
        (self.ofs + Vec2::new(x, y) * self.k) * self.bk
    }

    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: Color) {
        let p = self.p(x, y);
        self.items.push(Item::Rect { x: p.x, y: p.y, w: w * self.k * self.bk, h: h * self.k * self.bk, c });
    }

    pub fn frame(&mut self, x: f32, y: f32, w: f32, h: f32, c: Color, t: f32) {
        let p = self.p(x, y);
        self.items.push(Item::Frame { x: p.x, y: p.y, w: w * self.k * self.bk, h: h * self.k * self.bk, c, t: (t * self.k * self.bk).max(1.0) });
    }

    pub fn text(&mut self, x: f32, y: f32, w: f32, s: &str, size: f32, c: Color, a: Align) {
        self.text_b(x, y, w, s, size, c, a, false);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn text_b(&mut self, x: f32, y: f32, w: f32, s: &str, size: f32, c: Color, a: Align, b: bool) {
        if s.is_empty() {
            return;
        }
        let p = self.p(x, y);
        self.items.push(Item::Text { x: p.x, y: p.y, w: if w > 0.0 { w * self.k * self.bk } else { -1.0 }, s: s.to_string(), size: size * self.k * self.bk, c, a, b });
    }

    #[allow(clippy::too_many_arguments)]
    pub fn round(&mut self, x: f32, y: f32, w: f32, h: f32, c: Color, r: f32, bc: Color, t: f32) {
        let p = self.p(x, y);
        let k = self.k * self.bk;
        self.items.push(Item::Round { x: p.x, y: p.y, w: w * k, h: h * k, c, r: r * k, bc, t: if t > 0.0 { (t * k).max(1.0) } else { 0.0 } });
    }

    pub fn fit(&mut self, x: f32, y: f32, s: &str, a: Align, w: f32, size: f32, c: Color) {
        let mut sz = size;
        if w > 0.0 {
            let need = measure(s, size);
            if need > w {
                sz = (size * w / need).max(size * 0.6);
            }
        }
        self.text(x, y, w, s, sz, c, a);
    }

    pub fn line(&mut self, a: Vec2, b: Vec2, c: Color, t: f32) {
        let (a, b) = (self.p(a.x, a.y), self.p(b.x, b.y));
        self.items.push(Item::Line { a, b, c, t: (t * self.k * self.bk).max(1.0) });
    }

    pub fn polygon(&mut self, pts: &[Vec2], c: Color) {
        if pts.len() < 3 {
            return;
        }
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for p in pts {
            lo = lo.min(p.y);
            hi = hi.max(p.y);
        }
        let step = (((hi - lo) / 120.0).max(1.5)).min(4.0);
        let mut y = lo + step * 0.5;
        while y < hi {
            let mut xs: Vec<f32> = Vec::new();
            for i in 0..pts.len() {
                let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
                if (a.y <= y && b.y > y) || (b.y <= y && a.y > y) {
                    xs.push(a.x + (y - a.y) / (b.y - a.y) * (b.x - a.x));
                }
            }
            xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
            for pair in xs.chunks(2) {
                if pair.len() == 2 {
                    self.rect(pair[0], y - step * 0.5, pair[1] - pair[0], step + 0.6, c);
                }
            }
            y += step;
        }
    }

    pub fn disc(&mut self, p: Vec2, r: f32, c: Color) {
        let q = self.p(p.x, p.y);
        self.items.push(Item::Disc { p: q, r: r * self.k * self.bk, c });
    }

    pub fn ring(&mut self, p: Vec2, r: f32, c: Color, t: f32) {
        let q = self.p(p.x, p.y);
        self.items.push(Item::Ring { p: q, r: r * self.k * self.bk, c, t: (t * self.k * self.bk).max(1.0) });
    }

    pub fn hash(&self) -> u64 {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        let col = |h: &mut std::collections::hash_map::DefaultHasher, c: &Color| {
            let l = c.to_linear();
            for v in [l.red, l.green, l.blue, l.alpha] {
                v.to_bits().hash(h);
            }
        };
        for it in &self.items {
            match it {
                Item::Rect { x, y, w, h: hh, c } => {
                    (1u8, x.to_bits(), y.to_bits(), w.to_bits(), hh.to_bits()).hash(&mut h);
                    col(&mut h, c);
                }
                Item::Frame { x, y, w, h: hh, c, t } => {
                    (2u8, x.to_bits(), y.to_bits(), w.to_bits(), hh.to_bits(), t.to_bits()).hash(&mut h);
                    col(&mut h, c);
                }
                Item::Text { x, y, w, s, size, c, a, b } => {
                    (3u8, x.to_bits(), y.to_bits(), w.to_bits(), s, size.to_bits(), *a as u8, *b).hash(&mut h);
                    col(&mut h, c);
                }
                Item::Round { x, y, w, h: hh, c, r, bc, t } => {
                    (7u8, x.to_bits(), y.to_bits(), w.to_bits(), hh.to_bits(), r.to_bits(), t.to_bits()).hash(&mut h);
                    col(&mut h, c);
                    col(&mut h, bc);
                }
                Item::Line { a, b, c, t } => {
                    (4u8, a.x.to_bits(), a.y.to_bits(), b.x.to_bits(), b.y.to_bits(), t.to_bits()).hash(&mut h);
                    col(&mut h, c);
                }
                Item::Disc { p, r, c } => {
                    (5u8, p.x.to_bits(), p.y.to_bits(), r.to_bits()).hash(&mut h);
                    col(&mut h, c);
                }
                Item::Ring { p, r, c, t } => {
                    (6u8, p.x.to_bits(), p.y.to_bits(), r.to_bits(), t.to_bits()).hash(&mut h);
                    col(&mut h, c);
                }
            }
        }
        h.finish()
    }
}

pub fn measure(s: &str, size: f32) -> f32 {
    s.chars()
        .map(|ch| {
            size * match ch {
                'i' | 'l' | 'j' | '.' | ',' | ':' | ';' | '\'' | '|' | '!' | ' ' | 'I' | '(' | ')' | '[' | ']' | 'f' | 't' | 'r' => 0.34,
                'm' | 'w' | 'W' | 'M' | '%' | '@' => 0.92,
                'A'..='Z' | '0'..='9' | '#' | '-' | '+' | '=' | '<' | '>' | '▲' | '▼' | '◀' | '▶' => 0.66,
                _ => 0.58,
            }
        })
        .sum()
}

#[derive(Component)]
pub struct CanvasRoot;

#[derive(Component)]
pub struct CanvasNode;

#[derive(Resource, Default)]
pub struct CanvasFont(pub Handle<Font>, pub Handle<Font>);

#[derive(Resource, Default)]
pub struct CanvasState {
    pub hash: u64,
    pub root: Option<Entity>,
}

pub fn render(commands: &mut Commands, st: &mut CanvasState, font: &Handle<Font>, bold: &Handle<Font>, cam: Option<Entity>, cv: Option<&Canvas>, old: &[Entity]) {
    let h = cv.map_or(0, |c| c.hash());
    let Some(cv) = cv else {
        if st.hash != 0 {
            for e in old {
                commands.entity(*e).despawn();
            }
            st.hash = 0;
        }
        return;
    };
    if st.hash == h && st.root.is_some() {
        return;
    }
    for e in old {
        commands.entity(*e).despawn();
    }
    st.hash = h;
    let mut root = commands.spawn((
        Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), width: Val::Px(cv.real_size().x), height: Val::Px(cv.real_size().y), overflow: Overflow::clip(), ..default() },
        GlobalZIndex(100),
        CanvasRoot,
    ));
    if let Some(c) = cam {
        root.insert(UiTargetCamera(c));
    }
    let root = root.id();
    st.root = Some(root);
    for it in &cv.items {
        match it {
            Item::Rect { x, y, w, h, c } => {
                commands.spawn((abs(*x, *y, *w, *h), BackgroundColor(*c), ChildOf(root), CanvasNode));
            }
            Item::Frame { x, y, w, h, c, t } => {
                let mut n = abs(*x, *y, *w, *h);
                n.border = UiRect::all(Val::Px(*t));
                commands.spawn((n, BorderColor::all(*c), ChildOf(root), CanvasNode));
            }
            Item::Round { x, y, w, h, c, r, bc, t } => {
                let mut n = abs(*x, *y, *w, *h);
                n.border_radius = BorderRadius::all(Val::Px(*r));
                if *t > 0.0 {
                    n.border = UiRect::all(Val::Px(*t));
                }
                commands.spawn((n, BackgroundColor(*c), BorderColor::all(*bc), ChildOf(root), CanvasNode));
            }
            Item::Text { x, y, w, s, size, c, a, b } => {
                let top = *y - size * 0.93;
                let (justify, jc) = match a {
                    Align::Left => (Justify::Left, JustifyContent::FlexStart),
                    Align::Center => (Justify::Center, JustifyContent::Center),
                    Align::Right => (Justify::Right, JustifyContent::FlexEnd),
                };
                let mut n = Node { position_type: PositionType::Absolute, top: Val::Px(top), left: Val::Px(*x), justify_content: jc, ..default() };
                if *w > 0.0 {
                    n.width = Val::Px(*w);
                }
                let parent = commands.spawn((n, ChildOf(root), CanvasNode)).id();
                commands.spawn((
                    Text::new(s.clone()),
                    TextFont { font: FontSource::Handle(if *b { bold.clone() } else { font.clone() }), font_size: FontSize::Px(*size), ..default() },
                    TextColor(*c),
                    TextLayout { justify, linebreak: LineBreak::NoWrap },
                    ChildOf(parent),
                    CanvasNode,
                ));
            }
            Item::Line { a, b, c, t } => {
                let d = *b - *a;
                let len = d.length().max(0.5);
                let mid = (*a + *b) * 0.5;
                let mut n = abs(mid.x - len * 0.5, mid.y - t * 0.5, len, *t);
                n.left = Val::Px(mid.x - len * 0.5);
                commands.spawn((n, BackgroundColor(*c), UiTransform::from_rotation(Rot2::radians(d.y.atan2(d.x))), ChildOf(root), CanvasNode));
            }
            Item::Disc { p, r, c } => {
                let mut n = abs(p.x - r, p.y - r, r * 2.0, r * 2.0);
                n.border_radius = BorderRadius::MAX;
                commands.spawn((n, BackgroundColor(*c), ChildOf(root), CanvasNode));
            }
            Item::Ring { p, r, c, t } => {
                let mut n = abs(p.x - r, p.y - r, r * 2.0, r * 2.0);
                n.border_radius = BorderRadius::MAX;
                n.border = UiRect::all(Val::Px(*t));
                commands.spawn((n, BorderColor::all(*c), ChildOf(root), CanvasNode));
            }
        }
    }
}

fn abs(x: f32, y: f32, w: f32, h: f32) -> Node {
    Node { position_type: PositionType::Absolute, left: Val::Px(x), top: Val::Px(y), width: Val::Px(w.max(0.0)), height: Val::Px(h.max(0.0)), ..default() }
}
