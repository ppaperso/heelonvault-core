//! Generation dialog of the SSH key panel: algorithm, optional passphrase, optional comment.
//!
//! The dialog only collects the generation parameters; the pair itself is created on a worker
//! thread by [`super::ssh::SshKeyPanel::start_generation`] once the dialog is closed, and the
//! panel applies the result through its guarded fill path. Labels are set at construction
//! like the import file chooser; the panel re-renders its own status after a language change.

use gtk4::prelude::*;
use gtk4::{Align, Orientation};
use zeroize::Zeroizing;

use super::ssh::SshKeyPanel;

/// Opens the generation dialog on top of the editor window.
pub(crate) fn show(panel: &SshKeyPanel) {
    let window = gtk4::Window::builder()
        .modal(true)
        .title(heelonvault_core::tr!("add-edit-ssh-generate-title").as_str())
        .default_width(420)
        .resizable(false)
        .build();
    window.set_transient_for(panel.parent_window().as_ref());

    let header = libadwaita::HeaderBar::new();
    header.set_decoration_layout(Some(":close"));
    window.set_titlebar(Some(&header));

    let body = gtk4::Box::builder()
        .orientation(Orientation::Vertical)
        .spacing(12)
        .margin_top(20)
        .margin_bottom(20)
        .margin_start(24)
        .margin_end(24)
        .build();

    // Algorithm: ed25519 only for now; a combo can replace this row when more land.
    let algorithm_label = gtk4::Label::new(Some(
        heelonvault_core::tr!("add-edit-ssh-generate-algorithm-label").as_str(),
    ));
    algorithm_label.add_css_class("field-label");
    algorithm_label.set_halign(Align::Start);
    let algorithm_value = gtk4::Label::new(Some(
        heelonvault_core::tr!("add-edit-ssh-generate-algorithm-value").as_str(),
    ));
    algorithm_value.set_halign(Align::Start);
    let algorithm_row = gtk4::Box::new(Orientation::Horizontal, 12);
    algorithm_row.append(&algorithm_label);
    algorithm_row.append(&algorithm_value);
    body.append(&algorithm_row);

    // Optional passphrase, masked with the eye like the panel entry.
    let passphrase_label = gtk4::Label::new(Some(
        heelonvault_core::tr!("add-edit-ssh-passphrase-label").as_str(),
    ));
    passphrase_label.add_css_class("field-label");
    passphrase_label.set_halign(Align::Start);
    let passphrase_entry = gtk4::PasswordEntry::builder()
        .show_peek_icon(true)
        .hexpand(true)
        .build();
    passphrase_entry.set_placeholder_text(Some(
        heelonvault_core::tr!("add-edit-ssh-passphrase-placeholder").as_str(),
    ));
    let passphrase_row = gtk4::Box::new(Orientation::Horizontal, 12);
    passphrase_row.append(&passphrase_label);
    passphrase_row.append(&passphrase_entry);
    body.append(&passphrase_row);

    // Optional comment, appended to the public key line.
    let comment_label = gtk4::Label::new(Some(
        heelonvault_core::tr!("add-edit-ssh-generate-comment-label").as_str(),
    ));
    comment_label.add_css_class("field-label");
    comment_label.set_halign(Align::Start);
    let comment_entry = gtk4::Entry::new();
    comment_entry.set_hexpand(true);
    comment_entry.set_placeholder_text(Some(
        heelonvault_core::tr!("add-edit-ssh-generate-comment-placeholder").as_str(),
    ));
    let comment_row = gtk4::Box::new(Orientation::Horizontal, 12);
    comment_row.append(&comment_label);
    comment_row.append(&comment_entry);
    body.append(&comment_row);

    let cancel_button =
        gtk4::Button::with_label(heelonvault_core::tr!("add-edit-button-cancel").as_str());
    let generate_button =
        gtk4::Button::with_label(heelonvault_core::tr!("add-edit-ssh-generate-accept").as_str());
    generate_button.add_css_class("suggested-action");
    let button_row = gtk4::Box::new(Orientation::Horizontal, 12);
    button_row.set_halign(Align::End);
    button_row.append(&cancel_button);
    button_row.append(&generate_button);
    body.append(&button_row);

    window.set_child(Some(&body));

    {
        let window = window.clone();
        cancel_button.connect_clicked(move |_| window.destroy());
    }
    {
        let window = window.clone();
        let panel = panel.clone();
        generate_button.connect_clicked(move |_| {
            // Empty means absent: the core treats an empty passphrase as no passphrase.
            let typed = passphrase_entry.text();
            let passphrase = (!typed.is_empty()).then(|| Zeroizing::new(typed.to_string()));
            let typed_comment = comment_entry.text();
            let comment =
                (!typed_comment.trim().is_empty()).then(|| typed_comment.trim().to_string());
            window.destroy();
            panel.start_generation(passphrase, comment);
        });
    }

    window.show();
}
