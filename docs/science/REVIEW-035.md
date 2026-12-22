# SCI-025 through SCI-030 review, 2026-12-22

Decision: **no operation certified**. Two scoped FAIL entries and 22 OPEN
entries in geocalc://operations. No independent reviewer has signed off.
This review supplements the Q2M pilot. Preserve its original observations.

## SCI-025 CK and dynamic frames

L1 and L3. Compare N0067 CKE03, RAXISA, M2Q and ISROT with
src/kernels/ck.rs type3. CKE03 converts two records before interpolating
when the selected epochs differ. M2Q rejects invalid relative matrices.
GeoCalc now rejects nonfinite relative matrices with SPICE(NOTAROTATION).
Finite matrix validation beyond this case remains open. See
[NAIF Q2M](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/q2m_c.html)
and [the pilot](Q2M.md) for conventions, literature and DLL hash.

L4 and L5. On Windows, tests/ck_scale.rs modifies temporary copies of the
first records of synthetic type 1–6 CK files. Type 4 uses constant
Chebyshev coefficients. CKGP uses J2000, zero tolerance and the exact
ticks in the test. Each type receives q=(t,-t,t,-t), t=2^e at 12 scales.
The exact matrix rows are (0,0,1), (-1,0,0), (0,-1,0).
[Pre-repair controls](ck-scale-before.csv) contain type, exponent,
old Rust classification, old matrix bit match, native error flag, found
and nine row-major N0067 hex fields. Ignore buffer contents on native errors.
The four type 3 failures at e=-537,-520,512,1023 previously returned NaNs.
Types 5 and 6 already returned SPICE(DIVIDEBYZERO) at e=1023.

Native mode remains FAIL for unrestricted scales. After repair, 40 exact
rotations, six errors, ten nonfinite matrices and sixteen incorrect finite
matrices occur across these synthetic inputs. No mission impact is established.
CkKernel::with_checked_quaternions and ck_pointing_probe require a normal
positive binary64 sum of squares before conversion or normalization, and
finite segment output. For types 5 and 6 the check follows interpolation.
This conservative policy accepts 18 controls and rejects 54 including
22 otherwise correct extremes. It does not establish accuracy for all
accepted inputs. Direct Rust callers must opt in. No scaling or tolerance
is used to change a returned matrix. Check CKGPAV derivatives and other
packet subtypes separately. Existing PXFORM, SXFORM and freeze cases
remain scoped to SCI-022.

## SCI-026 orbital elements

FAIL for portable versus Windows N0067 field equality. The
[26 differences](orbit-differences.csv) identify one-based input rows in
tests/golden/orbit_precision.csv and both binary64 encodings. The register
test compares every field and rejects missing or extra discrepancies.
Six inclinations, twelve periapsis arguments and eight mean anomalies
remain unresolved. Keep native and portable results separate. The
scalar checks in SCI-020 do not bound propagated error in a full orbit.

## SCI-027 states and directions

OPEN. The angle_between path in src/search/finder.rs uses normalized
half chords and explicit zero-vector handling. The exact_direction_boundaries
test crosses three axes and five binary exponents with parallel, antipodal,
orthogonal and zero inputs. These 60 checks do not establish light-time
iteration convergence or complete correction and observer coverage.

## SCI-028 Phobos

OPEN. The first segment of the [NAIF Phobos shape](https://naif.jpl.nasa.gov/pub/naif/generic_kernels/dsk/satellites/phobos_2014_09_22.bds)
has been tested with Windows N0067 DSKX02 and DSKN02. Verify file SHA256
8f8fe4ea2dc97355d37279ee8136a974015a0d1b5f1199f43678ba5ad03fd2b6.
[Controls](phobos-n0067.csv) give zero-based axis, sign, transverse
offset in km, found flag, plate ID and six hex fields for point and normal.
Rays start at signed 40 km with integer offsets from -16 to 16 on the
next cyclic axis and point inward parallel to the first axis. All 136 hits
and 62 misses matched. Miss buffers use zero placeholders. Replay with

~~~sh
cargo build --locked --lib
rustc --edition 2021 -O tools/reference/phobos_replay.rs -L dependency=target/debug/deps --extern stkcraft_geocalc=target/debug/libstkcraft_geocalc.rlib -o target/phobos-replay
target/phobos-replay /path/to/phobos_2014_09_22.bds
~~~

Other terrain, grazing incidence, plate ties and shadowing remain open.

## SCI-029 windows

OPEN. tests/science_properties.rs checks all 21,952 ordered triples
of closed intervals with integer endpoints in [-3,3]. Compare union
membership before and after normalization at every endpoint and half step
from -3.5 to 3.5. Require strict gaps. This does not prove event discovery
between samples or completeness around discontinuities.

## SCI-030 evidence scope

L2. External Lean 4.7.0 and mathlib a45ae63747140c1b2cbad9d46f518015c047047a
checked Review035.lean (SHA256
2941ae44ecec28e1112a9c0d97ebc09f1876a0f17521923ff74296aa2345ae36).
[Axiom inventory](review035-axioms.txt) covers normalized pair products
under nonzero scaling, eccentricity trichotomy, sum/difference squares,
relative affine motion, the dot/cross identity, unit-sphere ray expansion,
the discriminant at a root, overlapping interval union and sign-bracket
selection. These are real identities. The bracket lemma alone proves
neither continuity nor existence. External proof publication, truncation
bounds, compiler correspondence and independent review remain OPEN.

L6 and L7. Replay with cargo test --locked --all-features --test ck_scale
--test science_properties --test science_register and the full strict gate.
Read geocalc://science and geocalc://operations before reporting status.
Unknown resources produce an error. A returned value never implies certification.
Missing evidence remains OPEN. Qualification requires all seven levels
per branch in docs/science/REVIEW.md.
