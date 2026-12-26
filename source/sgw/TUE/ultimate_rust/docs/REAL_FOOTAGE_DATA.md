# Real footage: measured data for the defender and the players' qualities (PO 12-16)

The defence model (docs/DEFENCE_MODEL.md) and the players' qualities (docs/PLAYER_QUALITIES.md) were built on 12-15
with literature estimates, because no Ultimate video was on this PC. The PO has since put real footage on the `rumi`
drive. This page measures from it what can be measured, says what could not, and lists which model constants changed.

Tags: **[S26]** measured in this session by automatic tracking of the 2026 semifinal (field metres); **[S26e]** this
session by eye; **[F25]** measured frame by frame by eye on the 2025 final in the 2026-11-15 session
(`rumi:261215/ultimate_re/cut_measure_261115/results.json`, re-read and re-used here, not re-measured); **[P]** the
2026-11-15 MediaPipe pose run (`rumi:261215/mocap/out/cut_a/pose.npz`), re-analysed here. BH = standing body height
(1 BH taken as 1.70 m).

## Summary: what changed in the model

| Constant (`vu_sim` `match_/defence.rs`) | Was (estimate) | Now | Change | Measured basis |
|---|---|---|---|---|
| `DM_LAG` (eyes-on reaction lag, the average player) | 0.25 s | **0.20 s** | -20 % | [F25] defender turns after a cutter's plant with the cutter in view: 0.15, 0.20, 0.20, 0.30, 0.35 s (n 5, median 0.20, mean 0.24, SD 0.08); marks answering a pivot or fake: median 0.20 s (0.0-0.3, n 8) |
| `DM_PRIOR_FAKE[0]` (a first move is a jab that is reversed) | 0.25 | **0.07** | -72 % | [S26] the game's own move classifier run on 821 tracked moves: 60 fakes (0.073, binomial SE 0.009; 0.059 with a 1.0 m/s move threshold) |
| `DM_PRIOR_FAKE[1]` (the move after a fake is again a fake) | 0.10 | **0.25** | x2.5 | [S26] 17 of 69 (0.25, SE 0.05; 0.18 with the 1.0 m/s threshold) |
| `DM_PRIOR_JAB` (how long a jab lasts) | 0.45 s | **0.33 s** | -27 % | [S26] jab length median 0.33 s (n 77; p10 0.17, p90 0.68) |

Kept, and now checked against footage: `DM_BITE` 0.6 x belief (the one clear bite [F25] cost 0.25 s more than an
eyes-on read, overrun 0.5-0.85 m; the model gives 0.25-0.45 s in play), the crouch (`CROUCH_DOWN_S` 0.15 s,
`CROUCH_UP_S` 0.4 s, hips down `CUT_DROP` 0.16 m: [P] 0.17-0.21 m, down in about 0.2 s, up in 0.4-0.7 s).

Kept because the footage cannot measure them: the looks (`DM_LOOK_EVERY`, `DM_LOOK_DISC_EVERY`, `DM_LOOK_FOR`), the
lag's spread with quickness and tiredness (`DM_LAG_QUICK`, `DM_LAG_TIRED`), `DM_COMMIT`, `BLIND_CARRY`, and every
quality constant (`qualities.rs`). Two findings about the qualities and the computer's running are reported below for
the PO to decide, because changing them moves the game's balance (see "For the PO").

The walking drills' set-up (`DM_MR_AT`, `DM_MR_SIDE`, `DM_MR_NEAR`, `DM_WD_AT`) was not touched (another work item owns
the drill layouts).

## Sources and method

Footage (read-only, `/run/media/user/rumi/261215/Videos/`):

| file | what | used for |
|---|---|---|
| `261031_UBC_Stanford_2026_semi_full.mp4` (1080p, 59.94 fps, 2 h 17 min) | women's college semifinal, broadcast; the main camera is a high fixed tower that pans and zooms | [S26] automatic tracking in field metres |
| `261031_UBC_Carleton_2025_final_full.mkv` (1440p, 59.95 fps, 3 h 13 min) | women's college final, ground-level broadcast close-ups | [F25] lags, bites, marks, positions; [P] posture; [S26e] checks |
| `*.en.vtt` | auto-captions | finding passages (below) |
| `261107_WUCC2026_..._universe_point.mp4` | AV1 video: neither OpenCV nor this PC's GStreamer has an AV1 decoder | not used |
| `obs_recordings_2026-11/` | screen recordings of our own game | not used (not gold) |

**Automatic tracking [S26].** Tools in `/home/user/sgw/out/ult-data-1216/tools/` (Python 3.12 with the
`rumi:261215/mocap/venv` packages, run in place: YOLO11m person detector with ByteTrack, OpenCV; offline, models from
`mocap/models/`, CPU only).
1. `track.py`: every second frame (30 fps) of a segment: person boxes with track ids, each box's shirt colour (white or
   maroon; referees and bench filtered out), and the camera's frame-to-frame homography from optical flow on all
   non-person pixels (the overlay masked).
