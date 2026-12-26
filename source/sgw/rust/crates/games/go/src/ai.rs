// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::ai_constants::*;
use crate::analysis::{AnalysisError, Dict};
use crate::game::{py_truthy, Game, GameError};
use crate::insight::py_sum;
use crate::katago::{Event, EventExt, KataGoEngine, Pending};
use crate::query::{build_query, QueryOptions};
use crate::sgf::{Colour, Move, NodeId, SgfError, Tree};
use crate::utils::*;
use indexmap::IndexMap;
use iq_common::pyrandom::PyRandom;
use serde_json::Value;
use std::time::Duration;

pub type Settings = Dict;

pub const RESIGN_WINRATE: f64 = 0.03;
pub const RESIGN_SCORE: f64 = 15.0;
pub const RESIGN_TURNS: usize = 3;
pub const RESIGN_MIN_MOVES_PER_AREA: f64 = 0.25;

#[derive(Debug, Clone, PartialEq)]
pub enum AiError {
    Discarded,
    Exception(String),
}

impl std::fmt::Display for AiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AiError::Discarded => write!(f, "analysis discarded by a new game or an engine restart"),
            AiError::Exception(s) => write!(f, "{s}"),
        }
    }
}
impl std::error::Error for AiError {}
impl From<AnalysisError> for AiError {
    fn from(e: AnalysisError) -> Self {
        AiError::Exception(format!("AnalysisError: {e}"))
    }
}
impl From<SgfError> for AiError {
    fn from(e: SgfError) -> Self {
        AiError::Exception(format!("SgfError: {e}"))
    }
}
impl From<GameError> for AiError {
    fn from(e: GameError) -> Self {
        AiError::Exception(format!("GameError: {e}"))
    }
}

fn key_err(k: &str) -> AiError {
    AiError::Exception(format!("KeyError: '{k}'"))
}
fn exc(msg: &str) -> AiError {
    AiError::Exception(format!("Exception: {msg}"))
}
fn index_err() -> AiError {
    AiError::Exception("IndexError: list index out of range".into())
}
fn zero_div(int: bool) -> AiError {
    AiError::Exception(if int { "ZeroDivisionError: division by zero" } else { "ZeroDivisionError: float division by zero" }.into())
}

#[derive(Debug, Clone)]
pub struct ExtraRequest {
    pub extra_settings: IndexMap<String, Value>,
    pub ownership: Option<bool>,
    pub include_policy: bool,
}

pub enum ExtraOutcome {
    Analysis(Value),
    Error(String),
}

pub trait AiBackend {
    fn wait_for_analysis(&mut self, tree: &mut Tree, node: NodeId) -> Result<(), AiError>;
    fn request_analysis(&mut self, tree: &mut Tree, node: NodeId, req: &ExtraRequest) -> Result<ExtraOutcome, AiError>;
}

pub struct EngineBackend<'a> {
    pub engine: &'a KataGoEngine,
    generation: u64,
    pub applied: usize,
    pub region: Option<[i32; 4]>,
}

impl<'a> EngineBackend<'a> {
    pub fn new(engine: &'a KataGoEngine) -> Self {
        EngineBackend { engine, generation: engine.query_generation(), applied: 0, region: None }
    }

    pub fn with_region(mut self, region: Option<[i32; 4]>) -> Self {
        self.region = region;
        self
    }

    fn check(&self) -> Result<(), AiError> {
        if self.engine.query_generation() != self.generation {
            return Err(AiError::Discarded);
        }
        Ok(())
    }

    fn handle(&mut self, tree: &mut Tree, ev: Event) -> Result<Option<ExtraOutcome>, AiError> {
        match &ev {
            Event::Analysis { pending, analysis, partial, .. } => {
                if pending.node.is_none() {
                    if !*partial {
                        return Ok(Some(ExtraOutcome::Analysis(analysis.clone())));
                    }
                } else if ev.apply(tree)? {
                    self.applied += 1;
                }
            }
            Event::QueryError { pending, error, .. } => {
                if pending.node.is_none() {
                    return Ok(Some(ExtraOutcome::Error(py_repr(error))));
                }
            }
            Event::EngineError { message, .. } => return Err(exc(message)),
            Event::Log(_) => {}
        }
        Ok(None)
    }
}

impl AiBackend for EngineBackend<'_> {
    fn wait_for_analysis(&mut self, tree: &mut Tree, node: NodeId) -> Result<(), AiError> {
        while !tree.analysis_complete(node) {
            self.check()?;
            match self.engine.recv_event(Duration::from_millis(10)) {
                Some(ev) => {
                    self.handle(tree, ev)?;
                }
                None => {
                    if !self.engine.check_alive() {
                        return Err(exc("Engine died"));
                    }
                }
            }
        }
        Ok(())
    }

    fn request_analysis(&mut self, tree: &mut Tree, node: NodeId, req: &ExtraRequest) -> Result<ExtraOutcome, AiError> {
        let opts = QueryOptions {
            priority: PRIORITY_EXTRA_AI_QUERY,
            ownership: req.ownership,
            include_policy: req.include_policy,
            extra_settings: req.extra_settings.clone(),
            report_every: None,
            region_of_interest: self.region,
            ..Default::default()
        };
        let mut cfg = self.engine.config.clone();
        cfg.base_priority = self.engine.base_priority();
        let query = build_query(tree, node, &cfg, &opts)?;
        let Some(query) = query else { return Ok(ExtraOutcome::Error("not analysed".into())) };
        let visits = query.get("maxVisits").and_then(|v| v.as_i64()).unwrap_or(0);
        self.engine.send_query(query, Some(Pending::default()));
        let n = &mut tree.nodes[node];
        n.analysis_visits_requested = n.analysis_visits_requested.max(visits);
        loop {
            self.check()?;
            match self.engine.recv_event(Duration::from_millis(10)) {
                Some(ev) => {
                    if let Some(o) = self.handle(tree, ev)? {
                        return Ok(o);
                    }
                }
                None => {
                    if !self.engine.check_alive() {
                        return Err(exc("Engine died"));
                    }
                }
            }
        }
    }
}

pub struct InjectedBackend {
    pub answer: Box<dyn FnMut(&ExtraRequest) -> ExtraOutcome>,
}

