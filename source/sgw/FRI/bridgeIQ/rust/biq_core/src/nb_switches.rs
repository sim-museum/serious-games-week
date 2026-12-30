// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![allow(non_snake_case)]

use crate::ovcell::{OvCell, SwVal};

#[derive(Debug, Default, Clone)]
pub struct NbSwitches {
    pub WEAK_TWO_SUIT: bool,
    pub PRE3M_HONOURS: bool,
    pub SHORT_HONOUR_OPEN: bool,
    pub RKC_TRUMP: bool,
    pub KING_ASK_STEPS: bool,
    pub QUEEN_ASK_ANSWER: bool,
    pub RKC_VOID_ANSWER: bool,
    pub RKC_ASKER_PLACES: bool,
    pub CUE_RANK_FIX: bool,
    pub C2_CONT_SECOND: bool,
    pub CUE_TRY_FIX: bool,
    pub LAW_TIGHT: bool,
    pub LAW_OVC_RAISE: bool,
    pub LATE_TOX: bool,
    pub LAW_NO_SAVE_OVER_3NT: bool,
    pub STRONG_TWOS: bool,
    pub ACOL_S2_LIMITS: bool,
    pub ACOL_1NT_RANGE: bool,
    pub ACOL_LONG_MINOR: bool,
    pub ACOL_4441: bool,
    pub S2_SPLINTER: bool,
    pub S2_3NT_FLAT: bool,
    pub S2_NO_NET: bool,
    pub ACOL_IJO: bool,
    pub S2_OVERCALLS: bool,
    pub S2_RESPONSES: bool,
    pub TWO_SUITER_GATE: bool,
    pub WEAK_NT_DOUBLE: bool,
    pub ACOL_ADVANCES: bool,
    pub NTX_ONCE: bool,
    pub NAT_1NT_COMP: bool,
    pub NAT_NT_ANSWERS: bool,
    pub BENJAMIN: bool,
    pub NT_AFTER_2C: bool,
    pub NT_AFTER_1C: bool,
    pub NT2_AFTER_1C: bool,
    pub KOKISH_2NT_VIEW: bool,
    pub SLAM_SYS_FLOOR: bool,
    pub SLAM_LEARNED: String,
    pub PM_FLOOR: bool,
    pub PM_GAME: bool,
    pub SLAM_CONTESTED: bool,
    pub SLAM_IMPLIED: bool,
    pub SLAM_IMPLIED_L2: bool,
    pub SLAM_IMPLIED_MIN: i64,
    pub SLAM_FIT_MIN: i64,
    pub SLAM_SELF_MIN: i64,
    pub SLAM_NT_MIN: i64,
    pub SLAM_NT6_MIN: i64,
    pub SLAM_TRY_HCP: i64,
    pub SLAM_FIT_L2: bool,
    pub SLAM_STRONG_RESP: bool,
    pub SLAM_PREC_1C: bool,
    pub SLAM_RKC_LEARNED: bool,
    pub LEGALIZE_STRICT: bool,
    pub LIGHT_OPEN: bool,
    pub CALLSPEC_OPEN: bool,
    pub MAJOR_1C1D: bool,
    pub RAISE_1C1M: bool,
    pub CUE_AGREED_STRICT: bool,
    pub NT_1C1D2N: bool,
    pub PREC_2NT_FLOOR: bool,
    pub PREC_2NT_OPEN: bool,
    pub PREC_NT_LEN: bool,
    pub PREC_OPEN_SHAPE: bool,
    pub RKC_CUE_GATE: bool,
    pub KING_GRAND_STRICT: bool,
    pub NEG_X_STRICT: bool,
    pub SAVE_NO_SLAM: bool,
    pub X_4NT_MINOR: bool,
    pub WEAK2_X_NT: bool,
    pub REOPEN_SHORT: bool,
    pub REOPEN_RAISE3: bool,
    pub P1C_RAISE_SLAM: bool,
    pub X1NT_PEN: bool,
    pub TOX_ADV_LONG: bool,
    pub S1C_CUE_NET: bool,
    pub PREEMPT_RAISE: bool,
    pub PREC_LIMITED_PASS: bool,
    pub NT_OPENER_X: bool,
    pub WEAK2_NEW_FORCING: bool,
    pub OVC1NT_8: bool,
    pub CUE_CONT_ANY: bool,
    pub ABANDON_GATES: bool,
    pub REBID_2NT_ANS: bool,
    pub S1C_FORCE_COMP: bool,
    pub ABANDON_NOJUMP: bool,
    pub OVC_X_ANSWER: bool,
    pub RAISE_TRY_LTC: bool,
    pub LIMIT_ACCEPT_LTC: bool,
    pub LIMIT_ACCEPT_7: bool,
    pub LIMIT_RKC_4L: bool,
    pub JACOBY_RKC: bool,
    pub NT_SLAM_NET: bool,
    pub NT_SLAM_MIN: i64,
    pub SUIT_SLAM_NET: bool,
    pub SUIT_SLAM_MIN: i64,
    pub NT_FIT_4M: bool,
    pub ADV_SAVE_5M: bool,
    pub LAW_NO_4: bool,
    pub UCB_LEVEL_FIX: bool,
    pub ADV_JUMP_RAISE: bool,
    pub JUMPRAISE_GATE: bool,
    pub P1C1D_CONT: bool,
    pub P1C1D_NT_READ: bool,
    pub P1C1D_1S_NT: bool,
    pub TRANSFER_ONCE: bool,
    pub W2_RESP: bool,
    pub OPENER_21_REBID: bool,
    pub W2_ASK_BAL: bool,
    pub W2_ASK_BAL3: bool,
    pub W2_BAL_4M: bool,
    pub W2_ASK_GAME: bool,
    pub W2_RAISE4_COMP: bool,
    pub W2_SEVEN_4M: bool,
    pub W2_ASK_SHAPE: bool,
    pub M_3NT_1516: bool,
    pub ADV_JR_OVER_BID: bool,
    pub ADV_RAISE_STALE: bool,
    pub XFER_PASSED: bool,
    pub FALSE_PREF: bool,
    pub OVC_RAISE_GATE: bool,
    pub REVERSE_STRICT: bool,
    pub REV_MY_PASS: bool,
    pub RKC_QUEEN_ASK: bool,
    pub COMPETE_WEAK6: bool,
    pub OPENER_4M: bool,
    pub P1D_LIGHT: bool,
    pub LEGALIZE_2ND: bool,
    pub WEAK2_X_SHAPE: bool,
    pub X_SLAM_VOID: bool,
    pub FLAT_NO_STAYMAN: bool,
    pub NEGX_SUPPORT_FIRST: bool,
    pub NEW3_NT: bool,
    pub STAYMAN_3NT_S: bool,
    pub WEAK2_COMPETE4: bool,
    pub LEGALIZE_MORE: bool,
    pub X_LONG_MAJOR: bool,
    pub LEGALIZE_3RD: bool,
    pub OVC_RAISE4: bool,
    pub PREEMPT_ONCE: bool,
    pub PULL_LOWX: bool,
    pub NT_OVC_16: bool,
    pub NT_OVC_16_READ: bool,
    pub X_TWICE: bool,
    pub LEB_DIRECT: bool,
    pub SUPERACC_8: bool,
    pub CUE_NOT_AGREED: bool,
    pub P2NT_LIMIT: bool,
    pub SUPPORT_X_FIRST: bool,
    pub P1C_BOTH_OPPS: bool,
    pub OVC_OVER_XFER: bool,
    pub XFER_MINOR_3M: bool,
    pub RESP_LONG_M: bool,
    pub ACCEPT_3M_INV: bool,
    pub OVC_RAISE4_4T: bool,
    pub PREEMPT_NO_REBID: bool,
    pub RAISE_TRY_2NT: bool,
    pub WJO_SHAPE: bool,
    pub FSF_OPENER: bool,
    pub CHECKBACK_2NT: bool,
    pub D1_NT_REBID: bool,
    pub RB_MINOR_2NT: bool,
    pub PASSED_2NT_RAISE: bool,
    pub P1C_1H_STAYMAN: bool,
    pub P1C_1H_FLAT: bool,
    pub P1C_2D_2H: bool,
    pub P1C_2D_2H_READ: bool,
    pub W2_RAISE_FLAT: bool,
    pub JR_CUE: bool,
    pub ML_BACK_MAJOR: bool,
    pub WEAK_ESCAPE_1NT: bool,
    pub MINOR_3NT_STOP: bool,
    pub TEXAS_LOW: bool,
    pub XDBL_MAJOR: bool,
    pub STAYMAN_MINOR: bool,
    pub NEGX_THEIR_MAJOR: bool,
    pub NEGX_1S_HEARTS: bool,
    pub W2D_NO_4D: bool,
    pub OPENER_F1NT: bool,
    pub P_NT_DEF: bool,
    pub RESP_55_SPADES: bool,
    pub OVC1_SIX: bool,
    pub OVC_SIX9: i64,
    pub ADV_COMPETE: i64,
    pub ML_2D_DOUBLED: bool,
    pub P1C_1H_MINOR: bool,
    pub P1C_WEAK_MINOR_BAL: bool,
    pub DRURY: bool,
    pub DRURY_11: bool,
    pub FREE_SUPPORT_NEW: bool,
    pub OVC_EXTRAS_GAME: bool,
    pub OVC_EXTRAS_PASS: bool,
    pub LIMITED_PASS_21: bool,
    pub OVC_RHO_BID_PASS: bool,
    pub LEGALIZE_4_LONG: bool,
    pub PREC_OPEN_11_5332: bool,
    pub SWITCH_1C_X: bool,
    pub M1H_1S: bool,
    pub SANDWICH_2S6: bool,
    pub ML_ADVANCER_FIX: bool,
    pub OVR1NT_RUN6: bool,
    pub CUE_RAISE: bool,
    pub BERGEN_LIMITS: bool,
    pub NFB_NOT_FORCING: bool,
    pub M_OVR1NT_PASS: bool,
    pub FORCED_CUE: bool,
    pub PREC_NT_5M_7: bool,
    pub RESP_1D_1NT11: bool,
    pub CUE_NO_PASS: bool,
    pub NEGX_RAISE_COMP: bool,
    pub CUE_RAISE3: bool,
    pub P1D_MINORS_3C: bool,
    pub P1D_1H_1S: bool,
    pub P_2NT_LIMIT_ANS: bool,
    pub RESP_1S_3H: bool,
    pub GAME_1M1N2M: bool,
    pub W2_SINGLETON_PASS: bool,
    pub OVC_JUMP_4T: bool,
    pub S1C_RAISE3: bool,
    pub X_54_MAJOR: bool,
    pub LEGALIZE_1NT_OVC: bool,
    pub OVC_REBID_SILENT: bool,
    pub S2C_REBID_MINOR: bool,
    pub UCB_DECLINE_CHEAP: bool,
    pub P2C_ASK11: bool,
    pub RESP_1NT_MISFIT: bool,
    pub S1C_CLUBS6: bool,
    pub P_W2_RAISE4: bool,
    pub COMP_SHOW_MAJOR: bool,
    pub CUE_ANSWER_SHAPE: bool,
    pub X_PASS_6: bool,
    pub OPEN_4NT_ANS: bool,
    pub OPENER_PASS_REBID: bool,
    pub LEGALIZE_SAME: bool,
    pub PRE_OVC_11: bool,
    pub RAISE_FREE_MAJOR: bool,
    pub NEGX_SUPPORT_21: bool,
    pub CUE_REPLY_ORDER: bool,
    pub FREE_BID_2NT: bool,
    pub JR_ONE_LEVEL: bool,
    pub LEGALIZE_GF_RAISE: bool,
    pub LEGALIZE_2C_REBID: bool,
    pub NT_REVERSE: bool,
    pub D2C_MAJOR: bool,
    pub OPENER_21_GF: bool,
    pub NEGX_SUPPORT_P: bool,
    pub FREE_2H_21: bool,
    pub LEGALIZE_NT_ADV_ONLY: bool,
    pub SANDWICH_1LEVEL: bool,
    pub OPENER_RAISE_6M: bool,
    pub OPENER_JUMP_SINGLETON: bool,
    pub OPENER_RAISE_LTC: bool,
    pub KOKISH_2425: bool,
    pub P1D_2D_RELAY: bool,
    pub P1D_2H_MAJORS: bool,
    pub P_NT_DEF5: bool,
    pub NT_REBID_ACCEPT: bool,
    pub COMPETE_GAME: bool,
    pub COMPETE_GAME7: bool,
    pub COMPETE_RAISE_PASS: bool,
    pub NT_RESP_NEGX: bool,
    pub PREC_NT_5M_Q: bool,
    pub INVITE_1M1N2M: bool,
    pub QUANT_NO_GERBER: bool,
    pub TOX_PULL: bool,
    pub NTX_RUN: bool,
    pub BALANCE_ACT: bool,
    pub GF_3NT: bool,
    pub SHAPE_ACT: bool,
    pub BIQ_CUE_NO_PASS: bool,
    pub DBL_RESCUE: bool,
    pub GF_MAJOR: bool,
    pub PREC_4M_RAISE: bool,
    pub PRE_X_MAJORS: i64,
    pub SLAM_NT_REBID: bool,
    pub CUE_CONT: bool,
    pub FORCED_NT_FIRST: bool,
    pub OPENER_FALLBACK: bool,
    pub CUE_CONT_FIT: bool,
    pub CUE_4NT_1C: bool,
    pub CUE_CONT_RKCT: bool,
    pub FORCING_FIXES: bool,
    pub OPENER_3NT_TO_MAJOR: bool,
    pub NT2_XFER_CONT: bool,
    pub OPENER_SIGNOFF_PASS: bool,
    pub BERGEN_OPENER: bool,
    pub OVC_CUE2: bool,
    pub TOX_RAISE_TIGHT: bool,
    pub RESPECT_GAME: bool,
    pub LAW_ONCE: bool,
    pub NT2_MINORS: bool,
    pub NT1_JUMPS: bool,
    pub S1C_FORCING_PASS: bool,
    pub NEGX_3CARD_RAISE: bool,
    pub NEGX_X_OUT: bool,
    pub NEGX_SECOND_X: bool,
    pub REOPEN_1NT: bool,
    pub P1C_X_RESP: bool,
    pub P1C_X_RESP2: bool,
    pub S1C_X_REBID: bool,
    pub STAYMAN_5M: bool,
    pub BAL_1M2M: bool,
    pub OVER_PRE_RAISE: bool,
    pub P1S2C_HEARTS: bool,
    pub P1C_JUMP_CUE: bool,
    pub P1C_POS_REBIDS: bool,
    pub NT_REBID_JUMP_F: bool,
    pub S1C_XADV: bool,
    pub W2_ASK_GAME14: bool,
    pub RESP_1D_2D_INV: bool,
    pub NEGX_JUMP_GAME: bool,
    pub X_1NT_OVC: bool,
    pub XRAISE_4M: bool,
    pub M_OVR1NT_RAISE: bool,
    pub NEGX_3M_CONT: bool,
    pub S2C_3NT_26: bool,
    pub NT_COMP_3M_3NT: bool,
    pub P_LANDY_6GOOD: bool,
    pub REOPEN_SIDE4: bool,
    pub XFER_COMP_3M: bool,
    pub OVC_JUMP_4T_NEW: bool,
    pub P1C_NT_STAYMAN: bool,
    pub P1C_1M_JUMP4: bool,
    pub WJO_2HON: bool,
    pub S2_SECOND_NEG3: bool,
    pub OVC_JUMP_4T_NEW21: bool,
    pub H1S_SP: bool,
    pub NT_COMP_3M_FORCE: bool,
    pub ADV_4M_OVER_4M: bool,
    pub P_2NT_3C_ANS: bool,
    pub P1C_X_PULL: bool,
    pub NEGX_CUE_ANS: bool,
    pub GF_NO_PASS3: bool,
    pub NP3_RAISE: bool,
    pub W2_COMP_RAISE3: bool,
    pub RESP_PRE_SHAPE: bool,
    pub P1C_REBID6: bool,
    pub ADV_4NT_RKC: bool,
    pub NT_NO_2ND: bool,
    pub RESP_1NT_5H: bool,
    pub F1NT_JUMPSHIFT: bool,
    pub NEGX_RAISE_X: bool,
    pub P1D_JUMP_RAISE: bool,
    pub NEGX_2L_MIN8: bool,
    pub MINOR_PROBE_ANS: bool,
    pub PROBE_OWN_SUIT: bool,
    pub NT_OPENER_X_MINOR: bool,
    pub WEAK_2D_ASK_CONT: bool,
    pub MINORS_4NT: bool,
    pub MINORS_4NT_LOW: bool,
    pub ADV_5M_VALUES: bool,
    pub ADV_5M_3LVL: bool,
    pub ADV_6M_VOID: bool,
    pub KOKISH_21: bool,
    pub KOKISH_21B: bool,
    pub P2D_ANSWERS: bool,
    pub GHESTEM_NO_3C: bool,
    pub KOKISH_21C: bool,
    pub W2D_OVC_LIGHT: bool,
    pub W2_OVC_2S: bool,
    pub SMOLEN_2D: bool,
    pub QUANT_POS_RANGE: bool,
    pub LEAP_MICH_MAJORS: bool,
    pub W2_NEW6: bool,
    pub S1C_CUE_NET_LONG: bool,
    pub REOPEN_X_PASS4: bool,
    pub S2C_POSITIVE: bool,
    pub PRE3M_MAJOR: bool,
    pub NEGX_THEIR_NT: bool,
    pub W2_OVC_GAME7: bool,
    pub ADV_5M_2T: bool,
    pub P1C_INT_1NT: bool,
    pub OVC_4M_ON: bool,
    pub ADV_CUE_CONT: bool,
    pub P2C_ASK_MAJ: bool,
    pub P2D_GAME_LONG: bool,
    pub DOUBLE_SLAM_SAVE: bool,
    pub F1NT_MAJOR: bool,
    pub MINOR_PROBE: bool,
    pub MINOR_PROBE_RAISE: bool,
    pub M3_REBID_MAJ: bool,
    pub STRONG_2C_ASK: bool,
    pub STRONG_2C_ASK_WEAK_RAISE: bool,
    pub STRONG_2C_ASK_CONTESTED: bool,
    pub STRONG_2C_LONG_MINOR: bool,
    pub STRONG_2C_LATER_FIT: bool,
    pub STRONG_2C_NT_SIGNOFF: bool,
    pub P1C1D_STAYMAN_3S: bool,
    pub P2C_2NT_3D: bool,
    pub P2C_2S_2NT_3D: bool,
    pub ANSWER_OPENER_DBL: bool,
    pub SWITCH_1C: bool,
    pub REBID_1C1H: bool,
    pub GNET: bool,
    pub GNET_MAJOR: f64,
    pub GNET_NT: f64,
    pub GNET_MINOR: f64,
    pub GNET_21_PLUS: f64,
    pub SAVE_RULE: bool,
    pub DOUBLE_SAVE: bool,
    pub DBL_SAVE_PRE: bool,
    pub DBL_SAVE_OURS: bool,
    pub PREEMPT_RESP: bool,
    pub STAYMAN_3S_CUE: bool,
    pub RESP_6M_GAME: bool,
    pub NT_TOP_INV_GAME: bool,
    pub JUMP_PREF_CTRL: bool,
    pub F1NT_MINOR4: i64,
    pub TEXAS_MINOR8: i64,
    pub RAISE18_MINOR: i64,
    pub NT1_6M_JUMP: bool,
    pub F1NT_OWN6: bool,
    pub RB_RAISE4: bool,
    pub INV10_PASS: bool,
    pub XFER_2NT_OPEN: bool,
    pub XFER_2NT_RESP: bool,
    pub XFER_SUPERACC: bool,
    pub NT2_FLAT: bool,
    pub STAYMAN_2NT_GAME: bool,
    pub STAYMAN_2NT_FIT4: bool,
    pub STAYMAN_2C_FIT_LOW: bool,
    pub XFER_4C_4M: bool,
    pub JACOBY_3M_OPENER: bool,
    pub JACOBY_3M_RESP: bool,
    pub MINOR_3M_READ: bool,
    pub MINOR_3M_CALL: bool,
    pub RESP2_1C: bool,
    pub NT_REBID_4M: bool,
    pub STRONG1C_DEF: bool,
    pub ADV_2NT_W2: bool,
    pub ADV_2NT_2C: bool,
    pub W2_NO_RELAY: bool,
}

