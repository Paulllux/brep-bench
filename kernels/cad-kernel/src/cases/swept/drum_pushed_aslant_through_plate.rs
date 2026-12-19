//! A plate, the box (0, −`width`/2, 0)–(`length`, `width`/2, `thickness`), with a slot punched
//! through it by a drum — a cylinder of radius `radius` along x, `span` long, its ends flat — slid
//! without turning along the direction `lean` degrees from its axis, turned `tilt` degrees from +z
//! toward +y about it, the middle of its axis through the middle of the plate, from wholly below
//! the plate to wholly above it. Its numbers from `BREP_BENCH_PARAMS`, the public instance's
//! where not given (`swept/drum-pushed-through-plate`).
use crate::params::param;
use crate::sketch::block;
use cad_kernel::{combined, Op};
use cad_kernel::build::{disc, prism};
use cad_kernel::geom::tolerance;
use cad_kernel::sweeps::sweep;
use cad_kernel::topo::Brep;
use cad_kernel::trajectory::{Screw, Trajectory};
use std::f64::consts::TAU;

pub fn build() -> Result<Brep, String> {
    let (length, width) = (param("length", 20.), param("width", 10.));
    let (thickness, radius, span) = (param("thickness", 4.), param("radius", 2.), param("span", 8.));
    let (lean, tilt) = (param("lean", 90.).to_radians(), param("tilt", 0.).to_radians());
    let plate = block([0., -width / 2., 0.], [length, width / 2., thickness])?;
    let along = [lean.cos(), lean.sin() * tilt.sin(), lean.sin() * tilt.cos()];
    // the drum where it starts, its axis 2.5 radii below the plate's underside: back along the
    // push from the middle of the plate; `end` the middle of its near end
    let back = (thickness / 2. + 2.5 * radius) / along[2];
    let end = [length / 2. - span / 2. - back * along[0], -back * along[1], -2.5 * radius];
    let drum = prism(&disc(end, [1., 0., 0.], radius), 0., span)?;
    // the slide, until the drum's axis is 3.5 radii above the plate's top: a screw that does not
    // turn, advancing its whole length over a roll of τ
    let push = (thickness + 6. * radius) / along[2];
    let path = Trajectory::Twist(Screw { origin: end, axis: along, ratio: 0., advance: push });
    // the kernel's closed swept solid alone (`sweeps::sweep`), then cut from the plate by the
    // Boolean: the side's rulings whose normal is square to the push swept into the planes tangent
    // along them, each flat end kept in its plane where the push runs along it, and its rim swept
    // into an oblique cylinder where the push leans to it
    let size = plate.size().max(drum.size());
    let tol = tolerance(size);
    let swept = sweep(&drum, &path, [0., TAU], tol)
        .map_err(|why| format!("the drum's sweep not built: {why:?}"))?;
    Ok(combined(&plate, &swept, Op::Cut, tol)?)
}
