//! Trash page: secrets moved to the trash from every vault the user owns. Like the other
//! sidebar pages it lives in the main stack (no separate window): restore a secret, delete it
//! permanently, or empty the whole trash. The sidebar entry shows how many secrets wait there.
//!
//! Rows only carry display metadata (title, type, login, vault name, deletion date), never a
//! secret value. Every mutation re-opens the vault first, so access is re-checked.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;
use std::sync::Arc;

use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{Align, Orientation};
use heelonvault_core::errors::AppError;
use heelonvault_core::i18n::{I18nArg, tr_args};
use heelonvault_core::models::{PasswordKind, SecretItem, SecretType};
use heelonvault_core::services::secret_service::SecretService;
use heelonvault_core::services::vault_service::VaultService;
use libadwaita as adw;
use libadwaita::prelude::*;
use secrecy::SecretBox;
use serde_json::Value;
use time::OffsetDateTime;
use tokio::runtime::Handle;
use uuid::Uuid;

use super::list_load::LoadGeneration;

/// Name of the page in the main stack.
pub(super) const PAGE_NAME: &str = "trash_view";
/// Window action that opens the page (used by the "Show trash" button of the deletion toast).
pub(super) const SHOW_ACTION: &str = "show-trash";

fn tr(key: &str) -> String {
    heelonvault_core::tr!(key)
}

fn count_arg(count: usize) -> I18nArg<'static> {
    I18nArg::Num(i64::try_from(count).unwrap_or(i64::MAX))
}

/// Kind of a trashed secret, rendered (label and icon) at display time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Password,
    Passphrase,
    ApiToken,
    SshKey,
    Document,
}

impl Kind {
    fn of(item: &SecretItem, metadata: Option<&Value>) -> Self {
        match item.secret_type {
            SecretType::Password
                if metadata.is_some_and(|value| {
                    PasswordKind::from_metadata(value) == PasswordKind::Passphrase
                }) =>
            {
                Self::Passphrase
            }
            SecretType::Password => Self::Password,
            SecretType::ApiToken => Self::ApiToken,
            SecretType::SshKey => Self::SshKey,
            SecretType::SecureDocument => Self::Document,
        }
    }

    // Literal keys, so the i18n usage test checks that both catalogs define them.
    fn label(self) -> String {
        match self {
            Self::Password => tr("secret-type-password"),
            Self::Passphrase => tr("secret-type-passphrase"),
            Self::ApiToken => tr("secret-type-api-token"),
            Self::SshKey => tr("secret-type-ssh-key"),
            Self::Document => tr("secret-type-secure-document"),
        }
    }

    /// Same icons as the sidebar categories.
    fn icon(self) -> &'static str {
        match self {
            Self::Password => "hv-key-symbolic",
            Self::Passphrase => "hv-passphrase-symbolic",
            Self::ApiToken => "hv-code-symbolic",
            Self::SshKey => "hv-terminal-symbolic",
            Self::Document => "hv-document-symbolic",
        }
    }
}

/// Display data of one trashed secret (no secret value).
#[derive(Clone, Debug)]
struct TrashEntry {
    secret_id: Uuid,
    vault_id: Uuid,
    title: Option<String>,
    kind: Kind,
    login: String,
    vault_name: Option<String>,
    deleted_at: Option<OffsetDateTime>,
}

impl TrashEntry {
    fn from_item(item: SecretItem, vault_names: &HashMap<Uuid, String>) -> Self {
        let metadata = item
            .metadata_json
            .as_deref()
            .and_then(|raw| serde_json::from_str::<Value>(raw).ok());
        let login = metadata
            .as_ref()
            .and_then(|value| value.get("login").and_then(Value::as_str))
            .unwrap_or_default()
            .trim()
            .to_string();
        Self {
            secret_id: item.id,
            vault_id: item.vault_id,
            kind: Kind::of(&item, metadata.as_ref()),
            title: item.title.filter(|title| !title.trim().is_empty()),
            login,
            vault_name: vault_names.get(&item.vault_id).cloned(),
            deleted_at: item
                .deleted_at
                .as_deref()
                .and_then(crate::ui::local_time::parse_utc_timestamp),
        }
    }

    fn display_title(&self) -> String {
        self.title
            .clone()
            .unwrap_or_else(|| tr("trash-secret-fallback-title"))
    }

    /// "Type · login · vault": what the secret was, and where it goes back on restore.
    fn subtitle(&self) -> String {
        let mut parts = vec![self.kind.label()];
        if !self.login.is_empty() {
            parts.push(self.login.clone());
        }
        if let Some(vault) = &self.vault_name {
            parts.push(vault.clone());
        }
        parts.join(" · ")
    }

