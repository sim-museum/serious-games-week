// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Program {
    pub word: &'static str,
    pub bin: &'static str,
    pub env: &'static str,
    pub under_root: &'static [&'static str],
    pub game: &'static str,
    pub build_hint: &'static str,
}

pub const PROGRAMS: [Program; 4] = [
    Program {
        word: "bridge",
        bin: "biq",
        env: "SGW_BIQ",
        under_root: &["FRI/bridgeIQ/rust/target/release/biq"],
        game: "Bridge",
        build_hint: "build it with `cargo build --release -p biq_ui` in FRI/bridgeIQ/rust, or set SGW_BIQ",
    },
    Program {
        word: "ultimate",
        bin: "vancouver-ultimate",
        env: "SGW_VU_BIN",
        under_root: &["TUE/vancouver-ultimate", "TUE/ultimate_rust/rust/target/release/vancouver-ultimate"],
        game: "Ultimate",
        build_hint: "build it with `cargo build --release -p vu_view` in TUE/ultimate_rust/rust, or set SGW_VU_BIN",
    },
    Program {
        word: "racing",
        bin: "racer_launcher",
        env: "SGW_RACER_LAUNCHER",
        under_root: &["rust/target/release/racer_launcher"],
        game: "Sim Racing",
        build_hint: "build it with `cargo build --release -p racer_launcher -p racer` in rust/, or set SGW_RACER_LAUNCHER (SGW_RACER_BIN is the racer itself)",
    },
    BOB,
];

pub const BOB: Program = Program {
    word: "bob",
    bin: "bob-run",
    env: "SGW_BOB_RUN",
    under_root: BOB_UNDER_ROOT,
    game: bob::TITLE,
    build_hint: BOB_HINT,
};
#[cfg(not(any(windows, target_os = "macos")))]
const BOB_UNDER_ROOT: &[&str] = &["SUN/bob.AppDir/AppRun", "SUN/bob-run.sh"];
#[cfg(not(any(windows, target_os = "macos")))]
const BOB_HINT: &str = "install Combat Flight Sim 1940 under SUN/ (SUN/bob.AppDir or SUN/bob-run.sh), or set SGW_BOB_RUN";
#[cfg(windows)]
const BOB_UNDER_ROOT: &[&str] = &["SUN/bob.exe"];
#[cfg(windows)]
const BOB_HINT: &str = "unpack the flight sim add-on into the Serious Games Week folder (it adds the SUN folder), or set SGW_BOB_RUN";
#[cfg(target_os = "macos")]
const BOB_UNDER_ROOT: &[&str] = &["SUN/bob"];
#[cfg(target_os = "macos")]
const BOB_HINT: &str = "unzip the Mac file and the data file into one folder (they add the SUN folder), or set SGW_BOB_RUN";

pub fn flight_missing_here() -> Option<&'static str> {
    if cfg!(any(windows, target_os = "macos")) && find(&BOB).is_none() {
        Some("Combat Flight Sim 1940 is not installed here: unpack the flight sim add-on into the Serious Games Week folder (it adds the SUN folder).")
    } else {
        None
    }
}

pub const LATER: &str = "to be added in a later version";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlightSim {
    pub id: &'static str,
    pub name: &'static str,
    pub prog: Option<Program>,
    pub plan: bool,
}

impl FlightSim {
    pub fn available(&self) -> bool {
        self.prog.is_some()
    }
}

pub const FLIGHT_SIMS: [FlightSim; 3] = [
    FlightSim { id: "bob", name: bob::TITLE, prog: Some(BOB), plan: true },
    FlightSim { id: "cfs1950", name: "Combat Flight Sim 1950", prog: None, plan: false },
    FlightSim { id: "cfs1960", name: "Combat Flight Sim 1960-1990", prog: None, plan: false },
];

pub fn flight_sims_from(exe: Option<&Path>, sgw_root: Option<&Path>) -> Vec<(FlightSim, PathBuf)> {
    FLIGHT_SIMS.iter().filter_map(|f| find_from(f.prog.as_ref()?, exe, sgw_root).map(|p| (*f, p))).collect()
}

pub fn flight_sims() -> Vec<(FlightSim, PathBuf)> {
    let exe = std::env::current_exe().ok();
    flight_sims_from(exe.as_deref(), env_path("SGW_ROOT").as_deref())
}

pub fn flight_sim(id: &str) -> Option<&'static FlightSim> {
    FLIGHT_SIMS.iter().find(|f| f.id == id)
}

pub fn run_bob(args: &[String]) -> i32 {
    if let Some(m) = flight_missing_here() {
        eprintln!("sgw bob: {m}");
        return 2;
    }
    let launcher = program("bob").and_then(find);
    let (show, rest) = bob_launcher::route(args, &|k| std::env::var(k).ok());
    if show {
        bob_launcher::run(launcher, &rest)
    } else {
        bob_launcher::run_direct(launcher, &rest)
    }
}

