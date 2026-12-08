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
5. For Egyptian ETA e-invoicing, percentage schedule tax maps to tax type T2 and fixed-amount schedule tax maps to T3; this mapping is explicit data and validated when present.
6. Validate unique codes, non-empty localized names and source, applicability, valid ISO dates, ordered effective dates, and mutually exclusive calculation fields.
7. Keep schedule taxes separate from VAT and existing Algerian stamp-duty, IFU, Zakat, regulated-price, and G50 structures.
8. Do not automatically apply schedule taxes to invoices in this change. Invoice calculation requires a separate design for product classification, inclusive/exclusive pricing, exemptions, returns, rounding, and reporting.
9. Populate country values only after the applicable official legislation and effective dates are verified.

## Consequences

- Legacy data packs deserialize with an empty schedule-tax list.
- Country packs can represent both percentage and fixed-per-unit schedule taxes without country-specific hard-coded logic in the shared core.
- The current change is configuration/schema support only; it does not claim tax compliance or change invoice totals.

## Egypt VAT scoping

VAT rates also support optional applicability keys and effective dates. This is required to represent Egypt's 14% general VAT rate separately from the narrowly scoped 5% treatment for qualifying production machinery/equipment and medical devices. The schema does not itself determine product eligibility; classification and legal validation remain a separate requirement.

## ETA e-invoice reference

The ETA e-invoice tax-type catalogue distinguishes T1 (VAT), T2 (schedule tax percentage), and T3 (schedule tax fixed amount), alongside withholding and other fees. The schedule-tax model carries optional `etaTaxTypeCode` and rejects a T2/T3 code that conflicts with the calculation kind. Source: https://sdk.preprod.invoicing.eta.gov.eg/codes/tax-types/
