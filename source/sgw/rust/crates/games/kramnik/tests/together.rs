// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_sgwplay::local::child_role_with;
use iq_sgwplay::seats::{Plan, Seat, plan_from_text};
use kramnik::together::*;
use kramnik::{Board, Color, from_fen};
use serde_json::{Value, json};
use std::path::Path;

fn records() -> Vec<Value> {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tools/kramnik/together.jsonl");
    std::fs::read_to_string(p).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect()
}

struct Rec {
    calls: Vec<Value>,
    avail: Vec<String>,
    host_ok: bool,
    link: Option<i64>,
    turn: Color,
    human: Color,
    orient: Color,
    over: bool,
    board: Board,
}

impl Rec {
    fn new(avail: &[String], host_ok: bool, board: Board, human: Color, orient: Color, over: bool) -> Rec {
        Rec { calls: vec![], avail: avail.to_vec(), host_ok, link: None, turn: Color::W, human, orient, over, board }
    }
    fn rec(&mut self, v: Value) {
        self.calls.push(v);
    }
}

impl TogetherHost for Rec {
    fn my_name(&self) -> String {
        "Me".into()
    }
    fn start_joining(&mut self, name: &str, host: Option<&str>, port: Option<i64>, password: &str) {
        self.rec(json!(["join", name, host, port, password]));
    }
    fn start_hosting(&mut self, name: &str, port: i64, colour: &str, password: &str, address: Option<&str>) -> bool {
        self.rec(json!(["host", name, port, colour, password, address]));
        if self.host_ok {
            self.link = Some(40000 + self.calls.len() as i64);
        }
        self.host_ok
    }
    fn link_port(&self) -> i64 {
        self.link.unwrap()
    }
    fn has_link(&self) -> bool {
        self.link.is_some()
    }
    fn leave_network(&mut self) {
        self.rec(json!(["leave_network"]));
        self.link = None;
    }
    fn pad_available(&self, path: &str) -> bool {
        self.avail.iter().any(|p| p == path)
    }
    fn add_driver(&mut self, path: &str, colour: &str) {
        self.rec(json!(["driver", path, colour]));
    }
    fn detach_driver(&mut self, path: &str) {
        self.rec(json!(["detach", path]));
    }
    fn pad_key(&mut self) {
        self.rec(json!(["pad_key"]));
    }
    fn hide_pad_key(&mut self) {
        self.rec(json!(["hide_key"]));
    }
    fn pad_key_pressed(&mut self, name: &str) {
        self.rec(json!(["key_pressed", name]));
    }
    fn stop_players(&mut self) {
        self.rec(json!(["stop_all"]));
    }
    fn start_player(&mut self, seat: &Seat, host: &str, port: i64, token: &str) {
        self.rec(json!(["start_player", seat.to_json(), host, port, token]));
    }
    fn set_note(&mut self, text: &str) {
        self.rec(json!(["note", text]));
    }
    fn render(&mut self) {
        self.rec(json!(["render"]));
    }
    fn set_mode(&mut self, mode: &str) {
        self.rec(json!(["mode", if mode == "human" { 1 } else { 0 }]));
    }
    fn set_side(&mut self, colour: &str) {
        self.rec(json!(["side", if colour == "w" { 0 } else { 1 }]));
    }
    fn new_game(&mut self) {
        self.rec(json!(["new_game"]));
    }
    fn orient(&self) -> Color {
        self.orient
    }
    fn game_turn(&self) -> Color {
        self.turn
    }
    fn game_human(&self) -> Color {
        self.human
    }
    fn game_over(&self) -> bool {
        self.over
    }
    fn board(&self) -> Board {
        self.board
    }
    fn on_square(&mut self, i: usize, by: &str) {
        self.rec(json!(["on_square", i, by]));
    }
    fn clear_selection(&mut self) {
        self.rec(json!(["clear"]));
    }
    fn pad_cursor_changed(&mut self, c: Option<(usize, bool)>) {
        match c {
            None => self.rec(json!(["pad_cursor", null])),
            Some((i, live)) => {
                self.rec(json!(["pad_cursor", i]));
                self.rec(json!(["pad_cursor_live", live]));
            }
        }
    }
    fn place_on_screen(&mut self, screen: i64) {
        self.rec(json!(["place", screen]));
    }
    fn watch_host(&mut self) {
        self.rec(json!(["watch_host"]));
    }
}

