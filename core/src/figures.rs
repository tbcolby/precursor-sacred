//! The ten figures as the strokes that draw them, in order, and the shapes that
//! ink fills. Points are in 1/16 pixels.
//!
//! Everything is built from `fixed::polar` (real sine and cosine) round a middle
//! with a base radius `r`. [`Figure::drawing`] builds a figure once to measure it
//! and then again at the size and place that fill the box.

use precursor_appkit_core::fixed::{isqrt, polar, QUARTER, TURN};

use crate::raster::SUB;
use crate::spiral;

/// A point in 1/16 pixels.
pub type Pt = (i32, i32);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stroke {
    /// Along a ruler.
    Line(Pt, Pt),
    /// With the compass: middle, radius, where it starts, and how far round.
    Arc(Pt, i32, i32, i32),
    /// By hand.
    Free(Vec<Pt>),
}

impl Stroke {
    /// Points along the stroke, near enough to each other to look round.
    pub fn points(&self) -> Vec<Pt> {
        match self {
            Stroke::Line(a, b) => vec![*a, *b],
            Stroke::Arc(c, r, from, sweep) => {
                let n = ((12 + isqrt((*r / SUB).max(1) as u64) as i32 * 8) * sweep.abs() / TURN).max(6);
                (0..=n).map(|k| polar(*c, *r, from + sweep * k / n)).collect()
            }
            Stroke::Free(p) => p.clone(),
        }
    }
}

/// A figure ready to be drawn.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Drawing {
    pub strokes: Vec<Stroke>,
    /// Closed shapes: ink is dark where an odd number of them lie on each other.
    pub shapes: Vec<Vec<Pt>>,
    /// Lines that stay visible in the ink.
    pub lines: Vec<(Pt, Pt)>,
}

impl Drawing {
    fn circle(&mut self, c: Pt, r: i32) {
        let s = Stroke::Arc(c, r, UP, TURN);
        let mut p = s.points();
        p.pop();
        self.shapes.push(p);
        self.strokes.push(s);
    }

    fn line(&mut self, a: Pt, b: Pt) {
        self.strokes.push(Stroke::Line(a, b));
        self.lines.push((a, b));
    }

    /// A closed shape along the ruler.
    fn polygon(&mut self, p: Vec<Pt>) {
        (0..p.len()).for_each(|i| self.strokes.push(Stroke::Line(p[i], p[(i + 1) % p.len()])));
        self.shapes.push(p);
    }

