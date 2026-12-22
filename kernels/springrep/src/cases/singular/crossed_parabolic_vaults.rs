//! Intersect two quadratic roofs, one running along each axis.
use crate::shared::{at, e};
use springrep::{boolean::intersection, primitive::slab, topo::Brep};

pub fn build() -> Result<Brep, String> {
    let q = [0., 0., 0., 1., 1., 1.];
    let l = [0., 0., 1., 1.];
    let base = at([-3., -3., 0.]);
    // The quadratic Bernstein heights of 5-x²/3 over [-3,3] are 2,8,2.
    let x = slab(
        &base,
        [6., 6.],
        (&q, &l),
        &[vec![2.; 2], vec![8.; 2], vec![2.; 2]],
        "x",
    )
    .map_err(e)?;
    let y = slab(
        &base,
        [6., 6.],
        (&l, &q),
        &[vec![2., 8., 2.], vec![2., 8., 2.]],
        "y",
    )
    .map_err(e)?;
    intersection(&x, &y).map_err(e)
}
