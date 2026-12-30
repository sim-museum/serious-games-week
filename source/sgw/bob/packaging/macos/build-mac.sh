#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
SOURCE=""
REF="@BOB_REF@"
case "$REF" in @*) REF="linux-port" ;; esac
APP_DIR="$HOME/Applications"
JOBS="$(sysctl -n hw.perflevel0.physicalcpu 2>/dev/null || sysctl -n hw.ncpu)"
SKIP_DEPS=0
MIN_MACOS="14.0"
IMAGE="$HOME/BoBBuild.sparseimage"
VOL="$HOME/BoBBuild"
APPNAME="Battle of Britain"

while [ $# -gt 0 ]; do
    case "$1" in
        --source)    SOURCE="$2"; shift 2 ;;
        --ref)       REF="$2"; shift 2 ;;
        --app-dir)   APP_DIR="$2"; shift 2 ;;
        --jobs)      JOBS="$2"; shift 2 ;;
        --skip-deps) SKIP_DEPS=1; shift ;;
        -h|--help)   sed -n '2,20p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
        *) echo "unknown argument: $1" >&2; exit 2 ;;
    esac
done

step() { printf '\n==> %s\n' "$*"; }
die()  { echo "ERROR: $*" >&2; exit 1; }

step "Checking the machine"
[ "$(uname -s)" = Darwin ] || die "this script runs on macOS"
[ "$(uname -m)" = arm64 ] || die "expected an Apple Silicon Mac (uname -m = $(uname -m)). Under Rosetta? Run from a native arm64 Terminal."
[ "$(sysctl -n sysctl.proc_translated 2>/dev/null || echo 0)" = 0 ] || die "this shell runs under Rosetta; open a native Terminal"
sw_vers
xcode-select -p >/dev/null 2>&1 || die "Xcode command line tools missing: run  xcode-select --install  and re-run"
BREW=/opt/homebrew/bin/brew
[ -x "$BREW" ] || die "Homebrew not found at /opt/homebrew. Install it from https://brew.sh and re-run."
eval "$("$BREW" shellenv)"
BREW_PREFIX="$("$BREW" --prefix)"

if [ "$SKIP_DEPS" = 0 ]; then
    step "Installing build dependencies with Homebrew"
    "$BREW" install cmake ninja sdl2 openal-soft fluid-synth dylibbundler
fi
for p in sdl2 openal-soft fluid-synth; do
    "$BREW" list --versions "$p" >/dev/null || die "Homebrew package $p is not installed"
done
OPENAL_PREFIX="$("$BREW" --prefix openal-soft)"

step "Preparing the case-sensitive build volume"
if [ ! -f "$IMAGE" ]; then
    hdiutil create -size 20g -type SPARSE -fs "Case-sensitive APFS" -volname BoBBuild "$IMAGE"
fi
if ! mount | grep -q " on $VOL "; then
    mkdir -p "$VOL"
    hdiutil attach -nobrowse -mountpoint "$VOL" "$IMAGE" >/dev/null
fi
rm -f "$VOL/.cs_probe" "$VOL/.CS_PROBE"
touch "$VOL/.cs_probe"
[ ! -e "$VOL/.CS_PROBE" ] || die "$VOL is not case-sensitive"
rm -f "$VOL/.cs_probe"

if [ -z "$SOURCE" ]; then
    SOURCE="$(git -C "$SCRIPT_DIR" rev-parse --show-toplevel 2>/dev/null || true)"
    [ -n "$SOURCE" ] || die "not inside a git checkout: pass --source <bundle|dir|url>"
fi
SRC="$VOL/bob"
if [ -d "$SRC/.git" ]; then
    git -C "$SRC" fetch --force "$SOURCE" "+$REF:refs/remotes/src/$REF"
    git -C "$SRC" checkout --force -B "$REF" "refs/remotes/src/$REF"
else
    git clone --branch "$REF" "$SOURCE" "$SRC"
fi
git -C "$SRC" log --oneline -1
[ -z "$(git -C "$SRC" status --porcelain --untracked-files=no)" ] || die "checkout is not clean -- case collision?"

step "Building bob (arm64)"
BUILD="$VOL/build-macos-arm64"
cmake -S "$SRC" -B "$BUILD" -G Ninja \
    -DCMAKE_BUILD_TYPE=RelWithDebInfo \
    -DCMAKE_C_COMPILER=/usr/bin/clang -DCMAKE_CXX_COMPILER=/usr/bin/clang++ \
    -DCMAKE_OSX_ARCHITECTURES=arm64 \
    -DCMAKE_OSX_DEPLOYMENT_TARGET="$MIN_MACOS" \
    -DBOB_BREW_PREFIX="$BREW_PREFIX" \
    -DBOB_OPENAL_PREFIX="$OPENAL_PREFIX"
