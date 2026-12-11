//! Secure document panel of the secret editor: file picker, import checks and export.
//!
//! The file content is read and checked by `heelonvault_core::services::document_policy` on a
//! worker thread, when a file is chosen (name, size and signature only) and again when saving
//! (whole content), then encrypted with the vault key. The UI only keeps the chosen path.

use std::cell::{Cell, RefCell};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use gtk4::prelude::*;
use gtk4::{Align, Orientation, gio, glib};
use heelonvault_core::errors::AppError;
use heelonvault_core::i18n::I18nArg;
use heelonvault_core::models::SecretType;
use heelonvault_core::services::document_policy::{
    self, DocumentRejection, DocumentSummary, ImportedDocument, MAX_DOCUMENT_BYTES,
};
use heelonvault_core::services::secret_service::SecretService;
use heelonvault_core::services::vault_service::VaultService;
use secrecy::{ExposeSecret, SecretBox};
use serde_json::{Map, Value};
use tokio::runtime::Handle;
use tracing::{error, warn};
use uuid::Uuid;

/// Delay before checking a path typed by hand.
const CHECK_DELAY: Duration = Duration::from_millis(250);

/// Audit field name of a document export.
const AUDIT_EXPORT_FIELD: &str = "document_export";

/// The stored document, as described by the loaded metadata (never its content).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct StoredDocument {
    name: Option<String>,
    size: Option<u64>,
    embedded: bool,
}

/// Result of the last check of the chosen file, kept to re-render it after a language change.
#[derive(Clone, Debug, PartialEq, Eq)]
enum FileStatus {
    None,
    Ready(DocumentSummary),
    Rejected(DocumentRejection),
    Unreadable,
}

/// Result of the last export, kept to re-render it after a language change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ExportStatus {
    None,
    Done,
    Failed,
}

type ExportHandler = Rc<dyn Fn(PathBuf)>;

#[derive(Clone)]
pub(crate) struct DocumentPanel {
    pub(crate) frame: gtk4::Frame,
    pub(crate) path_entry: gtk4::Entry,
    pub(crate) mime_entry: gtk4::Entry,
    path_label: gtk4::Label,
    mime_label: gtk4::Label,
    browse_button: gtk4::Button,
    hint_label: gtk4::Label,
    status_label: gtk4::Label,
    stored_row: gtk4::Box,
    stored_label: gtk4::Label,
    export_button: gtk4::Button,
    export_label: gtk4::Label,
    stored: Rc<RefCell<Option<StoredDocument>>>,
    status: Rc<RefCell<FileStatus>>,
    export_status: Rc<Cell<ExportStatus>>,
    generation: Rc<Cell<u64>>,
    auto_mime: Rc<RefCell<Option<String>>>,
    on_export: Rc<RefCell<Option<ExportHandler>>>,
}

impl DocumentPanel {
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

        let stored_label = gtk4::Label::new(None);
        stored_label.set_wrap(true);
        stored_label.set_xalign(0.0);
        stored_label.set_hexpand(true);
        stored_label.add_css_class("document-stored-label");
        let export_button = gtk4::Button::new();
        export_button.add_css_class("secondary-pill");
        export_button.add_css_class("document-export-button");
        export_button.set_valign(Align::Center);
        export_button.set_visible(false);
        let stored_row = gtk4::Box::new(Orientation::Horizontal, 8);
        stored_row.add_css_class("document-stored-row");
        stored_row.append(&stored_label);
        stored_row.append(&export_button);
        stored_row.set_visible(false);
        let export_label = gtk4::Label::new(None);
        export_label.set_wrap(true);
        export_label.set_xalign(0.0);
        export_label.set_visible(false);

        let path_label = gtk4::Label::new(None);
        path_label.add_css_class("field-label");
        path_label.set_halign(Align::Start);
        let path_entry = gtk4::Entry::builder().hexpand(true).build();
        path_entry.add_css_class("dialog-document-path-entry");
        let browse_button = gtk4::Button::new();
        browse_button.add_css_class("secondary-pill");
        browse_button.add_css_class("document-browse-button");
        let path_row = gtk4::Box::new(Orientation::Horizontal, 8);
        path_row.append(&path_entry);
        path_row.append(&browse_button);

