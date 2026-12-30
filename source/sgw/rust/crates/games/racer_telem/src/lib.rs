// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub mod csv;
pub mod drive;
pub mod dump;
pub mod f16;
pub mod ld;
pub mod ldx;
pub mod reflog;
pub mod session;
pub mod stream;

pub fn is_space(c: char) -> bool {
    matches!(c, ' ' | '\t'..='\r' | '\u{85}' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{202f}' | '\u{205f}' | '\u{3000}')
}
pub fn strip(s: &str) -> &str { s.trim_matches(is_space) }
pub fn rstrip(s: &str) -> &str { s.trim_end_matches(is_space) }
pub fn lstrip(s: &str) -> &str { s.trim_start_matches(is_space) }
