use std::rc::Rc;

use gtk4::prelude::*;
use gtk4::{Align, Orientation};
use uuid::Uuid;

use super::{SecurityNavigation, SidebarWidgets};

pub(super) fn build_sidebar_panel() -> SidebarWidgets {
    let sidebar_frame = gtk4::Frame::new(None);
    sidebar_frame.add_css_class("main-sidebar");

    let sidebar_box = gtk4::Box::builder()
        .orientation(Orientation::Vertical)
        .spacing(10)
        .margin_top(14)
        .margin_bottom(14)
        .margin_start(14)
        .margin_end(14)
        .build();

    let my_vaults_title =
        gtk4::Label::new(Some(heelonvault_core::tr!("main-my-vaults-title").as_str()));
    my_vaults_title.add_css_class("main-section-title");
    my_vaults_title.set_halign(Align::Start);

    let create_vault_button = gtk4::Button::builder().icon_name("hv-add-symbolic").build();
    create_vault_button.add_css_class("flat");
    create_vault_button.add_css_class("accent");
    create_vault_button.set_tooltip_text(Some(
        heelonvault_core::tr!("main-create-vault-button").as_str(),
    ));

    let my_vaults_header = gtk4::Box::builder()
        .orientation(Orientation::Horizontal)
        .spacing(6)
        .build();
    my_vaults_header.append(&my_vaults_title);
    my_vaults_header.append(&create_vault_button);
    sidebar_box.append(&my_vaults_header);

    let my_vaults_list = gtk4::ListBox::new();
    my_vaults_list.add_css_class("navigation-sidebar");
    my_vaults_list.add_css_class("main-category-list");
    my_vaults_list.set_selection_mode(gtk4::SelectionMode::Single);
    sidebar_box.append(&my_vaults_list);

    let shared_vaults_title = gtk4::Label::new(Some(
        heelonvault_core::tr!("main-shared-with-me-title").as_str(),
    ));
    shared_vaults_title.add_css_class("main-section-title");
    shared_vaults_title.set_halign(Align::Start);
    shared_vaults_title.set_visible(false);

    let shared_vaults_list = gtk4::ListBox::new();
    shared_vaults_list.add_css_class("navigation-sidebar");
    shared_vaults_list.add_css_class("main-category-list");
    shared_vaults_list.set_selection_mode(gtk4::SelectionMode::Single);
    shared_vaults_list.set_visible(false);
    sidebar_box.append(&shared_vaults_title);
    sidebar_box.append(&shared_vaults_list);

    let vaults_separator = gtk4::Separator::new(Orientation::Horizontal);
    sidebar_box.append(&vaults_separator);

    let audit_title = gtk4::Label::new(Some(heelonvault_core::tr!("main-audit-title").as_str()));
    audit_title.add_css_class("main-section-title");
    audit_title.set_halign(Align::Start);
    sidebar_box.append(&audit_title);
    let security_nav = build_security_navigation();
    sidebar_box.append(&security_nav.button);

    let audit_list = gtk4::ListBox::new();
    audit_list.add_css_class("navigation-sidebar");
    audit_list.add_css_class("main-audit-list");
    audit_list.set_selection_mode(gtk4::SelectionMode::Single);

    let (audit_all_row, audit_all_label, audit_all_badge) = build_audit_sidebar_row(
        heelonvault_core::tr!("main-audit-all").as_str(),
        "hv-grid-symbolic",
    );
    let (audit_weak_row, audit_weak_label, audit_weak_badge) = build_audit_sidebar_row(
        heelonvault_core::tr!("main-audit-weak").as_str(),
        "hv-warning-symbolic",
    );
    let (audit_duplicate_row, audit_duplicate_label, audit_duplicate_badge) =
        build_audit_sidebar_row(
            heelonvault_core::tr!("main-audit-duplicates").as_str(),
            "hv-reuse-symbolic",
        );
    // Weak passwords and duplicates are counted only when there is something to fix.
    hide_when_zero(&audit_weak_badge, &audit_weak_badge);
    hide_when_zero(&audit_duplicate_badge, &audit_duplicate_badge);
    audit_list.append(&audit_all_row);
    audit_list.append(&audit_weak_row);
    audit_list.append(&audit_duplicate_row);
    audit_list.select_row(Some(&audit_all_row));
    sidebar_box.append(&audit_list);

    let certification_menu_button = gtk4::MenuButton::new();
    certification_menu_button.add_css_class("flat");
    certification_menu_button.add_css_class("sidebar-profile-entry");
    certification_menu_button.set_halign(Align::Fill);
    certification_menu_button.set_hexpand(true);
    certification_menu_button.set_icon_name("hv-shield-ok-symbolic");
    certification_menu_button.set_label(heelonvault_core::tr!("certification-menu-label").as_str());
    certification_menu_button.set_tooltip_text(Some(
        heelonvault_core::tr!("certification-menu-label").as_str(),
    ));
    sidebar_box.append(&certification_menu_button);

    let sidebar_title = gtk4::Label::new(Some(
        heelonvault_core::tr!("main-categories-title").as_str(),
    ));
    sidebar_title.add_css_class("main-section-title");
    sidebar_title.set_halign(Align::Start);
    sidebar_box.append(&sidebar_title);

    let category_list = gtk4::ListBox::new();
    category_list.add_css_class("navigation-sidebar");
    category_list.add_css_class("main-category-list");
    category_list.set_selection_mode(gtk4::SelectionMode::Single);

    let rows = [
        (
            heelonvault_core::tr!("main-category-all"),
            "hv-grid-symbolic",
        ),
        (
            heelonvault_core::tr!("main-category-passwords"),
            "hv-key-symbolic",
        ),
        (
            heelonvault_core::tr!("main-category-passphrases"),
            "hv-passphrase-symbolic",
        ),
        (
            heelonvault_core::tr!("main-category-api-tokens"),
            "hv-code-symbolic",
        ),
        (
            heelonvault_core::tr!("main-category-ssh-keys"),
            "hv-terminal-symbolic",
        ),
        (
            heelonvault_core::tr!("main-category-documents"),
            "hv-document-symbolic",
        ),
    ];

    let mut category_labels: Vec<gtk4::Label> = Vec::new();
    for (index, (title, icon_name)) in rows.into_iter().enumerate() {
        let (row, label) = build_sidebar_row(title.as_str(), icon_name);
        category_labels.push(label);
        category_list.append(&row);
        if index == 0 {
            category_list.select_row(Some(&row));
        }
    }

    sidebar_box.append(&category_list);

    // Trash page, right under the categories it collects from; the counter only shows when
    // something waits there.
    let trash_button = gtk4::Button::new();
    trash_button.add_css_class("flat");
    trash_button.add_css_class("sidebar-profile-entry");
    trash_button.set_halign(Align::Fill);
    let trash_inner = gtk4::Box::builder()
        .orientation(Orientation::Horizontal)
        .spacing(10)
        .margin_top(8)
        .margin_bottom(8)
        .margin_start(10)
        .margin_end(10)
        .build();
    let trash_icon = gtk4::Image::from_icon_name("hv-trash-symbolic");
    trash_icon.set_pixel_size(18);
    trash_icon.add_css_class("main-sidebar-icon");
    let trash_label = gtk4::Label::new(Some(heelonvault_core::tr!("main-trash-nav").as_str()));
    trash_label.add_css_class("main-sidebar-label");
    trash_label.set_halign(Align::Start);
    trash_label.set_hexpand(true);
    let trash_count = gtk4::Label::new(Some("0"));
    trash_count.add_css_class("audit-count-badge");
    hide_when_zero(&trash_count, &trash_count);
    trash_inner.append(&trash_icon);
    trash_inner.append(&trash_label);
    trash_inner.append(&trash_count);
    trash_button.set_child(Some(&trash_inner));
    sidebar_box.append(&trash_button);

    let account_title =
        gtk4::Label::new(Some(heelonvault_core::tr!("main-account-title").as_str()));
    account_title.add_css_class("main-section-title");
    account_title.set_halign(Align::Start);
    sidebar_box.append(&account_title);

    let profile_security_button = gtk4::Button::new();
    profile_security_button.add_css_class("flat");
    profile_security_button.add_css_class("sidebar-profile-entry");
    profile_security_button.set_halign(Align::Fill);
    let profile_security_inner = gtk4::Box::builder()
        .orientation(Orientation::Horizontal)
        .spacing(10)
        .margin_top(8)
        .margin_bottom(8)
        .margin_start(10)
        .margin_end(10)
        .build();
    let profile_security_icon = gtk4::Image::from_icon_name("preferences-system-symbolic");
    profile_security_icon.set_pixel_size(18);
    profile_security_icon.add_css_class("main-sidebar-icon");
    let profile_security_label = gtk4::Label::new(Some(
        heelonvault_core::tr!("main-profile-security").as_str(),
    ));
    profile_security_label.add_css_class("main-sidebar-label");
    profile_security_label.set_halign(Align::Start);
    profile_security_label.set_hexpand(true);
    profile_security_inner.append(&profile_security_icon);
    profile_security_inner.append(&profile_security_label);
    profile_security_button.set_child(Some(&profile_security_inner));
    sidebar_box.append(&profile_security_button);

    // Backups page (administrators); the pill flags a failed or overdue backup.
    let backups_button = gtk4::Button::new();
    backups_button.add_css_class("flat");
    backups_button.add_css_class("sidebar-profile-entry");
    backups_button.set_halign(Align::Fill);
    let backups_inner = gtk4::Box::builder()
        .orientation(Orientation::Horizontal)
        .spacing(10)
        .margin_top(8)
        .margin_bottom(8)
        .margin_start(10)
        .margin_end(10)
        .build();
    let backups_icon = gtk4::Image::from_icon_name("hv-save-symbolic");
    backups_icon.set_pixel_size(18);
    backups_icon.add_css_class("main-sidebar-icon");
    let backups_label = gtk4::Label::new(Some(heelonvault_core::tr!("main-backups-nav").as_str()));
    backups_label.add_css_class("main-sidebar-label");
    backups_label.set_halign(Align::Start);
    backups_label.set_hexpand(true);
    let backups_pill = gtk4::Label::new(None);
    backups_pill.add_css_class("backups-attention-pill");
    backups_pill.set_visible(false);
    backups_inner.append(&backups_icon);
    backups_inner.append(&backups_label);
    backups_inner.append(&backups_pill);
    backups_button.set_child(Some(&backups_inner));
    backups_button.set_visible(false);
    sidebar_box.append(&backups_button);

    let teams_button = gtk4::Button::new();
    teams_button.add_css_class("flat");
    teams_button.add_css_class("sidebar-profile-entry");
    teams_button.set_halign(Align::Fill);
    let teams_inner = gtk4::Box::builder()
        .orientation(Orientation::Horizontal)
        .spacing(10)
        .margin_top(8)
        .margin_bottom(8)
        .margin_start(10)
        .margin_end(10)
        .build();
    let teams_icon = gtk4::Image::from_icon_name("hv-team-symbolic");
    teams_icon.set_pixel_size(18);
    teams_icon.add_css_class("main-sidebar-icon");
    let teams_label = gtk4::Label::new(Some(heelonvault_core::tr!("main-teams-nav").as_str()));
    teams_label.add_css_class("main-sidebar-label");
    teams_label.set_halign(Align::Start);
    teams_label.set_hexpand(true);
    teams_inner.append(&teams_icon);
    teams_inner.append(&teams_label);
    teams_button.set_child(Some(&teams_inner));
    sidebar_box.append(&teams_button);

    let administration_button = gtk4::Button::new();
    administration_button.add_css_class("flat");
    administration_button.add_css_class("sidebar-profile-entry");
    administration_button.set_halign(Align::Fill);
    let administration_inner = gtk4::Box::builder()
        .orientation(Orientation::Horizontal)
        .spacing(10)
        .margin_top(8)
        .margin_bottom(8)
        .margin_start(10)
        .margin_end(10)
        .build();
    let administration_icon = gtk4::Image::from_icon_name("hv-user-symbolic");
    administration_icon.set_pixel_size(18);
    administration_icon.add_css_class("main-sidebar-icon");
    let administration_label =
        gtk4::Label::new(Some(heelonvault_core::tr!("main-user-nav").as_str()));
    administration_label.add_css_class("main-sidebar-label");
    administration_label.set_halign(Align::Start);
    administration_label.set_hexpand(true);
    administration_inner.append(&administration_icon);
    administration_inner.append(&administration_label);
    administration_button.set_child(Some(&administration_inner));
    sidebar_box.append(&administration_button);
    administration_button.set_visible(false);

    sidebar_frame.set_child(Some(&sidebar_box));
    SidebarWidgets {
        frame: sidebar_frame,
        security_nav,
        my_vaults_title,
        create_vault_button,
        my_vaults_list,
        shared_vaults_title,
        shared_vaults_list,
        category_list,
        audit_list,
        audit_title,
        categories_title: sidebar_title,
        account_title,
        audit_all_label,
        audit_weak_label,
        audit_duplicate_label,
        category_all_label: category_labels[0].clone(),
        category_passwords_label: category_labels[1].clone(),
        category_passphrases_label: category_labels[2].clone(),
        category_api_tokens_label: category_labels[3].clone(),
        category_ssh_keys_label: category_labels[4].clone(),
        category_documents_label: category_labels[5].clone(),
        audit_all_badge,
        audit_weak_badge,
        audit_duplicate_badge,
        certification_menu_button,
        profile_security_label,
        profile_security_button,
        backups_label,
        backups_button,
        backups_pill,
        trash_label,
        trash_button,
        trash_count,
        teams_label,
        teams_button,
        administration_label,
        administration_button,
    }
}

