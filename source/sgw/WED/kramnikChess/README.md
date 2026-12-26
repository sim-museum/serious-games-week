# Kramnik Chess

Kramnik's chess variant: **no castling, and you may capture your own pieces** (anything but your own king; a king
may take its own pieces too). It's Wednesday's game in Serious Games Week ([serious-games-week](https://github.com/sim-museum/serious-games-week)).

    ./run.sh          # the desktop app (needs python3 and PyQt6: sudo apt install python3-pyqt6)
    ./browser.sh      # the same game in your web browser (kramnik_chess.html)

- **Vs Computer, hotseat, or Computer vs Computer.** Choose your computer opponent by rating and playing style, as in
  Chessmaster. With Chessmaster installed (point `KRAMNIK_CHESSMASTER` at its folder), its 188 personalities are offered (read
  from your installation); otherwise the app's own eight, from 800 to full strength. The opponents play Kramnik chess properly
  and never hand material back. They need the personality engine, built once with `engine/build_engine.sh`
  (Fairy-Stockfish with a self-capture patch); without it, the HTML game's engine plays at full strength.
  Each personality has weights for your side
  and the opponent's, a trade attitude, contempt for draws that fades as material comes off, and randomness as a
  fixed preference per move for each search.
  **Ratings are measured, not labels:** strength is set by search size on a ladder calibrated by matches, the weakest
  opponents (below 1163) by measured evaluation noise (the same misjudgement for the same
  position, so a weak opponent plays plausible moves, not random ones), and each style's cost in strength (an attacker,
  a materialist, a random player) is paid back, so a 1600-rated attacker plays at 1600. The "Choose…" button
  lists all opponents with filters and biographies. Opponents take a player's thinking time on the clock.
- **Rated games**, as in Chessmaster's ranked play: tick "Rated game". Your rating starts from your experience,
  moves quickly for the first 20 games (a performance average, then Elo with K = 32), and each
  game shows what a loss, draw or win would do to it. No take-backs
  and no advice (no book hints) during a rated game. A rated game can be adjourned and resumed later.
  Your history is kept in `~/.local/share/kramnikChess/profile.json`.
- **Learning what self-capture changes.** Kramnik chess looks like ordinary chess, and most moves
  are ordinary moves, which is what makes it deceptive. Kramnik Chess shows where it differs:
  - **Self-capture specialists**: eight opponents from 950 to 2600 (Hal, Rosa, Felix, Mirela, Corin, Ada, Selim,
    Kestrel), each playing for one self-capture idea, with a biography that says what to watch for. They choose,
    among near-best moves, the ones that gain most from Kramnik rules, and self-capture 3–4 times as often as
    ordinary engines. Their ratings are measured: 120 games each against a neutral opponent of the same rating
   . Each Academy lesson ends with a game against the specialist in its idea, and New tournament can fill an
    event with specialists only. Opponent descriptions say only how they play.
  - **Academy → Kramnik Academy**: eight lessons from beginner to advanced (the king that escapes through its own
    army, promotion through your own piece, opening a file in one move, the quiet threat, ...) with 24 positions to
    solve on the board, from the AlphaZero/Kramnik paper and from strong engine games. Every solution is checked by
    a deep search, and Leela agrees on 22 of 24. Each lesson ends with a game against its
    specialist.
  - **Academy → Getting started**: five minutes for a first-time player, offered on the first launch: the two rules,
    four boards to solve, what the app shows, then an unrated game against Hal with the coach on.
  - **Academy → Self-capture puzzles**: 172 puzzles. 93 are mined from strong engine games, checked by both engines and rated
    1163–2600 by the search strength that finds them. 79 beginner puzzles (660–1100) teach that self-capture is
    legal at all: mates in one that need it, and checks it alone escapes. All are served near your own puzzle rating. Each puzzle's rating
    also moves with players' first attempts (`puzzle_ratings.json`).
  - **The coach** (unrated games, on by default): on your turn, a warning when the natural ordinary-chess move fails
    to a self-capture, or a nudge when a strong self-capture is there. It never names the move, and is silent in
    rated games.
  - **Post-Game Analysis → Self-capture moments**: after each game, the moments where Kramnik rules mattered: self-captures
    played, strong ones missed, and ordinary-chess moves that lost. Click one to see the position, or practise the
    ones you missed as quizzes. During unrated play, a self-capture is named in the status line as it happens.
  - It matters in about 5% of positions in strong games; the motifs, from the AlphaZero / Kramnik paper:
    `docs/SELF_CAPTURE_MOTIFS.md`.
- **The strongest opponent, Leela T40** (Kenji Sato; with a GPU build, NVIDIA or AMD, see below): a large network adapted to Kramnik chess here; at
  3000 nodes it scored 14/20 against full-strength Fairy-Stockfish at a second a move. Fairy-Stockfish, which can switch self-capture on and off, does the explaining
  (specialists, coach, analysis, puzzles); Leela brings the judgement.
- **Coach** menu (practice games only; never in rated or network games): the self-capture coach above, and from
  Chessmaster's own coach: the board shows danger zones (a move there
  loses material once the exchanges on that square are played out) and safe zones, and a blunder alert stops the
  clock and offers a take-back when your move throws away more than a threshold you set (3 pawns by default).
  Move hints as arrows: captures in red (thick when the capture wins material once the exchanges are played out;
  one that loses material is not shown), the defenders of your attacked pieces in green, pin and skewer moves
  dotted red, check and checkmate moves in mauve; "other side" (Ctrl+Tab) shows the same for your opponent. The
  pawn hint draws isolated and passed pawns faint. A board coverage overlay shades the squares your pieces cover
  green, your opponent's red, and both amber.
