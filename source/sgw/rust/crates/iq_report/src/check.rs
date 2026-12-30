// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[derive(Clone, Debug, PartialEq)]
pub struct Summary {
    pub objects: usize,
    pub pages: usize,
    pub contents: Vec<String>,
    pub media: Vec<(f64, f64)>,
}

impl Summary {
    pub fn page_text(&self, page: usize) -> String {
        let mut out = String::new();
        let Some(c) = self.contents.get(page) else { return out };
        let b = c.as_bytes();
        let mut i = 0;
        while i < b.len() {
            if b[i] == b'(' {
                let mut s = String::new();
                i += 1;
                while i < b.len() && b[i] != b')' {
                    if b[i] == b'\\' && i + 1 < b.len() {
                        i += 1;
                        if b[i].is_ascii_digit() {
                            let oct = std::str::from_utf8(&b[i..(i + 3).min(b.len())]).unwrap_or("0");
                            s.push(u8::from_str_radix(oct, 8).unwrap_or(b'?') as char);
                            i += 3;
                            continue;
                        }
                    }
                    s.push(b[i] as char);
                    i += 1;
                }
                out.push_str(&s);
                out.push('\n');
            }
            i += 1;
        }
        out
    }
}

fn find(hay: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    if needle.is_empty() || hay.len() < needle.len() {
        return None;
    }
    (from..=hay.len() - needle.len()).find(|&i| &hay[i..i + needle.len()] == needle)
}

fn rfind(hay: &[u8], needle: &[u8]) -> Option<usize> {
    if hay.len() < needle.len() {
        return None;
    }
    (0..=hay.len() - needle.len()).rev().find(|&i| &hay[i..i + needle.len()] == needle)
}

fn num_after(d: &str, key: &str) -> Option<f64> {
    let i = d.find(key)? + key.len();
    let t: String = d[i..].trim_start().chars().take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '-').collect();
    t.parse().ok()
}

fn ref_after(d: &str, key: &str) -> Option<usize> {
    let i = d.find(key)? + key.len();
    let mut it = d[i..].split_whitespace();
    let n = it.next()?.parse().ok()?;
    (it.next()? == "0" && it.next()?.starts_with('R')).then_some(n)
}

