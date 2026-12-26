# Go port: open mismatches and known limits

No differential test is failing. What is not (or cannot be) proven identical:

1. **Stone order at the root of 10 corpus games** (handicap stones made by `place_handicap_stones`, compressed `AB aa:cc`
   lists). CPython builds those from hash-randomised sets, so Python itself gives a different `game.stones` order in every
   process; `golden/insight.jsonl` holds one process's order. `tests/insight_diff.rs` skips only the order check for
   those games (`unordered` flag in golden/query.jsonl); their insights are still compared and match.
2. **gzip bytes outside Linux.** The KT pack is byte-identical to CPython only when the system `libz.so.1` is linked
   (`build.rs`, Linux). Elsewhere `flate2`/zlib-rs writes valid gzip with different deflate bytes; reading is unaffected.
   An AppImage built here therefore needs `libz.so.1` on the target (present on every Ubuntu install).
3. **Not ported** (the AI steps added `ai.rs`, `report.rs`, `SgfWriteOptions`, `utils.rs`): shortcuts
   (`KTSF`/`KTSID`: dropped on write), the Kivy `Theme` colour (only `INFO_PV_COLOR` is copied).
4. **English only.** `i18n::tr` reads the English catalogue (`data/katrain_en.mo`); other locales are not embedded.
5. `Event::Log` carries KaTrain's error-level log lines; its debug/extra-debug logging is not reproduced.
6. **AI (`ai.rs`)**: only error-level log lines are reproduced (the debug logging is not); exception *texts* match the
   Python for the cases the tests reach (`KeyError`, `IndexError`, `ZeroDivisionError`, the two `Exception`s), but an
   illegal move from `generate_ai_move` surfaces as `AiError::Exception("GameError: ...")`, not as Python's
   `IllegalMoveException` text. An empty extra analysis (`{}`) is treated as "no analysis" (the Python waits for ever).
   `EngineBackend` handles one extra query at a time (as the strategies do) and is checked only against the real CPU
   KataGo for legality, not for equality (the engine is not deterministic). Python's `GameNode.__init__` draws
   `undo_threshold` from the global `random`: `generate_ai_move` mirrors that draw (a new node costs one `random()`),
   other node creations in the port do not.
7. **SGF writing**: `KT` packs written without `kt_mtime` carry the current time in the gzip header (as in Python);
   the tests fix it to 0. `py_json_dumps` now escapes DEL (0x7f) like `ensure_ascii` (it did not before).
8. **netplay**: identical wire bytes and events over loopback in every tested combination (Python/Rust, both roles,
   refusals by build and password, unicode, full game). One timing difference is inherent in the original: a refused
   guest may or may not manage to send its hello before the host's `bye` arrives (Python's `join` races its own reader
   thread), so the bytes such a guest *sends* are not compared in the "this game is full" case.
