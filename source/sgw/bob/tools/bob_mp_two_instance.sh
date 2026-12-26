#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
. "$(dirname "${BASH_SOURCE[0]}")/bob_screen_guard.sh"
: "${BOB_PLAYER_DIR:=${BOB_GATES_DIR:-$HOME/bob-gates}/player}"; export BOB_PLAYER_DIR; mkdir -p "$BOB_PLAYER_DIR"
set -u
. "$(cd "$(dirname "$0")" && pwd)/bob_safe_kill.sh"
bob_snapshot_pids
ROOT="/home/user/bob"
BOB="${BOB:-$ROOT/build/bob}"
GD="${GD:-/home/user/sgl/TUE/BattleOfBritain/WP/drive_c/Program Files/Rowan Software/Battle Of Britain}"
DC="${BOB_DRIVE_C:-/home/user/sgl/TUE/BattleOfBritain/WP/drive_c}"
OUT="${OUT:-/home/user/Documents/260912/logs/bob_mp2}"
SECS="${SECS:-150}"
CLIENT_DELAY="${CLIENT_DELAY:-25}"
HOST_CLICKS="${HOST_CLICKS:-2,1,1}"
export BOB_MP_MATCHES_OLD="${BOB_MP_MATCHES_OLD:-1}"
HOST_FLY_MS="${HOST_FLY_MS:-150000,121,747}"
if [ "${LATEJOIN:-0}" = "1" ]; then
    HOST_FLY_MS="${LATEJOIN_FLY_MS:-70000,121,747}"
    CLIENT_DELAY="${LATEJOIN_DELAY:-140}"
    SECS="${LATEJOIN_SECS:-420}"
    CLIENT_ENV="${CLIENT_ENV:-} BOB_MP_LATEJOIN=1"
    echo "  [latejoin] host flies at ${HOST_FLY_MS%%,*}ms; client starts at +${CLIENT_DELAY}s; ${SECS}s total"
fi
CLIENT_CLICKS="${CLIENT_CLICKS:-2,2,1,1}"
CLIENT_ROW_MS="${CLIENT_ROW_MS:-20000,156,747}"

fly_s=$(( ${HOST_FLY_MS%%,*} / 1000 ))
if [ "$SECS" -le "$fly_s" ]; then
    echo "  NOTE: SECS=$SECS does not outlast the fly click at ${fly_s}s -- extending to $((fly_s + 120))s"
    SECS=$((fly_s + 120))
fi
export BOB_DPLAY_PORT="${BOB_DPLAY_PORT:-47624}"
HOST_WINPOS="${HOST_WINPOS:-0,0}"
CLIENT_WINPOS="${CLIENT_WINPOS:-1920,0}"
mkdir -p "$OUT"
[ -x "${CLIENT_BOB:-$BOB}" ] || { echo "no client binary" >&2; exit 2; }
[ -x "$BOB" ] || { echo "no binary at $BOB" >&2; exit 2; }
echo "bob MP-5 two-instance  (host $HOST_CLICKS + fly@$HOST_FLY_MS, client $CLIENT_CLICKS, ${SECS}s)"
( cd "$GD" && timeout -k 5 -s KILL "${HOST_SECS:-$SECS}" env BOB_RUN_INIT=1 BOB_DRIVE_C="$DC" \
    ${HOST_ENV:-} BOB_WINPOS="$HOST_WINPOS" BOB_FRONTEND=1 BOB_OLE_DRAW=1 BOB_TRACE_DPLAY=1 BOB_TRACE_ADDPLAYER=1 BOB_TRACE_IAMIN=1 ${BOB_TRACE_ACMI:+BOB_TRACE_ACMI=1} BOB_AUTOCLICK="$HOST_CLICKS" \
    BOB_SDL_CLICK_MS="$HOST_FLY_MS" \
    "$BOB" ) >"$OUT/host.log" 2>&1 &
hpid=$!
sleep "$CLIENT_DELAY"
( cd "${CLIENT_GD:-$GD}" && timeout -k 5 -s KILL "$((SECS - CLIENT_DELAY))" env BOB_RUN_INIT=1 BOB_DRIVE_C="${CLIENT_DC:-$DC}" \
    ${CLIENT_ENV:-} BOB_WINPOS="$CLIENT_WINPOS" BOB_FRONTEND=1 BOB_OLE_DRAW=1 BOB_TRACE_DPLAY=1 BOB_TRACE_ADDPLAYER=1 BOB_TRACE_IAMIN=1 ${BOB_TRACE_ACMI:+BOB_TRACE_ACMI=1} BOB_AUTOCLICK="$CLIENT_CLICKS" \
    BOB_SDL_CLICK_MS="$CLIENT_ROW_MS" \
    "${CLIENT_BOB:-$BOB}" ) >"$OUT/client.log" 2>&1 &
