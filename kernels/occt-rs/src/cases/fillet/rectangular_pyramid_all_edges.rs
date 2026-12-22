use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::MakeSolid;
use occt_gp::Pnt;
use occt_sewing::Sewing;
use occt_topo::{Explorer, Shape, ShapeEnum, Shell};

fn pyramid() -> Result<Shape, Refusal> {
    let base = [
        Pnt::new(10.0, -6.0, 0.0),
        Pnt::new(10.0, 6.0, 0.0),
        Pnt::new(-10.0, 6.0, 0.0),
        Pnt::new(-10.0, -6.0, 0.0),
    ];
    let apex = Pnt::new(0.0, 0.0, 12.0);
    let mut sewing = Sewing::new(1e-6, true, true, true, false);
    sewing.add(polygon_face(&base)?.as_shape())?;
    for i in 0..4 {
        sewing.add(polygon_face(&[base[i], base[(i + 1) % 4], apex])?.as_shape())?;
    }
    sewing.perform()?;
    let sewed = sewing.sewed_shape().clone();
    let shell = if sewed.shape_type() == ShapeEnum::Shell {
        Shell::from_shape_unchecked(sewed)
    } else {
        let ex = Explorer::find(&sewed, ShapeEnum::Shell);
        if !ex.more() {
            return Err("Sewing produced no shell for pyramid".into());
        }
        Shell::from_shape_unchecked(ex.current().clone())
    };
    let ms = MakeSolid::from_shells(&[shell])?;
    let mut solid = ms.solid().clone();
    let _ = occt_brepbuilder2::brep_lib::orient_closed_solid(&mut solid);
    Ok(solid.into_shape())
}

pub fn build() -> Result<Shape, Refusal> {
    let pyr = pyramid()?;
    fillet_edges(&pyr, &all_edges(&pyr), 1.5)
}
