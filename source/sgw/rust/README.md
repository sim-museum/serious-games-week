# sgw Rust workspace: pokerIQ, Kramnik chess, Go (from KaTrain)

Spec: `~/sgw/docs/261127_1016_sgw_specification.md` (sections 4, 5, 6.1, 6.3, 6.5, 7).
Other ports keep their own workspaces: bridgeIQ `~/sgw/FRI/bridgeIQ/rust`, VU `~/sgw/TUE/ultimate_rust/rust`,
the racer joins this workspace (crates/games/racer_*; no workspace-wide FP flags: racer_phys must match Julia bit for bit).

- `crates/iq_common` keys, zoom, palette, settings, paths (shared with bridgeIQ once the API settles)
- `crates/iq_engine` external engines: UCI (Fairy-Stockfish, lc0), KataGo JSON analysis
- `crates/iq_ui` shared Slint components
- `crates/iq_audio` sound clips (16-bit WAV) through ALSA, `libasound.so.2` loaded at run time (nothing linked; silent where absent)
- `crates/iq_sgwplay` the sgwplay lobby, seats, pads (Python `sgwplay/`, identical copy in every Qt game)
- `crates/games/{kramnik,poker,go}` game logic first (differential-tested against the Python), then Slint screens
- `crates/games/racer_phys` the racer's vehicle physics, generated from the julia racer's ModelingToolkit model, bit-identical to Julia (spec 6.7 R2; checks in juliaRacer/gen/verify_rust_*.jl)
- `crates/sgw` the multi-call binary: `sgw [menu|chess|poker|go]`
- `tools/<game>/` differential drivers (Python side) and fixed corpora

Build: `cargo build`. The PC has no fontconfig -dev package: `.cargo/config.toml` points pkg-config at
`tools/linkshim/`, which links the runtime `libfontconfig.so.1` (present on every desktop Ubuntu).
Smoke: `SGW_SMOKE=1 target/debug/sgw` opens the menu for 2 s and exits 0.
