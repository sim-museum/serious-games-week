// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::advisor::CardAdvice;
use crate::tom::StreetActions;

#[derive(Clone, Debug, Default)]
pub struct ScriptOpp {
    pub name: String,
    pub style: String,
    pub stack_bb: f64,
    pub notation: String,
}

#[derive(Clone, Debug, Default)]
pub struct ScriptIn<'a> {
    pub advice: CardAdvice,
    pub hand_key: String,
    pub hero_cards: Vec<String>,
    pub hero_name: String,
    pub board: Vec<String>,
    pub opponents: Vec<ScriptOpp>,
    pub street_actions: Option<&'a StreetActions>,
    pub pot: i64,
    pub to_call: i64,
    pub bb: i64,
    pub equity: f64,
    pub equity_basis: String,
    pub pot_odds: f64,
    pub implied_odds: f64,
    pub texture: String,
    pub outs: String,
    pub made: String,
    pub scare: String,
}

pub const STEPS: [&str; 18] = [
    "How are the opponents playing?",
    "What hands are they likely to hold?",
    "What do they think you hold?",
    "Your position",
    "Stacks and players in the hand",
    "The betting so far",
    "Your hand",
    "The board",
    "Outs and the chance to improve",
    "The price",
    "Reasons to bet or raise",
    "Question 1: should you bet or raise?",
    "Question 2: should you check or fold?",
    "The options and the likely replies",
    "Vary your play",
    "Big hand, big pot; small hand, small pot",
    "The decision",
    "The plan for the next card",
];

fn plain(s: &str) -> String {
    let mut out = String::new();
    let mut tag = false;
    for c in s.chars() {
        match c {
            '<' => tag = true,
            '>' => tag = false,
            _ if !tag => out.push(c),
            _ => {}
        }
    }
    out.replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">").trim().to_string()
}

fn style_words(style: &str) -> &'static str {
    match style {
        "tight" => "tight: plays few hands, bets them for value",
        "loose" => "loose: plays many hands and calls often",
        "aggressive" => "aggressive: bets and raises often, bluffs too",
        "shark" => "strong and balanced: folds weak hands, punishes mistakes",
        "tom" => "adaptive: changes their play to answer yours",
        "network_human" | "human" => "another person: judge them by their betting this session",
        _ => "no clear pattern yet",
    }
}

fn exploit(style: &str) -> &'static str {
    match style {
        "tight" => "steal from them often, and give them credit (fold) when they finally bet or raise",
        "loose" => "play tight against them, wait for good cards and bet them for value; bluff them rarely",
        "aggressive" => "let them bet into your strong hands; their bets mean less than a tight player's",
        "shark" => "avoid big pots with them without a big hand, and play your pots with them in position",
        "tom" => "keep them guessing: change your pace often",
        _ => "watch their betting patterns and the hands they show",
    }
}

fn replies(style: &str) -> (&'static str, &'static str) {
    match style {
        "tight" => ("most likely folds unless the hand is strong; a call or raise means real strength", "most likely checks behind unless strong"),
        "loose" => ("most likely calls, with many hands and draws", "may bet with a wide range"),
        "aggressive" => ("may raise, sometimes as a bluff", "most likely bets: a check invites a bluff"),
        "shark" => ("folds weak hands, raises strong ones and some bluffs", "bets when the board suits the hands they showed"),
        "tom" => ("answers according to how you have played lately", "bets when you look weak"),
        _ => ("unknown: watch the size and speed of the reply", "unknown: a bet after your check may be a probe"),
    }
}

fn pct(x: f64) -> String {
    format!("{:.0}%", x * 100.0)
}

