// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_data::carset::ini_get;

#[test]
fn empty_value_stays_empty() {
    let block = "\nName = Vanwall\nSound=\nCarGraphics = brabham\n";
    assert_eq!(ini_get(block, "Sound", true), "CarGraphics = brabham");
    assert_eq!(ini_get(block, "Sound", false), "");
    assert_eq!(ini_get(block, "Name", false), "Vanwall");
    assert_eq!(ini_get(block, "name", true), "Vanwall");
    assert_eq!(ini_get(block, "CarGraphics", false), "brabham");
    assert_eq!(ini_get("A = 1 \r\nB =  two words  \r\n", "B", false), "two words");
}