cpid=$!
PLAYERS="host client"; xpids=""; last_delay=$CLIENT_DELAY; nguests=1
for k in 2 3 4 5; do
  eval "clicks=\${CLIENT${k}_CLICKS:-}"; [ -n "$clicks" ] || continue
  eval "dly=\${CLIENT${k}_DELAY:-$((last_delay + 60))}"; eval "xenv=\${CLIENT${k}_ENV:-}"; eval "rowms=\${CLIENT${k}_ROW_MS:-20000,156,747}"
  eval "gdk=\${GD${k}:-$GD}"; eval "dck=\${DC${k}:-$DC}"
  sleep "$((dly - last_delay))"; last_delay=$dly
  ( cd "$gdk" && timeout -k 5 -s KILL "$((SECS - dly))" env SDL_VIDEODRIVER=dummy BOB_RUN_INIT=1 BOB_DRIVE_C="$dck" \
      $xenv BOB_FRONTEND=1 BOB_OLE_DRAW=1 BOB_TRACE_DPLAY=1 BOB_TRACE_ADDPLAYER=1 BOB_TRACE_IAMIN=1 BOB_AUTOCLICK="$clicks" \
      BOB_SDL_CLICK_MS="$rowms" "$BOB" ) >"$OUT/client$k.log" 2>&1 &
  xpids="$xpids $!"; PLAYERS="$PLAYERS client$k"; nguests=$((nguests + 1))
done
c2pid="$xpids"
wait $hpid 2>/dev/null; wait $cpid 2>/dev/null; for x in $xpids; do wait $x 2>/dev/null; done
bob_kill_new
fail=0
say() { printf '  %-46s %s\n' "$1" "$2"; }
for who in $PLAYERS; do
  l="$OUT/$who.log"
  grep -aq 'InThe3D=1\|InThe3D = 1' "$l" && say "$who enters 3D" "PASS" || { say "$who enters 3D" "FAIL"; fail=1; }
done
if grep -aq 'Timed out (SIP)' "$OUT/client.log"; then say "client clears the random-list wait" "FAIL (SIP timeout)"; fail=1
else say "client clears the random-list wait" "PASS"; fi
for who in $PLAYERS; do
  l="$OUT/$who.log"
  if grep -aq '=== CRASH' "$l"; then say "$who survives the flight" "FAIL ($(grep -a -m1 '=== CRASH' "$l"))"; fail=1
  else say "$who survives the flight" "PASS"; fi
  u=$(grep -a -m1 -oE '\[psq\] player aircraft uid=[0-9]*|\[mpcamp\] 3D: my aircraft uid=[0-9]*' "$l" | grep -o '[0-9]*$')
  eval "uid_$who=\${u:-none}"
done
if [ "$uid_host" = none ] || [ "$uid_client" = none ]; then say "each player seated in own aircraft" "FAIL (host=$uid_host client=$uid_client; BOB_TRACE_AGG=1?)"; fail=1
elif [ "$uid_host" = "$uid_client" ]; then say "each player seated in own aircraft" "FAIL (both uid $uid_host)"; fail=1
else say "each player seated in own aircraft" "PASS (host uid $uid_host, client uid $uid_client)"; fi
if [ -n "$c2pid" ]; then
  allu="$uid_host $uid_client"; bad=""
  for who in $PLAYERS; do case "$who" in client[2-9]) eval "u=\$uid_$who"; allu="$allu $u"; [ "$u" = none ] && bad="$bad $who";; esac; done
  dups=$(echo $allu | tr ' ' '\n' | grep -v none | sort | uniq -d | tr '\n' ' ')
  if [ -n "$bad$dups" ]; then say "every player in own aircraft" "FAIL (uids: $allu)"; fail=1
  else say "every player in own aircraft" "PASS (uids: $allu)"; fi
  seen=$(grep -aoE '\[addplayer\] slot=[0-9]+ .*FOUND' "$OUT/host.log" | grep -aoE 'slot=[0-9]+' | sort -u | wc -l)
  [ "$seen" -ge "$nguests" ] && say "host makes all $nguests guests visible" "PASS ($seen guest slots)" || { say "host makes all $nguests guests visible" "FAIL ($seen)"; fail=1; }
