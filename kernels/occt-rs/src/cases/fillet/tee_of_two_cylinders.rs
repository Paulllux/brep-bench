use crate::helpers::*;
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt};
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let bar = cylinder(Ax2::from_pnt_dir(Pnt::new(-20.0, 0.0, 0.0), gp::DX), 6.0, 40.0)?;
    let stem = cylinder(Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, 0.0), gp::DZ), 3.0, 15.0)?;
    let tee = fuse(&bar, &stem)?;
    let junction: Vec<_> = all_edges(&tee)
        .into_iter()
        .filter(|e| {
            edge_midpoint(e).is_some_and(|p| {
                (p.x() * p.x() + p.y() * p.y() - 9.0).abs() < 1e-6
                    && (p.y() * p.y() + p.z() * p.z() - 36.0).abs() < 1e-6
            })
        })
        .collect();
    fillet_edges(&tee, &junction, 1.0)
}
