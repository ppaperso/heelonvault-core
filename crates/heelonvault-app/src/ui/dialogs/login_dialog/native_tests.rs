//! Native login-screen scenario: the real view, production stylesheet, fatal GTK warnings.
//! Driven from the shared GTK smoke entry point (`native_gtk_smoke`).

use gtk4::Orientation;
use libadwaita::prelude::*;

use super::views::{
    LoginDialogWidgets, build_login_view, setup_bootstrap_gates, setup_language_toggle,
};
use crate::ui::license_badge::LicenseDisplay;
use crate::ui::theme_tests::{assert_mapped_text_contrast, settle, snapshot_widget};

/// Surface, subtle surface, primary-action and banner colours of the 3.0 tokens
/// (`00-tokens.css`). The banner gradient is checked against its lighter end.
const SURFACE: &str = "#FFFFFF";
const SUBTLE: &str = "#F3F5F5";
const PRIMARY: &str = "#0E706B";
const HERO: &str = "#0B4344";

fn present(widgets: &LoginDialogWidgets, (width, height): (i32, i32)) -> gtk4::Window {
    let window = gtk4::Window::builder()
        .default_width(width)
        .default_height(height)
        .build();
    window.add_css_class("login-window");
    window.set_titlebar(Some(&widgets.header_bar));
    window.set_child(Some(&widgets.container));
    window.present();
    settle();
    window
}

pub(crate) fn native_login_scenario() -> Result<(), Box<dyn std::error::Error>> {
    let initial_language = heelonvault_core::i18n::current_language();
    assert!(heelonvault_core::i18n::set_language("fr"));
    let license = LicenseDisplay::community();

    // ─── Sign-in ─────────────────────────────────────────────────────────────────
    let widgets = build_login_view(&license, false);
    setup_language_toggle(&widgets, false);
    let window = present(&widgets, (440, 650));

    assert_mapped_text_contrast(&widgets.header_bar, SUBTLE)?;
    assert_mapped_text_contrast(&widgets.hero_box, HERO)?;
    assert_mapped_text_contrast(&widgets.header_box, SURFACE)?;
    assert_mapped_text_contrast(&widgets.links_box, SURFACE)?;
    assert_mapped_text_contrast(&widgets.meta_box, SURFACE)?;
    assert_mapped_text_contrast(&widgets.credentials_list, SUBTLE)?;
    assert_mapped_text_contrast(&widgets.submit_button, PRIMARY)?;
    assert_eq!(widgets.button_label.text(), "Déverrouiller le coffre");
    assert!(widgets.submit_icon.is_visible());
    let (minimum_width, _, _, _) = widgets.shell.measure(Orientation::Horizontal, -1);
    assert!(
        minimum_width <= 440,
        "login content forces {minimum_width}px, wider than the 440px window minimum"
    );
    // Row titles replace the former uppercase field labels.
    assert_eq!(widgets.username_entry.title(), "Identifiant");
    assert_eq!(widgets.password_entry.title(), "Mot de passe");
    // At the first-launch size (440 × 650) nothing is cut and nothing scrolls.
    let (_, natural_height, _, _) = widgets.shell.measure(Orientation::Vertical, 440);
    assert!(
        natural_height <= 650 - widgets.header_bar.height(),
        "login content needs {natural_height}px, taller than the 650px default window"
    );
    snapshot_widget(&window, &window, "login")?;

    // Restoring a database is offered next to the credentials only, not during TOTP.
    assert!(widgets.restore_button.is_visible());
    widgets.step_stack.set_visible_child_name("totp");
    settle();
    assert!(!widgets.restore_button.is_visible());
    assert_mapped_text_contrast(&widgets.totp_step_box, SURFACE)?;
    snapshot_widget(&window, &window, "login-totp")?;
    widgets.step_stack.set_visible_child_name("credentials");
    settle();
    assert!(widgets.restore_button.is_visible());

    // Live retranslation from the title-bar language menu.
    widgets.language_en_button.set_active(true);
    settle();
    assert_eq!(widgets.username_entry.title(), "Username");
    assert_eq!(widgets.language_label.text(), "English");
    assert_eq!(
        widgets.hero_tagline_label.text(),
        "Your secrets stay with you."
    );
    widgets.language_fr_button.set_active(true);
    settle();
    assert_eq!(widgets.username_entry.title(), "Identifiant");
    assert_eq!(widgets.language_label.text(), "Français");
    window.close();

    // ─── First-run wizard ────────────────────────────────────────────────────────
    let wizard = build_login_view(&license, true);
    setup_language_toggle(&wizard, true);
    setup_bootstrap_gates(&wizard);
    let wizard_window = present(&wizard, (480, 680));

    assert_eq!(
        wizard.step_stack.visible_child_name().as_deref(),
        Some("init-identity")
    );
    assert!(wizard.restore_button.parent().is_none());
    assert!(!wizard.submit_button.is_sensitive());
    assert!(!wizard.submit_icon.is_visible());
    assert_mapped_text_contrast(&wizard.init_identity_box, SURFACE)?;
    // Synthetic test values only.
    wizard.init_username_entry.set_text("camille");
    wizard.init_password_entry.set_text("short");
    wizard.init_confirm_entry.set_text("short");
    settle();
    assert!(!wizard.submit_button.is_sensitive());
    let strong = "Synthetic-Fixture-Value-47-Orchard!";
    wizard.init_password_entry.set_text(strong);
    wizard.init_confirm_entry.set_text(strong);
    settle();
    assert!(wizard.submit_button.is_sensitive());
    snapshot_widget(&wizard_window, &wizard_window, "login-bootstrap")?;
    wizard_window.close();
    settle();

    assert!(heelonvault_core::i18n::set_language(&initial_language));
    Ok(())
}
