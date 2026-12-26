# Fixes of bugs found in the PyQt pokerIQ (Rust port)

PO 11-30: a bug of the Python is fixed in the Rust even when that makes the two differ. The port is made exact first
(the differential tests prove it), then each fix is a named switch in `poker::window::Fixes`, on by default; the
differential tests build windows with `Fixes::python()`. Each fix has an old/new test in
`crates/games/poker/tests/fixes.rs`.

## FIX-LIVELOCK-1 (`Fixes::livelock_cap`)
- Wrong: a short all-in "raise" makes `process_action` assign `current_bet = player.bet_in_round`, lowering it below
  another player's bet. That player has `to_call < 0`, which neither lets them pass nor settles the round, so the
  bots check for ever and the window never returns (pokerIQ.py `process_action`, the `all_matched` test).
- Fix: a betting round that runs past `LIVELOCK_ACTIONS` (200) actions is closed.
- Test: `livelock_switch` (the real window never returns, so the old behaviour has no record; the corpus keeps the
  record up to the first repeat).

## FIX-SHORT-ALLIN-1 (`Fixes::short_allin_keeps_bet`)
- Wrong: the cause of FIX-LIVELOCK-1. A short all-in "raise" set `current_bet = player.bet_in_round`, lowering the bet
  below another player's (pokerIQ.py `process_action`, the raise branch).
- Fix (PO 12-01, also fixed in the PyQt window, MON/pokerIQ 9727a97): the bet never goes down; only a real raise moves
  the bet, the raiser and the raise count; a short all-in is logged as "All-in $n" (the hand analysis reads that line).
- Test: `window::short_allin_tests::short_allin_old_and_new`. The live-Python wire test (net_diff) needs it on, because
  the PyQt window it runs is the fixed one; the frozen corpora keep it off (`Fixes::python()`).

## FIX-POOL-GUESTS-1 (`Fixes::pool_keeps_guests`)
- Wrong: `_maybe_randomize_bots_for_game` re-rolls every seat whose style is not `'human'`, and a guest's seat has
  style `'network_human'`, so at the first hand of a game after the hero has beaten the default bots a guest's seat
  is turned into a bot with a bot's name (pokerIQ.py `_maybe_randomize_bots_for_game`, `if p.style == 'human'`).
- Fix: seats owned by guests are skipped.
- Test: `pool_keeps_guests_old_and_new`.

## FIX-GUEST-CHECK-1 (`Fixes::guest_check`)
- Wrong: a guest's Check is sent as "call" unless `current_bet == 0`; at the big blind the guest's own blind is in
  `current_bet`, so the free option goes out as "call" and the host logs "Calls $0" (`_on_action_clicked`, client mode).
- Fix: `net::guest::wire_action` sends "check" whenever nothing is owed.
- Test: `guest_check_old_and_new`.

## FIX-GUEST-NAMES-1 (`View::adopt_names`)
- Wrong: a guest keeps its own random persona for every computer seat, so the seat's label ("Loose Bruce") and the host's
  ticker lines ("Tight Tim: Calls $2") name different players.
- Fix: a seat takes the name of the host's ACTION_BROADCAST for it.
- Test: `guest_names_old_and_new`.

## FIX-GUEST-BUYIN-1 (`Fixes::guest_buyin`)
- Wrong: a guest's Buy More Chips only adds the chips on the guest's own screen and sends a chat note asking the host to
  "mirror it"; the host's next stack broadcast then overwrites the guest's chips (there is no buy-in protocol).
- Fix: the host reads the `[buy-in] NAME bought $N more` note, adds the chips to that guest's seat between hands and
  broadcasts the stack.
- Test: `guest_buyin_old_and_new` (and `host_and_guest_windows_play_five_hands`, which buys in at the guest).

## FIX-PIQ-HAND-1 (`Fixes::piq_hand_reset`)
- Wrong: the adapter never calls poker_iq's `on_hand_start`, so an `ImprovedEquityBot` that once opened a pot keeps
  `was_preflop_raiser` for ever and c-bets every flop (and `last_aggressor` is never cleared either).
