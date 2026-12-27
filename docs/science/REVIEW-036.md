# SCI-027 record evaluation review, 2026-12-27

GeoCalc 0.2.16, parent 00a1c2d. Maintenance scope. All seven levels
remain OPEN pending independent review. The commit records implementation
authorship. No reviewer has signed off. This supplements REVIEW-035.

## L1 and L3. Domain and mapping

See JPL NAIF, [SPK Required Reading](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/req/spk.html),
sections on types 2, 3, 9 and 13, and the N0067 reference manifest.
The implementation lives in src/ephemeris/spk/records.rs. For ET seconds
past J2000 the caller supplies a selected record in one fixed source
frame. Neither coverage nor provenance can be recovered from the slices.

| Layout | Computation inherited from spk.rs | Boundary |
| --- | --- | --- |
| 2 | Clenshaw at (ET − midpoint) / radius with coupled derivative divided by radius | Positive finite radius, closed finite ET interval |
| 3 | Independent Clenshaw series for three values then three rates | Equal series lengths, 2 and 3 limited to 24578 words |
| 9 | Neville recurrence on each column in row order | 1–64 increasing nodes, no extrapolation |
| 13 | Paired Hermite recurrence for values and first derivatives | 1–33 increasing nodes, no extrapolation |

For types 2 and 3, test finite closed ET bounds before normalization.
With midpoint 1 and radius 0.1, ET 1.1 normalizes above 1 in binary64.
For a linear T1 series the original argument has bits 0x3ff0000000000004.
Clamping would lose four ULP at this point. Keep the original arithmetic
and replay both signs and the first exterior binary64 value at each
tested endpoint. No tolerance extends the detached record interval.

The segment-backed contract differs. In the three-record regression,
INIT = 0 and INTLEN = 0.2 give a last descriptor ET of 0.6000000000000001.
The final midpoint 0.5 plus radius 0.1 gives 0.6. Applying the detached
test to that file rejected a covered state. Preserve the strict descriptor
and the original query. Use the writer metadata bound from the Parameters
and Exceptions of [SPKW02](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkw02_c.html)
and [SPKW03](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkw03_c.html)
when comparing the descriptor with the directory. Limit the index to the
available records. For a query beyond a reconstructed record endpoint,
require the matching half interval and a midpoint within the selected slot.
As an additional implementation guard, limit the gap to 1e−13 times the
largest absolute descriptor or directory endpoint. This is a metadata
check, not a theorem on interior error or an output tolerance. The caller
must read the selected record from the same source. Replay the synthetic
two-layout DAF test and reject the next ET outside the descriptor.

A type 13 singleton defines a degree-one tangent from position and velocity.
Only an explicit finite segment interval permits evaluation away from that
node. All other sampled windows require a bracketing span. The first strict
replay rejected 518 of 12,621 geometric states because the singleton check
incorrectly required equality to the node. All 518 were type 13 singletons,
including target 1300001 at ET −9760010.332299013 in frame 1. The corrected
kernel path passes its own coverage. Both interfaces share the recurrence.
Rerun `cargo test --locked --all-features --lib native_interpolated_spk_states_exact`.

## Selection counterexample

The host initially chose the earlier node on equal distances and used a
right-hand bracket at exact interior nodes. Replay of 321 frame-1 states
in the two golden files below found 120 differing components. The maximum
absolute position component discrepancy was 917.772757647559 km. For
target 1300001 at ET −9760010.332299013 the two candidate epochs were
both 61525.794644419104 seconds from the query. Choosing different
single-node tangents changes the evaluated state. The native reader and
`window_start` now share one rule for ascending ET. Use a strict lower
bound for the bracket, the later node on equal computed distances for
odd sizes and the preceding bracket at exact interior nodes for even
sizes. Limit full-table validation to two million entries. Directory
blocks retain their global offset and clamp against the full state count.
A caller can still supply another window, so report its policy.

SPK rows use km and km/s. Equivalent angular coefficient layouts keep
rad and rad/s. The kernel still selects windows, limits them to 33 nodes
and resolves frames and chains. Types 8 and 12 retain uniform arithmetic.
New directory checks cover counts, length and conversion before indexing.
Downstream geometric, corrected state and derived geometry or event queries
share the state dependency. No change to their certification status.

## L2 and L4. Remaining obligations

A real-arithmetic recurrence lemma alone cannot certify the loop, caller
selection or IEEE binary64. A reviewed external Lean/mathlib4 revision,
axiom audit, implementation correspondence and portable forward error
bounds remain outstanding. Clustered epochs amplify divided differences,
and a small radius amplifies derivative error. High degree may amplify
rounding. There is no accuracy claim at the work limits. Reject nonfinite
data and outputs. Subnormal behavior and signed-zero portability remain open.

## L5 and L6. Replay

Run `cargo test --locked --test spk_records` and the strict debug and
release suites with the pinned kernel inventory. The dyadic quadratic,
independent rates and irregular cubic supply analytic controls. The
golden files under tests/golden have SHA-256 identities

- spk_interpolated.bsp
  `1237a0b32ae8e79124aea7c854bcdaff7e7cb825c5b572ce3ce7fcc67e79f055`
- spk_interpolated_geometric.csv
  `eeb774bea0c0c192599cd34fce498423d83956692c1282d2cfad416cfb085e89`

A first direct comparison of X at ET +10000000, target 900001, center
0, frame 1 used the earlier segment (binary64 bits 4711634837820273163).
The later overlapping segment wins (4711630856592865787). Preserve
the inequality and compare the full query against the original six
components. Use unshadowed endpoints for detached comparisons. Target
900002 uses frame 2, so comparing its raw components to frame 1 is invalid.
No reference was regenerated. The strict report supplies build identity,
counts, failures and binary hashes. No new WGC, mission or broad platform
claim. Next steps include high-precision adversarial windows and L2 review.

## L7. Reporting

Rust-only entry points. MCP still exposes the existing state operation
and geocalc://operations. Report the kernel, ET, frame, window policy and
profile. Missing evidence cannot support certification. No raw-record tool,
automatic reads, or transport of kernel contents is introduced.
