use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeWire};
use occt_brepfill::api::ThruSections;
use occt_geom::{Circle, Curve};
use occt_gp::{Ax2, Pnt, D};
use occt_topo::{Shape, Wire};
use std::f64::consts::{FRAC_PI_2, PI};
use std::sync::Arc;

const LENGTH: f64 = 30.0;
const WIDTH: f64 = 20.0;
const HEIGHT: f64 = 10.0;
const RADIUS: f64 = 4.0;
const DRAFT_DEG: f64 = 5.0;

fn rounded_rect_wire(
    cx0: f64,
    cy0: f64,
    cx1: f64,
    cy1: f64,
    r: f64,
    z: f64,
) -> Result<Wire, Refusal> {
    let arc = |cx: f64, cy: f64, u1: f64, u2: f64| -> Result<occt_topo::Edge, Refusal> {
        let ax = Ax2::from_pnt_d_d(Pnt::new(cx, cy, z), D::Z, D::X);
        let c = Arc::new(Curve::Circle(Circle::new(ax, r)?));
        Ok(MakeEdge::curve_params(&c, u1, u2)?.edge()?.clone())
    };
    let seg = |a: Pnt, b: Pnt| -> Result<occt_topo::Edge, Refusal> {
        Ok(MakeEdge::from_points(&a, &b)?.edge()?.clone())
    };

    let edges = [
        seg(Pnt::new(cx0, cy0 - r, z), Pnt::new(cx1, cy0 - r, z))?,
        arc(cx1, cy0, 1.5 * PI, 2.0 * PI)?,
        seg(Pnt::new(cx1 + r, cy0, z), Pnt::new(cx1 + r, cy1, z))?,
        arc(cx1, cy1, 0.0, FRAC_PI_2)?,
        seg(Pnt::new(cx1, cy1 + r, z), Pnt::new(cx0, cy1 + r, z))?,
        arc(cx0, cy1, FRAC_PI_2, PI)?,
        seg(Pnt::new(cx0 - r, cy1, z), Pnt::new(cx0 - r, cy0, z))?,
        arc(cx0, cy0, PI, 1.5 * PI)?,
    ];
    Ok(MakeWire::from_edges(&edges)?.wire()?.clone())
}

pub fn build() -> Result<Shape, Refusal> {
    let r_top = RADIUS - HEIGHT * DRAFT_DEG.to_radians().tan();
    let w_bot = rounded_rect_wire(RADIUS, RADIUS, LENGTH - RADIUS, WIDTH - RADIUS, RADIUS, 0.0)?;
    let w_top = rounded_rect_wire(
        RADIUS,
        RADIUS,
        LENGTH - RADIUS,
        WIDTH - RADIUS,
        r_top,
        HEIGHT,
    )?;

    let mut loft = ThruSections::new(true, true, 1e-6);
    loft.check_compatibility(false);
    loft.add_wire(&w_bot);
    loft.add_wire(&w_top);
    loft.build()?;
    if !loft.is_done() {
        return Err("ThruSections could not build the drafted rounded box".into());
    }
    Ok(loft.shape().clone())
}