pub fn check(pdf: &[u8]) -> Result<Summary, String> {
    if !pdf.starts_with(b"%PDF-1.") {
        return Err("no %PDF-1.x header".into());
    }
    if !pdf.trim_ascii_end().ends_with(b"%%EOF") {
        return Err("no %%EOF at the end".into());
    }
    let sx = rfind(pdf, b"startxref").ok_or("no startxref")?;
    let after = std::str::from_utf8(&pdf[sx + 9..]).map_err(|_| "startxref is not text")?;
    let xref_at: usize = after.split_whitespace().next().and_then(|t| t.parse().ok()).ok_or("bad startxref offset")?;
    if !pdf.get(xref_at..).is_some_and(|r| r.starts_with(b"xref")) {
        return Err(format!("startxref {xref_at} does not point at 'xref'"));
    }
    let tail = std::str::from_utf8(&pdf[xref_at..]).map_err(|_| "xref section is not text")?;
    let mut lines = tail.lines();
    lines.next();
    let sub = lines.next().ok_or("no xref subsection")?;
    let mut parts = sub.split_whitespace();
    let (first, count): (usize, usize) = match (parts.next().and_then(|v| v.parse().ok()), parts.next().and_then(|v| v.parse().ok())) {
        (Some(a), Some(b)) => (a, b),
        _ => return Err(format!("bad xref subsection header {sub:?}")),
    };
    if first != 0 {
        return Err("the xref does not start at object 0".into());
    }
    let mut offsets: Vec<Option<usize>> = vec![];
    for i in 0..count {
        let e = lines.next().ok_or("xref table ends early")?;
        if e.len() != 19 && e.len() != 18 {
            return Err(format!("xref entry {i} is not 20 bytes: {e:?}"));
        }
        let off: usize = e[0..10].parse().map_err(|_| format!("xref entry {i}: bad offset"))?;
        match &e[17..18] {
            "n" => offsets.push(Some(off)),
            "f" => offsets.push(None),
            _ => return Err(format!("xref entry {i}: neither n nor f")),
        }
    }
    let objects = count.saturating_sub(1);
    let mut bodies: Vec<String> = vec![String::new(); count];
    for (i, o) in offsets.iter().enumerate() {
        let Some(off) = *o else { continue };
        let head = format!("{i} 0 obj");
        if !pdf.get(off..).is_some_and(|r| r.starts_with(head.as_bytes())) {
            return Err(format!("xref offset {off} of object {i} does not point at '{head}'"));
        }
        let end = find(pdf, b"endobj", off).ok_or(format!("object {i} has no endobj"))?;
        bodies[i] = String::from_utf8_lossy(&pdf[off + head.len()..end]).trim().to_string();
    }
    let trailer_at = find(pdf, b"trailer", xref_at).ok_or("no trailer")?;
    let trailer = String::from_utf8_lossy(&pdf[trailer_at..sx]).to_string();
    let size = num_after(&trailer, "/Size").ok_or("trailer has no /Size")? as usize;
    if size != count {
        return Err(format!("trailer /Size {size} but the xref has {count} entries"));
    }
    let root = ref_after(&trailer, "/Root").ok_or("trailer has no /Root")?;
    let cat = bodies.get(root).ok_or("Root is outside the xref")?;
    if !cat.contains("/Type /Catalog") {
        return Err("Root is not a /Catalog".into());
    }
    let pages_id = ref_after(cat, "/Pages").ok_or("Catalog has no /Pages")?;
    let pages = bodies.get(pages_id).ok_or("Pages is outside the xref")?;
    if !pages.contains("/Type /Pages") {
        return Err("the page tree root is not /Pages".into());
    }
    let n = num_after(pages, "/Count").ok_or("Pages has no /Count")? as usize;
    let kids_at = pages.find("/Kids").ok_or("Pages has no /Kids")?;
    let kids_txt = &pages[kids_at + 5..];
    let kids_txt = &kids_txt[kids_txt.find('[').ok_or("bad /Kids")? + 1..kids_txt.find(']').ok_or("bad /Kids")?];
    let toks: Vec<&str> = kids_txt.split_whitespace().collect();
    if toks.len() % 3 != 0 {
        return Err("bad /Kids array".into());
    }
    let kids: Vec<usize> = toks.chunks(3).map(|c| c[0].parse().unwrap_or(usize::MAX)).collect();
    if kids.len() != n {
        return Err(format!("/Count {n} but {} kids", kids.len()));
    }
    let (mut contents, mut media) = (vec![], vec![]);
    for k in kids {
        let p = bodies.get(k).ok_or(format!("page object {k} missing"))?;
        if !p.contains("/Type /Page") || p.contains("/Type /Pages") {
            return Err(format!("object {k} is not a /Page"));
        }
        if ref_after(p, "/Parent") != Some(pages_id) {
            return Err(format!("page {k} does not name the page tree as its /Parent"));
        }
        let mb = p.find("/MediaBox").ok_or(format!("page {k} has no /MediaBox"))?;
        let mbt = &p[mb..];
        let nums: Vec<f64> = mbt[mbt.find('[').unwrap_or(0) + 1..mbt.find(']').unwrap_or(0)].split_whitespace().filter_map(|t| t.parse().ok()).collect();
        if nums.len() != 4 {
            return Err(format!("page {k}: bad /MediaBox"));
        }
        media.push((nums[2] - nums[0], nums[3] - nums[1]));
        let c = ref_after(p, "/Contents").ok_or(format!("page {k} has no /Contents"))?;
        let off = offsets.get(c).copied().flatten().ok_or(format!("contents {c} not in the xref"))?;
        let body = &bodies[c];
        let len = num_after(body, "/Length").ok_or(format!("stream {c} has no /Length"))? as usize;
        let s = find(pdf, b"stream\n", off).ok_or(format!("object {c} is not a stream"))? + 7;
        let data = pdf.get(s..s + len).ok_or(format!("stream {c} is shorter than its /Length"))?;
        let rest = &pdf[s + len..];
        if !(rest.starts_with(b"\nendstream") || rest.starts_with(b"\r\nendstream") || rest.starts_with(b"endstream")) {
            return Err(format!("stream {c}: /Length {len} does not end at endstream"));
        }
        let text = String::from_utf8_lossy(data).to_string();
        let ops: Vec<&str> = text.lines().flat_map(|l| l.split_whitespace().last()).collect();
        let (q, qq) = (ops.iter().filter(|x| **x == "q").count(), ops.iter().filter(|x| **x == "Q").count());
        if q != qq {
            return Err(format!("stream {c}: {q} q but {qq} Q"));
        }
        let (bt, et) = (text.lines().filter(|l| l.starts_with("BT")).count(), ops.iter().filter(|x| **x == "ET").count());
        if bt != et {
            return Err(format!("stream {c}: {bt} BT but {et} ET"));
        }
        contents.push(text);
    }
    Ok(Summary { objects, pages: n, contents, media })
}
