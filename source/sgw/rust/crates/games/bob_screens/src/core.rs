// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::proto::{self, Bad, ScreenData, ToScreens};

#[derive(Debug, Clone, PartialEq)]
pub enum UiCmd {
    Open { id: u64, data: ScreenData },
    Update { id: u64, data: ScreenData },
    Hide,
    Monitor(i64),
}

#[derive(Debug, Clone, PartialEq)]
pub enum User {
    Result { id: u64, action: String, extra: serde_json::Map<String, serde_json::Value> },
    Cancel { id: u64 },
    Event { id: u64, event: serde_json::Value },
    Menu,
    MapKey(&'static str),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Act {
    Send(String),
    Ui(UiCmd),
    Close,
}

#[derive(Debug, Default)]
pub struct Core {
    greeted: bool,
    open: Option<u64>,
    name: String,
    live: bool,
}

impl Core {
    pub fn new() -> Core {
        Core::default()
    }

    pub fn open_id(&self) -> Option<u64> {
        self.open
    }

    fn fail(&mut self, b: Bad, close: bool) -> Vec<Act> {
        let mut v = vec![Act::Send(proto::enc_error(b.id, b.code, &b.message))];
        if close {
            v.push(Act::Ui(UiCmd::Hide));
            v.push(Act::Close);
        }
        v
    }

    pub fn on_line(&mut self, line: &str) -> Vec<Act> {
        let msg = match proto::parse_from_bob(line) {
            Ok(m) => m,
            Err(b) => {
                return self.fail(b, true);
            }
        };
        if !self.greeted {
            return match msg {
                ToScreens::Hello { version, screen, .. } if version >= 1 => {
                    self.greeted = true;
                    let mut v = vec![Act::Send(proto::enc_screens_hello(version.min(proto::VERSION)))];
                    if let Some(s) = screen {
                        v.push(Act::Ui(UiCmd::Monitor(s)));
                    }
                    v
                }
                ToScreens::Hello { version, .. } => self.fail(Bad { id: None, code: "version", message: format!("version {version} is not supported (1)") }, true),
                _ => self.fail(Bad { id: None, code: "protocol", message: "the first line must be a hello".into() }, true),
            };
        }
        match msg {
            ToScreens::Hello { .. } => self.fail(Bad { id: None, code: "protocol", message: "a second hello".into() }, true),
            ToScreens::Screen { id, name, data, live, .. } => {
                if !proto::SCREENS.contains(&name.as_str()) {
                    return self.fail(Bad { id: Some(id), code: "bad_screen", message: format!("unknown screen {name}") }, false);
                }
                if let Some(o) = self.open {
                    return self.fail(Bad { id: Some(id), code: "busy", message: format!("screen {o} is open") }, false);
                }
                match ScreenData::parse(&name, &data) {
                    Ok(d) => {
                        self.open = Some(id);
                        self.live = live || d.is_live();
                        self.name = name.clone();
                        vec![Act::Ui(UiCmd::Open { id, data: d })]
                    }
                    Err(m) => self.fail(Bad { id: Some(id), code: "bad_data", message: m }, false),
                }
            }
            ToScreens::Close { id, .. } => {
                if self.open == Some(id) {
                    self.open = None;
                    vec![Act::Ui(UiCmd::Hide), Act::Send(proto::enc_closed(id))]
                } else {
                    vec![Act::Send(proto::enc_closed(id))]
                }
            }
            ToScreens::Bye => vec![Act::Ui(UiCmd::Hide), Act::Close],
            ToScreens::Error { .. } => vec![Act::Ui(UiCmd::Hide), Act::Close],
            ToScreens::Update { id, data } => {
                if self.open != Some(id) {
                    return vec![];
                }
                if !self.live {
                    return self.fail(Bad { id: Some(id), code: "unsupported", message: "update is only for live screens".into() }, false);
                }
                match ScreenData::parse(&self.name, &data) {
                    Ok(d) => vec![Act::Ui(UiCmd::Update { id, data: d })],
                    Err(m) => self.fail(Bad { id: Some(id), code: "bad_data", message: m }, false),
                }
            }
            ToScreens::Reserved { id } => self.fail(Bad { id, code: "unsupported", message: "event goes from the screens to BoB, not the other way".into() }, false),
        }
    }

    pub fn on_user(&mut self, u: User) -> Vec<Act> {
        let id = match &u {
            User::Result { id, .. } | User::Cancel { id } | User::Event { id, .. } => *id,
            User::Menu => return if self.open.is_none() && self.greeted { vec![Act::Send(proto::enc_menu())] } else { vec![] },
            User::MapKey(k) => return if self.open.is_none() && self.greeted { vec![Act::Send(proto::enc_menu_key(k))] } else { vec![] },
        };
        if self.open != Some(id) {
            return vec![];
        }
        if let User::Event { id, event } = u {
            return if self.live { vec![Act::Send(proto::enc_event(id, &event))] } else { vec![] };
        }
        self.open = None;
        let line = match u {
            User::Result { id, action, extra } => proto::enc_result_with(id, &action, &extra),
            User::Cancel { id } => proto::enc_cancel(id),
            User::Event { .. } | User::Menu | User::MapKey(_) => return vec![],
        };
        vec![Act::Send(line), Act::Ui(UiCmd::Hide)]
    }

    pub fn on_disconnect(&mut self) -> Vec<Act> {
        self.open = None;
        self.greeted = false;
        vec![Act::Ui(UiCmd::Hide)]
    }
}

