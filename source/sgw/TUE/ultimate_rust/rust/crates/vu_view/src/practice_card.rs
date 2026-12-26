// SPDX-License-Identifier: MPL-2.0

use iq_pad::hints::{self, Ctl, InputKind};

pub const TURN: Ctl = Ctl::new("Tab", "LB or RB");
pub const CARD: Ctl = Ctl::new("F1", "Back");
pub const SHEET: Ctl = Ctl::key("?");
pub const NEXT_PLAY: Ctl = Ctl::new("Enter", "A");

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    Throw,
    Defend,
    Cut,
}

pub struct Card {
    pub id: &'static str,
    pub title: &'static str,
    pub blurb: &'static str,
    pub role: Role,
    pub setup: &'static str,
    pub steps: &'static [&'static str],
    pub look: &'static [&'static str],
    pub mistake: &'static str,
    pub score: &'static str,
    pub extra: &'static str,
}

pub const PAGES: usize = 2;

fn next_line(kind: InputKind) -> String {
    format!("Then the practice dialog opens: {} on Next play starts the next rep.", hints::hint(&NEXT_PLAY, kind))
}

const THROW_KBD: &str = "Mouse: aim. Arrows: left backhand, right forehand, up hammer; or 1 backhand, 2 forehand, 3 hammer (top row) throw at the target. Tab: run the next player of your own.";
const THROW_PAD: &str = "Left stick: aim anywhere. Right stick: snap to a team-mate. D-pad: left backhand, right forehand, up hammer. X held with the D-pad: a low throw.";
const DEFEND_KBD: &str = "Arrows or WASD: move your defender (she stands till you do; Settings: Computer runs my defender). Tab: change defender. 9: jump. 7 with the arrows: lay out.";
const DEFEND_PAD: &str = "Left stick: move your defender (she stands till you do; Settings: Computer runs my defender). LB or RB: change defender. RT: jump. LT held with the left stick: lay out.";
const CUT_KBD: &str = "Arrows or WASD: run.";
const CUT_PAD: &str = "Left stick: run.";

