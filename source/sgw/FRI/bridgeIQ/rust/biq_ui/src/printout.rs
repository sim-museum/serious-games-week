// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::models::*;

pub struct PrintData {
    pub board_no: i64,
    pub dealer: Seat,
    pub vul: Vulnerability,
    pub hands: [Vec<Card>; 4],
    pub contract: Option<Contract>,
    pub result: String,
    pub banner: String,
    pub auction: Vec<Bid>,
    pub tricks: Vec<Trick>,
    pub remark: String,
    pub legacy: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct PrintOpts {
    pub diagram: bool,
    pub header: bool,
    pub contract: bool,
    pub auction: bool,
    pub tricks: bool,
    pub remark: bool,
}

impl Default for PrintOpts {
    fn default() -> Self {
        PrintOpts { diagram: true, header: true, contract: true, auction: true, tricks: true, remark: false }
    }
}

const SYM: [&str; 4] = ["♠", "♥", "♦", "♣"];

fn colour(d: &PrintData, suit: usize) -> &'static str {
    if d.legacy {
        ["#000000", "#d23b3b", "#d23b3b", "#000000"][suit]
    } else {
        ["#000000", "#d23b3b", "#0000cc", "#006400"][suit]
    }
}

fn groups(cards: &[Card]) -> [Vec<char>; 4] {
    let mut g: [Vec<char>; 4] = Default::default();
    for c in cards {
        g[c.suit as usize].push(rank_to_char(c.rank));
    }
    g
}

fn hand_block(d: &PrintData, seat_char: char, cards: &[Card]) -> String {
    if cards.is_empty() {
        return format!("<div style='font-family: monospace;'><b>{seat_char}</b><br>— — — —</div>");
    }
    let g = groups(cards);
    let mut rows = String::new();
    for sv in 0..4 {
        let ranks = if g[sv].is_empty() { "—".to_string() } else { g[sv].iter().map(|c| c.to_string()).collect::<Vec<_>>().join(" ") };
        rows.push_str(&format!("<div><span style='color:{}'>{}</span>&nbsp;{}</div>", colour(d, sv), SYM[sv], ranks));
    }
    format!("<div style='font-family: monospace; line-height: 1.3;'><b>{seat_char}</b><br>{rows}</div>")
}

fn diagram(d: &PrintData) -> String {
    let cell = |s: usize| hand_block(d, seat_to_char(s as Seat), &d.hands[s]);
    let (n, e, s, w) = (cell(0), cell(1), cell(2), cell(3));
    format!(
        "<table cellpadding='8' cellspacing='0' style='border-collapse: collapse; width: 100%; margin: 6px 0 12px 0;'><tr><td></td><td style='text-align: center;'>{n}</td><td></td></tr><tr><td>{w}</td><td></td><td>{e}</td></tr><tr><td></td><td style='text-align: center;'>{s}</td><td></td></tr></table>"
    )
}

fn compact(d: &PrintData) -> String {
    let mut lines = String::new();
    for seat in 0..4usize {
        if d.hands[seat].is_empty() {
            continue;
        }
        let g = groups(&d.hands[seat]);
        let bits: Vec<String> = (0..4)
            .map(|sv| {
                let ranks = if g[sv].is_empty() { "—".to_string() } else { g[sv].iter().map(|c| c.to_string()).collect::<String>() };
                format!("<span style='color:{}'>{}</span>{}", colour(d, sv), SYM[sv], ranks)
            })
            .collect();
        lines.push_str(&format!("<div style='font-family: monospace;'><b>{}:</b> {}</div>", seat_to_char(seat as Seat), bits.join(" &nbsp; ")));
    }
    format!("<div style='margin: 6px 0 12px 0;'>{lines}</div>")
}

