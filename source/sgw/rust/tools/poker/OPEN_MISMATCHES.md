# Open mismatches (poker Rust port)

No unresolved mismatches: text mode (40 sessions) and the logic/advisor corpus (35,470 records) are identical.

Paths the corpora do not reach (ported from the Python source, not differentially proven):
- `game_over(won = true)`: "You've won! All opponents are eliminated!" needs all five bots busted; the scripted
  sessions never get there. The text is a one-line copy of the Python's.
- Python `int()` on non-ASCII digits (e.g. Arabic-Indic) in `r <total>`: the Rust accepts ASCII digits, sign and `_` only.
- argparse abbreviations (`--th` for `--theoryOfMind`) and the argparse error text: the Rust binary exits 2 with its own usage line.
- A real terminal: the Rust calls `clear` between screens only when stdout is a terminal; the corpus runs are piped.

## Theory of Mind port

No unresolved mismatches: 3,524 `TheoryOfMindPanel.update_analysis` states, 509 range-grid and 509 history-grid
paint-operation lists, 5,564 hero-outs states, 281 replay transcripts and 2,952 history-bookkeeping cases are identical.

Known non-determinism of the Python itself (not a mismatch):
- `_guess_player_outs` iterates `set(suits)`; when a 4-card board has two suits with two cards each, which suit
  comes first in "flush draw on X" depends on the process's string hash seed (`PYTHONHASHSEED`). The Rust takes the
  first suit in board order; `tom_diff` masks that one token (`flush draw on ?`) in both sides for such boards.

Paths the corpora do not reach (ported from the source, not differentially proven):
- `replay_log_file`: non-ASCII Unicode digits in `[N]` commands and in `HAND #N` (Python `int()` accepts them), invalid
  UTF-8 log files (Python raises), `KeyboardInterrupt`.
- `QSettings` values of type `@Variant(...)` are skipped by the INI import (the game never writes them).

## PokerWindow hand flow (`poker::window`)

No unresolved mismatches against `window_corpus.jsonl` (real `PokerWindow`, offscreen; every action, street end,
window-side equity call, pot breakdown, stack, button, blind level and the next random value at each hand end).
Diagnosis: `WINDOW_FLOW.md`.

Known deviation (a bug of the Python window, not a mismatch):
- Livelock. A short all-in "raise" makes the window assign `current_bet = player.bet_in_round`, which can lower it
  below another player's bet. That player then has `to_call < 0`; `process_next_player` neither lets them pass
  (`to_call == 0` test) nor settles the round (`all_matched` is false), so the bots check for ever (seed 4, hand
  150 of the corpus). The real window never returns from it. The Rust window closes the betting round after
  `LIVELOCK_ACTIONS` (200) actions; the corpus holds the record up to the first repeat (`k: livelock`).

Paths the corpus does not reach (ported from the source, not differentially proven):
- (Covered since phase 2 of the Slint window) A visible Theory of Mind panel, `use_visible_cards_only`, the range
  estimate mode, the EV badges' range-equity override and the player's God Mode / Show Tells toggles, mid-hand
  included: `window_corpus_aids.jsonl` (6 seeds, 780 hands) and `window_corpus_tom.jsonl` (6 seeds, 780 hands, 5,054
  analyses, ToM shown in 452 hands, `vis` off in 215 of them, 231 range-mode changes), made by `gen_window_aids.py`
  from the real window; every action, equity call, stack, the next random value, the ToM equity label and advisor
  digest per analysis, `action_history`, the 169-grid session history and the hero's counters match. The Next Card
  button of an all-in runout is clicked even while the panel hides the game container (the window still waits).
- (Covered since phase 4) The random pool with the three `piq_*` engine bots: `pool8_corpus.jsonl` (180 tables, real
  `_maybe_randomize_bots_for_game` + `_apply_bot_preferences`, poker_iq on) and `piq_corpus.jsonl` (900 hands, 3,424 engine-bot
  decisions; `piq_basic_equity` and `piq_improved_equity`, made by `gen_piq.py`). Not covered: `piq_external_engine` as the
  Python's PyPokerEngine player (see FIXES.md).
- Spectator Previous/Next Street navigation (the host stores the snapshots; the Slint window has no navigation).
- Real thread timing: the bots' 500 ms timers are replayed in virtual time; the window's decision-time "tells"
  read the wall clock but never feed a decision.

## Network play (phase 4)

Same-seed host comparison (`both_hosts_same_wire_for_the_same_seed`, `both_hosts_same_wire_with_theory_of_mind_advice`):
the real PyQt window as host and the Rust host, 10 hands each, a Rust guest at seat 3: 729 lines identical, and with Theory
of Mind shown 665 lines identical plus the 39 TOM_ADVICE lines (compared as a sequence of their own: the window sends them
from inside its panel updates, the port after each step). Covered: HAND_INTERPRETATION, `made_hands_by_street`,
FEATURE_TOGGLE, TOM_ADVICE. HAND_ANALYSIS is a language-model result the Python host sends only after a model run: the port
has `Host::broadcast_analysis` for it and sends none.

Carried since phase 5 of the Slint window (tests/phase5.rs, tests/analysis.rs, tests/net.rs):
- The Hand Summary shows the hand interpretation (host: built from the finished hand; guest: HAND_INTERPRETATION).
- A guest's Theory of Mind view (T): the Advisor pane shows the host's TOM_ADVICE. The opponents' boards, hero outs and
  equity panes need the host's engine state and stay empty on a guest (the Python guest computes them from its own copy of
  the table; the port keeps no local engine on a guest).
- Chat (Network > Chat...): a guest sends CHAT_MESSAGE, the host shows it and passes it to every guest; the host's own
  line goes to every guest. The Python has the messages but no chat window and its server never relays them.
- Spectator Previous / Next Street (buttons, Left / Right) for a folded host or guest: one snapshot per street (board and
  action log); the equity bars are not restored per street.
- The God Mode / Show Tells push: a guest's FEATURE_TOGGLE makes the host send that guest every dealt hand, as the Python
  does (once, at the toggle; it is not repeated at the next deal).

Not carried (the Slint window): the Stats button on guests and host, the assists banner of the Hand Summary dialog.

## Session log (poker_log_*.txt)

The host / single-player window writes the log byte for byte as `PokerWindow.write_log` (`window_log_corpus`, 3 seeds x 50 hands,
clock pinned). Not ported: the guest window's own log of a hand (`_on_hand_interpretation_received`, client-side
Final Stacks / CHIP COUNT / TABLE STATS), the Claude analysis blocks, and the Hand Log button of the text Hand Summary
(the Slint window keeps its local-model "Analyse hand" button there).