- Fix: both flags are reset at each deal.
- Test: `piq_hand_flags_old_and_new` (the engine-bot corpus runs with the fix off).

## FIX-PIQ-NET-1 (phase 5)
- Wrong: `FEATURE_TOGGLE` reaches the host as `FeatureToggled(player_name, features)` but the handler looked the name up as
  a connection id, so a guest's God Mode / Show Tells never reached the Hand Summary's assists list.
- Fix: the player is found by name (as the Python does).
- Wrong: the guest asked for its seat on `CONNECT_ACCEPT`, when the `SEAT_LIST` line can still be on its way; it then
  answered "table is full" and was never seated (an intermittent timeout of the host/guest tests).
- Fix: the seat is requested when the list arrives. Test: `a_seat_list_that_arrives_after_the_accept_still_gets_a_seat_request`.

## FIX-TOM-RAISE-1 (`Fixes::tom_raise_level`, `TomState::raise_level_fix`)
- Wrong: the Theory of Mind reads a player's preflop range from the position of their FIRST preflop raise
  (`update_analysis`, `my_first_raise_index`). A player who opens and later 4-bets and 5-bets keeps an opener's range,
  so the "Equity (vs Ranges)" figure and the advice are far too hopeful against them.
- Fix (P-4, PO play-test 12-02): the level of their LAST preflop raise (open, 3-bet, 4-bet, 5-bet+).
- Test: `p4_shove::tom_raise_level_old_and_new` (the PO's hand: Fiona's range is "opened/raised" without the fix,
  "5-bet+ (premium-only)" with it). Off in the differential tests (tom_diff, window_diff, net_diff).
- P-4b (agent-63's review): a raiser who later calls a bigger re-raise is read at the level they called (calling a
  4-bet narrows a 3-bet range), and a history line is a player's only when it starts with "Name:" (the Python's
  substring test also matched one name inside another). Test: `p4_shove::calling_a_reraise_after_raising_narrows_the_range`.

## Hand analysis: equity against the ranges at the decision (P-4)
- Wrong (port feature, not in the PyQt window): the analysis judged each decision by the equity against random hands.
  Calling a flop shove with second pair (5d8h on 3d8s9h) against a 5-bettor's range showed "70% vs 35% needed: good".
- Fix: the window records, before each human action, the Theory of Mind ranges of the opponents still in and the
  equity against them (`Window::decision_ranges`, the panel's own `update_analysis` on a copy, ranges only, its own
  random stream). The verdict uses that equity and names it ("against Fluid Fiona's 5-bet+ preflop (premium-only)
  range"); the equity against the actual cards is shown as the result only (hindsight). When the price decides (a
  call under it, a fold over it) the computed rating is shown over the model's ("mistake (computed; the model said
  good)"). Network seats' actions are now in the hand trace too (they were missing, which shifted the analysis's
  decision labels at a hosted table).
