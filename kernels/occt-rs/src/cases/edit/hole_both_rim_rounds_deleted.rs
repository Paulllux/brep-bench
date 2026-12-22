use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;
use std::f64::consts::SQRT_2;

pub fn build() -> Result<Shape, Refusal> {
    let block = box_corners(Pnt::new(0.0, 0.0, 0.0), Pnt::new(20.0, 10.0, 10.0))?;
    let solid = drilled(&block, 10.0, 5.0, 2.0, -1.0, 11.0)?;
    let mut rims = edges_where(&solid, on_circle((10.0, 5.0, 10.0), 2.0));
    rims.extend(edges_where(&solid, on_circle((10.0, 5.0, 0.0), 2.0)));
    let solid = fillet_edges(&solid, &rims, 1.0)?;
    let s = SQRT_2 / 2.0;
    let f1 = nearest_face(&solid, Pnt::new(10.0, 5.0 - (3.0 - s), 9.0 + s))?;
    let f2 = nearest_face(&solid, Pnt::new(10.0, 5.0 - (3.0 - s), 1.0 - s))?;
    defeature(&solid, &[f1, f2])
}
