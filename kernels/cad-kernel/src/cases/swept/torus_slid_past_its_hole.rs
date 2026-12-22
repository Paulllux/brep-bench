//! The solid a ring fills slid without turning along x by at least its own diameter: the torus
//! about z centred on the origin, of radii `major` and `minor`, slid `travel`. Its numbers from
//! `BREP_BENCH_PARAMS`.
use crate::params::param;
use cad_kernel::build::torus;
use cad_kernel::geom::tolerance;
use cad_kernel::swept::closed::closed;
use cad_kernel::topo::Brep;
use cad_kernel::trajectory::{Screw, Trajectory};
use std::f64::consts::TAU;

pub fn build() -> Result<Brep, String> {
    let (major, minor) = (param("major", 10.), param("minor", 3.));
    let ring = torus([0.; 3], [0., 0., 1.], major, minor)?;
    // the slide along x: a screw that does not turn, advancing its whole length over a roll of τ
    let path = Trajectory::Twist(Screw {
        origin: [0.; 3], axis: [1., 0., 0.], ratio: 0., advance: param("travel", 24.),
    });
    // the kernel's closed swept solid: its membership read on the ring meshed to within a hundredth
    // of its tube's radius
    closed(&ring, &path, [0., TAU], minor / 100., tolerance(ring.size()))
        .map_err(|why| format!("the ring's sweep not built: {why:?}"))
}