- Test: `p4_shove::calling_the_shove_with_second_pair_against_aces_is_a_mistake` (20% against the range, 38% needed).
- P-4b (agent-63's review): the price alone decides only an all-in call, a river call or one that leaves less than
  about one pot behind; otherwise the numbers rate a call under the price "dubious" at most and name implied odds. A
  call for less than the bet is capped at the stack and the unmatched part of the bet goes back (100 behind facing a
  500 shove into 200 needs 25%, not 71%), in the verdict and in the transcript's pot-odds fact. The text leads with
  one verdict, then the reason in plain words (no SPR, no "5-bet+", "18 points short"), the coach's words, and the
  hindsight on its own line; "the price" is defined once at the top. Tests: `p4_shove::implied_odds_cap_the_computed_rating_with_deep_stacks`,
  `p4_shove::a_short_call_needs_its_own_price`, the render tests in `tests/analysis.rs`.

## FIX-TOM-ADAPT-1 (`Fixes::tom_adapt`, `TomState::adapt_fix`)
- Wrong (P-14, PO play-test 12-04): the Theory of Mind read a player's bets and raises of the CURRENT hand only: each
  one multiplied the style's range by a fixed squeeze ("Aggression 1x -> range tightened toward premium combos
  (squeeze=0.85)"), whoever the player was and however often they had bluffed. Aggro Angela, who bets in most hands
  and shows weak hands, was read as tighter every time she bet.
- Fix: the window records per opponent, over the session's hands, in how many hands they bet or raised and what they
  showed at showdown after betting (`tom::AdaptStat`, `Window::finalize_hand_stats`; a weak hand = high card, a pair
  below the top board card or a pair on the board only, `tom::showdown_is_weak`). The squeeze is scaled by
  `tom::adapt_widen`: the bet/raise rate against the style's usual rate (smoothed, 5 pseudo-hands) and the share of
  weak hands shown after betting. A widening above 1 also brings in hands of the loose style's range in proportion;
  below 1 the range narrows further. The pane says what the read rests on in plain words, first line:
  "READ: seen betting or raising in 6 of 10 hands (usual for this style: about 4); showed a weak hand 2 times and a
  strong hand once after betting -> range widened. Bet or raised 1x this hand (range scale x1.9)."
- Also (P-15): with the fix on, the person's Stats rows carry `SummaryRow::range_eq`, the equity against these
  adaptive ranges at the end of each street (`tom::equity_vs_maps`); saved games and the HAND_END payload get it as a
  seventh element of the row only when present.
- P-15b (PO): every dealt player still in the hand gets the bar, from that player's own seat: the person with the adaptive
  reads, a bot with the base-rate read (no session history); no bot keeps a range model of its own (the "tom" bot counts
  opponents' styles only). Folded players get none and no red/green.
- Tests: `tests/p14_adapt.rs` (a bluffer's range grows with the hands, a tight player's stays tight, the pane text, off =
  the Python's squeeze, showdown strength, forty real hands). Off in the differential tests (tom_diff, window_diff via
  `Fixes::python()`, net_diff).

## FIX-BOT-NAME-1 (`Fixes::unique_bot_names`, item 59)
- Wrong: when Prefs seats a second bot of a style already at the table, `_apply_bot_preferences` names it as a numbered
  copy ("Aggro Angela (#4)").
- Fix (PO 12-06): the second bot keeps the style word and gets another invented first name with the same initial from
  a varied international list ("Aggro Andrew", then "Aggro Anna"...). Never "(#n)" unless the list of that initial is
  used up. Names are made-up first names only. The log, panes, Theory of Mind and hand summary read the seat's name,
  so they follow.
- Test: `unique_bot_names_old_and_new`.

## FIX-EV-BASIS-1 (`Fixes::ev_basis`, item 55a)
- Wrong: the action buttons' EV badges (learning hub) ran `hero_action_ev`, which adds an assumed later win (30 % of
  the effective stack before the flop for a call) to the pot, so a $2 call with 18 % equity showed "+$14" while the
  advisor said fold. The equity was also a stale figure: the Theory of Mind panel's last number (from an earlier
  hand or street, or from before the panel was switched on) or random-hands equity.
- Fix: the badge is the hand calculation, equity x (pot + your call) - your call, with no assumed later winnings; the
  equity is the Theory of Mind panel's own (badges recomputed whenever the panel updates), random-hands equity when
  the panel is off. On hover a note gives the basis and, separately, the assumed later winnings that are not counted
  and what the figure would be with them. The advisor's call/fold line and the badge now read the same equity.
- Test: `tests/item55.rs` (`button_ev_is_the_hand_calculation_and_follows_the_panel`,
  `the_python_counts_assumed_later_winnings_in_the_call`).

## FIX-TOM-PANE-1 (`Fixes::tom_pane`, `TomState::pane_fix`, items 54a2 and 55b/c)
- Wrong (Python): (1) a folded player's pane said "Action: called preflop" next to "[FOLDED]"; (2) the Board 1
  equity (25.2 %) and the figure the advisor quotes on Board 2 (24.6 %) were two separate Monte Carlo draws of the same
  quantity; (3) the outs grid shaded the other players' hole cards ("dead") even with "use visible cards only" on,
  which showed what they hold; (4) pot-odds figures gave no sum.
