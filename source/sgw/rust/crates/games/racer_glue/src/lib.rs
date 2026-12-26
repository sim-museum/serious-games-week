// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub mod contact;
pub mod ledger;
pub mod ground;
pub mod tab;
pub mod build;
pub mod walls;
pub mod roadcurve;
pub mod rails;
pub mod barrier;
pub mod classic;
pub mod classicwall;
pub mod obstacles;
pub mod wreck;
pub mod trackglue;
pub mod tyre_temp;
pub mod solids_build;
pub mod objects;
pub mod scenery;
pub mod placement;
pub mod lapwin;
pub mod wallbuild;

pub use racer_phys::jmath::basic::{clamp, max, min};
pub use racer_phys::jmath::trig::{cos, sin};
static HYPOT_FMA: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn set_hypot_fma(on: bool) { racer_data::trihat::set_hypot_fma(on); HYPOT_FMA.store(on, std::sync::atomic::Ordering::Relaxed); }
#[inline]
pub fn hypot(x: f64, y: f64) -> f64 { racer_phys::jmath::basic::hypot(x, y, HYPOT_FMA.load(std::sync::atomic::Ordering::Relaxed)) }
#[inline]
pub fn jsign(x: f64) -> f64 { if x.is_nan() || x == 0.0 { x } else if x > 0.0 { 1.0 } else { -1.0 } }
