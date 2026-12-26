# Serious Games Week

Ever wondered what the fuss about Go or Bridge is, but never had the time to find out? Some of these games have lasted for centuries because they are deep, but that depth makes for a steep learning curve. Serious Games Week speeds up the first steps. An AI coach explains each position. Built-in tools analyze your play, and a local or internet LLM can help you build your mastery quicker.  Play alone against AI, gather around one PC with friends, or connect online. 

You'll find innovations here: after-fold God Mode in poker, Ultimate, Bridge and sim racing games designed for training, AI-optimized Chess rules, to name a few.

Train seven muscles in seven days: Poker for calm with odds. Ultimate for reading space. Chess for planning. Go for judging the whole board. Bridge for memory and teamwork. Racing to feel the physics. Flying for situational awareness.

Complete the week having gained fresh insight into each game, and into your own thought patterns. Your progress is tracked incrementally across all seven. On linux, windows or mac, it takes one free download and no setup.

## A quick look

Each picture shows the game with its analysis screen on top.

### Monday: Poker
![Poker: a six-player table with the Stats hand report over it](docs/screenshots/poker.png)
A six-player table with God Mode on, and the Stats hand report: how strong each player thought their hand was, against how strong it really was.

### Tuesday: Ultimate
![Ultimate: a pickup game on the keyboard, with the hint screen over it](docs/screenshots/ultimate-trains.png)
The hint screen (top right) shows the same moment from above with a next move for each of your players, the key chart (right) lights the keys you are pressing, and the small map (left) shows the whole field.

### Wednesday: Kramnik Chess
![Kramnik Chess: a network game with the engine analysis over it](docs/screenshots/chess.png)
A chess variant with no castling, where a piece may capture any other piece, even its own. An opening book is supplied for exciting play, along with real-time and post-game analysis tools.

### Thursday: Go
![Go: a game in Analysis mode with the Performance Report over it](docs/screenshots/go.png)
Human-like sparing partners, analysis mode with the engine's top moves and score graph, and the Performance Report: accuracy, point loss and match with the engine's best move.

### Friday: Bridge
![Bridge: a table in mid-play with the Analysis view over it](docs/screenshots/bridge.png)
5 bidding systems, in-depth real-time stats inferences for every hand, plan, count and signals, post-game comparison vs a bot game with the same board.

### Saturday: Sim Racing
![Sim Racing: the cockpit of a 1955 car at the Pflanzgarten crest on the Nürburgring, with the Analyse page over it](docs/screenshots/racing-cockpit-tyres-d.png)
Accurate physics, attention to period Grand Prix detail, and extensive real-time and post-game telemetry. Shown here is the cockpit of a 1955 car at the Pflanzgarten crest on the Nürburgring, with the Analyse page over it.

### Sunday: Flight Sim
![Flight Sim: a Spitfire hitting a Bf 109 over Hampshire, with a real-time telemetry display beside it](docs/screenshots/flightsim-hampshire.png)
Our Spitfire hits a Bf 109 at 2,000 m over the fields and woods of Hampshire. Beside it, a real-time telemetry display shows both aircraft from the side, with the land, the coast and the sea behind them, and plots of altitude, speed, climb and g for each.

## Download (release 261224-1421)

Every system needs the **game data** (one file for all systems) and **the file for its own system**.
Get them from the [Releases page](../../releases/latest).

| System | Download |
|---|---|
| Ubuntu (Linux, 64-bit) | `SGW-linux-261224-1421.AppImage` + `SGW-data-261224-1421.zip` |
| Windows 10 / 11 (64-bit) | `SGW-windows-261224-1421.zip` + `SGW-data-261224-1421.zip` |
| macOS (Apple silicon, macOS 14 or later) | `SGW-macos-261224-1421.zip` + `SGW-data-261224-1421.zip` |

