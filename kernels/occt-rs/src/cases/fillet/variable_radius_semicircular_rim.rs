use crate::helpers::*;
use crate::Refusal;
use occt_fillet::MakeFillet;
use occt_geom::{Curve, GeomCurve};
use occt_gp::{gp, Ax2, Dir, Pnt};
use occt_prim::api::MakeOneAxis;
use occt_topo::brep::tool as bt;
use occt_topo::{top_exp, Edge, Shape};
use std::f64::consts::PI;

const RADIUS: f64 = 5.0;
const HEIGHT: f64 = 6.0;
const RADIUS_START: f64 = 1.0;
const RADIUS_END: f64 = 2.0;

fn edges_at_height(solid: &Shape, z: f64) -> Result<Vec<Edge>, Refusal> {
    let mut out = Vec::new();
    for edge in all_edges(solid) {
        let (Some(c), a, b) = bt::curve_transformed(&edge)? else {
            continue;
        };
        let mut ok = true;
        for k in 0..=8 {
            let t = a + (b - a) * (k as f64) / 8.0;
            if (c.value(t)?.z() - z).abs() >= 1e-7 {
                ok = false;
                break;
            }
        }
        if ok {
            out.push(edge);
        }
    }
    Ok(out)
}


fn is_circle(edge: &Edge) -> Result<bool, Refusal> {
    let (Some(c), _, _) = bt::curve_transformed(edge)? else {
        return Ok(false);
    };
    let mut cur = c.as_ref();
    while let Curve::Trimmed(t) = cur {
        cur = t.basis_curve().as_ref();
    }
    Ok(matches!(cur, Curve::Circle(_)))
}

pub fn build() -> Result<Shape, Refusal> {
    let frame = Ax2::new(Pnt::new(0.0, 0.0, 0.0), gp::DZ, Dir::new(0.0, -1.0, 0.0)?)?;
    let solid = MakeOneAxis::cylinder_axes_angle(frame, RADIUS, HEIGHT, PI)?
        .solid()?
        .into_shape();
    let mut rims = Vec::new();
    for e in edges_at_height(&solid, HEIGHT)? {
        if is_circle(&e)? {
            rims.push(e);
        }
    }
    if rims.len() != 1 {
        return Err(Refusal(format!("{} circular rim edges found", rims.len())));
    }
    let rim = rims.remove(0);
    let (v1, _) = top_exp::vertices(&rim, false);
    let first = bt::pnt(&v1);
    let mut fillet = MakeFillet::new(solid);
    if first.y() < 0.0 {
        fillet.add_variable(RADIUS_START, RADIUS_END, &rim);
    } else {
        fillet.add_variable(RADIUS_END, RADIUS_START, &rim);
    }
    fillet.build();
    if !fillet.is_done() {
        return Err("MakeFillet could not round the half circle with a growing radius".into());
    }
    Ok(fillet.shape()?.clone())
}
