#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -euo pipefail
SGW="$(cd "$(dirname "$(readlink -f "$0")")/.." && pwd)"
OUT="${OUT:-$SGW/out}"
APP="$OUT/sgw.AppDir"
S="$APP/usr/share/sgw"
PYSRC="${SGW_PYSRC:-$HOME/.local/share/uv/python/cpython-3.12.15-linux-x86_64-gnu}"
say() { printf '\n>> %s  (%s)\n' "$*" "$(date +%T)"; }
SGW_RELEASE="${SGW_RELEASE:-$(date +%y%m%d-%H%M)}"
[[ "$SGW_RELEASE" =~ ^[0-9]{6}-[0-9]{4}$ ]] || { echo "SGW_RELEASE must be YYMMDD-HHMM (got $SGW_RELEASE)" >&2; exit 2; }
export SGW_RELEASE
BOB_REPO_DIR="${BOB_REPO:-$HOME/bob}"
remap_rust() {
  local p; for p in "$HOME=/home/user" "${CARGO_HOME:-$HOME/.cargo}=/cargo" "${RUSTUP_HOME:-$HOME/.rustup}=/rustup" \
      "$SGW=/sgw" "$OUT=/sgw-out" "$BOB_REPO_DIR=/bob"; do printf ' --remap-path-prefix=%s' "$p"; done
}
export RUSTFLAGS="${RUSTFLAGS:+$RUSTFLAGS }$(remap_rust)"
export CARGO_INCREMENTAL=0
PREFIX_MAP="-ffile-prefix-map=$HOME=/home/user -ffile-prefix-map=$SGW=/sgw -ffile-prefix-map=$OUT=/sgw-out -ffile-prefix-map=$BOB_REPO_DIR=/bob"
export SOURCE_DATE_EPOCH="${SOURCE_DATE_EPOCH:-$(date -u -d "20${SGW_RELEASE:0:2}-${SGW_RELEASE:2:2}-${SGW_RELEASE:4:2} ${SGW_RELEASE:7:2}:${SGW_RELEASE:9:2}" +%s)}"
RS=(rsync -a --delete --delete-excluded --exclude=.git --exclude=__pycache__ --exclude='*.pyc' --exclude=venv/ --exclude=.venv/ \
    --exclude=analysis_logs/ --exclude=gtp_logs/ --exclude='*.log' --exclude=.pytest_cache/ \
    --exclude=.local-notes/ --exclude=LOCAL-NOTES.md --exclude=LOCAL-NOTES.md --exclude=PRODUCT_BACKLOG.md --exclude=BACKLOG.md)

stage_base() {
  say "base: AppRun, sgw-day, matchmaker client, icon"
  mkdir -p "$APP/usr/bin" "$APP/usr/lib" "$S/bin"
  install -m 755 "$SGW/packaging/AppRun" "$APP/AppRun"
  python3 "$SGW/packaging/tools/strip_comments.py" --stdin shell < "$SGW/bin/sgw-day" > "$S/bin/sgw-day" && chmod 755 "$S/bin/sgw-day"
  rm -rf "$APP/usr/python" "$APP/usr/lib/sgw.py" "$S/launcher" "$S/bin/katrain_engine_paths.py" "$S/MON"
  for l in libxcb-cursor.so.0 libxcb-icccm.so.4 libxcb-image.so.0 libxcb-keysyms.so.1 libxcb-render-util.so.0 \
           libxcb-xkb.so.1 libxkbcommon-x11.so.0; do rm -f "$APP/usr/lib/$l"; done
  for l in libxkbcommon.so.0 libxkbcommon-x11.so.0 libxcb-xkb.so.1; do install -D -m 644 "/usr/lib/x86_64-linux-gnu/$l" -t "$APP/usr/lib/fallback-xkb"; done
  cat > "$APP/usr/bin/sgw" <<'EOF'
#!/bin/bash
H="$(dirname "$(readlink -f "$0")")/../.."
exec "$H/usr/share/sgw/bin/sgw-rs" "$@"
EOF
  chmod 755 "$APP/usr/bin/sgw"
  cat > "$APP/sgw.desktop" <<'EOF'
[Desktop Entry]
Type=Application
Name=Serious Games Week
Comment=Seven games, one for each day of the week
Exec=AppRun
Icon=sgw
Categories=Game;
StartupWMClass=seriousgamesweek
EOF
  install -m 644 "$SGW/rust/crates/sgw/ui/art/icon/sgw-256.png" "$APP/sgw.png"
  ln -sfn sgw.png "$APP/.DirIcon"
  install -D -m 644 "$SGW/packaging/io.github.sim_museum.serious_games_week.metainfo.xml" -t "$APP/usr/share/metainfo"
  install -D -m 644 "$APP/sgw.desktop" -t "$APP/usr/share/applications"
  [ -f "$S/.build-stamp" ] || echo "unpacked-$(date +%y%m%d-%H%M)" > "$S/.build-stamp"
}

