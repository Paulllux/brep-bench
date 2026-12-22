//! The center locus is the sum of six symmetric segments and the two rounding balls.
use crate::shared::{boolean::between, e, offset::grown};
use springrep::{boolean::split, math::Vec3, topo::Brep};

pub fn build() -> Result<Brep, String> {
    let axes = [
        Vec3::X * 4.,
        Vec3::Y * 3.,
        Vec3::Z * 2.,
        Vec3::new(1., 8., -4.) * (2.5 / 9.),
        Vec3::new(8., 1., 4.) * (1.5 / 9.),
        Vec3::new(4., -4., -7.) / 9.,
    ];
    let mut core = between([-16.; 3], [16.; 3], "stock")?;
    // Each pair spans two opposite facets. The support distance is the sum
    // of the six projected half-lengths, since the translations are independent.
    for (i, a) in axes.iter().enumerate() {
        for &b in &axes[..i] {
            let n = a.cross(b).unit().ok_or("parallel generators")?;
            let h = axes.iter().map(|v| v.dot(n).abs()).sum::<f64>();
            for normal in [n, -n] {
                core = split(&core, normal * h, normal).map_err(e)?.1;
            }
        }
    }
    grown(&core, 1.5)
}
