# Bugs of the Python backend fixed in the Rust one

PO 2026-11-30: "do not lock in bugs just to be 100% faithful to the PyQt bridgeIQ code - if you find a bug, fix it in
rust even if that creates a discrepancy."

Method: each module is first ported exactly (the differential tools prove it, with `BIQ_RS_FIXES=0`, which they set
themselves). Each bug is then fixed as a named entry in `biq_core/src/fixes.rs`, ON by default. `BIQ_RS_FIXES_OFF=ID,ID`
turns single fixes off. `tools/check_fixes.py` shows every fix on a position (Python's result next to the fix) and a
control position where both agree; any diff tool run with `BIQ_RS_FIXES=1` measures what a fix changes on the corpus.

| id | Python site | bug | fix | measured |
|---|---|---|---|---|
| NEGX_RAISE_ORDER | native_bidder._negx_raise_comp | "the answer came after my double" compared partner's last call with itself (always true), so 1C-(1D)-P-(P)-2C-(2D)-X-(P)-P-(2H) raised to 3C "after my negative X" although the X came after partner's answer | partner's answer must come after my double | never met in 69k corpus + synthetic positions; check_fixes: Python 3C, Rust no call; control unchanged |
| MINORS_4NT_TEXT | native_bidder._minors_4nt_advance | the reason said "over their 4H/4S" also over their 2- or 3-level major (BIQ_MINORS_4NT_LOW) | the reason names their real level | 71 of 144 such reasons corrected (calls unchanged) |
| CUEBID_GATE_SYSTEM | native_bidder._try_cuebid_pipeline | the RKC_CUE_GATE partner floor (4NT after a cue exchange needs 15+ and ~27 combined) read the module-global current system, not the call's `system` | the call's system | equal whenever both sides play the table's system (all corpus positions); differs only with per-side systems |
| BIDDER_THREAD_SYSTEM | auction_context._CURRENT_SYSTEM | the system of the call being decided is one process-wide variable; a second thread bidding at the same time with another system swaps the rules mid-call (one hand: 4H on one ask, Pass on the next) | each thread keeps its own current system | identical in one thread (all corpus positions, 0 diffs with the switch off or on); differs only when threads with different systems overlap. Probe `tests/fri_d_bid.rs`: auction 154 asked 40 times beside a SAYC-bidding thread: 26 x 4H + 14 x Pass off, 40 x Pass on |
| SIGNALS_CONV_ATOMIC | game.Settings.apply_process (signals.set_convention + set_side_conventions) | applying the preferences cleared the sides' signal agreements and set them again in two steps; a thread choosing a card in between (closed room, Hint worker) read the table-wide default instead of the side's own agreement | the agreements are one atomic word, written in one store | identical in one thread (loop 0 diffs). Probe `biq_ui/tests/u16_state.rs`: 3,000,000 reads beside a thread re-applying the same preferences: 744,472 wrong off, 0 on |
| SIDES_ATOMIC_SET | side_systems.set_sides | NS and EW systems written one after the other: a thread bidding between the writes read the new NS system with the old EW one | both written under one lock | identical in one thread. Probe `u16_state.rs`: 400,000 reads beside a thread alternating two pairs: 123,934 mixed off, 0 on |
| KING_ASK_NT | native_bidder._respond_to_king_ask | step answers to 5NT with notrump agreed and all four kings: IndexError, the bidder's catch-all made it a pass | 6NT, the next step (= four kings, as the classic answer) | rare (needs notrump "agreed" + 4 kings); unreached in the corpus |
| ADVANCER_MY_SUIT | native_bidder._advancer_rebid | `pl.suit not in mine` compared a suit with my list of calls: always true, so partner's raise of MY suit was taken as partner's new suit and explained "raise partner's strong S to game" | EXPLANATION ONLY: "accept partner's raise of my S: game". The first version also changed the calls (partner's raise of my suit no longer took that path); tools/fix_effect.py on 28,800 deals: 18 auctions changed, -71 IMP DD (mean -3.9, SE 1.45; 2 better, 13 worse -- mostly 4H -> 3H "decline the raise" where game makes). The old calls were right for the wrong reason, so they stay | calls identical to the Python; text corrected |
| SPADE_STOPPER_TEXT | native_bidder._opener_rebid | Precision 1C-(opps)-P 16-19 balanced: "no stopper" over their SPADES (Suit.SPADES == 0 tested by truth) while holding one | names the suit | text only; 0 in 36,018 decisions (rare) |
| NOT_WHY_SPADE_TEXT | reason_text._not_why | the student text for a pass when their bid took away the raise of partner's overcall said "partner's suit" for SPADES (Suit.SPADES == 0 tested by truth) | names spades | text only |
| TOX_ADV_LONG_OTHER | native_bidder._advance_partner_overcall | advancing partner's takeout double with a 6-card major, 4-8 HCP: the loop's `break` sits outside the `if`, so only the longer major was tried -- when that was their suit, the six-card other major was never jumped in | the longest major that is not their suit | measured with diff_auctions --fixes |
| ROLLOUT_SPADE_TRUMP | defender_search.rollout_from | `Contract(suit=(trump or Suit.NOTRUMP))` turns SPADES (== 0) into NOTRUMP, so in the alpha-mu leaf rollout (BIQ_DEF_ROLLOUT_LEAF) the defenders' no-peek policy (nopeek.decide: draw trumps, ruffs, the trump tests of every card rule) played a spade contract as notrump below the horizon | the placeholder contract keeps spades (`Some(0)`), the other strains are unchanged | tools/check_fixes.py: the contract suit rollout_from hands to nopeek is NOTRUMP in Python, SPADES in Rust; on a random 5-cards-a-hand spade leaf the declarer's trick count is 2 (Python) v 3 (Rust); hearts / notrump leaves agree (control, 25 x 2); effect on whole deals not measured (the leaf, BIQ_DEF_ROLLOUT_LEAF, is off by default) |
| MC_REMAINING_RANGES | engine.get_mc_card_play | a sample's REMAINING cards were checked against the STARTING-hand HCP and suit-length ranges, so mid-play it rejected good samples (127 rejections v 42 on 36 mid-play positions x 8 samples) | the remaining cards plus the cards that seat has already played (= its starting hand) are checked. The same mistake exists nowhere else: nopeek / PIMC defence, lead_sim, declarer/defender search and play_infer sample from void information and model tables, not from HCP / length ranges | A/B, Rust both sides, MC card play (BIQ_AB_NOPEEK=0, the mode that uses this sampler), 2 x 204 duplicate deals, fix on v off, tools/ab_fixes.py: 161 and 164 of 204 deals differ (most by one card), same contract in all; declarer tricks minus double-dummy: -0.197 -> -0.143 and -0.133 -> -0.079 per board (+22 tricks in 406 boards, +0.054 +- 0.043 per board); IMPs per board (declarer side, fix minus off) +0.24 +- 0.28 and -0.13 +- 0.28: no measurable change. By side (mc_decl / mc_def): declarer side only +0.01 and -0.13 (+- 0.25), defending side only +0.36 and +0.18 (+- 0.26) IMPs to the declarer, i.e. the fix leaves declarer play unchanged and the defenders 0.27 +- 0.18 IMPs per board worse (1.5 SE, not significant). Not measurably harmful, so on by default; watch the defending side. In the default nopeek play (204 deals, same A/B) the sampler is never reached: 0 deals differ |
| DD_SIZE_GUARD | dds.solve / solve_dd_table(s) (engine.analyze_double_dummy, get_dd_tricks, dds_solve*) | hands of unequal size SIGSEGV libdds (Python's solve_dd_table: exit 139; its solve returns {} for the same input) | an error before libdds is called (RuntimeError in the binding; `solve` called inside Rust skips such a sample as a failed SolveBoard would; with k cards in the current trick the leader-side seats must hold one card fewer than the rest) | tools/check_fixes.py: Python process dies with signal 11, Rust raises RuntimeError (table and solve); control: a 13-card deal is solved. Whole deals (204, tools/ab_fixes.py arm guard): 0 differ (no play position has unequal hands) |
| DD_TINY_EXACT | dds.solve (every SolveBoard call), dds.solve_dd_table / solve_dd_tables | libdds tables at ONE card a hand are wrong, unstable (fresh process v after a warm-up) or crash: tools/diff_dd_tiny.py, 100 random tables: 1 card a hand 40 of 40 differ from the exact answer, 36 of 100 differ between a fresh and a warmed process, 15 of 100 crash; at 2 and 3 cards a hand all 60 agree (libdds counts 13 - m phantom tricks for every declarer side: the minimax reproduces the offset). The first-solve instability the S17 note saw in `solve` was NOT reproduced: 300 random endings of 1-3 cards (solutions 1, 2, 3; mid-trick) x fresh process x after other solves: 0 differ | endings of <= 3 cards per hand: libdds is asked as before, its answer per sample is checked against an exhaustive minimax (trump, leader, trick cards) and replaced when wrong; libdds's own card order and choice are kept where it is right (callers take the first best card, whose choice libdds does not make by any simple rule). Tables of <= 3 cards a hand come from the minimax outright | tools/check_fixes.py (one-card table: Rust 13); tools/diff_dd_tiny.py (minimax v libdds: 0 differences in 300 endings, 0 in 60 tables of 2-3 cards). Whole deals (MC card play, 204 deals, arms tiny / tiny_decl / tiny_def): 0 deals differ; 20,077 tiny endings solved in play, libdds wrong in 0 of them. Default nopeek play (204 deals, arm tiny): 0 deals differ, 81,575 tiny endings solved in the two workers, libdds wrong in 0 |
| STOPPER_3NT | native_bidder._learned_game_net, _game_values_net (a bidding rule; PO backlog 24a, board 947) | 3NT was chosen after checking only the opponents' suits for a stopper: South with Q3 in the unbid diamonds bid 3NT over partner's invitational 3S (six spades, 11 points) and went down to the diamond attack | `nb_l0._unbid_suits_unstopped`: a suit nobody bid and I do not stop (A, Kx, Qxx, Jxxx). With one, and a major we both bid with 7+ cards between us (the 8-card test relaxed to 7), the hand bids the major game (reason: "no stopper in D for 3NT"); with no such fit 3NT stays. Same in every system that reaches these two rules (SAYC, Acol, Precision tested) | tests/stopper_3nt.rs: board 947 now 4S in Precision, SAYC and Acol (3NT with the fix off); ace or Kxx of diamonds keeps 3NT; no spade fit keeps 3NT. Match v the rival program, 100 boards (seed 2612, SAYC, both rooms), on v off (BIQ_RS_FIXES_OFF=STOPPER_3NT): the rule fired on 2 boards (69, 86), 0 IMP change on both; all boards paired -0.11 IMP/board, 95% CI [-0.93, +0.71], i.e. run-to-run noise of the rival (98 boards with identical auctions: -0.11). Kept: no loss |
| W2_BALANCE | native_bidder._overcall_over_weak_two (a bidding rule; PO backlog 24, board 19 of seed 2612) | their weak two passed round to the fourth seat was passed out: North with Q983.9.AT432.A84 (10 HCP, one heart) passed 2H, the side missed 4S | in the pass-out seat (opener on my left, partner and opener's partner passed): takeout double with 9+ HCP, at most one card in their suit and 3+ in every other suit; a five-card suit at the two level with 8+ HCP and 3+ HCP in it (three level: 10+ HCP and six cards or 5+ HCP in it); 11+ HCP with a doubleton in their suit and 3+ elsewhere also doubles. Direct seat unchanged | tests/comp_rules_24.rs (board 19 doubles, five-card suit bids 2S, direct seat and a weak hand unchanged; fail with the fix off). Match v the rival program, 100 boards (seed 2612, SAYC, both rooms): fired on board 19 only, 2H -170 became X ... 4S +650, -13 -> 0 IMP. Kept |
| TRUSCOTT_REBID | native_bidder._opener_rebid, contested 2NT (a bidding rule; board 95 of seed 2612) | after 1m-(X)-2NT the opener read partner's Truscott 2NT (8-12, four of the minor) as natural and bid 3NT on 14 HCP | after a double, 2NT is Truscott when the system plays it: three of the minor with a minimum, 3NT with 15+ balanced or semi-balanced, five of the minor with 15+ unbalanced. 1m-(suit)-2NT stays natural | tests/comp_rules_24.rs (14 HCP signs off in 3C, 17 bids 3NT, 1C-(1H)-2NT still natural; fail with the fix off). Match: fired on boards 60 and 95, 0 IMP on both (3C one down v 3NT one down; 3D v 2NT, same score). Kept as a system correction: no loss |
| OVC2_GOOD5 | native_bidder._overcall_core, two-level natural overcall (a bidding rule; board 66 of seed 2612) | a two-level overcall with five cards needed 6+ HCP in the suit not vulnerable and 8+ vulnerable: 14 HCP with AQT98 of clubs passed over 1H | 12-16 HCP and a five-card suit with 6+ HCP in it (A-Q, K-Q-J or better) overcall at the two level at either vulnerability; the older, lighter cases are unchanged | tests/comp_rules_24.rs (board 66 bids 2C, 11 HCP with KJ985 does not; fails with the fix off). Match: changed board 66 only, 1H making -110 became 3H one down +50, -6 -> -2 IMP. Kept |
| BID_24R2 competitive (one switch, BIQ_BID_24R2=0 or BIQ_RS_FIXES_OFF=BID_24R2 turns the whole round off) | bidder/rules_24r2.rs (from _decide_bid_impl), native_bidder._balance_1m2m (bidding rules; PO backlog 24 round 2) | the part-score battle was given away: 1H-P-2H-2S-P-P passed out by the raiser with four trumps and by the opener with a singleton spade; 1H-(1S)-2H advanced 2S on four trumps and 6 HCP; (1H)-P-(P) passed with 10 HCP and a singleton heart; (1S)-P-(2S)-P-(P) passed with 11 HCP, two spades and four hearts | written rules: (1) law of total tricks in the pass-out seat after our single major raise and their two-level suit: nine trumps (own + the system's promise: five-card majors 5, else 4; single raise 3, or 4 when the opening may be a four-card major) compete to 3M; eight trumps, the opener with 0-1 in their suit, 12+ HCP and 3+ in the other suits doubles for takeout; (2) four trumps and 4-9 HCP make the preemptive jump raise of partner's one-level major overcall; (3) balancing double of a one-level suit opening with 8-11 HCP, 0-1 in their suit, 3+ elsewhere; (4) over their 1M-2M passed round: X also with a doubleton, 10+ HCP, four of the other major and three of each minor | tests/bid_rules_24r2.rs, 8 tests, 15 cases (SAYC, Acol): 6 change (each checked against the old call with the switch off), 9 unchanged controls (three trumps, Acol's four-card raise, too weak, two hearts, the three level) |
| BID_24R2 slams | native_bidder._asker_after_rkc, _opener_suit_rebid (limit raise) | (a) after 4NT the asker with three of the five keycards between the hands AND the trump queen fell through every test to "All 5 keys, small slam" (6S/6H missing two keycards); (b) 1M-3M with a void and four losers accepted game only | (a) three keycards or fewer between the hands: sign off in five of the trump suit, whatever is known about the queen; (b) 15+ HCP, four losers or fewer and a side void opposite a direct limit raise: a control bid in the cheapest side suit with first-round control (keycard asking cannot tell where partner's ace is) | tests/bid_rules_24r2.rs, 5 tests, 11 cases (SAYC, Acol): 6 change (5S/5H instead of 6S/6H on four 0314 answers; 4D instead of 4S with the void in SAYC and Acol), 5 unchanged (one keycard missing bids six, Acol four-ace Blackwood, no void, partner's answers to the control bid) |
| BID_24R2 3NT v 4M | native_bidder._opener_rebid (1NT transfer then 3NT), opener 2NT transfer then 3NT, _responder_rebid (1M-1M-2M), the 2/1 responder rebid | the eight-card fit rule had no flat-hand exception and two sequences hid the fit: 1NT-2H-2S-3NT and 2NT-3H-3S-3NT bid 4S on every three-card holding; 1H-1S-2S tried 2NT with 14-15 HCP; 1S-2D-2S bid 2NT with three spades and 15 HCP | `nb_l0._flat_prefers_3nt`: three trumps, 4-3-3-3 and every side suit stopped pass 3NT; any doubleton bids the major game; game values opposite the single raise (13+, 14+ in a strong-club system) bid 4M directly; three-card support for the 2/1 opener's rebid major with 13-16 HCP bids 4M | tests/bid_rules_24r2.rs, 6 tests, 13 cases (SAYC, Precision): 9 change, 4 unchanged (doubleton, 11 HCP, board 947 of round 1) |
| BID_24R2 (all three areas together) | bidder/bid_sim.rs Sampler.bid_for, auction_mismatch | the samplers that draw hidden hands consistent with the auction re-bid each layout with the bidder: with the round-2 rules on, the opening lead and play of 3 of 30 fixed deals with identical auctions changed (6D and 6S after keycard asking, 1H after a pass-out seat) | the samplers run with the round-2 rules off (`fixes::without_bid_24r2`): card play keeps the round-1 model of the other players' bidding; card play changes only through measured Monte Carlo work (PO 12-05) | bidding census, 2000 boards from fixed seeds (four systems in turn, bidding simulation off), rules on v off: 22 auctions change, 0 bidder errors (examples/bid_census_24r2.rs, or the probe test driven per call). Card play: 30 fixed deals (identical auctions) played through the game loop with the rules on and off (examples/game_loop_deals, count-only budgets): 3 of 30 differed before the sampler guard, 30 of 30 identical after it, and the off runs equal the pre-guard off runs (30 of 30) |

All four bidding rules together (STOPPER_3NT, W2_BALANCE, TRUSCOTT_REBID, OVC2_GOOD5) v all off, same 100 boards: +0.23 IMP/board, 95% CI [-0.15, +0.61] (total +23: boards 19 +13, 66 +4, 69 +13, 86 -3; 94 boards with identical auctions -4 in all). Fresh boards (seed 2613, 100 boards, same arms): 0.00 IMP/board, 95% CI [-0.14, +0.14]; changed board 80 (STOPPER_3NT, 4S v 3NT, 0 IMP) and board 98 (OVC2_GOOD5: AQJ84 and 13 HCP overcalled 2C as the rival also did; partner then passed 3H with four clubs where the rival competed to 4C and pushed them one down: -5 IMP, a later competitive call, not the overcall). Both seeds pooled, 200 boards: +0.115 IMP/board, 95% CI [-0.086, +0.316], total +23. The match harness: ~/sgw/out/biq_harness (README); `BIQ_RS_FIXES_OFF=ID,...` switches a rule off in the same binary for the paired arm.

Candidates reported by the porting sprints, not fixed yet (intent unclear, or unreachable):
- native_bidder._sanity_wrap writes the Bid dataclass repr into its reason ("Sanity: illegal Bid(level=...)"). Not
  fixed: with the student text on (default) reason_text.teach rewrites exactly that pattern into plain words; the repr
  stays only in rule_reason, which the tools group by.
- native_bidder._advance_partner_overcall UCB branch: `state.last_suit_bid and ...` is false for SPADES (== 0); the
  default BIQ_UCB_LEVEL_FIX already overrides it.
- auction_inference._annotate_response, Lebensohl branch: `intervening` excludes doubles, so its `is_double` test can
  never be true (unreachable; intent unclear).
- native_bidder._overcaller_rebid: "Accept UCB to game (16+, no cheap control)" is unreachable (a cheaper control
  suit always exists).
- native_bidder._generic_responder_rebid, Acol natural 2/1 follow-up: the comment says 10+ HCP, the code tests none.
  Not a bug as far as can be seen: the natural two-level response already showed 10+.
- native_bidder._doubled_rescue: its Truscott branch cannot fire at the real actor's seat (dead).
- callspec._p1c: weak-minor make would raise StopIteration in Python; the Rust falls back to clubs (unreachable: the
  ask requires a five-card minor).
- native_bidder._cheapest_cuebid: Suit.SPADES == 0 tested by truth when BIQ_CUE_RANK_FIX is off (the switch's fix is on
  by default).
- declarer_search._rollout / defender_search._rollout: `if t.winner and ...` tests a Seat by truth, so a completed
  trick won by NORTH is not counted in the starting trick total. Harmless: the same offset for every candidate card,
  and callers only rank candidates (argmax / argmin of the average). Not fixed.
- nopeek._lead: the "Declarer plan" branch (`cardplay_plan.planned_lead` after the draw-trumps rule) never fires and the
  "Forced lead" branch cannot (legal is never empty there): planned_lead answers only while the opponents hold trumps,
  and the draw-trumps rule above it has already led one then; in notrump it returns None. 0 of 1,478 declarer-side leads
  with no trump out (corpus seed 13, random play) and 0 in the S17-n differential run. Dead code, ported as is.
- nopeek._decl_infer_setup: the `try/except` around the opening-lead model also swallows a bad BIQ_DECL_INFER_ALPHA_LEAD
  (the lead model is then silently dropped), while a bad BIQ_DECL_INFER_ALPHA_CARD raises out of the card choice.
  Inconsistent; ported as is (both paths are in the differential test).
- defender_search.rollout_from builds each hand from a frozenset, so the hand lists nopeek.decide sees are in CPython
  hash order; the Rust passes them ascending. Harmless: decide sorts every hand it reads (the only place the list order
  shows is the opening-lead fallback `_by_suit(hand.cards)`, which a rollout, whose placeholder tricks are never empty,
  cannot reach). diff_play_n.py shuffles the hand lists of 2,100 positions (no change), and diff_play_d.py --real-nopeek
  compares the real nopeek inside every rollout on both sides.
- engine.can_claim_remaining: with an odd number of cards in the current trick libdds counts tricks for the side TO
  PLAY but the code credits the trick leader's side. Unreachable from the app (ui/main_window._maybe_offer_claim asks
  only right after a trick is complete). Not fixed.
- engine (MC defenders): the `shown_out` set ignores the current trick (a void shown in the trick in progress is not
  used). Minor; candidate.
- engine.get_dd_card_play: a heuristic, not a DD solve (name only).
- dds.rs pbn_field truncated an 81-byte PBN where ctypes raises; engine.rs reproduces Python's ValueError.
- bid_sim on a FINISHED auction: Python returns a bid (5C seen), Rust passes. Unreachable in play (no call is asked
  after the auction ends); the engine diff skips finished auctions.

- should_simulate (S20): the 2 mismatches diff_play_sim reported (4 with the four systems that share the position) were a
  Python global read in the harness, not a bug on either side: native_bidder._partner_was_forcing reads
  auction_context._CURRENT_SYSTEM for BIQ_NFB_NOT_FORCING (Precision's negative free bid: 1m-(2x)-2y is not forcing).
  native_bidder.bid sets that global to the call's system before bid_sim runs, but the differential tool never did, so
  the stale system of an earlier check made 1H-(1S)-2S "not forcing" in Python only. The tool now sets the call's system
  before the Python should_simulate (as the live flow does): 0 mismatches, Rust unchanged. Latent Python hazard: any
  caller that reaches the bidder's helpers without going through bid() reads whichever system was set last.
- libdds (not Python), S20: a table at one card per hand is also wrong (not only unstable), see DD_TINY_EXACT; solve
  at 1-3 cards was exact in every probe (see above).
- dds.solve_dd_tables_par (tables plus par) is not covered by DD_TINY_EXACT (the par score comes from libdds); it is
  guarded by DD_SIZE_GUARD.
- Per-side measurement switch (S20, measurement only, no behaviour in play): BIQ_RS_FIXES_SIDE=decl|def with
  biq_rs.fixes_set_actor(side) restricts MC_REMAINING_RANGES and DD_TINY_EXACT to the declaring / defending side's
  decisions (tools/ab_fixes.py sets both).
- diff_play_g variant `get_mc_card_play [dup]` (a synthetic hand holding one card twice): 1 mismatch in ~1,430 calls, at a
  different position in each run and on main as well as S20 builds. The deal handed to libdds is then invalid, so its
  answer is undefined (Python and Rust disagree on trick counts only, never on a valid deal). The app never builds such
  a hand; with fixes on, DD_SIZE_GUARD-style validation would be the cure (an Err on a duplicated card). Not fixed; the
  variant's single mismatch is expected noise.

## The analysis view's teaching extras, session lessons, the blunder check, mid-hand DD (Rust U8c)

- Plan pane: `coach.rs` = `ui/coach_notes.py` (the play notes; the catalog `note_catalog.json` is embedded at build time), `backend/play_narrator.py`
  (the "Line:") and `ui/whole_deal_plan.py` (declarer's plan, first trick only). `tools/diff_analysis.py` (now with the Python's coach text on):
  0 differences over 1800 positions x 3 detail levels.
- The Monte-Carlo posterior (`beliefs.rs`: `signal_likelihood`, `play_weight`, `bayes_distribution` on `iq_common::pyrandom::PyRandom`): PyQt samples
  with an unseeded `random.Random()`, so the real window is random on both sides. The sampler consumes the stream in the same order and sums in the
  same order (CPython's compensated `sum`, `round(x, 3)` as the correctly rounded decimal), so with the same seed the Rust numbers equal the Python's
  exactly: the check seeds the Python (`rng=Random(seed)`) and compares the whole posterior (lengths in first-seen order, honours, every card, expected
  lengths), the Bayes percentages, Likely shape, the hint letters, the "≈n" lengths, the Beliefs page of each seat and the quiz's pick: 0 differences
  over 1900 positions (about 580 with a posterior). That is the end-to-end check: exact, not statistical. The window seeds from the position
  (`position_seed`: board number and cards played; `BIQ_ANALYSIS_SEED` overrides) so a repaint shows the same percentages (PyQt's jitter by a few
  points at every repaint).
- Beliefs page: the page of a hidden hand comes up under (South's: over) the hand while the hand is magnified; the magnified area is hand + page.
  The Quiz is the header's "Quiz" button; the question and its two seat buttons are on the line under the header. The calibration quiz's logic
  (`quiz.rs`) is checked on its pick and on scripted sessions' texts (summary, resolved lines).
- Session lessons (`lessons.rs`, `lessons_ui.rs`, `ui/lessons.slint`): `tools/diff_lessons.py`, 60 random sessions (117 contract lessons, 456 card lessons):
  0 differences. PyQt bug fixed in the Python: `BenBoardRun.to_dict` and the teams-match dict wrote a trick won by North as winner None (Seat.NORTH is 0:
  `if t.winner`); the guest of a closed-room sync then lost those winners. Lessons... is on the scoring table and on the match-end panel; the list is
  worked out on a thread and kept until the table changes.
- Check User Actions (`blunder.rs`): as PyQt (a call unlike the computer's, a card 1 or more tricks below the computer's own by 15-sample Monte-Carlo +
  double dummy; held, a box says why; the same call or card again goes through). The check runs on a thread. The box has Hint / Simulate both calls
  (calls only) / Cancel as PyQt's. Differences: the switch is Play > Check User Actions and `[teaching] check_user_actions` in bridge.toml (PyQt: Extras
  menu and the Preferences box, B-PREFER.CFG; the Rust Preferences page is not changed here); the test drivers run with it off (`BIQ_BLUNDER_CHECK=0`,
  set by `headless::install`).
- Double Dummy Analysis from the table position (`ddmid.rs`): the same solve as PyQt's View item (`engine.analyze_double_dummy`, already compared
  with the Python by `tools/diff_play_g.py`'s dd part). With a trick in progress the hands differ in size and libdds crashes PyQt's whole process
  (DD_SIZE_GUARD); the window asks to finish the trick. Mid-hand the numbers are libdds's for the cards that are left.

## The analysis view and Compare's what-if (Rust U8b)

`analysis.rs` ports `ui/teaching_view.py`; `tools/diff_analysis.py` compares every pane's text with the real TeachingView on random positions
(0 differences over 550 positions x 3 detail levels, three carding settings). Differences from the Python, all intended:

- Seat 0 and suit 0 are falsy in Python: with North declaring the Contract pane said "by ?", and in a spade contract the Coaching pane never gave the
  "an opponent still holds the master trump" tip (`if trump`, `if declarer`). Fixed in the Python (`is not None`) and in Rust.
- The Known column's green / red / dashed boxes (sure winner, loser, placed by deduction) are CSS `border` on inline spans, which Qt's rich text does not
  draw: PyQt shows only the gold master and the E / S / KO / arrow chips. Rust draws the boxes the legend describes (the dashed one solid).
- (U8c ported the posterior, the Beliefs page, the Coach note, the whole-deal plan, the narrator's Line and the Quiz; see the section above.) Not ported:
  the zoom selector (the numpad keys magnify a pane instead). Honour percentages without the posterior are the vacant-space ones, as PyQt's own fall-back.
- The header's choices (Detail, N/S and E/W carding, Smith) are buttons that step round their list and are kept in `~/.config/sgw/bridge.toml` ([analysis]);
  `put_table` keeps the other tables of that file ([match]) when either is written.
- Compare: the double-dummy numbers of the seat to play are a line under each room's hands (PyQt writes them on the cards); O / C / B and "Engine compare" as
  PyQt, the card line at the player's own pace (`BIQ_WHATIF_PAUSE_MS`, 700). `tools/diff_analysis.py` also compares the what-if line's numbers (branch value,
  every legal card's double-dummy tricks, the double-dummy card) with `backend/whatif_play.py`.

## The remaining dialogs (Rust U8d)

- Print Current Hand: `Seat.NORTH` is 0, so PyQt printed North's block of the diagram as "?" and a trick won by North as "?" (`if seat`, `if tr.winner`). Fixed in the Python
  (`is not None`) and in Rust.
- Compete or pass: `compete_quiz._SYM` had the key "N" but the pack writes the strain "NT", so answering any problem with a no-trump contract raised KeyError (17 of the 163
  problems of the pack on this machine). Fixed in the Python ("NT" key) and in Rust.
- Playing Strength and the lead / discard conventions of PyQt's Lead / Signals dialog are stored by PyQt and read by no engine code: not ported.
- Rust-only choice: Deal Filter searches by board number (Rust deals are a function of the number), keeping the board's own number, dealer and vulnerability.

## Test isolation, hover explanations, Evaluation of actions (Rust U9)

- Auto-explain on hover, Show HCP range, Show suit length: PyQt's Preferences has the three checkboxes but nothing reads them (not even saved), so its auction grid has no
  hover text and the bidding panel always shows both. Rust makes them work (`hover.rs`): a tip on every call of the auction grid (the panel's points, suit lengths and help),
  the two Convention switches take the HCP range / the suit lengths out of the tip and the panel, Auto-explain off removes the tips; kept in bridge.toml (`hover_explain`,
  `show_hcp`, `show_len`), all on by default as PyQt's boxes are.
- Bid meanings: `bid_descriptions` words a 2S overcall of 1NT as "NT 5+" (`suit.symbol() if suit else 'NT'`, and `Suit.SPADES` is 0, so falsy). Rust words it "S 5+"; the
  differential check corrects its expectation for that one case (4 of 14625 texts).
- Evaluation of actions: `DealAnalysisDialog._system_call` does `get_system(side_systems.for_seat(seat, None) or ...)`, but `for_seat` returns a BiddingSystem object once the
  sides are set (the game sets them whenever the two sides play different systems), and `get_system(<object>)` raises TypeError, which is swallowed: no call then ever got the
  system's own call, so the "System: ... " note never appeared in a live game. Rust compares every call with the system's own call. PyQt asks the local model for each verdict
  and lets the facts overrule it (`_dd_grade`, `_system_note`); Rust grades from the facts alone (no model words), the same rows, labels, markers and "System:" / "DD -n (best ...)"
  texts (`tools/diff_u9.py grades`).
- Tests: `biq_ui::testenv::isolate()` is the first line of every window test's `main`: HOME and the three XDG folders are a scratch folder, SGW_HOME / SGW_PLAN / SGW_LOBBY /
  SGW_CHILD (and the other child-role variables) are removed, and children inherit it; the real HOME stays in `BIQ_REAL_HOME` (`testenv::real_home()`) for pictures under ~/sgw/out.

## Variations, Bidding Systems, Hand Log, seat inference box, Lesson deck (Rust U10)

- Deal > Variations: `MainWindow._on_deal_variations` imports `ui.dialogs.deal_variations`, a module that does not exist anywhere in the tree (not in git history either):
  the menu entry raised ImportError. Rust has the feature (`u10.rs`): 6 hand swaps, 6 suit exchanges, 3 turns of the table, applied to the deal as dealt (PyQt would have
  mutated `board.hands`, which mid-play holds only the cards not yet played); dealer, vulnerability and board number kept, the auction restarted, PyQt's status words.
- Bidding Systems dialog: its Conventions tab (check boxes) and Load / Save file change only the dialog's own catalog: `_active_conventions`, which `_on_configure_systems`
  stores, is read by nothing in the program, so they are not ported (the N/S and E/W pickers, which are read, are). Its check-box names do not match the labels shown on the
  System tab ("Strong 2C" v "Strong 2♣", "Weak Two Bids" v "Weak Two Majors", "RKCB 3014" v "RKCB 0314"), so a ticked box never agreed with the list beside it.
- Hand Log: `_on_show_hand_log` falls back to a cached entry with the same BOARD NUMBER when the deal id differs, so after Variations / Repeat Deal / a second deal file the log
  showed the analysis of another deal. Rust keys the log by (board number, deal id) only.
- Seat inference boxes: `MainWindow.inference_boxes` binds the logical seats West and East to the physical west and east columns of the table, but the table turns for a
  person who does not play South (a LAN guest, a table plan), so each box then described the seat across the table from its column. Rust puts the boxes under the hidden
  hands at the screen's left and right (`infer.rs`); with South at the bottom this is PyQt's West / East. A hand that is face up (dummy down, Open All Hands) has no box.
- Lesson deck: `lesson_decks._SYSTEM_PREFIXES` offers the Acol / Benjamin / weak-notrump situations (`acol_*`, `s2_*`, `wnt_*`, `benj*`) only to systems whose name starts with
  "Acol", but the catalog's Acol system is "StandardAcol", so those 13 situations were offered to nobody (StandardAcol got 25 of 53, Rust gives 38; the French system is
  "StandardFrench", and the planner itself calls the `benj*` families French but PyQt's table files them under Acol: kept). Also, PyQt reads the planner from the developer tools
  folder (`BIQ_TOOLS_DIR`, not shipped: "Lesson decks are not available" on any other machine); Rust carries the 53 situations and the dealing itself (`lessondeck.rs`, on
  CPython's random bit for bit: `tools/diff_u10.py deck` deals 1,272 boards from 53 families and 6 seeds each, identical to the planner's).

## The small PyQt features (Rust U11)

Checked with `tools/diff_u11.py` (tables 119 items, convert 603 cases, record 300 positions / 10,369 cells and lines, export 200 boards / 659,646 bytes, help, config summary) and
`tests/u11_forms.rs`, `tests/u11_retry.rs`. Where PyQt's feature is read by nothing or is broken, this is what it did and what Rust does.

- Scoring Reference, Undertricks tab: two cells are wrong (redoubled, not vulnerable: 4 down shows 1400, the scoring engine and the laws say 1600; 5 down shows 1800, should be 2200).
  Rust fills every cell from the engine (`calculate_contract_score`). The other tables (IMP scale, trick scores, bonuses, suit breaks within half a point, HCP distribution, finesses)
  agree with the engine / exact counting. Probabilities, HCP tab: the seven rows from 31 HCP up print `0.0000%` (`f"{p:.4f}%"`); Rust prints them as `3.9e-6%`.
- Auction and Played Tricks (the Record): `_format_bid` tests `if suit:` and SPADES is 0, so every spade bid was drawn as `NT` (136 bids in 300 random auctions); a passed-out hand
  (four passes) is not "complete" to `_is_auction_complete` (it wants three passes after a bid), so a `?` kept asking for the next bidder. Rust draws the spade and shows no `?`.
  A pass is `-` as in PyQt (so is a cell before the dealer).
- Export HTML: `_render_board_html` prints `board.hands`, and card play empties them, so an exported finished board had four empty hands. Rust exports the deal as dealt (the HTML is
  PyQt's, byte for byte, with the hands from the original deal). It writes `~/sgw/Bridge/Export/export-NNN.html` (no file chooser).
- Remarks: the "Show remark at" boxes are read by nothing, the remark lives on the board object only (gone with the board), and Print Current Hand asks for
  `_remark_for_current_board`, a method that does not exist (the print never had a remark). Rust keeps a remark by deal id in `~/sgw/Bridge/remarks.txt`, shows it at the moments
  ticked (start, after bidding, after the lead, end of play: once each time the board reaches them) and puts it in the print (the box is ticked when there is one).
- Convert hand code / PBN: "PBN -> Code" does no check of the deal (a hand with 12 cards, a card twice: a number or an exception with no message); Rust says what is wrong. Code ->
  PBN reads only base 72; Rust also reads the older base-62 and hex ids, as Enter Deal does. "Load into table" always made board 1; Rust deals it as the next board.
- Preferences, Table and Game logging tabs: suit layout (SHDC / SHCD), "Swap North/South when North is declarer", card style, "Show played cards", "Highlight playable cards",
  log format, "Use Pavlicek deal numbers in logs" and animation speed are saved to B-PREFER.CFG and **read by nothing** in PyQt (`grep` finds no consumer; the log directory is a
  fixed label). Rust makes each work: suit order of a hand (`view::display_sorted`, also the arrow keys' order), card style (graphical, symbol, text), the gold frame on playable
  cards (a card stays playable with the frame off), played cards on the felt, North declaring turns the table so North is at the bottom (the person plays the declarer's hand
  from there; the next board starts at South), BDL and / or PBN written (`BoardLog::log_hand_with`; default both, as PyQt always wrote), `-` for the deal number when off, and a log
  folder (`prefs::log_dir`). Animation speed has nothing to move in either program (no card animation: the trick pause row is the only timing), so it is not offered.
- Save / Retrieve Configuration copy PyQt's three CONFIG files through a folder chooser; Rust saves the window's own settings (`[prefs]`, `[match]`, `[deal_filter]`) under a name in
  `~/sgw/Bridge/Configurations/NAME.toml` and retrieve applies them through the one writer (`prefs::write_block`). Check Configuration prints PyQt's summary of the live window.
- Window layout memory: PyQt keeps the dragged panels' places and the menu-bar choice in QSettings; Rust has neither (no draggable panels, no classic bar) and keeps the window's
  size and view in `[layout]` of bridge.toml.
- LAN host retry (`sgw_retry_host`): a seated guest that loses its host says "Lost <host>'s game. Trying again...", connects again every 3 s for 30 s asking for its seat (the
  host gives a seated guest the board as it is) and says "Back in <host>'s game."; only then does the table close, as it did at once before.
- Help Contents describes PyQt's flow bar (the bar at the top, the closed-room button, the ▾ menu); the Rust window has menus, so those lines are replaced (the lines about views,
  bids and cards are PyQt's, word for word). Bridge for Programmers is PyQt's Markdown, byte for byte, shown as text.
- Also found: PyQt's `_on_pair_tournament` and `_on_team_tournament` are Match control with a preset; "Other ways to play" is the Deal menu's last group here (Pairs and Teams
  tournament open Match control on matchpoints / IMPs).

## U13 (2 Dec): the last PyQt features that were missing or partial

- Computer Multiplay: the dialog's number of deals, "pause", "show analysis" and "log results" go into a settings dict that only the status line reads; PyQt starts one deal, switches Autoplay
  on and the next deals never come. Rust plays N boards (1-100) by itself, waits for Next deal when "pause" is on, drops the result screen when "show" is off, writes the board lines
  and the total to `~/sgw/Bridge/Multiplay/multiplay-NNN.txt` when "log" is on, and has a Stop entry.
- Explain last signal (Ctrl+Shift+S): the handler imports `backend.signal_explainer`, a module that is not in the program, so the key raised ImportError. Rust explains the last defensive
  card itself (attitude on partner's lead, count on declarer's, discards; standard or upside-down from Preferences) and says when the card is a lead, an honour or a ruff (no signal).
- Possible bids (Bid list): `_on_bid_list` is reached by no menu or key, its table is a fixed list of 15 generic calls whatever the system, and Select Bid does nothing. Rust lists every
  legal call with its points, lengths, alert and meaning in the bidder's own system (`describe_bid`), and Select Bid makes the call when it is the person's turn.
- LIN reader (`lin_reader.py`), ported as `u13_lin.rs`; 1248 random deals read identically. Two bugs fixed: the `md` tag's digit is the DEALER and the hands are listed S, W, N, E
  (PyQt takes the digit as the seat of the first hand, so every deal not dealt by South had its hands on the wrong seats); a board with an auction but no card play was scored as if
  the declarer took no trick, and its `rs` result (the only score such a board has) was never read once a contract was found. Rust uses the `rs` result, or leaves it unscored.
- Load closed-room database (LIN): `_attach_closed_room_run` pairs a run with the open row of the same board NUMBER and otherwise with the newest unpaired row, whatever deal that row
  holds (the Compare screen then showed two different deals). Rust pairs a run only with an open row of the same deal; any other run becomes a closed-room row of its own board number.
- Tournament file dialog (`TournamentFileDialog`): the picker offers `*.lin` and `*.ben` and counts LIN deals, but the deal-queue reader (`_load_deal_queue_from_file`) reads only .pbn
  and .bdl, so a LIN file chosen there loaded nothing. Rust reads .lin deal files (one deal per board; the closed table's copy is dropped; the file's dealer, vulnerability and result).
  The folder list, Up, the deal count and "first deal" are the file browser and Match control's Start-deal box; the file mask and the Read flag (Cards / Bids / Lead / Tricks, which the
  dialog itself says is advisory: the readers always load the full record) are read by nothing and are not offered.
- Bidding logs (Compare): the window showing both auctions is the Compare screen's two auction grids here; PyQt heads each with "Dealer / Vul / systems", taking dealer and
  vulnerability from the board NUMBER (wrong after Dealer and Vulnerability was changed). Rust adds the board's own dealer and vulnerability to each room's head line.
- Show bidding flowchart (Ctrl+Shift+I): PyQt pipes PlantUML text through the `plantuml` program (not part of a stand-alone package). Rust ports `flowchart_for` (the PlantUML text and the
  commentary are byte for byte the Python's on 600 positions) and draws the chart in the window: every question with the hand's answers and the call it ends at. PyQt's "early-stage
  placeholder" chart (any auction position without a chart: its root asks "Did partner open 1NT?" and a predicate that is always no) was first replaced by a plain statement and is now a real chart (FRI-c B-8, below).
- Bid Simulation: every candidate is scored as if the bidder declared it, so a Pass or Double of the opponents' contract was scored as our own contract (and an opponent's score read as
  ours), and a call that is not legal was simulated anyway. Rust makes the contract the one the call settles on (declarer = the first of that side to name the strain), reads the score from
  the bidder's side and offers only the legal calls. The other hands are random whatever the auction (as PyQt); every figure equals PyQt's worker on its opening-position cases (3819).
- MiniBridge: the three options ("Show HCP for all hands", "Automatically pick declarer by HCP", "Suggest contract based on HCP") are saved and read by nothing; round 1's announcement is
  never looked at. Rust makes them work (all four hands' points in the message; off = the person always declares; off = no Hint button) and shows the real points after round 1. The
  program's contract (`_minibridge_auto_contract`) is a port, equal on 4500 pairs.
- One-Player mode (U14b, `u14_one.rs`; was "not ported"): the program is given one hand (Deal > MiniBridge mode > One Player, the seat chosen there) and every other call and card is
  typed in as it is made at the table; dummy's hand is typed when it comes down. It is an input mode on the ordinary game, not a second game: the hands the program was not given are empty,
  a typed hand is the seat's `original` of 13 cards (that is what "known" means, so Undo needs nothing extra), and the computer's engine, which counts cards per seat, is given a snapshot with
  the unseen cards dealt into the empty hands (`game::fill_unknown_hands`: no information, the right counts; the engine plays no-peek and samples the hidden hands itself; an ordinary game
  is untouched). The person's seat is played by the person, or by the computer under Autoplay from the hand it knows; every other seat is entered, dummy's cards from dummy's own hand.
  The closed room, Claim and the double-dummy review need all four hands, so the first two are not offered and the third waits until the board is over (the hands are then known from
  the play and the board is logged as any other). PyQt facts: "Use player for simulation" is saved and read by nothing (here it allows or refuses Bid Simulation); the typed hand is never
  checked against the cards already seen (here a card another seat holds or played is refused, and a hand that lacks a card its seat played is refused); the dialog's own sentence says the
  engine "knows only this hand", but PyQt also makes every seat HUMAN, so there the person's seat is a hand-click seat as well.
- Bid meaning editor (U14b, `u14_rules.rs`; was "not ported"): PyQt saves `CONFIG/BIDRULE/<system>.json` and nothing reads it (and no menu reaches the dialog); the shipped catalogue is
  the default, read only. Here Bidding > Bid meanings opens the editor, which starts from the player's edit, else the shipped meaning, else a blank form; Save writes the player's own file
  `~/sgw/Bridge/BIDRULE/<system>.json` (PyQt's JSON shape, read back by PyQt's own Load) and the call is then explained with the player's words wherever a meaning is shown: the
  auction's hover tips, the bidding panel's history and available lists, the Possible bids list, the alert note (`bid_descriptions::set_overrides`; a call matches the key "2C over 1NT",
  "1NT over 1D" / "1D response 1NT", "4NT over 4-level", or the plain call when it opens; a double is matched anywhere). The bidder's own choices are NOT changed: the dialog says so, and
  the test plays the same hand with an absurd edit of 1NT. The rule language is checked as PyQt checks it (`bid_dependency::parse_dependencies`, equal to Python on 3263 texts). PyQt
  bug: its save keys an entry by the bid field, but the shipped files have 48 keys that differ from their bid field ("2C over 1NT" v "2C"), so editing one would overwrite the plain call;
  Rust keys by the catalogue key. The rule box is one line, rules separated by `;` (PyQt: one per line).
- Lead / Signals N/S and E/W (U14b, `u14_lead.rs`; was "not ported"): the choices are saved per side in bridge.toml (`[lead_signals_ns]`, `[lead_signals_ew]`), loaded back (PyQt's `_load_settings`
  set every control to its default and `_save_settings` wrote one fixed string whatever was chosen) and wired into the computer: opening leads (`native_lead::LeadConv`: ace or king from
  AK, king or queen from KQ, the small-card rule: fourth best / third-fifth / second-fourth / top of nothing, no-trump attitude (lowest), MUD) for the opening leader's side, also when the computer
  reads a lead; attitude and count signals standard or upside-down per side (`signals::set_side_conventions`, for the computer's own signals and for the partner signals it reads; "Explain last
  signal" follows the defender's side, attitude and count apart). The dialog and Preferences' carding (and the signalling convention) agree instead of keeping two copies: saving a side sets that
  side's carding preset (attitude + Lavinthal choice; attitude and count that differ follow the attitude), and changing carding or the convention in Preferences sets the dialog's choices.
  With the dialog never saved nothing is stored and the computer plays as before (the defaults of every convention are the engine's own rule; the loop check is 0 differences). Not modelled by the
  engine, said in the dialog: suit-preference signals, the discard methods (Attitude, Lavinthal, Odd-Even, Revolving: the computer discards by its own rule), later discards. PyQt bug: its label
  "3rd/5th (3rd from odd, 5th from even)" is the wrong way round (third best from an EVEN number of cards, fifth from an odd one); Rust has the usual rule and label. Playing Strength is still not
  ported (stored and read by no engine code; the Preferences page has the real play switches).

## SGW2 play-test fixes (2026-12-02)

- FRI-a B-9: a player never reads "Precision90M": `bidding_systems::display_name` / `display_text` are the one place; the status line,
  menus, Compare headers, dialogs, printouts, bid-meaning editor, flowchart titles and warnings use them. The id stays in settings,
  files, logs and the network protocol. Test `tests/precision_name.rs` walks every visible text of the window (Slint testing API,
  `tests/common/walk.rs`; `build.rs` now compiles the Slint debug info for it) after the board, 21 dialogs, the finished board and Compare.
- FRI-a B-11: the board-finished dialog's six buttons ran off its right edge: two rows of three now, with their keys in the labels.
  Test `tests/dialog_fit.rs`: every button inside the dialog and the window at 8 sizes from 1000 x 700 to 1920 x 1080, AI button on and off.
- FRI-a B-10: the Record (Auction and Played Tricks) shows every suit symbol in its suit colour (the table's; the legacy two-colour
  switch respected), still monospaced and aligned (`TextOverlay.rich`). Test `tests/record_colors.rs` reads the span colours and the
  layout (all runs touch, one width per character) at three sizes.
- FRI-a B-4: Analysis numpad 1-9 / F1-F9 magnify exactly their own pane (numpad 8 showed North plus half of "Beliefs: North"). A hidden
  hand's Beliefs page now has its own key: B while the hand is magnified shows the page alone. Test `tests/analysis_zoom.rs` (144 key
  presses, 8 sizes: the shown rectangle is the pane, inside the window, touching no other pane; the same key or Esc returns).
- FRI-a B-2: biq itself accepts a lone person at any seat; no program fault found (the lobby's fault is the suite's). Test
  `tests/solo_seat.rs`: for N, E, S and W, `seating::from_plan` and the real start path (`run_start_action(ApplyPlan)`), one whole board
  each: dealt, the person bids and plays that seat (and the partner's cards when their side declares).
- FRI-a B-5: keyboard shortcuts. Every menu heading and item has an underlined letter (`mnemonics.rs`: unique per menu, chosen by a
  matching so late items still get one); Alt + a heading's letter opens that menu, an item's letter runs it. A menu cannot have more
  items than letters, so the two sides' system lists moved to a new Systems menu and the teaching extras to a new Tools menu. Autoplay
  Ctrl+A, Review Ctrl+R, Scores Ctrl+M, Hint (AI) Ctrl+I (a key does nothing while its menu item is greyed out); Next deal, Next card, Hint,
  Undo, Claim, Evaluate, Compare, DD review keep theirs; every bottom-bar button and flow chip shows its key in a tip, the finished-board
  dialog in its labels; the Keys list (Ctrl+/) says all this. Also fixed: "Lead & signals" lost its "&" in the menu. All windows of a
  network table have the same keys (they are the window's own). Test `tests/keys_menus.rs` (98 items, plain and hosted table).
- FRI-a A-1 (Bridge): text size 80 to 160 percent: Ctrl+Plus, Ctrl+Minus, Ctrl+0 and File > Larger text / Smaller text / Normal text size;
  kept in bridge.toml (`[display] font_scale`). The window's scale factor is the system's times the text size, so text, cards and
  dialogs grow together and the layout reflows; the size in use is limited by the window (`min(choice, width / 1000, height / 700)`: the
  layout needs 1000 x 700 logical pixels, so the smallest window stays at 100 percent and the status line says so). Test
  `tests/text_size.rs`: keys, limits, saved value, and at 80 and 160 percent in 1000 x 700 and 1920 x 1080 every text of the window
  inside the window, whole boards played at three extremes.

- B-1 (play-test, 1719 image): with a suite table plan (the person at one seat, the computer at the other three) a computer partner
  played its own cards, so when it won the contract the computer played declarer and dummy: all four hands, and the person, as dummy,
  saw no partner's hand. The lobby's default plan seats the person at North, where the swap-N/S rescue (South only) does not reach.
  Now a computer partner's cards are the person's whenever their side declares (`seating::from_plan`), as the PyQt single-player table
  does; a partner who is a person of their own (another monitor, a network seat) still plays their own cards (PyQt's
  `network_controller` rule, unchanged). Test: `tests/b1_partner.rs`, the person at N, E, S and W, 26 cards of declarer and dummy.
- U14a (PO rule: never leave a human out of the card play unnecessarily). The Preferences switch (key `swap_ns` in bridge.toml, read
  from B-PREFER.CFG as before) now says "When your computer partner declares, turn the table so you play the declarer's hand from
  the bottom" and works at every seat, not only South to North: with the switch on, when the person's COMPUTER partner declares the
  table turns so the declarer's hand is at the bottom for that board (`u11::turn_for_declarer`; the person's seat for the next board
  is unchanged); with it off the table stays and the person still plays both hands. When the partner is a person (a pad on this
  monitor, another monitor's window, a network seat) nothing turns and nothing changes: one of the two is dummy, as in real bridge.
  Network tables (new; PyQt lets the computer partner play its own cards, so the person sits out): a person whose partner seat is the
  computer plays declarer's and dummy's cards when that partner declares, host's own player and guest alike. The host
  (`HostTable::controller`) gives the dummy's person both hands and sends a guest the declarer's hand in a dummy reveal with the extra
  key `for_partner`; the host does not play for the computer. Wire compatibility: the guest's connect_request carries an extra
  key `impl: "rust"` (the Python code ignores unknown keys) and the reveal goes only to such guests, so a Python guest at a Rust host
  keeps PyQt's rule (its computer partner plays), and a Rust guest at a Python host too. U15: at Rust network tables the person's window turns too (switch on): the declarer's hand is at the bottom for that board, in that window only (host: `HostTable::partner_declares`; guest: `GuestTable::swap`, set when the declarer's hand arrives); no wire message changes, the next board is back at the person's seat. Test: `net_partner` (d).
  Tests: `tests/b1_partner.rs` (switch on and off at N, E, S, W; partner on a pad and on another monitor), `tests/net_partner.rs`
  (guest at East with the computer at West, host's player at South with the computer at North, two people as partners).
- Learned models in a package: the declarer model (`s15/decl_infer.npz`) and the discard model (`s25/disc_model.npz`) were looked up
  only under `~/bridge_data/learned_infer` (as PyQt's modules do), never in the learned-models folder the window names
  (`BIQ_LEARNED_INFER_DIR`: the package's `usr/share/sgw/FRI/bridge_data/learned_infer`), so a package shipped them and never loaded
  them. They now come from that folder (`learned_infer::root_dir`). Test: `biq_core/tests/learned_paths.rs`.
- B-8 (FRI-c, play-test picture 29): Bidding > Show bidding flowchart showed PyQt's "early-stage placeholder" chart in most auction positions (365 of 600
  positions in U13's count: PyQt has charts only for an opening bid, the first answer to 1NT, a strong 1C and a 1D opening; everywhere else it prints a
  fixed tree whose two questions are never "yes" and whose leaf is always "Bid new suit / NT response"). The Rust window never shows that tree: it draws
  boxes and arrows (`ui/flow.slint`, `flowtree.rs`, `flow_ui.rs`), one screen per call of the person's seat (Earlier call / Later call; during and after the
  play, the whole auction's path). Positions PyQt has a chart for show PyQt's own questions (the entries of `u13_flow`, the answers of the hand, the entry the
  hand ends in in colour). Every other position shows a tree READ OUT OF THE BIDDER: the bidder is rules in code, not a table, so there is no stored tree to
  print; the chart asks the real rules (`decide_bid`) for the call of 700 sample hands at that position, learns a small question tree over what a player counts
  (HCP, the four suit lengths, the longest suit, balanced) that reproduces those calls, and walks the hand through it. The tree states its fit ("the
  questions give the same call for 83% of the sample hands") and the hand's own call (the bidder's `get_bid`, with its reason) is shown at the end; where the
  bidder's simulation check changed the rules' call (competitive auctions only) the box says so. The placeholder's text and commentary are gone
  (`Flow.generic`), so `tools/diff_u13.py flow` differs from PyQt on exactly those positions, by design. Test: `tests/fri_flow.rs`.
- B-12 (FRI-c, picture 32): the Compare screen lists, under each room, the cards that cost tricks against double dummy ("Trick 5, East: D2 (cost 1 trick)";
  "No double-dummy errors." when there are none; the list is the DD review's own `dd_cards::tricks_lost`, the same errors the DD review dialog lists).
  A click on an entry sets THAT room's board to the moment the card was played (the card is on the table and boxed in yellow, the entry marked); the other
  room stays where it is, the Card / Trick keys then move each room from its own place and Home / End bring them together; "Play on" of a room starts at that
  room's own place. Test: `tests/fri_compare.rs`.

- B-6 (play-test, pictures 28 and 30: "play H2" looked wrong, North held the last heart). What is true on board #797 (East defending 3NT,
  East on lead after trick 4): with all four hands known every lead leaves East-West 4 tricks (no card beats 3NT, and H2 gives North no
  tenth trick); single dummy, the HJ is with West or North, H2 beats 3NT in every layout where West holds it and in many where North does,
  and over 500 layouts in 403 against 376 for the next card (spades). So H2 was right. What was wrong: the Monte-Carlo search scores a card
  by the AVERAGE tricks, which counts a lost overtrick like a lost setting trick, so near-equal cards (H2, S4, S9 here) were picked by the
  signalling tie-break and by sampling noise (60 layouts): over 500 layouts the plain search prefers S4 (1.03 tricks against 1.01) while H2
  sets more often. The Hint (a person's request only; the computer's own play is unchanged, the loop check stays at 0 differences) now
  samples 500 layouts (`hint_why::HINT_LAYOUTS`, a thread-local override in `nopeek`), scores every card in IMPs against the contract made
  exactly (a set is worth more to a defender, the contract to a declarer, than overtricks), keeps the engine's card unless another is worth
  0.15 IMP more, and SAYS WHY in plain words from the search's own counts: how many layouts the card beats (makes) the contract in, the
  unseen card whose owner splits the layouts most (preferring the suit played) with the counts for each holder, the best card of each other
  suit, and what the figures rest on. No language model is involved. The Hint opens a window with the whole text (the status line cut it
  off). Tests: `biq_core/tests/hint_why.rs` (synthetic records: a set beats the average, the contract beats an overtrick, ties keep the
  engine's card), `tests/fri_b6.rs` (the PO's board: the truth with all hands known, the counts recomputed from the raw layouts, 6 asks all
  H2; 49 hints on 7 other boards, counts and scores consistent).
- B-3 / B-7 (Hint should also offer the model's detailed strategy plan with flow diagrams, as the PyQt AI analysis does). Hint (AI) and the
  Hint window's "Detailed plan ..." button now ask the local model for a plan: the engine's recommendation and reason first, then a plan
  that starts with it and branches on what happens, drawn as boxes and arrows in the window (`plan.rs`, `ui/plan.slint`; PyQt pipes
  PlantUML to a system `plantuml` program, which a stand-alone package cannot rely on). The model gets the facts the engine computed (the
  hands the person may see, the auction with its meanings, tricks so far, what the side needs, the unseen cards, the sampled counts of the
  candidate cards, the engine's reason) and only orders and explains; the first step is fixed to the engine's card or call. The answer is
  JSON (numbered steps, branches "when ... go to step k"); it is checked (schema, ids 1..n, branches only forward, every step reached, step 1
  names the engine's move, no action plays a card already played) and fed back to the model up to three asks, as the other AI features do.
  A plan that never fits falls back to text: the engine's recommendation with its reason and any readable steps of the reply (a refusal is
  not shown). It runs on the AI worker with the thinking box and Cancel; a "Show as text" switch lists the same plan as numbered text. Also
  fixed: a cancelled run's late callback could end a newer run of the same board. Tests: `tests/fri_b7_plan.rs` (canned model answers: good,
  six kinds of refused plan, broken JSON, refusal, no model, Cancel, a bidding plan, the drawing's geometry, the prompt's facts and no
  hidden hand), `tests/fri_b_window.rs` (through the window, with pictures in ~/sgw/out/fri_shots/).
- FRI-d (the Hint's layouts and the bidder's two calls; tests `tests/fri_d.rs`, `tests/fri_d_bid.rs`):
  1. The Hint drew its 500 layouts from the shared random stream, which moves on at every draw anywhere in the program, so two asks of the
     same position gave different layouts (board 797, 20 asks: the HJ with West in 158..207 of 500, H2 beating 3NT in 376..411). The
     "swing" from 312/188 to 183/317 was the same split read from the other side (West 188 / 183): sampling noise, not a constraint applied
     on some asks only. Now the Hint seeds its own stream from the position (the seat's cards, auction, contract, cards played:
     `nopeek::decision_seed`), so a repeat ask is identical (10/10 identical texts); over 10 different seeds the HJ split spreads 6.2 points
     and the chosen card's beat-count 3.4 points (H2 every time). The text gives the share and its 95% margin ("about 75% of the layouts
     consistent with what you have seen, give or take 4 points"). Only the Hint is seeded (`BIQ_HINT_SEED=0` restores the shared stream);
     the computer's play never goes through it, so `diff_game_loop.py` is unaffected.
  2. FRI-c's "4H on one ask, Pass on another" (auction 154, StandardFrench) is not intended randomness: the bidder's current system was a
     process-wide variable, and a second thread bidding another system (the window's chart worker beside a computer call) swapped the
     rules mid-call. With nothing else running the call is Pass every time (40/40). Fix BIDDER_THREAD_SYSTEM (switch off with
     `BIQ_RS_FIXES_OFF=BIDDER_THREAD_SYSTEM`). Other process-wide bidder state with the same hazard (side systems, play system, alert
     cache) is only written when a game starts and is left alone.

## SGW backlog fixes (2026-12-07)

- Bridge 44 (Compare with a pad: the buttons were hidden under the pad key bar and nothing was lit; PO 12-06, picture 95). The key
  bar is drawn over the window's foot, and every full-window screen (Compare, Scores, the bidding flow, the what-if screen, Evaluation
  of actions, Lessons) took the whole window height, so their bottom button row lay under it. Now the window keeps the bar's strip
  (`pad-bar-h`) and those screens stop above it (with `y: 0`: a screen shorter than the window would otherwise be centred and still
  reach under the bar); the review panel cannot be dragged under it; the table's bottom bar reserves it as before. When the bar's
  commands do not fit one row at the window's width it takes two rows and reserves both (`pad::split_rows`; at 1000 x 700 and at the
  largest text size). Compare's buttons go to two rows when one row does not fit. The pad's place on Compare is a chip in the pad's
  orange round "Card n/52  Trick n/13"; each step of the d-pad or left stick lights the matching button (Card >, Trick >>, < Card,
  << Trick, |<, >|) and the chip for 0.7 s (`pad::cmp_flash`). The bar names what moves: "D-pad / left stick: left/right a card,
  up/down a trick", and "L3 + R3: pick any button" (R3 alone does nothing on this screen; it opens the pick board together with L3).
  Test `biq_ui/tests/cmp_pad.rs`: the table, Compare and Scores buttons all above the bar at 1920 x 1080, 1000 x 700 and 1200 x 750
  logical (160 % text); the stick's steps light the right button and move the place line; the light goes out. Pictures in
  BIQ_TEST_SHOTS (b44_*.png).
- Bridge 49 ("Simulate both calls" said "about the same" for biq's 4H against the person's 3D; PO 12-06, picture 99). The seats were
  right, and so was the verdict: on board 714 (dealer E) the box was North's, at North's second turn after Pass Pass Pass 1H Pass 2NT
  Pass (biq's 4H is the computer's call there, and the 12-06 figures, "4H by N 100%", are reproduced). After North's 3D the rules bid
  on 3D Pass 4H (South) Pass Pass Pass, so both calls end in 4H by North on every deal and score the same; 3D is not the final
  contract. What was wrong is that the box showed only the contracts and an "about the same", never the auctions, so it read as if the
  3D part score had been compared with the game. Now the comparison (`biq_ui/src/simboth.rs`, on biq_core's own layouts, rules,
  scoring and IMP table) keeps each branch's whole auction and the box says who calls, each branch's contracts with shares and make
  rates, the average score for the caller's side and the commonest auction from the call on; when both calls end in the same contract
  on every deal it says so in words (0 IMP, "the difference is only in how the auction gets there") instead of "about the same". It
  also refuses, instead of simulating from the wrong place, a call checked for a seat whose turn it is not, an auction not in turn from
  the dealer, a call that is not legal there, or a hand of other than 13 cards; the continuation's next seat comes from the auction's
  position. No biq_core line changed. Test `biq_ui/tests/sim_both.rs` (board 714): North 4H vs Pass end in different contracts on
  32 of 32 deals (4H by N against 2NT by S), -7.2 IMP per deal; North 4H vs 3D end in the same contract on all deals and the text
  says so with both auctions; East Pass vs 3D differ on 28 of 32 deals, -13.1 IMP, every diamond contract after East's 3D is E/W's;
  East's call at North's turn is refused.

## Couch play fixes (2026-12-07, backlog 41, 43, 45)

- COUCH-41 (picture 93): the pad player could not answer the "Possible bidding blunder" box: the box was not a pad context, so the pad
  kept driving the bidding box under it and the key bar kept the bidding keys. Now the box is one (`pad::Ctx::Blunder`): the frame starts
  on Hint, the d-pad / stick moves it over Hint / Simulate both calls / Cancel, A presses the framed button, B is Cancel, and the key bar
  shows exactly these keys. The end-of-board box takes the d-pad too (frame on Ready / Next deal first, A presses the framed button:
  Compare, Review, DD review and AI analysis were out of the pad's reach before; X review, Y compare, B close stay). Preferences and the
  other panels with no pad controls (flowchart, lessons, evaluation of actions, plan, what-if, report and form pages) were "Busy" or not
  pad contexts at all: B now closes them instead of the pad moving the table underneath. The frame is drawn in the seat's colour (the
  dialog's owner). Each player has their own window and process, so a dialog belongs to the window of the player whose call raised it and
  only that window's pad (or keyboard) answers it. Test `tests/couch_next.rs` (forced box in the pad copy: frame on Hint, right right
  left = Simulate, Cancel, Simulate; B closes without calling; A on Hint presses Hint; the host window never shows the box).
- COUCH-43 (picture 94): the guest's end-of-board box said "Double-dummy table failed: ... this window did not see them all" and "Not
  logged here". A claimed board ends with cards the guest never saw, and the guest summed the board up at its last card, before the host's
  board_complete. Now the host's board_complete carries the whole deal (`deal`: every seat's 13 cards; public once play is over; older
  guests ignore it) and where the host logs the board (`logged_to`, the host makes its log when it deals). The guest fills the hands it
  did not hold (`GuestTable::take_deal`), waits for board_complete before the summary, never logs a board itself (one log per board, the
  host's) and says "Logged by the host to ...". The summary, double-dummy table, par, Compare (the closed room now matches the deal),
  DD review and AI analysis all use the whole deal. `BIQ_COUCH_OFF=deal` sends the old message (tests).
- COUCH-45 (both windows gone at the next board): not reproduced. The test plays deal #492 and starts the next board in all three orders
  (guest Ready then host Ctrl+N 3 s later, host first, host's Ready button): both windows stay and both get board 2, with and without
  COUCH-43. The PO's files say the host's window ended through its normal close path, not a panic: its match score sheet
  (`match-006.qss`, written only after the event loop returns) and the model keep-warm release are both at 15:01:01, and a host that
  closes stops its copies, so the copy went with it. No code path that Ctrl+N reaches ends the event loop. Changes so the next time
  leaves evidence and no window goes without a word: every normal end writes a line to `~/.cache/sgw/bridgeiq_exit.log` (why: a quit
  command, else "the window was closed"; the last key; hosting or guest, board, phase, copies); a panic of the window's thread writes
  `~/.cache/sgw/bridgeiq_crash_<who>.log` with a backtrace; a copy's messages go to `~/.cache/sgw/bridgeiq_seatN.log` (they went to the
  host's terminal, so the seat log was empty); a copy whose host is lost keeps its window, scores and the "Connection lost" message until
  its player closes the box (it quit 1.5 s later); the host says when a player leaves ("... has left the table: the computer plays that
  seat from now on. The scores are kept."), in a box when it was a copy of this computer.

## Board-log format (2026-12-07, backlog 15, phase 1)

- Bridge 15 (the board logs had a whole-deal code the format they imitated does not have, so they were not compatible with it
  anyway; PO 12-05). The log is now the game's own readable format, `log-NNN.sgw` ("DOCTYPE: SGW 0.5", `biq_core/src/sgw.rs`,
  described in `docs/sgw-format.md`): a "how to read this file" header; each pair's system, leads and signals in plain words; per
  board the room and who sat where, a hand diagram with high-card points, the auction as a West / North / East / South table with
  alerts and the meaning of each computer call, suit symbols everywhere (`♠Q`, `4♠`, `3NT`), each trick with its winner and the
  running trick count, result and North-South score, the coach's commentary, analysis, verdict and double-dummy notes in their own
  labelled sections, and the deal code (decoding documented). The double-dummy table is not in the log: the game solves it after
  the board is logged, and no solve was added for the log. The game reads `.sgw` as well as `.bdl` and `.pbn` (deal files, Match
  control, Previous Log Files); log numbers stay free across the old `.bdl` and new `.sgw` files. Preferences' Log format: "The
  game's own format (.sgw) and PBN" / ".sgw only" / "PBN only" (the old "bdl" value reads as ".sgw only"); "Use ... deal numbers"
  is now "Write the deal code in the logs". Converters between `.sgw` and `.bdl` / `.pbn`, both ways: `biq_core::sgw`
  (`convert_text`, `convert_file`) and the `sgw_convert` program (`cargo run -p biq_core --bin sgw_convert -- IN OUT`). `.bdl`
  drops the auction and the player names; `.pbn` keeps everything. The AI analysis prompt still shows the board in the old BDL
  layout (it is text for the model, not a file). Tests: `biq_core/tests/sgw_convert.rs` (board 947 from a copy of the annotated
  file, round trips sgw -> pbn -> sgw and sgw -> bdl -> sgw, a game log's .bdl and .pbn), `biq_ui/tests/board_log.rs`.

## The point grid and the Alt keys (2026-12-07, backlog 46 phase 2, 19a)

- GRID-46 (pictures 98 and 101): Bridge had its own older two-level pick board: it began under the menu bar (the menus could not be
  reached), its points were only Bridge's own list (the bidding box, the legal cards, the bottom bar), so cell 7 said "Nothing to click
  here" over the flow bar's buttons and the end-of-board box's Compare (Ctrl+3) could not be chosen. Bridge now uses the suite's point
  grid (`iq_pad::grid` through the shared `Dispatcher::new_pointing`): R3 opens it over the whole window, the right stick points at a
  cell, the d-pad (or LB / RB) steps through the points there, A clicks, L3 a 3x3 grid inside the cell, B one level back, R3 closes; a
  joystick opens it with Back then A. The points are everything the mouse can click (`iq_ui::pointscan`) plus Bridge's own calls,
  cards and buttons (`padlayer::grid_points_of`), with Bridge's corrections: the rows of an open menu are moved under their heading
  (the scan gives a popup's rows at the popup's own origin), a card's whole face is not a point (its middle lies under the next card;
  the legal cards are Bridge's own points, the visible part of each), what lies under the end-of-board box or the bidding box is
  dropped, and a box's own catch-all (a click guard holding the box's buttons) is not a control. The grid is drawn over everything
  (`pad-grid-rings`); the pad key bar says "R3 point", and the grid's keys and the chosen point while it is open. The lobby has the
  grid too (`iq_ui::pointpad::WindowGrid`). The right stick reaches the window (`GilrsPads::with_right_stick`).
- MENU-KEEP: every refresh of the window put a new model in the menu bar, which rebuilt the headings and closed an open menu: a
  menu opened with the mouse closed as soon as the computer bid or played, and one opened by the grid closed at once. The rows now
  change in place.
- ALT-19a (PO 12-05): Alt + an underlined letter on everything clickable, not only the menus: the flow bar, the view chips, the
  bottom bar, the bidding box (Pass, X, XX, Alert), the end-of-board box, Compare, the blunder box, Preferences and the other boxes
  (`altkeys.rs`, `ui/mn.slint`). The letters are given among what can be clicked at the moment (the same scan as the grid: a box that
  covers the window has only its own), with the menu headings' letters fixed (also under a box, unless its buttons need them), by the suite's unique-letter rule
  (`iq_pad::menu::assign`); a greyed button takes no letter until it can be used (the table has about thirty buttons and headings,
  more than the alphabet). Alt + the letter clicks the button as the mouse would. Compare's |< and >| became "|< First" and
  "Last >|" (a letter needs a word). XX shares its only letter with X: it has a letter only when X is greyed.
- WIN-13 (item 13): a window or full screen, as in every game of the suite (`iq_ui::winmode`, kept in `sgw/window_bridge`): F11
  switches full screen (on the monitor the window is on) and a window at any time, whatever box is open; View > Full screen does the
  same and View > Window size steps through Remember last size, 1280 x 720, 1600 x 900 and 1920 x 1080; Preferences has both rows
  at the top ("Window and text"). The pad reaches them through Start (the command palette); a guest's pad menu has Full screen. A
  window the lobby put on a monitor of its own is a seat: the saved choice is not applied to it and nothing is saved from it. The
  window size kept in bridge.toml ([layout]) is now taken in the system's pixels: it was taken at the text size, so a window closed
  at 140 percent came back smaller at each start (and a full screen's size is no longer kept as the window's).
- TEXT-14 (item 14): the text size reaches "Try another card" and "Try another call" (the PO's example: their text was small and
  could not be made larger in a normal window, because the text size is limited by the table's smallest layout, 1000 x 700). While
  that screen is up the text grows to the chosen size down to a 760 x 500 layout (at 160 percent in a 1400 x 860 window; the table
  under it gets its own size back when it closes); its cards wrap to the width and the part above its buttons scrolls instead of
  running into them, the buttons stay at the bottom. The other boxes (Compare, Record, Hint, Preferences ...) take the window's text
  size and stay within it. Preferences has a text size stepper (Smaller text / Larger text, with the size), View has the text size
  items (moved from File, which was taller than the window at a large text size), and "make it larger" now also names F11. The
  hands in "Try another card" showed every suit symbol in white: each symbol is now drawn in its suit's colour.
- IO-15 (item 15, phase 2): File > Import a board log (.bdl, .pbn) and File > Export a board log (.bdl, .pbn) call the converters
  of `biq_core::sgw` through the game's file browser. Import: choose a .bdl or PBN (Portable Bridge Notation) file, then where the
  game's own format (.sgw) goes (a free name next to it is proposed); a name that is there is replaced only after "Replace it?",
  and the report offers "Open it" (its deals, as File > Open Deal File). Export: the current log is picked already (Open exports it,
  any other log is a click away), then the .pbn or .bdl name. A file that is not a board log, or an empty one, says so in plain
  words and the browser stays open. Test: tests/window_text_io.rs (also items 13 and 14, with pictures).

## Generic name for the computer player (2026-12-08)

- NAME-BIQ: the player text called the computer player by the program's short internal name ("biq recommends: bid 1♠",
  "W: biq", "biq's call scores better on these hands", "+ = biq's"). Player text uses generic wording, so it now says "the
  computer" in sentences ("The computer recommends: bid …", "The computer could not choose a card here.", "the computer's call
  scores better on these hands", "You call for N; the computer for the others."), "Computer" in the seat label ("W: Computer",
  as before the play) and "Other hands: computer"; the Try-another-card trick tag is "comp." (the trick box is narrow) and the
  carding choice in the analysis view is "As the computer plays" (as in Preferences). The model prompts (Hint (AI), the plan
  and the end-of-hand analysis) say "the computer's recommendation" / "the computer's reads", since the model's answer is shown
  to the player and repeats the prompt's words; the answer key `agree_with_biq` is unchanged. Code names, files, settings
  values, logs and the smoke line on stderr keep the internal name. The tests that compare with the old Python program's text
  (biq_core tests/ai_analysis.rs, biq_ui tests/analysis_view.rs quiz) map the old word in the comparison. Still open, in the
  bidding/play code another branch edits: bidder/reason_text.rs ("chosen by simulation: biq dealt …"), bidder/bid_sim.rs
  (the call comparison text) and play/signal_trust.rs (the signal-trust messages).

## Book knowledge in the AI analysis (2026-12-08, backlog item 2)

- BOOKS-BRIDGE: the end-of-board AI analysis (and the AI comparison of two rooms) now carries distilled bridge book knowledge,
  through the suite's shared `iq_books` crate (by path, as Kramnik Chess, Poker and Go). `biq_ui/src/ai_books.rs` reads the
  facts the analysis already computes (contract level and strain, made or down, the solver's lost tricks by declaring side,
  defence and opening lead, calls that differ from the system's own call, both sides bidding, the second table's IMPs) into a
  situation; the prompt gets the whole framework, the reference sections whose headings fit (cap 3000 tokens) and at most two
  culture entries whose tags fit, with the culture file's rules of use (no fitting tag: no culture text), between the facts and
  the QUESTION. The entries used go on the program run's recently used list, so the next board gets others. The checked answer
  is cached (`~/.cache/sgw/analysis/bridge`, key over the prompt without the background, the book files, the prompt version and
  the model as the Online/Local setting gives it): the same board asked again answers without a model call. Data:
  `rust/data/books/bridge/{framework,reference,culture}.md` only (culture.md with company, product, publisher, newspaper,
  hotel and club names replaced by generic words); `pack_appdir.sh` puts them in `usr/share/sgw/books/bridge`. No book folder:
  the prompt is exactly the old one and nothing is cached. Hint (AI) and the strategy plan are unchanged. Tests:
  `biq_ui/tests/ai_books.rs` (stub server only), `biq_core/tests/book_names.rs` (the hashed name guard, the folder's files).

## Misleading-signal warning (2026-12-08, backlog item 71)

- SIGNAL-WARN: when the person defends and is about to play a card that tells partner something false about the hand, a box
  says what the card tells partner and what the hand says, with "Play it anyway" and "Choose another card" (nothing is played
  until one is chosen). Judged moments: following partner's lead (attitude) and declarer's or dummy's lead (count), both the
  first time the suit is led and never in trumps; the first discard (attitude, suit-preference or odd-even discards; suit
  preference at no-trump is read as attitude, revolving discards are not judged); leading a suit partner has shown out of in a
  trump contract while partner may still ruff (suit preference: high asks for the higher-ranking of the two other side suits,
  reversed when the side agreed reverse suit preference). A card is high or low within its own holding (the lowest card is low,
  the highest from nine down is high, a card between says nothing definite); a suit is wanted when the hand holds an honour in
  it. Never warned: the only legal card, a singleton, a ruff, an honour or a ten (an attempt to win, an overtake, an unblock or
  an honour-showing play), a card that beats the card winning the trick, a card no other legal card would correct, signals
  off, the computer's cards, declarer's and dummy's cards. The agreement is the side's Lead / Signals choices when saved, else
  its Preferences carding row. Preferences > Defensive signalling > "Warn before a misleading signal" (on by default, `sig_warn`
  in `[prefs]` of bridge.toml). The box is the blunder check's box with its own two buttons (the pad frame starts on "Choose another card", unlike the blunder box, so a stray A press never commits the card; pad: A presses, B is "Choose
  another card"; Alt letters and the point grid as every box); the classifier is `biq_ui/src/sigwarn.rs`, biq_core play is
  unchanged. Tests: `sigwarn` unit tests in the biq_ui library (attitude, count, first discard, suit preference: each with the
  warned card and the forced, singleton, all-alike, overtake / unblock, signals-off and computer cases), `biq_ui/tests/sigwarn.rs`
  (the box through the window: both buttons by pad, the trick unchanged after "Choose another card", the switch off). The
  scripted drivers of the tests play without it, as without the blunder check: `headless::install` sets BIQ_SIGNAL_WARN=0
  unless a test sets it.
- SIGNAL-WARN-2 (2026-12-11, the PO: "I encouraged partner's lead with a high spot card from a weak suit; the analysis labelled it
  'false' but no warning came"): the box now asks the analysis itself. `analysis::pending_read` gives the read the Signals panel
  (Ctrl+2) will give the card once its trick is complete (the trick finished with stand-in cards), and the box comes up exactly
  when that read is "false" (attitude, count, trump echo, Smith echo, attitude / suit-preference discards, ruff-return leads), with
  the panel's carding (Preferences carding per side, Smith echo). The old classifier, which called a middle spot card "nothing
  definite" (the PO's 7 from 9-7-3) and used the saved Lead / Signals choices the panel does not read, is gone. The only thing not
  known before the card: a trump to a trump lead is an echo only when it does not win, so it is judged as if beaten while a higher
  trump is out. The box gained a tick "Do not warn me again" (turns `sig_warn` off whichever button closes the box; pad: d-pad
  left past "Play it anyway", A ticks; point grid and Alt letter), and Escape / Enter press "Choose another card". Tests: the
  library's `sigwarn::tests` (the PO's case, a table of hands per kind, and `box_and_analysis_agree`: 600 random deals, every
  carding, 15,600 defender cards, box iff "false" after the trick), `biq_ui/tests/sigwarn.rs` (Escape, Enter, the tick by pad,
  kept in bridge.toml, Preferences turns it on again). The analysis is unchanged (`analysis_view` parity passes).

- CMP-DD-PREF (2026-12-11, the PO: the Compare lists did not say what double dummy would have played): each entry of "Open room /
  Closed room: cards that differed from double dummy" ends "- double dummy preferred ♦A, ♣J or ♣6" (the DD review's best cards, up
  to four, else three and "or N more"), and a click on an entry puts that room just BEFORE the card, so the blue "Double dummy, S to
  play" line shows that seat's choices with the preferred cards starred (it used to land after the card, on the next player's
  line); one card on, the card is on the table and boxed as before. The marked entry is the card about to be played, else the one
  on the table. Test: `biq_ui/tests/fri_compare.rs` (the text against the DD review's own per-step table, the click, the line).

- IMP-HEAD (2026-12-11, the PO: "after a hand, make IMPs vs closed room more obvious - I didn't see it displayed"): the
  board-finished box has a band near the top, big and coloured from the person's side (green gain, red loss, grey level or none):
  "+5 IMPs against the computer table: you did better" / "-5 IMPs ...: the computer table did better" / "0 IMPs ...: the same
  result", under it "You are N/S. Session: +12 IMPs over 3 boards."; without a closed room for the board it says "No IMPs for
  this board: the computer table did not play it" (or that it is still playing). Each window tells its own side's sign (network
  play: each seat's own). The Scores summary line adds "You (N/S): +12 IMPs". `rooms::imp_headline`; tests: the library's
  `rooms::tests::imp_headline_both_sides` (text and sign for N/S and E/W, one IMP, a tie, no closed room), `biq_ui/tests/rooms.rs`
  (the window's band against the swing and the session), `dialog_fit` (the taller box still fits from 1000 x 700).

- MODEL-WORDS (2026-12-11, the PO on 261211-1859: the AI comparison said "The local model is comparing the two rooms" while the
  online model did it): every Bridge text about the model follows the one suite-wide setting (`Config::current_backend()`, re-read at
  each question). The jobs' wait texts carry a mark (`ai::MODEL_MARK`) that `ai_start` replaces with "The online model" / "The local
  model" (Hint (AI), the plan, the AI analysis, the AI comparison); "no answer" texts in the backend's words (`ai::no_model_for`,
  `ai::failed_text`: local "No local model: ...", online the missing key or "could not be reached (check the network connection)");
  the setting None: the AI commands, if reached, say "AI analysis is switched off in the settings." with the setting line (before,
  Hint (AI) and AI analysis did nothing). Backend-neutral: "The model's strategy plan could not be drawn", the Hand Log's
  "Reopening one asks the language model nothing new." No product name anywhere. Tests: the library's
  `ai::model_words::texts_follow_the_backend`, `biq_ui/tests/ai_backend_text.rs` (Hint (AI) through the window with None, Online
  without a key, Online without network, Local without a server: wait text and answer; dead 127.0.0.1 addresses only),
  `ai_window` (the switched-off text).

- IMP-BAND-WRAP (2026-12-11, the PO on 261211-1859: the band read "-12 IMPs against the computer table: the computer tab..."): the
  board-finished box's IMP band wraps onto as many lines as it needs (no "..." on the heading or the session line) and the box makes
  room for it (the rooms box gives up to 20 px, the rest makes the box taller); shorter wording: "-12 IMPs: the computer table did
  better" / "+5 IMPs: you did better than the computer table" / "0 IMPs: the same result as the computer table". Tests:
  `rooms::tests::imp_headline_both_sides`, `biq_ui/tests/rooms.rs`, `dialog_fit` (at every size from 1000 x 700 to 1920 x 1080 the
  heading and the session line stack inside the band and the contract box starts under it; a heading too long for one line wraps
  and the box stays in the window; the Scores summary line fits its line at 1000 x 700 and 1920 x 1080; BIQ_TEST_SHOTS pictures
  imp_band*.png, scores_summary_*.png).

- PLAN-WINDOW (2026-12-11, the PO on 261211-1859: "make this a dragable window, so I can refer to it when partner bids next"): the
  Strategy plan is no longer a modal overlay over the table but a window of its own (`ui/toolwin.slint`, `src/toolwin.rs`): moved,
  resized and minimised by the window system, never modal (bids, cards and menus keep working while it is open), titled
  "Strategy plan: Ann: South", first sized about 45 % x 80 % of the monitor and placed beside the table where the window system lets a
  program place a window (X11). A line says what it was made for ("Made for board 788, the auction as it was after West's Pass (...)")
  so it is not taken for the position now on the table; asking again replaces the plan in the same window. Kept: diagram / text
  switch, scrolling; new: Fit, Smaller, Larger (the drawing is scaled, the software renderer included). Esc closes it only while it
  has the keyboard; Ctrl+G (Play menu, palette, Keys list) brings it back to the front and shows a closed one again; a pad reaches it
  while it has the keyboard (R3 the point grid, B close, X view, Y fit, LB / RB zoom, up / down scroll). Closing the table closes it.
  A plan the model could not shape (the engine's recommendation as text) goes to the same window. The AI analysis of a board and
  the AI comparison of Compare use the same window kind ("AI analysis: Ann: South"). Bug fixed with it: the text view showed the
  goal twice (the goal line above both views and the first line of the text); the text now has the steps and takeaway only
  (`plan::steps_text`). Tests: `biq_ui/tests/toolwin.rs` (own window and size, not modal, a call made while it is open, resize and
  scroll, Fit / zoom, the goal once, update on re-open, Esc, Ctrl+G, menu and palette, the pad with and without the keyboard, the
  analysis window, closing the table), `fri_b_window`, `ai_window`, `u10_forms` updated. Shots: ~/sgw/out/fri_shots/toolwin_plan_*.png.
  Not seen on a real display yet (placement, raise and focus on X11 / Wayland are the window system's).

## Analog table with a camera (2026-12-08, backlog item 72 slice 3)

- ANALOG-LIVE: File > Analog table with the camera (beside File > Analog table: play back recorded pictures) opens the suite's
  shared set-up and calibration screens (`iq_ui::analog_ui::AnalogTable`, sticker sheet left out) on the first free camera
  through `iq_vision::v4l2::V4l2Camera`; no camera, or none starts: a plain message and nothing opens (`BIQ_ANALOG_DEVICES`, a `:`
  list, replaces the device search; empty means none). Accept (button, Alt letter or the pad's grid) locks automatic exposure,
  white balance and focus where the camera offers them and shows which (`analog_live::LockReport`). Then the Bridge window
  (`biq_ui/src/analog_live.rs`, `ui/analog_live.slint`): Learn this deck (the 52 cards one at a time, Back one card; kept in
  `<config>/sgw/card_deck/<code>.png`, written as a whole at the 52nd card), Start board N (`analog::run_session` on a worker
  thread over `LiveScreens`: the deal scan, the card chooser as a suit-by-rank grid, the auction as a pick grid of the legal
  calls or typed), and Claim the rest (the declarer's claim through `Game::apply_claim`; the `.sgw` record keeps the total). The
  finished board ends like the played-back one (log, score box, after-board analysis). Every button has an Alt letter and is a
  point of the pad's grid; the pads go to these windows while they are open. Card size measured (deal scan, 2 deals, synthetic
  camera): 1.37 px/mm read 72 / 86 / 93 of 104 cards without asking at 50x70 / 75x105 / 100x140, none wrong; 0.91 px/mm 53 / 68 / 67;
  the module keeps 100x140. Test: `biq_ui/tests/analog_live.rs` (fake camera, headless window; prints the card-size table).

## Analog table on the suite's shared camera API (2026-12-08, backlog item 72)

- ANALOG-SHARED: `biq_ui/src/analog_live.rs` and `analog.rs` drop their own workarounds for the suite crates' API. Accept is
  answered through `AnalogTable::on_accept` (no longer by re-wiring the shared window's `pressed` and `key` callbacks and
  matching the "accept" id, so a renamed shared button cannot break Bridge). The camera is `iq_vision::Camera` with its own
  `set_control` and `lock_automatics` (per-control result: locked, not offered, refused) behind `iq_vision::SharedCamera`;
  the Bridge `LiveCamera` trait, `CamHandle`, `AUTOMATICS` and the hand-set V4L2 control ids are gone (`LockReport` is built
  from the camera crate's results). The deck is `iq_vision::cards::Deck::save` / `Deck::load` in the same folder,
  `<config>/sgw/card_deck/<code>.png` (`cards::deck_dir_with`), written to `card_deck.new` and swapped in when complete; a
  partial or unreadable deck is a plain message and an empty deck to learn. The file layout is unchanged, so decks kept
  before load as they were (faces of another size are resampled). The card face size is the camera crate's (`cards::FACE_W`
  x `FACE_H`, now 100 x 140; Bridge had its own). `BIQ_ANALOG_DEVICES` still replaces the device search. Test:
  `biq_ui/tests/analog_live.rs` (fake camera with controls; the kept deck loads back whole).

## Cards and suits in their suit colours everywhere (2026-12-09, backlog item 9d)

- FIX-BIQ-SUITTEXT-1: cards and suits written in text ("8♣", "K♥", "♠AQ7", a bid such as "2♠") showed in plain black or white
  in most places: the bidding-information help, the Auction / log / help listings, the score dialog, the DD review and review
  panels, Compare (double-dummy line, error list, summary), the scoring tables, the analysis view's plain spans, hints, notes, the
  what-if log, the flowchart, the plan, lessons and Evaluation of actions. One helper now colours them all (`biq_ui/src/suittext.rs`):
  it cuts a string into plain runs and card / suit runs (the symbol, filled or outline, with the ranks or bid level written next to
  it) and gives each suit the table's colour on light panes, the analysis colours on dark ones (spades light there, never black), the
  legacy two-colour switch respected. Strings that may hold cards are `SuitText` elements (`ui/suit.slint`, Slint's StyledText with
  the plain text as its accessible label); the Record and other monospaced listings and the analysis spans keep their spans, now cut
  by the same helper. `BIQ_SUIT_TEXT=0` turns the colouring off. Tests: `suittext` unit tests (runs, the four suits light / dark /
  legacy, contrast, markup that parses), `tests/suit_text.rs` (plays a board through the window and walks every screen that shows
  cards in text: no plain Text element holds a suit symbol), `tests/record_colors.rs`.
- FIX-BIQ-SUITTEXT-2 (PO look note on item 9d): spades on the dark panes were near-white (#e8eef6), the very colour of the analysis
  view's plain text, so a spade read as uncoloured. Now slate grey #a4a4b0 (`suittext::DARK_SPADE`, the same as Poker's): 4.5:1 or
  more on every navy pane, clearly not white (2.5:1), apart from the plain text and from clubs; the analysis view's own suit table
  (analysis, analysis_ui, beliefs, what-if) takes it from `suittext::dark_rgb`. `BIQ_SUIT_TEXT=0` brings the old spade back with the
  rest. Test: `suittext::tests::spades_readable_not_white_and_apart_from_clubs` (contrast >= 4.5 on navy, grey and light panes,
  spade v club Delta E >= 30 and every suit pair >= 25 on both backgrounds, spade v white >= 2:1, v plain text >= 12).

## Aids at a network table: the hidden advantage (2026-12-17, PO)

PO 12-17 ("sgw aren't actually 'games' in the regular sense, they are simulations of aspects of real life ... You compete hard, do
your best, and find out years later that somebody else could see your cards the whole time"), as Poker, Go and Chess: nobody learns
during a board who uses an aid. The dots at the seat labels and the "Aids in use" line of 12-14 are gone (the shared board's
`AidVisibility::AfterGame`, `table_aids::VISIBILITY`); each person sees only their own switches. The history is kept as before: after
the board the score screen has an "Aids used" text (who had which aid on, from when to when, then the session so far), and so do the
board log and the files made from it. Every person's aids go off when a new board is dealt (`table_aids::new_deal`, from
`State::reset_board`); the bidding information panel and the signal warning are the person's own settings for single play, kept aside
while the table has them off and back when they leave (the settings file keeps them meanwhile). Evaluate asked during the board is an
aid now (until the person's next call or card; refused under the host's rule); after the board it is not. The host's rule "aids off
for everyone" stays a table rule and shows. Single play is unchanged. Real cards keep their own rule (no analysis until the play has
finished). Test: `tests/table_aids.rs` (two windows: nothing of the other's aids shown during the board, the score screen and the board
log say it after, everything off at the next board, the host's rule, single play).

No hidden hand during a board (PO 12-17, "yes, block it"). At a network table the host's computer holds all four hands (it deals
and checks claims). Until the board is over, nothing in a window shows or reasons from a hand that belongs to another person at the table
(`table_aids::secret_seats`, `public_board`, `own_view`):
- Open All Hands leaves another person's hand closed. It still opens the computer's seats, as before.
- Evaluate asks only as the person's own seat ("Evaluate: at a network table it asks as your own seat ..."). It reads a board without
  the other people's hands, so it gives a belief from the auction and play, never an exact hand (dummy once it is on the table, as
  always).
- Hint, Hint (AI), the strategy plan and the live blunder check ("Check User Actions") read only what the person knows: own hand, dummy
  once it is on the table, and the play. They use the no-peek player. The model's text carries no deal number.
- The analysis view's board has no cards for the other people's hands.
- The double-dummy table of the position, Print Current Hand and Save deals (PBN) wait until the board is over.
- Claim is unchanged: the host checks it double dummy and tells only accepted or refused.
The live blunder check is now on the aid list too ("weak call or card warning"). It goes off with the other aids at a network table and
comes back on leaving.
After the board, Review, DD review, Compare, the score screen and the "Aids used" record show everything as before. Single play is
unchanged. Test: `tests/table_aids.rs` (F).
