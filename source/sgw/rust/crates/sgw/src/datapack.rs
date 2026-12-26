// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use sha2::{Digest, Sha256};
use slint::ComponentHandle;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

pub const STAMP_FILE: &str = "DATA_STAMP";
pub const PARTS_FILE: &str = "DATA_PARTS.txt";
pub const COMPLETE_MARK: &str = ".sgw-data-complete";
const SPARE_BYTES: u64 = 300_000_000;

pub fn manifest_name(i: usize, n: usize) -> String {
    if n <= 1 {
        "MANIFEST-data.txt".into()
    } else {
        format!("MANIFEST-data-{i}of{n}.txt")
    }
}

pub fn data_zip_names(release: &str, n: usize) -> Vec<String> {
    if n <= 1 {
        vec![format!("SGW-data-{release}.zip")]
    } else {
        (1..=n).map(|i| format!("SGW-data-{release}-{i}of{n}.zip")).collect()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub sha256: String,
    pub size: u64,
    pub path: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Manifest {
    pub stamp: String,
    pub part: usize,
    pub parts: usize,
    pub files: Vec<Entry>,
}

impl Manifest {
    pub fn parse(text: &str) -> Result<Manifest, String> {
        let (mut stamp, mut part, mut files) = (None, None, vec![]);
        for l in text.lines().map(|l| l.trim_end_matches('\r')) {
            if l.is_empty() || l.starts_with('#') {
                continue;
            }
            if let Some(s) = l.strip_prefix("stamp ") {
                stamp = Some(s.trim().to_string());
            } else if let Some(p) = l.strip_prefix("part ") {
                let (a, b) = p.split_once(" of ").ok_or_else(|| format!("bad line: {l}"))?;
                part = Some((a.trim().parse::<usize>().map_err(|_| format!("bad line: {l}"))?, b.trim().parse::<usize>().map_err(|_| format!("bad line: {l}"))?));
            } else {
                let mut it = l.splitn(3, ' ');
                let (h, s, p) = (it.next().unwrap_or(""), it.next().unwrap_or(""), it.next().unwrap_or(""));
                if h.len() != 64 || !h.bytes().all(|b| b.is_ascii_hexdigit()) || p.is_empty() {
                    return Err(format!("bad line: {l}"));
                }
                files.push(Entry { sha256: h.to_ascii_lowercase(), size: s.parse().map_err(|_| format!("bad line: {l}"))?, path: p.to_string() });
            }
        }
        let stamp = stamp.ok_or("no stamp line")?;
        let (part, parts) = part.ok_or("no part line")?;
        if part == 0 || part > parts {
            return Err(format!("part {part} of {parts}"));
        }
        Ok(Manifest { stamp, part, parts, files })
    }

    pub fn total(&self) -> u64 {
        self.files.iter().map(|e| e.size).sum()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Problem {
    Missing { others: Vec<String> },
    Mismatch { found: String },
    PartMissing { part: usize, parts: usize },
    Damaged { what: String },
    Space { need: u64, free: u64, dir: PathBuf },
    Io(String),
    Interrupted,
}

#[derive(Clone, Debug, Default)]
pub struct Where {
    pub dir: Option<PathBuf>,
    pub parts: Vec<String>,
}

fn gb(b: u64) -> String {
    format!("{:.1} GB", b as f64 / 1e9)
}

impl Problem {
    pub fn text(&self, release: &str, at: &Where) -> (String, String) {
        let names = if at.parts.is_empty() { format!("SGW-data-{release}.zip") } else { at.parts.join("\n    ") };
        let one = at.parts.len() <= 1;
        let (file, them, they, are) = if one { ("file", "it", "It is", "is") } else { ("files", "them", "They are", "are") };
        let dir = at.dir.as_ref().map(|d| d.display().to_string()).unwrap_or_else(|| "the folder of this program".into());
        let put = if cfg!(windows) {
            let parent = at.dir.as_ref().and_then(|d| d.parent()).map(|d| d.display().to_string()).unwrap_or_else(|| "the folder above".into());
            format!(
                "Extract {them} to the same place as the Windows file: in Windows Explorer right-click {}, \"Extract All...\", \
                 and give as the destination\n    {parent}\n(the folder that holds SGW-{release}), so that the files land beside sgw.exe in\n    {dir}",
                if one { "the file" } else { "each file" }
            )
        } else if cfg!(target_os = "macos") {
            let parent = at.dir.as_ref().and_then(|d| d.parent()).map(|d| d.display().to_string()).unwrap_or_else(|| "the folder above".into());
            let files = if at.parts.is_empty() { vec![format!("SGW-data-{release}.zip")] } else { at.parts.clone() };
            let cmds: Vec<String> = files.iter().map(|f| format!("    unzip -n -q {f}")).collect();
            format!(
                "Put {them} into\n    {parent}\n(the folder that holds SGW-{release}) and unzip {them} there in Terminal (not with a double click, \
                 which makes a second folder):\n    cd \"{parent}\"\n{}\nso that the files land beside Serious Games Week.app in\n    {dir}",
                cmds.join("\n")
            )
        } else {
            format!("Put {them} next to this program, in\n    {dir}\nand start it again. The first start unpacks {them} once (a few minutes).")
        };
        let get = format!("{they} on the same download page as this program, listed beside it.");
        let _ = are;
        match self {
            Problem::Missing { others } => {
                let mut t = format!("Serious Games Week {release} needs its game data {file}:\n    {names}\n{get}\n\n{put}");
                if !others.is_empty() {
                    t.push_str(&format!("\n\nFound only the data of another release ({}): each release needs its own.", others.join(", ")));
                }
                ("The game data is missing".into(), t)
            }
            Problem::Mismatch { found } => (
                "The game data is from another release".into(),
                format!("This program is release {release}; the game data next to it is release {found}. Each release needs its own data {file}:\n    {names}\n{get}\n\n{put}"),
            ),
            Problem::PartMissing { part, parts } => (
                "Part of the game data is missing".into(),
                format!("Part {part} of {parts} of the game data is missing. Serious Games Week {release} needs every data file:\n    {names}\n{get}\n\n{put}"),
            ),
            Problem::Damaged { what } => (
                "The game data is damaged".into(),
                format!("{what}\n\nDownload the data {file} again and replace {}:\n    {names}\n{get}\n\n{put}", if one { "it" } else { "the damaged one" }),
            ),
            Problem::Space { need, free, dir } => (
                "Not enough free disk space".into(),
                format!("The game data needs {} in\n    {}\nbut only {} is free there. Free some space and start again: the unpacking goes on where it stopped.", gb(*need), dir.display(), gb(*free)),
            ),
            Problem::Io(e) => ("The game data could not be set up".into(), format!("{e}\n\nStart again: the unpacking goes on where it stopped.")),
            Problem::Interrupted => ("The game data is not complete yet".into(), "The unpacking was stopped. Start again: it goes on where it stopped.".into()),
        }
    }
}

pub fn stamp_ok(release: &str, found: &str) -> bool {
    iq_common::release::is_dev(release) || found == release
}

pub fn read_stamp(dir: &Path) -> Option<(String, usize)> {
    let t = std::fs::read_to_string(dir.join(STAMP_FILE)).ok()?;
    let mut l = t.lines().map(|l| l.trim_end_matches('\r').trim());
    let stamp = l.next().filter(|s| !s.is_empty())?.to_string();
    let parts = l.next().and_then(|p| p.strip_prefix("parts ")).and_then(|n| n.trim().parse().ok()).unwrap_or(1);
    Some((stamp, parts))
}

pub fn manifests(dir: &Path, release: &str) -> Result<Vec<Manifest>, Problem> {
    let Some((stamp, n)) = read_stamp(dir) else { return Err(Problem::Missing { others: vec![] }) };
    if !stamp_ok(release, &stamp) {
        return Err(Problem::Mismatch { found: stamp });
    }
    let mut v = vec![];
    for i in 1..=n {
        let p = dir.join(manifest_name(i, n));
        let Ok(t) = std::fs::read_to_string(&p) else { return Err(Problem::PartMissing { part: i, parts: n }) };
        let m = Manifest::parse(&t).map_err(|e| Problem::Damaged { what: format!("{}: {e}", p.display()) })?;
        if m.stamp != stamp {
            return Err(Problem::Mismatch { found: m.stamp });
        }
        v.push(m);
    }
    Ok(v)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Depth {
    Stamp,
    Sizes,
    Sha,
}

pub fn check_dir(dir: &Path, release: &str, depth: Depth) -> Result<usize, Problem> {
    let ms = manifests(dir, release)?;
    let mut n = 0;
    for m in &ms {
        for e in &m.files {
            n += 1;
            if depth == Depth::Stamp {
                continue;
            }
            let p = dir.join(&e.path);
            let len = std::fs::metadata(&p).map(|m| m.len()).ok();
            if len != Some(e.size) {
                return Err(Problem::Damaged { what: format!("{} is {} (part {} of {}).", e.path, if len.is_none() { "missing" } else { "the wrong size" }, m.part, m.parts) });
            }
            if depth == Depth::Sha && sha_file(&p).map_err(|e| Problem::Io(e.to_string()))? != e.sha256 {
                return Err(Problem::Damaged { what: format!("{} does not match its checksum (part {} of {}).", e.path, m.part, m.parts) });
            }
        }
    }
    Ok(n)
}

fn sha_file(p: &Path) -> std::io::Result<String> {
    let mut f = std::fs::File::open(p)?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let k = f.read(&mut buf)?;
        if k == 0 {
            break;
        }
        h.update(&buf[..k]);
    }
    Ok(hex(&h.finalize()))
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

#[derive(Clone, Debug)]
pub struct ZipEntry {
    pub name: String,
    pub method: u16,
    pub crc: u32,
    pub csize: u64,
    pub usize: u64,
    pub offset: u64,
}

fn u16le(b: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([b[o], b[o + 1]])
}
fn u32le(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes(b[o..o + 4].try_into().unwrap())
}
fn u64le(b: &[u8], o: usize) -> u64 {
    u64::from_le_bytes(b[o..o + 8].try_into().unwrap())
}

pub fn zip_entries(path: &Path) -> Result<Vec<ZipEntry>, String> {
    let bad = |w: &str| format!("{}: not a readable zip ({w})", path.display());
    let mut f = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let len = f.metadata().map_err(|e| e.to_string())?.len();
    let tail = len.min(65_557 + 20);
    f.seek(SeekFrom::Start(len - tail)).map_err(|e| e.to_string())?;
    let mut t = vec![0u8; tail as usize];
    f.read_exact(&mut t).map_err(|e| e.to_string())?;
    let e = (0..t.len().saturating_sub(21)).rev().find(|&i| u32le(&t, i) == 0x0605_4b50).ok_or_else(|| bad("no end record"))?;
    let (mut count, mut cd_size, mut cd_off) = (u16le(&t, e + 10) as u64, u32le(&t, e + 12) as u64, u32le(&t, e + 16) as u64);
    if (count == 0xFFFF || cd_size == 0xFFFF_FFFF || cd_off == 0xFFFF_FFFF) && e >= 20 && u32le(&t, e - 20) == 0x0706_4b50 {
        let z64 = u64le(&t, e - 20 + 8);
        f.seek(SeekFrom::Start(z64)).map_err(|e| e.to_string())?;
        let mut r = [0u8; 56];
        f.read_exact(&mut r).map_err(|e| e.to_string())?;
        if u32le(&r, 0) != 0x0606_4b50 {
            return Err(bad("bad ZIP64 end record"));
        }
        (count, cd_size, cd_off) = (u64le(&r, 32), u64le(&r, 40), u64le(&r, 48));
    }
    if cd_off + cd_size > len {
        return Err(bad("central directory past the end"));
    }
    f.seek(SeekFrom::Start(cd_off)).map_err(|e| e.to_string())?;
    let mut cd = vec![0u8; cd_size as usize];
    f.read_exact(&mut cd).map_err(|e| e.to_string())?;
    let mut v = Vec::with_capacity(count as usize);
    let mut o = 0usize;
    while o + 46 <= cd.len() && u32le(&cd, o) == 0x0201_4b50 {
        let (nl, xl, cl) = (u16le(&cd, o + 28) as usize, u16le(&cd, o + 30) as usize, u16le(&cd, o + 32) as usize);
        if o + 46 + nl + xl + cl > cd.len() {
            return Err(bad("truncated entry"));
        }
        let name = String::from_utf8_lossy(&cd[o + 46..o + 46 + nl]).into_owned();
        let (mut csize, mut usize, mut offset) = (u32le(&cd, o + 20) as u64, u32le(&cd, o + 24) as u64, u32le(&cd, o + 42) as u64);
        let mut x = o + 46 + nl;
        let xe = x + xl;
        while x + 4 <= xe {
            let (id, sz) = (u16le(&cd, x), u16le(&cd, x + 2) as usize);
            if id == 1 {
                let mut p = x + 4;
                for fld in [&mut usize, &mut csize, &mut offset] {
                    if *fld == 0xFFFF_FFFF && p + 8 <= x + 4 + sz {
                        *fld = u64le(&cd, p);
                        p += 8;
                    }
                }
            }
            x += 4 + sz;
        }
        v.push(ZipEntry { name, method: u16le(&cd, o + 10), crc: u32le(&cd, o + 16), csize, usize, offset });
        o += 46 + nl + xl + cl;
    }
    if v.len() as u64 != count {
        return Err(bad("entry count"));
    }
    Ok(v)
}

fn zip_copy(f: &mut std::fs::File, e: &ZipEntry, out: &mut dyn Write, tick: &mut dyn FnMut(u64)) -> Result<String, String> {
    f.seek(SeekFrom::Start(e.offset)).map_err(|x| x.to_string())?;
    let mut h = [0u8; 30];
    f.read_exact(&mut h).map_err(|x| x.to_string())?;
    if u32le(&h, 0) != 0x0403_4b50 {
        return Err(format!("{}: bad local header", e.name));
    }
    let skip = u16le(&h, 26) as i64 + u16le(&h, 28) as i64;
    f.seek(SeekFrom::Current(skip)).map_err(|x| x.to_string())?;
    let raw = (&mut *f).take(e.csize);
    let mut rd: Box<dyn Read + '_> = match e.method {
        0 => Box::new(raw),
        8 => Box::new(flate2::read::DeflateDecoder::new(raw)),
        m => return Err(format!("{}: compression method {m} is not supported", e.name)),
    };
    let (mut sha, mut crc) = (Sha256::new(), flate2::Crc::new());
    let mut buf = vec![0u8; 1 << 20];
    let mut n = 0u64;
    loop {
        let k = rd.read(&mut buf).map_err(|x| format!("{}: {x}", e.name))?;
        if k == 0 {
            break;
        }
        sha.update(&buf[..k]);
        crc.update(&buf[..k]);
        out.write_all(&buf[..k]).map_err(|x| x.to_string())?;
        n += k as u64;
        tick(k as u64);
    }
    if n != e.usize || crc.sum() != e.crc {
        return Err(format!("{}: damaged in the zip (size or CRC)", e.name));
    }
    Ok(hex(&sha.finalize()))
}

fn inner_name<'a>(name: &'a str, top: &str) -> Option<&'a str> {
    let rest = name.strip_prefix(top)?.strip_prefix('/')?;
    if rest.is_empty() || rest.ends_with('/') || rest.contains('\\') || rest.split('/').any(|c| c.is_empty() || c == "." || c == "..") {
        return None;
    }
    Some(rest)
}

pub struct DataZip {
    pub path: PathBuf,
    pub manifest: Manifest,
    pub manifest_text: String,
    pub entries: Vec<ZipEntry>,
}

pub fn open_data_zip(path: &Path, release: &str) -> Result<DataZip, Problem> {
    let entries = zip_entries(path).map_err(|e| Problem::Damaged { what: e })?;
    let me = entries
        .iter()
        .find(|e| {
            let mut s = e.name.splitn(2, '/');
            let (top, rest) = (s.next().unwrap_or(""), s.next().unwrap_or(""));
            top.starts_with("SGW-") && rest.starts_with("MANIFEST-data") && rest.ends_with(".txt") && !rest.contains('/')
        })
        .ok_or_else(|| Problem::Damaged { what: format!("{} holds no MANIFEST-data file: it is not a data file of Serious Games Week.", path.display()) })?
        .clone();
    let mut f = std::fs::File::open(path).map_err(|e| Problem::Io(e.to_string()))?;
    let mut text = vec![];
    zip_copy(&mut f, &me, &mut text, &mut |_| {}).map_err(|e| Problem::Damaged { what: format!("{}: {e}", path.display()) })?;
    let text = String::from_utf8_lossy(&text).into_owned();
    let manifest = Manifest::parse(&text).map_err(|e| Problem::Damaged { what: format!("{}: {e}", path.display()) })?;
    if !stamp_ok(release, &manifest.stamp) {
        return Err(Problem::Mismatch { found: manifest.stamp });
    }
    if me.name != format!("SGW-{}/{}", manifest.stamp, manifest_name(manifest.part, manifest.parts)) {
        return Err(Problem::Damaged { what: format!("{}: its manifest {} does not match its top folder", path.display(), me.name) });
    }
    Ok(DataZip { path: path.to_path_buf(), manifest, manifest_text: text, entries })
}

pub fn free_bytes(dir: &Path) -> Option<u64> {
    let d = dir.ancestors().find(|a| a.exists())?;
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        let c = std::ffi::CString::new(d.as_os_str().as_bytes()).ok()?;
        unsafe {
            let mut s: libc::statvfs = std::mem::zeroed();
            (libc::statvfs(c.as_ptr(), &mut s) == 0).then(|| (s.f_bavail as u64) * (s.f_frsize as u64))
        }
    }
    #[cfg(not(unix))]
    {
        let _ = d;
        None
    }
}

#[derive(Clone, Debug, Default)]
pub struct Progress {
    pub done: u64,
    pub total: u64,
    pub now: String,
}

pub fn install(zips: &[PathBuf], root: &Path, release: &str, tick: &mut dyn FnMut(&Progress)) -> Result<PathBuf, Problem> {
    let mut parts: Vec<DataZip> = vec![];
    for z in zips {
        parts.push(open_data_zip(z, release)?);
    }
    parts.sort_by_key(|p| p.manifest.part);
    let n = parts.first().map(|p| p.manifest.parts).ok_or(Problem::Missing { others: vec![] })?;
    let stamp = parts[0].manifest.stamp.clone();
    for i in 1..=n {
        if !parts.iter().any(|p| p.manifest.part == i && p.manifest.parts == n) {
            return Err(Problem::PartMissing { part: i, parts: n });
        }
    }
    parts.dedup_by_key(|p| p.manifest.part);
    let dest = root.join(&stamp);
    let work = root.join(format!(".{stamp}.partial"));
    let io = |e: std::io::Error, p: &Path| Problem::Io(format!("{}: {e}", p.display()));
    std::fs::create_dir_all(root).map_err(|e| io(e, root))?;
    let lock_path = root.join(format!(".{stamp}.lock"));
    let _lock = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(&lock_path).map_err(|e| io(e, &lock_path))?;
    #[cfg(unix)]
    {
        use std::os::unix::io::AsRawFd;
        unsafe { libc::flock(_lock.as_raw_fd(), libc::LOCK_EX) };
    }
    if dest.join(COMPLETE_MARK).is_file() && check_dir(&dest, release, Depth::Stamp).is_ok() {
        return Ok(dest);
    }
    std::fs::create_dir_all(&work).map_err(|e| io(e, &work))?;
    let have = |e: &Entry| std::fs::metadata(work.join(&e.path)).map(|m| m.len() == e.size).unwrap_or(false);
    let total: u64 = parts.iter().map(|p| p.manifest.total()).sum();
    let left: u64 = parts.iter().flat_map(|p| p.manifest.files.iter()).filter(|e| !have(e)).map(|e| e.size).sum();
    if let Some(free) = free_bytes(&work) {
        if free < left + SPARE_BYTES {
            return Err(Problem::Space { need: left + SPARE_BYTES, free, dir: root.to_path_buf() });
        }
    }
    let mut pr = Progress { done: total - left, total, now: String::new() };
    let top = format!("SGW-{stamp}");
    for p in &parts {
        let m = &p.manifest;
        let by_name: std::collections::HashMap<&str, &ZipEntry> = p.entries.iter().filter_map(|e| inner_name(&e.name, &top).map(|n| (n, e))).collect();
        let mut f = std::fs::File::open(&p.path).map_err(|e| io(e, &p.path))?;
        for e in &m.files {
            if have(e) {
                continue;
            }
            let ze = by_name.get(e.path.as_str()).ok_or_else(|| Problem::Damaged { what: format!("{}: {} is listed but not in the file.", p.path.display(), e.path) })?;
            let out = work.join(&e.path);
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d).map_err(|x| io(x, d))?;
            }
            let tmp = out.with_file_name(format!("{}.part", out.file_name().unwrap_or_default().to_string_lossy()));
            pr.now = format!("part {} of {}: {}", m.part, m.parts, e.path);
            tick(&pr);
            let mut w = std::io::BufWriter::new(std::fs::File::create(&tmp).map_err(|x| io(x, &tmp))?);
            let mut last = std::time::Instant::now();
            let base = pr.done;
            let mut got = 0u64;
            let sha = zip_copy(&mut f, ze, &mut w, &mut |k| {
                got += k;
                if last.elapsed().as_millis() > 100 {
                    last = std::time::Instant::now();
                    tick(&Progress { done: base + got, total, now: pr.now.clone() });
                }
            });
            let sha = sha.map_err(|x| Problem::Damaged { what: format!("{}: {x}", p.path.display()) })?;
            w.flush().map_err(|x| io(x, &tmp))?;
            drop(w);
            if sha != e.sha256 || ze.usize != e.size {
                let _ = std::fs::remove_file(&tmp);
                return Err(Problem::Damaged { what: format!("{}: {} does not match its checksum.", p.path.display(), e.path) });
            }
            std::fs::rename(&tmp, &out).map_err(|x| io(x, &out))?;
            pr.done = base + e.size;
        }
        std::fs::write(work.join(manifest_name(m.part, m.parts)), &p.manifest_text).map_err(|e| io(e, &work))?;
    }
    check_dir(&work, release, Depth::Sizes)?;
    std::fs::write(work.join(COMPLETE_MARK), format!("{stamp}\n")).map_err(|e| io(e, &work))?;
    if dest.exists() {
        std::fs::remove_dir_all(&dest).map_err(|e| io(e, &dest))?;
    }
    std::fs::rename(&work, &dest).map_err(|e| io(e, &dest))?;
    pr.now = "done".into();
    tick(&pr);
    Ok(dest)
}

