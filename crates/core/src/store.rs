//! SQLite project save/load + autosave log for crash recovery.

use crate::canonical::{canonical_json, from_canonical};
use crate::codegen;
use crate::ir::Ir;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

pub struct ProjectStore {
    conn: Connection,
}

impl ProjectStore {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, String> {
        let conn = Connection::open(path).map_err(|e| format!("باز کردن پروژه نشد: {e}"))?;
        let store = Self { conn };
        store
            .init()
            .map_err(|e| format!("ساخت جدول‌های پروژه نشد: {e}"))?;
        Ok(store)
    }

    pub fn open_in_memory() -> Result<Self, String> {
        let conn =
            Connection::open_in_memory().map_err(|e| format!("پروژهٔ موقت ساخته نشد: {e}"))?;
        let store = Self { conn };
        store
            .init()
            .map_err(|e| format!("ساخت جدول‌های پروژه نشد: {e}"))?;
        Ok(store)
    }

    fn init(&self) -> rusqlite::Result<()> {
        self.conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS project (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                ir_json TEXT NOT NULL,
                updated_at INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS autosave_log (
                seq INTEGER PRIMARY KEY AUTOINCREMENT,
                ts_ms INTEGER NOT NULL,
                label_fa TEXT NOT NULL,
                actor TEXT NOT NULL,
                affected_json TEXT NOT NULL,
                ir_json TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS snapshots (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                ts_ms INTEGER NOT NULL,
                label_fa TEXT NOT NULL,
                ir_json TEXT NOT NULL
            );",
        )
    }

    pub fn save(&self, ir: &Ir) -> Result<(), String> {
        let json = canonical_json(ir).map_err(|e| format!("پروژه ذخیره نشد: {e}"))?;
        self.conn
            .execute(
                "INSERT INTO project (id, ir_json, updated_at) VALUES (1, ?1, ?2)
                 ON CONFLICT(id) DO UPDATE SET ir_json = excluded.ir_json, updated_at = excluded.updated_at",
                params![json, now_ms()],
            )
            .map_err(|e| format!("پروژه ذخیره نشد: {e}"))?;
        Ok(())
    }

    pub fn load(&self) -> Result<Option<Ir>, String> {
        let mut stmt = self
            .conn
            .prepare("SELECT ir_json FROM project WHERE id = 1")
            .map_err(|e| format!("خواندن پروژه نشد: {e}"))?;
        let mut rows = stmt
            .query([])
            .map_err(|e| format!("خواندن پروژه نشد: {e}"))?;
        if let Some(row) = rows.next().map_err(|e| format!("خواندن پروژه نشد: {e}"))?
        {
            let json: String = row.get(0).map_err(|e| format!("خواندن پروژه نشد: {e}"))?;
            let ir = from_canonical(&json)?;
            Ok(Some(ir))
        } else {
            Ok(None)
        }
    }

    /// Appends a full IR snapshot to the autosave log after each transaction.
    pub fn append_autosave(
        &self,
        label_fa: &str,
        actor: &str,
        affected_json: &str,
        ir: &Ir,
    ) -> Result<i64, String> {
        let json = canonical_json(ir).map_err(|e| format!("ذخیرهٔ خودکار نشد: {e}"))?;
        self.conn
            .execute(
                "INSERT INTO autosave_log (ts_ms, label_fa, actor, affected_json, ir_json)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![now_ms(), label_fa, actor, affected_json, json],
            )
            .map_err(|e| format!("ذخیرهٔ خودکار نشد: {e}"))?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn autosave_count(&self) -> Result<i64, String> {
        self.conn
            .query_row("SELECT COUNT(*) FROM autosave_log", [], |r| r.get(0))
            .map_err(|e| format!("شمارش ذخیرهٔ خودکار نشد: {e}"))
    }

    /// Crash recovery: latest autosave snapshot, or None if the log is empty.
    pub fn recover_latest(&self) -> Result<Option<Ir>, String> {
        let mut stmt = self
            .conn
            .prepare("SELECT ir_json FROM autosave_log ORDER BY seq DESC LIMIT 1")
            .map_err(|e| format!("بازیابی نشد: {e}"))?;
        let mut rows = stmt.query([]).map_err(|e| format!("بازیابی نشد: {e}"))?;
        if let Some(row) = rows.next().map_err(|e| format!("بازیابی نشد: {e}"))? {
            let json: String = row.get(0).map_err(|e| format!("بازیابی نشد: {e}"))?;
            Ok(Some(from_canonical(&json)?))
        } else {
            Ok(None)
        }
    }

    pub fn create_snapshot(&self, label_fa: &str, ir: &Ir) -> Result<i64, String> {
        let json = canonical_json(ir).map_err(|e| format!("ساخت نسخه نشد: {e}"))?;
        self.conn
            .execute(
                "INSERT INTO snapshots (ts_ms, label_fa, ir_json) VALUES (?1, ?2, ?3)",
                params![now_ms(), label_fa, json],
            )
            .map_err(|e| format!("ذخیرهٔ نسخه نشد: {e}"))?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn list_snapshots(&self) -> Result<Vec<SnapshotInfo>, String> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, ts_ms, label_fa FROM snapshots ORDER BY id DESC LIMIT 100")
            .map_err(|e| format!("خواندن نسخه‌ها نشد: {e}"))?;
        let rows = stmt
            .query_map([], |r| {
                Ok(SnapshotInfo {
                    id: r.get(0)?,
                    ts_ms: r.get(1)?,
                    label_fa: r.get(2)?,
                })
            })
            .map_err(|e| format!("خواندن نسخه‌ها نشد: {e}"))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| format!("خواندن نسخه‌ها نشد: {e}"))?);
        }
        Ok(out)
    }

    pub fn restore_snapshot(&self, id: i64) -> Result<Ir, String> {
        let json: String = self
            .conn
            .query_row(
                "SELECT ir_json FROM snapshots WHERE id = ?1",
                params![id],
                |r| r.get(0),
            )
            .map_err(|_| "این نسخه پیدا نشد.".to_string())?;
        import_project_json(&json)
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct SnapshotInfo {
    pub id: i64,
    pub ts_ms: i64,
    pub label_fa: String,
}

/// Validates and imports a project JSON file: malformed JSON or invalid IR is
/// rejected in Persian without touching the current project.
pub fn import_project_json(json: &str) -> Result<Ir, String> {
    if json.len() > 20 * 1024 * 1024 {
        return Err("حجم فایل پروژه از ۲۰ مگابایت بیشتره.".into());
    }
    let ir = from_canonical(json).map_err(|e| format!("فایل پروژه معتبر نیست: {e}"))?;
    if ir.version != crate::ir::IR_VERSION {
        return Err(format!(
            "نسخهٔ فایل پروژه ({}) با این نسخهٔ SanForge ({}) نمی‌خونه.",
            ir.version,
            crate::ir::IR_VERSION
        ));
    }
    let issues = ir.validate();
    if !issues.is_empty() {
        return Err(format!(
            "پروژه خطای اعتبارسنجی داره: {}",
            issues
                .iter()
                .map(|i| i.message_fa.clone())
                .collect::<Vec<_>>()
                .join(" • ")
        ));
    }
    Ok(ir)
}

/// Deterministic backup string (canonical pretty JSON with trailing newline).
pub fn export_backup_json(ir: &Ir) -> Result<String, String> {
    crate::canonical::canonical_pretty(ir).map_err(|e| format!("ساخت پشتیبان نشد: {e}"))
}

pub fn _codegen_version_anchor() -> &'static str {
    codegen::SANFORGE_VERSION
}
