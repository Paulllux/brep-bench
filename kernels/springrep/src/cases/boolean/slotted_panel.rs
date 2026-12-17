//! Each through slot is cut separately in the panel left by the previous cut.
use std::f64::consts::{FRAC_PI_2, PI};

use springrep::boolean::difference;
use springrep::math::Vec2;
use springrep::profile::{NamedSegment, Profile};
use springrep::sweep::extrude;
use springrep::topo::Brep;

use crate::shared::{at, boolean::between, e, parts::line};

pub fn build() -> Result<Brep, String> {
    let mut panel = between([0., 0., 0.], [200., 120., 3.], "panel")?;
    let slot = Profile::outline(vec![
        line((-4., -2.), (4., -2.), "bottom"),
        NamedSegment::arc(Vec2::new(4., 0.), 2., -FRAC_PI_2, PI, "right"),
        line((4., 2.), (-4., 2.), "top"),
        NamedSegment::arc(Vec2::new(-4., 0.), 2., FRAC_PI_2, PI, "left"),
    ]);
    for j in 0..9 {
        for i in 0..12 {
            let x = 12. + 16. * f64::from(i);
            let y = 12. + 12. * f64::from(j);
            let tool = extrude(&slot, &at([x, y, -1.]), 5., &format!("slot{i}_{j}")).map_err(e)?;
            panel = difference(&panel, &tool).map_err(e)?;
        }
    }
    Ok(panel)
}
