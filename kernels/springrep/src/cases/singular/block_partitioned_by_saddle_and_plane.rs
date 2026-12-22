//! Keep both sides of each cut, including the disconnected pairs of wedges.
use crate::shared::{at, boolean::between, e};
use springrep::{
    boolean::{difference, split},
    math::Vec3,
    primitive::slab,
    topo::Brep,
};

pub fn build() -> Result<Brep, String> {
    let knots = [0., 0., 1., 1.];
    let lower = slab(
        &at([-1., -1., -2.]),
        [2., 2.],
        (&knots, &knots),
        &[vec![3., 1.], vec![1., 3.]],
        "saddle",
    )
    .map_err(e)?;
    let block = between([-1., -1., -2.], [1., 1., 2.], "block")?;
    let upper = difference(&block, &lower).map_err(e)?;
    let mut pieces = Brep::new();
    for part in [lower, upper] {
        let (above, below) = split(&part, Vec3::ZERO, Vec3::Z).map_err(e)?;
        pieces.append(&above);
        pieces.append(&below);
    }
    Ok(pieces)
}
