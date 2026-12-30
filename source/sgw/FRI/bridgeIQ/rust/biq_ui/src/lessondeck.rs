// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::forms::{blank, radio, Act, Layout};
use crate::{Ctl, PrefRow, State};
use biq_core::models::*;
use iq_common::pyrandom::PyRandom;
use std::rc::Rc;

type Sh = [i64; 4];
type Ok = Rc<dyn Fn(&[Card]) -> bool>;

#[derive(Clone)]
pub struct Spec {
    shapes: Option<Vec<Sh>>,
    ok: Option<Ok>,
}

pub struct Family {
    pub key: &'static str,
    pub focus: &'static str,
    pub dealer: char,
    specs: Vec<(char, Spec)>,
    order: &'static str,
}

fn hcp(h: &[Card]) -> i64 {
    h.iter().map(|c| if c.rank < 4 { 4 - c.rank as i64 } else { 0 }).sum()
}

fn lens(h: &[Card]) -> Sh {
    let mut l = [0i64; 4];
    for c in h {
        l[c.suit as usize] += 1;
    }
    l
}

fn balanced(h: &[Card]) -> bool {
    let mut l = lens(h);
    l.sort();
    l == [3, 3, 3, 4] || l == [2, 3, 4, 4] || l == [2, 3, 3, 5]
}

fn suit_hcp(h: &[Card], s: usize) -> i64 {
    hcp(&h.iter().filter(|c| c.suit as usize == s).cloned().collect::<Vec<_>>())
}

fn top2(h: &[Card], s: usize) -> bool {
    let has = |r: Rank| h.iter().any(|c| c.suit as usize == s && c.rank == r);
    (has(0) && has(1)) || (has(1) && has(2))
}

fn sidx(c: char) -> usize {
    "SHDC".find(c).unwrap()
}

fn shapes(ok: impl Fn(&Sh) -> bool) -> Vec<Sh> {
    let mut out = vec![];
    for s in 0..14i64 {
        for h in 0..14i64 {
            for d in 0..14i64 {
                let c = 13 - s - h - d;
                let x = [s, h, d, c];
                if c >= 0 && ok(&x) {
                    out.push(x);
                }
            }
        }
    }
    out
}

fn mx(x: &Sh) -> i64 {
    *x.iter().max().unwrap()
}
fn mn(x: &Sh) -> i64 {
    *x.iter().min().unwrap()
}

fn spec(shapes: Vec<Sh>, ok: Option<Ok>) -> Spec {
    Spec { shapes: if shapes.is_empty() { None } else { Some(shapes) }, ok }
}
fn band(lo: i64, hi: i64) -> Spec {
    Spec { shapes: None, ok: Some(Rc::new(move |h| lo <= hcp(h) && hcp(h) <= hi)) }
}
fn band_ok(lo: i64, hi: i64) -> Ok {
    Rc::new(move |h| lo <= hcp(h) && hcp(h) <= hi)
}
fn band_x(lo: i64, hi: i64, extra: impl Fn(&[Card]) -> bool + 'static) -> Ok {
    Rc::new(move |h| lo <= hcp(h) && hcp(h) <= hi && extra(h))
}
fn sh_band(sh: Vec<Sh>, lo: i64, hi: i64) -> Spec {
    spec(sh, Some(band_ok(lo, hi)))
}
fn sh_bx(sh: Vec<Sh>, lo: i64, hi: i64, extra: impl Fn(&[Card]) -> bool + 'static) -> Spec {
    spec(sh, Some(band_x(lo, hi, extra)))
}
fn okspec(f: impl Fn(&[Card]) -> bool + 'static) -> Spec {
    Spec { shapes: None, ok: Some(Rc::new(f)) }
}

