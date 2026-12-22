use crate::helpers::*;
use crate::Refusal;
use occt_fillet::MakeFillet;
use occt_geom::{Circle, Curve};
use occt_gp::{Ax2, Dir, Pnt};
use occt_topo::brep::tool as bt;
use occt_topo::{Edge, Shape};

const HALF_SIDE: f64 = 20.0;
const THICKNESS: f64 = 4.0;
const BOSS_RADIUS: f64 = 5.0;
const BOSS_HEIGHT: f64 = 4.0;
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
    let plate = box_corners(
        Pnt::new(-HALF_SIDE, -HALF_SIDE, 0.0),
        Pnt::new(HALF_SIDE, HALF_SIDE, THICKNESS),
    )?;
    let boss = cylinder(
        Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, THICKNESS), Dir::DZ),
        BOSS_RADIUS,
        BOSS_HEIGHT,
    )?;
    let part = fuse(&plate, &boss)?;

    let mut fillet = MakeFillet::new(part.clone());
    // The boss's two circles, at its root and its top; the plate's edges are all straight.
    for edge in all_edges(&part) {
        if let Some(circle) = edge_circle(&edge)? {
            if (circle.radius() - BOSS_RADIUS).abs() < TOLERANCE {
                fillet.add_radius(RADIUS, &edge);
            }
        }
    }
    if fillet.nb_contours() != 2 {
        return Err(Refusal(format!(
            "{} circles of radius {}",
            fillet.nb_contours(),
            BOSS_RADIUS
        )));
    }
    fillet.build();
    if !fillet.is_done() {
        return Err("MakeFillet could not round the boss's root and rim".into());
    }
    Ok(fillet.shape()?.clone())
}
