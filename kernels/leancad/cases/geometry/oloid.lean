import cases.util
open LeanKernel Solid Bench

namespace Bench.geometry.oloid

/-- The convex hull of two circles. The kernel's `hull` is of finitely many points, and its lofts (`loft`, `Net.loft`) join
two sections in parallel planes; it has no hull of curves and no developable surface between two curves. -/
def solid (_ : Unit) : Res Solid :=
  throw "the convex hull of two circles: the kernel's hull is of points only, its lofts join sections in parallel planes, and it makes no developable surface between two curves"

end Bench.geometry.oloid
