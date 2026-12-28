use crate::errors::AppError;
use crate::models::{AccessibleVault, BlobStorage, Vault, VaultAccessKind, VaultShareRole};
use crate::repositories::secret_repository::MetadataReplacement;
use crate::services::aad::BOUND_BLOB_MAGIC;
use crate::services::vault_service::VaultKeyEnvelopeRepository;
use crate::utils::sqlx_helpers::sqlx_bind_secret;
use secrecy::SecretBox;
use sqlx::{Row, SqlitePool};
use uuid::Uuid;

#[derive(Debug)]
pub struct VaultEnvelopeUpdate {
    pub vault_id: Uuid,
    pub key_envelope: SecretBox<Vec<u8>>,
}

#[derive(Debug)]
pub struct VaultShareEnvelopeUpdate {
    pub vault_id: Uuid,
    pub user_id: Uuid,
    pub key_envelope: SecretBox<Vec<u8>>,
}

/// New value for a per-user column encrypted under the master key.
#[derive(Debug, Default)]
pub enum UserEnvelopeChange {
    #[default]
    Keep,
    Replace(SecretBox<Vec<u8>>),
    Clear,
}

#[derive(Debug, Default)]
pub struct UserKeyMaterialUpdate {
    pub recovery_phrase_envelope: UserEnvelopeChange,
    pub totp_secret: UserEnvelopeChange,
    pub recovery_key_envelope: UserEnvelopeChange,
}

/// The key of a vault held by a user, as its owner or through a share.
#[derive(Debug)]
pub struct VaultKeyRecord {
    pub vault_id: Uuid,
    /// Owned by the user, otherwise shared with them.
    pub owned: bool,
    /// The vault is deleted; restoring one of its secrets brings it back.
    pub deleted: bool,
    pub key_envelope: Option<SecretBox<Vec<u8>>>,
}

/// A ciphertext and the one that replaces it, only if it is still stored.
#[derive(Debug)]
pub struct BlobReplacement {
    pub previous: SecretBox<Vec<u8>>,
    pub bound: SecretBox<Vec<u8>>,
}

/// A secret, active or in the trash, with values possibly not bound to it yet.
#[derive(Debug)]
pub struct UnboundSecretRecord {
    pub secret_id: Uuid,
    pub blob_storage: BlobStorage,
    /// The stored value, when it is not bound.
    pub unbound_blob: Option<SecretBox<Vec<u8>>>,
    /// The metadata, when it seems to hold a sealed field.
    pub sealed_metadata_json: Option<String>,
}

/// A previous password that is not bound to its secret yet.
#[derive(Debug)]
pub struct UnboundHistoryRecord {
    pub row_id: i64,
    pub secret_id: Uuid,
    pub blob: SecretBox<Vec<u8>>,
}

#[derive(Debug, Default)]
pub struct UnboundVaultRecords {
    pub secrets: Vec<UnboundSecretRecord>,
    pub history: Vec<UnboundHistoryRecord>,
}

#[derive(Debug)]
pub struct VaultKeyBinding {
    /// The recipient whose share is replaced; `None` for the owner's envelope.
    pub shared_with: Option<Uuid>,
    pub envelope: BlobReplacement,
}

#[derive(Debug)]
pub struct SecretBlobBinding {
    pub secret_id: Uuid,
    pub blob_storage: BlobStorage,
    pub blob: BlobReplacement,
}

#[derive(Debug)]
pub struct HistoryBinding {
    pub row_id: i64,
    pub blob: BlobReplacement,
}

/// Values of one vault rewritten to be bound to their records, all or none.
#[derive(Default)]
pub struct VaultBinding {
    pub vault_id: Uuid,
    pub key: Option<VaultKeyBinding>,
    pub secret_blobs: Vec<SecretBlobBinding>,
    pub metadata: Vec<MetadataReplacement>,
    pub history: Vec<HistoryBinding>,
}

impl VaultBinding {
    pub fn is_empty(&self) -> bool {
        self.key.is_none()
            && self.secret_blobs.is_empty()
            && self.metadata.is_empty()
            && self.history.is_empty()
    }
}

/// Values of a user row rewritten to be bound to it.
#[derive(Debug, Default)]
pub struct UserBinding {
    pub totp_secret: Option<BlobReplacement>,
    pub recovery_phrase_envelope: Option<BlobReplacement>,
}

impl UserBinding {
    pub fn is_empty(&self) -> bool {
        self.totp_secret.is_none() && self.recovery_phrase_envelope.is_none()
    }
}

#[trait_variant::make(MasterKeyRotationRepository: Send)]
pub trait LocalMasterKeyRotationRepository {
    async fn apply_master_key_rotation_atomically(
        &self,
        user_id: Uuid,
        password_envelope: SecretBox<Vec<u8>>,
        owner_updates: Vec<VaultEnvelopeUpdate>,
        shared_updates: Vec<VaultShareEnvelopeUpdate>,
        user_key_material: UserKeyMaterialUpdate,
    ) -> Result<(), AppError>;
    /// The vault keys `user_id` holds, those of deleted vaults included. Shares left by the
    /// removed team feature open nothing and are not listed.
    async fn list_vault_keys(&self, user_id: Uuid) -> Result<Vec<VaultKeyRecord>, AppError>;
    /// The values of a vault that may still have to be bound to their records.
    async fn list_unbound_records(&self, vault_id: Uuid) -> Result<UnboundVaultRecords, AppError>;
    /// Applies `binding` in one transaction; nothing is written if any value changed.
    async fn apply_vault_binding(&self, binding: VaultBinding) -> Result<(), AppError>;
    /// Applies `binding` in one transaction; nothing is written if any value changed.
    async fn apply_user_binding(&self, user_id: Uuid, binding: UserBinding)
    -> Result<(), AppError>;
}

