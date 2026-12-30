// SPDX-License-Identifier: MPL-2.0

use std::ops::{Add, AddAssign, Div, DivAssign, Index, IndexMut, Mul, MulAssign, Neg, Sub, SubAssign};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const ZERO: Vec3 = Vec3 { x: 0.0, y: 0.0, z: 0.0 };
    pub const ONE: Vec3 = Vec3 { x: 1.0, y: 1.0, z: 1.0 };
    pub const UP: Vec3 = Vec3 { x: 0.0, y: 1.0, z: 0.0 };
    pub const DOWN: Vec3 = Vec3 { x: 0.0, y: -1.0, z: 0.0 };
    pub const LEFT: Vec3 = Vec3 { x: -1.0, y: 0.0, z: 0.0 };
    pub const RIGHT: Vec3 = Vec3 { x: 1.0, y: 0.0, z: 0.0 };
    pub const FORWARD: Vec3 = Vec3 { x: 0.0, y: 0.0, z: -1.0 };
    pub const BACK: Vec3 = Vec3 { x: 0.0, y: 0.0, z: 1.0 };

    #[inline]
    pub fn new(x: f64, y: f64, z: f64) -> Vec3 {
        Vec3 { x: x as f32, y: y as f32, z: z as f32 }
    }
    #[inline]
    pub const fn f32(x: f32, y: f32, z: f32) -> Vec3 {
        Vec3 { x, y, z }
    }
    #[inline]
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }

    #[inline]
    fn length_f(self) -> f32 {
        let (x2, y2, z2) = (self.x * self.x, self.y * self.y, self.z * self.z);
        (x2 + y2 + z2).sqrt()
    }
    #[inline]
    fn length_squared_f(self) -> f32 {
        let (x2, y2, z2) = (self.x * self.x, self.y * self.y, self.z * self.z);
        x2 + y2 + z2
    }
    #[inline]
    fn dot_f(self, o: Vec3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    #[inline]
    pub fn length(self) -> f64 {
        self.length_f() as f64
    }
    #[inline]
    pub fn length_squared(self) -> f64 {
        self.length_squared_f() as f64
    }
    #[inline]
    pub fn dot(self, o: Vec3) -> f64 {
        self.dot_f(o) as f64
    }
    #[inline]
    pub fn cross(self, o: Vec3) -> Vec3 {
        Vec3::f32(
            (self.y * o.z) - (self.z * o.y),
            (self.z * o.x) - (self.x * o.z),
            (self.x * o.y) - (self.y * o.x),
        )
    }
    #[inline]
    pub fn distance_to(self, to: Vec3) -> f64 {
        (to - self).length()
    }
    #[inline]
    pub fn distance_squared_to(self, to: Vec3) -> f64 {
        (to - self).length_squared()
    }
    #[inline]
    pub fn normalize(&mut self) {
        if !self.is_finite() {
            *self = Vec3::ZERO;
            return;
        }
        let l = self.length_squared_f();
        if l == 0.0 {
            *self = Vec3::ZERO;
        } else {
            let l = l.sqrt();
            self.x /= l;
            self.y /= l;
            self.z /= l;
        }
    }
    #[inline]
    pub fn normalized(self) -> Vec3 {
        let mut v = self;
        v.normalize();
        v
    }
    pub fn is_normalized(self) -> bool {
        let ls = self.length_squared_f();
        ls == 1.0 || (ls - 1.0).abs() < 0.001f32
    }
    pub fn direction_to(self, to: Vec3) -> Vec3 {
        let mut r = Vec3::f32(to.x - self.x, to.y - self.y, to.z - self.z);
        r.normalize();
        r
    }
    pub fn limit_length(self, len: f64) -> Vec3 {
        let p_len = len as f32;
        let l = self.length_f();
        let mut v = self;
        if l > 0.0 && p_len < l {
            v.x /= l;
            v.y /= l;
            v.z /= l;
            v.x *= p_len;
            v.y *= p_len;
            v.z *= p_len;
        }
        v
    }
    pub fn move_toward(self, to: Vec3, delta: f64) -> Vec3 {
        let d = delta as f32;
        let vd = to - self;
        let len = vd.length_f();
        if len <= d || len < 0.00001f64 as f32 {
            to
        } else {
            let q = Vec3::f32(vd.x / len, vd.y / len, vd.z / len);
            self + Vec3::f32(q.x * d, q.y * d, q.z * d)
        }
    }
    pub fn angle_to(self, to: Vec3) -> f64 {
        self.cross(to).length_f().atan2(self.dot_f(to)) as f64
    }
    pub fn signed_angle_to(self, to: Vec3, axis: Vec3) -> f64 {
        let c = self.cross(to);
        let a = c.length_f().atan2(self.dot_f(to));
        let s = c.dot_f(axis);
        (if s < 0.0 { -a } else { a }) as f64
    }
    pub fn lerp(self, to: Vec3, w: f64) -> Vec3 {
        let w = w as f32;
        Vec3::f32(
            self.x + (to.x - self.x) * w,
            self.y + (to.y - self.y) * w,
            self.z + (to.z - self.z) * w,
        )
    }
    pub fn rotated(self, axis: Vec3, angle: f64) -> Vec3 {
        let a = angle as f32;
        let sq = Vec3::f32(axis.x * axis.x, axis.y * axis.y, axis.z * axis.z);
        let cosine = a.cos();
        let mut r = [[0f32; 3]; 3];
        r[0][0] = sq.x + cosine * (1.0 - sq.x);
        r[1][1] = sq.y + cosine * (1.0 - sq.y);
        r[2][2] = sq.z + cosine * (1.0 - sq.z);
        let sine = a.sin();
        let t = 1.0 - cosine;
        let mut xyzt = axis.x * axis.y * t;
        let mut zyxs = axis.z * sine;
        r[0][1] = xyzt - zyxs;
        r[1][0] = xyzt + zyxs;
        xyzt = axis.x * axis.z * t;
        zyxs = axis.y * sine;
        r[0][2] = xyzt + zyxs;
        r[2][0] = xyzt - zyxs;
        xyzt = axis.y * axis.z * t;
        zyxs = axis.x * sine;
        r[1][2] = xyzt - zyxs;
        r[2][1] = xyzt + zyxs;
        let row = |i: usize| Vec3::f32(r[i][0], r[i][1], r[i][2]).dot_f(self);
        Vec3::f32(row(0), row(1), row(2))
    }
    pub fn snapped(self, step: Vec3) -> Vec3 {
        let s = |v: f32, st: f32| super::math::snappedf(v as f64, st as f64) as f32;
        Vec3::f32(s(self.x, step.x), s(self.y, step.y), s(self.z, step.z))
    }
    pub fn abs(self) -> Vec3 {
        Vec3::f32(self.x.abs(), self.y.abs(), self.z.abs())
    }
    pub fn clamp(self, lo: Vec3, hi: Vec3) -> Vec3 {
        let c = |v: f32, a: f32, b: f32| if v < a { a } else if v > b { b } else { v };
        Vec3::f32(c(self.x, lo.x, hi.x), c(self.y, lo.y, hi.y), c(self.z, lo.z, hi.z))
    }
    pub fn project(self, to: Vec3) -> Vec3 {
        let s = self.dot_f(to) / to.length_squared_f();
        Vec3::f32(to.x * s, to.y * s, to.z * s)
    }
    pub fn is_zero_approx(self) -> bool {
        super::math::is_zero_approx_f32(self.x)
            && super::math::is_zero_approx_f32(self.y)
            && super::math::is_zero_approx_f32(self.z)
    }
    pub fn is_equal_approx(self, o: Vec3) -> bool {
        super::math::is_equal_approx_f32(self.x, o.x)
            && super::math::is_equal_approx_f32(self.y, o.y)
            && super::math::is_equal_approx_f32(self.z, o.z)
    }
    pub fn bits(self) -> [u32; 3] {
        [self.x.to_bits(), self.y.to_bits(), self.z.to_bits()]
    }
}