fn pc(s: &str) -> PadColour {
    match s {
        "w" => PadColour::W,
        "b" => PadColour::B,
        _ => PadColour::Net,
    }
}

fn col(s: &str) -> Color {
    if s == "w" { Color::W } else { Color::B }
}

fn state(t: &Together) -> Value {
    json!({"local_net": t.local_net, "mouse": t.mouse_colour,
        "cursor": t.cursor.iter().map(|(k, v)| json!([k.ch().to_string(), v])).collect::<Vec<_>>(),
        "drivers": t.drivers.iter().map(|(p, c)| json!([p, c.text()])).collect::<Vec<_>>()})
}

fn strs(v: &Value) -> Vec<String> {
    v.as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect()
}

#[test]
fn together_identical() {
    kramnik::fixes::set_all(false);
    let (mut n, mut bad) = (0usize, vec![]);
    let start_board: Board = from_fen(kramnik::START_FEN).unwrap().0;
    let mut chk = |bad: &mut Vec<String>, what: String, py: &Value, rs: Value| {
        n += 1;
        if *py != rs {
            bad.push(format!("{what}: python {py} rust {rs}"));
        }
    };
    for r in records() {
        match r["t"].as_str().unwrap() {
            "apply" => {
                let plan = Plan::from_json(r["plan"].as_str().unwrap()).unwrap();
                let mut h = Rec::new(&strs(&r["avail"]), r["host_ok"].as_bool().unwrap(), start_board, Color::W, Color::W, false);
                let mut t = Together::new();
                if r["prior"].as_bool().unwrap() {
                    t.drivers = vec![("/dev/input/js7".into(), PadColour::W)];
                    t.cursor.insert(Color::W, 5);
                    t.mouse_colour = Some("w");
                    t.local_net = true;
                    t.screens_key_shown = true;
                    h.link = Some(1);
                }
                t.apply_plan(&mut h, &plan, &|| "tok8".to_string());
                let note = h.calls.iter().rev().find(|c| c[0] == "note").map(|c| c[1].clone()).unwrap_or(Value::Null);
                chk(&mut bad, format!("apply_plan calls {}", r["plan"].to_string().replace("\\n", " ")), &r["calls"], json!(h.calls.iter().filter(|c| c[0] != "place").collect::<Vec<_>>()));
                chk(&mut bad, "apply_plan state".into(), &r["state"], state(&t));
                chk(&mut bad, "apply_plan note".into(), &r["note"], note);
            }
            "pad" => {
                let board = from_fen(r["fen"].as_str().unwrap()).unwrap().0;
                let mut h = Rec::new(&[], true, board, col(r["human"].as_str().unwrap()), col(r["orient"].as_str().unwrap()), r["over"].as_bool().unwrap());
                let mut t = Together::new();
                t.drivers = r["drivers"].as_array().unwrap().iter().map(|d| (d[0].as_str().unwrap().to_string(), pc(d[1].as_str().unwrap()))).collect();
                t.screens_key_shown = true;
                for a in r["acts"].as_array().unwrap() {
                    match a[0].as_str().unwrap() {
                        "turn" => h.turn = col(a[1].as_str().unwrap()),
                        "show" => {
                            t.pad_show(&mut h);
                        }
                        "mouse" => chk(&mut bad, "mouse_may_move".into(), &a[2], json!(t.mouse_may_move(&h, a[1].as_str()))),
                        _ => {
                            let res = t.pad_key_press(&mut h, pc(a[1].as_str().unwrap()), a[2].as_str().unwrap(), a[3].as_bool().unwrap());
                            chk(&mut bad, "pad_key_press result".into(), &a[4], json!(res));
                            h.rec(json!(["clear"]));
                        }
                    }
                }
                chk(&mut bad, format!("pad calls {}", r["fen"]), &r["calls"], json!(h.calls));
                chk(&mut bad, "pad state".into(), &r["state"], state(&t));
            }
            "home" => {
                let board = from_fen(r["fen"].as_str().unwrap()).unwrap().0;
                let h = Rec::new(&[], true, board, Color::W, Color::W, false);
                chk(&mut bad, "pad_home".into(), &r["homes"], json!([Together::pad_home(&h, Color::W), Together::pad_home(&h, Color::B)]));
                let mut got = vec![];
                let mut h = h;
                for mouse in [None, Some("w"), Some("b")] {
                    let mut t = Together::new();
                    t.mouse_colour = mouse;
                    for turn in ["w", "b"] {
                        h.turn = col(turn);
                        for by in [None, Some("w")] {
                            got.push(json!([mouse, turn, by, t.mouse_may_move(&h, by)]));
                        }
                    }
                }
                chk(&mut bad, "mouse_may_move grid".into(), &r["mm"], Value::Array(got));
            }
            "home_empty" => {
                let h = Rec::new(&[], true, [None; 64], Color::W, Color::W, false);
                chk(&mut bad, "pad_home empty".into(), &r["homes"], json!([Together::pad_home(&h, Color::W), Together::pad_home(&h, Color::B)]));
            }
            "child" => {
                let env = r["env"].as_object().unwrap().clone();
                let get = |k: &str| env.get(k).and_then(Value::as_str).map(String::from);
                let mut h = Rec::new(&strs(&r["avail"]), true, start_board, Color::W, Color::W, false);
                h.link = Some(7778);
                let mut t = Together::new();
                let res = start_child_with(&mut t, &mut h, child_role_with(&get, kramnik::net::DEFAULT_PORT as i64));
                chk(&mut bad, format!("start_child {}", r["env"]), &json!([r["res"], r["calls"], r["state"]]), json!([res, h.calls, state(&t)]));
            }
            "start" => {
                let plan = r["plan"].as_str().map(|s| plan_from_text(s)).unwrap_or(None);
                let lobby = r["lobby"].as_str().map_or(false, |s| !s.is_empty());
                let calls = match lobby_on_start_with(plan, lobby) {
                    StartAction::ApplyPlan(p) => vec![json!(["apply_plan", p.to_json()])],
                    StartAction::OpenLobby => vec![json!(["open_lobby"])],
                    StartAction::Nothing => vec![],
                };
                chk(&mut bad, format!("lobby_on_start {} {}", r["plan"], r["lobby"]), &r["calls"], json!(calls));
            }
            "announcer" => {
                let sock = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
                sock.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
                let dest = sock.local_addr().unwrap().port();
                let want: Vec<String> = r["log"].as_array().unwrap().iter().filter(|e| e[0] == "start").map(|e| e[1].as_str().unwrap().to_string()).collect();
                let mut a = LanAnnouncer::new();
                for (i, (port, title, name, mp, ver)) in [(47810, "Kramnik chess", "Zo\u{eb}", 2, "1.0"), (5, "", "", 2, ""), (47810, "t", "n", 4, "9.9")].into_iter().enumerate() {
                    a.start_to(port, title, name, mp, ver, vec!["127.0.0.1".into()], dest, std::time::Duration::from_millis(50)).unwrap();
                    let mut buf = [0u8; 2048];
                    let (len, _) = sock.recv_from(&mut buf).unwrap();
                    let got = String::from_utf8(buf[..len].to_vec()).unwrap().replace(&format!(", \"release\": \"{}\"", iq_common::release::version()), "");
                    chk(&mut bad, format!("beacon datagram {i}"), &json!(want[i]), json!(got));
                    chk(&mut bad, "announcer running".into(), &json!(true), json!(a.running()));
                }
                a.stop();
                chk(&mut bad, "announcer stopped".into(), &json!(false), json!(a.running()));
            }
            t => panic!("{t}"),
        }
    }
    println!("together: {n} comparisons, {} mismatches", bad.len());
    assert!(bad.is_empty(), "{} mismatches, first: {:#?}", bad.len(), &bad[..bad.len().min(3)]);
}
