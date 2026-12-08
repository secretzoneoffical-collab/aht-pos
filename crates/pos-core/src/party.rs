//! Field checks shared by customers and suppliers (CRM-001, PUR-001, CFG-004): Egyptian phone
//! numbers, tax-ID lengths from the data pack, national IDs, e-mail, governorate and dates.

use crate::company::is_valid_nif;
use crate::datapack::Pack;
use crate::error::AppError;
use chrono::NaiveDate;

pub const NAME_MAX: usize = 120;
pub const TEXT_MAX: usize = 200;

/// Arabic-Indic (٠–٩) and Persian (۰–۹) digits → 0–9 (UX-014).
pub fn western_digits(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '\u{0660}'..='\u{0669}' => char::from(b'0' + (c as u32 - 0x0660) as u8),
            '\u{06F0}'..='\u{06F9}' => char::from(b'0' + (c as u32 - 0x06F0) as u8),
            other => other,
        })
        .collect()
}

fn trimmed(value: Option<&str>) -> Option<String> {
    value.map(|v| v.trim().to_owned()).filter(|v| !v.is_empty())
}

/// A required display name: trimmed, at most `NAME_MAX` characters, no control characters.
pub fn clean_name(value: &str) -> Result<String, AppError> {
    let name = value.trim();
    if name.is_empty() {
        return Err(AppError::validation("name", "required"));
    }
    if name.chars().count() > NAME_MAX {
        return Err(AppError::validation("name", "too_long"));
    }
    if name.chars().any(char::is_control) {
        return Err(AppError::validation("name", "value_invalid"));
    }
    Ok(name.to_owned())
}

/// Egyptian mobile numbers: 010/011/012/015 + 8 digits (11 digits total).
/// Egyptian landlines: area prefixes 02/03/04/05/06/08/09 + 7 or 8 subscriber digits.
pub fn is_valid_phone(digits: &str) -> bool {
    let b = digits.as_bytes();
    if !digits.bytes().all(|d| d.is_ascii_digit()) || b.first() != Some(&b'0') {
        return false;
    }
    if b.len() == 11 {
        return ["010", "011", "012", "015"].iter().any(|prefix| digits.starts_with(prefix));
    }
    (9..=10).contains(&b.len())
        && ["02", "03", "04", "05", "06", "08", "09"].iter().any(|prefix| digits.starts_with(prefix))
}

/// `+20 10 1234 5678`, `002011…`, `٠١٠…` → `01012345678`; `None` when blank.
pub fn clean_phone(value: Option<&str>, field: &str) -> Result<Option<String>, AppError> {
    let Some(raw) = trimmed(value) else { return Ok(None); };
    let mut digits: String = western_digits(&raw).chars()
        .filter(|c| !matches!(c, ' ' | '-' | '.' | '/' | '(' | ')' | '\u{a0}'))
        .collect();
    if let Some(rest) = digits.strip_prefix("+20") {
        digits = format!("0{rest}");
    } else if let Some(rest) = digits.strip_prefix("0020") {
        digits = format!("0{rest}");
    }
    if is_valid_phone(&digits) { Ok(Some(digits)) }
    else { Err(AppError::validation(field, "phone_invalid")) }
}

/// Country tax registration number: digits only (spaces dropped), a length declared by the
/// active data pack (`nif_lengths`).
pub fn clean_tax_id(
    value: Option<&str>,
    field: &str,
    pack: &Pack,
    code: &str,
) -> Result<Option<String>, AppError> {
    let Some(raw) = trimmed(value) else {
        return Ok(None);
    };
    let digits: String = western_digits(&raw)
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    if is_valid_nif(&digits, &pack.nif_lengths) {
        Ok(Some(digits))
    } else {
        Err(AppError::validation(field, code))
    }
}

/// Egyptian unified tax registration number: exactly 9 ASCII digits after normalization.
pub fn clean_egypt_tax_id(value: Option<&str>, field: &str) -> Result<Option<String>, AppError> {
    let Some(raw) = trimmed(value) else { return Ok(None); };
    let digits: String = western_digits(&raw).chars().filter(|c| !c.is_whitespace()).collect();
    if digits.len() == 9 && digits.bytes().all(|d| d.is_ascii_digit()) {
        Ok(Some(digits))
    } else {
        Err(AppError::validation(field, "nif_invalid"))
    }
}

/// Egyptian national ID: exactly 14 digits.
pub fn clean_nin(value: Option<&str>, field: &str) -> Result<Option<String>, AppError> {
    let Some(raw) = trimmed(value) else {
        return Ok(None);
    };
    let digits: String = western_digits(&raw)
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    if digits.len() == 14 && digits.bytes().all(|d| d.is_ascii_digit()) {
        Ok(Some(digits))
    } else {
        Err(AppError::validation(field, "nin_invalid"))
    }
}

