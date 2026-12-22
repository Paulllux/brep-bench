//! Round the common radial edge of the two upright octant planes.
use crate::shared::{
    boolean::{ball, between},
    e,
};
use springrep::{
    blend::{EdgeName, fillet_variable},
    boolean::{difference, intersection},
    math::Vec3,
    pick::edges_named,
    topo::Brep,
};
use std::f64::consts::FRAC_1_SQRT_2;

pub fn build() -> Result<Brep, String> {
    let wall = difference(&ball([0.; 3], 8., "outer")?, &ball([0.; 3], 2., "inner")?).map_err(e)?;
    let part = intersection(&wall, &between([0.; 3], [9.; 3], "octant")?).map_err(e)?;
    let edges = edges_named(
        &part,
        &EdgeName {
            a: "octant.u_min",
            b: "octant.v_min",
            exact: false,
        },
    )
    .map_err(e)?;
    let edge = *edges.first().ok_or("no radial edge along z")?;
    // At center height z = λ/√2, the rolling radius λ/2 is z/√2.
    fillet_variable(
        &part,
        edge,
        Vec3::Z * 2.,
        2. * FRAC_1_SQRT_2,
        8. * FRAC_1_SQRT_2,
        "round",
    )
    .map_err(e)
}
