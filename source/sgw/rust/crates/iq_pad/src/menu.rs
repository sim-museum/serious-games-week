// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_common::palette::{mnemonic_parts, MenuNode};

fn marked(text: &str) -> Option<char> {
    let (_, mn, _) = mnemonic_parts(text);
    mn.chars().next().map(|c| c.to_lowercase().next().unwrap_or(c))
}

fn candidates(text: &str) -> Vec<char> {
    let chars: Vec<char> = text.chars().collect();
    let low = |c: char| c.to_lowercase().next().unwrap_or(c);
    let mut out: Vec<char> = vec![];
    for i in 0..chars.len() {
        if chars[i].is_alphanumeric() && (i == 0 || !chars[i - 1].is_alphanumeric()) && !out.contains(&low(chars[i])) {
            out.push(low(chars[i]));
        }
    }
    for c in &chars {
        if c.is_alphanumeric() && !out.contains(&low(*c)) {
            out.push(low(*c));
        }
    }
    out
}

fn word_starts(text: &str) -> usize {
    let chars: Vec<char> = text.chars().collect();
    let low = |c: char| c.to_lowercase().next().unwrap_or(c);
    let mut v: Vec<char> = vec![];
    for i in 0..chars.len() {
        if chars[i].is_alphanumeric() && (i == 0 || !chars[i - 1].is_alphanumeric()) && !v.contains(&low(chars[i])) {
            v.push(low(chars[i]));
        }
    }
    v.len()
}

fn mark(text: &str, c: char) -> String {
    let chars: Vec<char> = text.trim().chars().collect();
    let low = |c: char| c.to_lowercase().next().unwrap_or(c);
    let start = (0..chars.len()).find(|&i| low(chars[i]) == c && (i == 0 || !chars[i - 1].is_alphanumeric()));
    let at = start.or_else(|| (0..chars.len()).find(|&i| low(chars[i]) == c));
    let mut out = String::new();
    for (k, ch) in chars.iter().enumerate() {
        if Some(k) == at {
            out.push('&');
        }
        if *ch == '&' {
            out.push('&');
        }
        out.push(*ch);
    }
    out
}

struct Book {
    owner: std::collections::HashMap<char, usize>,
    letter: Vec<Option<char>>,
    strong: Vec<Vec<char>>,
}

impl Book {
    fn give(&mut self, item: usize, c: char) {
        if let Some(old) = self.letter[item] {
            if self.owner.get(&old) == Some(&item) {
                self.owner.remove(&old);
            }
        }
        self.owner.insert(c, item);
        self.letter[item] = Some(c);
    }

    fn augment(&mut self, i: usize, cands: &[Vec<char>], seen: &mut Vec<char>) -> bool {
        let mut order = cands[i].clone();
        order.sort_by_key(|c| match self.owner.get(c) {
            None => 0,
            Some(o) if !self.strong[*o].contains(c) => 1,
            Some(_) => 2,
        });
        for c in order {
            if seen.contains(&c) {
                continue;
            }
            seen.push(c);
            match self.owner.get(&c).copied() {
                None => {
                    self.give(i, c);
                    return true;
                }
                Some(o) => {
                    if o != i && self.augment(o, cands, seen) {
                        self.give(i, c);
                        return true;
                    }
                }
            }
        }
        false
    }
}

pub fn assign(items: &mut [MenuNode]) {
    let fixed: Vec<char> = items.iter().filter(|n| !n.separator).filter_map(|n| marked(&n.text)).collect();
    let todo: Vec<usize> = (0..items.len()).filter(|&i| !items[i].separator && items[i].submenu.is_none() && marked(&items[i].text).is_none()).collect();
    let cands: Vec<Vec<char>> = todo.iter().map(|&i| candidates(&unescape(&items[i].text)).into_iter().filter(|c| !fixed.contains(c)).collect()).collect();
    let mut book = Book {
        owner: Default::default(),
        letter: vec![None; todo.len()],
        strong: todo.iter().map(|&i| candidates(&unescape(&items[i].text)).into_iter().take(word_starts(&unescape(&items[i].text))).collect()).collect(),
    };
    let starts: Vec<usize> = todo.iter().map(|&i| word_starts(&unescape(&items[i].text))).collect();
    for round in 0..3 {
        for k in 0..todo.len() {
            if book.letter[k].is_some() {
                continue;
            }
            if round < 2 {
                let pool = if round == 0 { &cands[k][..starts[k].min(cands[k].len())] } else { &cands[k][..] };
                if let Some(c) = pool.iter().copied().find(|c| !book.owner.contains_key(c)) {
                    book.give(k, c);
                }
            } else {
                let mut seen = vec![];
                book.augment(k, &cands, &mut seen);
            }
        }
    }
    for (k, &i) in todo.iter().enumerate() {
        if let Some(c) = book.letter[k] {
            items[i].text = mark(&unescape(&items[i].text), c);
        }
    }
}

