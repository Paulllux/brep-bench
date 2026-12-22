use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Ax2, Dir, Pnt};
use occt_topo::Shape;

const OUTER: f64 = 5.0;
const INNER: f64 = 2.0;
const STANDOFF_Y0: f64 = 5.0;
const STANDOFF_Y1: f64 = 13.0;
const AXES: [(f64, f64); 4] = [(26.0, 14.0), (-26.0, 14.0), (-26.0, -14.0), (26.0, -14.0)];

pub fn build() -> Result<Shape, Refusal> {
    let block = box_corners(Pnt::new(-36.0, 0.0, -24.0), Pnt::new(36.0, 16.0, 24.0))?;
    let pocket = box_corners(Pnt::new(-33.0, 0.0, -21.0), Pnt::new(33.0, 13.0, 21.0))?;
    let mut tray = cut(&block, &pocket)?;

    let height = STANDOFF_Y1 - STANDOFF_Y0;
    for &(x, z) in &AXES {
        let axis = Ax2::from_pnt_dir(Pnt::new(x, STANDOFF_Y0, z), Dir::DY);
        let outer = cylinder(axis, OUTER, height)?;
        let inner = cylinder(axis, INNER, height)?;
        let tube = cut(&outer, &inner)?;
        tray = fuse(&tray, &tube)?;
    }
    Ok(tray)
}
