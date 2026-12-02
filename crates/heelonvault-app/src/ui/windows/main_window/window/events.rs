//! Events module - Event handlers for main window
//!
//! This module contains all event handlers and callback setup functions.
//! Each handler function takes the necessary state and widgets as parameters.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use gtk4::glib;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;
use sqlx::SqlitePool;

use super::super::auto_lock;
use crate::ui::windows::main_window::types::SecretQuickActions;
#[cfg(feature = "premium")]
use heelonvault_premium::services::audit_report_service::AuditReportService;
#[cfg(feature = "premium")]
use heelonvault_premium::services::license_service::LicenseService;
use tokio::runtime::Handle;
use tracing::{info, warn};
use uuid::Uuid;

use crate::ui::view_preferences::SecretViewMode;
use crate::ui::windows::main_window::{AuditFilter, SecretCategoryFilter, SecretSortMode};

/// Highlight class of the active status-row toggle (sort and layout buttons).
const SORT_BUTTON_ACTIVE_CLASS: &str = "vault-secret-sort-button-active";

/// Setup the window close request handler
///
/// This handler checks if there are critical operations in flight and defers
/// the close request if so, otherwise persists the window state and triggers logout.
pub fn setup_window_close_handler(
    window: &adw::ApplicationWindow,
    critical_ops_in_flight: Rc<Cell<u32>>,
    on_logout: Rc<RefCell<Option<Rc<dyn Fn()>>>>,
    navigation: super::super::editor_navigation::EditorNavigation,
) {
    let critical_ops_for_close = Rc::clone(&critical_ops_in_flight);
    let on_logout_for_close = Rc::clone(&on_logout);

    window.connect_close_request(move |win| {
        info!("main window close requested");
        if critical_ops_for_close.get() > 0 {
            warn!(
                critical_ops_in_flight = critical_ops_for_close.get(),
                "main window close deferred because a critical operation is still running"
            );
            crate::ui::windows::main_window::MainWindow::show_feedback_dialog(
                win,
                heelonvault_core::i18n::tr("main-close-busy-title").as_str(),
                heelonvault_core::i18n::tr("main-close-busy-body").as_str(),
            );
            return glib::Propagation::Stop;
        }

        let win = win.clone();
        let on_logout = Rc::clone(&on_logout_for_close);
        navigation.request(move || {
            crate::ui::window_sizing::persist_main_window_state(
                win.width(),
                win.height(),
                win.is_fullscreen(),
            );
            if let Some(callback) = on_logout.borrow().as_ref() {
                callback();
            }
        });
        glib::Propagation::Stop
    });
}

/// Setup the profile popover show handler
///
/// Refreshes the login history when the popover is shown.
pub fn setup_profile_popover_handlers(
    profile_popover: &gtk4::Popover,
    profile_button: &gtk4::MenuButton,
    runtime_handle: Handle,
    database_pool: SqlitePool,
    admin_user_id: Uuid,
    login_history_list: gtk4::Box,
) {
    let runtime_for_login_history = runtime_handle.clone();
    let db_for_login_history = database_pool.clone();
    let history_list_for_show = login_history_list.clone();
    let runtime_for_login_history_click = runtime_handle.clone();
    let db_for_login_history_click = database_pool.clone();
    let history_list_for_click = login_history_list.clone();

    profile_popover.connect_show(move |_| {
        super::super::MainWindow::refresh_login_history_popover(
            runtime_for_login_history.clone(),
            db_for_login_history.clone(),
            admin_user_id,
            history_list_for_show.clone(),
        );
    });

    profile_button.connect_notify_local(Some("active"), move |button, _| {
        if !button.property::<bool>("active") {
            return;
        }
        super::super::MainWindow::refresh_login_history_popover(
            runtime_for_login_history_click.clone(),
            db_for_login_history_click.clone(),
            admin_user_id,
            history_list_for_click.clone(),
        );
    });
}

