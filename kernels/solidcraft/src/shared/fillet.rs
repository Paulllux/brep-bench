//! What the solidcore implementations of the fillet cases share.
use crate::bench::{edge_through, reloaded, PICK_TOLERANCE};
use crate::Refusal;
use solidcore_ops::{fillet_variable_from_section, Body, Order, RoundSection};

/// The record index of the one vertex of `body` at `point`.
pub fn vertex_at(body: &Body, order: &Order, point: [f64; 3]) -> Result<usize, Refusal> {
    let mut found = Vec::new();
    for i in 0..order.vertices.len() {
        if body.vertex_distance(order, i, point)?.value < PICK_TOLERANCE {
            found.push(i);
        }
    }
    match found[..] {
        [v] => Ok(v),
        _ => Err(format!("{} vertices at {point:?}", found.len()).into()),
    }
}

/// `body` with its straight edge through `at` rounded, the radius going linearly along it from
/// `r0` at the end nearest `start` to `r1` at the other, the round's sections square to the edge
/// circles of that radius. solidcraft-kernel's `fillet_variable` rolls a ball of the radius along
/// the edge instead, whose touching circles lean where the radius changes.
pub fn rounded_square_to_edge(body: &Body, at: [f64; 3], start: [f64; 3], r0: f64, r1: f64) -> Result<Body, Refusal> {
    let (body, order) = reloaded(body)?;
    let edge = edge_through(&body, &order, at)?;
    fillet_variable_from_section(&body, edge, start, 1, &[0.0, 0.0, 1.0, 1.0], &[r0, r1], RoundSection::SquareToEdge)?;
    Ok(body)
}
