// SPDX-License-Identifier: MPL-2.0
#[test]
fn ties_like_godot() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../tools/godot/corpus/gd_sort_corpus.txt")).unwrap();
    let mut n = 0;
    for line in text.lines() {
        let (k, ids) = line.split_once('|').unwrap();
        let mut a: Vec<(i64, usize)> = if k.is_empty() { vec![] } else { k.split(',').enumerate().map(|(i, s)| (s.parse().unwrap(), i)).collect() };
        vu_gd::sort::sort_custom(&mut a, |x, y| x.0 < y.0);
        let mine: Vec<String> = a.iter().map(|e| e.1.to_string()).collect();
        assert_eq!(mine.join(","), ids, "n = {}", a.len());
        n += 1;
    }
    assert_eq!(n, 300);
    let line = text.lines().nth(250).unwrap();
    let (k, ids) = line.split_once('|').unwrap();
    let mut a: Vec<(i64, usize)> = k.split(',').enumerate().map(|(i, s)| (s.parse().unwrap(), i)).collect();
    a.sort_by_key(|e| e.0);
    let stable: Vec<String> = a.iter().map(|e| e.1.to_string()).collect();
    assert_ne!(stable.join(","), ids, "a stable sort happens to agree: pick another line");
}
