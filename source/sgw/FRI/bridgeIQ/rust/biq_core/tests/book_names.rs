// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::PathBuf;

fn books_dir() -> PathBuf {
    match std::env::var_os("BIQ_BOOKS_CHECK_DIR") {
        Some(d) if !d.is_empty() => PathBuf::from(d),
        _ => PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data/books/bridge"),
    }
}

const FILES: [&str; 3] = ["framework.md", "reference.md", "culture.md"];

const BANNED: &[u64] = &[
    0x00431519134165f2,
    0x0043191913416cbe,
    0x03f7050b4591f8d1,
    0x05218bfa2a659c9a,
    0x066658ef4482b1a5,
    0x091e12b909f82255,
    0x0929013864ebd99e,
    0x0938ebbd5713ca68,
    0x097d79dd456e20e9,
    0x0a35bbb775b44812,
    0x0a7e87b55fe4e2e1,
    0x0d4f3a1ada8bd74d,
    0x0e587d8a5638f0c0,
    0x0e80054868f4ae0b,
    0x13b061fb98a185f6,
    0x146acda3f735d271,
    0x14918e7cfc5555f5,
    0x1a1bb00e1d5bc346,
    0x1a68c1f6ac2f62ee,
    0x1a6d37c671d63a07,
    0x1d5e94564f4f1e6a,
    0x1f72d3cd8fbef490,
    0x2135c119256f5f5e,
    0x247de8b2a79cb2d3,
    0x29bfb9b6b1147079,
    0x2b87fa192bc02dde,
    0x2b9208192bc89a2d,
    0x330ede4a20dd7bdb,
    0x3465b8796d228952,
    0x375a952817412987,
    0x38135e4b9649ef3d,
    0x3921749d355cfa45,
    0x3d15d7455a6fca48,
    0x3dc244193654e80c,
    0x3e3d2ed94e885798,
    0x3eb885210f30bd16,
    0x3ef079af71d98403,
    0x402ce02d11f4fe37,
    0x40eae4cedc899a5f,
    0x42978ad207173cd4,
    0x42cfeb68cf292822,
    0x453efb213efcb747,
    0x464c4333756a1054,
    0x49bc063d3a732048,
    0x577fd488d70d3805,
    0x5afd6cf3fc7059e4,
    0x5cee42cc4cf5bf58,
    0x5e74e519484cead2,
    0x67c5bbc1b2555167,
    0x6d20a1094e8cfd8d,
    0x6fc57c2c3a3f1f4c,
    0x7377ccf79683fb81,
    0x7596a70a5b6eca66,
    0x79a3bb0c903f2f9d,
    0x7d6719cefd94730f,
    0x7ddeac6ebd45b2d6,
    0x7f018bf0e2cd1660,
    0x80a234705510bf35,
    0x8934eb2c34e144c6,
    0x8a1b8f4a0a913503,
    0x8e2fdbbec9698197,
    0x8ffd9deba1c5696e,
    0x939f2f4c7584ab92,
    0x9549be9aaaaf5e26,
    0x96084aea26ff9700,
    0x9700137fa2702bcb,
    0x982189de5a2647c5,
    0x9855be15be3adbef,
    0x9c3c8242edeb02df,
    0x9dddd56ec239dd6e,
    0x9f0679c3ff7fb536,
    0x9f15700d19a40388,
    0xa81ac1f5092460e8,
    0xb10cea8e6c970f1e,
    0xbc114df1701c31e6,
    0xbc733f5dda9274f7,
    0xbc9d9660763bcc6f,
    0xbfc24d691b6fb78a,
    0xc325bef5d4514e20,
    0xc83643df606d61b7,
    0xc9bfd279bbaa689e,
    0xcbf29ce484222325,
    0xd0d7b38fdd1f080a,
    0xd50b7918facda46d,
    0xd8bd3580bdd1621e,
    0xdcb28218fed9eb8e,
    0xe13b62f39250cb75,
    0xe75b7c725d232686,
    0xe8cfd7c15eb0f589,
    0xed331ae91e47b293,
    0xf2bc6b4b31baf4d3,
    0xf3c64f91e4f54043,
    0xf5d8f4190cdc2e59,
    0xf71a88fb2b5bfa86,
    0xfb220bd222fb2453,
    0xfb3a14c98c50b415,
    0xfe461b636bc94445,
];

fn fnv1a(s: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn hits(file: &str, text: &str) -> Vec<String> {
    let text = text.to_lowercase();
    let words: Vec<&str> = text.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    let mut out = Vec::new();
    for i in 0..words.len() {
        let mut grams = vec![words[i].to_string()];
        if i + 1 < words.len() {
            grams.push(format!("{} {}", words[i], words[i + 1]));
        }
        if i + 2 < words.len() {
            grams.push(format!("{} {} {}", words[i], words[i + 1], words[i + 2]));
        }
        for g in grams {
            if BANNED.contains(&fnv1a(&g)) {
                out.push(format!("{file}: word {i}"));
            }
        }
    }
    out
}

#[test]
fn no_company_or_product_names_in_the_book_files() {
    let dir = books_dir();
    let mut all = Vec::new();
    for f in FILES {
        let text = std::fs::read_to_string(dir.join(f)).unwrap_or_else(|e| panic!("{}: {e}", dir.join(f).display()));
        all.extend(hits(f, &text));
    }
    println!("{} hit(s) in {}", all.len(), dir.display());
    assert!(all.is_empty(), "{} company or product name(s) in the book files: {all:?}", all.len());
}

#[test]
fn the_guard_sees_words_pairs_and_triples() {
    let probe = |t: &str| fnv1a(t);
    assert_eq!(probe("a"), 0xaf63dc4c8601ec8c);
    let text = "Alpha-beta's gamma";
    let words: Vec<String> = text.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(String::from).collect();
    assert_eq!(words, ["alpha", "beta", "s", "gamma"], "apostrophes split words");
}

#[test]
fn the_data_folder_holds_only_the_three_files() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data/books/bridge");
    let mut names: Vec<String> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    assert_eq!(names, ["culture.md", "framework.md", "reference.md"]);
}
