# bridgeIQ backend in Rust

Port of `bridgeIQ/backend/` to Rust (sgw specification 261127, section 6.4, milestone M8), module by module,
behind PyO3 so the PyQt interface keeps running on the Python backend throughout.

- `biq_core/`: the plain Rust backend, one module per `backend/*.py` module.
- `biq_py/`: the Python module `biq_rs` (PyO3, abi3). `./build.sh` builds it into `bridgeIQ/backend/biq_rs.abi3.so`
  (git-ignored). Nothing in the app imports it yet; the Python backend runs without it.
- `tools/diff_*.py`: differential tests. Each runs the Python module and the Rust port on the same inputs
  (exhaustive where small, seeded corpora otherwise) and exits 0 only when every output is identical.
  Run with the app's venv: `venv/bin/python rust/tools/diff_models_scoring.py`.

Shared crates, not copies (PO 12-01): the UI and LLM stage (M9, Slint) depends by path on the suite's crates in
`~/sgw/rust/crates`, the way Vancouver Ultimate depends on iq_sgwplay. The local model -- status, schema-checked
answers with retry, reasoning_effort, keep-warm -- comes from `iq_llm`, NOT from a Rust copy of
`bridgeIQ/backend/local_llm.py`. What bridgeIQ adds stays bridgeIQ's: its prompts and transcripts (ai_analysis,
deal_analysis), its answer checks (verdict from the scores, who v action, a costly play must be a solver-listed loss).
`local_llm.py` and its keep-warm (6c62826) are a stopgap for the Python UI the PO plays today. Already used by path:
`iq_common` (PyRandom).

Slint licence (PO 12-01): Slint is used under its Royalty-free Desktop, Mobile and Web Applications License 2.0. Condition: the Rust bridgeIQ window (M9) has an About screen reachable from the top-level menu that shows the AboutSlint widget, through the shared `iq_ui` About component (by path), not a bridgeIQ copy. Nothing changes in the Python app.

Rules for every port (spec 7.2): keep Python's floor division / modulo, stable sorts, insertion-ordered maps where
iteration order matters, the same random stream consumed in the same order, the same `BIQ_*` switches read at the
same moments; reproduce the Python behaviour exactly, quirks included, and note each quirk where it is ported.

| Python module | Rust | differential check |
|---|---|---|
| models.py (Suit, Rank, Seat, Vulnerability, Card, Hand PBN/HCP, Contract, Trick winner) | biq_core::models | diff_models_scoring.py |
| scoring.py (calculate_contract_score, diff_to_imps) | biq_core::scoring | diff_models_scoring.py |
| dds.py (DDSolver.solve, solve_dd_table, solve_dd_tables, solve_dd_tables_par, error text; libdds loaded on first use, one lock) | biq_core::dds | diff_dds.py |
| bidding_systems.py (SystemFlag, BiddingSystem, JSON loader, every `_apply_*`, fallbacks, aliases/catalog, list_systems, get_system + cache) | biq_core::bidding_systems | diff_bidder_base.py |
| native_bidder.py lines 60-400 (HandEval/evaluate_hand, AuctionState/parse_auction, bid/passb/double, is_legal_after) + `_BID_RANK`, `_is_legal_bid`, `_highest_strain_bid`, `_legalize_bid` | biq_core::bidder_base (Bid in models) | diff_bidder_base.py |

Measured (S2, 2026-11-30): time inside libdds is the same from Rust and from ctypes (17.3 s v 17.6 s on the
diff_dds corpus); the speed the port can buy is in the Python around the solver (samplers, search) and in solving
samples in parallel (dds.py serialises every SolveBoard behind one lock; libdds has per-thread state, `thrId`).
While both backends share a process, Python's `_DDS_LOCK` and Rust's lock are different locks on one library.

`dds::solve_parallel` (S3 probe, no Python counterpart): the samples of one solve spread over libdds thread slots,
merged in sample order -- identical to `solve` on 40/40 positions x 64 samples; 4.6x on 16 threads with the machine
half busy (`cargo run --release -p biq_core --example dds_parallel -- 40 64 16`).

Bidding corpus: `tools/gen_bid_corpus.py` (rules bidder, BIQ_BID_SIM=0 -- the simulation stops on a wall-clock budget,
so its calls depend on load; it is compared separately with injected samples). Two runs give byte-identical files.
`tools/gen_bid_corpus_all.sh` writes 6 systems x 20 seeds x 5000 deals to `corpus/bid/` (git-ignored, zstd).

## The bidder (S5 onward)

- `tools/bidder_port_order.tsv`: native_bidder + auction_context, callspec, reason_text, side_systems, partner_model:
  422 functions / 22.5k lines by level (callees first; level 59 = the recursive cluster). Mark the status column as
  functions land.
- `biq_core::nb_switches` is GENERATED (`tools/gen_switches.py`): native_bidder's 433 module-level BIQ_* constants,
  read once at first use. `tools/diff_switches.py` checks them under the default and an all-flipped environment.
- `biq_core::bidder`: ported functions keep their Python names; each file's `FNS` table adapts the ones taking only
  (state, e, system, hand). `tools/diff_bid_fn.py [names]` runs Python and Rust at every corpus decision point
  (default corpus: `corpus/bid/*_1.jsonl.zst`). Negative control done: a planted bug in `_has_preempt` gave 50
  mismatches in 20,000 points.

