What was changed to build this release on a Mac, December 25, 2026.

mac-fixes.patch         every source change: the flight sim, and the window size of Bridge and Poker. Unpack the archives of
                        source/src into one folder named sgw, then, in the folder above it: patch -p1 < mac-fixes.patch
packaging-mac.patch     the changes to the kit's build_macos.sh and verify_macos.sh
flight-sim-no-music/    the small stand-in used instead of FluidSynth
CHANGES-ON-MAC.md       what each change does and why
BUILD-COMMANDS.md       the commands that differ from the kit's

Versions that differ from source/README.txt: KataGo and lc0 were built with Eigen 5.0.1 (MPL-2.0, gitlab.com/libeigen/eigen); lc0 with
Abseil 20240722.0 (Apache-2.0, github.com/abseil/abseil-cpp); the flight sim's libraries are listed in SUN/doc/third-party/README.txt.
