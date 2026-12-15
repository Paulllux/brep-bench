//! The block's top edge at x = 20 blended by a quartic Bézier with zero curvature at both ends.
use springrep::blend::{EdgeName, fillet_section};
use springrep::math::Vec2;
use springrep::pick::edges_named;
use springrep::topo::Brep;

use crate::shared::boolean::between;
use crate::shared::e;

pub fn build() -> Result<Brep, String> {
    let body = between([0., 0., 0.], [20., 10., 10.], "block")?;
    let edge = EdgeName { a: "block.end", b: "block.u_max", exact: true };
    let edges = edges_named(&body, &edge).map_err(e)?;
    // Coordinates along the two legs from the sharp corner to the contacts, each 3 long.
    let ctrl = [
        Vec2::new(1., 0.),
        Vec2::new(0.5, 0.),
        Vec2::ZERO,
        Vec2::new(0., 0.5),
        Vec2::new(0., 1.),
    ];
    fillet_section(&body, &edges, 3., &ctrl, &[1.; 5], "blend").map_err(e)
}