fn header(d: &PrintData) -> String {
    let vul = match d.vul {
        Vulnerability::None => "None",
        Vulnerability::NS => "NS",
        Vulnerability::EW => "EW",
        Vulnerability::Both => "Both",
    };
    format!("<h2 style='margin: 0 0 4px 0;'>Board {}</h2><p style='margin: 0 0 12px 0; color: #444;'>Dealer: <b>{}</b> &nbsp; Vulnerability: <b>{}</b></p>", d.board_no, seat_to_char(d.dealer), vul)
}

fn contract_html(d: &PrintData) -> String {
    let Some(c) = &d.contract else { return "<p><b>Contract:</b> Passed out</p>".into() };
    let mut bits = vec![format!("<b>Contract:</b> {} by {}", c.to_str(), seat_to_char(c.declarer))];
    if !d.result.is_empty() {
        bits.push(format!("<b>Result:</b> {}", d.result));
    }
    if !d.banner.is_empty() {
        bits.push(format!("<i>{}</i>", d.banner));
    }
    format!("<p style='margin: 8px 0;'>{}</p>", bits.join(" &nbsp; • &nbsp; "))
}

fn bid_html(d: &PrintData, b: &Bid) -> String {
    if b.is_pass {
        return "Pass".into();
    }
    if b.is_double {
        return "X".into();
    }
    if b.is_redouble {
        return "XX".into();
    }
    match b.suit {
        Some(NOTRUMP) => format!("{}NT", b.level),
        Some(s) => format!("{}<span style='color:{}'>{}</span>", b.level, colour(d, s as usize), SYM[s as usize]),
        None => String::new(),
    }
}

fn auction_html(d: &PrintData) -> String {
    let mut rows = String::from("<table cellpadding='4' cellspacing='0' style='border-collapse: collapse; margin: 8px 0;'><tr style='background:#e0e0e0;'>");
    for c in ['N', 'E', 'S', 'W'] {
        rows.push_str(&format!("<th>{c}</th>"));
    }
    rows.push_str("</tr>");
    let mut cells: Vec<String> = vec!["—".to_string(); d.dealer as usize];
    for b in &d.auction {
        cells.push(bid_html(d, b));
    }
    while cells.len() % 4 != 0 {
        cells.push(String::new());
    }
    rows.push_str("<tr>");
    for (i, c) in cells.iter().enumerate() {
        if i > 0 && i % 4 == 0 {
            rows.push_str("</tr><tr>");
        }
        rows.push_str(&format!("<td style='border: 1px solid #aaa; padding: 2px 10px; text-align: center;'>{c}</td>"));
    }
    rows.push_str("</tr></table>");
    format!("<div><b>Auction</b>{rows}</div>")
}

fn card_html(d: &PrintData, c: &Card) -> String {
    format!("<span style='color:{}'>{}</span>{}", colour(d, c.suit as usize), SYM[c.suit as usize], rank_to_char(c.rank))
}

fn tricks_html(d: &PrintData) -> String {
    let mut rows = String::from("<table cellpadding='4' cellspacing='0' style='border-collapse: collapse; margin: 8px 0;'><tr style='background:#e0e0e0;'><th>#</th>");
    for c in ['N', 'E', 'S', 'W'] {
        rows.push_str(&format!("<th>{c}</th>"));
    }
    rows.push_str("<th>Won by</th></tr>");
    for (i, tr) in d.tricks.iter().enumerate() {
        let mut row = format!("<tr><td style='border: 1px solid #aaa; padding: 2px 10px; text-align: center;'>{}</td>", i + 1);
        let mut played: [String; 4] = Default::default();
        for (j, card) in tr.cards.iter().enumerate() {
            played[(tr.leader as usize + j) % 4] = card_html(d, card);
        }
        for p in &played {
            row.push_str(&format!("<td style='border: 1px solid #aaa; padding: 2px 10px; text-align: center;'>{p}</td>"));
        }
        let winner = tr.winner.map(seat_to_char).unwrap_or('?');
        row.push_str(&format!("<td style='border: 1px solid #aaa; padding: 2px 10px; text-align: center;'><b>{winner}</b></td></tr>"));
        rows.push_str(&row);
    }
    rows.push_str("</table>");
    format!("<div><b>Played tricks</b>{rows}</div>")
}

