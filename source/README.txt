Serious Games Week 261224-1421: the source code of this package (mac).

src/*-src.tar.zst   the source we wrote (and the flight sim engine we ported), the committed source of each
                    repository, comments removed except licence notices and BUILD: lines (PO 2026-12-17).
                    THU_katrain-fork holds only our changes to KaTrain, as a patch against its upstream.
                    Unpack them side by side: tar --zstd -xf <file>   (see BUILD.txt)
BUILD.txt           how to build this package: every third-party dependency with its exact version, where
                    to get it and the commands, then every build step in order
MANIFEST.txt        the sha256 and commit of every archive
STRIP_REPORT.txt    what the comment removal did to every file

Licence
-------
Our code is under the Mozilla Public License 2.0 (MPL-2.0): the programs we wrote (the week menu, Poker, Go, Kramnik
Chess, Sim Racing, Ultimate, Bridge, the Replay Lab helpers, the flight sim launcher and the shared libraries) and the
packaging. The licence text is LICENSE beside this file; each of our source files says so in its first lines
(SPDX-License-Identifier: MPL-2.0).

Not under the MPL; each part keeps its own licence (texts and notices in the doc folders of the package):
  The flight sim engine (Combat Flight Sim 1940) is our port of Rowan's Battle of Britain, whose source Empire Interactive
    released under its own licence agreement (LICENSE.md in the flight sim's doc folder: usr/share/sgw/SUN/bob.AppDir/
    usr/share/doc/bob in the AppImage, SUN\doc\bob in the Windows release, bob/LICENSE.md in the source). The original
    files remain under those terms with their Empire notices; only the files new in our port carry the MPL notice.
  Our changes to KaTrain (the Go lessons' program) stay under KaTrain's MIT licence; the lessons are GPL-2 (q5Go) and
    the problems CC BY-NC-SA 4.0 (Go Game Guru), beside them in THU/katrain-fork/katrain/learn.
  Our patches to Fairy-Stockfish and Leela Chess Zero are under those engines' GPL-3; our patches to linuxtrack (MIT)
    and OpenTrack (ISC) under theirs.
  Slint (the user interface toolkit) under the Slint Royalty-free Desktop, Mobile and Web Applications License 2.0
    (LicenseRef-Slint-Royalty-free-2.0.md; the About dialogs show Slint's AboutSlint widget, as it asks).
  The Rust crates the programs use: their licences in THIRD_PARTY_NOTICES.txt (MIT, Apache-2.0, BSD, Zlib, MPL-2.0, ...).
  KataGo (MIT) and its networks; Fairy-Stockfish, lc0 (GPL-3) and the Maia networks (GPL-3); DDS (Apache-2.0); OpenBLAS
    (BSD-3-Clause); Eigen (MPL-2.0); zlib; abseil (Apache-2.0); the Khronos OpenCL headers (Apache-2.0); linuxtrack (MIT);
    OpenTrack (ISC), OpenCV (Apache-2.0), onnxruntime (MIT); Qt 5 (LGPL-3) and the other system libraries of the AppImage;
    SDL2 (zlib), OpenAL Soft (LGPL), FluidSynth and libsndfile (LGPL-2.1) in the Windows flight sim.
  Game data, art and maps keep their own terms: the flight sim's data (Empire Interactive), the period terrain
    (TERRAIN-CREDITS.txt, OpenStreetMap data under ODbL-1.0), the racer's community data, the fonts (their licences).
The GPL, LGPL and MPL components are offered as source in the package's README.txt (written offer).

Written offer for the corresponding source
------------------------------------------
This package contains the components below in binary form. Their licences (GPL, LGPL, MPL) require the
source, or an offer of it, to come with the binaries. The licence texts are in the package's doc folders.
The complete corresponding source of each is the upstream source at the exact version named, from the
place named, together with our changes, which are in src/ (the patches named). For at least three years
from this release, the Serious Games Week team will give a copy of that source to anyone who asks,
at no more than the cost of making the copy. Contact: open an issue on this repository's page (github.com/sim-museum/serious-games-week), or use its Security tab for a private message.

  Fairy-Stockfish
      version commit 9f778da667f6e07dae1e85d3e2ea204fc6dee94d; licence GPL-3.0
      https://github.com/fairy-stockfish/Fairy-Stockfish
      our changes: WED/kramnikChess/engine/kramnik-selfcapture.patch (in src/)
  Leela Chess Zero (lc0)
      version v0.32.1 (commit fd71a2d921b689c5f479d3227c3806c8e272d9c5), submodule libs/lczero-common b326b154221a6eb91977bdccf11d6f89e8547875; licence GPL-3.0 with the lc0 additional permission
      https://github.com/LeelaChessZero/lc0
      our changes: WED/kramnikChess/engine/lc0-kramnik.patch (in src/)
  Maia Chess networks (maia-*.pb.gz)
      version as released in maia-chess (the network files themselves are the shipped form); licence GPL-3.0
      https://github.com/CSSLab/maia-chess
  Eigen (header-only, in KataGo and lc0)
      version 3.4.0; licence MPL-2.0
      https://gitlab.com/libeigen/eigen/-/archive/3.4.0/eigen-3.4.0.tar.bz2
  The flight sim's libraries on macOS (SUN/libs: SDL2, OpenAL Soft, FluidSynth and the libraries they use)
      version as listed in SUN/doc/third-party/README.txt (the Homebrew versions of the Mac that built the release); licence per library: zlib (SDL2), LGPL-2.0-or-later (OpenAL Soft), LGPL-2.1-or-later (FluidSynth, libsndfile, GLib) and others
      each library's source address in SUN/doc/third-party/README.txt
