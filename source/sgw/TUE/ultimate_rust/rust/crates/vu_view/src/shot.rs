// SPDX-License-Identifier: MPL-2.0

use crate::bodies::Rig;
use crate::sim::Sim;
use crate::{main_camera_bundle, VIEW_H, VIEW_W};
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};

#[derive(Resource, Clone)]
pub struct ShotRequest {
    pub path: String,
    pub tick: u64,
    frames: u32,
}

pub fn size() -> (u32, u32) {
    std::env::var("VU_SHOT_SIZE")
        .ok()
        .and_then(|v| {
            let (w, h) = v.split_once(['x', 'X'])?;
            Some((w.trim().parse::<u32>().ok()?.max(64), h.trim().parse::<u32>().ok()?.max(64)))
        })
        .unwrap_or((VIEW_W, VIEW_H))
}

impl ShotRequest {
    pub fn frames(&self) -> u32 {
        self.frames
    }
    pub fn from_env() -> Option<ShotRequest> {
        let path = std::env::var("VU_SHOT").ok()?;
        Some(ShotRequest { path, tick: crate::env_i64("VU_SHOT_TICK", 600).max(0) as u64, frames: 0 })
    }
}

pub struct ShotPlugin;

impl Plugin for ShotPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup).add_systems(Update, drive);
    }
}

#[derive(Resource)]
struct Target(Handle<Image>);

fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>, mut sim: NonSendMut<Sim>, req: Res<ShotRequest>, mut human: ResMut<crate::input::Human>, mut ui: NonSendMut<crate::ui::Ui>, mut rig: ResMut<crate::camera::CameraRig>, mut ribbon: ResMut<crate::ribbon::RibbonState>) {
    let mut guard = 0u64;
    let keep_ribbon = std::env::var_os("VU_SHOT_KEEP_RIBBON").is_some();
    let mut kept: Vec<vu_gd::Vec3> = Vec::new();
    let goal = crate::env_i64("VU_SHOT_FRAME", 0).max(0) as u64;
    let own_holds = std::env::var_os("VU_SHOT_OWN_HOLDS").is_some();
    let held = |m: &mut vu_sim::match_::Match, h: &crate::input::Human| {
        let eyes = crate::headset::view_player(m, h);
        m.phase == vu_sim::match_::Phase::HOLD && m.holder.is_some() && m.holder == eyes
    };
    let own_free = std::env::var_os("VU_SHOT_OWN_FREE").is_some();
    let after_turn = std::env::var_os("VU_SHOT_AFTER_TURN").is_some();
    let free = |m: &mut vu_sim::match_::Match, h: &crate::input::Human| {
        let eyes = crate::headset::view_player(m, h);
        m.phase == vu_sim::match_::Phase::HOLD && m.holder.is_some() && m.holder != eyes && m.stall_called > 0
    };
    let turned = |m: &vu_sim::match_::Match| m.turn_shown() && m.clock - m.turn_at > 0.5;
    let own_move = std::env::var("VU_SHOT_OWN_MOVE").ok().filter(|v| v == "jump" || v == "dive");
    let move_ticks = crate::env_i64("VU_SHOT_MOVE_TICKS", 30).max(1);
    let mut moving = 0i64;
    let def_ticks = crate::env_i64("VU_SHOT_DEFENDING", 0).max(0);
    let mut defended = 0i64;
    let on_d = |m: &vu_sim::match_::Match| {
        use vu_sim::match_::Phase;
        m.human_team >= 0 && m.offence != m.human_team && m.human.is_some() && !m.is_pull && (m.phase == Phase::HOLD || m.phase == Phase::FLIGHT)
    };
    let cont_k = crate::env_i64("VU_SHOT_CONT", 0);
    let cont_after = crate::env_i64("VU_SHOT_CONT_AFTER", 0).max(0) as u64;
    let mut cont_tick: Option<u64> = None;
    let row_want = std::env::var("VU_SHOT_ROW").ok();
    let row_k = crate::env_i64("VU_SHOT_ROW_K", 1).max(1);
    let row_after = crate::env_i64("VU_SHOT_ROW_AFTER", 0).max(0) as u64;
    let mut row_at: Option<(u64, Vec3, Vec3)> = None;
    let zone_k = crate::env_i64("VU_SHOT_ZONE", 0);
    let zone_after = crate::env_i64("VU_SHOT_ZONE_AFTER", 0).max(0) as u64;
    let mut zone_tick: Option<u64> = None;
    let ez_k = crate::env_i64("VU_SHOT_EZ", 0);
    let ez_after = crate::env_i64("VU_SHOT_EZ_AFTER", 0).max(0) as u64;
    let mut ez_tick: Option<u64> = None;
    let give = std::env::var_os("VU_SHOT_GIVE").is_some();
    let given = |m: &mut vu_sim::match_::Match, h: &crate::input::Human| m.human_holds() && h.pad.aiming && m.windup_left <= 0.0;
    let in_move = |m: &mut vu_sim::match_::Match, h: &crate::input::Human, what: &str| {
        let Some(p) = crate::headset::view_player(m, h) else { return false };
        if what == "jump" { m.pl[p].air > 0.0 && m.dive_by != Some(p) } else { m.dive_by == Some(p) }
    };
    while (if goal > 0 { human.frame < goal } else { sim.ticks < req.tick }
        || (own_holds && !held(&mut sim.m, &human))
        || (own_free && !free(&mut sim.m, &human))
        || (after_turn && !turned(&sim.m))
        || (def_ticks > 0 && {
            defended = if on_d(&sim.m) && (defended > 0 || sim.m.phase == vu_sim::match_::Phase::HOLD) { defended + 1 } else { 0 };
            defended < def_ticks
        })
        || (give && !given(&mut sim.m, &human))
        || own_move.as_deref().is_some_and(|w| {
            moving = if in_move(&mut sim.m, &human, w) { moving + 1 } else { 0 };
            moving < move_ticks
        })
        || (cont_k > 0 && {
            if cont_tick.is_none() && sim.m.rs.continuation_cuts >= cont_k {
                cont_tick = Some(sim.ticks);
            }
            cont_tick.map_or(true, |t0| sim.ticks < t0 + cont_after)
        })
        || row_want.as_deref().is_some_and(|w| {
            if row_at.is_none() && sim.m.bs.thrown.get(w).copied().unwrap_or(0) >= row_k {
                if let (Some(by), Some(r)) = (sim.m.windup_by, sim.m.pending.as_ref()) {
                    row_at = Some((sim.ticks, crate::sim::gd(sim.m.pl[by].pos), crate::sim::gd(r.borrow().arrival)));
                }
            }
            row_at.map_or(true, |(t0, _, _)| sim.ticks < t0 + row_after)
        })
        || (zone_k > 0 && {
            if zone_tick.is_none() && sim.m.zb.n_swing_seam >= zone_k {
                zone_tick = Some(sim.ticks);
            }
            zone_tick.map_or(true, |t0| sim.ticks < t0 + zone_after)
        })
        || (ez_k > 0 && {
            if ez_tick.is_none() && sim.m.stats.get("ez_carries", 0).i() >= ez_k {
                ez_tick = Some(sim.ticks);
            }
            ez_tick.map_or(true, |t0| sim.ticks < t0 + ez_after)
        }))
        && guard < req.tick * 8 + goal * 2 + 100_000 {
        guard += 1;
        let mut hold = human.drive(&mut sim.m);
        {
            let mut c = crate::ui::Ctx { h: &mut human, sim: &mut sim, cam: &mut rig };
            ui.pump(&mut c);
        }
        hold = hold || human.hold || (human.pad.paused && !human.attract) || human.ext_hold;
        if human.quit || ui.quit {
            break;
        }
        if !hold {
            sim.tick();
        }
        if give && sim.ticks >= req.tick {
            let m = &mut sim.m;
            if m.phase == vu_sim::match_::Phase::HOLD && m.holder.is_some() && m.windup_left <= 0.0 && m.pending.is_none() && !m.human_holds() && m.human_team >= 0 {
                let t = m.human_team;
                m.offence = t;
                let p = if m.own_on() { m.own_of(t) } else { None }.unwrap_or_else(|| m.teams[t as usize][0]);
                m.take_(Some(p));
                m.switch_human();
            }
        }
        crate::ribbon::ttb_view(&mut ribbon, &mut human, &mut sim.m, 1.0 / 120.0);
        crate::input::steer_targets(&mut human, &sim.m, &mut rig);
        if keep_ribbon && !sim.m.preview_path.is_empty() {
            kept = sim.m.preview_path.clone();
        }
    }
    let stick: Vec<f64> = std::env::var("VU_SHOT_STICK").unwrap_or_default().split(',').filter_map(|x| x.trim().parse().ok()).collect();
    if stick.len() == 3 {
        let mut n = 0u64;
        let mut pushed = false;
        let mut left = stick[2].max(0.0) as u64;
        while left > 0 && n < 200_000 {
            n += 1;
            if !pushed && sim.m.phase == vu_sim::match_::Phase::HOLD && sim.m.human_holds() && human.pad.aiming {
                pushed = true;
                human.push_pad_axis(0, 0, stick[0]);
                human.push_pad_axis(0, 1, stick[1]);
            }
            if pushed {
                left -= 1;
            }
            let mut hold = human.drive(&mut sim.m);
            {
                let mut c = crate::ui::Ctx { h: &mut human, sim: &mut sim, cam: &mut rig };
                ui.pump(&mut c);
            }
            hold = hold || human.hold || (human.pad.paused && !human.attract) || human.ext_hold;
            if !hold {
                sim.tick();
            }
            crate::input::steer_targets(&mut human, &sim.m, &mut rig);
        }
        eprintln!(
            "vu_view: shot stick: phase {} holder {:?} human {:?} aiming {} free aim {} aim {:?} ribbon points {} keyboard {} show path {}",
            sim.m.phase, sim.m.holder, sim.m.human, human.pad.aiming, human.pad.free_aim, human.pad.aim, sim.m.preview_path.len(), human.keyboard, human.pad.show_path
        );
    }
    if let Some(n) = std::env::var("VU_VARIETY_MADE").ok().and_then(|v| v.parse::<usize>().ok()) {
        human.pad.variety.prefill(n);
    }
    if let Some((l, r)) = std::env::var("VU_VARIETY_TRIG").ok().and_then(|v| {
        let (a, b) = v.split_once(',')?;
        Some((a.trim().parse::<f64>().ok()?, b.trim().parse::<f64>().ok()?))
    }) {
        human.pad.lt = l;
        human.pad.rt = r;
        human.pad.variety.feel(l, r);
    }
    if give && !given(&mut sim.m, &human) {
        let m = &mut sim.m;
        let ai = m.ai_holds();
        eprintln!("vu_view: VU_SHOT_GIVE: no hold of hers (human_team {}, holder {:?}, human {:?}, aiming {}, ai_holds {ai}, phase {:?})", m.human_team, m.holder, m.human, human.pad.aiming, m.phase);
    }
    if let Ok(v) = std::env::var("VU_SHOT_AIM") {
        let mut w = v.split(',');
        let far: f64 = w.next().and_then(|x| x.trim().parse().ok()).unwrap_or(10.0);
        let held = w.next().map(|x| x.trim().to_string()).filter(|x| !x.is_empty());
        if let Some(hd) = sim.m.holder {
            let hp = sim.m.pl[hd].pos;
            let d = sim.m.dir[sim.m.offence as usize] as f64;
            human.pad.snapped = None;
            human.pad.aim_set = true;
            human.pad.free_aim = true;
            human.pad.aim = vu_gd::Vec3::new(hp.x as f64 + d * far, 0.0, hp.z as f64);
            for _ in 0..10 {
                human.drive(&mut sim.m);
            }
            if let Some(t) = held {
                human.throw_on_press = false;
                human.pad.release_throws = true;
                human.pad.held_btn = crate::bindings::jb::DPAD_UP;
                human.pad.held_what = t;
                human.drive(&mut sim.m);
            }
            let a = human.pad.aim;
            eprintln!(
                "vu_view: shot aim {far} m: at {:.1} m, size {:.2}, limit {}, held {:?}",
                ((a.x - hp.x).powi(2) + (a.z - hp.z).powi(2)).sqrt(),
                human.pad.aim_size,
                sim.m.human_aim_limit,
                human.pad.held_throw()
            );
        }
    }
    if keep_ribbon && sim.m.preview_path.is_empty() && !kept.is_empty() {
        sim.m.preview_path = kept;
        sim.m.previews += 1;
    }
    if ez_k > 0 {
        let m = &sim.m;
        let c = m.ez_carry.or(m.holder).or(m.receiver);
        eprintln!(
            "vu_view: shot end zone carry {ez_k}: started at tick {:?}, now tick {} phase {} carrier {:?} at {:?} line {:?} holder {:?} stall {:.2}",
            ez_tick, sim.ticks, m.phase, c, c.map(|p| m.pl[p].pos), m.ez_line, m.holder, m.stall
        );
    }
    if sim.ticks > 0 {
        eprintln!("vu_view: athletes' update {:.1} us per tick (14 players, {} ticks, debug build unless --release)", sim.athlete_ns as f64 / 1000.0 / sim.ticks as f64, sim.ticks);
    }
    if def_ticks > 0 {
        if let Some(p) = sim.m.human {
            let q = &sim.m.pl[p];
            let who = match sim.m.hd_who(p) { Some(true) => "the computer", Some(false) => "her stick", None => "-" };
            eprintln!("vu_view: shot defending {defended} ticks, t={:.2}s: you #{} at ({:.2}, {:.2}) speed {:.2} role {} crouch {:.2} runs her: {who}; auto_def {}",
                sim.m.clock, q.number, q.pos.x, q.pos.z, ((q.vel.x * q.vel.x + q.vel.z * q.vel.z) as f64).sqrt(), q.role, q.crouch, sim.m.auto_def_for(p));
            if let Some(a) = q.mark {
                eprintln!("vu_view: shot the one she guards #{} at ({:.2}, {:.2})", sim.m.pl[a].number, sim.m.pl[a].pos.x, sim.m.pl[a].pos.z);
            }
        }
    }
    if std::env::var("VU_SHOT_LIST").is_ok() {
        for (id, p) in sim.m.pl.iter().enumerate() {
            let v = p.vel;
            eprintln!("vu_view: player {id} team {} {:<6} speed {:.1} yaw {:.2} variant {} pos {:.2},{:.2} holder {}", p.team, p.role, ((v.x * v.x + v.z * v.z) as f64).sqrt(), sim.bodies[id].yaw, sim.bodies[id].variant, p.pos.x, p.pos.z, sim.m.holder == Some(id));
        }
    }
    let image = Image::new_target_texture(size().0, size().1, TextureFormat::Rgba8Unorm, Some(TextureFormat::Rgba8UnormSrgb));
    let h = images.add(image);
    let target = bevy::camera::RenderTarget::Image(h.clone().into());
    let cont_cam = cont_k.max(0) > 0 && std::env::var("VU_SHOT_CAM").is_err();
    let cont_cam = if cont_cam { sim.m.rs.last_cont.map(|(p, at, _)| (p, crate::sim::gd(at))) } else { None };
    if let (Some((p, at)), Some(t0)) = (cont_cam, cont_tick) {
        let from = at + Vec3::new(0.0, 24.0, 20.0);
        eprintln!(
            "vu_view: continuation cut {cont_k} by player {p} (#{}, team {}) at tick {t0}, shot at tick {}, she is at {:.1},{:.1} role {} holder {:?}; VU_SHOT_CAM={:.1},{:.1},{:.1},{:.1},{:.1},{:.1}",
            sim.m.pl[p].number, sim.m.pl[p].team, sim.ticks, sim.m.pl[p].pos.x, sim.m.pl[p].pos.z, sim.m.pl[p].role, sim.m.holder,
            from.x, from.y, from.z, at.x, at.y, at.z
        );
    }
    let row_cam = row_at.filter(|_| std::env::var("VU_SHOT_CAM").is_err() && std::env::var("VU_SHOT_PLAYER").is_err()).map(|(t0, from, to)| {
        let d = Vec3::new(to.x - from.x, 0.0, to.z - from.z);
        let dir = if d.length() > 0.1 { d.normalize() } else { Vec3::X };
        let side = Vec3::new(-dir.z, 0.0, dir.x);
        let cam = from - dir * 7.0 + side * 6.0 + Vec3::Y * 4.0;
        let at = from + dir * (0.4 * d.length()).min(10.0) + Vec3::Y * 1.5;
        eprintln!(
            "vu_view: {} {row_k} thrown at tick {t0} by player {:?}, shot at tick {}; VU_SHOT_CAM={:.1},{:.1},{:.1},{:.1},{:.1},{:.1}",
            row_want.as_deref().unwrap_or(""), sim.m.windup_by, sim.ticks, cam.x, cam.y, cam.z, at.x, at.y, at.z
        );
        (cam, at)
    });
    let zone_cam = if zone_k > 0 && std::env::var("VU_SHOT_CAM").is_err() { sim.m.zb.last_swing_seam.map(|(p, at, _)| (p, crate::sim::gd(at))) } else { None };
    if let (Some((p, at)), Some(t0)) = (zone_cam, zone_tick) {
        let from = at + Vec3::new(0.0, 30.0, 24.0);
        eprintln!(
            "vu_view: seam attack {zone_k} off a swing, thrown by player {p} (#{}, team {}) at tick {t0}, shot at tick {}, holder {:?}; VU_SHOT_CAM={:.1},{:.1},{:.1},{:.1},{:.1},{:.1}",
            sim.m.pl[p].number, sim.m.pl[p].team, sim.ticks, sim.m.holder, from.x, from.y, from.z, at.x, at.y, at.z
        );
    }
    let fixed = row_cam.or(cont_cam.map(|(_, at)| (at + Vec3::new(0.0, 24.0, 20.0), at)).or(zone_cam.map(|(_, at)| (at + Vec3::new(0.0, 30.0, 24.0), at))).or_else(|| std::env::var("VU_SHOT_CAM").ok().and_then(|v| {
        let n: Vec<f32> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
        (n.len() == 6).then(|| (Vec3::new(n[0], n[1], n[2]), Vec3::new(n[3], n[4], n[5])))
    }).or_else(|| {
        let id = std::env::var("VU_SHOT_PLAYER").ok()?.parse::<usize>().ok()?;
        let d: f32 = std::env::var("VU_SHOT_DIST").ok().and_then(|v| v.parse().ok()).unwrap_or(5.0);
        let p = crate::sim::gd(sim.m.pl.get(id)?.pos) + Vec3::Y * 0.9;
        Some((p + Vec3::new(0.3 * d, 0.25 * d, 0.9 * d), p))
    })));
    match fixed {
        Some((from, at)) => {
            commands.spawn((
                Camera3d::default(),
                Projection::Perspective(PerspectiveProjection { fov: 42f32.to_radians(), ..default() }),
                target,
                Transform::from_translation(from).looking_at(at, Vec3::Y),
            ));
        }
        None => {
            commands.spawn(main_camera_bundle(Some(target)));
        }
    }
    commands.spawn(crate::canvas::overlay_camera(Some(bevy::camera::RenderTarget::Image(h.clone().into()))));
    commands.insert_resource(Target(h));
}