#[trait_variant::make(VaultRepository: Send)]
pub trait LocalVaultRepository {
    async fn get_by_id(&self, vault_id: Uuid) -> Result<Option<Vault>, AppError>;
    async fn list_by_user_id(&self, user_id: Uuid) -> Result<Vec<Vault>, AppError>;
    async fn list_owned_vaults(&self, user_id: Uuid) -> Result<Vec<Vault>, AppError>;
    async fn list_shared_vaults(&self, user_id: Uuid) -> Result<Vec<Vault>, AppError>;
    async fn create_vault(&self, vault: &Vault) -> Result<(), AppError>;
    /// Insert a vault together with its key envelope in a single statement.
    ///
    /// Creating the row first and adding the envelope afterwards leaves an unusable vault
    /// behind if the process stops in between: the vault key is random and unrecoverable,
    /// so the vault can never be opened again.
    async fn create_vault_with_envelope(
        &self,
        vault: &Vault,
        encrypted_vault_key_envelope: SecretBox<Vec<u8>>,
    ) -> Result<(), AppError>;
    async fn delete_vault(&self, vault_id: Uuid) -> Result<(), AppError>;
    async fn update_vault_key_envelope(
        &self,
        vault_id: Uuid,
        encrypted_vault_key_envelope: SecretBox<Vec<u8>>,
    ) -> Result<(), AppError>;
    /// List every vault in the system (admin-only operation).
    async fn list_all(&self) -> Result<Vec<Vault>, AppError>;
    /// List vaults owned by OR shared with a user (via accessible_vaults view).
    async fn list_accessible_by_user(&self, user_id: Uuid) -> Result<Vec<Vault>, AppError>;
    async fn get_accessible_vaults(&self, user_id: Uuid) -> Result<Vec<AccessibleVault>, AppError>;
    async fn get_vault_with_permission(
        &self,
        user_id: Uuid,
        vault_id: Uuid,
    ) -> Result<Option<AccessibleVault>, AppError>;
    // ── vault_key_shares ──────────────────────────────────────────────────────
    async fn insert_key_share(
        &self,
        vault_id: Uuid,
        user_id: Uuid,
        key_envelope: SecretBox<Vec<u8>>,
        granted_by: Option<Uuid>,
        role: VaultShareRole,
    ) -> Result<(), AppError>;
    async fn get_key_share(
        &self,
        vault_id: Uuid,
        user_id: Uuid,
    ) -> Result<Option<SecretBox<Vec<u8>>>, AppError>;
    async fn update_key_share_envelope(
        &self,
        vault_id: Uuid,
        user_id: Uuid,
        key_envelope: SecretBox<Vec<u8>>,
    ) -> Result<(), AppError>;
    async fn delete_key_share(&self, vault_id: Uuid, user_id: Uuid) -> Result<(), AppError>;
    async fn delete_all_key_shares(&self, vault_id: Uuid) -> Result<(), AppError>;
    /// Returns the user_ids that hold a direct key share for this vault.
    async fn list_key_share_user_ids(&self, vault_id: Uuid) -> Result<Vec<Uuid>, AppError>;
    /// Update the display sort order for an owned vault.
    async fn update_vault_sort_order(
        &self,
        vault_id: Uuid,
        sort_order: i64,
    ) -> Result<(), AppError>;
}

pub struct SqlxVaultRepository {
    pool: SqlitePool,
}