fn nt() -> Spec {
    okspec(|h| 15 <= hcp(h) && hcp(h) <= 17 && balanced(h) && lens(h)[0].max(lens(h)[1]) <= 4)
}
fn wnt() -> Spec {
    okspec(|h| 12 <= hcp(h) && hcp(h) <= 14 && balanced(h) && lens(h)[0].max(lens(h)[1]) <= 4)
}
fn weak() -> Spec {
    okspec(|h| hcp(h) <= 9 && mx(&lens(h)) <= 5)
}
fn ml_hand(lo: i64, hi: i64) -> Spec {
    let ok = |x: &Sh| {
        let (sp, hr, m) = (x[0], x[1], x[2].max(x[3]));
        (sp >= 5 && hr >= 4) || (hr >= 5 && sp >= 4) || (sp.max(hr) == 6 && sp.min(hr) <= 3) || (sp.max(hr) == 5 && sp.min(hr) <= 2 && m >= 5)
    };
    spec(shapes(ok), Some(band_ok(lo, hi)))
}
fn weak_two(suits: &'static str) -> Spec {
    let ok = move |x: &Sh| suits.chars().any(|s| x[sidx(s)] == 6 && "SH".chars().filter(|o| *o != s).all(|o| x[sidx(o)] <= 3));
    spec(shapes(ok), Some(band_ok(6, 10)))
}
fn strong_two() -> Spec {
    let ok = |x: &Sh| "DHS".chars().any(|s| (6..=7).contains(&x[sidx(s)]) && "SHDC".chars().filter(|o| *o != s).all(|o| x[sidx(o)] <= 4));
    spec(shapes(ok), Some(band_ok(18, 22)))
}

fn f(key: &'static str, focus: &'static str, dealer: char, specs: Vec<(char, Spec)>, order: &'static str) -> Family {
    Family { key, focus, dealer, specs, order }
}

