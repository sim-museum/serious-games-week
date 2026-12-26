// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_llm::LlmError;
use replay_analyst::{cache, check, culture, facts, prompt, analyze, Llm, Options};
use serde_json::{json, Value};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::rc::Rc;

const BOB: &str = include_str!("fixtures/bob_2v2.facts.json");
const ESCORT: &str = include_str!("fixtures/escort_intercept.facts.json");
const UNKNOWNS: &str = include_str!("fixtures/unknowns.facts.json");
const REAL_DOGFIGHT: &str = include_str!("fixtures/real/flight-20261202-113716.facts.json");
const REAL_RAID: &str = include_str!("fixtures/real/flight-20261202-210108.facts.json");
const REAL_INTERCEPT: &str = include_str!("fixtures/real/flight-20261205-205633.facts.json");
const CULTURE: &str = include_str!("fixtures/air-combat/culture.md");
const FRAMEWORK: &str = include_str!("fixtures/air-combat/framework.md");

fn fx(s: &str) -> Value {
    serde_json::from_str(s).unwrap()
}
fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/air-combat")
}
fn temp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("replay_analyst_test_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn transcript_renders_every_section_with_ids_labelled() {
    let r = facts::render(&fx(BOB));
    let t = r.text(true);
    let has = |s: &str| assert!(t.contains(s), "missing {s:?} in\n{t}");
    has("Recording: file=flight_0412.acmi, game=bob, date=1940-09-15, duration_s=1260.0, player_id=a3");
    has("Window analysed: from_s=0.0, to_s=1260.0 (1260 s)");
    has("Player: a3 (Spitfire, player); (derived) bursts fired 1, hits scored 0, hits taken 11");
    has("COMBATANTS (4: 2 RAF, 2 Luftwaffe)");
    has("a3: call Red 2, side RAF, aircraft Spitfire (fighter), flight F1, role wingman, first_s=0.0, last_s=551.0, removed_at_s=551.0, fuel_pct_end=UNKNOWN, THE PLAYER");
    has("F1 pair of 2 RAF Spitfire (fighter) t=0.0-512.0 s (512 s), lead a4 (Spitfire), members [a3, a4], spacing_m_median=60, heading_deg=120");
    has("E1 t=395.0-551.0 s (156 s) between: [a3 (Spitfire, player), a4 (Spitfire), b7 (Bf 109), b8 (Bf 109)]");
    has("start state b7 (Bf 109): alt_m=4450, tas_ms=142, energy_m=5478, ata_to_nearest_opponent_deg=9");
    has("advantage at start: altitude Luftwaffe, speed Luftwaffe, energy Luftwaffe, position even");
    has("events (3): t=402.0 s merge P1; t=411.0 s energy_fight P2; t=431.0 s turn_fight P3");
    has("PHASES (3: 1 merge, 1 energy_fight, 1 turn_fight)");
    has("P1 t=402.0-431.0 s (29 s) merge between: [a3 (Spitfire, player), b7 (Bf 109)], confidence high, range_m_start=2100");
    has("tas_ms={a3 (Spitfire, player): 118, b7 (Bf 109): 142} (first = a3, second = b7)");
    has("(derived) energy height at phase start: a3 (Spitfire, player) is ahead of b7 (Bf 109) by 150 m");
    has("(derived) energy height at the merge: b7 (Bf 109) is ahead of a3 (Spitfire, player) by 468 m");
    has("who_has_angles=b7 (Bf 109)");
    has("SHOTS (2 bursts: 1 hit, 1 no_hit_recorded; (derived) rounds recorded 140, rounds UNKNOWN in 0 bursts, hits 11)");
    has("S1 t=498.0-499.5 s (1.5 s) b7 (Bf 109) -> a3 (Spitfire, player), target_source=hit_event, rounds_fired=60, hits=11, hits_by_target={a3 (Spitfire, player): 11}, range_m=240");
    has("OUTCOMES (2: 1 damage, 1 removed_after_hits; the recording has no kill event)");
    has("O2 t=551.0 s removed_after_hits of a3 (Spitfire, player) by b7 (Bf 109) [LOW CONFIDENCE");
    has("P3 t=431.0-512.0 s (81 s) turn_fight");
    has("[LOW CONFIDENCE: do not over-interpret this phase]");
    has("F2 wingman a3 separated from leader a4 in P3");
    has("NOT IN THE RECORDING (UNKNOWN by nature)\n  - fuel and ammunition remaining");
    has("TELEMETRY SUMMARY (2 aircraft)\n  a3 (Spitfire, player): max_g=6.2, min_ias_ms=71, alt_m=[3900, 4500], energy_loss_m=750");
    assert!(!r.text(false).contains("TELEMETRY SUMMARY"));
    assert!(!t.contains("Sections missing"), "{t}");
}

#[test]
fn transcript_keeps_every_unknown() {
    let t = facts::render(&fx(UNKNOWNS)).text(true);
    let has = |s: &str| assert!(t.contains(s), "missing {s:?} in\n{t}");
    has("game=UNKNOWN, date=UNKNOWN");
    has("Window analysed: from_s=UNKNOWN, to_s=UNKNOWN\n");
    has("a1: call Green 3, side RAF, aircraft UNKNOWN (UNKNOWN), flight UNKNOWN, role UNKNOWN");
    has("f9: call UNKNOWN, side UNKNOWN, aircraft Bf 110 (UNKNOWN), flight UNKNOWN, role UNKNOWN, first_s=UNKNOWN, last_s=UNKNOWN, removed_at_s=UNKNOWN");
    has("FORMATIONS (0)\n  none detected");
    has("range_m_start=UNKNOWN, closure_ms=UNKNOWN");
    has("tas_ms={a1 (Green 3, player): UNKNOWN, f9 (Bf 110): UNKNOWN}");
    has("S1 t=140.0-140.0 s (0 s) f9 (Bf 110) -> UNKNOWN, target_source=UNKNOWN, rounds_fired=UNKNOWN, hits=0");
    has("range_m=UNKNOWN, ata_deg=UNKNOWN, angle_off_deg=UNKNOWN, deflection_deg=UNKNOWN");
    has("none recorded (UNKNOWN whether any aircraft was damaged or lost)");
    has("max_g=UNKNOWN, min_ias_ms=UNKNOWN, alt_m=[UNKNOWN, UNKNOWN], energy_loss_m=UNKNOWN");
    assert!(!t.contains("null"), "{t}");
}

