//! Mill 16 channels along y, then 11 across them, each down to the same floor.
use springrep::boolean::difference;
use springrep::topo::Brep;

use crate::shared::{boolean::between, e};

pub fn build() -> Result<Brep, String> {
    let mut sink = between([0., 0., 0.], [60., 40., 14.], "stock")?;
    // The outside channels straddle the stock boundary, leaving a 1 mm margin.
    for i in 0..=15 {
        let x = 4. * f64::from(i);
        let tool = between([x - 1., -1., 4.], [x + 1., 41., 15.], &format!("column{i}"))?;
        sink = difference(&sink, &tool).map_err(e)?;
    }
    for j in 0..=10 {
        let y = 4. * f64::from(j);
        let tool = between([-1., y - 1., 4.], [61., y + 1., 15.], &format!("row{j}"))?;
        sink = difference(&sink, &tool).map_err(e)?;
    }
    Ok(sink)
}
