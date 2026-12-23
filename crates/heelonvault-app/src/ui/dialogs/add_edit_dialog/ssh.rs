//! SSH key panel of the secret editor: private key, public key, passphrase and file import.
//!
//! The import reads the chosen file on a worker thread through
//! `heelonvault_core::services::ssh_key_file` (size-capped, UTF-8, detected from its content)
//! and fills the matching field: a private key fills the private key text, a public key the
//! public key entry, and an encrypted private key invites filling the passphrase. A private
//! key also picks up its conventional `.pub` sibling (`<name>.pub` in the same folder, read
//! on the same worker thread) to fill the public key entry; when no usable sibling exists, a
//! warning message invites importing or pasting the public key. Like the pasted value, an
//! imported private key lives only in the editor widgets until it is saved (encrypted with
//! the vault key). The file content and path never reach logs, and the source file is never
//! modified.

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;

use gtk4::prelude::*;
use gtk4::{Align, Orientation, glib};
use heelonvault_core::errors::AppError;
use heelonvault_core::i18n::I18nArg;
use heelonvault_core::services::ssh_key_file::{
    self, KeyFileError, KeyFileKind, KeyFileRejection, MAX_KEY_FILE_BYTES,
};
use heelonvault_core::services::ssh_key_verify::SshKeyRejection;