fn remark_html(d: &PrintData) -> String {
    let t = d.remark.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    format!("<p style='margin: 12px 0 4px 0;'><b>Remark</b></p><p style='white-space: pre-wrap;'>{t}</p>")
}

pub fn html(d: &PrintData, o: &PrintOpts) -> String {
    let mut p = String::from("<html><head><meta charset='utf-8'></head><body style='font-family: Arial, sans-serif;'>");
    if o.header {
        p.push_str(&header(d));
    }
    p.push_str(&if o.diagram { diagram(d) } else { compact(d) });
    if o.contract {
        p.push_str(&contract_html(d));
    }
    if o.auction && !d.auction.is_empty() {
        p.push_str(&auction_html(d));
    }
    if o.tricks && !d.tricks.is_empty() {
        p.push_str(&tricks_html(d));
    }
    if o.remark && !d.remark.trim().is_empty() {
        p.push_str(&remark_html(d));
    }
    p.push_str("</body></html>");
    p
}

fn plain_hand(cards: &[Card]) -> Vec<String> {
    let g = groups(cards);
    ["S", "H", "D", "C"].iter().enumerate().map(|(i, s)| format!("{s} {}", if g[i].is_empty() { "-".to_string() } else { g[i].iter().map(|c| c.to_string()).collect::<String>() })).collect()
}

fn plain_bid(b: &Bid) -> String {
    if b.is_pass {
        "Pass".into()
    } else if b.is_double {
        "X".into()
    } else if b.is_redouble {
        "XX".into()
    } else {
        match b.suit {
            Some(NOTRUMP) => format!("{}NT", b.level),
            Some(s) => format!("{}{}", b.level, suit_to_char(s)),
            None => String::new(),
        }
    }
}

pub fn plain_lines(d: &PrintData, o: &PrintOpts) -> Vec<String> {
    let mut l: Vec<String> = vec![];
    if o.header {
        let vul = match d.vul {
            Vulnerability::None => "None",
            Vulnerability::NS => "NS",
            Vulnerability::EW => "EW",
            Vulnerability::Both => "Both",
        };
        l.push(format!("#Board {}", d.board_no));
        l.push(format!("Dealer: {}    Vulnerability: {}", seat_to_char(d.dealer), vul));
        l.push(String::new());
    }
    if o.diagram {
        let blocks: Vec<Vec<String>> = (0..4)
            .map(|s| {
                let mut v = vec![seat_to_char(s as Seat).to_string()];
                v.extend(if d.hands[s].is_empty() { vec!["- - - -".to_string()] } else { plain_hand(&d.hands[s]) });
                v
            })
            .collect();
        for line in &blocks[0] {
            l.push(format!("{:>30}", line));
        }
        let rows = blocks[3].len().max(blocks[1].len());
        for i in 0..rows {
            let w = blocks[3].get(i).cloned().unwrap_or_default();
            let e = blocks[1].get(i).cloned().unwrap_or_default();
            l.push(format!("{:<28}{}", format!("{w}"), e));
        }
        for line in &blocks[2] {
            l.push(format!("{:>30}", line));
        }
    } else {
        for s in 0..4usize {
            if d.hands[s].is_empty() {
                continue;
            }
            l.push(format!("{}: {}", seat_to_char(s as Seat), plain_hand(&d.hands[s]).join("  ")));
        }
    }
    l.push(String::new());
    if o.contract {
        match &d.contract {
            None => l.push("Contract: Passed out".into()),
            Some(c) => {
                let mut s = format!("Contract: {} by {}", c.to_str(), seat_to_char(c.declarer));
                if !d.result.is_empty() {
                    s.push_str(&format!("   Result: {}", d.result));
                }
                l.push(s);
                if !d.banner.is_empty() {
                    l.push(d.banner.clone());
                }
            }
        }
        l.push(String::new());
    }
    if o.auction && !d.auction.is_empty() {
        l.push("#Auction".into());
        l.push("N      E      S      W".into());
        let mut cells: Vec<String> = vec!["-".to_string(); d.dealer as usize];
        cells.extend(d.auction.iter().map(plain_bid));
        for row in cells.chunks(4) {
            l.push(row.iter().map(|c| format!("{c:<7}")).collect::<String>().trim_end().to_string());
        }
        l.push(String::new());
    }
    if o.tricks && !d.tricks.is_empty() {
        l.push("#Played tricks".into());
        l.push("#   N     E     S     W     Won by".into());
        for (i, tr) in d.tricks.iter().enumerate() {
            let mut played: [String; 4] = Default::default();
            for (j, c) in tr.cards.iter().enumerate() {
                played[(tr.leader as usize + j) % 4] = format!("{}{}", suit_to_char(c.suit), rank_to_char(c.rank));
            }
            let w = tr.winner.map(seat_to_char).unwrap_or('?');
            l.push(format!("{:>2}  {:<6}{:<6}{:<6}{:<6}{}", i + 1, played[0], played[1], played[2], played[3], w));
        }
        l.push(String::new());
    }
    if o.remark && !d.remark.trim().is_empty() {
        l.push("#Remark".into());
        for line in d.remark.lines() {
            l.push(line.to_string());
        }
    }
    l
}