        let status_label = gtk4::Label::new(None);
        status_label.set_wrap(true);
        status_label.set_xalign(0.0);
        status_label.add_css_class("document-file-status");
        status_label.set_visible(false);

        let mime_label = gtk4::Label::new(None);
        mime_label.add_css_class("field-label");
        mime_label.set_halign(Align::Start);
        let mime_entry = gtk4::Entry::new();
        mime_entry.add_css_class("dialog-document-mime-entry");

        let hint_label = gtk4::Label::new(None);
        hint_label.add_css_class("field-hint");
        hint_label.set_wrap(true);
        hint_label.set_xalign(0.0);
        hint_label.set_halign(Align::Start);

        box_widget.append(&stored_row);
        box_widget.append(&export_label);
        box_widget.append(&path_label);
        box_widget.append(&path_row);
        box_widget.append(&status_label);
        box_widget.append(&mime_label);
        box_widget.append(&mime_entry);
        box_widget.append(&hint_label);
        frame.set_child(Some(&box_widget));

        let panel = Self {
            frame,
            path_entry,
            mime_entry,
            path_label,
            mime_label,
            browse_button,
            hint_label,
            status_label,
            stored_row,
            stored_label,
            export_button,
            export_label,
            stored: Rc::new(RefCell::new(None)),
            status: Rc::new(RefCell::new(FileStatus::None)),
            export_status: Rc::new(Cell::new(ExportStatus::None)),
            generation: Rc::new(Cell::new(0)),
            auto_mime: Rc::new(RefCell::new(None)),
            on_export: Rc::new(RefCell::new(None)),
        };
        panel.connect_signals();
        panel.refresh_i18n();
        panel
    }

    fn connect_signals(&self) {
        {
            let panel = self.clone();
            self.browse_button
                .connect_clicked(move |_| panel.choose_file());
        }
        {
            let panel = self.clone();
            self.path_entry
                .connect_changed(move |_| panel.schedule_check());
        }
        {
            let panel = self.clone();
            self.export_button
                .connect_clicked(move |_| panel.choose_export_destination());
        }
    }

    /// Path of the file to import, if one was chosen.
    pub(crate) fn chosen_path(&self) -> Option<PathBuf> {
        let text = self.path_entry.text();
        let trimmed = text.trim();
        (!trimmed.is_empty()).then(|| PathBuf::from(trimmed))
    }

    /// Whether the edited secret already holds a document (new or older format).
    pub(crate) fn has_stored_document(&self) -> bool {
        self.stored.borrow().is_some()
    }

    /// Shows what the loaded metadata says about the stored document.
    pub(crate) fn set_loaded(&self, metadata: Option<&Value>) {
        let stored = metadata.map(|value| StoredDocument {
            name: value
                .get(document_policy::METADATA_NAME)
                .and_then(Value::as_str)
                .map(str::to_string),
            size: value
                .get(document_policy::METADATA_SIZE)
                .and_then(Value::as_u64),
            embedded: document_policy::is_embedded(value),
        });
        if let Some(value) = metadata {
            self.mime_entry.set_text(
                value
                    .get(document_policy::METADATA_MIME)
                    .and_then(Value::as_str)
                    .unwrap_or_default(),
            );
        }
        *self.stored.borrow_mut() = Some(stored.unwrap_or_default());
        self.render_stored();
    }

    /// Document metadata to keep when the content is not replaced.
    pub(crate) fn kept_metadata(&self) -> Vec<(String, Value)> {
        let Some(stored) = self.stored.borrow().clone() else {
            return Vec::new();
        };
        let mut entries = Vec::new();
        if let Some(name) = stored.name {
            entries.push((
                document_policy::METADATA_NAME.to_string(),
                Value::String(name),
            ));
        }
        if let Some(size) = stored.size {
            entries.push((document_policy::METADATA_SIZE.to_string(), size.into()));
        }
        if stored.embedded {
            entries.push((
                document_policy::METADATA_STORAGE.to_string(),
                Value::String(document_policy::STORAGE_EMBEDDED.to_string()),
            ));
        }
        entries
    }

    /// Registers what to do once the user picked where to export the stored document.
    pub(crate) fn connect_export(&self, handler: impl Fn(PathBuf) + 'static) {
        *self.on_export.borrow_mut() = Some(Rc::new(handler));
    }

    pub(crate) fn show_export_result(&self, result: &Result<(), AppError>) {
        self.export_status.set(match result {
            Ok(()) => ExportStatus::Done,
            Err(_) => ExportStatus::Failed,
        });
        self.render_export();
    }

    pub(crate) fn refresh_i18n(&self) {
        self.path_label
            .set_text(&heelonvault_core::tr!("add-edit-document-file-label"));
        self.path_entry.set_placeholder_text(Some(
            heelonvault_core::tr!("add-edit-document-file-placeholder").as_str(),
        ));
        self.browse_button
            .set_label(&heelonvault_core::tr!("add-edit-document-browse"));
        self.mime_label
            .set_text(&heelonvault_core::tr!("add-edit-document-mime-label"));
        self.mime_entry.set_placeholder_text(Some(
            heelonvault_core::tr!("add-edit-document-mime-placeholder").as_str(),
        ));
        self.hint_label.set_text(&heelonvault_core::i18n::tr_args(
            "add-edit-document-import-hint",
            &[("max", I18nArg::Num(max_size_mib()))],
        ));
        self.export_button
            .set_label(&heelonvault_core::tr!("add-edit-document-export"));
        self.render_stored();
        self.render_status();
        self.render_export();
    }

    fn render_stored(&self) {
        let stored = self.stored.borrow().clone();
        let Some(stored) = stored else {
            self.stored_row.set_visible(false);
            return;
        };
        let text = if stored.embedded {
            heelonvault_core::i18n::tr_args(
                "add-edit-document-stored",
                &[
                    ("name", I18nArg::Str(stored.name.as_deref().unwrap_or("—"))),
                    ("size", I18nArg::Str(&format_size(stored.size.unwrap_or(0)))),
                ],
            )
        } else {
            heelonvault_core::tr!("add-edit-document-stored-legacy")
        };
        self.stored_label.set_text(&text);
        self.export_button.set_visible(stored.embedded);
        self.stored_row.set_visible(true);
    }

    fn render_status(&self) {
        let status = self.status.borrow().clone();
        self.status_label.remove_css_class("error");
        self.status_label.remove_css_class("success");
        let text = match status {
            FileStatus::None => {
                self.status_label.set_visible(false);
                return;
            }
            FileStatus::Ready(summary) => {
                self.status_label.add_css_class("success");
                let key = if self.has_stored_document() {
                    "add-edit-document-ready-replace"
                } else {
                    "add-edit-document-ready"
                };
                heelonvault_core::i18n::tr_args(
                    key,
                    &[
                        ("name", I18nArg::Str(&summary.file_name)),
                        ("size", I18nArg::Str(&format_size(summary.size))),
                    ],
                )
            }
            FileStatus::Rejected(reason) => {
                self.status_label.add_css_class("error");
                rejection_message(reason)
            }
            FileStatus::Unreadable => {
                self.status_label.add_css_class("error");
                heelonvault_core::tr!("add-edit-document-error-unreadable")
            }
        };
        self.status_label.set_text(&text);
        self.status_label.set_visible(true);
    }

    fn render_export(&self) {
        self.export_label.remove_css_class("error");
        self.export_label.remove_css_class("success");
        let (key, class) = match self.export_status.get() {
            ExportStatus::None => {
                self.export_label.set_visible(false);
                return;
            }
            ExportStatus::Done => ("add-edit-document-export-done", "success"),
            ExportStatus::Failed => ("add-edit-document-export-failed", "error"),
        };
        self.export_label.add_css_class(class);
        self.export_label.set_text(&heelonvault_core::i18n::tr(key));
        self.export_label.set_visible(true);
    }

    fn set_status(&self, status: FileStatus) {
        if let FileStatus::Ready(summary) = &status {
            self.suggest_mime(&summary.file_name);
        }
        *self.status.borrow_mut() = status;
        self.render_status();
    }

    /// Fills the MIME type from the file name, unless the user typed one.
    fn suggest_mime(&self, file_name: &str) {
        let current = self.mime_entry.text();
        let auto = self.auto_mime.borrow().clone();
        if !current.trim().is_empty() && auto.as_deref() != Some(current.as_str()) {
            return;
        }
        let (content_type, _) = gio::content_type_guess(Some(file_name), None::<&[u8]>);
        let Some(mime) = gio::content_type_get_mime_type(&content_type) else {
            return;
        };
        *self.auto_mime.borrow_mut() = Some(mime.to_string());
        self.mime_entry.set_text(&mime);
    }

    /// Checks the chosen file off the main thread, once typing pauses.
    fn schedule_check(&self) {
        let generation = self.generation.get().wrapping_add(1);
        self.generation.set(generation);
        let Some(path) = self.chosen_path() else {
            self.set_status(FileStatus::None);
            return;
        };
        let panel = self.clone();
        glib::timeout_add_local_once(CHECK_DELAY, move || {
            if panel.generation.get() != generation {
                return;
            }
            let (sender, receiver) = tokio::sync::oneshot::channel();
            std::thread::spawn(move || {
                let _ = sender.send(document_policy::inspect_file(&path));
            });
            glib::MainContext::default().spawn_local(async move {
                let Ok(result) = receiver.await else {
                    return;
                };
                if panel.generation.get() != generation {
                    return;
                }
                panel.set_status(match result {
                    Ok(summary) => FileStatus::Ready(summary),
                    Err(AppError::DocumentRejected(reason)) => FileStatus::Rejected(reason),
                    Err(_) => FileStatus::Unreadable,
                });
            });
        });
    }

    fn parent_window(&self) -> Option<gtk4::Window> {
        self.frame
            .root()
            .and_then(|root| root.downcast::<gtk4::Window>().ok())
    }

    fn choose_file(&self) {
        let chooser = gtk4::FileChooserNative::builder()
            .title(heelonvault_core::tr!("add-edit-document-choose-title").as_str())
            .action(gtk4::FileChooserAction::Open)
            .accept_label(heelonvault_core::tr!("add-edit-document-choose-accept").as_str())
            .cancel_label(heelonvault_core::tr!("add-edit-document-choose-cancel").as_str())
            .modal(true)
            .build();
        chooser.set_transient_for(self.parent_window().as_ref());
        let path_entry = self.path_entry.clone();
        chooser.connect_response(move |dialog, response| {
            if response == gtk4::ResponseType::Accept
                && let Some(path) = dialog.file().and_then(|file| file.path())
            {
                path_entry.set_text(&path.to_string_lossy());
            }
            dialog.destroy();
        });
        chooser.show();
    }

    fn choose_export_destination(&self) {
        let Some(handler) = self.on_export.borrow().clone() else {
            return;
        };
        let chooser = gtk4::FileChooserNative::builder()
            .title(heelonvault_core::tr!("add-edit-document-export-title").as_str())
            .action(gtk4::FileChooserAction::Save)
            .accept_label(heelonvault_core::tr!("add-edit-document-export-accept").as_str())
            .cancel_label(heelonvault_core::tr!("add-edit-document-choose-cancel").as_str())
            .modal(true)
            .build();
        chooser.set_transient_for(self.parent_window().as_ref());
        if let Some(name) = self.stored.borrow().as_ref().and_then(|s| s.name.clone()) {
            chooser.set_current_name(&name);
        }
        let export_status = Rc::clone(&self.export_status);
        let panel = self.clone();
        chooser.connect_response(move |dialog, response| {
            if response == gtk4::ResponseType::Accept
                && let Some(path) = dialog.file().and_then(|file| file.path())
            {
                export_status.set(ExportStatus::None);
                panel.render_export();
                handler(path);
            }
            dialog.destroy();
        });
        chooser.show();
    }
}

