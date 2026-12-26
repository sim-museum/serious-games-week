// SPDX-License-Identifier: MPL-2.0

const MULT: u64 = 6364136223846793005;
pub const DEFAULT_SEED: u64 = 12047754176567800795;
pub const DEFAULT_INC: u64 = 1442695040888963407;

#[derive(Clone, Debug)]
pub struct GdRng {
    state: u64,
    inc: u64,
    current_seed: u64,
    current_inc: u64,
}

impl Default for GdRng {
    fn default() -> Self {
        Self::with_seed(DEFAULT_SEED)
    }
}

impl GdRng {
    pub fn with_seed(seed: u64) -> Self {
        let mut r = GdRng { state: 0, inc: 0, current_seed: 0, current_inc: DEFAULT_INC };
        r.seed(seed);
        r
    }

    pub fn seed(&mut self, seed: u64) {
        self.current_seed = seed;
        self.state = 0;
        self.inc = (self.current_inc << 1) | 1;
        self.next_u32();
        self.state = self.state.wrapping_add(seed);
        self.next_u32();
    }
    pub fn set_seed_i(&mut self, seed: i64) {
        self.seed(seed as u64)
    }
    pub fn get_seed(&self) -> u64 {
        self.current_seed
    }
    pub fn get_state(&self) -> u64 {
        self.state
    }
    pub fn set_state(&mut self, s: u64) {
        self.state = s;
    }

    #[inline]
    pub fn next_u32(&mut self) -> u32 {
        let old = self.state;
        self.state = old.wrapping_mul(MULT).wrapping_add(self.inc | 1);
        let xorshifted = (((old >> 18) ^ old) >> 27) as u32;
        let rot = (old >> 59) as u32;
        xorshifted.rotate_right(rot)
    }

    fn bounded(&mut self, bound: u32) -> u32 {
        let threshold = bound.wrapping_neg() % bound;
        loop {
            let r = self.next_u32();
            if r >= threshold {
                return r % bound;
            }
        }
    }

    #[inline]
    pub fn randf32(&mut self) -> f32 {
        let proto = self.next_u32();
        if proto == 0 {
            return 0.0;
        }
        let m = (self.next_u32() | 0x8000_0001) as f32;
        ldexpf(m, -32 - proto.leading_zeros() as i32)
    }

    pub fn randi(&mut self) -> i64 {
        self.next_u32() as i64
    }
    pub fn randf(&mut self) -> f64 {
        self.randf32() as f64
    }
    pub fn randf_range(&mut self, from: f64, to: f64) -> f64 {
        let (from, to) = (from as f32, to as f32);
        (self.randf32() * (to - from) + from) as f64
    }
    pub fn randfn(&mut self, mean: f64, dev: f64) -> f64 {
        let (mean, dev) = (mean as f32, dev as f32);
        let mut temp = self.randf32();
        if (temp as f64) < super::math::CMP_EPSILON {
            temp = (temp as f64 + super::math::CMP_EPSILON) as f32;
        }
        let c = ((std::f64::consts::TAU as f32) * self.randf32()).cos();
        let s = (-2.0 * (temp.ln() as f64)).sqrt();
        (mean as f64 + dev as f64 * (c as f64 * s)) as f32 as f64
    }
    pub fn randi_range(&mut self, from: i64, to: i64) -> i64 {
        let (from, to) = (from as i32, to as i32);
        if from == to {
            return from as i64;
        }
        let min = from.min(to) as i64;
        let max = from.max(to) as i64;
        let diff = (max - min) as u32;
        if diff == u32::MAX {
            return (self.next_u32() as i64 + min) as i32 as i64;
        }
        (self.bounded(diff + 1) as i64 + min) as i32 as i64
    }
}

#[inline]
fn ldexpf(m: f32, e: i32) -> f32 {
    let mut x = m as f64;
    x *= 2f64.powi(e);
    x as f32
}