impl AiBackend for InjectedBackend {
    fn wait_for_analysis(&mut self, tree: &mut Tree, node: NodeId) -> Result<(), AiError> {
        if tree.analysis_complete(node) {
            Ok(())
        } else {
            Err(exc("the analysis would never complete"))
        }
    }
    fn request_analysis(&mut self, _tree: &mut Tree, _node: NodeId, req: &ExtraRequest) -> Result<ExtraOutcome, AiError> {
        Ok((self.answer)(req))
    }
}

fn get<'a>(st: &'a Settings, k: &str) -> Result<&'a Value, AiError> {
    st.get(k).ok_or_else(|| key_err(k))
}
fn num(v: &Value) -> Result<f64, AiError> {
    match v {
        Value::Bool(b) => Ok(*b as i64 as f64),
        _ => v.as_f64().ok_or_else(|| AiError::Exception("TypeError: not a number".into())),
    }
}
fn getf(st: &Settings, k: &str) -> Result<f64, AiError> {
    num(get(st, k)?)
}
fn getf_or(st: &Settings, k: &str, default: f64) -> Result<f64, AiError> {
    match st.get(k) {
        Some(v) => num(v),
        None => Ok(default),
    }
}
fn getn(st: &Settings, k: &str) -> Result<PyNum, AiError> {
    PyNum::from_value(get(st, k)?).ok_or_else(|| AiError::Exception("TypeError: not a number".into()))
}
fn dget<'a>(d: &'a Dict, k: &str) -> Result<&'a Value, AiError> {
    d.get(k).ok_or_else(|| key_err(k))
}
fn dnum(d: &Dict, k: &str) -> Result<f64, AiError> {
    num(dget(d, k)?)
}
fn dstr<'a>(d: &'a Dict, k: &str) -> Result<&'a str, AiError> {
    dget(d, k)?.as_str().ok_or_else(|| AiError::Exception("TypeError: not a string".into()))
}

fn pct1(p: f64) -> String {
    format!("{:.1}%", p * 100.0)
}
fn pct2(p: f64) -> String {
    format!("{:.2}%", p * 100.0)
}

fn json_f(x: f64) -> Value {
    Value::from(x)
}

#[derive(Debug, Clone, Copy)]
struct Wc {
    p: f64,
    w: f64,
    x: i32,
    y: i32,
}

fn fmt_moves(moves: &[(f64, Move)]) -> String {
    moves.iter().map(|(p, mv)| format!("{} ({})", mv.gtp(), pct2(*p))).collect::<Vec<_>>().join(", ")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Default,
    Handicap,
    Antimirror,
    Jigo,
    ScoreLoss,
    Simple,
    Settle,
    Policy,
    Weighted,
    Pick,
    Rank,
    Influence,
    Territory,
    Local,
    Tenuki,
    Human,
}

impl Kind {
    fn of(mode: &str) -> Option<Kind> {
        Some(match mode {
            AI_DEFAULT => Kind::Default,
            AI_HANDICAP => Kind::Handicap,
            AI_ANTIMIRROR => Kind::Antimirror,
            AI_JIGO => Kind::Jigo,
            AI_SCORELOSS => Kind::ScoreLoss,
            AI_SIMPLE_OWNERSHIP => Kind::Simple,
            AI_SETTLE_STONES => Kind::Settle,
            AI_POLICY => Kind::Policy,
            AI_WEIGHTED => Kind::Weighted,
            AI_PICK => Kind::Pick,
            AI_RANK => Kind::Rank,
            AI_INFLUENCE => Kind::Influence,
            AI_TERRITORY => Kind::Territory,
            AI_LOCAL => Kind::Local,
            AI_TENUKI => Kind::Tenuki,
            AI_HUMAN | AI_PRO => Kind::Human,
            _ => return None,
        })
    }
    fn name(self) -> &'static str {
        match self {
            Kind::Default => "DefaultStrategy",
            Kind::Handicap => "HandicapStrategy",
            Kind::Antimirror => "AntimirrorStrategy",
            Kind::Jigo => "JigoStrategy",
            Kind::ScoreLoss => "ScoreLossStrategy",
            Kind::Simple => "SimpleOwnershipStrategy",
            Kind::Settle => "SettleStonesStrategy",
            Kind::Policy => "PolicyStrategy",
            Kind::Weighted => "WeightedStrategy",
            Kind::Pick => "PickStrategy",
            Kind::Rank => "RankStrategy",
            Kind::Influence => "InfluenceStrategy",
            Kind::Territory => "TerritoryStrategy",
            Kind::Local => "LocalStrategy",
            Kind::Tenuki => "TenukiStrategy",
            Kind::Human => "HumanStyleStrategy",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct AiDecision {
    pub mv: Move,
    pub thoughts: String,
    pub errors: Vec<String>,
}

struct Ctx<'a> {
    game: &'a mut Game,
    rng: &'a mut PyRandom,
    be: &'a mut dyn AiBackend,
    cn: NodeId,
    name: &'static str,
    errors: Vec<String>,
}

type R = Result<(Move, String), AiError>;

impl Ctx<'_> {
    fn tree(&self) -> &Tree {
        &self.game.tree
    }
    fn next_player(&self) -> Colour {
        self.game.tree.next_player(self.cn)
    }
    fn player(&self) -> Colour {
        self.game.tree.player(self.cn)
    }
    fn size(&self) -> Result<(i32, i32), AiError> {
        Ok(self.game.tree.board_size()?)
    }
    fn wait(&mut self) -> Result<(), AiError> {
        let cn = self.cn;
        self.be.wait_for_analysis(&mut self.game.tree, cn)
    }
    fn cands(&self) -> Result<Vec<Dict>, AiError> {
        Ok(self.game.tree.candidate_moves(self.cn)?)
    }
    fn from_gtp(&self, gtp: &str) -> Result<Move, AiError> {
        Move::from_gtp(gtp, self.next_player()).ok_or_else(|| AiError::Exception("AttributeError: 'NoneType' object is not subscriptable".into()))
    }
    fn policy(&self) -> Option<&Vec<Value>> {
        self.game.tree.nodes[self.cn].analysis.policy.as_ref().filter(|p| !p.is_empty())
    }
    fn policy_ranking(&self) -> Result<Vec<(f64, Move)>, AiError> {
        Ok(self.game.tree.policy_ranking(self.cn)?.unwrap_or_default())
    }
    fn depth(&self) -> Result<f64, AiError> {
        Ok(self.game.tree.depth(self.cn)? as f64)
    }

