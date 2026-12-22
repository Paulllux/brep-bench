//! The box 12 × 8 × 5 centred on the origin grown by the oblate spheroid of semi-axes 3, 3 and 2
//! along x, y and z: every point of the spheroid set at every point of the box.
//!
//! cad-kernel grows a solid by a ball only (`offset::grown`). A linear map carries a sum of sets to
//! the sum of their images, so the box is grown through the one that makes the spheroid a ball: the
//! box half as tall again, grown by 3, then squeezed by 2/3 along z (`Brep::mapped`).
use crate::sketch::block;
use cad_kernel::affine::Affine;
use cad_kernel::geom::Frame;
use cad_kernel::offset::{grown, Join};
use cad_kernel::topo::Brep;

const HALF: [f64; 3] = [6., 4., 2.5];
/// The spheroid's semi-axes, across z and along it.
const ACROSS: f64 = 3.;
const ALONG: f64 = 2.;

pub fn build() -> Result<Brep, String> {
    let squeeze = Affine::stretch(&Frame::WORLD, [1., 1., ALONG / ACROSS])?;
    let tall = [HALF[0], HALF[1], HALF[2] * ACROSS / ALONG];
    let round = grown(&block(tall.map(|h| -h), tall)?, ACROSS, Join::Round)?;
    Ok(round.mapped(&squeeze))
}
