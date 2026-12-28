//! SSH key panel of the secret editor: private key, passphrase, public key, file import and
//! key generation.
//!
//! The generation opens a small dialog (algorithm, optional passphrase, optional comment) and
//! creates an ed25519 pair on a worker thread through
//! `heelonvault_core::services::ssh_key_generate`, then fills the same fields as an import:
//! the private key text, the public key entry and, when a passphrase was given, the passphrase
//! entry so the save seals it like a typed one.
//!
//! The import reads the chosen file on a worker thread through
//! `heelonvault_core::services::ssh_key_file` (size-capped, UTF-8, detected from its content)
//! and fills the matching field: a private key fills the private key text, a public key the
//! public key entry. A private key also picks up its conventional `.pub` sibling (`<name>.pub`
//! in the same folder, read on the same worker thread) to fill the public key entry; when no
//! usable sibling exists, a warning message invites importing or pasting the public key. Like
//! the pasted value, an imported private key lives only in the editor widgets until it is saved
//! (encrypted with the vault key). The file content and path never reach logs, and the source
//! file is never modified.
//!
//! The encryption state is read live from the private key text, whether pasted or imported: a
//! badge shows it, the passphrase becomes required for an encrypted key and its row is hidden
//! for a key known to be unencrypted (a passphrase would be refused at save time anyway). A
//! passphrase refused at save time is reported under the passphrase entry, not at the bottom of
//! the form.
//!
//! In edit mode an "Export…" pill sits on the public key line: it opens a small pre-filled
//! dialog (destination folder, file name) and exports the stored pair on a worker thread
//! through `super::ssh_export`, which re-opens the vault and decrypts the private key only for
//! the duration of the write. The result — exact written paths or a localized refusal reason —
//! is rendered under the public key field.

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;

use gtk4::prelude::*;
use gtk4::{Align, Orientation, glib};
use heelonvault_core::errors::AppError;
use heelonvault_core::i18n::I18nArg;
use heelonvault_core::services::ssh_key_export::ExportReport;
use heelonvault_core::services::ssh_key_file::{
    self, KeyFileError, KeyFileKind, KeyFileRejection, MAX_KEY_FILE_BYTES,
};
use heelonvault_core::services::ssh_key_generate;
use heelonvault_core::services::ssh_key_verify::SshKeyRejection;

use super::ssh_export::{SshExportFailure, SshExportOutcome};

/// Outcome of the last import or generation, kept to re-render it after a language change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PanelStatus {
    None,
    PrivateKey {
        encrypted: bool,
        /// Whether the conventional `.pub` sibling filled the public key entry.
        public_found: bool,
    },
    PublicKey,
    Rejected(KeyFileRejection),
    Unreadable,
    /// A key pair generated from scratch; `encrypted` tells whether a passphrase was given.
    Generated {
        encrypted: bool,
    },
    /// The generation itself failed (no key material was produced).
    GenerationFailed,
}

#[derive(Clone)]
pub(crate) struct SshKeyPanel {
    pub(crate) frame: gtk4::Frame,
    pub(crate) private_text: gtk4::TextView,
    pub(crate) public_entry: gtk4::Entry,
    pub(crate) passphrase_entry: gtk4::PasswordEntry,
    private_label: gtk4::Label,
    public_label: gtk4::Label,
    passphrase_label: gtk4::Label,
    passphrase_row: gtk4::Box,
    passphrase_error_row: gtk4::Box,
    passphrase_error: gtk4::Label,
    import_button: gtk4::Button,
    import_label: gtk4::Label,
    generate_button: gtk4::Button,
    generate_label: gtk4::Label,
    export_button: gtk4::Button,
    export_label: gtk4::Label,
    export_status_label: gtk4::Label,
    /// Outcome of the last export, kept to re-render it after a language change.
    export_outcome: Rc<RefCell<Option<SshExportOutcome>>>,
    encryption_badge: gtk4::Box,
    encryption_icon: gtk4::Image,
    encryption_label: gtk4::Label,
    status_label: gtk4::Label,
    status: Rc<RefCell<PanelStatus>>,
    /// Passphrase refusal of the last save, shown under the passphrase entry.
    rejection: Rc<Cell<Option<SshKeyRejection>>>,
    /// Encryption state of the current private key text (`None`: empty or not recognized).
    encrypted: Rc<Cell<Option<bool>>>,
    /// Edit mode: a key is stored even when its text is not pre-filled, so the passphrase row
    /// stays reachable to change or remove the stored passphrase.
    has_stored_key: Rc<Cell<bool>>,
    /// Set while the panel fills fields itself, so the change is not taken for a user edit.
    filling: Rc<Cell<bool>>,
    generation: Rc<Cell<u64>>,
}

