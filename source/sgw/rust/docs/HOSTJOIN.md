# Host and Join (PO 12-16, revised 12-17)

Multiplayer has exactly two ways in, **Join** and **Host**, with the same screens and words in all seven games. They
replace the three-way Join a game / Host a networked game / Multiplayer on this PC (a66cdf6). Model:
`iq_sgwplay::lobby::LobbyModel`; drawn by iq_ui's `LobbyPanel`; the waiting room is `iq_lobby::Room` drawn by
`RoomDialog`.

**PO 12-17:** before Join and Host comes the multiplayer setup (who is playing), and Single player starts at once with
the player remembered. This revises the 12-16 rule that more players at one PC live only behind the waiting room's quiet
link: players on this PC now belong in the setup (the link stays, for a late addition).

## PO 12-19 (gomp-1219): Host or Join first, no address before Open lobby, a failed join stays on Join, chat

* **Multiplayer asks Host or Join first** (`Step::Choose`, `LobbyModel::choosing()`, `choose("host"|"join")`): two big
  buttons and nothing else (`SetupView::choose`, `choose_focus`, `host_words`, `join_words`; LobbyPanel's `BigChoice`;
  no OK button). Host and Join mean connecting to another PC; either way the rows come next with "+ A player on this
  PC". Host's rows start with the network row (one player; its arrows change it, x removes it), Join's have none.
  Then Next: Host's screen (password, port, Open lobby) or Join's (the list, the address, Join). Back: network step ->
  rows -> the choice (pad B too; B on the choice cancels). A game's own Join / Host menu item chooses on that step.
