# Changes made on the Mac

## Source changes (all in `source-changes/mac-fixes.patch`, December 25, 2026)

- `bob/CMakeLists.txt`: adds the include folder `compat/mac`; links `bob` with `-Wl,-no_fixup_chains`, because the packed
  tables hold about 1,150 unaligned pointers and Apple's linker refuses them with chained fixups.
- `bob/SRC/compat/mac/{features.h,malloc.h,linux/input.h}`: new, small stand-ins for Linux headers.
- `bob/SRC/compat/bob_controls.cpp`: on Apple, joysticks go through SDL, as on Windows, not evdev.
- `bob/SRC/compat/bob_live_replaylab.cpp`, `bob_replaylab_pane.cpp`, `bob/SRC/replaylab/owner_watch.h`: compile fixes
  (headers and names that differ on the Mac).
- `bob/SRC/MFC/FULLPSYS.CPP`, `bob/SRC/MOVECODE/MOVEALL.CPP`: compile fixes for Apple clang (stricter declarations and casts).
- `bob/SRC/compat/bob_video.cpp`: **crash fix.** The drawing thread polled SDL events; macOS allows that only on the main
  thread. On Apple, `pump_events()` now returns early on other threads and the Run loop reads the events. SDL's OpenGL
  updates are dispatched asynchronously. The optional second "Instrument panel" window is off on the Mac, because it was
  created on the drawing thread. It needs a proper main-thread version.

## Build choices that differ from the kit

- **No music in the flight sim.** `flight-sim-no-music/` is a FluidSynth stand-in whose functions report failure; the game then
  carries on without music. Sound effects (OpenAL) are included. For music, build the real FluidSynth for macOS 14.
- SDL2 2.32.10 and OpenAL Soft 1.25.2 were built from source for macOS 14 instead of taken from Homebrew.
- OpenAL needs `-DHAVE_WFUNCTION_EFFECTS=OFF` with Apple clang 21.
- KataGo: the kit's `CMAKE_IGNORE_PREFIX_PATH=/opt/homebrew` hides Homebrew's Eigen; `Eigen3_DIR` must be given.
- lc0: built with Eigen 5.0.1 from Homebrew and `--wrap-mode=nodownload`. It also needs Abseil 20240722.0, which the kit does not
  mention (meson would download it).
- The flight sim's data keeps its 21 Windows files (.ocx, .dll and so on): the game reads pictures from at least one.

## Window fix for small screens (December 25, 2026; tested on a 1280 x 720 screen)

- `rust/crates/iq_ui/src/monitor.rs`: `fit_on_screen` leaves room for the menu bar, the title bar and the Dock on the Mac.
- `FRI/bridgeIQ/rust/biq_ui/src/fontscale.rs`: no text size is worked out before the window exists (a size of 0 gave 50 percent and
  a window up to 2000 wide, which hid the bidding box); the window is fitted to the screen at the start.
- `FRI/bridgeIQ/rust/biq_ui/ui/main.slint`, `rust/crates/games/poker_ui/ui/main.slint`: smaller minimum sizes.
- `rust/crates/iq_ui/src/textzoom.rs`, `rust/crates/games/poker_ui/src/lib.rs`: below 1200 x 850 Poker's text shrinks with the window.
- Tests run on the Mac: `text_size`, `dialog_fit`, `side_dummy`, `keys_r2`, `winmode`, `text_size_lint` and the `iq_ui` unit tests
  pass. `table_size` (needs `pdftotext`) and one of the two `zoom_layout` tests (needs the network) fail with and without this change.

## If you run the games in a sandbox

The flight sim's launcher, screens and engine talk over a Unix socket in the temporary folder; blocking it ends the game with
`BOB_SCREENS_GONE`.

## Packaging changes (`packaging-mac.patch`)

- `build_macos.sh stage`: takes SDL2 and OpenAL Soft from `$SGW_MAC_LIBS` (built for macOS 14) and their licences from
  `$SGW_MAC_EXTRA`, instead of `dylibbundler` and Homebrew; adds `source/mac/`.
- `build_macos.sh zip`: the personal-data scan stopped on the folder name `.agent-notes`, which the kit's own packaging archive
  mentions in its scan rules and notes. That one word is now allowed in that one archive; everything else is scanned as before.
- `verify_macos.sh`: the time-limit helper started programs without their input, so the Fairy-Stockfish check always failed.

## Seen while testing

- The live Replay Lab window stayed open after the flight sim was closed.
