% Go

# rules | Rules
Go is played on the points where the lines cross. Black plays first; then the players take turns, one stone per move.
A stone never moves once played. At the end, the player with more area (and captures, and komi) wins.

## rules.liberties | Liberties and captures
The empty points next to a stone (left, right, above, below) are its liberties. Stones of one colour that touch along the lines form a group and share their liberties.

- A group with no liberty left is captured: its stones come off the board.
- You may not play a stone that has no liberty, unless it captures.

## rules.ko | Ko
A ko is a single stone that could be captured back at once, again and again.

- After a ko capture, the other player must play somewhere else first.
- Then the ko may be taken back.

## rules.end | The end of the game
The game ends when both players pass one after the other, or when one player resigns.

- Dead stones (stones that could not escape capture) are taken off.
- The game counts the area and adds komi, the points White gets for playing second.

## rules.handicap | Handicap and komi
A weaker player may take Black with extra stones (handicap) placed before White's first move.

- New Game sets the board size (19, 13, 9 or 7 lines), komi and handicap.
- With a handicap, komi is usually small (0.5).

## rules.time | The clock
The clock can give each player main time and then byo-yomi (extra periods) or Canadian time.

- Your clock runs only on your turn.
- Pause stops it in a game on one computer; in a network game the host's clock counts.

# howto | How to play
Start a game from the game menu (Esc): New Game, then choose who plays each colour in Player setup.

## howto.play | Playing a game
Click an empty point to play there. A pad player frames a point with the D-pad and plays with A.

- P passes, Ctrl+Z takes a move back.
- Enter asks the computer to play the next move.
- The status line shows whose turn it is and the last thing that happened.

## howto.analyze | Analysis mode and variations
In analysis mode the engine shows its best moves while you step through the game. The side column lists the variation
commands while you are in analysis mode or reviewing a finished game; the menu (Esc) has them under "Variations".

- Click a point to try a move there: a new variation. The game stays as it was. A pad player frames the point and presses A.
- Left and Right step one move, Shift with them ten; Home and End go to the first and last move. On a pad: LT and RT.
- Up and Down go to the variation above or below.
- B goes back to where this variation starts; Shift+B goes back to the game.
- PageUp makes this variation the game's line; C folds or unfolds it; Ctrl+Delete deletes this move and what follows.
- Coloured circles on the board are the top moves; hover one to see its line.
- Space starts or stops continuous analysis.

## howto.review | Reviewing a game
After a game (or in an annotated game) the review card shows the key moments.

- J and Shift+J go to the next and previous key moment.
- V shows the engine's line at this point and comes back.
- Ctrl+E (or "Save with variations" on the review card) saves the game with all variations and its notes as SGF and PDF.
- Variations you make after the game are saved into the game's files when you leave it (a new game, leaving the
  table or closing the window); the status line says where.

## howto.learn | Lessons and problems
Learn (game menu) opens lessons and Go problems.

- A lesson is a game whose comments explain each step.
- A problem opens inside a frame with the answer hidden: a wrong move is taken back, the engine answers as the opponent.
- "Show the solution" adds the engine's line as a variation.

## howto.teacher | Playing with a teacher
A teaching opponent tells you when a move loses points and lets you take it back. Teaching settings choose how strict it is.

# screens | Screens
Each screen of Go, what it shows and what you can do there.

## screens.board | The board
The board fills the middle of the window. Around it: the players and clocks, the graph of the score, the move tree and the notes.

