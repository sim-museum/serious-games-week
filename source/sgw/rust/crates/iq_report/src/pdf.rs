// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::fmt::Write as _;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Font {
    Regular,
    Bold,
    Italic,
    BoldItalic,
}

impl Font {
    pub(crate) fn resource(self) -> &'static str {
        match self {
            Font::Regular => "F1",
            Font::Bold => "F2",
            Font::Italic => "F3",
            Font::BoldItalic => "F4",
        }
    }
    pub(crate) fn base(self) -> &'static str {
        match self {
            Font::Regular => "Helvetica",
            Font::Bold => "Helvetica-Bold",
            Font::Italic => "Helvetica-Oblique",
            Font::BoldItalic => "Helvetica-BoldOblique",
        }
    }
    pub(crate) const ALL: [Font; 4] = [Font::Regular, Font::Bold, Font::Italic, Font::BoldItalic];
}

const HELV: [u16; 95] = [
    278, 278, 355, 556, 556, 889, 667, 191, 333, 333, 389, 584, 278, 333, 278, 278,
    556, 556, 556, 556, 556, 556, 556, 556, 556, 556,
    278, 278, 584, 584, 584, 556, 1015,
    667, 667, 722, 722, 667, 611, 778, 722, 278, 500, 667, 556, 833, 722, 778, 667, 778, 722, 667, 611, 722, 667, 944,
    667, 667, 611,
    278, 278, 278, 469, 556, 333,
    556, 556, 500, 556, 556, 278, 556, 556, 222, 222, 500, 222, 833, 556, 556, 556, 556, 333, 500, 278, 556, 500, 722,
    500, 500, 500,
    334, 260, 334, 584,
];

const HELV_BOLD: [u16; 95] = [
    278, 333, 474, 556, 556, 889, 722, 238, 333, 333, 389, 584, 278, 333, 278, 278,
    556, 556, 556, 556, 556, 556, 556, 556, 556, 556,
    333, 333, 584, 584, 584, 611, 975,
    722, 722, 722, 722, 667, 611, 778, 722, 278, 556, 722, 611, 833, 722, 778, 667, 778, 722, 667, 611, 722, 667, 944,
    667, 667, 611,
    333, 278, 333, 584, 556, 333,
    556, 611, 556, 611, 556, 333, 611, 611, 278, 278, 556, 278, 889, 611, 611, 611, 611, 389, 556, 333, 611, 556, 778,
    556, 556, 500,
    389, 280, 389, 584,
];

fn transliterate(c: char) -> Option<&'static str> {
    Some(match c {
        'Ā' | 'Ă' | 'Ą' => "A",
        'ā' | 'ă' | 'ą' => "a",
        'Ć' | 'Ĉ' | 'Ċ' | 'Č' => "C",
        'ć' | 'ĉ' | 'ċ' | 'č' => "c",
        'Ď' | 'Đ' => "D",
        'ď' | 'đ' => "d",
        'Ē' | 'Ĕ' | 'Ė' | 'Ę' | 'Ě' => "E",
        'ē' | 'ĕ' | 'ė' | 'ę' | 'ě' => "e",
        'Ğ' | 'Ġ' | 'Ģ' | 'Ĝ' => "G",
        'ğ' | 'ġ' | 'ģ' | 'ĝ' => "g",
        'Ī' | 'Ĭ' | 'Į' | 'İ' | 'Ĩ' => "I",
        'ī' | 'ĭ' | 'į' | 'ı' | 'ĩ' => "i",
        'Ł' | 'Ĺ' | 'Ľ' | 'Ļ' => "L",
        'ł' | 'ĺ' | 'ľ' | 'ļ' => "l",
        'Ń' | 'Ň' | 'Ņ' => "N",
        'ń' | 'ň' | 'ņ' => "n",
        'Ō' | 'Ŏ' | 'Ő' => "O",
        'ō' | 'ŏ' | 'ő' => "o",
        'Œ' => "OE",
        'œ' => "oe",
        'Ř' | 'Ŕ' | 'Ŗ' => "R",
        'ř' | 'ŕ' | 'ŗ' => "r",
        'Ś' | 'Ş' | 'Ŝ' | 'Ș' => "S",
        'ś' | 'ş' | 'ŝ' | 'ș' => "s",
        'Ť' | 'Ţ' | 'Ț' => "T",
        'ť' | 'ţ' | 'ț' => "t",
        'Ū' | 'Ŭ' | 'Ů' | 'Ű' | 'Ų' | 'Ũ' => "U",
        'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' | 'ũ' => "u",
        'Ŵ' => "W",
        'ŵ' => "w",
        'Ŷ' => "Y",
        'ŷ' => "y",
        'Ź' | 'Ż' | 'Ž' => "Z",
        'ź' | 'ż' | 'ž' => "z",
        '\u{2212}' => "-",
        '\u{2190}' => "<-",
        '\u{2192}' => "->",
        '\u{2264}' => "<=",
        '\u{2265}' => ">=",
        '\u{00a0}' | '\u{2009}' | '\u{200a}' | '\u{202f}' | '\u{2002}' | '\u{2003}' => " ",
        '\u{200b}' | '\u{3164}' | '\u{feff}' => "",
        _ => return None,
    })
}

