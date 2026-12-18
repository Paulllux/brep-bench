//! A block (−40, −40, 0)–(40, 40, 16) with a pocket cut down to z = 6, the square from (−25, −25)
//! to (25, 25) with its corners rounded to radius 4; the rim of the pocket's floor rounded,
//! filling, with a radius of 6 at the middle of each side falling linearly to the corners' own 4 at
//! each end of the side, and 4 round each corner.
use std::f64::consts::FRAC_PI_2;

use springrep::blend::{EdgeName, Edges, FilletOptions, Radius, fillet_with};
use springrep::boolean::difference;
use springrep::math::{Vec2, Vec3};
use springrep::pick::edges_named;
use springrep::primitive::block;
use springrep::profile::{NamedSegment, Profile};
use springrep::sweep::extrude;
use springrep::topo::Brep;

use crate::shared::{at, e};

pub fn build() -> Result<Brep, String> {
    let body = block(&at([-40., -40., 0.]), Vec3::new(80., 80., 16.), "block").map_err(e)?;
    let p = |x: f64, y: f64| Vec2::new(x, y);
    let outline = Profile::outline(vec![
        NamedSegment::line(p(-21., -25.), p(21., -25.), "wall"),
        NamedSegment::arc(p(21., -21.), 4., -FRAC_PI_2, FRAC_PI_2, "corner"),
        NamedSegment::line(p(25., -21.), p(25., 21.), "wall"),
        NamedSegment::arc(p(21., 21.), 4., 0., FRAC_PI_2, "corner"),
        NamedSegment::line(p(21., 25.), p(-21., 25.), "wall"),
        NamedSegment::arc(p(-21., 21.), 4., FRAC_PI_2, FRAC_PI_2, "corner"),
        NamedSegment::line(p(-25., 21.), p(-25., -21.), "wall"),
        NamedSegment::arc(p(-21., -21.), 4., 2. * FRAC_PI_2, FRAC_PI_2, "corner"),
    ]);
    // the pocket from its floor up past the block's top
    let pocket = extrude(&outline, &at([0., 0., 6.]), 11., "pocket").map_err(e)?;
    let body = difference(&body, &pocket).map_err(e)?;
    let rim = EdgeName { a: "pocket.start", b: "pocket.wall", exact: true };
    let seed = *edges_named(&body, &rim).map_err(e)?.first().ok_or("missing floor rim")?;
    let stations: Vec<_> = [Vec3::X, Vec3::Y, -Vec3::X, -Vec3::Y]
        .into_iter()
        .flat_map(|d| {
            let mid = d.cross(Vec3::Z) * 25. + Vec3::Z * 6.;
            [(mid - d * 21., 4.), (mid, 6.), (mid + d * 21., 4.)]
        })
        .collect();
    fillet_with(
        &body,
        Edges::Ids(&[seed]),
        Radius::Piecewise { stations: &stations },
        &FilletOptions::default(),
        "floor",
    )
    .map_err(e)
}
