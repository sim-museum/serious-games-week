# Defence model (PO 12-15)

The computer's person-to-person defender is no longer glued to her cutter. Code: `rust/crates/vu_sim/src/match_/defence.rs`
(constants at its top), hooked into `defend_` (p6_movement.rs), `look_` / `gaze_at_` (p2_throws.rs) and the walking
drill's defender `mr_mark_` (p7_drills.rs). It runs in every game the view starts (practices, pickup, matches; switch:
`Match::def_model`, set in `vu_view/src/input.rs`; `VU_DEF_MODEL=0` plays the old defender for comparisons). The Godot
port's traces leave it off, so the parity corpora are unchanged.

## Data: what could be measured

**Update PO 12-16:** real footage (two women's college games) has since been measured: docs/REAL_FOOTAGE_DATA.md.
`DM_LAG` 0.25 -> 0.20 s, the read's priors (a first move is a fake 0.25 -> 0.07, the move after a fake 0.10 -> 0.25,
a jab lasts 0.45 -> 0.33 s) now come from it; the bite and the crouch were checked against it and kept; the looks
could not be measured and stay estimates. The paragraphs below describe the 12-15 state and are kept for the record. **Later on
12-16** (docs/AI_MOVEMENT.md, the footage pace, the view's games): a person-to-person defender follows her cutter at
the cutter's pace as she sees it (her picture from this model) instead of sprinting whenever 1.2 m off her spot, and
keeps 1.8 m off a cutter who walks or stands (the footage's marking pairs); the lag, the looks, the read and the bite
are unchanged.

**No usable footage exists on this PC.** Searched on 2026-12-15: `~/gold standard/` holds only flight and racing sim
recordings (bob, free falcon, ma, julia racer); `~/Videos/` holds twelve screen recordings of this suite's own games
(checked with gst-launch-1.0 frame grabs, one a minute); `~/sgw/TUE` has no video. The broadcast footage of a final and
a semifinal that earlier sessions counted (see `PRODUCT_BACKLOG.md` of the Godot repo: "WL_REACT 0.25 s, the footage's
defender lag", "MR_RESETS, the final's marks") is no longer on disk, so nothing here was re-measured from video. The
drill sheets from the drill website (the "flix" PDFs, once in `~/Documents/261115`) are no longer on disk either; the
drill set-up below follows the PO's instruction (receiver much closer to the thrower) and the drill's description kept
in the Godot repo's backlog.

So every number below is either **(R)** carried over from the earlier footage count recorded in this repo, or **(E)**
an estimate from coaching and sports-science literature, chosen to sit at average club-player level. None is a new
measurement. They are model constants that a future footage count should replace.

## The three elements

| | Constant | Value | Source |
|---|---|---|---|
| **1. Lag** | `DM_LAG` | **0.20 s** (was 0.25) for the average player; with the players' qualities (docs/PLAYER_QUALITIES.md) x (1 - 0.2 x quickness z): 0.16-0.24 s, and up to 15 % longer on empty legs (sim: quickness 0.85 / 0.5 / 0.15 -> 0.183 / 0.208 / 0.225 s) | **measured** (REAL_FOOTAGE_DATA.md): eyes-on defender turns after a plant 0.15-0.35 s, median 0.20 (n 5); marks answering a pivot median 0.20 (n 8) |
| **2. Attention** | view half-angle `VIEW_HALF` | 80 deg each side | (existing) |
| | head turn `GAZE_RATE` | 450 deg/s (a turn from the thrower to a cutter behind her takes about 0.4 s) | (existing, E) |
| | looks at her cutter while watching the thrower, `DM_LOOK_EVERY` | every 0.7-1.3 s | (E) the old GLANCE_AFTER 0.8 s; coaching cue "check your player every second" |
| | looks at the thrower while watching her cutter, `DM_LOOK_DISC_EVERY` | every 1.2-2.2 s | (E) |
| | a look lasts `DM_LOOK_FOR` | 0.35 s | (existing GLANCE_FOR, E) |
| | what holds her eyes | her cutter while she is seen moving (>= 1.0 m/s), else the thrower; in the walking drill (she stands between them, the throw only goes into the lane) the receiver | (E) |
| | unseen, she carries the last run on for at most `BLIND_CARRY` | 0.5 s | (existing) |
| **3. Anticipation** | the read of a cutter: P(a move is a jab that is reversed), separately for a first move and for the move after a fake; the jab's length | priors **0.07 / 0.25, jab 0.33 s** (were 0.25 / 0.10 / 0.45 s), weight 2 moves; each move seen moves the read 30 % of the way (`DM_LEARN`); half confidence at 3 moves | priors **measured** (this model's classifier on 821 real moves); the weights (E) |
| | a jab | a move reversed (>= 110 deg) within `DM_JAB_MAX` 1.0 s; a move of 1.0 s or more, or a turn under 110 deg, is real | (E) |
| | believes a fake (fake > real) | does not follow the jab all the way; sets off the other way **one lag before** the reversal she expects (perfect read = the old glued defender) | PO 12-15 |
| | believes it real | runs `DM_COMMIT` 0.3 s x belief ahead of it | (E) |
| | **the bite** | a jab (under 1.0 s) reversed when she believed the move real: she keeps driving the wrong way `DM_BITE` 0.6 s x belief (0.25-0.45 s in play), upright (crouch 0) | (E) |
| **Crouch** | change-of-direction and braking acceleration x (1 - 0.15 + 0.3 x crouch) | crouched 1.15, upright 0.85 of the old value | (E) game choice; the direction of the effect (a lower centre of gravity turns faster) is the coaching and biomechanics consensus, its size is not measured |
| | into a crouch / out of it | 0.15 s / 0.4 s; a turn of more than 50 deg or a plant crouches her; a defender within 15 m of the disc keeps 0.7 (ready stance), a cutter waiting 0.4 | (E) |
| | drawn | hips down 0.16 m at full crouch (`athlete.rs CUT_DROP`) | (E) |

**The questions asked, answered as far as this PC allows:**
- *What lag time?* 0.20 s from the cutter's change of direction to the defender starting to follow, when she sees it
  (measured from footage, PO 12-16; was 0.25 s). Measured in the sim (test below): 0.208 s.
- *What model of cutter intent does the defender hold?* A per-cutter read of how often a move is a jab that is
  reversed (a fake), for a first move and for the move after a fake, and how long the jab lasts (E: the structure is
  the coaching description of reading a cutter's "tell"; the numbers are priors that the game's own play then learns).
- *How often does the defender glance around?* Looks at her cutter every 0.7-1.3 s while watching the thrower; at the
  thrower every 1.2-2.2 s while watching a cutter on the move; each look 0.35 s (E). In AI-against-AI matches with the
  model: see the balance table (looks per minute, share of time with her back to her cutter).
- *How often does she turn her back, and what happens then?* Whenever she is between her cutter and the thrower and
  watches the thrower (or turns her head to look at it). A cut then costs her the time to notice it (her next look or
  the cutter coming into her 160 deg of sight, plus the head turn) and then the lag (sim: back turned 0.6 s -> she
  follows after 1.0 s; 1.0 s -> 1.38 s; eyes on 0.31 s). The computer's cutters already cut when their defender has
  not seen them for 0.35 s (`blind_cut_`, unchanged).

## The walking drill (the acceptance test)

"You receive" (practice `moving_recv`): the thrower, the defender between her and the receiver, the receiver walking.
Set-up with the model: the receiver 2.5-4 m from the thrower and up to 1.5 m to the side (was 3-8 m and 3 m); the pass
comes from 2 m (was 3 m). The defender keeps the lane from her picture of the receiver (no more fixed steps), looks
between the receiver and the thrower, reads the receiver's moves, and bites on a fake after real moves.
"Walking, defence" (`walk_def`): the receiver 3.5-5 m from the thrower and up to 2 m to the side (was 6-10 m and 4 m).

## Checks

`cargo test -p vu_sim --features match --test defence_model` (headless sim, no window):
- `the_defender_follows_a_turn_one_lag_late_when_she_sees_it`: her goal turns 0.208 s after the receiver turns
  (0.250-0.258 s with the 12-15 lag of 0.25 s).
- `with_her_back_to_the_receiver_she_must_notice_first`: her eyes held on the thrower 0.6 s / 1.0 s while the
  receiver walks off: she follows after 0.95-0.97 s / 1.33-1.34 s (eyes on: 0.26-0.27 s).
- `a_receiver_who_fakes_the_same_way_every_time_is_read`: the same 0.5 s jab and reverse, ten reps: the widest lane
  per rep 32.5, 20.4, 13.6, 13.0, 11.6, 10.9, 10.1, 9.3, 8.4, 8.0 deg (the pass needs 20); read: fake 0.97, jab 0.51 s.
- `a_fake_after_real_moves_makes_her_bite_and_the_pass_comes` (the acceptance test, the drill as played): four real
  walks, then a sharp 0.45 s jab and away: she bites in 4 of 4 seeds and the pass is caught in 4 of 4.
- `trace_the_walking_drill_fake` (`--ignored`, `DM_TRACE=<csv>`): one real walk, a stand, a 0.45 s jab and away, seed 3:
  with the model the lane opens to 21.8 deg and the pass is thrown 0.90 s after she walks away; the old defender (old
  3-8 m set-up) keeps it at 17.4 deg.
- `a_quick_defender_reacts_sooner_than_a_slow_one`: quickness 0.85 / 0.5 / 0.15: 0.183 / 0.208 / 0.225 s.
- `footage_comparison` (`--ignored`): the numbers measured in the footage (speeds, time running, nearest opponent,
  fakes), from AI play, for REAL_FOOTAGE_DATA.md.
- `crouched_she_turns_round_faster_than_upright`: 5 m/s to the other way: crouched 0.250 s, upright 0.275 s, old 0.292 s.

## Balance (AI against AI, as the view plays: continuation cuts and the adapting defence on)

`DM_SEEDS=10 DM_SECS=300 cargo test --release -p vu_sim --features match --test defence_model balance -- --ignored
--nocapture` (10 seeds x 300 s each, headless):

| defence | model | throws | completion | mean hold | bites /min | looks /min per defender | back to her cutter |
|---|---|---|---|---|---|---|---|
| each team's own (the computer's default: zone) | old | 808 | 89.2 % | 2.10 s | - | - | - |
| | **new** | 832 | 89.5 % | 2.07 s | 4.5 | 16.3 | 11.8 % of the time |
| person to person, both teams | old | 482 | 86.7 % | 4.11 s | - | - | - |
| | **new** | 523 | 86.6 % | 3.92 s | 8.7 | 16.7 | 12.9 % of the time |

With the players' quickness and stamina on as well (`DM_QUAL=1`, as the view's games play; 8 seeds x 300 s): default
90.5 % (old) / 91.6 % (model), hold 2.03 / 2.19 s; person to person 84.0 % / 86.6 %, hold 4.41 / 4.17 s (about 380
throws each: a standard error near 1.8 points), bites 9.2 /min, back to her cutter 12.6 % of the time.

