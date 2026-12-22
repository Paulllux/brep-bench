//! A tray rounded at its floor and its corners, shelled thinner or thicker than its rounds.
use crate::params::param;
use crate::shared::boolean::between;
use crate::shared::e;
use crate::shared::shell::shelled;
use springrep::blend::fillet_edges;
use springrep::edit::Wall;
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let length = param("length", 20.0);
    let width = param("width", 14.0);
    let height = param("height", 10.0);
    let round = param("round", 2.0);
    let thickness = param("thickness", 1.0);
    let b = between([0.; 3], [length, width, height], "box")?;

    let edges: Vec<_> = b
        .edge_ids()
        .filter(|&id| {
            let edge = b.edge(id);
            b.vertex(edge.start).point.z == 0. || b.vertex(edge.end).point.z == 0.
        })
        .collect();
    let tray = fillet_edges(&b, &edges, round, "round").map_err(e)?;
    shelled(&tray, &["box.end"], thickness, Wall::Inward, "shell")
}