    fn request_analysis(&mut self, req: ExtraRequest) -> Result<Option<Value>, AiError> {
        let cn = self.cn;
        match self.be.request_analysis(&mut self.game.tree, cn, &req)? {
            ExtraOutcome::Analysis(a) => Ok(if a.as_object().is_some_and(|o| o.is_empty()) { None } else { Some(a) }),
            ExtraOutcome::Error(a) => {
                self.errors.push(format!("[{}] Error in additional analysis query: {}", self.name, a));
                Ok(None)
            }
        }
    }

    fn run(&mut self, kind: Kind, st: &Settings) -> R {
        self.name = kind.name();
        match kind {
            Kind::Default => self.default_strategy(),
            Kind::Handicap => self.handicap(st),
            Kind::Antimirror => self.antimirror(st),
            Kind::Jigo => self.jigo(st),
            Kind::ScoreLoss => self.score_loss(st),
            Kind::Simple | Kind::Settle => self.ownership_strategy(kind, st),
            Kind::Policy => self.policy_strategy(st),
            Kind::Weighted => self.weighted(st),
            Kind::Human => self.human(st),
            _ => self.pick_based(kind, st),
        }
    }

    fn should_play_top_move(&mut self, kind: Kind, st: &Settings, policy_moves: &[(f64, Move)], top_5_pass: bool, override_: f64, overridetwo: f64) -> Result<Option<(Move, String)>, AiError> {
        let (mut override_, mut overridetwo) = (override_, overridetwo);
        if kind == Kind::Rank {
            let size = self.size()?;
            let board_squares = (size.0 * size.1) as f64;
            let legal = policy_moves.iter().filter(|(pol, mv)| !mv.is_pass() && *pol > 0.0).count();
            let ratio = (board_squares - legal as f64) / board_squares;
            override_ = 0.8 * (1.0 - 0.5 * ratio);
            overridetwo = 0.85 + (0.02 * (getf(st, "kyu_rank")? - 8.0)).max(0.0);
        }
        let top = policy_moves[0].1;
        if top_5_pass {
            return Ok(Some((top, "Playing top one because one of them is pass.".into())));
        }
        if policy_moves[0].0 > override_ {
            return Ok(Some((top, format!("Top policy move has weight > {}, so overriding other strategies.", pct1(override_)))));
        }
        let second = policy_moves.get(1).ok_or_else(index_err)?.0;
        if policy_moves[0].0 + second > overridetwo {
            return Ok(Some((top, format!("Top two policy moves have cumulative weight > {}, so overriding other strategies.", pct1(overridetwo)))));
        }
        Ok(None)
    }

    fn default_strategy(&mut self) -> R {
        self.wait()?;
        let cands = self.cands()?;
        let top = if cands.is_empty() { Move::pass(self.next_player()) } else { self.from_gtp(dstr(&cands[0], "move")?)? };
        let thoughts = format!("Default strategy found {} moves returned from the engine and chose {} as top move", cands.len(), top.gtp());
        Ok((top, thoughts))
    }

    fn extra_engine_move(&mut self, st: &Settings, req: ExtraRequest, label: &str, fail_msg: &str, tail: &str) -> R {
        let analysis = self.request_analysis(req)?;
        let Some(analysis) = analysis else {
            self.errors.push(fail_msg.to_string());
            return self.run(Kind::Default, st);
        };
        self.wait()?;
        let cands = dget(analysis.as_object().ok_or_else(|| exc("not an object"))?, "moveInfos")?;
        let cands = cands.as_array().ok_or_else(|| exc("not a list"))?;
        let top_data = cands.first().ok_or_else(index_err)?;
        let top_data = top_data.as_object().ok_or_else(|| exc("not an object"))?;
        let top = self.from_gtp(dstr(top_data, "move")?)?;
        let root = dget(analysis.as_object().unwrap(), "rootInfo")?.as_object().ok_or_else(|| exc("not an object"))?;
        let score = dnum(root, "scoreLead")?;
        let winrate = dnum(root, "winrate")?;
        if label == "AntiMirror" {
            for md in cands.iter().take(3) {
                let md = md.as_object().ok_or_else(|| exc("not an object"))?;
                self.from_gtp(dstr(md, "move")?)?;
            }
        }
        let fs = self.tree().format_score(self.cn, Some(score));
        let fw = self.tree().format_winrate(self.cn, Some(winrate));
        let thoughts = format!(
            "{label} strategy found {} moves returned from the engine and chose {} as top move.{tail} score {} and win rate {}",
            cands.len(),
            top.gtp(),
            fs.unwrap_or_else(|| "None".into()),
            fw.unwrap_or_else(|| "None".into())
        );
        Ok((top, thoughts))
    }

    fn handicap(&mut self, st: &Settings) -> R {
        let mut pda: Value = get(st, "pda")?.clone();
        if py_truthy(get(st, "automatic")?) {
            let n_handicaps = self.tree().node(0).get_list("AB").len() as i64;
            let move_value = 14.0;
            let b_stones_advantage = ((n_handicaps - 1).max(0)) as f64 - (self.tree().komi() - move_value / 2.0) / move_value;
            let x = -b_stones_advantage * (3.0 / 8.0);
            let lower: Value = if x > -3.0 { json_f(x) } else { Value::from(-3) };
            let lv = lower.as_f64().unwrap();
            pda = if lv < 3.0 { lower } else { Value::from(3) };
        }
        let mut extra = IndexMap::new();
        extra.insert("playoutDoublingAdvantage".to_string(), pda);
        extra.insert("playoutDoublingAdvantagePla".to_string(), Value::from("BLACK"));
        let req = ExtraRequest { extra_settings: extra, ownership: Some(false), include_policy: true };
        self.extra_engine_move(
            st,
            req,
            "Handicap",
            "[HandicapStrategy] Error getting handicap-based move, falling back to DefaultStrategy",
            " PDA based",
        )
    }

    fn antimirror(&mut self, st: &Settings) -> R {
        let mut extra = IndexMap::new();
        extra.insert("antiMirror".to_string(), Value::Bool(true));
        let req = ExtraRequest { extra_settings: extra, ownership: Some(false), include_policy: true };
        self.extra_engine_move(
            st,
            req,
            "AntiMirror",
            "[AntimirrorStrategy] Error getting antimirror move, falling back to DefaultStrategy",
            " antiMirror based",
        )
    }

