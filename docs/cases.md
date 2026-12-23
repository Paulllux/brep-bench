# The cases

Each case lives in `cases/<category>/<name>.md`: a TOML header with its closed forms, then a
description in plain words. This page tours the suite in roughly the order it grew, from textbook
solids to the hardest ground. Each heading names the directories under `cases/` it draws from. How
a case is written and graded is in [SPEC.md](../SPEC.md).

Many descriptions end by stating the solid once more as a set of points, under **As a set:**, in
[a notation the specification defines](../SPEC.md#the-solid-as-a-set): the napkin ring is
`B₅ ∖ { ρ ≤ 3 }`, a box grown by 1 is the box `⊕ B₁`. It is optional, it is not graded, and the
words stay the definition. A description may also end with
[a derivation of its closed forms](../SPEC.md#a-derivation), folded until it is opened, as
`fillet/l-prism-convex-edges` does.

## Textbook solids (`primitives/`, `boolean/`, `sweep/`, `fillet/`)

- **Primitives:** box, cylinder, cone, sphere, torus, extrusion, revolution, and an extrusion
  aslant, whose height is not its length.
- **Booleans:** coincident and partly coincident faces, tangencies, Steinmetz solids, spheres, tori,
  a run of nine cuts, and a ring of six overlapping holes, the last of which cuts the core loose, so
  that both pieces must be kept.
- **Sweeps:** a circle along helices and arcs.
- **Fillets:** one edge, every edge of a box (three meeting at each corner), and a cylinder's rim.

## Harder ground (`nurbs/`, `tangent/`, `fillet/`, `chamfer/`, `spline/`)

NURBS surfaces in Booleans; tangent and near-tangent contact; intersection curves that cross
themselves (Viviani's figure eight, where a cylinder touches a ball from inside, and Villarceau's
circles, where a plane touches a torus twice); fillets and chamfers that consume faces; chamfers
meeting at a corner, three or four to it, mitered or cut flat; a conic blend whose section is a
parabola, not a circle; three concave rounds meeting at a notch's inside corner in an eighth of a
sphere; rounds on freeform faces, a NURBS cylinder's rim and an edge of a Bézier dome; the
junction of a tee of two cylinders, whose round is no torus; and splines. Two NURBS balls meet in
their common lens, every point of the intersection on two freeform faces.

Rounds and chamfers at the corners where they are hardest to place and the answer is still one
solid. A block with a corner cut off aslant has every edge rounded, its corners closed by balls
touching three faces that meet at no right angle: at a radius that leaves the slanted triangle a
smaller one, at the radius that shrinks it to a single point of tangency, and past it, where the
rounds swallow the face whole and the block is rounded as if it had never been cut. A round and a
chamfer are run over the end of a larger round, along the tangent chain of an end face's rim, a
quarter torus or a quarter cone about the first round's axis. And a D-shaft's end is chamfered
round its arc and its flat, a cone and a plane meeting in a mitre at the edges left sharp.

The rounds a moulded part is made of, where draft makes every corner a cone. A boss with rounded
corners and 5° of draft stands on a plate, and its root is rounded, its top rim rounded and its
top rim chamfered: one tangent chain each time, of planes and cones, the round a torus about each
corner's axis and the chamfer a cone, none of them square to the faces it meets. The mould's side,
a drafted pocket, has its floor rounded the same way. A tapered block has every edge rounded at a
radius no ball reaches its top with: the top face is rounded away, and the rounds of its long sides
meet along a ridge it does not have. And an edge is rounded and chamfered into an end cut at a
compound angle, the round running out on a plane oblique to its axis.

Rounds meet at the hardest corners: four at each corner of an octahedron, closed by the one ball
that touches all four faces; four at the apex of a pyramid on a rectangle, where no ball touches
all four, so the apex splits into two patches of sphere and a round along a ridge the pyramid
never had; a convex round turned around the end of a concave one, at an L-block's inside corner;
and concave rounds turned around a square boss's rounded corners at its root. The first two are
stated as the union of every ball inside the solid, the last two as their rounds made one after
another, since rounds of opposite convexity can close a corner more than one way.

Chamfers with two distances on the edges of a ball: a hemisphere's rim, the slanting rim of a ball
cut flat above its middle, a spherical sector's rim on its cone, the rim of a ball bored through,
the concave edge where a ball sits on a post, and the rim of the lens two balls share.
Each distance is a chord, a straight line from the edge in the plane square to it, so on a ball it
is not the arc along the face, and the bevel is the cone between the two circles the chords reach.

One chamfer case is [parameterized](../SPEC.md#a-parameterized-case):
[a spherical sector's rim chamfered by a distance and an angle](../cases/chamfer/sector-rim-distance-angle.md),
stated over the ball's radius, the cone's half angle, and the chamfer's distance down the cone and
angle to it, with one closed form for all of them. As the numbers move, the chamfer's cone widens
upward, stands as a cylinder, or narrows upward toward an apex above the solid, and runs from
nearly the whole rim to nearly the pole. Its public instance is
[the narrow sector chamfered 2 at 45°](../cases/chamfer/narrow-sector-rim-distance-2-angle-45.md),
which stays a case of its own, as do its siblings at other numbers; the parameterized case is also
run at probes on the edges of its space, about the cylinder and where the chamfer stands square to
the cone, and at a secret set.

Blends with no analytic surface to fall back on. Variable rounds whose radius runs linearly along
the edge: down to nothing at a cube's corner (a cone with its apex on the vertex), along an inside
edge, along an obtuse edge of a hexagonal prism, and round a half cylinder's curved rim. Variable
chamfers: one distance growing along a cube's edge, a hyperbolic paraboloid, and a distance growing
round a curved rim, ruled between a spiral of Archimedes and a helix. Rounds and chamfers along
edges that are no circle: an elliptic cylinder's rim, the rim of an elliptic hole and the root of
an elliptic boss, and the rim of a periodic B-spline bean with a dent, where the round turns from
convex to saddle. Each is a pipe or a surface of constant slope about the edge's parallel curve, and
each has its closed form from the edge's length alone. And sections that are no circle on a curved
edge: a cylinder's rim blended by a parabola and rounded by a quarter ellipse.

## Solid sweeps (`swept/`)

Everything a tool passes through as it moves, from a ball swung through a block (a closed form) to
a wheel screwed along a rod, a rack rolled around a gear blank and a torus tumbling through space,
whose walls are envelopes no kernel here can yet build.

Ten [tumbling-torus regressions](tumbling-torus-regressions.md) isolate thin material,
nearly perpendicular axes, a longer roll interval, and the union, intersection and difference of
opposing sweeps. Thickness and interval controls, plus both Boolean operands separately, show
which stage a kernel reaches. The cases stay unsettled; the originating field-mesher failures
and native B-rep refusals are recorded separately.

Five gears cut by their mates make a ladder from bevel to worm. In each the blank turns about the z
axis while the tool turns about a line square to it, at the pair's ratio, and only the distance
between the shafts and the tool change: a
[straight bevel gear](../cases/swept/straight-bevel-gear-cut-by-its-pinion.md) whose pinion's
axis meets its own, a [hypoid gear](../cases/swept/hypoid-gear-cut-by-its-pinion.md) whose
pinion's axis misses it by 12 (one tooth space each, the tool a straight-sided pinion tooth), and
then, the pinion become a single-start worm that cuts every tooth over one turn of the gear, a
[spiroid face gear](../cases/swept/spiroid-face-gear-hobbed-by-its-worm.md) under a tapered worm,
a [helicon face gear](../cases/swept/helicon-face-gear-hobbed-by-its-worm.md) under a cylindrical
one, and a [worm wheel](../cases/swept/worm-wheel-hobbed-by-its-worm.md) with the same worm beside
its rim. Beside the spiroid, its worm's thread
[cut short and turned once in mesh](../cases/swept/tapered-thread-turned-once-in-mesh.md), with no
blank, asks only its hard part: the envelope a tapered thread's flanks sweep under two turns about
skew axes.

## Solid sweeps at their hardest (`swept/`, `nurbs/`, from geomsolver's sweep epic)

The degenerate contacts and trims that
[geomsolver's exact-sweep epic](https://github.com/bmander/geomsolver/issues/721) found, each a
solid of its own, its `origin` naming the box it comes from. Where the swept solid has a closed
form it is given (Steiner's formula over a zonotope, Pappus over a shadow, a helicoid's area in
logarithms); most of the rest are unsettled.

- **Contacts that degenerate:** a flat end kept in its plane, a ring in contact all round, a sharp
  rim met edge on, a characteristic closed on itself, a bar's side touching along a whole line, an
  edge whose fan holds the turn's axis, a ring lying flat slid past its hole and short of it, a
  turn's axis passing through a flat or through the tool, a ball reaching across it.
- **Tools beyond lines and circles:** vertices (a short bar and a tetrahedron screwed), rounded
  blocks, an apex on the axis (a V bit, a cone's point), an end mill's round rim under a screw, an
  annular shadow that leaves a loose core, a wheel with an elliptic meridian, a bar whose section is
  a periodic B-spline, a coil spring that is itself a sweep, a drafted slot.
- **Sweeps that stop inside:** drums, bull-noses, drills, domed mills, a half drum and bars swung
  partway into a curved block, a bar and a drum plunged aslant, a thread stopped short and one run
  out by a second motion.
- **Motions beyond a screw:** paths of pieces, frames along a spline (a key, a leaning bull-nose, a
  wheel), a lead that grows, a cube tumbling, a square on a planet carrier, a spline that loops over
  itself, and a challenge for a kernel that has built #3DBenchy: the boat rolled, pitched and yawed
  at once along a spline, every one of its 1385 faces an envelope.
- **Trims and folds:** a ring pushed in past the lean where its outline cusps, a ball screwed round a
  helix tighter than itself, a thread so fine its crests are sharp, a cube spun about its diagonal
  into a sealed void of two cones and a hyperboloid, a helical tunnel sealed inside a rod.
- **Coincidences:** a NURBS sleeve on a drum's cylinder, and two flat B-spline patches overlapping in
  one plane.

## Lofts (`loft/`)

Lofts beyond two sections joined edge to edge: a square lofted to an octagon and to a circle, each
corner of the square paired with a whole side or arc; rectangles whose corners run along four
Bézier guides, one pinched to 0.4 thick on its way from 24 × 6.4 to 6 × 24.4 and one closing to a
spire's point; and sections turned as they rise, along spiral and helical guides, a square
tapering through a half turn and a blade 40 × 0.4 twisted through a whole one. All but the
square-to-round have closed forms; its cones' area is an elliptic integral, which OCCT and
cad-kernel agree on.

A loft may also go wrong in which section or which corner it joins to which. Three rectangles, the
middle one a waist, each with a round hole, are joined by a ruled loft, creased at the waist: one
that drops the middle section, or runs smoothly through all three, is another solid. And a square is
lofted to the same square with each corner joined to the next one round, by straight lines: its four
walls are hyperbolic paraboloids, and it holds two thirds of the cube that the plain pairing makes.

## Offsets (`offset/`)

Solids grown or shrunk by a distance, to every point within that distance of the solid or at least
that far inside it. They run from a box grown or shrunk and a cylinder's rims rounded, through
concave edges kept sharp or rounded and the oblique corners of a tetrahedron and a cone's apex, to
offsets that cross themselves: a groove grown shut, a flange shrunk away, and a torus grown past
its hole into an apple. A ball bounded by one NURBS face is grown too, its offset run through the
poles where the face's parameters pinch, and an elliptic cylinder is grown and shrunk, its side
offset to a curve that is no conic: shrunk within its least radius of curvature it has a closed
form, and shrunk past it the offset turns back on itself in swallowtails that must be trimmed.
A cylinder cut by a plane at 45° is grown by 1.5, 2, 2.5 and 4, the last two past its elliptic
edge's least radius of curvature, where the whole tube about the ellipse would cross itself; the
solid is convex, so Steiner's formula gives each exactly.

One offset case is [parameterized](../SPEC.md#a-parameterized-case):
[a block with a blind bore, grown](../cases/offset/blind-bored-block-grown.md), stated over the
block's three sides and the round on its edges, the bore's diameter and depth, and the growth,
with one closed form for all of them. As the numbers move, the bore stays open with its floor
raised, closes under the raised floor, or fills to a dimple of spindle torus, with or without a
flat at its bottom. Its public instance is
[the deep blind bore grown past its radius](../cases/offset/blind-bored-block-grown-past-its-bore.md),
which stays a case of its own; the parameterized case is also run at probes on the edges of its
space and about the three boundaries between those shapes, and at a secret set.

Shrunk and grown through features a machined or molded part has, where no face is square to an
axis: a drafted block shrunk by an electrode's spark gap, and a tapered one shrunk until its top
vanishes and its sides meet in a hip-roof ridge; a block with a corner cut off aslant, shrunk so the
cut is the same triangle at half its size, and shrunk until it closes to the point where four moved
planes meet; a block drilled through at 30°, its hole grown into the solid as the solid shrinks;
and a plate with a countersunk hole, grown (its bore, cone and three rims moved into the hole, the
rims turned to tori) and shrunk (the bore and cone moved apart to a sharp edge). Each is a polytope
of moved half spaces, a slanted cylinder between parallel planes, or a solid turned about an axis
whose offset Pappus's theorems give.

A dumbbell shrunk beyond half its neck width splits into two separate bodies, each keeping the
curved bulge at the lost neck's mouth. Both bodies must survive; unlike the dumbbell shell, it is
the material itself that separates. Its volume and area have closed forms.

## Thickened sheets (`thicken/`)

A sheet (a face or faces with no solid behind them) thickened into the solid between it and its
faces moved along their normals, to one side or to both. They run from a flat rectangle and a plate
with holes, through curved sheets whose rims sweep cones or cylinders (a half pipe either way, a
whole tube closed on its seam, a spherical cap, a cone's side, the saddle of a torus's inner half)
and a parabolic trough made as a B-spline, to sheets of several faces: a bent flange, an angle and
an open box thickened outside their creases with the corners kept sharp or rounded, or inside them,
where the moved faces cross. The hardest thicken a hemisphere by its whole radius, so that the
moved face shrinks to a point at its center; close a sphere's skin into a hollow ball; and thicken
a bend past its own radius, so that the moved bend turns inside out and is no part of the solid.

## Shells (`shell/`)

Solids hollowed to a wall of constant thickness (one has three), open at some of their faces or
closed around a void. They run from a box open at its top, at two faces opposite or sharing an edge,
or at every face but one, through walls grown outward rounded or sharp and an L's inside corner
rounded or kept sharp, to the thickness at its limits: walls that meet at half the width and hollow
nothing, a slot 0.02 wide, a wall 0.001 thick, rounds shrunk to an edge or consumed, a neck whose
walls cross and fill it, and a bore's tube running into a wall. Curved walls bring a cup, a bowl
through its pole, a cone's apex moved in, a cone frustum whose cavity closes to a point below its
opening, seals into a ring against a bore, or is never made at all, a capsule open at a dome tangent
to its side, a torus hollowed and one halved into a pipe, a bore opened into a hollow block, a
cylinder open at its side that falls into two disks, and a ball cut by a plane whose cavity reaches
it aslant, through a pinhole, or not at all. A half ball shelled outward and open at its dome has
only its flat face to move: it runs on until it meets the sphere, leaving a slice of the ball 0.5, 1
or 2 thick under the opening.

A molded tub, its sides drafted 5° and its corners rounded so that each corner is a cone, is shelled
open at its top: every wall moves in along its slanted normal and every cone about its axis. A cup
with a flat back has a thickness for each kind of wall: its round side 3, its back 4 and its floor
5.

## Geometry (`geometry/`)

Surfaces beyond the plane, cylinder, cone, sphere and ring torus:

- **Quadrics no circle makes:** an ellipsoid of three unequal axes (whole, and halved through its
  widest section), an oblate spheroid, an elliptic cylinder and an elliptic hole, hyperboloids of
  one sheet (turned from a hyperbola, and ruled between two circles a quarter turn apart) and of
  two, and a paraboloid.
- **Tori that pinch:** a horn torus closed to a point, a spindle torus whose surface passes through
  itself and the lemon it sweeps twice, and a ring torus whose hole is 0.02 across.
- **B-splines at their edges:** a saddle trimmed by a drum and bored through, periodic curves with
  no end swept straight and turned into a ring, a ball and a cone each bounded by one NURBS face
  whose rows of poles collapse to a point, and a Bézier patch of degree 15.

All but the last have closed forms, some in elliptic integrals.

## Drafts (`draft/`)

Faces of a solid turned about a neutral plane until they lean a few degrees from a pull direction,
as a molded part's walls must, the faces beside them trimmed to suit. They run from a box's sides
drafted inward, outward, about its middle or one side alone, through a boss on a plate, a hole and
a pocket's walls drafted to widen toward their openings, an L's sides about its concave edge, and
rounded corners drafted with the sides they are tangent to, the rounds becoming cones; to a
cylinder parted at its middle and drafted away from the parting line both ways, faces drafted
through the ellipses where a hole comes out of them, and a box drafted until its top is consumed,
which leaves a hip roof. Every one has a closed form.

## Form features (`feature/`)

Features that end on a face rather than at a length: a square pad extruded down until it meets a
cylinder, a post extruded up inside a hollow dome until it meets the dome's inside, a rib turned
about a hub until it meets a stop, and a hole drilled through the first wall it meets and no
further. A post extruded up to a gabled ceiling ends on two slopes at once, across the ridge between
them; a vent is drilled at 30° into a sealed round void until it comes out into it, so that the
void's boundary and the block's become one. One hole goes right through: drilled at 30° across a
step, it has its mouth on three faces, both treads and the riser between them.

## Sweeps along paths with sharp corners (`sweep/`)

The section is carried around each corner one of two ways: mitered, each run cut by the plane
bisecting the corner (a square bar around a 60° corner, a round pipe along three edges of a cube,
and a rabbeted molding around a picture frame), or turned about the corner, which fills the
corner's outside with a quarter ball.

## Singular points (`singular/`, and nearby cases in `boolean/`, `tangent/`, `fillet/`)

A cut or an intersection that runs through the one point where a surface's parameters pinch, a
sphere's pole or a cone's apex: a ball halved through its poles or cut aslant through one, two
balls whose circle passes through a pole of each, a napkin ring whose ball has its poles on the
rims and one whose poles lie a hair outside them, a cone halved or cut aslant through its apex, and two spherical sectors sharing their apex,
whose cones meet in two rulings from it. Each case says where the poles go, since a kernel free to
choose would turn them out of the way.

Near them come a golf ball, 62 dimples whose rims pass the poles of their balls at every distance;
a cube united with itself turned 0.001°, whose sides cross at that angle and whose union is larger
than the cube by more than a pass allows; and a block's top rim rounded along eight edges each
running on tangent into the next.

## Surface intersections at their hardest (`tangent/`, `singular/`, from the SSI corpus)

Solids built around the classes of [ssi-corpus](https://github.com/jyviko/ssi-corpus), a corpus of
surface/surface intersections, each case naming the corpus case it comes from (`origin`). Loops so
small a coarse search steps over them: a ball's cap and a paraboloid's tip each 10⁻⁴ high, around
the pole of each. Planes that cross at a slope of 10⁻⁶, leaving a wedge 5·10⁻⁶ thick. Contact
along lines and at isolated points: a cylinder inscribed through a cube, touching four faces
along a line each; a torus touching a square slab's four sides at a point each; a paraboloid's
vertex on a block's face; and a ball fitting the bottom of a paraboloid cup, where the two agree to
more than first order. Faces that coincide over part of their extent: two half balls of one ball,
their poles a quarter turn apart, and two half tori of one torus. A saddle cut level through its
saddle point, where the plane meets it in two lines that cross. Every one has a closed form.

Walls a hundredth of a small solid's size thick, left where a copy a hundredth wider has the solid
taken out of it: a cylinder 0.0015 across and as tall, a cone and a square prism of that size, each
on the copy's own axis and between its own end planes, so the tube, the shell and the square tube
left over are 0.0000075 thick and end in the planes both solids share.

Thin walls at ordinary size: a cylinder of radius 5 and height 10 with a coaxial cylinder taken out
between the same end planes, leaving a tube whose wall is 0.001, 0.0001 or 0.00003 thick, and a cone
of base radius 5 hollowed by one of base radius 4.999 that shares its base plane and apex, leaving a
shell 0.001 thick at the base that runs to nothing at the apex.

## Faces moved: direct edits (`edit/`)

A finished solid changed by moving some of its faces rather than by redoing the steps that made it,
the faces beside them extended or trimmed to meet them, as a draft does. A drilled block's top is
raised and the hole runs on with it, an L's step is pushed out, a hole's wall is offset to widen
it, and a top is raised carrying its round along rather than stretching it. Every one has a closed
form.

Two holes widened until they overlap add a change of topology: their cylindrical walls must trim
against each other and the two openings become one. The result is given by the union of two disks
extruded through the plate, so its measures also have closed forms.

Faces deleted, and the gap they leave closed by the faces round them, each run on along its own
surface until they meet: a round and a bevel on a block's edge and on a cylinder's rim, the round
in an L-block's inside corner and the one at a boss's foot, a hole's countersink, three rounds and
the ball where they meet at a cube's corner, all twenty rounds of a box, the two rounds along a
block's top deleted together, a cylinder's two rounded rims, and the round on a drilled hole's rim,
where the top runs inward to meet the bore. Rounds whose neighbours are curved go the same way:
a cone frustum's top rim, a hemisphere's rim, a blind bore's floor and the root of a ball standing in
a plate, and bevels in three of those places; a half torus's rims, where the round meets a torus; a frustum with both rims rounded, both rounds deleted or only the top one; and rounds between two curved faces, a turned post's shoulder between its cylinder and its cone, the ridge between two cones, and a domed post's rim between its cylinder and its ball; the same three again with the upper part made turned about the axis first, so that each rim and its round come in two pieces. A closed tangent chain goes too, the eight rounds round a rounded box's top, and a hole's two
rounded rims together. Each result is the
solid as it was before its round or bevel was made. A hole's wall and a boss go the same way, more
simply: their edges are whole circles in the faces left, which close over them.

Three deletes whose gap no pair of neighboring faces closes by itself: an L-block's step, whose
riser and tread go together and leave two faces that have never met to run on and meet; a
half-round notch through a block's side; and an open slot of two flats and a half cylinder. In the
last two the side the cut came in through closes over it.

Deletes where the faces round the gap lie on one surface, which runs on across it: ring grooves
turned into a shaft, a cone frustum and a tube's bore, a V-groove and a round-bottomed groove in a
shaft, each groove's faces deleted together; a flat milled along a shaft, two opposite flats, a flat
on a cone frustum and one on a ball; an open keyway in a shaft and a keyway along a hub's bore.
Each result is the solid as it was before the groove, flat or keyway was cut.

## Filled surfaces (`fill/`)

A surface made to fill a loop of edges, the bilinearly blended Coons patch, capping a block: four
straight edges, whose patch is a hyperbolic paraboloid with a closed form, and four parabolas, which
make a saddle with none. Kernels' fills differ: one that minimizes an energy, or a Coons patch
blended by cubic rather than linear functions, makes another surface, of the same volume over the
straight edges but not the same area.

The patch also halves a regular tetrahedron, filling the skew loop of four of its edges: the half
below it has three faces, and thins to nothing at two corners where the patch is tangent to a flat
one.

## Real parts (`parts/`, and some in `sweep/`, `swept/` and `boolean/`)

Scenarios taken from the example documents of [geomsolver](https://github.com/bmander/geomsolver)
and written out in plain words, most in `parts/` and others filed by the feature they test: a
flange, a pulley, a tray, a star handle, a turned shaft, ducts swept along a bend. Most have closed
forms. Where one has none, its answer is accepted only when two kernels, each built independently
from the case's words alone, agree; that agreement also shows the words describe one solid.

## More of the hardest ground (`boolean/`, `singular/`, `tangent/`)

A cube drilled through by fifteen holes of one radius on a grid three ways, nine points each on
three holes' axes, where three cylinders cross square to each other (twenty-seven Steinmetz
crossings, nine of them inside a tricylinder); three bodies nested in each other's hollows, a
hollow ball inside a hollow ball, none of them concentric; twelve balls on a ring, joined one after
another; a hoof cut from a cylinder through a diameter of its base, whose curved side narrows to
nothing where base, top and side meet; a tube bored off center, its wall a millionth of its
radius thick on one side; and a lens of two unequal balls, the line through their centers aslant
to every axis.

Two coaxial tori in common meet in two separate circles, bounding a ring whose meridian is a
disk lens. Four balls at a regular tetrahedron's vertices have a Reuleaux tetrahedron in common,
its spherical patches meeting three at each vertex. Two disjoint tori linked through each other
test separate bodies with linked placement, rather than nested cavities; volume, area and mesh
closure alone do not verify that link. All three cases have closed-form measures.

A small cylinder, 0.0015 across and as tall, with a copy of itself raised a hundredth of its height,
and with another slid sideways a fiftieth of its radius: their common part, the cylinder less the
copy, and their union, six in all. Raised, the copy's side lies in the cylinder's own side and the
cut leaves a disc a hundredth as thick as it is wide; slid, the two sides cross in two lines and
the cut leaves a crescent 0.000015 wide at its widest. A tolerance that does not shrink with the
model takes the two sides, or the copy's end and the cylinder's, for one.

## From brep-conformance (`scale/`, and some in `boolean/`, `fillet/` and `offset/`)

Single instances of the generated families of
[brep-conformance](https://github.com/springcraft-ai/brep-conformance) (MIT), springrep's suite,
chosen where its published runs show kernels failing and brep-bench had no case like them. Each
names its family in its `origin`; its parameters are picked to be stated plainly rather than
drawn at random, and its answer is a closed form derived here, not taken from that suite.

- **Scale** (`scale/`): a lens of two balls united and a Steinmetz bicylinder, a million from the
  origin along directions no axis lines up with; the same lens and bicylinder a few microns across;
  and the lens tens of metres across. The solids are ordinary; the coordinates are not, against a
  kernel's fixed absolute tolerance.
- **A chain of three balls** united one after another, the middle one overlapping both ends, and
  the chain halved by the plane through all three centers, which meets every circle where two
  spheres cross at its diameter's ends.
- **Fillets at the limits**: a ridge where two faces meet at 179°, rounded by a radius twenty times
  the solid's size; a knife edge of 5° rounded by 0.1, its contacts far back along the blade; and
  a block's edge broken by a flat 0.00014 wide and rounded over by a ball too big to touch the
  flat, so that the round takes it away.
- **A drilled plate grown to and past its hole's radius**: the hole closes, onto its axis or past
  it, and each end leaves a dimple in the grown face, part of a horn torus coming down to a cusp on
  the axis, or of a spindle torus that crosses itself there.

## Integration tests (`integration/`)

Whole models that take many of a kernel's features at once, where a case elsewhere tests one. The
first is the Utah teapot: Martin Newell's 32 bicubic Bézier patches, given by their control points,
made a solid as the union of its body, lid, spout and handle, each sewn from its patches and
closed by flat faces bounded by Bézier curves. It asks for surfaces that close to a point (the
bottom and the knob), faces sewn into solids, Booleans between free-form surfaces where the spout
and the handle run into the body, a lid lying on the body's flat top, and a point where the
handle's end touches the body. The four parts' volumes are exact; the union's measures have no
closed form, so it is unsettled until two kernels agree.

The second is #3DBenchy itself, from its designer's own CAD file, released in STEP and now in the
public domain (CC0). It is a reference shape, not a description: the solid is the STEP file beside
the case, and its answer is that file's own volume, area, centroid and inertia tensor, as the
harness reads it, to 2e-5 (the file's edges are loose enough that two careful readings of it
differ by 1.1e-5). A pass is the original itself; short of it, the board shows how near each
result came, its likeness to the reference (the volume in common over the volume of either),
beside its lines of code. Open CASCADE and cad-kernel build the same approximation, 0.959 like it,
in 156 and 162 lines: the hull the reference's own 12 × 6 bicubic net and its mirror image, sewn
with a ruled stern and two planes; the deck well a ruled loft through four plans; the wheelhouse,
its roof and the cargo box the common parts of half-spaces under the reference's own planes; and
the doors, windows, chimney, rod holder and hawse pipes cylinders on its own axes.

Then NIST's five Combined Test Cases (`nist-ctc-01` … `nist-ctc-05`), the test parts of its MBE PMI
Validation and Conformance Testing project, public domain: a machined dog-bone plate, a cast
housing, a sheet-metal bracket, a pocketed plate that fits the housing, and a turned flange. Each is
a reference shape, as #3DBenchy is: NIST's own AP242 file, byte for byte, its answer that file's
volume, area, centroid and inertia tensor as the harness reads it, to 1e-6 where Open CASCADE's
reading agrees that closely (CTC 1, 3 and 4, CTC 3's to 1e-14) and to 4e-6 where the file's loose
edges part the two readings by up to 1.9e-6 (CTC 2 and 5). They take a kernel's everyday machining
features at a real part's scale: hundreds of faces of cylinders, cones, tori and fillets, drilled
holes, bends and B-spline surfaces. `ctc-03-metric-enclosure` is CTC 3 re-authored in Aetheris as a
metric part of its own: 2 mm stock and round metric dimensions where NIST's is in inches.

## Machining (`cnc/`)

Parts made the way a CNC machine makes them: a blank less everything its cutters pass through as a
program moves them, five programs of growing difficulty and a slot of two moves. Each move of a
program is one rigid motion at a steady rate, a slide or a turn, so the solid is a stock cut by the
union of the solids it sweeps: hundreds of them in the five, overlapping their neighbours along and
across the passes, their walls and floors lying on one another where passes repeat at new depths.
Those five are stress tests: few kernels sweep a solid at all, and none that does was built for a
program of hundreds of moves.

- **A flat end mill profiling a cross** at three step-downs: 79 moves of lines and arcs, planes and
  cylinders only, the laps' walls coincident. Exact by Pappus.
- **A bull-nose mill profiling a six-lobed flower** at three step-downs: arcs only, convex and
  concave, its corner sweeping tori. Exact by Pappus.
- **A 2.5-axis program of three tools**: a pocket round a round island cleared at three depths by
  raster passes and finished round its walls, a bore, and four pecked holes with conical ends, nearly
  400 moves. Exact, because the passes clear the pocket to its outline and no further.
- **A ball-end mill finishing a free-form surface** in 41 zigzag raster passes, 944 straight moves
  between points sampled on the surface, aslant, leaving scallops between the passes. Unsettled.
- **A dome machined in five axes** by four cutters in 238 passes: roughed by a bull-nose mill in
  level rings, finished by a ball-end mill held square to the dome along 180 meridians and round 15
  circles near its pole, then spot-faced and drilled square to it. Unsettled.
- **A T-slot milled round a square corner**: two moves only, but the cutter is wider at its end than
  above it, so the slot is undercut, with a ceiling, and turns sharp on the inside of the corner and
  round on the outside. Exact.

## Holdout sets (the cases tagged `parameterized`)

A [parameterized case](../SPEC.md#a-parameterized-case) states a case of the suite over its
numbers, with one closed form for all of them, and is run beside its public instance at probes on
the edges of its space and at a secret set, its holdout set, drawn from a seed the board does not
show. The board draws each kernel's holdout sets side by side: what it passes of them, against
what it passes of the public cases, tells a kernel that builds the solid from one fitted to the
instance that was published. So their numbers move features against one another, and do not only
scale them. Beside the two above (a sector's rim chamfered, a blind-bored block grown):

- **A block drilled through aslant**
  ([`boolean/block-drilled-through-aslant`](../cases/boolean/block-drilled-through-aslant.md)):
  the hole anywhere in the block, leaning up to 60° toward any side, its mouths ellipses.
- **A disk with any number of holes indexed around it**
  ([`boolean/indexed-pattern-of-any-count`](../cases/boolean/indexed-pattern-of-any-count.md)):
  from one hole to twenty-four, a whole number, up to holes that nearly touch.
- **Two crossed cylinders' common part**
  ([`boolean/crossed-cylinders-common`](../cases/boolean/crossed-cylinders-common.md)): the
  Steinmetz solid with its axes at any angle from 20° to 160°.
- **Two balls' common part**
  ([`boolean/two-balls-common`](../cases/boolean/two-balls-common.md)): the second ball anywhere
  that it overlaps the first, off every axis, a lens until the smaller ball is inside the larger.
- **A drilled block's hole deleted**
  ([`edit/drilled-block-hole-deleted`](../cases/edit/drilled-block-hole-deleted.md)): the same
  leaning hole, taken out again by deleting its wall; the answer is always the block.
- **A box with its four sides drafted about a level**
  ([`draft/box-sides-drafted`](../cases/draft/box-sides-drafted.md)): the neutral plane at any
  height, the sides leaning inward or outward, up to where the top or the floor would close; and
  through no draft at all.
- **A cylinder's rim rounded** ([`fillet/cylinder-rim-rounded`](../cases/fillet/cylinder-rim-rounded.md))
  and **a block's edge rounded** ([`fillet/block-edge-rounded`](../cases/fillet/block-edge-rounded.md)):
  each up to the round that consumes a face, the cylinder's top to a dome or its side to nothing,
  the block's face to a tangent edge.
- **A disphenoid grown** ([`offset/disphenoid-grown`](../cases/offset/disphenoid-grown.md)): the
  tetrahedron on alternate corners of any box, no two of its dihedral angles alike, by Steiner's
  formula.
- **A plate drilled off its center, grown**
  ([`offset/plate-drilled-off-center-grown`](../cases/offset/plate-drilled-off-center-grown.md)):
  the hole anywhere in the plate, grown short of its radius, by it and past it, where it closes.
- **A ball cut by a plane and shelled open at the cut**
  ([`shell/sphere-open-at-a-cut`](../cases/shell/sphere-open-at-a-cut.md)): the cut below the
  equator, on it and above it, up to where the inside sphere no longer reaches the plane and the
  cavity is sealed.
- **A box slid any way** ([`swept/box-slid-any-way`](../cases/swept/box-slid-any-way.md)): the
  slide in any direction of the sphere, through the directions that lie in a face's plane, where
  pairs of the zonotope's faces merge.
- **A slot punched by a drum pushed aslant**
  ([`swept/drum-pushed-aslant-through-plate`](../cases/swept/drum-pushed-aslant-through-plate.md)):
  the push leaning across the drum's axis and along it, where each end of the slot turns from a
  flat into half an oblique elliptic cylinder, its area an elliptic integral.
- **A pipe along a helix** ([`sweep/pipe-along-a-helix`](../cases/sweep/pipe-along-a-helix.md)):
  any radius, pitch, part of a turn and section short of the pipe meeting itself, up to a steep
  helix whose pipe passes through its axis.
- **A spherical cap thickened outward**
  ([`thicken/spherical-cap-outward`](../cases/thicken/spherical-cap-outward.md)): from a shallow
  cap through the hemisphere, where its rim's cone is flat, to most of the sphere.

Six more change the solid's structure and not only its numbers: a whole number says how many
features there are or which faces or edges an operation takes, so that a kernel whose
constructions are chosen by a case's shape meets shapes that were not published.

- **A plate with a row of holes and posts, grown**
  ([`offset/drilled-plate-with-posts-grown`](../cases/offset/drilled-plate-with-posts-grown.md)):
  from none to three holes and none to three posts, up to a post no higher than the plate is
  grown, where its grown wall vanishes.
- **A block drilled by a row of holes, some of them deleted**
  ([`edit/drilled-block-holes-deleted`](../cases/edit/drilled-block-holes-deleted.md)): one to
  four holes, and any number of them deleted again, down to the plain block.
- **A block with any number of its upright edges rounded**
  ([`fillet/block-upright-edges-rounded`](../cases/fillet/block-upright-edges-rounded.md)): one
  edge to all four, each round up to where it uses up a face: a half cylinder, a stadium, and on a
  square block a cylinder.
- **A box shelled open at any number of its faces**
  ([`shell/box-open-at-its-faces`](../cases/shell/box-open-at-its-faces.md)): open at its top
  alone, then at one more side at a time, down to its floor alone.
- **A box with some of its sides drafted about a level**
  ([`draft/box-some-sides-drafted`](../cases/draft/box-some-sides-drafted.md)): one side to all
  four, leaning either way about a neutral plane at any level.
- **A slot punched by a drum with some of its ends rounded**
  ([`swept/drum-with-rounded-ends-pushed-through-plate`](../cases/swept/drum-with-rounded-ends-pushed-through-plate.md)):
  a plain drum, or one or both of its ends rounded, from a small round to a hemisphere, pushed
  through the plate straight or aslant.

Three more pair a published operation with a body it was not published on, so that a kernel whose
constructions recognise a published recipe meets the same operation on a neighbouring body:

- **A block with every edge rounded, shrunk**
  ([`offset/rounded-block-shrunk`](../cases/offset/rounded-block-shrunk.md)): the round up to half
  the least side and the shrink short of it, on it, where the rounds pinch to sharp edges, and
  past it, where the offset is a sharp block, by Steiner's formula.
- **A block with a blind bore, shrunk**
  ([`offset/blind-bored-block-shrunk`](../cases/offset/blind-bored-block-shrunk.md)): the grown
  case's body shrunk instead, its bore widened by the shrink and its floor lowered by it, rounded
  where wall meets floor; the shrink short of the bore's depth, and past it, where the bore's
  straight wall is gone and the shrunk top cuts its rounded rim, by Pappus's theorems.
- **A tray rounded at its floor and its corners, shelled**
  ([`shell/tray-with-a-rounded-floor`](../cases/shell/tray-with-a-rounded-floor.md)): the four
  upright edges and the four floor edges rounded, the rim left sharp, shelled open at the top
  thinner than the round, where the inside keeps a smaller round, and thicker, where it is sharp.
