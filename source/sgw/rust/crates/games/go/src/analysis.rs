// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::i18n::{tr, trf, Arg};
use crate::query::py_json_dumps;
use crate::sgf::{Colour, Move, NodeId, SgfError, Tree, ANALYSIS_FORMAT_VERSION, TAKEN_BACK};
use base64::Engine;
use serde_json::{Map, Value};

pub const ADDITIONAL_MOVE_ORDER: i64 = 999;
pub type Dict = Map<String, Value>;

#[derive(Debug, Clone, PartialEq)]
pub enum AnalysisError {
    Malformed(String),
    Sgf(SgfError),
    Pack(String),
}
impl From<SgfError> for AnalysisError {
    fn from(e: SgfError) -> Self {
        AnalysisError::Sgf(e)
    }
}
impl std::fmt::Display for AnalysisError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AnalysisError::Malformed(s) | AnalysisError::Pack(s) => write!(f, "{s}"),
            AnalysisError::Sgf(e) => write!(f, "{e}"),
        }
    }
}
impl std::error::Error for AnalysisError {}

fn mal<T>(s: &str) -> Result<T, AnalysisError> {
    Err(AnalysisError::Malformed(s.to_string()))
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Analysis {
    pub moves: Dict,
    pub root: Option<Dict>,
    pub ownership: Option<Vec<Value>>,
    pub policy: Option<Vec<Value>>,
    pub completed: bool,
}

fn fl(v: &Value) -> Option<f64> {
    v.as_f64()
}

fn py_sub(a: &Value, b: &Value) -> Result<Value, AnalysisError> {
    match (a.as_i64(), b.as_i64()) {
        (Some(x), Some(y)) if a.is_i64() && b.is_i64() => Ok(Value::from(x - y)),
        _ => match (fl(a), fl(b)) {
            (Some(x), Some(y)) => Ok(Value::from(x - y)),
            _ => mal("non-numeric value in analysis"),
        },
    }
}

fn py_sign_mul(sign: i64, v: &Value) -> Result<Value, AnalysisError> {
    if v.is_i64() {
        return Ok(Value::from(sign * v.as_i64().unwrap()));
    }
    match fl(v) {
        Some(x) => Ok(Value::from(sign as f64 * x)),
        None => mal("non-numeric value in analysis"),
    }
}

fn py_cmp(a: &Value, b: &Value) -> std::cmp::Ordering {
    match (a.as_i64(), b.as_i64()) {
        (Some(x), Some(y)) if a.is_i64() && b.is_i64() => x.cmp(&y),
        _ => fl(a).unwrap_or(f64::NAN).partial_cmp(&fl(b).unwrap_or(f64::NAN)).unwrap_or(std::cmp::Ordering::Equal),
    }
}

fn sign_of(c: Option<Colour>) -> i64 {
    match c {
        Some(Colour::B) => 1,
        Some(Colour::W) => -1,
        None => 0,
    }
}

pub fn dict_update(dst: &mut Dict, src: &Dict) {
    for (k, v) in src {
        dst.insert(k.clone(), v.clone());
    }
}

fn obj(v: &Value) -> Result<&Dict, AnalysisError> {
    match v.as_object() {
        Some(o) => Ok(o),
        None => mal("expected an object"),
    }
}

fn nums(v: Option<&Value>) -> Result<Option<Vec<Value>>, AnalysisError> {
    match v {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Array(a)) => Ok(Some(a.clone())),
        _ => mal("expected an array of numbers"),
    }
}

fn grid_at(list: &[Value], size: (i32, i32), x: i32, y: i32) -> Option<&Value> {
    let row_from_top = (size.1 - 1 - y) as usize;
    list.get(row_from_top * size.0 as usize + x as usize)
}

#[derive(Debug, Clone, Copy)]
pub struct CommentOpts {
    pub sgf: bool,
    pub teach: bool,
    pub details: bool,
    pub interactive: bool,
}

impl Default for CommentOpts {
    fn default() -> Self {
        CommentOpts { sgf: false, teach: false, details: false, interactive: true }
    }
}

pub const INFO_PV_COLOR: &str = "#cccc1a";

impl Tree {