libdds is dlopen'ed on first use, not linked (S7): any Python process with libdds loaded segfaults in libdds's teardown
at normal exit (a bare ctypes load does it; backend/dds.py leaves through os._exit for that reason). The dds_* bindings
import backend.dds first so its exit hook is installed. Before this, `import biq_rs` alone made every test exit 139/245
after printing its result -- judge exit codes only after this change.

## The playable table (Rust U1)

- `biq_core::game` (no UI): board number -> dealer / vulnerability, the auction (legal calls only), contract and declarer,
  trick play, the score, the computer's calls and cards (`computer_call` = the native bidder, `computer_card` = nopeek with the
  engine's fallbacks, as `ClosedRoomWorker._play_board`). `tools/diff_game_loop.py OUTDIR` runs it (example `game_loop_deals`)
  against the Python closed room on the deals of `diff_deals.py --only 0 --out OUTDIR`: calls, cards, score identical.
  Programs that used the engine end through `biq_core::game::exit_clean` (libdds crashes in its normal teardown).
- `biq_ui` (binary `biq`, Slint): South is the person; North, East and West are the computer, thinking on a worker thread
  (`invoke_from_event_loop` brings the move back). `biq-shot DIR [BOARD]` and `cargo test --release -p biq_ui --test play_board`
  play a board through the window headless (software renderer, no display; `BIQ_TEST_SHOTS=DIR` saves the screenshots).
  Data (systems, data folder, libdds) is looked for next to the executable, then in the repo tree (`BIQ_DATA_DIR` overrides).
  The PC has no fontconfig -dev package: `rust/.cargo/config.toml` points pkg-config at the suite's `tools/linkshim`.

## After the board (Rust U3)

- `biq_core::board_log` (+ `pavlicek`): every finished board written as PyQt's `GameLogger.log_hand` writes it: `log-NNN.bdl` + `.pbn` +
  `.ppl`, one file set per run (the next free number, also free in the old XDG folder below), in `~/sgw/Bridge` (the window, PO 12-01:
  every game's player files in ~/sgw/<Game>; created when needed) or in `BIQ_LOG_DIR` (tests and screenshot runs always set it to a
  temp folder; `board_log::log_dir` alone still gives PyQt's `DATA/LOG` beside the program). PyQt quirks are kept (the PBN lists each suit lowest card first; the logged score is the logger's
  simplified one; passed-out boards are not logged). `tools/diff_board_log.py`: 510 records, BDL / PBN / PPL byte for byte (only the
  header's date masked).
- `biq_core::hand_evaluation`: the Evaluate button's logic (`backend/hand_evaluation.py`): exact for a hand the asker sees, otherwise a
  belief over sampled layouts (Python's random stream; the bidder's `auction_mismatch` steers it). `tools/diff_hand_evaluation.py`:
  208 positions, 0 differences (seed 0, no wall-clock budget, the sampler's step limit `BIQ_EVAL_STEP_CAP` the same on both sides to
  keep Python's run short; the window keeps Python's 4 s budget).
- `biq_ui::after`: the "Playing finished" dialog (PyQt EndOfHandDialog banner / contract / result / score, plus the double-dummy table
  and libdds's par, computed on a worker thread), the stepping review (|< << < > >> >|, Next DD error, the auction and every trick,
  cards that lost tricks boxed in red with their cost, DD numbers on the cards of the seat to play; the panel is dragged by its bar and
  its list can be folded away), and Evaluate (16-way ask-who / about grid, Ok / Own Hand, the answer as a text window). Keys: Ctrl+D DD
  review, Ctrl+E Evaluate, Left / Right / Home / End / F in the review, Esc closes the top window.
- Tests (plain mains, `cargo test --release -p biq_ui --test NAME`): `board_log` (files in a temp folder), `after_board` (an Autoplay board:
  the table against an independent solve, the log files, the DD review stepped through every position with each card's cost and number
  checked against `biq_core::play::dd_cards`, Evaluate), plus the earlier `play_board`, `about`, `autoplay`. `biq-shot-u3 DIR`,
  `tools/pyqt_shot_u3.py` and `tools/compose_shots.py` make the side-by-side pictures.

## Shipping in Serious Games Week (U5)

`biq_ui::run() -> i32` is the whole program (window, run, model shutdown; it ends the process through `exit_clean`, because
libdds crashes in its normal teardown). `src/main.rs` is `std::process::exit(biq_ui::run())`. The suite launcher's owner adds
two lines (not done here; `~/sgw/rust` is theirs):

1. `crates/sgw/Cargo.toml`: `biq_ui = { path = "../../../FRI/bridgeIQ/rust/biq_ui" }` (adjust to the suite layout), and in
   `crates/sgw/src/main.rs`: `Some("bridge") => biq_ui::run(),`
2. `crates/sgw/src/week.rs`: the FRI game launches `Launch::Sub("bridge")` instead of `bin/sgw-day`.

Data lookup (`paths.rs`): `BIQ_*` overrides, then the package layout `<root>/FRI/bridgeIQ/bridgeIQ/{backend/data,ui/assets/deck/svg,CONFIG}`
with root = `$APPDIR/usr/share/sgw`, `<exe>/../share/sgw`, `$SGW_ROOT`; then the dev tree. libdds: `<exe>/lib`, `<exe>/../lib`
(`usr/lib`), `<exe>`, then the system's. The board log goes to `~/sgw/Bridge`, packaged or not; the folder earlier builds used, `$SGW_HOME` (else
`$XDG_DATA_HOME/sgw`, else `~/.local/share/sgw`)`/FRI/bridgeIQ/bridgeIQ/DATA/LOG`, is only read (nothing moved or deleted). From a package `BIQ_LEARNED_INFER_DIR` is the package's
`FRI/bridge_data/learned_infer` (model.npz, s15/decl_infer.npz, s25/disc_model.npz; without them the engine plays without
the learned models, as the Python app does). Nothing is written into the AppDir.

