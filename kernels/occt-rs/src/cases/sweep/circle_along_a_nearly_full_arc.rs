use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeWire};
use occt_brepfill::api::MakePipeShell;
use occt_geom::{Circle, Curve, HCurve};
use occt_gp::{gp, Ax2, Pnt, D};
use occt_topo::Shape;
use std::sync::Arc;

const ARC_RADIUS: f64 = 10.0;
const SECTION_RADIUS: f64 = 2.0;
const SWEEP_DEG: f64 = 350.0;

pub fn build() -> Result<Shape, Refusal> {
    let arc_curve: HCurve = Arc::new(Curve::Circle(Circle::new(gp::XOY, ARC_RADIUS)?));
    let arc = MakeEdge::curve_params(&arc_curve, 0.0, SWEEP_DEG.to_radians())?
        .edge()?
        .clone();
    let path = MakeWire::from_edges(&[arc])?.wire()?.clone();

    let section = circle_wire(
        Ax2::from_pnt_d(Pnt::new(ARC_RADIUS, 0.0, 0.0), D::Y),
        SECTION_RADIUS,
    )?;

    let mut pipe = MakePipeShell::new(&path);
    pipe.set_mode_frenet(true)?;
    pipe.add(section.as_shape(), false, false)?;
    pipe.build()?;
    if !pipe.is_done() {
        return Err("MakePipeShell could not sweep the circle".into());
    }
    if !pipe.make_solid()? {
        return Err("the swept pipe did not close into a solid".into());
    }
    Ok(pipe.shape().clone())
}
