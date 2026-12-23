//! A one-bit picture filled by parity: a dot is dark when an odd number of
//! shapes cover it.
//!
//! Every edge flips one bit in each row it crosses, and one sweep along the rows
//! turns those marks into filled shapes, however many there are.

use precursor_appkit_core::fixed::isqrt;

/// Units per pixel of the points given to [`Raster::edge`].
pub const SUB: i32 = 16;

/// Dots by rows, 32 to a word, the first in the lowest bit.
#[derive(Default, Clone, PartialEq, Eq, Debug)]
pub struct Raster {
    w: usize,
    h: usize,
    stride: usize,
    bits: Vec<u32>,
}

impl Raster {
    pub fn new(w: usize, h: usize) -> Self {
        let stride = w.div_ceil(32);
        Self { w, h, stride, bits: vec![0; stride * h] }
    }

    pub fn width(&self) -> usize { self.w }
    pub fn height(&self) -> usize { self.h }
    pub fn clear(&mut self) { self.bits.fill(0); }
    pub fn dot(&self, x: usize, y: usize) -> bool { self.bits[y * self.stride + x / 32] >> (x % 32) & 1 == 1 }

    /// How dark each block is, in 1/256: 32 dots across, `down` blocks down.
    pub fn darkness(&self, down: usize) -> Vec<u32> {
        let rows = (self.h / down).max(1);
        let mut dark = Vec::with_capacity(self.stride * down);
        for band in self.bits.chunks_exact(rows * self.stride).take(down) {
            for x in 0..self.stride {
                let n: u32 = band.iter().skip(x).step_by(self.stride).map(|v| v.count_ones()).sum();
                dark.push(n * 8 / rows as u32);
            }
        }
        dark
    }

    /// Mark one edge of a closed shape, in 1/16 pixels. Points may lie outside.
    pub fn edge(&mut self, a: (i32, i32), b: (i32, i32)) {
        let (a, b) = if a.1 <= b.1 { (a, b) } else { (b, a) };
        // The rows whose middle is between the ends: the lower end counts, the upper doesn't.
        let first = |y: i32| (y + SUB / 2 - 1).div_euclid(SUB).clamp(0, self.h as i32);
        let (y0, y1) = (first(a.1), first(b.1));
        if y0 >= y1 {
            return;
        }
        let slope = ((b.0 - a.0) << 14) / (b.1 - a.1);
        let mut x = (y0 * SUB + SUB / 2 - a.1) * slope;
        // The first pixel whose middle is at or right of the edge.
        let left = a.0 + SUB / 2 - 1;
        let mut row = y0 as usize * self.stride;
        for _ in y0..y1 {
            let px = ((left + (x >> 14)) >> 4).max(0) as usize;
            if px < self.w {
                self.bits[row + px / 32] ^= 1 << (px % 32);
            }
            x += slope * SUB;
            row += self.stride;
        }
    }

    /// Mark a closed shape.
    pub fn shape(&mut self, points: &[(i32, i32)]) {
        let mut from = points[points.len() - 1];
        for &p in points {
            self.edge(from, p);
            from = p;
        }
    }

    /// Turn the marks into filled shapes.
    pub fn fill(&mut self) {
        let last = if self.w % 32 == 0 { !0 } else { (1 << (self.w % 32)) - 1 };
        for row in self.bits.chunks_exact_mut(self.stride) {
            let mut carry = 0u32;
            for v in row.iter_mut() {
                *v ^= *v << 1;
                *v ^= *v << 2;
                *v ^= *v << 4;
                *v ^= *v << 8;
                *v ^= *v << 16;
                *v ^= carry;
                carry = ((*v as i32) >> 31) as u32;
            }
            row[self.stride - 1] &= last;
        }
    }

    /// Paint a four-sided patch, corners in order, in 1/16 pixels.
    pub fn patch(&mut self, p: [(i32, i32); 4], dark: bool) {
        let (top, bottom) = p.iter().fold((i32::MAX, i32::MIN), |(t, b), q| (t.min(q.1), b.max(q.1)));
        // Rows and dots whose middle is inside.
        let first = |v: i32| (v + SUB / 2 - 1).div_euclid(SUB);
        for y in first(top).max(0)..first(bottom).min(self.h as i32) {
            let at = y * SUB + SUB / 2;
            let (mut l, mut r) = (i32::MAX, i32::MIN);
            for i in 0..4 {
                let (a, b) = (p[i], p[(i + 1) % 4]);
                if (a.1 <= at) != (b.1 <= at) {
                    let x = a.0 + (b.0 - a.0) * (at - a.1) / (b.1 - a.1);
                    (l, r) = (l.min(x), r.max(x));
                }
            }
            if l < r {
                self.span(first(l).max(0), first(r).min(self.w as i32), y as usize, dark);
            }
        }
    }

