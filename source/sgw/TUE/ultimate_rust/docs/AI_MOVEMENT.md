# The computer's movement from real footage: when to run, the legs, the fade (PO 12-16)

PO decision 12-16: make the computer's game match real games. The computer's players ran almost all the time (over
4 m/s 56 % of live play), so cut, clear-out, continuation cut and reset could not be seen. The footage measured on 12-16
(docs/REAL_FOOTAGE_DATA.md, women's college play tracked in field metres, tag [S26]) says real players average
2.57 m/s, are over 4 m/s a tenth to a sixth of the time, and hold their spot, walk and jog between short runs.

- Code: `rust/crates/vu_sim/src/match_/pace.rs` (the pace of each move, the constants), `PlayerState::move_fv` /
  `tire` (the footage legs, `player_state.rs`), `qualities::legs_fv` (the legs from quickness and stamina), the run
  decisions in `p6_movement.rs` (stack, cut, defender) and one balance constant in `p5_possession.rs`.
- The switch: `Match::real_pace` (`set_real_pace`). The view's games turn it on (`vu_view` `input::setup_match`:
  practices' drills keep their own scripted movement, matches and pickup get the pace; everyone gets the legs).
  `VU_PACE=0` plays the old running, for before/after. Off (the default, the Godot port's traces), nothing changes:
  the corpora stay byte-identical.
- Tests: `vu_sim/tests/ai_movement.rs` (legs, fade, stop, AI play in the footage's bands); `defence_model.rs`
  `footage_comparison` (ignored; `DM_PACE=0` for the old running, `DM_DUMP=<csv>` writes every player 30 times a
  second for the tools); `balance_ai_matches` (ignored; `DM_PACE=1`, `DM_QUAL=1`, `DM_ONLY_MODEL=1`).
- Tools (repo `tools/`): `sim_footage.py` runs the footage's own analysis (ult-data-1216 `field.py` + `ana2.py`,
  the same smoothing, the same definitions) on the sim's dump; `NOISE=<m>` adds the tracker's position noise first.
  `sim_topview.py` draws the top-view traces below.

## 1. When to run (the computer's decisions)

Every step, after a computer player's goal is chosen and before her legs move her, she chooses a pace
(`Match::pace_`):

| move | what she does now | before |
|---|---|---|
| a run: a cut's legs, a race for the disc, a reaction to a throw | an effort drawn when the run starts, 0.85-1.0 of her top speed (`EFFORT_LO`); with the disc in the air all-out from a driving start (the plant's burst); when the run ends she **stops** (`PACE_SETTLE` 1.0 m/s) before her next move | full speed |
| a cut that was not thrown to, the cutter open | she **settles** in her space at a walk; **PO 12-17:** for her window only (0.8-1.4 s after her legs end), then her **continuation cut** (a plant and one more leg: deep after an under cut, on to the open side, or back under after a deep cut; `realism.rs` `cont2_`), and not thrown to again she clears for the next cutter | ran on at full speed |
| a clear-out | a **jog** (3.0 m/s), never a sprint | a sprint |
| the stack re-forming after a throw, a straggler | a **jog**, a stride only when far out of place (+0.05 m/s per metre beyond 5 m) | full speed |
| a person-to-person defender on her cutter | **follows at her cutter's pace** as she sees it (the defence model's picture) plus at most 0.5 m/s to close her gap (`goal_vel`, `FOLLOW_EXTRA`); sprints only more than 8 m off | full speed whenever 1.2 m off her spot |
| a defender on a cutter who walks or stands | keeps a **cushion of 1.8 m** (`CUSHION`, the footage's marking pairs) on the side her spot is; closes as the cutter runs | about 1.1 m |
| a zone defender out of her spot | a jog, a run beyond 2 m out (+0.8 m/s per metre) | full speed |
| the stack's cutters | **one at a time** (`CUTTERS_PACE` 1; an eager firefighter's team 2), not counting a continuation cut | two at a time |
| an under or across cut | a burst of at most 12 m from where she starts (`CUT_RUN_MAX`); deep cuts unchanged | the cut target wherever it was |

