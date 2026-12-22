//! The ring torus about z of radii 15 and 4, a boss of radius 2 standing out of it along +x to x =
//! 24, over both the torus's seams; the boss's wall and its flat end then deleted, the torus
//! running on across their footprint until it is whole again.
use crate::sketch::deleted_through;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism, torus};
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    // the boss starts inside the tube, at the ring's centre circle
    let boss = prism(&disc([15., 0., 0.], [1., 0., 0.], 2.), 0., 9.)?;
    let bossed = combined(&torus([0.; 3], [0., 0., 1.], 15., 4.)?, &boss, Op::Union, 0.)?;
    deleted_through(&bossed, &[[21., 2., 0.], [24., 0., 0.]])
}
