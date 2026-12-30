The libraries in SUN/libs. Both were built from their official source for macOS 14 or later (arm64), unchanged.
Each is under its own licence; the licence files are beside this file.

  SDL2 2.32.10  licence Zlib
      source: https://github.com/libsdl-org/SDL (tag release-2.32.10, commit 5d249570393f7a37e037abf22cd6012a4cc56a71)
      files: libSDL2-2.0.0.dylib
  OpenAL Soft 1.25.2  licence LGPL-2.0-or-later
      source: https://github.com/kcat/openal-soft (tag 1.25.2, commit b2c48f7718ef3fcf67921a8b6534c4914e328970)
      files: libopenal.1.dylib

FluidSynth is not included: this version of the flight sim has sound effects but no music.
The build commands are in packaging/macos/BUILD-macos.txt, section 8.
