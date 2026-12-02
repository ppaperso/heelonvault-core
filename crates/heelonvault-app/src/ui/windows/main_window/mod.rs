#![allow(
    clippy::type_complexity,
    clippy::too_many_arguments,
    clippy::redundant_allocation
)]

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{Align, Orientation};
use libadwaita as adw;
use libadwaita::prelude::*;
use secrecy::SecretBox;
use sqlx::{Row, SqlitePool};
use tokio::runtime::Handle;
use tracing::{info, warn};
use uuid::Uuid;
use zeroize::{Zeroize, Zeroizing};

use crate::ui::messages;
use crate::ui::window_sizing;

use heelonvault_core::services::admin_service::AdminService;
use heelonvault_core::services::auth_policy_service::AuthPolicyService;
use heelonvault_core::services::backup_application_service::BackupApplicationService;
use heelonvault_core::services::backup_service::BackupService;
use heelonvault_core::services::import_service::ImportService;
use heelonvault_core::services::login_history_service::list_recent_logins;
use heelonvault_core::services::pin_cache_service::PinCache;
use heelonvault_core::services::secret_service::SecretService;
use heelonvault_core::services::team_service::TeamService;
use heelonvault_core::services::totp_service::TotpService;
use heelonvault_core::services::user_service::UserService;
use heelonvault_core::services::vault_service::VaultService;
#[cfg(feature = "premium")]
use heelonvault_premium::services::license_service::LicenseService;

mod auto_backup;
mod auto_lock;
mod backups_page;
mod center;
#[cfg(feature = "premium")]
mod certification;
mod create_secret;
mod header;
mod impl_new;
mod impl_post;
mod impl_preamble;
mod profile_view;
mod search_filter;
mod secret_flow;
mod security_center;
mod shell;
mod sidebar;
mod trash_page;
mod types;
mod window;

