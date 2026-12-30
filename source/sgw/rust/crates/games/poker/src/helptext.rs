// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use serde_json::Value;

const JSON: &str = include_str!("../../../../tools/poker/help_text.json");

fn field(which: &str, key: &str) -> String {
    let v: Value = serde_json::from_str(JSON).expect("help_text.json");
    let t = v[which][key].as_str().unwrap_or("").to_string();
    t.replace("PokerStove Grid", "Hand range grid").replace("PokerStove grids", "hand range grids").replace("PokerStove-style hand range visualization", "Hand range grids")
}

pub fn about_rust(version_line: &str) -> String {
    format!(
        "Poker\nPoker training with theory of mind\n\n{version_line}\n\n\
         A poker training program featuring:\n\
         theory-of-mind opponent modelling\n\
         hand range grids\n\
         strategy advice\n\
         real-time equity calculations\n\
         God Mode for learning\n\
         trainers and session reviews\n\n\
         Built in Rust: the hand evaluator and the Monte Carlo equity are written in Rust and give the same hand values \
         as the eval7 library the Python version used. The window is built with Slint, used under the Slint \
         Royalty-free Desktop, Mobile, and Web Applications License 2.0."
    )
}

pub fn help_plain() -> String {
    field("help", "plain")
}

pub fn about_plain() -> String {
    field("about", "plain")
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HelpBlock {
    Title(String),
    Heading(String),
    Para { lead: String, text: String },
    Row(String, String),
    Bullet(String),
}

fn runs(html: &str) -> Vec<(bool, String)> {
    let mut out: Vec<(bool, String)> = vec![];
    let mut bold = false;
    let mut rest = html;
    while !rest.is_empty() {
        let Some(i) = rest.find('<') else {
            out.push((bold, rest.replace('\n', " ")));
            break;
        };
        if i > 0 {
            out.push((bold, rest[..i].replace('\n', " ")));
        }
        let j = rest[i..].find('>').map_or(rest.len(), |j| i + j + 1);
        match rest[i..j].to_lowercase().as_str() {
            "<b>" => bold = true,
            "</b>" => bold = false,
            "<br>" => out.push((bold, "\n".to_string())),
            _ => {}
        }
        rest = &rest[j..];
    }
    out
}

fn decode(s: &str) -> String {
    s.replace("&nbsp;", " ").replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&")
}

fn collapse(s: &str) -> String {
    let mut out = String::new();
    for (k, line) in s.split('\n').enumerate() {
        if k > 0 {
            out.push('\n');
        }
        out.push_str(line.split_whitespace().collect::<Vec<_>>().join(" ").as_str());
    }
    out.trim().to_string()
}

fn plain_of(rs: &[(bool, String)]) -> String {
    collapse(&decode(&rs.iter().map(|r| r.1.as_str()).collect::<String>()))
}

fn key_rows(rs: &[(bool, String)]) -> Vec<(String, String)> {
    let mut rows: Vec<(String, String)> = vec![];
    let mut key = String::new();
    let mut desc = String::new();
    let mut have = false;
    for (bold, t) in rs {
        if *bold {
            let d = collapse(&decode(&desc));
            let joiner = matches!(d.as_str(), "/" | "or");
            let continues = d.ends_with("the same key,");
            if have && joiner {
                key = format!("{key} {d} {}", collapse(&decode(t)));
                desc.clear();
            } else if have && continues {
                desc.push_str(t);
            } else {
                if have {
                    rows.push((key.clone(), d.trim_end_matches([',', ';']).trim().to_string()));
                }
                key = collapse(&decode(t));
                desc.clear();
                have = true;
            }
        } else {
            desc.push_str(t);
        }
    }
    if have {
        rows.push((key, collapse(&decode(&desc)).trim_end_matches([',', ';']).trim().to_string()));
    }
    rows
}

pub fn help_blocks() -> Vec<HelpBlock> {
    blocks_of(&field("help", "html"))
}

pub fn blocks_of(html: &str) -> Vec<HelpBlock> {
    let mut out = vec![];
    let mut keys = false;
    let mut rest = html;
    loop {
        let found = ["<h2>", "<h3>", "<p>", "<li>"].iter().filter_map(|t| rest.find(t).map(|i| (i, *t))).min();
        let Some((i, tag)) = found else { break };
        let close = format!("</{}", &tag[1..]);
        let from = i + tag.len();
        let Some(e) = rest[from..].find(&close) else { break };
        let rs = runs(&rest[from..from + e]);
        match tag {
            "<h2>" => out.push(HelpBlock::Title(plain_of(&rs))),
            "<h3>" => {
                let t = plain_of(&rs);
                keys = t.contains("Keys");
                out.push(HelpBlock::Heading(t));
            }
            "<p>" => {
                let lead_n = usize::from(rs.first().is_some_and(|r| r.0));
                let lead = if lead_n == 1 { plain_of(&rs[..1]) } else { String::new() };
                out.push(HelpBlock::Para { lead, text: plain_of(&rs[lead_n..]) });
            }
            _ => {
                if keys {
                    out.extend(key_rows(&rs).into_iter().map(|(k, d)| HelpBlock::Row(k, d)));
                } else if rs.first().is_some_and(|r| r.0) {
                    out.push(HelpBlock::Row(plain_of(&rs[..1]), plain_of(&rs[1..])));
                } else {
                    out.push(HelpBlock::Bullet(plain_of(&rs)));
                }
            }
        }
        rest = &rest[from + e..];
    }
    out
}
