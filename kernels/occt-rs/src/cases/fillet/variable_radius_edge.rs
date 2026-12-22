//! A cube with one edge rounded from radius 1 at the bottom to radius 2 at the top (linear radius).

use crate::helpers::{all_edges, box_from_origin};
use crate::Refusal;
use occt_fillet::MakeFillet;
use occt_topo::brep::tool as bt;
use occt_topo::{top_exp, Shape};

const SIDE: f64 = 10.0;
const RADIUS_BOTTOM: f64 = 1.0;
const RADIUS_TOP: f64 = 2.0;
const TOL: f64 = 1e-7;

pub fn build() -> Result<Shape, Refusal> {
    let cube = box_from_origin(SIDE, SIDE, SIDE)?;
    let mut mk = MakeFillet::new(cube.clone());
    let mut found = false;
    for edge in all_edges(&cube) {
        let (v1, v2) = top_exp::vertices(&edge, false);
        let p1 = bt::pnt(&v1);
        let p2 = bt::pnt(&v2);
        let on_xy = |p: occt_gp::Pnt| (p.x() - SIDE).abs() < TOL && (p.y() - SIDE).abs() < TOL;
        if on_xy(p1) && on_xy(p2) {
            let (r_start, r_end) = if p1.z() < p2.z() {
                (RADIUS_BOTTOM, RADIUS_TOP)
            } else {
                (RADIUS_TOP, RADIUS_BOTTOM)
            };
            mk.add_variable_linear(r_start, r_end, &edge);
            found = true;
            break;
        }
    }
    if !found {
        return Err(Refusal("edge at x = y = 10 not found".into()));
    }
    mk.build();
    if !mk.is_done() {
        return Err(Refusal(
            "MakeFillet could not round the edge with a linearly growing radius".into(),
        ));
    }
    Ok(mk.shape()?.clone())
}
