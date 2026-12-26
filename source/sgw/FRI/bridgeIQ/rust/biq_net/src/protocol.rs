// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::sha::sha256_hex;
use biq_core::models::*;
use iq_sgwplay::json::dumps;
use serde_json::{Map, Value, json};

pub const DEFAULT_PORT: i64 = 7777;
pub const HEARTBEAT_INTERVAL_MS: u64 = 5000;
pub const HEARTBEAT_TIMEOUT_MS: u64 = 60000;
pub const CONNECTION_TIMEOUT_MS: u64 = 10000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MessageType {
    ConnectRequest,
    ConnectAccept,
    ConnectReject,
    Disconnect,
    Heartbeat,
    HeartbeatAck,
    SeatList,
    SeatRequest,
    GameStart,
    DealStart,
    BidMade,
    CardPlayed,
    TrickComplete,
    TrickClear,
    BoardComplete,
    ClosedRoomIngested,
    StateRequest,
    AuthChallenge,
    StateResponse,
    ChatMessage,
    NextBoardVote,
    NextBoardVotes,
    ClaimMade,
    TableRules,
    Succession,
    PlayerLeft,
    Aids,
}

const NAMES: [(MessageType, &str); 27] = [
    (MessageType::ConnectRequest, "connect_request"),
    (MessageType::ConnectAccept, "connect_accept"),
    (MessageType::ConnectReject, "connect_reject"),
    (MessageType::Disconnect, "disconnect"),
    (MessageType::Heartbeat, "heartbeat"),
    (MessageType::HeartbeatAck, "heartbeat_ack"),
    (MessageType::SeatList, "seat_list"),
    (MessageType::SeatRequest, "seat_request"),
    (MessageType::GameStart, "game_start"),
    (MessageType::DealStart, "deal_start"),
    (MessageType::BidMade, "bid_made"),
    (MessageType::CardPlayed, "card_played"),
    (MessageType::TrickComplete, "trick_complete"),
    (MessageType::TrickClear, "trick_clear"),
    (MessageType::BoardComplete, "board_complete"),
    (MessageType::ClosedRoomIngested, "closed_room_ingested"),
    (MessageType::StateRequest, "state_request"),
    (MessageType::AuthChallenge, "auth_challenge"),
    (MessageType::StateResponse, "state_response"),
    (MessageType::ChatMessage, "chat_message"),
    (MessageType::NextBoardVote, "next_board_vote"),
    (MessageType::NextBoardVotes, "next_board_votes"),
    (MessageType::ClaimMade, "claim_made"),
    (MessageType::TableRules, "table_rules"),
    (MessageType::Succession, "succession"),
    (MessageType::PlayerLeft, "player_left"),
    (MessageType::Aids, "aids"),
];

pub fn make_my_aids(ids: &[String]) -> Message {
    Message::new(MessageType::Aids, json!({"ids": ids}))
}

pub fn make_table_aids(seats: &[(Seat, String, Vec<String>)], off: bool) -> Message {
    let v: Vec<Value> = seats.iter().map(|(s, n, ids)| json!({"seat": seat_to_char(*s).to_string(), "name": n, "ids": ids})).collect();
    Message::new(MessageType::Aids, json!({"seats": v, "off": off}))
}

pub fn aid_ids_of(p: &Value) -> Vec<String> {
    let ids = p.get("ids").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).collect::<Vec<_>>()).unwrap_or_default();
    iq_common::aids::clean(ids).into_iter().collect()
}

pub fn table_aids_of(p: &Value) -> (Vec<(Seat, String, Vec<String>)>, bool) {
    let seats = p
        .get("seats")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|e| {
                    let seat = e.get("seat").and_then(Value::as_str).and_then(|s| s.chars().next()).and_then(seat_from_char)?;
                    let name: String = e.get("name").and_then(Value::as_str).unwrap_or("").chars().take(40).collect();
                    Some((seat, name, aid_ids_of(e)))
                })
                .collect()
        })
        .unwrap_or_default();
    (seats, p.get("off").and_then(Value::as_bool).unwrap_or(false))
}

