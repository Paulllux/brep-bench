//! An L-shaped block shelled outward to wall 1, open at its step face y = 5.
use crate::shared::{Refusal, Solid, cut, extrude_polygon, translated};

pub fn build() -> Result<Solid, Refusal> {
    let outer = translated(
        &extrude_polygon(
            &[
                [-1.0, -1.0],
                [21.0, -1.0],
                [21.0, 21.0],
                [14.0, 21.0],
                [14.0, 5.0],
                [-1.0, 5.0],
            ],
            22.0,
        )?,
        [0.0, 0.0, -1.0],
    );
    let inner = extrude_polygon(
        &[
            [0.0, 0.0],
            [20.0, 0.0],
            [20.0, 20.0],
            [15.0, 20.0],
            [15.0, 5.0],
            [0.0, 5.0],
        ],
        20.0,
    )?;
    cut(&outer, &inner)
}
