# SCI-024 / SCI-027 / SCI-028 · Standalone PCK decimal evidence · REVIEW-042

GeoCalc 0.2.23 · 2026-12-29 · baseline d2907287a52a22ba27eb2c611667d66db361ea3e.
This extends [REVIEW-041](REVIEW-041.md) for the Rust library and
local MCP. Independent implementation review remains OPEN. No changes
to [operation decisions](operations.csv), including SCI-025 FAIL.

## L1 · Provenance and domain

NAIF [Kernel Required Reading](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/req/kernel.html)
on text kernels and assignment and [PCK Required Reading](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/req/pck.html)
on physical constants and triaxial radii define the source context.
Use the REVIEW-041 standalone subset and limits. One independently
identified KPL/PCK file, exact names and signed i32 IDs. GM in km³/s²
and three ordered body axes in km. No epoch, inertial frame, dynamical
convention or appeal to a body catalog. Native pool semantics stay
separate for downstream operations SCI-025 through SCI-029.

## L2 · Mathematical contract

[Decimal64.lean](https://github.com/spacelibres/STKCraft-MathLib4/blob/1ae3e838972093c4994a6acdf65568e2e4d04c0e/formal/GeoCalc/Decimal64.lean)
from MathLib4 0.1.13 has SHA-256
`08e1433f1f92c9f0b9923fc3cf3a1375e0797a70a3ab208e57d09d23885b1f43`.
Lean 4.7.0 commit 6fce8f7d5cd1, mathlib4 revision
a45ae63747140c1b2cbad9d46f518015c047047a. Under Stkcraft.GeoCalc,
decimal_fold and decimal_append establish positional evaluation,
decimal_scale and decimal_denominator establish scaling and positivity.
decimal64_certificate and decimal64_unique use the imported finite
binary64 grid to establish nearest-even rounding for an accepted pair.
The subset is nonnegative ASCII with an optional plus, point and signed
E/e or D/d exponent. At least one digit, at most 128 bytes and exponent
magnitude at most 400. The exact value must fit the finite range.
Only exact zero may map to zero.

With the pinned [host verifier](https://github.com/spacelibres/STKCraft/tree/18a4ced8dc88cab40e6267c9f821c69f27173c4e)
run `cargo xtask lean --pck <gm-file> <gm-sha256> <axes-file> <axes-sha256>`
using the L5 identities. In the six axiom reports the first uses propext,
the second also Quot.sound and the remaining four also Classical.choice.
The host verified all 399 supplied pairs, each with those three axioms.
The witness input digest was
`009e1d61981b36c4b3c8e353982991dbd543e1002a03261fb1ee7d8afeb2d037`.
These are scoped pair proofs. The parser, its correspondence with Rust
and general validity of physical models remain OPEN.

## L3 · Code mapping and failure behavior

| Operation | Rust site and checks |
|---|---|
| Record update | text_kernel::apply_records in standalone mode removes earlier words on replacement, including character overrides. Each accepted number goes through decimal once. An error discards the entire standalone parse. |
| Lookup | TextPck::record matches exact key, numeric type and cardinality. Borrowed tokens and words share an index. array alone cannot distinguish absence and an opaque winner. |
| Inventory | TextPck::constant_records orders candidate names by byte spelling. Reject a noncanonical ID, wrong type or count before returning the collection. Individual queries are independent of unrelated fields. |
| Physical use | checked_gm and checked_radii require every selected finite value to be strictly positive. Only absence allows fallback. |
| Evidence | The probe hashes each decimal spelling before normalization, in component order. Neither this digest nor the proof source digest establishes a new certificate. |

## L4 · Numerical safety

The word is the same one obtained at ingestion. There is no second
conversion or display round trip. Preserve signs and distinguish exact
zero from nonzero underflow through the token. The standalone parser
can yield values outside the more restrictive Lean domain. An exact
distance check by integer scaling compares both adjacent words, with
even parity on a tie, for these positive normal controls only. See
tests/pck_constants.rs, tests/pck_records.rs and tests/pck_originals.rs
for overflow, subnormal, arity, signed-zero, replacement and endpoint
cases. No trajectory error bound follows.

## L5 · Complete two-file comparison

| File | SHA-256 |
|---|---|
| gm_de440.tpc | 924ddf4fb9ead9fe8a1aa55780bcabde40b09d00065d58226e24b68d8092f140 |
| pck00011.tpc | 3dff7b1dbeceaa01f25467767d3fa25816051c85d162d1edf04acb310ee28bb1 |

Read each file independently. Load native Pck in the order shown for
the separate comparison. Extend the original 0 through 1000 ID sweep
to the union with every matching final assignment, 1064 IDs total.
The independent single-line extraction applies only to these exact
files. All 285 axis words agree. Among 106 positive GM values,
70 agree. Absolute word gaps of 1, 2, 3, 4 and 5 occur 29, 3, 1, 2
and 1 times respectively. BODY3_GM is the first mismatch in ascending
ID order. The 36 other candidates failed the exact nearest-even check.
Eight exact zeros are separately rejected by physical selection.
This distribution is an observation, never a tolerance. Native parity
on other sources, a live WGC comparison and general equivalence remain OPEN.

## L6 · Reproduction

Windows x86_64 MSVC, Rust 1.99.1. Use the project lock and retain the
build and platform identities in the exact CI evidence. With pinned
originals in target/kernels, run `cargo test --locked --all-features --test
pck_records --test pck_originals --test pck_constants --test mcp_stdio
--test kernel_numbers --test kernel_pool_exact --test pck_pool_updates_exact`.
Repeat against the packaged library and compare all tokens and words
to the independent host evidence before migration. Cross-platform
correspondence remains OPEN.

## L7 · Agent contract

Follow [MCP](../MCP.md) and the GeoCalc verification Skill. When
pck_constants_probe succeeds, match source_sha256, body, field,
token_sha256 and binary64 before interpreting the checked values.
No raw numeric tokens, paths or credentials in output. An invalid
winning field is an error. The web profile cannot run the probe.
lean_checked and certified remain false. No new scientific acceptance.