/// Setup the PIN status badge clicked handler
///
/// Opens the PIN setup dialog when the badge is clicked.
#[allow(clippy::too_many_arguments)]
pub fn setup_pin_badge_handler(
    header_pin_btn: &gtk4::Button,
    window: adw::ApplicationWindow,
    session_master_key: Rc<RefCell<Vec<u8>>>,
    pin_cache: Rc<RefCell<Option<heelonvault_core::services::pin_cache_service::PinCache>>>,
    on_pin_state_cb: Rc<RefCell<Option<Rc<dyn Fn(bool)>>>>,
    admin_user_id: Uuid,
) {
    let win_for_header_pin = window.clone();
    let session_for_header_pin = Rc::clone(&session_master_key);
    let pin_cache_for_header_pin = Rc::clone(&pin_cache);
    let on_pin_state_for_header = Rc::clone(&on_pin_state_cb);

    header_pin_btn.connect_clicked(move |_| {
        let key_snapshot = {
            let k = session_for_header_pin.borrow();
            if k.is_empty() {
                return;
            }
            secrecy::SecretBox::new(Box::new(k.clone()))
        };
        let currently_active = pin_cache_for_header_pin.borrow().is_some();
        let cache_for_created = Rc::clone(&pin_cache_for_header_pin);
        let state_for_created = Rc::clone(&on_pin_state_for_header);
        let cache_for_disabled = Rc::clone(&pin_cache_for_header_pin);
        let state_for_disabled = Rc::clone(&on_pin_state_for_header);

        let dialog = crate::ui::dialogs::pin_setup_dialog::PinSetupDialog::new(
            &win_for_header_pin,
            key_snapshot,
            admin_user_id,
            move |new_cache| {
                *cache_for_created.borrow_mut() = Some(new_cache);
                if let Some(ref cb) = *state_for_created.borrow() {
                    cb(true);
                }
            },
            move || {
                let _ = cache_for_disabled.borrow_mut().take();
                if let Some(ref cb) = *state_for_disabled.borrow() {
                    cb(false);
                }
            },
            currently_active,
        );
        dialog.present();
    });
}

/// Setup the panic button clicked handler
///
/// Shows a confirmation dialog and exits the application if confirmed.
pub fn setup_panic_button_handler(panic_button: &gtk4::Button, window: adw::ApplicationWindow) {
    let window_for_panic = window.clone();

    panic_button.connect_clicked(move |_| {
        let dialog = adw::MessageDialog::new(
            Some(&window_for_panic),
            Some(heelonvault_core::tr!("main-panic-title").as_str()),
            Some(heelonvault_core::tr!("main-panic-body").as_str()),
        );
        dialog.add_response(
            "cancel",
            heelonvault_core::tr!("main-panic-cancel").as_str(),
        );
        dialog.add_response(
            "wipe_exit",
            heelonvault_core::tr!("main-panic-confirm").as_str(),
        );
        dialog.set_response_appearance("wipe_exit", adw::ResponseAppearance::Destructive);
        dialog.set_default_response(Some("cancel"));
        dialog.set_close_response("cancel");
        dialog.connect_response(None, |_dlg, response| {
            if response == "wipe_exit" {
                // Journalise l'événement avant la sortie.
                // DailyLogFileWriter est synchrone : le message est écrit
                // sur disque avant que process::exit ne termine le processus.
                info!("Panic mode activated - wiping memory and exiting");
                crate::ui::sensitive_clipboard::clear_now();
                // Les SecretBox allouées dans les closures GTK seront
                // retirées de la mémoire virtuelle par le noyau lors de la
                // libération du tas du processus. L'OS zero-fill les pages
                // avant de les réattribuer (comportement garanti par Linux).
                std::process::exit(0);
            }
        });
        dialog.present();
    });
}

/// Setup the add button clicked handler
///
/// Opens the editor dialog for creating a new secret.
///
/// Note: This uses a generic type parameter for VaultService to avoid dyn compatibility issues.
#[allow(clippy::too_many_arguments)]
pub fn setup_add_button_handler<TVault>(
    add_button: &gtk4::Button,
    window: adw::ApplicationWindow,
    active_vault_id: Rc<RefCell<Option<Uuid>>>,
    runtime_handle: Handle,
    vault_service: Arc<TVault>,
    open_editor: Rc<dyn Fn(crate::ui::dialogs::add_edit_dialog::DialogMode)>,
    admin_user_id: Uuid,
) where
    TVault: heelonvault_core::services::vault_service::VaultService + Send + Sync + 'static,
{
    let open_editor_for_add = Rc::clone(&open_editor);
    let active_vault_for_add = Rc::clone(&active_vault_id);
    let runtime_for_add = runtime_handle.clone();
    let vault_service_for_add = Arc::clone(&vault_service);
    let window_for_add = window.clone();

    add_button.connect_clicked(move |_| {
        let maybe_vault_id = *active_vault_for_add.borrow();
        let Some(vault_id) = maybe_vault_id else {
            open_editor_for_add(crate::ui::dialogs::add_edit_dialog::DialogMode::Create);
            return;
        };

        let (sender, receiver) = tokio::sync::oneshot::channel();
        let runtime_for_task = runtime_for_add.clone();
        let vault_for_task = Arc::clone(&vault_service_for_add);
        std::thread::spawn(move || {
            let result = runtime_for_task.block_on(async move {
                let access = vault_for_task
                    .get_vault_access_for_user(admin_user_id, vault_id)
                    .await?
                    .ok_or({
                        heelonvault_core::errors::AppError::Authorization(
                            heelonvault_core::errors::AccessDeniedReason::VaultAccessDenied,
                        )
                    })?;
                let is_shared = access.vault.owner_user_id != admin_user_id;
                Ok::<bool, heelonvault_core::errors::AppError>(
                    !is_shared || access.role.can_admin(),
                )
            });
            let _ = sender.send(result);
        });

        let open_editor_for_result = Rc::clone(&open_editor_for_add);
        let window_for_result = window_for_add.clone();
        glib::MainContext::default().spawn_local(async move {
            match receiver.await {
                Ok(Ok(true)) => {
                    open_editor_for_result(
                        crate::ui::dialogs::add_edit_dialog::DialogMode::CreateInVault(vault_id),
                    );
                }
                Ok(Ok(false)) => {
                    crate::ui::windows::main_window::MainWindow::show_feedback_dialog(
                        &window_for_result,
                        heelonvault_core::tr!("main-add-shared-denied-title").as_str(),
                        heelonvault_core::tr!("main-add-shared-denied-body").as_str(),
                    );
                }
                _ => {
                    crate::ui::windows::main_window::MainWindow::show_feedback_dialog(
                        &window_for_result,
                        heelonvault_core::tr!("main-add-shared-denied-title").as_str(),
                        heelonvault_core::tr!("main-list-unavailable-description").as_str(),
                    );
                }
            }
        });
    });
}

