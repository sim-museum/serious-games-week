# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -euo pipefail; . /b/env.sh; A=/b/rel/work/stage/linux/sgw.AppDir; I=$A/usr/share/sgw; L=$A/usr/lib; N=/b/inst; BA=$I/SUN/bob.AppDir
put() { rm -f "$2"; install -m 755 "$1" "$2"; strip --strip-debug "$2"; }
eval "$(sed -n '/^bundle_libs()/,/^}/p' $S/packaging/build_sgw_appimage.sh)"
R=/b/t-rust/release
put $R/sgw $I/bin/sgw-rs; for b in racer racer_launcher racer_coach; do put $R/$b $I/bin/$b; done
put $R/replay-analyst $BA/usr/bin/replay-analyst
put /b/t-biq/release/biq $A/usr/bin/biq; put /b/t-vu/release/vancouver-ultimate $I/TUE/vancouver-ultimate
E=$I/WED/kramnikChess/engine; for b in fairy-stockfish-kramnik lc0-kramnik lc0-kramnik-opencl; do put $N/$b $E/$b; done
put $N/katago-cpu $I/THU/katago-cpu/katago
find $L -maxdepth 1 \( -type f -o -type l \) -delete
bundle_libs $L $E/lc0-kramnik $E/lc0-kramnik-opencl /usr/lib/x86_64-linux-gnu/libdds.so.0
rm -f $L/lc0-kramnik $L/lc0-kramnik-opencl
D=$A/usr/share/doc/sgw-bridgeiq; [ -d $D ] && { rm -f $D/libdds-copyright; cp /usr/share/doc/libdds0/copyright $D/libdds-copyright; }
for l in libxkbcommon.so.0 libxkbcommon-x11.so.0 libxcb-xkb.so.1; do rm -f $L/fallback-xkb/$l; install -D -m 644 /usr/lib/x86_64-linux-gnu/$l -t $L/fallback-xkb; done
rm -rf /b/bob.AppDir; BIN=/b/bob/bob SGW_SRC=/nonexistent bash $HOME/bob/packaging/build-appdir.sh /b/bob.AppDir | tail -3
cp -Ln /usr/lib/x86_64-linux-gnu/libXss.so.1 /b/bob.AppDir/usr/lib/
rm -f /b/bob.AppDir/usr/lib/lib{z,expat}.so.1
python3 - /b/bob.AppDir/usr/lib /b/bob/bob /b/bob/replaylab-live /b/bob/replaylab-facts <<'PY'
import os, subprocess, sys
d, todo, seen = sys.argv[1], sys.argv[2:], {"libXss.so.1"}
while todo:
    for l in subprocess.run(["readelf", "-dW", todo.pop()], capture_output=True, text=True).stdout.splitlines():
        if "(NEEDED)" in l:
            n = l.split("[")[1].split("]")[0]
            if n not in seen and os.path.exists(os.path.join(d, n)):
                seen.add(n); todo.append(os.path.join(d, n))
for n in sorted(set(os.listdir(d)) - seen):
    print("not needed by the flight sim itself:", n); os.remove(os.path.join(d, n))
PY
rm -rf $BA/usr/lib; cp -a /b/bob.AppDir/usr/lib $BA/usr/lib
for b in bob replaylab-live replaylab-facts; do put /b/bob/$b $BA/usr/bin/$b; done
rm -rf $L/sgw-headtracker $L/sgw-opentrack; cp -a $N/headtrack $L/sgw-headtracker; cp -a /b/otb/bundle $L/sgw-opentrack; rm -f $L/sgw-opentrack/lib/lib{z,expat}.so.1
chmod -R a+rX,go-w $L/sgw-opentrack
for f in $(find $A -type f \( -perm -100 -o -name '*.so*' \)); do head -c4 $f | grep -q ELF || continue
  m=$(LD_LIBRARY_PATH=$(case $f in *bob.AppDir*) echo $BA/usr/lib;; *sgw-opentrack*) echo $L/sgw-opentrack/lib:$L/sgw-opentrack/libexec/opentrack;; *katago.AppDir*) dirname $f;; *) echo $L;; esac) ldd $f 2>/dev/null | grep 'not found' || true); [ -z "$m" ] || echo "NOT FOUND ${f#$A/}: $m"; done
echo assembled
B=$L/sgw-opentrack; v() { dpkg-query -W -f='${Version}' "$1"; }; q=$(v libqt5core5a); u=$(. /etc/os-release; echo $VERSION_ID)
[ ! -d $B/LICENSES/qt-5.15.18 ] || mv $B/LICENSES/qt-5.15.18 $B/LICENSES/qt-${q%%+*}
sed -i "s/qt-5\.15\.18\/ /qt-${q%%+*}\/  /; s/5\.15\.18+dfsg-1ubuntu1/$q/g; s/5\.15\.18-1/$(v libqt5svg5)/; s/5\.15\.18/${q%%+*}/g" $B/LICENSES/README.txt
sed -i "s/Ubuntu 26\.04 LTS or newer/Ubuntu $u LTS or newer/" $B/README-headtracking.md
grep -n '5\.15' $B/LICENSES/README.txt; grep -n 'LTS or newer' $B/README-headtracking.md