stage_python() {
  say "python: none"
  rm -rf "$APP/usr/python"
}

bundle_libs() {
  local dest="$1"; shift; mkdir -p "$dest"
  for l in "$@"; do
    cp -Ln "$l" "$dest/" 2>/dev/null || true
    ldd "$l" | awk '/=> \//{print $3}' | grep -vE '/(libz|libexpat|libmvec|libc|libm|libdl|libpthread|librt|ld-linux|libgcc_s|libstdc\+\+)\.so' \
      | while read -r d; do cp -Ln "$d" "$dest/" 2>/dev/null || true; done
  done
}

stage_mon() {
  say "MON: nothing (the Rust Poker reads nothing from the PyQt pokerIQ tree)"
  rm -rf "$S/MON"
}

stage_wed() {
  say "WED: Kramnik Chess's engines (Fairy-Stockfish-kramnik, CPU and OpenCL lc0, the nets; the CUDA build is not shipped)"
  mkdir -p "$S/WED"
  rsync -a --delete --delete-excluded --include=/engine/ --include=/engine/kramnik.ini --include=/engine/fairy-stockfish-kramnik \
      --include=/engine/lc0-kramnik --include=/engine/lc0-kramnik-opencl --include='/engine/nets/***' --exclude='*' \
      "$SGW/WED/kramnikChess/" "$S/WED/kramnikChess/"
  [ -s "$SGW/WED/INSTALL/maia_weights/maia-1100.pb.gz" ] || { echo "   no $SGW/WED/INSTALL/maia_weights"; return 1; }
  mkdir -p "$S/WED/INSTALL/maia_weights"
  install -m 644 "$SGW"/WED/INSTALL/maia_weights/maia-*.pb.gz "$S/WED/INSTALL/maia_weights/"
  bundle_libs "$APP/usr/lib" "$SGW/WED/kramnikChess/engine/lc0-kramnik" "$SGW/WED/kramnikChess/engine/lc0-kramnik-opencl"
}

stage_thu() {
  say "THU: KataGo + the Learn lessons and problems (no KaTrain Qt fork)"
  mkdir -p "$S/THU"
  rsync -a --delete --delete-excluded --include=/katrain/ --include='/katrain/learn/***' --exclude='*' \
      "$SGW/THU/katrain-fork/" "$S/THU/katrain-fork/"
  rsync -a --delete --delete-excluded --include=/main_model.bin.gz --include=/b18c384nbt-humanv0.bin.gz \
      --include=/analysis_example.cfg --include=/katago --exclude='*' "$SGW/THU/katago/" "$S/THU/katago/"
  rm -f "$S/THU/katago/katago"; rm -rf "$OUT/katago-x" "$S/THU/katago/katago.AppDir"; mkdir -p "$OUT/katago-x"
  (cd "$OUT/katago-x" && "$SGW/THU/katago/katago" --appimage-extract >/dev/null)
  mv "$OUT/katago-x/squashfs-root" "$S/THU/katago/katago.AppDir"
  [ -x "$SGW/THU/katago-cpu/katago" ] || { echo "   no THU/katago-cpu/katago: build it (BUILD-linux.txt, step 3)"; return 1; }
  mkdir -p "$S/THU/katago-cpu"; cp -a "$SGW/THU/katago-cpu/katago" "$S/THU/katago-cpu/"
}

