// SPDX-License-Identifier: MPL-2.0

use crate::camera::{CameraRig, CAMERAS};
use crate::input::Human;
use crate::sim::Sim;
use crate::{VIEW_H, VIEW_W};
use bevy::camera::{visibility::RenderLayers, ClearColorConfig, Hdr, RenderTarget};
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};
use bevy::sprite::Anchor;
use bevy::text::{FontSize, FontSource};
use bevy::window::{Monitor, MonitorSelection, PrimaryWindow, WindowMode, WindowPosition, WindowRef};

pub const TITLE: &str = "Ultimate: the other side";
const LABEL_SIZE: f32 = 26.0;
const LABEL_AT: Vec2 = Vec2::new(24.0, 16.0);
const OUTLINE: f32 = 3.0;
const LAYER: usize = 1;

#[derive(Component)]
pub struct SecondCam;
#[derive(Component)]
pub struct SecondViewWindow;
#[derive(Component)]
pub struct SecondLabel {
    part: usize,
}

pub fn wanted(m: &vu_sim::match_::Match, camera: &str, monitors: i64, two_view: &str, windowed: bool, plan: Option<usize>) -> bool {
    if let Some(n) = plan {
        return windowed && n >= 2;
    }
    windowed
        && m.two_players()
        && m.practice.is_empty()
        && ((m.realism >= 1.0 && camera == "head") || (two_view == "each" && monitors == 2 && camera == "player"))
}

pub static SCREENS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(1);

pub fn count_screens(monitors: Query<&Monitor>) {
    let n = monitors.iter().count();
    if n > 0 {
        SCREENS.store(n, std::sync::atomic::Ordering::Relaxed);
    }
}

pub fn monitors_label(monitors: i64, screens: usize) -> String {
    if monitors == 2 {
        return format!("two: the light team here, the dark team on the other{}", if screens >= 2 { "" } else { " (only one is connected)" });
    }
    "one: everyone on this one".into()
}

pub fn label_text(m: &vu_sim::match_::Match, t: i64, who: Option<&str>) -> String {
    let ti = t.clamp(0, 1) as usize;
    format!(
        "{} · {} · {}   {} - {}",
        who.map_or("PAD 2".to_string(), |w| w.to_uppercase()),
        m.names[ti].to_uppercase(),
        if m.offence == t { "OFFENCE" } else { "DEFENCE" },
        m.score[ti],
        m.score[1 - ti]
    )
}

#[derive(Resource, Default)]
pub struct WantSecond(pub bool);

pub static OPEN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[derive(Resource, Default)]
pub struct SecondView {
    pub window: Option<Entity>,
    pub ents: Vec<Entity>,
    pub size: Vec2,
    pub left: bool,
}

pub fn should_open(want: bool, left: bool) -> bool {
    want && !left
}

fn decide(sim: NonSend<Sim>, rig: Res<CameraRig>, human: Option<Res<Human>>, primary: Query<(), With<PrimaryWindow>>, mut want: ResMut<WantSecond>) {
    let (monitors, two_view) = match &human {
        Some(h) => (h.s.monitors, h.s.two_view.clone()),
        None => {
            let s = &crate::args::config().settings;
            (s.monitors, s.two_view.clone())
        }
    };
    want.0 = wanted(&sim.m, CAMERAS[rig.mode], monitors, &two_view, !primary.is_empty(), crate::padlayer::plan_windows(crate::padlayer::local_plan()));
}

pub fn view2_team(m: &vu_sim::match_::Match, plan: Option<&iq_sgwplay::seats::Plan>) -> i64 {
    if crate::padlayer::plan_windows(plan) == Some(2) {
        if let Some(t) = crate::padlayer::plan_seat_team(plan, 1) {
            return t;
        }
    }
    m.human_team2
}

fn spawn_rig(commands: &mut Commands, assets: &AssetServer, target: impl Fn() -> RenderTarget) -> Vec<Entity> {
    let mut v = vec![];
    v.push(
        commands
            .spawn((
                Camera3d::default(),
                Projection::Perspective(PerspectiveProjection { fov: 70f32.to_radians(), near: 0.05, far: 1400.0, ..default() }),
                target(),
                Transform::from_xyz(0.0, 30.0, 46.0).looking_at(Vec3::ZERO, Vec3::Y),
                SecondCam,
            ))
            .id(),
    );
    v.push(
        commands
            .spawn((
                Camera2d,
                Hdr,
                Camera { order: 10, clear_color: ClearColorConfig::None, ..default() },
                target(),
                RenderLayers::layer(LAYER),
            ))
            .id(),
    );
    let font = assets.load::<Font>("fonts/NotoSans-SemiBold.ttf");
    for part in 0..5 {
        let c = if part == 4 { Color::WHITE } else { Color::BLACK };
        v.push(
            commands
                .spawn((
                    Text2d::new(""),
                    TextFont { font: FontSource::Handle(font.clone()), font_size: FontSize::Px(LABEL_SIZE), ..default() },
                    TextColor(c),
                    Anchor::TOP_LEFT,
                    Transform::from_xyz(0.0, 0.0, 1.0 + part as f32 * 0.001),
                    RenderLayers::layer(LAYER),
                    SecondLabel { part },
                ))
                .id(),
        );
    }
    v
}