/// Setup the trash button clicked handler
///
/// Opens the trash dialog for managing deleted secrets.
///
/// Note: This uses generic type parameters to avoid dyn compatibility issues.
#[allow(clippy::too_many_arguments)]
pub fn setup_trash_button_handler<TSecret, TVault>(
    trash_button: &gtk4::Button,
    application: &adw::Application,
    window: adw::ApplicationWindow,
    runtime_handle: Handle,
    secret_service: Arc<TSecret>,
    vault_service: Arc<TVault>,
    admin_user_id: Uuid,
    session_master_key: Rc<RefCell<Vec<u8>>>,
    refresh_after_trash: Rc<dyn Fn()>,
) where
    TSecret: heelonvault_core::services::secret_service::SecretService + Send + Sync + 'static,
    TVault: heelonvault_core::services::vault_service::VaultService + Send + Sync + 'static,
{
    let app_for_trash = application.clone();
    let window_for_trash = window.clone();
    let runtime_for_trash = runtime_handle.clone();
    let secret_for_trash = Arc::clone(&secret_service);
    let vault_for_trash = Arc::clone(&vault_service);
    let admin_user_for_trash = admin_user_id;
    let session_master_for_trash = Rc::clone(&session_master_key);
    let refresh_for_trash = Rc::clone(&refresh_after_trash);

    trash_button.connect_clicked(move |_| {
        let Some(master_key) =
            super::super::MainWindow::snapshot_session_master_key(&session_master_for_trash)
        else {
            info!("trash access blocked: session is locked");
            return;
        };
        let refresh_after_trash = Rc::clone(&refresh_for_trash);
        let dialog = crate::ui::dialogs::trash_dialog::TrashDialog::new(
            &app_for_trash,
            &window_for_trash,
            runtime_for_trash.clone(),
            Arc::clone(&secret_for_trash),
            Arc::clone(&vault_for_trash),
            admin_user_for_trash,
            master_key,
            move || {
                refresh_after_trash();
            },
        );
        dialog.present();
    });
}

/// Setup the sort button handlers
///
/// Connects click handlers to the sort buttons (copy count, title, risk).
pub fn setup_sort_button_handlers(
    sort_usage_button: &gtk4::Button,
    sort_title_button: &gtk4::Button,
    sort_risk_button: &gtk4::Button,
    secret_flow: gtk4::FlowBox,
    filter_runtime: crate::ui::windows::main_window::types::FilterRuntime,
) {
    let flow_for_usage_sort = secret_flow.clone();
    let filter_for_usage_sort = filter_runtime.clone();
    let usage_button = sort_usage_button.clone();
    let title_button = sort_title_button.clone();
    let risk_button = sort_risk_button.clone();
    sort_usage_button.connect_clicked(move |_| {
        filter_for_usage_sort
            .selected_sort
            .set(crate::ui::windows::main_window::SecretSortMode::Usage);
        update_sort_button_states(
            &usage_button,
            &title_button,
            &risk_button,
            crate::ui::windows::main_window::SecretSortMode::Usage,
        );
        apply_filters(&flow_for_usage_sort, &filter_for_usage_sort);
    });

    let flow_for_title_sort = secret_flow.clone();
    let filter_for_title_sort = filter_runtime.clone();
    let usage_button = sort_usage_button.clone();
    let title_button = sort_title_button.clone();
    let risk_button = sort_risk_button.clone();
    sort_title_button.connect_clicked(move |_| {
        filter_for_title_sort
            .selected_sort
            .set(crate::ui::windows::main_window::SecretSortMode::Title);
        update_sort_button_states(
            &usage_button,
            &title_button,
            &risk_button,
            crate::ui::windows::main_window::SecretSortMode::Title,
        );
        apply_filters(&flow_for_title_sort, &filter_for_title_sort);
    });

    let flow_for_risk_sort = secret_flow.clone();
    let filter_for_risk_sort = filter_runtime.clone();
    let usage_button = sort_usage_button.clone();
    let title_button = sort_title_button.clone();
    let risk_button = sort_risk_button.clone();
    sort_risk_button.connect_clicked(move |_| {
        filter_for_risk_sort
            .selected_sort
            .set(crate::ui::windows::main_window::SecretSortMode::Risk);
        update_sort_button_states(
            &usage_button,
            &title_button,
            &risk_button,
            crate::ui::windows::main_window::SecretSortMode::Risk,
        );
        apply_filters(&flow_for_risk_sort, &filter_for_risk_sort);
    });
}

