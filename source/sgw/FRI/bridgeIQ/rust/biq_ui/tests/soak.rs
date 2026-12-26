// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::{Actor, Phase};
use biq_core::models::*;
use biq_core::scoring;
use biq_ui::fake_llm::{test_config, DEAD_URL};
use biq_ui::{headless, paths, Ctl, MainWindow};
use slint::{ComponentHandle, Timer, TimerMode};
use std::io::Write;
use std::path::PathBuf;
use std::time::{Duration, Instant};

const HANG: Duration = Duration::from_secs(120);

fn wait_until(limit: Duration, done: impl Fn() -> bool + 'static) -> bool {
    let timer = Timer::default();
    let t0 = Instant::now();
    let ok = std::rc::Rc::new(std::cell::Cell::new(false));
    let ok2 = ok.clone();
    timer.start(TimerMode::Repeated, Duration::from_millis(20), move || {
        if done() {
            ok2.set(true);
            let _ = slint::quit_event_loop();
        } else if t0.elapsed() > limit {
            let _ = slint::quit_event_loop();
        }
    });
    slint::run_event_loop().expect("event loop");
    drop(timer);
    ok.get()
}

fn status(key: &str) -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|t| t.lines().find(|l| l.starts_with(key)).and_then(|l| l.split_whitespace().nth(1).and_then(|v| v.parse().ok())))
        .unwrap_or(0)
}

fn fds() -> usize {
    std::fs::read_dir("/proc/self/fd").map(|d| d.count()).unwrap_or(0)
}

fn slope(xs: &[f64], ys: &[f64]) -> f64 {
    let n = xs.len() as f64;
    if xs.len() < 2 {
        return 0.0;
    }
    let (mx, my) = (xs.iter().sum::<f64>() / n, ys.iter().sum::<f64>() / n);
    let num: f64 = xs.iter().zip(ys).map(|(x, y)| (x - mx) * (y - my)).sum();
    let den: f64 = xs.iter().map(|x| (x - mx) * (x - mx)).sum();
    if den == 0.0 { 0.0 } else { num / den }
}

