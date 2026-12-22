//! Opposite ball-end drills either side of first contact.
use crate::params::param;
use crate::shared::{
    boolean::{ball, between, rod},
    e,
};
use springrep::{
    boolean::{difference, union},
    topo::Brep,
};

pub fn build() -> Result<Brep, String> {
    let gap = 8. + (1. - 2. * param("connected", 1.)) * param("step", 0.01);
    let mut block = between([-20., -15., -15.], [20., 15., 15.], "block")?;
    for sign in [1., -1.] {
        let center = [-3. * sign, 0., sign * gap / 2.];
        let tool = union(
            &ball(center, 5., "tip")?,
            &rod(center, [0., 0., sign], 5., 16., "shank")?,
        )
        .map_err(e)?;
        block = difference(&block, &tool).map_err(e)?;
    }
    Ok(block)
}