The cutters' targets, fakes, reads, continuation cuts, three-leg cuts and re-cuts are as before; only how fast she goes
between them and how many go at once changed. A human's own player runs as she is steered; her team-mates are the
computer's and get the pace.

**Pickup's throws (PO 12-17, `vu_sim` `match_/bundle.rs`).** In pickup the computer's thrower picks her receiver as
before, then throws a row of the throw bundle drawn uniformly from the 27 (every one 1/27 of the throws: the hammer,
the blade, the scoober and the floater as often as the flat backhand), the row's amount (bend, hook, bounce, speed,
arc) the one that gets there clearest; nothing clear, she looks again with the same throw and from stall 5 throws it
anyway. Her receivers run to where each flight comes down to catching height as for any throw (a hammer or a scoober
floats long and they track it; a quick flat one is thrown softer); every row is caught 85-96 % of the time in 100
computer games (docs/REAL_FOOTAGE_DATA.md section 8). A full game is as before (no hammers, scoobers or upside-down
backhands from the computer).

## 2. The legs (start, top speed, braking)

`PlayerState::move_fv` (every player, the human's too, when the flag is on): speeding up she pushes with
accel x (1 - v / top), the sprinter's force-velocity line, so a start eases into her stride as the footage's in-play
starts do; turning at speed keeps the full push. A jog's goal is stopped at an easy 3 m/s^2 (`FV_ARRIVE`); slowing from
a run (over 5 m/s) brakes at her full deceleration. `qualities::legs_fv`:

| | was | now | basis |
|---|---|---|---|
| push from a standstill, average (0.5) | 7.0 m/s^2, constant to top speed | **5.1 m/s^2, falling with speed** | [S26] in-play starts: 5 m 1.70 s, 10 m 2.84 s at the median |
| quickness spread (x X^z) | 1.4 | **1.9** | [S26] fastest tenth 1.32 s, slowest tenth 2.07 s over 5 m |
| braking, average | 9.8 m/s^2 | **10.5 m/s^2** (x 1.3^z; x `CUT_K` in a plant) | [S26] peak deceleration over 0.3 s: >= 9.3 median, 14.3 p90 |
| top speed | 6.7-7.2 m/s | unchanged | [S26] best 0.5 s per piece p90 5.9, run peaks p90 7.5 |

All-out from a standstill (`ai_movement` test; top speed 6.95 m/s):

| quickness | 0.15 | 0.30 | 0.50 | 0.70 | 0.85 | 0.95 |
|---|---|---|---|---|---|---|
| push (m/s^2) | 3.25 | 3.95 | 5.10 | 6.59 | 7.99 | 9.09 |
| 5 m (s) | 2.02 | 1.87 | **1.68** | 1.52 | 1.42 | **1.35** |
| 10 m (s) | 3.07 | 2.85 | **2.60** | 2.38 | 2.24 | 2.16 |
| old legs, 5 m / 10 m (s) | 1.35 / 2.07 | 1.29 / 2.02 | 1.22 / 1.94 | 1.16 / 1.88 | 1.12 / 1.84 | 1.09 / 1.82 |

The average player now starts like the footage's median in-play start; a high quickness (0.85-0.95) starts near its
fastest tenth over 5 m (1.32 s) and a little quicker over 10 m (2.16-2.24 s against 2.46 s: real fast starts seldom
keep accelerating in play). A low one (0.15) starts like its slowest tenth (2.07 s).

## 3. Stamina: the fade

**What the footage supports** (`tools/footage_fade.py` on the [S26] tracks): no player is
followed through a whole point, so the fade over a point cannot be measured. Within the 3-20 s track pieces:
- a player's next run peaks at **0.97-0.98 of her last** when it comes within 3 s (median, n 49); 1.07 after 3-6 s
  (n 13); 0.85 after 6-20 s (n 6, noise);
- a run's peak does **not** fall with the hard running (> 4 m/s) she did in the 10 s before it (n 56, correlation
  -0.04);
- no run stays over 4 m/s for more than 3.9 s (39 runs of 1.5 s or more; they end in deceleration, not a fade).

