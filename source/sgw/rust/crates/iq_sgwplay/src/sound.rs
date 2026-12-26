// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::Value;

#[derive(Clone, Debug, PartialEq)]
pub struct Sink {
    pub name: String,
    pub description: String,
    pub default: bool,
}

pub fn parse_pw_dump(json: &str) -> Vec<Sink> {
    let Ok(Value::Array(objs)) = serde_json::from_str::<Value>(json) else { return vec![] };
    let default = objs
        .iter()
        .filter(|o| o.get("type").and_then(Value::as_str) == Some("PipeWire:Interface:Metadata"))
        .filter(|o| o.pointer("/props/metadata.name").and_then(Value::as_str) == Some("default"))
        .flat_map(|o| o.get("metadata").and_then(Value::as_array).cloned().unwrap_or_default())
        .find(|m| m.get("key").and_then(Value::as_str) == Some("default.audio.sink"))
        .and_then(|m| m.pointer("/value/name").and_then(Value::as_str).map(String::from));
    objs.iter()
        .filter_map(|o| {
            let p = o.pointer("/info/props")?;
            if p.get("media.class").and_then(Value::as_str) != Some("Audio/Sink") {
                return None;
            }
            let name = p.get("node.name")?.as_str()?.to_string();
            let description = p.get("node.description").and_then(Value::as_str).unwrap_or(&name).to_string();
            Some(Sink { default: default.as_deref() == Some(name.as_str()), name, description })
        })
        .collect()
}

pub fn sinks() -> Vec<Sink> {
    let Ok(mut child) = Command::new("pw-dump").stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn() else { return vec![] };
    let mut out = String::new();
    let t0 = Instant::now();
    let mut so = child.stdout.take();
    let reader = std::thread::spawn(move || {
        let mut s = String::new();
        if let Some(o) = so.as_mut() {
            let _ = std::io::Read::read_to_string(o, &mut s);
        }
        s
    });
    loop {
        match child.try_wait() {
            Ok(Some(_)) | Err(_) => break,
            Ok(None) if t0.elapsed() > Duration::from_secs(2) => {
                let _ = child.kill();
                let _ = child.wait();
                break;
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(20)),
        }
    }
    if let Ok(s) = reader.join() {
        out = s;
    }
    parse_pw_dump(&out)
}

pub fn env_for(name: &str) -> Vec<(String, String)> {
    if name.is_empty() {
        return vec![];
    }
    vec![("PIPEWIRE_NODE".into(), name.into()), ("PULSE_SINK".into(), name.into())]
}

pub fn route_here(name: &str) {
    for (k, v) in env_for(name) {
        unsafe { std::env::set_var(k, v) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DUMP: &str = r#"[
      {"id": 30, "type": "PipeWire:Interface:Metadata", "props": {"metadata.name": "default"},
       "metadata": [{"subject": 0, "key": "default.audio.sink", "type": "Spa:String:JSON", "value": {"name": "alsa_output.pci-0000_c5_00.6.analog-stereo"}}]},
      {"id": 51, "type": "PipeWire:Interface:Node", "info": {"props": {"media.class": "Audio/Sink", "node.name": "alsa_output.pci-0000_c5_00.1.hdmi-stereo", "node.description": "Radeon HD Audio (HDMI)"}}},
      {"id": 52, "type": "PipeWire:Interface:Node", "info": {"props": {"media.class": "Audio/Sink", "node.name": "alsa_output.pci-0000_c5_00.6.analog-stereo", "node.description": "Ryzen HD Audio Analog Stereo"}}},
      {"id": 53, "type": "PipeWire:Interface:Node", "info": {"props": {"media.class": "Audio/Source", "node.name": "mic"}}}
    ]"#;

    #[test]
    fn outputs_come_from_pw_dump_with_the_default_marked() {
        let s = parse_pw_dump(DUMP);
        assert_eq!(s.len(), 2, "a microphone is not an output");
        assert_eq!((s[0].description.as_str(), s[0].default), ("Radeon HD Audio (HDMI)", false));
        assert!(s[1].default);
        assert!(parse_pw_dump("junk").is_empty());
    }

    #[test]
    fn the_environment_names_the_output_for_both_interfaces() {
        assert!(env_for("").is_empty());
        let e = env_for("alsa_output.usb-headset");
        assert!(e.contains(&("PIPEWIRE_NODE".into(), "alsa_output.usb-headset".into())) && e.contains(&("PULSE_SINK".into(), "alsa_output.usb-headset".into())));
    }
}
