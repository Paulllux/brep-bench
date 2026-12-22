//! A plate drilled with ten thousand holes.
use crate::shared::boolean::between;
use crate::shared::{at, e};
use springrep::boolean::difference_all;
use springrep::primitive::cylinder;
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let plate = between([0.; 3], [400., 400., 2.], "plate")?;
    let mut drills = Vec::with_capacity(10000);
    for i in 0..100 {
        for j in 0..100 {
            let base = at([2. + 4. * i as f64, 2. + 4. * j as f64, -1.]);
            drills.push(cylinder(&base, 1.5, 4., "drill").map_err(e)?);
        }
    }
    difference_all(&plate, &drills.iter().collect::<Vec<_>>()).map_err(e)
}
