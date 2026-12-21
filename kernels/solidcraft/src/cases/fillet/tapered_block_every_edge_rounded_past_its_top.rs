use crate::solids::*;

pub fn build() -> R<Body> {
    let (a, b, h) = (12.0, 8.0, 20.0);
    let foot = block((-a, -b, 0.0), (a, b, h))?;
    // its four sides drafted 15° in about its foot as they rise
    let sides = [v3(0.0, -b, h / 2.0), v3(a, 0.0, h / 2.0), v3(0.0, b, h / 2.0), v3(-a, 0.0, h / 2.0)];
    let tapered = solidcraft_kernel::draft(&foot, &sides, &Plane::XY, Vec3::Z, 15f64.to_radians())?;
    // the sides stand in by z tan 15° at height z: the middle of each of the twelve edges
    let inset = |z: f64| z * 15f64.to_radians().tan();
    let mut edges = Vec::new();
    for z in [0.0, h] {
        let (x, y) = (a - inset(z), b - inset(z));
        edges.extend([v3(0.0, -y, z), v3(x, 0.0, z), v3(0.0, y, z), v3(-x, 0.0, z)]);
    }
    let (x, y) = (a - inset(h / 2.0), b - inset(h / 2.0));
    edges.extend([v3(-x, -y, h / 2.0), v3(x, -y, h / 2.0), v3(x, y, h / 2.0), v3(-x, y, h / 2.0)]);
    solidcraft_kernel::fillet(&tapered, &edges, 4.0)
}