pub fn data_root(get: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
    let get = |k: &str| get(k).filter(|v| !v.is_empty());
    if let Some(d) = get("SGW_DATA_HOME") {
        return Some(d.into());
    }
    let base = get("SGW_USER_DATA").map(PathBuf::from).or_else(|| get("XDG_DATA_HOME").map(PathBuf::from)).or_else(|| get("HOME").map(|h| Path::new(&h).join(".local/share")))?;
    Some(base.join("sgw").join("data"))
}

pub fn expected_parts(exe: Option<&Path>) -> Vec<String> {
    let Some(d) = exe.and_then(Path::parent) else { return vec![] };
    for f in [d.join(PARTS_FILE), d.parent().map(|p| p.join(PARTS_FILE)).unwrap_or_default()] {
        if let Ok(t) = std::fs::read_to_string(&f) {
            return t.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty() && !l.starts_with('#')).collect();
        }
    }
    vec![]
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Found {
    Ready(PathBuf),
    Zips(Vec<PathBuf>, PathBuf),
}

pub fn locate(release: &str, get: &dyn Fn(&str) -> Option<String>, appimage_dir: Option<&Path>) -> Result<Found, Problem> {
    if let Some(d) = get("SGW_DATA_DIR").filter(|v| !v.is_empty()) {
        let d = PathBuf::from(d);
        check_dir(&d, release, Depth::Stamp)?;
        return Ok(Found::Ready(d));
    }
    let root = data_root(get);
    let mut others: Vec<String> = vec![];
    if let Some(r) = &root {
        let d = r.join(release);
        if d.join(COMPLETE_MARK).is_file() && check_dir(&d, release, Depth::Stamp).is_ok() {
            return Ok(Found::Ready(d));
        }
    }
    let mut first_err = None;
    if let Some(dir) = appimage_dir {
        let folder = dir.join(format!("SGW-{release}"));
        if folder.join(STAMP_FILE).is_file() {
            match check_dir(&folder, release, Depth::Sizes) {
                Ok(_) => return Ok(Found::Ready(folder)),
                Err(e) => first_err = Some(e),
            }
        }
        let mut zips: Vec<PathBuf> = vec![];
        if let Ok(rd) = std::fs::read_dir(dir) {
            for e in rd.flatten() {
                let n = e.file_name().to_string_lossy().into_owned();
                if let Some(rest) = n.strip_prefix("SGW-data-").and_then(|r| r.strip_suffix(".zip")) {
                    if rest == release || rest.strip_prefix(release).is_some_and(|t| t.starts_with('-')) {
                        zips.push(e.path());
                    } else if let Some(s) = rest.get(..11) {
                        others.push(s.to_string());
                    }
                } else if let Some(s) = n.strip_prefix("SGW-").filter(|s| s.len() == 11 && *s != release) {
                    if e.path().join(STAMP_FILE).is_file() {
                        others.push(s.to_string());
                    }
                }
            }
        }
        zips.sort();
        if !zips.is_empty() {
            let r = root.ok_or_else(|| Problem::Io("no home folder to install the game data into (HOME is not set)".into()))?;
            return Ok(Found::Zips(zips, r));
        }
    }
    if let Some(e) = first_err {
        return Err(e);
    }
    if let Some(r) = &root {
        if let Ok(rd) = std::fs::read_dir(r) {
            others.extend(rd.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| n.len() == 11 && !n.starts_with('.') && n != release));
        }
    }
    others.sort();
    others.dedup();
    Err(Problem::Missing { others })
}

