# REVIEW-038 · CK inputs and DAF extents · 2026-12-29

GeoCalc 0.2.18 based on d2a2f59. Implementation attribution is in Git.
Independent reviewer and sign-off pending. This supplements
[REVIEW-035](REVIEW-035.md). SCI-025 remains FAIL for the previously
identified [quaternion cases](Q2M.md). All seven decisions here remain
OPEN for scientific acceptance. No register entry changes.

## L1. Scope and provenance

NAIF [DAF](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/req/daf.html)
defines the record, summary and word conventions. NAIF
[CK](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/req/ck.html)
defines segment types, directories and encoded clocks. The
[CKGPAV interface](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ckgpav_c.html)
distinguishes a miss from an evaluation error.

DafFile is shared by CK, binary PCK and SPK. GenericSegment is also used
outside CK. Dependencies include SCI-025 frame transformations and
SCI-027 pointing and state evaluations. Downstream geometry and finder
results depend on the same source selection. The angular arithmetic,
interpolation model and clock conversion have not been replaced.

## L2. Scoped integer verification

[STKCraft-MathLib4 0.1.5](https://github.com/spacelibres/STKCraft-MathLib4/blob/cc752c2cd32c9b70e6b898e5993b464a927f93d8/formal/GeoCalc/CkLayout.lean)
supplies an independent Lean input with SHA-256
`1a9ed27569f9e8036342163fa8421763d5b8755eeee933ee2ccde399392ecdc9`.
In that revision's formal directory run
`lake env lean -DwarningAsError=true GeoCalc/CkLayout.lean` against the
locked dependencies. Lean 4.7.0 and mathlib4
`a45ae63747140c1b2cbad9d46f518015c047047a` accepted the seven
`Stkcraft.GeoCalc` theorems. The reported axioms were propext,
Classical.choice and Quot.sound only. The proof starts with integer
controls. It excludes binary decoding, generic packet semantics, Rust
execution, rotations and scientific accuracy.

## L3. Rust correspondence

| Theorem | Implementation boundary |
| --- | --- |
| daf_record | DafFile bounds each one-based summary before multiplying by 1024 |
| ck_group | CK1 through CK3 select groups using at most (n−1)/100 directory entries |
| ck_sample | Fixed packet words precede time tags in a validated extent |
| ck_extent | layout::check works in u64 with n at most i32::MAX, width at most 14 and at most five controls |
| ck2_count | CkKernel::type2 recovers n from 10n + floor((n−1)/100), then checks the full extent |
| ck6_directory | mini_directory checks n+1 bounds, n/100 directory entries, n+1 pointers and two control words |
| ck6_range | mini_range verifies each selected one-based interval and its exclusive stop before reading the four controls |

`CkKernel::from_bytes` and `CkKernel::from_buffers` transfer ownership to
the same reader as open and open_all. Caller verification must precede
transfer. Retain file order, instrument and frame. Later images have
higher priority. Segment data are decoded on demand. Opening a container
does not validate every packet. Native CK queries take encoded ticks and
a tolerance in ticks. The rotation maps reference axes to instrument
axes. Requested angular velocity is in rad/s in the returned reference
frame. No missing angular velocity is synthesized.

## L4. Failure cases

The original debug build overflowed on two independent 4 KiB inputs in
`tests/ck_buffers.rs`. One sets DAF word 129 (NEXT) to f64::MAX. The
other sets CK1 word 390 (sample count) to f64::MAX. Both must return
BadDaf. The tests also check a bad previous pointer, fractional controls,
nonfinite coverage, out-of-file addresses and CK6 mini-segment offsets.
For CK, an explicit IEEE byte order must agree with the dimensions.
Reject other nonblank format labels. Legacy blank markers still use the
dimensions. Also reject fractional or oversized CK4 packed counts and
polynomial degrees above 18 (CK Required Reading, Type 4).
The CK6 archive for instrument −760000 encodes the earlier selection as
−1. Retain that case and the documented 0 and 1. A draft rejecting −1
failed 2,316 of the 6,432 archived CK6 queries. Keep those cases unchanged.
Division by 100 and CK2 count recovery are integer operations. This does
not bound the floating-point error in interpolation or quaternion scaling.

## L5. Replay

Run `cargo test --locked --all-features --test ck_buffers --test ck_exact
--test ck4_exact --test ck5_exact --test ck6_exact --test ck_extended
--test ck_scale`. File and buffer entry points agree for 60,198 queries
across types 1–6, including both CK1–3 load orders. Compare every returned
clock bit, frame, rotation entry, optional angular velocity, miss and
error string. Both entries share the evaluator. The separate archived
reference tests check established controls. This comparison is not an
independent validation of every orbit or pointing model.

An external Rust consumer compared two descriptors for instrument
−82000 in frame 1 from the big-endian Cassini CK in the
[native finder inputs](../reference/native-cross-platform/wgc-linux-finders.json).
The CK SHA-256 was
`8bfca82a7ac6e0827ee27c79a6efd59fbc1a18ae773bf23c613c5fadfb207b82`.
For each endpoint, query the adjacent representable ticks and the
endpoint at zero tolerance, with and without rates. Checked mode
matched the 0.2.16 file reader for 20 hits and four misses. This is a
compatibility check only. It does not test clock calibration accuracy.

## L6. Engineering

Preserve the raw kernel hashes, query order and effective numerical
profiles. The synthetic single-point test checks exact and adjacent ticks
without angular velocity. Recheck real mission coverage and clock
bindings separately. Invalid data now rejected by these checks must be
recovered from a verified source. More independent malformed-file and
platform coverage is needed.

## L7. Reporting

`geocalc://ck-layout` publishes this scope. The local Rust API accepts
bytes. The existing MCP probe still takes a file path, uses checked
quaternions, and reports a rejection separately from a miss. Never
claim source authentication, timing accuracy, Rust correspondence or
complete CK equivalence on this evidence.
