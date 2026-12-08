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
7. The current Egypt tax profile is an initial baseline, not a complete statutory tax configuration. Only the 14% general VAT rate is exposed as a selectable POS rate. The 5% machinery/equipment and medical-device treatments are documented but intentionally withheld from the generic rate list until product eligibility classification and enforcement exist. The only schedule-tax row currently populated is the verified natural-gas fixed amount. No schedule tax is automatically applied by the new schema.
8. Chifa/CNAS reference-list import and lookup are Algeria-only capabilities. They are hidden from Egypt product screens and rejected by backend commands, while the general pharmacy module and controlled-medicine register remain available.

## Release limitations

- The Egypt pack has not yet been signed with the production minisign private key.
- The full VAT exemption list, complete schedule-tax table and product classification, withholding tax, income tax, stamp-duty treatment, and ETA e-invoice integration remain outside this initial profile.
- Do not release or claim tax compliance until the remaining legal tables and calculations are verified and the complete CI suite passes.
