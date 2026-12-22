//! A spherical cap of any width thickened outward, its rim a cone.
use crate::params::param;
use crate::shared::thicken::{arc, line, sheet_of, thickened_sheet, turned_whole};
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let radius = param("radius", 10.0);
    let half_angle = param("half_angle", 53.13010235415598);
    let thickness = param("thickness", 2.0);

    let angle = half_angle.to_radians();
    let z = radius * angle.cos();
    let r = radius * angle.sin();
    let segment = turned_whole(
        vec![
            line([0., z], [r, z], "base"),
            arc(
                [0., 0.],
                radius,
                std::f64::consts::FRAC_PI_2 - angle,
                angle,
                "cap",
            ),
            line([0., radius], [0., z], "axis"),
        ],
        "segment",
    )?;
    thickened_sheet(&sheet_of(&segment, &["segment.cap"])?, thickness, 0.)
}