pub fn encode(s: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len());
    for c in s.chars() {
        let code = c as u32;
        match c {
            '\t' | '\n' | '\r' => out.push(b' '),
            _ if code < 32 || code == 127 => out.push(b' '),
            _ if code < 127 => out.push(code as u8),
            _ if (0xa1..=0xff).contains(&code) => out.push(code as u8),
            '\u{2018}' => out.push(0x91),
            '\u{2019}' => out.push(0x92),
            '\u{201c}' => out.push(0x93),
            '\u{201d}' => out.push(0x94),
            '\u{2022}' => out.push(0x95),
            '\u{2013}' => out.push(0x96),
            '\u{2014}' => out.push(0x97),
            '\u{2026}' => out.push(0x85),
            '\u{20ac}' => out.push(0x80),
            '\u{2122}' => out.push(0x99),
            _ => match transliterate(c) {
                Some(t) => out.extend_from_slice(t.as_bytes()),
                None => out.push(b'?'),
            },
        }
    }
    out
}

fn byte_width(font: Font, b: u8) -> u16 {
    let table = match font {
        Font::Regular | Font::Italic => &HELV,
        Font::Bold | Font::BoldItalic => &HELV_BOLD,
    };
    match b {
        32..=126 => table[(b - 32) as usize],
        0x91 | 0x92 => 222,
        0x93 | 0x94 => 333,
        0x95 => 350,
        0x96 => 556,
        0x97 | 0x85 | 0x99 => 1000,
        0xc0..=0xc5 => table[(b'A' - 32) as usize],
        0xc6 => 1000,
        0xc7 => table[(b'C' - 32) as usize],
        0xc8..=0xcb => table[(b'E' - 32) as usize],
        0xcc..=0xcf => 278,
        0xd1 => table[(b'N' - 32) as usize],
        0xd2..=0xd6 | 0xd8 => table[(b'O' - 32) as usize],
        0xd9..=0xdc => table[(b'U' - 32) as usize],
        0xe0..=0xe5 | 0xe8..=0xeb | 0xf2..=0xf6 | 0xf8..=0xfc => 556,
        0xe7 => table[(b'c' - 32) as usize],
        0xec..=0xef => 278,
        0xe6 => 889,
        _ => 556,
    }
}

pub fn suit_of(c: char) -> Option<usize> {
    match c {
        '\u{2660}' | '\u{2664}' => Some(0),
        '\u{2665}' | '\u{2661}' => Some(1),
        '\u{2666}' | '\u{2662}' => Some(2),
        '\u{2663}' | '\u{2667}' => Some(3),
        _ => None,
    }
}

