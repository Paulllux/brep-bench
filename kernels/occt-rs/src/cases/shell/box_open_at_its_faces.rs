use crate::helpers::*;
use crate::Refusal;
use occt_classify::brep_class::FaceClassifier;
use occt_gp::Pnt;
use occt_offset::{JoinType, MakeThickSolid, OffsetMode};
use occt_shapeanalysis::shape_analysis::ShapeAnalysisSurface;
use occt_topo::brep::tool as bt;
use occt_topo::{Face, Shape, State};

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
    let length = param_f64("length", 10.0);
    let width = param_f64("width", 8.0);
    let height = param_f64("height", 6.0);
    let open = param_f64("open", 1.0).round() as usize;
    let thickness = param_f64("thickness", 1.0);

    let solid = box_from_origin(length, width, height)?;
    let middles = [
        Pnt::new(length / 2.0, width / 2.0, height),
        Pnt::new(length / 2.0, 0.0, height / 2.0),
        Pnt::new(length, width / 2.0, height / 2.0),
        Pnt::new(length / 2.0, width, height / 2.0),
        Pnt::new(0.0, width / 2.0, height / 2.0),
    ];
    let count = open.min(middles.len());
    let mut openings = Vec::with_capacity(count);
    for &p in &middles[..count] {
        openings.push(face_through(&solid, p)?);
    }

    let mut maker = MakeThickSolid::new();
    maker.make_thick_solid_by_join(
        &solid,
        &openings,
        -thickness,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Arc,
        false,
    );
    if !maker.is_done() {
        return Err("MakeThickSolid declined to shell the box".into());
    }
    Ok(maker.shape().clone())
}
