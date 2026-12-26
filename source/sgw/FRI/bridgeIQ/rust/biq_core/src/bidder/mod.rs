// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::bidder_base::{AuctionState, HandEval};
use crate::bidding_systems::BiddingSystem;
use crate::models::{Bid, Hand};

pub mod nb_l0;
pub mod nb_l1b;
pub mod nb_l1c;
pub mod nb_l1a;
pub mod nb_l2;
pub mod nb_l34a;
pub mod nb_l34b;
pub mod nb_l5a;
pub mod nb_l5b;
pub mod nb_l6;
pub mod nb_top;
pub mod rules_24r2;
pub mod auction_context;
pub mod auction_inference;
pub mod callspec;
pub mod partner_model;
pub mod reason_text;
pub mod side_systems;
pub mod bid_sim;

#[derive(Clone, Debug, PartialEq)]
pub enum Val {
    None,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    Bid(Bid),
    List(Vec<Val>),
    Tuple(Vec<Val>),
}

impl From<bool> for Val {
    fn from(v: bool) -> Self {
        Val::Bool(v)
    }
}
impl From<i64> for Val {
    fn from(v: i64) -> Self {
        Val::Int(v)
    }
}
impl From<f64> for Val {
    fn from(v: f64) -> Self {
        Val::Float(v)
    }
}
impl From<String> for Val {
    fn from(v: String) -> Self {
        Val::Str(v)
    }
}
impl From<Bid> for Val {
    fn from(v: Bid) -> Self {
        Val::Bid(v)
    }
}
impl<T: Into<Val>> From<Option<T>> for Val {
    fn from(v: Option<T>) -> Self {
        v.map_or(Val::None, Into::into)
    }
}

pub struct Ctx {
    pub state: AuctionState,
    pub e: HandEval,
    pub system: BiddingSystem,
    pub hand: Hand,
}

pub type Fun = fn(&Ctx) -> Result<Val, String>;

pub fn registry() -> Vec<(&'static str, Fun)> {
    let mut v: Vec<(&'static str, Fun)> = Vec::new();
    v.extend_from_slice(nb_l0::FNS);
    v.extend_from_slice(nb_l1b::FNS);
    v.extend_from_slice(nb_l1c::FNS);
    v.extend_from_slice(nb_l1a::FNS);
    v.extend_from_slice(nb_l2::FNS);
    v.extend_from_slice(nb_l34a::FNS);
    v.extend_from_slice(nb_l34b::FNS);
    v.extend_from_slice(nb_l5a::FNS);
    v.extend_from_slice(nb_l5b::FNS);
    v.extend_from_slice(nb_l6::FNS);
    v.extend_from_slice(nb_top::FNS);
    v.extend_from_slice(auction_context::FNS);
    v.extend_from_slice(auction_inference::FNS);
    v.extend_from_slice(callspec::FNS);
    v.extend_from_slice(partner_model::FNS);
    v.extend_from_slice(reason_text::FNS);
    v.extend_from_slice(side_systems::FNS);
    v
}

pub fn find(name: &str) -> Option<Fun> {
    registry().into_iter().find(|(n, _)| *n == name).map(|(_, f)| f)
}
