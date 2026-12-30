// SPDX-License-Identifier: MPL-2.0

use bevy::prelude::*;
use bevy::window::WindowCloseRequested;

pub struct ClosePlugin;

impl Plugin for ClosePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Last, on_close);
        if std::env::var("VU_REC_BEGIN").is_ok() {
            app.add_systems(Update, test_begin);
        }
    }
}

fn on_close(
    mut closing: MessageReader<WindowCloseRequested>,
    mut exiting: MessageReader<AppExit>,
    mut ui: Option<NonSendMut<crate::ui::Ui>>,
    mut h: ResMut<crate::input::Human>,
    mut sim: NonSendMut<crate::sim::Sim>,
    mut cam: ResMut<crate::camera::CameraRig>,
    dv: Option<Res<crate::defender_view::DefView>>,
) {
    let a = closing.read().filter(|e| !dv.as_deref().is_some_and(|d| crate::defender_view::is_own_window(d, e.window))).count() > 0;
    let b = exiting.read().count() > 0;
    if !(a || b) {
        return;
    }
    if let Some(ui) = ui.as_mut() {
        let mut c = crate::ui::Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        ui.rec_end(&mut c, false);
    }
    sim.m.finish_tasks();
}

fn test_begin(
    mut done: Local<bool>,
    mut ui: Option<NonSendMut<crate::ui::Ui>>,
    mut h: ResMut<crate::input::Human>,
    mut sim: NonSendMut<crate::sim::Sim>,
    mut cam: ResMut<crate::camera::CameraRig>,
) {
    if *done {
        return;
    }
    *done = true;
    if let Some(ui) = ui.as_mut() {
        let mode = std::env::var("VU_REC_BEGIN").unwrap_or_default();
        let mut c = crate::ui::Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        ui.rec_begin(&mut c, &mode);
    }
}