pub fn families() -> Vec<Family> {
    let nopair = |x: &Sh| mx(x) <= 4 || (x[0].max(x[1]) <= 4 && mn(x) >= 2);
    vec![
        f("ml_adv", "S answers partner's Multi-Landy call over West's 1NT", 'W', vec![('W', nt()), ('N', ml_hand(8, 14))], "WNSE"),
        f("ml_ovc", "S holds a Multi-Landy hand over East's 1NT", 'E', vec![('E', nt()), ('S', ml_hand(8, 14))], "ESNW"),
        f("wk2_resp", "S has slam values opposite partner's weak two", 'N', vec![('N', weak_two("DHS")), ('S', band(15, 21))], "NSEW"),
        f("wk2_open", "S opens a weak two, partner has a strong hand", 'S', vec![('S', weak_two("DHS")), ('N', band(15, 21))], "SNEW"),
        f(
            "preempt_save",
            "partner preempts in spades, S has support, East/West hold hearts",
            'N',
            vec![
                ('N', sh_band(shapes(|x| x[0] == 7 && x[1] <= 2), 5, 9)),
                ('E', sh_band(shapes(|x| x[1] >= 6 && x[0] <= 1), 13, 17)),
                ('S', sh_band(shapes(|x| x[0] >= 3 && x[1] <= 2), 5, 12)),
            ],
            "NESW",
        ),
        f(
            "unusual_adv",
            "S answers partner's Unusual 2NT over East's major",
            'E',
            vec![
                ('E', sh_band(shapes(|x| x[0].max(x[1]) >= 5), 12, 16)),
                ('N', sh_band(shapes(|x| x[2] >= 5 && x[3] >= 5), 7, 12)),
                ('S', spec(shapes(|x| x[2].max(x[3]) >= 4), None)),
            ],
            "ENSW",
        ),
        f("strong2c", "partner opens a strong 2C, S holds a four-card major", 'N', vec![('N', band(22, 26)), ('S', sh_band(shapes(|x| x[0].max(x[1]) == 4), 4, 9))], "NSEW"),
        f("s2c_slam", "S opens a strong 2C with an unbalanced hand, partner has values (slam zone)", 'S', vec![('S', sh_band(shapes(|x| mx(x) >= 5), 22, 26)), ('N', band(7, 12))], "SNEW"),
        f("nt_5spade", "S has 15-17 balanced with five spades", 'S', vec![('S', sh_band(vec![[5, 3, 3, 2], [5, 3, 2, 3], [5, 2, 3, 3]], 15, 17))], "SNEW"),
        f(
            "third_major",
            "S in third seat with a strong four-card major",
            'N',
            vec![
                ('N', weak()),
                ('E', weak()),
                ('S', sh_bx(shapes(|x| mx(x) == 4 && x[0].max(x[1]) == 4), 11, 14, |h| (0..2).any(|s| lens(h)[s] == 4 && top2(h, s)))),
            ],
            "NESW",
        ),
        f("wnt_ovc", "S holds a two-suiter or long suit over East's weak 1NT", 'E', vec![('E', wnt()), ('S', ml_hand(8, 14))], "ESNW"),
        f(
            "wnt_x",
            "S opens a weak 1NT, West holds a strong notrump (penalty double, runouts)",
            'S',
            vec![('S', wnt()), ('W', spec(vec![], Some(band_x(15, 18, balanced)))), ('N', band(0, 7))],
            "SWNE",
        ),
        f("wnt_5spade", "S has 12-14 balanced with five spades", 'S', vec![('S', sh_band(vec![[5, 3, 3, 2], [5, 3, 2, 3], [5, 2, 3, 3]], 12, 14))], "SNEW"),
        f("s2_open", "S opens an Acol strong two (6-7 card suit, 18-22)", 'S', vec![('S', strong_two()), ('N', band(0, 12))], "SNEW"),
        f("s2_resp", "partner opens an Acol strong two, S answers", 'N', vec![('N', strong_two()), ('S', band(0, 12))], "NSEW"),
        f(
            "acol_5m4M",
            "S opens with a four-card major and a five-card minor (Acol: the minor first)",
            'S',
            vec![('S', sh_band(shapes(|x| x[0].max(x[1]) == 4 && x[2].max(x[3]) == 5), 12, 16))],
            "SNEW",
        ),
        f("acol_4441", "S opens a 4-4-4-1 (Acol: by the singleton)", 'S', vec![('S', sh_band(shapes(|x| { let mut y = *x; y.sort(); y == [1, 4, 4, 4] }), 12, 16))], "SNEW"),
        f(
            "acol_ijo",
            "East opens one of a suit, S has 13-17 and a six-card suit (Acol: intermediate jump overcall)",
            'E',
            vec![('E', band(12, 16)), ('S', sh_band(shapes(|x| { let mut y = *x; y.sort(); mx(x) == 6 && y[2] <= 3 }), 13, 17))],
            "ESNW",
        ),
        f(
            "acol_1s_10",
            "partner opens 1S, S has 10-12, two or fewer spades, no five-card suit",
            'N',
            vec![('N', sh_band(shapes(|x| x[0] >= 5), 12, 16)), ('S', sh_band(shapes(|x| x[0] <= 2 && mx(x) <= 4), 10, 12))],
            "NSEW",
        ),
        f("benj2d_resp", "partner opens a Benjamin 2D (24+ / game force), S answers", 'N', vec![('N', band(24, 28)), ('S', band(0, 12))], "NSEW"),
        f("benj2d_open", "S has 24+ (a Benjamin 2D opening)", 'S', vec![('S', band(24, 28))], "SNEW"),
        f("benj2c_resp", "partner opens a Benjamin 2C (22-23 balanced or a strong suit), S answers", 'N', vec![('N', band(21, 23)), ('S', band(0, 10))], "NSEW"),
        f("benj2c_open", "S has 21-23 (a Benjamin 2C opening)", 'S', vec![('S', band(21, 23))], "SNEW"),
        f(
            "gamb3nt",
            "partner holds a solid seven-card minor and nothing outside (gambling 3NT)",
            'N',
            vec![
                ('N', spec(shapes(|x| x[2].max(x[3]) == 7 && x[0].max(x[1]) <= 3), Some(Rc::new(|h| [2usize, 3].iter().any(|s| lens(h)[*s] == 7 && suit_hcp(h, *s) == 9 && hcp(h) <= 11))))),
                ('S', band(6, 16)),
            ],
            "NSEW",
        ),
        f("nt_minor", "partner opens a 15-17 1NT, S holds a six-card minor (minor transfers)", 'N', vec![('N', nt()), ('S', spec(shapes(|x| x[2].max(x[3]) >= 6 && x[0].max(x[1]) <= 3), None))], "NSEW"),
        f("wk2m_resp", "S has slam values opposite partner's weak two in a major", 'N', vec![('N', weak_two("HS")), ('S', band(15, 21))], "NSEW"),
        f("wk2m_open", "S opens a weak two in a major, partner has a strong hand", 'S', vec![('S', weak_two("HS")), ('N', band(15, 21))], "SNEW"),
        f("p1c_pos", "S opens a strong 1C, partner has a positive answer (8+)", 'S', vec![('S', band(16, 23)), ('N', band(8, 13))], "SNEW"),
        f("p1c_resp", "partner opens a strong 1C, S has a positive answer (8+)", 'N', vec![('N', band(16, 23)), ('S', band(8, 13))], "NSEW"),
        f("p1c_ovc", "S holds a two-suiter or long suit over East's strong 1C", 'E', vec![('E', band(16, 21)), ('S', ml_hand(6, 12))], "ESNW"),
        f(
            "p1c_2nt",
            "S opens a strong 1C with 20-24 balanced, partner is weak (1C-1D-2NT)",
            'S',
            vec![('S', sh_bx(shapes(nopair), 20, 24, balanced)), ('N', band(0, 7))],
            "SNEW",
        ),
        f(
            "nt_save",
            "S overcalls East's 1NT in spades, partner has three, East/West reach 3NT (save or pass)",
            'E',
            vec![
                ('E', nt()),
                ('S', sh_band(shapes(|x| x[0] == 6), 8, 11)),
                ('N', sh_band(shapes(|x| x[0] == 3), 5, 9)),
                ('W', spec(vec![], Some(band_x(8, 11, balanced)))),
            ],
            "ESNW",
        ),
        f(
            "slam_rkc",
            "S has a long spade suit and 16-20, partner 12-16 with support (keycards, trump, kings)",
            'S',
            vec![('S', sh_band(shapes(|x| x[0] >= 6), 16, 20)), ('N', sh_band(shapes(|x| x[0] >= 3), 12, 16))],
            "SNEW",
        ),
        f("pre_strong", "partner opens a 3-level preempt, S has 15-20 (the follow-ups)", 'N', vec![('N', sh_band(shapes(|x| mx(x) == 7), 5, 9)), ('S', band(15, 20))], "NSEW"),
        f("wk2d_ask", "partner opens a weak 2D, S has 15-20 (2NT ask and after)", 'N', vec![('N', weak_two("D")), ('S', band(15, 20))], "NSEW"),
        f(
            "rev_2nt",
            "S opens 1D and rebids 2C, partner 11-12 balanced with four spades (answer to 2NT)",
            'S',
            vec![
                ('S', sh_band(shapes(|x| x[2] >= 5 && x[3] >= 4 && x[0] <= 3 && x[1] <= 3), 11, 15)),
                ('N', sh_bx(shapes(|x| x[0] == 4 && x[1] <= 3), 11, 12, balanced)),
            ],
            "SNEW",
        ),
        f(
            "raise_ltc",
            "S opens 1S, partner raises with 6-11 (game tries and limit accepts by losers)",
            'S',
            vec![('S', sh_band(shapes(|x| x[0] >= 5 && x[1] <= 4), 11, 15)), ('N', sh_band(shapes(|x| x[0] >= 3), 6, 11))],
            "SNEW",
        ),
        f(
            "ovc_jr",
            "partner overcalls West's minor with 1S, S has four spades and 6-9 (jump raise, cue)",
            'W',
            vec![
                ('W', sh_band(shapes(|x| x[2].max(x[3]) >= 5 && x[0] <= 2), 11, 15)),
                ('N', sh_band(shapes(|x| x[0] >= 5), 9, 14)),
                ('S', sh_band(shapes(|x| x[0] == 4), 6, 9)),
            ],
            "WNSE",
        ),
        f("p1c1d", "partner opens a strong 1C, S is weak (1C-1D and opener's rebid)", 'N', vec![('N', band(16, 21)), ('S', band(0, 7))], "NSEW"),
        f(
            "xfer_comp",
            "S opens 1NT, partner transfers to a major, East bids (accept once, compete)",
            'S',
            vec![
                ('S', spec(vec![], Some(band_x(15, 15, balanced)))),
                ('N', sh_band(shapes(|x| x[0].max(x[1]) == 5), 0, 8)),
                ('E', sh_band(shapes(|x| mx(x) >= 6), 8, 14)),
            ],
            "SNEW",
        ),
        f("wk2_mid", "partner opens a weak two, S has 11-14 (new suit, 2NT ask, raise)", 'N', vec![('N', weak_two("DHS")), ('S', band(11, 14))], "NSEW"),
        f(
            "two_one",
            "S opens 1S with five, partner bids a 2/1 game force (opener's rebid)",
            'S',
            vec![
                ('S', sh_band(shapes(|x| x[0] == 5 && x[1] <= 4), 12, 15)),
                ('N', sh_band(shapes(|x| x[0] <= 2 && x[1].max(x[2]).max(x[3]) >= 5), 13, 16)),
            ],
            "SNEW",
        ),
        f(
            "false_pref",
            "partner opens 1D and rebids 2C, S has a major and 6-10 (preference to 2D)",
            'N',
            vec![
                ('N', sh_band(shapes(|x| x[2] >= 5 && x[3] >= 4 && x[0].max(x[1]) <= 3), 11, 15)),
                ('S', sh_band(shapes(|x| x[0].max(x[1]) == 4 && (2..=3).contains(&x[2]) && x[3] <= 4), 6, 10)),
            ],
            "NSEW",
        ),
        f(
            "negx_rev",
            "partner opens 1D, East overcalls 1H, S doubles; partner shows spades over their raise",
            'N',
            vec![
                ('N', sh_band(shapes(|x| x[2] >= 5 && x[0] == 4 && x[1] <= 2), 11, 15)),
                ('E', sh_band(shapes(|x| x[1] >= 6), 9, 14)),
                ('S', sh_band(shapes(|x| x[0] == 4 && x[1] <= 3), 6, 10)),
                ('W', sh_band(shapes(|x| x[1] >= 3), 5, 9)),
            ],
            "NESW",
        ),
        f(
            "f1nt_lr",
            "partner opens 1S, S has three spades and 10-12 (forcing 1NT, then the limit raise)",
            'N',
            vec![('N', sh_band(shapes(|x| x[0] == 5 && x[1] <= 4), 11, 15)), ('S', sh_band(shapes(|x| x[0] == 3 && x[1].max(x[2]).max(x[3]) <= 4), 10, 12))],
            "NSEW",
        ),
        f(
            "kokish",
            "partner opens a strong 2C with 23-27, S is weak (2C-2D-2H Kokish relay)",
            'N',
            vec![('N', sh_band(shapes(|x| x[1] >= 4 && mx(x) <= 5), 23, 27)), ('S', band(0, 7))],
            "NSEW",
        ),
        f(
            "p1c_int",
            "partner opens a strong 1C, East overcalls at the one level, S has 8-11 balanced",
            'N',
            vec![('N', band(16, 20)), ('E', sh_band(shapes(|x| x[2].max(x[1]).max(x[0]) >= 5), 8, 13)), ('S', spec(vec![], Some(band_x(8, 11, balanced))))],
            "NESW",
        ),
        f(
            "p2c_maj",
            "partner opens a Precision 2C, S has five spades, four hearts and 11+",
            'N',
            vec![('N', sh_band(shapes(|x| x[3] >= 6 && x[0].max(x[1]) <= 3), 11, 15)), ('S', sh_band(shapes(|x| x[0] == 5 && x[1] == 4), 11, 15))],
            "NSEW",
        ),
        f(
            "p1c1h_stay",
            "partner opens a strong 1C balanced, S has 8-13 balanced with a four-card major (1C-1H-1NT-2C Stayman)",
            'N',
            vec![
                ('N', sh_bx(shapes(|x| x[0].max(x[1]) <= 4), 16, 19, balanced)),
                ('S', sh_bx(shapes(|x| x[0].max(x[1]) == 4 && mx(x) <= 4), 8, 13, balanced)),
            ],
            "NSEW",
        ),
        f(
            "p1c1h_stay_o",
            "S opens a strong 1C balanced, partner has 8-13 balanced with a four-card major (answers to Stayman after 1C-1H-1NT)",
            'S',
            vec![
                ('S', sh_bx(shapes(|x| x[0].max(x[1]) <= 4), 16, 19, balanced)),
                ('N', sh_bx(shapes(|x| x[0].max(x[1]) == 4 && mx(x) <= 4), 8, 13, balanced)),
            ],
            "SNEW",
        ),
        f(
            "p1c_x",
            "partner opens a strong 1C, East doubles (majors), S has 8-13 balanced (1H switch over X)",
            'N',
            vec![
                ('N', okspec(|h| 16 <= hcp(h) && hcp(h) <= 21 && !balanced(h))),
                ('E', sh_band(shapes(|x| x[0].min(x[1]) >= 4 && x[0].max(x[1]) <= 5), 9, 13)),
                ('S', spec(vec![], Some(band_x(8, 13, balanced)))),
            ],
            "NESW",
        ),
        f(
            "drury_resp",
            "S passed, partner opens 1M in third seat, S has three trumps and 10-11 (reverse Drury 2C)",
            'S',
            vec![
                ('S', sh_band(shapes(|x| x[0] == 3 && mx(x) <= 4), 10, 11)),
                ('N', sh_band(shapes(|x| x[0] >= 5 && x[1] <= 4), 11, 15)),
                ('W', weak()),
                ('E', weak()),
            ],
            "SNWE",
        ),
        f(
            "drury_open",
            "partner passed, S opens 1M in third seat, partner has three trumps and 10-11 (opener over Drury)",
            'N',
            vec![
                ('N', sh_band(shapes(|x| x[0] == 3 && mx(x) <= 4), 10, 11)),
                ('S', sh_band(shapes(|x| x[0] >= 5 && x[1] <= 4), 10, 16)),
                ('E', weak()),
                ('W', weak()),
            ],
            "NSEW",
        ),
    ]
}

