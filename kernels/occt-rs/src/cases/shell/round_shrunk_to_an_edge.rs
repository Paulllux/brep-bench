use crate::helpers::*;
use crate::Refusal;
use occt_classify::brep_class::FaceClassifier;
use occt_geom::GeomCurve;
use occt_gp::Pnt;
use occt_offset::{JoinType, MakeThickSolid, OffsetMode};
use occt_shapeanalysis::shape_analysis::ShapeAnalysisSurface;
use occt_topo::brep::tool as bt;
use occt_topo::{Edge, Face, Shape, State};

const SIZE: (f64, f64, f64) = (20.0, 14.0, 10.0);
const RADIUS: f64 = 2.0;
const THICKNESS: f64 = 2.0;

fn is_vertical(e: &Edge) -> bool {
    let (Some(c), loc, f, l) = bt::curve(e) else {
        return false;
    };
    let (Ok(mut a), Ok(mut b)) = (c.value(f), c.value(l)) else {
        return false;
    };
    let tr = loc.transformation();
    a.transform(tr);
    b.transform(tr);
    (a.x() - b.x()).abs() < 1e-9 && (a.y() - b.y()).abs() < 1e-9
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
    let solid = box_from_origin(SIZE.0, SIZE.1, SIZE.2)?;
    let vertical: Vec<Edge> = all_edges(&solid).into_iter().filter(is_vertical).collect();
    let plate = fillet_edges(&solid, &vertical, RADIUS)?;
    let top = face_through(&plate, Pnt::new(10.0, 7.0, SIZE.2))?;
    let mut maker = MakeThickSolid::new();
    maker.make_thick_solid_by_join(
        &plate,
        &[top],
        -THICKNESS,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Arc,
        false,
    );
    if !maker.is_done() {
        return Err(
            "MakeThickSolid declined to shell the rounded plate (round shrunk to edge)".into(),
        );
    }
    Ok(maker.shape().clone())
}
