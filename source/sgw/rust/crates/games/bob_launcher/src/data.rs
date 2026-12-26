// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq)]
pub struct Mission {
    pub idx: u32,
    pub side: u8,
    pub title: String,
    pub family: String,
}

pub const FAMILIES: [(&str, u32, u32); 6] = [
    ("Basic Training", 0, 4),
    ("Advanced Training", 5, 10),
    ("Dogfighting", 11, 15),
    ("Ground Attack", 16, 18),
    ("Interceptions", 19, 22),
    ("Historic", 23, 33),
];

pub fn family_of_index(idx: u32) -> &'static str {
    FAMILIES.iter().find(|f| idx >= f.1 && idx <= f.2).map_or(FAMILIES[5].0, |f| f.0)
}

pub fn builtin_missions() -> Vec<Mission> {
    const T: [(u8, &str); 34] = [
        (0, "Take-off"), (0, "Landing"), (0, "Circuits"), (0, "Squadron Take-off"), (0, "Squadron Landing"),
        (0, "Follow the Leader"), (0, "Formation Flying"), (0, "Free Flight"), (1, "Checking the Udet Buoys"),
        (0, "Landing - Engine Failure"), (0, "Landing - Heavy Damage"), (0, "Turkey Shoot"), (0, "One on One"),
        (0, "Random Advantage"), (0, "RAF Advantage"), (1, "LUF Advantage"), (1, "Dive Bomb Attack"), (1, "Anti-Shipping"),
        (1, "Low level attack"), (0, "Lone Fighter Vs Lone Bomber"), (0, "Front attack against Bombers"),
        (0, "Rear attack against Bombers"), (0, "Scattered Attackers, Scattered Escort"), (1, "Jul 19th - End of the Defiant"),
        (0, "Aug 13th - Eagle Day"), (1, "Aug 15th - Black Thursday Morning"), (0, "Aug 15th - Black Thursday Afternoon"),
        (0, "Sep 9th - London"), (0, "Sep 15th - Battle of Britain day"), (0, "August 12th - The raid on Portsmouth and Ventnor"),
        (0, "August 15th - Short Brothers Factory, Rochester."), (0, "August 18th - Airfield Attacks - Kenley"),
        (0, "August 18th - Airfield Attacks - South Coast"), (0, "Sep 25th - The raid on Filton"),
    ];
    T.iter().enumerate().map(|(i, (s, t))| Mission { idx: i as u32, side: *s, title: t.to_string(), family: family_of_index(i as u32).to_string() }).collect()
}

pub fn parse_qmlist(text: &str) -> Vec<Mission> {
    let mut out: Vec<Mission> = vec![];
    for line in text.lines() {
        let Some(rest) = line.split("[qmlist]").nth(1) else { continue };
        let field = |name: &str| -> Option<u32> {
            let at = rest.find(&format!("{name}="))? + name.len() + 1;
            rest[at..].split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()
        };
        let (Some(idx), Some(side)) = (field("idx"), field("plside")) else { continue };
        let title = rest.rfind('"').and_then(|e| rest[..e].rfind('"').map(|b| rest[b + 1..e].to_string()));
        let family = rest.find("family=\"").and_then(|at| {
            let from = at + "family=\"".len();
            rest[from..].find('"').map(|n| rest[from..from + n].to_string())
        });
        let Some(title) = title.filter(|t| t != "...") else { continue };
        if out.iter().any(|m| m.idx == idx) {
            continue;
        }
        let family = family.filter(|f| !f.is_empty()).unwrap_or_else(|| family_of_index(idx).to_string());
        out.push(Mission { idx, side: (side != 0) as u8, title, family });
    }
    out.sort_by_key(|m| m.idx);
    out
}

pub fn qmlist_path(get: &dyn Fn(&str) -> Option<String>) -> PathBuf {
    match get("BOB_LAUNCHER_QMLIST").filter(|v| !v.is_empty()) {
        Some(p) => PathBuf::from(p),
        None => crate::settings::own_dir(get).join("qmlist.txt"),
    }
}

pub fn missions(get: &dyn Fn(&str) -> Option<String>) -> Vec<Mission> {
    std::fs::read_to_string(qmlist_path(get)).ok().map(|t| parse_qmlist(&t)).filter(|m| !m.is_empty()).unwrap_or_else(builtin_missions)
}

pub const AIRCRAFT_RAF: [(&str, u32); 4] = [("Spitfire I", 0), ("Spitfire II", 1), ("Hurricane I", 2), ("Hurricane II", 3)];
pub const AIRCRAFT_LUFTWAFFE: [(&str, u32); 3] = [("Messerschmitt Bf 109", 6), ("Messerschmitt Bf 110", 7), ("Junkers Ju 87", 8)];

