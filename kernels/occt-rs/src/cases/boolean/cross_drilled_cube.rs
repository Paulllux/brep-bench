use crate::helpers::{box_from_origin, cut, cylinder};
use crate::Refusal;
use occt_gp::{gp, Ax2, Dir, Pnt};
use occt_topo::Shape;

const SIDE: f64 = 30.0;
const RADIUS: f64 = 2.5;
const GRID: [f64; 3] = [7.5, 15.0, 22.5];
const MIDDLE: f64 = 15.0;

fn drill(start: Pnt, axis: Dir) -> Result<Shape, Refusal> {
    cylinder(Ax2::from_pnt_dir(start, axis), RADIUS, SIDE + 2.0)
}

pub fn build() -> Result<Shape, Refusal> {
    let mut cube = box_from_origin(SIDE, SIDE, SIDE)?;
    for &g in &GRID {
        cube = cut(&cube, &drill(Pnt::new(-1.0, g, MIDDLE), gp::DX)?)?;
    }
    for &g in &GRID {
        cube = cut(&cube, &drill(Pnt::new(g, -1.0, MIDDLE), gp::DY)?)?;
    }
    for &x in &GRID {
        for &y in &GRID {
            cube = cut(&cube, &drill(Pnt::new(x, y, -1.0), gp::DZ)?)?;
        }
    }
    Ok(cube)
}
