// SPDX-License-Identifier: MPL-2.0

use std::sync::atomic::{AtomicBool, Ordering};

static PICKUP_RETARGET: AtomicBool = AtomicBool::new(false);
static GUARD_NO_MARK: AtomicBool = AtomicBool::new(false);
static SEAT_LEFT_FREE: AtomicBool = AtomicBool::new(false);
static MENU_NOTE_KEPT: AtomicBool = AtomicBool::new(false);
static TWO_PADS_ONE_PAD: AtomicBool = AtomicBool::new(false);
static HINTS_NAME_BOUND_BUTTONS: AtomicBool = AtomicBool::new(false);
static WALL_OVER_NO_SCORE: AtomicBool = AtomicBool::new(false);
static F4_REPLAYS: AtomicBool = AtomicBool::new(false);
static NATURAL_CONIFERS: AtomicBool = AtomicBool::new(false);
static OWN_PLAYER_STAYS: AtomicBool = AtomicBool::new(false);
static HEAD_TURN_LIMIT: AtomicBool = AtomicBool::new(false);
static EYE_FOLLOWS_BODY: AtomicBool = AtomicBool::new(false);
static MARK_SPACING_FOUL: AtomicBool = AtomicBool::new(false);
static THROWER_PIVOT: AtomicBool = AtomicBool::new(false);
static FAKE_NO_TELLS: AtomicBool = AtomicBool::new(false);
static RECEIVER_COMMANDS: AtomicBool = AtomicBool::new(false);
static FORCE_HOME_AWAY: AtomicBool = AtomicBool::new(false);
static DEFENDER_STANCES: AtomicBool = AtomicBool::new(false);
static CUT_STAYS_OPEN: AtomicBool = AtomicBool::new(false);
static MARK_LEVEL: AtomicBool = AtomicBool::new(false);

pub const ALL: &[&str] = &["pickup_retarget", "guard_no_mark", "seat_left_free", "menu_note_kept", "two_pads_one_pad", "hints_name_bound_buttons", "wall_over_no_score", "f4_replays", "natural_conifers", "own_player_stays", "head_turn_limit", "eye_follows_body", "mark_spacing_foul", "thrower_pivot", "fake_no_tells", "receiver_commands", "force_home_away", "defender_stances", "cut_stays_open", "mark_level"];

fn flag(name: &str) -> Option<&'static AtomicBool> {
    Some(match name {
        "pickup_retarget" => &PICKUP_RETARGET,
        "guard_no_mark" => &GUARD_NO_MARK,
        "seat_left_free" => &SEAT_LEFT_FREE,
        "menu_note_kept" => &MENU_NOTE_KEPT,
        "two_pads_one_pad" => &TWO_PADS_ONE_PAD,
        "hints_name_bound_buttons" => &HINTS_NAME_BOUND_BUTTONS,
        "wall_over_no_score" => &WALL_OVER_NO_SCORE,
        "f4_replays" => &F4_REPLAYS,
        "natural_conifers" => &NATURAL_CONIFERS,
        "own_player_stays" => &OWN_PLAYER_STAYS,
        "head_turn_limit" => &HEAD_TURN_LIMIT,
        "eye_follows_body" => &EYE_FOLLOWS_BODY,
        "mark_spacing_foul" => &MARK_SPACING_FOUL,
        "thrower_pivot" => &THROWER_PIVOT,
        "fake_no_tells" => &FAKE_NO_TELLS,
        "receiver_commands" => &RECEIVER_COMMANDS,
        "force_home_away" => &FORCE_HOME_AWAY,
        "defender_stances" => &DEFENDER_STANCES,
        "cut_stays_open" => &CUT_STAYS_OPEN,
        "mark_level" => &MARK_LEVEL,
        _ => return None,
    })
}

pub fn mark_spacing_foul() -> bool {
    MARK_SPACING_FOUL.load(Ordering::Relaxed)
}

pub fn thrower_pivot() -> bool {
    THROWER_PIVOT.load(Ordering::Relaxed)
}

pub fn fake_no_tells() -> bool {
    FAKE_NO_TELLS.load(Ordering::Relaxed)
}

pub fn receiver_commands() -> bool {
    RECEIVER_COMMANDS.load(Ordering::Relaxed)
}

pub fn force_home_away() -> bool {
    FORCE_HOME_AWAY.load(Ordering::Relaxed)
}

pub fn defender_stances() -> bool {
    DEFENDER_STANCES.load(Ordering::Relaxed)
}

pub fn cut_stays_open() -> bool {
    CUT_STAYS_OPEN.load(Ordering::Relaxed)
}

pub fn mark_level() -> bool {
    MARK_LEVEL.load(Ordering::Relaxed)
}

pub fn hints_name_bound_buttons() -> bool {
    HINTS_NAME_BOUND_BUTTONS.load(Ordering::Relaxed)
}

pub fn head_turn_limit() -> bool {
    HEAD_TURN_LIMIT.load(Ordering::Relaxed)
}

pub fn eye_follows_body() -> bool {
    EYE_FOLLOWS_BODY.load(Ordering::Relaxed)
}

pub fn own_player_stays() -> bool {
    OWN_PLAYER_STAYS.load(Ordering::Relaxed)
}

pub fn natural_conifers() -> bool {
    NATURAL_CONIFERS.load(Ordering::Relaxed)
}

pub fn f4_replays() -> bool {
    F4_REPLAYS.load(Ordering::Relaxed)
}

pub fn wall_over_no_score() -> bool {
    WALL_OVER_NO_SCORE.load(Ordering::Relaxed)
}

pub fn seat_left_free() -> bool {
    SEAT_LEFT_FREE.load(Ordering::Relaxed)
}

pub fn guard_no_mark() -> bool {
    GUARD_NO_MARK.load(Ordering::Relaxed)
}

pub fn pickup_retarget() -> bool {
    PICKUP_RETARGET.load(Ordering::Relaxed)
}

pub fn menu_note_kept() -> bool {
    MENU_NOTE_KEPT.load(Ordering::Relaxed)
}

pub fn two_pads_one_pad() -> bool {
    TWO_PADS_ONE_PAD.load(Ordering::Relaxed)
}

pub fn set(name: &str, on: bool) -> bool {
    match flag(name) {
        Some(f) => {
            f.store(on, Ordering::Relaxed);
            true
        }
        None => false,
    }
}

pub fn enable_from_env() {
    let v = std::env::var("VU_FIXES").unwrap_or_default();
    let v = v.trim();
    if v == "none" {
        for n in ALL {
            set(n, false);
        }
        return;
    }
    let only: Vec<&str> = v.split(',').map(str::trim).filter(|s| !s.is_empty() && !s.starts_with('-')).collect();
    for n in ALL {
        set(n, only.is_empty() || only.contains(n));
    }
    for s in v.split(',').map(str::trim).filter(|s| s.starts_with('-')) {
        set(&s[1..], false);
    }
}
