# ADR-003: Separate shared POS data from country regulatory profiles

- Status: Accepted for implementation
- Date: 2026-12-08
- Branch: `aht-pos/egypt-branding-country`
- Related: ADR-002-country-specific-fiscal-profiles.md

## Context

The current `Pack` schema mixes reusable POS configuration with Algerian statutory rules. Every pack is required to provide `stampDuty`, `ifu`, `zakat`, `regulated`, `mobileOperators`, and `fiscal.g50`. Validation also assumes these features exist for every country. This prevents a truthful Egyptian pack and risks silently applying Algerian rules to Egyptian businesses.

The current G50 implementation consumes the Algeria-specific VAT blocks (9% and 19%), stamp-duty statement, cash VAT-deduction limit, and G50 form boxes. The timbre calculation interprets the Algeria-specific exempt-tender list. These are domain behaviors, not generic VAT configuration.

## Decision

1. Keep shared POS configuration country-neutral:
   - country identity, version and validity;
   - currency and formatting;
   - VAT/tax rate catalog and effective dates;
   - administrative regions;
   - scale barcode layouts only when supplied by a country or hardware profile.

2. Move statutory rules into explicit country extensions/capabilities. An extension is present only when that country actually supports the feature. Initial capability boundaries:
   - Algeria: G50, Algerian stamp duty, IFU, zakat, regulated-price ceilings, Algerian mobile operators and Algeria-specific deductible-VAT cash limit.
   - Egypt: VAT and schedule-tax configuration, plus Egyptian declarations only after their legal scope, calculations, forms and current amendments are verified.
   - A missing capability means “not configured/not supported”; it must never be interpreted as a zero tax or as permission to reuse another country's rule.

3. Preserve legacy signed Algerian datapacks. Deserializing a legacy pack with no country identity continues to default to `DZ`. During migration, legacy top-level Algerian fields may be accepted as a compatibility input, but new country packs must use explicit country identity and must not be forced to populate Algerian fields.

4. Gate both UI and backend commands by country capability. Hiding a tab is not a security or correctness boundary. Direct command execution and exports must reject unsupported country-specific declarations with a stable translated error.

5. Keep generic reports (sales register, purchase register and VAT by rate) country-neutral. Do not relabel Algerian statutory reports as Egyptian reports.

6. Model Egyptian schedule taxes separately from ordinary VAT rates. A schedule-tax entry must be able to represent either a percentage or a fixed amount per declared unit, with a legal source, effective period, applicability and calculation basis. Do not assume that 14% VAT applies to every supply, and do not ship an Egyptian tax profile until its rates and scope are checked against the latest official legislation.

## Implementation sequence

1. Introduce typed optional country extensions and capability queries without changing existing Algeria behavior.
2. Add deserialization/validation tests proving that the bundled DZ pack and old signed DZ JSON still load unchanged, while a minimal EG pack can load without Algeria-only fields.
3. Migrate Algeria consumers (G50, stamp duty, IFU, zakat, regulated goods and mobile top-ups) to request their explicit capability and fail closed if absent.
4. Update command catalogues and UI visibility to use capabilities rather than scattered country-code checks where practical.
5. Add the Egypt administrative-region and currency profile, then add verified Egyptian VAT and schedule-tax rules as a separate pack.
6. Run Rust tests, frontend tests, formatting, type generation and production build; review the generated bindings and migration compatibility before merging.

## Non-goals

- No attempt to implement Egyptian income-tax returns, e-invoicing, payroll tax, withholding tax or statutory reports based on assumptions.
- No conversion of the Algerian pack into an Egyptian pack by replacing currency, phone formats or VAT percentages.
- No removal or alteration of the existing Algeria pack's signed regulatory values.

## Acceptance criteria

- Existing DZ pack behavior and report output remain unchanged.
- Legacy DZ packs without `countryCode` still deserialize as DZ.
- A valid EG pack can omit all Algeria-only rules.
- No Algeria-only calculation or report can run under EG.
- Generic VAT-by-rate and commercial reports remain available.
- Schedule taxes can represent both percentage-based and fixed-per-unit rules without corrupting ordinary VAT totals.
- Tests cover missing capability, wrong-country capability, and legacy pack compatibility.