/// Re-apply translations to every static label of the sidebar.
///
/// Vault rows are excluded on purpose: they carry user data and are rebuilt by the vault
/// list refresh instead.
pub(super) fn refresh_i18n(sidebar: &SidebarWidgets) {
    sidebar
        .security_nav
        .label
        .set_text(heelonvault_core::tr!("security-center-title").as_str());
    sidebar
        .security_nav
        .new_pill
        .set_text(heelonvault_core::tr!("security-center-new").as_str());
    sidebar
        .audit_title
        .set_text(heelonvault_core::tr!("main-audit-title").as_str());
    sidebar
        .audit_all_label
        .set_text(heelonvault_core::tr!("main-audit-all").as_str());
    sidebar
        .audit_weak_label
        .set_text(heelonvault_core::tr!("main-audit-weak").as_str());
    sidebar
        .audit_duplicate_label
        .set_text(heelonvault_core::tr!("main-audit-duplicates").as_str());
    sidebar
        .categories_title
        .set_text(heelonvault_core::tr!("main-categories-title").as_str());
    sidebar
        .category_all_label
        .set_text(heelonvault_core::tr!("main-category-all").as_str());
    sidebar
        .category_passwords_label
        .set_text(heelonvault_core::tr!("main-category-passwords").as_str());
    sidebar
        .category_passphrases_label
        .set_text(heelonvault_core::tr!("main-category-passphrases").as_str());
    sidebar
        .category_api_tokens_label
        .set_text(heelonvault_core::tr!("main-category-api-tokens").as_str());
    sidebar
        .category_ssh_keys_label
        .set_text(heelonvault_core::tr!("main-category-ssh-keys").as_str());
    sidebar
        .category_documents_label
        .set_text(heelonvault_core::tr!("main-category-documents").as_str());
    sidebar
        .account_title
        .set_text(heelonvault_core::tr!("main-account-title").as_str());
    sidebar
        .profile_security_label
        .set_text(heelonvault_core::tr!("main-profile-security").as_str());
    sidebar
        .backups_label
        .set_text(heelonvault_core::tr!("main-backups-nav").as_str());
    sidebar
        .trash_label
        .set_text(heelonvault_core::tr!("main-trash-nav").as_str());
    sidebar
        .my_vaults_title
        .set_text(heelonvault_core::tr!("main-my-vaults-title").as_str());
    sidebar
        .shared_vaults_title
        .set_text(heelonvault_core::tr!("main-shared-with-me-title").as_str());
    sidebar.create_vault_button.set_tooltip_text(Some(
        heelonvault_core::tr!("main-create-vault-button").as_str(),
    ));
    sidebar
        .teams_label
        .set_text(heelonvault_core::tr!("main-teams-nav").as_str());
    sidebar
        .administration_label
        .set_text(heelonvault_core::tr!("main-user-nav").as_str());
    sidebar
        .certification_menu_button
        .set_label(heelonvault_core::tr!("certification-menu-label").as_str());
    sidebar.certification_menu_button.set_tooltip_text(Some(
        heelonvault_core::tr!("certification-menu-label").as_str(),
    ));
}

