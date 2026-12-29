---
name: stkcraft-geocalc-verification
description: Verify STKCraft GeoCalc numerical reproducibility with Rust, MCP and pinned N0067 controls. Use for orbital rounding, DSK plate selection, frame derivatives, CK coverage edges and cross-platform bit differences.
---

# GeoCalc precision checks

For geometric state columns, replay REVIEW-043 with both signs of Z
and velocity. A negative Z reverses the radial rate in
`state_columns_with_axial_derivatives`, never the signed cylindrical Z
velocity. Preserve all 58 N0067 compatibility rows in the default API.
Keep undefined polar longitudes separate from coordinate conventions.
Check both polar boundaries. Require interior axial heights to fail in
the derivative profile even when the signed Z velocity is positive.

For text PCK replay, read `geocalc://pck-constants` and REVIEW-041. Compare `pck_constants_probe` against the same decimal profile, file digest and signed body ID. Check `gm_km3_s2` and `radii_km` bitwise. Keep native and standalone records separate. Never turn a measured gap into a tolerance.

For REVIEW-042 use all final GM and RADII fields, including large signed IDs. Compare source and token digests, arrays and conversion words before physical acceptance. Preserve zero rejections and report any missing evidence.

Work in the GeoCalc checkout. Use the Rust library directly for integration.
Keep native and portable runs in separate processes. Record kernel hashes,
load order, input units, version and effective profiles before comparing.

## Inspect a live server

Discover tools with tools/list. Call numerical_profiles with an empty object.
Web mode hides probes. Use a separate local stdio process with
STKCRAFT_WEB_FULL_OUTPUT unset. If probes are still missing, inspect
the server version and build from the
checkout with cargo build --locked --release --features mcp,wgc-glibc-rotation --bins.
Use the stdio lifecycle in docs/MCP.md. Probe calls take direct arguments.
Never pass an executable, reference library or profile switch through MCP.

- For DSK plate ties call dsk_ray_probe. Preserve the segment index and the
  segment-frame ray. Compare found, one-based plate ID, point and normal.
- For dynamic Euler frames call frame_transform_probe. Compare PXFORM and
  the entire SXFORM independently, including derivative entries and signed
  zero. The rotation blocks can differ from the position-only calculation.
- For attitude endpoints call ck_pointing_probe using encoded ticks. Check
  the endpoint and its immediately adjacent binary64 values. Preserve
  tolerance_ticks and angular_velocity. Record clock, rotation and optional
  angular velocity for hits. A miss differs from a file or validation error.

Read binary64 for exact hex comparisons. See docs/MCP.md for runnable
examples. Use tests/mcp_stdio.rs to replay those requests over stdio.

## Recompute independent controls

Run from the repository root with the checked-in lock files.

~~~sh
cargo run --locked --release --target-dir target/reference-checks --manifest-path tools/reference/checks/Cargo.toml
cargo test --locked --release --all-features --lib scalar_rounding_controls
cargo test --locked --release --all-features --test portable_orbits --test spatial_edges
cargo test --locked --release --all-features --test mcp_stdio mcp_spatial_probes
~~~

The first command checks the scalar inputs at 384 and 512 bits. Append
-- followed by the trusted local CSPICE N0067 library path for the spatial
replay. The pinned PCK and Cassini CK must be present. Consult SCI-020
through SCI-023 in docs/science/PLAN.md for input coverage and hashes.
Use docs/NUMERICS.md for the opt-in variables. Never rewrite controls to
make a failure disappear. Report mismatches by input, field and raw bits.
Keep reproducibility, native parity and NASA display equality separate.

## Quaternion scaling

Read `geocalc://quaternion-scale`. Compare `ck_scale`, `ck_rescaled`
and `ck_buffers` with all features. Keep the original 72 native
controls, the checked refusals and explicit rescaled results separate.
Run the `scaling_tests` unit suite for exponents and packet derivatives.
Report SCI-025 as FAIL for unrestricted native inputs even if all
rescaled rotations agree. Never change policy to hide a discrepancy.

## Direction angle checks

Run `cargo test --locked --test direction_angles` and
`cargo test --locked --lib exact_cspice_vsep_edge_cases`.
Keep the synthetic extreme magnitudes separate from the existing
captured controls. Read geocalc://direction-angles for the review.
Compare in radians. Validate frame and epoch before
inferring alignment. REVIEW-037 retains the pre-fix failures. A passing
angle test does not certify a complete visibility search.

## Selected SPK records

Only Rust callers with validated source, ET seconds past J2000 and frame
may use `spk::records` for 2/3 or 9/13. Keep km and km/s for SPK.
For 2/3 use `ChebyshevSelection` with a verified directory and closed
segment coverage. Detached records enforce their own closed ET bounds.
Use `window_start` for the native bracket and tie policy. Record the selected
indices. Compare `cargo test --locked --test spk_records`
with the independent kernel references. SCI-027 remains OPEN, including
floating-point bounds. Never infer kernel priority from detached slices.
A type 13 singleton away from its epoch requires verified coverage via
`sampled_window_in_segment`. Never widen the segment to force a result.

## CK buffer checks

Read `geocalc://ck-history` and run `cargo test --locked --test ck_history`.
Use `CkKernel::with_independent_queries()` for first-call equivalence.
Keep the original ordered controls. A change between the two policies
must be reported separately from a discrepancy inside either policy.
Check all eight CkHistory reports before citing the scoped results.

Read `geocalc://ck-layout`. Run `cargo test --locked --test ck_buffers`
and retain the original CK order and call sequence. Compare time, reference,
rotation, optional rates and error outcomes. Reproduce the separate
MathLib4 source pin and seven integer theorems before citing them.
Never infer CK accuracy or file authenticity from layout checks.

## Scientific claims

Read geocalc://operations and geocalc://science when available. Distinguish
the checked CK probe from native CK behavior. Never retry a rejected scale
as an unchecked result to claim success.

Consult docs/science/operations.csv, docs/science/PLAN.md and the relevant
review before claiming algorithm acceptance. Report missing evidence as
OPEN and counterexamples as FAIL within scope. State the tested domain,
profile, units and limitations. For CK inputs consult docs/science/Q2M.md.
A successful MCP response or matching NASA display cannot certify a model.
