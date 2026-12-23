//! A plate with rounded upright corners shelled inward to wall 1, open at its top.
use crate::shared::{
    Refusal, Solid, extrude_xy_wire, find_face_id, shell_open,
};
use truck_craft::modeling::{Point3, Wire, builder};

pub fn build() -> Result<Solid, Refusal> {
    let sqrt2 = 2.0_f64.sqrt();
    let verts = builder::vertices([
        Point3::new(2.0, 0.0, 0.0),
        Point3::new(18.0, 0.0, 0.0),
        Point3::new(20.0, 2.0, 0.0),
        Point3::new(20.0, 12.0, 0.0),
        Point3::new(18.0, 14.0, 0.0),
        Point3::new(2.0, 14.0, 0.0),
        Point3::new(0.0, 12.0, 0.0),
        Point3::new(0.0, 2.0, 0.0),
    ]);
    let wire: Wire = Wire::from(vec![
        builder::line(&verts[0], &verts[1]),
        builder::circle_arc(
            &verts[1],
            &verts[2],
            Point3::new(18.0 + sqrt2, 2.0 - sqrt2, 0.0),
        ),
        builder::line(&verts[2], &verts[3]),
        builder::circle_arc(
            &verts[3],
            &verts[4],
            Point3::new(18.0 + sqrt2, 12.0 + sqrt2, 0.0),
        ),
        builder::line(&verts[4], &verts[5]),
        builder::circle_arc(
            &verts[5],
            &verts[6],
            Point3::new(2.0 - sqrt2, 12.0 + sqrt2, 0.0),
        ),
        builder::line(&verts[6], &verts[7]),
        builder::circle_arc(
            &verts[7],
            &verts[0],
            Point3::new(2.0 - sqrt2, 2.0 - sqrt2, 0.0),
        ),
    ]);
    let plate = extrude_xy_wire(&wire, 10.0)?;
    let top = find_face_id(&plate, |face| {
        face.vertex_iter().all(|vertex| vertex.point().z > 9.9)
    })?;
    shell_open(&plate, &[top], 1.0)
}