use self::types::{FilterRuntime, SecretFilterMeta, SecretRowView};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SecretCategoryFilter {
    All,
    Password,
    Passphrase,
    ApiToken,
    SshKey,
    SecureDocument,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AuditFilter {
    All,
    Weak,
    Duplicate,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SecretSortMode {
    /// Most copied first (default). The load already orders rows by copy count, so this
    /// keeps that order (`original_rank`) stable while the user copies.
    Usage,
    Title,
    Risk,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SecretKind {
    Password,
    ApiToken,
    SshKey,
    SecureDocument,
}

pub struct MainWindow {
    window: adw::ApplicationWindow,
    secret_flow: gtk4::FlowBox,
    refresh_entries: Rc<dyn Fn()>,
    auto_lock_timeout_secs: Rc<Cell<u64>>,
    auto_lock_source: Rc<RefCell<Option<glib::SourceId>>>,
    auto_lock_armed: Rc<Cell<bool>>,
    session_master_key: Rc<RefCell<Vec<u8>>>,
    pin_cache: Rc<RefCell<Option<PinCache>>>,
    on_auto_lock: Rc<RefCell<Option<Rc<dyn Fn()>>>>,
    on_pin_lock: Rc<RefCell<Option<Rc<dyn Fn()>>>>,
    on_logout: Rc<RefCell<Option<Rc<dyn Fn()>>>>,
    on_pin_state_cb: Rc<RefCell<Option<Rc<dyn Fn(bool)>>>>,
    session_user_id: uuid::Uuid,
    clear_security: Rc<dyn Fn()>,
}

#[derive(Clone)]
struct CenterPanelWidgets {
    frame: gtk4::Frame,
    entries_page: gtk4::Box,
    load_status: gtk4::Label,
    filter_chips: gtk4::Box,
    retry_load: gtk4::Button,
    main_stack: gtk4::Stack,
    stack: gtk4::Stack,
    list_page: gtk4::Box,
    empty_state: gtk4::Box,
    secret_flow: gtk4::FlowBox,
    filtered_status_page: adw::StatusPage,
    status_total_chip: gtk4::Box,
    status_total_badge: gtk4::Label,
    status_non_compliant_chip: gtk4::Box,
    status_non_compliant_badge: gtk4::Label,
    status_incomplete_chip: gtk4::Box,
    status_incomplete_badge: gtk4::Label,
    status_never_used_chip: gtk4::Box,
    status_never_used_badge: gtk4::Label,
    sort_usage_button: gtk4::Button,
    sort_title_button: gtk4::Button,
    sort_risk_button: gtk4::Button,
    view_grid_button: gtk4::Button,
    view_list_button: gtk4::Button,
    empty_title: gtk4::Label,
    empty_copy: gtk4::Label,
    create_secret: create_secret::CreateSecret,
    /// Receives the shell's search bar, at the top of the secrets panel.
    search_slot: gtk4::Box,
    search_everywhere_button: gtk4::Button,
}

struct ProfileViewWidgets {
    container: gtk4::ScrolledWindow,
    back_button: gtk4::Button,
    refresh_pin_state: Rc<dyn Fn(bool)>,
}

/// Sidebar entry of the security center: label, pending-findings counter and the "New" pill
/// shown until the page has been opened once.
#[derive(Clone)]
struct SecurityNavigation {
    button: gtk4::Button,
    label: gtk4::Label,
    count: gtk4::Label,
    new_pill: gtk4::Label,
}

mod editor_navigation;
mod list_chips;
mod list_load;

#[derive(Clone)]
struct SidebarWidgets {
    frame: gtk4::Frame,
    security_nav: SecurityNavigation,
    my_vaults_title: gtk4::Label,
    create_vault_button: gtk4::Button,
    my_vaults_list: gtk4::ListBox,
    shared_vaults_title: gtk4::Label,
    shared_vaults_list: gtk4::ListBox,
    category_list: gtk4::ListBox,
    audit_list: gtk4::ListBox,
    audit_title: gtk4::Label,
    categories_title: gtk4::Label,
    account_title: gtk4::Label,
    audit_all_label: gtk4::Label,
    audit_weak_label: gtk4::Label,
    audit_duplicate_label: gtk4::Label,
    category_all_label: gtk4::Label,
    category_passwords_label: gtk4::Label,
    category_passphrases_label: gtk4::Label,
    category_api_tokens_label: gtk4::Label,
    category_ssh_keys_label: gtk4::Label,
    category_documents_label: gtk4::Label,
    audit_all_badge: gtk4::Label,
    audit_weak_badge: gtk4::Label,
    audit_duplicate_badge: gtk4::Label,
    certification_menu_button: gtk4::MenuButton,
    profile_security_label: gtk4::Label,
    profile_security_button: gtk4::Button,
    backups_label: gtk4::Label,
    backups_button: gtk4::Button,
    backups_pill: gtk4::Label,
    trash_label: gtk4::Label,
    trash_button: gtk4::Button,
    trash_count: gtk4::Label,
    teams_label: gtk4::Label,
    teams_button: gtk4::Button,
    administration_label: gtk4::Label,
    administration_button: gtk4::Button,
}

#[cfg(test)]
mod documentation_tests {
    #[test]
    #[ignore = "documentation generation only; requires isolated config and a graphical display"]
    fn documentation_screenshots() -> Result<(), Box<dyn std::error::Error>> {
        let language = crate::ui::doc_screenshots::language().ok_or("missing capture language")?;
        if !["fr", "en"].contains(&language.as_str()) {
            return Err("unsupported capture language".into());
        }
        let config = std::env::var_os("XDG_CONFIG_HOME").ok_or("missing isolated config")?;
        let marker = std::path::PathBuf::from(config).join("heelonvault-documentation-fixture");
        if !marker.is_file() {
            return Err(
                "documentation capture requires the generation script's isolated config".into(),
            );
        }
        libadwaita::init()?;
        libadwaita::StyleManager::default().set_color_scheme(libadwaita::ColorScheme::ForceLight);
        gtk4::Settings::default()
            .ok_or("missing GTK settings")?
            .set_gtk_font_name(Some("DejaVu Sans 10"));
        gtk4::gio::resources_register_include!("heelonvault.gresource")?;
        assert!(heelonvault_core::i18n::set_language(&language));
        super::security_center::tests::native_security_center_scenario()?;
        super::backups_page::native_backups_scenario()?;
        crate::ui::updates::tests::native_update_scenario()?;
        assert!(heelonvault_core::i18n::set_language(&language));
        super::profile_view::smoke_tests::native_profile_scenario()?;
        Ok(())
    }
}

/// GTK can only be initialised once per process, from one thread, and libtest runs every test
/// on its own thread: the native scenarios therefore share this single entry point.
#[cfg(test)]
mod native_gtk_tests {
    #[test]
    #[ignore = "requires a graphical display; run explicitly for native GTK validation"]
    fn native_gtk_smoke() -> Result<(), Box<dyn std::error::Error>> {
        // Locale-switching scenarios must restore an application language, not the runner's C locale.
        assert!(heelonvault_core::i18n::set_language("en"));
        libadwaita::init()?;
        gtk4::gio::resources_register_include!("heelonvault.gresource")?;
        crate::ui::dialogs::add_edit_dialog::native_password_hint_scenario();
        crate::ui::dialogs::add_edit_dialog::native_password_panel_scenario()?;
        crate::ui::widgets::password_generator::native_generator_scenario()?;
        crate::ui::widgets::back_button::native_back_button_scenario()?;
        crate::ui::dialogs::add_edit_dialog::native_operation_scenario()?;
        crate::ui::dialogs::add_edit_dialog::native_lifecycle_scenario();
        crate::ui::widgets::url_security::native_url_check_scenario()?;
        crate::ui::widgets::classification::native_classification_scenario()?;
        crate::ui::widgets::secret_card::native_card_classification_scenario()?;
        super::editor_navigation::EditorNavigation::native_navigation_scenario()?;
        super::window::keyboard_tests::native_keyboard_scenario()?;
        super::security_center::tests::native_security_center_scenario()?;
        super::backups_page::native_backups_scenario()?;
        super::trash_page::tests::native_trash_scenario()?;
        crate::ui::toast::tests::native_toast_scenario()?;
        let (profile, _, _, _) = super::window::views::build_profile_button("Patrick");
        crate::ui::theme_tests::native_theme_scenario(profile)?;
        crate::ui::dialogs::login_dialog::native_tests::native_login_scenario()?;
        crate::ui::updates::tests::native_update_scenario()?;
        super::profile_view::smoke_tests::native_profile_scenario()?;
        Ok(())
    }
}
