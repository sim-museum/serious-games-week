// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::bidder::{bid_sim as bs, side_systems};
use crate::bidder_base as bb;
use crate::bidding_systems::{self as sysm, BiddingSystem};
use crate::models::{suit_to_char, Card, BoardState, Seat, Vulnerability, NOTRUMP};
use crate::play::{learned_infer as li, native_lead};
use iq_common::pyrandom::PyRandom;
use std::path::Path;
use std::sync::Mutex;

type R<T> = Result<T, String>;

pub const MIN_SAMPLES: usize = 16;

#[derive(Clone, Debug)]
pub struct Settings {
    pub enabled: bool,
    pub n_samples: i64,
    pub budget: f64,
    pub lead_stall: i64,
    pub sig: bool,
    pub sig_margin: f64,
    pub sig_t: f64,
    pub learned: String,
    pub learned_alpha: f64,
    pub learned_cap: f64,
    pub diag: bool,
}

fn env(name: &str) -> Option<String> {
    std::env::var(name).ok()
}
fn env_i(name: &str, d: i64) -> i64 {
    env(name).and_then(|v| v.trim().replace('_', "").parse::<i64>().ok()).unwrap_or(d)
}
fn env_f(name: &str, d: f64) -> f64 {
    env(name).and_then(|v| v.trim().replace('_', "").parse::<f64>().ok()).unwrap_or(d)
}

fn from_env() -> Settings {
    Settings {
        enabled: env("BIQ_LEAD_SIM").unwrap_or_else(|| "1".into()) == "1",
        n_samples: env_i("BIQ_LEAD_SIM_SAMPLES", 48),
        budget: env_f("BIQ_LEAD_SIM_BUDGET", 8.0),
        lead_stall: env_i("BIQ_LEAD_SAMPLER_STALL", 300),
        sig: env("BIQ_LEAD_SIM_SIG").unwrap_or_else(|| "0".into()) == "1",
        sig_margin: env_f("BIQ_LEAD_SIM_MARGIN", 0.5),
        sig_t: env_f("BIQ_LEAD_SIM_T", 2.0),
        learned: li::py_strip(&env("BIQ_LEARNED_INFER").unwrap_or_else(|| "sample".into())).to_lowercase(),
        learned_alpha: env_f("BIQ_LEARNED_INFER_ALPHA", 1.0),
        learned_cap: env_f("BIQ_LEARNED_INFER_CAP", 8.0),
        diag: env("BIQ_LEAD_SIM_DIAG").unwrap_or_else(|| "0".into()) == "1",
    }
}

static SETTINGS: Mutex<Option<Settings>> = Mutex::new(None);

pub fn settings() -> Settings {
    SETTINGS.lock().unwrap().get_or_insert_with(from_env).clone()
}

pub fn settings_mut(f: impl FnOnce(&mut Settings)) {
    let mut g = SETTINGS.lock().unwrap();
    f(g.get_or_insert_with(from_env));
}

pub fn reset_from_env() {
    *SETTINGS.lock().unwrap() = Some(from_env());
}

pub fn set_enabled(on: bool) {
    settings_mut(|s| s.enabled = on);
}

pub type Lay = Vec<(i64, Vec<i64>)>;

#[derive(Clone, Debug, Default)]
pub struct Last {
    pub feats: Option<Vec<Vec<(i64, Vec<i64>)>>>,
    pub core: Option<LastCore>,
    pub final_: Option<i64>,
}

#[derive(Clone, Debug)]
pub struct LastCore {
    pub rule: i64,
    pub best: i64,
    pub gain: f64,
    pub t: f64,
    pub n: i64,
    pub learned: String,
    pub ess: f64,
    pub ess_is_int: bool,
}

static LAST: Mutex<Last> = Mutex::new(Last { feats: None, core: None, final_: None });

pub fn last() -> Last {
    LAST.lock().unwrap().clone()
}

pub fn last_clear() {
    *LAST.lock().unwrap() = Last::default();
}

#[derive(Clone, Debug)]
pub struct View {
    pub tables: li::Tables,
    pub my: Vec<i64>,
}

pub static VIEW_OVERRIDE: Mutex<Option<Option<View>>> = Mutex::new(None);

