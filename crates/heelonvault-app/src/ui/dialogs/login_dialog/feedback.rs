use gtk4::prelude::*;

pub(super) fn clear_feedback(error_label: &gtk4::Label) {
    error_label.remove_css_class("login-success");
    error_label.set_text("");
    error_label.set_visible(false);
}

pub(super) fn show_feedback(error_label: &gtk4::Label, message: &str) {
    error_label.remove_css_class("login-success");
    error_label.set_text(message);
    error_label.set_visible(true);
}

/// Positive notice in the feedback slot; the next error or submit replaces it.
pub(super) fn show_success(error_label: &gtk4::Label, message: &str) {
    error_label.add_css_class("login-success");
    error_label.set_text(message);
    error_label.set_visible(true);
}

pub(super) fn set_pending_state(button: &gtk4::Button, spinner: &gtk4::Spinner, pending: bool) {
    button.set_sensitive(!pending);
    spinner.set_visible(pending);
    spinner.set_spinning(pending);
}

pub(super) fn is_valid_totp(totp: &str) -> bool {
    totp.len() == 6 && totp.chars().all(|character| character.is_ascii_digit())
}
