# Scope: rewriting Battle of Britain in Rust (SUN)

**2026-11-30. A scope, not a plan: nothing has been started.** Written in reply to the PO's request: "scope out
rewriting bob in rust. This would allow integrating it with the other 6 games in sgw."

## 1. Summary

- BoB is about **590,000 lines of C++** that the x86_64 build actually compiles. That is about 19 times the VU
  GDScript (31,200) and 7 times the julia racer (85,000). The other six games are 10k to 85k lines each.
- **The suite's architecture doesn't need BoB to be Rust to integrate it.** Spec section 4.2 already runs every game
  as its own process (`sgw <game>` starts itself again). The C++ engine can be linked into the `sgw` binary as a static
  library behind a `bob` feature and started as `sgw bob`. That gives one executable, one menu, one package and the
  shared lobby, keys and settings, in about **3 to 5 sprints**.
- A full rewrite is roughly **65 to 120 sprints**, done in five stages. At each stage the game must stay playable and
  be proven against the C++ build. The rewrite and the BoB epic (the KAW pilot model and historical work) would
  compete for the same code. It would also end the MA-to-BoB cross-port route, which assumes MA and BoB share their
  C++ ancestry.
- **Recommendation:** do stage R0 (integration without a rewrite) now. Do R1 (the platform layer in Rust) if Windows
  and macOS builds and the shared input, force-feedback and network crates matter for BoB. Decide on R2 to R5 later,
  as a separate PO decision, after the BoB epic's pilot-model work settles.

## 2. What BoB is today (measured with `ninja -t deps` on ~/bob/build64)

| Area | Lines (cpp+h) | What it is | Rust destination |
|---|---:|---|---|
| SRC/3D | 123,500 | renderer: landscape, shapes, effects, cockpits, cameras | Bevy / wgpu (iq_bevy) |
| SRC/MFC | 92,500 | Rowan's campaign front end, an MFC application (362 files): maps, orders, dialogs | Slint (iq_ui) |
| SRC/H | 83,800 | shared headers: item structures, enums, global state | spread over every crate |
| SRC/MODEL | 42,500 | flight model, damage, engines | `bob_sim` |
| SRC/compat | 36,200 | our port layer: Win32/MFC headers, D3D-to-GL (bob_video 5.7k), DirectPlay (1.6k), DirectSound-to-OpenAL, detmath, sgw_link | replaced by iq_* crates |
| SRC/MISSMAN | 34,900 | campaign and mission management, savegames, debriefs | `bob_campaign` |
| SRC/MOVECODE | 30,600 | movement, the per-tick item update | `bob_sim` |
| SRC/COMMS | 24,600 | lockstep multiplayer over DirectPlay, replay record and playback | `bob_net` on iq_net |
| SRC/LIB3D | 22,800 | D3D abstraction, texture manager | wgpu |
| SRC/BFIELDS | 20,900 | battlefield / item tables | `bob_data` |
| SRC/HARDWARE | 18,200 | sound, input, head tracking | iq_input, iq_track, audio |
| SRC/AI | 13,700 | AI pilots, the area of the BoB epic's pilot model | `bob_ai` |
| R* controls | 19,500 | Rowan's own list box, buttons, tabs, edit boxes | Slint |
| replaylab | 9,900 | in-game Replay Lab pane | already shared with MA; Rust later |
| FILES, MATH, INPUT, other | 12,700 | file packs, maths, input | `bob_data`, `bob_sim` |

The data is the original 779 MB install. It can't be redistributed (`bob/packaging/README.md`), and a rewrite
doesn't change that: a Rust BoB still reads the original `.FIL`/`.DIR` packs, shapes and resources, so the loaders
are part of the port.

What already exists and helps a port:
- **Determinism.** The simulation uses a vendored musl libm (detmath), so i386 and x86_64 give the same answers.
  Lockstep multiplayer depends on this. A Rust simulation can link the same C libm and stay bit-identical.
- **Oracles.** `tools/bob_replay_record.sh` and `tools/state_hash_cmp.py` record a flight and compare state hashes
  per tick. `tools/bob_parity.sh` runs the parity gates, and `tools/bob_mp_two_instance.sh` tests two-instance
  multiplayer. A replay is a recorded-input oracle for the simulation stages, as in spec 7.1.
- **The suite link.** `SRC/compat/sgw_link.cpp` already talks to the matchmaker through the `sgw` CLI, and G3 keeps
  that CLI compatible in Rust.

## 3. Option A: integration without a rewrite (R0, recommended now)