    fn jigo(&mut self, st: &Settings) -> R {
        self.wait()?;
        let cands = self.cands()?;
        if cands.is_empty() {
            return Ok((Move::pass(self.next_player()), "No candidate moves found, passing".into()));
        }
        let top = self.from_gtp(dstr(&cands[0], "move")?)?;
        let sign = self.next_player().sign() as f64;
        let target = getf(st, "target_score")?;
        for d in cands.iter().take(5) {
            self.from_gtp(dstr(d, "move")?)?;
            dnum(d, "scoreLead")?;
        }
        let mut best: Option<(f64, &Dict)> = None;
        for d in &cands {
            let diff = (sign * dnum(d, "scoreLead")? - target).abs();
            if best.is_none_or(|(b, _)| diff < b) {
                best = Some((diff, d));
            }
        }
        let jigo = best.unwrap().1;
        let aimove = self.from_gtp(dstr(jigo, "move")?)?;
        let thoughts = format!(
            "Jigo strategy found {} candidate moves (best {}) and chose {} as closest to 0.5 point win",
            cands.len(),
            top.gtp(),
            aimove.gtp()
        );
        Ok((aimove, thoughts))
    }

    fn score_loss(&mut self, st: &Settings) -> R {
        self.wait()?;
        let cands = self.cands()?;
        if cands.is_empty() {
            return Ok((Move::pass(self.next_player()), "No candidate moves found, passing".into()));
        }
        let top = self.from_gtp(dstr(&cands[0], "move")?)?;
        if top.is_pass() {
            return Ok((top, "Top move is pass, so passing regardless of strategy.".into()));
        }
        let c = getf(st, "strength")?;
        let mut moves: Vec<(f64, f64, Move)> = vec![];
        for d in &cands {
            let mv = self.from_gtp(dstr(d, "move")?)?;
            let points_lost = dnum(d, "pointsLost")?;
            let weight = (-c * points_lost.max(0.0)).min(200.0).exp();
            moves.push((points_lost, weight, mv));
        }
        let top_move = weighted_selection_without_replacement(&moves, |m| m.1, 1, self.rng)[0];
        let aimove = top_move.2;
        let thoughts = format!(
            "ScoreLoss strategy found {} candidate moves (best {}) and chose {} (weight {:.3}, point loss {:.1}) based on score weights.",
            cands.len(),
            top.gtp(),
            aimove.gtp(),
            top_move.1,
            top_move.0
        );
        Ok((aimove, thoughts))
    }

    fn settledness(&self, kind: Kind, d: &Dict, player_sign: f64, player: Colour) -> Result<f64, AiError> {
        let own = dget(d, "ownership")?.as_array().ok_or_else(|| exc("ownership is not a list"))?;
        if kind == Kind::Settle {
            let size = self.size()?;
            let grid = var_to_grid(own, size);
            let mut vals = vec![];
            for s in self.game.stones() {
                if s.player == Some(player) {
                    let (x, y) = s.coords.ok_or_else(index_err)?;
                    let row = grid.get(x as usize).ok_or_else(index_err)?;
                    let v = row.get(y as usize).ok_or_else(index_err)?;
                    vals.push(num(v)?.abs());
                }
            }
            return Ok(py_sum(&vals));
        }
        let mut vals = vec![];
        for o in own {
            let o = num(o)?;
            if player_sign * o > 0.0 {
                vals.push(o.abs());
            }
        }
        Ok(py_sum(&vals))
    }

    fn is_attachment(&self, mv: &Move) -> bool {
        let Some((mx, my)) = mv.coords else { return false };
        let stones: Vec<Move> = self.game.stones();
        let has = |x: i32, y: i32, p: Colour| stones.iter().any(|s| s.coords == Some((x, y)) && s.player == Some(p));
        let opp = self.player();
        let own = self.next_player();
        let mut attach_opponent_stones = 0;
        for dx in [-1, 0, 1] {
            for dy in [-1, 0, 1] {
                if i32::abs(dx) + i32::abs(dy) == 1 && has(mx + dx, my + dy, opp) {
                    attach_opponent_stones += 1;
                }
            }
        }
        let mut nearby_own_stones = 0;
        for dx in [-2, 0, 1, 2] {
            for dy in [-3, 0, 1, 2] {
                if i32::abs(dx) + i32::abs(dy) <= 2 && has(mx + dx, my + dy, own) {
                    nearby_own_stones += 1;
                }
            }
        }
        attach_opponent_stones >= 1 && nearby_own_stones == 0
    }

    fn is_tenuki(&self, mv: &Move) -> Result<bool, AiError> {
        let Some((cx, cy)) = mv.coords else { return Ok(false) };
        let tree = self.tree();
        let mut nodes = vec![Some(self.cn), tree.nodes[self.cn].parent];
        let mut any = false;
        for n in nodes.drain(..) {
            let near = match n {
                None => true,
                Some(n) => match tree.single_move(n)? {
                    None => true,
                    Some(m) => match m.coords {
                        None => true,
                        Some((lx, ly)) => (lx - cx).abs().max((ly - cy).abs()) < 5,
                    },
                },
            };
            any |= near;
        }
        Ok(!any)
    }

    #[allow(clippy::type_complexity)]
    fn moves_with_settledness(&mut self, kind: Kind, st: &Settings) -> Result<Vec<(Move, f64, f64, bool, bool, Dict)>, AiError> {
        let next_player_sign = self.next_player().sign() as f64;
        let cands = self.cands()?;
        let max_points_lost = getf(st, "max_points_lost")?;
        let attach_penalty = getf(st, "attach_penalty")?;
        let tenuki_penalty = getf(st, "tenuki_penalty")?;
        let settled_weight = getf(st, "settled_weight")?;
        let opponent_fac = getf(st, "opponent_fac")?;
        let min_visits = getf_or(st, "min_visits", 1.0)?;
        let mut moves_data: Vec<(Move, f64, f64, bool, bool, Dict, f64)> = vec![];
        for d in cands {
            let Some(pl) = d.get("pointsLost") else { continue };
            let pl = num(pl)?;
            if pl >= max_points_lost {
                continue;
            }
            if !d.contains_key("ownership") {
                continue;
            }
            if !(dnum(&d, "order")? <= 1.0 || dnum(&d, "visits")? >= min_visits) {
                continue;
            }
            let mv = self.from_gtp(dstr(&d, "move")?)?;
            if mv.is_pass() && pl > 0.75 {
                continue;
            }
            let own = self.settledness(kind, &d, next_player_sign, self.next_player())?;
            let opp = self.settledness(kind, &d, -next_player_sign, self.player())?;
            let is_attach = self.is_attachment(&mv);
            let is_tenuki = self.is_tenuki(&mv)?;
            let score = pl + attach_penalty * (is_attach as i32 as f64) + tenuki_penalty * (is_tenuki as i32 as f64) - settled_weight * (own + opponent_fac * opp);
            moves_data.push((mv, own, opp, is_attach, is_tenuki, d, score));
        }
        moves_data.sort_by(|a, b| a.6.partial_cmp(&b.6).unwrap_or(std::cmp::Ordering::Equal));
        Ok(moves_data.into_iter().map(|(m, o, p, a, t, d, _)| (m, o, p, a, t, d)).collect())
    }

