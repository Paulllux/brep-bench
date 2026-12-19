//! The cap of the sphere of radius `radius` about the origin within `half_angle` (degrees) of the
//! z axis, a sheet, thickened by `thickness` away from the centre. Its numbers from
//! `BREP_BENCH_PARAMS`, the public instance's where not given (`thicken/spherical-cap`:
//! cos α = 3/5).
use crate::params::param;
use crate::sketch::faces_through;
use cad_kernel::build::{kept, sphere};
use cad_kernel::offset::{sheet_of, thickened, Join};
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let (radius, thickness) = (param("radius", 10.), param("thickness", 2.));
    let alpha = param("half_angle", (3f64 / 5.).acos().to_degrees()).to_radians();
    // the ball above the cap's rim, whose sphere is the cap
    let floor = [0., 0., radius * alpha.cos()];
    let solid = kept(&sphere([0., 0., 0.], [0., 0., 1.], radius)?, floor, [0., 0., 1.], 0.)?;
    // the cap, by a point of it half way from its pole to its rim
    let (sin, cos) = (alpha / 2.).sin_cos();
    let faces = faces_through(&solid, &[[0., radius * sin, radius * cos]])?;
    Ok(thickened(&sheet_of(&solid, &faces)?, [0., thickness], Join::Round)?)
}