impl SshKeyPanel {
    pub(crate) fn new() -> Self {
        let frame = gtk4::Frame::new(None);
        frame.add_css_class("dialog-type-frame");

        let box_widget = gtk4::Box::builder()
            .orientation(Orientation::Vertical)
            .spacing(8)
            .margin_top(12)
            .margin_bottom(12)
            .margin_start(12)
            .margin_end(12)
            .build();

        let private_label = gtk4::Label::new(None);
        private_label.add_css_class("field-label");
        private_label.set_halign(Align::Start);
        private_label.set_hexpand(true);

        // Compact import action: it sits on the label line, not as a second field.
        let import_icon = gtk4::Image::from_icon_name("hv-document-symbolic");
        import_icon.set_pixel_size(14);
        let import_label = gtk4::Label::new(None);
        let import_content = gtk4::Box::new(Orientation::Horizontal, 6);
        import_content.append(&import_icon);
        import_content.append(&import_label);
        let import_button = gtk4::Button::new();
        import_button.set_child(Some(&import_content));
        import_button.add_css_class("secondary-pill");
        import_button.add_css_class("ssh-import-button");
        import_button.set_valign(Align::Center);

        // Compact generation action, same pill look as the import one.
        let generate_icon = gtk4::Image::from_icon_name("hv-sparkle-symbolic");
        generate_icon.set_pixel_size(14);
        let generate_label = gtk4::Label::new(None);
        let generate_content = gtk4::Box::new(Orientation::Horizontal, 6);
        generate_content.append(&generate_icon);
        generate_content.append(&generate_label);
        let generate_button = gtk4::Button::new();
        generate_button.set_child(Some(&generate_content));
        generate_button.add_css_class("secondary-pill");
        generate_button.add_css_class("ssh-generate-button");
        generate_button.set_valign(Align::Center);

        // Encryption state of the key text: lock when encrypted, key when not.
        let encryption_icon = gtk4::Image::from_icon_name("hv-key-symbolic");
        encryption_icon.set_pixel_size(12);
        let encryption_label = gtk4::Label::new(None);
        encryption_label.add_css_class("ssh-encryption-badge-label");
        let encryption_badge = gtk4::Box::new(Orientation::Horizontal, 4);
        encryption_badge.add_css_class("ssh-encryption-badge");
        encryption_badge.set_valign(Align::Center);
        encryption_badge.append(&encryption_icon);
        encryption_badge.append(&encryption_label);
        encryption_badge.set_visible(false);

        let private_label_row = gtk4::Box::new(Orientation::Horizontal, 8);
        private_label_row.append(&private_label);
        private_label_row.append(&encryption_badge);
        private_label_row.append(&import_button);
        private_label_row.append(&generate_button);

        // Bordered like the notes field; a key is base64, so wrap on characters.
        let private_key_scrolled = gtk4::ScrolledWindow::builder()
            .min_content_height(140)
            .hscrollbar_policy(gtk4::PolicyType::Never)
            .build();
        private_key_scrolled.add_css_class("dialog-ssh-key-scroll");

        let private_text = gtk4::TextView::new();
        private_text.set_wrap_mode(gtk4::WrapMode::Char);
        private_text.set_left_margin(10);
        private_text.set_right_margin(10);
        private_text.set_top_margin(8);
        private_text.set_bottom_margin(8);
        private_text.add_css_class("dialog-ssh-private-key-text");
        private_key_scrolled.set_child(Some(&private_text));

        let status_label = gtk4::Label::new(None);
        status_label.set_wrap(true);
        status_label.set_xalign(0.0);
        status_label.add_css_class("ssh-import-status");
        status_label.set_visible(false);

        // The passphrase belongs to the private key: one compact line right under it, with its
        // error below the entry. Masked like the API token, with the eye to reveal it.
        let passphrase_label = gtk4::Label::new(None);
        passphrase_label.add_css_class("field-label");
        passphrase_label.set_halign(Align::Start);
        let passphrase_entry = gtk4::PasswordEntry::builder()
            .show_peek_icon(true)
            .hexpand(true)
            .build();
        passphrase_entry.add_css_class("dialog-ssh-passphrase-entry");
        // Boxes, not a grid: a wrapping label measures height-for-width correctly in a box.
        let passphrase_line = gtk4::Box::new(Orientation::Horizontal, 12);
        passphrase_line.append(&passphrase_label);
        passphrase_line.append(&passphrase_entry);
        let passphrase_error = gtk4::Label::new(None);
        passphrase_error.set_wrap(true);
        passphrase_error.set_xalign(0.0);
        passphrase_error.set_hexpand(true);
        passphrase_error.add_css_class("ssh-passphrase-error");
        let passphrase_error_icon = gtk4::Image::from_icon_name("hv-warning-symbolic");
        passphrase_error_icon.set_pixel_size(14);
        passphrase_error_icon.set_valign(Align::Start);
        passphrase_error_icon.add_css_class("ssh-passphrase-error-icon");
        let passphrase_error_row = gtk4::Box::new(Orientation::Horizontal, 6);
        passphrase_error_row.append(&passphrase_error_icon);
        passphrase_error_row.append(&passphrase_error);
        passphrase_error_row.set_visible(false);
        let passphrase_row = gtk4::Box::new(Orientation::Vertical, 6);
        passphrase_row.add_css_class("ssh-passphrase-row");
        passphrase_row.append(&passphrase_line);
        passphrase_row.append(&passphrase_error_row);

        let public_label = gtk4::Label::new(None);
        public_label.add_css_class("field-label");
        public_label.set_halign(Align::Start);
        public_label.set_hexpand(true);

        // Export action (edit mode only): same pill look as import/generate, on the
        // public key label line so the private key line keeps its two actions.
        let export_icon = gtk4::Image::from_icon_name("hv-save-symbolic");
        export_icon.set_pixel_size(14);
        let export_label = gtk4::Label::new(None);
        let export_content = gtk4::Box::new(Orientation::Horizontal, 6);
        export_content.append(&export_icon);
        export_content.append(&export_label);
        let export_button = gtk4::Button::new();
        export_button.set_child(Some(&export_content));
        export_button.add_css_class("secondary-pill");
        export_button.add_css_class("ssh-export-button");
        export_button.set_valign(Align::Center);
        export_button.set_visible(false);
        let public_label_row = gtk4::Box::new(Orientation::Horizontal, 8);
        public_label_row.append(&public_label);
        public_label_row.append(&export_button);

        let public_entry = gtk4::Entry::new();
        public_entry.add_css_class("dialog-ssh-public-entry");
        let public_row = gtk4::Box::builder()
            .orientation(Orientation::Vertical)
            .spacing(6)
            .margin_top(4)
            .build();
        public_row.append(&public_label_row);
        public_row.append(&public_entry);

        // Export result: exact written paths on success, localized reason on refusal.
        let export_status_label = gtk4::Label::new(None);
        export_status_label.set_wrap(true);
        export_status_label.set_xalign(0.0);
        export_status_label.add_css_class("ssh-import-status");
        export_status_label.set_visible(false);

        box_widget.append(&private_label_row);
        box_widget.append(&private_key_scrolled);
        box_widget.append(&status_label);
        box_widget.append(&passphrase_row);
        box_widget.append(&public_row);
        box_widget.append(&export_status_label);
        frame.set_child(Some(&box_widget));

        let panel = Self {
            frame,
            private_text,
            public_entry,
            passphrase_entry,
            private_label,
            public_label,
            passphrase_label,
            passphrase_row,
            passphrase_error_row,
            passphrase_error,
            import_button,
            import_label,
            generate_button,
            generate_label,
            export_button,
            export_label,
            export_status_label,
            export_outcome: Rc::new(RefCell::new(None)),
            encryption_badge,
            encryption_icon,
            encryption_label,
            status_label,
            status: Rc::new(RefCell::new(PanelStatus::None)),
            rejection: Rc::new(Cell::new(None)),
            encrypted: Rc::new(Cell::new(None)),
            has_stored_key: Rc::new(Cell::new(false)),
            filling: Rc::new(Cell::new(false)),
            generation: Rc::new(Cell::new(0)),
        };
        panel.connect_signals();
        panel.refresh_i18n();
        panel.update_passphrase_row();
        panel
    }