stage_fri() {
  say "FRI: Bridge (the Rust table usr/bin/biq) + the data, card faces and learned models it reads + libdds; no PyQt material"
  mkdir -p "$S/FRI"
  rsync -a --delete --delete-excluded --exclude=__pycache__ --exclude='*.py' --exclude='*.pyc' \
      --include=/bridgeIQ/ --include=/bridgeIQ/backend/ --include='/bridgeIQ/backend/data/***' \
      --include=/bridgeIQ/ui/ --include=/bridgeIQ/ui/assets/ --include=/bridgeIQ/ui/assets/deck/ --include='/bridgeIQ/ui/assets/deck/svg/***' \
      --include=/bridgeIQ/CONFIG/ --include=/bridgeIQ/CONFIG/B-PREFER.CFG --include=/bridgeIQ/CONFIG/B-MATCH.CFG \
      --include=/bridgeIQ/CONFIG/BIDRULE/ --include='/bridgeIQ/CONFIG/BIDRULE/*.json' \
      --exclude='*' "$SGW/FRI/bridgeIQ/" "$S/FRI/bridgeIQ/"
  local LS="$SGW/FRI/bridge_data/learned_infer" LD="$S/FRI/bridge_data/learned_infer"
  rm -rf "$S/FRI/bridge_data"; mkdir -p "$LD/s15" "$LD/s25"
  cp -p "$LS/model.npz" "$LD/" && cp -p "$LS/s15/decl_infer.npz" "$LD/s15/" && cp -p "$LS/s25/disc_model.npz" "$LD/s25/" \
      || { echo "   learned models missing in $LS"; return 1; }
  local DOC="$APP/usr/share/doc/sgw-bridgeiq"; rm -rf "$DOC"; mkdir -p "$DOC"
  python3 "$SGW/FRI/bridgeIQ/rust/tools/third_party_notices.py" "$DOC" | tail -1
  cp /usr/share/doc/libdds0/copyright "$DOC/libdds-copyright"
  [ -s "$DOC/LicenseRef-Slint-Royalty-free-2.0.md" ] && [ -s "$DOC/THIRD_PARTY_NOTICES.txt" ] || { echo "   Bridge notices missing"; return 1; }
  bundle_libs "$APP/usr/lib" /usr/lib/x86_64-linux-gnu/libdds.so.0
  local BT="${BIQ_TARGET:-$OUT/target-biq}"
  ( cd "$SGW/FRI/bridgeIQ/rust" && CARGO_TARGET_DIR="$BT" cargo build -q --release -p biq_ui --bin biq ) || { echo "   biq build failed"; return 1; }
  mkdir -p "$APP/usr/bin"; install -m 755 "$BT/release/biq" "$APP/usr/bin/biq"
  strip --strip-debug "$APP/usr/bin/biq" 2>/dev/null || true
  local BK="$S/books/bridge"; rm -rf "$BK"; mkdir -p "$BK"
  for f in framework.md reference.md culture.md; do
    install -m 644 "$SGW/FRI/bridgeIQ/rust/data/books/bridge/$f" "$BK/$f" || { echo "   Bridge books missing"; return 1; }
  done
}

stage_tue() {
  if [ "${SGW_VU:-rust}" = rust ]; then stage_tue_rust; return; fi
  say "TUE: Vancouver Ultimate (Godot export of TUE/ultimate_seats)"
  mkdir -p "$S/TUE" "$OUT/godot"
  local G="${SGW_GODOT:-$HOME/.local/bin/godot}"
  (cd "$SGW/TUE/ultimate_seats" && "$G" --headless --export-release Linux "$OUT/godot/ultimate.x86_64" >"$OUT/godot/export.log" 2>&1) \
    || { tail -20 "$OUT/godot/export.log"; return 1; }
  cp -a "$OUT/godot/ultimate.x86_64" "$S/TUE/ultimate.x86_64"
  [ -f "$OUT/godot/ultimate.pck" ] && cp -a "$OUT/godot/ultimate.pck" "$S/TUE/ultimate.pck"
  ls -la "$S/TUE"
}

stage_tue_rust() {
  say "TUE: Vancouver Ultimate (Rust/Bevy, TUE/ultimate_rust)"
  local RW="$SGW/TUE/ultimate_rust"
  (cd "$RW/rust" && CARGO_TARGET_DIR="$RW/rust/target" "$HOME/.cargo/bin/cargo" build --release -q -p vu_view) || return 1
  mkdir -p "$S/TUE/assets"
  cp -a "$RW/rust/target/release/vancouver-ultimate" "$S/TUE/vancouver-ultimate"
  strip "$S/TUE/vancouver-ultimate" 2>/dev/null || true
  rsync -a --exclude='*.import' "$RW/assets/players" "$RW/assets/fonts" "$S/TUE/assets/"
  local UB="$S/TUE/data/books/ultimate" f; rm -rf "$S/TUE/data/books"; mkdir -p "$UB"
  for f in framework.md reference.md culture.md; do
    install -m 644 "$RW/rust/data/books/ultimate/$f" "$UB/$f" || { echo "   Ultimate books missing"; return 1; }
  done
  ls -la "$S/TUE"; du -sh "$S/TUE"
}

