// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub mod check;
pub mod diagram;
pub mod diagram_bridge;
pub mod diagram_poker;
pub mod flow;
pub mod pdf;

pub use diagram::{Diagram, GoMark, MarkStyle, Stone};
pub use diagram_bridge::{Auction, BridgeDeal, CardMark, CardStyle};
pub use diagram_poker::{Chart, ChartKind, EquityBar, PokerSeat, PokerTable, Series};
pub use flow::{Flow, FlowNode, FlowRow, Tone};
use pdf::{Canvas, Font, Rgb, text_width};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PageSize {
    #[default]
    A4,
    Letter,
}

impl PageSize {
    pub fn points(self) -> (f64, f64) {
        match self {
            PageSize::A4 => (595.28, 841.89),
            PageSize::Letter => (612.0, 792.0),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Meta {
    pub title: String,
    pub rows: Vec<(String, String)>,
    pub page: PageSize,
    pub creator: String,
}

impl Meta {
    pub fn new(title: impl Into<String>) -> Meta {
        Meta { title: title.into(), ..Meta::default() }
    }
    pub fn row(mut self, label: impl Into<String>, value: impl Into<String>) -> Meta {
        self.rows.push((label.into(), value.into()));
        self
    }
    pub fn page(mut self, p: PageSize) -> Meta {
        self.page = p;
        self
    }
    pub fn creator(mut self, c: impl Into<String>) -> Meta {
        self.creator = c.into();
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Block {
    Heading(String),
    Text(String, Font, f64),
    Figure(Diagram, String),
    PageBreak,
    Table(Vec<String>, Vec<Vec<String>>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    pub meta: Meta,
    blocks: Vec<Block>,
    suits: Option<[pdf::Rgb; 4]>,
}

const MARGIN: f64 = 50.0;
const HEADER: f64 = 28.0;
const FOOTER: f64 = 30.0;
const BODY: f64 = 10.0;
const LEAD: f64 = 1.32;
pub const DIAGRAM_SIDE: f64 = 220.0;
const CAPTION: f64 = 9.5;

impl Report {
    pub fn new(meta: Meta) -> Report {
        Report { meta, blocks: vec![], suits: None }
    }

    pub fn suit_colours(mut self, c: [pdf::Rgb; 4]) -> Report {
        self.suits = Some(c);
        self
    }

    pub fn add_heading(mut self, text: impl Into<String>) -> Report {
        self.blocks.push(Block::Heading(text.into()));
        self
    }

    pub fn add_move_text(mut self, text: impl Into<String>) -> Report {
        self.blocks.push(Block::Text(text.into(), Font::Bold, BODY));
        self
    }

    pub fn add_comment(mut self, text: impl Into<String>) -> Report {
        self.blocks.push(Block::Text(text.into(), Font::Italic, BODY));
        self
    }

    pub fn add_byline(mut self, text: impl Into<String>) -> Report {
        self.blocks.push(Block::Text(text.into(), Font::Italic, BODY * 0.82));
        self
    }

    pub fn add_text(mut self, text: impl Into<String>) -> Report {
        self.blocks.push(Block::Text(text.into(), Font::Regular, BODY));
        self
    }

    pub fn add_diagram(mut self, d: Diagram, caption: impl Into<String>) -> Report {
        self.blocks.push(Block::Figure(d, caption.into()));
        self
    }

    pub fn add_table(mut self, header: Vec<String>, rows: Vec<Vec<String>>) -> Report {
        self.blocks.push(Block::Table(header, rows));
        self
    }

    pub fn add_page_break(mut self) -> Report {
        self.blocks.push(Block::PageBreak);
        self
    }

    pub fn diagrams(&self) -> usize {
        self.blocks.iter().filter(|b| matches!(b, Block::Figure(..))).count()
    }

    pub fn write(&self, path: impl AsRef<std::path::Path>) -> std::io::Result<()> {
        std::fs::write(path, self.to_bytes())
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let (w, h) = self.meta.page.points();
        let pages = self.layout(w, h);
        let info = pdf::Info { title: self.meta.title.clone(), subject: String::new(), creator: self.meta.creator.clone() };
        pdf::assemble(&pages, w, h, &info)
    }

    fn layout(&self, w: f64, h: f64) -> Vec<Canvas> {
        let mut l = Layout { pages: vec![Canvas::default()], y: h - MARGIN - HEADER, top: h - MARGIN - HEADER, bottom: MARGIN + FOOTER, left: MARGIN, width: w - 2.0 * MARGIN };
        l.page().suits = self.suits;
        l.title_block(&self.meta);
        for b in &self.blocks {
            match b {
                Block::Heading(t) => l.heading(t),
                Block::Text(t, f, s) => l.paragraph(t, *f, *s, 4.0),
                Block::Figure(d, cap) => l.figure(d, cap),
                Block::PageBreak => l.new_page(),
                Block::Table(h, r) => l.table(h, r),
            }
        }
        let n = l.pages.len();
        for (i, p) in l.pages.iter_mut().enumerate() {
            p.save();
            p.fill_colour(Rgb::GREY);
            p.text(MARGIN, h - MARGIN + 6.0, Font::Regular, 8.0, &self.meta.title);
            if !self.meta.creator.is_empty() {
                p.text_right(w - MARGIN, h - MARGIN + 6.0, Font::Regular, 8.0, &self.meta.creator);
            }
            p.stroke_colour(Rgb(0.75, 0.75, 0.75));
            p.line_width(0.5);
            p.line(MARGIN, h - MARGIN + 2.0, w - MARGIN, h - MARGIN + 2.0);
            p.line(MARGIN, MARGIN + 14.0, w - MARGIN, MARGIN + 14.0);
            p.text_centred(w / 2.0, MARGIN, Font::Regular, 8.0, &format!("Page {} of {n}", i + 1));
            p.restore();
        }
        l.pages
    }
}

struct Layout {
    pages: Vec<Canvas>,
    y: f64,
    top: f64,
    bottom: f64,
    left: f64,
    width: f64,
}

pub fn wrap(text: &str, font: Font, size: f64, width: f64) -> Vec<String> {
    let mut out = vec![];
    for para in text.split('\n') {
        let mut line = String::new();
        for word in para.split_whitespace() {
            let cand = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if text_width(font, size, &cand) <= width {
                line = cand;
                continue;
            }
            if !line.is_empty() {
                out.push(std::mem::take(&mut line));
            }
            let mut w = String::new();
            for ch in word.chars() {
                w.push(ch);
                if text_width(font, size, &w) > width && w.chars().count() > 1 {
                    let last = w.pop().unwrap();
                    out.push(std::mem::take(&mut w));
                    w.push(last);
                }
            }
            line = w;
        }
        out.push(line);
    }
    out
}

impl Layout {
    fn page(&mut self) -> &mut Canvas {
        self.pages.last_mut().expect("a page")
    }

    fn new_page(&mut self) {
        let suits = self.page().suits;
        self.pages.push(Canvas { suits, ..Canvas::default() });
        self.y = self.top;
    }

    fn at_top(&self) -> bool {
        (self.y - self.top).abs() < 0.5
    }

    fn room(&mut self, need: f64) {
        if self.y - need < self.bottom && !self.at_top() {
            self.new_page();
        }
    }

    fn title_block(&mut self, m: &Meta) {
        let size = 17.0;
        for line in wrap(&m.title, Font::Bold, size, self.width) {
            self.y -= size;
            let (x, y) = (self.left, self.y);
            self.page().fill_colour(Rgb::BLACK);
            self.page().text(x, y, Font::Bold, size, &line);
            self.y -= 5.0;
        }
        self.y -= 4.0;
        let label_w = m.rows.iter().map(|(l, _)| text_width(Font::Bold, BODY, l)).fold(0.0, f64::max) + 10.0;
        for (label, value) in &m.rows {
            let lines = wrap(value, Font::Regular, BODY, self.width - label_w);
            for (i, line) in lines.iter().enumerate() {
                self.room(BODY * LEAD);
                self.y -= BODY * LEAD;
                let (x, y) = (self.left, self.y);
                let p = self.page();
                p.fill_colour(Rgb::BLACK);
                if i == 0 {
                    p.text(x, y + 2.0, Font::Bold, BODY, label);
                }
                p.text(x + label_w, y + 2.0, Font::Regular, BODY, line);
            }
        }
        self.y -= 10.0;
    }

    fn heading(&mut self, t: &str) {
        let size = 13.0;
        self.room(size * LEAD + 6.0 + 3.0 * BODY * LEAD);
        self.y -= 6.0 + size;
        let (x, y) = (self.left, self.y);
        self.page().fill_colour(Rgb(0.1, 0.2, 0.45));
        self.page().text(x, y, Font::Bold, size, t);
        self.y -= 6.0;
    }

    fn paragraph(&mut self, t: &str, font: Font, size: f64, after: f64) {
        let colour = if font == Font::Italic { Rgb(0.2, 0.2, 0.2) } else { Rgb::BLACK };
        for line in wrap(t, font, size, self.width) {
            self.room(size * LEAD);
            self.y -= size * LEAD;
            let (x, y) = (self.left, self.y + size * (LEAD - 1.0));
            let p = self.page();
            p.fill_colour(colour);
            p.text(x, y, font, size, &line);
        }
        self.y -= after;
    }

    fn table(&mut self, header: &[String], rows: &[Vec<String>]) {
        let size = BODY * 0.95;
        let lead = size * LEAD;
        let gap = 10.0;
        let n = header.len().max(rows.iter().map(|r| r.len()).max().unwrap_or(0));
        if n == 0 {
            return;
        }
        let mut want = vec![0.0f64; n];
        for (i, cell) in header.iter().enumerate() {
            want[i] = want[i].max(text_width(Font::Bold, size, cell));
        }
        for r in rows {
            for (i, cell) in r.iter().enumerate() {
                want[i] = want[i].max(text_width(Font::Regular, size, cell));
            }
        }
        let room = self.width - gap * (n as f64 - 1.0);
        let total: f64 = want.iter().sum();
        let widths: Vec<f64> = if total <= room {
            want.clone()
        } else {
            let fair = room / n as f64;
            let narrow: f64 = want.iter().filter(|w| **w <= fair).sum();
            let wide: f64 = want.iter().filter(|w| **w > fair).sum();
            let shared: Vec<f64> = want.iter().map(|w| if *w <= fair { *w } else { (room - narrow) * w / wide.max(1.0) }).collect();
            let mut word = vec![0.0f64; n];
            for r in rows.iter().chain(std::iter::once(&header.to_vec())) {
                for (i, cell) in r.iter().enumerate() {
                    for w in cell.split_whitespace() {
                        word[i] = word[i].max(text_width(Font::Bold, size, w) + 1.0);
                    }
                }
            }
            let need: f64 = shared.iter().zip(&word).map(|(s, w)| (w - s).max(0.0)).sum();
            let spare: f64 = shared.iter().zip(&word).map(|(s, w)| (s - w).max(0.0)).sum();
            if need > 0.0 && spare >= need {
                shared.iter().zip(&word).map(|(s, w)| if s < w { *w } else { s - (s - w) * need / spare }).collect()
            } else {
                shared
            }
        };
        let lines_of = |cells: &[String], font: Font| -> Vec<Vec<String>> {
            (0..n).map(|i| wrap(cells.get(i).map(String::as_str).unwrap_or(""), font, size, widths[i].max(8.0))).collect()
        };
        let head = lines_of(header, Font::Bold);
        let head_h = head.iter().map(Vec::len).max().unwrap_or(0) as f64 * lead;
        let draw_row = |l: &mut Layout, cells: &[Vec<String>], font: Font| {
            let h = cells.iter().map(Vec::len).max().unwrap_or(0) as f64 * lead;
            let mut cx = l.left;
            for (i, col) in cells.iter().enumerate() {
                for (k, line) in col.iter().enumerate() {
                    let y = l.y - (k as f64 + 1.0) * lead + size * (LEAD - 1.0);
                    let p = l.page();
                    p.fill_colour(Rgb::BLACK);
                    p.text(cx, y, font, size, line);
                }
                cx += widths[i] + gap;
            }
            l.y -= h;
        };
        let rule = |l: &mut Layout| {
            let (x0, x1, y) = (l.left, l.left + widths.iter().sum::<f64>() + gap * (n as f64 - 1.0), l.y - 1.5);
            let p = l.page();
            p.stroke_colour(Rgb(0.6, 0.6, 0.6));
            p.line_width(0.5);
            p.line(x0, y, x1, y);
            l.y -= 3.0;
        };
        let has_head = header.iter().any(|h| !h.is_empty());
        self.y -= 2.0;
        self.room(head_h + 3.0 + 2.0 * lead);
        if has_head {
            draw_row(self, &head, Font::Bold);
            rule(self);
        }
        for r in rows {
            let cells = lines_of(r, Font::Regular);
            let h = cells.iter().map(Vec::len).max().unwrap_or(0) as f64 * lead;
            if self.y - h < self.bottom && !self.at_top() {
                self.new_page();
                if has_head {
                    draw_row(self, &head, Font::Bold);
                    rule(self);
                }
            }
            draw_row(self, &cells, Font::Regular);
        }
        self.y -= 6.0;
    }

    fn figure(&mut self, d: &Diagram, caption: &str) {
        if let Some(ratio) = d.wide_ratio() {
            return self.wide_figure(d, caption, ratio);
        }
        let side = DIAGRAM_SIDE.min(self.width);
        let gap = 14.0;
        let side_w = self.width - side - gap;
        let lead = CAPTION * LEAD;
        let max_side_lines = ((side - 4.0) / lead).floor().max(0.0) as usize;
        let mut beside: Vec<String> = vec![];
        let mut rest = String::new();
        if side_w > 80.0 {
            let mut paras = caption.split('\n').peekable();
            while let Some(para) = paras.next() {
                let lines = wrap(para, Font::Regular, CAPTION, side_w);
                if beside.len() + lines.len() <= max_side_lines {
                    beside.extend(lines);
                    continue;
                }
                let room = max_side_lines - beside.len();
                let words: Vec<&str> = para.split_whitespace().collect();
                let (mut taken, mut n) = (0usize, 0usize);
                while n < room && taken < words.len() {
                    let mut line = String::new();
                    while taken < words.len() {
                        let cand = if line.is_empty() { words[taken].to_string() } else { format!("{line} {}", words[taken]) };
                        if text_width(Font::Regular, CAPTION, &cand) > side_w && !line.is_empty() {
                            break;
                        }
                        line = cand;
                        taken += 1;
                    }
                    beside.push(line);
                    n += 1;
                }
                let mut r = vec![words[taken..].join(" ")];
                r.extend(paras.by_ref().map(String::from));
                rest = r.join("\n");
                break;
            }
        } else {
            rest = caption.to_string();
        }
        let below = if rest.trim().is_empty() { vec![] } else { wrap(&rest, Font::Regular, CAPTION, self.width) };
        let need = side + 8.0 + below.len() as f64 * lead + 10.0;
        self.room(need);
        let top = self.y - 4.0;
        let (x, y0) = (self.left, top - side);
        d.draw(self.page(), x, y0, side);
        let tx = self.left + side + gap;
        for (i, line) in beside.iter().enumerate() {
            let y = top - CAPTION - i as f64 * lead;
            let p = self.page();
            p.fill_colour(Rgb::BLACK);
            p.text(tx, y, Font::Regular, CAPTION, line);
        }
        self.y = y0 - 8.0;
        for line in below {
            self.y -= lead;
            let (lx, ly) = (self.left, self.y + 2.0);
            let p = self.page();
            p.fill_colour(Rgb::BLACK);
            p.text(lx, ly, Font::Regular, CAPTION, &line);
        }
        self.y -= 10.0;
    }
}