    fn connect_signals(&self) {
        {
            let panel = self.clone();
            self.import_button
                .connect_clicked(move |_| panel.choose_file());
        }
        {
            let panel = self.clone();
            self.generate_button
                .connect_clicked(move |_| super::ssh_generate::show(&panel));
        }
        {
            let panel = self.clone();
            self.private_text.buffer().connect_changed(move |_| {
                if !panel.filling.get() {
                    // A hand-edited key no longer is the imported one.
                    *panel.status.borrow_mut() = PanelStatus::None;
                    panel.render_status();
                }
                panel.clear_save_error();
                panel.update_encryption();
            });
        }
        {
            let panel = self.clone();
            self.passphrase_entry.connect_changed(move |_| {
                panel.clear_save_error();
                panel.update_passphrase_row();
            });
        }
        {
            let panel = self.clone();
            self.public_entry.connect_changed(move |entry| {
                let missing_public = matches!(
                    *panel.status.borrow(),
                    PanelStatus::PrivateKey {
                        public_found: false,
                        ..
                    }
                );
                // The "no .pub found" warning is answered once a public key is pasted.
                if !panel.filling.get() && missing_public && !entry.text().trim().is_empty() {
                    *panel.status.borrow_mut() = PanelStatus::None;
                    panel.render_status();
                }
            });
        }
    }

    pub(crate) fn refresh_i18n(&self) {
        self.private_label
            .set_text(&heelonvault_core::tr!("add-edit-ssh-private-label"));
        self.public_label
            .set_text(&heelonvault_core::tr!("add-edit-ssh-public-label"));
        self.public_entry.set_placeholder_text(Some(
            heelonvault_core::tr!("add-edit-ssh-public-placeholder").as_str(),
        ));
        self.passphrase_entry.set_placeholder_text(Some(
            heelonvault_core::tr!("add-edit-ssh-passphrase-placeholder").as_str(),
        ));
        self.import_label
            .set_text(&heelonvault_core::tr!("add-edit-ssh-import-button"));
        self.import_button.set_tooltip_text(Some(
            heelonvault_core::tr!("add-edit-ssh-import-tooltip").as_str(),
        ));
        self.generate_label
            .set_text(&heelonvault_core::tr!("add-edit-ssh-generate-button"));
        self.generate_button.set_tooltip_text(Some(
            heelonvault_core::tr!("add-edit-ssh-generate-tooltip").as_str(),
        ));
        self.export_label
            .set_text(&heelonvault_core::tr!("add-edit-ssh-export-button"));
        self.export_button.set_tooltip_text(Some(
            heelonvault_core::tr!("add-edit-ssh-export-tooltip").as_str(),
        ));
        self.render_status();
        self.render_encryption();
        self.render_save_error();
        self.render_export_status();
    }

    /// The export pill (edit mode only): the editor wiring opens the dialog.
    pub(crate) fn export_button(&self) -> gtk4::Button {
        self.export_button.clone()
    }

    pub(crate) fn set_export_visible(&self, visible: bool) {
        self.export_button.set_visible(visible);
    }

    /// Forgets the previous export result (a new export is starting).
    pub(crate) fn reset_export_status(&self) {
        *self.export_outcome.borrow_mut() = None;
        self.render_export_status();
    }

    /// Renders the outcome of the last export: the exact written paths on
    /// success, a localized refusal reason on failure.
    pub(crate) fn show_export_result(&self, result: &Result<ExportReport, SshExportFailure>) {
        *self.export_outcome.borrow_mut() = Some(super::ssh_export::outcome_of(result));
        self.render_export_status();
    }

    fn render_export_status(&self) {
        self.export_status_label.remove_css_class("success");
        self.export_status_label.remove_css_class("error");
        let outcome = self.export_outcome.borrow().clone();
        let Some(outcome) = outcome else {
            self.export_status_label.set_visible(false);
            return;
        };
        let class = if matches!(outcome, SshExportOutcome::Done { .. }) {
            "success"
        } else {
            "error"
        };
        self.export_status_label.add_css_class(class);
        self.export_status_label
            .set_text(&super::ssh_export::outcome_message(&outcome));
        self.export_status_label.set_visible(true);
    }

    /// Edit mode: a key is stored, so the passphrase row stays reachable even when the key text
    /// is not pre-filled.
    pub(crate) fn set_has_stored_key(&self, stored: bool) {
        self.has_stored_key.set(stored);
        self.update_passphrase_row();
    }

    /// Shows a passphrase refusal of the save under the passphrase entry. Returns `false` for
    /// any other error, which the form reports itself.
    pub(crate) fn show_save_error(&self, error: &AppError) -> bool {
        let AppError::SshKeyRejected(rejection) = error else {
            return false;
        };
        self.rejection.set(Some(*rejection));
        self.render_save_error();
        self.update_passphrase_row();
        self.passphrase_entry.grab_focus();
        true
    }

    /// Forgets a previous passphrase refusal (new save attempt or edited key/passphrase).
    pub(crate) fn clear_save_error(&self) {
        if self.rejection.take().is_some() {
            self.render_save_error();
        }
    }

    fn render_save_error(&self) {
        match self.rejection.get() {
            Some(rejection) => {
                self.passphrase_error
                    .set_text(&rejection_save_message(rejection));
                self.passphrase_error_row.set_visible(true);
                self.passphrase_entry.add_css_class("error");
            }
            None => {
                self.passphrase_error_row.set_visible(false);
                self.passphrase_entry.remove_css_class("error");
            }
        }
    }

    fn update_encryption(&self) {
        // Read in place: no extra copy of the key text, nothing logged.
        let buffer = self.private_text.buffer();
        let text = buffer.text(&buffer.start_iter(), &buffer.end_iter(), false);
        let encrypted = ssh_key_file::encryption_status(text.as_str());
        if self.encrypted.replace(encrypted) != encrypted {
            self.render_encryption();
        }
        self.update_passphrase_row();
    }

