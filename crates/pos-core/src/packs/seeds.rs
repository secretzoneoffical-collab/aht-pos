//! What a template creates: categories (by French name, case-insensitive: an existing one is
//! kept), service products (by `SVC-…` reference), the receipt footer when the shop has none, and
//! the modules' own seeds. Each record is created through its own service (and journaled there).

use super::Module;
use super::templates::{PackTemplate, SeedService};
use crate::audit::Actor;
use crate::catalog::categories::{self, CategoryInput};
use crate::catalog::products::{self, ProductInput, ProductKind};
use crate::catalog::tax_rates;
use crate::company::ShopActivity;
use crate::datapack::Pack;
use crate::error::AppError;
use crate::lang::Lang;
use crate::money::Money;
use crate::time::now_ms;
use rusqlite::{OptionalExtension, Transaction, params};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Seeded {
    pub categories: u32,
    pub services: u32,
    pub extra: u32,
}

pub fn run(
    tx: &Transaction<'_>,
    actor: &Actor,
    pack: &Pack,
    template: &PackTemplate,
    _lang: Lang,
) -> Result<Seeded, AppError> {
    crate::catalog::ensure_defaults(tx, pack)?;
    let mut out = Seeded::default();
    for (i, name) in template.categories.iter().enumerate() {
        let exists: bool = tx.query_row(
            "SELECT EXISTS (SELECT 1 FROM categories
                            WHERE archived_at IS NULL AND lower(name_fr) = lower(?1))",
            [name.fr],
            |r| r.get(0),
        )?;
        if exists {
            continue;
        }
        let input = CategoryInput {
            parent_id: None,
            name_ar: name.ar.to_owned(),
            name_fr: name.fr.to_owned(),
            name_en: name.en.to_owned(),
            color: None,
            sort_order: i64::try_from(i).unwrap_or(0) + 1,
            image: None,
        };
        categories::create(tx, actor, input)?;
        out.categories += 1;
    }
    for service in template.services {
        // Shared activity templates carry the legacy Algerian VAT codes. For a country pack
        // with one declared standard VAT rate, use that country's rate for ordinary taxable
        // template services. Never translate an Algerian exemption (EXO) into a taxable rate:
        // without a verified local exemption rule, leave that special service unseeded.
        let Some(tax_code) = service_tax_code(pack, service.tax_code) else {
            continue;
        };
        if service_product_named(
            tx,
            actor,
            service.code,
            (service.name.ar, service.name.fr, service.name.en),
            service.unit_id,
            tax_code,
            Money(service.price),
            service.open_price,
        )?.is_some() {
            out.services += 1;
        }
    }
    seed_footer(tx, template)?;
    for module in template.modules {
        // Activity templates are shared across countries; do not seed a capability whose
        // required regulatory data is absent from this country's pack.
        if !pack.is_algerian() && module.requires_algerian_profile() {
            continue;
        }
        out.extra += for_module(tx, actor, pack, template.activity, *module)?;
    }
    Ok(out)
}

/// Resolve a shared template's legacy tax code against the active country's VAT pack.
pub(crate) fn service_tax_code<'a>(pack: &'a Pack, legacy_code: &'a str) -> Option<&'a str> {
    if pack.vat.rates.iter().any(|rate| rate.code == legacy_code) {
        return Some(legacy_code);
    }
    if legacy_code == "EXO" {
        return None;
    }
    // Template services should use the sole positive standard rate. A country pack may also
    // expose VAT0 as the product-level "VAT off" choice without making taxable defaults ambiguous.
    let mut standard = pack.vat.rates.iter().filter(|rate| rate.rate_bp > 0);
    let rate = standard.next()?;
    if standard.next().is_some() {
        return None;
    }
    Some(rate.code.as_str())
}

/// `service_product` with owned names (names built at run time, e.g. from the data pack).
#[allow(clippy::too_many_arguments)]
pub(crate) fn service_product_named(
    tx: &Transaction<'_>,
    actor: &Actor,
    code: &str,
    names: (&str, &str, &str),
    unit_id: &str,
    tax_code: &str,
    price: Money,
    open_price: bool,
) -> Result<Option<String>, AppError> {
    let existing: Option<String> = tx
        .query_row(
            "SELECT id FROM products WHERE reference = ?1",
            [code],
            |r| r.get(0),
        )
        .optional()?;
    if existing.is_some() {
        return Ok(None);
    }
    let rate = tax_rates::by_code(tx, tax_code)?.ok_or_else(|| AppError::not_found("tax_rate"))?;
    let mut input = ProductInput::simple(names.1, unit_id, &rate.id, price);
    input.reference = Some(code.to_owned());
    input.name_ar = names.0.to_owned();
    input.name_en = names.2.to_owned();
    input.kind = ProductKind::Service;
    input.track_stock = false;
    let product = products::create(tx, actor, input)?;
    if open_price {
        tx.execute(
            "INSERT INTO open_price_products (product_id, created_at) VALUES (?1, ?2)",
            params![product.id, now_ms()],
        )?;
    }
    Ok(Some(product.id))
}

