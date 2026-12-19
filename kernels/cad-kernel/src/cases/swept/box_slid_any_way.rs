//! The solid the box (0, 0, 0)–(`length`, `width`, `height`) fills as it slides without turning
//! `distance` along the direction leaning `lean` degrees from +z toward the direction `turn`
//! degrees from +x. Its numbers from `BREP_BENCH_PARAMS`, the public instance's where not given
//! (`swept/box-slid-aslant`: the box (10, 6, 4) slid along (8, 5, 3)).
use crate::params::param;
use crate::sketch::block;
use cad_kernel::geom::tolerance;
use cad_kernel::swept::closed::slid;
use cad_kernel::topo::Brep;
use cad_kernel::trajectory::{Screw, Trajectory};
use std::f64::consts::TAU;

pub fn build() -> Result<Brep, String> {
    let size = [param("length", 10.), param("width", 6.), param("height", 4.)];
    let distance = param("distance", 98f64.sqrt());
    let lean = param("lean", (3. / 98f64.sqrt()).acos().to_degrees()).to_radians();
    let turn = param("turn", (5f64 / 8.).atan().to_degrees()).to_radians();
    let tool = block([0., 0., 0.], size)?;
    // the slide: a screw that does not turn, advancing its whole length over a roll of τ
    let along = [lean.sin() * turn.cos(), lean.sin() * turn.sin(), lean.cos()];
    let path = Trajectory::Twist(Screw {
        origin: [0., 0., 0.],
        axis: along,
        ratio: 0.,
        advance: distance,
    });
    // the kernel's closed swept solid (a box's flat faces mesh exactly, at any bar)
    let size = tool.size();
    slid(&tool, &path, [0., TAU], size, tolerance(size))
        .map_err(|why| format!("the box's sweep not built: {why:?}"))
}
