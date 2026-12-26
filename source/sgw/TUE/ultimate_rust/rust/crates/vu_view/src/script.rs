// SPDX-License-Identifier: MPL-2.0

use crate::input::key_code_by_name;
use std::path::Path;

#[derive(Clone, Debug, PartialEq)]
pub enum Cmd {
    Key { code: i64, down: bool, ctrl: bool, shift: bool },
    PadButton { dev: i64, index: i64, down: bool },
    PadAxis { dev: i64, axis: i64, value: f64 },
    Ground(f32, f32),
    MouseMove,
    MouseButton { right: bool, down: bool },
    Set(String, String),
    Log(String),
    Text(String),
    Quit,
}

#[derive(Clone, Debug, Default)]
pub struct Script {
    pub cmds: Vec<(u64, Cmd)>,
}

fn button_index(s: &str) -> Option<i64> {
    use crate::bindings::jb::*;
    Some(match s.to_ascii_lowercase().as_str() {
        "a" => A,
        "b" => B,
        "x" => X,
        "y" => Y,
        "back" => BACK,
        "guide" => GUIDE,
        "start" => START,
        "l3" => LEFT_STICK,
        "r3" => RIGHT_STICK,
        "lb" => LEFT_SHOULDER,
        "rb" => RIGHT_SHOULDER,
        "up" => DPAD_UP,
        "down" => DPAD_DOWN,
        "left" => DPAD_LEFT,
        "right" => DPAD_RIGHT,
        n => return n.parse().ok(),
    })
}

fn axis_index(s: &str) -> Option<i64> {
    Some(match s.to_ascii_lowercase().as_str() {
        "lx" => 0,
        "ly" => 1,
        "rx" => 2,
        "ry" => 3,
        "lt" => 4,
        "rt" => 5,
        n => return n.parse().ok(),
    })
}

impl Script {
    pub fn load(p: &Path) -> Result<Script, String> {
        let t = std::fs::read_to_string(p).map_err(|e| e.to_string())?;
        Script::parse(&t)
    }

    pub fn parse(text: &str) -> Result<Script, String> {
        let mut cmds: Vec<(u64, Cmd)> = Vec::new();
        for (n, line) in text.lines().enumerate() {
            let line = line.split('#').next().unwrap().trim();
            if line.is_empty() {
                continue;
            }
            let w: Vec<&str> = line.split_whitespace().collect();
            let err = |m: &str| format!("line {}: {m}: {line}", n + 1);
            let at: u64 = w[0].parse().map_err(|_| err("a frame number first"))?;
            let what = *w.get(1).ok_or_else(|| err("a command"))?;
            let state = |s: Option<&&str>| -> Result<&'static str, String> {
                match s.copied() {
                    Some("down") => Ok("down"),
                    Some("up") => Ok("up"),
                    Some("tap") => Ok("tap"),
                    _ => Err(err("down, up or tap")),
                }
            };
            match what {
                "key" => {
                    let code = key_code_by_name(w.get(2).ok_or_else(|| err("a key"))?).ok_or_else(|| err("unknown key"))?;
                    let st = state(w.get(3))?;
                    let ctrl = w[4.min(w.len())..].contains(&"ctrl");
                    let shift = w[4.min(w.len())..].contains(&"shift");
                    if st != "up" {
                        cmds.push((at, Cmd::Key { code, down: true, ctrl, shift }));
                    }
                    if st != "down" {
                        cmds.push((if st == "tap" { at + 3 } else { at }, Cmd::Key { code, down: false, ctrl, shift }));
                    }
                }
                "pad" => {
                    let dev: i64 = w.get(2).and_then(|s| s.parse().ok()).ok_or_else(|| err("a pad number"))?;
                    if w.get(3) == Some(&"axis") {
                        let axis = axis_index(w.get(4).ok_or_else(|| err("an axis"))?).ok_or_else(|| err("unknown axis"))?;
                        let value: f64 = w.get(5).and_then(|s| s.parse().ok()).ok_or_else(|| err("a value"))?;
                        cmds.push((at, Cmd::PadAxis { dev, axis, value }));
                    } else {
                        let index = button_index(w.get(3).ok_or_else(|| err("a button"))?).ok_or_else(|| err("unknown button"))?;
                        let st = state(w.get(4))?;
                        if st != "up" {
                            cmds.push((at, Cmd::PadButton { dev, index, down: true }));
                        }
                        if st != "down" {
                            cmds.push((if st == "tap" { at + 3 } else { at }, Cmd::PadButton { dev, index, down: false }));
                        }
                    }
                }
                "mouse" => match w.get(2).copied() {
                    Some("ground") => {
                        let x = w.get(3).and_then(|s| s.parse().ok()).ok_or_else(|| err("x"))?;
                        let z = w.get(4).and_then(|s| s.parse().ok()).ok_or_else(|| err("z"))?;
                        cmds.push((at, Cmd::Ground(x, z)));
                    }
                    Some("move") => cmds.push((at, Cmd::MouseMove)),
                    Some(b @ ("left" | "right")) => {
                        cmds.push((at, Cmd::MouseButton { right: b == "right", down: true }));
                        cmds.push((at + 1, Cmd::MouseButton { right: b == "right", down: false }));
                    }
                    _ => return Err(err("ground, move, left or right")),
                },
                "set" => cmds.push((
                    at,
                    Cmd::Set(w.get(2).ok_or_else(|| err("a name"))?.to_string(), w.get(3).ok_or_else(|| err("a value"))?.to_string()),
                )),
                "log" => cmds.push((at, Cmd::Log(w[2..].join(" ")))),
                "type" => cmds.push((at, Cmd::Text(w[2..].join(" ")))),
                "quit" => cmds.push((at, Cmd::Quit)),
                _ => return Err(err("unknown command")),
            }
        }
        cmds.sort_by_key(|c| c.0);
        Ok(Script { cmds })
    }

    pub fn pads(&self) -> Vec<i64> {
        let mut v: Vec<i64> = self
            .cmds
            .iter()
            .filter_map(|(_, c)| match c {
                Cmd::PadButton { dev, .. } | Cmd::PadAxis { dev, .. } => Some(*dev),
                _ => None,
            })
            .collect();
        v.sort();
        v.dedup();
        v
    }
}