stage_sat() {
  if [ "${SGW_RACER:-rust}" = rust ]; then stage_sat_rust; return; fi
  stage_sat_julia
}

stage_sat_rust() {
  say "SAT: Sim Racing (Rust: racer_launcher + racer from ~/sgw/rust, the racer data, the garage tables)"
  ( cd "$SGW/rust" && "$HOME/.cargo/bin/cargo" build -q --release -p racer_launcher -p racer -p racer_coach ) || { echo "   racer build failed"; return 1; }
  mkdir -p "$S/bin" "$S/SAT"
  local b; for b in racer_launcher racer racer_coach; do
    install -m 755 "$SGW/rust/target/release/$b" "$S/bin/$b"; strip --strip-debug "$S/bin/$b"
  done
  rm -rf "$S/SAT/racer.AppDir"
  rsync -a --delete --delete-excluded --exclude=/start/ --exclude='/reference/reference logs/*/*.ld' "$SGW/SAT/racer/" "$S/SAT/racer/"
  local G="$SGW/SAT/jrpkg/data/gamedata" D="$S/SAT/jrpkg/data/gamedata" t
  mkdir -p "$D/tracks" "$D/cars/1967-X"
  for t in nurburg zandvort watglen monza spa67; do
    [ -d "$G/tracks/$t" ] || { echo "   no track $t"; return 1; }
    rsync -a --delete "$G/tracks/$t/" "$D/tracks/$t/"
  done
  rsync -a --delete "$G/cars/cars67/" "$D/cars/cars67/"
  for t in c06 c26 c09 c20 c28 c17; do
    [ -d "$G/cars/1967-X/$t" ] || { echo "   no AI chassis 1967-X/$t"; return 1; }
    rsync -a --delete "$G/cars/1967-X/$t/" "$D/cars/1967-X/$t/"
  done
  rsync -a --delete "$G/cars/cars55/" "$D/cars/cars55/"
  install -m 644 "$G/driv55.ini" "$D/driv55.ini"
  install -Dm644 "$G/Mods/GEM+/classic55.cst" "$D/Mods/GEM+/classic55.cst"
  rsync -a --delete "$G/sound/" "$D/sound/"
  rsync -a --delete "$G/setups/" "$D/setups/"
  rsync -a --delete "$G/../gamesetups/" "$S/SAT/jrpkg/data/gamesetups/"
  install -m 644 "$G/../JRDATA.txt" "$S/SAT/jrpkg/data/JRDATA.txt"
  rm -rf "$S/SAT/jrpkg/juliaRacer"
  du -sh "$S/SAT/racer" "$S/SAT/jrpkg/data" "$S/bin/racer" "$S/bin/racer_launcher"
}

stage_sat_julia() {
  say "SAT: julia racer (its own AppDir from juliaRacer/tools/appimage/build_julia.sh, run with the suite's Python)"
  local J="$SGW/SAT/jrpkg/juliaRacer" RA="$S/SAT/racer.AppDir"
  [ -f "$J/demo/native/jlracer.so" ] || echo "   WARNING: no sysimage demo/native/jlracer.so: the first race loads slowly"
  rm -rf "$RA"; mkdir -p "$S/SAT"
  rm -rf "$OUT/jr-libs"; mkdir -p "$OUT/jr-libs/usr/lib"; cp "$APP/sgw.png" "$OUT/jr-libs/juliaracer.png"
  JR_LIBS_FROM="$OUT/jr-libs" JR_PROJ="$J" JR_CLASSICROOT="$SGW/SAT/jrpkg/data/gamedata" JR_CLASSICDOC="$SGW/SAT/jrpkg/data/gamedocs" JR_APPDIR="$RA" \
    JR_PRECOMPILE_HOME="${SGW_PRECOMPILE_HOME:-$HOME/.local/share/sgw}/racer" \
    bash "$J/tools/appimage/build_julia.sh"
  local JM="$RA/usr/share/julia/juliaMotor"
  rm -rf "$JM/.git" "$JM/.local-notes" "$JM/juliaracer_paths.toml"
  find "$JM" -maxdepth 1 \( -name 'PRODUCT_BACKLOG.md' -o -name 'LOCAL-NOTES.md' -o -name 'LOCAL-NOTES.md' -o -name 'STATUS_*.md' \) -delete
  rm -rf "$RA/usr/lib/python/PyQt6" "$RA/usr/lib/qt6"; rm -f "$RA"/usr/lib/x86_64-linux-gnu/libQt6*
  sed -i -e 's|^command -v python3 .*$|PYTHON="${SGW_PYTHON:-python3}"|' -e 's|^exec python3 |exec "$PYTHON" |' "$RA/AppRun"
  grep -q 'exec "$PYTHON" ' "$RA/AppRun" || { echo "   racer AppRun patch did not apply"; return 1; }
  local RC="$SGW/rust/target/release/racer_coach"
  ( cd "$SGW/rust" && cargo build -q --release -p racer_coach ) || { echo "   racer_coach build failed"; return 1; }
  install -m 755 "$RC" "$S/bin/racer_coach"
}