/// Adds the imported file description to the editor metadata.
pub(crate) fn with_imported_metadata(
    metadata_json: Option<String>,
    document: &ImportedDocument,
) -> Option<String> {
    let mut metadata = metadata_json
        .and_then(|raw| serde_json::from_str::<Map<String, Value>>(&raw).ok())
        .unwrap_or_default();
    metadata.insert(
        document_policy::METADATA_NAME.to_string(),
        Value::String(document.file_name.clone()),
    );
    metadata.insert(
        document_policy::METADATA_SIZE.to_string(),
        document.size.into(),
    );
    metadata.insert(
        document_policy::METADATA_STORAGE.to_string(),
        Value::String(document_policy::STORAGE_EMBEDDED.to_string()),
    );
    Some(Value::Object(metadata).to_string())
}

/// Decrypts a stored document and writes it to `destination` on a worker thread.
///
/// The vault is opened again so access is re-checked; the decrypted content is checked
/// against the import policy before it is written, and the export is recorded in the audit
/// log.
#[allow(clippy::too_many_arguments)]
pub(crate) fn export_document<TSecret, TVault>(
    runtime: Handle,
    secret_service: Arc<TSecret>,
    vault_service: Arc<TVault>,
    user_id: Uuid,
    master_key: zeroize::Zeroizing<Vec<u8>>,
    vault_id: Uuid,
    secret_id: Uuid,
    title: String,
    destination: PathBuf,
) -> tokio::sync::oneshot::Receiver<Result<(), AppError>>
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
                .await?;
            drop(master_key);
            let decrypted = secret_service.get_secret(secret_id, vault_key).await?;
            if !matches!(decrypted.secret_type, SecretType::SecureDocument) {
                return Err(AppError::Validation("not a document secret".to_string()));
            }
            document_policy::check_content(decrypted.secret_value.expose_secret())?;
            write_document(&destination, decrypted.secret_value.expose_secret())?;
            if let Err(error) = secret_service
                .record_field_copy(secret_id, Some(user_id), Some(&title), AUDIT_EXPORT_FIELD)
                .await
            {
                warn!(%error, "document export audit event failed");
            }
            Ok(())
        });
        if let Err(error) = &result {
            error!(%error, "document export failed");
        }
        let _ = sender.send(result);
    });
    receiver
}

