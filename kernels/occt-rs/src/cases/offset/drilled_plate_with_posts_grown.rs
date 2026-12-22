use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::MakeSolid;
use occt_gp::{Ax2, Pnt, D};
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
    let length = param("length", 20.0);
    let width = param("width", 20.0);
    let thickness = param("thickness", 4.0);
    let bores = param("bores", 1.0).round() as usize;
    let posts = param("posts", 0.0).round() as usize;
    let radius = param("radius", 3.0);
    let pitch = param("pitch", 12.0);
    let rise = param("rise", 2.0);
    let growth = param("growth", 1.0);

    let mut part = box_corners(
        Pnt::new(-length / 2.0, -width / 2.0, 0.0),
        Pnt::new(length / 2.0, width / 2.0, thickness),
    )?;
    let total = bores + posts;
    for k in 0..total {
        let x = (k as f64 - (total as f64 - 1.0) / 2.0) * pitch;
        if k < bores {
            let drill = cylinder(
                Ax2::from_pnt_d_d(Pnt::new(x, 0.0, -1.0), D::Z, D::X),
                radius,
                thickness + 2.0,
            )?;
            part = cut(&part, &drill)?;
        } else {
            let post = cylinder(
                Ax2::from_pnt_d_d(Pnt::new(x, 0.0, thickness), D::Z, D::X),
                radius,
                rise,
            )?;
            part = fuse(&part, &post)?;
        }
    }
    let solid = unwrap_single_solid(part);

    let mut maker = MakeOffsetShape::new();
    maker.perform_by_join(
        &solid,
        growth,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Arc,
        false,
    );
    if !maker.is_done() || maker.shape().is_null() {
        return Err("MakeOffsetShape declined to grow the drilled plate with posts".into());
    }
    ensure_solid(maker.shape().clone())
}
