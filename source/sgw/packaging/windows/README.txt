Serious Games Week for Windows, release @RELEASE@
=================================================

Seven games, one for each day of the week: Poker (Monday), Ultimate (Tuesday), Kramnik Chess (Wednesday), Go
(Thursday), Bridge (Friday), Sim Racing (Saturday) and Combat Flight Sim 1940 (Sunday).
It runs on Windows 10 and 11 (64-bit).

How to start
------------
The release comes in two kinds of file from its download page (each under 2 GB): this one, SGW-windows-@RELEASE@.zip,
with the programs, and the game data, the same for every system: @DATA_FILES@.
Every zip holds the one folder SGW-@RELEASE@, so they unzip into one folder:
1. Download SGW-windows-@RELEASE@.zip and @DATA_FILES@ into one folder (for example Downloads).
2. Right-click SGW-windows-@RELEASE@.zip, "Extract All...", and choose a folder of your own (for example
   Documents\SeriousGamesWeek). Do the same for @DATA_EACH@ with the SAME destination folder. Windows puts all of
   it into Documents\SeriousGamesWeek\SGW-@RELEASE@ (no file is in two zips, so it asks nothing).
   Keep all the files and folders together: the games read their data from the folders beside them.
3. Double-click sgw.exe in that folder. The week menu opens; click a day to play its game. When the data is missing
   or is from another release, a window says which file to get and where to put it.
   "sgw.exe data verify" (from a command prompt in the folder) checks every file of the data against its checksum.
4. To start it from the desktop: double-click "Make desktop shortcut.cmd". It puts a "Serious Games Week" shortcut
   with the suite's calendar icon on your desktop (no administrator rights needed; run it again if you move the folder).

The programs are not signed. The first time, Windows may show "Windows protected your PC". Click "More info", then
"Run anyway". Windows may also ask whether the games may use the network: allow private networks if you want to play
with other computers at home.

You can also start one game directly:
  Poker, Kramnik Chess, Go:  sgw.exe poker   /  sgw.exe chess  /  sgw.exe go   (from a command prompt in this folder)
  Bridge:                    biq.exe
  Ultimate:                  TUE\vancouver-ultimate.exe
  Sim Racing:                racer_launcher.exe
  Flight sim:                sgw.exe bob
"sgw.exe doctor" (from a command prompt) lists the engines and programs it finds.

Where your files go
-------------------
  Saved games, logs and match files:   %USERPROFILE%\sgw\<Game>      (for example C:\Users\<you>\sgw\Poker)
  Settings:                             %APPDATA%\sgw  and  %LOCALAPPDATA%\sgw
  The flight sim's game data:           %LOCALAPPDATA%\sgw\bob (copied there on its first start, about 0.8 GB, once)
  The programs' messages (for a bug report): %LOCALAPPDATA%\sgw\logs  (one file per program, at most 8 MB each;
                                        sgw.exe --verbose shows them in a Command Prompt instead)
Nothing is written into this folder, so it can be replaced by a newer release.

Playing with other computers
----------------------------
Host and Join work between Windows and Linux computers of the SAME release (@RELEASE@): a different release is refused
when you join. The computers must be on the same network (or reachable through Tailscale); allow the games through the
Windows firewall when it asks.

When a join says "Could not reach ...": open a Command Prompt in this folder and type
    sgw.exe netcheck <the host's address>
It checks the way to the host a step at a time and says which step fails (the address, the route, the host computer,
the game's port). It changes nothing on this computer. The usual causes: the Windows firewall (Windows Security ->
Firewall & network protection -> Allow an app through firewall: tick Private for the Serious Games Week programs; and
make this Wi-Fi a Private network), or a guest / visitors Wi-Fi that keeps the computers apart. The host's waiting room
shows both of its addresses: "On this local network: ..." and "Over Tailscale: ..." (the second needs Tailscale on
both computers).

The engines
-----------
Go's computer player and its analysis use KataGo. When the graphics card's driver offers OpenCL, Go tests the card
once, the first time the engine starts: "Tuning the graphics card for Go, once, about a minute" shows on the status
line, and you can play meanwhile (the processor answers). When the card works and is faster, Go switches to it and
uses it from then on (THU\katago\katago.exe); otherwise it stays on the processor (THU\katago-cpu\katago.exe, or
katago-noavx2.exe on a processor without AVX2), with no error message. The test and the card's tuning are kept in
%LOCALAPPDATA%\sgw\go (nothing is written into this folder); a new graphics driver is tested again. Settings -> Engine
files -> Graphics card chooses Automatic, the graphics card or the processor; the environment variable GO_KATAGO_BUILD
(cpu or opencl) does the same. "sgw.exe doctor" says which build Go uses and why.

