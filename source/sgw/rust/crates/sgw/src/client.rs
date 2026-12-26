// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::path::PathBuf;
use std::time::Duration;

use serde_json::Value;

fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_default())
}

pub fn matchmaker_url() -> Option<String> {
    let u = std::env::var("SGW_URL").ok().filter(|u| !u.is_empty()).or_else(|| {
        [".config/sgw/url", ".config/sgweek/url"].iter().find_map(|p| {
            let s = std::fs::read_to_string(home().join(p)).ok()?;
            Some(s.lines().next().unwrap_or("").trim().to_string())
        })
    })?;
    let u = u.trim_end_matches('/').to_string();
    (!u.is_empty()).then_some(u)
}

pub fn split_url(url: &str) -> Result<(String, u16, String), String> {
    let rest = url.strip_prefix("http://").ok_or_else(|| format!("only http:// matchmakers are supported here ({url})"))?;
    let (hp, base) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, ""),
    };
    let (host, port) = match hp.rsplit_once(':') {
        Some((h, p)) => (h, p.parse::<u16>().map_err(|_| format!("bad port in {url}"))?),
        None => (hp, 80),
    };
    Ok((host.to_string(), port, base.trim_end_matches('/').to_string()))
}

pub fn http_get(base: &str, path: &str, timeout: Duration) -> Result<(u16, Vec<u8>), String> {
    let (host, port, prefix) = split_url(base)?;
    let addr = (host.as_str(), port).to_socket_addrs().map_err(|e| e.to_string())?.next().ok_or("no address")?;
    let mut s = TcpStream::connect_timeout(&addr, timeout).map_err(|e| e.to_string())?;
    s.set_read_timeout(Some(timeout)).ok();
    s.set_write_timeout(Some(timeout)).ok();
    let req = format!("GET {prefix}{path} HTTP/1.0\r\nHost: {host}:{port}\r\nUser-Agent: sgw/1\r\nConnection: close\r\n\r\n");
    s.write_all(req.as_bytes()).map_err(|e| e.to_string())?;
    let mut buf = Vec::new();
    s.read_to_end(&mut buf).map_err(|e| e.to_string())?;
    parse_response(&buf)
}

pub fn parse_response(buf: &[u8]) -> Result<(u16, Vec<u8>), String> {
    let split = buf.windows(4).position(|w| w == b"\r\n\r\n").ok_or("malformed response")?;
    let head = String::from_utf8_lossy(&buf[..split]);
    let status = head.lines().next().and_then(|l| l.split_whitespace().nth(1)).and_then(|c| c.parse().ok()).ok_or("malformed status line")?;
    Ok((status, buf[split + 4..].to_vec()))
}

fn enc(s: &str) -> String {
    let mut o = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            o.push(b as char);
        } else {
            o.push_str(&format!("%{b:02X}"));
        }
    }
    o
}

fn local_tz() -> Option<String> {
    if let Ok(tz) = std::env::var("TZ") {
        if tz.contains('/') {
            return Some(tz.trim_start_matches(':').to_string());
        }
    }
    let link = std::fs::canonicalize("/etc/localtime").ok()?;
    let s = link.to_string_lossy();
    s.split_once("zoneinfo/").map(|(_, z)| z.to_string())
}

#[cfg(not(unix))]
fn utc_offset_min() -> i64 {
    iq_common::localtime::utc_offset_min()
}

#[cfg(unix)]
fn utc_offset_min() -> i64 {
    unsafe {
        let t = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        libc::localtime_r(&t, &mut tm);
        tm.tm_gmtoff / 60
    }
}

fn where_query() -> String {
    match local_tz() {
        Some(z) => format!("tz={}", enc(&z).replace("%2F", "/")),
        None => format!("utc_offset_min={}", utc_offset_min()),
    }
}

fn get_json(base: &str, path: &str) -> Result<(u16, Value), String> {
    let (code, body) = http_get(base, path, Duration::from_secs(10))?;
    let j = serde_json::from_slice(&body).unwrap_or_else(|_| serde_json::json!({"error": format!("HTTP {code}")}));
    Ok((code, j))
}

