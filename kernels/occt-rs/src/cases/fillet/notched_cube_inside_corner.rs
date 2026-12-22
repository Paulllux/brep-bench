use crate::helpers::*;
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::brep::tool as bt;
use occt_topo::{top_exp, Shape};

fn on_two_inside_faces(p: Pnt) -> bool {
    let count = usize::from((p.x() - 10.0).abs() < 1e-9)
        + usize::from((p.y() - 10.0).abs() < 1e-9)
        + usize::from((p.z() - 10.0).abs() < 1e-9);
    count >= 2
}

pub fn build() -> Result<Shape, Refusal> {
    let cube = box_from_origin(20.0, 20.0, 20.0)?;
    let notch = box_corners(Pnt::new(10.0, 10.0, 10.0), Pnt::new(21.0, 21.0, 21.0))?;
    let notched = cut(&cube, &notch)?;
    let edges: Vec<_> = all_edges(&notched)
        .into_iter()
        .filter(|e| {
            let (v1, v2) = top_exp::vertices(e, false);
            !v1.is_null()
                && !v2.is_null()
                && on_two_inside_faces(bt::pnt(&v1))
                && on_two_inside_faces(bt::pnt(&v2))
        })
        .collect();
    fillet_edges(&notched, &edges, 3.0)
}
