# Controls audit: pokerIQ, Kramnik chess and Go (Serious Games Week)

The suite's rules are in `docs/MULTIPLAYER.md` section 2 (F1 card, Tab held, Esc game menu, Enter chat; LB + RB held on
the pad). This file records what each of the three Rust + Slint games did when the audit started ("before"), what it does
now ("now") and where the code is. Line numbers are those of the tree after the fixes.

`P` = `crates/games/poker_ui/src`, `K` = `crates/games/kramnik_ui/src`, `G` = `crates/games/go_ui/src`,
`U` = `crates/iq_ui/src` (shared). Tests: `crates/games/<game>_ui/tests/padnav.rs`.

Legend: **ok** worked before; **gap** did not work; **fixed** gap closed in this change.

## 1. Keyboard and mouse

| Item | pokerIQ | Kramnik chess | Go |
|---|---|---|---|
| F1 controls card | before: gap (no card). now: fixed, works over every dialog, `P/lib.rs:1795`, card `P/common_keys.rs:10` | ok, `K/lib.rs:1982`, card `K/padnav.rs:26` | ok, `G/common_keys.rs:63`; before: dead while a dialog or form was open (and after a form had been closed, see note 1); now over everything, `G/lib.rs:1701` |
| Tab held = who is playing | before: gap. now: fixed, any game state, `P/lib.rs:1809`, release `P/lib.rs:1932`, text `P/common_keys.rs:29` | before: only in a network game or with a pad seat. now: every game state (`K/lib.rs:1995`, release `K/lib.rs:2045`, text `K/padnav.rs:55`) | ok, `G/lib.rs:1739`, release `G/lib.rs:1596`, text `G/common_keys.rs:38` |
| Esc = game menu | before: gap (Esc only left the zoom, TOM view, spectating). now: fixed, opens the command palette, `P/lib.rs:1919` | ok, opens the command palette, `K/lib.rs:2016` | ok, opens the menu drawer, `G/lib.rs:1748` |
| Esc closes the top dialog first | before: gap (only raise / confirm box, history). now: fixed for card, palette, raise, confirm, game over, lobby, file browser, learning window, Preferences, summary, history, spectating view (`P/lib.rs:1803`, `P/padnav.rs:134`) | before: dialog 1-8, card, About (own key), but the lobby was not closed (Esc opened the menu over it). now: fixed, `K/lib.rs:2000` | before: gap (forms, New Game, message and the lobby ignored Esc; the file browser and About closed themselves). now: card, then lobby, then form / dialog, then the menu drawer (`G/lib.rs:1707`) |
| Enter = chat in a network game | before: gap. now: fixed, opens the table chat, `P/lib.rs:1866` | ok, `K/lib.rs:2019` | ok, opens the Network window with the chat line, `G/lib.rs:1755` |
| Ctrl+K palette | ok, `P/lib.rs:1842` | ok, `K/lib.rs:1975` | ok, `G/lib.rs:1693` |
| Numpad zoom | ok, `P/lib.rs:1926` (shared `iq_common::zoom`) | ok, `K/lib.rs:2039` | ok, `G/lib.rs:1887` |

Notes.
1. Go: a closed form left its title in the window, and the common keys read "title not empty" as "a dialog is up", so after
   the first form (players, AI settings, report ...) F1, Tab and Esc stopped working for the rest of the session. Fixed in
   `G/lib.rs` (`sync`: the title is cleared when no form is open).
2. A dialog that grabs the keyboard focus itself (the shared About box, the file browser, the palette) handles Esc itself;
   the games' own handlers cover every other dialog.

## 2. Pad (A / B / D-pad / shoulders)

The same words in every game (shared texts and helpers in `U/padnav.rs`): Start = game menu (OK in a form or question),
Back = controls card, D-pad = choose, A = use, B = close, LB / RB = previous / next control, LB + RB together = who is
playing.

