# VI, localization and webhook implementation plan

**Goal:** Apply the approved spacelibre VI to Time documentation and GeoCalc,
provide English and Simplified Chinese presentation, and verify GitHub delivery.

**Architecture:** Share reviewed, pinned VI assets and a small presentation
contract. React localization translates presentation nodes without changing
request values, raw result cells, code samples or numerical evidence. The Time
portal is static and links to authoritative Rust and language-interface guides.

**Constraints:** Preserve STKCraft albatross branding and all numerical contracts.
Keep source comments and release records English. Translation catalogs are the
explicit exception. Increment each repository patch version after verification.
No performance or FPGA work is included.

## Tasks

- [x] Add failing tests for locale selection, English fallback, numeric preservation
      and official palette contrast; implement pure presentation utilities.
- [x] Pin official VI source commit/assets; apply complete semantic theme roles,
      continuous decorative orbits, responsive controls and reduced-motion support.
- [x] Localize GeoCalc workspace, examples, result explanations and API reference.
      Preserve API identifiers, input values and raw output.
- [x] Add a responsive bilingual Time documentation portal with model boundaries,
      integration links and the same language/theme preferences.
- [x] Revise language policy and add translation/visual verification to CI.
- [x] Verify signed GitHub ping deliveries, receiver filtering, deployment queue,
      TLS enforcement and delivery health; document administration procedures.
- [x] Verify desktop/mobile, both languages and themes; retain screenshots.
- [ ] Synchronize versions, locks, changelogs, citations and release notes.
      Run all repository gates, commit, push, wait for CI, tag and verify registries.

## Verification record

Presentation tests cover all 24 calculation families and 28 examples, raw result preservation and all six palettes in both modes. Browser checks covered English/Chinese, desktop/mobile and the API reference without horizontal overflow. Signed GitHub pings returned HTTP 200; production rollout remains independently unverified. Release and registry verification is pending.