#[test]
fn reader_accepts_schema_1_and_names_missing_sections() {
    let f = json!({"schema": 1, "combatants": [{"id": "1a", "aircraft": "Spitfire", "player": true}]});
    assert!(facts::validate(&f).is_ok());
    assert_eq!(facts::missing_sections(&f), vec!["recording", "window", "formations", "engagements", "phases", "shots", "outcomes", "telemetry_summary", "flags", "unknown"]);
    let t = facts::render(&f).text(true);
    for s in [
        "Sections missing from this facts file (all UNKNOWN): recording, window,",
        "Recording: UNKNOWN",
        "Window analysed: UNKNOWN",
        "Player: UNKNOWN",
        "1a: call UNKNOWN, side UNKNOWN, aircraft Spitfire (UNKNOWN), flight UNKNOWN, role UNKNOWN, first_s=UNKNOWN",
        "ENGAGEMENTS (0)\n  UNKNOWN",
        "UNKNOWN whether any shots were fired",
        "UNKNOWN whether any aircraft was damaged or lost",
        "TELEMETRY SUMMARY: UNKNOWN",
    ] {
        assert!(t.contains(s), "missing {s:?} in\n{t}");
    }
    for bad in [json!({"combatants": [], "phases": []}), json!({"schema": 2, "combatants": []}), json!({"schema": 1}), json!({"schema": 1, "combatants": [], "shots": {}}), json!([1])] {
        assert!(facts::validate(&bad).is_err(), "{bad}");
    }
    assert!(facts::validate(&json!({"schema": 2, "combatants": []})).unwrap_err().contains("schema 2"));
    for real in [REAL_DOGFIGHT, REAL_RAID, REAL_INTERCEPT, BOB, ESCORT, UNKNOWNS] {
        assert!(facts::validate(&fx(real)).is_ok());
        assert!(facts::missing_sections(&fx(real)).is_empty());
    }
}

#[test]
fn unit_kinds_follow_the_key_names() {
    use facts::Kind::*;
    for (k, want) in [
        ("range_min_m", Some(Length)),
        ("e_m_merge", Some(Length)),
        ("delta_m_end_first_minus_second", Some(Length)),
        ("spacing_m_median", Some(Length)),
        ("tas_ms", Some(Speed)),
        ("min_ias_ms", Some(Speed)),
        ("turn_rate_degs", Some(Rate)),
        ("ata_deg_start", Some(Angle)),
        ("aspect_deg_median", Some(Angle)),
        ("deflection_deg", Some(Angle)),
        ("t_closest_s", Some(Time)),
        ("t_merge_s", Some(Time)),
        ("removed_at_s", Some(Time)),
        ("t_end", Some(Time)),
        ("max_g", Some(G)),
        ("rounds_fired", Some(Count)),
        ("fraction_within_3km", Some(Fraction)),
        ("player_id", None),
        ("start_state", None),
    ] {
        assert_eq!(facts::kind_of_key(k), want, "{k}");
    }
}

#[test]
fn situation_tags_follow_the_facts() {
    let t = facts::situation_tags(&fx(BOB));
    for w in ["low energy", "missed deflection", "formation break", "merge", "kill", "turn fight"] {
        assert!(t.iter().any(|x| x == w), "{w} in {t:?}");
    }
    let e = facts::situation_tags(&fx(ESCORT));
    for w in ["escort", "intercept", "bomber", "kill", "surprise"] {
        assert!(e.iter().any(|x| x == w), "{w} in {e:?}");
    }
    assert!(!e.iter().any(|x| x == "missed deflection" || x == "low energy" || x == "merge"), "{e:?}");
    let u = facts::situation_tags(&fx(UNKNOWNS));
    assert!(u.iter().all(|x| x != "kill" && x != "low energy"), "{u:?}");
    assert_eq!(facts::sides(&fx(UNKNOWNS)), vec!["RAF"], "UNKNOWN is not a side");
    assert_eq!(facts::aircraft(&fx(UNKNOWNS)), vec!["Bf 110"]);
    let d = facts::situation_tags(&fx(REAL_DOGFIGHT));
    for w in ["low energy", "energy", "merge"] {
        assert!(d.iter().any(|x| x == w), "{w} in {d:?}");
    }
    assert!(!d.iter().any(|x| x == "bomber" || x == "intercept" || x == "kill"), "{d:?}");
    for real in [REAL_RAID, REAL_INTERCEPT] {
        let r = facts::situation_tags(&fx(real));
        assert!(r.iter().any(|x| x == "intercept") && r.iter().any(|x| x == "bomber"), "{r:?}");
        assert!(!r.iter().any(|x| x == "escort" || x == "merge" || x == "kill" || x == "low energy"), "{r:?}");
    }
    assert_eq!(facts::aircraft(&fx(REAL_RAID)), vec!["He 111", "Spitfire"]);
    assert_eq!(facts::sides(&fx(REAL_INTERCEPT)), vec!["Luftwaffe", "RAF"]);
}

#[test]
fn culture_parse_and_aircraft_keys() {
    let es = culture::parse(CULTURE);
    assert_eq!(es.len(), 8);
    assert_eq!(es[0].name, "Synthetic Spitfire note");
    assert_eq!(es[0].tags, vec!["low energy", "turn fight", "wing"]);
    assert_eq!(culture::aircraft_keys("Bf 109E-3"), vec!["bf 109"]);
    assert_eq!(culture::aircraft_keys("Spitfire Mk I"), vec!["spitfire"]);
    assert!(culture::contains_word("The RAF flew", "raf") && !culture::contains_word("Rafale", "raf"));
}

fn pick(f: &Value, recent: &[String], max: usize) -> Vec<String> {
    let es = culture::parse(CULTURE);
    culture::select(&es, &facts::sides(f), &facts::aircraft(f), &facts::situation_tags(f), recent, max).iter().map(|e| e.name.clone()).collect()
}

#[test]
fn culture_selection_fits_the_fight_and_skips_the_rest() {
    let b = pick(&fx(BOB), &[], 6);
    assert!(b.contains(&"Synthetic Spitfire note".to_string()), "{b:?}");
    assert!(b.contains(&"Synthetic wingman note".to_string()), "{b:?}");
    assert!(b.contains(&"Synthetic gunnery note".to_string()), "{b:?}");
    assert!(!b.contains(&"Synthetic chess note".to_string()), "{b:?}");
    assert!(b.len() <= 6);
    let e = pick(&fx(ESCORT), &[], 6);
    assert_eq!(e[0], "Synthetic Luftwaffe note", "{e:?}");
    assert!(!e.contains(&"Synthetic gunnery note".to_string()), "{e:?}");
    assert_eq!(pick(&fx(BOB), &[], 2).len(), 2);
    assert!(culture::select(&culture::parse(CULTURE), &[], &[], &[], &[], 6).is_empty());
}

#[test]
fn culture_rotation_avoids_recent_entries() {
    let all = pick(&fx(BOB), &[], 6);
    assert!(all.len() >= 4, "{all:?}");
    let recent: Vec<String> = all[..2].to_vec();
    let next = pick(&fx(BOB), &recent, 3);
    assert_eq!(next.len(), 3);
    assert!(next.iter().all(|n| !recent.contains(n)), "{next:?} vs {recent:?}");
    let recent_all: Vec<String> = all[..all.len() - 1].to_vec();
    assert_eq!(pick(&fx(BOB), &recent_all, 6).len(), 3);
}

