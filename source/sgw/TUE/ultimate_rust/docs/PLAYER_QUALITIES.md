# Player qualities: quickness and stamina (PO 12-15)

Every player in the Ultimate game now has two ratings, **quickness** and **stamina**. Each runs from 0 to 1, and 0.5 is
the average club player. The ratings shape how she moves, which routes she chooses as a cutter, and how the screens
describe her.

- Code: `rust/crates/vu_sim/src/qualities.rs` (the ratings, the distribution, the mapping to the legs);
  `PlayerState::quick` / `endurance` / `quick_z()` / `endurance_z()` / `set_qualities()`;
  `Match::qualities`, `set_qualities()`, `rate_()`, `entry_qualities()`, `route_lean_()` (vu_sim match_).
- The flag: `Match::qualities`, off by default. The view's games turn it on (`vu_view` `input::setup_match`, so it covers
  practice, pickup and full matches, for human-chosen and computer players alike). With the flag off, every player is
  0.5 / 0.5 and keeps her kind's fixed legs, so the old port's corpus traces stay byte-identical.
- The average (0.5 / 0.5) is **today's average player**: the geometric mean of the old fixed kinds' legs over a team
  (shifty, quick x2, stamina x2, leaper, repeat sprinter). Nobody on the rosters had the plain default kind
  (6.0 m/s², 14 s, 14 s), and a first version anchored there cost about 2.4 points of completion (see Balance).
- Tests: `vu_sim/tests/player_qualities.rs` (fatigue curve, separation, long-route fade, split times, distribution),
  `vu_sim/tests/qualities_balance.rs` (flag off against flag on), `vu_view` `pick::tests::the_roster_shows_...` and
  `ui::record::qualities_cast_tests::old_recordings_load_with_average_qualities`.

## Where the numbers come from (read this first)

**Update PO 12-16:** real footage was measured since (docs/REAL_FOOTAGE_DATA.md, women's college play, tracked in field
metres). Nothing in this file's mapping was changed, but the footage says: players run over 4 m/s about 10-17 % of
live play (the computer's players about 56 %); runs peak at 4.5-7.5 m/s (p10-p90; the game's top speed 6.7-7.2 m/s
sits inside); a run lasts 3.3 s and 13 m at the median; from a standing start in play 5 m takes 1.70 s (fastest tenth
1.32 s) and 10 m 2.84 s (fastest tenth 2.46 s), slower than this game's average full-effort 1.22 / 1.94 s. Speed fading
over a point could not be measured. The defender's reaction lag is now 0.20 s (measured). Whether to slow the average
legs is left to the PO, because it moves the balance. **PO 12-16 (later): decided.** With the footage pace on (the
view's games) the legs come from `qualities::legs_fv` instead: a force-velocity start, 5.1 m/s^2 x 1.9^z (the average
5 m in 1.68 s, 10 m in 2.60 s all-out; quickness 0.15 / 0.95: 2.02 / 1.35 s over 5 m), braking 10.5 x 1.3^z, and the
fade from a 75 m store above a 4 m/s critical speed (estimates): docs/AI_MOVEMENT.md. The tables below are the legs
with the flag off.

**No measured data from this game's own sport was available.** There is no real Ultimate footage on this PC (the
reference folders hold only flight and racing sim material, and the video folder holds screen recordings of our own
games), and the drill PDFs used earlier are no longer on disk. So every number below is an **ESTIMATE**. Each one
comes from general sports-science and coaching values for field-sport players (football codes, hockey, court sports),
as I remember them from that literature, rounded, and not checked against a source during this work. Treat them as
plausible ranges, not as citations. The game's own numbers are then fixed so that **the average player (0.5 / 0.5)
moves like the average of today's players**. The game's balance is set around that player, and the PO asked that it
stay there.