/// Wire the category and audit sidebar lists to the flow box filters.
pub fn setup_sidebar_filter_handlers(
    sidebar_panel: &crate::ui::windows::main_window::SidebarWidgets,
    main_stack: &gtk4::Stack,
    secret_flow: gtk4::FlowBox,
    filter_runtime: crate::ui::windows::main_window::types::FilterRuntime,
    navigation: super::super::editor_navigation::EditorNavigation,
) {
    let flow_for_category = secret_flow.clone();
    let filter_for_category = filter_runtime.clone();
    let stack_for_category = main_stack.clone();
    navigation.guard_selection(
        &sidebar_panel.category_list,
        Rc::new(Cell::new(false)),
        move |row| {
            stack_for_category.set_visible_child_name("entries_view");
            let category = match row.index() {
                1 => SecretCategoryFilter::Password,
                2 => SecretCategoryFilter::Passphrase,
                3 => SecretCategoryFilter::ApiToken,
                4 => SecretCategoryFilter::SshKey,
                5 => SecretCategoryFilter::SecureDocument,
                _ => SecretCategoryFilter::All,
            };
            filter_for_category.selected_category.set(category);
            apply_filters(&flow_for_category, &filter_for_category);
        },
    );

    let flow_for_audit = secret_flow;
    let filter_for_audit = filter_runtime;
    let stack_for_audit = main_stack.clone();
    navigation.guard_selection(
        &sidebar_panel.audit_list,
        Rc::new(Cell::new(false)),
        move |row| {
            stack_for_audit.set_visible_child_name("entries_view");
            let audit = match row.index() {
                1 => AuditFilter::Weak,
                2 => AuditFilter::Duplicate,
                _ => AuditFilter::All,
            };
            filter_for_audit.selected_audit.set(audit);
            apply_filters(&flow_for_audit, &filter_for_audit);
        },
    );
}

/// Update the visual state of sort buttons
pub fn update_sort_button_states(
    usage_button: &gtk4::Button,
    title_button: &gtk4::Button,
    risk_button: &gtk4::Button,
    selected: SecretSortMode,
) {
    use crate::ui::windows::main_window::SecretSortMode;

    // Remove active class from all buttons first
    usage_button.remove_css_class(SORT_BUTTON_ACTIVE_CLASS);
    title_button.remove_css_class(SORT_BUTTON_ACTIVE_CLASS);
    risk_button.remove_css_class(SORT_BUTTON_ACTIVE_CLASS);

    // Add active class to the selected button
    match selected {
        SecretSortMode::Usage => usage_button.add_css_class(SORT_BUTTON_ACTIVE_CLASS),
        SecretSortMode::Title => title_button.add_css_class(SORT_BUTTON_ACTIVE_CLASS),
        SecretSortMode::Risk => risk_button.add_css_class(SORT_BUTTON_ACTIVE_CLASS),
    }
}

/// Wire the grid / list toggle: switch the flow layout, remember the choice, and rebuild
/// the secret widgets in the new layout (`rebuild_secrets`, from the last load).
pub fn setup_view_mode_handlers(
    view_grid_button: &gtk4::Button,
    view_list_button: &gtk4::Button,
    secret_flow: gtk4::FlowBox,
    filter_runtime: crate::ui::windows::main_window::types::FilterRuntime,
    rebuild_secrets: Rc<dyn Fn()>,
) {
    let switch_to: Rc<dyn Fn(SecretViewMode)> = {
        let grid_button = view_grid_button.clone();
        let list_button = view_list_button.clone();
        Rc::new(move |mode: SecretViewMode| {
            if filter_runtime.view_mode.get() == mode {
                return;
            }
            filter_runtime.view_mode.set(mode);
            update_view_button_states(&grid_button, &list_button, mode);
            crate::ui::windows::main_window::center::apply_view_mode_to_flow(&secret_flow, mode);
            crate::ui::view_preferences::persist_secret_view_mode(mode);
            rebuild_secrets();
        })
    };

    let switch_for_grid = Rc::clone(&switch_to);
    view_grid_button.connect_clicked(move |_| switch_for_grid(SecretViewMode::Grid));
    view_list_button.connect_clicked(move |_| switch_to(SecretViewMode::List));
}

