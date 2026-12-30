// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fix {
    RatingPreviewFloor,
    SwissByeExhausted,
    LessonDoneNeedsAll,
    PersonaStrength,
    ResignLaterForClub,
    AdviceFromBooks,
    NoDuplicateLesson,
    FirstOpponentChecked,
    RatingOnlyOpponents,
    NetPlayersLookAhead,
    NoOpponentCategories,
    NetPlayersSelfCapture,
    SelfCaptureSacrifice,
    SeededSecondEngine,
    NoDuplicateTourBoard,
}

static STATE: AtomicU8 = AtomicU8::new(0);

fn state() -> u8 {
    let s = STATE.load(Ordering::Relaxed);
    if s != 0 {
        return s;
    }
    let off = std::env::var("KRAMNIK_FIXES").map(|v| v.trim().eq_ignore_ascii_case("off")).unwrap_or(false);
    let s = if off { 2 } else { 1 };
    let _ = STATE.compare_exchange(0, s, Ordering::Relaxed, Ordering::Relaxed);
    STATE.load(Ordering::Relaxed)
}

pub fn on(_fix: Fix) -> bool {
    state() == 1
}

pub fn set_all(enabled: bool) {
    STATE.store(if enabled { 1 } else { 2 }, Ordering::Relaxed);
}
