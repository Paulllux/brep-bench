//! `swept/ball-screwed-round-a-tight-helix` ten times larger, asked of the kernel's sweep of a
//! solid as it is, and refused for its reason, which holds at every size: the kernel does not
//! certify a ball's leading face clear of itself along a screw.
use crate::cases::swept::ball_screwed_round_a_tight_helix::screwed_ball;
use crate::solids::*;

pub fn build() -> R<Body> {
    screwed_ball(10.0)
}
