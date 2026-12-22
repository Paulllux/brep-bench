use crate::helpers::{box_corners, common, cut, cylinder_z, extrude};
use crate::Refusal;
use occt_brepbuilder::MakeFace;
use occt_geom::{BSplineSurface, HSurface, Surface};
use occt_gp::{Pnt, Vec3};
use occt_topo::Shape;
use std::sync::Arc;

const RADIUS: f64 = 8.0;
const LEVEL: f64 = 10.0;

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
    let above = box_corners(Pnt::new(-12.0, -12.0, LEVEL), Pnt::new(12.0, 12.0, 35.0))?;
    cut(&drum, &above)
}
