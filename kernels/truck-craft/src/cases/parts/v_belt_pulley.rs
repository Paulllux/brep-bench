//! A V-belt pulley revolved about z, with hub, rim, bore and V groove.
use crate::shared::{Refusal, Solid, revolve_xz_polygon};

pub fn build() -> Result<Solid, Refusal> {
    revolve_xz_polygon(
        &[
            [6.0, -14.0],
            [6.0, 14.0],
            [12.0, 14.0],
            [12.0, 9.0],
            [28.0, 9.0],
            [28.0, 30.0 / 7.0],
            [22.0, 0.0],
            [28.0, -30.0 / 7.0],
            [28.0, -9.0],
            [12.0, -9.0],
            [12.0, -14.0],
        ],
        32,
    )
}
