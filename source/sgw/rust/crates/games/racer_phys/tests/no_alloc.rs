// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_phys::cases::CASES;
use racer_phys::integ::Integrator;
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

struct Counting;
static ARMED: AtomicBool = AtomicBool::new(false);
static ALLOCS: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 { if ARMED.load(Ordering::Relaxed) { ALLOCS.fetch_add(1, Ordering::Relaxed); } unsafe { System.alloc(l) } }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) { unsafe { System.dealloc(p, l) } }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 { if ARMED.load(Ordering::Relaxed) { ALLOCS.fetch_add(1, Ordering::Relaxed); } unsafe { System.realloc(p, l, n) } }
}
#[global_allocator]
static A: Counting = Counting;

#[test]
fn the_step_does_not_allocate() {
    for c in CASES.iter() {
        let (u0, p0, ini0) = (c.u0, c.p0, c.ini0);
        let mut it = Integrator::new(c, u0, p0, ini0, 0.0, 1e7, 1.0 / 300.0, 0.0, 1e7);
        let thr = c.params.throttle.expect("throttle parameter");
        let mut steps = 0u64;
        ARMED.store(true, Ordering::SeqCst);
        for k in 0..600 {
            it.p[thr] = 0.5 + 0.4 * ((k as f64) / 50.0).sin();
            if k % 97 == 0 { let v = it.u[0]; it.u[0] = v; it.u_modified(); }
            it.step_to(1.0 / 60.0);
            steps = it.iter;
        }
        ARMED.store(false, Ordering::SeqCst);
        let n = ALLOCS.swap(0, Ordering::SeqCst);
        assert_eq!(n, 0, "case {}: {} heap allocations in {} steps", c.label, n, steps);
        assert!(steps >= 3000, "case {}: only {} steps", c.label, steps);
        eprintln!("case {:14} {}: {} steps, 0 allocations, retcode {:?}", c.label, c.fingerprint, steps, it.retcode);
    }
}