const RK: &str = "AKQJT98765432";

fn full_deck() -> Vec<Card> {
    let mut v = vec![];
    for s in 0..4u8 {
        for r in 0..13u8 {
            v.push(Card::new(s, r));
        }
    }
    v
}

fn draw(rng: &mut PyRandom, pool: &[Card], shp: Option<&Vec<Sh>>, ok: Option<&Ok>, tries: usize) -> Option<Vec<Card>> {
    'outer: for _ in 0..tries {
        let h: Vec<Card>;
        if let Some(shp) = shp {
            let mut hh: Vec<Card> = vec![];
            let pick = *rng.choice(shp);
            for (s, n) in pick.iter().enumerate() {
                let cs: Vec<Card> = pool.iter().filter(|c| c.suit as usize == s).cloned().collect();
                if *n < 0 || *n as usize > cs.len() {
                    continue 'outer;
                }
                hh.extend(rng.sample(&cs, *n as usize));
            }
            h = hh;
        } else {
            h = rng.sample(pool, 13);
        }
        if ok.map(|f| f(&h)).unwrap_or(true) {
            return Some(h);
        }
    }
    None
}

fn deal(rng: &mut PyRandom, specs: &[(char, Spec)], order: &str, tries: usize) -> Option<[Vec<Card>; 4]> {
    let none = Spec { shapes: None, ok: None };
    'tries: for _ in 0..tries {
        let mut left = full_deck();
        let mut hands: [Vec<Card>; 4] = Default::default();
        for (i, seat) in order.chars().enumerate() {
            let sp = specs.iter().find(|(c, _)| *c == seat).map(|(_, s)| s).unwrap_or(&none);
            let h: Vec<Card>;
            if i == 3 {
                h = left.clone();
                if let Some(shp) = &sp.shapes {
                    if !shp.contains(&lens(&h)) {
                        continue 'tries;
                    }
                }
                if let Some(ok) = &sp.ok {
                    if !ok(&h) {
                        continue 'tries;
                    }
                }
            } else {
                match draw(rng, &left.clone(), sp.shapes.as_ref(), sp.ok.as_ref(), 400) {
                    Some(x) => h = x,
                    None => continue 'tries,
                }
            }
            left.retain(|c| !h.contains(c));
            hands["NESW".find(seat).unwrap()] = h;
        }
        return Some(hands);
    }
    None
}

