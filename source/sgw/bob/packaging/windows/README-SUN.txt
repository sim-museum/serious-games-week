Combat Flight Sim 1940 for Windows: the flight sim add-on of Serious Games Week, release @RELEASE@
================================================================================================

What it is
  The Sunday game, Combat Flight Sim 1940 (the Battle of Britain flight sim), for the Windows version of Serious Games
  Week. It belongs to release @RELEASE@ and is added to that release's folder.

How to add it (once)
  1. Unpack the Serious Games Week zip for Windows (SeriousGamesWeek-win-@RELEASE@.zip) as usual.
  2. Unpack this zip into the SAME place, so that its folder SeriousGamesWeek-win-@RELEASE@ falls onto the one
     that is already there. Say "Replace" when Windows asks about sgw.exe: the add-on's sgw.exe is the same week menu
     that also knows how to start the flight sim. Nothing else is replaced; the add-on adds the folder SUN.
  3. Start sgw.exe as before and choose Sunday (Flight Sim).

  The first start of the flight sim copies its game data (about 0.8 GB) into your own folder
  (%LOCALAPPDATA%\sgw\bob); this takes a minute. Your pilot files (log book, saved games, recordings) go to
  %USERPROFILE%\sgw\Flight Sim\Battle of Britain. Nothing is written into the Serious Games Week folder.

What is in it
  sgw.exe                      the week menu (it replaces the release's own)
  SUN\bob.exe                  the flight sim
  SUN\SDL2.dll, OpenAL32.dll, libfluidsynth-3.dll, sndfile.dll   window, sound and music libraries
  SUN\replaylab-live.exe, replaylab-facts.exe, replay-analyst.exe the Replay Lab window and its fight analysis
  SUN\drive_c                  the game data (installed into %LOCALAPPDATA%\sgw\bob on the first start)
  SUN\terrain                  the 1940 map of south-east England (read in place)
  SUN\SRC                      the screens' layouts
  SUN\doc                      the game's licence, the changed source code, and the libraries' licences and sources

Good to know
  * Needs a graphics card with OpenGL 2.1 or later and its Windows driver (the one from the card's maker works best).
  * Multiplayer between two Windows PCs works as on Linux (UDP port 47624: allow the program when the Windows firewall
    asks). A Windows PC and a Linux PC of the same release compute the same flight (checked under Wine on the build PC),
    but this has not been tried between two real PCs yet.
  * Session passwords do not work in the Windows version of the flight sim: a Windows host with a password refuses
    every guest, and a Windows guest cannot join a host that set one ("This copy of the game cannot check passwords").
    Host the flight sim without a password.
  * Two pilots on ONE Windows PC share one game folder (on Linux each has its own); play one pilot per PC.
  * Head trackers are not supported on Windows yet.
  * The game's installed data has no music files (as in the Linux version): there is no music, only sound.
