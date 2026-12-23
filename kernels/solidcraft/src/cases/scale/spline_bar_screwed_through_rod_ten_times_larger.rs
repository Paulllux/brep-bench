//! `swept/spline-bar-screwed-through-rod` ten times larger, asked of the kernel's sweep of a solid
//! as it is, and refused for its reason, which holds at every size: the bar's side is a B-spline
//! surface.
use crate::cases::swept::spline_bar_screwed_through_rod::threaded;
use crate::Refusal;
use solidcore_ops::Body;

pub fn build() -> Result<Body, Refusal> {
    threaded(10.0)
}
