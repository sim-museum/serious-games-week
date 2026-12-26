# Commands used, where they differ from build_macos.sh

`KIT` = the kit folder, `SRC` = folder with the unpacked third-party source, `LIBS` = a folder for the two libraries. Deployment
target 14.0 everywhere. Rust: `cargo-build.sh` (same settings as the kit). DDS: `build_dds.sh`. KataGo: `build_katago.sh`.
The scripts contain the paths used here (`/Volumes/games-build`); change them.

SDL2:

    cmake -S $SRC/SDL2 -B $LIBS/build-sdl -G Ninja -DCMAKE_BUILD_TYPE=Release -DCMAKE_OSX_DEPLOYMENT_TARGET=14.0 \
      -DCMAKE_INSTALL_PREFIX=$LIBS -DSDL_TEST=OFF -DSDL_LIBSAMPLERATE=OFF
    ninja -C $LIBS/build-sdl install
    install_name_tool -id @executable_path/libs/libSDL2-2.0.0.dylib $LIBS/lib/libSDL2-2.0.0.dylib

OpenAL Soft:

    cmake -S $SRC/openal-soft -B $LIBS/build-al -G Ninja -DCMAKE_BUILD_TYPE=Release -DCMAKE_OSX_DEPLOYMENT_TARGET=14.0 \
      -DCMAKE_INSTALL_PREFIX=$LIBS -DALSOFT_ENABLE_MODULES=OFF -DALSOFT_UTILS=OFF -DALSOFT_EXAMPLES=OFF \
      -DALSOFT_BACKEND_PORTAUDIO=OFF -DALSOFT_UPDATE_BUILD_VERSION=OFF -DHAVE_WFUNCTION_EFFECTS=OFF
    ninja -C $LIBS/build-al install
    install_name_tool -id @executable_path/libs/libopenal.1.dylib $LIBS/lib/libopenal.1.dylib

No-music stand-in (in `flight-sim-no-music/`):

    cc -c -O2 -mmacosx-version-min=14.0 no_music.c -o $LIBS/no_music.o
    ar rcs $LIBS/lib/libfluidsynth.a $LIBS/no_music.o && cp fluidsynth.h $LIBS/include/

Flight sim (after `mac-fixes.patch`):

    cmake -S $KIT/build/src/sgw/bob -B $KIT/build/bob-build -G Ninja -DCMAKE_BUILD_TYPE=RelWithDebInfo \
      -DCMAKE_OSX_ARCHITECTURES=arm64 -DCMAKE_OSX_DEPLOYMENT_TARGET=14.0 -DBOB_BREW_PREFIX=$LIBS -DBOB_OPENAL_PREFIX=$LIBS \
      -DCMAKE_EXE_LINKER_FLAGS=-L$LIBS/lib
    ninja -C $KIT/build/bob-build bob replaylab_live replaylab_facts

lc0 (after `lc0-kramnik.patch`; lczero-common in `libs/`, Abseil in `subprojects/`):

    MACOSX_DEPLOYMENT_TARGET=14.0 meson setup build/mac-cpu --wrap-mode=nodownload --buildtype release \
      -Dcpp_args="-DLC0_KRAMNIK -I/opt/homebrew/opt/eigen/include/eigen3" -Dblas=true -Daccelerate=true -Dopencl=false \
      -Dgtest=false -Dnative_arch=false -Dcudnn=false -Dplain_cuda=false -Ddx=false -Donednn=false -Ddnnl=false \
      -Donnx=false -Dmetal=disabled
    ninja -C build/mac-cpu lc0

Paths inside the programs were hidden with `-ffile-prefix-map` (C, C++) and `--remap-path-prefix` (Rust).