pub fn decision_script(s: &ScriptIn) -> Vec<(String, String)> {
    let a = &s.advice;
    let pre = a.street == "Preflop";
    let bb = s.bb.max(1) as f64;
    let street_name = if pre { "before the flop".to_string() } else { format!("on the {}", a.street.to_lowercase()) };
    let names = |v: &[&ScriptOpp]| v.iter().map(|o| o.name.clone()).collect::<Vec<_>>().join(", ");
    let opps: Vec<&ScriptOpp> = s.opponents.iter().collect();
    let mut steps: Vec<String> = vec![];

    let mut t = format!("The table so far: {}. ", plain(&a.setup[0]).trim_end_matches('.'));
    if opps.is_empty() {
        t.push_str("Nobody else is in the hand.");
    } else {
        t.push_str(&opps.iter().map(|o| format!("{}: {}; {}.", o.name, style_words(&o.style), exploit(&o.style))).collect::<Vec<_>>().join(" "));
    }
    steps.push(t);

    let ranges: Vec<String> = opps
        .iter()
        .map(|o| if o.notation.is_empty() { format!("{}: any hand so far (no action yet)", o.name) } else { format!("{}: {}", o.name, o.notation) })
        .collect();
    steps.push(if ranges.is_empty() { "No opponent left to read.".into() } else { format!("From their actions, their style and the hands they have shown: {}. Each range narrows as the betting goes on.", ranges.join("; ")) });

    let mine: Vec<(String, String)> = s
        .street_actions
        .map(|sa| sa.iter().flat_map(|(st, v)| v.iter().filter(|e| e.starts_with(&format!("{}: ", s.hero_name))).map(move |e| (st.clone(), e.clone()))).collect())
        .unwrap_or_default();
    let raised_pre = mine.iter().any(|(st, e)| st == "Preflop" && e.contains("Raises"));
    let aggressive_post = mine.iter().any(|(st, e)| st != "Preflop" && e.contains("Raises"));
    let story = if mine.is_empty() {
        "You have not acted yet in this hand: they know only your image.".to_string()
    } else if aggressive_post {
        "You have bet or raised after the flop: they will put you on a made hand or a strong draw.".to_string()
    } else if raised_pre {
        "Your raise before the flop says a strong starting hand (a high pair or high cards).".to_string()
    } else {
        "You have only called or checked: they will put you on a medium hand or a draw.".to_string()
    };
    steps.push(format!("{story} Your image: {}.", plain(&a.setup[2]).trim_end_matches('.')));

    steps.push(format!("{} ({}). {}", a.position, plain(&a.setup[3]), if matches!(a.position.as_str(), "BTN" | "CO") { "Good position: you see what they do before you choose, you have the last chance to bluff, and when they miss the flop (about two times in three with two unpaired cards) your seat lets you take the pot." } else { "Weaker position: you act before some players after the flop, so play tighter; the blinds lose money in the long run, small and medium pairs (hoping for a set) play best from here." }));

    let biggest = opps.iter().map(|o| o.stack_bb).fold(0.0, f64::max);
    let eff = if opps.is_empty() { a.stack_bb } else { a.stack_bb.min(biggest) };
    let in_hand: Vec<String> = opps.iter().map(|o| format!("{} {:.0} BB", o.name, o.stack_bb)).collect();
    let short = if a.stack_bb <= 15.0 {
        " With 15 big blinds or less, the choice is to go all-in or fold."
    } else if a.stack_bb <= 20.0 {
        " Near 20 big blinds: the all-in-or-fold zone is close."
    } else {
        ""
    };
    steps.push(format!("You have {:.0} big blinds; {} opponent(s) in the hand{}{}. Effective stack {:.0} big blinds.{short}", a.stack_bb, opps.len(), if in_hand.is_empty() { "" } else { ": " }, in_hand.join(", "), eff));

    let this: Vec<String> = s.street_actions.and_then(|sa| sa.iter().find(|(k, _)| *k == a.street)).map(|(_, v)| v.clone()).unwrap_or_default();
    let raisers: Vec<String> = this.iter().filter(|e| e.contains("Raises")).filter_map(|e| e.split(": ").next().map(String::from)).collect();
    let earlier = s
        .street_actions
        .and_then(|sa| sa.iter().take_while(|(k, _)| *k != a.street).flat_map(|(_, v)| v.iter()).filter(|e| e.contains("Raises")).last().cloned())
        .and_then(|e| e.split(": ").next().map(String::from));
    let mut t = if this.is_empty() { format!("Nothing has happened yet {street_name}.") } else { format!("{street_name}: {}.", this.join(", ")) };
    t = format!("{}{}", t[..1].to_uppercase(), &t[1..]);
    if raisers.is_empty() {
        t.push_str(if s.to_call > 0 && !pre { " Someone has bet." } else if pre && s.to_call <= s.bb { " Nobody has raised: if you play, you are first in: raise or fold, rarely just call." } else { " Nobody has bet." });
    } else {
        t.push_str(&format!(" Raised by {} ({} raise(s)); the last raiser usually has the strongest range. Against a big raise, throw away the smaller hands and wait for a big one.", raisers.join(", "), raisers.len()));
    }
    if let Some(e) = earlier {
        t.push_str(&format!(" The last aggressor on an earlier street: {e}."));
    }
    steps.push(t);

    steps.push(if pre {
        format!("Should you play these two cards? {} - tier {} of 6 (1 best). {}", s.hand_key, a.tier, plain(&a.combo))
    } else {
        let made = made_now(s);
        format!("{} (tier {} of 6 before the flop). {}", s.hand_key, a.tier, if made.is_empty() { "Judge it by the board and the betting now.".to_string() } else { format!("Now: {made}.") })
    });

    steps.push(if pre {
        "No board yet: the decision rests on the hand's tier, your seat and the raises before you.".to_string()
    } else {
        format!("{} {}", s.board.join(" "), plain(&s.texture))
    });

    steps.push(if pre {
        "Before the flop there are no outs to count; a small pair flops a set about one time in eight, two suited cards a flush about one time in a hundred.".to_string()
    } else if a.street == "River" {
        "The last card is out: no more cards to come, only the hand you have.".to_string()
    } else {
        format!("{} Quick count: outs x 4 with two cards to come, outs x 2 with one.", plain(&s.outs))
    });

    steps.push(if s.to_call > 0 {
        format!(
            "Pot ${}, ${} to call: you need {} equity to break even (${} into ${} after you call). Your equity {} ({}){}. Call only with the right price now, or with enough later winnings when you hit; a small bet into a big pot is a cheap price for a draw.",
            s.pot,
            s.to_call,
            pct(s.pot_odds),
            s.to_call,
            s.pot + s.to_call,
            pct(s.equity),
            s.equity_basis,
            if s.implied_odds > 0.0 { format!("; with later winnings counted you need about {}", pct(s.implied_odds)) } else { String::new() }
        )
    } else {
        format!("Nothing to call: checking is free. Pot ${}; a bet of half to two thirds of the pot is ${:.0}-${:.0}. Your equity {} ({}).", s.pot, s.pot as f64 * 0.5, s.pot as f64 * 0.67, pct(s.equity), s.equity_basis)
    });

    let draws = !pre && s.outs.contains("Outs: ") && s.outs.split_whitespace().nth(1).and_then(|n| n.parse::<i64>().ok()).is_some_and(|n| n >= 8);
    let wet = s.texture.to_lowercase().contains("wet") || s.texture.to_lowercase().contains("draw");
    let few = opps.len() <= 2;
    let late = matches!(a.position.as_str(), "BTN" | "CO" | "SB");
    let ahead = s.equity >= 0.5 || (pre && a.tier <= 2);
    let yes = |b: bool| if b { "yes" } else { "no" };
    steps.push(if pre {
        format!(
            "Before the flop: to steal the blinds (late seat, nobody in yet): {}. To isolate one player while you have the better seat: {}. Because you likely have the best hand: {}. To call in position and take the pot when they miss the flop (a delayed steal): {}. Because a hit would be paid off well (small pair or suited connector, deep stacks): {}.",
            yes(late && raisers.is_empty() && s.to_call <= s.bb),
            yes(late && raisers.len() == 1),
            yes(ahead),
            yes(late && raisers.len() == 1 && a.tier <= 4),
            yes(a.stack_bb >= 15.0 * (s.to_call.max(1) as f64 / bb).max(1.0) && (s.hand_key.chars().count() == 2 || s.hand_key.ends_with('s')))
        )
    } else {
        format!(
            "{}: a fair chance they fold: {}. They may be drawing: make them pay or fold: {}. You likely have the best hand: {}. Betting is your only way to win this pot: {}. A strong hand that wants their chips: {}. A bet has two ways to win (they fold, or you show the best hand); a check or call has one.",
            street_name[..1].to_uppercase() + &street_name[1..],
            yes(few && raisers.is_empty()),
            yes(ahead && wet),
            yes(ahead),
            yes(s.equity < 0.3 && few && !draws),
            yes(s.equity >= 0.65)
        )
    });

    let weak_field = opps.iter().all(|o| matches!(o.style.as_str(), "tight" | "tom")) && raisers.is_empty();
    let behind = s.equity < 0.35 && !(pre && a.tier <= 3);
    let strong_opps = raisers.len() >= 2 || raisers.iter().any(|r| opps.iter().any(|o| o.name == *r && matches!(o.style.as_str(), "tight" | "shark")));
    let poor_draw = draws && s.to_call > 0 && s.equity < s.pot_odds;
    steps.push(format!(
        "You think you have the best hand: {}. You can push weaker players out with this bet or later bets: {}. A good draw and a fair chance they fold: {}. Answer: {}",
        yes(ahead),
        yes(weak_field && few),
        yes(draws && few),
        if a.bet_raise { format!("YES - {}", plain(&a.action_line)) } else { "no.".to_string() }
    ));
    steps.push(format!(
        "You think you have the worst hand: {}. The opponents look strong: {}. A draw without a good price: {}. Answer: {}",
        yes(behind),
        yes(strong_opps),
        yes(poor_draw),
        if a.check_fold {
            format!("YES - {}", plain(&a.action_line))
        } else if a.bet_raise {
            "no: you are betting or raising.".to_string()
        } else {
            "no - neither raise nor fold, so calling or checking is right.".to_string()
        }
    ));

    let opts = if s.to_call > 0 { "fold, call or raise" } else { "check or bet" };
    let r: Vec<String> = opps
        .iter()
        .map(|o| {
            let (b, c) = replies(&o.style);
            format!("{}: if you {}, {}; if you {}, {}.", o.name, if s.to_call > 0 { "raise" } else { "bet" }, b, if s.to_call > 0 { "call" } else { "check" }, c)
        })
        .collect();
    steps.push(format!("Your options: {opts}. {}{}", r.join(" "), if s.to_call > 0 { " If you fold, you lose nothing more." } else { "" }));

    let alt = if a.bet_raise {
        "just call now and then with a strong hand against aggressive players, to let them bet into you"
    } else if a.check_fold {
        "bluff now and then from a late seat when the opponents are tight"
    } else {
        "raise now and then as a semi-bluff with a good draw"
    };
    steps.push(format!("Change gears: do not play this spot the same way every time; you can {alt}. Keep your bet sizes alike for strong and weak hands, so the size tells nothing."));

    steps.push(if (pre && a.tier <= 2) || s.equity >= 0.65 {
        "A big hand: build a big pot (bet and raise, size the bets so draws pay).".to_string()
    } else if (pre && a.tier <= 4) || s.equity >= 0.4 {
        "A medium hand: keep the pot small (check, call small bets, avoid big raises).".to_string()
    } else {
        "A small hand: put in little or nothing unless the pot can be taken by a bet.".to_string()
    });

    steps.push(format!("{} - {}{}", plain(&a.action_line), plain(&a.why_line), if a.watch.is_empty() { String::new() } else { format!(" Watch: {}", plain(&a.watch).trim_start_matches("WATCH: ")) }));

    steps.push(match a.street.as_str() {
        "River" => "This is the last decision: if there is a showdown, note the hands shown, they sharpen your reads for the next hands.".to_string(),
        _ => format!(
            "Decide now: on a card that helps you (one of your outs, or one that misses their likely hands) keep betting; on a scare card ({}) slow down: check, and fold to a big bet without a strong hand.{}",
            if pre || s.scare.is_empty() { "an ace or king for a middle pair, a third card of one suit".to_string() } else { plain(&s.scare).trim_start_matches("Scare Cards: ").to_string() },
            if opps.len() > 1 { format!(" Still in: {}.", names(&opps)) } else { String::new() }
        ),
    });

    STEPS.iter().map(|t| t.to_string()).zip(steps).collect()
}

fn made_now(s: &ScriptIn) -> String {
    let m = plain(&s.made);
    if !m.is_empty() && !m.starts_with('(') && !m.starts_with("Preflop") {
        return m;
    }
    if s.board.len() >= 3 && s.hero_cards.len() >= 2 {
        let cards: Option<Vec<crate::cards::Card>> = s.hero_cards.iter().chain(s.board.iter()).map(|c| crate::cards::Card::parse(c)).collect();
        if let Some(c) = cards {
            return format!("Best now: {}", crate::cards::handtype(crate::cards::evaluate(&c)));
        }
    }
    String::new()
}

pub fn street_title(street: &str) -> &'static str {
    match street {
        "Flop" => "On the flop",
        "Turn" => "On the turn",
        "River" => "On the river",
        _ => "Before the flop",
    }
}

pub fn script_html(steps: &[(String, String)], street: &str) -> String {
    let mut lines = vec![format!("<b>{}: the standard script for this decision, step by step</b>", street_title(street))];
    for (i, (t, x)) in steps.iter().enumerate() {
        let x = x.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
        lines.push(format!("<span style='color:#9cd6ff'>{}. {t}</span>  {x}", i + 1));
    }
    lines.join("<br>")
}