| Item | pokerIQ | Kramnik chess | Go |
|---|---|---|---|
| In the game itself | before: gap (no pad support at all). now: fixed. A check or call, X raise, Y fold, RB new hand; watching as a folded player: left / right step, B closes, `P/padnav.rs:208` | ok: stick / D-pad moves the frame, A picks up and puts down, B lets go (`K/together_ui.rs:222`, rules in `kramnik::together`) | ok: D-pad moves the frame, A plays, Y passes, B nothing (`G/together_ui.rs:227`) |
| Game menu (Start) | before: gap. now: fixed, opens the palette; D-pad / LB / RB choose, A runs, B or Start closes, `P/padnav.rs:149` | ok, palette, `K/padnav.rs:161` | before: gap. now: fixed, opens the menu drawer with a highlighted row (`menu-sel`); D-pad / LB / RB choose, A runs, B closes, `G/padnav.rs:153` |
| Command palette | before: gap. now: fixed | ok | before: gap. now: fixed, `G/padnav.rs:94` |
| File browser | before: gap. now: fixed, shared mapping `iq_ui::padnav::fb_pad` (up / down rows, left / LB up a folder, A open or choose, Start Open / Save, B cancel, overwrite question A yes / B no), `P/padnav.rs:175` | before: no overwrite answer. now: shared mapping, `K/padnav.rs:242` | before: gap. now: fixed, `G/padnav.rs:110` |
| About | before: gap (could not be closed). now: fixed, A / B / Start close, `P/padnav.rs:273` | before: gap. now: fixed, A / B / Start close, `K/padnav.rs:153` | before: gap. now: fixed, `G/padnav.rs:130` |
| Settings / preferences / forms | before: gap. now: fixed, Preferences: D-pad rows, A or left / right ticks a box or changes a bot, Start saves, B cancels, `P/padnav.rs:237` | Kramnik has no settings dialog; its question, opponent chooser, host / join and tournament forms were ok (`K/padnav.rs:186`) | before: gap. now: fixed, forms: D-pad / LB / RB rows (highlighted), left / right a choice or a row of buttons, A tick / button, Start the first button (Apply) or Close, B cancel, `G/padnav.rs:193` |
| Raise, confirm, game-over boxes | before: gap. now: fixed, raise: left / right one big blind, LT / RT five, X least, Y all in, A OK, B cancel; confirm and game over: A / B, `P/padnav.rs:220` | not applicable (the question box is `dialog 4`, ok) | not applicable |
| Lobby | before: gap (lobby opened with no pads, pad presses ignored). now: fixed, pads listed, A takes a place (`P/padnav.rs:46`, `P/hubapp.rs` `open_lobby`) | ok (`K/together_ui.rs:225`) | ok (`G/together_ui.rs:294`) |
| Summaries and reports | before: gap. now: fixed. Hand summary / history / learning windows: A, B or Start close, X analyses, up / down change a slider or number, left / right choose a button, `P/padnav.rs:190`, `P/padnav.rs:273` | ok: post-game, rating and academy windows (`K/padnav.rs:272`) | before: gap. now: fixed, the report is a form (above) |
| LB + RB held = who is playing | before: gap. now: fixed, `P/padnav.rs:55` | ok, `K/padnav.rs:41` (now through `U/padnav.rs:lbrb_pair`) | before: gap. now: fixed, `G/padnav.rs:29` |
| Back = controls card | before: gap. now: fixed | ok | before: gap. now: fixed |

## 3. What the F1 card says against what works

| Game | Before | Now |
|---|---|---|
| pokerIQ | no card | `P/common_keys.rs:10` (own keys and pad) followed by the shared lines of `U/padnav.rs`; a test checks each named key |
| Kramnik chess | listed "Ctrl+K the same" and "Start OK", "A use" for dialogs the pad could not drive (About) | `K/padnav.rs:26` plus the shared lines; every pad line is now true; the test checks the needles |
| Go | keyboard lines only; the suite's pad keys were absent although only the board and the lobby had pads; "Enter: AI move" was wrong in a network game | `G/common_keys.rs:13`: own keys, own pad lines (D-pad / A / Y), shared lines; test checks the needles |

## 4. Left alone (named, not fixed)

* Every extra pad in pokerIQ drives the one player at this computer (the table has one seat per computer). The lobby lists
  the pads; the seats beyond the first are not used by the table.
* Only Go shows the "You are" card at the start of a network game (`G/common_keys.rs:69`); Kramnik chess and pokerIQ have
  no such card yet (the F1 card and Tab show the seats, but not "You are: ..." for eight seconds).
* Text boxes (file name, chat line, host address, port) are typed with the keyboard; a pad can only accept or cancel.
* The shared About box and the palette take the keyboard focus, so F1 pressed while they are open reaches neither (Esc,
  Enter and B close them).