    pub fn clear_analysis(&mut self, id: NodeId) {
        let n = &mut self.nodes[id];
        n.analysis_visits_requested = 0;
        n.analysis = Analysis::default();
    }

    pub fn analysis_exists(&self, id: NodeId) -> bool {
        self.nodes[id].analysis.root.is_some()
    }

    pub fn analysis_complete(&self, id: NodeId) -> bool {
        self.nodes[id].analysis.completed && self.nodes[id].analysis.root.is_some()
    }

    pub fn root_visits(&self, id: NodeId) -> i64 {
        self.nodes[id].analysis.root.as_ref().and_then(|r| r.get("visits")).and_then(|v| v.as_i64()).unwrap_or(0)
    }

    pub fn score(&self, id: NodeId) -> Option<f64> {
        self.nodes[id].analysis.root.as_ref()?.get("scoreLead").and_then(fl)
    }

    pub fn winrate(&self, id: NodeId) -> Option<f64> {
        self.nodes[id].analysis.root.as_ref()?.get("winrate").and_then(fl)
    }

    pub fn update_move_analysis(&mut self, id: NodeId, move_analysis: &Dict, move_gtp: &str) -> Result<(), AnalysisError> {
        let moves = &mut self.nodes[id].analysis.moves;
        match moves.get_mut(move_gtp) {
            None => {
                let mut d = Dict::new();
                d.insert("move".into(), Value::from(move_gtp));
                d.insert("order".into(), Value::from(ADDITIONAL_MOVE_ORDER));
                dict_update(&mut d, move_analysis);
                moves.insert(move_gtp.to_string(), Value::Object(d));
            }
            Some(cur) => {
                let Some(cur) = cur.as_object_mut() else { return mal("move entry is not an object") };
                let old = cur.get("order").cloned().unwrap_or(Value::Null);
                let new = move_analysis.get("order").cloned().unwrap_or(Value::from(ADDITIONAL_MOVE_ORDER));
                if old.is_null() {
                    return mal("order");
                }
                cur.insert("order".into(), if py_cmp(&new, &old) == std::cmp::Ordering::Less { new } else { old });
                let (Some(cv), Some(mv)) = (cur.get("visits"), move_analysis.get("visits")) else { return mal("visits") };
                if py_cmp(cv, mv) == std::cmp::Ordering::Less {
                    dict_update(cur, move_analysis);
                } else {
                    for (k, v) in move_analysis {
                        if !cur.contains_key(k) {
                            cur.insert(k.clone(), v.clone());
                        }
                    }
                }
            }
        }
        Ok(())
    }

    pub fn set_analysis(
        &mut self,
        id: NodeId,
        analysis_json: &mut Value,
        refine_move: Option<&Move>,
        additional_moves: bool,
        region_of_interest: bool,
        partial_result: bool,
    ) -> Result<(), AnalysisError> {
        let Some(aj) = analysis_json.as_object_mut() else { return mal("analysis is not an object") };
        let first_pv: Vec<Value> = match aj.get("moveInfos").and_then(|m| m.as_array()) {
            Some(mi) if !mi.is_empty() => match mi[0].get("pv").and_then(|p| p.as_array()) {
                Some(p) => p.clone(),
                None => return mal("pv"),
            },
            _ => vec![],
        };
        if let Some(rm) = refine_move {
            let mut ma = Dict::new();
            let mut pv = vec![Value::from(rm.gtp())];
            pv.extend(first_pv);
            ma.insert("pv".into(), Value::Array(pv));
            match aj.get("rootInfo") {
                Some(r) => dict_update(&mut ma, obj(r)?),
                None => return mal("rootInfo"),
            }
            return self.update_move_analysis(id, &ma, &rm.gtp());
        }
        if additional_moves {
            if let Some(Value::Array(mi)) = aj.get_mut("moveInfos") {
                for m in mi {
                    if let Some(o) = m.as_object_mut() {
                        if o.shift_remove("order").is_none() {
                            return mal("order");
                        }
                    }
                }
            }
        } else {
            for d in self.nodes[id].analysis.moves.values_mut() {
                if let Some(o) = d.as_object_mut() {
                    o.insert("order".into(), Value::from(ADDITIONAL_MOVE_ORDER));
                }
            }
        }
        let infos: Vec<Value> = aj.get("moveInfos").and_then(|m| m.as_array()).cloned().unwrap_or_default();
        for mi in &infos {
            let d = obj(mi)?;
            let Some(mv) = d.get("move").and_then(|m| m.as_str()) else { return mal("move") };
            self.update_move_analysis(id, d, mv)?;
        }
        self.nodes[id].analysis.ownership = nums(aj.get("ownership"))?;
        self.nodes[id].analysis.policy = nums(aj.get("policy"))?;
        if !additional_moves && !region_of_interest {
            let own_move = self.single_move(id)?;
            let parent = self.nodes[id].parent;
            if let (Some(p), Some(m)) = (parent, own_move) {
                let mut pv = vec![Value::from(m.gtp())];
                pv.extend(infos.first().and_then(|m| m.get("pv")).and_then(|p| p.as_array()).cloned().unwrap_or_default());
                let Some(ri) = aj.get_mut("rootInfo").and_then(|r| r.as_object_mut()) else { return mal("rootInfo") };
                ri.insert("pv".into(), Value::Array(pv));
                let root = ri.clone();
                self.nodes[id].analysis.root = Some(root.clone());
                self.update_move_analysis(p, &root, &m.gtp())?;
            } else {
                match aj.get("rootInfo") {
                    Some(r) => self.nodes[id].analysis.root = Some(obj(r)?.clone()),
                    None => return mal("rootInfo"),
                }
            }
        }
        let a = &mut self.nodes[id].analysis;
        a.completed = a.completed || (!additional_moves && !partial_result);
        Ok(())
    }

