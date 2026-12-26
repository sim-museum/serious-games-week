// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::PathBuf;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Me {
    pub name: String,
    pub colour: String,
}

pub fn path() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".config/sgw/me.json")
}

pub fn load() -> Me {
    load_from(&path())
}

fn load_from(p: &std::path::Path) -> Me {
    let Ok(t) = std::fs::read_to_string(p) else { return Me::default() };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&t) else { return Me::default() };
    let get = |k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
    let name: String = get("name").chars().take(12).collect();
    let colour = crate::seats::current_colour(&get("colour")).to_string();
    let colour = if crate::seats::colour_rgb(&colour).is_some() { colour } else { String::new() };
    Me { name, colour }
}

pub fn remember(name: &str, colour: &str) {
    if !crate::local::is_child() {
        remember_to(&path(), name, colour);
    }
}

fn remember_to(p: &std::path::Path, name: &str, colour: &str) {
    let name: String = name.trim().chars().take(12).collect();
    if name.is_empty() {
        return;
    }
    let colour = if crate::seats::colour_rgb(colour).is_some() { colour } else { "" };
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let _ = std::fs::write(p, serde_json::json!({ "name": name, "colour": colour }).to_string());
}

pub fn colours_path() -> PathBuf {
    path().with_file_name("colours.json")
}

fn name_key(n: &str) -> String {
    n.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

fn colours_from(p: &std::path::Path) -> Vec<(String, String)> {
    let Ok(t) = std::fs::read_to_string(p) else { return vec![] };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&t) else { return vec![] };
    let mut out: Vec<(String, String)> = vec![];
    for e in v.get("players").and_then(|a| a.as_array()).into_iter().flatten() {
        let get = |k: &str| e.get(k).and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
        let (name, colour) = (get("name"), crate::seats::current_colour(&get("colour")).to_string());
        if name.is_empty() || crate::seats::colour_rgb(&colour).is_none() || out.iter().any(|o| name_key(&o.0) == name_key(&name)) {
            continue;
        }
        out.push((name, colour));
    }
    out
}

fn colours_to(p: &std::path::Path, list: &[(String, String)]) {
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let players: Vec<serde_json::Value> = list.iter().map(|(n, c)| serde_json::json!({ "name": n, "colour": c })).collect();
    let _ = std::fs::write(p, serde_json::json!({ "players": players }).to_string());
}

pub fn colours() -> Vec<(String, String)> {
    let mut v = colours_from(&colours_path());
    let me = load();
    if !me.name.trim().is_empty() && !me.colour.is_empty() && !v.iter().any(|o| name_key(&o.0) == name_key(&me.name)) {
        v.insert(0, (me.name, me.colour));
    }
    v
}

pub fn colour_of(name: &str) -> String {
    let k = name_key(name);
    if k.is_empty() {
        return String::new();
    }
    colours().into_iter().find(|o| name_key(&o.0) == k).map(|o| o.1).unwrap_or_default()
}

pub fn remember_colour(name: &str, colour: &str) {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    let colour = crate::seats::current_colour(colour);
    if name.is_empty() || crate::seats::colour_rgb(colour).is_none() {
        return;
    }
    let p = colours_path();
    let mut v = colours_from(&p);
    match v.iter_mut().find(|o| name_key(&o.0) == name_key(&name)) {
        Some(o) => o.1 = colour.to_string(),
        None => v.push((name.clone(), colour.to_string())),
    }
    colours_to(&p, &v);
    let me = load();
    if !crate::local::is_child() && name_key(&me.name) == name_key(&name) && me.colour != colour {
        remember_to(&path(), &me.name, colour);
    }
}

pub fn forget_colour(name: &str) {
    let p = colours_path();
    let mut v = colours_from(&p);
    v.retain(|o| name_key(&o.0) != name_key(name));
    colours_to(&p, &v);
    let me = load();
    if !crate::local::is_child() && name_key(&me.name) == name_key(name) && !me.colour.is_empty() {
        remember_to(&path(), &me.name, "");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_players_colour_is_kept_by_name() {
        let h = std::env::temp_dir().join(format!("iq_sgwplay_colours_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&h);
        let p = h.join("colours.json");
        assert!(colours_from(&p).is_empty());
        colours_to(&p, &[("Ann".into(), "sky".into()), ("ann ".into(), "red".into()), ("Bo".into(), "green".into()), ("Cy".into(), "purple".into())]);
        assert_eq!(colours_from(&p), [("Ann".to_string(), "sky".to_string()), ("Bo".into(), "violet".into())], "one per name; a retired colour comes back as its replacement; an unknown one is dropped");
        let _ = std::fs::remove_dir_all(&h);
    }

    #[test]
    fn a_name_and_colour_are_kept_for_next_time() {
        let h = std::env::temp_dir().join(format!("iq_sgwplay_me_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&h);
        let p = h.join(".config/sgw/me.json");
        assert_eq!(load_from(&p), Me::default(), "nothing yet");
        remember_to(&p, "  Ann the Brave and Bold ", "sky");
        assert_eq!(load_from(&p), Me { name: "Ann the Brav".into(), colour: "sky".into() });
        remember_to(&p, "", "red");
        assert_eq!(load_from(&p).name, "Ann the Brav", "an empty name changes nothing");
        remember_to(&p, "Bo", "purple");
        assert_eq!(load_from(&p), Me { name: "Bo".into(), colour: String::new() }, "an unknown colour is not kept");
        std::fs::write(&p, r#"{"name": "Cy", "colour": "green"}"#).unwrap();
        assert_eq!(load_from(&p).colour, "violet", "a saved green comes back violet");
        std::fs::write(&p, "not json").unwrap();
        assert_eq!(load_from(&p), Me::default());
        let _ = std::fs::remove_dir_all(&h);
    }
}

pub fn token() -> String {
    let p = path().with_file_name("player_token");
    if let Ok(t) = std::fs::read_to_string(&p) {
        let t = t.trim().to_string();
        if t.len() >= 16 {
            return t;
        }
    }
    use std::hash::{BuildHasher, Hasher};
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    h.write_u128(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0));
    h.write_u32(std::process::id());
    let a = h.finish();
    let mut h2 = std::collections::hash_map::RandomState::new().build_hasher();
    h2.write_u64(a);
    let t = format!("{:016x}{:016x}", a, h2.finish());
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let _ = std::fs::write(&p, &t);
    t
}
