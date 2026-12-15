//! Both upright rounds have the same section all the way up. Round the two
//! corners of the plan together so the 10⁻⁷ strip between their contacts remains
//! a line of the profile, then sweep the plan up the rib's height.
use cad_kernel::build::prism;
use cad_kernel::corners::round;
use cad_kernel::planar::{Region, Seg};
use cad_kernel::recipe::region_profile;
use cad_kernel::topo::Brep;

const ROUND: f64 = 2. - 5e-8;
const SIDE: u32 = 1;
const END: u32 = 2;

pub fn build() -> Result<Brep, String> {
    let plan = Region::plain(vec![vec![
        Seg::Line { a: [0., 0.], b: [4., 0.] },
        Seg::Line { a: [4., 0.], b: [4., 8.] },
        Seg::Line { a: [4., 8.], b: [0., 8.] },
        Seg::Line { a: [0., 8.], b: [0., 0.] },
    ]]).tagged(&|_, i| [0, SIDE, END, SIDE][i]);
    let plan = round(&plan, &[SIDE], &[END], ROUND, 3)?;
    let profile = region_profile(&plan, [0.; 3], [1., 0., 0.], [0., 1., 0.], &|t| format!("step {t}"));
    Ok(prism(&profile, 0., 5.)?)
}
