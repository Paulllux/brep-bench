use crate::helpers::*;
use crate::Refusal;
use occt_classify::brep_class::FaceClassifier;
use occt_gp::Pnt;
use occt_offset::{JoinType, MakeThickSolid, OffsetMode};
use occt_shapeanalysis::shape_analysis::ShapeAnalysisSurface;
use occt_topo::brep::tool as bt;
use occt_topo::{Builder, Edge, Face, Shape, ShapeEnum, Shell, State};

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
    let solid = cylinder_z(6.0, 10.0)?;
    let rim: Vec<Edge> = all_edges(&solid)
        .into_iter()
        .filter(|e| {
            edge_midpoint(e)
                .is_some_and(|p| p.z().abs() < 1e-6 && (p.x().hypot(p.y()) - 6.0).abs() < 1e-6)
        })
        .collect();
    let solid = fillet_edges(&solid, &rim, 2.0)?;
    let top = face_through(&solid, Pnt::new(0.0, 0.0, 10.0))?;
    let mut maker = MakeThickSolid::new();
    maker.make_thick_solid_by_join(
        &solid,
        &[top],
        -3.0,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Arc,
        false,
    );
    if !maker.is_done() {
        return Err("MakeThickSolid declined to shell the bottom-rounded puck".into());
    }
    let res = maker.shape().clone();
    if res.shape_type() == ShapeEnum::Shell {
        let sh = Shell::from_shape_unchecked(res);
        let s = Builder.make_solid();
        Builder.add(s.as_shape(), sh.as_shape())?;
        return Ok(s.into_shape());
    }
    Ok(res)
}
