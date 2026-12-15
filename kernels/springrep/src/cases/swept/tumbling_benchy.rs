//! #3DBenchy tumbled along a cubic Bézier curve.
//! Building the boat and sweeping it under the composed motion exceeded the 120 s limit.
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    Err("unsupported: tumbling Benchy exceeded the 120 s benchmark limit".into())
}
