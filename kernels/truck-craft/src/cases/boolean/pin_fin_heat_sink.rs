//! A pin-fin heat sink milled from one block by 27 channels.
use crate::shared::{Refusal, Solid, block, cut};

pub fn build() -> Result<Solid, Refusal> {
    let mut solid = block([0.0, 0.0, 0.0], [60.0, 40.0, 14.0])?;
    let mut x_ranges = vec![(0.0, 1.0), (59.0, 60.0)];
    for i in 0..14 {
        let start = 4.0 * i as f64 + 3.0;
        x_ranges.push((start, start + 2.0));
    }
    x_ranges.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (x0, x1) in x_ranges {
        let channel = block([x0, -1.0, 4.0], [x1, 41.0, 15.0])?;
        solid = cut(&solid, &channel)?;
    }
    let mut y_ranges = vec![(0.0, 1.0), (39.0, 40.0)];
    for j in 0..9 {
        let start = 4.0 * j as f64 + 3.0;
        y_ranges.push((start, start + 2.0));
    }
    y_ranges.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (y0, y1) in y_ranges {
        let channel = block([-1.0, y0, 4.0], [61.0, y1, 15.0])?;
        solid = cut(&solid, &channel)?;
    }
    Ok(solid)
}
