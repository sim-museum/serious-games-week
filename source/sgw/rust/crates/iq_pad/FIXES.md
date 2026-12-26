# iq_pad notes: what changed against earlier behaviour (backlog item 46, the point grid)

The API is written down in the module doc of `src/grid.rs` (open and close, pointing from a stick vector, level 1 and 2, point
list stepping, click, ring and hint data) and the Slint side in `crates/iq_ui/src/pointscan.rs` and `pointpad.rs`.
These notes live here for every game (Go's `tools/go/FIXES.md` was not touched, another agent owns it).

## The design (the PO, 12-06), as built
- **R3** opens a 3x3 grid over the whole window, menu bar included, cells numbered as on the numpad. The **right stick**
  points at a cell: the direction picks the edge or corner. The cell follows the stick with no press.
- The **D-pad** (and LB / RB) steps through the points of the highlighted cell, **A** clicks the chosen point (the grid
  closes). **L3** shows a 3x3 grid inside that cell, the right stick points at a sub-cell, the D-pad steps, A clicks.
  **B** goes back one level, **R3** closes.
- A flight stick (its pad id starts `evdev:`): opened with Back then A (the old chord, kept for joysticks only; a
  calibration-chosen button comes with Sim Racing's work), level 1 only, pointing by steps (hat or stick moves the cell, A
  takes it, the hat steps its points, A clicks).

## Choices where the spec was open (most consistent reading)
- Letting go of the right stick **keeps** the cell it was on (a spring stick returns to the middle on release, and A is
  under the same thumb as the stick, so the stick must be released before A). **Cell 5** is chosen by holding the stick
  lightly off centre (between 15 % and 45 %) for 0.3 s. Opening the grid starts on cell 5.
- A point belongs to a cell when its centre is in it **or** at least a third of it lies in the cell (the PO's Bridge case:
  sub-cell 2 visibly covered the Compare button, whose centre lay in another sub-cell). Centre-in-cell points come first.
- The chosen point is shown as soon as the cell is highlighted (the first in reading order); the D-pad moves on from there.
- Disabled (greyed) controls are points too: the mouse can click them (nothing happens), and the PO could not reach the greyed
  Bid / Play / Compare buttons before. Controls scrolled out of view, faded out, or under an open box are not points.
- The right stick is reported only by sources that are asked (`GilrsPads::with_right_stick`), as events named
  `rstick:<x>:<y>`; programs that do not use the grid see no new event names.

## Why the old search missed controls (found in the Slint code, fixed in `iq_ui::pointscan`)
- The games listed their points by hand (a few buttons, the board), so every other control was missing: menu bar and
  drawer entries, tabs, list rows, check boxes, text fields, the lobby.
- `dialogpad` found a dialog's controls through the accessibility tree but kept only accessible roles that lay **fully**
  inside the box (an overhanging button was dropped), dropped disabled controls, and knew no hand-drawn `TouchArea`.
- The fallback board used only the window below the menu bar and a part's points by centre only.

## Per game
- **Poker**: R3 pad grid over the whole window (menu bar, top bar, table buttons, every dialog box, the lobby); hint strip at
  the bottom ("R3 point", then the grid's keys and the chosen point). Old: both sticks / Back + A, three levels.
- **Kramnik Chess**: the same, plus the dialog windows (Viewer, Post-game, Rating, Academy) as grids of their own; hint in
  the pad key bar (a dialog window has no key bar, so its hint is not shown there).
- **Go**: the same; the board's 361 points keep their own ids, everything else comes from the scan.
- **Week menu and lobby**: the grid works over the menu window and over the lobby panel (also in the games' own lobbies).
  The card text of Poker and Kramnik Chess names R3 (`iq_ui::padnav::card_grid`); Go's card text was not changed.

- **Battle of Britain launcher and plain screens** (item 46, 12-08): the same grid over the whole window. Points from the
  programs' own layout (`bob_launcher::padlayer::BobPad::grid_points`, `bob_screens::padlayer::ScreenPad::grid_points`):
  tabs, the rows on show (they follow the wheel's scroll), a choice row's "<" and ">" (new: `dec:` / `inc:` ids, which the
  mouse's arrows now use too), the bottom button even when greyed, a table's tabs, filters, column titles and rows, the
  buttons, and the whole window while the controls card is open. Keys line starts "R3 point"; card text `card_grid`.
  Tests `tests/pointgrid.rs` in both crates: every point clicked by the virtual pad does exactly what the mouse's click
  there does, and every touch area the window scan finds is a point or a click that does nothing.

## The old two-level board is gone (item 46, 12-08)
Its last users (the flight sim's launcher and screens) moved to the grid. Deleted: `Fallback`, `FbOut`, `Level`,
`points_in` (`iq_pad::fallback`), the board's branches and chord spotter in `Dispatcher`, `Dispatcher::pointing` (every
dispatcher points; `new_pointing` is now the same as `new`), `Buttons::fallback` / `fallback_alt`, `iq_ui::padnav::card`
and `COMMON_PAD`. `ninth` and `digit_at` moved into `iq_pad::grid`; `iq_pad::fallback` re-exports them for the Bridge and
Ultimate tests, and `Dispatcher::fallback` stays as an always-empty field because Bridge's pad layer reads it.

## Week menu (sgw), backlog item 32: the week as a wall calendar (PO 12-05)
| Item | Before | Now |
|---|---|---|
| 32 | A plain grey 4 + 3 button grid, 13 px text; today marked "(today)" and a blue border. | A paper calendar page on the wall with a ring binding and the week's dates ("7 - 13 December 2026"). Seven cells in one row, Monday to Sunday: a coloured day heading (MON..SUN when narrow), the date (Sunday red), a small hand-drawn picture of the game (cards, flying disc, chess pawn, Go stones, bridge hand, racing car, propeller fighter), the game name. Today has a red ring round the date and a red "Today" tab; the keyboard's choice keeps a blue frame. Text 17-36 px; Global settings and About are large buttons reached by Tab (Space or Enter). Up and Down no longer jump four tiles (one row): they keep the day. Window 1120 x 620, minimum 960 x 560. About, Global settings, the Single player / Multiplayer choice and the flight chooser use the calendar paper colour. Code: `crates/sgw/ui/menu.slint` (Cal, DayCell, DayArt, PaperButton), `week.rs` (week_dates, week_range). |
