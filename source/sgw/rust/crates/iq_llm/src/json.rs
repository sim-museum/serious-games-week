// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use serde_json::Value;

pub fn extract_json(text: &str) -> Option<Value> {
    let mut candidates: Vec<String> = vec![text.trim().to_string()];
    let mut rest = text;
    while let Some(i) = rest.find("```") {
        let after = &rest[i + 3..];
        let Some(j) = after.find("```") else { break };
        let block = &after[..j];
        let body = match block.split_once('\n') {
            Some((first, body)) if !first.trim().starts_with(['{', '[']) => body,
            _ => block,
        };
        candidates.push(body.trim().to_string());
        rest = &after[j + 3..];
    }
    let bytes = text.as_bytes();
    let mut pos = 0;
    while pos < bytes.len() {
        if bytes[pos] == b'{' || bytes[pos] == b'[' {
            if let Some(end) = balanced_end(text, pos) {
                candidates.push(text[pos..=end].to_string());
                pos = end + 1;
                continue;
            }
        }
        pos += 1;
    }
    for c in candidates {
        if let Ok(v) = serde_json::from_str::<Value>(&c) {
            if v.is_object() || v.is_array() {
                return Some(v);
            }
        }
        if let Ok(v) = serde_json::from_str::<Value>(&strip_trailing_commas(&c)) {
            if v.is_object() || v.is_array() {
                return Some(v);
            }
        }
    }
    None
}

fn balanced_end(text: &str, start: usize) -> Option<usize> {
    let b = text.as_bytes();
    let (mut depth, mut in_str, mut esc) = (0i32, false, false);
    for (i, &c) in b.iter().enumerate().skip(start) {
        if in_str {
            if esc {
                esc = false;
            } else if c == b'\\' {
                esc = true;
            } else if c == b'"' {
                in_str = false;
            }
            continue;
        }
        match c {
            b'"' => in_str = true,
            b'{' | b'[' => depth += 1,
            b'}' | b']' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}

fn strip_trailing_commas(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    let (mut in_str, mut esc) = (false, false);
    for (i, &c) in chars.iter().enumerate() {
        if in_str {
            out.push(c);
            if esc {
                esc = false;
            } else if c == '\\' {
                esc = true;
            } else if c == '"' {
                in_str = false;
            }
            continue;
        }
        if c == '"' {
            in_str = true;
        } else if c == ',' {
            let next = chars[i + 1..].iter().find(|x| !x.is_whitespace());
            if matches!(next, Some('}') | Some(']')) {
                continue;
            }
        }
        out.push(c);
    }
    out
}

pub fn validate(value: &Value, schema: &Value) -> Result<(), String> {
    check(value, schema, "$")
}

fn type_name(v: &Value) -> &'static str {
    match v {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(n) if n.is_i64() || n.is_u64() => "integer",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

fn type_ok(v: &Value, want: &str) -> bool {
    let have = type_name(v);
    have == want
        || (want == "number" && have == "integer")
        || (want == "integer" && v.as_f64().is_some_and(|f| f.fract() == 0.0 && v.is_number()))
}

fn check(v: &Value, schema: &Value, path: &str) -> Result<(), String> {
    let Some(s) = schema.as_object() else { return Ok(()) };
    if let Some(t) = s.get("type") {
        let wants: Vec<&str> = match t {
            Value::String(x) => vec![x.as_str()],
            Value::Array(a) => a.iter().filter_map(|x| x.as_str()).collect(),
            _ => vec![],
        };
        if !wants.is_empty() && !wants.iter().any(|w| type_ok(v, w)) {
            return Err(format!("{path}: expected {}, got {}", wants.join(" or "), type_name(v)));
        }
    }
    if let Some(Value::Array(opts)) = s.get("enum") {
        if !opts.contains(v) {
            let list: Vec<String> = opts.iter().map(|o| o.to_string()).collect();
            return Err(format!("{path}: {v} is not one of [{}]", list.join(", ")));
        }
    }
    if let Some(n) = v.as_f64() {
        if let Some(min) = s.get("minimum").and_then(|m| m.as_f64()) {
            if n < min {
                return Err(format!("{path}: {n} is below minimum {min}"));
            }
        }
        if let Some(max) = s.get("maximum").and_then(|m| m.as_f64()) {
            if n > max {
                return Err(format!("{path}: {n} is above maximum {max}"));
            }
        }
    }
    if let Value::Object(obj) = v {
        if let Some(Value::Array(req)) = s.get("required") {
            for k in req.iter().filter_map(|k| k.as_str()) {
                if !obj.contains_key(k) {
                    return Err(format!("{path}: missing required key \"{k}\""));
                }
            }
        }
        if let Some(Value::Object(props)) = s.get("properties") {
            for (k, sub) in props {
                if let Some(child) = obj.get(k) {
                    check(child, sub, &format!("{path}.{k}"))?;
                }
            }
        }
    }
    if let (Value::Array(arr), Some(item)) = (v, s.get("items")) {
        for (i, x) in arr.iter().enumerate() {
            check(x, item, &format!("{path}[{i}]"))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn extracts_from_fences_and_prose() {
        let t = "Sure!\n```json\n{\"a\": 1,}\n```\nHope that helps";
        assert_eq!(extract_json(t), Some(json!({"a": 1})));
        let t = "Answer: {\"a\": \"}\", \"b\": [1,2,]} done";
        assert_eq!(extract_json(t), Some(json!({"a": "}", "b": [1, 2]})));
        assert_eq!(extract_json("no json here"), None);
        assert_eq!(extract_json("[1, 2]"), Some(json!([1, 2])));
    }

    #[test]
    fn validator_rules() {
        let schema = json!({"type":"object","required":["a","b"],"properties":{
            "a":{"type":"integer","minimum":0,"maximum":10},
            "b":{"type":"string","enum":["x","y"]},
            "c":{"type":"array","items":{"type":"number"}}}});
        assert!(validate(&json!({"a":3,"b":"x","c":[1,2.5]}), &schema).is_ok());
        assert!(validate(&json!({"a":3.0,"b":"y"}), &schema).is_ok());
        for bad in [
            json!({"a":3}),
            json!({"a":3.5,"b":"x"}),
            json!({"a":"3","b":"x"}),
            json!({"a":11,"b":"x"}),
            json!({"a":1,"b":"z"}),
            json!({"a":1,"b":"x","c":[1,"q"]}),
            json!([1]),
        ] {
            assert!(validate(&bad, &schema).is_err(), "{bad}");
        }
        assert!(validate(&json!(true), &json!({"type":"boolean"})).is_ok());
        assert!(validate(&json!(null), &json!({"type":["string","null"]})).is_ok());
    }
}