#[test]
fn used_list_is_kept_and_capped() {
    let d = temp("used");
    assert!(culture::load_used(&d).is_empty());
    culture::record_used(&d, &["a".into(), "b".into()]).unwrap();
    culture::record_used(&d, &["b".into(), "c".into()]).unwrap();
    assert_eq!(culture::load_used(&d), vec!["a", "b", "c"]);
    let many: Vec<String> = (0..30).map(|i| format!("n{i}")).collect();
    culture::record_used(&d, &many).unwrap();
    let u = culture::load_used(&d);
    assert_eq!(u.len(), 18);
    assert_eq!(u.last().unwrap(), "n29");
}

#[test]
fn prompt_order_and_rules() {
    let p = prompt::build(&fx(BOB), FRAMEWORK, Some(CULTURE), &[], 200_000);
    let pos = |s: &str| p.user.find(s).unwrap_or_else(|| panic!("missing {s}"));
    assert!(pos("## 1. FACTS") < pos("## 2. FRAMEWORK"));
    assert!(pos("## 2. FRAMEWORK") < pos("## 3. REFERENCE"));
    assert!(pos("## 3. REFERENCE") < pos("## 4. CULTURE"));
    assert!(pos("## 4. CULTURE") < pos("## 5. QUESTIONS"));
    assert!(pos("P1 t=402.0-431.0") < pos("Energy is the currency"));
    assert!(pos("Synthetic Spitfire note") > pos("## 4. CULTURE"));
    for k in ["[what_happened]", "[decisive_moment]", "[did_well]", "[practise]", "[closing]", "[cannot_tell]"] {
        assert!(p.user.contains(k), "{k}");
    }
    for w in ["ONLY facts", "guess", "plain international English", "UNKNOWN", "truly fits"] {
        assert!(p.system.contains(w), "{w}");
    }
    assert!(p.culture_used.len() <= 6 && !p.culture_used.is_empty());
    assert!(p.cut.is_empty());
}

#[test]
fn prompt_cuts_to_the_budget_in_order() {
    let big_fw = format!("{FRAMEWORK}\n## 4. Extra\n{}\n## 5. More\n{}", "x ".repeat(3000), "y ".repeat(3000));
    let full = prompt::build(&fx(BOB), &big_fw, Some(CULTURE), &[], 1_000_000);
    assert!(full.cut.is_empty(), "{:?}", full.cut);
    let small = prompt::build(&fx(BOB), FRAMEWORK, Some(CULTURE), &[], 1_000_000);
    let tight = prompt::build(&fx(BOB), FRAMEWORK, Some(CULTURE), &[], small.user.len() - 500);
    assert!(tight.cut.first().map(|s| s.as_str()) == Some("telemetry"), "{:?}", tight.cut);
    assert!(!tight.user.contains("TELEMETRY SUMMARY"));
    let tighter = prompt::build(&fx(BOB), &big_fw, Some(CULTURE), &[], 6_000);
    assert!(tighter.cut.contains(&"framework sections".to_string()), "{:?}", tighter.cut);
    assert!(tighter.user.contains("later framework sections omitted"));
    assert!(tighter.user.contains("P1 t=402.0-431.0"), "phases are never thinned");
}

fn good() -> Value {
    json!({
        "what_happened": "At 402 s (P1) the flights merged head-on. By 551 s Red 2 was shot down.",
        "decisive_moment": {"moment": "P2 at 431 s", "phase_id": "P2", "first_error": "Entered the turn below the opponent.",
            "cause_chain": ["Energy deficit of 150 m", "lost the angles"], "root_cause": "Turning without the energy to win the turn."},
        "did_well": [{"side": "RAF", "points": ["Fired in P3."]}, {"side": "Luftwaffe", "points": ["Used the energy edge."]}],
        "practise": ["Check energy before turning.", "Extend when below.", "Stay with the leader."],
        "closing": {"remark": "A turn too many, as the Synthetic Spitfire note suggests.", "references": ["Synthetic Spitfire note"]},
        "cannot_tell": "What the pilots saw is not recorded."
    })
}

#[test]
fn schema_accepts_good_and_rejects_bad() {
    let s = prompt::schema();
    assert!(iq_llm::json::validate(&good(), &s).is_ok());
    assert!(prompt::extra_validate(&good()).is_ok());
    let mut m = good();
    m.as_object_mut().unwrap().remove("cannot_tell");
    assert!(iq_llm::json::validate(&m, &s).is_err());
    let mut m = good();
    m["practise"] = json!(["one", "two"]);
    assert!(iq_llm::json::validate(&m, &s).is_ok());
    assert!(prompt::extra_validate(&m).unwrap_err().contains("exactly 3"));
    let mut m = good();
    m["closing"]["references"] = json!(["a", "b", "c"]);
    assert!(prompt::extra_validate(&m).unwrap_err().contains("at most 2"));
    let mut m = good();
    m["decisive_moment"]["cause_chain"] = json!("a string");
    assert!(iq_llm::json::validate(&m, &s).is_err());
}

#[test]
fn number_extraction() {
    let n = check::numbers_in("At 4,300 m, 7:11, in P2 by a3, 13.1 deg/s and 4.3 km, Mk1, 1940-09-15.");
    let v: Vec<(f64, &str)> = n.iter().map(|x| (x.value, x.unit.as_str())).collect();
    assert!(v.contains(&(4300.0, "m")), "{v:?}");
    assert!(v.contains(&(431.0, "clock")), "{v:?}");
    assert!(v.contains(&(13.1, "deg/s")), "{v:?}");
    assert!(v.contains(&(4.3, "km")), "{v:?}");
    assert!(v.contains(&(1940.0, "")), "{v:?}");
    assert!(!v.iter().any(|(x, _)| *x == 2.0 || *x == 3.0 && false), "P2 is an identifier: {v:?}");
}

#[test]
fn check_flags_and_strips_unsupported_specifics() {
    let f = fx(BOB);
    let mut a = good();
    a["what_happened"] = json!("At 402 s the flights merged at 4.3 km range 2100 m. The Hurricane fired 913 rounds at 777 m. At 13 deg per second Red 2 turned worse.");
    let c = check::run(&mut a, &f, "", true);
    assert_eq!(c["status"], "stripped", "{c}");
    let w = a["what_happened"].as_str().unwrap();
    assert!(!w.contains("Hurricane") && !w.contains("913"), "{w}");
    assert!(w.contains("13 deg"), "13.1 rounds to 13: {w}");
    let what: Vec<String> = c["unsupported"].as_array().unwrap().iter().map(|u| u["what"].as_str().unwrap().to_string()).collect();
    assert!(what.iter().any(|x| x.contains("aircraft hurricane")), "{what:?}");
    assert!(what.iter().any(|x| x.starts_with("number 913")), "{what:?}");
    assert!(what.iter().any(|x| x.starts_with("number 777")), "{what:?}");
    let mut ok = good();
    ok["what_happened"] = json!("About 4.3 km up, 2100 m apart. Red 2 was 150 m lower, in a 29 s merge that began at 6:42.");
    let c = check::run(&mut ok, &f, "", true);
    assert_eq!(c["status"], "ok", "{c}");
}

