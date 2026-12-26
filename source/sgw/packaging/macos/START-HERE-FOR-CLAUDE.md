# START HERE (for Claude): build the Mac version of Serious Games Week @RELEASE@

The person has unzipped this kit on their Mac (Apple silicon), opened Claude in this folder and said "follow
START-HERE-FOR-CLAUDE.md". Do the steps below in order. Follow CLAUDE.md in this folder at every step: stay inside
this folder, ask before installing anything or touching anything outside it, never upload, no credentials, no
personal data in what you write.

The goal: `out/SGW-macos-@RELEASE@.zip` (with its `.sha256`), checked by `./verify_macos.sh`, and a report
`out/REPORT-mac-build.md` saying what passed, what failed and what was not tested.

Nothing of this kit was built or run on a Mac before (it was made on Linux, where the Rust code was only compile-checked
for aarch64-apple-darwin). Expect build errors that need small Mac-specific fixes.

## 1. Look around (no changes)

1. Read `CLAUDE.md` and `BUILD-macos.txt`. The release is the first line of `RELEASE.txt`.
2. Check that this is the kit folder: `build_macos.sh`, `verify_macos.sh`, `source/`, `vendor/`, `RELEASE.txt` are
   here.
3. Run `./build_macos.sh check`. It installs nothing; it lists each tool as OK or MISSING and checks the kit's
   checksums (`SHA256SUMS-kit`). If the checksums fail, ask the person to unzip the kit again; stop.
4. Look for the game data file `SGW-data-@RELEASE@.zip` in this folder and in the folder above (only those two places).

## 2. Ask the person (one message, numbered, plain words)

Ask only what applies; for example:

1. "The Xcode command line tools are missing. May I start their installer (`xcode-select --install`)? A window opens;
   you click Install. It takes a few minutes."
2. "Homebrew is missing. Please install it yourself from https://brew.sh (it asks for your password, which I must not
   type). Tell me when it is done."
3. "May I install these Homebrew packages (they go to /opt/homebrew, outside this folder):
   `brew install <the missing ones>`?"
4. "Rust 1.100.1 is needed. Choose one: (a) I install rustup only inside this folder (tools/, nothing else changes);
   (b) I install rustup the usual way into your home folder (~/.rustup, ~/.cargo); (c) you install it yourself."
5. "The build downloads the source of the game engines from GitHub at fixed versions (KataGo, Fairy-Stockfish, lc0 and
   lc0's libraries), about 200 MB, into this folder. May it?"
6. "The game data file SGW-data-@RELEASE@.zip was not found here or in the folder above. Please copy it there, or say
   'skip' (the zip is then built and checked without the data)."
7. "At the end, may the check open each day's game window for a few seconds (`./verify_macos.sh smoke`)? Please do not
   type or click while it runs (about 5 minutes)."

Wait for the answers. Do what they allow; for anything refused, go on without it and say so in the report.
Rust inside this folder (answer 4a): see BUILD-macos.txt, step 1c (the commands use `tools/` in this folder).

Run `./build_macos.sh check` again until everything is OK.

## 3. Build, one step at a time

Run each step on its own and look at its result before the next:

    ./build_macos.sh unpack
    ./build_macos.sh rust
    ./build_macos.sh dds
    ./build_macos.sh katago
    ./build_macos.sh chess
    ./build_macos.sh sun
    ./build_macos.sh stage
    ./build_macos.sh app
    ./build_macos.sh zip

The rust step takes the longest (about 10 to 30 minutes). Long steps: run them with a long timeout and read the end of
the log rather than the whole log (`tail -n 60 build/logs/<name>.log`, `grep -n -m 40 'error' build/logs/<name>.log`).

When a step fails:
1. Read the errors it printed and `build/logs/<name>.log` (the first error matters most).
2. Decide whether it is a Mac-specific problem (a missing header or function on macOS, a Linux-only flag, a library
   name, a path, a Homebrew prefix, BSD vs GNU command options in a script). If it is, fix it in `build/src/sgw/...`
   (or in `build_macos.sh` / `verify_macos.sh`), note it in `out/CHANGES-ON-MAC.md`, and run the same step again.
   Do not run `unpack` again after fixing (it would throw the fixes away; it refuses unless `FORCE=1`).
3. At most five fix attempts per step. If it still fails, or the fix would change how a game plays, stop and ask the
   person whether to build the rest without that part. Never hide a missing part.
4. Network or tool problems (a download fails, Homebrew is too old): tell the person what failed and ask.

Places where problems are most likely (none of this ran on a Mac yet):
- `sun`: the flight sim engine (C++, CMake). Its macOS code paths compiled on Linux in November; much changed since.
  Watch for `<malloc.h>`, `/proc`, `prctl`, `gettid`, `SOCK_CLOEXEC`, `MSG_NOSIGNAL`, X11 or Wine names, GNU linker
  flags (`--whole-archive`), the CMake target names (`replaylab_live`, `replaylab_facts`).
- `rust`: the Rust code compiled for aarch64-apple-darwin, but nothing was linked: link errors (frameworks, a `-l`
  library, a C build script of a crate) are possible.
- `chess`: lc0's meson option names (`meson configure build/mac-cpu` lists them); Fairy-Stockfish's `ARCH=apple-silicon`.
- `katago`: Eigen's include folder (`$(brew --prefix eigen)/include/eigen3`); OpenCL is the system framework.
- `stage`: `dylibbundler` and the `SUN/libs` names; `rust/tools/third_party_notices.py` (it reads Slint's licence from
  `build/cargo-home/registry/src/vendored`).
- `app`/`zip`: `codesign`, the personal-data scan (`build/personal-scan.txt`), the path gate.

After the last step run `./build_macos.sh fixes` (saves your changes as `out/mac-fixes.patch`).

## 4. Check

    ./verify_macos.sh            (always)
    ./verify_macos.sh smoke      (only if the person agreed to windows opening, answer 7)

Read `out/verify/REPORT.txt`. A FAIL is either fixed (back to section 3, the step that makes that part) or reported.
The Gatekeeper line is expected to be SKIP (ad-hoc signed, not notarised).

## 5. Report

Write `out/REPORT-mac-build.md` (no personal data; paths relative to this folder):
- the result file: `out/SGW-macos-@RELEASE@.zip`, its size in bytes and its sha256 (from the `.sha256` file);
- each build step and each check: passed, failed (with the reason in one line), or untested (and why);
- every fix (from `out/CHANGES-ON-MAC.md`) and the patch `out/mac-fixes.patch`;
- what this kit cannot test on one Mac, to be tested by people: playing with other computers on the local network
  (Mac with Windows and Linux of the same release), game pads, joysticks and wheels (if none was plugged in), a full
  flight in the flight sim, Ultimate and Sim Racing in play beyond the smoke, the OpenCL builds of KataGo and lc0
  against the processor builds, a download through a web browser with the quarantine mark.

Then tell the person, in a few lines: where the zip and the report are, that nothing was uploaded or published, which
steps failed or were skipped, and that they can copy `out/SGW-macos-@RELEASE@.zip`, its `.sha256`,
`out/REPORT-mac-build.md` and `out/mac-fixes.patch` out of the kit folder themselves to pass them on.