fn build_security_navigation() -> SecurityNavigation {
    let content = gtk4::Box::new(Orientation::Horizontal, 10);
    let icon = gtk4::Image::from_icon_name("hv-shield-symbolic");
    icon.set_pixel_size(18);
    icon.add_css_class("security-navigation-icon");
    content.append(&icon);
    let label = gtk4::Label::new(Some(
        heelonvault_core::tr!("security-center-title").as_str(),
    ));
    label.set_halign(Align::Start);
    label.set_hexpand(true);
    label.set_xalign(0.0);
    content.append(&label);
    let new_pill = gtk4::Label::new(Some(heelonvault_core::tr!("security-center-new").as_str()));
    new_pill.add_css_class("security-new-pill");
    new_pill.set_visible(!crate::ui::view_preferences::load_security_center_seen());
    content.append(&new_pill);
    let count = gtk4::Label::new(None);
    count.add_css_class("security-navigation-count");
    count.set_visible(false);
    content.append(&count);
    let button = gtk4::Button::new();
    button.set_child(Some(&content));
    button.add_css_class("security-navigation");
    SecurityNavigation {
        button,
        label,
        count,
        new_pill,
    }
}

fn shows_a_count(label: &gtk4::Label) -> bool {
    !matches!(label.text().as_str(), "" | "0" | "-")
}

