use crate::helpers::*;
use crate::Refusal;
use occt_classify::brep_class::FaceClassifier;
use occt_geom::GeomCurve;
use occt_gp::Pnt;
use occt_offset::{JoinType, MakeThickSolid, OffsetMode};
use occt_shapeanalysis::shape_analysis::ShapeAnalysisSurface;
use occt_topo::brep::tool as bt;
use occt_topo::{Edge, Face, Shape, State};

fn param_f64(key: &str, default: f64) -> f64 {
    let Ok(raw) = std::env::var("BREP_BENCH_PARAMS") else {
        return default;
    };
    let needle = format!("\"{key}\"");
    let mut search = raw.as_str();
    while let Some(idx) = search.find(&needle) {
        let after = search[idx + needle.len()..].trim_start();
        if let Some(rest) = after.strip_prefix(':') {
            let val = rest.trim_start();
            let end = val
                .find(|c: char| !matches!(c, '0'..='9' | '+' | '-' | '.' | 'e' | 'E'))
                .unwrap_or(val.len());
            if let Ok(v) = val[..end].parse::<f64>() {
                return v;
            }
        }
        search = &search[idx + needle.len()..];
    }
    default
}

fn is_lower_edge(e: &Edge, height: f64) -> bool {
    let (Some(c), loc, f, l) = bt::curve(e) else {
        return false;
    };
    let (Ok(mut a), Ok(mut b)) = (c.value(f), c.value(l)) else {
        return false;
    };
    let tr = loc.transformation();
    a.transform(tr);
    b.transform(tr);
    a.z().min(b.z()) < height / 2.0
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
    let length = param_f64("length", 20.0);
    let width = param_f64("width", 14.0);
    let height = param_f64("height", 10.0);
    let round = param_f64("round", 2.0);
    let thickness = param_f64("thickness", 1.0);

    let bx = box_from_origin(length, width, height)?;
    let lower: Vec<Edge> = all_edges(&bx)
        .into_iter()
        .filter(|e| is_lower_edge(e, height))
        .collect();
    let solid = fillet_edges(&bx, &lower, round)?;
    let top = face_through(&solid, Pnt::new(length / 2.0, width / 2.0, height))?;
    let mut maker = MakeThickSolid::new();
    maker.make_thick_solid_by_join(
        &solid,
        &[top],
        -thickness,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Arc,
        false,
    );
    if !maker.is_done() {
        return Err("MakeThickSolid declined to shell the tray with a rounded floor".into());
    }
    Ok(maker.shape().clone())
}
