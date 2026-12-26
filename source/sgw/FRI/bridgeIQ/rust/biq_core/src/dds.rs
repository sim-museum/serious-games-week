// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::ffi::{c_char, c_int};
use std::sync::{Mutex, Once};

pub const MAXNOOFTABLES: usize = 40;

#[repr(C)]
#[derive(Clone, Copy)]
struct DealPbn {
    trump: c_int,
    first: c_int,
    current_trick_suit: [c_int; 3],
    current_trick_rank: [c_int; 3],
    remain_cards: [c_char; 80],
}

#[repr(C)]
#[derive(Clone, Copy)]
struct FutureTricks {
    nodes: c_int,
    cards: c_int,
    suit: [c_int; 13],
    rank: [c_int; 13],
    equals: [c_int; 13],
    score: [c_int; 13],
}

#[repr(C)]
#[derive(Clone, Copy)]
struct DdTableDealPbn {
    cards: [c_char; 80],
}

#[repr(C)]
#[derive(Clone, Copy)]
struct DdTableResults {
    res_table: [[c_int; 4]; 5],
}

#[repr(C)]
struct DdTableDealsPbn {
    no_of_tables: c_int,
    deals: [DdTableDealPbn; MAXNOOFTABLES * 5],
}

#[repr(C)]
struct DdTablesRes {
    no_of_boards: c_int,
    results: [DdTableResults; MAXNOOFTABLES * 5],
}

#[repr(C)]
#[derive(Clone, Copy)]
struct ParResults {
    par_score: [[c_char; 16]; 2],
    par_contracts_string: [[c_char; 128]; 2],
}

#[repr(C)]
struct AllParResults {
    presults: [ParResults; MAXNOOFTABLES],
}

type FnSolve = unsafe extern "C" fn(DealPbn, c_int, c_int, c_int, *mut FutureTricks, c_int) -> c_int;
type FnTable = unsafe extern "C" fn(DdTableDealPbn, *mut DdTableResults) -> c_int;
type FnAll = unsafe extern "C" fn(*mut DdTableDealsPbn, c_int, *mut c_int, *mut DdTablesRes, *mut AllParResults) -> c_int;
type FnErr = unsafe extern "C" fn(c_int, *mut c_char);
type FnThreads = unsafe extern "C" fn(c_int);
type FnResources = unsafe extern "C" fn(c_int, c_int);

struct Lib {
    solve: FnSolve,
    table: FnTable,
    all: FnAll,
    err: FnErr,
    threads: FnThreads,
    resources: Option<FnResources>,
}

pub const LIB_NAME: &str = if cfg!(windows) {
    "dds.dll"
} else if cfg!(target_vendor = "apple") {
    "libdds.dylib"
} else {
    "libdds.so.0"
};
const LIB_MISSING: &str = if cfg!(windows) {
    "dds.dll not found (it belongs next to biq.exe)"
} else if cfg!(target_vendor = "apple") {
    "libdds.dylib not found (it belongs next to biq)"
} else {
    "libdds.so.0 not found (Ubuntu: sudo apt install libdds0)"
};

static FOUND_AT: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();

pub fn use_library_at(p: &std::path::Path) {
    let _ = FOUND_AT.set(p.to_path_buf());
}

fn lib() -> &'static Lib {
    static LIB: std::sync::OnceLock<Lib> = std::sync::OnceLock::new();
    LIB.get_or_init(|| unsafe {
        let l: &'static libloading::Library = Box::leak(Box::new(
            match FOUND_AT.get() {
                Some(p) => libloading::Library::new(p),
                None => libloading::Library::new(LIB_NAME),
            }
            .expect(LIB_MISSING),
        ));
        Lib {
            solve: *l.get::<FnSolve>(b"SolveBoardPBN\0").expect("SolveBoardPBN"),
            table: *l.get::<FnTable>(b"CalcDDtablePBN\0").expect("CalcDDtablePBN"),
            all: *l.get::<FnAll>(b"CalcAllTablesPBN\0").expect("CalcAllTablesPBN"),
            err: *l.get::<FnErr>(b"ErrorMessage\0").expect("ErrorMessage"),
            threads: *l.get::<FnThreads>(b"SetMaxThreads\0").expect("SetMaxThreads"),
            resources: l.get::<FnResources>(b"SetResources\0").ok().map(|f| *f),
        }
    })
}

