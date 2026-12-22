use crate::helpers::*;
use crate::Refusal;
use occt_fillet::MakeChamfer;
use occt_geom::{Circle, Curve};
use occt_topo::brep::tool as bt;
use occt_topo::{Edge, Shape};

const CYLINDER_RADIUS: f64 = 5.0;
const HEIGHT: f64 = 10.0;
const DISTANCE: f64 = 5.0;
const TOLERANCE: f64 = 1e-7;

fn edge_circle(edge: &Edge) -> Result<Option<Circle>, Refusal> {
    let (Some(c), _, _) = bt::curve_transformed(edge)? else {
        return Ok(None);
    };
    let mut cur = c.as_ref();
    while let Curve::Trimmed(t) = cur {
        cur = t.basis_curve().as_ref();
    }
    match cur {
        Curve::Circle(circ) => Ok(Some(*circ)),
        _ => Ok(None),
    }
}

pub fn build() -> Result<Shape, Refusal> {
    let cyl = cylinder_z(CYLINDER_RADIUS, HEIGHT)?;
    let mut chamfer = MakeChamfer::new(cyl.clone());
    // The rim is the circle at the top.
    for edge in all_edges(&cyl) {
        if let Some(circle) = edge_circle(&edge)? {
            if (circle.location().z() - HEIGHT).abs() < TOLERANCE {
                chamfer.add_sym(DISTANCE, &edge);
            }
        }
    }
    if chamfer.nb_contours() != 1 {
        return Err(Refusal(format!(
            "{} circles at z = {}",
            chamfer.nb_contours(),
            HEIGHT
        )));
    }
    chamfer.build();
    if !chamfer.is_done() {
        return Err("MakeChamfer could not chamfer the rim to the cylinder's radius".into());
    }
    Ok(chamfer.shape()?.clone())
}
