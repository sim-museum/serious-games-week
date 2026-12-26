// SPDX-License-Identifier: MPL-2.0

use crate::park::ParkRoot;
use crate::stadium::StadiumRoot;
use crate::ui::Ui;
use crate::world::{light_named, sky_mesh, Paint, SceneCfg, SkyDome, LUX};
use bevy::light::GlobalAmbientLight;
use bevy::prelude::*;

pub struct SceneSwitchPlugin;

impl Plugin for SceneSwitchPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, apply_scene);
    }
}

#[allow(clippy::too_many_arguments)]
fn apply_scene(
    ui: NonSend<Ui>,
    mut cfg: ResMut<SceneCfg>,
    mut park: Query<&mut Visibility, (With<ParkRoot>, Without<StadiumRoot>, Without<Paint>)>,
    mut stadium: Query<&mut Visibility, (With<StadiumRoot>, Without<ParkRoot>, Without<Paint>)>,
    mut paint: Query<&mut Visibility, (With<Paint>, Without<ParkRoot>, Without<StadiumRoot>)>,
    sky: Query<&Mesh3d, With<SkyDome>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut sun: Query<(&mut DirectionalLight, &mut Transform)>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut clear: ResMut<ClearColor>,
    out: Option<Res<crate::input::InputOut>>,
    mut light_seen: Local<u32>,
) {
    let light_next = out.as_deref().map_or(0, |o| o.light_next);
    if cfg.pickup == ui.scene_pickup {
        if light_next == *light_seen {
            return;
        }
        *light_seen = light_next;
        cfg.light = if cfg.light == "day" { "late".into() } else { "day".into() };
        apply_light(&cfg.light, &sky, &mut meshes, &mut sun, &mut ambient, &mut clear);
        return;
    }
    *light_seen = light_next;
    cfg.pickup = ui.scene_pickup;
    if std::env::var("VU_NET_LOG").is_ok() || std::env::var("VU_UI_LOG").is_ok() {
        eprintln!("[scene] pickup={} light={}", cfg.pickup, if cfg.pickup { "coast" } else { "day" });
    }
    cfg.light = if cfg.pickup { "coast".into() } else { "day".into() };
    let on = |b: bool| if b { Visibility::Inherited } else { Visibility::Hidden };
    for mut v in &mut park {
        *v = on(cfg.pickup);
    }
    for mut v in &mut stadium {
        *v = on(!cfg.pickup);
    }
    for mut v in &mut paint {
        *v = on(!cfg.pickup);
    }
    apply_light(&cfg.light, &sky, &mut meshes, &mut sun, &mut ambient, &mut clear);
}

fn apply_light(
    name: &str,
    sky: &Query<&Mesh3d, With<SkyDome>>,
    meshes: &mut Assets<Mesh>,
    sun: &mut Query<(&mut DirectionalLight, &mut Transform)>,
    ambient: &mut GlobalAmbientLight,
    clear: &mut ClearColor,
) {
    let l = light_named(name);
    if let Ok(m) = sky.single() {
        if let Some(mut mesh) = meshes.get_mut(&m.0) {
            *mesh = sky_mesh(l.top, l.horizon);
        }
    }
    for (mut d, mut t) in sun.iter_mut() {
        d.illuminance = l.energy * LUX;
        d.color = l.colour;
        t.rotation = Quat::from_euler(EulerRot::YXZ, l.sun.1.to_radians(), (-l.sun.0).to_radians(), 0.0);
    }
    let (c, b) = crate::world::ambient_for(&l);
    ambient.color = c;
    ambient.brightness = b;
    clear.0 = l.horizon;
}
