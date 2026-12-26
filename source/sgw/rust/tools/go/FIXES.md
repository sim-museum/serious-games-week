# Go port: deliberate fixes of the Python behaviour

PO rule (11-30): do not lock in bugs just to be faithful to the PyQt code. Port exactly first (the differential tests
prove the port), then make each bug a named fix, on by default, behind a switch the differential tests turn off, with
its own old/new test. Each entry: what was wrong, the Python line, what the fix does.

The switch is `go::extra::Fixes` (`Fixes::ALL` in the window, `Fixes::NONE` in `tests/extra_diff.rs`, which compares
the Python behaviour, errors included, against `golden/extra.jsonl`). Fixes that live in the window only (not in a
ported function) have no switch; their old behaviour is described and their test shows the new one.

## Named fixes

### sweep_without_policy (switch `Fixes::sweep_without_policy`)
* Python: `Game.analyze_extra("sweep")` (game.py, the `mode == "sweep"` branch): a node that has an analysis but no
  policy (a game loaded from an SGF whose cached analysis lacks it) reaches `policy_grid[y][x]` with
  `policy_grid = None` and dies with `TypeError`; the key of the `sorted` call does the same for every point.
* Fix: the code plainly means "no policy: sweep every empty point", so it sweeps the empty points in board order.
* Reachable: yes, key `D` / "Sweep the board" on such a position.
* Tests: `extra_diff.rs::extra_queries_match_python` (variant `nopolicy` expects `TypeError` with the fix off, 4056
  positions), `fixed_sweep_without_policy_and_empty_equalize` (new behaviour).

### equalize_without_moves (switch `Fixes::equalize_without_moves`)
* Python: `analyze_extra("equalize")` / `("local")`: `max(d["visits"] for d in cn.analysis["moves"].values())` on an
  analysis without candidate moves raises `ValueError` (also "local" on a position without any analysis).
* Fix: nothing is sent and no message is shown.
* Reachable: yes ("Local analysis" from the palette on an unanalysed position; Equalize after a region query that
  left no candidate).
* Tests: the same two.

### off_board_move (no switch: a check in the window's Load SGF, `go::extra::off_board_move`)
* Python: a move letter past the board size gives a coordinate outside the board. `BaseGame.play` refuses it, but the
  replay that loading does is unchecked: one row below the board (`B[aj]` on a 9x9 board is `y = -1`) wraps onto the top
  row through Python's negative index and the stone shows there; a column or row past the other edge raises
  `IndexError` and the file does not load.
* Fix: Load SGF refuses the file for every direction ("Move ... outside of board coordinates"); the game on screen is
  kept. (The Rust replay already refused such a position with an error when navigating to it; the check moves the
  message to the loading.)
* Reachable: yes, a corrupt or hand-edited file (a 13x13 game saved with `SZ[9]`).
* Tests: `extra_diff.rs::fixed_off_board_moves_are_found`, `go_ui/tests/region.rs::loading_a_game_with_an_off_board_move_is_refused`.

### human_policy_length (no switch: the window's status line, go_ui/src/play.rs)
* Python: `HumanStyleStrategy.generate_move` (ai.py) warns "Human policy length N != 362" whenever the policy is not
  a 19x19 one, so every human-like AI move on a smaller board puts a warning on the status line. The move itself is
  right (the loop already uses the board size).
* Fix: the window does not show that warning when the length is the board's points plus a pass (go::ai keeps the
  Python text, so `ai_diff.rs` still matches the golden file).
* Reachable: yes, the PO's 7x7 games (12-02).
* Test: `go_ui/tests/setup_small.rs::human_like_ai_plays_on_7x7` (asserts the status line).

### setup_move_scaled (no switch: `go_ui::pvplay::setup_until`)
* Python: Set up Position (`Game.selfplay(until_move, target_b_advantage)`) takes the dialog's move number (50 .. 250,
  19x19 numbers) on every board: on 7x7 (49 points) "move 100" plays the board out, ends on passes, and the player is
  left with a finished game (PO 12-02).
* Fix: a smaller board gets the same share of its points (7x7: 100 -> 14, 9x9: 22, 13x13: 47). The AI also waits
  while a self-play runs (the Rust window could start an AI move in the middle of one).
