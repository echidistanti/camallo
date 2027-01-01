//! What makes the window Camallo's: the arrow into the tray, in the title bar.

use crate::look::Accent;
use crate::skin::{Ink, ON_ACCENT, col, polygon};
use gpui_kit::{Bounds, Pixels, Window, fill, point, px};

/// The tile of the icon, whatever accent the user has chosen.
const TILE: Ink = Ink::Hex(Accent::Violet.shades().fill);

/// The icon of the program in small, with the measures of assets/icon.svg (on 512).
pub fn mark(b: Bounds<Pixels>, window: &mut Window) {
    window.paint_quad(fill(b, col(TILE)).corner_radii(px(4.0)));
    let (c, k) = (b.center(), b.size.width / 480.0);
    let at = |x: f32, y: f32| c + point(k * (x - 256.0), k * (y - 256.0));
    let white = ON_ACCENT;
    let shaft = [
        at(222.0, 94.0),
        at(290.0, 94.0),
        at(290.0, 270.0),
        at(222.0, 270.0),
    ];
    polygon(window, &shaft, white);
    polygon(
        window,
        &[at(138.0, 240.0), at(374.0, 240.0), at(256.0, 366.0)],
        white,
    );
    let tray = [
        at(132.0, 382.0),
        at(380.0, 382.0),
        at(380.0, 426.0),
        at(132.0, 426.0),
    ];
    polygon(window, &tray, white);
}
