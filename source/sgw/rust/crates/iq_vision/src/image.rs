// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[derive(Clone, Debug, PartialEq)]
pub struct Gray {
    pub width: usize,
    pub height: usize,
    pub data: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Rgb {
    pub width: usize,
    pub height: usize,
    pub data: Vec<u8>,
}

impl Gray {
    pub fn new(width: usize, height: usize, fill: u8) -> Gray {
        Gray { width, height, data: vec![fill; width * height] }
    }
    #[inline]
    pub fn get(&self, x: usize, y: usize) -> u8 {
        self.data[y * self.width + x]
    }
    #[inline]
    pub fn set(&mut self, x: usize, y: usize, v: u8) {
        self.data[y * self.width + x] = v;
    }
    #[inline]
    pub fn get_or(&self, x: i64, y: i64, outside: u8) -> u8 {
        if x < 0 || y < 0 || x as usize >= self.width || y as usize >= self.height {
            outside
        } else {
            self.get(x as usize, y as usize)
        }
    }
    pub fn sample(&self, x: f64, y: f64) -> f64 {
        if !(x.is_finite() && y.is_finite()) {
            return 0.0;
        }
        let (x0, y0) = (x.floor(), y.floor());
        let (fx, fy) = (x - x0, y - y0);
        let (xi, yi) = (x0 as i64, y0 as i64);
        let p = |dx: i64, dy: i64| self.get_or(xi + dx, yi + dy, 0) as f64;
        p(0, 0) * (1.0 - fx) * (1.0 - fy) + p(1, 0) * fx * (1.0 - fy) + p(0, 1) * (1.0 - fx) * fy + p(1, 1) * fx * fy
    }
    pub fn resized(&self, w: usize, h: usize) -> Gray {
        if (w, h) == (self.width, self.height) {
            return self.clone();
        }
        let (sx, sy) = (self.width as f64 / w.max(1) as f64, self.height as f64 / h.max(1) as f64);
        let mut out = Gray::new(w, h, 0);
        for y in 0..h {
            for x in 0..w {
                let (fx, fy) = ((x as f64 + 0.5) * sx - 0.5, (y as f64 + 0.5) * sy - 0.5);
                let fx = fx.clamp(0.0, (self.width.max(1) - 1) as f64);
                let fy = fy.clamp(0.0, (self.height.max(1) - 1) as f64);
                out.set(x, y, self.sample(fx, fy).round().clamp(0.0, 255.0) as u8);
            }
        }
        out
    }
    pub fn rotated_180(&self) -> Gray {
        let mut d = self.data.clone();
        d.reverse();
        Gray { width: self.width, height: self.height, data: d }
    }
    pub fn box_blur(&self, r: usize) -> Gray {
        if r == 0 {
            return self.clone();
        }
        let ii = Integral::new(self);
        let mut out = Gray::new(self.width, self.height, 0);
        let r = r as i64;
        for y in 0..self.height {
            for x in 0..self.width {
                let (xi, yi) = (x as i64, y as i64);
                out.set(x, y, ii.mean(xi - r, yi - r, xi + r, yi + r).round() as u8);
            }
        }
        out
    }
    pub fn mean(&self) -> f64 {
        if self.data.is_empty() {
            return 0.0;
        }
        self.data.iter().map(|&v| v as u64).sum::<u64>() as f64 / self.data.len() as f64
    }
    pub fn to_rgb(&self) -> Rgb {
        Rgb { width: self.width, height: self.height, data: self.data.iter().flat_map(|&v| [v, v, v]).collect() }
    }
    pub fn to_png(&self) -> Vec<u8> {
        encode_png(self.width, self.height, png::ColorType::Grayscale, &self.data)
    }
}

impl Rgb {
    pub fn new(width: usize, height: usize, fill: [u8; 3]) -> Rgb {
        Rgb { width, height, data: fill.iter().copied().cycle().take(width * height * 3).collect() }
    }
    pub fn to_gray(&self) -> Gray {
        let data = self
            .data
            .chunks_exact(3)
            .map(|p| ((p[0] as u32 * 299 + p[1] as u32 * 587 + p[2] as u32 * 114 + 500) / 1000) as u8)
            .collect();
        Gray { width: self.width, height: self.height, data }
    }
    pub fn to_png(&self) -> Vec<u8> {
        encode_png(self.width, self.height, png::ColorType::Rgb, &self.data)
    }
}

fn encode_png(w: usize, h: usize, ct: png::ColorType, data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut e = png::Encoder::new(&mut out, w as u32, h as u32);
        e.set_color(ct);
        e.set_depth(png::BitDepth::Eight);
        let mut wr = e.write_header().expect("png header");
        wr.write_image_data(data).expect("png data");
    }
    out
}

pub fn decode_png(bytes: &[u8]) -> Result<Rgb, String> {
    let mut d = png::Decoder::new(std::io::Cursor::new(bytes));
    d.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut r = d.read_info().map_err(|e| e.to_string())?;
    let size = r.output_buffer_size().ok_or_else(|| "the picture is too large".to_string())?;
    let mut buf = vec![0u8; size];
    let info = r.next_frame(&mut buf).map_err(|e| e.to_string())?;
    let (w, h) = (info.width as usize, info.height as usize);
    let px = w * h;
    let data: Vec<u8> = match info.color_type {
        png::ColorType::Grayscale => buf[..px].iter().flat_map(|&v| [v, v, v]).collect(),
        png::ColorType::GrayscaleAlpha => buf[..px * 2].chunks_exact(2).flat_map(|p| [p[0], p[0], p[0]]).collect(),
        png::ColorType::Rgb => buf[..px * 3].to_vec(),
        png::ColorType::Rgba => buf[..px * 4].chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect(),
        png::ColorType::Indexed => return Err("unexpanded palette picture".into()),
    };
    Ok(Rgb { width: w, height: h, data })
}

pub struct Integral {
    w: usize,
    h: usize,
    s: Vec<u64>,
}

impl Integral {
    pub fn new(g: &Gray) -> Integral {
        let (w, h) = (g.width, g.height);
        let mut s = vec![0u64; (w + 1) * (h + 1)];
        for y in 0..h {
            let mut row = 0u64;
            for x in 0..w {
                row += g.get(x, y) as u64;
                s[(y + 1) * (w + 1) + x + 1] = s[y * (w + 1) + x + 1] + row;
            }
        }
        Integral { w, h, s }
    }
    pub fn mean(&self, x0: i64, y0: i64, x1: i64, y1: i64) -> f64 {
        let cx = |v: i64| v.clamp(0, self.w as i64 - 1) as usize;
        let cy = |v: i64| v.clamp(0, self.h as i64 - 1) as usize;
        let (a, b, c, d) = (cx(x0), cy(y0), cx(x1) + 1, cy(y1) + 1);
        let at = |x: usize, y: usize| self.s[y * (self.w + 1) + x];
        let sum = at(c, d) + at(a, b) - at(a, d) - at(c, b);
        sum as f64 / ((c - a) * (d - b)).max(1) as f64
    }
}

#[derive(Clone, Debug)]
pub struct Lcg(pub u64);

impl Lcg {
    pub fn next_u32(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 33) as u32
    }
    pub fn unit(&mut self) -> f64 {
        self.next_u32() as f64 / 4294967296.0
    }
    pub fn normal(&mut self) -> f64 {
        ((self.unit() + self.unit() + self.unit() + self.unit()) - 2.0) * 1.732
    }
}