2. `calib.py`: the image-to-field homography of one frame per segment, from the painted centre circle (its outline
   refined on the painted line's pixels), the halfway line and the near sideline. The circle is the stadium's
   football centre circle (radius 9.15 m); the Ultimate sidelines are the blue lines, 40 yd = 36.58 m apart. Check
   before use: with r 9.15 m and the near sideline only, a camera fit predicts the far sideline at y 330 px; it is
   painted at 328 px (r 8.07 m would have put it at 290 px). Two frames calibrated independently agree within 0.1 m.
   The other segments were calibrated by SIFT matching to a calibrated frame of the same tower camera
   (`matchcal.py`) and each was checked by drawing the field back on the picture; 4 of 12 candidate segments failed
   that check (wrong camera or too little overlap) and were dropped.
3. `field.py`: each player's foot point (bottom centre of her box) in metres; a 5-frame median and a 9-frame (0.3 s)
   moving average; velocity by central differences; tracks split where they jump (identity switches). Noise after
   smoothing: about 0.1 m across the picture, 0.2-0.3 m along the camera's line of sight; chaining the camera motion
   drifts by up to about 1 m after 8 s (picture `measure_P5930_k240.jpg`), which does not matter for speeds. Speeds
   are good to about +/-0.3 m/s; peak accelerations and decelerations are under-read by the 0.3 s smoothing.
4. `ana2.py` (speeds, bursts, split times, nearest opponent), `jabs.py` (the game's own `dm_track` move classifier,
   ported line for line: a move starts at >= 0.5 m/s, a turn of >= 45 deg starts a new one, a move reversed by
   >= 110 deg within 1.0 s is a jab), `ana.py` (plants with a near opponent, reaction-lag candidates), `strip.py`
   (crop strips to check events by eye), `annot.py` / `topview.py` (pictures).

Segments tracked [S26] (start s in the semifinal file, length): 1370.0 (16.7 s), 1391.6 (13.6), 1825 (20), 2093 (16),
1128 (16), 3575 (20), 1698 (16), 3975 (16), 5928 (16), 7588 (16): **166 s of live play, 144 player track pieces of
3 s or more, 180 runs over 4 m/s**. Three of them (1128, 1391.6, 1825) are zone possessions by the 2026-11-15 zone
count (`rumi:261215/ultimate_re/zone_measure_261115`); the rest are not on that list (person defence or unknown).
Both teams' players are counted (the camera does not show who has the disc).

**Captions.** The commentary is mostly about throws. Passages used: 00:37:17 ("uses her speed to get deep... runs there
faster than the other player and then uses body position"), 01:07:30 ("a very tired looking [player] walking back"
after a 40 s point), 01:59:10 ("so fast in that space, just turning, steps ahead of the defenders"), 02:07:29 (a disc
"coming over the back of your head... really difficult to read"). They agree with the measurements below but give no
numbers.

## 1. Reaction lag

**[F25], by eye, 30-60 fps, from the cutter's plant to the defender's visible turn** (each +/-0.03-0.1 s):

| t (s, 2025 final) | situation | defender's eyes | lag (s) |
|---|---|---|---|
| 2533.65 | joint sideways slide, cutter reverses (60 fps) | between cutter and disc, head turning | 0.15 (0.12-0.20) |
| 6500.1 | handler defender on a reset cut | square to the cutter, facing her | 0.20 (0.1-0.3) |
| 575.8 | in-cut, defender on the hip | on the cutter, still running the old way | 0.20 (0.15-0.25) |
| 6734.3 | one-step lean cut | running the old way, eyes on the disc | 0.30 (0.25-0.35) |
| 7440.6 | restart after a stoppage, defender flat-footed | on the disc | 0.35 (0.3-0.4) |
| 7906.7 | joint run toward the thrower, cutter plants | on the disc and thrower while trailing | **0.45 (bitten)** |
| 7473.9 | give-and-go: the thrower's mark turns with her | face to face | 0.0-0.1 |

- Eyes-on reads, no bite (first five): **median 0.20 s, mean 0.24 s, SD 0.08 s, n 5**. The slide case (no braking
  needed) is the purest perception-to-action time, 0.15 s. Eyes on the cutter (facing her or watching her from
  the hip): 0.15-0.20 s (n 3, plus the give-and-go mark at 0.0-0.1); eyes on the disc: 0.30-0.35 s (n 2), 0.45 s
  with the bite.
- Marks answering a thrower's pivot or fake [F25]: median 0.2 s (0.0-0.3, n 8).
- In the model `DM_LAG` is the time until her goal turns; her braking comes after it. With 0.20 s the sim test gives
  0.208 s (eyes on), quickness 0.85 / 0.5 / 0.15: 0.183 / 0.208 / 0.225 s, and the visible turn of a running defender
  adds her braking (5 m/s to the other way: 0.25 s crouched), so a defender running beside a cutter turns about
  0.4-0.45 s after the plant, like the running cases above.
- With her back turned the model adds the time to notice (sim: watching the thrower 0.6 s -> follows after 0.95 s,
  1.0 s -> 1.33 s). The footage has no case of a defender with her back fully to a cutting cutter, so this part stays
  an estimate.
- [S26] Automatic lag from the tracks was tried (velocity zero-crossings and response onsets of the nearest opponent at
  each plant) and **failed**: of 4 candidates checked by eye, 3 were a thrower and her mark (`lag_candidates_rejected_
  thrower_mark.jpg`); in the wide shot the depth noise and two players reversing together on the throw swamp a 0.2 s
  lag. No [S26] lag value is used.

## 2. Looks: where a defender's head is

**Could not be measured.** The tower camera shows heads about 8 px tall; the ground-level close-ups of the final follow
the disc, mostly from behind the players, and the pose model's head yaw is unreliable on a turning, running body.
There is no clip in which a defender's head can be followed for several seconds together with her cutter and the
thrower. What can be said [F25]: in 5 of 13 defender cases (all deep trails) the defender runs on the cutter's hip
(0.3-0.5 BH) with her head turned back over her shoulder at the disc, i.e. the back of her head to the cutter's
running line but the cutter in the edge of her view; in those trails the separation at the catch stayed 0-0.5 BH. In
the slide case she "looks between the cutter and the disc, head turning". `DM_LOOK_EVERY` (0.7-1.3 s),
`DM_LOOK_DISC_EVERY` (1.2-2.2 s) and `DM_LOOK_FOR` (0.35 s) stay estimates. In AI play the model's defenders have their
back to their cutter 12.5-12.8 % of the time (balance below).

## 3. Anticipation: fakes, bites, separation, marking distance

**How often a move is a fake [S26]** (the model's own classifier on real tracks):

| | moves | fakes | share | with a 1.0 m/s move threshold |
|---|---|---|---|---|
| a first move | 821 | 60 | **0.073** | 0.059 (n 849) |
| the move after a fake | 69 | 17 | **0.25** | 0.18 (n 49) |
| person-defence segments only | 560 / 38 | 36 / 8 | 0.064 / 0.21 | |

Jab (fake) length: **median 0.33 s**, mean 0.39, p10 0.17, p90 0.68 s (n 77). Jabs under about 0.15 s are smoothed away
by the tracking, so very quick jab steps are under-counted. Both teams are counted; a defender who mirrors a jab also
makes one. In AI play the computer's cutters fake 4.5 % of their moves (old constants) - close to the real 6-7 %.

**Bites [F25]:** 2 of the 3 measured plants bit: one partly (she kept sliding the old way 0.15 s, 0.2-0.3 BH), one
fully (0.45 s, overran 0.3-0.5 BH = 0.5-0.85 m, came out level with the cutter on the wrong side, then turned, slowed
and squared up to the disc). Bite cost beyond an eyes-on read: about 0.25 s (n 1). The model: 0.6 s x belief, 0.25-
0.45 s in play; kept.

**Separation [F25]:** after a plant (with or without a bite) the cutter is 1-1.5 BH (1.7-2.6 m) clear within about 1 s
and 1.5-2 BH (2.6-3.4 m) within 2 s (2533: overlapping at 0.5 s, 0.3-0.5 BH at 0.9 s, 1.0 at 1.35 s, 1.3-1.5 at 1.65 s,
1.5-2.0 at 2.0-2.3 s). Tight deep trails without a plant: 0-0.5 BH at the catch (6 cases). [S26] plants with an
opponent within 3 m, separation change in the next 1 s: after a move under 1 s (a jab) median +0.06 m (n 9), after a
longer move +0.17 m (n 5) - too few and mixed with throwers and marks; first move against after-a-fake could not be
told apart.

**Marking distance:**

| | measure | median | spread | n |
|---|---|---|---|---|
| [F25] defender on a cutter before the cut | same-frame lateral separation | 0.5 BH (0.85 m) | 0.3-3 BH; on the hip 0.3-0.5 BH most common, deep-side defenders 1.5-3 BH ahead | 13 |
| [S26] opponents staying within 4 m of each other (>= 70 % of >= 1.5 s) | foot point to foot point | 1.76 m | p10 1.13, p90 2.78 m; within a pair p10 1.22 / p90 2.64 m; pair lasts median 2.9 s | 31 pairs |
| [S26] nearest opponent to a player running > 3 m/s | foot to foot | 4.7 m (person) / 4.5 m (zone) | p10 1.6, p90 13.0 m | 3454 / 1367 samples |
| [F25] the thrower's mark | torso to torso | 0.38 BH (0.65 m) | 0.2-0.75 BH | 12 |
| sim, AI play, old constants: nearest opponent to a player running > 3 m/s | | 2.34 m | p10 0.88, p90 5.44 m | |

## 4. Quickness and stamina [S26]

| quantity | median | spread | n |
|---|---|---|---|
| mean speed of a player in live play | 2.57 m/s | p10 1.50, p90 3.56 | 144 track pieces |
| share of a player's time over 4 m/s | 10 % | mean 17 %, p90 39 % | 144 |
| share of a player's time under 1 m/s | 13 % | mean 17 %, p90 36 % | 144 |
| best 0.5 s speed in a track piece (3-20 s) | 4.5 m/s | p90 5.9, max 7.8 | 144 |
| peak of a run over 4 m/s | 5.6 m/s | p10 4.5, **p90 7.5** | 180 |
| time over 4 m/s per run | 0.6 s | p90 2.2, max 3.9 s | 180 |
| a whole run, standing (< 1.5 m/s) to standing | 3.3 s, 13.3 m | 1.6-6.3 s; 7.6-21.8 m (p10-p90) | 67 |
| 5 m from a standing start (< 1 m/s) in play | 1.70 s | **fastest tenth 1.32 s**, p90 2.07 | 115 |
| 10 m from a standing start in play | 2.84 s | **fastest tenth 2.46 s**, p90 3.57 | 98 |
| speed gained in the first 0.5 s | 1.7 m/s | p10 0.5, p90 3.1 | 117 |
| time to 90 % of the run's peak | 1.3 s | p10 0.25, p90 3.2 | 127 |
| peak deceleration (0.3 s average; a lower bound) | 9.3 m/s^2 | p10 5.9, p90 14.3 | 95 |

[F25] for the details the tracking cannot resolve: the plant takes 0.13-0.30 s (1-2 steps); from push-off to full
stride 0.35-0.7 s; 4.4-4.8 steps/s at full speed, about 0.1 s on the ground per step; between cuts cutters jog or walk
1-3 s, and stand 1-2 s in a low wide stance; a cutter can stall about 3 s under a defender's hand-check.

**Not measurable:** how speed fades over a point (the camera cuts away every 10-40 s and the tracker loses players, so
no player is followed through a whole point; the only hint is the commentary on a tired player after a long point);
the split of routes and cut lengths by position (handler or cutter: the disc is not tracked, so roles are unknown).

**Compared with the game** (AI against AI, person to person, the model and the qualities on, live play,
`footage_comparison` test; 4 seeds x 300 s):

| | real [S26] | sim, old constants | sim, new constants |
|---|---|---|---|
| mean speed | 2.57 m/s (per player, median) | 3.91 m/s | 3.89 m/s |
| time over 4 m/s | 10 % median, 17 % mean | 56.1 % | 55.6 % |
| time under 1 m/s | 13 % median, 17 % mean | 21.4 % | 21.0 % |
| peaks of runs over 4 m/s | median 5.6, p90 7.5 m/s | median 6.40, p90 6.85, max 8.0 | median 6.40, p90 6.85, max 8.0 |
| nearest opponent to a runner (> 3 m/s) | median 4.7 m | 2.34 m | 2.32 m |
| fakes among the cutters' moves | 6-7 % | 4.5 % | 4.1 % |

The game's average player (5 m in 1.22 s, 10 m in 1.94 s from a standstill at full effort) is quicker off the mark
than even the fastest tenth of the real players' in-game starts (1.32 s / 2.46 s; part of the gap is the tracking's
smoothing, about 0.1 s, and real starts are seldom all-out). Real players run over 4 m/s about a tenth to a sixth of
the time; the computer's players about half. Real runs reach a wider range of peaks (4.5-7.5 m/s) where the computer's
are bunched at 6.4-6.9 m/s.

## 5. Posture at the cut [P]

The 2533 s cut of the 2025 final, both players posed in MediaPipe (`posture_cut_2533.png`, overlay
`posture_cut_2533_overlay.png`; 30 fps, 4.5 s):

| | upright running | at the plant |
|---|---|---|
| hip height / leg length, cutter | 0.95-1.0 | 0.74-0.85 (lunge slide), lowest 0.74 |
| hip height / leg length, defender | 0.95-1.05 | 0.70-0.80 at her own turn 0.6-0.8 s later |
| knee flexion (deeper knee) | 10-30 deg | 60-100 deg |
| trunk lean from vertical | 5-15 deg | up to 55 deg (cutter, toward the new direction) |

Hip drop 20-25 % of the leg, about 0.17-0.21 m for a 0.85 m leg (MediaPipe's metric scale is approximate); the drop
takes about 0.2 s and the recovery 0.4-0.7 s. [F25] marks: knees moderate to deep, 4 of 13 in a deep crouch with the
torso about 45 deg forward. n = 2 players in one cut, so the game's values (hips down 0.16 m, 0.15 s down, 0.4 s up)
are left as they are: they sit inside the measured range.

## 6. Throwers and cutters' distances, release times

- [F25] catch to throw: median 5.3 s (1.8-10.3 s, n 7); the thrower changes the disc's position 1.15 times a second
  (0.8-1.7), 2-6 fakes a hold (median 3.5); the mark is set 0.75 s after the catch (0.4-0.9, n 6), at 0.38 BH.
- Zone possessions of the 2026 semifinal (2026-11-15 zone count, 12 possessions, about 209 throws): about 80 % swings
  and dumps gaining about 0 m, one every 3-4 s; the first breaking throw a pop of 6-10 m (5 of 12), over the top
  12-20 m (3 of 12) or around 6-10 m (3 of 12); the next throw within 1-3 s, 5-12 m forward.
- **Not measured:** the cutter-to-thrower distance at each throw in person-defence play. The disc is not tracked, and
  the automatic thrower-and-mark detection found only 10 holds (their boxes merge in the wide shot). The drill
  distances are not changed here in any case (another work item).

## Checks after the change

- `cargo test -p vu_sim --features match --test defence_model`: all 6 pass. Printed: eyes-on lag 0.208 s (4 seeds);
  back turned 0.6 / 1.0 s -> follows after 0.95-0.97 / 1.33-1.34 s (eyes on 0.26-0.27 s); quickness 0.85 / 0.5 / 0.15:
  0.183 / 0.208 / 0.225 s; a receiver who fakes the same way every time is read (lanes 32.5, 20.4, 13.6 ... 8.0 deg,
  read fake 0.97, jab 0.51 s); the acceptance test (four real walks, then a 0.45 s jab): bites in 4 of 4, pass caught
  4 of 4 (belief real 0.66, was 0.65); crouch unchanged (0.250 / 0.275 s).
- The tests' thresholds are written in terms of `DM_LAG`, so no expected number had to be edited; the doc's printed
  numbers (DEFENCE_MODEL.md) were updated.
- `--test walk_drills`: 2 of 2 pass. All `vu_sim --features match` tests: 38 pass, 0 fail. `vu_view` tests: 204 of 204
  pass after one test fix: `e2e_pads::dpad::first_person_the_left_stick_aims_and_a_head_turn_locks_again` failed
  with the new constants (with the old ones it passed). Its check "turned away, the view locks again when anyone is
  lockable" counted receivers at huck length, which the view's lock (`look_lock`, PO 12-15) never takes; with the new
  lag the only open receivers in that scene were deep ones. The check now counts receivers as `look_lock` does, so in
  this scene it no longer asserts a lock (no game code changed).
- Balance (AI against AI, release; old = `VU_DEF_MODEL` off, i.e. the glued defender):

| run | defence | model | throws | completion | mean hold | bites /min | looks /min | back to her cutter |
|---|---|---|---|---|---|---|---|---|
| 10 seeds x 300 s, qualities off | each team's own (mostly zone) | old (glued) | 808 | 89.2 % | 2.10 s | - | - | - |
| | | 12-15 model | 832 | 89.5 % | 2.07 s | 4.5 | 16.3 | 11.8 % |
| | | **measured constants** | 830 | 89.6 % | 2.09 s | 4.2 | 16.2 | 12.4 % |
| | person to person | old | 482 | 86.7 % | 4.11 s | - | - | - |
| | | 12-15 model | 523 | 86.6 % | 3.92 s | 8.7 | 16.7 | 12.9 % |
| | | **measured constants** | 502 | 86.9 % | 3.89 s | 8.5 | 16.4 | 12.0 % |
| 8 seeds x 300 s, qualities on (as the view plays) | each team's own | old | 660 | 90.5 % | 2.03 s | - | - | - |
| | | 12-15 model | | 91.6 % | 2.19 s | | | |
| | | **measured constants** | 645 | 88.4 % | 2.10 s | 5.0 | 15.7 | 10.3 % |
| | person to person | old | 380 | 85.3 % | 4.36 s | - | - | - |
| | | 12-15 model | about 380 | 86.6 % | 4.17 s | 9.2 | | 12.6 % |
| | | **measured constants** | 418 | 86.4 % | 3.91 s | 9.3 | 16.1 | 11.6 % |

The 12-15 rows are from DEFENCE_MODEL.md. With about 400-800 throws a row the standard error of a completion is about
1.2-1.8 points. Everything is within that except the zone-default games with the qualities on, 88.4 % against 91.6 %
(about 2.5 standard errors). A run with nearly the same constants (priors 0.08 / 0.24 instead of 0.07 / 0.25, the
same lag) gave 90.2 % there, so a good part of that gap is the matches' chaos (any change reshuffles every later
throw); the changed constants act on defenders guarding a person, and the person-to-person rows did not move. The computer's cutters, whose fakes the lower prior makes the defenders believe
less, fake about 4 % of their moves, so bites per minute hardly changed.

## Pictures (`/home/user/sgw/out/ult-data-1216/pics/`)

- `calibration_circle_1370.jpg`: the field drawn back on the semifinal from the centre-circle calibration.
- `calibration_transfer_4segments.jpg`: four segments calibrated by matching to it, the field drawn back.
- `measure_T1825_k300.jpg`, `measure_P5930_k240.jpg`: a tracked frame, every player's box with her speed (m/s), the
  field lines and a 5 m grid.
- `top_S1370.png`, `top_P5930.png`: the tracked runs from above, in field metres.
- `posture_cut_2533.png`, `posture_cut_2533_overlay.png`: hip height, knee and trunk through a cut.
- `lag_candidates_rejected_thrower_mark.jpg`: why the automatic lag failed (thrower-and-mark pairs).

## For the PO

1. The computer's players run hard about half the time; real players about a tenth to a sixth, with jogging, walking
   and standing between short runs (a run over 4 m/s lasts 0.6 s at the median, a whole run 3.3 s and 13 m). This is
   the AI's choice of when to run, not the defender model; changing it changes the game's pace and balance.
2. The game's average legs are quicker off the mark than the measured in-game starts. Lowering `ACCEL_AVG` would make
   every player slower and move the balance, which the PO asked to keep at today's average.
Neither was changed here. **Update PO 12-16 (later):** the PO decided both: docs/AI_MOVEMENT.md (the computer's pace
and legs from these numbers, before/after tables, the fade).

## 7. The computer's movement against these numbers (PO 12-16, docs/AI_MOVEMENT.md)

The PO then asked for the computer's game to match: the computer now chooses walks, jogs, stops and short runs (one
cutter at a time, clear-outs at a jog, defenders at their cutter's pace and 1.8 m off a standing one), and every
player has legs re-anchored on the in-play starts above. `footage_comparison` before -> after (the footage's own
analysis on the sim, `tools/sim_footage.py`): mean speed 4.09 -> 2.81 m/s (real 2.57); over 4 m/s 57 % -> 13 % of the
time (real 10 %); 5 m / 10 m from a standing start 1.20 / 2.10 -> 1.60 / 2.83 s (real 1.70 / 2.84); a defender on a
slow cutter 1.11 -> 1.79 m (real 1.76); run peaks 6.42 -> 5.11 m/s, 5.60 with the tracker's noise added (real 5.6).
Repeated runs of one player (`tools/footage_fade.py`): the next run within 3 s peaks at 0.97-0.98 of the last
(n 49); a run's peak does not fall with the hard running of the 10 s before it (n 56, r -0.04).

## Honest limits

- Lag rests on 5 eyes-on cases (+1 bite, +1 give-and-go) measured by eye, all from one game; the automatic attempt gave
  nothing usable. The facing / back-turned split has n 2-3 per side.
- The looks (glances) could not be measured at all.
- The fake rates come from a classifier on smoothed tracks of both teams in 166 s of play from one game; very short
  jab steps are lost in the smoothing, and both the first-move and after-fake shares move by 0.01-0.07 with the move
  threshold.
- Speeds and distances are foot-point positions: good across the picture, noisier along the line of sight; the
  camera chain drifts up to about 1 m in 8 s; identity switches leave a few impossible peaks (max 10.3 m/s), so p90
  is quoted for top speed rather than the maximum.
- Three of the ten tracked segments are zone possessions; roles (thrower, cutter, defender) are not known per player.
- One women's college game (2026) and one women's college final (2025): elite college players, not average club
  players. The game's average is club level, so real club players should be a little slower and react a little later
  than these numbers.

## 8. Turnovers, hammers, continuation cuts, jump balls, floaters (PO 12-17)

PO 12-17: "in TUE there should be few hammers in pickup and none in the game. Game has far too many turnovers, compared
to real life. I still don't see continuation cuts in game"; "a jump ball should be 50/50 or so - it's likely the
receiver has position, but it's easier to knock a disc away than to catch it"; "no floaters thrown into space ... a
standard dump throw, where the receiver is expected to run up to the disc. Also used for deep throws if a receiver is
alone ... if you throw somebody a dagger at close range, they're likely to not have enough time to react and catch it".
Code: `vu_sim` `match_/realism.rs`, all behind `Match::realism_1217` (the view's games set it in `setup_match`;
`VU_REALISM=0` plays without, for before/after; the Godot port's traces leave it off and are unchanged).

### What the footage says

| measure | footage | source |
|---|---|---|
| hammers | 3 of 340 throws (0.9 %); overheads of any kind at most 11 (3.2 %: 3 hammers, 8 "unclear overhead") | the 2025 final's throw count, 344 throws labelled one by one (`rumi:261215/ultimate_re/throw_count_261125/labels_final.json`, `tally.py`), 4 of them pulls |
| | none in 55 (one blade) | the 2026 semifinal's 61 labelled throws (6 pulls) |
| turnovers | 39 in the first half (14 points, 8-6): **2.8 per point**; 13 of them blocks (**a third**) | the 2026 semifinal's commentary at 01:24:25 ("39 turnovers in total in that first half. 13 blocks"); Rockford, windy ("the wind has not been consistent ... a random gust") |
| throws per zone possession | about 17 (209 throws in 12 possessions) | the 2026-11-15 zone count |
| second cuts (continuation) | 7 of 152 tracked runs (**4.6 %**), 0.31 per player-minute; 1.9 s from the end of the first run, turning 137 degrees (medians) | [S26] tracks, `tools/footage_recuts.py footage`: a run over 4 m/s for 0.3 s or more, a second cut = the same player's next run within 3 s, 60 degrees or more off; both teams |
| jump balls | **not countable**: the disc is not tracked, the labels note no contests, the commentary names a few knock-downs and interceptions ("knock it to the turf", "intercepted") but no count | |
| floaters | **not countable**: the throw count had no floater label; flik: "Being able to throw into space for a receiver to run onto is critical ... get the disc to sit into space for someone to run onto" (Drills, "Archery") | |

Limits: one windy elite women's college semifinal and one final; the game's players are club strength, its full game
has a light wind (1-3 mph four times in five). So the game's targets are bands, ESTIMATES built on these numbers and
on club play's usual figures (completion 90 % and more, the receiving team holding 60-80 % of points): a full game
0.6-1.1 turnovers a point, completion 93 % or more, the receiving team holding 60-85 %, and the defence's share of the
turnovers well down from four in five toward the footage's third.

### What made the turnovers: the defence's stops were drawn every step

Before (100 seeded games, the computer on both sides, set up as the view sets them up; tests/realism_stats.rs): 79 % of
the game's turnovers were the defence's (blocks 0.63, interceptions 0.30, hand blocks 0.09, cup blocks 0.02 per
point), against the footage's third. Of the defenders' stops (24 games, by how), 40 % were layouts, 24 % a defender
"at the disc", 18 % reaches for a disc going by. Each was a random draw made EVERY STEP (60 a second) while the disc
was near a defender: a layout 2.5 % a step (7.5 % near the goal line or on a big point), a reach 10 %, a defender
within her reach of the disc 6 %, so one pass passing a defender gave her 10-30 draws and the odds compounded to
30-80 %. A dive or a reach is one decision. With the flag each defender decides once per pass (`D_LAYOUT_ONCE` 0.10,
times the big point's 3 up to 0.35, less the further she has to go; `D_STRETCH_ONCE` 0.10 with the original's reach
and trailing factors; `D_CATCHER_ONCE` 0.10 within her reach but not sure of it; a disc within `DEF_SURE` 0.45 m of
her block reach is still hers). Of her stops she catches `INT_SHARE` 0.1, and 0.35 of a slow disc at her chest (was
0.2 and 0.85): knocking a disc away is easier than catching it.

The other changes below move the turnovers too: no hammers (their drops and the cup's stops), the jump ball, the
dagger made a floater, and the floater kept away from a zone's cup (a soft throw rising slowly past the cup around the
thrower was the cup's to block: in a trial with dump floaters against the zone too, cup blocks went from 0.02 to 0.10
a point).

### The changes

- **Hammers** (`ai_hammer_ok_`, `ttb_hammer_filter_`): a full game, the computer never throws an inverted overhead
  (hammer, scoober, upside-down backhand; the throw bundle's rows included, `hammer_lb` too: it is thrown as a hammer);
  a pass over the cup or the mark becomes a blade close in, the cloud within its range, else a high release, and the
  thrower weighs the pass over the top 2 less (`OVER_NO_HAMMER`), so she swings instead. Pickup: a handler, when the
  flat throws are shut, the cup is in the way or the wind is over 3 m/s, `PICKUP_HAMMER` 0.35 of those times. Pickup's
  showboating no longer cycles through every row (it threw the least-used row, a hammer 1 throw in 6). **Pickup
  superseded the same day** (PO 12-17, later: the whole bundle, below): the full game keeps all of this. The human
  throws whatever she likes (D-pad up); the assisted throw (A) was never a hammer.
- **Jump balls** (`contest_`): a receiver and a defender both at the disc (the defender within `CONTEST_REACH` 1.3 m,
  her block reach). The receiver's chance: 0.55, plus position (who is nearer the disc, +-0.25), reach (height, jump
  and arm, +-0.15, for a disc above the shoulders), the jump's timing (+-0.08: up as it comes, the other not), quickness
  (+-0.1), a trailing defender (+0.1), less up to 0.12 for a fast disc; 0.1-0.9. A defender who wins knocks it away,
  or catches it 0.15 of the time (+0.12 at her chest and slow, halved above her head or fast; at most 0.3). Both hands
  on it at once (a near-even contest, 4 %): the offence's (WFDF rules: simultaneous possession stays with the
  offence). Replaces, with the flag, "the nearer has it", the overheads' crowd share and the trailing defender's bid.
  The same in pickup and in the drills (in a drill the rep ends either way, so her catch is a knock-away there).
- **The continuation cut** (`cont2_`): a cutter whose cut is run and who is not thrown to within her window (0.8-1.4 s
  after her legs end, the thrower still holding) plants and cuts again: after an under cut deep (half the time, 26 m
  beyond the disc) or on to the open side (8 m downfield, 11 m across), after a deep cut back under on the open side
  (10 m, 6 m across); then, not thrown to again, she clears for the next cutter (one cutter at a time, so the next goes
  as she clears). Before, an open cutter stood in her space at a walk until thrown to (the 12-16 pace), so the stack
  waited. The 12-14 next-cutter continuation (timed to the catch) and the give-and-go are as they were.
- **Floaters** (`float_plan_`, `undagger_`): the computer's flat pass becomes a floater to a spot in space the receiver
  runs up to: a dump or reset (behind the disc, or the stall's safe swing; 0.35 of them, the receiver's defender 2 m
  or more off, not against a zone), aimed 3 m off the receiver away from her defender; a deep pass (40 m or more) to a
  receiver alone (no defender within 7 m of the spot), aimed 3 m on along her run; and any pass whose flat flight
  would be shorter than her reaction (`DM_LAG` 0.20 s, the footage) and hands (`CATCH_PREP` 0.25 s, an ESTIMATE): the
  dagger, thrown soft to the same spot. A dagger a receiver gets anyway (a human's) is dropped up to half the time
  (`DROP_DAGGER`, falling to none at 0.45 s). The receiver runs to where the disc can be caught as before
  (`catch_spot_`); the defence model reacts as before. Shares are ESTIMATES (no floater count in the footage).
- **Measured constants untouched**: `DM_LAG` 0.20 s, `DM_PRIOR_FAKE` 0.07 / 0.25, the jab 0.33 s, the legs and pace.
  The footage comparison (person to person, 4 seeds x 300 s, `footage_comparison` with `DM_REALISM=1`): mean speed
  2.70 -> 2.79 m/s per player tick (the doc's 2.81 is the per-piece median; real 2.57), over 4 m/s 17.9 -> 20.3 %
  (the continuation cuts are runs).

### Before and after (100 seeded games a mode, `realism_table`)

`cargo test --release -p vu_sim --features match --test realism_stats realism_table -- --ignored --nocapture`
(`RS_SEEDS`, `RS_MODE`, `RS_ORIG=1` for before; 24 threads, about 7 minutes a mode). Games to 15 (pickup to 5),
light natural wind in a game, none in pickup, the defences each team's own (half the game's possessions are against
a zone, which has no stack cuts).

| measure | real (footage / estimate) | game before | game after | pickup before | pickup after |
|---|---|---|---|---|---|
| completion | 90 % and more (club, est.) | 92.8 % | **94.4 %** | 90.5 % | **92.9 %** |
| turnovers per point | 2.8 (windy elite semi); 0.6-1.1 target (club, light wind, est.) | 1.34 | **0.93** | 1.99 | **1.31** |
| turnovers per possession | | 0.57 | 0.48 | 0.66 | 0.56 |
| the defence's share of turnovers (blocks, interceptions, hand, cup) | a third (13 of 39) | 79 % | **69 %** | 75 % | 77 % |
| interceptions per point | (rare: a few in a game's commentary) | 0.30 | **0.10** | 0.50 | 0.19 |
| drops, throw-aways (on the ground, out) per point | | 0.13, 0.16 | 0.14, 0.15 | 0.22, 0.29 | 0.12, 0.17 |
| hold rate (the receiving team scores) | 60-80 % (club, est.) | 62.3 % | **67.0 %** | 57.7 % | 60.6 % |
| throws per possession, possession length | 5-15 (est.); 17 against a zone | 7.3, 23.7 s | 7.3, 24.7 s | 6.5, 23.9 s | 7.0, 27.3 s |
| points per game | | 24.9 | 26.2 | 7.7 | 7.6 |
| hammers (all inverted overheads) | 0.9 % (3.2 % any overhead) | 5.4 % (5.8 %) | **0 %** (0.8 % blades) | 17.6 % (22.4 %) | **0.3 %** (2.8 %) |
| continuation cuts (the not-thrown-to cutter's) | second cuts 4.6 % of runs | none | **2.80 per possession, in 46 % of possessions** (zone possessions have none: 49 %) | none | 2.43, in 65 % |
| ... seconds from her first cut's start (mean) | 1.9 s from the first run's end (median) | | 6.5 s | | 4.1 s |
| the original's re-cuts (covered, stamina) | | 1.21 per possession | 0.69 | 1.09 | 0.82 |
| jump balls per game, to the receiver | (not countable) | 5.9, 55.4 % | 6.9, **52.7 %** | 3.7, 58.2 % | 4.9, **54.9 %** |
| ... the defence's wins: knock-away / interception | (PO: knock-aways much more likely) | 57 / 43 % | **81 / 19 %** | 55 / 45 % | **81 / 19 %** |
| floaters, their completion (other throws) | (not countable) | not counted (clouds 1.1 %) | **11.5 %, 95.6 % (94.2 %)** | not counted (clouds 1.1 %) | **14.7 %, 91.8 % (93.1 %)** |
| ... the computer's floaters by situation (24 games a mode) | (dump, deep-alone, short: not countable) | | short (the dagger made soft) 73 %, deep to a lone receiver 17 %, dump 10 % | | short 76 %, dump 15 %, deep 10 % |
| flights under 0.45 s (daggers), dropped | | (not counted) | 30 (0.08 %), 1 | | 26 (0.2 %), 0 |

Second cuts by the footage's own measure (`tools/footage_recuts.py sim` on the `footage_comparison` dumps, both teams,
the footage's smoothing and 16 s pieces): before 22.5 % of runs (1.59 per player-minute), after 21.9 % (1.66); the
footage 4.6 % (0.31). By that measure the computer's players already changed direction between runs five times as
often as the tracked players, before the change: defenders mirroring their cutters and the original's re-cuts count
too, and the footage's tracks are short (3-20 s, broken by identity switches), which hides second runs. The
continuation cut is therefore a **visible, timed** move (a plant, then one clear leg), not more running; the footage's
4.6 % is too small a sample (n 7) to set a rate on. ESTIMATE: the acceptance asks for the continuation cut in at
least an eighth of all possessions (a quarter of the person-defence ones).

Acceptance (`realism_acceptance`, ignored, 24 seeds a mode): a game's hammers 0, pickup's at most 2 %; a game's
turnovers 0.6-1.1 a point, completion at least 93 %, hold 60-85 %; jump balls to the receiver 40-60 % with at least 3
in 4 of the defence's wins knock-aways; continuation cuts in at least 12.5 % of the possessions; floaters 5-35 % and
completed at least as often as the rest less 2 points; daggers at most 1 % of throws. `realism_quick` (in the normal
test run): five minutes of a seeded game and pickup, no game hammer, a continuation cut and a floater happen, the same
seed twice gives the same game.

For the PO: in the 100 games the first team (Lights, person defence) wins few games against the second (Darks, zone
defence; score lines 15-9, 10-15, 12-15, 7-15 ...), before and after; not changed here.

Pictures (`/home/user/sgw/out/realism-1217/shots/`): `continuation_cut_seed3_sheet.jpg`, the third continuation cut
of seed 3's game (`--autoplay --seed=3`, the view's own sim, a fixed camera over where she planted): maroon #5 runs
her first cut and is not thrown to; at her window's end she plants (the low lunge at +0.5 to +1.0 s) and cuts away
with her defender trailing. Single frames `cont3_before45.png`, `cont3_a0.png` ... `cont3_a120.png`. Made with
`VU_SHOT_CONT=<k> VU_SHOT_CONT_AFTER=<ticks>` (vu_view shot.rs: on till the k-th continuation cut has started, then
that many ticks; the tick and a camera over her plant are printed), in a private headless gamescope with a scratch
HOME (`/home/user/sgw/out/realism-1217/tools/shots.sh`).

What needs a person: the feel. All numbers here are the computer against the computer; nobody has played the human
side with these changes (the human's own throws, a human receiver's daggers, and how often the human's team now gets
the disc back are untested by a person).

### Pickup: the whole bundle (PO 12-17, later)

PO 12-17: "in pickup restore the heuristic that computer throwers use the entire bundle of throws, all 27 of them (not
counting different amounts of hyzer and hook), without favoring any of the 27. Thus simple hammers (not counting
scoobers and blades) should be 1/27th of the throws computer players use in pickup ... pickup is supposed to be fun,
not super-intense and competative". Code: `vu_sim` `match_/bundle.rs` (pickup only, with `realism_1217`; a full game
and the drills as above; `VU_REALISM=0` and the Godot traces keep pickup's old showboating).

**The 27** are the rows of the throw bundle's table as the game comes (the advanced throw-bundle practice with a pad,
the upside-down backhand off): backhand, more speed, touch to air bounce, high release, low release, inside-out
(hyzer), outside-in (anhyzer), inside-out hooked high, outside-in hooked high, inside-out air bounce, outside-in air
bounce (11), the same 11 forehands, the hammer, the hammer low to arced high, the hammer short of vertical (the blade),
past vertical (the scoober), the floater (`BUNDLE_27`). Each row's trigger (the table's four boxes: how much bend,
hook, bounce, speed, arc or float) is an amount, not another throw. With "The upside-down backhand" on in Settings it
is a 28th row (1/28 each). The keys-only names (`k_*`: the lefty, the push, the keys' high release, break, blade and
scoober) are not rows of the pad's table and are not drawn. Note: "simple hammers" are the plain hammer row, 1/27; the
arced hammer is its own row of the table, so hammers that are neither blades nor scoobers are 2/27 (7.4 %) in all.

