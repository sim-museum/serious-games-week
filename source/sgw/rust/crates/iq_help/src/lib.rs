// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub mod bind;
pub mod book;
pub mod layout;
pub mod map;
pub mod state;

pub use bind::Binding;
pub use book::{Book, Context, SECTIONS, Topic};
pub use layout::{Device, Layout, Part};
pub use map::{Callout, CommandMap, LegendRow, Lit, MapPart};
pub use state::{Click, Help, HelpKey, Outcome, PAGES, Row, View, pad_key};

pub fn add_command_topics(book: &mut Book, contexts: &[(&str, Vec<Binding>)]) {
    if book.find("commands").is_none() {
        book.add(None, "commands", "Commands", "What every key, button and click does, screen by screen: every controller's commands, side by side, to compare them (the help's Commands page shows only yours).");
    }
    for (id, bindings) in contexts {
        let title = book.context(id).map(|c| c.title.clone()).unwrap_or_else(|| id.to_string());
        let mut body = String::new();
        for d in Device::ALL {
            let mine: Vec<&Binding> = bindings.iter().filter(|b| b.device == d).collect();
            if mine.is_empty() {
                continue;
            }
            if !body.is_empty() {
                body.push_str("\n\n");
            }
            body.push_str(&format!("{}:", d.name()));
            for b in mine {
                body.push_str(&format!("\n\u{2022} {}: {}", b.keys_text(), b.action));
            }
        }
        if body.is_empty() {
            body = "Nothing to press here: wait, or close it with the mouse.".into();
        }
        book.add(Some("commands"), &format!("commands.{id}"), &title, &body);
    }
}

pub fn audit(book: &Book, contexts: &[(&str, Vec<Binding>)]) -> Vec<String> {
    let ids: Vec<&str> = contexts.iter().map(|(i, _)| *i).collect();
    let mut out = book.problems(&ids);
    for (id, bindings) in contexts {
        for d in Device::ALL {
            let mine: Vec<&Binding> = bindings.iter().filter(|b| b.device == d).collect();
            if mine.is_empty() {
                continue;
            }
            let m = CommandMap::build(d, bindings, 3);
            for e in &m.missing {
                out.push(format!("context {id}: {e}"));
            }
            for b in mine {
                if !m.legend.iter().any(|r| !r.head && r.action == b.action && r.keys == b.keys_text()) {
                    out.push(format!("context {id}: {} \"{}\" is not in the list", b.keys_text(), b.action));
                }
                if let Ok(ctl) = b.control_ids() {
                    for (c, _) in ctl {
                        let lay = Layout::of(d);
                        if lay.parts_of(&c).iter().all(|&k| m.parts[k].lit == Lit::Off || m.parts[k].lit == Lit::Body) {
                            out.push(format!("context {id}: {c} is not lit for \"{}\"", b.action));
                        }
                    }
                }
            }
        }
    }
    let mut h = Help::new(book.clone());
    h.open = true;
    h.set_page(2);
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..book.topics.len() * 4 + 4 {
        let before = h.rows().len();
        h.key(HelpKey::Home);
        for _ in 0..h.rows().len() {
            let r = h.rows()[h.view().cursor].clone();
            seen.insert(r.topic);
            if r.kids && !r.open {
                h.key(HelpKey::Right);
            }
            h.key(HelpKey::Down);
        }
        if h.rows().len() == before {
            break;
        }
    }
    for r in h.rows() {
        seen.insert(r.topic);
    }
    if seen.len() != book.topics.len() {
        out.push(format!("the tree reaches {} of {} topics", seen.len(), book.topics.len()));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_audit_finds_a_key_the_drawing_lacks_and_passes_a_good_book() {
        let mut text = String::from("% T\n");
        for (id, t) in SECTIONS {
            text.push_str(&format!("# {id} | {t}\nAbout {t}.\n"));
        }
        text.push_str("## rules.deep | Deep\nDeep.\n### rules.deeper | Deeper\nDeeper.\n@context board | The board -> rules.deep\nThe board.\n");
        let mut b = Book::parse(&text).unwrap();
        let ctx = vec![("board", vec![Binding::key("Ctrl+Z", "undo"), Binding::pad("A", "play"), Binding::mouse("Left", "play")])];
        add_command_topics(&mut b, &ctx);
        assert_eq!(audit(&b, &ctx), Vec::<String>::new());
        let bad = vec![("board", vec![Binding::key("Hyper+Z", "x")])];
        assert!(!audit(&b, &bad).is_empty());
        let m = CommandMap::build(Device::Pad, &ctx[0].1, 1);
        assert_eq!(m.callouts.len(), 1);
        assert!(m.callouts[0].right, "A is on the right of the pad");
    }
}