/// Writes the template's footer when the shop has none in any language (the owner's text always
/// wins). The template's `packs.template_applied` row journals it.
fn seed_footer(tx: &Transaction<'_>, template: &PackTemplate) -> Result<(), AppError> {
    let Some(footer) = template.footer else {
        return Ok(());
    };
    tx.execute(
        "UPDATE company SET receipt_footer_ar = ?1, receipt_footer_fr = ?2, receipt_footer_en = ?3,
                            updated_at = ?4
         WHERE id = 1 AND trim(COALESCE(receipt_footer_ar, '')) = ''
           AND trim(COALESCE(receipt_footer_fr, '')) = '' AND trim(COALESCE(receipt_footer_en, '')) = ''",
        params![footer.ar, footer.fr, footer.en, now_ms()],
    )?;
    Ok(())
}

/// The module's own seeds for `activity`; the number of records created.
pub(crate) fn for_module(
    tx: &Transaction<'_>,
    actor: &Actor,
    pack: &Pack,
    activity: ShopActivity,
    module: Module,
) -> Result<u32, AppError> {
    match module {
        // VRT-001: the superette ships the regulated staples at their ceilings.
        Module::RegulatedPrices if activity == ShopActivity::General => {
            crate::regulated::seed_staples(tx, actor, pack)
        }
        Module::DepartmentKeys => crate::catalog::departments::seed(tx, actor, activity),
        Module::Restaurant => crate::restaurant::seed(tx, actor),
        // VRT-002: one open-price top-up product per mobile operator of the data pack.
        Module::Flexy => crate::flexy::seed(tx, actor, pack),
        // TMP-002: the instalment price level.
        Module::Instalments => crate::instalments::seed_level(tx, actor),
        // ORD-003: the "Arrhes conservées" service a kept deposit is sold as.
        Module::Orders => crate::orders::kept_deposit_product(tx, actor, pack).map(|_| 1),
        // Modules without seeds of their own.
        _ => Ok(0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn egypt_template_services_use_the_single_standard_vat_rate_not_algerian_codes() {
        let pack = crate::datapack::parse(crate::datapack::EGYPT_JSON).unwrap();
        let taxable = SeedService {
            code: "TEST-TAXABLE",
            name: super::super::templates::n("خدمة", "Service", "Service"),
            unit_id: crate::catalog::UNIT_PIECE_ID,
            tax_code: "TVA19",
            price: 0,
            open_price: true,
        };
        let exempt = SeedService {
            tax_code: "EXO",
            ..taxable
        };

        assert_eq!(service_tax_code(&pack, taxable.tax_code), Some("VAT14"));
        assert_eq!(service_tax_code(&pack, exempt.tax_code), None);
    }

    #[test]
    fn unknown_legacy_service_tax_is_not_guessed_when_country_has_multiple_vat_rates() {
        let mut pack = crate::datapack::parse(crate::datapack::EGYPT_JSON).unwrap();
        let mut reduced = pack.vat.rates[0].clone();
        reduced.code = "VAT5-CLASSIFIED".into();
        reduced.rate_bp = 500;
        reduced.applies_to = vec!["eta:vat:classified-goods".into()];
        pack.vat.rates.push(reduced);

        assert_eq!(service_tax_code(&pack, "TVA19"), None);
    }

    #[test]
    fn algerian_template_service_codes_remain_unchanged() {
        let pack = crate::datapack::bundled().unwrap();
        let service = SeedService {
            code: "TEST-TAXABLE",
            name: super::super::templates::n("خدمة", "Service", "Service"),
            unit_id: crate::catalog::UNIT_PIECE_ID,
            tax_code: "TVA19",
            price: 0,
            open_price: true,
        };
        assert_eq!(service_tax_code(&pack, service.tax_code), Some("TVA19"));
    }
}
