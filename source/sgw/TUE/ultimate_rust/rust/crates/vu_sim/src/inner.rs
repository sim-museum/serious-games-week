// SPDX-License-Identifier: MPL-2.0

use vu_gd::*;

pub const RISE: f64 = 1.5;
pub const SETTLE: f64 = 0.08;
pub const BUFFER: f64 = 0.7;
pub const BLEND_AT: f64 = 0.35;
pub const SUB_ACUTE_FIRE: f64 = 0.3;
pub const ACUTE: f64 = 0.9;
pub const FIRE_FROM: f64 = 0.45;
pub const OWN_ERROR: f64 = 0.25;
pub const TOUCH: f64 = 0.06;
pub const HUDDLE: f64 = 0.5;
pub const CALMING: f64 = 2.0;
pub const CALM_NEAR: f64 = 8.0;
pub const SLUMP: f64 = 1.6;
pub const BLOCKED_POINTS: i64 = 6;
pub const BLOCKED_STIR: f64 = 0.35;

#[derive(Clone, Debug, PartialEq)]
pub struct Inner {
    pub self_energy: f64,
    pub sensitivity: f64,
    pub firefighter_lean: f64,
    pub nerves: f64,
    pub manager: f64,
    pub firefighter: f64,
    pub pressure: f64,
    pub slump_left: f64,
    pub calm_near: f64,
    pub blocked_left: i64,
}

impl Inner {
    pub fn new(rng: &mut GdRng) -> Inner {
        let self_energy = rng.randf_range(0.5, 0.85);
        let sensitivity = rng.randf_range(0.8, 1.2);
        let firefighter_lean = rng.randf_range(0.1, 0.6);
        Inner {
            self_energy,
            sensitivity,
            firefighter_lean,
            nerves: 0.0,
            manager: 0.0,
            firefighter: 0.0,
            pressure: 0.0,
            slump_left: 0.0,
            calm_near: 0.0,
            blocked_left: 0,
        }
    }
    pub fn update(&mut self, dt: f64, p: f64) {
        self.pressure = p;
        self.slump_left = maxf(0.0, self.slump_left - dt);
        let stirred = clampf(
            p * self.sensitivity * (1.0 - BUFFER * self.self_energy)
                + (if self.blocked_left > 0 { BLOCKED_STIR } else { 0.0 }),
            0.0,
            1.0,
        );
        let settle = SETTLE * (1.0 + CALMING * self.calm_near);
        self.nerves = move_toward(self.nerves, stirred, (if stirred > self.nerves { RISE } else { settle }) * dt);
        let over = clampf((self.nerves - BLEND_AT) / (1.0 - BLEND_AT), 0.0, 1.0);
        let fire_t = clampf((p - FIRE_FROM) / (ACUTE - FIRE_FROM), 0.0, 1.0);
        let lean = lerpf(self.firefighter_lean * SUB_ACUTE_FIRE, 1.0, fire_t);
        self.firefighter = over * lean;
        self.manager = over * (1.0 - lean);
    }
    pub fn blocked(&mut self) {
        self.blocked_left = BLOCKED_POINTS;
        self.own_error();
    }
    pub fn new_point(&mut self) {
        self.blocked_left = maxi(0, self.blocked_left - 1);
    }
    pub fn own_error(&mut self) {
        self.nerves = minf(1.0, self.nerves + OWN_ERROR);
        self.slump_left = SLUMP;
    }
    pub fn slump(&self) -> f64 {
        clampf(self.slump_left / 0.4, 0.0, 1.0)
    }
    pub fn touch(&mut self) {
        self.nerves = maxf(0.0, self.nerves - TOUCH);
    }
    pub fn huddle(&mut self, team_self: f64) {
        self.nerves *= lerpf(1.0, HUDDLE, clampf(team_self / 0.7, 0.0, 1.0));
    }
    pub fn shake(&self) -> f64 {
        1.0 + 1.5 * self.nerves
    }
}
