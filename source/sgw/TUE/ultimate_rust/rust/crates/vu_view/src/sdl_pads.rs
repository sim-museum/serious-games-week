// SPDX-License-Identifier: MPL-2.0
use bevy::input::gamepad::{GamepadAxis, GamepadButton, GamepadConnection, GamepadConnectionEvent, RawGamepadAxisChangedEvent, RawGamepadButtonChangedEvent, RawGamepadEvent};
use bevy::input::InputSystems;
use bevy::prelude::*;
use std::collections::HashMap;
use std::sync::Arc;

pub struct SdlPadsPlugin;

#[derive(Resource)]
struct Pads {
    hub: Arc<iq_pad::sdl::Hub>,
    sub: Arc<iq_pad::sdl::Sub>,
    ents: HashMap<usize, (Entity, bool)>,
}

impl Plugin for SdlPadsPlugin {
    fn build(&self, app: &mut App) {
        let Some(hub) = iq_pad::sdl::hub() else { return };
        let sub = hub.subscribe(None);
        app.insert_resource(Pads { hub, sub, ents: HashMap::new() }).add_systems(PreStartup, startup).add_systems(PreUpdate, pump.before(InputSystems));
    }
}

pub fn wanted() -> bool {
    cfg!(windows) && iq_pad::sdl::hub().is_some()
}

pub fn pad_button(code: u16) -> Option<GamepadButton> {
    use GamepadButton as B;
    Some(match code {
        0x130 => B::South,
        0x131 => B::East,
        0x133 => B::West,
        0x134 => B::North,
        0x136 => B::LeftTrigger,
        0x137 => B::RightTrigger,
        0x13a => B::Select,
        0x13b => B::Start,
        0x13d => B::LeftThumb,
        0x13e => B::RightThumb,
        _ => return None,
    })
}

pub fn joy_button(code: u16) -> GamepadButton {
    use GamepadButton as B;
    match iq_pad::dev::joy_button_name(1 << 16 | code as u32) {
        "a" => B::South,
        "b" => B::East,
        "x" => B::West,
        "y" => B::North,
        "lb" => B::LeftTrigger,
        "rb" => B::RightTrigger,
        "lt" => B::LeftTrigger2,
        "rt" => B::RightTrigger2,
        "back" => B::Select,
        "start" => B::Start,
        "ls" => B::LeftThumb,
        "rs" => B::RightThumb,
        _ => B::Other(code as u32),
    }
}