    fn deleted_text(&self) -> Option<String> {
        let date = crate::ui::local_time::to_local(self.deleted_at?)?
            .format("%x %H:%M")
            .ok()?
            .to_string();
        Some(tr_args(
            "trash-deleted-at",
            &[("date", I18nArg::Str(&date))],
        ))
    }
}

/// Loads the trash of every vault the user owns, newest deletion first.
async fn load_entries<TSecret, TVault>(
    secrets: Arc<TSecret>,
    vaults: Arc<TVault>,
    user_id: Uuid,
) -> Result<Vec<TrashEntry>, AppError>
where
    TSecret: SecretService + Send + Sync + 'static,
    TVault: VaultService + Send + Sync + 'static,
{
    let items = secrets.list_all_trash_by_user(user_id).await?;
    // Vault names are a comfort: the list still loads when they are unavailable.
    let vault_names: HashMap<Uuid, String> = vaults
        .list_user_vaults(user_id)
        .await
        .map(|list| {
            list.into_iter()
                .map(|vault| (vault.id, vault.name))
                .collect()
        })
        .unwrap_or_default();
    Ok(items
        .into_iter()
        .map(|item| TrashEntry::from_item(item, &vault_names))
        .collect())
}

/// A mutation of the trash, run off the GTK thread after the vault access check.
#[derive(Clone, Copy, Debug)]
enum Operation {
    Restore { secret_id: Uuid, vault_id: Uuid },
    Delete { secret_id: Uuid, vault_id: Uuid },
}

pub(super) struct TrashDeps<TSecret, TVault> {
    pub window: adw::ApplicationWindow,
    pub toast: adw::ToastOverlay,
    pub stack: gtk4::Stack,
    pub nav_button: gtk4::Button,
    pub nav_count: gtk4::Label,
    pub runtime: Handle,
    pub secrets: Arc<TSecret>,
    pub vaults: Arc<TVault>,
    pub user_id: Uuid,
    pub key: Rc<RefCell<Vec<u8>>>,
    pub editor_navigation: super::editor_navigation::EditorNavigation,
    /// Refreshes the secret list after a restore (and, in the window, the trash counter).
    pub on_changed: Rc<dyn Fn()>,
}

pub(super) struct TrashPage {
    pub refresh_i18n: Rc<dyn Fn()>,
    /// Reloads the trash (list and sidebar counter), e.g. after a secret was deleted.
    pub reload: Rc<dyn Fn()>,
    /// Forgets every loaded row when the session closes.
    pub clear: Rc<dyn Fn()>,
}

struct View<TSecret, TVault> {
    window: adw::ApplicationWindow,
    toast: adw::ToastOverlay,
    nav_count: gtk4::Label,
    runtime: Handle,
    secrets: Arc<TSecret>,
    vaults: Arc<TVault>,
    user_id: Uuid,
    key: Rc<RefCell<Vec<u8>>>,
    on_changed: Rc<dyn Fn()>,
    back: crate::ui::widgets::back_button::BackButton,
    title: gtk4::Label,
    subtitle: gtk4::Label,
    empty_button: gtk4::Button,
    content: gtk4::Stack,
    loading_label: gtk4::Label,
    group: adw::PreferencesGroup,
    rows: RefCell<Vec<adw::ActionRow>>,
    empty_page: adw::StatusPage,
    error_page: adw::StatusPage,
    retry: gtk4::Button,
    entries: RefCell<Option<Vec<TrashEntry>>>,
    failed: Cell<bool>,
    busy: Cell<bool>,
    generation: LoadGeneration,
}