impl SqlxVaultRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    async fn apply_user_envelope_change(
        conn: &mut sqlx::SqliteConnection,
        replace_sql: &'static str,
        clear_sql: &'static str,
        user_id: Uuid,
        change: UserEnvelopeChange,
    ) -> Result<(), AppError> {
        match change {
            UserEnvelopeChange::Keep => {}
            UserEnvelopeChange::Replace(envelope) => {
                sqlx::query(replace_sql)
                    .bind(sqlx_bind_secret(&envelope))
                    .bind(user_id.to_string())
                    .execute(&mut *conn)
                    .await?;
            }
            UserEnvelopeChange::Clear => {
                sqlx::query(clear_sql)
                    .bind(user_id.to_string())
                    .execute(&mut *conn)
                    .await?;
            }
        }
        Ok(())
    }

    /// Runs a replacement bound as `?1 = new`, `?2 = previous`, then the ids from `?3`.
    async fn replace_blob(
        conn: &mut sqlx::SqliteConnection,
        sql: &'static str,
        ids: &[&str],
        blob: &BlobReplacement,
    ) -> Result<(), AppError> {
        let mut query = sqlx::query(sql)
            .bind(sqlx_bind_secret(&blob.bound))
            .bind(sqlx_bind_secret(&blob.previous));
        for id in ids {
            query = query.bind(*id);
        }
        let result = query.execute(&mut *conn).await?;
        Self::require_one_row(result.rows_affected())
    }

    fn require_one_row(rows_affected: u64) -> Result<(), AppError> {
        if rows_affected == 1 {
            Ok(())
        } else {
            Err(AppError::Conflict(
                "an encrypted value changed while it was bound to its record".to_string(),
            ))
        }
    }

    fn parse_id(row: &sqlx::sqlite::SqliteRow, column: &str) -> Result<Uuid, AppError> {
        let raw: String = row.try_get(column)?;
        Uuid::parse_str(&raw).map_err(|err| AppError::Storage(format!("parse {column}: {err}")))
    }

    fn rows_to_vaults(rows: Vec<sqlx::sqlite::SqliteRow>) -> Result<Vec<Vault>, sqlx::Error> {
        let mut vaults = Vec::with_capacity(rows.len());
        for row in &rows {
            let id_str: String = row.try_get("id")?;
            let owner_user_id_str: String = row.try_get("owner_user_id")?;
            let name: String = row.try_get("name")?;
            let id = Uuid::parse_str(&id_str)
                .map_err(|_| sqlx::Error::ColumnNotFound("id parse".to_string()))?;
            let owner_user_id = Uuid::parse_str(&owner_user_id_str)
                .map_err(|_| sqlx::Error::ColumnNotFound("owner_user_id parse".to_string()))?;
            vaults.push(Vault {
                id,
                owner_user_id,
                name,
            });
        }
        Ok::<Vec<Vault>, sqlx::Error>(vaults)
    }

    fn row_to_accessible_vault(row: &sqlx::sqlite::SqliteRow) -> Result<AccessibleVault, AppError> {
        let id_str: String = row.try_get("vault_id")?;
        let owner_user_id_str: String = row.try_get("owner_user_id")?;
        let name: String = row.try_get("name")?;
        let role_raw: String = row.try_get("role")?;
        let access_kind_raw: String = row.try_get("access_kind")?;
        let vault_key_version: i64 = row.try_get("vault_key_version")?;

        let id = Uuid::parse_str(&id_str)
            .map_err(|err| AppError::Storage(format!("parse accessible vault id: {err}")))?;
        let owner_user_id = Uuid::parse_str(&owner_user_id_str)
            .map_err(|err| AppError::Storage(format!("parse accessible owner id: {err}")))?;
        let role = VaultShareRole::from_db_str(role_raw.as_str())
            .ok_or_else(|| AppError::Storage("invalid vault share role in storage".to_string()))?;
        let access_kind = VaultAccessKind::from_db_str(access_kind_raw.as_str())
            .ok_or_else(|| AppError::Storage("invalid vault access kind in storage".to_string()))?;

        Ok(AccessibleVault {
            vault: Vault {
                id,
                owner_user_id,
                name,
            },
            role,
            access_kind,
            vault_key_version,
        })
    }
}

