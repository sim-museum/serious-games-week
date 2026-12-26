// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::sync::LazyLock;

pub struct Fix {
    pub id: &'static str,
    pub site: &'static str,
    pub what: &'static str,
}

pub const ALL: &[Fix] = &[
    Fix {
        id: "NEGX_RAISE_ORDER",
        site: "native_bidder._negx_raise_comp",
        what: "\"the answer came after my double\" compared partner's last call with itself (always true): \
               the raise could follow an answer made before my double. Now the answer must come after it.",
    },
    Fix {
        id: "MINORS_4NT_TEXT",
        site: "native_bidder._minors_4nt_advance",
        what: "the reason said \"over their 4H/4S\" also over their 2- or 3-level major (BIQ_MINORS_4NT_LOW): \
               it names their real level now.",
    },
    Fix {
        id: "CUEBID_GATE_SYSTEM",
        site: "native_bidder._try_cuebid_pipeline",
        what: "the BIQ_RKC_CUE_GATE partner floor read the module-global current system instead of the \
               `system` the call was asked in: the wrong floor when the two sides play different systems.",
    },
    Fix {
        id: "SIGNALS_CONV_ATOMIC",
        site: "game.Settings.apply_process (signals.set_convention + set_side_conventions)",
        what: "applying the preferences (any preference change, on the window's thread) cleared the sides' signal agreements and set \
               them again in two steps: a thread choosing a card in between (the closed room, the Hint worker) read the table-wide \
               default instead of the side's own agreement. The agreements are now one atomic word, written in one store.",
    },
    Fix {
        id: "SIDES_ATOMIC_SET",
        site: "side_systems.set_sides",
        what: "the two sides' systems were written one after the other: a thread bidding between the writes (the closed room while \
               the window changes the systems) read the new NS system with the old EW one. Both are written under one lock now.",
    },
    Fix {
        id: "BIDDER_THREAD_SYSTEM",
        site: "auction_context._CURRENT_SYSTEM",
        what: "the system of the call being decided was one process-wide variable: another thread bidding at the same time with a \
               different system (a flowchart drawn beside a computer call) swapped the rules mid-call, so one hand got 4H on one \
               ask and Pass on the next. Each thread now keeps its own.",
    },
    Fix {
        id: "KING_ASK_NT",
        site: "native_bidder._respond_to_king_ask",
        what: "with BIQ_KING_ASK_STEPS and notrump as the agreed strain, four side kings indexed past the \
               step table (IndexError: the whole turn became a pass); now the next step, 6NT = four kings.",
    },
    Fix {
        id: "ADVANCER_MY_SUIT",
        site: "native_bidder._advancer_rebid",
        what: "`pl.suit not in mine` compared a suit with a list of calls (always true): partner's raise of MY \
               suit was explained as \"raise partner's strong S\". Explanation only: changing the calls lost \
               (28,800 deals, -71 IMP double dummy), so the calls stay and the words say what happens.",
    },
    Fix {
        id: "SPADE_STOPPER_TEXT",
        site: "native_bidder._opener_rebid",
        what: "the Precision 1C-(opps)-P 16-19 balanced reason tested their suit by truth: over their spades \
               (Suit.SPADES == 0) it said \"no stopper\" while holding one.",
    },
    Fix {
        id: "NOT_WHY_SPADE_TEXT",
        site: "reason_text._not_why",
        what: "\"Raise of the overcall no longer available\" named partner's suit by truth: spades \
               (Suit.SPADES == 0) read \"partner's suit\"; now \"partner's spades\".",
    },
    Fix {
        id: "TOX_ADV_LONG_OTHER",
        site: "native_bidder._advance_partner_overcall",
        what: "the BIQ_TOX_ADV_LONG jump advance of partner's takeout double tried only the LONGER major (the \
               loop's break sits outside its if): when that was their opening suit, a six-card other major \
               was never jumped in.",
    },
    Fix {
        id: "ROLLOUT_SPADE_TRUMP",
        site: "defender_search.rollout_from",
        what: "the placeholder contract of the alpha-mu leaf rollout was built as Contract(suit=trump or Suit.NOTRUMP): \
               SPADES (== 0) is falsy, so a spade contract became notrump and the defenders' no-peek policy played \
               below the horizon as if there were no trump. The placeholder now keeps spades.",
    },
    Fix {
        id: "MC_REMAINING_RANGES",
        site: "engine.get_mc_card_play",
        what: "a sample's REMAINING cards were checked against the STARTING-hand HCP and suit-length ranges, so \
               mid-play good samples were rejected. Now the remaining cards plus the cards that seat has already \
               played (its starting hand) are checked.",
    },
    Fix {
        id: "DD_SIZE_GUARD",
        site: "engine.analyze_double_dummy / get_dd_tricks (libdds entries)",
        what: "hands of unequal size make libdds SIGSEGV (the whole process dies). Now an error is returned \
               before libdds is called.",
    },
    Fix {
        id: "DD_TINY_EXACT",
        site: "dds.solve (libdds)",
        what: "libdds can answer a position where every hand holds 1-3 cards differently on the first solve \
               after other solves. Endings of <= 3 cards per hand are solved by exhaustive minimax instead.",
    },
    Fix {
        id: "STOPPER_3NT",
        site: "native_bidder._learned_game_net / _game_values_net (a bidding rule, not a Python bug)",
        what: "3NT was bid after checking only the OPPONENTS' suits for a stopper. Now every suit nobody has \
               bid must be stopped by the bidder too (A, Kx, Qxx, Jxxx), or the hand bids the major game \
               when a major fit of 7+ cards is already shown (an 8-card requirement is relaxed to 7 then).",
    },
    Fix {
        id: "W2_BALANCE",
        site: "native_bidder._overcall_over_weak_two (a bidding rule, not a Python bug)",
        what: "Their weak two passed round to the fourth seat was passed out on hands that every system \
               balances with. In the pass-out seat: takeout double with 9+ HCP, at most one card in their \
               suit and three+ in each other suit; a five-card suit at the two level with 8+ HCP; 11+ HCP \
               and a doubleton in their suit also doubles.",
    },
    Fix {
        id: "TRUSCOTT_REBID",
        site: "native_bidder._opener_rebid, contested 2NT (a bidding rule, not a Python bug)",
        what: "After 1m-(X)-2NT the opener read partner's Truscott 2NT (8-12, four of the minor) as a natural \
               2NT and bid 3NT on 14 HCP. Now: three of the minor with a minimum, 3NT with 15+ balanced, \
               five of the minor with 15+ unbalanced.",
    },
    Fix {
        id: "OVC2_GOOD5",
        site: "native_bidder._overcall_core, two-level natural overcall (a bidding rule, not a Python bug)",
        what: "A two-level overcall with a five-card suit needed 6+ HCP in the suit not vulnerable and 8+ \
               vulnerable, so 14 HCP with AQT98 passed over 1H. Now 12-16 HCP and a five-card suit with \
               6+ HCP in it (A-Q, K-Q-J or better) overcall at either vulnerability.",
    },
    Fix {
        id: "BID_24R2",
        site: "native_bidder: competitive judgement, slam bidding, 3NT v four of a major (bidding rules, PO backlog 24 round 2)",
        what: "written system rules for the part-score battle (law of total tricks, balancing, not selling out at \
               the two level with a fit), for slams (keycard answers read against what the asker holds, control \
               bids with a void) and for 3NT v four of a major (eight-card fit: the major game unless the hand is \
               4-3-3-3 with every unbid suit stopped). BIQ_BID_24R2=0 turns the whole group off.",
    },
];

