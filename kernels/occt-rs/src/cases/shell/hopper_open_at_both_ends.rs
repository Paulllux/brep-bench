use crate::helpers::*;
use crate::Refusal;
use occt_brepfill::api::ThruSections;
use occt_classify::brep_class::FaceClassifier;
use occt_gp::Pnt;
use occt_offset::{JoinType, MakeThickSolid, OffsetMode};
use occt_shapeanalysis::shape_analysis::ShapeAnalysisSurface;
use occt_topo::brep::tool as bt;
use occt_topo::{Face, Shape, State, Wire};

fn rectangle_wire(x: f64, y: f64, z: f64) -> Result<Wire, Refusal> {
    polygon_wire(&[
        Pnt::new(-x, -y, z),
        Pnt::new(x, -y, z),
        Pnt::new(x, y, z),
        Pnt::new(-x, y, z),
    ])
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
    let mut loft = ThruSections::new(true, true, 1e-7);
    loft.add_wire(&rectangle_wire(20.0, 20.0, 0.0)?);
    loft.add_wire(&rectangle_wire(15.0, 5.0, 30.0)?);
    loft.build()?;
    if !loft.is_done() {
        return Err("ThruSections could not loft the hopper".into());
    }
    let hopper = loft.shape().clone();
    let ends = [
        face_through(&hopper, Pnt::new(0.0, 0.0, 0.0))?,
        face_through(&hopper, Pnt::new(0.0, 0.0, 30.0))?,
    ];
    let mut maker = MakeThickSolid::new();
    maker.make_thick_solid_by_join(
        &hopper,
        &ends,
        -2.0,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Intersection,
        false,
    );
    if !maker.is_done() {
        return Err("MakeThickSolid declined to shell the hopper".into());
    }
    Ok(maker.shape().clone())
}
