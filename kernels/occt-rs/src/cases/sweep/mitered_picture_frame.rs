use crate::Refusal;
use occt_brepbuilder::MakePolygon;
use occt_brepfill::api::MakePipeShell;
use occt_brepfill::TransitionMode;
use occt_gp::{Dir, Pnt};
use occt_topo::Shape;

const HALF_WIDTH: f64 = 30.0;
const HALF_HEIGHT: f64 = 20.0;
const SECTION: [(f64, f64); 6] = [
    (0.0, 2.0),
    (3.0, 2.0),
    (3.0, 0.0),
    (8.0, 0.0),
    (8.0, 6.0),
    (0.0, 6.0),
];

pub fn build() -> Result<Shape, Refusal> {
    let (w, h) = (HALF_WIDTH, HALF_HEIGHT);
    let path = MakePolygon::from_points(
        &[
            Pnt::new(0.0, -h, 0.0),
            Pnt::new(w, -h, 0.0),
            Pnt::new(w, h, 0.0),
            Pnt::new(-w, h, 0.0),
            Pnt::new(-w, -h, 0.0),
        ],
        true,
    )?
    .wire()?
    .clone();

    let sec_pts: Vec<Pnt> = SECTION
        .iter()
        .map(|&(s, z)| Pnt::new(0.0, -h - s, z))
        .collect();
    let section = MakePolygon::from_points(&sec_pts, true)?.wire()?.clone();

    let mut pipe = MakePipeShell::new(&path);
    pipe.set_mode_binormal(&Dir::new(0.0, 0.0, 1.0)?)?;
    pipe.set_transition_mode(TransitionMode::Right);
    pipe.add(section.as_shape(), false, false)?;
    pipe.build()?;
    if !pipe.is_done() {
        return Err("MakePipeShell could not sweep the moulding round the rectangle".into());
    }
    if !pipe.make_solid()? {
        return Err("the swept picture frame did not close into a solid".into());
    }
    Ok(pipe.shape().clone())
}
