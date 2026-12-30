// SPDX-License-Identifier: MPL-2.0

use crate::disc_flight::State;
use crate::var::Shared;
use vu_gd::Vec3;

#[derive(Clone, Debug, Default)]
pub struct Release {
    pub kind: String,
    pub state: Option<Shared<State>>,
    pub speed: f64,
    pub arrival: Vec3,
    pub flight_time: f64,
    pub path: Vec<(f64, Vec3)>,
    pub reachable: bool,
    pub inside_out: bool,
    pub touch: bool,
    pub outside_in: bool,
    pub bounce: f64,
    pub floaty: f64,
    pub high: f64,
    pub huck: bool,
    pub power: bool,
}
