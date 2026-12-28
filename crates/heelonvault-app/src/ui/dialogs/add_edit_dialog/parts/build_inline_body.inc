{
        let on_saved: Rc<dyn Fn(String, bool)> = Rc::new(on_saved);
    let on_deleted: Rc<dyn Fn(String)> = Rc::new(on_deleted);
        let on_cancel: Rc<dyn Fn()> = Rc::new(on_cancel);
        let editor_master_key = Rc::new(std::cell::RefCell::new(zeroize::Zeroizing::new(admin_master_key)));

        let container = gtk4::ScrolledWindow::builder()
            .vexpand(true)
            .hexpand(true)
            .hscrollbar_policy(gtk4::PolicyType::Never)
            .build();

        let root = gtk4::Box::builder()
            .orientation(Orientation::Vertical)
            .spacing(12)
            .margin_top(16)
            .margin_bottom(16)
            .margin_start(16)
            .margin_end(16)
            .build();
        root.add_css_class("add-edit-dialog");
        let dirty_label = gtk4::Label::new(Some(heelonvault_core::tr!("editor-unsaved").as_str()));
        dirty_label.set_visible(false);
        dirty_label.set_wrap(true);
        dirty_label.set_halign(Align::Start);
        dirty_label.add_css_class("warning");
        let lifecycle = EditorState::new(&root, &dirty_label);

        let header_card = gtk4::Frame::new(None);
        header_card.add_css_class("add-edit-header");

        let header_box = gtk4::Box::builder()
            .orientation(Orientation::Horizontal)
            .spacing(14)
            .margin_top(16)
            .margin_bottom(16)
            .margin_start(16)
            .margin_end(16)
            .build();

        let back_button = crate::ui::widgets::back_button::BackButton::new(
            crate::ui::widgets::back_button::BackTarget::Page,
        )
        .button()
        .clone();
        let on_cancel_for_back = Rc::clone(&on_cancel);
        back_button.connect_clicked(move |_| {
            on_cancel_for_back();
        });

        let header_icon = gtk4::Image::from_resource(
            "/com/heelonvault/rust/icons/hicolor/128x128/apps/heelonvault.png",
        );
        header_icon.set_pixel_size(42);
        header_icon.add_css_class("add-edit-header-icon");

        let header_text = gtk4::Box::builder()
            .orientation(Orientation::Vertical)
            .spacing(4)
            .hexpand(true)
            .build();

        let inline_header_title_text = match mode {
            DialogMode::Create | DialogMode::CreateInVault(_) => {
                heelonvault_core::tr!("add-edit-header-title-create")
            }
            DialogMode::Edit(_) => heelonvault_core::tr!("add-edit-header-title-edit"),
        };
        let title = gtk4::Label::new(Some(inline_header_title_text.as_str()));
        title.add_css_class("title-2");
        title.add_css_class("add-edit-header-title");
        title.set_halign(Align::Start);

        let inline_subtitle_text = match mode {
            DialogMode::Create | DialogMode::CreateInVault(_) => {
                heelonvault_core::tr!("add-edit-header-subtitle-create")
            }
            DialogMode::Edit(_) => heelonvault_core::tr!("add-edit-header-subtitle-edit"),
        };
        let subtitle = gtk4::Label::new(Some(inline_subtitle_text.as_str()));
        subtitle.add_css_class("add-edit-header-copy");
        subtitle.set_halign(Align::Start);
        subtitle.set_wrap(true);

        header_text.append(&title);
        header_text.append(&subtitle);
        header_text.append(&dirty_label);
        header_box.append(&back_button);
        header_box.append(&header_icon);
        header_box.append(&header_text);
        header_card.set_child(Some(&header_box));

        let form_card = gtk4::Frame::new(None);
        form_card.add_css_class("add-edit-form");
        form_card.set_sensitive(false);

        let form_box = gtk4::Box::builder()
            .orientation(Orientation::Vertical)
            .spacing(12)
            .margin_top(18)
            .margin_bottom(18)
            .margin_start(18)
            .margin_end(18)
            .build();

        let (title_row, title_entry) = Self::build_labeled_entry(
            heelonvault_core::tr!("add-edit-field-title-label").as_str(),
            heelonvault_core::tr!("add-edit-field-title-placeholder").as_str(),
            "dialog-title-entry",
        );
        // Canonical category/tags values, edited through the badge row below.
        let category_entry = gtk4::Entry::new();
        category_entry.add_css_class("dialog-category-entry");
        let tags_entry = gtk4::Entry::new();
        tags_entry.add_css_class("dialog-tags-entry");
        let classification =
            crate::ui::widgets::classification::build(&category_entry, &tags_entry);
        {
            let classification = classification.clone();
            lifecycle.on_refresh_i18n(move || classification.refresh_i18n());
        }

        let type_label = gtk4::Label::new(Some(heelonvault_core::tr!("add-edit-field-type-label").as_str()));
        type_label.add_css_class("field-label");
        type_label.set_halign(Align::Start);

        let type_items =
            gtk4::StringList::new(&["password", "api_token", "ssh_key", "secure_document"]);
        let type_dropdown = gtk4::DropDown::builder().model(&type_items).build();
        type_dropdown.add_css_class("dialog-type-dropdown");
        type_dropdown.set_selected(SecretType::Password.dropdown_index());
        type_dropdown.set_visible(false);

        let type_pill_row = gtk4::Box::builder()
            .orientation(Orientation::Horizontal)
            .spacing(8)
            .build();
        type_pill_row.add_css_class("add-edit-type-pill-row");

        let type_pill_password = gtk4::ToggleButton::with_label(
            heelonvault_core::tr!("add-edit-type-pill-password").as_str(),
        );
        type_pill_password.add_css_class("add-edit-type-pill");
        type_pill_password.set_active(true);

        let type_pill_api =
            gtk4::ToggleButton::with_label(heelonvault_core::tr!("add-edit-type-pill-api-token").as_str());
        type_pill_api.add_css_class("add-edit-type-pill");
        type_pill_api.set_group(Some(&type_pill_password));

        let type_pill_ssh =
            gtk4::ToggleButton::with_label(heelonvault_core::tr!("add-edit-type-pill-ssh-key").as_str());
        type_pill_ssh.add_css_class("add-edit-type-pill");
        type_pill_ssh.set_group(Some(&type_pill_password));

        let type_pill_doc =
            gtk4::ToggleButton::with_label(heelonvault_core::tr!("add-edit-type-pill-document").as_str());
        type_pill_doc.add_css_class("add-edit-type-pill");
        type_pill_doc.set_group(Some(&type_pill_password));

        type_pill_row.append(&type_pill_password);
        type_pill_row.append(&type_pill_api);
        type_pill_row.append(&type_pill_ssh);
        type_pill_row.append(&type_pill_doc);

        let dynamic_stack = gtk4::Stack::builder()
            .transition_type(gtk4::StackTransitionType::SlideLeftRight)
            .hexpand(true)
            .build();
        dynamic_stack.add_css_class("dialog-dynamic-stack");

        let password = Self::build_password_panel(mode, show_passwords_in_edit);
        let password_entry = password.entry.clone();
        let password_strength_bar = password.strength_bar.clone();
        {
            let password = password.clone();
            lifecycle.on_refresh_i18n(move || password.refresh_i18n());
        }
        // Generator recipe read from the edited item, kept while the password is unchanged.
        let loaded_recipe: Rc<std::cell::RefCell<Option<Value>>> =
            Rc::new(std::cell::RefCell::new(None));
        // Decrypted current value kept as the "unchanged" baseline for the save path.
        // Zeroizing wipes it on drop and on security clearing.
        let initial_secret_snapshot: Rc<
            std::cell::RefCell<Option<zeroize::Zeroizing<String>>>,
        > = Rc::new(std::cell::RefCell::new(None));
        let snapshot_to_clear = Rc::downgrade(&initial_secret_snapshot);
        // Decrypted SSH key passphrase, only when the preference pre-filled it.
        let initial_passphrase_snapshot: Rc<
            std::cell::RefCell<Option<zeroize::Zeroizing<String>>>,
        > = Rc::new(std::cell::RefCell::new(None));
        let passphrase_to_clear = Rc::downgrade(&initial_passphrase_snapshot);
        let key_to_clear = Rc::downgrade(&editor_master_key);
        let generator_to_clear = password.generator.clone();
        let totp_to_clear = password.totp.clone();
        lifecycle.set_clear_sensitive(move || {
            generator_to_clear.wipe();
            totp_to_clear.clear_sensitive();
            if let Some(key) = key_to_clear.upgrade() {
                zeroize::Zeroize::zeroize(&mut *key.borrow_mut());
            }
            if let Some(snapshot) = snapshot_to_clear.upgrade() {
                // Zeroizing wipes the taken value on drop.
                snapshot.borrow_mut().take();
            }
            if let Some(snapshot) = passphrase_to_clear.upgrade() {
                snapshot.borrow_mut().take();
            }
        });
        dynamic_stack.add_titled(&password.frame, Some("password"), "password");

        let (api_token_panel, api_token_entry, api_provider_entry) = Self::build_api_token_panel();
        dynamic_stack.add_titled(&api_token_panel, Some("api_token"), "api_token");

        let ssh_panel = ssh::SshKeyPanel::new();
        {
            let ssh_panel = ssh_panel.clone();
            lifecycle.on_refresh_i18n(move || ssh_panel.refresh_i18n());
        }
        dynamic_stack.add_titled(&ssh_panel.frame, Some("ssh_key"), "ssh_key");

        let document_panel = document::DocumentPanel::new();
        dynamic_stack.add_titled(
            &document_panel.frame,
            Some("secure_document"),
            "secure_document",
        );
        {
            let document_panel = document_panel.clone();
            lifecycle.on_refresh_i18n(move || document_panel.refresh_i18n());
        }
        dynamic_stack.set_visible_child_name(Self::stack_name_for_secret_type(SecretType::Password));

        let stack_for_type = dynamic_stack.clone();
        type_dropdown.connect_selected_notify(move |dropdown| {
            match SecretType::from_dropdown_index(dropdown.selected()) {
                Some(secret_type) => {
                    stack_for_type
                        .set_visible_child_name(Self::stack_name_for_secret_type(secret_type));
                }
                None => {
                    warn!(selected_index = dropdown.selected(), "unexpected secret type dropdown index");
                }
            }
        });

        {
            let dropdown = type_dropdown.clone();
            type_pill_password.connect_clicked(move |_| {
                if dropdown.selected() != SecretType::Password.dropdown_index() {
                    dropdown.set_selected(SecretType::Password.dropdown_index());
                }
            });
        }
        {
            let dropdown = type_dropdown.clone();
            type_pill_api.connect_clicked(move |_| {
                if dropdown.selected() != SecretType::ApiToken.dropdown_index() {
                    dropdown.set_selected(SecretType::ApiToken.dropdown_index());
                }
            });
        }
        {
            let dropdown = type_dropdown.clone();
            type_pill_ssh.connect_clicked(move |_| {
                if dropdown.selected() != SecretType::SshKey.dropdown_index() {
                    dropdown.set_selected(SecretType::SshKey.dropdown_index());
                }
            });
        }
        {
            let dropdown = type_dropdown.clone();
            type_pill_doc.connect_clicked(move |_| {
                if dropdown.selected() != SecretType::SecureDocument.dropdown_index() {
                    dropdown.set_selected(SecretType::SecureDocument.dropdown_index());
                }
            });
        }

        {
            let pill_password = type_pill_password.clone();
            let pill_api = type_pill_api.clone();
            let pill_ssh = type_pill_ssh.clone();
            let pill_doc = type_pill_doc.clone();
            type_dropdown.connect_selected_notify(move |dropdown| {
                let selected = SecretType::from_dropdown_index(dropdown.selected());
                pill_password.set_active(matches!(selected, Some(SecretType::Password)));
                pill_api.set_active(matches!(selected, Some(SecretType::ApiToken)));
                pill_ssh.set_active(matches!(selected, Some(SecretType::SshKey)));
                pill_doc.set_active(matches!(selected, Some(SecretType::SecureDocument)));
            });
        }

        // In edit mode the type is immutable (`update_secret` takes no type): only
        // the pill of the loaded type stays visible and the row is insensitive, so a
        // secret can never appear to change type. Create mode keeps all four pills.
        let is_edit_mode = matches!(mode, DialogMode::Edit(_));
        if is_edit_mode {
            type_pill_row.set_sensitive(false);
            type_pill_api.set_visible(false);
            type_pill_ssh.set_visible(false);
            type_pill_doc.set_visible(false);
        }
        {
            let pill_password = type_pill_password.clone();
            let pill_api = type_pill_api.clone();
            let pill_ssh = type_pill_ssh.clone();
            let pill_doc = type_pill_doc.clone();
            type_dropdown.connect_selected_notify(move |dropdown| {
                if !is_edit_mode {
                    return;
                }
                let selected = SecretType::from_dropdown_index(dropdown.selected());
                pill_password.set_visible(matches!(selected, Some(SecretType::Password)));
                pill_api.set_visible(matches!(selected, Some(SecretType::ApiToken)));
                pill_ssh.set_visible(matches!(selected, Some(SecretType::SshKey)));
                pill_doc.set_visible(matches!(selected, Some(SecretType::SecureDocument)));
            });
        }

        let (username_row, username_entry) = Self::build_labeled_entry(
            heelonvault_core::tr!("add-edit-field-login-label").as_str(),
            heelonvault_core::tr!("add-edit-field-login-placeholder").as_str(),
            "dialog-username-entry",
        );
        let (url_row, url_entry) = Self::build_labeled_entry(
            heelonvault_core::tr!("add-edit-field-url-label").as_str(),
            heelonvault_core::tr!("add-edit-field-url-placeholder").as_str(),
            "dialog-url-entry",
        );
        let url_check =
            crate::ui::widgets::url_security::attach(&url_entry, &url_row, runtime_handle.clone());
        lifecycle.on_refresh_i18n(move || url_check.refresh_i18n());

        // Login and URL only make sense for a password: hide the rows for the other
        // types so the form never asks for irrelevant data. The entries keep their
        // loaded values while hidden, so editing an existing item saves them unchanged.
        {
            let username_row = username_row.clone();
            let url_row = url_row.clone();
            type_dropdown.connect_selected_notify(move |dropdown| {
                let is_password = matches!(
                    SecretType::from_dropdown_index(dropdown.selected()),
                    Some(SecretType::Password)
                );
                username_row.set_visible(is_password);
                url_row.set_visible(is_password);
            });
        }

        let notes_label = gtk4::Label::new(Some(heelonvault_core::tr!("add-edit-field-notes-label").as_str()));
        notes_label.add_css_class("field-label");
        notes_label.set_halign(Align::Start);

        let notes_scrolled = gtk4::ScrolledWindow::builder()
            .min_content_height(120)
            .hscrollbar_policy(gtk4::PolicyType::Never)
            .build();
        notes_scrolled.add_css_class("dialog-notes-scroll");

        let notes_text = gtk4::TextView::new();
        notes_text.set_wrap_mode(gtk4::WrapMode::WordChar);
        notes_text.set_left_margin(10);
        notes_text.set_right_margin(10);
        notes_text.set_top_margin(10);
        notes_text.set_bottom_margin(10);
        notes_text.add_css_class("dialog-notes-text");
        notes_scrolled.set_child(Some(&notes_text));

        let health_access_check = gtk4::CheckButton::with_label(heelonvault_core::tr!("add-edit-health-access").as_str());
        health_access_check.add_css_class("dialog-health-access-check");
        health_access_check.set_halign(Align::Start);

        let validity_label =
            gtk4::Label::new(Some(heelonvault_core::tr!("add-edit-field-validity-label").as_str()));
        validity_label.add_css_class("field-label");
        validity_label.set_halign(Align::Start);

        let validity_box = gtk4::Box::builder()
            .orientation(Orientation::Horizontal)
            .spacing(8)
            .build();

        let validity_unlimited =
            gtk4::CheckButton::with_label(heelonvault_core::tr!("add-edit-field-validity-unlimited").as_str());
        validity_unlimited.add_css_class("dialog-validity-check");

        let validity_adjustment = gtk4::Adjustment::new(90.0, 1.0, 3650.0, 1.0, 30.0, 0.0);
        let validity_days = gtk4::SpinButton::builder()
            .adjustment(&validity_adjustment)
            .digits(0)
            .numeric(true)
            .build();
        validity_days.add_css_class("dialog-validity-spin");
        validity_box.append(&validity_unlimited);
        validity_box.append(&validity_days);

        let days_for_toggle = validity_days.clone();
        validity_unlimited.connect_toggled(move |toggle| {
            days_for_toggle.set_sensitive(!toggle.is_active());
        });

        let error_label = gtk4::Label::new(None);
        error_label.add_css_class("form-error");
        // Shown right above the save button it is about, not under the left column.
        error_label.set_halign(Align::End);
        error_label.set_justify(gtk4::Justification::Right);
        error_label.set_xalign(1.0);
        error_label.set_wrap(true);

        // Vault switching state (Create + Edit)
        let source_vault_id_state: Rc<std::cell::RefCell<Option<Uuid>>> =
            Rc::new(std::cell::RefCell::new(None));
        let target_vault_id_state: Rc<std::cell::RefCell<Option<Uuid>>> =
            Rc::new(std::cell::RefCell::new(None));
        let vault_choices_state: Rc<std::cell::RefCell<Vec<(Uuid, String)>>> =
            Rc::new(std::cell::RefCell::new(Vec::new()));

        let vaults_label = gtk4::Label::new(Some(heelonvault_core::tr!("add-edit-vaults-label").as_str()));
        vaults_label.add_css_class("field-label");
        vaults_label.add_css_class("add-edit-vaults-label");
        vaults_label.set_halign(Align::Start);
        vaults_label.set_visible(false);

        let vault_pills_row = gtk4::Box::builder()
            .orientation(Orientation::Horizontal)
            .spacing(8)
            .build();
        vault_pills_row.add_css_class("add-edit-vault-pills-row");
        vault_pills_row.set_visible(false);
        
        error_label.set_visible(false);

        let button_row = gtk4::Box::builder()
            .orientation(Orientation::Horizontal)
            .spacing(10)
            .halign(Align::End)
            .build();

        let cancel_button = gtk4::Button::with_label(heelonvault_core::tr!("add-edit-button-cancel").as_str());
        cancel_button.add_css_class("secondary-pill");
        let on_cancel_for_cancel = Rc::clone(&on_cancel);
        cancel_button.connect_clicked(move |_| {
            on_cancel_for_cancel();
        });

        let save_button = gtk4::Button::new();
        save_button.add_css_class("primary-pill");
        let save_button_content = gtk4::Box::builder()
            .orientation(Orientation::Horizontal)
            .spacing(8)
            .halign(Align::Center)
            .build();
        let save_spinner = gtk4::Spinner::new();
        save_spinner.set_visible(false);
        let inline_save_label_text = match mode {
            DialogMode::Create | DialogMode::CreateInVault(_) => {
                heelonvault_core::tr!("add-edit-button-save-create")
            }
            DialogMode::Edit(_) => heelonvault_core::tr!("add-edit-button-save-edit"),
        };
        let save_label = gtk4::Label::new(Some(inline_save_label_text.as_str()));
        save_button_content.append(&save_spinner);
        save_button_content.append(&save_label);
        save_button.set_child(Some(&save_button_content));

        let delete_button = gtk4::Button::new();
        delete_button.add_css_class("destructive-action");
        delete_button.add_css_class("add-edit-delete-btn");
        delete_button.set_tooltip_text(Some(heelonvault_core::tr!("add-edit-delete-tooltip").as_str()));
        let delete_content = gtk4::Box::builder()
            .orientation(Orientation::Horizontal)
            .spacing(6)
            .build();
        let delete_icon = gtk4::Image::from_icon_name("hv-trash-symbolic");
        delete_icon.set_pixel_size(16);
        let delete_label = gtk4::Label::new(Some(heelonvault_core::tr!("add-edit-delete-button").as_str()));
        delete_content.append(&delete_icon);
        delete_content.append(&delete_label);
        delete_button.set_child(Some(&delete_content));
        delete_button.set_visible(matches!(mode, DialogMode::Edit(_)));

        let refresh_save: Rc<dyn Fn()> = {
            let strength = password_strength_bar.clone();
            let dropdown = type_dropdown.downgrade();
            let btn = save_button.downgrade();
            let password_for_check = password_entry.downgrade();
            let busy = Rc::clone(&operation_busy);
            let lifecycle = lifecycle.clone();
            let initial_secret_snapshot_for_check = Rc::clone(&initial_secret_snapshot);
            let is_edit_mode = matches!(mode, DialogMode::Edit(_));
            let check: Rc<dyn Fn()> = Rc::new(move || {
                let (Some(dropdown), Some(btn), Some(password_for_check)) =
                    (dropdown.upgrade(), btn.upgrade(), password_for_check.upgrade())
                else {
                    return;
                };
                let selected_type = SecretType::from_dropdown_index(dropdown.selected());
                let is_password_type = matches!(selected_type, Some(SecretType::Password));
                let password_text = password_for_check.text();
                let password_raw = password_text.trim().to_string();
                let password_is_filled = !password_raw.is_empty();
                let unchanged_prefilled_password = if is_edit_mode {
                    initial_secret_snapshot_for_check
                        .borrow()
                        .as_ref()
                        .map(|value| value.as_str() == password_text.as_str())
                        .unwrap_or(false)
                } else {
                    false
                };

                let can_save =
                    if is_password_type && password_is_filled && !unchanged_prefilled_password {
                        // Password field is filled: enforce robuste score
                        strength.last_score() >= 4
                    } else if is_password_type && !password_is_filled && is_edit_mode {
                        // In edit mode with empty password: can update other fields
                        true
                    } else if is_password_type && unchanged_prefilled_password && is_edit_mode {
                        // Existing password only displayed: allow updating other fields
                        true
                    } else if is_password_type && !password_is_filled && !is_edit_mode {
                        // In create mode with empty password: cannot save
                        false
                    } else {
                        // Not password type: always allow
                        true
                    };
                btn.set_sensitive(lifecycle.ready() && !busy.get() && can_save);
            });
            check();
            let c = Rc::clone(&check);
            password_entry.connect_text_notify(move |_| c());
            let c = Rc::clone(&check);
            type_dropdown.connect_selected_notify(move |_| c());
            check
        };
        let operation = operation::EditOperation::new(
            operation_busy,
            critical_operations,
            &container,
            &delete_button,
            &save_spinner,
            Rc::clone(&refresh_save),
        );
        let on_loaded: Rc<dyn Fn()> = {
            let lifecycle = lifecycle.clone();
            let form = form_card.downgrade();
            let refresh_save = Rc::clone(&refresh_save);
            Rc::new(move || {
                if !lifecycle.active() {
                    return;
                }
                lifecycle.finish_loading();
                if let Some(form) = form.upgrade() {
                    form.set_sensitive(true);
                }
                refresh_save();
            })
        };

        let title_for_save = title_entry.clone();
        let category_for_save = category_entry.clone();
        let tags_for_save = tags_entry.clone();
        let type_for_save = type_dropdown.clone();
        let username_for_save = username_entry.clone();
        let url_for_save = url_entry.clone();
        let notes_for_save = notes_text.buffer();
        let health_access_for_save = health_access_check.clone();
        let validity_unlimited_for_save = validity_unlimited.clone();
        let validity_days_for_save = validity_days.clone();
        let password_for_save = password_entry.clone();
        let password_panel_for_save = password.clone();
        let loaded_recipe_for_save = Rc::clone(&loaded_recipe);
        let api_token_for_save = api_token_entry.clone();
        let api_provider_for_save = api_provider_entry.clone();
        let ssh_private_for_save = ssh_panel.private_text.clone();
        let ssh_public_for_save = ssh_panel.public_entry.clone();
        let ssh_passphrase_for_save = ssh_panel.passphrase_entry.clone();
        let ssh_panel_for_save = ssh_panel.clone();
        let document_for_save = document_panel.clone();
        let error_for_save = error_label.clone();
        let operation_for_save = operation.clone();
        let secret_for_save = Arc::clone(&secret_service);
        let vault_for_save = Arc::clone(&vault_service);
        let runtime_for_save = runtime_handle.clone();
        let on_saved_for_save = Rc::clone(&on_saved);
        let on_cancel_for_save = Rc::clone(&on_cancel);
        let mode_for_save = mode;
        let admin_master_for_save_seed = Rc::clone(&editor_master_key);
        let initial_secret_snapshot_for_save = Rc::clone(&initial_secret_snapshot);
        let initial_passphrase_for_save = Rc::clone(&initial_passphrase_snapshot);
        let source_vault_for_save = Rc::clone(&source_vault_id_state);
        let selected_target_vault_for_save = Rc::clone(&target_vault_id_state);
        let lifecycle_for_save = lifecycle.clone();
        save_button.connect_clicked(move |_| {
            if !lifecycle_for_save.ready() || operation_for_save.busy.get() {
                return;
            }
            error_for_save.set_visible(false);
            error_for_save.set_text("");
            ssh_panel_for_save.clear_save_error();

            let title = title_for_save.text().trim().to_string();
            if title.is_empty() {
                error_for_save.set_text(heelonvault_core::tr!("add-edit-error-title-required").as_str());
                error_for_save.set_visible(true);
                return;
            }

            let Some(selected_type) = SecretType::from_dropdown_index(type_for_save.selected())
            else {
                warn!(
                    selected_index = type_for_save.selected(),
                    "unexpected secret type dropdown index on save"
                );
                error_for_save.set_text(heelonvault_core::tr!("add-edit-error-save-failed").as_str());
                error_for_save.set_visible(true);
                return;
            };
            if matches!(selected_type, SecretType::Password) {
                if password_panel_for_save.generator.is_open() {
                    error_for_save.set_text(heelonvault_core::tr!("generator-error-preview-pending").as_str());
                    error_for_save.set_visible(true);
                    return;
                }
                let entered = password_for_save.text();
                let unchanged = matches!(mode_for_save, DialogMode::Edit(_))
                    && (entered.is_empty()
                        || initial_secret_snapshot_for_save.borrow().as_ref()
                            .is_some_and(|initial| initial.as_str() == entered.as_str()));
                if unchanged && password_panel_for_save.kind() != password_panel_for_save.loaded_kind.get() {
                    error_for_save.set_text(heelonvault_core::tr!("generator-error-kind-unchanged").as_str());
                    error_for_save.set_visible(true);
                    return;
                }
                if !unchanged && matches!(mode_for_save, DialogMode::Edit(_))
                    && *source_vault_for_save.borrow() != *selected_target_vault_for_save.borrow()
                {
                    error_for_save.set_text(heelonvault_core::tr!("add-edit-error-move-password").as_str());
                    error_for_save.set_visible(true);
                    return;
                }
                if let Err(error) = password_panel_for_save.totp.change() {
                    error_for_save.set_text(heelonvault_core::tr!(totp::error_key(error)).as_str());
                    error_for_save.set_visible(true);
                    return;
                }
            }
            let category = category_for_save.text().trim().to_string();
            let tags_value = tags_for_save.text().trim().to_string();
            let username = username_for_save.text().trim().to_string();
            let url = url_for_save.text().trim().to_string();
            let notes = notes_for_save
                .text(
                    &notes_for_save.start_iter(),
                    &notes_for_save.end_iter(),
                    false,
                )
                .to_string();
            let expires_at = if validity_unlimited_for_save.is_active() {
                None
            } else {
                let days = i64::from(validity_days_for_save.value_as_int());
                if days <= 0 {
                    None
                } else {
                    let ts = OffsetDateTime::now_utc() + Duration::days(days);
                    ts.format(&Rfc3339).ok()
                }
            };
            let metadata_json = {
                let mut metadata = Map::new();
                metadata.insert("category".to_string(), Value::String(category));
                metadata.insert("notes".to_string(), Value::String(notes));
                metadata.insert("login".to_string(), Value::String(username));
                metadata.insert("url".to_string(), Value::String(url));
                metadata.insert(
                    "health_access".to_string(),
                    Value::Bool(health_access_for_save.is_active()),
                );
                metadata.insert(
                    "validity_unlimited".to_string(),
                    Value::Bool(validity_unlimited_for_save.is_active()),
                );
                metadata.insert(
                    "validity_days".to_string(),
                    Value::Number(i64::from(validity_days_for_save.value_as_int()).into()),
                );
                match selected_type {
                    SecretType::ApiToken => {
                        metadata.insert(
                            "provider".to_string(),
                            Value::String(api_provider_for_save.text().trim().to_string()),
                        );
                    }
                    SecretType::SshKey => {
                        metadata.insert(
                            "ssh_public_key".to_string(),
                            Value::String(ssh_public_for_save.text().trim().to_string()),
                        );
                    }
                    SecretType::SecureDocument => {
                        metadata.insert(
                            heelonvault_core::services::document_policy::METADATA_MIME.to_string(),
                            Value::String(document_for_save.mime_entry.text().trim().to_string()),
                        );
                        // Replaced by the imported file description when a new file is chosen.
                        for (key, value) in document_for_save.kept_metadata() {
                            metadata.insert(key, value);
                        }
                    }
                    SecretType::Password => {
                        let entered = password_for_save.text();
                        let password_unchanged = matches!(mode_for_save, DialogMode::Edit(_))
                            && (entered.is_empty()
                                || initial_secret_snapshot_for_save
                                    .borrow()
                                    .as_ref()
                                    .is_some_and(|initial| initial.as_str() == entered.as_str()));
                        for (key, value) in password_panel_for_save.metadata_entries(
                            password_unchanged,
                            loaded_recipe_for_save.borrow().as_ref(),
                        ) {
                            metadata.insert(key, value);
                        }
                    }
                }
                Some(Value::Object(metadata).to_string())
            };

            let selected_target_vault_id = *selected_target_vault_for_save.borrow();

            let mut secret_text = match selected_type {
                SecretType::Password => password_for_save.text().to_string(),
                SecretType::ApiToken => api_token_for_save.text().to_string(),
                SecretType::SshKey => {
                    let buffer = ssh_private_for_save.buffer();
                    buffer
                        .text(&buffer.start_iter(), &buffer.end_iter(), false)
                        .to_string()
                }
                // The file is read and checked on the worker thread.
                SecretType::SecureDocument => String::new(),
            };
            let document_path = if matches!(selected_type, SecretType::SecureDocument) {
                document_for_save.chosen_path()
            } else {
                None
            };
            if matches!(selected_type, SecretType::SecureDocument)
                && document_path.is_none()
                && !document_for_save.has_stored_document()
            {
                error_for_save.set_text(heelonvault_core::tr!("add-edit-error-document-required").as_str());
                error_for_save.set_visible(true);
                return;
            }
            let secret_type = selected_type;

            // A pre-filled value that was not edited keeps the stored ciphertext:
            // the payload stays empty so the update only touches metadata.
            if matches!(mode_for_save, DialogMode::Edit(_))
                && matches!(
                    selected_type,
                    SecretType::Password | SecretType::ApiToken | SecretType::SshKey
                )
                && let Some(initial_value) = initial_secret_snapshot_for_save.borrow().as_ref()
                && secret_text == initial_value.as_str()
            {
                secret_text.clear();
            }

            if matches!(
                mode_for_save,
                DialogMode::Create | DialogMode::CreateInVault(_)
            ) && !matches!(selected_type, SecretType::SecureDocument)
                && secret_text.trim().is_empty()
            {
                error_for_save.set_text(heelonvault_core::tr!("add-edit-error-secret-required").as_str());
                error_for_save.set_visible(true);
                return;
            }

            let Some(pending) = operation_for_save.begin() else {
                return;
            };

            let (sender, receiver) = tokio::sync::oneshot::channel();
            let secret_service_for_task = Arc::clone(&secret_for_save);
            let vault_service_for_task = Arc::clone(&vault_for_save);
            let runtime_for_task = runtime_for_save.clone();
            let admin_master_for_task = admin_master_for_save_seed.borrow().clone();
            let title_for_task = title.clone();
            let title_for_result = title.clone();
            let metadata_for_task = metadata_json.clone();
            let tags_for_task = if tags_value.is_empty() {
                None
            } else {
                Some(tags_value)
            };
            let expires_for_task = expires_at.clone();
            // The SSH passphrase never goes into clear metadata: it is sealed under the
            // vault key on the worker thread (see `ssh_passphrase::apply_change`).
            let passphrase_change = matches!(secret_type, SecretType::SshKey).then(|| {
                let entered = zeroize::Zeroizing::new(ssh_passphrase_for_save.text().to_string());
                match initial_passphrase_for_save.borrow().as_ref() {
                    // Pre-filled: untouched keeps the value, cleared removes it.
                    Some(initial) if initial.as_str() == entered.as_str() => {
                        ssh_passphrase::PassphraseChange::Keep
                    }
                    Some(_) if entered.is_empty() => ssh_passphrase::PassphraseChange::Clear,
                    // Not pre-filled (preference off or none stored): empty keeps it.
                    None if entered.is_empty() => ssh_passphrase::PassphraseChange::Keep,
                    _ => ssh_passphrase::PassphraseChange::Set(entered),
                }
            });
            // The site TOTP is sealed under the vault key on the worker thread too
            // (see `totp_entry::apply_change`); the input was checked above.
            let totp_change = if matches!(secret_type, SecretType::Password) {
                password_panel_for_save.totp.change().ok()
            } else {
                None
            };
            let secret_payload = secret_text.into_bytes();
            let password_changed = matches!(mode_for_save, DialogMode::Edit(_))
                && matches!(secret_type, SecretType::Password) && !secret_payload.is_empty();

            // ── CNIL: build audit detail for update_secret ──────────────
            let audit_detail_for_task = match mode_for_save {
                DialogMode::Edit(_) => {
                    // Built as a JSON object so the title is escaped.
                    let mut detail = Map::new();
                    detail.insert("title".to_string(), Value::String(title.clone()));
                    detail.insert(
                        "password_changed".to_string(),
                        Value::Bool(!secret_payload.is_empty()),
                    );
                    Some(Value::Object(detail).to_string())
                }
                _ => None,
            };
            std::thread::spawn(move || {
                let result = runtime_for_task.block_on(async move {
                    // Check a new or changed SSH key before anything is
                    // written: an entered passphrase is verified, and an
                    // encrypted key requires one.
                    if matches!(secret_type, SecretType::SshKey)
                        && !secret_payload.is_empty()
                        && let Ok(key_text) = std::str::from_utf8(&secret_payload)
                    {
                        ssh_key_verify::check_new_key_save(key_text, &passphrase_change)?;
                    }
                    // Read and check the chosen file first: nothing is written if it is refused.
                    let (metadata_for_task, document_content) = match document_path {
                        Some(path) => {
                            let imported =
                                heelonvault_core::services::document_policy::read_file(&path)?;
                            (
                                document::with_imported_metadata(metadata_for_task, &imported),
                                Some(imported.content),
                            )
                        }
                        None => (metadata_for_task, None),
                    };
                    let target_vault_id = match mode_for_save {
                        DialogMode::CreateInVault(vid) => vid,
                        DialogMode::Create => {
                            if let Some(chosen) = selected_target_vault_id {
                                chosen
                            } else {
                                let vaults = vault_service_for_task
                                    .list_user_vaults(admin_user_id)
                                    .await?;
                                vaults
                                    .into_iter()
                                    .next()
                                    .ok_or_else(|| {
                                        heelonvault_core::errors::AppError::NotFound("vault not found".to_string())
                                    })?
                                    .id
                            }
                        }
                        DialogMode::Edit(secret_id) => {
                            let vaults = vault_service_for_task
                                .list_user_vaults(admin_user_id)
                                .await?;
                            let mut found_vault_id: Option<Uuid> = None;
                            for vault in vaults {
                                let items = secret_service_for_task.list_by_vault(vault.id).await?;
                                if items.into_iter().any(|item| item.id == secret_id) {
                                    found_vault_id = Some(vault.id);
                                    break;
                                }
                            }
                            found_vault_id.ok_or_else(|| {
                                heelonvault_core::errors::AppError::NotFound("secret not found".to_string())
                            })?
                        }
                    };
                    let effective_target_vault_id = if matches!(mode_for_save, DialogMode::Edit(_)) {
                        selected_target_vault_id.unwrap_or(target_vault_id)
                    } else {
                        target_vault_id
                    };

                    // An unchanged SSH key in edit mode: check an entered
                    // passphrase (or its removal) against the stored key,
                    // before any move or write. The vault is re-opened so
                    // access is re-checked.
                    if matches!(secret_type, SecretType::SshKey)
                        && secret_payload.is_empty()
                        && matches!(
                            passphrase_change.as_ref(),
                            Some(ssh_passphrase::PassphraseChange::Set(_))
                                | Some(ssh_passphrase::PassphraseChange::Clear)
                        )
                        && let DialogMode::Edit(secret_id) = mode_for_save
                    {
                        let source_key = vault_service_for_task
                            .open_vault_for_user(
                                admin_user_id,
                                target_vault_id,
                                SecretBox::new(Box::new(admin_master_for_task.to_vec())),
                            )
                            .await?;
                        let stored = secret_service_for_task
                            .get_secret(
                                secret_id,
                                SecretBox::new(Box::new(source_key.expose_secret().clone())),
                            )
                            .await?;
                        let stored_text = match String::from_utf8(
                            stored.secret_value.expose_secret().clone(),
                        ) {
                            Ok(text) => Some(zeroize::Zeroizing::new(text)),
                            Err(error) => {
                                zeroize::Zeroize::zeroize(&mut error.into_bytes());
                                None
                            }
                        };
                        ssh_key_verify::check_stored_key_save(
                            stored_text.as_ref().map(|text| text.as_str()),
                            &passphrase_change,
                        )?;
                    }

                    if let DialogMode::Edit(secret_id) = mode_for_save
                        && effective_target_vault_id != target_vault_id
                    {
                        let source_vault_key = vault_service_for_task
                            .open_vault_for_user(
                                admin_user_id,
                                target_vault_id,
                                SecretBox::new(Box::new(admin_master_for_task.to_vec())),
                            )
                            .await?;
                        let destination_vault_key = vault_service_for_task
                            .open_vault_for_user(
                                admin_user_id,
                                effective_target_vault_id,
                                SecretBox::new(Box::new(admin_master_for_task.to_vec())),
                            )
                            .await?;
                        secret_service_for_task
                            .move_secret(
                                secret_id,
                                effective_target_vault_id,
                                SecretBox::new(Box::new(source_vault_key.expose_secret().clone())),
                                SecretBox::new(Box::new(destination_vault_key.expose_secret().clone())),
                            )
                            .await?;
                    }

                    let access = vault_service_for_task
                        .get_vault_access_for_user(admin_user_id, effective_target_vault_id)
                        .await?
                        .ok_or({
                            heelonvault_core::errors::AppError::Authorization(
                                heelonvault_core::errors::AccessDeniedReason::VaultAccessDenied,
                            )
                        })?;
                    let is_shared = access.vault.owner_user_id != admin_user_id;
                    if matches!(
                        mode_for_save,
                        DialogMode::Create | DialogMode::CreateInVault(_)
                    ) && is_shared
                        && !access.role.can_admin()
                    {
                        return Err(heelonvault_core::errors::AppError::Authorization(
                            heelonvault_core::errors::AccessDeniedReason::VaultSharedCreateDenied,
                        ));
                    }
                    let vault_key = vault_service_for_task
                        .open_vault_for_user(
                            admin_user_id,
                            effective_target_vault_id,
                            SecretBox::new(Box::new(admin_master_for_task.to_vec())),
                        )
                        .await?;

                    // Read after any vault move above, so a kept passphrase or TOTP is the
                    // value sealed under `vault_key` now, not the one loaded with the editor.
                    let current = match (mode_for_save, passphrase_change.is_some() || totp_change.is_some()) {
                        (DialogMode::Edit(secret_id), true) => secret_service_for_task
                            .list_by_vault(effective_target_vault_id)
                            .await?
                            .into_iter()
                            .find(|item| item.id == secret_id)
                            .and_then(|item| item.metadata_json),
                        _ => None,
                    };
                    // Sealed values are bound to the id of their secret and to its vault, so
                    // the id of a new secret is chosen before they are sealed.
                    let secret_id = match mode_for_save {
                        DialogMode::Edit(secret_id) => secret_id,
                        DialogMode::Create | DialogMode::CreateInVault(_) => Uuid::new_v4(),
                    };
                    let sealed_for = SecretRef::new(secret_id, effective_target_vault_id);
                    let metadata_for_task = match passphrase_change {
                        Some(change) => {
                            ssh_passphrase::apply_change(
                                &CryptoServiceImpl::default(),
                                &vault_key,
                                sealed_for,
                                metadata_for_task,
                                current.as_deref(),
                                change,
                            )
                            .await?
                        }
                        None => metadata_for_task,
                    };
                    let metadata_for_task = match totp_change {
                        Some(change) => {
                            totp_entry::apply_change(
                                &CryptoServiceImpl::default(),
                                &vault_key,
                                sealed_for,
                                metadata_for_task,
                                current.as_deref(),
                                change,
                            )
                            .await?
                        }
                        None => metadata_for_task,
                    };

                    match mode_for_save {
                        DialogMode::Create | DialogMode::CreateInVault(_) => {
                            secret_service_for_task
                                .create_secret_with_id(
                                    secret_id,
                                    effective_target_vault_id,
                                    secret_type,
                                    Some(title_for_task),
                                    metadata_for_task,
                                    tags_for_task,
                                    expires_for_task,
                                    match document_content {
                                        Some(content) => content,
                                        None => SecretBox::new(Box::new(secret_payload)),
                                    },
                                    vault_key,
                                )
                                .await
                                .map(|_| ())
                        }
                        DialogMode::Edit(secret_id) => {
                            let secret_to_update = if document_content.is_some() {
                                document_content
                            } else if secret_payload.is_empty() {
                                None
                            } else {
                                Some(SecretBox::new(Box::new(secret_payload)))
                            };
                            secret_service_for_task
                                .update_secret(
                                    secret_id,
                                    Some(title_for_task),
                                    metadata_for_task,
                                    tags_for_task,
                                    expires_for_task,
                                    secret_to_update,
                                    vault_key,
                                    audit_detail_for_task,
                                )
                                .await
                        }
                    }
                });
                let _ = sender.send(result);
            });

            let error_for_result = error_for_save.clone();
            let ssh_panel_for_result = ssh_panel_for_save.clone();
            let on_saved_for_result = Rc::clone(&on_saved_for_save);
            let on_cancel_for_result = Rc::clone(&on_cancel_for_save);
            let lifecycle = lifecycle_for_save.clone();
            glib::MainContext::default().spawn_local(async move {
                let result = pending.wait(receiver).await;
                if !lifecycle.active() {
                    return;
                }
                match result {
                    Ok(Ok(_)) => {
                        lifecycle.mark_saved();
                        on_saved_for_result(title_for_result, password_changed);
                        on_cancel_for_result();
                    }
                    Ok(Err(error)) => {
                        error!(error = %error, "secret save failed");
                        let message = if matches!(error, heelonvault_core::errors::AppError::PasswordReused) {
                            heelonvault_core::tr!("add-edit-error-password-reused")
                        } else if let Some(message) = document::save_error_message(&error) {
                            message
                        } else {
                            heelonvault_core::tr!("add-edit-error-save-failed")
                        };
                        // A refused SSH passphrase is reported under the passphrase entry.
                        if !ssh_panel_for_result.show_save_error(&error) {
                            error_for_result.set_text(&message);
                            error_for_result.set_visible(true);
                        }
                    }
                    Err(_) => {
                        error!("secret save task ended without reporting a result");
                        error_for_result
                            .set_text(heelonvault_core::tr!("add-edit-error-save-failed").as_str());
                        error_for_result.set_visible(true);
                    }
                }
            });
        });

        if let DialogMode::Edit(secret_id_for_export) = mode {
            let operation = operation.clone();
            let panel = document_panel.clone();
            let secret_service = Arc::clone(&secret_service);
            let vault_service = Arc::clone(&vault_service);
            let runtime = runtime_handle.clone();
            let master_key = Rc::clone(&editor_master_key);
            let source_vault = Rc::clone(&source_vault_id_state);
            let title_entry = title_entry.clone();
            let lifecycle = lifecycle.clone();
            document_panel.connect_export(move |destination| {
                if !lifecycle.ready() {
                    return;
                }
                let Some(vault_id) = *source_vault.borrow() else {
                    return;
                };
                let Some(pending) = operation.begin() else {
                    return;
                };
                let receiver = document::export_document(
                    runtime.clone(),
                    Arc::clone(&secret_service),
                    Arc::clone(&vault_service),
                    admin_user_id,
                    master_key.borrow().clone(),
                    vault_id,
                    secret_id_for_export,
                    title_entry.text().to_string(),
                    destination,
                );
                let panel = panel.clone();
                let lifecycle = lifecycle.clone();
                glib::MainContext::default().spawn_local(async move {
                    let result = pending.wait(receiver).await;
                    if !lifecycle.active() {
                        return;
                    }
                    let result = result.unwrap_or(Err(heelonvault_core::errors::AppError::Internal));
                    panel.show_export_result(&result);
                });
            });
        }

        // SSH key pair export (edit mode only), mirroring the document export:
        // the pill opens the pre-filled dialog, and accepting it runs the flow
        // on a worker thread with the vault opened again.
        if let DialogMode::Edit(secret_id_for_ssh_export) = mode {
            ssh_panel.set_export_visible(true);
            let panel = ssh_panel.clone();
            let operation = operation.clone();
            let secret_service = Arc::clone(&secret_service);
            let vault_service = Arc::clone(&vault_service);
            let runtime = runtime_handle.clone();
            let master_key = Rc::clone(&editor_master_key);
            let source_vault = Rc::clone(&source_vault_id_state);
            let title_for_flow = title_entry.clone();
            let lifecycle = lifecycle.clone();
            let on_export: Rc<dyn Fn(std::path::PathBuf, String)> =
                Rc::new(move |directory, file_name| {
                    if !lifecycle.ready() {
                        return;
                    }
                    let Some(vault_id) = *source_vault.borrow() else {
                        return;
                    };
                    let Some(pending) = operation.begin() else {
                        return;
                    };
                    let receiver = ssh_export::export_ssh_keypair(
                        runtime.clone(),
                        Arc::clone(&secret_service),
                        Arc::clone(&vault_service),
                        admin_user_id,
                        master_key.borrow().clone(),
                        vault_id,
                        secret_id_for_ssh_export,
                        title_for_flow.text().to_string(),
                        directory,
                        file_name,
                    );
                    let panel = panel.clone();
                    let lifecycle = lifecycle.clone();
                    glib::MainContext::default().spawn_local(async move {
                        let result = pending.wait(receiver).await;
                        if !lifecycle.active() {
                            return;
                        }
                        let result = result.unwrap_or(Err(
                            ssh_export::SshExportFailure::Vault(
                                heelonvault_core::errors::AppError::Internal,
                            ),
                        ));
                        panel.show_export_result(&result);
                    });
                });
            let panel_for_click = ssh_panel.clone();
            let title_for_click = title_entry.clone();
            ssh_panel.export_button().connect_clicked(move |_| {
                ssh_export::show(
                    &panel_for_click,
                    title_for_click.text().as_ref(),
                    Rc::clone(&on_export),
                );
            });
        }

        if let DialogMode::Edit(secret_id_for_delete) = mode {
            let operation_for_delete = operation;
            let error_for_delete = error_label.clone();
            let secret_for_delete = Arc::clone(&secret_service);
            let runtime_for_delete = runtime_handle.clone();
            let title_for_delete = title_entry.clone();
            let on_deleted_for_delete = Rc::clone(&on_deleted);
            let on_cancel_for_delete = Rc::clone(&on_cancel);
            let lifecycle_for_delete = lifecycle.clone();

            delete_button.connect_clicked(move |_| {
                if !lifecycle_for_delete.ready() {
                    return;
                }
                let Some(pending) = operation_for_delete.begin() else {
                    return;
                };
                error_for_delete.set_visible(false);
                error_for_delete.set_text("");

                let secret_service_for_task = Arc::clone(&secret_for_delete);
                let runtime_for_task = runtime_for_delete.clone();
                let (sender, receiver) = tokio::sync::oneshot::channel();
                std::thread::spawn(move || {
                    let result = runtime_for_task.block_on(async move {
                        secret_service_for_task.soft_delete(secret_id_for_delete).await
                    });
                    let _ = sender.send(result);
                });

                let error_for_result = error_for_delete.clone();
                let on_deleted_for_result = Rc::clone(&on_deleted_for_delete);
                let on_cancel_for_result = Rc::clone(&on_cancel_for_delete);
                let title_for_result = title_for_delete.text().trim().to_string();
                let lifecycle = lifecycle_for_delete.clone();
                glib::MainContext::default().spawn_local(async move {
                    let result = pending.wait(receiver).await;
                    if !lifecycle.active() {
                        return;
                    }
                    match result {
                        Ok(Ok(())) => {
                            lifecycle.mark_saved();
                            on_deleted_for_result(title_for_result);
                            on_cancel_for_result();
                        }
                        Ok(Err(error)) => {
                            error!(error = %error, "secret deletion failed");
                            error_for_result.set_text(
                                heelonvault_core::tr!("add-edit-error-save-failed").as_str(),
                            );
                            error_for_result.set_visible(true);
                        }
                        Err(_) => {
                            error!("secret deletion task ended without reporting a result");
                            error_for_result.set_text(
                                heelonvault_core::tr!("add-edit-error-save-failed").as_str(),
                            );
                            error_for_result.set_visible(true);
                        }
                    }
                });
            });
        }

        button_row.append(&delete_button);
        button_row.append(&cancel_button);
        button_row.append(&save_button);

        let main_split = gtk4::Box::builder()
            .orientation(Orientation::Horizontal)
            .spacing(14)
            .build();
        main_split.add_css_class("add-edit-main-split");
        main_split.set_hexpand(true);
        main_split.set_homogeneous(true);

        let info_block = gtk4::Frame::new(None);
        info_block.add_css_class("dialog-type-frame");
        info_block.add_css_class("add-edit-info-block");
        info_block.set_hexpand(true);

        let info_box = gtk4::Box::builder()
            .orientation(Orientation::Vertical)
            .spacing(12)
            .margin_top(12)
            .margin_bottom(12)
            .margin_start(12)
            .margin_end(12)
            .build();
        info_box.append(&title_row);
        info_box.append(&classification.root);
        info_box.append(&username_row);
        info_box.append(&url_row);
        info_box.append(&notes_label);
        info_box.append(&notes_scrolled);
        info_box.append(&health_access_check);
        info_box.append(&validity_label);
        info_box.append(&validity_box);
        info_block.set_child(Some(&info_box));

        let secret_block = gtk4::Frame::new(None);
        secret_block.add_css_class("dialog-type-frame");
        secret_block.add_css_class("add-edit-secret-block");
        secret_block.set_hexpand(true);

        let secret_box = gtk4::Box::builder()
            .orientation(Orientation::Vertical)
            .spacing(12)
            .margin_top(12)
            .margin_bottom(12)
            .margin_start(12)
            .margin_end(12)
            .build();
        secret_box.append(&vaults_label);
        secret_box.append(&vault_pills_row);
        secret_box.append(&type_label);
        secret_box.append(&type_pill_row);
        secret_box.append(&type_dropdown);
        secret_box.append(&dynamic_stack);
        secret_block.set_child(Some(&secret_box));

        main_split.append(&info_block);
        main_split.append(&secret_block);

        form_box.append(&main_split);
        form_box.append(&error_label);
        form_box.append(&button_row);

        form_card.set_child(Some(&form_box));
        root.append(&header_card);
        root.append(&form_card);
        container.set_child(Some(&root));

        container.add_controller(lifecycle.save_shortcut(&save_button));

        if !matches!(mode, DialogMode::Edit(_)) {
            let runtime_for_vaults = runtime_handle.clone();
            let vault_service_for_vaults = Arc::clone(&vault_service);
            let pills_row_for_vaults = vault_pills_row.clone();
            let vaults_label_for_vaults = vaults_label.clone();
            let target_state_for_vaults = Rc::clone(&target_vault_id_state);
            let choices_for_vaults = Rc::clone(&vault_choices_state);
            let source_for_vaults = Rc::clone(&source_vault_id_state);
            let lifecycle_for_vaults = lifecycle.clone();
            let on_loaded = Rc::clone(&on_loaded);
            let error_for_vaults = error_label.clone();

            let (sender, receiver) = tokio::sync::oneshot::channel();
            std::thread::spawn(move || {
                let result = runtime_for_vaults.block_on(async move {
                    vault_service_for_vaults.list_user_vaults(admin_user_id).await
                });
                let _ = sender.send(result);
            });

            glib::MainContext::default().spawn_local(async move {
                let result = receiver.await;
                if !lifecycle_for_vaults.active() {
                    return;
                }
                match result {
                Ok(Ok(vaults)) => {
                    let choices = vaults
                        .into_iter()
                        .map(|vault| (vault.id, vault.name))
                        .collect::<Vec<(Uuid, String)>>();
                    if let DialogMode::CreateInVault(id) = mode
                        && !choices.iter().any(|(choice, _)| *choice == id)
                    {
                        error!("requested editor vault is unavailable");
                        error_for_vaults.set_text(heelonvault_core::tr!("add-edit-error-load-failed").as_str());
                        error_for_vaults.set_visible(true);
                        return;
                    }
                    *choices_for_vaults.borrow_mut() = choices.clone();

                    if source_for_vaults.borrow().is_none() {
                        *target_state_for_vaults.borrow_mut() = match mode {
                            DialogMode::CreateInVault(id) => Some(id),
                            _ => choices.first().map(|(id, _)| *id),
                        };
                    }

                    while let Some(child) = pills_row_for_vaults.first_child() {
                        pills_row_for_vaults.remove(&child);
                    }

                    let mut group_leader: Option<gtk4::CheckButton> = None;
                    for (vault_id, vault_name) in choices {
                        let pill = gtk4::CheckButton::with_label(vault_name.as_str());
                        pill.add_css_class("add-edit-vault-pill");
                        if let Some(ref leader) = group_leader {
                            pill.set_group(Some(leader));
                        } else {
                            group_leader = Some(pill.clone());
                        }

                        let target_state_for_toggle = Rc::clone(&target_state_for_vaults);
                        pill.connect_toggled(move |btn| {
                            if btn.is_active() {
                                *target_state_for_toggle.borrow_mut() = Some(vault_id);
                            }
                        });

                        if target_state_for_vaults
                            .borrow()
                            .map(|selected| selected == vault_id)
                            .unwrap_or(false)
                        {
                            pill.set_active(true);
                        }

                        pills_row_for_vaults.append(&pill);
                    }

                    let has_choices = !choices_for_vaults.borrow().is_empty();
                    vaults_label_for_vaults.set_visible(has_choices);
                    pills_row_for_vaults.set_visible(has_choices);
                    on_loaded();
                }
                Ok(Err(error)) => {
                    error!(%error, "secret editor vault loading failed");
                    error_for_vaults.set_text(heelonvault_core::tr!("add-edit-error-load-failed").as_str());
                    error_for_vaults.set_visible(true);
                }
                Err(error) => {
                    error!(%error, "secret editor vault load task lost");
                    error_for_vaults.set_text(heelonvault_core::tr!("add-edit-error-load-failed").as_str());
                    error_for_vaults.set_visible(true);
                }
                }
            });
        }


        if let DialogMode::Edit(secret_id) = mode {
            type_dropdown.set_sensitive(false);
            ssh_panel.set_has_stored_key(true);
            Self::setup_for_edit(
                runtime_handle,
                Arc::clone(&secret_service),
                Arc::clone(&vault_service),
                admin_user_id,
                editor_master_key.borrow().to_vec(),
                show_passwords_in_edit,
                secret_id,
                title_entry.clone(),
                category_entry.clone(),
                tags_entry.clone(),
                type_dropdown.clone(),
                password.clone(),
                Rc::clone(&loaded_recipe),
                Rc::clone(&initial_secret_snapshot),
                Rc::clone(&initial_passphrase_snapshot),
                username_entry.clone(),
                url_entry.clone(),
                notes_text.buffer(),
                validity_unlimited.clone(),
                validity_days.clone(),
                api_token_entry.clone(),
                api_provider_entry.clone(),
                ssh_panel.private_text.clone(),
                ssh_panel.public_entry.clone(),
                ssh_panel.passphrase_entry.clone(),
                document_panel.clone(),
                health_access_check.clone(),
                error_label.clone(),
                            Rc::clone(&source_vault_id_state),
                            Rc::clone(&target_vault_id_state),
                            Rc::clone(&vault_choices_state),
                            vaults_label.clone(),
                            vault_pills_row.clone(),
                            lifecycle.clone(),
                            on_loaded,
            );
        }

        AddEditInlineView {
            container,
            state: lifecycle,
            classification,
        }
}
