#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
B32=${1:?i386 bob binary}; B64=${2:?x86_64 bob binary}
B32=$(readlink -f "$B32"); B64=$(readlink -f "$B64")
SECS=${SECS:-235}; MINSPAN=${MINSPAN:-200}; T=${XB_TMP:-/tmp/bob_xbuild_gate}; mkdir -p "$T"
HERE="$(cd "$(dirname "$0")" && pwd)"

one() {
  local tag=$1 bin=$2 qm=$3 aip=$4 pos=$5; shift 5
  local out="$T/$tag"; mkdir -p "$out"
  ( export BOB_SCRATCH_DIR="$T/scr_$tag"; . "$HERE/bob_use_scratch.sh"
    cd "$GD" && timeout -k 10 -s INT "$SECS" env BOB_DET_GROUND=2 SGW_OFF=1 BOB_REPLAY_KEEP=0 SDL_VIDEODRIVER=x11 BOB_WINPOS="$pos" BOB_RUN_INIT=1 \
      BOB_DRIVE_C="$BOB_DRIVE_C" BOB_BOOT_FRONTEND=1 BOB_QM_INDEX="$qm" BOB_AI_PILOT="$aip" "$@" "$bin" > "$out/run.log" 2>&1
    cp "$GD/acmi_current.txt" "$out/acmi.txt" 2>/dev/null; rm -rf "$BOB_SCRATCH_DIR" ) >/dev/null 2>&1
}
cmp_acmi() {
  python3 - "$1" "$2" "$MINSPAN" <<'EOF'
import re, sys
def load(p):
    try: return [re.sub(rb",AGL=[-0-9.]*", b"", l) for l in open(p, "rb").read().split(b"\n") if b"Event=" not in l]
    except OSError: return []
a, b = load(sys.argv[1]), load(sys.argv[2]); n = min(len(a), len(b))
marks = [i for i in range(n) if a[i].startswith(b"#")]
if not marks: print("NO RECORDING"); sys.exit(2)
cut = marks[-1]
d = next((i for i in range(cut) if a[i] != b[i]), None)
if d is not None:
    t = max(i for i in range(d + 1) if a[i].startswith(b"#")); print("DIFF at sim %s (line %d)" % (a[t].decode(), d)); sys.exit(1)
span = float(a[cut][1:]); print("IDENTICAL over %.2f s" % span)
sys.exit(0 if span >= float(sys.argv[3]) else 3)
EOF
}
rc=0
for arm in ${XB_ARMS:-rowan fai gunner}; do
  case $arm in
    rowan)  qm=13; aip=0; env1=();;
    fai)    qm=13; aip=0; env1=(BOB_FAI=1);;
    gunner) qm=21; aip=1; env1=();;
  esac
  if [ "${XB_PARALLEL:-0}" = 1 ]; then
    one "$arm.32" "$B32" $qm $aip "${XB_POS32:-40,40}" "${env1[@]}" & one "$arm.64" "$B64" $qm $aip "${XB_POS64:-2000,40}" "${env1[@]}"; wait
  else
    one "$arm.32" "$B32" $qm $aip "${XB_POS32:-40,40}" "${env1[@]}"; one "$arm.64" "$B64" $qm $aip "${XB_POS64:-40,40}" "${env1[@]}"
  fi
  res=$(cmp_acmi "$T/$arm.32/acmi.txt" "$T/$arm.64/acmi.txt"); r=$?
  echo "[xbuild] $arm (QM $qm AIP=$aip ${env1[*]}): $res"
  [ $r -ne 0 ] && rc=1
done
[ $rc -eq 0 ] && echo "[xbuild] PASS" || echo "[xbuild] FAIL"
exit $rc