    pub fn format_score(&self, id: NodeId, score: Option<f64>) -> Option<String> {
        let score = match score {
            Some(s) if s != 0.0 => Some(s),
            _ => self.score(id),
        };
        let score = score?;
        let leading = if score >= 0.0 { "B" } else { "W" };
        Some(format!("{}+{:.1}", tr(&format!("short color {leading}")), score.abs()))
    }

    pub fn format_winrate(&self, id: NodeId, win_rate: Option<f64>) -> Option<String> {
        let wr = match win_rate {
            Some(s) if s != 0.0 => Some(s),
            _ => self.winrate(id),
        };
        let wr = wr?;
        let leading = if wr > 0.5 { "B" } else { "W" };
        let best = if wr > 1.0 - wr { wr } else { 1.0 - wr };
        Some(format!("{} {:.1}%", tr(&format!("short color {leading}")), best * 100.0))
    }

    pub fn points_lost(&self, id: NodeId) -> Result<Option<f64>, SgfError> {
        let Some(m) = self.single_move(id)? else { return Ok(None) };
        let Some(p) = self.nodes[id].parent else { return Ok(None) };
        if self.analysis_exists(id) && self.analysis_exists(p) {
            if let (Some(ps), Some(s)) = (self.score(p), self.score(id)) {
                return Ok(Some(sign_of(m.player) as f64 * (ps - s)));
            }
        }
        Ok(None)
    }

    pub fn parent_realized_points_lost(&self, id: NodeId) -> Result<Option<f64>, SgfError> {
        let Some(m) = self.single_move(id)? else { return Ok(None) };
        let Some(p) = self.nodes[id].parent else { return Ok(None) };
        let Some(pp) = self.nodes[p].parent else { return Ok(None) };
        if self.analysis_exists(id) && self.analysis_exists(pp) {
            if let (Some(pps), Some(s)) = (self.score(pp), self.score(id)) {
                return Ok(Some(sign_of(m.player) as f64 * (s - pps)));
            }
        }
        Ok(None)
    }

    pub fn policy_ranking(&self, id: NodeId) -> Result<Option<Vec<(f64, Move)>>, SgfError> {
        let Some(policy) = self.nodes[id].analysis.policy.as_ref().filter(|p| !p.is_empty()) else { return Ok(None) };
        let size = self.board_size()?;
        let np = self.next_player(id);
        let mut moves = vec![];
        for x in 0..size.0 {
            for y in 0..size.1 {
                let p = grid_at(policy, size, x, y).and_then(fl).unwrap_or(f64::NAN);
                moves.push((p, Move::new(Some((x, y)), np)));
            }
        }
        moves.push((policy.last().and_then(fl).unwrap_or(f64::NAN), Move::pass(np)));
        moves.sort_by(|a, b| (-a.0).partial_cmp(&(-b.0)).unwrap_or(std::cmp::Ordering::Equal));
        Ok(Some(moves))
    }