**The model** (`PlayerState::tire` with the footage legs): above her **critical speed** (4.0 m/s, the footage's "hard
running" line, x 1.08^z by stamina) she spends her anaerobic store, `FV_DPRIME` **75 m** of running above it (x 1.9^z);
below it she refills it, fastest standing, `FV_RECOVER` **40 s** from empty (/ 1.5^z). As before, top speed falls to
80 % and the push to 60 % at empty. The store's size is an **ESTIMATE** sized to the repeated-runs ratio above; the
refill is an **ESTIMATE** from the literature's phosphocreatine half-time (20-35 s). The old model (14 s of running
over 80 % of top to empty, a linear 10 s refill) is kept with the flag off.

| (average quickness, `ai_movement` test) | stamina 0.2 | 0.5 | 0.8 |
|---|---|---|---|
| flat out 4 s: speed (energy) | 6.57 (0.89) | 6.58 (0.94) | 6.58 (0.96) |
| 8 s | 6.50 (0.67) | 6.66 (0.79) | 6.76 (0.87) |
| 15 s | 6.03 (0.34) | 6.33 (0.56) | 6.55 (0.71) |
| 30 s | 5.56 (0.00) | 5.77 (0.15) | 6.14 (0.42) |

Six 4 s cuts back to back (2 s of jogging between): peaks 6.58, 6.56, 6.53, 6.51, 6.49, 6.47 m/s (the last 0.98 of the
first, as the footage's runs within 3 s); with 10 s of walking between, no drop. In AI play (person to person, 4 seeds x
300 s) a player's energy is 0.96 on average, 0.85 at the lowest tenth, never under 0.54; with the old running and
the old fade it was 0.75 on average and 0.28 at the lowest tenth (players spent a fifth of the time with their top
speed cut by 15-20 %, which no footage shows).

## 4. Before and after: the footage's numbers

`footage_comparison` (person to person, the defence model and the qualities on, live play, 4 seeds x 300 s), the dump
run through `tools/sim_footage.py` (the footage's own analysis: per track piece of up to 16 s, the same smoothing).
The footage's foot points carry tracking noise; the sim's do not. Peaks and decelerations measured through noise read
higher, so the last column adds 0.15 m of position noise to the sim before the same analysis (the footage: speeds good
to about +/-0.3 m/s). Medians, (p10-p90) where useful.

| quantity | real [S26] | before (old running) | after | after, with the tracker's noise |
|---|---|---|---|---|
| mean speed of a player | 2.57 (1.50-3.56) | 4.09 (2.03-5.18) | **2.81** (1.43-3.68) | 2.84 |
| share of time over 4 m/s | 10 % median, 17 % mean | 57 %, 54 % | **13 %, 17 %** | 16 %, 19 % |
| share of time under 1 m/s | 13 %, 17 % | 13 %, 21 % | 11 %, 20 % | 11 %, 19 % |
| best 0.5 s speed per piece | 4.5 (p90 5.9) | 6.58 (6.87) | **4.85** (6.08) | 4.88 (6.17) |
| peak of a run over 4 m/s | 5.6 (4.5-7.5) | 6.42 (5.44-6.83) | 5.11 (4.30-6.06) | **5.60** (4.84-6.74) |
| time over 4 m/s per run | 0.6 s (p90 2.2) | 1.47 (3.43) | 1.17 (2.53) | **0.73** (2.03) |
| a whole run, standing to standing | 3.3 s, 13.3 m | 3.57 s, 17.7 m | 4.20 s, 16.6 m | **3.87 s, 15.6 m** |
| 5 m from a standing start | 1.70 s (1.32-2.07) | 1.20 (1.07-1.53) | **1.60** (1.37-1.97) | 1.57 (1.33-1.93) |
| 10 m from a standing start | 2.84 s (2.46-3.57) | 2.10 (1.83-2.60) | **2.83** (2.30-3.43) | 2.77 (2.27-3.33) |
| speed gained in the first 0.5 s | 1.7 (0.5-3.1) | 3.45 (1.94-4.83) | **2.02** (1.14-2.94) | 2.10 |
| time to 90 % of the run's peak | 1.3 s (0.25-3.2) | 0.67 (0.43-1.47) | **1.47** (0.70-3.77) | 1.43 |
| peak deceleration (0.3 s) | 9.3 (5.9-14.3) | 13.0 (8.9-16.6) | 8.2 (4.3-13.6) | **9.6** (6.3-14.6) |
| marking pairs: opponents both slow, within 2.5 m | 1.76 m (1.13-2.78) | 0.72 (0.55-1.31) | 1.20 (0.55-1.95) | 1.24 |
| the same without the thrower and her mark | (not separable) | 1.11 | **1.79** | 1.76 |
| nearest opponent to a player over 3 m/s | 4.7 m | 2.32 | 1.74 | |

The test's own line (every player tick, no smoothing): mean 3.89 -> **2.70 m/s**, over 4 m/s 55.6 % -> **17.9 %**,
under 1 m/s 21.0 % -> 19.4 %.

Reading the table: the pace, the time running, the starts, the stops and the marking now sit at the footage's values.
Runs are still about a sixth longer (3.9-4.2 s, 16-17 m against 3.3 s, 13 m): a defender following her cutter rarely
drops under 1.5 m/s between two runs, so two moves count as one. The nearest opponent to a runner is closer than in the
footage (1.7 m against 4.7 m): the computer's defenders follow tighter while their cutter runs (and both teams' runners
are counted in the footage, with the zone possessions spread wider).

