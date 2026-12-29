# SCI-024 / SCI-027 / SCI-028 · Text PCK constants · REVIEW-041

GeoCalc 0.2.22 · 2026-12-29 · baseline 090ce9f5ee2111668399d027393ee664d4993268.
The checked reader is an input contract for STKCraft project replay.
Scientific acceptance and independent correspondence review remain OPEN.
The existing native profile and all decisions in [the operation register](operations.csv)
remain in force. SCI-025 remains FAIL.

## L1 · Source and scope

Use the NAIF [Kernel Required Reading](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/req/kernel.html)
text kernel sections and [PCK Required Reading](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/req/pck.html)
on physical constants. Inputs are one UTF-8 KPL/PCK file and a signed NAIF
body ID. Match exact variable spelling. Read GM in km³/s² and three ordered
axes in km. No epoch, rotation, ellipsoid type or dynamical convention is
inferred. Body IDs with missing data stay unresolved.

A fresh constructor must see active records. [Issue 1](https://github.com/spacelibres/STKCraft-Geocalc/issues/1)
reproduced a successful empty pool with a bare assignment outside a data
section. In-memory `Pck::furnsh` remains an incremental native operation.
`Pck::from_text` and text file loads reject empty or unfinished data.
Audit downstream users of pool construction across SCI-025 through SCI-029,
including frame orientation, shapes, state formatting and event searches.
The new reader never changes the pool used by those calculations.

## L2 · Scoped mathematical evidence

[STKCraft-MathLib4 0.1.11](https://github.com/spacelibres/STKCraft-MathLib4/blob/b67fa7d71c3d9affbc12aee6155659f6317b1977/formal/GeoCalc/PckConstants.lean)
has LF SHA-256 `fe64b8c5e76ed4dd32ce612017b2432c4b7f128dbca912d23038c289d871386a`.
Use Lean 4.7.0 commit 6fce8f7d5cd1 with mathlib4
a45ae63747140c1b2cbad9d46f518015c047047a and the locked dependency tree.
From formal/ run `lake env lean -j2 -DwarningAsError=true GeoCalc/PckConstants.lean`.
The seven printed reports contain only propext, Classical.choice and
Quot.sound. Under Stkcraft.GeoCalc, pck_gm and pck_radii characterize
positive lists, pck_wrong_arity and pck_not_positive reject invalid lists.
pck_distance scales real errors with positive denominators. pck_nearest
assumes an increasing grid with adjacent neighbors. pck_even_neighbor
distinguishes parity of consecutive indices. Finite decoding, mapping
binary64 to that grid and exact implementation correspondence are open.

## L3 · Mapping and limits

| Step | Code and assumptions |
| --- | --- |
| Sections | text_kernel::section recognizes lowercase directives alone on a line. The native loader retains existing token and update behavior. |
| Replacement | text_kernel::apply_records shares the tokenizer. Standalone mode rejects appends, unfinished lists, extra values after a record, dates, non-ASCII data lines and lines exceeding 132 bytes. It never merges another file. |
| Decimal | text_kernel::decimal normalizes D/d exponents then converts the original token using [Rust f64 FromStr](https://doc.rust-lang.org/std/primitive.f64.html#method.from_str). Nonfinite conversion fails the whole load. Native Pck still uses frame::parse_f64 and its separate intermediate values. |
| Selection | TextPck::positive uses exact keys, cardinality and positivity. Only absence permits trying an earlier file. A type, length or sign error is terminal. |
| Bounds | Host resource guards limit one source to 16 MiB, 4096 bytes per logical assignment including normalized line endings, 26003 distinct names and 400000 values, including replaced values. These are engineering limits. |

## L4 · Numerical controls

For an exact positive decimal n/d, compare integer errors against both
neighbors of the proposed binary64. For m/2^k within one binade,
compare |n × 2^k − d × m|. At an exponent change use a common denominator
before comparing. Nearest conversion bounds error by half of the local
gap on the rounding side. This observation alone gives no bound on a
downstream orbit. Exercise halfway values around 2^53, a subnormal,
overflow, signed zero and underflow to zero. A zero or negative GM fails
the checked query even if the native pool stores it.

## L5 · Independent comparison

Files in order for cross-checking individual definitions

| Source | SHA-256 |
| --- | --- |
| gm_de440.tpc | 924ddf4fb9ead9fe8a1aa55780bcabde40b09d00065d58226e24b68d8092f140 |
| pck00011.tpc | 3dff7b1dbeceaa01f25467767d3fa25816051c85d162d1edf04acb310ee28bb1 |

A separate Rust consumer loaded both originals and compared IDs 0–1000
against [STKCraft 0.1.132](https://github.com/spacelibres/STKCraft/commit/4e2618393f6dea406d05048e4f3a2c3ca8a4cd46)
and the 0.2.18 registry library. Checked values and error presence matched
the host. Native GM and radii matched the earlier pool. Exact integer
distances confirmed 62 positive GM and 231 positive axis components.
All axes agreed across profiles. For GM, 43 agreed, 16 differed by one
representable step, two by two and one by five. The first difference
was BODY3_GM. BODY905_GM was zero and the checked reader rejected it.
No difference is waived or used as a tolerance. No new live NAIF or
WGC measurement, full parser equivalence or cross-platform claim.

## L6 · Engineering evidence

Rust 1.99.1, x86_64-pc-windows-msvc. Replay with Cargo.lock and the
pinned files in target/kernels. Use `cargo test --locked --all-features
--test pck_constants --test kernel_numbers --test kernel_pool_exact
--test pck_pool_updates_exact --test pck_originals --test mcp_stdio`. The native golden cases
and the standalone nearest results are distinct controls. Record CI
results per revision. Other numerical profiles remain unverified here.

## L7 · AI boundary

The local `pck_constants_probe` accepts a path, body and independent
expected_sha256. It hashes the same bounded bytes before parsing. See
[the MCP contract](../MCP.md). Never infer a missing value from a zero,
reuse native results as a replay substitute or claim certification.
A matching digest alone does not establish source authority.
