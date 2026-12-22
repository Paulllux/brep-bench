use crate::helpers::*;
use crate::Refusal;
use occt_classify::brep_class::FaceClassifier;
use occt_gp::{Ax2, Dir, Pnt};
use occt_offset::{JoinType, MakeThickSolid, OffsetMode};
use occt_shapeanalysis::shape_analysis::ShapeAnalysisSurface;
use occt_topo::brep::tool as bt;
use occt_topo::top_exp::Explorer;
use occt_topo::{Face, Shape, ShapeEnum, State};

const SIZE: (f64, f64, f64) = (20.0, 20.0, 10.0);
const HOLE_RADIUS: f64 = 3.0;
const THICKNESS: f64 = 1.0;
const AXIS: (f64, f64) = (10.0, 10.0);

fn unwrap_single_solid(shape: Shape) -> Shape {
    if shape.shape_type() == ShapeEnum::Compound {
        let mut ex = Explorer::find(&shape, ShapeEnum::Solid);
        if ex.more() {
            let only = ex.current().clone();
            ex.next();
            if !ex.more() {
                return only;
            }
        }
    }
    shape
}

fn face_through(solid: &Shape, pt: Pnt) -> Result<Face, Refusal> {
    let mut found = Vec::new();
    for f in all_faces(solid) {
        let (Some(surf), loc) = bt::surface(&f) else {
            continue;
        };
        let pt_local = match loc.transformation().inverted() {
            Ok(inv) => pt.transformed(&inv),
            Err(_) => pt,
        };
        let mut sas = ShapeAnalysisSurface::new(surf);
        let uv = sas.value_of_uv(pt_local, 1e-6);
        if sas.value(uv.x(), uv.y()).distance(&pt_local) < 1e-5 {
            let mut fc = FaceClassifier::new();
            if fc.perform(&f, &uv, 1e-5, false, 0.1).is_ok()
                && matches!(fc.state(), State::In | State::On)
            {
                found.push(f);
            }
        }
    }
    if found.len() == 1 {
        Ok(found.into_iter().next().unwrap())
    } else {
        Err(Refusal(format!(
            "expected 1 face through point, found {}",
            found.len()
        )))
    }
}

pub fn build() -> Result<Shape, Refusal> {
    let block = box_from_origin(SIZE.0, SIZE.1, SIZE.2)?;
    let bore = cylinder(
        Ax2::new(Pnt::new(AXIS.0, AXIS.1, -1.0), Dir::DZ, Dir::DX)?,
        HOLE_RADIUS,
        SIZE.2 + 2.0,
    )?;
    let solid = unwrap_single_solid(cut(&block, &bore)?);
    let bore_face = face_through(&solid, Pnt::new(AXIS.0, AXIS.1 - HOLE_RADIUS, SIZE.2 / 2.0))?;
    let mut maker = MakeThickSolid::new();
    maker.make_thick_solid_by_join(
        &solid,
        &[bore_face],
        -THICKNESS,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Arc,
        false,
    );
    if !maker.is_done() {
        return Err("MakeThickSolid declined to shell the drilled block at its bore".into());
    }
    Ok(maker.shape().clone())
}