pub fn url_cmd() -> i32 {
    match matchmaker_url() {
        Some(u) => {
            println!("{u}");
            0
        }
        None => {
            println!();
            2
        }
    }
}

fn need_url() -> Result<String, i32> {
    matchmaker_url().ok_or_else(|| {
        eprintln!("sgw: no matchmaker configured (set SGW_URL or write it to ~/.config/sgw/url)");
        2
    })
}

fn net_err(base: &str, e: String) -> i32 {
    eprintln!("sgw: cannot reach {base}: {e}");
    4
}

pub fn today_line(j: &Value) -> Option<String> {
    let games: Vec<&str> = j["games"].as_array()?.iter().filter_map(|g| g["name"].as_str()).collect();
    Some(format!("{}: {} ({})", j["weekday"].as_str()?, j["name"].as_str()?, games.join(", ")))
}

pub fn list_lines(j: &Value) -> Vec<String> {
    j["games"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|g| {
                    format!(
                        "{} {} {} {}",
                        g["host"].as_str().unwrap_or(""),
                        g["port"].as_i64().unwrap_or(0),
                        g["players"].as_i64().unwrap_or(0),
                        g["title"].as_str().unwrap_or("").replace('\n', " ")
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

pub fn today_cmd() -> i32 {
    let base = match need_url() {
        Ok(b) => b,
        Err(c) => return c,
    };
    match get_json(&base, &format!("/api/today?{}", where_query())) {
        Err(e) => net_err(&base, e),
        Ok((code, j)) if code != 200 => {
            eprintln!("sgw: {}", j["error"].as_str().unwrap_or("error"));
            3
        }
        Ok((_, j)) => match today_line(&j) {
            Some(l) => {
                println!("{l}");
                0
            }
            None => {
                eprintln!("sgw: unexpected reply from {base}");
                3
            }
        },
    }
}

pub fn list_cmd(args: &[String]) -> i32 {
    let mut game = None;
    let mut json = false;
    let mut build = iq_common::release::version();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--game" => game = it.next().cloned(),
            "--json" => json = true,
            "--build" => build = it.next().cloned().unwrap_or_default(),
            _ => {
                eprintln!("usage: sgw list --game GAME [--json] [--build B]");
                return 2;
            }
        }
    }
    let Some(game) = game else {
        eprintln!("usage: sgw list --game GAME [--json] [--build B]");
        return 2;
    };
    let base = match need_url() {
        Ok(b) => b,
        Err(c) => return c,
    };
    let path = format!("/api/games?game={}{}", enc(&game), if build.is_empty() { String::new() } else { format!("&build={}", enc(&build)) });
    match get_json(&base, &path) {
        Err(e) => net_err(&base, e),
        Ok((code, j)) if code != 200 => {
            eprintln!("sgw: {}", j["error"].as_str().unwrap_or("error"));
            3
        }
        Ok((_, j)) => {
            if let Some(n) = j["hidden_other_builds"].as_i64().filter(|n| *n != 0) {
                eprintln!("sgw: {n} {game} game(s) not shown: built from a different commit than yours ({build})");
            }
            if json {
                println!("{}", j["games"]);
            } else {
                for l in list_lines(&j) {
                    println!("{l}");
                }
            }
            0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    #[test]
    fn urls_and_replies() {
        assert_eq!(split_url("http://192.168.1.2:8090/").unwrap(), ("192.168.1.2".into(), 8090, "".into()));
        assert_eq!(split_url("http://h/x/").unwrap(), ("h".into(), 80, "/x".into()));
        assert!(split_url("https://h").is_err());
        let r = parse_response(b"HTTP/1.0 404 Not Found\r\nX: y\r\n\r\n{\"error\":\"no\"}").unwrap();
        assert_eq!(r.0, 404);
        assert_eq!(r.1, b"{\"error\":\"no\"}");
        let j = serde_json::json!({"weekday":"MON","name":"Poker","games":[{"name":"pokerIQ"},{"name":"x"}]});
        assert_eq!(today_line(&j).unwrap(), "MON: Poker (pokerIQ, x)");
        let j = serde_json::json!({"games":[{"host":"10.0.0.1","port":7777,"players":2,"title":"a\nb"}]});
        assert_eq!(list_lines(&j), ["10.0.0.1 7777 2 a b"]);
        assert_eq!(enc("a b/c"), "a%20b%2Fc");
    }

    #[test]
    fn get_only_against_a_local_server() {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let h = std::thread::spawn(move || {
            let (mut s, _) = l.accept().unwrap();
            let mut b = [0u8; 512];
            let n = s.read(&mut b).unwrap();
            s.write_all(b"HTTP/1.0 200 OK\r\n\r\n{\"ok\":1}").unwrap();
            String::from_utf8_lossy(&b[..n]).lines().next().unwrap().to_string()
        });
        let (c, body) = http_get(&format!("http://127.0.0.1:{port}"), "/api/today?tz=UTC", Duration::from_secs(2)).unwrap();
        assert_eq!((c, body.as_slice()), (200, &b"{\"ok\":1}"[..]));
        assert_eq!(h.join().unwrap(), "GET /api/today?tz=UTC HTTP/1.0");
    }
}

pub fn http_json(base: &str, method: &str, path: &str, body: Option<&Value>, timeout: Duration) -> Result<(u16, Value), String> {
    let (host, port, prefix) = split_url(base)?;
    let addr = (host.as_str(), port).to_socket_addrs().map_err(|e| e.to_string())?.next().ok_or("no address")?;
    let mut s = TcpStream::connect_timeout(&addr, timeout).map_err(|e| e.to_string())?;
    s.set_read_timeout(Some(timeout)).ok();
    s.set_write_timeout(Some(timeout)).ok();
    let data = body.map(|b| b.to_string()).unwrap_or_default();
    let mut req = format!("{method} {prefix}{path} HTTP/1.0\r\nHost: {host}:{port}\r\nUser-Agent: sgw/1\r\nConnection: close\r\n");
    if body.is_some() {
        req += &format!("Content-Type: application/json\r\nContent-Length: {}\r\n", data.len());
    }
    req += "\r\n";
    req += &data;
    s.write_all(req.as_bytes()).map_err(|e| e.to_string())?;
    let mut buf = Vec::new();
    s.read_to_end(&mut buf).map_err(|e| e.to_string())?;
    let (code, reply) = parse_response(&buf)?;
    let j = serde_json::from_slice(&reply).unwrap_or_else(|_| serde_json::json!({"error": format!("HTTP {code}")}));
    Ok((code, j))
}

pub fn url_set_cmd(url: &str) -> i32 {
    if !url.starts_with("http://") && !url.starts_with("https://") {
        eprintln!("sgw: a matchmaker URL starts with http:// or https://");
        return 2;
    }
    let p = home().join(".config/sgw/url");
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let u = url.trim_end_matches('/');
    if let Err(e) = std::fs::write(&p, format!("{u}\n")) {
        eprintln!("sgw: cannot write {}: {e}", p.display());
        return 2;
    }
    println!("sgw: matchmaker set to {u} (your games read it when they start)");
    if std::env::var("SGW_URL").is_ok_and(|v| !v.is_empty()) {
        eprintln!("sgw: note: SGW_URL is set in this shell and overrides it");
    }
    0
}

static STOP: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

extern "C" fn on_signal(_: libc::c_int) {
    STOP.store(true, std::sync::atomic::Ordering::SeqCst);
}

pub fn announce_body(game: &str, port: i64, title: &str, players: i64, max: i64, version: &str, name: &str, build: &str, note: &str, host: Option<&str>) -> Value {
    let mut b = match local_tz() {
        Some(z) => serde_json::json!({"tz": z}),
        None => serde_json::json!({"utc_offset_min": utc_offset_min()}),
    };
    for (k, v) in [
        ("game", Value::from(game)),
        ("port", Value::from(port)),
        ("title", Value::from(title)),
        ("players", Value::from(players)),
        ("max_players", Value::from(max)),
        ("version", Value::from(version)),
        ("name", Value::from(name)),
        ("build", Value::from(build)),
        ("note", Value::from(note)),
    ] {
        b[k] = v;
    }
    if let Some(h) = host {
        b["host"] = Value::from(h);
    }
    b
}

pub fn announce_cmd(args: &[String]) -> i32 {
    let usage = || {
        eprintln!("usage: sgw announce --game GAME --port PORT [--title T] [--players N] [--max N] [--version V] [--build B] [--host H] [--name N] [--note T] [--every S]");
        2
    };
    let (mut game, mut port) = (None::<String>, None::<i64>);
    let (mut title, mut version, mut note, mut host) = (String::new(), String::new(), String::new(), None::<String>);
    let (mut players, mut max, mut every) = (1i64, 0i64, 30.0f64);
    let mut build = iq_common::release::version();
    let mut name = std::env::var("SGW_NAME").ok().filter(|s| !s.is_empty()).or_else(|| std::env::var("USER").ok()).unwrap_or_default();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut v = || it.next().cloned();
        match a.as_str() {
            "--game" => game = v(),
            "--port" => port = v().and_then(|s| s.parse().ok()),
            "--title" => title = v().unwrap_or_default(),
            "--players" => players = v().and_then(|s| s.parse().ok()).unwrap_or(1),
            "--max" => max = v().and_then(|s| s.parse().ok()).unwrap_or(0),
            "--version" => version = v().unwrap_or_default(),
            "--build" => build = v().unwrap_or_default(),
            "--host" => host = v(),
            "--name" => name = v().unwrap_or_default(),
            "--note" => note = v().unwrap_or_default(),
            "--every" => every = v().and_then(|s| s.parse().ok()).unwrap_or(30.0),
            _ => return usage(),
        }
    }
    let (Some(game), Some(port)) = (game, port) else { return usage() };
    let base = match need_url() {
        Ok(b) => b,
        Err(c) => return c,
    };
    let t = Duration::from_secs(10);
    let body = announce_body(&game, port, &title, players, max, &version, &name, &build, &note, host.as_deref());
    let (gid, token) = match http_json(&base, "POST", "/api/games", Some(&body), t) {
        Err(e) => return net_err(&base, e),
        Ok((201, j)) => (j["id"].clone(), j["token"].clone()),
        Ok((code, j)) => {
            eprintln!("sgw: {}", j["error"].as_str().map(String::from).unwrap_or_else(|| format!("refused ({code})")));
            return 3;
        }
    };
    let gid = gid.as_str().map(String::from).unwrap_or_else(|| gid.to_string());
    println!("sgw: listed as {gid} on {base}");
    let _ = std::io::stdout().flush();
    unsafe {
        libc::signal(libc::SIGTERM, on_signal as libc::sighandler_t);
        libc::signal(libc::SIGINT, on_signal as libc::sighandler_t);
    }
    if unsafe { libc::isatty(0) } == 0 {
        std::thread::spawn(|| {
            let _ = std::io::copy(&mut std::io::stdin(), &mut std::io::sink());
            STOP.store(true, std::sync::atomic::Ordering::SeqCst);
        });
    }
    let tok = serde_json::json!({"token": token});
    let step = Duration::from_millis(200);
    let mut waited = Duration::ZERO;
    let period = Duration::from_secs_f64(every.max(0.2));
    while !STOP.load(std::sync::atomic::Ordering::SeqCst) {
        std::thread::sleep(step);
        waited += step;
        if waited >= period {
            waited = Duration::ZERO;
            let _ = http_json(&base, "POST", &format!("/api/games/{gid}/heartbeat"), Some(&tok), t);
        }
    }
    let _ = http_json(&base, "DELETE", &format!("/api/games/{gid}"), Some(&tok), t);
    println!("sgw: withdrawn");
    0
}
