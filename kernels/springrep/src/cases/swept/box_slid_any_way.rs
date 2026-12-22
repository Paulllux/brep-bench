//! A box slid any way.
use crate::params::param;
use crate::shared::boolean::between;
use crate::shared::e;
use springrep::math::Vec3;
use springrep::sweep::{Motion, solid};
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let length = param("length", 10.0);
    let width = param("width", 6.0);
    let height = param("height", 4.0);
    let distance = param("distance", 9.899494936611665);
    let lean = param("lean", 72.35936908636698);
    let turn = param("turn", 32.005383208083494);
    let b = between([0.; 3], [length, width, height], "box")?;

    let (s, c) = lean.to_radians().sin_cos();
    let (sy, cx) = turn.to_radians().sin_cos();
    solid(
        &b,
        &Motion::Slide(Vec3::new(s * cx, s * sy, c) * distance),
        "swept",
    )
    .map_err(e)
}
