// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![allow(non_snake_case)]

use super::Fun;
use crate::bidding_systems::{get_system, BiddingSystem};
use crate::models::{seat_is_ns, seat_next, Seat};
use std::path::Path;
use std::sync::Mutex;

#[derive(Clone, Debug)]
pub enum SysArg {
    None,
    Name(String),
    Obj(BiddingSystem),
}

static SIDES: Mutex<[Option<BiddingSystem>; 2]> = Mutex::new([None, None]);

pub fn _resolve(dir: &Path, s: &SysArg) -> Option<BiddingSystem> {
    match s {
        SysArg::None => None,
        SysArg::Name(n) if n.is_empty() => None,
        SysArg::Name(n) => Some(get_system(dir, n)),
        SysArg::Obj(o) => Some(o.clone()),
    }
}

pub fn set_sides(dir: &Path, ns: &SysArg, ew: &SysArg) {
    let a = _resolve(dir, ns);
    if crate::fixes::on("SIDES_ATOMIC_SET") {
        let b = _resolve(dir, ew);
        let mut g = SIDES.lock().unwrap();
        g[0] = a;
        g[1] = b;
        return;
    }
    SIDES.lock().unwrap()[0] = a;
    let b = _resolve(dir, ew);
    SIDES.lock().unwrap()[1] = b;
}

pub fn active() -> bool {
    let g = SIDES.lock().unwrap();
    g[0].is_some() || g[1].is_some()
}

pub fn side_of(seat: Seat) -> &'static str {
    if seat_is_ns(seat) { "NS" } else { "EW" }
}

pub fn for_seat(seat: Seat, default: Option<&BiddingSystem>) -> Option<BiddingSystem> {
    let g = SIDES.lock().unwrap();
    match &g[if seat_is_ns(seat) { 0 } else { 1 }] {
        None => default.cloned(),
        Some(s) => Some(s.clone()),
    }
}

pub fn opponents_of(seat: Seat, default: Option<&BiddingSystem>) -> Option<BiddingSystem> {
    for_seat(seat_next(seat), default)
}

pub fn names() -> Vec<(&'static str, Option<String>)> {
    let g = SIDES.lock().unwrap();
    vec![("NS", g[0].as_ref().map(|s| s.name.clone())), ("EW", g[1].as_ref().map(|s| s.name.clone()))]
}

pub fn same(a: &SysArg, b: &SysArg, identical: bool) -> bool {
    if identical {
        return true;
    }
    let nm = |x: &SysArg| -> Option<String> {
        match x {
            SysArg::None => None,
            SysArg::Name(n) => Some(n.clone()),
            SysArg::Obj(o) => Some(o.name.clone()),
        }
    };
    let (na, nb) = (nm(a), nm(b));
    na.is_some() && na == nb
}

#[derive(Clone, Debug, Default)]
pub struct Prefs {
    pub native_bidding_system: Option<String>,
    pub ns_bidding_system: Option<String>,
    pub ew_bidding_system: Option<String>,
}

fn or_default(v: &Option<String>, d: &str) -> String {
    match v {
        Some(s) if !s.is_empty() => s.clone(),
        _ => d.to_string(),
    }
}

pub fn side_names_from_prefs(prefs: Option<&Prefs>) -> (String, String) {
    match prefs {
        None => ("Precision90M".into(), "Precision90M".into()),
        Some(p) => {
            let native = or_default(&p.native_bidding_system, "Precision90M");
            (or_default(&p.ns_bidding_system, &native), or_default(&p.ew_bidding_system, &native))
        }
    }
}

pub fn clear(dir: &Path) {
    set_sides(dir, &SysArg::None, &SysArg::None);
}

pub const FNS: &[(&str, Fun)] = &[];

pub fn set_from_prefs(dir: &Path, prefs: Option<&Prefs>) -> (String, String) {
    let n = side_names_from_prefs(prefs);
    if n.0 == n.1 {
        clear(dir);
    } else {
        set_sides(dir, &SysArg::Name(n.0.clone()), &SysArg::Name(n.1.clone()));
    }
    n
}
