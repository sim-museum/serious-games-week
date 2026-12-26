// SPDX-License-Identifier: MPL-2.0

pub const AVERAGE: f64 = 0.5;
pub const NOISE_SD: f64 = 0.14;
pub const RHO: f64 = -0.1;
pub const LO: f64 = 0.02;
pub const HI: f64 = 0.98;
pub const ACCEL_AVG: f64 = 7.0;
pub const DECEL_AVG: f64 = 9.8;
pub const STAMINA_S: f64 = 14.0;
pub const RECOVER_S: f64 = 10.0;
pub const ACCEL_X: f64 = 1.4;
pub const DECEL_X: f64 = 1.3;
pub const STAMINA_X: f64 = 1.9;
pub const RECOVER_X: f64 = 1.5;

pub fn kind_bias(kind: &str) -> (f64, f64) {
    match kind {
        "quick" => (0.14, -0.08),
        "stamina" => (-0.10, 0.16),
        "shuttle" => (0.0, 0.06),
        "shifty" => (0.06, -0.04),
        "leaper" => (-0.10, -0.10),
        _ => (0.0, 0.0),
    }
}

pub const KIND_FLOOR: f64 = 0.55;

pub fn z(r: f64) -> f64 {
    ((r - AVERAGE) * 2.0).clamp(-1.0, 1.0)
}

fn mix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

fn unit(key: u64) -> f64 {
    ((mix(key) >> 11) as f64 + 0.5) / (1u64 << 53) as f64
}

fn normals(team: i64, number: i64, salt: i64) -> (f64, f64) {
    let base = mix((team as u64).wrapping_mul(0x1_0000_0001) ^ mix(number as u64) ^ mix((salt as u64).wrapping_add(0x5157)));
    let (u1, u2) = (unit(base ^ 1), unit(base ^ 2));
    let r = (-2.0 * u1.ln()).sqrt();
    let a = std::f64::consts::TAU * u2;
    (r * a.cos(), r * a.sin())
}

pub fn rate(team: i64, number: i64, kind: &str, salt: i64) -> (f64, f64) {
    let (n1, n2) = normals(team, number, salt);
    let (bq, be) = kind_bias(kind);
    let nq = n1;
    let ne = RHO * n1 + (1.0 - RHO * RHO).sqrt() * n2;
    let (mut q, mut e) = ((AVERAGE + bq + NOISE_SD * nq).clamp(LO, HI), (AVERAGE + be + NOISE_SD * ne).clamp(LO, HI));
    match kind {
        "quick" => q = q.max(KIND_FLOOR),
        "stamina" => e = e.max(KIND_FLOOR),
        _ => {}
    }
    (q, e)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Legs {
    pub accel: f64,
    pub decel: f64,
    pub stamina: f64,
    pub recover: f64,
}

pub fn legs(quick: f64, endurance: f64) -> Legs {
    let (qz, ez) = (z(quick), z(endurance));
    Legs {
        accel: ACCEL_AVG * ACCEL_X.powf(qz),
        decel: DECEL_AVG * DECEL_X.powf(qz),
        stamina: STAMINA_S * STAMINA_X.powf(ez),
        recover: RECOVER_S / RECOVER_X.powf(ez),
    }
}

pub const FV_ACCEL_AVG: f64 = 5.1;
pub const FV_ACCEL_X: f64 = 1.9;
pub const FV_DECEL_AVG: f64 = 10.5;
pub const FV_DPRIME: f64 = 75.0;
pub const FV_RECOVER: f64 = 40.0;

pub fn legs_fv(quick: f64, endurance: f64) -> Legs {
    let (qz, ez) = (z(quick), z(endurance));
    Legs {
        accel: FV_ACCEL_AVG * FV_ACCEL_X.powf(qz),
        decel: FV_DECEL_AVG * DECEL_X.powf(qz),
        stamina: FV_DPRIME * STAMINA_X.powf(ez),
        recover: FV_RECOVER / RECOVER_X.powf(ez),
    }
}

pub fn draw(key: u64) -> f64 {
    unit(key)
}

pub fn words(r: f64) -> &'static str {
    if r < 0.25 {
        "low"
    } else if r < 0.42 {
        "below average"
    } else if r <= 0.58 {
        "average"
    } else if r <= 0.75 {
        "above average"
    } else {
        "high"
    }
}

pub fn bars(r: f64) -> usize {
    match words(r) {
        "low" => 1,
        "below average" => 2,
        "average" => 3,
        "above average" => 4,
        _ => 5,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_average_player_has_todays_average_legs() {
        let l = legs(0.5, 0.5);
        assert_eq!((l.accel, l.decel, l.stamina, l.recover), (ACCEL_AVG, DECEL_AVG, STAMINA_S, RECOVER_S));
        let ks = ["shifty", "quick", "quick", "stamina", "stamina", "leaper", "shuttle"];
        let g = |i: usize| (ks.iter().map(|k| crate::player_state::traits(k)[i].ln()).sum::<f64>() / ks.len() as f64).exp();
        assert!((g(0) - ACCEL_AVG).abs() < 0.15 && (g(1) - DECEL_AVG).abs() < 0.15, "{} {}", g(0), g(1));
        assert!((g(2) - STAMINA_S).abs() < 0.5 && (g(3) - RECOVER_S).abs() < 0.2, "{} {}", g(2), g(3));
    }

    #[test]
    fn ratings_are_the_same_person_every_time() {
        assert_eq!(rate(0, 7, "quick", 0), rate(0, 7, "quick", 0));
        assert_ne!(rate(0, 7, "quick", 0), rate(1, 7, "quick", 0));
        assert_ne!(rate(0, 7, "", 0), rate(0, 7, "", 12));
    }
}
