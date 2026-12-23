//! A hexagonal prism edge rounded with radius growing from 1 to 4 along z.
use std::f64::consts::PI;

use crate::shared::{
    Refusal, Solid, extrude_polygon, fillet_edges_with_options, selected_edges,
};
use truck_craft::modeling::FilletOptions;

pub fn build() -> Result<Solid, Refusal> {
    let points: Vec<[f64; 2]> = (0..6)
        .map(|k| {
            let angle = PI * k as f64 / 3.0;
            [6.0 * angle.cos(), 6.0 * angle.sin()]
        })
        .collect();
    let prism = extrude_polygon(&points, 10.0)?;
    let edges = selected_edges(&prism, |a, b| {
        (a.x - 6.0).abs() < 1.0e-6
            && (b.x - 6.0).abs() < 1.0e-6
            && a.y.abs() < 1.0e-6
            && b.y.abs() < 1.0e-6
    })?;
    let (front, back) = (edges[0].front().point(), edges[0].back().point());
    let r0 = 1.0 + 0.3 * front.z;
    let r1 = 1.0 + 0.3 * back.z;
    let options = FilletOptions::variable(move |t| r0 + t * (r1 - r0));
    fillet_edges_with_options(&prism, &edges, &options)
}