fn drive(
    mut commands: Commands,
    mut req: ResMut<ShotRequest>,
    target: Res<Target>,
    mut time: ResMut<Time<Virtual>>,
    sim: NonSend<Sim>,
    rigs: Query<&Rig>,
    mut waited: Local<Option<std::time::Instant>>,
) {
    let run = crate::env_i64("VU_SHOT_RUN", 0) as u32;
    if run == 0 {
        time.pause();
    }
    let since = *waited.get_or_insert_with(std::time::Instant::now);
    if rigs.iter().count() < sim.bodies.len() && since.elapsed().as_secs() < 90 {
        return;
    }
    req.frames += 1;
    if run > 0 {
        if req.frames >= run {
            std::process::exit(0);
        }
        return;
    }
    if req.frames == 90 {
        let path = req.path.clone();
        let _ = std::fs::remove_file(&path);
        commands.spawn(Screenshot::image(target.0.clone())).observe(save_to_disk(path));
    }
    if req.frames == 130 {
        if !std::path::Path::new(&req.path).is_file() {
            eprintln!("vu_view: shot NOT written to {} (tick {}): see the error above", req.path, req.tick);
            std::process::exit(1);
        }
        eprintln!("vu_view: shot written to {} (tick {})", req.path, req.tick);
        std::process::exit(0);
    }
}

