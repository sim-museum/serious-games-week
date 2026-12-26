// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Compat {
    pub green_clock_unset_on_throttle_green: bool,
    pub practice_laps_wait_for_green: bool,
    pub fmt_lap_ms_overflow: bool,
    pub unserved_flag_classified_at_finish: bool,
}

impl Compat {
    pub fn julia() -> Compat { Compat { green_clock_unset_on_throttle_green: true, fmt_lap_ms_overflow: true, practice_laps_wait_for_green: true, unserved_flag_classified_at_finish: true } }
}
