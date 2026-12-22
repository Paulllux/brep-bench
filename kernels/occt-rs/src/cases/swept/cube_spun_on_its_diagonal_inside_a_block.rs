//! A void spun by a cube turned about its long diagonal inside a block.

use crate::helpers::{box_corners, cut, revolve};
use crate::sweep::{found, outward};
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeSolid, MakeWire};
use occt_brepbuilder2::brep_lib::orient_closed_solid;
use occt_gp::{Ax1, Dir, Pnt};
use occt_topo::{Shape, ShapeEnum, Shell};
use std::f64::consts::PI;

pub fn build() -> Result<Shape, Refusal> {
    // The cube's edges from (-1,-1,-1) to (1,1,1) sweep the exact envelope of the spun cube:
    // bottom cone (A->B), hyperboloid of one sheet (skew edge B->C), and top cone (C->D).
    let a = Pnt::new(-1.0, -1.0, -1.0);
    let b = Pnt::new(1.0, -1.0, -1.0);
    let c = Pnt::new(1.0, 1.0, -1.0);
    let d = Pnt::new(1.0, 1.0, 1.0);
    let e1 = MakeEdge::from_points(&a, &b)?.edge()?.clone();
    let e2 = MakeEdge::from_points(&b, &c)?.edge()?.clone();
    let e3 = MakeEdge::from_points(&c, &d)?.edge()?.clone();
    let profile = MakeWire::from_edges(&[e1, e2, e3])?.wire()?.clone();

    let diagonal = Ax1::new(a, Dir::new(1.0, 1.0, 1.0)?);
    let rev = revolve(profile.as_shape(), diagonal, 2.0 * PI)?;
    let shells = found(&rev, ShapeEnum::Shell);
    if shells.len() != 1 {
        return Err("revolving the cube's profile did not produce a single shell".into());
    }
    let sh = Shell::from_shape_unchecked(shells[0].clone());
    let mut void_solid = MakeSolid::from_shells(&[sh])?.solid().clone();
    let _ = orient_closed_solid(&mut void_solid);
    let void_shape = outward(void_solid.as_shape())?;

    let block = box_corners(Pnt::new(-3.0, -3.0, -3.0), Pnt::new(3.0, 3.0, 3.0))?;
    cut(&block, &void_shape)
}
