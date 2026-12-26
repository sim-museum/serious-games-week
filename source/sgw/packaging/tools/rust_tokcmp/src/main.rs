// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
// BUILD: cargo build --release --offline (source_ship.py does it with the vendored crates)
use proc_macro2::{Delimiter, TokenStream, TokenTree};
use std::io::BufRead;
use std::str::FromStr;

#[derive(PartialEq, Debug, Clone)]
enum Tok {
    Doc(bool, String),
    Open(char),
    Close(char),
    Ident(String),
    Punct(char),
    Lit(String),
}

fn doc_value(g: &proc_macro2::Group) -> Option<String> {
    let t: Vec<TokenTree> = g.stream().into_iter().collect();
    if t.len() != 3 {
        return None;
    }
    match (&t[0], &t[1], &t[2]) {
        (TokenTree::Ident(id), TokenTree::Punct(eq), TokenTree::Literal(l)) if id == "doc" && eq.as_char() == '=' => {
            syn::parse_str::<syn::LitStr>(&l.to_string()).ok().map(|s| s.value())
        }
        _ => None,
    }
}

fn flatten(ts: TokenStream, out: &mut Vec<Tok>, joints: &mut Vec<bool>) {
    let v: Vec<TokenTree> = ts.into_iter().collect();
    let mut i = 0;
    while i < v.len() {
        if let TokenTree::Punct(p) = &v[i] {
            if p.as_char() == '#' {
                let (inner, gi) = match v.get(i + 1) {
                    Some(TokenTree::Punct(q)) if q.as_char() == '!' => (true, i + 2),
                    _ => (false, i + 1),
                };
                if let Some(TokenTree::Group(g)) = v.get(gi) {
                    if g.delimiter() == Delimiter::Bracket {
                        if let Some(s) = doc_value(g) {
                            out.push(Tok::Doc(inner, s));
                            joints.push(false);
                            i = gi + 1;
                            continue;
                        }
                    }
                }
            }
        }
        match &v[i] {
            TokenTree::Group(g) => {
                let (o, c) = match g.delimiter() {
                    Delimiter::Parenthesis => ('(', ')'),
                    Delimiter::Brace => ('{', '}'),
                    Delimiter::Bracket => ('[', ']'),
                    Delimiter::None => ('<', '>'),
                };
                out.push(Tok::Open(o));
                joints.push(false);
                flatten(g.stream(), out, joints);
                out.push(Tok::Close(c));
                joints.push(false);
            }
            TokenTree::Ident(id) => {
                out.push(Tok::Ident(id.to_string()));
                joints.push(false);
            }
            TokenTree::Punct(p) => {
                out.push(Tok::Punct(p.as_char()));
                joints.push(p.spacing() == proc_macro2::Spacing::Joint);
            }
            TokenTree::Literal(l) => {
                out.push(Tok::Lit(l.to_string()));
                joints.push(false);
            }
        }
        i += 1;
    }
}

fn tokens(src: &str) -> Result<(Vec<Tok>, Vec<bool>), String> {
    let ts = TokenStream::from_str(src).map_err(|e| format!("lex: {e}"))?;
    let mut out = Vec::new();
    let mut joints = Vec::new();
    flatten(ts, &mut out, &mut joints);
    Ok((out, joints))
}

fn compare(a: &str, b: &str, converted: usize) -> Result<String, String> {
    let (ta, ja) = tokens(a)?;
    let (tb, jb) = tokens(b)?;
    let parse_a = syn::parse_file(a).is_ok();
    let parse_b = syn::parse_file(b).is_ok();
    if parse_a != parse_b {
        return Err(format!("syn::parse_file original {parse_a} stripped {parse_b}"));
    }
    let mut i = 0;
    let mut removed = 0;
    let mut kept_docs: usize = 0;
    let mut spacing = 0;
    for (k, t) in tb.iter().enumerate() {
        loop {
            if i >= ta.len() {
                return Err(format!("stripped token {k} {t:?} beyond the original"));
            }
            if &ta[i] == t {
                break;
            }
            if let Tok::Doc(..) = ta[i] {
                removed += 1;
                i += 1;
                continue;
            }
            return Err(format!("token {k}: original {:?}, stripped {t:?}", ta[i]));
        }
        if let Tok::Doc(..) = t {
            kept_docs += 1;
        }
        if ja[i] != jb[k] {
            spacing += 1;
        }
        i += 1;
    }
    while i < ta.len() {
        match ta[i] {
            Tok::Doc(..) => removed += 1,
            _ => return Err(format!("original token {i} {:?} missing in the stripped file", ta[i])),
        }
        i += 1;
    }
    let explicit_docs = kept_docs.saturating_sub(converted);
    Ok(format!("OK\tremoved_docs={removed}\tkept_docs={kept_docs}\texplicit={explicit_docs}\tspacing={spacing}\tparse={parse_a}"))
}

fn main() {
    let stdin = std::io::stdin();
    for line in stdin.lock().lines() {
        let line = line.expect("stdin");
        let f: Vec<&str> = line.split('\t').collect();
        let a = std::fs::read_to_string(f[0]).unwrap_or_default();
        let b = std::fs::read_to_string(f[1]).unwrap_or_default();
        let conv: usize = f.get(2).and_then(|x| x.parse().ok()).unwrap_or(0);
        match compare(&a, &b, conv) {
            Ok(s) => println!("{s}"),
            Err(e) => println!("DIFF\t{}", e.replace('\t', " ")),
        }
    }
}
