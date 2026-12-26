// SPDX-License-Identifier: MPL-2.0

use vu_gd::*;
use vu_sim::rosters as ro;

const ETH: [&str; 4] = ["east_asian", "white", "black", "nonsense"];
const GROUPS: [&str; 9] = [
    "european", "east_asian", "south_asian", "southeast_asian", "middle_eastern", "indigenous", "latin_american", "african",
    "multiracial",
];

fn pairs(v: &[ro::Member]) -> String {
    let rows: Vec<String> = v.iter().map(|(n, e)| format!("[{n}, \"{e}\"]")).collect();
    format!("[{}]", rows.join(", "))
}

#[test]
fn rosters_match_godot() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../tools/godot/corpus/rosters_corpus.txt")).unwrap();
    let mut r = GdRng::with_seed(4242);
    let mut n_cases = 0;
    for (k, line) in text.lines().enumerate() {
        let t = r.randi_range(0, 1);
        let n = r.randi_range(0, 17);
        let mut toks: Vec<String> = Vec::new();
        toks.push(format!("of{t}:{}", pairs(ro::of(t))));
        toks.push(format!("draw:{}", pairs(&ro::draw(ro::of(t), n, &mut r))));
        toks.push(format!("s:{}", r.get_state() as i64));
        let e = ETH[r.randi_range(0, 3) as usize];
        toks.push(format!("var:{}", ro::variant_for(e, &mut r)));
        toks.push(format!("s:{}", r.get_state() as i64));
        toks.push(format!("grp:{}", ro::pickup_group(&mut r)));
        toks.push(format!("s:{}", r.get_state() as i64));
        let g = GROUPS[r.randi_range(0, GROUPS.len() as i64 - 1) as usize];
        let gender = if r.randi_range(0, 1) == 0 { "f" } else { "m" };
        toks.push(format!("look:{}", ro::pickup_look(g, gender, &mut r)));
        toks.push(format!("s:{}", r.get_state() as i64));
        let want = format!("case {k} {}", toks.join(" "));
        assert_eq!(line, want, "case {k}");
        n_cases += 1;
    }
    assert!(n_cases >= 500);
}
