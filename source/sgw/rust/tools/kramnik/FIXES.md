# Kramnik Rust port: named fixes of the Python's bugs

PO 2026-11-30: do not lock in bugs just to be faithful to the PyQt code; fix them in Rust even if that creates a
discrepancy. The port was made exact first (differential corpora). Each fix is ON by default in
`kramnik::fixes` and is turned off by `KRAMNIK_FIXES=off` (read once) or `fixes::set_all(false)`; every differential
test calls `set_all(false)`, so the Python corpora still match. Old/new tests: `crates/games/kramnik/tests/fixes.rs`.
The Python is read-only and keeps these bugs.

| Fix | What was wrong | Python | What the fix does | Test |
|---|---|---|---|---|
| `RatingPreviewFloor` | The win/draw/loss figures shown before a rated game ignore the rating floor of 100 that `record` applies, so a player near 100 sees a loss of -410 and then loses 10 | rating.py:66 `Profile.preview` (floor at :73) | `preview` clamps each change to `100 - rating` | `rating_preview_respects_the_floor` |
| `SwissByeExhausted` | In a Swiss event with an odd field and at least as many rounds as players, every player has had a bye and `eligible[0]` raises IndexError, so the next round cannot be paired | tournament.py:81-83 `_swiss_round` | When nobody is eligible, byes start over, lowest-ranked first | `swiss_with_more_rounds_than_players_still_pairs` |
| `LessonDoneNeedsAll` | An Academy lesson is ticked as done as soon as its last position is finished or shown (Next, then Show), without doing the others | academy.py:270 `AcademyWindow.on_finished` | Done when every position of the lesson has been finished (solved or shown) since it was opened | `lesson_is_done_only_when_every_position_is_finished` |
| `AdviceFromBooks` | The analysis screen's "General advice" ideas gave bare orders with no "when" and no exception, used jargon ("fix", "pile up", "prophylaxis"), named the game's namesake in the self-capture text, and "Use your space" said the cramped side suffers from trades less (the books say it wants them). PO 12-08 asked for each idea to state a book principle | insight.py `ideas` | `insight::ideas` states each principle with when it applies and when it breaks, from data/books/chess/reference.md and framework.md, with no names. It also adds 11 ideas from the existing features: ahead or behind in material, lead in development, contest the centre, your isolated pawn, pawn majority (new per-wing pawn count `Side::wings`, kept out of `to_json`), count before a pawn ending, bishops on opposite colours, keep your rook active, their knight on an outpost, and cramped. "Use your space" and "Cramped" fire in the middlegame only. With the fix off, `ideas_python` keeps the old texts for the Python comparison. Review: out/advice_review.md. PO 12-14 ("a wall of text"): each text is now one short line of chess shorthand after the title, the main point only (at most 90 characters, one sentence), e.g. "Target their weak pawn on e6 — Blockade it, trade pieces, hit it with rooks." | `advice_states_book_principles_without_names` |
| `NoDuplicateLesson` | PO 12-14: the Academy's fourth lesson, "Opening a file in one move" (a rook or queen takes its own pawn to open a line, 2 positions), was a simpler copy of the fifth, "Freeing a buried piece" | academy.py `LESSONS` | `lessons::lessons()` leaves out key `files` (it stays in data/lessons.json for the Python corpora): seven lessons. A saved tick for it is kept in academy.json and ignored; the other ticks are by key, so they stay on their lessons | `the_duplicate_lesson_is_gone_and_old_progress_still_reads` |
| `NoDuplicateTourBoard` | PO 12-21: the getting-started tour (it opens at the first start) had four boards, and the fourth, a rook taking its own h-pawn with mate (king and rook against a bare king), was a simpler copy of the third (the same mate with more pieces) | academy.py `TourWindow` steps | `academy::tour_steps` takes one mate in one: the tour has three boards (seven pages became six). The page number saved in academy.json is counted in a tour of `tour_len` pages from now on; a step saved by the old tour (no `tour_len`) past the dropped board moves back one (`tour_step_now`), so a player resumes on the same page | `the_tour_has_three_boards_and_an_old_saved_step_still_reads` |
| `FirstOpponentChecked` | PO 12-14: a new player's first game was against Daniel Park (1500), and the opponent box started at the one nearest 1500, whether or not that opponent's engine could start on the PC (a dead opening) | academy.py tour, main window default | `academy::first_opponent`: Daniel Park when `uci_engine::engine_starts` (his own engine, variant file and options give a move within 10 s, once per run) says he plays on this PC, else the strongest Fairy-Stockfish opponent rated 1500 or below whose engine starts (Priya Gill, Arjun Sandhu, Ethan Wong). Used at the first start (no opponent saved), by the tour's Play button and by the first lesson's Play button. Should his engine still fail as that first game starts, the next candidate plays, and when none starts the program's own engine does, with a line saying so. A saved opponent is kept | `tests/first_opponent.rs` |
| `RatingOnlyOpponents` | PO 12-14: the opponent box, the line under it, the opponent chooser, the lesson and puzzle Play buttons and the tour's last page described how each computer opponent plays (its style and bio) | personalities.py styles and bios, academy.py buttons | A player sees name and rating only ("Cindy Lam, rated 1370."; "Play Priya Gill (1250)"); the chooser searches by name. How the opponents play is unchanged | `opponents_show_name_and_rating_only` |
| `NetPlayersLookAhead` | PO 12-14: "an opponent that doesn't calculate at all should be below 1000 elo. Have Cindy at least calculate 1 or 2 moves." The one-node network opponents (Alex 1150, Cindy 1370, Navdeep 1650, Brian 1910: the Kramnik network; Tiffany 1219, Rohit 1385: Maia) played the network's first instinct with no calculation and dropped pieces; none is rated under 1000 | personalities.py `leela_roster`, uci_engine.py `LeelaEngine` | Each looks two plies ahead (`Personality::look`, `uci_engine::guarded_pick`): lc0 gives its move probabilities (`VerboseMoveStats`, one node), the house search scores every move two plies deep plus captures (`search::look_ahead`), and the move is sampled (seeded) at the opponent's temperature among the moves no more than 1.5 pawns below the best found. The temperatures were first raised to keep the labels; `NetPlayersSelfCapture` replaced that (see "Network opponents that look ahead"). Jenny (16 nodes), the searching networks and the Fairy-Stockfish opponents already calculate and are unchanged | `tests/look_ahead.rs` |
| `NoOpponentCategories` | PO 12-14: "Remove the Self-capture specialists filter." The opponent chooser's "Show" list (All opponents / Self-capture specialists / Neural networks (Leela, Maia)) and the New tournament dialog's "Self-capture specialists only" still grouped the computer opponents by how they play, after `RatingOnlyOpponents` cut their texts to name and rating | main window opponent chooser, tournament dialog | Both are gone (`play::show_kinds`, Slint `opponent-kinds`): the chooser filters by rating and name only, the rating boxes move left; a tournament field is drawn from every opponent. The specialists still play as before | `vs_computer.rs` `the_opponent_chooser_filters_and_shows_biographies`, `the_chooser_dialog_works_on_the_real_window` |
| `NetPlayersSelfCapture` | PO 12-14: "Rather than raising the random factor to offset the new two-move lookahead, offset by raising the probability of self-capture moves." 56ec257 had raised the six network opponents' temperatures (Alex 0.7 -> 4.0 ... Rohit 0 -> 1.4) | personalities.py `leela_roster` | K-7 temperatures again (Alex 0.7, Cindy 0.65, Navdeep 0.12, Brian 0.08, Tiffany and Rohit 0); `Personality::self_capture` (`SELF_CAPTURE_PREFS`): when the look-ahead keeps a self-capture (no more than 1.5 pawns below the best, the guard unchanged), one is played with that chance, sampled by the network's probabilities. Alex 100, Cindy 50, Navdeep 25, Brian 15, Tiffany 100, Rohit 50; Alex and Tiffany stay above their labels at 100 (see "Network opponents that look ahead") | `tests/look_ahead.rs` `the_self_capture_preference_stays_inside_the_guard` |
| `SelfCaptureSacrifice` | PO 12-15: Alex (1150) and Tiffany (1219) played about 1375 with every self-capture the 1.5-pawn guard allows; "lower their playing strength to the labelled ratings by adding self-captures that have some benefit but lose material" | personalities.py `leela_roster` | `Personality::self_capture_sac` (`SELF_CAPTURE_SACS`: Alex 75%, Tiffany 50%; every other opponent 0): when no guarded self-capture is played, with that chance the opponent gives up a pawn, knight, bishop or rook by a self-capture that gains something (`search::self_capture_gain`: it gives check, attacks an enemy piece nothing attacked before, or gives its men at least 2 more moves) although the look-ahead finds it more than 1.5 pawns below the best move; it may lose no more than the man itself plus 1.5 pawns (`SAC_SLACK`), so nothing else is left hanging; sampled by the network's probabilities, seeded. No random moves, no queen. Measured: see "Self-captures that give up material" | `tests/look_ahead.rs` `a_sacrifice_gives_up_one_man_for_a_gain` |
| `SeededSecondEngine` | PO 12-15 (found measuring `SelfCaptureSacrifice`): a seeded Fairy-Stockfish opponent with a self-capture appetite (`kansas`) played different games from the same seed: its second engine (the search without self-captures, `off_scores`) was never given the seed and drew its randomness and noise from the clock | uci_engine.py `_off_scores` | With a seed (tests, strength matches) the second engine gets `CM Seed` derived from it (not the first engine's, so their draws do not repeat each other); a game without a seed is unchanged. Daniel Park against Priya and Grace: 1611 +/- 28 before, 1617 +/- 28 after (960 games each) | `persona_anchor` reruns give identical games (`out/chess-1215/k10/dq*.jsonl`) |

Coverage added: `dump_draws.py` -> `draws.jsonl`, replayed by `tests/draws.rs` (fixes off): threefold repetition and
fifty-move draws, one-short games and a pawn move at the 100th half-move.

## Rust-only bugs fixed (not in the Python)

- PO play-test 12-02, K-1 / K-2 (3D board on from the start, maximised 1920x1045, analysis shown, playing the
  computer): a click on a move in the move list and View > 2D board seemed to do nothing. Every window sync (each
  analysis line, clock tick and pointer move over the board) marked the 3D scene for a redraw, and a still picture of
  that board costs 100-300 ms on the UI thread, so the window kept redrawing the same picture and answered late.
  Now `Scene::set_position` / `set_marks` redraw only on a change, a pointer move over the 3D board no longer syncs
  the whole window (21 ms each), and redraws close together use the quick picture with the sharp one after 0.4 s
  still. Tests: `tests/po_clicks.rs` (the move list and View > 2D by pointer; with a copy of the PO's settings in
  PO_TOML; `k1_k2_the_3d_board_redraws_only_on_a_change`).

- Couch play, a monitor per player (PO 12-03): with two players on one PC, the host's own board now opens on its
  seat's monitor (`place_on_screen`, after hosting), as the copy opens on the other. The Python left the host's window
  wherever it was. `tests/together.rs` compares the Python's calls with this one step left out of the Rust's.

## Judged not to be bugs (OPEN_MISMATCHES.md)

- `play_out` draws only: a test-coverage gap of the scripted engines, not a bug. Mate and stalemate are covered by the rules corpus.
- "This table is full" refusal without an interop test, peer-disconnect OS texts, personality files not ported,
  search time limits, `float_roundtrip`, exponent floats in `pyjson`: coverage gaps or deliberate limits.
- Crash restart in Rust and `Clock::uci` returning None when untimed (Python: TypeError on `int(None)`): deliberate Rust
  differences, already the safe behaviour.
- sgwplay: a non-object SGW_PLAN crashes Python and gives None in Rust, strict JSON types, faulty-pad order, non-ASCII
  digits: Rust is the safer side; nothing to lock in.
- sgwplay seat-cap line (item 52): Python says "At most 1 players at one computer in X."; Rust says "Only one player
  can play at this computer in X." (or "At most N players can play ..."). `tests/differential.rs` maps the old wording.
- sgwplay parse_address (item 60, PO 12-06): Python rejects "192.168,254,14:47070"; Rust reads four digit groups joined by commas or spaces as a dotted address (`dotted_slips`).
- sgwplay join problem (item 56, PO 12-06): Python says "Give the host's address (or pick a game found on the LAN)."; Rust says "... found on the local network)". The differential test maps the oracle's wording (`seat_cap_wording`).
- Net: Python crashes on a non-object JSON line or a non-numeric `ply` from the peer; the Rust link already ignores both
  (no switch needed).
- Fifty-move draw is automatic at 100 half-moves and the repetition key includes the en passant square only when a
  pawn can take: both match the rules, not bugs.

## Persona strength check (PO play-test 12-02, K-3: "Park drops pieces and plays well below 1500")

Measured against a deterministic anchor: plain Fairy-Stockfish-kramnik, Threads=1, `go nodes 128` (the strength
ladder's 1493), the same openings and play loop as tools/uci_match.py. Python: `tools/kramnik/persona_vs_anchor.py`
(Kramnik Chess's own PersonalityEngine, read-only); Rust: `crates/games/kramnik/tests/persona_anchor.rs`
(PERSONA_OPENINGS from `openings_dump.py`). The engine binary in the 1719 image is byte-identical to the dev one.

| Persona (rating) | Rust PersonalityEngine | Python PersonalityEngine |
|---|---|---|
| Daniel Park (1500; self-capture specialist, Kansas 70, CM Randomness 8, 183 nodes) | 15.5/24 and 29/48: 44.5/72 = 62%, about 1577 | 12.5/24 and 19/48: 31.5/72 = 44%, about 1451 |
| Navdeep Toor (1650; CM Randomness 50, 225 nodes) | 32/48 = 67%, about 1613 | 17.5/24 and 32/48: 49.5/72 = 69%, about 1630 |
| neutral R1500 (131 nodes) | - | 11/24 = 46%, about 1464 |

Verdict: not a port bug. The Rust driver is the Python's line for line (transcript tests), uses the same binary and
plays at least as strongly; both land on the personas' ratings within the 95% interval (about +/-100 at 48 games).
The real engine's CM randomness is not reproducible run to run (the same seed gave 2.5/6 and 5.0/6), so the check is
statistical. Park's dropped material is his persona: a self-capture specialist ("frees a buried piece by taking his
own pawn") who gives up pawns on purpose. Whether the ladder's 1500 should feel stronger to a club player is a
persona-model question for the PO.

## Persona strength vs human-scale anchors (PO play-test 12-02, K-6: "Park is a pushover, Toor about 1350")

Method: the personas play each other (round robin) and the engine's own `UCI_LimitStrength` + `UCI_Elo` players at
700, 1000, 1300, 1600, 1900 (higher ones at 2300 and 2600 for the strong personas; `go nodes 50000` as a cap),
Threads=1, fixed openings (100 book lines from `openings_dump.py`, two games per line with colours swapped), seeds
fixed where the engine takes one. Ratings are a maximum-likelihood fit with the anchors fixed at their UCI_Elo
(`tools/kramnik/persona_rr.py fit`; a draw counts as half a win and half a loss, so the intervals are a little wide;
+/- is 95%). Driver: `crates/games/kramnik/tests/persona_anchor.rs` (`PLAYER_B`, `GAMES_OUT`, overrides such as
`Daniel Park{adjust=200}`), job runner `persona_rr.py run`. About 2970 games in all, about 50 minutes of wall time,
at most 6 in parallel.

Caveats: UCI_Elo is calibrated for standard chess. This game is a variant with self-capture, and the anchors do not
use it on purpose; the anchor's own strength is not exactly reproducible (it takes its random picks from the clock).
Between runs the same pairing moved by up to +/-100 Elo at 20 games, hence the wide intervals. A rating against an
engine scale is not a rating against people: the PO (about 1250) beats Park although Park scored 72-95% against the
1300 anchor in every run, so the two scales differ by a few hundred points at this level. Park was therefore set at
the top of the allowed band, not the middle.

| Persona | Displayed | Measured before | Measured after |
|---|---|---|---|
| Ethan Wong | 800 | 844 +/- 91 | not changed |
| Arjun Sandhu | 950 | 978 +/- 85 | not changed |
| Priya Gill | 1250 | 1165 +/- 81 | 1195 +/- 108 (adjust 21 -> 60) |
| Daniel Park | 1500 | 1511 +/- 77 | 1614 +/- 78 (CM randomness 8 -> 4, adjust 0 -> 200: 426 nodes, was 183) |
| Navdeep Toor (network engine 1650) | 1650 | 1518 +/- 69 | 1717 +/- 97 (temperature 0.5 -> 0.12, still one node) |
| Grace Liu | 1750 | 1658 +/- 71 | 1741 +/- 98 (adjust 14 -> 80) |
| Owen MacLeod | 2000 | 1735 +/- 76 | 1956 +/- 115 (adjust -138 -> 60) |
| Alex Morrison (network engine 1150) | 1150 | 1394 +/- 105 | 1111 +/- 93 (temperature 0.7 -> 0.8) |
| Cindy Lam (network engine 1370) | 1370 | 1478 +/- 102 | 1365 +/- 95 (temperature 0.6 -> 0.72) |
| Brian Choi (network engine 1910) | 1910 | 1774 +/- 109 | 1905 +/- 89 (temperature 0.3 -> 0.08) |
| Simran Dhillon | 2250 | 1900 +/- 111 | 2180 +/- 91 (adjust -102 -> 400) |
| Kevin Zhang | 2500 | 2037 +/- 109 | 2496 +/- 94 (adjust -41 -> 400) |
| Vivian Chen | 2600 | 2147 +/- 112 | 2563 +/- 96 (adjust -62 -> 450) |
| Lucas Novak | 2850 | above 2600 (84/84 against the 1900, 2300 and 2600 anchors and the specialists) | not tuned: 3096 +/- 186 against the 2600 and 2850 anchors (see below) |

Park after: 110 games against the 1300, 1600 and 1900 anchors only (35.5/40, 24.5/40, 0/30); against the old Park
he scored 76% (+203) over 40 games. Self-play gains overstate the gain against other opponents: the first
intermediate setting (adjust 120, randomness 6) measured 1483 +/- 97 against the anchors although it beat the old Park.
Park's self-captures are flavour, not drops: 30 pawn self-captures in 20 games against the 1300 anchor (about 1.5 a
game), 4 piece self-captures in all, and his average loss per move (referee at 5000 nodes) equals the 1600 anchor's.
The personas below 1800 not listed as tuned and the strong personas are left: Priya, Toor, Grace, Owen and Park used up
the 3000-game cap. The strong personas (displayed from the nodes ladder against a plain engine) measure 350-450 under
their labels against these anchors; the anchors there get 50000 nodes a move while Kevin and Vivian get a few thousand,
so that gap is partly the anchor's budget and needs the PO's call before anything is changed.

K-6b (second round, PO: "change the bot settings so that its ability roughly matches its rating"): the six personas
above were tuned with the same method and anchors. Screening runs (about 450 games) picked the settings; the "after"
figures are fresh runs of the shipped settings, 64-96 games each against two or three anchors bracketing the label
(Alex 1000/1300, Cindy 1300/1600, Brian 1600/1900/2300, Simran 1900/2300/2600, Kevin and Vivian 2300/2600). The
network-engine personas were adjusted by temperature only (one node): Alex and Cindy were too strong, Brian too
weak. The three strong specialists needed a much larger node budget (the node ladder was fitted against a plain
engine, which is far weaker per node than these anchors): Kevin about 12000 nodes a move, Vivian about 20000. The
anchors' own cap of 50000 nodes did not limit them (an anchor level plays under its own skill reduction well before
that); the cap was raised to 2000000 only for the Lucas games. Lucas Novak (full strength, 1 s a move) scored 16/16
against the 2600 anchor and 12/16 (75%) against the engine's top level, 2850: about 190 above that anchor, so his
displayed 2850 is at or under his real ceiling, and the anchor scale ends there; he is not changed.
About 890 games in all (screening plus final), at most 6 in parallel.

The anchor scale (the engine's UCI_Elo, calibrated for standard chess) may be kinder to the bots than a human club player's own scale: the PO, about 1200-1300, beat Park, who beats the 1300 anchor 72-95% of the time. Park stays at about 1600 for now; the PO's next play-test will judge.

## Network opponents re-measured (PO 12-11: "Navdeep is supposed to be 1600+, but played like 1100")

Method: `tests/persona_anchor.rs` (release build), the CPU lc0 (`KRAMNIK_LC0=engine/lc0-kramnik`, blas), the
contestants at their K-6 settings as opponents, openings from `out/k6/openings.json`, colours alternating, one game at a
time, 52 games in all (about 2 minutes of CPU). Rating: maximum likelihood against the opponents' displayed ratings,
+/- 95%. lc0 has no seed option, so a level above temperature 0 is not reproducible game for game.

| Opponent (setting) | Label | Games | Score | Measured |
|---|---|---|---|---|
| Navdeep Toor (Leela 1650, one node, T 0.12) | 1650 | Park 8, Grace 8 | 10.5/16 | 1752 +/- 189 |
| the same, pooled with the K-6 "after" games against contestants | 1650 | 48 | 31/48 | 1771 +/- 121 |
| Alex Morrison (Leela 1150, T 0.8) | 1150 | Priya 4, Arjun 4 | 5.5/8 | 1262 +/- 279 |
| Cindy Lam (Leela 1370, T 0.72) | 1370 | Priya 4, Park 4 | 2/8 | 1161 +/- 290 |
| Brian Choi (Leela 1910, T 0.08) | 1910 | Grace 4, Owen 4 | 6/8 | 2089 +/- 290 |
| Tiffany Ho (Maia 1100, shown 1219) | 1219 | Priya 4 | 3.5/4 | 1588 +/- 515 |
| Rohit Bains (Maia 1300, shown 1385) | 1385 | Priya 2, Park 2 | 3/4 | 1589 +/- 411 |
| Jenny Yang (Maia 1900, shown 1484) | 1484 | Park 4 | 2/4 | 1500 +/- 340 |

Referee (5000 nodes) over the Navdeep games: average loss 55 cp and a 200+ cp mistake every 10 moves against Park
(Park: 52 cp, every 12), 47 cp and every 17 moves against Grace (Grace: the same). On the CPU, Navdeep plays at or above
his label on the contestants' scale, and his mistakes are no more frequent than theirs: nothing in his settings makes
him an 1100 player, so the levels were not re-tuned (the 8-game samples of the other three cannot move the K-6
figures, 64-96 games each). What differed in the PO's game: lc0 ran through the OpenCL driver of the PO's AMD card
(`lc0_backends.json` in the PO's test home), a set-up no measurement covers. `LeelaEngine` now runs every one-node
opponent (the Leela levels and Maia) on the CPU build, where they were measured (one evaluation a move, a few
milliseconds); the searching networks keep the card. The other known gap is the scale itself: the contestants'
ratings sit some hundreds of points above a club player's (the PO, about 1250, beats Park), see K-6.

## Network opponents rated against the contestants (PO 12-11, K-7: "improve the play of any opponent below its rating")

Method: `tests/persona_anchor.rs` (release build) through `persona_rr.py run ... 1` (one game at a time, nice 15),
the CPU lc0 only (`KRAMNIK_LC0=engine/lc0-kramnik`, blas; no GPU probe), openings from `out/k6/openings.json` with a
different offset per pairing, colours alternating. Opponents of each network player: the two or three contestants
whose displayed ratings bracket its label. Ratings: `persona_rr.py fit` with `ANCHORS=` fixing Arjun 950, Priya 1250,
Park 1500, Grace 1750 and Owen 2000 at their displayed ratings (the contestants are the scale, so they are not
themselves measured here; see K-6 for their scale against a club player's). +/- is 95%. The one-node Leela levels
differ only in temperature on the same network, so games at the same temperature are pooled whatever the name.
300 games in all (136 before, 2 tuning rounds of 72 and 76, 16 to re-measure), about 4 minutes of CPU. Data:
`out/k7/{before,t1,t2,t3,pooled}.jsonl`.

| Opponent (setting) | Label | Before | Games | After | Games |
|---|---|---|---|---|---|
| Alex Morrison (Leela 1150) | 1150 | 950 +/- 175 (T 0.8) | 20 | 1185 +/- 123 (T 0.7) | 40 |
| Cindy Lam (Leela 1370) | 1370 | 1198 +/- 125 (T 0.72) | 40 | 1342 +/- 121 (T 0.65) | 36 |
| Navdeep Toor (Leela 1650, T 0.12) | 1650 | 1839 +/- 237 | 12 | not changed | |
| Brian Choi (Leela 1910, T 0.08) | 1910 | 2064 +/- 179 | 20 | not changed | |
| Tiffany Ho (Maia 1100, one node) | 1219 | 1273 +/- 164 | 24 | not changed | |
| Rohit Bains (Maia 1300, one node) | 1385 | 1334 +/- 141 | 32 | not changed | |
| Jenny Yang (Maia 1900) | 1484, now 1900 | 1457 +/- 157 (one node) | 24 | 1903 +/- 141 (16 nodes) | 32 |
| Jenny Yang at 64 nodes (trial, not shipped) | | | | 16/16 against Grace and Owen | 16 |

Alex and Cindy were clearly under their labels (the upper end of the interval below the label) and are now on them
(`LEELA_LEVELS` overrides under `PersonaStrength`: 1150 -> 0.7, 1370 -> 0.65; test
`personalities::k7_tests`). By temperature, pooled: 0.80 950, 0.75 994, 0.72 1198, 0.70 1185, 0.65 1342. Navdeep
and Brian are above their labels (+189, +154) but not clearly by more than 200, so they are not weakened. The three
Maia players measure at their displayed ratings, which are themselves close together (1219, 1385, 1484): that is the
PO's "they all play the same". Their bios say "rated about 1100 / 1300 / 1900", the band the network learned from,
not the rating shown. Nodes are a strong knob for Maia (16 nodes: 1903, 64 nodes: above 2000). PO approved (12-11):
Jenny Yang plays at 16 nodes (`MAIA_1900_NODES`) and shows 1900, her band; Tiffany and Rohit are unchanged at one node,
so the three are now clearly apart (1219, 1385, 1900). Her description says "human-like play learned from games of
players rated about 1900; measured 1900 in Kramnik chess (16 nodes)", and her bio says she checks the natural move with
a very short look ahead. `uci_engine::cpu_only` now covers 1 to 64 nodes (`CPU_ONLY_MAX_NODES`), so she runs on the
CPU build where she was measured and never on the graphics card (OpenCL or CUDA); the searching networks (800 nodes
and more) are unchanged. Under `KRAMNIK_FIXES=off` she is the Python's one-node Maia at 1484. Tests:
`personalities::k7_tests::maia_players_jenny_at_sixteen_nodes_shows_1900`, `uci_engine::cpu_only_tests`.

Named fixes (on by default; `KRAMNIK_FIXES=off` restores the Python; `tests/fixes.rs`):

| Fix | What was wrong | What the fix does |
|---|---|---|
| `PersonaStrength` | (K-7: Alex and Cindy measured 200 and 170 under their labels against the contestants; temperatures 0.7 and 0.65; the three Maia players measured close together, so Jenny Yang plays at 16 nodes and shows 1900) (K-6b adds Alex, Cindy, Brian, Simran, Kevin and Vivian: Alex and Cindy measured above their labels, the other four 90 to 450 below) Park, Priya, Grace, Owen and Toor measure below (Owen -265, Toor -130, Grace -90, Priya -85) or, for a club player, not above (Park) their displayed rating | the knobs above (`specialists()`, `LEELA_LEVELS` entry 1650); the style, bio and self-capture settings are unchanged |
| `ResignLaterForClub` | An opponent resigns once it is 5 pawns down and the house engine says -900 for 2 of its turns in a row, from ply 16 (8th move). A game in which Park fell that far behind by the 9th move ended there (not reproduced; the rule fires exactly as written). The rule worked as written, but a 1200-1500 opponent is not lost that early against a club player | opponents under 1800 resign from ply 40 and after 3 hopeless turns (`ai::resign_policy`, set by the play screen); 1800 and over keep 16 / 2 |

Rust-only change `CoachWrittenBy` (analysis-model setting): the coach window ends with a separate last line "written by: online model" (or "local model"), added by the window and not by `coach_notes::window_text`, so a comparison with the Python text needs no stripping. A failure is one plain sentence naming the model asked (`Config::plain_error`) behind "The coach is not available:".

Rust-only change `CouchWindowPerSeat` (item 48): with "Everyone at this computer" and "Each player on their own monitor", the host's window and the second player's copy both took every pad (one pad moved pieces on both boards), and the copy took the keyboard and the mouse as well, as in the Python. Now each window obeys its own seat only (`App::pad_input`, `keys_off`, as Poker does): the keyboard player's window ignores every pad, a pad player's window takes that pad alone and ignores the keyboard, other pads and the mouse on the board. Each such window's title and a label on the board name its seat ("Kramnik Chess: White, Bo", or the colour alone when no name was typed; the copy gets the typed name, not the logic's "Pad player", which it still joins with), and the week menu's lobby shows the seats as white and black dots. A single-player game and "Share one screen" are unchanged. Test: kramnik_ui `together.rs` (couch_*).

Rust-only change `ClockHeldInDialogs` (item 11a): against the computer, a menu, dialog or the resign question holds the player's clock (it ran on while the PO was in a dialog, and a game ended "White ran out of time"). A network game and a game between two people at one board keep both clocks running. The clock display turns orange under 30 seconds and red under 10. The increment and the display were checked and are right. Resigning already asks first, by mouse, keyboard and pad alike. Test: kramnik_ui `clock_hold.rs` and the clock unit tests.

Rust-only change `AnalysisModelEachRequest` (item 11b): the coach window kept the model setting of its first request for as long as the program ran, so changing Online / Local in the week menu had no effect until the next start. Each request now reads the setting, and the saved PGN files name the model that wrote the notes in their annotator line. The week menu's own button (it toggles and shows the current choice) is in another crate and is not changed here. Test: the `dialogs` unit test.

Rust-only change `WalkthroughArrows` (item 11c): stepping through a finished, analysed game, the board shows the next move played as a blue arrow and, when the engine preferred another move, the engine's move as a green arrow; a click on the evaluation graph of the post-game window jumps the board to that point. The full database-style viewer (variations pane, comments) is not built yet.

Rust-only change `StandardPgn` (items 11e and 12): "Save annotated PGN" writes a second file, `kramnik_<stamp>_standard.pgn`, for other chess programs, which reject a piece that takes its own piece. The main line is split into parts at each self-capture (later parts start from a `[SetUp "1"]` / `[FEN]` position, the self-capture is described in a comment), a better line that contains a self-capture is comment text instead of a variation, marks are `?!`, `?`, `??`, scores are `[%eval]`, no movetext line starts with `[`, and there is no `[Variant]` tag (no standard program knows a name for this variant). The opening paragraph gives the game's lessons, and a key move's comment gives the computed reasons (hanging pieces, pawn breaks, an exposed king, what a self-capture opens). Kramnik Chess's own `_annotated.pgn` is kept; both files use plain wording (no engine name). The coach prompt asks for two to four sentences naming the plan, the lever, the weak square and what the better move threatens. Not changed: `annotated_pgn` itself and the frozen corpus in `tools/kramnik/summary_corpus` (outside this change), so `export::native_pgn` applies the plain wording on top of it. Test: kramnik `export.rs`.

Rust-only change `PlainAnnotatedPgn` (item 12): `annotated_pgn` itself now carries the plain wording: the `[Annotator]` tag and the summary comment name the "Kramnik Chess analysis engine" (and the model that wrote the notes, when there are notes), not the engine program; `export::native_pgn` is now the same text. The frozen corpus `tools/kramnik/summary_corpus` was regenerated by its own test (`KRAMNIK_SUMMARY_REGEN=1`, 50000 nodes): the three `.pgn` files changed only in those two names and the line wrapping that follows; the `.json` and `.moves.json` files are unchanged (the facts JSON keeps `settings.engine`, it is data, not player text). Test: kramnik `summary.rs` (frozen corpus, Engine summary line), `export.rs`.

Rust-only change `GameViewer` (items 11c, 11d, 12): "Game viewer" in the post-game window (both tabs, once the analysis is ready) opens a window that steps through the finished game like a chess-database program: the move list (click a move; `?!` `?` `??` in colour, `!` for a best move that won a pawn or more), the board with the blue (move played) and green (engine move) arrows, a comment pane with the same text as the exported PGN, the engine's better line as clickable moves (a line with a self-capture too, it replays in this game), and First / Back / Next / Last, Flip, Close. Keys: Left / Right step, Down enters the better line, Up leaves it, Home / End, Esc closes. Pad: D-pad left / right step, down / up enter and leave the better line, LT / RT first / last, A next, B closes; the ring also reaches every control. Stepping a main-line move also moves the main board (review mode). It reads the analysis the game already has (`kramnik::viewer`, `export::comment_text`), no second analysis path. Test: kramnik `viewer.rs`; pictures `KRAMNIK_SHOT_WINDOW=viewer` (`KRAMNIK_SHOT_SIZE`, `KRAMNIK_SHOT_VIEW=<ply>` or `var:<ply>:<k>`).

Rust-only change `GameViewerDatabase` (item 1, PO 12-09): the game viewer steps through a game as a chess-database program does. The move list carries the notes in place: the comment of a move (grey, two lines; the whole text in the Comment pane) and the engine's better line in brackets (green, a click steps into it) under their move, a Black move after a note on its own "12..." row. An evaluation graph above the Comment pane (a click goes to that point; the main window's graph moves the open viewer too). At a move that was the engine's choice the line pane shows the engine's line and score there. The player's own line: a piece clicked (or dragged) on the viewer board shows its squares (a purple ring for a self-capture) and plays by this variant's rules from any place, the main line, inside the better line or the own line; the game's next move only steps on, the better line's next move steps into it; the line shows under its move in blue, "(your line: ...)", and as clickable moves in the line pane; Up, "Main line" or the pad's up / Y comes back to where it branched. The keyboard's M and the pad's X give a square cursor for it (arrows / D-pad move it, Enter / A picks up and puts down, M, Esc, X or B take it off). Page Up / Page Down, the "Marked" buttons and the pad's LB / RB jump to the previous / next marked move (Page Up / Down were First / Last, Home / End still are; LB / RB were Back / Next, the D-pad still is). The mouse wheel and the mouse's back / forward buttons step. View > Game viewer opens it for any game with moves, a loaded saved game too: without its analysis the post-game analysis runs first and the viewer opens when it is ready. All on by default. Not done: an engine score for the player's own moves; under-promotion on the viewer board (a pawn becomes a queen). Test: kramnik `viewer.rs` (own line, positions, notes in place, engine line, jumps, graph), kramnik_ui `viewer.rs` (saved game to viewer, graph, clicks, square cursor); pictures `KRAMNIK_SHOT_WINDOW=viewer` with `KRAMNIK_SHOT_OWN="<uci> ..."` and `KRAMNIK_SHOT_SEL=<square>`.

Rust-only change `LocalNetworkWording`: the player-facing text says "local network" instead of "LAN" (Host a game menu entry and dialog title, the lobby note "heard on the local network", "Not listening for local network games").

Rust-only change `NoLoginName` (PO rule 12-06): the player's name came from the operating-system login name (`USER`, in a test home "user") when no name was typed, so the game summary, the analysis windows and the PGN headers named White "user". Now the name is the one the player typed, else "You" (`play::player_name`; the computer opponent keeps its own name, and a human playing Black is "You" as Black). A blank typed name counts as none. The network form starts with the same name. Test: kramnik_ui `no_login_name.rs` (scratch HOME with `USER=user`, `LOGNAME=user`).

Rust-only change `ChartNoteWraps`: in the post-game window the note under the evaluation chart ("Point at the chart for the evaluation after each move (+ is good for White).") was one line and was cut off at the right edge. It now wraps onto two lines (the note box is 56 px high, room for two lines at the 130% text size too; the content below moves down with it and the window content height includes it). The Python window showed the same text on one line in a wider frame. Picture: `KRAMNIK_SHOT_WINDOW=postgame` (the post-game window has one fixed width, 560 px, whatever the main window size).

Rust-only change `MultiplayerOwnAids` (item 47a, PO 12-06): against another player every analysis aid was off ("No analysis during a rated game or against another player"). Now, on a screen of the player's own (a network game, or a monitor per player at one computer, whose second window joins over loopback), every aid works for that player only: the analysis column's ticks (suggested moves, opening book, book on board, evaluation, threat, general advice, imbalances, control map), the coach, the board zones, the move hints, the pawn hints and the Mentor. Each window tells the other the aids it has on, by name, whenever the list changes (a new network message `{"t":"aids","names":[...]}`, which an older copy ignores; the Python peer never sends it, and the line then says "not told (an older version)"). Both windows show a small line in the strip above the board, for example "Aids on · White: evaluation · Black: none"; a click on it opens the analysis column. With "Share one screen" (two players at one board) the line says "Aids on, seen by both players (one screen): ...", and turning an aid on says plainly that both players see it. The blunder alert stays for games against the computer (it holds the clock while it asks). A rated game still has no aids. Tests: kramnik_ui `multiplayer.rs` (network pair, couch pair, shared screen); picture: kramnik_ui `aids_line_shot.rs` (`KRAMNIK_K47_SHOT=<png>`).

Rust-only change `MultiplayerClock` (item 47c, PO 12-06: "the game clock never started"): network and couch games were always untimed. Now the host's Time box is the table's time control: it travels in the start message (`"clock": ["fischer", 10, 3]`, as the adjourned-game file names controls; an older guest ignores it and plays untimed), and both boards start White's time at the start, as single play does. The mover's clock goes with each move (`"clock"`: the mover's time left in ms after the move, increment included), so both boards show the same times. Only the window of the side whose time runs decides that it ran out: it ends the game (lost on time, or a draw when the other side cannot mate, as in single play) and sends `{"t":"timeout"}`, and the other board ends the game the same way. A resignation or a lost connection stops the clock. Share one screen was timed already (the window's own Time box). Tests: kramnik_ui `multiplayer.rs` (`the_network_clock_starts_runs_for_the_mover_and_both_agree`, `a_timeout_is_decided_by_the_window_that_ran_out_and_told_to_the_other`, `couch_windows_share_the_clock_and_list_each_others_aids`).

Rust-only change `MultiplayerAidsOff` (PO 12-08): every multiplayer game starts with every analysis aid off: a
network table (host and guest, a monitor per player among them) and two players at one board. All of them: the tick
boxes, the coach box, the board zones, the coach's move hints, the pawn hints, the Mentor's marks on the board, the
cue for the other side and the blunder alert. Each new game at the table starts with them off again; players may
still switch aids on during the game (item 47), and the "Aids on" line tells both players. The player's own choices
are session state, kept aside (`App::aids_kept`, `AidChoices`) at the first multiplayer start; the settings file is
always written from the kept choices, so `kramnik.toml` (its `coach` value among them) never changes because of a
multiplayer game; the choices come back with the next game against the computer (leaving the table starts one). A
"Two players" game played alone kept the saved aids (changed by `MultiplayerBookOn`, below). The Mentor's opening
comment had no switch (now it has one: `MentorCommentSwitch`, below).
- Test: see `MultiplayerBookOn`.

Rust-only change `MultiplayerBookOn` (PO 12-08, second set): every multiplayer game starts with every aid off EXCEPT
the "Opening book" tick, which starts on (the game's opening lines steer the players into varied middlegames); "Book
on board" stays off like the rest. This holds for the network host and guest, two players at one board, and each new
game at the table (`AidChoices::multiplayer`). A "Two players" game picked in the mode box now counts as multiplayer
too, also with no seat plan from the week menu (`App::two_players`, set by `start_fresh`): it starts with only the
book, and the "Aids on, seen by both players (one screen)" line shows. A loaded game or a set-up position on that
board is a study board and has the player's own aids, as does the board the window makes before its settings start
the real game. Settings read while a multiplayer game is on the board go to the kept choices. `kramnik.toml` stays
byte for byte the same through every multiplayer game (its `coach` value among them); the player's own choices come
back with the next game of one player.
Nothing is drawn on the board at the start of a multiplayer game (PO 12-08): the tests read the board's own models
after a redraw (every square's control map, zone, book ring, suggested-move ring, faint pawn and piece-target values,
and the arrow list) and find them empty, also after 1.e4 with a Mentor's line that has squares and arrows; the same
check finds the coverage zones once the player's own aids are back. "Show where a piece can go" (`show_targets`, the
dots of a picked-up piece) is off at every multiplayer start too (PO 12-08: board overlays are for beginners); the
player's own value is kept aside (`App::targets_kept`), saved as theirs, and comes back with the next game of one player.

Rust-only change `MentorCommentSwitch` (PO 12-08): the Mentor's opening comment ("Mentor: ECO name: text" under the
moves on a known opening line) has its own switch: Coach > "The Mentor's opening comment" (Alt+C, then E; in the
game menu for the pad), next to "The Mentor's squares and arrows on the board". It is on in a game of one player, as
before, and off at the start of every multiplayer game. Off, the comment is hidden and the Mentor is not listed on
the "Aids on" line unless its board marks are on. Kept as `mentor_comment` in `kramnik.toml`, from the player's own
choices only: the key is written only once the player switched the comment off (or the file has it), and a file
without it reads as on.
- Test: `kramnik_ui/tests/multiplayer.rs` (`a_network_game_starts_with_only_the_opening_book_for_host_and_guest_and_the_saved_choices_stay`,
  `two_players_from_the_mode_box_start_with_only_the_opening_book_and_a_single_player_game_has_the_saved_ones`,
  `two_players_at_one_board_start_with_only_the_opening_book_and_a_single_player_game_has_the_saved_ones`,
  `a_settings_file_without_the_mentor_comment_key_reads_as_on`); `kramnik_ui/tests/padnav.rs`
  (`the_mentors_opening_comment_has_a_switch_reached_by_alt_letter_and_pad`).

Rust-only check `OwnColourAtBottom` (item 47, auto-flip): on own screens each board already turned to its player's colour at the start of each network game (also after the host's next game swaps the colours), and Flip still turns it. No code change; the behaviour is now covered by kramnik_ui `multiplayer.rs` (`each_player_sees_their_own_colour_at_the_bottom_and_flip_still_works`, and the couch test).

