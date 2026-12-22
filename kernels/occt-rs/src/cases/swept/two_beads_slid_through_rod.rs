use crate::helpers::*;
use crate::Refusal;
use occt_bop::{Fuse, SplitterApi};
use occt_brepbuilder::MakeFace;
use occt_geom::{CylindricalSurface, HSurface, Plane, Surface};
use occt_gp::{Ax2, Ax3, Dir, Pnt, Vec3, D};
use occt_topo::top_exp::Explorer;
use occt_topo::{Shape, ShapeEnum};
use std::f64::consts::TAU;
use std::sync::Arc;

const ROD_RADIUS: f64 = 5.0;
const ROD_LENGTH: f64 = 20.0;
const FIRST_CENTRE: (f64, f64, f64) = (11.5, 0.0, -9.0);
const FIRST_TUBE: f64 = 2.0;
const SECOND_CENTRE: (f64, f64, f64) = (11.5, 1.5, -9.0);
const SECOND_TUBE: f64 = 1.5;
const WHEEL_RADIUS: f64 = 6.0;
const SLIDE: (f64, f64, f64) = (0.0, 0.0, 40.0);

fn slid(bead: Shape, centre: Pnt, tube: f64) -> Result<Shape, Refusal> {
    let slide = Vec3::new(SLIDE.0, SLIDE.1, SLIDE.2);
    let bead_at_end = translate(&bead, slide.x(), slide.y(), slide.z())?;

    let reach = 2.0 * (WHEEL_RADIUS + tube);
    let plane_surf: HSurface = Arc::new(Surface::Plane(Plane::from_pnt_dir(centre, Dir::DZ)));
    let plane = MakeFace::surface_bounds(&plane_surf, -reach, reach, -reach, reach, 1e-7)?
        .face_result()?
        .clone();
    let cyl_surf: HSurface = Arc::new(Surface::Cylinder(CylindricalSurface::new(
        Ax3::from_pnt_d(centre, D::Y),
        WHEEL_RADIUS,
    )?));
    let cyl = MakeFace::surface_bounds(&cyl_surf, 0.0, TAU, -reach, reach, 1e-7)?
        .face_result()?
        .clone();

    let ex_shell = Explorer::find(&bead, ShapeEnum::Shell);
    if !ex_shell.more() {
        return Err("bead torus has no shell".into());
    }
    let mut splitter = SplitterApi::new();
    splitter.set_arguments(vec![ex_shell.current().clone()]);
    splitter.set_tools(vec![plane.into_shape(), cyl.into_shape()]);
    splitter.build();
    if !splitter.is_done() {
        return Err("Splitter could not split a bead along its outline".into());
    }

    let prism = extrude(splitter.shape(), slide)?;

    let mut tools = Vec::new();
    let mut ex_solid = Explorer::find(&prism, ShapeEnum::Solid);
    while ex_solid.more() {
        tools.push(ex_solid.current().clone());
        ex_solid.next();
    }
    tools.push(bead_at_end);

    let fuse_op = Fuse::new_multi(vec![bead], tools);
    if !fuse_op.is_done() {
        return Err("Fuse declined a bead's faces' sweeps and the bead at each end".into());
    }
    Ok(fuse_op.shape().clone())
}

pub fn build() -> Result<Shape, Refusal> {
    let mut sweeps = Vec::with_capacity(2);
    for (c, tube) in [(FIRST_CENTRE, FIRST_TUBE), (SECOND_CENTRE, SECOND_TUBE)] {
        let centre = Pnt::new(c.0, c.1, c.2);
        let bead = torus(Ax2::from_pnt_d(centre, D::Y), WHEEL_RADIUS, tube)?;
        sweeps.push(slid(bead, centre, tube)?);
    }
    let wheel_sweep = fuse(&sweeps[0], &sweeps[1])?;
    let rod = cylinder_z(ROD_RADIUS, ROD_LENGTH)?;
    cut(&rod, &wheel_sweep)
}
