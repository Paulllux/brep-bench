use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::MakeSolid;
use occt_gp::{Ax2, Dir, Pnt};
use occt_sewing::Sewing;
use occt_topo::{Explorer, Shape, ShapeEnum, Shell};

const SIZE: f64 = 10.0;
const CHAMFER: f64 = SIZE - 2.0;

fn octahedron() -> Result<Shape, Refusal> {
    let mut sewing = Sewing::new(1e-6, true, true, true, false);
    for &sx in &[1.0_f64, -1.0] {
        for &sy in &[1.0_f64, -1.0] {
            for &sz in &[1.0_f64, -1.0] {
                let pts = [
                    Pnt::new(sx * SIZE, 0.0, 0.0),
                    Pnt::new(0.0, sy * SIZE, 0.0),
                    Pnt::new(0.0, 0.0, sz * SIZE),
                ];
                sewing.add(polygon_face(&pts)?.as_shape())?;
            }
        }
    }
    sewing.perform()?;
    let sewed = sewing.sewed_shape().clone();
    let shell = if sewed.shape_type() == ShapeEnum::Shell {
        Shell::from_shape_unchecked(sewed)
    } else {
        let ex = Explorer::find(&sewed, ShapeEnum::Shell);
        if !ex.more() {
            return Err("Sewing produced no shell for octahedron".into());
        }
        Shell::from_shape_unchecked(ex.current().clone())
    };
    let ms = MakeSolid::from_shells(&[shell])?;
    let mut solid = ms.solid().clone();
    let _ = occt_brepbuilder2::brep_lib::orient_closed_solid(&mut solid);
    Ok(solid.into_shape())
}


fn half_space_box(point: Pnt, normal: Dir) -> Result<Shape, Refusal> {
    let ax = Ax2::from_pnt_dir(point, normal);
    let vx = ax.x_direction();
    let vy = ax.y_direction();
    let half = 50.0;
    let origin = Pnt::new(
        point.x() - half * (vx.x() + vy.x()),
        point.y() - half * (vx.y() + vy.y()),
        point.z() - half * (vx.z() + vy.z()),
    );
    let box_ax = Ax2::new(origin, normal, *vx)?;
    box_axes(box_ax, 2.0 * half, 2.0 * half, 50.0)
}

pub fn build() -> Result<Shape, Refusal> {
    let mut solid = octahedron()?;
    for &(u, v) in &[(0usize, 1usize), (1, 2), (2, 0)] {
        for &su in &[1.0_f64, -1.0] {
            for &sv in &[1.0_f64, -1.0] {
                let mut n = [0.0; 3];
                n[u] = su;
                n[v] = sv;
                let mut p = [0.0; 3];
                p[u] = su * CHAMFER;
                let tool = half_space_box(Pnt::new(p[0], p[1], p[2]), Dir::new(n[0], n[1], n[2])?)?;
                solid = cut(&solid, &tool)?;
            }
        }
    }
    Ok(solid)
}
