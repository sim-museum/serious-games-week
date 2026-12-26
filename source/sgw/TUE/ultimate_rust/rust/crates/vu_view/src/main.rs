// SPDX-License-Identifier: MPL-2.0
#![cfg_attr(windows, windows_subsystem = "windows")]

mod adjust;
mod aids;
mod args;
mod athlete;
mod bindings;
mod composure;
mod foot_lock;
mod grip;
mod hand_reach;
mod head_look;
mod mark_stance;
mod headset;
mod skel;
mod bodies;
mod camera;
mod canvas;
mod card;
mod close;
mod control_ring;
mod command_set;
mod command_sheet;
mod fp_arms;
mod field_marks;
mod play_hud;
mod cues;
mod defender_view;
mod geom;
mod gallery;
mod input;
mod netplay;
mod label3d;
mod labels;
mod noise;
mod pad;
mod pick;
mod practice_card;
mod props;
mod ribbon;
mod park;
mod script;
mod settings;
mod sdl_pads;
mod second_view;
mod stadium;
mod tracker;
mod headsrc;
mod world;
mod shot;
mod scene_switch;
mod sim;
mod padlayer;
mod pano;
mod ui;
mod turns;
mod who;
mod variety;
#[cfg(test)]
mod variety_tests;
#[cfg(test)]
mod e2e_pads;
#[cfg(test)]
mod hints_kind_tests;
#[cfg(test)]
mod kbwin_tests;
#[cfg(test)]
mod keypad_tests;
#[cfg(test)]
mod tuemp_tests;
#[cfg(test)]
mod tuekeys_tests;

use bevy::prelude::*;
use bevy::asset::{AssetMetaCheck, AssetPlugin};
use bevy::window::ExitCondition;

pub const VIEW_W: u32 = 1600;
pub const VIEW_H: u32 = 900;

