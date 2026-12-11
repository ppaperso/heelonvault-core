use std::rc::Rc;

use gtk4::Orientation;
use gtk4::prelude::*;

/// Widgets and i18n refresh for the main content shell (paned view) and the search bar it
/// hands to the secrets panel.
pub(super) struct ContentShell {
    pub(super) container: gtk4::Box,
    pub(super) search_entry: gtk4::SearchEntry,
    /// "All vaults" half of the search scope switch: active = cross-vault search.
    pub(super) multivault_toggle: gtk4::ToggleButton,
    /// Refreshes all i18n strings owned by the shell (search entry, scope, help labels).
    pub(super) refresh_i18n: Rc<dyn Fn()>,
}

/// Placeholder and tooltips of the search bar for the current scope.
fn apply_scope_texts(
    search_entry: &gtk4::SearchEntry,
    vault_toggle: &gtk4::ToggleButton,
    all_toggle: &gtk4::ToggleButton,
) {
    let placeholder = if all_toggle.is_active() {
        heelonvault_core::tr!("main-search-placeholder-all")
    } else {
        heelonvault_core::tr!("main-search-placeholder")
    };
    search_entry.set_placeholder_text(Some(placeholder.as_str()));
    search_entry.set_tooltip_text(Some(
        heelonvault_core::tr!("main-search-keyboard-tooltip").as_str(),
    ));
    vault_toggle.set_label(heelonvault_core::tr!("main-search-scope-vault").as_str());
    vault_toggle.set_tooltip_text(Some(
        heelonvault_core::tr!("main-search-scope-vault-tooltip").as_str(),
    ));
    all_toggle.set_label(heelonvault_core::tr!("main-search-scope-all").as_str());
    all_toggle.set_tooltip_text(Some(
        heelonvault_core::tr!("main-search-scope-all-tooltip").as_str(),
    ));
}

fn scope_toggle() -> gtk4::ToggleButton {
    let toggle = gtk4::ToggleButton::new();
    toggle.add_css_class("flat");
    toggle.add_css_class("vault-secret-sort-button");
    toggle.add_css_class("main-search-scope-button");
    toggle
}