impl Add for Vec3 {
    type Output = Vec3;
    #[inline]
    fn add(self, o: Vec3) -> Vec3 {
        Vec3::f32(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}
impl Sub for Vec3 {
    type Output = Vec3;
    #[inline]
    fn sub(self, o: Vec3) -> Vec3 {
        Vec3::f32(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}
impl Mul for Vec3 {
    type Output = Vec3;
    #[inline]
    fn mul(self, o: Vec3) -> Vec3 {
        Vec3::f32(self.x * o.x, self.y * o.y, self.z * o.z)
    }
}
impl Div for Vec3 {
    type Output = Vec3;
    #[inline]
    fn div(self, o: Vec3) -> Vec3 {
        Vec3::f32(self.x / o.x, self.y / o.y, self.z / o.z)
    }
}
impl Neg for Vec3 {
    type Output = Vec3;
    #[inline]
    fn neg(self) -> Vec3 {
        Vec3::f32(-self.x, -self.y, -self.z)
    }
}
impl Mul<f64> for Vec3 {
    type Output = Vec3;
    #[inline]
    fn mul(self, s: f64) -> Vec3 {
        let s = s as f32;
        Vec3::f32(self.x * s, self.y * s, self.z * s)
    }
}
impl Mul<Vec3> for f64 {
    type Output = Vec3;
    #[inline]
    fn mul(self, v: Vec3) -> Vec3 {
        v * self
    }
}
impl Div<f64> for Vec3 {
    type Output = Vec3;
    #[inline]
    fn div(self, s: f64) -> Vec3 {
        let s = s as f32;
        Vec3::f32(self.x / s, self.y / s, self.z / s)
    }
}
impl AddAssign for Vec3 {
    #[inline]
    fn add_assign(&mut self, o: Vec3) {
        *self = *self + o;
    }
}
impl SubAssign for Vec3 {
    #[inline]
    fn sub_assign(&mut self, o: Vec3) {
        *self = *self - o;
    }
}
impl MulAssign<f64> for Vec3 {
    #[inline]
    fn mul_assign(&mut self, s: f64) {
        *self = *self * s;
    }
}
impl MulAssign for Vec3 {
    #[inline]
    fn mul_assign(&mut self, o: Vec3) {
        *self = *self * o;
    }
}
impl DivAssign<f64> for Vec3 {
    #[inline]
    fn div_assign(&mut self, s: f64) {
        *self = *self / s;
    }
}
impl Index<usize> for Vec3 {
    type Output = f32;
    fn index(&self, i: usize) -> &f32 {
        match i {
            0 => &self.x,
            1 => &self.y,
            _ => &self.z,
        }
    }
}
impl IndexMut<usize> for Vec3 {
    fn index_mut(&mut self, i: usize) -> &mut f32 {
        match i {
            0 => &mut self.x,
            1 => &mut self.y,
            _ => &mut self.z,
        }
    }
}
