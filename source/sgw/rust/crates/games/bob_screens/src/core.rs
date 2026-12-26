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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proto::sample;

    fn greeted() -> Core {
        let mut c = Core::new();
        let a = c.on_line(&proto::enc_bob_hello(1, 0, None));
        assert!(matches!(&a[0], Act::Send(s) if s.contains("bob-screens")));
        c
    }

    #[test]
    fn the_pads_start_asks_for_the_map_menu_only_between_screens() {
        assert!(Core::new().on_user(User::Menu).is_empty());
        let mut c = greeted();
        assert_eq!(c.on_user(User::Menu), vec![Act::Send("{\"menu\":{}}\n".into())]);
        let open = proto::enc_screen(5, "weather", 0, &proto::sample("weather").unwrap());
        assert!(!c.on_line(&open).is_empty());
        assert!(c.on_user(User::Menu).is_empty(), "a screen is open: the pad's Start belongs to it");
    }

    #[test]
    fn the_pads_other_buttons_reach_the_simple_campaign_bar_only_between_screens() {
        assert!(Core::new().on_user(User::MapKey("fly")).is_empty());
        let mut c = greeted();
        assert_eq!(c.on_user(User::MapKey("fly")), vec![Act::Send("{\"menu\":{\"key\":\"fly\"}}\n".into())]);
        let open = proto::enc_screen(5, "weather", 0, &proto::sample("weather").unwrap());
        assert!(!c.on_line(&open).is_empty());
        assert!(c.on_user(User::MapKey("pause")).is_empty(), "a screen is open: the pad belongs to it");
    }

    fn code(a: &[Act]) -> String {
        let Some(Act::Send(s)) = a.first() else { panic!("{a:?}") };
        let v: serde_json::Value = serde_json::from_str(s).unwrap();
        v["error"]["code"].as_str().unwrap().to_string()
    }

    #[test]
    fn hello_gets_a_hello_and_a_monitor() {
        let mut c = Core::new();
        let a = c.on_line(&proto::enc_bob_hello(1, 0, Some(2)));
        assert_eq!(a.len(), 2);
        assert_eq!(a[1], Act::Ui(UiCmd::Monitor(2)));
    }

    #[test]
    fn a_first_line_that_is_not_a_hello_is_a_protocol_error_and_closes() {
        let mut c = Core::new();
        let a = c.on_line(&proto::enc_screen(1, "orders", 0, &sample("orders").unwrap()));
        assert_eq!(code(&a), "protocol");
        assert!(a.contains(&Act::Close));
        let mut c = Core::new();
        let a = c.on_line("garbage");
        assert_eq!(code(&a), "protocol");
        assert!(a.contains(&Act::Close));
    }

    #[test]
    fn version_zero_is_refused_and_a_newer_bob_gets_version_1() {
        let mut c = Core::new();
        let a = c.on_line("{\"hello\":{\"from\":\"bob\",\"version\":0}}");
        assert_eq!(code(&a), "version");
        assert!(a.contains(&Act::Close));
        let mut c = Core::new();
        let a = c.on_line("{\"hello\":{\"from\":\"bob\",\"version\":5}}");
        assert!(matches!(&a[0], Act::Send(s) if s.contains("\"version\":1")));
    }

    #[test]
    fn a_screen_opens_the_window_and_the_answer_goes_back_once() {
        let mut c = greeted();
        let a = c.on_line(&proto::enc_screen(7, "orders", 30, &sample("orders").unwrap()));
        assert!(matches!(&a[0], Act::Ui(UiCmd::Open { id: 7, .. })));
        assert_eq!(c.open_id(), Some(7));
        let r = c.on_user(User::Result { id: 7, action: "continue".into(), extra: Default::default() });
        assert_eq!(r[0], Act::Send(proto::enc_result(7, "continue")));
        assert!(r.contains(&Act::Ui(UiCmd::Hide)));
        assert!(c.on_user(User::Result { id: 7, action: "continue".into(), extra: Default::default() }).is_empty(), "a second answer is dropped");
    }

    #[test]
    fn errors_for_a_bad_screen_bad_data_and_a_busy_screen_leave_the_connection_open() {
        let mut c = greeted();
        assert_eq!(code(&c.on_line(&proto::enc_screen(1, "map", 0, &serde_json::json!({})))), "bad_screen");
        assert_eq!(code(&c.on_line(&proto::enc_screen(2, "orders", 0, &serde_json::json!({"x": 1})))), "bad_data");
        assert!(c.open_id().is_none());
        c.on_line(&proto::enc_screen(3, "debrief", 0, &sample("debrief").unwrap()));
        let a = c.on_line(&proto::enc_screen(4, "orders", 0, &sample("orders").unwrap()));
        assert_eq!(code(&a), "busy");
        assert!(!a.contains(&Act::Close));
        assert_eq!(c.open_id(), Some(3), "the first screen stays open");
        assert_eq!(code(&c.on_line("{\"id\":9,\"event\":{}}")), "unsupported");
        assert!(c.on_line("{\"id\":3,\"update\":{}}").iter().any(|a| matches!(a, Act::Send(s) if s.contains("unsupported"))), "a modal screen takes no update");
    }

    #[test]
    fn a_live_screen_takes_updates_sends_events_and_closes_by_the_player_or_by_bob() {
        let mut c = greeted();
        let data = sample("squadlist").unwrap();
        let a = c.on_line(&proto::enc_screen_live(4, "squadlist", &data));
        assert!(matches!(&a[0], Act::Ui(UiCmd::Open { id: 4, .. })));
        let mut d2 = data.clone();
        d2["tabs"][0]["rows"] = serde_json::json!([]);
        assert!(matches!(&c.on_line(&proto::enc_update(4, &d2))[0], Act::Ui(UiCmd::Update { id: 4, .. })));
        assert_eq!(code(&c.on_line(&proto::enc_update(4, &serde_json::json!({"side": "raf"})))), "bad_data");
        assert!(c.on_line(&proto::enc_update(99, &d2)).is_empty(), "an update for a screen that is not open is ignored");
        let ev = serde_json::json!({"kind": "filter", "key": "ac", "value": 1});
        let r = c.on_user(User::Event { id: 4, event: ev.clone() });
        assert_eq!(r, vec![Act::Send(proto::enc_event(4, &ev))]);
        assert_eq!(c.open_id(), Some(4));
        let r = c.on_user(User::Result { id: 4, action: "close".into(), extra: Default::default() });
        assert_eq!(r[0], Act::Send(proto::enc_result(4, "close")));
        assert!(c.open_id().is_none());
        assert!(c.on_user(User::Event { id: 4, event: ev }).is_empty(), "no event after the close");
        c.on_line(&proto::enc_screen_live(5, "squadlist", &data));
        assert_eq!(c.on_line(&proto::enc_close(5, "dialog")), vec![Act::Ui(UiCmd::Hide), Act::Send(proto::enc_closed(5))]);
        let a = c.on_line(&proto::enc_screen_live(6, "squadrondetails", &sample("squadrondetails").unwrap()));
        assert!(matches!(&a[0], Act::Ui(UiCmd::Open { id: 6, .. })));
    }

    #[test]
    fn close_hides_and_is_acknowledged_cancel_is_forwarded_and_a_disconnect_hides() {
        let mut c = greeted();
        c.on_line(&proto::enc_screen(5, "orders", 0, &sample("orders").unwrap()));
        let a = c.on_line(&proto::enc_close(5, "timeout"));
        assert_eq!(a, vec![Act::Ui(UiCmd::Hide), Act::Send(proto::enc_closed(5))]);
        assert!(c.open_id().is_none());
        c.on_line(&proto::enc_screen(6, "orders", 0, &sample("orders").unwrap()));
        assert_eq!(c.on_user(User::Cancel { id: 6 })[0], Act::Send(proto::enc_cancel(6)));
        c.on_line(&proto::enc_screen(8, "orders", 0, &sample("orders").unwrap()));
        assert_eq!(c.on_disconnect(), vec![Act::Ui(UiCmd::Hide)]);
        assert!(c.open_id().is_none());
    }
}
