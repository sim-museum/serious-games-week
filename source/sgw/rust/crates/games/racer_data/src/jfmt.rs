// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub fn is_space(c: char) -> bool {
    matches!(c, ' ' | '\t'..='\r' | '\u{85}' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{202f}' | '\u{205f}' | '\u{3000}')
}

pub fn strip(s: &str) -> &str {
    s.trim_matches(is_space)
}

fn sci_f64(a: f64) -> String {
    let short = format!("{:e}", a);
    let n = short.split_once('e').unwrap().0.replace('.', "").len();
    let s = format!("{:.*e}", n - 1, a);
    if s.parse::<f64>().ok() == Some(a) { s } else { short }
}
fn sci_f32(a: f32) -> String {
    let short = format!("{:e}", a);
    let n = short.split_once('e').unwrap().0.replace('.', "").len();
    let s = format!("{:.*e}", n - 1, a);
    if s.parse::<f32>().ok() == Some(a) { s } else { short }
}

fn layout(neg: bool, sci: &str) -> String {
    let (mant, exp) = sci.split_once('e').unwrap();
    let e10: i32 = exp.parse().unwrap();
    let digits: String = mant.chars().filter(|c| *c != '.').collect();
    let n = digits.len() as i32;
    let mut out = String::new();
    if neg {
        out.push('-');
    }
    if (-4..6).contains(&e10) {
        if e10 >= 0 {
            let il = e10 + 1;
            if n <= il {
                out.push_str(&digits);
                for _ in 0..(il - n) {
                    out.push('0');
                }
                out.push_str(".0");
            } else {
                out.push_str(&digits[..il as usize]);
                out.push('.');
                out.push_str(&digits[il as usize..]);
            }
        } else {
            out.push_str("0.");
            for _ in 0..(-e10 - 1) {
                out.push('0');
            }
            out.push_str(&digits);
        }
    } else {
        out.push_str(&digits[..1]);
        out.push('.');
        out.push_str(if n > 1 { &digits[1..] } else { "0" });
        out.push('e');
        out.push_str(&e10.to_string());
    }
    out
}

pub fn f64_string(x: f64) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x.is_infinite() {
        return if x < 0.0 { "-Inf".into() } else { "Inf".into() };
    }
    if x == 0.0 {
        return if x.is_sign_negative() { "-0.0".into() } else { "0.0".into() };
    }
    layout(x < 0.0, &sci_f64(x.abs()))
}

pub fn f32_string(x: f32) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x.is_infinite() {
        return if x < 0.0 { "-Inf".into() } else { "Inf".into() };
    }
    if x == 0.0 {
        return if x.is_sign_negative() { "-0.0".into() } else { "0.0".into() };
    }
    layout(x < 0.0, &sci_f32(x.abs()))
}

fn hex_float(s: &str) -> Option<f64> {
    let r = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X"))?;
    let (m, e) = match r.find(['p', 'P']) {
        Some(i) => (&r[..i], Some(&r[i + 1..])),
        None => (r, None),
    };
    let (ip, fp) = match m.split_once('.') {
        Some((a, b)) => (a, b),
        None => (m, ""),
    };
    if ip.is_empty() && fp.is_empty() {
        return None;
    }
    let mut mant: u64 = 0;
    let mut exp2: i64 = 0;
    for (i, c) in ip.chars().chain(fp.chars()).enumerate() {
        let d = c.to_digit(16)? as u64;
        if mant >> 60 == 0 {
            mant = mant * 16 + d;
            if i >= ip.len() {
                exp2 -= 4;
            }
        } else if i < ip.len() {
            exp2 += 4;
        }
    }
    if let Some(e) = e {
        let v: i64 = e.parse().ok()?;
        exp2 += v;
    }
    Some((mant as f64) * 2f64.powi(exp2.clamp(-2000, 2000) as i32))
}

pub fn tryparse_f64(s: &str) -> Option<f64> {
    let t = strip(s);
    let (neg, body) = match t.as_bytes().first()? {
        b'-' => (true, &t[1..]),
        b'+' => (false, &t[1..]),
        _ => (false, t),
    };
    if body.starts_with("0x") || body.starts_with("0X") {
        let v = hex_float(body)?;
        return Some(if neg { -v } else { v });
    }
    let v = t.parse::<f64>().ok()?;
    range_ok(body, v.is_infinite(), v == 0.0).then_some(v)
}

fn range_ok(body: &str, inf: bool, zero: bool) -> bool {
    let named = body.len() >= 3 && body[..3].eq_ignore_ascii_case("inf");
    let mant = body.split(['e', 'E']).next().unwrap_or("");
    !(inf && !named) && !(zero && mant.bytes().any(|c| (b'1'..=b'9').contains(&c)))
}

pub fn tryparse_f32(s: &str) -> Option<f32> {
    let t = strip(s);
    let body = t.strip_prefix(['-', '+']).unwrap_or(t);
    if body.starts_with("0x") || body.starts_with("0X") {
        let v = hex_float(body)? as f32;
        return Some(if t.starts_with('-') { -v } else { v });
    }
    let v = t.parse::<f32>().ok()?;
    range_ok(body, v.is_infinite(), v == 0.0).then_some(v)
}

pub fn tryparse_int<T: std::str::FromStr>(s: &str) -> Option<T> {
    strip(s).parse::<T>().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn float32_ties_take_the_even_digit() {
        assert_eq!(f32_string(-1294544.25), "-1.2945442e6");
        assert_eq!(f32_string(1294544.25), "1.2945442e6");
    }
}