fn get(k: &str, d: &str) -> String {
    std::env::var(k).unwrap_or_else(|_| d.to_string())
}

fn py_int(name: &str, s: &str) -> i64 {
    s.trim().replace('_', "").parse().unwrap_or_else(|_| panic!("{name}: invalid int {s:?}"))
}

fn py_float(name: &str, s: &str) -> f64 {
    s.trim().replace('_', "").parse().unwrap_or_else(|_| panic!("{name}: invalid float {s:?}"))
}

fn load() -> NbSwitches {
    let mut s = NbSwitches::default();
    s.WEAK_TWO_SUIT = get("BIQ_WEAK_TWO_SUIT", "1") == "1";
    s.PRE3M_HONOURS = get("BIQ_PRE3M_HONOURS", "1") == "1";
    s.SHORT_HONOUR_OPEN = get("BIQ_SHORT_HONOUR_OPEN", "0") == "1";
    s.RKC_TRUMP = get("BIQ_RKC_TRUMP", "1") == "1";
    s.KING_ASK_STEPS = get("BIQ_KING_ASK_STEPS", "1") == "1";
    s.QUEEN_ASK_ANSWER = get("BIQ_QUEEN_ASK_ANSWER", "1") == "1";
    s.RKC_VOID_ANSWER = get("BIQ_RKC_VOID_ANSWER", "1") == "1";
    s.RKC_ASKER_PLACES = get("BIQ_RKC_ASKER_PLACES", "1") == "1";
    s.CUE_RANK_FIX = get("BIQ_CUE_RANK_FIX", "1") == "1";
    s.C2_CONT_SECOND = get("BIQ_2C_CONT_SECOND", "1") == "1";
    s.CUE_TRY_FIX = get("BIQ_CUE_TRY_FIX", "1") == "1";
    s.LAW_TIGHT = get("BIQ_LAW_TIGHT", "1") == "1";
    s.LAW_OVC_RAISE = get("BIQ_LAW_OVC_RAISE", "0") == "1";
    s.LATE_TOX = get("BIQ_LATE_TOX", "0") == "1";
    s.LAW_NO_SAVE_OVER_3NT = get("BIQ_LAW_NO_SAVE_OVER_3NT", "0") == "1";
    s.STRONG_TWOS = get("BIQ_STRONG_TWOS", "1") == "1";
    s.ACOL_S2_LIMITS = get("BIQ_ACOL_S2_LIMITS", "1") == "1";
    s.ACOL_1NT_RANGE = get("BIQ_ACOL_1NT_RANGE", "1") == "1";
    s.ACOL_LONG_MINOR = get("BIQ_ACOL_LONG_MINOR", "1") == "1";
    s.ACOL_4441 = get("BIQ_ACOL_4441", "1") == "1";
    s.S2_SPLINTER = get("BIQ_S2_SPLINTER", "1") == "1";
    s.S2_3NT_FLAT = get("BIQ_S2_3NT_FLAT", "1") == "1";
    s.S2_NO_NET = get("BIQ_S2_NO_NET", "1") == "1";
    s.ACOL_IJO = get("BIQ_ACOL_IJO", "1") == "1";
    s.S2_OVERCALLS = get("BIQ_S2_OVERCALLS", "1") == "1";
    s.S2_RESPONSES = get("BIQ_S2_RESPONSES", "1") == "1";
    s.TWO_SUITER_GATE = get("BIQ_TWO_SUITER_GATE", "1") == "1";
    s.WEAK_NT_DOUBLE = get("BIQ_WEAK_NT_DOUBLE", "1") == "1";
    s.ACOL_ADVANCES = get("BIQ_ACOL_ADVANCES", "1") == "1";
    s.NTX_ONCE = get("BIQ_NTX_ONCE", "1") == "1";
    s.NAT_1NT_COMP = get("BIQ_NAT_1NT_COMP", "1") == "1";
    s.NAT_NT_ANSWERS = get("BIQ_NAT_NT_ANSWERS", "1") == "1";
    s.BENJAMIN = get("BIQ_BENJAMIN", "1") == "1";
    s.NT_AFTER_2C = get("BIQ_NT_AFTER_2C", "1") == "1";
    s.NT_AFTER_1C = get("BIQ_NT_AFTER_1C", "1") == "1";
    s.NT2_AFTER_1C = get("BIQ_NT2_AFTER_1C", "1") == "1";
    s.KOKISH_2NT_VIEW = get("BIQ_KOKISH_2NT_VIEW", "1") == "1";
    s.SLAM_SYS_FLOOR = get("BIQ_SLAM_SYS_FLOOR", "1") == "1";
    s.SLAM_LEARNED = get("BIQ_SLAM_LEARNED", "");
    s.PM_FLOOR = get("BIQ_PM_FLOOR", "1") == "1";
    s.PM_GAME = get("BIQ_PM_GAME", "1") == "1";
    s.SLAM_CONTESTED = get("BIQ_SLAM_CONTESTED", "0") == "1";
    s.SLAM_IMPLIED = get("BIQ_SLAM_IMPLIED", "1") == "1";
    s.SLAM_IMPLIED_L2 = get("BIQ_SLAM_IMPLIED_L2", "1") == "1";
    s.SLAM_IMPLIED_MIN = py_int("SLAM_IMPLIED_MIN", &get("BIQ_SLAM_IMPLIED_MIN", "30"));
    s.SLAM_FIT_MIN = py_int("SLAM_FIT_MIN", &get("BIQ_SLAM_FIT_MIN", "30"));
    s.SLAM_SELF_MIN = py_int("SLAM_SELF_MIN", &get("BIQ_SLAM_SELF_MIN", "31"));
    s.SLAM_NT_MIN = py_int("SLAM_NT_MIN", &get("BIQ_SLAM_NT_MIN", "33"));
    s.SLAM_NT6_MIN = py_int("SLAM_NT6_MIN", &get("BIQ_SLAM_NT6_MIN", "34"));
    s.SLAM_TRY_HCP = py_int("SLAM_TRY_HCP", &get("BIQ_SLAM_TRY_HCP", "14"));
    s.SLAM_FIT_L2 = get("BIQ_SLAM_FIT_L2", "0") == "1";
    s.SLAM_STRONG_RESP = get("BIQ_SLAM_STRONG_RESP", "1") == "1";
    s.SLAM_PREC_1C = get("BIQ_SLAM_PREC_1C", "1") == "1";
    s.SLAM_RKC_LEARNED = get("BIQ_SLAM_RKC_LEARNED", "1") == "1";
    s.LEGALIZE_STRICT = get("BIQ_LEGALIZE_STRICT", "1") == "1";
    s.LIGHT_OPEN = get("BIQ_LIGHT_OPEN", "1") == "1";
    s.CALLSPEC_OPEN = get("BIQ_CALLSPEC_OPEN", "1") == "1";
    s.MAJOR_1C1D = get("BIQ_MAJOR_1C1D", "0") == "1";
    s.RAISE_1C1M = get("BIQ_RAISE_1C1M", "1") == "1";
    s.CUE_AGREED_STRICT = get("BIQ_CUE_AGREED_STRICT", "1") == "1";
    s.NT_1C1D2N = get("BIQ_NT_1C1D2N", "1") == "1";
    s.PREC_2NT_FLOOR = get("BIQ_PREC_2NT_FLOOR", "1") == "1";
    s.PREC_2NT_OPEN = get("BIQ_PREC_2NT_OPEN", "1") == "1";
    s.PREC_NT_LEN = get("BIQ_PREC_NT_LEN", "1") == "1";
    s.PREC_OPEN_SHAPE = get("BIQ_PREC_OPEN_SHAPE", "1") == "1";
    s.RKC_CUE_GATE = get("BIQ_RKC_CUE_GATE", "1") == "1";
    s.KING_GRAND_STRICT = get("BIQ_KING_GRAND_STRICT", "1") == "1";
    s.NEG_X_STRICT = get("BIQ_NEG_X_STRICT", "1") == "1";
    s.SAVE_NO_SLAM = get("BIQ_SAVE_NO_SLAM", "1") == "1";
    s.X_4NT_MINOR = get("BIQ_X_4NT_MINOR", "1") == "1";
    s.WEAK2_X_NT = get("BIQ_WEAK2_X_NT", "1") == "1";
    s.REOPEN_SHORT = get("BIQ_REOPEN_SHORT", "1") == "1";
    s.REOPEN_RAISE3 = get("BIQ_REOPEN_RAISE3", "1") == "1";
    s.P1C_RAISE_SLAM = get("BIQ_P1C_RAISE_SLAM", "1") == "1";
    s.X1NT_PEN = get("BIQ_X1NT_PEN", "1") == "1";
    s.TOX_ADV_LONG = get("BIQ_TOX_ADV_LONG", "1") == "1";
    s.S1C_CUE_NET = get("BIQ_S1C_CUE_NET", "1") == "1";
    s.PREEMPT_RAISE = get("BIQ_PREEMPT_RAISE", "1") == "1";
    s.PREC_LIMITED_PASS = get("BIQ_PREC_LIMITED_PASS", "1") == "1";
    s.NT_OPENER_X = get("BIQ_NT_OPENER_X", "1") == "1";
    s.WEAK2_NEW_FORCING = get("BIQ_WEAK2_NEW_FORCING", "1") == "1";
    s.OVC1NT_8 = get("BIQ_OVC1NT_8", "1") == "1";
    s.CUE_CONT_ANY = get("BIQ_CUE_CONT_ANY", "1") == "1";
    s.ABANDON_GATES = get("BIQ_ABANDON_GATES", "1") == "1";
    s.REBID_2NT_ANS = get("BIQ_REBID_2NT_ANS", "1") == "1";
    s.S1C_FORCE_COMP = get("BIQ_S1C_FORCE_COMP", "0") == "1";
    s.ABANDON_NOJUMP = get("BIQ_ABANDON_NOJUMP", "1") == "1";
    s.OVC_X_ANSWER = get("BIQ_OVC_X_ANSWER", "1") == "1";
    s.RAISE_TRY_LTC = get("BIQ_RAISE_TRY_LTC", "1") == "1";
    s.LIMIT_ACCEPT_LTC = get("BIQ_LIMIT_ACCEPT_LTC", "1") == "1";
    s.LIMIT_ACCEPT_7 = get("BIQ_LIMIT_ACCEPT_7", "1") == "1";
    s.LIMIT_RKC_4L = get("BIQ_LIMIT_RKC_4L", "0") == "1";
    s.JACOBY_RKC = get("BIQ_JACOBY_RKC", "0") == "1";
    s.NT_SLAM_NET = get("BIQ_NT_SLAM_NET", "1") == "1";
    s.NT_SLAM_MIN = py_int("NT_SLAM_MIN", &get("BIQ_NT_SLAM_MIN", "31"));
    s.SUIT_SLAM_NET = get("BIQ_SUIT_SLAM_NET", "1") == "1";
    s.SUIT_SLAM_MIN = py_int("SUIT_SLAM_MIN", &get("BIQ_SUIT_SLAM_MIN", "29"));
    s.NT_FIT_4M = get("BIQ_NT_FIT_4M", "1") == "1";
    s.ADV_SAVE_5M = get("BIQ_ADV_SAVE_5M", "1") == "1";
    s.LAW_NO_4 = get("BIQ_LAW_NO_4", "1") == "1";
    s.UCB_LEVEL_FIX = get("BIQ_UCB_LEVEL_FIX", "1") == "1";
    s.ADV_JUMP_RAISE = get("BIQ_ADV_JUMP_RAISE", "1") == "1";
    s.JUMPRAISE_GATE = get("BIQ_JUMPRAISE_GATE", "1") == "1";
    s.P1C1D_CONT = get("BIQ_P1C1D_CONT", "1") == "1";
    s.P1C1D_NT_READ = get("BIQ_P1C1D_NT_READ", "0") == "1";
    s.P1C1D_1S_NT = get("BIQ_P1C1D_1S_NT", "0") == "1";
    s.TRANSFER_ONCE = get("BIQ_TRANSFER_ONCE", "1") == "1";
    s.W2_RESP = get("BIQ_W2_RESP", "1") == "1";
    s.OPENER_21_REBID = get("BIQ_OPENER_21_REBID", "1") == "1";
    s.W2_ASK_BAL = get("BIQ_W2_ASK_BAL", "0") == "1";
    s.W2_ASK_BAL3 = get("BIQ_W2_ASK_BAL3", "1") == "1";
    s.W2_BAL_4M = get("BIQ_W2_BAL_4M", "1") == "1";
    s.W2_ASK_GAME = get("BIQ_W2_ASK_GAME", "1") == "1";
    s.W2_RAISE4_COMP = get("BIQ_W2_RAISE4_COMP", "1") == "1";
    s.W2_SEVEN_4M = get("BIQ_W2_SEVEN_4M", "1") == "1";
    s.W2_ASK_SHAPE = get("BIQ_W2_ASK_SHAPE", "1") == "1";
    s.M_3NT_1516 = get("BIQ_M_3NT_1516", "1") == "1";
    s.ADV_JR_OVER_BID = get("BIQ_ADV_JR_OVER_BID", "0") == "1";
    s.ADV_RAISE_STALE = get("BIQ_ADV_RAISE_STALE", "1") == "1";
    s.XFER_PASSED = get("BIQ_XFER_PASSED", "1") == "1";
    s.FALSE_PREF = get("BIQ_FALSE_PREF", "1") == "1";
    s.OVC_RAISE_GATE = get("BIQ_OVC_RAISE_GATE", "1") == "1";
    s.REVERSE_STRICT = get("BIQ_REVERSE_STRICT", "1") == "1";
    s.REV_MY_PASS = get("BIQ_REV_MY_PASS", "0") == "1";
    s.RKC_QUEEN_ASK = get("BIQ_RKC_QUEEN_ASK", "0") == "1";
    s.COMPETE_WEAK6 = get("BIQ_COMPETE_WEAK6", "1") == "1";
    s.OPENER_4M = get("BIQ_OPENER_4M", "1") == "1";
    s.P1D_LIGHT = get("BIQ_P1D_LIGHT", "1") == "1";
    s.LEGALIZE_2ND = get("BIQ_LEGALIZE_2ND", "1") == "1";
    s.WEAK2_X_SHAPE = get("BIQ_WEAK2_X_SHAPE", "1") == "1";
    s.X_SLAM_VOID = get("BIQ_X_SLAM_VOID", "1") == "1";
    s.FLAT_NO_STAYMAN = get("BIQ_FLAT_NO_STAYMAN", "1") == "1";
    s.NEGX_SUPPORT_FIRST = get("BIQ_NEGX_SUPPORT_FIRST", "0") == "1";
    s.NEW3_NT = get("BIQ_NEW3_NT", "1") == "1";
    s.STAYMAN_3NT_S = get("BIQ_STAYMAN_3NT_S", "1") == "1";
    s.WEAK2_COMPETE4 = get("BIQ_WEAK2_COMPETE4", "1") == "1";
    s.LEGALIZE_MORE = get("BIQ_LEGALIZE_MORE", "1") == "1";
    s.X_LONG_MAJOR = get("BIQ_X_LONG_MAJOR", "1") == "1";
    s.LEGALIZE_3RD = get("BIQ_LEGALIZE_3RD", "1") == "1";
    s.OVC_RAISE4 = get("BIQ_OVC_RAISE4", "1") == "1";
    s.PREEMPT_ONCE = get("BIQ_PREEMPT_ONCE", "1") == "1";
    s.PULL_LOWX = get("BIQ_PULL_LOWX", "1") == "1";
    s.NT_OVC_16 = get("BIQ_NT_OVC_16", "0") == "1";
    s.NT_OVC_16_READ = get("BIQ_NT_OVC_16_READ", "0") == "1";
    s.X_TWICE = get("BIQ_X_TWICE", "1") == "1";
    s.LEB_DIRECT = get("BIQ_LEB_DIRECT", "1") == "1";
    s.SUPERACC_8 = get("BIQ_SUPERACC_8", "1") == "1";
    s.CUE_NOT_AGREED = get("BIQ_CUE_NOT_AGREED", "1") == "1";
    s.P2NT_LIMIT = get("BIQ_P2NT_LIMIT", "1") == "1";
    s.SUPPORT_X_FIRST = get("BIQ_SUPPORT_X_FIRST", "1") == "1";
    s.P1C_BOTH_OPPS = get("BIQ_P1C_BOTH_OPPS", "1") == "1";
    s.OVC_OVER_XFER = get("BIQ_OVC_OVER_XFER", "1") == "1";
    s.XFER_MINOR_3M = get("BIQ_XFER_MINOR_3M", "1") == "1";
    s.RESP_LONG_M = get("BIQ_RESP_LONG_M", "1") == "1";
    s.ACCEPT_3M_INV = get("BIQ_ACCEPT_3M_INV", "1") == "1";
    s.OVC_RAISE4_4T = get("BIQ_OVC_RAISE4_4T", "1") == "1";
    s.PREEMPT_NO_REBID = get("BIQ_PREEMPT_NO_REBID", "1") == "1";
    s.RAISE_TRY_2NT = get("BIQ_RAISE_TRY_2NT", "1") == "1";
    s.WJO_SHAPE = get("BIQ_WJO_SHAPE", "1") == "1";
    s.FSF_OPENER = get("BIQ_FSF_OPENER", "1") == "1";
    s.CHECKBACK_2NT = get("BIQ_CHECKBACK_2NT", "1") == "1";
    s.D1_NT_REBID = get("BIQ_D1_NT_REBID", "1") == "1";
    s.RB_MINOR_2NT = get("BIQ_RB_MINOR_2NT", "1") == "1";
    s.PASSED_2NT_RAISE = get("BIQ_PASSED_2NT_RAISE", "0") == "1";
    s.P1C_1H_STAYMAN = get("BIQ_P1C_1H_STAYMAN", "1") == "1";
    s.P1C_1H_FLAT = get("BIQ_P1C_1H_FLAT", "1") == "1";
    s.P1C_2D_2H = get("BIQ_P1C_2D_2H", "0") == "1";
    s.P1C_2D_2H_READ = get("BIQ_P1C_2D_2H_READ", "1") == "1";
    s.W2_RAISE_FLAT = get("BIQ_W2_RAISE_FLAT", "1") == "1";
    s.JR_CUE = get("BIQ_JR_CUE", "1") == "1";
    s.ML_BACK_MAJOR = get("BIQ_ML_BACK_MAJOR", "1") == "1";
    s.WEAK_ESCAPE_1NT = get("BIQ_WEAK_ESCAPE_1NT", "1") == "1";
    s.MINOR_3NT_STOP = get("BIQ_MINOR_3NT_STOP", "1") == "1";
    s.TEXAS_LOW = get("BIQ_TEXAS_LOW", "1") == "1";
    s.XDBL_MAJOR = get("BIQ_XDBL_MAJOR", "1") == "1";
    s.STAYMAN_MINOR = get("BIQ_STAYMAN_MINOR", "0") == "1";
    s.NEGX_THEIR_MAJOR = get("BIQ_NEGX_THEIR_MAJOR", "1") == "1";
    s.NEGX_1S_HEARTS = get("BIQ_NEGX_1S_HEARTS", "1") == "1";
    s.W2D_NO_4D = get("BIQ_W2D_NO_4D", "1") == "1";
    s.OPENER_F1NT = get("BIQ_OPENER_F1NT", "1") == "1";
    s.P_NT_DEF = get("BIQ_P_NT_DEF", "1") == "1";
    s.RESP_55_SPADES = get("BIQ_RESP_55_SPADES", "1") == "1";
    s.OVC1_SIX = get("BIQ_OVC1_SIX", "1") == "1";
    s.OVC_SIX9 = py_int("OVC_SIX9", &{ let r = get("BIQ_OVC_SIX9", "2"); if r.is_empty() { "0".to_string() } else { r } });
    s.ADV_COMPETE = py_int("ADV_COMPETE", &{ let r = get("BIQ_ADV_COMPETE", "0"); if r.is_empty() { "0".to_string() } else { r } });
    s.ML_2D_DOUBLED = get("BIQ_ML_2D_DOUBLED", "1") == "1";
    s.P1C_1H_MINOR = get("BIQ_P1C_1H_MINOR", "1") == "1";
    s.P1C_WEAK_MINOR_BAL = get("BIQ_P1C_WEAK_MINOR_BAL", "0") == "1";
    s.DRURY = get("BIQ_DRURY", "1") == "1";
    s.DRURY_11 = get("BIQ_DRURY_11", "1") == "1";
    s.FREE_SUPPORT_NEW = get("BIQ_FREE_SUPPORT_NEW", "1") == "1";
    s.OVC_EXTRAS_GAME = get("BIQ_OVC_EXTRAS_GAME", "1") == "1";
    s.OVC_EXTRAS_PASS = get("BIQ_OVC_EXTRAS_PASS", "0") == "1";
    s.LIMITED_PASS_21 = get("BIQ_21_LIMITED_PASS", "1") == "1";
    s.OVC_RHO_BID_PASS = get("BIQ_OVC_RHO_BID_PASS", "0") == "1";
    s.LEGALIZE_4_LONG = get("BIQ_LEGALIZE_4_LONG", "1") == "1";
    s.PREC_OPEN_11_5332 = get("BIQ_PREC_OPEN_11_5332", "0") == "1";
    s.SWITCH_1C_X = get("BIQ_SWITCH_1C_X", "1") == "1";
    s.M1H_1S = get("BIQ_M1H_1S", "0") == "1";
    s.SANDWICH_2S6 = get("BIQ_SANDWICH_2S6", "1") == "1";
    s.ML_ADVANCER_FIX = get("BIQ_ML_ADVANCER_FIX", "1") == "1";
    s.OVR1NT_RUN6 = get("BIQ_OVR1NT_RUN6", "1") == "1";
    s.CUE_RAISE = get("BIQ_CUE_RAISE", "1") == "1";
    s.BERGEN_LIMITS = get("BIQ_BERGEN_LIMITS", "1") == "1";
    s.NFB_NOT_FORCING = get("BIQ_NFB_NOT_FORCING", "1") == "1";
    s.M_OVR1NT_PASS = get("BIQ_M_OVR1NT_PASS", "1") == "1";
    s.FORCED_CUE = get("BIQ_FORCED_CUE", "0") == "1";
    s.PREC_NT_5M_7 = get("BIQ_PREC_NT_5M_7", "0") == "1";
    s.RESP_1D_1NT11 = get("BIQ_RESP_1D_1NT11", "1") == "1";
    s.CUE_NO_PASS = get("BIQ_CUE_NO_PASS", "1") == "1";
    s.NEGX_RAISE_COMP = get("BIQ_NEGX_RAISE_COMP", "1") == "1";
    s.CUE_RAISE3 = get("BIQ_CUE_RAISE3", "1") == "1";
    s.P1D_MINORS_3C = get("BIQ_P1D_MINORS_3C", "0") == "1";
    s.P1D_1H_1S = get("BIQ_P1D_1H_1S", "1") == "1";
    s.P_2NT_LIMIT_ANS = get("BIQ_P_2NT_LIMIT_ANS", "1") == "1";
    s.RESP_1S_3H = get("BIQ_RESP_1S_3H", "1") == "1";
    s.GAME_1M1N2M = get("BIQ_1M1N2M_GAME", "1") == "1";
    s.W2_SINGLETON_PASS = get("BIQ_W2_SINGLETON_PASS", "1") == "1";
    s.OVC_JUMP_4T = get("BIQ_OVC_JUMP_4T", "1") == "1";
    s.S1C_RAISE3 = get("BIQ_S1C_RAISE3", "1") == "1";
    s.X_54_MAJOR = get("BIQ_X_54_MAJOR", "1") == "1";
    s.LEGALIZE_1NT_OVC = get("BIQ_LEGALIZE_1NT_OVC", "1") == "1";
    s.OVC_REBID_SILENT = get("BIQ_OVC_REBID_SILENT", "1") == "1";
    s.S2C_REBID_MINOR = get("BIQ_2C_REBID_MINOR", "0") == "1";
    s.UCB_DECLINE_CHEAP = get("BIQ_UCB_DECLINE_CHEAP", "0") == "1";
    s.P2C_ASK11 = get("BIQ_P2C_ASK11", "1") == "1";
    s.RESP_1NT_MISFIT = get("BIQ_RESP_1NT_MISFIT", "1") == "1";
    s.S1C_CLUBS6 = get("BIQ_S1C_CLUBS6", "0") == "1";
    s.P_W2_RAISE4 = get("BIQ_P_W2_RAISE4", "1") == "1";
    s.COMP_SHOW_MAJOR = get("BIQ_COMP_SHOW_MAJOR", "0") == "1";
    s.CUE_ANSWER_SHAPE = get("BIQ_CUE_ANSWER_SHAPE", "1") == "1";
    s.X_PASS_6 = get("BIQ_X_PASS_6", "0") == "1";
    s.OPEN_4NT_ANS = get("BIQ_OPEN_4NT_ANS", "1") == "1";
    s.OPENER_PASS_REBID = get("BIQ_OPENER_PASS_REBID", "1") == "1";
    s.LEGALIZE_SAME = get("BIQ_LEGALIZE_SAME", "1") == "1";
    s.PRE_OVC_11 = get("BIQ_PRE_OVC_11", "1") == "1";
    s.RAISE_FREE_MAJOR = get("BIQ_RAISE_FREE_MAJOR", "1") == "1";
    s.NEGX_SUPPORT_21 = get("BIQ_NEGX_SUPPORT_21", "1") == "1";
    s.CUE_REPLY_ORDER = get("BIQ_CUE_REPLY_ORDER", "1") == "1";
    s.FREE_BID_2NT = get("BIQ_FREE_BID_2NT", "1") == "1";
    s.JR_ONE_LEVEL = get("BIQ_JR_ONE_LEVEL", "1") == "1";
    s.LEGALIZE_GF_RAISE = get("BIQ_LEGALIZE_GF_RAISE", "1") == "1";
    s.LEGALIZE_2C_REBID = get("BIQ_LEGALIZE_2C_REBID", "1") == "1";
    s.NT_REVERSE = get("BIQ_1NT_REVERSE", "1") == "1";
    s.D2C_MAJOR = get("BIQ_1D2C_MAJOR", "1") == "1";
    s.OPENER_21_GF = get("BIQ_OPENER_21_GF", "0") == "1";
    s.NEGX_SUPPORT_P = get("BIQ_NEGX_SUPPORT_P", "0") == "1";
    s.FREE_2H_21 = get("BIQ_FREE_2H_21", "0") == "1";
    s.LEGALIZE_NT_ADV_ONLY = get("BIQ_LEGALIZE_NT_ADV_ONLY", "1") == "1";
    s.SANDWICH_1LEVEL = get("BIQ_SANDWICH_1LEVEL", "1") == "1";
    s.OPENER_RAISE_6M = get("BIQ_OPENER_RAISE_6M", "1") == "1";
    s.OPENER_JUMP_SINGLETON = get("BIQ_OPENER_JUMP_SINGLETON", "0") == "1";
    s.OPENER_RAISE_LTC = get("BIQ_OPENER_RAISE_LTC", "0") == "1";
    s.KOKISH_2425 = get("BIQ_KOKISH_2425", "0") == "1";
    s.P1D_2D_RELAY = get("BIQ_P1D_2D_RELAY", "1") == "1";
    s.P1D_2H_MAJORS = get("BIQ_P1D_2H_MAJORS", "0") == "1";
    s.P_NT_DEF5 = get("BIQ_P_NT_DEF5", "0") == "1";
    s.NT_REBID_ACCEPT = get("BIQ_NT_REBID_ACCEPT", "0") == "1";
    s.COMPETE_GAME = get("BIQ_COMPETE_GAME", "0") == "1";
    s.COMPETE_GAME7 = get("BIQ_COMPETE_GAME7", "1") == "1";
    s.COMPETE_RAISE_PASS = get("BIQ_COMPETE_RAISE_PASS", "0") == "1";
    s.NT_RESP_NEGX = get("BIQ_NT_RESP_NEGX", "0") == "1";
    s.PREC_NT_5M_Q = get("BIQ_PREC_NT_5M_Q", "0") == "1";
    s.INVITE_1M1N2M = get("BIQ_INVITE_1M1N2M", "1") == "1";
    s.QUANT_NO_GERBER = get("BIQ_QUANT_NO_GERBER", "1") == "1";
    s.TOX_PULL = get("BIQ_TOX_PULL", "0") == "1";
    s.NTX_RUN = get("BIQ_NTX_RUN", "1") == "1";
    s.BALANCE_ACT = get("BIQ_BALANCE_ACT", "1") == "1";
    s.GF_3NT = get("BIQ_GF_3NT", "1") == "1";
    s.SHAPE_ACT = get("BIQ_SHAPE_ACT", "1") == "1";
    s.BIQ_CUE_NO_PASS = get("BIQ_CUE_NO_PASS", "1") == "1";
    s.DBL_RESCUE = get("BIQ_DBL_RESCUE", "1") == "1";
    s.GF_MAJOR = get("BIQ_GF_MAJOR", "1") == "1";
    s.PREC_4M_RAISE = get("BIQ_PREC_4M_RAISE", "1") == "1";
    s.PRE_X_MAJORS = py_int("PRE_X_MAJORS", &get("BIQ_PRE_X_MAJORS", "13"));
    s.SLAM_NT_REBID = get("BIQ_SLAM_NT_REBID", "1") == "1";
    s.CUE_CONT = get("BIQ_CUE_CONT", "1") == "1";
    s.FORCED_NT_FIRST = get("BIQ_FORCED_NT_FIRST", "1") == "1";
    s.OPENER_FALLBACK = get("BIQ_OPENER_FALLBACK", "1") == "1";
    s.CUE_CONT_FIT = get("BIQ_CUE_CONT_FIT", "1") == "1";
    s.CUE_4NT_1C = get("BIQ_CUE_4NT_1C", "1") == "1";
    s.CUE_CONT_RKCT = get("BIQ_CUE_CONT_RKCT", "1") == "1";
    s.FORCING_FIXES = get("BIQ_FORCING_FIXES", "1") == "1";
    s.OPENER_3NT_TO_MAJOR = get("BIQ_OPENER_3NT_TO_MAJOR", "1") == "1";
    s.NT2_XFER_CONT = get("BIQ_NT2_XFER_CONT", "1") == "1";
    s.OPENER_SIGNOFF_PASS = get("BIQ_OPENER_SIGNOFF_PASS", "1") == "1";
    s.BERGEN_OPENER = get("BIQ_BERGEN_OPENER", "1") == "1";
    s.OVC_CUE2 = get("BIQ_OVC_CUE2", "1") == "1";
    s.TOX_RAISE_TIGHT = get("BIQ_TOX_RAISE_TIGHT", "1") == "1";
    s.RESPECT_GAME = get("BIQ_RESPECT_GAME", "1") == "1";
    s.LAW_ONCE = get("BIQ_LAW_ONCE", "1") == "1";
    s.NT2_MINORS = get("BIQ_NT2_MINORS", "1") == "1";
    s.NT1_JUMPS = get("BIQ_NT1_JUMPS", "1") == "1";
    s.S1C_FORCING_PASS = get("BIQ_S1C_FORCING_PASS", "1") == "1";
    s.NEGX_3CARD_RAISE = get("BIQ_NEGX_3CARD_RAISE", "0") == "1";
    s.NEGX_X_OUT = get("BIQ_NEGX_X_OUT", "1") == "1";
    s.NEGX_SECOND_X = get("BIQ_NEGX_SECOND_X", "1") == "1";
    s.REOPEN_1NT = get("BIQ_REOPEN_1NT", "1") == "1";
    s.P1C_X_RESP = get("BIQ_P1C_X_RESP", "1") == "1";
    s.P1C_X_RESP2 = get("BIQ_P1C_X_RESP2", "0") == "1";
    s.S1C_X_REBID = get("BIQ_S1C_X_REBID", if s.P1C_X_RESP { "1" } else { "0" }) == "1";
    s.STAYMAN_5M = get("BIQ_STAYMAN_5M", "1") == "1";
    s.BAL_1M2M = get("BIQ_BAL_1M2M", "1") == "1";
    s.OVER_PRE_RAISE = get("BIQ_OVER_PRE_RAISE", "1") == "1";
    s.P1S2C_HEARTS = get("BIQ_P1S2C_HEARTS", "1") == "1";
    s.P1C_JUMP_CUE = get("BIQ_P1C_JUMP_CUE", "1") == "1";
    s.P1C_POS_REBIDS = get("BIQ_P1C_POS_REBIDS", "1") == "1";
    s.NT_REBID_JUMP_F = get("BIQ_NT_REBID_JUMP_F", "1") == "1";
    s.S1C_XADV = get("BIQ_S1C_XADV", "1") == "1";
    s.W2_ASK_GAME14 = get("BIQ_W2_ASK_GAME14", "1") == "1";
    s.RESP_1D_2D_INV = get("BIQ_RESP_1D_2D_INV", "0") == "1";
    s.NEGX_JUMP_GAME = get("BIQ_NEGX_JUMP_GAME", "1") == "1";
    s.X_1NT_OVC = get("BIQ_X_1NT_OVC", "1") == "1";
    s.XRAISE_4M = get("BIQ_XRAISE_4M", "1") == "1";
    s.M_OVR1NT_RAISE = get("BIQ_M_OVR1NT_RAISE", "1") == "1";
    s.NEGX_3M_CONT = get("BIQ_NEGX_3M_CONT", "1") == "1";
    s.S2C_3NT_26 = get("BIQ_2C_3NT_26", "1") == "1";
    s.NT_COMP_3M_3NT = get("BIQ_NT_COMP_3M_3NT", "1") == "1";
    s.P_LANDY_6GOOD = get("BIQ_P_LANDY_6GOOD", "1") == "1";
    s.REOPEN_SIDE4 = get("BIQ_REOPEN_SIDE4", "0") == "1";
    s.XFER_COMP_3M = get("BIQ_XFER_COMP_3M", "1") == "1";
    s.OVC_JUMP_4T_NEW = get("BIQ_OVC_JUMP_4T_NEW", "1") == "1";
    s.P1C_NT_STAYMAN = get("BIQ_P1C_NT_STAYMAN", "1") == "1";
    s.P1C_1M_JUMP4 = get("BIQ_P1C_1M_JUMP4", "1") == "1";
    s.WJO_2HON = get("BIQ_WJO_2HON", "0") == "1";
    s.S2_SECOND_NEG3 = get("BIQ_S2_SECOND_NEG3", "1") == "1";
    s.OVC_JUMP_4T_NEW21 = get("BIQ_OVC_JUMP_4T_NEW21", "0") == "1";
    s.H1S_SP = get("BIQ_1H1S_SP", "0") == "1";
    s.NT_COMP_3M_FORCE = get("BIQ_NT_COMP_3M_FORCE", "1") == "1";
    s.ADV_4M_OVER_4M = get("BIQ_ADV_4M_OVER_4M", "1") == "1";
    s.P_2NT_3C_ANS = get("BIQ_P_2NT_3C_ANS", "1") == "1";
    s.P1C_X_PULL = get("BIQ_P1C_X_PULL", "0") == "1";
    s.NEGX_CUE_ANS = get("BIQ_NEGX_CUE_ANS", "1") == "1";
    s.GF_NO_PASS3 = get("BIQ_GF_NO_PASS3", "1") == "1";
    s.NP3_RAISE = get("BIQ_NP3_RAISE", "1") == "1";
    s.W2_COMP_RAISE3 = get("BIQ_W2_COMP_RAISE3", "1") == "1";
    s.RESP_PRE_SHAPE = get("BIQ_RESP_PRE_SHAPE", "1") == "1";
    s.P1C_REBID6 = get("BIQ_P1C_REBID6", "1") == "1";
    s.ADV_4NT_RKC = get("BIQ_ADV_4NT_RKC", "1") == "1";
    s.NT_NO_2ND = get("BIQ_NT_NO_2ND", "1") == "1";
    s.RESP_1NT_5H = get("BIQ_RESP_1NT_5H", "1") == "1";
    s.F1NT_JUMPSHIFT = get("BIQ_F1NT_JUMPSHIFT", "0") == "1";
    s.NEGX_RAISE_X = get("BIQ_NEGX_RAISE_X", "1") == "1";
    s.P1D_JUMP_RAISE = get("BIQ_P1D_JUMP_RAISE", "0") == "1";
    s.NEGX_2L_MIN8 = get("BIQ_NEGX_2L_MIN8", "0") == "1";
    s.MINOR_PROBE_ANS = get("BIQ_MINOR_PROBE_ANS", "1") == "1";
    s.PROBE_OWN_SUIT = get("BIQ_PROBE_OWN_SUIT", "1") == "1";
    s.NT_OPENER_X_MINOR = get("BIQ_NT_OPENER_X_MINOR", "1") == "1";
    s.WEAK_2D_ASK_CONT = get("BIQ_WEAK_2D_ASK_CONT", "1") == "1";
    s.MINORS_4NT = get("BIQ_MINORS_4NT", "1") == "1";
    s.MINORS_4NT_LOW = get("BIQ_MINORS_4NT_LOW", "1") == "1";
    s.ADV_5M_VALUES = get("BIQ_ADV_5M_VALUES", "1") == "1";
    s.ADV_5M_3LVL = get("BIQ_ADV_5M_3LVL", "1") == "1";
    s.ADV_6M_VOID = get("BIQ_ADV_6M_VOID", "1") == "1";
    s.KOKISH_21 = get("BIQ_KOKISH_21", "1") == "1";
    s.KOKISH_21B = get("BIQ_KOKISH_21B", "1") == "1";
    s.P2D_ANSWERS = get("BIQ_P2D_ANSWERS", "1") == "1";
    s.GHESTEM_NO_3C = get("BIQ_GHESTEM_NO_3C", "1") == "1";
    s.KOKISH_21C = get("BIQ_KOKISH_21C", "1") == "1";
    s.W2D_OVC_LIGHT = get("BIQ_W2D_OVC_LIGHT", "1") == "1";
    s.W2_OVC_2S = get("BIQ_W2_OVC_2S", "1") == "1";
    s.SMOLEN_2D = get("BIQ_SMOLEN_2D", "1") == "1";
    s.QUANT_POS_RANGE = get("BIQ_QUANT_POS_RANGE", "1") == "1";
    s.LEAP_MICH_MAJORS = get("BIQ_LEAP_MICH_MAJORS", "1") == "1";
    s.W2_NEW6 = get("BIQ_W2_NEW6", "1") == "1";
    s.S1C_CUE_NET_LONG = get("BIQ_S1C_CUE_NET_LONG", "1") == "1";
    s.REOPEN_X_PASS4 = get("BIQ_REOPEN_X_PASS4", "1") == "1";
    s.S2C_POSITIVE = get("BIQ_2C_POSITIVE", "1") == "1";
    s.PRE3M_MAJOR = get("BIQ_PRE3M_MAJOR", "1") == "1";
    s.NEGX_THEIR_NT = get("BIQ_NEGX_THEIR_NT", "1") == "1";
    s.W2_OVC_GAME7 = get("BIQ_W2_OVC_GAME7", "1") == "1";
    s.ADV_5M_2T = get("BIQ_ADV_5M_2T", "1") == "1";
    s.P1C_INT_1NT = get("BIQ_P1C_INT_1NT", "1") == "1";
    s.OVC_4M_ON = get("BIQ_OVC_4M_ON", "1") == "1";
    s.ADV_CUE_CONT = get("BIQ_ADV_CUE_CONT", "1") == "1";
    s.P2C_ASK_MAJ = get("BIQ_P2C_ASK_MAJ", "1") == "1";
    s.P2D_GAME_LONG = get("BIQ_P2D_GAME_LONG", "1") == "1";
    s.DOUBLE_SLAM_SAVE = get("BIQ_DOUBLE_SLAM_SAVE", "1") == "1";
    s.F1NT_MAJOR = get("BIQ_F1NT_MAJOR", "1") == "1";
    s.MINOR_PROBE = get("BIQ_MINOR_PROBE", "1") == "1";
    s.MINOR_PROBE_RAISE = get("BIQ_MINOR_PROBE_RAISE", "1") == "1";
    s.M3_REBID_MAJ = get("BIQ_M3_REBID_MAJ", "1") == "1";
    s.STRONG_2C_ASK = get("BIQ_STRONG_2C_ASK", "1") == "1";
    s.STRONG_2C_ASK_WEAK_RAISE = get("BIQ_STRONG_2C_ASK_WEAK_RAISE", "1") == "1";
    s.STRONG_2C_ASK_CONTESTED = get("BIQ_STRONG_2C_ASK_CONTESTED", "1") == "1";
    s.STRONG_2C_LONG_MINOR = get("BIQ_STRONG_2C_LONG_MINOR", "1") == "1";
    s.STRONG_2C_LATER_FIT = get("BIQ_STRONG_2C_LATER_FIT", "1") == "1";
    s.STRONG_2C_NT_SIGNOFF = get("BIQ_2C_NT_SIGNOFF", "0") == "1";
    s.P1C1D_STAYMAN_3S = get("BIQ_P1C1D_STAYMAN_3S", "0") == "1";
    s.P2C_2NT_3D = get("BIQ_P2C_2NT_3D", "1") == "1";
    s.P2C_2S_2NT_3D = get("BIQ_P2C_2S_2NT_3D", "1") == "1";
    s.ANSWER_OPENER_DBL = get("BIQ_ANSWER_OPENER_DBL", "1") == "1";
    s.SWITCH_1C = get("BIQ_SWITCH_1C", "1") == "1";
    s.REBID_1C1H = get("BIQ_REBID_1C1H", "1") == "1";
    s.GNET = get("BIQ_GAME_NET", "1") == "1";
    s.GNET_MAJOR = py_float("GNET_MAJOR", &get("BIQ_GNET_MAJOR", "25"));
    s.GNET_NT = py_float("GNET_NT", &get("BIQ_GNET_NT", "24"));
    s.GNET_MINOR = py_float("GNET_MINOR", &get("BIQ_GNET_MINOR", "29"));
    s.GNET_21_PLUS = py_float("GNET_21_PLUS", &get("BIQ_GNET_21_PLUS", "0"));
    s.SAVE_RULE = get("BIQ_SAVE_RULE", "1") == "1";
    s.DOUBLE_SAVE = get("BIQ_DOUBLE_SAVE", "1") == "1";
    s.DBL_SAVE_PRE = get("BIQ_DBL_SAVE_PRE", "1") == "1";
    s.DBL_SAVE_OURS = get("BIQ_DBL_SAVE_OURS", "0") == "1";
    s.PREEMPT_RESP = get("BIQ_PREEMPT_RESP", "1") == "1";
    s.STAYMAN_3S_CUE = get("BIQ_STAYMAN_3S_CUE", "1") == "1";
    s.RESP_6M_GAME = get("BIQ_RESP_6M_GAME", "0") == "1";
    s.NT_TOP_INV_GAME = get("BIQ_NT_TOP_INV_GAME", "0") == "1";
    s.JUMP_PREF_CTRL = get("BIQ_JUMP_PREF_CTRL", "0") == "1";
    s.F1NT_MINOR4 = py_int("F1NT_MINOR4", &get("BIQ_F1NT_MINOR4", "2"));
    s.TEXAS_MINOR8 = py_int("TEXAS_MINOR8", &get("BIQ_TEXAS_MINOR8", "2"));
    s.RAISE18_MINOR = py_int("RAISE18_MINOR", &get("BIQ_RAISE18_MINOR", "1"));
    s.NT1_6M_JUMP = get("BIQ_1NT_6M_JUMP", "1") == "1";
    s.F1NT_OWN6 = get("BIQ_F1NT_OWN6", "1") == "1";
    s.RB_RAISE4 = get("BIQ_RB_RAISE4", "1") == "1";
    s.INV10_PASS = get("BIQ_INV10_PASS", "1") == "1";
    s.XFER_2NT_OPEN = get("BIQ_XFER_2NT_OPEN", "1") == "1";
    s.XFER_2NT_RESP = get("BIQ_XFER_2NT_RESP", "0") == "1";
    s.XFER_SUPERACC = get("BIQ_XFER_SUPERACC", "0") == "1";
    s.NT2_FLAT = get("BIQ_NT2_FLAT", "0") == "1";
    s.STAYMAN_2NT_GAME = get("BIQ_STAYMAN_2NT_GAME", "1") == "1";
    s.STAYMAN_2NT_FIT4 = get("BIQ_STAYMAN_2NT_FIT4", "1") == "1";
    s.STAYMAN_2C_FIT_LOW = get("BIQ_STAYMAN_2C_FIT_LOW", "1") == "1";
    s.XFER_4C_4M = get("BIQ_XFER_4C_4M", "1") == "1";
    s.JACOBY_3M_OPENER = get("BIQ_JACOBY_3M_OPENER", "0") == "1";
    s.JACOBY_3M_RESP = get("BIQ_JACOBY_3M_RESP", "0") == "1";
    s.MINOR_3M_READ = get("BIQ_MINOR_3M_READ", "1") == "1";
    s.MINOR_3M_CALL = get("BIQ_MINOR_3M_CALL", "1") == "1";
    s.RESP2_1C = get("BIQ_RESP2_1C", "1") == "1";
    s.NT_REBID_4M = get("BIQ_NT_REBID_4M", "1") == "1";
    s.STRONG1C_DEF = get("BIQ_STRONG1C_DEF", "1") == "1";
    s.ADV_2NT_W2 = get("BIQ_ADV_2NT_W2", "0") == "1";
    s.ADV_2NT_2C = get("BIQ_ADV_2NT_2C", "1") == "1";
    s.W2_NO_RELAY = get("BIQ_W2_NO_RELAY", "0") == "1";
    s
}