pub const TIMES: [(&str, u32); 4] = [("Dawn", 0), ("10:00", 1), ("14:00", 2), ("Dusk", 3)];
pub const WEATHER: [(&str, u32); 7] = [
    ("Clear", 0),
    ("Patchy cloud", 1),
    ("High cloud", 3),
    ("Hazy", 4),
    ("Low cloud", 2),
    ("Overcast", 5),
    ("Rain and low cloud", 6),
];

pub const AIRFIELDS_RAF: [(&str, u32); 24] = [
    ("Biggin Hill", 0x3379), ("Kenley", 0x3377), ("Hornchurch", 0x3376), ("Debden", 0x3375), ("North Weald", 0x3378),
    ("Northolt", 0x3374), ("Tangmere", 0x337a), ("Hawkinge", 0x336b), ("Manston", 0x336c), ("Lympne", 0x336d),
    ("Croydon", 0x3368), ("Gravesend", 0x336f), ("Martlesham Heath", 0x336a), ("Duxford", 0x3371), ("Middle Wallop", 0x3372),
    ("Filton", 0x3373), ("Westhampnett", 0x3361), ("Exeter", 0x3364), ("Coltishall", 0x337f), ("Hendon", 0x337b),
    ("Digby", 0x337c), ("Kirton", 0x337d), ("Wittering", 0x3370), ("Rochford", 0x3367),
];
pub const AIRFIELDS_LUFTWAFFE: [(&str, u32); 14] = [
    ("Abbeville", 0x34ff), ("Arques", 0x34fe), ("Audembert", 0x34fd), ("Caffiers", 0x34fb), ("Cocquelles", 0x34fa),
    ("Marquise", 0x34f3), ("St Omer", 0x34f0), ("Wissant", 0x34ef), ("Amiens", 0x34ec), ("Carquebut", 0x34e9),
    ("Caen", 0x34ea), ("Le Havre", 0x34e5), ("Lille", 0x34d8), ("Beauvais", 0x34de),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_engines_qmlist_text_is_read_by_index() {
        let t = "junk\n[qmlist] idx=1 plside=1 title=2234 mission=1291 \"Landing\"\n[qmlist] idx=0 plside=0 title=2234 mission=1290 \"Take-off\"\n[qmlist] idx=1 plside=1 title=1 mission=2 \"Landing\"\n[qmlist] idx=14 plside=0 ... \"...\"\n";
        let m = parse_qmlist(t);
        assert_eq!(m, vec![
            Mission { idx: 0, side: 0, title: "Take-off".into(), family: "Basic Training".into() },
            Mission { idx: 1, side: 1, title: "Landing".into(), family: "Basic Training".into() },
        ]);
        assert!(parse_qmlist("nothing here").is_empty());
    }

    #[test]
    fn the_built_in_table_has_the_engines_34_missions() {
        let m = builtin_missions();
        assert_eq!(m.len(), 34);
        assert_eq!((m[12].title.as_str(), m[12].side), ("One on One", 0));
        assert_eq!((m[15].title.as_str(), m[15].side), ("LUF Advantage", 1));
    }

    #[test]
    fn a_dump_with_families_names_them_and_the_mission_is_the_last_quoted_text() {
        let t = "[qmlist] idx=11 plside=0 title=2237 mission=1300 actype=0 plac=0 family=\"Dogfighting\" \"Turkey Shoot\"\n\
[qmlist] idx=12 plside=0 title=2237 mission=1301 actype=0 plac=0 family=\"Dogfighting\" \"One on One\"\n\
[qmlist] idx=23 plside=1 title=2240 mission=1400 actype=0 plac=0 family=\"Historic\" \"Jul 19th - End of the Defiant\"\n";
        let m = parse_qmlist(t);
        assert_eq!(m.len(), 3);
        assert_eq!((m[1].title.as_str(), m[1].family.as_str()), ("One on One", "Dogfighting"));
        assert_eq!((m[2].title.as_str(), m[2].family.as_str(), m[2].side), ("Jul 19th - End of the Defiant", "Historic", 1));
    }

    #[test]
    fn every_built_in_mission_has_its_family_by_range() {
        let m = builtin_missions();
        for (name, a, b) in FAMILIES {
            for i in a..=b {
                assert_eq!(m[i as usize].family, name, "mission {i}");
            }
        }
        assert_eq!(FAMILIES[5].2, 33);
        assert_eq!(parse_qmlist("[qmlist] idx=17 plside=1 title=1 mission=2 \"Anti-Shipping\"")[0].family, "Ground Attack");
    }
}
