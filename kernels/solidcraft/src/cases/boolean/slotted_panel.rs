use crate::solids::*;
use solidcore_record::Seg2;
use std::f64::consts::{FRAC_PI_2, PI};

/// The slot within 2 of the line 8 long along x centered at (`x`, `y`), from below the panel to
/// above it.
fn slot(x: f64, y: f64) -> R<Body> {
    let (a, b, r) = (x - 4.0, x + 4.0, 2.0);
    let segs = vec![
        Seg2::Line { a: v2(a, y - r), b: v2(b, y - r) },
        Seg2::Arc { center: v2(b, y), radius: r, start: -FRAC_PI_2, sweep: PI },
        Seg2::Line { a: v2(b, y + r), b: v2(a, y + r) },
        Seg2::Arc { center: v2(a, y), radius: r, start: FRAC_PI_2, sweep: PI },
    ];
    extrude(&Plane::XY, Region2 { outer: Loop2 { segs }, holes: vec![] }, -1.0, 4.0)
}

pub fn build() -> R<Body> {
    let mut panel = block((0.0, 0.0, 0.0), (200.0, 120.0, 3.0))?;
    for i in 0..12 {
        for j in 0..9 {
            panel = cut(&panel, &slot(12.0 + 16.0 * i as f64, 12.0 + 12.0 * j as f64)?)?;
        }
    }
    Ok(panel)
}
