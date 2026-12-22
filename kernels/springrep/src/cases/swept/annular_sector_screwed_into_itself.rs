//! Sweep a quarter sleeve with unit rise per radian.
use crate::shared::{
    e,
    swept::{ring_sector, screwing},
};
use springrep::{sweep::solid, topo::Brep};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

pub fn build() -> Result<Brep, String> {
    let sector = ring_sector(2., 5., 0., 5., 0., FRAC_PI_2)?;
    solid(&sector, &screwing(TAU, 0., 3. * PI), "screw").map_err(e)
}
