// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::bidder::side_systems::{self, SysArg};
use biq_core::bidding_systems::get_system;
use biq_core::play::signals;
use biq_ui::paths;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

fn main() {
    biq_ui::testenv::isolate();
    let env = paths::find_env().expect("env");
    let mut bad = 0;

    signals::apply_conventions(false, Some(([true, true], [true, true])));
    let stop = Arc::new(AtomicBool::new(false));
    let s2 = stop.clone();
    let w = std::thread::spawn(move || {
        while !s2.load(Ordering::SeqCst) {
            signals::apply_conventions(false, Some(([true, true], [true, true])));
        }
    });
    let mut wrong = 0u64;
    let n = 3_000_000u64;
    for i in 0..n {
        let seat = (i % 4) as u8;
        if !signals::att_upside(seat) || !signals::count_upside(seat) {
            wrong += 1;
        }
    }
    stop.store(true, Ordering::SeqCst);
    w.join().unwrap();
    println!("{} signals: {wrong} of {n} reads gave the table default instead of the side's agreement", if wrong == 0 { "ok  " } else { "FAIL" });
    if wrong > 0 {
        bad += 1;
    }

    let names = [("SAYC", "TwoOverOne"), ("Precision90M", "StandardAcol")];
    for (a, b) in names {
        let _ = (get_system(&env.sys_dir, a), get_system(&env.sys_dir, b));
    }
    side_systems::set_sides(&env.sys_dir, &SysArg::Name(names[0].0.into()), &SysArg::Name(names[0].1.into()));
    let stop = Arc::new(AtomicBool::new(false));
    let s2 = stop.clone();
    let sd = env.sys_dir.clone();
    let w = std::thread::spawn(move || {
        let mut k = 0usize;
        while !s2.load(Ordering::SeqCst) {
            k ^= 1;
            side_systems::set_sides(&sd, &SysArg::Name(names[k].0.into()), &SysArg::Name(names[k].1.into()));
        }
    });
    let mut torn = 0u64;
    let n = 400_000u64;
    for _ in 0..n {
        let v = side_systems::names();
        let (ns, ew) = (v[0].1.clone().unwrap_or_default(), v[1].1.clone().unwrap_or_default());
        if !names.iter().any(|(a, b)| *a == ns && *b == ew) {
            torn += 1;
        }
    }
    stop.store(true, Ordering::SeqCst);
    w.join().unwrap();
    println!("{} sides: {torn} of {n} reads saw a mix of two pairs", if torn == 0 { "ok  " } else { "FAIL" });
    if torn > 0 {
        bad += 1;
    }
    biq_core::game::exit_clean(if bad == 0 { 0 } else { 1 });
}
