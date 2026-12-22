use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_fillet::MakeFillet;
use occt_geom::{Circle, Curve, GeomCurve, Plane, Surface};
use occt_gp::{gp, Ax2, Pnt, Vec3};
use occt_topo::brep::tool as bt;
use occt_topo::{top_exp, Edge, Shape};
use std::f64::consts::PI;
use std::sync::Arc;

const HALF: f64 = 25.0;
const CORNER: f64 = 4.0;
const FLOOR: f64 = 6.0;
const TOP: f64 = 16.0;
const ROUND: f64 = 6.0;
const TOLERANCE: f64 = 1e-7;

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


fn is_line(edge: &Edge) -> Result<bool, Refusal> {
    let (Some(c), _, _) = bt::curve_transformed(edge)? else {
        return Ok(false);
    };
    let mut cur = c.as_ref();
    while let Curve::Trimmed(t) = cur {
        cur = t.basis_curve().as_ref();
    }
    Ok(matches!(cur, Curve::Line(_)))
}

fn outline() -> Result<Vec<Edge>, Refusal> {
    let a = HALF;
    let r = CORNER;
    let c = a - r;
    let line = |p0: (f64, f64), p1: (f64, f64)| -> Result<Edge, Refusal> {
        Ok(MakeEdge::from_points(&Pnt::new(p0.0, p0.1, 0.0), &Pnt::new(p1.0, p1.1, 0.0))?
            .edge()?
            .clone())
    };
    let arc = |cx: f64, cy: f64, a0: f64, a1: f64| -> Result<Edge, Refusal> {
        let circ = Arc::new(Curve::Circle(Circle::new(
            Ax2::from_pnt_dir(Pnt::new(cx, cy, 0.0), gp::DZ),
            r,
        )?));
        Ok(MakeEdge::curve_params(&circ, a0, a1)?.edge()?.clone())
    };
    Ok(vec![
        line((-c, -a), (0.0, -a))?,
        line((0.0, -a), (c, -a))?,
        arc(c, -c, -0.5 * PI, 0.0)?,
        line((a, -c), (a, 0.0))?,
        line((a, 0.0), (a, c))?,
        arc(c, c, 0.0, 0.5 * PI)?,
        line((c, a), (0.0, a))?,
        line((0.0, a), (-c, a))?,
        arc(-c, c, 0.5 * PI, PI)?,
        line((-a, c), (-a, 0.0))?,
        line((-a, 0.0), (-a, -c))?,
        arc(-c, -c, PI, 1.5 * PI)?,
    ])
}

pub fn build() -> Result<Shape, Refusal> {
    let wire = MakeWire::from_edges(&outline()?)?.wire()?.clone();
    let pl = Arc::new(Surface::Plane(Plane::from_pnt_dir(Pnt::new(0.0, 0.0, 0.0), gp::DZ)));
    let face = MakeFace::surface_wire(&pl, &wire, true)?.face_result()?.clone();
    let prism = extrude(face.as_shape(), Vec3::new(0.0, 0.0, TOP - FLOOR + 1.0))?;
    let pocket = translate(&prism, 0.0, 0.0, FLOOR)?;
    let block = box_corners(Pnt::new(-40.0, -40.0, 0.0), Pnt::new(40.0, 40.0, TOP))?;
    let part = cut(&block, &pocket)?;

    let rim = edges_at_height(&part, FLOOR)?;
    let mut fillet = MakeFillet::new(part);
    for edge in &rim {
        if is_line(edge)? {
            let (v1, _) = top_exp::vertices(edge, false);
            let first = bt::pnt(&v1);
            let at_middle = first.x().abs() < TOLERANCE || first.y().abs() < TOLERANCE;
            if at_middle {
                fillet.add_variable(ROUND, CORNER, edge);
            } else {
                fillet.add_variable(CORNER, ROUND, edge);
            }
        } else {
            fillet.add_radius(CORNER, edge);
        }
    }
    fillet.build();
    if !fillet.is_done() {
        return Err("MakeFillet could not round the floor's rim".into());
    }
    Ok(fillet.shape()?.clone())
}
