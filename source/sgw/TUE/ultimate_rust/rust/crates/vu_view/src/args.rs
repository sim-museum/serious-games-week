// SPDX-License-Identifier: MPL-2.0

use crate::script::Script;
use crate::settings::{self, Settings};
use std::sync::OnceLock;

#[derive(Clone, Debug, Default)]
pub struct Args {
    pub autoplay: bool,
    pub pickup: bool,
    pub players: i64,
    pub cam: String,
    pub keyboard: bool,
    pub pause_throw: bool,
    pub huddle: bool,
    pub fullscreen: bool,
    pub pull: bool,
    pub seed: Option<i64>,
    pub practice: String,
    pub score: Option<(i64, i64)>,
}

impl Args {
    pub fn parse<I: IntoIterator<Item = String>>(it: I) -> Args {
        let mut a = Args::default();
        for s in it {
            if s == "--autoplay" {
                a.autoplay = true;
            } else if s == "--pickup" {
                a.pickup = true;
            } else if s == "--fullscreen" || s == "--handheld" {
                a.fullscreen = true;
            } else if s == "--keyboard" {
                a.keyboard = true;
            } else if s == "--pause-throw" {
                a.pause_throw = true;
            } else if s == "--pull" {
                a.pull = true;
            } else if s == "--huddle" {
                a.huddle = true;
            } else if let Some(v) = s.strip_prefix("--players=") {
                a.players = v.parse::<i64>().unwrap_or(1).clamp(1, 2);
            } else if let Some(v) = s.strip_prefix("--cam=") {
                a.cam = v.to_string();
            } else if let Some(v) = s.strip_prefix("--seed=") {
                a.seed = v.parse().ok();
            } else if let Some(v) = s.strip_prefix("--practice=") {
                a.practice = v.to_string();
            } else if let Some(v) = s.strip_prefix("--score=") {
                let mut p = v.split(',').map(|x| x.parse::<i64>().unwrap_or(0));
                let x = p.next().unwrap_or(0);
                a.score = Some((x, p.next().unwrap_or(x)));
            }
        }
        a
    }
}

pub struct Config {
    pub args: Args,
    pub settings: Settings,
    pub settings_source: &'static str,
    pub settings_path: std::path::PathBuf,
    pub script: Option<Script>,
    pub shot: bool,
}

static CONFIG: OnceLock<Config> = OnceLock::new();

pub fn init(shot: bool) -> &'static Config {
    CONFIG.get_or_init(|| {
        let args = Args::parse(std::env::args().skip(1));
        let own = settings::own_path();
        let (settings, source) = settings::load(&own, &settings::godot_path());
        let script = std::env::var("VU_INPUT_SCRIPT").ok().and_then(|p| match Script::load(std::path::Path::new(&p)) {
            Ok(s) => Some(s),
            Err(e) => {
                eprintln!("vu_view: VU_INPUT_SCRIPT {p}: {e}");
                std::process::exit(2);
            }
        });
        eprintln!("vu_view: settings {} ({source})", own.display());
        Config { args, settings, settings_source: source, settings_path: own, script, shot }
    })
}

pub fn config() -> &'static Config {
    CONFIG.get().expect("args::init was not called")
}

impl Config {
    pub fn human_side(&self) -> i64 {
        if self.args.autoplay || (self.shot && self.script.is_none()) { -1 } else { 0 }
    }
    pub fn own(&self) -> bool {
        self.script.is_none()
    }
}
