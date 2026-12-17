//! Shared part sketches and the rounded L used by the chamfer and shell cases.
use springrep::blend::fillet;
use springrep::math::{Frame, Vec2};
use springrep::profile::{NamedSegment, Profile};
use springrep::topo::Brep;

use super::{e, frame, shell::prism};

/// The L with two 20 mm arms, rounded on all five outside corners and the
/// inside one. The front straight is a seed for either tangent rim.
pub fn rounded_l(height: f64) -> Result<Brep, String> {
    let plate = prism(
        &[
            [0., 0.],
            [60., 0.],
            [60., 20.],
            [20., 20.],
            [20., 40.],
            [0., 40.],
        ],
        &["front", "right", "step", "riser", "back", "left"],
        height,
        "plate",
    )?;
    let corners = [
        ("plate.front", "plate.right"),
        ("plate.right", "plate.step"),
        ("plate.step", "plate.riser"),
        ("plate.riser", "plate.back"),
        ("plate.back", "plate.left"),
        ("plate.left", "plate.front"),
    ];
    fillet(&plate, &corners, 5., "corners").map_err(e)
}

/// The xz plane through `y`, its sketch x along world x and its sketch y along world z: its
/// normal is −y.
pub fn xz(y: f64) -> Result<Frame, String> {
    frame([0., y, 0.], [0., -1., 0.], [1., 0., 0.])
}

/// A closed polygon outline through `points`, each edge named `name`.
pub fn polygon(points: &[(f64, f64)], name: &str) -> Profile {
    let pts: Vec<Vec2> = points.iter().map(|&(x, y)| Vec2::new(x, y)).collect();
    Profile::polygon(&pts, &[name])
}

/// A straight edge.
pub fn line(a: (f64, f64), b: (f64, f64), name: &str) -> NamedSegment {
    NamedSegment::line(Vec2::new(a.0, a.1), Vec2::new(b.0, b.1), name)
}
