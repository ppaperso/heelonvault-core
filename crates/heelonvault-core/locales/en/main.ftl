login-button = Unlock vault
login-button-verify = Verify
login-window-title = Sign in
login-hero-title = Unlock your vault
login-hero-subtitle = Local encryption · Online link checks only with your consent
login-banner-suffix = · Secure vault
login-banner-tagline = Your secrets stay with you.
login-banner-note = Unlocked with a vault key wrapped under your master password or recovery phrase.
login-username-label = Username
login-username-hint = Username, display name or email address
login-password-label = Password
login-restore-button = Restore my database
login-totp-back = Back to credentials
login-totp-title = Two-step verification
login-totp-subtitle = Enter the 6-digit code from your authenticator app.
login-back-button = Quit
security-center-title = Security center
security-center-new = New
security-center-subtitle = Understand your risks. Protect what matters.
security-center-refresh = Analyze my vaults
security-center-cancel = Cancel
security-center-more = Show 50 more items
security-center-ready = Security analysis not yet available
security-center-updating = Updating your security analysis in the background…
security-center-scope = Analyze the vaults you can access. No network requests.
security-center-local = Local analysis in progress. You can cancel at any time.
security-center-progress = { $count } items analyzed…
security-center-summary = { $count } items need your attention
security-center-coverage = { $count } items · { $vaults } vaults · { $unavailable } unavailable vaults · { $unreadable } unreadable passwords · { $time }
security-center-composition = Passwords: { $passwords } · passphrases: { $passphrases }
security-center-kinds = Password kind
security-center-kinds-all = All types
security-center-partial = Analysis incomplete. Unavailable data must not be treated as healthy.
security-center-error = Analysis unavailable
security-center-error-detail = Unable to load your vaults. Try again; no healthy result can be inferred.
security-center-no-findings = No findings in this selection. This does not guarantee absence of compromise.
security-center-privacy = Local diagnostics only. Online DNS/TLS checks are available in the editor, with consent for each check. Link reputation is not checked.
security-center-vaults = All accessible vaults
security-center-edit = Open item
security-center-access-error = Unable to open this item. Your session or access rights may have changed.
security-center-correction-help = Change credentials on the external service before updating your vault. Editing the vault alone does not change the remote account.
security-card-all = Items to review
security-card-reused = Reused passwords
security-card-weak = Weak passwords
security-card-expiry = Expiration
security-card-urls = Links to review
security-kind-weak = Weak
security-password-unavailable = Strength unknown
security-kind-reused = Reused
security-kind-expired = Expired
security-kind-expiring = Expiring soon
security-kind-url = Link to review
security-kind-unavailable = Data to review
security-reuse-group = Shared password — review each account
security-finding-weak = Weak password: the shared strength estimator rates it below 3 out of 4.
security-finding-reused = This password is reused by another accessible item. Use a unique password for each account.
security-finding-weak-passphrase = Weak passphrase: the shared strength estimator rates it below 3 out of 4. Make it longer with randomly chosen words rather than common words or a known phrase.
security-finding-reused-passphrase = This passphrase is reused by another accessible item. Use a unique passphrase for each account.
security-finding-expired = This secret has reached its configured expiration date.
security-finding-expiring = This secret expires within 30 days.
security-finding-invalid-expiry = The expiration date cannot be interpreted. Review it in the editor.
security-finding-unreadable = This password could not be analyzed. It is not counted as healthy.
security-finding-metadata = Some item metadata could not be interpreted. Review the item.
security-url-empty = No URL — no link check
security-url-invalid = Invalid URL — enter a complete address including https://
security-url-scheme = Unsupported protocol — only HTTP and HTTPS are assessed
security-url-credentials = Embedded credentials — remove the username/password from this URL
security-url-http = HTTP — this address does not request an encrypted connection
security-url-local = Internal host or IP literal — automatic online checks are disabled
security-url-international = Internationalized domain — review its technical spelling before connecting
security-url-unverified = HTTPS requested — certificate and reputation not verified
security-url-check = Check DNS / TLS…
security-url-network-off = Not checked online. Saving remains available offline.
security-url-reputation-off = Reputation: not checked. HTTPS does not prove a site is trustworthy.
security-url-consent-title = Connect to this domain?
security-url-consent-body = Target: { $origin }. The DNS resolver and destination may observe the domain and your IP address. Only the host is contacted: no page, path, query, secret, cookie or login is sent. Trusted-root TLS validation is used; internal addresses are blocked. Reputation and page existence are not checked. Allow this check only?
security-url-checking = Checking DNS and TLS… (up to 8 seconds)
security-url-result = { $result } · Checked at { $time }
security-url-tls-ok = TLS certificate valid for this host at the time of checking — not a guarantee of site safety
security-url-tls-error = TLS validation failed — the certificate or handshake could not be validated
security-url-blocked = Internal or reserved destination — no connection allowed
security-url-timeout = Check timed out — status unknown
security-url-dns-error = DNS unavailable — status unknown
security-url-connection-error = Service unreachable — status unknown
security-url-check-error = Check unavailable — no conclusion about site safety
url-badge-https = HTTPS
url-badge-http = Unencrypted HTTP
url-badge-invalid = Invalid URL
url-badge-scheme = Unsupported protocol
url-badge-credentials = Credentials in URL
url-badge-local = Internal host
url-badge-international = Internationalized domain
url-badge-unchecked = Not checked
url-badge-checking = Checking…
url-badge-tls-ok = Valid TLS
url-badge-tls-error = TLS failure
url-badge-blocked = Blocked destination
url-badge-unknown = Unknown state
url-check-short = Check
url-details = URL check details
login-language-label = Language
login-language-fr = Français
login-language-en = English
login-greeting-empty = Secure sign in
login-greeting-hello = Hello, { $username }
login-account-created = Account created, please sign in.
login-error-username-required = Enter your identifier (username, display name or email) to continue.
login-error-password-required = Enter your password before signing in.
login-error-invalid-credentials = Invalid credentials. Please wait before trying again.
login-error-internal = An internal error occurred. Please try again.
login-error-unavailable = Sign in is temporarily unavailable. Please wait.
login-error-interrupted = The sign-in attempt was interrupted. Please wait.
login-error-retry-now = You can try again now.
login-error-account-locked = Account temporarily locked. New attempt in { $seconds }s.
login-password-strength-very-strong = Strength: very strong
login-password-strength-strong = Strength: strong
login-password-strength-medium = Strength: medium
login-password-strength-weak = Strength: weak
login-restore-dialog-title = Database recovery
login-restore-description = Restore an encrypted export (.hvb) or an automatic backup (.hvba) with your recovery phrase.
login-restore-file-label = Backup file
login-restore-browse = Browse
login-restore-phrase-label = Recovery phrase (24 words)
login-restore-password-label = New master password
login-restore-confirm-label = Confirm password
login-restore-cancel = Cancel
login-restore-submit = Restore and restart
login-restore-choose-title = Choose a backup
login-restore-choose-accept = Select
login-restore-file-filter = HeelonVault backups (*.hvb, *.hvba)
login-restore-error-file-required = Select a backup to restore.
login-restore-error-file-missing = The selected backup cannot be found.
login-restore-error-phrase-length = The recovery phrase must contain exactly { $count } words.
login-restore-error-confirm-mismatch = The new password confirmation does not match.
login-restore-error-weak-password = Choose at least a strong master password before restoring.
login-restore-error-interrupted = The restore was interrupted before completing.
login-restore-error-invalid-phrase = This recovery phrase is not valid: check each word.
login-restore-error-wrong-phrase = This phrase does not decrypt this file: wrong phrase or altered file.
login-restore-error-not-a-backup = This file is not a HeelonVault backup.
login-restore-error-unsupported-version = This backup uses a format this version cannot read.
login-restore-error-no-account = This backup contains no account.
login-restore-error-multiple-accounts = This backup contains several accounts: resetting the password is only supported for single-account vaults.
login-restore-error-inconsistent = A vault in this backup does not open with the account key. Nothing was changed.
login-restore-error-generic = The restore failed: { $details }
login-restore-success-title = Restore complete
login-restore-success-body = The database was restored with your new password. The application will restart.
login-restore-warning-totp = Two-factor authentication was disabled: turn it back on from your profile.
login-restore-warning-unreadable = { $count } secret(s) in the backup cannot be decrypted.
login-restore-warning-vaults-without-key = { $count } vault(s) without a key were skipped.
profile-status-password-updated-pin-reset = Master key updated. The PIN was disabled: set a new one.
login-restore-error-recovery-key-missing = This backup holds no recovery key for this account: it cannot be reopened with the phrase.
recovery-key-missing-title = Recovery phrase to reattach
recovery-key-missing-body = Your vault is now protected by an account key, but your recovery phrase could not be attached to it. Export the database from your profile: you will be asked for the phrase and recovery will be enabled again.