impl<TSecret, TVault> View<TSecret, TVault>
where
    TSecret: SecretService + Send + Sync + 'static,
    TVault: VaultService + Send + Sync + 'static,
{
    fn session_open(&self) -> bool {
        !self.key.borrow().is_empty()
    }

    fn refresh_i18n(self: &Rc<Self>) {
        self.back.refresh_i18n();
        self.title.set_text(&tr("trash-title"));
        self.subtitle.set_text(&tr("trash-subtitle"));
        self.empty_button.set_label(&tr("trash-empty-button"));
        self.loading_label.set_text(&tr("trash-loading"));
        self.empty_page.set_title(&tr("trash-empty-title"));
        self.empty_page
            .set_description(Some(&tr("trash-empty-description")));
        self.error_page.set_title(&tr("trash-unavailable-title"));
        self.error_page
            .set_description(Some(&tr("trash-unavailable-copy")));
        self.retry.set_label(&tr("trash-retry"));
        self.render();
    }

    /// Shows the last load (no database access): rows, empty state or error.
    fn render(self: &Rc<Self>) {
        for old in self.rows.borrow_mut().drain(..) {
            self.group.remove(&old);
        }
        if self.failed.get() {
            self.content.set_visible_child_name("error");
            self.empty_button.set_sensitive(false);
            return;
        }
        let entries = self.entries.borrow();
        let Some(entries) = entries.as_ref() else {
            self.content.set_visible_child_name("loading");
            self.empty_button.set_sensitive(false);
            return;
        };
        self.nav_count.set_text(&entries.len().to_string());
        self.empty_button
            .set_sensitive(!entries.is_empty() && !self.busy.get());
        if entries.is_empty() {
            self.content.set_visible_child_name("empty");
            return;
        }
        self.group.set_title(&tr_args(
            "trash-count",
            &[("count", count_arg(entries.len()))],
        ));
        let mut rows = Vec::with_capacity(entries.len());
        for entry in entries {
            let row = self.build_row(entry);
            self.group.add(&row);
            rows.push(row);
        }
        *self.rows.borrow_mut() = rows;
        self.content.set_visible_child_name("list");
    }

    fn build_row(self: &Rc<Self>, entry: &TrashEntry) -> adw::ActionRow {
        let row = adw::ActionRow::new();
        // Titles and logins are user data: never interpret them as markup.
        row.set_use_markup(false);
        row.set_title(&entry.display_title());
        row.set_subtitle(&entry.subtitle());
        row.add_css_class("trash-row");
        row.set_sensitive(!self.busy.get());

        let icon = gtk4::Image::from_icon_name(entry.kind.icon());
        icon.add_css_class("trash-row-icon");
        row.add_prefix(&icon);

        if let Some(deleted) = entry.deleted_text() {
            let date = gtk4::Label::new(Some(&deleted));
            date.add_css_class("dim-label");
            date.add_css_class("caption");
            date.set_valign(Align::Center);
            row.add_suffix(&date);
        }

        let restore = gtk4::Button::with_label(&tr("trash-restore-button"));
        restore.add_css_class("flat");
        restore.add_css_class("trash-restore-button");
        restore.set_valign(Align::Center);
        restore.set_tooltip_text(Some(&tr("trash-restore-tooltip")));
        {
            let weak = Rc::downgrade(self);
            let entry = entry.clone();
            restore.connect_clicked(move |_| {
                if let Some(view) = weak.upgrade() {
                    view.run(
                        Operation::Restore {
                            secret_id: entry.secret_id,
                            vault_id: entry.vault_id,
                        },
                        tr_args(
                            "trash-toast-restored",
                            &[("name", I18nArg::Str(&entry.display_title()))],
                        ),
                    );
                }
            });
        }
        row.add_suffix(&restore);

        let delete = gtk4::Button::from_icon_name("hv-trash-symbolic");
        delete.add_css_class("flat");
        delete.add_css_class("trash-delete-button");
        delete.set_valign(Align::Center);
        delete.set_tooltip_text(Some(&tr("trash-delete-tooltip")));
        {
            let weak = Rc::downgrade(self);
            let entry = entry.clone();
            delete.connect_clicked(move |_| {
                let Some(view) = weak.upgrade() else {
                    return;
                };
                let name = entry.display_title();
                let weak = Rc::downgrade(&view);
                let entry = entry.clone();
                view.confirm(
                    &tr_args("trash-delete-heading", &[("name", I18nArg::Str(&name))]),
                    &tr("trash-delete-body"),
                    &tr("trash-delete-confirm"),
                    move || {
                        if let Some(view) = weak.upgrade() {
                            view.run(
                                Operation::Delete {
                                    secret_id: entry.secret_id,
                                    vault_id: entry.vault_id,
                                },
                                tr_args(
                                    "trash-toast-deleted",
                                    &[("name", I18nArg::Str(&entry.display_title()))],
                                ),
                            );
                        }
                    },
                );
            });
        }
        row.add_suffix(&delete);
        row
    }

    /// Reloads the trash from the database; obsolete loads never touch the page.
    fn reload(self: &Rc<Self>) {
        if !self.session_open() {
            return;
        }
        let ticket = self.generation.begin();
        // Keep the current rows while reloading, so a restore does not flash a spinner.
        self.failed.set(false);
        let secrets = Arc::clone(&self.secrets);
        let vaults = Arc::clone(&self.vaults);
        let user_id = self.user_id;
        let task = self
            .runtime
            .spawn(async move { load_entries(secrets, vaults, user_id).await });
        let weak = Rc::downgrade(self);
        glib::MainContext::default().spawn_local(async move {
            let result = task.await;
            let Some(view) = weak.upgrade() else {
                return;
            };
            if !view.generation.accepts(&ticket, view.session_open()) {
                return;
            }
            match result {
                Ok(Ok(entries)) => {
                    *view.entries.borrow_mut() = Some(entries);
                }
                Ok(Err(error)) => {
                    tracing::warn!(%error, "trash could not be loaded");
                    view.failed.set(true);
                }
                Err(error) => {
                    tracing::warn!(%error, "trash load task ended without a result");
                    view.failed.set(true);
                }
            }
            view.render();
        });
    }

    fn clear(&self) {
        self.generation.invalidate();
        self.entries.borrow_mut().take();
        self.failed.set(false);
        self.busy.set(false);
        for old in self.rows.borrow_mut().drain(..) {
            self.group.remove(&old);
        }
        self.nav_count.set_text("0");
        self.content.set_visible_child_name("loading");
        self.empty_button.set_sensitive(false);
    }

    fn set_busy(self: &Rc<Self>, busy: bool) {
        self.busy.set(busy);
        for row in self.rows.borrow().iter() {
            row.set_sensitive(!busy);
        }
        let has_entries = self
            .entries
            .borrow()
            .as_ref()
            .is_some_and(|entries| !entries.is_empty());
        self.empty_button.set_sensitive(has_entries && !busy);
    }

    /// Restores or deletes one secret, then reloads the page and tells the window.
    fn run(self: &Rc<Self>, operation: Operation, success: String) {
        if self.busy.get() {
            return;
        }
        let Some(snapshot) = super::MainWindow::snapshot_session_master_key(&self.key) else {
            return;
        };
        self.set_busy(true);
        let secrets = Arc::clone(&self.secrets);
        let vaults = Arc::clone(&self.vaults);
        let user_id = self.user_id;
        let task = self.runtime.spawn(async move {
            let (secret_id, vault_id) = match operation {
                Operation::Restore {
                    secret_id,
                    vault_id,
                }
                | Operation::Delete {
                    secret_id,
                    vault_id,
                } => (secret_id, vault_id),
            };
            vaults
                .open_vault_for_user(user_id, vault_id, SecretBox::new(Box::new(snapshot)))
                .await?;
            match operation {
                Operation::Restore { .. } => secrets.restore_secret(secret_id, vault_id).await,
                Operation::Delete { .. } => secrets.permanent_delete(secret_id, vault_id).await,
            }
        });
        let weak = Rc::downgrade(self);
        glib::MainContext::default().spawn_local(async move {
            let result = task.await;
            let Some(view) = weak.upgrade() else {
                return;
            };
            view.set_busy(false);
            if !view.session_open() {
                return;
            }
            view.finish(
                result,
                success,
                matches!(operation, Operation::Restore { .. }),
            );
        });
    }

    /// Permanently deletes the trash of every vault listed on the page.
    fn empty_all(self: &Rc<Self>) {
        if self.busy.get() {
            return;
        }
        let vault_ids: BTreeSet<Uuid> = self
            .entries
            .borrow()
            .iter()
            .flatten()
            .map(|entry| entry.vault_id)
            .collect();
        if vault_ids.is_empty() {
            return;
        }
        let Some(snapshot) = super::MainWindow::snapshot_session_master_key(&self.key) else {
            return;
        };
        self.set_busy(true);
        let secrets = Arc::clone(&self.secrets);
        let vaults = Arc::clone(&self.vaults);
        let user_id = self.user_id;
        let task = self.runtime.spawn(async move {
            let mut removed = 0usize;
            for vault_id in vault_ids {
                vaults
                    .open_vault_for_user(
                        user_id,
                        vault_id,
                        SecretBox::new(Box::new(snapshot.clone())),
                    )
                    .await?;
                removed += secrets.empty_trash(vault_id).await?;
            }
            Ok::<usize, AppError>(removed)
        });
        let weak = Rc::downgrade(self);
        glib::MainContext::default().spawn_local(async move {
            let result = task.await;
            let Some(view) = weak.upgrade() else {
                return;
            };
            view.set_busy(false);
            if !view.session_open() {
                return;
            }
            let result = result.map(|outcome| {
                outcome
                    .map(|removed| tr_args("trash-toast-emptied", &[("count", count_arg(removed))]))
            });
            match result {
                Ok(Ok(message)) => view.finish(Ok(Ok(())), message, false),
                Ok(Err(error)) => view.finish(Ok(Err(error)), String::new(), false),
                Err(error) => view.finish(Err(error), String::new(), false),
            }
        });
    }

    fn finish(
        self: &Rc<Self>,
        result: Result<Result<(), AppError>, tokio::task::JoinError>,
        success: String,
        restored: bool,
    ) {
        match result {
            Ok(Ok(())) => {
                self.toast.add_toast(crate::ui::toast::plain(&success));
                if restored {
                    // The secret is back in its vault: the list must show it.
                    (self.on_changed)();
                }
            }
            Ok(Err(error)) => {
                tracing::warn!(%error, "trash operation failed");
                self.toast
                    .add_toast(crate::ui::toast::plain(&tr("trash-toast-failed")));
            }
            Err(error) => {
                tracing::warn!(%error, "trash operation task ended without a result");
                self.toast
                    .add_toast(crate::ui::toast::plain(&tr("trash-toast-failed")));
            }
        }
        self.reload();
    }

    /// Asks before an irreversible action; `on_confirm` runs only on the destructive answer.
    fn confirm(
        &self,
        heading: &str,
        body: &str,
        confirm_label: &str,
        on_confirm: impl Fn() + 'static,
    ) {
        let dialog = adw::MessageDialog::new(Some(&self.window), Some(heading), Some(body));
        dialog.add_response("cancel", &tr("trash-dialog-cancel"));
        dialog.add_response("confirm", confirm_label);
        dialog.set_response_appearance("confirm", adw::ResponseAppearance::Destructive);
        dialog.set_default_response(Some("cancel"));
        dialog.set_close_response("cancel");
        dialog.connect_response(None, move |_, response| {
            if response == "confirm" {
                on_confirm();
            }
        });
        dialog.present();
    }
}

