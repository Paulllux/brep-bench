use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;
use std::f64::consts::SQRT_2;

pub fn build() -> Result<Shape, Refusal> {
    let cube = box_corners(Pnt::new(0.0, 0.0, 0.0), Pnt::new(10.0, 10.0, 10.0))?;
    let mut edges = Vec::new();
    for m in [(5.0, 10.0, 10.0), (10.0, 5.0, 10.0), (10.0, 10.0, 5.0)] {
        edges.extend(edges_where(&cube, middle_at(m)));
    }
    let cube = fillet_edges(&cube, &edges, 2.0)?;
    let s = 8.0 + SQRT_2;
    let t = 8.0 + 2.0 / 3.0_f64.sqrt();
    let pts = [
        Pnt::new(4.0, s, s),
        Pnt::new(s, 4.0, s),
        Pnt::new(s, s, 4.0),
        Pnt::new(t, t, t),
    ];
    let mut blends = Vec::new();
    for p in pts {
        blends.push(nearest_face(&cube, p)?);
    }
    defeature(&cube, &blends)
}
