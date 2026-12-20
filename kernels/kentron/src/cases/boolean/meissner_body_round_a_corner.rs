//! A Meissner body of width 10: the Reuleaux tetrahedron of the four balls of radius 10 about
//! A = (0, 0, 0), B = (10, 0, 0), C = (5, 5√3, 0), D = (5, 5√3/3, 10√(2/3)), with the three edges
//! at A (AB, AC, AD) rounded. Each edge XY (its opposite corners Z, W) is replaced, within the
//! wedge about the line XY opposite the edge ZW, by the spindle-torus lemon: the segment of the
//! disc of radius 10 whose centre is 5√3 from XY's midpoint on the far side, turned about XY.
//! What of the solid lies in the wedge (two half-spaces in common) and outside the lemon is cut
//! away, edge by edge.
use crate::shared::boolean::meissner;
use crate::Refusal;
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> Result<Shape, Refusal> {
    meissner(m, &[(0, 1), (0, 2), (0, 3)])
}
