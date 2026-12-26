# racer_coach

Post-session driving analysis for the julia racer (and later the Rust racer), on the **local** LLM (PO 2026-11-30:
no Claude in the games; the model may be much smaller than a frontier model, so it gets a detailed transcript and
narrow questions).

    racer_coach channels FILE.ld   # the log's channels and .ldx details
    racer_coach facts FILE.ld      # the computed facts and the exact prompt (no model call)
    racer_coach analyze FILE.ld    # asks the local model; writes FILE.coach.txt next to the log

The facts are computed here, never by the model: laps from the lap-distance wrap (the .ldx beacons mark restarts),
comparable/clean laps (resets, pit lane, off-track, stops), corners as the best lap's significant speed minima, and per
corner and lap the lift/brake point, brake force, entry/slowest/exit speed, gear and segment time; plus the corner that
loses the most time and the theoretical best lap. The model writes the summary and the advice; its corner answer is
limited to the corner numbers that exist.

Model and endpoint: iq_llm's config (`~/.config/sgw/llm.toml`, or `IQ_LLM_MODEL` / `IQ_LLM_BASE_URL`). With no config
the first model the server lists is used; on this PC that is a variant made for the `nemo` shell, so name the 120B
model (`IQ_LLM_MODEL=nemotron-3.5-super:120b-a12b-q4_K_M`) until a config exists.

Live runs 2026-11-30 (Zandvoort, 3 laps, the 120B model): 4 min with reasoning on; 16 s with iq_llm's default reasoning_effort "none". The report prints the computed verdicts (worst corner, lap spread) next to the model's answers, so a contradiction is visible.