pub struct NetShotPlugin(pub Vec<(f64, String)>);

impl NetShotPlugin {
    pub fn from_env() -> Option<NetShotPlugin> {
        std::env::var("VU_NET_APP").ok()?;
        let v = std::env::var("VU_NET_SHOTS").ok()?;
        let list: Vec<(f64, String)> = v.split(',').filter_map(|e| {
            let (t, p) = e.split_once(':')?;
            Some((t.trim().parse().ok()?, p.trim().to_string()))
        }).collect();
        (!list.is_empty()).then_some(NetShotPlugin(list))
    }
}

#[derive(Resource)]
struct NetShots(Vec<(f64, String)>, Handle<Image>);

impl Plugin for NetShotPlugin {
    fn build(&self, app: &mut App) {
        let list = self.0.clone();
        app.add_systems(Startup, move |mut commands: Commands, mut images: ResMut<Assets<Image>>| {
            let image = Image::new_target_texture(VIEW_W, VIEW_H, TextureFormat::Rgba8Unorm, Some(TextureFormat::Rgba8UnormSrgb));
            let h = images.add(image);
            commands.spawn(main_camera_bundle(Some(bevy::camera::RenderTarget::Image(h.clone().into()))));
            commands.spawn(crate::canvas::overlay_camera(Some(bevy::camera::RenderTarget::Image(h.clone().into()))));
            commands.insert_resource(NetShots(list.clone(), h));
        })
        .add_systems(Update, |mut commands: Commands, mut shots: ResMut<NetShots>, time: Res<Time<Real>>| {
            let now = time.elapsed_secs_f64();
            let img = shots.1.clone();
            shots.0.retain(|(t, path)| {
                if now < *t {
                    return true;
                }
                eprintln!("vu_view: net shot at {now:.1} s: {path}");
                commands.spawn(Screenshot::image(img.clone())).observe(save_to_disk(path.clone()));
                false
            });
        });
    }
}
