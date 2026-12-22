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
const WHEEL_START: (f64, f64, f64) = (11.5, 0.0, -9.0);
const WHEEL_END: (f64, f64, f64) = (11.5, 0.0, 29.0);
const WHEEL_RADIUS: f64 = 6.0;
const TUBE_RADIUS: f64 = 2.0;

pub fn build() -> Result<Shape, Refusal> {
    let centre = Pnt::new(WHEEL_START.0, WHEEL_START.1, WHEEL_START.2);
    let end_centre = Pnt::new(WHEEL_END.0, WHEEL_END.1, WHEEL_END.2);
    let slide = Vec3::from_points(&centre, &end_centre);

    let wheel = torus(Ax2::from_pnt_d(centre, D::Y), WHEEL_RADIUS, TUBE_RADIUS)?;
    let wheel_at_end = translate(&wheel, slide.x(), slide.y(), slide.z())?;

    let reach = 2.0 * (WHEEL_RADIUS + TUBE_RADIUS);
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

    let ex_shell = Explorer::find(&wheel, ShapeEnum::Shell);
    if !ex_shell.more() {
        return Err("torus has no shell".into());
    }
    let mut splitter = SplitterApi::new();
    splitter.set_arguments(vec![ex_shell.current().clone()]);
    splitter.set_tools(vec![plane.into_shape(), cyl.into_shape()]);
    splitter.build();
    if !splitter.is_done() {
        return Err("Splitter could not split the wheel along its outline".into());
    }

    let prism = extrude(splitter.shape(), slide)?;

    let mut tools = vec![wheel_at_end];
    let mut ex_solid = Explorer::find(&prism, ShapeEnum::Solid);
    while ex_solid.more() {
        tools.push(ex_solid.current().clone());
        ex_solid.next();
    }

    let fuse_op = Fuse::new_multi(vec![wheel], tools);
    if !fuse_op.is_done() {
        return Err("Fuse declined the faces' sweeps and the wheel at each end".into());
    }

    let rod = cylinder_z(ROD_RADIUS, ROD_LENGTH)?;
    cut(&rod, fuse_op.shape())
}