| Step | Work | Check |
|---|---|---|
| R0.1 | Build BoB's CMake project as a static library with a `bob_main(argc, argv)` entry. A `bob` feature in the `sgw` crate links it through the `cmake` crate, and `sgw bob` runs it in its own process. | `sgw bob` flies a quick mission. `bob_parity.sh` gives the same result as `build64/bob`. |
| R0.2 | Settings, keys and paths from iq_common, through a small C ABI (cbindgen header) | BoB reads the suite's settings folder. `KEYMAP.md` keys unchanged. |
| R0.3 | Lobby: SGW-9 (LAN discovery, join by address) through iq_net/iq_lobby's C ABI instead of `BOB_DPLAY_HOST` | `bob_mp_two_instance.sh` 9/9 with no environment variables. Joins from the suite lobby (SGW-11). |
| R0.4 | Head tracking (`rowan_headtrack.cpp`) through iq_track | opentrack moves the view with the same data as before |
| R0.5 | Packaging: one AppImage, with BoB data looked up as it is today | `packaging/fresh_test.sh` passes |

Cost: 3 to 5 sprints. Risks: the BoB build's flags must not leak into the Rust workspace, and the racer needs its
FP flags kept as they are (no fast-math, no target-cpu). Port64 (macOS arm64) carries on as C++ work.

## 4. Option B: a full rewrite in stages (strangler pattern)

Each stage replaces a layer behind a C ABI. The game stays playable throughout, and the C++ build is the oracle.

| Stage | Replaces | Lines | Proof | Sprints |
|---|---|---:|---|---:|
| R1 platform | compat video/audio/input/DirectPlay, LIB3D back end, HARDWARE | ~60k (much of it headers) | pixel gates on a fixed frame; MP packets byte-identical; FFB and head-tracking traces | 6–10 |
| R2 simulation | MODEL, MOVECODE, AI, MATH, BFIELDS, COMMS logic | ~140k | per-tick state hashes against recorded replays; two-instance lockstep between a C++ peer and a Rust peer | 15–30 |
| R3 campaign | MISSMAN, logic parts of MFC (allocation, packages, savegames) | ~60k | the same campaign days give the same raids, losses and saves, on all 5 campaigns × 2 sides | 8–15 |
| R4 front end | MFC dialogs, R* controls, dialog resources | ~110k | screenshot gates for every screen; UI crawler click test | 15–25 |
| R5 renderer | 3D, rest of LIB3D: landscape, shapes, effects, cockpits | ~145k | whole-frame pixel gates on fixed views; the PO's eye | 20–35 |
| **Total** | | ~515k Rowan + 36k ours | | **~65–120** |

How the estimate was made: the VU simulation (18,000 GDScript lines) reached tick identity in about a day of one
session. Rowan C++ costs more per line: global state, pointer graphs, unions, and uninitialised reads that the
current behaviour depends on (memory: rowan-port-uninit-and-stub-traps). Treat the range as rough, to within a
factor of two.

Problems that are specific to BoB:
1. **The epic and the port overlap by subsystem; they don't need to pause.** The C++ build is the oracle. A C++
   change in a subsystem that is being translated moves the oracle: the replays have to be re-recorded, and the
   change has to be ported a second time. The fix is to schedule by subsystem: translate the ones the epic isn't
   touching (MODEL, MATH, BFIELDS, the R1 platform layer) while epic work continues in AI and MISSMAN. Once a
   subsystem lands in Rust, its epic work moves to Rust. The epic's `BOB_*=1` revert switches help, because the Rust
   side can carry the same switches and stay comparable with either behaviour.
2. **MA cross-porting stops.** MA upgrades reach BoB by porting C++ to C++ (MA and BoB share the Rowan ancestry and
   the compat layers). Once BoB is in Rust, each MA upgrade has to be translated, unless MA follows later.
3. **Load-bearing bugs.** Lockstep and the parity gates fix today's behaviour, uninitialised reads included. Each
   one needs a decision: reproduce it or fix it. Spec section 3 doesn't allow a behaviour change during a port, so
   the differential gates would need recorded waivers.
4. **Licence.** The Rowan/Empire source licence covers Derivative Works. A Rust translation, and an `sgw` binary
   that links BoB in either language, are very likely Derivative Works. That brings three conditions: no charge,
   the licence text included, and the source supplied with any distribution, accepted before download. The suite
   is non-commercial, but if the whole `sgw` executable falls under these terms, keeping BoB as its own executable
   inside the package is the cleaner line. (This is a reading of LICENSE.md, not legal advice.)

