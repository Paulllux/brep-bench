//! Unite two sleeves after cutting their angular windows.
use crate::params::param;
use crate::shared::{e, swept::ring_sector};
use springrep::{
    boolean::{difference, union},
    topo::Brep,
};
use std::f64::consts::{FRAC_PI_3, TAU};

pub fn build() -> Result<Brep, String> {
    let w = FRAC_PI_3;
    let phi = w + (1. - 2. * param("open_port", 1.)) * param("shift", 0.001);
    let sleeve = |a, b, start| {
        let tube = ring_sector(a, b, 0., 12., 0., TAU)?;
        let port = ring_sector(a - 1., b + 1., 3., 9., start, start + w)?;
        difference(&tube, &port).map_err(e)
    };
    union(&sleeve(8., 11., 0.)?, &sleeve(11., 14., phi)?).map_err(e)
}
