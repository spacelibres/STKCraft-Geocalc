# Algorithm review record

Copy this template into docs/science with a stable algorithm ID. Use one
record per algorithm and domain. Link all affected operations, including
indirect callers. Keep prior revisions and raw captures immutable.

| Level | Required evidence | Initial decision |
| --- | --- | --- |
| L1 | Algorithm and variant, Rust symbol and revision, definitions, units, frames, time scales, domain and exclusions. Cite authors, title, year, DOI or stable URL, equation or section, project version and source location. Explain convention differences. Mark missing sources explicitly. | OPEN |
| L2 | Formal repository commit and file, Lean and mathlib lock, theorem names, hypotheses, conclusion, proof command, log and axiom report. Reject placeholders, unreviewed axioms and circular assumptions. State what remains outside the proof. | OPEN |
| L3 | Equation-to-code table including branch guards, signs, indexing, scaling, iteration order, input validation, failure states and conversions. Identify unverified correspondence and compiler assumptions. | OPEN |
| L4 | Conditioning and error analysis, precision and rounding mode, independent high-precision controls, finite limits, subnormals, degeneracies, nonfinite handling and adversarial vectors. Separate analytical bounds from exact parity tests. | OPEN |
| L5 | Reference versions, raw requests, kernel hashes and load order, native cells and error codes, WGC display cells, independent model checks, first divergence and every unresolved discrepancy. | OPEN |
| L6 | Commands, platform and CPU, compiler, dependency lock, binary hash, numerical profile, test counts, CI artifacts, failed and skipped cases, mission data and boundary coverage. | OPEN |
| L7 | MCP schema and request, Skill instructions, units, profile, evidence identifiers, domain, uncertainty and failure behavior. Verify that missing or failed evidence cannot produce a certified answer. | OPEN |

For independent comparisons select a relevant implementation and justify
the match. Consider GMAT or Orekit for orbit propagation and frames, and
SOFA for applicable time and Earth orientation models. Identify common
dependencies. Shared CSPICE output does not constitute two independent
algorithms. If models differ, report the differences before comparing.

Record the implementer, independent reviewer, dates, scope, seven decisions,
dependency IDs, residual risks, blockers, next test and superseded records.
Retain exact failing inputs, expected and actual values, the first differing
bit or error and a minimal replay command. Sign off only the reviewed domain.
