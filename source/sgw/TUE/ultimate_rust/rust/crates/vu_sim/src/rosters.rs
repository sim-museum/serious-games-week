// SPDX-License-Identifier: MPL-2.0

use vu_gd::*;

pub const WHITE: [(i64, &str); 15] = [
    (2, "east_asian"), (3, "east_asian"), (6, "east_asian"), (8, "east_asian"), (9, "east_asian"),
    (14, "east_asian"), (16, "east_asian"), (20, "east_asian"), (26, "east_asian"), (31, "east_asian"),
    (4, "white"), (7, "white"), (18, "white"), (40, "white"), (77, "white"),
];
pub const MAROON: [(i64, &str); 13] = [
    (1, "white"), (5, "white"), (15, "white"), (21, "white"), (25, "white"), (29, "white"), (30, "white"),
    (34, "white"), (42, "white"), (50, "white"), (13, "east_asian"), (23, "east_asian"), (37, "east_asian"),
];
pub const LOOKS: [(&str, &[&str]); 3] = [
    ("east_asian", &["as1", "as2", "as3", "as4", "as5"]),
    ("white", &["w2", "w4"]),
    ("black", &["w1", "w5"]),
];
pub const PICKUP_MIX: [(&str, f64); 8] = [
    ("east_asian", 80.0), ("european", 11.0), ("south_asian", 4.0), ("southeast_asian", 4.0),
    ("middle_eastern", 0.4), ("indigenous", 0.2), ("latin_american", 0.2), ("multiracial", 0.2),
];
pub const PICKUP_LOOKS: [(&str, [&[&str]; 2]); 9] = [
    ("european", [&["w2", "w4", "om1"], &["b", "d"]]),
    ("east_asian", [&["as1", "as2", "as3", "as4", "as5"], &["c", "se2", "om2"]]),
    ("south_asian", [&["sa1"], &["sa2"]]),
    ("southeast_asian", [&["se1"], &["se2"]]),
    ("middle_eastern", [&["me1"], &["me2"]]),
    ("indigenous", [&["me1"], &["me2"]]),
    ("latin_american", [&["me1"], &["me2"]]),
    ("african", [&["w1", "w5"], &["a"]]),
    ("multiracial", [&["me1", "sa1"], &["me2", "sa2"]]),
];

pub type Member = (i64, &'static str);

pub fn of(t: i64) -> &'static [Member] {
    if t == 0 { &WHITE } else { &MAROON }
}

pub fn draw(roster: &[Member], n: i64, rng: &mut GdRng) -> Vec<Member> {
    let mut pool: Vec<Member> = roster.to_vec();
    let mut out = Vec::new();
    for _ in 0..mini(n, pool.len() as i64) {
        let k = rng.randi_range(0, pool.len() as i64 - 1);
        out.push(pool[k as usize]);
        pool.remove(k as usize);
    }
    out
}

pub fn variant_for(ethnicity: &str, rng: &mut GdRng) -> String {
    let v = LOOKS.iter().find(|(k, _)| *k == ethnicity).unwrap_or(&LOOKS[1]).1;
    v[rng.randi_range(0, v.len() as i64 - 1) as usize].to_string()
}

pub fn pickup_group(rng: &mut GdRng) -> String {
    let mut total = 0.0;
    for g in PICKUP_MIX.iter() {
        total += g.1;
    }
    let mut r = rng.randf() * total;
    for g in PICKUP_MIX.iter() {
        r -= g.1;
        if r <= 0.0 {
            return g.0.to_string();
        }
    }
    PICKUP_MIX[0].0.to_string()
}

pub fn pickup_look(group: &str, gender: &str, rng: &mut GdRng) -> String {
    let row = PICKUP_LOOKS.iter().find(|(k, _)| *k == group).unwrap_or_else(|| panic!("pickup_look: no group {group}"));
    let v = row.1[if gender == "f" { 0 } else { 1 }];
    v[rng.randi_range(0, v.len() as i64 - 1) as usize].to_string()
}
