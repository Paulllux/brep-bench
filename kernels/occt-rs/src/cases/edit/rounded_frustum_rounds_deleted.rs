use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let solid = frustum_z((0.0, 0.0, 0.0), 6.0, 3.0, 6.0)?;
    let mut rims = edges_where(&solid, on_circle((0.0, 0.0, 6.0), 3.0));
    rims.extend(edges_where(&solid, on_circle((0.0, 0.0, 0.0), 6.0)));
    let solid = fillet_edges(&solid, &rims, 1.5)?;
    let f1 = nearest_face(&solid, Pnt::new(0.0, -2.861545685053858, 5.77597621252806))?;
    let f2 = nearest_face(&solid, Pnt::new(0.0, -4.848925229403217, 0.7114033318212998))?;
    defeature(&solid, &[f1, f2])
}
