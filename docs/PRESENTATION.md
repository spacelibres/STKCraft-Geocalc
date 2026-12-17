# Visual identity and localization

GeoCalc uses the official spacelibre VI 1.5.34 palettes and monochrome SVG
masters pinned in `web/public/brand/provenance.json`. The requested STKCraft
albatross remains the application mark. Monochrome spacelibre masters retain
their original single ink, paths and mask geometry.

## User preferences

The workspace and API reference support 22 locales, light
and dark appearance, and six official palettes. Controls persist selections
under `stkcraft.presentation.v1`; `?lang=en` and `?lang=zh-CN` override the
stored locale. Invalid settings fall back to English, dark mode and the first
palette. Ordinary text uses Arial with CJK system fallbacks; scientific data
uses the existing monospace treatment. Decorative orbital paths remain behind
content. Narrow layouts, keyboard focus and reduced motion are supported.

Language selection applies to navigation, calculation-family descriptions,
examples, timeline controls, result explanations and API reference prose.
API identifiers and the original backend schema remain explicitly available
in English. Localized technical translation is pending native review; English
scientific contracts and original reference evidence remain authoritative.

## Scientific boundaries

- The React renderer translates presentation nodes without mutating the DOM.
- Input `value` properties, requests, code blocks, raw result cells and original
  CSV are preserved. Display preferences do not trigger a new calculation.
- Scientific numbers are not passed through locale formatting by the translator.
  Existing scene-distance rounding remains illustrative and separate from results.
- Theme changes affect interface roles, scene background and result vectors.
  Natural celestial-body colors and scientific positions retain their meanings.
- An English fallback is preferable to inventing a translation for an unknown
  native error. Reference traces are never translated or regenerated.

## Verification

```sh
node --test web/tests/presentation.test.mjs
npm run typecheck --prefix web
npm run build --prefix web
```

Tests cover translation completeness for all 24 geometry families and selectable
examples; raw-cell, code and input preservation; invalid stored preferences;
and text/contextual-color contrast on panels and backgrounds in all themes.
Python checks verify pinned SVG/palette hashes and the displayed engine version.
The strict source inventory includes maintained web files and excludes build
products and downloaded dependencies. Browser checks compare actual numeric
cells before and after language switching and inspect desktop/narrow layouts.

Screenshots in `docs/screenshots/vi` record the identified development version.
They demonstrate presentation, not complete numerical or NASA-kernel parity.

## Locale coverage

The language selector follows the [LEOPNT](https://leopnt.cn/) locale list
observed on 2026-12-18. The supported tags are
`zh-CN`, `zh-TW`, `en`, `ja`, `ko`, `es`, `fr`, `de`, `it`, `pt`, `ru`, `ar`, `fa`, `he`, `hi`, `id`, `nl`, `pl`, `th`, `tr`, `uk`, `vi`.

Use any listed tag in the URL, for example `?lang=ar` or `?lang=zh-TW`.
Arabic, Persian and Hebrew use right-to-left layouts. Code and raw data
retain their original order. Only the selected translation is loaded.
The additional catalogs use machine translation of public interface strings
and OpenCC for Traditional Chinese, with targeted terminology corrections.
Native technical review is pending. No user data is sent for translation.