/// Highlight the button of the active secret layout.
pub fn update_view_button_states(
    grid_button: &gtk4::Button,
    list_button: &gtk4::Button,
    selected: SecretViewMode,
) {
    grid_button.remove_css_class(SORT_BUTTON_ACTIVE_CLASS);
    list_button.remove_css_class(SORT_BUTTON_ACTIVE_CLASS);
    match selected {
        SecretViewMode::Grid => grid_button.add_css_class(SORT_BUTTON_ACTIVE_CLASS),
        SecretViewMode::List => list_button.add_css_class(SORT_BUTTON_ACTIVE_CLASS),
    }
}

/// Apply the current filters to the secret flow
pub fn apply_filters(
    flow: &gtk4::FlowBox,
    _filter_runtime: &crate::ui::windows::main_window::types::FilterRuntime,
) {
    // Trigger the flow box to re-filter and re-sort its children
    flow.invalidate_filter();
    flow.invalidate_sort();
}

/// Setup the multivault toggle handler
///
/// Toggles between global search and vault-specific search.
pub fn setup_multivault_toggle_handler(
    multivault_toggle: &gtk4::ToggleButton,
    is_global_search: Rc<Cell<bool>>,
    filter_runtime: crate::ui::windows::main_window::types::FilterRuntime,
    search_entry: gtk4::SearchEntry,
    global_search_reload: Rc<dyn Fn(bool)>,
) {
    let is_global_search_for_toggle = Rc::clone(&is_global_search);
    let search_entry_for_toggle = search_entry.clone();
    let filter_for_toggle = filter_runtime.clone();
    let global_reload_for_toggle = Rc::clone(&global_search_reload);

    multivault_toggle.connect_toggled(move |toggle| {
        let is_global = toggle.is_active();
        is_global_search_for_toggle.set(is_global);
        // Sync current search text so the reload applies it immediately
        *filter_for_toggle.search_text.borrow_mut() = search_entry_for_toggle.text().to_string();
        global_reload_for_toggle(is_global);
    });
}

/// Setup the search entry handlers
///
/// Handles search text changes and Enter key activation.
pub fn setup_search_entry_handlers(
    search_entry: &gtk4::SearchEntry,
    secret_flow: gtk4::FlowBox,
    filter_runtime: crate::ui::windows::main_window::types::FilterRuntime,
) {
    // Search text changed handler
    let flow_for_search = secret_flow.clone();
    let filter_for_search = filter_runtime.clone();
    search_entry.connect_search_changed(move |entry| {
        *filter_for_search.search_text.borrow_mut() = entry.text().to_string();
        apply_filters(&flow_for_search, &filter_for_search);
    });

    // Enter key handler - jump to first visible card
    let flow_for_search_activate = secret_flow.clone();
    search_entry.connect_activate(move |entry| {
        // Enter may arrive before SearchEntry's debounced search-changed signal.
        *filter_runtime.search_text.borrow_mut() = entry.text().to_string();
        apply_filters(&flow_for_search_activate, &filter_runtime);
        let mut cursor = flow_for_search_activate.first_child();
        while let Some(widget) = cursor {
            let next = widget.next_sibling();
            if let Ok(flow_child) = widget.downcast::<gtk4::FlowBoxChild>()
                && flow_child.is_visible()
                && flow_child.is_child_visible()
            {
                flow_for_search_activate.select_child(&flow_child);
                flow_child.grab_focus();
                break;
            }
            cursor = next;
        }
    });
}

