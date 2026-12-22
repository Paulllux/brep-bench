//! A ball cut by a plane and shelled open at the cut.
use crate::params::param;
use crate::shared::shell::{arc, line, shelled, turned_whole};
use springrep::edit::Wall;
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let radius = param("radius", 5.0);
    let height = param("height", 8.0);
    let thickness = param("thickness", 1.0);

    let z = height - radius;
    let r = (height * (2. * radius - height)).sqrt();
    let south = -std::f64::consts::FRAC_PI_2;
    let ball = turned_whole(
        vec![
            arc([0., 0.], radius, south, z.atan2(r) - south, "sphere"),
            line([r, z], [0., z], "flat"),
            line([0., z], [0., -radius], "axis"),
        ],
        "ball",
    )?;
    shelled(&ball, &["ball.flat"], thickness, Wall::Inward, "shell")
}