fn status_page(icon: &str) -> adw::StatusPage {
    let page = adw::StatusPage::new();
    page.set_icon_name(Some(icon));
    page.add_css_class("compact");
    page.add_css_class("trash-status");
    page.set_vexpand(true);
    page
}

pub(super) fn build<TSecret, TVault>(deps: TrashDeps<TSecret, TVault>) -> TrashPage
where
    TSecret: SecretService + Send + Sync + 'static,
    TVault: VaultService + Send + Sync + 'static,
{
    let page = gtk4::ScrolledWindow::builder()
        .hexpand(true)
        .vexpand(true)
        .hscrollbar_policy(gtk4::PolicyType::Never)
        .build();
    let clamp = adw::Clamp::builder().maximum_size(860).build();
    let root = gtk4::Box::new(Orientation::Vertical, 18);
    root.add_css_class("trash-page");
    root.set_margin_top(24);
    root.set_margin_bottom(24);
    root.set_margin_start(16);
    root.set_margin_end(16);
    clamp.set_child(Some(&root));
    page.set_child(Some(&clamp));
    deps.stack
        .add_titled(&page, Some(PAGE_NAME), &tr("trash-title"));

    // Same header as the other pages: back to the secret list, the title, the page action.
    let back = crate::ui::widgets::back_button::BackButton::new(
        crate::ui::widgets::back_button::BackTarget::Page,
    );
    {
        let stack = deps.stack.clone();
        back.button().connect_clicked(move |_| {
            stack.set_visible_child_name("entries_view");
        });
    }
    let title = gtk4::Label::new(None);
    title.add_css_class("title-2");
    title.set_hexpand(true);
    title.set_xalign(0.0);
    let empty_button = gtk4::Button::new();
    empty_button.add_css_class("destructive-action");
    empty_button.add_css_class("pill");
    empty_button.set_valign(Align::Center);
    empty_button.set_sensitive(false);
    let header = gtk4::Box::new(Orientation::Horizontal, 10);
    header.append(back.button());
    header.append(&title);
    header.append(&empty_button);
    let subtitle = gtk4::Label::new(None);
    subtitle.add_css_class("dim-label");
    subtitle.set_halign(Align::Start);
    subtitle.set_wrap(true);
    subtitle.set_xalign(0.0);
    root.append(&header);
    root.append(&subtitle);

    let content = gtk4::Stack::builder()
        .transition_type(gtk4::StackTransitionType::Crossfade)
        .vhomogeneous(false)
        .build();

    let loading = gtk4::Box::new(Orientation::Vertical, 12);
    loading.set_halign(Align::Center);
    loading.set_valign(Align::Center);
    loading.set_margin_top(48);
    let spinner = gtk4::Spinner::new();
    spinner.set_spinning(true);
    spinner.set_size_request(32, 32);
    let loading_label = gtk4::Label::new(None);
    loading_label.add_css_class("dim-label");
    loading.append(&spinner);
    loading.append(&loading_label);
    content.add_named(&loading, Some("loading"));

    let group = adw::PreferencesGroup::new();
    content.add_named(&group, Some("list"));

    let empty_page = status_page("hv-trash-symbolic");
    content.add_named(&empty_page, Some("empty"));

    let error_page = status_page("hv-warning-symbolic");
    let retry = gtk4::Button::new();
    retry.add_css_class("pill");
    retry.set_halign(Align::Center);
    error_page.set_child(Some(&retry));
    content.add_named(&error_page, Some("error"));

    content.set_visible_child_name("loading");
    root.append(&content);

    let view = Rc::new(View {
        window: deps.window.clone(),
        toast: deps.toast.clone(),
        nav_count: deps.nav_count.clone(),
        runtime: deps.runtime.clone(),
        secrets: Arc::clone(&deps.secrets),
        vaults: Arc::clone(&deps.vaults),
        user_id: deps.user_id,
        key: Rc::clone(&deps.key),
        on_changed: Rc::clone(&deps.on_changed),
        back,
        title,
        subtitle,
        empty_button,
        content,
        loading_label,
        group,
        rows: RefCell::new(Vec::new()),
        empty_page,
        error_page,
        retry,
        entries: RefCell::new(None),
        failed: Cell::new(false),
        busy: Cell::new(false),
        generation: LoadGeneration::default(),
    });

    {
        let weak = Rc::downgrade(&view);
        view.empty_button.connect_clicked(move |_| {
            let Some(view) = weak.upgrade() else {
                return;
            };
            let count = view.entries.borrow().as_ref().map_or(0, Vec::len);
            if count == 0 {
                return;
            }
            let weak = Rc::downgrade(&view);
            view.confirm(
                &tr("trash-empty-heading"),
                &tr_args("trash-empty-body", &[("count", count_arg(count))]),
                &tr("trash-empty-confirm"),
                move || {
                    if let Some(view) = weak.upgrade() {
                        view.empty_all();
                    }
                },
            );
        });
    }
    {
        let weak = Rc::downgrade(&view);
        view.retry.connect_clicked(move |_| {
            if let Some(view) = weak.upgrade() {
                view.reload();
            }
        });
    }

    // One way in, whether from the sidebar or from the toast shown after a deletion.
    let show: Rc<dyn Fn()> = {
        let weak = Rc::downgrade(&view);
        let stack = deps.stack.clone();
        let navigation = deps.editor_navigation.clone();
        Rc::new(move || {
            let weak = weak.clone();
            let stack = stack.clone();
            navigation.request(move || {
                stack.set_visible_child_name(PAGE_NAME);
                if let Some(view) = weak.upgrade() {
                    view.reload();
                }
            });
        })
    };
    {
        let show = Rc::clone(&show);
        deps.nav_button.connect_clicked(move |_| show());
    }
    let show_action = gtk4::gio::SimpleAction::new(SHOW_ACTION, None);
    show_action.connect_activate(move |_, _| show());
    deps.window.add_action(&show_action);
    {
        let nav_button = deps.nav_button.clone();
        deps.stack.connect_visible_child_name_notify(move |stack| {
            let active = stack.visible_child_name().as_deref() == Some(PAGE_NAME);
            if active {
                nav_button.add_css_class("trash-navigation-active");
            } else {
                nav_button.remove_css_class("trash-navigation-active");
            }
        });
    }

    view.refresh_i18n();
    // The callbacks live as long as the window and own the view; widget handlers only hold
    // weak references, so there is no cycle.
    let reload_view = Rc::clone(&view);
    let clear_view = Rc::clone(&view);
    TrashPage {
        refresh_i18n: Rc::new(move || view.refresh_i18n()),
        reload: Rc::new(move || reload_view.reload()),
        clear: Rc::new(move || clear_view.clear()),
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    use heelonvault_core::models::UserRole;
    use heelonvault_core::repositories::secret_repository::SqlxSecretRepository;
    use heelonvault_core::repositories::team_repository::SqlxTeamRepository;
    use heelonvault_core::repositories::user_repository::{SqlxUserRepository, UserRepository};
    use heelonvault_core::repositories::vault_repository::SqlxVaultRepository;
    use heelonvault_core::services::audit_log_service::NoOpAuditLogService;
    use heelonvault_core::services::crypto_service::CryptoServiceImpl;
    use heelonvault_core::services::secret_service::SecretServiceImpl;
    use heelonvault_core::services::vault_service::VaultServiceImpl;

    fn pump_until(mut done: impl FnMut() -> bool) -> Result<(), Box<dyn std::error::Error>> {
        let context = glib::MainContext::default();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while !done() {
            if std::time::Instant::now() > deadline {
                return Err("timed out waiting for the trash page".into());
            }
            context.iteration(false);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        Ok(())
    }

    fn descendants_of<T: IsA<gtk4::Widget>>(widget: &impl IsA<gtk4::Widget>) -> Vec<T> {
        let mut found = Vec::new();
        let mut pending = vec![widget.clone().upcast::<gtk4::Widget>()];
        while let Some(current) = pending.pop() {
            if let Ok(typed) = current.clone().downcast::<T>() {
                found.push(typed);
            }
            let mut child = current.first_child();
            while let Some(next) = child {
                child = next.next_sibling();
                pending.push(next);
            }
        }
        found
    }

    /// Answers the confirmation the page just opened, as the user would.
    fn answer_confirmation(response: &str) -> Result<String, Box<dyn std::error::Error>> {
        let dialog = gtk4::Window::list_toplevels()
            .into_iter()
            .filter_map(|widget| widget.downcast::<adw::MessageDialog>().ok())
            .find(|dialog| dialog.is_visible())
            .ok_or("no confirmation shown")?;
        let heading = dialog
            .heading()
            .map(|text| text.to_string())
            .unwrap_or_default();
        assert_eq!(
            dialog.response_appearance("confirm"),
            adw::ResponseAppearance::Destructive
        );
        assert_eq!(dialog.default_response().as_deref(), Some("cancel"));
        dialog.response(response);
        dialog.close();
        Ok(heading)
    }

    fn button_in(
        row: &adw::ActionRow,
        class: &str,
    ) -> Result<gtk4::Button, Box<dyn std::error::Error>> {
        descendants_of::<gtk4::Button>(row)
            .into_iter()
            .find(|button| button.has_css_class(class))
            .ok_or_else(|| format!("missing {class}").into())
    }

    /// Native GTK check of the Trash page (run from `native_gtk_smoke`): the page opens in the
    /// main stack, lists the trash of every owned vault, restores, deletes for good, and
    /// empties the trash of *every* vault (the former dialog only emptied the first one).
    pub(in crate::ui::windows::main_window) fn native_trash_scenario()
    -> Result<(), Box<dyn std::error::Error>> {
        let runtime = tokio::runtime::Runtime::new()?;
        let _entered = runtime.enter();
        let pool = runtime.block_on(async {
            let pool = sqlx::sqlite::SqlitePoolOptions::new()
                .max_connections(1)
                .connect("sqlite::memory:")
                .await?;
            sqlx::migrate::Migrator::new(std::path::Path::new(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/migrations"
            )))
            .await?
            .run(&pool)
            .await?;
            Ok::<_, Box<dyn std::error::Error>>(pool)
        })?;
        let secrets = Arc::new(SecretServiceImpl::new(
            SqlxSecretRepository::new(pool.clone()),
            CryptoServiceImpl::default(),
            Arc::new(NoOpAuditLogService),
        ));
        let vaults = Arc::new(VaultServiceImpl::new(
            SqlxVaultRepository::new(pool.clone()),
            SqlxVaultRepository::new(pool.clone()),
            SqlxUserRepository::new(pool.clone()),
            SqlxTeamRepository::new(pool.clone()),
            Arc::new(NoOpAuditLogService),
            CryptoServiceImpl::default(),
        ));
        let user_id = Uuid::new_v4();
        runtime.block_on(SqlxUserRepository::new(pool.clone()).create_user_db(
            user_id,
            "trash-test",
            &UserRole::Admin,
        ))?;
        let master = vec![7u8; 32];
        // Two vaults, so emptying must reach both.
        for (vault_name, titles) in [
            ("Personnel", vec!["Messagerie", "Banque", "Forum"]),
            ("Travail", vec!["API production"]),
        ] {
            let vault = runtime.block_on(vaults.create_vault(
                user_id,
                vault_name,
                SecretBox::new(Box::new(master.clone())),
            ))?;
            for title in titles {
                let vault_key = runtime.block_on(
                    vaults.open_vault(vault.id, SecretBox::new(Box::new(master.clone()))),
                )?;
                let item = runtime.block_on(secrets.create_secret(
                    vault.id,
                    SecretType::Password,
                    Some(title.to_string()),
                    Some(r#"{"login":"alice"}"#.to_string()),
                    None,
                    None,
                    SecretBox::new(Box::new(b"synthetic-value".to_vec())),
                    vault_key,
                ))?;
                runtime.block_on(secrets.soft_delete(item.id))?;
            }
        }
        let trash_size = || -> Result<usize, Box<dyn std::error::Error>> {
            Ok(runtime
                .block_on(secrets.list_all_trash_by_user(user_id))?
                .len())
        };

        let window = adw::ApplicationWindow::builder()
            .default_width(1100)
            .default_height(900)
            .build();
        let toast = adw::ToastOverlay::new();
        let stack = gtk4::Stack::new();
        stack.add_named(
            &gtk4::Box::new(Orientation::Vertical, 0),
            Some("entries_view"),
        );
        toast.set_child(Some(&stack));
        window.set_content(Some(&toast));
        window.present();
        let nav_button = gtk4::Button::new();
        let nav_count = gtk4::Label::new(Some("0"));
        let changed = Rc::new(Cell::new(0u32));
        let page = build(TrashDeps {
            window: window.clone(),
            toast: toast.clone(),
            stack: stack.clone(),
            nav_button: nav_button.clone(),
            nav_count: nav_count.clone(),
            runtime: runtime.handle().clone(),
            secrets: Arc::clone(&secrets),
            vaults: Arc::clone(&vaults),
            user_id,
            key: Rc::new(RefCell::new(master.clone())),
            editor_navigation: super::super::editor_navigation::EditorNavigation::new(&window),
            on_changed: {
                let changed = Rc::clone(&changed);
                Rc::new(move || changed.set(changed.get() + 1))
            },
        });
        let trash_page = stack.child_by_name(PAGE_NAME).ok_or("missing trash page")?;
        let rows = || descendants_of::<adw::ActionRow>(&trash_page);
        let row = |title: &str| {
            rows()
                .into_iter()
                .find(|row| row.title() == title)
                .ok_or_else(|| format!("missing row {title}"))
        };

        // The sidebar entry opens a page of the main stack, not a window.
        nav_button.emit_clicked();
        assert_eq!(stack.visible_child_name().as_deref(), Some(PAGE_NAME));
        assert!(nav_button.has_css_class("trash-navigation-active"));
        pump_until(|| nav_count.text() == "4")?;
        assert_eq!(rows().len(), 4);
        let group = descendants_of::<adw::PreferencesGroup>(&trash_page)
            .into_iter()
            .next()
            .ok_or("missing trash list")?;
        assert_eq!(
            group.title().as_str(),
            tr_args("trash-count", &[("count", count_arg(4))])
        );
        assert!(
            rows()
                .iter()
                .all(|row| row.subtitle().is_some_and(|text| text.contains("alice"))),
            "type and login shown"
        );
        assert!(
            row("API production")?
                .subtitle()
                .is_some_and(|text| text.contains("Travail")),
            "the vault it returns to is shown"
        );

        // Restore: the secret leaves the trash and the secret list is refreshed.
        button_in(&row("Messagerie")?, "trash-restore-button")?.emit_clicked();
        pump_until(|| nav_count.text() == "3")?;
        assert_eq!(changed.get(), 1, "secret list refreshed after a restore");
        assert_eq!(trash_size()?, 3);

        // Delete for good: cancelling keeps the secret, confirming removes it.
        button_in(&row("Forum")?, "trash-delete-button")?.emit_clicked();
        let heading = answer_confirmation("cancel")?;
        assert_eq!(
            heading,
            tr_args("trash-delete-heading", &[("name", I18nArg::Str("Forum"))])
        );
        assert_eq!(trash_size()?, 3, "cancel keeps the secret");
        button_in(&row("Forum")?, "trash-delete-button")?.emit_clicked();
        answer_confirmation("confirm")?;
        pump_until(|| nav_count.text() == "2")?;
        assert_eq!(
            changed.get(),
            1,
            "a permanent deletion does not touch the list"
        );

        // Live retranslation re-renders the last load.
        assert!(heelonvault_core::i18n::set_language("fr"));
        (page.refresh_i18n)();
        assert_eq!(
            group.title().as_str(),
            tr_args("trash-count", &[("count", count_arg(2))])
        );
        assert!(heelonvault_core::i18n::set_language("en"));
        (page.refresh_i18n)();

        // Empty the trash: the two remaining secrets live in two different vaults.
        let empty_button = descendants_of::<gtk4::Button>(&trash_page)
            .into_iter()
            .find(|button| button.has_css_class("destructive-action"))
            .ok_or("missing empty button")?;
        assert!(empty_button.is_sensitive());
        empty_button.emit_clicked();
        assert_eq!(answer_confirmation("confirm")?, tr("trash-empty-heading"));
        pump_until(|| nav_count.text() == "0")?;
        assert_eq!(trash_size()?, 0, "every vault's trash is emptied");
        let empty_state = descendants_of::<adw::StatusPage>(&trash_page)
            .into_iter()
            .find(|status| status.is_child_visible() && status.title() == tr("trash-empty-title"));
        assert!(empty_state.is_some(), "empty state shown");
        assert!(!empty_button.is_sensitive(), "nothing left to empty");

        // The window action (toast "Show trash" button) opens the page too.
        stack.set_visible_child_name("entries_view");
        assert!(!nav_button.has_css_class("trash-navigation-active"));
        WidgetExt::activate_action(&window, &format!("win.{SHOW_ACTION}"), None)?;
        assert_eq!(stack.visible_child_name().as_deref(), Some(PAGE_NAME));

        // Locking forgets the rows.
        (page.clear)();
        assert_eq!(nav_count.text(), "0");
        assert!(rows().is_empty());
        window.destroy();
        Ok(())
    }
}