pub fn convert(pad_layout: bool, wheel: bool, ty: u16, code: u16, v: i32) -> Vec<Msg> {
    use iq_pad::evdev::{EV_ABS, EV_KEY};
    let stick = |v: i32| iq_pad::evdev::scale(v, iq_pad::sdl::AXIS_MIN, iq_pad::sdl::AXIS_MAX) as f32;
    let hat = |neg: GamepadButton, pos: GamepadButton, v: i32| vec![Msg::Button(neg, (v < 0) as u8 as f32), Msg::Button(pos, (v > 0) as u8 as f32)];
    match (ty, code) {
        (EV_KEY, _) if pad_layout => pad_button(code).map(|b| vec![Msg::Button(b, (v != 0) as u8 as f32)]).unwrap_or_default(),
        (EV_KEY, _) => vec![Msg::Button(joy_button(code), (v != 0) as u8 as f32)],
        (EV_ABS, 0x10) => hat(GamepadButton::DPadLeft, GamepadButton::DPadRight, v),
        (EV_ABS, 0x11) => hat(GamepadButton::DPadUp, GamepadButton::DPadDown, v),
        (EV_ABS, 0x00) => vec![Msg::Axis(GamepadAxis::LeftStickX, stick(v))],
        (EV_ABS, 0x01) if wheel => vec![Msg::Axis(GamepadAxis::Other(1), stick(v))],
        (EV_ABS, 0x01) => vec![Msg::Axis(GamepadAxis::LeftStickY, -stick(v))],
        (EV_ABS, 0x03) if pad_layout => vec![Msg::Axis(GamepadAxis::RightStickX, stick(v))],
        (EV_ABS, 0x04) if pad_layout => vec![Msg::Axis(GamepadAxis::RightStickY, -stick(v))],
        (EV_ABS, 0x02) if pad_layout => vec![Msg::Button(GamepadButton::LeftTrigger2, (v.max(0) as f32 / iq_pad::sdl::AXIS_MAX as f32).min(1.0))],
        (EV_ABS, 0x05) if pad_layout => vec![Msg::Button(GamepadButton::RightTrigger2, (v.max(0) as f32 / iq_pad::sdl::AXIS_MAX as f32).min(1.0))],
        (EV_ABS, c) if !(0x10..=0x17).contains(&c) => vec![Msg::Axis(GamepadAxis::Other(c as u32), stick(v))],
        _ => vec![],
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Msg {
    Button(GamepadButton, f32),
    Axis(GamepadAxis, f32),
}

fn connected(d: &iq_pad::sdl::SdlDevice) -> GamepadConnection {
    GamepadConnection::Connected { name: d.name.clone(), vendor_id: Some(d.vendor), product_id: Some(d.product) }
}

fn startup(mut commands: Commands, mut pads: ResMut<Pads>, mut events: MessageWriter<GamepadConnectionEvent>) {
    for d in pads.hub.devices() {
        let e = commands.spawn_empty().id();
        pads.ents.insert(d.num, (e, d.pad_layout()));
        events.write(GamepadConnectionEvent { gamepad: e, connection: connected(&d) });
    }
}

fn pump(
    mut commands: Commands,
    mut pads: ResMut<Pads>,
    mut events: MessageWriter<RawGamepadEvent>,
    mut connection_events: MessageWriter<GamepadConnectionEvent>,
    mut button_events: MessageWriter<RawGamepadButtonChangedEvent>,
    mut axis_events: MessageWriter<RawGamepadAxisChangedEvent>,
) {
    let Pads { hub, sub, ents } = &mut *pads;
    for d in hub.devices() {
        if !ents.contains_key(&d.num) {
            let e = commands.spawn_empty().id();
            ents.insert(d.num, (e, d.pad_layout()));
            let ev = GamepadConnectionEvent::new(e, connected(&d));
            events.write(ev.clone().into());
            connection_events.write(ev);
        }
    }
    let mut wheels: HashMap<usize, bool> = HashMap::new();
    for (num, ty, code, v) in sub.drain() {
        let Some(&(e, pad_layout)) = ents.get(&num) else { continue };
        if ty == iq_pad::sdl::DETACHED {
            ents.remove(&num);
            let ev = GamepadConnectionEvent::new(e, GamepadConnection::Disconnected);
            events.write(ev.clone().into());
            connection_events.write(ev);
            continue;
        }
        let wheel = *wheels.entry(num).or_insert_with(|| hub.device(num).is_some_and(|d| d.kind() == iq_pad::kind::DeviceKind::Wheel));
        for m in convert(pad_layout, wheel, ty, code, v) {
            match m {
                Msg::Button(b, x) => {
                    events.write(RawGamepadButtonChangedEvent::new(e, b, x).into());
                    button_events.write(RawGamepadButtonChangedEvent::new(e, b, x));
                }
                Msg::Axis(a, x) => {
                    events.write(RawGamepadAxisChangedEvent::new(e, a, x).into());
                    axis_events.write(RawGamepadAxisChangedEvent::new(e, a, x));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guide_never_reaches_the_game_and_the_pad_buttons_are_gilrs_names() {
        assert_eq!(pad_button(iq_pad::sdl::BTN_MODE), None);
        assert!(iq_pad::sdl::PAD_KEYS.iter().all(|(_, c, _)| pad_button(*c).is_some_and(|b| b != GamepadButton::Mode)));
        assert_eq!(convert(true, false, 1, 0x130, 1), vec![Msg::Button(GamepadButton::South, 1.0)]);
        assert_eq!(convert(true, false, 1, 0x133, 1), vec![Msg::Button(GamepadButton::West, 1.0)], "X is the left face button");
        assert_eq!(convert(true, false, 3, 0x01, -32768), vec![Msg::Axis(GamepadAxis::LeftStickY, 1.0)], "stick up is Bevy's +y");
        assert_eq!(convert(true, false, 3, 0x05, 32767), vec![Msg::Button(GamepadButton::RightTrigger2, 1.0)]);
        assert_eq!(convert(true, false, 3, 0x11, -1), vec![Msg::Button(GamepadButton::DPadUp, 1.0), Msg::Button(GamepadButton::DPadDown, 0.0)]);
    }

    #[test]
    fn a_joysticks_buttons_follow_the_suites_joystick_order() {
        assert_eq!(convert(false, false, 1, 0x120, 1), vec![Msg::Button(GamepadButton::South, 1.0)]);
        assert_eq!(convert(false, false, 1, 0x121, 1), vec![Msg::Button(GamepadButton::East, 1.0)]);
        assert_eq!(convert(false, false, 1, 0x129, 1), vec![Msg::Button(GamepadButton::Start, 1.0)]);
        assert_eq!(convert(false, false, 1, 0x12c, 1), vec![Msg::Button(GamepadButton::Other(0x12c), 1.0)]);
        assert_eq!(convert(false, true, 3, 0x01, 32767), vec![Msg::Axis(GamepadAxis::Other(1), 1.0)], "a wheel's pedal is not the stick");
    }
}