/// Setup the key controller for auto-lock and keyboard shortcuts
///
/// Handles Ctrl+F globally; card actions and navigation only while the list owns focus.
#[allow(clippy::too_many_arguments)]
pub fn setup_key_controller(
    window: &adw::ApplicationWindow,
    search_entry: &gtk4::SearchEntry,
    secret_flow: &gtk4::FlowBox,
    actions_by_widget: Rc<RefCell<HashMap<String, SecretQuickActions>>>,
    auto_lock_source: Rc<RefCell<Option<glib::SourceId>>>,
    auto_lock_armed: Rc<Cell<bool>>,
    auto_lock_timeout_secs: Rc<Cell<u64>>,
    on_auto_lock: Rc<RefCell<Option<Rc<dyn Fn()>>>>,
    session_master_key: Rc<RefCell<Vec<u8>>>,
) {
    let key_controller = gtk4::EventControllerKey::new();
    key_controller.set_propagation_phase(gtk4::PropagationPhase::Capture);
    let window_for_key = window.clone();
    let search_entry_for_key = search_entry.clone();
    let flow_for_key = secret_flow.clone();
    let actions_for_key = actions_by_widget.clone();
    let source_for_key = Rc::clone(&auto_lock_source);
    let armed_for_key = Rc::clone(&auto_lock_armed);
    let timeout_for_key = Rc::clone(&auto_lock_timeout_secs);
    let callback_for_key = Rc::clone(&on_auto_lock);
    let session_for_key = Rc::clone(&session_master_key);

    key_controller.connect_key_pressed(move |_controller, key, _keycode, state| {
        auto_lock::reset_auto_lock_timer(
            &window_for_key,
            &source_for_key,
            &armed_for_key,
            timeout_for_key.get(),
            &callback_for_key,
            &session_for_key,
        );

        let ctrl_or_meta = state.contains(gtk4::gdk::ModifierType::CONTROL_MASK)
            || state.contains(gtk4::gdk::ModifierType::META_MASK);

        if ctrl_or_meta && matches!(key, gtk4::gdk::Key::f | gtk4::gdk::Key::F) {
            search_entry_for_key.grab_focus();
            search_entry_for_key.select_region(0, -1);
            return glib::Propagation::Stop;
        }

        // Composite inputs focus an internal GtkText, not their outer widget.
        // A selected card alone must never steal keys from another control.
        let focus_is_in_grid =
            gtk4::prelude::GtkWindowExt::focus(&window_for_key).is_some_and(|focus| {
                focus == flow_for_key.clone().upcast::<gtk4::Widget>()
                    || focus.is_ancestor(&flow_for_key)
            });
        if !focus_is_in_grid {
            return glib::Propagation::Proceed;
        }

        if ctrl_or_meta
            && matches!(
                key,
                gtk4::gdk::Key::c
                    | gtk4::gdk::Key::C
                    | gtk4::gdk::Key::l
                    | gtk4::gdk::Key::L
                    | gtk4::gdk::Key::u
                    | gtk4::gdk::Key::U
            )
            && let Some(selected_child) = flow_for_key.selected_children().first().cloned()
            && let Some(card_widget) = selected_child.child()
        {
            let widget_key = card_widget.widget_name().to_string();
            if let Some(actions) = actions_for_key.borrow().get(&widget_key) {
                match key {
                    gtk4::gdk::Key::c | gtk4::gdk::Key::C => {
                        actions.copy_password.emit_clicked();
                        return glib::Propagation::Stop;
                    }
                    gtk4::gdk::Key::l | gtk4::gdk::Key::L => {
                        if let Some(button) = &actions.copy_login {
                            button.emit_clicked();
                            return glib::Propagation::Stop;
                        }
                    }
                    gtk4::gdk::Key::u | gtk4::gdk::Key::U => {
                        if let Some(button) = &actions.open_url {
                            button.emit_clicked();
                            return glib::Propagation::Stop;
                        }
                    }
                    _ => {}
                }
            }
        }

        if matches!(
            key,
            gtk4::gdk::Key::Left
                | gtk4::gdk::Key::Right
                | gtk4::gdk::Key::Up
                | gtk4::gdk::Key::Down
        ) && !state.intersects(
            gtk4::gdk::ModifierType::CONTROL_MASK
                | gtk4::gdk::ModifierType::META_MASK
                | gtk4::gdk::ModifierType::ALT_MASK
                | gtk4::gdk::ModifierType::SHIFT_MASK,
        ) {
            let mut visible_children: Vec<gtk4::FlowBoxChild> = Vec::new();
            let mut cursor = flow_for_key.first_child();
            while let Some(widget) = cursor {
                let next = widget.next_sibling();
                if let Ok(flow_child) = widget.downcast::<gtk4::FlowBoxChild>()
                    && flow_child.is_visible()
                    && flow_child.is_child_visible()
                {
                    visible_children.push(flow_child);
                }
                cursor = next;
            }

            if visible_children.is_empty() {
                return glib::Propagation::Proceed;
            }

            let selected_idx = flow_for_key
                .selected_children()
                .first()
                .and_then(|selected| visible_children.iter().position(|child| child == selected))
                .unwrap_or(0);

            let per_line = usize::try_from(flow_for_key.max_children_per_line())
                .unwrap_or(1)
                .max(1);
            let target_idx = match key {
                gtk4::gdk::Key::Left => selected_idx.saturating_sub(1),
                gtk4::gdk::Key::Right => {
                    (selected_idx.saturating_add(1)).min(visible_children.len() - 1)
                }
                gtk4::gdk::Key::Up => selected_idx.saturating_sub(per_line),
                gtk4::gdk::Key::Down => {
                    (selected_idx.saturating_add(per_line)).min(visible_children.len() - 1)
                }
                _ => selected_idx,
            };

            flow_for_key.select_child(&visible_children[target_idx]);
            visible_children[target_idx].grab_focus();
            return glib::Propagation::Stop;
        }

        glib::Propagation::Proceed
    });
    window.add_controller(key_controller);
}

