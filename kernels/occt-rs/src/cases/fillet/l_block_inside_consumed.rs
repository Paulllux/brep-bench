use crate::helpers::*;
use crate::Refusal;
use occt_fillet::MakeFillet;
use occt_gp::{Pnt, Vec3};
use occt_topo::brep::tool as bt;
use occt_topo::{top_exp, Shape};

const SECTION: [(f64, f64); 6] = [
    (0.0, 0.0),
    (10.0, 0.0),
    (10.0, 3.0),
    (3.0, 3.0),
    (3.0, 10.0),
    (0.0, 10.0),
];
const DEPTH: f64 = 10.0;
const INSIDE: (f64, f64) = (3.0, 3.0);
const RADIUS: f64 = 7.0;
const TOLERANCE: f64 = 1e-7;

fn at_inside_corner(p: Pnt) -> bool {
    (p.x() - INSIDE.0).abs() < TOLERANCE && (p.z() - INSIDE.1).abs() < TOLERANCE
}

pub fn build() -> Result<Shape, Refusal> {
    let pts: Vec<Pnt> = SECTION.iter().map(|&(x, z)| Pnt::new(x, 0.0, z)).collect();
    let section = polygon_face(&pts)?;
    let block = extrude(section.as_shape(), Vec3::new(0.0, DEPTH, 0.0))?;

    let mut fillet = MakeFillet::new(block.clone());
    // The inside edge runs along y; both its ends are at x = 3, z = 3.
    for edge in all_edges(&block) {
        let (v1, v2) = top_exp::vertices(&edge, false);
        if v1.is_null() || v2.is_null() {
            continue;
        }
        if at_inside_corner(bt::pnt(&v1)) && at_inside_corner(bt::pnt(&v2)) {
            fillet.add_radius(RADIUS, &edge);
        }
    }
    if fillet.nb_contours() != 1 {
        return Err(Refusal(format!(
            "{} edges at the inside corner",
            fillet.nb_contours()
        )));
    }
    fillet.build();
    if !fillet.is_done() {
        return Err("MakeFillet could not round the inside edge".into());
    }
    Ok(fillet.shape()?.clone())
}