#[test]
fn check_understands_units_ids_and_types() {
    let k = check::known(&fx(REAL_DOGFIGHT));
    let ok = |s: &str| {
        let b = check::unsupported_in(s, &k, "");
        assert!(b.is_empty(), "{s}: {b:?}");
    };
    let bad = |s: &str, what: &str| {
        let b = check::unsupported_in(s, &k, "");
        assert!(b.iter().any(|x| x.contains(what)), "{s}: {b:?}");
    };
    ok("The pair closed to 143 m at 4 s (P1).");
    ok("At 0:04 they were 0.14 km apart.");
    ok("1300 (Bf 109) was 26 m/s faster at the start, 161 m/s against 135 m/s.");
    ok("That is about 580 km/h for the 109.");
    ok("The Spitfire entered the merge 496 m of energy height below the Bf-109.");
    ok("By 122 s the Spitfire was 146 m ahead.");
    ok("The headings differed by 124 degrees, and by 61° in P4.");
    ok("16ff pulled 7.4 g; its altitude ranged over 1985 m.");
    ok("The engagement lasted about 3 minutes.");
    ok("The Bf 109s had 4986 m of energy height at the start.");
    ok("There were 0 shots and 0 outcomes in the 190 s window.");
    bad("The closest approach was 143 s.", "number 143 s");
    bad("The closest approach was 2737 m.", "number 2737 m");
    bad("They were 1300 m apart.", "number 1300 m");
    bad("The Spitfire turned at 143 deg/s.", "number 143 deg/s");
    bad("1300 (Spitfire) turned hard.", "aircraft spitfire for 1300");
    bad("A Hurricane joined.", "aircraft hurricane");
    bad("A Me 110 joined.", "aircraft me 110");
    ok("1300 (Messerschmitt) and 16ff (Spitfire) merged.");
    assert!(check::numbers_in("13 deg per second, 5 metres per second, 580 km/h").iter().map(|n| n.unit.as_str()).eq(["deg/s", "metres/s", "km/h"]));
}

#[test]
fn check_keep_mode_flags_without_removing_and_culture_years_only_in_closing() {
    let f = fx(BOB);
    let mut a = good();
    a["what_happened"] = json!("Red 2 turned for 999 s.");
    a["closing"]["remark"] = json!("A lesson from 1941 about pairs.");
    let c = check::run(&mut a, &f, "year 1941 in the entry", false);
    assert_eq!(c["status"], "flagged");
    assert!(a["what_happened"].as_str().unwrap().contains("999"));
    let fields: Vec<&str> = c["unsupported"].as_array().unwrap().iter().map(|u| u["field"].as_str().unwrap()).collect();
    assert_eq!(fields, vec!["what_happened"], "closing may use the culture entry's year");
    let mut b = good();
    b["cannot_tell"] = json!("Back in 1941 this was known.");
    assert_eq!(check::run(&mut b, &f, "year 1941 in the entry", true)["status"], "stripped");
}

#[test]
fn cache_key_and_paths() {
    let f = fx(BOB);
    let k = cache::key(&f, "fw", "cu", "v1", "m");
    assert_eq!(k.len(), 16);
    assert_eq!(k, cache::key(&f, "fw", "cu", "v1", "m"));
    for other in [
        cache::key(&fx(ESCORT), "fw", "cu", "v1", "m"),
        cache::key(&f, "fw2", "cu", "v1", "m"),
        cache::key(&f, "fw", "cu2", "v1", "m"),
        cache::key(&f, "fw", "cu", "v2", "m"),
        cache::key(&f, "fw", "cu", "v1", "m2"),
    ] {
        assert_ne!(k, other);
    }
    assert_ne!(cache::key(&f, "ab", "c", "v", "m"), cache::key(&f, "a", "bc", "v", "m"));
    let base = cache::base_for_facts(&PathBuf::from("/x/y/flight_0412.facts.json"));
    assert_eq!(base, PathBuf::from("/x/y/flight_0412"));
    assert_eq!(cache::path(&base, "abc"), PathBuf::from("/x/y/flight_0412.analysis.abc.json"));
}

struct Fake {
    replies: RefCell<VecDeque<Result<Value, LlmError>>>,
    prompts: RefCell<Vec<String>>,
    model: RefCell<String>,
}
struct Handle(Rc<Fake>);
impl Llm for Handle {
    fn ask(&self, _system: &str, prompt: &str, _schema: &Value) -> Result<Value, LlmError> {
        self.0.prompts.borrow_mut().push(prompt.to_string());
        self.0.replies.borrow_mut().pop_front().expect("unexpected extra model call")
    }
    fn writer(&self) -> String {
        "fake model".into()
    }
    fn model_id(&self) -> String {
        self.0.model.borrow().clone()
    }
    fn plain_error(&self, e: &LlmError) -> String {
        match e {
            LlmError::NoKey => "Online analysis needs an API key; none is set on this PC.".into(),
            _ => "The fake model failed.".into(),
        }
    }
    fn prompt_budget(&self) -> usize {
        500_000
    }
}

fn fake(replies: Vec<Result<Value, LlmError>>) -> (Rc<Fake>, Box<dyn Llm>) {
    let f = Rc::new(Fake { replies: RefCell::new(replies.into()), prompts: RefCell::new(vec![]), model: RefCell::new("m1".into()) });
    (f.clone(), Box::new(Handle(f)))
}

fn opts(dir: &PathBuf, llm: Box<dyn Llm>) -> Options {
    Options { data_dir: Some(data_dir()), cache_base: Some(dir.join("flight_0412")), llm: Some(llm), ..Default::default() }
}

#[test]
fn end_to_end_cache_force_and_model_change() {
    let d = temp("e2e");
    let mut bad_but_valid = good();
    bad_but_valid["what_happened"] = json!("At 402 s the flights merged. A Hurricane arrived with 913 rounds.");
    let (f, llm) = fake(vec![Ok(bad_but_valid), Ok(good()), Ok(good())]);
    let o = opts(&d, llm);
    let a = analyze(BOB, &o).unwrap();
    assert!(!a.cached);
    assert_eq!(f.prompts.borrow().len(), 1);
    let p = f.prompts.borrow()[0].clone();
    assert!(p.find("## 1. FACTS").unwrap() < p.find("## 2. FRAMEWORK").unwrap());
    assert!(p.contains("Energy is the currency") && p.contains("Synthetic Spitfire note"));
    assert_eq!(a.check()["status"], "stripped");
    assert!(!a.analysis()["what_happened"].as_str().unwrap().contains("Hurricane"));
    assert_eq!(a.doc["written_by"], "fake model");
    let path = a.cache_path.clone().unwrap();
    assert!(path.file_name().unwrap().to_string_lossy().starts_with("flight_0412.analysis."), "{path:?}");
    assert!(path.exists());
    assert!(a.text().contains("written by: fake model") && a.text().contains("Check: 1 statement"));
    assert!(!culture::load_used(&d).is_empty());
    let b = analyze(BOB, &o).unwrap();
    assert!(b.cached);
    assert_eq!(f.prompts.borrow().len(), 1);
    assert_eq!(b.analysis(), a.analysis());
    let o2 = Options { force: true, data_dir: o.data_dir.clone(), cache_base: o.cache_base.clone(), llm: Some(Box::new(Handle(f.clone()))), ..Default::default() };
    assert!(!analyze(BOB, &o2).unwrap().cached);
    assert_eq!(f.prompts.borrow().len(), 2);
    *f.model.borrow_mut() = "m2".into();
    f.replies.borrow_mut().push_back(Ok(good()));
    let o3 = Options { data_dir: o.data_dir.clone(), cache_base: o.cache_base.clone(), llm: Some(Box::new(Handle(f.clone()))), ..Default::default() };
    let c = analyze(BOB, &o3).unwrap();
    assert!(!c.cached);
    assert_ne!(c.cache_path, a.cache_path);
    let p2 = f.prompts.borrow()[1].clone();
    let used_in_first = a.doc["culture_used"].as_array().unwrap().len();
    assert!(used_in_first >= 3 && p2.contains("## 4. CULTURE"));
}

