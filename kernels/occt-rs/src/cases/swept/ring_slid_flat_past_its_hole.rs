//! A ring lying flat, slid across farther than its hole.

use crate::helpers::torus;
use crate::sweep::{plane, slid, united, SplitCut};
use crate::Refusal;
use occt_brepbuilder::MakeFace;
use occt_geom::{CylindricalSurface, HSurface, Surface};
use occt_gp::{gp, Ax3};
use occt_topo::Shape;
use std::f64::consts::PI;
use std::sync::Arc;

const RING: f64 = 6.0;
const TUBE: f64 = 2.0;
const SLIDE: (f64, f64, f64) = (15.0, 0.0, 0.0);

pub fn build() -> Result<Shape, Refusal> {
    let ring = torus(gp::XOY, RING, TUBE)?;
    let cyl_surf: HSurface = Arc::new(Surface::Cylinder(CylindricalSurface::new(
        Ax3::from_ax2(&gp::XOY),
        RING,
    )?));
    let cyl_face = MakeFace::surface_bounds(&cyl_surf, 0.0, 2.0 * PI, -2.0 * TUBE, 2.0 * TUBE, 1e-7)?
        .face_result()?
        .clone();
    let cuts = [
        SplitCut::from(plane((0.0, 0.0, 0.0), (1.0, 0.0, 0.0))?),
        SplitCut::from(cyl_face),
    ];
    united(&slid(&ring, SLIDE, &cuts)?)
}
