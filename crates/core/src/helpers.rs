//! Placement helpers (stage 11): array/row placement, alignment, even
//! distribution and spacing warnings. All mutations are ordinary typed
//! commands that go through the Command Bus and are undoable.

use crate::command::Command;
use crate::ir::{Ir, IrNode, Issue, Vec3, WORLD_MAX, WORLD_MIN};
use uuid::Uuid;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlignMode {
    Min,
    Max,
    Center,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    X,
    Y,
    Z,
}

impl Axis {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "x" | "X" => Some(Axis::X),
            "y" | "Y" => Some(Axis::Y),
            "z" | "Z" => Some(Axis::Z),
            _ => None,
        }
    }
    fn get(&self, p: Vec3) -> f32 {
        match self {
            Axis::X => p.x,
            Axis::Y => p.y,
            Axis::Z => p.z,
        }
    }
    fn set(&self, p: &mut Vec3, v: f32) {
        match self {
            Axis::X => p.x = v,
            Axis::Y => p.y = v,
            Axis::Z => p.z = v,
        }
    }
}

fn in_world_xy(p: Vec3) -> bool {
    p.finite() && p.in_world_xy()
}

/// Builds commands for an array/row copy of `source`:
/// `count` copies at `source.pos + offset * (i + 1)` for i in 0..count.
/// `new_ids` must have exactly `count` entries and not collide with existing
/// nodes. The resulting nodes copy the source payload verbatim (same model,
/// rotation, layer, etc.) — only position and display name change.
pub fn array_commands(
    ir: &Ir,
    source: Uuid,
    count: usize,
    offset: Vec3,
    new_ids: &[Uuid],
) -> Result<Vec<Command>, Vec<Issue>> {
    if count == 0 || count > 64 {
        return Err(vec![Issue::new(
            "array_count_invalid",
            "تعداد کپی‌های ردیف باید بین ۱ و ۶۴ باشه.",
        )]);
    }
    if new_ids.len() != count {
        return Err(vec![Issue::new(
            "array_ids_mismatch",
            "تعداد شناسه‌های جدید با تعداد کپی‌ها یکی نیست.",
        )]);
    }
    if !offset.finite() || (offset.x == 0.0 && offset.y == 0.0 && offset.z == 0.0) {
        return Err(vec![Issue::new(
            "array_offset_invalid",
            "فاصلهٔ ردیف باید عدد معتبر و غیرصفر باشه.",
        )]);
    }
    let src = ir.get(source).ok_or_else(|| {
        vec![Issue::node(
            "node_not_found",
            "آیتم مبدأ برای چیدمان ردیفی پیدا نشد.",
            source,
        )]
    })?;
    let mut seen = std::collections::HashSet::new();
    for id in new_ids {
        if ir.nodes.contains_key(id) || !seen.insert(*id) {
            return Err(vec![Issue::node(
                "node_exists",
                "شناسهٔ کپی تکراریه یا از قبل توی پروژه هست.",
                *id,
            )]);
        }
    }
    let mut commands: Vec<Command> = Vec::new();
    for (i, id) in new_ids.iter().enumerate() {
        let step = (i + 1) as f32;
        let target = Vec3::new(
            src.node.position().x + offset.x * step,
            src.node.position().y + offset.y * step,
            src.node.position().z + offset.z * step,
        );
        // Validate XY movement early for a clear Persian message. Zones are
        // moved via MoveNode and stay inside the world if their center does.
        if !in_world_xy(target) && !matches!(src.node, crate::ir::Node::Zone { .. }) {
            return Err(vec![Issue::new(
                "array_out_of_world",
                format!(
                    "کپی شمارهٔ {} بیرون نقشه می‌افته؛ فاصله یا تعداد رو کم کن.",
                    i + 1
                ),
            )]);
        }
        let entry = IrNode {
            id: *id,
            name: format!("{} — ردیف {}", src.name, i + 1),
            node: src.node.clone(),
            layer: src.layer,
        };
        commands.push(Command::CreateNode { entry });
        commands.push(Command::MoveNode {
            id: *id,
            pos: target,
        });
    }
    Ok(commands)
}

/// Aligns nodes to the min, max or center of the selected group on one axis.
/// Returns MoveNode commands (empty if the group has fewer than 2 nodes).
pub fn align_commands(
    ir: &Ir,
    ids: &[Uuid],
    axis: Axis,
    mode: AlignMode,
) -> Result<Vec<Command>, Vec<Issue>> {
    if ids.len() < 2 {
        return Ok(vec![]);
    }
    let mut positions = Vec::with_capacity(ids.len());
    for id in ids {
        let entry = ir.get(*id).ok_or_else(|| {
            vec![Issue::node(
                "node_not_found",
                "یکی از آیتم‌های انتخاب‌شده برای تراز پیدا نشد.",
                *id,
            )]
        })?;
        positions.push((*id, entry.node.position()));
    }
    let values: Vec<f32> = positions.iter().map(|(_, p)| axis.get(*p)).collect();
    let min = values.iter().cloned().fold(f32::INFINITY, f32::min);
    let max = values.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
    let target = match mode {
        AlignMode::Min => min,
        AlignMode::Max => max,
        AlignMode::Center => (min + max) * 0.5,
    };
    let mut commands = Vec::new();
    for (id, p) in positions {
        if (axis.get(p) - target).abs() > 1e-4 {
            let mut next = p;
            axis.set(&mut next, target);
            commands.push(Command::MoveNode { id, pos: next });
        }
    }
    Ok(commands)
}

