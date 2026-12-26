// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_books::{cache, culture, reference, Book, Situation};
use std::path::{Path, PathBuf};

fn books_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/books")
}
fn temp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("iq_books_test_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn the_data_folder_holds_only_the_three_files_per_topic() {
    for t in ["chess", "poker", "go", "flight", "racing"] {
        let mut names: Vec<String> =
            std::fs::read_dir(books_root().join(t)).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        names.sort();
        assert_eq!(names, ["culture.md", "framework.md", "reference.md"], "{t}");
        let b = Book::load(t, &books_root().join(t)).unwrap();
        assert!(b.framework.split_whitespace().count() > 2000, "{t}");
        assert!(reference::parse(&b.reference).len() >= if t == "racing" { 14 } else { 15 }, "{t}");
        assert!(culture::parse(&b.culture).len() >= 60, "{t}: {}", culture::parse(&b.culture).len());
        assert!(culture::rules_of_use(&b.culture).contains("At most two"), "{t}");
    }
}

#[test]
fn data_dir_env_then_beside_the_binary() {
    let env_set = |k: &str| (k == "SGW_BOOKS_DIR").then(|| "/x/books".to_string());
    assert_eq!(iq_books::data_dir_with("go", &env_set, None), Path::new("/x/books/go"));
    let exe = temp("exe");
    std::fs::create_dir_all(exe.join("data/books/poker")).unwrap();
    std::fs::write(exe.join("data/books/poker/framework.md"), "# F\n").unwrap();
    assert_eq!(iq_books::data_dir_with("poker", &|_| None, Some(&exe)), exe.join("data/books/poker"));
    let d = iq_books::data_dir_with("chess", &|_| None, Some(&exe));
    assert!(Book::load("chess", &d).is_none());
    assert!(Book::load("chess", Path::new("/nonexistent/books/chess")).is_none());
}

#[test]
fn culture_parser_reads_all_tag_and_entry_forms() {
    let md = "## 0. Rules of use (read first)\n1. Tie it to the facts.\n2. At most two.\n\n## 3. People\n\
1. **Alpha** -- a master. `tags: endgame technique, patience`. Tie: x.\n\
2. **Beta** — a gambler. Tags: discipline, long run. Tie: y.\n\
3. **Gamma**, a teacher. tags: ko, omen. Tie: z.\n\
4. **Delta** -- no tags here.\n\
**L1 Epsilon** - a flight leader. Tags: economy of force, reserves. Level: any.\n";
    let es = culture::parse(md);
    let got: Vec<(&str, Vec<&str>)> = es.iter().map(|e| (e.name.as_str(), e.tags.iter().map(String::as_str).collect())).collect();
    assert_eq!(got, vec![("Alpha", vec!["endgame technique", "patience"]), ("Beta", vec!["discipline", "long run"]), ("Gamma", vec!["ko", "omen"]), ("L1 Epsilon", vec!["economy of force", "reserves"])]);
    assert_eq!(culture::rules_of_use(md), "1. Tie it to the facts.\n2. At most two.");
}

fn book(name: &str, culture_md: &str) -> Book {
    let d = temp(name);
    std::fs::write(d.join("framework.md"), "# Frame\n\n## 1. First\nRoot causes first.\n\n## 2. Second\nThen symptoms.\n").unwrap();
    std::fs::write(d.join("reference.md"), "# Ref\n\n## A. Engine numbers\nA pawn is 100.\n\n## B. Tactics\nCheck captures.\n### B1. Forks\nTwo targets.\n\n## C. Endgames\nKing active.\n").unwrap();
    std::fs::write(d.join("culture.md"), culture_md).unwrap();
    Book::load("t", &d).unwrap()
}

const CULTURE: &str = "## 0. Rules of use\n1. At most two references.\n\n## 3. People\n\
1. **One** -- first. `tags: tactics`.\n2. **Two** -- second. `tags: tactics, endgame`.\n3. **Three** -- third. `tags: tactics`.\n\
4. **Four** -- fourth. `tags: opening`.\n";

