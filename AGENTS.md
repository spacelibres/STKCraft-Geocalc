# Project rules

## Scope and language

Implement NASA NAIF/SPICE WebGeocalc computational behavior and the requested GeoCalc web workspace. NASA HTTP protocol compatibility and complete numerical parity remain unverified. Time is owned by STKCraft-time; do not edit that repository when only a handoff is authorized.

Code comments, scientific contracts, examples, Agent Skills, changelogs and commit messages remain English. User-facing translation catalogs and localization tests may contain translated text. Preserve API identifiers, raw result values, numerical serialization and original evidence; localization must not alter calculation requests. Original external captures are evidence, not editable numerical expectations.

For visual work use C:/Users/stone/.codex/skills/spacelibre-vi/SKILL.md and its approved source at https://github.com/spacelibres/vi. Backend/plain-text work does not require graphic changes.

## Implementation language

GeoCalc is a directly reusable Rust library. Write new code, tests and
verification tools in Rust. Do not introduce Python or other languages.
Only code strictly necessary for WASM integration is exempt. Keep offline
reference dependencies out of the public library dependency graph.

## Organization and precision

Keep modules in the responsibility groups documented in docs/ARCHITECTURE.md. Preserve root public APIs. No unrounded numerical mismatch is accepted through a tolerance, output exclusion, input adjustment or approximation.

Add an independent native regression before a numerical repair. Match kernel bytes/load order and preserve all output fields, flags, ordering and errors. Keep position-only and full-state paths distinct.

## Mandatory scientific verification

Apply this policy to every algorithm, including shared primitives, kernel
interpolation, time interfaces, numerical profiles and AI-facing adapters.
Follow [the execution plan](docs/science/PLAN.md#scientific-verification-program)
and [operation register](docs/science/operations.csv). The same evidence
standard applies to work proposed by a person or an AI agent.

Before implementation, identify affected operations and dependencies, define
the domain, obtain primary references and freeze independent counterexamples.
For each new or changed algorithm, submit an English record using the
[review template](docs/science/REVIEW.md). Update it in the same commit.
Every algorithm requires all seven checks before scientific acceptance.

1. **L1 Provenance.** Identify the algorithm, source revision, primary
   publication, equations and applicable project implementations.
2. **L2 Mathematics.** Require a reproducible Lean 4 + mathlib4 proof of the
   relevant mathematical contract in the external STKCraft formal project.
   Record assumptions, theorem names, dependency revisions and axiom audit.
   Keep Lean outside the Rust library and its build dependencies.
3. **L3 Implementation.** Trace the proof to Rust operations, branches,
   data representations and errors. Review the correspondence independently.
4. **L4 Numerical safety.** Bound rounding and conditioning. Test finite
   limits, cancellation, signed zero, overflow, underflow and singularities.
5. **L5 Independent comparison.** Reproduce the specified NAIF and WGC
   cases with matched inputs. Document independent models and differences.
6. **L6 Engineering.** Replay pinned data, adverse cases, endpoint and
   regression tests across supported builds and platforms.
7. **L7 AI reporting.** Keep MCP, Skills and documentation aligned with
   evidence, scope, units, limitations and unresolved failures.

Missing evidence is OPEN. A counterexample is FAIL for its affected domain.
Both block certification. Preserve failing inputs even when CSPICE agrees.
Never substitute a paper, a real-number identity, matching output bits or
a display match for another level. Reopen dependent claims when assumptions,
code, kernels, toolchains or profiles change. Report unresolved scope in
release notes. A maintenance release carries no new scientific certification.

## Every commit

- Increment the patch version by one for each verified update; synchronize Cargo.toml, Cargo.lock, CHANGELOG.md, CITATION.cff and release notes.
- Use Semantic Versioning. A breaking API change during 0.x requires a minor bump and an explicit migration note. An explicitly requested feature/minor release may also use a minor bump.
- Use dated headings such as ## [0.1.6] - 2026-11-11 with Added, Changed, Fixed, Removed, Deprecated or Security sections. Do not use Unreleased.
- Run the strict gate, all-feature/MCP tests, MSRV, rustdoc and package dry-run before publication. Missing data and skipped tests fail acceptance.
- Commit with Release X.Y.Z. Write a concise English body only when useful.
- Keep the working tree clean when reporting completion.

## Publishing

When publication is requested, push the verified commit to main, wait for CI, then create/push an annotated vX.Y.Z tag. Verify release binaries/checksums, crates.io and docs.rs separately. A missing registry credential is a blocker, not a successful skipped publication.

Never commit credentials. Do not rewrite published versions or tags. Keep complete parity false while docs/STRICT_REMAINING_GAPS.md contains open scope.