fn shape_weight(sh: &Sh) -> f64 {
    const C13: [f64; 14] = [1.0, 13.0, 78.0, 286.0, 715.0, 1287.0, 1716.0, 1716.0, 1287.0, 715.0, 286.0, 78.0, 13.0, 1.0];
    sh.iter().map(|n| C13[*n as usize]).product()
}

pub fn make_deal(rng: &mut PyRandom, fam: &Family) -> Result<(String, char, &'static str), String> {
    const VULS: [&str; 4] = ["None", "NS", "EW", "Both"];
    let mut hands = None;
    for _ in 0..200 {
        let sp: Vec<(char, Spec)> = fam
            .specs
            .iter()
            .map(|(c, v)| match &v.shapes {
                Some(shp) => {
                    let w: Vec<f64> = shp.iter().map(shape_weight).collect();
                    let pick = **rng.choices_weighted(shp, &w, 1).first().unwrap();
                    (*c, Spec { shapes: Some(vec![pick]), ok: v.ok.clone() })
                }
                None => (*c, v.clone()),
            })
            .collect();
        if let Some(h) = deal(rng, &sp, fam.order, 30) {
            hands = Some(h);
            break;
        }
    }
    let hands = match hands {
        Some(h) => h,
        None => deal(rng, &fam.specs, fam.order, 3000).ok_or_else(|| "no deal found".to_string())?,
    };
    let vul = *rng.choice(&VULS);
    let pbn = hands.iter().map(pbn_hand).collect::<Vec<_>>().join(" ");
    Ok((format!("N:{pbn}"), fam.dealer, vul))
}

