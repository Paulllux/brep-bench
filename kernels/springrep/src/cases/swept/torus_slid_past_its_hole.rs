//! Translate a solid torus along a diameter.
use crate::{params::param, shared::e};
use springrep::{
    math::{Frame, Vec3},
    primitive::torus,
    sweep::{Motion, solid},
    topo::Brep,
};

pub fn build() -> Result<Brep, String> {
    let ring = torus(
        &Frame::WORLD,
        param("major", 10.),
        param("minor", 3.),
        "ring",
    )
    .map_err(e)?;
    solid(
        &ring,
        &Motion::Slide(Vec3::X * param("travel", 24.)),
        "slide",
    )
    .map_err(e)
}
