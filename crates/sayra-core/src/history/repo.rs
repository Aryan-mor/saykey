//! `history.sqlite`: one row per inserted transcript.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Mutex;

use rusqlite::{Connection, params};
use serde::Serialize;
use ts_rs::TS;

use crate::settings::limits;
use crate::sync::lock;

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct HistoryEntry {
    #[ts(type = "number")]
    pub id: i64,
    /// Unix time, ms.
    #[ts(type = "number")]
    pub created_at: i64,
    pub text: String,
    pub lang: String,
    pub app: Option<String>,
    pub duration_ms: u32,
}

/// A transcript to record.
#[derive(Clone, Debug)]
pub struct NewEntry<'a> {
    pub created_at: i64,
    pub text: &'a str,
    pub lang: &'a str,
    pub app: Option<&'a str>,
    pub duration_ms: u32,
}

pub struct HistoryRepo {
    conn: Mutex<Connection>,
}

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS entries (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    created_at INTEGER NOT NULL,
    text TEXT NOT NULL,
    lang TEXT NOT NULL,
    app TEXT,
    duration_ms INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS entries_created ON entries(created_at);
CREATE INDEX IF NOT EXISTS entries_app ON entries(app, created_at);
";

fn escape_like(q: &str) -> String {
    q.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_")
}

impl HistoryRepo {
    pub fn open(path: &Path) -> rusqlite::Result<Self> {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        Self::with_connection(Connection::open(path)?)
    }

    pub fn in_memory() -> rusqlite::Result<Self> {
        Self::with_connection(Connection::open_in_memory()?)
    }

    fn with_connection(conn: Connection) -> rusqlite::Result<Self> {
        conn.execute_batch(SCHEMA)?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    fn conn(&self) -> std::sync::MutexGuard<'_, Connection> {
        lock(&self.conn)
    }

    pub fn insert(&self, e: &NewEntry) -> rusqlite::Result<i64> {
        let conn = self.conn();
        conn.execute(
            "INSERT INTO entries (created_at, text, lang, app, duration_ms) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![e.created_at, e.text, e.lang, e.app, e.duration_ms],
        )?;
        Ok(conn.last_insert_rowid())
    }

    /// Newest first; `query` filters by text (case-insensitive substring).
    pub fn list(&self, query: Option<&str>, limit: u32, offset: u32) -> rusqlite::Result<Vec<HistoryEntry>> {
        let pattern = format!("%{}%", escape_like(query.unwrap_or("").trim()));
        let conn = self.conn();
        let mut stmt = conn.prepare(
            "SELECT id, created_at, text, lang, app, duration_ms FROM entries
             WHERE text LIKE ?1 ESCAPE '\\' ORDER BY created_at DESC, id DESC LIMIT ?2 OFFSET ?3",
        )?;
        let rows = stmt.query_map(
            params![pattern, limit.min(limits::HISTORY_PAGE_MAX), offset],
            |r| {
                Ok(HistoryEntry {
                    id: r.get(0)?,
                    created_at: r.get(1)?,
                    text: r.get(2)?,
                    lang: r.get(3)?,
                    app: r.get(4)?,
                    duration_ms: r.get(5)?,
                })
            },
        )?;
        rows.collect()
    }

    pub fn delete(&self, id: i64) -> rusqlite::Result<()> {
        self.conn()
            .execute("DELETE FROM entries WHERE id = ?1", params![id])
            .map(|_| ())
    }

    pub fn clear(&self) -> rusqlite::Result<()> {
        self.conn().execute("DELETE FROM entries", []).map(|_| ())
    }

    /// Deletes entries older than `cutoff_ms`; returns how many.
    pub fn purge_before(&self, cutoff_ms: i64) -> rusqlite::Result<usize> {
        self.conn()
            .execute("DELETE FROM entries WHERE created_at < ?1", params![cutoff_ms])
    }

    /// How often each language was used in the app's most recent entries.
    pub fn lang_counts(&self, app: &str) -> rusqlite::Result<BTreeMap<String, u32>> {
        let conn = self.conn();
        let mut stmt = conn.prepare(
            "SELECT lang, COUNT(*) FROM (SELECT lang FROM entries WHERE app = ?1 ORDER BY created_at DESC LIMIT ?2)
             GROUP BY lang",
        )?;
        let rows = stmt.query_map(params![app, limits::PRIOR_HISTORY_ENTRIES], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })?;
        rows.collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn add(repo: &HistoryRepo, at: i64, text: &str, lang: &str, app: &str) {
        repo.insert(&NewEntry {
            created_at: at,
            text,
            lang,
            app: Some(app),
            duration_ms: 1000,
        })
        .unwrap();
    }

    #[test]
    fn insert_list_search_delete() {
        let repo = HistoryRepo::in_memory().unwrap();
        add(&repo, 1, "hello world", "en", "notepad.exe");
        add(&repo, 2, "سلام دنیا", "fa", "telegram.exe");
        add(&repo, 3, "100% sure", "en", "notepad.exe");
        let all = repo.list(None, 10, 0).unwrap();
        assert_eq!(all.iter().map(|e| e.created_at).collect::<Vec<_>>(), [3, 2, 1]);
        assert_eq!(repo.list(Some("HELLO"), 10, 0).unwrap().len(), 1);
        assert_eq!(repo.list(Some("%"), 10, 0).unwrap().len(), 1);
        assert_eq!(repo.list(Some("سلام"), 10, 0).unwrap()[0].lang, "fa");
        repo.delete(all[0].id).unwrap();
        assert_eq!(repo.list(None, 10, 0).unwrap().len(), 2);
        assert_eq!(repo.purge_before(2).unwrap(), 1);
        repo.clear().unwrap();
        assert_eq!(repo.list(None, 10, 0).unwrap().len(), 0);
    }

    #[test]
    fn language_counts_per_app() {
        let repo = HistoryRepo::in_memory().unwrap();
        add(&repo, 1, "a", "en", "x.exe");
        add(&repo, 2, "b", "fa", "x.exe");
        add(&repo, 3, "c", "fa", "x.exe");
        add(&repo, 4, "d", "de", "y.exe");
        let c = repo.lang_counts("x.exe").unwrap();
        assert_eq!(c.get("fa"), Some(&2));
        assert_eq!(c.get("de"), None);
    }
}