init-hero-title = Vault Initialization
init-hero-subtitle = First-time setup · Create your administrator account
init-step-label-identity = Step 1 of 2
init-step-label-oath = Step 2 of 2
init-username-label = Administrator username
init-password-label = Master password
init-password-hint = 12 characters and 4 categories, or 14 characters and 3 categories
init-confirm-label = Confirm password
init-next-button = Continue →
init-oath-warning = Write down these 24 words and store them in a safe place. They are required to restore your vault. HeelonVault cannot recover them for you.
init-recovery-key-title = Emergency key (24 words)
init-copy-button = Copy key (clears in 60s)
init-verify-hint = To confirm, enter word #{ $a } and word #{ $b } below.
init-verify-label-a = Word #{ $index }
init-verify-label-b = Word #{ $index }
init-verify-placeholder = Enter the word...
init-confirm-button = Initialize my vault
init-progress-label = Creating account...
init-error-username-empty = Enter a username to continue.
init-error-passwords-mismatch = The two passwords do not match.
init-error-strength = Password is too weak (minimum required strength: Solid).
init-error-word-wrong = The word entered does not match. Check your emergency key.
init-error-already-initialized = Vault is already initialized. Use the sign-in form.

auth-error = Authentication error
    .title = Access denied
    .description = The password or TOTP code is invalid. Please try again.

twofa-badge-disabled = Disabled
twofa-badge-enabled = Enabled

profile-totp-code-empty-error = TOTP code is required to confirm activation.
profile-totp-code-format-error = TOTP code must contain exactly 6 digits.
profile-totp-code-invalid-error = Invalid TOTP code. Check your authenticator app.

login-totp-code-missing-error = TOTP code required. Enter the 6-digit code from your authenticator app.
login-totp-code-invalid-error = Invalid TOTP code. Check your authenticator app.

toast-secret-saved = Secret "{ $name }" saved successfully.
toast-secret-deleted = "{ $name }" was moved to trash.
toast-password-copied = Password copied (cleared in { $seconds } s).
toast-totp-copied = TOTP code copied (valid for { $valid } s, cleared in { $seconds } s).
toast-login-copied = Login copied (cleared in { $seconds } s).
toast-url-opened = Opening browser...
toast-url-opened-login-copied = Browser opened, login copied (cleared in { $seconds } s).

add-edit-window-title-create = New secret
add-edit-window-title-edit = Edit secret
add-edit-header-title-create = Add a secret
add-edit-header-title-edit = Edit secret
add-edit-header-subtitle-create = Select a type, then fill in the related fields.
add-edit-header-subtitle-edit = Update the desired fields. Leave the secret empty to keep the current value.

