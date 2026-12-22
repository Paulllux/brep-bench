//! In coordinates stretched along z the growing spheroid is a ball of radius 3.
use crate::shared::{boolean::between, e, offset::grown};
use springrep::{
    edit::{Affine, affine},
    math::Vec3,
    topo::Brep,
};

pub fn build() -> Result<Brep, String> {
    let stretched = between([-6., -4., -3.75], [6., 4., 3.75], "box")?;
    let restore = Affine {
        m: [[1., 0., 0.], [0., 1., 0.], [0., 0., 2. / 3.]],
        t: Vec3::ZERO,
    };
    affine(&grown(&stretched, 3.)?, &restore).map_err(e)
}