    fn ownership_strategy(&mut self, kind: Kind, st: &Settings) -> R {
        self.wait()?;
        let cands = self.cands()?;
        if cands.is_empty() {
            return Ok((Move::pass(self.next_player()), "No candidate moves found, passing".into()));
        }
        let top = self.from_gtp(dstr(&cands[0], "move")?)?;
        if top.is_pass() {
            return Ok((top, "Top move is pass, so passing regardless of strategy.".into()));
        }
        let label = if kind == Kind::Simple { AI_SIMPLE_OWNERSHIP } else { AI_SETTLE_STONES };
        let msd = self.moves_with_settledness(kind, st)?;
        if msd.is_empty() {
            let error_msg = "No moves found - are you using an older KataGo with no per-move ownership info?";
            self.errors.push(format!("[{}] Error: {}", self.name, error_msg));
            return Err(exc(error_msg));
        }
        let mut cs = vec![];
        for (mv, settled, opp, isattach, istenuki, d) in msd.iter().take(5) {
            cs.push(format!(
                "{} ({:.1} pt lost, {} visits, {:.1} settledness, {:.1} opponent settledness{}{})",
                mv.gtp(),
                dnum(d, "pointsLost")?,
                d.get("visits").map(py_str).unwrap_or_else(|| "N/A".into()),
                settled,
                opp,
                if *isattach { ", attachment" } else { "" },
                if *istenuki { ", tenuki" } else { "" },
            ));
        }
        let thoughts = format!("{label} strategy. Top 5 Candidates {} ", cs.join(", "));
        Ok((msd[0].0, thoughts))
    }

    fn policy_strategy(&mut self, st: &Settings) -> R {
        self.wait()?;
        if self.policy().is_none() {
            return self.run(Kind::Default, st);
        }
        let policy_moves = self.policy_ranking()?;
        let top_5_pass = policy_moves.iter().take(5).any(|(_, m)| m.is_pass());
        if self.depth()? <= getf_or(st, "opening_moves", 0.0)? {
            let mut ws = Settings::new();
            ws.insert("pick_override".into(), json_f(0.9));
            ws.insert("weaken_fac".into(), Value::from(1));
            ws.insert("lower_bound".into(), json_f(0.02));
            return self.run(Kind::Weighted, &ws);
        }
        if top_5_pass {
            return Ok((policy_moves[0].1, "Playing top one because one of them is pass.".into()));
        }
        let aimove = policy_moves[0].1;
        Ok((aimove, format!("Playing top policy move {}.", aimove.gtp())))
    }

    fn weighted(&mut self, st: &Settings) -> R {
        self.wait()?;
        if self.policy().is_none() {
            return self.run(Kind::Default, st);
        }
        let policy_moves = self.policy_ranking()?;
        let top_5_pass = policy_moves.iter().take(5).any(|(_, m)| m.is_pass());
        let override_ = getf_or(st, "pick_override", 0.0)?;
        if let Some(r) = self.should_play_top_move(Kind::Weighted, st, &policy_moves, top_5_pass, override_, 1.0)? {
            return Ok(r);
        }
        let lower_bound = getf_or(st, "lower_bound", 0.02)?;
        let weaken_fac_v = st.get("weaken_fac").cloned().unwrap_or_else(|| json_f(1.0));
        let weaken_fac = PyNum::from_value(&weaken_fac_v).ok_or_else(|| exc("not a number"))?;
        let mut weighted_coords: Vec<(f64, f64, Move)> = vec![];
        for (pv, mv) in &policy_moves {
            if *pv > lower_bound && !mv.is_pass() {
                if weaken_fac.f() == 0.0 {
                    return Err(zero_div(weaken_fac.is_int()));
                }
                weighted_coords.push((*pv, pv.powf(1.0 / weaken_fac.f()), *mv));
            }
        }
        if !weighted_coords.is_empty() {
            let top = weighted_selection_without_replacement(&weighted_coords, |t| t.1, 1, self.rng)[0];
            let thoughts = format!(
                "Playing policy-weighted random move {} ({}) from {} moves above lower_bound of {}.",
                top.2.gtp(),
                pct1(top.0),
                weighted_coords.len(),
                pct1(lower_bound)
            );
            Ok((top.2, thoughts))
        } else {
            Ok((policy_moves[0].1, format!("Playing top policy move because no non-pass move > above lower_bound of {}.", pct1(lower_bound))))
        }
    }

    fn get_n_moves(&self, kind: Kind, st: &Settings, legal: usize) -> Result<usize, AiError> {
        if kind == Kind::Rank {
            let size = self.size()?;
            let board_squares = (size.0 * size.1) as f64;
            let norm_leg_moves = legal as f64 / board_squares;
            let kyu = getf(st, "kyu_rank")?;
            let orig_calib_avemodrank = 0.063015 + 0.7624 * board_squares / 10f64.powf(-0.05737 * kyu + 1.9482);
            let exponent_term = 3.002 * norm_leg_moves * norm_leg_moves - norm_leg_moves - 0.034889 * kyu - 0.5097;
            let sq = exponent_term.powf(std::hint::black_box(2.0));
            let modified_calib_avemodrank = (0.3931 + 0.6559 * norm_leg_moves * (-1.0 * sq).exp() - 0.01093 * kyu) * orig_calib_avemodrank;
            let denominator = 1.31165 * (modified_calib_avemodrank + 1.0) - 0.082653;
            let n_moves = board_squares * norm_leg_moves / denominator;
            return Ok(py_round(n_moves).max(1) as usize);
        }
        match st.get("pick_frac") {
            Some(pf) if !pf.is_null() => {
                let pick_frac = num(pf)?;
                let pick_n = getf(st, "pick_n")?;
                let v = pick_frac * legal as f64 + pick_n;
                Ok((v as i64).max(1) as usize)
            }
            _ => Ok(1),
        }
    }

