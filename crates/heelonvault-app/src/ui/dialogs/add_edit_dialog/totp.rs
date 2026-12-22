//! Site TOTP field of the password panel: paste an `otpauth://` URI or a base32 key, watch
//! the live code and its countdown, keep, replace or remove the stored one.
//!
//! The key is sealed under the vault key on the worker thread
//! ([`heelonvault_core::services::totp_entry::apply_change`]); this field only decides the
//! [`TotpChange`]. The decrypted key is held only when the preference pre-fills it, or
//! while the user types one.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{Align, Orientation};
use heelonvault_core::services::totp_entry::{TotpChange, TotpConfig, TotpDisplay, TotpInputError};
use zeroize::Zeroizing;

use crate::ui::widgets::totp_ticker::TotpTicker;

const DEFAULT_DISPLAY: TotpDisplay = TotpDisplay {
    period: 30,
    digits: 6,
};

/// TOTP field widgets and the state needed to compute the change on save.
#[derive(Clone)]
pub(crate) struct TotpField {
    pub(crate) root: gtk4::Box,
    label: gtk4::Label,
    pub(crate) entry: gtk4::PasswordEntry,
    /// Live code and countdown of the typed key; shown while it is valid.
    pub(crate) ticker: TotpTicker,
    /// Help text, or why the input is refused.
    pub(crate) status: gtk4::Label,
    /// Shown when a TOTP is stored but was not pre-filled.
    stored_row: gtk4::Box,
    stored_label: gtk4::Label,
    pub(crate) remove_check: gtk4::CheckButton,
    state: Rc<State>,
}

#[derive(Default)]
struct State {
    /// Pre-filled text (the decrypted key or URI), the "unchanged" baseline.
    initial: RefCell<Option<Zeroizing<String>>>,
    /// The edited entry has a stored TOTP.
    stored: Cell<bool>,
    /// Parsed input, source of the live code.
    preview: RefCell<Option<TotpConfig>>,
}

/// Translation key of a refused input.
pub(crate) fn error_key(error: TotpInputError) -> &'static str {
    match error {
        TotpInputError::SecretTooShort => "add-edit-totp-error-too-short",
        TotpInputError::Unsupported => "add-edit-totp-error-unsupported",
        _ => "add-edit-totp-error-invalid",
    }
}

impl TotpField {
    pub(crate) fn new() -> Self {
        let root = gtk4::Box::builder()
            .orientation(Orientation::Vertical)
            .spacing(6)
            .margin_top(4)
            .build();
        root.add_css_class("dialog-totp-field");

        let label = gtk4::Label::new(None);
        label.add_css_class("field-label");
        label.set_halign(Align::Start);

        let entry = gtk4::PasswordEntry::builder()
            .show_peek_icon(true)
            .hexpand(true)
            .build();
        entry.add_css_class("dialog-totp-entry");

        let ticker = TotpTicker::new(DEFAULT_DISPLAY);
        ticker.widget().set_halign(Align::Start);
        ticker.widget().add_css_class("dialog-totp-ticker");
        ticker.widget().set_visible(false);

        let status = gtk4::Label::new(None);
        status.set_halign(Align::Start);
        status.set_xalign(0.0);
        status.set_wrap(true);
        status.add_css_class("dim-label");
        status.add_css_class("dialog-totp-status");

        let stored_row = gtk4::Box::new(Orientation::Horizontal, 8);
        stored_row.add_css_class("dialog-totp-stored");
        let stored_label = gtk4::Label::new(None);
        stored_label.set_halign(Align::Start);
        stored_label.set_hexpand(true);
        stored_label.set_xalign(0.0);
        stored_label.set_wrap(true);
        let remove_check = gtk4::CheckButton::new();
        remove_check.add_css_class("dialog-totp-remove");
        stored_row.append(&stored_label);
        stored_row.append(&remove_check);
        stored_row.set_visible(false);

        root.append(&label);
        root.append(&entry);
        root.append(ticker.widget());
        root.append(&stored_row);
        root.append(&status);

        let field = Self {
            root,
            label,
            entry,
            ticker,
            status,
            stored_row,
            stored_label,
            remove_check,
            state: Rc::new(State::default()),
        };
        {
            let field_for_change = field.downgrade_parts();
            field.entry.connect_changed(move |_| {
                if let Some(field) = field_for_change.upgrade() {
                    field.on_input_changed();
                }
            });
        }
        {
            // Removing and typing a new key are exclusive.
            let entry = field.entry.downgrade();
            field.remove_check.connect_toggled(move |check| {
                if let Some(entry) = entry.upgrade() {
                    entry.set_sensitive(!check.is_active());
                }
            });
        }
        field.refresh_i18n();
        field
    }

