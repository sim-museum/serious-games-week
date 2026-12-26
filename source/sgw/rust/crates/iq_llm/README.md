# iq_llm

Blocking client for a **local** OpenAI-compatible LLM server, shared by the
Serious Games Week Rust games. Default endpoint `http://127.0.0.1:11435/v1`
(Ollama); the model is whatever the server lists first unless configured.

Config file `$XDG_CONFIG_HOME/sgw/llm.toml` (or `~/.config/sgw/llm.toml`), all keys optional:

```toml
base_url = "http://127.0.0.1:11435/v1"
model = "some-model"      # omit to use the first listed model
timeout_secs = 300
max_tokens = 4096
temperature = 0.2
context_tokens = 32768
```
Env overrides: `IQ_LLM_BASE_URL`, `IQ_LLM_MODEL`.

Design rule: the model is weaker than a frontier model, so build a
`Transcript` (numbered events with the engine's facts), attach narrow
`Question`s with answer schemas in an `AnalysisRequest`, and call
`Client::analyze` (or submit it to a `Queue` from a worker thread). Answers are
one JSON object keyed by question id, validated and retried.

See the crate docs in `src/lib.rs` for the full API. Live test:
`IQ_LLM_LIVE=1 cargo test -p iq_llm --test live -- --nocapture`.

`reasoning_effort` (default "none" -- measured 441 s with "low" vs 8 s with "none" on a bridge grading prompt, comparable answers; "none" | "low" | "medium" | "high", "" = not sent): a reasoning model can spend all of
`max_tokens` thinking on a long transcript and return no answer (Nemotron, 11-30: empty after 260 s; "none" answered at
once). A reply cut off that way (finish_reason "length", empty content) is asked again once with "none".