    fn weighted_coords(&mut self, kind: Kind, st: &Settings, policy_grid: &[Vec<f64>], size: (i32, i32)) -> Result<(Vec<Wc>, String), AiError> {
        let at = |x: i32, y: i32| policy_grid[y as usize][x as usize];
        let mut out = vec![];
        match kind {
            Kind::Influence | Kind::Territory => {
                let threshold = getn(st, "threshold")?;
                let line_weight = getn(st, "line_weight")?;
                let thr_line = threshold.sub_int(1);
                let t = thr_line.f();
                let lw = line_weight.f();
                let weight = |x: i32, y: i32| -> Result<f64, AiError> {
                    if lw == 0.0 {
                        return Err(zero_div(line_weight.is_int()));
                    }
                    let e = if kind == Kind::Influence {
                        (t - ((size.0 - 1 - x).min(x)) as f64).max(0.0) + (t - ((size.1 - 1 - y).min(y)) as f64).max(0.0)
                    } else {
                        ((((size.0 - 1 - x).min(x)).min(size.1 - 1 - y).min(y)) as f64 - t).max(0.0)
                    };
                    Ok((1.0 / lw).powf(e))
                };
                for x in 0..size.0 {
                    for y in 0..size.1 {
                        if at(x, y) > 0.0 {
                            let w = weight(x, y)?;
                            out.push(Wc { p: at(x, y) * w, w, x, y });
                        }
                    }
                }
                let mode = if kind == Kind::Influence { AI_INFLUENCE } else { AI_TERRITORY };
                let thoughts = format!("Generated weights for {mode} according to weight factor {} and distance from {}th line. ", line_weight.repr(), thr_line.add_int(1).repr());
                Ok((out, thoughts))
            }
            Kind::Local | Kind::Tenuki => {
                let stddev = getn(st, "stddev")?;
                let var = stddev.square();
                let (mx, my) = self.tree().single_move(self.cn)?.and_then(|m| m.coords).ok_or_else(|| exc("no move"))?;
                for x in 0..size.0 {
                    for y in 0..size.1 {
                        if at(x, y) > 0.0 {
                            if var.f() == 0.0 {
                                return Err(zero_div(false));
                            }
                            let d2 = ((x - mx).pow(2) + (y - my).pow(2)) as f64;
                            let g = (-0.5 * d2 / var.f()).exp();
                            let w = if kind == Kind::Tenuki { 1.0 - g } else { g };
                            out.push(Wc { p: at(x, y), w, x, y });
                        }
                    }
                }
                let thoughts = format!("Generated weights based on one minus gaussian with variance {} around coordinates {},{}. ", var.repr(), mx, my);
                Ok((out, thoughts))
            }
            _ => {
                for x in 0..size.0 {
                    for y in 0..size.1 {
                        if at(x, y) > 0.0 {
                            out.push(Wc { p: at(x, y), w: 1.0, x, y });
                        }
                    }
                }
                Ok((out, "Generated equal weights for all moves. ".into()))
            }
        }
    }

    fn select_from_weighted_coords(&mut self, wc: &[Wc], n_moves: usize, pass_policy: f64) -> R {
        let pick_moves = weighted_selection_without_replacement(wc, |t| t.w, n_moves, self.rng);
        if !pick_moves.is_empty() {
            let mut top_picked = pick_moves.clone();
            top_picked.sort_by(|a, b| {
                b.p.partial_cmp(&a.p)
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then(b.w.partial_cmp(&a.w).unwrap_or(std::cmp::Ordering::Equal))
                    .then(b.x.cmp(&a.x))
                    .then(b.y.cmp(&a.y))
            });
            top_picked.truncate(5);
            let np = self.next_player();
            let new_top: Vec<(f64, Move)> = top_picked.iter().map(|t| (t.p, Move::new(Some((t.x, t.y)), np))).collect();
            let mut aimove = new_top[0].1;
            let mut thoughts = format!("Top 5 among these were {} and picked top {}. ", fmt_moves(&new_top), aimove.gtp());
            if new_top[0].0 < pass_policy {
                let policy_moves = self.policy_ranking()?;
                let top_policy_move = policy_moves.first().ok_or_else(index_err)?.1;
                thoughts += &format!(
                    "But found pass ({} to be higher rated than {} ({}) so will play top policy move instead.",
                    pct2(pass_policy),
                    aimove.gtp(),
                    pct2(new_top[0].0)
                );
                aimove = top_policy_move;
            }
            Ok((aimove, thoughts))
        } else {
            let policy_moves = self.policy_ranking()?;
            let aimove = policy_moves.first().ok_or_else(index_err)?.1;
            Ok((aimove, format!("Pick policy strategy failed to find legal moves, so is playing top policy move {}.", aimove.gtp())))
        }
    }

    fn pick_based(&mut self, kind: Kind, st: &Settings) -> R {
        if matches!(kind, Kind::Local | Kind::Tenuki) {
            let has_move = self.tree().single_move(self.cn)?.is_some_and(|m| m.coords.is_some());
            if !has_move {
                let mut ws = Settings::new();
                ws.insert("pick_override".into(), json_f(0.9));
                ws.insert("weaken_fac".into(), Value::from(1));
                ws.insert("lower_bound".into(), json_f(0.02));
                return self.run(Kind::Weighted, &ws);
            }
        }
        self.wait()?;
        if self.policy().is_none() {
            return self.run(Kind::Default, st);
        }
        let policy_moves = self.policy_ranking()?;
        let pass_policy = num(self.policy().unwrap().last().unwrap())?;
        let top_5_pass = policy_moves.iter().take(5).any(|(_, m)| m.is_pass());
        let override_ = getf_or(st, "pick_override", 0.0)?;
        let overridetwo = getf_or(st, "pick_override_two", 1.0)?;
        if let Some(r) = self.should_play_top_move(kind, st, &policy_moves, top_5_pass, override_, overridetwo)? {
            return Ok(r);
        }
        let legal: Vec<(f64, Move)> = policy_moves.iter().filter(|(pol, mv)| !mv.is_pass() && *pol > 0.0).cloned().collect();
        let size = self.size()?;
        let policy_values: Vec<f64> = self.policy().unwrap().iter().map(|v| v.as_f64().unwrap_or(f64::NAN)).collect();
        let policy_grid = var_to_grid(&policy_values, size);
        if !matches!(kind, Kind::Pick | Kind::Rank) {
            let board_squares = (size.0 * size.1) as f64;
            let endgame_threshold = getf_or(st, "endgame", 0.75)? * board_squares;
            if self.depth()? > endgame_threshold {
                let _ = getf(st, "endgame")?;
                let wc: Vec<Wc> = legal.iter().map(|(pol, mv)| { let (x, y) = mv.coords.unwrap(); Wc { p: *pol, w: 1.0, x, y } }).collect();
                let n_moves = self.get_n_moves(kind, st, legal.len())?.max(legal.len() / 2);
                return self.select_from_weighted_coords(&wc, n_moves, pass_policy);
            }
        }
        let (wc, weight_thoughts) = self.weighted_coords(kind, st, &policy_grid, size)?;
        let n_moves = self.get_n_moves(kind, st, legal.len())?;
        let ai_thoughts = weight_thoughts + &format!("Picked {} random moves according to weights. ", n_moves.min(wc.len()));
        let (mv, thoughts) = self.select_from_weighted_coords(&wc, n_moves, pass_policy)?;
        Ok((mv, ai_thoughts + &thoughts))
    }