* **No address before the lobby is open**: the Host screen says `lobby::OPEN_FIRST` ("Press Open lobby so others can
  join ..."); the waiting room shows the labelled addresses (local network, Tailscale) once it listens.
* **A failed join stays on the join screen** (joining -> connected: the waiting room | failed: the error, Join stays
  on): `LobbyModel::check_join(plan)` (TCP games: `joinprobe::probe_tcp`, connect and close) before the lobby closes
  (week menu, Go, Poker, Kramnik Chess, Bridge); `LobbyModel::join_failed(why)` / `join_error()`; the words are
  `iq_lobby::join_failed` ("Could not join <address>: the host has not opened the lobby (or nothing is listening). Ask
  the host to press Open lobby." + the address kind's words + `sgw netcheck <address>`). A plan whose join fails in
  the game (Go, Poker) opens the join screen again with the error instead of leaving a local board.
* **Chat** (Go): iq_ui's `ChatPanel` (`chat.slint`) and `iq_ui::chat::ChatLog` ("name: text"), shared for every game.
  Go shows it beside the waiting room and as a drawer Enter opens in the game; the host's "Watchers may chat" box (on
  by default); a watcher's line goes through the host (`{"t":"watcher_chat"}`), which says it to everyone.

## The screen flow (PO 12-17)

```
 Week menu / a game's own Multiplayer menu
   |
   +-- Single player --> [ Single player form ]  name + colour filled in from ~/.config/sgw/me.json,
   |                                           Start on at once (framed: Enter / A starts)  --> the game
   |
   +-- Multiplayer ----> [ Setup: who is playing ]
                           You        [Ann ] (colours) < Keyboard >  < Monitor 1 >
                           Player 2   [Bo  ] (colours) < Gamepad 1 > < Monitor 2 >  [x]
                           Network    < up to 2 players >  on the local network or over Tailscale  [x]
                           [+ A player on this PC] [+ Players over the network]
                           (Share one screen / computer players: the game's choosers, under the rows)
                                                                         [ Next ] [ Cancel ]
                              |
                              v
                         [ Join or Host ]   On this PC: Ann (you), Bo. Over the network: up to 2 more players may join.
                           Join: the list (local network + typed before) / an address, a password
                                 --> everyone on this PC joins the host's game together (one list there)
                           Host: password, port, what to tell the others (local network, Tailscale)
                                 --> the waiting room: this PC's players seated, the network seats open
                                 (no network row: "Start" plays on this PC)
                           [ Back ]                                   [ Join | Open the lobby | Start ] [ Cancel ]
```

* **Single player** (`LobbyModel::into_solo`): the remembered name and colour (`iq_sgwplay::me`, one file for every game,
  written whenever a form or setup is accepted) fill the row; Start is on at once and has the pad frame. Without a
  remembered name the colour is pre-chosen (the first) and Start waits for a name.
* **The default controller** (PO 12-17, `iq_pad::default_controller::{preferred_kinds, default_controller}`): every
  entry screen (Single player, row 1, each added row) starts on keyboard and mouse, except Ultimate: a gamepad if one
  is found; Sim Racing: a wheel if found (even with a joystick), else a joystick; the flight sim: a joystick if found.
  The next player on this PC gets the next free one of those, else keyboard and mouse, else any free device. The player
  may choose another on the row. A pure function of a list of (device, kind) pairs (`LobbyModel::with_device_kinds`;
  a device not described counts as a gamepad), so the Linux device list and the Windows backend both feed it.
* **The rows** (`LobbyModel::with_setup`, `iq_sgwplay::lobby::{Step, RowKind, SetupView}`): row 1 is you (remembered).
  "+ A player on this PC" adds a row with a name to type, the next free colour, the next free controller (above) and
  the next free monitor; its chooser steps the pad (a pad another row has is swapped). "+ Players over the network"
  adds one network row; its arrows set how many may join (as many as the free seats; down to 0 removes it). The seats
  the rows do not take are the computer's. Caps: the game's players at one PC (`Rules::max_here`: Poker 4, Bridge 4,
  the others 2) and its seats (Poker 6, Bridge 4, Ultimate 8, Sim Racing 4, the flight sim 4, Go and chess 2). A game
  of two with two players here has no add buttons and says "Go has 2 seats: all are taken."
* **Next** checks the rows as the plan always was (`seats::problems`, named "You", "Player 2"): names, colours, one
  device each, a monitor each unless shared. Join is shown first with only you; Host otherwise; a game's own "Join a
  game" / "Host a game" menu item opens the rows too, and its choice is shown first after them.
* **The plan** a game gets: Host with a network row: mode "host", this PC's players as "here" seats, the network row's
  count as "net" seats. Host without one: mode "local" (everyone here). Join: mode "join", you in `Plan::name` /
  `Plan::colour`, this PC's other players in `Plan::extra` (device, monitor, name, colour).
* **Join together**: Poker, Go and Kramnik Chess start a window for each `Plan::extra` player once the join is made
  (`iq_sgwplay::local::join_together_envs`: the 12-16 `add_env` copy, a guest of the room on the same address and
  password); Sim Racing and the flight sim already seat `extra` as this computer's drivers / pilots. Every player is a
  row of the host's one list.
* **Pad**: Up / Down the rows, each row's × and the add buttons; Left / Right the row's pad (the network row: how many);
  A presses (on a player's row: the letter board for the name); X the next colour; Y the name; Start Next; B Cancel on
  the rows, Back on Join / Host. Keyboard: Tab, Enter (Next / Join / Open the lobby / Start), Esc.
* Two-player games (Go, chess; PO 12-17 "allow watchers"): the rows after the two seats watch. See "Watchers" below.

## Watchers: a game of two (PO 12-17)

PO 12-17: "If it's a two player game, the extra players are just watching. The host can have both same-PC and networked
(local or tailscale) players." Answer to the open question: "yes, allow watchers". Go and Kramnik Chess
(`Rules::watchers`); every other game has more than two seats (Poker, Bridge, Ultimate, Sim Racing, the flight sim), so
none of their modes is strictly two-player.

```
 Go: who is playing
   You        [Ann ] (colours) < Keyboard >     < Monitor 1 >
   Player 2   [Bo  ] (colours) < Gamepad one >  < Monitor 2 >  [x]
   Watching   [Cy  ]           < Gamepad two >  < Monitor 1 >  [x]
   Network    < up to 2 may join: watch or play >  on the local network or over Tailscale  [x]
   [+ Someone on this PC to watch]
   Go has 2 seats: anyone more watches (up to 8).
```

* **Who plays, who watches** (deterministic): the host's own rows take their seats; then the first guests to join take
  the free seats (in the order their hellos arrive; each chooses colour / side as before); anyone who joins once the
  seats are taken watches, and so does a guest whose Join page had "Only watch (do not play)" ticked. A joining PC with
  two players where one seat is free: the first plays, the second watches. At most 8 watch (`iq_lobby::MAX_WATCHERS`);
  a ninth is told "this game is full: 8 people are watching already".
* **The setup's rows**: once the seats are taken, "+ A player on this PC" becomes "+ Someone on this PC to watch" (a
  "Watching" row: a name, a keyboard or pad, a monitor; no colour; `Plan::watchers`, kind "watch"). The network row's
  count goes past the free seats: "up to N may join: watch or play" (`Plan::watch` = how many beyond the seats; the host
  decides nothing more, and the count is what the host expects: anyone beyond the seats may watch, up to 8). Hosting
  with watchers on this PC (or two players here and a network row) is "host": the room opens on the network, this PC's
  second player and its watchers each get a window of their own that joins the room (`SGW_ROOM=1`, `SGW_WATCH=1`).
  The Join page has the "Only watch (do not play)" box (`Plan::watch_only`; LobbyPanel `setup.watch`, act "watch").
* **The one list**: watchers are rows after the seats, seat "Watching", in the order they came ("Cy (you)" in a
  watcher's own room); the status line ends with "2 watching." on every screen; the players' board label and window
  title say "Black, Ann (2 watching)", a watcher's "Cy (watching)". A watcher's room says "Go: watching Ann's table", has
  no Start and its leave button is "Stop watching (Esc)".
* **What a watcher sees**: everything the players see (no game of two hides anything): the room, then the board, every
  move, both clocks (the table's clock settings), pauses, the result and the review position the host leads after the
  game (PO 12-17: not the players' aids; see Aids). Read-only: a watcher's move, pass, draw offer, resignation, pause or Start is refused in
  its own window ("You are watching: only the players move.") and, if anything reaches the host, the host's link
  answers `{"t":"refused"}` and goes no further. A watcher's clock never flags (the players' windows decide).
* **Aids** (the multiplayer aids rule): a watcher may switch on the game's aids for their own window only while the
  host allows aids (the host's "Aids allowed" off forces them off). The saved game (SGF/PGN, PDF) records the players'
  aids only, and no watcher names.
* **Aids are told after the game (PO 12-17, Go and Kramnik Chess: the Poker principle).** "sgw aren't actually 'games'
  in the regular sense, they are simulations of aspects of real life ... You compete hard, do your best, and find out
  years later that somebody else could see your cards the whole time." Nobody learns during the game who has an aid
  on: no dot beside another player's box, no "Aids in use" line, no "Cy (watching)" badge, no words in the title, the
  seat label, the player boxes or the status line, for the other player or for the watchers. Each player's aids show
  in their own window only (chess: the aids line says "Your aids (only you see them): ..."). After the game (a result,
  a resignation, two passes) "Aids used (after the game)" (Go: the menu and a button in the Game report; chess: View
  menu) lists each player and each watcher who had an aid on, with how much of the game and from which move to which;
  it never opens by itself. It keeps the last finished game's list after the next game starts. Every aid is off at
  the start of each game (chess: all but the opening book, PO 12-08); the host's "Aids allowed" is a table rule
  everyone sees (the waiting room's box, and the one line "Host: aids off for everyone"). The windows still tell each
  other their aids during the game (the record needs them); only what is shown changed. The hook is
  `iq_common::aids::AidVisibility` (`AidBoard::with_visibility(AidVisibility::AfterGame)`): `badges`, `strip` (bar the
  host's rule) and `any_for` give nothing, the report and the timeline are kept. The default stays `Live` (poker,
  bridge, the racing and flight games as before until each chooses).
* **Leaving**: a watcher may leave at any time; nobody's game changes (the others hear "Cy stopped watching."). Before
  the start, if a player leaves the waiting room, the watcher who came first takes the seat (`Room::promote_watcher`,
  the link's `promote_watcher`): their window becomes a player's room. During the game a free seat stays as before
  (the left-player offer). The host closing the table tells the watchers ("You stopped watching: the host closed the
  table.").
* **Checks**: a watcher passes the same release and password checks as a player (a wrong password makes that computer
  wait, as for players). Host migration: none exists for Go and chess (the host's table ends with the host), so watchers
  follow the players' rule.

The wire (both games; an older peer ignores the new keys and is sent away as before when the seat is taken):

| From | Message | Meaning |
|---|---|---|
| guest | hello `"watch": true` | only watch (`offer_watch`) |
| host link | `{"t":"watcher","id","name"}`, `watcher_left`, `watcher_aids` (Go: messages; chess: `Event::Watcher` ...) | to the host's window |
| host | `{"t":"watch", ...}` to every watcher (`send_watchers`) | the table: phase room/game, players, watchers, settings, moves (GTP / SAN), clocks, result, view, aids |
| host | `{"t":"watchers","names","aids"}` to the player | who watches (and their aids, for the record; again whenever they change) |
| host link | `{"t":"refused","why"}` | a watcher tried to play |
| watcher | `{"t":"aids","ids"}` | its aids (kept only while the host allows aids; shown to nobody during the game) |

The host resends the table when it changes (without the clocks) and every 3 s (the clocks). Code: `iq_lobby::watch`
(the room), `go::netplay` / `kramnik::net` (`allow_watchers`, `offer_watch`, `send_watchers`, `watcher_list`,
`promote_watcher`), `go_ui::watch`, `kramnik_ui::watch`, `iq_sgwplay::lobby_setup` (`RowKind::Watch`, `net_total`,
`watch_count`, `toggle_watch_only`), `iq_sgwplay::local::{WATCH_ENV, watch_copy}`. Tests: `iq_lobby` (tests.rs),
`iq_sgwplay/tests/setup.rs`, `go/tests/watchers.rs`, `kramnik/tests/watchers.rs`, `go_ui/tests/watchers.rs`,
`kramnik_ui/tests/watchers.rs` (two players and three watchers over the loopback); pictures `go_ui/tests/watchers_shot.rs`,
`kramnik_ui/tests/watchers_shot.rs` (`WATCH_SHOT_DIR`).

Not done: the pad does not reach the Join page's "Only watch" box (mouse, keyboard Tab and Space do); (PO 12-19: a watcher
chats in Go while the host lets watchers chat); a hotseat game (two players sharing one screen) with watchers gives the second player a window of their own.

## Screen 1: Join (the default)

```
 Sim Racing: who is playing                            [ Join ] [ Host ]
 Games on this local network, and addresses typed before:
 | Sim Racing · hosted by Ann · 2 seats free · 192.168.1.20:47700        |
 | my-desk:47700 (typed before)                                          |
 Or type the host's address  [ 192.168.1.20, a Tailscale name like my-desk, or 100.101.102.103 ]
 Your name [ Bo ]  (colours)   Password [ only for a game marked password ]
                                                              [ Join ] [ Cancel ]
```

* The list is everything found on the local network (the beacon) plus the addresses typed before (saved in
  `~/.config/sgw/hosts.json`, newest first, at most 8). Clicking a line fills the address.
* A typed address is a name or an IPv4 address, `:port` when not the game's default. Tailscale needs nothing special:
  its name or 100.x address is simply reachable. Join saves a typed address for next time.
* If nobody answers, the waiting room's red line says: `Could not reach my-desk: is it hosting? Is Tailscale up on both
  PCs?` A wrong or missing password asks for it again in the room (Try again). Another release is refused with the
  release words (listed games say it before Join).
* After Join the guest's waiting room shows the one list; the guest picks a seat or car from those still free.
* (colours): the seven player colours, `iq_sgwplay::seats::PLAYER_COLOURS`: orange, sky blue, violet, yellow, red, pink,
  magenta. PO 12-17: no green (it blended with the grass and the poker felt) and no white (kept for lines, kits and
  the computer's cars); a saved or remembered green is read as violet and a white as magenta (`RETIRED_COLOURS`).

## Screen 2: Host

```
 Sim Racing: who is playing                            [ Join ] [ Host ]
 Car 1   Your seat: Car 1   [ Ann ] (colours)
 < Other players who may join: 2 (at most 3) >
 Password (optional) [      ]   Port [47700]
 Tell the others how to find this game:
   On this local network: it is in their Join list (or they type 192.168.1.20)
   From further away, over Tailscale: they type my-desk (or 100.101.102.103)
                                                       [ Open the lobby ] [ Cancel ]
```

* The host chooses their own seat first, then how many others may join and an optional password, as built on 12-14.
* The local-network address comes from the interfaces; the Tailscale name and address from `tailscale status --json`
  when the command exists and Tailscale runs (never required). Without Tailscale the line says it is not running here.
* Open the lobby starts the game's waiting room (host). With nobody else at this PC and nobody joining, the game is
  simply the host's.

## Screen 3: the waiting room (one list for everyone)

```
 Sim Racing: waiting room (host)
 Grid 1 (pole)  Ann (you, the host)        keyboard
 Grid 2         Cy  (local network)        gamepad: calibrated     Ready
 Grid 3         Di  (over Tailscale)       wheel: calibrated       Ready
 Grid 4         open: nobody yet
 Add another player on this PC                                       <- quiet grey link, collapsed
                                         [ Start Game ] [ Cancel ]
```

Every player is a row of the same list: the host, players added on the host PC, network guests, and a guest PC's
extra players. Passwords, the release check, aids badges (Go and chess: none during the game, PO 12-17), the left prompt and reconnect allowance, seat and car
pickers, the task band, Calibrate controller and the Display panel are unchanged.

### A late addition: Add another player on this PC

PO 12-17: players on this PC are set up on the setup's rows; Join and Host themselves stay simple (no more-player rows,
no name boxes again). The waiting room keeps its small grey link for a player who arrives late (host or guest, while a
seat is free). Opened:

```
 Add another player on this PC
   Played with  < Gamepad 1 >    Monitor  < Monitor 2 >    Name [ Ed ]    [ Add ]  [ Close ]
```

Add starts another window of the game on that monitor for that device; it joins this room like any guest (host PC:
`127.0.0.1`; guest PC: the host's address and password) and appears in the same list. Sim Racing and the flight sim
add the player to this computer's drivers or pilots in the room instead (their race or mission windows start later).
The keyboard and mouse stay with this window; with no free gamepad or controller the panel says to plug one in.

## API (shared crates)

* PO 12-17: `LobbyModel::with_setup()` (rows first), `step()`, `in_setup()`, `setup_rows()`, `add_here()`, `add_net()`,
  `step_net(d)`, `set_net_count(n)`, `remove_row(r)`, `step_row_device(r, d)`, `step_row_screen(r, d)`,
  `set_row_name(r, t)`, `set_row_colour(r, k)`, `next()`, `back()`, `without_setup()` (tests that drive Join / Host
  themselves); `accept()` on the rows is Next. `LobbyView::setup` (`SetupView`). `LobbyPanel` property `setup`
  (`SetupData`, `SetupRowData`) and callback `setup-act(act, row, value, text)`; `iq_ui::lobby_setup_data!` fills it,
  `iq_ui::lobby_setup_act` sends the acts to the model. `iq_sgwplay::me::{load, remember}`;
  `iq_sgwplay::local::join_together_envs`. Screens: `SGW_SHOT_LOBBY=MON SGW_SHOT_SETUP=here=Bo,net=2,next,join`.

* `iq_sgwplay::lobby::MODES` = Join, Host (`KEYS` adds the internal "local": single player, or a game that asks for it
  by key). A saved plan of the old "local" mode opens on Host. The join screen no longer grows "More player" rows when
  a pad is pressed; a pad there drives the form. `LobbyView::mode_words` (a line beside Join / Host) and
  `LobbyView::tell` (hosting: what to tell the others); `LobbyPanel` properties `mode-words`, `tell` (default "": the
  panel looks as before).
* `iq_sgwplay::hosts`: `load()`, `remember(addr)`, `forget(addr)` (`~/.config/sgw/hosts.json`). `LobbyModel::saved`,
  `LobbyModel::forget_saved(i)`; `LobbyView::found` lists them after the games heard; `LobbyView::saved_from` is the
  index of the first saved line. Join remembers a typed address that is not a game heard.
* `iq_sgwplay::tailscale::self_info()` -> `SelfInfo` (name, DNS name, IPv4; None without Tailscale; test hook
  `SGW_TAILSCALE_STATUS=<file>|none`); `LobbyModel::tailscale`; `iq_sgwplay::browser::room_addresses()` = the
  addresses with the Tailscale name as a line of its own, for a waiting room.
* `iq_lobby::AddHere` on `Room::add_here` (None: no link, Bridge as before; `any_time`: offered with no free row);
  `Room::add_offered/add_toggle/add_step/add_name/add_confirm`; `RoomView::add_*`; `RoomDialog` properties `add-text`,
  `add-open`, `add-device`, `add-screen`, `add-name`, `add-note`, callbacks `add-toggle()`, `add-step(which, d)`,
  `add-name-edited(text)`, `add-confirm()`; macro `push_room_add!(win, &view)` (window properties `room-add-*`; name
  the window's callback `room-add-name-edited`, as `room-add-name` is the property). `add_confirm()` returns an
  `AddRequest` (device id, its words, monitor, name).
* `iq_sgwplay::local::add_env(device, screen, name, colour, host, port, password)`: the copy's environment (seat -1,
  `SGW_ROOM=1`); `local::added_in_room()` in the copy: join as the room's guest, not as a host's window;
  `local::free_devices(pads, taken)`, `local::monitor_names()`.
* `iq_sgwplay::seats::Plan::add_local(device, screen, name, colour)`: Sim Racing and the flight sim add a player here
  to the plan (hosting: an open network seat; joining: `extra`).
* `iq_lobby::unreachable(addr, err)`: "Could not reach my-desk: is it hosting? Is Tailscale up on both PCs?"

## Per game

| Game | Host / Join screens | Room link | Added player |
|---|---|---|---|
| Poker, Go, Kramnik Chess | the shared LobbyPanel (week menu, the game's own menu: Host a game... / Join a game...) | yes | a copy of the game joins the room (`SGW_ROOM=1`) |
| Sim Racing | week menu LobbyPanel (the launcher's own Drive screen: Single player / Host / Join) | yes | a driver in the plan; the race starts a window for them |
| Flight sim (plain screens) | week menu LobbyPanel | yes (`any_time`) | a pilot in the plan; the game starts a window for them |
| Bridge, Ultimate | their own windows over the same model (12-17: Bridge's LobbyPanel shows the setup rows; Ultimate draws them in its own canvas) | Bridge yes | a copy of the game joins the room |

PO 12-17: every row above opens the setup's rows first (week menu and each game's own menu). Joining with players on this
PC: Poker, Go, chess start a window per player (`join_locals`); Bridge already started copies for `Plan::extra`; Sim
Racing and the flight sim seat `extra` as this computer's drivers / pilots.

### Bridge and Ultimate (PO 12-17)

* Bridge (`biq_ui`, branch setup-1217): its LobbyPanel shows the setup (`lobby-setup`, `lobby-setup-act`); `open_lobby`
  uses `with_setup()`; joining with players here was already a copy each (`start_copies` for `Plan::extra`).
* Ultimate (`vu_view`, branch setup-1217): draws the rows in its own canvas (`ui/lobby.rs`), Back and the summary on
  Join / Host; the setup's players here become its 12-16 added players (host: places opened for them; join: sent to the
  host as this PC's players). The main menu's "Play online" and "Who's playing" are one "Multiplayer" (PO 12-17); "Play
  on this computer only" stays, shown only while a network game is on. Known gap: a joining PC with you on the keyboard
  and the second player on a pad seats both in the host's list, but Ultimate's joiner input gives them one player (both
  on pads works).