pub const CARDS: &[Card] = &[
    Card {
        id: "swings", title: "Swings", role: Role::Throw,
        blurb: "Learn quick, low-risk swings across the field: forehands one way, backhands back, thrown to where the next handler is going.",
        setup: "You are one of four handlers of your team, spread across the field. You hold the disc at one end. There are no defenders.",
        steps: &[
            "Pick the next handler along the line.",
            "Throw a forehand to each handler in turn, one way.",
            "At the far end, throw backhands to bring the disc back. A lap is six swings.",
            "The rep ends after the lap, or at once if the disc hits the ground (a miss).",
        ],
        look: &[
            "The disc reaches the next handler in front of her, where she is running, not at her feet.",
            "She catches and turns in one move, ready to throw again.",
            "The four of you keep the same shape across the field.",
        ],
        mistake: "A flat throw that arrives at the receiver's feet, or a handler who waits for it. Fix: throw ahead of her run, and have her keep moving.",
        score: "The result line says how many of the six swings used the right throw. All six is a hit. Aim for six on every lap.",
        extra: "Pick the next handler, then use the throw for that direction.",
    },
    Card {
        id: "cup_pop", title: "Against the cup", role: Role::Throw,
        blurb: "Learn to beat a cup of three defenders by swinging the disc fast, then getting it to the popper downfield.",
        setup: "You are one of three handlers. A cup of three defenders stands round the disc. A fourth team-mate, the popper, waits downfield.",
        steps: &[
            "Swing the disc quickly from handler to handler across the field.",
            "Watch the cup: it has to shuffle after every swing.",
            "When the popper shows and a gap opens, pick the popper and throw over or round the cup.",
            "The rep ends when the popper catches, when the disc goes down or is blocked, or after 20 seconds.",
        ],
        look: &[
            "A cup defender who chases the disc, so a gap opens between her and the next one.",
            "The popper stepping early into open space, in a clear line from the thrower.",
            "A handler who holds the disc too long: the cup closes again.",
        ],
        mistake: "Throwing into the cup while it is still set. Fix: swing again. The disc moves faster than the three defenders.",
        score: "POPPED (a hit): the popper caught it. THE CUP HOLDS (a miss): no pop in 20 seconds. Aim to pop more often than not.",
        extra: "The popper is the player you pick when she is open.",
    },
    Card {
        id: "cup_def", title: "In the cup", role: Role::Defend,
        blurb: "Learn to work as one of three in a cup: stay together, cut off the lane downfield and keep the disc from the popper.",
        setup: "You are one of the three defenders who form the cup round the thrower. Three handlers and a popper, who waits downfield, are the computer's.",
        steps: &[
            "Stand close to the disc with your two team-mates, in a curve.",
            "Change to the defender nearest the disc when it swings.",
            "Close the lane downfield to the popper first, then close on the thrower.",
            "The rep ends when the popper catches, when the disc is stopped, or after 20 seconds.",
        ],
        look: &[
            "The three of you moving together as the disc swings.",
            "A gap between two cup players that is wider than a disc: the thrower sees it at once.",
            "If you chase the disc, the middle is empty by the time it stops.",
        ],
        mistake: "Running after the disc across the field. Fix: move toward the next handler, stay between the disc and the popper, and close in when the disc stops.",
        score: "STOPPED (a hit): you took it or blocked it. THE CUP HOLDS (a hit): no pop in 20 seconds. THROUGH (a miss): the popper has it.",
        extra: "",
    },
    Card {
        id: "wall", title: "The wall", role: Role::Defend,
        blurb: "Learn to block the lane as the middle of a wall of three. Through a gap or round an end counts; over your heads does not count.",
        setup: "You are the middle player of a wall of three defenders, standing 5 metres from the thrower. The receiver is 10 metres from the thrower. The other two stand 3 metres from you, one each side.",
        steps: &[
            "Move the middle player onto the line from the thrower to the receiver.",
            "The other two keep their spacing, level with you.",
            "Jump when the disc is on its way. A block spreads the wall wider.",
            "A catch through a gap, or round an end, closes the wall. A throw over the wall players' heads is caught but does not count: Over the wall.",
            "The rep ends on a catch, a block or the ground.",
        ],
        look: &[
            "The receiver moving to a gap: the thrower aims through it.",
            "The gaps between the three of you. The wider they are, the easier the pass.",
            "Where the disc crosses the wall's line, not where the thrower stands.",
        ],
        mistake: "Watching only the thrower, so the receiver gets a free gap. Fix: look at both, and keep the middle player on the line between them.",
        score: "The result line shows how far apart the wall is now. Each block spreads it wider (up to 8 metres), each catch closes it (down to 1.5 metres). Spread it as wide as it will go.",
        extra: "Move the middle player to line up with the receiver. The other two keep their spacing.",
    },
    Card {
        id: "wall_throw", title: "Through the wall", role: Role::Throw,
        blurb: "Learn to find a gap or an end: throw to a receiver behind a wall of three. A throw over their heads does not count.",
        setup: "You are the thrower. Your receiver stands 10 metres away, behind a wall of three defenders 5 metres from you.",
        steps: &[
            "Find your receiver: she moves to a gap in the wall.",
            "Fake one way to make the middle player step across.",
            "Throw through the gap the middle player leaves, or round an end of the wall. Use a low or curved throw.",
            "A catch through a gap, or round an end, counts and closes the wall. A throw over the wall players' heads is caught but does not count: Over the wall.",
            "The rep ends on a catch, a block or the ground. A block spreads the wall wider.",
        ],
        look: &[
            "The middle player stepping across when you fake.",
            "The widest gap, or an end, where the receiver is going.",
            "The height of the disc as it crosses the wall's line: high means over.",
        ],
        mistake: "A hammer lob over the wall. It is caught but scores nothing. Fix: throw a low backhand or forehand, or curve it round the end.",
        score: "A catch through a gap or round an end is a hit and closes the wall. Aim to close it to its narrowest, 1.5 metres.",
        extra: "A low or curved throw goes through or round: a hammer lob goes over.",
    },
    Card {
        id: "trap", title: "The sideline trap", role: Role::Defend,
        blurb: "Learn how three defenders trap the disc on a sideline, so it gains no ground upfield and cannot swing back across.",
        setup: "You are one of three defenders. Three handlers, the computer's, start with the disc near a sideline.",
        steps: &[
            "When the disc reaches a sideline, the two of you nearest it cut off the line: one up the line, one the lane inside it.",
            "The one furthest away comes across to mark, and cuts off the swing back on her way.",
            "Stand between the disc and the open field: no throw down the line.",
            "The rep ends when the disc is stopped, when they gain ground, or after 25 seconds.",
        ],
        look: &[
            "The handler with the disc pinned to the line, with no throw into the field.",
            "Your team-mates cutting off the line and the swing back.",
            "When the disc leaves the line, the three of you cut across the middle instead of chasing it.",
        ],
        mistake: "All three on the disc, leaving a gap on the line. Fix: the two nearest take the line, the far one comes across to mark.",
        score: "HELD (a hit): no ground gained in 25 seconds. GROUND (a miss): the disc was caught 8 metres or more up the field.",
        extra: "",
    },
    Card {
        id: "trap_o", title: "Out of the trap", role: Role::Throw,
        blurb: "Learn to escape a sideline trap: dump the disc back and across, or gain ground, before the three defenders close.",
        setup: "You are one of three handlers with the disc on a sideline. Three defenders, the computer's, trap you there.",
        steps: &[
            "Keep a team-mate a short throw away, back or across: the dump.",
            "Throw it away from the line at once. Do not hold it.",
            "Swing it again before the defenders close.",
            "Gain 8 metres up the field, or get it off the sideline and across. The rep also ends when the disc is stopped, or after 25 seconds.",
        ],
        look: &[
            "The defenders running after the disc, with a gap opening behind them.",
            "The handler who has just caught: is she free, or is the cup already on her?",
            "The longer you hold, the closer the trap.",
        ],
        mistake: "Holding the disc on the line. Fix: dump it back and across at once. Width beats force.",
        score: "GROUND (a hit): caught 8 metres or more up the field. THE FULL WIDTH (a hit): off the sideline and across the field. HELD (a miss): no ground in 25 seconds.",
        extra: "",
    },
    Card {
        id: "lanes", title: "In the lanes", role: Role::Defend,
        blurb: "Learn to mark the thrower and use your team-mates in the lanes, so the disc never gets ahead of you.",
        setup: "You are the mark on the thrower. Two team-mates stand in the lanes in front of the disc. Three handlers are the computer's.",
        steps: &[
            "Put your body between the disc and the lane up the line.",
            "Force the throw toward the side where a team-mate waits in a lane.",
            "If a handler catches a cut up the line, the nearest of you follows her as the mark. The others reset in the lanes.",
            "A handler who runs ahead of the disc and stays there: the lane defender nearest takes her until she drops back behind the mark.",
            "The rep ends when the disc is stopped, when they gain ground, or after 25 seconds.",
        ],
        look: &[
            "Your feet move first: where you stand decides which throws are possible.",
            "Your team-mates stay between the disc and the lane in front of it.",
            "A handler left ahead of the disc, with nobody on her.",
        ],
        mistake: "Everybody watches only the disc, so a cutter slips by. Fix: look at the disc and the handler, and call who follows.",
        score: "HELD (a hit): no ground gained in 25 seconds. GROUND (a miss): they caught it 8 metres or more up the field.",
        extra: "",
    },
    Card {
        id: "lanes_o", title: "Up the line", role: Role::Throw,
        blurb: "Learn to gain ground against a mark and two lane defenders by swinging the disc fast and cutting up the line.",
        setup: "You are one of three handlers. A mark is on the thrower and two defenders stand in the lanes in front.",
        steps: &[
            "Swing the disc quickly to the open side.",
            "Run up the line behind the disc, ahead of the lane defenders.",
            "Throw to the handler who is ahead of the lane defenders.",
            "The rep ends when you gain 8 metres, when the disc is stopped, or after 25 seconds.",
        ],
        look: &[
            "The lane defenders turn to watch the disc, so a cutter slips by.",
            "The mark's feet: if she steps to cover one throw, another is open.",
            "One defender follows your forward cut, so the others have to reset.",
        ],
        mistake: "Throwing into a lane defender. Fix: swing first. The open side opens up.",
        score: "GROUND (a hit): you caught it 8 metres or more upfield. HELD (a miss): no ground in 25 seconds.",
        extra: "",
    },
    Card {
        id: "pepper", title: "The peppermill", role: Role::Throw,
        blurb: "Learn to read two cutters in turn: let the first cuts go, then hit the one coming back under or going away.",
        setup: "You are the thrower with the disc. Two cutters, your team-mates, run a pattern in front of you. Three defenders, the computer's, guard them.",
        steps: &[
            "Wait. The first cuts are not for you.",
            "Watch the cutters turn: one comes back under, one goes away.",
            "Throw to the one coming back under, as she turns to the disc.",
            "Then she throws on to the one going away. The rep ends after the continuation throw, when the pattern runs through, or when the disc is stopped.",
        ],
        look: &[
            "The second cutter waits until the first has cleared.",
            "The cutter still running toward you is the open one.",
            "Both cutters turn as the first throw is made.",
        ],
        mistake: "Throwing at the first cut, before the pattern has worked. Fix: wait one beat after the cut starts.",
        score: "AND ON (a hit): the continuation throw was made. NOT COUNTED: you threw before the cuts that follow.",
        extra: "Pick each cutter as she turns to the disc.",
    },
    Card {
        id: "triangle", title: "Triangle cuts", role: Role::Throw,
        blurb: "Learn to run a chain of options: three cutters cut one after another, and every catch is followed by a throw on.",
        setup: "You are the thrower with the disc. Your team-mates run the triangle pattern in front of you. Three defenders, the computer's, guard them.",
        steps: &[
            "Look at the first cutter as she goes away.",
            "If she is covered, she turns under on the open side while the second goes away.",
            "Throw to the cutter who has lost her defender.",
            "She throws on. The rep ends when the pattern has run its course, or when the disc is stopped.",
        ],
        look: &[
            "Each cutter clears the lane after her cut, so the next can use it.",
            "The cutters keep their shape and do not bunch.",
            "The cutter who has just lost her defender, not the one nearest.",
        ],
        mistake: "Throwing to the nearest runner. Fix: look for the cutter who has lost her defender.",
        score: "AND ON (a hit): the throw on was made. NOT COUNTED: the throw was made before the cuts that follow.",
        extra: "Pick each cutter as she turns to the disc.",
    },
    Card {
        id: "gates", title: "Gates", role: Role::Defend,
        blurb: "Learn to hold three handlers off with two defenders: pick the biggest threat and cut off the forward pass until the third defender arrives.",
        setup: "You are one of two defenders. Three handlers, the computer's, start with the disc. A third defender, your team-mate, joins when the disc reaches halfway.",
        steps: &[
            "Stand apart, so the handlers cannot throw through between you.",
            "Cut off the easy forward pass first, the hard one second.",
            "Call who takes whom.",
            "When the third defender joins at halfway, she picks up the free player. The rep ends when the disc is stopped, when it is caught over the line, or after 40 seconds.",
        ],
        look: &[
            "The handler who is furthest ahead is the biggest threat.",
            "A handler left free: tell your team-mate.",
            "The third defender arrives and picks up the free player.",
        ],
        mistake: "Two defenders on the disc. Fix: one marks, one drops back to cover the lane.",
        score: "HELD (a hit): no finish in 40 seconds. OVER THE LINE (a miss): a handler caught it past the finish. A turnover is a hit.",
        extra: "",
    },
    Card {
        id: "gates_o", title: "Through the gates", role: Role::Throw,
        blurb: "Learn to keep the disc flowing while defenders are catching up: get it over the finish before the third defender is set.",
        setup: "You are one of three handlers. Two defenders, the computer's, stand ahead of you. A third joins once the disc is past halfway.",
        steps: &[
            "Pass and move at once. Do not wait to see the catch.",
            "Angle your run to keep a lane open, and keep width.",
            "Throw to the free handler while there are only two defenders.",
            "The rep ends when the disc is caught over the line, when it is stopped, or after 40 seconds.",
        ],
        look: &[
            "The two defenders both on one handler: the third is free.",
            "The distance to halfway: the third defender joins there.",
            "A handler who stops after a pass lets the defenders catch up.",
        ],
        mistake: "Stopping after a pass, or clustering. Fix: run to a new lane as the disc leaves your hand.",
        score: "OVER THE LINE (a hit): a handler caught it past the finish. The result line shows the time it took.",
        extra: "",
    },
    Card {
        id: "box3", title: "Three boxes", role: Role::Defend,
        blurb: "Learn to defend as a unit while held to a box: rank the threats, slow the nearest one and hand over as the disc moves.",
        setup: "You are one of three defenders. Each of you must stay inside your own box on the field. Three handlers are the computer's.",
        steps: &[
            "Stay inside your box.",
            "Rank the threats: stop the easy pass first.",
            "Hand over to the next box as the disc moves, and call it.",
            "The rep ends when the disc is stopped, when it is caught over the line, or after 40 seconds.",
        ],
        look: &[
            "The three of you shift together as the disc moves.",
            "A box left uncovered when the disc comes in.",
            "Everyone's eyes on both the disc and her own handler.",
        ],
        mistake: "Two defenders on one attacker. Fix: say who has which threat before the disc moves.",
        score: "HELD (a hit): no finish in 40 seconds. OVER THE LINE (a miss): they caught it past the finish. A turnover is a hit.",
        extra: "",
    },
    Card {
        id: "box3_o", title: "Past the boxes", role: Role::Throw,
        blurb: "Learn to beat defenders who each guard one box: put the disc where two boxes meet and get it over the finish.",
        setup: "You are one of three handlers. Three defenders, the computer's, each stay inside a box between you and the finish.",
        steps: &[
            "Spread out, so each handler is near a different box.",
            "Find where two boxes meet.",
            "Throw there: one defender cannot cover both.",
            "The rep ends when the disc is caught over the line, when it is stopped, or after 40 seconds.",
        ],
        look: &[
            "A defender who cannot leave her box.",
            "Two defenders both on one handler.",
            "The open space between the boxes.",
        ],
        mistake: "Throwing into a box where a defender is waiting. Fix: swing the disc to the next box and look again.",
        score: "OVER THE LINE (a hit): a handler caught it past the finish. The result line shows the time it took.",
        extra: "",
    },
    Card {
        id: "cupmove", title: "Cup movement", role: Role::Defend,
        blurb: "Learn to move the cup together: when the disc escapes the sideline trap, shift across, deny the middle, then close in again.",
        setup: "You are one of the zone defenders. The handlers, the computer's, have the disc trapped on a sideline.",
        steps: &[
            "Trap the disc on the line with the cup.",
            "When it gets out, move across with the other two. Do not chase it.",
            "Deny the middle first. The downfield defenders shift to the newly exposed side.",
            "When the disc stops, close in again. The rep ends on a goal, a turnover, or after 45 seconds.",
        ],
        look: &[
            "The three cup players move together, as one.",
            "The middle stays closed as the disc swings.",
            "A gap in the middle means someone chased the disc.",
        ],
        mistake: "A cup member running after the disc. Fix: the disc is faster than you. Move to where it will go.",
        score: "HELD (a hit): no goal in 45 seconds. GOAL (a miss): they scored. The result line gives the tally.",
        extra: "",
    },
    Card {
        id: "cupmove_o", title: "Out of the trap, against a zone", role: Role::Throw,
        blurb: "Learn to escape a trap against a zone and keep the disc moving, so you are not trapped again.",
        setup: "You are a handler with the disc trapped on a sideline. The zone defenders are the computer's.",
        steps: &[
            "Break the disc round to a second handler.",
            "Swing it again, to the side the cup has just left.",
            "Keep width, and look for the pop in the middle.",
            "Score. The rep ends on a goal, a turnover, or after 45 seconds.",
        ],
        look: &[
            "The cup moves across toward the middle instead of chasing.",
            "The downfield defenders shift late: that side is open.",
            "When the disc stops, the cup closes in. Do not stay.",
        ],
        mistake: "Holding the disc too long, or throwing into the cup. Fix: swing it, before the cup can move back.",
        score: "GOAL (a hit): your team scored. HELD (a miss): no goal in 45 seconds. The result line gives the tally.",
        extra: "",
    },
    Card {
        id: "wzone", title: "The whole zone game", role: Role::Throw,
        blurb: "Learn to play a full zone game, seven a side, in your role: after a turnover, wait until their zone is set.",
        setup: "You play with a team of seven against seven. Both teams play a zone.",
        steps: &[
            "After a turnover, wait until their zone is set. Then attack.",
            "Stay in your role: handlers, poppers, wings.",
            "Keep the disc moving across the field, and keep width.",
            "Score. The rep ends on a goal. After a turnover the play goes on with the other team.",
        ],
        look: &[
            "The defenders move to contain, not to chase.",
            "A deep defender who deters the long throw.",
            "Poppers too close to the disc, or wings too deep.",
        ],
        mistake: "Poppers too close to the thrower, and wings too deep. Fix: stay in role, and keep your distance.",
        score: "GOAL: the result line names who scored and who threw it. Count the goals you score.",
        extra: "",
    },
    Card {
        id: "walk_def", title: "Walking, defence", role: Role::Defend,
        blurb: "Learn to keep both the receiver and the thrower in sight, as a defender sees them with her own eyes.",
        setup: "You are the defender, and the view is your own eyes. The receiver starts 3 to 8 metres in front of the thrower and walks slowly, trying to get behind you. The thrower holds the disc.",
        steps: &[
            "Stand so the thrower and the receiver are both in front of you, a little to each side.",
            "Keep both in sight. Do not turn your back on the thrower.",
            "As she walks, move so she is still in front of you.",
            "The rep ends when you have seen them both for 10 seconds, or when she catches the disc.",
        ],
        look: &[
            "Where you stand and which way you face decide what you see.",
            "She walks behind you and out of sight: you turned too far.",
            "You turned to her and the disc went into the space.",
        ],
        mistake: "Turning your head to the receiver and losing the thrower. Fix: take a step back, so both are in view.",
        score: "YOU SAW THEM BOTH (a hit): you kept both in sight for 10 seconds. CAUGHT (a miss): she walked behind you, or you turned to her and it went into the space.",
        extra: "Where you stand and which way you face decide what you see.",
    },
    Card {
        id: "deep_def", title: "Deep defence", role: Role::Defend,
        blurb: "Learn how far off your cutter the deep defender can stand: close to the thrower, and still able to get back and make the play.",
        setup: "You are the last defender, deep in the field. A thrower is far upfield, and a deep cutter, the computer's, is near you.",
        steps: &[
            "Stand as far off your cutter as you dare, to cut down the space.",
            "Read the throw early: start moving when the disc is released.",
            "Run at the angle that takes you to the disc.",
            "Jump to block it when it comes down. The rep ends when the disc is caught, blocked or hits the ground.",
        ],
        look: &[
            "You get to the disc in time, or you do not.",
            "Too close: she beats you deep. Too far: no pressure.",
            "Do not watch the thrower only.",
        ],
        mistake: "Standing too close and being beaten deep. Fix: step off a little, and start moving at release.",
        score: "The result line says how many metres off her you were as the disc went up, and your best (from how far off). Push in a little more each rep, and stop when she starts to beat you.",
        extra: "Jump to block the disc when it comes down.",
    },
    Card {
        id: "deep_cut", title: "Deep cut", role: Role::Cut,
        blurb: "Learn to beat a defender who plays in front of you: start short, turn sharply and go deep when you are ready.",
        setup: "You are the deep cutter. Your defender stands in front of you, between you and the thrower, who is upfield with the disc.",
        steps: &[
            "Take a short step toward the thrower.",
            "Turn sharply and run deep. Do not slow before the turn.",
            "Look back over your shoulder for the throw.",
            "The rep ends when you catch it, when it is blocked, or when it hits the ground.",
        ],
        look: &[
            "Her defender stays between you and the thrower, some metres off.",
            "A sharp turn gains you metres on her.",
            "The throw is released as you go.",
        ],
        mistake: "A curved turn, or a slow first step, which tells the defender what is coming. Fix: sell the short cut, then change direction sharply.",
        score: "CAUGHT deep (a hit): the result line says how many metres off you her defender was as the disc went up. More is better.",
        extra: "",
    },
];