fn unescape(text: &str) -> String {
    text.replace("&&", "&")
}

pub fn assign_bar(bar: &mut [MenuNode]) {
    let mut heads: Vec<char> = bar.iter().filter_map(|n| marked(&n.text)).collect();
    for top in bar.iter_mut() {
        if marked(&top.text).is_none() {
            if let Some(c) = candidates(&top.text).into_iter().find(|c| !heads.contains(c)) {
                top.text = mark(&top.text, c);
                heads.push(c);
            }
        }
        if let Some(items) = top.submenu.as_mut() {
            assign(items);
        }
    }
}

pub fn menu_of_letter(bar: &[MenuNode], letter: &str) -> Option<usize> {
    let l = letter.to_lowercase();
    bar.iter().filter(|t| t.submenu.is_some()).position(|t| marked(&t.text).map(|c| c.to_string()) == Some(l.clone()))
}

pub fn item_of_letter(bar: &[MenuNode], menu: usize, letter: &str) -> Option<usize> {
    let l = letter.to_lowercase();
    let top = bar.iter().filter(|t| t.submenu.is_some()).nth(menu)?;
    top.submenu.as_ref()?.iter().find(|n| !n.separator && n.enabled && marked(&n.text).map(|c| c.to_string()) == Some(l.clone())).map(|n| n.id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_are_unique_in_a_menu_and_a_literal_ampersand_survives() {
        let mut items = vec![MenuNode::item(1, "New deal", ""), MenuNode::item(2, "Next card", ""), MenuNode::item(3, "Hint && help", ""), MenuNode::item(4, "Notes", "")];
        assign(&mut items);
        let letters: Vec<char> = items.iter().filter_map(|n| marked(&n.text)).collect();
        assert_eq!(letters.len(), 4);
        let mut u = letters.clone();
        u.sort();
        u.dedup();
        assert_eq!(u.len(), 4, "{letters:?}");
        let (a, b, c) = mnemonic_parts(&items[2].text);
        assert_eq!(format!("{a}{b}{c}"), "Hint & help", "the literal ampersand is kept");
    }

    #[test]
    fn a_long_menu_gets_one_letter_each() {
        let names = [
            "Next deal", "Previous Deal", "Repeat Deal", "Open All Hands", "Match control (deal source, scoring, comparison)", "Enter a deal (type the four hands)",
            "Single deal (no closed room for new boards)", "Deal Filter (find deals of a type)", "Players (who plays which seat)", "Variations (swap hands, exchange suits, turn the table)",
            "Lesson deck (a run of deals on one situation)", "Match total", "Rubber scorecard", "Play the closed room for this board", "Dealer and Vulnerability", "Set Board Number",
            "Load deal by number", "Convert hand code / PBN", "Remark: Edit", "Remark: View", "Other ways to play:", "   Pairs tournament (matchpoints) ...", "   Teams tournament (IMPs) ...",
        ];
        let mut items: Vec<MenuNode> = names.iter().enumerate().map(|(i, n)| MenuNode::item(i + 1, n, "")).collect();
        assign(&mut items);
        let mut seen = std::collections::BTreeSet::new();
        for n in &items {
            let m = marked(&n.text);
            assert!(m.is_some(), "{} has no letter", n.text);
            assert!(seen.insert(m.unwrap()), "{} repeats {:?}: {:?}", n.text, m, items.iter().map(|n| (n.text.clone(), marked(&n.text))).collect::<Vec<_>>());
        }
        assert_eq!(marked(&items[0].text), Some('n'), "the first item keeps its first letter");
    }
}