#[test]
fn end_to_end_retries_once_on_bad_form() {
    let d = temp("retry");
    let mut two = good();
    two["practise"] = json!(["only", "two"]);
    let (f, llm) = fake(vec![Ok(two.clone()), Ok(good())]);
    let a = analyze(ESCORT, &opts(&d, llm)).unwrap();
    assert_eq!(a.doc["attempts"], 2);
    assert!(f.prompts.borrow()[1].contains("rejected: practise must contain exactly 3 items"));
    let d = temp("retry2");
    let inv = LlmError::Invalid { attempts: 1, reason: "the reply contained no parsable JSON".into(), last_reply: String::new() };
    let (f, llm) = fake(vec![Err(inv), Ok(good())]);
    assert_eq!(analyze(UNKNOWNS, &opts(&d, llm)).unwrap().doc["attempts"], 2);
    assert!(f.prompts.borrow()[1].contains("no parsable JSON"));
    let d = temp("retry3");
    let (_f, llm) = fake(vec![Ok(two.clone()), Ok(two)]);
    let e = analyze(BOB, &opts(&d, llm)).unwrap_err();
    assert!(e.message.contains("no usable answer") && e.to_string().contains("Global settings, AI analysis"), "{e}");
    assert!(std::fs::read_dir(&d).unwrap().count() == 0);
}

#[test]
fn end_to_end_errors_are_plain_with_the_settings_hint() {
    let d = temp("err");
    let (_f, llm) = fake(vec![Err(LlmError::NoKey)]);
    let e = analyze(BOB, &opts(&d, llm)).unwrap_err();
    assert_eq!(e.message, "Online analysis needs an API key; none is set on this PC.");
    assert!(e.hint.as_deref().unwrap().contains("week menu, Global settings, AI analysis"), "{e}");
    let (_f, llm) = fake(vec![Err(LlmError::Unreachable("127.0.0.1:1 refused".into()))]);
    let e = analyze(BOB, &opts(&d, llm)).unwrap_err();
    assert!(!e.to_string().contains("127.0.0.1"), "{e}");
    let (f, llm) = fake(vec![]);
    assert!(analyze("not json", &opts(&d, llm)).is_err());
    let (_, llm) = fake(vec![]);
    assert!(analyze("{\"a\":1}", &opts(&d, llm)).is_err());
    assert_eq!(f.prompts.borrow().len(), 0);
    let empty = temp("nofw");
    let (f, llm) = fake(vec![]);
    let o = Options { data_dir: Some(empty), llm: Some(llm), ..Default::default() };
    let e = analyze(BOB, &o).unwrap_err();
    assert!(e.message.contains("framework file is missing"), "{e}");
    assert_eq!(f.prompts.borrow().len(), 0);
}

#[test]
fn all_three_fixtures_run_end_to_end_and_unknowns_reach_the_model() {
    let d = temp("three");
    for (n, facts_text) in [("a", BOB), ("b", ESCORT), ("c", UNKNOWNS)] {
        let (f, llm) = fake(vec![Ok(good())]);
        let o = Options { data_dir: Some(data_dir()), cache_base: Some(d.join(n)), llm: Some(llm), ..Default::default() };
        let a = analyze(facts_text, &o).unwrap();
        assert!(a.cache_path.is_some());
        let p = f.prompts.borrow()[0].clone();
        if n == "c" {
            assert!(p.contains("aircraft UNKNOWN") && p.contains("none recorded (UNKNOWN whether any aircraft was damaged or lost)"));
        }
    }
}

fn assert_has(t: &str, wanted: &[&str]) {
    for s in wanted {
        assert!(t.contains(s), "missing {s:?} in\n{t}");
    }
}

fn answer(what: &str, moment: &str, first_error: &str, chain: &[&str], did_well: Value, cannot: &str) -> Value {
    json!({
        "what_happened": what,
        "decisive_moment": {"moment": moment, "phase_id": "P1", "first_error": first_error, "cause_chain": chain,
            "root_cause": "Not reading the energy state and the threat before committing."},
        "did_well": did_well,
        "practise": ["When I am below the opponent at the merge, I extend before I turn.", "When a bomber gunner is firing, I change my line.",
            "When I lose sight of the opponent, I say so and climb."],
        "closing": {"remark": "A plain closing: the facts above tell the story.", "references": []},
        "cannot_tell": cannot
    })
}

fn check_good_and_invented(f: &Value, good: &Value, invented_from: &str, invented_to: &str, what: &str) {
    let mut a = good.clone();
    let c = check::run(&mut a, f, "", true);
    assert_eq!(c["status"], "ok", "{c:#}");
    assert!(c["numbers_checked"].as_u64().unwrap() >= 15, "{c}");
    assert_eq!(&a, good, "nothing removed");
    let w = good["what_happened"].as_str().unwrap().to_string();
    assert!(w.contains(invented_from));
    let mut b = good.clone();
    b["what_happened"] = json!(w.replace(invented_from, invented_to));
    let c = check::run(&mut b, f, "", false);
    assert_eq!(c["status"], "flagged", "{c:#}");
    let u = c["unsupported"].as_array().unwrap();
    assert_eq!(u.len(), 1, "only the invented number: {c:#}");
    assert_eq!(u[0]["what"], what, "{c:#}");
    assert_eq!(u[0]["field"], "what_happened");
    let mut s = good.clone();
    s["what_happened"] = json!(w.replace(invented_from, invented_to));
    assert_eq!(check::run(&mut s, f, "", true)["status"], "stripped");
    assert!(!s["what_happened"].as_str().unwrap().contains(invented_to), "the sentence is removed");
}