pub fn card_for(id: &str) -> Option<&'static Card> {
    let id = id.strip_prefix("p2_").or_else(|| id.strip_prefix("p_")).unwrap_or(id);
    CARDS.iter().find(|c| c.id == id)
}

impl Card {
    pub fn keys(&self, keyboard: bool) -> String {
        let base = match (self.role, keyboard) {
            (Role::Throw, true) => THROW_KBD,
            (Role::Throw, false) => THROW_PAD,
            (Role::Defend, true) => DEFEND_KBD,
            (Role::Defend, false) => DEFEND_PAD,
            (Role::Cut, true) => CUT_KBD,
            (Role::Cut, false) => CUT_PAD,
        };
        if self.extra.is_empty() { base.to_string() } else { format!("{} {}", base, self.extra) }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Title,
    Head,
    Body,
    Dim,
}

pub struct Op {
    pub y: f32,
    pub fs: f32,
    pub text: String,
    pub kind: Kind,
}

pub struct Layout {
    pub h: f32,
    pub ops: Vec<Op>,
    pub fs: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Where {
    Dialog,
    Play,
}

impl Where {
    pub fn footer(self, page: usize, kind: InputKind) -> String {
        let turn = match (self, page + 1 < PAGES) {
            (Where::Dialog, _) => format!("{} turns the page.", hints::hint(&TURN, kind)),
            (Where::Play, true) => format!("{} shows page 2.", hints::hint(&CARD, kind)),
            (Where::Play, false) => format!("{} hides this card.", hints::hint(&CARD, kind)),
        };
        let sheet = SHEET.on(kind).map(|k| format!(" {k} shows every command.")).unwrap_or_default();
        format!("Page {} of {}. {}{}", page + 1, PAGES, turn, sheet)
    }
}

pub const MIN_FS: f32 = 12.0;

pub fn sections(card: &Card, keyboard: bool, page: usize) -> Vec<(&'static str, Vec<String>)> {
    let steps: Vec<String> = card.steps.iter().enumerate().map(|(i, s)| format!("{}. {}", i + 1, s)).collect();
    let look: Vec<String> = card.look.iter().map(|s| format!("- {}", s)).collect();
    if page == 0 {
        vec![
            ("What this teaches", vec![card.blurb.to_string()]),
            ("Set-up", vec![card.setup.to_string()]),
            ("What to do", steps),
            ("Controls", vec![card.keys(keyboard)]),
        ]
    } else {
        vec![
            ("What to look for", look),
            ("A common mistake", vec![card.mistake.to_string()]),
            ("How you did", vec![card.score.to_string(), next_line(InputKind::of_pad(!keyboard))]),
        ]
    }
}

pub fn layout(card: &Card, keyboard: bool, page: usize, at: Where, w: f32, hmax: f32, wrap: &mut dyn FnMut(&str, f32, f32) -> Vec<String>) -> (Layout, bool) {
    let page = page.min(PAGES - 1);
    let secs = sections(card, keyboard, page);
    let foot = at.footer(page, InputKind::of_pad(!keyboard));
    let mut fs = 16.0f32;
    loop {
        let mut ops = vec![];
        let mut y = 0.0f32;
        let tfs = fs + 6.0;
        y += tfs;
        ops.push(Op { y, fs: tfs, text: card.title.to_string(), kind: Kind::Title });
        y += 6.0;
        for (head, lines) in secs.iter() {
            y += fs + 4.0;
            ops.push(Op { y, fs: fs - 2.0, text: head.to_uppercase(), kind: Kind::Head });
            for body in lines {
                for line in wrap(body, w, fs) {
                    y += fs + 3.0;
                    ops.push(Op { y, fs, text: line, kind: Kind::Body });
                }
            }
            y += 3.0;
        }
        y += fs + 6.0;
        for line in wrap(&foot, w, fs - 2.0) {
            ops.push(Op { y, fs: fs - 2.0, text: line, kind: Kind::Dim });
            y += fs + 1.0;
        }
        y += 4.0;
        if y <= hmax || fs <= MIN_FS {
            return (Layout { h: y, ops, fs }, y <= hmax);
        }
        fs -= 1.0;
    }
}

fn ink(k: Kind) -> bevy::prelude::Color {
    use bevy::prelude::Color;
    match k {
        Kind::Title => Color::srgb(1.0, 0.9, 0.5),
        Kind::Head => Color::srgb(0.55, 0.9, 0.6),
        Kind::Body => Color::srgb(0.92, 0.94, 0.98),
        Kind::Dim => Color::srgb(0.65, 0.68, 0.72),
    }
}

pub const RIGHT_MARGIN: f32 = 18.0;

pub fn draw_ui(cv: &mut crate::ui::canvas::Canvas, x: f32, y: f32, w: f32, hmax: f32, card: &Card, keyboard: bool, page: usize) -> bool {
    use crate::ui::canvas::{measure, Align};
    use bevy::prelude::Color;
    let pad = 16.0;
    let mut wrap = |t: &str, w: f32, fs: f32| -> Vec<String> { wrap_with(t, w, fs, &mut |s, f| measure(s, f)) };
    let (l, fits) = layout(card, keyboard, page, Where::Dialog, w - 2.0 * pad - RIGHT_MARGIN, hmax - 2.0 * pad, &mut wrap);
    let h = l.h + 2.0 * pad;
    cv.rect(x, y, w, h, Color::srgba(0.04, 0.08, 0.06, 0.92));
    cv.frame(x, y, w, h, Color::srgba(1.0, 0.85, 0.4, 0.8), 2.0);
    for op in &l.ops {
        cv.fit(x + pad, y + pad + op.y, &op.text, Align::Left, w - 2.0 * pad, op.fs, ink(op.kind));
    }
    fits
}

pub fn draw_play(cv: &mut crate::canvas::Canvas, at: bevy::prelude::Vec2, w: f32, hmax: f32, card: &Card, keyboard: bool, page: usize) {
    use crate::canvas::Align;
    use bevy::prelude::{Color, Vec2};
    let pad = 16.0;
    let mut wrap = |t: &str, w: f32, fs: f32| -> Vec<String> { cv.wrap(t, w, fs) };
    let (l, _) = layout(card, keyboard, page, Where::Play, w - 2.0 * pad - RIGHT_MARGIN, hmax - 2.0 * pad, &mut wrap);
    let h = l.h + 2.0 * pad;
    cv.rect(at, Vec2::new(w, h), Color::srgba(0.04, 0.08, 0.06, 0.95));
    cv.rect_outline(at, Vec2::new(w, h), Color::srgba(1.0, 0.85, 0.4, 0.8), 2.0);
    for op in &l.ops {
        cv.fit(at + Vec2::new(pad, pad + op.y), &op.text, Align::Left, w - 2.0 * pad, op.fs as i32, ink(op.kind));
    }
}

pub fn wrap_with(t: &str, w: f32, fs: f32, measure: &mut dyn FnMut(&str, f32) -> f32) -> Vec<String> {
    let mut lines = vec![];
    let mut line = String::new();
    for word in t.split(' ').filter(|x| !x.is_empty()) {
        let tryl = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
        if !line.is_empty() && measure(&tryl, fs) > w {
            lines.push(std::mem::take(&mut line));
            line = word.to_string();
        } else {
            line = tryl;
        }
    }
    lines.push(line);
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use vu_sim::match_::consts::SMALL_DRILLS;

    fn rough(t: &str, w: f32, fs: f32) -> Vec<String> {
        wrap_with(t, w, fs, &mut |s, f| s.chars().count() as f32 * f * 0.52)
    }

    fn all_text(c: &Card) -> String {
        let mut s = format!("{} {} {} {} {} {}", c.title, c.blurb, c.setup, c.mistake, c.score, c.extra);
        for x in c.steps.iter().chain(c.look.iter()) {
            s.push(' ');
            s.push_str(x);
        }
        s
    }

    #[test]
    fn every_small_drill_has_exactly_one_card() {
        for k in SMALL_DRILLS {
            assert_eq!(CARDS.iter().filter(|c| c.id == k).count(), 1, "{k}");
        }
        assert_eq!(CARDS.len(), SMALL_DRILLS.len());
        assert!(card_for("p_wall").is_some() && card_for("p2_wall_throw").is_some() && card_for("p_game4").is_none());
    }

    #[test]
    fn no_card_is_empty_and_each_has_the_sections_asked_for() {
        for c in CARDS {
            assert!(!c.title.is_empty() && !c.setup.is_empty() && !c.mistake.is_empty() && !c.score.is_empty(), "{}", c.id);
            assert!((3..=5).contains(&c.steps.len()), "{}: {} steps", c.id, c.steps.len());
            assert!((2..=4).contains(&c.look.len()), "{}: {} look-fors", c.id, c.look.len());
            assert!(c.mistake.contains("Fix:"), "{}: the mistake names its fix", c.id);
            assert!(c.steps.iter().chain(c.look.iter()).all(|s| s.len() > 8), "{}", c.id);
            for page in 0..PAGES {
                let secs = sections(c, true, page);
                assert!(secs.iter().all(|(_, l)| l.iter().all(|x| !x.trim().is_empty())), "{} page {}", c.id, page);
            }
        }
    }

    #[test]
    fn the_list_description_is_the_purpose_line_and_fits_two_lines() {
        for c in CARDS {
            assert!(c.blurb.starts_with("Learn "), "{}: a purpose line, 'Learn ...'", c.id);
            let lines = wrap_with(c.blurb, 540.0, 14.0, &mut |s, f| s.chars().count() as f32 * f * 0.55);
            assert!(lines.len() <= 2, "{}: {} lines", c.id, lines.len());
        }
    }

    #[test]
    fn a_card_fits_every_page_at_the_smallest_window_and_the_biggest_text() {
        for c in CARDS {
            for kbd in [true, false] {
                for page in 0..PAGES {
                    for at in [Where::Dialog, Where::Play] {
                        let mut wrap = |t: &str, w: f32, fs: f32| rough(t, w, fs);
                        let (l, fits) = layout(c, kbd, page, at, 360.0 - 32.0 - RIGHT_MARGIN, 620.0 - 32.0, &mut wrap);
                        assert!(fits, "{} page {} does not fit (needs {}, text {})", c.id, page, l.h, l.fs);
                        assert!(l.fs >= MIN_FS);
                    }
                }
            }
        }
    }

    #[test]
    fn a_roomy_window_keeps_the_full_text_size() {
        for c in CARDS {
            for page in 0..PAGES {
                let mut wrap = |t: &str, w: f32, fs: f32| rough(t, w, fs);
                let (l, fits) = layout(c, true, page, Where::Dialog, 960.0 - 32.0 - RIGHT_MARGIN, 860.0 - 32.0, &mut wrap);
                assert!(fits && l.fs >= 16.0, "{} page {}: text {}", c.id, page, l.fs);
            }
        }
    }

    #[test]
    fn the_control_hints_are_kept() {
        for c in CARDS {
            let k = c.keys(true);
            let p = c.keys(false);
            match c.role {
                Role::Throw => assert!(k.contains("1 backhand") && p.contains("D-pad"), "{}", c.id),
                Role::Defend => assert!(k.contains("9: jump") && p.contains("RT: jump"), "{}", c.id),
                Role::Cut => assert!(k.contains("run") && p.contains("run"), "{}", c.id),
            }
            assert!(sections(c, true, 0).iter().any(|(h, _)| *h == "Controls"), "{}", c.id);
        }
    }

    #[test]
    fn plain_wording_and_metres() {
        for c in CARDS {
            let t = all_text(c).to_lowercase();
            for bad in ["frisbee", "http", "www", " yard", " foot "] {
                assert!(!t.contains(bad), "{}: '{}'", c.id, bad);
            }
        }
    }

    #[test]
    fn the_card_text_keeps_a_right_margin_and_the_wall_card_says_the_receiver() {
        assert!(RIGHT_MARGIN >= 12.0, "text wraps clear of the panel's right edge");
        let c = card_for("wall").unwrap();
        assert!(c.setup.contains("receiver is 10 metres") && !c.setup.contains("her receiver"));
        let seen = std::cell::Cell::new(0.0f32);
        let mut wrap = |t: &str, w: f32, _fs: f32| -> Vec<String> {
            seen.set(w);
            vec![t.to_string()]
        };
        let (pw, pad) = (960.0f32, 16.0f32);
        let _ = layout(c, false, 0, Where::Dialog, pw - 2.0 * pad - RIGHT_MARGIN, 600.0, &mut wrap);
        assert!(seen.get() <= pw - 2.0 * pad - RIGHT_MARGIN + 1e-3 && seen.get() < pw - 2.0 * pad);
    }

    #[test]
    fn the_wall_cards_say_over_the_wall_does_not_count() {
        for id in ["wall", "wall_throw"] {
            let c = card_for(id).unwrap();
            let steps = c.steps.join(" ");
            assert!(steps.contains("Over the wall") && steps.contains("does not count"), "{id}");
            assert!(c.blurb.contains("does not count"), "{id}");
            assert!(steps.contains("through a gap") && steps.contains("round an end"), "{id}");
        }
    }

    #[test]
    fn the_numbers_match_the_games_rules() {
        let get = |id: &str| all_text(card_for(id).unwrap());
        for id in ["trap", "trap_o", "lanes", "lanes_o"] {
            assert!(get(id).contains("25 seconds") && get(id).contains("8 metres"), "{id}");
        }
        for id in ["gates", "gates_o", "box3", "box3_o"] {
            assert!(get(id).contains("40 seconds"), "{id}");
        }
        for id in ["cup_pop", "cup_def"] {
            assert!(get(id).contains("20 seconds"), "{id}");
        }
        for id in ["cupmove", "cupmove_o"] {
            assert!(get(id).contains("45 seconds"), "{id}");
        }
        assert!(get("walk_def").contains("10 seconds"));
        let at = vu_sim::match_::consts::WALK_AT;
        assert!(get("walk_def").contains(&format!("{:.0} to {:.0} metres", at[0], at[1])));
        assert!(get("trap").contains("furthest away comes across to mark"));
        assert!(get("wall").contains("5 metres") && get("wall").contains("10 metres") && get("wall").contains("3 metres"));
    }

    #[test]
    fn the_footer_says_how_to_turn_the_page() {
        let (k, p) = (InputKind::KeyboardMouse, InputKind::Pad);
        assert!(Where::Dialog.footer(0, k).contains("Tab") && Where::Dialog.footer(0, p).contains("LB or RB"));
        assert!(Where::Play.footer(0, k).contains("F1") && Where::Play.footer(0, p).contains("Back") && Where::Play.footer(0, k).contains("page 2"));
        assert!(Where::Play.footer(1, k).contains("hides"));
        for w in [Where::Dialog, Where::Play] {
            for page in 0..PAGES {
                hints::terms::assert_for(k, "card footer", &w.footer(page, k));
                hints::terms::assert_for(p, "card footer", &w.footer(page, p));
            }
        }
        assert_eq!(PAGES, 2);
    }
}
