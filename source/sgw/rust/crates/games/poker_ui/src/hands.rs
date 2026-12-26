// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub use poker::hand_text::{made_name, start_name};

pub fn g(x: f64) -> String {
    if x == x.trunc() {
        return format!("{}", x as i64);
    }
    let s = format!("{:.5}", x);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    s.to_string()
}

pub fn round0(x: f64) -> i64 {
    let f = x.floor();
    let d = x - f;
    if (d - 0.5).abs() < 1e-9 {
        if (f as i64) % 2 == 0 { f as i64 } else { f as i64 + 1 }
    } else {
        x.round() as i64
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use poker::cards::parse_cards;

    #[test]
    fn names() {
        assert_eq!(start_name(&parse_cards("9c7c").unwrap()), "Nine-Seven suited");
        assert_eq!(start_name(&parse_cards("7s7h").unwrap()), "pocket Sevens");
        assert_eq!(start_name(&parse_cards("2dAh").unwrap()), "Ace-Two");
        let h = parse_cards("KsQd").unwrap();
        assert_eq!(made_name(&h, &parse_cards("Kh7c2d").unwrap()), "top pair (Ks)");
        assert_eq!(made_name(&h, &parse_cards("3h7c2d").unwrap()), "K-high");
        assert_eq!(made_name(&h, &parse_cards("Jh Tc 2d".replace(' ', "").as_str()).unwrap()), "straight draw");
        assert_eq!(g(0.5), "0.5");
        assert_eq!(g(1.5), "1.5");
        assert_eq!(g(12.0), "12");
        assert_eq!(round0(99.5), 100);
        assert_eq!(round0(98.5), 98);
    }
}
