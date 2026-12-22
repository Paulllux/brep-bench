use crate::helpers::{common, cut, cylinder, cylinder_z, extrude};
use crate::Refusal;
use occt_brepbuilder::MakeFace;
use occt_geom::{BSplineSurface, HSurface, Surface};
use occt_gp::{gp, Ax2, Pnt, Vec3};
use occt_topo::Shape;
use std::sync::Arc;

const RADIUS: f64 = 8.0;
const BORE: f64 = 3.0;

pub fn build() -> Result<Shape, Refusal> {
    let poles = [
        Pnt::new(-10.0, -10.0, 22.5),
        Pnt::new(-10.0, 10.0, -2.5),
        Pnt::new(10.0, -10.0, -2.5),
        Pnt::new(10.0, 10.0, 22.5),
    ];
    let surf: HSurface = Arc::new(Surface::BSpline(BSplineSurface::new(
        &poles,
        2,
        &[0.0, 1.0],
        &[0.0, 1.0],
        &[2, 2],
        &[2, 2],
        1,
        1,
        false,
        false,
    )?));
    let saddle = MakeFace::surface(&surf, 1e-9)?.face_result()?.clone();
    let column = extrude(saddle.as_shape(), Vec3::new(0.0, 0.0, -40.0))?;
    let drum = common(&column, &cylinder_z(RADIUS, 30.0)?)?;
    let drill = cylinder(
        Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, -1.0), gp::DZ),
        BORE,
        30.0,
    )?;
    cut(&drum, &drill)
}
