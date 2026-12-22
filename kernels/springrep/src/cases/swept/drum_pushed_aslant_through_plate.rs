//! A slot punched by a drum pushed aslant.
use crate::params::param;
use crate::shared::boolean::between;
use crate::shared::e;
use springrep::boolean::difference;
use springrep::math::{Frame, Vec3};
use springrep::primitive::cylinder;
use springrep::sweep::{Motion, solid};
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let length = param("length", 20.0);
    let width = param("width", 10.0);
    let thickness = param("thickness", 4.0);
    let tilt = param("tilt", 0.0);
    let radius = param("radius", 2.0);
    let lean = param("lean", 90.0);
    let span = param("span", 8.0);
    let dx = (90. - lean).to_radians().tan() / tilt.to_radians().cos();
    // Translation per unit rise, with the drum centered at the plate midpoint halfway through its thickness.
    let step = Vec3::new(dx, tilt.to_radians().tan(), 1.);
    let start = Vec3::new((length - span) / 2., 0., thickness / 2.)
        - step * (thickness / 2. + 2.5 * radius);
    let end = Frame::new(start, Vec3::X, Vec3::Y).map_err(e)?;
    let drum = cylinder(&end, radius, span, "drum").map_err(e)?;

    let plate = between(
        [0., -width / 2., 0.],
        [length, width / 2., thickness],
        "plate",
    )?;
    let slot = solid(
        &drum,
        &Motion::Slide(step * (thickness + 6. * radius)),
        "slot",
    )
    .map_err(e)?;
    difference(&plate, &slot).map_err(e)
}