pub static SW: OvCell<NbSwitches> = OvCell::new(load);

pub fn dump() -> Vec<(&'static str, String)> {
    let s = &*SW;
    vec![
        ("WEAK_TWO_SUIT", format!("{:?}", s.WEAK_TWO_SUIT)),
        ("PRE3M_HONOURS", format!("{:?}", s.PRE3M_HONOURS)),
        ("SHORT_HONOUR_OPEN", format!("{:?}", s.SHORT_HONOUR_OPEN)),
        ("RKC_TRUMP", format!("{:?}", s.RKC_TRUMP)),
        ("KING_ASK_STEPS", format!("{:?}", s.KING_ASK_STEPS)),
        ("QUEEN_ASK_ANSWER", format!("{:?}", s.QUEEN_ASK_ANSWER)),
        ("RKC_VOID_ANSWER", format!("{:?}", s.RKC_VOID_ANSWER)),
        ("RKC_ASKER_PLACES", format!("{:?}", s.RKC_ASKER_PLACES)),
        ("CUE_RANK_FIX", format!("{:?}", s.CUE_RANK_FIX)),
        ("C2_CONT_SECOND", format!("{:?}", s.C2_CONT_SECOND)),
        ("CUE_TRY_FIX", format!("{:?}", s.CUE_TRY_FIX)),
        ("LAW_TIGHT", format!("{:?}", s.LAW_TIGHT)),
        ("LAW_OVC_RAISE", format!("{:?}", s.LAW_OVC_RAISE)),
        ("LATE_TOX", format!("{:?}", s.LATE_TOX)),
        ("LAW_NO_SAVE_OVER_3NT", format!("{:?}", s.LAW_NO_SAVE_OVER_3NT)),
        ("STRONG_TWOS", format!("{:?}", s.STRONG_TWOS)),
        ("ACOL_S2_LIMITS", format!("{:?}", s.ACOL_S2_LIMITS)),
        ("ACOL_1NT_RANGE", format!("{:?}", s.ACOL_1NT_RANGE)),
        ("ACOL_LONG_MINOR", format!("{:?}", s.ACOL_LONG_MINOR)),
        ("ACOL_4441", format!("{:?}", s.ACOL_4441)),
        ("S2_SPLINTER", format!("{:?}", s.S2_SPLINTER)),
        ("S2_3NT_FLAT", format!("{:?}", s.S2_3NT_FLAT)),
        ("S2_NO_NET", format!("{:?}", s.S2_NO_NET)),
        ("ACOL_IJO", format!("{:?}", s.ACOL_IJO)),
        ("S2_OVERCALLS", format!("{:?}", s.S2_OVERCALLS)),
        ("S2_RESPONSES", format!("{:?}", s.S2_RESPONSES)),
        ("TWO_SUITER_GATE", format!("{:?}", s.TWO_SUITER_GATE)),
        ("WEAK_NT_DOUBLE", format!("{:?}", s.WEAK_NT_DOUBLE)),
        ("ACOL_ADVANCES", format!("{:?}", s.ACOL_ADVANCES)),
        ("NTX_ONCE", format!("{:?}", s.NTX_ONCE)),
        ("NAT_1NT_COMP", format!("{:?}", s.NAT_1NT_COMP)),
        ("NAT_NT_ANSWERS", format!("{:?}", s.NAT_NT_ANSWERS)),
        ("BENJAMIN", format!("{:?}", s.BENJAMIN)),
        ("NT_AFTER_2C", format!("{:?}", s.NT_AFTER_2C)),
        ("NT_AFTER_1C", format!("{:?}", s.NT_AFTER_1C)),
        ("NT2_AFTER_1C", format!("{:?}", s.NT2_AFTER_1C)),
        ("KOKISH_2NT_VIEW", format!("{:?}", s.KOKISH_2NT_VIEW)),
        ("SLAM_SYS_FLOOR", format!("{:?}", s.SLAM_SYS_FLOOR)),
        ("SLAM_LEARNED", format!("{:?}", s.SLAM_LEARNED)),
        ("PM_FLOOR", format!("{:?}", s.PM_FLOOR)),
        ("PM_GAME", format!("{:?}", s.PM_GAME)),
        ("SLAM_CONTESTED", format!("{:?}", s.SLAM_CONTESTED)),
        ("SLAM_IMPLIED", format!("{:?}", s.SLAM_IMPLIED)),
        ("SLAM_IMPLIED_L2", format!("{:?}", s.SLAM_IMPLIED_L2)),
        ("SLAM_IMPLIED_MIN", format!("{:?}", s.SLAM_IMPLIED_MIN)),
        ("SLAM_FIT_MIN", format!("{:?}", s.SLAM_FIT_MIN)),
        ("SLAM_SELF_MIN", format!("{:?}", s.SLAM_SELF_MIN)),
        ("SLAM_NT_MIN", format!("{:?}", s.SLAM_NT_MIN)),
        ("SLAM_NT6_MIN", format!("{:?}", s.SLAM_NT6_MIN)),
        ("SLAM_TRY_HCP", format!("{:?}", s.SLAM_TRY_HCP)),
        ("SLAM_FIT_L2", format!("{:?}", s.SLAM_FIT_L2)),
        ("SLAM_STRONG_RESP", format!("{:?}", s.SLAM_STRONG_RESP)),
        ("SLAM_PREC_1C", format!("{:?}", s.SLAM_PREC_1C)),
        ("SLAM_RKC_LEARNED", format!("{:?}", s.SLAM_RKC_LEARNED)),
        ("LEGALIZE_STRICT", format!("{:?}", s.LEGALIZE_STRICT)),
        ("LIGHT_OPEN", format!("{:?}", s.LIGHT_OPEN)),
        ("CALLSPEC_OPEN", format!("{:?}", s.CALLSPEC_OPEN)),
        ("MAJOR_1C1D", format!("{:?}", s.MAJOR_1C1D)),
        ("RAISE_1C1M", format!("{:?}", s.RAISE_1C1M)),
        ("CUE_AGREED_STRICT", format!("{:?}", s.CUE_AGREED_STRICT)),
        ("NT_1C1D2N", format!("{:?}", s.NT_1C1D2N)),
        ("PREC_2NT_FLOOR", format!("{:?}", s.PREC_2NT_FLOOR)),
        ("PREC_2NT_OPEN", format!("{:?}", s.PREC_2NT_OPEN)),
        ("PREC_NT_LEN", format!("{:?}", s.PREC_NT_LEN)),
        ("PREC_OPEN_SHAPE", format!("{:?}", s.PREC_OPEN_SHAPE)),
        ("RKC_CUE_GATE", format!("{:?}", s.RKC_CUE_GATE)),
        ("KING_GRAND_STRICT", format!("{:?}", s.KING_GRAND_STRICT)),
        ("NEG_X_STRICT", format!("{:?}", s.NEG_X_STRICT)),
        ("SAVE_NO_SLAM", format!("{:?}", s.SAVE_NO_SLAM)),
        ("X_4NT_MINOR", format!("{:?}", s.X_4NT_MINOR)),
        ("WEAK2_X_NT", format!("{:?}", s.WEAK2_X_NT)),
        ("REOPEN_SHORT", format!("{:?}", s.REOPEN_SHORT)),
        ("REOPEN_RAISE3", format!("{:?}", s.REOPEN_RAISE3)),
        ("P1C_RAISE_SLAM", format!("{:?}", s.P1C_RAISE_SLAM)),
        ("X1NT_PEN", format!("{:?}", s.X1NT_PEN)),
        ("TOX_ADV_LONG", format!("{:?}", s.TOX_ADV_LONG)),
        ("S1C_CUE_NET", format!("{:?}", s.S1C_CUE_NET)),
        ("PREEMPT_RAISE", format!("{:?}", s.PREEMPT_RAISE)),
        ("PREC_LIMITED_PASS", format!("{:?}", s.PREC_LIMITED_PASS)),
        ("NT_OPENER_X", format!("{:?}", s.NT_OPENER_X)),
        ("WEAK2_NEW_FORCING", format!("{:?}", s.WEAK2_NEW_FORCING)),
        ("OVC1NT_8", format!("{:?}", s.OVC1NT_8)),
        ("CUE_CONT_ANY", format!("{:?}", s.CUE_CONT_ANY)),
        ("ABANDON_GATES", format!("{:?}", s.ABANDON_GATES)),
        ("REBID_2NT_ANS", format!("{:?}", s.REBID_2NT_ANS)),
        ("S1C_FORCE_COMP", format!("{:?}", s.S1C_FORCE_COMP)),
        ("ABANDON_NOJUMP", format!("{:?}", s.ABANDON_NOJUMP)),
        ("OVC_X_ANSWER", format!("{:?}", s.OVC_X_ANSWER)),
        ("RAISE_TRY_LTC", format!("{:?}", s.RAISE_TRY_LTC)),
        ("LIMIT_ACCEPT_LTC", format!("{:?}", s.LIMIT_ACCEPT_LTC)),
        ("LIMIT_ACCEPT_7", format!("{:?}", s.LIMIT_ACCEPT_7)),
        ("LIMIT_RKC_4L", format!("{:?}", s.LIMIT_RKC_4L)),
        ("JACOBY_RKC", format!("{:?}", s.JACOBY_RKC)),
        ("NT_SLAM_NET", format!("{:?}", s.NT_SLAM_NET)),
        ("NT_SLAM_MIN", format!("{:?}", s.NT_SLAM_MIN)),
        ("SUIT_SLAM_NET", format!("{:?}", s.SUIT_SLAM_NET)),
        ("SUIT_SLAM_MIN", format!("{:?}", s.SUIT_SLAM_MIN)),
        ("NT_FIT_4M", format!("{:?}", s.NT_FIT_4M)),
        ("ADV_SAVE_5M", format!("{:?}", s.ADV_SAVE_5M)),
        ("LAW_NO_4", format!("{:?}", s.LAW_NO_4)),
        ("UCB_LEVEL_FIX", format!("{:?}", s.UCB_LEVEL_FIX)),
        ("ADV_JUMP_RAISE", format!("{:?}", s.ADV_JUMP_RAISE)),
        ("JUMPRAISE_GATE", format!("{:?}", s.JUMPRAISE_GATE)),
        ("P1C1D_CONT", format!("{:?}", s.P1C1D_CONT)),
        ("P1C1D_NT_READ", format!("{:?}", s.P1C1D_NT_READ)),
        ("P1C1D_1S_NT", format!("{:?}", s.P1C1D_1S_NT)),
        ("TRANSFER_ONCE", format!("{:?}", s.TRANSFER_ONCE)),
        ("W2_RESP", format!("{:?}", s.W2_RESP)),
        ("OPENER_21_REBID", format!("{:?}", s.OPENER_21_REBID)),
        ("W2_ASK_BAL", format!("{:?}", s.W2_ASK_BAL)),
        ("W2_ASK_BAL3", format!("{:?}", s.W2_ASK_BAL3)),
        ("W2_BAL_4M", format!("{:?}", s.W2_BAL_4M)),
        ("W2_ASK_GAME", format!("{:?}", s.W2_ASK_GAME)),
        ("W2_RAISE4_COMP", format!("{:?}", s.W2_RAISE4_COMP)),
        ("W2_SEVEN_4M", format!("{:?}", s.W2_SEVEN_4M)),
        ("W2_ASK_SHAPE", format!("{:?}", s.W2_ASK_SHAPE)),
        ("M_3NT_1516", format!("{:?}", s.M_3NT_1516)),
        ("ADV_JR_OVER_BID", format!("{:?}", s.ADV_JR_OVER_BID)),
        ("ADV_RAISE_STALE", format!("{:?}", s.ADV_RAISE_STALE)),
        ("XFER_PASSED", format!("{:?}", s.XFER_PASSED)),
        ("FALSE_PREF", format!("{:?}", s.FALSE_PREF)),
        ("OVC_RAISE_GATE", format!("{:?}", s.OVC_RAISE_GATE)),
        ("REVERSE_STRICT", format!("{:?}", s.REVERSE_STRICT)),
        ("REV_MY_PASS", format!("{:?}", s.REV_MY_PASS)),
        ("RKC_QUEEN_ASK", format!("{:?}", s.RKC_QUEEN_ASK)),
        ("COMPETE_WEAK6", format!("{:?}", s.COMPETE_WEAK6)),
        ("OPENER_4M", format!("{:?}", s.OPENER_4M)),
        ("P1D_LIGHT", format!("{:?}", s.P1D_LIGHT)),
        ("LEGALIZE_2ND", format!("{:?}", s.LEGALIZE_2ND)),
        ("WEAK2_X_SHAPE", format!("{:?}", s.WEAK2_X_SHAPE)),
        ("X_SLAM_VOID", format!("{:?}", s.X_SLAM_VOID)),
        ("FLAT_NO_STAYMAN", format!("{:?}", s.FLAT_NO_STAYMAN)),
        ("NEGX_SUPPORT_FIRST", format!("{:?}", s.NEGX_SUPPORT_FIRST)),
        ("NEW3_NT", format!("{:?}", s.NEW3_NT)),
        ("STAYMAN_3NT_S", format!("{:?}", s.STAYMAN_3NT_S)),
        ("WEAK2_COMPETE4", format!("{:?}", s.WEAK2_COMPETE4)),
        ("LEGALIZE_MORE", format!("{:?}", s.LEGALIZE_MORE)),
        ("X_LONG_MAJOR", format!("{:?}", s.X_LONG_MAJOR)),
        ("LEGALIZE_3RD", format!("{:?}", s.LEGALIZE_3RD)),
        ("OVC_RAISE4", format!("{:?}", s.OVC_RAISE4)),
        ("PREEMPT_ONCE", format!("{:?}", s.PREEMPT_ONCE)),
        ("PULL_LOWX", format!("{:?}", s.PULL_LOWX)),
        ("NT_OVC_16", format!("{:?}", s.NT_OVC_16)),
        ("NT_OVC_16_READ", format!("{:?}", s.NT_OVC_16_READ)),
        ("X_TWICE", format!("{:?}", s.X_TWICE)),
        ("LEB_DIRECT", format!("{:?}", s.LEB_DIRECT)),
        ("SUPERACC_8", format!("{:?}", s.SUPERACC_8)),
        ("CUE_NOT_AGREED", format!("{:?}", s.CUE_NOT_AGREED)),
        ("P2NT_LIMIT", format!("{:?}", s.P2NT_LIMIT)),
        ("SUPPORT_X_FIRST", format!("{:?}", s.SUPPORT_X_FIRST)),
        ("P1C_BOTH_OPPS", format!("{:?}", s.P1C_BOTH_OPPS)),
        ("OVC_OVER_XFER", format!("{:?}", s.OVC_OVER_XFER)),
        ("XFER_MINOR_3M", format!("{:?}", s.XFER_MINOR_3M)),
        ("RESP_LONG_M", format!("{:?}", s.RESP_LONG_M)),
        ("ACCEPT_3M_INV", format!("{:?}", s.ACCEPT_3M_INV)),
        ("OVC_RAISE4_4T", format!("{:?}", s.OVC_RAISE4_4T)),
        ("PREEMPT_NO_REBID", format!("{:?}", s.PREEMPT_NO_REBID)),
        ("RAISE_TRY_2NT", format!("{:?}", s.RAISE_TRY_2NT)),
        ("WJO_SHAPE", format!("{:?}", s.WJO_SHAPE)),
        ("FSF_OPENER", format!("{:?}", s.FSF_OPENER)),
        ("CHECKBACK_2NT", format!("{:?}", s.CHECKBACK_2NT)),
        ("D1_NT_REBID", format!("{:?}", s.D1_NT_REBID)),
        ("RB_MINOR_2NT", format!("{:?}", s.RB_MINOR_2NT)),
        ("PASSED_2NT_RAISE", format!("{:?}", s.PASSED_2NT_RAISE)),
        ("P1C_1H_STAYMAN", format!("{:?}", s.P1C_1H_STAYMAN)),
        ("P1C_1H_FLAT", format!("{:?}", s.P1C_1H_FLAT)),
        ("P1C_2D_2H", format!("{:?}", s.P1C_2D_2H)),
        ("P1C_2D_2H_READ", format!("{:?}", s.P1C_2D_2H_READ)),
        ("W2_RAISE_FLAT", format!("{:?}", s.W2_RAISE_FLAT)),
        ("JR_CUE", format!("{:?}", s.JR_CUE)),
        ("ML_BACK_MAJOR", format!("{:?}", s.ML_BACK_MAJOR)),
        ("WEAK_ESCAPE_1NT", format!("{:?}", s.WEAK_ESCAPE_1NT)),
        ("MINOR_3NT_STOP", format!("{:?}", s.MINOR_3NT_STOP)),
        ("TEXAS_LOW", format!("{:?}", s.TEXAS_LOW)),
        ("XDBL_MAJOR", format!("{:?}", s.XDBL_MAJOR)),
        ("STAYMAN_MINOR", format!("{:?}", s.STAYMAN_MINOR)),
        ("NEGX_THEIR_MAJOR", format!("{:?}", s.NEGX_THEIR_MAJOR)),
        ("NEGX_1S_HEARTS", format!("{:?}", s.NEGX_1S_HEARTS)),
        ("W2D_NO_4D", format!("{:?}", s.W2D_NO_4D)),
        ("OPENER_F1NT", format!("{:?}", s.OPENER_F1NT)),
        ("P_NT_DEF", format!("{:?}", s.P_NT_DEF)),
        ("RESP_55_SPADES", format!("{:?}", s.RESP_55_SPADES)),
        ("OVC1_SIX", format!("{:?}", s.OVC1_SIX)),
        ("OVC_SIX9", format!("{:?}", s.OVC_SIX9)),
        ("ADV_COMPETE", format!("{:?}", s.ADV_COMPETE)),
        ("ML_2D_DOUBLED", format!("{:?}", s.ML_2D_DOUBLED)),
        ("P1C_1H_MINOR", format!("{:?}", s.P1C_1H_MINOR)),
        ("P1C_WEAK_MINOR_BAL", format!("{:?}", s.P1C_WEAK_MINOR_BAL)),
        ("DRURY", format!("{:?}", s.DRURY)),
        ("DRURY_11", format!("{:?}", s.DRURY_11)),
        ("FREE_SUPPORT_NEW", format!("{:?}", s.FREE_SUPPORT_NEW)),
        ("OVC_EXTRAS_GAME", format!("{:?}", s.OVC_EXTRAS_GAME)),
        ("OVC_EXTRAS_PASS", format!("{:?}", s.OVC_EXTRAS_PASS)),
        ("LIMITED_PASS_21", format!("{:?}", s.LIMITED_PASS_21)),
        ("OVC_RHO_BID_PASS", format!("{:?}", s.OVC_RHO_BID_PASS)),
        ("LEGALIZE_4_LONG", format!("{:?}", s.LEGALIZE_4_LONG)),
        ("PREC_OPEN_11_5332", format!("{:?}", s.PREC_OPEN_11_5332)),
        ("SWITCH_1C_X", format!("{:?}", s.SWITCH_1C_X)),
        ("M1H_1S", format!("{:?}", s.M1H_1S)),
        ("SANDWICH_2S6", format!("{:?}", s.SANDWICH_2S6)),
        ("ML_ADVANCER_FIX", format!("{:?}", s.ML_ADVANCER_FIX)),
        ("OVR1NT_RUN6", format!("{:?}", s.OVR1NT_RUN6)),
        ("CUE_RAISE", format!("{:?}", s.CUE_RAISE)),
        ("BERGEN_LIMITS", format!("{:?}", s.BERGEN_LIMITS)),
        ("NFB_NOT_FORCING", format!("{:?}", s.NFB_NOT_FORCING)),
        ("M_OVR1NT_PASS", format!("{:?}", s.M_OVR1NT_PASS)),
        ("FORCED_CUE", format!("{:?}", s.FORCED_CUE)),
        ("PREC_NT_5M_7", format!("{:?}", s.PREC_NT_5M_7)),
        ("RESP_1D_1NT11", format!("{:?}", s.RESP_1D_1NT11)),
        ("CUE_NO_PASS", format!("{:?}", s.CUE_NO_PASS)),
        ("NEGX_RAISE_COMP", format!("{:?}", s.NEGX_RAISE_COMP)),
        ("CUE_RAISE3", format!("{:?}", s.CUE_RAISE3)),
        ("P1D_MINORS_3C", format!("{:?}", s.P1D_MINORS_3C)),
        ("P1D_1H_1S", format!("{:?}", s.P1D_1H_1S)),
        ("P_2NT_LIMIT_ANS", format!("{:?}", s.P_2NT_LIMIT_ANS)),
        ("RESP_1S_3H", format!("{:?}", s.RESP_1S_3H)),
        ("GAME_1M1N2M", format!("{:?}", s.GAME_1M1N2M)),
        ("W2_SINGLETON_PASS", format!("{:?}", s.W2_SINGLETON_PASS)),
        ("OVC_JUMP_4T", format!("{:?}", s.OVC_JUMP_4T)),
        ("S1C_RAISE3", format!("{:?}", s.S1C_RAISE3)),
        ("X_54_MAJOR", format!("{:?}", s.X_54_MAJOR)),
        ("LEGALIZE_1NT_OVC", format!("{:?}", s.LEGALIZE_1NT_OVC)),
        ("OVC_REBID_SILENT", format!("{:?}", s.OVC_REBID_SILENT)),
        ("S2C_REBID_MINOR", format!("{:?}", s.S2C_REBID_MINOR)),
        ("UCB_DECLINE_CHEAP", format!("{:?}", s.UCB_DECLINE_CHEAP)),
        ("P2C_ASK11", format!("{:?}", s.P2C_ASK11)),
        ("RESP_1NT_MISFIT", format!("{:?}", s.RESP_1NT_MISFIT)),
        ("S1C_CLUBS6", format!("{:?}", s.S1C_CLUBS6)),
        ("P_W2_RAISE4", format!("{:?}", s.P_W2_RAISE4)),
        ("COMP_SHOW_MAJOR", format!("{:?}", s.COMP_SHOW_MAJOR)),
        ("CUE_ANSWER_SHAPE", format!("{:?}", s.CUE_ANSWER_SHAPE)),
        ("X_PASS_6", format!("{:?}", s.X_PASS_6)),
        ("OPEN_4NT_ANS", format!("{:?}", s.OPEN_4NT_ANS)),
        ("OPENER_PASS_REBID", format!("{:?}", s.OPENER_PASS_REBID)),
        ("LEGALIZE_SAME", format!("{:?}", s.LEGALIZE_SAME)),
        ("PRE_OVC_11", format!("{:?}", s.PRE_OVC_11)),
        ("RAISE_FREE_MAJOR", format!("{:?}", s.RAISE_FREE_MAJOR)),
        ("NEGX_SUPPORT_21", format!("{:?}", s.NEGX_SUPPORT_21)),
        ("CUE_REPLY_ORDER", format!("{:?}", s.CUE_REPLY_ORDER)),
        ("FREE_BID_2NT", format!("{:?}", s.FREE_BID_2NT)),
        ("JR_ONE_LEVEL", format!("{:?}", s.JR_ONE_LEVEL)),
        ("LEGALIZE_GF_RAISE", format!("{:?}", s.LEGALIZE_GF_RAISE)),
        ("LEGALIZE_2C_REBID", format!("{:?}", s.LEGALIZE_2C_REBID)),
        ("NT_REVERSE", format!("{:?}", s.NT_REVERSE)),
        ("D2C_MAJOR", format!("{:?}", s.D2C_MAJOR)),
        ("OPENER_21_GF", format!("{:?}", s.OPENER_21_GF)),
        ("NEGX_SUPPORT_P", format!("{:?}", s.NEGX_SUPPORT_P)),
        ("FREE_2H_21", format!("{:?}", s.FREE_2H_21)),
        ("LEGALIZE_NT_ADV_ONLY", format!("{:?}", s.LEGALIZE_NT_ADV_ONLY)),
        ("SANDWICH_1LEVEL", format!("{:?}", s.SANDWICH_1LEVEL)),
        ("OPENER_RAISE_6M", format!("{:?}", s.OPENER_RAISE_6M)),
        ("OPENER_JUMP_SINGLETON", format!("{:?}", s.OPENER_JUMP_SINGLETON)),
        ("OPENER_RAISE_LTC", format!("{:?}", s.OPENER_RAISE_LTC)),
        ("KOKISH_2425", format!("{:?}", s.KOKISH_2425)),
        ("P1D_2D_RELAY", format!("{:?}", s.P1D_2D_RELAY)),
        ("P1D_2H_MAJORS", format!("{:?}", s.P1D_2H_MAJORS)),
        ("P_NT_DEF5", format!("{:?}", s.P_NT_DEF5)),
        ("NT_REBID_ACCEPT", format!("{:?}", s.NT_REBID_ACCEPT)),
        ("COMPETE_GAME", format!("{:?}", s.COMPETE_GAME)),
        ("COMPETE_GAME7", format!("{:?}", s.COMPETE_GAME7)),
        ("COMPETE_RAISE_PASS", format!("{:?}", s.COMPETE_RAISE_PASS)),
        ("NT_RESP_NEGX", format!("{:?}", s.NT_RESP_NEGX)),
        ("PREC_NT_5M_Q", format!("{:?}", s.PREC_NT_5M_Q)),
        ("INVITE_1M1N2M", format!("{:?}", s.INVITE_1M1N2M)),
        ("QUANT_NO_GERBER", format!("{:?}", s.QUANT_NO_GERBER)),
        ("TOX_PULL", format!("{:?}", s.TOX_PULL)),
        ("NTX_RUN", format!("{:?}", s.NTX_RUN)),
        ("BALANCE_ACT", format!("{:?}", s.BALANCE_ACT)),
        ("GF_3NT", format!("{:?}", s.GF_3NT)),
        ("SHAPE_ACT", format!("{:?}", s.SHAPE_ACT)),
        ("BIQ_CUE_NO_PASS", format!("{:?}", s.BIQ_CUE_NO_PASS)),
        ("DBL_RESCUE", format!("{:?}", s.DBL_RESCUE)),
        ("GF_MAJOR", format!("{:?}", s.GF_MAJOR)),
        ("PREC_4M_RAISE", format!("{:?}", s.PREC_4M_RAISE)),
        ("PRE_X_MAJORS", format!("{:?}", s.PRE_X_MAJORS)),
        ("SLAM_NT_REBID", format!("{:?}", s.SLAM_NT_REBID)),
        ("CUE_CONT", format!("{:?}", s.CUE_CONT)),
        ("FORCED_NT_FIRST", format!("{:?}", s.FORCED_NT_FIRST)),
        ("OPENER_FALLBACK", format!("{:?}", s.OPENER_FALLBACK)),
        ("CUE_CONT_FIT", format!("{:?}", s.CUE_CONT_FIT)),
        ("CUE_4NT_1C", format!("{:?}", s.CUE_4NT_1C)),
        ("CUE_CONT_RKCT", format!("{:?}", s.CUE_CONT_RKCT)),
        ("FORCING_FIXES", format!("{:?}", s.FORCING_FIXES)),
        ("OPENER_3NT_TO_MAJOR", format!("{:?}", s.OPENER_3NT_TO_MAJOR)),
        ("NT2_XFER_CONT", format!("{:?}", s.NT2_XFER_CONT)),
        ("OPENER_SIGNOFF_PASS", format!("{:?}", s.OPENER_SIGNOFF_PASS)),
        ("BERGEN_OPENER", format!("{:?}", s.BERGEN_OPENER)),
        ("OVC_CUE2", format!("{:?}", s.OVC_CUE2)),
        ("TOX_RAISE_TIGHT", format!("{:?}", s.TOX_RAISE_TIGHT)),
        ("RESPECT_GAME", format!("{:?}", s.RESPECT_GAME)),
        ("LAW_ONCE", format!("{:?}", s.LAW_ONCE)),
        ("NT2_MINORS", format!("{:?}", s.NT2_MINORS)),
        ("NT1_JUMPS", format!("{:?}", s.NT1_JUMPS)),
        ("S1C_FORCING_PASS", format!("{:?}", s.S1C_FORCING_PASS)),
        ("NEGX_3CARD_RAISE", format!("{:?}", s.NEGX_3CARD_RAISE)),
        ("NEGX_X_OUT", format!("{:?}", s.NEGX_X_OUT)),
        ("NEGX_SECOND_X", format!("{:?}", s.NEGX_SECOND_X)),
        ("REOPEN_1NT", format!("{:?}", s.REOPEN_1NT)),
        ("P1C_X_RESP", format!("{:?}", s.P1C_X_RESP)),
        ("P1C_X_RESP2", format!("{:?}", s.P1C_X_RESP2)),
        ("S1C_X_REBID", format!("{:?}", s.S1C_X_REBID)),
        ("STAYMAN_5M", format!("{:?}", s.STAYMAN_5M)),
        ("BAL_1M2M", format!("{:?}", s.BAL_1M2M)),
        ("OVER_PRE_RAISE", format!("{:?}", s.OVER_PRE_RAISE)),
        ("P1S2C_HEARTS", format!("{:?}", s.P1S2C_HEARTS)),
        ("P1C_JUMP_CUE", format!("{:?}", s.P1C_JUMP_CUE)),
        ("P1C_POS_REBIDS", format!("{:?}", s.P1C_POS_REBIDS)),
        ("NT_REBID_JUMP_F", format!("{:?}", s.NT_REBID_JUMP_F)),
        ("S1C_XADV", format!("{:?}", s.S1C_XADV)),
        ("W2_ASK_GAME14", format!("{:?}", s.W2_ASK_GAME14)),
        ("RESP_1D_2D_INV", format!("{:?}", s.RESP_1D_2D_INV)),
        ("NEGX_JUMP_GAME", format!("{:?}", s.NEGX_JUMP_GAME)),
        ("X_1NT_OVC", format!("{:?}", s.X_1NT_OVC)),
        ("XRAISE_4M", format!("{:?}", s.XRAISE_4M)),
        ("M_OVR1NT_RAISE", format!("{:?}", s.M_OVR1NT_RAISE)),
        ("NEGX_3M_CONT", format!("{:?}", s.NEGX_3M_CONT)),
        ("S2C_3NT_26", format!("{:?}", s.S2C_3NT_26)),
        ("NT_COMP_3M_3NT", format!("{:?}", s.NT_COMP_3M_3NT)),
        ("P_LANDY_6GOOD", format!("{:?}", s.P_LANDY_6GOOD)),
        ("REOPEN_SIDE4", format!("{:?}", s.REOPEN_SIDE4)),
        ("XFER_COMP_3M", format!("{:?}", s.XFER_COMP_3M)),
        ("OVC_JUMP_4T_NEW", format!("{:?}", s.OVC_JUMP_4T_NEW)),
        ("P1C_NT_STAYMAN", format!("{:?}", s.P1C_NT_STAYMAN)),
        ("P1C_1M_JUMP4", format!("{:?}", s.P1C_1M_JUMP4)),
        ("WJO_2HON", format!("{:?}", s.WJO_2HON)),
        ("S2_SECOND_NEG3", format!("{:?}", s.S2_SECOND_NEG3)),
        ("OVC_JUMP_4T_NEW21", format!("{:?}", s.OVC_JUMP_4T_NEW21)),
        ("H1S_SP", format!("{:?}", s.H1S_SP)),
        ("NT_COMP_3M_FORCE", format!("{:?}", s.NT_COMP_3M_FORCE)),
        ("ADV_4M_OVER_4M", format!("{:?}", s.ADV_4M_OVER_4M)),
        ("P_2NT_3C_ANS", format!("{:?}", s.P_2NT_3C_ANS)),
        ("P1C_X_PULL", format!("{:?}", s.P1C_X_PULL)),
        ("NEGX_CUE_ANS", format!("{:?}", s.NEGX_CUE_ANS)),
        ("GF_NO_PASS3", format!("{:?}", s.GF_NO_PASS3)),
        ("NP3_RAISE", format!("{:?}", s.NP3_RAISE)),
        ("W2_COMP_RAISE3", format!("{:?}", s.W2_COMP_RAISE3)),
        ("RESP_PRE_SHAPE", format!("{:?}", s.RESP_PRE_SHAPE)),
        ("P1C_REBID6", format!("{:?}", s.P1C_REBID6)),
        ("ADV_4NT_RKC", format!("{:?}", s.ADV_4NT_RKC)),
        ("NT_NO_2ND", format!("{:?}", s.NT_NO_2ND)),
        ("RESP_1NT_5H", format!("{:?}", s.RESP_1NT_5H)),
        ("F1NT_JUMPSHIFT", format!("{:?}", s.F1NT_JUMPSHIFT)),
        ("NEGX_RAISE_X", format!("{:?}", s.NEGX_RAISE_X)),
        ("P1D_JUMP_RAISE", format!("{:?}", s.P1D_JUMP_RAISE)),
        ("NEGX_2L_MIN8", format!("{:?}", s.NEGX_2L_MIN8)),
        ("MINOR_PROBE_ANS", format!("{:?}", s.MINOR_PROBE_ANS)),
        ("PROBE_OWN_SUIT", format!("{:?}", s.PROBE_OWN_SUIT)),
        ("NT_OPENER_X_MINOR", format!("{:?}", s.NT_OPENER_X_MINOR)),
        ("WEAK_2D_ASK_CONT", format!("{:?}", s.WEAK_2D_ASK_CONT)),
        ("MINORS_4NT", format!("{:?}", s.MINORS_4NT)),
        ("MINORS_4NT_LOW", format!("{:?}", s.MINORS_4NT_LOW)),
        ("ADV_5M_VALUES", format!("{:?}", s.ADV_5M_VALUES)),
        ("ADV_5M_3LVL", format!("{:?}", s.ADV_5M_3LVL)),
        ("ADV_6M_VOID", format!("{:?}", s.ADV_6M_VOID)),
        ("KOKISH_21", format!("{:?}", s.KOKISH_21)),
        ("KOKISH_21B", format!("{:?}", s.KOKISH_21B)),
        ("P2D_ANSWERS", format!("{:?}", s.P2D_ANSWERS)),
        ("GHESTEM_NO_3C", format!("{:?}", s.GHESTEM_NO_3C)),
        ("KOKISH_21C", format!("{:?}", s.KOKISH_21C)),
        ("W2D_OVC_LIGHT", format!("{:?}", s.W2D_OVC_LIGHT)),
        ("W2_OVC_2S", format!("{:?}", s.W2_OVC_2S)),
        ("SMOLEN_2D", format!("{:?}", s.SMOLEN_2D)),
        ("QUANT_POS_RANGE", format!("{:?}", s.QUANT_POS_RANGE)),
        ("LEAP_MICH_MAJORS", format!("{:?}", s.LEAP_MICH_MAJORS)),
        ("W2_NEW6", format!("{:?}", s.W2_NEW6)),
        ("S1C_CUE_NET_LONG", format!("{:?}", s.S1C_CUE_NET_LONG)),
        ("REOPEN_X_PASS4", format!("{:?}", s.REOPEN_X_PASS4)),
        ("S2C_POSITIVE", format!("{:?}", s.S2C_POSITIVE)),
        ("PRE3M_MAJOR", format!("{:?}", s.PRE3M_MAJOR)),
        ("NEGX_THEIR_NT", format!("{:?}", s.NEGX_THEIR_NT)),
        ("W2_OVC_GAME7", format!("{:?}", s.W2_OVC_GAME7)),
        ("ADV_5M_2T", format!("{:?}", s.ADV_5M_2T)),
        ("P1C_INT_1NT", format!("{:?}", s.P1C_INT_1NT)),
        ("OVC_4M_ON", format!("{:?}", s.OVC_4M_ON)),
        ("ADV_CUE_CONT", format!("{:?}", s.ADV_CUE_CONT)),
        ("P2C_ASK_MAJ", format!("{:?}", s.P2C_ASK_MAJ)),
        ("P2D_GAME_LONG", format!("{:?}", s.P2D_GAME_LONG)),
        ("DOUBLE_SLAM_SAVE", format!("{:?}", s.DOUBLE_SLAM_SAVE)),
        ("F1NT_MAJOR", format!("{:?}", s.F1NT_MAJOR)),
        ("MINOR_PROBE", format!("{:?}", s.MINOR_PROBE)),
        ("MINOR_PROBE_RAISE", format!("{:?}", s.MINOR_PROBE_RAISE)),
        ("M3_REBID_MAJ", format!("{:?}", s.M3_REBID_MAJ)),
        ("STRONG_2C_ASK", format!("{:?}", s.STRONG_2C_ASK)),
        ("STRONG_2C_ASK_WEAK_RAISE", format!("{:?}", s.STRONG_2C_ASK_WEAK_RAISE)),
        ("STRONG_2C_ASK_CONTESTED", format!("{:?}", s.STRONG_2C_ASK_CONTESTED)),
        ("STRONG_2C_LONG_MINOR", format!("{:?}", s.STRONG_2C_LONG_MINOR)),
        ("STRONG_2C_LATER_FIT", format!("{:?}", s.STRONG_2C_LATER_FIT)),
        ("STRONG_2C_NT_SIGNOFF", format!("{:?}", s.STRONG_2C_NT_SIGNOFF)),
        ("P1C1D_STAYMAN_3S", format!("{:?}", s.P1C1D_STAYMAN_3S)),
        ("P2C_2NT_3D", format!("{:?}", s.P2C_2NT_3D)),
        ("P2C_2S_2NT_3D", format!("{:?}", s.P2C_2S_2NT_3D)),
        ("ANSWER_OPENER_DBL", format!("{:?}", s.ANSWER_OPENER_DBL)),
        ("SWITCH_1C", format!("{:?}", s.SWITCH_1C)),
        ("REBID_1C1H", format!("{:?}", s.REBID_1C1H)),
        ("GNET", format!("{:?}", s.GNET)),
        ("GNET_MAJOR", format!("{:?}", s.GNET_MAJOR)),
        ("GNET_NT", format!("{:?}", s.GNET_NT)),
        ("GNET_MINOR", format!("{:?}", s.GNET_MINOR)),
        ("GNET_21_PLUS", format!("{:?}", s.GNET_21_PLUS)),
        ("SAVE_RULE", format!("{:?}", s.SAVE_RULE)),
        ("DOUBLE_SAVE", format!("{:?}", s.DOUBLE_SAVE)),
        ("DBL_SAVE_PRE", format!("{:?}", s.DBL_SAVE_PRE)),
        ("DBL_SAVE_OURS", format!("{:?}", s.DBL_SAVE_OURS)),
        ("PREEMPT_RESP", format!("{:?}", s.PREEMPT_RESP)),
        ("STAYMAN_3S_CUE", format!("{:?}", s.STAYMAN_3S_CUE)),
        ("RESP_6M_GAME", format!("{:?}", s.RESP_6M_GAME)),
        ("NT_TOP_INV_GAME", format!("{:?}", s.NT_TOP_INV_GAME)),
        ("JUMP_PREF_CTRL", format!("{:?}", s.JUMP_PREF_CTRL)),
        ("F1NT_MINOR4", format!("{:?}", s.F1NT_MINOR4)),
        ("TEXAS_MINOR8", format!("{:?}", s.TEXAS_MINOR8)),
        ("RAISE18_MINOR", format!("{:?}", s.RAISE18_MINOR)),
        ("NT1_6M_JUMP", format!("{:?}", s.NT1_6M_JUMP)),
        ("F1NT_OWN6", format!("{:?}", s.F1NT_OWN6)),
        ("RB_RAISE4", format!("{:?}", s.RB_RAISE4)),
        ("INV10_PASS", format!("{:?}", s.INV10_PASS)),
        ("XFER_2NT_OPEN", format!("{:?}", s.XFER_2NT_OPEN)),
        ("XFER_2NT_RESP", format!("{:?}", s.XFER_2NT_RESP)),
        ("XFER_SUPERACC", format!("{:?}", s.XFER_SUPERACC)),
        ("NT2_FLAT", format!("{:?}", s.NT2_FLAT)),
        ("STAYMAN_2NT_GAME", format!("{:?}", s.STAYMAN_2NT_GAME)),
        ("STAYMAN_2NT_FIT4", format!("{:?}", s.STAYMAN_2NT_FIT4)),
        ("STAYMAN_2C_FIT_LOW", format!("{:?}", s.STAYMAN_2C_FIT_LOW)),
        ("XFER_4C_4M", format!("{:?}", s.XFER_4C_4M)),
        ("JACOBY_3M_OPENER", format!("{:?}", s.JACOBY_3M_OPENER)),
        ("JACOBY_3M_RESP", format!("{:?}", s.JACOBY_3M_RESP)),
        ("MINOR_3M_READ", format!("{:?}", s.MINOR_3M_READ)),
        ("MINOR_3M_CALL", format!("{:?}", s.MINOR_3M_CALL)),
        ("RESP2_1C", format!("{:?}", s.RESP2_1C)),
        ("NT_REBID_4M", format!("{:?}", s.NT_REBID_4M)),
        ("STRONG1C_DEF", format!("{:?}", s.STRONG1C_DEF)),
        ("ADV_2NT_W2", format!("{:?}", s.ADV_2NT_W2)),
        ("ADV_2NT_2C", format!("{:?}", s.ADV_2NT_2C)),
        ("W2_NO_RELAY", format!("{:?}", s.W2_NO_RELAY)),
    ]
}

