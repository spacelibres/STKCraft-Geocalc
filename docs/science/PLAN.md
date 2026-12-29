# Scientific acceptance plan

Opened 2026-12-21. This is a scope ledger, not a blanket certification.
The reference hierarchy is [NAIF CSPICE](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/),
[WebGeocalc](https://wgc2.jpl.nasa.gov:8443/webgeocalc/documents/api-info.html)
and the separately named time models in [Time](https://github.com/spacelibres/STKCraft-time).
Preserve raw evidence. A missing input, failed request or skipped test cannot pass.

## Execution and exit criteria

| ID | Work and acceptance test | Evidence or open boundary |
|---|---|---|
| SCI-001 | Freeze source, hashes, example counts, runtime and adverse cases before changing locks. | [0.2.4 baseline](baseline.json), [native investigation](../reference/native-cross-platform/README.md). Historical CPU and server bytes are not inferred. |
| SCI-002 | Reject missing, duplicated, reordered or mistyped NASA columns, units and malformed rows before equality. | web/nasa/compare.py covers 13 calculator and 11 finder examples. Time output remains partial. |
| SCI-003 | Exercise damaged tables, dropped fields, missing rows, non-finite values, explicit empty windows and a last displayed digit mutation. | Run python web/tests/test_nasa_compare.py. Identity controls test serialization only. |
| SCI-004 | Match bytes, sizes and per-case order. Exercise segment priority, unload and context isolation. | Baseline contains 38 pinned local files and the finder matrix order. See [pool scope](../reference/KERNEL_POOL_SCOPE.md). Full lifecycle and server inventory remain open. |
| SCI-005 | Qualify both compatible locks with Time 0.2.8. Verify bridge, historical UTC, SCLK and invalid inputs separately. | Require strict gate and native web integration. Do not transfer results between SOFA and NAIF models. |
| SCI-006 | Reproduce NUM-001/002 Moon emission (near point, intercept) and NUM-003/004 tangent altitude (LT+S, CN+S). | Four native Windows display discrepancies are open. Recheck both rotation profiles. No profile substitution, changed expectations or tolerance. |
| SCI-007 | Compare six J2000 components and one-way light time for seven ordered pairs, 68 ET values and nine corrections against spkez. | 4,284 rows, 29,988 exact binary64 comparisons. Derived fields, other frames and untested inputs are separate. |
| SCI-008 | Check PXFORM and SXFORM matrices, rates, inverse behavior, dynamic frame failures and CK coverage boundaries. | [Frame scope](../reference/DYNAMIC_FRAME_SCOPE.md). Additional representation and error products remain open. |
| SCI-009 | Require a captured request, full response contract, negative controls and live comparison for each family. | [24 captured examples](../reference/wgc-live-24/README.md), 143 displayed cells. No inferred coverage. |
| SCI-010 | Verify all features in Debug and Release, run the independent sweep, retain reports and verify released binary hashes. | Windows is the pinned exact profile. Other platforms require separate qualification. An implementation release does not close scientific gaps. |

## Order of remaining work

1. Complete SCI-004 and SCI-005 before changing numerical algorithms. Record
   the first divergent intermediate for each open SCI-006 case. A repair must
   first fail an independent regression and pass both unchanged native and
   display checks within its declared runtime scope.
2. Extend state and frame coverage, then angle, orbital, solar longitude,
   pointing and surface cases. Use the [24-family ledger](../WGC_FEATURE_VERIFICATION.md)
   and [per-family gaps](../STRICT_REMAINING_GAPS.md). Test every declared
   combination of correction, frame, kernel, target shape and output mode,
   including singularities, invalid inputs, errors and misses.
3. Verify distance, range rate, position, separation, phase, subpoint,
   illumination, intercept, occultation and both FOV searches. Require ordered
   endpoints, counts, exact duration, confinement, extrema, singleton and empty
   windows, postprocessing and original error symbols. Solver convergence
   parameters are inputs and never comparison tolerances.
4. Replay all 24 families before broadening any mapping. Retain each new
   raw capture separately. Investigate all platform differences before
   promotion. Never refresh an expected value from local output.
5. Audit Python, WASM, MCP, web and supported platforms against each declared
   contract before certification. Record every mismatch with input, source
   and kernel hashes, runtime, field, original value and actual value. Keep
   unknowns open. Requalify after any source, compiler or kernel change.

## SCI-016 through SCI-019 — deterministic math and degeneracy

- SCI-016 checks 1,045 half chords, including the N0067 Moon input and its
  adjacent doubles. tools/capture_half_chords.py checks inverse rounding
  by evaluating sine at adjacent binary64 midpoints using 110-digit
  decimal arithmetic. The host inverse sine only seeds the bracket.
  For x below 2^-27 the reference returns x directly.
- SCI-017 uses tools/capture_orbit_edges.py with N0067 OSCLTX. Cross two
  radii, three radial velocities, seven transverse velocities, three
  normal velocities and three GM values. Windows compares all 12 fields
  of 60 successful cases, 66 degenerate cases and 252 mass errors.
- SCI-018 compares 1,287 [finder requests](finder-products-n0067.json).
  These include 252 point/sphere separation cases, 36 occultations,
  378 identity collisions, 189 illumination searches and 432 distance
  window products. The last group crosses nine corrections, complement,
  three adjustments, two filter settings and four duration units.
  Check 2,203 intervals, 19 empty responses and 462 exact errors. Some
  cases recur in the first matrix. Do not sum the suites as unique inputs.
- SCI-019 retains the native display replay and adds a separate portable
  regression check on all three CI platforms. [Raw controls](portable-24.json)
  come from the Ubuntu artifact of [0.2.9 CI](https://github.com/spacelibres/STKCraft-Geocalc/actions/runs/50798512414).
  Each entry records the row, field and either a binary64 hex value or
  literal text. The 138 numbers and five strings test reproducibility.
  Only the separate N0067 and NASA captures provide independent references.
  The Moon periapsis control is also checked directly against Linux N0067.
  Native Windows retains its recorded result.

Run cargo test --locked --all-features --test orbit_edges and
cargo test --locked --all-features --lib inverse_sine_midpoint_checks.
After the strict gate run the additional checks below. Other shapes,
DSK histories, dynamic frame combinations and general transcendental
function agreement remain open.

## SCI-011 through SCI-015 — boundary and platform acceptance

Use the [1,128-request reference](boundary-n0067.json) with DE442 and the
native profile recorded in baseline.json. The fixture was generated using
tools/capture_boundary_matrix.py before the 0.2.8 repair. Regenerate to
a separate file for investigation. Never overwrite the frozen oracle.

| ID | Parameter space | Acceptance |
|---|---|---|
| SCI-011 | Moon relative to Earth, both SPK endpoints and adjacent binary64 epochs, nine corrections | 54 states including 42 insufficient-data errors. Compare six components, light time, both norms and target epoch. |
| SCI-012 | Moon, Sun, Earth and all four identity collisions at ET zero, nine corrections | 45 phase cases. Test PHASEQ correction precedence and GFPA identity precedence separately. |
| SCI-013 | Distance, range rate and phase × nine corrections × seven relations × three confinement/step pairs | 567 cases including all four transmission corrections. The 30-day, split and singleton windows have fixed steps of 3600, 7200 and 1 seconds respectively. |
| SCI-014 | Four GFPA identity collisions × nine corrections, plus distance at the initial epoch and both adjacent thresholds × three comparisons × nine corrections | 36 error cases and 81 threshold cases. Across all 684 searches compare 120 errors and 449 ordered intervals including 289 zero-width events. Require 184 empty responses. |
| SCI-015 | Windows x86-64, Linux x86-64 and Intel macOS | Compare exact binary64 including signed zero and exact error symbols. Windows also regenerates the fixture using SpiceyPy and CSPICE. Archive boundaries.json alongside the WGC display report. |

The N0067 search convergence parameter is 1e-6 seconds. Comparison uses
no tolerance. In the first pass before repair, 202 requests disagreed, including 24 invalid
GFPA inputs accepted as 16 empty windows and eight extrema. Remaining
differences involved error symbols. Successful outputs were unchanged.

A second pass adds 354 requests. Five more scalar families (coordinate,
separation, subpoint, illumination and intercept) use nine corrections and
seven relations each. Occultation, target FOV and a distance range with
complement, expansion, filtering and hours each use nine corrections.
Ray FOV uses NONE, S and XS. The illumination search originally returned
custom text for 28 unsupported transmission requests. Together the two
passes contain 1,029 finder requests, 148 errors, 220 empty results and
821 intervals including 481 zero-width events. Use the ordered kernel
contexts in tools/capture_boundary_matrix.py and the archived GF cases.
The 783-request first pass used DE442 alone.

Next expand shape and frame choices, step sensitivity and postprocessing. Add independent
oracles for each calculator representation and singularity. Verify each
supported discrete product and document impossible combinations. Continuous
inputs require bounded domains, adjacent floats and deterministic sampling.
The 24 web display examples remain separate. The known cross-platform
periapsis difference is outside this matrix and remains open.

## 0.2.6 acceptance boundaries

- SCI-005 checks all 252 Cassini correlation starts and adjacent valid
  binary64 ticks (755 calls), 254 ET conversions including clock strings,
  and 30 UTC samples across five leap seconds including the next midnight.
- SCI-006 retains the four cosine cases and the separate OSCELT inverse
  sine trace. See the [native evidence](../reference/native-cross-platform/README.md).
- SCI-008 compares 70 PXFORM matrices including signed zeros at seven
  epochs in both J2000 directions for ECLIPJ2000, IAU_EARTH, IAU_MARS,
  IAU_MOON and MOON_ME. The 180 two-epoch tests use numeric equality.
- SCI-009 and SCI-010 require the display replay on Windows, Linux and
  Intel macOS. Only Windows runs the pinned native reference comparisons.

## Reproduction on Windows x86-64

Use Python 3.11 and the repository static CRT settings. From the repository root:

~~~sh
python -m pip install --only-binary=:all: -r tools/requirements-reference.txt
python tools/bootstrap_reference.py
python web/tests/test_nasa_compare.py
python tools/verify_strict.py
python tools/verify_state_sweep.py
python tools/verify_boundary_matrix.py --native --bin-dir target/strict-verification/cargo/release
python tools/verify_finder_products.py --native --bin-dir target/strict-verification/cargo/release
python tools/verify_wgc_examples.py --portable --bin-dir target/strict-verification/cargo/release
cargo build --release --locked --manifest-path web/native/Cargo.toml
python tools/verify_science.py --bin-dir target/strict-verification/cargo/release
python tools/verify_wgc_examples.py --bin-dir target/strict-verification/cargo/release
python tools/compare_orientation_math.py
python tools/check_cos_override_evidence.py
~~~

Inspect target/strict-verification/report.json and state-sweep.json together.
The sweep requires the SHA256 of the exact tested executable. It compares
big-endian binary64 bytes, including signed zero. Use the retained replay
commands in the feature ledger for decimal results. Read each discrepancy,
even when its magnitude is small. Keep complete_webgeocalc_parity false.

## SCI-020 through SCI-023 - orbital scalars and spatial boundaries

- SCI-020 independently recomputes tests/golden/orbit_math.txt using
  Rust arbitrary-precision arithmetic at both 384 and 512 bits.
  Compare binary64 bits for 579 atan2, 81 power, 15 log and 30 sinh cases.
  Preserve signed zeros. The 163 rows in portable_orbits.txt are a separate
  GeoCalc reproducibility control from Windows, also replayed on Linux.
  Compare all 12 fields to this control and independently count differences
  from orbit_precision.csv. The portable path differs from Windows N0067
  in six inclinations, twelve arguments of periapsis and eight mean anomalies.
  Those 26 fields remain open for native parity.
- SCI-021 checks 672 DSKX02 queries. Two small synthetic type 2 DSK files
  use optimized and unoptimized storage with two segments each. Aim at
  six vertices and twelve edge midpoints from three axes and displace
  one direction component by one representable step on each side.
  Include 24 exterior misses. Compare presence, plate ID, intercept and
  DSKN02 normal. Real mission terrain and other mesh topologies remain open.
- SCI-022 checks 36 class 5 Euler frames in both directions at ET 123.456
  and 345.678 and each adjacent double. Compare all entries of 432 PXFORM
  and 432 SXFORM matrices. Other dynamic families remain outside this set.
- SCI-023 checks 588 CKGP and CKGPAV queries across types 1 through 6,
  including 120 Cassini -82000 queries from 12289_12294ra.bc. Select up to
  six leading and four trailing CKCOV interval endpoints per instrument.
  Check the endpoint and adjacent encoded ticks with zero and one endpoint
  ULP of requested clock tolerance. Compare presence, returned tick, matrix
  and requested angular velocity exactly. Clock tolerance is a query input.
  There are 410 hits and 178 misses.

From the repository root with the pinned kernels available, run

~~~sh
cargo run --locked --release --manifest-path tools/reference/checks/Cargo.toml
cargo run --locked --release --manifest-path tools/reference/checks/Cargo.toml -- /path/to/libcspice.so
~~~

The first command runs the scalar checks only. Supply the trusted local
N0067 library path for the full replay (cspice.dll on Windows). The tool
verifies the library hash against docs/reference/native-cross-platform/metadata.json
before loading it. The original inputs and Windows results are preserved
in tests/golden/spatial_edges.csv. The Linux delta in spatial_linux_delta.csv
stores zero-based indices and complete replacement outputs for 216 frame
and four CK type 3 queries. No DSK query differs. The tool recomputes
the responses without rewriting the evidence. Run the library checks with
cargo test --locked --release --all-features --test portable_orbits --test spatial_edges
and cargo test --locked --release --all-features --lib scalar_rounding_controls.

## Scientific verification program

For SCI-023 endpoint replay and SCI-025 frame review, separate the ordered
native history from the first-call control. [REVIEW-040](REVIEW-040.md)
specifies the CK6 gap and overlapping type 1 witnesses, independent Rust
queries and the scoped proof. Retain the existing operation status.

Adopted 2026-12-22. The [project rules](../../AGENTS.md) apply to new
algorithms and the existing backlog. Keep SCI-001 through SCI-023 as
historical evidence. The [register](operations.csv) covers the 13 geometry
and 11 finder entry points. Each row names a mathematical task, a candidate
NAIF comparator, a work package and its current review status. Comparators
may cover only a subproblem. Decompose every operation into algorithms,
including shared kernels, corrections and branch-specific solvers, before
review. Count a shared proof once and trace every caller to its assumptions.

### Execution order and exit criteria

| ID | Work | Evidence required to exit |
| --- | --- | --- |
| SCI-024 | Inventory and evidence policy | Match every family from MCP discovery exactly once. Assign a work package and comparator. Keep unreviewed algorithms open. |
| SCI-025 | CK attitude and frame transformations | Reproduce the [nine Q2M counterexamples](Q2M.md). Establish public reachability for CK types 1–6. Prove scale and sign invariance on the declared domain. Test zero input, normalization, tick boundaries, freeze epochs and separate PXFORM/SXFORM outputs. |
| SCI-026 | Orbital elements and shared scalar math | Resolve or delimit all 26 SCI-020 differences by input and field. Prove conic branch conditions, angle reduction and truncation bounds. Test atan2 quadrants, powers, hyperbolic functions and adjacent representable values around eccentricity one. |
| SCI-027 | States, angular geometry and pointing | Trace kernel interpolation, ET conversion, aberration direction, vector normalization and frame epochs. Prove applicable vector identities and iteration conditions. Compare position and state separately, including zero ranges, antipodes and coverage boundaries. |
| SCI-028 | Ellipsoid, DSK and lighting | Establish nearest forward intersection, plate ties, normals and angle domains. Test grazing rays, misses, vertices, irregular mission terrain, shape selection and kernel priority. |
| SCI-029 | Event searches | Prove closed-window operations and root bracketing under explicit continuity and sampling hypotheses. Compare every endpoint and error for scalar and Boolean families, including singleton events, discontinuities, missed short events and empty windows. |
| SCI-030 | Independent review and AI delivery | Repeat L1–L7 per algorithm. Verify every supported profile and platform. Exercise MCP success, missing evidence and failure cases. Check the Skills report the same scope. Publish the review record and residual gaps. |

Follow this order for the backlog. Apply L1–L7 immediately to new work.
The implementer owns the evidence record. A separate reviewer checks the
source mapping, proof assumptions, rerun logs and status before promotion.
At each review record the date, revision, completed checks, failing cases,
remaining work and reviewer. Repeat SCI-030 for each package before closing it.

### Decision procedure

Start each level OPEN. Record PASS only with replayable evidence for the
defined domain. Any FAIL takes precedence over OPEN. A complete operation
requires all seven passes for every dependency and branch in scope.
Unrestricted algorithm failures remain visible when a narrower domain
passes. Review the boundary and enforce any restriction at the public API.
Never silently shrink the input domain or replace native reference values.
Only a new reviewed record can supersede a failure.

Run `cargo test --locked --all-features --test science_register` from the
checkout. This checks discovery coverage and register integrity only.
Use [the review template](REVIEW.md) for the scientific decision. The
current register records backlog status. No operation is certified.

### 2026-12-22 review

[SCI-025 through SCI-030 results](REVIEW-035.md) record the public CK
reproduction, field ledger, direction and Phobos checks, window enumeration
and AI evidence resources. Two scoped failures and 22 open entries remain.
No independent sign-off has occurred.

### 2026-12-27 record evaluation

[SCI-027 record evaluation](REVIEW-036.md) documents the shared record
boundary, controls and unresolved proof and numerical obligations.

### 2026-12-29 direction angles

[The direction review](REVIEW-037.md) tracks the common three-dimensional
half-chord calculation and finite range regressions under SCI-025,
SCI-027, SCI-028 and SCI-029. Keep unresolved cases and all operation
decisions in force.

### 2026-12-29 CK snapshots

[REVIEW-038](REVIEW-038.md) tracks DAF and CK input checks, exact
comparison of both entry points and independent integer bounds. The
SCI-025 failure and all other operation decisions remain in force.

### 2026-12-29 Text planetary constants

[REVIEW-041](REVIEW-041.md) distinguishes the native pool and standalone
decimal profiles. Check active assignments, exact body keys, error
precedence, digest validation and integer distance controls before any
host migration. All 24 operation decisions remain unchanged.

### 2026-12-29 Standalone PCK token and word pairs

[REVIEW-042](REVIEW-042.md) adds final-assignment inventory, exact
decimal provenance and the full pinned two-file control. Check every
component against the scoped decimal proof before migrating the host.
Keep all operation decisions unchanged.

### 2026-12-30 Signed polar rates

[REVIEW-043](REVIEW-043.md) records the negative-axis sign discrepancy,
the opt-in derivative profile, independent controls and the limits of the Lean
claim. Replay its interior prolate counterexample and both polar boundaries
before using axial height derivatives. SCI-027 and all dependent operation
decisions remain unchanged.
