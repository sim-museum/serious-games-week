# The release files (PACK2-1220)

PO 12-20: the release is posted on a page that takes at most 2 GiB (2,147,483,648 bytes) a file; the gate is
2,000,000,000 bytes (about 7 % below). The 12-18 release was one AppImage of 2.32 GB and one Windows zip of 2.34 GB.
Since PACK2-1220 a release is (PO 12-20, second word: ONE common data file):

| File | What | 261218-2009, re-cut |
|---|---|---|
| `SGW-data-<stamp>.zip` | the game data, the same for every system: Sim Racing (`SAT/`), Ultimate's athletes and fonts (`TUE/assets`), KataGo's networks and the Go lessons (`THU/`), the lc0 and Maia networks (`WED/`), Bridge's data (`FRI/`), the flight sim's game data (`SUN/drive_c`, short names), the period terrain (`SUN/terrain`), the dialog resources (`SUN/SRC`), `doc/data` | 1,916,657,777 bytes (4.74 GB unpacked, 33,344 files; 83,342,223 bytes below the gate) |
| `SGW-windows-<stamp>.zip` | the Windows programs, DLLs, engines, books, licences, `README.txt`, the shortcut script, `source/` | 423,165,527 bytes (0.76 GB unpacked) |
| `SGW-linux-<stamp>.AppImage` | the Linux programs, engines, libraries, head-tracker bundles, books, licences, `usr/share/sgw-source` | 530,057,720 bytes (1.27 GB unpacked) |
| `SHA256SUMS`, `RELEASE_NOTES.md` | the checksums; the release page's text | |

Should the data zip ever reach the gate, the `data` stage says by how many bytes and makes parts instead (the
fallback): `SGW-data-<stamp>-1of2.zip` (the games) and `-2of2.zip` (the flight sim), split by `DATA_RULES`; every
program, check and text handles both (the data file names come from `DATA_PARTS.txt`).

The data file is the same bytes for every system (a Mac file, `SGW-macos-<stamp>.zip`, would be a third system file:
another target of `release_pack.py split` and a stage of `build_sgw_release.sh`). Every zip holds the one top folder
`SGW-<stamp>/`: on Windows the data zip and the Windows zip are extracted into one destination folder and fill one
folder (no file is in two zips: the gate checks it); the AppImage finds the data zip next to itself.