| File | Size | sha256 |
|---|---|---|
| `SGW-data-261224-1421.zip` | 1.92 GB | `62b324e3f450a66de0d91056a11cfc12cf872e64f4ec00eceb84e6f564ef5cb9` |
| `SGW-linux-261224-1421.AppImage` | 0.53 GB | `3167456ad3da5702469750d838ea117695d10061de11382c3eb914f5ec2e8a28` |
| `SGW-windows-261224-1421.zip` | 0.43 GB | `c5a56ff8b754de54829e2935be271830ce2ee1a00a90951ddbfe3394be6b5c70` |
| `SGW-macos-261224-1421.zip` | 0.32 GB | `e422ed792706f6743b2798612a8e27e4c336dff042a0d61b4f21a2957223df24` |

### Ubuntu
1. Put the AppImage and the data file in one folder. Do not unzip the data file.
2. Make the AppImage executable (right-click, Properties, "Executable as Program", or `chmod +x SGW-linux-261224-1421.AppImage`).
3. Start it. The first start unpacks the data once (about 5 GB, a few minutes, with a progress window).
   It needs nothing else installed; `./SGW-linux-261224-1421.AppImage doctor` lists what it finds.

### Windows
1. Download both zip files.
2. Right-click each, "Extract All...", and give both the **same** destination folder (for example `Documents\SeriousGamesWeek`). They fill one folder, `SGW-261224-1421`.
3. Double-click `sgw.exe` in that folder. `README.txt` there has the details.

### macOS
1. Put both zip files in one folder, for example `Downloads`.
2. In Terminal, type one line at a time: `cd ~/Downloads`, `unzip -n -q SGW-macos-261224-1421.zip`, `unzip -n -q SGW-data-261224-1421.zip`. They fill one folder, `SGW-261224-1421`.
3. The programs are signed ad hoc, not notarised. Remove the download mark once: `xattr -dr com.apple.quarantine ~/Downloads/SGW-261224-1421`.
4. Double-click `Serious Games Week.app` in that folder.


Check a download with `sha256sum -c SHA256SUMS --ignore-missing` (Ubuntu) or `shasum -a 256 -c SHA256SUMS --ignore-missing` (Mac), or compare the values above.

## Recommended controllers

Recommended for three of the games:

- **Ultimate:** an Xbox-compatible game pad.
- **Sim Racing:** a force feedback wheel.
- **Flight Sim:** a joystick.

All seven can also be played with the keyboard.

Also supported: head tracking, and real-time webcam video capture for the board and card games, where a camera watches a real board or real cards and the game follows the play.

## Questions, bugs and source requests

- Questions: [Discussions](../../discussions). Bugs and requests (including requests for the source of third-party components, see the written offer in `source/README.txt`): [open an issue](../../issues).
- Security problems or anything private: use "Report a vulnerability" under the Security tab; it reaches the maintainers privately.

## Source code

The programs are written mostly in Rust (Poker, Ultimate, Chess, Go, Bridge, Sim Racing and the week menu); the Flight Sim engine is C++.

This repository holds the source of every program. It is the source of the same release as the downloads (including the changes made for the Mac).

- `source/sgw/rust` – the week menu, Poker, Go, Kramnik Chess, Sim Racing, Replay Lab helpers and the shared libraries (Rust)
- `source/sgw/TUE` – Ultimate (Rust)
- `source/sgw/FRI` – Bridge
- `source/sgw/WED`, `source/sgw/THU` – Kramnik Chess engine patches; our changes to KaTrain for Go
- `source/sgw/bob` – the Flight Sim engine (C++)
- `source/sgw/packaging` – how the release files are made
- `source/BUILD.txt` – every dependency with its exact version and every build step in order
- `source/README.txt` – licences and the written offer for the source of third-party components

## Licences

Our own code is under the Mozilla Public License 2.0 (`LICENSE`). Some parts keep their own licences:

- The flight sim engine is our port of Rowan's Battle of Britain, whose source Empire Interactive released under its own licence agreement (`source/sgw/bob/LICENSE.md`). The original files keep those terms and notices; only files new in our port carry the MPL notice. Free of charge and not for sale.
- KaTrain changes: MIT. Go lessons: GPL-2 and CC BY-NC-SA 4.0. Chess engines and networks: GPL-3. Other third-party components: see `source/README.txt` and each package's `doc` folder.
- Game data, art and maps keep their own terms; see the data package's `doc/data` folder.
