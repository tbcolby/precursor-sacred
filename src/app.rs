//! Keys -> core, and drawing. Lines go through `Screen::lines` (clipped to the
//! content area); circles are drawn as outlines by GAM and clipped to the
//! canvas, then the header and footer bands are repainted over any spill.

use gam::menu::{PixelColor, Point};
use gam::GlyphStyle;
use precursor_appkit::keys::Key;
use precursor_appkit::screen::Screen;
use sacred_core::model::{Model, Outcome, Screen as View};
use sacred_core::Prim;

#[derive(PartialEq, Eq)]
pub enum Action {
    Stay,
    Leave,
}

pub struct App {
    screen: Screen,
    model: Model,
}

impl App {
    pub fn new(screen: Screen) -> Self { Self { screen, model: Model::new() } }

    pub fn screen(&self) -> &Screen { &self.screen }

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

    pub fn draw(&mut self) {
        self.screen.clear();
        match self.model.screen {
            View::Selector => self.draw_selector(),
            View::Viewing => self.draw_viewing(),
        }
        self.screen.flush();
    }

    fn draw_selector(&mut self) {
        let top = self.screen.header("Sacred Geometry");
        let bottom = self.screen.footer("↑↓ choose · ⏎ open · Backspace leave");
        let note_top = bottom - self.note_height();
        let labels = self.model.labels();
        // The list takes the rows it needs; the figure is drawn in what is left.
        let row_h = self.screen.line_height(GlyphStyle::Regular) + 4;
        let list_bottom = (top + row_h * labels.len() as isize).min(note_top);
        let rows = self.screen.list(top, list_bottom, &labels, &self.model.list);
        self.model.set_visible(rows);
        let (w, h) = (self.screen.size().x as i32, (note_top - list_bottom) as i32 - 8);
        if h >= 60 {
            let prims = self.model.preview(w, h);
            self.draw_prims(&prims, list_bottom as i32 + 4, h);
        }
        self.screen.para(note_top, bottom, GlyphStyle::Small, self.model.figure().note());
    }

    /// Room for the longest note (three small lines).
    fn note_height(&self) -> isize { 3 * self.screen.line_height(GlyphStyle::Small) }

    fn draw_viewing(&mut self) {
        let size = self.screen.size();
        let ((_, top), (_, foot)) = self.screen.content_area();
        let note_top = foot as isize - self.note_height();
        let h = note_top as i32 - top;
        self.model.set_area(size.x as i32, h);
        let title = self.model.title();
        let prims = self.model.prims().to_vec();
        self.draw_prims(&prims, top, h);

        // Repaint the bands over any circle that spilled into them.
        self.screen.fill(Point::new(0, 0), Point::new(size.x - 1, top as isize - 5), PixelColor::Light);
        self.screen.fill(Point::new(0, note_top), Point::new(size.x - 1, size.y - 1), PixelColor::Light);
        self.screen.header(&title);
        let bottom = self.screen.footer("↑↓ size · ←→ next figure · Backspace list");
        self.screen.para(note_top + 4, bottom, GlyphStyle::Small, self.model.figure().note());
    }

    /// Lines and circle outlines (no fill, so overlapping circles don't erase
    /// each other), `dy` pixels down the canvas, lines clipped to `h` rows.
    fn draw_prims(&self, prims: &[Prim], dy: i32, h: i32) {
        let size = self.screen.size();
        let w = size.x as i32;
        let lines = prims.iter().filter_map(|p| match *p {
            Prim::Line((x0, y0), (x1, y1)) => Some(((x0, y0 + dy), (x1, y1 + dy))),
            Prim::Circle(..) => None,
        });
        self.screen.lines(lines, ((0, dy), (w - 1, dy + h - 1)), 1);
        // Skip circles wholly off the canvas, and absurd sizes (GAM's cost grows with r squared).
        let circles = prims.iter().filter_map(|p| match *p {
            Prim::Circle((cx, cy), r) => Some(((cx, cy + dy), r)),
            Prim::Line(..) => None,
        });
        let seen = |&((cx, cy), r): &((i32, i32), i32)| {
            r > 0 && r <= 700 && cx + r >= 0 && cy + r >= 0 && cx - r < w && cy - r < size.y as i32
        };
        self.screen.circles(circles.filter(seen), 1, false);
    }
}
