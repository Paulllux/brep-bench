use crate::helpers::*;
use crate::Refusal;
use occt_brepfill::api::ThruSections;
use occt_gp::Pnt;
use occt_topo::{Shape, Wire};

const HEIGHT: f64 = 40.0;
const DRAFT: f64 = 2.0;
const ROUND: f64 = 8.0;
const BAR_A: f64 = 60.0;
const BAR_B: f64 = 20.0;

fn rectangle(a: f64, b: f64, z: f64) -> Result<Wire, Refusal> {
    polygon_wire(&[
        Pnt::new(-a, -b, z),
        Pnt::new(a, -b, z),
        Pnt::new(a, b, z),
        Pnt::new(-a, b, z),
    ])
}

fn bar(a: f64, b: f64) -> Result<Shape, Refusal> {
    let inset = HEIGHT * DRAFT.to_radians().tan();
    let mut loft = ThruSections::new(true, true, 1e-6);
    loft.add_wire(&rectangle(a, b, 0.0)?);
    loft.add_wire(&rectangle(a - inset, b - inset, HEIGHT)?);
    loft.build()?;
    if !loft.is_done() {
        return Err("ThruSections could not loft the bar".into());
    }
    let sharp = loft.shape().clone();
    let edges = all_edges(&sharp);
    fillet_edges(&sharp, &edges, ROUND)
}

pub fn build() -> Result<Shape, Refusal> {
    let b1 = bar(BAR_A, BAR_B)?;
    let b2 = bar(BAR_B, BAR_A)?;
    let cross = fuse(&b1, &b2)?;
    let creases: Vec<_> = all_edges(&cross)
        .into_iter()
        .filter(|e| {
            edge_midpoint(e).is_some_and(|p| {
                (p.x().abs() - p.y().abs()).abs() < 1e-6
                    && p.x().abs() < BAR_B
                    && (p.z() - HEIGHT / 2.0).abs() < HEIGHT / 4.0
            })
        })
        .collect();
    if creases.len() != 4 {
        return Err(Refusal(format!("found {} inside creases, not 4", creases.len())));
    }
    fillet_edges(&cross, &creases, ROUND)
}