#[allow(non_snake_case)]
unsafe fn SolveBoardPBN(dl: DealPbn, target: c_int, solutions: c_int, mode: c_int, futp: *mut FutureTricks, thr_id: c_int) -> c_int {
    unsafe { (lib().solve)(dl, target, solutions, mode, futp, thr_id) }
}
#[allow(non_snake_case)]
unsafe fn CalcDDtablePBN(table_deal_pbn: DdTableDealPbn, tablep: *mut DdTableResults) -> c_int {
    unsafe { (lib().table)(table_deal_pbn, tablep) }
}
#[allow(non_snake_case)]
unsafe fn CalcAllTablesPBN(dealsp: *mut DdTableDealsPbn, mode: c_int, trump_filter: *mut c_int, resp: *mut DdTablesRes, presp: *mut AllParResults) -> c_int {
    unsafe { (lib().all)(dealsp, mode, trump_filter, resp, presp) }
}
#[allow(non_snake_case)]
unsafe fn ErrorMessage(code: c_int, line: *mut c_char) {
    unsafe { (lib().err)(code, line) }
}
#[allow(non_snake_case)]
unsafe fn SetMaxThreads(user_threads: c_int) {
    unsafe { (lib().threads)(user_threads) }
}

static DDS_LOCK: Mutex<()> = Mutex::new(());
static INIT: Once = Once::new();

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering as AO};

thread_local! {
    static BACKGROUND: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
static FRONT_WAITING: AtomicUsize = AtomicUsize::new(0);
static FRONT_BUSY: AtomicUsize = AtomicUsize::new(0);

pub struct FrontBusy(());
impl FrontBusy {
    pub fn new() -> Self {
        FRONT_BUSY.fetch_add(1, AO::SeqCst);
        FrontBusy(())
    }
}
impl Default for FrontBusy {
    fn default() -> Self {
        Self::new()
    }
}
impl Drop for FrontBusy {
    fn drop(&mut self) {
        FRONT_BUSY.fetch_sub(1, AO::SeqCst);
    }
}
static LK_CALLS: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];
static LK_BLOCKED: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];
static LK_WAIT_NS: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];
static LK_YIELD_NS: AtomicU64 = AtomicU64::new(0);

pub fn lock_stats() -> ([u64; 3], [u64; 3], u64) {
    let g = |i: usize| [LK_CALLS[i].load(AO::Relaxed), LK_BLOCKED[i].load(AO::Relaxed), LK_WAIT_NS[i].load(AO::Relaxed)];
    (g(0), g(1), LK_YIELD_NS.load(AO::Relaxed))
}

pub fn background_priority_on() -> bool {
    std::env::var("BIQ_CLOSED_PRIO").map(|v| v.trim() != "0").unwrap_or(true)
}

#[cfg(target_os = "linux")]
unsafe extern "C" {
    fn setpriority(which: c_int, who: u32, prio: c_int) -> c_int;
    fn gettid() -> c_int;
}

pub fn set_background_thread() {
    if !background_priority_on() {
        return;
    }
    BACKGROUND.with(|b| b.set(true));
    #[cfg(target_os = "linux")]
    unsafe {
        setpriority(0, gettid() as u32, 10);
    }
}

struct LockGuard {
    g: Option<std::sync::MutexGuard<'static, ()>>,
    bg_since: Option<std::time::Instant>,
}
impl Drop for LockGuard {
    fn drop(&mut self) {
        drop(self.g.take());
        if let Some(t) = self.bg_since.filter(|_| FRONT_BUSY.load(AO::SeqCst) > 0) {
            std::thread::sleep((t.elapsed() * 7).min(std::time::Duration::from_secs(2)));
        }
    }
}