fn pbn_hand(h: &Vec<Card>) -> String {
    (0..4u8)
        .map(|s| {
            let mut r: Vec<u8> = h.iter().filter(|c| c.suit == s).map(|c| c.rank).collect();
            r.sort();
            r.iter().map(|x| RK.as_bytes()[*x as usize] as char).collect::<String>()
        })
        .collect::<Vec<_>>()
        .join(".")
}

fn parse_pbn(text: &str) -> [Vec<Card>; 4] {
    let body = text.trim_start_matches("N:");
    let mut out: [Vec<Card>; 4] = Default::default();
    for (i, part) in body.split(' ').enumerate().take(4) {
        for (s, suit) in part.split('.').enumerate() {
            for ch in suit.chars() {
                out[i].push(Card::new(s as u8, RK.find(ch).unwrap() as u8));
            }
        }
    }
    out
}

pub fn make_deck(key: &str, n: usize, seed: u128) -> Result<Vec<BoardState>, String> {
    let fams = families();
    let fam = fams.iter().find(|x| x.key == key).ok_or_else(|| format!("no family {key}"))?;
    let mut rng = PyRandom::new(seed);
    let mut boards = vec![];
    for i in 0..n {
        let (pbn, dealer, vul) = make_deal(&mut rng, fam)?;
        let hands = parse_pbn(&pbn);
        let v = match vul {
            "NS" => Vulnerability::NS,
            "EW" => Vulnerability::EW,
            "Both" => Vulnerability::Both,
            _ => Vulnerability::None,
        };
        let mut b = BoardState { board_number: i as i64 + 1, dealer: "NESW".find(dealer).unwrap() as Seat, vulnerability: Some(v), ..Default::default() };
        for s in 0..4 {
            b.hands[s] = Some(Hand { cards: hands[s].clone() });
        }
        boards.push(b);
    }
    Ok(boards)
}

