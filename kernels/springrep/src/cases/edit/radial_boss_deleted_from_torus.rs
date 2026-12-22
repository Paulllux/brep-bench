//! Heal the torus across both seams after removing the boss.
use crate::shared::{
    boolean::rod,
    e,
    edit::{delete, of_feature},
};
use springrep::{boolean::union, math::Frame, primitive::torus, topo::Brep};

pub fn build() -> Result<Brep, String> {
    let ring = torus(&Frame::WORLD, 15., 4., "ring").map_err(e)?;
    let boss = rod([15., 0., 0.], [1., 0., 0.], 2., 9., "boss")?;
    let part = union(&ring, &boss).map_err(e)?;
    delete(&part, &of_feature(&part, "boss")?)
}
