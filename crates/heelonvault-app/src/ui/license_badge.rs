//! License state as shown in the UI (login screen, header bar, audit reports).
//!
//! Carried as data rather than as a pre-rendered label so the text can be translated at
//! display time and re-translated on a language change.

use heelonvault_core::i18n::{I18nArg, tr, tr_args};
#[cfg(feature = "premium")]
use heelonvault_core::models::{License, LicenseTier};
use time::OffsetDateTime;

use crate::ui::local_time;

/// Number of trailing license-id characters shown in the masked reference.
#[cfg(any(feature = "premium", test))]
const REFERENCE_SUFFIX_LEN: usize = 4;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LicenseDisplay {
    /// Customer name of a Professional license; `None` for the Community edition.
    professional_customer: Option<String>,
    /// Masked license reference (`HV-…-8F4A`); never the full identifier.
    reference: Option<String>,
    /// Expiration instant of a Professional license, when it parses as RFC 3339.
    expires_at: Option<OffsetDateTime>,
}

impl LicenseDisplay {
    #[cfg(any(not(feature = "premium"), test))]
    pub fn community() -> Self {
        Self::default()
    }

    #[cfg(feature = "premium")]
    pub fn from_license(license: Option<&License>) -> Self {
        let Some(license) = license.filter(|license| license.tier == LicenseTier::Professional)
        else {
            return Self::default();
        };
        let customer = license.customer_name.trim();
        if customer.is_empty() {
            return Self::default();
        }
        Self {
            professional_customer: Some(customer.to_string()),
            reference: masked_reference(&license.id),
            expires_at: OffsetDateTime::parse(
                &license.expiration_date,
                &time::format_description::well_known::Rfc3339,
            )
            .ok(),
        }
    }

    /// Whether the header shows the Premium pill (a Professional license with a customer).
    pub fn is_premium(&self) -> bool {
        self.professional_customer.is_some()
    }

    /// Customer name of a Professional license, as printed in reports.
    #[cfg(any(feature = "premium", test))]
    pub fn customer_name(&self) -> Option<String> {
        self.professional_customer
            .as_ref()
            .map(|name| name.to_uppercase())
    }

    /// Localized badge text: "Licence free" or "Licence pro - <customer>".
    pub fn badge_text(&self) -> String {
        match &self.professional_customer {
            Some(name) => tr_args("license-badge-pro", &[("customer", I18nArg::Str(name))]),
            None => tr("license-badge-free"),
        }
    }

    /// Localized header pill label: "Free" or "Premium".
    pub fn pill_label(&self) -> String {
        tr(if self.is_premium() {
            "license-pill-premium"
        } else {
            "license-pill-free"
        })
    }

    /// Localized header pill tooltip, one fact per line, as plain text (no markup).
    pub fn tooltip_text(&self) -> String {
        self.tooltip_text_at(OffsetDateTime::now_utc())
    }

    fn tooltip_text_at(&self, now: OffsetDateTime) -> String {
        let Some(customer) = &self.professional_customer else {
            return tr("license-tooltip-free");
        };
        let expired = self.expires_at.is_none_or(|expires_at| now > expires_at);
        let mut lines = vec![
            tr(if expired {
                "license-tooltip-premium-expired"
            } else {
                "license-tooltip-premium-active"
            }),
            tr_args(
                "license-tooltip-holder",
                &[("customer", I18nArg::Str(customer))],
            ),
        ];
        if let Some(reference) = &self.reference {
            lines.push(tr_args(
                "license-tooltip-reference",
                &[("reference", I18nArg::Str(reference))],
            ));
        }
        if let Some(expires_at) = self.expires_at {
            let (year, month, day) = local_date_parts(expires_at);
            lines.push(tr_args(
                if expired {
                    "license-tooltip-expired-on"
                } else {
                    "license-tooltip-valid-until"
                },
                &[
                    ("year", I18nArg::Str(&year)),
                    ("month", I18nArg::Str(&month)),
                    ("day", I18nArg::Str(&day)),
                ],
            ));
        }
        lines.join("\n")
    }
}

/// `HV-…-8F4A` from the last hexadecimal digits of the license id; `None` if too short.
#[cfg(any(feature = "premium", test))]
fn masked_reference(id: &str) -> Option<String> {
    let hex: Vec<char> = id
        .chars()
        .filter(char::is_ascii_hexdigit)
        .map(|c| c.to_ascii_uppercase())
        .collect();
    let suffix_start = hex.len().checked_sub(REFERENCE_SUFFIX_LEN)?;
    let suffix: String = hex.get(suffix_start..)?.iter().collect();
    Some(format!("HV-…-{suffix}"))
}