- Fix: (1) a folded player's pane says "Action: folded" and its range grid is greyed (poker_ui); (2) with the visible
  cards only setting the advice quotes the panel's own equity (the second draw is still taken so the random stream
  is unchanged); (3) opponents' cards are dead cards only when the setting is off; the grid has a legend of every
  colour; (4) the pot-odds label, the implied label and the advisor's pot-odds line say "$2 to call -> $5 pot after
  you call: need 40 %", and the implied figure says which later winnings it counts ("Counting $99 you might win
  later", half the average stack behind, not all of it).
- Also (poker_ui, not switchable): advisor text no longer shows `don&#x27;t` (entities decoded in `aids::decode_entities`,
  also used by the dialogs), and "Opps strong" fits the Range Estimate row.
- Test: `tests/item55.rs::a_folded_pane_says_folded_and_no_second_equity`, `tests/item54.rs::every_pot_odds_figure_shows_its_sum`.

## FIX-POSITION-1 (`Fixes::fixed_positions`, item 55)
- Wrong: `get_hero_position` skipped folded players when it looked for UTG and CO, so once the seats in front folded
  the person was labelled UTG (the PO's "UTG" with Tight Tim and Fluid Fiona folding before the person).
- Fix: UTG is the seat after the big blind, whether or not it has folded; only a seat that was not dealt in is skipped.
- Test: `tests/item55.rs::utg_is_the_seat_after_the_big_blind_even_when_it_folds`.

## FIX-EQUITY-BAR-1 (`Fixes::equity_bar`, item 54)
- New (Python has a bar with the verdict only): every player still in the hand gets two markers on the price panel's
  bar: what the player probably thinks (cards against the ranges the betting gives, from the adaptive reads built over
  the whole match, `Window::ranges_at_decision(seat, true)`; the equity against random hands before any betting) and,
  with God Mode, the truth (equity against the real cards). The gap is green when the truth is higher (they
  underestimate) and red when lower (overconfident); both numbers sit at the bar's end; a legend explains the marks.
  A folded player shows nothing. Without God Mode only the person's own marker is shown: another player's figure would
  show that player's cards.
- Wording: "free to see" is now "nothing to call: check is free" on every street (advisor `verdict`, price panel).
  The verdict text and the title of the price panel carry the sum "$2 to call -> $5 pot after you call".
- Test: `tests/item54.rs` (poker), `poker_ui/tests/item54.rs` (colours, rows).

## FIX-GOD-ALL-1 (`Fixes::god_all`, PO 12-07)
- New (PO: "everyone should have God Mode available, but others can see if you're using it. That way a weak player can
  still compete, and learn."). The Python has God Mode as the host's check box; a guest that ticks it is sent every
  dealt hand (ALL_HOLE_CARDS), and there is no sign of it on the other screens.
- Fix: every human seat has God Mode: the host, each shared-screen seat (its box works while that player's own hand
  is shown) and each guest (its FEATURE_TOGGLE). Computer players never use it. With other humans at the table, God
  Mode shows each screen only its own player's figures (true equity against every real hand, the equity bar's
  markers, the price) on the stats panel, and no other hole cards; alone with the computer players it is the
  original God Mode. The host makes a guest's figures (`Window::god_figures`, its own random stream seeded from the
  cards, so the game's stream is untouched) and sends them to that guest only (GOD_FIGURES). Every screen shows a
  "God Mode on" badge across the top edge of each seat that uses it, updated live (GOD_MODE_SEATS to everyone when
  the set changes; nothing is sent while nobody uses it). The session log gets "[GOD MODE] NAME turned God Mode on
  (hand #N)" at each switch and "[GOD MODE] on at this deal: NAMES" at each deal; it stays an assist of that player
  at the deal and when switched on in a hand.
- Wire: GOD_MODE_SEATS and GOD_FIGURES are Rust-only types (`net::protocol::EXTRA_TYPES`); an older Rust or a Python
  peer drops a line of an unknown type (`from_json` returns None in both), so a Python guest shows no badge, and its
  God Mode box now gives it nothing (it used to get every hand). The Python guest's automatic God Mode when it folds
  (its folded view) is not counted as using God Mode.
- Switch: `Fixes::god_all = false` (`Fixes::python()`) gives back the Python behaviour (only the guest's God Mode
  point in the Rust-only pad layer stays).
- Test: `fixes.rs` `god_all_window_old_and_new`, `god_all_wire_old_and_new` (poker); `net.rs`
  `god_mode_for_a_guest_is_its_own_and_everyone_sees_the_badge`, `single_player_bots_never_get_the_god_mode_badge`,
  `hotseat.rs` `god_mode_is_each_shared_seats_own`, `phase5.rs` `a_guest_with_god_mode_old_every_hand_new_its_own_figures`
  (poker_ui).

## Not changed (noted)
- The pool, once rolled, is stored as explicit per-seat preferences, so later games of the same run do not re-roll.
  Left as the Python has it; say if it should change.
- LLM features (`claude` analysis, HAND_ANALYSIS) are not part of this phase: the host has `broadcast_analysis` for the
  texts a model will supply, and sends none itself.
- The engine bots of a table with the `piq_external_engine` preference: the Python uses PyPokerEngine's
  `StrongPlayerAdapter` when that package is installed (it is in the venv); the port plays the `ImprovedEquityBot`
  fallback the Python uses without it.
- The poker_iq bots' own `random.Random` is unseeded in the Python; here it is seeded from the clock (`Window::piq_seed`
  fixes it for tests).
- Hand analysis (Rust-only, analysis-model setting): every analysis ends with a separate last line "written by: online
  model" (or "local model"), added by `poker_ui` and not by `analysis::render`; a failure is one plain sentence naming
  the model asked. A comparison of the analysis text with the Python's must strip that last line.

## FIX-ADVICE-EV-1 (`Fixes::advice_ev`, item 55a, PO 12-07)
- Wrong (Python): the advisor's ACTION is the hand-tier rule of thumb, not a money figure, so a steal hand could say
  "RAISE" while the Raise button's EV badge was negative (and "FOLD" while the Call badge was positive).
- Fix: the ACTION is the best of the three action buttons' EV figures, taken from the same function
  (`logic::spot_action_ev`, the one the badges use; same equity, same assumed raise size: the larger of 2 big blinds
  and 60 % of the pot; same fold-equity guess). Fold is $0 (Check is $0 when there is nothing to call); Call replaces
  Fold only when strictly better, Raise only when strictly better than both, so a tie keeps the quieter action.
  Fold equity is the program's own simple guess (40 % per opponent to fold to a first raise, 25 % to a re-raise,
  all must fold; called equity counted at 70 %); the program has no opponent-range fold model for it. Where the tier
  rule agrees the ACTION and WHY lines are unchanged; where they differ the WHY line says so, e.g. "Calling is worth
  $1.1 more than raising here (calling +$1.5, raising +$0.4). The usual rule of thumb here says: RAISE ...".
  The panel is re-run at the start of each of the person's decisions, so the advice and the badges read one state.
  Unchanged: the set-mining 15:1 implied-odds rule (it only supplies the rule-of-thumb text when EV agrees or is quoted).