fn write_document(destination: &Path, content: &[u8]) -> std::io::Result<()> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        // A new file is readable by its owner only.
        options.mode(0o600);
    }
    let mut file = options.open(destination)?;
    file.write_all(content)?;
    file.sync_all()
}

fn rejection_message(reason: DocumentRejection) -> String {
    let key = match reason {
        DocumentRejection::Empty => "add-edit-document-error-empty",
        DocumentRejection::TooLarge => {
            return heelonvault_core::i18n::tr_args(
                "add-edit-document-error-too-large",
                &[("max", I18nArg::Num(max_size_mib()))],
            );
        }
        DocumentRejection::NotAFile => "add-edit-document-error-not-a-file",
        DocumentRejection::InvalidName => "add-edit-document-error-invalid-name",
        DocumentRejection::BlockedExtension => "add-edit-document-error-blocked-type",
        DocumentRejection::ExecutableContent => "add-edit-document-error-executable",
        _ => "add-edit-document-error-unreadable",
    };
    heelonvault_core::i18n::tr(key)
}

/// Localized message for a failed save of a document secret, if the error is about the file.
pub(crate) fn save_error_message(error: &AppError) -> Option<String> {
    match error {
        AppError::DocumentRejected(reason) => Some(rejection_message(*reason)),
        AppError::Io(_) => Some(heelonvault_core::tr!("add-edit-document-error-unreadable")),
        _ => None,
    }
}