const SYSTEM_PREFIXES: &[(&[&str], &[&str])] = &[
    (&["p1c", "p2c", "p1d", "p2d"], &["Precision"]),
    (&["acol_", "s2_", "wnt_", "benj"], &["Acol"]),
    (&["two_one", "kokish", "f1nt"], &["TwoOverOne"]),
    (&["drury"], &["TwoOverOne", "SAYC", "Precision"]),
];

pub fn fits(family: &str, system: &str, legacy: bool) -> bool {
    if system.is_empty() {
        return true;
    }
    let name = if legacy { system } else { system.strip_prefix("Standard").unwrap_or(system) };
    for (prefixes, systems) in SYSTEM_PREFIXES {
        if prefixes.iter().any(|p| family.starts_with(p)) {
            return systems.iter().any(|s| name.starts_with(s));
        }
    }
    true
}

pub fn decks_for(system: &str, legacy: bool) -> Vec<(&'static str, &'static str)> {
    let mut v: Vec<(&'static str, &'static str)> = families().iter().filter(|x| fits(x.key, system, legacy)).map(|x| (x.key, x.focus)).collect();
    v.sort_by_key(|a| a.1.to_lowercase());
    v
}

pub fn label_of(desc: &str) -> String {
    let mut c = desc.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

#[derive(Clone, Debug)]
pub struct DeckPage {
    pub system: String,
    pub sel: usize,
    pub count: String,
    pub note: String,
}

impl DeckPage {
    pub fn click(&mut self, k: usize, i: usize) {
        if k == 5 {
            self.sel = i;
        }
    }
    pub fn n(&self) -> usize {
        self.count.trim().parse::<i64>().unwrap_or(10).clamp(1, 50) as usize
    }
}

pub fn layout(d: &DeckPage, _s: &State) -> Layout {
    let decks = decks_for(&d.system, false);
    let mut rows: Vec<(PrefRow, Act)> = vec![];
    for (i, (_, desc)) in decks.iter().enumerate() {
        rows.push(radio(&label_of(desc), d.sel == i, Act::U10(5, i)));
    }
    rows.push((
        PrefRow { kind: 7, label: "Number of deals (1 to 50)".into(), options: slint::ModelRc::new(slint::VecModel::from(vec![slint::SharedString::from(d.count.as_str())])), ..blank() },
        Act::U10(6, 0),
    ));
    Layout {
        title: "Lesson deck".into(),
        intro: format!("Situation ({}): a run of deals built around one situation, you at South; Next deal moves through them.", crate::u10::display_name(&d.system)),
        btn0: "Cancel".into(),
        btn1: "".into(),
        btn2: "OK".into(),
        rows,
    }
}

fn seed_now() -> u128 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(1)
}

