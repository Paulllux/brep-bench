use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::{Face, Shape};

pub fn build() -> Result<Shape, Refusal> {
    let solid = box_corners(Pnt::new(0.0, 0.0, 0.0), Pnt::new(20.0, 12.0, 8.0))?;
    let upright = edges_where(&solid, |m| (m.z() - 4.0).abs() < 1e-5);
    let solid = fillet_edges(&solid, &upright, 3.0)?;
    let top_rim = edges_where(&solid, |m| (m.z() - 8.0).abs() < 1e-5);
    let solid = fillet_edges(&solid, &top_rim, 1.0)?;

    let q = 0.5_f64.sqrt();
    let (s, a) = (q, 1.0 - q);
    let corner = |cx: f64, cy: f64, dx: f64, dy: f64| {
        Pnt::new(cx + dx * (2.0 + s), cy + dy * (2.0 + s), 7.0 + s)
    };
    let pts = [
        Pnt::new(10.0, a, 7.0 + s),
        Pnt::new(10.0, 12.0 - a, 7.0 + s),
        Pnt::new(a, 6.0, 7.0 + s),
        Pnt::new(20.0 - a, 6.0, 7.0 + s),
        corner(3.0, 3.0, -q, -q),
        corner(17.0, 3.0, q, -q),
        corner(17.0, 9.0, q, q),
        corner(3.0, 9.0, -q, q),
    ];
    let mut chain: Vec<Face> = Vec::new();
    for p in pts {
        let f = nearest_face(&solid, p)?;
        if !chain.iter().any(|g| g.as_shape().is_same(f.as_shape())) {
            chain.push(f);
        }
    }
    defeature(&solid, &chain)
}