#[test]
fn framework_whole_reference_by_heading_within_the_cap() {
    let b = book("fw", CULTURE);
    let sit = Situation::default().reference("Tactics").reference("Endgames").reference("Engine numbers");
    let bg = iq_books::compose("test", &b, &sit, &[], 10_000, 100_000);
    assert!(bg.text.contains(b.framework.trim()), "{}", bg.text);
    assert_eq!(bg.sections, ["A. Engine numbers", "B. Tactics", "C. Endgames"], "document order");
    assert!(bg.text.contains("### B1. Forks\nTwo targets."), "a ## section holds its ### parts");
    let small = iq_books::compose("test", &b, &sit, &[], 60, 100_000);
    assert_eq!(small.sections, ["B. Tactics"]);
    assert!(bg.culture_used.is_empty() && !bg.text.contains("CULTURE") && !bg.text.contains("One"), "{}", bg.text);
}

#[test]
fn culture_needs_a_fitting_tag_and_rotates() {
    let b = book("rot", CULTURE);
    let none = iq_books::compose("test", &b, &Situation::default().tag("ladder"), &[], 1000, 100_000);
    assert!(none.culture_used.is_empty() && !none.text.contains("Rules of use") && !none.text.contains("CULTURE"));
    let sit = Situation::default().tag("tactics").tag("endgame");
    let mut recent: Vec<String> = vec![];
    let mut seen: Vec<Vec<String>> = vec![];
    for _ in 0..3 {
        let bg = iq_books::compose("test", &b, &sit, &recent, 1000, 100_000);
        assert!(bg.culture_used.len() <= 2);
        assert!(bg.text.contains("Rules of use") && bg.text.contains("At most two references."));
        culture::push_recent(&mut recent, &bg.culture_used);
        seen.push(bg.culture_used);
    }
    assert_eq!(seen, vec![vec!["Two".to_string(), "One".into()], vec!["Three".into()], vec!["Two".into()]]);
    assert!(!seen.iter().flatten().any(|n| n == "Four"), "no fitting tag: never chosen");
    culture::record("unit-test-topic", &["One".into()]);
    culture::record("unit-test-topic", &["Two".into(), "One".into()]);
    assert_eq!(culture::recent("unit-test-topic"), ["Two", "One"]);
}

#[test]
fn a_tight_budget_cuts_reference_then_culture_then_framework() {
    let b = book("tight", CULTURE);
    let sit = Situation::default().reference("Tactics").tag("tactics");
    let full = iq_books::compose("test", &b, &sit, &[], 1000, 100_000);
    assert!(full.cut.is_empty() && !full.sections.is_empty() && !full.culture_used.is_empty());
    let tight = iq_books::compose("test", &b, &sit, &[], 1000, full.text.len() - 1);
    assert_eq!(tight.cut, ["reference sections"]);
    assert!(tight.text.len() < full.text.len());
}

#[test]
fn cache_hit_and_miss() {
    let c = cache::Cache::at(temp("cache"));
    let mut calls = 0;
    let (r, hit) = cache::ask_cached::<()>(Some(&c), "k1", || {
        calls += 1;
        Ok(serde_json::json!({"a": 1}))
    });
    assert!(!hit && r.unwrap()["a"] == 1);
    let (r, hit) = cache::ask_cached::<()>(Some(&c), "k1", || panic!("a hit asks no model"));
    assert!(hit && r.unwrap()["a"] == 1);
    let (_, hit) = cache::ask_cached::<()>(Some(&c), "k2", || Err(()));
    assert!(!hit && c.load("k2").is_none(), "a failure is not stored");
    assert_eq!(calls, 1);
    let env = |k: &str| match k {
        "HOME" => Some("/h".to_string()),
        "XDG_CACHE_HOME" => Some(String::new()),
        _ => None,
    };
    assert_eq!(cache::Cache::for_game_with("go", &env).unwrap().dir, Path::new("/h/.cache/sgw/analysis/go"));
    let env2 = |k: &str| (k == "SGW_ANALYSIS_CACHE").then(|| "/c".to_string());
    assert_eq!(cache::Cache::for_game_with("go", &env2).unwrap().dir, Path::new("/c/go"));
    let req = iq_llm::AnalysisRequest::new("role", iq_llm::Transcript::new("g", "v"), vec![]);
    let local = iq_llm::Config { base_url: "http://127.0.0.1:1/v1".into(), ..iq_llm::Config::default() };
    let other = iq_llm::Config { base_url: "http://127.0.0.1:2/v1".into(), ..iq_llm::Config::default() };
    assert_ne!(cache::key(&req, "b", "v1", &local), cache::key(&req, "b", "v1", &other));
    assert_ne!(cache::key(&req, "b", "v1", &local), cache::key(&req, "b2", "v1", &local));
    assert_eq!(cache::key(&req, "b", "v1", &local), cache::key(&req, "b", "v1", &local));
}