impl Ctl {
    pub fn open_deck(&self) {
        let sys = {
            let s = self.shared.lock().unwrap();
            if s.env.is_err() {
                return;
            }
            s.settings.side_names().0
        };
        if decks_for(&sys, false).is_empty() {
            self.open_overlay("Lesson deck", "No lesson decks for this system.");
            return;
        }
        self.u10_open(crate::u10::Page::Deck(DeckPage { system: sys, sel: 0, count: "10".into(), note: String::new() }));
    }

    pub fn deck_count_edited(&self, t: &str) {
        let mut s = self.shared.lock().unwrap();
        if let Some(crate::forms::Form::U10(crate::u10::Page::Deck(d))) = s.fm.active.as_mut() {
            d.count = t.to_string();
        }
    }

    pub fn deck_ok(&self, d: DeckPage) {
        let decks = decks_for(&d.system, false);
        let Some((key, desc)) = decks.get(d.sel).cloned() else { return };
        let n = d.n();
        match make_deck(key, n, seed_now()) {
            Err(e) => {
                self.open_overlay("Lesson deck", &format!("Could not deal the lesson deck:\n{e}"));
            }
            Ok(boards) => {
                {
                    let mut s = self.shared.lock().unwrap();
                    s.fm.active = None;
                    s.fm.u.queue = boards.into();
                    s.fm.u.deck_total = n;
                    s.fm.u.deck_done = 0;
                    s.fm.u.deck_label = label_of(desc);
                }
                if let Some(w) = self.win.upgrade() {
                    w.invoke_focus_host();
                }
                self.new_deal();
                self.show();
            }
        }
    }
}

pub fn dump_case(d: &serde_json::Value) -> serde_json::Value {
    use serde_json::json;
    if d["kind"] == "decks" {
        let sys = d["system"].as_str().unwrap_or("");
        let legacy = d["legacy"].as_bool().unwrap_or(false);
        return json!({"families": decks_for(sys, legacy).iter().map(|(k, v)| json!([k, v])).collect::<Vec<_>>(), "all": families().len()});
    }
    let fams = families();
    let fam = fams.iter().find(|x| x.key == d["family"].as_str().unwrap()).unwrap();
    let mut rng = PyRandom::new(d["seed"].as_u64().unwrap() as u128);
    let mut out = vec![];
    for _ in 0..d["n"].as_u64().unwrap() {
        match make_deal(&mut rng, fam) {
            Ok((pbn, dealer, vul)) => out.push(json!([pbn, dealer.to_string(), vul])),
            Err(e) => out.push(json!([e, "", ""])),
        }
    }
    json!({"boards": out})
}
