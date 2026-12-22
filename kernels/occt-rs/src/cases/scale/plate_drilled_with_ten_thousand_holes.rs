use crate::helpers::*;
use crate::Refusal;
use occt_bop::Cut;
use occt_gp::{Ax2, Pnt, D};
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let plate = box_corners(Pnt::new(0.0, 0.0, 0.0), Pnt::new(400.0, 400.0, 2.0))?;
    let mut drills = Vec::with_capacity(10_000);
    for i in 0..100 {
        for j in 0..100 {
            let axis = Ax2::from_pnt_d(Pnt::new(2.0 + 4.0 * i as f64, 2.0 + 4.0 * j as f64, -1.0), D::Z);
            drills.push(cylinder(axis, 1.5, 4.0)?);
        }
    }
    let mut cut_op = Cut::empty();
    cut_op.inner_mut().set_arguments(vec![plate]);
    cut_op.inner_mut().set_tools(drills);
    cut_op.inner_mut().set_run_parallel(true);
    cut_op.build();
    if !cut_op.is_done() {
        return Err("Cut declined the ten thousand drills".into());
    }
    Ok(cut_op.shape().clone())
}