Kramnik Chess's rated computer opponents and its analysis use Fairy-Stockfish and lc0 (WED\kramnikChess\engine), with
the Maia networks for the human-like opponents (WED\INSTALL\maia_weights). lc0 uses the graphics card through OpenCL
when the driver offers it, otherwise the processor.

Windows' virus scanner may check an engine the first time a game starts it, which can delay the first engine move by a
few seconds.

The flight sim
--------------
Combat Flight Sim 1940 (Sunday) is in the folder SUN. Its first start copies the game data into your own folder (see
above); this takes a minute. Your pilot files (log book, saved games, recordings) go to
%USERPROFILE%\sgw\Flight Sim\Battle of Britain.
  * It needs a graphics card with OpenGL 2.1 or later and its Windows driver (the one from the card's maker works best).
  * Multiplayer works as on Linux (UDP port 47624: allow the program when the Windows firewall asks).
  * Session passwords do not work in the Windows version of the flight sim: a Windows host with a password refuses
    every guest, and a Windows guest cannot join a host that set one. Host the flight sim without a password.
  * Two pilots on ONE Windows PC share one game folder (on Linux each has its own); play one pilot per PC.
  * There is no music, only sound (as in the Linux version).

Game controllers
----------------
Gamepads (Xbox and the like), joysticks and flight sticks, steering wheels with pedals and other game controllers work in
every game, in its menus, lobbies and calibration screens and in the race or the match. Every program reads them through
SDL2 (the flight sim's SUN\SDL2.dll, zlib licence in SUN\doc\third-party).
  * The Guide button (the Xbox button in the middle) is not used by any game: Windows opens its Game Bar with it. Where a
    game used it on Linux, another button does the job (Ultimate's camera: the left stick pressed in, L3). To stop the
    Game Bar from opening: Settings, Gaming, Xbox Game Bar, turn off "Open Xbox Game Bar using this button on a
    controller".
  * sgw.exe pads, in a command prompt, lists every controller the games see (name, ids, axes, buttons, what it counts
    as: pad, wheel or joystick) and saves the list as %USERPROFILE%\sgw\pads.txt; "sgw.exe pads --watch" then prints
    each press for 20 seconds. The calibration screens show a "Controllers seen" line with the same names.
  * Wheels with force feedback: "sgw.exe ff-test", in a command prompt, lists each controller's force-feedback effects
    and saves the list as ff-test.txt beside sgw.exe; "sgw.exe ff-test --play" then plays a short, gentle sequence on the
    wheel Sim Racing would use. After a race, ff-racer.txt beside racer.exe says what the wheel was sent.

Not in this version
-------------------
  * Head trackers (TrackIR and the like): the games run without them.
  * The table camera (reading a real board or real cards).

Ultimate and Sim Racing draw in 3D and need a graphics card with up-to-date drivers (DirectX 12 or Vulkan).

Licences
--------
The doc folder holds the licences and third-party notices of every program: doc\sgw (week menu, Poker, Go, Kramnik
Chess, Sim Racing), doc\bridge, doc\ultimate, doc\dds (the double-dummy solver dds.dll, Apache License 2.0),
doc\katago (KataGo and its networks), doc\chess (Fairy-Stockfish, lc0, the networks, and their source). The flight
sim's licence, its changed source code and its libraries' licences and sources are in SUN\doc. The user interface
toolkit Slint is used under its royalty-free licence (LicenseRef-Slint-Royalty-free-2.0.md in those folders).
The Go lessons in THU\katrain-fork are under their own licence (CC BY-NC-SA, beside them).

Source code
-----------
The folder source holds the source code we wrote for this release (source\src, one archive per program, without
comments except licence notices and build notes), BUILD.txt, which names every third-party library and engine with its
exact version and where to get it and says how to build everything, in order, and README.txt with the written offer of
the source of the GPL, LGPL and MPL components in this release. The archives are .tar.zst files (7-Zip with its zstd
plug-in, or tar on Linux, opens them).
