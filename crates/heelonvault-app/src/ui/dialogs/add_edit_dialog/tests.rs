use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gtk4::prelude::*;
use secrecy::ExposeSecret;
use tokio::runtime::Runtime;
use uuid::Uuid;

use super::{AddEditDialog, DialogMode};
use heelonvault_core::models::SecretType;
use heelonvault_core::services::aad::SecretRef;
use heelonvault_core::services::ssh_passphrase;
use heelonvault_core::services::totp_entry;
use heelonvault_core::services::{secret_service::SecretService, vault_service::VaultService};

fn find(widget: &gtk4::Widget, class: &str) -> Option<gtk4::Widget> {
    if widget.has_css_class(class) {
        return Some(widget.clone());
    }
    let mut child = widget.first_child();
    while let Some(current) = child {
        if let Some(found) = find(&current, class) {
            return Some(found);
        }
        child = current.next_sibling();
    }
    None
}

fn visible_type_pills(pill_row: &gtk4::Widget) -> usize {
    let mut count = 0;
    let mut child = pill_row.first_child();
    while let Some(current) = child {
        if current.has_css_class("add-edit-type-pill") && current.is_visible() {
            count += 1;
        }
        child = current.next_sibling();
    }
    count
}

fn wait_until(complete: impl Fn() -> bool) -> Result<(), Box<dyn std::error::Error>> {
    let deadline = Instant::now() + Duration::from_secs(5);
    while !complete() {
        if Instant::now() >= deadline {
            return Err("editor operation did not complete".into());
        }
        gtk4::glib::MainContext::default().iteration(false);
        std::thread::sleep(Duration::from_millis(5));
    }
    Ok(())
}

