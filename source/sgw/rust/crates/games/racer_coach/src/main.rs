// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_coach::{analysis, coach, ld};
use std::path::PathBuf;

fn die(m: String) -> ! { eprintln!("{m}"); std::process::exit(1) }

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 { eprintln!("usage: racer_coach channels|facts|analyze FILE.ld"); std::process::exit(2); }
    let p = PathBuf::from(&args[2]);
    let file = ld::read_ld(&p).unwrap_or_else(|e| die(e));
    match args[1].as_str() {
        "channels" => {
            println!("{:?}", file.meta);
            for c in &file.channels {
                let (mn, mx) = c.data.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |a, &v| (a.0.min(v), a.1.max(v)));
                println!("{:32} {:8} {:4} Hz {:7} samples  [{mn:.3}, {mx:.3}]", c.name, c.unit, c.freq, c.data.len());
            }
            if let Ok(x) = ld::read_ldx(&p.with_extension("ldx")) {
                println!("beacons {:?}", x.beacons);
                for (k, v) in &x.details { println!("  {k} = {v}"); }
            }
        }
        "facts" | "analyze" => {
            let series = analysis::Series::from_ld(&file).unwrap_or_else(|e| die(e));
            let s = analysis::analyse(&series);
            let v = coach::verdicts(&s);
            let t = coach::transcript(&file.meta, &s, &v);
            let cfg = iq_llm::Config::load();
            let built = coach::build_for(&s, &v, t.clone(), &cfg);
            let mut report = String::new();
            report.push_str(&t.render());
            if args[1] == "facts" {
                if let Some(b) = &built.books {
                    println!("books: sections {:?}, culture {:?}, tags {:?}{}", b.sections, b.culture_used, b.tags_matched,
                             if b.cut.is_empty() { String::new() } else { format!(", cut {:?}", b.cut) });
                }
                println!("{report}\n----- prompt as sent -----\n{}", built.request.prompt(&cfg));
                return;
            }
            let client = iq_llm::Client::new(cfg.clone());
            let cache = coach::cache();
            let (answer, from_cache) = coach::ask_cached(&built, cache.as_ref(), |r| client.analyze(r));
            let model = if cfg.backend == iq_llm::Backend::Local && !from_cache { client.status().chosen_model } else { None };
            report.push_str("\n\nCOACH");
            match answer {
                Ok(a) => {
                    report.push_str(&format!(" ({}{}{})\n", cfg.backend.writer(), model.as_deref().map(|m| format!(" {m}")).unwrap_or_default(),
                                             if from_cache { ", from the analysis cache" } else { "" }));
                    let notes = coach::check(&a, &s, &v);
                    if let Some(x) = a.get("summary").and_then(|x| x.as_str()) { report.push_str(&format!("Session: {x}\n")); }
                    if let Some(x) = a.get("focus_corner") {
                        report.push_str(&format!("Work on corner {}: {}\n", x["corner"], x["reason"].as_str().unwrap_or("")));
                        if let Some((c, loss)) = v.worst_corner {
                            let agree = x["corner"].as_u64() == Some(c as u64);
                            report.push_str(&format!("  (computed: corner {c} loses the most time, {loss:+.2} s per lap on the other clean laps{})\n",
                                                     if agree { "" } else { "; the model chose differently" }));
                        }
                    }
                    if let Some(x) = a.get("advice").and_then(|x| x.as_str()) { report.push_str(&format!("Try: {x}\n")); }
                    if let Some(x) = a.get("consistency") {
                        report.push_str(&format!("Consistency: {} -- {}\n", x["rating"].as_str().unwrap_or(""), x["why"].as_str().unwrap_or("")));
                        let clean: Vec<f64> = s.laps.iter().filter(|l| l.clean()).map(|l| l.time).collect();
                        if clean.len() >= 2 {
                            let (lo, hi) = clean.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |a, &t| (a.0.min(t), a.1.max(t)));
                            let r = x["rating"].as_str().unwrap_or("");
                            let fits = coach::rating_fits(r, hi - lo);
                            report.push_str(&format!("  (computed: clean laps {} to {}, spread {:.2} s{})\n", analysis::laptime(lo), analysis::laptime(hi), hi - lo,
                                                     if fits { String::new() } else { format!(", which is \"{}\"", coach::consistency_band(hi - lo)) }));
                        }
                    }
                    for n in &notes { eprintln!("racer_coach: check: {n}"); }
                    report.push_str(&format!("\nwritten by: {}\n", client.writer()));
                }
                Err(e) => {
                    let plain = cfg.plain_error(&e);
                    eprintln!("racer_coach: no coaching: {e}");
                    report.push_str(&format!("\nThe coach is not available: {plain}\n"));
                }
            }
            let out = PathBuf::from(format!("{}.coach.txt", p.with_extension("").display()));
            std::fs::write(&out, &report).unwrap_or_else(|e| die(format!("{}: {e}", out.display())));
            println!("{report}\nwritten: {}", out.display());
        }
        _ => { eprintln!("unknown command {}", args[1]); std::process::exit(2); }
    }
}
