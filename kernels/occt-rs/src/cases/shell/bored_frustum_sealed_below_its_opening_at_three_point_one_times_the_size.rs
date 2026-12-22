use crate::helpers::*;
use crate::Refusal;
use occt_classify::brep_class::FaceClassifier;
use occt_gp::{Ax2, Dir, Pnt};
use occt_offset::{JoinType, MakeThickSolid, OffsetMode};
use occt_prim::api::MakeOneAxis;
use occt_shapeanalysis::shape_analysis::ShapeAnalysisSurface;
use occt_topo::brep::tool as bt;
use occt_topo::top_exp::Explorer;
use occt_topo::{Face, Shape, ShapeEnum, State};

const SCALE: f64 = 3.1;
const BASE_RADIUS: f64 = 6.0 * SCALE;
const TOP_RADIUS: f64 = 3.0 * SCALE;
const HEIGHT: f64 = 4.0 * SCALE;
const BORE_RADIUS: f64 = 1.0 * SCALE;
const THICKNESS: f64 = 1.0 * SCALE;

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
    let frustum = MakeOneAxis::cone(BASE_RADIUS, TOP_RADIUS, HEIGHT)?
        .solid()?
        .into_shape();
    let drill = cylinder(
        Ax2::new(Pnt::new(0.0, 0.0, -SCALE), Dir::DZ, Dir::DX)?,
        BORE_RADIUS,
        HEIGHT + 2.0 * SCALE,
    )?;
    let bored = unwrap_single_solid(cut(&frustum, &drill)?);
    let top = face_through(
        &bored,
        Pnt::new(0.0, (BORE_RADIUS + TOP_RADIUS) / 2.0, HEIGHT),
    )?;
    let mut maker = MakeThickSolid::new();
    maker.make_thick_solid_by_join(
        &bored,
        &[top],
        -THICKNESS,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Intersection,
        false,
    );
    if !maker.is_done() {
        return Err("MakeThickSolid declined to shell the scaled bored frustum".into());
    }
    Ok(maker.shape().clone())
}