/// Distributes nodes evenly between the first and last (sorted by axis),
/// moving the interior nodes only. Returns MoveNode commands.
pub fn distribute_commands(ir: &Ir, ids: &[Uuid], axis: Axis) -> Result<Vec<Command>, Vec<Issue>> {
    if ids.len() < 3 {
        return Ok(vec![]);
    }
    let mut positions = Vec::with_capacity(ids.len());
    for id in ids {
        let entry = ir.get(*id).ok_or_else(|| {
            vec![Issue::node(
                "node_not_found",
                "یکی از آیتم‌های انتخاب‌شده برای پخش یکنواخت پیدا نشد.",
                *id,
            )]
        })?;
        positions.push((*id, entry.node.position()));
    }
    positions.sort_by(|a, b| {
        axis.get(a.1)
            .partial_cmp(&axis.get(b.1))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let start = axis.get(positions[0].1);
    let end = axis.get(positions[positions.len() - 1].1);
    let steps = (positions.len() - 1) as f32;
    let mut commands = Vec::new();
    for (i, (id, p)) in positions
        .iter()
        .enumerate()
        .skip(1)
        .take(positions.len() - 2)
    {
        let target_val = start + (end - start) * (i as f32 / steps);
        if (axis.get(*p) - target_val).abs() > 1e-4 {
            let mut next = *p;
            axis.set(&mut next, target_val);
            commands.push(Command::MoveNode { id: *id, pos: next });
        }
    }
    Ok(commands)
}

/// Finds nodes whose XY distance is below `min_distance` (spacing warning).
pub fn spacing_warnings(ir: &Ir, ids: &[Uuid], min_distance: f32) -> Vec<Issue> {
    let mut issues = Vec::new();
    if !min_distance.is_finite() || min_distance <= 0.0 {
        return issues;
    }
    let nodes: Vec<&IrNode> = ids
        .iter()
        .filter_map(|id| ir.get(*id))
        .filter(|n| !matches!(n.node, crate::ir::Node::Zone { .. }))
        .collect();
    for i in 0..nodes.len() {
        for j in (i + 1)..nodes.len() {
            let a = nodes[i].node.position();
            let b = nodes[j].node.position();
            let d = ((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt();
            if d < min_distance {
                issues.push(Issue::node(
                    "spacing_overlap",
                    format!(
                        "«{}» و «{}» فقط {:.1} متر فاصله دارن؛ ممکنه روی هم بیفتن.",
                        nodes[i].name, nodes[j].name, d
                    ),
                    nodes[j].id,
                ));
            }
        }
    }
    issues
}

/// Clamps a row offset so `count` copies stay inside the locked world bounds.
pub fn safe_row_offset(start: Vec3, count: usize, desired: Vec3) -> Vec3 {
    if count == 0 {
        return desired;
    }
    let n = count as f32;
    let fit = |s: f32, d: f32, limit: f32| -> f32 {
        if d == 0.0 || !d.is_finite() {
            return 0.0;
        }
        let max_shift = if d > 0.0 {
            (limit - s) / n
        } else {
            (WORLD_MIN - s) / n
        };
        if d.abs() > max_shift.abs() {
            max_shift
        } else {
            d
        }
    };
    Vec3::new(
        fit(start.x, desired.x, WORLD_MAX),
        fit(start.y, desired.y, WORLD_MAX),
        desired.z,
    )
}

/// Builds commands to place a prefab at `origin` with deterministic new ids.
pub fn prefab_commands(
    ir: &Ir,
    prefab_id: Uuid,
    origin: Vec3,
    new_ids: &[Uuid],
) -> Result<Vec<Command>, Vec<Issue>> {
    let Some(prefab) = ir.systems.prefabs.iter().find(|p| p.id == prefab_id) else {
        return Err(vec![Issue::new("prefab_not_found", "این پریفب پیدا نشد.")]);
    };
    if prefab.items.is_empty() {
        return Err(vec![Issue::new("prefab_empty", "این پریفب آیتمی نداره.")]);
    }
    if new_ids.len() != prefab.items.len() {
        return Err(vec![Issue::new(
            "prefab_ids_mismatch",
            "تعداد شناسه‌های جدید با آیتم‌های پریفب یکی نیست.",
        )]);
    }
    let mut commands = Vec::new();
    for (item, id) in prefab.items.iter().zip(new_ids.iter()) {
        let pos = Vec3::new(
            origin.x + item.pos.x,
            origin.y + item.pos.y,
            origin.z + item.pos.z,
        );
        if !in_world_xy(pos) {
            return Err(vec![Issue::new(
                "prefab_out_of_world",
                "پریفب بیرون نقشه می‌افته؛ نقطهٔ دیگه‌ای انتخاب کن.",
            )]);
        }
        commands.push(Command::CreateNode {
            entry: IrNode {
                id: *id,
                name: format!("{} — {}", prefab.name_fa, item.name_fa),
                node: crate::ir::Node::Object {
                    model: item.model,
                    pos,
                    rot: item.rot,
                },
                layer: None,
            },
        });
    }
    Ok(commands)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bus::{CommandBus, Transaction};
    use crate::command::Command;
    use crate::ir::{Ir, Vec3};

    fn sample() -> (CommandBus, Uuid) {
        let mut bus = CommandBus::new(Ir::new("چیدمان"));
        let id = Uuid::from_u128(1);
        bus.execute(Transaction::human(
            "بذر",
            vec![Command::PlaceObject {
                id,
                name: "ستون".into(),
                model: 1225,
                pos: Vec3::new(100.0, 200.0, 10.0),
                rot: Vec3::new(0.0, 0.0, 0.0),
            }],
        ))
        .unwrap();
        (bus, id)
    }

    #[test]
    fn array_row_creates_exact_spacing_and_undoes() {
        let (mut bus, src) = sample();
        let ids: Vec<Uuid> = (10..14).map(Uuid::from_u128).collect();
        let cmds = array_commands(bus.ir(), src, 4, Vec3::new(5.0, 0.0, 0.0), &ids).unwrap();
        bus.execute(Transaction::human("ردیف", cmds)).unwrap();
        let before = crate::canonical_json(bus.ir()).unwrap();
        assert!(before.contains(&ids[0].to_string()));
        for (i, id) in ids.iter().enumerate() {
            let p = bus.ir().get(*id).unwrap().node.position();
            assert!((p.x - (105.0 + i as f32 * 5.0)).abs() < 1e-4);
            assert!((p.y - 200.0).abs() < 1e-4);
        }
        bus.undo().unwrap();
        assert!(bus.ir().get(ids[0]).is_none());
        // Re-apply and check small-distance spacing warnings on a tight row.
        let tight = array_commands(bus.ir(), src, 2, Vec3::new(0.5, 0.0, 0.0), &ids[..2]).unwrap();
        bus.execute(Transaction::human("ردیف نزدیک", tight))
            .unwrap();
        let warn = spacing_warnings(bus.ir(), &[src, ids[0], ids[1]], 2.0);
        assert!(!warn.is_empty());
        assert_eq!(warn[0].code, "spacing_overlap");
    }

    #[test]
    fn align_and_distribute_use_commands() {
        let mut bus = CommandBus::new(Ir::new("تراز"));
        let ids: Vec<Uuid> = (1..=4).map(Uuid::from_u128).collect();
        for (i, id) in ids.iter().enumerate() {
            bus.execute(Transaction::human(
                "بذر",
                vec![Command::PlaceObject {
                    id: *id,
                    name: "شیء".into(),
                    model: 1225,
                    pos: Vec3::new((i * i) as f32 * 2.0, i as f32 * 7.0, 5.0),
                    rot: Vec3::new(0.0, 0.0, 0.0),
                }],
            ))
            .unwrap();
        }
        let align = align_commands(bus.ir(), &ids, Axis::Y, AlignMode::Min).unwrap();
        bus.execute(Transaction::human("تراز", align)).unwrap();
        for id in &ids {
            assert!((bus.ir().get(*id).unwrap().node.position().y).abs() < 1e-4);
        }
        let dist = distribute_commands(bus.ir(), &ids, Axis::X).unwrap();
        bus.execute(Transaction::human("پخش", dist)).unwrap();
        let xs: Vec<f32> = ids
            .iter()
            .map(|id| bus.ir().get(*id).unwrap().node.position().x)
            .collect();
        assert!((xs[0] - 0.0).abs() < 1e-4);
        assert!((xs[1] - 6.0).abs() < 1e-4);
        assert!((xs[2] - 12.0).abs() < 1e-4);
        assert!((xs[3] - 18.0).abs() < 1e-4);
    }

    #[test]
    fn helper_rejects_bad_inputs() {
        let (bus, src) = sample();
        assert!(array_commands(bus.ir(), src, 0, Vec3::new(1.0, 0.0, 0.0), &[]).is_err());
        let ids = [Uuid::from_u128(100)];
        assert!(array_commands(bus.ir(), src, 2, Vec3::new(1.0, 0.0, 0.0), &ids).is_err());
        assert!(array_commands(bus.ir(), src, 1, Vec3::new(0.0, 0.0, 0.0), &ids).is_err());
        assert!(array_commands(
            bus.ir(),
            Uuid::from_u128(999),
            1,
            Vec3::new(1.0, 0.0, 0.0),
            &ids
        )
        .is_err());
        let offset = safe_row_offset(Vec3::new(2999.0, 0.0, 0.0), 4, Vec3::new(10.0, 0.0, 0.0));
        assert!(offset.x <= 0.25 + 1e-4);
    }
}
