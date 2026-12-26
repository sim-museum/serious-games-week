// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_report::check::check;
use iq_report::{Chart, ChartKind, Diagram, EquityBar, Meta, PokerSeat, PokerTable, Report, Series};

fn table(k: usize) -> PokerTable {
    let seat = |i: usize, name: &str| PokerSeat {
        name: name.into(),
        colour: if i == 0 { Some((230, 159, 0)) } else { None },
        stack: format!("${}", 200 + i * 10),
        change: if i == 0 { 24 } else { -4 },
        cards: if i < 2 { vec!["Ah".into(), "Td".into()] } else { vec![] },
        dealt: i != 5,
        folded: i == 3,
        winner: i == 0,
        button: i == 2,
        you: i == 0,
        note: if i == 0 { "wins $24".into() } else { String::new() },
    };
    PokerTable {
        seats: vec![seat(0, "Zoë"), seat(1, "Calm Cleo"), seat(2, "Aggro Ann"), seat(3, "Tight Tom"), seat(4, "Loose Lou"), seat(5, "Open seat")],
        viewer: 0,
        board: vec!["Ks".into(), "7h".into(), "2c".into(), "9d".into()],
        pot: format!("Pot ${}", 40 + k),
        actions: (0..30).map(|i| format!("Line {i}: Calm Cleo raises to $12, Zoë calls $8")).collect(),
        equity_title: "Zoë's equity".into(),
        equity: vec![EquityBar { label: "Pre".into(), actual: Some(0.6), random: Some(0.55), ranges: None, players: 3 }, EquityBar { label: "Flop".into(), actual: Some(0.9), random: Some(0.7), ranges: Some(0.8), players: 2 }, EquityBar { label: "Turn".into(), actual: Some(0.3), random: Some(0.6), ranges: Some(0.55), players: 2 }],
        title: format!("Hand {k}"),
    }
}

#[test]
fn poker_tables_and_charts_lay_out_across_the_page() {
    let lines = Chart {
        kind: ChartKind::Lines,
        title: "Stacks".into(),
        x_label: "after hand".into(),
        y_label: "chips".into(),
        x_start: 0,
        series: vec![
            Series { name: "Zoë".into(), colour: (230, 159, 0), values: vec![200.0, 210.0, 180.0, 260.0], label: String::new() },
            Series { name: "White".into(), colour: (240, 240, 240), values: vec![200.0, 190.0, 220.0, 140.0], label: String::new() },
        ],
    };
    let bars = Chart { kind: ChartKind::Bars, title: "Net".into(), series: vec![Series { name: "Zoë".into(), colour: (230, 159, 0), values: vec![60.0], label: "+$60".into() }, Series { name: "Cleo".into(), colour: (90, 90, 90), values: vec![-60.0], label: "-$60".into() }], ..Chart::default() };
    let mut r = Report::new(Meta::new("Poker match").row("Hands", "3")).add_diagram(Diagram::Chart(lines), "The stacks.").add_diagram(Diagram::Chart(bars), "");
    for k in 0..4 {
        r = r.add_heading(format!("Hand {k}")).add_diagram(Diagram::Poker(table(k)), "Why this hand: a large pot.\nA long analysis line that wraps. ".repeat(6));
    }
    assert_eq!(r.diagrams(), 6);
    let wide = Diagram::Poker(table(0)).wide_ratio().unwrap();
    assert!(wide > 0.3 && wide < 1.0);
    assert!(Diagram::Go { size: 9, stones: vec![], last: None, marks: vec![] }.wide_ratio().is_none(), "the square boards are laid out as before");
    let bytes = r.to_bytes();
    let s = check(&bytes).expect("valid pdf");
    assert!(s.pages >= 3);
    let all: String = (0..s.pages).map(|p| s.page_text(p)).collect();
    for want in ["Zo\u{eb}", "Calm Cleo", "Pot $40", "after hand", "+$60", "wins $24", "more lines"] {
        assert!(all.contains(want), "{want:?} missing");
    }
    for p in 0..s.pages {
        let t = s.page_text(p);
        let pots = t.matches("Pot $").count();
        let whys = t.matches("Why this hand").count();
        assert!(pots <= whys, "page {p}: a table without its caption");
    }
}
