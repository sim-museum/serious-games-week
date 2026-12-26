// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use serde_json::{json, Value};

use crate::App;

#[derive(Clone, Debug)]
pub struct Chat {
    pub log: iq_ui::chat::ChatLog,
    pub open: bool,
    pub watchers_may: bool,
    pub host_lets_me: bool,
    pub input: String,
    pub focus_req: i32,
}

impl Default for Chat {
    fn default() -> Chat {
        Chat { log: Default::default(), open: false, watchers_may: true, host_lets_me: true, input: String::new(), focus_req: 0 }
    }
}

pub const WATCHERS_MAY: &str = "Watchers may chat";
pub const NOT_NOW: &str = "The host has turned off chat for watchers";

impl App {
    pub fn chat_offered(&self) -> bool {
        self.net.is_some()
    }

    pub fn chat_shown(&self) -> bool {
        self.chat_offered() && (self.room.is_some() || (self.chat.open && !self.chat_dock()))
    }

    pub fn chat_dock(&self) -> bool {
        self.chat_offered() && self.room.is_none() && self.zen < 2
    }

    pub fn chat_toggle(&mut self) {
        if self.chat_dock() {
            self.chat.focus_req += 1;
        } else {
            self.chat.open = !self.chat.open;
        }
    }

    pub fn chat_can_write(&self) -> bool {
        self.chat_offered() && (!self.watching() || self.chat.host_lets_me)
    }

    pub fn chat_reset(&mut self) {
        self.chat.log.clear();
        self.chat.input.clear();
        self.chat.host_lets_me = true;
    }

    pub fn chat_send(&mut self, text: &str) -> bool {
        let Some(t) = iq_ui::chat::clean(text) else { return false };
        if !self.chat_can_write() {
            return false;
        }
        let watching = self.watching();
        let Some(n) = self.net.as_ref() else { return false };
        let n_is_host = n.link.is_host;
        let me = if n.name.trim().is_empty() { self.my_name() } else { n.name.clone() };
        let line = [("t", json!("chat")), ("text", json!(t)), ("name", json!(me))];
        if n.link.is_host {
            n.link.send(&line);
            n.link.send_watchers(&line);
            n.link.send_relay(&line);
        } else if !n.link.send(&line) {
            self.net_status("The chat line was not sent: the host is not connected.", true);
            return false;
        }
        self.chat.input.clear();
        if !watching || n_is_host {
            self.chat.log.push(&me, &t);
        }
        true
    }

    pub(crate) fn chat_heard(&mut self, msg: &serde_json::Map<String, Value>) {
        let Some(text) = msg.get("text").and_then(|v| v.as_str()).and_then(iq_ui::chat::clean) else { return };
        let Some(n) = self.net.as_ref() else { return };
        let name = msg.get("name").and_then(|v| v.as_str()).filter(|s| !s.trim().is_empty()).map(str::to_string).unwrap_or_else(|| n.link.peer_name());
        if n.link.is_host {
            n.link.send_watchers(&[("t", json!("chat")), ("text", json!(text)), ("name", json!(name))]);
            n.link.send_relay(&[("t", json!("chat")), ("text", json!(text)), ("name", json!(name))]);
        }
        let line = self.chat.log.push(&name, &text);
        self.net_status(line, false);
    }

    pub(crate) fn chat_from_watcher(&mut self, msg: &serde_json::Map<String, Value>) {
        if !self.chat.watchers_may {
            return;
        }
        let Some(text) = msg.get("text").and_then(|v| v.as_str()).and_then(iq_ui::chat::clean) else { return };
        let name = msg.get("name").and_then(|v| v.as_str()).filter(|s| !s.trim().is_empty()).unwrap_or("A watcher").to_string();
        let Some(n) = self.net.as_ref() else { return };
        let fields = [("t", json!("chat")), ("text", json!(text)), ("name", json!(name))];
        n.link.send(&fields);
        n.link.send_watchers(&fields);
        n.link.send_relay(&fields);
        let line = self.chat.log.push(&name, &text);
        self.net_status(line, false);
    }

    pub fn chat_toggle_watchers(&mut self) {
        self.chat.watchers_may = !self.chat.watchers_may;
    }

    pub fn chat_option_shown(&self) -> bool {
        self.net.as_ref().is_some_and(|n| n.link.is_host)
    }

    pub fn chat_placeholder(&self) -> String {
        if !self.chat_can_write() {
            NOT_NOW.into()
        } else if self.controls.takes_pads() {
            "Type a line to the table".into()
        } else {
            "Type a line to the table; Enter sends".into()
        }
    }

    pub fn chat_send_label(&self) -> String {
        if self.controls.takes_pads() { "Send".into() } else { "Send (Enter)".into() }
    }
}
