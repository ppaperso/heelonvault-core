//! Export of a stored SSH key pair from the editor (edit mode only).
//!
//! The panel shows an "Export…" pill on the public key line while a stored
//! secret is being edited. It opens a small dialog pre-filled with the
//! default destination (`~/.ssh`, `%USERPROFILE%\.ssh` on Windows) and a file
//! name derived from the secret title, then runs the export on a worker
//! thread through [`export_ssh_keypair`]: the vault is opened again so access
//! is re-checked, the private key is decrypted into `SecretBox` memory only
//! for the duration of the write, and the pair is written through
//! `heelonvault_core::services::ssh_key_export` (no silent overwrite, symlink
//! refusal, permissions from creation). The panel renders the result
//! (`SshKeyPanel::show_export_result`) with the exact written paths on success
//! and a localized reason on refusal.
//!
//! Like the document export, the flow is recorded in the audit log
//! (`record_field_copy` with the `ssh_key_export` field), best-effort. The
//! private key material never reaches logs, and the exported file keeps
//! whatever protection the stored key has: a passphrase-protected key stays
//! encrypted on disk.

use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use gtk4::prelude::*;
use gtk4::{Align, Orientation};
use heelonvault_core::errors::AppError;
use heelonvault_core::i18n::I18nArg;
use heelonvault_core::models::SecretType;
use heelonvault_core::services::secret_service::SecretService;
use heelonvault_core::services::ssh_key_export::{
    self, ExportRejection, ExportReport, SshKeyExportError, SshKeyMaterial,
};
use heelonvault_core::services::vault_service::VaultService;
use secrecy::{ExposeSecret, SecretBox};
use tokio::runtime::Handle;
use zeroize::Zeroizing;

use super::ssh::SshKeyPanel;

/// Audit field recorded when a key pair is exported (mirrors the document export).
const AUDIT_EXPORT_FIELD: &str = "ssh_key_export";

/// Why an export failed, for the panel message.
pub(crate) enum SshExportFailure {
    /// The vault could not be opened or the secret decrypted (session ended,
    /// access revoked, not an SSH key secret…).
    Vault(AppError),
    /// The export policy refused the destination.
    Refused(ExportRejection),
    /// The file could not be written.
    Io(std::io::Error),
}