    pub fn move_policy_stats(&self, id: NodeId) -> Result<(Option<i64>, f64, Vec<(f64, Move)>), SgfError> {
        if let (Some(m), Some(p)) = (self.single_move(id)?, self.nodes[id].parent) {
            if let Some(ranking) = self.policy_ranking(p)? {
                if let Some(ix) = ranking.iter().position(|(_, mv)| *mv == m) {
                    let prob = ranking[ix].0;
                    return Ok((Some(ix as i64 + 1), prob, ranking));
                }
            }
        }
        Ok((None, 0.0, vec![]))
    }

    pub fn candidate_moves(&self, id: NodeId) -> Result<Vec<Dict>, AnalysisError> {
        let a = &self.nodes[id].analysis;
        let Some(root) = a.root.as_ref() else { return Ok(vec![]) };
        if a.moves.is_empty() {
            let pr = self.policy_ranking(id)?;
            let top = match pr {
                Some(p) if !p.is_empty() => p[0].1,
                _ => Move { coords: None, player: None },
            };
            let mut d = root.clone();
            d.insert("pointsLost".into(), Value::from(0));
            d.insert("winrateLost".into(), Value::from(0));
            d.insert("order".into(), Value::from(0));
            d.insert("move".into(), Value::from(top.gtp()));
            d.insert("pv".into(), Value::Array(vec![Value::from(top.gtp())]));
            return Ok(vec![d]);
        }
        let (Some(root_score), Some(root_winrate)) = (root.get("scoreLead"), root.get("winrate")) else { return mal("root scoreLead/winrate") };
        let sign = sign_of(Some(self.next_player(id)));
        let move_dicts: Vec<&Dict> = a.moves.values().filter_map(|v| v.as_object()).collect();
        let top_score_lead = move_dicts
            .iter()
            .find(|d| d.get("order").and_then(|o| o.as_i64()) == Some(0))
            .and_then(|d| d.get("scoreLead"))
            .unwrap_or(root_score);
        let mut out = vec![];
        for d in &move_dicts {
            let Some(sl) = d.get("scoreLead") else { return mal("scoreLead") };
            let Some(wr) = d.get("winrate") else { return mal("winrate") };
            let mut e = Dict::new();
            e.insert("pointsLost".into(), py_sign_mul(sign, &py_sub(root_score, sl)?)?);
            e.insert("relativePointsLost".into(), py_sign_mul(sign, &py_sub(top_score_lead, sl)?)?);
            e.insert("winrateLost".into(), py_sign_mul(sign, &py_sub(root_winrate, wr)?)?);
            dict_update(&mut e, d);
            out.push(e);
        }
        let key = |d: &Dict| (d.get("order").cloned().unwrap_or(Value::Null), d.get("pointsLost").cloned().unwrap_or(Value::Null));
        out.sort_by(|x, y| {
            let (kx, ky) = (key(x), key(y));
            py_cmp(&kx.0, &ky.0).then_with(|| py_cmp(&kx.1, &ky.1))
        });
        Ok(out)
    }

    fn make_pv(player: Option<Colour>, pv: &[Value], interactive: bool) -> String {
        let p = player.map(|c| c.str()).unwrap_or("");
        let strs: Vec<&str> = pv.iter().filter_map(|v| v.as_str()).collect();
        let pvtext = format!("{p}{}", strs.join(" "));
        if interactive {
            format!("[u][ref={pvtext}][color={INFO_PV_COLOR}]{pvtext}[/color][/ref][/u]")
        } else {
            pvtext
        }
    }

