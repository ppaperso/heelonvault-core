use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use libadwaita as adw;
use uuid::Uuid;

use super::{AuditFilter, SecretCategoryFilter, SecretKind, SecretSortMode};
use crate::ui::view_preferences::SecretViewMode;

#[derive(Clone)]
pub(super) struct SecretQuickActions {
    pub(super) copy_password: gtk4::Button,
    pub(super) copy_login: Option<gtk4::Button>,
    pub(super) open_url: Option<gtk4::Button>,
}

#[derive(Clone)]
pub(super) struct SecretFilterMeta {
    pub(super) searchable_text: String,
    pub(super) title_text: String,
    pub(super) login_text: String,
    pub(super) email_text: String,
    pub(super) url_text: String,
    pub(super) notes_text: String,
    pub(super) category_text: String,
    pub(super) tags_text: String,
    pub(super) type_text: String,
    pub(super) vault_name_text: String,
    pub(super) kind: SecretKind,
    /// Password item stored as a passphrase.
    pub(super) is_passphrase: bool,
    pub(super) original_rank: usize,
    pub(super) is_weak: bool,
    pub(super) is_duplicate: bool,
    pub(super) is_health: bool,
    pub(super) is_incomplete: bool,
    pub(super) is_never_used: bool,
}

#[derive(Clone)]
pub(super) struct FilterRuntime {
    pub(super) load_ready: Rc<Cell<bool>>,
    /// Active filter chips above the list (hidden when no filter applies).
    pub(super) filter_chips: gtk4::Box,
    pub(super) meta_by_widget: Rc<RefCell<HashMap<String, SecretFilterMeta>>>,
    pub(super) actions_by_widget: Rc<RefCell<HashMap<String, SecretQuickActions>>>,
    pub(super) search_text: Rc<RefCell<String>>,
    pub(super) selected_category: Rc<Cell<SecretCategoryFilter>>,
    pub(super) selected_audit: Rc<Cell<AuditFilter>>,
    pub(super) selected_sort: Rc<Cell<SecretSortMode>>,
    /// Card grid or compact list; read when the secret widgets are (re)built.
    pub(super) view_mode: Rc<Cell<SecretViewMode>>,
    pub(super) audit_all_count_label: gtk4::Label,
    pub(super) audit_weak_count_label: gtk4::Label,
    pub(super) audit_duplicate_count_label: gtk4::Label,
    pub(super) total_count_label: gtk4::Label,
    pub(super) non_compliant_count_label: gtk4::Label,
    pub(super) incomplete_count_label: gtk4::Label,
    pub(super) never_used_count_label: gtk4::Label,
    pub(super) filtered_status_page: adw::StatusPage,
}

/// Display data of one secret. Deliberately holds **no secret value**: only metadata and
/// verdicts derived at load time. Copying the password decrypts it again on demand.
pub(super) struct SecretRowView {
    pub(super) secret_id: Uuid,
    pub(super) vault_id: Uuid,
    pub(super) icon_name: String,
    pub(super) type_label: String,
    pub(super) title: String,
    pub(super) created_at: String,
    pub(super) login: String,
    pub(super) email: String,
    pub(super) url: String,
    pub(super) notes: String,
    pub(super) category: String,
    pub(super) tags: String,
    /// The secret has a non-empty value (enables the copy action).
    pub(super) has_secret: bool,
    pub(super) kind: SecretKind,
    /// Password item stored as a passphrase (metadata `password_kind`).
    pub(super) is_passphrase: bool,
    /// Password item with a sealed site TOTP: its non-secret period and digits, never the
    /// key nor a code.
    pub(super) totp: Option<heelonvault_core::services::totp_entry::TotpDisplay>,
    pub(super) color_class: String,
    pub(super) is_weak: bool,
    /// Same value as another secret of the same load (computed in the loader thread).
    pub(super) is_duplicate: bool,
    pub(super) is_health_access: bool,
    pub(super) usage_count: u32,
    pub(super) vault_name: String,
    /// (is_shared, can_write, can_admin) — used to set button sensitivity
    pub(super) vault_access: (bool, bool, bool),
}