## 5. Balance

`balance_ai_matches`, AI against AI, the model and the qualities on as the view plays, 10 seeds x 300 s
(`DM_ONLY_MODEL=1 DM_QUAL=1`, `DM_PACE=1` for after). With about 500-800 throws a row the standard error of a
completion is 1.0-1.6 points.

| defence | | throws | completion | mean hold | turnovers /min | stalls | bites /min | points |
|---|---|---|---|---|---|---|---|---|
| each team's own (mostly zone) | before | 827 | 88.6 % | 2.02 s | 2.02 | 0 | 4.7 | 37 |
| | **after** | 816 | **90.9 %** | 2.09 s | 1.60 | 0 | 2.1 | 38 |
| person to person | before | 518 | 85.3 % | 3.96 s | 1.64 | 0 | 9.4 | 32 |
| | **after** | 474 | **86.7 %** | 4.22 s | 1.38 | 0 | 4.9 | 33 |

Against a zone the pace first made completion 93 % (receivers who walk and jog into the holes are easy to hit); the
thrower now takes a tighter window sooner there (`ZONE_NEED` 0.3 x the margin: 1.0 gave 93.2 %, 0.6 92.2 %, 0.3
90.9 %). Person to person is within its noise. Holds are a little longer (one cutter at a time; the footage's catch to
throw is 5.3 s at the median), no stalls in either, fewer bites (fewer cuts, so fewer fakes to bite on).

## 6. The pictures (`/home/user/sgw/out/ult-move-1216/`)

- `top_before.png` (`VU_PACE=0`) and `top_after.png`: three stretches of AI-against-AI play each, 8 s, seen from above
  (`tools/sim_topview.py` on the `footage_comparison` dumps `dump_before.csv` / `dump_after.csv`). Paths coloured by
  speed (grey under 2 m/s, blue 2-4, red over 4), the attack solid, the defence dotted, a dot every second; each
  attacker labelled with what she did in the window. Under each, the attackers' **timeline**: grey waiting in the
  stack, red cutting, orange clearing out, green the disc coming to her, black holding it; the bar's height is her
  speed.
- Before: nearly every path is red, the stack's bars are full height (the waiting players run as fast as the
  cutters), two or three cut at once and the clear-outs are sprints. After: one cutter at a time goes (red), the
  others wait at a walk or a jog (low grey bars), a cut ends in a stop, the cutter settles and then clears out at a
  jog (orange), the next cutter goes as the disc is caught (the continuation), and the stack jogs to its new spot
  after each throw (blue).

## Limits

- One women's college semifinal (elite college players, 166 s of tracked play); the game's average is a club player,
  who should be a little slower still. The fade over a whole point and the store's size are estimates; the footage
  shows no fade at all within its 3-20 s pieces.
- Runs are some 15-25 % longer than the footage's and the defenders follow runners closer than real ones; peaks and
  decelerations match only once the tracker's noise is put on the sim's paths (without it the sim's peaks are
  5.1 m/s against 5.6).