fi
if grep -aq '\[hist\] slot .* no aircraft' "$OUT/client.log" "$OUT/host.log"; then say "every slot has an aircraft" "FAIL"; fail=1
else say "every slot has an aircraft" "PASS"; fi
for who in host client; do
  if [ -n "${BOB_TRACE_AGG:-}" ] || grep -aq '^\[agg\]' "$OUT/$who.log"; then
    grep -aq 'synched=1 csync=1' "$OUT/$who.log" && say "$who comms-synced (csync=1)" "PASS" || { say "$who comms-synced (csync=1)" "FAIL"; fail=1; }
  fi
done
if grep -aq '^\[mppos\]' "$OUT/host.log" && grep -aq '^\[mppos\]' "$OUT/client.log"; then
  python3 - "$OUT" > "$OUT/mppos_check.txt" <<'PYEOF'
import re, math, sys, collections
D, own, dead = {}, {}, {}
for w in ("host", "client"):
    d = collections.defaultdict(dict)
    for l in open(sys.argv[1] + "/" + w + ".log", errors="replace"):
        m = re.match(r"\[mppos\] t=(\d+) frame=\d+ slot=(\d+)(\(me\))? uid=\S+ pos=\((-?\d+),(-?\d+),(-?\d+)\).*? dead=(\d+)", l)
        if m:
            d[int(m.group(2))][int(m.group(1))] = tuple(int(x) for x in m.group(4, 5, 6))
            dead[(w, int(m.group(2)), int(m.group(1)))] = int(m.group(7))
            if m.group(3): own[int(m.group(2))] = w
    D[w] = d
def path(ser, ts): return sum(math.dist(ser[a], ser[b]) for a, b in zip(ts, ts[1:])) / 100
res, worst, nskip = [], 0.0, 0
for slot, owner in own.items():
    viewer = "client" if owner == "host" else "host"
    ts = sorted(set(D[owner].get(slot, {})) & set(D[viewer].get(slot, {})))
    # the second the owner's own Status.deadtime changes (shot down) and the one after are left out: the remote copy
    # of an aircraft being killed was measured once at the world origin for one sample (campaign run, 10-06)
    flips = {t for t in ts if dead.get((owner, slot, t)) != dead.get((owner, slot, t - 1), dead.get((owner, slot, t)))}
    skipped = {t for t in ts if t in flips or t - 1 in flips}
    nskip += len(skipped)
    for t in ts:
        if t not in skipped: worst = max(worst, math.dist(D[owner][slot][t], D[viewer][slot][t]) / 100)
    p_own, p_seen = path(D[owner][slot], ts), path(D[viewer][slot], ts)
    verdict = "SKIP" if p_own < 100 else ("PASS" if p_seen >= 0.5 * p_own else "FAIL")
    res.append("%s %s's aircraft: own path %.0f m, %s saw %.0f m over %d s" % (verdict, owner, p_own, viewer, p_seen, len(ts)))
for r in res: print(r)
if nskip: print("NOTE %d seconds at a shoot-down left out of the agreement check" % nskip)
print("WORST %.1f" % worst)
PYEOF
  while read -r v rest; do
    case "$v" in
      PASS) say "other side sees it move" "PASS ($rest)";;
      SKIP) say "other side sees it move" "SKIP ($rest)";;
      NOTE) say "  (position checks)" "$rest";;
      FAIL) say "other side sees it move" "FAIL ($rest)"; fail=1;;
      WORST) awk -v w="$rest" 'BEGIN{exit !(w <= 50)}' && say "peers agree on every aircraft (<= 50 m)" "PASS (worst $rest m)" \
               || { say "peers agree on every aircraft (<= 50 m)" "FAIL (worst $rest m)"; fail=1; };;
    esac
  done < "$OUT/mppos_check.txt"
fi
printf '  logs: %s/{host,client}.log\n' "$OUT"
[ "$fail" = 0 ] && echo "  MP-5 TWO-INSTANCE: PASS" || echo "  MP-5 TWO-INSTANCE: FAIL"
exit $fail
