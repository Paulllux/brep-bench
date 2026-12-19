//! The box from the origin to (`length`, `width`, `height`) shelled inward to a wall `thickness`
//! thick, open at the first `open` of its top, front (y = 0), right (x = `length`), back
//! (y = `width`) and left (x = 0) faces, in that order. Its numbers from `BREP_BENCH_PARAMS`, the
//! public instance's where not given (`shell/box-open-top`).
//!
//! Each opening is picked by the centre of its face.
use crate::params::param;
use crate::solids::p;
use crate::solids::shell::shell;
use crate::Refusal;
use brep_kernel::{make_box_brep, BrepSolid};

pub fn build() -> Result<BrepSolid, Refusal> {
    let (l, w, h) = (param("length", 10.0), param("width", 8.0), param("height", 6.0));
    let open = param("open", 1.0).round() as usize;
    let thickness = param("thickness", 1.0);
    let block = make_box_brep(p(0.0, 0.0, 0.0), l, w, h)?;
    let faces = [
        p(l / 2.0, w / 2.0, h),   // top
        p(l / 2.0, 0.0, h / 2.0), // front
        p(l, w / 2.0, h / 2.0),   // right
        p(l / 2.0, w, h / 2.0),   // back
        p(0.0, w / 2.0, h / 2.0), // left
    ];
    shell(&block, &faces[..open.min(faces.len())], thickness)
}