fn pdf_escape(s: &str) -> String {
    let mut o = String::new();
    for ch in s.chars() {
        match ch {
            '(' | ')' | '\\' => {
                o.push('\\');
                o.push(ch);
            }
            c if (c as u32) < 128 && (c as u32) >= 32 => o.push(c),
            _ => o.push('?'),
        }
    }
    o
}

pub fn pdf(lines: &[String]) -> Vec<u8> {
    let per_page = 52usize;
    let chunks: Vec<&[String]> = if lines.is_empty() { vec![&[][..]] } else { lines.chunks(per_page).collect() };
    let mut objs: Vec<String> = vec![];
    objs.push("<< /Type /Catalog /Pages 2 0 R >>".into());
    let kids: Vec<String> = (0..chunks.len()).map(|i| format!("{} 0 R", 5 + 2 * i)).collect();
    objs.push(format!("<< /Type /Pages /Kids [{}] /Count {} >>", kids.join(" "), chunks.len()));
    objs.push("<< /Type /Font /Subtype /Type1 /BaseFont /Courier >>".into());
    objs.push("<< /Type /Font /Subtype /Type1 /BaseFont /Courier-Bold >>".into());
    for (i, ch) in chunks.iter().enumerate() {
        objs.push(format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> /Contents {} 0 R >>", 6 + 2 * i));
        let mut c = String::from("BT\n");
        let mut y = 800.0f32;
        for line in ch.iter() {
            let (font, size, text) = if let Some(t) = line.strip_prefix('#') { ("F2", 14, t) } else { ("F1", 11, line.as_str()) };
            c.push_str(&format!("/{font} {size} Tf 1 0 0 1 56 {y:.0} Tm ({}) Tj\n", pdf_escape(text)));
            y -= 14.5;
        }
        c.push_str("ET\n");
        objs.push(format!("<< /Length {} >>\nstream\n{}endstream", c.len(), c));
    }
    let mut out = b"%PDF-1.4\n".to_vec();
    let mut offs = vec![];
    for (i, o) in objs.iter().enumerate() {
        offs.push(out.len());
        out.extend(format!("{} 0 obj\n{}\nendobj\n", i + 1, o).bytes());
    }
    let xref = out.len();
    out.extend(format!("xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1).bytes());
    for o in &offs {
        out.extend(format!("{o:010} 00000 n \n").bytes());
    }
    out.extend(format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", objs.len() + 1).bytes());
    out
}
