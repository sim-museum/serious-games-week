// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use kramnik::analysis as A;

#[test]
fn python_test_fixtures() {
    kramnik::fixes::set_all(false);
    let m = A::MATE;
    assert_eq!(A::classify(&[0, 20, 60, 120, 150, 200, 260, 400, 900, m], 1.0), "Dominated");
    let ev = [0, 10, -20, 30, 0, 40, 20, 30, 480, 500, 700, m];
    assert_eq!(A::classify(&ev, 1.0), "Blunder");
    assert_eq!(A::blunders(&ev), vec![(8, 450)]);
    let ev = [0, 10, -20, 30, 500, 1200, 1300, m - 3, m - 2];
    assert_eq!(A::blunders(&ev), vec![(4, 470)]);
    assert_eq!(A::classify(&ev, 1.0), "Blunder");
    assert_eq!(A::classify(&[0, -350, -300, -280, -100, 50, 200, 400, 600, m], 1.0), "Disputed");
    assert_eq!(A::classify(&[0, 150, 120, -200, -180, 60, 250, 300, -400, -m], 0.0), "Disputed");
    assert_eq!(A::classify(&[0, 10, -20, 30, 0, 40, 20, -10, 60, 0], 0.5), "Balanced");
    assert_eq!(A::classify(&[0, 150, 100, -200, -50, 0], 0.5), "Disputed");
    let people: Vec<(String, i64)> = [("A", 1200), ("B", 1300), ("C", 1380), ("D", 1450)].iter().map(|(n, r)| (n.to_string(), *r)).collect();
    let name = |c: &str, my, score| people[A::suggest_opponent(&people, c, my, score).unwrap()].0.clone();
    assert_eq!(name("C", 1300, 1.0), "D");
    assert_eq!(name("C", 1300, 0.0), "A");
    assert_eq!(name("B", 1300, 0.5), "C");
    let s = |l: &[&str]| A::gm_plies(&l.iter().map(|x| x.to_string()).collect::<Vec<_>>());
    assert!(s(&["e4", "e5", "Nf3"]) >= 2);
    assert_eq!(s(&[]), 0);
    assert_eq!(s(&["e4", "e5", "Ke2", "Ke7", "Ke3"]), 2);
}
