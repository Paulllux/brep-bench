//! A shaft of radius 10 on the z axis from z = 0 to z = 30, flattened where y > 7, its end at
//! z = 30 chamfered by 2 on both faces all round its rim: the arc and the flat's straight edge.
use crate::solids::*;

pub fn build() -> R<Body> {
    let shaft = zcyl(0.0, 0.0, 10.0, 0.0, 30.0)?;
    // the flat: what lies beyond y = 7 cut away, the cutter past the shaft all round
    let d = cut(&shaft, &block((-11.0, 7.0, -1.0), (11.0, 11.0, 31.0))?)?;
    // the arc, picked opposite the flat and followed tangentially (over any seam) to the flat's
    // ends, and the flat's straight edge
    let mut rim = solidcraft_kernel::tangent_chain(&d, &[v3(0.0, -10.0, 30.0)])?;
    rim.push(v3(0.0, 7.0, 30.0));
    solidcraft_kernel::chamfer(&d, &rim, 2.0)
}
