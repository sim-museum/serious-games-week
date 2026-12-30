% Serious Games Week

# rules | How the week works
Seven games, one for each day of the week: Poker, Ultimate, Kramnik Chess, Go, Bridge, Sim Racing and the flight sim. Today's game comes up first; any game can be played on any day.

- Each game has its own help: press F1 inside it.
- The week menu stays open while a game runs; the game's tile says it is running.
- Exit all games (at the top of the calendar) closes every game started from the calendar, with the windows they opened (Replay Lab too).

## rules.days | The days
- Monday: Poker
- Tuesday: Ultimate
- Wednesday: Kramnik Chess
- Thursday: Go
- Friday: Bridge
- Saturday: Sim Racing
- Sunday: the flight sim (Combat Flight Sim 1940)

# howto | How to play
Choose a day's tile and press Enter (pad: A). Then choose Single player or Multiplayer.

## howto.start | Starting a game
- Single player: you play alone against the computer. Your name and colour from last time are filled in, so Start works at once; change them if you like.
- Multiplayer: first who plays (you, each player on this PC, how many may join over the network), then Next: Join or Host.

## howto.flight | Choosing a flight sim
On Sunday a chooser lists the flight sims. The ones that start come first; the others come in a later version and cannot be chosen yet.

# screens | Screens
The week window shows a calendar page with the seven days. Everything else opens on that page.

## screens.calendar | The calendar
One tile per day with the game's picture. Today's tile is chosen when the window opens; a running game's tile says so.

## screens.choice | Single player or Multiplayer
Opens when you start a day: two big buttons. S chooses single player, M multiplayer.

## screens.setup | Multiplayer: who is playing
Row 1 is you. "+ Add another player on this PC (not common)" adds a row with a name, a keyboard or game pad and a monitor; it is only for two people who share this PC, each with their own controller or the keyboard. Each player is given a colour nobody else in the game has (you keep yours from last time when it is free); there is no colour to choose. "+ Players over the network" adds one row that asks only how many may join, on the local network or over Tailscale; they type their own names when they join. Remove takes a row away again (also pad B on the row, or the Delete key), and "Undo the last add" takes back the last row added. A game with two players per PC at most (Ultimate, Sim Racing, the flight sim) adds no third row: you count as one. Next goes on to Join or Host. In a game for two (Go, Kramnik Chess) the rows after the two seats are "Watching" rows: "+ Someone on this PC to watch" adds one (a name, a keyboard or game pad and a monitor), and the network row's count goes past the free seat ("up to 3 may join: watch or play"); at most 8 watch.

## screens.lobby | Join or Host
Host opens the game here: everyone on this PC is seated and the network seats wait for their players (tell them the address shown). With no network row, Start plays on this PC. Join takes everyone on this PC into another computer's game together: pick it from the list or type its address. In a game for two, "Only watch (do not play)" joins everyone on this PC as watchers. Back returns to the players.

## screens.about | About
The suite's version, the games and their licences.

## screens.settings | Global settings
Settings for all games: the analysis model, and the head tracker with its firmware file.

# commands | Commands
What every key, button and click does in the week window.

# settings | Settings
The week window keeps its size, its text size and full screen for next time.

## settings.text | Text size and full screen
Ctrl + and Ctrl - change the text size; Ctrl 0 sets it back. F11 is full screen and back.

## settings.analysis | The analysis model
Global settings choose where the games' written analysis comes from: none, this computer, or an online service with your own key.

## settings.headtracker | The head tracker
Global settings, Head tracking: allow the tracker, and load its firmware file through the file browser.

# aids | Aids
Each game has its own aids (hints, analysis, advice); they are set inside the game. In a multiplayer game everyone sees the aids each player uses, in that player's colour.

# multiplayer | Multiplayer: Host and Join
Choose Multiplayer after starting a day: first who is playing, then Join or Host.

## multiplayer.here | Players on this PC
On the first screen, "+ A player on this PC" adds a row for each player in the room: a name, a colour, a device (keyboard, a gamepad, a wheel or a stick) and a monitor. In a game for two, two players fill it.

## multiplayer.network | Players over the network
"+ Players over the network" adds one row: how many may join. They may be on this local network or far away over Tailscale, two to a PC if they like; each types a name when joining.

## multiplayer.watch | Watching a game for two
Go and Kramnik Chess have two seats; anyone more watches. The first two to sit are the players (the host's rows first); whoever joins after that watches, as does anyone who ticks "Only watch". Watchers are in the same list, marked "Watching", and the list says how many watch ("2 watching"). They see every move, the clocks, the result and the players' aids, but cannot move, resign, pause or change anything, and may leave at any time without stopping the game. If a player leaves the waiting room before the game starts, the watcher who came first takes the seat. A watcher may use the game's aids only when the host allows aids; nobody else sees them, and they are not recorded after the game (watching is learning). At most 8 watch one game.

## multiplayer.host | Host
Host opens the game on this PC: its players are seated, and the others see it in their Join list (or type the address shown). Start it in the waiting room.

## multiplayer.join | Join
Join lists the games on the local network and the addresses typed before; pick one or type the host's address. Everyone on this PC joins together and waits in the room until the host starts.

# reports | Reports and PDF
Each game saves its games, reports and PDFs in your Serious Games Week folder, one folder per game. Open them from the game's own menu.

# troubleshooting | Troubleshooting
If something does not work as expected, look here first.

## troubleshooting.start | A game does not start
The status line under the calendar says why. A game that is still running keeps its tile busy: close it first.

## troubleshooting.pad | The gamepad does nothing
Press a button on it once: the hint line shows its buttons when the week window sees it.

## troubleshooting.network | No tables in Join
All computers must be on the same local network. A firewall may block the games: allow them, then open the lobby again.

@context calendar | The week's calendar -> howto.start
You are on the week's calendar: one tile per day, one game each.

- Left and Right choose a day; Enter or Space opens it.
- Then choose Single player or Multiplayer.
- About and Global settings are the buttons at the top.
- Exit all games, also at the top, closes every game started from here.

@context choice | Single player or Multiplayer -> howto.start
Choose how to play the day's game.

- Single player: alone against the computer, at once.
- Multiplayer: who plays (here and over the network), then Join or Host.
- S or M choose directly; Esc goes back to the calendar.

@context flight | Choosing a flight sim -> howto.flight
Sunday's chooser: the flight sims installed on this computer.

- Up and Down choose, Enter starts, Esc goes back.
- Grey entries come in a later version.

@context setup | Multiplayer: who is playing -> multiplayer.here
Row 1 is you; add each player on this PC (name, device, monitor; colours are given) and, in one row, how many may join over the network.

- Tab moves between the fields, Enter is Next, Esc cancels.
- Pad: Up and Down choose, Left and Right the device or how many, A presses, B on a row removes it, Y name.

@context lobby | Join or Host -> multiplayer
Join another computer's game with everyone on this PC, or Host one here.

- Tab moves between the fields, Enter is Join, Open the lobby or Start, Esc cancels.
- Back (pad: B) returns to the players.

@context about | About -> screens.about
The suite's version, its games and the licences. Esc or OK closes it.

@context settings.ai | Global settings: analysis -> settings.analysis
Choose where the games' written analysis comes from. Esc or Close closes the window.

@context settings.headtracking | Global settings: head tracking -> settings.headtracker
Allow the head tracker and load its firmware. Esc or Close closes the window.

@context filebrowser | Choosing a file -> settings.headtracker
The file browser for the head tracker's firmware: choose a folder and a file, Enter takes it, Esc cancels.