    /// Badge and passphrase label for the encryption state of the key text.
    fn render_encryption(&self) {
        let encrypted = self.encrypted.get();
        match encrypted {
            Some(true) => {
                self.encryption_icon.set_icon_name(Some("hv-lock-symbolic"));
                self.encryption_label
                    .set_text(&heelonvault_core::tr!("add-edit-ssh-encrypted-badge"));
            }
            Some(false) => {
                self.encryption_icon.set_icon_name(Some("hv-key-symbolic"));
                self.encryption_label
                    .set_text(&heelonvault_core::tr!("add-edit-ssh-unencrypted-badge"));
            }
            None => {}
        }
        self.encryption_badge.set_visible(encrypted.is_some());
        toggle_class(
            &self.encryption_badge,
            "is-encrypted",
            encrypted == Some(true),
        );
        toggle_class(
            &self.encryption_badge,
            "is-unencrypted",
            encrypted == Some(false),
        );
        let label_key = if encrypted == Some(true) {
            "add-edit-ssh-passphrase-label-required"
        } else {
            "add-edit-ssh-passphrase-label"
        };
        self.passphrase_label
            .set_text(&heelonvault_core::tr!(label_key));
    }

    /// The passphrase row is hidden only when it cannot apply: the key is known to be
    /// unencrypted (or absent in creation) and nothing is typed or refused.
    fn update_passphrase_row(&self) {
        let has_text = !self.passphrase_entry.text().is_empty();
        let key_empty = self.private_text.buffer().char_count() == 0;
        let visible = has_text
            || self.rejection.get().is_some()
            || match self.encrypted.get() {
                Some(encrypted) => encrypted,
                None => !key_empty || self.has_stored_key.get(),
            };
        self.passphrase_row.set_visible(visible);
    }

    pub(crate) fn parent_window(&self) -> Option<gtk4::Window> {
        self.frame
            .root()
            .and_then(|root| root.downcast::<gtk4::Window>().ok())
    }

    fn choose_file(&self) {
        let chooser = gtk4::FileChooserNative::builder()
            .title(heelonvault_core::tr!("add-edit-ssh-import-choose-title").as_str())
            .action(gtk4::FileChooserAction::Open)
            .accept_label(heelonvault_core::tr!("add-edit-ssh-import-choose-accept").as_str())
            .cancel_label(heelonvault_core::tr!("add-edit-ssh-import-choose-cancel").as_str())
            .modal(true)
            .build();
        chooser.set_transient_for(self.parent_window().as_ref());
        let panel = self.clone();
        chooser.connect_response(move |dialog, response| {
            if response == gtk4::ResponseType::Accept
                && let Some(path) = dialog.file().and_then(|file| file.path())
            {
                panel.import_path(path);
            }
            dialog.destroy();
        });
        chooser.show();
    }

    /// Reads the chosen file off the main thread and fills the matching field.
    pub(crate) fn import_path(&self, path: PathBuf) {
        let generation = self.generation.get().wrapping_add(1);
        self.generation.set(generation);
        let panel = self.clone();
        let (sender, receiver) = tokio::sync::oneshot::channel();
        std::thread::spawn(move || {
            let result = ssh_key_file::read_file(&path).map(|imported| {
                // A private key conventionally sits next to its `.pub`: read the
                // sibling on the same worker thread so the pair comes from the
                // same folder.
                let sibling = match imported.kind {
                    KeyFileKind::PrivateKey { .. } => ssh_key_file::read_sibling_public_key(&path),
                    KeyFileKind::PublicKey => None,
                };
                (imported, sibling)
            });
            let _ = sender.send(result);
        });
        glib::MainContext::default().spawn_local(async move {
            let Ok(result) = receiver.await else {
                return;
            };
            if panel.generation.get() != generation {
                return;
            }
            panel.apply_import(result);
        });
    }

    fn apply_import(
        &self,
        result: Result<(ssh_key_file::ImportedKeyFile, Option<String>), KeyFileError>,
    ) {
        self.filling.set(true);
        let status = match result {
            Ok((imported, sibling_public)) => match imported.kind {
                KeyFileKind::PrivateKey { encrypted } => {
                    self.private_text
                        .buffer()
                        .set_text(imported.content.as_str());
                    // The sibling .pub replaces any previous content: keeping a
                    // stale public key would pair it with the wrong private key.
                    if let Some(public) = &sibling_public {
                        self.public_entry.set_text(public);
                    }
                    PanelStatus::PrivateKey {
                        encrypted,
                        public_found: sibling_public.is_some(),
                    }
                }
                KeyFileKind::PublicKey => {
                    self.public_entry.set_text(imported.content.trim());
                    PanelStatus::PublicKey
                }
            },
            Err(KeyFileError::Rejected(reason)) => PanelStatus::Rejected(reason),
            Err(KeyFileError::Io(_)) => PanelStatus::Unreadable,
        };
        self.filling.set(false);
        *self.status.borrow_mut() = status;
        self.render_status();
        // An encrypted key needs its passphrase next: take the user there.
        if matches!(
            status,
            PanelStatus::PrivateKey {
                encrypted: true,
                ..
            }
        ) && self.passphrase_entry.text().is_empty()
        {
            self.passphrase_entry.grab_focus();
        }
    }

    /// Generates a key pair off the main thread (the bcrypt KDF is CPU-heavy) and applies it
    /// like an import. Same generation scoping as [`Self::import_path`]: a late result of an
    /// obsolete request is dropped. The passphrase travels in `Zeroizing` memory, the same
    /// lifetime profile as the imported key content.
    pub(crate) fn start_generation(
        &self,
        passphrase: Option<zeroize::Zeroizing<String>>,
        comment: Option<String>,
    ) {
        let generation = self.generation.get().wrapping_add(1);
        self.generation.set(generation);
        let panel = self.clone();
        let (sender, receiver) = tokio::sync::oneshot::channel();
        std::thread::spawn(move || {
            let result = ssh_key_generate::generate_keypair(
                ssh_key_generate::SshKeyAlgorithm::Ed25519,
                passphrase.as_ref().map(|passphrase| passphrase.as_str()),
                comment.as_deref(),
            );
            let _ = sender.send((result, passphrase));
        });
        glib::MainContext::default().spawn_local(async move {
            let Ok((result, passphrase)) = receiver.await else {
                return;
            };
            if panel.generation.get() != generation {
                return;
            }
            panel.apply_generation(result, passphrase);
        });
    }

