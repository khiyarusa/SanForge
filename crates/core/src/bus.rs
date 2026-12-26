//! Command Bus: atomic transactions, undo/redo, history and change events.

use crate::command::Command;
use crate::ir::{Ir, Issue};
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Actor {
    Human,
    Ai,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Transaction {
    /// Human Persian summary shown in history / UI.
    pub label_fa: String,
    pub actor: Actor,
    pub commands: Vec<Command>,
}

impl Transaction {
    pub fn human(label_fa: impl Into<String>, commands: Vec<Command>) -> Self {
        Self {
            label_fa: label_fa.into(),
            actor: Actor::Human,
            commands,
        }
    }

    pub fn ai(label_fa: impl Into<String>, commands: Vec<Command>) -> Self {
        Self {
            label_fa: label_fa.into(),
            actor: Actor::Ai,
            commands,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct HistoryEntry {
    pub id: Uuid,
    pub label_fa: String,
    pub actor: Actor,
    pub ts_ms: u64,
    pub commands: Vec<Command>,
    pub inverses: Vec<Command>,
    pub affected: Vec<Uuid>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ChangeSet {
    pub tx_id: Uuid,
    pub label_fa: String,
    pub affected: Vec<Uuid>,
    pub can_undo: bool,
    pub can_redo: bool,
    pub issues: Vec<Issue>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct BusSnapshot {
    pub ir: Ir,
    pub can_undo: bool,
    pub can_redo: bool,
    pub undo_label_fa: Option<String>,
    pub redo_label_fa: Option<String>,
    pub history: Vec<HistoryEntry>,
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

#[derive(Debug, Default)]
pub struct CommandBus {
    ir: Ir,
    undo_stack: Vec<HistoryEntry>,
    redo_stack: Vec<HistoryEntry>,
    log: Vec<HistoryEntry>,
}

impl CommandBus {
    pub fn new(ir: Ir) -> Self {
        Self {
            ir,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            log: Vec::new(),
        }
    }

    pub fn ir(&self) -> &Ir {
        &self.ir
    }

    pub fn ir_mut(&mut self) -> &mut Ir {
        &mut self.ir
    }

    pub fn snapshot(&self) -> BusSnapshot {
        BusSnapshot {
            ir: self.ir.clone(),
            can_undo: !self.undo_stack.is_empty(),
            can_redo: !self.redo_stack.is_empty(),
            undo_label_fa: self.undo_stack.last().map(|e| e.label_fa.clone()),
            redo_label_fa: self.redo_stack.last().map(|e| e.label_fa.clone()),
            history: self.log.clone(),
        }
    }

    /// Executes a transaction atomically: all commands must pass requires and
    /// the resulting IR must validate, otherwise the IR is untouched.
    pub fn execute(&mut self, tx: Transaction) -> Result<ChangeSet, Vec<Issue>> {
        if tx.commands.is_empty() {
            return Err(vec![Issue::new(
                "empty_transaction",
                "تراکنش هیچ کاری نداره؛ حداقل یک تغییر لازمه.",
            )]);
        }
        let mut candidate = self.ir.clone();
        let mut inverses = Vec::with_capacity(tx.commands.len());
        let mut affected = Vec::new();
        for cmd in &tx.commands {
            let inverse = cmd.apply(&mut candidate)?;
            inverses.push(inverse);
            affected.extend(cmd.affected());
        }
        let issues = candidate.validate();
        if !issues.is_empty() {
            return Err(issues);
        }
        affected.sort();
        affected.dedup();
        self.ir = candidate;
        let entry = HistoryEntry {
            id: Uuid::new_v4(),
            label_fa: tx.label_fa,
            actor: tx.actor,
            ts_ms: now_ms(),
            commands: tx.commands,
            inverses,
            affected: affected.clone(),
        };
        let tx_id = entry.id;
        let label_fa = entry.label_fa.clone();
        self.undo_stack.push(entry.clone());
        self.redo_stack.clear();
        self.log.push(entry);
        Ok(ChangeSet {
            tx_id,
            label_fa,
            affected,
            can_undo: !self.undo_stack.is_empty(),
            can_redo: false,
            issues: vec![],
        })
    }

    pub fn undo(&mut self) -> Result<Option<ChangeSet>, Vec<Issue>> {
        let Some(entry) = self.undo_stack.pop() else {
            return Ok(None);
        };
        let mut candidate = self.ir.clone();
        let mut issues = Vec::new();
        for inverse in entry.inverses.iter().rev() {
            if let Err(e) = inverse.apply(&mut candidate) {
                issues.extend(e);
                break;
            }
        }
        if issues.is_empty() {
            issues = candidate.validate();
        }
        if !issues.is_empty() {
            self.undo_stack.push(entry);
            return Err(issues);
        }
        self.ir = candidate;
        let affected = entry.affected.clone();
        let label_fa = entry.label_fa.clone();
        let tx_id = entry.id;
        self.redo_stack.push(entry);
        Ok(Some(ChangeSet {
            tx_id,
            label_fa,
            affected,
            can_undo: !self.undo_stack.is_empty(),
            can_redo: true,
            issues: vec![],
        }))
    }

    pub fn redo(&mut self) -> Result<Option<ChangeSet>, Vec<Issue>> {
        let Some(entry) = self.redo_stack.pop() else {
            return Ok(None);
        };
        let mut candidate = self.ir.clone();
        let mut issues = Vec::new();
        for cmd in &entry.commands {
            if let Err(e) = cmd.apply(&mut candidate) {
                issues.extend(e);
                break;
            }
        }
        if issues.is_empty() {
            issues = candidate.validate();
        }
        if !issues.is_empty() {
            self.redo_stack.push(entry);
            return Err(issues);
        }
        self.ir = candidate;
        let affected = entry.affected.clone();
        let label_fa = entry.label_fa.clone();
        let tx_id = entry.id;
        self.undo_stack.push(entry);
        Ok(Some(ChangeSet {
            tx_id,
            label_fa,
            affected,
            can_undo: true,
            can_redo: !self.redo_stack.is_empty(),
            issues: vec![],
        }))
    }

    pub fn log(&self) -> &[HistoryEntry] {
        &self.log
    }

    /// Stage 68: batch-undo a concrete list of transaction ids (in apply
    /// order). Requires those transactions to be the newest undoable entries
    /// so nothing newer is silently skipped; atomic (checks everything first).
    pub fn undo_ids(&mut self, ids: &[Uuid]) -> Result<Vec<ChangeSet>, Vec<Issue>> {
        if ids.is_empty() {
            return Err(vec![Issue::new(
                "batch_empty",
                "تراکنشی برای واگرد این برنامه ثبت نشده.",
            )]);
        }
        let n = ids.len();
        if self.undo_stack.len() < n {
            return Err(vec![Issue::new(
                "batch_not_top",
                "برای واگرد کل برنامه، اول تغییرهای بعد از برنامه رو واگرد کن.",
            )]);
        }
        let base = self.undo_stack.len() - n;
        for (offset, id) in ids.iter().enumerate() {
            if self.undo_stack[base + offset].id != *id {
                return Err(vec![Issue::new(
                    "batch_not_top",
                    "برای واگرد کل برنامه، اول تغییرهای بعد از برنامه رو واگرد کن.",
                )]);
            }
        }
        let mut out = Vec::with_capacity(n);
        for _ in 0..n {
            if let Some(cs) = self.undo()? {
                out.push(cs);
            }
        }
        Ok(out)
    }

    /// Stage 68: batch-redo `count` entries (used to redo a whole plan).
    pub fn redo_count(&mut self, count: usize) -> Result<Vec<ChangeSet>, Vec<Issue>> {
        if count == 0 || self.redo_stack.len() < count {
            return Err(vec![Issue::new(
                "batch_redo_missing",
                "برای از نو ساختن این برنامه، نسخهٔ واگردشده‌ای در دسترس نیست.",
            )]);
        }
        let mut out = Vec::with_capacity(count);
        for _ in 0..count {
            if let Some(cs) = self.redo()? {
                out.push(cs);
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::{Node, Vec3};

    fn sample_ir() -> Ir {
        Ir::new("تست")
    }

    #[test]
    fn place_move_remove_undo_redo_roundtrip() {
        let mut bus = CommandBus::new(sample_ir());
        let id = Uuid::new_v4();
        let tx = Transaction::human(
            "گذاشتن آبجکت",
            vec![Command::PlaceObject {
                id,
                name: "ستون".into(),
                model: 1225,
                pos: Vec3::new(100.0, 200.0, 10.0),
                rot: Vec3::new(0.0, 0.0, 0.0),
            }],
        );
        let cs = bus.execute(tx).unwrap();
        assert_eq!(cs.affected, vec![id]);
        assert_eq!(bus.ir().nodes.len(), 1);
        assert!(matches!(
            bus.ir().get(id).unwrap().node,
            Node::Object { model: 1225, .. }
        ));

        let mv = Transaction::human(
            "جابه‌جایی",
            vec![Command::MoveNode {
                id,
                pos: Vec3::new(150.0, 250.0, 12.0),
            }],
        );
        bus.execute(mv).unwrap();
        assert_eq!(bus.ir().get(id).unwrap().node.position().x, 150.0);

        bus.undo().unwrap();
        assert_eq!(bus.ir().get(id).unwrap().node.position().x, 100.0);
        bus.undo().unwrap();
        assert!(bus.ir().nodes.is_empty());
        bus.redo().unwrap();
        assert_eq!(bus.ir().nodes.len(), 1);
        bus.redo().unwrap();
        assert_eq!(bus.ir().get(id).unwrap().node.position().x, 150.0);
    }
}
