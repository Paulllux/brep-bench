use crate::helpers::*;
use crate::Refusal;
use occt_geom::Curve;
use occt_gp::{gp, Ax2, Pnt};
use occt_topo::brep::tool as bt;
use occt_topo::{Edge, Shape};

const AXIS_X: f64 = 45.0;
const AXIS_Y: f64 = 0.0;
const POST_RADIUS: f64 = 15.0;
const POST_TOP: f64 = 40.0;
const HOLE_RADIUS: f64 = 6.0;
const CHAMFER: f64 = 1.5;

fn on_rim(edge: &Edge) -> Result<bool, Refusal> {
    let (Some(c), _, _) = bt::curve_transformed(edge)? else {
        return Ok(false);
    };
    let mut cur = c.as_ref();
    while let Curve::Trimmed(t) = cur {
        cur = t.basis_curve().as_ref();
    }
    if let Curve::Circle(circ) = cur {
        let centre = circ.location();
        return Ok((circ.radius() - HOLE_RADIUS).abs() < 1e-7
            && (centre.x() - AXIS_X).abs() < 1e-7
            && (centre.y() - AXIS_Y).abs() < 1e-7
            && centre.z().abs().min((centre.z() - POST_TOP).abs()) < 1e-7);
    }
    Ok(false)
}

pub fn build() -> Result<Shape, Refusal> {
    let plate = box_at(Pnt::new(-50.0, -50.0, 0.0), 100.0, 100.0, 20.0)?;
    let post = cylinder(
        Ax2::from_pnt_dir(Pnt::new(AXIS_X, AXIS_Y, 0.0), gp::DZ),
        POST_RADIUS,
        POST_TOP,
    )?;
    let joined = fuse(&plate, &post)?;
    let body = unify(&joined)?;
    let drill = cylinder(
        Ax2::from_pnt_dir(Pnt::new(AXIS_X, AXIS_Y, -1.0), gp::DZ),
        HOLE_RADIUS,
        POST_TOP + 2.0,
    )?;
    let body = cut(&body, &drill)?;
    let mut rims = Vec::new();
    for e in all_edges(&body) {
        if on_rim(&e)? {
            rims.push(e);
        }
    }
    chamfer_edges(&body, &rims, CHAMFER)
}
