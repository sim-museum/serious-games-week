# Head-tracking bundle: versions and sources

| Component | Version | Source |
|---|---|---|
| OpenTrack | 2024.1.1 (tag `opentrack-2024.1.1`, commit 225c98bab109872e5cd0687a1564c1531744c3cb) | `git clone --depth 1 --branch opentrack-2024.1.1 https://github.com/opentrack/opentrack.git` |
| OpenCV | 4.12.0 | https://github.com/opencv/opencv/archive/refs/tags/4.12.0.tar.gz (sha256 44c106d5bb47efec04e531fd93008b3fcd1d27138985c5baf4eafac0e1ec9e9d) |
| onnxruntime | 1.23.2, official linux-x64 release (headers + library) | https://github.com/microsoft/onnxruntime/releases/download/v1.23.2/onnxruntime-linux-x64-1.23.2.tgz (sha256 1fa4dcaef22f6f7d5cd81b28c2800414350c10116f5fdd46a2160082551c5f9b) |
| Qt | 5.15.18, Ubuntu 26.04 packages (qtbase 5.15.18+dfsg-1ubuntu1, qtwayland/qtsvg 5.15.18-1), linked dynamically | copied from the build system; list in `bundle/LICENSES/system-libs/PACKAGES.txt` |
| Face models | as shipped in OpenTrack 2024.1.1 `tracker-neuralnet/models/` | SHA-256 in `bundle/LICENSES/face-models/NOTICE.txt` |
| Other runtime libs | Ubuntu 26.04 packages (glib, ICU 78, xcb extensions, fontconfig, freetype, harfbuzz, krb5, libgomp, ...) | same `PACKAGES.txt` |

## Build settings

- Toolchain: GCC 15.2.0, CMake 4.2.3, Ninja; Ubuntu 26.04 LTS (glibc 2.43).
- OpenTrack flags: `-O3 -march=x86-64-v2 -mtune=generic -DNDEBUG -ffile-prefix-map=<top>=sgw-opentrack`
  (upstream forces `-march=native`; overridden with `-D__otr_compile_flags_set=TRUE`, otherwise the binaries
  would need the build PC's processor).
- OpenCV: modules core, imgproc, imgcodecs, videoio (V4L2 only, no FFmpeg/GStreamer), calib3d, features2d,
  flann, highgui (no GUI backend), video. Built-in libjpeg-turbo, libpng, zlib. No IPP, OpenCL, TBB, OpenMP.
  CPU baseline SSE3 with runtime dispatch. Prefix `/sgw-opencv` (installed with DESTDIR).
- OpenTrack modules built: trackers neuralnet, pt, test, udp, freepie-udp, fusion, linux-joystick, s2bot,
  easy; protocols udp, fgfs; filters accela, accela-hamilton, ewma, hamilton, nm; video-opencv.
  Not built (no SDK / not wanted): Wine, X-Plane, all SDK trackers.

## Patches (`sgw-opentrack.patch`, also in `bundle/LICENSES/opentrack-2024.1.1/`)

1. `compat/process-list.hpp`, `gui/CMakeLists.txt`: list running programs by reading `/proc` when neither
   libproc2 nor libprocps headers exist (needed by the "start profile when a program runs" detector).
2. `cmake/opentrack-hier.cmake`, `cmake/opentrack-platform.cmake`: RUNPATH
   `$ORIGIN:$ORIGIN/../lib:$ORIGIN/../libexec/opentrack:$ORIGIN/../../lib`, no absolute link paths.
3. `qxt-mini/qxtglobalshortcut_x11.cpp`: X11 global hotkeys disabled (needed Qt private headers). Upstream is in the same state under Wayland.
4. `opentrack/main-window.cpp`: `OPENTRACK_START_HIDDEN=1` keeps the main window hidden even when there is no
   system tray.

OpenCV patch: `modules/core/CMakeLists.txt` sets `OPENCV_BUILD_DIR` to `/nonexistent-opencv-build`
(the build directory path was compiled into the library; only used for finding sample data).
At bundle time the build-information text in `libopencv_core` has the `-ffile-prefix-map=...` flag blanked
with spaces (same length).

## Rebuild

    packaging/opentrack/make-bundle.sh     # re-assembles out/opentrack/bundle/ from build/ot-install + build/opencv-dest (OPENTRACK_TOP)
