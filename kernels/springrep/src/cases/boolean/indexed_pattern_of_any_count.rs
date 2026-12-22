//! A disk with any number of holes indexed around it.
use crate::params::param;
use crate::shared::{at, e};
use springrep::boolean::difference;
use springrep::primitive::cylinder;
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let radius = param("radius", 20.0);
    let thickness = param("thickness", 5.0);
    let count = param("count", 6.0) as usize;
    let circle = param("circle", 12.0);
    let hole = param("hole", 2.0);

    let mut disk = cylinder(&at([0., 0., -thickness]), radius, thickness, "disk").map_err(e)?;
    for k in 0..count {
        let (s, c) = (std::f64::consts::TAU * k as f64 / count as f64).sin_cos();
        let drill = cylinder(
            &at([circle * c, circle * s, -thickness - 1.]),
            hole,
            thickness + 2.,
            "hole",
        )
        .map_err(e)?;
        disk = difference(&disk, &drill).map_err(e)?;
    }
    Ok(disk)
}
