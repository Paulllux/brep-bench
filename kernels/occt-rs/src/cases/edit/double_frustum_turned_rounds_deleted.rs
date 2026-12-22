use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Ax1, Dir, Pnt};
use occt_topo::{Face, Shape};
use std::f64::consts::PI;

pub fn build() -> Result<Shape, Refusal> {
    let upper = rotate(
        &frustum_z((0.0, 0.0, 4.0), 5.0, 2.0, 4.0)?,
        Ax1::new(Pnt::new(0.0, 0.0, 0.0), Dir::DZ),
        2.0,
    )?;
    let b = fuse(&frustum_z((0.0, 0.0, 0.0), 3.0, 5.0, 4.0)?, &upper)?;
    let edges = edges_where(&b, on_circle((0.0, 0.0, 4.0), 5.0));
    let r = fillet_edges(&b, &edges, 1.0)?;
    let mut faces: Vec<Face> = Vec::new();
    for k in 0..8 {
        let t = 0.1 + (k as f64) * PI / 4.0;
        let f = nearest_face(
            &r,
            Pnt::new(
                4.825138920703175 * t.cos(),
                4.825138920703175 * t.sin(),
                3.984232786315833,
            ),
        )?;
        if !faces.iter().any(|g| g.as_shape().is_same(f.as_shape())) {
            faces.push(f);
        }
    }
    defeature(&r, &faces)
}
