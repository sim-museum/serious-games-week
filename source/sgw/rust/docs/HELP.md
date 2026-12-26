# Context help (PO 12-16)

F1 (or Help in the game menu, or the pad's Back) opens the help **inside the game's own window** (no new window), on
the screen the player is on, in three pages:

1. **This screen**: what the player is doing now, in plain words (a short paragraph and bullet lines).
2. **Commands**: the commands that work *now*, drawn on the player's device: keyboard (live keys lit, modifiers in
   blue, a list under the drawing), mouse, gamepad, and where a game uses them the wheel and pedals or the flight
   stick (labels with a line to each live control). The player's own device opens first; the others are tabs.
3. **All help**: every topic of the game as a tree, read like an info reader; the topic under the cursor is shown on
   the right.

Esc (or F1 again, or the pad's Back) closes it. While it is open it takes every key but F11 and the text size.

| Help's keys | Keyboard | Pad | Mouse |
|---|---|---|---|
| next / previous page | Tab / Shift+Tab, 1 2 3 | RB / LB | the page tabs |
| device (page 2) | Left / Right | D-pad left / right | the device tabs |
| tree: move | Up / Down, Page Up / Down, Home / End | D-pad up / down, LT / RT | click a row |
| tree: open / close a node, go up | Right / Left | D-pad right / left | click the row again |
| read the topic (focus the text) | Enter | A | click the text |
| back | Backspace | B | |
| search | `/`, then type; Enter reads the first hit; Esc stops | | |
| close | Esc, F1 | Back, Start | Close (Esc) |

## The pieces

| Piece | Where | What |
|---|---|---|
| model | `crates/iq_help` (no UI toolkit, no deps) | `Book` (topics tree + contexts), `Binding` (a live command), `Layout` (device drawings in units), `CommandMap` (a drawing with its live controls lit, callouts, list), `Help` (the pages, tabs and tree navigation: `key`, `click`, `view`) |
| Slint view | `crates/iq_ui/ui/help.slint` | `HelpView` (the overlay), the `HelpData` global it reads, and its structs `HelpPart`, `HelpCallout`, `HelpLegendRow`, `HelpTreeRow` |
| Slint glue | `crates/iq_ui/src/help.rs` | `help_bridge!(Window)` writes `help_push(&win, &view)` and `help_clicks(&win, f)`; `key_of(text, shift)` (a Slint key as a `HelpKey`); `help_takes`; the suite's shared bindings `suite_keys`, `suite_pad(&Buttons)`, `dialog_bindings`, `menu_bindings` (from iq_pad's button table) |
| reference game | `crates/games/go_ui/src/help.rs`, `help/go.md`, `tests/help.rs`, `tests/help_shot.rs` | the first game wired; copy its shape |

### The book (one text file per game, `include_str!`)

```text
% Go                                        the book's title ("Help: Go")
# rules | Rules                             a top topic: id | title
Short paragraphs; "- " lines are bullets.
## rules.ko | Ko                            one # more = a child of the topic above
@context play | Playing a game -> howto.play
What the player sees and does here (page 1). The id is the game's context id; -> names the topic "Read more" opens.
```

Every book has the nine top sections of `iq_help::SECTIONS`: `rules`, `howto`, `screens`, `commands`, `settings`,
`aids`, `multiplayer`, `reports`, `troubleshooting` (a game may add more). `add_command_topics` writes one topic per
context under `commands` from the live bindings, so the tree holds every command; keep the game's old controls card
text as `commands.card` ("All keys in one list") so nothing is lost.

### Bindings: from the game's own tables

```rust
Binding::key("Ctrl+Z", "undo").group("On the board")
Binding::keys(&["Left", "Z"], "one move back")              // alternatives
Binding::keys(&nine_chords, "zoom").shown("Numpad 1-9")      // how the list writes it
Binding::mouse("Left" | "Right" | "Middle" | "Wheel" | "Move", "...")
Binding::pad("A" | "B" | "X" | "Y" | "LB" | "RB" | "LT" | "RT" | "Back" | "Start" | "L3" | "R3" | "LS" | "RS" | "Dpad" | "DpadUp" ..., "...")
Binding::new(Device::Pad, &["LB+RB"], "together: who is playing")
Binding::wheel("Steer" | "Throttle" | "Brake" | "Clutch" | "PaddleLeft" | "PaddleRight" | "Button1".."Button4", "...")
Binding::stick("Stick" | "StickX" | "StickY" | "Trigger" | "Hat" | "Button2".."Button4" | "ThrottleLever" | "Rudder", "...")
```

