// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub const AI_DEFAULT: &str = "ai:default";
pub const AI_HANDICAP: &str = "ai:handicap";
pub const AI_SCORELOSS: &str = "ai:scoreloss";
pub const AI_WEIGHTED: &str = "ai:p:weighted";
pub const AI_JIGO: &str = "ai:jigo";
pub const AI_ANTIMIRROR: &str = "ai:antimirror";
pub const AI_POLICY: &str = "ai:policy";
pub const AI_PICK: &str = "ai:p:pick";
pub const AI_LOCAL: &str = "ai:p:local";
pub const AI_TENUKI: &str = "ai:p:tenuki";
pub const AI_INFLUENCE: &str = "ai:p:influence";
pub const AI_TERRITORY: &str = "ai:p:territory";
pub const AI_RANK: &str = "ai:p:rank";
pub const AI_SIMPLE_OWNERSHIP: &str = "ai:simple";
pub const AI_SETTLE_STONES: &str = "ai:settle";
pub const AI_HUMAN: &str = "ai:human";
pub const AI_PRO: &str = "ai:pro";
pub const PRIORITY_EXTRA_AI_QUERY: i64 = 10_000;
pub const AI_CONFIG_DEFAULT: &str = AI_RANK;

pub const AI_STRATEGIES_ENGINE: [&str; 6] = [AI_DEFAULT, AI_HANDICAP, AI_SCORELOSS, AI_SIMPLE_OWNERSHIP, AI_JIGO, AI_ANTIMIRROR];
pub const AI_STRATEGIES_PICK: [&str; 6] = [AI_PICK, AI_LOCAL, AI_TENUKI, AI_INFLUENCE, AI_TERRITORY, AI_RANK];
pub const AI_STRATEGIES_POLICY: [&str; 8] = [AI_WEIGHTED, AI_POLICY, AI_PICK, AI_LOCAL, AI_TENUKI, AI_INFLUENCE, AI_TERRITORY, AI_RANK];
pub const AI_STRATEGIES: [&str; 16] = [AI_DEFAULT, AI_HANDICAP, AI_SCORELOSS, AI_SIMPLE_OWNERSHIP, AI_JIGO, AI_ANTIMIRROR, AI_WEIGHTED, AI_POLICY, AI_PICK, AI_LOCAL, AI_TENUKI, AI_INFLUENCE, AI_TERRITORY, AI_RANK, AI_HUMAN, AI_PRO];
pub const AI_STRATEGIES_RECOMMENDED_ORDER: [&str; 16] = [AI_DEFAULT, AI_HUMAN, AI_PRO, AI_RANK, AI_HANDICAP, AI_SIMPLE_OWNERSHIP, AI_SCORELOSS, AI_POLICY, AI_WEIGHTED, AI_JIGO, AI_ANTIMIRROR, AI_PICK, AI_LOCAL, AI_TENUKI, AI_TERRITORY, AI_INFLUENCE];
pub fn ai_strength(strategy: &str) -> Option<f64> {
    Some(match strategy {
        AI_DEFAULT | AI_ANTIMIRROR => 9.0,
        AI_POLICY => 5.0,
        AI_JIGO | AI_RANK | AI_HUMAN | AI_PRO => f64::NAN,
        AI_SCORELOSS | AI_WEIGHTED | AI_LOCAL => -4.0,
        AI_PICK | AI_TENUKI | AI_INFLUENCE | AI_TERRITORY => -7.0,
        AI_SIMPLE_OWNERSHIP | AI_SETTLE_STONES => 2.0,
        _ => return None,
    })
}

pub const CALIBRATED_RANK_ELO: &[(f64, f64)] = &[
    (-21.679482223451032, 18.0),
    (42.60243194422105, 17.0),
    (106.88434611189314, 16.0),
    (171.16626027956522, 15.0),
    (235.44817444723742, 14.0),
    (299.7300886149095, 13.0),
    (364.0120027825817, 12.0),
    (428.2939169502538, 11.0),
    (492.5758311179259, 10.0),
    (556.8577452855981, 9.0),
    (621.1396594532702, 8.0),
    (685.4215736209424, 7.0),
    (749.7034877886144, 6.0),
    (813.9854019562865, 5.0),
    (878.2673161239586, 4.0),
    (942.5492302916308, 3.0),
    (1006.8311444593029, 2.0),
    (1071.113058626975, 1.0),
    (1135.3949727946472, 0.0),
    (1199.6768869623193, -1.0),
    (1263.9588011299913, -2.0),
    (1700.0, -4.0),
];

pub const AI_WEIGHTED_ELO: &[(f64, f64)] = &[
    (0.5, 1591.5718897531551),
    (1.0, 1269.9896556526198),
    (1.25, 1042.25179764667),
    (1.5, 848.9410084463602),
    (1.75, 630.1483212024823),
    (2.0, 575.3637091858013),
    (2.5, 410.9747543504796),
    (3.0, 219.8667371799533),
];

pub const AI_SCORELOSS_ELO: &[(f64, f64)] = &[
    (0.0, 539.0),
    (0.05, 625.0),
    (0.1, 859.0),
    (0.2, 1035.0),
    (0.3, 1201.0),
    (0.4, 1299.0),
    (0.5, 1346.0),
    (0.75, 1374.0),
    (1.0, 1386.0),
];

