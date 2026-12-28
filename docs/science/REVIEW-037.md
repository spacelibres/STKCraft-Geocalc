# REVIEW-037 · Direction angles · 2026-12-29

GeoCalc 0.2.17 based on f256d21. The Git commit records authorship.
All seven acceptance decisions remain OPEN pending independent review.
No sign-off or change to the operation register. This supplements
[REVIEW-035](REVIEW-035.md) and preserves its two known failures.

## L1. Definition and dependencies

For simultaneous nonzero vectors in the same orthonormal frame,
`separation::checked_separation` returns an unsigned angle in radians
in [0, π]. Positive scales may differ. The input vectors do not specify
frames or time scales. No correction, kernel access or conversion occurs.
See JPL NAIF N0067 [VSEP, Particulars](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/vsep_c.html)
and [ILUMIN, Definitions](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ilumin_c.html).
A ray from a surface point toward the Sun requires the outward normal for
solar incidence. Reversing one vector yields the supplementary angle.

| Scope | Direct and indirect use |
| --- | --- |
| SCI-025 | Frame direction checks, including callers resolving dynamic frame axes |
| SCI-027 | Two pointing directions, angular separation and phase, FOV, the type 15 anomaly path |
| SCI-028 | Surface illumination and occultation geometry |
| SCI-029 | Searches using these scalars and visibility predicates |

The portable orbital inverse sine and the separate DSK volume perpendicular
branch keep their own conventions. Time, aberration, limb offsets and
refinement policies remain with their respective callers.

## L2. Scoped real arithmetic

[STKCraft-MathLib4 0.1.3](https://github.com/spacelibres/STKCraft-MathLib4/blob/2a1799435bbc2ef31b17ff4de4a8eb79b6073649/formal/Stkcraft/Scientific.lean)
provides `Stkcraft.cone_half_chord`. It proves the angle formula for two
real unit vectors, with both chord branches and zero dot. The scalar
helper uses the sine half-angle relation on the principal interval.
Lean 4.7.0, mathlib a45ae63747140c1b2cbad9d46f518015c047047a.
Compile the locked formal project and run `#print axioms Stkcraft.cone_half_chord`
after importing Stkcraft.Scientific. The local audit returned propext,
Classical.choice and Quot.sound. Scoped bundle SHA-256
`069369e4cb4c85c19fdb8d1d4dca9fc9ba68f1619e5136f6debbb6501c7a086b`. The proof does not cover the binary64
normalization, rounding control, comparison with apertures or instrument model.

## L3 and L4. Mapping and adverse inputs

| Guard or expression | Rust operation in src/geometry/separation.rs |
| --- | --- |
| Zero, NaN or infinity | Checked operations return None. The legacy angle returns zero for a zero operand, otherwise NaN on nonfinite input. |
| Ordinary finite length | Component divisions retain the order of the existing captured controls. |
| Subnormal maximum or overflowing norm | Divide by the largest absolute component first. The resulting norm is between 1 and sqrt(3) in exact arithmetic. |
| Dot positive or negative | Norm of the unit difference or sum, followed by twice the inverse sine of the half chord. Subtract the latter branch from π. |
| Dot zero | Return π/2. |
| Chord below twice the minimum normal | Return the chord before halving can discard a low bit. |

For a chord c in [0,1], the derivative of 2 asin(c/2) minus 1 is
bounded by c², by rationalizing the difference. Thus the correction is
at most c³/3. For c below 2⁻¹⁰²¹ it is smaller than 2⁻¹⁰⁷⁵. This only
bounds that local shortcut. Relative errors can still grow near alignment,
for example if distinct normalized components round to the same values.
Near π a representable angle may also round to π. No end-to-end bound.

With X = (1,0,0) and m the binary64 value with bits 1, version 0.2.16
gave 1.0471975511965979 rad for (m,m,0) instead of π/4. Its norm rounded
to m before division. For (MAX,MAX,0) it returned π/2 after overflow.
For (1,m,0) the expected rounded angle has bits 1 but halving the
chord gave bits 0. Preserve these failures separately from the N0067 data.

## L5 and L6. Reproduction

- `cargo test --locked --test direction_angles` checks analytic axes,
  both signs, zero rejection, norm limits, low bits and a circular FOV.
- `cargo test --locked --lib exact_cspice_vsep_edge_cases` compares
  204 retained controls by bits. No captured output was replaced.
- Run the full locked feature matrix and pinned strict gate before
  publication. Local checks used x86_64 Windows MSVC with static UCRT and
  rustc 1.99.1. See CI for kernel inventory, executable hashes and exact
  platform reports. No new real mission, cross-platform or WGC claim.
  Next compare off-axis near-parallel vectors to high-precision controls.

## L7. Reporting

Use MCP resources/read with `geocalc://direction-angles`. Require
`geocalc://operations` and `geocalc://science` for dependent operations.
Record the caller's frame, epoch, kernel identities, profile and units.
A failed checked direction must not become a visibility decision.
This resource delivers evidence only. The Rust functions do not add a
numerical MCP endpoint. The library and verification Skills cover replay.