pub fn clean_email(value: Option<&str>, field: &str) -> Result<Option<String>, AppError> {
    let Some(email) = trimmed(value) else {
        return Ok(None);
    };
    let plausible = email.split_once('@').is_some_and(|(local, domain)| {
        !local.is_empty()
            && domain.contains('.')
            && !domain.starts_with('.')
            && !domain.ends_with('.')
    }) && !email.contains(char::is_whitespace)
        && email.chars().count() <= TEXT_MAX;
    if plausible {
        Ok(Some(email))
    } else {
        Err(AppError::validation(field, "email_invalid"))
    }
}

/// A country-specific administrative region code from the active data pack.
pub fn clean_wilaya(
    value: Option<&str>,
    field: &str,
    pack: &Pack,
) -> Result<Option<String>, AppError> {
    let Some(code) = trimmed(value) else {
        return Ok(None);
    };
    let code = western_digits(&code);
    if pack.wilayas.iter().any(|region| region.code == code) {
        Ok(Some(code))
    } else {
        Err(AppError::validation(field, "wilaya_invalid"))
    }
}

/// `YYYY-MM-DD`, a real calendar day.
pub fn clean_day(value: Option<&str>, field: &str) -> Result<Option<String>, AppError> {
    let Some(day) = trimmed(value) else {
        return Ok(None);
    };
    NaiveDate::parse_from_str(&day, "%Y-%m-%d")
        .map(|d| Some(d.format("%Y-%m-%d").to_string()))
        .map_err(|_| AppError::validation(field, "date_invalid"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pack() -> crate::datapack::Pack {
        crate::datapack::egyptian().unwrap()
    }

    #[test]
    fn egyptian_phones_are_normalised() {
        let ok = |raw: &str| clean_phone(Some(raw), "phone").unwrap();
        assert_eq!(ok("010 1234 5678").as_deref(), Some("01012345678"));
        assert_eq!(ok("+20 10 1234 5678").as_deref(), Some("01012345678"));
        assert_eq!(ok("00201112345678").as_deref(), Some("01112345678"));
        assert_eq!(ok("01212345678").as_deref(), Some("01212345678"));
        assert_eq!(ok("01512345678").as_deref(), Some("01512345678"));
        assert_eq!(ok("٠١٠١٢٣٤٥٦٧٨").as_deref(), Some("01012345678"));
        assert!(is_valid_phone("0212345678"), "Cairo landline");
        assert!(is_valid_phone("031234567"), "Alexandria landline");
        assert_eq!(ok("  ").as_deref(), None);
        for bad in ["0555123456", "0101234567", "010123456789", "01912345678", "010-ABC-5678"] {
            assert_eq!(
                clean_phone(Some(bad), "phone").unwrap_err(),
                AppError::validation("phone", "phone_invalid"),
                "{bad}"
            );
        }
    }

    #[test]
    fn tax_ids_emails_wilayas_and_days_are_checked() {
        let pack = pack();
        assert_eq!(
            clean_egypt_tax_id(Some("123 456 789"), "nif").unwrap().as_deref(),
            Some("123456789")
        );
        assert!(clean_egypt_tax_id(Some("000116001234567"), "nif").is_err());
        assert_eq!(
            clean_tax_id(Some("12345"), "nif", &pack, "nif_invalid").unwrap_err(),
            AppError::validation("nif", "nif_invalid")
        );
        assert_eq!(
            clean_nin(Some("29801011234567"), "nin")
                .unwrap()
                .as_deref(),
            Some("29801011234567")
        );
        assert!(clean_nin(Some("1234567890123"), "nin").is_err());
        assert!(clean_nin(Some("123456789012345"), "nin").is_err());
        assert!(clean_email(Some("karim@exemple.dz"), "email").is_ok());
        assert!(clean_email(Some("karim@"), "email").is_err());
        assert_eq!(
            clean_wilaya(Some("16"), "wilaya", &pack)
                .unwrap()
                .as_deref(),
            Some("16")
        );
        assert_eq!(
            clean_wilaya(Some("27"), "wilaya", &pack)
                .unwrap()
                .as_deref(),
            Some("27")
        );
        assert!(clean_wilaya(Some("28"), "wilaya", &pack).is_err());
        assert!(clean_wilaya(Some("99"), "wilaya", &pack).is_err());
        assert_eq!(
            clean_day(Some("2026-09-28"), "idsVerifiedAt")
                .unwrap()
                .as_deref(),
            Some("2026-09-28")
        );
        assert_eq!(
            clean_day(Some("28/09/2026"), "idsVerifiedAt").unwrap_err(),
            AppError::validation("idsVerifiedAt", "date_invalid")
        );
        assert_eq!(clean_name("  Karim  ").unwrap(), "Karim");
        assert_eq!(
            clean_name(" ").unwrap_err(),
            AppError::validation("name", "required")
        );
    }
}
