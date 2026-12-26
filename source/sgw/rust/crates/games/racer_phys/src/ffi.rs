// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::jmath::basic;

#[unsafe(no_mangle)] pub extern "C" fn rp_max(x: f64, y: f64) -> f64 { basic::max(x, y) }
#[unsafe(no_mangle)] pub extern "C" fn rp_min(x: f64, y: f64) -> f64 { basic::min(x, y) }
#[unsafe(no_mangle)] pub extern "C" fn rp_clamp(x: f64, lo: f64, hi: f64) -> f64 { basic::clamp(x, lo, hi) }
#[unsafe(no_mangle)] pub extern "C" fn rp_nan_sqrt(x: f64) -> f64 { basic::nan_sqrt(x) }
#[unsafe(no_mangle)] pub extern "C" fn rp_hypot(x: f64, y: f64) -> f64 { basic::hypot(x, y, true) }
#[unsafe(no_mangle)] pub extern "C" fn rp_hypot_generic(x: f64, y: f64) -> f64 { basic::hypot(x, y, false) }

use crate::cases::{CASES, Case};
use std::ffi::{c_char, CStr};

#[unsafe(no_mangle)]
pub extern "C" fn rp_case_find(fp: *const c_char) -> i64 {
    let Ok(s) = (unsafe { CStr::from_ptr(fp) }).to_str() else { return -1 };
    CASES.iter().position(|c| c.fingerprint == s).map_or(-1, |i| i as i64)
}
#[unsafe(no_mangle)] pub extern "C" fn rp_case_count() -> i64 { CASES.len() as i64 }
#[unsafe(no_mangle)]
pub extern "C" fn rp_case_layout_ok(i: i64, states: *const c_char, params: *const c_char) -> bool {
    let Some(c) = CASES.get(i as usize) else { return false };
    let (Ok(s), Ok(p)) = (unsafe { CStr::from_ptr(states) }.to_str(), unsafe { CStr::from_ptr(params) }.to_str()) else { return false };
    s.split('\n').eq(c.state_names.iter().copied()) && p.split('\n').eq(c.param_names.iter().copied())
}
#[unsafe(no_mangle)]
pub extern "C" fn rp_case_sizes(i: i64, out: *mut i64) -> bool {
    let Some(c) = CASES.get(i as usize) else { return false };
    let o = unsafe { std::slice::from_raw_parts_mut(out, 4) };
    o[0] = c.n_states as i64; o[1] = c.n_params as i64; o[2] = c.n_initials as i64; o[3] = c.n_observed as i64;
    true
}
fn call(i: i64, which: u8, out: *mut f64, u: *const f64, p: *const f64, ini: *const f64, t: f64) -> bool {
    let Some(c): Option<&Case> = CASES.get(i as usize) else { return false };
    let nout = match which { 0 => c.n_states, 1 => c.n_states * c.n_states, _ => c.n_observed };
    let (out, u, p, ini) = unsafe {(
        std::slice::from_raw_parts_mut(out, nout), std::slice::from_raw_parts(u, c.n_states),
        std::slice::from_raw_parts(p, c.n_params), std::slice::from_raw_parts(ini, c.n_initials))};
    (match which { 0 => c.rhs, 1 => c.jac, _ => c.observed })(out, u, p, ini, t);
    true
}
#[unsafe(no_mangle)] pub extern "C" fn rp_rhs(i: i64, out: *mut f64, u: *const f64, p: *const f64, ini: *const f64, t: f64) -> bool { call(i, 0, out, u, p, ini, t) }
#[unsafe(no_mangle)] pub extern "C" fn rp_jac(i: i64, out: *mut f64, u: *const f64, p: *const f64, ini: *const f64, t: f64) -> bool { call(i, 1, out, u, p, ini, t) }
#[unsafe(no_mangle)] pub extern "C" fn rp_observed(i: i64, out: *mut f64, u: *const f64, p: *const f64, ini: *const f64, t: f64) -> bool { call(i, 2, out, u, p, ini, t) }