#[test]
fn real_dogfight_renders_the_closest_approach_and_checks() {
    let f = fx(REAL_DOGFIGHT);
    let t = facts::render(&f).text(true);
    assert_has(&t, &[
        "Recording: file=flight-20261202-113716.acmi, game=bob, date=1940-07-10, duration_s=190.0, player_id=16ff",
        "Window analysed: from_s=0.0, to_s=190.0 (190 s)",
        "Player: 16ff (Spitfire, player); (derived) bursts fired 0, hits scored 0, hits taken 0",
        "COMBATANTS (2: 1 Luftwaffe, 1 RAF)",
        "1300: call Bf-109, side Luftwaffe, aircraft Bf 109 (fighter), flight UNKNOWN, role UNKNOWN, first_s=0.0, last_s=189.9, removed_at_s=UNKNOWN, fuel_pct_end=UNKNOWN",
        "FORMATIONS (0)\n  none detected",
        "E1 t=0.0-189.0 s (189 s) between: [1300 (Bf 109), 16ff (Spitfire, player)]",
        "start state 16ff (Spitfire, player): alt_m=3658, tas_ms=135, energy_m=4592, ata_to_nearest_opponent_deg=21",
        "advantage at start: altitude even, speed Luftwaffe, energy Luftwaffe, position even",
        "events (4): t=0.0 s merge P1; t=0.0 s energy_fight P2; t=62.0 s energy_fight P3; t=81.0 s merge P4",
        "PHASES (4: 2 merge, 2 energy_fight)",
        "P1 t=0.0-4.0 s (4 s) merge between: [1300 (Bf 109), 16ff (Spitfire, player)], confidence low, range_m_start=985, closure_ms=UNKNOWN, range_min_m=143, t_closest_s=4.0, geometry=crossing",
        "[LOW CONFIDENCE: do not over-interpret this phase]",
        "(derived) energy height at the merge: 1300 (Bf 109) is ahead of 16ff (Spitfire, player) by 496 m",
        "(derived) energy height at phase end: 16ff (Spitfire, player) is ahead of 1300 (Bf 109) by 145 m",
        "delta_m_end_first_minus_second=-146, evolution=lost",
        "P4 t=81.0-82.0 s (1 s) merge between: [1300 (Bf 109), 16ff (Spitfire, player)], confidence high, range_m_start=1614, closure_ms=16, range_min_m=1481",
        "SHOTS (0 bursts)\n  none recorded",
        "OUTCOMES (0; the recording has no kill event)\n  none recorded (UNKNOWN whether any aircraft was damaged or lost)",
        "F4 no gunfire recorded in the window",
        "  - kill confirmation (the recording has no kill event)",
        "16ff (Spitfire, player): max_g=7.4, min_ias_ms=71, alt_m=[2247, 4232], energy_loss_m=884",
    ]);
    let good = answer(
        "At 0:00 the Spitfire 16ff and the Bf 109 1300 were already inside merge range (P1, low confidence) and closed to 143 m at 4 s. \
The Spitfire entered that merge 496 m of energy height below the 109; the gap shrank to 243 m by 44 s (P2). \
In P3, from 62 s to 122 s, the Spitfire turned the deficit into a lead of 146 m. \
The second merge (P4) at 81 s passed at 1481 m with 61 degrees of heading difference. \
The 109 began 26 m/s faster, 161 m/s or about 580 km/h. No gunfire was recorded in the 190 s window: 0 shots and 0 outcomes.",
        "P1 at 4 s, 143 m apart, with the Spitfire 496 m below in energy.",
        "Entering the merge at 4 s with 496 m less energy height than the Bf 109.",
        &["496 m energy deficit at the first merge (P1)", "the 109 kept a 243 m lead to 44 s (P2)"],
        json!([{"side": "RAF", "points": ["Rebuilt energy in P3 to lead by 146 m at 122 s."]},
               {"side": "Luftwaffe", "points": ["Started with 4986 m of energy height against 4592 m."]}]),
        "Fuel, ammunition, damage and what each pilot saw are not recorded.",
    );
    check_good_and_invented(&f, &good, "closed to 143 m", "closed to 97 m", "number 97 m");
}

#[test]
fn real_raid_renders_the_event_counts_and_checks() {
    let f = fx(REAL_RAID);
    let t = facts::render(&f).text(true);
    assert_has(&t, &[
        "Player: 1300 (Spitfire, player); (derived) bursts fired 3, hits scored 130, hits taken 26",
        "COMBATANTS (42: 12 RAF, 30 Luftwaffe)",
        "FORMATIONS (2)",
        "F2 large_formation of 30 Luftwaffe He 111 (bomber) t=0.0-131.0 s (131 s), lead 1462 (He 111)",
        "ENGAGEMENTS (0)\n  none detected (no opposed fighters came inside merge range)",
        "PHASES (11: 11 intercept)",
        "P5 t=13.0-115.0 s (102 s) intercept between: [1300 (Spitfire, player), 147d (He 111)], confidence high, attacker=1300 (Spitfire, player), \
attacker_side=RAF, target_unit=F2 (large_formation of 30 He 111, Luftwaffe), target_size=30, closest_member=147d (He 111), approach_sector=beam_left, \
bearing_from_unit_nose_deg=98, altitude_vs_unit=level, altitude_diff_m=-143, closest_m=16, t_closest_s=52.0, hits_on_unit=130, unit_members_hit=4, \
escorts_at_start=[], escort_within_60s_before=false",
        "SHOTS (92 bursts: 43 hit, 49 no_hit_recorded; (derived) rounds recorded 1755, rounds UNKNOWN in 0 bursts, hits 193)",
        "S1 t=50.68-52.6 s (1.9 s) 1300 (Spitfire, player) -> 147d (He 111), target_source=hit_event, rounds_fired=17, hits=30, \
hits_by_target={1476 (He 111): 6, 147d (He 111): 24}, range_m=60",
        "OUTCOMES (46: 46 damage; the recording has no kill event)",
        "O46 t=107.24 s damage of 130a (Spitfire) by 1464 (He 111), detail=hits 1",
        "F12 130b attacked F2 at 38 s with no Luftwaffe fighter within 3000 m",
        "TELEMETRY SUMMARY (42 aircraft)",
    ]);
    assert_eq!(t.matches("\n  S").count(), 92);
    assert_eq!(t.matches("\n  O").count(), 46);
    let good = answer(
        "The raid was 30 He 111 bombers in one large formation (F2) against 12 RAF Spitfires. \
The detector found 11 intercepts, all from the beam or astern with no escort near, 92 bursts of fire (43 with hits, 49 with no hit recorded), \
1755 rounds recorded and 46 damage outcomes. The player in 1300 (Spitfire) fired 3 bursts for 130 hits and took 26 hits. \
The closest pass was 16 m from 147d at 52 s (P5), and the player's first burst opened at 60 m at 50.68 s.",
        "P5 at 52 s: the player passed 16 m from 147d.",
        "No clear error: the facts show the attack pressed to 16 m.",
        &["130 hits on the unit in P5", "26 hits taken from the gunners"],
        json!([{"side": "RAF", "points": ["11 attacks without escort interference."]},
               {"side": "Luftwaffe", "points": ["The gunners hit the player 26 times."]}]),
        "Kill confirmation, fuel and ammunition are not recorded.",
    );
    check_good_and_invented(&f, &good, "1755 rounds", "1813 rounds", "number 1813 rounds");
}

