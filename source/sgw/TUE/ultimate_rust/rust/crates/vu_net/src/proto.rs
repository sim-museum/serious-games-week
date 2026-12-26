// SPDX-License-Identifier: MPL-2.0

use crate::snapshot::Snapshot;
use crate::wire::{R, W};

pub const U_PAD: u8 = 1;
pub const U_SNAP: u8 = 2;

#[derive(Clone, Debug, PartialEq)]
pub struct RosterEntry {
    pub n: u8,
    pub name: String,
    pub seat: i8,
    pub colour: String,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct StaticPlayer {
    pub height: f32,
    pub lefty: bool,
    pub number: u8,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct PickWire {
    pub name: String,
    pub pick: Option<(i8, i8, u8)>,
    pub ring: Option<(i8, i8, u8)>,
    pub colour: String,
}

pub const PICK_MAX: usize = 16;

fn put_e(w: &mut W, e: &Option<(i8, i8, u8)>) {
    match e {
        Some((t, s, l)) => {
            w.i8(*t).i8(*s).u8(*l);
        }
        None => {
            w.i8(-1).i8(0).u8(0);
        }
    }
}

fn get_e(r: &mut R) -> Option<Option<(i8, i8, u8)>> {
    let (t, s, l) = (r.i8()?, r.i8()?, r.u8()?);
    Some(if t < 0 { None } else { Some((t, s, l)) })
}

#[derive(Clone, Debug, PartialEq)]
pub enum Msg {
    Join { name: String, colour: String },
    Roster { you: u8, host_name: String, entries: Vec<RosterEntry>, seats: u8 },
    Setup { seed: i64, names: [String; 2], statics: Vec<StaticPlayer>, pickup: bool },
    Say { text: String },
    PadButton { index: u8, pressed: bool },
    Leave,
    Chat { text: String },
    Pick { on: bool, you: i8, note: String, humans: Vec<PickWire> },
    Controls { device: String, pad: bool },
    Lobby { started: bool, solo: bool, choosing: bool, choice: String, people: Vec<LobbyPerson>, settings: Vec<String>, hold: String },
    Turns { cur: u8, between: bool, players: Vec<TurnWire> },
    Ready { on: bool },
    Aids { ids: String },
    AidTable { off: bool, rows: Vec<(u8, Option<String>)> },
    Here { players: Vec<HerePlayer> },
    AutoDef { on: Vec<bool> },
}

pub const AUTO_DEF_MAX: usize = 8;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct HerePlayer {
    pub name: String,
    pub colour: String,
    pub controls: String,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct TurnWire {
    pub src: String,
    pub name: String,
    pub colour: String,
    pub tries: u16,
    pub made: u16,
}

pub const TURNS_MAX: usize = 16;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct LobbyPerson {
    pub name: String,
    pub controls: String,
    pub seat: i8,
    pub host: bool,
    pub ready: bool,
}

pub const LOBBY_MAX: usize = 16;

impl Msg {
    pub fn encode(&self) -> Vec<u8> {
        let mut w = W::new();
        match self {
            Msg::Join { name, colour } => {
                w.u8(1).str(name).str(colour);
            }
            Msg::Roster { you, host_name, entries, seats } => {
                w.u8(2).u8(*you).str(host_name).u8(*seats).u8(entries.len() as u8);
                for e in entries {
                    w.u8(e.n).str(&e.name).i8(e.seat);
                }
                for e in entries {
                    w.str(&e.colour);
                }
            }
            Msg::Setup { seed, names, statics, pickup } => {
                w.u8(3).u32(*seed as u32).u32((*seed >> 32) as u32).str(&names[0]).str(&names[1]).u8(statics.len() as u8);
                for s in statics {
                    w.f32(s.height).bool(s.lefty).u8(s.number);
                }
                w.bool(*pickup);
            }
            Msg::Say { text } => {
                w.u8(4).str(text);
            }
            Msg::PadButton { index, pressed } => {
                w.u8(5).u8(*index).bool(*pressed);
            }
            Msg::Leave => {
                w.u8(6);
            }
            Msg::Chat { text } => {
                w.u8(7).str(text);
            }
            Msg::Pick { on, you, note, humans } => {
                let n = humans.len().min(PICK_MAX);
                w.u8(8).bool(*on).i8(*you).str(note).u8(n as u8);
                for h in &humans[..n] {
                    w.str(&h.name);
                    put_e(&mut w, &h.pick);
                    put_e(&mut w, &h.ring);
                }
                for h in &humans[..n] {
                    w.str(&h.colour);
                }
            }
            Msg::Controls { device, pad } => {
                w.u8(9).str(device).bool(*pad);
            }
            Msg::Lobby { started, solo, choosing, choice, people, settings, hold } => {
                w.u8(10).bool(*started).bool(*solo).bool(*choosing).str(choice);
                let n = people.len().min(LOBBY_MAX);
                w.u8(n as u8);
                for p in &people[..n] {
                    w.str(&p.name).str(&p.controls).i8(p.seat).bool(p.host);
                }
                let n = settings.len().min(LOBBY_MAX);
                w.u8(n as u8);
                for t in &settings[..n] {
                    w.str(t);
                }
                for p in &people[..people.len().min(LOBBY_MAX)] {
                    w.bool(p.ready);
                }
                w.str(hold);
            }
            Msg::Turns { cur, between, players } => {
                let n = players.len().min(TURNS_MAX);
                w.u8(11).u8(*cur).bool(*between).u8(n as u8);
                for p in &players[..n] {
                    w.str(&p.src).str(&p.name).str(&p.colour).u16(p.tries).u16(p.made);
                }
            }
            Msg::Ready { on } => {
                w.u8(12).bool(*on);
            }
            Msg::Aids { ids } => {
                w.u8(13).str(ids);
            }
            Msg::AidTable { off, rows } => {
                let n = rows.len().min(LOBBY_MAX);
                w.u8(14).bool(*off).u8(n as u8);
                for (k, ids) in &rows[..n] {
                    w.u8(*k).bool(ids.is_some()).str(ids.as_deref().unwrap_or(""));
                }
            }
            Msg::Here { players } => {
                let n = players.len().min(LOBBY_MAX);
                w.u8(15).u8(n as u8);
                for p in &players[..n] {
                    w.str(&p.name).str(&p.colour).str(&p.controls);
                }
            }
            Msg::AutoDef { on } => {
                let n = on.len().min(AUTO_DEF_MAX);
                w.u8(16).u8(n as u8);
                for b in &on[..n] {
                    w.bool(*b);
                }
            }
        }
        w.buf
    }

    pub fn decode(b: &[u8]) -> Option<Msg> {
        let mut r = R::new(b);
        Some(match r.u8()? {
            1 => Msg::Join { name: r.str()?, colour: r.str().unwrap_or_default() },
            2 => {
                let you = r.u8()?;
                let host_name = r.str()?;
                let seats = r.u8()?;
                let n = r.u8()?;
                let mut entries = vec![];
                for _ in 0..n {
                    entries.push(RosterEntry { n: r.u8()?, name: r.str()?, seat: r.i8()?, colour: String::new() });
                }
                for e in entries.iter_mut() {
                    match r.str() {
                        Some(c) => e.colour = c,
                        None => break,
                    }
                }
                Msg::Roster { you, host_name, entries, seats }
            }
            3 => {
                let lo = r.u32()? as u64;
                let hi = r.u32()? as u64;
                let seed = ((hi << 32) | lo) as i64;
                let names = [r.str()?, r.str()?];
                let n = r.u8()?;
                let mut statics = vec![];
                for _ in 0..n {
                    statics.push(StaticPlayer { height: r.f32()?, lefty: r.bool()?, number: r.u8()? });
                }
                let pickup = r.bool().unwrap_or(false);
                Msg::Setup { seed, names, statics, pickup }
            }
            4 => Msg::Say { text: r.str()? },
            5 => Msg::PadButton { index: r.u8()?, pressed: r.bool()? },
            6 => Msg::Leave,
            7 => Msg::Chat { text: r.str()? },
            8 => {
                let on = r.bool()?;
                let you = r.i8()?;
                let note = r.str()?;
                let n = r.u8()? as usize;
                if n > PICK_MAX {
                    return None;
                }
                let mut humans = vec![];
                for _ in 0..n {
                    humans.push(PickWire { name: r.str()?, pick: get_e(&mut r)?, ring: get_e(&mut r)?, colour: String::new() });
                }
                for h in humans.iter_mut() {
                    match r.str() {
                        Some(c) => h.colour = c,
                        None => break,
                    }
                }
                Msg::Pick { on, you, note, humans }
            }
            9 => Msg::Controls { device: r.str()?, pad: r.bool()? },
            10 => {
                let (started, solo, choosing, choice) = (r.bool()?, r.bool()?, r.bool()?, r.str()?);
                let n = r.u8()? as usize;
                if n > LOBBY_MAX {
                    return None;
                }
                let mut people = vec![];
                for _ in 0..n {
                    people.push(LobbyPerson { name: r.str()?, controls: r.str()?, seat: r.i8()?, host: r.bool()?, ready: false });
                }
                let n = r.u8()? as usize;
                if n > LOBBY_MAX {
                    return None;
                }
                let mut settings = vec![];
                for _ in 0..n {
                    settings.push(r.str()?);
                }
                let mut old = false;
                for p in people.iter_mut() {
                    match r.bool() {
                        Some(b) => p.ready = b,
                        None => {
                            old = true;
                            break;
                        }
                    }
                }
                let hold = if old { String::new() } else { r.str().unwrap_or_default() };
                Msg::Lobby { started, solo, choosing, choice, people, settings, hold }
            }
            11 => {
                let (cur, between, n) = (r.u8()?, r.bool()?, r.u8()? as usize);
                if n > TURNS_MAX {
                    return None;
                }
                let mut players = vec![];
                for _ in 0..n {
                    players.push(TurnWire { src: r.str()?, name: r.str()?, colour: r.str()?, tries: r.u16()?, made: r.u16()? });
                }
                Msg::Turns { cur, between, players }
            }
            12 => Msg::Ready { on: r.bool()? },
            13 => Msg::Aids { ids: r.str()? },
            14 => {
                let off = r.bool()?;
                let n = r.u8()? as usize;
                if n > LOBBY_MAX {
                    return None;
                }
                let mut rows = vec![];
                for _ in 0..n {
                    let (k, told, ids) = (r.u8()?, r.bool()?, r.str()?);
                    rows.push((k, told.then_some(ids)));
                }
                Msg::AidTable { off, rows }
            }
            15 => {
                let n = r.u8()? as usize;
                if n > LOBBY_MAX {
                    return None;
                }
                let mut players = vec![];
                for _ in 0..n {
                    players.push(HerePlayer { name: r.str()?, colour: r.str()?, controls: r.str()? });
                }
                Msg::Here { players }
            }
            16 => {
                let n = r.u8()? as usize;
                if n > AUTO_DEF_MAX {
                    return None;
                }
                let mut on = vec![];
                for _ in 0..n {
                    on.push(r.bool()?);
                }
                Msg::AutoDef { on }
            }
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct PadState {
    pub seq: u16,
    pub ls: [f32; 2],
    pub rs: [f32; 2],
    pub lt: f32,
    pub rt: f32,
    pub right: [f32; 2],
    pub up: [f32; 2],
}

impl PadState {
    pub fn encode(&self) -> Vec<u8> {
        let mut w = W::new();
        w.u8(U_PAD).u16(self.seq);
        for v in [self.ls[0], self.ls[1], self.rs[0], self.rs[1], self.lt, self.rt, self.right[0], self.right[1], self.up[0], self.up[1]] {
            w.f32(v);
        }
        w.buf
    }
    pub fn decode(b: &[u8]) -> Option<PadState> {
        let mut r = R::new(b);
        if r.u8()? != U_PAD {
            return None;
        }
        let seq = r.u16()?;
        let mut v = [0f32; 10];
        for x in v.iter_mut() {
            *x = r.f32()?;
        }
        Some(PadState { seq, ls: [v[0], v[1]], rs: [v[2], v[3]], lt: v[4], rt: v[5], right: [v[6], v[7]], up: [v[8], v[9]] })
    }
}

pub const MAX_JOINER_PADS: usize = 2;

impl PadState {
    pub fn encode_list(pads: &[PadState]) -> Vec<u8> {
        let Some(first) = pads.first() else { return PadState::default().encode() };
        let mut b = first.encode();
        let rest = &pads[1..pads.len().min(MAX_JOINER_PADS)];
        if !rest.is_empty() {
            let mut w = W::new();
            w.u8(rest.len() as u8);
            for p in rest {
                let e = p.encode();
                w.buf.extend_from_slice(&e[1..]);
            }
            b.extend(w.buf);
        }
        b
    }
    pub fn decode_list(b: &[u8]) -> Option<Vec<PadState>> {
        let first = PadState::decode(b)?;
        let mut out = vec![first];
        const ONE: usize = 1 + 2 + 40;
        if b.len() > ONE {
            let n = (b[ONE] as usize).min(MAX_JOINER_PADS - 1);
            let mut at = ONE + 1;
            for _ in 0..n {
                let mut t = vec![U_PAD];
                let Some(chunk) = b.get(at..at + ONE - 1) else { break };
                t.extend_from_slice(chunk);
                let Some(p) = PadState::decode(&t) else { break };
                out.push(p);
                at += ONE - 1;
            }
        }
        Some(out)
    }
}

pub fn encode_snapshot(s: &Snapshot) -> Vec<u8> {
    let mut b = vec![U_SNAP];
    b.extend(s.encode());
    b
}

pub fn decode_snapshot(b: &[u8]) -> Option<Snapshot> {
    if b.first() != Some(&U_SNAP) {
        return None;
    }
    Snapshot::decode(&b[1..])
}