/// Build the shell: the sidebar / secrets split fills the window, and the search bar (entry,
/// scope switch, help) goes into `search_slot`, at the top of the secrets panel it filters.
pub(super) fn build_content_shell(
    sidebar_frame: &gtk4::Frame,
    center_frame: &gtk4::Frame,
    search_slot: &gtk4::Box,
) -> ContentShell {
    let content = gtk4::Box::builder()
        .orientation(Orientation::Vertical)
        .spacing(12)
        .margin_top(14)
        .margin_bottom(14)
        .margin_start(14)
        .margin_end(14)
        .build();

    let actions_row = gtk4::Box::builder()
        .orientation(Orientation::Horizontal)
        .spacing(6)
        .hexpand(true)
        .build();
    actions_row.add_css_class("main-search-bar");

    let search_entry = gtk4::SearchEntry::builder()
        .hexpand(true)
        .width_request(220)
        .valign(gtk4::Align::Center)
        .build();
    search_entry.add_css_class("main-search-entry");
    actions_row.append(&search_entry);

    // ── Search scope: this vault | all vaults ────────────────────────────
    let scope_switch = gtk4::Box::builder()
        .orientation(Orientation::Horizontal)
        .spacing(2)
        .valign(gtk4::Align::Center)
        .build();
    scope_switch.add_css_class("vault-secret-sort-switch");
    let vault_toggle = scope_toggle();
    vault_toggle.set_active(true);
    let multivault_toggle = scope_toggle();
    multivault_toggle.set_group(Some(&vault_toggle));
    scope_switch.append(&vault_toggle);
    scope_switch.append(&multivault_toggle);
    actions_row.append(&scope_switch);
    apply_scope_texts(&search_entry, &vault_toggle, &multivault_toggle);
    {
        let search_entry = search_entry.clone();
        let vault_toggle = vault_toggle.clone();
        multivault_toggle.connect_toggled(move |all_toggle| {
            // Turned off from code: the scope falls back to this vault, never to neither.
            if !all_toggle.is_active() && !vault_toggle.is_active() {
                vault_toggle.set_active(true);
            }
            apply_scope_texts(&search_entry, &vault_toggle, all_toggle);
        });
    }
    // ─────────────────────────────────────────────────────────────────────

    // ── Search help popover ────────────────────────────────────────────────
    let help_popover = gtk4::Popover::new();
    help_popover.set_position(gtk4::PositionType::Bottom);
    help_popover.set_has_arrow(true);
    help_popover.set_autohide(true);

    // Outer container — fixed width for consistent layout
    let help_content = gtk4::Box::builder()
        .orientation(Orientation::Vertical)
        .spacing(0)
        .margin_top(12)
        .margin_bottom(12)
        .margin_start(16)
        .margin_end(16)
        .width_request(348)
        .build();

    // ── Header row: icon + title ──────────────────────────────────────────
    let header_row = gtk4::Box::builder()
        .orientation(Orientation::Horizontal)
        .spacing(8)
        .margin_bottom(10)
        .build();
    let header_icon = gtk4::Image::from_icon_name("hv-search-symbolic");
    header_icon.add_css_class("dim-label");
    let help_title_lbl = gtk4::Label::builder()
        .label(heelonvault_core::tr!("main-search-help-title").as_str())
        .halign(gtk4::Align::Start)
        .hexpand(true)
        .build();
    help_title_lbl.add_css_class("heading");
    header_row.append(&header_icon);
    header_row.append(&help_title_lbl);
    help_content.append(&header_row);
    help_content.append(&gtk4::Separator::new(Orientation::Horizontal));

    // ── Body sections ─────────────────────────────────────────────────────
    let body_box = gtk4::Box::builder()
        .orientation(Orientation::Vertical)
        .spacing(6)
        .margin_top(10)
        .build();

    // Section 1: no-prefix search
    let no_prefix_title_lbl = gtk4::Label::builder()
        .label(heelonvault_core::tr!("main-search-help-no-prefix-title").as_str())
        .halign(gtk4::Align::Start)
        .build();
    no_prefix_title_lbl.add_css_class("caption-heading");
    let no_prefix_body_lbl = gtk4::Label::builder()
        .label(heelonvault_core::tr!("main-search-help-no-prefix-body").as_str())
        .halign(gtk4::Align::Start)
        .wrap(true)
        .build();
    no_prefix_body_lbl.add_css_class("caption");
    no_prefix_body_lbl.add_css_class("dim-label");
    body_box.append(&no_prefix_title_lbl);
    body_box.append(&no_prefix_body_lbl);

    body_box.append(&gtk4::Separator::new(Orientation::Horizontal));

    // Section 2: field:value prefix
    let prefix_title_lbl = gtk4::Label::builder()
        .label(heelonvault_core::tr!("main-search-help-prefix-title").as_str())
        .halign(gtk4::Align::Start)
        .build();
    prefix_title_lbl.add_css_class("caption-heading");
    let fields_lbl = gtk4::Label::builder()
        .label(heelonvault_core::tr!("main-search-help-fields").as_str())
        .halign(gtk4::Align::Start)
        .wrap(true)
        .build();
    fields_lbl.add_css_class("caption");
    fields_lbl.add_css_class("monospace");
    let examples_lbl = gtk4::Label::builder()
        .label(heelonvault_core::tr!("main-search-help-examples").as_str())
        .halign(gtk4::Align::Start)
        .wrap(true)
        .margin_top(2)
        .build();
    examples_lbl.add_css_class("caption");
    examples_lbl.add_css_class("monospace");
    examples_lbl.add_css_class("dim-label");
    body_box.append(&prefix_title_lbl);
    body_box.append(&fields_lbl);
    body_box.append(&examples_lbl);

    body_box.append(&gtk4::Separator::new(Orientation::Horizontal));

    // Section 3: fuzzy note
    let fuzzy_lbl = gtk4::Label::builder()
        .label(heelonvault_core::tr!("main-search-help-fuzzy").as_str())
        .halign(gtk4::Align::Start)
        .wrap(true)
        .build();
    fuzzy_lbl.add_css_class("caption");
    fuzzy_lbl.add_css_class("dim-label");
    body_box.append(&fuzzy_lbl);

    help_content.append(&body_box);
    help_popover.set_child(Some(&help_content));

    let help_button = gtk4::MenuButton::builder()
        .icon_name("help-browser-symbolic")
        .tooltip_text(heelonvault_core::tr!("main-search-help-tooltip").as_str())
        .popover(&help_popover)
        .valign(gtk4::Align::Center)
        .build();
    help_button.add_css_class("flat");
    help_button.add_css_class("circular");
    actions_row.append(&help_button);
    search_slot.append(&actions_row);
    // ─────────────────────────────────────────────────────────────────────

    let split = gtk4::Paned::builder()
        .orientation(Orientation::Horizontal)
        .wide_handle(true)
        .vexpand(true)
        .build();
    split.set_position(270);
    split.add_css_class("main-split");
    split.set_start_child(Some(sidebar_frame));
    split.set_end_child(Some(center_frame));

    content.append(&split);

    // ── i18n refresh closure — updates all shell-owned labels ─────────────
    let refresh_i18n: Rc<dyn Fn()> = {
        let multivault_toggle_r = multivault_toggle.clone();
        let vault_toggle_r = vault_toggle.clone();
        let search_entry_r = search_entry.clone();
        let help_button_r = help_button.clone();
        let help_title_lbl_r = help_title_lbl.clone();
        let no_prefix_title_lbl_r = no_prefix_title_lbl.clone();
        let no_prefix_body_lbl_r = no_prefix_body_lbl.clone();
        let prefix_title_lbl_r = prefix_title_lbl.clone();
        let fields_lbl_r = fields_lbl.clone();
        let examples_lbl_r = examples_lbl.clone();
        let fuzzy_lbl_r = fuzzy_lbl.clone();
        Rc::new(move || {
            apply_scope_texts(&search_entry_r, &vault_toggle_r, &multivault_toggle_r);
            help_button_r.set_tooltip_text(Some(
                heelonvault_core::tr!("main-search-help-tooltip").as_str(),
            ));
            help_title_lbl_r.set_text(heelonvault_core::tr!("main-search-help-title").as_str());
            no_prefix_title_lbl_r
                .set_text(heelonvault_core::tr!("main-search-help-no-prefix-title").as_str());
            no_prefix_body_lbl_r
                .set_text(heelonvault_core::tr!("main-search-help-no-prefix-body").as_str());
            prefix_title_lbl_r
                .set_text(heelonvault_core::tr!("main-search-help-prefix-title").as_str());
            fields_lbl_r.set_text(heelonvault_core::tr!("main-search-help-fields").as_str());
            examples_lbl_r.set_text(heelonvault_core::tr!("main-search-help-examples").as_str());
            fuzzy_lbl_r.set_text(heelonvault_core::tr!("main-search-help-fuzzy").as_str());
        })
    };

    ContentShell {
        container: content,
        search_entry,
        multivault_toggle,
        refresh_i18n,
    }
}
