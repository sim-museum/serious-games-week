// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_report::check::check;
use iq_report::{Auction, BridgeDeal, CardMark, CardStyle, Diagram, Flow, FlowNode, FlowRow, Meta, Report, Tone};

fn flow() -> Flow {
    Flow {
        decision: FlowNode::new("Trick 5: West to play", ["4\u{2665} needs 10 tricks; 3 won so far"], Tone::Key),
        rows: vec![
            FlowRow::new([
                FlowNode::new("Played \u{2663}4", ["the clubs stay blocked"], Tone::Bad),
                FlowNode::new("9 tricks", ["4\u{2665} down one, N/S +50", "-10 IMPs"], Tone::Bad),
            ]),
            FlowRow::new([
                FlowNode::new("Best \u{2663}A", ["unblock the clubs, then run them"], Tone::Good),
                FlowNode::new("10 tricks", ["4\u{2665} made, N/S -420"], Tone::Good),
            ]),
        ],
    }
}

fn deal() -> BridgeDeal {
    let mut d = BridgeDeal::new(["AK7.T72.J974.AK9", "Q8.AQ93.K6.QJ72", "J9643.K5.Q8.T63", "T52.J864.AT532.8"]);
    d.marks.push(CardMark { seat: 0, card: "SA".into(), note: "3".into(), style: CardStyle::Won(0) });
    d.marks.push(CardMark { seat: 1, card: "HA".into(), note: "1".into(), style: CardStyle::Won(1) });
    d.marks.push(CardMark { seat: 2, card: "S9".into(), note: "8".into(), style: CardStyle::Played });
    d.marks.push(CardMark { seat: 2, card: "SJ".into(), note: "9".into(), style: CardStyle::Best });
    d.table = ["SK".into(), String::new(), "S9".into(), "S2".into()];
    d.played = Some(2);
    d.left = vec!["Board 7".into(), "Dealer North".into()];
    d.auction = Some(Auction { dealer: 0, calls: ["1NT", "Pass", "3NT", "Pass", "Pass", "Pass"].map(String::from).to_vec(), under: vec!["Opening lead: \u{2665}4".into()] });
    d.legend = vec![(CardStyle::Won(0), "3".into(), "won trick 3 for declarer's side".into()), (CardStyle::Best, "9".into(), "a best card: 9 tricks double dummy".into())];
    d
}

#[test]
fn flow_and_deal_are_wide_figures_that_parse_back() {
    let (f, d) = (Diagram::Flow(flow()), Diagram::Deal(deal()));
    let (rf, rd) = (f.wide_ratio().unwrap(), d.wide_ratio().unwrap());
    assert!(rf > 0.08 && rf < 0.6, "flow ratio {rf}");
    assert!(rd > 0.3 && rd < 0.7, "deal ratio {rd}");
    let r = Report::new(Meta::new("Board 7: the blocked clubs").creator("test")).add_byline("Story: the program").add_diagram(d, "The deal.").add_diagram(f, "What was at stake.");
    let s = check(&r.to_bytes()).expect("valid pdf");
    let text: String = (0..s.pages).map(|p| s.page_text(p)).collect();
    for w in ["Trick 5: West to play", "Played", "unblock the clubs", "down one", "won trick 3", "Opening lead", "West", "South", "Board 7", "Story: the program"] {
        assert!(text.contains(w), "{w:?} not in the page text");
    }
}

#[test]
fn more_rows_make_a_taller_chart() {
    let mut f = flow();
    let r2 = f.ratio();
    f.rows.push(FlowRow::new([FlowNode::new("Other \u{2663}2", ["the same as \u{2663}4"], Tone::Neutral)]));
    assert!(f.ratio() > r2);
}
