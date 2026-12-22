use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::MakeSolid;
use occt_offset::{JoinType, MakeOffsetShape, OffsetMode};
use occt_topo::top_exp::Explorer;
use occt_topo::{Shape, ShapeEnum, Shell};

fn param(name: &str, default: f64) -> f64 {
    let Ok(raw) = std::env::var("BREP_BENCH_PARAMS") else {
        return default;
    };
    let key = format!("\"{name}\"");
    let mut rest = raw.as_str();
    while let Some(pos) = rest.find(&key) {
        let after = rest[pos + key.len()..].trim_start();
        if let Some(after_colon) = after.strip_prefix(':') {
            let val_str = after_colon.trim_start();
            let end = val_str
                .find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '-' | '+' | 'e' | 'E')))
                .unwrap_or(val_str.len());
            if let Ok(v) = val_str[..end].parse::<f64>() {
                return v;
            }
        }
        rest = &rest[pos + key.len()..];
    }
    default
}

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

fn ensure_solid(shape: Shape) -> Result<Shape, Refusal> {
    if shape.shape_type() == ShapeEnum::Shell {
        let mut solid = MakeSolid::from_shells(&[Shell::from_shape_unchecked(shape)])?
            .solid()
            .clone();
        if let Ok(vp) = occt_gprop::volume_properties(solid.as_shape(), false, false) {
            if vp.mass() < 0.0 {
                solid = solid.reversed();
            }
        }
        return Ok(solid.into_shape());
    }
    Ok(shape)
}

pub fn build() -> Result<Shape, Refusal> {
    let length = param("length", 10.0);
    let width = param("width", 8.0);
    let height = param("height", 6.0);
    let round = param("round", 1.0);
    let shrink = param("shrink", 2.0);

    let mut block = box_from_origin(length, width, height)?;
    if round > 0.0 {
        let edges = all_edges(&block);
        block = unwrap_single_solid(fillet_edges(&block, &edges, round)?);
    }

    let mut maker = MakeOffsetShape::new();
    maker.perform_by_join(
        &block,
        -shrink,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Arc,
        false,
    );
    if !maker.is_done() || maker.shape().is_null() {
        return Err("MakeOffsetShape declined to shrink the rounded block".into());
    }
    ensure_solid(maker.shape().clone())
}
