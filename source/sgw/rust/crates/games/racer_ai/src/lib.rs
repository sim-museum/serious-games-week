// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub mod rng;
pub mod field;
pub mod profile;
pub mod wet;
pub mod pace;
pub mod branches;
pub mod pitframe;
pub mod recentre;
pub mod book;
mod zig_tables;
pub mod cfg;
pub mod line;
pub mod plan;
pub mod controller;
pub mod racecraft;
pub mod dec;

#[inline]
pub fn jmod(x: f64, y: f64) -> f64 {
    let r = x % y;
    if r == 0.0 { r.copysign(y) } else if (r > 0.0) != (y > 0.0) { r + y } else { r }
}
#[inline]
pub fn jsign(x: f64) -> f64 { if x.is_nan() { x } else if x == 0.0 { x } else if x > 0.0 { 1.0 } else { -1.0 } }
#[inline]
pub fn rint(x: f64) -> i64 { x.round_ties_even() as i64 }
#[inline]
pub fn fint(x: f64) -> i64 { x.floor() as i64 }
#[inline]
pub fn mod1(i: i64, n: i64) -> i64 { (i - 1).rem_euclid(n) + 1 }
pub use racer_phys::jmath::basic::{clamp, max, min};
use racer_phys::jmath::trig;
pub use trig::{atan, atan2, cos, sin};
#[inline]
pub fn hypot(x: f64, y: f64) -> f64 { racer_phys::jmath::basic::hypot(x, y, false) }
#[inline]
pub fn wrap_pi(a: f64) -> f64 { let pi = std::f64::consts::PI; if a > pi { a - 2.0 * pi } else if a < -pi { a + 2.0 * pi } else { a } }