pub struct Dirs<'a> {
    pub dd: &'a Path,
    pub sys: &'a Path,
}

pub fn learned_view(board: &BoardState, seat: Seat, hand: &crate::models::Hand, d: &Dirs) -> Option<View> {
    if let Some(o) = VIEW_OVERRIDE.lock().unwrap().clone() {
        return o;
    }
    (|| -> R<Option<View>> {
        if !li::available() {
            return Ok(None);
        }
        let my: Vec<i64> = hand.cards.iter().map(|c| bs::_code(c) as i64).collect();
        let ps = bs::play_system(d.sys);
        let name: String = ps.as_ref().map(|p| p.name.clone()).filter(|n| !n.is_empty()).unwrap_or_else(|| "SAYC".to_string());
        let mut systems: Vec<Option<String>> = Vec::new();
        for s in 0..4u8 {
            let sys_s = if side_systems::active() { side_systems::for_seat(s, ps.as_ref()) } else { None };
            systems.push(Some(sys_s.map(|x| x.name).filter(|n| !n.is_empty()).unwrap_or_else(|| name.clone())));
        }
        let vul = board.vul();
        let vns = matches!(vul, Vulnerability::NS | Vulnerability::Both);
        let vew = matches!(vul, Vulnerability::EW | Vulnerability::Both);
        let calls: Vec<li::CallArg> = board.auction.iter().map(|b| li::CallArg::Bid(b.clone())).collect();
        let pred = li::predict(&calls, board.dealer as i64, seat as i64, vns, vew, &my, None, Some(&systems), None)?;
        let Some(pred) = pred else { return Ok(None) };
        let pin: Vec<(i64, li::PredIn)> = pred
            .into_iter()
            .map(|(r, p)| (r, li::PredIn { len: p.len.iter().map(|&x| x as f64).collect(), hcp: p.hcp.iter().map(|&x| x as f64).collect(), f32: true }))
            .collect();
        let prior = li::prior_tables(&my);
        Ok(Some(View { tables: li::logratio_tables(&pin, &prior, 0.02, -8.0, 6.0), my }))
    })()
    .ok()
    .flatten()
}

pub fn choose_opening_lead(board: &BoardState, seat: Seat, rule_card: Card, system: Option<&BiddingSystem>, d: &Dirs) -> Option<(Card, String)> {
    if !settings().enabled || board.contract.is_none() {
        return None;
    }
    choose(board, seat, rule_card, system, d).ok().flatten()
}

fn pymax_first(xs: &[f64]) -> f64 {
    let mut m = xs[0];
    for &x in &xs[1..] {
        if x > m {
            m = x;
        }
    }
    m
}

fn py_round1(x: f64) -> f64 {
    format!("{:.1}", x).parse::<f64>().unwrap_or(x)
}