/// Keeps `target` hidden while `counter` reads zero (or is not loaded yet), so that empty
/// counters never draw attention; the counter text itself is left to its updaters.
pub(super) fn hide_when_zero(counter: &gtk4::Label, target: &impl IsA<gtk4::Widget>) {
    let target = target.clone().upcast::<gtk4::Widget>();
    target.set_visible(shows_a_count(counter));
    counter.connect_label_notify(move |label| {
        target.set_visible(shows_a_count(label));
    });
}

pub(super) fn build_audit_sidebar_row(
    title: &str,
    icon_name: &str,
) -> (gtk4::ListBoxRow, gtk4::Label, gtk4::Label) {
    let row = gtk4::ListBoxRow::new();
    let content = gtk4::Box::builder()
        .orientation(Orientation::Horizontal)
        .spacing(10)
        .margin_top(8)
        .margin_bottom(8)
        .margin_start(10)
        .margin_end(10)
        .build();

    let icon = gtk4::Image::from_icon_name(icon_name);
    icon.set_pixel_size(18);
    icon.add_css_class("main-sidebar-icon");
    content.append(&icon);

    let label = gtk4::Label::new(Some(title));
    label.set_halign(Align::Start);
    label.set_hexpand(true);
    label.add_css_class("main-sidebar-label");
    content.append(&label);

    let badge = gtk4::Label::new(Some("0"));
    badge.add_css_class("audit-count-badge");
    content.append(&badge);

    row.set_child(Some(&content));
    (row, label, badge)
}

