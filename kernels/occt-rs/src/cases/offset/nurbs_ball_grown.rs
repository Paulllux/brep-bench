use crate::Refusal;
use occt_brepbuilder::{MakeFace, MakeSolid};
use occt_brepbuilder2::brep_lib::orient_closed_solid;
use occt_geom::{BSplineSurface, HSurface, Surface};
use occt_gp::Pnt;
use occt_offset::{JoinType, MakeOffsetShape, OffsetMode};
use occt_topo::{Builder, Shape, ShapeEnum, Shell};
use std::f64::consts::FRAC_1_SQRT_2;
use std::sync::Arc;

const R: f64 = 5.0;
const GROWTH: f64 = 2.0;

fn nurbs_sphere() -> Result<Shape, Refusal> {
    let h = FRAC_1_SQRT_2;
    let circle: [(f64, f64); 9] = [
        (1.0, 0.0),
        (1.0, 1.0),
        (0.0, 1.0),
        (-1.0, 1.0),
        (-1.0, 0.0),
        (-1.0, -1.0),
        (0.0, -1.0),
        (1.0, -1.0),
        (1.0, 0.0),
    ];
    let circle_w: [f64; 9] = [1.0, h, 1.0, h, 1.0, h, 1.0, h, 1.0];
    let meridian: [(f64, f64); 5] = [
        (0.0, -R),
        (R, -R),
        (R, 0.0),
        (R, R),
        (0.0, R),
    ];
    let meridian_w: [f64; 5] = [1.0, h, 1.0, h, 1.0];

    let mut poles = Vec::with_capacity(circle.len() * meridian.len());
    let mut weights = Vec::with_capacity(circle.len() * meridian.len());
    for (&(cx, cy), &wi) in circle.iter().zip(&circle_w) {
        for (&(rho, z), &wj) in meridian.iter().zip(&meridian_w) {
            poles.push(Pnt::new(rho * cx, rho * cy, z));
            weights.push(wi * wj);
        }
    }

    let surf: HSurface = Arc::new(Surface::BSpline(BSplineSurface::new_rational(
        &poles,
        &weights,
        meridian.len(),
        &[0.0, 0.25, 0.5, 0.75, 1.0],
        &[0.0, 0.5, 1.0],
        &[3, 2, 2, 2, 3],
        &[3, 2, 3],
        2,
        2,
        false,
        false,
    )?));

    let face = MakeFace::surface(&surf, 1e-9)?.face_result()?.clone();
    let shell = Builder.make_shell();
    Builder.add(shell.as_shape(), face.as_shape())?;
    shell.as_shape().set_closed(true);
    let mut solid = MakeSolid::from_shells(&[shell])?.solid().clone();
    orient_closed_solid(&mut solid)?;
    Ok(solid.into_shape())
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
    let ball = nurbs_sphere()?;
    let mut maker = MakeOffsetShape::new();
    maker.perform_by_join(
        &ball,
        GROWTH,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Arc,
        false,
    );
    if !maker.is_done() || maker.shape().is_null() {
        return Err("MakeOffsetShape declined to grow the NURBS ball".into());
    }
    ensure_solid(maker.shape().clone())
}
