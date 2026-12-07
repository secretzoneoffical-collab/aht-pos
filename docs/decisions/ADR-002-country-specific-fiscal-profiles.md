# ADR-002: Country-specific fiscal profiles

- Status: Accepted for the Egypt adaptation branch
- Date: 2026-12-08
- Scope: AHT POS country adaptation; preserve the existing DZBuild/Algeria behavior

## Context

The current regulatory pack is structurally country-shaped but semantically Algerian. It contains DZD currency, Algerian NIF lengths, TVA rates and codes, stamp-duty rules, IFU thresholds, zakat, regulated Algerian staples, Algerian mobile operators, G50 form boxes, and Algerian administrative regions.

The fiscal UI and reports also assume Algerian declarations. In particular, the fiscal page exposes a G50 helper and tax report catalog entries for G50, IFU turnover, G9 suppliers, and related Algerian statements. The G50 implementation expects Algerian 9%/19% blocks and stamp duty.

Changing only the VAT percentages or replacing the data-pack JSON would leave these legal assumptions active and could produce misleading Egyptian reports.

## Decision

1. Keep generic commercial calculations country-neutral: document totals, sales and purchase registers, tax amounts captured on document lines, and VAT-by-rate aggregation should remain reusable.
2. Treat regulatory configuration and statutory declarations as country-specific capabilities. A country's pack must identify its country and explicitly declare which statutory forms/reports and regulatory features it supports.
3. Do not expose Algerian statutory declarations (G50, IFU, G9, Algerian stamp-duty statement, Algerian regulated-price controls, and Algerian zakat rules) as Egyptian compliance features.
4. Do not substitute Egyptian rates into the Algerian G50 form. Egyptian VAT setup must support standard VAT, zero-rated/exempt treatment, and schedule-tax rules where applicable; the latter may be percentage-based or fixed per unit.
5. Model country-specific declarations separately from the generic report engine. Egypt-specific returns are enabled only after their fields, calculation rules, legal references, and tests have been reviewed against current Egyptian Tax Authority material.
6. Preserve the existing Algeria pack and its tests unchanged as the regression baseline. Introduce Egypt as a separate pack/profile rather than mutating the Algeria dataset in place.
7. Until Egypt-specific statutory declarations are implemented and verified, generic operational reports may remain available, but Algerian statutory forms must not be presented as Egyptian forms.

## Implementation sequence

1. Add explicit country identity and fiscal capability metadata to the pack schema, with backward-compatible deserialization for existing signed/installed packs.
2. Split statutory report registration from generic commercial/tax registers; filter the UI and backend report catalog using the active country's capabilities.
3. Extend the tax model to represent VAT treatment and schedule taxes (percentage and fixed-per-unit) without hardcoding country law into generic sale calculations.
4. Add a separate Egypt data pack after legal values and product/category mappings are verified.
5. Implement Egypt-specific statutory reports and forms only after their official layouts and calculation rules are confirmed.
6. Add regression tests proving the Algeria pack and Algerian report outputs remain unchanged, and tests proving Egypt cannot invoke Algeria-only forms.
7. Run Rust tests, frontend typecheck/tests, and production build before declaring the adaptation ready.

## Explicit non-goals

- Do not change existing sales, stock, payment, or document workflows merely to rename the country.
- Do not claim that a generic VAT report is an Egyptian tax return.
- Do not infer Egyptian schedule-tax treatment from the standard 14% VAT rate.
- Do not delete Algerian source data or legal references from the repository.
