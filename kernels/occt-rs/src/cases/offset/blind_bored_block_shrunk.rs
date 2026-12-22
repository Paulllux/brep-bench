use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Ax2, Pnt, D};
use occt_offset::{JoinType, MakeOffsetShape, OffsetMode};
use occt_topo::top_exp::Explorer;
use occt_topo::{Shape, ShapeEnum};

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

pub fn build() -> Result<Shape, Refusal> {
    let length = param("length", 20.0);
    let width = param("width", 20.0);
    let height = param("height", 10.0);
    let fillet = param("fillet", 0.0);
    let bore_radius = param("diameter", 6.0) / 2.0;
    let depth = param("depth", 7.0);
    let shrink = param("shrink", 1.0);

    let mut block = box_corners(
        Pnt::new(-length / 2.0, -width / 2.0, 0.0),
        Pnt::new(length / 2.0, width / 2.0, height),
    )?;
    if fillet > 0.0 {
        let edges = all_edges(&block);
        block = fillet_edges(&block, &edges, fillet)?;
    }
    let floor = height - depth;
    let drill = cylinder(
        Ax2::from_pnt_d_d(Pnt::new(0.0, 0.0, floor), D::Z, D::X),
        bore_radius,
        depth + height,
    )?;
    let bored = unwrap_single_solid(cut(&block, &drill)?);

    let mut maker = MakeOffsetShape::new();
    maker.perform_by_join(
        &bored,
        -shrink,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Arc,
        false,
    );
    if !maker.is_done() || maker.shape().is_null() {
        return Err("MakeOffsetShape declined to shrink the blind-bored block".into());
    }
    Ok(maker.shape().clone())
}
