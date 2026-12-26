// SPDX-License-Identifier: MPL-2.0

use crate::geom::Builder;
use bevy::mesh::Mesh;
use bevy::prelude::*;
use iq_sgwplay::seats::PLAYER_COLOURS;
use vu_sim::match_::consts::Phase;
use vu_sim::match_::Match;
use vu_sim::var::PId;

pub const BAND: (f32, f32) = (1.12, 1.22);
pub const EDGE: f32 = 0.02;
pub const GLINT: f32 = 0.015;
pub const BAND_ALPHA: f32 = 0.7;
const DARK: Color = Color::srgba(0.0, 0.0, 0.0, 0.45);
const GLINT_COL: Color = Color::srgba(1.0, 1.0, 1.0, 0.3);
pub const CLASH_DE: f32 = 20.0;
pub const PULSE_S: f32 = 0.55;
pub const PULSE_FROM: f32 = 2.4;

pub type Rgb = (u8, u8, u8);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Pattern {
    pub dashes: u8,
    pub double: bool,
}

pub const PATTERNS: [Pattern; 7] = [
    Pattern { dashes: 0, double: false },
    Pattern { dashes: 8, double: false },
    Pattern { dashes: 16, double: false },
    Pattern { dashes: 0, double: true },
    Pattern { dashes: 3, double: true },
    Pattern { dashes: 8, double: true },
    Pattern { dashes: 3, double: false },
];

