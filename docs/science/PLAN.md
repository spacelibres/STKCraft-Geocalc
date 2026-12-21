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
