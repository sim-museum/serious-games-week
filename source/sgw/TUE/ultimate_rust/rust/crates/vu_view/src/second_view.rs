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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_the_player_closed_is_not_opened_again_unasked() {
        assert!(should_open(true, false));
        assert!(!should_open(true, true), "closed by the player: stays closed while still asked for");
        assert!(!should_open(false, false));
    }

    #[test]
    fn monitors_words() {
        assert_eq!(monitors_label(1, 1), "one: everyone on this one");
        assert_eq!(monitors_label(2, 2), "two: the light team here, the dark team on the other");
        assert_eq!(monitors_label(2, 1), "two: the light team here, the dark team on the other (only one is connected)");
    }

    use vu_sim::match_::Match;

    fn two_pad_match(realism: f64) -> Match {
        let mut m = Match::new(1, 0);
        m.human_team2 = 1;
        m.realism = realism;
        m
    }

    #[test]
    fn wanted_follows_the_setting() {
        let m = two_pad_match(0.0);
        assert!(!wanted(&m, "player", 1, "each", true, None), "one monitor: no second view");
        assert!(wanted(&m, "player", 2, "each", true, None));
        assert!(!wanted(&m, "player", 2, "shared", true, None));
        assert!(!wanted(&m, "head", 2, "each", true, None), "the player camera is what two monitors ask for");
        assert!(!wanted(&m, "player", 2, "each", false, None), "headless: never");
        assert!(wanted(&two_pad_match(1.0), "head", 1, "each", true, None), "100% realism: its own view whatever the monitors");
        let mut solo = two_pad_match(0.0);
        solo.human_team2 = -1;
        assert!(!wanted(&solo, "player", 2, "each", true, None), "one player");
        let mut drill = two_pad_match(0.0);
        drill.practice = "throw".into();
        assert!(!wanted(&drill, "player", 2, "each", true, None), "no practice drill");
    }

    #[test]
    fn label_words() {
        let mut m = two_pad_match(0.0);
        m.offence = 1;
        m.score = vec![3, 5];
        let name = m.names[1].to_uppercase();
        assert_eq!(label_text(&m, 1, None), format!("PAD 2 · {name} · OFFENCE   5 - 3"));
        assert!(label_text(&m, 0, None).contains("DEFENCE   3 - 5"));
        assert_eq!(label_text(&m, 1, Some("dark")), format!("DARK · {name} · OFFENCE   5 - 3"), "item 51: the seat's own name");
    }

    fn po_plan(share: bool) -> iq_sgwplay::seats::Plan {
        use iq_sgwplay::seats::{Plan, Seat};
        let mut a = Seat::with(0, "here", "keyboard", 0);
        a.name = "light".into();
        let mut b = Seat::with(1, "here", "gilrs:0", 1);
        b.name = "dark".into();
        let mut p = Plan::new("ultimate", "local", vec![a, b]);
        p.share_screen = share;
        p
    }

    #[test]
    fn a_two_seat_plan_on_own_monitors_opens_the_second_view_whatever_the_settings() {
        let own = crate::padlayer::plan_windows(Some(&po_plan(false)));
        let shared = crate::padlayer::plan_windows(Some(&po_plan(true)));
        let mut m = two_pad_match(0.0);
        m.human_team2 = -1;
        for (cam, mons, tv) in [("player", 1, "each"), ("head", 1, "shared"), ("end", 2, "shared"), ("player", 2, "each")] {
            assert!(wanted(&m, cam, mons, tv, true, own), "own monitors: a second window ({cam} {mons} {tv})");
            assert!(!wanted(&m, cam, mons, tv, true, shared), "a shared screen: one window ({cam} {mons} {tv})");
            assert!(!wanted(&m, cam, mons, tv, false, own), "headless: never");
        }
        let mut drill = two_pad_match(0.0);
        drill.practice = "throw".into();
        assert!(wanted(&drill, "player", 1, "each", true, own), "a drill too: each player has her own monitor");
        let plan = po_plan(false);
        assert_eq!(view2_team(&m, Some(&plan)), 1);
        assert_eq!(crate::padlayer::plan_seat_team(Some(&plan), 0), Some(0));
        assert_eq!(crate::padlayer::plan_seat_name(Some(&plan), 1).as_deref(), Some("dark"));
        assert_eq!(view2_team(&m, Some(&po_plan(true))), -1, "a shared screen: the second player's team, as before");
        assert_eq!(view2_team(&two_pad_match(0.0), None), 1, "no plan: the second player's team");
    }

    #[test]
    fn two_players_here_get_ordinary_windows_never_full_screen() {
        use iq_sgwplay::windows_here::Tile;
        assert_eq!(two_tiles(Some(&po_plan(false)), true), [Tile { windows: 2, slot: 0, on_monitor: 1 }; 2]);
        assert_eq!(two_tiles(None, true), [Tile { windows: 2, slot: 0, on_monitor: 1 }; 2]);
        assert_eq!(two_tiles(None, false), [Tile::pair(0), Tile::pair(1)]);
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Font>()
            .init_resource::<WantSecond>()
            .init_resource::<SecondView>()
            .add_systems(Update, sync_window);
        app.world_mut().spawn(Monitor { name: Some("HDMI-1".into()), physical_height: 1080, physical_width: 1920, physical_position: IVec2::ZERO, refresh_rate_millihertz: None, scale_factor: 1.0, video_modes: vec![] });
        let main = app.world_mut().spawn((Window { mode: WindowMode::BorderlessFullscreen(MonitorSelection::Current), ..default() }, PrimaryWindow)).id();
        app.world_mut().resource_mut::<WantSecond>().0 = true;
        app.update();
        app.update();
        let pw = app.world().get::<Window>(main).unwrap().clone();
        let second = app.world_mut().query_filtered::<&Window, With<SecondViewWindow>>().single(app.world()).unwrap().clone();
        for (who, w) in [("game window", &pw), ("second view", &second)] {
            assert!(matches!(w.mode, WindowMode::Windowed), "{who}: {:?}", w.mode);
            assert!(w.decorations && w.resizable, "{who}: framed and resizable");
            assert_eq!((w.resolution.physical_width(), w.resolution.physical_height()), (1056, 864), "{who}");
        }
        assert!(matches!((pw.position, second.position), (WindowPosition::At(a), WindowPosition::At(b)) if a == IVec2::new(0, 108) && b == IVec2::new(864, 108)));
    }

    #[test]
    fn window_entity_only_when_asked() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Font>()
            .init_resource::<WantSecond>()
            .init_resource::<SecondView>()
            .add_systems(Update, sync_window);
        app.update();
        assert_eq!(app.world_mut().query::<&Window>().iter(app.world()).count(), 0, "not asked: no window");
        app.world_mut().resource_mut::<WantSecond>().0 = true;
        app.update();
        app.update();
        let n = |app: &mut App| app.world_mut().query::<&Window>().iter(app.world()).count();
        assert_eq!(n(&mut app), 1, "asked: one window");
        let title = app.world_mut().query::<&Window>().iter(app.world()).next().unwrap().title.clone();
        assert_eq!(title, TITLE);
        assert_eq!(app.world_mut().query::<&SecondCam>().iter(app.world()).count(), 1);
        app.world_mut().resource_mut::<WantSecond>().0 = false;
        app.update();
        app.update();
        assert_eq!(n(&mut app), 0, "no longer asked: closed");
        assert_eq!(app.world_mut().query::<&SecondCam>().iter(app.world()).count(), 0);
        assert!(app.world().resource::<SecondView>().ents.is_empty());
    }
}
