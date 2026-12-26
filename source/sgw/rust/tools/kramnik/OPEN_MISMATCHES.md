# Kramnik Rust port: open mismatches and untested corners

No unresolved mismatch against the Python in any compared area. Known limits of the comparisons:

- `play_out` (quick results) scripted engines all ended in draws (max plies or an engine failure), so the mate and
  stalemate scores are covered only through the rules corpus, not through `play_out` itself.
- The "this table is full" refusal (a second guest) is written byte for byte as in Python but has no interop test.
- Peer disconnect text on a socket error comes from the OS (Python: Qt's error string); only the normal-close texts are
  compared.
- Reference-program personality files (`read_cmp` and its loader) are not ported (the install is absent here and
  the format names a commercial program); the opening-book reader `cmbook` is ported and tested on synthetic books.
- The search tests use fixed depths 2-4 with an unlimited clock; time-limited and `cancel` paths are not compared (they
  are not deterministic in Python either).
- `serde_json` needs the `float_roundtrip` feature to read the dumps exactly (done in `crates/games/kramnik`).
- Python float text beyond plain decimals (exponent form) is not reproduced by `pyjson` (no such values occur).
- Crash restart (`restart()` after the engine dies mid-search) is a Rust addition: Python returns None instead.

## Added with insight / coach / analysis / kansas / postgame / lessons / academy / together / iq_sgwplay

No unresolved mismatch in any compared area. Limits:

- The real Fairy-Stockfish binary is not built here, so the real-engine tests of test_coach / test_analysis / test_kansas
  (Probe, RealGame, Moments, Coach on real positions) were not run. The engine-driven code (Prober, evaluate_game,
  RuleSwitch, moments, coach) is compared against the scripted `fake_uci.py` (same commands sent, same results; for the two
  engines of RuleSwitch the log is compared sorted, since two processes interleave). `FAKE_UCI_SALT=1` (new, optional)
  makes the on/off engines disagree so trap/spotted moments occur.
- Postgame: the "Analysing the game... move i of n" progress text is compared to a literal formatted in the dump (it lives in a
  Qt lambda). The rating history date is UTC (Python: local time; the dump runs with TZ=UTC).
- sgwplay: `Plan::from_json` is strict about JSON types (Python's dataclass accepts any); a non-object SGW_PLAN JSON crashes
  the Python (AttributeError) and gives None in Rust; `problems` takes faulty pads in first-seen order (Python iterates a set:
  hash-order dependent; such plans were left out of the comparison); Python `int()` accepts non-ASCII digits, the port parser
  does not. The beacon's per-network broadcast addresses (found with the `ip` tool) are a parameter, not discovered.
- Not ported (Qt/GL only): widgets, ScreenPad / PadDriver / Pads (joystick devices), the lobby window, LocalPlayers process
  starting, Beacon's Qt socket, analysis_view.py drawing.
- Roots::default_root no longer falls back to a home path: $KRAMNIK_ROOT, else a walk up from the executable and the working
  directory for engine/kramnik.ini; the tests that read the Python install need KRAMNIK_ROOT set.
