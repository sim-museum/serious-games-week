# sgw: one Rust executable for the Serious Games Week suite

**Specification, version 1 (2026-11-26).** Written on the old PC for the Claude instance that develops the games on the
new PC, the BOSGAME M5 (Ryzen AI Max+ 395, Radeon 8060S, 128 GB unified memory, Ubuntu 26.04).

**Status: a plan, nothing built.** The PO (product owner, the user) approves each milestone before work starts. Read
section 14 (working rules) before touching any repository.

---

## 0. Read this first

1. This document follows a discussion with the PO on 2026-11-26 about rewriting the games in Rust. The PO's direction:
   - Rust for the game logic, **Slint** for the board and card game interfaces, **Bevy** (eventually) for Vancouver Ultimate.
   - **One executable** for the whole suite.
   - **Keep** the Julia solver of julia racer and the external engines used by Go and chess.
   - Networking that works on a LAN with no setup and over the internet **without a central site**: anyone can run a
     matchmaker, and matchmakers federate.
   - LLM analysis through **whatever model runs locally** (Nemotron 3.5 Super 120B on the M5), replacing calls to the `claude` CLI.
2. The per-game handoff notes in this folder (`<App>_dev_package/HANDOFF.md`, `jrpkg-usb/README.txt`) describe each
   game's current state, paths and tests. This specification does not repeat them; read them for the game you work on.
3. Nothing here overrides a PO instruction given later. When this document and the PO disagree, the PO wins; note the
   change in section 15 of a new dated copy of this file.

---

## 1. Purpose

Replace six separately packaged programs (five Python/PyQt6 AppImages plus a Godot game, and the julia racer's Python
launcher) with a single Rust program, `sgw`, that:

- runs every game from one menu and one install,
- shares one implementation of keys, zoom, command palette, settings, networking, lobby and LLM analysis,
- keeps every game's current behaviour, proven by differential tests rather than by inspection,
- keeps the external programs that do the heavy lifting (KataGo, Fairy-Stockfish, lc0, the Julia simulation, libdds),
- stays compatible with the existing `sgw` matchmaker client that MiG Alley, Battle of Britain and FreeFalcon call.

---

## 2. Starting point (measured 2026-11-26)

### 2.1 The games

| Game | Repo (local path) | Code today | External parts kept | Network today | Calls an LLM |
|---|---|---|---|---|---|
| bridgeIQ | `~/sgl/FRI/bridgeIQ` | Python: backend 50,000 lines, ui 40,800, network 2,300 (PyQt6, numpy) | libdds (C++, C API); the reference program under Wine and `~/sgl/FRI/biq_harness` (development only) | Qt TCP, port 7777; `serious_games_week.py` calls `sgw announce/list` | yes: deal analysis, end of hand, compare replay (`claude_code_enabled`, off by default) |
| pokerIQ | `~/sgl/MON/pokerIQ` | Python 26,400 lines (19,700 in `pokerIQ.py`), PyQt6 | Wine reference program (development only) | Qt TCP, port 7778 | yes: critiques and session annotation, `claude -p` with a pinned Opus model and thinking, 240 s timeout; `~/sgl/MON/claude_annotate_poker.sh` |
| Kramnik chess | `~/sgl/WED/kramnikChess` | Python 9,700 lines (own rules engine, no chess library), PyQt6, 3D board from `assets/board3d/pieces.npz` | patched Fairy-Stockfish and lc0 (UCI), Kramnik and Maia networks | TCP JSON lines, port 47810 (`kramnikchess/net.py`) | no |
| Go (KaTrain fork) | `~/katrain-fork` | Python about 23,000 lines, Qt front end in `katrain/qt/` beside Kivy | KataGo (GTP and JSON analysis), main and Human-SL networks | TCP JSON lines, port 47830 (`katrain/core/netplay.py`) | no |
| Vancouver Ultimate (VU) | `~/sgl/SAT/ultimate` | GDScript 31,200 lines in Godot 4.7.2: sim 18,000 (`match.gd` 14,945), view 9,000; 286 test scripts (local-only) | Godot (stage 1), Blender asset pipeline | none (only the head tracker, UDP 4242, local) | no |
| julia racer | `~/jrpkg` (from `jrpkg-usb`) | Julia 85,000 lines (ModelingToolkit, OrdinaryDiffEq, GLFW, ModernGL); Python launcher 19,500 lines (`demo/native/juliaRacer.py` and tabs) | **the whole Julia simulation and renderer**, the force-feedback code, the community car and track data | UDP peer-to-peer poses, port 47700, packet magic `JMR1` (`demo/native/netplay.jl`) | not checked |

### 2.2 The existing matchmaker (`~/serious-games-week`)

- `server.py` (420 lines, Python stdlib, SQLite) and `sgw.py` (194 lines, the client CLI the games call).
- Anyone can run one; the player chooses it with `sgw url <url>` (`~/.config/sgw/url`) or `$SGW_URL`. The PO's LAN
  matchmaker: `http://192.168.254.57:8090`.
- HTTP API (full text in the `server.py` docstring): `GET /api/categories`, `GET /api/today?tz=`, `GET /api/games`,
  `POST /api/games`, `POST /api/games/<id>/heartbeat`, `DELETE /api/games/<id>`, `GET/POST /api/chat`, `GET /`.
- Client commands: `sgw url`, `sgw today`, `sgw list --game G [--json]`, `sgw announce --game G --port P --title T
  [...]` (stays listed while its stdin is open), `sgw chat [--follow]`, `sgw say`. Exit codes 0 ok, 2 no matchmaker,
  3 refused, 4 network error.
- Only identical builds are matched (`build` = git commit). Each weekday has a suggested category
  (`categories.json`); any game may be started on any day.
