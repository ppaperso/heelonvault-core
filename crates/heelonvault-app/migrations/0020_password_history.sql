CREATE TABLE password_history (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    secret_id TEXT NOT NULL REFERENCES secret_items(id) ON DELETE CASCADE,
    encrypted_secret_blob BLOB NOT NULL
);

CREATE INDEX idx_password_history_secret_id ON password_history(secret_id, id DESC);
