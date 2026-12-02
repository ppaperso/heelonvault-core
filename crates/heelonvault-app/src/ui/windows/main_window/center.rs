use gtk4::prelude::*;
use gtk4::{Align, Orientation};
use libadwaita as adw;

use super::CenterPanelWidgets;
use crate::ui::view_preferences::SecretViewMode;

/// Lay the secret flow box out for `mode`: a wrapping grid of cards, or one full-width
/// row per secret. The widgets themselves are rebuilt by the next secret list refresh.
pub(super) fn apply_view_mode_to_flow(secret_flow: &gtk4::FlowBox, mode: SecretViewMode) {
    match mode {
        SecretViewMode::Grid => {
            secret_flow.set_max_children_per_line(5);
            secret_flow.set_row_spacing(16);
            secret_flow.set_halign(Align::Start);
            secret_flow.remove_css_class("main-secret-list");
        }
        SecretViewMode::List => {
            secret_flow.set_max_children_per_line(1);
            secret_flow.set_row_spacing(6);
            secret_flow.set_halign(Align::Fill);
            secret_flow.add_css_class("main-secret-list");
        }
    }
}

pub(super) fn build_center_panel(view_mode: SecretViewMode) -> CenterPanelWidgets {
    let center_frame = gtk4::Frame::new(None);
    center_frame.add_css_class("main-center-panel");

    let entries_stack = gtk4::Stack::builder()
        .vexpand(true)
        .hexpand(true)
        .transition_type(gtk4::StackTransitionType::Crossfade)
        .build();

    let list_scroll = gtk4::ScrolledWindow::builder()
        .hscrollbar_policy(gtk4::PolicyType::Never)
        .vexpand(true)
        .hexpand(true)
        .build();
    list_scroll.add_css_class("main-secret-grid-scroll");

    let secret_flow = gtk4::FlowBox::builder()
        .homogeneous(true)
        .max_children_per_line(5)
        .min_children_per_line(1)
        .row_spacing(16)
        .column_spacing(16)
        .margin_top(12)
        .margin_bottom(12)
        .margin_start(12)
        .margin_end(12)
        .selection_mode(gtk4::SelectionMode::Single)
        .halign(gtk4::Align::Start)
        .valign(gtk4::Align::Start)
        .build();
    secret_flow.set_focusable(true);
    secret_flow.add_css_class("main-secret-grid");
    apply_view_mode_to_flow(&secret_flow, view_mode);
    list_scroll.set_child(Some(&secret_flow));

    let create_secret = super::create_secret::CreateSecret::new();

    let filtered_status_page = adw::StatusPage::builder()
        .title(heelonvault_core::tr!("main-filtered-empty-title").as_str())
        .description(heelonvault_core::tr!("main-filtered-empty-description").as_str())
        .icon_name("hv-search-symbolic")
        .build();
    filtered_status_page.set_visible(false);
    filtered_status_page.set_can_target(false);
    // Nothing matches in this vault: one click widens the search to every vault. Hidden by
    // the window while the search already covers all vaults.
    let search_everywhere_button = gtk4::Button::builder()
        .label(heelonvault_core::tr!("main-search-everywhere").as_str())
        .halign(Align::Center)
        .build();
    search_everywhere_button.add_css_class("pill");
    filtered_status_page.set_child(Some(&search_everywhere_button));

    let list_overlay = gtk4::Overlay::new();
    list_overlay.set_child(Some(&list_scroll));
    list_overlay.add_overlay(&filtered_status_page);

    let status_row = gtk4::Box::builder()
        .orientation(Orientation::Horizontal)
        .spacing(10)
        .margin_top(12)
        .margin_bottom(0)
        .margin_start(12)
        .margin_end(12)
        .build();
    status_row.add_css_class("vault-secret-status-row");

    let metrics_box = gtk4::Box::builder()
        .orientation(Orientation::Horizontal)
        .spacing(8)
        .hexpand(true)
        .build();

    let (status_total_chip, status_total_badge) =
        build_status_metric_chip("hv-grid-symbolic", "0", false);
    let (status_non_compliant_chip, status_non_compliant_badge) =
        build_status_metric_chip("hv-warning-symbolic", "0", true);
    let (status_incomplete_chip, status_incomplete_badge) =
        build_status_metric_chip("hv-info-symbolic", "0", true);
    let (status_never_used_chip, status_never_used_badge) =
        build_status_metric_chip("hv-clock-symbolic", "0", false);
    // Attention counters appear only when non-zero; the total stays as the reference.
    super::sidebar::hide_when_zero(&status_non_compliant_badge, &status_non_compliant_chip);
    super::sidebar::hide_when_zero(&status_incomplete_badge, &status_incomplete_chip);
    super::sidebar::hide_when_zero(&status_never_used_badge, &status_never_used_chip);
    metrics_box.append(&status_total_chip);
    metrics_box.append(&status_non_compliant_chip);
    metrics_box.append(&status_incomplete_chip);
    metrics_box.append(&status_never_used_chip);

    let sort_switch = gtk4::Box::builder()
        .orientation(Orientation::Horizontal)
        .spacing(4)
        .halign(Align::End)
        .build();
    sort_switch.add_css_class("vault-secret-sort-switch");

    let sort_usage_button = build_status_sort_button("hv-copy-symbolic");
    let sort_title_button = build_status_sort_button("insert-text-symbolic");
    let sort_risk_button = build_status_sort_button("hv-warning-symbolic");
    sort_switch.append(&sort_usage_button);
    sort_switch.append(&sort_title_button);
    sort_switch.append(&sort_risk_button);

    let view_switch = gtk4::Box::builder()
        .orientation(Orientation::Horizontal)
        .spacing(4)
        .halign(Align::End)
        .build();
    view_switch.add_css_class("vault-secret-sort-switch");
    view_switch.add_css_class("vault-secret-view-switch");

    let view_grid_button = build_status_sort_button("hv-grid-symbolic");
    let view_list_button = build_status_sort_button("hv-list-symbolic");
    view_switch.append(&view_grid_button);
    view_switch.append(&view_list_button);

    status_row.append(&metrics_box);
    status_row.append(&sort_switch);
    status_row.append(&view_switch);

    let list_page = gtk4::Box::builder()
        .orientation(Orientation::Vertical)
        .spacing(10)
        .vexpand(true)
        .hexpand(true)
        .build();
    list_page.append(&status_row);
    list_page.append(&list_overlay);

    let empty_state = gtk4::Box::builder()
        .orientation(Orientation::Vertical)
        .spacing(10)
        .halign(Align::Center)
        .valign(Align::Center)
        .vexpand(true)
        .hexpand(true)
        .build();
    empty_state.add_css_class("main-empty-state");

    let empty_icon = gtk4::Image::from_resource(
        "/com/heelonvault/rust/icons/hicolor/128x128/apps/heelonvault.png",
    );
    empty_icon.set_pixel_size(64);
    empty_icon.add_css_class("main-empty-icon");

    let empty_title = gtk4::Label::new(Some(heelonvault_core::tr!("main-empty-title").as_str()));
    empty_title.add_css_class("title-3");
    empty_title.add_css_class("main-empty-title");

    let empty_description = gtk4::Label::new(Some(
        heelonvault_core::tr!("main-empty-description").as_str(),
    ));
    empty_description.set_wrap(true);
    empty_description.set_justify(gtk4::Justification::Center);
    empty_description.set_max_width_chars(54);
    empty_description.add_css_class("main-empty-copy");

    empty_state.append(&empty_icon);
    empty_state.append(&empty_title);
    empty_state.append(&empty_description);
    empty_state.append(&create_secret.empty_button);

    entries_stack.add_titled(
        &list_page,
        Some("list"),
        heelonvault_core::tr!("main-stack-grid").as_str(),
    );
    entries_stack.add_titled(
        &empty_state,
        Some("empty"),
        heelonvault_core::tr!("main-stack-empty").as_str(),
    );
    entries_stack.set_visible_child_name("empty");

    let main_stack = gtk4::Stack::builder()
        .vexpand(true)
        .hexpand(true)
        .transition_type(gtk4::StackTransitionType::Crossfade)
        .build();
    main_stack.set_transition_duration(200);
    let entries_page = gtk4::Box::new(Orientation::Vertical, 6);
    // Top of the secrets panel: find (search bar, filled in by the shell) and create.
    let top_row = gtk4::Box::builder()
        .orientation(Orientation::Horizontal)
        .spacing(12)
        .margin_top(12)
        .margin_start(12)
        .margin_end(12)
        .build();
    top_row.add_css_class("main-secrets-top-row");
    let search_slot = gtk4::Box::builder()
        .orientation(Orientation::Horizontal)
        .hexpand(true)
        .build();
    // The bar does not need the whole width: an equal spacer keeps it compact.
    let top_spacer = gtk4::Box::builder()
        .orientation(Orientation::Horizontal)
        .hexpand(true)
        .build();
    top_row.append(&search_slot);
    top_row.append(&top_spacer);
    top_row.append(&create_secret.toolbar_button);
    entries_page.append(&top_row);
    // Status and filter chips: hidden unless there is something to report.
    let (chip_row, load_status, retry_load, filter_chips) = super::list_chips::build_row();
    entries_page.append(&chip_row);
    entries_page.append(&entries_stack);
    main_stack.add_titled(
        &entries_page,
        Some("entries_view"),
        heelonvault_core::tr!("main-stack-secrets").as_str(),
    );
    main_stack.set_visible_child_name("entries_view");

    center_frame.set_child(Some(&main_stack));
    CenterPanelWidgets {
        frame: center_frame,
        entries_page,
        load_status,
        filter_chips,
        retry_load,
        main_stack,
        stack: entries_stack,
        list_page,
        empty_state,
        secret_flow,
        filtered_status_page,
        status_total_chip,
        status_total_badge,
        status_non_compliant_chip,
        status_non_compliant_badge,
        status_incomplete_chip,
        status_incomplete_badge,
        status_never_used_chip,
        status_never_used_badge,
        sort_usage_button,
        sort_title_button,
        sort_risk_button,
        view_grid_button,
        view_list_button,
        empty_title,
        empty_copy: empty_description,
        create_secret,
        search_slot,
        search_everywhere_button,
    }
}

fn build_status_metric_chip(
    icon_name: &str,
    count: &str,
    warning: bool,
) -> (gtk4::Box, gtk4::Label) {
    let chip = gtk4::Box::builder()
        .orientation(Orientation::Horizontal)
        .spacing(8)
        .build();
    chip.add_css_class("vault-secret-status-chip");
    if warning {
        chip.add_css_class("vault-secret-status-chip-warning");
    }

    let icon = gtk4::Image::from_icon_name(icon_name);
    icon.set_pixel_size(16);
    icon.add_css_class("vault-secret-status-icon");
    chip.append(&icon);

    let badge = gtk4::Label::new(Some(count));
    badge.add_css_class("audit-count-badge");
    badge.add_css_class("vault-secret-status-badge");
    if warning {
        badge.add_css_class("vault-secret-status-badge-warning");
    }
    chip.append(&badge);

    (chip, badge)
}

fn build_status_sort_button(icon_name: &str) -> gtk4::Button {
    let button = gtk4::Button::builder().icon_name(icon_name).build();
    button.add_css_class("flat");
    button.add_css_class("vault-secret-sort-button");
    button
}
