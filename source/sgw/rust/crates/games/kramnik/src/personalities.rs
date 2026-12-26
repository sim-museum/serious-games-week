// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use indexmap::IndexMap;
use crate::pyrandom::PyRandom;
use std::path::Path;

pub const TERMS: [&str; 5] = ["Centre", "Mobility", "KingSafety", "PassedPawns", "PawnWeakness"];
pub const PIECES: [&str; 5] = ["Queen", "Rook", "Bishop", "Knight", "Pawn"];
pub const BASE: [i32; 5] = [90, 50, 30, 30, 10];

pub const LADDER: [(i32, i32); 16] = [
    (16, 1163), (64, 1272), (128, 1493), (181, 1597), (256, 1691), (362, 1766), (1024, 1983), (1448, 2090),
    (2048, 2160), (2896, 2350), (4096, 2497), (5793, 2656), (8192, 2702), (11585, 2872), (16384, 2962), (65536, 3300),
];
pub const FLOOR: i32 = LADDER[0].1;
pub const BLUNDER_LADDER: [(f64, i32); 8] =
    [(0.0, 1163), (0.05, 992), (0.10, 920), (0.20, 758), (0.35, 499), (0.50, 226), (0.75, -87), (1.0, -327)];
pub const NOISE_LADDER: [(i32, i32); 8] =
    [(0, 1163), (100, 1146), (200, 1106), (400, 1042), (775, 936), (1500, 753), (3000, 451), (6000, 232)];
pub const NOISE_TOP_UP: [(f64, i32); 5] = [(0.0, 232), (0.15, 69), (0.35, -76), (0.6, -211), (1.0, -401)];
pub const STYLE_COST: [f64; 5] = [0.0, 46.4, 21.9, 0.0, 11.0];
pub const KANSAS_COST: f64 = 1.3;
pub const LEELA_LEVELS: [(i32, f64); 4] = [(1910, 0.3), (1650, 0.5), (1370, 0.6), (1150, 0.7)];
pub const MAIA_MEASURED: [(i32, i32); 5] = [(1100, 1219), (1300, 1385), (1500, 1483), (1700, 1477), (1900, 1484)];
pub const MAIA_1900_NODES: i32 = 16;
pub const BEST_NET: &str = "kramnik-sp1.pb.gz";
pub const T40_NET: &str = "kramnik-t40a1.pb.gz";

pub fn py_round(x: f64) -> i64 {
    x.round_ties_even() as i64
}

pub fn py_round3(x: f64) -> f64 {
    format!("{:.3}", x).parse().unwrap()
}

fn down(ladder: &[(f64, i32)], rating: f64) -> f64 {
    for w in ladder.windows(2) {
        let ((k0, r0), (k1, r1)) = (w[0], w[1]);
        if rating >= r1 as f64 {
            return k0 + (k1 - k0) * (r0 as f64 - rating) / ((r0 - r1).max(1) as f64);
        }
    }
    ladder[ladder.len() - 1].0
}

pub fn noise_for(rating: f64) -> (i32, f64) {
    if rating >= FLOOR as f64 {
        return (0, 0.0);
    }
    if rating >= NOISE_LADDER[7].1 as f64 {
        let l: Vec<(f64, i32)> = NOISE_LADDER.iter().map(|&(k, r)| (k as f64, r)).collect();
        return (py_round(down(&l, rating)) as i32, 0.0);
    }
    (NOISE_LADDER[7].0, py_round3(down(&NOISE_TOP_UP, rating)))
}

pub fn blunder_for(rating: f64) -> f64 {
    if rating >= FLOOR as f64 {
        return 0.0;
    }
    for w in BLUNDER_LADDER.windows(2) {
        let ((p0, r0), (p1, r1)) = (w[0], w[1]);
        if rating >= r1 as f64 {
            return p0 + (p1 - p0) * (r0 as f64 - rating) / ((r0 - r1).max(1) as f64);
        }
    }
    BLUNDER_LADDER[7].0
}