pub fn text_width(font: Font, size: f64, s: &str) -> f64 {
    encode(s).iter().map(|&b| byte_width(font, b) as f64).sum::<f64>() * size / 1000.0
}

pub fn pdf_string(s: &str) -> String {
    let mut o = String::from("(");
    for b in encode(s) {
        match b {
            b'\\' | b'(' | b')' => {
                o.push('\\');
                o.push(b as char);
            }
            32..=126 => o.push(b as char),
            _ => {
                let _ = write!(o, "\\{b:03o}");
            }
        }
    }
    o.push(')');
    o
}

fn num(v: f64) -> String {
    let r = (v * 100.0).round() / 100.0;
    if r == r.trunc() { format!("{}", r as i64) } else { format!("{r:.2}").trim_end_matches('0').to_string() }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgb(pub f64, pub f64, pub f64);

impl Rgb {
    pub const BLACK: Rgb = Rgb(0.0, 0.0, 0.0);
    pub const WHITE: Rgb = Rgb(1.0, 1.0, 1.0);
    pub const GREY: Rgb = Rgb(0.4, 0.4, 0.4);
}

#[derive(Clone, Debug, Default)]
pub struct Canvas {
    pub(crate) ops: String,
    pub(crate) suits: Option<[Rgb; 4]>,
}

const KAPPA: f64 = 0.552_284_75;

impl Canvas {
    fn op(&mut self, s: &str) {
        self.ops.push_str(s);
        self.ops.push('\n');
    }
    pub fn save(&mut self) {
        self.op("q");
    }
    pub fn restore(&mut self) {
        self.op("Q");
    }
    pub fn fill_colour(&mut self, c: Rgb) {
        self.op(&format!("{} {} {} rg", num(c.0), num(c.1), num(c.2)));
    }
    pub fn stroke_colour(&mut self, c: Rgb) {
        self.op(&format!("{} {} {} RG", num(c.0), num(c.1), num(c.2)));
    }
    pub fn line_width(&mut self, w: f64) {
        self.op(&format!("{} w", num(w)));
    }
    pub fn move_to(&mut self, x: f64, y: f64) {
        self.op(&format!("{} {} m", num(x), num(y)));
    }
    pub fn line_to(&mut self, x: f64, y: f64) {
        self.op(&format!("{} {} l", num(x), num(y)));
    }
    pub fn close(&mut self) {
        self.op("h");
    }
    pub fn stroke(&mut self) {
        self.op("S");
    }
    pub fn fill(&mut self) {
        self.op("f");
    }
    pub fn fill_stroke(&mut self) {
        self.op("B");
    }
    pub fn rect(&mut self, x: f64, y: f64, w: f64, h: f64) {
        self.op(&format!("{} {} {} {} re", num(x), num(y), num(w), num(h)));
    }
    pub fn line(&mut self, x0: f64, y0: f64, x1: f64, y1: f64) {
        self.move_to(x0, y0);
        self.line_to(x1, y1);
        self.stroke();
    }
    pub fn circle(&mut self, cx: f64, cy: f64, r: f64) {
        let k = r * KAPPA;
        self.move_to(cx + r, cy);
        self.op(&format!("{} {} {} {} {} {} c", num(cx + r), num(cy + k), num(cx + k), num(cy + r), num(cx), num(cy + r)));
        self.op(&format!("{} {} {} {} {} {} c", num(cx - k), num(cy + r), num(cx - r), num(cy + k), num(cx - r), num(cy)));
        self.op(&format!("{} {} {} {} {} {} c", num(cx - r), num(cy - k), num(cx - k), num(cy - r), num(cx), num(cy - r)));
        self.op(&format!("{} {} {} {} {} {} c", num(cx + k), num(cy - r), num(cx + r), num(cy - k), num(cx + r), num(cy)));
        self.close();
    }
    pub fn curve_to(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, x3: f64, y3: f64) {
        self.op(&format!("{} {} {} {} {} {} c", num(x1), num(y1), num(x2), num(y2), num(x3), num(y3)));
    }
    pub fn text(&mut self, x: f64, y: f64, font: Font, size: f64, s: &str) {
        if s.is_empty() {
            return;
        }
        if !s.chars().any(|c| suit_of(c).is_some()) {
            self.op(&format!("BT /{} {} Tf {} {} Td {} Tj ET", font.resource(), num(size), num(x), num(y), pdf_string(s)));
            return;
        }
        let mut cx = x;
        let mut run = String::new();
        let advance = text_width(font, size, "?");
        for ch in s.chars() {
            match suit_of(ch) {
                Some(k) => {
                    if !run.is_empty() {
                        self.op(&format!("BT /{} {} Tf {} {} Td {} Tj ET", font.resource(), num(size), num(cx), num(y), pdf_string(&run)));
                        cx += text_width(font, size, &run);
                        run.clear();
                    }
                    self.suit(k, cx + (advance - 0.6 * size) / 2.0, y, size);
                    cx += advance;
                }
                None => run.push(ch),
            }
        }
        if !run.is_empty() {
            self.op(&format!("BT /{} {} Tf {} {} Td {} Tj ET", font.resource(), num(size), num(cx), num(y), pdf_string(&run)));
        }
    }
    pub fn suit_ink(&self, k: usize) -> Option<Rgb> {
        match self.suits {
            Some(t) => t.get(k).copied(),
            None => (k == 1 || k == 2).then_some(Rgb(0.82, 0.08, 0.08)),
        }
    }
    pub fn suit(&mut self, k: usize, x: f64, y: f64, size: f64) {
        let p = |u: f64, v: f64| (x + u * size, y + v * size);
        let own = self.suit_ink(k);
        self.save();
        if let Some(c) = own {
            self.fill_colour(c);
        }
        let c = |c: &mut Canvas, a: (f64, f64), b: (f64, f64), e: (f64, f64)| {
            let (a, b, e) = (p(a.0, a.1), p(b.0, b.1), p(e.0, e.1));
            c.curve_to(a.0, a.1, b.0, b.1, e.0, e.1);
        };
        match k {
            0 => {
                let s = p(0.30, 0.70);
                self.move_to(s.0, s.1);
                c(self, (0.20, 0.55), (0.02, 0.45), (0.02, 0.30));
                c(self, (0.02, 0.18), (0.10, 0.12), (0.17, 0.12));
                c(self, (0.23, 0.12), (0.28, 0.15), (0.30, 0.20));
                c(self, (0.32, 0.15), (0.37, 0.12), (0.43, 0.12));
                c(self, (0.50, 0.12), (0.58, 0.18), (0.58, 0.30));
                c(self, (0.58, 0.45), (0.40, 0.55), (0.30, 0.70));
                self.close();
                self.stem(&p);
            }
            1 => {
                let s = p(0.30, 0.02);
                self.move_to(s.0, s.1);
                c(self, (0.20, 0.17), (0.02, 0.30), (0.02, 0.47));
                c(self, (0.02, 0.60), (0.10, 0.68), (0.17, 0.68));
                c(self, (0.23, 0.68), (0.28, 0.64), (0.30, 0.58));
                c(self, (0.32, 0.64), (0.37, 0.68), (0.43, 0.68));
                c(self, (0.50, 0.68), (0.58, 0.60), (0.58, 0.47));
                c(self, (0.58, 0.30), (0.40, 0.17), (0.30, 0.02));
                self.close();
            }
            2 => {
                let pts = [p(0.30, 0.0), p(0.54, 0.35), p(0.30, 0.70), p(0.06, 0.35)];
                self.move_to(pts[0].0, pts[0].1);
                for q in &pts[1..] {
                    self.line_to(q.0, q.1);
                }
                self.close();
            }
            _ => {
                let r = 0.135 * size;
                for (u, v) in [(0.30, 0.55), (0.155, 0.33), (0.445, 0.33)] {
                    let q = p(u, v);
                    self.circle(q.0, q.1, r);
                }
                let q = p(0.30, 0.38);
                self.circle(q.0, q.1, 0.09 * size);
                self.stem(&p);
            }
        }
        self.fill();
        self.restore();
    }
    fn stem(&mut self, p: &dyn Fn(f64, f64) -> (f64, f64)) {
        let (a, b, c) = (p(0.30, 0.30), p(0.40, 0.0), p(0.20, 0.0));
        self.move_to(a.0, a.1);
        self.line_to(b.0, b.1);
        self.line_to(c.0, c.1);
        self.close();
    }
    pub fn text_centred(&mut self, cx: f64, y: f64, font: Font, size: f64, s: &str) {
        let w = text_width(font, size, s);
        self.text(cx - w / 2.0, y, font, size, s);
    }
    pub fn text_right(&mut self, rx: f64, y: f64, font: Font, size: f64, s: &str) {
        let w = text_width(font, size, s);
        self.text(rx - w, y, font, size, s);
    }
}

#[derive(Clone, Debug, Default)]
pub struct Info {
    pub title: String,
    pub subject: String,
    pub creator: String,
}

pub fn assemble(pages: &[Canvas], width: f64, height: f64, info: &Info) -> Vec<u8> {
    let mut objects: Vec<Vec<u8>> = vec![];
    let n_fonts = Font::ALL.len();
    let first_page = 3 + n_fonts + 1;
    objects.push(b"<< /Type /Catalog /Pages 2 0 R >>".to_vec());
    let kids: Vec<String> = (0..pages.len()).map(|i| format!("{} 0 R", first_page + 2 * i)).collect();
    objects.push(format!("<< /Type /Pages /Count {} /Kids [{}] >>", pages.len(), kids.join(" ")).into_bytes());
    for f in Font::ALL {
        objects.push(format!("<< /Type /Font /Subtype /Type1 /BaseFont /{} /Encoding /WinAnsiEncoding >>", f.base()).into_bytes());
    }
    let mut info_d = format!("<< /Title {} /Producer (iq_report)", pdf_string(&info.title));
    if !info.subject.is_empty() {
        info_d.push_str(&format!(" /Subject {}", pdf_string(&info.subject)));
    }
    if !info.creator.is_empty() {
        info_d.push_str(&format!(" /Creator {}", pdf_string(&info.creator)));
    }
    info_d.push_str(" >>");
    objects.push(info_d.into_bytes());
    let fonts: Vec<String> = Font::ALL.iter().enumerate().map(|(i, f)| format!("/{} {} 0 R", f.resource(), 3 + i)).collect();
    for (i, p) in pages.iter().enumerate() {
        let contents = first_page + 2 * i + 1;
        objects.push(
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {} {}] /Resources << /Font << {} >> >> /Contents {contents} 0 R >>",
                num(width),
                num(height),
                fonts.join(" ")
            )
            .into_bytes(),
        );
        let mut s = format!("<< /Length {} >>\nstream\n", p.ops.len()).into_bytes();
        s.extend_from_slice(p.ops.as_bytes());
        s.extend_from_slice(b"\nendstream");
        objects.push(s);
    }
    let mut out: Vec<u8> = b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n".to_vec();
    let mut offsets = vec![];
    for (i, o) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n", i + 1).as_bytes());
        out.extend_from_slice(o);
        out.extend_from_slice(b"\nendobj\n");
    }
    let xref = out.len();
    out.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).as_bytes());
    for o in offsets {
        out.extend_from_slice(format!("{o:010} 00000 n \n").as_bytes());
    }
    out.extend_from_slice(
        format!("trailer\n<< /Size {} /Root 1 0 R /Info {} 0 R >>\nstartxref\n{xref}\n%%EOF\n", objects.len() + 1, 3 + n_fonts).as_bytes(),
    );
    out
}
