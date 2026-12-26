// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub const VARIABLES: [&str; 36] = [
    "mS1", "mS2", "mS3", "mS4", "S1", "S2", "S3", "S4", "TP(S1)", "TP(C)", "TP(D)", "TP(H)", "TP(S)", "HP~C", "HP~D", "HP~H", "HP~S", "(>SH)", "(<SH)", "(>DC)", "(<DC)", "mC", "mD", "mH", "mS", "sC", "sD", "sH", "sS", "HP", "LP", "TP", "C", "D", "H", "S",
];

#[derive(Clone, Debug, PartialEq)]
pub struct Atom {
    pub variable: String,
    pub comparator: String,
    pub value: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Dependency {
    pub antecedent: Vec<Atom>,
    pub consequent: Option<Vec<Atom>>,
}

fn fmt_g(v: f64) -> String {
    if v == 0.0 {
        return "0".into();
    }
    let e = format!("{:.5e}", v);
    let (mant, exp) = e.split_once('e').unwrap();
    let exp: i32 = exp.parse().unwrap();
    if exp < -4 || exp >= 6 {
        let m = mant.trim_end_matches('0').trim_end_matches('.');
        return format!("{m}e{}{:02}", if exp < 0 { '-' } else { '+' }, exp.abs());
    }
    let decimals = (5 - exp).max(0) as usize;
    let s = format!("{:.*}", decimals, v);
    if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s }
}

impl Atom {
    pub fn text(&self) -> String {
        let v = self.value;
        let v_str = if v == v.trunc() && v.abs() < 1e38 { format!("{}", v as i128) } else { fmt_g(v) };
        let op = if self.comparator == "==" { "=" } else { self.comparator.as_str() };
        format!("{} {} {}", self.variable, op, v_str)
    }
}

impl Dependency {
    pub fn text(&self) -> String {
        let j = |c: &Vec<Atom>| c.iter().map(|a| a.text()).collect::<Vec<_>>().join(" & ");
        match &self.consequent {
            None => j(&self.antecedent),
            Some(c) => format!("{} -> {}", j(&self.antecedent), j(c)),
        }
    }
}

fn py_repr(s: &str) -> String {
    let q = if s.contains('\'') && !s.contains('"') { '"' } else { '\'' };
    let mut o = String::new();
    o.push(q);
    for c in s.chars() {
        match c {
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if c == q => {
                o.push('\\');
                o.push(c);
            }
            c => o.push(c),
        }
    }
    o.push(q);
    o
}

fn variables_list() -> String {
    let v: Vec<String> = VARIABLES.iter().map(|s| py_repr(s)).collect();
    format!("[{}]", v.join(", "))
}

fn parse_atom(text: &str) -> Result<Atom, String> {
    let text = text.trim();
    if text.is_empty() {
        return Err("empty atom".into());
    }
    let var = VARIABLES.iter().find(|v| text.starts_with(**v)).ok_or_else(|| format!("unknown variable at start of {} \u{2014} expected one of {}", py_repr(text), variables_list()))?;
    let rest = text[var.len()..].trim_start();
    let comp = [">=", "<=", "==", "!=", "=", ">", "<"].iter().find(|c| rest.starts_with(**c)).ok_or_else(|| format!("missing comparator after {} in {}", py_repr(var), py_repr(text)))?;
    let rest = rest[comp.len()..].trim_start();
    let b = rest.as_bytes();
    let mut i = 0;
    if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
        i += 1;
    }
    let d0 = i;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    if i == d0 {
        return Err(format!("missing numeric value after {} in {}", py_repr(comp), py_repr(text)));
    }
    if i + 1 < b.len() && b[i] == b'.' && b[i + 1].is_ascii_digit() {
        i += 1;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
    }
    let value: f64 = rest[..i].parse().map_err(|_| "bad number".to_string())?;
    let trailing = rest[i..].trim();
    if !trailing.is_empty() {
        return Err(format!("unexpected trailing text {} in atom {}", py_repr(trailing), py_repr(text)));
    }
    Ok(Atom { variable: var.to_string(), comparator: comp.to_string(), value })
}

fn parse_clause(text: &str) -> Result<Vec<Atom>, String> {
    let mut out = vec![];
    for p in text.split('&') {
        let p = p.trim();
        if !p.is_empty() {
            out.push(parse_atom(p)?);
        }
    }
    Ok(out)
}

pub fn parse_dependency(text: &str) -> Result<Dependency, String> {
    let text = text.trim();
    if text.is_empty() {
        return Err("empty dependency".into());
    }
    if let Some((ant, cons)) = text.split_once("->") {
        return Ok(Dependency { antecedent: parse_clause(ant)?, consequent: Some(parse_clause(cons)?) });
    }
    Ok(Dependency { antecedent: parse_clause(text)?, consequent: None })
}

pub fn parse_dependencies(text: &str) -> Result<Vec<Dependency>, String> {
    let mut out = vec![];
    for (i, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        match parse_dependency(line) {
            Ok(d) => out.push(d),
            Err(e) => return Err(format!("line {}: {}", i + 1, e)),
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_shipped_style() {
        let d = parse_dependencies("HP >= 12 & C >= 3 & S < 5 & H < 5\nH <= 2 & S >= 3 -> HP >= 18\n# note\n\nS = 4 -> mS >= 4.2").unwrap();
        assert_eq!(d.len(), 3);
        assert_eq!(d[0].text(), "HP >= 12 & C >= 3 & S < 5 & H < 5");
        assert_eq!(d[1].text(), "H <= 2 & S >= 3 -> HP >= 18");
        assert_eq!(d[2].text(), "S = 4 -> mS >= 4.2");
    }

    #[test]
    fn errors_name_the_line() {
        let e = parse_dependencies("HP >= 12\nQ > 3").unwrap_err();
        assert!(e.starts_with("line 2: unknown variable at start of 'Q > 3'"), "{e}");
        assert!(parse_dependencies("HP 12").unwrap_err().contains("missing comparator after 'HP' in 'HP 12'"));
        assert!(parse_dependencies("HP >= x").unwrap_err().contains("missing numeric value after '>=' in 'HP >= x'"));
        assert!(parse_dependencies("HP >= 12 13").unwrap_err().contains("unexpected trailing text '13'"));
    }

    #[test]
    fn g_format() {
        assert_eq!(fmt_g(4.2), "4.2");
        assert_eq!(fmt_g(0.1), "0.1");
        assert_eq!(fmt_g(1.23456789), "1.23457");
        assert_eq!(fmt_g(0.00001234), "1.234e-05");
    }
}