With the measured constants (PO 12-16, REAL_FOOTAGE_DATA.md has the full table): default 89.6 %, person 86.9 %
(qualities off, 10 seeds); with the qualities on (8 seeds) default 88.4 %, person 86.4 %, bites 9.3 /min.

The computer's cutters' moves read in those matches: 5426 real, 241 fakes (they fake rarely, so their defenders mostly
commit and cover a real cut tight; a fake then bites). Completion is unchanged within noise: the looser lag is paid for
by the read of each cutter and the crouch, so the defence stays at the club level it was tuned to.

## Pictures (`/home/user/sgw/out/ult-defence-1215/`, offscreen renders in a private headless compositor)

- `walking_drill_fake_after_model_behind.png` / `..._before_old_behind.png`: the walking drill from behind the receiver,
  8 frames from just before the jab to 1.9 s after (a real walk, a stand, a 0.45 s jab, away; the same keys both
  times; before = `VU_DEF_MODEL=0`, which also has the old 3-8 m set-up). With the model the defender follows the jab,
  bites, the receiver walks away and catches the pass; the old defender stands.
- `walking_drill_fake_after_model_side.png` / `..._before_old_side.png`: the same from a high side camera.
- `walking_drill_fake_topview_sim.png`: the sim's own positions (trace test above), the bite in orange, her looks.
- `f4_defender_window_walking_drill_t380.png`, `..._t470.png`: the F4 window ("your defender") on the drill's
  defender at the jab and as the receiver walks away.

