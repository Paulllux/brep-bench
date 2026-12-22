use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;
use std::f64::consts::SQRT_2;

pub fn build() -> Result<Shape, Refusal> {
    let solid = cyl_z((0.0, 0.0, 0.0), 6.0, 10.0)?;
    let mut rims = edges_where(&solid, on_circle((0.0, 0.0, 10.0), 6.0));
    rims.extend(edges_where(&solid, on_circle((0.0, 0.0, 0.0), 6.0)));
    let solid = fillet_edges(&solid, &rims, 2.0)?;
    let f1 = nearest_face(&solid, Pnt::new(0.0, -(4.0 + SQRT_2), 8.0 + SQRT_2))?;
    let f2 = nearest_face(&solid, Pnt::new(0.0, -(4.0 + SQRT_2), 2.0 - SQRT_2))?;
    defeature(&solid, &[f1, f2])
}
