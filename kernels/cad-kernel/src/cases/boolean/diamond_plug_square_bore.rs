//! The box [−2, 2] × [−2, 2] × [0, 1] with the square bore [−1, 1] × [−1, 1] cut through it, then
//! fused with the prism of height 1 on the diamond |x| + |y| ≤ 3/2 over the same z interval: the
//! diamond's corners overlap the stock in four wedges, and four triangular openings are left
//! through the full height.
use crate::sketch::{block, polygon};
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::prism;
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let stock = block([-2., -2., 0.], [2., 2., 1.])?;
    // the bore's cutter runs past the stock's floor and top
    let bore = block([-1., -1., -1.], [1., 1., 2.])?;
    let bored = combined(&stock, &bore, Op::Cut, 0.)?;
    // the plug on exactly the stock's z interval: its floor and top lie in the stock's
    let d = 1.5;
    let diamond = polygon(&[[d, 0., 0.], [0., d, 0.], [-d, 0., 0.], [0., -d, 0.]]);
    let plug = prism(&diamond, 0., 1.)?;
    Ok(combined(&bored, &plug, Op::Union, 0.)?)
}