- With the energy rarely under 0.85 in play, the stamina rating now matters mostly on long runs and to the
  computer's route choice once a player is tired; a low-stamina player shows it less than with the old fade.
- Balance is AI against AI only; the human-steered game was not played by a person. A human's own player now has the
  footage legs too (slower off the mark than before, 5 m in 1.68 s at average quickness), as are her team-mates and
  her opponents.
- The practices (drills) keep their own scripted movement; their players have the footage legs, so a drill's timing
  (a defender's reach in the deep drills) is a little slower. The drill layouts were not touched.

## 7. Against a zone (PO 12-17, `vu_sim` `zonebeat.rs`; docs/REAL_FOOTAGE_DATA.md section 9)

A full game, the computer's offence against a zone (`Match::zonebeat`, `VU_ZONEBEAT=0` without; not pickup, not the
practices):
- the thrower swings across the cup once it is set round her (0.9 s held), takes the disc off the sideline toward the
  middle, looks up the seams (4-13 m on, not through the cup, 3 m of room) more on the catch of a swing, throws on
  within 2.5 s of a catch past the cup, resets with a swing (not the dump straight back) on the stall, keeps flat
  passes 1.6 m or more off a cup defender's reach, and goes deep only past the deep deep;
- a computer handler who swings or dumps cuts 7 m upfield into the hole on the throw's side at once (the give-and-go)
  and runs through the catch for the return;
- the zone's wings, middle and deep deep see the attackers a reaction late (`seen_`), as a person-to-person defender
  does, not where they are this instant; the cup sets round the swing's catcher 1.5 s after the catch (was 1.1 s).
Against any defence in a game, the deep pass needs the receiver a step clear and the throw-the-bundle gate a pass
with no defender in reach (the thrower holds 4.5 s against a person, was 3.7 s; the footage's median 5.3 s).
PO 12-17 ("YES"), a full game against either defence: the defence's once-per-pass stops (layouts, reaches, a
defender's try at the disc, the cup's blocks) scale with how open the pass was at the release (`zb_open_`: x1.2 for a
tight window, down to x0.05 at 0.8 s open), and the computer's thrower waits out a tight window until her count
reaches 6. With it the zone team wins 48 % (400 games), a game has 0.62-0.66 turnovers a point, completion 96 %, the
receiving team holds 72.5 %; the thrower holds 5.4 s against a person (the footage's median 5.3 s).
Pictures: `/home/user/sgw/out/zonebeat-1217/shots/` (a swing, then the seam pass, `VU_SHOT_ZONE`).

## 8. The end zone lines (PO 12-19, `vu_sim` `endzone.rs`)

PO 12-19: "a disc that hits the ground in the end zone must be brought back to the front end zone line by the offense
before the next throw. If a receiver runs out the back of the end zone, their defender does not follow them out of the
end zone." `Match::ez_rules` (the view's games and pickup; `VU_ENDZONE=0` without, `RS_EZ=0` in the realism harness;
off in `Match::new`, so the Godot port's traces are unchanged). The rules, WFDF Rules of Ultimate 2025-2028 (USA
Ultimate Official Rules 2026-27 where they agree):
- **13.11** (USAU 12.A): a turnover in the end zone the new offence *defends* (the usual case: a huck that lands, is
  dropped or is knocked down in the end zone the throwers attacked): the pivot where it lies, or the "goal line
  option", the nearest point on the goal line, by moving from the turnover spot (13.11.2, not reversible 13.11.3).
  The sim's offence, human or computer, always takes the goal line option (the PO's "must", and what teams do).
- **13.10**: a turnover in the end zone the new offence *attacks*: the pivot must be on the nearest goal line point.
- **13.7**: the turnover spot is where the disc stopped (or where the interceptor stopped, or the thrower stood on a
  stall-out); **2.4**: the goal line is part of the central zone, so the pivot is set on it (0.05 m on the field side).
- **13.8** (USAU 11.H): a disc out of bounds restarts on the nearest *central zone* point to where it went out (11.8),
  so out of the back or the side of an end zone: the goal line (the disc is fetched there, 11.9; the pivot exactly on
  the line).