Every file stays below 2,000,000,000 bytes (`packaging/tools/size_gate.sh`, `SGW_SIZE_MAX`). Format: zip with deflate
level 9 (`zip -9 -X`, sorted entries, fixed times): Windows Explorer opens it (it cannot open zstd or 7z), and the
AppImage reads it with its own code. 7-Zip's deflate at its best setting (`7z a -tzip -mx=9`) made the flight sim's
data 2.7 % smaller (546.9 against 562.0 MB): not needed. Unpacked on Linux the data takes 4.6 GB in
`~/.local/share/sgw/data/<stamp>` (unpacking took 12 to 25 s on the build PC's disk). Global settings shows
"Old game data" (other releases' folders there, with their sizes) and deletes them with "Delete old data" after asking;
`sgw doctor` lists them too. Nothing is deleted automatically.

## What goes where

`packaging/tools/release_pack.py` holds the rules: `DATA_RULES` (paths of the Windows release folder that are data, and
their part in the fallback) and `LINUX_DATA` (the AppDir's copies of the same files). Everything else is a system file's. The layout of
the data is the Windows folder's; the Linux engine reads it as it is (the flight sim's short `OPT-*` folder names of
`packaging/windows/short_paths.py`; nothing reads those folders by name). `split` refuses when the AppDir's copy of a
data file differs from the Windows folder's (`SGW_ALLOW_DATA_DIFF=1` to go on): the data is staged twice, once per
build, and both must agree. The AppDir's `drive_c` is not compared: it is the Wine prefix around the game folder (with
long names); the data has the Windows build's (`bob/packaging/windows/build_sun_win.sh`: the game folder and the fonts).

The data has `doc/data/` (README and the data's licences), `DATA_STAMP` (the release, `parts 1`) and
`MANIFEST-data.txt` (`stamp`, `part 1 of 1`, then `sha256 size path` per file); in the fallback each part has
`doc/data-<i>of<n>/` and `MANIFEST-data-<i>of<n>.txt`, part 1 the `DATA_STAMP` (`parts <n>`). The Windows folder has
`MANIFEST-windows.txt` and `DATA_PARTS.txt` (the data file names); the AppImage has `usr/share/sgw/MANIFEST-linux.txt`
and `usr/share/sgw/DATA_PARTS.txt`.

## How the programs find the data

`rust/crates/sgw/src/datapack.rs`:

* **Windows**: `sgw.exe` (menu and games) checks the folder of `sgw.exe` before it opens anything: `DATA_STAMP` of its
  own release and its manifest (every part's). Otherwise a window says which files to get and where to extract them (missing,
  another release, a part missing). `sgw.exe doctor` checks every file's size, `sgw.exe data verify` every checksum.
* **Linux**: `packaging/AppRun` runs `sgw-rs data locate`, which looks, in order, at `$SGW_DATA_DIR`; the data
  installed for this release, `~/.local/share/sgw/data/<stamp>` (the real home's, `$SGW_USER_DATA`; `$SGW_DATA_HOME`
  overrides); a folder `SGW-<stamp>/` next to the AppImage (used where it is, e.g. one extracted for Windows on a
  shared disk); the data zip `SGW-data-<stamp>.zip` (or its parts) next to the AppImage. It is unpacked once into
  `~/.local/share/sgw/data/<stamp>` with a progress window: every part present and of this release, the free space
  checked first (the data plus 0.3 GB), each file written to `<name>.part`, checked against its sha256 (and the zip's
  CRC) and renamed; all of it in `.<stamp>.partial/`, renamed to `<stamp>/` with `.sgw-data-complete` when every file
  is there. Interrupted (window closed, power, kill): the next start keeps the files already there and goes on. No data:
  a window says what to download and where to put it, and the AppImage exits 3. `doctor`, `data` and the other
  command-line commands run without data (doctor reports it). An AppDir that still carries its data (a development
  build, `build_sgw_appimage.sh ... pack`) skips all this.
  AppRun then makes the suite folder `SGW_ROOT` (`$SGW_HOME`) a union of the image and the data: each day's folder
  holds links to every entry of the image's and the data's folder, folders in both merged the same way (e.g.
  `WED/kramnikChess/engine`: the engines from the image, `nets/` from the data). Ultimate gets `VU_ASSETS`; the flight
  sim's `bob-AppRun` takes `drive_c`, `terrain` and `SRC` from `$SGW_DATA_DIR/SUN`.
  `SGW_DATA_NO_WINDOW=1`: messages on the terminal instead of windows (scripts, headless checks).

Old releases' data stays in `~/.local/share/sgw/data` (doctor lists it); nothing deletes it.

## Building a release

The final release build (after every game fix is merged), from the suite folder, 50 GB free:

    SGW_RELEASE=$(date +%y%m%d-%H%M) packaging/build_sgw_release.sh

runs every stage: `build` (`build_sgw_appimage.sh` up to its `stamp` stage in `$REL/lin`, `build_sgw_windows.sh` up to
`source` in `$REL/win`, with the same environment as before: `BOB_TERRAIN_DIR`, `KATAGO_WIN`, `DEPS`, `DL`,
`SAT_BANNED_NAMES`, ...), `split`, `data`, `linux`, `windows`, `verify`, `sums`. `REL` defaults to
`out/release-<stamp>`. Stages can be run one at a time (`build_sgw_release.sh split linux`). The outputs:
`$REL/SGW-data-<stamp>.zip` (or its parts), `SGW-windows-<stamp>.zip`, `SGW-linux-<stamp>.AppImage`, `SHA256SUMS`,
`RELEASE_NOTES.md` (paste into the release page; the file sizes are filled in). `verify` runs on every output file:
the size gate, the path gate over the zips that unzip together (150 characters with the top folder, no file in two
zips, no case clash, no name Windows cannot hold), `personal_scan.py` and `sat_names_check.sh` (the AppImage: its
extract).

A re-cut of an existing release without building (as PACK2-1220 tested it):

    SGW_RELEASE=<stamp> IMPORT_APPIMAGE=<old>.AppImage IMPORT_WINZIP=<old>.zip packaging/build_sgw_release.sh import
    SGW_RELEASE=<stamp> SGW_LIN_APPDIR=$REL/work/in-lin/squashfs-root SGW_WIN_FOLDER=$REL/work/in-win/SGW-<stamp> \
      SGW_OVERLAY_LIN=<dir with usr/share/sgw/bin/sgw-rs> SGW_OVERLAY_WIN=<dir with sgw.exe> \
      packaging/build_sgw_release.sh split data linux windows verify sums

(the overlays bring an `sgw` built from a PACK3-1220 tree as the same release; the `linux` and `windows` stages refuse
an `sgw` that cannot find the data).

## Checks

* `packaging/release_checks/pack-run.sh` (REL=<release folder>): the fresh-Ubuntu cage of `packaging/fresh_test.sh`
  with the data file next to the AppImage (`FRESH_DATA`); phases `nodata otherdata mismatch install days deep`
  (`RESUME=1`: the install is killed after `RESUME_AT` seconds and started again).
* Windows under Wine: `packaging/release_checks/wintools/` with the data zip and the Windows zip extracted into one
  folder (`sgw.exe doctor`, the week menu, `sgw.exe data verify`), as for 12-18.
* `cargo test -p sgw datapack` (zip reading, install, resume, refusals, messages).

## The Mac file (MAC-KIT 12-21)

No Mac is at hand here, so `SGW-macos-<stamp>.zip` is built on the Mac from a kit: `packaging/build_sgw_mac.sh`
(stages `source vendor kit zip`) writes `out/mac/SGW-macbuild-<stamp>.zip` (under 2,000,000,000 bytes): the Mac's
`source/` (`source_ship.py --package mac`), every crate of the three workspaces (`vendor/cargo-vendor.tar.zst`, offline)
and DDS's crate, `build_macos.sh`, `verify_macos.sh`, `BUILD-macos.txt`, and `CLAUDE.md` + `START-HERE-FOR-CLAUDE.md`:
the person opens Claude in the unzipped kit and says "follow START-HERE-FOR-CLAUDE.md"; Claude there checks the tools
(asking before it installs anything), builds step by step, fixes Mac-specific errors, verifies, and reports. The Mac zip
has the Windows zip's layout (top folder `SGW-<stamp>/`, `sgw-macos.txt` instead of `sgw-windows.txt`,
`MANIFEST-macos.txt`, `DATA_PARTS.txt`) and is unzipped into the same folder as the data zip (in Terminal: a double
click in the Finder makes a second folder). `Serious Games Week.app` beside `sgw` starts it; every program is signed ad
hoc (no developer account, no notarisation: the player removes the quarantine mark, README step 3). Its sha256 goes into
`SHA256SUMS-mac` beside the release's `SHA256SUMS`. The Mac code paths: `iq_common::platform` (folders under
`~/Library/Application Support/sgw`, SGW_ROOT from `sgw-macos.txt`), `datapack` (the release folder as on Windows).
