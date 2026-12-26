// SPDX-License-Identifier: MPL-2.0

use crate::camera::CameraRig;
use crate::input::Human;
use crate::sim::Sim;
use bevy::camera::{visibility::RenderLayers, ClearColorConfig, Hdr, RenderTarget};
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};
use bevy::sprite::Anchor;
use bevy::text::{FontSize, FontSource};
use bevy::window::{PrimaryWindow, WindowRef};
use vu_sim::match_::{Match, Phase};
use vu_sim::var::PId;

pub const TITLE: &str = "Ultimate: your defender";
pub const VIEW: UVec2 = UVec2::new(960, 540);
pub const DIST: f32 = 4.8;
pub const RISE: f32 = 0.25;
pub const VFOV_DEG: f32 = 50.0;
const MARGIN: f32 = 0.3;
const AWAY: f32 = 0.96;
const NEAR: f32 = 0.6;
const EASE: f32 = 2.5;
const LABEL_SIZE: f32 = 24.0;
const LABEL_AT: Vec2 = Vec2::new(20.0, 14.0);
const OUTLINE: f32 = 3.0;
const LAYER: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Toggle {
    Open,
    Close,
    Refuse,
    Ignore,
}

pub fn toggle(open: bool, other_window: bool, windowed: bool) -> Toggle {
    if open {
        Toggle::Close
    } else if !windowed {
        Toggle::Ignore
    } else if other_window {
        Toggle::Refuse
    } else {
        Toggle::Open
    }
}

pub const REFUSED: &str = "Your defender's window: not with the second player's window open (one extra window at most)";
pub const CLOSED_FOR_OTHER: &str = "Your defender's window closed: the second player's window opened";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Target {
    pub subject: PId,
    pub own: PId,
    pub defending: bool,
    pub marked: bool,
}

pub fn own_player(m: &mut Match) -> Option<PId> {
    if m.human_team < 0 {
        return None;
    }
    let t = m.human_team;
    CameraRig::head_player(m, t).filter(|&p| p < m.pl.len() && !m.pl[p].benched)
}

fn flat_dist(m: &Match, a: PId, b: PId) -> f32 {
    let (p, q) = (m.pl[a].pos, m.pl[b].pos);
    ((p.x - q.x) * (p.x - q.x) + (p.z - q.z) * (p.z - q.z)).sqrt()
}

pub fn choose(m: &Match, own: PId) -> Option<Target> {
    let t = m.pl.get(own)?.team;
    let opp: Vec<PId> = (0..m.pl.len()).filter(|&q| m.pl[q].team != t && m.pl[q].team >= 0 && !m.pl[q].benched).collect();
    let defending = m.offence != t;
    let hit = |subject: PId, marked: bool| Some(Target { subject, own, defending, marked });
    if defending {
        if let Some(q) = m.pl[own].mark.filter(|q| opp.contains(q)) {
            return hit(q, true);
        }
    } else {
        if let Some(&q) = opp.iter().find(|&&q| m.dm.get(q).map_or(false, |d| d.watch == Some(own))) {
            return hit(q, true);
        }
        if let Some(&q) = opp.iter().find(|&&q| m.pl[q].mark == Some(own) && m.pl[q].role != "mark") {
            return hit(q, true);
        }
        if let Some(&q) = opp.iter().find(|&&q| m.pl[q].mark == Some(own)) {
            return hit(q, true);
        }
    }
    let q = opp.into_iter().min_by(|&a, &b| flat_dist(m, own, a).total_cmp(&flat_dist(m, own, b)))?;
    hit(q, false)
}

fn flat(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z).normalize_or_zero()
}

pub fn watching(head: Vec3, look: Vec3, ball: Option<(Vec3, &str)>, you: Option<Vec3>) -> String {
    let l = flat(look);
    if l == Vec3::ZERO {
        return "-".into();
    }
    let ang = |p: Vec3| {
        let d = flat(p - head);
        if d == Vec3::ZERO { std::f32::consts::PI } else { l.dot(d).clamp(-1.0, 1.0).acos() }
    };
    let b = ball.map(|(p, w)| (ang(p), w)).filter(|(a, _)| *a < NEAR);
    let y = you.map(ang).filter(|a| *a < NEAR);
    match (b, y) {
        (Some((a, w)), Some(c)) if (a - c).abs() < 0.15 => format!("{w} and you"),
        (Some((a, w)), Some(c)) => if a < c { w.to_string() } else { "you".into() },
        (Some((_, w)), None) => w.to_string(),
        (None, Some(_)) => "you".into(),
        (None, None) => "elsewhere".into(),
    }
}