    /// Paint the dots `x0..x1` of row `y`.
    fn span(&mut self, x0: i32, x1: i32, y: usize, dark: bool) {
        let mut x = x0;
        while x < x1 {
            let (at, n) = (x % 32, (32 - x % 32).min(x1 - x));
            let m = (!0u32 >> (32 - n)) << at;
            let v = &mut self.bits[y * self.stride + x as usize / 32];
            *v = if dark { *v | m } else { *v & !m };
            x += n;
        }
    }

    /// Flip what `over` covers.
    pub fn flip(&mut self, over: &Raster) {
        self.bits.iter_mut().zip(&over.bits).for_each(|(a, b)| *a ^= b);
    }

    /// Take the dots of `other` that are less than `r` pixels from `c`.
    pub fn take_round(&mut self, other: &Raster, c: (i32, i32), r: i32) {
        for y in (c.1 - r).max(0)..(c.1 + r + 1).min(self.h as i32) {
            let half = isqrt((r * r - (y - c.1) * (y - c.1)) as u64) as i32;
            let (x0, x1) = ((c.0 - half).max(0), (c.0 + half + 1).min(self.w as i32));
            let row = y as usize * self.stride;
            for i in 0..self.stride {
                // The part of this word between the ends.
                let at = i as i32 * 32;
                let (from, to) = ((x0 - at).clamp(0, 32), (x1 - at).clamp(0, 32));
                if from < to {
                    let m = (!0u32 >> (32 - (to - from))) << from;
                    let v = &mut self.bits[row + i];
                    *v = (*v & !m) | (other.bits[row + i] & m);
                }
            }
        }
    }

    /// A line of dots, dark or light, between points in 1/16 pixels.
    pub fn line(&mut self, a: (i32, i32), b: (i32, i32), dark: bool) {
        let px = |p: (i32, i32)| (p.0.div_euclid(SUB), p.1.div_euclid(SUB));
        // The same dots whichever end comes first.
        let (a, b) = if px(a) <= px(b) { (px(a), px(b)) } else { (px(b), px(a)) };
        let (w, h) = (self.w as i32, self.h as i32);
        if a.0.max(b.0) < 0 || a.1.max(b.1) < 0 || a.0.min(b.0) >= w || a.1.min(b.1) >= h {
            return;
        }
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let n = dx.abs().max(dy.abs()).max(1);
        let (sx, sy) = ((dx << 15) / n, (dy << 15) / n);
        let (mut x, mut y) = ((a.0 << 15) + (1 << 14), (a.1 << 15) + (1 << 14));
        for _ in 0..=n {
            let (cx, cy) = (x >> 15, y >> 15);
            if cx >= 0 && cy >= 0 && cx < w && cy < h {
                let (i, m) = (cy as usize * self.stride + cx as usize / 32, 1 << (cx % 32));
                if dark {
                    self.bits[i] |= m
                } else {
                    self.bits[i] &= !m
                }
            }
            x += sx;
            y += sy;
        }
    }

    /// Runs `(x, length)` of row `y` that are dark (or light) here and weren't in `old`.
    pub fn new_runs<'a>(&'a self, old: &'a Raster, y: usize, dark: bool) -> Runs<impl Fn(usize) -> u32 + 'a> {
        let same = old.bits.len() == self.bits.len();
        let flip = if dark { 0 } else { !0 };
        let at = y * self.stride;
        let word = move |i: usize| {
            let was = if same { old.bits[at + i] } else { 0 };
            (self.bits[at + i] ^ flip) & (self.bits[at + i] ^ was)
        };
        Runs { word, stride: self.stride, x: 0 }
    }

    /// Dark runs of row `y`.
    pub fn runs(&self, y: usize) -> Runs<impl Fn(usize) -> u32 + '_> {
        Runs { word: move |i| self.bits[y * self.stride + i], stride: self.stride, x: 0 }
    }
}

/// Runs of set bits in a row of words, as `(x, length)`.
pub struct Runs<F> {
    word: F,
    stride: usize,
    x: usize,
}

impl<F: Fn(usize) -> u32> Runs<F> {
    fn seek(&self, x: usize, flip: u32) -> usize {
        let (mut i, mut keep) = (x / 32, !0u32 << (x % 32));
        while i < self.stride {
            let v = ((self.word)(i) ^ flip) & keep;
            if v != 0 {
                return i * 32 + v.trailing_zeros() as usize;
            }
            (i, keep) = (i + 1, !0);
        }
        self.stride * 32
    }
}

impl<F: Fn(usize) -> u32> Iterator for Runs<F> {
    type Item = (usize, usize);

    fn next(&mut self) -> Option<(usize, usize)> {
        let start = self.seek(self.x, 0);
        if start >= self.stride * 32 {
            return None;
        }
        self.x = self.seek(start, !0);
        Some((start, self.x - start))
    }
}