* Test: `go_ui/tests/setup_small.rs::setup_on_7x7_leaves_a_playable_game`, `setup_move_scales_with_the_board`.

### unsettled_end_score (no switch: `App::end_text`, go_ui/src/lib.rs)
* Python: two passes call `manual_score`, which returns None when too many points are still open (an unsettled
  board, as after passing early on 7x7), and the end shows only "game end": the player gets no result (PO 12-02).
* Fix: then KataGo's score lead is shown, rounded to half points and marked "?" (the fork's own form when it has no
  ownership). The status line is said again when the score arrives after the end.
* Test: `go_ui/tests/setup_small.rs::passes_on_7x7_give_a_score`.

## Decided: not a window bug

* **An empty extra analysis (`{}`) makes the Python AI wait for ever; the port treats it as "no analysis"**
  (`ai.rs`, `request_analysis`). The window cannot produce it: the engine client delivers either a real analysis or
  an error event (`ExtraOutcome::Error`, handled like Python's), never an empty object. Only the injected test backend
  can. The Rust behaviour is kept as the safe reading (no switch, nothing to switch back to: waiting for ever is not a
  behaviour to reproduce).
* **Python negative indexing elsewhere** (`policy_grid`, `board[y][x]` with a computed index): every other index in
  the ported paths comes from loops over the board or from the clamped mouse point, so none is reachable.

## Window parity notes (no Python behaviour changed)

* The AI under a region of interest: Python asks the engine for the box through `node.analyze(region_of_interest=...)`
  of `Game.play`; the Rust AI worker passes the box to every query it sends and masks the policy strategies to the box
  (the Learn-problem rule), so all strategies stay inside the box. Python's policy-based strategies do not mask.

## Rust-only bugs fixed on the way (not discrepancies with Python, so no switch)

* `go_ui::engine::Analyzer::start_with` looked for "the new katago child of this process" and so could take another
  analyzer's engine PID when two started at once, then killed it at `stop()` (flaky `six_moves_against_an_ai_strategy`).
  It now uses the engine's own child PID.
* The analyzer's `max_time` was a constant 20 s (and `wide_root_noise` the library default); it now comes from the
  engine settings (`engine/max_time`, default 8 s as in the fork; `engine/wide_root_noise`).

### pv_first_hover (window only, no switch)
* Python: `Board.set_animating_pv` starts the variation from `last_mouse_pos`, which is (0, 0) until the pointer has
  moved once; `_hover` then finds the pointer farther than `sqrt(2) * stone_size` from it and drops the variation on the
  very first hover over a hint.
* Fix: a variation that starts before any earlier pointer position is known starts from the pointer itself.
* Test: `go_ui/tests/pv.rs::hover_shows_the_variation_and_leaving_drops_it`.

### pv_index_zero (window only, no switch)
* Python: the middle button plays `upto = self.animating_pv_index or 1e9`; a wheel index of 0 (the wheel brought the
  preview back to its first move) is falsy, so the whole variation is played instead of one move.
* Fix: an index of 0 plays one move; no wheel index still plays the whole variation.
* Test: `go_ui/tests/pv.rs::middle_click_plays_the_variation_up_to_the_wheel_index` (index 1 plays two moves).

### new_game_play_mode (window only, no switch)
* Python (`_do_new_game`): a new game switches the UI to Play mode, a loaded one to Analysis mode.
* Rust bug: `App::new_game` left the mode alone, so a game started after Load SGF stayed in Analysis mode and the
  AI never answered (found by `go_ui/tests/soak.rs`: Load SGF, then New Game against the AI).
* Fix: `new_game` sets Play mode. Not a discrepancy with Python, so no switch.
* Test: `go_ui/tests/play.rs::new_game_after_load_returns_to_play_mode`.

* **Every position analysed (12-02).** The Rust window asked KataGo for analysis only while an aid (dots, top moves,
  policy, territory) was ticked; the fork's `Game.play` analyses every move. With the default aids the panes showed
  "...", the graph stayed empty and two passes ended with "game end" and no score. Now every position is analysed,
  with ownership (the fork's `_enable_ownership: true`; the Rust EngineConfig default had it off).
  Test: `setup_small.rs::passes_on_7x7_give_a_score`.
* **Dialog buttons outside the window (12-02).** The form dialogs' buttons were placed with `parent.width/height`, the
  whole window inside `Modal`: OK / Cancel were never on screen. They use the dialog box's size now.
* **The image's KataGo (12-02).** The AppImage's OpenCL build is `THU/katago/katago.AppDir/AppRun`; the earlier Python
  Go's config paths only fill what the suite does not ship. Test: `engine_paths.rs`.
* **The Analysis tab (PO play-test 12-02, G-1).** Clicking Analysis only flipped `play_mode`, so nothing on screen
  changed. As the fork's `PlayAnalyzeSelect.select_mode` (katrain/qt/widgets.py) it now saves the ticked aids under
  `ui_state/<play|analyze>/analysis_controls` and loads the other mode's (the fork's defaults: Analysis shows the
  evaluation dots, the top moves and the expected territory), and the move tree takes the clock's place in Analysis
  mode (`TimerOrMoveTree`; `tree_view::build_dir(.., across)`, the tree laid sideways). Every mode change goes through
  `App::set_play_mode`. Test: `analysis_mode.rs` (the tab clicked with the pointer); picture from a fresh home with
  `GO_SHOT_SGF`.
* **Teaching mode: what a taken-back move lost (PO play-test 12-02, G-2).** The automatic take-back already says
  "Undid move A1 as it lost 18.2 points…" (the fork's message; checked with the CPU KataGo on 7x7). But Undo pressed by
  the player in teaching mode only cleared the status, so a take-back gave no word on its cost. It now names the
  player's own move and its loss ("Took back D4: it lost 1.3 points.", "…lost no points.", or "…before KataGo had
  judged it."). Test: `teaching_undo.rs`.
* **Commentary: "written by" line and plain errors (analysis-model setting).** The commentary window now ends with one
  line, "written by: online model" or "written by: local model", and a failure is one plain sentence naming the model
  asked (`Config::plain_error`). Rust-only; the line is added by the window, not by `commentary::render`, so the text
  still matches the Python's.
* **A window per player at one computer obeys only that player's device (item 48).** With "Everyone at this computer"
  and "Each player on their own monitor", the host's window and the second player's copy both took every pad, so one
  pad played on both boards, and the copy took the keyboard and the mouse as well. Now each window obeys its own seat
  only (`App::pad_input`, `keys_off`, as Poker does): the keyboard player's window ignores every pad, a pad player's
  window takes that pad alone and ignores the keyboard, other pads and the mouse on the board. Each such window's title
  and a label on the board name its seat ("Go: Black, Ann", or "Go: White" when no name was typed), and the lobby's seat
  dots are black and white, not green and blue. A single-player game and "Share one screen" are unchanged. Rust-only
  (the original program has no play at one computer). Test: `together.rs` (couch_*), iq_sgwplay `lobby.rs`.
* **Network game: one fixed port (item 65a, PO two-computer test 12-06).** The host listens on Go's own port (47830,
  the lobby's port for Go) every time. Hosting again right after leaving could find the old listener still closing; the
  window now waits up to half a second for it. Only when another program holds the port does the game fall back to a
  free one, and the status line says so plainly ("TCP 47830 is busy (another program is using it), so this game is on
  TCP 51234: the guest must add :51234 to this computer's address"); the Network window repeats it. Test:
  `net_host_rules.rs` (a_busy_port_falls_back_and_says_so, the_lobby_hosts_on_gos_fixed_port).
* **Network game: the host's settings rule (item 65b).** The window always opened on a 19x19 board, whatever the saved
  New Game settings were, and while hosting the New Game dialog was refused ("Leave the network game first"), so the
  host could not change the board while waiting; when the guest arrived the game silently took the host's saved size
  (7x7 on the PO's computers), which looked like the guest's settings winning. In a game, the host's New Game ignored
  the values typed in the dialog. Now hosting shows the host's own settings at once and names them in the status line;
  the host's New Game (before, while waiting and during a game) sets size, komi, handicap and rules and saves them; the
  start message also carries the host's clock, which the guest's clock uses for that game without touching the guest's
  saved settings; a guest's New Game is refused with a plain reason. Test: `net_host_rules.rs`
  (the_hosts_settings_rule_and_the_guest_gets_a_line_not_a_card: guest saved 7x7, host 13x13 wins).
* **Network game: no controls card flashing up (item 65c).** At the start of every network game the full controls
  card ("You are: White (Go)", every key and pad line, the suite-wide lines) opened by itself for 8 seconds. It no
  longer opens by itself: one status line says "You are White. The host chose 13x13, komi 7.5, Chinese rules, clock
  5 x 30 s." The card (F1, Back, and the new game-menu entry "Help: Go controls") lists Go's commands only: the "in
  every game of the suite" blocks and the "Y does nothing here" note are gone. Tests: `net_host_rules.rs`
  (the_card_holds_only_gos_own_commands), `common_keys.rs`, `padnav.rs`.

### clock_main_time_per_player (window only, no switch; item 48)
* Python (`ControlsPanel.update_timer`, the fork's `game.main_time_used`): one main time shared by both sides; it only
  ever mattered against the AI, whose time is not counted.
* Fix: each colour has its own main time (`Timer::main_used[colour]`), as every Go clock does; byo-yomi periods were
  already per colour. No differential test covers the clock, so no switch.
* Test: `go_ui/tests/couch_clock.rs::each_colour_has_its_own_main_time`.

### loss_on_time (window only, no switch; item 48)
* Python: when the last byo-yomi period ran out the clock showed 0 in red and nothing happened; the game went on.
* Fix: the side whose last byo-yomi period (or Canadian period) runs out loses, "B+T" / "W+T", saved as RE like a
  resignation; the clock stops. At a network table only that side's own window decides it (its clock rules) and sends
  "timeout"; the other window ends the game when it arrives. A move that arrives in time clears a flag the other
  window's clock had already set.
* Tests: `couch_clock.rs::byo_yomi_last_period_out_loses_on_time`, `canadian_overtime_counts_stones_and_runs_out`,
  `a_local_game_ends_on_time`, `couch_clock_runs_in_both_windows_and_ends_on_time`.

### canadian_overtime (window only, Rust-only addition; item 48)
* Clock settings (F5): "Overtime" Byo-yomi (default, the fork's only kind) or Canadian, with "Canadian stones per
  period" and "Canadian period (minutes)" (`timer/kind`, `timer/canadian_stones`, `timer/canadian_minutes`, saved like
  the other settings). After the main time, N stones must be played in M minutes; when they are, a new period of M
  minutes starts. The clock box shows the period's time left and "/7" (stones left) in place of "X5" (periods left).
* Network: the start message keeps "clock": [main, byo-yomi seconds, periods] and adds "overtime": ["canadian", N, M] or
  ["byoyomi"]; an older guest ignores it (and plays byo-yomi); a guest's own saved kind never comes into the host's
  game. The status line names it ("clock 1 min + 10 stones in 5 min"). The SGF writer records no time settings (no TM
  or OT), so nothing new is written there; a loss on time is saved as RE "B+T" / "W+T".
* Test: `couch_clock.rs::clock_form_offers_canadian_and_saves_it`, `couch_clock_runs_in_both_windows_and_ends_on_time`.

### couch_clock_and_aids (window only, Rust-only; item 48)
* A network table's clock is the table's: the pause button / Pause key in one window pauses or starts the other window
  too ("pause" message), and each move carries the mover's own clock ("clock": [main used, periods used, Canadian
  seconds used, Canadian stones]), so both windows show the same times.
* Couch play (a window per player at one computer): each player ticks the analysis aids of their own window only (a
  couch window's own pad may now reach the aid tick boxes and graph tabs; a network guest's pad still may not). The
  other window is not affected and never shows them. Each window tells the other which aids it has on ("aids"
  message, names only), and both windows' player boxes show each side's name (or colour) and clock ("Black  9:41")
  and that player's aids ("Aids: hints, territory" / "Aids: none"). Outside couch play (one player, sharing one screen, network
  play) the aids and the player boxes are as before.
* Tests: `couch_clock.rs::couch_aids_are_each_players_own_and_both_windows_list_them`,
  `couch_clock_runs_in_both_windows_and_ends_on_time`.

### window_and_text_size (window only, Rust-only; items 13 and 14, PO 12-07)
* F11 puts the board full screen on the monitor it is on, and back, at any time. The menu's Full screen (ticked while
  on; also in a guest seat's pad menu) does the same, and its Window size steps through Remember last size, 1280 x 720,
  1600 x 900 and 1920 x 1080. The choice is kept in `sgw/window_go` (shared code `iq_ui::winmode`); "Remember last
  size" takes the window's size at the close. A window the lobby put on a monitor of its own keeps that placement: the
  saved choice is not applied to it and nothing is saved from it. The menu's Normal text size shows the size now.
* Every Go dialog (the forms: New Game, Players, AI, Clock, Teacher, Settings, Save As, Re-analyze, Tsumego frame,
  Network, Learn, Report, Recovery, the tree menu; About; the file browser; the lobby) is drawn in the board window,
  so it follows the text size and takes Ctrl + / Ctrl - / Ctrl 0 and F11; the forms scroll when taller than the window.
* Test: `keys.rs::a1_text_size_steps_within_the_window_and_is_kept` (F11, Window size, a seat's window).

Rust-only change `BookBackground` (backlog item 2, PO 12-07): the game commentary's prompt now carries the distilled Go
books (crate `iq_books`, data in `data/books/go`, next to the binary in the package): the whole framework, the
reference sections whose headings fit the game's computed facts (where the biggest mistakes fell: opening, fighting,
life and death, endgame; a close count; the engine's figures) within 3000 tokens, and at most two culture entries
whose tags fit, rotating within a program run, with the culture file's rules of use (the practice point may tie one to
the game); no fitting tag gives no culture text. The same game asked again with the same book, prompt and model comes
from the analysis cache (`~/.cache/sgw/analysis/go`). No book data: the prompt as before.
- Test: `go/tests/commentary.rs` `books_*` (fake server only).

### analog_board (window and rules, Rust-only addition; item 72, design section 11)
* New: Go on a real board under a camera. The game menu's "Analog board with the camera..." (Alt+A; also in the pad's
  menu and the command palette) opens the suite's shared camera screens (`iq_ui::analog_ui`) with a Go page. No camera
  gives a plain message and nothing stays open; `GO_ANALOG_DEVICES` (a `:` list, empty means none) replaces the camera
  search. Calibration: the four corners of the outer lines, clicked once (no automatic grid finding).
* Reading (`go_ui/src/analog.rs`): per intersection a disc of 0.35 of the line pitch (median grey, spread,
  colourfulness, share far from the board colour, share dark, the line cross); the board colour of each point is
  learned from the empty board at the start, the wood outside the outer lines gives the light now against then; a hand
  or anything unclear is "cannot read", never "empty"; a stone just inside the limits is read faintly.
* Moves (`go/src/analog.rs`): a steady reading is compared with the engine's position; each candidate is played on a
  copy of the game with `Game::play`, so captures, ko and suicide are the rules engine's own. One new stone of the side
  to move (plus the captures it makes, which may still lie on the board: a reminder names them) is a move; a stone of
  the side that just moved is read as the other side's pass after "Confirm move"; two stones of both colours are the
  two moves in turn; a ko retake or suicide is named and nothing is recorded; a faint stone waits for "Confirm move";
  anything else, held for three times as long, opens "Fix the board" (the differing points, "Take back the last move",
  "Look again"). Pass and Resign are buttons.
* The game is the window's own "two people at one board" game (both human, no teaching, the settings' size, komi,
  handicap and rules; the aids as ticked, both players see them; the clock runs); the record is the usual SGF and the
  end offers the game report. The settings file is not written.
* Not done: free handicap placement read as setup stones, dead stones marked by lifting them after two passes (the
  score is the window's usual one), corner markers on the board.
* Tests: `go/src/analog.rs` (unit), `go_ui/tests/analog.rs` (synthetic pictures: reading accuracy on 19, 13 and 9
  lines with grain, dim sloping light and a hand; a game with a capture lifted late, a ko refused, a hand ignored, a
  faint stone confirmed, both kinds of pass, a resignation and the report; a board put right; the no-camera message;
  the menu entry by pad and Alt+A; every new button by Alt letter and pad point; go.toml byte for byte unchanged).
