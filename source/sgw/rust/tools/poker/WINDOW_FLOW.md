# PokerWindow's hand flow versus TextModeGame

Source: `/home/user/sgw/MON/pokerIQ/pokerIQ.py` (read-only). Rust: `crates/games/poker/src/window.rs`
(proof: `tests/window_diff.rs` against `tools/poker/window_corpus.jsonl`, made by `tools/poker/gen_window.py`
from the real window offscreen).

## Why the same seed plays differently

The bot DECISION function is the same in both flows: `Player.get_bot_action` (line 741), called with the same
`game_state` (`process_bot_action` 12343, TextModeGame 19352). The Rust `bots::real_bot` was already
differentially proven. The difference is what happens to the shared `random` stream around the decisions.
`calc_equity_hidden`, `calc_equity_perfect` and `calc_multiway_equity` shuffle an `eval7.Deck` with the global
`random`, and the window's displays call them all the time. TextModeGame calls none of them between decisions
(unless `write_log(include_stats=True)`), so after the first hand-start call every bot sees a different stream:
seed 7 is the visible case (the first three bots fold preflop in the window).

### Extra random consumption in the window (iterations, who, when)

| where (line) | call | when |
|---|---|---|
| `_record_hand_start_stats` (8995, from `deal_hand` 11283), at 9039 | `calc_equity_hidden(hero.hand, [], 120, 1)` | once per hand, right after the hole cards, before any bot acts (this alone shifts every first decision) |
| `enable_human_actions` (11662) patched by the learning hub (18323), `_refresh_ev_badges` 18414, `hero_action_ev` 17219 | `calculate_current_stats(hero, False)`: `calc_equity_hidden(.., 400, max(1, active others))` | once for each ENABLED Theory-of-Mind action button on every hero decision: Fold, Check, Call, Raise = 2 or 3 calls (the range-equity override is never set because the panel is hidden, so each badge runs its own Monte Carlo; `hero_action_ev` computes equity before looking at the action code, so Fold and Check also pay) |
| `end_betting_round` (12561) -> `_capture_street_stats` (9286) | `calc_multiway_equity(active hands, 500)`, then `calculate_current_stats(p, False)` (400) for EVERY player that holds cards, folded ones included | at the end of every betting round, and again at the start of `end_hand` when `street_idx < 4` |
| `end_betting_round` -> `_spectator_record_snapshot` (12080) -> `_compute_stats_for_panel` (11192) | one `calculate_current_stats(p, False)` (400) per player with cards, plus `calc_multiway_equity(.., 1000)` when God Mode or spectating and the (board, active hands) cache key changed | every street end, after the street's cards are dealt, and in `end_hand` ("Showdown" snapshot) -- runs even when nobody is spectating (the non-spectating branch still computes pot odds through `calculate_current_stats`) |
| `end_betting_round` after the new street's cards | `log_action("--- Flop ---", include_stats=True)` -> `write_log` (9535): `calculate_current_stats(p, True)` for every active player with cards: the human seat runs `calc_equity_perfect(.., 500)`, bots 400 hidden | each new street |
| same place | `p.calculate_current_stats(game_state, True)` for the human seat (perfect, 500) for the hand summary | each new street, hero still active |
| `human_action` fold (12214) -> `_enter_spectator_mode` (11873) | God Mode and Show Tells switched on; `toggle_stats` repaints (`update_stats_display` 11269) and `_capture_spectator_snapshot` records: two `_compute_stats_for_panel` runs | when the hero folds |
| `log_action` (10895) while the folded hero spectates | `_spectator_record_snapshot` on EVERY message (each action, each showdown line) | until the next `deal_hand` (`_exit_spectator_mode` 12012 turns both assists off) |
| `process_action` (12377), `deal_hand`, `end_betting_round` | `update_stats_display`: `_compute_stats_for_panel` again whenever Show Tells is on (always after a fold) | |

Everything else the window does while a hand runs (panels, tells, 169-grid history, hand interpretation,
`_finalize_hand_stats`, the thinking-level badges of the learning hub) is display or bookkeeping with no
random draw. The "thinking level" badge is display only; it does not alter a bot. `use_visible_cards_only`
(default True) only selects the range or the actual-hands equity inside the Theory of Mind panel, which is
hidden by default (`tom_container.setVisible(False)`, 10030) and then `update_theory_of_mind` returns at 10750:
no draw. `randomize_bots` only acts after the hero has beaten the default bots (see below).

### Flow differences that are not random

* **Button.** The window starts hand 1 with the button on seat 0 and moves it at the END of each hand
  (`end_hand`, skipping seats with no chips); TextModeGame moves it at the start of the next deal.
  `reset_game` (13131) puts it back on seat 0 and does NOT reset the blind level (TextModeGame's does).
* **Blinds.** `deal_hand` finds SB and BB with its own loops (`stack <= 0` test, wrap break); the blind-level
  rise is announced without "(next hand)". The hand counter is bumped before the bust and "you won" checks.
* **Closing a betting round.** After each action the window ends the round when every active player with
  chips has acted AND every active player's bet equals `current_bet` (12377 ff.); otherwise
  `process_next_player` (11576) walks on from `current_player_idx`. TextModeGame scans for the next player
  that still owes an action. The window also special-cases `count_active_with_chips() <= 1`.
* **Short all-in raise.** The window assigns `current_bet = player.bet_in_round` (TextModeGame uses `max`), so a
  short all-in "raise" lowers the amount to call.
* **All-in runout.** When two or more players remain and none has chips, the window stops behind a Next Card
  button (`_needs_allin_runout_pause` 11812, `_on_next_card_clicked` 11843); each click closes a round.
* **Pot award.** Same side-pot ladder and same `eval7` ranks; `last_pot_breakdown` records pots, winners and
  refunds. Winner texts differ from the log lines of TextModeGame (not state).
* **Game over.** One player left with chips: `show_game_over` (13108) asks "play another game"; Yes resets. A hero
  win sets `beat_defaults_unlocked`; at hand 1 of the next game `_maybe_randomize_bots_for_game` (9449) draws
  `random.choice` per bot seat from a pool that includes the three `piq_*` engine bots, which this port does not
  have. The driver switches that option off after such a win and the Rust window reports `Start::Unsupported`
  unless `randomize_bots_enabled` is false.

## Method

`gen_window.py` builds `PokerWindow` offscreen under a throw-away HOME, seeds `random` like
`tools/poker_ui/shot_py.py`, replaces `QTimer.singleShot` by a virtual-time queue and never pumps the Qt event
loop, so the bots' 500 ms timers run in due order without waiting. It records, per hand, every action, every
street end, the window-side equity-routine calls (kind, iterations, opponents), pots, stacks, button, blind
level and the next value of the random stream, which pins the consumption exactly.