    fn human(&mut self, st: &Settings) -> R {
        let human_profile = if st.contains_key("human_kyu_rank") {
            let hk = py_round(getf(st, "human_kyu_rank")?);
            let style = if py_truthy(get(st, "modern_style")?) { "rank" } else { "preaz" };
            let rank_text = if hk <= 0 { format!("{}d", 1 - hk) } else { format!("{hk}k") };
            format!("{style}_{rank_text}")
        } else {
            format!("proyear_{}", py_round(getf(st, "pro_year")?))
        };
        let mut extra = IndexMap::new();
        extra.insert("humanSLProfile".to_string(), Value::from(human_profile));
        extra.insert("ignorePreRootHistory".to_string(), Value::Bool(false));
        let req = ExtraRequest { extra_settings: extra, ownership: None, include_policy: true };
        let cn = self.cn;
        let outcome = self.be.request_analysis(&mut self.game.tree, cn, &req)?;
        let analysis = match outcome {
            ExtraOutcome::Analysis(a) if !a.as_object().is_some_and(|o| o.is_empty()) => Some(a),
            ExtraOutcome::Analysis(_) => None,
            ExtraOutcome::Error(a) => {
                self.errors.push(format!("[HumanStyleStrategy] Error in human analysis query: {a}"));
                None
            }
        };
        let Some(analysis) = analysis else {
            let pr = self.policy_ranking()?;
            return Ok(match pr.first() {
                Some((_, m)) => (*m, "Falling back to policy move due to error in human analysis.".into()),
                None => (Move::pass(self.next_player()), "No valid moves found.".into()),
            });
        };
        let Some(hp) = analysis.get("humanPolicy") else {
            return Err(exc("humanPolicy not found in analysis\u{2014}have you downloaded and configured your human model yet?"));
        };
        let hp = hp.as_array().ok_or_else(|| exc("humanPolicy is not a list"))?;
        let size = self.size()?;
        if hp.len() != 362 {
            self.errors.push(format!("[HumanStyleStrategy] WARNING: Human policy length {} != 362", hp.len()));
        }
        let np = self.next_player();
        let mut moves: Vec<(Move, f64)> = vec![];
        for x in 0..size.0 {
            for y in 0..size.1 {
                let idx = ((size.1 - y - 1) * size.0 + x) as usize;
                if idx < hp.len() {
                    let p = num(&hp[idx])?;
                    if p > 0.0 {
                        moves.push((Move::new(Some((x, y)), np), p));
                    }
                }
            }
        }
        if hp.len() > (size.0 * size.1) as usize {
            let p = num(hp.last().unwrap())?;
            if p > 0.0 {
                moves.push((Move::pass(np), p));
            }
        }
        let mut top_moves = moves.clone();
        top_moves.sort_by(|a, b| (-a.1).partial_cmp(&(-b.1)).unwrap_or(std::cmp::Ordering::Equal));
        let top_moves_str = top_moves.iter().take(5).enumerate().map(|(i, (m, p))| format!("#{}: {} - {}", i + 1, m.gtp(), pct1(*p))).collect::<Vec<_>>().join("\n");
        let sel = weighted_selection_without_replacement(&moves, |m| m.1, 1, self.rng);
        let selected = sel.first().ok_or_else(index_err)?;
        let (mv, prob) = (selected.0, selected.1);
        let rank = top_moves.iter().position(|(m, _)| m.gtp() == mv.gtp()).map(|i| (i + 1).to_string()).unwrap_or_else(|| "ERROR: move not found in ranking".into());
        let thoughts = format!("\n{top_moves_str}\n\nPlayed move {} ({}) as the #{rank} top move.", mv.gtp(), pct1(prob));
        Ok((mv, thoughts))
    }
}

pub fn generate_move(game: &mut Game, ai_mode: &str, ai_settings: &Settings, rng: &mut PyRandom, backend: &mut dyn AiBackend) -> Result<AiDecision, AiError> {
    let cn = game.current;
    let mut errors: Vec<String> = vec![];
    let kind = match Kind::of(ai_mode) {
        Some(k) => k,
        None => {
            errors.push(format!("AI strategy '{ai_mode}' not found, falling back to '{AI_DEFAULT}'"));
            Kind::Default
        }
    };
    let mut c = Ctx { game, rng, be: backend, cn, name: kind.name(), errors };
    let r = c.run(kind, ai_settings);
    let errors = std::mem::take(&mut c.errors);
    let (mv, thoughts) = r?;
    Ok(AiDecision { mv, thoughts, errors })
}

pub fn mask_policy_to_region(tree: &mut Tree, node: NodeId, region: [i32; 4]) {
    let Ok((sx, sy)) = tree.board_size() else { return };
    let Some(pol) = tree.nodes[node].analysis.policy.as_mut() else { return };
    if pol.len() as i32 != sx * sy + 1 {
        return;
    }
    let [xmin, xmax, ymin, ymax] = region;
    for y in 0..sy {
        for x in 0..sx {
            if x < xmin || x > xmax || y < ymin || y > ymax {
                pol[((sy - 1 - y) * sx + x) as usize] = json_f(-1.0);
            }
        }
    }
}

pub fn generate_ai_move_in(game: &mut Game, ai_mode: &str, ai_settings: &Settings, rng: &mut PyRandom, backend: &mut dyn AiBackend, region: Option<[i32; 4]>) -> Result<Option<(AiDecision, Option<NodeId>)>, AiError> {
    if let Some(r) = region {
        let cn = game.current;
        mask_policy_to_region(&mut game.tree, cn, r);
    }
    generate_ai_move(game, ai_mode, ai_settings, rng, backend)
}