| Quantity | Literature range (ESTIMATE) | In the game |
|---|---|---|
| 5 m from a standing start, club field-sport players | about 1.05-1.15 s (men), 1.15-1.25 s (women); elite about 1.0 s | 1.22 s average; 1.12 s (rating 0.85) to 1.35 s (0.15) |
| 10 m from a standing start | about 1.80-1.90 s (club men), 1.95-2.10 s (club women); elite 1.70-1.75 s | 1.94 s average; 1.84 s (0.85) to 2.07 s (0.15) |
| Spread of 10 m times within one squad | coefficient of variation about 3-4 % (SD about 0.06-0.08 s) | SD about 0.07 s (the rating SD 0.165 through the mapping) |
| Top speed | about 7.0-7.5 m/s (club women), 8-8.5 m/s (club men) | unchanged: 6.7-7.2 m/s (from before, not a quality) |
| Repeated-sprint decrement (6 x 20-40 m, about 20 s rest) | about 3-8 % (fit team-sport players), 10 % or more (unfit) | not modelled directly; see "fatigue" below |
| Speed loss within one fresh sprint of up to 40 m | small, a few per cent at most | 3-9 % at 40 m (see "limits") |
| Phosphocreatine recovery | half-time about 20-35 s, faster for aerobically fitter players; near full after 2-3 min | linear refill: 10 s from empty to full (average), 6.7-15 s by stamina |
| Visual reaction to an opponent's cut | about 0.20-0.30 s | 0.25 s in the tests (the defence model's own lag is the defence work's) |
| Rest between points in Ultimate | about 75-90 s, plus line changes | energy is full again at every pull (as before) |

## The ratings and their distribution

Each person has a quickness `q` and a stamina `e`. They are drawn once per person, from a deterministic hash of who she
is: her team, her shirt number, and a salt (0 for the two match rosters, or her pickup squad entry's own random `style`
+ 1 for a pickup crowd). So she has the same ratings every point and every session, and on every computer in a network
game. The draw never touches the match's random stream, so turning the flag on does not shift any other draw.

- `q = 0.5 + kind lean + 0.14 * n1`, `e = 0.5 + kind lean + 0.14 * (-0.1 * n1 + 0.995 * n2)`, where n1 and n2 are standard
  normals, clamped to 0.02..0.98.
- The kind's lean (`kind_bias`) follows the old fixed kinds, scaled down. Quickness, stamina: quick +0.14, -0.08;
  stamina -0.10, +0.16; repeat sprinter 0, +0.06; low centre of gravity +0.06, -0.04; leaper -0.10, -0.10. Each column
  sums to 0 over the five kinds, so a team's mean stays average. A "quick first step" player's quickness and a
  "stamina" player's stamina are never below 0.55 (`KIND_FLOOR`), so the kind label shown on screen never
  contradicts the ratings.
- Measured over the two match rosters (both lines) and 400 pickup crowds (5,628 players), from the
  `ratings_are_bell_shaped...` test:

| | mean | SD | beyond 0.15 / 0.85 | share by tenths 0.0-0.1 ... 0.9-1.0 (%) |
|---|---|---|---|---|
| quickness | 0.494 | 0.165 | 3.6 % | 1 3 8 17 21 24 15 7 2 1 |
| stamina | 0.510 | 0.169 | 4.1 % | 1 3 8 15 21 23 17 9 3 1 |

The correlation between the two is -0.20: mildly negative, as asked, but not forced. It comes from the kinds' leans and
a small negative noise term (fast-twitch sprinters tend to be the less enduring).

The screens use plain words. "Low" is under 0.25 and "high" over 0.75, which is about 1.5 SD, or some 7 % of players at
each end. "Below average" is 0.25-0.42, "average" is 0.42-0.58 and "above average" is 0.58-0.75. They also show five
bars (3 = average).

## What the ratings do

`z = 2 * (rating - 0.5)`, from -1 to 1. With the flag on, `PlayerState::set_qualities` sets the legs (the kind still
sets top speed and jump):

| Leg | Formula | z = -1 | average | z = +1 |
|---|---|---|---|---|
| acceleration (and the plant's burst: x1.6 for 0.6 s) | 7.0 x 1.4^qz m/s² | 5.0 | 7.0 | 9.8 |
| deceleration (x2.3 in the plant of a sharp cut) | 9.8 x 1.3^qz m/s² | 7.5 | 9.8 | 12.7 |
| hard running (over 80 % of top speed) from full to empty | 14 x 1.9^ez s | 7.4 | 14 | 26.6 |
| empty to full standing or walking (twice that jogging) | 10 / 1.5^ez s | 15 | 10 | 6.7 |

The averages are the old kinds' geometric means over a team, rounded (6.9 m/s², 9.8 m/s², 14.4 s, 10.1 s; the unit test
`the_average_player_has_todays_average_legs` checks this).

The old fixed kinds sit at the edges of these ranges. The old "quick" kind (9.0 m/s², 7 s) is about z +0.75 / -1.1,
and the old "stamina" kind (5.5 m/s², 32 s) is about z -0.7 / +1.3. The new kinds lean the same way but much less, so the crowd is
bell-shaped.

