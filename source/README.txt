Serious Games Week: the source code of the programs, as needed to build them on Linux, Windows and macOS.

sgw/                 the source we wrote, and the flight sim engine we ported; comments removed except licence notices
                     and BUILD: lines. Only what the builds need is here: build files, source, assets, licences.
BUILD-linux.txt      how to build the Linux AppImage: every third-party dependency with its exact version, where to get
                     it and the commands, then every build step in order
BUILD-windows.txt    the same for the Windows version (cross-built on Linux)
BUILD-macos.txt      the same for the Mac version

Licence
-------
Our code is under the Mozilla Public License 2.0 (MPL-2.0): the programs we wrote (the week menu, Poker, Go, Kramnik
Chess, Sim Racing, Ultimate, Bridge, the Replay Lab helpers, the flight sim launcher and the shared libraries) and the
packaging. The licence text is LICENSE at the top of this repository; each of our source files says so in its first lines
(SPDX-License-Identifier: MPL-2.0).

Not under the MPL; each part keeps its own licence (texts and notices in the doc folders of the package):
  The flight sim engine (Combat Flight Sim 1940) is our port of Rowan's Battle of Britain, whose source Empire Interactive
    released under its own licence agreement (LICENSE.md in the flight sim's doc folder: usr/share/sgw/SUN/bob.AppDir/
    usr/share/doc/bob in the AppImage, SUN\doc\bob in the Windows release, bob/LICENSE.md in the source). The original
    files remain under those terms with their Empire notices; only the files new in our port carry the MPL notice.
  The parts of the Go program made from KaTrain stay under KaTrain's MIT licence (rust/crates/games/go/LICENSE-KaTrain);
    the lessons are GPL-2 (q5Go) and
    the problems CC BY-NC-SA 4.0 (Go Game Guru), beside them in the packages' THU/katrain-fork/katrain/learn.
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
The release packages contain the components below in binary form. Their licences (GPL, LGPL, MPL) require the
source, or an offer of it, to come with the binaries. The licence texts are in the package's doc folders.
The complete corresponding source of each is the upstream source at the exact version named, from the
place named, together with our changes, which are in sgw/ (the patches named). For at least three years
from the release, the Serious Games Week team will give a copy of that source to anyone who asks,
at no more than the cost of making the copy. Each package's
own README.txt lists the libraries of exactly that package. Contact: open an issue on this
repository's page, or use its Security tab for a private message.

  Fairy-Stockfish
      version commit 9f778da667f6e07dae1e85d3e2ea204fc6dee94d; licence GPL-3.0
      https://github.com/fairy-stockfish/Fairy-Stockfish
      our changes: WED/kramnikChess/engine/kramnik-selfcapture.patch (in sgw/)
  Leela Chess Zero (lc0)
      version v0.32.1 (commit fd71a2d921b689c5f479d3227c3806c8e272d9c5), submodule libs/lczero-common b326b154221a6eb91977bdccf11d6f89e8547875; licence GPL-3.0 with the lc0 additional permission
      https://github.com/LeelaChessZero/lc0
      our changes: WED/kramnikChess/engine/lc0-kramnik.patch (in sgw/)
  Maia Chess networks (maia-*.pb.gz)
      version as released in maia-chess (the network files themselves are the shipped form); licence GPL-3.0
      https://github.com/CSSLab/maia-chess
  Eigen (header-only, in KataGo and lc0)
      version 3.4.0; licence MPL-2.0
      https://gitlab.com/libeigen/eigen/-/archive/3.4.0/eigen-3.4.0.tar.bz2
  OpenAL Soft (the flight sim's libopenal.so.1)
      version 1.25.2; licence LGPL-2.0-or-later
      https://github.com/kcat/openal-soft/archive/refs/tags/1.25.2.tar.gz
  Ubuntu 22.04 package libboost-thread1.74.0 (libboost_thread.so.1.74.0)
      version 1.74.0-14ubuntu3; licence see its copyright file
      apt-get source boost1.74=1.74.0-14ubuntu3 ; https://launchpad.net/ubuntu/+source/boost1.74/1.74.0-14ubuntu3
  Ubuntu 22.04 package libbz2-1.0 (libbz2.so.1.0)
      version 1.0.8-5ubuntu0.1; licence GPL-2
      apt-get source bzip2=1.0.8-5ubuntu0.1 ; https://launchpad.net/ubuntu/+source/bzip2/1.0.8-5ubuntu0.1
  Ubuntu 22.04 package libcap2 (libcap.so.2)
      version 1:2.44-1ubuntu0.22.04.1; licence GPL-2
      apt-get source libcap2=1:2.44-1ubuntu0.22.04.1 ; https://launchpad.net/ubuntu/+source/libcap2/1:2.44-1ubuntu0.22.04.1
  Ubuntu 22.04 package libdbus-1-3 (libdbus-1.so.3)
      version 1.12.20-2ubuntu4.3; licence GPL-2
      apt-get source dbus=1.12.20-2ubuntu4.3 ; https://launchpad.net/ubuntu/+source/dbus/1.12.20-2ubuntu4.3
  Ubuntu 22.04 package libevdev2 (libevdev.so.2)
      version 1.12.1+dfsg-1; licence GPL-2
      apt-get source libevdev=1.12.1+dfsg-1 ; https://launchpad.net/ubuntu/+source/libevdev/1.12.1+dfsg-1
  Ubuntu 22.04 package libffi8 (libffi.so.8)
      version 3.4.2-4; licence see its copyright file
      apt-get source libffi=3.4.2-4 ; https://launchpad.net/ubuntu/+source/libffi/3.4.2-4
  Ubuntu 22.04 package libflac8 (libFLAC.so.8)
      version 1.3.3-2ubuntu0.2; licence GPL-2, LGPL-2, LGPL-2.1
      apt-get source flac=1.3.3-2ubuntu0.2 ; https://launchpad.net/ubuntu/+source/flac/1.3.3-2ubuntu0.2
  Ubuntu 22.04 package libfluidsynth3 (libfluidsynth.so.3)
      version 2.2.5-1; licence LGPL-2, LGPL-2.1
      apt-get source fluidsynth=2.2.5-1 ; https://launchpad.net/ubuntu/+source/fluidsynth/2.2.5-1
  Ubuntu 22.04 package libfreetype6 (libfreetype.so.6)
      version 2.11.1+dfsg-1ubuntu0.4; licence GPL-2, GPL-3
      apt-get source freetype=2.11.1+dfsg-1ubuntu0.4 ; https://launchpad.net/ubuntu/+source/freetype/2.11.1+dfsg-1ubuntu0.4
  Ubuntu 22.04 package libgcrypt20 (libgcrypt.so.20)
      version 1.9.4-3ubuntu3; licence GPL-2
      apt-get source libgcrypt20=1.9.4-3ubuntu3 ; https://launchpad.net/ubuntu/+source/libgcrypt20/1.9.4-3ubuntu3
  Ubuntu 22.04 package libgfortran5 (libgfortran.so.5)
      version 12.3.0-1ubuntu1~22.04.5; licence GPL-2, GPL-3, LGPL-2.1
      apt-get source gcc-12=12.3.0-1ubuntu1~22.04.5 ; https://launchpad.net/ubuntu/+source/gcc-12/12.3.0-1ubuntu1~22.04.5
  Ubuntu 22.04 package libglib2.0-0 (libglib-2.0.so.0, libgmodule-2.0.so.0, libgobject-2.0.so.0)
      version 2.72.4-0ubuntu2.11; licence GPL-2
      apt-get source glib2.0=2.72.4-0ubuntu2.11 ; https://launchpad.net/ubuntu/+source/glib2.0/2.72.4-0ubuntu2.11
  Ubuntu 22.04 package libgomp1 (libgomp.so.1)
      version 12.3.0-1ubuntu1~22.04.5; licence GPL-2, GPL-3, LGPL-2.1
      apt-get source gcc-12=12.3.0-1ubuntu1~22.04.5 ; https://launchpad.net/ubuntu/+source/gcc-12/12.3.0-1ubuntu1~22.04.5
  Ubuntu 22.04 package libgpg-error0 (libgpg-error.so.0)
      version 1.43-3; licence GPL-3, LGPL-2.1
      apt-get source libgpg-error=1.43-3 ; https://launchpad.net/ubuntu/+source/libgpg-error/1.43-3
  Ubuntu 22.04 package libgraphite2-3 (libgraphite2.so.3)
      version 1.3.14-1ubuntu0.1; licence GPL-1, GPL-2, LGPL-2.1, MPL-1.1
      apt-get source graphite2=1.3.14-1ubuntu0.1 ; https://launchpad.net/ubuntu/+source/graphite2/1.3.14-1ubuntu0.1
  Ubuntu 22.04 package libgssapi-krb5-2 (libgssapi_krb5.so.2)
      version 1.19.2-2ubuntu0.4; licence GPL-2
      apt-get source krb5=1.19.2-2ubuntu0.4 ; https://launchpad.net/ubuntu/+source/krb5/1.19.2-2ubuntu0.4
  Ubuntu 22.04 package libicu70 (libicudata.so.70, libicui18n.so.70, libicuuc.so.70)
      version 70.1-2ubuntu1.2; licence GPL-3
      apt-get source icu=70.1-2ubuntu1.2 ; https://launchpad.net/ubuntu/+source/icu/70.1-2ubuntu1.2
  Ubuntu 22.04 package libinstpatch-1.0-2 (libinstpatch-1.0.so.2)
      version 1.1.6-1; licence LGPL-2.1
      apt-get source libinstpatch=1.1.6-1 ; https://launchpad.net/ubuntu/+source/libinstpatch/1.1.6-1
  Ubuntu 22.04 package libjack0 (libjack.so.0)
      version 1:0.125.0-3build2; licence GPL-2, LGPL-2.1
      apt-get source jack-audio-connection-kit=1:0.125.0-3build2 ; https://launchpad.net/ubuntu/+source/jack-audio-connection-kit/1:0.125.0-3build2
  Ubuntu 22.04 package libjpeg-turbo8 (libjpeg.so.8)
      version 2.1.2-0ubuntu1; licence LGPL-2.1
      apt-get source libjpeg-turbo=2.1.2-0ubuntu1 ; https://launchpad.net/ubuntu/+source/libjpeg-turbo/2.1.2-0ubuntu1
  Ubuntu 22.04 package libk5crypto3 (libk5crypto.so.3)
      version 1.19.2-2ubuntu0.4; licence GPL-2
      apt-get source krb5=1.19.2-2ubuntu0.4 ; https://launchpad.net/ubuntu/+source/krb5/1.19.2-2ubuntu0.4
  Ubuntu 22.04 package libkeyutils1 (libkeyutils.so.1)
      version 1.6.1-2ubuntu3; licence GPL-2, LGPL-2
      apt-get source keyutils=1.6.1-2ubuntu3 ; https://launchpad.net/ubuntu/+source/keyutils/1.6.1-2ubuntu3
  Ubuntu 22.04 package libkrb5-3 (libkrb5.so.3)
      version 1.19.2-2ubuntu0.4; licence GPL-2
      apt-get source krb5=1.19.2-2ubuntu0.4 ; https://launchpad.net/ubuntu/+source/krb5/1.19.2-2ubuntu0.4
  Ubuntu 22.04 package libkrb5support0 (libkrb5support.so.0)
      version 1.19.2-2ubuntu0.4; licence GPL-2
      apt-get source krb5=1.19.2-2ubuntu0.4 ; https://launchpad.net/ubuntu/+source/krb5/1.19.2-2ubuntu0.4
  Ubuntu 22.04 package liblz4-1 (liblz4.so.1)
      version 1.9.3-2build2; licence GPL-2
      apt-get source lz4=1.9.3-2build2 ; https://launchpad.net/ubuntu/+source/lz4/1.9.3-2build2
  Ubuntu 22.04 package liblzma5 (liblzma.so.5)
      version 5.2.5-2ubuntu1.2; licence GPL-2, GPL-3, LGPL-2, LGPL-2.1
      apt-get source xz-utils=5.2.5-2ubuntu1.2 ; https://launchpad.net/ubuntu/+source/xz-utils/5.2.5-2ubuntu1.2
  Ubuntu 22.04 package libpng16-16 (libpng16.so.16)
      version 1.6.37-3ubuntu0.7; licence GPL-2
      apt-get source libpng1.6=1.6.37-3ubuntu0.7 ; https://launchpad.net/ubuntu/+source/libpng1.6/1.6.37-3ubuntu0.7
  Ubuntu 22.04 package libprocps8 (libprocps.so.8)
      version 2:3.3.17-6ubuntu2.1; licence GPL-2, LGPL-2, LGPL-2.1
      apt-get source procps=2:3.3.17-6ubuntu2.1 ; https://launchpad.net/ubuntu/+source/procps/2:3.3.17-6ubuntu2.1
  Ubuntu 22.04 package libqt5core5a (libQt5Core.so.5)
      version 5.15.3+dfsg-2ubuntu0.2; licence GPL-2, GPL-3, LGPL-2.1, LGPL-3, MPL-2
      apt-get source qtbase-opensource-src=5.15.3+dfsg-2ubuntu0.2 ; https://launchpad.net/ubuntu/+source/qtbase-opensource-src/5.15.3+dfsg-2ubuntu0.2
  Ubuntu 22.04 package libqt5dbus5 (libQt5DBus.so.5)
      version 5.15.3+dfsg-2ubuntu0.2; licence GPL-2, GPL-3, LGPL-2.1, LGPL-3, MPL-2
      apt-get source qtbase-opensource-src=5.15.3+dfsg-2ubuntu0.2 ; https://launchpad.net/ubuntu/+source/qtbase-opensource-src/5.15.3+dfsg-2ubuntu0.2
  Ubuntu 22.04 package libqt5gui5 (libQt5Gui.so.5, libQt5XcbQpa.so.5)
      version 5.15.3+dfsg-2ubuntu0.2; licence GPL-2, GPL-3, LGPL-2.1, LGPL-3, MPL-2
      apt-get source qtbase-opensource-src=5.15.3+dfsg-2ubuntu0.2 ; https://launchpad.net/ubuntu/+source/qtbase-opensource-src/5.15.3+dfsg-2ubuntu0.2
  Ubuntu 22.04 package libqt5network5 (libQt5Network.so.5)
      version 5.15.3+dfsg-2ubuntu0.2; licence GPL-2, GPL-3, LGPL-2.1, LGPL-3, MPL-2
      apt-get source qtbase-opensource-src=5.15.3+dfsg-2ubuntu0.2 ; https://launchpad.net/ubuntu/+source/qtbase-opensource-src/5.15.3+dfsg-2ubuntu0.2
  Ubuntu 22.04 package libqt5svg5 (libQt5Svg.so.5)
      version 5.15.3-1; licence GPL-2, GPL-3, LGPL-3
      apt-get source qtsvg-opensource-src=5.15.3-1 ; https://launchpad.net/ubuntu/+source/qtsvg-opensource-src/5.15.3-1
  Ubuntu 22.04 package libqt5waylandclient5 (libQt5WaylandClient.so.5)
      version 5.15.3-1; licence GPL-2, GPL-3, LGPL-3
      apt-get source qtwayland-opensource-src=5.15.3-1 ; https://launchpad.net/ubuntu/+source/qtwayland-opensource-src/5.15.3-1
  Ubuntu 22.04 package libqt5widgets5 (libQt5Widgets.so.5)
      version 5.15.3+dfsg-2ubuntu0.2; licence GPL-2, GPL-3, LGPL-2.1, LGPL-3, MPL-2
      apt-get source qtbase-opensource-src=5.15.3+dfsg-2ubuntu0.2 ; https://launchpad.net/ubuntu/+source/qtbase-opensource-src/5.15.3+dfsg-2ubuntu0.2
  Ubuntu 22.04 package libquadmath0 (libquadmath.so.0)
      version 12.3.0-1ubuntu1~22.04.5; licence GPL-2, GPL-3, LGPL-2.1
      apt-get source gcc-12=12.3.0-1ubuntu1~22.04.5 ; https://launchpad.net/ubuntu/+source/gcc-12/12.3.0-1ubuntu1~22.04.5
  Ubuntu 22.04 package libreadline8 (libreadline.so.8)
      version 8.1.2-1; licence GPL-3
      apt-get source readline=8.1.2-1 ; https://launchpad.net/ubuntu/+source/readline/8.1.2-1
  Ubuntu 22.04 package libsndfile1 (libsndfile.so.1)
      version 1.0.31-2ubuntu0.4; licence GPL-2, LGPL-2, LGPL-2.1
      apt-get source libsndfile=1.0.31-2ubuntu0.4 ; https://launchpad.net/ubuntu/+source/libsndfile/1.0.31-2ubuntu0.4
  Ubuntu 22.04 package libssl3 (libcrypto.so.3)
      version 3.0.2-0ubuntu1.31; licence GPL-1
      apt-get source openssl=3.0.2-0ubuntu1.31 ; https://launchpad.net/ubuntu/+source/openssl/3.0.2-0ubuntu1.31
  Ubuntu 22.04 package libsystemd0 (libsystemd.so.0)
      version 249.11-0ubuntu3.23; licence GPL-2, LGPL-2.1
      apt-get source systemd=249.11-0ubuntu3.23 ; https://launchpad.net/ubuntu/+source/systemd/249.11-0ubuntu3.23
  Ubuntu 22.04 package libusb-1.0-0 (libusb-1.0.so.0)
      version 2:1.0.25-1ubuntu2; licence GPL-2, LGPL-2.1
      apt-get source libusb-1.0=2:1.0.25-1ubuntu2 ; https://launchpad.net/ubuntu/+source/libusb-1.0/2:1.0.25-1ubuntu2
  Ubuntu 22.04 package libuuid1 (libuuid.so.1)
      version 2.37.2-4ubuntu3.6; licence GPL-2, GPL-3, LGPL-2, LGPL-2.1, LGPL-3
      apt-get source util-linux=2.37.2-4ubuntu3.6 ; https://launchpad.net/ubuntu/+source/util-linux/2.37.2-4ubuntu3.6
  Ubuntu 22.04 package libxcb-icccm4 (libxcb-icccm.so.4)
      version 0.4.1-1.1build2; licence GPL-2
      apt-get source xcb-util-wm=0.4.1-1.1build2 ; https://launchpad.net/ubuntu/+source/xcb-util-wm/0.4.1-1.1build2
  Ubuntu 22.04 package libxcb-image0 (libxcb-image.so.0)
      version 0.4.0-2; licence GPL-2
      apt-get source xcb-util-image=0.4.0-2 ; https://launchpad.net/ubuntu/+source/xcb-util-image/0.4.0-2
  Ubuntu 22.04 package libxcb-keysyms1 (libxcb-keysyms.so.1)
      version 0.4.0-1build3; licence GPL-2
      apt-get source xcb-util-keysyms=0.4.0-1build3 ; https://launchpad.net/ubuntu/+source/xcb-util-keysyms/0.4.0-1build3
  Ubuntu 22.04 package libxcb-render-util0 (libxcb-render-util.so.0)
      version 0.3.9-1build3; licence GPL-2
      apt-get source xcb-util-renderutil=0.3.9-1build3 ; https://launchpad.net/ubuntu/+source/xcb-util-renderutil/0.3.9-1build3
  Ubuntu 22.04 package libxcb-util1 (libxcb-util.so.1)
      version 0.4.0-1build2; licence GPL-2
      apt-get source xcb-util=0.4.0-1build2 ; https://launchpad.net/ubuntu/+source/xcb-util/0.4.0-1build2
  Ubuntu 22.04 package libzip4 (libzip.so.4)
      version 1.7.3-1ubuntu2; licence GPL-3
      apt-get source libzip=1.7.3-1ubuntu2 ; https://launchpad.net/ubuntu/+source/libzip/1.7.3-1ubuntu2
  Ubuntu 22.04 package libzstd1 (libzstd.so.1)
      version 1.4.8+dfsg-3build1; licence GPL-2
      apt-get source libzstd=1.4.8+dfsg-3build1 ; https://launchpad.net/ubuntu/+source/libzstd/1.4.8+dfsg-3build1
  OpenAL Soft (SUN\OpenAL32.dll)
      version 1.24.3; licence LGPL-2.0-or-later
      https://github.com/kcat/openal-soft/archive/refs/tags/1.24.3.tar.gz (also in SUN\doc\third-party\source)
  FluidSynth (SUN\libfluidsynth-3.dll)
      version 2.6.4; licence LGPL-2.1-or-later
      https://github.com/FluidSynth/fluidsynth/archive/refs/tags/v2.6.4.tar.gz (also in SUN\doc\third-party\source)
  libsndfile (SUN\sndfile.dll)
      version 1.2.2; licence LGPL-2.1-or-later
      https://github.com/libsndfile/libsndfile/releases/download/1.2.2/libsndfile-1.2.2.tar.xz (also in SUN\doc\third-party\source)
  The flight sim's libraries on macOS (SUN/libs: SDL2, OpenAL Soft, FluidSynth and the libraries they use)
      version as listed in SUN/doc/third-party/README.txt (the Homebrew versions of the Mac that built the release); licence per library: zlib (SDL2), LGPL-2.0-or-later (OpenAL Soft), LGPL-2.1-or-later (FluidSynth, libsndfile, GLib) and others
      each library's source address in SUN/doc/third-party/README.txt