pub fn side_for(head: Vec3, look: Vec3, ball: Option<Vec3>, you: Option<Vec3>) -> Vec3 {
    let dy = you.map(|p| flat(p - head)).filter(|d| *d != Vec3::ZERO);
    let db = ball.map(|p| flat(p - head)).filter(|d| *d != Vec3::ZERO);
    let s = match (dy, db) {
        (Some(a), Some(b)) => a + b,
        (Some(a), None) | (None, Some(a)) => a,
        (None, None) => flat(look),
    };
    let base = dy.or(db).unwrap_or(Vec3::Z);
    let perp = Vec3::new(-base.z, 0.0, base.x);
    let mut side = if s.length() >= 0.3 { s.normalize() } else if perp.dot(flat(look)) >= 0.0 { perp } else { -perp };
    if let Some(a) = dy {
        if side.dot(a) > AWAY.cos() {
            let toward = db.filter(|b| b.dot(a) < 0.999).unwrap_or(flat(look));
            let cross = a.x * toward.z - a.z * toward.x;
            let sgn = if cross >= 0.0 { 1.0 } else { -1.0 };
            side = Quat::from_rotation_y(-sgn * AWAY) * a;
        }
    }
    side
}

pub fn frame(head: Vec3, side: Vec3, you: Option<Vec3>, aspect: f32) -> (Vec3, Vec3) {
    let eye = head + flat(side) * DIST + Vec3::Y * RISE;
    let to_head = flat(head - eye);
    let hfov = 2.0 * ((VFOV_DEG.to_radians() * 0.5).tan() * aspect).atan();
    let mut aim = to_head;
    if let Some(y) = you {
        let to_you = flat(y - eye);
        if to_you != Vec3::ZERO && to_head.dot(to_you) > (hfov - 2.0 * MARGIN).cos() {
            aim = (to_head + to_you).normalize_or(to_head);
        }
    }
    let reach = Vec2::new(head.x - eye.x, head.z - eye.z).length();
    let at = Vec3::new(eye.x + aim.x * reach, head.y - 0.3, eye.z + aim.z * reach);
    (eye, at)
}

pub fn label_text(m: &Match, tg: Option<Target>, seeing: &str) -> String {
    let Some(tg) = tg else {
        return "YOUR DEFENDER: no player of yours on the field\nF4: close this window".into();
    };
    let who = match (tg.defending, tg.marked) {
        (false, true) => "YOUR DEFENDER",
        (false, false) => "NEAREST OPPONENT",
        (true, true) => "THE PLAYER YOU GUARD",
        (true, false) => "NEAREST OPPONENT",
    };
    format!("{who} #{} · watching: {seeing}\nF4: close this window", m.pl[tg.subject].number)
}

#[derive(Component)]
pub struct DefCam;
#[derive(Component)]
pub struct DefViewWindow;
#[derive(Component)]
pub struct DefLabel {
    part: usize,
}

#[derive(Resource, Default)]
pub struct DefView {
    pub want: bool,
    pub window: Option<Entity>,
    pub ents: Vec<Entity>,
    pub seen: u32,
    subject: Option<PId>,
    side: Vec3,
    note: Option<&'static str>,
}

fn spawn_rig(commands: &mut Commands, assets: &AssetServer, target: impl Fn() -> RenderTarget) -> Vec<Entity> {
    let mut v = vec![];
    v.push(
        commands
            .spawn((
                Camera3d::default(),
                Projection::Perspective(PerspectiveProjection { fov: VFOV_DEG.to_radians(), near: 0.05, far: 1400.0, ..default() }),
                target(),
                Transform::from_xyz(0.0, 30.0, 46.0).looking_at(Vec3::ZERO, Vec3::Y),
                DefCam,
            ))
            .id(),
    );
    v.push(commands.spawn((Camera2d, Hdr, Camera { order: 10, clear_color: ClearColorConfig::None, ..default() }, target(), RenderLayers::layer(LAYER))).id());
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
                    DefLabel { part },
                ))
                .id(),
        );
    }
    v
}