`pack_appdir.sh DEST` (DEST under `~/sgw/out`) builds `biq` and lays out exactly that, with libdds + its libraries and the
licences (`tools/third_party_notices.py`: Slint royalty-free 2.0, crate notices, libdds copyright). No AppImage.

## Seating from the lobby and the LAN protocol (Rust U6)

- `SGW_PLAN` (the suite launcher's table plan, read through `iq_sgwplay`): `biq_ui::seating::from_env` gives the seat the person plays
  (the plan's main "here" seat, any of N/E/S/W; no plan = South). The window turns the table so that seat is at the bottom (`view::screen_pos`
  / `seat_at`, compass marks, labels, trick slots). The computer plays every other seat. A partner "here" on the same monitor shares the
  keyboard (`Game::partner_human`: the declarer plays dummy, as PyQt); a computer partner plays its own cards and the person plays dummy only as
  declarer. `Ctl::set_seating(seat, partner_human)`. (PyQt's `apply_plan` ignores the main seat in local mode and always plays South; the Rust window does not.)
- `biq_net` (no Slint): `protocol` = `network/protocol.py` byte-compatible (JSON text as Python writes it, one line per message, SHA-256 password hash);
  `server::Server` + `client::Guest` = the TCP host and guest (a thread per socket, mpsc channels, never blocks the caller);
  `host::HostTable` = the authoritative `Game` with the computer in every seat nobody has taken, hands masked per guest, dummy after the opening
  lead, heartbeats; `guest::GuestTable` = a guest's `Game` the window can show; `bot` = a scripted guest for tests.
- For the later sprints: the lobby screen builds a `ServerConfig` (port, name, host seat, password, `closed` = the plan's "ai" seats) and calls
  `Server::start`; the window's controller owns a `HostTable`, feeds it `ServerEvent`s (`on_event`), asks `turn()` whose move is next, runs the
  computer's thinking on its worker (`computer_job` / `HostTable::think` / `apply_computer`) and calls `local_call` / `local_card` for its own player;
  a guest window starts `Guest::start` (`GuestConfig`) and feeds `GuestEvent::Message` to `GuestTable::on_message`, then `turn()` / `make_call` /
  `make_card`. The LAN beacon / browser, pads and several monitors plug in on top (`iq_sgwplay::beacon`, `browser`, `local`).
- Fixes over the Python network code (not copied): heartbeat timeout per guest (Python: one stamp for all); the host checks a guest's move and sends
  it on (Python relayed it unchecked); sequence numbers per guest without gaps; the seat board also reaches guests still choosing a seat; a guest
  who sits down mid-board (a rejoin or a late joiner) gets STATE_RESPONSE with the auction and every card played (Python re-sent only the deal and
  dummy, so the guest never saw the auction).
- Tests: `cargo test --release -p biq_ui --test seat_plan` (West plays whole boards, rotated table; `BIQ_TEST_SHOTS=DIR` for pictures),
  `--test net_rust` (Rust host + 2 guests + computer, password, seat taken, drop and rejoin), `--test net_python` (Rust host + Python guest, Python host +
  Rust guest, with `tools/net_interop.py` in the app's venv). (Next-board votes, trick_clear and the window came in U6b, the LAN claim in claim-fix, chat in U8a.)

## The closed room and Compare (Rust U7a)

- At every deal the window starts the closed room (`biq_ui::rooms`): the computer plays the same deal, dealer and vulnerability at all four seats on a
  worker thread (`Game::step_computer` with a stop flag; a New deal sets the flag and drops the result), with the systems of the preferences. The score
  screen shows both rooms, the IMP swing for the person's side (`diff_to_imps` of the open minus the closed North-South score, as `BenTeamsMatch.get_imp_swing`)
  and the session total (`get_total_imps`). The closed room has a random stream of its own (`rooms::own_stream`, seeded from
  the deal, a thread-local override of the global one): its play is a function of the deal whatever else runs, and nothing reseeds the shared stream the open
  room's computer moves draw on. The closed room works in the background: its thread has a lower OS priority (nice 15, inherited by the libdds threads it starts;
  `BIQ_CLOSED_PRIO=0` turns this off) and it takes the libdds lock one wave of samples at a time, never while an open-room solve is waiting
  (`biq_core::dds::set_background_thread`), so the person's table comes first and the closed room uses what is left.
- Compare (`biq_ui::compare`, the chip, the score screen's button, Play menu): both auctions and plays side by side, keys as PyQt (Right/Left a card,
  Down/PageDown and Up/PageUp a trick, Home/End, Esc); "AI analysis" asks for the comparison through `ai::analysis_job` with the closed room (the answer
  "No local model" comes at once without a model). Not ported: what-if play-on, double-dummy numbers on the cards, Engine compare.
- LAN: the host sends `closed_room_ingested` (`biq_net::protocol::BoardRun`, byte-compatible with `BenBoardRun.to_dict`); guests keep it, see the same
  two-room score and can open Compare.
- Tests: `--test rooms` (closed room vs `play_all_computer`, IMP swing and total vs `tools/imp_diff.py` on 300+ pairs, Compare stepped to the end),
  `--test net_window` (guest got the closed room), `--test ai_window` (AI comparison with the stub model). `tools/pyqt_shot_u7a.py` draws the PyQt screens from
  the Rust runs.

## The scoring table and saved matches (Rust U7b)

- Scores (File menu, palette, the Scores button; `biq_ui::scores`, data in `biq_ui::scoretab`): every finished board is two rows of the table (the open
  room's, then the closed room's, `BoardResult` / `notes == "Closed room"`), shown as PyQt's dialog does: one line per board, open contract / N/S / IMP,
  "board Dlr Vul", closed contract / N/S / IMP, the four views (Teams IMP, Pairs MP, Cross-IMP, 3-way), the running IMPs, Edit Names, Export HTML, Save /
  Load / Retrieve (the shared file browser), Clear (asks twice). A click on the board column or a double click opens Compare of THAT line's two rooms
  (`Rooms::cmp`: the table's own runs, so any board of the session); Replay shows one room; a line read from a file holds no play and shows its summary.
- `.qss` (`scoretab::Table::to_qss` / `from_qss`): the same keys in the same order as `ScoringTable.to_qss_format`; `tools/diff_qss.py` (venv python, no window,
  against PyQt's own loader and `_export_html`) compares the two on the PyQt tree's 54 real files and on 700 random PyQt-built tables.
- Files go to `~/sgw/Bridge`: File > Save Match + Exit writes `SAVED-MATCH.qss` and closes; the next start resumes the table and the match total and
  renames that file `.qss.restored` (this program's own file only); the close writes `match-NNN.qss` (the auto-save); File > Restore Score Table opens any
  `.qss` (the browser lists PyQt's `DATA/LOCAL-MATCHES` and `CONFIG` as "Earlier games", read only: PyQt's files are never moved, renamed or deleted).
- LAN: nothing new on the wire: a guest builds the same table from its own result and the host's `closed_room_ingested`.
- Differences from PyQt, fixed on purpose: a North declarer is saved as `N` (PyQt writes it empty: `Seat.NORTH` is 0, so `if r.declarer` is false) and an
  empty declarer with a contract is read as North; the loader keeps the contract, declarer and systems (PyQt shows every restored line as "Pass");
  rows are saved with the systems actually played (PyQt always writes `BEN-NN` for the open room); the running IMPs do not drop to 0 in the other views;
  the HTML export carries the names (and an empty cell for a Teams row without IMPs); Restore Score Table opens a `.qss` (PyQt's only reads rubber JSON);
  Load / Retrieve replace the live table (PyQt's changed only the dialog's copy).
- Tests: `--test scores` (3 boards with the closed room: rows, totals, the seven columns and four views, Compare of a line, names / export / save / retrieve
  / clear, Save Match + Exit, resume, auto-save, a PyQt `.qss`, nothing outside the scratch HOME), `--test net_window` (the guest's table is the host's).
  `tools/pyqt_shot_u7b.py` draws PyQt's dialog from the same runs.

## Match control (Rust U7c)

- Deal > Match control (palette: "Match control"; `biq_ui::matchctl`): PyQt's `MatchControlDialog` with its dependencies (`Choices::normalise`): Deal source
  (Deal number from a starting number, Deal file, Score table; "User entered" is shown but not offered), the file and the deal to start at, Scoring
  (Rubber, Team (IMP), Pair (MP), Keep scoring table), Comparison (Closed room, Results of file, None or later), Number of boards. Ok starts the match and
  deals its first board; the window opens on PyQt's defaults, seeded from B-MATCH.CFG (read where PyQt keeps it, never written: deal number, deal source and
  scoring; its `comparison = None` is not applied, the closed room stays the window's default). A choice made in the dialog lives for the session: this window
  writes no settings file, as for the preferences.
- Deal number + Closed room = a teams match of N boards from the start number (board N is dealt as `Game::new_board`); after the last board the Next deal
  button reads "Match result" and the end panel shows the boards, the total and "New match" (the next board numbers). PyQt compares the *board number* with the
  number of boards, so a match started at 5 of 4 boards would stop at 4; here N boards are played.
- Deal file: `.pbn` and `.bdl` (`biq_ui::dealfile`; the layouts PyQt's `PBNParser` and `BDLReader` read for what this program and PyQt write; other BDL layouts, the
  bidding / play tables and commentary are not read). Deals are played in order with the file's dealer and vulnerability; a BDL contract skips the auction
  (`Game::set_contract_direct`, the contract is written into the auction as one bid as PyQt does). Score table: the boards of a `.qss` whose deal id this
  program can deal again (PyQt's `.qss` source read nothing). "Results of file": a BDL / table result is the second room of a Teams table (IMPs against it), or
  an extra score matchpoints count against (Pairs); PyQt writes its figure into the row and the next recalculation wipes it.
- Scoring (`scoretab::Table::recalc`, `rubber`): Teams IMPs of a board's two rooms, Pairs matchpoints (one point per score beaten, a half per tie, over every row
  of the board), Rubber scorecard (Deal > Rubber scorecard: above / below the line, games, vulnerability, rubber bonus). `tools/diff_match.py` (venv python,
  no window) compares them with PyQt's `ScoringTable` / `RubberScore` on 2589 random table results and 2000 random rubbers, and the readers with `PBNParser` /
  `BDLReader` on 60 PBN + 60 BDL deals written by the Rust board log: 0 differences.
- "None or later": Deal > Play the closed room for this board plays it after the board.
- LAN: PyQt's protocol carries no match choices, so none are added: the host's boards (start number, a file's hands with their dealer and vulnerability) reach
  the guests as `deal_start`, and the closed room as `closed_room_ingested`; guests see the same boards and totals, not the match's end panel. A file's contract is
  not skipped to at a LAN table (the auction is played).
- Differences from PyQt, fixed on purpose: N boards, not "up to board N"; a BDL result's score is the declarer side's (North-South's only for North or South; PyQt
  takes it as North-South's); a PBN deal without Dealer / Vulnerable tags gets them from its Board tag (PyQt: board 1's), `Love` and `-` read as none; the rubber
  goes on after it is complete (PyQt drops every later hand); the dialog opens on B-MATCH.CFG's choices (PyQt's ignores it); Keep scoring table keeps the old table
  (PyQt never uses it); Results of file survives the next board.
- Tests: `--test matchctl` (the dialog and its dependencies; a 4-board teams match from board 5 with its total and a new match; a 3-deal PBN played hand for hand
  with Pair (MP); a BDL with contracts and Results of file; Rubber and the closed room afterwards; nothing outside the scratch HOME), `--test net_window` with
  `BIQ_NETWIN_BOARD=1 BIQ_NETWIN_BOARDS=2 BIQ_NETWIN_FILE=x.pbn` (the host's file reaches the guest). `tools/pyqt_shot_u7c.py` draws PyQt's dialog and the end of a
  teams match.

## The gaps of U7 closed (Rust U7d)

- LAN guests get the host's end-of-match panel with no new message: when every player is ready and the host deals no board (the host's match is over),
  the guest, 3 s after "the host deals" (`NextBoardVotes` empty) with the same board still on its table, opens the panel built from the boards it was given
  (`Deal > Match total` shows it at any time). A deal file's contract is not skipped to at a LAN table: PyQt's host skips the auction before it sends the
  deal, so its guests bid a board the host is already playing (a desync); here the auction is played at every table (`net_window` part E).
- Pad in dialogs (`pad.rs`, PyQt `padnav.box_generic`): Match control, Evaluate, the file browser, the end panel and Enter Deal take the d-pad over every enabled
  control (a frame, `PadPtr` in main.slint; greyed controls are skipped; left / right cross a row's end, LB / RB are Shift+Tab / Tab), A presses, B closes. In the
  file browser the list takes up / down itself until its first or last row. A frame resting on a greyed call in the bidding box is red, the key bar says
  "not allowed now" and A refuses with a message (PyQt's pad does nothing there and the bar still says "bid 2D": fixed). `tests/padbox.rs`.
- You are (`youare.rs`, `sgwplay/youare.py`): label in the player's colour, the 8 s card at the start, Tab held = who is playing, LB + RB (shown 5 s or until the
  next press: the pad source reports presses only), banner "Ann left; the computer plays East" for everyone. Only at a table with other people. F1 stays the numpad
  zoom's, so the controls card has no key of its own (as PyQt). Not done: the Esc game menu. `tests/youare.rs`.
- Match control: "User entered" (`entry.rs`, PyQt `DealEntryDialog`): Ok opens Enter Deal and every next deal asks for the next board (a PBN deal or a deal id, board
  number, dealer, vulnerability); also Deal > Enter a deal. The accepted choices are kept in `~/.config/sgw/bridge.toml` (`$XDG_CONFIG_HOME/sgw`, where the other Rust
  games keep their settings; never PyQt's CONFIG) and the next run opens the dialog on them. The end panel is a table like PyQt's TeamsScoreDialog (team names,
  "IMPs: a - b", the seven columns); Rubber keeps the text card.
- Scoring table: a line read from a `.qss` decodes its `pavlicek` deal id (`biq_core::pavlicek::parse_deal_number` / `number_to_deal`: base 72, 62 or hex) and its
  review shows the four hands. `tests/soak.rs`: `BIQ_SOAK_START=K` played board K-1 (`Ctl::new` takes the first board to deal); fixed, and every board is checked.

## Preferences and the small commands (Rust U8a)

- Preferences (File > Preferences, `biq_ui::prefs`, PyQt `PreferencesDialog` + the Strength / Lead-Signals / carding pages): one row per setting, a change takes effect at once and is
  kept in the `[prefs]` table of `~/.config/sgw/bridge.toml` (Match control's `[match]` table shares the file; `prefs::write_block` replaces one table and leaves the others). B-PREFER.CFG is
  read for the starting values only, never written, and only keys that differ from it are saved. Rows: bidding system per side, bidding simulation, alert marks, the bidding-information
  panel, how the computer plays the cards (no-peek / Monte Carlo / engine / double-dummy; only no-peek or not changes the Rust play), opening leads by simulation, signalling on / UDCA,
  carding agreements and Smith echo (kept for the analysis view), legacy colours (the deck is reloaded), the trick pause (a switch and milliseconds), AI analysis (the model queue starts
  or stops) and the hand log. "Back to the file's values" returns to B-PREFER.CFG and removes the saved changes. Not ported, nothing in the Rust window to apply them to: single / double
  click, animation speed, suit layout, card style, turn the table when your computer partner declares, the external-program group, log format (BDL, PBN and PPL are always written), the hover options of the bid text.
- Small commands (`biq_ui::commands_extra`; each a menu item, a key and a palette entry; the Keys list is generated from the menus, so it and the palette are complete by construction):
  Open All Hands (Ctrl+Shift+H: PyQt's Ctrl+H is Hint here; for this board only), Previous Deal (Ctrl+PgUp), Repeat Deal (Ctrl+Shift+R: from the auction or from the play with the same
  contract, by the person or the computer, a new line / replacing this board's line / not entered in the scoring table), Bidding Information (Ctrl+B), File > Open Deal File (Ctrl+O: starts
  a Deal-file match), Save Deals (Ctrl+S: the board as a PBN record, `~/sgw/Bridge/deals-NNN.pbn` suggested), Show Current Log File and Show Previous Log Files (this run's folder, the old XDG
  folder listed read only; no Delete button), Chat with the table (Ctrl+T, the protocol's `chat_message`; PyQt has the message type but no chat window).
- Tests: `--test prefs`, `--test u8a_commands`, `--test u8a_chat`.
- The Hint's 500 layouts are drawn from a stream seeded by the position, so asking twice gives the same card and words, and the text says "about N% of the layouts consistent with what you have seen, give or take M points" (FRI-d).
- Hint and the strategy plan (FRI B-3 / B-6 / B-7; `biq_core::hint_why`, `biq_ui::plan`, `plan_ui`, `ui/plan.slint`): Hint opens a window with the move and the whole reason in plain words from the engine's own counts (over 500 sampled layouts: in how many the card beats the contract, or makes it for a declarer; which unseen card decides it and what happens with each holder; the best of the other suits). A defender is scored on the setting trick and a declarer on the contract before overtricks. With the local model on, the window and Hint (AI) offer "Detailed plan ...": the model orders and explains a plan whose first step is the engine's own move, drawn as boxes and arrows in the window (a text view too); a plan that does not fit falls back to the engine's recommendation as text. Tests: `--test fri_b6`, `--test fri_b7_plan`, `--test fri_b_window`, `biq_core --test hint_why`.

## The analysis view and Compare's what-if (U8b)

`biq_ui/src/analysis.rs` (the nine panes of PyQt's TeachingView: logic), `analysis_ui.rs` + `ui/analysis.slint` (the window: Ctrl+2 / Ctrl+1, numpad 0 / F10
flip, numpad 1-9 / F1-F9 magnify a pane through the shared ZoomHost, the pad's frame), `whatif.rs` (the card line, port of `backend/whatif_play.py`),
`whatif_ui.rs` + `ui/whatif.slint` (Compare's O / C / B and Engine compare). Checks: `tools/diff_analysis.py run N SEED WORKDIR` (random positions, the
Python TeachingView and WhatIfLine against the Rust, needs the `analysis_dump` example); tests `analysis_view` and `whatif` (a fixture,
`tests/data/analysis_fixture.json`, holds what the Python said). Pictures: `examples/analysis_shot.rs` / `tools/pyqt_shot_u8b.py`, `examples/whatif_shot.rs` /
`tools/pyqt_shot_u8b_whatif.py`. What differs from PyQt and what is not ported: FIXES.md, "The analysis view and Compare's what-if".

## The remaining player dialogs and polish (Rust U8d)

- One generic form page (`fm-*` in main.slint, the Preferences dialog's rows with three more row kinds: a text line, a button, boxes in a row; `forms.rs` builds each form's rows
  and what each row does from one `layout()` call). Esc closes it.
- Bidding box: right-hand column, scaled to the room, at least 0.68 at every size from 1000 x 700 (Open All Hands shrinks the cards a little to keep it so); the Alert tick and
  Explanation line are drawn by the box itself. `all_hands.rs` checks the buttons' size (>= 36 x 22 px) and that the box is inside the window.
- Preferences: a "Teaching" row, Check my calls and cards for blunders (the same switch as Play > Check User Actions, kept in `[teaching]`).
- Deal > Deal Filter (`dealfilter.rs`, PyQt `DealFilterDialog` + `_deal_passes_filter`): the filter is kept in `[deal_filter]` of bridge.toml; new deals are searched (the board's own
  deal first, then other deals under the same board number, dealer and vulnerability; 5000 tries, then the last deal and a note). `tools/diff_u8d.py filter`: 4000 deals x random filters.
- Deal > Players: the Human seat (from the next deal), All Computer = Autoplay, all hands face up. Deal > Single deal: new boards get no closed room.
- File > Print Current Hand (Ctrl+P, `printout.rs`): `print-NNN.html` and `print-NNN.pdf` in `~/sgw/Bridge` (no system print dialog in Slint). The HTML is PyQt's `_build_html` byte for byte
  (`diff_u8d.py print`, 400 random boards, layouts and section choices); the PDF is a plain text layout.
- Play > Compete or Pass Quiz (`competeq.rs`) and Defence Trainer (`defence.rs`): the problem packs are developer data (`<BIQ_TOOLS_DIR or ~/bridge_data/tools>/runs/mine/*.jsonl`), not shipped, as in PyQt;
  without them the dialog says so. `diff_u8d.py compete` / `defence`: the pack on this machine (163 / 300 problems), every text and every double-dummy value equal.
- Tests: `--test forms_u8d` (all of the above through the window, the PDF read back with pdftotext), `--test all_hands`, `--test prefs`, `--test blunder_u8c` (its pictures now use the text of a real position).
  `tools/pyqt_shot_u8d.py` draws PyQt's dialogs. Audit: `~/sgw/out/parity_u8.md`.

## Test isolation, hover explanations, Evaluation of actions (Rust U9)

- Every window test starts with `biq_ui::testenv::isolate()`: HOME, XDG_DATA_HOME, XDG_CONFIG_HOME, XDG_CACHE_HOME point at a scratch folder and the child-role variables
  (SGW_HOME, SGW_PLAN, SGW_LOBBY, SGW_CHILD, ...) are dropped before any window or worker starts; child processes inherit it. The data folder is still found by the walk from the
  executable and the current folder (`BIQ_PYQT_ROOT` is set to the real `~/sgw` only if that walk fails). `testenv::real_home()` is for pictures under `~/sgw/out`.
- Hover: `hover.rs` + the auction grid of `main.slint` (`call-tips`, `hover-cell`); Preferences rows "Auto-explain bids on hover", "Show the HCP range", "Show the suit-length
  requirements" (`hover_explain`, `show_hcp`, `show_len` in bridge.toml). `tools/diff_u9.py tips N SEED WORKDIR` compares the texts with PyQt's (example `u9_dump`).
- Deal Analysis / Evaluation of actions: the review's "Analysis" button (`evalactions.rs`, `evalactions_ui.rs`, `ui/evalactions.slint`); `tools/diff_u9.py grades N SEED WORKDIR`.
  Tests `u9_hover`, `u9_eval`; PyQt pictures `tools/pyqt_shot_u9.py`.

## Variations, Bidding Systems, Hand Log, seat inference boxes, Lesson deck (Rust U10)

- All on the generic form page of `forms.rs` (`Form::U10`, `u10.rs`): Deal > Variations, Deal > Lesson deck, Bidding > Bidding Systems, Play > Hand Log, Play > Show auction
  inferences (a switch, off by default). The live inference boxes are `infer.rs` + `ui/infer.slint`; the lesson-deck situations and dealing are `lessondeck.rs` (a port of the
  planner's families on `iq_common::PyRandom`, so a seed deals what the planner deals; it needs no developer folder).
- `tools/diff_u10.py catalog|sumlab|infer|deck` compare with PyQt's own code (example `u10_dump`); tests `u10_forms`, `u10_infer`, `u10_deck`; PyQt pictures `tools/pyqt_shot_u10.py`.
  The bugs found in PyQt are in FIXES.md (Rust U10).

## The small PyQt features (Rust U11)

- `u11.rs` (pages on the form page of `forms.rs`, `Form::U11`; a wide text row is row kind 9 of `main.slint`) and `u11_text.rs` (the pure texts and tables): Deal > Dealer and
  Vulnerability, Set Board Number, Load deal by number, Convert hand code / PBN, Remark Edit / View, Other ways to play (Pairs / Teams tournament); Play > Auction and Played Tricks;
  File > Export HTML, Save / Retrieve / Check configuration; Help > Help Contents, IMP table, Probabilities, Scoring reference, Bridge for Programmers. New Preferences rows: card
  style, suit order, turn the table when your computer partner declares (any seat), highlight playable cards, show played cards, log format, log folder, Pavlicek numbers. The window size and view are kept in
  `[layout]` of bridge.toml. A guest that loses its host tries again every 3 s for 30 s (`together.rs`, `BIQ_RETRY_SECONDS` / `BIQ_RETRY_MS` shorten it for a test).
- Player files: `~/sgw/Bridge/remarks.txt`, `Configurations/NAME.toml`, `Export/export-NNN.html`; settings only through `prefs::write_block`.
- `tools/diff_u11.py tables|convert|record|export|help|config` compare with PyQt's own code (example `u11_dump`); tests `u11_forms`, `u11_retry`; PyQt pictures
  `tools/pyqt_shot_u11.py`. The bugs found in PyQt are in FIXES.md (Rust U11).

## The last PyQt rows (Rust U13)

- `u13.rs` (pages on the form page of `forms.rs`, `Form::U13`): Play > Computer Multiplay (N boards by itself, a pause, a result file in `~/sgw/Bridge/Multiplay`, Stop), Play > Explain last
  signal (Ctrl+Shift+S), Bidding > Possible bids (every legal call with its meaning, Select Bid), Bidding > Show bidding flowchart (Ctrl+Shift+I), Bidding > Bid Simulation, Play > MiniBridge
  mode; File > Load closed-room database (LIN). `u13_lin.rs` is the LIN reader (a port, plus two repairs), `u13_flow.rs` the flowchart (PlantUML text plus the chart drawn in the window),
  `u13_sim.rs` the simulation, `u13_mini.rs` MiniBridge. Deal files may now be `.lin`. The MiniBridge options live in `[minibridge]` of bridge.toml.
- (One-Player mode, the Bid meaning editor and Lead / Signals N/S and E/W were left out here; Rust U14b below has them.)
- `tools/diff_u13.py lin|flow|sim|mini` compare with PyQt's own code (example `u13_dump`); test `u13_forms`; PyQt pictures `tools/pyqt_shot_u13.py`.

## Three PyQt features kept and made to work (Rust U14b)

- `u14_one.rs`: One Player mode (Deal > MiniBridge mode > One Player, a seat, "Use player for simulation"). The program is given one typed hand; every other call, card and dummy's hand
  is typed (call / card / hand pages on the form page, `Form::U14`). An input mode on the ordinary `Game` (unknown hands empty; `game::fill_unknown_hands` gives the engine a snapshot with the
  right card counts); Play > One Player: enter the next call or card resumes after Cancel. Test `u14_one` (two boards: North declares with the person as dummy; East declares with West's hand typed
  and Autoplay playing South from the hidden-hands snapshot; the board is logged).
- `u14_rules.rs` + `biq_core::bid_dependency`: Bidding > Bid meanings. The shipped `CONFIG/BIDRULE/<system>.json` is the read-only default, the player's edits go to `~/sgw/Bridge/BIDRULE/<system>.json`
  and replace the meaning shown for a matching call (`bid_descriptions::set_overrides`: hover tips, bidding panel, Possible bids, alert note); the bidder is not changed. Packages: the editor starts
  from blank forms without `CONFIG/BIDRULE` (it still works); `pack_appdir.sh` copies all of CONFIG, the suite packer's whitelist (build_sgw_appimage.sh, audit_appdir.sh) names only the two .CFG files.
  Test `u14_rules`.
- `u14_lead.rs`: Play > Lead & signals N/S, E/W, saved per side in bridge.toml and agreeing with Preferences' carding. `native_lead::LeadConv` (opening leads) and per-side attitude / count in
  `signals.rs` are what the computer plays and reads; `Settings::conv` (None = the old play) carries them. Test `u14_lead`.
- `tools/diff_u14.py deps|catalogue|lead` compare with PyQt's own code (example `u14_dump`): the rule language parser on 3263 texts, the five shipped catalogues through the editor's reader and writer
  (124 entries) and PyQt's own Load of them, the default lead card on 5000 holdings; PyQt pictures `tools/pyqt_shot_u14.py`, Rust ones in `~/sgw/out/u14_shots`.

## The bidding flowchart and Compare's double-dummy lists (FRI-c)

- View > Show bidding flowchart (Ctrl+Shift+I) is a boxes-and-arrows screen (`flow.slint`, `flowtree.rs`, `flow_ui.rs`): one screen per call of your seat (Earlier call /
  Later call, Left / Right keys, Esc closes), your hand's path in gold. Positions PyQt has a chart for use PyQt's own questions; every other position shows the
  questions the bidder's rules really ask there, read out of the bidder by asking it about 700 sample hands (the chart says how well the questions explain the bidder). Never
  PyQt's fixed "placeholder" chart. Test `fri_flow`.
- The Compare screen lists, under each room, the cards that cost tricks against double dummy; a click puts that room's board at the card and boxes it. Test `fri_compare`.

## Window fixes and keys (FRI-a)

- Players read "Precision" (`bidding_systems::display_name`); the id `Precision90M` stays in files, logs and the network protocol.
- Keys: Alt + the underlined letter of a menu opens it, the underlined letter of an item runs it; Autoplay Ctrl+A, Review Ctrl+R,
  Scores Ctrl+M, Hint (AI) Ctrl+I besides the older ones; buttons show their key in a tip. Ctrl+/ lists them. Menus: File, Deal, Bidding,
  Systems, Play, Tools, Help.
- Text size: Ctrl+Plus / Ctrl+Minus / Ctrl+0 (File menu too), 80 to 160 percent, kept in bridge.toml; a small window limits it.
- Analysis: numpad 1-9 magnify exactly one pane; B shows a hidden hand's Beliefs page. The Record shows suits in their colours.
- Tests: `precision_name`, `dialog_fit`, `record_colors`, `analysis_zoom`, `solo_seat`, `keys_menus`, `text_size` (the window walk is
  `tests/common/walk.rs`, which needs the Slint debug info compiled by `build.rs`).