    fn downgrade_parts(&self) -> WeakTotpField {
        WeakTotpField {
            root: self.root.downgrade(),
            label: self.label.downgrade(),
            entry: self.entry.downgrade(),
            ticker: self.ticker.clone(),
            status: self.status.downgrade(),
            stored_row: self.stored_row.downgrade(),
            stored_label: self.stored_label.downgrade(),
            remove_check: self.remove_check.downgrade(),
            state: Rc::downgrade(&self.state),
        }
    }

    /// Records what the edited entry holds: `stored` when it has a TOTP, `prefill` with its
    /// decrypted text when the preference shows current secrets.
    pub(crate) fn set_loaded(&self, stored: bool, prefill: Option<Zeroizing<String>>) {
        self.state.stored.set(stored);
        if let Some(text) = prefill {
            self.entry.set_text(text.as_str());
            *self.state.initial.borrow_mut() = Some(text);
        }
        self.stored_row
            .set_visible(stored && self.state.initial.borrow().is_none());
        self.on_input_changed();
    }

    /// What the save does to the stored TOTP; `Err` when the input cannot be used.
    pub(crate) fn change(&self) -> Result<TotpChange, TotpInputError> {
        if self.stored_row.is_visible() && self.remove_check.is_active() {
            return Ok(TotpChange::Clear);
        }
        let entered = Zeroizing::new(self.entry.text().trim().to_string());
        match self.state.initial.borrow().as_ref() {
            // Pre-filled: untouched keeps the value, cleared removes it.
            Some(initial) if initial.trim() == entered.as_str() => Ok(TotpChange::Keep),
            Some(_) if entered.is_empty() => Ok(TotpChange::Clear),
            // Not pre-filled (preference off or none stored): empty keeps it.
            None if entered.is_empty() => Ok(TotpChange::Keep),
            _ => TotpConfig::parse(&entered).map(TotpChange::Set),
        }
    }

    /// Security clearing: wipe the decrypted baseline, the parsed key and the shown code.
    pub(crate) fn clear_sensitive(&self) {
        self.state.initial.borrow_mut().take();
        self.state.preview.borrow_mut().take();
        self.ticker.set_live(DEFAULT_DISPLAY, None);
        self.ticker.widget().set_visible(false);
        self.status.set_text("");
    }

    pub(crate) fn refresh_i18n(&self) {
        self.label
            .set_text(&heelonvault_core::tr!("add-edit-totp-label"));
        self.entry
            .set_placeholder_text(Some(&heelonvault_core::tr!("add-edit-totp-placeholder")));
        self.stored_label
            .set_text(&heelonvault_core::tr!("add-edit-totp-stored"));
        self.remove_check
            .set_label(Some(&heelonvault_core::tr!("add-edit-totp-remove")));
        self.ticker.refresh_i18n();
        self.render_status();
    }

    fn on_input_changed(&self) {
        let entered = Zeroizing::new(self.entry.text().trim().to_string());
        let parsed = (!entered.is_empty()).then(|| TotpConfig::parse(&entered));
        let display = match &parsed {
            Some(Ok(config)) => Some(TotpDisplay {
                period: config.period(),
                digits: config.digits(),
            }),
            _ => None,
        };
        *self.state.preview.borrow_mut() = parsed.and_then(Result::ok);
        match display {
            Some(display) => {
                // The ticker asks for the code of each new step; weak, it never keeps the
                // parsed key alive.
                let state = Rc::downgrade(&self.state);
                self.ticker.set_live(
                    display,
                    Some(Box::new(move |unix| {
                        let state = state.upgrade()?;
                        let preview = state.preview.borrow();
                        preview.as_ref().map(|config| config.code_at(unix))
                    })),
                );
                self.ticker.widget().set_visible(true);
            }
            None => {
                self.ticker.set_live(DEFAULT_DISPLAY, None);
                self.ticker.widget().set_visible(false);
            }
        }
        self.render_status();
    }