fn main() {
    iq_common::platform::init();
    vu_sim::fixes::enable_from_env();
    let shot = shot::ShotRequest::from_env();
    let gallery = gallery::GalleryRequest::from_env();
    let net = netplay::NetConfig::from_env();
    if let Ok(n) = std::env::var("VU_INPUT_RUN") {
        let (frames, seed) = (n.parse().unwrap_or(1200), env_i64("VU_SEED", 1));
        match &net {
            Some(c) if c.role == netplay::NetRole::Host => netplay::run_headless_host(c, frames, seed),
            Some(c) => netplay::run_headless_join(c, frames, seed),
            None => input::run_headless(frames, seed),
        }
        return;
    }
    let net_app = std::env::var("VU_NET_APP").ok().and_then(|v| v.parse::<f64>().ok());
    if net_app.is_none() {
        let mut a: Vec<String> = std::env::args().skip(1).collect();
        iq_common::logs::take_verbose_flag(&mut a);
        iq_common::logs::start("ultimate");
    }
    let cfg = args::init(shot.is_some() || gallery.is_some());
    let mut app = App::new();
    let window = if shot.is_some() || gallery.is_some() || net_app.is_some() {
        WindowPlugin { primary_window: None, exit_condition: ExitCondition::DontExit, ..default() }
    } else {
        WindowPlugin {
            primary_window: Some(Window {
                title: "Ultimate".into(),
                mode: if (cfg.args.fullscreen || cfg.settings.fullscreen) && padlayer::plan_windows(padlayer::local_plan()) != Some(2) {
                    bevy::window::WindowMode::BorderlessFullscreen(bevy::window::MonitorSelection::Current)
                } else {
                    bevy::window::WindowMode::Windowed
                },
                resolution: (VIEW_W, VIEW_H).into(),
                name: Some(iq_common::about::APP_ID.into()),
                ..default()
            }),
            ..default()
        }
    };
    let assets = AssetPlugin {
        file_path: athlete::assets_dir().to_string_lossy().into_owned(),
        meta_check: AssetMetaCheck::Never,
        ..default()
    };
    let plugins = DefaultPlugins.set(window).set(assets);
    let plugins = if std::env::var_os("VU_NO_PADS").is_some() { plugins.disable::<bevy::gilrs::GilrsPlugin>() } else { plugins };
    let sdl = std::env::var_os("VU_NO_PADS").is_none() && sdl_pads::wanted();
    let plugins = if sdl { plugins.disable::<bevy::gilrs::GilrsPlugin>() } else { plugins };
    app.add_plugins(plugins)
        .insert_resource(Time::<Fixed>::from_hz(120.0))
        .add_plugins((sim::SimPlugin { seed: cfg.args.seed.unwrap_or_else(|| env_i64("VU_SEED", 1)) }, world::WorldPlugin, stadium::StadiumPlugin, park::ParkPlugin, bodies::BodiesPlugin, camera::CameraPlugin));
    if let Some(g) = gallery {
        app.insert_resource(g).add_plugins(gallery::GalleryPlugin);
        app.run();
        return;
    }
    if sdl {
        app.add_plugins(sdl_pads::SdlPadsPlugin);
    }
    app.add_plugins((bodies::SimBodiesPlugin, input::InputPlugin, canvas::CanvasPlugin, play_hud::PlayHudPlugin, card::CardPlugin, ribbon::RibbonPlugin, who::WhoPlugin, ui::UiPlugin, scene_switch::SceneSwitchPlugin, tracker::TrackerPlugin, second_view::SecondViewPlugin, field_marks::FieldMarksPlugin, close::ClosePlugin, pick::PickPlugin, props::PropsPlugin));
    app.add_plugins((headset::HeadsetPlugin, pano::PanoPlugin, command_set::CommandSetPlugin, fp_arms::FpArmsPlugin, labels::LabelsPlugin, defender_view::DefenderViewPlugin));
    if std::env::var("VU_FPS").is_ok() {
        app.add_plugins((bevy::diagnostic::FrameTimeDiagnosticsPlugin::default(), bevy::diagnostic::LogDiagnosticsPlugin::default()));
    }
    if shot.is_none() {
        app.add_plugins(netplay::NetPlugin { cfg: net, seed: cfg.args.seed.unwrap_or_else(|| env_i64("VU_SEED", 1)) });
        if let Some(p) = shot::NetShotPlugin::from_env() {
            app.add_plugins(p);
        }
    }
    match shot {
        Some(req) => {
            app.insert_resource(req).add_plugins(shot::ShotPlugin);
        }
        None => {
            if let Some(secs) = net_app {
                app.add_systems(Update, move |time: Res<Time<Real>>, mut exit: MessageWriter<AppExit>| {
                    if time.elapsed_secs_f64() > secs {
                        exit.write(AppExit::Success);
                    }
                });
            } else {
                app.add_systems(Startup, spawn_window_camera).add_systems(Update, (toggle_fullscreen, apply_window_req));
                if std::env::var("SGW_SMOKE").map_or(false, |v| !v.is_empty() && v != "0") {
                    app.add_systems(Update, |time: Res<Time<Real>>, mut frames: Local<u32>, mut exit: MessageWriter<AppExit>| {
                        *frames += 1;
                        if time.elapsed_secs_f64() > 2.0 && *frames > 10 {
                            eprintln!("vancouver-ultimate: smoke ok ({} frames)", *frames);
                            exit.write(AppExit::Success);
                        }
                    });
                }
            }
        }
    }
    app.run();
    iq_common::logs::finish();
}

fn toggle_fullscreen(keys: Res<ButtonInput<KeyCode>>, mut windows: Query<&mut Window, With<bevy::window::PrimaryWindow>>) {
    if keys.just_pressed(KeyCode::F11) {
        if let Ok(mut w) = windows.single_mut() {
            w.mode = match w.mode {
                bevy::window::WindowMode::Windowed => bevy::window::WindowMode::BorderlessFullscreen(bevy::window::MonitorSelection::Current),
                _ => bevy::window::WindowMode::Windowed,
            };
        }
    }
}

fn apply_window_req(mut ui: NonSendMut<ui::Ui>, mut windows: Query<&mut Window, With<bevy::window::PrimaryWindow>>) {
    let Some((full, size)) = ui.window_req.take() else { return };
    if let Ok(mut w) = windows.single_mut() {
        if full {
            w.mode = bevy::window::WindowMode::BorderlessFullscreen(bevy::window::MonitorSelection::Current);
        } else {
            w.mode = bevy::window::WindowMode::Windowed;
            if let Some((x, y)) = size {
                w.resolution.set(x as f32, y as f32);
            }
        }
    }
}

pub fn env_i64(k: &str, d: i64) -> i64 {
    std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d)
}

#[derive(Component)]
pub struct MainCam;

fn spawn_window_camera(mut commands: Commands) {
    commands.spawn(main_camera_bundle(None));
    commands.spawn(canvas::overlay_camera(None));
}

pub fn main_camera_bundle(target: Option<bevy::camera::RenderTarget>) -> impl Bundle {
    (
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection { fov: 42f32.to_radians(), ..default() }),
        target.unwrap_or_default(),
        Transform::from_xyz(0.0, 30.0, 46.0).looking_at(Vec3::ZERO, Vec3::Y),
        MainCam,
    )
}