- Callers outside this suite: **MiG Alley and Battle of Britain** (UDP 47624, DirectPlay-style), **FreeFalcon** (2934).
  They call the CLI and must keep working unchanged.

### 2.3 Current package sizes

AppImages: Go 458 MB, Kramnik chess 205 MB, VU 150 MB, bridgeIQ 128 MB, pokerIQ 103 MB (1,044 MB together).
julia racer: code 417 MB, community data 4.8 GB (cars 3.4 GB, tracks 1.2 GB), reference recordings 11 GB (development
only), Julia packages about 8 GB after `setup.sh`.

---

## 3. Goals and non-goals

### Goals

- G1. One executable `sgw`, one AppImage, one settings folder, one key scheme across all games.
- G2. Every ported part is shown equivalent to the current version by differential testing before it replaces it.
- G3. The existing `sgw` CLI and matchmaker HTTP API stay backward compatible.
- G4. LAN play with no configuration; internet play with no central site.
- G5. Encrypted, authenticated connections for all suite games.
- G6. LLM analysis through any OpenAI-compatible local server; off until the player turns it on.
- G7. Hardware support unchanged: the force-feedback wheel, opentrack head trackers, gamepads (including the PO's
  Nintendo-layout pad).

### Non-goals

- Rewriting KataGo, Fairy-Stockfish, lc0, libdds or the Julia simulation.
- Changing any game's rules, strength, AI behaviour or measured physics as part of the port. Improvements come after
  a game's port is accepted, as normal sprints.
- Moving VU to Bevy in the first pass (section 6.6: stage 2 is optional and comes last).
- Running the reference programs under Wine from `sgw`. The harnesses stay as they are.
- Pushing anything to GitHub (section 14).

---

## 4. Architecture

### 4.1 Cargo workspace

```
sgw/                         (workspace root; repository location: open question Q1)
  Cargo.toml                 (workspace; pinned versions of Slint, Bevy, quinn, PyO3)
  crates/
    iq_common/               keys, numpad zoom, command palette, settings, paths, logging, theme
    iq_engine/               external engine processes: UCI, GTP/KataGo JSON, Julia child process, lifecycle
    iq_net/                  QUIC transport, v1 compatibility transport, mDNS, NAT mapping, identity, password auth
    iq_lobby/                matchmaker server and client (the current server.py + sgw.py in Rust), federation
    iq_llm/                  OpenAI-compatible client, server management, request queue, schemas, validation
    iq_track/                opentrack UDP head-tracker reader
    iq_ui/                   shared Slint components (bidding box style buttons, panels, dialogs, palette)
    games/
      kramnik/               rules, engine glue, network protocol, Slint screens, 3D board view
      poker/                 engine, bots, advisor, metrics, network, Slint screens
      bridge/                backend (bidding, play, inference), network, Slint screens
      go/                    game tree, KataGo glue, advice (go_insight, go_story), Slint screens
      racer_launcher/        launcher, garage, setups, guides, calibration screens; starts Julia
      vu_sim/                VU simulation library, engine-free (stage 1)
      vu_view/               Bevy view (stage 2, optional)
    sgw/                     the binary: menu, subcommand dispatch, re-exec
  tests/                     cross-crate tests
  tools/                     differential-test drivers (Python side), fixtures
```

Each game crate builds on its own behind a Cargo feature (`--features kramnik`), so a single game can still ship as its
own program. The `sgw` binary enables all of them.

### 4.2 One binary, several processes

winit, which both Slint and Bevy use, allows only **one event loop per process** (on macOS a second one fails outright).
So `sgw` is a multi-call binary that starts itself again for each game:

```
sgw                          the Slint menu: the week, today's category, every game, the lobby
sgw bridge | poker | chess | go | racer | ultimate     one game, its own process and window
sgw serve [--port 8090]      run a matchmaker (the Rust server.py)
sgw url | today | list | announce | chat | say         the existing client commands, same flags and exit codes
sgw setup wheel              the one-time force-feedback wheel install (section 9.1)
sgw llm status | test        LLM backend check (section 10)
sgw doctor                   environment report: GPU, engines found, ports, matchmaker reachable, LLM reachable
```

Choosing a game in the menu runs `sgw <game>` as a child process with the menu's settings path and matchmaker URL
in its environment. The menu stays open (or exits, a setting).

Process picture while playing Go online with analysis on:

```
sgw (menu)
  └─ sgw go ──────────── QUIC ─────────── other player's sgw go
       ├─ katago (GTP / JSON analysis)
       └─ HTTP ── llama-server (Nemotron), shared by all games, started by sgw on demand
```

### 4.3 What stays outside the executable

| Part | Why |
|---|---|
| KataGo, Fairy-Stockfish, lc0 and their networks | separate programs over text protocols; lc0 and Fairy-Stockfish are GPLv3, and separate processes keep their licence off the suite's code |
| Julia runtime, packages, the racer simulation and renderer | must run as Julia; separate process (embedding through `jlrs` is possible but brings no gain) |
| community car and track data for the racer | data, 4.8 GB, shipped as an optional second download |
| the force-feedback kernel driver (hid-tmff2, tmdrv, udev rules) | kernel side; installed once with sudo |
| llama-server and the model weights | shared by every program on the PC; crash and memory isolation |
| the reference programs under Wine and the harnesses | development only |

libdds is linked into the executable (Apache 2.0 allows it), through its C API.

---

## 5. Shared crates

### 5.1 iq_common

- **Keys.** One definition of the keys shared today by bridgeIQ and pokerIQ (`ui/numpad_zoom.py`,
  `ui/command_palette.py`) and Kramnik chess (`kramnikchess/numpad_zoom.py`), replacing the rule "edit one, copy to the
  others". Keep each game's exceptions (Kramnik keeps `install(app)` without function keys so its F4 stays).