Fatigue works as before (`PlayerState::tire`). When energy runs out, top speed falls to 80 % and acceleration to 60 %
of fresh, in a straight line between full and empty. Energy is full again at each pull.

The AI's use of the ratings (flag on):

- **Movement** (both sides): every player's acceleration, plant, burst, fade and recovery come from her ratings. So a
  defender's closing speed, and how fast she turns after a cut, depend on her own quickness and her energy left.
  The defence model's reaction lag is in `defend_` / `seen_`, which belong to the parallel defence work. It can read
  `PlayerState::quick` / `quick_z()` after the merge. This branch does not touch those functions.
- **Route choice** (offence): `route_lean_` changes the chance of a deep cut (the play's base share: 0.3 in a
  vertical stack) by `0.12 x (stamina z - quickness z / 2) - 0.2 x (energy spent)`. A high-stamina player leans to the
  long route. A quick, short-winded or tired one leans to the short, sharp cut under. `cut_target_` scores each
  target `0.03 x (quickness z - stamina z) + 0.04 x (energy spent)` lower per metre away, so the same players pick the
  nearer spot. A covered cutter re-cuts instead of clearing out when her stamina is 0.6 or more and she has more than
  half her energy left. Before, only the "stamina" kind re-cut.

## What the tests measure (vu_sim/tests/player_qualities.rs, `--nocapture` prints these)

**Split times from a standstill** (top speed 6.95 m/s):

| quickness | 0.00 | 0.15 | 0.30 | 0.50 | 0.70 | 0.85 | 1.00 |
|---|---|---|---|---|---|---|---|
| acceleration (m/s²) | 5.00 | 5.53 | 6.12 | 7.00 | 8.01 | 8.86 | 9.80 |
| 5 m (s) | 1.42 | 1.35 | 1.29 | 1.22 | 1.16 | 1.12 | 1.07 |
| 10 m (s) | 2.14 | 2.07 | 2.02 | 1.94 | 1.88 | 1.84 | 1.80 |
| 20 m (s) | 3.62 | 3.55 | 3.49 | 3.42 | 3.36 | 3.32 | 3.28 |

**Separation within a couple of steps.** This is the gap to an average defender who starts 0.25 s after the cutter,
at 0.6 s (about two steps), 1.0 s and 1.5 s:

