# Serious Games Week (sgw)

Seven games, one for each day of the week. Any game can be played on any day.

| Day | Folder | Game | Repo (nested, its own history and remote) |
|---|---|---|---|
| MON | `MON/pokerIQ` | pokerIQ | `MON/pokerIQ` |
| TUE | `TUE/ultimate_seats` | Vancouver Ultimate (Godot 4.7.2) | `TUE/ultimate` (branch `netplay`) with worktree `TUE/ultimate_seats` (branch `seats`, the current game) |
| WED | `WED/kramnikChess` | Kramnik chess | `WED/kramnikChess` |
| THU | `THU/katrain-fork` + `THU/katago` | KaTrain (Go) with KataGo | `THU/katrain-fork` (branch `resign-and-lessons`) |
| FRI | `FRI/bridgeIQ` + `FRI/bridge_data` | bridgeIQ (learned models in `FRI/bridge_data/learned_infer`) | `FRI/bridgeIQ` |
| SAT | `SAT/jrpkg/juliaRacer` + `SAT/jrpkg/data` | julia racer | `SAT/jrpkg/juliaRacer` (branch `dev`) |
| SUN | `SUN/bob` -> `~/bob` | Battle of Britain | `~/bob` (branch `linux-port`), data from the user's own install |

`shared/serious-games-week` is the matchmaker (`server.py`), its client CLI `sgw` (also called by MiG Alley,
Battle of Britain and Free Falcon), and the master copy of `sgwplay/` (sync into the Qt games with
`python3 tools/sync_sgwplay.py`).

This top-level repo holds only the launcher, the packaging and the notes. Each game folder is its own git repo,
listed in `.gitignore` here. Commit inside the game's repo. Never push: the PO pushes.

## Running from the dev tree

    bin/sgw-day --list            the week
    bin/sgw-day today             today's game
    bin/sgw-day WED               by day, or by name: poker ultimate chess go bridge racer bob
    python3 launcher/week.py      the week window

## Messages: log files, not the terminal (PO 12-18)
The programs (the week menu, the seven games, the racer, the engines they start) write their messages to log files,
not to the terminal: started from a terminal, the AppImage prints one line on the first run of a build and nothing
else. A crash leaves one line: `Something went wrong in <program>; details in <log file>`.

* **Where:** `$SGW_LOG_DIR`, else `$SGW_HOME/logs`, else `~/.local/share/sgw/logs` (Windows `%LOCALAPPDATA%\sgw\logs`).
  The AppImage keeps them beside the build's saves: `~/SeriousGamesWeek/<release>/logs`; `sgw-test` (clean_run.sh) in
  `~/SeriousGamesWeek-tests/<run>/logs`.
* **Files:** one per program (`week.log`, `poker.log`, `chess.log`, `go.log`, `bridge.log`, `ultimate.log`,
  `racing.log`, `racer.log`, `flight.log` with the flight sim engine's messages; a second copy at once writes
  `poker-2.log`). Each run appends, starting with a header line (program, release, system, start time, arguments). The
  engines' messages (KataGo, Stockfish, lc0, the flight sim) are in the log of the game that started them.
* **Size:** when `<name>.log` reaches 4 MB (`SGW_LOG_MAX_MB`) it becomes `<name>.log.1` (replacing the older one) and a
  new `<name>.log` starts with the header again, so a program keeps at most twice that, even when it runs for days, and
  the latest text is always there. The folder is kept under 100 MB (`SGW_LOG_DIR_MAX_MB`), oldest files first.
* **The old way:** `--verbose` or `-v` (`./SeriousGamesWeek.AppImage --verbose MON`, `sgw -v poker`, `racer -v ...`) or
  `SGW_LOG=verbose` puts the messages on the terminal again; `SGW_LOG=debug` also sets `RUST_LOG=debug` unless it is
  set; a `RUST_LOG` you set yourself is honoured and goes to the terminal. `SGW_LOG=quiet` is the default.
* **Tools and tests print as before:** `sgw doctor`, `pads`, `ff-test`, `cameras`, `headtracker`, the matchmaker
  commands, `--help`, and test runs (programs started by cargo, `--smoke`, the `*_SHOT` / `*SMOKE*` harness variables).
  Scripts that judge a run from its messages (packaging/smoke_image.sh, net_pair.sh) set `SGW_LOG=verbose`.

## Setting up a dev tree on a new PC
See `docs/SETUP.md`.

## The AppImage
`packaging/build_sgw_appimage.sh` builds one AppImage with all seven games. See `packaging/README.md`.

### In the applications menu (DESKTOP-1218, PO 12-19)
The first run of a build adds Serious Games Week, with the calendar icon (the 7), to the desktop's applications menu
for this user: on Ubuntu the app grid behind the dots at the bottom of the dock, the Activities search and the
dock's favourites. Nothing is printed. Files: `~/.local/share/applications/seriousgamesweek.desktop` (`Exec=` the
AppImage's full path) and `~/.local/share/icons/hicolor/<n>x<n>/apps/seriousgamesweek.png` (n = 16 to 512), then
`gtk-update-icon-cache` and `update-desktop-database` when installed. Every run keeps the one entry pointing at the
AppImage run last (another file or another release rewrites it). Every window of every game carries the id
`seriousgamesweek` (Wayland app_id, X11 WM_CLASS; the entry's `StartupWMClass`), so the dock groups the windows
under the icon.

* **Off:** Global settings, "Add Serious Games Week to the applications menu" (on by default; the line beside it says
  whether it is installed, with Remove), or `./SeriousGamesWeek.AppImage --remove-launcher`. Removing deletes the entry
  and the icons the AppImage made (and the caches it created, when nothing else uses them). Turned off, removed, or the
  entry deleted by hand: it is never added again until it is turned on (`--install-launcher` or the switch).
* **The choice and the list of files made:** `~/SeriousGamesWeek/launcher.txt`.