const BANNED: &[u64] = &[
    0xf5170ff2b1ced842,
    0x79a3bb0c903f2f9d,
    0x146acda3f735d271,
    0x402ce02d11f4fe37,
    0xe75b7c725d232686,
    0xed331ae91e47b293,
    0x091e12b909f82255,
    0x2b9208192bc89a2d,
    0x3dc244193654e80c,
    0x2b87fa192bc02dde,
    0x0a7e87b55fe4e2e1,
    0x0d4f3a1ada8bd74d,
    0x9549be9aaaaf5e26,
    0x066658ef4482b1a5,
    0xdcb28218fed9eb8e,
    0x982189de5a2647c5,
    0x7377ccf79683fb81,
    0xc325bef5d4514e20,
    0x453efb213efcb747,
    0xfe461b636bc94445,
    0x5afd6cf3fc7059e4,
    0x6d20a1094e8cfd8d,
    0xb10cea8e6c970f1e,
    0x7d6719cefd94730f,
    0xa81ac1f5092460e8,
    0x5e74e519484cead2,
    0x7596a70a5b6eca66,
    0xbc114df1701c31e6,
    0x1d5e94564f4f1e6a,
    0x939f2f4c7584ab92,
    0xc9bfd279bbaa689e,
    0xf2bc6b4b31baf4d3,
    0xf3c64f91e4f54043,
    0x5cee42cc4cf5bf58,
    0x0043191913416cbe,
    0xc83643df606d61b7,
    0xd8bd3580bdd1621e,
    0x9dddd56ec239dd6e,
    0x1a1bb00e1d5bc346,
    0xca862718f45151d9,
    0xb6bfbfb2d269fd0a,
    0x27c83632a7021724,
    0x22ef4f1bcd15cc32,
    0x032ccb66027f1895,
    0xdd7b30432fc519b9,
    0x1dc4e858c516f7df,
    0xbb9059f9f1d95997,
    0x62d7bd866a70abea,
    0x8c9a56a852ca9d9d,
    0x5ec06d5c25ed29ef,
    0x43a6967f367e4ad5,
    0x31eaf08cba3d2f2d,
    0x375a952817412987,
    0x76da76e5878a772b,
    0x5d3a14215c289e40,
    0xd81f08d2c2c49126,
    0x34b23c242a4e92f3,
    0xf57a24c968e89cf5,
    0x7de93c8d397ca7e6,
    0x309518097dc606c4,
    0xa38269298cd085c7,
    0xbe2bbe3657512e48,
    0xba604c50c1ef7371,
    0xea5fa4dfa88753e0,
    0x708ce582b1d6ebf8,
    0x6aedfd316d3b2eb7,
    0x68f000194ec08b6c,
    0x574fccf872526d96,
    0xd74b3b7d23416e18,
    0x416e2c34ce0a25d9,
    0x833951e3c77ac63a,
    0xace59d9be56ec75c,
    0xa14e45cb3915ce7a,
    0x29cdd2f837016e9b,
    0xeb737335e1dd70e6,
    0x215993f239991290,
    0x434e4a97173cf948,
    0x13b061fb98a185f6,
    0x0a35bbb775b44812,
    0x87a81ae098786027,
    0x00431519134165f2,
    0x2bb3ed192be552b2,
    0x77c7631956747cec,
    0xbc15882fc11f0eab,
    0x315fb21524c8727c,
    0x2ba7f00b17088ece,
    0x903046f72292605e,
    0xdf4fbaec5221a72b,
    0x8bff160d95546b72,
    0x499da09a4e113474,
    0xbd60b81c85bf266b,
    0x6b2eac2de87f7d7e,
    0xbdad165aebf89b4a,
    0x60d2ccb7c7795c88,
    0x42fa594214802a76,
    0x91647459724f7f2b,
    0x2e427a8c847bb195,
    0xfd8ea56691d774a1,
    0xb096773a7bf52521,
    0x9f750d2c3dc80c0c,
    0x619d8e7597504758,
    0xf874560708a40b05,
    0x902a65fb086f8de6,
    0xdee188d27109bbef,
    0x89de79c42f908176,
    0x844dd89d61e47db1,
    0x52b18d916132cea2,
    0x52552612d476abd2,
    0x59dd0f1a6731c8eb,
    0x500a4ef720c56795,
    0x2dc5ac09a3cfeb17,
    0xbca07560763dca33,
    0x495d3d25597ad51f,
    0xbf03cee66cd14429,
    0xd47835935e144608,
    0xe3102a83e01f8d88,
    0xf14e4cd0c207f08f,
    0xab14861bfd067435,
    0x324c29361bfce3dd,
    0x1ba6fb028cb8ecc2,
    0x5d4149847b2bb076,
    0xbbd66654c0cc4fe0,
    0xcdceda7e227547f1,
    0xb28dbb1f719fd521,
    0x7b4f4f4cb4b359b2,
    0xf9b86ec489c487f7,
    0xd829a1a1f068203b,
    0x038d48922255b0ec,
    0xc53d70e8ce0e624a,
    0x5165047bc581e019,
    0xb897a588465c1056,
    0xe3f23d93138e0042,
    0x34127ecbcb2988f6,
    0x75f574391db1269e,
    0xb002060dc2d5ac0b,
    0x9d306075ce44f6e3,
    0xce1b06f32cdbc8f6,
    0x4cbb47c508c35a8d,
    0x9d69fc52ccfa1e03,
    0x3b0a282a8cacd9b6,
    0xc549cad513b6e7b3,
    0x15008692f16003f3,
    0x7f7b31c5252927e3,
    0xdeb58e9c17fb4abf,
    0xb68a7476aef2d1b2,
    0x660a0c8c5651923d,
    0xbc9d9660763bcc6f,
];

