use crate::helpers::*;
use crate::Refusal;
use occt_geom::GeomCurve;
use occt_gp::{gp, Ax2, Pnt};
use occt_topo::brep::tool as bt;
use occt_topo::{Edge, Shape};

const HALF_LENGTH: f64 = 40.0;
const HALF_WIDTH: f64 = 25.0;
const THICKNESS: f64 = 13.0;
const CORNER: f64 = 10.0;
const LUG: f64 = 9.0;
const BLEND: f64 = 8.0;
const RIM: f64 = 2.0;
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


fn uprights(solid: &Shape, places: &[(f64, f64)]) -> Vec<Edge> {
    all_edges(solid)
        .into_iter()
        .filter(|e| {
            edge_midpoint(e).is_some_and(|p| {
                (p.z() - THICKNESS / 2.0).abs() < TOLERANCE
                    && places
                        .iter()
                        .any(|&(x, y)| (p.x() - x).abs() < TOLERANCE && (p.y() - y).abs() < TOLERANCE)
            })
        })
        .collect()
}

pub fn build() -> Result<Shape, Refusal> {
    let plate = box_corners(
        Pnt::new(-HALF_LENGTH, -HALF_WIDTH, 0.0),
        Pnt::new(HALF_LENGTH, HALF_WIDTH, THICKNESS),
    )?;
    let corners = [
        (-HALF_LENGTH, -HALF_WIDTH),
        (-HALF_LENGTH, HALF_WIDTH),
        (HALF_LENGTH, -HALF_WIDTH),
        (HALF_LENGTH, HALF_WIDTH),
    ];
    let plate = fillet_edges(&plate, &uprights(&plate, &corners), CORNER)?;
    let lug = cylinder(
        Ax2::from_pnt_dir(Pnt::new(0.0, HALF_WIDTH, 0.0), gp::DZ),
        LUG,
        THICKNESS,
    )?;
    let part = unify(&fuse(&plate, &lug)?)?;
    let roots = uprights(&part, &[(-LUG, HALF_WIDTH), (LUG, HALF_WIDTH)]);
    if roots.len() != 2 {
        return Err(Refusal(format!("{} uprights where lug meets plate", roots.len())));
    }
    let blended = fillet_edges(&part, &roots, BLEND)?;
    let bottom = edges_at_height(&blended, 0.0)?;
    if bottom.is_empty() {
        return Err("no edges on bottom rim".into());
    }
    fillet_edges(&blended, &bottom, RIM)
}