add-edit-field-category-label = Category
add-edit-field-title-label = Title *
add-edit-field-title-placeholder = Readable secret name
add-edit-field-tags-short = Tags
add-edit-category-input-placeholder = Choose or create…
add-edit-tags-input-placeholder = Add a tag…
add-edit-tags-count = { $count }/{ $max }
add-edit-tags-limit = 5 tags maximum — remove one to add another
add-edit-chip-remove = Remove "{ $value }"
add-edit-classification-help-tooltip = What are the category and tags for?
add-edit-classification-help-category = Category: the main grouping of the secret, one per secret (for example "Work" or "Personal"). Type to pick a category already in use or create one, then press Enter.
add-edit-classification-help-tags = Tags: up to 5 free keywords to refine (for example "prod", "client-a"). Enter, Tab or a comma turns the text into a badge; Backspace removes the last one.
add-edit-classification-help-search = Both help you find secrets in search: category:work or tag:prod. They are independent of the secret type (password, API token…).
add-edit-field-type-label = Secret type
add-edit-type-pill-password = Password
add-edit-type-pill-api-token = API token
add-edit-type-pill-ssh-key = SSH key
add-edit-type-pill-document = Document
add-edit-type-section-password = Password Fields
add-edit-type-section-api-token = API Token Fields
add-edit-type-section-ssh-key = SSH Key Fields
add-edit-type-section-document = Document Fields
add-edit-field-login-label = Username / Login
add-edit-field-login-placeholder = alice@example.com
add-edit-field-url-label = URL
add-edit-field-url-placeholder = https://example.com
add-edit-field-notes-label = Notes
add-edit-field-validity-label = Validity
add-edit-field-validity-unlimited = Unlimited validity
add-edit-current-vault-label = Current vault: { $name }
add-edit-target-vault-label = Target vault: { $name }
add-edit-target-vault-current = Target vault: { $name } (current)
add-edit-change-vault-button = Change vault
add-edit-change-vault-title = Change target vault
add-edit-vaults-label = Vaults
add-edit-vault-badge-current = Current
add-edit-vault-badge-target = Target
add-edit-vaults-empty = No other vault

editor-unsaved = Unsaved changes
editor-discard-title = Discard changes?
editor-discard-body = Changes to this secret have not been saved. Security locking takes priority and discards the draft.
editor-keep-editing = Keep editing
editor-discard = Discard changes
main-list-retry = Retry loading
main-vaults-load-failed = Vault navigation could not be loaded. Refresh to retry.
main-list-pill-loading = Loading…
main-list-pill-failed = List unavailable
main-list-pill-partial = Partial · { $loaded }/{ $total } vaults
main-list-pill-unreadable = { $items ->
    [one] 1 unreadable entry
   *[other] { $items } unreadable entries
}
main-list-pill-global = MultiVault · { $total } vaults
main-filter-count = { $visible }/{ $loaded }
main-filter-count-tooltip = { $visible } entries shown out of { $loaded } loaded
main-filter-chip-search = “{ $query }”
main-filter-chip-remove = Remove this filter
main-filter-clear-all = Clear all
main-list-complete = Vault loaded. Counts refer to loaded entries.
main-list-complete-global = All vaults loaded ({ $loaded }/{ $total }). Counts refer to loaded entries.
main-list-partial = Partial results: { $loaded }/{ $total } vaults loaded; { $failed } vaults unavailable, { $items } entries unreadable. Counts and checks cover loaded entries only.
main-list-partial-empty-title = No entries loaded — incomplete results
main-list-partial-empty-description = Some data could not be read. This does not mean your vaults are empty. Retry loading.
add-edit-button-cancel = Cancel
add-edit-button-save-create = Save
add-edit-button-save-edit = Update

add-edit-error-title-required = Title is required.
add-edit-error-secret-required = Secret is required for this type.
add-edit-error-save-failed = Unable to save the secret right now. Please try again.
add-edit-error-load-failed = Unable to load the secret for editing. Try again shortly.