## Limits

- Since PO 12-16 the lag and the read's priors are measured (REAL_FOOTAGE_DATA.md); the looks, the commit and the
  lag's spread are still estimates.
- Verified only in the headless sim and in offscreen renders; not yet played by a person on a desktop.
- The read is of fakes and their timing, not of a favourite side or depth (a cutter who always goes under the same way
  is not shaded for); the existing team-level learning (`leaning`, `adapt.rs`) still covers the thrower's habits.
- Zone defenders are unchanged (no person to read); the thrower's mark keeps its own model (`p3_mark.rs`).

## The human's defender (PO 12-17)

"In TUE, there should be a setting to let the computer run your player for you on defense, off by default. By
default, your player doesn't move on defense unless you move it. (Of course catching and blocking if the disc is close
is handled by the computer, but running is by default only if directed by joystick or arrow keys)"

Before: with the stick untouched, the computer ran the human's defender as one of its own (`ai_goal_`: to her mark,
her zone spot, the mark on the thrower, help, the run to a disc thrown to her receiver), except in the first-person
view (item 18, `own_player_stays`) and in a game with seats (every human seat stood). Now (`vu_sim`
`match_/autodef.rs`, `Match::def_by_stick`, set by the view's games):

- **Computer runs my defender: OFF** (the default, Settings, each player her own): on defence her player stands where
  she is (slows to a stop: no running, marking, cutting or covering of the computer's) and moves only with the left
  stick, the arrows or WASD. The computer still plays a disc whose flight passes within her layout reach
  (`AUTO_DEF_REACH`, 2.4 m): it goes for it as for any defender, and the catch, block or knock-away is resolved as
  before. Her look, the head turns, the lag and the ready crouch of the defence model run as for every defender (none
  of them moves her). Jump (RT, 9) and lay out (LT, 7) are hers as before.
- **ON**: the computer runs her as a computer's defender of her assignment (person or zone, the team's defence). A push
  of the stick takes her over at once; when it is let go she is still the player's for `AUTO_DEF_GRACE` (1 s, she slows
  to a stop), then the computer runs her again.
- The HUD's defence line says which: "YOU MOVE ONLY WITH THE STICK OR ARROWS", "COMPUTER RUNS YOU (STICK: TAKE OVER)".
- Two players at one computer: `[play] auto_def` and `auto_def2` in settings.cfg. A joined computer tells the host its
  players' settings (`Msg::AutoDef`); the host's sim, the only one, reads each seat's (`seats[i].auto_def`).
- Practice drills and pickup follow the same setting wherever the human defends. Lining up for a pull places her as
  before. Checks: `vu_sim/tests/auto_defender.rs`.
