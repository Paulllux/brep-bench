use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Ax2, Dir, Pnt};
use occt_topo::Shape;

const WIDTH: f64 = 10.0;
const DEPTH: f64 = 10.0;
const HEIGHT: f64 = 30.0;
const GROOVE: f64 = 5.0;
const DISTANCE: f64 = 3.0;
const TOLERANCE: f64 = 1e-7;

pub fn build() -> Result<Shape, Refusal> {
    let block = box_from_origin(WIDTH, DEPTH, HEIGHT)?;
    let axis = Ax2::from_pnt_dir(Pnt::new(WIDTH / 2.0, -1.0, HEIGHT), Dir::new(0.0, 1.0, 0.0)?);
    let groove = cylinder(axis, GROOVE, DEPTH + 2.0)?;
    let grooved = cut(&block, &groove)?;
    let knives: Vec<_> = all_edges(&grooved)
        .into_iter()
        .filter(|e| {
            edge_midpoint(e).is_some_and(|p| {
                (p.z() - HEIGHT).abs() < TOLERANCE
                    && p.x().abs().min((p.x() - WIDTH).abs()) < TOLERANCE
            })
        })
        .collect();
    if knives.len() != 2 {
        return Err(Refusal(format!("{} knife edges", knives.len())));
    }
    chamfer_edges(&grooved, &knives, DISTANCE)
}
