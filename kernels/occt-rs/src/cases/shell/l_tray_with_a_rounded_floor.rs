use crate::helpers::*;
use crate::Refusal;
use occt_classify::brep_class::FaceClassifier;
use occt_geom::GeomCurve;
use occt_gp::{Pnt, Vec3};
use occt_offset::{JoinType, MakeThickSolid, OffsetMode};
use occt_shapeanalysis::shape_analysis::ShapeAnalysisSurface;
use occt_topo::brep::tool as bt;
use occt_topo::{Edge, Face, Shape, State};

const CORNERS: [[f64; 2]; 6] = [
    [0.0, 0.0],
    [60.0, 0.0],
    [60.0, 20.0],
    [20.0, 20.0],
    [20.0, 40.0],
    [0.0, 40.0],
];
const HEIGHT: f64 = 20.0;

fn edges_at_height(solid: &Shape, z: f64) -> Vec<Edge> {
    let mut found = Vec::new();
    for e in all_edges(solid) {
        let (Some(c), loc, a, b) = bt::curve(&e) else {
            continue;
        };
        let tr = loc.transformation();
        let all_on = (0..=8).all(|k| {
            let t = a + (b - a) * (k as f64) / 8.0;
            c.value(t).is_ok_and(|mut p| {
                p.transform(tr);
                (p.z() - z).abs() < 1e-6
            })
        });
        if all_on {
            found.push(e);
        }
    }
    found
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
    let pts: Vec<Pnt> = CORNERS.iter().map(|&[x, y]| Pnt::new(x, y, 0.0)).collect();
    let base = polygon_face(&pts)?;
    let sharp = extrude(base.as_shape(), Vec3::new(0.0, 0.0, HEIGHT))?;
    let upright: Vec<Edge> = all_edges(&sharp)
        .into_iter()
        .filter(|e| edge_midpoint(e).is_some_and(|p| (p.z() - HEIGHT / 2.0).abs() < 1e-6))
        .collect();
    let block = fillet_edges(&sharp, &upright, 5.0)?;
    let bottom_rim = edges_at_height(&block, 0.0);
    let block = fillet_edges(&block, &bottom_rim, 4.0)?;
    let top = face_through(&block, Pnt::new(10.0, 10.0, HEIGHT))?;
    let mut maker = MakeThickSolid::new();
    maker.make_thick_solid_by_join(
        &block,
        &[top],
        -2.0,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Arc,
        false,
    );
    if !maker.is_done() {
        return Err("MakeThickSolid declined to shell the rounded L-tray".into());
    }
    Ok(maker.shape().clone())
}
