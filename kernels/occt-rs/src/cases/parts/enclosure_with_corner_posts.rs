use crate::helpers::{
    all_edges, all_faces, box_corners, cut, cylinder, edge_midpoint, face_point, fillet_edges, fuse,
};
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt};
use occt_offset::{JoinType, MakeThickSolid, OffsetMode};
use occt_topo::Shape;

const AXES: [(f64, f64); 4] = [
    (-34.0, -19.0),
    (34.0, -19.0),
    (34.0, 19.0),
    (-34.0, 19.0),
];

pub fn build() -> Result<Shape, Refusal> {
    let block = box_corners(Pnt::new(-40.0, -25.0, 0.0), Pnt::new(40.0, 25.0, 25.0))?;
    let upright: Vec<_> = all_edges(&block)
        .into_iter()
        .filter(|e| edge_midpoint(e).is_some_and(|p| (p.z() - 12.5).abs() < 1e-7))
        .collect();
    let block = fillet_edges(&block, &upright, 6.0)?;

    let top_faces: Vec<_> = all_faces(&block)
        .into_iter()
        .filter(|f| face_point(f).is_some_and(|p| (p.z() - 25.0).abs() < 1e-6))
        .collect();
    if top_faces.len() != 1 {
        return Err("expected a single top face on rounded enclosure block".into());
    }

    let mut ts = MakeThickSolid::new();
    ts.make_thick_solid_by_join(
        &block,
        &top_faces,
        -2.0,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Arc,
        false,
    );
    if !ts.is_done() {
        return Err("MakeThickSolid declined to shell the enclosure".into());
    }
    let mut part = ts.shape().clone();

    for &(x, y) in &AXES {
        let post = cylinder(
            Ax2::from_pnt_dir(Pnt::new(x, y, 2.0), gp::DZ),
            4.0,
            18.0,
        )?;
        part = fuse(&part, &post)?;
    }
    for &(x, y) in &AXES {
        let hole = cylinder(
            Ax2::from_pnt_dir(Pnt::new(x, y, 10.0), gp::DZ),
            1.5,
            11.0,
        )?;
        part = cut(&part, &hole)?;
    }
    Ok(part)
}
