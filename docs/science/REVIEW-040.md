# SCI-023 / SCI-025 · CK query history · REVIEW-040

2026-12-29 · GeoCalc 0.2.20 · source baseline 141f6a5e7b18615cd0cf2bb53bd265bec6760d98.
Independent correspondence review and sign-off pending. SCI-025 remains
FAIL in the [operation register](operations.csv). Keep [REVIEW-039](REVIEW-039.md)
and the original ordered observations. This review adds a separate contract
for first-call semantics. No new scientific acceptance is claimed.

## L1 · Provenance and domain · scoped

[CK Required Reading](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/req/ck.html)
describes segment priority and type 6 mini-segments with individual clock
rates in seconds per tick. [CKGPAV](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ckgpav_c.html)
specifies the requested reference frame and angular velocity in rad/s.
This review treats tick and tolerance as encoded ticks with no conversion
to ET. The ordered behavior below is an observation of the pinned reader,
not a universal physical or API requirement.

## L2 · Scoped mathematics · checked, refinement open

[STKCraft-MathLib4 0.1.10](https://github.com/spacelibres/STKCraft-MathLib4/blob/431791aaff4b02b54c952f4a94af7b75faf0172a/formal/GeoCalc/CkHistory.lean)
has LF source SHA-256 `42a34e143ee74418805cac2977ad2dfe6bd03939c524d089371293901507dcc9`.
From its formal directory use Lean 4.7.0 with mathlib4
a45ae63747140c1b2cbad9d46f518015c047047a. Run
`lake env lean -DwarningAsError=true GeoCalc/CkHistory.lean`.
The eight reports in Stkcraft.GeoCalc use only propext, Classical.choice
and Quot.sound.

- ck_scan_miss and ck_scan_priority model ordered probes. A terminal error
  is a resolved answer. Only a miss continues the scan.
- ck_batch_reset and ck_batch_reverse assume a deterministic step on fixed
  inputs with a complete reset before each request.
- ck_gap_earlier and ck_gap_later compare distances between admissible
  edges in exact real arithmetic. At equality the earlier edge wins.
- ck_rate_change and ck_rate_agree fix a subtype 1 derivative product v.
  Replacing positive seconds per tick a by b changes one rate component
  by 2v(b-a)/(ab). Equality requires zero v or equal rates. The result
  does not cover a rate-dependent interpolation window or binary64 rounding.

## L3 · Code correspondence · open

In src/kernels/ck.rs the default reader shares SearchHistory across clones.
One lock protects both the segment map and type 6 saved mini-segment.
The opt-in builder detaches only the receiving handle. Each pointing call
then uses local empty state. The segment lookup occurs only on entry, so
insertion into a discarded map is unnecessary. The same local mini-segment
state is available to all candidates within that call. No kernel bytes are
reloaded. CKGP and CKGPAV retain the original basis conversion.

In the existing type 6 gap-to-next branch the newly selected rate is
rounded and saved. A subsequent native lookup may see the saved value.
Independent calls never inherit it. Even independent calls retain rounding
inside that branch. Interpolation, quaternion checks and arithmetic order
are unchanged. A failed quaternion check is never retried under another mode.

## L4 · Limits · open

No epsilon, resampling or angle wrapping is used. The tests compare the
frame, presence, clock, matrix, optional angular velocity by binary64 bits
and the error text. Cases include a missing sample, invalid tick, a gap,
mixed rate requests and parallel readers. Rounding a positive rate below
one half can give zero. This historical interpolation risk remains outside
the reset guarantee. Preserve existing finite-output checks. See SCI-025
for extreme quaternion limitations.

## L5 · Reproduction and limits · open

Run `cargo test --locked --test ck_history`. The two isolation assertions
failed with the original ordered reader before introducing the builder.

1. In the synthetic overlapping CK1 pair at tick 6 and zero tolerance,
   requesting rates first selects the lower segment. A subsequent native
   attitude-only call has matrix entry (2,2) equal to -1 instead of the
   independent +1. The independent call uses the higher segment.
2. In tests/golden/ck6.bc, SHA-256
   `8f9de98b29c838f5e2c274c811114dfc8b4a092648857daddddf7df094e5d378`,
   request -760015 in J2000 at tick 199.99999999, tolerance 0.1, with rates.
   It selects 200. Then query 201 with zero tolerance. Relative to a fresh
   query at 201 the rotation and clock agree. The first angular component
   differs. Its ordered and fresh binary64 words as unsigned decimal
   integers are 13740571232685650380 and 13740671795514970912 respectively.

An external Cargo client ran the checked policy against released 0.2.18,
crate SHA-256 `d4058280d5bf38d31624c1a9bba486c05ffc1e4498f57b2b392a2ae66e652d10`.
For each row it reopened those bytes for the first-call control and retained
a second old reader for the ordered control. New ordered outputs matched
the latter, independent forward and reverse queries matched the former.
The old and new readers share code. This does not constitute an independent
physical model, a new native NAIF run or a WebGeocalc validation.

| Original input in tests/golden | Rows | Ordered vs first call |
| --- | ---: | ---: |
| ck_ticks.csv, ck_types_a then ck_types_b | 31,928 | 7 |
| ck_ticks.csv, ck_types_b then ck_types_a | 694 | 76 |
| ck4.csv | 2,072 | 0 |
| ck5.csv | 19,072 | 0 |
| ck6.csv | 6,432 | 192 |
| Total | 60,198 | 275 |

The integrated Rust test reopens every disagreement and compares the full
reverse sequence in a separate reader. No reference data were regenerated.

## L6 · Engineering · scoped

Windows x86_64, Rust 1.99.1, default profile for the cross-version
comparison. Reproduce with the committed Cargo.lock. Run the CK tests
also with the portable feature enabled and verify Rust 1.75 separately.
A platform or configuration without a run retains no evidence from this
test. No binary or production deployment is part of this source record.

## L7 · AI reporting · scoped

Read `geocalc://ck-history` and the CK guidance in all three Skills.
The local ck_pointing_probe opens one file per call with independent search
and reports query_history = independent for both hits and misses. Keep
quaternion_policy separate. Never use a sequence of stateless probes to
claim native ordered equivalence. The change grants no certification.
