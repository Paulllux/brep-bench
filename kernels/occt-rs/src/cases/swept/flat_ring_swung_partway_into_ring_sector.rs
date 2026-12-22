//! A ring lying flat, swung partway into a curved block.

use crate::helpers::torus;
use crate::sweep::{cut_all, plane, ring_sector, turn, turned, SplitCut, SPAN};
use crate::Refusal;
use occt_brepbuilder::MakeFace;
use occt_geom::{CylindricalSurface, HSurface, Surface};
use occt_gp::{Ax1, Ax2, Ax3, Pnt, D};
use occt_topo::Shape;
use std::f64::consts::PI;
use std::sync::Arc;

const CENTRE: (f64, f64, f64) = (10.0, 0.0, 0.0);
const RING: f64 = 1.0;
const TUBE: f64 = 0.4;
const START: f64 = -140.0;
const STOP: f64 = 30.0;

pub fn build() -> Result<Shape, Refusal> {
    let centre_pnt = Pnt::new(CENTRE.0, CENTRE.1, CENTRE.2);
    let ring = torus(Ax2::from_pnt_d(centre_pnt, D::Z), RING, TUBE)?;
    let cyl_surf: HSurface = Arc::new(Surface::Cylinder(CylindricalSurface::new(
        Ax3::from_pnt_d(centre_pnt, D::Z),
        RING,
    )?));
    let cyl_face = MakeFace::surface_bounds(&cyl_surf, 0.0, 2.0 * PI, -2.0 * TUBE, 2.0 * TUBE, 1e-7)?
        .face_result()?
        .clone()
        .into_shape();
    let oz = Ax1::from_d(D::Z);
    let tool = turn(&ring, oz, START)?;
    let cuts = [
        SplitCut::from(turn(&plane((0.0, 0.0, 0.0), (0.0, 1.0, 0.0))?, oz, START)?),
        SplitCut::from(turn(&cyl_face, oz, START)?),
    ];
    let swept = turned(&tool, oz, STOP - START, &cuts, SPAN)?;
    cut_all(&ring_sector(8.0, 12.0, -1.0, 1.0, 0.0, 60.0)?, &swept)
}
