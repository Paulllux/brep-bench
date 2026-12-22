use crate::helpers::*;
use crate::Refusal;
use occt_geom::GeomCurve;
use occt_gp::{Ax2, Dir, Pnt};
use occt_topo::brep::tool as bt;
use occt_topo::{Edge, Shape};

const EYE: f64 = 14.0;
const HALF: f64 = 5.0;
const ROUND: f64 = 3.0;
const TOLERANCE: f64 = 1e-7;

fn on_junction(edge: &Edge) -> Result<bool, Refusal> {
    let (Some(c), f, l) = bt::curve_transformed(edge)? else {
        return Ok(false);
    };
    let a = c.value(f)?;
    let b = c.value(l)?;
    let x_target = (EYE * EYE - HALF * HALF).sqrt();
    Ok((a.x() - b.x()).abs() < TOLERANCE
        && (a.z() - b.z()).abs() < TOLERANCE
        && (a.z().abs() - HALF).abs() < TOLERANCE
        && (a.x().abs() - x_target).abs() < TOLERANCE)
}

pub fn build() -> Result<Shape, Refusal> {
    let bar = box_corners(Pnt::new(-40.0, -8.0, -HALF), Pnt::new(40.0, 8.0, HALF))?;
    let eye = cylinder(
        Ax2::from_pnt_dir(Pnt::new(0.0, -8.0, 0.0), Dir::new(0.0, 1.0, 0.0)?),
        EYE,
        16.0,
    )?;
    let joined = fuse(&bar, &eye)?;
    let mut found = Vec::new();
    for e in all_edges(&joined) {
        if on_junction(&e)? {
            found.push(e);
        }
    }
    if found.len() != 4 {
        return Err(Refusal(format!("{} junction edges", found.len())));
    }
    fillet_edges(&joined, &found, ROUND)
}
