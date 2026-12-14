//! Where the arena's boss and its sockets go (M4 Task 14, spec 11): the
//! next boss stands on the dais in its battle figure, and one socket per
//! boss sits on the dais step, green with a check when beaten, gold for
//! the boss standing there, dark for the ones to come.
//!
//! Only positions and colours, in world pixels: no browser APIs, so the
//! tests run on the host. The scene (`scene.rs`) draws them.

use lambdaria_shared::map::Object;

use super::boss::{SIZE, STANDING_FEET};
use super::order::DepthKey;
use super::topdown::TILE;
use crate::arena::Socket;

/// Where the boss's feet stand on the dais: this far below the dais's top
/// edge (the reference: `y·32 + 26`).
const FEET_BELOW_TOP: i32 = 26;
/// The sockets' row below the dais's top edge, the step's face.
const SOCKETS_BELOW_TOP: i32 = 41;
/// From one socket to the next.
const SOCKET_GAP: i32 = 14;
/// A socket's face, without its 1 px ink frame.
const SOCKET: i32 = 6;
/// The picture holding the boss and the sockets: the boss's 96 px, and
/// room below it for the step's sockets.
pub const ART_W: i32 = SIZE;
pub const ART_H: i32 = SIZE + 16;

const INK: &str = "#1d1a24";

/// The top-left corner of the boss's picture (`boss::standing`, 96×96) on
/// `dais`: centred on it, the feet on its top.
pub fn figure_at(dais: &Object) -> (i32, i32) {
    let x = i32::from(dais.origin.x) * TILE + i32::from(dais.width) * TILE / 2 - SIZE / 2;
    let y = i32::from(dais.origin.y) * TILE + FEET_BELOW_TOP - STANDING_FEET;
    (x, y)
}

/// The boss sorts just after the dais it stands on (`DepthKey::object`
/// of the dais's footprint, one pixel to the right), so the dais never
/// covers it and anyone in front of the dais covers both.
pub fn depth_key(dais: &Object) -> DepthKey {
    DepthKey {
        y: (i32::from(dais.origin.y) + i32::from(dais.depth)) * TILE,
        x: i32::from(dais.origin.x) * TILE + 1,
        id: 2 << 32,
    }
}

/// A filled rectangle: `(x, y, w, h)` in world pixels, and its colour.
pub type Fill = ((i32, i32, i32, i32), &'static str);

/// The colours of a socket: its face, its light top-left edge and its
/// dark bottom-right edge.
fn colours(socket: Socket) -> [&'static str; 3] {
    // Book ch. 6 (match): one arm per kind of socket.
    match socket {
        Socket::Beaten => ["#5ac86a", "#b8f0be", "#2e7a3a"],
        Socket::Current => ["#ffd23f", "#fff3a0", "#d9a020"],
        Socket::Next => ["#3e3454", "#4e4466", "#2a2438"],
    }
}

/// The rectangles drawing `sockets` on `dais`'s step, back to front, in
/// world pixels.
pub fn socket_fills(dais: &Object, sockets: &[Socket]) -> Vec<Fill> {
    let n = sockets.len() as i32;
    let centre = i32::from(dais.origin.x) * TILE + i32::from(dais.width) * TILE / 2;
    let x0 = centre - ((n - 1) * SOCKET_GAP + 1) / 2 - SOCKET / 2;
    let y = i32::from(dais.origin.y) * TILE + SOCKETS_BELOW_TOP;
    let mut out = Vec::new();
    for (i, &socket) in sockets.iter().enumerate() {
        let x = x0 + i as i32 * SOCKET_GAP;
        let [face, light, dark] = colours(socket);
        out.push(((x - 1, y - 1, SOCKET + 2, SOCKET + 2), INK));
        out.push(((x, y, SOCKET, SOCKET), face));
        out.push(((x, y, SOCKET, 1), light));
        out.push(((x, y, 1, SOCKET), light));
        out.push(((x + 5, y + 1, 1, 5), dark));
        out.push(((x + 1, y + 5, 5, 1), dark));
        if socket == Socket::Beaten {
            for (dx, dy) in [(1, 3), (2, 4), (3, 3), (4, 2)] {
                out.push(((x + dx, y + dy, 1, 1), INK));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::map::{ARENA_JVM, maps};

    use super::*;

    fn dais() -> &'static Object {
        maps().get(ARENA_JVM).unwrap().boss_dais().unwrap()
    }

    #[test]
    fn boss_stands_centred_on_the_dais() {
        // The JVM dais is 3×2 at (4, 1): the 96 px figure fills its width,
        // its feet 26 px below the dais's top (the reference's 128, -30).
        assert_eq!(figure_at(dais()), (128, -30));
        // It sorts after the dais and before a player on the mark (5, 3),
        // whose feet are at 3·32 + 29.
        let key = depth_key(dais());
        let dais_key = DepthKey::object(
            crate::render::order::Footprint {
                x0: 4,
                y0: 1,
                x1: 7,
                y1: 3,
            },
            0,
        );
        assert!(key > dais_key);
        assert!(key < DepthKey::character((5 * 32 + 16, 3 * 32 + 29), 1));
    }

    #[test]
    fn sockets_sit_on_the_step_in_their_colours() {
        let fills = socket_fills(dais(), &[Socket::Beaten, Socket::Current]);
        // Two sockets centred on x = 176, 14 px apart: the reference's
        // 166 and 180, on row 73.
        let faces: Vec<_> = fills.iter().filter(|(r, _)| r.2 == 6 && r.3 == 6).collect();
        assert_eq!(faces.len(), 2);
        assert_eq!(faces[0], &((166, 73, 6, 6), "#5ac86a"));
        assert_eq!(faces[1], &((180, 73, 6, 6), "#ffd23f"));
        // The beaten one wears a check; the current one does not.
        let checks = fills
            .iter()
            .filter(|(r, c)| r.2 == 1 && r.3 == 1 && *c == INK);
        assert_eq!(checks.count(), 4);
        // Inside the boss's picture with room to spare.
        let (fx, fy) = figure_at(dais());
        for ((x, y, w, h), _) in &fills {
            assert!(*x >= fx && x + w <= fx + ART_W);
            assert!(*y >= fy && y + h <= fy + ART_H);
        }
    }
}
