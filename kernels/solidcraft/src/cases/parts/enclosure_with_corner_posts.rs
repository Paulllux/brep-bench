use crate::solids::*;

pub fn build() -> R<Body> {
    let b = block((-40.0, -25.0, 0.0), (40.0, 25.0, 25.0))?;
    // the four vertical edges, each picked by its middle, rounded to radius 6
    let edges = [v3(-40.0, -25.0, 12.5), v3(40.0, -25.0, 12.5), v3(40.0, 25.0, 12.5), v3(-40.0, 25.0, 12.5)];
    let rounded = solidcraft_kernel::fillet(&b, &edges, 6.0)?;
    let mut enclosure = solidcraft_kernel::shell(&rounded, &[v3(0.0, 0.0, 25.0)], 2.0)?;
    let axes = [(-34.0, -19.0), (34.0, -19.0), (34.0, 19.0), (-34.0, 19.0)];
    for (x, y) in axes {
        enclosure = union(&enclosure, &zcyl(x, y, 4.0, 2.0, 20.0)?)?;
    }
    // each blind hole down to z = 10, its cylinder running past the post's top
    for (x, y) in axes {
        enclosure = cut(&enclosure, &zcyl(x, y, 1.5, 10.0, 21.0)?)?;
    }
    Ok(enclosure)
}