Rule: the help's commands come from the **same table the game's dispatcher reads**, or from a table that a test
sweeps against the dispatcher. Go keeps its key handler as two pure functions (`board_key_raw`, `file_key_raw`) and
two tables (`BOARD_KEYS`, `FILE_KEYS`); `tests/help.rs` sweeps every key, plain, with Shift and with Ctrl, and asserts
the function and the table agree both ways. The pad's shared buttons come from `iq_pad::buttons::DEFAULT` (the
suite's button table) through `iq_ui::help::suite_pad`.

### Pick mode on the pad (R3; PO 12-11, revised 12-17)

Every game, the week menu and the shared lobby have the same pick mode, in `iq_pad::grid` (the state machine) and
`iq_pad::screen::Dispatcher` (who gets which press). The joysticks are never used in it; the D-pad does all the moving.

| Step | Pad | What happens |
| --- | --- | --- |
| start | R3 | a 3x3 grid over the window of the player who pressed it (that player's monitor); the middle square highlighted |
| choose a square | D-pad | the highlight moves one square; it wraps round at the edges |
| into the square | A | the D-pad (and LB / RB) now steps through the clickable points inside it: left / right in reading order, up / down to the nearest point above / below; it wraps round |
| click | A | the chosen point is clicked as the mouse would; pick mode ends |
| finer grid | L3 (instead of A) | a 3x3 grid inside the square (level 2, the last level: L3 there does nothing); D-pad, A, A as above |
| back | B | one level: the points -> their grid; level 2 -> level 1 (the split square highlighted); level 1 -> pick mode ends |

While the grid is open the Dispatcher keeps every press, the sticks and the D-pad from the game. The help's bindings for
R3 and L3 come from `iq_ui::help::suite_pad` (and Kramnik's `window_pad`, the flight sim's plain screens, Sim Racing's
`grid` context), the controls card's lines from `iq_ui::padnav::COMMON_PAD_GRID`. Only the window of the player whose pad
it is takes the press: a copy for another player here obeys its own pad, and the window that started copies drops
their pads (`pads_elsewhere` in Poker, Go, Kramnik; `PadNav::elsewhere` / `own_only` in Bridge; `--pad` for the flight
sim's plain screens; Ultimate's second player's R3 opens nothing on the first window while the second view is open).

### Wiring a Slint game (what Go does)

1. `Cargo.toml`: `iq_help = { path = "../../iq_help" }`.
2. `ui/main.slint`: `import { HelpView, HelpData, HelpPart, HelpCallout, HelpLegendRow, HelpTreeRow } from "help.slint";`
   and `export { HelpData, HelpPart, HelpCallout, HelpLegendRow, HelpTreeRow }`; replace the old card overlay by
   `if root.card-open: HelpView { x: 0px; y: 0px; width: root.width; height: root.height; }` as the **last** child of
   the window (over every dialog).
3. `src/help.rs`: the book, `CONTEXTS` (every screen id), `bindings(ctx)`, `App::help_context(&win)`,
   `help_sync` (open on the context when the card flag turns on; close when it turns off), `help_key`, `help_pad`,
   `help_click`, and `iq_ui::help_bridge!(MainWindow);`.
4. The App gets `help: iq_help::Help`; `sync` calls `help_sync` then `help_push` when open; the key handler gives the
   help every key first while open (`help_key`); the pad loop gives it every press (`help_pad`); `help_clicks`
   wires the view's clicks.
5. Tests: `iq_help::audit(&book, &contexts)` is empty (sections, every context has a description and a topic, every
   binding drawn and listed, the tree reaches every topic); the sweep; F1 / Help / pad Back open it on the right
   context; keyboard-only, mouse and pad walk it; Esc closes; pictures with a platform that counts windows (none
   added).

## The games wired (12-16)

| Game | Crate(s) | Book | Contexts | Opens with |
|---|---|---|---|---|
| Week menu | `sgw` | `help/week.md` | 8 | F1, pad Back |
| Poker | `poker_ui` | `help/poker.md` | 37 | F1, ?, Help > Help..., Alt+L, pad Back |
| Kramnik Chess | `kramnik_ui` | `help/kramnik.md` | 36 (main window and the Academy, post-game, rating, viewer, tournament windows) | F1, Help > Help: this screen, seat menu, pad Back |
| Go | `go_ui` | `help/go.md` | 28 | F1, Help, pad Back |
| Sim Racing | `racer_launcher` (+ race window keys in `racer_view`, `racer`) | `help/racer.md` | 23 (launcher screens, telemetry window; race, finish, replay in the tree) | F1, the ? button, pad menu Help, pad Back |
| Flight sim | `bob_launcher`, `bob_screens` | `bob_screens/help/bob.md` (one book) | 13 launcher + 39 plain screens | F1, the Controls card row, pad Back |

Each has `tests/help.rs` (audit, key sweep, contexts, keyboard / pad / mouse walk) and `tests/help_shot.rs` (pictures in
`/home/user/sgw/out/help-1216/<game>/`, no new window).

## Bridge (/home/user/sgw/FRI/bridgeIQ, Slint)

Bridge uses the same Slint component: add `crates/iq_ui/ui` to its Slint include paths (as for `lobby.slint`) and
depend on `iq_help` and `iq_ui` by path. Then follow "Wiring a Slint game" above. What Bridge has to write:

- `help/bridge.md`: the nine sections (rules of bridge: deal, auction, play, scoring; how to play; screens; settings;
  aids; Host and Join; reports and PDF; troubleshooting), its existing help texts moved in (none lost), and one
  `@context` per screen: the table in the auction, the play (declarer, dummy, defender), the hand's result, the
  lobby, the waiting room, each dialog.
- `CONTEXTS` and `bindings(ctx)` from Bridge's own key and pad tables (a sweep test if the handler is code, not data).
- F1 / Help / pad Back set the help open; Esc closes it.

## Ultimate (/home/user/sgw/TUE/ultimate_rust, Bevy)

Bevy cannot use the Slint view, so Ultimate uses the model only (`iq_help` has no dependencies):

- `Help::open_at(ctx, bindings, devices, pad)`, then each frame `Help::view()` gives a `View`: the page, the context's
  title and text, the device tabs, the `CommandMap` (`parts`: rounded rectangles in device units with `lit`
  Body / Off / Live / Modifier, a label, and `hole` (a ring such as the wheel rim: draw its border only); `callouts`: from a control's centre to a label point, left or right
  column; `legend`: rows with column and row numbers), the tree's visible `rows` (depth, title, has children, open),
  the cursor, the topic's title, path and text, the scroll in lines, the search, and the hint line.
- Scale the map: `u = min(area_w / map.w, area_h / map.h)`; each part is a sprite or UI node at `(x*u, y*u)` of size
  `(w*u, h*u)` with corner radius `r*u`. Draw bodies, then callout lines, then controls, then the labels.
- Keys: map Bevy's `KeyCode` to `HelpKey` (arrows, Enter, Backspace, Esc, F1, Tab, Page Up/Down, Home/End, typed
  characters for the search); pads: `iq_help::pad_key(name)` takes iq_pad's names; clicks: `Help::click(Click::..)`.
- Contexts to write: the practice drill selected (one per drill: what it trains, how to start and stop it), the match
  (attack, defence, a pull, a stoppage), the menus, the lobby, replays. Bindings from Ultimate's input maps.
- The defence context says (PO 12-17): move your defender with the stick or arrow keys on defence; with the stick
  untouched she stands (the computer still catches or blocks a disc that comes within her reach). Settings, "Computer
  runs my defender" (off by default, each player her own): ON, the computer runs her and the stick takes over.

## Limits

- The help does not open inside the Sim Racing race window (Bevy) nor inside the flight sim's 3D window (a separate
  program): their commands are in the launcher's tree and command maps.

- Dialog and form contexts list the suite's dialog keys (Tab, arrows, Space, Enter, Esc; D-pad, A, B, Start), not
  each field's own keys.
- A key that works only in a corner case (Ctrl+Shift chords that the handler treats as Ctrl) is listed in its main
  chord only; the sweep covers plain, Shift and Ctrl.