    fn render_status(&self) {
        self.status.remove_css_class("error");
        let entered = Zeroizing::new(self.entry.text().trim().to_string());
        if entered.is_empty() {
            self.status.set_visible(true);
            self.status
                .set_text(&heelonvault_core::tr!("add-edit-totp-hint"));
            return;
        }
        match TotpConfig::parse(&entered) {
            Ok(_) => {
                self.status.set_text("");
                self.status.set_visible(false);
            }
            Err(error) => {
                self.status.set_visible(true);
                self.status.add_css_class("error");
                self.status
                    .set_text(&heelonvault_core::tr!(error_key(error)));
            }
        }
    }
}

/// Weak handles, so the entry signal never keeps the editor alive. The ticker only holds
/// weak references itself.
struct WeakTotpField {
    root: glib::WeakRef<gtk4::Box>,
    label: glib::WeakRef<gtk4::Label>,
    entry: glib::WeakRef<gtk4::PasswordEntry>,
    ticker: TotpTicker,
    status: glib::WeakRef<gtk4::Label>,
    stored_row: glib::WeakRef<gtk4::Box>,
    stored_label: glib::WeakRef<gtk4::Label>,
    remove_check: glib::WeakRef<gtk4::CheckButton>,
    state: std::rc::Weak<State>,
}

impl WeakTotpField {
    fn upgrade(&self) -> Option<TotpField> {
        Some(TotpField {
            root: self.root.upgrade()?,
            label: self.label.upgrade()?,
            entry: self.entry.upgrade()?,
            ticker: self.ticker.clone(),
            status: self.status.upgrade()?,
            stored_row: self.stored_row.upgrade()?,
            stored_label: self.stored_label.upgrade()?,
            remove_check: self.remove_check.upgrade()?,
            state: self.state.upgrade()?,
        })
    }
}

/// Native GTK check of the TOTP field (run from `native_gtk_smoke`).
#[cfg(test)]
pub(crate) fn native_totp_field_scenario() -> Result<(), Box<dyn std::error::Error>> {
    // Synthetic RFC 4226 test key, never a real account's.
    const KEY: &str = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";

    // New entry: empty keeps nothing, a key is set, garbage is refused.
    let field = TotpField::new();
    assert!(matches!(field.change(), Ok(TotpChange::Keep)));
    assert!(!field.status.has_css_class("error"));
    assert!(!field.ticker.widget().is_visible());
    field.entry.set_text("not a key !");
    assert_eq!(field.change().err(), Some(TotpInputError::Invalid));
    assert!(field.status.has_css_class("error"));
    assert!(!field.ticker.widget().is_visible());
    field.entry.set_text(KEY);
    assert!(matches!(field.change(), Ok(TotpChange::Set(_))));
    assert!(!field.status.is_visible());
    assert!(field.ticker.widget().is_visible());
    assert!(field.ticker.is_revealed(), "the editor shows the live code");

    // Stored, not pre-filled: empty keeps it, the check removes it.
    let field = TotpField::new();
    field.set_loaded(true, None);
    assert!(field.stored_row.is_visible());
    assert!(matches!(field.change(), Ok(TotpChange::Keep)));
    field.remove_check.set_active(true);
    assert!(!field.entry.is_sensitive());
    assert!(matches!(field.change(), Ok(TotpChange::Clear)));

    // Stored and pre-filled: untouched keeps, cleared removes, and clearing wipes it all.
    let field = TotpField::new();
    field.set_loaded(true, Some(Zeroizing::new(KEY.to_string())));
    assert!(!field.stored_row.is_visible());
    assert!(field.ticker.is_revealed());
    assert!(matches!(field.change(), Ok(TotpChange::Keep)));
    field.entry.set_text("");
    assert!(matches!(field.change(), Ok(TotpChange::Clear)));
    field.entry.set_text(KEY);
    field.clear_sensitive();
    assert!(field.state.initial.borrow().is_none());
    assert!(field.state.preview.borrow().is_none());
    assert!(!field.ticker.is_revealed());
    assert!(!field.ticker.widget().is_visible());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_keys_exist_in_both_catalogs() {
        for lang in ["fr", "en"] {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../heelonvault-core/locales")
                .join(lang)
                .join("main.ftl");
            let catalog = std::fs::read_to_string(&path).unwrap_or_default();
            for error in [
                TotpInputError::Empty,
                TotpInputError::Invalid,
                TotpInputError::SecretTooShort,
                TotpInputError::Unsupported,
            ] {
                let key = error_key(error);
                assert!(
                    catalog
                        .lines()
                        .any(|line| line.split_once(" =").is_some_and(|(id, _)| id == key)),
                    "{key} missing in {lang}"
                );
            }
        }
    }
}
