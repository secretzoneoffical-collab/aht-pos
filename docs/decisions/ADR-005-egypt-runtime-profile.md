# ADR-005: Egypt runtime country profile

- Status: Implemented as the AHT POS Egypt application profile
- Date: 2026-12-08
- Scope: Application startup, company identity validation, administrative regions and tax data

## Decision

1. The production AHT POS Egypt application starts with `datapack::egyptian()`, loaded from `crates/pos-core/data/eg-datapack-2026.json`.
2. The legacy Algerian `BUNDLED_JSON` and `datapack::bundled()` remain available for compatibility and DZ regression tests; they are not the production Egypt startup profile.
3. Signed data-pack updates must match the active country code. Installed filenames are country-prefixed, and startup ignores packs belonging to a different country.
4. The Egypt pack uses EGP with two minor units, nine-digit business tax registration numbers, and the 27 governorates. The shared region field name `wilayas` is retained for serialized-schema compatibility; in the Egypt profile its entries represent governorates.
5. Company tax-registration validation reads the accepted digit lengths from the active country pack. Legacy NIS values are kept separate from Egypt's nine-digit business tax registration number.
6. Governorate validation checks the active pack's region codes rather than assuming the Algerian or Egyptian list length in shared business logic.
7. The current Egypt tax profile is an initial baseline, not a complete statutory tax configuration. The general VAT rate is 14%; 5% rates are scoped to qualifying production machinery/equipment and medical devices. The only schedule-tax row currently populated is the verified natural-gas fixed amount. No tax is automatically applied by the new schedule-tax schema.

## Release limitations

- The Egypt pack has not yet been signed with the production minisign private key.
- The full VAT exemption list, complete schedule-tax table and product classification, withholding tax, income tax, stamp-duty treatment, and ETA e-invoice integration remain outside this initial profile.
- Do not release or claim tax compliance until the remaining legal tables and calculations are verified and the complete CI suite passes.
