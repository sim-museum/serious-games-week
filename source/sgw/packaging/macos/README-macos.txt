Serious Games Week for macOS, release @RELEASE@
===============================================

Seven games, one for each day of the week: Poker (Monday), Ultimate (Tuesday), Kramnik Chess (Wednesday), Go
(Thursday), Bridge (Friday), Sim Racing (Saturday) and Combat Flight Sim 1940 (Sunday).
It runs on Macs with Apple silicon (arm64), macOS 14 or later.

How to start
------------
The release comes in two kinds of file from its download page (each under 2 GB): this one, SGW-macos-@RELEASE@.zip,
with the programs, and the game data, the same for every system: @DATA_FILES@.
Every zip holds the one folder SGW-@RELEASE@, so they unzip into one folder. Unzip them in Terminal (a double click in
the Finder makes a second folder "SGW-@RELEASE@ 2" for the second zip):
1. Put SGW-macos-@RELEASE@.zip and @DATA_FILES@ into one folder, for example Downloads.
2. Open Terminal and type, one line at a time:
       cd ~/Downloads
       unzip -n -q SGW-macos-@RELEASE@.zip
       unzip -n -q @DATA_FIRST@
   (unzip each further data file the same way). All of it lands in ~/Downloads/SGW-@RELEASE@ (no file is in two zips).
   Keep all the files and folders together: the games read their data from the folders beside them. You may move the
   folder SGW-@RELEASE@ anywhere you like, for example into your home folder.
3. The programs are not notarised (they are signed "ad hoc", without a developer account). Files unzipped by the Finder
   or downloaded by a web browser carry a quarantine mark, and macOS then refuses to open them. Remove the mark once:
       xattr -dr com.apple.quarantine ~/Downloads/SGW-@RELEASE@
   (Files unzipped with unzip in Terminal, as above, usually carry no mark; the command does no harm either way.)
4. Double-click "Serious Games Week.app" in that folder. The week menu opens; click a day to play its game. When the data
   is missing or is from another release, a window says which file to get and where to put it.
   "./sgw data verify" (in Terminal, in the folder) checks every file of the data against its checksum.
   To start it from the Dock: drag "Serious Games Week.app" to the Dock (keep the app in its folder).

You can also start one game directly, in Terminal in this folder:
  Poker, Kramnik Chess, Go:  ./sgw poker   /  ./sgw chess  /  ./sgw go
  Bridge:                    ./sgw bridge
  Ultimate:                  ./sgw ultimate
  Sim Racing:                ./sgw racing
  Flight sim:                ./sgw flight
"./sgw doctor" lists the engines and programs it finds.

Where your files go
-------------------
  Saved games, logs and match files:   ~/sgw/<Game>      (for example ~/sgw/Poker)
  Settings:                             ~/Library/Application Support/sgw
  The flight sim's game data:           ~/Library/Application Support/sgw/bob (copied there on its first start, about
                                        0.8 GB, once)
  The programs' messages (for a bug report): ~/Library/Application Support/sgw/logs (one file per program)
Nothing is written into this folder, so it can be replaced by a newer release.

Playing with other computers
----------------------------
Host and Join work between Mac, Windows and Linux computers of the SAME release (@RELEASE@): a different release is
refused when you join. The computers must be on the same local network (or reachable through Tailscale). The first
time, macOS asks whether Serious Games Week may find devices on your local network: allow it (System Settings ->
Privacy & Security -> Local Network changes the answer later). macOS may also ask whether the programs may accept
incoming network connections: allow them if you want to host games.

When a join says "Could not reach ...": in Terminal in this folder type
    ./sgw netcheck <the host's address>
It checks the way to the host a step at a time and says which step fails. It changes nothing on this computer.

The engines
-----------
Go's computer player and its analysis use KataGo on the processor (THU/katago-cpu/katago). A build for the graphics
card through OpenCL is beside it (THU/katago/katago); the environment variable GO_KATAGO_BUILD=opencl chooses it.
Kramnik Chess's rated computer opponents and its analysis use Fairy-Stockfish and lc0 (WED/kramnikChess/engine), with
the Maia networks for the human-like opponents (WED/INSTALL/maia_weights).

The flight sim
--------------
Combat Flight Sim 1940 (Sunday) is in the folder SUN. Its first start copies the game data into your own folder (see
above); this takes a minute. Your pilot files (log book, saved games, recordings) go to
~/sgw/Flight Sim/Battle of Britain. It draws with OpenGL, which macOS still provides.

Game controllers
----------------
Game pads, joysticks and flight sticks, steering wheels with pedals and other game controllers are read through SDL2
(the flight sim's SUN/libs/libSDL2-2.0.0.dylib, zlib licence in SUN/doc/third-party). "./sgw pads" lists every
controller the games see and saves the list as ~/sgw/pads.txt; "./sgw pads --watch" then prints each press for 20
seconds. SGW_PADS=gilrs makes the menus read the controllers the other way, should SDL not see one.

Not in this version
-------------------
  * Head trackers: the games run without them.
  * The table camera (reading a real board or real cards).

Licences
--------
The doc folder holds the licences and third-party notices of every program: doc/sgw (week menu, Poker, Go, Kramnik
Chess, Sim Racing), doc/bridge, doc/ultimate, doc/dds (the double-dummy solver libdds.dylib, Apache License 2.0),
doc/katago (KataGo and its networks), doc/chess (Fairy-Stockfish, lc0, the networks). The flight sim's licence and its
libraries' licences are in SUN/doc. The user interface toolkit Slint is used under its royalty-free licence
(LicenseRef-Slint-Royalty-free-2.0.md in those folders). The Go lessons in THU/katrain-fork are under their own licence
(CC BY-NC-SA, beside them).

Source code
-----------
The folder source holds the source code we wrote for this release (source/src, one archive per program, without
comments except licence notices and build notes), BUILD.txt, which says how to build everything, and README.txt with
the written offer of the source of the GPL, LGPL and MPL components in this release. The archives are .tar.zst files
(zstd -dc FILE | tar -xf -).