    pub fn comment(&self, id: NodeId, o: &CommentOpts, shape: Option<&str>) -> Result<String, AnalysisError> {
        let n = &self.nodes[id];
        let single = self.single_move(id)?;
        let (Some(sm), Some(parent)) = (single, n.parent) else {
            let rules = n.get("RU").unwrap_or("Japanese").to_lowercase();
            return Ok(format!(
                "{}: {:.1}\n{}: {}\n",
                tr("komi"),
                self.komi(),
                tr("ruleset"),
                tr(&rules)
            ));
        };
        let player_s = sm.player.map(|c| c.str()).unwrap_or("");
        let mut text = trf("move", &[("number", Arg::I(self.depth(id)? as i64))]) + &format!(": {} {}", player_s, sm.gtp());
        let shape = if o.sgf { None } else { shape.filter(|s| !s.is_empty()) };
        if let Some(s) = shape {
            text += &format!("  ({s})");
        }
        text += "\n";
        if self.analysis_exists(id) {
            let score = self.score(id);
            if o.sgf {
                text += &(trf("Info:score", &[("score", self.format_score(id, score).into())]) + "\n");
                text += &(trf("Info:winrate", &[("winrate", self.format_winrate(id, None).into())]) + "\n");
            }
            if self.analysis_exists(parent) {
                let cands = self.candidate_moves(parent)?;
                let prev = &cands[0];
                let prev_move = prev.get("move").and_then(|m| m.as_str()).unwrap_or("");
                if o.sgf || o.details {
                    if prev_move != sm.gtp() {
                        let pl = self.points_lost(id)?.unwrap_or(0.0);
                        if o.sgf && pl > 0.5 {
                            text += &(trf("Info:point loss", &[("points_lost", Arg::F(pl))]) + "\n");
                        }
                        let sc = self.format_score(id, prev.get("scoreLead").and_then(fl));
                        text += &(trf("Info:top move", &[("top_move", prev_move.into()), ("score", sc.into())]) + "\n");
                    } else {
                        text += &(tr("Info:best move") + "\n");
                    }
                    if let Some(pv) = prev.get("pv").and_then(|p| p.as_array()).filter(|p| !p.is_empty()) {
                        let pvt = Self::make_pv(sm.player, pv, o.interactive);
                        text += &(trf("Info:PV", &[("pv", pvt.into())]) + "\n");
                    }
                }
                if o.sgf || o.details || o.teach {
                    let (rank, prob, ranking) = self.move_policy_stats(id)?;
                    if let Some(r) = rank {
                        text += &(trf("Info:policy rank", &[("rank", Arg::I(r)), ("probability", Arg::F(prob))]) + "\n");
                    }
                    if rank != Some(1) && !ranking.is_empty() && (o.sgf || o.details) {
                        text += &(trf(
                            "Info:policy best",
                            &[("move", ranking[0].1.gtp().into()), ("probability", Arg::F(ranking[0].0))],
                        ) + "\n");
                    }
                }
            }
            if n.taken_back && o.sgf {
                text += TAKEN_BACK;
                text += "\n";
            }
            if n.auto_undo == Some(true) && o.sgf {
                text += &(tr("Info:teaching undo") + "\n");
                let cands = self.candidate_moves(id)?;
                if let Some(pv) = cands[0].get("pv").and_then(|p| p.as_array()).filter(|p| !p.is_empty()) {
                    let strs: Vec<&str> = pv.iter().filter_map(|v| v.as_str()).collect();
                    let t = format!("{}{}", self.next_player(id).str(), strs.join(" "));
                    text += &(trf("Info:undo predicted PV", &[("pv", t.into())]) + "\n");
                }
            }
        } else {
            text = if o.sgf { tr("No analysis available") } else { tr("Analyzing move...") };
            if let Some(s) = shape {
                text = format!("{s}\n{text}");
            }
        }
        if !n.ai_thoughts.is_empty() && (o.sgf || o.details) {
            text += &format!("\n{}", trf("Info:AI thoughts", &[("thoughts", n.ai_thoughts.clone().into())]));
        }
        if let Some(c) = n.properties.get("C") {
            text += &format!("\n[u]SGF Comments:[/u]\n{}", c.join("\n"));
        }
        Ok(text)
    }