fn lock() -> LockGuard {
    let bg = BACKGROUND.with(|b| b.get());
    let k = bg as usize;
    let t0 = std::time::Instant::now();
    if bg {
        while FRONT_WAITING.load(AO::SeqCst) > 0 {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        LK_YIELD_NS.fetch_add(t0.elapsed().as_nanos() as u64, AO::Relaxed);
    } else {
        FRONT_WAITING.fetch_add(1, AO::SeqCst);
    }
    LK_CALLS[k].fetch_add(1, AO::Relaxed);
    let t1 = std::time::Instant::now();
    let g = match DDS_LOCK.try_lock() {
        Ok(g) => g,
        Err(std::sync::TryLockError::Poisoned(e)) => e.into_inner(),
        Err(std::sync::TryLockError::WouldBlock) => {
            LK_BLOCKED[k].fetch_add(1, AO::Relaxed);
            DDS_LOCK.lock().unwrap_or_else(|e| e.into_inner())
        }
    };
    if !bg {
        FRONT_WAITING.fetch_sub(1, AO::SeqCst);
    }
    LK_WAIT_NS[k].fetch_add(t1.elapsed().as_nanos() as u64, AO::Relaxed);
    LockGuard { g: Some(lock_init(g)), bg_since: bg.then(std::time::Instant::now) }
}

fn lock_init(g: std::sync::MutexGuard<'static, ()>) -> std::sync::MutexGuard<'static, ()> {
    INIT.call_once(|| unsafe {
        let threads = std::env::var("BIQ_DDS_SLOTS").ok().and_then(|v| v.trim().parse::<c_int>().ok()).filter(|v| *v >= 1).unwrap_or(dds_threads() as c_int);
        match lib().resources {
            Some(set) => set(dds_mem_mb(), threads),
            None => SetMaxThreads(threads),
        }
    });
    g
}

pub fn hold_for_exit(timeout: std::time::Duration) -> bool {
    let end = std::time::Instant::now() + timeout;
    loop {
        match DDS_LOCK.try_lock() {
            Ok(g) => {
                std::mem::forget(g);
                return true;
            }
            Err(std::sync::TryLockError::Poisoned(e)) => {
                std::mem::forget(e.into_inner());
                return true;
            }
            Err(_) if std::time::Instant::now() >= end => return false,
            Err(_) => std::thread::sleep(std::time::Duration::from_millis(5)),
        }
    }
}

fn pbn_field<const N: usize>(s: &str) -> [c_char; N] {
    let mut out = [0 as c_char; N];
    for (o, b) in out.iter_mut().zip(s.as_bytes().iter().take(N - 1)) {
        *o = *b as c_char;
    }
    out
}

fn cstr(buf: &[c_char]) -> String {
    let bytes: Vec<u8> = buf.iter().take_while(|&&c| c != 0).map(|&c| c as u8).collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

pub fn error_message(code: i32) -> String {
    let mut buf = [0 as c_char; 80];
    unsafe { ErrorMessage(code, buf.as_mut_ptr()) };
    cstr(&buf)
}

#[inline]
fn c52_to_dds(c52: u8) -> (c_int, c_int) {
    ((c52 / 13) as c_int, 14 - (c52 % 13) as c_int)
}
#[inline]
fn dds_to_c52(suit: c_int, rank: c_int) -> u8 {
    (suit * 13 + (14 - rank)) as u8
}

pub fn solve_mode() -> i32 {
    static MODE: std::sync::OnceLock<i32> = std::sync::OnceLock::new();
    *MODE.get_or_init(|| std::env::var("BIQ_DDS_MODE").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(1))
}

pub fn dds_mem_mb() -> c_int {
    std::env::var("BIQ_DDS_MEM_MB").ok().and_then(|v| v.trim().parse::<c_int>().ok()).filter(|v| *v >= 0).unwrap_or(0)
}

pub fn dds_threads() -> usize {
    static N: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *N.get_or_init(|| {
        let cores = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
        match std::env::var("BIQ_DDS_THREADS").ok().and_then(|v| v.trim().parse::<usize>().ok()) {
            Some(n) => n.max(1).min(cores),
            None => cores.saturating_sub(2).clamp(1, 8),
        }
    })
}

pub fn solve(strain_i: i32, leader: i32, current_trick_52: &[u8], sample_pbns: &[&str], solutions: i32) -> Vec<(u8, Vec<i32>)> {
    use std::sync::atomic::Ordering::Relaxed;
    let good: Vec<&str>;
    let sample_pbns = if crate::fixes::on("DD_SIZE_GUARD") && sample_pbns.iter().any(|p| crate::dds_exact::check_solve_sizes(p, leader, current_trick_52.len()).is_err()) {
        good = sample_pbns.iter().copied().filter(|p| crate::dds_exact::check_solve_sizes(p, leader, current_trick_52.len()).is_ok()).collect();
        &good[..]
    } else {
        sample_pbns
    };
    if crate::fixes::on_actor("DD_TINY_EXACT") && solve_mode() != 0 {
        if let Some(parsed) = crate::dds_exact::parse_all_tiny(sample_pbns) {
            use crate::dds_exact as ex;
            let mut results: Vec<(u8, Vec<i32>)> = Vec::new();
            for (pbn, h) in sample_pbns.iter().zip(parsed.iter()) {
                let lib: Vec<(u8, i32)> = solve_seq(strain_i, leader, current_trick_52, &[pbn], solutions).into_iter().filter_map(|(c, v)| v.first().map(|&s| (c, s))).collect();
                let (trump, ld) = (strain_i - 1, leader.rem_euclid(4) as usize);
                ex::TINY[0].fetch_add(1, Relaxed);
                let group = if ex::lib_answer_is_exact(trump, ld, current_trick_52, h, solutions, &lib) {
                    lib
                } else {
                    ex::TINY[1].fetch_add(1, Relaxed);
                    ex::solve_sample(trump, ld, current_trick_52, h, solutions)
                };
                for (c, sc) in group {
                    match results.iter_mut().find(|(k, _)| *k == c) {
                        Some((_, v)) => v.push(sc),
                        None => results.push((c, vec![sc])),
                    }
                }
            }
            return results;
        }
    }
    let t = dds_threads();
    let t0 = std::time::Instant::now();
    let multi = t > 1 && sample_pbns.len() > 1;
    let r = if multi {
        solve_parallel(strain_i, leader, current_trick_52, sample_pbns, solutions, t)
    } else {
        solve_seq(strain_i, leader, current_trick_52, sample_pbns, solutions)
    };
    let k = if sample_pbns.len() > 1 { 1 } else { 0 };
    STATS[k * 3].fetch_add(1, Relaxed);
    STATS[k * 3 + 1].fetch_add(t0.elapsed().as_nanos() as u64, Relaxed);
    STATS[k * 3 + 2].fetch_add(sample_pbns.len() as u64, Relaxed);
    r
}

pub fn solve_checked(strain_i: i32, leader: i32, current_trick_52: &[u8], sample_pbns: &[&str], solutions: i32) -> Result<Vec<(u8, Vec<i32>)>, String> {
    if crate::fixes::on("DD_SIZE_GUARD") {
        for p in sample_pbns {
            crate::dds_exact::check_solve_sizes(p, leader, current_trick_52.len())?;
        }
    }
    Ok(solve(strain_i, leader, current_trick_52, sample_pbns, solutions))
}

pub static STATS: [std::sync::atomic::AtomicU64; 9] = [const { std::sync::atomic::AtomicU64::new(0) }; 9];

pub fn solve_seq(strain_i: i32, leader: i32, current_trick_52: &[u8], sample_pbns: &[&str], solutions: i32) -> Vec<(u8, Vec<i32>)> {
    let mut cur_suit = [0 as c_int; 3];
    let mut cur_rank = [0 as c_int; 3];
    for (i, &c) in current_trick_52.iter().take(3).enumerate() {
        let (s, r) = c52_to_dds(c);
        cur_suit[i] = s;
        cur_rank[i] = r;
    }
    let mut results: Vec<(u8, Vec<i32>)> = Vec::new();
    let push = |c: u8, score: i32, results: &mut Vec<(u8, Vec<i32>)>| match results.iter_mut().find(|(k, _)| *k == c) {
        Some((_, v)) => v.push(score),
        None => results.push((c, vec![score])),
    };
    let mode = solve_mode();
    for pbn in sample_pbns {
        let dl = DealPbn {
            trump: strain_i - 1,
            first: leader,
            current_trick_suit: cur_suit,
            current_trick_rank: cur_rank,
            remain_cards: pbn_field::<80>(pbn),
        };
        let mut fut: FutureTricks = unsafe { std::mem::zeroed() };
        let rc = {
            let _g = lock();
            unsafe { SolveBoardPBN(dl, -1, solutions, mode, &mut fut, 0) }
        };
        if rc != 1 {
            continue;
        }
        for i in 0..fut.cards as usize {
            let (s, r, score) = (fut.suit[i], fut.rank[i], fut.score[i]);
            push(dds_to_c52(s, r), score, &mut results);
            let eq = fut.equals[i];
            for bit in 2..=14 {
                if eq & (1 << bit) != 0 {
                    push(dds_to_c52(s, bit), score, &mut results);
                }
            }
        }
    }
    results
}

pub type DdTable = [[Option<i32>; 5]; 4];

pub fn solve_dd_table(pbn: &str) -> Result<DdTable, String> {
    if crate::fixes::on("DD_SIZE_GUARD") {
        crate::dds_exact::check_table_sizes(pbn)?;
    }
    if crate::fixes::on("DD_TINY_EXACT") {
        if let Some(t) = crate::dds_exact::table_tiny(pbn) {
            return Ok(t.map(|row| row.map(Some)));
        }
    }
    let deal = DdTableDealPbn { cards: pbn_field::<80>(pbn) };
    let mut t = DdTableResults { res_table: [[0; 4]; 5] };
    let rc = {
        let _g = lock();
        unsafe { CalcDDtablePBN(deal, &mut t) }
    };
    if rc != 1 {
        return Err(format!("CalcDDtablePBN failed: {}", error_message(rc)));
    }
    let mut out: DdTable = [[None; 5]; 4];
    for st in 0..5 {
        for se in 0..4 {
            out[se][st] = Some(t.res_table[st][se]);
        }
    }
    Ok(out)
}

fn calc_all(chunk: &[&str], mode: i32, filt: &mut [c_int; 5]) -> Result<(Box<DdTablesRes>, Box<AllParResults>), String> {
    if crate::fixes::on("DD_SIZE_GUARD") {
        for p in chunk {
            crate::dds_exact::check_table_sizes(p)?;
        }
    }
    let mut deals: Box<DdTableDealsPbn> = unsafe { Box::new_zeroed().assume_init() };
    deals.no_of_tables = chunk.len() as c_int;
    for (k, pbn) in chunk.iter().enumerate() {
        deals.deals[k].cards = pbn_field::<80>(pbn);
    }
    let mut res: Box<DdTablesRes> = unsafe { Box::new_zeroed().assume_init() };
    let mut par: Box<AllParResults> = unsafe { Box::new_zeroed().assume_init() };
    let rc = {
        let _g = lock();
        unsafe { CalcAllTablesPBN(&mut *deals, mode, filt.as_mut_ptr(), &mut *res, &mut *par) }
    };
    if rc != 1 {
        return Err(format!("CalcAllTablesPBN failed: {}", error_message(rc)));
    }
    Ok((res, par))
}

pub fn solve_dd_tables_par(pbns: &[&str], vul_mode: i32) -> Result<Vec<(DdTable, i64)>, String> {
    let step = (MAXNOOFTABLES / 5).max(1);
    let mut out = Vec::new();
    for chunk in pbns.chunks(step) {
        let (res, par) = calc_all(chunk, vul_mode, &mut [0; 5])?;
        for k in 0..chunk.len() {
            let t = &res.results[k];
            let mut tab: DdTable = [[None; 5]; 4];
            for st in 0..5 {
                for se in 0..4 {
                    tab[se][st] = Some(t.res_table[st][se]);
                }
            }
            let txt = cstr(&par.presults[k].par_score[0]);
            let ns_par = txt.split_whitespace().last().and_then(|w| w.parse::<i64>().ok()).unwrap_or(0);
            out.push((tab, ns_par));
        }
    }
    Ok(out)
}

pub fn solve_dd_table_par_text(pbn: &str, vul_mode: i32) -> Result<(DdTable, String, String), String> {
    let (res, par) = calc_all(&[pbn], vul_mode, &mut [0; 5])?;
    let t = &res.results[0];
    let mut tab: DdTable = [[None; 5]; 4];
    for st in 0..5 {
        for se in 0..4 {
            tab[se][st] = Some(t.res_table[st][se]);
        }
    }
    Ok((tab, cstr(&par.presults[0].par_score[0]), cstr(&par.presults[0].par_contracts_string[0])))
}

pub fn solve_dd_tables(pbns: &[&str], strains: [bool; 5]) -> Result<Vec<DdTable>, String> {
    use std::sync::atomic::Ordering::Relaxed;
    let t0 = std::time::Instant::now();
    let r = solve_dd_tables_inner(pbns, strains);
    STATS[6].fetch_add(1, Relaxed);
    STATS[7].fetch_add(t0.elapsed().as_nanos() as u64, Relaxed);
    STATS[8].fetch_add(pbns.len() as u64, Relaxed);
    r
}

fn solve_dd_tables_inner(pbns: &[&str], strains: [bool; 5]) -> Result<Vec<DdTable>, String> {
    let want: [c_int; 5] = strains.map(|s| if s { 0 } else { 1 });
    if crate::fixes::on("DD_TINY_EXACT") {
        let tiny: Vec<_> = pbns.iter().map(|p| crate::dds_exact::table_tiny(p)).collect();
        if !tiny.is_empty() && tiny.iter().all(|t| t.is_some()) {
            return Ok(tiny
                .into_iter()
                .map(|t| {
                    let t = t.unwrap();
                    let mut tab: DdTable = [[None; 5]; 4];
                    for st in 0..5 {
                        if want[st] == 0 {
                            for se in 0..4 {
                                tab[se][st] = Some(t[se][st]);
                            }
                        }
                    }
                    tab
                })
                .collect());
        }
    }
    let n_strains = want.iter().filter(|&&w| w == 0).count().max(1);
    let per_call = ((MAXNOOFTABLES * 5) / n_strains).max(1).min(MAXNOOFTABLES);
    let mut out = Vec::new();
    for chunk in pbns.chunks(per_call) {
        let mut filt = want;
        let (res, _par) = calc_all(chunk, -1, &mut filt)?;
        for k in 0..chunk.len() {
            let t = &res.results[k];
            let mut tab: DdTable = [[None; 5]; 4];
            for st in 0..5 {
                if want[st] == 0 {
                    for se in 0..4 {
                        tab[se][st] = Some(t.res_table[st][se]);
                    }
                }
            }
            out.push(tab);
        }
    }
    Ok(out)
}

fn solve_one(dl: DealPbn, solutions: i32, mode: i32, thr_id: c_int) -> Option<FutureTricks> {
    let mut fut: FutureTricks = unsafe { std::mem::zeroed() };
    let rc = unsafe { SolveBoardPBN(dl, -1, solutions, mode, &mut fut, thr_id) };
    (rc == 1).then_some(fut)
}

pub fn solve_parallel(strain_i: i32, leader: i32, current_trick_52: &[u8], sample_pbns: &[&str], solutions: i32, threads: usize) -> Vec<(u8, Vec<i32>)> {
    let threads = threads.clamp(1, dds_threads());
    let mut cur_suit = [0 as c_int; 3];
    let mut cur_rank = [0 as c_int; 3];
    for (i, &c) in current_trick_52.iter().take(3).enumerate() {
        let (s, r) = c52_to_dds(c);
        cur_suit[i] = s;
        cur_rank[i] = r;
    }
    let deals: Vec<DealPbn> = sample_pbns
        .iter()
        .map(|p| DealPbn { trump: strain_i - 1, first: leader, current_trick_suit: cur_suit, current_trick_rank: cur_rank, remain_cards: pbn_field::<80>(p) })
        .collect();
    let mode = solve_mode();
    let threads = threads.max(1).min(deals.len().max(1));
    let mut futs: Vec<Option<FutureTricks>> = vec![None; deals.len()];
    let chunk = if BACKGROUND.with(|b| b.get()) { (threads / 2).max(1) } else { deals.len().max(1) };
    for (c, part) in deals.chunks(chunk).enumerate() {
        let _g = lock();
        let next = std::sync::atomic::AtomicUsize::new(0);
        let slots: Vec<std::sync::Mutex<Option<FutureTricks>>> = (0..part.len()).map(|_| std::sync::Mutex::new(None)).collect();
        std::thread::scope(|sc| {
            for t in 0..threads.min(part.len()).min(chunk) {
                let (deals, next, slots) = (part, &next, &slots);
                sc.spawn(move || loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if i >= deals.len() {
                        break;
                    }
                    *slots[i].lock().unwrap() = solve_one(deals[i], solutions, mode, t as c_int);
                });
            }
        });
        for (f, s) in futs[c * chunk..].iter_mut().zip(slots) {
            *f = s.into_inner().unwrap();
        }
    }
    let mut results: Vec<(u8, Vec<i32>)> = Vec::new();
    let push = |c: u8, score: i32, results: &mut Vec<(u8, Vec<i32>)>| match results.iter_mut().find(|(k, _)| *k == c) {
        Some((_, v)) => v.push(score),
        None => results.push((c, vec![score])),
    };
    for fut in futs.into_iter().flatten() {
        for i in 0..fut.cards as usize {
            let (s, r, score) = (fut.suit[i], fut.rank[i], fut.score[i]);
            push(dds_to_c52(s, r), score, &mut results);
            for bit in 2..=14 {
                if fut.equals[i] & (1 << bit) != 0 {
                    push(dds_to_c52(s, bit), score, &mut results);
                }
            }
        }
    }
    results
}