pub fn set_field(s: &mut NbSwitches, name: &str, v: &SwVal) -> Result<(), String> {
    match name {
        "WEAK_TWO_SUIT" => s.WEAK_TWO_SUIT = v.b("WEAK_TWO_SUIT")?,
        "PRE3M_HONOURS" => s.PRE3M_HONOURS = v.b("PRE3M_HONOURS")?,
        "SHORT_HONOUR_OPEN" => s.SHORT_HONOUR_OPEN = v.b("SHORT_HONOUR_OPEN")?,
        "RKC_TRUMP" => s.RKC_TRUMP = v.b("RKC_TRUMP")?,
        "KING_ASK_STEPS" => s.KING_ASK_STEPS = v.b("KING_ASK_STEPS")?,
        "QUEEN_ASK_ANSWER" => s.QUEEN_ASK_ANSWER = v.b("QUEEN_ASK_ANSWER")?,
        "RKC_VOID_ANSWER" => s.RKC_VOID_ANSWER = v.b("RKC_VOID_ANSWER")?,
        "RKC_ASKER_PLACES" => s.RKC_ASKER_PLACES = v.b("RKC_ASKER_PLACES")?,
        "CUE_RANK_FIX" => s.CUE_RANK_FIX = v.b("CUE_RANK_FIX")?,
        "C2_CONT_SECOND" => s.C2_CONT_SECOND = v.b("C2_CONT_SECOND")?,
        "CUE_TRY_FIX" => s.CUE_TRY_FIX = v.b("CUE_TRY_FIX")?,
        "LAW_TIGHT" => s.LAW_TIGHT = v.b("LAW_TIGHT")?,
        "LAW_OVC_RAISE" => s.LAW_OVC_RAISE = v.b("LAW_OVC_RAISE")?,
        "LATE_TOX" => s.LATE_TOX = v.b("LATE_TOX")?,
        "LAW_NO_SAVE_OVER_3NT" => s.LAW_NO_SAVE_OVER_3NT = v.b("LAW_NO_SAVE_OVER_3NT")?,
        "STRONG_TWOS" => s.STRONG_TWOS = v.b("STRONG_TWOS")?,
        "ACOL_S2_LIMITS" => s.ACOL_S2_LIMITS = v.b("ACOL_S2_LIMITS")?,
        "ACOL_1NT_RANGE" => s.ACOL_1NT_RANGE = v.b("ACOL_1NT_RANGE")?,
        "ACOL_LONG_MINOR" => s.ACOL_LONG_MINOR = v.b("ACOL_LONG_MINOR")?,
        "ACOL_4441" => s.ACOL_4441 = v.b("ACOL_4441")?,
        "S2_SPLINTER" => s.S2_SPLINTER = v.b("S2_SPLINTER")?,
        "S2_3NT_FLAT" => s.S2_3NT_FLAT = v.b("S2_3NT_FLAT")?,
        "S2_NO_NET" => s.S2_NO_NET = v.b("S2_NO_NET")?,
        "ACOL_IJO" => s.ACOL_IJO = v.b("ACOL_IJO")?,
        "S2_OVERCALLS" => s.S2_OVERCALLS = v.b("S2_OVERCALLS")?,
        "S2_RESPONSES" => s.S2_RESPONSES = v.b("S2_RESPONSES")?,
        "TWO_SUITER_GATE" => s.TWO_SUITER_GATE = v.b("TWO_SUITER_GATE")?,
        "WEAK_NT_DOUBLE" => s.WEAK_NT_DOUBLE = v.b("WEAK_NT_DOUBLE")?,
        "ACOL_ADVANCES" => s.ACOL_ADVANCES = v.b("ACOL_ADVANCES")?,
        "NTX_ONCE" => s.NTX_ONCE = v.b("NTX_ONCE")?,
        "NAT_1NT_COMP" => s.NAT_1NT_COMP = v.b("NAT_1NT_COMP")?,
        "NAT_NT_ANSWERS" => s.NAT_NT_ANSWERS = v.b("NAT_NT_ANSWERS")?,
        "BENJAMIN" => s.BENJAMIN = v.b("BENJAMIN")?,
        "NT_AFTER_2C" => s.NT_AFTER_2C = v.b("NT_AFTER_2C")?,
        "NT_AFTER_1C" => s.NT_AFTER_1C = v.b("NT_AFTER_1C")?,
        "NT2_AFTER_1C" => s.NT2_AFTER_1C = v.b("NT2_AFTER_1C")?,
        "KOKISH_2NT_VIEW" => s.KOKISH_2NT_VIEW = v.b("KOKISH_2NT_VIEW")?,
        "SLAM_SYS_FLOOR" => s.SLAM_SYS_FLOOR = v.b("SLAM_SYS_FLOOR")?,
        "SLAM_LEARNED" => s.SLAM_LEARNED = v.s("SLAM_LEARNED")?,
        "PM_FLOOR" => s.PM_FLOOR = v.b("PM_FLOOR")?,
        "PM_GAME" => s.PM_GAME = v.b("PM_GAME")?,
        "SLAM_CONTESTED" => s.SLAM_CONTESTED = v.b("SLAM_CONTESTED")?,
        "SLAM_IMPLIED" => s.SLAM_IMPLIED = v.b("SLAM_IMPLIED")?,
        "SLAM_IMPLIED_L2" => s.SLAM_IMPLIED_L2 = v.b("SLAM_IMPLIED_L2")?,
        "SLAM_IMPLIED_MIN" => s.SLAM_IMPLIED_MIN = v.i("SLAM_IMPLIED_MIN")?,
        "SLAM_FIT_MIN" => s.SLAM_FIT_MIN = v.i("SLAM_FIT_MIN")?,
        "SLAM_SELF_MIN" => s.SLAM_SELF_MIN = v.i("SLAM_SELF_MIN")?,
        "SLAM_NT_MIN" => s.SLAM_NT_MIN = v.i("SLAM_NT_MIN")?,
        "SLAM_NT6_MIN" => s.SLAM_NT6_MIN = v.i("SLAM_NT6_MIN")?,
        "SLAM_TRY_HCP" => s.SLAM_TRY_HCP = v.i("SLAM_TRY_HCP")?,
        "SLAM_FIT_L2" => s.SLAM_FIT_L2 = v.b("SLAM_FIT_L2")?,
        "SLAM_STRONG_RESP" => s.SLAM_STRONG_RESP = v.b("SLAM_STRONG_RESP")?,
        "SLAM_PREC_1C" => s.SLAM_PREC_1C = v.b("SLAM_PREC_1C")?,
        "SLAM_RKC_LEARNED" => s.SLAM_RKC_LEARNED = v.b("SLAM_RKC_LEARNED")?,
        "LEGALIZE_STRICT" => s.LEGALIZE_STRICT = v.b("LEGALIZE_STRICT")?,
        "LIGHT_OPEN" => s.LIGHT_OPEN = v.b("LIGHT_OPEN")?,
        "CALLSPEC_OPEN" => s.CALLSPEC_OPEN = v.b("CALLSPEC_OPEN")?,
        "MAJOR_1C1D" => s.MAJOR_1C1D = v.b("MAJOR_1C1D")?,
        "RAISE_1C1M" => s.RAISE_1C1M = v.b("RAISE_1C1M")?,
        "CUE_AGREED_STRICT" => s.CUE_AGREED_STRICT = v.b("CUE_AGREED_STRICT")?,
        "NT_1C1D2N" => s.NT_1C1D2N = v.b("NT_1C1D2N")?,
        "PREC_2NT_FLOOR" => s.PREC_2NT_FLOOR = v.b("PREC_2NT_FLOOR")?,
        "PREC_2NT_OPEN" => s.PREC_2NT_OPEN = v.b("PREC_2NT_OPEN")?,
        "PREC_NT_LEN" => s.PREC_NT_LEN = v.b("PREC_NT_LEN")?,
        "PREC_OPEN_SHAPE" => s.PREC_OPEN_SHAPE = v.b("PREC_OPEN_SHAPE")?,
        "RKC_CUE_GATE" => s.RKC_CUE_GATE = v.b("RKC_CUE_GATE")?,
        "KING_GRAND_STRICT" => s.KING_GRAND_STRICT = v.b("KING_GRAND_STRICT")?,
        "NEG_X_STRICT" => s.NEG_X_STRICT = v.b("NEG_X_STRICT")?,
        "SAVE_NO_SLAM" => s.SAVE_NO_SLAM = v.b("SAVE_NO_SLAM")?,
        "X_4NT_MINOR" => s.X_4NT_MINOR = v.b("X_4NT_MINOR")?,
        "WEAK2_X_NT" => s.WEAK2_X_NT = v.b("WEAK2_X_NT")?,
        "REOPEN_SHORT" => s.REOPEN_SHORT = v.b("REOPEN_SHORT")?,
        "REOPEN_RAISE3" => s.REOPEN_RAISE3 = v.b("REOPEN_RAISE3")?,
        "P1C_RAISE_SLAM" => s.P1C_RAISE_SLAM = v.b("P1C_RAISE_SLAM")?,
        "X1NT_PEN" => s.X1NT_PEN = v.b("X1NT_PEN")?,
        "TOX_ADV_LONG" => s.TOX_ADV_LONG = v.b("TOX_ADV_LONG")?,
        "S1C_CUE_NET" => s.S1C_CUE_NET = v.b("S1C_CUE_NET")?,
        "PREEMPT_RAISE" => s.PREEMPT_RAISE = v.b("PREEMPT_RAISE")?,
        "PREC_LIMITED_PASS" => s.PREC_LIMITED_PASS = v.b("PREC_LIMITED_PASS")?,
        "NT_OPENER_X" => s.NT_OPENER_X = v.b("NT_OPENER_X")?,
        "WEAK2_NEW_FORCING" => s.WEAK2_NEW_FORCING = v.b("WEAK2_NEW_FORCING")?,
        "OVC1NT_8" => s.OVC1NT_8 = v.b("OVC1NT_8")?,
        "CUE_CONT_ANY" => s.CUE_CONT_ANY = v.b("CUE_CONT_ANY")?,
        "ABANDON_GATES" => s.ABANDON_GATES = v.b("ABANDON_GATES")?,
        "REBID_2NT_ANS" => s.REBID_2NT_ANS = v.b("REBID_2NT_ANS")?,
        "S1C_FORCE_COMP" => s.S1C_FORCE_COMP = v.b("S1C_FORCE_COMP")?,
        "ABANDON_NOJUMP" => s.ABANDON_NOJUMP = v.b("ABANDON_NOJUMP")?,
        "OVC_X_ANSWER" => s.OVC_X_ANSWER = v.b("OVC_X_ANSWER")?,
        "RAISE_TRY_LTC" => s.RAISE_TRY_LTC = v.b("RAISE_TRY_LTC")?,
        "LIMIT_ACCEPT_LTC" => s.LIMIT_ACCEPT_LTC = v.b("LIMIT_ACCEPT_LTC")?,
        "LIMIT_ACCEPT_7" => s.LIMIT_ACCEPT_7 = v.b("LIMIT_ACCEPT_7")?,
        "LIMIT_RKC_4L" => s.LIMIT_RKC_4L = v.b("LIMIT_RKC_4L")?,
        "JACOBY_RKC" => s.JACOBY_RKC = v.b("JACOBY_RKC")?,
        "NT_SLAM_NET" => s.NT_SLAM_NET = v.b("NT_SLAM_NET")?,
        "NT_SLAM_MIN" => s.NT_SLAM_MIN = v.i("NT_SLAM_MIN")?,
        "SUIT_SLAM_NET" => s.SUIT_SLAM_NET = v.b("SUIT_SLAM_NET")?,
        "SUIT_SLAM_MIN" => s.SUIT_SLAM_MIN = v.i("SUIT_SLAM_MIN")?,
        "NT_FIT_4M" => s.NT_FIT_4M = v.b("NT_FIT_4M")?,
        "ADV_SAVE_5M" => s.ADV_SAVE_5M = v.b("ADV_SAVE_5M")?,
        "LAW_NO_4" => s.LAW_NO_4 = v.b("LAW_NO_4")?,
        "UCB_LEVEL_FIX" => s.UCB_LEVEL_FIX = v.b("UCB_LEVEL_FIX")?,
        "ADV_JUMP_RAISE" => s.ADV_JUMP_RAISE = v.b("ADV_JUMP_RAISE")?,
        "JUMPRAISE_GATE" => s.JUMPRAISE_GATE = v.b("JUMPRAISE_GATE")?,
        "P1C1D_CONT" => s.P1C1D_CONT = v.b("P1C1D_CONT")?,
        "P1C1D_NT_READ" => s.P1C1D_NT_READ = v.b("P1C1D_NT_READ")?,
        "P1C1D_1S_NT" => s.P1C1D_1S_NT = v.b("P1C1D_1S_NT")?,
        "TRANSFER_ONCE" => s.TRANSFER_ONCE = v.b("TRANSFER_ONCE")?,
        "W2_RESP" => s.W2_RESP = v.b("W2_RESP")?,
        "OPENER_21_REBID" => s.OPENER_21_REBID = v.b("OPENER_21_REBID")?,
        "W2_ASK_BAL" => s.W2_ASK_BAL = v.b("W2_ASK_BAL")?,
        "W2_ASK_BAL3" => s.W2_ASK_BAL3 = v.b("W2_ASK_BAL3")?,
        "W2_BAL_4M" => s.W2_BAL_4M = v.b("W2_BAL_4M")?,
        "W2_ASK_GAME" => s.W2_ASK_GAME = v.b("W2_ASK_GAME")?,
        "W2_RAISE4_COMP" => s.W2_RAISE4_COMP = v.b("W2_RAISE4_COMP")?,
        "W2_SEVEN_4M" => s.W2_SEVEN_4M = v.b("W2_SEVEN_4M")?,
        "W2_ASK_SHAPE" => s.W2_ASK_SHAPE = v.b("W2_ASK_SHAPE")?,
        "M_3NT_1516" => s.M_3NT_1516 = v.b("M_3NT_1516")?,
        "ADV_JR_OVER_BID" => s.ADV_JR_OVER_BID = v.b("ADV_JR_OVER_BID")?,
        "ADV_RAISE_STALE" => s.ADV_RAISE_STALE = v.b("ADV_RAISE_STALE")?,
        "XFER_PASSED" => s.XFER_PASSED = v.b("XFER_PASSED")?,
        "FALSE_PREF" => s.FALSE_PREF = v.b("FALSE_PREF")?,
        "OVC_RAISE_GATE" => s.OVC_RAISE_GATE = v.b("OVC_RAISE_GATE")?,
        "REVERSE_STRICT" => s.REVERSE_STRICT = v.b("REVERSE_STRICT")?,
        "REV_MY_PASS" => s.REV_MY_PASS = v.b("REV_MY_PASS")?,
        "RKC_QUEEN_ASK" => s.RKC_QUEEN_ASK = v.b("RKC_QUEEN_ASK")?,
        "COMPETE_WEAK6" => s.COMPETE_WEAK6 = v.b("COMPETE_WEAK6")?,
        "OPENER_4M" => s.OPENER_4M = v.b("OPENER_4M")?,
        "P1D_LIGHT" => s.P1D_LIGHT = v.b("P1D_LIGHT")?,
        "LEGALIZE_2ND" => s.LEGALIZE_2ND = v.b("LEGALIZE_2ND")?,
        "WEAK2_X_SHAPE" => s.WEAK2_X_SHAPE = v.b("WEAK2_X_SHAPE")?,
        "X_SLAM_VOID" => s.X_SLAM_VOID = v.b("X_SLAM_VOID")?,
        "FLAT_NO_STAYMAN" => s.FLAT_NO_STAYMAN = v.b("FLAT_NO_STAYMAN")?,
        "NEGX_SUPPORT_FIRST" => s.NEGX_SUPPORT_FIRST = v.b("NEGX_SUPPORT_FIRST")?,
        "NEW3_NT" => s.NEW3_NT = v.b("NEW3_NT")?,
        "STAYMAN_3NT_S" => s.STAYMAN_3NT_S = v.b("STAYMAN_3NT_S")?,
        "WEAK2_COMPETE4" => s.WEAK2_COMPETE4 = v.b("WEAK2_COMPETE4")?,
        "LEGALIZE_MORE" => s.LEGALIZE_MORE = v.b("LEGALIZE_MORE")?,
        "X_LONG_MAJOR" => s.X_LONG_MAJOR = v.b("X_LONG_MAJOR")?,
        "LEGALIZE_3RD" => s.LEGALIZE_3RD = v.b("LEGALIZE_3RD")?,
        "OVC_RAISE4" => s.OVC_RAISE4 = v.b("OVC_RAISE4")?,
        "PREEMPT_ONCE" => s.PREEMPT_ONCE = v.b("PREEMPT_ONCE")?,
        "PULL_LOWX" => s.PULL_LOWX = v.b("PULL_LOWX")?,
        "NT_OVC_16" => s.NT_OVC_16 = v.b("NT_OVC_16")?,
        "NT_OVC_16_READ" => s.NT_OVC_16_READ = v.b("NT_OVC_16_READ")?,
        "X_TWICE" => s.X_TWICE = v.b("X_TWICE")?,
        "LEB_DIRECT" => s.LEB_DIRECT = v.b("LEB_DIRECT")?,
        "SUPERACC_8" => s.SUPERACC_8 = v.b("SUPERACC_8")?,
        "CUE_NOT_AGREED" => s.CUE_NOT_AGREED = v.b("CUE_NOT_AGREED")?,
        "P2NT_LIMIT" => s.P2NT_LIMIT = v.b("P2NT_LIMIT")?,
        "SUPPORT_X_FIRST" => s.SUPPORT_X_FIRST = v.b("SUPPORT_X_FIRST")?,
        "P1C_BOTH_OPPS" => s.P1C_BOTH_OPPS = v.b("P1C_BOTH_OPPS")?,
        "OVC_OVER_XFER" => s.OVC_OVER_XFER = v.b("OVC_OVER_XFER")?,
        "XFER_MINOR_3M" => s.XFER_MINOR_3M = v.b("XFER_MINOR_3M")?,
        "RESP_LONG_M" => s.RESP_LONG_M = v.b("RESP_LONG_M")?,
        "ACCEPT_3M_INV" => s.ACCEPT_3M_INV = v.b("ACCEPT_3M_INV")?,
        "OVC_RAISE4_4T" => s.OVC_RAISE4_4T = v.b("OVC_RAISE4_4T")?,
        "PREEMPT_NO_REBID" => s.PREEMPT_NO_REBID = v.b("PREEMPT_NO_REBID")?,
        "RAISE_TRY_2NT" => s.RAISE_TRY_2NT = v.b("RAISE_TRY_2NT")?,
        "WJO_SHAPE" => s.WJO_SHAPE = v.b("WJO_SHAPE")?,
        "FSF_OPENER" => s.FSF_OPENER = v.b("FSF_OPENER")?,
        "CHECKBACK_2NT" => s.CHECKBACK_2NT = v.b("CHECKBACK_2NT")?,
        "D1_NT_REBID" => s.D1_NT_REBID = v.b("D1_NT_REBID")?,
        "RB_MINOR_2NT" => s.RB_MINOR_2NT = v.b("RB_MINOR_2NT")?,
        "PASSED_2NT_RAISE" => s.PASSED_2NT_RAISE = v.b("PASSED_2NT_RAISE")?,
        "P1C_1H_STAYMAN" => s.P1C_1H_STAYMAN = v.b("P1C_1H_STAYMAN")?,
        "P1C_1H_FLAT" => s.P1C_1H_FLAT = v.b("P1C_1H_FLAT")?,
        "P1C_2D_2H" => s.P1C_2D_2H = v.b("P1C_2D_2H")?,
        "P1C_2D_2H_READ" => s.P1C_2D_2H_READ = v.b("P1C_2D_2H_READ")?,
        "W2_RAISE_FLAT" => s.W2_RAISE_FLAT = v.b("W2_RAISE_FLAT")?,
        "JR_CUE" => s.JR_CUE = v.b("JR_CUE")?,
        "ML_BACK_MAJOR" => s.ML_BACK_MAJOR = v.b("ML_BACK_MAJOR")?,
        "WEAK_ESCAPE_1NT" => s.WEAK_ESCAPE_1NT = v.b("WEAK_ESCAPE_1NT")?,
        "MINOR_3NT_STOP" => s.MINOR_3NT_STOP = v.b("MINOR_3NT_STOP")?,
        "TEXAS_LOW" => s.TEXAS_LOW = v.b("TEXAS_LOW")?,
        "XDBL_MAJOR" => s.XDBL_MAJOR = v.b("XDBL_MAJOR")?,
        "STAYMAN_MINOR" => s.STAYMAN_MINOR = v.b("STAYMAN_MINOR")?,
        "NEGX_THEIR_MAJOR" => s.NEGX_THEIR_MAJOR = v.b("NEGX_THEIR_MAJOR")?,
        "NEGX_1S_HEARTS" => s.NEGX_1S_HEARTS = v.b("NEGX_1S_HEARTS")?,
        "W2D_NO_4D" => s.W2D_NO_4D = v.b("W2D_NO_4D")?,
        "OPENER_F1NT" => s.OPENER_F1NT = v.b("OPENER_F1NT")?,
        "P_NT_DEF" => s.P_NT_DEF = v.b("P_NT_DEF")?,
        "RESP_55_SPADES" => s.RESP_55_SPADES = v.b("RESP_55_SPADES")?,
        "OVC1_SIX" => s.OVC1_SIX = v.b("OVC1_SIX")?,
        "OVC_SIX9" => s.OVC_SIX9 = v.i("OVC_SIX9")?,
        "ADV_COMPETE" => s.ADV_COMPETE = v.i("ADV_COMPETE")?,
        "ML_2D_DOUBLED" => s.ML_2D_DOUBLED = v.b("ML_2D_DOUBLED")?,
        "P1C_1H_MINOR" => s.P1C_1H_MINOR = v.b("P1C_1H_MINOR")?,
        "P1C_WEAK_MINOR_BAL" => s.P1C_WEAK_MINOR_BAL = v.b("P1C_WEAK_MINOR_BAL")?,
        "DRURY" => s.DRURY = v.b("DRURY")?,
        "DRURY_11" => s.DRURY_11 = v.b("DRURY_11")?,
        "FREE_SUPPORT_NEW" => s.FREE_SUPPORT_NEW = v.b("FREE_SUPPORT_NEW")?,
        "OVC_EXTRAS_GAME" => s.OVC_EXTRAS_GAME = v.b("OVC_EXTRAS_GAME")?,
        "OVC_EXTRAS_PASS" => s.OVC_EXTRAS_PASS = v.b("OVC_EXTRAS_PASS")?,
        "LIMITED_PASS_21" => s.LIMITED_PASS_21 = v.b("LIMITED_PASS_21")?,
        "OVC_RHO_BID_PASS" => s.OVC_RHO_BID_PASS = v.b("OVC_RHO_BID_PASS")?,
        "LEGALIZE_4_LONG" => s.LEGALIZE_4_LONG = v.b("LEGALIZE_4_LONG")?,
        "PREC_OPEN_11_5332" => s.PREC_OPEN_11_5332 = v.b("PREC_OPEN_11_5332")?,
        "SWITCH_1C_X" => s.SWITCH_1C_X = v.b("SWITCH_1C_X")?,
        "M1H_1S" => s.M1H_1S = v.b("M1H_1S")?,
        "SANDWICH_2S6" => s.SANDWICH_2S6 = v.b("SANDWICH_2S6")?,
        "ML_ADVANCER_FIX" => s.ML_ADVANCER_FIX = v.b("ML_ADVANCER_FIX")?,
        "OVR1NT_RUN6" => s.OVR1NT_RUN6 = v.b("OVR1NT_RUN6")?,
        "CUE_RAISE" => s.CUE_RAISE = v.b("CUE_RAISE")?,
        "BERGEN_LIMITS" => s.BERGEN_LIMITS = v.b("BERGEN_LIMITS")?,
        "NFB_NOT_FORCING" => s.NFB_NOT_FORCING = v.b("NFB_NOT_FORCING")?,
        "M_OVR1NT_PASS" => s.M_OVR1NT_PASS = v.b("M_OVR1NT_PASS")?,
        "FORCED_CUE" => s.FORCED_CUE = v.b("FORCED_CUE")?,
        "PREC_NT_5M_7" => s.PREC_NT_5M_7 = v.b("PREC_NT_5M_7")?,
        "RESP_1D_1NT11" => s.RESP_1D_1NT11 = v.b("RESP_1D_1NT11")?,
        "CUE_NO_PASS" => s.CUE_NO_PASS = v.b("CUE_NO_PASS")?,
        "NEGX_RAISE_COMP" => s.NEGX_RAISE_COMP = v.b("NEGX_RAISE_COMP")?,
        "CUE_RAISE3" => s.CUE_RAISE3 = v.b("CUE_RAISE3")?,
        "P1D_MINORS_3C" => s.P1D_MINORS_3C = v.b("P1D_MINORS_3C")?,
        "P1D_1H_1S" => s.P1D_1H_1S = v.b("P1D_1H_1S")?,
        "P_2NT_LIMIT_ANS" => s.P_2NT_LIMIT_ANS = v.b("P_2NT_LIMIT_ANS")?,
        "RESP_1S_3H" => s.RESP_1S_3H = v.b("RESP_1S_3H")?,
        "GAME_1M1N2M" => s.GAME_1M1N2M = v.b("GAME_1M1N2M")?,
        "W2_SINGLETON_PASS" => s.W2_SINGLETON_PASS = v.b("W2_SINGLETON_PASS")?,
        "OVC_JUMP_4T" => s.OVC_JUMP_4T = v.b("OVC_JUMP_4T")?,
        "S1C_RAISE3" => s.S1C_RAISE3 = v.b("S1C_RAISE3")?,
        "X_54_MAJOR" => s.X_54_MAJOR = v.b("X_54_MAJOR")?,
        "LEGALIZE_1NT_OVC" => s.LEGALIZE_1NT_OVC = v.b("LEGALIZE_1NT_OVC")?,
        "OVC_REBID_SILENT" => s.OVC_REBID_SILENT = v.b("OVC_REBID_SILENT")?,
        "S2C_REBID_MINOR" => s.S2C_REBID_MINOR = v.b("S2C_REBID_MINOR")?,
        "UCB_DECLINE_CHEAP" => s.UCB_DECLINE_CHEAP = v.b("UCB_DECLINE_CHEAP")?,
        "P2C_ASK11" => s.P2C_ASK11 = v.b("P2C_ASK11")?,
        "RESP_1NT_MISFIT" => s.RESP_1NT_MISFIT = v.b("RESP_1NT_MISFIT")?,
        "S1C_CLUBS6" => s.S1C_CLUBS6 = v.b("S1C_CLUBS6")?,
        "P_W2_RAISE4" => s.P_W2_RAISE4 = v.b("P_W2_RAISE4")?,
        "COMP_SHOW_MAJOR" => s.COMP_SHOW_MAJOR = v.b("COMP_SHOW_MAJOR")?,
        "CUE_ANSWER_SHAPE" => s.CUE_ANSWER_SHAPE = v.b("CUE_ANSWER_SHAPE")?,
        "X_PASS_6" => s.X_PASS_6 = v.b("X_PASS_6")?,
        "OPEN_4NT_ANS" => s.OPEN_4NT_ANS = v.b("OPEN_4NT_ANS")?,
        "OPENER_PASS_REBID" => s.OPENER_PASS_REBID = v.b("OPENER_PASS_REBID")?,
        "LEGALIZE_SAME" => s.LEGALIZE_SAME = v.b("LEGALIZE_SAME")?,
        "PRE_OVC_11" => s.PRE_OVC_11 = v.b("PRE_OVC_11")?,
        "RAISE_FREE_MAJOR" => s.RAISE_FREE_MAJOR = v.b("RAISE_FREE_MAJOR")?,
        "NEGX_SUPPORT_21" => s.NEGX_SUPPORT_21 = v.b("NEGX_SUPPORT_21")?,
        "CUE_REPLY_ORDER" => s.CUE_REPLY_ORDER = v.b("CUE_REPLY_ORDER")?,
        "FREE_BID_2NT" => s.FREE_BID_2NT = v.b("FREE_BID_2NT")?,
        "JR_ONE_LEVEL" => s.JR_ONE_LEVEL = v.b("JR_ONE_LEVEL")?,
        "LEGALIZE_GF_RAISE" => s.LEGALIZE_GF_RAISE = v.b("LEGALIZE_GF_RAISE")?,
        "LEGALIZE_2C_REBID" => s.LEGALIZE_2C_REBID = v.b("LEGALIZE_2C_REBID")?,
        "NT_REVERSE" => s.NT_REVERSE = v.b("NT_REVERSE")?,
        "D2C_MAJOR" => s.D2C_MAJOR = v.b("D2C_MAJOR")?,
        "OPENER_21_GF" => s.OPENER_21_GF = v.b("OPENER_21_GF")?,
        "NEGX_SUPPORT_P" => s.NEGX_SUPPORT_P = v.b("NEGX_SUPPORT_P")?,
        "FREE_2H_21" => s.FREE_2H_21 = v.b("FREE_2H_21")?,
        "LEGALIZE_NT_ADV_ONLY" => s.LEGALIZE_NT_ADV_ONLY = v.b("LEGALIZE_NT_ADV_ONLY")?,
        "SANDWICH_1LEVEL" => s.SANDWICH_1LEVEL = v.b("SANDWICH_1LEVEL")?,
        "OPENER_RAISE_6M" => s.OPENER_RAISE_6M = v.b("OPENER_RAISE_6M")?,
        "OPENER_JUMP_SINGLETON" => s.OPENER_JUMP_SINGLETON = v.b("OPENER_JUMP_SINGLETON")?,
        "OPENER_RAISE_LTC" => s.OPENER_RAISE_LTC = v.b("OPENER_RAISE_LTC")?,
        "KOKISH_2425" => s.KOKISH_2425 = v.b("KOKISH_2425")?,
        "P1D_2D_RELAY" => s.P1D_2D_RELAY = v.b("P1D_2D_RELAY")?,
        "P1D_2H_MAJORS" => s.P1D_2H_MAJORS = v.b("P1D_2H_MAJORS")?,
        "P_NT_DEF5" => s.P_NT_DEF5 = v.b("P_NT_DEF5")?,
        "NT_REBID_ACCEPT" => s.NT_REBID_ACCEPT = v.b("NT_REBID_ACCEPT")?,
        "COMPETE_GAME" => s.COMPETE_GAME = v.b("COMPETE_GAME")?,
        "COMPETE_GAME7" => s.COMPETE_GAME7 = v.b("COMPETE_GAME7")?,
        "COMPETE_RAISE_PASS" => s.COMPETE_RAISE_PASS = v.b("COMPETE_RAISE_PASS")?,
        "NT_RESP_NEGX" => s.NT_RESP_NEGX = v.b("NT_RESP_NEGX")?,
        "PREC_NT_5M_Q" => s.PREC_NT_5M_Q = v.b("PREC_NT_5M_Q")?,
        "INVITE_1M1N2M" => s.INVITE_1M1N2M = v.b("INVITE_1M1N2M")?,
        "QUANT_NO_GERBER" => s.QUANT_NO_GERBER = v.b("QUANT_NO_GERBER")?,
        "TOX_PULL" => s.TOX_PULL = v.b("TOX_PULL")?,
        "NTX_RUN" => s.NTX_RUN = v.b("NTX_RUN")?,
        "BALANCE_ACT" => s.BALANCE_ACT = v.b("BALANCE_ACT")?,
        "GF_3NT" => s.GF_3NT = v.b("GF_3NT")?,
        "SHAPE_ACT" => s.SHAPE_ACT = v.b("SHAPE_ACT")?,
        "BIQ_CUE_NO_PASS" => s.BIQ_CUE_NO_PASS = v.b("BIQ_CUE_NO_PASS")?,
        "DBL_RESCUE" => s.DBL_RESCUE = v.b("DBL_RESCUE")?,
        "GF_MAJOR" => s.GF_MAJOR = v.b("GF_MAJOR")?,
        "PREC_4M_RAISE" => s.PREC_4M_RAISE = v.b("PREC_4M_RAISE")?,
        "PRE_X_MAJORS" => s.PRE_X_MAJORS = v.i("PRE_X_MAJORS")?,
        "SLAM_NT_REBID" => s.SLAM_NT_REBID = v.b("SLAM_NT_REBID")?,
        "CUE_CONT" => s.CUE_CONT = v.b("CUE_CONT")?,
        "FORCED_NT_FIRST" => s.FORCED_NT_FIRST = v.b("FORCED_NT_FIRST")?,
        "OPENER_FALLBACK" => s.OPENER_FALLBACK = v.b("OPENER_FALLBACK")?,
        "CUE_CONT_FIT" => s.CUE_CONT_FIT = v.b("CUE_CONT_FIT")?,
        "CUE_4NT_1C" => s.CUE_4NT_1C = v.b("CUE_4NT_1C")?,
        "CUE_CONT_RKCT" => s.CUE_CONT_RKCT = v.b("CUE_CONT_RKCT")?,
        "FORCING_FIXES" => s.FORCING_FIXES = v.b("FORCING_FIXES")?,
        "OPENER_3NT_TO_MAJOR" => s.OPENER_3NT_TO_MAJOR = v.b("OPENER_3NT_TO_MAJOR")?,
        "NT2_XFER_CONT" => s.NT2_XFER_CONT = v.b("NT2_XFER_CONT")?,
        "OPENER_SIGNOFF_PASS" => s.OPENER_SIGNOFF_PASS = v.b("OPENER_SIGNOFF_PASS")?,
        "BERGEN_OPENER" => s.BERGEN_OPENER = v.b("BERGEN_OPENER")?,
        "OVC_CUE2" => s.OVC_CUE2 = v.b("OVC_CUE2")?,
        "TOX_RAISE_TIGHT" => s.TOX_RAISE_TIGHT = v.b("TOX_RAISE_TIGHT")?,
        "RESPECT_GAME" => s.RESPECT_GAME = v.b("RESPECT_GAME")?,
        "LAW_ONCE" => s.LAW_ONCE = v.b("LAW_ONCE")?,
        "NT2_MINORS" => s.NT2_MINORS = v.b("NT2_MINORS")?,
        "NT1_JUMPS" => s.NT1_JUMPS = v.b("NT1_JUMPS")?,
        "S1C_FORCING_PASS" => s.S1C_FORCING_PASS = v.b("S1C_FORCING_PASS")?,
        "NEGX_3CARD_RAISE" => s.NEGX_3CARD_RAISE = v.b("NEGX_3CARD_RAISE")?,
        "NEGX_X_OUT" => s.NEGX_X_OUT = v.b("NEGX_X_OUT")?,
        "NEGX_SECOND_X" => s.NEGX_SECOND_X = v.b("NEGX_SECOND_X")?,
        "REOPEN_1NT" => s.REOPEN_1NT = v.b("REOPEN_1NT")?,
        "P1C_X_RESP" => s.P1C_X_RESP = v.b("P1C_X_RESP")?,
        "P1C_X_RESP2" => s.P1C_X_RESP2 = v.b("P1C_X_RESP2")?,
        "S1C_X_REBID" => s.S1C_X_REBID = v.b("S1C_X_REBID")?,
        "STAYMAN_5M" => s.STAYMAN_5M = v.b("STAYMAN_5M")?,
        "BAL_1M2M" => s.BAL_1M2M = v.b("BAL_1M2M")?,
        "OVER_PRE_RAISE" => s.OVER_PRE_RAISE = v.b("OVER_PRE_RAISE")?,
        "P1S2C_HEARTS" => s.P1S2C_HEARTS = v.b("P1S2C_HEARTS")?,
        "P1C_JUMP_CUE" => s.P1C_JUMP_CUE = v.b("P1C_JUMP_CUE")?,
        "P1C_POS_REBIDS" => s.P1C_POS_REBIDS = v.b("P1C_POS_REBIDS")?,
        "NT_REBID_JUMP_F" => s.NT_REBID_JUMP_F = v.b("NT_REBID_JUMP_F")?,
        "S1C_XADV" => s.S1C_XADV = v.b("S1C_XADV")?,
        "W2_ASK_GAME14" => s.W2_ASK_GAME14 = v.b("W2_ASK_GAME14")?,
        "RESP_1D_2D_INV" => s.RESP_1D_2D_INV = v.b("RESP_1D_2D_INV")?,
        "NEGX_JUMP_GAME" => s.NEGX_JUMP_GAME = v.b("NEGX_JUMP_GAME")?,
        "X_1NT_OVC" => s.X_1NT_OVC = v.b("X_1NT_OVC")?,
        "XRAISE_4M" => s.XRAISE_4M = v.b("XRAISE_4M")?,
        "M_OVR1NT_RAISE" => s.M_OVR1NT_RAISE = v.b("M_OVR1NT_RAISE")?,
        "NEGX_3M_CONT" => s.NEGX_3M_CONT = v.b("NEGX_3M_CONT")?,
        "S2C_3NT_26" => s.S2C_3NT_26 = v.b("S2C_3NT_26")?,
        "NT_COMP_3M_3NT" => s.NT_COMP_3M_3NT = v.b("NT_COMP_3M_3NT")?,
        "P_LANDY_6GOOD" => s.P_LANDY_6GOOD = v.b("P_LANDY_6GOOD")?,
        "REOPEN_SIDE4" => s.REOPEN_SIDE4 = v.b("REOPEN_SIDE4")?,
        "XFER_COMP_3M" => s.XFER_COMP_3M = v.b("XFER_COMP_3M")?,
        "OVC_JUMP_4T_NEW" => s.OVC_JUMP_4T_NEW = v.b("OVC_JUMP_4T_NEW")?,
        "P1C_NT_STAYMAN" => s.P1C_NT_STAYMAN = v.b("P1C_NT_STAYMAN")?,
        "P1C_1M_JUMP4" => s.P1C_1M_JUMP4 = v.b("P1C_1M_JUMP4")?,
        "WJO_2HON" => s.WJO_2HON = v.b("WJO_2HON")?,
        "S2_SECOND_NEG3" => s.S2_SECOND_NEG3 = v.b("S2_SECOND_NEG3")?,
        "OVC_JUMP_4T_NEW21" => s.OVC_JUMP_4T_NEW21 = v.b("OVC_JUMP_4T_NEW21")?,
        "H1S_SP" => s.H1S_SP = v.b("H1S_SP")?,
        "NT_COMP_3M_FORCE" => s.NT_COMP_3M_FORCE = v.b("NT_COMP_3M_FORCE")?,
        "ADV_4M_OVER_4M" => s.ADV_4M_OVER_4M = v.b("ADV_4M_OVER_4M")?,
        "P_2NT_3C_ANS" => s.P_2NT_3C_ANS = v.b("P_2NT_3C_ANS")?,
        "P1C_X_PULL" => s.P1C_X_PULL = v.b("P1C_X_PULL")?,
        "NEGX_CUE_ANS" => s.NEGX_CUE_ANS = v.b("NEGX_CUE_ANS")?,
        "GF_NO_PASS3" => s.GF_NO_PASS3 = v.b("GF_NO_PASS3")?,
        "NP3_RAISE" => s.NP3_RAISE = v.b("NP3_RAISE")?,
        "W2_COMP_RAISE3" => s.W2_COMP_RAISE3 = v.b("W2_COMP_RAISE3")?,
        "RESP_PRE_SHAPE" => s.RESP_PRE_SHAPE = v.b("RESP_PRE_SHAPE")?,
        "P1C_REBID6" => s.P1C_REBID6 = v.b("P1C_REBID6")?,
        "ADV_4NT_RKC" => s.ADV_4NT_RKC = v.b("ADV_4NT_RKC")?,
        "NT_NO_2ND" => s.NT_NO_2ND = v.b("NT_NO_2ND")?,
        "RESP_1NT_5H" => s.RESP_1NT_5H = v.b("RESP_1NT_5H")?,
        "F1NT_JUMPSHIFT" => s.F1NT_JUMPSHIFT = v.b("F1NT_JUMPSHIFT")?,
        "NEGX_RAISE_X" => s.NEGX_RAISE_X = v.b("NEGX_RAISE_X")?,
        "P1D_JUMP_RAISE" => s.P1D_JUMP_RAISE = v.b("P1D_JUMP_RAISE")?,
        "NEGX_2L_MIN8" => s.NEGX_2L_MIN8 = v.b("NEGX_2L_MIN8")?,
        "MINOR_PROBE_ANS" => s.MINOR_PROBE_ANS = v.b("MINOR_PROBE_ANS")?,
        "PROBE_OWN_SUIT" => s.PROBE_OWN_SUIT = v.b("PROBE_OWN_SUIT")?,
        "NT_OPENER_X_MINOR" => s.NT_OPENER_X_MINOR = v.b("NT_OPENER_X_MINOR")?,
        "WEAK_2D_ASK_CONT" => s.WEAK_2D_ASK_CONT = v.b("WEAK_2D_ASK_CONT")?,
        "MINORS_4NT" => s.MINORS_4NT = v.b("MINORS_4NT")?,
        "MINORS_4NT_LOW" => s.MINORS_4NT_LOW = v.b("MINORS_4NT_LOW")?,
        "ADV_5M_VALUES" => s.ADV_5M_VALUES = v.b("ADV_5M_VALUES")?,
        "ADV_5M_3LVL" => s.ADV_5M_3LVL = v.b("ADV_5M_3LVL")?,
        "ADV_6M_VOID" => s.ADV_6M_VOID = v.b("ADV_6M_VOID")?,
        "KOKISH_21" => s.KOKISH_21 = v.b("KOKISH_21")?,
        "KOKISH_21B" => s.KOKISH_21B = v.b("KOKISH_21B")?,
        "P2D_ANSWERS" => s.P2D_ANSWERS = v.b("P2D_ANSWERS")?,
        "GHESTEM_NO_3C" => s.GHESTEM_NO_3C = v.b("GHESTEM_NO_3C")?,
        "KOKISH_21C" => s.KOKISH_21C = v.b("KOKISH_21C")?,
        "W2D_OVC_LIGHT" => s.W2D_OVC_LIGHT = v.b("W2D_OVC_LIGHT")?,
        "W2_OVC_2S" => s.W2_OVC_2S = v.b("W2_OVC_2S")?,
        "SMOLEN_2D" => s.SMOLEN_2D = v.b("SMOLEN_2D")?,
        "QUANT_POS_RANGE" => s.QUANT_POS_RANGE = v.b("QUANT_POS_RANGE")?,
        "LEAP_MICH_MAJORS" => s.LEAP_MICH_MAJORS = v.b("LEAP_MICH_MAJORS")?,
        "W2_NEW6" => s.W2_NEW6 = v.b("W2_NEW6")?,
        "S1C_CUE_NET_LONG" => s.S1C_CUE_NET_LONG = v.b("S1C_CUE_NET_LONG")?,
        "REOPEN_X_PASS4" => s.REOPEN_X_PASS4 = v.b("REOPEN_X_PASS4")?,
        "S2C_POSITIVE" => s.S2C_POSITIVE = v.b("S2C_POSITIVE")?,
        "PRE3M_MAJOR" => s.PRE3M_MAJOR = v.b("PRE3M_MAJOR")?,
        "NEGX_THEIR_NT" => s.NEGX_THEIR_NT = v.b("NEGX_THEIR_NT")?,
        "W2_OVC_GAME7" => s.W2_OVC_GAME7 = v.b("W2_OVC_GAME7")?,
        "ADV_5M_2T" => s.ADV_5M_2T = v.b("ADV_5M_2T")?,
        "P1C_INT_1NT" => s.P1C_INT_1NT = v.b("P1C_INT_1NT")?,
        "OVC_4M_ON" => s.OVC_4M_ON = v.b("OVC_4M_ON")?,
        "ADV_CUE_CONT" => s.ADV_CUE_CONT = v.b("ADV_CUE_CONT")?,
        "P2C_ASK_MAJ" => s.P2C_ASK_MAJ = v.b("P2C_ASK_MAJ")?,
        "P2D_GAME_LONG" => s.P2D_GAME_LONG = v.b("P2D_GAME_LONG")?,
        "DOUBLE_SLAM_SAVE" => s.DOUBLE_SLAM_SAVE = v.b("DOUBLE_SLAM_SAVE")?,
        "F1NT_MAJOR" => s.F1NT_MAJOR = v.b("F1NT_MAJOR")?,
        "MINOR_PROBE" => s.MINOR_PROBE = v.b("MINOR_PROBE")?,
        "MINOR_PROBE_RAISE" => s.MINOR_PROBE_RAISE = v.b("MINOR_PROBE_RAISE")?,
        "M3_REBID_MAJ" => s.M3_REBID_MAJ = v.b("M3_REBID_MAJ")?,
        "STRONG_2C_ASK" => s.STRONG_2C_ASK = v.b("STRONG_2C_ASK")?,
        "STRONG_2C_ASK_WEAK_RAISE" => s.STRONG_2C_ASK_WEAK_RAISE = v.b("STRONG_2C_ASK_WEAK_RAISE")?,
        "STRONG_2C_ASK_CONTESTED" => s.STRONG_2C_ASK_CONTESTED = v.b("STRONG_2C_ASK_CONTESTED")?,
        "STRONG_2C_LONG_MINOR" => s.STRONG_2C_LONG_MINOR = v.b("STRONG_2C_LONG_MINOR")?,
        "STRONG_2C_LATER_FIT" => s.STRONG_2C_LATER_FIT = v.b("STRONG_2C_LATER_FIT")?,
        "STRONG_2C_NT_SIGNOFF" => s.STRONG_2C_NT_SIGNOFF = v.b("STRONG_2C_NT_SIGNOFF")?,
        "P1C1D_STAYMAN_3S" => s.P1C1D_STAYMAN_3S = v.b("P1C1D_STAYMAN_3S")?,
        "P2C_2NT_3D" => s.P2C_2NT_3D = v.b("P2C_2NT_3D")?,
        "P2C_2S_2NT_3D" => s.P2C_2S_2NT_3D = v.b("P2C_2S_2NT_3D")?,
        "ANSWER_OPENER_DBL" => s.ANSWER_OPENER_DBL = v.b("ANSWER_OPENER_DBL")?,
        "SWITCH_1C" => s.SWITCH_1C = v.b("SWITCH_1C")?,
        "REBID_1C1H" => s.REBID_1C1H = v.b("REBID_1C1H")?,
        "GNET" => s.GNET = v.b("GNET")?,
        "GNET_MAJOR" => s.GNET_MAJOR = v.f("GNET_MAJOR")?,
        "GNET_NT" => s.GNET_NT = v.f("GNET_NT")?,
        "GNET_MINOR" => s.GNET_MINOR = v.f("GNET_MINOR")?,
        "GNET_21_PLUS" => s.GNET_21_PLUS = v.f("GNET_21_PLUS")?,
        "SAVE_RULE" => s.SAVE_RULE = v.b("SAVE_RULE")?,
        "DOUBLE_SAVE" => s.DOUBLE_SAVE = v.b("DOUBLE_SAVE")?,
        "DBL_SAVE_PRE" => s.DBL_SAVE_PRE = v.b("DBL_SAVE_PRE")?,
        "DBL_SAVE_OURS" => s.DBL_SAVE_OURS = v.b("DBL_SAVE_OURS")?,
        "PREEMPT_RESP" => s.PREEMPT_RESP = v.b("PREEMPT_RESP")?,
        "STAYMAN_3S_CUE" => s.STAYMAN_3S_CUE = v.b("STAYMAN_3S_CUE")?,
        "RESP_6M_GAME" => s.RESP_6M_GAME = v.b("RESP_6M_GAME")?,
        "NT_TOP_INV_GAME" => s.NT_TOP_INV_GAME = v.b("NT_TOP_INV_GAME")?,
        "JUMP_PREF_CTRL" => s.JUMP_PREF_CTRL = v.b("JUMP_PREF_CTRL")?,
        "F1NT_MINOR4" => s.F1NT_MINOR4 = v.i("F1NT_MINOR4")?,
        "TEXAS_MINOR8" => s.TEXAS_MINOR8 = v.i("TEXAS_MINOR8")?,
        "RAISE18_MINOR" => s.RAISE18_MINOR = v.i("RAISE18_MINOR")?,
        "NT1_6M_JUMP" => s.NT1_6M_JUMP = v.b("NT1_6M_JUMP")?,
        "F1NT_OWN6" => s.F1NT_OWN6 = v.b("F1NT_OWN6")?,
        "RB_RAISE4" => s.RB_RAISE4 = v.b("RB_RAISE4")?,
        "INV10_PASS" => s.INV10_PASS = v.b("INV10_PASS")?,
        "XFER_2NT_OPEN" => s.XFER_2NT_OPEN = v.b("XFER_2NT_OPEN")?,
        "XFER_2NT_RESP" => s.XFER_2NT_RESP = v.b("XFER_2NT_RESP")?,
        "XFER_SUPERACC" => s.XFER_SUPERACC = v.b("XFER_SUPERACC")?,
        "NT2_FLAT" => s.NT2_FLAT = v.b("NT2_FLAT")?,
        "STAYMAN_2NT_GAME" => s.STAYMAN_2NT_GAME = v.b("STAYMAN_2NT_GAME")?,
        "STAYMAN_2NT_FIT4" => s.STAYMAN_2NT_FIT4 = v.b("STAYMAN_2NT_FIT4")?,
        "STAYMAN_2C_FIT_LOW" => s.STAYMAN_2C_FIT_LOW = v.b("STAYMAN_2C_FIT_LOW")?,
        "XFER_4C_4M" => s.XFER_4C_4M = v.b("XFER_4C_4M")?,
        "JACOBY_3M_OPENER" => s.JACOBY_3M_OPENER = v.b("JACOBY_3M_OPENER")?,
        "JACOBY_3M_RESP" => s.JACOBY_3M_RESP = v.b("JACOBY_3M_RESP")?,
        "MINOR_3M_READ" => s.MINOR_3M_READ = v.b("MINOR_3M_READ")?,
        "MINOR_3M_CALL" => s.MINOR_3M_CALL = v.b("MINOR_3M_CALL")?,
        "RESP2_1C" => s.RESP2_1C = v.b("RESP2_1C")?,
        "NT_REBID_4M" => s.NT_REBID_4M = v.b("NT_REBID_4M")?,
        "STRONG1C_DEF" => s.STRONG1C_DEF = v.b("STRONG1C_DEF")?,
        "ADV_2NT_W2" => s.ADV_2NT_W2 = v.b("ADV_2NT_W2")?,
        "ADV_2NT_2C" => s.ADV_2NT_2C = v.b("ADV_2NT_2C")?,
        "W2_NO_RELAY" => s.W2_NO_RELAY = v.b("W2_NO_RELAY")?,
        other => return Err(format!("no such native_bidder switch: {other}")),
    }
    Ok(())
}
