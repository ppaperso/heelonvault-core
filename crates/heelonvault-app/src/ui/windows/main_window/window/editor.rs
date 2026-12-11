//! Inline secret editor page.
//!
//! The editor is not a modal dialog: it lives as a `secret_editor_view` page of the
//! main stack, so the sidebar stays visible while creating or editing a secret.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use gtk4::prelude::*;
use libadwaita as adw;
use tokio::runtime::Handle;
use tracing::info;
use uuid::Uuid;

use heelonvault_core::services::secret_service::SecretService;
use heelonvault_core::services::vault_service::VaultService;

use super::super::editor_navigation::EditorNavigation;
use crate::ui::dialogs::add_edit_dialog::{AddEditDialog, DialogMode};
use crate::ui::messages;

/// Everything the editor launcher needs to build an inline editor on demand.
pub struct EditorDeps<TSecret, TVault> {
    pub runtime_handle: Handle,
    pub secret_service: Arc<TSecret>,
    pub vault_service: Arc<TVault>,
    pub user_id: Uuid,
    pub session_master_key: Rc<RefCell<Vec<u8>>>,
    pub show_passwords_in_edit: Rc<Cell<bool>>,
    pub critical_operations: Rc<Cell<u32>>,
    pub navigation: EditorNavigation,
    pub main_stack: gtk4::Stack,
    pub editor_host: gtk4::Box,
    pub toast_overlay: adw::ToastOverlay,
    pub refresh_entries: Rc<dyn Fn()>,
    /// Categories and tags already used, offered while typing.
    pub classification: Rc<dyn Fn() -> crate::ui::widgets::classification::Suggestions>,
}

/// Create the editor host container and register it as the `secret_editor_view` stack page.
pub fn build_editor_page(main_stack: &gtk4::Stack) -> gtk4::Box {
    let editor_host = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Vertical)
        .vexpand(true)
        .hexpand(true)
        .build();
    main_stack.add_titled(
        &editor_host,
        Some("secret_editor_view"),
        heelonvault_core::tr!("main-stack-editor").as_str(),
    );
    editor_host
}

/// Build the callback that swaps the editor page content and brings it to the front.
///
/// Returns a no-op when the session is locked: the master key is required to decrypt the
/// secret being edited, so opening the editor without it would expose an empty form.
pub fn build_editor_launcher<TSecret, TVault>(
    deps: EditorDeps<TSecret, TVault>,
) -> Rc<dyn Fn(DialogMode)>
where
    TSecret: SecretService + Send + Sync + 'static,
    TVault: VaultService + Send + Sync + 'static,
{
    let deps = Rc::new(deps);
    Rc::new(move |mode| {
        let deps = Rc::clone(&deps);
        deps.navigation.clone().request(move || {
            let Some(master_key) =
                super::super::MainWindow::snapshot_session_master_key(&deps.session_master_key)
            else {
                info!("secret editor blocked: session is locked");
                return;
            };

            while let Some(child) = deps.editor_host.first_child() {
                deps.editor_host.remove(&child);
            }

            let stack_for_cancel = deps.main_stack.clone();
            let return_page = if deps.main_stack.visible_child_name().as_deref()
                == Some("security_center_view")
            {
                "security_center_view"
            } else {
                "entries_view"
            };
            let refresh_on_return = Rc::clone(&deps.refresh_entries);
            let navigation_for_cancel = deps.navigation.clone();
            let inline_view = AddEditDialog::build_inline(
                deps.runtime_handle.clone(),
                Arc::clone(&deps.secret_service),
                Arc::clone(&deps.vault_service),
                deps.user_id,
                master_key,
                deps.show_passwords_in_edit.get(),
                mode,
                deps.navigation.busy(),
                Rc::clone(&deps.critical_operations),
                move || {
                    let stack = stack_for_cancel.clone();
                    let refresh = Rc::clone(&refresh_on_return);
                    navigation_for_cancel.request(move || {
                        stack.set_visible_child_name(return_page);
                        if return_page == "security_center_view" {
                            refresh();
                        }
                    });
                },
                {
                    let refresh_after_save = Rc::clone(&deps.refresh_entries);
                    let toast_overlay = deps.toast_overlay.clone();
                    move |saved_title: String, password_changed: bool| {
                        refresh_after_save();
                        let message = if password_changed {
                            heelonvault_core::tr!("toast-password-updated")
                        } else {
                            messages::toast_secret_saved(saved_title.as_str())
                        };
                        toast_overlay.add_toast(crate::ui::toast::plain(message.as_str()));
                    }
                },
                {
                    let refresh_after_delete = Rc::clone(&deps.refresh_entries);
                    let toast_overlay = deps.toast_overlay.clone();
                    move |deleted_title: String| {
                        refresh_after_delete();
                        let message = messages::toast_secret_deleted(deleted_title.as_str());
                        // The deleted secret is one click away from being restored.
                        toast_overlay.add_toast(crate::ui::toast::with_action(
                            message.as_str(),
                            heelonvault_core::tr!("toast-trash-open").as_str(),
                            format!("win.{}", super::super::trash_page::SHOW_ACTION).as_str(),
                        ));
                    }
                },
            );

            inline_view
                .classification
                .set_suggestions((deps.classification)());
            deps.editor_host.append(&inline_view.container);
            deps.navigation.install(inline_view.state);
            deps.main_stack.set_visible_child_name("secret_editor_view");
        });
    })
}
