//! Country regulatory data pack: shared currency, VAT, schedule taxes and administrative regions,
//! plus optional country-specific rules. Algeria-only fiscal and commercial rules remain available
//! through legacy-compatible defaults and are validated only for DZ packs.

use crate::error::AppError;
use crate::money::{BP_SCALE, Money};
use serde::{Deserialize, Serialize};
use specta::Type;
use std::collections::BTreeMap;

/// Legacy Algerian pack kept for signed-pack compatibility and DZ regression tests.
pub const BUNDLED_JSON: &str = include_str!("../data/dz-datapack-2026.json");
/// Initial Egypt country profile, available for validation and the country-pack release pipeline.
pub const EGYPT_JSON: &str = include_str!("../data/eg-datapack-2026.json");

fn default_country_code() -> String {
    "DZ".into()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Pack {
    pub id: String,
    /// ISO 3166-1 alpha-2 country code. Legacy signed Algerian packs default to DZ.
    #[serde(default = "default_country_code")]
    pub country_code: String,
    pub version: u32,
    pub valid_from: String,
    pub notes: Vec<String>,
    pub currency: Currency,
    /// Accepted country-specific tax registration number digit counts.
    pub nif_lengths: Vec<u32>,
    pub vat: Vat,
    /// Country-specific schedule taxes, kept separate from VAT and not automatically applied.
    #[serde(default)]
    pub schedule_taxes: Vec<ScheduleTax>,
    /// Algeria-only rules. Defaults let other countries omit them; consumers must check country capability.
    #[serde(default)]
    pub stamp_duty: StampDuty,
    #[serde(default)]
    pub ifu: Ifu,
    #[serde(default)]
    pub zakat: Zakat,
    /// Legal consumer price ceilings of subsidised staples (Algeria profile).
    #[serde(default)]
    pub regulated: Regulated,
    /// Algeria-specific mobile operators and number prefixes.
    #[serde(default)]
    pub mobile_operators: Vec<MobileOperator>,
    /// Algeria-specific fiscal declarations and thresholds.
    #[serde(default)]
    pub fiscal: Fiscal,
    pub wilayas: Vec<Wilaya>,
    /// EAN-13 weight/price layouts of the restricted range 2x (spec §8, HW-030).
    #[serde(default)]
    pub scale_barcodes: ScaleBarcodes,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Currency {
    pub code: String,
    pub minor_units: u32,
    pub symbol_ar: String,
    pub symbol_fr: String,
    pub symbol_en: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Vat {
    pub rates: Vec<VatRate>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct VatRate {
    pub code: String,
    pub rate_bp: i32,
    pub name_ar: String,
    pub name_fr: String,
    pub name_en: String,
    pub source: String,
    /// Optional product or service classification keys. Empty means no narrower scope is
    /// declared by this data pack; consumers must not infer statutory eligibility from labels.
    #[serde(default)]
    pub applies_to: Vec<String>,
    /// Optional inclusive ISO-8601 effective dates for time-bounded rates.
    #[serde(default)]
    pub effective_from: Option<String>,
    #[serde(default)]
    pub effective_until: Option<String>,
}

/// A non-VAT statutory tax from a country's schedule-tax table. This is configuration only:
/// invoice calculation must explicitly opt in after product classification and tax-inclusive
/// pricing semantics are defined.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleTax {
    pub code: String,
    pub name_ar: String,
    pub name_fr: String,
    pub name_en: String,
    pub calculation: ScheduleTaxCalculation,
    /// Egyptian ETA e-invoice tax type: T2 for percentage or T3 for fixed-amount schedule tax.
    #[serde(default)]
    pub eta_tax_type_code: Option<String>,
    /// Basis points when calculation is Percentage (e.g. 1000 = 10%).
    pub rate_bp: Option<i32>,
    /// Money per unit when calculation is FixedPerUnit.
    pub amount_per_unit: Option<Money>,
    /// Stable unit code (e.g. kg, litre, piece) for FixedPerUnit.
    pub unit_code: Option<String>,
    /// Product/category classification keys to which this rule may apply.
    pub applies_to: Vec<String>,
    /// Inclusive ISO-8601 effective dates.
    pub effective_from: String,
    pub effective_until: Option<String>,
    /// Official legal source identifier or URL.
    pub source: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum ScheduleTaxCalculation {
    Percentage,
    FixedPerUnit,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct StampDuty {
    pub exempt_up_to: Money,
    pub tranche: Money,
    pub minimum: Money,
    pub brackets: Vec<StampBracket>,
    pub progressive: bool,
    pub exempt_tenders: Vec<String>,
    pub source: String,
}

impl Default for StampDuty {
    fn default() -> Self {
        Self {
            exempt_up_to: Money::ZERO,
            tranche: Money::ZERO,
            minimum: Money::ZERO,
            brackets: Vec::new(),
            progressive: false,
            exempt_tenders: Vec::new(),
            source: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct StampBracket {
    /// Upper bound of the whole cash amount, inclusive; `None` for the last bracket.
    pub up_to: Option<Money>,
    pub per_tranche: Money,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Ifu {
    pub threshold: Money,
    pub auto_entrepreneur_threshold: Money,
    pub goods_rate_bp: i32,
    pub services_rate_bp: i32,
    pub auto_entrepreneur_rate_bp: i32,
    pub minimum: Money,
    pub auto_entrepreneur_minimum: Money,
    pub source: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Zakat {
    /// Kept so that signed packs (which still carry it) read and verify as before; the zakat
    /// calculation no longer uses it. The shop enters the nisab of the year itself
    /// (`zakat.nisab`).
    pub nisab: Money,
    pub hijri_year: u32,
    /// The zakat rate on trade goods, basis points (250 = 2.5 %).
    pub rate_bp: i32,
    pub source: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Regulated {
    pub source: String,
    pub items: Vec<RegulatedItem>,
}

/// A regulated staple (PRC-012): its legal consumer ceiling TTC and, for semolina, the retail
/// margin the decree allows. `unit` is the M1a unit code the ceiling is per (`pc` or `kg`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RegulatedItem {
    pub code: String,
    pub name_ar: String,
    pub name_fr: String,
    pub name_en: String,
    pub unit: String,
    pub ceiling: Money,
    pub retail_margin: Option<Money>,
    pub tax_code: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MobileOperator {
    pub code: String,
    pub name_ar: String,
    pub name_fr: String,
    pub name_en: String,
    /// Leading digits of the operator's 10-digit national numbers (`06` for Mobilis).
    pub prefixes: Vec<String>,
}

impl Default for Ifu {
    fn default() -> Self {
        Self {
            threshold: Money::ZERO,
            auto_entrepreneur_threshold: Money::ZERO,
            goods_rate_bp: 0,
            services_rate_bp: 0,
            auto_entrepreneur_rate_bp: 0,
            minimum: Money::ZERO,
            auto_entrepreneur_minimum: Money::ZERO,
            source: String::new(),
        }
    }
}

impl Default for Zakat {
    fn default() -> Self {
        Self { nisab: Money::ZERO, hijri_year: 0, rate_bp: 0, source: String::new() }
    }
}

impl Default for Regulated {
    fn default() -> Self {
        Self {
            source: String::new(),
            items: Vec::new(),
        }
    }
}

/// The G50 lines the helper fills, by key (their boxes come from the pack).
pub const G50_KEYS: [&str; 13] = [
    "caHt9",
    "exempt9",
    "taxable9",
    "tva9",
    "caHt19",
    "exempt19",
    "taxable19",
    "tva19",
    "caHtTotal",
    "exemptTotal",
    "taxableTotal",
    "tvaTotal",
    "stampDuty",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct G50Form {
    pub form: String,
    /// Line key (`G50_KEYS`) → box printed on the form (`"caHt9"` → `"1"`).
    pub boxes: BTreeMap<String, String>,
    /// The block (`"9"` or `"19"`) that receives exempt turnover (TAX-009).
    pub exempt_block: String,
    pub source: String,
}

/// Fiscal thresholds and forms (M3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Fiscal {
    pub g50: G50Form,
    /// CTCA art. 30: the TVA of a purchase invoice above this TTC amount paid in cash is not
    /// deductible (TAX-013).
    pub cash_deduction_limit: Money,
    /// CPF art. 64: years the books and vouchers are kept (the app never deletes them anyway).
    pub retention_years: u32,
    pub source: String,
}

impl Default for Fiscal {
    fn default() -> Self {
        Self {
            g50: G50Form {
                form: String::new(),
                boxes: BTreeMap::new(),
                exempt_block: String::new(),
                source: String::new(),
            },
            cash_deduction_limit: Money::ZERO,
            retention_years: 0,
            source: String::new(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ScaleBarcodes {
    pub source: String,
    pub default_layouts: Vec<crate::catalog::scale_codes::ScaleBarcodeLayout>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Wilaya {
    pub code: String,
    pub name_ar: String,
    pub name_fr: String,
    pub name_en: String,
    pub since: u32,
    pub split_from: Option<String>,
}

fn invalid(what: &str) -> AppError {
    tracing::error!(what, "regulatory data pack is invalid");
    AppError::conflict("datapack_invalid")
}

impl Pack {
    /// Structural checks only, so that a new Loi de Finances needs a new JSON file and no code:
    /// 1-99 administrative regions with sequential codes and three names, at least one VAT rate with
    /// unique codes, every rate within 0-100 %, valid schedule-tax rules with effective dates and
    /// exclusive percentage/fixed-unit fields, positive timbre amounts, ascending timbre
    /// brackets that end with an open one, at least one NIF length, a box for every G50 line
    /// (`G50_KEYS`) and an exempt block of "9" or "19", a positive cash deduction limit and at
    /// least 10 years of retention, valid scale barcode layouts with distinct prefixes, regulated
    /// staples with unique codes, three names, a positive ceiling, a unit of `pc` or `kg` and a
    /// known tax code, mobile operators with unique codes and prefixes of 2-4 digits, a zakat
    /// rate within 0.01-100 % and a positive nisab. The 2026 values themselves are pinned by the
    /// tests below, not here.
    pub fn validate(&self) -> Result<(), AppError> {
        if self.country_code.len() != 2
            || !self.country_code.bytes().all(|b| b.is_ascii_uppercase())
        {
            return Err(invalid("country code"));
        }
        if !(1..=99).contains(&self.wilayas.len()) {
            return Err(invalid("wilaya count"));
        }
        if self.nif_lengths.is_empty() || self.nif_lengths.contains(&0) {
            return Err(invalid("nif lengths"));
        }
        for (index, w) in self.wilayas.iter().enumerate() {
            if w.code != format!("{:02}", index + 1)
                || w.name_ar.is_empty()
                || w.name_fr.is_empty()
                || w.name_en.is_empty()
            {
                return Err(invalid("wilaya entry"));
            }
        }
        let mut codes = std::collections::BTreeSet::new();
        if self.vat.rates.is_empty()
            || !self.vat.rates.iter().all(|r| {
                let start = r
                    .effective_from
                    .as_deref()
                    .map(|date| chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d"));
                let end = r
                    .effective_until
                    .as_deref()
                    .map(|date| chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d"));
                let dates_valid = match (start, end) {
                    (None, None) => true,
                    (Some(Ok(_)), None) => true,
                    (Some(Ok(start)), Some(Ok(end))) => end >= start,
                    _ => false,
                };
                let mut applicability = std::collections::BTreeSet::new();
                !r.code.is_empty()
                    && (0..=BP_SCALE).contains(&i64::from(r.rate_bp))
                    && r.applies_to.iter().all(|key| {
                        !key.trim().is_empty() && applicability.insert(key.as_str())
                    })
                    && dates_valid
                    && codes.insert(r.code.as_str())
            })
        {
            return Err(invalid("vat rates"));
        }
        if self.is_algerian() {
            let ifu = &self.ifu;
            let mut rates = self.vat.rates.iter().map(|r| r.rate_bp).chain([
                ifu.goods_rate_bp,
                ifu.services_rate_bp,
                ifu.auto_entrepreneur_rate_bp,
            ]);
            if rates.any(|bp| !(0..=BP_SCALE).contains(&i64::from(bp))) {
                return Err(invalid("rate out of range"));
            }
            let stamp = &self.stamp_duty;
            if stamp.exempt_up_to < Money::ZERO
                || stamp.tranche <= Money::ZERO
                || stamp.minimum < Money::ZERO
                || stamp.brackets.iter().any(|b| b.per_tranche <= Money::ZERO)
            {
                return Err(invalid("stamp duty amounts"));
            }
            let brackets = &stamp.brackets;
            if brackets.is_empty() {
                return Err(invalid("stamp duty brackets"));
            }
            let mut floor = stamp.exempt_up_to;
            for (index, bracket) in brackets.iter().enumerate() {
                let last = index + 1 == brackets.len();
                match bracket.up_to {
                    Some(up_to) if !last && up_to > floor => floor = up_to,
                    None if last => {}
                    _ => return Err(invalid("stamp duty brackets")),
                }
            }
            let fiscal = &self.fiscal;
            if G50_KEYS
                .iter()
                .any(|k| fiscal.g50.boxes.get(*k).is_none_or(|b| b.trim().is_empty()))
                || !matches!(fiscal.g50.exempt_block.as_str(), "9" | "19")
            {
                return Err(invalid("g50 form"));
            }
            if !fiscal.cash_deduction_limit.is_positive() || fiscal.retention_years < 10 {
                return Err(invalid("fiscal thresholds"));
            }

        } else if self.stamp_duty != StampDuty::default()
            || self.ifu != Ifu::default()
            || self.zakat != Zakat::default()
            || self.regulated != Regulated::default()
            || !self.mobile_operators.is_empty()
            || self.fiscal != Fiscal::default()
        {
            return Err(invalid("foreign country contains algerian rules"));
        }
        let mut schedule_codes = std::collections::BTreeSet::new();
        for tax in &self.schedule_taxes {
            let mut applicability = std::collections::BTreeSet::new();
            let start_date =
                chrono::NaiveDate::parse_from_str(&tax.effective_from, "%Y-%m-%d").ok();
            let end_date = tax.effective_until.as_deref().map(|date| {
                chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d")
            });
            let date_range_valid = match (start_date, end_date) {
                (Some(_), None) => true,
                (Some(start), Some(Ok(end))) => end >= start,
                _ => false,
            };
            let calculation_valid = match tax.calculation {
                ScheduleTaxCalculation::Percentage => {
                    matches!(tax.rate_bp, Some(rate) if (1..=BP_SCALE as i32).contains(&rate))
                        && tax.amount_per_unit.is_none()
                        && tax.unit_code.is_none()
                        && tax.eta_tax_type_code.as_deref().is_none_or(|code| code == "T2")
                }
                ScheduleTaxCalculation::FixedPerUnit => {
                    tax.rate_bp.is_none()
                        && matches!(tax.amount_per_unit, Some(amount) if amount.is_positive())
                        && tax.unit_code.as_deref().is_some_and(|unit| !unit.trim().is_empty())
                        && tax.eta_tax_type_code.as_deref().is_none_or(|code| code == "T3")
                }
            };
            if tax.code.trim().is_empty()
                || !schedule_codes.insert(tax.code.as_str())
                || tax.name_ar.trim().is_empty()
                || tax.name_fr.trim().is_empty()
                || tax.name_en.trim().is_empty()
                || tax.source.trim().is_empty()
                || tax.applies_to.is_empty()
                || tax.applies_to.iter().any(|key| {
                    key.trim().is_empty() || !applicability.insert(key.as_str())
                })
                || !date_range_valid
                || !calculation_valid
            {
                return Err(invalid("schedule tax"));
            }
        }
        crate::catalog::scale_codes::validate_layouts(&self.scale_barcodes.default_layouts)
            .map_err(|_| invalid("scale barcode layouts"))?;
        if self.is_algerian() {
            let mut regulated = std::collections::BTreeSet::new();
            for item in &self.regulated.items {
                if item.code.is_empty()
                    || !regulated.insert(item.code.as_str())
                    || item.ceiling <= Money::ZERO
                    || item.retail_margin.is_some_and(|m| m < Money::ZERO)
                    || !matches!(item.unit.as_str(), "pc" | "kg")
                    || !self.vat.rates.iter().any(|r| r.code == item.tax_code)
                    || item.name_ar.is_empty()
                    || item.name_fr.is_empty()
                    || item.name_en.is_empty()
                {
                    return Err(invalid("regulated item"));
                }
            }
            let mut operators = std::collections::BTreeSet::new();
            let digits_ok =
                |p: &String| (2..=4).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_digit());
            for op in &self.mobile_operators {
                if op.code.is_empty()
                    || !operators.insert(op.code.as_str())
                    || op.prefixes.is_empty()
                    || !op.prefixes.iter().all(digits_ok)
                {
                    return Err(invalid("mobile operator"));
                }
            }
            if !(1..=10_000).contains(&self.zakat.rate_bp) || self.zakat.nisab <= Money::ZERO {
                return Err(invalid("zakat"));
            }
        }
        Ok(())
    }

    pub fn wilaya(&self, code: &str) -> Option<&Wilaya> {
        self.wilayas.iter().find(|w| w.code == code)
    }

    /// Whether this pack carries the Algerian regulatory profile. Old signed packs without
    /// `countryCode` deserialize as DZ; new country packs declare it explicitly.
    pub fn is_algerian(&self) -> bool {
        self.country_code.eq_ignore_ascii_case("DZ")
    }
}

pub fn parse(json: &str) -> Result<Pack, AppError> {
    let pack: Pack = serde_json::from_str(json).map_err(|e| invalid(&e.to_string()))?;
    pack.validate()?;
    Ok(pack)
}

/// The legacy Algerian pack retained for backward-compatibility tests and old signed data.
pub fn bundled() -> Result<Pack, AppError> {
    parse(BUNDLED_JSON)
}

/// The Egyptian country profile used by the AHT POS Egypt application build.
pub fn egyptian() -> Result<Pack, AppError> {
    parse(EGYPT_JSON)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_pack_is_valid() {
        let pack = bundled().unwrap();
        assert_eq!(pack.id, "dz-2026.1");
        assert_eq!(pack.country_code, "DZ");
        assert!(pack.is_algerian());
        assert!(pack.schedule_taxes.is_empty(), "legacy packs default to no schedule taxes");
        let mut other_country = pack.clone();
        other_country.id = "eg-2026.1".into();
        other_country.country_code = "EG".into();
        assert!(!other_country.is_algerian());
        assert_eq!(pack.wilayas.len(), 69);
        let rates: Vec<i32> = pack.vat.rates.iter().map(|r| r.rate_bp).collect();
        assert_eq!(rates, [1_900, 900, 0]);
    }

    #[test]
    fn egyptian_country_pack_has_egyptian_currency_governorates_and_scoped_tax_rates() {
        let pack = parse(EGYPT_JSON).unwrap();
        assert_eq!(pack.country_code, "EG");
        assert!(!pack.is_algerian());
        assert_eq!(pack.currency.code, "EGP");
        assert_eq!(pack.currency.minor_units, 2);
        assert_eq!(pack.nif_lengths, [9]);
        assert_eq!(pack.wilayas.len(), 27);
        assert_eq!(pack.wilaya("01").unwrap().name_ar, "القاهرة");

        assert_eq!(pack.vat.rates.len(), 2);
        let general = pack.vat.rates.iter().find(|rate| rate.code == "VAT14").unwrap();
        assert_eq!(general.rate_bp, 1400);
        assert_eq!(general.effective_from.as_deref(), Some("2017-07-01"));
        let no_vat = pack.vat.rates.iter().find(|rate| rate.code == "VAT0").unwrap();
        assert_eq!(no_vat.rate_bp, 0);
        assert!(no_vat.source.contains("internal"));

        let gas = pack
            .schedule_taxes
            .iter()
            .find(|tax| tax.code == "EG-NATURAL-GAS-1000-CUFT")
            .unwrap();
        assert_eq!(gas.calculation, ScheduleTaxCalculation::FixedPerUnit);
        assert_eq!(gas.eta_tax_type_code.as_deref(), Some("T3"));
        assert_eq!(gas.amount_per_unit, Some(Money(2_000)));
        assert_eq!(gas.unit_code.as_deref(), Some("1000_cubic_feet"));
    }

    #[test]
    fn vat_schema_can_represent_scoped_time_bound_reduced_rates_without_enabling_them_by_default() {
        let mut value: serde_json::Value = serde_json::from_str(EGYPT_JSON).unwrap();
        value["vat"]["rates"].as_array_mut().unwrap().push(serde_json::json!({
            "code": "VAT5-MEDICAL-DEVICES",
            "rateBp": 500,
            "nameAr": "ضريبة 5% على الأجهزة الطبية المؤهلة",
            "nameFr": "TVA 5 % sur les dispositifs médicaux éligibles",
            "nameEn": "5% VAT on qualifying medical devices",
            "source": "Law 149/2026 amending VAT Law 67/2016",
            "appliesTo": ["eta:vat:medical-devices"],
            "effectiveFrom": "2026-07-29",
            "effectiveUntil": null
        }));
        let pack = parse(&value.to_string()).unwrap();
        let medical = pack
            .vat
            .rates
            .iter()
            .find(|rate| rate.code == "VAT5-MEDICAL-DEVICES")
            .unwrap();
        assert_eq!(medical.rate_bp, 500);
        assert_eq!(medical.applies_to, ["eta:vat:medical-devices"]);
        assert_eq!(medical.effective_from.as_deref(), Some("2026-07-29"));
    }

    #[test]
    fn vat_rates_reject_invalid_effective_dates_and_duplicate_scope_keys() {
        let mut invalid_date: serde_json::Value = serde_json::from_str(EGYPT_JSON).unwrap();
        invalid_date["vat"]["rates"][0]["effectiveFrom"] = serde_json::json!("2026-99-99");
        assert_eq!(
            parse(&invalid_date.to_string()).unwrap_err().code(),
            "datapack_invalid"
        );

        let mut duplicate_scope: serde_json::Value = serde_json::from_str(EGYPT_JSON).unwrap();
        duplicate_scope["vat"]["rates"][0]["appliesTo"] =
            serde_json::json!(["eta:vat:default", "eta:vat:default"]);
        assert_eq!(
            parse(&duplicate_scope.to_string()).unwrap_err().code(),
            "datapack_invalid"
        );
    }

    #[test]
    fn schedule_tax_rules_support_percentage_and_fixed_unit_values() {
        let mut value: serde_json::Value = serde_json::from_str(BUNDLED_JSON).unwrap();
        value["countryCode"] = serde_json::json!("EG");
        for field in ["stampDuty", "ifu", "zakat", "regulated", "mobileOperators", "fiscal"] {
            value.as_object_mut().unwrap().remove(field);
        }
        value["scheduleTaxes"] = serde_json::json!([
            {
                "code": "EG-SAMPLE-PCT",
                "nameAr": "ضريبة نسبة",
                "nameFr": "Taxe en pourcentage",
                "nameEn": "Percentage tax",
                "calculation": "percentage",
                "rateBp": 1000,
                "etaTaxTypeCode": "T2",
                "amountPerUnit": null,
                "unitCode": null,
                "appliesTo": ["classification:sample"],
                "effectiveFrom": "2026-01-01",
                "effectiveUntil": null,
                "source": "Official legal reference pending verification"
            },
            {
                "code": "EG-SAMPLE-UNIT",
                "nameAr": "ضريبة وحدة",
                "nameFr": "Taxe unitaire",
                "nameEn": "Per-unit tax",
                "calculation": "fixed_per_unit",
                "rateBp": null,
                "etaTaxTypeCode": "T3",
                "amountPerUnit": 125,
                "unitCode": "kg",
                "appliesTo": ["classification:sample"],
                "effectiveFrom": "2026-01-01",
                "effectiveUntil": "2026-12-31",
                "source": "Official legal reference pending verification"
            }
        ]);
        let pack = parse(&value.to_string()).unwrap();
        assert_eq!(pack.schedule_taxes.len(), 2);
        assert_eq!(pack.schedule_taxes[0].rate_bp, Some(1000));
        assert_eq!(pack.schedule_taxes[1].amount_per_unit, Some(Money(125)));
    }

    #[test]
    fn schedule_tax_rules_reject_eta_tax_type_mismatch() {
        let mut value: serde_json::Value = serde_json::from_str(BUNDLED_JSON).unwrap();
        value["scheduleTaxes"] = serde_json::json!([{
            "code": "BAD-ETA-TYPE",
            "nameAr": "غير صالح",
            "nameFr": "Invalide",
            "nameEn": "Invalid",
            "calculation": "percentage",
            "etaTaxTypeCode": "T3",
            "rateBp": 1000,
            "amountPerUnit": null,
            "unitCode": null,
            "appliesTo": ["classification:sample"],
            "effectiveFrom": "2026-01-01",
            "effectiveUntil": null,
            "source": "test"
        }]);
        assert_eq!(parse(&value.to_string()).unwrap_err().code(), "datapack_invalid");
    }

    #[test]
    fn schedule_tax_rules_reject_mismatched_calculation_fields_and_dates() {
        let mut value: serde_json::Value = serde_json::from_str(BUNDLED_JSON).unwrap();
        value["scheduleTaxes"] = serde_json::json!([{
            "code": "BAD",
            "nameAr": "غير صالح",
            "nameFr": "Invalide",
            "nameEn": "Invalid",
            "calculation": "percentage",
            "rateBp": 1000,
            "amountPerUnit": 500,
            "unitCode": "kg",
            "appliesTo": ["classification:sample"],
            "effectiveFrom": "2026-12-31",
            "effectiveUntil": "2026-01-01",
            "source": "test"
        }]);
        assert_eq!(parse(&value.to_string()).unwrap_err().code(), "datapack_invalid");
    }

    #[test]
    fn legacy_pack_without_country_code_still_defaults_to_algeria() {
        let mut value: serde_json::Value = serde_json::from_str(BUNDLED_JSON).unwrap();
        value.as_object_mut().unwrap().remove("countryCode");
        let pack = parse(&value.to_string()).unwrap();
        assert_eq!(pack.country_code, "DZ");
        assert!(pack.is_algerian());
    }

    #[test]
    fn non_algerian_pack_can_omit_algerian_regulatory_fields() {
        let mut value: serde_json::Value = serde_json::from_str(BUNDLED_JSON).unwrap();
        value["countryCode"] = serde_json::json!("EG");
        for field in ["stampDuty", "ifu", "zakat", "regulated", "mobileOperators", "fiscal"] {
            value.as_object_mut().unwrap().remove(field);
        }
        let pack = parse(&value.to_string()).unwrap();
        assert_eq!(pack.country_code, "EG");
        assert!(!pack.is_algerian());
        assert!(pack.stamp_duty.brackets.is_empty());
        assert!(pack.ifu.source.is_empty());
        assert!(pack.zakat.source.is_empty());
        assert!(pack.regulated.items.is_empty());
        assert!(pack.mobile_operators.is_empty());
        assert!(pack.fiscal.g50.boxes.is_empty());
    }

    #[test]
    fn non_algerian_pack_rejects_algerian_capabilities() {
        let mut pack = bundled().unwrap();
        pack.country_code = "EG".into();
        assert_eq!(pack.validate().unwrap_err().code(), "datapack_invalid");
    }

    #[test]
    fn administrative_region_lists_can_match_the_country_size() {
        let mut pack = bundled().unwrap();
        pack.wilayas.truncate(27);
        for (index, region) in pack.wilayas.iter_mut().enumerate() {
            region.code = format!("{:02}", index + 1);
        }
        assert_eq!(pack.validate(), Ok(()));
        pack.wilayas.clear();
        assert_eq!(pack.validate().unwrap_err().code(), "datapack_invalid");
    }

    #[test]
    fn wilayas_are_correct_in_arabic_and_french() {
        let pack = bundled().unwrap();
        let alger = pack.wilaya("16").unwrap();
        assert_eq!(
            (
                alger.name_fr.as_str(),
                alger.name_ar.as_str(),
                alger.name_en.as_str()
            ),
            ("Alger", "الجزائر", "Algiers")
        );
        let ater = pack.wilaya("62").unwrap();
        assert_eq!(
            (ater.name_fr.as_str(), ater.name_ar.as_str()),
            ("Bir El Ater", "بئر العاتر")
        );
        assert_eq!((ater.since, ater.split_from.as_deref()), (2026, Some("12")));
        assert_eq!(pack.wilaya("65").unwrap().name_fr, "Aïn Ouessara");
        assert_eq!(pack.wilaya("58").unwrap().name_fr, "El Meniaa");
        assert_eq!(pack.wilaya("49").unwrap().split_from.as_deref(), Some("01"));
        assert!(pack.wilaya("70").is_none());
    }

    #[test]
    fn fiscal_values_match_the_research() {
        let pack = bundled().unwrap();
        assert_eq!(pack.ifu.threshold, Money(800_000_000));
        assert_eq!(pack.ifu.auto_entrepreneur_threshold, Money(500_000_000));
        assert_eq!(pack.zakat.nisab, Money(229_500_000));
        assert_eq!(pack.nif_lengths, [15, 18]);
        let stamp = &pack.stamp_duty;
        assert_eq!(
            (stamp.exempt_up_to, stamp.tranche, stamp.minimum),
            (Money(30_000), Money(10_000), Money(500))
        );
        let brackets: Vec<(Option<Money>, Money)> = stamp
            .brackets
            .iter()
            .map(|b| (b.up_to, b.per_tranche))
            .collect();
        assert_eq!(
            brackets,
            [
                (Some(Money(3_000_000)), Money(100)),
                (Some(Money(10_000_000)), Money(150)),
                (None, Money(200))
            ]
        );
        assert!(!stamp.progressive);
    }

    #[test]
    fn validation_rejects_broken_packs() {
        let mut pack = bundled().unwrap();
        pack.wilayas.swap(0, 1);
        assert_eq!(pack.validate().unwrap_err().code(), "datapack_invalid");
        let mut pack = bundled().unwrap();
        pack.vat.rates.clear();
        assert_eq!(pack.validate().unwrap_err().code(), "datapack_invalid");
        let mut pack = bundled().unwrap();
        pack.nif_lengths.clear();
        assert_eq!(pack.validate().unwrap_err().code(), "datapack_invalid");
        assert_eq!(parse("{").unwrap_err().code(), "datapack_invalid");
    }

    #[test]
    fn remaining_regulatory_values_are_pinned() {
        let pack = bundled().unwrap();
        let ifu = &pack.ifu;
        let rates = (
            ifu.goods_rate_bp,
            ifu.services_rate_bp,
            ifu.auto_entrepreneur_rate_bp,
        );
        assert_eq!(rates, (500, 1_200, 50));
        let minimums = (ifu.minimum, ifu.auto_entrepreneur_minimum);
        assert_eq!(minimums, (Money(3_000_000), Money(1_000_000)));
        assert_eq!(pack.zakat.hijri_year, 1447);
        assert_eq!(
            pack.stamp_duty.exempt_tenders,
            [
                "card_cib",
                "edahabia",
                "baridimob",
                "cheque",
                "transfer",
                "credit"
            ]
        );
        let codes: Vec<&str> = pack.vat.rates.iter().map(|r| r.code.as_str()).collect();
        assert_eq!(codes, ["TVA19", "TVA9", "EXO"]);
        assert_eq!(
            (pack.currency.code.as_str(), pack.currency.minor_units),
            ("DZD", 2)
        );
        assert!(
            pack.notes
                .iter()
                .any(|n| n.contains("01-58") && n.contains("verify")),
            "names 01-58 must stay flagged for verification"
        );
    }

    #[test]
    fn wilaya_history_is_consistent() {
        let pack = bundled().unwrap();
        // Names and seats of 59-69: décret présidentiel 26-206 (research 09 §5.10).
        let new: Vec<&str> = pack.wilayas[58..]
            .iter()
            .map(|w| w.name_fr.as_str())
            .collect();
        assert_eq!(
            new,
            [
                "Aflou",
                "Barika",
                "El Kantara",
                "Bir El Ater",
                "El Aricha",
                "Ksar Chellala",
                "Aïn Ouessara",
                "Messaad",
                "Ksar El Boukhari",
                "Bou Saâda",
                "El Abiodh Sidi Cheikh",
            ]
        );
        for w in &pack.wilayas {
            let number: u32 = w.code.parse().unwrap();
            let since = match number {
                1..=31 => 1974,
                32..=48 => 1984,
                49..=58 => 2019,
                _ => 2026,
            };
            assert_eq!(w.since, since, "wilaya {}", w.code);
            // The original 48 were never split from another; every later one names an older parent.
            match &w.split_from {
                None => assert!(number <= 48, "wilaya {} has no parent", w.code),
                Some(parent) => {
                    assert!(number > 48, "wilaya {} cannot have a parent", w.code);
                    let parent = pack.wilaya(parent).unwrap();
                    assert!(parent.since < w.since, "wilaya {}", w.code);
                }
            }
        }
    }

    /// Breaks a copy of the bundled pack with `break_it` and expects `validate` to refuse it.
    fn assert_rejected(what: &str, break_it: impl FnOnce(&mut Pack)) {
        let mut pack = bundled().unwrap();
        break_it(&mut pack);
        let code = pack.validate().map_err(|e| e.code());
        assert_eq!(code, Err("datapack_invalid".to_owned()), "{what}");
    }

    /// A copy of the first VAT rate, code included, with another rate.
    fn extra_rate(pack: &Pack, rate_bp: i32) -> VatRate {
        VatRate {
            rate_bp,
            ..pack.vat.rates[0].clone()
        }
    }

    #[test]
    fn validation_rejects_each_malformed_shape() {
        assert_rejected("no administrative regions", |p| p.wilayas.clear());
        assert_rejected("a gap in the codes", |p| {
            p.wilayas.remove(30);
        });
        assert_rejected("a duplicate code", |p| p.wilayas[1].code = "01".into());
        assert_rejected("an unpadded code", |p| p.wilayas[0].code = "1".into());
        assert_rejected("an empty Arabic name", |p| p.wilayas[15].name_ar.clear());
        assert_rejected("an empty French name", |p| p.wilayas[15].name_fr.clear());
        assert_rejected("an empty English name", |p| p.wilayas[15].name_en.clear());
        assert_rejected("a zero NIF length", |p| p.nif_lengths.push(0));
        assert_rejected("no VAT rate", |p| p.vat.rates.clear());
        assert_rejected("two VAT rates with one code", |p| {
            let rate = extra_rate(p, 700);
            p.vat.rates.push(rate);
        });
        assert_rejected("a VAT rate without a code", |p| p.vat.rates[1].code.clear());
        // In place: an added copy would already be refused for its duplicate code.
        assert_rejected("a VAT rate above 100 %", |p| {
            p.vat.rates[0].rate_bp = 10_001
        });
        assert_rejected("a negative VAT rate", |p| p.vat.rates[0].rate_bp = -1);
        assert_rejected("an IFU goods rate above 100 %", |p| {
            p.ifu.goods_rate_bp = 10_001;
        });
        assert_rejected("a negative IFU services rate", |p| {
            p.ifu.services_rate_bp = -1;
        });
        assert_rejected("a negative auto-entrepreneur rate", |p| {
            p.ifu.auto_entrepreneur_rate_bp = -50;
        });
        assert_rejected("no stamp brackets", |p| p.stamp_duty.brackets.clear());
        assert_rejected("brackets out of order", |p| {
            p.stamp_duty.brackets.swap(0, 1)
        });
        assert_rejected("a first bracket inside the exemption", |p| {
            p.stamp_duty.brackets[0].up_to = Some(Money(30_000));
        });
        assert_rejected("two brackets with one bound", |p| {
            p.stamp_duty.brackets[1].up_to = Some(Money(3_000_000));
        });
        assert_rejected("an open bracket before the last", |p| {
            p.stamp_duty.brackets[1].up_to = None;
        });
        assert_rejected("a bounded last bracket", |p| {
            p.stamp_duty.brackets[2].up_to = Some(Money(50_000_000));
        });
        assert_rejected("a zero tranche", |p| p.stamp_duty.tranche = Money::ZERO);
        assert_rejected("a zero duty per tranche", |p| {
            p.stamp_duty.brackets[0].per_tranche = Money::ZERO;
        });
        assert_rejected("a negative minimum", |p| p.stamp_duty.minimum = Money(-500));
        assert_rejected("a negative exemption", |p| {
            p.stamp_duty.exempt_up_to = Money(-1);
        });
    }

    #[test]
    fn parse_rejects_missing_fields_and_invalid_values() {
        assert_eq!(parse("{}").unwrap_err().code(), "datapack_invalid");
        let without_zakat = BUNDLED_JSON.replace("\"zakat\"", "\"zakaat\"");
        assert_eq!(
            parse(&without_zakat).unwrap_err().code(),
            "datapack_invalid"
        );
        let progressive = BUNDLED_JSON.replace("\"progressive\": false", "\"progressive\": true");
        assert_ne!(
            progressive, BUNDLED_JSON,
            "precondition: the replacement applied"
        );
        assert!(
            parse(&progressive).unwrap().stamp_duty.progressive,
            "a progressive scale is a legal choice of a future law, not a broken pack"
        );
    }

    #[test]
    fn a_new_finance_law_only_needs_a_new_pack() {
        // Values change with each Loi de Finances: a pack with other rates, another scale and a
        // 70th wilaya is structurally valid; the 2026 values are pinned by the tests above.
        let mut pack = bundled().unwrap();
        pack.vat.rates.retain(|r| r.rate_bp != 900);
        pack.vat.rates[0].rate_bp = 1_700;
        // The staples taxed at the dropped rate move with it (their tax code must be known).
        for item in &mut pack.regulated.items {
            if item.tax_code == "TVA9" {
                item.tax_code = "TVA19".into();
            }
        }
        pack.stamp_duty.progressive = true;
        pack.stamp_duty.brackets[0].per_tranche = Money(120);
        let mut seventieth = pack.wilayas[68].clone();
        seventieth.code = "70".into();
        pack.wilayas.push(seventieth);
        assert_eq!(pack.validate(), Ok(()));
        assert_eq!(parse(&serde_json::to_string(&pack).unwrap()).unwrap(), pack);
    }

    #[test]
    fn the_2026_pack_names_the_g50_boxes_and_the_cash_deduction_limit() {
        let pack = bundled().unwrap();
        for key in G50_KEYS {
            assert!(pack.fiscal.g50.boxes.contains_key(key), "{key}");
        }
        assert_eq!(pack.fiscal.g50.boxes["caHt9"], "1");
        assert_eq!(pack.fiscal.g50.boxes["tva19"], "8");
        assert_eq!(pack.fiscal.g50.exempt_block, "19");
        assert_eq!(pack.fiscal.cash_deduction_limit, Money(100_000_000));
        assert_eq!(pack.fiscal.retention_years, 10);
    }

    #[test]
    fn a_pack_without_a_g50_box_or_with_a_short_retention_is_refused() {
        let mut value: serde_json::Value = serde_json::from_str(BUNDLED_JSON).unwrap();
        value["fiscal"]["g50"]["boxes"]
            .as_object_mut()
            .unwrap()
            .remove("tva9");
        assert_eq!(
            parse(&value.to_string()).unwrap_err().code(),
            "datapack_invalid"
        );
        let mut value: serde_json::Value = serde_json::from_str(BUNDLED_JSON).unwrap();
        value["fiscal"]["retentionYears"] = serde_json::json!(5);
        assert_eq!(
            parse(&value.to_string()).unwrap_err().code(),
            "datapack_invalid"
        );
        let mut value: serde_json::Value = serde_json::from_str(BUNDLED_JSON).unwrap();
        value["fiscal"]["g50"]["exemptBlock"] = serde_json::json!("7");
        assert_eq!(
            parse(&value.to_string()).unwrap_err().code(),
            "datapack_invalid"
        );
    }

    #[test]
    fn serialization_reproduces_the_bundled_json() {
        // Every field of the file is modelled, with the same camelCase names and integer
        // centimes, so the pack reaches the UI unchanged.
        let pack = bundled().unwrap();
        let file: serde_json::Value = serde_json::from_str(BUNDLED_JSON).unwrap();
        assert_eq!(serde_json::to_value(&pack).unwrap(), file);
        assert_eq!(parse(&serde_json::to_string(&pack).unwrap()).unwrap(), pack);
    }

    #[test]
    fn the_2026_pack_carries_the_scale_layouts() {
        let pack = bundled().unwrap();
        let prefixes: Vec<&str> = pack
            .scale_barcodes
            .default_layouts
            .iter()
            .map(|l| l.prefix.as_str())
            .collect();
        assert_eq!(prefixes, ["21", "22", "27", "28", "29"]);
        assert!(!pack.scale_barcodes.source.is_empty());
        let mut broken = pack.clone();
        broken.scale_barcodes.default_layouts[0].value_digits = 6;
        assert_eq!(broken.validate().unwrap_err().code(), "datapack_invalid");
    }

    #[test]
    fn the_2026_ceilings_operators_and_zakat_rate_are_pinned() {
        let pack = bundled().unwrap();
        let ceiling = |code: &str| {
            pack.regulated
                .items
                .iter()
                .find(|i| i.code == code)
                .map(|i| i.ceiling)
        };
        assert_eq!(ceiling("oil_5l"), Some(Money(65_000)));
        assert_eq!(ceiling("oil_1l"), Some(Money(12_500)));
        assert_eq!(ceiling("sugar_bulk_kg"), Some(Money(9_000)));
        assert_eq!(ceiling("sugar_packed_kg"), Some(Money(9_500)));
        assert_eq!(ceiling("milk_sachet_1l"), Some(Money(2_500)));
        assert_eq!(ceiling("semolina_extra_10kg"), Some(Money(41_000)));
        assert_eq!(pack.regulated.items.len(), 14);
        let extra_1kg = pack
            .regulated
            .items
            .iter()
            .find(|i| i.code == "semolina_extra_1kg")
            .unwrap();
        assert_eq!(extra_1kg.retail_margin, Some(Money(300)));
        let prefixes: Vec<(&str, &str)> = pack
            .mobile_operators
            .iter()
            .flat_map(|o| {
                o.prefixes
                    .iter()
                    .map(move |p| (o.code.as_str(), p.as_str()))
            })
            .collect();
        assert_eq!(
            prefixes,
            [("ooredoo", "05"), ("mobilis", "06"), ("djezzy", "07")]
        );
        assert_eq!(pack.zakat.rate_bp, 250);
    }

    #[test]
    fn broken_ceilings_or_operators_are_refused() {
        let mut v: serde_json::Value = serde_json::from_str(BUNDLED_JSON).unwrap();
        v["regulated"]["items"][0]["ceiling"] = serde_json::json!(0);
        assert!(parse(&v.to_string()).is_err());
        let mut v: serde_json::Value = serde_json::from_str(BUNDLED_JSON).unwrap();
        v["mobileOperators"][1]["prefixes"] = serde_json::json!(["6x"]);
        assert!(parse(&v.to_string()).is_err());
        let mut v: serde_json::Value = serde_json::from_str(BUNDLED_JSON).unwrap();
        v["regulated"]["items"][1]["code"] = serde_json::json!("oil_1l");
        assert!(parse(&v.to_string()).is_err(), "codes are unique");
    }
}