/// Cloneable summary of an export result, kept to re-render it after a
/// language change.
#[derive(Clone)]
pub(crate) enum SshExportOutcome {
    Done {
        private: PathBuf,
        public: Option<PathBuf>,
    },
    Failed(SshExportFailureKind),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SshExportFailureKind {
    Exists,
    Symlink,
    NotDirectory,
    InvalidName,
    HomeUnavailable,
    Io,
    Vault,
}

impl SshExportFailure {
    fn kind(&self) -> SshExportFailureKind {
        match self {
            Self::Vault(_) => SshExportFailureKind::Vault,
            Self::Refused(rejection) => match rejection {
                ExportRejection::AlreadyExists => SshExportFailureKind::Exists,
                ExportRejection::SymlinkRefused => SshExportFailureKind::Symlink,
                ExportRejection::NotADirectory => SshExportFailureKind::NotDirectory,
                ExportRejection::InvalidFileName => SshExportFailureKind::InvalidName,
                ExportRejection::HomeDirectoryUnavailable => SshExportFailureKind::HomeUnavailable,
            },
            Self::Io(_) => SshExportFailureKind::Io,
        }
    }
}

/// Summarizes a worker result into the cloneable outcome the panel keeps.
pub(crate) fn outcome_of(result: &Result<ExportReport, SshExportFailure>) -> SshExportOutcome {
    match result {
        Ok(report) => SshExportOutcome::Done {
            private: report.private_key_path.clone(),
            public: report.public_key_path.clone(),
        },
        Err(failure) => SshExportOutcome::Failed(failure.kind()),
    }
}

/// Localized message for a stored outcome: the exact written paths on success,
/// the refusal reason on failure.
pub(crate) fn outcome_message(outcome: &SshExportOutcome) -> String {
    match outcome {
        SshExportOutcome::Done { private, public } => {
            let private_text = private.to_string_lossy();
            match public {
                Some(public) => {
                    let public_text = public.to_string_lossy();
                    heelonvault_core::i18n::tr_args(
                        "add-edit-ssh-export-done-public",
                        &[
                            ("private", I18nArg::Str(private_text.as_ref())),
                            ("public", I18nArg::Str(public_text.as_ref())),
                        ],
                    )
                }
                None => heelonvault_core::i18n::tr_args(
                    "add-edit-ssh-export-done",
                    &[("private", I18nArg::Str(private_text.as_ref()))],
                ),
            }
        }
        SshExportOutcome::Failed(kind) => {
            let key = match kind {
                SshExportFailureKind::Exists => "add-edit-ssh-export-error-exists",
                SshExportFailureKind::Symlink => "add-edit-ssh-export-error-symlink",
                SshExportFailureKind::NotDirectory => "add-edit-ssh-export-error-not-directory",
                SshExportFailureKind::InvalidName => "add-edit-ssh-export-error-invalid-name",
                SshExportFailureKind::HomeUnavailable => "add-edit-ssh-export-error-home",
                SshExportFailureKind::Io => "add-edit-ssh-export-error-io",
                SshExportFailureKind::Vault => "add-edit-ssh-export-error-vault",
            };
            heelonvault_core::tr!(key)
        }
    }
}

/// Decrypts a stored SSH key pair and writes it to `directory` on a worker
/// thread.
///
/// The vault is opened again so access is re-checked; the private key stays in
/// `SecretBox` memory and is only lent to the core export, which applies the
/// destination policy. The public line is read from the stored metadata, like
/// the TOTP copy flow reads it. The export is recorded in the audit log,
/// best-effort like the document export.
#[allow(clippy::too_many_arguments)]
pub(crate) fn export_ssh_keypair<TSecret, TVault>(
    runtime: Handle,
    secret_service: Arc<TSecret>,
    vault_service: Arc<TVault>,
    user_id: uuid::Uuid,
    master_key: Zeroizing<Vec<u8>>,
    vault_id: uuid::Uuid,
    secret_id: uuid::Uuid,
    title: String,
    directory: PathBuf,
    file_name: String,
) -> tokio::sync::oneshot::Receiver<Result<ExportReport, SshExportFailure>>
where
    TSecret: SecretService + Send + Sync + 'static,
    TVault: VaultService + Send + Sync + 'static,
{
    let (sender, receiver) = tokio::sync::oneshot::channel();
    std::thread::spawn(move || {
        let result = runtime.block_on(async move {
            let vault_key = vault_service
                .open_vault_for_user(
                    user_id,
                    vault_id,
                    SecretBox::new(Box::new(master_key.to_vec())),
                )
                .await
                .map_err(SshExportFailure::Vault)?;
            drop(master_key);
            let decrypted = secret_service
                .get_secret(secret_id, vault_key)
                .await
                .map_err(SshExportFailure::Vault)?;
            if !matches!(decrypted.secret_type, SecretType::SshKey) {
                return Err(SshExportFailure::Vault(AppError::Validation(
                    "not an SSH key secret".to_string(),
                )));
            }
            // The public line rides in the metadata, read like the TOTP copy flow does.
            let public_line = secret_service
                .list_by_vault(vault_id)
                .await
                .map_err(SshExportFailure::Vault)?
                .into_iter()
                .find(|item| item.id == secret_id)
                .and_then(|item| item.metadata_json)
                .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok())
                .and_then(|value| {
                    value
                        .get("ssh_public_key")
                        .and_then(serde_json::Value::as_str)
                        .map(str::to_string)
                });
            let private_text = std::str::from_utf8(decrypted.secret_value.expose_secret())
                .map_err(|_| {
                    SshExportFailure::Vault(AppError::Validation(
                        "SSH key is not valid UTF-8".to_string(),
                    ))
                })?;
            let material = SshKeyMaterial::new(private_text, public_line.as_deref());
            let report = ssh_key_export::export_keypair(&directory, &file_name, &material)
                .map_err(|error| match error {
                    SshKeyExportError::Rejected(rejection) => SshExportFailure::Refused(rejection),
                    SshKeyExportError::Io(error) => SshExportFailure::Io(error),
                })?;
            if let Err(error) = secret_service
                .record_field_copy(secret_id, Some(user_id), Some(&title), AUDIT_EXPORT_FIELD)
                .await
            {
                tracing::warn!(%error, "ssh key export audit event failed");
            }
            Ok(report)
        });
        // Policy refusals are user-facing answers, not faults; only unexpected
        // failures are logged, and never any key material.
        match &result {
            Err(SshExportFailure::Vault(error)) => {
                tracing::warn!(%error, "ssh key export failed");
            }
            Err(SshExportFailure::Io(error)) => {
                tracing::warn!(%error, "ssh key export write failed");
            }
            _ => {}
        }
        let _ = sender.send(result);
    });
    receiver
}