| | slow 0.15 | average | quick 0.85 |
|---|---|---|---|
| from a standstill | 0.59 / 0.84 / 0.88 m | 0.86 / 1.58 / 1.78 m | 1.20 / 2.30 / 2.49 m |
| plant and go (both jogging the fake's way at 3 m/s) | 1.21 / 1.50 / 1.46 m | 1.60 / 2.49 / 2.54 m | 2.08 / 3.23 / 3.27 m |

A quick cutter has 2-3 m on her defender within the first second. A slow one has little more than the defender's
reaction time (the extra gap a quick cutter gets over a slow one: about 1.5 m from a standstill, 1.7 m from a plant).

**Fatigue curve.** Speed in m/s, with energy in brackets, after N s of flat-out sprinting (quickness average):

| s | stamina 0.2 | 0.5 | 0.8 |
|---|---|---|---|
| 2 | 6.77 (0.87) | 6.83 (0.91) | 6.87 (0.94) |
| 5 | 6.34 (0.56) | 6.53 (0.70) | 6.67 (0.80) |
| 8 | 5.90 (0.24) | 6.24 (0.49) | 6.46 (0.65) |
| 12 | 5.56 (0.00) | 5.84 (0.20) | 6.19 (0.46) |
| 16 | 5.56 (0.00) | 5.56 (0.00) | 5.92 (0.26) |

The floor of 5.56 m/s is 80 % of top speed: at empty she can still run, but not hard. Recovery standing, from empty:
the 0.2-stamina player is full again after 12.8 s, the 0.8 one after 7.9 s. After 5 s, the first is at 0.38 and the
second at 0.62.

**The long-route fade.** A 40 m deep route from a standstill, against an average defender 0.25 s late. Both cutters
have the same top speed. Each figure is the gap at 5 / 10 / 20 / 30 / 40 m:

| | fresh | at 70 % energy (mid-point) |
|---|---|---|
| quick 0.85, stamina 0.15 | +2.44 / +2.43 / +2.21 / +1.83 / +1.29 m | +2.32 / +2.24 / +1.87 / +1.33 / +0.60 m |
| quick 0.40, stamina 0.85 | +1.55 / +1.56 / +1.62 / +1.77 / +2.00 m | +1.46 / +1.47 / +1.55 / +1.72 / +1.98 m |

The quick, short-winded cutter wins the first 10 m by about a metre. She then gives back 1.2-1.7 m, and by the end of
the route the enduring one is clearer.

## Saved files

The game saves no per-player ratings. They come back from who the player is. The one saved file that lists players,
a game recording's cast (`vu_view` `ui/record.rs`, the `VUG2` file), now stores `[number, height, lefty, quickness,
stamina]` for each player. An older recording, with three values per player, still loads, and its players show as
the average club player (0.5 / 0.5). The settings file is unchanged.

## The screen

The player pick ("CHOOSE YOUR PLAYER", for match, pickup and practice) has a panel listing every player who can be
taken, team by team, with the O and D lines in a match. Each row shows the player's quickness and stamina as five bars
and a word. A dot in a human's colour marks the player she points at or has taken. Picture:
`~/sgw/out/ult-defence-1215/qualities_roster.png` (offscreen render, `VU_PICK_TEST=match`, `VU_SHOT`, in a headless
cage).

## Balance

`vu_sim/tests/qualities_balance.rs`, `--ignored --release`: computer against computer, 8 seeds x 600 s of play per
mode, continuation cuts on as in the view's games, the same seeds with the flag off and on.

| | throws | completion | turnovers per point | holds | deep cuts per throw | points |
|---|---|---|---|---|---|---|
| match, off | 1269 | 91.9 % | 1.32 | 51.3 % | 0.98 | 78 |
| match, on | 1292 | 90.2 % | 2.07 | 54.1 % | 0.90 | 61 |
| pickup, off | 867 | 90.1 % | 1.76 | 57.1 % | 0.33 | 49 |
| pickup, on | 875 | 91.3 % | 1.27 | 63.3 % | 0.34 | 60 |

Completion stays within about 1.5 points of before, in opposite directions in the two modes. With about 1,000 throws
a mode, the standard error is about 0.8 points, so neither change is clearly real. Points in a match ran longer (61
points instead of 78 in the same time). With so few points per mode, the holds and turnovers per point move by
several points from run to run.

Two earlier versions were also measured, for comparison. With the average anchored at the plain default kind
(6.0 m/s², 14 s, 14 s), match completion fell to 89.4 % (pickup 88.8 %). That is why the anchor moved to today's
average. The same anchor with the route-choice changes turned off gave a match completion of 90.6 % (pickup 87.4 %).
So the route choice and the legs each cost about one point there.

The flag-off numbers shifted slightly between runs (match 1265 / 91.8 % / 79 points in the first run). The runs share
one process, with off and on matches in turn, so some process-global state seems to carry over between matches. The
corpus tests, which check flag-off parity, run each match on its own and stayed byte-identical.

## Limits and honest caveats

- Every literature number above is an estimate from memory of the general field-sport literature. None was measured
  for this game and none was checked against a source in this work. There was no Ultimate footage to calibrate from.
- The average player's 5 m and 10 m times (1.22 s and 1.94 s) sit at club women's / mixed level. The movement model
  uses constant acceleration up to top speed, while real sprinters accelerate hardest in the first steps.
- The single-sprint fade is stronger than physiology says for a fresh player: an average player loses about 6 % of top
  speed in 5 s of flat-out running. In the old model, energy drains from the first second of hard running. Within a
  point this stands in for the fatigue of repeated cuts, and it is the same for the average player as before. Making
  it realistic would change the game's balance.
- Recovery is linear and faster than measured phosphocreatine recovery (10 s from empty, where the literature gives
  half-times of 20-35 s). Again, this is today's average, kept. Only the spread (about +/-50 %) comes from the
  literature's fit-against-unfit ratio.
- Between points, energy is reset to full, as before. Real rest between points (75-90 s) restores most but not all of
  a hard point's sprint capacity.
- Top speed is not a quality. It stays the old random 93-100 % of 7.2 m/s, times the kind's factor. Quickness and top
  speed correlate in real players. That was not added here.
- A joined computer in a network game shows the ratings its own simulation gives each player. For the match rosters
  these are the host's, because the draw is deterministic by identity. For a pickup crowd they depend on the joiner
  having the same squad entries (`style`), which was not checked in this work.
