# Concrete

A B-rep kernel in C++17, MIT-licensed: exact geometry where the surfaces are analytic (planes,
quadrics, tori, their intersections in closed form), rational B-splines with a measured error where
they are not (sweeps, blends, offsets, lofts), and its own deterministic elementary functions, so
that it computes the same bits on every platform.

`build.py` checks out the kernel's release and builds the runner with CMake. The implementations
are the recipes in `cases/`, one per case: each describes the solid as a sequence of the kernel's
operations (primitives, sketches, extrusions, revolutions, sweeps along a motion, booleans, blends,
offsets, lofts, B-spline patches), never its result. The runner reads the recipe of the case it is
given from `cases/<category>/<name>.json`, builds the solid, measures it from its own faces, and
writes it as STL and, given a third argument, as STEP.

Workarounds are listed in `workarounds.toml`.
