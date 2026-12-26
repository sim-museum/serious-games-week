// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[macro_export]
macro_rules! aid_badges {
    ($board:expr, $viewer:expr, $badge:ident) => {{
        let v: Vec<$badge> = $board
            .badges($viewer)
            .into_iter()
            .map(|b| $badge { aid: b.aid.into(), label: b.label.into(), name: b.name.into(), colour: ::slint::Color::from_rgb_u8(b.colour[0], b.colour[1], b.colour[2]) })
            .collect();
        ::slint::ModelRc::new(::slint::VecModel::from(v))
    }};
}

#[macro_export]
macro_rules! aid_strip {
    ($board:expr, $viewer:expr, $row:ident) => {{
        let v: Vec<$row> = $board
            .strip($viewer)
            .into_iter()
            .map(|r| $row { name: r.name.into(), colour: ::slint::Color::from_rgb_u8(r.colour[0], r.colour[1], r.colour[2]), text: r.text.into(), any: r.any })
            .collect();
        ::slint::ModelRc::new(::slint::VecModel::from(v))
    }};
}
