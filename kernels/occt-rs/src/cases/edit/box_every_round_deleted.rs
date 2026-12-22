use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::{Face, Shape};
use std::f64::consts::SQRT_2;

pub fn build() -> Result<Shape, Refusal> {
    let (a, b, c) = (20.0, 16.0, 12.0);
    let block = box_corners(Pnt::new(0.0, 0.0, 0.0), Pnt::new(a, b, c))?;
    let edges = all_edges(&block);
    let block = fillet_edges(&block, &edges, 2.0)?;
    let near = |u: u8, length: f64, d: f64| if u == 0 { 2.0 - d } else { length - 2.0 + d };
    let s = SQRT_2;
    let t = 2.0 / 3.0_f64.sqrt();
    let mut pts = Vec::new();
    for u in [0u8, 1] {
        for v in [0u8, 1] {
            pts.push(Pnt::new(near(u, a, s), near(v, b, s), c / 2.0));
            pts.push(Pnt::new(a / 2.0, near(u, b, s), near(v, c, s)));
            pts.push(Pnt::new(near(u, a, s), b / 2.0, near(v, c, s)));
            for w in [0u8, 1] {
                pts.push(Pnt::new(near(u, a, t), near(v, b, t), near(w, c, t)));
            }
        }
    }
    let mut blends = Vec::new();
    for p in pts {
        let f = nearest_face(&block, p)?;
        if !blends.iter().any(|g: &Face| g.as_shape().is_same(f.as_shape())) {
            blends.push(f);
        }
    }
    defeature(&block, &blends)
}
