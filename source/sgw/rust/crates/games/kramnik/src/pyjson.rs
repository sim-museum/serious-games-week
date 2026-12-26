// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use serde_json::Value;

fn push_str(o: &mut String, s: &str) {
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            '\u{8}' => o.push_str("\\b"),
            '\u{c}' => o.push_str("\\f"),
            c if (c as u32) < 0x20 || (c as u32) > 0x7e => {
                let mut b = [0u16; 2];
                for u in c.encode_utf16(&mut b) {
                    o.push_str(&format!("\\u{:04x}", u));
                }
            }
            c => o.push(c),
        }
    }
    o.push('"');
}

fn write(o: &mut String, v: &Value, indent: Option<usize>, level: usize) {
    let nl = |o: &mut String, lvl: usize| {
        if let Some(n) = indent {
            o.push('\n');
            o.push_str(&" ".repeat(n * lvl));
        }
    };
    match v {
        Value::Null => o.push_str("null"),
        Value::Bool(b) => o.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => o.push_str(&n.to_string()),
        Value::String(s) => push_str(o, s),
        Value::Array(a) => {
            if a.is_empty() {
                o.push_str("[]");
                return;
            }
            o.push('[');
            for (i, x) in a.iter().enumerate() {
                if i > 0 {
                    o.push_str(if indent.is_some() { "," } else { ", " });
                }
                nl(o, level + 1);
                write(o, x, indent, level + 1);
            }
            nl(o, level);
            o.push(']');
        }
        Value::Object(m) => {
            if m.is_empty() {
                o.push_str("{}");
                return;
            }
            o.push('{');
            for (i, (k, x)) in m.iter().enumerate() {
                if i > 0 {
                    o.push_str(if indent.is_some() { "," } else { ", " });
                }
                nl(o, level + 1);
                push_str(o, k);
                o.push_str(": ");
                write(o, x, indent, level + 1);
            }
            nl(o, level);
            o.push('}');
        }
    }
}

pub fn dumps(v: &Value, indent: Option<usize>) -> String {
    let mut o = String::new();
    write(&mut o, v, indent, 0);
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn python_format() {
        assert_eq!(dumps(&json!({"a": [1, 2.5], "b": "é"}), None), "{\"a\": [1, 2.5], \"b\": \"\\u00e9\"}");
        assert_eq!(dumps(&json!({"a": [1], "b": {}}), Some(1)), "{\n \"a\": [\n  1\n ],\n \"b\": {}\n}");
    }
}