/// Outcome of the last import, kept to re-render it after a language change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ImportStatus {
    None,
    PrivateKey {
        encrypted: bool,
        /// Whether the conventional `.pub` sibling filled the public key entry.
        public_found: bool,
    },
    PublicKey,
    Rejected(KeyFileRejection),
    Unreadable,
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
    import_button: gtk4::Button,
    encryption_badge: gtk4::Box,
    encryption_icon: gtk4::Image,
    encryption_label: gtk4::Label,
    status_label: gtk4::Label,
    status: Rc<RefCell<ImportStatus>>,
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

        let import_button = gtk4::Button::new();
        import_button.add_css_class("secondary-pill");
        import_button.add_css_class("ssh-import-button");

        // Encryption state of the imported key: lock when encrypted, key when
        // not. Shown after a private key import, retranslated on language
        // change like the rest of the panel.
        let encryption_icon = gtk4::Image::from_icon_name("hv-key-symbolic");
        encryption_icon.set_pixel_size(14);
        let encryption_label = gtk4::Label::new(None);
        encryption_label.add_css_class("ssh-encryption-badge-label");
        let encryption_badge = gtk4::Box::new(Orientation::Horizontal, 4);
        encryption_badge.add_css_class("ssh-encryption-badge");
        encryption_badge.append(&encryption_icon);
        encryption_badge.append(&encryption_label);
        encryption_badge.set_visible(false);

        let private_label_row = gtk4::Box::new(Orientation::Horizontal, 8);
        private_label_row.append(&private_label);
        private_label_row.append(&encryption_badge);
        private_label_row.append(&import_button);

        let private_key_scrolled = gtk4::ScrolledWindow::builder()
            .min_content_height(120)
            .hscrollbar_policy(gtk4::PolicyType::Never)
            .build();

        let private_text = gtk4::TextView::new();
        private_text.set_wrap_mode(gtk4::WrapMode::WordChar);
        private_text.add_css_class("dialog-ssh-private-key-text");
        private_key_scrolled.set_child(Some(&private_text));

        let public_label = gtk4::Label::new(None);
        public_label.add_css_class("field-label");
        public_label.set_halign(Align::Start);
        let public_entry = gtk4::Entry::new();
        public_entry.add_css_class("dialog-ssh-public-entry");
        let public_row = gtk4::Box::builder()
            .orientation(Orientation::Vertical)
            .spacing(6)
            .build();
        public_row.append(&public_label);
        public_row.append(&public_entry);

        // The passphrase is a secret: masked like the API token, with the eye to reveal it.
        let passphrase_label = gtk4::Label::new(None);
        passphrase_label.add_css_class("field-label");
        passphrase_label.set_halign(Align::Start);
        let passphrase_entry = gtk4::PasswordEntry::builder().show_peek_icon(true).build();
        passphrase_entry.add_css_class("dialog-ssh-passphrase-entry");
        let passphrase_row = gtk4::Box::builder()
            .orientation(Orientation::Vertical)
            .spacing(6)
            .build();
        passphrase_row.append(&passphrase_label);
        passphrase_row.append(&passphrase_entry);

        let status_label = gtk4::Label::new(None);
        status_label.set_wrap(true);
        status_label.set_xalign(0.0);
        status_label.add_css_class("ssh-import-status");
        status_label.set_visible(false);

        box_widget.append(&private_label_row);
        box_widget.append(&private_key_scrolled);
        box_widget.append(&public_row);
        box_widget.append(&passphrase_row);
        box_widget.append(&status_label);
        frame.set_child(Some(&box_widget));

        let panel = Self {
            frame,
            private_text,
            public_entry,
            passphrase_entry,
            private_label,
            public_label,
            passphrase_label,
            import_button,
            encryption_badge,
            encryption_icon,
            encryption_label,
            status_label,
            status: Rc::new(RefCell::new(ImportStatus::None)),
            generation: Rc::new(Cell::new(0)),
        };
        {
            let panel = panel.clone();
            let import_button = panel.import_button.clone();
            import_button.connect_clicked(move |_| panel.choose_file());
        }
        panel.refresh_i18n();
        panel
    }

    pub(crate) fn refresh_i18n(&self) {
        self.private_label
            .set_text(&heelonvault_core::tr!("add-edit-ssh-private-label"));
        self.public_label
            .set_text(&heelonvault_core::tr!("add-edit-ssh-public-label"));
        self.public_entry.set_placeholder_text(Some(
            heelonvault_core::tr!("add-edit-ssh-public-placeholder").as_str(),
        ));
        self.passphrase_label
            .set_text(&heelonvault_core::tr!("add-edit-ssh-passphrase-label"));
        self.passphrase_entry.set_placeholder_text(Some(
            heelonvault_core::tr!("add-edit-ssh-passphrase-placeholder").as_str(),
        ));
        self.import_button
            .set_label(&heelonvault_core::tr!("add-edit-ssh-import-button"));
        self.render_status();
    }

    fn parent_window(&self) -> Option<gtk4::Window> {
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
        let status = match result {
            Ok((imported, sibling_public)) => match imported.kind {
                KeyFileKind::PrivateKey { encrypted } => {
                    self.private_text
                        .buffer()
                        .set_text(imported.content.as_str());
                    if let Some(public) = sibling_public {
                        // The sibling .pub replaces any previous content: keeping a
                        // stale public key would pair it with the wrong private key.
                        self.public_entry.set_text(&public);
                        ImportStatus::PrivateKey {
                            encrypted,
                            public_found: true,
                        }
                    } else {
                        ImportStatus::PrivateKey {
                            encrypted,
                            public_found: false,
                        }
                    }
                }
                KeyFileKind::PublicKey => {
                    self.public_entry.set_text(imported.content.trim());
                    ImportStatus::PublicKey
                }
            },
            Err(KeyFileError::Rejected(reason)) => ImportStatus::Rejected(reason),
            Err(KeyFileError::Io(_)) => ImportStatus::Unreadable,
        };
        *self.status.borrow_mut() = status;
        self.render_status();
    }

    fn render_status(&self) {
        self.status_label.remove_css_class("error");
        self.status_label.remove_css_class("success");
        self.status_label.remove_css_class("warning");
        let text = match *self.status.borrow() {
            ImportStatus::None => {
                self.status_label.set_visible(false);
                return;
            }
            ImportStatus::PrivateKey {
                encrypted: false,
                public_found: true,
            } => {
                self.status_label.add_css_class("success");
                heelonvault_core::tr!("add-edit-ssh-import-done-pair")
            }
            ImportStatus::PrivateKey {
                encrypted: true,
                public_found: true,
            } => {
                self.status_label.add_css_class("success");
                heelonvault_core::tr!("add-edit-ssh-import-done-pair-encrypted")
            }
            ImportStatus::PrivateKey {
                encrypted: false,
                public_found: false,
            } => {
                // The private key is imported: a missing public key is a warning,
                // not a failure.
                self.status_label.add_css_class("warning");
                heelonvault_core::tr!("add-edit-ssh-import-done-private")
            }
            ImportStatus::PrivateKey {
                encrypted: true,
                public_found: false,
            } => {
                self.status_label.add_css_class("warning");
                heelonvault_core::tr!("add-edit-ssh-import-done-private-encrypted")
            }
            ImportStatus::PublicKey => {
                self.status_label.add_css_class("success");
                heelonvault_core::tr!("add-edit-ssh-import-done-public")
            }
            ImportStatus::Rejected(reason) => {
                self.status_label.add_css_class("error");
                rejection_message(reason)
            }
            ImportStatus::Unreadable => {
                self.status_label.add_css_class("error");
                heelonvault_core::tr!("add-edit-ssh-import-error-unreadable")
            }
        };
        self.status_label.set_text(&text);
        self.status_label.set_visible(true);
        self.render_encryption_badge();
    }

    /// Shows the encryption state of the last imported private key: a lock
    /// when the key is encrypted, a key icon when it is not. Hidden for other
    /// import outcomes.
    fn render_encryption_badge(&self) {
        let encrypted = match *self.status.borrow() {
            ImportStatus::PrivateKey { encrypted, .. } => Some(encrypted),
            _ => None,
        };
        match encrypted {
            Some(true) => {
                self.encryption_icon.set_icon_name(Some("hv-lock-symbolic"));
                self.encryption_label
                    .set_text(&heelonvault_core::tr!("add-edit-ssh-encrypted-badge"));
                self.encryption_badge.set_visible(true);
            }
            Some(false) => {
                self.encryption_icon.set_icon_name(Some("hv-key-symbolic"));
                self.encryption_label
                    .set_text(&heelonvault_core::tr!("add-edit-ssh-unencrypted-badge"));
                self.encryption_badge.set_visible(true);
            }
            None => self.encryption_badge.set_visible(false),
        }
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

/// Localized message for a failed save of an SSH key, if the error is about
/// the passphrase check.
pub(crate) fn save_error_message(error: &AppError) -> Option<String> {
    match error {
        AppError::SshKeyRejected(SshKeyRejection::PassphraseMismatch) => Some(
            heelonvault_core::tr!("add-edit-ssh-error-passphrase-mismatch"),
        ),
        AppError::SshKeyRejected(SshKeyRejection::PassphraseNotNeeded) => Some(
            heelonvault_core::tr!("add-edit-ssh-error-passphrase-not-needed"),
        ),
        AppError::SshKeyRejected(SshKeyRejection::PassphraseRequired) => Some(
            heelonvault_core::tr!("add-edit-ssh-error-passphrase-required"),
        ),
        _ => None,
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
        *panel.status.borrow_mut() = ImportStatus::None;
        panel.import_path(path.to_path_buf());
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

    // 1. A private key picks up its .pub sibling and fills both fields,
    //    replacing any stale public key. The badge shows the key is not
    //    encrypted.
    panel.public_entry.set_text("ssh-rsa STALE stale@host");
    import(&panel, &private);
    pump_until(|| {
        matches!(
            *panel.status.borrow(),
            ImportStatus::PrivateKey {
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

    // 2. Without the sibling, the private key is imported with a warning and
    //    the public field is left untouched.
    import(&panel, &solo);
    pump_until(|| {
        matches!(
            *panel.status.borrow(),
            ImportStatus::PrivateKey {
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
            ImportStatus::PrivateKey {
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
            ImportStatus::PrivateKey {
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

    // 5. A passphrase-protected key without its sibling: both hints.
    import(&panel, &encrypted_solo);
    pump_until(|| {
        matches!(
            *panel.status.borrow(),
            ImportStatus::PrivateKey {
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
            ImportStatus::PrivateKey {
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

    // 7. A public key imported directly still fills only the public field and
    //    hides the encryption badge.
    import(&panel, &dir.join("id_ed25519.pub"));
    pump_until(|| matches!(*panel.status.borrow(), ImportStatus::PublicKey))?;
    assert_eq!(panel.public_entry.text(), public_content.trim());
    assert!(panel.status_label.has_css_class("success"));
    assert!(!panel.encryption_badge.is_visible());

    // 8. A file that is not a key is refused.
    import(&panel, &garbage);
    pump_until(|| {
        matches!(
            *panel.status.borrow(),
            ImportStatus::Rejected(KeyFileRejection::Unrecognized)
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

    std::fs::remove_dir_all(&dir)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_passphrase_errors_to_translated_messages() {
        let mismatch = AppError::SshKeyRejected(SshKeyRejection::PassphraseMismatch);
        assert_eq!(
            save_error_message(&mismatch).as_deref(),
            Some(heelonvault_core::tr!("add-edit-ssh-error-passphrase-mismatch").as_str())
        );
        let not_needed = AppError::SshKeyRejected(SshKeyRejection::PassphraseNotNeeded);
        assert_eq!(
            save_error_message(&not_needed).as_deref(),
            Some(heelonvault_core::tr!("add-edit-ssh-error-passphrase-not-needed").as_str())
        );
        let required = AppError::SshKeyRejected(SshKeyRejection::PassphraseRequired);
        assert_eq!(
            save_error_message(&required).as_deref(),
            Some(heelonvault_core::tr!("add-edit-ssh-error-passphrase-required").as_str())
        );
        assert!(save_error_message(&AppError::Internal).is_none());
    }
}