use crate::integ::Integrator;
#[unsafe(no_mangle)]
pub extern "C" fn rp_integ_new(i: i64, u0: *const f64, p: *const f64, ini: *const f64, t0: f64, tf: f64, dt: f64,
                               dtmin: f64, dtmax: f64) -> *mut Integrator {
    let Some(c) = CASES.get(i as usize) else { return std::ptr::null_mut() };
    let (u0, p, ini) = unsafe {(std::slice::from_raw_parts(u0, c.n_states), std::slice::from_raw_parts(p, c.n_params),
                                std::slice::from_raw_parts(ini, c.n_initials))};
    Box::into_raw(Box::new(Integrator::new(c, u0, p, ini, t0, tf, dt, dtmin, dtmax)))
}
#[unsafe(no_mangle)] pub extern "C" fn rp_integ_free(h: *mut Integrator) { if !h.is_null() { drop(unsafe { Box::from_raw(h) }); } }
fn ig<'a>(h: *mut Integrator) -> &'a mut Integrator { unsafe { &mut *h } }
#[unsafe(no_mangle)] pub extern "C" fn rp_integ_step_to(h: *mut Integrator, dt: f64) -> i32 { ig(h).step_to(dt) as i32 }
#[unsafe(no_mangle)] pub extern "C" fn rp_integ_step(h: *mut Integrator) -> i32 { ig(h).step() as i32 }
#[unsafe(no_mangle)] pub extern "C" fn rp_integ_reinit(h: *mut Integrator) { ig(h).reinit() }
#[unsafe(no_mangle)] pub extern "C" fn rp_integ_u_modified(h: *mut Integrator) { ig(h).u_modified() }
#[unsafe(no_mangle)]
pub extern "C" fn rp_integ_get(h: *mut Integrator, which: i32, out: *mut f64) {
    let s = ig(h);
    let v: &[f64] = match which { 0 => &s.u, 1 => &s.p, 2 => &s.fsalfirst, _ => &s.uprev };
    unsafe { std::slice::from_raw_parts_mut(out, v.len()) }.copy_from_slice(v);
}
#[unsafe(no_mangle)]
pub extern "C" fn rp_integ_set(h: *mut Integrator, which: i32, src: *const f64) {
    let s = ig(h);
    let v: &mut [f64] = match which { 0 => &mut s.u, 1 => &mut s.p, 2 => &mut s.fsalfirst, _ => &mut s.uprev };
    v.copy_from_slice(unsafe { std::slice::from_raw_parts(src, v.len()) });
}
#[unsafe(no_mangle)]
pub extern "C" fn rp_integ_clock(h: *mut Integrator, out: *mut f64) {
    let s = ig(h);
    let o = unsafe { std::slice::from_raw_parts_mut(out, 4) };
    o[0] = s.t; o[1] = s.dt; o[2] = s.iter as f64; o[3] = s.retcode as i32 as f64;
}
#[unsafe(no_mangle)] pub extern "C" fn rp_integ_julia_compat(h: *mut Integrator, on: i32) { ig(h).julia_stale_first_step = on != 0 }
#[unsafe(no_mangle)]
pub extern "C" fn rp_integ_set_clock(h: *mut Integrator, t: f64, iter: i64, tstops: *const f64, n: i64, modified: i32) {
    let ts = if n > 0 { unsafe { std::slice::from_raw_parts(tstops, n as usize) } } else { &[] };
    ig(h).set_clock(t, iter as u64, ts, modified != 0)
}
#[unsafe(no_mangle)] pub extern "C" fn rp_powi(x: f64, n: f64) -> f64 { crate::jmath::expo::powi(x, n as i64) }

