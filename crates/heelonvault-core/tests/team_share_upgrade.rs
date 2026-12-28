//! Upgrade from a database written by a 3.x Premium build, which may hold teams and vault
//! shares granted through a team. The team feature is gone: such shares must grant no access,
//! must not break listing or opening the owner's own vaults, and must stay untouched on disk.

mod support;

use std::sync::Arc;

use heelonvault_core::errors::{AccessDeniedReason, AppError};
use heelonvault_core::models::UserRole;
use heelonvault_core::repositories::secret_repository::SqlxSecretRepository;
use heelonvault_core::repositories::user_repository::{SqlxUserRepository, UserRepository};
use heelonvault_core::repositories::vault_repository::SqlxVaultRepository;
use heelonvault_core::services::aad::AadContext;
use heelonvault_core::services::audit_log_service::NoOpAuditLogService;
use heelonvault_core::services::secret_service::{SecretService, SecretServiceImpl};
use heelonvault_core::services::vault_service::{VaultService, VaultServiceImpl};
use secrecy::{ExposeSecret, SecretBox};
use sqlx::SqlitePool;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// Synthetic test value, not a real secret.
const OWNER_SECRET: &[u8] = b"synthetic-owner-entry";

/// Writes a team, its membership and a team-granted share the way 3.x Premium did.
async fn insert_legacy_team_share(
    pool: &SqlitePool,
    vault_id: Uuid,
    recipient: Uuid,
    envelope: SecretBox<Vec<u8>>,
) -> anyhow::Result<Uuid> {
    let team_id = Uuid::new_v4();
    sqlx::query("INSERT INTO teams (id, name, created_by) VALUES (?1, ?2, NULL)")
        .bind(team_id.to_string())
        .bind(format!("team-{team_id}"))
        .execute(pool)
        .await?;
    sqlx::query("INSERT INTO team_members (team_id, user_id, role) VALUES (?1, ?2, 'member')")
        .bind(team_id.to_string())
        .bind(recipient.to_string())
        .execute(pool)
        .await?;
    sqlx::query(
        "INSERT INTO vault_key_shares (vault_id, user_id, key_envelope, granted_via_team, role)
         VALUES (?1, ?2, ?3, ?4, 'admin')",
    )
    .bind(vault_id.to_string())
    .bind(recipient.to_string())
    .bind(envelope.expose_secret().clone())
    .bind(team_id.to_string())
    .execute(pool)
    .await?;
    Ok(team_id)
}

async fn count(pool: &SqlitePool, table: &str) -> anyhow::Result<i64> {
    let query = format!("SELECT count(*) FROM {table}");
    Ok(sqlx::query_scalar(sqlx::AssertSqlSafe(query))
        .fetch_one(pool)
        .await?)
}

#[test]
fn legacy_team_shares_grant_nothing_and_keep_owned_vaults_readable() -> TestResult {
    tokio::runtime::Runtime::new()?.block_on(async {
        let account = support::bootstrap_account().await?;
        let pool = account.pool.clone();
        let owner = account.user_id;

        // The owner's own vault and entry.
        let owned_key = [3_u8; 32];
        let owned = support::create_vault(&pool, owner, &account.account_key, &owned_key).await?;
        let (entry_id, _) = support::insert_secret(&pool, owned, &owned_key, OWNER_SECRET).await?;

        // A second account, whose vault was shared with the owner through a team, and which
        // received the owner's vault through a team.
        let other = Uuid::new_v4();
        let other_master = [5_u8; 32];
        let other_vault_key = [6_u8; 32];
        SqlxUserRepository::new(pool.clone())
            .create_user_db(other, "other", &UserRole::User)
            .await?;
        let foreign = support::create_vault(&pool, other, &other_master, &other_vault_key).await?;
        insert_legacy_team_share(
            &pool,
            foreign,
            owner,
            support::encrypt_with(
                &account.account_key,
                &other_vault_key,
                &AadContext::vault_key_share(foreign, owner),
            )
            .await?,
        )
        .await?;
        insert_legacy_team_share(
            &pool,
            owned,
            other,
            support::encrypt_with(
                &other_master,
                &owned_key,
                &AadContext::vault_key_share(owned, other),
            )
            .await?,
        )
        .await?;

        let vaults = VaultServiceImpl::new(
            SqlxVaultRepository::new(pool.clone()),
            SqlxVaultRepository::new(pool.clone()),
            SqlxUserRepository::new(pool.clone()),
            Arc::new(NoOpAuditLogService),
            support::fast_crypto(),
        );
        let secrets = SecretServiceImpl::new(
            SqlxSecretRepository::new(pool.clone()),
            support::fast_crypto(),
            Arc::new(NoOpAuditLogService),
        );

        // Listing succeeds and shows only the owned vault.
        let listed: Vec<Uuid> = vaults
            .list_user_vaults(owner)
            .await?
            .iter()
            .map(|vault| vault.id)
            .collect();
        assert_eq!(listed, vec![owned]);
        assert!(vaults.list_shared_vaults(owner).await?.is_empty());
        assert!(vaults.list_shared_vault_access(owner).await?.is_empty());
        assert!(!vaults.is_vault_shared_with_others(owner, owned).await?);

        // The owner still decrypts their entry with their account key.
        let vault_key = vaults
            .open_vault_for_user(
                owner,
                owned,
                SecretBox::new(Box::new(account.account_key.clone())),
            )
            .await?;
        let entry = secrets.get_secret(entry_id, vault_key).await?;
        assert_eq!(entry.secret_value.expose_secret().as_slice(), OWNER_SECRET);

        // A team share opens nothing, in either direction.
        for (requester, vault, key) in [
            (owner, foreign, account.account_key.clone()),
            (other, owned, other_master.to_vec()),
        ] {
            let denied = vaults
                .open_vault_for_user(requester, vault, SecretBox::new(Box::new(key)))
                .await;
            assert!(
                matches!(
                    denied,
                    Err(AppError::Authorization(
                        AccessDeniedReason::VaultAccessDenied
                    ))
                ),
                "a team share must not open a vault: {denied:?}"
            );
        }

        // Nothing was deleted: the rows stay as written by 3.x.
        assert_eq!(count(&pool, "teams").await?, 2);
        assert_eq!(count(&pool, "team_members").await?, 2);
        assert_eq!(count(&pool, "vault_key_shares").await?, 2);

        // Reopening the same file re-runs the migrator (as at every start-up) without change.
        pool.close().await;
        let reopened = support::open_pool(&account.db_path).await?;
        assert_eq!(count(&reopened, "vault_key_shares").await?, 2);
        Ok(())
    })
}