    /// Fills the fields from a generated pair, through the same guarded path as an import.
    /// A generated passphrase goes into the panel entry so the save seals it through the
    /// usual `PassphraseChange::Set` path.
    pub(crate) fn apply_generation(
        &self,
        result: Result<ssh_key_generate::GeneratedKeyPair, AppError>,
        passphrase: Option<zeroize::Zeroizing<String>>,
    ) {
        self.filling.set(true);
        let status = match result {
            Ok(pair) => {
                let encrypted = passphrase.is_some();
                self.private_text.buffer().set_text(pair.private_key());
                self.public_entry.set_text(pair.public_key());
                if let Some(passphrase) = passphrase {
                    self.passphrase_entry.set_text(passphrase.as_str());
                }
                PanelStatus::Generated { encrypted }
            }
            Err(_) => PanelStatus::GenerationFailed,
        };
        self.filling.set(false);
        *self.status.borrow_mut() = status;
        self.render_status();
        // Once the dialog is closed, take the user to the field that needs attention.
        match status {
            PanelStatus::Generated { encrypted: true } => {
                self.passphrase_entry.grab_focus();
            }
            PanelStatus::Generated { encrypted: false } => {
                self.public_entry.grab_focus();
            }
            _ => {}
        }
    }

    fn render_status(&self) {
        self.status_label.remove_css_class("error");
        self.status_label.remove_css_class("success");
        self.status_label.remove_css_class("warning");
        let text = match *self.status.borrow() {
            PanelStatus::None => {
                self.status_label.set_visible(false);
                return;
            }
            PanelStatus::PrivateKey {
                encrypted: false,
                public_found: true,
            } => {
                self.status_label.add_css_class("success");
                heelonvault_core::tr!("add-edit-ssh-import-done-pair")
            }
            PanelStatus::PrivateKey {
                encrypted: true,
                public_found: true,
            } => {
                self.status_label.add_css_class("success");
                heelonvault_core::tr!("add-edit-ssh-import-done-pair-encrypted")
            }
            PanelStatus::PrivateKey {
                encrypted: false,
                public_found: false,
            } => {
                // The private key is imported: a missing public key is a warning,
                // not a failure.
                self.status_label.add_css_class("warning");
                heelonvault_core::tr!("add-edit-ssh-import-done-private")
            }
            PanelStatus::PrivateKey {
                encrypted: true,
                public_found: false,
            } => {
                self.status_label.add_css_class("warning");
                heelonvault_core::tr!("add-edit-ssh-import-done-private-encrypted")
            }
            PanelStatus::PublicKey => {
                self.status_label.add_css_class("success");
                heelonvault_core::tr!("add-edit-ssh-import-done-public")
            }
            PanelStatus::Rejected(reason) => {
                self.status_label.add_css_class("error");
                rejection_message(reason)
            }
            PanelStatus::Unreadable => {
                self.status_label.add_css_class("error");
                heelonvault_core::tr!("add-edit-ssh-import-error-unreadable")
            }
            PanelStatus::Generated { encrypted: false } => {
                self.status_label.add_css_class("success");
                heelonvault_core::tr!("add-edit-ssh-generate-done")
            }
            PanelStatus::Generated { encrypted: true } => {
                self.status_label.add_css_class("success");
                heelonvault_core::tr!("add-edit-ssh-generate-done-encrypted")
            }
            PanelStatus::GenerationFailed => {
                self.status_label.add_css_class("error");
                heelonvault_core::tr!("add-edit-ssh-generate-error")
            }
        };
        self.status_label.set_text(&text);
        self.status_label.set_visible(true);
    }
}

fn toggle_class(widget: &impl IsA<gtk4::Widget>, class: &str, on: bool) {
    if on {
        widget.add_css_class(class);
    } else {
        widget.remove_css_class(class);
    }
}

fn rejection_message(reason: KeyFileRejection) -> String {
    match reason {
        KeyFileRejection::Empty => heelonvault_core::tr!("add-edit-ssh-import-error-empty"),
        KeyFileRejection::TooLarge => heelonvault_core::i18n::tr_args(
            "add-edit-ssh-import-error-too-large",
            &[("max", I18nArg::Num(max_size_mib()))],
        ),
        KeyFileRejection::NotAFile => heelonvault_core::tr!("add-edit-ssh-import-error-not-a-file"),
        KeyFileRejection::NotUtf8 => heelonvault_core::tr!("add-edit-ssh-import-error-not-utf8"),
        KeyFileRejection::Unrecognized => {
            heelonvault_core::tr!("add-edit-ssh-import-error-unrecognized")
        }
    }
}

fn max_size_mib() -> i64 {
    i64::try_from(MAX_KEY_FILE_BYTES / (1024 * 1024)).unwrap_or(i64::MAX)
}

/// Localized message for a passphrase refusal of the save.
fn rejection_save_message(rejection: SshKeyRejection) -> String {
    match rejection {
        SshKeyRejection::PassphraseMismatch => {
            heelonvault_core::tr!("add-edit-ssh-error-passphrase-mismatch")
        }
        SshKeyRejection::PassphraseNotNeeded => {
            heelonvault_core::tr!("add-edit-ssh-error-passphrase-not-needed")
        }
        SshKeyRejection::PassphraseRequired => {
            heelonvault_core::tr!("add-edit-ssh-error-passphrase-required")
        }
    }
}