- **14.3**: a player carried by her catch into the end zone she attacks without scoring (14.1) sets her pivot on the
  nearest goal line point: she jogs back before she may throw.
- **8.5 / 8.5.1.2**: after a turnover the offence moves "at walking pace or faster" to the disc and sets the pivot
  within 20 s in an end zone: the carrier jogs it up at `EZ_PACE` 3 m/s (her hands on the disc; the human's stick
  waits, a short stoppage), set at the line after `EZ_MAX` 20 s at the latest.
- **9.3.1** (USAU 15.C.2.a): the marker may count only once the pivot is set after a turnover: the old count is
  dropped at the turnover, no count during the fetch and carry, then "Stalling one" (`take_`).
- **7.10** (USAU 9.F.1): a pull that lands and stays in the receivers' end zone is played where it stops (no goal line
  option): unchanged. **7.11**: a pull rolling out of bounds from their end zone: the nearest central zone point.
- **11.2**: defenders are always in-bounds; a receiver out of bounds cannot catch (11.4). The computer's defenders (and
  the computer running a human's defender, "Computer runs my defender") keep their goal `EZ_KEEP` 0.5 m inside the
  lines and stop on a line rather than follow a receiver off the field; a defender playing a disc in the air that will
  come down in bounds may still run through the line for it. The computer's offence keeps its cuts inside the back
  lines while the disc is held or down (not the sidelines: with both teams held off the sidelines a game had 0.77
  turnovers a point against 0.64, 24 games; either alone 0.63-0.64). A human steering her own player may still run off.

The computer knows the lines: while the disc lies in an end zone the offence sets up from the goal line point (not
the disc), the defender on the fetcher waits a mark's distance downfield of that point (so the count starts as soon
as the pivot is set), and the zone sets around it.

## 9. The computer's throws in a game: placed, led, into space (PO 12-18 option C, PO 12-19; `vu_sim` `zonec.rs`)

PO 12-19, the rule for the computer's throwers in a full game (not pickup, not the practices; a human's throws and
movement untouched; `Match::zonec`, `VU_ZONEC=0` plays without):
- **Away from the defender**: the pass goes to the receiver's catch spot (where she will be, led along her run by the
  wind-up and the flight) on the side away from the nearest defender where that defender will be 0.5 s on: 1.0 m when
  she is within 2 m of it (inside the receiver's reach, no dive needed), 0.6 m within 3 m (the original's), never at
  the body with a defender at her.
- **Into space when she wins the footrace**: for each receiver the thrower looks 4, 7, 11 and 16 m along her run (or,
  she standing, away from her defender); a high floater goes to the spot when every defender's time to it (her
  distance less her reach at 0.85 of her top speed, after 0.25 s) beats the later of the disc's (wind-up and flight)
  and the receiver's by 0.6 s, and she gets there within 0.25 s of it coming down. Never past the mark (a break),
  never through a zone's cup; against a zone 4 m on at least and a deep one only past the deep deep (the zone's deep
  look). The receiver runs to where it comes down, as for any floater.
- **The forced throw**: from stall 6, if her best look is a tight window, she throws to the most open of her looks.
- Against a zone the deep look needs 1.5 s of margin and 12 m of room (was 0.8 s, 8 m).

Shares of the computer's catches (400 games, `zonebeat_acceptance`; before = 200 games without): against a person
defence thrown at the receiver (she moved under 1.5 m) 32.7 -> 31.8 %, led 66.7 -> 62.7 %, into space 0.6 -> 5.5 %;
against a zone 34.0 -> 33.0, 65.5 -> 61.6, 0.6 -> 5.4 %. Floaters are 22 % of a game's throws (was 12.5 %), inside the
realism band (5-35 %); no footage count of led or space throws exists (ESTIMATE). The game: hold 72.8 %, 0.60
turnovers a point, completion 96.3 %, the zone team 46 % (docs/REAL_FOOTAGE_DATA.md section 9, stage 4). The reset cut
by the dump (from stall 3) was tried and left out: the defenders follow a cutter too closely (section 4: 1.7 m to a
runner against the footage's 4.7 m) for it to open, and its passes were turned over 7-9 %.