fn fnv1a(s: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

#[test]
fn no_company_or_product_names_in_the_book_files() {
    let mut hits = Vec::new();
    for topic in ["chess", "poker", "go", "flight", "racing"] {
        for file in ["framework.md", "reference.md", "culture.md"] {
            let p = books_root().join(topic).join(file);
            let text = std::fs::read_to_string(&p).unwrap().to_lowercase();
            let words: Vec<&str> = text.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
            for i in 0..words.len() {
                let mut grams = vec![words[i].to_string()];
                if i + 1 < words.len() { grams.push(format!("{} {}", words[i], words[i + 1])); }
                if i + 2 < words.len() { grams.push(format!("{} {} {}", words[i], words[i + 1], words[i + 2])); }
                for g in grams {
                    if BANNED.contains(&fnv1a(&g)) { hits.push(format!("{topic}/{file}: word {i}")); }
                }
            }
        }
    }
    assert!(hits.is_empty(), "company or product names in the book files: {hits:?}");
}

#[test]
fn every_background_asks_for_strategic_play() {
    for t in ["chess", "poker", "go", "flight", "racing"] {
        let b = Book::load(t, &books_root().join(t)).unwrap();
        let bg = iq_books::compose(t, &b, &Situation::default(), &[], 1000, 100_000);
        assert!(bg.text.contains(iq_books::STRATEGY), "{t}: the strategic-play line is in the background");
    }
    let b = Book::load("chess", &books_root().join("chess")).unwrap();
    let tight = iq_books::compose("chess", &b, &Situation::default(), &[], 0, 3_000);
    assert!(tight.text.contains(iq_books::STRATEGY), "kept when the framework is cut to its short form");
}