impl VaultRepository for SqlxVaultRepository {
    async fn get_by_id(&self, vault_id: Uuid) -> Result<Option<Vault>, AppError> {
        let row_opt = sqlx::query(
            "SELECT id, owner_user_id, name FROM vaults WHERE id = ?1 AND deleted_at IS NULL",
        )
        .bind(vault_id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        match row_opt {
            Some(row) => {
                let id_str: String = row.try_get("id")?;
                let owner_user_id_str: String = row.try_get("owner_user_id")?;
                let name: String = row.try_get("name")?;

                let parsed_id = Uuid::parse_str(&id_str)
                    .map_err(|err| AppError::Storage(format!("parse vault id: {err}")))?;
                let parsed_owner_user_id = Uuid::parse_str(&owner_user_id_str)
                    .map_err(|err| AppError::Storage(format!("parse owner_user_id: {err}")))?;

                Ok(Some(Vault {
                    id: parsed_id,
                    owner_user_id: parsed_owner_user_id,
                    name,
                }))
            }
            None => Ok(None),
        }
    }

    async fn list_by_user_id(&self, user_id: Uuid) -> Result<Vec<Vault>, AppError> {
        let rows = sqlx::query(
            "SELECT id, owner_user_id, name FROM vaults WHERE owner_user_id = ?1 AND deleted_at IS NULL ORDER BY sort_order, LOWER(name)",
        )
        .bind(user_id.to_string())
        .fetch_all(&self.pool)
        .await?;

        let mut vaults = Vec::with_capacity(rows.len());
        for row in rows {
            let id_str: String = row.try_get("id")?;
            let owner_user_id_str: String = row.try_get("owner_user_id")?;
            let name: String = row.try_get("name")?;

            let parsed_id = Uuid::parse_str(&id_str)
                .map_err(|err| AppError::Storage(format!("parse vault id: {err}")))?;
            let parsed_owner_user_id = Uuid::parse_str(&owner_user_id_str)
                .map_err(|err| AppError::Storage(format!("parse owner_user_id: {err}")))?;

            vaults.push(Vault {
                id: parsed_id,
                owner_user_id: parsed_owner_user_id,
                name,
            });
        }

        Ok(vaults)
    }

    async fn list_owned_vaults(&self, user_id: Uuid) -> Result<Vec<Vault>, AppError> {
        VaultRepository::list_by_user_id(self, user_id).await
    }

    async fn list_shared_vaults(&self, user_id: Uuid) -> Result<Vec<Vault>, AppError> {
        let rows = sqlx::query(
            "SELECT v.id, v.owner_user_id, v.name
             FROM vaults v
             INNER JOIN vault_key_shares vks ON vks.vault_id = v.id
             WHERE vks.user_id = ?1
               AND vks.granted_via_team IS NULL
               AND v.owner_user_id <> ?1
               AND v.deleted_at IS NULL
             ORDER BY v.name",
        )
        .bind(user_id.to_string())
        .fetch_all(&self.pool)
        .await?;

        Ok(Self::rows_to_vaults(rows)?)
    }

    async fn create_vault(&self, vault: &Vault) -> Result<(), AppError> {
        sqlx::query("INSERT INTO vaults (id, owner_user_id, name) VALUES (?1, ?2, ?3)")
            .bind(vault.id.to_string())
            .bind(vault.owner_user_id.to_string())
            .bind(&vault.name)
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    async fn create_vault_with_envelope(
        &self,
        vault: &Vault,
        encrypted_vault_key_envelope: SecretBox<Vec<u8>>,
    ) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO vaults (id, owner_user_id, name, vault_key_envelope)
             VALUES (?1, ?2, ?3, ?4)",
        )
        .bind(vault.id.to_string())
        .bind(vault.owner_user_id.to_string())
        .bind(&vault.name)
        .bind(sqlx_bind_secret(&encrypted_vault_key_envelope))
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn delete_vault(&self, vault_id: Uuid) -> Result<(), AppError> {
        let mut tx = self.pool.begin().await?;

        let result = sqlx::query(
            "UPDATE vaults SET deleted_at = CURRENT_TIMESTAMP WHERE id = ?1 AND deleted_at IS NULL",
        )
        .bind(vault_id.to_string())
        .execute(&mut *tx)
        .await?;

        if result.rows_affected() == 0 {
            return Err(AppError::NotFound("vault not found".to_string()));
        }

        sqlx::query(
            "UPDATE secret_items SET deleted_at = CURRENT_TIMESTAMP WHERE vault_id = ?1 AND deleted_at IS NULL"
        )
        .bind(vault_id.to_string())
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;

        Ok(())
    }

    async fn update_vault_key_envelope(
        &self,
        vault_id: Uuid,
        encrypted_vault_key_envelope: SecretBox<Vec<u8>>,
    ) -> Result<(), AppError> {
        let result = sqlx::query(
            "UPDATE vaults
             SET vault_key_envelope = ?1,
                 vault_key_version = vault_key_version + 1
             WHERE id = ?2 AND deleted_at IS NULL",
        )
        .bind(sqlx_bind_secret(&encrypted_vault_key_envelope))
        .bind(vault_id.to_string())
        .execute(&self.pool)
        .await?;

        if result.rows_affected() == 0 {
            return Err(AppError::Storage(
                "vault not found for key update".to_string(),
            ));
        }

        Ok(())
    }

    async fn list_all(&self) -> Result<Vec<Vault>, AppError> {
        let rows = sqlx::query(
            "SELECT id, owner_user_id, name FROM vaults WHERE deleted_at IS NULL ORDER BY name",
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(Self::rows_to_vaults(rows)?)
    }

    async fn list_accessible_by_user(&self, user_id: Uuid) -> Result<Vec<Vault>, AppError> {
        let records = VaultRepository::get_accessible_vaults(self, user_id).await?;
        Ok(records.into_iter().map(|record| record.vault).collect())
    }

    // Team shares (`granted_via_team` set) come from the removed team feature. Databases
    // created before 4.0 may still hold them: they grant no access and are filtered out here
    // and in the other share queries, so their `team_share` kind never reaches the model.
    async fn get_accessible_vaults(&self, user_id: Uuid) -> Result<Vec<AccessibleVault>, AppError> {
        let rows = sqlx::query(
            "SELECT vault_id, owner_user_id, name, role, access_kind, vault_key_version
             FROM accessible_vaults
             WHERE user_id = ?1 AND access_kind <> 'team_share'
             ORDER BY name",
        )
        .bind(user_id.to_string())
        .fetch_all(&self.pool)
        .await?;

        let mut records = Vec::with_capacity(rows.len());
        for row in &rows {
            records.push(Self::row_to_accessible_vault(row)?);
        }
        Ok(records)
    }

    async fn get_vault_with_permission(
        &self,
        user_id: Uuid,
        vault_id: Uuid,
    ) -> Result<Option<AccessibleVault>, AppError> {
        let row_opt = sqlx::query(
            "SELECT vault_id, owner_user_id, name, role, access_kind, vault_key_version
             FROM accessible_vaults
             WHERE user_id = ?1 AND vault_id = ?2 AND access_kind <> 'team_share'",
        )
        .bind(user_id.to_string())
        .bind(vault_id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        match row_opt {
            Some(row) => Ok(Some(Self::row_to_accessible_vault(&row)?)),
            None => Ok(None),
        }
    }

    async fn insert_key_share(
        &self,
        vault_id: Uuid,
        user_id: Uuid,
        key_envelope: SecretBox<Vec<u8>>,
        granted_by: Option<Uuid>,
        role: VaultShareRole,
    ) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO vault_key_shares (vault_id, user_id, key_envelope, granted_by, granted_via_team, role)
             VALUES (?1, ?2, ?3, ?4, NULL, ?5)
             ON CONFLICT(vault_id, user_id) DO UPDATE SET
                 key_envelope = excluded.key_envelope,
                 granted_by = excluded.granted_by,
                 granted_via_team = NULL,
                 role = excluded.role,
                 granted_at = CURRENT_TIMESTAMP",
        )
        .bind(vault_id.to_string())
        .bind(user_id.to_string())
        .bind(sqlx_bind_secret(&key_envelope))
        .bind(granted_by.map(|u| u.to_string()))
        .bind(role.to_db_str())
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn get_key_share(
        &self,
        vault_id: Uuid,
        user_id: Uuid,
    ) -> Result<Option<SecretBox<Vec<u8>>>, AppError> {
        let row_opt = sqlx::query(
            "SELECT key_envelope FROM vault_key_shares \
             WHERE vault_id = ?1 AND user_id = ?2 AND granted_via_team IS NULL",
        )
        .bind(vault_id.to_string())
        .bind(user_id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        match row_opt {
            Some(row) => {
                let bytes: Vec<u8> = row.try_get("key_envelope")?;
                Ok(Some(SecretBox::new(Box::new(bytes))))
            }
            None => Ok(None),
        }
    }

    async fn update_key_share_envelope(
        &self,
        vault_id: Uuid,
        user_id: Uuid,
        key_envelope: SecretBox<Vec<u8>>,
    ) -> Result<(), AppError> {
        let result = sqlx::query(
            "UPDATE vault_key_shares
             SET key_envelope = ?1,
                 granted_at = CURRENT_TIMESTAMP
             WHERE vault_id = ?2 AND user_id = ?3",
        )
        .bind(sqlx_bind_secret(&key_envelope))
        .bind(vault_id.to_string())
        .bind(user_id.to_string())
        .execute(&self.pool)
        .await?;

        if result.rows_affected() == 0 {
            return Err(AppError::Storage(
                "vault key share not found for envelope update".to_string(),
            ));
        }

        Ok(())
    }

    async fn delete_key_share(&self, vault_id: Uuid, user_id: Uuid) -> Result<(), AppError> {
        sqlx::query("DELETE FROM vault_key_shares WHERE vault_id = ?1 AND user_id = ?2")
            .bind(vault_id.to_string())
            .bind(user_id.to_string())
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn delete_all_key_shares(&self, vault_id: Uuid) -> Result<(), AppError> {
        sqlx::query("DELETE FROM vault_key_shares WHERE vault_id = ?1")
            .bind(vault_id.to_string())
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn list_key_share_user_ids(&self, vault_id: Uuid) -> Result<Vec<Uuid>, AppError> {
        let rows = sqlx::query(
            "SELECT user_id FROM vault_key_shares WHERE vault_id = ?1 AND granted_via_team IS NULL",
        )
        .bind(vault_id.to_string())
        .fetch_all(&self.pool)
        .await?;

        let mut ids = Vec::with_capacity(rows.len());
        for row in &rows {
            let user_id_str: String = row.try_get("user_id")?;
            ids.push(
                Uuid::parse_str(&user_id_str).map_err(|err| {
                    AppError::Storage(format!("parse user_id for key share: {err}"))
                })?,
            );
        }
        Ok(ids)
    }

    async fn update_vault_sort_order(
        &self,
        vault_id: Uuid,
        sort_order: i64,
    ) -> Result<(), AppError> {
        sqlx::query("UPDATE vaults SET sort_order = ?1 WHERE id = ?2 AND deleted_at IS NULL")
            .bind(sort_order)
            .bind(vault_id.to_string())
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}

impl MasterKeyRotationRepository for SqlxVaultRepository {
    async fn apply_master_key_rotation_atomically(
        &self,
        user_id: Uuid,
        password_envelope: SecretBox<Vec<u8>>,
        owner_updates: Vec<VaultEnvelopeUpdate>,
        shared_updates: Vec<VaultShareEnvelopeUpdate>,
        user_key_material: UserKeyMaterialUpdate,
    ) -> Result<(), AppError> {
        let mut tx = self.pool.begin().await?;

        let user_update = sqlx::query(
            "UPDATE users
             SET password_envelope = ?1,
                 updated_at = CURRENT_TIMESTAMP
             WHERE id = ?2",
        )
        .bind(sqlx_bind_secret(&password_envelope))
        .bind(user_id.to_string())
        .execute(&mut *tx)
        .await?;

        if user_update.rows_affected() == 0 {
            return Err(AppError::NotFound(
                "user not found for rotation".to_string(),
            ));
        }

        Self::apply_user_envelope_change(
            &mut tx,
            "UPDATE users SET recovery_phrase_envelope = ?1 WHERE id = ?2",
            "UPDATE users SET recovery_phrase_envelope = NULL WHERE id = ?1",
            user_id,
            user_key_material.recovery_phrase_envelope,
        )
        .await?;
        Self::apply_user_envelope_change(
            &mut tx,
            "UPDATE users SET totp_secret = ?1 WHERE id = ?2",
            "UPDATE users SET totp_secret = NULL WHERE id = ?1",
            user_id,
            user_key_material.totp_secret,
        )
        .await?;
        Self::apply_user_envelope_change(
            &mut tx,
            "UPDATE users SET recovery_key_envelope = ?1 WHERE id = ?2",
            "UPDATE users SET recovery_key_envelope = NULL WHERE id = ?1",
            user_id,
            user_key_material.recovery_key_envelope,
        )
        .await?;

        for update in owner_updates {
            let result = sqlx::query("UPDATE vaults SET vault_key_envelope = ?1 WHERE id = ?2")
                .bind(sqlx_bind_secret(&update.key_envelope))
                .bind(update.vault_id.to_string())
                .execute(&mut *tx)
                .await?;

            if result.rows_affected() == 0 {
                return Err(AppError::Storage(
                    "vault not found for owner envelope update".to_string(),
                ));
            }
        }

        for update in shared_updates {
            let result = sqlx::query(
                "UPDATE vault_key_shares SET key_envelope = ?1 WHERE vault_id = ?2 AND user_id = ?3",
            )
            .bind(sqlx_bind_secret(&update.key_envelope))
            .bind(update.vault_id.to_string())
            .bind(update.user_id.to_string())
            .execute(&mut *tx)
            .await?;

            if result.rows_affected() == 0 {
                return Err(AppError::Storage(
                    "vault key share not found for envelope update".to_string(),
                ));
            }
        }

        tx.commit().await?;
        Ok(())
    }

    async fn list_vault_keys(&self, user_id: Uuid) -> Result<Vec<VaultKeyRecord>, AppError> {
        let rows = sqlx::query(
            "SELECT id AS vault_id, 1 AS owned, deleted_at IS NOT NULL AS deleted,
                    vault_key_envelope AS envelope
             FROM vaults WHERE owner_user_id = ?1
             UNION ALL
             SELECT v.id, 0, v.deleted_at IS NOT NULL, s.key_envelope
             FROM vault_key_shares s
             INNER JOIN vaults v ON v.id = s.vault_id
             WHERE s.user_id = ?1 AND v.owner_user_id <> s.user_id
               AND s.granted_via_team IS NULL",
        )
        .bind(user_id.to_string())
        .fetch_all(&self.pool)
        .await?;
        rows.iter()
            .map(|row| {
                let envelope: Option<Vec<u8>> = row.try_get("envelope")?;
                Ok(VaultKeyRecord {
                    vault_id: Self::parse_id(row, "vault_id")?,
                    owned: row.try_get("owned")?,
                    deleted: row.try_get("deleted")?,
                    key_envelope: envelope.map(|bytes| SecretBox::new(Box::new(bytes))),
                })
            })
            .collect()
    }

    async fn list_unbound_records(&self, vault_id: Uuid) -> Result<UnboundVaultRecords, AppError> {
        let secret_rows = sqlx::query(
            "SELECT id, blob_storage, unbound_blob, sealed_metadata FROM (
                 SELECT id, blob_storage,
                        CASE WHEN substr(value, 1, 4) <> ?2 THEN value END AS unbound_blob,
                        CASE WHEN instr(metadata_json, '_sealed') > 0
                             THEN metadata_json END AS sealed_metadata
                 FROM (SELECT id, blob_storage, metadata_json,
                              CASE blob_storage WHEN 'file' THEN file_blob_ref
                                                ELSE secret_blob END AS value
                       FROM secret_items WHERE vault_id = ?1)
             )
             WHERE unbound_blob IS NOT NULL OR sealed_metadata IS NOT NULL",
        )
        .bind(vault_id.to_string())
        .bind(BOUND_BLOB_MAGIC.as_slice())
        .fetch_all(&self.pool)
        .await?;
        let mut records = UnboundVaultRecords::default();
        for row in &secret_rows {
            let storage: String = row.try_get("blob_storage")?;
            let blob: Option<Vec<u8>> = row.try_get("unbound_blob")?;
            records.secrets.push(UnboundSecretRecord {
                secret_id: Self::parse_id(row, "id")?,
                blob_storage: if storage == "file" {
                    BlobStorage::File
                } else {
                    BlobStorage::Inline
                },
                unbound_blob: blob.map(|bytes| SecretBox::new(Box::new(bytes))),
                sealed_metadata_json: row.try_get("sealed_metadata")?,
            });
        }

        let history_rows = sqlx::query(
            "SELECT h.id, h.secret_id, h.encrypted_secret_blob
             FROM password_history h
             INNER JOIN secret_items s ON s.id = h.secret_id
             WHERE s.vault_id = ?1 AND substr(h.encrypted_secret_blob, 1, 4) <> ?2",
        )
        .bind(vault_id.to_string())
        .bind(BOUND_BLOB_MAGIC.as_slice())
        .fetch_all(&self.pool)
        .await?;
        for row in &history_rows {
            let blob: Vec<u8> = row.try_get("encrypted_secret_blob")?;
            records.history.push(UnboundHistoryRecord {
                row_id: row.try_get("id")?,
                secret_id: Self::parse_id(row, "secret_id")?,
                blob: SecretBox::new(Box::new(blob)),
            });
        }
        Ok(records)
    }

    async fn apply_vault_binding(&self, binding: VaultBinding) -> Result<(), AppError> {
        let mut tx = self.pool.begin().await?;
        let vault_id = binding.vault_id.to_string();

        if let Some(key) = &binding.key {
            if let Some(user_id) = key.shared_with {
                let sql = "UPDATE vault_key_shares SET key_envelope = ?1
                           WHERE key_envelope = ?2 AND vault_id = ?3 AND user_id = ?4";
                let ids = [vault_id.as_str(), &user_id.to_string()];
                Self::replace_blob(&mut tx, sql, &ids, &key.envelope).await?;
            } else {
                let sql = "UPDATE vaults SET vault_key_envelope = ?1
                           WHERE vault_key_envelope = ?2 AND id = ?3";
                Self::replace_blob(&mut tx, sql, &[&vault_id], &key.envelope).await?;
            }
        }
        for secret in &binding.secret_blobs {
            let sql = match secret.blob_storage {
                BlobStorage::Inline => {
                    "UPDATE secret_items SET secret_blob = ?1
                     WHERE secret_blob = ?2 AND vault_id = ?3 AND id = ?4"
                }
                BlobStorage::File => {
                    "UPDATE secret_items SET file_blob_ref = ?1
                     WHERE file_blob_ref = ?2 AND vault_id = ?3 AND id = ?4"
                }
            };
            let ids = [vault_id.as_str(), &secret.secret_id.to_string()];
            Self::replace_blob(&mut tx, sql, &ids, &secret.blob).await?;
        }
        for metadata in &binding.metadata {
            let result = sqlx::query(
                "UPDATE secret_items SET metadata_json = ?1
                 WHERE id = ?2 AND vault_id = ?3 AND metadata_json = ?4",
            )
            .bind(&metadata.metadata_json)
            .bind(metadata.secret_id.to_string())
            .bind(&vault_id)
            .bind(&metadata.expected_metadata_json)
            .execute(&mut *tx)
            .await?;
            Self::require_one_row(result.rows_affected())?;
        }
        for entry in &binding.history {
            let result = sqlx::query(
                "UPDATE password_history SET encrypted_secret_blob = ?1
                 WHERE id = ?2 AND encrypted_secret_blob = ?3",
            )
            .bind(sqlx_bind_secret(&entry.blob.bound))
            .bind(entry.row_id)
            .bind(sqlx_bind_secret(&entry.blob.previous))
            .execute(&mut *tx)
            .await?;
            Self::require_one_row(result.rows_affected())?;
        }

        tx.commit().await?;
        Ok(())
    }

    async fn apply_user_binding(
        &self,
        user_id: Uuid,
        binding: UserBinding,
    ) -> Result<(), AppError> {
        let mut tx = self.pool.begin().await?;
        let changes = [
            (
                "UPDATE users SET totp_secret = ?1 WHERE totp_secret = ?2 AND id = ?3",
                binding.totp_secret,
            ),
            (
                "UPDATE users SET recovery_phrase_envelope = ?1
                 WHERE recovery_phrase_envelope = ?2 AND id = ?3",
                binding.recovery_phrase_envelope,
            ),
        ];
        for (sql, change) in changes {
            if let Some(blob) = change {
                Self::replace_blob(&mut tx, sql, &[&user_id.to_string()], &blob).await?;
            }
        }
        tx.commit().await?;
        Ok(())
    }
}

impl VaultKeyEnvelopeRepository for SqlxVaultRepository {
    async fn get_vault_key_envelope(
        &self,
        vault_id: Uuid,
    ) -> Result<Option<SecretBox<Vec<u8>>>, AppError> {
        let row_opt = sqlx::query("SELECT vault_key_envelope FROM vaults WHERE id = ?1")
            .bind(vault_id.to_string())
            .fetch_optional(&self.pool)
            .await?;

        match row_opt {
            Some(row) => {
                let envelope_bytes: Option<Vec<u8>> = row.try_get("vault_key_envelope")?;
                Ok(envelope_bytes.map(|bytes| SecretBox::new(Box::new(bytes))))
            }
            None => Ok(None),
        }
    }
}

#[cfg(test)]
mod tests {
    // `#[tokio::test]` expands to `Runtime::build().expect(..)`, which `disallowed_methods`
    // reports here. Test code stays covered by `clippy::unwrap_used` / `clippy::expect_used`,
    // enforced by `cargo clippy-secure` in CI.
    #![allow(clippy::disallowed_methods)]
    use super::{SqlxVaultRepository, VaultRepository};
    use crate::errors::AppError;
    use crate::models::Vault;
    use secrecy::SecretBox;
    use sqlx::Row;
    use sqlx::sqlite::SqlitePoolOptions;
    use uuid::Uuid;

    async fn setup_repo() -> Result<SqlxVaultRepository, String> {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .map_err(|err| format!("connect in-memory sqlite: {err}"))?;

        sqlx::query(
            "CREATE TABLE vaults (
                id TEXT PRIMARY KEY NOT NULL,
                owner_user_id TEXT NOT NULL,
                name TEXT NOT NULL,
                vault_key_envelope BLOB,
                vault_key_version INTEGER NOT NULL DEFAULT 1,
                deleted_at TEXT,
                sort_order INTEGER NOT NULL DEFAULT 0
            )",
        )
        .execute(&pool)
        .await
        .map_err(|err| format!("create vaults table: {err}"))?;

        sqlx::query(
            "CREATE TABLE vault_key_shares (
                vault_id TEXT NOT NULL,
                user_id TEXT NOT NULL,
                key_envelope BLOB NOT NULL,
                granted_by TEXT,
                granted_via_team TEXT,
                granted_at TEXT,
                role TEXT NOT NULL DEFAULT 'read',
                PRIMARY KEY(vault_id, user_id)
            )",
        )
        .execute(&pool)
        .await
        .map_err(|err| format!("create vault_key_shares table: {err}"))?;

        sqlx::query(
            "CREATE VIEW accessible_vaults AS
             SELECT owner_user_id AS user_id,
                    id AS vault_id,
                    owner_user_id,
                    name,
                    vault_key_version,
                    'admin' AS role,
                    'owner' AS access_kind
             FROM vaults
             WHERE deleted_at IS NULL
             UNION ALL
             SELECT s.user_id,
                    v.id AS vault_id,
                    v.owner_user_id,
                    v.name,
                    v.vault_key_version,
                    s.role,
                    'direct_share' AS access_kind
             FROM vaults v
             INNER JOIN vault_key_shares s ON s.vault_id = v.id
             WHERE v.deleted_at IS NULL
               AND v.owner_user_id <> s.user_id",
        )
        .execute(&pool)
        .await
        .map_err(|err| format!("create accessible_vaults view: {err}"))?;

        Ok(SqlxVaultRepository::new(pool))
    }

    async fn seed_vault(
        repo: &SqlxVaultRepository,
        vault_id: Uuid,
        owner_user_id: Uuid,
        name: &str,
    ) -> Result<(), String> {
        sqlx::query("INSERT INTO vaults (id, owner_user_id, name) VALUES (?1, ?2, ?3)")
            .bind(vault_id.to_string())
            .bind(owner_user_id.to_string())
            .bind(name)
            .execute(&repo.pool)
            .await
            .map_err(|err| format!("seed vault: {err}"))?;
        Ok(())
    }

    #[tokio::test]
    async fn create_and_get_vault_by_id() {
        let repo_result = setup_repo().await;
        assert!(repo_result.is_ok(), "repo setup should succeed");
        let repo = match repo_result {
            Ok(value) => value,
            Err(_) => return,
        };

        let vault = Vault {
            id: Uuid::new_v4(),
            owner_user_id: Uuid::new_v4(),
            name: "Primary".to_string(),
        };

        let create_result = repo.create_vault(&vault).await;
        assert!(create_result.is_ok(), "create_vault should succeed");
        if create_result.is_err() {
            return;
        }

        let found_result = repo.get_by_id(vault.id).await;
        assert!(found_result.is_ok(), "get_by_id should succeed");
        let found_opt = match found_result {
            Ok(value) => value,
            Err(_) => return,
        };
        assert!(found_opt.is_some(), "vault should be found");
        let found = match found_opt {
            Some(value) => value,
            None => return,
        };

        assert_eq!(found.id, vault.id);
        assert_eq!(found.owner_user_id, vault.owner_user_id);
        assert_eq!(found.name, vault.name);
    }

    #[tokio::test]
    async fn list_vaults_by_user_id() {
        let repo_result = setup_repo().await;
        assert!(repo_result.is_ok(), "repo setup should succeed");
        let repo = match repo_result {
            Ok(value) => value,
            Err(_) => return,
        };

        let owner_a = Uuid::new_v4();
        let owner_b = Uuid::new_v4();

        let seed_a1 = seed_vault(&repo, Uuid::new_v4(), owner_a, "Alpha").await;
        let seed_a2 = seed_vault(&repo, Uuid::new_v4(), owner_a, "Beta").await;
        let seed_b1 = seed_vault(&repo, Uuid::new_v4(), owner_b, "Gamma").await;

        assert!(seed_a1.is_ok(), "seed a1 should succeed");
        assert!(seed_a2.is_ok(), "seed a2 should succeed");
        assert!(seed_b1.is_ok(), "seed b1 should succeed");
        if seed_a1.is_err() || seed_a2.is_err() || seed_b1.is_err() {
            return;
        }

        let list_result = repo.list_by_user_id(owner_a).await;
        assert!(list_result.is_ok(), "list_by_user_id should succeed");
        let vaults = match list_result {
            Ok(value) => value,
            Err(_) => return,
        };

        assert_eq!(vaults.len(), 2);
        assert_eq!(vaults[0].name, "Alpha");
        assert_eq!(vaults[1].name, "Beta");
        assert!(vaults.iter().all(|vault| vault.owner_user_id == owner_a));
    }

    #[tokio::test]
    async fn update_vault_key_envelope_persists_blob() {
        let repo_result = setup_repo().await;
        assert!(repo_result.is_ok(), "repo setup should succeed");
        let repo = match repo_result {
            Ok(value) => value,
            Err(_) => return,
        };

        let vault_id = Uuid::new_v4();
        let owner_id = Uuid::new_v4();
        let seed_result = seed_vault(&repo, vault_id, owner_id, "Secure Vault").await;
        assert!(seed_result.is_ok(), "seed vault should succeed");
        if seed_result.is_err() {
            return;
        }

        let update_result = repo
            .update_vault_key_envelope(vault_id, SecretBox::new(Box::new(vec![3_u8, 1_u8, 4_u8])))
            .await;
        assert!(update_result.is_ok(), "update should succeed");
        if update_result.is_err() {
            return;
        }

        let row_result = sqlx::query("SELECT vault_key_envelope FROM vaults WHERE id = ?1")
            .bind(vault_id.to_string())
            .fetch_one(&repo.pool)
            .await;
        assert!(row_result.is_ok(), "readback should succeed");
        let row = match row_result {
            Ok(value) => value,
            Err(_) => return,
        };

        let blob_result: Result<Vec<u8>, _> = row.try_get("vault_key_envelope");
        assert!(blob_result.is_ok(), "blob should be readable");
        let blob = match blob_result {
            Ok(value) => value,
            Err(_) => return,
        };
        assert_eq!(blob, vec![3_u8, 1_u8, 4_u8]);
    }

    #[tokio::test]
    async fn update_missing_vault_returns_storage_error() {
        let repo_result = setup_repo().await;
        assert!(repo_result.is_ok(), "repo setup should succeed");
        let repo = match repo_result {
            Ok(value) => value,
            Err(_) => return,
        };

        let update_result = repo
            .update_vault_key_envelope(
                Uuid::new_v4(),
                SecretBox::new(Box::new(vec![8_u8, 8_u8, 8_u8])),
            )
            .await;

        assert!(update_result.is_err(), "missing vault update should fail");
        if let Err(err) = update_result {
            assert!(matches!(err, AppError::Storage(_)));
        }
    }
}
