use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakePolygon, MakeWire};
use occt_brepfill::api::MakePipeShell;
use occt_geom::{Circle, Curve, HCurve};
use occt_gp::{gp, Pnt};
use occt_topo::Shape;
use std::sync::Arc;

const ARC_RADIUS: f64 = 10.0;
const HALF_SIDE: f64 = 1.0;
const SWEEP_DEG: f64 = 350.0;

pub fn build() -> Result<Shape, Refusal> {
    let arc_curve: HCurve = Arc::new(Curve::Circle(Circle::new(gp::XOY, ARC_RADIUS)?));
    let arc = MakeEdge::curve_params(&arc_curve, 0.0, SWEEP_DEG.to_radians())?
        .edge()?
        .clone();
    let path = MakeWire::from_edges(&[arc])?.wire()?.clone();

    let (r, h) = (ARC_RADIUS, HALF_SIDE);
    let section = MakePolygon::from_points(
        &[
            Pnt::new(r - h, 0.0, -h),
            Pnt::new(r + h, 0.0, -h),
            Pnt::new(r + h, 0.0, h),
            Pnt::new(r - h, 0.0, h),
        ],
        true,
    )?
    .wire()?
    .clone();

    let mut pipe = MakePipeShell::new(&path);
    pipe.set_mode_frenet(true)?;
    pipe.add(section.as_shape(), false, false)?;
    pipe.build()?;
    if !pipe.is_done() {
        return Err("MakePipeShell could not sweep the square".into());
    }
    if !pipe.make_solid()? {
        return Err("the swept pipe did not close into a solid".into());
    }
    Ok(pipe.shape().clone())
}
