use crate::helpers::*;
use crate::Refusal;
use occt_fillet::MakeFillet;
use occt_geom::{Circle, Curve};
use occt_gp::{Ax2, Dir, Pnt};
use occt_topo::brep::tool as bt;
use occt_topo::{Edge, Shape};

const HALF_SIDE: f64 = 10.0;
const THICKNESS: f64 = 2.0;
const HOLE_RADIUS: f64 = 3.0;
const RADIUS: f64 = 1.0;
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
    let plate = box_corners(
        Pnt::new(-HALF_SIDE, -HALF_SIDE, 0.0),
        Pnt::new(HALF_SIDE, HALF_SIDE, THICKNESS),
    )?;
    // The drill runs 1 past both faces of the plate.
    let drill = cylinder(
        Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, -1.0), Dir::DZ),
        HOLE_RADIUS,
        THICKNESS + 2.0,
    )?;
    let part = cut(&plate, &drill)?;

    let mut fillet = MakeFillet::new(part.clone());
    // The hole's two rims: the circles of the hole's radius.
    for edge in all_edges(&part) {
        if let Some(circle) = edge_circle(&edge)? {
            if (circle.radius() - HOLE_RADIUS).abs() < TOLERANCE {
                fillet.add_radius(RADIUS, &edge);
            }
        }
    }
    if fillet.nb_contours() != 2 {
        return Err(Refusal(format!(
            "{} rims of radius {}",
            fillet.nb_contours(),
            HOLE_RADIUS
        )));
    }
    fillet.build();
    if !fillet.is_done() {
        return Err("MakeFillet could not round the hole's two rims".into());
    }
    Ok(fillet.shape()?.clone())
}
