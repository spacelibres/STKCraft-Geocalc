# SCI-027 · Signed polar rates · REVIEW-043

GeoCalc 0.2.24–0.2.25 · 2026-12-30 · baseline 75281c37ccbb4ba7d0768c25f8be2b7d664b4539.
Scope is the axial output of state_vector in [the register](operations.csv)
and clients of state_columns and state_columns_with_pck. No search, input
kernel, light-time or attitude model change. Implementation is in this
commit. Independent human review remains OPEN. No certification change.

## L1 · Provenance

NAIF N0067 [XFMSTA, Exceptions 3](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/xfmsta_c.html)
distinguishes axial velocity from transverse motion at an axial position.
[DLATDR, Detailed Output](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dlatdr_c.html)
specifies the regular Jacobian. The pole is a separate one-dimensional
calculation. In one Cartesian basis with x=y=vx=vy=0, z nonzero, the
range is |z| and the exterior polar height is |z| minus the fixed polar
radius. Their derivative is sign(z) times vz. Units are km and km/s in
the supplied time convention. Exclude the origin. Axial ellipsoidal
height requires a surface or exterior state. Axial longitude is a convention.

## L2 · Scoped theorem evidence

[Relative.lean](https://github.com/spacelibres/STKCraft-MathLib4/blob/e80045bb2a6e006dc37e64057717f832daa65de6/formal/GeoCalc/Relative.lean)
uses Lean 4.7.0 and mathlib a45ae63747140c1b2cbad9d46f518015c047047a.
In the pinned project, use lake env lean -DwarningAsError=true
GeoCalc/Relative.lean from formal. The local replay used the matching
prebuilt package path and lean -j2 -DwarningAsError=true. In namespace
Stkcraft.GeoCalc, relative_radius differentiates a positive norm given
component derivatives. relative_axis_positive and relative_axis_negative
reduce the projection for z > 0 and z < 0. Each reports precisely propext,
Classical.choice and Quot.sound. Polar altitude follows from a constant
offset in the stated exterior domain. The ellipsoid solver, coordinate
chart choice and compiled implementation remain OPEN.

## L3 · Correspondence

In src/geometry/state_rep.rs, the opt-in state_columns_with_axial_derivatives
rejects nonfinite inputs, delegates to state_columns, and rejects
nonfinite results. The existing build rejects zero length and
exact_coordinates_and_rates preserves rectangular components. The axial
guard requires zero horizontal components of both vectors and excludes
azimuth/elevation. Cylindrical output retains signed Z speed in column 2.
For RA/Dec, latitudinal, spherical and both ellipsoid forms, only the
opt-in profile negates vz in the third rate column for negative axial z.
This is the derivative for range or an altitude expressed as |z| minus a
constant. Since 0.2.25, both axial ellipsoid forms require |z| ≥ c, where
c is the supplied polar radius, and nonnegative computed signed height.
The latter check covers the solver's reconstruction of c from flattening.
This conservative domain applies on both half-axes, even when a particular
interior point could be assigned a unique normal. Only height uses this guard.
Non-axial Jacobians and ordering are unchanged. Independent review OPEN.

## L4 · Conditioning

For finite vz, negating a binary64 value reverses its sign without
rounding, overflow or underflow. This includes signed zeros and the
least subnormal. No subtraction of nearby heights is needed. Near-axis
Jacobian conditioning, nonfinite inputs and cross-platform behavior
outside this branch remain OPEN.

## L5 · Counterexample and comparison

Use ET 0, correction NONE, zero light-time argument, body 399 and no
kernels for synthetic states. At z = −8 km and vz = +2 km/s the old
RA/Dec rate was +2 (4000000000000000) instead of −2 (c000000000000000).
The sign bit also differed for vz = −2. This falsifies a geometric
interpretation of that compatibility cell. Use the distance difference at ±1 s on a
straight line with |z| = 8 and |vz| ≤ 2. No sign crossing occurs and
all operands are dyadic. For synthetic ellipsoid [4,4,2] km the height
at the epoch is 6 km. An independent Rust client reproduced both
mismatches. The opt-in profile gives the derivative in both cases.

Changing the existing branch directly broke five archived cells in
tests/golden/state_columns_exact.csv (SHA-256
6285371a31b90523315a5643370c42131b6c85ee22d7d81ba6099363d758f67a).
Zero-based rows 52, 53, 55, 56, 57 at column 5 all expected −2 and got
+2 km/s. Inputs were ET 12.3, light-time field 4.5 s, correction NONE,
399, position (0,0,−1000) km and velocity (0,0,−2) km/s. The single
PCK pck00011.tpc has SHA-256
3dff7b1dbeceaa01f25467767d3fa25816051c85d162d1edf04acb310ee28bb1.
The reference states are inside the ellipsoid. The final compatibility
path passed all 58 rows bit for bit. No raw captures or expectations
were edited. Live WGC comparison remains OPEN.

The [review counterexample](https://github.com/spacelibres/STKCraft-Geocalc/pull/11#discussion_r5090821271)
uses [2,2,4] km, z = −1 km and vz = 1 km/s. Parametrize the surface
by its Z coordinate u in [−4,4]. The squared distance to the axial
point is 4 − u²/4 + (u − z)². Near z = −1 the minimizer u = 4z/3
lies inside that interval. The closest points form a ring, and signed
height is −√(4 − z²/3). Its derivative at this state is −1/√33 km/s.
Commit 0275f47 returned −1 km/s at height −1.9148542155126762 km.
This invalidates the interior height branch of the 0.2.24 profile.
The new guard excludes the case. No interior derivative is implemented.

## L6 · Engineering

Run `cargo test --locked --all-features --test axial_rates` on
x86_64-pc-windows-msvc with the repository static CRT configuration.
For 0.2.24, Rust 1.99.1, Cargo.lock SHA-256
94dfb5cd09535c3ea2a4dec0ffcaa4132370033aca020afdb2e0a0a47169a2bd.
Three tests cover seven representations, zero range, transverse states,
signed zero, subnormal velocities, nonfinite and unrepresentable output.
The RA/Dec assertion failed before the change. Recheck other platforms
and reference controls before acceptance. OPEN.

The 0.2.24 Windows all-feature run with test opt-level 2 and debug 0
passed all 417 tests, including all 124 integration targets. The local
axial test executable SHA-256 was
0afe478fda68283940d5cd91fce1967e5b21088deae3bf681779dc1eef796ea7.
The standard debug profile also passed the three axial tests, the
58-row compatibility comparison and all 17 MCP stdio tests. The MCP
test first caught stale web version metadata. Rust 1.75 checking,
Clippy and rustdoc passed. No claim about other platform binaries.

In 0.2.25 the fourth axial test failed before the guard and passed
afterwards. It covers interior, surface and exterior points at both
poles for prolate, oblate and spherical shapes, two height
representations, a spherical range control and the legacy rate.
The Windows Cargo.lock SHA-256 is
992275cbb2381cbeeb5e91185d5de8614efabe4e7188bb83f2cecf7ee318ef2e.
The optimized axial test binary SHA-256 is
4556afbbfbd4416c5933ec6ce757a1d5b7bb6b345ce233326c4d979beb939493.
The standard debug profile passed four axial tests, 17 MCP tests and
the archived 58-row comparison. A separate Rust caller checked 960
synthetic states and representations with ET 0, NONE, zero light time
and body code 499 for the direction convention. Vary each of a and c
over {0.5, 2, 4, 16} km with b = a, both Z signs, vz in {−1, 0, 1}
km/s, both height forms, and |z| in {c/2, nextDown(c), c, nextUp(c), 2c}.
For every case the legacy third rate kept the bits of vz. The derivative
call rejected the two interior radii and preserved the coordinate bits
and expected rate sign for the remaining three, including signed zero.

## L7 · AI reporting

Read the [verification Skill](../../.agents/skills/stkcraft-geocalc-verification/SKILL.md).
The state_vector MCP response carries Cartesian components. Do not
infer a signed radial rate from its unsigned speed. The coordinate
output uses the existing state_rep convention and retains its units.
The Rust-only profile grants no new tools or certification. Continue reporting
the reference gap and the unrelated SCI-025 failure.
