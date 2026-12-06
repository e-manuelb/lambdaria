//! A rectangle of pixels: the view, a sprite's bounds, a name pill, a
//! bubble, a HUD panel. Pure, no browser APIs.

/// A rectangle in pixels: `x..x + w` across, `y..y + h` down. World pixels
/// or CSS pixels, as the caller says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    /// Whether the two rectangles share at least one pixel.
    pub fn intersects(&self, other: &Rect) -> bool {
        self.x < other.x + other.w
            && other.x < self.x + self.w
            && self.y < other.y + other.h
            && other.y < self.y + self.h
    }
}

#[cfg(test)]
mod tests {
    use super::Rect;

    #[test]
    fn rectangles_meet_only_when_they_share_a_pixel() {
        let a = Rect {
            x: 0,
            y: 0,
            w: 10,
            h: 10,
        };
        let inside = Rect { x: 9, y: 9, ..a };
        let beside = Rect { x: 10, ..a };
        let below = Rect { y: 10, ..a };
        assert!(a.intersects(&inside) && inside.intersects(&a));
        assert!(!a.intersects(&beside) && !beside.intersects(&a));
        assert!(!a.intersects(&below));
    }
}