pub fn seat_monitor(seat: usize, monitors: &Query<(Entity, &Monitor)>) -> Option<Entity> {
    let plan = crate::padlayer::local_plan()?;
    if plan.share_screen {
        return None;
    }
    let place = crate::padlayer::seat_places(plan).into_iter().nth(seat)?;
    let list: Vec<(Entity, &Monitor)> = monitors.iter().collect();
    let cands: Vec<crate::padlayer::Candidate> = list.iter().map(|(_, m)| (m.name.clone().unwrap_or_default(), m.physical_position.x, m.physical_position.y)).collect();
    let i = crate::padlayer::pick_monitor(crate::padlayer::lobby_monitors(), place.screen, &cands)?;
    Some(list[i].0)
}

pub fn seat_monitor_index(seat: usize, list: Vec<(Entity, &Monitor)>) -> Option<usize> {
    let plan = crate::padlayer::local_plan()?;
    if plan.share_screen {
        return None;
    }
    let place = crate::padlayer::seat_places(plan).into_iter().nth(seat)?;
    let cands: Vec<crate::padlayer::Candidate> = list.iter().map(|(_, m)| (m.name.clone().unwrap_or_default(), m.physical_position.x, m.physical_position.y)).collect();
    crate::padlayer::pick_monitor(crate::padlayer::lobby_monitors(), place.screen, &cands)
}

pub fn two_tiles(plan: Option<&iq_sgwplay::seats::Plan>, other_monitor: bool) -> [iq_sgwplay::windows_here::Tile; 2] {
    let screens: Vec<i64> = plan.map(|p| p.seats.iter().filter(|s| s.kind == "here").map(|s| s.screen).collect()).unwrap_or_default();
    let (a, b) = match screens[..] {
        [a, b, ..] => (a, b),
        _ => (0, i64::from(other_monitor)),
    };
    let t = iq_sgwplay::windows_here::tiles_for(a, &[(1, b)]);
    [t[0].1, t[1].1]
}

pub fn tile_window(w: &mut Window, tile: iq_sgwplay::windows_here::Tile, m: &Monitor) {
    let (x, y, ww, hh) = tile.rect((m.physical_position.x, m.physical_position.y, m.physical_width, m.physical_height));
    w.mode = WindowMode::Windowed;
    w.resolution.set_physical_resolution(ww, hh);
    w.position = WindowPosition::At(IVec2::new(x, y));
}

fn place_primary(mut done: Local<bool>, monitors: Query<(Entity, &Monitor)>, mut primary: Query<&mut Window, With<PrimaryWindow>>) {
    if *done || monitors.iter().count() == 0 {
        return;
    }
    let Ok(mut w) = primary.single_mut() else { return };
    *done = true;
    let plan = crate::padlayer::local_plan();
    if crate::padlayer::plan_windows(plan) != Some(2) {
        return;
    }
    let first = monitors.iter().next().map(|(e, _)| e);
    if let Some(m) = seat_monitor(0, &monitors).or(first).and_then(|e| monitors.get(e).ok()) {
        tile_window(&mut w, two_tiles(plan, true)[0], m.1);
    }
}

fn sync_window(
    want: Res<WantSecond>,
    mut sv: ResMut<SecondView>,
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut primary: Query<&mut Window, (With<PrimaryWindow>, Without<SecondViewWindow>)>,
    monitors: Query<(Entity, &Monitor)>,
    windows: Query<&Window, Without<PrimaryWindow>>,
) {
    if let Some(w) = sv.window {
        if windows.get(w).is_err() {
            for e in sv.ents.drain(..) {
                commands.entity(e).despawn();
            }
            sv.window = None;
            OPEN.store(false, std::sync::atomic::Ordering::Relaxed);
            sv.left = true;
        }
    }
    if !want.0 {
        sv.left = false;
    }
    match (should_open(want.0, sv.left), sv.window) {
        (true, None) => {
            let (size, here) = primary.iter().next().map(|w| (Vec2::new(w.width(), w.height()), 0usize)).unwrap_or((Vec2::new(VIEW_W as f32, VIEW_H as f32), 0));
            let n = monitors.iter().count();
            let mut win = Window { title: TITLE.into(), resolution: (size.x as u32, size.y as u32).into(), name: Some(iq_common::about::APP_ID.into()), ..default() };
            let list: Vec<(Entity, &Monitor)> = monitors.iter().collect();
            let plan = crate::padlayer::local_plan();
            let tiles = two_tiles(plan, n > 1);
            let own = seat_monitor(1, &monitors).and_then(|e| list.iter().position(|(x, _)| *x == e)).or((n > 1).then_some((here + 1) % n.max(1))).or((n > 0).then_some(0));
            if let Some(i) = own {
                tile_window(&mut win, tiles[1], list[i].1);
            }
            let first = seat_monitor(0, &monitors).and_then(|e| list.iter().position(|(x, _)| *x == e)).unwrap_or(here);
            if let (Ok(mut pw), Some((_, m))) = (primary.single_mut(), list.get(first)) {
                if !matches!(pw.mode, WindowMode::Windowed) || crate::padlayer::plan_windows(plan) != Some(2) {
                    tile_window(&mut pw, tiles[0], m);
                }
            }
            let w = commands.spawn((win, SecondViewWindow)).id();
            let mut ents = spawn_rig(&mut commands, &assets, || RenderTarget::Window(WindowRef::Entity(w)));
            ents.push(w);
            sv.window = Some(w);
            OPEN.store(true, std::sync::atomic::Ordering::Relaxed);
            sv.ents = ents;
            sv.size = size;
        }
        (false, Some(_)) if !want.0 => {
            for e in sv.ents.drain(..) {
                commands.entity(e).despawn();
            }
            sv.window = None;
            OPEN.store(false, std::sync::atomic::Ordering::Relaxed);
        }
        _ => {}
    }
}

