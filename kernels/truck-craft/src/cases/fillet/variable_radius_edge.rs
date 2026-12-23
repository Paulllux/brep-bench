//! A cube edge rounded with radius growing from 1 to 2 along z.
use crate::shared::{
    Refusal, Solid, block_size, fillet_edges_with_options, selected_edges,
};
use truck_craft::modeling::FilletOptions;

pub fn build() -> Result<Solid, Refusal> {
    let cube = block_size([0.0, 0.0, 0.0], [10.0, 10.0, 10.0])?;
    let edges = selected_edges(&cube, |a, b| {
        (a.x - 10.0).abs() < 1.0e-6
            && (b.x - 10.0).abs() < 1.0e-6
            && (a.y - 10.0).abs() < 1.0e-6
            && (b.y - 10.0).abs() < 1.0e-6
    })?;
    let (front, back) = (edges[0].front().point(), edges[0].back().point());
    let r0 = 1.0 + front.z / 10.0;
    let r1 = 1.0 + back.z / 10.0;
    let options = FilletOptions::variable(move |t| r0 + t * (r1 - r0));
    fillet_edges_with_options(&cube, &edges, &options)
}