## 5. Questions for the PO

1. **Goal:** is the aim integration (one menu, package, lobby and set of keys), which R0 delivers? Or Rust for its
   own sake (memory safety, one toolchain, Windows and macOS), which needs R1 to R5?
2. **Licence line:** link BoB into the one `sgw` executable, or ship it as a separate executable that `sgw bob`
   starts (spec 4.3 style)?
3. **Order against the epic:** schedule by subsystem (the epic keeps going, and the port starts where the epic isn't
   working), or finish the pilot model in C++ before R2 reaches AI?
4. **Spec:** spec v2 lists BoB as "not part of the suite, unchanged" (section 8.10). If the PO approves, add a
   section 6.8 (BoB) and milestones in a new dated copy of the spec.

## 6. PO decision (2026-11-30) and status

PO: "do R0 now, schedule the rewrite by subsystem".

**R0 status (11-30):**
- R0.1 + R0.3 done as `sgw bob`: crate `crates/games/bob` in ~/sgw/rust (master b75baf5). It finds the
  engine's launcher (the AppImage's `SUN/bob.AppDir/AppRun`, or `SUN/bob-run.sh` in the dev tree) and turns
  SGW_PLAN into the engine's settings (join -> `BOB_DPLAY_HOST`/`BOB_DPLAY_PORT`). While hosting, it announces the
  game with the suite's LAN beacon. BoB stays a separate executable started by `sgw bob`, the licence-safe choice;
  linking it into `sgw` waits for the PO's answer to question 2.
- Correction to section 3: BoB already searches the LAN for hosts (bob 58c0bd2a, BOB-NET-1). SGW-9 is narrower than
  stated: what's left is an address box in BoB's Join screen, and a suite beacon from hosts started inside the game.
- R0.2 (settings through iq_common) and R0.4 (head tracking through iq_track) wait until those crates exist; today
  iq_common has only zoom and palette, and there is no iq_track. R0.5 (packaging) waits until the Rust `sgw` replaces
  `sgw.py` in the AppImage.

**Rewrite schedule by subsystem.** The port starts where the epic is not working. A subsystem's epic work moves to
Rust once that subsystem lands. Each step keeps the C++ build as the oracle.

| Order | Subsystem | Why it goes here |
|---|---|---|
| 1 | R1 platform: audio, input + FFB, the DirectPlay transport (packet format unchanged), then video | no epic work here; it builds the shared iq_input/iq_net/iq_track pieces the other games need too |
| 2 | MATH, FILES and data loaders (BFIELDS, packs) | leaf code; a byte-compare of loaded tables is a quick oracle |
| 3 | MODEL (flight model, damage, engines) | the epic changes it rarely; per-tick hashes on recorded replays |
| 4 | MOVECODE + COMMS logic | lockstep test: a C++ peer against a Rust peer |
| 5 | AI | after the epic's pilot model settles; the epic's `BOB_*` revert switches carry over |
| 6 | MISSMAN + campaign logic in MFC | after the epic's campaign rules (convoy, campfly) settle |
| 7 | front end (MFC dialogs, R* controls) to Slint | screenshot gates exist (doc/screen-parity.md) |
| 8 | 3D renderer to Bevy/wgpu | last: largest, and pixel parity needs the PO's eye |

Each stage gets a PO go-ahead before it starts (spec section 0).

**PO 2026-11-30, question 2 answered: "keep bob as a separate program".** `sgw bob` starts the engine; it is never
linked into `sgw`, so the Rowan/Empire terms stay on BoB's part of the package. To meet those terms the package
build (`packaging/build_sgw_appimage.sh`, stage_sun) puts these beside the engine in `usr/share/doc/bob/`:
LICENSE.md (clause 3.1.1), the source as an 11 MB archive that builds on its own (clause 2.2), CHANGES.txt and a
NOTICE.txt saying the game is modified, since when, and that it may not be sold (clause 3.1.6). These reach the
AppImage at its next build; the 11-30 12:39 AppImage doesn't have them yet. A public download page would still need
an accept-first step (clause 3.1.2).

**PO 2026-11-30 19:03: the BoB translation project is stopped for now.** No Rust translation was started. What stays:
`sgw bob` (R0.1/R0.3), the separate-program decision, the licence files in the package, and the in-game LAN beacon.
R0.2, R0.4, R0.5 and stages R1-R8 are parked until the PO restarts the project. Status at the stop:
~/Documents/261130/261130_1903_rust_ports_status.md.