/// Setup the motion controller for auto-lock reset
///
/// Resets the auto-lock timer when the mouse moves.
pub fn setup_motion_controller(
    window: &adw::ApplicationWindow,
    auto_lock_source: Rc<RefCell<Option<glib::SourceId>>>,
    auto_lock_armed: Rc<Cell<bool>>,
    auto_lock_timeout_secs: Rc<Cell<u64>>,
    on_auto_lock: Rc<RefCell<Option<Rc<dyn Fn()>>>>,
    session_master_key: Rc<RefCell<Vec<u8>>>,
) {
    let motion_controller = gtk4::EventControllerMotion::new();
    let window_for_motion = window.clone();
    let source_for_motion = Rc::clone(&auto_lock_source);
    let armed_for_motion = Rc::clone(&auto_lock_armed);
    let timeout_for_motion = Rc::clone(&auto_lock_timeout_secs);
    let callback_for_motion = Rc::clone(&on_auto_lock);
    let session_for_motion = Rc::clone(&session_master_key);
    motion_controller.connect_motion(move |_controller, _x, _y| {
        auto_lock::reset_auto_lock_timer(
            &window_for_motion,
            &source_for_motion,
            &armed_for_motion,
            timeout_for_motion.get(),
            &callback_for_motion,
            &session_for_motion,
        );
    });
    window.add_controller(motion_controller);
}

/// Open the license diagnostics (Trust console) from the header Premium pill.
#[cfg(feature = "premium")]
pub fn connect_license_diagnostics(
    button: &gtk4::Button,
    window: &adw::ApplicationWindow,
    license_service: Arc<LicenseService>,
) {
    let window = window.clone();
    button.connect_clicked(move |_| {
        crate::ui::windows::main_window::certification::show_certification_diagnostics_dialog(
            &window,
            Arc::clone(&license_service),
            Rc::new(
                move |window: &adw::ApplicationWindow, title: &str, message: &str| {
                    super::super::MainWindow::show_feedback_dialog(window, title, message);
                },
            ),
        );
    });
}

