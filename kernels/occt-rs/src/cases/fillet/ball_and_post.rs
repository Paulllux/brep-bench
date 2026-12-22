use crate::helpers::*;
use crate::Refusal;
use occt_fillet::MakeFillet;
use occt_geom::{Circle, Curve};
use occt_gp::Pnt;
use occt_topo::brep::tool as bt;
use occt_topo::{Edge, Shape};

const BALL_RADIUS: f64 = 10.0;
const POST_RADIUS: f64 = 4.0;
const POST_HEIGHT: f64 = 15.0;
const RADIUS: f64 = 2.0;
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
    let ball = sphere(Pnt::new(0.0, 0.0, 0.0), BALL_RADIUS)?;
    let post = cylinder_z(POST_RADIUS, POST_HEIGHT)?;
    let part = fuse(&ball, &post)?;

    let mut fillet = MakeFillet::new(part.clone());
    // Where the post leaves the ball: the circle of the post's radius below its top.
    for edge in all_edges(&part) {
        if let Some(circle) = edge_circle(&edge)? {
            if (circle.radius() - POST_RADIUS).abs() < TOLERANCE
                && circle.location().z() < POST_HEIGHT - TOLERANCE
            {
                fillet.add_radius(RADIUS, &edge);
            }
        }
    }
    if fillet.nb_contours() != 1 {
        return Err(Refusal(format!(
            "{} circles where the post leaves",
            fillet.nb_contours()
        )));
    }
    fillet.build();
    if !fillet.is_done() {
        return Err("MakeFillet could not round the post's root".into());
    }
    Ok(fillet.shape()?.clone())
}
