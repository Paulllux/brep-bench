use crate::helpers::*;
use crate::Refusal;
use occt_fillet::MakeChamfer;
use occt_geom::Surface;
use occt_topo::brep::tool as bt;
use occt_topo::{Face, Shape};

const LENGTH: f64 = 20.0;
const WIDTH: f64 = 10.0;
const HEIGHT: f64 = 6.0;
const ACROSS_TOP: f64 = 1.0;
const DOWN_SIDE: f64 = 2.0;
const TOLERANCE: f64 = 1e-7;

fn top_face(shape: &Shape) -> Result<Face, Refusal> {
    for face in all_faces(shape) {
        if let Some(s) = bt::surface_transformed(&face)? {
            if let Surface::Plane(plane) = s.as_ref() {
                if (plane.axis().direction().z().abs() - 1.0).abs() < TOLERANCE
                    && (plane.location().z() - HEIGHT).abs() < TOLERANCE
                {
                    return Ok(face);
                }
            }
        }
    }
    Err("no face at z = 6".into())
}

pub fn build() -> Result<Shape, Refusal> {
    let b = box_from_origin(LENGTH, WIDTH, HEIGHT)?;
    let top = top_face(&b)?;
    let mut chamfer = MakeChamfer::new(b);
    // The top face's four edges, each with its first distance measured on the top face.
    for edge in all_edges(top.as_shape()) {
        chamfer.add_two_dist(ACROSS_TOP, DOWN_SIDE, &edge, &top);
    }
    if chamfer.nb_contours() == 0 {
        return Err("no edges round the top".into());
    }
    chamfer.build();
    if !chamfer.is_done() {
        return Err("MakeChamfer could not chamfer the edges round the top".into());
    }
    Ok(chamfer.shape()?.clone())
}