pub const AI_LOCAL_ELO_GRID_XS: [f64; 8] = [0.0, 0.05, 0.1, 0.2, 0.3, 0.5, 0.75, 1.0];
pub const AI_LOCAL_ELO_GRID_YS: [f64; 6] = [0.0, 5.0, 10.0, 15.0, 25.0, 50.0];
pub const AI_LOCAL_ELO_GRID_M: [[f64; 8]; 6] = [
    [-204.0, 791.0, 1154.0, 1372.0, 1402.0, 1473.0, 1700.0, 1700.0],
    [174.0, 1094.0, 1191.0, 1384.0, 1435.0, 1522.0, 1700.0, 1700.0],
    [619.0, 1155.0, 1323.0, 1390.0, 1450.0, 1558.0, 1700.0, 1700.0],
    [975.0, 1289.0, 1332.0, 1401.0, 1461.0, 1575.0, 1700.0, 1700.0],
    [1344.0, 1348.0, 1358.0, 1467.0, 1477.0, 1616.0, 1700.0, 1700.0],
    [1425.0, 1474.0, 1489.0, 1524.0, 1571.0, 1700.0, 1700.0, 1700.0],
];

pub const AI_TENUKI_ELO_GRID_XS: [f64; 8] = [0.0, 0.05, 0.1, 0.2, 0.3, 0.5, 0.75, 1.0];
pub const AI_TENUKI_ELO_GRID_YS: [f64; 6] = [0.0, 5.0, 10.0, 15.0, 25.0, 50.0];
pub const AI_TENUKI_ELO_GRID_M: [[f64; 8]; 6] = [
    [47.0, 335.0, 530.0, 678.0, 830.0, 1070.0, 1376.0, 1700.0],
    [99.0, 469.0, 546.0, 707.0, 855.0, 1090.0, 1413.0, 1700.0],
    [327.0, 513.0, 605.0, 745.0, 875.0, 1110.0, 1424.0, 1700.0],
    [429.0, 519.0, 620.0, 754.0, 900.0, 1130.0, 1435.0, 1700.0],
    [492.0, 607.0, 682.0, 797.0, 1000.0, 1208.0, 1454.0, 1700.0],
    [778.0, 830.0, 909.0, 949.0, 1169.0, 1461.0, 1483.0, 1700.0],
];

pub const AI_TERRITORY_ELO_GRID_XS: [f64; 8] = [0.0, 0.05, 0.1, 0.2, 0.3, 0.5, 0.75, 1.0];
pub const AI_TERRITORY_ELO_GRID_YS: [f64; 6] = [0.0, 5.0, 10.0, 15.0, 25.0, 50.0];
pub const AI_TERRITORY_ELO_GRID_M: [[f64; 8]; 6] = [
    [34.0, 383.0, 566.0, 748.0, 980.0, 1264.0, 1527.0, 1700.0],
    [131.0, 450.0, 586.0, 826.0, 995.0, 1280.0, 1537.0, 1700.0],
    [291.0, 517.0, 627.0, 850.0, 1010.0, 1310.0, 1547.0, 1700.0],
    [454.0, 526.0, 696.0, 870.0, 1038.0, 1340.0, 1590.0, 1700.0],
    [491.0, 603.0, 747.0, 890.0, 1050.0, 1390.0, 1635.0, 1700.0],
    [718.0, 841.0, 1039.0, 1076.0, 1332.0, 1523.0, 1700.0, 1700.0],
];

pub const AI_INFLUENCE_ELO_GRID_XS: [f64; 8] = [0.0, 0.05, 0.1, 0.2, 0.3, 0.5, 0.75, 1.0];
pub const AI_INFLUENCE_ELO_GRID_YS: [f64; 6] = [0.0, 5.0, 10.0, 15.0, 25.0, 50.0];
pub const AI_INFLUENCE_ELO_GRID_M: [[f64; 8]; 6] = [
    [217.0, 439.0, 572.0, 768.0, 960.0, 1227.0, 1449.0, 1521.0],
    [302.0, 551.0, 580.0, 800.0, 1028.0, 1257.0, 1470.0, 1529.0],
    [388.0, 572.0, 619.0, 839.0, 1077.0, 1305.0, 1490.0, 1561.0],
    [467.0, 591.0, 764.0, 878.0, 1097.0, 1390.0, 1530.0, 1591.0],
    [539.0, 622.0, 815.0, 953.0, 1120.0, 1420.0, 1560.0, 1601.0],
    [772.0, 912.0, 958.0, 1145.0, 1318.0, 1511.0, 1577.0, 1623.0],
];

pub const AI_PICK_ELO_GRID_XS: [f64; 8] = [0.0, 0.05, 0.1, 0.2, 0.3, 0.5, 0.75, 1.0];
pub const AI_PICK_ELO_GRID_YS: [f64; 6] = [0.0, 5.0, 10.0, 15.0, 25.0, 50.0];
pub const AI_PICK_ELO_GRID_M: [[f64; 8]; 6] = [
    [-533.0, -515.0, -355.0, 234.0, 650.0, 1147.0, 1546.0, 1700.0],
    [-531.0, -450.0, -69.0, 347.0, 670.0, 1182.0, 1550.0, 1700.0],
    [-450.0, -311.0, 140.0, 459.0, 693.0, 1252.0, 1555.0, 1700.0],
    [-365.0, -82.0, 265.0, 508.0, 864.0, 1301.0, 1619.0, 1700.0],
    [-113.0, 273.0, 363.0, 641.0, 983.0, 1486.0, 1700.0, 1700.0],
    [514.0, 670.0, 870.0, 1128.0, 1305.0, 1550.0, 1700.0, 1700.0],
];