impl MessageType {
    pub fn as_str(self) -> &'static str {
        NAMES.iter().find(|(t, _)| *t == self).map(|(_, n)| *n).unwrap()
    }
    pub fn parse(s: &str) -> Option<MessageType> {
        NAMES.iter().find(|(_, n)| *n == s).map(|(t, _)| *t)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Message {
    pub ty: MessageType,
    pub payload: Value,
    pub sequence: i64,
}

impl Message {
    pub fn new(ty: MessageType, payload: Value) -> Message {
        Message { ty, payload, sequence: 0 }
    }

    pub fn to_line(&self) -> String {
        let v = json!({"type": self.ty.as_str(), "payload": self.payload, "sequence": self.sequence});
        let mut s = dumps(&v, None);
        s.push('\n');
        s
    }

    pub fn from_line(line: &str) -> Result<Message, String> {
        let v: Value = serde_json::from_str(line.trim()).map_err(|e| e.to_string())?;
        let ty = v.get("type").and_then(Value::as_str).and_then(MessageType::parse).ok_or("unknown message type")?;
        Ok(Message { ty, payload: v.get("payload").cloned().unwrap_or_else(|| json!({})), sequence: v.get("sequence").and_then(Value::as_i64).unwrap_or(0) })
    }

    pub fn str_of(&self, key: &str) -> String {
        self.payload.get(key).and_then(Value::as_str).unwrap_or("").to_string()
    }
}

pub fn password_hash(password: &str) -> String {
    let p = password.trim();
    if p.is_empty() { String::new() } else { sha256_hex(p.as_bytes()) }
}

pub fn make_connect_request(player_name: &str, requested_seat: &str, role: &str, app_version: &str, pw: &str) -> Message {
    Message::new(MessageType::ConnectRequest, json!({"player_name": player_name, "requested_seat": requested_seat, "role": role, "app_version": app_version, "pw": pw}))
}

pub fn make_connect_accept(server_name: &str, server_seat: &str, client_seat: &str, client_partner_seat: &str, role: &str) -> Message {
    Message::new(MessageType::ConnectAccept, json!({"server_name": server_name, "server_seat": server_seat, "client_seat": client_seat, "client_partner_seat": client_partner_seat, "role": role}))
}

pub fn with_colour(mut m: Message, colour: &str) -> Message {
    if !colour.is_empty() {
        m.payload["colour"] = json!(colour);
    }
    m
}

pub fn with_colours(mut m: Message, colours: &[(char, String)]) -> Message {
    let mut o = Map::new();
    for (c, k) in colours.iter().filter(|(_, k)| !k.is_empty()) {
        o.insert(c.to_string(), json!(k));
    }
    m.payload["colours"] = Value::Object(o);
    m
}

pub fn make_connect_reject(reason: &str, free_seats: Option<&[char]>, code: &str) -> Message {
    let mut p = Map::new();
    p.insert("reason".into(), json!(reason));
    if let Some(f) = free_seats {
        p.insert("free_seats".into(), json!(f.iter().map(|c| c.to_string()).collect::<Vec<_>>()));
    }
    if !code.is_empty() {
        p.insert("code".into(), json!(code));
    }
    Message::new(MessageType::ConnectReject, Value::Object(p))
}

pub fn make_seat_list(seats: &[(char, Option<String>)], host_seat: &str) -> Message {
    let mut m = Map::new();
    for (c, n) in seats {
        m.insert(c.to_string(), n.as_ref().map(|s| json!(s)).unwrap_or(Value::Null));
    }
    Message::new(MessageType::SeatList, json!({"seats": Value::Object(m), "host_seat": host_seat}))
}

pub fn make_seat_request(seat: &str) -> Message {
    Message::new(MessageType::SeatRequest, json!({"requested_seat": seat.to_uppercase()}))
}

pub fn make_game_start() -> Message {
    Message::new(MessageType::GameStart, json!({}))
}

pub fn make_disconnect(reason: &str) -> Message {
    Message::new(MessageType::Disconnect, json!({"reason": reason}))
}

pub const HOST_LEFT: &str = "host_left";

pub fn make_host_left() -> Message {
    Message::new(MessageType::Disconnect, json!({"reason": "Server shutting down", "code": HOST_LEFT}))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Heir {
    pub seat: Seat,
    pub name: String,
    pub addr: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Succession {
    pub port: u16,
    pub host_seat: Seat,
    pub host_name: String,
    pub order: Vec<Heir>,
    pub closed: Vec<Seat>,
    pub match_info: Option<Value>,
}

impl Succession {
    pub fn order_for(&self, host_addr: &str) -> Vec<Heir> {
        self.order
            .iter()
            .map(|h| {
                let local = h.addr.is_empty() || h.addr.starts_with("127.") || h.addr == "::1" || h.addr == "0.0.0.0";
                Heir { addr: if local { host_addr.to_string() } else { h.addr.clone() }, ..h.clone() }
            })
            .collect()
    }
}

pub fn make_succession(s: &Succession) -> Message {
    let order: Vec<Value> = s.order.iter().map(|h| json!({"seat": seat_to_char(h.seat).to_string(), "name": h.name, "addr": h.addr})).collect();
    let closed: Vec<String> = s.closed.iter().map(|c| seat_to_char(*c).to_string()).collect();
    Message::new(MessageType::Succession, json!({"port": s.port, "host_seat": seat_to_char(s.host_seat).to_string(), "host_name": s.host_name, "order": order, "closed": closed, "match": s.match_info.clone().unwrap_or(Value::Null)}))
}

pub fn succession_of(p: &Value) -> Result<Succession, String> {
    let seat = |v: Option<&Value>| v.and_then(Value::as_str).and_then(|x| x.chars().next()).and_then(seat_from_char);
    let order = p
        .get("order")
        .and_then(Value::as_array)
        .ok_or("no order")?
        .iter()
        .map(|h| Ok(Heir { seat: seat(h.get("seat")).ok_or("heir without a seat")?, name: h.get("name").and_then(Value::as_str).unwrap_or("").into(), addr: h.get("addr").and_then(Value::as_str).unwrap_or("").into() }))
        .collect::<Result<Vec<_>, String>>()?;
    Ok(Succession {
        port: p.get("port").and_then(Value::as_u64).filter(|x| *x > 0 && *x < 65536).ok_or("no port")? as u16,
        host_seat: seat(p.get("host_seat")).ok_or("no host seat")?,
        host_name: p.get("host_name").and_then(Value::as_str).unwrap_or("").into(),
        order,
        closed: p.get("closed").and_then(Value::as_array).map(|a| a.iter().filter_map(|c| seat(Some(c))).collect()).unwrap_or_default(),
        match_info: p.get("match").filter(|m| !m.is_null()).cloned(),
    })
}

pub fn make_player_left(seat: Seat, name: &str, words: &str, lost: bool, ask: bool) -> Message {
    Message::new(MessageType::PlayerLeft, json!({"seat": seat_to_char(seat).to_string(), "name": name, "words": words, "lost": lost, "ask": ask}))
}

pub fn make_heartbeat() -> Message {
    Message::new(MessageType::Heartbeat, json!({}))
}

pub fn make_heartbeat_ack() -> Message {
    Message::new(MessageType::HeartbeatAck, json!({}))
}

pub fn make_deal_start(board_number: i64, dealer: &str, vulnerability: &str, hands: Value) -> Message {
    Message::new(MessageType::DealStart, json!({"board_number": board_number, "dealer": dealer, "vulnerability": vulnerability, "hands": hands}))
}

pub fn put_systems(m: &mut Message, ns: &str, ew: &str) {
    if let Some(o) = m.payload.as_object_mut() {
        o.insert("ns_system".into(), json!(ns));
        o.insert("ew_system".into(), json!(ew));
    }
}

pub fn systems_of(p: &Value) -> Option<(String, String)> {
    let get = |k: &str| p.get(k).and_then(Value::as_str).filter(|s| !s.is_empty()).map(String::from);
    Some((get("ns_system")?, get("ew_system")?))
}

#[derive(Clone, Debug, PartialEq)]
pub struct TableRules {
    pub ns_system: String,
    pub ew_system: String,
    pub udca: bool,
    pub conv: Option<biq_core::game::SideConv>,
    pub match_info: Option<Value>,
}

fn lead_to_value(l: &biq_core::play::native_lead::LeadConv) -> Value {
    json!({"suit_ak_king": l.suit_ak_king, "kq_queen": l.kq_queen, "suit_small": l.suit_small, "mud": l.mud, "nt_ak_king": l.nt_ak_king, "nt_small": l.nt_small})
}

fn lead_from_value(v: &Value) -> biq_core::play::native_lead::LeadConv {
    let b = |k: &str| v.get(k).and_then(Value::as_bool).unwrap_or(false);
    let n = |k: &str| v.get(k).and_then(Value::as_u64).unwrap_or(0).min(3) as u8;
    biq_core::play::native_lead::LeadConv { suit_ak_king: b("suit_ak_king"), kq_queen: b("kq_queen"), suit_small: n("suit_small"), mud: b("mud"), nt_ak_king: b("nt_ak_king"), nt_small: n("nt_small") }
}

pub fn make_table_rules(r: &TableRules) -> Message {
    let conv = match &r.conv {
        Some(c) => json!({"att_up": c.att_up, "cnt_up": c.cnt_up, "lead": [lead_to_value(&c.lead[0]), lead_to_value(&c.lead[1])]}),
        None => Value::Null,
    };
    Message::new(MessageType::TableRules, json!({"ns_system": r.ns_system, "ew_system": r.ew_system, "udca": r.udca, "conv": conv, "match": r.match_info.clone().unwrap_or(Value::Null)}))
}

pub fn table_rules_of(p: &Value) -> Result<TableRules, String> {
    let text = |k: &str| p.get(k).and_then(Value::as_str).filter(|s| !s.is_empty()).map(String::from).ok_or_else(|| format!("no {k}"));
    let pair = |c: &Value, k: &str| -> Result<[bool; 2], String> {
        let a = c.get(k).and_then(Value::as_array).filter(|a| a.len() == 2).ok_or_else(|| format!("conv without {k}"))?;
        Ok([a[0].as_bool().unwrap_or(false), a[1].as_bool().unwrap_or(false)])
    };
    let conv = match p.get("conv") {
        Some(c) if !c.is_null() => {
            let l = c.get("lead").and_then(Value::as_array).filter(|a| a.len() == 2).ok_or("conv without lead")?;
            Some(biq_core::game::SideConv { att_up: pair(c, "att_up")?, cnt_up: pair(c, "cnt_up")?, lead: [lead_from_value(&l[0]), lead_from_value(&l[1])] })
        }
        _ => None,
    };
    Ok(TableRules { ns_system: text("ns_system")?, ew_system: text("ew_system")?, udca: p.get("udca").and_then(Value::as_bool).unwrap_or(false), conv, match_info: p.get("match").filter(|m| !m.is_null()).cloned() })
}

pub fn make_dummy_reveal(dummy_seat: Seat, hand: &[Card]) -> Message {
    Message::new(MessageType::DealStart, json!({"reveal_dummy": true, "dummy_seat": seat_to_char(dummy_seat).to_string(), "dummy_hand": hand_to_value(Some(hand))}))
}

pub fn make_partner_reveal(declarer: Seat, hand: &[Card]) -> Message {
    Message::new(MessageType::DealStart, json!({"reveal_dummy": true, "dummy_seat": seat_to_char(declarer).to_string(), "dummy_hand": hand_to_value(Some(hand)), "for_partner": true}))
}

pub fn make_bid_made(bidder: Seat, bid: &Bid) -> Message {
    Message::new(MessageType::BidMade, json!({"bidder": seat_to_char(bidder).to_string(), "bid": bid_to_value(bid)}))
}

pub fn make_card_played(player: Seat, card: Card) -> Message {
    Message::new(MessageType::CardPlayed, json!({"player": seat_to_char(player).to_string(), "card": card_to_value(card)}))
}

pub fn make_trick_complete(winner: Seat, declarer_tricks: i64, defense_tricks: i64) -> Message {
    Message::new(MessageType::TrickComplete, json!({"winner": seat_to_char(winner).to_string(), "trick_cards": [], "declarer_tricks": declarer_tricks, "defense_tricks": defense_tricks}))
}

pub fn make_board_complete(contract: Option<&Contract>, declarer_tricks: i64, ns_score: i64, ew_score: i64) -> Message {
    Message::new(MessageType::BoardComplete, json!({"contract": contract.map(contract_to_value).unwrap_or(Value::Null), "declarer_tricks": declarer_tricks, "ns_score": ns_score, "ew_score": ew_score}))
}

pub fn make_state_request() -> Message {
    Message::new(MessageType::StateRequest, json!({}))
}

pub fn make_state_response(board_state: Value) -> Message {
    Message::new(MessageType::StateResponse, json!({"board_state": board_state}))
}

pub fn make_chat_message(sender: &str, message: &str) -> Message {
    Message::new(MessageType::ChatMessage, json!({"sender": sender, "message": message}))
}

pub fn card_to_value(c: Card) -> Value {
    json!({"suit": suit_to_char(c.suit).to_string(), "rank": rank_to_char(c.rank).to_string()})
}

pub fn card_from_value(v: &Value) -> Result<Card, String> {
    let suit = v.get("suit").and_then(Value::as_str).and_then(|s| s.chars().next()).and_then(suit_from_char).ok_or("bad card suit")?;
    let rank = v.get("rank").and_then(Value::as_str).and_then(rank_from_str).ok_or("bad card rank")?;
    Ok(Card::new(suit, rank))
}

pub fn hand_to_value(cards: Option<&[Card]>) -> Value {
    match cards {
        Some(c) => json!({"cards": c.iter().map(|x| card_to_value(*x)).collect::<Vec<_>>()}),
        None => json!({"hidden": true, "count": 0}),
    }
}

pub fn hidden_hand_value(count: usize) -> Value {
    json!({"hidden": true, "count": count})
}

pub fn hand_from_value(v: &Value) -> Result<Vec<Card>, String> {
    if v.get("hidden").and_then(Value::as_bool).unwrap_or(false) {
        return Ok(vec![]);
    }
    v.get("cards").and_then(Value::as_array).ok_or("hand without cards")?.iter().map(card_from_value).collect()
}

pub fn bid_to_value(b: &Bid) -> Value {
    json!({"level": b.level, "suit": b.suit.map(|s| suit_to_char(s).to_string()), "is_pass": b.is_pass, "is_double": b.is_double, "is_redouble": b.is_redouble, "alert": b.alert, "explanation": b.explanation})
}

pub fn bid_from_value(v: &Value) -> Result<Bid, String> {
    let suit = match v.get("suit") {
        Some(Value::String(s)) if !s.is_empty() => Some(s.chars().next().and_then(suit_from_char).ok_or("bad bid suit")?),
        _ => None,
    };
    let flag = |k: &str| v.get(k).and_then(Value::as_bool).unwrap_or(false);
    Ok(Bid { level: v.get("level").and_then(Value::as_i64).unwrap_or(0), suit, is_pass: flag("is_pass"), is_double: flag("is_double"), is_redouble: flag("is_redouble"), alert: flag("alert"), explanation: v.get("explanation").and_then(Value::as_str).unwrap_or("").to_string(), rule_reason: String::new() })
}

pub fn contract_to_value(c: &Contract) -> Value {
    json!({"level": c.level, "suit": suit_to_char(c.suit).to_string(), "doubled": c.doubled, "redoubled": c.redoubled, "declarer": seat_to_char(c.declarer).to_string()})
}

pub fn contract_from_value(v: &Value) -> Result<Contract, String> {
    Ok(Contract {
        level: v.get("level").and_then(Value::as_i64).ok_or("contract level")? as _,
        suit: v.get("suit").and_then(Value::as_str).and_then(|s| s.chars().next()).and_then(suit_from_char).unwrap_or(NOTRUMP),
        doubled: v.get("doubled").and_then(Value::as_bool).unwrap_or(false),
        redoubled: v.get("redoubled").and_then(Value::as_bool).unwrap_or(false),
        declarer: v.get("declarer").and_then(Value::as_str).and_then(|s| s.chars().next()).and_then(seat_from_char).ok_or("contract declarer")?,
    })
}

fn trick_value(t: &Trick, with_winner: bool) -> Value {
    let cards: Vec<Value> = t.cards.iter().map(|c| card_to_value(*c)).collect();
    if with_winner {
        json!({"leader": seat_to_char(t.leader).to_string(), "cards": cards, "winner": t.winner.map(|w| seat_to_char(w).to_string())})
    } else {
        json!({"leader": seat_to_char(t.leader).to_string(), "cards": cards})
    }
}

pub fn board_to_value(b: &BoardState, hidden: &[Seat]) -> Value {
    let mut hands = Map::new();
    for seat in 0..4u8 {
        if let Some(h) = b.hands[seat as usize].as_ref() {
            let v = if hidden.contains(&seat) { hidden_hand_value(h.cards.len()) } else { hand_to_value(Some(&h.cards)) };
            hands.insert(seat_to_char(seat).to_string(), v);
        }
    }
    let mut m = Map::new();
    m.insert("board_number".into(), json!(b.board_number));
    m.insert("dealer".into(), json!(seat_to_char(b.dealer).to_string()));
    m.insert("vulnerability".into(), json!(b.vul().value()));
    m.insert("hands".into(), Value::Object(hands));
    m.insert("auction".into(), json!(b.auction.iter().map(bid_to_value).collect::<Vec<_>>()));
    m.insert("declarer_tricks".into(), json!(b.declarer_tricks));
    m.insert("defense_tricks".into(), json!(b.defense_tricks));
    if let Some(c) = &b.contract {
        m.insert("contract".into(), contract_to_value(c));
    }
    if let Some(t) = &b.current_trick {
        m.insert("current_trick".into(), trick_value(t, false));
    }
    m.insert("tricks".into(), json!(b.tricks.iter().map(|t| trick_value(t, true)).collect::<Vec<_>>()));
    Value::Object(m)
}

fn seat_of(v: &Value) -> Result<Seat, String> {
    v.as_str().and_then(|s| s.chars().next()).and_then(seat_from_char).ok_or_else(|| "bad seat".to_string())
}

pub fn board_from_value(v: &Value) -> Result<BoardState, String> {
    let mut b = BoardState::default();
    if let Some(h) = v.get("hands").and_then(Value::as_object) {
        for (k, hv) in h {
            let seat = seat_from_char(k.chars().next().ok_or("empty seat key")?).ok_or("bad seat key")?;
            b.hands[seat as usize] = Some(Hand { cards: hand_from_value(hv)? });
        }
    }
    b.vulnerability = Some(Vulnerability::from_value(v.get("vulnerability").and_then(Value::as_str).unwrap_or("None")).unwrap_or(Vulnerability::None));
    if let Some(a) = v.get("auction").and_then(Value::as_array) {
        b.auction = a.iter().map(bid_from_value).collect::<Result<_, _>>()?;
    }
    b.contract = match v.get("contract") {
        Some(c) if !c.is_null() => Some(contract_from_value(c)?),
        _ => None,
    };
    if let Some(ts) = v.get("tricks").and_then(Value::as_array) {
        for t in ts {
            let cards = t.get("cards").and_then(Value::as_array).ok_or("trick cards")?.iter().map(card_from_value).collect::<Result<Vec<_>, _>>()?;
            let winner = match t.get("winner") {
                Some(w) if !w.is_null() => Some(seat_of(w)?),
                _ => None,
            };
            b.tricks.push(Trick { cards, leader: seat_of(t.get("leader").ok_or("trick leader")?)?, winner });
        }
    }
    if let Some(ct) = v.get("current_trick").filter(|c| !c.is_null()) {
        let cards = ct.get("cards").and_then(Value::as_array).ok_or("trick cards")?.iter().map(card_from_value).collect::<Result<Vec<_>, _>>()?;
        b.current_trick = Some(Trick { cards, leader: seat_of(ct.get("leader").ok_or("trick leader")?)?, winner: None });
    }
    b.board_number = v.get("board_number").and_then(Value::as_i64).unwrap_or(1);
    b.dealer = match v.get("dealer") {
        Some(d) => seat_of(d)?,
        None => NORTH,
    };
    b.declarer_tricks = v.get("declarer_tricks").and_then(Value::as_i64).unwrap_or(0);
    b.defense_tricks = v.get("defense_tricks").and_then(Value::as_i64).unwrap_or(0);
    Ok(b)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoardRun {
    pub table: String,
    pub board_number: i64,
    pub pavlicek_id: String,
    pub hands: [Vec<Card>; 4],
    pub auction: Vec<Bid>,
    pub tricks: Vec<Trick>,
    pub contract: Option<Contract>,
    pub declarer_tricks: i64,
    pub ns_score: i64,
    pub ew_score: i64,
    pub played: bool,
    pub ns_system: String,
    pub ew_system: String,
    pub vulnerability: Option<Vulnerability>,
}

impl BoardRun {
    pub fn to_value(&self) -> Value {
        let mut hands = Map::new();
        for seat in 0..4u8 {
            hands.insert(seat_to_char(seat).to_string(), hand_to_value(Some(&self.hands[seat as usize])));
        }
        json!({
            "table": self.table,
            "board_number": self.board_number,
            "pavlicek_id": self.pavlicek_id,
            "hands": Value::Object(hands),
            "auction": self.auction.iter().map(bid_to_value).collect::<Vec<_>>(),
            "tricks": self.tricks.iter().map(|t| trick_value(t, true)).collect::<Vec<_>>(),
            "contract": self.contract.as_ref().map(contract_to_value).unwrap_or(Value::Null),
            "declarer_tricks": self.declarer_tricks,
            "ns_score": self.ns_score,
            "ew_score": self.ew_score,
            "played": self.played,
            "ns_bidding_system": self.ns_system,
            "ew_bidding_system": self.ew_system,
            "vulnerability": self.vulnerability.map(|v| json!(v.value())).unwrap_or(Value::Null),
        })
    }

    pub fn from_value(v: &Value) -> Result<BoardRun, String> {
        let mut hands: [Vec<Card>; 4] = Default::default();
        if let Some(h) = v.get("hands").and_then(Value::as_object) {
            for (k, hv) in h {
                let seat = seat_from_char(k.chars().next().ok_or("empty seat key")?).ok_or("bad seat key")?;
                hands[seat as usize] = hand_from_value(hv)?;
            }
        }
        let mut tricks = Vec::new();
        for t in v.get("tricks").and_then(Value::as_array).map(|a| a.as_slice()).unwrap_or(&[]) {
            let cards = t.get("cards").and_then(Value::as_array).ok_or("trick cards")?.iter().map(card_from_value).collect::<Result<Vec<_>, _>>()?;
            let winner = match t.get("winner") {
                Some(w) if !w.is_null() => Some(seat_of(w)?),
                _ => None,
            };
            tricks.push(Trick { cards, leader: seat_of(t.get("leader").ok_or("trick leader")?)?, winner });
        }
        let contract = match v.get("contract") {
            Some(c) if !c.is_null() => Some(contract_from_value(c)?),
            _ => None,
        };
        let auction = match v.get("auction").and_then(Value::as_array) {
            Some(a) => a.iter().map(bid_from_value).collect::<Result<Vec<_>, _>>()?,
            None => vec![],
        };
        let int = |k: &str| v.get(k).and_then(Value::as_i64).unwrap_or(0);
        let text = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        Ok(BoardRun {
            table: v.get("table").and_then(Value::as_str).unwrap_or("open").to_string(),
            board_number: int("board_number"),
            pavlicek_id: text("pavlicek_id"),
            hands,
            auction,
            tricks,
            contract,
            declarer_tricks: int("declarer_tricks"),
            ns_score: int("ns_score"),
            ew_score: int("ew_score"),
            played: v.get("played").and_then(Value::as_bool).unwrap_or(false),
            ns_system: text("ns_bidding_system"),
            ew_system: text("ew_bidding_system"),
            vulnerability: v.get("vulnerability").and_then(Value::as_str).and_then(Vulnerability::from_value),
        })
    }
}

pub fn make_closed_room_ingested(run: &BoardRun) -> Message {
    Message::new(MessageType::ClosedRoomIngested, json!({"board_run": run.to_value()}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_are_python_json_with_a_newline() {
        let mut m = make_heartbeat();
        m.sequence = 7;
        assert_eq!(m.to_line(), "{\"type\": \"heartbeat\", \"payload\": {}, \"sequence\": 7}\n");
        let m = make_connect_request("Ann", "N", "partner", "", "");
        assert_eq!(m.to_line(), "{\"type\": \"connect_request\", \"payload\": {\"player_name\": \"Ann\", \"requested_seat\": \"N\", \"role\": \"partner\", \"app_version\": \"\", \"pw\": \"\"}, \"sequence\": 0}\n");
        assert_eq!(Message::from_line(&m.to_line()).unwrap(), m);
        assert!(Message::from_line("{\"type\": \"nope\"}").is_err());
    }

    #[test]
    fn the_password_hash_is_sha256_of_the_trimmed_text() {
        assert_eq!(password_hash(""), "");
        assert_eq!(password_hash("   "), "");
        assert_eq!(password_hash(" abc "), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }

    #[test]
    fn a_bid_and_a_board_round_trip() {
        let b = Bid { level: 3, suit: Some(NOTRUMP), alert: true, explanation: "gambling \u{2660}".into(), ..Default::default() };
        assert_eq!(bid_from_value(&bid_to_value(&b)).unwrap(), b);
        assert_eq!(dumps(&bid_to_value(&pass_bid()), None), "{\"level\": 0, \"suit\": null, \"is_pass\": true, \"is_double\": false, \"is_redouble\": false, \"alert\": false, \"explanation\": \"\"}");
        let mut board = BoardState { board_number: 4, dealer: WEST, vulnerability: Some(Vulnerability::Both), ..Default::default() };
        board.hands[NORTH as usize] = Some(Hand { cards: vec![Card::new(SPADES, 0), Card::new(HEARTS, 12)] });
        board.hands[EAST as usize] = Some(Hand { cards: vec![Card::new(CLUBS, 4)] });
        board.auction.push(b);
        board.contract = Some(Contract { level: 3, suit: NOTRUMP, doubled: false, redoubled: false, declarer: SOUTH });
        board.tricks.push(Trick { cards: vec![Card::new(SPADES, 1); 4], leader: EAST, winner: Some(NORTH) });
        board.current_trick = Some(Trick { cards: vec![Card::new(HEARTS, 3)], leader: NORTH, winner: None });
        let v = board_to_value(&board, &[EAST]);
        assert_eq!(v["hands"]["E"], serde_json::json!({"hidden": true, "count": 1}));
        let back = board_from_value(&v).unwrap();
        assert_eq!(back.hands[EAST as usize].as_ref().unwrap().cards.len(), 0, "a hidden hand comes back empty");
        assert_eq!(back.hands[NORTH as usize], board.hands[NORTH as usize]);
        assert_eq!((back.auction.clone(), back.contract, back.tricks.clone(), back.current_trick.clone(), back.dealer, back.board_number), (board.auction.clone(), board.contract, board.tricks.clone(), board.current_trick.clone(), WEST, 4));
        assert_eq!(back.vul(), Vulnerability::Both);
    }

    #[test]
    fn table_rules_round_trip_and_carry_no_cards() {
        let mut lead = biq_core::play::native_lead::LeadConv::default();
        lead.kq_queen = true;
        lead.nt_small = 2;
        let r = TableRules {
            ns_system: "Precision90M".into(),
            ew_system: "StandardAcol".into(),
            udca: true,
            conv: Some(biq_core::game::SideConv { att_up: [true, false], cnt_up: [false, true], lead: [lead, Default::default()] }),
            match_info: Some(json!({"serial": 3, "scoring": "Pairs", "kept": false})),
        };
        let m = make_table_rules(&r);
        let back = Message::from_line(&m.to_line()).unwrap();
        assert_eq!(back.ty, MessageType::TableRules);
        assert_eq!(table_rules_of(&back.payload).unwrap(), r);
        let text = m.to_line();
        assert!(!text.contains("\"cards\"") && !text.contains("\"hands\""), "the rules carry no cards: {text}");
        let plain = TableRules { conv: None, match_info: None, ..r };
        assert_eq!(table_rules_of(&make_table_rules(&plain).payload).unwrap(), plain);
    }

    #[test]
    fn succession_round_trips_and_places_local_heirs_at_the_host() {
        let s = Succession {
            port: 7777,
            host_seat: EAST,
            host_name: "Ann".into(),
            order: vec![Heir { seat: NORTH, name: "Bob".into(), addr: "192.168.1.7".into() }, Heir { seat: SOUTH, name: "Cy".into(), addr: "127.0.0.1".into() }],
            closed: vec![WEST],
            match_info: Some(json!({"total": 16})),
        };
        let back = Message::from_line(&make_succession(&s).to_line()).unwrap();
        assert_eq!(back.ty, MessageType::Succession);
        let got = succession_of(&back.payload).unwrap();
        assert_eq!(got, s);
        let o = got.order_for("10.0.0.2");
        assert_eq!((o[0].addr.as_str(), o[1].addr.as_str()), ("192.168.1.7", "10.0.0.2"), "a guest on the host's computer is reached at the host's address");
        let m = make_player_left(WEST, "Carl", "at 21:04", true, true);
        assert_eq!(Message::from_line(&m.to_line()).unwrap().ty, MessageType::PlayerLeft);
        assert_eq!(make_host_left().str_of("code"), HOST_LEFT);
    }

    fn pass_bid() -> Bid {
        Bid { is_pass: true, ..Default::default() }
    }
}