/// Setup the certification popover and handlers (premium feature)
///
/// Creates the certification menu with report buttons (24h, 7d, 30d) and diagnostics, and
/// returns the callback that re-applies its translations on a language change.
#[cfg(feature = "premium")]
pub fn setup_certification_handlers(
    certification_menu_button: &gtk4::MenuButton,
    window: &adw::ApplicationWindow,
    toast_overlay: &adw::ToastOverlay,
    license_service: Arc<LicenseService>,
    audit_report_service: Arc<AuditReportService>,
    report_customer_name: String,
) -> Rc<dyn Fn()> {
    use heelonvault_core::i18n::{I18nArg, tr, tr_args};
    use heelonvault_core::services::audit_report_provider::ReportError;

    let certification_popover = gtk4::Popover::new();
    certification_popover.set_has_arrow(true);
    certification_popover.set_autohide(true);

    let certification_menu_box = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Vertical)
        .spacing(4)
        .margin_top(8)
        .margin_bottom(8)
        .margin_start(8)
        .margin_end(8)
        .build();
    certification_menu_box.add_css_class("profile-login-history-popover");

    use crate::ui::windows::main_window::certification::build_certification_menu_item;
    let (report_24h_menu_button, report_24h_label) =
        build_certification_menu_item("hv-save-symbolic", tr("certification-report-24h").as_str());
    let (report_7d_menu_button, report_7d_label) =
        build_certification_menu_item("hv-save-symbolic", tr("certification-report-7d").as_str());
    let (report_30d_menu_button, report_30d_label) =
        build_certification_menu_item("hv-save-symbolic", tr("certification-report-30d").as_str());
    let (diagnostics_menu_button, diagnostics_label) = build_certification_menu_item(
        "emblem-system-symbolic",
        tr("certification-diagnostics").as_str(),
    );

    certification_menu_box.append(&report_24h_menu_button);
    certification_menu_box.append(&report_7d_menu_button);
    certification_menu_box.append(&report_30d_menu_button);
    certification_menu_box.append(&diagnostics_menu_button);
    certification_popover.set_child(Some(&certification_menu_box));

    // Check if certification is enabled
    let certification_enabled = license_service
        .get_cached()
        .map(|license| {
            matches!(
                license.tier,
                heelonvault_core::models::LicenseTier::Professional
            )
        })
        .unwrap_or(false);

    certification_menu_button.set_sensitive(certification_enabled);
    let refresh_i18n: Rc<dyn Fn()> = Rc::new({
        let menu_button = certification_menu_button.clone();
        move || {
            report_24h_label.set_text(tr("certification-report-24h").as_str());
            report_7d_label.set_text(tr("certification-report-7d").as_str());
            report_30d_label.set_text(tr("certification-report-30d").as_str());
            diagnostics_label.set_text(tr("certification-diagnostics").as_str());
            menu_button.set_label(tr("certification-menu-label").as_str());
            menu_button.set_tooltip_text(Some(
                tr(if certification_enabled {
                    "certification-menu-label"
                } else {
                    "certification-menu-license-required"
                })
                .as_str(),
            ));
        }
    });
    refresh_i18n();
    certification_menu_button.set_popover(Some(&certification_popover));

    // Setup launch_signed_report closure
    let window_for_report = window.clone();
    let toast_overlay_for_report = toast_overlay.clone();
    let report_service_for_click = Arc::clone(&audit_report_service);
    let customer_name_for_click = report_customer_name.clone();
    let license_service_for_diag = Arc::clone(&license_service);
    let window_for_diag = window.clone();

    let launch_signed_report: Rc<dyn Fn(i64)> = Rc::new({
        let report_service = Arc::clone(&report_service_for_click);
        let customer_name = customer_name_for_click.clone();
        let report_window = window_for_report.clone();
        let report_toast_overlay = toast_overlay_for_report.clone();
        move |days| {
            report_toast_overlay.add_toast(adw::Toast::new(
                tr("certification-report-generating").as_str(),
            ));

            let (sender, receiver) = tokio::sync::oneshot::channel();
            let report_service_for_task = Arc::clone(&report_service);
            let customer_for_task = customer_name.clone();
            std::thread::spawn(move || {
                let result =
                    report_service_for_task.generate_audit_report(customer_for_task.as_str(), days);
                let _ = sender.send(result);
            });

            let window_for_result = report_window.clone();
            let toast_overlay_for_result = report_toast_overlay.clone();
            glib::MainContext::default().spawn_local(async move {
                match receiver.await {
                    Ok(Ok(report)) => {
                        toast_overlay_for_result.add_toast(adw::Toast::new(
                            tr_args(
                                "certification-report-generated-toast",
                                &[("hash", I18nArg::Str(report.hash_prefix()))],
                            )
                            .as_str(),
                        ));
                        super::super::MainWindow::show_feedback_dialog(
                            &window_for_result,
                            tr("certification-report-generated-title").as_str(),
                            tr_args(
                                "certification-report-generated-body",
                                &[("path", I18nArg::Str(report.path.as_str()))],
                            )
                            .as_str(),
                        );
                    }
                    Ok(Err(ReportError::LicenseRequired)) => {
                        toast_overlay_for_result.add_toast(adw::Toast::new(
                            tr("certification-report-license-required").as_str(),
                        ));
                    }
                    Ok(Err(ReportError::SigningKeyMissing)) => {
                        toast_overlay_for_result.add_toast(adw::Toast::new(
                            tr("certification-report-key-missing").as_str(),
                        ));
                    }
                    Ok(Err(error)) => super::super::MainWindow::show_feedback_dialog(
                        &window_for_result,
                        tr("certification-report-error-title").as_str(),
                        tr_args(
                            "certification-report-error-body",
                            &[("error", I18nArg::Str(error.to_string().as_str()))],
                        )
                        .as_str(),
                    ),
                    Err(_) => super::super::MainWindow::show_feedback_dialog(
                        &window_for_result,
                        tr("certification-report-error-title").as_str(),
                        tr("certification-report-interrupted").as_str(),
                    ),
                }
            });
        }
    });

    // Setup button handlers
    let certification_popover_for_24h = certification_popover.clone();
    let launch_signed_report_for_24h = Rc::clone(&launch_signed_report);
    report_24h_menu_button.connect_clicked({
        let launch_signed_report = Rc::clone(&launch_signed_report_for_24h);
        let certification_popover = certification_popover_for_24h.clone();
        move |_| {
            certification_popover.popdown();
            launch_signed_report(1)
        }
    });

    let certification_popover_for_7d = certification_popover.clone();
    let launch_signed_report_for_7d = Rc::clone(&launch_signed_report);
    report_7d_menu_button.connect_clicked({
        let launch_signed_report = Rc::clone(&launch_signed_report_for_7d);
        let certification_popover = certification_popover_for_7d.clone();
        move |_| {
            certification_popover.popdown();
            launch_signed_report(7)
        }
    });

    let certification_popover_for_30d = certification_popover.clone();
    let launch_signed_report_for_30d = Rc::clone(&launch_signed_report);
    report_30d_menu_button.connect_clicked({
        let launch_signed_report = Rc::clone(&launch_signed_report_for_30d);
        let certification_popover = certification_popover_for_30d.clone();
        move |_| {
            certification_popover.popdown();
            launch_signed_report(30)
        }
    });

    let certification_popover_for_diag = certification_popover.clone();
    let license_service_for_handler = Arc::clone(&license_service_for_diag);
    let window_for_handler = window_for_diag.clone();
    diagnostics_menu_button.connect_clicked({
        let certification_popover = certification_popover_for_diag.clone();
        let report_window = window_for_handler.clone();
        let license_service = Arc::clone(&license_service_for_handler);
        move |_| {
            certification_popover.popdown();
            crate::ui::windows::main_window::certification::show_certification_diagnostics_dialog(
                &report_window,
                Arc::clone(&license_service),
                Rc::new(
                    move |window: &adw::ApplicationWindow, title: &str, message: &str| {
                        super::super::MainWindow::show_feedback_dialog(window, title, message);
                    },
                ),
            );
        }
    });

    refresh_i18n
}
