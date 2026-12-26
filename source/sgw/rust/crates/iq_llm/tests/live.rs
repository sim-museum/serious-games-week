// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_llm::*;
use serde_json::json;
use std::time::{Duration, Instant};

#[test]
fn live_bridge_analysis() {
    if std::env::var("IQ_LLM_LIVE").as_deref() != Ok("1") {
        eprintln!("skipped (set IQ_LLM_LIVE=1)");
        return;
    }
    let cfg = Config::load().with_backend(iq_llm::Backend::Local);
    let probe = Client::new(Config { timeout_secs: 10, ..cfg.clone() });
    let st = probe.status();
    if !st.reachable || st.chosen_model.is_none() {
        eprintln!("skipped: server not answering within 10 s: {:?}", st.error);
        return;
    }
    eprintln!("live: {} model={:?} (of {} listed)", st.base_url, st.chosen_model, st.models.len());
    let mut t = Transcript::new("Contract bridge", "duplicate, Standard American, 2/1 not played")
        .player("North", "engine, 14 HCP balanced")
        .player("South", "engine, 17 HCP balanced")
        .note("Dealer: North. Nobody vulnerable.");
    t.event("North passes", &[("rule", "needs 12+ HCP to open; has 11 HCP"), ("HCP", "11")]);
    t.event("East passes", &[("rule", "weak hand, no overcall")]);
    t.event("South opens 1NT", &[("rule", "15-17 HCP balanced opens 1NT"), ("HCP", "17"), ("double-dummy before", "NS can make 3NT"), ("double-dummy after", "NS can make 3NT")]);
    t.event("West passes", &[("rule", "no overcall")]);
    t.event("North raises to 3NT", &[("rule", "game values opposite 15-17 with 11 HCP"), ("double-dummy after", "3NT makes exactly")]);
    let req = AnalysisRequest::new(
        "You check bridge bidding records against the rule text and double-dummy facts supplied. Use only the transcript.",
        t,
        vec![
            Question::new("first_call_consistent", "Is North's first call (event 1) consistent with its rule text? Answer true or false.", json!({"type":"boolean"})).about(&[1]),
            Question::new("opening_bid", "Which bid did South open (event 3)? Give the bid, for example 1H.", json!({"type":"string"})).about(&[3]),
            Question::new("final_contract_makes", "Does the double-dummy fact after event 5 say the final contract makes? Answer yes or no.", json!({"type":"string","enum":["yes","no"]})).about(&[5]),
        ],
    );
    let client = Client::new(cfg);
    let t0 = Instant::now();
    let v = client.analyze(&req).expect("live analysis");
    eprintln!("live: answered in {:.1}s: {v}", t0.elapsed().as_secs_f64());
    assert!(iq_llm::json::validate(&v, &req.schema()).is_ok());
    let _ = Duration::from_secs(0);
}
