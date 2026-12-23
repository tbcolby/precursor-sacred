//! Sacred Geometry shell: keys -> core operations, and drawing: the figure over the
//! whole screen, and words along the bottom while somebody is there to read them.

use gam::menu::{PixelColor, Point};
use gam::GlyphStyle;
use precursor_appkit::keys::Key;
use precursor_appkit::screen::{Screen, MARGIN};
use sacred_core::calm::Calm;
use sacred_core::figures::ALL;
use sacred_core::model::{Model, Outcome};
use sacred_core::raster::Raster;

/// Height of the words along the bottom.
const WORDS: isize = 92;

#[derive(PartialEq, Eq)]
pub enum Action {
    Stay,
    Leave,
}

pub struct App {
    screen: Screen,
    model: Model,
    picture: Raster,
    /// The picture as it is on the screen, and how many rows of it.
    shown: Raster,
    shown_rows: isize,
    clock: ticktimer_server::Ticktimer,
    calm: Calm,
    /// A picture waits because showing it now would flash.
    waiting: bool,
    /// The figure the words speak of, and whether it was being drawn.
    told: (usize, bool),
}

impl App {
    pub fn new(screen: Screen) -> Self {
        let size = screen.size();
        let model = Model::new(size.x as i32, size.y as i32, (size.y - WORDS) as i32);
        let picture = Raster::new(size.x as usize, size.y as usize);
        Self {
            screen,
            model,
            picture,
            shown: Raster::default(),
            shown_rows: 0,
            clock: ticktimer_server::Ticktimer::new().unwrap(),
            calm: Calm::default(),
            waiting: false,
            told: (0, false),
        }
    }

    pub fn screen(&self) -> &Screen { &self.screen }

    /// The pump runs only while something moves.
    pub fn animating(&self) -> bool { self.waiting || self.model.animating() }

    pub fn on_key(&mut self, key: Key) -> Action {
        match self.model.on_key(key) {
            Outcome::Leave => Action::Leave,
            Outcome::Stay => Action::Stay,
        }
    }

    pub fn on_foreground(&mut self) {
        self.screen.refresh_size();
        self.draw();
    }

    pub fn on_tick(&mut self) {
        if self.model.animating() {
            self.model.tick();
        }
        if self.rows() == self.shown_rows && self.told_now() == self.told {
            self.draw_changes();
        } else {
            self.draw();
        }
    }

    /// Work out the picture. If it would make the screen flash, the last one stays for now.
    fn render(&mut self) {
        self.model.render(&mut self.picture);
        let first = self.shown.width() != self.picture.width();
        self.waiting = !self.calm.allow(&self.picture, self.clock.elapsed_ms()) && !first;
        if self.waiting {
            self.picture.clone_from(&self.shown);
        }
    }

    fn told_now(&self) -> (usize, bool) { (self.model.number(), self.model.busy()) }

    /// Rows of the picture that can be seen.
    fn rows(&self) -> isize { self.screen.size().y - if self.model.words() { WORDS } else { 0 } }

    /// Runs of dots in row `y` as rectangles.
    fn run(y: usize) -> impl Fn((usize, usize)) -> (Point, Point) {
        move |(x, n)| (Point::new(x as isize, y as isize), Point::new((x + n) as isize - 1, y as isize))
    }

    pub fn draw(&mut self) {
        self.screen.clear();
        self.render();
        let rows = self.rows();
        for y in 0..(rows as usize).min(self.picture.height()) {
            self.screen.fill_rects(self.picture.runs(y).map(Self::run(y)), PixelColor::Dark);
        }
        if self.model.words() {
            self.draw_words(rows);
        }
        self.screen.flush();
        self.shown.clone_from(&self.picture);
        self.shown_rows = rows;
        self.told = self.told_now();
    }

    /// Only what is different from the last frame.
    fn draw_changes(&mut self) {
        self.render();
        for y in 0..(self.shown_rows as usize).min(self.picture.height()) {
            for (dark, ink) in [(false, PixelColor::Light), (true, PixelColor::Dark)] {
                self.screen.fill_rects(self.picture.new_runs(&self.shown, y, dark).map(Self::run(y)), ink);
            }
        }
        self.screen.flush();
        self.shown.clone_from(&self.picture);
    }

    fn draw_words(&self, top: isize) {
        let (size, m) = (self.screen.size(), &self.model);
        self.screen.line(Point::new(0, top), Point::new(size.x - 1, top));
        let line = |y: isize, text: &str| {
            let (tl, br) = (Point::new(MARGIN, top + y), Point::new(size.x - MARGIN, top + y + 17));
            self.screen.text_in(tl, br, GlyphStyle::Small, text);
        };
        self.screen.text_in(Point::new(MARGIN, top + 4), Point::new(230, top + 22), GlyphStyle::Bold, &m.name());
        // Which of the ten this is.
        for k in 0..ALL.len() as isize {
            let (x, r) = (size.x - MARGIN - 4 - (ALL.len() as isize - 1 - k) * 9, if k as usize == m.number() { 3 } else { 1 });
            let c = Point::new(x, top + 13);
            self.screen.fill_rects([(Point::new(c.x - r, c.y - r), Point::new(c.x + r, c.y + r))], PixelColor::Dark);
        }
        self.screen.text_in(Point::new(MARGIN, top + 22), Point::new(size.x - MARGIN, top + 54), GlyphStyle::Small, &m.note());
        let enter = if m.busy() { "⏎ finish" } else { "⏎ draw again" };
        line(56, &format!("←→ next · ↑↓ more or fewer · {enter}"));
        let hold = if m.held { "space go on" } else { "space stop" };
        line(73, &format!("{hold} · f ink or line · Backspace leave"));
    }
}
