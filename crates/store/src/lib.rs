use rusqlite::Connection;
use model::Share;
use std::sync::Mutex;

#[derive(thiserror::Error, Debug)]
pub enum StoreError {
    #[error("Database error: {0}")]
    DbError(#[from] rusqlite::Error),
    #[error("Not found")]
    NotFound,
}

pub struct Store {
    conn: Mutex<Connection>,
}

impl Store {
    pub fn new(db_path: &str) -> Result<Self, StoreError> {
        let conn = Connection::open(db_path)?;
        let store = Self { conn: Mutex::new(conn) };
        store.init_schema()?;
        Ok(store)
    }

    fn init_schema(&self) -> Result<(), StoreError> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "CREATE TABLE IF NOT EXISTS shares (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                unc_path TEXT NOT NULL,
                drive_letter TEXT,
                enabled BOOLEAN NOT NULL DEFAULT 1,
                notes TEXT,
                require_credentials BOOLEAN NOT NULL DEFAULT 0
            )",
            [],
        )?;
        Ok(())
    }

    pub fn get_shares(&self) -> Result<Vec<Share>, StoreError> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare("SELECT id, name, unc_path, drive_letter, enabled, notes, require_credentials FROM shares")?;
        let items = stmt.query_map([], |row| {
            let id_str: String = row.get(0)?;
            let dl_str: Option<String> = row.get(3)?;
            Ok(Share {
                id: uuid::Uuid::parse_str(&id_str).unwrap_or_default(),
                name: row.get(1)?,
                unc_path: row.get(2)?,
                drive_letter: dl_str.and_then(|s| s.chars().next()),
                enabled: row.get(4)?,
                notes: row.get(5).unwrap_or_default(),
                require_credentials: row.get(6)?,
            })
        })?;

        let mut out = Vec::new();
        for item in items {
            out.push(item?);
        }
        Ok(out)
    }

    pub fn add_share(&self, share: &Share) -> Result<(), StoreError> {
        let dl = share.drive_letter.map(|c| c.to_string());
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO shares (id, name, unc_path, drive_letter, enabled, notes, require_credentials)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            rusqlite::params![
                share.id.to_string(),
                share.name,
                share.unc_path,
                dl,
                share.enabled,
                share.notes,
                share.require_credentials
            ],
        )?;
        Ok(())
    }

    pub fn update_share(&self, share: &Share) -> Result<(), StoreError> {
        let dl = share.drive_letter.map(|c| c.to_string());
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "UPDATE shares 
             SET name = ?2, unc_path = ?3, drive_letter = ?4, enabled = ?5, notes = ?6, require_credentials = ?7 
             WHERE id = ?1",
            rusqlite::params![
                share.id.to_string(),
                share.name,
                share.unc_path,
                dl,
                share.enabled,
                share.notes,
                share.require_credentials
            ],
        )?;
        Ok(())
    }

    pub fn delete_share(&self, id: &uuid::Uuid) -> Result<(), StoreError> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM shares WHERE id = ?1", rusqlite::params![id.to_string()])?;
        Ok(())
    }
}