#[test]
fn real_intercept_renders_the_range_and_runs_end_to_end() {
    let f = fx(REAL_INTERCEPT);
    let t = facts::render(&f).text(true);
    assert_has(&t, &[
        "Recording: file=flight-20261205-205633.acmi, game=bob, date=1940-07-10, duration_s=506.1, player_id=1324",
        "Player: 1324 (Hurricane, player); (derived) bursts fired 2, hits scored 324, hits taken 1",
        "COMBATANTS (14: 12 RAF, 2 Luftwaffe)",
        "F1 formation of 11 RAF Hurricane (fighter) t=0.0-506.0 s (506 s), lead 1325 (Hurricane)",
        "F2 pair of 2 Luftwaffe Do 17 (bomber) t=1.0-316.0 s (315 s), lead 13ac (Do 17), members [13ac, 13ad], spacing_m_median=48, heading_deg=119",
        "PHASES (1: 1 intercept)",
        "P3 t=235.0-357.0 s (122 s) intercept between: [1324 (Hurricane, player), 13ac (Do 17)], confidence high, attacker=1324 (Hurricane, player), \
attacker_side=RAF, target_unit=F2 (pair of 2 Do 17, Luftwaffe), target_size=2, closest_member=13ac (Do 17), approach_sector=astern, \
bearing_from_unit_nose_deg=-179, altitude_vs_unit=below, altitude_diff_m=-793, closest_m=85, t_closest_s=319.0, hits_on_unit=324, unit_members_hit=1, \
escorts_at_start=[], escort_within_60s_before=false",
        "SHOTS (10 bursts: 6 no_hit_recorded, 4 hit; (derived) rounds recorded 321, rounds UNKNOWN in 2 bursts, hits 327)",
        "S1 t=168.12-168.24 s (0.1 s) 1324 (Hurricane, player) -> UNKNOWN, target_source=UNKNOWN, rounds_fired=2, hits=0, hits_by_target={}, \
range_m=UNKNOWN, ata_deg=UNKNOWN, angle_off_deg=UNKNOWN, deflection_deg=UNKNOWN, result=no_hit_recorded",
        "S6 t=302.24-317.0 s (14.8 s) 1324 (Hurricane, player) -> 13ad (Do 17), target_source=hit_event, rounds_fired=121, hits=324, \
hits_by_target={13ad (Do 17): 324}, range_m=372, ata_deg=0.9, angle_off_deg=7.4, deflection_deg=0.8, result=hit",
        "S9 t=361.48-361.48 s (0 s) 120c -> 1202, target_source=hit_event, rounds_fired=UNKNOWN, hits=1",
        "O2 t=319.64 s damage of 13ad (Do 17) by 1324 (Hurricane, player), detail=hits 324",
        "F3 shot by 1324 at 168.1 s: no target can be named (no hit, nothing on the gun line)",
        "1324 (Hurricane, player): max_g=4.4, min_ias_ms=25, alt_m=[13, 5149], energy_loss_m=5806",
    ]);
    let good = answer(
        "The player's Hurricane 1324 attacked the Do 17 pair F2 from astern, 793 m below it, at 235 s (P3), with no Luftwaffe fighter near. \
It closed to 85 m of 13ac at 319 s. Its long burst from 302.24 s opened at 372 m and scored 324 hits on 13ad; the 121 rounds recorded are a sample. \
The bombers' gunners fired from 583 m down to 169 m and hit the Hurricane once, at 311.64 s. \
Ten bursts were recorded, 4 of them with hits; an earlier burst at 168.1 s had no target.",
        "P3 at 319 s, 85 m from 13ac.",
        "Holding a steady line astern of the bombers while their gunners fired from 583 m.",
        &["astern of F2 at 235 s", "a steady line in the gunners' cone", "1 hit taken at 311.64 s"],
        json!([{"side": "RAF", "points": ["324 hits on 13ad from 372 m."]},
               {"side": "Luftwaffe", "points": ["The gunners opened at 583 m and kept firing."]}]),
        "Whether 13ad went down is not recorded (no kill event).",
    );
    check_good_and_invented(&f, &good, "opened at 372 m", "opened at 437 m", "number 437 m");
    let d = temp("real_intercept");
    let (fk, llm) = fake(vec![Ok(good.clone())]);
    let o = Options { data_dir: Some(data_dir()), cache_base: Some(d.join("flight-20261205-205633")), llm: Some(llm), ..Default::default() };
    let a = analyze(REAL_INTERCEPT, &o).unwrap();
    assert_eq!(a.check()["status"], "ok", "{}", a.check());
    assert_eq!(a.analysis(), &good);
    assert_eq!(a.doc["recording"]["file"], "flight-20261205-205633.acmi");
    assert!(a.text().contains("Check: every number, time and aircraft named above appears in the recording's facts."));
    let p = fk.prompts.borrow()[0].clone();
    assert!(p.contains("closest_m=85") && p.contains("range_m=372") && p.contains("TELEMETRY SUMMARY"), "{p}");
    assert!(p.find("## 1. FACTS").unwrap() < p.find("## 2. FRAMEWORK").unwrap());
}

fn flight_books() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/books/flight")
}

#[test]
fn data_folder_is_the_flight_topic_of_iq_books() {
    use replay_analyst::data_dir_with;
    let none = |_: &str| None;
    let books = |k: &str| (k == "SGW_BOOKS_DIR").then(|| "/x/books".to_string());
    assert_eq!(data_dir_with(&books, None), PathBuf::from("/x/books/flight"));
    let exe = temp("exe");
    assert_eq!(data_dir_with(&none, Some(&exe)), exe.join("data/books/flight"), "nothing there: the first candidate");
    std::fs::create_dir_all(exe.join("../share/sgw/books/flight")).unwrap();
    std::fs::write(exe.join("../share/sgw/books/flight/framework.md"), "# F\n").unwrap();
    assert_eq!(data_dir_with(&none, Some(&exe)), exe.join("../share/sgw/books/flight"));
    std::fs::create_dir_all(exe.join("data/books/flight")).unwrap();
    std::fs::write(exe.join("data/books/flight/framework.md"), "# F\n").unwrap();
    assert_eq!(data_dir_with(&none, Some(&exe)), exe.join("data/books/flight"));
    let _ = std::fs::remove_dir_all(exe.join("../share/sgw/books/flight"));
    let b = replay_analyst::read_data(&flight_books()).unwrap();
    assert_eq!(b.topic, "flight");
    assert!(iq_books::reference::parse(&b.reference).len() >= 15);
    assert!(culture::parse(&b.culture).len() >= 60);
}