    pub fn analysis_dumps(&self, id: NodeId, mtime: u32) -> Result<[String; 3], AnalysisError> {
        let a = &self.nodes[id].analysis;
        let mut moves = a.moves.clone();
        for d in moves.values_mut() {
            if let Some(o) = d.as_object_mut() {
                o.shift_remove("ownership");
            }
        }
        let mut main = Dict::new();
        main.insert("moves".into(), Value::Object(moves));
        main.insert("root".into(), a.root.clone().map(Value::Object).unwrap_or(Value::Null));
        main.insert("completed".into(), Value::Bool(a.completed));
        let own = pack_floats(a.ownership.as_deref())?;
        let pol = pack_floats(a.policy.as_deref())?;
        let main_data = py_json_dumps(&Value::Object(main)).into_bytes();
        let b64 = base64::engine::general_purpose::STANDARD;
        Ok([own, pol, main_data].map(|d| b64.encode(gzip_compress(&d, mtime))))
    }

    pub fn load_analysis(&mut self, id: NodeId) -> bool {
        self.try_load_analysis(id).is_ok_and(|b| b)
    }

    fn try_load_analysis(&mut self, id: NodeId) -> Result<bool, AnalysisError> {
        let Some(kt) = self.nodes[id].analysis_from_sgf.clone().filter(|k| !k.is_empty()) else { return Ok(false) };
        let (szx, szy) = self.board_size()?;
        let squares = (szx * szy) as usize;
        let version = self.nodes[0].get("KTV").unwrap_or(ANALYSIS_FORMAT_VERSION).to_string();
        if version.as_str() > ANALYSIS_FORMAT_VERSION {
            return Err(AnalysisError::Pack(format!("Can not decode analysis data with version {version}")));
        }
        if kt.len() < 3 {
            return Err(AnalysisError::Pack("not enough analysis blobs".into()));
        }
        let b64 = base64::engine::general_purpose::STANDARD;
        let mut parts = vec![];
        for s in &kt[..3] {
            let raw = b64.decode(s).map_err(|e| AnalysisError::Pack(e.to_string()))?;
            parts.push(gzip_decompress(&raw)?);
        }
        let main: Value = serde_json::from_slice(&parts[2]).map_err(|e| AnalysisError::Pack(e.to_string()))?;
        let policy = unpack_floats(&parts[1], squares + 1)?;
        let ownership = unpack_floats(&parts[0], squares)?;
        let Some(m) = main.as_object() else { return mal("main data is not an object") };
        let a = &mut self.nodes[id].analysis;
        a.moves = m.get("moves").and_then(|v| v.as_object()).cloned().unwrap_or_default();
        a.root = m.get("root").and_then(|v| v.as_object()).cloned();
        a.completed = m.get("completed").and_then(|v| v.as_bool()).unwrap_or(false);
        a.policy = policy;
        a.ownership = ownership;
        Ok(true)
    }
}

pub fn pack_floats(list: Option<&[Value]>) -> Result<Vec<u8>, AnalysisError> {
    let Some(list) = list else { return Ok(vec![]) };
    let mut out = Vec::with_capacity(list.len() * 2);
    for v in list {
        let Some(f) = fl(v) else { return Err(AnalysisError::Pack("non-numeric value".into())) };
        let h = f64_to_f16_bits(f);
        if h & 0x7c00 == 0x7c00 && f.is_finite() {
            return Err(AnalysisError::Pack("float too large to pack with e format".into()));
        }
        out.extend_from_slice(&h.to_le_bytes());
    }
    Ok(out)
}

pub fn f64_to_f16_bits(x: f64) -> u16 {
    let b = x.to_bits();
    let sign = ((b >> 63) as u16) << 15;
    let e = ((b >> 52) & 0x7ff) as i32;
    let m = b & ((1u64 << 52) - 1);
    if e == 0x7ff {
        return sign | 0x7c00 | if m != 0 { 0x200 } else { 0 };
    }
    if e == 0 {
        return sign;
    }
    let ex = e - 1023;
    let mant = (m | (1 << 52)) as u128;
    if ex > 15 {
        return sign | 0x7c00;
    }
    let (sh, base): (u32, u128) = if ex >= -14 { (42, ((ex + 14) as u128) << 10) } else { (42 + (-14 - ex) as u32, 0) };
    let (mut q, rem, half) = if sh >= 100 { (0u128, mant, 1u128 << 100) } else { (mant >> sh, mant & ((1u128 << sh) - 1), 1u128 << (sh - 1)) };
    if rem > half || (rem == half && q & 1 == 1) {
        q += 1;
    }
    let r = base + q;
    if r >= 0x7c00 { sign | 0x7c00 } else { sign | r as u16 }
}