- **Settings.** `~/.config/sgw/` (XDG), one TOML file per game plus `sgw.toml`. On first run, import each game's
  existing settings (`~/.config/bridgeIQ/`, `~/.config/kramnikChess/`, `~/.katrain/config.json`, `~/.config/juliaRacer/`,
  pokerIQ's config, VU's Godot `settings.cfg`), never modifying the originals.
- **Paths.** Absolute `/home/m/...` paths in old configs resolve through the `/home/m` link described in the handoff
  notes; new code never writes absolute home paths.
- **Logs.** Each game keeps its own log format where tools or tests read it (bridgeIQ `DATA/LOG`, pokerIQ
  `poker_log_*.txt`); differential tests compare them.

### 5.2 iq_engine

- Spawns, monitors and stops engines; restarts a crashed engine and tells the game.
- UCI (Fairy-Stockfish, lc0), GTP and KataGo's JSON analysis protocol. Ports the current Python glue's exact command
  sequences first (same options, same `go` limits), so engine outputs can be compared.
- Engine and network paths come from the game's settings, as today. Backend choice for lc0 on the M5: OpenCL or CPU
  (no CUDA on an AMD GPU). KataGo: the OpenCL build, which tunes itself on first start.
- The Julia child process for the racer: same command line and environment the PyQt launcher builds today
  (`find_julia()`, QProcess environment), so the Julia side cannot tell the difference.

### 5.3 iq_net, iq_lobby

Section 8.

### 5.4 iq_llm

Section 10.

### 5.5 iq_track

Section 9.2.

### 5.6 iq_ui

Shared Slint components: buttons and panels in the suite's look, the command palette, zoom handling, dialogs (connect,
host, password), the analysis panel (streams text, holds links), a score table component. Each game's Slint screens use
these.

---

## 6. Per-game porting plans

Order (PO-approved direction, 2026-11-26): Kramnik chess (pilot), racer launcher, pokerIQ, bridgeIQ, Go, VU stage 1,
VU stage 2 (optional). Each game: freeze sprints on the parts being ported, port, verify (section 7), PO play-tests,
accept, then sprints resume on the Rust version.

### 6.1 Kramnik chess (pilot)

- Port: rules engine, move generation and legality, SAN, game records, personalities, academy, puzzles, analysis screen,
  network protocol, 3D board.
- Keep: Fairy-Stockfish and lc0 builds and nets (rebuild them on the M5 with `engine/build_engine.sh`,
  `build_lc0.sh`, `build_lc0_opencl.sh`).
- 3D board: a wgpu or OpenGL view embedded in the Slint window (Slint supports rendering a custom GPU view under or
  inside its scene). Mesh from `pieces.npz` converted once to a Rust-readable format at build time.
- Verification: perft-style move counts on a large position set, identical legal-move lists and SAN for every position
  in the game database and puzzle set, identical engine command sequences for the same game, network protocol
  interoperation between the Python and Rust versions (section 8.2).
- Pilot purpose: prove Slint against the PO's standards, the 3D view, the shared crates and the differential method,
  on the smallest codebase.

### 6.2 julia racer launcher

- Port: the launcher (`juliaRacer.py`, `garage_tab.py`, `garage.py`, `classic_setup.py`, `guides_tab.py` and friends) to
  Slint.
- Keep: everything in Julia, including input (GLFW), force feedback (`ffb.jl`, `ffb_sdl.jl`), calibration streaming
  (`joyserver.jl`), netplay (`netplay.jl`), physics and rendering.
- The Rust launcher starts Julia exactly as the PyQt launcher does and reads `joyserver.jl`'s JSON lines for the
  calibration screen. Calibration keeps GLFW's axis numbering (the reason `joyserver.jl` exists).
- Verification: for each launcher action, the Julia command line, environment and written files (`joystick.conf`,
  `joystick_profiles/`, setups) are byte-identical to the PyQt launcher's. The racer's gates (`tools/gates.sh`) still
  pass, since nothing in Julia changes.

### 6.3 pokerIQ

- Port: game engine, hand evaluation, bots and styles (`poker_iq/`), God Mode, Show Tells, Theory of Mind boards,
  advisor, metrics dashboard, text mode, network play.
- Break up the 19,700-line `pokerIQ.py` along these lines during the port.
- Verification: with the same seed and the same random stream (port Python's Mersenne Twister and consume it in the
  same order), every hand of a long bot match is identical: deals, actions, pots, showdowns, log lines. Text mode output
  identical.

### 6.4 bridgeIQ

- Two steps:
  1. **Backend first, behind PyO3.** Port `backend/` (bidding in Precision, 2/1, SAYC, Acol, French; card play with
     libdds and Monte-Carlo; inference modules `decl_infer`, `disc_read`, `learned_infer`, `play_infer`) to Rust, exposed
     to the existing Python through PyO3, module by module. The PyQt interface keeps running throughout.
  2. **Interface second.** Port `ui/` (40,800 lines) to Slint once the whole backend is Rust.
- Keep: libdds, the learned model weights in `~/bridge_data/learned_infer` (read from Rust; numpy inference becomes
  plain Rust or `ndarray`), every `BIQ_*` switch with the same default.
- Keep the command-line and text-mode interfaces the harness uses (`main.py --check`, `--textmode`, match runs), so
  `~/sgl/FRI/biq_harness` keeps working unchanged against the Rust version.
