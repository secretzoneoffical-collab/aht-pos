# ADR-004: Country schedule-tax data model

- Status: Accepted for schema implementation
- Date: 2026-12-08
- Scope: Shared POS core and country regulatory data packs

## Context

VAT is not the only indirect tax a country may require. Schedule taxes may be calculated as a percentage or as a fixed amount per physical unit. They must not be conflated with VAT rates or with Algeria-only regulatory fields.

## Decision

1. Add a country-pack `scheduleTaxes` collection with backward-compatible empty default.
2. Each rule has a stable code, localized names, calculation kind, applicability keys, effective date range, and legal source.
3. Percentage rules store a basis-point rate only.
4. Fixed-per-unit rules store a positive money amount and a stable unit code only.
5. Validate unique codes, non-empty localized names and source, applicability, valid ISO dates, ordered effective dates, and mutually exclusive calculation fields.
6. Keep schedule taxes separate from VAT and existing Algerian stamp-duty, IFU, Zakat, regulated-price, and G50 structures.
7. Do not automatically apply schedule taxes to invoices in this change. Invoice calculation requires a separate design for product classification, inclusive/exclusive pricing, exemptions, returns, rounding, and reporting.
8. Do not populate Egypt legal rates or product mappings until the applicable official legislation and effective dates are verified.

## Consequences

- Legacy data packs deserialize with an empty schedule-tax list.
- Country packs can represent both percentage and fixed-per-unit schedule taxes without country-specific hard-coded logic in the shared core.
- The current change is configuration/schema support only; it does not claim tax compliance or change invoice totals.