pub fn generate_ai_move(game: &mut Game, ai_mode: &str, ai_settings: &Settings, rng: &mut PyRandom, backend: &mut dyn AiBackend) -> Result<Option<(AiDecision, Option<NodeId>)>, AiError> {
    let expected = game.current;
    let d = match generate_move(game, ai_mode, ai_settings, rng, backend) {
        Ok(d) => d,
        Err(AiError::Discarded) => return Ok(None),
        Err(e) => return Err(e),
    };
    if game.current != expected {
        return Ok(Some((d, None)));
    }
    let nodes_before = game.tree.nodes.len();
    let node = game.play(d.mv, false)?;
    if game.tree.nodes.len() > nodes_before {
        game.tree.nodes[node].undo_threshold = rng.random();
    }
    game.tree.nodes[node].ai_thoughts = d.thoughts.clone();
    Ok(Some((d, Some(node))))
}

pub fn policy_weighted_move(policy_moves: &[(f64, Move)], lower_bound: f64, weaken_fac: f64, rng: &mut PyRandom) -> (Move, String) {
    let (lower_bound, weaken_fac) = (lower_bound.max(0.0), weaken_fac.max(0.01));
    let weighted: Vec<(f64, f64, Move)> = policy_moves.iter().filter(|(pv, mv)| *pv > lower_bound && !mv.is_pass()).map(|(pv, mv)| (*pv, pv.powf(1.0 / weaken_fac), *mv)).collect();
    if !weighted.is_empty() {
        let top = weighted_selection_without_replacement(&weighted, |t| t.1, 1, rng)[0];
        (top.2, format!("Playing policy-weighted random move {} ({}) from {} moves above lower_bound of {}.", top.2.gtp(), pct1(top.0), weighted.len(), pct1(lower_bound)))
    } else {
        (policy_moves[0].1, format!("Playing top policy move because no non-pass move > above lower_bound of {}.", pct1(lower_bound)))
    }
}

pub fn ai_rank_estimation(strategy: &str, settings: &Settings) -> Result<f64, AiError> {
    if matches!(strategy, AI_DEFAULT | AI_HANDICAP | AI_JIGO | AI_PRO) {
        return Ok(9.0);
    }
    if strategy == AI_RANK {
        return Ok(1.0 - getf(settings, "kyu_rank")?);
    }
    if strategy == AI_HUMAN {
        return Ok(1.0 - getf(settings, "human_kyu_rank")?);
    }
    if matches!(strategy, AI_WEIGHTED | AI_SCORELOSS | AI_LOCAL | AI_TENUKI | AI_TERRITORY | AI_INFLUENCE | AI_PICK) {
        let elo = match strategy {
            AI_WEIGHTED => interp1d(AI_WEIGHTED_ELO, getf(settings, "weaken_fac")?),
            AI_SCORELOSS => interp1d(AI_SCORELOSS_ELO, getf(settings, "strength")?),
            _ => {
                let (xs, ys, m): (&[f64], &[f64], Vec<&[f64]>) = match strategy {
                    AI_PICK => (&AI_PICK_ELO_GRID_XS, &AI_PICK_ELO_GRID_YS, AI_PICK_ELO_GRID_M.iter().map(|r| &r[..]).collect()),
                    AI_LOCAL => (&AI_LOCAL_ELO_GRID_XS, &AI_LOCAL_ELO_GRID_YS, AI_LOCAL_ELO_GRID_M.iter().map(|r| &r[..]).collect()),
                    AI_TENUKI => (&AI_TENUKI_ELO_GRID_XS, &AI_TENUKI_ELO_GRID_YS, AI_TENUKI_ELO_GRID_M.iter().map(|r| &r[..]).collect()),
                    AI_TERRITORY => (&AI_TERRITORY_ELO_GRID_XS, &AI_TERRITORY_ELO_GRID_YS, AI_TERRITORY_ELO_GRID_M.iter().map(|r| &r[..]).collect()),
                    _ => (&AI_INFLUENCE_ELO_GRID_XS, &AI_INFLUENCE_ELO_GRID_YS, AI_INFLUENCE_ELO_GRID_M.iter().map(|r| &r[..]).collect()),
                };
                {
                    let (pf, pn) = (get(settings, "pick_frac")?, get(settings, "pick_n")?);
                    interp2d(xs, ys, &m, num(pf)?, num(pn)?)
                }
            }
        };
        let kyu = interp1d(CALIBRATED_RANK_ELO, elo);
        return Ok(1.0 - kyu);
    }
    ai_strength(strategy).ok_or_else(|| key_err(strategy))
}

pub fn ai_defaults() -> Dict {
    match serde_json::from_str::<Value>(include_str!("../data/ai_defaults.json")) {
        Ok(Value::Object(o)) => o,
        _ => Dict::new(),
    }
}

pub fn default_settings(strategy: &str) -> Option<Settings> {
    ai_defaults().get(strategy).and_then(|v| v.as_object().cloned())
}

pub fn position_hopeless(tree: &Tree, node: NodeId, player: Colour) -> bool {
    let (Some(mut winrate), Some(mut score)) = (tree.winrate(node), tree.score(node)) else { return false };
    if player == Colour::W {
        winrate = 1.0 - winrate;
        score = -score;
    }
    winrate <= RESIGN_WINRATE && score <= -RESIGN_SCORE
}

pub fn ai_should_resign(game: &Game, node: Option<NodeId>, opponent_short_of_time: bool) -> Result<bool, AiError> {
    let tree = &game.tree;
    let node = node.unwrap_or(game.current);
    let player = tree.next_player(node);
    if opponent_short_of_time || tree.nodes[node].parent.is_none() || tree.is_pass(node)? {
        return Ok(false);
    }
    let (sx, sy) = tree.board_size()?;
    if (tree.depth(node)? as f64) < RESIGN_MIN_MOVES_PER_AREA * sx as f64 * sy as f64 {
        return Ok(false);
    }
    let mut cur = Some(node);
    for _ in 0..RESIGN_TURNS {
        let Some(n) = cur else { return Ok(false) };
        if tree.next_player(n) != player || !position_hopeless(tree, n, player) {
            return Ok(false);
        }
        cur = tree.nodes[n].parent.and_then(|p| tree.nodes[p].parent);
    }
    Ok(true)
}