Rust-only change `WindowAndTextSize` (items 13 and 14, PO 12-07): F11 puts the main window full screen on the monitor it is on, and back, at any time; View > Full screen (F, ticked while on; also in a seat's pad menu) does the same, and View > Window size (W) steps through Remember last size, 1280 x 720, 1600 x 900 and 1920 x 1080. The choice is kept in `sgw/window_kramnik` (shared code `iq_ui::winmode`); "Remember last size" is the window size the game already kept, now in the system's pixels (taken at a larger text size it shrank the window at each start) and not taken from a full screen. A window the lobby put on a monitor of its own keeps that placement and saves nothing. The secondary windows (the four Academy windows, Post-Game Analysis with its game summary, Rating history, Tournament, Game viewer) now follow the text size: each grows with it, up to the monitor, and takes Ctrl + / Ctrl - / Ctrl 0 (the game's size, all windows follow) and F11 (that window full screen) itself. In a short window the game summary's coach notes give way to the annotated moves, both scrolling, instead of running under the buttons; the summary uses its whole 760 px width. Tests: kramnik_ui `po_clicks.rs` `a1_text_size_steps_within_the_window_and_is_kept`; pictures: `KRAMNIK_SHOT_WINDOW=postgame|postgame_summary|rating` with `KRAMNIK_SHOT_ZOOM=1.6` and `KRAMNIK_SHOT_SCREEN=1920x1080`.

Rust-only change `BookBackground` (backlog item 2, PO 12-07): the coach's prompt now carries the distilled chess books
(crate `iq_books`, data in `data/books/chess`, next to the binary in the package): the whole framework, the reference
sections whose headings fit the game's facts (tactics, king safety, opening, endgame, self-captures, engine numbers)
within 3000 tokens, and at most two culture entries whose tags fit, rotating within a program run, with the culture
file's rules of use; no fitting tag gives no culture text and the summary keeps its no-names rule. A repeat of the
same game with the same book, prompt and model comes from the analysis cache (`~/.cache/sgw/analysis/kramnik`)
without a model call. No book data: the prompt as before.
- Test: `kramnik/tests/coach_books.rs` (fake server only); `iq_books/tests/books.rs`.

Rust-only change `AnalogBoard` (item 72, design section 3, PO 12-08): Kramnik Chess on a real board with a camera above
it. Players > "Analog board with the camera..." (Alt+P, A; in the pad's menu too) opens the suite's shared set-up and
calibration window (`iq_ui::analog_ui`, a chess board surface: the four corners of the 64 squares clicked or pointed at
with the pad, Accept locks the camera's automatics) with a "Chess" page of its own. No camera: a plain message in the
main window and nothing stays open; `KRAMNIK_ANALOG_DEVICES` (a `:` list, empty means none) replaces the camera search.
"Print the sticker sheet" (Chess page and Sticker sheet page) saves the suite's sheet as `chess_sticker_sheet.pdf` in
`~/sgw/Kramnik Chess`, only when pressed: a marker for each of the 32 pieces on a flat round cap disc for the piece top,
spare queens, rooks and knights for promotions, page two saying which goes where. "Start the game" checks the start
position (and finds which way round the board lies), then the main window starts a game of two players at one board:
the multiplayer rules (only the opening book on), the clock of the Time box, the record kept; the Game type box and
`kramnik.toml` are left as they were. Each move made on the real board is read from steady pictures (markers put on
their squares through the calibration with the parallax of the piece's height; a square is empty only when its middle
is plain and of its own learned colour, anything else is "cannot read", never "gone"), and the legal move of the rules
core that explains the board is played; a hand over the board or a piece in the air is no move. Captures, en passant,
self-captures and promotions follow from the legal moves; the promotion piece comes from the marker (a spare queen) or
is asked (Queen, Rook, Bishop, Knight). "Confirm move" when a square the move changes was not read; a chooser when
more than one move fits; a king carried two squares beside its rook is answered "Castling is not part of Kramnik
Chess". "Fix the board" lists the squares where the real board and the game differ, with "Take back the last move"
(the game) and "Look again" (after putting the real board right); a board put right is picked up by itself. At the end,
"Analyse the game" runs the main window's after-game analysis. Every button has an Alt letter and is a point of the
pad's point grid. Code: `kramnik::analog` (marker IDs, `infer`), `kramnik_ui::analog` (reading a picture, the session),
`kramnik_ui::analog_live` (the window).
- Test: `kramnik/src/analog.rs` (unit tests: a game with capture, en passant, self-capture and both promotions,
  unread squares, a hand, two moves at once, castling and a move out of turn refused); `kramnik_ui/tests/analog.rs`
  (synthetic pictures from `iq_vision::synth`: detection accuracy clean / grain and blur / dim sloping light / a hand,
  a whole game through a fake camera with the board a quarter turn round, the hand ignored, a hidden marker confirmed,
  castling refused and put back, the promotion asked, the board-mismatch recovery both ways, the no-camera message,
  the sticker PDF only when pressed, every new button by Alt letter and pad point, `kramnik.toml` byte for byte).


## Network opponents that look ahead (PO 12-14, `NetPlayersLookAhead`)

Method as K-7: `tests/persona_anchor.rs` (release) through `persona_rr.py run ... 2`, the CPU lc0 only
(`KRAMNIK_LC0=engine/lc0-kramnik`), openings from `out/k6/openings.json`, colours alternating, opponents the
contestants whose ratings bracket the label, fitted with `ANCHORS` Arjun 950, Priya 1250, Park 1500, Grace 1750, Owen
2000. +/- is 95%. 756 games in 5 rounds; data `out/chess-1214/k8/r{1..5}.jsonl`, fits `fit_*.txt`.

With the look-ahead at the K-7 temperatures every one of them played far above its label (round 1, 204 games):
Alex 1643 +/- 175, Cindy 1621 +/- 169, Navdeep 2048 +/- 153, Brian 2158 +/- 184, Tiffany 1562 +/- 157, Rohit
1621 +/- 169: the network's instinct is strong once it stops dropping pieces. The temperature over its move
probabilities (sampled by the program among the moves the look-ahead keeps) brings each back:

| Opponent | Label | Temperature | Measured | Games |
|---|---|---|---|---|
| Alex Morrison (Kramnik network) | 1150 | 4.0 | 1182 +/- 136 | 36 |
| Cindy Lam (Kramnik network) | 1370 | 1.4 | 1431 +/- 141 (1.25: 1431 +/- 141, 1.5: 1325 +/- 96 in 72) | 36 |
| Navdeep Toor (Kramnik network) | 1650 | 0.75 | 1659 +/- 133 | 36 |
| Brian Choi (Kramnik network) | 1910 | 0.5 | 1828 +/- 133 (0.45: 2031 +/- 150) | 36 |
| Tiffany Ho (Maia 1100) | 1219 | 2.5 | 1237 +/- 135 | 36 |
| Rohit Bains (Maia 1300) | 1385 | 1.4 | 1374 +/- 137 | 36 |

The Kramnik network by temperature, pooled: 0.6 1814, 0.65-0.7 about 1630, 0.75 1659, 1.0 1431, 1.5 1325, 2.5 1237,
4.0 1182, 10 1291: sampling almost evenly among the moves that do not drop material is about 1200 at the least, so
Alex at 1150 is at the floor of this design. No label was changed.

Hanging pieces on real positions (`look_ahead::hanging_pieces_on_real_positions`, `LOOK_CHECK=1`: every position of the
PO's games of 12-11 and 12-14, 4 picks each, 708 moves; a drop is a move a 3-ply house search scores 2 pawns or more
below the best): before (lc0 alone, K-7 temperatures) Alex 4.4%, Cindy 3.4%, Navdeep 2.4%, Brian 3.2%, Tiffany 1.1%,
Rohit 1.6%; after (look-ahead, final temperatures) Alex 1.3%, Cindy 0.8%, Navdeep 0.7%, Brian 0.6%, Tiffany 0.7%,
Rohit 0.7% (the rest are deeper tactics than two plies).

### Self-capture preference instead of temperature (PO 12-14, `NetPlayersSelfCapture`)

PO: "Rather than raising the random factor to offset the new two-move lookahead, offset by raising the probability of
self-capture moves." The temperatures are back at K-7 (the look-ahead and its 1.5-pawn guard unchanged), and each
opponent plays one of the self-captures its look-ahead keeps with the chance below. Same method and anchors; 1080 games
in 3 rounds, data and fits `out/chess-1214/k9/s{1..3}.jsonl`, `fit_all.txt` (the 56ec257 settings re-played as a check:
Alex 1291, Cindy 1446, Navdeep 1659, Brian 1859, Tiffany 1237, Rohit 1332). Self-captures in games are the opponent's
own moves in these games; drops are `LOOK_CHECK=1` on the PO's positions (708 moves), as above.

| Opponent | Label | Preference | Measured | Games | Self-captures in games (56ec257 -> now) | On the PO's positions (56ec257 -> now) | Drops 2+ pawns (56ec257 -> now; lc0 alone) |
|---|---|---|---|---|---|---|---|
| Alex Morrison | 1150 | 100% | 1374 +/- 97 | 72 | 4.0% -> 12.8% | 4.4% -> 53.1% | 1.3% -> 2.4% (3.8%) |
| Cindy Lam | 1370 | 50% | 1381 +/- 97 | 72 | 2.2% -> 9.2% | 2.3% -> 29.2% | 0.8% -> 1.7% (4.1%) |
| Navdeep Toor | 1650 | 25% | 1692 +/- 93 | 72 | 0.5% -> 6.8% | 1.7% -> 16.4% | 0.7% -> 0.6% (2.3%) |
| Brian Choi | 1910 | 15% | 1886 +/- 86 | 72 | 0.4% -> 4.3% | 1.4% -> 10.6% | 0.6% -> 0.1% (2.8%) |
| Tiffany Ho (Maia 1100) | 1219 | 100% | 1381 +/- 97 | 72 | 1.8% -> 17.6% | 1.7% -> 53.1% | 0.8% -> 3.1% (2.0%) |
| Rohit Bains (Maia 1300) | 1385 | 50% | 1367 +/- 97 | 72 | 1.1% -> 12.9% | 0.6% -> 28.1% | 0.7% -> 2.0% (1.7%) |

Other points (36 games each unless said): Alex 50% 1509; Cindy 65% 1388, 100% 1305; Navdeep 35% 1737, 50% 1577, 100%
1591; Brian 30% 1751, 50% 1566 (24), 100% 1661 (24); Tiffany 50% 1402, 75% 1402; Rohit 65% 1446, 100% 1291. With no
preference (K-7 temperatures, look-ahead): Alex 1643, Cindy 1621, Navdeep 2048, Brian 2158, Tiffany 1562, Rohit 1621.

Alex and Tiffany do not reach their labels: even at 100% a self-capture inside the guard is on offer in only about one
move in six of a game (12.8% and 17.6% played), almost all of them a pawn (404 of 420, 420 of 440), and the closest is
about 1375-1380, some 225 (Alex) and 160 (Tiffany) above the label. Their labels and the guard are unchanged. The drops
of 2 pawns or more rise for the high preferences (Alex, Cindy, Tiffany, Rohit): a pawn self-capture the 2-ply guard
lets through can cost more at 3 plies; Tiffany and Rohit, whose Maia network knows no self-captures, now drop slightly
more often than lc0 alone.

### Self-captures that give up material (PO 12-15, `SelfCaptureSacrifice`)

PO: "lower their playing strength to the labelled ratings by adding self-captures that have some benefit (e.g. tempo,
positional gain) but lose material, increasing that tendency until the measured rating falls to the label." Alex and
Tiffany keep the look-ahead, the guard, their K-7 temperatures and the 100% preference for guarded self-captures; when
none of those is played, with the chance `self_capture_sac` they play a self-capture that gives up a man (pawn, knight,
bishop or rook, never the queen) for a gain: a check, a new attack on an enemy piece (not a pawn or the king), or an
opened line (their men have at least 2 more moves). The look-ahead must find it below the guard (more than 1.5 pawns
below the best) and no more than the man plus 1.5 pawns below it. The lever is that chance; the gain rule and the loss
limit were set first (an earlier, narrower rule, 4 more moves and the man plus 0.6 pawn, reached only 1284 with Alex at
100%).

Method as above (`persona_anchor` release build through `persona_rr.py run`, CPU lc0, openings `out/k6/openings.json`,
colours alternating), with the near neighbours only: Arjun Sandhu (950) and Priya Gill (1250) fixed as anchors (the
"before" ratings, about 1350, against Priya and Daniel Park (1500)). Every pairing is deterministic: `SEED` fixes both
players, and the contestants' second engine (the self-capture appetite's search without self-captures) is now seeded too
(`off_scores`: it took its randomness from the clock, so the same match gave other results; an unseeded game is
unchanged; Daniel Park against Priya and Grace Liu: 1611 +/- 28 before the change, 1617 +/- 28 after, 960 games each).
Re-running a job gives the same games. Five seeds (11, 23, 37, 41, 53) x 10 openings offsets x 12 games per anchor.
Data `out/chess-1215/k10/` (`fin*.jsonl` final, `bef*.jsonl` before, `r*`/`f*` tuning, `final.txt`). +/- is 95%.

| Opponent | Label | Before (sacrifices 0) | Games | After | Games | Score v Arjun / Priya after |
|---|---|---|---|---|---|---|
| Alex Morrison (Kramnik network, look-ahead) | 1150 | 1349 +/- 33 | 480 (v Priya, Park) | 1140 +/- 22 (75%) | 1200 | 70.9% / 38.7% |
| Tiffany Ho (Maia 1100, look-ahead) | 1219 | 1335 +/- 33 | 480 (v Priya, Park) | 1232 +/- 22 (50%) | 1200 | 80.5% / 50.4% |

Tuning (480 games each, against Arjun and Priya, final rule): Alex 60% 1188, 70% 1147, 75% 1189 (other seeds), 80% 1152,
100% 1059 +/- 34; Tiffany 35% 1259, 45% 1208, 50% 1226 (other seeds), 55% 1223, 70% 1164, 85% 1136, 100% 1105. With
sacrifices off the same 1200-style fit with Arjun included reads Alex 1360 +/- 31, Tiffany 1329 +/- 30 (720 games).

What changes in their games (final, all 1200 games): Alex gives up a piece (knight, bishop or rook) by a self-capture
4.3 times in 100 moves (before 0.5): knights 1207, bishops 835, rooks 488 in 58964 moves; Tiffany 4.0 (before 0.9):
942, 608, 274 in 45800 moves. Pawn self-captures are about as before. On the PO's two games (177 positions), with the
chance at 100% and no other preference, the gains found were 93 opened lines, 23 new attacks, 4 checks.
No other opponent changed: Cindy, Navdeep, Brian and Rohit have no sacrifice chance and draw no extra random number,
and the Fairy-Stockfish opponents only got a seed for their second engine when a seed is given (a test or a match).
