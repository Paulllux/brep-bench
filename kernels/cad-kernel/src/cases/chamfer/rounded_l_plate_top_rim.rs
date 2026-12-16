//! A plate 12 thick, from z = 0 to 12, whose plan is the L with corners (0, 0), (60, 0), (60, 20),
//! (20, 20), (20, 40) and (0, 40), every corner rounded to radius 5; the rim of its top face
//! chamfered by 2 on both faces. The rim is twelve edges, six straight and six quarter circles,
//! each running on tangent into the next, and the chamfer runs round all twelve unbroken: a plane
//! along each straight edge and a quarter of a cone round each corner.
use crate::l_outline::{outline, rim};
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::prism;
use cad_kernel::fillet::flat_along;
use cad_kernel::geom::tolerance;
use cad_kernel::topo::Brep;

const THICKNESS: f64 = 12.;
const LEG: f64 = 2.;

pub fn build() -> Result<Brep, String> {
    let plate = prism(&outline()?, 0., THICKNESS)?;
    let tol = tolerance(plate.size());
    // each edge's flat cut against the plate as it stands, before any is applied, then each taken
    // away in turn: between the top and a side's plane the flat is a plane, and between the top
    // and a corner's cylinder, about one axis, the cone between the legs, both exactly. Each leg
    // is read from the other face's surface, which here is square to it: 2 in across the top from
    // the side, and 2 down the side from the top.
    let flats = rim(THICKNESS).into_iter()
        .map(|at| flat_along(&plate, at, [LEG, LEG], None, tol).map_err(|e| format!("the edge at {at:?}: {e}")))
        .collect::<Result<Vec<_>, String>>()?;
    flats.iter().try_fold(plate, |part, flat| Ok(combined(&part, flat, Op::Cut, 0.)?))
}
