// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub const APP_ID: &str = "seriousgamesweek";

pub fn version_line(pkg_version: &str) -> String {
    version_line_with(pkg_version, Some(&crate::release::version()))
}

pub fn version_line_with(pkg_version: &str, release: Option<&str>) -> String {
    match release.map(str::trim).filter(|b| !crate::release::is_dev(b)) {
        Some(b) => format!("Serious Games Week release {b} (program version {pkg_version})"),
        None => format!("Serious Games Week developer build (program version {pkg_version})"),
    }
}