pub fn run_flight(args: &[String]) -> i32 {
    if let Some(m) = flight_missing_here() {
        eprintln!("sgw flight: {m}");
        return 2;
    }
    let id = args.first().map(String::as_str).unwrap_or("bob");
    let rest = if args.is_empty() { &[][..] } else { &args[1..] };
    let Some(f) = flight_sim(id) else {
        eprintln!("sgw flight: no flight sim `{id}` (bob: {})", bob::TITLE);
        return 2;
    };
    if f.id == "bob" {
        return run_bob(rest);
    }
    let Some(prog) = f.prog.as_ref() else {
        eprintln!("sgw flight {id}: {} is {LATER}.", f.name);
        return 2;
    };
    let Some(path) = find(prog) else {
        eprintln!("sgw flight {id}: {} is not installed here; {}", f.name, prog.build_hint);
        return 1;
    };
    let err = exec(std::process::Command::new(&path).args(rest));
    eprintln!("sgw flight {id}: cannot start {}: {err}", path.display());
    1
}

pub fn program(word: &str) -> Option<&'static Program> {
    PROGRAMS.iter().find(|p| p.word == word)
}

pub fn candidates(p: &Program, exe: Option<&Path>, sgw_root: Option<&Path>, env_val: Option<&Path>, home: Option<&Path>) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = vec![];
    if let Some(b) = env_val {
        v.push(b.to_path_buf());
    }
    if let Some(d) = exe.and_then(Path::parent) {
        v.push(d.join(p.bin));
    }
    for rel in p.under_root {
        if let Some(r) = sgw_root {
            v.push(r.join(rel));
        }
    }
    if let Some(d) = exe.and_then(Path::parent) {
        for anc in d.ancestors().skip(1).take(6) {
            for rel in p.under_root {
                v.push(anc.join(rel));
            }
        }
    }
    if let Some(h) = home {
        for rel in p.under_root {
            v.push(h.join("sgw").join(rel));
        }
    }
    if !std::env::consts::EXE_SUFFIX.is_empty() {
        let given = env_val.map(Path::to_path_buf);
        v = v.into_iter().map(|c| if Some(&c) == given.as_ref() || c.extension().is_some() { c } else { c.with_extension("exe") }).collect();
    }
    let mut seen = std::collections::HashSet::new();
    v.retain(|c| seen.insert(c.clone()));
    v
}

fn is_exec(p: &Path) -> bool {
    iq_common::platform::is_executable(p)
}

pub fn exec(cmd: &mut std::process::Command) -> std::io::Error {
    if iq_common::logs::to_file() {
        return match cmd.status() {
            Ok(st) => iq_common::logs::exit(exit_code(st)),
            Err(e) => e,
        };
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.exec()
    }
    #[cfg(not(unix))]
    {
        match cmd.status() {
            Ok(st) => std::process::exit(st.code().unwrap_or(1)),
            Err(e) => e,
        }
    }
}

fn exit_code(st: std::process::ExitStatus) -> i32 {
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        if let Some(sig) = st.signal() {
            return 128 + sig;
        }
    }
    st.code().unwrap_or(1)
}

fn env_path(k: &str) -> Option<PathBuf> {
    std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from)
}

pub fn find_from(p: &Program, exe: Option<&Path>, sgw_root: Option<&Path>) -> Option<PathBuf> {
    let (env_val, home) = (env_path(p.env), env_path("HOME"));
    candidates(p, exe, sgw_root, env_val.as_deref(), home.as_deref()).into_iter().find(|c| is_exec(c))
}

pub fn find_local(p: &Program, exe: Option<&Path>, sgw_root: Option<&Path>) -> Option<PathBuf> {
    candidates(p, exe, sgw_root, None, None).into_iter().find(|c| is_exec(c))
}

pub fn find(p: &Program) -> Option<PathBuf> {
    let exe = std::env::current_exe().ok();
    find_from(p, exe.as_deref(), env_path("SGW_ROOT").as_deref())
}

pub fn run(word: &str, args: &[String]) -> i32 {
    let Some(p) = program(word) else {
        eprintln!("sgw: no program for `{word}`");
        return 2;
    };
    let Some(path) = find(p) else {
        eprintln!("sgw {word}: {} ({}) is not next to sgw and no build of it was found; {}", p.game, p.bin, p.build_hint);
        return 1;
    };
    let mut cmd = std::process::Command::new(&path);
    cmd.args(args);
    if word == "racing" && std::env::var_os("RACER_GAME_DIR").is_none() {
        if let Some(d) = racer_game_dir() {
            let _ = std::fs::create_dir_all(&d);
            cmd.env("RACER_GAME_DIR", d);
        }
    }
    let err = exec(&mut cmd);
    eprintln!("sgw {word}: cannot start {}: {err}", path.display());
    1
}

pub fn racer_game_dir() -> Option<PathBuf> {
    match env_path("XDG_CONFIG_HOME") {
        Some(x) => Some(x.join("sgw/racer")),
        None => env_path("HOME").map(|h| h.join(".config/sgw/racer")),
    }
}