/// Opens the export dialog on top of the editor window: destination folder and
/// file name, both pre-filled and editable. Labels are set at construction
/// like the generation dialog; the panel re-renders the result after a
/// language change. `on_accept` runs the export flow with the chosen folder
/// and file name.
pub(crate) fn show(panel: &SshKeyPanel, title: &str, on_accept: Rc<dyn Fn(PathBuf, String)>) {
    let window = gtk4::Window::builder()
        .modal(true)
        .title(heelonvault_core::tr!("add-edit-ssh-export-dialog-title").as_str())
        .default_width(480)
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

    // Destination folder, pre-filled with the platform default.
    let directory_label = gtk4::Label::new(Some(
        heelonvault_core::tr!("add-edit-ssh-export-directory-label").as_str(),
    ));
    directory_label.add_css_class("field-label");
    directory_label.set_halign(Align::Start);
    let directory_entry = gtk4::Entry::builder().hexpand(true).build();
    match ssh_key_export::default_export_dir() {
        Ok(directory) => directory_entry.set_text(&directory.to_string_lossy()),
        Err(_) => directory_entry.set_placeholder_text(Some(
            heelonvault_core::tr!("add-edit-ssh-export-directory-placeholder").as_str(),
        )),
    }
    let browse_button =
        gtk4::Button::with_label(heelonvault_core::tr!("add-edit-ssh-export-browse").as_str());
    browse_button.add_css_class("secondary-pill");
    let directory_row = gtk4::Box::new(Orientation::Horizontal, 8);
    directory_row.append(&directory_entry);
    directory_row.append(&browse_button);
    body.append(&directory_label);
    body.append(&directory_row);

    // File name, derived from the secret title.
    let name_label = gtk4::Label::new(Some(
        heelonvault_core::tr!("add-edit-ssh-export-name-label").as_str(),
    ));
    name_label.add_css_class("field-label");
    name_label.set_halign(Align::Start);
    let name_entry = gtk4::Entry::builder().hexpand(true).build();
    name_entry.set_text(&ssh_key_export::sanitize_file_name(title));
    body.append(&name_label);
    body.append(&name_entry);

    // Windows: std cannot set ACLs; remind the user what to check if OpenSSH
    // refuses the key (limitation documented in the export issue).
    if cfg!(windows) {
        let acl_note = gtk4::Label::new(Some(
            heelonvault_core::tr!("add-edit-ssh-export-windows-acl-note").as_str(),
        ));
        acl_note.set_wrap(true);
        acl_note.set_xalign(0.0);
        acl_note.add_css_class("dim-label");
        body.append(&acl_note);
    }

    let cancel_button =
        gtk4::Button::with_label(heelonvault_core::tr!("add-edit-button-cancel").as_str());
    let export_button =
        gtk4::Button::with_label(heelonvault_core::tr!("add-edit-ssh-export-accept").as_str());
    export_button.add_css_class("suggested-action");
    let button_row = gtk4::Box::new(Orientation::Horizontal, 12);
    button_row.set_halign(Align::End);
    button_row.append(&cancel_button);
    button_row.append(&export_button);
    body.append(&button_row);

    window.set_child(Some(&body));

    // The export stays disabled while either field is empty.
    let update_sensitive = {
        let directory_entry = directory_entry.clone();
        let name_entry = name_entry.clone();
        let export_button = export_button.clone();
        Rc::new(move || {
            let ready =
                !directory_entry.text().trim().is_empty() && !name_entry.text().trim().is_empty();
            export_button.set_sensitive(ready);
        })
    };
    update_sensitive();
    directory_entry.connect_changed({
        let update_sensitive = Rc::clone(&update_sensitive);
        move |_| update_sensitive()
    });
    name_entry.connect_changed({
        let update_sensitive = Rc::clone(&update_sensitive);
        move |_| update_sensitive()
    });

    {
        let window = window.clone();
        cancel_button.connect_clicked(move |_| window.destroy());
    }
    {
        let window = window.clone();
        let directory_entry = directory_entry.clone();
        let name_entry = name_entry.clone();
        let panel = panel.clone();
        export_button.connect_clicked(move |_| {
            let directory = directory_entry.text().trim().to_string();
            let file_name = name_entry.text().trim().to_string();
            // A new export starts: drop the previous result message.
            panel.reset_export_status();
            window.destroy();
            on_accept(PathBuf::from(directory), file_name);
        });
    }
    {
        let window = window.clone();
        let directory_entry = directory_entry.clone();
        browse_button.connect_clicked(move |_| {
            let chooser = gtk4::FileChooserNative::builder()
                .title(heelonvault_core::tr!("add-edit-ssh-export-chooser-title").as_str())
                .action(gtk4::FileChooserAction::SelectFolder)
                .accept_label(heelonvault_core::tr!("add-edit-ssh-export-chooser-accept").as_str())
                .cancel_label(heelonvault_core::tr!("common-cancel").as_str())
                .modal(true)
                .transient_for(&window)
                .build();
            let directory_entry = directory_entry.clone();
            chooser.connect_response(move |dialog, response| {
                if response == gtk4::ResponseType::Accept
                    && let Some(folder) = dialog.file().and_then(|file| file.path())
                {
                    directory_entry.set_text(&folder.to_string_lossy());
                }
                dialog.destroy();
            });
            chooser.show();
        });
    }

    window.show();
}