/// Zero-padded local calendar date of `instant` (UTC if the local zone is unavailable).
fn local_date_parts(instant: OffsetDateTime) -> (String, String, String) {
    let (year, month, day) = match local_time::to_local(instant) {
        Some(local) => (local.year(), local.month(), local.day_of_month()),
        None => (
            instant.year(),
            i32::from(u8::from(instant.month())),
            i32::from(instant.day()),
        ),
    };
    (
        format!("{year:04}"),
        format!("{month:02}"),
        format!("{day:02}"),
    )
}

#[cfg(test)]
mod tests {
    use super::{LicenseDisplay, masked_reference};
    use heelonvault_core::i18n::tr;
    use time::OffsetDateTime;

    #[test]
    fn community_has_no_customer_name() {
        let community = LicenseDisplay::community();
        assert_eq!(community.customer_name(), None);
        assert!(!community.is_premium());
    }

    #[test]
    fn masked_reference_keeps_only_the_last_hex_digits() {
        assert_eq!(
            masked_reference("3f2a9c1e-7b4d-4e8a-9c2f-0d1b5e6a8f4a").as_deref(),
            Some("HV-…-8F4A")
        );
        assert_eq!(masked_reference("ab-c"), None);
    }

    fn premium(expires_at: Option<OffsetDateTime>) -> LicenseDisplay {
        LicenseDisplay {
            professional_customer: Some("Clinique du Parc".to_string()),
            reference: Some("HV-…-8F4A".to_string()),
            expires_at,
        }
    }

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn premium_tooltip_lists_status_holder_reference_and_validity() -> TestResult {
        let now = OffsetDateTime::from_unix_timestamp(1_800_000_000)?;
        let expires_at = OffsetDateTime::from_unix_timestamp(1_900_000_000)?;

        let tooltip = premium(Some(expires_at)).tooltip_text_at(now);
        let lines: Vec<&str> = tooltip.lines().collect();
        assert_eq!(lines.len(), 4, "{tooltip}");
        assert_eq!(lines[0], tr("license-tooltip-premium-active"));
        assert!(lines[1].contains("Clinique du Parc"), "{tooltip}");
        assert!(lines[2].contains("HV-…-8F4A"), "{tooltip}");
        assert!(!tooltip.contains("3f2a9c1e"), "{tooltip}");
        Ok(())
    }

    #[test]
    fn premium_tooltip_flags_an_expired_or_undated_license() -> TestResult {
        let now = OffsetDateTime::from_unix_timestamp(1_900_000_000)?;
        let expires_at = OffsetDateTime::from_unix_timestamp(1_800_000_000)?;
        let expired_status = tr("license-tooltip-premium-expired");

        let expired = premium(Some(expires_at)).tooltip_text_at(now);
        assert_eq!(expired.lines().next(), Some(expired_status.as_str()));
        assert_eq!(expired.lines().count(), 4, "{expired}");
        let undated = premium(None).tooltip_text_at(now);
        assert_eq!(undated.lines().next(), Some(expired_status.as_str()));
        assert_eq!(undated.lines().count(), 3, "{undated}");
        Ok(())
    }

    #[test]
    fn free_tooltip_and_labels_differ_from_premium() {
        let community = LicenseDisplay::community();
        assert_eq!(community.tooltip_text(), tr("license-tooltip-free"));
        assert_eq!(community.pill_label(), tr("license-pill-free"));
        assert_eq!(premium(None).pill_label(), tr("license-pill-premium"));
    }

    #[cfg(feature = "premium")]
    fn license(
        tier: heelonvault_core::models::LicenseTier,
        customer: &str,
    ) -> heelonvault_core::models::License {
        heelonvault_core::models::License {
            id: "3f2a9c1e-7b4d-4e8a-9c2f-0d1b5e6a8f4a".to_string(),
            customer_name: customer.to_string(),
            slots_count: 1,
            expiration_date: "2099-01-01T00:00:00Z".to_string(),
            features: Vec::new(),
            tier,
        }
    }

    #[cfg(feature = "premium")]
    #[test]
    fn professional_license_keeps_trimmed_customer_reference_and_expiry() {
        use heelonvault_core::models::LicenseTier;

        let pro = license(LicenseTier::Professional, "  Clinique du Parc ");
        let display = LicenseDisplay::from_license(Some(&pro));
        assert!(display.is_premium());
        assert_eq!(display.customer_name().as_deref(), Some("CLINIQUE DU PARC"));
        assert_eq!(display.reference.as_deref(), Some("HV-…-8F4A"));
        assert!(display.expires_at.is_some());
    }

    #[cfg(feature = "premium")]
    #[test]
    fn community_tier_blank_customer_and_missing_license_are_community() {
        use heelonvault_core::models::LicenseTier;

        let community = license(LicenseTier::Community, "Acme");
        let blank = license(LicenseTier::Professional, "  ");
        for candidate in [Some(&community), Some(&blank), None] {
            assert_eq!(
                LicenseDisplay::from_license(candidate),
                LicenseDisplay::community()
            );
        }
    }
}
