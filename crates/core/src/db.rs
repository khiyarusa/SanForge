//! Database tooling (stage 34): schema table inspection, SQLite/MySQL table
//! parity and additive migration generation. All pure functions so they are
//! deterministic and testable without a live database.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct SchemaTable {
    pub name: String,
}

fn table_set(sql: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for line in sql.lines() {
        let line = line.trim();
        let upper = line.to_uppercase();
        if let Some(pos) = upper.find("CREATE TABLE") {
            let rest = &line[pos..];
            if let Some(idx) = rest.find("EXISTS") {
                let after = rest[idx + 6..].trim_start();
                let name: String = after
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                    .collect();
                if !name.is_empty() {
                    out.insert(name);
                }
            }
        }
    }
    out
}

pub fn tables_from_schema(sql: &str) -> Vec<SchemaTable> {
    table_set(sql)
        .into_iter()
        .map(|name| SchemaTable { name })
        .collect()
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Default)]
pub struct SchemaDiff {
    pub only_sqlite: Vec<String>,
    pub only_mysql: Vec<String>,
    pub common: Vec<String>,
}

pub fn schema_diff(sqlite_sql: &str, mysql_sql: &str) -> SchemaDiff {
    let a = table_set(sqlite_sql);
    let b = table_set(mysql_sql);
    SchemaDiff {
        only_sqlite: a.difference(&b).cloned().collect(),
        only_mysql: b.difference(&a).cloned().collect(),
        common: a.intersection(&b).cloned().collect(),
    }
}

/// Parses tables + column names from the lightweight schema format generated
/// by SanForge (used by the in-tool database viewer).
pub fn columns_from_schema(sql: &str) -> Vec<(String, Vec<String>)> {
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    let mut current: Option<(String, Vec<String>)> = None;
    for raw in sql.lines() {
        let line = raw.trim();
        let upper = line.to_uppercase();
        if upper.starts_with("CREATE TABLE") {
            if let Some(idx) = line.find("EXISTS") {
                let after = line[idx + 6..].trim_start();
                let name: String = after
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                    .collect();
                current = Some((name, Vec::new()));
            }
        } else if line == ");" || line == ")" {
            if let Some(c) = current.take() {
                out.push(c);
            }
        } else if let Some((_, cols)) = current.as_mut() {
            if line.is_empty()
                || upper.starts_with("PRIMARY KEY")
                || upper.starts_with("FOREIGN KEY")
                || upper.starts_with("UNIQUE")
                || upper.starts_with("--")
            {
                continue;
            }
            let ident: String = line
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            if !ident.is_empty() {
                cols.push(ident);
            }
        }
    }
    out
}

/// Returns only new CREATE TABLE statements from `new_sql` that were not in
/// `old_sql` (additive migration; never drops existing tables).
pub fn additive_migration(old_sql: &str, new_sql: &str) -> String {
    let old = table_set(old_sql);
    let mut out = String::from("-- SanForge additive migration (safe: no drops)\n");
    let mut collecting: Option<(String, String)> = None;
    for line in new_sql.lines() {
        let trimmed = line.trim();
        let upper = trimmed.to_uppercase();
        if upper.starts_with("CREATE TABLE") {
            let name = trimmed
                .find("EXISTS")
                .map(|idx| trimmed[idx + 6..].trim_start())
                .map(|rest| {
                    rest.chars()
                        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                        .collect::<String>()
                })
                .unwrap_or_default();
            if old.contains(&name) {
                collecting = None;
            } else {
                collecting = Some((name, String::new()));
                if let Some((_, buf)) = collecting.as_mut() {
                    buf.push_str(line);
                    buf.push('\n');
                }
            }
        } else if let Some((_, buf)) = collecting.as_mut() {
            buf.push_str(line);
            buf.push('\n');
            if trimmed == ");" || trimmed == ")" {
                if let Some((_, body)) = collecting.take() {
                    out.push_str(&body);
                    out.push('\n');
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codegen::{generate, ExportOptions};
    use crate::templates::apply_template;
    use crate::{CommandBus, Ir, Target, Transaction};

    fn schema_for(template: &str, target: Target) -> (String, String) {
        let mut bus = CommandBus::new(Ir::new("DB"));
        if template != "blank" {
            let cmds = apply_template(bus.ir(), template).unwrap();
            bus.execute(Transaction::human("t", cmds)).unwrap();
        }
        let pkg = generate(bus.ir(), &ExportOptions::with_target(target)).unwrap();
        let sqlite = pkg.file("database/schema.sql").unwrap().content.clone();
        let mysql = pkg
            .file("database/mysql_schema.sql")
            .map(|f| f.content.clone())
            .unwrap_or_default();
        (sqlite, mysql)
    }

    #[test]
    fn sqlite_and_mysql_tables_match_for_full_rp() {
        let mut bus = CommandBus::new(Ir::new("MySQL DB"));
        bus.ir_mut().project.database = crate::ir::DatabaseKind::Mysql;
        let cmds = apply_template(bus.ir(), "full_rp").unwrap();
        bus.execute(Transaction::human("full", cmds)).unwrap();
        let pkg = generate(bus.ir(), &ExportOptions::openmp()).unwrap();
        let sqlite = pkg.file("database/schema.sql").unwrap().content.clone();
        let mysql = pkg
            .file("database/mysql_schema.sql")
            .unwrap()
            .content
            .clone();
        let diff = schema_diff(&sqlite, &mysql);
        assert!(diff.only_sqlite.is_empty(), "{diff:?}");
        assert!(diff.only_mysql.is_empty(), "{diff:?}");
        assert!(diff.common.contains(&"accounts".to_string()));
        assert!(diff.common.contains(&"characters".to_string()));
        assert!(mysql.contains("INT AUTO_INCREMENT PRIMARY KEY"));
        assert!(pkg.file("database/README-MYSQL-FA.md").is_some());
        assert!(pkg.manifest["database"] == "mysql");
        assert!(pkg.manifest["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|w| w.as_str().unwrap().contains("MySQL")));
    }

    #[test]
    fn migration_is_additive_and_viewer_lists_columns() {
        let (old_sql, _) = schema_for("accounts_rp", Target::OpenMp);
        let (new_sql, _) = schema_for("full_rp", Target::OpenMp);
        let migration = additive_migration(&old_sql, &new_sql);
        assert!(!migration.contains("accounts ("));
        assert!(
            migration.contains("CREATE TABLE IF NOT EXISTS arrests")
                || migration.contains("CREATE TABLE IF NOT EXISTS houses")
        );
        let cols = columns_from_schema(&old_sql);
        let accounts = cols.iter().find(|(n, _)| n == "accounts").unwrap();
        assert!(accounts.1.contains(&"username".to_string()));
        assert!(accounts.1.contains(&"password_hash".to_string()));
        assert!(tables_from_schema(&old_sql)
            .iter()
            .any(|t| t.name == "characters"));
    }
}
