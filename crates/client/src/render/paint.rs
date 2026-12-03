//! Where the tile code draws to. The tiles only fill rectangles, so any
//! surface that can do that can show them: the browser canvas in the game,
//! a plain list of rectangles in the tests and for the favicon.

use super::color::Rgba;

/// A surface that can fill a rectangle with one colour. Coordinates are in
/// art pixels.
// Book ch. 10 (traits): the tile code is generic over `Paint`, so the same
// drawing code runs on the canvas (see `cache.rs`) and in plain unit tests.
pub trait Paint {
    fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: Rgba);
}

/// One filled rectangle, in art pixels. Only the tests need it.
#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub color: Rgba,
}

/// A `Paint` that only writes down what it was asked to draw.
#[cfg(test)]
#[derive(Debug, Default)]
pub struct Recorder {
    pub rects: Vec<Rect>,
}

#[cfg(test)]
impl Paint for Recorder {
    fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: Rgba) {
        self.rects.push(Rect { x, y, w, h, color });
    }
}