pub(crate) fn native_inline_scenario<TSecret, TVault>(
    runtime: &Runtime,
    secrets: Arc<TSecret>,
    vaults: Arc<TVault>,
    user_id: Uuid,
    secret_id: Uuid,
) -> Result<(), Box<dyn std::error::Error>>
where
    TSecret: SecretService + Send + Sync + 'static,
    TVault: VaultService + Send + Sync + 'static,
{
    let second_vault = runtime.block_on(vaults.create_vault(
        user_id,
        "Second editor test vault",
        secrecy::SecretBox::new(Box::new(vec![1; 32])),
    ))?;
    let saved = Rc::new(Cell::new(false));
    let saved_callback = Rc::clone(&saved);
    let editor = AddEditDialog::build_inline(
        runtime.handle().clone(),
        Arc::clone(&secrets),
        Arc::clone(&vaults),
        user_id,
        vec![1; 32],
        false,
        DialogMode::Edit(secret_id),
        Rc::new(Cell::new(false)),
        Rc::new(Cell::new(0)),
        || {},
        move |_, changed| saved_callback.set(changed),
        |_| {},
    );
    wait_until(|| editor.state.ready())?;
    let root = editor.container.upcast_ref::<gtk4::Widget>();
    // Edit mode: the type is immutable — the pill row is insensitive and only the
    // pill of the loaded type stays visible.
    let pill_row = find(root, "add-edit-type-pill-row").ok_or("missing type pill row")?;
    assert!(
        !pill_row.is_sensitive(),
        "type pills are disabled in edit mode"
    );
    assert_eq!(
        visible_type_pills(&pill_row),
        1,
        "only the loaded type's pill stays visible in edit mode"
    );
    let kind = find(root, "password-kind-passphrase")
        .and_then(|widget| widget.downcast::<gtk4::ToggleButton>().ok())
        .ok_or("missing passphrase selector")?;
    let generate = find(root, "password-generator-toggle")
        .and_then(|widget| widget.downcast::<gtk4::ToggleButton>().ok())
        .ok_or("missing generator")?;
    let use_value = find(root, "password-generator-use")
        .and_then(|widget| widget.downcast::<gtk4::Button>().ok())
        .ok_or("missing use button")?;
    let entry = find(root, "password-value-entry")
        .and_then(|widget| widget.downcast::<gtk4::PasswordEntry>().ok())
        .ok_or("missing password entry")?;
    let save = find(root, "primary-pill")
        .and_then(|widget| widget.downcast::<gtk4::Button>().ok())
        .ok_or("missing save button")?;
    let error = find(root, "form-error")
        .and_then(|widget| widget.downcast::<gtk4::Label>().ok())
        .ok_or("missing error label")?;
    kind.set_active(true);
    save.emit_clicked();
    assert_eq!(
        error.label().as_str(),
        heelonvault_core::tr!("generator-error-kind-unchanged")
    );
    generate.set_active(true);
    save.emit_clicked();
    assert_eq!(
        error.label().as_str(),
        heelonvault_core::tr!("generator-error-preview-pending")
    );
    assert!(entry.text().is_empty());
    generate.set_active(false);
    assert!(entry.text().is_empty());
    generate.set_active(true);
    use_value.emit_clicked();
    let generated = entry.text().to_string();
    assert!(!generated.is_empty());
    assert!(!generate.is_active());
    save.emit_clicked();
    wait_until(|| saved.get())?;
    editor.state.discard();

    let reopened = AddEditDialog::build_inline(
        runtime.handle().clone(),
        Arc::clone(&secrets),
        Arc::clone(&vaults),
        user_id,
        vec![1; 32],
        true,
        DialogMode::Edit(secret_id),
        Rc::new(Cell::new(false)),
        Rc::new(Cell::new(0)),
        || {},
        |_, _| {},
        |_| {},
    );
    wait_until(|| reopened.state.ready())?;
    let root = reopened.container.upcast_ref::<gtk4::Widget>();
    let entry = find(root, "password-value-entry")
        .and_then(|widget| widget.downcast::<gtk4::PasswordEntry>().ok())
        .ok_or("missing reopened password")?;
    let kind = find(root, "password-kind-passphrase")
        .and_then(|widget| widget.downcast::<gtk4::ToggleButton>().ok())
        .ok_or("missing reopened passphrase selector")?;
    assert_eq!(entry.text().as_str(), generated);
    assert!(kind.is_active());
    reopened.state.discard();

    // ── Current-value pre-fill for API tokens and SSH keys ────────────
    // With the preference on, the editor decrypts the stored value and routes
    // it to the panel of the loaded type; with it off the field stays empty.
    // Saving without edits must keep the stored ciphertext (empty payload).
    let field_text = |widget: &gtk4::Widget| -> Result<String, Box<dyn std::error::Error>> {
        if let Some(entry) = widget.downcast_ref::<gtk4::PasswordEntry>() {
            Ok(entry.text().to_string())
        } else if let Some(view) = widget.downcast_ref::<gtk4::TextView>() {
            let buffer = view.buffer();
            Ok(buffer
                .text(&buffer.start_iter(), &buffer.end_iter(), false)
                .to_string())
        } else {
            Err("unexpected secret field widget".into())
        }
    };
    let vault_key = runtime.block_on(vaults.open_vault_for_user(
        user_id,
        second_vault.id,
        secrecy::SecretBox::new(Box::new(vec![1; 32])),
    ))?;
    let token_value = "api-token-prefill-value-2026";
    let token = runtime.block_on(secrets.create_secret(
        second_vault.id,
        SecretType::ApiToken,
        Some("Prefill token".to_string()),
        None,
        None,
        None,
        secrecy::SecretBox::new(Box::new(token_value.as_bytes().to_vec())),
        secrecy::SecretBox::new(Box::new(vault_key.expose_secret().clone())),
    ))?;
    let ssh_value =
        "-----BEGIN OPENSSH PRIVATE KEY-----\nprefill-test-key\n-----END OPENSSH PRIVATE KEY-----";
    let ssh = runtime.block_on(secrets.create_secret(
        second_vault.id,
        SecretType::SshKey,
        Some("Prefill SSH key".to_string()),
        None,
        None,
        None,
        secrecy::SecretBox::new(Box::new(ssh_value.as_bytes().to_vec())),
        secrecy::SecretBox::new(Box::new(vault_key.expose_secret().clone())),
    ))?;
    for (secret_id, class, expected) in [
        (token.id, "api-token-value-entry", token_value),
        (ssh.id, "dialog-ssh-private-key-text", ssh_value),
    ] {
        let hidden = AddEditDialog::build_inline(
            runtime.handle().clone(),
            Arc::clone(&secrets),
            Arc::clone(&vaults),
            user_id,
            vec![1; 32],
            false,
            DialogMode::Edit(secret_id),
            Rc::new(Cell::new(false)),
            Rc::new(Cell::new(0)),
            || {},
            |_, _| {},
            |_| {},
        );
        wait_until(|| hidden.state.ready())?;
        let root = hidden.container.upcast_ref::<gtk4::Widget>();
        let field = find(root, class).ok_or("missing secret field")?;
        assert!(
            field_text(&field)?.is_empty(),
            "preference off keeps the secret field empty"
        );
        hidden.state.discard();

        let blob_before = runtime
            .block_on(secrets.list_by_vault(second_vault.id))?
            .into_iter()
            .find(|item| item.id == secret_id)
            .ok_or("missing prefill secret")?
            .secret_blob
            .expose_secret()
            .clone();
        let saved = Rc::new(Cell::new(false));
        let saved_callback = Rc::clone(&saved);
        let editor = AddEditDialog::build_inline(
            runtime.handle().clone(),
            Arc::clone(&secrets),
            Arc::clone(&vaults),
            user_id,
            vec![1; 32],
            true,
            DialogMode::Edit(secret_id),
            Rc::new(Cell::new(false)),
            Rc::new(Cell::new(0)),
            || {},
            move |_, _| saved_callback.set(true),
            |_| {},
        );
        wait_until(|| editor.state.ready())?;
        let root = editor.container.upcast_ref::<gtk4::Widget>();
        let field = find(root, class).ok_or("missing secret field")?;
        assert_eq!(
            field_text(&field)?,
            expected,
            "preference on pre-fills the current value"
        );
        assert!(
            !editor.state.dirty(),
            "the pre-filled value is the clean baseline"
        );
        let save = find(root, "primary-pill")
            .and_then(|widget| widget.downcast::<gtk4::Button>().ok())
            .ok_or("missing save button")?;
        assert!(save.is_sensitive());
        save.emit_clicked();
        wait_until(|| saved.get())?;
        let blob_after = runtime
            .block_on(secrets.list_by_vault(second_vault.id))?
            .into_iter()
            .find(|item| item.id == secret_id)
            .ok_or("missing prefill secret")?
            .secret_blob
            .expose_secret()
            .clone();
        assert_eq!(
            blob_before, blob_after,
            "an unchanged save keeps the stored ciphertext"
        );
        editor.state.discard();
    }

    // ── SSH key passphrase: sealed, never in clear metadata (#154) ────
    // Opened only when the preference is on; an untouched save keeps the sealed value;
    // a passphrase typed with the preference off is sealed under the vault key.
    let crypto = heelonvault_core::services::crypto_service::CryptoServiceImpl::default();
    let stored_metadata = |id: Uuid| -> Result<String, Box<dyn std::error::Error>> {
        Ok(runtime
            .block_on(secrets.list_by_vault(second_vault.id))?
            .into_iter()
            .find(|item| item.id == id)
            .and_then(|item| item.metadata_json)
            .ok_or("missing SSH metadata")?)
    };
    // A sealed value is bound to the id of its secret, chosen first.
    let ssh_id = Uuid::new_v4();
    let sealed_metadata = runtime.block_on(ssh_passphrase::apply_change(
        &crypto,
        &vault_key,
        SecretRef::new(ssh_id, second_vault.id),
        Some(r#"{"ssh_public_key":"pub"}"#.to_string()),
        None,
        ssh_passphrase::PassphraseChange::Set(zeroize::Zeroizing::new(
            "ssh-passphrase-prefill-2026".to_string(),
        )),
    ))?;
    let ssh_with_passphrase = runtime.block_on(secrets.create_secret_with_id(
        ssh_id,
        second_vault.id,
        SecretType::SshKey,
        Some("Prefill SSH passphrase".to_string()),
        sealed_metadata,
        None,
        None,
        secrecy::SecretBox::new(Box::new(ssh_value.as_bytes().to_vec())),
        secrecy::SecretBox::new(Box::new(vault_key.expose_secret().clone())),
    ))?;
    for (show, typed, expected_field, expected_stored) in [
        (
            true,
            None,
            "ssh-passphrase-prefill-2026",
            "ssh-passphrase-prefill-2026",
        ),
        (
            false,
            Some("ssh-passphrase-typed-2026"),
            "",
            "ssh-passphrase-typed-2026",
        ),
        (false, None, "", "ssh-passphrase-typed-2026"),
    ] {
        let before = stored_metadata(ssh_with_passphrase.id)?;
        let saved = Rc::new(Cell::new(false));
        let saved_callback = Rc::clone(&saved);
        let editor = AddEditDialog::build_inline(
            runtime.handle().clone(),
            Arc::clone(&secrets),
            Arc::clone(&vaults),
            user_id,
            vec![1; 32],
            show,
            DialogMode::Edit(ssh_with_passphrase.id),
            Rc::new(Cell::new(false)),
            Rc::new(Cell::new(0)),
            || {},
            move |_, _| saved_callback.set(true),
            |_| {},
        );
        wait_until(|| editor.state.ready())?;
        let root = editor.container.upcast_ref::<gtk4::Widget>();
        let passphrase = find(root, "dialog-ssh-passphrase-entry")
            .and_then(|widget| widget.downcast::<gtk4::PasswordEntry>().ok())
            .ok_or("missing masked SSH passphrase entry")?;
        assert_eq!(
            passphrase.text().as_str(),
            expected_field,
            "the passphrase is shown only with the preference on (show: {show})"
        );
        if let Some(typed) = typed {
            passphrase.set_text(typed);
        }
        let save = find(root, "primary-pill")
            .and_then(|widget| widget.downcast::<gtk4::Button>().ok())
            .ok_or("missing save button")?;
        save.emit_clicked();
        wait_until(|| saved.get())?;
        let after = stored_metadata(ssh_with_passphrase.id)?;
        assert!(
            !after.contains(r#""ssh_passphrase""#) && !after.contains(expected_stored),
            "no clear passphrase in stored metadata"
        );
        let opened = runtime.block_on(ssh_passphrase::open_from_metadata(
            &crypto,
            &vault_key,
            SecretRef::new(ssh_id, second_vault.id),
            Some(&after),
        ))?;
        assert_eq!(opened.as_deref().map(String::as_str), Some(expected_stored));
        if typed.is_none() {
            let sealed = |raw: &str| -> Option<String> {
                serde_json::from_str::<serde_json::Value>(raw)
                    .ok()?
                    .get(ssh_passphrase::SEALED_METADATA_KEY)?
                    .as_str()
                    .map(str::to_string)
            };
            assert_eq!(
                sealed(&before),
                sealed(&after),
                "an untouched passphrase keeps its sealed value"
            );
        }
        editor.state.discard();
    }

    // ── Site TOTP: sealed, pre-filled only with the preference on (#159) ──
    // Synthetic RFC 4226 test keys, never a real account's.
    const TOTP_KEY: &str = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";
    const TOTP_TYPED: &str = "JBSWY3DPEHPK3PXP";
    let totp_id = Uuid::new_v4();
    let totp_metadata = runtime.block_on(totp_entry::apply_change(
        &crypto,
        &vault_key,
        SecretRef::new(totp_id, second_vault.id),
        Some(r#"{"login":"alice","url":"https://example.test"}"#.to_string()),
        None,
        totp_entry::TotpChange::Set(totp_entry::TotpConfig::parse(TOTP_KEY)?),
    ))?;
    let with_totp = runtime.block_on(secrets.create_secret_with_id(
        totp_id,
        second_vault.id,
        SecretType::Password,
        Some("Prefill TOTP".to_string()),
        totp_metadata,
        None,
        None,
        secrecy::SecretBox::new(Box::new(b"Editor-Totp-Password-2026".to_vec())),
        secrecy::SecretBox::new(Box::new(vault_key.expose_secret().clone())),
    ))?;
    let code_of = |key: &str| -> Result<String, Box<dyn std::error::Error>> {
        Ok(totp_entry::TotpConfig::parse(key)?
            .code_at(59)
            .code()
            .to_string())
    };
    let stored_code = |raw: &str| -> Result<Option<String>, Box<dyn std::error::Error>> {
        Ok(runtime
            .block_on(totp_entry::open_from_metadata(
                &crypto,
                &vault_key,
                SecretRef::new(totp_id, second_vault.id),
                Some(raw),
            ))?
            .map(|config| config.code_at(59).code().to_string()))
    };
    // (preference on, typed text, remove check, field shown, expected stored key)
    for (show, typed, remove, expected_field, expected) in [
        (true, None, false, TOTP_KEY, Some(TOTP_KEY)),
        (false, Some(TOTP_TYPED), false, "", Some(TOTP_TYPED)),
        (false, None, false, "", Some(TOTP_TYPED)),
        (false, None, true, "", None),
    ] {
        let saved = Rc::new(Cell::new(false));
        let saved_callback = Rc::clone(&saved);
        let editor = AddEditDialog::build_inline(
            runtime.handle().clone(),
            Arc::clone(&secrets),
            Arc::clone(&vaults),
            user_id,
            vec![1; 32],
            show,
            DialogMode::Edit(with_totp.id),
            Rc::new(Cell::new(false)),
            Rc::new(Cell::new(0)),
            || {},
            move |_, _| saved_callback.set(true),
            |_| {},
        );
        wait_until(|| editor.state.ready())?;
        let root = editor.container.upcast_ref::<gtk4::Widget>();
        let field = find(root, "dialog-totp-entry")
            .and_then(|widget| widget.downcast::<gtk4::PasswordEntry>().ok())
            .ok_or("missing masked TOTP entry")?;
        assert_eq!(field.text().as_str(), expected_field, "show: {show}");
        let save = find(root, "primary-pill")
            .and_then(|widget| widget.downcast::<gtk4::Button>().ok())
            .ok_or("missing save button")?;
        if let Some(typed) = typed {
            // Refused input: nothing is saved, the error is shown.
            field.set_text("not a TOTP key !");
            save.emit_clicked();
            let error = find(root, "form-error")
                .and_then(|widget| widget.downcast::<gtk4::Label>().ok())
                .ok_or("missing error label")?;
            assert!(error.is_visible() && !saved.get());
            field.set_text(typed);
        }
        if remove {
            let check = find(root, "dialog-totp-remove")
                .and_then(|widget| widget.downcast::<gtk4::CheckButton>().ok())
                .ok_or("missing remove check")?;
            assert!(check.is_visible() || check.parent().is_some_and(|row| row.is_visible()));
            check.set_active(true);
        }
        save.emit_clicked();
        wait_until(|| saved.get())?;
        let after = stored_metadata(with_totp.id)?;
        assert!(after.contains("alice"), "other metadata is kept");
        assert!(!after.contains(TOTP_KEY) && !after.contains(TOTP_TYPED));
        assert_eq!(
            stored_code(&after)?,
            expected.map(code_of).transpose()?,
            "show: {show}, typed: {typed:?}, remove: {remove}"
        );
        editor.state.discard();
    }

    for mode in [
        DialogMode::Create,
        DialogMode::CreateInVault(second_vault.id),
        DialogMode::CreateInVault(Uuid::new_v4()),
    ] {
        let editor = AddEditDialog::build_inline(
            runtime.handle().clone(),
            Arc::clone(&secrets),
            Arc::clone(&vaults),
            user_id,
            vec![1; 32],
            false,
            mode,
            Rc::new(Cell::new(false)),
            Rc::new(Cell::new(0)),
            || {},
            |_, _| {},
            |_| {},
        );
        let root = editor.container.upcast_ref::<gtk4::Widget>();
        let error = find(root, "form-error").ok_or("missing load error")?;
        wait_until(|| editor.state.ready() || error.is_visible())?;
        if matches!(mode, DialogMode::CreateInVault(id) if id != second_vault.id) {
            assert!(
                !editor.state.ready(),
                "unavailable target must not fall back to another vault"
            );
            assert!(error.is_visible());
        } else {
            assert!(editor.state.ready());
            assert!(!editor.state.dirty());
            let pill_row = find(root, "add-edit-type-pill-row").ok_or("missing type pill row")?;
            assert!(
                pill_row.is_sensitive(),
                "create mode allows choosing the type"
            );
            assert_eq!(
                visible_type_pills(&pill_row),
                4,
                "create mode offers all four types"
            );
            if matches!(mode, DialogMode::CreateInVault(_)) {
                let pills =
                    find(root, "add-edit-vault-pills-row").ok_or("missing vault choices")?;
                let mut child = pills.first_child();
                let mut selected = None;
                while let Some(pill) = child {
                    if let Some(check) = pill.downcast_ref::<gtk4::CheckButton>()
                        && check.is_active()
                    {
                        selected = check.label();
                    }
                    child = pill.next_sibling();
                }
                assert_eq!(selected.as_deref(), Some(second_vault.name.as_str()));
            }
        }
        editor.state.discard();
    }
    for (key, invalidate) in [(2, false), (1, false), (1, true)] {
        let busy = Rc::new(Cell::new(false));
        let critical = Rc::new(Cell::new(0));
        let saved = Rc::new(Cell::new(0));
        let cancelled = Rc::new(Cell::new(0));
        let on_saved = Rc::clone(&saved);
        let on_cancel = Rc::clone(&cancelled);
        let editor = AddEditDialog::build_inline(
            runtime.handle().clone(),
            Arc::clone(&secrets),
            Arc::clone(&vaults),
            user_id,
            vec![key; 32],
            false,
            DialogMode::Edit(secret_id),
            Rc::clone(&busy),
            Rc::clone(&critical),
            move || on_cancel.set(on_cancel.get() + 1),
            move |_, _| on_saved.set(on_saved.get() + 1),
            |_| {},
        );
        assert!(!editor.state.ready());
        let root = editor.container.upcast_ref::<gtk4::Widget>();
        let title = find(root, "dialog-title-entry")
            .and_then(|widget| widget.downcast::<gtk4::Entry>().ok())
            .ok_or("missing title input")?;
        let save = find(root, "primary-pill")
            .and_then(|widget| widget.downcast::<gtk4::Button>().ok())
            .ok_or("missing save button")?;
        assert!(!save.is_sensitive(), "initial loading disables saving");
        wait_until(|| editor.state.ready())?;
        assert!(
            !editor.state.dirty(),
            "loaded fields are the clean baseline"
        );
        assert!(save.is_sensitive());
        title.set_text(if invalidate {
            "late save"
        } else {
            "edited title"
        });
        assert!(editor.state.dirty());
        save.emit_clicked();
        assert!(busy.get());
        assert_eq!(critical.get(), 1);
        save.emit_clicked();
        assert_eq!(critical.get(), 1, "duplicate saves share the same guard");
        if invalidate {
            editor.state.discard();
        }
        wait_until(|| !busy.get())?;
        assert_eq!(critical.get(), 0);
        if invalidate {
            assert_eq!(saved.get(), 0);
            assert_eq!(cancelled.get(), 0, "late completion cannot navigate");
            assert!(title.text().is_empty());
            assert!(!editor.state.ready());
        } else if key == 2 {
            assert_eq!(saved.get(), 0);
            assert_eq!(cancelled.get(), 0);
            assert!(editor.state.dirty(), "a failed save retains the draft");
            assert!(save.is_sensitive(), "a failed save permits retry");
            assert!(find(root, "form-error").is_some_and(|label| label.is_visible()));
        } else {
            assert_eq!(saved.get(), 1);
            assert_eq!(cancelled.get(), 1);
            assert!(
                !editor.state.dirty(),
                "successful save clears dirty state first"
            );
        }
        editor.state.discard();
    }
    let editor = AddEditDialog::build_inline(
        runtime.handle().clone(),
        secrets,
        vaults,
        user_id,
        vec![1; 32],
        true,
        DialogMode::Edit(secret_id),
        Rc::new(Cell::new(false)),
        Rc::new(Cell::new(0)),
        || {},
        |_, _| {},
        |_| {},
    );
    editor.state.discard();
    let until = Instant::now() + Duration::from_millis(300);
    while Instant::now() < until {
        gtk4::glib::MainContext::default().iteration(false);
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(
        !editor.state.ready(),
        "late initial load cannot repopulate a locked editor"
    );
    let title = find(editor.container.upcast_ref(), "dialog-title-entry")
        .and_then(|widget| widget.downcast::<gtk4::Entry>().ok())
        .ok_or("missing invalidated title")?;
    assert!(title.text().is_empty());
    Ok(())
}