fn second_pose(
    mut sim: NonSendMut<Sim>,
    mut rig: ResMut<CameraRig>,
    time: Res<Time>,
    sv: Res<SecondView>,
    windows: Query<&Window>,
    forced: Option<Res<ForcedShot>>,
    mut cam: Query<(&mut Transform, &mut Projection), (With<SecondCam>, Without<SecondLabel>)>,
    mut labels: Query<(&SecondLabel, &mut Transform, &mut Text2d, &mut TextColor), Without<SecondCam>>,
    names: Option<Res<crate::labels::WindowLabels>>,
) {
    let Ok((mut ct, mut proj)) = cam.single_mut() else { return };
    let plan = crate::padlayer::local_plan();
    let t = if forced.is_some() { 1 } else { view2_team(&sim.m, plan) };
    let dt = if sim.ticks < 2 || forced.is_some() { 0.0 } else { time.delta_secs() };
    if let Some(pose) = rig.pad2_pose(&mut sim.m, t, dt) {
        *ct = pose.transform();
        if let Projection::Perspective(p) = &mut *proj {
            p.fov = pose.fov.to_radians();
        }
    }
    let size = match sv.window.and_then(|w| windows.get(w).ok()) {
        Some(w) => Vec2::new(w.width(), w.height()),
        None => Vec2::new(VIEW_W as f32, VIEW_H as f32),
    };
    let tag = names.as_deref().and_then(|n| n.second.first().cloned());
    let who = match &tag {
        Some(t) => Some(t.name.clone()),
        None if crate::padlayer::plan_windows(plan) == Some(2) => crate::padlayer::plan_seat_name(plan, 1),
        None => None,
    };
    let fill = tag.as_ref().and_then(|t| t.color()).unwrap_or(Color::WHITE);
    let mut text = label_text(&sim.m, t, who.as_deref());
    if let Some((what, next)) = sim.m.stop_shown() {
        text = format!("{text}\n{what}\n{next}");
    }
    for (l, mut tr, mut tx, mut tc) in labels.iter_mut() {
        if tx.0 != text {
            tx.0 = text.clone();
        }
        if l.part == 4 && tc.0 != fill {
            tc.0 = fill;
        }
        let off = if l.part == 4 { Vec2::ZERO } else { [Vec2::new(-1.0, -1.0), Vec2::new(1.0, -1.0), Vec2::new(-1.0, 1.0), Vec2::new(1.0, 1.0)][l.part] * OUTLINE };
        tr.translation.x = -size.x * 0.5 + LABEL_AT.x + off.x;
        tr.translation.y = size.y * 0.5 - LABEL_AT.y - off.y;
    }
}

#[derive(Resource)]
pub struct ForcedShot {
    path: String,
    image: Handle<Image>,
}

fn forced_setup(mut commands: Commands, mut images: ResMut<Assets<Image>>, assets: Res<AssetServer>, mut sv: ResMut<SecondView>) {
    let Ok(path) = std::env::var("VU_SHOT_VIEW2") else { return };
    let h = images.add(Image::new_target_texture(VIEW_W, VIEW_H, TextureFormat::Rgba8Unorm, Some(TextureFormat::Rgba8UnormSrgb)));
    let hh = h.clone();
    sv.ents = spawn_rig(&mut commands, &assets, move || RenderTarget::Image(hh.clone().into()));
    sv.size = Vec2::new(VIEW_W as f32, VIEW_H as f32);
    commands.insert_resource(ForcedShot { path, image: h });
}

fn forced_save(mut commands: Commands, f: Option<Res<ForcedShot>>, req: Option<Res<crate::shot::ShotRequest>>) {
    let (Some(f), Some(req)) = (f, req) else { return };
    if req.frames() == 90 {
        commands.spawn(Screenshot::image(f.image.clone())).observe(save_to_disk(f.path.clone()));
    }
}

pub struct SecondViewPlugin;

impl Plugin for SecondViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WantSecond>()
            .init_resource::<SecondView>()
            .add_systems(Startup, forced_setup)
            .add_systems(PreUpdate, count_screens)
            .add_systems(Update, place_primary)
            .add_systems(Update, (decide, sync_window, second_pose.after(crate::camera::drive_camera), forced_save).chain());
    }
}