pub fn unpack_floats(data: &[u8], num: usize) -> Result<Option<Vec<Value>>, AnalysisError> {
    if data.is_empty() {
        return Ok(None);
    }
    if data.len() != num * 2 {
        return Err(AnalysisError::Pack(format!("unpack requires a buffer of {} bytes", num * 2)));
    }
    Ok(Some(
        data.chunks_exact(2)
            .map(|c| Value::from(half::f16::from_bits(u16::from_le_bytes([c[0], c[1]])).to_f64()))
            .collect(),
    ))
}

pub fn gzip_compress(data: &[u8], mtime: u32) -> Vec<u8> {
    let mut out = vec![0x1f, 0x8b, 8, 0];
    out.extend_from_slice(&mtime.to_le_bytes());
    out.extend_from_slice(&[2, 255]);
    out.extend_from_slice(&raw_deflate9(data));
    let mut crc = flate2::Crc::new();
    crc.update(data);
    out.extend_from_slice(&crc.sum().to_le_bytes());
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
    out
}

#[cfg(sys_zlib)]
fn raw_deflate9(data: &[u8]) -> Vec<u8> {
    use std::os::raw::{c_char, c_int, c_uint, c_ulong, c_void};
    #[repr(C)]
    struct ZStream {
        next_in: *const u8,
        avail_in: c_uint,
        total_in: c_ulong,
        next_out: *mut u8,
        avail_out: c_uint,
        total_out: c_ulong,
        msg: *const c_char,
        state: *mut c_void,
        zalloc: *mut c_void,
        zfree: *mut c_void,
        opaque: *mut c_void,
        data_type: c_int,
        adler: c_ulong,
        reserved: c_ulong,
    }
    unsafe extern "C" {
        fn deflateInit2_(s: *mut ZStream, level: c_int, method: c_int, wbits: c_int, mem: c_int, strategy: c_int, version: *const c_char, size: c_int) -> c_int;
        fn deflate(s: *mut ZStream, flush: c_int) -> c_int;
        fn deflateEnd(s: *mut ZStream) -> c_int;
    }
    let mut z: ZStream = unsafe { std::mem::zeroed() };
    let mut out = vec![];
    let mut buf = vec![0u8; 65536];
    unsafe {
        let rc = deflateInit2_(&mut z, 9, 8, -15, 8, 0, c"1.2.11".as_ptr(), std::mem::size_of::<ZStream>() as c_int);
        assert_eq!(rc, 0, "deflateInit2");
        z.next_in = data.as_ptr();
        z.avail_in = data.len() as c_uint;
        loop {
            z.next_out = buf.as_mut_ptr();
            z.avail_out = buf.len() as c_uint;
            let rc = deflate(&mut z, 4);
            out.extend_from_slice(&buf[..buf.len() - z.avail_out as usize]);
            if rc == 1 {
                break;
            }
            assert!(rc == 0 || rc == -5, "deflate failed");
        }
        deflateEnd(&mut z);
    }
    out
}

#[cfg(not(sys_zlib))]
fn raw_deflate9(data: &[u8]) -> Vec<u8> {
    use flate2::{Compress, Compression, FlushCompress};
    let mut c = Compress::new(Compression::new(9), false);
    let mut out = vec![];
    let mut buf = vec![0u8; 65536];
    let mut input = data;
    loop {
        let (bi, bo) = (c.total_in(), c.total_out());
        let status = c.compress(input, &mut buf, FlushCompress::Finish).expect("deflate");
        out.extend_from_slice(&buf[..(c.total_out() - bo) as usize]);
        input = &input[(c.total_in() - bi) as usize..];
        if status == flate2::Status::StreamEnd {
            break;
        }
    }
    out
}

pub fn gzip_decompress(data: &[u8]) -> Result<Vec<u8>, AnalysisError> {
    use std::io::Read;
    let mut out = vec![];
    flate2::read::GzDecoder::new(data).read_to_end(&mut out).map_err(|e| AnalysisError::Pack(e.to_string()))?;
    Ok(out)
}
