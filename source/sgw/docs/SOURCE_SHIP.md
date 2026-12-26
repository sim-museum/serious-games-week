# The source in every package (PO 2026-12-17)

> "each app image should include all the source code needed to make that app image, with no comments in the source
> code except 1. license or similar and 2. instructions about how to build from that source code. Thus each appImage
> (for ubuntu, windows or mac) includes its own source code repo"

PO decision of the same day, narrowing it: ship **only the source we created** (and, for the flight sim, the engine we
ported: the bob repository); **no third-party source** ("anything else can be obtained by an experienced developer"):
BUILD.txt names each third-party piece with its exact version, URL and the commands to get it. Each package carries
only its own platform's build files.

This **supersedes the earlier plan to strip the comments from the development repositories** (12-14: "comment removal
planned after the build"): the development trees keep their comments. The comments are removed only from the copy that
goes into a package, at packaging time, by a tool that checks every file it changes.

## What each package carries

| | AppImage `usr/share/sgw-source/` | Windows zip `source\` | Mac (no package yet) |
|---|---|---|---|
| stage | `build_sgw_appimage.sh source` (after `opentrack`, before `pack`) | `build_sgw_windows.sh source` (before `zip`) | `build_sgw_mac.sh source` (stub) |
| `src/<repo>-src.tar.zst` | packaging, rust, TUE_ultimate_rust, FRI_bridgeIQ, WED_kramnikChess, THU_katrain-fork (only our changes, as a patch), bob | the same | the same |
| platform files | the AppImage's (AppRun, build_sgw_appimage.sh, headtracker, opentrack kit, audit and test scripts, docs/SETUP.md, Bridge's pack_appdir.sh, bob's build-appdir.sh/install.sh) | the Windows ones (build_sgw_windows.sh, packaging/windows, docs/WINDOWS.md, Ultimate's package_windows.sh, bob's packaging/windows) | the Mac ones (build_sgw_mac.sh, bob's packaging/macos) |
| `BUILD.txt` | the Linux build: Ubuntu packages, `cargo fetch`, the engines' git URLs and commits, KataGo, linuxtrack, OpenTrack/OpenCV, then every step | the cross-build: MinGW, `cargo fetch`, dds-bridge-sys, KataGo, zlib, OpenCL headers, Fairy-Stockfish, lc0, OpenBLAS, the flight sim's SDL2/OpenAL/FluidSynth builds, then every step | the Rust builds and bob's Mac kit |
| `README.txt` | contents + **written offer** (below) | the same for the zip | contents |
| `MANIFEST.txt`, `STRIP_REPORT.txt` | sha256 and commit of each archive; what was done to every file | | |

Each package's source tree leaves out the other platforms' packaging scripts, docs and BUILD file; the repositories
otherwise ship whole (their cfg-gated code covers every platform). All archives unpack into one tree laid out as the
build PC's: `sgw/`, `sgw/rust`, `sgw/TUE/ultimate_rust`, `sgw/FRI/bridgeIQ`, `sgw/WED/kramnikChess`, `sgw/bob`,
`sgw/THU/katrain-fork-changes.patch`. Our repositories ship as `git archive HEAD` (committed source only, no history);
a repository with uncommitted changes is refused. Local notes are left out (`CLAUDE.md`, `.agent-notes/`, backlogs).

The KaTrain fork ships as **our changes only**: `git diff --binary f4981cf9..HEAD` (f4981cf9 is upstream KaTrain's
commit the fork started from, https://github.com/sanderland/katrain), comments stripped from the added lines and every
new file stripped whole; it applies to that upstream commit.

The flight sim's changed source in `usr/share/doc/bob/bob-src-<commit>.tar.zst` (Empire licence 2.2) is the same
stripped archive, byte for byte, as `src/bob-src.tar.zst` (squashfs stores it once); the Windows stage `source` copies
its own bob archive over `SUN\doc\bob\bob-src-*.tar.zst` and the stripped `build_chess_engines.sh` and patches over
`doc\chess\source\`. The licence and notice texts that must accompany the binaries stay where they were (`usr/share/doc`
in the AppImage, `doc\` and `SUN\doc\` in the zip).

## The written offer, and why the pointer list exists

The packages carry GPL, LGPL and MPL components **in binary form**: in both, Fairy-Stockfish and lc0 (GPL-3, with our
patches), the Maia networks (GPL-3), Eigen (MPL-2.0, inside KataGo and lc0) and the Rust crates under the MPL; in the
AppImage also the Ubuntu libraries it bundles (Qt 5.15.18, glib, SDL2, OpenAL Soft, FluidSynth, libsndfile, libusb, the
GCC runtime libraries and others); in the zip also OpenAL Soft, FluidSynth and libsndfile. Those licences require the
corresponding source to come with the binaries, or a written offer of it. Since the packages no longer carry
third-party source, README.txt holds that offer: for each component its name, exact upstream version, upstream URL
(for Ubuntu packages the `apt-get source <package>=<version>` command and the Launchpad page) and, where we changed it,
the patch in `src/`; and the promise to give a copy of the source to anyone who asks, for three years from the release.
The AppImage's list of Ubuntu libraries is made from the staged AppDir itself (`--binaries`: every bundled `.so` mapped
to its Ubuntu package, kept if its copyright file names a GPL, LGPL or MPL licence), which is why the stage `source` now
runs after `headtracker` and `opentrack`. The MPL/GPL/LGPL Rust crates come from `cargo metadata` of the three
workspaces. The other components (MIT, BSD, Apache, zlib) need only their licence texts, which ship in the doc folders.

## One code path

`packaging/tools/source_ship.py --package appimage|windows|mac --out DIR` does it for all three packages, from the list
`packaging/source_ship.toml` (repositories, platform files, exclusions, patch upstreams, the fixed part of the offer).
The three build scripts only call it. `--dry-run` prints what would ship with sizes; `--repo NAME --tar FILE` writes
one stripped repository (stage `sun`'s bob-src). The output is deterministic: sorted tar members, each repository's
commit time as mtime, uid/gid 0, zstd -19. The BUILD.txt texts are `packaging/source_ship/BUILD-<package>.txt`.

## The comment rule (decisions)

Kept:
1. **Licence and copyright notices**: a comment block (a run of consecutive comment lines, or one block comment)
   containing a notice: "copyright" with (c), ©, a year, a colon or a holder's name; "(c)" with a year;
   "trademark(s) of", "(tm)", ™, "registered trademark"; SPDX-License-Identifier, all rights reserved, "permission is
   hereby granted", "free software; you can redistribute", "licensed under", GNU (Lesser) General Public License, Mozilla
   Public License, "this source code form is subject", Apache License, licence/license agreement. Anywhere in the file,
   not only at the top: the Empire Interactive licence (5.1) forbids removing its copyright and trademark notices; all
   445 bob files with the Empire header keep it, and all 613 notice lines (see Licence below).
2. **Build instructions**: a comment whose text starts with `BUILD:`. The build instructions themselves are in BUILD.txt;
   the dev scripts were not edited to add markers.
3. **Program text that looks like a comment**: shebang lines, Python coding cookies; Python docstrings in files that use
   them (`__doc__`, doctest, click/typer/fire/docopt); Rust doc comments inside an item derived by a macro that reads
   them (clap, StructOpt, argh, bpaf, schemars, utoipa, bevy `Reflect`, strum `EnumMessage`, documented) are rewritten as
   the equivalent `#[doc = "..."]` attributes. Our code has no such derive today (0 converted).
4. Text inside strings, heredocs, raw strings, YAML block scalars: not comments, untouched.

Removed: every other comment, doc comments and docstrings included; trailing comments; the blank-line runs left behind.
Line numbers change, which only `__LINE__` / `line!()` (assert and panic messages) can see (accepted by the PO).

Third-party files inside bob (Microsoft, Sun, Arm, stb notices: 47 files, found automatically) are shipped unmodified.
bob (Empire Interactive's source, changed by us) and the KaTrain changes are stripped like our own code, notices kept.
Our patches to third-party code (`kramnik-selfcapture.patch`, `lc0-kramnik.patch`, `nibbler-kramnik.patch`,
`linuxtrack-headless.patch`, `sgw-opentrack.patch`, the KaTrain changes): comments removed from the added lines, new
files stripped whole, hunk headers recounted; context lines stay, so they still apply. The Nibbler patch (JavaScript, no
package uses it) is checked by hunk lexing only (accepted by the PO).

Rewritten at packaging time (harmless): `TUE/ultimate_rust/rust/.cargo/config.toml` named the build PC's own pkg-config
folder for libudev; the shipped copy points at the suite's `rust/tools/linkshim` (the same libudev.pc), as Bridge's does.

The OpenTrack build kit (our `make-bundle.sh`, `sgw-opentrack.patch` and build notes `VERSIONS.md`) is now committed as
`packaging/opentrack/` (it was only in `out/opentrack`); the upstream trees are not.

## The tool and its checks

`packaging/tools/strip_comments.py` (version in MANIFEST.txt) has a lexer per language and removes only what the lexer
marks as a comment; every changed file is checked, and the original ships if a check fails:

| language | lexer handles | check |
|---|---|---|
| Rust | line, nested block, doc comments; strings, byte/C strings, raw strings, chars vs lifetimes, raw identifiers | `rust_tokcmp` (proc-macro2 + syn): token streams equal except the removed doc attributes; `syn::parse_file` agrees |
| C/C++ | `\`-newline continued line comments, block comments, strings, raw strings, char literals, digit separators, `#include <…>`, CRLF | `gcc -fpreprocessed -dD -E -P` (GCC's own comment removal) of both, equal modulo whitespace |
| Python | `tokenize` comments, `ast` docstrings | `ast.dump` equal |
| shell | quotes, `$'…'`, `$(…)` with case patterns, `${…}`, `$((…))`, backticks, heredocs, here-strings | bash's `declare -f` of the script as a function body equal |
| TOML / YAML / Julia | strings, block scalars, `#= =#`, interpolation | `tomllib` / `yaml.safe_load_all` / `Meta.parseall` equal |
| Slint, CMake, GDScript, WGSL, meson, JS (patches) | strings, nested comments, bracket arguments | code lines equal on re-lexing (Slint also compiled by the cargo check, CMake by the bob build) |

Everything else (Markdown, text, JSON, data, art, bob's legacy `.dsp .mak .rc .bat .asm`) ships as it is.
Unit tests: `python3 packaging/tools/test_strip_comments.py` (38 tests).

## Commands

```
python3 packaging/tools/source_ship.py --package appimage --release <YYMMDD-HHMM> --binaries <AppDir> --out <AppDir>/usr/share/sgw-source
python3 packaging/tools/source_ship.py --package windows  --release <YYMMDD-HHMM> --out <release folder>/source
python3 packaging/tools/source_ship.py --package mac      --release <YYMMDD-HHMM> --out <folder>/source
python3 packaging/tools/source_ship.py --package <p> --dry-run
packaging/build_sgw_appimage.sh source        # the AppImage stage (SOURCE_SHIP_WORK=$OUT for its scratch)
packaging/build_sgw_windows.sh source         # the Windows stage
packaging/build_sgw_mac.sh source             # the Mac hook
python3 packaging/tools/test_strip_comments.py
packaging/tools/source_proof.sh <source folder> <scratch> [unpack fetch cargo bob tu deps win]   # win: the Windows source
python3 packaging/tools/personal_scan.py --top 30 <folder or file>...   # deny-list scan (also of AppImage extracts, zips)
```

## Results of 12-17 (proof runs on the current HEADs; the real run comes after the merges)

Runs: `source_ship.py --package appimage --binaries out/sgw.AppDir` (the AppDir of the 12-16 build), `--package
windows`, `--package mac` into `out/sourceship-1217/run5/`, 3-4 minutes each. Commits: packaging bc1daa2 (main, without
this branch's files), rust d85ca4c, TUE/ultimate_rust f41024c, FRI/bridgeIQ 21a2630, WED/kramnikChess fe167bb,
THU/katrain-fork c93d8a2 (changes since upstream f4981cf9), bob 1a618d36 (linux-port).

**Stripping** (AppImage set): 3,416 files stripped, 245 without comments, 3,736 not program source (data, art,
Markdown, bob's legacy build files), 47 third-party files inside bob shipped unmodified, 2 symlinks, 18 other-platform
packaging files left out. 283,607 comments removed (about 312,700 lines). **0 files failed a check (100 %)**:

| language | stripped files | check |
|---|---|---|
| Rust | 1,554 | rust_tokcmp: all equal token for token apart from 31,556 removed doc comments; all parse with syn; 0 spacing changes |
| C/C++ | 1,166 | 1,165 `gcc -fpreprocessed` equal; 1 (bob `SRC/BFIELDS/QMISS.CPP`, MSVC's `#@`, which GCC refuses) by code lines |
| Python | 421 | `ast.dump` equal |
| shell | 108 | bash `declare -f` equal |
| Slint 48, GDScript 47, CMake 21, WGSL 2 | | code lines (Slint compiled by the cargo check, CMake by the bob build) |
| TOML 32, Julia 12 | | `tomllib`, `Meta.parseall` equal |
| patches | 5 | kramnik-selfcapture -46, lc0-kramnik -14, linuxtrack-headless -1, KaTrain changes -595 (the 861-file diff, new files stripped whole): applied to their upstream trees at the pinned commits, both versions, every changed file compared by its language oracle; nibbler-kramnik -11: hunk lexing only |

The opentrack patch joins them once this branch is merged (it is committed here as `packaging/opentrack/`).

**The package, with what BUILD.txt fetches, builds** (`packaging/tools/source_proof.sh run5/appimage proof5 unpack
fetch cargo bob tu deps`, then `run5/windows proof5w unpack win`): only the src/ archives unpacked into an empty folder;
- BUILD.txt's crate step, `cargo fetch --locked` in the three workspaces into a private `CARGO_HOME` (1.2 GB, a few
  seconds on this line), then `cargo check --workspace --offline` of all three inside `bwrap --unshare-net` (no network
  at all) from that `CARGO_HOME`: passed (rust 1.4 min, Ultimate 3.5 min, Bridge 2.8 min; the .slint files compiled by
  their build scripts). The fetch is all the Rust build needs.
- bob from the stripped tree (`cmake -G Ninja -DBOB_ARCH64=ON -DCMAKE_BUILD_TYPE=RelWithDebInfo`, `ninja bob
  replaylab-live replaylab-facts`, no network): built; `bob.exe` cross-built with MinGW-w64 from the Windows package's
  tree (with the flight sim's Windows libraries of `out/sun-win-1216/deps`): built.
- All 177 translation units of bob's Linux build, preprocessed with their own flags (`gcc -E -P`, `__LINE__` fixed to 0)
  from the stripped tree and from `git archive HEAD` of bob: 177 of 177 identical (negative control: one appended line
  is reported).
- BUILD.txt's git steps: Fairy-Stockfish cloned at 9f778da and lc0 at v0.32.1: our stripped patches apply; KataGo
  v1.16.4 clones at 4b8de63b; upstream KaTrain cloned at f4981cf9: the stripped `katrain-fork-changes.patch` applies.
  BUILD.txt's download URLs (Windows: OpenBLAS 0.3.32, zlib 1.3.1, OpenCL-Headers v2024.10.24, SDL2 2.32.10 mingw,
  OpenAL Soft 1.24.3, FluidSynth 2.6.4) all answer.
- Earlier the same day (full scope, now dropped): `cargo build --release -p sgw` from the stripped tree built and ran,
  and Fairy-Stockfish built from the original and from the stripped patch gave byte-identical binaries.

**Sizes** (zstd -19):

| | AppImage | Windows zip | Mac |
|---|---|---|---|
| src/ (7 archives) | 170.6 MB | 170.6 MB | 170.6 MB |
| texts | 0.1 MB | 0.1 MB | 0.1 MB |
| change | 403 MB on 12-16 (six repositories, zstd -9) -> 171 MB: **-232 MB** | **+171 MB** (zip about 2.33 GB instead of 2.16 GB) | - |

Ultimate's repository is 94 MB of it (its art and athletes), rust 57 MB, bob 10 MB, Bridge 8 MB, the KaTrain changes
0.3 MB. The per-platform archives differ only in the packaging files they leave out.

The AppImage's written offer lists 58 components: the four fixed ones (Fairy-Stockfish, lc0, Maia, Eigen) and 54 Ubuntu
packages found in the AppDir (Qt 5, glib, SDL2/SDL3, OpenAL Soft, FluidSynth, libsndfile, libusb, the GCC runtime,
glibc's libmvec, ...); the Windows one seven (Fairy-Stockfish, lc0, Maia, Eigen, OpenAL Soft, FluidSynth, libsndfile).
No Rust crate is under a copyleft licence without a permissive alternative (Slint is used under its royalty-free
licence, r-efi under MIT/Apache), so none is listed.

**Personal data**: no key-like text, no `~/.config` content, not one occurrence of the PO's e-mail address (the run
refuses to ship if there is one). E-mail addresses left: `bob@rowansoftware.com` inside Empire Interactive's notice,
font licence authors in bob's Replay Lab, file-name false positives. Home-folder paths in program text (339
`/home/<login>`, nearly all in tests, test oracles and developer tools; `/home/ann` test fixtures) stay, as the PO
accepted; STRIP_REPORT.txt lists each.

## No personal paths in the packages (PO 12-17: "scrub the paths first")

**Source.** At packaging time (never in the development repositories) the reviewed rules `[[scrub]]` of
`source_ship.toml` rewrite, in order: agents' scratch folders (`/tmp/claude-N/.../scratchpad` -> `/tmp/scratchpad`),
the build PC's home (`/home/<login>` -> `/home/user`), its external disk (`/run/media/<login>` -> `/run/media/user`),
agent-tool project names, coding-agent nicknames (`<login>-37` -> `agent-37`), the login name as a value
(`USER=<login>` in the login-name test, a lobby test's player list -> `user`), the agents' folder (`.agent-notes` ->
`.agent-notes`, named only by dev-tree exclusions and worktree detection) and agent worktree ids. `{user}` in the rules
stands for the login name, so the list itself names no one. Generated `.pyc` files (they held absolute paths) are left
out. Then **every file written** (each member of each archive, patches, binary-looking files, BUILD.txt, MANIFEST.txt,
STRIP_REPORT.txt, README.txt) is scanned by `packaging/tools/personal_scan.py` for the deny list (`[deny]`: the home,
disk and Wine-user paths of the login name, the login name as a word, `.agent-notes`, agent ids, agents' temp folders,
real tailnet host names), plus, added at run time and never written into any file: git's `user.email`, this PC's
agent session ids (the names of the session logs) and the lines of `~/.config/sgw/source-ship-deny.txt` (this PC's
tailnet addresses). One hit stops the stage. Placeholders that are not personal (`tail1234.ts.net` in tests) are
allowed. Host names of one letter (the two test PCs) cannot be scanned for; none is written in the source.

Counts (AppImage set, 12-17; the Windows and Mac sets alike). **Before** (the stripped source, unscrubbed): 345 home
paths (339 in program text, 6 in three generated `.pyc` files, which also held 3 agent worktree ids), 2 external-disk
paths, 10 `.agent-notes` folder mentions (the other 30 `.agent-notes...` hits were identifiers such as Bridge's
`preference.claude_code_enabled`, not personal, and are not matched), 7 uses of the login name as a value, 4 agent
nicknames, 1 agent scratch folder; the tailnet names in tests are placeholders (`tail1234`). **Rewritten**: 339 home
paths in 223 files (218 tests, test oracles or developer tools, 5 others: notes and a gate script), 2 disk paths, 10
`.agent-notes` mentions in 8 files, 7 login-name values in 3 files, 4 nicknames in 2 files, 1 scratch folder; the 3 `.pyc`
left out. **After**: the deny scan of every written file: AppImage 7,609 files, Windows 7,602, Mac 7,594: **0 hits**.
Rowan's own 2000 network paths in bob's legacy scripts (`s:\projects\bob\<login>\...`, with backslashes) are Empire's
original text and not touched; the scan does not match them.

No program reads a hard-coded home path at run time: the two hits outside tests and tools were a `#[cfg(test)]`
fallback (racer_launcher `carset55.rs`, which reads `RACER_DATA_ROOT_GAMEDATA` first) and a Replay Lab gate script
(`bob/SRC/replaylab/gate/rl2_py.py`). The rewritten test fixtures (data that exists only on the build PC) now point to
`/home/user/...`; those tests skip or fail without the data, as they did on any other PC before.

**Binaries.** The build scripts now remap every build path:
- Rust (all three packages): `RUSTFLAGS=--remap-path-prefix` for `$HOME` (-> `/home/user`), then the more specific cargo
  home (`/cargo`), rustup (`/rustup`), the suite folder (`/sgw`), `$OUT` (`/sgw-out`), bob (`/bob`) and, for Windows, the
  source and target folders; the last matching prefix wins (checked). `CARGO_INCREMENTAL=0`.
- C/C++: `-ffile-prefix-map` (covers `__FILE__` and debug info) for bob, built for the AppImage in its own folder
  `$OUT/bob-build64` (the development `build64` keeps its flags), the Windows flight sim (CFLAGS/CXXFLAGS for
  `build_sun_win.sh`; a new build folder applies them), KataGo for Windows, Fairy-Stockfish (`EXTRACXXFLAGS`) and lc0
  (meson `cpp_args`) for Windows; BUILD.txt tells the Linux engine and KataGo builds to export the same CFLAGS/CXXFLAGS.
- bob's three programs in the AppImage are stripped of debug info (the Rust programs already were).
- Before packing, the AppDir and the Windows folder are scanned with the same deny list; a hit stops the pack
  (`SGW_ALLOW_PERSONAL=1` to pack anyway after review).

Proof of the remapping (`out/sourceship-1217/remap-proof`): a small crate with a crates.io dependency, built without and
with the flags: release 4 and debug 5 strings with the home path -> 0 and 0 (`strings -a | grep -c`, also for the bare
login name); the registry paths become `/cargo/registry/...`. A small C file with `__FILE__`, `assert` and `-g`: gcc 3
-> 0, MinGW-w64 gcc 5 -> 0; it prints `/sgw/...`.

**The packages built so far** (scanned, not changed; the next build applies the fixes):
- AppImage 261216-1050 (`--appimage-extract` into scratch): 43,659 files (archive members included), 277 with hits,
  8,573 hits. ELF programs 11 files / 8,136 hits (vancouver-ultimate 1,884, racer 1,777, sgw-rs 1,216, biq 1,143,
  racer_launcher 1,064, katago-cpu 472, bob 284, racer_coach 138, replay-analyst 131, replaylab-live 18,
  replaylab-facts 9: the cargo registry, repository and target paths of panic messages and debug info, KataGo's and
  bob's `__FILE__`/debug paths); scripts 129 / 191 and other text 113 / 200 (nearly all inside the old
  `usr/share/sgw-source` and bob-src archives, which the new stripped and scrubbed source replaces); the flight sim's
  data: the Wine profile folder `drive_c/users/<login>/` (Gecko cache, temp files: file names) and two Start Menu
  shortcuts holding the home path; `bin/sgw-day` (an agent nickname in a comment); Wine Gecko's public-suffix list,
  add-on block list and dictionary (the login name is an English word: false positives, now allowed); caches 3
  (`.pyc` in the old source archive).
- Windows 261216-1050-full folder: 52,303 files, 62 with hits, 22,870 hits: the Rust exes (racer 8,582,
  vancouver-ultimate 7,595, sgw 2,347, racer_launcher 1,961, biq 1,867, replay-analyst 300), bob.exe 40, the three
  KataGo exes 33-35 each, and 51 scripts inside the old bob-src archive. The chess engines, DDS and the data are clean.

Fixes in the build scripts for these: the remapping above (every Rust program, bob, the Windows KataGo, chess engines
and flight sim); bob's debug info stripped in the AppDir; the flight sim's data copied without `drive_c/users/` and the
Start Menu shortcuts (the native engine reads neither); `sgw-day` installed without comments (stripped and checked by
bash); the new source folder and bob-src replace the old archives. **Still to do by hand before the next build**:
rebuild `THU/katago-cpu/katago` with the prefix map (docs/SETUP.md now has the flag; it is a prebuilt engine the
AppImage copies), else the pack scan stops (`SGW_ALLOW_PERSONAL=1` overrides after review). For Windows, a new
`sun-win` build folder (CFLAGS are read on the first configure) and a KataGo/chess rebuild apply the flags.
One program read a build path **at run time**: Ultimate's `assets_dir()` fell back to
`env!("CARGO_MANIFEST_DIR")/../../../assets`, which no remapping can change. Fixed on the Ultimate repository's branch
`sourceship-1217-paths` (60f5bad, worktree `TUE/ult_sourceship_wt`): the development checkout is now found from the
binary's own place (`<checkout>/rust/target/<profile>/<binary>`), the same folder for a development build; for the PO
to merge. Other `CARGO_MANIFEST_DIR` uses are in tests or build-time include paths (not in the release binaries:
checked with `strings`).

**Metadata.** Tar members: uid/gid 0, no user or group names, GNU format, no git archive comment (members are re-tarred),
one mtime for every member of a run: `SOURCE_DATE_EPOCH` (the build scripts set it from the release stamp; otherwise the
newest commit time). The AppImage: every entry root-owned (appimagetool) and every time `SOURCE_DATE_EPOCH` (mksquashfs
reads it; two packs of a touched test AppDir were byte-identical). The zip: every file time `SOURCE_DATE_EPOCH`, entries
sorted, times as UTC, `-X` (no extra fields: no owner ids or names, no extended times; checked: 0-byte extra fields, two
zips of a touched folder byte-identical).

**The written offer's contact** is one field, `settings.offer_contact` in `source_ship.toml`, default "see the download
page this package came from". No personal e-mail address is written anywhere; the run refuses one.

## Licence: our code is MPL-2.0 (PO 12-17)

"Mozilla public license is my current plan." The packages now say so:
- `LICENSE` at the top of each package's source folder: the MPL 2.0 text as fetched from mozilla.org
  (`packaging/LICENSE-MPL-2.0.txt`, not retyped); in the binary packages `usr/share/doc/sgw/LICENSE` (AppImage, stage
  `rustdoc`) and `doc\sgw\LICENSE.txt` (Windows, stage `notices`), each beside `LICENCE.txt`
  (`packaging/LICENCE.txt`): our code is MPL-2.0, every other part keeps its own licence (the list), the flight sim's
  original code stays under Empire Interactive's terms.
- A "Licence" section in README.txt (the same text) and a licence paragraph in BUILD.txt.
- The MPL Exhibit A notice and `SPDX-License-Identifier: MPL-2.0` become the first comment block of every source file
  that is our code, at packaging time, after the comment removal (shebang and Python coding lines stay first). Not
  added to: third-party files (bob's Microsoft/Sun/Arm/stb files and its vendored musl libm, `SRC/compat/detmath/musl`,
  MIT), files that keep another licence or copyright notice after stripping (the Rust port of KaTrain's shapes, MIT;
  Bridge's `native_bidder.py`), the KaTrain changes (they stay under KaTrain's MIT licence; its LICENSE is MIT for the
  repository's own content), our patches to GPL/MIT/ISC code (under those licences), JSON and data, and **in bob every
  file of Empire Interactive's source release**: `bob_original` is ab87c6c9, the last of the four 2015 commits; a file
  whose path existed there (in any letter case) or that git sees as renamed from one keeps its Empire notice untouched;
  only files new in our port (`git log --diff-filter=A -M ab87c6c9..HEAD`) get the MPL notice.
- The licence blocks the comment remover keeps now need a real notice (copyright with (c), ©, a year, a colon or a
  holder's name; SPDX; licence phrases); a kept block ends at the MPL notice, so a comment after it is still removed.
- Checked in the written archives (`verify_licence_headers`): every file marked as ours has the MPL notice, every file
  marked as Empire's, third-party or another licence's is byte-identical to its stripped (or original) form.

Counts (AppImage set): 3,703 source files checked in the written archives; MPL notice added to 2,361 (rust 1,298,
Bridge 562, bob 392, Kramnik 47, Ultimate 45, packaging 17), 178 already MPL (Ultimate), 2 keep another notice
(the KaTrain shapes port, `native_bidder.py`), 1,107 bob files from Empire's release untouched, 55 third-party files
untouched; 0 failures. Windows 3,695 and Mac 3,693 checked, 0 failures. In bob, after stripping: all 445 Empire
headers, all 613 copyright/trademark notice lines and the 43 mentions of "trademark" are still there (4 files lost
prose that merely mentioned the word "copyright"); 0 of the 392 MPL-noticed files carries an Empire notice. Unit
tests: the header goes after a shebang and Python coding lines, keeps CRLF, and the comment remover keeps it while
removing a comment right after it (41 tests pass). The build proof ran on this source (scrubbed, MPL-noticed):
`cargo fetch` + offline `cargo check` of the three workspaces passed, bob built, 177 of 177 translation units identical.

**The flight sim engine's terms (quoted, not interpreted).** bob/LICENSE.md (in the packages: the flight sim's
`doc/bob/LICENSE.md`), Empire Interactive's agreement for Rowan's Battle of Britain source:
- 2.1: "the non-exclusive right to Exploit the Source Code and Executable Code on any medium; and 2.1.2 the
  non-exclusive right to create and distribute Derivative Works."
- 3.1.1: "when you distribute the Source Code or Executable Code or any Derivative Works to Recipients you will also
  include the terms of this Agreement;"
- 3.1.2: "when you make the Source Code, Executable Code or any Derivative Works ("Materials") available to download,
  you will ensure that Recipients must accept the terms of this Agreement before being allowed to download such
  Materials;"
- 3.1.3: "by Exploiting the Source Code or Executable Code you may not impose any further restrictions on a Recipient's
  subsequent Exploitation of the Source Code or Executable Code other than those contained in the terms and conditions
  of this Agreement;"
- 3.1.4: "not (and not to allow any third party) to profit or make any charge for the Source Code, or Executable Code,
  any Exploitation of the Source Code or Executable Code, or for any Derivative Works;"
- 3.1.6: "to attach prominent notices to any Derivative Works stating that you have changed the Source Code or
  Executable Code and to include the details anddate [sic] of such change;"
- 5.1: "In all Improvements which you make publicly available you shall include and not alter, remove or tamper with
  our copyright and trademark notices".
So modified source and binaries may be distributed under those terms, which include a no-charge clause (3.1.4) and an
accept-before-download clause (3.1.2); MPL cannot change them for the original files, and how 3.1.3 reads beside an
MPL notice on the new files of a derivative work is the PO's question (see Open points).

**Compatibility notes for what we link and ship.**
- Slint: used under the Royalty-free Desktop, Mobile and Web Applications License 2.0, which asks for "either" the
  AboutSlint widget in an About screen reachable from the top-level menu "or" the attribution badge on a public web
  page. The About dialogs of sgw (iq_ui `about.slint`) and Bridge (`main.slint`) show AboutSlint; the licence text and
  notices ship (`LicenseRef-Slint-Royalty-free-2.0.md`). Embedded systems are excluded by that licence (not our case).
  Slint's GPL option is not the one used, so MPL-2.0 for our code is not in conflict with it.
- Bevy, wgpu and most crates: MIT/Apache-2.0, no conflict.
- Fairy-Stockfish, lc0, KataGo: separate programs, started as child processes; our patches to the GPL engines are
  GPL-3 (they modify GPL code) and ship as patches, not as MPL code.
- Qt 5 (LGPL-3, in the OpenTrack bundle), SDL2 (zlib), OpenAL Soft and FluidSynth/libsndfile (LGPL): dynamically linked
  libraries the user can replace (in the extracted AppImage, beside the exe on Windows); their source is in the
  written offer.
- Eigen (MPL-2.0) is compiled into KataGo and lc0: the offer names it.

## Open points for the PO

- The written offer's contact is undecided: `settings.offer_contact` in source_ship.toml (default "see the download page
  this package came from").
- The flight sim: Empire's terms 3.1.2 (recipients accept before downloading) and 3.1.4 (no charge) apply to any hosting
  of the packages that contain it; whether MPL notices on the files new in our port fit beside 3.1.3 is for the PO.
- The KaTrain lessons (GPL-2) and problems (CC BY-NC-SA 4.0, non-commercial) ship as data in both packages.
- The opentrack and linuxtrack upstream builds remain manual steps described in `packaging/opentrack/VERSIONS.md` and
  BUILD.txt (no build script for OpenTrack/OpenCV themselves).