#[test]
fn replay_analyst_data_wins_over_the_books_folder() {
    use replay_analyst::data_dir_with;
    let both = |k: &str| match k {
        "REPLAY_ANALYST_DATA" => Some("/y/air".to_string()),
        "SGW_BOOKS_DIR" => Some("/x/books".to_string()),
        _ => None,
    };
    let exe = temp("exe_override");
    std::fs::create_dir_all(exe.join("data/books/flight")).unwrap();
    std::fs::write(exe.join("data/books/flight/framework.md"), "# F\n").unwrap();
    assert_eq!(data_dir_with(&both, Some(&exe)), PathBuf::from("/y/air"));
    let empty = |k: &str| (k == "REPLAY_ANALYST_DATA").then(String::new);
    assert_eq!(data_dir_with(&empty, Some(&exe)), exe.join("data/books/flight"), "an empty override is no override");
}

fn run_bin(env: &[(&str, &Path)]) -> String {
    let home = temp("bin_home");
    let facts = home.join("x.facts.json");
    std::fs::write(&facts, BOB).unwrap();
    let mut c = std::process::Command::new(env!("CARGO_BIN_EXE_replay-analyst"));
    c.arg(&facts).arg("--no-cache");
    for k in ["ANTHROPIC_API_KEY", "REPLAY_ANALYST_DATA", "SGW_BOOKS_DIR", "SGW_LLM"] {
        c.env_remove(k);
    }
    c.env("SGW_OFF", "1").env("HOME", &home).env("XDG_CONFIG_HOME", home.join("config")).env("XDG_CACHE_HOME", home.join("cache"));
    for (k, v) in env {
        c.env(k, v);
    }
    let o = c.output().unwrap();
    assert_eq!(o.status.code(), Some(1));
    String::from_utf8_lossy(&o.stdout).into_owned()
}

#[test]
fn missing_books_give_the_plain_error_naming_the_new_location() {
    let empty = temp("nobooks");
    let (f, llm) = fake(vec![]);
    let e = analyze(BOB, &Options { data_dir: Some(empty.clone()), llm: Some(llm), ..Default::default() }).unwrap_err();
    assert_eq!(e.message, "The air-combat analysis framework file is missing, so no analysis can be written.");
    let h = e.hint.unwrap();
    for w in [empty.join("framework.md").display().to_string().as_str(), "data/books/flight", "SGW_BOOKS_DIR", "REPLAY_ANALYST_DATA"] {
        assert!(h.contains(w), "{w} in {h}");
    }
    assert_eq!(f.prompts.borrow().len(), 0);
    let out = run_bin(&[]);
    assert!(out.contains("ERROR The air-combat analysis framework file is missing") && out.contains("data/books/flight/framework.md"), "{out}");
    let books = temp("bin_books");
    let out = run_bin(&[("SGW_BOOKS_DIR", &books)]);
    assert!(out.contains(&books.join("flight/framework.md").display().to_string()), "{out}");
    let over = temp("bin_over");
    let out = run_bin(&[("SGW_BOOKS_DIR", &books), ("REPLAY_ANALYST_DATA", &over)]);
    assert!(out.contains(&over.join("framework.md").display().to_string()), "{out}");
}

#[test]
fn reference_sections_fit_the_fight_within_the_cap() {
    let b = replay_analyst::read_data(&flight_books()).unwrap();
    let cap = iq_books::chars_for_tokens(prompt::REFERENCE_CAP_TOKENS);
    let all = iq_books::reference::parse(&b.reference);
    for (name, facts_text, want) in [
        ("raid", REAL_RAID, &["Bomber interception", "Gunnery"][..]),
        ("dogfight", REAL_DOGFIGHT, &["Energy", "Basic manoeuvres"][..]),
        ("intercept", REAL_INTERCEPT, &["Bomber interception"][..]),
        ("bob", BOB, &["Energy", "Turning", "Gunnery"][..]),
    ] {
        let f = fx(facts_text);
        let p = prompt::build_with_reference(&f, &b.framework, &b.reference, Some(&b.culture), &[], 200_000, cap);
        eprintln!("{name}: keys {:?} -> sections {:?}, culture {:?}", prompt::reference_keys(&f), p.sections, p.culture_used);
        assert!(p.cut.is_empty(), "{name}: {:?}", p.cut);
        for w in want {
            assert!(p.sections.iter().any(|s| s.contains(w)), "{name}: {w} in {:?}", p.sections);
        }
        let used: usize = p.sections.iter().map(|h| all.iter().find(|s| &s.heading == h).unwrap().text.len() + 2).sum();
        assert!(used <= cap, "{name}: {used} > {cap}");
        let (r0, r1) = (p.user.find("## 3. REFERENCE").unwrap(), p.user.find("## 4. CULTURE").unwrap());
        for h in &p.sections {
            let at = p.user.find(&format!("## {h}\n")).unwrap_or_else(|| panic!("{name}: {h} not in the prompt"));
            assert!(r0 < at && at < r1, "{name}: {h} outside the REFERENCE part");
        }
        let book = p.user[p.user.find("## 2. FRAMEWORK").unwrap()..p.user.find("## 5. QUESTIONS").unwrap()].len();
        assert!(book <= iq_books::background_share(200_000), "{name}: {book}");
    }
    let f = fx(REAL_RAID);
    let small = prompt::build_with_reference(&f, &b.framework, &b.reference, Some(&b.culture), &[], 200_000, 2_000);
    assert_eq!(small.sections, ["11. Bomber interception"]);
    let full = prompt::build_with_reference(&f, &b.framework, &b.reference, Some(&b.culture), &[], 200_000, cap);
    let fb = fx(BOB);
    let bob_full = prompt::build_with_reference(&fb, &b.framework, &b.reference, Some(&b.culture), &[], 200_000, cap);
    let book = |u: &str| u[u.find("## 2. FRAMEWORK").unwrap()..u.find("## 5. QUESTIONS").unwrap()].len();
    let budget = (book(&bob_full.user) - 3_000) * 100 / 45;
    let tight = prompt::build_with_reference(&fb, &b.framework, &b.reference, Some(&b.culture), &[], budget, cap);
    assert!(book(&tight.user) <= iq_books::background_share(budget));
    assert!(tight.cut.iter().any(|c| c == "reference sections"), "{:?}", tight.cut);
    assert!(!tight.cut.iter().any(|c| c == "framework sections" || c == "culture"), "reference goes first: {:?}", tight.cut);
    assert!(tight.sections.len() < bob_full.sections.len() && !tight.sections.is_empty(), "{:?}", tight.sections);
    let d = temp("refs");
    let (fk, llm) = fake(vec![Ok(good())]);
    let o = Options { data_dir: Some(flight_books()), cache_base: Some(d.join("raid")), llm: Some(llm), ..Default::default() };
    let a = analyze(REAL_RAID, &o).unwrap();
    let secs: Vec<String> = a.doc["reference_sections"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect();
    assert_eq!(secs, full.sections);
    assert!(fk.prompts.borrow()[0].contains("## 11. Bomber interception"));
}
