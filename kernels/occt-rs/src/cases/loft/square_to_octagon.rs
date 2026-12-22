use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::MakeSolid;
use occt_brepbuilder2::brep_lib::orient_closed_solid;
use occt_gp::Pnt;
use occt_sewing::Sewing;
use occt_topo::top_exp::Explorer;
use occt_topo::{Face, Shape, ShapeEnum, Shell};

const HEIGHT: f64 = 30.0;
const SQUARE: [[f64; 2]; 4] = [
    [20.0, -20.0],
    [20.0, 20.0],
    [-20.0, 20.0],
    [-20.0, -20.0],
];
const OCTAGON: [[f64; 2]; 8] = [
    [6.0, -14.0],
    [14.0, -6.0],
    [14.0, 6.0],
    [6.0, 14.0],
    [-6.0, 14.0],
    [-14.0, 6.0],
    [-14.0, -6.0],
    [-6.0, -14.0],
];

fn at(xy: [f64; 2], z: f64) -> Pnt {
    Pnt::new(xy[0], xy[1], z)
}

fn solid_of(faces: &[Face]) -> Result<Shape, Refusal> {
    let mut sewing = Sewing::new(1e-6, true, true, true, false);
    for face in faces {
        sewing.add(face.as_shape())?;
    }
    sewing.perform()?;
    let shells = Explorer::find(sewing.sewed_shape(), ShapeEnum::Shell);
    if !shells.more() {
        return Err("Sewing made no shell of the faces".into());
    }
    let shell = Shell::from_shape_unchecked(shells.current().clone());
    let make = MakeSolid::from_shells(&[shell])?;
    let mut solid = make.solid().clone();
    orient_closed_solid(&mut solid)?;
    Ok(solid.into_shape())
}

pub fn build() -> Result<Shape, Refusal> {
    let mut faces = Vec::with_capacity(10);
    let bottom: Vec<Pnt> = SQUARE.iter().rev().map(|&p| at(p, 0.0)).collect();
    let top: Vec<Pnt> = OCTAGON.iter().map(|&p| at(p, HEIGHT)).collect();
    faces.push(polygon_face(&bottom)?);
    faces.push(polygon_face(&top)?);

    for k in 0..4 {
        let corner = SQUARE[k];
        let prev = SQUARE[(k + 3) % 4];
        let before = OCTAGON[(2 * k + 7) % 8];
        let after = OCTAGON[2 * k];
        let side_end = OCTAGON[2 * k + 1];

        faces.push(polygon_face(&[
            at(prev, 0.0),
            at(corner, 0.0),
            at(after, HEIGHT),
            at(before, HEIGHT),
        ])?);
        faces.push(polygon_face(&[
            at(corner, 0.0),
            at(side_end, HEIGHT),
            at(after, HEIGHT),
        ])?);
    }

    solid_of(&faces)
}
