//! Which figure, how far it is drawn, and what the keys do.

use precursor_appkit_core::fixed::isqrt;
use precursor_appkit_core::keys::Key;

use crate::figures::{Drawing, Figure, Pt, ALL};
use crate::raster::{Raster, SUB};
use crate::tools;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Stay,
    Leave,
}

/// How far the ink gets in a step, in pixels.
const SPREAD: i32 = 14;
/// Steps a finished figure is looked at before the next one comes, steps without
/// a key before the words go, and before everything rests.
const LOOK: u32 = 70;
const QUIET: u32 = 110;
const REST: u32 = 9000;

pub struct Model {
    at: usize,
    /// How many circles, points, rings: what [`Figure::range`] counts.
    n: i32,
    /// The part of the picture that is free of words.
    fit: (i32, i32),
    drawing: Drawing,
    /// Length of all strokes together, in pixels, and of what is drawn.
    total: i64,
    drawn: i64,
    /// Steps of drawing so far, and how many there will be.
    steps: i64,
    needed: i64,
    /// The stroke being drawn, its points, the next point, and where the pen is.
    stroke: usize,
    points: Vec<Pt>,
    next: usize,
    pen: Pt,
    lines: Raster,
    ink: Raster,
    /// How far the ink has got.
    wet: i32,
    pub inked: bool,
    pub held: bool,
    quiet: u32,
    looked: u32,
}

fn length(p: &[Pt]) -> i64 { p.windows(2).map(|w| apart(w[0], w[1])).sum() }

/// In 1/16 pixels.
fn apart(a: Pt, b: Pt) -> i64 {
    let (x, y) = ((b.0 - a.0) as i64, (b.1 - a.1) as i64);
    isqrt((x * x + y * y) as u64) as i64
}

impl Model {
    /// A picture of `w` by `h` pixels, of which the upper `fit` are free of words.
    pub fn new(w: i32, h: i32, fit: i32) -> Self {
        let blank = Raster::new(w.max(1) as usize, h.max(1) as usize);
        let mut m = Self {
            at: 0,
            n: 0,
            fit: (w.max(40), fit.max(40)),
            drawing: Drawing::default(),
            total: 0,
            drawn: 0,
            steps: 0,
            needed: 1,
            stroke: 0,
            points: Vec::new(),
            next: 0,
            pen: (0, 0),
            lines: blank.clone(),
            ink: blank,
            wet: 0,
            inked: true,
            held: false,
            quiet: 0,
            looked: 0,
        };
        m.open(0);
        m
    }

    pub fn figure(&self) -> Figure { ALL[self.at] }
    /// Which of the ten.
    pub fn number(&self) -> usize { self.at }
    pub fn name(&self) -> String { self.figure().name(self.n) }
    pub fn note(&self) -> String { self.figure().note(self.n) }

    /// Are all lines drawn?
    pub fn done(&self) -> bool { self.stroke >= self.drawing.strokes.len() }

    fn dry(&self) -> bool { !self.inked || self.wet >= self.reach() }

    /// From the middle to beyond the corners.
    fn reach(&self) -> i32 { (self.fit.0 + self.fit.1) / 2 }

    /// Is the hand still moving?
    pub fn busy(&self) -> bool { !self.done() || !self.dry() }

    pub fn animating(&self) -> bool { (!self.held || self.words()) && self.quiet < REST }

    /// Show the words along the bottom? They go when nobody has pressed a key for a while.
    pub fn words(&self) -> bool { self.quiet < QUIET }

    fn open(&mut self, at: usize) {
        self.at = at;
        self.n = self.figure().range().1;
        self.begin();
    }

