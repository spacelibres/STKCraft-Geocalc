# SCI-025 · Quaternion scaling · REVIEW-039

GeoCalc 0.2.19. The baseline is ce192d9c997a48811b4c30b39ee3c9d2d30d45fe.
Independent reviewer and sign-off pending. SCI-025 remains FAIL in
[the operation register](operations.csv). Preserve [the pilot](Q2M.md),
[the Windows N0067 observations](ck-scale-before.csv) and
[the earlier review](REVIEW-035.md). No mission impact has been shown.

## L1. Domain and references

[NAIF Q2M](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/q2m_c.html)
defines the scalar-first rotation. [CK Required Reading](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/req/ck.html)
describes the packet layouts and interpolation. Compare
[QDQ2AV](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/qdq2av_c.html)
for orientation derivatives and reference-frame rates. Apply the new policy
only to finite nonzero quaternion data. Preserving a rotation under common
positive scaling cannot establish that a kernel or its units are correct.
Frame transformations affect downstream state and pointing consumers,
including SCI-027. This work changes no clock or direction convention.

## L2. Real-number scope

[MathLib4 0.1.6](https://github.com/spacelibres/STKCraft-MathLib4/blob/f072720c7457a0b0599c36cec6d08b96e007eb38/formal/GeoCalc/Quaternion.lean)
has LF SHA-256 `b9a06fb6656fea23c857d748386ccd841580ac5118e6d78a57fa2cc2bc6ce97a`.
Lean 4.7.0, mathlib4 a45ae63747140c1b2cbad9d46f518015c047047a,
warnings as errors, propext, Classical.choice and Quot.sound only.
In Stkcraft.GeoCalc, q_scale_bounds bounds a squared length when the
leading absolute component is in [1,2). q_len_scale and q_product_scale
show invariance of the normalized products. q_gram and q_det establish
the numerator identities. q_rate_scale preserves one component of the
projected derivative for a common positive divisor and positive length.
q_stress checks all nine signs for the archived family. This excludes
binary64 rounding, interpolation and Rust execution. Independent
correspondence review is OPEN.

## L3. Rust paths

The common expansion and four-vector norm are in src/frames/quaternion.rs.
TKFRAME keeps the original normalization then product order. The default CK
reader retains N0067 comparison arithmetic. The checked reader refuses a
non-normal sum of squares. Both checked policies also test finite output
after the optional inertial reference conversion. A finite input rate can
overflow that final rotation. This is an error even on a coverage hit.

CkKernel::with_rescaled_quaternions selects the additional policy in
src/kernels/ck.rs. Types 1–3 prepare the selected quaternions before
matrix evaluation. Type 4 prepares the evaluated series. Types 5 and 6
share one divisor across the selected window before sign decisions.
Hermite derivatives of quaternion components share that divisor.
Explicit angular velocities and accelerations never use it. A further
scale on the interpolated quaternion also divides its raw derivative
when computing a rate. No independent normalization of window samples.
A miss, a rejected record and an unrequested rate stay distinct.

## L4. Range and remaining failure cases

With leading magnitude in [2^-511,2^511), its square is at least
2^-1022 and the sum of four such squared components cannot overflow
binary64. At the upper endpoint's predecessor the largest single
rounded square is at most (1 - 2^-52) times 2^1022. For a value outside
the interval the exponent field or leading subnormal fraction bit
selects a representable power of two. Direct division avoids forming
the reciprocal of a subnormal. Scaling is accepted only if every
component multiplies back to the same bits, including signed zeros.
For a large window the smallest sufficient shift puts the maximum
below 2^511. Normalizing the window to unit scale lost low bits in
the type 5 and 6 exponent 1023 controls. This regression is retained.

The range argument protects the squared sum, not every product.
Small products may underflow. Cancellation in interpolation or sign
selection, a nearly zero interpolated direction, ill-conditioned rates
and preexisting overflow in a Chebyshev series remain OPEN. Rejecting
lossy division can reject a mathematically usable input. No global
angular error or rate bound is claimed. No tolerance is introduced.

## L5. Independent controls

For q=(t,-t,t,-t) with nonzero t the exact rows are (0,0,1),
(-1,0,0), (0,-1,0). The original six types and twelve exponents give
72 synthetic first-record cases at their original ticks. Before the
change the checked reader accepted 18 and rejected 54. The opt-in
reader returns the exact matrix in all 72. The original checked and
native tests still require their prior results, including the ten
nonfinite and sixteen incorrect finite native matrices. Matching those
native results cannot certify the new policy. No fresh WGC comparison
or independent approval of the scaled method.

## L6. Reproduction and limits

Run `cargo test --locked --all-features --test ck_scale --test ck_rescaled --test ck_buffers`
and `cargo test --locked --all-features --lib scaling_tests`.
The CK1–6 file and buffer replay compares 60,198 queries against a
separate rescaled reader with the same load order, including errors,
rotation bits, frames, ticks and requested rates. These readers share
implementation. The signed power controls exercise binary exponents
-1074 through 1023. An independent Rust consumer reproduced all 4,196
signed CK1 rotations, with 2,046 checked hits and 2,150 checked refusals
on 0.2.18. It also confirmed an infinite transformed rate in the old
checked reader when a synthetic three-component maximum finite rate was
converted from frame 1 to frame 17. The new checked reader rejects it.
The four packet subtypes use synthetic Hermite
and Lagrange inputs, 1 second per tick and known angular velocities.
These tests do not establish full coverage of CKGPAV or all CPU profiles.

## L7. AI reporting

Read geocalc://quaternion-scale before local ck_pointing_probe.
The optional quaternion_policy accepts checked or rescaled. Omission
retains the checked contract. Explicit choices echo the policy and
uncertified evidence scope. Keep encoded ticks, tolerance in ticks,
instrument ID, reference J2000, radians per second, source digest,
call order and effective profiles with any result. Reject unknown
policies. Never recover an error silently or treat a hit as proof of
physical pointing accuracy. Web mode has no local probe.
