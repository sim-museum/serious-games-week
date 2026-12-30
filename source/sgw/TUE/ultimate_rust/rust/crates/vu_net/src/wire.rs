// SPDX-License-Identifier: MPL-2.0

#[derive(Default, Clone)]
pub struct W {
    pub buf: Vec<u8>,
}

impl W {
    pub fn new() -> W {
        W { buf: Vec::with_capacity(256) }
    }
    pub fn u8(&mut self, v: u8) -> &mut W {
        self.buf.push(v);
        self
    }
    pub fn i8(&mut self, v: i8) -> &mut W {
        self.buf.push(v as u8);
        self
    }
    pub fn bool(&mut self, v: bool) -> &mut W {
        self.u8(v as u8)
    }
    pub fn u16(&mut self, v: u16) -> &mut W {
        self.buf.extend_from_slice(&v.to_le_bytes());
        self
    }
    pub fn i32(&mut self, v: i32) -> &mut W {
        self.buf.extend_from_slice(&v.to_le_bytes());
        self
    }
    pub fn u32(&mut self, v: u32) -> &mut W {
        self.buf.extend_from_slice(&v.to_le_bytes());
        self
    }
    pub fn f32(&mut self, v: f32) -> &mut W {
        self.buf.extend_from_slice(&v.to_le_bytes());
        self
    }
    pub fn f64(&mut self, v: f64) -> &mut W {
        self.buf.extend_from_slice(&v.to_le_bytes());
        self
    }
    pub fn v3(&mut self, v: [f32; 3]) -> &mut W {
        self.f32(v[0]).f32(v[1]).f32(v[2])
    }
    pub fn str(&mut self, s: &str) -> &mut W {
        let mut n = s.len().min(255);
        while !s.is_char_boundary(n) {
            n -= 1;
        }
        self.u8(n as u8);
        self.buf.extend_from_slice(&s.as_bytes()[..n]);
        self
    }
    pub fn opt(&mut self, v: Option<usize>) -> &mut W {
        self.i8(v.map_or(-1, |x| x as i8))
    }
}

pub struct R<'a> {
    pub b: &'a [u8],
    pub i: usize,
}

impl<'a> R<'a> {
    pub fn new(b: &'a [u8]) -> R<'a> {
        R { b, i: 0 }
    }
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let s = self.b.get(self.i..self.i + n)?;
        self.i += n;
        Some(s)
    }
    pub fn left(&self) -> usize {
        self.b.len() - self.i
    }
    pub fn rest(&mut self) -> &'a [u8] {
        let s = &self.b[self.i..];
        self.i = self.b.len();
        s
    }
    pub fn u8(&mut self) -> Option<u8> {
        self.take(1).map(|s| s[0])
    }
    pub fn i8(&mut self) -> Option<i8> {
        self.u8().map(|v| v as i8)
    }
    pub fn bool(&mut self) -> Option<bool> {
        self.u8().map(|v| v != 0)
    }
    pub fn u16(&mut self) -> Option<u16> {
        self.take(2).map(|s| u16::from_le_bytes([s[0], s[1]]))
    }
    pub fn i32(&mut self) -> Option<i32> {
        self.take(4).map(|s| i32::from_le_bytes([s[0], s[1], s[2], s[3]]))
    }
    pub fn u32(&mut self) -> Option<u32> {
        self.take(4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
    }
    pub fn f32(&mut self) -> Option<f32> {
        self.take(4).map(|s| f32::from_le_bytes([s[0], s[1], s[2], s[3]]))
    }
    pub fn f64(&mut self) -> Option<f64> {
        self.take(8).map(|s| f64::from_le_bytes(s.try_into().unwrap()))
    }
    pub fn v3(&mut self) -> Option<[f32; 3]> {
        Some([self.f32()?, self.f32()?, self.f32()?])
    }
    pub fn str(&mut self) -> Option<String> {
        let n = self.u8()? as usize;
        Some(String::from_utf8_lossy(self.take(n)?).into_owned())
    }
    pub fn opt(&mut self) -> Option<Option<usize>> {
        let v = self.i8()?;
        Some(if v < 0 { None } else { Some(v as usize) })
    }
}