set +e
ninja -C "$BUILD" -j "$JOBS" bob > "$VOL/build.log" 2>&1
rc=$?
set -e
grep -E 'error:|FAILED|duplicate symbol|Undefined symbols' "$VOL/build.log" | head -40 || true
tail -n 3 "$VOL/build.log"
[ "$rc" = 0 ] || die "build failed (ninja rc=$rc) -- full log: $VOL/build.log"
ENGINE="$BUILD/bob"
[ -x "$ENGINE" ] || die "no engine at $ENGINE"
file "$ENGINE" | grep -q arm64 || die "engine is not arm64: $(file "$ENGINE")"

step "Assembling $APPNAME.app"
GITREV="$(git -C "$SRC" rev-parse --short HEAD)"
STAGE="$VOL/stage"
APP="$STAGE/$APPNAME.app"
rm -rf "$STAGE"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Frameworks" "$APP/Contents/Resources"
cp "$ENGINE" "$APP/Contents/MacOS/bob"
cp "$SRC/packaging/macos/BoB-launcher.sh" "$APP/Contents/MacOS/BattleOfBritain"
chmod +x "$APP/Contents/MacOS/BattleOfBritain" "$APP/Contents/MacOS/bob"
sed -e "s/@BOB_BUILD@/$GITREV/" -e "s/@BOB_MIN_MACOS@/$MIN_MACOS/" \
    "$SRC/packaging/macos/Info.plist.in" > "$APP/Contents/Info.plist"
plutil -lint "$APP/Contents/Info.plist"
cp "$SRC/LICENSE.md" "$APP/Contents/Resources/" 2>/dev/null || true
( cd "$SRC" && find SRC -maxdepth 3 \( -iname '*.rc' -o -iname 'RESOURCE.H' -o -iname 'F_GRAFIX.G' \) ) | while read -r f; do
    mkdir -p "$APP/Contents/Resources/rc/$(dirname "$f")"; cp "$SRC/$f" "$APP/Contents/Resources/rc/$f"
done
echo "$GITREV" > "$APP/Contents/Resources/build-id"

dylibbundler -od -b -cd -x "$APP/Contents/MacOS/bob" \
    -d "$APP/Contents/Frameworks/" -p "@executable_path/../Frameworks/" \
    -s "$BREW_PREFIX/lib" -s "$OPENAL_PREFIX/lib"

step "Ad-hoc signing"
find "$APP/Contents/Frameworks" -name '*.dylib' -exec codesign --force --sign - --timestamp=none {} \;
codesign --force --sign - --timestamp=none "$APP/Contents/MacOS/bob"
codesign --force --deep --sign - --timestamp=none "$APP"
codesign --verify --deep --strict --verbose=2 "$APP"

step "Checking the bundle is self-contained"
BAD=0
for f in "$APP/Contents/MacOS/bob" "$APP"/Contents/Frameworks/*.dylib; do
    while read -r lib; do
        case "$lib" in
            @executable_path/*|@loader_path/*|@rpath/*|/usr/lib/*|/System/Library/*) ;;
            *) echo "  external dependency: $f -> $lib"; BAD=1 ;;
        esac
    done < <(otool -L "$f" | tail -n +2 | awk '{print $1}')
done
[ "$BAD" = 0 ] || die "the bundle links libraries outside itself (see above)"
otool -L "$APP/Contents/MacOS/bob" | grep -E 'OpenGL|SDL2|openal|fluidsynth' || true

mkdir -p "$APP_DIR"
rm -rf "$APP_DIR/$APPNAME.app"
ditto "$APP" "$APP_DIR/$APPNAME.app"
step "Done: $APP_DIR/$APPNAME.app (git $GITREV)"
cat <<EOF

Next:
  1. Put your Battle of Britain data at
       ~/Library/Application Support/Battle of Britain/drive_c
     (the Wine drive_c, holding "Program Files/Rowan Software/Battle Of Britain"), or start the
     app and pick the folder when asked (that drive_c, or the game folder itself).
  2. Open the app:  open "$APP_DIR/$APPNAME.app"
     Built on this Mac, it carries no quarantine flag. Copied to another Mac: see
     packaging/README.md ("First run and Gatekeeper").
  3. The log is ~/Library/Logs/Battle of Britain/bob.log -- send it back with any problem,
     together with $VOL/build.log if the build failed.
  You can detach the build volume now:  hdiutil detach "$VOL"
EOF
