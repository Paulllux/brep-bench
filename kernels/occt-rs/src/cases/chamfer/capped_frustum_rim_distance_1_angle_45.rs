use crate::helpers::*;
use crate::Refusal;
use occt_gp::{gp, Pnt};
use occt_prim::api::MakeOneAxis;
use occt_topo::Shape;
use std::f64::consts::PI;

const DOWN_CONE: f64 = 1.0;
const ANGLE_DEG: f64 = 45.0;

pub fn build() -> Result<Shape, Refusal> {
    let angle = ANGLE_DEG.to_radians();
    let above = box_corners(Pnt::new(-6.0, -6.0, 3.0), Pnt::new(6.0, 6.0, 6.0))?;
    let cap = common(&sphere(Pnt::new(0.0, 0.0, 0.0), 5.0)?, &above)?;
    let frust = MakeOneAxis::cone(2.0, 4.0, 3.0)?.solid()?.into_shape();
    let body = fuse(&frust, &cap)?;

    let up = (2.0 / 13.0_f64.sqrt(), 3.0 / 13.0_f64.sqrt());
    let start = (4.0 - DOWN_CONE * up.0, 3.0 - DOWN_CONE * up.1);
    let along = (
        up.0 * angle.cos() - up.1 * angle.sin(),
        up.0 * angle.sin() + up.1 * angle.cos(),
    );
    let toward = start.0 * along.0 + start.1 * along.1;
    let root = (toward * toward - (start.0 * start.0 + start.1 * start.1 - 25.0)).sqrt();
    let r1 = -toward - root;
    let r2 = -toward + root;
    let run = if r1 > 0.0 { r1.min(r2) } else { r2 };
    let end = (start.0 + run * along.0, start.1 + run * along.1);

    let pts = [
        Pnt::new(start.0, 0.0, start.1),
        Pnt::new(4.0, 0.0, 3.0),
        Pnt::new(6.0, 0.0, 4.5),
        Pnt::new(end.0 * 1.5, 0.0, end.1 * 1.5),
        Pnt::new(end.0, 0.0, end.1),
    ];
    let face = polygon_face(&pts)?;
    let ring = revolve(face.as_shape(), gp::OZ, 2.0 * PI)?;
    cut(&body, &ring)
}