use crate::engaux::{EngAux, N_IN};
#[unsafe(no_mangle)]
pub extern "C" fn rp_aux_new(u0: *const f64, p: *const f64, ini: *const f64, dt: f64) -> *mut EngAux {
    use crate::cases::aux_43041f19be501af0 as g;
    let (u0, p, ini) = unsafe {(std::slice::from_raw_parts(u0, g::N_STATES), std::slice::from_raw_parts(p, g::N_PARAMS),
                                std::slice::from_raw_parts(ini, g::N_INITIALS))};
    Box::into_raw(Box::new(EngAux::new(u0, p, ini, dt)))
}
#[unsafe(no_mangle)] pub extern "C" fn rp_aux_free(h: *mut EngAux) { if !h.is_null() { drop(unsafe { Box::from_raw(h) }); } }
fn ax<'a>(h: *mut EngAux) -> &'a mut EngAux { unsafe { &mut *h } }
#[unsafe(no_mangle)] pub extern "C" fn rp_aux_inputs(h: *mut EngAux, v: *const f64) { ax(h).inputs(unsafe { &*(v as *const [f64; N_IN]) }) }
#[unsafe(no_mangle)] pub extern "C" fn rp_aux_advance(h: *mut EngAux, dt: f64) -> bool { ax(h).advance(dt) }
#[unsafe(no_mangle)] pub extern "C" fn rp_aux_reset(h: *mut EngAux) { ax(h).reset() }
#[unsafe(no_mangle)] pub extern "C" fn rp_aux_repair(h: *mut EngAux) { ax(h).repair() }
#[unsafe(no_mangle)]
pub extern "C" fn rp_aux_get(h: *mut EngAux, which: i32, out: *mut f64) {
    let s = ax(h); let tmp; 
    let v: &[f64] = match which { 0 => &s.u, 1 => &s.out, 2 => &s.p, _ => { tmp = [s.t, s.acc]; &tmp } };
    unsafe { std::slice::from_raw_parts_mut(out, v.len()) }.copy_from_slice(v);
}
#[unsafe(no_mangle)]
pub extern "C" fn rp_aux_set(h: *mut EngAux, which: i32, src: *const f64) {
    let s = ax(h);
    let v: &mut [f64] = if which == 0 { &mut s.u } else { &mut s.p };
    v.copy_from_slice(unsafe { std::slice::from_raw_parts(src, v.len()) });
}

use crate::drive::{Car, Settings, Step};
use std::ffi::c_void;
fn cr<'a>(h: *mut Car) -> &'a mut Car { unsafe { &mut *h } }
#[unsafe(no_mangle)]
pub extern "C" fn rp_car_new(i: i64, u0: *const f64, p: *const f64, ini: *const f64, t0: f64, tf: f64, dt: f64,
                             dtmin: f64, dtmax: f64, settings: *const f64) -> *mut Car {
    let Some(c) = CASES.get(i as usize) else { return std::ptr::null_mut() };
    let (u0, p, ini) = unsafe {(std::slice::from_raw_parts(u0, c.n_states), std::slice::from_raw_parts(p, c.n_params),
                                std::slice::from_raw_parts(ini, c.n_initials))};
    let st = Settings::from_flat(unsafe { std::slice::from_raw_parts(settings, Settings::FLAT_LEN) });
    Box::into_raw(Box::new(Car::new(c, Integrator::new(c, u0, p, ini, t0, tf, dt, dtmin, dtmax), st)))
}
#[unsafe(no_mangle)] pub extern "C" fn rp_car_free(h: *mut Car) { if !h.is_null() { drop(unsafe { Box::from_raw(h) }); } }
#[unsafe(no_mangle)] pub extern "C" fn rp_car_integ(h: *mut Car) -> *mut Integrator { &mut cr(h).integ as *mut Integrator }
#[unsafe(no_mangle)]
pub extern "C" fn rp_car_settings(h: *mut Car, settings: *const f64) {
    cr(h).set = Settings::from_flat(unsafe { std::slice::from_raw_parts(settings, Settings::FLAT_LEN) });
}
#[unsafe(no_mangle)] pub extern "C" fn rp_car_get(h: *mut Car, out: *mut f64) {
    cr(h).to_fields(unsafe { std::slice::from_raw_parts_mut(out, Car::FIELDS_LEN) })
}
#[unsafe(no_mangle)] pub extern "C" fn rp_car_set(h: *mut Car, src: *const f64) {
    cr(h).from_fields(unsafe { std::slice::from_raw_parts(src, Car::FIELDS_LEN) })
}
#[unsafe(no_mangle)]
pub extern "C" fn rp_car_step(h: *mut Car, throttle: f64, brake: f64, steer: f64, dt: f64, clutch: f64, up: i32, dn: i32, manual: i32,
                              lock: f64, groundz: extern "C" fn(f64, f64, *mut c_void) -> f64, user: *mut c_void) -> i32 {
    let mut g = |x: f64, z: f64| groundz(x, z, user);
    match cr(h).step(throttle, brake, steer, dt, clutch, up != 0, dn != 0, manual != 0, lock, &mut g) { Step::Done => 0, Step::Respawn => 1 }
}
