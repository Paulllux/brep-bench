//! A plate, the box (0, −`width`/2, 0)–(`length`, `width`/2, `thickness`), with a slot punched
//! through it by a drum — a cylinder of radius `radius` along x, `span` long, the rims of `rounded`
//! of its two ends (none, the one at +x, or both) rounded to `radius` − `flat`, so that a flat of
//! radius `flat` is left of a rounded end, and at 0 the end is a hemisphere — slid without turning
//! along (0, sin `tilt`, cos `tilt`), the middle of its axis through the middle of the plate, from
//! wholly below the plate to wholly above it. Its numbers from `BREP_BENCH_PARAMS`, the public
//! instance's where not given (`swept/drum-pushed-through-plate`).
use crate::params::param;
use crate::sketch::{block, rolled};
use cad_kernel::{combined, Op};
use cad_kernel::build::{disc, prism};
use cad_kernel::geom::tolerance;
use cad_kernel::sweeps::sweep;
use cad_kernel::topo::Brep;
use cad_kernel::trajectory::{Screw, Trajectory};
use std::f64::consts::TAU;

pub fn build() -> Result<Brep, String> {
    let (length, width) = (param("length", 20.), param("width", 10.));
    let (thickness, tilt) = (param("thickness", 4.), param("tilt", 0.).to_radians());
    let (radius, span) = (param("radius", 2.), param("span", 8.));
    let rounded = param("rounded", 0.).round() as usize;
    let round = radius - param("flat", 0.);
    let plate = block([0., -width / 2., 0.], [length, width / 2., thickness])?;
    let along = [0., tilt.sin(), tilt.cos()];
    // the drum where it starts, its axis 2.5 radii below the plate's underside: back along the
    // push from the middle of the plate; `end` the middle of its end at −x
    let back = (thickness / 2. + 2.5 * radius) / along[2];
    let end = [length / 2. - span / 2., -back * along[1], -2.5 * radius];
    let drum = prism(&disc(end, [1., 0., 0.], radius), 0., span)?;
    // the rims of its rounded ends, the end at +x first, each picked by its highest point: the
    // kernel rolls a ball round each rim (`fillet::roll`, in `sketch::rolled`), and what lies
    // outside the round is cut away. With nothing flat left the ball's centre stays on the axis,
    // and the round is half of it
    let rims: Vec<_> = [end[0] + span, end[0]][..rounded].iter()
        .map(|&x| [x, end[1], end[2] + radius]).collect();
    let tool = rolled(&drum, &rims, round)?;
    // the slide, until the drum's axis is 3.5 radii above the plate's top: a screw that does not
    // turn, advancing its whole length over a roll of τ
    let push = (thickness + 6. * radius) / along[2];
    let path = Trajectory::Twist(Screw { origin: end, axis: along, ratio: 0., advance: push });
    // the kernel's closed swept solid alone (`sweeps::sweep`), then cut from the plate by the
    // Boolean: the side's rulings whose normal is square to the push swept into the planes tangent
    // along them, each flat end kept in its plane, and each round's two arcs in the plane through
    // the axis square to the push swept into cylinders about lines along the push
    let size = plate.size().max(tool.size());
    let tol = tolerance(size);
    let swept = sweep(&tool, &path, [0., TAU], tol)
        .map_err(|why| format!("the drum's sweep not built: {why:?}"))?;
    Ok(combined(&plate, &swept, Op::Cut, tol)?)
}
