//! Stage 42: collaboration-ready project format — canonical JSON stays sorted
//! and deterministic; diff and 3-way merge helpers operate on the IR.

use crate::canonical::canonical_value;
use crate::ir::Ir;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct DiffEntry {
    pub kind: String,
    pub id: String,
    pub summary_fa: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct IrDiff {
    pub added: Vec<DiffEntry>,
    pub removed: Vec<DiffEntry>,
    pub changed: Vec<DiffEntry>,
    pub systems_changed: bool,
    pub meta_changed: bool,
}

pub fn diff_ir(old: &Ir, new: &Ir) -> IrDiff {
    let mut out = IrDiff::default();
    let old_nodes = &old.nodes;
    let new_nodes = &new.nodes;
    let mut ids: Vec<Uuid> = old_nodes.keys().chain(new_nodes.keys()).copied().collect();
    ids.sort();
    ids.dedup();
    for id in ids {
        match (old_nodes.get(&id), new_nodes.get(&id)) {
            (None, Some(n)) => out.added.push(DiffEntry {
                kind: n.node.kind_name().into(),
                id: id.to_string(),
                summary_fa: format!("افزوده شد: «{}»", n.name),
            }),
            (Some(o), None) => out.removed.push(DiffEntry {
                kind: o.node.kind_name().into(),
                id: id.to_string(),
                summary_fa: format!("حذف شد: «{}»", o.name),
            }),
            (Some(o), Some(n)) => {
                if o != n {
                    out.changed.push(DiffEntry {
                        kind: n.node.kind_name().into(),
                        id: id.to_string(),
                        summary_fa: format!("تغییر کرد: «{}»", n.name),
                    });
                }
            }
            (None, None) => {}
        }
    }
    out.systems_changed = old.systems != new.systems;
    out.meta_changed = old.project != new.project || old.version != new.version;
    out
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct MergeConflict {
    pub id: String,
    pub summary_fa: String,
}

/// 3-way merge over canonical JSON:
/// - node changed on only one side -> take that side;
/// - changed identically on both -> take it;
/// - changed differently -> keep `ours` and report a conflict;
/// - systems/meta use the same rule.
pub fn merge_ir(base: &Ir, ours: &Ir, theirs: &Ir) -> Result<(Ir, Vec<MergeConflict>), String> {
    let mut merged = ours.clone();
    let mut conflicts = Vec::new();
    let mut ids: Vec<Uuid> = base
        .nodes
        .keys()
        .chain(ours.nodes.keys())
        .chain(theirs.nodes.keys())
        .copied()
        .collect();
    ids.sort();
    ids.dedup();
    for id in ids {
        let b = base.nodes.get(&id);
        let o = ours.nodes.get(&id);
        let t = theirs.nodes.get(&id);
        let pick = if o == t {
            o
        } else if o == b {
            t
        } else if t == b {
            o
        } else {
            conflicts.push(MergeConflict {
                id: id.to_string(),
                summary_fa: format!("تداخل در آیتم {id}؛ نسخهٔ ما نگه داشته شد."),
            });
            o
        };
        match pick {
            Some(node) => {
                merged.nodes.insert(id, node.clone());
            }
            None => {
                merged.nodes.remove(&id);
            }
        }
    }
    let merge_section =
        |b: &Value, o: &Value, t: &Value, label: &str, out: &mut Vec<MergeConflict>| -> Value {
            if o == t || t == b {
                o.clone()
            } else if o == b {
                t.clone()
            } else {
                out.push(MergeConflict {
                    id: label.into(),
                    summary_fa: format!("تداخل در {label}؛ نسخهٔ ما نگه داشته شد."),
                });
                o.clone()
            }
        };
    let bv = canonical_value(base).map_err(|e| e.to_string())?;
    let ov = canonical_value(ours).map_err(|e| e.to_string())?;
    let tv = canonical_value(theirs).map_err(|e| e.to_string())?;
    let merged_systems_val = merge_section(
        &bv["systems"],
        &ov["systems"],
        &tv["systems"],
        "systems",
        &mut conflicts,
    );
    let merged_project_val = merge_section(
        &bv["project"],
        &ov["project"],
        &tv["project"],
        "project",
        &mut conflicts,
    );
    merged.systems = serde_json::from_value(merged_systems_val).map_err(|e| e.to_string())?;
    merged.project = serde_json::from_value(merged_project_val).map_err(|e| e.to_string())?;
    Ok((merged, conflicts))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::Command;
    use crate::ir::Vec3;
    use crate::{CommandBus, Transaction};

    #[test]
    fn diff_reports_added_removed_changed_and_canonical_roundtrip() {
        let base = Ir::new("Diff");
        let mut bus = CommandBus::new(base.clone());
        let id = Uuid::from_u128(1);
        bus.execute(Transaction::human(
            "add",
            vec![Command::PlaceObject {
                id,
                name: "ستون".into(),
                model: 1225,
                pos: Vec3::new(10.0, 20.0, 5.0),
                rot: Vec3::new(0.0, 0.0, 0.0),
            }],
        ))
        .unwrap();
        let d = diff_ir(&base, bus.ir());
        assert_eq!(d.added.len(), 1);
        assert!(d.removed.is_empty());
        bus.execute(Transaction::human(
            "move",
            vec![Command::MoveNode {
                id,
                pos: Vec3::new(11.0, 20.0, 5.0),
            }],
        ))
        .unwrap();
        let d2 = diff_ir(&base, bus.ir());
        assert_eq!(d2.added.len(), 1);
        let json = crate::canonical_json(bus.ir()).unwrap();
        let parsed = crate::from_canonical(&json).unwrap();
        assert_eq!(json, crate::canonical_json(&parsed).unwrap());
    }

    #[test]
    fn three_way_merge_fast_forward_and_conflict() {
        let base = Ir::new("Merge");
        let id = Uuid::from_u128(9);
        let mut a = CommandBus::new(base.clone());
        a.execute(Transaction::human(
            "add",
            vec![Command::PlaceObject {
                id,
                name: "ستون".into(),
                model: 1225,
                pos: Vec3::new(10.0, 20.0, 5.0),
                rot: Vec3::new(0.0, 0.0, 0.0),
            }],
        ))
        .unwrap();
        let (merged, conflicts) = merge_ir(&base, &base, a.ir()).unwrap();
        assert!(conflicts.is_empty());
        assert_eq!(
            crate::canonical_json(&merged).unwrap(),
            crate::canonical_json(a.ir()).unwrap()
        );
        // Both sides edit differently -> conflict reported, ours kept.
        let mut b = CommandBus::new(base.clone());
        b.execute(Transaction::human(
            "add",
            vec![Command::PlaceObject {
                id,
                name: "ستون دیگر".into(),
                model: 1225,
                pos: Vec3::new(30.0, 40.0, 5.0),
                rot: Vec3::new(0.0, 0.0, 0.0),
            }],
        ))
        .unwrap();
        let (merged2, conflicts2) = merge_ir(&base, a.ir(), b.ir()).unwrap();
        assert_eq!(conflicts2.len(), 1);
        assert_eq!(merged2.get(id).unwrap().name, "ستون");
    }
}