fn other_open(sv: &crate::second_view::SecondView, pano: Option<&crate::pano::PanoRig>) -> bool {
    sv.window.is_some() || pano.is_some_and(|p| p.window.is_some())
}

fn handle_toggle(h: Res<Human>, mut dv: ResMut<DefView>, sv: Res<crate::second_view::SecondView>, pano: Option<Res<crate::pano::PanoRig>>, primary: Query<(), With<PrimaryWindow>>) {
    while dv.seen != h.out.defender_view {
        dv.seen = dv.seen.wrapping_add(1);
        match toggle(dv.want, other_open(&sv, pano.as_deref()), !primary.is_empty()) {
            Toggle::Open => dv.want = true,
            Toggle::Close => dv.want = false,
            Toggle::Refuse => dv.note = Some(REFUSED),
            Toggle::Ignore => {}
        }
    }
}

fn sync_window(mut dv: ResMut<DefView>, mut commands: Commands, assets: Res<AssetServer>, sv: Res<crate::second_view::SecondView>, pano: Option<Res<crate::pano::PanoRig>>, primary: Query<(), With<PrimaryWindow>>, windows: Query<(), With<Window>>) {
    if let Some(w) = dv.window {
        if windows.get(w).is_err() {
            dv.want = false;
        }
    }
    if dv.want && other_open(&sv, pano.as_deref()) {
        dv.want = false;
        dv.note = Some(CLOSED_FOR_OTHER);
    }
    if dv.want && primary.is_empty() {
        dv.want = false;
    }
    match (dv.want, dv.window) {
        (true, None) => {
            let w = commands.spawn((Window { title: TITLE.into(), resolution: (VIEW.x, VIEW.y).into(), name: Some(iq_common::about::APP_ID.into()), ..default() }, DefViewWindow)).id();
            let mut ents = spawn_rig(&mut commands, &assets, || RenderTarget::Window(WindowRef::Entity(w)));
            ents.push(w);
            dv.window = Some(w);
            dv.ents = ents;
            dv.subject = None;
        }
        (false, Some(w)) => {
            for e in dv.ents.drain(..) {
                if e == w && windows.get(w).is_err() {
                    continue;
                }
                commands.entity(e).despawn();
            }
            dv.window = None;
        }
        _ => {}
    }
}

fn say_notes(mut dv: ResMut<DefView>, ui: Option<NonSendMut<crate::ui::Ui>>) {
    if let Some(n) = dv.note.take() {
        if let Some(mut ui) = ui {
            ui.say(n);
        }
    }
}

fn look_of(sim: &Sim, p: PId, head: Vec3) -> Vec3 {
    match sim.bodies.get(p) {
        Some(b) if b.adj.looking => flat(b.adj.look_target - head),
        Some(b) => Vec3::new(b.yaw.sin(), 0.0, b.yaw.cos()),
        None => {
            let g = sim.m.pl[p].gaze;
            flat(Vec3::new(g.x as f32, 0.0, g.z as f32))
        }
    }
}

