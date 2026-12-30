// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::models::Seat;
use iq_sgwplay::seats::{Plan, Rules, plan_from_env};

pub const DEFAULT_PORT: i64 = 7777;

pub fn rules() -> Rules {
    let mut r = Rules::new("bridgeiq", "Bridge", &["North", "East", "South", "West"], DEFAULT_PORT);
    r.max_here = 4;
    r.layout = "own_screen".into();
    r.one_device_per_seat = true;
    iq_sgwplay::seats::require_names(r)

}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seating {
    pub seat: Seat,
    pub partner_human: bool,
    pub partner_computer: bool,
}

pub fn from_plan(plan: &Plan) -> Option<Seating> {
    let main = plan.main_seat()?;
    if !(0..4).contains(&main.index) {
        return None;
    }
    let seat = main.index as Seat;
    let partner = (seat + 2) % 4;
    let partner_ai = plan.seats.iter().any(|s| s.index == partner as i64 && s.kind == "ai");
    let partner_human = partner_ai || plan.window_seats().iter().any(|s| s.index == partner as i64);
    Some(Seating { seat, partner_human, partner_computer: partner_ai })
}

pub fn from_env() -> Option<Seating> {
    from_plan(&plan_from_env()?)
}

