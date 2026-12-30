// SPDX-License-Identifier: MPL-2.0

use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub const ZERO: Vec2 = Vec2 { x: 0.0, y: 0.0 };
    pub const ONE: Vec2 = Vec2 { x: 1.0, y: 1.0 };

    #[inline]
    pub fn new(x: f64, y: f64) -> Vec2 {
        Vec2 { x: x as f32, y: y as f32 }
    }
    #[inline]
    pub const fn f32(x: f32, y: f32) -> Vec2 {
        Vec2 { x, y }
    }
    #[inline]
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }
    #[inline]
    pub fn length(self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt() as f64
    }
    #[inline]
    pub fn length_squared(self) -> f64 {
        (self.x * self.x + self.y * self.y) as f64
    }
    #[inline]
    pub fn dot(self, o: Vec2) -> f64 {
        (self.x * o.x + self.y * o.y) as f64
    }
    #[inline]
    pub fn cross(self, o: Vec2) -> f64 {
        (self.x * o.y - self.y * o.x) as f64
    }
    pub fn angle(self) -> f64 {
        self.y.atan2(self.x) as f64
    }
    pub fn from_angle(a: f64) -> Vec2 {
        let a = a as f32;
        Vec2::f32(a.cos(), a.sin())
    }
    pub fn distance_to(self, o: Vec2) -> f64 {
        ((self.x - o.x) * (self.x - o.x) + (self.y - o.y) * (self.y - o.y)).sqrt() as f64
    }
    pub fn distance_squared_to(self, o: Vec2) -> f64 {
        ((self.x - o.x) * (self.x - o.x) + (self.y - o.y) * (self.y - o.y)) as f64
    }
    pub fn angle_to(self, o: Vec2) -> f64 {
        (self.x * o.y - self.y * o.x).atan2(self.x * o.x + self.y * o.y) as f64
    }
    pub fn angle_to_point(self, o: Vec2) -> f64 {
        (o - self).angle()
    }
    pub fn normalize(&mut self) {
        if !self.is_finite() {
            *self = Vec2::ZERO;
            return;
        }
        let l = self.x * self.x + self.y * self.y;
        if l == 0.0 {
            *self = Vec2::ZERO;
        } else {
            let l = l.sqrt();
            self.x /= l;
            self.y /= l;
        }
    }
    pub fn normalized(self) -> Vec2 {
        let mut v = self;
        v.normalize();
        v
    }
    pub fn rotated(self, by: f64) -> Vec2 {
        let b = by as f32;
        let (sine, cosi) = (b.sin(), b.cos());
        Vec2::f32(self.x * cosi - self.y * sine, self.x * sine + self.y * cosi)
    }
    pub fn limit_length(self, len: f64) -> Vec2 {
        let p = len as f32;
        let l = (self.x * self.x + self.y * self.y).sqrt();
        let mut v = self;
        if l > 0.0 && p < l {
            v.x /= l;
            v.y /= l;
            v.x *= p;
            v.y *= p;
        }
        v
    }
    pub fn lerp(self, to: Vec2, w: f64) -> Vec2 {
        let w = w as f32;
        Vec2::f32(self.x + (to.x - self.x) * w, self.y + (to.y - self.y) * w)
    }
    pub fn orthogonal(self) -> Vec2 {
        Vec2::f32(self.y, -self.x)
    }
    pub fn abs(self) -> Vec2 {
        Vec2::f32(self.x.abs(), self.y.abs())
    }
    pub fn bits(self) -> [u32; 2] {
        [self.x.to_bits(), self.y.to_bits()]
    }
}

impl Add for Vec2 {
    type Output = Vec2;
    fn add(self, o: Vec2) -> Vec2 {
        Vec2::f32(self.x + o.x, self.y + o.y)
    }
}
impl Sub for Vec2 {
    type Output = Vec2;
    fn sub(self, o: Vec2) -> Vec2 {
        Vec2::f32(self.x - o.x, self.y - o.y)
    }
}
impl Mul for Vec2 {
    type Output = Vec2;
    fn mul(self, o: Vec2) -> Vec2 {
        Vec2::f32(self.x * o.x, self.y * o.y)
    }
}
impl Neg for Vec2 {
    type Output = Vec2;
    fn neg(self) -> Vec2 {
        Vec2::f32(-self.x, -self.y)
    }
}
impl Mul<f64> for Vec2 {
    type Output = Vec2;
    fn mul(self, s: f64) -> Vec2 {
        let s = s as f32;
        Vec2::f32(self.x * s, self.y * s)
    }
}
impl Mul<Vec2> for f64 {
    type Output = Vec2;
    fn mul(self, v: Vec2) -> Vec2 {
        v * self
    }
}
impl Div<f64> for Vec2 {
    type Output = Vec2;
    fn div(self, s: f64) -> Vec2 {
        let s = s as f32;
        Vec2::f32(self.x / s, self.y / s)
    }
}
impl AddAssign for Vec2 {
    fn add_assign(&mut self, o: Vec2) {
        *self = *self + o;
    }
}
impl SubAssign for Vec2 {
    fn sub_assign(&mut self, o: Vec2) {
        *self = *self - o;
    }
}
impl MulAssign<f64> for Vec2 {
    fn mul_assign(&mut self, s: f64) {
        *self = *self * s;
    }
}
impl DivAssign<f64> for Vec2 {
    fn div_assign(&mut self, s: f64) {
        *self = *self / s;
    }
}