**The heuristic restored.** The old one (PO 11-25, `throw_bundle::pick_show_`: "showboat a little and try to use every
throw, all twenty some, about equally") threw, of the throws within 2.0 of the best weigh, the row this team had
thrown least; it skewed to whatever reached clear most often (hammer-kind releases 17.6 % of pickup's throws before
realism-1217). Now the row is drawn **uniformly** from the 27 with the match's own seeded generator when the thrower
has chosen her receiver (the read as before) and kept for that hold, so looking again or faking never draws it away.
The amounts are situational: the row's trigger values (`AI_FAMILIES`) are weighed to the chosen receiver and her next
two looks (`ttb_weigh_`), and the clearest is thrown, the chosen receiver first. Nobody open by the read: a flight may
spend up to 0.5 s near a defender (`BUNDLE_GATE_NEAR`; at the bundle pick's own 0.1 a third of the throws waited to
the forced count and possessions ran 37 s). Nothing of that row clear: she looks again with the same row; from stall
5 (`BUNDLE_FORCE_STALL`) or hurried she throws its least-covered flight (15 % of the throws). A row that cannot get
there at all (no trigger value solves to any of her looks; a blade or scoober that reaches only as the flat-on hammer
does not count) is drawn again uniformly among the rows not tried: 1.2 % of the draws, at most 19 for a row in
14,000, so the skew is under 0.15 points. A flat row quicker than the receiver's reaction (the dagger) is thrown softer
in its own shape (12.5 % of the throws, as realism-1217's soft dagger). Pickup's end-zone upside-down backhand
(`rub_it_in_`) is off with it.

Measured (100 seeded pickup games, the computer on both sides, `realism_table` with `RS_MODE=pickup`; vu_sim
tests/realism_stats.rs, the table per row from `Rs::bundle_table`):

| row | share (1/27 = 3.70 %) | completion | | row | share | completion |
|---|---|---|---|---|---|---|
| bh | 3.37 % | 94.1 % | | fh | 3.43 % | 93.5 % |
| bh_more | 3.38 % | 93.2 % | | fh_more | 3.66 % | 90.8 % |
| bh_lt (touch, air bounce) | 3.66 % | 93.4 % | | fh_lt | 3.82 % | 90.6 % |
| bh_high | 3.54 % | 93.3 % | | fh_high | 3.46 % | 93.6 % |
| bh_low | 3.91 % | 92.3 % | | fh_low | 3.81 % | 91.2 % |
| bh_hyzer | 4.07 % | 93.1 % | | fh_hyzer | 3.89 % | 94.1 % |
| bh_anhyzer | 3.73 % | 95.6 % | | fh_anhyzer | 3.91 % | 94.3 % |
| bh_hyzer_hook | 3.41 % | 91.4 % | | fh_hyzer_hook | 3.73 % | 95.2 % |
| bh_anhyzer_hook | 3.83 % | 92.9 % | | fh_anhyzer_hook | 3.78 % | 93.8 % |
| bh_hyzer_bounce | 3.57 % | 93.0 % | | fh_hyzer_bounce | 3.87 % | 91.9 % |
| bh_anhyzer_bounce | 3.71 % | 92.5 % | | fh_anhyzer_bounce | 3.99 % | 90.8 % |
| **hammer** | **3.61 %** | 89.1 % | | hammer_lt (arced) | 3.54 % | 85.3 % |
| hammer_lb (blade) | 3.71 % | 91.3 % | | hammer_rb (scoober) | 3.98 % | 90.6 % |
| floater | 3.61 % | 91.7 % | | | | |

13,977 computer throws (and 53 "greatest" throw-backs, not a choice); every row within 0.37 points of 1/27; the
first draws per row 476-569.

| pickup | realism-1217 | the whole bundle |
|---|---|---|
| completion | 93.0 % | **92.3 %** |
| turnovers per point (per possession) | 1.31 (0.56) | **1.61** (0.61) |
| ... blocks, hand blocks, interceptions, drops, on the ground, out (per point) | see above | 0.87, 0.18, 0.17, 0.15, 0.12, 0.06 |
| hold rate | 61.8 % | 59.6 % |
| throws per possession, possession length | 7.0, 27.4 s | 7.0, 29.0 s |
| releases of the hammer kind (the four hammer rows) | 0.3 % | 14.8 % |
| floaters (floaty 0.3 or more), their completion | 14.7 %, 91.8 % | 14.1 %, 91.5 % |
| jump balls per game, to the receiver | 4.9, 54.5 % | 6.0, 52.4 % |
| continuation cuts per possession, possessions with one | 2.43, 65 % | 2.37, 63 % |

The receivers needed nothing new: a receiver runs to where the thrown flight comes down to catching height, whatever
the throw (`catch_spot_` reads the release's path), the box-out and the jump ball as before; a hammer or scoober on
the run is dropped more (`DROP_HAMMER`, the original's); the soft dagger as realism-1217's. Every row is caught 85-96 %
of the time, the arced hammer least.

Acceptance (`realism_acceptance`, 24 seeds a mode): pickup every computer throw a bundle row, each of the 27 within
1.25 points of 1/27, forced at most a quarter, the read's own throw at most 1 %, completion at least 90 %, 1.0-2.2
turnovers a point, its floaters (most of them daggers thrown soft in the row's own bend, hook or bounce) completed
at least as often as the rest less 5 points (24 seeds: 88.9 % against 92.5 %); the full game's bands unchanged. `realism_quick`: five minutes of pickup throw 20 rows or more.
`tests/bundle_stats.rs`: the draw (200 seeds x 270 draws, every row within half a point of 1/27, the same seed the
same draws, kept for the hold), three minutes of pickup twice (the same rows and turnovers), no draw with the flag off
or in a full game. The full game is unchanged: 12 seeds before and after give the same table line for line.

Pictures (`/home/user/sgw/out/bundle-1217/shots/`): pickup seed 3 (`--autoplay --pickup --seed=3`, the view's own
sim), the computer's first hammer (#10 of the Lights, tick 10560: `hammer_s3_a0.png` ... `a110.png`, sheet
`hammer_s3_sheet.jpg`; `hammer_s3_close20.png` close on her wind-up, the disc cocked at the shoulder) and its first
scoober (the hammer past vertical, tick 28286: `hammer_rb_s3_*`, sheet `hammer_rb_s3_sheet.jpg`), 0, 25, 45, 75 and
110 ticks after the wind-up starts: the overhead clip, the release, the disc upside down in the air and the receiver
waiting under it. Made with `VU_SHOT_ROW=<row> [VU_SHOT_ROW_K=<k>] VU_SHOT_ROW_AFTER=<ticks>` (vu_view shot.rs: on
till the k-th computer throw of that row is wound up, then that many ticks; a camera behind the thrower's shoulder
looking down the throw), in a private headless gamescope with a scratch HOME
(`/home/user/sgw/out/bundle-1217/tools/shots.sh`, `cmds1.txt`). The view now plays the high-release clip for the
pad's high release rows and the scoober clip for the hammer past vertical (they played the plain backhand / forehand
and the hammer before, for the human's pad throws too: `cues.rs`).

What needs a person: whether 1 throw in 27 of each kind feels fun or silly in pickup, and the human side: a human
receiver of the computer's hammers, scoobers and air bounces, and a human thrower's team-mates throwing them.
## 9. Beating a zone (PO 12-17)

PO 12-17: "in game zone should not be an advantage. Use all the skills illustrated in all the practice sessions
(referring back to the flix pdfs if necessary) to give players in the game all the skills to beat a zone. In real
life, UBC beat Stanford easily this year, though Stanford used a zone throughout the game. Lot's of quick precise
throws by UBC rendered the zone ineffective". Coordinator, same day: "it's OK to have more turnovers in pickup.
Turnovers need to be rare in game", a game band of about 0.4-0.7 turnovers a point, hold 75-85 %, completion 95 % or
more, against both defences, if realistic play can reach it.
Code: `vu_sim` `match_/zonebeat.rs`, behind `Match::zonebeat` (with `realism_1217`; the view's games set it in
`setup_match`, `VU_ZONEBEAT=0` plays without; the harness `RS_ZB=0`). A full game only: pickup and the practices are
untouched (pickup's table is identical with and without the flag, 12 seeds).

### What the footage shows (the 2026 semifinal's 12 zone possessions)

Source: the 2026-11-15 zone count (`rumi:261215/ultimate_re/zone_measure_261115/results.json`: 12 possessions
against the cup, each throw's time, kind and gain read off 0.6-4 s contact sheets and the camera's pan), tallied
again here (`/home/user/sgw/out/zonebeat-1217/`). A new attempt to time each catch and release on 4 fps sheets of
the wide tower shot failed: the disc is too small to see. So the hold times below are the throw cadence less an
estimated flight (ESTIMATE).

| measure | footage |
|---|---|
| throws per possession | about 17 (209 in 12); median about 15, 6-39 |
| possession length | median 41 s, 22-162 s (one with an injury stoppage) |
| completion | about 96 % (8 turnovers in about 209 throws; 3 of the 8 after the disc was past the cup) |
| result | 4 goals, 8 turnovers in 12 possessions (0.67 turnovers a possession; elite women, windy) |
| throws by kind | swings and dumps about 80 %, the throw on after a break about 10 % (5-12 m), pops through the cup 5 % (6-10 m), over the top 2 % (12-20 m), around 1.5 %, up the line 0.5 %, hucks 0.5 % (1, blocked by the deep deep) |
| swing cadence (catch to catch) | median 2.9 s (1.9-4.0, 18 swing phases): hold about 2 s (ESTIMATE: less about 1 s of flight) |
| after a break, the next throw | median 2.35 s (0.8-4.0, n 20): hold about 1-1.5 s (ESTIMATE) |
| swings before the first break | median 6 (3-22) |
| the first break | a pop through the middle 5 of 12 (6-10 m), over the top 3 (12-20 m into the soft spot between the cup and the deep deep), around 3 (6-10 m to a wing), never 1 |
| the throw on | 9 of 11 breaks: 1-6 forward throws of 5-12 m within 1-3 s each, 10-45 m before the cup re-sets (4-6 s after the break); with no throw on the cup collapses on the popper within about 1.5 s |
| formation | the cup (3, the mark one of them), two wings, a middle and a deep deep; the offence three handlers (a dump, two swings) flat across, one or two poppers 6-10 m upfield in the middle, wings wide 10-15 m upfield; no stack |
| sideline trap | on a sideline the cup traps it; the offence dumps back across (two -10 m dumps) |
| stall at release | **not countable** (no count heard or shown); the commentary: "resetting" |
| seams, give-and-go | the poppers step into the hole as the swing is in the air or just caught; give-and-gos not counted |

### The practices and flik's pages: the skills

The game's 32 practice sessions (`consts.rs` `SESSIONS`, `PR_SKILL`): throw (accuracy), defence_drill, mark_drill
(marking), leg_cut and pepper and triangle (reading the cut), you_cut and deep_time and moving_recv and deep_cut
(cuts), breakaway (flow: throw on the catch), **swings** (swings along the handler line), **cup_pop** and
**cupmove_o** and **wzone** (beating a zone: swing, then pop and go), cup_def and wall and cupmove (zone defence),
wall_throw (breaking the mark), trap_o and lanes_o (handler movement: dumps, swings, up the line), gates_o and box3_o
(small-sided offence), the defences (deep_def, walk_def, trap, lanes, gates, box3), game4, offence (spacing and
clears) and defence.
Flik (`rumi:261207/ultimate/`, the zone pages: How to Beat Zone Defence, Zone Offence, Around / Through / Over the
zone, Swinging vs Zone, Bucket Swings, Crashing the cup, Give & Go through a zone, Popping, Cup Movement, Overload,
Spaced out, Whole Zone Structured Game Play): move the disc before the cup re-sets (catch, pivot, throw in one
motion); dump and swing away from the cup ("zones are tired by chasing the disc"); the swing's catcher looks up the
middle; crash the cup into the space between the disc and the cup right after a swing (the cup is "extremely loose");
the popper 10-15 m downfield in the middle, visible, moving with the swing; the throw on at once ("three quick
passes" past the cup); give-and-go ("throw, then move immediately"); around is safest, through when the gap is real,
over is high risk; overheads only when the defence is static and not into a closing defender; the centre is safer
than the sideline; "Remember you have 10 seconds on the disc" (a reset by stall 5); keep width so one defender cannot
cover two. The cup's weak points: the crash space in front of the disc, the lag after a swing, one defender covering
two when the offence spreads. No flik page gives a time or distance for the cup's shift.

### The gap: the computer's offence against the zone before (100 seeded games a side)

The thrower's logic is the person-to-person one (`ai_throw_`) with the zone's own weights (the popper, the gap
through the cup, the throw on after a swing, a swing from stall 2); the receivers stand in a zone set (`zone_offence_
spot_`: a dump, a swing, two poppers, two deep wings). Against the person defence the same players need half the
throws. Measured (`realism_table`, `RS_DEF`, the zonebeat rows: by the defence faced):

- The zone team won 78 % (first team person, second zone) and 65 % (swapped): **71.5 %** on the two. Person against
  person the first team wins 54 %: the team bias is small.
- Against the zone: 9.3-9.5 throws a possession (against a person 5.1-5.2), completion 95.4-95.5 % (92.3-92.6 %),
  but 0.51-0.53 turnovers a possession (0.44-0.45): each throw is safer, but twice as many are needed.
- The offence's risky long throws: 5.3-5.8 % of its throws against the zone gained 22 m or more, completed 74-76 %
  (the footage: one huck in 209). Flat passes past a cup defender within her reach: most of the cup's blocks
  (0.07 a possession) were on passes the thrower meant as flat ones.
- Hold per throw against the zone 1.46-1.51 s already (80 % within 2 s): quick enough.
- The zone itself: not superhuman on blocks (interceptions 0.05-0.06 a possession, as against a person; completion
  against it higher), but its wings, middle and deep deep placed themselves on where the attackers were **this
  instant**, while a person-to-person defender sees her cutter a reaction late (`seen_`); and its cup was set round
  the swing's catcher 1.06-1.09 s after the catch (the footage: the break is thrown 1-2 s after the swing's catch
  "while the cup is still sliding").

### The changes (`zonebeat.rs`, a full game)

- **The swing when the cup is set** (`ZB_SWING`): a pass across (7 m or more, flat or up to 6 m back) weighed up once
  the cup (two of it, the mark counted) is round the thrower and she has held 0.9 s; more if it takes the disc off the
  sideline toward the middle. On the stall the safe pass is a swing before the dump straight back (`zb_safe_k`); the
  dump back is weighed down unless the stall is 5 or she is trapped on a sideline.
- **The seam** (`ZB_SEAM`): a pass 4-13 m on that does not go through the cup, 3 m of room round the spot: weighed up,
  x1.6 on the catch of a swing (the popper while the cup slides).
- **The throw on after a break** (`zb_caught_`): a catch 5 m or more on with no cup defender within 3.5 m opens 2.5 s
  in which the forward pass is weighed up.
- **Give-and-go** (`zb_release_`): a computer handler who swings or dumps cuts 7 m upfield into the hole on the throw's
  side at once (1.6 s), keeps running through the catch, and is looked for on the return.
- **No lane past a cup defender's reach** (`zb_cup_gap_`): a flat pass that passes a cup defender (where she will be
  0.5 s on) by less than 1.6 m is weighed down (2.5): round her or over.
- **The deep shot only past the deep deep** (`zb_deep_beaten_`, `zb_veto_`): a look of 22 m or more needs no defender
  deeper than the spot (less 3 m) within 15 m across, 8 m of room and a 0.8 s margin; the throw as solved (its lead)
  is checked again before it goes. The over-the-top pass (13-22 m) needs a 1 s margin.
- **Stall**: the dump or swing weighed up from stall 5; the deep look let through from stall 8 (she must throw).
- **The zone sees a reaction late** (`p6_movement.rs` `zone_spot`): the wings, middle and deep deep place themselves on
  `seen_` (a reaction late and extrapolated, as a person-to-person defender sees her cutter), not on the attackers'
  positions this instant. Measured constants unchanged (`DM_LAG`, the legs, the pace, the realism-1217 stops).
- A full game against any defence: the deep look and the solved throw need the receiver a step (2.5 m) clear of her
  defender, not goal-side of her (`zb_look_person_`); the throw-the-bundle gate takes a pass with no defender in reach
  before or at the catch (`G_GATE_NEAR` 0.03, was 0.1).

### Stage 1, the offence's skills only: before and after (100 seeded games a side, `realism_table`, `RS_DEF`; before = `RS_ZB=0`)

| measure | real | before p,z / z,p | after p,z / z,p |
|---|---|---|---|
| the zone team's share of the games won | (PO: no advantage, at most a half) | 78 % / 65 % (**71.5 %**) | 67 % / 61 % (**64 %**) |
| hold rate when receiving: vs zone, vs person | | 61.6 / 61.9 %, 73.2 / 70.4 % | **64.8 / 69.1 %**, 72.2 / 74.3 % |
| scored per possession: vs zone, vs person | 4 of 12 (windy elite) | 47.1 / 48.6 %, 55.8 / 54.9 % | 52.2 / 54.0 %, 57.8 / 57.6 % |
| turnovers per possession: vs zone, vs person | 0.67 vs zone | 0.53 / 0.51, 0.44 / 0.45 | **0.48 / 0.46**, 0.42 / 0.42 |
| turnovers per point received: vs zone, vs person | | 0.95 / 0.94, 0.93 / 0.92 | **0.83 / 0.80**, 0.81 / 0.79 |
| completion vs zone (vs person) | about 96 % | 95.4 / 95.5 % (92.6 / 92.3 %) | **96.2 / 96.4 %** (92.6 / 92.4 %) |
| hold per throw vs zone (vs person) | about 1-2.5 s (EST.); person 5.3 s median [F25] | 1.46 / 1.51 s (3.65 / 3.76 s) | 1.69 / 1.73 s (4.52 / 4.57 s) |
| throws per possession vs zone (vs person) | 17, median 15 | 9.5 / 9.3 (5.2 / 5.1) | 10.2 / 10.1 (5.0 / 4.9) |
| possession vs zone (vs person) | median 41 s | 24.2 / 24.3 s (25.3 / 25.2 s) | 28.1 / 28.2 s (28.8 / 28.3 s) |
| vs zone, throws by where (completion): dump, swing, short, under 4-13 m, mid 13-22 m, deep 22 m+ | swings and dumps 80 %, hucks 0.5 % | 28 (98), 21 (97), 8 (98), 25 (95), 12.5 (94), 5.3 (74) % | 28 (99), 22 (97), 7 (98), 27 (95), 13 (94), **3.9 (80)** % |
| the cup set after a swing's catch (two of it within 4 m) | the break 1-2 s after the catch, the cup still sliding | 1.06 / 1.09 s | **1.32 / 1.30 s** |
| vs zone turnovers by cause, per possession | | block 0.21, drop 0.08, cup 0.07, interception 0.05, on the ground 0.05 | block 0.17, drop 0.08, cup 0.07, interception 0.04, on the ground 0.05 |
| a game: turnovers per point, completion, hold, throws per possession | coordinator: 0.4-0.7, 95 %+, 75-85 % | 0.93 / 0.92, 94.4 %, 67.0 / 66.0 %, 7.3 / 7.2 | **0.78 / 0.81**, 95.1 / 95.0 %, 71.6 / 68.3 %, 7.5 / 7.6 |
| stall at release vs zone (at 6 or more) | (not countable) | 0.41-0.47 (0-0.1 %) | 0.57-0.63 (0.2 %) |

The offence's skills against the zone, per zone possession (after, p,z / z,p): swings 3.10 / 2.95, seam passes
1.95 / 1.87, a seam attack within 4.5 s of a swing 1.27 / 1.17, breaks (a catch past the cup) 3.02 / 2.93, the throw
on after a break 0.81 / 0.84, give-and-go cuts 5.44 / 5.38 and returns 0.40 / 0.33, quick releases (2 s or less)
6.98 / 6.74 of 10.2 / 10.1 throws, over the top 1.35 / 1.27, deep shots 0.40 / 0.43, dumps 2.34 / 2.43.

**The stronger offence** at stage 1 (`RS_SKILL=1.3,1`: the first team's throw error / 1.3, its drops / 1.69; it
plays person to person, the second team a zone): its drops against the zone fell from 0.08 to 0.05 a possession, but
the zone team still won 62 % (see stage 2).

### What stage 1 showed (superseded by stage 2 below)

- Met: completion against the zone 96 % (the footage's 96 %); hold per throw against the zone 1.7 s and quick
  releases two in three; turnovers per point received against the zone level with person to person (0.80-0.83 against
  0.79-0.81); the deep shot against the zone down by a third and completed more; the zone no longer sees through a
  reaction; pickup and the practices unchanged; the same seed gives the same game.
- **Not met**: the zone team still wins about 64 % (target 50 % or less) and the receiving team holds about 67 %
  against a zone, 73 % against a person; the stronger offence does not beat the zone easily; a game has 0.78-0.81
  turnovers a point and holds 68-72 % (the coordinator's 0.4-0.7 and 75-85 % not reached; completion 95 % is).
- Why (measured): the defence's stops (blocks 0.17-0.21 a possession against either defence, realism-1217's
  once-per-pass layouts, reaches and catches by a defender near the disc) do not depend on how open the thrower saw
  the pass: completion by the thrower's margin at release is flat (91 / 92.7 / 92.1 / 91.0 / 87.1 % for margins under
  0, 0.4, 0.8, 1.5 s and more, person to person, 48 games). So more patience, safer choices and better throws move
  the turnovers little, and a zone possession, needing twice the throws, meets twice the stops. The next step is a
  defence change (the PO's call): a defender's once-per-pass stop chance scaled by how open the receiver was at the
  release (her defender's distance and side), which would lower the turnovers against both defences and the zone's
  edge with them.
- Hold times and throws per possession are inside the footage's ranges but at their low end (10 throws a zone
  possession against the footage's 15-17: elite women swing more, in wind).

### Stage 2 (PO 12-17, "YES"): the defence's stops by how open the pass was

PO: "scale a defender's once-per-pass stop chance (layouts, reaches, catches by a defender near the disc, cup blocks)
by how open the receiver was at the release ... a well-open receiver is rarely stopped, a tight window is stopped
often", person and zone defence alike, a full game only.

- **How open** (`zb_open_at_`, at the release in `throw_`): the receiver's catch spot (where she will be, at most
  1.5 s of her run on) and each defender's time to it (her distance less her block reach, at 0.85 of her top speed,
  after 0.25 s), less the flight's; a defender trailing her receiver along her run has 0.5 s more to come round her
  (ESTIMATE). The nearest such time is the pass's openness (s). Measured, before the scaling (48 games): completion
  by it is 85.8 % under 0 s open against a person defence and 94-97 % from 0 s on, so it tells a tight window from an
  open one, as the thrower's own margin did not (flat, 87-93 %).
- **The stops** (`zb.open_k`, a game only, 1 elsewhere): the once-per-pass layout, the reach for a disc going by, the
  try of a defender at the disc (`D_CATCHER_ONCE`) and the cup's block are times 1.2 for a pass 0 s open or less (a
  tight window), falling to 0.05 at 0.8 s open or more (well open). A disc that comes straight to a defender (within
  `DEF_SURE`), the jump ball and the mark's hand block are as they were. The measured constants are unchanged.
- **The thrower** (a game): she waits out a window tighter than -0.1 s open before her count reaches 6 (`zb_veto_`:
  the swing or dump comes in at 5); the open swing against a zone is a touch pass; a zone's mark adds less to her
  throw's error than a person-to-person mark (x0.8, as its hand blocks are fewer, `zone_hand`); the cup sees a
  crasher a reaction late, as the wings and deep deep do.

Before (`RS_ZB=0`, 100 games a side) and after (200 games a side), `realism_table`:

| measure | real / target | before p,z / z,p | after p,z / z,p |
|---|---|---|---|
| the zone team's share of the games won | PO: at most a half (45-50 %) | 78 % / 65 % (**71.5 %**) | 46.5 % / 50.0 % (**48.3 %**, 400 games) |
| hold rate when receiving: vs zone, vs person | | 61.6 / 61.9 %, 73.2 / 70.4 % | **73.1 / 72.8 %**, 72.2 / 72.2 % |
| scored per possession: vs zone, vs person | 4 of 12 (windy elite) | 47.1 / 48.6 %, 55.8 / 54.9 % | 60.6 / 61.9 %, 59.5 / 60.9 % |
| turnovers per possession: vs zone, vs person | 0.67 vs zone (windy elite) | 0.53 / 0.51, 0.44 / 0.45 | **0.39 / 0.38**, 0.41 / 0.39 |
| turnovers per point received: vs zone, vs person | | 0.95 / 0.94, 0.93 / 0.92 | **0.66 / 0.62**, 0.68 / 0.64 |
| completion vs zone (vs person) | about 96 % | 95.4 / 95.5 % (92.6 / 92.3 %) | **97.2 / 97.2 %** (93.5 / 93.4 %) |
| hold per throw vs zone (vs person) | about 1-2.5 s (EST.); 5.3 s median [F25] | 1.46 / 1.51 s (3.65 / 3.76 s) | 1.80 / 1.86 s (5.37 / 5.46 s) |
| throws per possession vs zone (vs person) | 17, median 15 | 9.5 / 9.3 (5.2 / 5.1) | 11.4 / 10.8 (5.1 / 5.0) |
| possession vs zone (vs person) | median 41 s | 24.2 / 24.3 s (25.3 / 25.2 s) | 32.0 / 31.1 s (33.3 / 32.8 s) |
| vs zone, throws by where (completion): dump, swing, short, under, mid, deep | swings and dumps 80 %, hucks 0.5 % | 28 (98), 21 (97), 8 (98), 25 (95), 12.5 (94), 5.3 (74) % | 29 (99), 21-23 (98), 5-7 (98-99), 26 (97), 13 (96), 4.1-4.4 (84-87) % |
| the cup set after a swing's catch | the break 1-2 s after the catch, the cup still sliding | 1.06 / 1.09 s | **1.53 / 1.54 s** |
| vs zone turnovers by cause, per possession | the defence's a third (13 of 39) | block 0.21, drop 0.08, cup 0.07, interception 0.05, on the ground 0.05 | block 0.10, drop 0.09, cup 0.05, on the ground 0.05, out 0.03, hand 0.03, interception 0.02 (the defence's half) |
| vs person turnovers by cause, per possession | | block 0.21, hand 0.06, interception 0.06, drop 0.04 | block 0.16, hand 0.07, interception 0.04, drop 0.04, on the ground 0.04, out 0.03 (the defence's two thirds) |
| a game: turnovers per point | PO 0.4-0.7 | 0.93 / 0.92 | **0.66 / 0.62** |
| a game: completion | PO 95 % or more | 94.4 / 94.4 % | **96.1 / 96.0 %** |
| a game: hold rate | PO 75-85 % | 67.0 / 66.0 % | **72.6 / 72.5 %** (short of 75 %) |
| a game: throws per possession, possession | 5-15 (est.) | 7.3 / 7.2, 24.7 s | 8.3 / 7.8, 32.6 / 32.0 s |
| stall at release, person / zone (at 6 or more) | (not countable) | 2.2-2.4 (11-12 %) / 0.4-0.5 | 3.6-3.7 (28-29 %) / 0.6-0.7 (0.2 %) |

The offence's skills against the zone, per zone possession (after, p,z / z,p): swings 3.47 / 3.21, seam passes
2.07 / 1.92, a seam attack within 4.5 s of a swing 1.31 / 1.22, breaks 3.37 / 3.20, the throw on after a break
0.85 / 0.88, give-and-go cuts 6.21 / 5.83 and returns 0.38 / 0.32, quick releases 7.40 / 6.75 of 11.4 / 10.8 throws,
over the top 1.49 / 1.38, deep shots 0.47 / 0.48, dumps 2.74 / 2.62. The thrower waited out a tight window 12 times a
zone possession (a look each, `tight_waits`).

**The stronger offence** (`RS_SKILL`: the first team's throw error / k, its drops / k^2; it plays person to person,
the second team a zone; 100 games): k 1.3, the first team wins **62 %** (holds 76.0 % against the zone, completion
97.6 %, 0.36 turnovers a zone possession); k 1.6, it wins **69 %** (holds 78.7 % against the zone, completion 98.0 %,
0.32 turnovers a zone possession, 0.52 a point received): a skilled offence beats the zone clearly, as UBC did.

What the numbers say:
- Met: the zone is no advantage (48 % of 400 games; each way round within the noise of a half); the receiving team
  holds as often against a zone as against a person (73 against 72 %); a game's turnovers 0.62-0.66 a point and
  completion 96 %; completion against the zone 97 %; the throws against the zone quick (1.8 s) and two in three within
  2 s; pickup byte-identical (12 seeds, md5 of the table) and the practices unchanged; the same seed the same game.
- Short: the hold rate 72.5 % (the PO's 75-85 %); a person-to-person possession's stops are still two thirds of its
  turnovers (the footage a third), tight windows (a fifth of its throws, completed 84.5 %) carrying most of them, and
  its thrower now holds 5.4 s (the footage's median 5.3 s) with 29 % of her throws at stall 6 or more.
- The rates: the stop factors (1.2 tight, 0.05 open) are set so that the game's turnovers fall in the PO's band; the
  footage gives no per-pass stop rates to check them against (ESTIMATE).

Pictures (`/home/user/sgw/out/zonebeat-1217/shots/`; `seam_attack_seed3_k2_final.png` the same drawing with the stage 2
code: a swing 13 m across at -2.3 s, caught -1.1 s, the cup chasing, then a long pass on past the cup's side): `seam_attack_seed3_k2.png` (stage 1), the sim's own positions
(`zonebeat_dump`, `RS_K=2`, seed 3, drawn by `tools/zone_sheet.py`) every 0.6 s round the second seam attack off a swing
of seed 3's game: the handler in the middle swings it 11 m across to the left (-3.1 s, caught -2.2 s), the cup's
three squares slide across after it (-1.8 to -0.6 s) and before they are set she throws on 10 m up past the cup's
edge into the space between the cup and the left wing (0.0 s, caught +0.5 s), and the catcher throws on again
(+1.7 s). `zone1_t0.png` and `zone1_swing_seam_sheet.jpg`: the view (`--autoplay --seed=3`, `VU_SHOT_ZONE=1`, the
camera over the seam pass's release, in a private headless gamescope with a scratch HOME:
`/home/user/sgw/out/zonebeat-1217/tools/shots.sh`); from that height the disc is hard to see, the top view is the
clearer record.

What needs a person: the feel of playing against the computer's zone offence and of the computer's zone with its
reaction late; a human thrower's options are unchanged (the human's controls are not touched), and nobody has played
the human side with these changes.

### Stage 3 (PO 12-18): the hold rate, 75-85 % without the zone gaining: not reached by a realistic change

PO 12-18: a game's hold rate (the receiving team scores the point) is 72.5 %; the target is 75-85 %, with the zone
team's share of the games won at most a half, a game's turnovers 0.4-0.7 a point, completion 95 % or more, completion
against the zone about 97 %, hucks against the zone near the footage's 0.5 %, and the possession, stall and hold-time
bands above. Investigated on 12-18 with temporary switches on the stage 2 constants and the thrower's choices
(`realism_table`, `RS_DEF` both ways round, 100 games a side, 12 seeded runs); **no change was kept**: the code is
stage 2's.

**What the hold rate needs.** With both teams alike, the receiving team holds 1 / (2 - s), s the share of
possessions scored: 72.5-73 % is s = 0.61 (0.39 turnovers a possession); 75 % needs s = 0.67, i.e. a sixth fewer
turnovers a possession against both defences at once (fewer against one only moves the zone team's share instead).

**Where the turnovers are now** (stage 2, per possession; 100 games a side):
- against a person defence, 0.40: blocks 0.15 (of them 0.11 on passes into a tight window, under 0 s open), the mark's
  hand 0.075, interceptions 0.04, drops 0.04, on the ground 0.04, out 0.03. Passes 22 m and more: 5.7 % of the throws,
  completed 67 %, a quarter of the turnovers.
- The tight windows are thrown late: 0.8 a possession at stall 6 or more (the thrower waits out a tight window until
  6, stage 2), stopped 18 % of the time, 0.145 turnovers a possession, a third of them all. At those moments the
  thrower's safe pass (the reset) exists but is covered (her margin under `swing_margin`) 92 % of the time, none at all
  8 % (24 games).
- Of the defenders' stops, the catches at the disc (`catcher`, over two in five) are by a defender who knows the disc is up
  (all of them) and within `DEF_SURE` of her reach (four in five); with the jump balls (a quarter) they are not scaled by
  how open the pass was (stage 2: "a disc that comes straight to a defender ... as it was").
- against a zone, 0.39: drops 0.10, blocks 0.09, the cup 0.05, the mark's hand 0.04, interceptions 0.02, on the ground
  and out 0.08; passes 22 m and more 4.2 % of the throws (completed 85 %), 0.07 turnovers a possession.

**What was tried** (100 games a side each way round; the noise: hold about +-0.9 points, the zone share +-3.5):

| change (temporary switch) | why it could be realistic | hold | turnovers a point | completion | zone team won | note |
|---|---|---|---|---|---|---|
| none (stage 2) | | 73.0 % | 0.65 | 96.1 % | 50.5 % | |
| tight stop factor 1.2 -> 1.0 (`OPEN_K_TIGHT`) | an estimate | 73.0 % | 0.62 | 96.1 % | 44.5 % | tight windows completed 84.5 -> 85.2 % |
| well open at 0.4 s, not 0.8 (`OPEN_OPEN`) | a layout reaches about 1.5 m past the block reach (`LAYOUT_REACH` 2.4 - `def_reach` 0.9), 0.25-0.3 s at 0.85 of her pace | 73.0 % | 0.62 | 96.2 % | 42.0 % | |
| the thrower waits out windows under +0.1 s, not -0.1 (`ZB_TIGHT_OPEN`) | patience | 71.8 % | 0.63 | 96.1 % | 38.5 % | hold per throw against a person 5.4 -> 5.7 s; worse |
| a tight candidate dropped at the look, not after the plan | she looks at her next option instead of freezing | 73.2 % | 0.64 | 96.0 % | 43.0 % | tight throws at stall 6+ unchanged |
| at the stall, the reset if it is more open than the tight look | "reset by stall 5" (flik) | 71.4 % | 0.68 | 95.8 % | 42.5 % | the resets are covered too: dumps 95 %, swings 90 % completed; worse |
| the deep look against a zone needs 1.5 s and 12 m (was 0.8 s, 8 m) | the footage: 1 huck in 209 | 72.0 % | 0.64 | 96.3 % | 50.5 % | 22 m+ against the zone 4.2 -> 2.3 %, throws a zone possession 11 -> 12.3, possession 31 -> 34 s (all toward the footage), turnovers a zone possession unchanged |
| the same, 2.0 s and 15 m | | 71.5 % | 0.64 | 96.4 % | 43.5 % | 13.1 throws a zone possession |
| the person deep look needs 3.5 m of separation, not 2.5 (`G_DEEP_SEP`), with 0.4 s and the zone's deep look | | 72.6 % | 0.63 | 96.3 % | 43.0 % | 22 m+ against a person unchanged (5.6 %): this look is not what lets them through |
| tight 0.8, well open at 0.4 s, the zone's deep look, 3.5 m | | 73.3 % | 0.59 | 96.5 % | 40.5 % | |
| tight 0.6, well open at 0.4 s, the zone's deep look | | 73.7 % | 0.56 | 96.6 % | 38.0 % | layout blocks 88 -> 34 a 100 games, reaches 49 -> 23 |
| tight 0.3, open 0 from 0.4 s, the zone's deep look | | **74.5 %** | 0.52 | 96.7 % | 34.5 % | layout blocks 88 -> 10 a 100 games, reaches 49 -> 7: the defence hardly lays out any more |

**What the numbers say.** The stops stage 2 scales (layouts, reaches, tries at the disc, the cup's blocks) are now a
small part of the turnovers; the rest are a disc thrown within a defender's reach (sure), jump balls, the mark's hand,
drops and throw-aways, which no factor on openness reaches. Cutting the scaled stops further helps the offence against
the zone more than against a person (the zone team's share falls to 35-44 %), lifts the hold rate at most 1.5 points
(74.5 %), and takes the layout blocks out of the game. The person offence's problem is upstream: 0.8 times a possession she reaches
stall 6 with nobody open, the reset included, and the forced pass goes into a tight window.

**For the PO** (a decision, not made here):
- A. Keep stage 2 (hold 72.5 %, the zone team 48 %, 0.62-0.66 turnovers a point, completion 96 %, layouts as now).
- B. The nearest to the target with these switches: tight 0.3, well open from 0.4 s, the zone's deep look 1.5 s and
  12 m: hold about 74.5 % (short of 75), the zone team about 35 % (a zone becomes a clear disadvantage), 0.52 turnovers
  a point, completion 96.7 %; costs nearly all layout blocks (an unrealistic defence).
- C. Reach 75 %+ realistically with a larger piece of work on the person offence: the cutters and the dump getting
  open before stall 6 (the footage's catch-to-throw against a person, median 5.3 s [F25], says the thrower holds long
  but not that nobody is open), and the thrower placing a contested pass away from the defender rather than at the
  receiver. Then a re-measure of the hold rate. The zone's deep look (1.5 s, 12 m) can go in with it: it moves the
  long passes against the zone toward the footage at no cost.

### Stage 4 (PO 12-18, option C; PO 12-19, placement, lead and floaters into space): 72.8 %, short of 74 %

PO 12-18: option C, the hold rate from realistic offence (the person offence's cutters and reset open before stall 6,
the contested pass placed away from the defender, the zone's stricter deep look), every other band kept. PO 12-19
(added): in a game the computer's throwers always place the pass away from the nearest defender, lead the receiver
more, and throw floaters into space where the receiver wins the footrace. Code: `vu_sim` `match_/zonec.rs`, behind
`Match::zonec` (with `zonebeat`; the view's games set it, `VU_ZONEC=0` plays without, the harness `RS_ZC=0`). A full
game only, the computer's throwers only: pickup's table is byte-identical (12 seeds), the practices and the human's
controls are untouched, the same seed plays the same game (`zonebeat_quick`, `realism_quick`).

**Kept** (`zonec.rs`):
- **Placed away from the defender** (`zc_place_`, either defence): the disc goes to the receiver's catch spot on the
  side away from the nearest defender where that defender will be 0.5 s on: 1.0 m when she is within 2 m of it (the
  receiver's reach, no dive), else the original's 0.6 m within 3 m.
- **The floater into space** (`zc_space_`, either defence): spots 4, 7, 11 and 16 m along the receiver's run (or, she
  standing, away from her defender); the high floater (float 0.45) goes there when she wins the footrace: every
  defender's time to the spot (her distance less her reach at 0.85 of her top speed, after 0.25 s) beats the later of
  the disc's (wind-up and flight) and hers by 0.6 s, and she is there no more than 0.25 s after it comes down; not a
  break past the mark, not through the cup, 4 m on at least against a zone, and a deep one (22 m on) against a zone
  only as the zone's deep look allows. She runs to where it comes down.
- **The forced throw to the most open look** (`zc_forced_open_`): from stall 6, her best look a tight window
  (`zb_open_at_` under -0.1 s), the most open of her other looks (0.2 s more open at least) instead.
- **The zone's deep look** 1.5 s and 12 m (stage 3's; was 0.8 s and 8 m).

**Tried and left out** (100 seeded games each way round unless said; the noise: hold about +-0.9 points, scored per
possession about +-1.4, the zone team's share +-3.5):

| change | why it could be realistic | person offence scored a possession | zone offence scored | hold | zone team won | note |
|---|---|---|---|---|---|---|
| none (stage 2) | | 60.3 % | 60.7 % | 73.0 % | 50.5 % | |
| the dump's reset cut from stall 3 (to the open-side dump, up the line, straight back or the break-side dump, the one her defender is furthest from; covered at its end, back the other way), the trailing defender's detour in the thrower's look, placement | flik: "a reset by stall 5"; the `trap_o` and `lanes_o` handler practices | 47 % | 63 % | 65.0 % | 14.5 % | dumps 10 -> 30 % of the throws, completed 82-90 %; jump balls doubled |
| the reset cut alone (60 games, one way round) | | 53.5 % (59.3 % without) | 58.1 % | 68.6 % | | the reset's passes turned over 7.6 % (30 games: 854 passes): her own defender, following her, is at the disc (two in three of the stops "catcher") |
| the trailing defender's detour in the thrower's look alone | the same half second `zb_open_at_` gives the stops | 58.4 % | 59.1 % | | | within the noise |
| placement 1.5 m into the space within 6 m (+ the floaters, the forced throw, the deep look) | "always away from the defender" | 59.8 % | 58.4 % | 70.7 % | 53.5 % | throw-aways up: out 0.03 -> 0.05, on the ground 0.05 -> 0.06 a possession against a zone |
| the floaters into space against a person defence only (+ placement 1.0 m, the forced throw, the deep look) | | 61.9 % | 61.2 % | 72.2 % | **56.5 %** | the zone team gains: kept for both defences instead |
| **kept: all four, both defences** (100 games each way) | | **62.8 %** | **62.7 %** | 72.9 % | 47.0 % | |

Why the reset cut fails here (measured): the computer's person-to-person defender follows her cutter at the
cutter's pace, a reaction late (docs/AI_MOVEMENT.md section 4: the nearest opponent to a runner 1.7 m against the
footage's 4.7 m), so a 5-7 m reset cut from a standing start gains her no separation; the thrower, seeing an option,
throws it, and the passes to her were turned over twice as often as a dump to a standing dump. A real reset gets
open by the defender's commitment (she fronts one side and gives the other); with the defender as now, the cut does
not create that. It is left out, not tuned.

Before (stage 2, 400 games, from the table above) and after (`zonebeat_acceptance`, 200 seeded games each way round,
400 games):

| measure | real / target | before | after |
|---|---|---|---|
| a game: hold rate | PO 75-85 % | 72.5 % | **72.8 %** (short of 74 %: the acceptance's new assert fails) |
| the zone team's share of the games won | PO 40-50 %, never above 50 % | 48.3 % | **46.0 %** (49 % / 43 %) |
| a game: turnovers per point | PO 0.4-0.7 | 0.62-0.66 | **0.60** (0.62 / 0.57) |
| a game: completion | PO 95 % or more | 96.0-96.1 % | **96.3 %** |
| scored per possession: vs person, vs zone | | 59.5-60.9 %, 60.6-61.9 % | **61.7-62.8 %, 61.3-64.2 %** |
| turnovers per possession: vs person, vs zone | | 0.39-0.41, 0.38-0.39 | **0.37-0.38, 0.36-0.39** |
| completion vs zone (vs person) | about 97 % | 97.2 % (93.4-93.5 %) | **97.4 %** (93.6-93.8 %) |
| throws of 22 m or more against the zone (completed) | footage 0.5 % (1 huck in 209) | 4.1-4.4 % (84-87 %) | **2.8-3.1 %** (86-89 %) |
| throws per zone possession, possession | footage 15-17 (median 15), median 41 s | 10.8-11.4, 31-32 s | 11.3-11.6, 31.5-31.8 s |
| hold per throw vs zone (vs person) | about 1-2.5 s (EST.); person 5.3 s median [F25] | 1.80-1.86 s (5.37-5.46 s) | 1.74-1.80 s (5.32-5.41 s) |
| stall at release vs person, at 6 or more | (not countable) | 28-29 % | 29-30 % |
| tight windows (under 0 s open) vs person, completed | | 84.0-84.5 % | 85.6-85.9 % |
| floaters, of all the throws (completed) | realism band 5-35 % | 12.5 % (97.7 %) | 21.8-22.8 % (97.3-97.6 %), of them floaters into space 10 % of all the throws |
| catches: thrown at the receiver (she moved under 1.5 m to it), led (1.5 m or more), into space (a floater she ran 4 m or more to): vs person | (no footage count) | 32.7 / 66.7 / 0.6 % (200 games) | **31.8 / 62.7 / 5.5 %** |
| the same vs zone | | 34.0 / 65.5 / 0.6 % | **33.0 / 61.6 / 5.4 %** |
| the stronger offence (`zonebeat_skilled`, k 1.6, 100 games) wins | at least 60 % | 69 % | 68 % |

What the numbers say:
- Both offences score about two points more a possession (fewer turnovers: 0.60 a point, completion 96.3 %), the zone
  team's share stays inside 40-50 % and the long throws against the zone fall a third toward the footage; but the
  hold rate moved only from 72.5 to 72.8 % (with s the share of possessions scored, 62.5 % now, 1 / (2 - s) gives
  72.7 %, as measured). 75 % needs s = 66.7 %, a sixth fewer turnovers a possession than stage 2 against both
  defences; this stage takes a sixteenth.
- The forced throws are unchanged: three in ten of the person offence's throws still come at stall 6 or more, and the
  tight windows among them are completed 86 % (84 % before). The thrower now throws to her most open look, but at
  that moment no look is much more open: the computer's defenders follow their cutters too closely (the footage's
  4.7 m to a runner, the sim's 1.7 m) for any cut, the reset's included, to open a window late in the count.
- The throws placed 1.5 m into the space (beyond 2 m of a defender) cost more throw-aways than they saved; the 1.0 m
  placement within the receiver's reach is kept. The share of passes thrown at the receiver fell only a point: most
  are to a receiver standing in her space (a settled cutter, the dump), whom no lead reaches without making her run.
- What is left (the PO's call): the defenders' following distance to a cutter, from the footage (4.7 m to a runner,
  1.76 m in a marking pair both slow), would let cuts and resets open as real ones do; it is a defence change (both
  defences' teams play against it, so the zone team's share needs re-checking with it).

### Stage 4 merged (ZONEC-MERGE-1220, PO 12-20): with the end zone lines and the jump balls

zonec-1218 merged into `rust` after ENDZONE-1219 and JUMPVAR-1219; no parameter changed. Before = the merged code
with `RS_ZC=0` (`rust` as it was), after = with zonec; the same seeds.

| measure | PO band | before | after |
|---|---|---|---|
| `zonebeat_acceptance` (200 games each way round): hold | floor 70 %, target 75-85 % | 72.1 % | 72.3 % |
| ... turnovers per point | 0.4-0.7 | 0.66 | 0.60 |
| ... completion | 95 % or more | 95.9 % | 96.2 % |
| ... the zone team's share of the games won | 40-50 % | 44.8 % | 39.6 % (45.2 / 34.0 by side) |
| ... catches at the receiver / led / into space, vs person | | 32.6 / 66.7 / 0.7 % | 30.7 / 63.8 / 5.5 % |
| ... the same vs zone | | 34.0 / 65.4 / 0.6 % | 32.5 / 62.0 / 5.5 % |
| `zonebeat_skilled` (100 games): the stronger offence wins | at least 60 % | 65 % | 81 % |
| `realism_acceptance` game, 100 seeds: hold, turnovers a point | | 72.4 %, 0.68 | 71.8 %, 0.62 |
| ... jump balls: knock-aways of the defence's wins | at least 0.75 | 0.84 (620) | 0.82 (503) |

Pickup is byte-identical before and after (100 seeds). The jump balls in a full game with the view's set-up
(`jb_table`, 100 seeds; `tests/jumpvar.rs`'s `view_match` now sets the end zone lines and zonec as the view does,
it had neither, hence section 10's 0.74 turnovers a point): 5.8 contested aerials a game, the defence's wins 87.5 %
knock-aways; pickup (`pickup_rows_table`, 200 games) 82.1 %, 28 rows thrown, every draw from 10 candidates or more.
The zone team's share fell 5 points under zonec (just under 40 %; the noise on 400 games about 2.5 points): the
floaters into space help an offence more against a zone's open space than against a person defence.

## 10. Jump balls the defenders go up for, and pickup's team throw challenge (PO 12-19, jumpvar-1219)

PO 12-19: "defenders sky for jump ball catches - right now, no matter how arced a hammer is, or how crowded with
defenders the intended receiver is, the defenders never seem to jump and the receiver jumps and gets the catch every
time"; and "check that in pickup the offense uses at least 19 other throws before using the exact same throw again -
seems like most throws are hammers or banked shots, I saw no air bounces; computer offense should always be playing the
throw challenge ... the computer offense may not make that exact same throw again until at least 19 other throws have
been made by the offense"; later the same day: add the disc physics demo's throw to the computer's pickup throws when
it fits, and "the computer thrower must always have a healthy choice: about 10 or more candidate throws at every
decision".

Code: vu_sim `match_/jumpball.rs` (the jump balls), `match_/team_variety.rs` and `match_/bundle.rs` (the team window
and the draw), vu_view `cues.rs` (every jumper reaches up). Measured with vu_sim `tests/jumpvar.rs`:
`cargo test --release -p vu_sim --features match --test jumpvar jb_table -- --ignored --nocapture` (`RS_SEEDS`,
`RS_HSEEDS`, `RS_MODE`, `RS_HUMAN=0|1`, `RS_JV=0` for the before column) and `pickup_rows_table` (200 pickup games).
A **contested aerial** there is a pass whose flight tops 3 m and that comes down with a defender within 2 m of the disc
(while it falls through 1.5-3.6 m); "near" counts those defenders, "jumped" any of them in the air during it.

### What it was: why the receiver won them

Every contested aerial logged over 100 seeded games a mode (the computer on both sides, before the change): 7.5 a game
in a full game, 16.6 in pickup. The receiver came down with it 75 % (game) and 86 % (pickup) of the time with one
defender near, 68 % / 75 % with two, 57 % / 67 % with three or more; realism-1217's jump ball (`contest_`, 51 % to the
receiver) decided only 9 % / 7 % of them. A defender was in the air during 53 % / 62 % of them, but:
- **the defenders' reach for a high disc was not a hand's.** The receiver catches within `REACH` (1.1 m, flat) of her at
  any height up to her jump; a defender counted as at it only within her block reach scaled by the disc's height band
  (`def_rd_`: over 1.2 times her height a block reaches 0.45 of a hand's, over 1.55 times nothing), and her jump was
  never added (`lift` 0 in `contest_defender_`, `catcher_`, `jump_bat_`). For a disc at 2-2.6 m she had to be within
  about 0.6 m of it. So a defender 0.6-1.0 m from the disc at the catch lost 82 % / 93 % of the time, 1.0-1.5 m 94 % /
  99 %;
- **the defenders' jump was not timed.** It went off the moment the disc was within 1.3 m of her and under 3.4 m
  (`jumps_`), once a pass, and was often over before it arrived (the receiver's is timed, `jump_now_`); nobody went up
  for it from further, and nobody moved to where it came down to contest it (the near defenders who did not jump:
  most of them were never within 1.3 m of the disc as it came down);
- **the view drew one jumper a step** (`jump_by`): a defender who left the ground in the same step as the receiver
  lifted off with no reach, so on screen it was the receiver who jumped.
- With the human: her RT jump (`human_jump`) worked, but her reach was the same height band.

### The changes

With `realism_1217` (the view's games) and the new `jv` (on; off = the before column); the drills and the Godot traces
as they were.
- **They go for it.** On an arced pass each computer's defender who knows it is up and can get, at 0.85 of her top
  speed, to a hand's reach (1.1 m) of where it comes down to her jumping reach, from at most 3 m away (`JB_ATTACK`),
  runs there (0.7 m short of the spot on her side: she plays the disc in the air, `JB_SHORT`) and jumps timed to meet
  it (up when it reaches her hands within half a jump, as the receiver's jump always was). The mark and the cup do so
  too when it comes down by them. Every defender's jump is now timed so, not set off the moment the disc is near.
- **One jump ball a pass** (`jb_decide_`). As the disc first comes within a hand's reach of the receiver (1.1 m, her
  jumping reach, 1.8 m or higher), every defender within 1.1 m of it whose reach (her jump, if she is up or still has
  it; the human's defender only with her RT) gets within 0.3 m of it is in it. None: the receiver's catch. Else the
  receiver's chance: 0.55, position (who is nearer the disc where the receiver, attacking it, gets a sure hand to it:
  0.6 m, at most 0.25 s on) +-0.25, reach (her jumping top against the defender's) +-0.15, timing (up while the other is
  not) +-0.08, quickness, +0.1 when the defender trails her (boxed out), -0.1 for each further defender in it, up to
  -0.05 for a hanging disc, up to -0.12 for a fast one; clamped 0.1-0.9. Level, about 0.53. The defence's wins: 19 %
  interceptions (half off a fast disc), the rest knock-aways (`JB_INT`; the 81 / 19 of realism-1217). Everyone in it
  goes up. A defender going for it does not also get the catcher's one try, the leap or the bat at that pass (one
  contest, not several draws); the leap and the bat are now one try a pass (they were drawn every step).
- **The view** draws every player who leaves the ground reaching up (`jump_by` named only the last jumper of a step).
- **Retune** (the game's turnovers): the defence's other one-tries a pass (realism-1217's catcher, layout and reach
  going by) times 0.7 (`D_ONCE_JV`).

### Before and after

100 seeded games a mode, the computer on both sides (before: `RS_JV=0`).

| | game before | game after | pickup before | pickup after |
|---|---|---|---|---|
| contested aerials a game | 7.5 | 7.5 | 16.6 | 17.2 |
| ... a defender jumped (of those with a defender within 1.3 m) | 52.6 % (86.5 %) | 56.4 % (76.9 %) | 61.9 % (91.0 %) | 64.0 % (82.5 %) |
| ... the receiver's, one defender near | 75.0 % | 64.4 % | 86.1 % | 75.9 % |
| ... two near | 67.5 % | 49.4 % | 74.9 % | 64.4 % |
| ... three or more near | 56.9 % | 34.9 % | 67.2 % | 55.5 % |
| ... the defence's wins: knock-away / interception | 84 / 16 % | 84 / 16 % | 87 / 13 % | 81 / 19 % |
| decided as a jump ball (`jumpball.rs`), to the receiver | - | 274, 52.2 % | - | 759, 56.3 % |
| all the sim's jump balls (both models), to the receiver; knock-away / interception | 51.5 %; 81 / 19 | 48.9 %; 79 / 21 | 50.9 %; 80 / 20 | 55.0 %; 79 / 21 |
| defenders who went for it (ran to it), their timed jumps | - | 287, 184 | - | 763, 715 |
| completion | 95.9 % | 95.7 % | 91.3 % | 90.6 % |
| turnovers per point | 0.69 | **0.74** | 1.81 | 2.06 |
| zone possessions | 41.8 % | 42.5 % | 35.1 % | 38.8 % |
| the defence's stops a point: jump ball / catcher / layout / bat + leap | 0.078 / 0.147 / 0.042 / 0.012 | 0.131 / 0.138 / 0.029 / 0.003 | 0.451 / 0.483 / 0.091 / 0.076 | 0.851 / 0.403 / 0.084 / 0.021 |

The PO's game bands (turnovers 0.4-0.7 a point, completion at least 95 %, zone share 40-50 %): completion and the zone
share hold; the turnovers rise from 0.69 to 0.74, 0.04 over the band. The defenders now win about 0.05 more jump balls
a point (1.4 a game) - the change asked for - and the retune of the defence's other one-tries (x0.7) took back about
0.015. Tried and not kept: the defenders going for it from 6 or 4 m (`JB_ATTACK`; 3 m kept), their jump-ball reach
1.3 m (1.1 m, the receiver's own, kept), the thrower holding an arced pass a defender would reach as soon as the
receiver (at the release the receiver is nearly always well ahead: it never fired). Left for the PO: whether 0.74 is
acceptable, or the thrower should place a contested high pass away from the defenders (section 9's suggestion C).

With the scripted human (24 games a mode: her own throws at a team-mate, a row in turn; her defender run by the
computer, "Computer runs my defender"; her RT pressed when a high disc comes down within 1.4 m of her defender):

| scripted human, 24 games | game before | game after | pickup before | pickup after |
|---|---|---|---|---|
| contested aerials a game | 8.2 | 8.3 | 15.5 | 17.0 |
| ... the receiver's, one / two / three or more defenders near | 77 / 76 / 67 % | 62 / 50 / 55 % | 80 / 72 / 78 % | 73 / 56 / 67 % |
| ... a defender jumped (within 1.3 m) | 57 % (90 %) | 54 % (79 %) | 64 % (96 %) | 70 % (92 %) |
| decided as a jump ball, to the receiver | - | 63, 58.7 % | - | 185, 54.1 % |
| her RT jumps; aerials with her defender up, the defence's | 4; 2, 0 % | 12; 8, 50 % | 44; 35, 23 % | 35; 29, 34 % |
| completion, turnovers a point | 96.1 %, 0.59 | 95.6 %, 0.64 | 88.2 %, 2.02 | 86.7 %, 2.31 |

Her RT still works (her defender goes up when she presses it, and is in the jump ball only then: the computer never
jumps for her); with her team on offence her own throws (a row in turn) count into her team's window and are never
refused. These runs are the computer's play with a script for her: nobody has yet played them by hand.

### Pickup: the team's throw challenge, the 28th row, at least 10 to choose from

**Why the PO saw mostly hammers and banked shots** (200 seeded pickup games before the change, 28,596 computer
throws, the computer on both sides): the draw was already uniform (every one of the 27 rows 3.5-4.0 %, none favoured:
no feasibility filter, "ok to throw" test or `pk_mix` weighting skews it; `pk_mix` is the matchups only), but more
than half the rows *look* tilted or overhead: the four hammer rows fly with the disc on its edge (banked over 20 degrees
at the release 100 %), the eight bent rows (inside-out, outside-in, each hooked high) 44-100 %, the floater 28 %: about
13 of the 27 rows, half the throws, read on screen as "a hammer or a banked shot". The air bounces are there: the four
air-bounce rows dip and climb again (0.3 m or more after the release) in 89-100 % of their flights, the touch rows
(`bh_lt`, `fh_lt`) 78-81 %, but that is 6 rows of 27, low and short, and easy to miss among them. And nothing stopped
a repeat: a computer row came again within 19 of its team's throws 44 % of the time (5.6 % straight after itself).

**Now** (`team_variety.rs`; pickup with `realism_1217`; a full game and the drills draw nothing):
- **The 28th row**: the disc physics demo's throw (Help, `demo.rs`: the upside-down backhand rolled all the way over,
  bending out round one defender and back round the next), the bundle's `udbh` row at its full roll, is always one of
  the computer's pickup rows, whatever the "upside-down backhand" setting (that stays the human's). It is checked like
  every row (it must solve to one of the thrower's three looks: distance, space, the receiver, the mark), and it fits
  only a pass of 15 m or more (`DEMO_MIN`; the demo throws it 22 m): drawn at any length it flew under 0.45 s, a dagger
  no receiver reacts to, in 41 % of its throws (53 of 129 in 24 games). So it is rarer than the others (0.8 %).
- **The team window**: each team keeps the rows of its last 19 throws, whoever threw them (its computer players and its
  human's own throws, read from their shape as the view's variety challenge reads them, `row_of_throw`; a throw that
  is no row, the push or the off-hand forehand, fills a place and bars nothing). No reset at a turnover or a point (the
  variety challenge has none either); a new match starts empty. The human's own throws are never limited by it (her own
  Variety throw challenge is the separate, opt-in setting).
- **The candidates** (once a hold, `bundle_draw_`): the rows that get there now (`bundle_weigh_`: any flight of the row
  reaches one of her looks) and are not in the window. Fewer than 10 (`TV_MIN`): the window's rows that get there are
  let back in, the least recently used first, up to 10 - never a hammer-only choice, the top-up is by age. Then one is
  drawn uniformly (the match's seeded generator: the same on both peers) and kept for the hold, as bundle-1217's draw. A
  kept row that stops getting there is drawn again among the candidates without it. "The same throw" is the row: the
  variety challenge counts a band row's four trigger boxes as four throws; the computer's rule bars the row whatever
  the box (stricter, and the draw stays uniform: each row is out of it for the same span).

With 28 rows (the demo throw seldom fitting: 27 in practice) and 19 different ones in the window, 8 or 9 are out of
it, short of 10: so the top-up lets the oldest one or two back in almost every time, and **the PO's two rules meet at
17-18**: most repeats come 17-18 other throws after the last use (the strict "19 others" holds only when the window
holds a repeat or a non-row throw). For the PO: to keep a strict 19 the minimum would have to be 8, or the 10 would
need rows beyond the 28. 200 seeded pickup games:

| | before | after |
|---|---|---|
| computer throws (rows) | 28,596 (27) | 28,941 (28) |
| each of the 27 rows' share | 3.47-3.99 % (1/27 = 3.70) | 3.55-3.82 % |
| the physics demo throw (passes of 15 m or more) | 0 | 228 (0.79 %), none under 0.45 s |
| a computer throw whose row the team threw in its last 19 throws | 44.4 % | 11.8 % (all top-ups) |
| a row thrown again: fewer than 19 other throws between | 67.0 % | 18.5 % |
| ... fewer than 16 | 60.6 % | 0.3 % |
| ... fewer than 8 | 37.1 % | under 0.05 % |
| the holds' draws with 10 candidates / 11-27 / 28 | - | 76.3 % / 23.4 % (each 1.3-1.5 %) / 0.3 % |
| draws topped up from the window | - | 72.6 % |
| draws with fewer than 10 candidates | - | 0 |
| the read's own throw (no row got there) | 0 | 0 |
| flights under 0.45 s (daggers) | | 129 (0.45 %) |
| completion, turnovers a point | 91.4 %, 1.82 | 90.6 %, 1.97 |

Every row is thrown (the air-bounce rows 3.58-3.68 % each, the blade 3.82 %, the scoober 3.69 %, the hammer 3.66 %,
the arced hammer, its own row, 3.69 %, the physics demo throw 0.79 %). Pickup's turnovers rise from 1.82 to 1.97 a
point (the PO 12-19: "it's OK to have more turnovers in pickup"), the jump balls most of it (section above).

Tests (`tests/jumpvar.rs`, the normal run): `pickup_window_and_candidates` (a whole pickup game, the computer on both
sides and with the scripted human: at most 5 % of draws under 10 candidates, every repeat within 19 a top-up, none
within 8, 26 rows or more), `pickup_same_seed_same_game_and_game_untouched`, `row_of_throw_reads_every_row`,
`defenders_sky_in_pickup`; vu_view `cues.rs` `every_jumper_reaches_up`; `bundle_stats.rs` and `realism_acceptance`
now count 28 rows (1/28).