fn max_size_mib() -> i64 {
    i64::try_from(MAX_DOCUMENT_BYTES / (1024 * 1024)).unwrap_or(i64::MAX)
}

/// Human-readable size: bytes, KiB or MiB with one decimal (decimal mark per locale).
fn format_size(bytes: u64) -> String {
    const KIB: u64 = 1024;
    const MIB: u64 = 1024 * 1024;
    if bytes < KIB {
        return heelonvault_core::i18n::tr_args(
            "document-size-bytes",
            &[("value", I18nArg::Num(i64::try_from(bytes).unwrap_or(0)))],
        );
    }
    let (unit, key) = if bytes < MIB {
        (KIB, "document-size-kib")
    } else {
        (MIB, "document-size-mib")
    };
    let tenths = (bytes * 10 + unit / 2) / unit;
    heelonvault_core::i18n::tr_args(
        key,
        &[
            (
                "whole",
                I18nArg::Num(i64::try_from(tenths / 10).unwrap_or(0)),
            ),
            (
                "tenth",
                I18nArg::Num(i64::try_from(tenths % 10).unwrap_or(0)),
            ),
        ],
    )
}

/// File checks, stored-document states and metadata kept by the document panel.
#[cfg(test)]
pub(crate) fn native_document_panel_scenario() -> Result<(), Box<dyn std::error::Error>> {
    fn pump_until(mut done: impl FnMut() -> bool) -> Result<(), Box<dyn std::error::Error>> {
        let context = glib::MainContext::default();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while !done() {
            if std::time::Instant::now() > deadline {
                return Err("timed out waiting for the document check".into());
            }
            context.iteration(false);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        Ok(())
    }

    let dir = std::env::temp_dir().join(format!("heelonvault-doc-{}", Uuid::new_v4()));
    std::fs::create_dir(&dir)?;
    let accepted = dir.join("contrat.pdf");
    std::fs::write(&accepted, b"%PDF-1.7 synthetic")?;
    let renamed = dir.join("photo.jpg");
    std::fs::write(&renamed, b"MZ synthetic")?;

    let panel = DocumentPanel::new();
    assert!(panel.chosen_path().is_none());
    assert!(panel.kept_metadata().is_empty());
    assert!(!panel.stored_row.is_visible());

    panel.path_entry.set_text(&accepted.to_string_lossy());
    pump_until(|| matches!(*panel.status.borrow(), FileStatus::Ready(_)))?;
    assert!(panel.status_label.is_visible());
    assert!(panel.status_label.has_css_class("success"));
    assert_eq!(panel.mime_entry.text(), "application/pdf");
    assert_eq!(panel.chosen_path(), Some(accepted.clone()));

    panel.path_entry.set_text(&renamed.to_string_lossy());
    pump_until(|| {
        *panel.status.borrow() == FileStatus::Rejected(DocumentRejection::ExecutableContent)
    })?;
    assert!(panel.status_label.has_css_class("error"));

    panel
        .path_entry
        .set_text(&dir.join("setup.exe").to_string_lossy());
    pump_until(|| {
        *panel.status.borrow() == FileStatus::Rejected(DocumentRejection::BlockedExtension)
    })?;

    panel.path_entry.set_text("");
    assert_eq!(*panel.status.borrow(), FileStatus::None);
    assert!(!panel.status_label.is_visible());

    // An older entry only stores a path: nothing to export, nothing to keep.
    panel.set_loaded(None);
    assert!(panel.has_stored_document());
    assert!(panel.stored_row.is_visible());
    assert!(!panel.export_button.is_visible());
    assert!(panel.kept_metadata().is_empty());

    let metadata: Value = serde_json::from_str(
        r#"{"document_name":"contrat.pdf","document_size":18,"document_storage":"embedded","document_mime":"application/pdf"}"#,
    )?;
    panel.set_loaded(Some(&metadata));
    assert!(panel.export_button.is_visible());
    assert_eq!(panel.mime_entry.text(), "application/pdf");
    assert_eq!(panel.kept_metadata().len(), 3);
    panel.refresh_i18n();
    assert!(panel.stored_label.text().contains("contrat.pdf"));

    std::fs::remove_dir_all(&dir)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imported_metadata_keeps_editor_fields() -> Result<(), Box<dyn std::error::Error>> {
        let document = ImportedDocument {
            file_name: "contrat.pdf".to_string(),
            size: 42,
            content: SecretBox::new(Box::new(b"%PDF".to_vec())),
        };
        let raw = with_imported_metadata(Some(r#"{"category":"Admin"}"#.to_string()), &document)
            .ok_or("missing metadata")?;
        let value: Value = serde_json::from_str(&raw)?;
        assert_eq!(value["category"], "Admin");
        assert_eq!(value[document_policy::METADATA_NAME], "contrat.pdf");
        assert_eq!(value[document_policy::METADATA_SIZE], 42);
        assert!(document_policy::is_embedded(&value));
        Ok(())
    }

    #[test]
    fn writes_exported_document() -> Result<(), Box<dyn std::error::Error>> {
        let destination =
            std::env::temp_dir().join(format!("heelonvault-export-{}.pdf", Uuid::new_v4()));
        write_document(&destination, b"%PDF synthetic")?;
        assert_eq!(std::fs::read(&destination)?, b"%PDF synthetic");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&destination)?.permissions().mode();
            assert_eq!(mode & 0o077, 0, "export must not be readable by others");
        }
        std::fs::remove_file(&destination)?;
        Ok(())
    }
}
