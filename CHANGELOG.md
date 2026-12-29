# Changelog

All notable changes are recorded in English using [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and [Semantic Versioning](https://semver.org/).
Versions 0.1.2 through 0.1.5 below describe verified local checkpoints before Git initialization; they were not separately published releases.

## [0.2.25] - 2026-12-30

### Fixed

- Restrict axial planetodetic and planetographic altitude derivatives
  to the surface and exterior in state_columns_with_axial_derivatives.
  An interior point on a prolate ellipsoid can have a whole ring of
  nearest points. The opt-in call now returns GeoError::BadSearch for
  interior axial heights on both Z half-axes. The N0067 compatibility
  columns, vector range and signed Z rates are unchanged.
  See [REVIEW-043](docs/science/REVIEW-043.md). SCI-025 remains FAIL.

## [0.2.24] - 2026-12-30

### Added

- Opt into state_columns_with_axial_derivatives for the sign of the
  range or polar altitude rate on negative Z. Rectangular and
  cylindrical Z velocity keep their signed coordinate convention.
  The existing state column APIs preserve the pinned N0067 values.
  See [REVIEW-043](docs/science/REVIEW-043.md) for the five differences
  and the scoped mathematical proof. No new scientific certification.
  SCI-025 remains FAIL.

## [0.2.23] - 2026-12-29

### Added

- Borrow final numeric arrays, GM and radii records from a single
  standalone parse. A complete inventory validates canonical signed
  identifiers, numeric types and arity before exposing any records.
- Return ordered SHA-256 digests of selected decimal tokens through
  the local MCP probe. It never returns their spellings or runs Lean.

### Changed

- Reuse the original standalone conversion for checked values and
  evidence. Preserve native pool behavior and physical rejection of
  nonpositive values. The expanded two-file controls cover 399 words,
  including eight rejected zero GM values. The 36 positive native GM
  differences remain explicit. No new scientific certification.

## [0.2.22] - 2026-12-29

### Fixed

- Reject missing or incomplete data in `Pck::from_text` and text file
  loads. Inputs that no longer succeed include
  missing or empty data sections (issue #1). Use `Pck::default` for an
  intentionally empty pool. Native numeric conversion and incremental
  updates keep their compatibility behavior.

### Added

- `TextPck::parse_standalone`, `checked_gm` and `checked_radii` expose
  the project replay subset with direct decimal conversion. Preserve
  native `Pck` results separately. Do not mix these profiles in replay.
- The optional local `pck_constants_probe` requires a file digest and
  returns units, source, profile and exact bits. Web calls are disabled.
  See REVIEW-041 for the limited formal results, observed conversion
  differences and open correspondence work. SCI-025 remains FAIL.

## [0.2.21] - 2026-12-29

### Fixed

- Include versioned release notes using one Cargo manifest pattern.
  The previous package list omitted the 0.2.20 record. Compiling the
  extracted crate now requires the note for its own package version.
- Keep the 0.2.20 CK reader policies and scientific limits unchanged.
  This packaging correction changes no numerical method or interface.

## [0.2.20] - 2026-12-29

### Added

- Rust callers can select `CkKernel::with_independent_queries()` to start
  every CKGP, CKGPAV and segment-frame query with empty search history.
  No kernel re-open, byte clone or packet interpolation change is required.
  Earlier native clones retain their own shared history.
- The local CK MCP probe reports `query_history` as `independent`.
  See `geocalc://ck-history` and the three updated Skills.

### Changed

- Native mode still preserves ordered selection and CK6 rate reuse.
  A separate Rust client compared 60,198 requests against fresh and
  ordered 0.2.18 readers. Both policies matched their respective controls.
  They differed from each other on 275 rows. Original records are unchanged.
- [REVIEW-040](docs/science/REVIEW-040.md) links eight scoped results in
  MathLib4 0.1.10 and records the two reproductions. SCI-025 remains FAIL.
  No unrestricted numerical acceptance or registry availability is implied.

## [0.2.19] - 2026-12-29

### Added

- Rust callers can explicitly select `CkKernel::with_rescaled_quaternions`
  for finite nonzero quaternion records. CK5 and CK6 share a power-of-two
  divisor across each window and its quaternion derivatives. Reject lossy
  changes of scale. Keep explicitly stored angular rates in rad/s.
- The local MCP `ck_pointing_probe` accepts `quaternion_policy`. Omission
  retains checked mode. See `geocalc://quaternion-scale` and the three Skills.
- Check the web engine label against the live Rust MCP version during
  the spatial probe replay.

### Changed

- Share one scalar-first rotation expansion and norm between CK and fixed
  frames. Preserve native comparison arithmetic and the original controls.
  A checked inertial basis change now rejects a nonfinite output rate.
- The scaled path recovered all 72 synthetic signed-family rotations.
  The 60,198 normal replay queries agreed with the native reader. Seven
  Lean identities concern exact reals. [REVIEW-039](docs/science/REVIEW-039.md)
  records the evidence and limits. SCI-025 remains FAIL for unrestricted
  native inputs. No scientific certification or default mode change.

## [0.2.18] - 2026-12-29

### Added

- Rust callers can transfer an owned CK image to `CkKernel::from_bytes`
  or an ordered group to `CkKernel::from_buffers`. Verify the exact bytes
  before transfer. Later images have priority. These entry points do not
  reopen paths, compute digests or infer a spacecraft clock.
- MCP resource `geocalc://ck-layout` and the three skills describe the
  structural checks, evidence and limitations. No kernel upload tool.

### Fixed

- Reject out-of-range DAF summary links and inconsistent chains before
  computing offsets. Check CK byte order, descriptor flags, record counts,
  directory sizes, generic metadata and selected mini-segment bounds.
  Two malformed controls previously caused integer overflow in debug builds.
- Valid native CK calls keep their existing profiles. Recheck rejected
  files against the recorded source. Never replace missing rates with zero.
  [REVIEW-038](docs/science/REVIEW-038.md) covers integer bounds and
  differential replay. Existing scientific failures remain open for repair.
  No new scientific acceptance or production qualification.

## [0.2.17] - 2026-12-29

### Added

- Rust callers can use `separation::unit_direction` and
  `separation::checked_separation` for finite nonzero directions in a
  common Cartesian frame. A missing direction returns `None`. Angles
  are in radians. No epoch, aberration or frame conversion is inferred.

### Fixed

- Preserve the direction of very small vectors and vectors whose norm
  overflows. Preserve odd subnormal chord lengths near alignment.
  Field of view, pointing separation, surface lighting, angular searches,
  frame checks and occultations share the same angle calculation.
  `fov::separation` retains the zero-vector convention. Nonfinite inputs
  without a zero operand now return NaN. Use the checked interface for
  mission decisions. Recompute affected angle and visibility products.
- Allow the orbit input regression to create its diagnostic directory on a
  clean checkout. All captured reference values are unchanged.
- The orbital portable profile and DSK facet algorithm keep their distinct
  conventions. No new MCP operation, production qualification or scientific
  certification. See [the review](docs/science/REVIEW-037.md).

## [0.2.16] - 2026-12-27

### Added

- `spk::records` evaluates a caller-selected Chebyshev record (types 2
  and 3) or sampled state window (9 and 13). Rust callers can retain an
  already verified file handle, frame, coverage and selection policy.
  Use `sampled_window_in_segment` to evaluate a single type 13 node
  away from its epoch inside an explicitly supplied segment interval.
  `ChebyshevSelection` shares type 2 and 3 directory selection and
  preserves the query at rounded record edges inside the descriptor.
  `window_start` shares type 9 and 13 node selection with the kernel.
- Exercise analytic polynomials, nonfinite inputs, record limits and
  bitwise endpoints including an overlapping segment. SCI-027 stays
  OPEN. See [the review](docs/science/REVIEW-036.md) for scope.

### Changed

- Route the same SPK kernel types through these evaluators. Reject
  malformed directories, nonfinite results and detached extrapolation.
  Check the resource limits before adopting unusually large records.
  The public file reader retains a 33-node interpolation ceiling.
- Resolve the Rust and web bridge locks to stkcraft-time 0.2.10.
  Both locks also move from the withdrawn serde 1.0.229 to 1.0.230.
  No new MCP operation or scientific certification.

## [0.2.15] - 2026-12-22

### Fixed

- Align CK type 3 interpolation with N0067 when the relative rotation
  contains nonfinite entries. Return SPICE(NOTAROTATION) before conversion.
- Reject unsafe quaternion scales in the MCP pointing probe. This also
  rejects some extreme records that native normalization can recover.

### Added

- Offer CkKernel::with_checked_quaternions for Rust callers. Native mode
  retains known extreme-scale failures. Exercise all six CK types.
- Publish scoped evidence via geocalc://science and geocalc://operations.
  Record 26 unresolved portable orbit differences, 198 Phobos comparisons,
  direction boundaries and 21,952 closed-window triples. No operation is
  certified. External proof review and wider coverage remain open.

## [0.2.14] - 2026-12-22

### Added

- Require seven levels of scientific evidence for algorithm acceptance.
  Track every geometry and event-search family against live MCP discovery
  and reject missing, duplicate or unsupported certification entries.
- Record the Q2M pilot. Nine adversarial inputs failed mathematical checks
  despite matching CSPICE. Public CK reachability and the 26 portable
  orbital field differences remain open. No numerical behavior changed.

## [0.2.13] - 2026-12-22

### Fixed

- Keep the four local Rust diagnostic tools out of WebGeocalc discovery
  and reject direct probe calls in web mode. The web workspace retains
  its 13 geometry tools and 11 event finders. Local stdio clients retain
  all 29 tools, including the CSV bridge.

## [0.2.12] - 2026-12-22

### Added

- Expose four read-only Rust MCP tools for numerical profiles, DSK rays,
  frame transforms and encoded CK pointing. Return exact floating-point
  bits alongside spatial values. Add the stkcraft-geocalc-verification
  Agent Skill and stdio regression tests against N0067 controls.

### Changed

- Verify all 705 orbital scalar controls at 384 and 512 bits with an
  independent Rust package. The same tool can replay all 2,124 spatial
  queries against a hash-checked Windows or Linux CSPICE N0067 library.
  Keep verification dependencies outside the published library.

### Removed

- Remove the three Python capture scripts introduced in the previous
  checkpoint and restore the existing verification scripts. Keep the
  original reference data unchanged. Cargo consumers need only Rust.

## [0.2.11] - 2026-12-21

### Added

- Select compensated OSCLTX atan2, orbital powers, logarithm and hyperbolic
  sine with STKCRAFT_ORBIT_MATH=portable. Native math remains the default.
  Add 705 high-precision scalar checks and a 163-state reproducibility test.
  The portable results differ from Windows N0067 in 26 of 1,956 fields.
- Add opt-in Euler, text PCK and CK rotation profiles. Check 2,124 DSK,
  dynamic frame and attitude queries against Windows and Linux CSPICE
  N0067 controls, including Cassini pointing coverage boundaries.
  Full WebGeocalc parity remains open.

## [0.2.10] - 2026-12-21

### Fixed

- Reject coincident targets and observers before distance and range-rate
  searches. All seven scalar relations now return SPICE(BODIESNOTDISTINCT)
  instead of an empty window, an interval or a spurious extremum.
- Return SPICE(NONPOSITIVEMASS) and SPICE(DEGENERATECASE) for finite
  nonpositive GM and degenerate orbital states in CSPICE validation order.

### Added

- Select portable half-chord inverse sine for OSCLTX vector angles with
  STKCRAFT_ORBIT_ASIN=portable. Native math remains the default. Check
  the selected profile with wgc_geometry --orbit-asin-profile.
- Add 1,045 inverse sine rounding checks, 378 orbital state cases and
  1,287 finder requests. Compare raw portable fields for the 24 web
  examples against a separate Linux regression control. Full option and
  cross-platform parity remain unverified.

## [0.2.9] - 2026-12-21

### Fixed

- Pin the exact LF-terminated Git blob for the 1,128-request matrix and
  emit the same bytes on Windows. The initial 0.2.8 check hashed a local
  CRLF terminator. Linux and macOS rejected that digest before comparison.
  The reference blob and every expected result are unchanged.
- Include the phase and illumination validation fixes and the state
  coverage error mapping from the untagged 0.2.8 checkpoint.

## [0.2.8] - 2026-12-21

### Fixed

- Reject transmission corrections in phase searches before computing
  extrema or accepting empty results. Return the N0067 error symbols in
  PHASEQ and GFPA order when bodies coincide and corrections are invalid.
- Return SPICE(NOTSUPPORTED) for transmission in illumination searches.
- Report SPICE(SPKINSUFFDATA) for missing segment chains or coverage
  in the state CLI. The underlying Rust errors retain their context.

### Added

- Compare 1,128 fixed requests with N0067 on Windows and replay the same
  binary64 values and error symbols on Linux and Intel macOS. Include
  DE442 coverage boundaries, adjacent floats, threshold crossings, empty
  and singleton windows. This matrix covers a bounded subset of WebGeocalc.

## [0.2.7] - 2026-12-21

### Fixed

- Prepare and verify the seven pinned Cassini kernels before default web
  builds and development startup in web 0.1.6. An installation with only
  the eight generic kernels previously failed both ISS NAC finder examples.
  No kernels are downloaded in response to calculation requests.
- Decode native MCP verification responses as UTF-8 on all hosts, including
  localized filesystem errors.

Scientific coverage remains scoped to the recorded cases in the acceptance plan.

## [0.2.6] - 2026-12-21

### Fixed

- Preserve the sign of zero in text PCK rotation matrices by applying
  the two ROTMAT row rotations used in EUL2M. Cover both Earth frame
  directions at J2000.

### Added

- Enable live WGC comparison for eight more calculators and six more
  finders in web 0.1.5. Include the frame epoch and full intercept
  measurements in web output. Use Cassini ISS NAC for the two FOV examples.
- Replay 24 captured WGC2 examples across three CI platforms. Check 143
  displayed cells and reject damaged tables. Add Windows N0067 checks for
  70 matrices and 1,039 Time calls. Trace the Moon periapsis discrepancy
  to a one-ULP inverse sine difference between the recorded native runs.

Full numerical parity remains unverified. Four Windows surface display
discrepancies remain open outside the 24 example requests.

## [0.2.5] - 2026-12-21

### Fixed

- Reject incomplete or reordered NASA results before reporting a display
  match. Distinguish verified empty finder tables from numeric matches.
  Time conversion comparisons remain partial without a full schema.

### Changed

- Resolve the geometry and native web locks to STKCraft Time 0.2.8
  without changing the compatible dependency range. Verify all 21 Time
  tool names and the numeric J2000 origin through wgc_format_output.

### Added

- Freeze the 0.2.4 science baseline and add negative schema tests and a
  reproducible CSPICE state sweep. Four Windows display differences remain
  open. Full WebGeocalc parity is unverified.

## [0.2.4] - 2026-12-18

### Added

- Expand the language selector from two to 22 locales, including Traditional
  Chinese and right-to-left Arabic, Persian and Hebrew. Load translations
  on demand and preserve original scientific values and placeholders.
- Check every translation catalog against the English source keys and
  protect example dates and distance thresholds against translation errors.

## [0.2.3] - 2026-12-17

### Added

- Add English and Simplified Chinese presentation for the workspace, tested
  examples, timeline, result explanations and API reference, with English fallback.
- Add persistent light/dark appearance and six official spacelibre palettes,
  pinned brand provenance, keyboard focus states and responsive presentation.
- Add tests proving translation preserves raw result values, code and input
  values, and add secret-safe GitHub Webhook delivery/configuration audits.

### Changed

- Apply contextual VI roles to interface colors and 3D backgrounds/result vectors
  while preserving the requested STKCraft albatross and natural body colors.
- Keep machine identifiers, original schemas and reference evidence explicit.
  Synchronize the displayed engine version with checked release metadata.

- Update geometry and web-time lockfiles to published STKCraft-time 0.2.5 while retaining the compatible dependency range.

## [0.2.2] - 2026-11-13

### Fixed

- Preserve the original bytes of finder JSON reference captures in Git, so
  independent hash checks pass on Windows and other checkout environments.
- Stop the strict release gate immediately after a failed prerequisite,
  retaining its failure report instead of running lengthy Rust tests that
  cannot qualify the release.
- Clarify that 0.2.1 was a CI-failed candidate and was not published.

## [0.2.1] - 2026-11-13

This candidate was not published: CI found reference-capture hash mismatches.

### Added

- Add the STKCraft GeoCalc local web workspace with the official albatross
  brand, guided examples, solar-system scene, event timeline, integrated Time
  conversions, API reference and explicitly scoped NASA live comparisons.
- Add five workspace screenshots and a linked documentation gallery.
- Check the web build, presentation tests and NASA comparison serialization
  in CI alongside the existing Rust verification jobs.
- Add native and NASA evidence for representative angular-size, phase,
  separation, frame and event-finder cases, including the bounded glibc
  rotation profile. These cases do not establish complete WebGeocalc parity.

### Changed

- Align the maintained scope, validation and MCP documentation with the
  separate local web workspace while retaining the historical review record.
- Preserve the last complete scene frame while playback requests a matching
  new position and trajectory frame, and identify any displayed epoch lag.
- Present returned state and surface-point vectors, angles and event windows
  in the workspace; other results retain their numeric summaries.

### Fixed

- Restrict root package file patterns so web dependency and build directories
  do not enter crate archives when the workspace is present.
- Include the README gallery and brand assets in binary release archives, so
  the documented local image links resolve in the downloaded packages.
- Align point-target coincidence, limb angular-size and surface-intercept
  search edge behavior with the retained WebGeocalc and CSPICE evidence.
- Preserve supported stellar corrections and native error symbols for ray
  field-of-view searches in the CLI and MCP bridge.
- Keep event-search results visible while the timeline moves within their
  original search window.

## [0.2.0] - 2026-11-13

### Changed

- **Breaking:** Upgrade the compatible `stkcraft-time` dependency range to
  0.2.0 and record the selected release in the lockfile. Public GeoCalc
  methods accepting Time types now require types from the 0.2 series;
  downstream projects using the 0.1 series must update their dependency.
- Keep the Time requirement compatible with later 0.2.x releases. Each
  different resolved version requires its own exact numerical qualification.
- Allow a 0.x breaking minor release in the release check only when the
  changelog identifies the breaking change and release notes provide migration
  guidance; ordinary updates still require one patch increment.

### Fixed

- Run strict Rust tests serially so concurrent diagnostic writes cannot
  corrupt individual test statuses and cause false release-gate failures.
  Diagnostics, required test checks and skipped-test rejection are retained.

## [0.1.15] - 2026-11-12

### Changed

- Require compatible `stkcraft-time` releases starting at 0.1.33 and select
  that version in the release lockfile. Time's partitioned SCLK fixes and
  native error handling are available through the shared dependency while
  the existing GeoCalc API and calculation models remain unchanged.

## [0.1.14] - 2026-11-12

### Added

- Resolve named and numeric DSK surfaces from an ordered text-kernel pool,
  preserving the tested NAIF cache and failed-update behavior. Parse shared
  SPICE method strings and expose method-based LATSRF and J2000 SINCPT
  calculations with explicit DSK kernel sets.
- Record independent CSPICE N0067 surface-name, parser, LATSRF and SINCPT
  captures, including exact output bits, missing-data errors and validation
  order. These fixtures cover the documented cases, not the full option space.

### Fixed

- Return the native missing-DSK error for LATSRF and SINCPT when no DSK file
  is loaded. SINCPT accepts a target-centered inertial frame and reports
  native missing or nonpositive ellipsoid radii and zero-direction errors.
- Preserve byte-oriented name lookup when NAIF's fixed-size method buffer
  truncates a multibyte UTF-8 sequence, preventing a valid matching name from
  being rejected solely because the truncated token is not UTF-8.

## [0.1.13] - 2026-11-12

### Fixed

- Return the CSPICE short error for unsupported SUBSLR transmission
  corrections and distinguish missing DSK files, missing target data, and
  points off the DSK surface in illumination calculations. Preserve the
  native observer/target validation order and permit an illuminator equal
  to the target.
- Reject invalid CLI sub-point kinds, location types, reference-frame types,
  frame loci and orientation flags instead of silently calculating a different
  request. Fixed points reject nonzero velocity; moving points use their
  supplied velocity and reference epoch. MCP propagates these errors.

### Added

- Compare all 42 existing ellipsoid sub-point coordinates and altitudes by
  IEEE-754 bits. Record a byte-identical independent CSPICE recapture.
- Record independent CSPICE moving and fixed location matrices covering 288
  queries and 2,016 state/light-time cells, plus 54 derived output cells.
  Compare 288 of these queries through both CLI and MCP, with the precise
  frame, epoch and input limits documented alongside the captures.
- Record native ILLUMF error and same-source evidence and compare the original
  2,160 dynamic-surface and 10,368 illumination fixture outcomes, including
  exact short error strings.

## [0.1.12] - 2026-11-12

### Changed

- Accept compatible `stkcraft-time` releases starting at 0.1.31, avoiding
  unnecessary downstream version conflicts. The lockfile retains the tested
  0.1.31 release, and source provenance records its registry archive and
  comparison with 0.1.30.
- Resolve Time provenance from GeoCalc's actual Cargo dependency edge and
  workspace lockfile. Permit explicit local integration checks while requiring
  registry-qualified evidence for release certification.
- Retain the validated native time context, all public geometry signatures
  and every original kernel/reference value. Rerun the complete strict gate,
  including all 33,696 historical SPK10 query groups and 370,656 output cells,
  against the updated dependency without changing numerical expectations.
- Document the raw-time API boundary and preserve the original 0.1.11
  capture/version history. Complete WebGeocalc parity remains false.

### Fixed

- Recognize Rust test status lines when concurrent native diagnostics end
  immediately before the `test` prefix. The strict audit also detects an
  attached failing status instead of accepting a later success.

## [0.1.11] - 2026-11-12

### Added

- Independent native historical SPK10 regression: 52 generated segments,
  33,696 query groups and 370,656 unrounded state/position/light-time cells,
  including all nine corrections, two observers and four output frames.
- Original kernel/source/toolchain captures and mandatory exact regression
  names; preserve existing SPK10 expectations unchanged.

### Fixed

- Initialize SPK10 from Time's explicit native scalar JDUTC, removing the
  historical civil-coverage blocker and integer Epoch/calendar detour.
  Retain distinct full-state and position-only paths and public signatures.

### Changed

- Pin the actual published Time 0.1.30 registry package and document the
  IERS-only/TableDriven native model requirement. Other time policies
  produce explicit errors; no alternate model or kernel is substituted.
- Record the historical scope and remaining altered-LSK/frame/error
  products. Complete WebGeocalc parity remains false.

## [0.1.10] - 2026-11-12

### Added

- Explicit-model LATSRF coordinate construction with independent native points and error outcomes.
- Typed shape-aware SINCPT results retaining every ray's missing-intercept flag and ordering.
- Explicit-frame ellipsoid/DSK-versus-point GFOCLT searches, including foreground point transits; original APIs remain available.
- Independent native captures and mandatory strict regressions for 2,352 coordinate calls, 1,296 intersections through two entry points, 864 DSK occultation queries and 162 existing ellipsoid/point windows.

### Fixed

- Report SINCPT light time from the returned observer-to-surface vector's native norm divided by CLIGHT, preserving the point and target epoch.
- Preserve the DSKDATANOTFOUND symbol for absent selected surface data.
- Restore reproducible reference bootstrap after NAIF removed a dated Earth PCK URL. Stage the original, hash-identical NASA WGC snapshot; never substitute the newer kernel.

### Changed

- Pin published Time 0.1.29 after checking its registry archive; its Rust sources are byte-identical to the native-tested 0.1.28 implementation.
- Distinguish WebGeocalc surface-point specifications from state-vector point locations. Document numeric surface selection, narrower CLI/MCP coverage and remaining conformance gaps without claiming complete parity.

## [0.1.9] - 2026-11-12

### Added

- Independent N0067 typed kernel-pool, append, partial-load and frame metadata/error captures; exact fixed/dynamic position and state transformations.
- Native PCK repeated-load captures and regressions preserving earlier successful assignments and invalidating removed or character-replaced constants.
- Kernel-date integration with exact registry Time 0.1.28, original native values/rejection outcomes, and direct numeric reads that avoid decimal formatting/reparsing.

### Fixed

- Preserve case-sensitive pool names, character types, numeric-looking quoted strings, general ordered append and native parsing errors.
- Defer fixed-frame validation to transformation queries, preserve native identity shortcuts, and check required metadata with native error ordering.
- Rebuild text-PCK caches from the effective pool, including after failed loads; retain binary PCK records.
- Exclude generated Python bytecode from source inventories while retaining original binary and diagnostic captures unchanged.

### Changed

- Document corrected validation timing and partial-load semantics; retain existing public Rust signatures.
- Pin the verified Time registry release 0.1.28 and validate future exact pins against Cargo metadata and archive bytes. Keep complete WebGeocalc parity false, including wider date grammar/error symbols, full option/error products and DSK facade integration.

## [0.1.8] - 2026-11-11

### Added

- Independent C primitive regression: 13,909 rows and 14,914 raw binary64 outputs, including signed zero, subnormals and domain boundaries; preserve every original computational expectation.
- Native Windows Server 2022/2025 runtime captures proving that the pinned CSPICE DLL itself drifts with the system UCRT, plus actual linker library provenance.
- Release evidence validation covering main commit identity, all CI jobs, raw logs, complete source hashes and the exact tested Windows executables.

### Fixed

- Select static UCRT math for Windows MSVC reference builds; document explicit Cargo registry/downstream configuration rather than relying on an ignored dependency configuration.
- Include all public English guides and reference scope documents in the crate; link large original captures to immutable versioned GitHub evidence.
- Parse interleaved native test diagnostics without losing required completion statuses; reject similarly suffixed names, missing statuses and failures hidden by later successes.

### Changed

- Publish the Windows executables exercised by the complete Release gate, verified by SHA256, instead of rebuilding them on another runner.
- Require successful main push CI for the exact tag commit and revalidate its complete evidence before release packaging.
- Keep complete WebGeocalc parity false; platform, option and error-matrix limits remain explicit.

## [0.1.7] - 2026-11-11

### Added

- Isolated native/Rust dynamic/static UCRT and FMA diagnostics with unchanged VSEP and PROP2B expectations, native DLL verification, linker/library provenance and raw-bit evidence.
- Windows Server 2022/2025 diagnostic artifacts, separate from numerical acceptance.
- A documented publication blocker for thirteen remote exactness failures in both Debug and Release; no numerical repair or publication is claimed.

### Fixed

- Preserve original review evidence, nested captures and the remote CI failure report byte-for-byte in Git.

## [0.1.6] - 2026-11-11

### Added

- Type-2 DSK containers, unprioritized multi-segment intercepts and direct SINCPT, SUBPNT, SUBSLR and ILLUMF calculations with independent native references.
- Dynamic two-vector, product, Earth of-date and switch frames, including explicit SPK and clock context.
- Optional stdio MCP server, typed geometry/GF tools, protocol regressions and project-specific Agent Skills.
- English API, architecture, numerical contract, validation, release, contribution, support, security and attribution documentation.
- Pinned-reference bootstrap, GitHub CI/release workflows, versioned release notes and a local version/changelog/strict-gate commit check.

### Changed

- Organize src into ephemeris, kernels, frames, shapes, geometry and search responsibilities while retaining existing public module paths.
- Pin the published STKCraft-time 0.1.18 dependency; remove the machine-local sibling path from the package.
- Separate the distributable source package from large reference fixtures, downloaded kernels and the official CSPICE archive.
- Record immutable Earth orientation data and complete source/runtime/kernel provenance.

### Fixed

- Preserve rotation-only REFCHG versus full-state FRMCHG arithmetic for dynamic SPK positions, directions, rays and tangent/surface geometry.
- Supply selected SPK context to ephemeris-defined frames in both calculation bridges.
- Use the full observer frame context for stellar corrections when the observer has a rotating or dynamic SPK source.
- Match the native SPK17 eccentricity-boundary acceptance and rejection sequence.

This release is an implementation checkpoint. Full option-level WebGeocalc conformance remains open in docs/STRICT_REMAINING_GAPS.md; raw NASA rounding differences remain visible separately from output-format equality.

## [0.1.5] - 2026-11-11

Complete CK types4/5/6 alongside the existing types1/2/3.

- Compare2,072 CK4,19,072 CK5 and6,432 CK6 native queries exactly,
  including gap selection, interpolation windows, quaternion derivatives
  and native reader reuse behavior.
- Add native references for both byte orders and832 SCLK-driven frame
  transforms. All11 focused CK tests pass in Debug and Release.
- Preserve the32,622-query CK1/2/3 baseline and existing clock regressions.

DSK integration, dynamic frame options and the final complete gate remain
open. This directory has no Git metadata; no commit could be created.

## [0.1.4] - 2026-11-11

Complete the16 SPK evaluators dispatched by native N0067 SPKPVN.

- Add native difference-line types1/21, two-body type5, generic Chebyshev
  type14, J2 precessing type15 and interval packet type19.
- Integrate type10 SGP4, near/deep-space resonances, TEME to J2000 and
  explicit STKCraft-time LSK context. Keep time conversion in the time crate.
- The newly added evaluators have37,338 independent geometric states;
  type10 also has270 corrected state/position pairs. Focused Debug and
  Release regressions pass with exact comparisons.
- Preserve source input/record priority when an unknown newer segment
  masks an older segment, using an explicitly unknown type999 fixture.

This is a verified kernel milestone; DSK and further frame/option work
remain open. The directory has no Git metadata and no commit was created.

## [0.1.3] - 2026-11-11

Verified native SPK evaluator and named-frame milestone. The full conformance
requirement remains open, including independently reproduced time integration failures.

- Add type17 equinoctial propagation, type18 packet interpolation and type20
  velocity-integral records: 3,024, 6,720 and 2,205 exact native states respectively.
- Preserve requested-frame segment accumulation and rotating source frames in
  context-aware geometric, corrected state and position-only paths; 2,592 paired
  SPKEZR/SPKPOS cases pass with all nine corrections.
- Enforce native FOV visibility width limits even with empty confinement windows.
- Verify these focused regressions in Debug and Release with exact comparisons.

The supplied directory remains outside Git; no commit can be created here.

## [0.1.2] - 2026-11-11

Strict CSPICE parity repairs and additional WebGeocalc calculation branches.
This version is a verified implementation milestone, not complete WebGeocalc certification.

- Preserve SPICE interpolation, segment priority, multi-file load order,
  mixed inertial frames and 20-node center-chain arithmetic.
- Separate SPKAPO position corrections from SPKACS state corrections;
  preserve frame-specific correction and derivative accumulation order.
- Replace custom surface, tangent, occultation, FOV and GF approximations
  with source algorithms and independent exact reference fixtures.
- Add complete pointing sources, dual-direction separation, GM modes,
  coordinate Jacobians, point observers, correction loci and frame units.
- Add binary PCK type-2 records, file/segment priority, both byte orders,
  frame class-ID lookup and default body-frame associations.
- Add exact GF RANGE scheduling and window postprocessing. Keep generic
  value-only sampling helpers separate from native conformance paths.
- Reject incomplete comparisons and preserve all NASA raw differences;
  provide an explicitly selected output-format compatibility check.

Current coverage and remaining backend/option gaps are tracked in
`docs/STRICT_PARITY_STATUS.md` and `docs/STRICT_REMAINING_GAPS.md`.

The supplied directory has no Git metadata; no repository or commit was created.
