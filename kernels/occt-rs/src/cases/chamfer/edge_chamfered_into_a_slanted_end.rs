use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Ax2, Dir, Pnt};
use occt_topo::Shape;

fn slanted_block() -> Result<Shape, Refusal> {
    let b = box_from_origin(40.0, 20.0, 12.0)?;
    let tg = 20.0_f64.to_radians().tan();
    let tb = 15.0_f64.to_radians().tan();
    let normal = Dir::new(1.0, tg, tb)?;
    let ax = Ax2::from_pnt_dir(Pnt::new(40.0, 0.0, 0.0), normal);
    let vx = ax.x_direction();
    let vy = ax.y_direction();
    let half = 200.0;
    let origin = Pnt::new(
        40.0 - half * (vx.x() + vy.x()),
        -half * (vx.y() + vy.y()),
        -half * (vx.z() + vy.z()),
    );
    let outside_ax = Ax2::new(origin, normal, *vx)?;
    let outside = box_axes(outside_ax, 2.0 * half, 2.0 * half, 200.0)?;
    cut(&b, &outside)
}


pub fn build() -> Result<Shape, Refusal> {
    let solid = slanted_block()?;
    let front_top: Vec<_> = all_edges(&solid)
        .into_iter()
        .filter(|e| {
            edge_midpoint(e)
                .is_some_and(|p| p.y().abs() < 1e-6 && (p.z() - 12.0).abs() < 1e-6)
        })
        .collect();
    chamfer_edges(&solid, &front_top, 3.0)
}