- After each game against the computer, the **Post-Game Analysis** reads the game: its type, the costliest moves, a
  comment that weighs the result against the rating gap, the evaluation chart and a suggested next opponent.
- **Time controls:** Fischer 10+3 (and 5+3, 15+10, 3+2), 30 minutes per game, 40 moves in 90 minutes, or untimed.
  Rated games are always timed. Running out of time loses, unless the other side cannot mate.
- **Opening helper** from 25,072 grandmaster games, each legal Kramnik chess up to its first castling move: blue
  marks show what the grandmasters played here, and the panel lists their moves with how often each was chosen.
  The computer opens as they did, in proportion, and never the same way twice running.
  With Chessmaster installed, the Mentor's commentary appears under it: the ECO code, the opening's name and the
  Mentor's note on the position, read from Chessmaster's own Mentor book (not shipped here), up to the first
  castling move. No advice is shown during a rated game.
- **Playing together** (Players menu, Ctrl+L: the lobby, shared by every Serious Games Week game through `sgwplay/`).
  - *Everyone at this computer*: two players on one board (one on the mouse and one on a gamepad, or two pads), or
    a monitor each (the second player's board is another copy of the game, joined to this one over 127.0.0.1). One
    player against the computer can use a pad too. On a pad, the d-pad or left stick moves a blue frame over the
    board (bold on its own move, faint on the other side's), A picks up and puts down, B lets go of the piece.
    Pressing A on a pad in the lobby gives it the next seat.
  - *Host*: players on the same LAN see the game in their lobby; over Tailscale they type this computer's address
    (the lobby lists it). TCP port 47810 by default, LAN discovery on UDP 47071. No matchmaker or server is involved.
  - *Join*: a game heard on the LAN, or the host's address.
  Pads are read from Linux's `/dev/input/js*` (no extra package); a pad with another layout can be described in
  `~/.config/sgw/pads.json` (see `sgwplay/pads.py`). `SGW_LOBBY=1 ./run.sh` opens the lobby at start.
- Undo, draw offers both ways, resignation, review (⏮ ◀ ▶ ⏭), PGN save and load.

## Analysis in Nibbler, with a Kramnik neural network
`./nibbler.sh [game.pgn]` opens Nibbler with Leela (lc0) playing Kramnik chess (no castling, self-captures)
and a Kramnik-chess network: put one in `engine/nets/` (`kramnik-sp1.pb.gz`, trained by self-play under Kramnik rules)
or set `KRAMNIK_NET=<file>`; no network is included in this repository. The first run builds the Kramnik lc0 and Nibbler
(`engine/build_lc0.sh`, `engine/make_nibbler.sh`). For the GPU, see the next section; the launcher and Kramnik chess's
Leela opponents use the same choice.
Its settings live in `~/.config/kramnik-nibbler`, so your normal Nibbler is untouched.
It plays far above club strength: use it to go over your games, not as an opponent at your level.

## Leela on the graphics card: NVIDIA or AMD (2026-11-25)

The Leela opponents run on the graphics card when a GPU build of the Kramnik lc0 works on this PC, and the large
network, Leela T40 (Kenji Sato, `engine/nets/kramnik-t40a1.pb.gz`), is offered only then. Build once for your card:

    engine/build_lc0_gpu.sh       # NVIDIA: CUDA (no system CUDA install; CC_CUDA=86 for RTX 30xx, 89 for RTX 40xx)
    engine/build_lc0_opencl.sh    # AMD Radeon (or any card with an OpenCL driver): OpenCL

The AMD build needs an OpenCL driver for the card: `sudo apt install rocm-opencl-runtime` with ROCm, or
`sudo apt install mesa-opencl-icd` (Mesa's rusticl; Kramnik chess sets `RUSTICL_ENABLE=radeonsi` for it). Each build
script ends by checking the build on the card and, for OpenCL, tuning lc0's kernels for every network in
`engine/nets/` (a minute or so for T40, once; kept in `~/.cache/lc0`).

`python3 -m kramnikchess.lc0_backend` shows the choice: CUDA on an NVIDIA card, then OpenCL, else the CPU. A GPU build
is used only after it has finished a search on this PC (checked once per build, remembered in
`~/.cache/kramnikChess/lc0_backends.json`), so a card without a working driver falls back to the CPU and T40 is not
offered. Measured on a GTX 1660 Super, T40 at 3000 nodes: CUDA 1.4 s a move, OpenCL about 1 to 3 s.

The networks in `engine/nets/` (kramnik-t40a1, -sp1, -r2, -r3) came from the 261125 engine copy, checked against its
`SHA256SUMS`.

## Numpad zoom (accessibility)

Busy screen, small print? The nine central numpad keys stand for the nine parts of the window (7 8 9 across the
top, 4 5 6 the middle, 1 2 3 the bottom). Press one and the panel in that part of the window fills the whole
window, magnified; numpad Enter (or Esc, or the same key again) returns to the normal view, and another numpad
digit switches to that part. The magnified panel still takes clicks. Digits typed into a text or number field
still go to the field.

## Resignation

The computer resigns a lost game instead of playing it out: when its position is worth a queen less or worse (by
the house engine's own search, whichever personality is playing) on two of its turns in a row, after move 8. It
plays on while you have under 30 seconds on the clock, when hanging on for the flag is a fair chance, and it
never resigns to a side that cannot mate.

## Boards, openings and opponents (2026-11-23)

* View menu: a **2D board** (grey squares in a blue frame, Burnett's vector pieces) or a **3D board**: a wooden
  Staunton set drawn live with OpenGL (`kramnikchess/boardgl.py`; pieces modelled by `tools/model_3d_set.py`). Moves
  are shown as in Chessmaster: the piece is lifted, carried and set down. Drag a piece to its square, or click it
  and then the square. Mouse wheel: closer / further; right-drag: turn the board; right double-click: the standard
  view. Without OpenGL 4.1 the 2D board is used. The window opens maximized, with larger type.
* **Opening book**: the table ranks the moves with the line that usually follows; click a row to play the move.
  The Analysis column starts with **Opening book** and **General advice** ticked (2026-11-25). The book's marks on
  the board are a box of their own, **Book on board**, off by default: with it ticked, the pieces that have a
  book move are ringed (most played green, second orange, the others purple), and pointing at a row or a ringed
  piece draws that line on the board with numbered arrows.
* **Opponents**: ten contestants from a Vancouver math contest, 800 to 2850: Ethan Wong, Arjun Sandhu, Priya Gill,
  Daniel Park, Grace Liu, Owen MacLeod, Simran Dhillon, Kevin Zhang, Vivian Chen and Lucas Novak (the eight between
  the first and the last are the self-capture specialists), and the neural-network players, who play by intuition
  rather than calculation: Tiffany Ho (Maia 1100), Rohit Bains (Maia 1300) and Jenny Yang (Maia 1900), plus Leela
  players when a Kramnik network is in `engine/nets/`. Tournaments add more contestants as needed.

## Analysis view (2026-11-24)

**Analysis view** (the button beside New Game, or F4) turns the right-hand column into the analysis screen, in
game, for the decision of the moment (modelled on bridgeIQ's and pokerIQ's): the headline (the most urgent matter),
the evaluation and its graph over the game (click it to look at that move), the engine's best moves (each marked on
the board with a dot coloured by how much it gives away, KaTrain's way; point at one for its line as numbered
arrows; click to play it), the opponent's threat (as a red arrow), the ideas for the side to move (click one to see
its squares) and the imbalances of both sides (click a row to see it on the board), plus a control map. The method
and the ideas follow the strategy books (Silman, Seirawan, Soltis, Aagaard, Müller & Lamprecht) and the Chessmaster
Academy, in this project's own words. No analysis in a rated game or against another player.