    /// A clean sheet.
    fn begin(&mut self) {
        self.drawing = self.figure().drawing(self.n, self.fit.0, self.fit.1);
        self.total = self.drawing.strokes.iter().map(|s| length(&s.points())).sum::<i64>().max(1);
        // Six to thirteen seconds, by how much there is to draw.
        self.needed = (55 + self.total / SUB as i64 / 150).min(130);
        (self.drawn, self.steps, self.stroke, self.next, self.wet, self.looked) = (0, 0, 0, 0, 0, 0);
        self.lines.clear();
        self.ink.clear();
        self.drawing.shapes.iter().for_each(|s| self.ink.shape(s));
        self.ink.fill();
        if !self.drawing.lines.is_empty() {
            let mut lines = Raster::new(self.ink.width(), self.ink.height());
            self.drawing.lines.iter().for_each(|&(a, b)| lines.line(a, b, true));
            self.ink.flip(&lines);
        }
        self.pick_up();
    }

    /// Get ready for the stroke that comes next.
    fn pick_up(&mut self) {
        self.next = 1;
        self.points = self.drawing.strokes.get(self.stroke).map_or(Vec::new(), |s| s.points());
        self.pen = self.points.first().copied().unwrap_or(self.pen);
    }

    /// Draw until `goal` (in 1/16 pixels of all there is).
    fn draw_to(&mut self, goal: i64) {
        while self.drawn < goal && !self.done() {
            let to = self.points[self.next];
            let (whole, left) = (apart(self.pen, to), goal - self.drawn);
            if whole > left {
                // Part of the way: the line stays straight because it is drawn again when it is complete.
                let part = |a: i32, b: i32| a + ((b - a) as i64 * left / whole) as i32;
                self.pen = (part(self.pen.0, to.0), part(self.pen.1, to.1));
                self.drawn = goal;
                return;
            }
            self.lines.line(self.points[self.next - 1], to, true);
            self.drawn += whole;
            self.pen = to;
            self.next += 1;
            if self.next >= self.points.len() {
                self.stroke += 1;
                self.pick_up();
            }
        }
    }

    /// One step.
    pub fn tick(&mut self) {
        if !self.animating() {
            return;
        }
        self.quiet = self.quiet.saturating_add(1);
        if self.held {
            return;
        }
        if !self.done() {
            // Slowly at first, to be understood, and then faster and faster.
            self.steps += 1;
            let goal = self.total * self.steps * (self.steps + 12) / (self.needed * (self.needed + 12));
            self.draw_to(if self.steps >= self.needed { i64::MAX } else { goal });
        } else if !self.dry() {
            self.wet += SPREAD;
        } else {
            self.looked += 1;
            if self.looked >= LOOK && self.quiet >= LOOK {
                self.open((self.at + 1) % ALL.len());
            }
        }
    }

    /// Draw everything there is at once.
    fn finish(&mut self) {
        self.draw_to(i64::MAX);
        self.wet = self.reach();
    }

    pub fn render(&self, out: &mut Raster) {
        out.clone_from(&self.lines);
        if self.done() {
            if self.inked && self.wet > 0 {
                out.take_round(&self.ink, (self.fit.0 / 2, self.fit.1 / 2), self.wet);
            }
            return;
        }
        let stroke = &self.drawing.strokes[self.stroke];
        out.line(self.points[self.next - 1], self.pen, true);
        // When it goes so fast that nobody could follow the tools, leave them out.
        let speed = self.total * 2 * self.steps / (self.needed * self.needed);
        if length(&self.points) > speed * 2 {
            tools::draw(stroke, self.pen, out);
        }
    }