add-edit-password-label = Password *
add-edit-password-placeholder = Enter a password
add-edit-password-generate = Generate
password-kind-password = Password
password-kind-passphrase = Passphrase
password-kind-passphrase-tooltip = A sequence of random words: long, easy to remember and to type
generator-regenerate = Regenerate
generator-use = Use this value
generator-preview-pending = Preview not applied: use this value or close the generator.
generator-applied-pending = New value ready to save.
generator-error-preview-pending = Use the generated value or close the generator before saving.
generator-error-kind-unchanged = To change the kind, enter or apply a new value.
add-edit-error-password-reused = This value is current or among the previous 10. Choose another.
add-edit-error-move-password = Change the password and move the secret in two separate steps.
toast-password-updated = Password updated in the vault. Remember to change it on the associated site too.
generator-entropy = ≈ { $bits } bits · { $level }
generator-level-very-weak = Very weak
generator-level-weak = Weak
generator-level-medium = Medium (CNIL minimum reached)
generator-level-strong = Strong (ANSSI)
generator-length = Length
generator-length-min-hint = At least { $min } characters with these options (80 bits, CNIL)
generator-no-class = Enable at least one character class.
generator-class-lower = Lowercase (a-z)
generator-class-upper = Uppercase (A-Z)
generator-class-digits = Digits (0-9)
generator-class-symbols = Symbols (!@#…)
generator-exclude-ambiguous = Exclude look-alike characters (l, I, O, 0, 1)
generator-words = Number of words
generator-words-min-hint = At least { $min } words with these options (80 bits, CNIL)
generator-language = Word language
generator-language-en = English
generator-language-fr = French (no accents)
generator-separator = Separator
generator-separator-hyphen = Hyphen (-)
generator-separator-dot = Dot (.)
generator-separator-underscore = Underscore (_)
generator-separator-space = Space
generator-separator-random = Random digit or symbol
generator-capitalization = Capitalization
generator-capitalization-none = None
generator-capitalization-first = First letter
generator-capitalization-random = Random
generator-extra-digits = Extra digits
generator-extra-symbols = Extra symbols
generator-replace-question = Replace the current value with the generated one?
generator-replace-confirm = Replace
generator-replace-cancel = Cancel
add-edit-password-edit-hint = The password field is empty by default for safety. Leave it empty to keep the current value. To display the current value with masked dots and the eye icon, enable the dedicated option in Profile & Security.

add-edit-api-token-label = API token *
add-edit-api-token-placeholder = pk_live_... or equivalent token
add-edit-api-provider-label = Provider
add-edit-api-provider-placeholder = GitHub, Stripe, OpenAI...

add-edit-ssh-private-label = SSH private key *
add-edit-ssh-public-label = SSH public key
add-edit-ssh-public-placeholder = ssh-ed25519 AAAA...
add-edit-ssh-passphrase-label = Passphrase (optional)
add-edit-ssh-passphrase-placeholder = Key protection passphrase
add-edit-totp-label = TOTP code (two-factor authentication, optional)
add-edit-totp-placeholder = otpauth:// link or the site’s secret key
add-edit-totp-hint = Paste the key or otpauth:// link the site shows when you turn on two-factor authentication (the “enter the key manually” link under the QR code).
add-edit-totp-stored = A TOTP code is stored. Leave the field empty to keep it, or paste a new key to replace it.
add-edit-totp-remove = Remove the TOTP
add-edit-totp-error-invalid = Invalid TOTP key: paste the site’s secret key (base32) or its otpauth://totp/ link.
add-edit-totp-error-too-short = TOTP key too short: check that it was copied in full.
add-edit-totp-error-unsupported = Unsupported TOTP parameters (only time-based codes of 6 to 8 digits with SHA-1, SHA-256 or SHA-512 are accepted).
add-edit-totp-error-clock = Invalid system clock: the code cannot be computed.

add-edit-document-file-label = File *
add-edit-document-file-placeholder = Choose a file or paste its path
add-edit-document-browse = Browse…
add-edit-document-mime-label = MIME type
add-edit-document-mime-placeholder = application/pdf
add-edit-document-import-hint = The file is encrypted in the vault ({ $max } MB maximum). Executables, scripts, macro-enabled files, shortcuts and disk images are refused.
add-edit-document-choose-title = Choose a document
add-edit-document-choose-accept = Choose
add-edit-document-choose-cancel = Cancel
add-edit-document-ready = “{ $name }” ({ $size }) will be encrypted in the vault when you save.
add-edit-document-ready-replace = “{ $name }” ({ $size }) will replace the encrypted document when you save.
add-edit-document-stored = Encrypted document: { $name } ({ $size }). Choose another file to replace it.
add-edit-document-stored-legacy = Older entry: only the file path is stored. Choose the file to encrypt it in the vault.
add-edit-document-export = Export…
add-edit-document-export-title = Export the document
add-edit-document-export-accept = Export
add-edit-document-export-done = Document exported. The exported file is no longer encrypted: delete it after use.
add-edit-document-export-failed = Unable to export the document.
add-edit-document-error-empty = This file is empty.
add-edit-document-error-too-large = This file exceeds the { $max } MB size limit.
add-edit-document-error-not-a-file = This path does not name a file.
add-edit-document-error-invalid-name = This file name contains characters that are not allowed.
add-edit-document-error-blocked-type = This file type is refused for your safety (executable, script, macro, shortcut or disk image).
add-edit-document-error-executable = This file contains a program or a script: it is refused for your safety.
add-edit-document-error-unreadable = Unable to read this file. Check the path and access rights.
add-edit-error-document-required = Choose the file to encrypt in the vault.
document-size-bytes = { $value } B
document-size-kib = { $whole }.{ $tenth } KiB
document-size-mib = { $whole }.{ $tenth } MiB

common-ok = OK
common-cancel = Cancel

main-connected-label = Connected: { $name }
main-last-logins-tooltip = Recent sign-ins
main-admin-badge = Admin
main-admin-badge-tooltip = Administrator account: use caution with sensitive operations.
main-last-logins-title = Recent sign-ins
main-new-secret = New secret
main-new-secret-tooltip = Create a secret (Ctrl+N)
main-new-secret-read-only = This shared vault is read-only for you: only a vault administrator can add secrets to it.
main-trash-nav = Trash
main-audit-title = Security audit
main-audit-all = All
main-audit-weak = Weak passwords
main-audit-duplicates = Duplicates
main-categories-title = Types
main-category-all = All types
main-category-passwords = Passwords
main-category-passphrases = Passphrases
main-category-api-tokens = API tokens
main-category-ssh-keys = SSH keys
main-category-documents = Secure documents
main-account-title = Account
main-profile-security = Profile & Security
main-search-placeholder = Search this vault
main-search-placeholder-all = Search all vaults
main-search-keyboard-tooltip = Ctrl+F (Cmd+F on macOS): select the search text. Enter: go to the first result. Arrow keys move the cursor within the text.
main-status-total-tooltip = Total number of secrets in this vault
main-status-noncompliant-tooltip = Non-compliant secrets: weak or duplicated
main-status-incomplete-tooltip = Number of incomplete secrets (no stored value, or missing login/URL for passwords)
main-status-never-used-tooltip = Number of secrets never used (usage count is 0)
main-sort-usage-tooltip = Sort by copy count (most copied first)
main-sort-title-tooltip = Sort by title
main-sort-risk-tooltip = Sort by risk
main-view-grid-tooltip = Card view
main-view-list-tooltip = List view
main-copy-failed = Could not copy the password.
main-copy-totp-failed = Could not copy the TOTP code.
main-reveal-totp-failed = Could not show the TOTP code.
main-copy-session-locked = Session locked: sign in again to copy.
main-stack-grid = Grid
main-stack-empty = Empty
main-stack-secrets = Secrets
main-stack-editor = Create/Edit
main-filtered-empty-title = No secrets found
main-filtered-empty-description = Adjust your search or filters.
main-empty-title = No secrets yet
main-empty-description = This vault has no secrets yet. Create the first one below or with Ctrl+N.
main-empty-create = Create a secret
main-session-locked-title = Session locked
main-session-locked-description = Sign in again to restore access to secrets.
main-secrets-loading-title = Loading secrets...
main-secrets-loading-description = Please wait.
main-strength-strong = Strong
main-strength-weak = Weak

login-history-loading = Loading...
login-history-empty = No recent sign-ins
login-history-unavailable = History unavailable (loading failed).
login-history-date-fr = { $day } { $month } { $year } - { $hour }h{ $minute }
login-history-date-en = { $month } { $day }, { $year } - { $hour }:{ $minute }
month-1 = January
month-2 = February
month-3 = March
month-4 = April
month-5 = May
month-6 = June
month-7 = July
month-8 = August
month-9 = September
month-10 = October
month-11 = November
month-12 = December

trash-title = Trash
trash-subtitle = Secrets deleted from your vaults stay here until you restore them or delete them permanently.
trash-empty-button = Empty trash
trash-count = { $count ->
    [one] 1 secret in the trash
   *[other] { $count } secrets in the trash
}
trash-loading = Loading the trash…
trash-empty-title = The trash is empty
trash-empty-description = Secrets you delete land here. You can restore them until they are deleted permanently.
trash-unavailable-title = Trash unavailable
trash-unavailable-copy = The trash cannot be loaded right now.
trash-retry = Try again
trash-secret-fallback-title = Untitled secret
trash-deleted-at = Deleted on { $date }
trash-restore-button = Restore
trash-restore-tooltip = Put this secret back in its vault
trash-delete-tooltip = Delete permanently
trash-delete-heading = Delete "{ $name }" permanently?
trash-delete-body = This secret will be erased irreversibly and can no longer be restored.
trash-delete-confirm = Delete permanently
trash-empty-heading = Empty the trash?
trash-empty-body = { $count ->
    [one] The secret in the trash will be erased irreversibly.
   *[other] The { $count } secrets in the trash will be erased irreversibly.
}
trash-empty-confirm = Empty trash
trash-dialog-cancel = Cancel
trash-toast-restored = "{ $name }" was restored.
trash-toast-deleted = "{ $name }" was deleted permanently.
trash-toast-emptied = { $count ->
    [one] The trash was emptied (1 secret deleted).
   *[other] The trash was emptied ({ $count } secrets deleted).
}
trash-toast-failed = The operation did not complete. Try again.
toast-trash-open = Show trash

profile-view-title = Profile & Security
profile-section-info = Account
profile-section-info-subtitle = Your sign-in username cannot be changed.
profile-field-username = Sign-in username
profile-field-display-name = Display name
profile-field-email = Email address
profile-field-current-password-email-change = Current password (required to change the email address)
profile-save = Save
profile-section-password-change = Master password
profile-section-password-change-subtitle = Protects access to all your vaults
profile-field-current-password = Current password
profile-field-new-password = New password
profile-field-confirm-new-password = Confirm new password
profile-rotate-button = Change password
profile-rotate-button-tooltip = Checks the current password, then replaces the master password. Your vaults stay accessible.
profile-section-security-prefs = Session
profile-auto-lock-title = Automatic lock
profile-auto-lock-1 = After 1 minute
profile-auto-lock-5 = After 5 minutes
profile-auto-lock-10 = 10 min
profile-auto-lock-15 = 15 min
profile-auto-lock-30 = After 30 minutes
profile-auto-lock-never = Never
profile-auto-lock-never-warning-title = Turn off automatic lock?
profile-auto-lock-never-warning-body = Choosing "never" disables automatic lock. This setting is non-compliant and significantly increases the risk of data theft or exposure if you leave your screen unattended.
profile-show-edit-passwords-title = Show the current secret in the editor
profile-show-edit-passwords-hint = The field is pre-filled with the current value when the editor opens (passwords and their TOTP code, API tokens, SSH private keys).
profile-section-2fa-title = Two-factor authentication (TOTP)
profile-2fa-disabled-copy = 2FA is not enabled. Enable it to require a TOTP code at sign-in.
profile-2fa-activate = Enable
profile-2fa-setup-copy = Scan the QR code, then enter a 6-digit TOTP code to confirm activation.
profile-2fa-secret-base32 = Base32 secret
profile-2fa-code = TOTP code (6 digits)
profile-2fa-confirm = Confirm
profile-2fa-cancel = Cancel
profile-2fa-enabled-copy = 2FA is enabled. Sign-in will require a TOTP code after password verification.
profile-2fa-disable = Disable
profile-2fa-disable-confirm = Confirm disable
profile-2fa-stack-disabled = Disabled
profile-2fa-stack-setup = Setup
profile-2fa-stack-enabled = Enabled
profile-section-data = Data
profile-export-title = Encrypted backup (.hvb)
profile-export-subtitle = Full export, protected by your recovery phrase
profile-export-button = Export…
profile-import-title = Import from a CSV file
profile-import-subtitle = Expected columns: name, url, username, password, notes
profile-import-button = Import…

profile-status-load-failed = Profile loading is temporarily unavailable.
profile-status-lock-delay-updating = Updating auto-lock delay...
profile-status-lock-delay-warning = Warning: auto-lock disabled (non-compliant, high data exposure risk).
profile-status-lock-delay-updated = Auto-lock delay updated.
profile-status-lock-delay-failed = Unable to update the auto-lock delay.
profile-status-show-passwords-updating = Updating display preference...
profile-status-show-passwords-updated = Password display preference updated.
profile-status-show-passwords-failed = Unable to update this preference.
profile-status-saving = Saving changes...
profile-status-saved = Profile updated.
profile-status-save-failed = Profile update failed.
profile-status-password-fields-required = All password fields are required to update the master key.
profile-status-password-confirm-mismatch = Confirmation does not match the new password.
profile-status-password-updating = Updating master key...
profile-status-password-updated = Master key updated.
profile-status-password-failed = Password change failed.
profile-status-twofa-profile-missing-start = Profile not loaded: unable to start 2FA setup.
profile-status-twofa-ready = 2FA setup is ready. Scan the QR code, then confirm with a TOTP code.
profile-status-twofa-prepare-failed = Unable to prepare 2FA setup.
profile-status-twofa-cancelled = 2FA activation cancelled.
profile-status-twofa-profile-missing-finish = Profile not loaded: unable to complete 2FA activation.
profile-status-twofa-none-pending = No 2FA setup is currently pending.
profile-status-twofa-enabling = Enabling 2FA...
profile-status-twofa-enabled = 2FA enabled successfully.
profile-status-twofa-enable-failed = Unable to enable 2FA. Check the information and try again.
profile-status-twofa-interrupted = 2FA operation was interrupted. Try again.
profile-status-twofa-verify-failed = Unable to verify the TOTP code. Try again.
profile-status-twofa-disabling = Disabling 2FA...
profile-status-twofa-disabled = 2FA disabled.
profile-status-twofa-disable-failed = Unable to disable 2FA.
twofa-error-invalid-clock = Invalid TOTP code. Check your device clock and try again.
twofa-error-invalid-setup = Invalid 2FA setup. Restart activation and try again.
twofa-error-storage = Local storage error during the 2FA operation. Try again in a few seconds.
twofa-error-crypto = Unable to secure the 2FA secret locally. Try again.

profile-export-chooser-title = Export encrypted database
profile-export-accept = Export
profile-export-invalid-destination = Invalid destination.
profile-export-invalid-path = Invalid path.
profile-export-recovery-key-failed = Unable to generate the Recovery Key.
profile-export-success-title = .hvb export
profile-export-success-body = Export completed. Record your Recovery Key:

    { $key }
profile-export-failed = .hvb export failed.
profile-export-success-detail =
    Backup written and verified.

    File: { $path }
    Database size: { $size } bytes

    Keep your Recovery Key safe: without it this backup cannot be restored.
profile-export-verifier-unavailable = Unable to read the Recovery Key fingerprint for this account.
profile-export-reentry-title = Confirm your Recovery Key
profile-export-reentry-body = Type the 24 words you saved when this vault was created.
profile-export-reentry-helper = Words are separated by spaces and are not case sensitive. HeelonVault never stores them in clear text.
profile-export-reentry-counter = { $count } / 24 words
profile-export-reentry-confirm = Verify and export
profile-export-reentry-mismatch = Those words do not match this vault's Recovery Key. The export was cancelled.
profile-export-provision-title = No Recovery Key on this vault
profile-export-provision-body =
    This vault has no Recovery Key fingerprint, so the export cannot be tied to an existing key.

    A new Recovery Key will be generated. Any key you may have kept from before becomes void and will not restore future backups.
profile-export-provision-confirm = Generate a new key
profile-export-provision-failed = Unable to generate and store a new Recovery Key.
profile-import-chooser-title = Import CSV data
profile-import-accept = Import
profile-import-invalid-file = Invalid CSV file.
profile-import-invalid-path = Invalid CSV path.
profile-import-session-locked = Session is locked. Sign in again.
profile-import-success-body = CSV import completed: { $count } secrets.
profile-import-failed = CSV import failed.
profile-import-preview-title = Import preview
profile-import-preview-file = File: { $file }
profile-import-preview-detected = Detected secrets: { $count }
profile-import-preview-ready = Importable secrets: { $count }
profile-import-preview-confirm = Continue with the import?
profile-import-vault-label = Target vault:
profile-import-progress-title = Import in progress
profile-import-progress-file = File: { $file }
profile-import-progress-preparing = Preparing import...
profile-import-progress-processing = Processing: { $title }
profile-import-progress-default = Importing secrets...
profile-import-progress-stats = Processed { $processed }/{ $total } • Imported { $imported } • Failed { $failed }
profile-import-progress-completed = Import completed
profile-import-progress-summary = Imported { $imported } secrets • { $failed } failed
profile-import-result-title = Import complete
profile-import-result-subtitle = Source file: { $file }
profile-import-result-summary = { $imported } imported • { $failed } failed • { $duration }
profile-import-result-stat-total = Total rows
profile-import-result-stat-imported = Imported
profile-import-result-stat-failed = Failed
profile-import-result-reject-report = Reject report generated at: { $path }
profile-import-result-details-title = Items to review
profile-import-result-no-failures = No rows need review.
profile-import-summary-body = CSV import completed.

    Detected: { $total }
    Imported: { $imported }
    Failed: { $failed }
profile-import-summary-followup = Manual follow-up:
profile-import-summary-item = Row { $row }: { $title } — { $reason }
profile-import-summary-more = ... and { $count } more
profile-import-error-body = CSV import failed:

    { $error }

profile-language-title = Interface language
profile-language-subtitle = Applied immediately to the whole interface
language-option-fr = French
language-option-en = English
main-list-unavailable-title = List unavailable
main-list-unavailable-description = Unable to load secrets right now. Please try again shortly.
main-panic-tooltip = Emergency shutdown - Wipes sensitive data and closes the application
main-panic-label = Emergency
main-help-tooltip = Online documentation
clipboard-indicator-idle = No secret exposed by HeelonVault
clipboard-indicator-decrypting = Decrypting a secret for copy…
clipboard-indicator-password = Password in the clipboard — cleared in { $seconds } s
clipboard-indicator-login = Login in the clipboard — cleared in { $seconds } s
clipboard-indicator-recovery = Recovery phrase in the clipboard — cleared in { $seconds } s
clipboard-indicator-totp = TOTP code in the clipboard — cleared in { $seconds } s
clipboard-indicator-clear-hint = Click to clear it now.
main-panic-title = Emergency shutdown
main-panic-body = Sensitive structures (keys, SecretBox) will be released by the operating system when the process terminates.

    This action is irreversible.
main-panic-cancel = Cancel
main-panic-confirm = Wipe and quit
secret-card-duplicate-badge = Duplicate
secret-card-chip-search = Search { $query }
secret-card-chip-more = +{ $count }
secret-card-usage-tooltip = { $count ->
    [0] Never copied
    [one] Copied once
   *[other] Copied { $count } times
}
secret-card-health-badge = Health
secret-card-incomplete-badge = Incomplete
secret-card-shared-badge = Shared
secret-card-copy-password-tooltip = Copy password
secret-card-copy-totp-tooltip = Copy the TOTP code
totp-ticker-tooltip = TOTP code — new code in { $seconds } s
totp-ticker-reveal-tooltip = Show the TOTP code
totp-ticker-copy-tooltip = Copy the TOTP code
secret-card-copy-login-tooltip = Copy login
secret-card-open-url-tooltip = Open in browser

profile-window-title = My profile
profile-section-security = Security
profile-mkchange-title = Master key change
profile-mkchange-description = Secure Argon2id derivation • Do not close this window
profile-mkchange-step-verify = Verify current password
profile-mkchange-step-derive = Derive the new key (Argon2id)
profile-mkchange-step-store = Securely store in the database
profile-status-current-password-invalid = Invalid current password.
profile-status-email-conflict = This email address is already in use.
profile-export-recovery-invalid = Invalid Recovery Key: 24 words expected.
profile-export-recovery-dialog-title = Recovery Key - record it now
profile-export-recovery-dialog-body = Store this recovery phrase safely before starting the export.
profile-export-recovery-dialog-helper = Save your key using Copy, Print, or Save (TXT).
profile-export-recovery-confirm = I've recorded it
profile-export-admin-required-title = Admin rights required
profile-export-admin-required-body = Only an admin user can export the database.
profile-section-protection = Sign-in and protection
profile-section-preferences = Preferences
profile-section-2fa-subtitle = A one-time code on top of the password
profile-auto-lock-subtitle = Locks the session after a period of inactivity
profile-auto-lock-never-confirm = Turn off
profile-password-policy = At least { $min } characters. Spaces are part of the password. After the change, an active PIN must be set up again.
profile-status-password-too-short = The new password must contain at least { $min } characters.
profile-language-save-failed = The language could not be saved. Please try again.
profile-role-admin = Administrator
profile-role-user = User
profile-protection-title = Account protection: { $count } of 3
profile-protection-2fa = Two-factor authentication
profile-protection-pin = PIN code
profile-protection-auto-lock = Automatic lock
profile-protection-hint-complete = The protections offered by HeelonVault are active on this device.
profile-protection-hint-missing = Turn on the missing protections below.

main-my-vaults-title = My vaults
main-create-vault-button = New vault
main-create-vault-window-title = Create a vault
main-create-vault-name-placeholder = Vault name (e.g. work)
main-create-vault-create = Create
main-create-vault-error-empty-name = Please enter a vault name.
main-create-vault-error-session-locked = Session is locked. Please sign in again.
main-delete-vault-tooltip = Delete this vault
main-delete-vault-confirm-title = Delete vault
main-delete-vault-confirm-body = Do you really want to delete vault "{ $name }"? This action will also remove all secrets inside it.
main-delete-vault-confirm-cta = Delete
main-delete-vault-error-title = Vault deletion failed
main-shared-with-me-title = Shared with me
main-vault-shared-tooltip = Shared vault
main-add-shared-denied-title = Add denied
main-add-shared-denied-body = You must be an admin of this shared vault to add a secret.
main-view-back = Back


profile-export-copy = Copy
profile-export-print = Print
profile-export-save-txt = Save (TXT)
profile-export-clipboard-unavailable = Clipboard unavailable.
profile-export-copied = Recovery Key copied (cleared in 60 s).
profile-export-print-header = HeelonVault - Recovery Key
profile-export-print-date = Date
profile-export-print-failed = Unable to start printing.
profile-export-save-key-title = Save the Recovery Key (TXT)
profile-export-save-key-accept = Save
profile-export-save-key-invalid-file = Invalid TXT file.
profile-export-save-key-invalid-path = Invalid TXT path.
profile-export-save-key-saved = Recovery Key saved as TXT.
profile-export-save-key-failed = Failed to save the TXT file.


## Search help
main-search-scope-vault = This vault
main-search-scope-vault-tooltip = Search the selected vault
main-search-scope-all = All vaults
main-search-scope-all-tooltip = Search every vault you can access
main-search-everywhere = Search all vaults
main-search-help-tooltip = Search help
main-search-help-title = Search help
main-search-help-no-prefix-title = Without field prefix
main-search-help-no-prefix-body = Searches: title, type, login, email, URL, notes, category, tags, vault name
main-search-help-prefix-title = With field:value prefix
main-search-help-fields = title/name · login/user · email/mail · url/site · notes · category/cat · tag/tags · type · vault/coffre
main-search-help-examples = e.g.: login:alice · vault:perso · title:gmail · url:google
main-search-help-fuzzy = ≈ Fuzzy matching active — 1 typo tolerated
main-search-help-close = Close
main-vault-drag-tooltip = Drag to reorder vaults

## PIN Quick-Unlock
pin-unlock-title = Quick unlock
pin-unlock-prompt = Enter your PIN to unlock your session.
pin-unlock-entry-placeholder = PIN (4–8 digits)
pin-unlock-button = Unlock
pin-use-master-password = Use master password
pin-quit-application = Quit application
pin-error-empty = Please enter your PIN.
pin-error-wrong = Wrong PIN. { $remaining } attempt(s) remaining.
pin-error-wrong-last = Wrong PIN. Last attempt — the session will lock after this.
pin-setup-title = Quick-unlock PIN
pin-setup-description = Set a short PIN to quickly unlock your session after auto-lock. The PIN wraps your master key in memory — it is never stored on disk.
pin-setup-length-hint = PIN must be { $min }–{ $max } digits only.
pin-setup-entry-placeholder = New PIN (4–8 digits)
pin-setup-confirm-placeholder = Confirm PIN
pin-setup-save = Save PIN
pin-setup-disable = Disable PIN
pin-setup-error-mismatch = PINs do not match.
pin-setup-error-internal = Failed to set PIN
pin-status-active = PIN active
pin-status-inactive = No PIN
pin-tooltip-secure = PIN-secured session — Expires in { $remaining }
profile-pin-title = Unlock PIN
profile-pin-hint = Unlocks the session without typing the master password again
profile-pin-configure = Configure…



login-error-generic = Error: { $error }

## Signed audit reports and window closing
main-close-busy-title = Operation in progress
main-close-busy-body = A data operation is in progress. Wait for it to finish before closing the window.
add-edit-operation-in-progress = Wait for the current operation to finish before opening another editor.
    { $path }
    Opening password: heelonvault
vault-share-role-read = Read
vault-share-role-write = Write
vault-share-role-admin = Admin

## Password strength meter
password-hint-too-short = Too short — at least 12 characters ({ $count } entered)
password-hint-missing-categories = { $count ->
    [one] Add 1 missing character category
    *[other] Add { $count } missing character categories
    }
password-hint-for-solid = 12 characters + 4 categories, or 14 + 3 categories, for "Strong"
password-hint-for-robust = Add 1 category or go up to 15 characters for "Very strong"
password-hint-score-good = Good — avoid predictable sequences
password-hint-score-medium = Fair — add more variety
password-hint-score-solid = Strong
password-hint-score-robust = Very strong — ANSSI compliant
password-hint-words = { $count ->
    [one] 1 word
   *[other] { $count } words
}
password-feedback-too-short = Too short
password-feedback-similar = Too close to a known word
password-feedback-repeats = Avoid repetitions
password-feedback-sequence = Avoid predictable sequences
password-feedback-common = Password too common
password-feedback-add-symbols = Add symbols and digits
password-feedback-generic = Avoid predictable words and patterns

## Secret list, editor, CSV import, PIN badge
main-no-vault-selected-title = No vault selected
main-no-vault-selected-description = Select a vault in the sidebar to show its secrets.
main-vault-unavailable-title = Vault unavailable
main-vault-unavailable-description = The selected vault is no longer accessible. Select another one.
add-edit-health-access = Health data access
add-edit-delete-tooltip = Delete this secret
add-edit-delete-button = Delete
profile-import-preview-error = Cannot read the CSV preview:
    { $error }
profile-import-default-file-name = CSV file
profile-import-preflight = Pre-check: { $ready } ready, { $review } to review
pin-status-critical = PIN · { $minutes } min

## Secret types (list, trash, search)
secret-type-password = Password
secret-type-passphrase = Passphrase
secret-type-api-token = API token
secret-type-ssh-key = SSH key
secret-type-secure-document = Secure document
updates-title = Application updates
updates-description = Stay informed. You decide when to download and install.
updates-automatic = Check automatically
updates-privacy = Once a day at startup, contact GitHub to check the latest public release. GitHub receives your IP address, but no vault, account or license data. This setting applies to your user account on this computer, not to your HeelonVault account.
updates-idle = Ready to check
updates-checking = Checking for updates…
updates-current = You are up to date
updates-available = Version { $version } is available
updates-unavailable = Verification unavailable. Check your connection and try again.
updates-storage-error = Settings could not be saved or read. Check access to the configuration folder and try again.
updates-installed = Installed version: { $version }
updates-check = Check now
updates-releases = Release notes
updates-consent-title = Keep HeelonVault up to date, on your terms
updates-enable = Enable checks
updates-not-now = Not now
updates-banner-body = Discover the release notes and downloads on the official GitHub page. Nothing is installed automatically.
updates-download = Explore release
updates-check-hint = Check GitHub now, even when automatic checks are disabled.
updates-later = Later

# Automatic backups
auto-backup-toast-success = Automatic backup done and verified.
auto-backup-toast-partial = Local backup done; the mirror folder could not be reached (NAS not mounted?).
auto-backup-toast-failed = The automatic backup failed; your previous backups are kept.
auto-backup-toast-last-partial = The last automatic backup could not be copied to the mirror folder.
auto-backup-toast-last-failed = The last automatic backup failed; your previous backups are kept.
main-backups-nav = Backups
backups-title = Backups
backups-subtitle = Encrypted automatic backups, verified, then copied to your mirror folders.
backups-now = Back up now
backups-running = Backup in progress…
backups-status-up-to-date = Backups up to date
backups-status-disabled = Automatic backups turned off
backups-status-never = No backup yet
backups-status-overdue = Last backup is too old
backups-status-mirror = Last copy to the mirror folder was missed
backups-status-failed = The last backup failed
backups-last-success = Last verified backup: { $date }
backups-no-success = No verified backup yet.
backups-pill-failed = Failed
backups-pill-mirror = Mirror
backups-pill-overdue = Overdue
backups-destinations-title = Destinations
backups-destinations-description = Each backup is first written and verified locally, then copied to the mirror folders. HeelonVault never creates a mirror folder: when it is missing (NAS not mounted), the copy waits for the next backup.
backups-local-title = Local folder
backups-open-folder = Open
backups-mirror-add-title = Add a mirror folder
backups-mirror-add-subtitle = For example an existing folder on your NAS (/mnt/…).
backups-mirror-add = Choose…
backups-mirror-choose-title = Choose a mirror folder
backups-mirror-remove = Remove this mirror folder
backups-mirror-checking = Checking…
backups-mirror-ready = Available
backups-mirror-missing = Missing: share not mounted?
backups-mirror-not-directory = This path is not a folder
backups-mirror-unreachable = Unreachable
backups-schedule-title = Schedule
backups-schedule-daily = Daily, at unlock
backups-schedule-close = On close, when changed
backups-retention-title = Retention
backups-retention-value = { $daily } daily · { $weekly } weekly · { $monthly } monthly, per destination
backups-health-title = Database health
backups-health-empty = Available after the first backup.
backups-health-integrity = Integrity
backups-health-references = References
backups-health-content = Content
backups-health-content-value = { $secrets ->
        [one] { $secrets } entry
       *[other] { $secrets } entries
    } · { $vaults ->
        [one] { $vaults } vault
       *[other] { $vaults } vaults
    } · { $users ->
        [one] { $users } account
       *[other] { $users } accounts
    }
backups-health-size = Size
backups-health-size-value = { $database } (journal { $wal })
backups-health-schema = Schema version
backups-ok = OK
backups-integrity-issues = Problems found: { $count }
backups-references-issues = Dangling references: { $count }
backups-restore-test-title = Restore test
backups-restore-test-subtitle = Decrypts the latest backup into a temporary copy, checks it, then deletes it. The live database is not touched.
backups-restore-test = Test
backups-restore-test-ok = Restore verified: { $secrets } entries readable in the backup of { $date }.
backups-restore-test-failed = Restore test failed.
backups-restore-test-none = No local backup to test.
backups-history-title = History
backups-history-empty = No backup yet.
backups-history-mirrors = mirrors { $copied }/{ $total }
backups-history-no-mirror = local only
backups-trigger-unlock = Unlock
backups-trigger-close = Close
backups-trigger-manual = Manual
backups-trigger-password-change = Password change
backups-outcome-success = Succeeded
backups-outcome-partial = Local only
backups-outcome-failed = Failed
backups-outcome-damaged = Damaged database: backup refused
backups-settings-save-failed = Backup settings could not be saved.
backups-schedule-description = Backups run in the background without interrupting you. With no trigger, only manual backups remain.
backups-schedule-daily-subtitle = When the last backup is older than 24 h.
backups-schedule-close-subtitle = At logout, window close or lock, when the content changed.