stage_sun() {
  say "SUN: Battle of Britain (bob/packaging/build-appdir.sh on the x86_64 build + the game data, installed on first run)"
  local B="${BOB_REPO:-$HOME/bob}" BA="$S/SUN/bob.AppDir" BR="${BOB_BRANCH:-linux-port}"
  [ "$(git -C "$B" branch --show-current)" = "$BR" ] || { echo "   $B is on branch $(git -C "$B" branch --show-current), not $BR"; return 1; }
  if ! git -C "$B" diff --quiet HEAD -- SRC CMakeLists.txt tools packaging && [ -z "${BOB_ALLOW_DIRTY:-}" ]; then
    echo "   $B has uncommitted changes to the engine (BOB_ALLOW_DIRTY=1 to pack them anyway):"
    git -C "$B" diff --stat HEAD -- SRC CMakeLists.txt tools packaging | tail -6; return 1
  fi
  local PB="${BOB_PACK_BUILD:-$OUT/bob-build64}"
  cmake -S "$B" -B "$PB" -G Ninja -DBOB_ARCH64=ON -DCMAKE_BUILD_TYPE=RelWithDebInfo \
      -DCMAKE_C_FLAGS="$PREFIX_MAP -UBOB_SRC_DIR" -DCMAKE_CXX_FLAGS="$PREFIX_MAP -UBOB_SRC_DIR" > "$OUT/bob-cmake.log" || { tail -5 "$OUT/bob-cmake.log"; return 1; }
  nice ninja -C "$PB" -j "${BOB_JOBS:-8}" bob replaylab-live replaylab-facts | tail -2 || { echo "   bob build failed"; return 1; }
  [ -x "$PB/bob" ] || { echo "   no $PB/bob after the build"; return 1; }
  rm -rf "$BA"; mkdir -p "$S/SUN"
  BIN="$PB/bob" SGW_SRC="$SGW/shared/serious-games-week/sgw.py" bash "$B/packaging/build-appdir.sh" "$BA" | tail -3
  local SG="/Program Files/Rowan Software/Battle Of Britain/SAVEGAME"
  rsync -a --safe-links --exclude="$SG/Auto Save.*" --exclude="$SG/dcomms.dat" --exclude="$SG/dreplay.dat" --exclude="$SG/Package.dat" \
      --exclude="$SG/settings.cfg" --exclude="$SG/blank_nt.dat" --exclude="/Program Files/Rowan Software/Battle Of Britain/VIDEOS/*.cam" \
      --exclude="/Program Files/Rowan Software/Battle Of Britain/VIDEOS/replay.dat" \
      --exclude="$SG/settings.cfg.bak*" --exclude="/Program Files/Rowan Software/Battle Of Britain/VIDEOS/VIDEOS/" \
      --exclude=/windows/Directx.log --exclude=/users/ --exclude="/ProgramData/Microsoft/Windows/Start Menu/" \
      "${BOB_DATA_DRIVE_C:-$HOME/sgl/TUE/BattleOfBritain/WP/drive_c}/" "$BA/usr/share/bob/drive_c/"
  cp -Ln /usr/lib/x86_64-linux-gnu/libXss.so.1 "$BA/usr/lib/"
  install -m 755 "$SGW/packaging/bob-AppRun" "$BA/AppRun"
  strip --strip-debug "$BA/usr/bin/bob" "$BA/usr/bin/replaylab-live" "$BA/usr/bin/replaylab-facts"
  local TD="${BOB_TERRAIN_DIR:-$SGW/out/bob-terrain}"
  local TF=(bobluc1.bin class_textures.txt FORMAT.md roads.json bobrte1.bin bobobj1.bin bobriv1.bin bobmrk1.txt bobafd1.bin
            bobsea1.bin bobshp1.txt bobclf1.txt bobclf2.bin bobstr1.bin bobpav1.bin LICENCES ODbL-1.0.txt) t miss=()
  for t in "${TF[@]}"; do [ -s "$TD/$t" ] || miss+=("$t"); done
  [ ${#miss[@]} = 0 ] || { echo "   $TD lacks ${miss[*]} (bob's tools/terrain makes them)"; return 1; }
  for t in "$TD"/*; do
    case " ${TF[*]} " in *" ${t##*/} "*) ;; *) case "$t" in *.stats.txt) ;; *) echo "   NOTE: $t is not shipped (not in the terrain list)";; esac;; esac
  done
  mkdir -p "$BA/usr/share/bob/terrain"
  for t in "${TF[@]}"; do install -m 644 "$TD/$t" "$BA/usr/share/bob/terrain/"; done
  local DOC="$BA/usr/share/doc/bob" H; H="$(git -C "$B" rev-parse --short=12 HEAD)"
  install -Dm644 "$B/LICENSE.md" "$DOC/LICENSE.md"
  install -m644 "$TD/LICENCES" "$DOC/TERRAIN-CREDITS.txt"
  install -m644 "$TD/ODbL-1.0.txt" "$DOC/ODbL-1.0.txt"
  if [ ! -f "$SGW/packaging/tools/source_ship.py" ]; then
    tar -C "$B" --zstd --exclude=.git --transform='s#^\./#sgw/bob/#' -cf "$DOC/bob-src-$H.tar.zst" ./CMakeLists.txt ./LICENSE.md ./README.md ./SRC ./packaging ./tools
  else SOURCE_SHIP_WORK="$OUT" python3 "$SGW/packaging/tools/source_ship.py" --package appimage --repo bob ${BOB_ALLOW_DIRTY:+--allow-dirty} \
      --tar "$DOC/bob-src-$H.tar.zst" --prefix sgw/bob/ | tail -1 || { echo "   bob source tarball failed"; return 1; }; fi
  if [ -f "$SGW/packaging/tools/bob_changes.py" ]; then python3 "$SGW/packaging/tools/bob_changes.py" "$B" > "$DOC/CHANGES.txt"
  else echo "Our changes and their dates: CHANGES.txt of the published release" > "$DOC/CHANGES.txt"; fi
  { echo "This is a MODIFIED version of Rowan's Battle of Britain (source code released by Empire Interactive)."
    echo "Changed for Linux and the Serious Games Week suite from $(git -C "$B" log --reverse --author=curator --date=short --format=%ad | head -1) to $(git -C "$B" log -1 --date=short --format=%ad)."
    echo "Every change with its date (the 2015 commits are the source as released): CHANGES.txt. The changed source: bob-src-$H.tar.zst. Terms: LICENSE.md."
    echo "Free of charge; it may not be sold. Downloads must make the recipient accept LICENSE.md first."; } > "$DOC/NOTICE.txt"
  printf '%s\n' '#!/bin/bash' '# the Serious Games Week matchmaker client: the suite'"'"'s Rust sgw (usr/share/sgw/bin/sgw-rs)' \
      'exec "$(dirname "$(readlink -f "$0")")/../../../../bin/sgw-rs" "$@"' > "$BA/usr/bin/sgw"
  chmod 755 "$BA/usr/bin/sgw"
  ( cd "$SGW/rust" && "$HOME/.cargo/bin/cargo" build -q --release -p replay_analyst --bin replay-analyst ) || { echo "   replay-analyst build failed"; return 1; }
  install -m 755 "${CARGO_TARGET_DIR:-$SGW/rust/target}/release/replay-analyst" "$BA/usr/bin/replay-analyst"
  strip --strip-debug "$BA/usr/bin/replay-analyst" 2>/dev/null || true
  local FB="$BA/usr/share/sgw/books/flight" f; mkdir -p "$FB"
  for f in framework.md reference.md culture.md; do
    install -m 644 "$SGW/rust/data/books/flight/$f" "$FB/$f" || { echo "   flight books missing"; return 1; }
  done
  if ldd "$BA/usr/bin/replay-analyst" | grep -q "not found"; then echo "   replay-analyst needs a library the image lacks"; return 1; fi
  local p; for p in usr/bin/replaylab-live usr/bin/replaylab-facts usr/bin/replay-analyst usr/share/sgw/books/flight/framework.md; do
    [ -s "$BA/$p" ] || { echo "   Replay Lab: $p missing in the image"; return 1; }
  done
  if strings "$BA/usr/bin/replay-analyst" "$BA/usr/bin/replaylab-facts" | grep -E -q 'sgw/out/|books_distilled|/data/air-combat'; then
    echo "   Replay Lab: a helper names a dev data folder"; return 1
  fi
}

stage_rustgames() {
  say "the Rust games: one binary, sgw (week menu, Kramnik Chess, Go, Poker; it execs Bridge, Ultimate, Sim Racing, BoB), as bin/sgw-rs (AppRun starts it)"
  ( cd "$SGW/rust" && "$HOME/.cargo/bin/cargo" build -q --release -p sgw ) || { echo "   sgw build failed"; return 1; }
  mkdir -p "$S/bin"; install -m 755 "$SGW/rust/target/release/sgw" "$S/bin/sgw-rs"
  strip --strip-debug "$S/bin/sgw-rs"
  "$SGW/rust/tools/books/stage_books.sh" "$S/bin" || { echo "   books staging failed"; return 1; }
}

stage_rustdoc() {
  say "Rust programs: the Slint licence and the third-party notices"
  local D="$APP/usr/share/doc/sgw-rust"
  rm -rf "$D"
  python3 "$SGW/rust/tools/third_party_notices.py" "$D" | tail -1
  install -m 644 "$SGW/rust/crates/games/go/LICENSE-KaTrain" "$D/LICENSE-KaTrain"
  install -Dm644 "$SGW/packaging/LICENSE-MPL-2.0.txt" "$APP/usr/share/doc/sgw/LICENSE"
  install -m 644 "$SGW/packaging/LICENCE.txt" "$APP/usr/share/doc/sgw/LICENCE.txt"
  [ -s "$D/LicenseRef-Slint-Royalty-free-2.0.md" ] && [ -s "$D/THIRD_PARTY_NOTICES.txt" ] || { echo "   notices missing"; return 1; }
}

stage_source() {
  say "the source code of every program (usr/share/sgw-source, packaging/tools/source_ship.py)"
  [ -f "$SGW/packaging/tools/source_ship.py" ] || { echo "   skipped: this tree is the published source"; return 0; }
  local free; free="$(df -BG --output=avail "$OUT" | tail -1 | tr -dc 0-9)"
  [ "${free:-0}" -ge 50 ] || { echo "   only ${free} GB free under $OUT (50 GB needed)"; return 1; }
  SOURCE_SHIP_WORK="$OUT" python3 "$SGW/packaging/tools/source_ship.py" --package appimage --release "$SGW_RELEASE" \
      --binaries "$APP" --out "$APP/usr/share/sgw-source" | tail -4 || return 1
  du -sh "$APP/usr/share/sgw-source"
}

stage_headtracker() {
  say "head tracker: build and copy to usr/lib/sgw-headtracker"
  local HS="$OUT/headtrack-stage"
  "$SGW/packaging/headtracker_build.sh" "$HS" || { echo "   head tracker build failed"; return 1; }
  rm -rf "$APP/usr/lib/sgw-headtracker"; mkdir -p "$APP/usr/lib"
  cp -a "$HS" "$APP/usr/lib/sgw-headtracker"
}

stage_opentrack() {
  say "camera head trackers: the OpenTrack bundle to usr/lib/sgw-opentrack"
  local OB="${SGW_OPENTRACK_BUNDLE:-$SGW/out/opentrack/bundle}" D="$APP/usr/lib/sgw-opentrack" f
  for f in run-headtracker.sh bin/opentrack bin/qt.conf profiles/webcam.ini profiles/ir-clip.ini profiles/selftest.ini \
           LICENSES/README.txt LICENSES/opentrack-2024.1.1/OPENTRACK-LICENSING.txt LICENSES/opencv-4.12.0/LICENSE \
           LICENSES/onnxruntime-1.23.2/LICENSE LICENSES/onnxruntime-1.23.2/ThirdPartyNotices.txt LICENSES/qt-5.15.18/LGPL-3 \
           LICENSES/face-models/NOTICE.txt LICENSES/system-libs/PACKAGES.txt; do
    [ -s "$OB/$f" ] || { echo "   the camera head-tracking bundle $OB has no $f (packaging/opentrack/make-bundle.sh)"; return 1; }
  done
  ls "$OB"/libexec/opentrack/models/*.onnx >/dev/null 2>&1 || { echo "   no face models in $OB/libexec/opentrack/models"; return 1; }
  if [ -n "$(find "$OB" \( -iname '*.fw' -o -iname '*.fw.gz' -o -iname 'tir_firmware' \) -print -quit)" ]; then
    echo "   $OB holds tracker firmware: it may not ship"; return 1
  fi
  rm -rf "$D"; mkdir -p "$APP/usr/lib"
  cp -a "$OB" "$D"
  chmod -R a+rX,go-w "$D"
  du -sh "$D"
}

stage_stamp() {
  say "stamp"
  local stamp="$SGW_RELEASE" b r
  for b in "$S/bin/sgw-rs" "$APP/usr/bin/biq" "$S/TUE/vancouver-ultimate" "$S/bin/racer" "$S/bin/racer_launcher"; do
    [ -e "$b" ] || continue
    grep -qaF "$stamp" "$b" || { echo "   $b was not built as release $stamp: run the build stages again with SGW_RELEASE=$stamp"; return 1; }
  done
  local tue=TUE/ultimate_seats; [ "${SGW_VU:-rust}" = rust ] && tue=TUE/ultimate_rust
  rm -f "$S/.build-stamp"
  { echo "$stamp"; git -C "$SGW" rev-parse --short HEAD; } > "$S/.build-stamp"
  local sat=rust; [ "${SGW_RACER:-rust}" = rust ] || sat=SAT/jrpkg/juliaRacer
  for r in rust $tue WED/kramnikChess THU/katrain-fork FRI/bridgeIQ ${sat%rust}; do
    echo "$r $(git -C "$SGW/$r" rev-parse --short=12 HEAD)$(git -C "$SGW/$r" diff --quiet HEAD 2>/dev/null || echo -dirty)"
  done >> "$S/.build-stamp"
  local B="${BOB_REPO:-$HOME/bob}"
  echo "SUN/bob $(git -C "$B" rev-parse --short=12 HEAD)$(git -C "$B" diff --quiet HEAD -- SRC CMakeLists.txt 2>/dev/null || echo -dirty)" >> "$S/.build-stamp"
}

stage_pack() {
  say "pack"
  local stamp="$SGW_RELEASE"
  stage_stamp
  chmod -R a+rX "$APP"
  find "$APP" -exec touch -h -d "@$SOURCE_DATE_EPOCH" {} +
  [ ! -f "$SGW/packaging/tools/leak_scan.py" ] || python3 "$SGW/packaging/tools/leak_scan.py" --names "$APP" || return 1
  [ ! -f "$SGW/packaging/tools/personal_scan.py" ] || python3 "$SGW/packaging/tools/personal_scan.py" --top 15 --strip-prefix "$APP/" "$APP" > "$OUT/personal-scan.txt" \
    || { echo "   personal or machine-specific strings in the AppDir ($OUT/personal-scan.txt):"; head -30 "$OUT/personal-scan.txt"; [ -n "${SGW_ALLOW_PERSONAL:-}" ] || return 1; }
  [ ! -f "$SGW/packaging/tools/sat_names_check.sh" ] || "$SGW/packaging/tools/sat_names_check.sh" "$APP" || return 1
  local T="${APPIMAGETOOL:-$HOME/opt/appimagetool/appimagetool-x86_64.AppImage}"
  local dest="${SGW_PACK_DIR:-$OUT}"; mkdir -p "$dest"
  ARCH=x86_64 nice -n 10 "$T" -n "$APP" "$dest/SeriousGamesWeek-x86_64-$stamp.AppImage"
  ls -la "$dest/SeriousGamesWeek-x86_64-$stamp.AppImage"; sha256sum "$dest/SeriousGamesWeek-x86_64-$stamp.AppImage"
}

stages="${*:-base python mon tue wed thu fri sat sun rustgames rustdoc headtracker opentrack source pack}"
mkdir -p "$APP"
for st in $stages; do "stage_$st"; done
say "done: $stages"
