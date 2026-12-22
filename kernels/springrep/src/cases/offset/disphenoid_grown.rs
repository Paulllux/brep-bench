//! A disphenoid grown.
use crate::params::param;
use crate::shared::boolean::between;
use crate::shared::e;
use crate::shared::offset::grown;
use springrep::boolean::split;
use springrep::math::Vec3;
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let half_length = param("half_length", 3.0);
    let half_width = param("half_width", 3.0);
    let half_height = param("half_height", 3.0);
    let growth = param("growth", 1.0);

    let (a, b, c) = (half_length, half_width, half_height);
    let mut tet = between(
        [-2. * a, -2. * b, -2. * c],
        [2. * a, 2. * b, 2. * c],
        "stock",
    )?;
    // The plane opposite (i*a,j*b,k*c) has equation i*x/a + j*y/b + k*z/c = -1.
    for [i, j, k] in [[1., 1., 1.], [1., -1., -1.], [-1., 1., -1.], [-1., -1., 1.]] {
        let normal = Vec3::new(i / a, j / b, k / c);
        tet = split(&tet, Vec3::new(-i * a, 0., 0.), normal).map_err(e)?.0;
    }
    grown(&tet, growth)
}