    pub fn on_key(&mut self, key: Key) -> Outcome {
        let asleep = self.quiet >= REST;
        self.quiet = 0;
        if asleep && !key.is_back() {
            return Outcome::Stay;
        }
        let (least, _, most) = self.figure().range();
        match key {
            Key::Right => self.open((self.at + 1) % ALL.len()),
            Key::Left => self.open((self.at + ALL.len() - 1) % ALL.len()),
            // At once, because somebody who changes the number wants to compare.
            Key::Up | Key::Down => {
                let n = (self.n + if key == Key::Up { 1 } else { -1 }).clamp(least, most);
                if n != self.n {
                    self.n = n;
                    self.begin();
                }
                self.finish();
            }
            Key::Enter => {
                self.held = false;
                if self.busy() { self.finish() } else { self.begin() }
            }
            Key::Char(' ') => self.held = !self.held,
            Key::Char('f' | 'F') => {
                self.inked = !self.inked;
                self.wet = if self.done() { self.reach() } else { 0 };
            }
            k if k.is_back() => return Outcome::Leave,
            _ => {}
        }
        Outcome::Stay
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model() -> (Model, Raster) { (Model::new(336, 503, 411), Raster::new(336, 503)) }

    fn dark(r: &Raster) -> usize { (0..r.height()).map(|y| r.runs(y).map(|(_, n)| n).sum::<usize>()).sum() }

    #[test]
    fn it_draws_inks_and_goes_on_to_the_next() {
        let (mut m, mut r) = model();
        for k in 0..ALL.len() {
            assert_eq!(m.number(), k);
            let mut steps = 0;
            while m.busy() {
                m.tick();
                m.render(&mut r);
                steps += 1;
                assert!(dark(&r) > 0 && steps < 200, "{}", m.name());
            }
            assert!(steps > 50, "{} in {steps}", m.name());
            assert_eq!(r, m.ink, "{}", m.name());
            while m.number() == k {
                m.tick();
            }
        }
        assert_eq!(m.number(), 0, "round again");
        (0..10_000).for_each(|_| m.tick());
        assert!(!m.animating());
        let k = m.number();
        m.on_key(Key::Right);
        assert_eq!(m.number(), k, "the first key only wakes it");
        assert!(m.animating());
    }

    /// Drawn in small steps or all at once, the lines are the same.
    #[test]
    fn slow_or_at_once_is_the_same() {
        for k in 0..ALL.len() {
            let (mut a, _) = model();
            let (mut b, _) = model();
            a.open(k);
            b.open(k);
            while !a.done() {
                a.tick();
            }
            b.finish();
            assert_eq!(a.lines, b.lines, "{}", a.name());
        }
    }

    #[test]
    fn every_number_of_every_figure_is_a_picture() {
        let (mut m, mut r) = model();
        for k in 0..ALL.len() {
            m.open(k);
            (0..60).for_each(|_| _ = m.on_key(Key::Down));
            let (least, _, most) = m.figure().range();
            let mut before = Raster::default();
            for n in least..=most {
                assert_eq!(m.n, n);
                assert!(!m.busy(), "no waiting");
                m.render(&mut r);
                assert!(dark(&r) > 8000, "{} {n}: {}", m.name(), dark(&r));
                assert!((411..503).all(|y| r.runs(y).next().is_none()));
                assert_ne!(r, before);
                before.clone_from(&r);
                m.on_key(Key::Up);
            }
            assert_eq!(m.n, most);
        }
    }

    #[test]
    fn keys() {
        let (mut m, mut r) = model();
        (0..20).for_each(|_| m.tick());
        m.on_key(Key::Char(' '));
        let pen = m.pen;
        m.tick();
        assert_eq!(m.pen, pen, "held");
        (0..200).for_each(|_| m.tick());
        assert!(!m.words() && !m.animating());
        m.on_key(Key::Enter);
        assert!(!m.busy() && !m.held);
        m.render(&mut r);
        let ink = dark(&r);
        m.on_key(Key::Char('f'));
        m.render(&mut r);
        assert!(dark(&r) < ink / 3);
        m.on_key(Key::Enter);
        assert!(m.busy());
        m.on_key(Key::Left);
        assert_eq!(m.figure(), Figure::Enneagram);
        assert_eq!(m.on_key(Key::Backspace), Outcome::Leave);
        assert_eq!(m.on_key(Key::F(4)), Outcome::Leave);
    }
}
