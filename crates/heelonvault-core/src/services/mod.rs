pub mod access_control;
pub mod account_key;
pub mod admin_service;
pub mod audit_log_service;
pub mod audit_service;
pub mod auth_policy_service;
pub mod auth_service;
pub mod auto_backup;
pub mod backup_application_service;
pub mod backup_service;
pub mod crypto_service;
pub mod document_policy;
pub mod import_service;
pub mod ip_rate_limit_service;
pub mod local_time_zone;
pub mod login_history_service;
pub mod password_generator;
pub mod password_service;
pub mod pin_cache_service;
pub mod recovery_service;
pub mod rekey_service;
pub(crate) mod sealed_field;
pub mod secret_service;
pub mod security_center;
pub mod ssh_key_file;
pub mod ssh_key_verify;
pub mod ssh_passphrase;
pub mod totp_entry;
pub mod totp_service;
pub mod user_service;
pub mod vault_service;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum ServiceError {
    #[error("service error placeholder")]
    Placeholder,
}
