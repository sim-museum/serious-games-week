// SPDX-License-Identifier: MPL-2.0

fn hash(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846ca68b);
    x ^= x >> 16;
    x
}

fn hash3(seed: u32, x: i32, y: i32, z: i32) -> u32 {
    hash(seed ^ hash(x as u32 ^ hash(y as u32 ^ hash(z as u32 ^ 0x9e3779b9))))
}

fn fade(t: f32) -> f32 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

fn grad3(h: u32, x: f32, y: f32, z: f32) -> f32 {
    match h % 12 {
        0 => x + y,
        1 => -x + y,
        2 => x - y,
        3 => -x - y,
        4 => x + z,
        5 => -x + z,
        6 => x - z,
        7 => -x - z,
        8 => y + z,
        9 => -y + z,
        10 => y - z,
        _ => -y - z,
    }
}

fn perlin(seed: u32, x: f32, y: f32, z: f32, period: i32) -> f32 {
    let (x0, y0, z0) = (x.floor(), y.floor(), z.floor());
    let (fx, fy, fz) = (x - x0, y - y0, z - z0);
    let (ix, iy, iz) = (x0 as i32, y0 as i32, z0 as i32);
    let wrap = |v: i32| if period > 0 { v.rem_euclid(period) } else { v };
    let g = |dx: i32, dy: i32, dz: i32| {
        grad3(hash3(seed, wrap(ix + dx), wrap(iy + dy), iz + dz), fx - dx as f32, fy - dy as f32, fz - dz as f32)
    };
    let (u, v, w) = (fade(fx), fade(fy), fade(fz));
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let x00 = l(g(0, 0, 0), g(1, 0, 0), u);
    let x10 = l(g(0, 1, 0), g(1, 1, 0), u);
    let x01 = l(g(0, 0, 1), g(1, 0, 1), u);
    let x11 = l(g(0, 1, 1), g(1, 1, 1), u);
    (l(l(x00, x10, v), l(x01, x11, v), w)) * 1.15
}

#[derive(Clone, Copy)]
pub struct Noise {
    pub seed: u32,
    pub frequency: f32,
    pub octaves: u32,
    pub ridged: bool,
}

impl Noise {
    pub fn new(seed: u32, frequency: f32, octaves: u32) -> Noise {
        Noise { seed, frequency, octaves, ridged: false }
    }

    fn fractal(&self, f: impl Fn(u32, f32) -> f32) -> f32 {
        let (mut sum, mut amp, mut norm, mut freq) = (0.0, 1.0, 0.0, 1.0);
        for o in 0..self.octaves.max(1) {
            let n = f(self.seed.wrapping_add(o * 1013), freq);
            let n = if self.ridged { 1.0 - 2.0 * n.abs() } else { n };
            sum += n * amp;
            norm += amp;
            amp *= 0.5;
            freq *= 2.0;
        }
        (sum / norm).clamp(-1.0, 1.0)
    }

    pub fn n1(&self, x: f32) -> f32 {
        self.fractal(|s, k| perlin(s, x * self.frequency * k, 0.37, 0.11, 0))
    }
    pub fn n3(&self, p: [f32; 3]) -> f32 {
        let fk = self.frequency;
        self.fractal(|s, k| perlin(s, p[0] * fk * k, p[1] * fk * k, p[2] * fk * k, 0))
    }
    pub fn tile(&self, n: usize, cells: i32) -> Vec<f32> {
        let mut v = vec![0.0f32; n * n];
        for y in 0..n {
            for x in 0..n {
                v[y * n + x] = self.fractal_tile(x as f32 / n as f32, y as f32 / n as f32, cells);
            }
        }
        let (lo, hi) = v.iter().fold((f32::MAX, f32::MIN), |(a, b), &q| (a.min(q), b.max(q)));
        for q in v.iter_mut() {
            *q = (*q - lo) / (hi - lo).max(1e-6);
        }
        v
    }
    fn fractal_tile(&self, u: f32, v: f32, cells: i32) -> f32 {
        let (mut sum, mut amp, mut freq) = (0.0, 1.0, 1);
        for o in 0..self.octaves.max(1) {
            let c = cells * freq;
            sum += amp * perlin(self.seed.wrapping_add(o * 1013), u * c as f32, v * c as f32, 0.5, c);
            amp *= 0.5;
            freq *= 2;
        }
        sum
    }
}
