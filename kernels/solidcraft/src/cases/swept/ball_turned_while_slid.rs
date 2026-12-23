//! Refused. The ball has no orientation to keep, so its sweep is the tube of radius 1 about its
//! centre's path with a half ball at each end (the path turning no tighter than 1.75). But that
//! path, (5 cos πt + 25t, 5 sin πt, 0), is a curtate trochoid: transcendental, so none of the
//! lines, arcs, conics, Béziers or NURBS a path or curve of any layer is made of. The kernel's
//! sweeps of a solid take one slide, turn or screw at a time, or carry a ball along lines, arcs and
//! NURBS; no layer has a trochoid, or a sweep along a continuous motion (ops's `sweep_stations`
//! only skins sections through placements the caller samples), and a spline fitted to the trochoid,
//! or stations sampled from it, would be geometry made outside the kernel.
use crate::Refusal;
use crate::solids::Body;

pub fn build() -> Result<Body, Refusal> {
    Err("no layer (solidcraft-kernel, solidcore-ops, solidcore) sweeps a solid under a turn and \
         a slide at once (their sweeps of one take one slide, turn or screw at a time, or carry \
         a ball along lines, arcs and NURBS), has a trochoid, or sweeps along a continuous \
         motion (ops's sweep_stations only skins sections through sampled placements): the \
         ball's sweep is the tube about its centre's path, a curtate trochoid, which no layer's \
         lines, arcs, conics, Béziers or NURBS can hold"
        .into())
}