fn choose(board: &BoardState, seat: Seat, rule_card: Card, system: Option<&BiddingSystem>, d: &Dirs) -> R<Option<(Card, String)>> {
    let st = settings();
    let hand = board.hand(seat).ok_or("KeyError")?;
    if hand.cards.len() != 13 || board.auction.len() < 4 {
        return Ok(None);
    }
    let system: BiddingSystem = match system.cloned().or_else(|| bs::sampler_system(d.sys, None)) {
        Some(s) => s,
        None => sysm::get_system(d.sys, "SAYC"),
    };
    let t0 = bs::now();
    let state = bb::parse_auction(seat, board.dealer, &board.auction, board.vul());
    let seed = bs::_seed(&state, hand) ^ 0x1EAD;
    let mut weights: Option<Vec<f64>> = None;
    let learned: Option<View> = if st.learned == "weight" || st.learned == "sample" { learned_view(board, seat, hand, d) } else { None };
    let mut layouts: Vec<Lay>;
    if learned.is_some() && st.learned == "sample" {
        layouts = Vec::new();
    } else {
        let mut rng = PyRandom::new(seed as u128);
        let mut sampler = bs::Sampler::new(d.dd, &state, hand, &system, &mut rng, t0 + st.budget * 3.0, Some(st.lead_stall));
        let raw = sampler.sample(st.n_samples as usize);
        let hidden = sampler.hidden.clone();
        layouts = raw.iter().map(|lay| hidden.iter().map(|&s| (s as i64, lay[s as usize].iter().map(|&c| c as i64).collect())).collect()).collect();
    }
    if let Some(View { tables, my }) = &learned {
        if st.learned == "sample" {
            let mut rng = PyRandom::new(seed as u128);
            layouts = li::sample_layouts(tables, my, seat as i64, st.n_samples, &mut rng, 400, 12, st.learned_alpha)?;
        } else if layouts.len() >= MIN_SAMPLES {
            let mut lr = Vec::new();
            for lay in &layouts {
                lr.push(li::layout_logratio(tables, lay, seat as i64, st.learned_alpha)?);
            }
            let top = pymax_first(&lr);
            let w: Vec<f64> = lr.iter().map(|&x| (x - top).exp()).collect();
            let mean = bs::psum(&w) / w.len() as f64;
            if mean == 0.0 {
                return Err("ZeroDivisionError".into());
            }
            let w: Vec<f64> = w.iter().map(|&x| { let q = x / mean; if st.learned_cap < q { st.learned_cap } else { q } }).collect();
            let mean = bs::psum(&w) / w.len() as f64;
            if mean == 0.0 {
                return Err("ZeroDivisionError".into());
            }
            weights = Some(w.iter().map(|&x| x / mean).collect());
        }
    }
    if st.diag {
        let feats: Vec<Vec<(i64, Vec<i64>)>> = layouts
            .iter()
            .map(|lay| {
                lay.iter()
                    .map(|(k, v)| {
                        let mut f: Vec<i64> = (0..4i64).map(|s| v.iter().filter(|&&c| c / 13 == s).count() as i64).collect();
                        f.push(v.iter().map(|&c| li::HCP_OF_RANK[(c % 13) as usize]).sum());
                        (*k, f)
                    })
                    .collect()
            })
            .collect();
        LAST.lock().unwrap().feats = Some(feats);
    }
    if layouts.len() < MIN_SAMPLES {
        return Ok(None);
    }
    let mine: Vec<u8> = hand.cards.iter().map(bs::_code).collect();
    let mut pbns: Vec<String> = Vec::new();
    for lay in &layouts {
        let mut full: bs::Layout = Default::default();
        for (s, v) in lay {
            full[*s as usize] = v.iter().map(|&c| c as u8).collect();
        }
        full[seat as usize] = mine.clone();
        pbns.push(bs::_pbn(&full));
    }
    let c = board.contract.ok_or("contract")?;
    let refs: Vec<&str> = pbns.iter().map(|s| s.as_str()).collect();
    let res = crate::dds::solve(c.suit as i32 + 1, seat as i32, &[], &refs, 3);
    let n = pbns.len();
    let dbl: i64 = if c.redoubled { 2 } else if c.doubled { 1 } else { 0 };
    let vul = bs::_side_vul(board.vul(), c.declarer);
    let defence_score = |t: i32| -> i64 { -bs::duplicate_score(c.level as i64, c.suit, 13 - t as i64, vul, dbl) };
    let mut scores: Vec<(u8, Vec<i64>)> = Vec::new();
    for (code, tricks) in &res {
        if !mine.contains(code) || tricks.len() != n {
            continue;
        }
        scores.push((*code, tricks.iter().map(|&t| defence_score(t)).collect()));
    }
    let rc = bs::_code(&rule_card);
    let Some(base) = scores.iter().find(|(k, _)| *k == rc).map(|(_, v)| v.clone()) else { return Ok(None) };
    if scores.len() < 2 {
        return Ok(None);
    }
    let wt: Vec<f64> = weights.clone().unwrap_or_else(|| vec![1.0; n]);
    let nf = n as f64;
    let mut gain: Vec<(u8, f64)> = Vec::new();
    for (code, sc) in &scores {
        let terms: Vec<f64> = wt.iter().zip(sc.iter().zip(base.iter())).map(|(&w, (&a, &b))| w * bs::_imp((a - b) as f64) as f64).collect();
        gain.push((*code, bs::psum(&terms) / nf));
    }
    let res_of = |code: u8| -> &Vec<i32> { &res.iter().find(|(k, _)| *k == code).unwrap().1 };
    let tricks_avg: Vec<(u8, f64)> = scores
        .iter()
        .map(|(code, _)| {
            let terms: Vec<f64> = wt.iter().zip(res_of(*code).iter()).map(|(&w, &t)| w * t as f64).collect();
            (*code, bs::psum(&terms) / nf)
        })
        .collect();
    let mut bi = 0usize;
    for i in 1..gain.len() {
        let (g, t) = (gain[i].1, tricks_avg[i].1);
        let (g0, t0_) = (gain[bi].1, tricks_avg[bi].1);
        if g > g0 || (g == g0 && t > t0_) {
            bi = i;
        }
    }
    let mut best = gain[bi].0;
    let gbest = gain[bi].1;
    let tbest = tricks_avg[bi].1;
    let sc_best = &scores.iter().find(|(k, _)| *k == best).unwrap().1;
    let per: Vec<f64> = wt.iter().zip(sc_best.iter().zip(base.iter())).map(|(&w, (&a, &b))| w * bs::_imp((a - b) as f64) as f64).collect();
    let var = bs::psum(&per.iter().map(|&x| (x - gbest).powf(2.0)).collect::<Vec<_>>()) / ((n as i64 - 1).max(1)) as f64;
    let se = if n > 1 { (var / nf).sqrt() } else { f64::INFINITY };
    let tval = if se > 0.0 { gbest / se } else if gbest > 0.0 { f64::INFINITY } else { 0.0 };
    let feats = LAST.lock().unwrap().feats.clone();
    {
        let mut l = LAST.lock().unwrap();
        *l = Last::default();
        l.feats = feats;
        let (ess, ess_is_int) = if weights.is_some() {
            let sq = bs::psum(&wt.iter().map(|&w| w * w).collect::<Vec<_>>());
            if sq == 0.0 {
                return Err("ZeroDivisionError".into());
            }
            (py_round1((n * n) as f64 / sq), false)
        } else {
            (n as f64, true)
        };
        l.core = Some(LastCore {
            rule: rc as i64,
            best: best as i64,
            gain: gbest,
            t: tval,
            n: n as i64,
            learned: if learned.is_some() { st.learned.clone() } else { "off".to_string() },
            ess,
            ess_is_int,
        });
    }
    if gbest <= 0.05 {
        return Ok(None);
    }
    if st.sig && (gbest < st.sig_margin || tval < st.sig_t) {
        return Ok(None);
    }
    let suit = best / 13;
    let mut in_suit: Vec<u8> = mine.iter().cloned().filter(|x| x / 13 == suit).collect();
    in_suit.sort_by_key(|x| x % 13);
    let cards: Vec<Card> = in_suit.iter().map(|&x| Card::from_code52(x)).collect();
    let tr = c.suit != NOTRUMP;
    if let Ok(conv) = native_lead::pick_card_from_suit_conv(&cards, tr, false, if tr { Some(c.suit) } else { None }, &native_lead::lead_conv_for(seat)) {
        let cc = bs::_code(&conv);
        if let Some((_, g)) = gain.iter().find(|(k, _)| *k == cc) {
            if *g >= gbest - 0.05 {
                best = cc;
            }
        }
    }
    let card = Card::from_code52(best);
    LAST.lock().unwrap().final_ = Some(best as i64);
    let (gb, tb) = {
        let g = gain.iter().find(|(k, _)| *k == best).unwrap().1;
        let t = tricks_avg.iter().find(|(k, _)| *k == best).unwrap().1;
        (g, t)
    };
    let _ = tbest;
    let rk = b"AKQJT98765432";
    let why = format!(
        "Simulated lead: {} layouts consistent with the auction, double-dummy; {}{} averages {:.2} defensive tricks, {:+.1} IMP over the table lead ({}{}).",
        n,
        suit_to_char(card.suit),
        rk[card.rank as usize] as char,
        tb,
        gb,
        suit_to_char(rule_card.suit),
        rk[rule_card.rank as usize] as char
    );
    Ok(Some((card, why)))
}
