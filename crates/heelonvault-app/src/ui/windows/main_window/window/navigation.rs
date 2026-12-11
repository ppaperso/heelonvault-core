//! Secondary navigation: the profile page reached from the sidebar.
//!
//! The profile is a page of the main stack rather than a modal dialog, so the
//! sidebar stays visible and the user keeps their bearings while using it.

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use gtk4::glib;
use gtk4::prelude::*;
use libadwaita as adw;
use tokio::runtime::Handle;
use uuid::Uuid;

use heelonvault_core::repositories::user_repository::SqlxUserRepository;
use heelonvault_core::services::auth_policy_service::AuthPolicyService;
use heelonvault_core::services::backup_application_service::BackupApplicationService;
use heelonvault_core::services::backup_service::BackupService;
use heelonvault_core::services::crypto_service::CryptoServiceImpl;
use heelonvault_core::services::import_service::ImportService;
use heelonvault_core::services::pin_cache_service::PinCache;
use heelonvault_core::services::secret_service::SecretService;
use heelonvault_core::services::totp_service::TotpService;
use heelonvault_core::services::user_service::UserService;
use heelonvault_core::services::vault_service::VaultService;

use crate::ui::windows::main_window::profile_view;

#[allow(clippy::too_many_arguments)]
pub struct ProfilePageDeps<TUser, TTotp, TPolicy, TBackup, TBackupApp, TImport, TSecret, TVault> {
    pub window: adw::ApplicationWindow,
    pub runtime_handle: Handle,
    pub user_service: Arc<TUser>,
    pub user_repo: Arc<SqlxUserRepository>,
    pub crypto_service: Arc<CryptoServiceImpl>,
    pub totp_service: Arc<TTotp>,
    pub auth_policy_service: Arc<TPolicy>,
    pub backup_service: Arc<TBackup>,
    pub backup_app_service: Arc<TBackupApp>,
    pub import_service: Arc<TImport>,
    pub secret_service: Arc<TSecret>,
    pub vault_service: Arc<TVault>,
    pub database_path: PathBuf,
    pub user_id: Uuid,
    pub entitlements: crate::ui::entitlements::Entitlements,
    pub profile_badge: gtk4::MenuButton,
    pub critical_ops_in_flight: Rc<Cell<u32>>,
    pub auto_lock_timeout_secs: Rc<Cell<u64>>,
    pub auto_lock_source: Rc<RefCell<Option<glib::SourceId>>>,
    pub auto_lock_armed: Rc<Cell<bool>>,
    pub on_auto_lock: Rc<RefCell<Option<Rc<dyn Fn()>>>>,
    pub session_master_key: Rc<RefCell<Vec<u8>>>,
    pub pin_cache: Rc<RefCell<Option<PinCache>>>,
    pub show_passwords_in_edit: Rc<Cell<bool>>,
    pub refresh_entries: Rc<dyn Fn()>,
    pub on_language_changed: Rc<dyn Fn()>,
    pub on_pin_state_changed: Rc<dyn Fn(bool)>,
}

/// Build the profile page, register it in the stack and wire the sidebar entry to it.
///
/// Returns the page widgets, including its PIN state refresher.
#[allow(clippy::too_many_arguments)]
pub fn setup_profile_page<TUser, TTotp, TPolicy, TBackup, TBackupApp, TImport, TSecret, TVault>(
    deps: ProfilePageDeps<TUser, TTotp, TPolicy, TBackup, TBackupApp, TImport, TSecret, TVault>,
    main_stack: &gtk4::Stack,
    profile_security_button: &gtk4::Button,
    navigation: super::super::editor_navigation::EditorNavigation,
) -> super::super::ProfileViewWidgets
where
    TUser: UserService + Send + Sync + 'static,
    TTotp: TotpService + Send + Sync + 'static,
    TPolicy: AuthPolicyService + Send + Sync + 'static,
    TBackup: BackupService + Send + Sync + 'static,
    TBackupApp: BackupApplicationService + Send + Sync + 'static,
    TImport: ImportService + Send + Sync + 'static,
    TSecret: SecretService + Send + Sync + 'static,
    TVault: VaultService + Send + Sync + 'static,
{
    let profile_view = profile_view::build_profile_view(
        deps.window,
        deps.runtime_handle,
        deps.user_service,
        deps.user_repo,
        deps.crypto_service,
        deps.totp_service,
        deps.auth_policy_service,
        deps.backup_service,
        deps.backup_app_service,
        deps.import_service,
        deps.secret_service,
        deps.vault_service,
        deps.database_path,
        deps.user_id,
        deps.entitlements,
        deps.profile_badge,
        deps.critical_ops_in_flight,
        deps.auto_lock_timeout_secs,
        deps.auto_lock_source,
        deps.auto_lock_armed,
        deps.on_auto_lock,
        deps.session_master_key,
        deps.pin_cache,
        deps.show_passwords_in_edit,
        deps.refresh_entries,
        deps.on_language_changed,
        deps.on_pin_state_changed,
    );

    main_stack.add_titled(
        &profile_view.container,
        Some("profile_view"),
        heelonvault_core::tr!("main-profile-security").as_str(),
    );

    let stack_for_back = main_stack.clone();
    profile_view.back_button.connect_clicked(move |_| {
        stack_for_back.set_visible_child_name("entries_view");
    });

    let stack_for_open = main_stack.clone();
    profile_security_button.connect_clicked(move |_| {
        let stack = stack_for_open.clone();
        navigation.request(move || stack.set_visible_child_name("profile_view"));
    });

    profile_view
}
