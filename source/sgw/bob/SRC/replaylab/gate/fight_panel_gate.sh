#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
HERE="$(cd "$(dirname "$0")" && pwd)"
B="${1:?build dir}"; REC="${2:?recording}"
OUT="${3:-${TMPDIR:-/tmp}/fight_panel_gate}"
mkdir -p "$OUT"
rc=0
run() {
    local name=$1 mode=$2 size=$3 secs=$4 inject=$5 shots=$6 cmdwords=$7
    local d="$OUT/$name"
    mkdir -p "$d"
    cp "$REC" "$d/rec.acmi"
    : > "$d/rec.acmi.cmd"
    local args=(--size "$size" --secs "$secs" --cmdlog "$d/cmdlog" --inject "$inject")
    IFS=, read -ra sh <<< "$shots"
    for s in "${sh[@]}"; do args+=(--shot "$d/shot.$s.ppm@$s"); done
    local bin="$HERE/fake_analyst.sh"
    [ "$mode" = missing ] && bin=/nonexistent/replay-analyst
    (   IFS=, read -ra cw <<< "$cmdwords"
        for w in "${cw[@]}"; do [ -n "$w" ] && { sleep "${w%%:*}"; echo "${w#*:}" >> "$d/rec.acmi.cmd"; }; done ) &
    SDL_VIDEODRIVER=offscreen REPLAY_ANALYST_BIN="$bin" STUB_MODE="$mode" \
        timeout $((secs + 30)) "$B/replaylab-live" "$d/rec.acmi" "${args[@]}" > "$d/out.txt" 2>&1
    echo "$?" > "$d/exit"
    wait
}
check() {
    local f="$OUT/$1/${4:-cmdlog}"
    if grep -aqE "$3" "$f" 2>/dev/null; then echo "PASS $1: $2"; else echo "FAIL $1: $2"; rc=1; fi
}
for sz in 1280x720 1600x900; do
    h=${sz#*x}
    run analysing$h slow $sz 14 "7:key:n;11:key:x" 10,12.5 &
    run result$h ok $sz 21 "7:key:n;14:key:PageDown;15.5:key:End;17:key:Home;17.5:key:Tab;18:key:Return;18.5:key:s" 13,15,16.5,19.5 &
    run error$h error $sz 12 "7:key:n" 10.5 &
    run cached$h cached $sz 12 "7:key:n" 10 &
    wait
    check analysing$h "asking shown" 'fight=1/asking'
    check analysing$h "Cancel stops it" 'key ANALYSE_CANCEL .*fight=1/cancelled'
    check result$h "result shown" 'fight=1/result '
    check result$h "PageDown scrolls" 'key ANALYSE_PAGEDOWN .*scroll=[1-9]'
    check result$h "Enter goes to the selected moment" 'key ANALYSE_GO .*sel=0/'
    check result$h "saved next to the recording" . rec.analysis.txt
    check error$h "ERROR sentence shown" 'fight=1/error'
    check cached$h "cached result shown" 'fight=1/result-cached'
done
run missing720 missing 1280x720 11 "7:key:n" 9
check missing720 "missing helper is an error" 'fight=1/error'
check missing720 "missing helper named in the log" 'helper missing: replay-analyst' out.txt
run cmdword720 ok 1280x720 26 "14:pad:Down;14.5:pad:RB;15:pad:LB;15.5:pad:Right;16:pad:Right;16.5:pad:A;17:linkclick:2;17.5:wheel:3;18:pad:B;19:key:p;20:click:Analysis;21:key:p;22:pad:Back;23:key:Escape;24:key:Escape" \
    13,17.2,19.5,20.5,21.5,22.5 "7:ANALYSE"
check cmdword720 "ANALYSE from the command file" 'game ANALYSE .*fight=1/'
check cmdword720 "pad D-pad scrolls" 'pad ANALYSE_DOWN .*scroll=[1-9]'
check cmdword720 "pad A goes to a moment" 'pad ANALYSE_GO'
check cmdword720 "click on a moment moves the clock" 'mouse LINKCLICK moved=1'
check cmdword720 "wheel over the panel scrolls" 'mouse WHEEL 3 .*fight=1/'
check cmdword720 "P shows the plots in the panel's place" 'key PLOTS .*plots=1 .*fight=0/'
check cmdword720 "Esc hides the panel first" 'key ANALYSE_CLOSE .*fight=0/'
python3 - "$OUT" <<'EOF' 2>/dev/null
import glob, sys
from PIL import Image
for f in glob.glob(sys.argv[1] + '/*/*.ppm'):
    Image.open(f).save(f[:-4] + '.png')
EOF
echo "shots and logs: $OUT"
exit $rc
