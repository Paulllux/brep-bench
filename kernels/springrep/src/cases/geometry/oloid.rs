//! An oloid: the convex hull of two circles, each through the other's centre.
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    Err("springrep has no convex hull of circles or developable loft with a common tangent plane along each ruling".into())
}