- Not changed: the short-stack "PUSH ALL-IN" advice is judged against the same badge figures (the badge raise is not
  an all-in), and the separate advice text sent to network guests (`hand_text::tom_advice`) is not part of this fix.
- Test: `tests/advice_ev.rs` (scripted preflop steals, c-bets, short stack, big pot: advice == argmax of the figures;
  a real-window sweep of the panel's ACTION against `ev_badges`). The Python parity tests (`net_diff`) set it off.

## FIX-TOPBAR-ALT-1 (poker_ui, not switchable, item 8, PO 12-05 / 12-06)
- Wrong: only the three top-bar check boxes had an Alt letter; Prefs, New Hand, Hand Summary and Network had none,
  and Help and About were always greyed out (the PyQt window draws them disabled). The Theory of Mind view's two board
  tabs could be picked with Left / Right only.
- Fix: every top-bar control has an underlined Alt letter, all from the one list `poker_ui::TOP_ALT`: God Mode G, Show
  Tells S, Theory of Mind T, Help L, About O, Prefs P, Hand Summary U, Network W, New Hand E. None is a menu heading's
  letter (File F, Network N, Bots B, View V, Help H, Train A, Review R), so Alt+letter is unique in the whole window.
  Help and About now open the Help and About windows (as the Help menu does). A greyed button's letter does nothing.
  The board tabs have Alt+1 and Alt+2 (`TOM_TAB_ALT`, digits underlined); Left / Right still switch them. The tabs are
  now tab controls in the accessibility tree, so the pad's point grid finds them. The visible texts are unchanged, so
  the Python comparisons are not affected (the Python-differential tests do not read the top bar).
- Test: `poker_ui/tests/p8_ui.rs` `every_top_bar_control_and_both_board_tabs_have_their_own_alt_letter`.

## FIX-WINDOW-TEXT-1 (poker_ui, not switchable, items 13 and 14, PO 12-07)
- Wrong: the table had no full screen and no window size setting, and F11 did nothing. In the Stats and Hand Summary
  screens the stacks line was one line that was cut off at the right at a larger text size.
- Fix: F11 puts the table full screen on the monitor it is on, and back, at any time. View > Full screen (F, ticked
  while on, also in a guest seat's pad menu) does the same, and View > Window size (W) steps through Remember last size,
  1280 x 720, 1600 x 900 and 1920 x 1080. The choice is kept in `sgw/window_poker` (shared code
  `iq_ui::winmode`); "Remember last size" takes the window's size at the close. A window the lobby put on a monitor of
  its own keeps that placement: the saved choice is not applied to it and nothing is saved from it. View > Normal text
  size shows the size now. Every dialog is drawn inside the table window, so it follows the text size and takes
  Ctrl + / Ctrl - / Ctrl 0 and F11. The stacks line now wraps and the screen below it moves down.
- Test: `poker_ui/tests/keys_r2.rs` `a1_text_size_steps_within_the_window_and_is_kept` (F11, View > Window size by its
  letter, a seat's window). Pictures: `POKERIQ_SHOT_AIDS=prefs` and `summary:stats` with `POKERIQ_SHOT_ZOOM=1.6`.

Rust-only change `BookBackground` (backlog item 2, PO 12-07): "Analyse hand" now puts the distilled poker books into
each request (crate `iq_books`, data in `data/books/poker`, next to the binary in the package): the whole framework,
the reference sections whose headings fit the hand's computed lines (pot odds always; over-fold, call under the
price, passive, bluff, value, preflop, the price deciding, hindsight swings, late seat) within 1500 tokens, and at
most two culture entries whose tags fit, rotating within a program run, with the culture file's rules of use (the
practice point may tie one to the hand); no fitting tag gives no culture text. The same hand asked again with the same
book, prompt and model comes from the analysis cache (`~/.cache/sgw/analysis/poker`). No book data: the prompt as
before (the three prompt snapshots are of the plain prompt).
- Test: `poker/tests/analysis.rs` `books_*` (fake server only).

## ITEM-72-ANALOG (item 72, the analog table; a new feature, no Python behaviour changed)
- What: File > Analog table with the camera. Real cards at a real table; after the hand the players lay the hole cards
  and the board under the camera. The suite's shared set-up screens (`iq_ui::analog_ui::AnalogTable`) with Poker's own
  "Showdown" page: learn the deck (the suite's shared card deck folder), read the showdown (board strip in the middle,
  seats by angle; all cards matched together, each card once), a suit-then-rank chooser for the cards the camera is not
  sure of, the rule checks (no card twice, a board of 0/3/4/5, each seat two cards or none), the betting entered on the
  PC over the game's own table dealt with the real cards (`Window::preset_deck`, new; None keeps the shuffle), the
  game's own hand record and save format, and the game's own after-hand analysis. `POKER_ANALOG_DEVICES` (a `:` list,
  empty = none) replaces the camera search.
- Code: `poker_ui/src/analog.rs` (no window), `poker_ui/src/analog_live.rs` (the window part).
- Test: `poker_ui/tests/analog.rs` (fake camera, synthetic pictures, stub model server).

## FIX-TOM-TEXT-1 (poker_ui, item 9b, PO play-test 12-05; `POKER_TOM_TEXT=0` turns it off, on by default)
- Wrong: the Theory of Mind board 1 and board 2 panes drew their texts as fixed boxes cut off with "...", not
  selectable, so a pane read like a picture of text; the wheel had nothing more to scroll to.
- Fix: every pane text (the opponents' reads and notation, the hero's scare cards and commitment, the table's texture
  and this hand's actions, the advisor lines) is a selectable, word-wrapping `StyledText` (`PaneText` in aids.slint);
  the pane grows with its text and the wheel scrolls each pane on its own (TomFrame's Flickable).
- Test: `poker_ui/tests/item9.rs` `b_tom_panes_are_real_text_and_the_wheel_scrolls_a_pane`.

## FIX-SUIT-TEXT-1 (iq_ui + poker_ui, item 9d; `POKER_SUIT_TEXT=0` turns it off, on by default)
- Wrong: only the card faces were in suit colours; a card written as text (rank + suit symbol) on the Stats screen,
  in the analysis, the ticker, the Hand Summary and the Theory of Mind panes was plain black/white.
- Fix: one helper, `iq_ui::cardtext` (suit colours for dark and light backgrounds, contrast >= 4.5:1, the legacy
  two-colour set from Prefs), turns a text into styled text with each card in its suit colour; every such text goes
  through it, the ticker's segments too; the card faces take their colours from it (unchanged values).
- Test: `iq_ui` `cardtext::tests` (four suits, contrast on dark and light, rank forms), `poker_ui/tests/item9.rs`
  `d_no_card_text_reaches_a_plain_text_element` (walks the table, both boards, Hand Summary and Stats).

## FIX-SUIT-TEXT-2 (iq_ui, PO look note on item 9d; under `POKER_SUIT_TEXT=0` like FIX-SUIT-TEXT-1)
- Wrong: spades on the dark panes were near-white (215,215,222), the colour of the panes' plain text, so a spade
  card looked uncoloured (the two-colour set's clubs too).
- Fix: the dark-pane spade is slate grey #a4a4b0 (`cardtext::DARK_SPADE`): 4.65:1 or more on every dark pane, 2.5:1
  against white, clearly apart from the plain text and from clubs. Bridge uses the same spade (BIQ_SUIT_TEXT).
- Test: `cardtext::tests::spades_readable_not_white_and_apart_from_clubs` (contrast >= 4.5 on dark, navy and light,
  spade v club Delta E >= 30 and all suit pairs >= 25 on both backgrounds, spade v white >= 2:1, v plain text >= 12).
  Shots: ~/sgw/out/looknotes-shots/poker-suits-before.png / -after.png (Stats, seed 7).

## FIX-MONEY-BARS-1 (poker_ui, item 9f; `POKER_MONEY_BARS=0` turns it off, on by default)
- Wrong: the Stats screen's money line was one grey text line ("Host: $200 -> $194 (-6) ...").
- Fix: one tile per player as the old window's Hand Results panel: the change large (gain green, loss red, none
  grey), a chip bar on one scale for the table (kept grey, won green, lost red), the stacks under it.
- Test: `poker_ui/tests/item9.rs` `f_money_bars_widths_and_colours` (a loss, no change, a gain, a bust).

## FIX-FOLD-STATS-1 (poker + poker_ui, item 9g; `POKER_FOLD_STATS=0` turns it off, on by default)
- Wrong: a player who folded showed "actual 0%" on the street of the fold and full coloured bars on later streets.
- Fix: the engine records each fold's actual equity at the moment of folding (`Window::fold_equity`, its own seeded
  generator, so the game's random stream is unchanged); the Stats screen shows it on the fold street ("when
  folding") and keeps the player's bars greyed (the folded-range grey of item 55b, `aids::grey`) on later streets.
- Test: `poker_ui/tests/item9.rs` `g_folded_players_greyed_later_and_equity_at_the_fold`.