- The info tabs at the side show the analysis, the notes and the advice.
- Zen mode (` or F12) hides the side bars in three steps.

## screens.menu | The game menu
Esc opens the game menu with every command of Go. Each entry shows its key. Ctrl+K searches every command by name.

## screens.forms | Settings forms
New Game, Player setup, Clock, Teaching, AI, General settings, Network, Learn, Report, Re-analyse and Tsumego frame open as forms inside the window. Tab moves between fields, Enter is OK, Esc cancels.

## screens.files | Opening and saving games
Load SGF and Save SGF open the file browser inside the window. Ctrl+O opens a saved game from your games folder.

## screens.lobby | The lobby and the waiting room
"Host or join a game" opens the lobby: who plays where, and the players on the local network. A network game waits in the waiting room until both players press Start.

## screens.analog | The real board under a camera
Alt+A opens the table camera: a camera watches a real board and the game follows the stones you place.

# settings | Settings
Every setting is saved for the next time you play.

## settings.general | General settings
Language, sounds, the engine's strength and the folders for games and reports.

## settings.players | Player setup
Each colour can be a human, the computer at a chosen strength, or a teaching opponent.

## settings.clock | Clock settings
Main time, byo-yomi periods and length, or Canadian time; a time handicap gives the stronger player less time.

## settings.text | Text size and window
Text - and Text + at the top of the side column, or Ctrl - and Ctrl +, change the text size; Ctrl 0 sets it back. The size
is kept for the next game. The window fits the screen; when it is short, the side column scrolls (its scroll bar is at
its right edge). F11 is full screen and back.

## settings.device | Keyboard or gamepad
The menu chooses the device you play with. With a gamepad, the hints, rings and help show its buttons.

# aids | Aids
Aids show what the engine thinks. Each one can be turned on and off, and the host of a network game can switch them off for both players.

- Q: the next moves of the move tree
- W: evaluation dots on the stones played
- E: hints, the engine's top moves
- R: policy, where the engine looks first
- T: ownership, whose area each point will be
- M: move numbers, K: coordinates

## aids.network | Aids in a network game
The host decides with "Aids allowed at this network table"; everyone sees that rule. Every aid is off at the start of each game: turn on again the ones you want.

Your aids show in your own window only. Nobody is told during the game who has an aid on: not the other player, not the watchers. As in real life, you find out afterwards if you look: after the game, "Aids used (after the game)" in the menu, or the button in the Game report, lists each player who had an aid on, with how much of the game and from which move to which move. A watcher's aids are not listed: watching is learning. The saved game (SGF) and the PDF say the same.

In a game of two players the analysis panel (the graph, win rate, score, point loss and the Info, Details, Notes, Advice and Tree tabs) is an aid too. It is off and hidden at the start. Tick "Analysis Panel" in the bar, or press "Show analysis" in the right-hand column, to see it in your own window only.

# multiplayer | Multiplayer: Host and Join
Two players can play on one computer (each with a pad) or over the local network.

## multiplayer.setup | Who is playing
First who plays: row 1 is you (your name and colour from last time are filled in); add the other player on this PC, or
one over the network (local network or Tailscale). Next goes on to Join or Host. Go has two seats: rows after them
are "Watching" rows ("+ Someone on this PC to watch"), and the network row may let more join to watch ("up to 3 may
join: watch or play").

## multiplayer.watch | Watching a game
Anyone who joins once both seats are taken watches, and so does anyone who ticks "Only watch" on the Join page. Watchers
are listed in the waiting room under the seats, marked "Watching"; everyone sees how many watch ("2 watching"), also on
the board's name label. A watcher's board follows the game: every stone, the clocks and the result.
A watcher cannot place a stone, pass, resign, pause the clock or change the board, and may leave at any time (Stop
watching, or Leave in the Network menu); the game goes on. If a player leaves the waiting room before the start, the
watcher who came first takes the seat. A watcher may switch on aids only while the host allows them; nobody else sees
them, and they are not recorded (watching is learning). At most 8 watch.

## multiplayer.host | Hosting a game
Choose "Host or join a game", set up the players, then Host. Your table appears on the local network for others to join. The host chooses the board size, komi, handicap and clock.
Tick "I only watch" on the Host page to take no seat yourself: the first two who join to play take the seats, and
your window watches with the chat. You keep the host's controls: the board settings, Start (it counts for the player in
your seat) and closing the table.

## multiplayer.join | Joining a game
Choose "Host or join a game", then pick a table from the list and Join. You wait in the waiting room until both press Start.

## multiplayer.chat | Chat and leaving
In a network game the chat is at the foot of the side column: the newest lines, a field and Send (Enter). Enter puts
the keys into the field and sends; Enter on an empty field goes back to the board. Watchers chat too, unless the host
turns off "Watchers may chat". The chat stays after the game, while you look at it together. If a player leaves, the other may wait for them, go on against the computer, or quit; the game is saved either way.

## multiplayer.couch | Two pads on one computer
Each pad plays one colour. Its ring shows where it points; LB and RB together show who is playing.

# reports | Reports and PDF
Go writes your games and their notes to files you can keep and print.

## reports.save | Saving a game
Ctrl+S saves the game as SGF, Ctrl+D saves it under another name. Network games are saved on both computers.

## reports.annotated | The annotated game (SGF + PDF)
Ctrl+E saves the game with its notes: the key moments, the engine's lines, your own variations and the comments
(the language model's too, when it is on), as SGF and as a PDF to print. Each save makes new files; nothing is
overwritten except a game's own files when you leave it with new variations. Watchers' names are not in the files; the
aids each player used are.

## reports.report | The game report
F3 opens the game report: the mistakes of each player, the points lost and the accuracy.

## reports.commentary | Commentary
"Language-model commentary on the game" writes notes in plain words when a commentary service is set; else the notes come from the engine alone.

# troubleshooting | Troubleshooting
If something does not work as expected, look here first.

## troubleshooting.engine | The engine does not answer
The status line says when the engine is not running. Check General settings for the engine and its folder, then start a New Game.

## troubleshooting.keys | Keys do nothing
A dialog or the menu may be open: Esc closes it first. In a network game a guest's own window takes no keys from a pad seat.

## troubleshooting.pad | The gamepad does nothing
Choose the gamepad in the menu (or automatic). If the help shows keyboard keys, the game thinks you play with the keyboard.

## troubleshooting.network | Cannot see a network table
Both computers must be on the same local network. A firewall may block the game: allow it, then open the lobby again.

@context play | Playing a game -> howto.play
You are playing a game of Go on this computer.

- Click an empty point to play there (pad: frame it with the D-pad, then A).
- Your clock runs on your turn; the status line says whose turn it is.
- P passes, Ctrl+Z takes back a move, Esc opens the game menu.

@context analyze | Analysis mode -> howto.analyze
You are studying a game with the engine.

- Step through the moves with Left and Right (Shift: ten at a time).
- The circles are the engine's top moves: hover one to see its line, middle-click to play it.
- Q W E R T turn the aids on and off; Space runs continuous analysis.

@context review | Reviewing the game -> howto.review
The game is over (or you opened an annotated game). The review card shows its key moments.

- J and Shift+J go to the next and previous key moment.
- V shows the engine's line here, and back.
- Ctrl+E saves the game with its notes (SGF and PDF).

@context lesson | A lesson -> howto.learn
You are reading a lesson: a game whose comments explain each step.

- Step on with Right; the comments are in the notes beside the board.
- The engine reads each step; its best move is in the status line.

@context problem | A Go problem -> howto.learn
You are solving a problem inside its frame; the answer is hidden.

- Play your answer: a wrong move is taken back, the engine answers as the opponent.
- "Show the solution" adds the engine's line as a variation.

@context net | A network game -> multiplayer
You are playing against another player over the local network.

- Click a point (or D-pad and A) to play on your turn.
- Enter opens the chat. The host's clock and aid rule count for both.
- If a player leaves, you can wait, go on against the computer, or quit.
- Watching (the label says "(watching)"): the board follows the players' game; your clicks place no stone.

@context room | The waiting room -> multiplayer.join
You are in the waiting room of a network table.

- Enter (or Start) says you are ready; press again to take it back.
- The game begins when both players are ready. Esc leaves the room.
- Rows marked "Watching" are people who watch; a watcher has no Start, and Esc stops watching.

@context lobby | The lobby -> multiplayer.setup
First who plays (you, the other player on this PC or over the network), then Join or Host.

- Host puts your table on the network (or plays here); Join takes a seat at another.
- Enter goes on, Back returns to the players, Esc closes.

@context menu | The game menu -> screens.menu
The game menu holds every command of Go, with its key beside it.

- Up and Down choose, Enter uses, Esc closes.
- Ctrl+K searches the commands by name.

@context palette | Searching the commands -> screens.menu
Type part of a command's name; the list keeps the commands that match.

- Up and Down choose, Enter runs it, Esc closes.

@context analog | The real board under a camera -> screens.analog
A camera watches a real board; the game follows the stones you place on it.

- Follow the steps on the screen to calibrate the camera.
- Close it to go back to the board in the window.

@context left | A player left -> multiplayer.chat
The other player left the game.

- Wait for them to come back, go on against the computer, or quit.
- The game is saved whatever you choose.

@context dialog.files | Opening or saving a game -> screens.files
The file browser is open to open or save a game (SGF).

- Choose a folder and a file with the arrows or the mouse; Enter opens or saves.
- Esc closes it without a change.

@context dialog.about | About Go -> screens
About shows the game's version and its licences. Close it with Esc or OK.

@context form.players | Player setup -> settings.players
Choose who plays each colour: a human, the computer at a strength, or a teaching opponent.

- Tab moves between the choices, Enter is OK, Esc cancels.

@context form.ai | AI settings -> settings.players
Choose the computer player's style and strength. Enter is OK, Esc cancels.

@context form.clock | Clock settings -> settings.clock
Set the main time and the byo-yomi or Canadian time, and a time handicap if you want one. Enter is OK, Esc cancels.

@context form.teacher | Teaching settings -> howto.teacher
Choose how strict the teaching opponent is: how many points a move may lose before it is taken back. Enter is OK, Esc cancels.

@context form.settings | General settings -> settings.general
Language, sounds, the engine and the folders for games and reports. Enter is OK, Esc cancels.

@context form.network | Network game -> multiplayer
Host a table or join one on the local network, and the chat of a network game. Enter is OK, Esc closes.

@context form.learn | Learn: lessons and problems -> howto.learn
Choose a lesson, or a set of problems and a problem in it. Enter opens it, Esc closes.

@context form.report | Game report -> reports.report
The mistakes of each player, the points they lost and their accuracy. Esc closes it.

@context form.treemenu | The move tree's menu -> howto.analyze
What to do with this move in the tree: make it the main branch, collapse it, or delete it. Esc closes the menu.

@context form.newgame | New Game -> rules.handicap
Choose the board size, komi, handicap and rules for a new game. Enter starts it, Esc cancels.

@context form.saveas | Save as -> reports.save
Give the game a file name and save it as SGF. Enter saves, Esc cancels.

@context form.reanalyze | Analyse the game again -> howto.analyze
Choose how long the engine thinks on each move, then it reads the whole game again. Enter starts, Esc cancels.

@context form.tsumego | Tsumego frame -> howto.learn
Walls off the rest of the board so the engine reads only the problem's corner. Enter sets it, Esc cancels.

@context form.recovery | Recover a game -> troubleshooting
A game that was not saved when the window closed can be opened again here. Enter opens it, Esc leaves it.