- Verification: bidding is deterministic, so for at least 100,000 deals, in every system and every `BIQ_*` switch
  setting, every call of every auction is identical. Card play: identical cards for identical sampled layouts (inject the
  samples) or an identical random stream; then match results on held-out deals within noise. The existing test scripts
  (`test_refprog_match_fixes.py` about 1,000 checks, `test_bidding_systems.py`, `test_bid_sim.py`, `test_dd_cards.py`,
  and the rest) run unchanged against the PyO3 backend.
- Gain to measure after acceptance: Monte-Carlo samples per second, and the strength gained by spending the speed on more
  samples (the PO's priority for bridgeIQ is strength, not speed).

### 6.5 Go

- Port: game tree, SGF, KataGo glue, the Advice tab (`core/go_insight.py`, `core/go_story.py`), undo as a kept variation,
  the tree view, network play.
- Consequence to confirm with the PO (Q4): the Rust version is a new program, no longer a KaTrain fork; merges from the
  original project end. KaTrain is MIT licensed, so this is allowed; keep its notice.
- Verification: identical SGF in and out, identical KataGo queries for the same positions, identical Advice text for a
  fixed set of games (`tests/test_go_insight.py` cases as fixtures).

### 6.6 Vancouver Ultimate

- **Before anything:** the ULTIMATE-65 to 68 work (33 files) was uncommitted at packing, and ULTIMATE-67 item 1 (zone
  balance) is in progress. Finish, run the suite, commit (local) first.
- **Stage 1: `vu_sim`, an engine-free Rust library.** Port `scripts/sim/` (`match.gd`, `throw_solver.gd`,
  `disc_flight.gd`, `throw_bundle.gd`, `intro.gd`, and the rest) to Rust. Godot calls it through **gdext** (godot-rust), so
  the game keeps running in Godot while the port happens, file by file.
  - Verification: same seed and same recorded pad inputs into the GDScript sim and the Rust sim; positions, disc state,
    possession, calls and score identical tick by tick at 120 Hz. Then the probes against the footage measurements in
    `~/ultimate_re/gold` must still match. Then the 286 test scripts.
  - Watch for: GDScript float is 64-bit and int is 64-bit, Rust code must use `f64`/`i64` where GDScript did; GDScript
    `%` and integer division semantics; Dictionary iteration order (insertion order) vs Rust `HashMap` (use
    `IndexMap`); `randf()`/`randi()` streams (port Godot's PCG32 to get identical streams).
- **Stage 2 (optional, PO decides after stage 1): `vu_view` in Bevy.** Athletes from the existing `.glb` files, Bevy
  animation graphs replacing the AnimationTree, the bone adjustments (`head_look`, `hand_reach`, `foot_lock`, `grip`,
  `composure`), park, camera, HUD, replay. The sim crate plugs in unchanged. Verified by the PO's play-testing; no
  differential test exists for the view.
  - Bevy is before 1.0 and breaks its API every few months: pin one version in the workspace and upgrade deliberately.
  - Bevy has no editor; VU uses one `.tscn` and builds its scenes in code, so the loss is small.
  - Edit-and-run is slower than GDScript reload; use Bevy's dynamic linking feature in development builds.

---

## 7. Verification method (all games)

### 7.1 Differential testing

For each module ported: the Python (or GDScript) original and the Rust version run on the same inputs, and the outputs
must match exactly (deterministic parts) or within a stated statistical bound (sampled parts, only after exact
comparison with injected samples has passed).

- Drive both from one harness. For Python games, the Rust module is loaded through PyO3 next to the original, and the
  harness calls both. For VU stage 1, a headless Godot script calls both the GDScript and the gdext implementation.
- Corpora: large and fixed (bridge deals, poker seeds, chess positions, Go games, VU recorded input sessions), stored
  with the test tools, never regenerated between comparisons.
- A mismatch is reduced to the smallest input that shows it, fixed, and that input is added to the corpus.

### 7.2 Translation pitfalls checklist

| Pitfall | Python / GDScript | Rust | Rule |
|---|---|---|---|
| floor division and modulo | `-7 // 2 == -4`, `-7 % 2 == 1` | `-7 / 2 == -3`, `-7 % 2 == -1` | use `div_euclid` / `rem_euclid` or explicit floor helpers |
| integer size | Python unbounded | fixed width, overflow panics in debug | `i64` default; check overflow paths |
| dict order | insertion order | `HashMap` unordered | `IndexMap` wherever iteration order can matter |
| sort stability | stable | `sort` stable, `sort_unstable` not | never `sort_unstable` in ported logic |
| random streams | Python MT19937; Godot PCG32; numpy PCG64 | different defaults | port the exact generator; consume in the same order |
| float formatting in logs | `repr`, `%.2f` | `{}` differs | port the formatting function, compare logs |
| float operation order | as written | as written | do not "simplify" expressions; keep the order |
| exceptions | broad `except` | `Result`, panics | map each caught case explicitly |
| runtime switches | `BIQ_*` env and config read at use | | keep reading them the same way and at the same moments |

### 7.3 Acceptance per game

A game's Rust version replaces the old one when: (1) the differential corpus passes, (2) the game's existing tests pass
or are ported and pass, (3) the PO has play-tested it and said so, (4) it is committed locally with its manifest where the
project requires one.

---

## 8. Networking

### 8.1 Requirements

- N1. LAN play with no configuration.
- N2. Internet play with no central site; anyone can run a matchmaker; matchmakers federate.
- N3. Most players need no manual port forwarding.
- N4. Encrypted, authenticated connections; passwords never sent in a reusable form.
- N5. Backward compatibility: the existing CLI and HTTP API; the current Python games and the Rust games interoperate
  during the transition.
- N6. Real-time traffic (racer, VU) with low latency; turn-based traffic reliable and ordered.

### 8.2 Protocol versions

- **v1, compatibility.** The current per-game protocols, ported exactly: bridgeIQ TCP 7777, pokerIQ TCP 7778, Kramnik
  chess TCP 47810, Go TCP 47830 (one JSON object per line, `hello` with name, version, build and password hash; host starts
  each game). A Rust game speaks v1 to a Python game, which is how network code is verified during the transition. v1 is
  removed once every player has the Rust suite (PO decides when).
- **v2, the suite protocol.** QUIC (the `quinn` crate) on **one UDP port for the whole suite** (proposed 47800, Q2):
  - one QUIC connection per peer pair;
  - reliable streams carry the same JSON-lines messages as v1 (easy to log and compare), one stream per game session;
  - QUIC datagrams carry real-time state (VU), binary, versioned;
  - ALPN identifies the game and protocol version (`sgw-bridge/2`, `sgw-go/2`, ...);
  - the `build` match rule stays: a host accepts only the same git commit unless the PO relaxes it.
- **julia racer** keeps its own UDP netplay in Julia (`JMR1` packets, port 47700) for now. The Rust layer handles its
  discovery, port mapping and hole punching, then hands the peer addresses to Julia. Moving racer traffic into QUIC is a
  later option, not part of this plan.

### 8.3 Identity and security

- Each installation creates an Ed25519 key pair on first run (`~/.config/sgw/identity`). QUIC uses a self-signed
  certificate from it.
- **Trust on first use**, as SSH does: the first connection to a host records its key; a changed key is shown as a
  warning and the player chooses.
- **Table passwords** by a password-authenticated key exchange (SPAKE2, the `spake2` crate) bound to the QUIC session.
  Nothing sent can be replayed. This replaces the current SHA-256 password hash, which an observer can replay.
- Matchmaker listings carry the host's public key, so a joining player can check they reached the host the matchmaker
  listed.

### 8.4 Hidden information (poker, bridge)

Whoever hosts deals, so the host's program sees every hand. v2 must document this in the host and join dialogs.

- **Required:** a verifiable deal, so a host cannot choose the cards. Before each hand the host commits to a hash of its
  seed; each player sends a seed; the deck is shuffled from all seeds together; at the end of the hand the host reveals
  its seed and every client checks the deck.
- **Optional:** a neutral dealer, a peer or a matchmaker that does not play, which deals and sends each player only their
  own cards.
- **Out of scope:** cryptographic "mental poker" (no party sees other hands). Note it as possible later work.

### 8.5 LAN discovery

- mDNS / DNS-SD (the `mdns-sd` crate). Service type `_sgw._udp.local.`
- TXT record fields: `game`, `build`, `title`, `players`, `max`, `note`, `pw` (0/1), `proto` (1 or 2), `key` (host
  public key fingerprint), `port`.
- Every Join screen lists LAN hosts alongside matchmaker listings, marked "LAN".
- Hosting announces on the LAN automatically; withdrawn when the session ends (same lifetime as `sgw announce`).

### 8.6 Matchmaker (`sgw serve`)

- A Rust port of `server.py`: same HTTP API and responses, same SQLite schema (or a migration), same web page, same chat
  limits (newest 1,000 kept, one message per second per address), same `categories.json`.
- `server.py`'s tests (`test_server.py`) are ported and also run against the Rust server over HTTP, so both pass the
  same tests.
- Additions:
  - `GET /api/whoami`: returns the caller's address as seen by the matchmaker (used for NAT, section 8.8).
  - A QUIC rendezvous endpoint on the matchmaker's UDP port (section 8.8).
  - Federation (section 8.7).
  - Optional HTTPS directly (rustls) for operators without a reverse proxy.
- The client commands (`sgw url`, `today`, `list`, `announce`, `chat`, `say`) behave exactly as `sgw.py` does, same
  flags, same output formats (`--json` included), same exit codes. MiG Alley, Battle of Britain, FreeFalcon and the
  current Python games keep calling them unchanged.

### 8.7 Federation

- Each matchmaker has its own Ed25519 key and a `federation.toml` listing the peers its operator trusts (URL and public
  key). No automatic peer discovery in v1 of federation (prevents spam); a matchmaker may show "peers of my peers" as
  suggestions for its operator.
- Each listing a matchmaker originates is signed by it and carries `origin` (key), `id`, `expires_at`.
- `GET /api/federation/games?since=<cursor>`: listings originated here and listings relayed from peers, each with a hop
  count. Peers poll every 15 s. Relay only listings with hops below 2. Deduplicate by (`origin`, `id`). Drop expired ones.
- `GET /api/federation/peers`: this matchmaker's peers (for operators building their peer list).
- `sgw list` and the Join screens merge local and federated listings and show each listing's origin matchmaker.
- Chat stays local to each matchmaker in this version.
- Anyone can run a matchmaker and federate with whoever accepts them, so no single site is required and no site can
  block the network.
- Later option (not in this plan): serverless discovery through a distributed hash table (rust-libp2p Kademlia, or iroh),
  so games can be found with no matchmaker at all.

### 8.8 NAT traversal

In order, automatically:

1. **IPv6** where both sides have it.
2. **Router port mapping:** UPnP-IGD, NAT-PMP or PCP (the `igd-next` crate and a PCP/NAT-PMP crate) for the suite port
   and, for the racer, 47700. Removed when the session ends.
3. **Hole punching through a matchmaker:** both peers contact the matchmaker's rendezvous endpoint, learn their public
   address and port, and the matchmaker tells each the other's; both send at once from the same QUIC socket.
4. **Relay:** a matchmaker may offer relaying (operator's choice, bandwidth limit in its config). Fine for turn-based
  games; for the racer and VU, show the added latency and let the host decide.
5. **Manual port forwarding** remains documented for players whose networks defeat all of the above.

### 8.9 VU multiplayer (new)

- Host-authoritative, the racer's model: the host runs `vu_sim` at 120 Hz; clients send pad input every tick; the host
  sends state snapshots by QUIC datagram (about 30 Hz, delta-compressed).
- Each client predicts its own athlete from its own input and corrects to the host's state (reconciliation), so the
  player's own movement responds instantly.
- Up to 14 human players; AI fills the rest, run by the host.
- Not chosen: rollback netcode (GGRS). It needs bit-identical simulation on every machine, which floating-point physics
  across different CPUs does not guarantee.

### 8.10 Ports summary

| Use | Port | Notes |
|---|---|---|
| suite v2 (QUIC) | UDP 47800 (proposed, Q2) | all suite games |
| bridgeIQ v1 | TCP 7777 | compatibility only |
| pokerIQ v1 | TCP 7778 | compatibility only |
| Kramnik chess v1 | TCP 47810 | compatibility only |
| Go v1 | TCP 47830 | compatibility only |
| julia racer | UDP 47700 | Julia netplay, unchanged |
| matchmaker | TCP 8090 (HTTP) and UDP 8090 (rendezvous) | default, configurable |
| MiG Alley, Battle of Britain | UDP 47624 | not part of the suite, unchanged |
| FreeFalcon | 2934 | not part of the suite, unchanged |
| head tracker (opentrack) | UDP 4242, local only | only when the setting is on |
| llama-server | TCP 8080, local by default | section 10 |

---

## 9. Hardware

### 9.1 Force-feedback wheel (julia racer)

- Everything stays in Julia: input through GLFW, force through `ffb.jl` (Linux kernel force-feedback interface, one
  constant-force effect updated every frame) or `ffb_sdl.jl` (SDL2 haptic, Windows and macOS). The force must be written
  at physics rate in the physics process; do not route it through the Rust process.
- Kernel side, unchanged: hid-tmff2 (DKMS), tmdrv (switches the Thrustmaster TX to full HID mode), udev rules and service
  in the racer's `tools/wheel/`. `sgw setup wheel` runs the existing steps (sudo, kernel headers, network), the same as
  the racer's `setup.sh wheel` step.
- Calibration screen: Slint, fed by `joyserver.jl` exactly as now (GLFW axis numbering). Keep the fix for the wheel
  swinging during calibration (TD261104-1) by keeping the current open sequence.
- If rendering and input ever move from Julia to Rust (not in this plan): use the `evdev` crate for Linux force output and
  SDL for Windows and macOS. Do not use gilrs for wheels: its force feedback covers gamepad rumble only.

### 9.2 Head tracking (VU, and optionally the racer)

- opentrack talks to the hardware (TrackIR, DelanClip and others) and sends "UDP over network" packets: six little-endian
  `f64` (x, y, z, yaw, pitch, roll; degrees for angles), 48 bytes.
- `iq_track`: binds UDP 4242 on 127.0.0.1 only when the setting is on; keeps the newest packet; reports "in use" if a
  packet arrived in the last 0.5 s (VU's `TRACK_FRESH`). Off by default, and off means no port opened (PO 11-25).
- A setting allows binding another address for opentrack on a second computer; the player chooses it explicitly.
- Never shares a port with the game network.
- VU stage 1 keeps its current GDScript reader; `iq_track` is used by `vu_view` (stage 2) and offered to the racer (a
  head-turn view inside the car), if the PO wants that (Q6).

### 9.3 Gamepads and keyboards

- Bevy and the Slint games read pads through gilrs, which uses the SDL controller database, as Godot does. The PO's pad is
  Nintendo-layout (A arrives as B); keep VU's existing remapping and its pad-test window.
- Keyboard and numpad keys from `iq_common` (section 5.1).

---

## 10. LLM analysis

### 10.1 Requirements

- L1. Any OpenAI-compatible chat-completions server: llama.cpp `llama-server`, Ollama, vLLM, LM Studio.
- L2. Off until the player turns it on, per game (the rule "aids only when asked"). bridgeIQ's `claude_code_enabled`
  becomes `llm_analysis_enabled`, default off; pokerIQ's critique and annotation the same.
- L3. Nothing leaves the PC unless the player configures a remote endpoint.
- L4. Engines provide the facts; the model explains them; answers are checked against the engines.

### 10.2 Configuration

```toml
# ~/.config/sgw/llm.toml
[analysis]
backend    = "openai"                    # "openai" (any compatible server) or "claude-cli" (optional, as today)
endpoint   = "http://127.0.0.1:8080/v1"
model      = "nemotron-3.5-super-120b"
api_key    = ""                          # required if the server is shared on the LAN
timeout_s  = 600
stream     = true
max_tokens = 4096

[server]                                  # optional: sgw starts and stops llama-server itself
manage     = true
command    = "llama-server"
args       = ["-m", "/path/to/model.gguf", "--host", "127.0.0.1", "--port", "8080", "-c", "32768", "-ngl", "999"]
idle_stop_min = 20
```

### 10.3 iq_llm behaviour

- Client: `reqwest` plus serde types for `/v1/chat/completions`, streaming (server-sent events) into the analysis panel.
- Structured output: send a JSON schema (`response_format` with `json_schema`, or a llama.cpp grammar) for every request
  whose answer the game parses, such as bridgeIQ's per-decision verdicts (today parsed from free text by
  `_parse_claude_verdicts`).
- Validation against engines: a verdict that contradicts the engine (for example, a card called a mistake that the
  double-dummy result says costs nothing) is dropped or shown flagged, never shown as fact. Each game defines its checks.
- Facts in the prompt: bridgeIQ already sends double-dummy results with each decision; pokerIQ adds equity and pot odds;
  chess and Go, if they add analysis, send engine evaluations and principal variations.
- Queue: one request at a time to a local server (one GPU); later requests wait with a visible position. Cancel works.
- Server management (`[server] manage = true`): start `llama-server` on first use, wait for `/health`, stop after the idle
  time. If an external server is already running at the endpoint, use it and do not manage it.
- Prompt profiles: prompts live in files per game and per model family (`prompts/<game>/<profile>/*.md`); the profile is
  chosen by the `model` name with a fallback. Prompts written for Claude with extended thinking need simpler, explicit
  versions with a worked example for local models.
- `sgw llm status` reports endpoint, model, context size, a timed test request. `sgw llm test <game>` runs the game's
  evaluation set (section 10.5).

### 10.4 The M5

From the PO's M5 checklist (`~/Documents/261105/bosgame_m5_checklist.md`, after-install notes in
`~/Documents/261106/`): BIOS UMA frame buffer set to 8 GB; open items include the GTT setting
`ttm.pages_limit=31457280` (lets the GPU use about 120 GB of the unified memory), llama.cpp with the Vulkan backend, and
model tests. A 4-bit 120B model needs about 65 to 70 GB for its weights plus the context cache, so the GTT setting must
be in place before Nemotron 3.5 Super 120B can load on the GPU. Do these with the PO; they are kernel and BIOS settings.

### 10.5 Evaluation before switching

- Build an evaluation set per game: about 30 bridge hands and 30 poker hands with known answers (from the engines),
  run through each candidate model and prompt profile, scored against the engines.
- Same method as the PO's October 2026 IFS model test (`~/Documents/261022`, where Nemotron 3.5 Super 120B scored about
  85 to 90 against Sonnet's 95). Write the scoreboard into `~/Documents/<date>/` following the dated-folder rule.
- The game's default model profile is chosen from the scoreboard, with the PO.

---

## 11. Packaging

### 11.1 Sizes (estimates; measure when built)

| Part | Size |
|---|---|
| `sgw` executable (all games, Slint, Bevy if stage 2) | 50 to 100 MB |
| KataGo and two networks | 224 MB |
| Fairy-Stockfish, lc0 (CPU and OpenCL builds only on the M5), Kramnik and Maia networks | 70 to 150 MB |
| VU assets | about 150 MB compressed (245 MB on disk) |
| bridgeIQ learned weights actually used at runtime | measure (the current AppImage is 128 MB in total) |
| **Main package, five games plus VU** | **about 0.6 to 0.8 GB** |
| Racer data pack: community cars and tracks | 4.8 GB |
| Racer data pack: Julia runtime and packages as a compiled bundle (PackageCompiler) | 1 to 2 GB (measure) |
| **With the racer pack** | **about 6.5 to 7.5 GB** |

The racer's reference recordings (11 GB) are development data and never ship.

### 11.2 Layout

- One AppImage: `sgw`, engines, networks, VU assets, Slint and Bevy runtime libraries. Built with the existing kit in
  `~/appimage_build` (adapted), which never executes downloaded tools.
- The racer pack: a separate archive unpacked to `~/.local/share/sgw/racer/`; `sgw racer` explains how to get it when
  missing.
- Linux first (the M5, Ubuntu 26.04). Windows and macOS builds are possible later (Slint, Bevy, quinn and the racer's SDL
  force-feedback backend all support them); not in this plan.

### 11.3 Licences

- KataGo MIT; Fairy-Stockfish and lc0 GPLv3 (separate processes); libdds Apache 2.0 (linked); KaTrain MIT (keep notice);
  Slint: GPLv3, its royalty-free licence or commercial (PO chooses, Q3); Bevy, quinn, PyO3, reqwest MIT/Apache.
- Racer community data: confirm the authors' terms allow redistribution in the pack before shipping it (Q5).

---

## 12. Development environment on the M5

- Rust stable through rustup; pin the toolchain in `rust-toolchain.toml`.
- Slint: the `slint` crate and its `.slint` files; the Slint VS Code extension or `slint-viewer` for previewing screens.
- Bevy: pinned version; `--features bevy/dynamic_linking` for development builds only.
- PyO3 with `maturin` for the bridgeIQ and pokerIQ transition modules, built into each game's existing venv.
- gdext for VU stage 1, matching Godot 4.7.2.
- Engines rebuilt on the M5 for its C library and the AMD GPU (Kramnik handoff: `engine/build_engine.sh`,
  `build_lc0.sh`, `build_lc0_opencl.sh`; then delete `~/.cache/kramnikChess/lc0_backends.json`).
- 16 Zen 5 cores: run differential corpora in parallel; VU stage-1 tests should run far faster than the 25 to 45 minute
  single-core GDScript suite.

---

## 13. Milestones

Each milestone ends with a local commit, a short report to the PO in `~/Documents/<date>/` (dated-folder rule:
filenames start `YYMMDD_HHMM`), and the PO's acceptance.

| # | Milestone | Done when |
|---|---|---|
| M0 | Workspace, `iq_common`, `iq_engine`, `sgw` menu skeleton, multi-call re-exec | `sgw` opens the menu and launches a stub game process; `sgw doctor` reports engines and GPU |
| M1 | Kramnik chess pilot | section 6.1 verification passes; PO play-tests and accepts; Slint judged acceptable by the PO |
| M2 | `iq_lobby`: Rust matchmaker and client | `test_server.py` passes against the Rust server; MA/BoB/FF and the Python games list and join through the Rust client unchanged |
| M3 | `iq_net` v1 and v2, mDNS, identity, SPAKE2 | Rust chess plays Python chess over v1; two Rust chess installs play over v2 on the LAN with no configuration |
| M4 | NAT traversal, federation | two matchmakers federate; two players behind ordinary home routers connect with no manual forwarding |
| M5 | julia racer launcher | section 6.2 verification passes; gates pass; PO drives with the wheel |
| M6 | `iq_llm` and the evaluation sets | `sgw llm status` against Nemotron on the M5; bridge and poker scoreboards written |
| M7 | pokerIQ | section 6.3 verification passes; verifiable deal; PO accepts |
| M8 | bridgeIQ backend through PyO3 | section 6.4 corpus passes; all existing test scripts pass on the Rust backend; harness runs unchanged |
| M9 | bridgeIQ interface in Slint | PO accepts |
| M10 | Go | section 6.5 verification passes; PO accepts (after Q4) |
| M11 | VU stage 1 | section 6.6 tick-by-tick comparison and probes pass; suite passes; PO plays |
| M12 | VU multiplayer | two and then more players over v2; PO plays |
| M13 | Single AppImage plus racer pack | installs and runs on a clean Ubuntu 26.04 account |
| M14 | VU stage 2, Bevy (optional) | PO decides after M11 |

---

## 14. Working rules for the Claude instance (from the PO)

These come from the PO's standing instructions; the copies of Claude memory in each package's `claude_memory/` folder
hold the detail.

- **Never `git push`, in any repository.** Commit locally only; the PO pushes. Do not offer to push.
- **bridgeIQ:** no commercial program names anywhere under `~/sgl/FRI/bridgeIQ` (use "the reference" / "the rival",
  identifiers `refprog` / `rival`). Before every bridgeIQ commit run `python3 tools/write_build_manifest.py` in
  `~/sgl/FRI/biq_harness`. Strength over speed. Any test or probe that opens a MainWindow uses a temporary copy of
  `CONFIG` and a temporary log folder (the 11-26 incident ate the PO's `SAVED-MATCH.qss`).
- **VU:** no proper names in anything that may be published (except game controller names); never use the commercial
  football game's code, data or art (method notes only). Every throw and movement is anchored in footage measurements,
  never tuned to outcomes. On a focused feature, the PO plays it first; the full suite runs once the feature is right.
  Windowed probes: snapshot the PO's `settings.cfg` right before each probe and restore that snapshot.
- **Kramnik chess** is "Kramnik chess" everywhere (package `kramnikchess`).
- **Aids only when asked:** analysis, advice and LLM panels default off; no engine analysis until the player ticks it.
- **Shared files** (`numpad_zoom.py`, `command_palette.py`) stay identical across games until `iq_common` replaces them.
- **Documents for the PO** go in `~/Documents/<today YYMMDD>/` with filenames starting `YYMMDD_HHMM`; never edit an
  earlier day's folder.
- **Quoted PO wording** goes in verbatim.
- The new PC's account has a different user name: old absolute `/home/m/...` paths resolve through the link described
  in the handoff notes.
- Ask the PO before anything hard to undo: deleting, overwriting the PO's settings or saves, kernel or BIOS changes.

---

## 15. Open questions for the PO

| # | Question | Default if unanswered |
|---|---|---|
| Q1 | Where does the workspace live: the `serious-games-week` repo, a new repo, or one repo per game with the suite pulling them in? | a new local repo `~/sgl/sgw`, games as separate crates; nothing pushed |
| Q2 | Suite UDP port: 47800? | 47800 |
| Q3 | Slint licence: GPLv3 or Slint's royalty-free licence? | ask before M1 ships |
| Q4 | Go: accept leaving the KaTrain fork for a new Rust program? | port last; ask before M10 |
| Q5 | Racer community data: redistribution terms checked and acceptable for the racer pack? | do not ship the pack until confirmed |
| Q6 | Head tracking in the racer (view inside the car)? | not added |
| Q7 | VU's day in the week: which category in `categories.json`? | not listed until the PO says |
| Q8 | When do the v1 protocols retire? | keep until the PO says |
| Q9 | Should a matchmaker offer relaying by default? | off by default; operator opts in |
| Q10 | Which LLM tasks first: bridge deal analysis and poker critiques, as today? | yes, those two |

---

## Appendix A. Sources for this specification

- Handoff notes in this folder: `bridgeIQ_dev_package/HANDOFF.md`, `pokerIQ_dev_package/HANDOFF.md`,
  `kramnikChess_dev_package/HANDOFF.md`, `Go_dev_package/HANDOFF.md`, `VU_dev_package/HANDOFF.md`,
  `jrpkg-usb/README.txt` (and `SETUP.md` inside `jrpkg-1-code.tar`).
- Code read on 2026-11-26: `~/serious-games-week/server.py`, `sgw.py`, `README.md`, `categories.json`;
  bridgeIQ `network/protocol.py`, `network/serious_games_week.py`, `backend/config.py`, `ui/dialogs/deal_analysis.py`;
  pokerIQ `network/protocol.py`, `pokerIQ.py` (the `claude` invocation), `~/sgl/MON/claude_annotate_poker.sh`;
  Kramnik `kramnikchess/net.py`; KaTrain `katrain/core/netplay.py`; VU `scripts/view/main.gd` (head tracker),
  `project.godot`; racer `demo/native/netplay.jl`, `ffb.jl`, `ffb_sdl.jl`, `joyserver.jl`, `juliaRacer.py`.
- Line counts: tracked files per repository (`git ls-files`), racer from `jrpkg-1-code.tar`.
- M5 facts: the PO's checklist `~/Documents/261105/bosgame_m5_checklist.md` and after-install notes in
  `~/Documents/261106/`.
