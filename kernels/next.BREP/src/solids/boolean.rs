//! Helpers shared by the boolean and tangent cases: the kernel's boolean under its default
//! options, and the rigid motions that place an operand.
#![allow(unused_imports)]
use super::*;
use brep_kernel::{
    boolean_operation, transform_brep, AffineTransform, BooleanOperation, BooleanOptions,
    BrepSolid, KernelRefusal, Vec3,
};

/// `a ∪ b`.
pub fn union(a: &BrepSolid, b: &BrepSolid) -> Result<BrepSolid, KernelRefusal> {
    boolean_operation(a, b, BooleanOperation::Union, &BooleanOptions::default())
}

/// `a − b`.
pub fn cut(a: &BrepSolid, b: &BrepSolid) -> Result<BrepSolid, KernelRefusal> {
    boolean_operation(a, b, BooleanOperation::Subtract, &BooleanOptions::default())
}

/// `a ∩ b`.
pub fn common(a: &BrepSolid, b: &BrepSolid) -> Result<BrepSolid, KernelRefusal> {
    boolean_operation(a, b, BooleanOperation::Intersect, &BooleanOptions::default())
}

/// `solid` turned by `angle` (radians, right-handed) about the z axis.
pub fn turned_about_z(solid: &BrepSolid, angle: f64) -> Result<BrepSolid, String> {
    let (s, c) = angle.sin_cos();
    #[rustfmt::skip]
    let turn = AffineTransform::new([
        c, -s, 0.0, 0.0,
        s, c, 0.0, 0.0,
        0.0, 0.0, 1.0, 0.0,
        0.0, 0.0, 0.0, 1.0,
    ])?;
    transform_brep(solid, turn, false)
}

/// The direction `tilt` degrees from +z toward the direction in the xy plane `turn` degrees from
/// +x toward +y: (sin tilt · cos turn, sin tilt · sin turn, cos tilt).
pub fn leaning(tilt: f64, turn: f64) -> Vec3 {
    let (st, ct) = tilt.to_radians().sin_cos();
    let (sp, cp) = turn.to_radians().sin_cos();
    p(st * cp, st * sp, ct)
}

/// The block `length` × `width` × `height` from the origin, drilled through from its top to its
/// bottom by a round hole of radius `radius` whose axis passes through (`x`, `y`, `height`/2) along
/// `axis` (a unit vector with a positive z part). The drill is a cylinder about that axis running
/// past both faces: its ends are square to the axis, so each is moved out along it until its
/// whole rim, `radius` · sin of the lean either side of the axis in z, is a further `height`/2
/// clear of the face.
pub fn drilled_aslant(
    (length, width, height): (f64, f64, f64),
    (x, y): (f64, f64),
    axis: Vec3,
    radius: f64,
) -> Result<BrepSolid, crate::Refusal> {
    let block = brep_kernel::make_box_brep(p(0.0, 0.0, 0.0), length, width, height)?;
    let cos = axis.z;
    let sin = (1.0 - cos * cos).max(0.0).sqrt();
    let half = (height + radius * sin) / cos;
    let base = p(x - half * axis.x, y - half * axis.y, height / 2.0 - half * axis.z);
    let drill = brep_kernel::make_cylinder_brep(base, axis, radius, 2.0 * half)?;
    Ok(cut(&block, &drill)?)
}
