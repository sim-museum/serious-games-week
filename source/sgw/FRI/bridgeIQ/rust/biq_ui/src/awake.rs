// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::together::{Net, Role};
use crate::Ctl;
use std::cell::RefCell;

pub const WHY: &str = "A game of Bridge is being played";

thread_local! {
    static AWAKE: RefCell<iq_common::awake::AwakeWhile> = RefCell::new(Default::default());
}

pub fn wanted(net: Option<&Net>, child: bool) -> bool {
    !child && net.is_some_and(|n| !n.room && !matches!(&n.role, Role::Host(h) if h.local))
}

impl Ctl {
    pub fn net_game_on(&self) -> bool {
        let s = self.shared.lock().unwrap();
        wanted(s.net.as_ref(), s.child.is_some())
    }

    pub fn keep_awake(&self) -> bool {
        let on = self.net_game_on();
        AWAKE.with(|w| w.borrow_mut().set(on, WHY));
        on
    }

    pub fn awake_state(&self) -> (bool, bool) {
        AWAKE.with(|w| {
            let w = w.borrow();
            (w.is_on(), w.held())
        })
    }

    pub fn release_awake(&self) {
        AWAKE.with(|w| w.borrow_mut().set(false, WHY));
    }
}
