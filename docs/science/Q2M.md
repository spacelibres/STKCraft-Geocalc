# Q2M pilot review, SCI-025

2026-12-22. **FAIL for unrestricted binary64 inputs** to the extracted
private function. Public CK reachability was OPEN at the pilot stage. [Subsequent testing](REVIEW-035.md) confirmed public reachability on synthetic records. No mission impact has
been demonstrated. This record preserves the pilot and blocks promotion.

- L1. [Rust q2m](https://github.com/spacelibres/STKCraft-Geocalc/blob/0d3dcd5b0b03ed79c4c2abd444b637d6be3b85cf/src/kernels/ck.rs#L957)
  uses scalar-first products. Compare [NAIF Q2M](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/q2m_c.html)
  and the conventions in [Solà, Quaternion kinematics for the error-state Kalman filter](https://arxiv.org/abs/1711.02508).
- L2. Four pilot theorems passed in an external experiment using
  [the STKCraft toolchain](https://github.com/spacelibres/STKCraft/tree/117ca79fd2878d14f31440e10bbdf52443b1ba81/formal),
  Lean 4.7.0 and mathlib a45ae63747140c1b2cbad9d46f518015c047047a.
  GeoCalc.gram checks row products and determinant of the numerator.
  GeoCalc.diagonal and GeoCalc.normalized require an inverse squared norm.
  GeoCalc.stress checks two entries. [Axiom report](q2m-axioms.txt).
  The pilot GeoCalc.lean SHA256 is 7b64d2373711278ae9237d7a5eac359d8deca643087d0d5abeb12bba713c65fd.
  Review stays OPEN pending a versioned external proof and independent replay.
- L3. The Rust probe extracted q2m without a CK loader. Products are formed
  before scaling. Squared norms rounded to zero or one bypass normalization.
  The proof assumes exact real arithmetic. No end-to-end equivalence is claimed.
- L4. FAIL. Let q = (t, -t, t, -t) with t = 2^e. For nonzero t the exact
  zero-based entries R[0,0] and R[0,2] are 0 and 1. At e in
  {-1074, -1022, -540, -538, 511} the computed entries are 1 and 0.
  At e in {-537, -520, 512, 1023} the matrix contains nonfinite entries.
  Preserve all nine cases, including those where both implementations agree.
- L5. [Windows N0067 pilot output](q2m-probe.txt). All nine entries matched
  by bits on 1,296 signed grid inputs and 15 scale probes. The DLL SHA256 was
  7fd2dcc58d73ed5293847e67109897caba34240b8f9c38ad739c0b2ec6ce7715.
  Agreement cannot override L4.
- L6 and L7. OPEN. First reproduce these cases through CK readers and
  MCP, recording exact ticks, types, flags and error paths. Compare the
  declared input contract with each entry point. Before any repair, archive
  independent regressions and review whether rejection or a separately
  specified scaled algorithm preserves the required behavior. Report failure
  to AI callers without substituting an identity matrix.