slint::slint! {
    import { Button } from "std-widgets.slint";
    export component DataWindow inherits Window {
        in property <string> heading;
        in property <string> body;
        in property <float> progress: -1;
        in property <string> detail;
        in property <bool> can-close;
        callback ok();
        title: "Serious Games Week";
        preferred-width: 720px;
        preferred-height: 360px;
        background: #f4f1ea;
        VerticalLayout {
            padding: 28px;
            spacing: 16px;
            Text { text: heading; font-size: 22px; font-weight: 700; color: #222; wrap: word-wrap; }
            Text { text: body; font-size: 15px; color: #222; wrap: word-wrap; vertical-stretch: 1; }
            if progress >= 0: Rectangle {
                height: 20px;
                border-width: 1px;
                border-color: #777;
                background: #fff;
                Rectangle { x: 1px; y: 1px; height: parent.height - 2px; width: (parent.width - 2px) * min(1, progress); background: #3c7a4a; }
            }
            Text { text: detail; font-size: 13px; color: #555; wrap: word-wrap; }
            if can-close: HorizontalLayout {
                alignment: end;
                Button { text: "OK"; clicked => { root.ok(); } }
            }
        }
    }
}

fn want_window() -> bool {
    std::env::var("SGW_DATA_NO_WINDOW").map(|v| v.is_empty() || v == "0").unwrap_or(true)
}

pub fn show_message(heading: &str, text: &str) {
    if want_window() {
        if let Ok(w) = DataWindow::new() {
            iq_ui::app_id();
            w.set_heading(heading.into());
            w.set_body(text.into());
            w.set_can_close(true);
            let weak = w.as_weak();
            w.on_ok(move || {
                if let Some(w) = weak.upgrade() {
                    let _ = w.hide();
                }
            });
            if w.run().is_ok() {
                eprintln!("Serious Games Week: {heading}");
                return;
            }
        }
    }
    eprintln!("Serious Games Week: {heading}\n{text}");
}

pub fn install_with_window(zips: Vec<PathBuf>, root: PathBuf, release: String, at: &Where) -> Result<PathBuf, (Problem, bool)> {
    use std::sync::{Arc, Mutex};
    let dest = root.join(&release);
    let win = if want_window() { DataWindow::new().ok() } else { None };
    let Some(w) = win else {
        eprintln!("Serious Games Week: unpacking the game data into {} (once)...", dest.display());
        let r = install(&zips, &root, &release, &mut |_| {});
        if r.is_ok() {
            eprintln!("Serious Games Week: the game data is ready.");
        }
        return r.map_err(|p| (p, false));
    };
    iq_ui::app_id();
    w.set_heading("Setting up the game data".into());
    w.set_body(
        format!(
            "This is the first start of Serious Games Week {release}: its game data is unpacked from the data {} next to this program into\n    {}\n\
             This happens once and takes a few minutes. If it is stopped, the next start goes on where it stopped.",
            if zips.len() == 1 { "file" } else { "files" },
            dest.display()
        )
        .into(),
    );
    w.set_progress(0.0);
    let now: Arc<Mutex<Progress>> = Arc::default();
    let result: Arc<Mutex<Option<Result<PathBuf, Problem>>>> = Arc::default();
    {
        let (now, result, release) = (now.clone(), result.clone(), release.clone());
        std::thread::spawn(move || {
            let r = install(&zips, &root, &release, &mut |p| *now.lock().unwrap() = p.clone());
            *result.lock().unwrap() = Some(r);
        });
    }
    let shown = Arc::new(Mutex::new(false));
    let timer = slint::Timer::default();
    {
        let (weak, now, result, shown, at, release) = (w.as_weak(), now.clone(), result.clone(), shown.clone(), at.clone(), release.clone());
        timer.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(100), move || {
            let Some(w) = weak.upgrade() else { return };
            let p = now.lock().unwrap().clone();
            if p.total > 0 {
                w.set_progress(p.done as f32 / p.total as f32);
                w.set_detail(format!("{:.2} of {:.2} GB  -  {}", p.done as f64 / 1e9, p.total as f64 / 1e9, p.now).into());
            }
            match result.lock().unwrap().as_ref() {
                Some(Ok(_)) => {
                    let _ = slint::quit_event_loop();
                }
                Some(Err(e)) if !*shown.lock().unwrap() => {
                    *shown.lock().unwrap() = true;
                    let (h, t) = e.text(&release, &at);
                    w.set_heading(h.into());
                    w.set_body(t.into());
                    w.set_progress(-1.0);
                    w.set_detail("".into());
                    w.set_can_close(true);
                }
                _ => {}
            }
        });
    }
    let weak = w.as_weak();
    w.on_ok(move || {
        if let Some(w) = weak.upgrade() {
            let _ = w.hide();
        }
    });
    let _ = w.run();
    drop(timer);
    let _ = w.hide();
    let shown = *shown.lock().unwrap();
    match result.lock().unwrap().take() {
        Some(Ok(d)) => Ok(d),
        Some(Err(p)) => Err((p, shown)),
        None => Err((Problem::Interrupted, false)),
    }
}

fn appimage_dir() -> Option<PathBuf> {
    std::env::var_os("APPIMAGE").filter(|v| !v.is_empty()).and_then(|a| PathBuf::from(a).parent().map(Path::to_path_buf))
}

fn env_get(k: &str) -> Option<String> {
    std::env::var(k).ok()
}

fn where_now() -> Where {
    let exe = std::env::current_exe().ok();
    let dir = if cfg!(any(windows, target_os = "macos")) { iq_common::platform::release_dir() } else { appimage_dir() };
    Where { dir, parts: expected_parts(exe.as_deref()) }
}

pub fn require_windows() -> bool {
    if !cfg!(any(windows, target_os = "macos")) {
        return true;
    }
    let release = iq_common::release::built();
    let Some(dir) = iq_common::platform::release_dir() else { return true };
    if iq_common::release::is_dev(release) {
        return true;
    }
    match check_dir(&dir, release, Depth::Stamp) {
        Ok(_) => true,
        Err(p) => {
            let (h, t) = p.text(release, &where_now());
            show_message(&h, &t);
            false
        }
    }
}

pub fn cli(args: &[String]) -> i32 {
    let release = iq_common::release::built().to_string();
    let has = |f: &str| args.iter().any(|a| a == f);
    match args.first().map(String::as_str) {
        Some("locate") => {
            let quiet = has("--no-window");
            if quiet {
                unsafe { std::env::set_var("SGW_DATA_NO_WINDOW", "1") };
            }
            let fail = |p: Problem| {
                if !quiet {
                    let (h, t) = p.text(&release, &where_now());
                    show_message(&h, &t);
                } else {
                    let (h, _) = p.text(&release, &where_now());
                    eprintln!("Serious Games Week: {h}");
                }
                3
            };
            match locate(&release, &env_get, appimage_dir().as_deref()) {
                Ok(Found::Ready(d)) => {
                    println!("{}", d.display());
                    0
                }
                Ok(Found::Zips(_, _)) if has("--no-install") => fail(Problem::Missing { others: vec![] }),
                Ok(Found::Zips(z, root)) => match install_with_window(z, root, release.clone(), &where_now()) {
                    Ok(d) => {
                        println!("{}", d.display());
                        0
                    }
                    Err((Problem::Interrupted, _)) => {
                        eprintln!("Serious Games Week: the game data is not complete yet (the next start goes on)");
                        3
                    }
                    Err((p, true)) => {
                        eprintln!("Serious Games Week: {}", p.text(&release, &where_now()).0);
                        3
                    }
                    Err((p, false)) => fail(p),
                },
                Err(p) => fail(p),
            }
        }
        Some("verify") => {
            let dir = args.get(1).filter(|a| !a.starts_with("--")).map(PathBuf::from).or_else(|| env_get("SGW_DATA_DIR").filter(|v| !v.is_empty()).map(PathBuf::from)).or_else(|| crate::week::current_root());
            let Some(dir) = dir else {
                println!("no data folder (give one: sgw data verify DIR)");
                return 3;
            };
            match check_dir(&dir, &release, Depth::Sha) {
                Ok(n) => {
                    println!("{}: release {}, {n} files, every checksum right", dir.display(), read_stamp(&dir).map(|s| s.0).unwrap_or_default());
                    0
                }
                Err(p) => {
                    let (h, t) = p.text(&release, &where_now());
                    println!("{}: {h}\n{t}", dir.display());
                    3
                }
            }
        }
        Some("status") | None => {
            print!("{}", status_lines());
            0
        }
        Some(o) => {
            eprintln!("usage: sgw data [status|locate [--no-install] [--no-window]|verify [DIR]] (got {o})");
            2
        }
    }
}

fn tree_bytes(p: &Path) -> u64 {
    let Ok(rd) = std::fs::read_dir(p) else { return std::fs::symlink_metadata(p).map(|m| m.len()).unwrap_or(0) };
    rd.flatten()
        .map(|e| match e.file_type() {
            Ok(t) if t.is_dir() => tree_bytes(&e.path()),
            _ => e.metadata().map(|m| m.len()).unwrap_or(0),
        })
        .sum()
}

pub fn old_data() -> Vec<(PathBuf, String, u64)> {
    let release = iq_common::release::built();
    let Some(root) = data_root(&env_get) else { return vec![] };
    if iq_common::release::is_dev(release) {
        return vec![];
    }
    let mut v: Vec<(PathBuf, String, u64)> = std::fs::read_dir(&root)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
        .filter_map(|e| {
            let n = e.file_name().to_string_lossy().into_owned();
            let stamp = n.strip_prefix('.').and_then(|s| s.strip_suffix(".partial")).unwrap_or(&n).to_string();
            let ok = stamp.len() == 11 && stamp.as_bytes()[6] == b'-' && stamp.bytes().enumerate().all(|(i, b)| i == 6 || b.is_ascii_digit());
            (ok && stamp != release).then(|| (e.path(), stamp, 0))
        })
        .collect();
    for d in &mut v {
        d.2 = tree_bytes(&d.0);
    }
    v.sort_by(|a, b| a.1.cmp(&b.1));
    v
}

pub fn old_data_line() -> String {
    let v = old_data();
    if v.is_empty() {
        return String::new();
    }
    let list: Vec<String> = v.iter().map(|(_, s, b)| format!("release {s} ({})", gb(*b))).collect();
    let root = data_root(&env_get).map(|r| r.display().to_string()).unwrap_or_default();
    format!("{} in {root}", list.join(", "))
}

pub fn delete_old() -> String {
    let v = old_data();
    let (mut freed, mut errs) = (0u64, vec![]);
    for (p, s, b) in &v {
        match std::fs::remove_dir_all(p) {
            Ok(()) => freed += b,
            Err(e) => errs.push(format!("{s}: {e}")),
        }
    }
    if errs.is_empty() {
        format!("Old game data deleted: {} freed.", gb(freed))
    } else {
        format!("Old game data: {} freed; not deleted: {}", gb(freed), errs.join("; "))
    }
}

pub fn status_lines() -> String {
    let release = iq_common::release::built();
    let mut out = String::from("Game data\n");
    let dir = env_get("SGW_DATA_DIR").filter(|v| !v.is_empty()).map(PathBuf::from).or_else(iq_common::platform::release_dir);
    match dir {
        Some(d) => match check_dir(&d, release, Depth::Sizes) {
            Ok(n) => out.push_str(&format!("  found   release {} in {} ({n} files, sizes right; every checksum: sgw data verify)\n", read_stamp(&d).map(|s| s.0).unwrap_or_default(), d.display())),
            Err(p) => out.push_str(&format!("  PROBLEM {}: {}\n", d.display(), p.text(release, &where_now()).0)),
        },
        None => match locate(release, &env_get, appimage_dir().as_deref()) {
            Ok(Found::Ready(d)) => out.push_str(&format!("  found   {}\n", d.display())),
            Ok(Found::Zips(z, r)) => out.push_str(&format!(
                "  not unpacked yet: {} next to the program; the menu unpacks {} into {}\n",
                if z.len() == 1 { "the data file".to_string() } else { format!("{} data files", z.len()) },
                if z.len() == 1 { "it" } else { "them" },
                r.join(release).display()
            )),
            Err(p) => out.push_str(&format!("  MISSING {}\n", p.text(release, &where_now()).0)),
        },
    }
    let old = old_data_line();
    if !old.is_empty() {
        out.push_str(&format!("  Old game data: {old} (Global settings: Delete old data)\n"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_zip(path: &Path, members: &[(&str, &[u8], bool)]) {
        let mut out = vec![];
        let mut cd = vec![];
        for (name, data, deflate) in members {
            let mut crc = flate2::Crc::new();
            crc.update(data);
            let body = if *deflate {
                let mut e = flate2::write::DeflateEncoder::new(vec![], flate2::Compression::best());
                e.write_all(data).unwrap();
                e.finish().unwrap()
            } else {
                data.to_vec()
            };
            let off = out.len() as u32;
            let method: u16 = if *deflate { 8 } else { 0 };
            let mut h = vec![];
            h.extend(0x0403_4b50u32.to_le_bytes());
            h.extend(20u16.to_le_bytes());
            h.extend(0u16.to_le_bytes());
            h.extend(method.to_le_bytes());
            h.extend([0u8; 4]);
            h.extend(crc.sum().to_le_bytes());
            h.extend((body.len() as u32).to_le_bytes());
            h.extend((data.len() as u32).to_le_bytes());
            h.extend((name.len() as u16).to_le_bytes());
            h.extend(0u16.to_le_bytes());
            h.extend(name.as_bytes());
            out.extend(&h);
            out.extend(&body);
            let mut c = vec![];
            c.extend(0x0201_4b50u32.to_le_bytes());
            c.extend(0x031eu16.to_le_bytes());
            c.extend(20u16.to_le_bytes());
            c.extend(0u16.to_le_bytes());
            c.extend(method.to_le_bytes());
            c.extend([0u8; 4]);
            c.extend(crc.sum().to_le_bytes());
            c.extend((body.len() as u32).to_le_bytes());
            c.extend((data.len() as u32).to_le_bytes());
            c.extend((name.len() as u16).to_le_bytes());
            c.extend([0u8; 8]);
            c.extend(0u32.to_le_bytes());
            c.extend(off.to_le_bytes());
            c.extend(name.as_bytes());
            cd.extend(c);
        }
        let cd_off = out.len() as u32;
        out.extend(&cd);
        out.extend(0x0605_4b50u32.to_le_bytes());
        out.extend([0u8; 4]);
        out.extend((members.len() as u16).to_le_bytes());
        out.extend((members.len() as u16).to_le_bytes());
        out.extend((cd.len() as u32).to_le_bytes());
        out.extend(cd_off.to_le_bytes());
        out.extend(0u16.to_le_bytes());
        std::fs::write(path, out).unwrap();
    }

    fn sha(b: &[u8]) -> String {
        hex(&Sha256::digest(b))
    }

    fn two_parts(dir: &Path, r: &str, broken: bool) -> Vec<PathBuf> {
        let stamp = format!("{r}\nparts 2\n");
        let a: &[u8] = b"track data, track data, track data";
        let b: &[u8] = b"terrain";
        let m1 = format!("# test\nstamp {r}\npart 1 of 2\n{} {} DATA_STAMP\n{} {} SAT/a b.dat\n", sha(stamp.as_bytes()), stamp.len(), sha(a), a.len());
        let m2 = format!("stamp {r}\npart 2 of 2\n{} {} SUN/terrain/t.bin\n", sha(b), b.len());
        let (z1, z2) = (dir.join(format!("SGW-data-{r}-1of2.zip")), dir.join(format!("SGW-data-{r}-2of2.zip")));
        let top = format!("SGW-{r}");
        let a2: &[u8] = if broken { b"track data, track data, track dat!" } else { a };
        write_zip(&z1, &[(&format!("{top}/"), b"", false), (&format!("{top}/{}", manifest_name(1, 2)), m1.as_bytes(), true), (&format!("{top}/DATA_STAMP"), stamp.as_bytes(), false), (&format!("{top}/SAT/a b.dat"), a2, true)]);
        write_zip(&z2, &[(&format!("{top}/{}", manifest_name(2, 2)), m2.as_bytes(), false), (&format!("{top}/SUN/terrain/t.bin"), b, true)]);
        vec![z1, z2]
    }

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("sgw-datapack-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn manifest_lines() {
        let m = Manifest::parse(&format!("# x\r\nstamp 261220-1200\r\npart 2 of 3\r\n{} 12 a/b c.txt\r\n", "A".repeat(64))).unwrap();
        assert_eq!((m.stamp.as_str(), m.part, m.parts, m.files[0].path.as_str(), m.files[0].size), ("261220-1200", 2, 3, "a/b c.txt", 12));
        assert!(Manifest::parse("stamp x\npart 3 of 2\n").is_err());
        assert!(Manifest::parse("stamp x\npart 1 of 1\nnot-a-sha 1 a\n").is_err());
        assert_eq!(data_zip_names("261220-1200", 2), ["SGW-data-261220-1200-1of2.zip", "SGW-data-261220-1200-2of2.zip"]);
        assert_eq!((manifest_name(1, 1).as_str(), manifest_name(2, 3).as_str()), ("MANIFEST-data.txt", "MANIFEST-data-2of3.txt"));
    }

    #[test]
    fn installs_checks_and_resumes() {
        let d = tmp("install");
        let r = "261220-1200";
        let zips = two_parts(&d, r, false);
        let root = d.join("data");
        let mut ticks = 0;
        let got = install(&zips, &root, r, &mut |_| ticks += 1).unwrap();
        assert_eq!(got, root.join(r));
        assert!(ticks > 0);
        assert_eq!(std::fs::read(got.join("SAT/a b.dat")).unwrap(), b"track data, track data, track data");
        assert_eq!(check_dir(&got, r, Depth::Sha), Ok(3));
        assert!(got.join(COMPLETE_MARK).is_file() && !root.join(format!(".{r}.partial")).exists());
        let get = |k: &str| (k == "SGW_DATA_HOME").then(|| root.display().to_string());
        assert_eq!(locate(r, &get, None), Ok(Found::Ready(got.clone())));
        assert_eq!(check_dir(&got, "261221-0900", Depth::Stamp), Err(Problem::Mismatch { found: r.into() }));
        std::fs::write(got.join("SUN/terrain/t.bin"), b"terrabn").unwrap();
        assert!(matches!(check_dir(&got, r, Depth::Sha), Err(Problem::Damaged { .. })));
        assert_eq!(check_dir(&got, r, Depth::Sizes), Ok(3));
        let root2 = d.join("data2");
        let part = root2.join(format!(".{r}.partial"));
        std::fs::create_dir_all(part.join("SUN/terrain")).unwrap();
        std::fs::write(part.join("SUN/terrain/t.bin"), b"terrain").unwrap();
        install(&zips, &root2, r, &mut |_| {}).unwrap();
        assert_eq!(check_dir(&root2.join(r), r, Depth::Sha), Ok(3));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn one_data_file() {
        let d = tmp("one");
        let r = "261220-1200";
        let stamp = format!("{r}\nparts 1\n");
        let a: &[u8] = b"all the data in one file";
        let m = format!("stamp {r}\npart 1 of 1\n{} {} DATA_STAMP\n{} {} SUN/drive_c/x y.bin\n", sha(stamp.as_bytes()), stamp.len(), sha(a), a.len());
        let z = d.join(format!("SGW-data-{r}.zip"));
        let top = format!("SGW-{r}");
        write_zip(&z, &[(&format!("{top}/MANIFEST-data.txt"), m.as_bytes(), true), (&format!("{top}/DATA_STAMP"), stamp.as_bytes(), false), (&format!("{top}/SUN/drive_c/x y.bin"), a, true)]);
        let get = |k: &str| (k == "SGW_DATA_HOME").then(|| d.join("data").display().to_string());
        let Ok(Found::Zips(zips, root)) = locate(r, &get, Some(&d)) else { panic!("the zip next to the program is not found") };
        assert_eq!(zips, vec![z]);
        let got = install(&zips, &root, r, &mut |_| {}).unwrap();
        assert!(got.join("MANIFEST-data.txt").is_file());
        assert_eq!(check_dir(&got, r, Depth::Sha), Ok(2));
        assert_eq!(locate(r, &get, Some(&d)), Ok(Found::Ready(got)));
        let (_, t) = Problem::Missing { others: vec![] }.text(r, &Where { dir: Some(d.clone()), parts: data_zip_names(r, 1) });
        assert!(t.contains("needs its game data file:\n    SGW-data-261220-1200.zip") && t.contains("Put it next to"), "{t}");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn two_starts_at_once_install_once() {
        let d = tmp("twice");
        let r = "261220-1200";
        let zips = two_parts(&d, r, false);
        let root = d.join("data");
        let t: Vec<_> = (0..2)
            .map(|_| {
                let (z, root) = (zips.clone(), root.clone());
                std::thread::spawn(move || install(&z, &root, r, &mut |_| {}))
            })
            .collect();
        for h in t {
            assert_eq!(h.join().unwrap(), Ok(root.join(r)));
        }
        assert_eq!(check_dir(&root.join(r), r, Depth::Sha), Ok(3));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn refuses_wrong_parts_and_damage() {
        let d = tmp("refuse");
        let r = "261220-1200";
        let zips = two_parts(&d, r, true);
        assert!(matches!(install(&zips, &d.join("data"), r, &mut |_| {}), Err(Problem::Damaged { .. })));
        let good = d.join("good");
        std::fs::create_dir_all(&good).unwrap();
        let zips = two_parts(&good, r, false);
        assert_eq!(install(&zips[1..], &d.join("data3"), r, &mut |_| {}), Err(Problem::PartMissing { part: 1, parts: 2 }));
        assert!(matches!(install(&zips, &d.join("data4"), "261221-0900", &mut |_| {}), Err(Problem::Mismatch { .. })));
        let get = |k: &str| (k == "SGW_DATA_HOME").then(|| d.join("dataX").display().to_string());
        assert!(matches!(locate(r, &get, Some(&good)), Ok(Found::Zips(z, _)) if z.len() == 2));
        assert_eq!(locate("261221-0900", &get, Some(&good)), Err(Problem::Missing { others: vec![r.into()] }));
        let (h, t) = Problem::Missing { others: vec![] }.text(r, &Where { dir: Some(good.clone()), parts: data_zip_names(r, 2) });
        assert!(h.contains("missing") && t.contains("SGW-data-261220-1200-2of2.zip"), "{t}");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn names_inside_the_top_folder_only() {
        assert_eq!(inner_name("SGW-1/a/b", "SGW-1"), Some("a/b"));
        for n in ["SGW-1/", "SGW-1/a/", "SGW-1/../x", "SGW-2/a", "SGW-1/a//b", "SGW-1/a\\b", "SGW-1/./a"] {
            assert_eq!(inner_name(n, "SGW-1"), None, "{n}");
        }
    }
}