pub fn level_for(rating: f64) -> (i64, f64) {
    if rating <= FLOOR as f64 {
        return (LADDER[0].0 as i64, noise_for(rating).0 as f64);
    }
    for w in LADDER.windows(2) {
        let ((n0, r0), (n1, r1)) = (w[0], w[1]);
        if rating <= r1 as f64 {
            let t = (rating - r0 as f64) / ((r1 - r0).max(1) as f64);
            return (py_round(n0 as f64 * (n1 as f64 / n0 as f64).powf(t)), 0.0);
        }
    }
    (LADDER[15].0 as i64, 0.0)
}

pub fn engine_elo(rating: i32) -> i32 {
    rating
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngineKind {
    Fsf,
    Leela,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Personality {
    pub name: String,
    pub rating: i32,
    pub style: String,
    pub bio: String,
    pub strength: i32,
    pub randomness: i32,
    pub max_depth: i32,
    pub contempt: i32,
    pub attack: i32,
    pub trade: i32,
    pub balance: i32,
    pub trade_down: bool,
    pub positional: [(i32, i32); 5],
    pub material: [(i32, i32); 5],
    pub book: String,
    pub source: String,
    pub engine: EngineKind,
    pub net: String,
    pub nodes: i32,
    pub net_name: String,
    pub blunder: f64,
    pub noise: i32,
    pub compensate: bool,
    pub kansas: i32,
    pub motif: String,
    pub adjust: i32,
    pub reach: i32,
    pub look: i32,
    pub self_capture: i32,
    pub self_capture_sac: i32,
}

pub const LOOK_MARGIN: f64 = 150.0;
pub const LOOK_PLIES: i32 = 2;

pub fn default_positional() -> [(i32, i32); 5] {
    [(100, 100); 5]
}

pub fn default_material() -> [(i32, i32); 5] {
    let mut m = [(0, 0); 5];
    for i in 0..5 {
        m[i] = (BASE[i], BASE[i]);
    }
    m
}

impl Personality {
    pub fn new(name: &str, rating: i32, style: &str) -> Personality {
        Personality {
            name: name.into(),
            rating,
            style: style.into(),
            bio: String::new(),
            strength: 100,
            randomness: 0,
            max_depth: 99,
            contempt: 0,
            attack: 0,
            trade: 0,
            balance: 0,
            trade_down: false,
            positional: default_positional(),
            material: default_material(),
            book: String::new(),
            source: "Kramnik chess".into(),
            engine: EngineKind::Fsf,
            net: String::new(),
            nodes: 0,
            net_name: String::new(),
            blunder: -1.0,
            noise: -1,
            compensate: true,
            kansas: 0,
            motif: String::new(),
            adjust: 0,
            reach: 0,
            look: 0,
            self_capture: 0,
            self_capture_sac: 0,
        }
    }

    pub fn weights(&self) -> ([(i64, i64); 5], [(i64, i64); 5]) {
        let b = (self.balance.clamp(-100, 100) + 100) as f64 / 2.0 + 25.0;
        let clip = |x: f64| py_round(x).clamp(0, 400);
        let mut pos = [(0, 0); 5];
        let mut mat = [(0, 0); 5];
        for i in 0..5 {
            let (o, p) = self.positional[i];
            pos[i] = (clip(o as f64 * 75.0 / (150.0 - b)), clip(p as f64 * 75.0 / (150.0 - b)));
            let (o, p) = self.material[i];
            let f = |v: i32| clip(v as f64 * 100.0 / BASE[i] as f64 * 75.0 / b);
            mat[i] = (f(o), f(p));
        }
        (pos, mat)
    }

    pub fn engine_options(&self) -> IndexMap<String, String> {
        let mut o = IndexMap::new();
        let (pos, mat) = self.weights();
        for (i, t) in TERMS.iter().enumerate() {
            o.insert(format!("CM {t} Own"), pos[i].0.to_string());
            o.insert(format!("CM {t} Opp"), pos[i].1.to_string());
        }
        for (i, p) in PIECES.iter().enumerate() {
            o.insert(format!("CM {p} Own"), mat[i].0.to_string());
            o.insert(format!("CM {p} Opp"), mat[i].1.to_string());
        }
        o.insert("CM Contempt".into(), self.contempt.clamp(-1000, 1000).to_string());
        o.insert("CM Attack".into(), self.attack.clamp(-100, 100).to_string());
        o.insert("CM Trade".into(), self.trade.clamp(-100, 100).to_string());
        o.insert("CM Trade Down".into(), if self.trade_down { "true" } else { "false" }.into());
        o.insert("CM Randomness".into(), self.total_randomness().to_string());
        o.insert("CM Noise".into(), self.search_noise().to_string());
        o.insert("UCI_LimitStrength".into(), "false".into());
        o
    }

    pub fn style_features(&self) -> [f64; 5] {
        let (pos, mat) = self.weights();
        let pos_s: i64 = pos.iter().map(|&(a, b)| (a - 100).abs() + (b - 100).abs()).sum();
        let mat_s: i64 = mat.iter().map(|&(a, b)| (a - 100).abs() + (b - 100).abs()).sum();
        [
            self.attack.abs() as f64 / 100.0,
            self.trade.abs() as f64 / 100.0,
            pos_s as f64 / 100.0,
            mat_s as f64 / 100.0,
            self.randomness.min(100) as f64 / 100.0,
        ]
    }

    pub fn style_cost(&self) -> f64 {
        let f = self.style_features();
        let mut s = 0.0;
        for i in 0..5 {
            s += STYLE_COST[i] * f[i];
        }
        s + KANSAS_COST * self.kansas as f64
    }

    pub fn effective_rating(&self) -> f64 {
        self.rating as f64 + if self.compensate { self.style_cost() } else { 0.0 } + self.adjust as f64
    }

    pub fn search_nodes(&self) -> i64 {
        if self.rating < 2850 { level_for(self.effective_rating()).0 } else { 0 }
    }

    pub fn total_randomness(&self) -> i32 {
        self.randomness.min(100)
    }

    pub fn search_noise(&self) -> i32 {
        if self.noise >= 0 { self.noise } else { noise_for(self.effective_rating()).0 }
    }

    pub fn blunder_rate(&self) -> f64 {
        if self.blunder >= 0.0 { self.blunder } else { noise_for(self.effective_rating()).1 }
    }
}

fn pos(over: &[(&str, (i32, i32))]) -> [(i32, i32); 5] {
    let mut p = default_positional();
    for (k, v) in over {
        p[TERMS.iter().position(|t| t == k).unwrap()] = *v;
    }
    p
}

fn mat(over: &[(&str, (i32, i32))]) -> [(i32, i32); 5] {
    let mut m = default_material();
    for (k, v) in over {
        m[PIECES.iter().position(|t| t == k).unwrap()] = *v;
    }
    m
}

pub fn roster_own() -> Vec<Personality> {
    let p = |name, rating, style| Personality::new(name, rating, style);
    vec![
        Personality { randomness: 30, material: mat(&[("Pawn", (10, 14))]), ..p("Ethan Wong", 800, "a beginner who grabs whatever is offered") },
        Personality { randomness: 15, attack: -30, positional: pos(&[("KingSafety", (140, 90))]), ..p("Morgan", 1150, "steady and careful; trades when in doubt") },
        Personality { randomness: 10, material: mat(&[("Bishop", (36, 30))]), positional: pos(&[("Mobility", (130, 100))]), ..p("Ines", 1400, "loves the bishop pair and open lines") },
        Personality { randomness: 8, attack: -20, material: mat(&[("Pawn", (11, 13))]), ..p("Tomas", 1650, "a pawn snatcher who defends what he took") },
        Personality { randomness: 6, attack: 40, contempt: 50, positional: pos(&[("KingSafety", (90, 140))]), ..p("Yara", 1900, "an attacker who goes for the king") },
        Personality { randomness: 4, contempt: 20, positional: pos(&[("Centre", (140, 110)), ("PawnWeakness", (120, 130))]), ..p("Lev", 2150, "positional; squeezes with space and structure") },
        Personality { randomness: 2, positional: pos(&[("PassedPawns", (150, 130))]), ..p("Odile", 2400, "a passed-pawn endgame specialist") },
        p("Lucas Novak", 2850, "full strength, no style, no mercy"),
    ]
}

fn spec(name: &str, rating: i32, style: &str, motif: &str, kansas: i32, bio: &str) -> Personality {
    Personality { motif: motif.into(), kansas, bio: bio.into(), ..Personality::new(name, rating, style) }
}

fn k6(fixed: i32, python: i32) -> i32 {
    if crate::fixes::on(crate::fixes::Fix::PersonaStrength) { fixed } else { python }
}

pub fn specialists() -> Vec<Personality> {
    vec![
        Personality { randomness: 20, adjust: -95, ..spec("Arjun Sandhu", 950, "a beginner whose king slips out of trouble through its own pieces", "escape", 60,
            "Arjun plays like any beginner, except for one habit: when his king is in danger it takes one of its own pieces \
to get out. Mates that would work in ordinary chess often fail against him.\n\
Watch for: a king that captures its own pawn or piece to escape a check.") },
        Personality { randomness: 10, attack: 40, positional: pos(&[("KingSafety", (100, 130))]), adjust: k6(60, 21), ..spec("Priya Gill", 1250, "opens files by taking her own pawns", "attack", 70,
            "Priya pushes a rook's pawn, then takes it with her own rook and swings the rook into the attack. In ordinary \
chess a closed file stays closed; against Priya it opens in one move.\n\
Watch for: Rxh-pawn or Qxh-pawn opening a file toward your king.") },
        Personality { randomness: k6(4, 8), positional: pos(&[("Mobility", (140, 100))]), adjust: k6(200, 0), ..spec("Daniel Park", 1500, "frees a buried piece by taking his own pawn", "activation", 70,
            "Daniel hates a bad piece. A bishop blocked by its own pawns, or a rook with no open file, takes a pawn of its \
own and is in play a move later. His positions look passive until they suddenly aren't.\n\
Watch for: a bishop or rook capturing its own pawn to reach a long diagonal or an open file.") },
        Personality { randomness: 6, attack: -30, positional: pos(&[("KingSafety", (130, 100))]), reach: 120, adjust: k6(80, 14), ..spec("Grace Liu", 1750, "a defender whose king walks through its own army", "escape,king-other,king-walk", 80,
            "Grace lets you attack. When the mate seems certain, her king takes its own rook or pawn and walks away, and \
your pieces are left on the wrong side of the board. Even in quiet positions her king takes its own pawns to \
step where it wants.\n\
Watch for: before you go for mate, check every square next to her king, including the ones her own men \
stand on.") },
        Personality { randomness: 4, attack: 30, adjust: k6(60, -138), ..spec("Owen MacLeod", 2000, "a tactician: self-captures with check, and material won straight back", "check", 80,
            "Owen's self-captures are never gifts. He takes his own piece to give check, uncover an attack or open a \
line, and wins the material back a move or two later.\n\
Watch for: discovered checks made by a pawn or piece taking one of its own.") },
        Personality { randomness: 2, positional: pos(&[("PassedPawns", (150, 130))]), reach: 60, adjust: k6(400, -102), ..spec("Simran Dhillon", 2250, "an endgame technician: her pieces reroute through their own men, her pawns promote through them",
            "promotion,king-walk,reposition", 80,
            "Simran's pieces take their own men to reach the squares they want: a bishop takes its own pawn to reach a \
diagonal, a knight its own pawn to reach an outpost. In the endgame her pawn on the seventh promotes by taking \
her own piece in front of it, and her king breaks into fortresses by taking its own blocking pawns.\n\
Watch for: a piece that could take one of her own men to land on a better square, and a piece placed in front \
of her own passed pawn.") },
        Personality { randomness: 2, contempt: 20, adjust: k6(400, -41), ..spec("Kevin Zhang", 2500, "plays ordinary-looking chess in which the threat of self-capture decides", "", 100,
            "Kevin seldom self-captures. He plays for positions where your natural move, the best one in ordinary chess, \
loses because of a self-capture you did not consider, by him or by you.\n\
Watch for: every move, ask what each side could take of its own.") },
        Personality { randomness: 1, contempt: 30, adjust: k6(450, -62), ..spec("Vivian Chen", 2600, "the strongest specialist: every motif, every threat", "", 100,
            "Vivian uses all of Kramnik chess: file openers, escapes, promotions through her own pieces and the quiet \
threats that decide most games between strong players.\n\
Watch for: everything.") },
    ]
}

pub const CONTESTANTS: [&str; 10] = [
    "Ethan Wong", "Arjun Sandhu", "Priya Gill", "Daniel Park", "Grace Liu", "Owen MacLeod", "Simran Dhillon",
    "Kevin Zhang", "Vivian Chen", "Lucas Novak",
];

pub const NEURAL_NAMES: [(&str, &str); 9] = [
    ("Maia 1100", "Tiffany Ho"), ("Maia 1300", "Rohit Bains"), ("Maia 1900", "Jenny Yang"),
    ("Leela 1150", "Alex Morrison"), ("Leela 1370", "Cindy Lam"), ("Leela 1650", "Navdeep Toor"),
    ("Leela 1910", "Brian Choi"), ("Leela (Kramnik network)", "Sarah Thompson"), ("Leela T40", "Kenji Sato"),
];

pub fn maia_rating(band: i32) -> i32 {
    let pts = MAIA_MEASURED;
    if band <= pts[0].0 {
        return pts[0].1;
    }
    for w in pts.windows(2) {
        let ((b0, r0), (b1, r1)) = (w[0], w[1]);
        if band <= b1 {
            return py_round(r0 as f64 + (r1 - r0) as f64 * (band - b0) as f64 / (b1 - b0) as f64) as i32;
        }
    }
    pts[4].1
}

#[derive(Clone, Debug)]
pub struct Roots {
    pub root: std::path::PathBuf,
}

impl Roots {
    pub fn default_root() -> std::path::PathBuf {
        if let Some(v) = std::env::var_os("KRAMNIK_ROOT").filter(|v| !v.is_empty()) {
            return v.into();
        }
        if let Some(r) = std::env::var_os("SGW_ROOT").filter(|v| !v.is_empty()) {
            let c = std::path::PathBuf::from(r).join("WED/kramnikChess");
            if c.join("engine").join("kramnik.ini").exists() {
                return c;
            }
        }
        let mut starts: Vec<std::path::PathBuf> = vec![];
        if let Ok(e) = std::env::current_exe() {
            starts.push(e);
        }
        if let Ok(c) = std::env::current_dir() {
            starts.push(c);
        }
        Roots::find_from(&starts).unwrap_or_else(|| "kramnikChess".into())
    }
    pub fn find_from(starts: &[std::path::PathBuf]) -> Option<std::path::PathBuf> {
        for s in starts {
            for dir in s.ancestors() {
                for sub in ["", "kramnikChess", "WED/kramnikChess"] {
                    let c = if sub.is_empty() { dir.to_path_buf() } else { dir.join(sub) };
                    if c.join("engine").join("kramnik.ini").exists() {
                        return Some(c);
                    }
                }
            }
        }
        None
    }
    pub fn from_env() -> Roots {
        Roots { root: Roots::default_root() }
    }
    pub fn nets(&self) -> std::path::PathBuf {
        self.root.join("engine").join("nets")
    }
    pub fn wed(&self) -> std::path::PathBuf {
        self.root.parent().map(Path::to_path_buf).unwrap_or_default()
    }
}

fn sorted_glob(dir: &Path, prefix: &str, suffix: &str) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir)
        .map(|rd| {
            rd.flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|n| n.starts_with(prefix) && n.ends_with(suffix) && !n.starts_with('.'))
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v
}

pub fn self_capture_pref(key: i32) -> i32 {
    if !crate::fixes::on(crate::fixes::Fix::NetPlayersSelfCapture) {
        return 0;
    }
    SELF_CAPTURE_PREFS.iter().find(|(k, _)| *k == key).map_or(0, |&(_, p)| p)
}

pub const SAC_VICTIMS: [crate::rules::Kind; 4] = [crate::rules::Kind::P, crate::rules::Kind::N, crate::rules::Kind::B, crate::rules::Kind::R];
pub const SAC_SLACK: f64 = 150.0;

pub fn self_capture_sac(key: i32) -> i32 {
    if !crate::fixes::on(crate::fixes::Fix::SelfCaptureSacrifice) {
        return 0;
    }
    SELF_CAPTURE_SACS.iter().find(|(k, _)| *k == key).map_or(0, |&(_, p)| p)
}

pub const SELF_CAPTURE_SACS: [(i32, i32); 2] = [(1150, 75), (-1100, 50)];

pub const SELF_CAPTURE_PREFS: [(i32, i32); 6] = [(1150, 100), (1370, 50), (1650, 25), (1910, 15), (-1100, 100), (-1300, 50)];

pub fn leela_roster(roots: &Roots, gpu: &dyn Fn() -> bool) -> Vec<Personality> {
    let mut out = Vec::new();
    let nets = roots.nets();
    let best = nets.join(BEST_NET);
    let kr: Vec<String> = if best.exists() {
        vec![best.to_string_lossy().into_owned()]
    } else {
        let g = sorted_glob(&nets, "kramnik-", ".pb.gz");
        g.last().map(|n| nets.join(n).to_string_lossy().into_owned()).into_iter().collect()
    };
    let t40 = nets.join(T40_NET);
    if t40.exists() && gpu() {
        out.push(Personality {
            engine: EngineKind::Leela,
            net: t40.to_string_lossy().into_owned(),
            nodes: 3000,
            bio: "A 20-block network adapted to Kramnik chess by self-play on this project. At a second or so a move \
it is at least level with full-strength Fairy-Stockfish (EPIC NN, NN-23: 15/30 at 3 s a move; as \
played here, 3000 nodes, 14/20 against Lucas at 1 s a move). Where \
Fairy-Stockfish calculates, Leela judges: it plays positions, and it knows which self-captures are \
worth it. Needs a graphics card: engine/build_lc0_gpu.sh for NVIDIA, engine/build_lc0_opencl.sh for \
AMD."
                .into(),
            ..Personality::new("Leela T40", 2850, "the strongest Kramnik player here: a large network, on the GPU")
        });
    }
    if let Some(k) = kr.first() {
        out.push(Personality {
            engine: EngineKind::Leela,
            net: k.clone(),
            nodes: 800,
            ..Personality::new("Leela (Kramnik network)", 2850, "a neural network trained on Kramnik chess")
        });
        for (rating, t) in LEELA_LEVELS {
            let t = if crate::fixes::on(crate::fixes::Fix::PersonaStrength) {
                match rating { 1650 => 0.12, 1150 => 0.7, 1370 => 0.65, 1910 => 0.08, _ => t }
            } else {
                t
            };
            let looks = crate::fixes::on(crate::fixes::Fix::NetPlayersLookAhead);
            out.push(Personality {
                engine: EngineKind::Leela,
                net: k.clone(),
                nodes: 1,
                look: if looks { LOOK_PLIES } else { 0 },
                self_capture: if looks { self_capture_pref(rating) } else { 0 },
                self_capture_sac: if looks { self_capture_sac(rating) } else { 0 },
                randomness: py_round(100.0 * t) as i32,
                ..Personality::new(
                    &format!("Leela {rating}"),
                    rating,
                    &format!(
                        "the Kramnik network's first instinct, one node, temperature {:.1} (measured {})",
                        t, rating
                    ),
                )
            });
        }
    }
    let maia = roots.wed().join("INSTALL").join("maia_weights");
    for f in sorted_glob(&maia, "maia-", ".pb.gz") {
        let digits: String = f["maia-".len()..].chars().take_while(|c| c.is_ascii_digit()).collect();
        let Ok(band) = digits.parse::<i32>() else { continue };
        let full = maia.join(&f).to_string_lossy().into_owned();
        let (nodes, rating) = if band == 1900 && crate::fixes::on(crate::fixes::Fix::PersonaStrength) {
            (MAIA_1900_NODES, 1900)
        } else {
            (1, maia_rating(band))
        };
        let how = if nodes == 1 { "one node".to_string() } else { format!("{nodes} nodes") };
        let look = if nodes == 1 && crate::fixes::on(crate::fixes::Fix::NetPlayersLookAhead) { LOOK_PLIES } else { 0 };
        out.push(Personality {
            engine: EngineKind::Leela,
            net: full,
            nodes,
            look,
            self_capture: if look > 0 { self_capture_pref(-band) } else { 0 },
            self_capture_sac: if look > 0 { self_capture_sac(-band) } else { 0 },
            ..Personality::new(
                &format!("Maia {band}"),
                rating,
                &format!(
                    "human-like play learned from games of players rated about {band}; measured {rating} in Kramnik chess ({how})"
                ),
            )
        });
    }
    out
}

pub fn neural_players(roots: &Roots, gpu: &dyn Fn() -> bool) -> Vec<Personality> {
    let mut out = Vec::new();
    for p in leela_roster(roots, gpu) {
        let Some((_, new)) = NEURAL_NAMES.iter().find(|(o, _)| *o == p.name) else { continue };
        let first = new.split_whitespace().next().unwrap();
        let (style, mut bio);
        if p.name.starts_with("Maia") {
            let digits: String = p.name.chars().skip_while(|c| !c.is_ascii_digit()).take_while(|c| c.is_ascii_digit()).collect();
            style = "plays by intuition, like a human player".to_string();
            bio = if p.nodes > 1 {
                format!(
                    "{first} plays the move that looks natural, as human players rated about {digits} do, and checks it \
with a very short look ahead, not the long calculation of the other contestants. The mistakes are human ones, and there \
are no computer tricks."
                )
            } else {
                format!(
                    "{first} plays the move that looks natural, as human players rated about {digits} do, without calculating \
like the other contestants. The mistakes are human ones, and there are no computer tricks."
                )
            };
        } else if p.nodes > 1 {
            style = "plays by judgement, with a short look ahead".to_string();
            bio = format!(
                "{first} judges a position by feel and checks the choice with a short look ahead. Strong in quiet \
positions, and knows which self-captures are worth it."
            );
            if p.name == "Leela T40" {
                bio.push_str(&format!(
                    " At least as strong as Lucas Novak, the full-strength calculator: where Lucas calculates, {first} judges."
                ));
            }
        } else {
            style = "plays by intuition, the first move that looks right".to_string();
            bio = format!(
                "{first} plays the move that looks right at first sight, without calculating, and now and then a \
second choice. A good feel for the position; tactics can slip past."
            );
        }
        let old = p.name.clone();
        out.push(Personality { name: new.to_string(), style, bio, net_name: old, ..p });
    }
    out
}

pub fn roster(roots: &Roots, gpu: &dyn Fn() -> bool) -> Vec<Personality> {
    let mut own: IndexMap<String, Personality> = IndexMap::new();
    for p in roster_own().into_iter().chain(specialists()) {
        own.insert(p.name.clone(), p);
    }
    let mut v: Vec<Personality> = CONTESTANTS.iter().map(|n| own[*n].clone()).collect();
    v.extend(neural_players(roots, gpu));
    v.sort_by_key(|p| p.rating);
    v
}

pub const EXTRA_NAMES: [(&str, &str); 6] = [
    ("Morgan", "Jason Lee"), ("Ines", "Anika Patel"), ("Tomas", "Ryan Huang"), ("Yara", "Emma Fraser"),
    ("Lev", "Michelle Kim"), ("Odile", "Rohan Sidhu"),
];

pub const NAMES_EA: (&[&str], &[&str]) = (
    &["Emily", "Eric", "Annie", "Brandon", "Cindy", "Justin", "Jessica", "Alvin", "Karen", "Tony", "Joyce", "Victor",
      "Iris", "Henry", "Amy", "Kenny", "Sophia", "Andrew", "Wendy", "Raymond"],
    &["Wang", "Li", "Lam", "Chan", "Ho", "Yang", "Choi", "Cheung", "Nakamura", "Lin", "Xu", "Zhao", "Ma", "Yip", "Kwan",
      "Tse", "Leung", "Sato", "Jung", "Fong"],
);
pub const NAMES_SA: (&[&str], &[&str]) = (
    &["Harpreet", "Gurpreet", "Manpreet", "Jasleen", "Navdeep", "Karan", "Ravi", "Meera", "Dev", "Tanvir", "Sana",
      "Nikhil", "Isha", "Amrit", "Kiran", "Neha"],
    &["Sidhu", "Grewal", "Brar", "Sharma", "Bains", "Mann", "Johal", "Khan", "Gupta", "Reddy", "Iyer", "Malhotra",
      "Chopra", "Bhatia", "Toor", "Atwal"],
);
pub const NAMES_W: (&[&str], &[&str]) = (
    &["Liam", "Olivia", "Noah", "Claire", "Ben", "Sophie", "Jack", "Nathan", "Hannah", "Sam", "Megan", "Tyler"],
    &["Thompson", "Campbell", "Wilson", "Anderson", "Murphy", "Kowalski", "Dubois", "Bergstrom", "Ross", "Stewart",
      "Martin", "Fischer"],
);
pub const MIX: [&str; 10] = ["ea", "sa", "ea", "w", "ea", "sa", "ea", "ea", "sa", "w"];

pub fn contest_names(n: usize, taken: &[String], seed: u128) -> Vec<String> {
    let mut rnd = PyRandom::new(seed);
    let mut used: Vec<String> = taken.to_vec();
    let mut out: Vec<String> = Vec::new();
    while out.len() < n {
        let (firsts, lasts) = match MIX[out.len() % MIX.len()] {
            "ea" => NAMES_EA,
            "sa" => NAMES_SA,
            _ => NAMES_W,
        };
        let name = format!("{} {}", rnd.choice(firsts), rnd.choice(lasts));
        let clash = used.iter().any(|u| {
            let up: Vec<&str> = u.split_whitespace().collect();
            name.split_whitespace().any(|part| up.contains(&part))
        });
        if !clash {
            used.push(name.clone());
            out.push(name);
        }
    }
    out
}

pub fn tournament_pool(roots: &Roots, gpu: &dyn Fn() -> bool) -> Vec<Personality> {
    pool_from(roster(roots, gpu))
}

pub fn pool_from(mut pool: Vec<Personality>) -> Vec<Personality> {
    for p in roster_own() {
        if let Some((_, new)) = EXTRA_NAMES.iter().find(|(o, _)| *o == p.name) {
            pool.push(Personality { name: new.to_string(), ..p });
        }
    }
    let ratings: Vec<i32> = (800..=2700).step_by(100).collect();
    let taken: Vec<String> = pool.iter().map(|p| p.name.clone()).collect();
    let names = contest_names(ratings.len(), &taken, 1123);
    for (n, r) in names.into_iter().zip(ratings) {
        pool.push(Personality::new(&n, r, "steady all-round play"));
    }
    pool.sort_by_key(|p| p.rating);
    pool
}

pub fn by_name(roots: &Roots, gpu: &dyn Fn() -> bool) -> IndexMap<String, Personality> {
    let mut out = IndexMap::new();
    for p in roster_own().into_iter().chain(specialists()).chain(tournament_pool(roots, gpu)) {
        out.insert(p.name.clone(), p);
    }
    for p in leela_roster(roots, gpu) {
        out.insert(p.name.clone(), p);
    }
    out
}

#[cfg(test)]
mod k7_tests {
    use super::{leela_roster, Roots};

    #[test]
    fn leela_levels_have_the_measured_temperatures_in_rating_order() {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../WED/kramnikChess");
        if !root.join("engine/nets").exists() {
            eprintln!("no networks under {}: skipped", root.display());
            return;
        }
        let mut levels: Vec<(i32, i32)> = leela_roster(&Roots { root }, &|| false)
            .into_iter()
            .filter(|p| p.name.starts_with("Leela 1"))
            .map(|p| (p.rating, p.randomness))
            .collect();
        levels.sort();
        assert_eq!(levels, vec![(1150, 70), (1370, 65), (1650, 12), (1910, 8)]);
    }

    #[test]
    fn maia_players_jenny_at_sixteen_nodes_shows_1900() {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../WED/kramnikChess");
        let roots = Roots { root };
        if !roots.wed().join("INSTALL/maia_weights/maia-1900.pb.gz").exists() {
            eprintln!("no Maia networks: skipped");
            return;
        }
        let mut maia: Vec<(String, i32, i32)> = super::neural_players(&roots, &|| false)
            .into_iter()
            .filter(|p| p.net_name.starts_with("Maia"))
            .map(|p| (p.name, p.rating, p.nodes))
            .collect();
        maia.sort();
        let want = |n: &str, r, k| (n.to_string(), r, k);
        for w in [want("Jenny Yang", 1900, 16), want("Rohit Bains", 1385, 1), want("Tiffany Ho", 1219, 1)] {
            assert!(maia.contains(&w), "{w:?} not in {maia:?}");
        }
        let roster = leela_roster(&roots, &|| false);
        let jenny = roster.iter().find(|p| p.name == "Maia 1900").unwrap();
        assert!(jenny.style.contains("players rated about 1900") && jenny.style.contains("16 nodes"), "{}", jenny.style);
        assert!(crate::uci_engine::cpu_only(jenny), "16-node Maia must stay on the CPU build");
    }
}