fn main() {
    biq_ui::testenv::isolate();
    let Some(n) = std::env::var("BIQ_SOAK").ok().and_then(|v| v.parse::<usize>().ok()) else {
        println!("soak: BIQ_SOAK=N not set, nothing to do");
        biq_core::game::exit_clean(0);
    };
    let first: i64 = std::env::var("BIQ_SOAK_START").ok().and_then(|v| v.parse().ok()).unwrap_or(3);
    let home = biq_ui::testenv::real_home();
    let out = std::env::var("BIQ_SOAK_OUT").map(PathBuf::from).unwrap_or_else(|_| home.join("sgw/out/soak"));
    std::fs::create_dir_all(&out).unwrap();
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let work = out.join(format!("run_{stamp}_{}", std::process::id()));
    let logdir = work.join("log");
    let cfgdir = work.join("config");
    std::fs::create_dir_all(&cfgdir).unwrap();
    let repo_cfg = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../bridgeIQ/CONFIG/B-PREFER.CFG");
    let text = std::fs::read_to_string(&repo_cfg).expect("repo B-PREFER.CFG");
    std::fs::write(cfgdir.join("B-PREFER.CFG"), text.replace("preference.claude_code_enabled = 0", "preference.claude_code_enabled = 1")).unwrap();
    unsafe {
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_LOG_DIR", &logdir);
        std::env::set_var("BIQ_CONFIG_DIR", &cfgdir);
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("SGW_LLM", "local");
        std::env::set_var("IQ_LLM_BASE_URL", DEAD_URL);
    }
    let csv_path = out.join(format!("soak_{stamp}.csv"));
    let mut csv = std::fs::File::create(&csv_path).unwrap();
    writeln!(csv, "n,board,contract,declarer_tricks,ns_score,secs,rss_kb,threads,fds,cards,score_ok,log_ok,dd_ok,extras,problems").unwrap();
    println!("soak: {n} boards from board {first}, csv {}", csv_path.display());

    let adapter = headless::install(1280, 800);
    let _ = &adapter;
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let ctl = Ctl::new(&win, paths::find_env(), first);
    ctl.set_ai_config(test_config(DEAD_URL));
    let mut failures: Vec<String> = vec![];
    let (mut secs, mut rss, mut thr, mut fdv, mut idx): (Vec<f64>, Vec<f64>, Vec<u64>, Vec<usize>, Vec<f64>) = (vec![], vec![], vec![], vec![], vec![]);
    let mut hung = false;
    let t_all = Instant::now();

    for i in 1..=n {
        let mut problems: Vec<String> = vec![];
        let mut extras: Vec<&str> = vec![];
        let t0 = Instant::now();
        if i == 1 {
            ctl.start();
        } else {
            ctl.new_deal();
        }
        let board_no = ctl.shared.lock().unwrap().board_no;
        if board_no != first + i as i64 - 1 {
            problems.push(format!("the board played is {board_no}, not {} (BIQ_SOAK_START={first}, board {i} of the run)", first + i as i64 - 1));
        }

        if i % 10 == 0 {
            let c = ctl.clone();
            let turn = wait_until(HANG, move || {
                let s = c.shared.lock().unwrap();
                s.game.as_ref().map(|g| matches!(g.actor(), Actor::Human(_)) || g.phase == Phase::Done).unwrap_or(false) && !s.note.thinking
            });
            if !turn {
                problems.push("hang: no turn for the person within 120 s".into());
            } else {
                let (ph, alen) = {
                    let s = ctl.shared.lock().unwrap();
                    let g = s.game.as_ref().unwrap();
                    (g.phase, g.board.auction.len())
                };
                if ph == Phase::Bidding {
                    ctl.hint();
                    let c = ctl.clone();
                    if !wait_until(Duration::from_secs(60), move || {
                        let h = c.shared.lock().unwrap().note.hint.clone();
                        h.starts_with("Hint: ") && !h.contains("thinking")
                    }) {
                        problems.push("Hint gave no answer in 60 s".into());
                    }
                    ctl.human_call(biq_core::game::pass());
                    let hist = ctl.shared.lock().unwrap().history.len();
                    if hist != 1 {
                        problems.push(format!("history has {hist} entries after one call"));
                    }
                    ctl.undo();
                    let (h2, a2) = {
                        let s = ctl.shared.lock().unwrap();
                        (s.history.len(), s.game.as_ref().map(|g| g.board.auction.len()).unwrap_or(99))
                    };
                    if h2 != 0 || a2 != alen {
                        problems.push(format!("Undo left history {h2}, auction {a2} (was {alen})"));
                    }
                    extras.push("hint+undo");
                } else {
                    extras.push("noundo");
                }
            }
        }
        win.invoke_autoplay();
        let c = ctl.clone();
        let ok = wait_until(HANG, move || {
            let s = c.shared.lock().unwrap();
            let Some(g) = s.game.as_ref() else { return false };
            g.phase == Phase::Done && s.after.dd.is_some() && (g.contract.is_none() || s.after.steps.is_some())
        });
        if !ok {
            let ph = ctl.shared.lock().unwrap().game.as_ref().map(|g| format!("{:?}", g.phase)).unwrap_or_default();
            problems.push(format!("HANG: board {board_no} not finished with its double-dummy data after 120 s (phase {ph})"));
            hung = true;
        }
        let secs_board = t0.elapsed().as_secs_f64();

        let (mut cards, mut score_ok, mut log_ok, mut dd_ok) = (0usize, false, false, false);
        let mut contract_s = "pass".to_string();
        let (mut dtricks, mut ns) = (0i64, 0i64);
        if !hung {
            let s = ctl.shared.lock().unwrap();
            let g = s.game.as_ref().unwrap();
            cards = g.board.tricks.iter().map(|t| t.cards.len()).sum();
            match (&g.outcome, g.contract) {
                (Some(o), Some(c)) => {
                    contract_s = c.to_str() + &format!(" {}", seat_to_char(c.declarer));
                    dtricks = o.declarer_tricks as i64;
                    ns = o.ns_score as i64;
                    let want = scoring::calculate_contract_score(&c, o.declarer_tricks as i32, g.board.vul().is_vulnerable(c.declarer)) as i64;
                    let want_ns = if seat_is_ns(c.declarer) { want } else { -want };
                    score_ok = o.ns_score as i64 == want_ns && o.ew_score as i64 == -want_ns && g.board.tricks.len() == 13;
                    if !score_ok {
                        problems.push(format!("score: window {} biq_core {want_ns} ({contract_s}, {dtricks} tricks)", o.ns_score));
                    }
                    if cards != 52 {
                        problems.push(format!("{cards} cards played"));
                    }
                }
                (Some(o), None) => {
                    score_ok = o.ns_score == 0 && o.ew_score == 0;
                    if !score_ok || !g.board.tricks.is_empty() {
                        problems.push("passed-out board with a score or tricks".into());
                    }
                    cards = 52;
                }
                _ => problems.push("no outcome".into()),
            }
            dd_ok = matches!(&s.after.dd, Some(Ok(_)));
            if !dd_ok {
                problems.push(format!("double-dummy table not filled: {:?}", s.after.dd.as_ref().map(|r| r.as_ref().err().cloned())));
            }
            let id = biq_core::pavlicek::deal_id(&g.original);
            drop(s);
            if !win.get_score_open() {
                problems.push("score dialog not open".into());
            }
            let bdl = std::fs::read_to_string(logdir.join("log-001.sgw")).unwrap_or_default();
            let pbn = std::fs::read_to_string(logdir.join("log-001.pbn")).unwrap_or_default();
            let ppl = std::fs::metadata(logdir.join("log-001.ppl")).map(|m| m.len()).unwrap_or(0);
            let passed_out = contract_s == "pass";
            log_ok = passed_out || (bdl.contains(&id) && pbn.matches("[Board \"").count() >= 1 && ppl > 0);
            if !log_ok {
                problems.push(format!("board log not written (bdl has deal id: {}, pbn boards {}, ppl {ppl} bytes)", bdl.contains(&id), pbn.matches("[Board \"").count()));
            }
        }

        if !hung && i % 10 == 0 {
            win.invoke_review();
            if !win.get_review_open() {
                problems.push("Review did not open".into());
            }
            win.invoke_rv_close();
            if win.get_review_open() {
                problems.push("Review did not close".into());
            }
            win.invoke_dd_review();
            if !win.get_review_open() {
                problems.push("DD review did not open".into());
            }
            let mut steps = 0;
            while win.get_rv_can_next() && steps < 400 {
                win.invoke_rv_nav(3);
                steps += 1;
            }
            if win.get_rv_can_next() {
                problems.push("DD review: > never reached the end".into());
            }
            win.invoke_rv_close();
            if win.get_review_open() {
                problems.push("DD review did not close".into());
            }
            win.invoke_evaluate();
            win.invoke_eval_own();
            let w = win.as_weak();
            if !wait_until(Duration::from_secs(120), move || w.upgrade().map(|w| w.get_overlay_open()).unwrap_or(false)) {
                problems.push("Evaluate gave no answer in 120 s".into());
            }
            win.invoke_overlay_close();
            extras.push("review+dd+eval");
        }
        if !hung && i % 25 == 0 {
            ctl.ai_analysis();
            let w = win.as_weak();
            let ok = wait_until(Duration::from_secs(5), move || w.upgrade().map(|w| w.get_overlay_open()).unwrap_or(false));
            let t = win.get_overlay_text().to_string();
            if !ok || !(t.contains("No local model") || t.contains("Passed out") || t.contains("switched off")) || win.get_ai_busy() {
                problems.push(format!("AI analysis without a model: ok {ok}, busy {}, text {:?}", win.get_ai_busy(), t.chars().take(80).collect::<String>()));
            }
            win.invoke_overlay_close();
            extras.push("ai");
        }

        let (r, t, f) = (status("VmRSS:"), status("Threads:"), fds());
        println!(
            "{i:4} board {board_no:5} {contract_s:8} tricks {dtricks:2} ns {ns:5} {secs_board:6.2}s rss {r} kB thr {t} fd {f}{}{}",
            if extras.is_empty() { String::new() } else { format!(" [{}]", extras.join(",")) },
            if problems.is_empty() { String::new() } else { format!("  PROBLEMS: {}", problems.join("; ")) }
        );
        writeln!(csv, "{i},{board_no},{contract_s},{dtricks},{ns},{secs_board:.3},{r},{t},{f},{cards},{score_ok},{log_ok},{dd_ok},{},{}", extras.join("+"), problems.join(" | ").replace(',', ";")).unwrap();
        let _ = csv.flush();
        if !problems.is_empty() {
            failures.push(format!("board {board_no}: {}", problems.join("; ")));
        }
        secs.push(secs_board);
        rss.push(r as f64);
        thr.push(t);
        fdv.push(f);
        idx.push(i as f64);
        if hung {
            break;
        }
    }

    let m = secs.len().max(1) as f64;
    let (smean, smax) = (secs.iter().sum::<f64>() / m, secs.iter().cloned().fold(0.0, f64::max));
    let rmax = rss.iter().cloned().fold(0.0, f64::max);
    let sl = slope(&idx, &rss) * 100.0;
    let h = idx.len() / 2;
    let sl2 = if idx.len() >= 4 { slope(&idx[h..], &rss[h..]) * 100.0 } else { 0.0 };
    let summary = format!(
        "SOAK SUMMARY: boards {} of {n}, failures {}, hang {hung}, wall {:.0}s\n  time per board: mean {smean:.2}s max {smax:.2}s\n  RSS kB: first {} last {} max {rmax:.0}, slope {sl:.0} kB/100 boards (second half {sl2:.0})\n  threads first {} last {}, fds first {} last {}",
        secs.len(),
        failures.len(),
        t_all.elapsed().as_secs_f64(),
        rss.first().copied().unwrap_or(0.0),
        rss.last().copied().unwrap_or(0.0),
        thr.first().copied().unwrap_or(0),
        thr.last().copied().unwrap_or(0),
        fdv.first().copied().unwrap_or(0),
        fdv.last().copied().unwrap_or(0)
    );
    println!("{summary}");
    let (fr, bg, yl) = biq_core::dds::lock_stats();
    println!("dds lock [calls, blocked, wait ms] open {:?} closed {:?}, closed yielded {} ms", [fr[0], fr[1], fr[2] / 1_000_000], [bg[0], bg[1], bg[2] / 1_000_000], yl / 1_000_000);
    for f in failures.iter().take(20) {
        println!("  FAIL {f}");
    }
    let _ = writeln!(csv, "# {}", summary.replace('\n', "\n# "));
    println!("{}", if failures.is_empty() { "SOAK TEST PASSED" } else { "SOAK TEST FAILED" });
    biq_core::game::exit_clean(if failures.is_empty() { 0 } else { 1 });
}
