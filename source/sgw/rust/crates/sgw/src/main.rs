// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![cfg_attr(windows, windows_subsystem = "windows")]
use sgw::{bridge, client, doctor};

const HELP: &str = "\
Serious Games Week

usage: sgw [--verbose|-v] [WHAT] [ARGS...]

  (nothing), menu   the week menu
  poker chess go    Monday, Wednesday, Thursday
  ultimate bridge   Tuesday, Friday
  racing            Saturday (Sim Racing)
  flight, bob       Sunday (Combat Flight Sim 1940)
  doctor            check this computer for the games (sound, pads, graphics) and print the report
  pads, ff-test     list the game controllers; test a wheel's force feedback (ff-test --play; --soak 120);
                    the flight sim's stick forces: ff-test --flight [--play]
  cameras           list the cameras
  data              the game data: status, locate (find or unpack it), verify [DIR] (every file's checksum)
  netcheck ADDR [PORT]  why a join fails: checks the way to a host game a step at a time (changes nothing)
  headtracker       start, stop or check head tracking
  today, list, url, announce   the matchmaker (who plays today; the server address)

Linux, the AppImage (DESKTOP-1218): its first run adds Serious Games Week to the desktop's applications menu (the
app grid, the search, the dock's favourites) for this user: ~/.local/share/applications/seriousgamesweek.desktop and
the icon in ~/.local/share/icons/hicolor. Each run keeps it pointing at the AppImage run last. Global settings has
the switch (Add Serious Games Week to the applications menu).
  --install-launcher   add it now (also after it was turned off)
  --remove-launcher    remove the entry and the icons the AppImage made; it is not added again until turned on

Messages: the games write their messages to log files, not to the terminal. Each program keeps
<name>.log in the log folder, and <name>.log.1 for the text before it: when <name>.log reaches 4 MB
(SGW_LOG_MAX_MB) it becomes <name>.log.1 and a new one starts, so a program keeps at most twice that however
long it runs; the folder is kept under 100 MB (SGW_LOG_DIR_MAX_MB), the oldest files going first. Each file
starts with the program, the release, the system and the start time. The log folder: $SGW_LOG_DIR, else
$SGW_HOME/logs, else ~/.local/share/sgw/logs (Windows: %LOCALAPPDATA%\\sgw\\logs; the AppImage: beside
the build's saves, ~/SeriousGamesWeek/<release>/logs). After a crash the terminal shows one line:
Something went wrong ...; details in <log file>.

  --verbose, -v      the messages go to the terminal, as before (also SGW_LOG=verbose)
  SGW_LOG=debug      the same, with more detail from the libraries (RUST_LOG=debug unless RUST_LOG is set)
  SGW_LOG=quiet      the default: messages to the log files
  RUST_LOG=...       set by you: honoured, and the messages go to the terminal

doctor, pads, ff-test, cameras, netcheck, headtracker and the matchmaker commands print their results as before.
";

fn main() {
    iq_common::platform::init();
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    iq_common::logs::take_verbose_flag(&mut args);
    if matches!(args.first().map(String::as_str), Some("--help" | "-h" | "help")) {
        print!("{HELP}");
        std::process::exit(0);
    }
    match args.first().map(String::as_str) {
        Some("--install-launcher") => std::process::exit(sgw::desktop::cli(true)),
        Some("--remove-launcher") => std::process::exit(sgw::desktop::cli(false)),
        _ => {}
    }
    let log_name = match args.first().map(String::as_str) {
        None | Some("menu") => Some("week"),
        Some(g @ ("chess" | "poker" | "go")) => Some(g),
        Some("flight" | "bob") => Some("flight"),
        _ => None,
    };
    if let Some(name) = log_name {
        iq_common::logs::start(name);
    }
    if matches!(args.first().map(String::as_str), None | Some("menu" | "chess" | "poker" | "go" | "bridge" | "ultimate" | "racing" | "flight" | "bob")) {
        if let Some(code) = sgw::datapack::require_windows() {
            iq_common::logs::exit(code);
        }
        let _ = sgw::desktop::auto();
    }
    let code = match args.first().map(String::as_str) {
        Some("chess") => kramnik_ui::run(),
        Some("poker") => poker_ui::run(),
        Some("go") => go_ui::run(),
        Some("bridge") => bridge::run(&args[1..]),
        Some(w @ ("ultimate" | "racing")) => sgw::spawn::run(w, &args[1..]),
        Some("flight") => sgw::spawn::run_flight(&args[1..]),
        Some("bob") => sgw::spawn::run_bob(&args[1..]),
        Some("bob-screens") => bob_screens::run(&args[1..]),
        Some("doctor") => doctor::run(),
        Some("data") => sgw::datapack::cli(&args[1..]),
        Some("pads") => doctor::pads_cmd(&args[1..]),
        Some("ff-test") => doctor::ff_test_cmd(&args[1..]),
        Some("cameras") => sgw::cameras::run(),
        Some("netcheck") => sgw::netcheck::run(&args[1..]),
        Some("headtracker") => iq_sgwplay::headtracker::run(&args[1..]),
        Some("url") if args.len() == 1 => client::url_cmd(),
        Some("url") if args.len() == 2 => client::url_set_cmd(&args[1]),
        Some("announce") => client::announce_cmd(&args[1..]),
        Some("today") => client::today_cmd(),
        Some("list") => client::list_cmd(&args[1..]),
        Some("menu") | None => sgw::run_menu(),
        Some(other) => {
            eprintln!("usage: sgw [--verbose] [menu|chess|poker|go|bridge|ultimate|racing|flight|bob|bob-screens|doctor|data|pads|ff-test|cameras|netcheck|headtracker|today|list|url|announce] (got {other}; sgw --help)");
            2
        }
    };
    iq_common::logs::exit(code);
}