pub(super) fn build_sidebar_row(title: &str, icon_name: &str) -> (gtk4::ListBoxRow, gtk4::Label) {
    let row = gtk4::ListBoxRow::new();
    let content = gtk4::Box::builder()
        .orientation(Orientation::Horizontal)
        .spacing(10)
        .margin_top(8)
        .margin_bottom(8)
        .margin_start(10)
        .margin_end(10)
        .build();

    let icon = gtk4::Image::from_icon_name(icon_name);
    icon.set_pixel_size(18);
    icon.add_css_class("main-sidebar-icon");
    content.append(&icon);

    let label = gtk4::Label::new(Some(title));
    label.set_halign(Align::Start);
    label.set_hexpand(true);
    label.add_css_class("main-sidebar-label");
    content.append(&label);

    row.set_child(Some(&content));
    (row, label)
}

pub(super) fn build_vault_sidebar_row(
    title: &str,
    vault_id: Uuid,
    can_delete: bool,
    is_shared_with_others: bool,
    shared_role: Option<heelonvault_core::models::VaultShareRole>,
    secret_count: usize,
    on_delete: Option<Rc<dyn Fn(Uuid, String)>>,
) -> gtk4::ListBoxRow {
    let row = gtk4::ListBoxRow::new();
    let content = gtk4::Box::builder()
        .orientation(Orientation::Horizontal)
        .spacing(10)
        .margin_top(8)
        .margin_bottom(8)
        .margin_start(10)
        .margin_end(10)
        .build();

    // Drag handle — indicates the row is reorderable
    let drag_handle = gtk4::Image::from_icon_name("open-menu-symbolic");
    drag_handle.set_pixel_size(16);
    drag_handle.add_css_class("vault-drag-handle");
    drag_handle.set_opacity(0.4);
    drag_handle.set_tooltip_text(Some(
        heelonvault_core::tr!("main-vault-drag-tooltip").as_str(),
    ));
    content.append(&drag_handle);

    let icon = gtk4::Image::from_icon_name("hv-vault-symbolic");
    icon.set_pixel_size(18);
    icon.add_css_class("main-sidebar-icon");
    content.append(&icon);

    let label = gtk4::Label::new(Some(title));
    label.set_halign(Align::Start);
    label.set_hexpand(true);
    label.add_css_class("main-sidebar-label");
    content.append(&label);

    if shared_role.is_some() || is_shared_with_others {
        let shared_icon = gtk4::Image::from_icon_name("hv-shared-symbolic");
        shared_icon.set_pixel_size(14);
        shared_icon.add_css_class("main-sidebar-icon");
        shared_icon.add_css_class("vault-shared-indicator");
        shared_icon.set_tooltip_text(Some(
            heelonvault_core::tr!("main-vault-shared-tooltip").as_str(),
        ));
        content.append(&shared_icon);
    }

    if let Some(role) = shared_role {
        let role_badge = gtk4::Label::new(None);
        let badge_key = match role {
            heelonvault_core::models::VaultShareRole::Read => "vault-share-role-read",
            heelonvault_core::models::VaultShareRole::Write => "vault-share-role-write",
            heelonvault_core::models::VaultShareRole::Admin => "vault-share-role-admin",
        };
        role_badge.set_text(heelonvault_core::tr!(badge_key).as_str());
        role_badge.add_css_class("vault-share-role-badge");
        role_badge.set_margin_end(6);
        content.append(&role_badge);
    }

    let count_text = secret_count.to_string();
    let count_badge = gtk4::Label::new(Some(count_text.as_str()));
    count_badge.add_css_class("audit-count-badge");
    count_badge.set_margin_end(6);
    count_badge.set_visible(secret_count > 0);
    content.append(&count_badge);

    if can_delete {
        let delete_button = gtk4::Button::builder()
            .icon_name("hv-trash-symbolic")
            .build();
        delete_button.add_css_class("flat");
        delete_button.set_valign(Align::Center);
        delete_button.set_tooltip_text(Some(
            heelonvault_core::tr!("main-delete-vault-tooltip").as_str(),
        ));
        delete_button.set_opacity(0.0);
        delete_button.set_sensitive(false);
        delete_button.set_can_target(false);
        if let Some(delete_callback) = on_delete {
            let vault_name = title.to_string();
            delete_button.connect_clicked(move |_| {
                delete_callback(vault_id, vault_name.clone());
            });
        }

        let delete_button_enter = delete_button.clone();
        let delete_button_leave = delete_button.clone();
        let hover_controller = gtk4::EventControllerMotion::new();
        hover_controller.connect_enter(move |_controller, _x, _y| {
            delete_button_enter.set_opacity(1.0);
            delete_button_enter.set_sensitive(true);
            delete_button_enter.set_can_target(true);
        });
        hover_controller.connect_leave(move |_controller| {
            delete_button_leave.set_opacity(0.0);
            delete_button_leave.set_sensitive(false);
            delete_button_leave.set_can_target(false);
        });
        row.add_controller(hover_controller);

        content.append(&delete_button);
    }

    row.set_child(Some(&content));
    row.set_widget_name(format!("vault-{}", vault_id).as_str());

    // ── DragSource: provides vault_id as plain text ───────────────────────
    let drag_source = gtk4::DragSource::new();
    drag_source.set_actions(gtk4::gdk::DragAction::MOVE);
    let vault_id_str = vault_id.to_string();
    drag_source.connect_prepare(move |_src, _x, _y| {
        Some(gtk4::gdk::ContentProvider::for_value(
            &vault_id_str.to_value(),
        ))
    });
    // Dim the row slightly while dragging for visual feedback
    let row_for_drag = row.clone();
    let row_for_icon = row.clone();
    drag_source.connect_drag_begin(move |src, _drag| {
        row_for_drag.add_css_class("vault-row-dragging");
        // Use a visual snapshot of the row as the drag icon to avoid
        // displaying the raw vault UUID string during the drag gesture.
        let paintable = gtk4::WidgetPaintable::new(Some(&row_for_icon));
        src.set_icon(Some(&paintable), 0, 0);
    });
    let row_for_end = row.clone();
    drag_source.connect_drag_end(move |_src, _drag, _delete| {
        row_for_end.remove_css_class("vault-row-dragging");
    });
    row.add_controller(drag_source);
    // ─────────────────────────────────────────────────────────────────────

    row
}