fn lin(c: u8) -> f32 {
    let c = c as f32 / 255.0;
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

pub fn lab(c: Rgb) -> [f32; 3] {
    let (r, g, b) = (lin(c.0), lin(c.1), lin(c.2));
    let x = (0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.95047;
    let y = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    let z = (0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.08883;
    let f = |t: f32| if t > 0.008856 { t.cbrt() } else { 7.787 * t + 16.0 / 116.0 };
    [116.0 * f(y) - 16.0, 500.0 * (f(x) - f(y)), 200.0 * (f(y) - f(z))]
}

pub fn delta_e(a: Rgb, b: Rgb) -> f32 {
    let (a, b) = (lab(a), lab(b));
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

pub fn nearest_player_colour(c: Rgb) -> usize {
    (0..PLAYER_COLOURS.len()).min_by(|&i, &j| delta_e(c, PLAYER_COLOURS[i].2).total_cmp(&delta_e(c, PLAYER_COLOURS[j].2))).unwrap_or(0)
}

pub fn pattern_of(c: Rgb) -> Pattern {
    PATTERNS[nearest_player_colour(c) % PATTERNS.len()]
}

pub fn resolve(asked: &[Option<Rgb>]) -> Vec<Rgb> {
    let mut out: Vec<Rgb> = Vec::with_capacity(asked.len());
    for a in asked {
        let apart = |c: Rgb, out: &[Rgb]| out.iter().all(|&o| delta_e(c, o) >= CLASH_DE);
        let got = match *a {
            Some(c) if apart(c, &out) => c,
            _ => {
                let mut free: Vec<Rgb> = PLAYER_COLOURS.iter().map(|p| p.2).filter(|&c| apart(c, &out)).collect();
                if let Some(c) = *a {
                    free.sort_by(|&x, &y| delta_e(c, x).total_cmp(&delta_e(c, y)));
                }
                free.first().copied().unwrap_or(a.unwrap_or(PLAYER_COLOURS[0].2))
            }
        };
        out.push(got);
    }
    out
}

pub fn remembered_colour() -> Option<String> {
    static C: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    C.get_or_init(|| {
        let home = std::env::var("HOME").ok()?;
        let t = std::fs::read_to_string(std::path::Path::new(&home).join(".config/sgw/me.json")).ok()?;
        let v: serde_json::Value = serde_json::from_str(&t).ok()?;
        let c = v.get("colour")?.as_str()?.trim().to_string();
        iq_sgwplay::seats::colour_rgb(&c).map(|_| c)
    })
    .clone()
}

pub fn controlled(m: &mut Match, t: i64) -> Option<PId> {
    if t < 0 || m.pl.is_empty() {
        return None;
    }
    let mine = |m: &Match, p: PId| p < m.pl.len() && m.pl[p].team == t && !m.pl[p].benched;
    if let Some(p) = m.human.filter(|&p| mine(m, p)) {
        return Some(p);
    }
    if m.offence != t {
        return None;
    }
    if let Some(hd) = m.holder.filter(|&p| mine(m, p)) {
        if !m.ai_holds() {
            return Some(hd);
        }
    }
    if let Some(s) = m.seat_for(t).filter(|&p| mine(m, p)) {
        return Some(s);
    }
    if m.phase == Phase::FLIGHT && !m.is_pull {
        return m.receiver.filter(|&p| mine(m, p));
    }
    None
}

pub fn ring_mesh(c: Rgb) -> Mesh {
    let p = pattern_of(c);
    let mut b = Builder::default();
    let tau = std::f32::consts::TAU;
    let (r0, r1) = BAND;
    let band = Color::srgb_u8(c.0, c.1, c.2).with_alpha(BAND_ALPHA);
    let spans: Vec<(f32, f32)> = if p.dashes == 0 {
        vec![(0.0, tau)]
    } else {
        let share = tau / p.dashes as f32;
        let fill = if p.dashes >= 12 { 0.45 } else { 0.62 };
        (0..p.dashes).map(|i| (i as f32 * share, i as f32 * share + share * fill)).collect()
    };
    let mut arc = |a0: f32, a1: f32, ri: f32, ro: f32, c: Color| {
        let n = (((a1 - a0) / (tau / 96.0)).ceil() as usize).max(2);
        for k in 0..n {
            let (u, v) = (a0 + (a1 - a0) * k as f32 / n as f32, a0 + (a1 - a0) * (k + 1) as f32 / n as f32);
            let (du, dv) = (Vec3::new(u.cos(), 0.0, u.sin()), Vec3::new(v.cos(), 0.0, v.sin()));
            let q = [du * ri, du * ro, dv * ri, dv * ro];
            for t in [[q[0], q[1], q[3]], [q[0], q[3], q[2]]] {
                b.tri(t, [c; 3], Some(Vec3::Y));
            }
        }
    };
    for &(a0, a1) in &spans {
        let full = p.dashes == 0;
        let cap = if full { 0.0 } else { EDGE / r1 };
        arc(a0 - cap, a1 + cap, r0 - EDGE, r0, DARK);
        arc(a0 - cap, a1 + cap, r1, r1 + EDGE, DARK);
        arc(a0 - cap, a1 + cap, r1 + EDGE, r1 + EDGE + GLINT, GLINT_COL);
        if !full {
            arc(a0 - cap, a0, r0, r1, DARK);
            arc(a1, a1 + cap, r0, r1, DARK);
        }
        if p.double {
            let mid = (r0 + r1) * 0.5;
            let gap = 0.012;
            arc(a0, a1, r0, mid - gap, band);
            arc(a0, a1, mid - gap, mid + gap, DARK);
            arc(a0, a1, mid + gap, r1, band);
        } else {
            arc(a0, a1, r0, r1, band);
        }
    }
    b.build()
}

pub fn pulse_mesh() -> Mesh {
    let mut b = Builder::default();
    let tau = std::f32::consts::TAU;
    let n = 96;
    for k in 0..n {
        let (u, v) = (tau * k as f32 / n as f32, tau * (k + 1) as f32 / n as f32);
        let (du, dv) = (Vec3::new(u.cos(), 0.0, u.sin()), Vec3::new(v.cos(), 0.0, v.sin()));
        let q = [du * (BAND.0 - EDGE), du * (BAND.1 + EDGE), dv * (BAND.0 - EDGE), dv * (BAND.1 + EDGE)];
        for t in [[q[0], q[1], q[3]], [q[0], q[3], q[2]]] {
            b.tri(t, [Color::WHITE; 3], Some(Vec3::Y));
        }
    }
    b.build()
}

pub fn pulse_at(t: f32) -> Option<(f32, f32)> {
    if !(0.0..PULSE_S).contains(&t) {
        return None;
    }
    let u = t / PULSE_S;
    let ease = 1.0 - (1.0 - u) * (1.0 - u);
    Some((PULSE_FROM + (1.0 - PULSE_FROM) * ease, 0.85 * (1.0 - u)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rgb(k: &str) -> Rgb {
        iq_sgwplay::seats::colour_rgb(k).unwrap()
    }

    #[test]
    fn a_chosen_colour_is_the_ring_colour() {
        for c in PLAYER_COLOURS {
            assert_eq!(resolve(&[Some(c.2)]), vec![c.2], "{}", c.0);
        }
        let asked = [Some(rgb("orange")), Some(rgb("sky")), Some(rgb("green"))];
        assert_eq!(resolve(&asked), vec![rgb("orange"), rgb("sky"), rgb("green")]);
    }

    #[test]
    fn the_player_colours_are_all_apart_and_have_patterns_of_their_own() {
        for (i, a) in PLAYER_COLOURS.iter().enumerate() {
            assert_eq!(nearest_player_colour(a.2), i);
            for b in &PLAYER_COLOURS[i + 1..] {
                assert!(delta_e(a.2, b.2) >= CLASH_DE, "{} and {} would count as one colour", a.0, b.0);
            }
        }
        let mut ps: Vec<Pattern> = PLAYER_COLOURS.iter().map(|c| pattern_of(c.2)).collect();
        ps.dedup();
        assert_eq!(ps.len(), PLAYER_COLOURS.len(), "a pattern per colour");
        for (a, b) in [("orange", "red"), ("orange", "yellow"), ("sky", "white"), ("green", "orange")] {
            let (pa, pb) = (pattern_of(rgb(a)), pattern_of(rgb(b)));
            assert!((pa.dashes == 0) != (pb.dashes == 0) || pa.double != pb.double, "{a} {pa:?} / {b} {pb:?}");
        }
    }

    #[test]
    fn a_clash_gives_the_later_human_the_nearest_distinct_colour() {
        let got = resolve(&[Some(rgb("orange")), Some(rgb("orange"))]);
        assert_eq!(got, vec![rgb("orange"), rgb("red")]);
        let got = resolve(&[Some(rgb("sky")), Some((90, 176, 228))]);
        assert_eq!(got[0], rgb("sky"));
        assert!(delta_e(got[0], got[1]) >= CLASH_DE && got[1] == rgb("pink"), "{got:?}");
        let got = resolve(&[None, Some(rgb("orange")), None]);
        assert_eq!(got, vec![rgb("orange"), rgb("red"), rgb("sky")]);
        let got = resolve(&[Some(rgb("green")); 7]);
        for i in 0..7 {
            for j in i + 1..7 {
                assert!(delta_e(got[i], got[j]) >= CLASH_DE, "{got:?}");
            }
        }
        let mut asked = vec![Some(rgb("green")); 7];
        asked.push(Some(rgb("pink")));
        assert_eq!(resolve(&asked)[7], rgb("pink"));
    }

    #[test]
    fn ring_meshes_frame_the_band_and_the_halo_shrinks_and_fades() {
        for c in PLAYER_COLOURS {
            let (p, m) = (pattern_of(c.2), ring_mesh(c.2));
            let pos = match m.attribute(Mesh::ATTRIBUTE_POSITION) {
                Some(bevy::mesh::VertexAttributeValues::Float32x3(v)) => v.clone(),
                _ => panic!(),
            };
            let r: Vec<f32> = pos.iter().map(|v| (v[0] * v[0] + v[2] * v[2]).sqrt()).collect();
            let (lo, hi) = (r.iter().cloned().fold(9.0, f32::min), r.iter().cloned().fold(0.0, f32::max));
            assert!((lo - (BAND.0 - EDGE)).abs() < 1e-3 && (hi - (BAND.1 + EDGE + GLINT)).abs() < 1e-3, "{p:?}: {lo}..{hi}");
            assert!(lo > crate::field_marks::COUNT_OUT, "outside the stall-count ring");
            assert!(pos.iter().all(|v| v[1] == 0.0), "flat");
        }
        let (s0, a0) = pulse_at(0.0).unwrap();
        let (s1, a1) = pulse_at(PULSE_S * 0.5).unwrap();
        assert!(s0 > s1 && s1 > 1.0 && a0 > a1);
        assert!(pulse_at(PULSE_S).is_none() && pulse_at(-0.1).is_none());
    }
}