static STATE: LazyLock<(bool, Vec<String>)> = LazyLock::new(|| {
    let all = std::env::var("BIQ_RS_FIXES").map(|v| v.trim() != "0").unwrap_or(true);
    let off = std::env::var("BIQ_RS_FIXES_OFF")
        .unwrap_or_default()
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    (all, off)
});

thread_local! {
    static ACTOR: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
}

pub fn set_actor(side: u8) {
    ACTOR.with(|a| a.set(side));
}

static SIDE: LazyLock<u8> = LazyLock::new(|| match std::env::var("BIQ_RS_FIXES_SIDE").unwrap_or_default().trim() {
    "decl" => 1,
    "def" => 2,
    _ => 0,
});

pub fn on_actor(id: &str) -> bool {
    on(id) && (*SIDE == 0 || ACTOR.with(|a| a.get()) == *SIDE)
}

pub fn on(id: &str) -> bool {
    debug_assert!(ALL.iter().any(|f| f.id == id), "unknown fix {id}");
    STATE.0 && !STATE.1.iter().any(|s| s == id)
}

static BID24R2_ENV: LazyLock<bool> = LazyLock::new(|| std::env::var("BIQ_BID_24R2").map(|v| v.trim() != "0").unwrap_or(true));

thread_local! {
    static BID24R2_THREAD: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

pub fn set_bid_24r2_thread(v: Option<bool>) {
    BID24R2_THREAD.with(|c| c.set(v));
}

pub fn bid_24r2() -> bool {
    BID24R2_THREAD.with(|c| c.get()).unwrap_or_else(|| *BID24R2_ENV && on("BID_24R2"))
}

pub fn without_bid_24r2<T>(f: impl FnOnce() -> T) -> T {
    let prev = BID24R2_THREAD.with(|c| c.get());
    BID24R2_THREAD.with(|c| c.set(Some(false)));
    let out = f();
    BID24R2_THREAD.with(|c| c.set(prev));
    out
}
