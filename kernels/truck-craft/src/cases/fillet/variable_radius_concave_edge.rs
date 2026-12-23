//! An L-block's inside edge rounded with radius growing from 1 to 3 along y.
use std::f64::consts::FRAC_PI_2;

use crate::shared::{
    Refusal, Solid, extrude_polygon, fillet_edges_with_options, rotated,
    selected_edges, translated,
};
use truck_craft::modeling::FilletOptions;

pub fn build() -> Result<Solid, Refusal> {
    let along_z = extrude_polygon(
        &[
            [0.0, 0.0],
            [20.0, 0.0],
            [20.0, 4.0],
            [6.0, 4.0],
            [6.0, 12.0],
            [0.0, 12.0],
        ],
        10.0,
    )?;
    let turned = rotated(&along_z, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], FRAC_PI_2)?;
    let block = translated(&turned, [0.0, 10.0, 0.0]);
    let edges = selected_edges(&block, |a, b| {
        (a.x - 6.0).abs() < 1.0e-6
            && (b.x - 6.0).abs() < 1.0e-6
            && (a.z - 4.0).abs() < 1.0e-6
            && (b.z - 4.0).abs() < 1.0e-6
    })?;
    let (front, back) = (edges[0].front().point(), edges[0].back().point());
    let r0 = 1.0 + front.y / 5.0;
    let r1 = 1.0 + back.y / 5.0;
    let options = FilletOptions::variable(move |t| r0 + t * (r1 - r0));
    fillet_edges_with_options(&block, &edges, &options)
}