    /// Everything the strokes reach: (left, top, right, bottom).
    pub fn bounds(&self) -> (i32, i32, i32, i32) {
        self.strokes.iter().flat_map(Stroke::points).fold((i32::MAX, i32::MAX, i32::MIN, i32::MIN), |b, p| {
            (b.0.min(p.0), b.1.min(p.1), b.2.max(p.0), b.3.max(p.1))
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Figure {
    SeedOfLife,
    FlowerOfLife,
    MetatronsCube,
    SriYantra,
    VesicaPiscis,
    Torus,
    Hexagram,
    Pentagram,
    GoldenSpiral,
    Enneagram,
}

pub const ALL: [Figure; 10] = [
    Figure::SeedOfLife,
    Figure::FlowerOfLife,
    Figure::MetatronsCube,
    Figure::SriYantra,
    Figure::VesicaPiscis,
    Figure::Torus,
    Figure::Hexagram,
    Figure::Pentagram,
    Figure::GoldenSpiral,
    Figure::Enneagram,
];

/// Angle of `k` out of `n` equal steps, rounded to nearest, so that step `k` and
/// step `n - k` are mirror images.
fn even_angle(k: i32, n: i32) -> i32 { (2 * k * TURN + n).div_euclid(2 * n) }

/// Up is angle 270 degrees on screen (y grows downward).
const UP: i32 = 3 * QUARTER;

impl Figure {
    /// How many there can be of what the figure is made of: fewest, usual, most.
    pub fn range(self) -> (i32, i32, i32) {
        match self {
            Figure::SeedOfLife => (3, 6, 12),
            Figure::FlowerOfLife => (1, 2, 6),
            Figure::MetatronsCube => (1, 2, 3),
            Figure::SriYantra => (0, 2, 3),
            Figure::VesicaPiscis => (2, 2, 7),
            Figure::Torus => (5, 16, 48),
            Figure::Hexagram => (3, 3, 9),
            Figure::Pentagram => (1, 1, 5),
            Figure::GoldenSpiral => (4, 10, 12),
            Figure::Enneagram => (2, 4, 9),
        }
    }

    /// The name as shown, which only the usual one has a right to.
    pub fn name(self, n: i32) -> String {
        let usual = n == self.range().1;
        match self {
            Figure::SeedOfLife if usual => "Seed of Life".into(),
            Figure::SeedOfLife => format!("Seed with {n} petals"),
            Figure::FlowerOfLife if n == 1 => "A flower begins".into(),
            Figure::FlowerOfLife => "Flower of Life".into(),
            Figure::MetatronsCube if usual => "Metatron's Cube".into(),
            Figure::MetatronsCube => "Every line there is".into(),
            Figure::SriYantra => "Sri Yantra".into(),
            Figure::VesicaPiscis if usual => "Vesica Piscis".into(),
            Figure::VesicaPiscis => "A chain of circles".into(),
            Figure::Torus => "Torus".into(),
            Figure::Hexagram if usual => "Hexagram".into(),
            Figure::Hexagram => format!("Star with {} points", 2 * n),
            Figure::Pentagram if usual => "Pentagram".into(),
            Figure::Pentagram => "Star in a star".into(),
            Figure::GoldenSpiral => "Golden Spiral".into(),
            Figure::Enneagram if usual => "Enneagram".into(),
            Figure::Enneagram => format!("Star with {} points", 2 * n + 1),
        }
    }

    /// How it is made, or what is worth knowing about it.
    pub fn note(self, n: i32) -> String {
        match self {
            Figure::SeedOfLife if n == 6 => {
                "One circle, and six on its edge. The compass is never opened or closed: six steps go round exactly.".into()
            }
            Figure::SeedOfLife => format!("One circle, and {n} of the same size on its edge, evenly spread. All of them meet in the middle."),
            Figure::FlowerOfLife => {
                format!("{} circles of one size. Each new one starts where two others cross.", 3 * n * (n + 1) + 1)
            }
            Figure::MetatronsCube => {
                let c = 6 * n + 1;
                format!("{c} circles that just touch, and all {} lines between their middles.", c * (c - 1) / 2)
            }
            Figure::SriYantra => {
                let round = ["", " Eight petals round them.", " Eight petals and sixteen round them.", " Petals round them, and a square with four gates."];
                format!("Nine triangles, four up and five down, woven into 43 small ones.{}", round[n as usize])
            }
            Figure::VesicaPiscis if n == 2 => "Two circles, each through the middle of the other. The line between the crossings is √3 long if the circles are 1.".into(),
            Figure::VesicaPiscis => format!("{n} circles in a row, each through the middle of the next."),
            Figure::Torus => format!("{n} equal circles through one point: a ring seen from above, with no hole left."),
            Figure::Hexagram if n == 3 => "Two triangles in a circle, one up and one down.".into(),
            Figure::Hexagram => format!("{} points on a circle, and lines that always go to the point {} further on.", 2 * n, n - 1),
            Figure::Pentagram if n == 1 => "Every line cuts the others in the golden ratio, 1 to 1.618.".into(),
            Figure::Pentagram => format!("A star leaves a small pentagon in its middle, and there is room for a star in that. {n} deep here; it never ends."),
            Figure::GoldenSpiral => {
                format!("{n} squares, each as long as the last two together, with a quarter circle in each.")
            }
            Figure::Enneagram => format!("{} points on a circle and one line that never lifts, always to the point {n} further on.", 2 * n + 1),
        }
    }

    /// The figure round `c` with base radius `r`.
    fn build(self, n: i32, c: Pt, r: i32) -> Drawing {
        let mut d = Drawing::default();
        match self {
            Figure::SeedOfLife => {
                d.circle(c, r);
                (0..n).for_each(|k| d.circle(polar(c, r, UP + even_angle(k, n)), r));
            }
            Figure::FlowerOfLife => flower_centres(c, r, n).into_iter().for_each(|p| d.circle(p, r)),
            Figure::MetatronsCube => {
                let p = metatron_centres(c, r, n);
                p.iter().for_each(|&p| d.circle(p, r / 2));
                for i in 0..p.len() {
                    (i + 1..p.len()).for_each(|j| d.line(p[i], p[j]));
                }
            }
            Figure::SriYantra => sri_yantra(n, c, r, &mut d),
            Figure::VesicaPiscis => {
                let x = |k: i32| c.0 + (2 * k - (n - 1)) * r / 2;
                (0..n).for_each(|k| d.circle((x(k), c.1), r));
                let h = isqrt(3 * (r as u64).pow(2)) as i32 / 2;
                for k in 0..n - 1 {
                    let mid = (x(k) + x(k + 1)) / 2;
                    d.line((mid, c.1 - h), (mid, c.1 + h));
                }
            }
            Figure::Torus => (0..n).for_each(|k| d.circle(polar(c, r, UP + even_angle(k, n)), r)),
            Figure::Hexagram => {
                d.circle(c, r);
                star(c, r, 2 * n, n - 1, UP).into_iter().for_each(|p| d.polygon(p));
            }
            Figure::Pentagram => {
                d.circle(c, r);
                d.polygon(ngon(c, r, 5, UP));
                let (mut r, mut up) = (r, UP);
                for _ in 0..n {
                    star(c, r, 5, 2, up).into_iter().for_each(|p| d.polygon(p));
                    // The pentagon in the middle is smaller by the golden ratio twice.
                    (r, up) = (((r as i64 * 25033) >> 16) as i32, up + TURN / 2);
                }
            }
            Figure::GoldenSpiral => golden_spiral(n as usize, c, r, &mut d),
            Figure::Enneagram => {
                d.circle(c, r);
                star(c, r, 2 * n + 1, n, UP).into_iter().for_each(|p| d.polygon(p));
            }
        }
        d
    }

    /// The figure as large as it fits into `w` by `h` pixels.
    pub fn drawing(self, n: i32, w: i32, h: i32) -> Drawing {
        const REF: i32 = 4096;
        let b = self.build(n, (0, 0), REF).bounds();
        let (bw, bh) = ((b.2 - b.0) as i64, (b.3 - b.1) as i64);
        let (w1, h1) = (((w - 12) * SUB) as i64, ((h - 12) * SUB) as i64);
        let (num, den) = if w1 * bh < h1 * bw { (w1, bw) } else { (h1, bh) };
        let scale = |v: i32| (v as i64 * num / den) as i32;
        // The middle of a dot, so that left and right are mirror images.
        let c = (w * SUB / 2 - scale((b.0 + b.2) / 2), h * SUB / 2 - scale((b.1 + b.3) / 2));
        self.build(n, c, scale(REF))
    }
}

/// Corners of a shape with `n` equal sides in a circle, the first at `start`.
fn ngon(c: Pt, r: i32, n: i32, start: i32) -> Vec<Pt> { (0..n).map(|k| polar(c, r, start + even_angle(k, n))).collect() }

/// The same corners in the order that draws a star: always `step` further. Some
/// stars are one line, others are made of two or more that are the same.
fn star(c: Pt, r: i32, n: i32, step: i32, start: i32) -> Vec<Vec<Pt>> {
    let p = ngon(c, r, n, start);
    let (mut parts, mut b) = (n, step);
    while b != 0 {
        (parts, b) = (b, parts % b);
    }
    (0..parts).map(|from| (0..n / parts).map(|k| p[((from + k * step) % n) as usize]).collect()).collect()
}

/// Middles of the circles of the flower: rings of a lattice of triangles, each
/// ring gone round once.
fn flower_centres(c: Pt, r: i32, rings: i32) -> Vec<Pt> {
    let axis: Vec<Pt> = (0..6).map(|k| polar((0, 0), r, UP + even_angle(k, 6))).collect();
    let mut out = vec![c];
    for ring in 1..=rings {
        for side in 0..6 {
            let (a, b) = (axis[side], axis[(side + 2) % 6]);
            out.extend((0..ring).map(|k| (c.0 + a.0 * ring + b.0 * k, c.1 + a.1 * ring + b.1 * k)));
        }
    }
    out
}

/// Middles of the circles of Metatron's cube: one, and six in every ring.
fn metatron_centres(c: Pt, r: i32, rings: i32) -> Vec<Pt> {
    let mut out = vec![c];
    for ring in 1..=rings {
        out.extend((0..6).map(|k| polar(c, ring * r, UP + even_angle(k, 6))));
    }
    out
}

/// The Sri Yantra's nine triangles as `(base line, rubbed out, apex)`, in 48ths
/// of the diameter from the top: the traditional rule draws nine level chords
/// at these heights, shortens some of them, and joins each to a point on
/// another. The first five point down, the last four up.
const YANTRA: [(i32, i32, i32); 9] = [
    (6, 3, 27),
    (12, 4, 42),
    (17, 0, 48),
    (20, 16, 36),
    (23, 18, 30),
    (27, 16, 12),
    (30, 0, 0),
    (36, 4, 6),
    (42, 3, 17),
];

/// `outside`: 0 the triangles alone, then 8 petals, 16 petals, and the gates.
fn sri_yantra(outside: i32, c: Pt, r: i32, d: &mut Drawing) {
    d.circle(c, r);
    for (base, cut, apex) in YANTRA {
        let up = base - 24;
        // Half the chord at the base line, less the part rubbed out at each end.
        let chord = isqrt((r as u64).pow(2) - (r as u64 * up.unsigned_abs() as u64 / 24).pow(2)) as i32;
        let half = chord - r * cut / 24;
        let y = |n: i32| c.1 - r + r * n / 24;
        d.polygon(vec![(c.0 - half, y(base)), (c.0 + half, y(base)), (c.0, y(apex))]);
    }
    d.circle(c, (r / 40).max(SUB));
    let part = |percent: i32| r * percent / 100;
    if outside >= 1 {
        petals(8, c, part(103), part(142), d);
        d.circle(c, part(146));
    }
    if outside >= 2 {
        petals(16, c, part(149), part(181), d);
        d.circle(c, part(185));
    }
    if outside >= 3 {
        // One side of the square with its gate; the others are the same, turned.
        let side = [(-190, -190), (-32, -190), (-32, -200), (-52, -200), (-52, -211), (52, -211), (52, -200), (32, -200), (32, -190)];
        let mut p = Vec::new();
        for turn in 0..4 {
            p.extend(side.iter().map(|&(x, y)| {
                let (x, y) = [(x, y), (-y, x), (-x, -y), (y, -x)][turn];
                (c.0 + part(x), c.1 + part(y))
            }));
        }
        d.polygon(p);
    }
}

/// `n` pointed petals between two circles.
fn petals(n: i32, c: Pt, inner: i32, outer: i32, d: &mut Drawing) {
    /// How far out and how far to the side, in 64ths, from the foot to the tip.
    const EDGE: [(i32, i32); 9] = [(0, 20), (7, 27), (16, 31), (26, 30), (35, 25), (43, 17), (50, 10), (57, 4), (64, 0)];
    for k in 0..n {
        let mid = UP + even_angle(k, n);
        let at = |&(out, side): &(i32, i32), s: i32| polar(c, inner + (outer - inner) * out / 64, mid + s * side * TURN / n / 64);
        let mut p: Vec<Pt> = EDGE.iter().map(|e| at(e, -1)).collect();
        p.extend(EDGE.iter().rev().skip(1).map(|e| at(e, 1)));
        d.strokes.push(Stroke::Free(p.clone()));
        // Along the inner circle back to the start, not straight across.
        p.extend((-4..=4).rev().map(|j| polar(c, inner, mid + j * 5 * TURN / n / 64)));
        d.shapes.push(p);
    }
}

fn golden_spiral(n: usize, c: Pt, r: i32, d: &mut Drawing) {
    let (squares, arcs) = spiral::layout(n);
    let (x0, y0, x1, y1) = spiral::bounds(&squares);
    let long = (x1 - x0).max(y1 - y0);
    // The long side goes down the (upright) screen.
    let turned = x1 - x0 > y1 - y0;
    let to = |(x, y): (i64, i64)| -> Pt {
        let at = |v: i64, a: i64, b: i64| ((2 * v - a - b) * r as i64 / long) as i32;
        let (x, y) = (at(x, x0, x1), at(y, y0, y1));
        if turned { (c.0 + y, c.1 + x) } else { (c.0 + x, c.1 + y) }
    };
    for (q, a) in squares.iter().zip(&arcs) {
        let k = [(q.x, q.y), (q.x + q.s, q.y), (q.x + q.s, q.y + q.s), (q.x, q.y + q.s)].map(to);
        (0..4).for_each(|i| d.line(k[i], k[(i + 1) % 4]));
        // The quarter circle, by the angles of its ends as they are on the screen.
        let (m, from, end) = (to(a.center), to(a.start), to(a.end));
        let angle = |p: Pt| match ((p.0 - m.0).signum(), (p.1 - m.1).signum()) {
            (1, 0) => 0,
            (0, 1) => QUARTER,
            (-1, 0) => 2 * QUARTER,
            _ => 3 * QUARTER,
        };
        let sweep = if (angle(end) - angle(from)).rem_euclid(TURN) == QUARTER { QUARTER } else { -QUARTER };
        let arc = Stroke::Arc(m, (2 * a.s * r as i64 / long) as i32, angle(from), sweep);
        let mut slice = arc.points();
        slice.push(m);
        d.shapes.push(slice);
        d.strokes.push(arc);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn every() -> impl Iterator<Item = (Figure, i32)> { ALL.into_iter().flat_map(|f| (f.range().0..=f.range().2).map(move |n| (f, n))) }

    fn d(p: Pt, q: Pt) -> f64 { (((p.0 - q.0).pow(2) + (p.1 - q.1).pow(2)) as f64).sqrt() }

    fn circles(v: &Drawing) -> Vec<(Pt, i32)> {
        v.strokes.iter().filter_map(|p| if let Stroke::Arc(c, r, _, TURN) = *p { Some((c, r)) } else { None }).collect()
    }

    #[test]
    fn every_figure_fits_fills_and_is_centred() {
        for (w, h) in [(336, 411), (200, 180)] {
            for (f, n) in every() {
                let b = f.drawing(n, w, h).bounds();
                assert!(b.0 >= 0 && b.1 >= 0 && b.2 <= w * SUB && b.3 <= h * SUB, "{f:?} {n}: {b:?}");
                assert!(b.2 - b.0 >= (w - 15) * SUB || b.3 - b.1 >= (h - 15) * SUB, "{f:?} {n} is small: {b:?}");
                assert!((b.0 + b.2 - w * SUB).abs() <= 20 && (b.1 + b.3 - h * SUB).abs() <= 20, "{f:?} {n} is off centre: {b:?}");
            }
        }
    }

    #[test]
    fn left_and_right_are_mirror_images() {
        for (f, n) in every().filter(|(f, _)| *f != Figure::GoldenSpiral) {
            let v = f.build(n, (0, 0), 2400);
            let pts: Vec<Pt> = v.shapes.iter().flatten().copied().collect();
            for p in &pts {
                assert!(pts.iter().any(|q| (q.0 + p.0).abs() <= 20 && (q.1 - p.1).abs() <= 20), "{f:?} {n}: {p:?} has no other side");
            }
        }
    }

    /// Audit: three of the seven Seed of Life centres sat on the centre.
    #[test]
    fn seed_circles_pass_through_the_middle() {
        for n in 3..=12 {
            let cs = circles(&Figure::SeedOfLife.build(n, (0, 0), 1600));
            assert_eq!(cs.len(), n as usize + 1);
            for (i, a) in cs.iter().enumerate().skip(1) {
                assert!((d(a.0, (0, 0)) - 1600.0).abs() <= 2.0 && a.1 == 1600);
                assert!(cs[i + 1..].iter().all(|b| d(a.0, b.0) > 400.0));
            }
        }
    }

    #[test]
    fn flower_centres_are_a_lattice() {
        for rings in 1..=6 {
            let p = flower_centres((0, 0), 1000, rings);
            assert_eq!(p.len() as i32, 3 * rings * (rings + 1) + 1);
            for (i, a) in p.iter().enumerate() {
                let near = p.iter().enumerate().filter(|&(j, b)| j != i && (d(*a, *b) - 1000.0).abs() < 20.0).count();
                assert!((3..=6).contains(&near), "{rings}: {near} neighbours");
                assert!(p.iter().enumerate().all(|(j, b)| j == i || d(*a, *b) > 980.0));
            }
        }
    }

    /// Audit: the circles overlapped; they must touch.
    #[test]
    fn metatron_circles_touch_and_every_line_is_there() {
        for (n, lines) in [(1, 21), (2, 78), (3, 171)] {
            let v = Figure::MetatronsCube.build(n, (0, 0), 1200);
            let cs = circles(&v);
            assert_eq!((cs.len() as i32, v.lines.len()), (6 * n + 1, lines));
            for k in 0..6 {
                assert!((d(cs[1 + k].0, cs[0].0) - (2 * cs[0].1) as f64).abs() <= 3.0);
            }
        }
    }

    #[test]
    fn vesica_circles_pass_through_each_others_middles() {
        for n in 2..=7 {
            let v = Figure::VesicaPiscis.build(n, (0, 0), 1600);
            let cs = circles(&v);
            assert!(cs.windows(2).all(|w| (d(w[0].0, w[1].0) - 1600.0).abs() <= 1.0));
            for (k, (a, b)) in v.lines.iter().enumerate() {
                assert!([a, b].iter().all(|&&p| (d(p, cs[k].0) - 1600.0).abs() <= 3.0 && (d(p, cs[k + 1].0) - 1600.0).abs() <= 3.0));
            }
        }
    }

    #[test]
    fn stars_go_through_every_point_once() {
        for m in 5..=19 {
            let parts = star((0, 0), 1600, m, (m - 1) / 2, UP);
            assert_eq!(parts.len(), if m % 4 == 2 { 2 } else { 1 }, "{m}");
            let mut p: Vec<Pt> = parts.into_iter().flatten().collect();
            assert!(p.iter().all(|&q| (d(q, (0, 0)) - 1600.0).abs() <= 2.0));
            assert_eq!(p[0], (0, -1600));
            p.sort_unstable();
            p.dedup();
            assert_eq!(p.len() as i32, m);
        }
    }

    /// The next star stands in the pentagon that the last one leaves.
    #[test]
    fn stars_in_stars_touch() {
        let v = Figure::Pentagram.build(2, (0, 0), 3000);
        let (outer, inner) = (&v.shapes[2], &v.shapes[3]);
        for &p in inner {
            // On a line of the outer star: the area of the triangle is next to nothing.
            let on = (0..5).any(|i| {
                let (a, b) = (outer[i], outer[(i + 1) % 5]);
                let area = ((b.0 - a.0) as f64 * (p.1 - a.1) as f64 - (b.1 - a.1) as f64 * (p.0 - a.0) as f64).abs();
                area / d(a, b) < 12.0
            });
            assert!(on, "{p:?} is not on a line of the star");
        }
    }

    #[test]
    fn sri_yantra_has_four_triangles_up_and_five_down_inside_the_circle() {
        let v = Figure::SriYantra.build(3, (0, 0), 1600);
        let t = &v.shapes[1..10];
        let up = t.iter().filter(|t| t[2].1 < t[0].1).count();
        assert_eq!(up, 4);
        assert!(t.iter().flatten().all(|&p| d(p, (0, 0)) <= 1603.0));
        // Two triangles touch the circle with all three corners.
        assert_eq!(t.iter().filter(|t| t.iter().all(|&p| (d(p, (0, 0)) - 1600.0).abs() <= 3.0)).count(), 2);
        assert_eq!(v.shapes.len(), 1 + 9 + 1 + 8 + 1 + 16 + 1 + 1);
    }

    #[test]
    fn spiral_goes_on_without_a_gap_and_is_upright() {
        for n in 4..=12 {
            let v = Figure::GoldenSpiral.build(n, (0, 0), 3200);
            let b = v.bounds();
            assert!(b.3 - b.1 > b.2 - b.0, "{n}");
            let arcs: Vec<Vec<Pt>> = v.strokes.iter().filter(|s| matches!(s, Stroke::Arc(..))).map(Stroke::points).collect();
            assert_eq!(arcs.len(), n as usize);
            for w in arcs.windows(2) {
                assert!(d(*w[0].last().unwrap(), w[1][0]) <= 3.0, "{n}: a gap");
            }
        }
    }

    #[test]
    fn every_one_has_a_name_and_a_note() {
        for (f, n) in every() {
            assert!((4..=24).contains(&f.name(n).len()), "{}", f.name(n));
            assert!((30..=125).contains(&f.note(n).len()), "{} {}", f.note(n), f.note(n).len());
        }
    }
}
