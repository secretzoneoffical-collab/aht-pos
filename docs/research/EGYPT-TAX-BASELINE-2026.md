# Egypt tax baseline for AHT POS

- Research date: 2026-12-08
- Status: Official-source baseline; not a complete tax pack and not legal or accounting advice
- Primary authority: Egyptian Tax Authority (ETA)

## Verified VAT position

### Law 149/2026

The ETA's VAT laws page lists Law 149/2026 as an amendment to VAT Law 67/2016 and also lists the August 2026 corrigendum concerning Laws 149, 150 and 151.

The official Gazette copy of Law 149/2026 does **not** reduce the general VAT rate to 13%. Article 3 retains 14% as the general rate from financial year 2017/2018 onward. The 13% wording in the article refers only to financial year 2016/2017.
- The general VAT rate therefore remains 14% under this amendment.
- A 5% rate applies to machinery, equipment and medical devices used for production / provision of service, subject to the statutory exceptions for buses and passenger cars. The amendment clarifies the treatment of medical devices; do not treat 5% as a general reduced rate for ordinary goods.
- A new schedule-tax item 17 imposes EGP 20 per 1,000 cubic feet of natural gas.
- The law removes schedule-table item 9 and removes exemption-list items 18 and 48.
- The law was published on 28 July 2026 and takes effect the following day: 29 July 2026.

The August 8, 2026 corrigendum must be read alongside the published law before finalizing the affected machinery/equipment provisions.

## Tax registration number format

ETA-issued forms show a nine-digit tax registration number field, including the 2021 unified tax-procedures forms and the ETA payroll calculation guide. This is a strong basis for the Egyptian business TRN length, but the production validator should still distinguish business TRN from personal national ID and any other identifiers rather than treating them as interchangeable.

## Verified schedule-tax examples

### Law 157/2025

The official ETA-hosted Gazette PDF amends the attached schedule-tax table. It demonstrates why the model cannot assume every schedule tax is percentage-based:
- Commercial signs connected to customers: percentage of the relevant value.
- Certain alcoholic beverages: fixed EGP amounts per hectolitre, tiered by alcohol percentage.
- Crude petroleum: 10% of value.
- Cigarette provisions combine percentage and per-pack elements and contain special price/annual adjustment rules.

The law also provides an annual adjustment rule for specified table-tax items. Do not treat the figures in the original 2025 table as timeless constants; the applicable annual adjustment and later amendments must be applied for the transaction date.

## Stamp duty boundary

Law 153/2026 amends Stamp Duty Law 111/1980 for transactions in securities listed on the Egyptian Exchange. It sets rates borne by buyer and seller and has a special same-day trading treatment. This is not a general stamp duty on ordinary retail POS receipts, so it must not be copied into the Algeria stamp-duty model or applied to ordinary sales.

## Engineering decisions

1. Keep VAT rates and schedule taxes as separate concepts.
2. Support percentage and fixed-per-unit schedule taxes, with a unit code, applicability key, legal source, and effective dates.
3. Treat the 13% standard VAT rate as effective from 2026-07-29 onward; do not backdate it to earlier transactions.
4. Treat the 5% machinery/medical-equipment rate as a narrowly scoped legal treatment, not a general reduced rate for arbitrary inventory. Keep it out of the generic selectable POS rate list until product eligibility classification and enforcement are implemented.
5. Do not apply schedule taxes automatically until product classification, tax base, VAT interaction, tax-inclusive/exclusive pricing, returns, exemptions, rounding, and reporting are designed.
6. Do not publish an Egypt production pack until the complete current schedule table, corrigenda, classification mapping, and current effective dates have been verified.
7. Do not configure Law 153/2026 as a general retail stamp duty.

## Official sources

- ETA, VAT laws and amendments: https://www.eta.gov.eg/ar/content/qwanyn-aldrybt-ly-alqymt-almdaft
- Law 149/2026 (official ETA PDF): https://eta.gov.eg/sites/default/files/2026-08/law.no_.149.of_.2026.pdf
- Corrigendum for Laws 149, 150 and 151/2026 (official ETA PDF): https://eta.gov.eg/sites/default/files/2026-08/law.no_.149.150.151.of_.2026.retractation.pdf
- Law 157/2025 (official ETA PDF): https://eta.gov.eg/sites/default/files/2025-07/vat-law_no.157.of_.2025.pdf
- Law 153/2026 (official ETA PDF): https://portal.eta.gov.eg/sites/default/files/2026-08/law.no_.153.of_.2026.pdf
- VAT Law 67/2016, including Article 10(10) on the tax base for schedule-tax goods/services (official ETA PDF): https://portal.eta.gov.eg/sites/default/files/2024-03/vat-law_no.67-2016.pdf
- ETA unified tax procedures form showing the 9-digit tax registration number field: https://eta.gov.eg/sites/default/files/2024-03/law_no.286-2021.pdf
- ETA payroll calculation guide (2026) specifying 9 digits for the employer's tax registration number in the relevant workflow: https://www.eta.gov.eg/sites/default/files/2026-01/uptcp_submitting_payroll_claculation_form_guide_v_1.7_highlights.pdf
- ETA e-invoice tax type codes (T1 VAT, T2 schedule percentage, T3 schedule fixed amount, and other types): https://sdk.preprod.invoicing.eta.gov.eg/codes/tax-types/