/// Import outcomes, field filling, sibling public key pickup and status
/// re-rendering of the SSH key panel.
#[cfg(test)]
pub(crate) fn native_ssh_panel_scenario() -> Result<(), Box<dyn std::error::Error>> {
    fn pump_until(mut done: impl FnMut() -> bool) -> Result<(), Box<dyn std::error::Error>> {
        let context = glib::MainContext::default();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while !done() {
            if std::time::Instant::now() > deadline {
                return Err("timed out waiting for the SSH key import".into());
            }
            context.iteration(false);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        Ok(())
    }

    fn buffer_text(view: &gtk4::TextView) -> String {
        let buffer = view.buffer();
        buffer
            .text(&buffer.start_iter(), &buffer.end_iter(), false)
            .to_string()
    }

    // Resets the status before each import: two imports can produce the same
    // status shape, and pumping on the previous one would race the worker.
    fn import(panel: &SshKeyPanel, path: &std::path::Path) {
        *panel.status.borrow_mut() = PanelStatus::None;
        panel.import_path(path.to_path_buf());
    }

    // Same reset for a generation request.
    fn generate(panel: &SshKeyPanel, passphrase: Option<&str>, comment: Option<&str>) {
        *panel.status.borrow_mut() = PanelStatus::None;
        panel.start_generation(
            passphrase.map(|passphrase| zeroize::Zeroizing::new(passphrase.to_string())),
            comment.map(str::to_string),
        );
    }

    let private_content = "-----BEGIN OPENSSH PRIVATE KEY-----\nb3BlbnNzaC1rZXktdjEAAAAABG5vbmUAAAAEbm9uZQAAAAAAAAABAAAAA3B1YgAAAAA=\n-----END OPENSSH PRIVATE KEY-----\n";
    let public_content = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAISynthetic user@host\n";
    let encrypted_content = "-----BEGIN RSA PRIVATE KEY-----\nProc-Type: 4,ENCRYPTED\n\nsynthetic\n-----END RSA PRIVATE KEY-----\n";
    let encrypted_public_content = "ssh-rsa AAAAB3NzaC1yc2EAAAADAQABAAABgQCSynthetic user@host\n";
    // Throwaway OpenSSH container encrypted with aes256-ctr (ssh-keygen
    // vector); it protects nothing.
    let openssh_encrypted_content = "-----BEGIN OPENSSH PRIVATE KEY-----\nb3BlbnNzaC1rZXktdjEAAAAACmFlczI1Ni1jdHIAAAAGYmNyeXB0AAAAGAAAABANXWRav5\nwtJaqv/VkLQyTTAAAAIAAAAAEAAAAzAAAAC3NzaC1lZDI1NTE5AAAAIBbsgxQrEvNeDidN\naZAaV+zOL50nM9o6UaFrJHMNWMNzAAAAoAuAia8K67mIrZmYoKR2EWpfCkxZJ6+5RrqJa7\nyra+ktDM2I+7ZqmdLU05bQccSE8sRte9zldgavqtGHBLVGBU2KgL8S1G1oQ42LBukte0sa\nFUK3Ywxq1UW7id2jFNGIrx7bYYisCv0h0Qf3MHb7z6vbVnf3dHalIvcMzrWgNxtHPPIft9\n74IVSSWFlSYcSistxVBbey4/AbegnW/rVNV+M=\n-----END OPENSSH PRIVATE KEY-----\n";

    let dir = std::env::temp_dir().join(format!("heelonvault-ssh-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&dir)?;
    // A pair: the private key and its conventional .pub sibling.
    let private = dir.join("id_ed25519");
    std::fs::write(&private, private_content)?;
    std::fs::write(dir.join("id_ed25519.pub"), public_content)?;
    // A passphrase-protected private key, with its .pub sibling.
    let encrypted = dir.join("id_rsa");
    std::fs::write(&encrypted, encrypted_content)?;
    std::fs::write(dir.join("id_rsa.pub"), encrypted_public_content)?;
    // Private keys without their .pub sibling.
    let solo_dir = dir.join("solo");
    std::fs::create_dir(&solo_dir)?;
    let solo = solo_dir.join("id_ed25519");
    std::fs::write(&solo, private_content)?;
    let encrypted_solo = solo_dir.join("id_rsa");
    std::fs::write(&encrypted_solo, encrypted_content)?;
    // A private key whose .pub sibling is not a public key.
    let bogus_dir = dir.join("bogus");
    std::fs::create_dir(&bogus_dir)?;
    let bogus = bogus_dir.join("id_ed25519");
    std::fs::write(&bogus, private_content)?;
    std::fs::write(bogus_dir.join("id_ed25519.pub"), "not a key\n")?;
    // A file that is not a key at all.
    let garbage = dir.join("notes.txt");
    std::fs::write(&garbage, "not a key\n")?;
    // An OpenSSH-format encrypted private key, without its .pub sibling.
    let openssh_encrypted = solo_dir.join("id_enc");
    std::fs::write(&openssh_encrypted, openssh_encrypted_content)?;

    let panel = SshKeyPanel::new();
    assert!(!panel.status_label.is_visible());
    assert!(!panel.encryption_badge.is_visible());
    assert!(buffer_text(&panel.private_text).is_empty());
    // Creation without a key: no passphrase to ask for yet.
    assert!(!panel.passphrase_row.is_visible());

    // 1. A private key picks up its .pub sibling and fills both fields,
    //    replacing any stale public key. The badge shows the key is not
    //    encrypted.
    panel.public_entry.set_text("ssh-rsa STALE stale@host");
    import(&panel, &private);
    pump_until(|| {
        matches!(
            *panel.status.borrow(),
            PanelStatus::PrivateKey {
                encrypted: false,
                public_found: true
            }
        )
    })?;
    assert_eq!(buffer_text(&panel.private_text), private_content);
    assert_eq!(panel.public_entry.text(), public_content.trim());
    assert!(panel.status_label.has_css_class("success"));
    assert_eq!(
        panel.status_label.text().as_str(),
        heelonvault_core::tr!("add-edit-ssh-import-done-pair")
    );
    assert!(panel.encryption_badge.is_visible());
    assert_eq!(
        panel.encryption_icon.icon_name().as_deref(),
        Some("hv-key-symbolic")
    );
    assert_eq!(
        panel.encryption_label.text().as_str(),
        heelonvault_core::tr!("add-edit-ssh-unencrypted-badge")
    );
    // An unencrypted key takes no passphrase: the row is hidden.
    assert!(!panel.passphrase_row.is_visible());

    // 2. Without the sibling, the private key is imported with a warning and
    //    the public field is left untouched.
    import(&panel, &solo);
    pump_until(|| {
        matches!(
            *panel.status.borrow(),
            PanelStatus::PrivateKey {
                encrypted: false,
                public_found: false
            }
        )
    })?;
    assert!(panel.status_label.has_css_class("warning"));
    assert_eq!(
        panel.status_label.text().as_str(),
        heelonvault_core::tr!("add-edit-ssh-import-done-private")
    );
    assert_eq!(
        panel.public_entry.text(),
        public_content.trim(),
        "no sibling: the public field is not cleared"
    );

    // 3. An unusable sibling (.pub that is not a public key) warns like a
    //    missing one.
    import(&panel, &bogus);
    pump_until(|| {
        matches!(
            *panel.status.borrow(),
            PanelStatus::PrivateKey {
                encrypted: false,
                public_found: false
            }
        )
    })?;
    assert!(panel.status_label.has_css_class("warning"));

    // 4. A passphrase-protected key with its sibling: encrypted hint and pair.
    import(&panel, &encrypted);
    pump_until(|| {
        matches!(
            *panel.status.borrow(),
            PanelStatus::PrivateKey {
                encrypted: true,
                public_found: true
            }
        )
    })?;
    assert_eq!(buffer_text(&panel.private_text), encrypted_content);
    assert_eq!(panel.public_entry.text(), encrypted_public_content.trim());
    assert!(panel.status_label.has_css_class("success"));
    assert_eq!(
        panel.status_label.text().as_str(),
        heelonvault_core::tr!("add-edit-ssh-import-done-pair-encrypted")
    );
    // An encrypted key requires its passphrase, right under the key.
    assert!(panel.passphrase_row.is_visible());
    assert_eq!(
        panel.passphrase_label.text().as_str(),
        heelonvault_core::tr!("add-edit-ssh-passphrase-label-required")
    );

    // 5. A passphrase-protected key without its sibling: both hints.
    import(&panel, &encrypted_solo);
    pump_until(|| {
        matches!(
            *panel.status.borrow(),
            PanelStatus::PrivateKey {
                encrypted: true,
                public_found: false
            }
        )
    })?;
    assert!(panel.status_label.has_css_class("warning"));
    assert_eq!(
        panel.status_label.text().as_str(),
        heelonvault_core::tr!("add-edit-ssh-import-done-private-encrypted")
    );

    // 6. An OpenSSH-format encrypted key: the container parse detects the
    //    encryption (no ENCRYPTED marker in this format) and the badge shows
    //    the lock.
    import(&panel, &openssh_encrypted);
    pump_until(|| {
        matches!(
            *panel.status.borrow(),
            PanelStatus::PrivateKey {
                encrypted: true,
                public_found: false
            }
        )
    })?;
    assert_eq!(buffer_text(&panel.private_text), openssh_encrypted_content);
    assert!(panel.encryption_badge.is_visible());
    assert_eq!(
        panel.encryption_icon.icon_name().as_deref(),
        Some("hv-lock-symbolic")
    );
    assert_eq!(
        panel.encryption_label.text().as_str(),
        heelonvault_core::tr!("add-edit-ssh-encrypted-badge")
    );

    // 7. A public key imported directly fills only the public field; the badge
    //    still describes the private key text, which is unchanged.
    import(&panel, &dir.join("id_ed25519.pub"));
    pump_until(|| matches!(*panel.status.borrow(), PanelStatus::PublicKey))?;
    assert_eq!(panel.public_entry.text(), public_content.trim());
    assert!(panel.status_label.has_css_class("success"));
    assert_eq!(buffer_text(&panel.private_text), openssh_encrypted_content);
    assert!(panel.encryption_badge.has_css_class("is-encrypted"));

    // 8. A file that is not a key is refused.
    import(&panel, &garbage);
    pump_until(|| {
        matches!(
            *panel.status.borrow(),
            PanelStatus::Rejected(KeyFileRejection::Unrecognized)
        )
    })?;
    assert!(panel.status_label.has_css_class("error"));

    // 9. A language change re-renders the last status in the new language.
    let language = heelonvault_core::i18n::current_language();
    for lang in ["fr", "en"] {
        assert!(heelonvault_core::i18n::set_language(lang));
        panel.refresh_i18n();
        assert_eq!(
            panel.status_label.text().as_str(),
            heelonvault_core::tr!("add-edit-ssh-import-error-unrecognized")
        );
    }
    assert!(heelonvault_core::i18n::set_language(&language));

    // 10. A pasted key is read live, without an import: the badge, the hand edit
    //     clearing the import status, and the passphrase row follow the text.
    panel.private_text.buffer().set_text(private_content);
    assert!(
        !panel.status_label.is_visible(),
        "a hand edit drops the import status"
    );
    assert!(panel.encryption_badge.has_css_class("is-unencrypted"));
    assert!(!panel.passphrase_row.is_visible());
    panel.private_text.buffer().set_text(encrypted_content);
    assert!(panel.encryption_badge.has_css_class("is-encrypted"));
    assert!(panel.passphrase_row.is_visible());
    panel.private_text.buffer().set_text("");
    assert!(!panel.encryption_badge.is_visible());
    assert!(!panel.passphrase_row.is_visible());
    // Edit mode keeps the row reachable for a stored key that is not pre-filled.
    panel.set_has_stored_key(true);
    assert!(panel.passphrase_row.is_visible());
    panel.set_has_stored_key(false);

    // 11. A refused passphrase is shown under the entry, follows a language
    //     change, and is cleared as soon as the passphrase is edited; other
    //     errors are left to the form.
    panel.private_text.buffer().set_text(encrypted_content);
    assert!(!panel.show_save_error(&AppError::Internal));
    assert!(!panel.passphrase_error_row.is_visible());
    assert!(panel.show_save_error(&AppError::SshKeyRejected(
        SshKeyRejection::PassphraseMismatch
    )));
    assert!(panel.passphrase_error_row.is_visible());
    assert!(panel.passphrase_entry.has_css_class("error"));
    for lang in ["fr", "en"] {
        assert!(heelonvault_core::i18n::set_language(lang));
        panel.refresh_i18n();
        assert_eq!(
            panel.passphrase_error.text().as_str(),
            heelonvault_core::tr!("add-edit-ssh-error-passphrase-mismatch")
        );
    }
    assert!(heelonvault_core::i18n::set_language(&language));
    panel.passphrase_entry.set_text("another try");
    assert!(!panel.passphrase_error_row.is_visible());
    assert!(!panel.passphrase_entry.has_css_class("error"));
    // A refusal on an unencrypted key keeps the row visible to fix it.
    panel.private_text.buffer().set_text(private_content);
    panel.passphrase_entry.set_text("");
    assert!(!panel.passphrase_row.is_visible());
    assert!(panel.show_save_error(&AppError::SshKeyRejected(
        SshKeyRejection::PassphraseNotNeeded
    )));
    assert!(panel.passphrase_row.is_visible());
    panel.clear_save_error();
    assert!(!panel.passphrase_error_row.is_visible());

    // 12. A generation without passphrase fills both fields through the guarded
    //     path, keeps the comment on the public line, and takes no passphrase.
    generate(&panel, None, Some("scenario@host"));
    pump_until(|| {
        matches!(
            *panel.status.borrow(),
            PanelStatus::Generated { encrypted: false }
        )
    })?;
    let generated_private = buffer_text(&panel.private_text);
    assert!(generated_private.starts_with("-----BEGIN OPENSSH PRIVATE KEY-----"));
    assert!(panel.public_entry.text().starts_with("ssh-ed25519 "));
    assert!(panel.public_entry.text().ends_with(" scenario@host"));
    assert!(panel.status_label.has_css_class("success"));
    assert_eq!(
        panel.status_label.text().as_str(),
        heelonvault_core::tr!("add-edit-ssh-generate-done")
    );
    assert!(panel.encryption_badge.has_css_class("is-unencrypted"));
    assert!(!panel.passphrase_row.is_visible());
    assert_eq!(
        heelonvault_core::services::ssh_key_verify::check_passphrase(&generated_private, "x"),
        heelonvault_core::services::ssh_key_verify::PassphraseCheck::NotEncrypted
    );

    // 13. A generation with a passphrase fills the passphrase entry so the save
    //     seals it, shows the lock badge, and the key opens with that passphrase.
    generate(&panel, Some("scenario-passphrase"), None);
    pump_until(|| {
        matches!(
            *panel.status.borrow(),
            PanelStatus::Generated { encrypted: true }
        )
    })?;
    let generated_encrypted = buffer_text(&panel.private_text);
    assert_eq!(panel.passphrase_entry.text(), "scenario-passphrase");
    assert!(panel.passphrase_row.is_visible());
    assert_eq!(
        panel.passphrase_label.text().as_str(),
        heelonvault_core::tr!("add-edit-ssh-passphrase-label-required")
    );
    assert!(panel.encryption_badge.has_css_class("is-encrypted"));
    assert_eq!(
        panel.encryption_icon.icon_name().as_deref(),
        Some("hv-lock-symbolic")
    );
    assert_eq!(
        panel.status_label.text().as_str(),
        heelonvault_core::tr!("add-edit-ssh-generate-done-encrypted")
    );
    assert_eq!(
        heelonvault_core::services::ssh_key_verify::check_passphrase(
            &generated_encrypted,
            "scenario-passphrase"
        ),
        heelonvault_core::services::ssh_key_verify::PassphraseCheck::Verified
    );
    assert_eq!(
        heelonvault_core::services::ssh_key_verify::check_passphrase(&generated_encrypted, "no"),
        heelonvault_core::services::ssh_key_verify::PassphraseCheck::Mismatch
    );

    // 14. A language change re-renders the generated status, and a hand edit
    //     clears it like an import status.
    for lang in ["fr", "en"] {
        assert!(heelonvault_core::i18n::set_language(lang));
        panel.refresh_i18n();
        assert_eq!(
            panel.status_label.text().as_str(),
            heelonvault_core::tr!("add-edit-ssh-generate-done-encrypted")
        );
    }
    assert!(heelonvault_core::i18n::set_language(&language));
    panel.private_text.buffer().set_text("");
    assert!(!panel.status_label.is_visible());

    // 15. The export pill is hidden in creation and shown on demand; a success
    //     renders the exact written paths, following a language change.
    assert!(!panel.export_button.is_visible());
    assert!(!panel.export_status_label.is_visible());
    panel.set_export_visible(true);
    assert!(panel.export_button.is_visible());
    let report = ExportReport {
        directory: dir.clone(),
        private_key_path: dir.join("id_ed25519"),
        public_key_path: Some(dir.join("id_ed25519.pub")),
    };
    panel.show_export_result(&Ok(report));
    assert!(panel.export_status_label.is_visible());
    assert!(panel.export_status_label.has_css_class("success"));
    assert!(
        panel.export_status_label.text().contains("id_ed25519.pub"),
        "the success message names both written files"
    );
    for lang in ["fr", "en"] {
        assert!(heelonvault_core::i18n::set_language(lang));
        panel.refresh_i18n();
        assert!(panel.export_status_label.has_css_class("success"));
        assert!(panel.export_status_label.text().contains("id_ed25519.pub"));
    }
    assert!(heelonvault_core::i18n::set_language(&language));

    // 16. A refusal renders the localized reason, and a private-only success
    //     names only the private file.
    panel.show_export_result(&Err(SshExportFailure::Refused(
        heelonvault_core::services::ssh_key_export::ExportRejection::AlreadyExists,
    )));
    assert!(panel.export_status_label.has_css_class("error"));
    assert_eq!(
        panel.export_status_label.text().as_str(),
        heelonvault_core::tr!("add-edit-ssh-export-error-exists")
    );
    let private_only = ExportReport {
        directory: dir.clone(),
        private_key_path: dir.join("id_ed25519"),
        public_key_path: None,
    };
    panel.show_export_result(&Ok(private_only));
    assert!(panel.export_status_label.has_css_class("success"));
    assert!(
        !panel.export_status_label.text().contains(".pub"),
        "no public file was written, none is named"
    );

    // 17. A new export drops the previous result message.
    panel.reset_export_status();
    assert!(!panel.export_status_label.is_visible());

    std::fs::remove_dir_all(&dir)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_passphrase_refusals_to_translated_messages() {
        for (rejection, key) in [
            (
                SshKeyRejection::PassphraseMismatch,
                "add-edit-ssh-error-passphrase-mismatch",
            ),
            (
                SshKeyRejection::PassphraseNotNeeded,
                "add-edit-ssh-error-passphrase-not-needed",
            ),
            (
                SshKeyRejection::PassphraseRequired,
                "add-edit-ssh-error-passphrase-required",
            ),
        ] {
            assert_eq!(
                rejection_save_message(rejection),
                heelonvault_core::tr!(key)
            );
        }
    }
}