fn pose(
    mut sim: NonSendMut<Sim>,
    time: Res<Time>,
    mut dv: ResMut<DefView>,
    windows: Query<&Window>,
    forced: Option<Res<ForcedShot>>,
    mut cam: Query<&mut Transform, (With<DefCam>, Without<DefLabel>)>,
    mut labels: Query<(&DefLabel, &mut Transform, &mut Text2d), Without<DefCam>>,
) {
    let Ok(mut ct) = cam.single_mut() else { return };
    let size = match dv.window.and_then(|w| windows.get(w).ok()) {
        Some(w) => Vec2::new(w.width(), w.height()),
        None => VIEW.as_vec2(),
    };
    let own = own_player(&mut sim.m);
    let tg = own.and_then(|o| choose(&sim.m, o));
    let mut seeing = String::new();
    if let Some(tg) = tg {
        let m = &sim.m;
        let head = CameraRig::eye(m, tg.subject);
        let you = (tg.own != tg.subject).then(|| CameraRig::eye(m, tg.own));
        let ball: Option<(Vec3, &str)> = match m.holder {
            Some(h) if h != tg.subject => Some((CameraRig::eye(m, h), "the thrower")),
            Some(_) => None,
            None if matches!(m.phase, Phase::FLIGHT | Phase::PULL) => Some((Vec3::new(m.disc.pos.x as f32, m.disc.pos.y as f32, m.disc.pos.z as f32), "the disc")),
            None => None,
        };
        let look = look_of(&sim, tg.subject, head);
        seeing = watching(head, look, ball, you);
        let want = side_for(head, look, ball.map(|b| b.0), you);
        let snap = forced.is_some() || dv.subject != Some(tg.subject) || dv.side == Vec3::ZERO;
        dv.side = if snap { want } else { flat(dv.side.lerp(want, 1.0 - (-EASE * time.delta_secs()).exp())).normalize_or(want) };
        dv.subject = Some(tg.subject);
        let (eye, at) = frame(head, dv.side, you, size.x / size.y.max(1.0));
        *ct = Transform::from_translation(eye).looking_at(at, Vec3::Y);
    }
    let text = label_text(&sim.m, tg, &seeing);
    for (l, mut tr, mut tx) in labels.iter_mut() {
        if tx.0 != text {
            tx.0 = text.clone();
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

fn forced_setup(mut commands: Commands, mut images: ResMut<Assets<Image>>, assets: Res<AssetServer>, mut dv: ResMut<DefView>) {
    let Ok(path) = std::env::var("VU_SHOT_DEFVIEW") else { return };
    let h = images.add(Image::new_target_texture(VIEW.x, VIEW.y, TextureFormat::Rgba8Unorm, Some(TextureFormat::Rgba8UnormSrgb)));
    let hh = h.clone();
    dv.ents = spawn_rig(&mut commands, &assets, move || RenderTarget::Image(hh.clone().into()));
    commands.insert_resource(ForcedShot { path, image: h });
}

fn forced_save(mut commands: Commands, f: Option<Res<ForcedShot>>, req: Option<Res<crate::shot::ShotRequest>>) {
    let (Some(f), Some(req)) = (f, req) else { return };
    if req.frames() == 90 {
        commands.spawn(Screenshot::image(f.image.clone())).observe(save_to_disk(f.path.clone()));
    }
}

pub fn is_own_window(dv: &DefView, w: Entity) -> bool {
    dv.window == Some(w)
}

pub struct DefenderViewPlugin;

impl Plugin for DefenderViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<DefView>()
            .add_systems(Startup, forced_setup)
            .add_systems(
                Update,
                (handle_toggle, sync_window, say_notes, pose.after(crate::camera::drive_camera), forced_save).chain(),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vu_gd::Vec3 as GV3;

    #[test]
    fn f4_toggles_one_window_and_respects_the_window_limit() {
        assert_eq!(toggle(false, false, true), Toggle::Open);
        assert_eq!(toggle(true, false, true), Toggle::Close);
        assert_eq!(toggle(false, true, true), Toggle::Refuse, "the second player's window is open: no third window");
        assert_eq!(toggle(true, true, true), Toggle::Close, "closing is always allowed");
        assert_eq!(toggle(false, false, false), Toggle::Ignore, "headless: never");
    }

    fn place(m: &mut Match, p: PId, x: f64, z: f64) {
        m.pl[p].pos = GV3::new(x, 0.0, z);
        m.pl[p].benched = false;
    }

    fn spread() -> Match {
        let mut m = Match::new(1, 0);
        m.human_team = 0;
        for p in 0..m.pl.len() {
            m.pl[p].mark = None;
            m.pl[p].role = String::new();
            let (t, i) = (m.pl[p].team as f64, p as f64);
            place(&mut m, p, i * 3.0, t * 20.0);
        }
        m
    }

    #[test]
    fn the_target_is_the_defender_of_the_own_player_with_fallbacks() {
        let mut m = spread();
        m.offence = 0;
        let own = m.teams[0][2];
        let (d1, d2, marker) = (m.teams[1][4], m.teams[1][1], m.teams[1][0]);
        let (ox, oz) = (m.pl[own].pos.x as f64, m.pl[own].pos.z as f64);
        place(&mut m, d2, ox + 1.0, oz + 1.0);
        assert_eq!(choose(&m, own), Some(Target { subject: d2, own, defending: false, marked: false }));
        m.pl[marker].mark = Some(own);
        m.pl[marker].role = "mark".into();
        assert_eq!(choose(&m, own).map(|t| (t.subject, t.marked)), Some((marker, true)));
        m.pl[d1].mark = Some(own);
        assert_eq!(choose(&m, own), Some(Target { subject: d1, own, defending: false, marked: true }));
        m.pl[d1].benched = true;
        assert_eq!(choose(&m, own).map(|t| t.subject), Some(marker));
        m.pl[d1].benched = false;
        m.offence = 1;
        m.pl[own].mark = Some(d1);
        assert_eq!(choose(&m, own), Some(Target { subject: d1, own, defending: true, marked: true }));
        m.pl[own].mark = None;
        assert_eq!(choose(&m, own).map(|t| (t.subject, t.defending, t.marked)), Some((d2, true, false)), "guarding no one: the nearest opponent");
    }

    #[test]
    fn a_practice_frames_the_own_players_defender() {
        let mut m = Match::new(1, 0);
        m.start_practice("moving_recv", 0);
        for _ in 0..240 {
            m.step(vu_sim::match_::DT);
        }
        let own = own_player(&mut m).expect("the practice has her own player");
        assert_eq!(m.pl[own].team, m.human_team);
        let tg = choose(&m, own).expect("an opponent to frame");
        assert_ne!(m.pl[tg.subject].team, m.human_team);
        assert!(!m.pl[tg.subject].benched);
        let label = label_text(&m, Some(tg), "you");
        assert!(label.contains(&format!("#{} · watching: you", m.pl[tg.subject].number)), "{label}");
        let mut none = Match::new(1, 0);
        none.human_team = -1;
        assert_eq!(own_player(&mut none), None, "watching only: no own player");
        assert!(label_text(&none, None, "").contains("no player of yours"));
    }

    #[test]
    fn watching_reads_the_look_against_the_thrower_and_the_own_player() {
        let head = Vec3::new(0.0, 1.7, 0.0);
        let thrower = Some((Vec3::new(-10.0, 1.7, 0.0), "the thrower"));
        let you = Some(Vec3::new(0.0, 1.7, 4.0));
        assert_eq!(watching(head, Vec3::new(-1.0, 0.0, 0.1), thrower, you), "the thrower");
        assert_eq!(watching(head, Vec3::new(0.1, 0.0, 1.0), thrower, you), "you");
        assert_eq!(watching(head, Vec3::new(1.0, 0.0, 0.0), thrower, you), "elsewhere");
        assert_eq!(watching(head, Vec3::new(-1.0, 0.0, 0.0), thrower, Some(Vec3::new(-5.0, 1.7, 0.2))), "the thrower and you");
        assert_eq!(watching(head, Vec3::new(-1.0, 0.0, 0.0), Some((Vec3::new(-6.0, 2.0, 0.0), "the disc")), None), "the disc");
    }

    #[test]
    fn the_camera_shows_the_face_close_with_the_own_player_in_the_picture() {
        let head = Vec3::new(0.0, 1.7, 0.0);
        let you = Vec3::new(0.0, 1.7, 3.0);
        let thrower = Vec3::new(-15.0, 1.7, -5.0);
        let side = side_for(head, Vec3::Z, Some(thrower), Some(you));
        assert!(side.dot(flat(you - head)) > 0.3 && side.dot(flat(thrower - head)) > 0.3, "{side:?}");
        let (eye, at) = frame(head, side, Some(you), 16.0 / 9.0);
        let d = eye.distance(head);
        assert!((4.0..=6.0).contains(&d), "about 4-6 m from her head: {d}");
        assert!((eye.y - head.y).abs() < 0.5, "about head height: {}", eye.y);
        let fwd = (at - eye).normalize();
        let hfov = 2.0 * ((VFOV_DEG.to_radians() * 0.5).tan() * 16.0 / 9.0).atan();
        for (what, p) in [("her head", head), ("the own player", you)] {
            let a = flat(fwd).dot(flat(p - eye)).clamp(-1.0, 1.0).acos();
            assert!(a < hfov * 0.5, "{what} in the picture: {a} of {}", hfov * 0.5);
        }
        let s2 = side_for(head, Vec3::X, Some(Vec3::new(0.0, 1.7, -10.0)), Some(you));
        assert!(s2.dot(Vec3::X) > 0.9, "{s2:?}");
        let s3 = side_for(head, Vec3::Z, None, Some(you));
        assert!(s3.dot(Vec3::Z) < 0.6 && s3.dot(Vec3::Z) > 0.5, "{s3:?}");
        let (e3, a3) = frame(head, s3, Some(you), 16.0 / 9.0);
        let f3 = flat(a3 - e3);
        for p in [head, you] {
            assert!(f3.dot(flat(p - e3)).clamp(-1.0, 1.0).acos() < hfov * 0.5, "{p:?} in the picture");
        }
        let s4 = side_for(head, Vec3::Z, Some(Vec3::new(1.0, 1.7, 12.0)), Some(you));
        assert!(s4.dot(Vec3::Z) < 0.6, "{s4:?}");
        let (eye3, at3) = frame(head, Vec3::X, Some(Vec3::new(30.0, 1.7, 0.0)), 16.0 / 9.0);
        assert!(flat(at3 - eye3).dot(flat(head - eye3)) > 0.999);
    }

    #[test]
    fn the_window_opens_and_closes_with_f4_and_its_close_button_leaves_the_game() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Font>()
            .init_resource::<DefView>()
            .init_resource::<crate::second_view::SecondView>()
            .insert_resource(Human::new(crate::args::init(true)))
            .add_systems(Update, (handle_toggle, sync_window).chain());
        let n = |app: &mut App| app.world_mut().query_filtered::<&Window, With<DefViewWindow>>().iter(app.world()).count();
        let f4 = |app: &mut App| app.world_mut().resource_mut::<Human>().out.defender_view += 1;
        f4(&mut app);
        app.update();
        assert_eq!(n(&mut app), 0);
        let main = app.world_mut().spawn((Window::default(), PrimaryWindow)).id();
        f4(&mut app);
        app.update();
        assert_eq!(n(&mut app), 1, "F4: open");
        let title = app.world_mut().query_filtered::<&Window, With<DefViewWindow>>().single(app.world()).unwrap().title.clone();
        assert_eq!(title, TITLE);
        assert_eq!(app.world_mut().query::<&DefCam>().iter(app.world()).count(), 1);
        f4(&mut app);
        app.update();
        assert_eq!(n(&mut app), 0, "F4 again: closed");
        assert_eq!(app.world_mut().query::<&DefCam>().iter(app.world()).count(), 0);
        f4(&mut app);
        app.update();
        let w = app.world().resource::<DefView>().window.unwrap();
        app.world_mut().despawn(w);
        app.update();
        assert!(app.world().resource::<DefView>().window.is_none() && !app.world().resource::<DefView>().want);
        assert_eq!(app.world_mut().query::<&DefCam>().iter(app.world()).count(), 0, "its cameras go with it");
        assert!(app.world().get::<Window>(main).is_some());
        f4(&mut app);
        app.update();
        assert_eq!(n(&mut app), 1, "F4 opens it again");
        let other = app.world_mut().spawn(Window::default()).id();
        app.world_mut().resource_mut::<crate::second_view::SecondView>().window = Some(other);
        app.update();
        app.update();
        assert_eq!(n(&mut app), 0);
        f4(&mut app);
        app.update();
        assert_eq!(n(&mut app), 0, "refused while the other window is open");
        assert_eq!(app.world().resource::<DefView>().note, Some(REFUSED));
    }
}
