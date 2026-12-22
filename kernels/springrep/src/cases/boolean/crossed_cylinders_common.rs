//! Two cylinders crossed at an angle, their common part.
use crate::params::param;
use crate::shared::e;
use springrep::boolean::intersection;
use springrep::math::{Frame, Vec3};
use springrep::primitive::cylinder;
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let radius = param("radius", 5.0);
    let angle = param("angle", 90.0);
    let length = param("length", 30.0);

    let rod = |dir: Vec3, name: &str| {
        let f = Frame::new(dir * (-length / 2.), dir, Vec3::Z).map_err(e)?;
        cylinder(&f, radius, length, name).map_err(e)
    };
    let (s, c) = angle.to_radians().sin_cos();
    intersection(&rod(Vec3::X, "a")?, &rod(Vec3::new(c, s, 0.), "b")?).map_err(e)
}
