//! Typed commands. Every mutation goes through these; each command has
//! `requires` (preconditions, no mutation on failure) and `apply` returns the
//! exact inverse command for Undo.

use crate::ir::{
    Ir, IrNode, Issue, Node, Target, Vec3, MAX_CLASSES, MAX_OBJECTS, MAX_OBJECT_MODEL,
    MAX_VEHICLES, SKIN_MAX, SKIN_MIN, VEHICLE_MODEL_MAX, VEHICLE_MODEL_MIN,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

fn check_node_exists(ir: &Ir, id: Uuid) -> Result<&IrNode, Vec<Issue>> {
    ir.get(id).ok_or_else(|| {
        vec![Issue::node(
            "node_not_found",
            "این آیتم پیدا نشد؛ شاید قبلاً حذف شده.",
            id,
        )]
    })
}

fn check_transform(pos: Vec3, rot: Vec3) -> Result<(), Vec<Issue>> {
    if !pos.finite() || !pos.in_world_xy() {
        return Err(vec![Issue::new(
            "coord_invalid",
            "موقعیت نامعتبره؛ X و Y باید بین ۳۰۰۰- و ۳۰۰۰ باشن.",
        )]);
    }
    if !rot.finite() {
        return Err(vec![Issue::new("rot_invalid", "زاویهٔ چرخش نامعتبره.")]);
    }
    Ok(())
}

fn check_name(name: &str) -> Result<(), Vec<Issue>> {
    if name.trim().is_empty() {
        return Err(vec![Issue::new("empty_name", "اسم نمی‌تونه خالی باشه.")]);
    }
    Ok(())
}

/// All mutations are this enum so they serialize, log and undo uniformly.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Command {
    PlaceObject {
        id: Uuid,
        name: String,
        model: u32,
        pos: Vec3,
        rot: Vec3,
    },
    PlaceVehicle {
        id: Uuid,
        name: String,
        model: u32,
        pos: Vec3,
        rot: Vec3,
        color1: u8,
        color2: u8,
    },
    PlaceSpawn {
        id: Uuid,
        name: String,
        skin: u16,
        pos: Vec3,
        rot: f32,
    },
    /// Restores a whole node verbatim (used as the inverse of RemoveNode).
    RestoreNode {
        node: IrNode,
    },
    RemoveNode {
        id: Uuid,
    },
    MoveNode {
        id: Uuid,
        pos: Vec3,
    },
    RotateNode {
        id: Uuid,
        rot: Vec3,
    },
    RenameNode {
        id: Uuid,
        name: String,
    },
    SetTarget {
        target: Target,
    },
}

impl Command {
    /// requires: preconditions checked before any mutation.
    pub fn requires(&self, ir: &Ir) -> Result<(), Vec<Issue>> {
        match self {
            Command::PlaceObject {
                id,
                name,
                model,
                pos,
                rot,
            } => {
                if ir.nodes.contains_key(id) {
                    return Err(vec![Issue::node(
                        "node_exists",
                        "این شناسه قبلاً توی پروژه هست.",
                        *id,
                    )]);
                }
                check_name(name)?;
                check_transform(*pos, *rot)?;
                if *model > MAX_OBJECT_MODEL {
                    return Err(vec![Issue::node(
                        "object_model_out_of_range",
                        "آی‌دی آبجکت باید بین ۰ و ۱۹۹۹۹ باشه.",
                        *id,
                    )]);
                }
                if ir.object_count() >= MAX_OBJECTS {
                    return Err(vec![Issue::new(
                        "too_many_objects",
                        format!(
                            "بیشتر از {} آبجکت هم‌زمان نمی‌شه گذاشت؛ چندتا رو حذف کن.",
                            MAX_OBJECTS
                        ),
                    )]);
                }
                Ok(())
            }
            Command::PlaceVehicle {
                id,
                name,
                model,
                pos,
                rot,
                ..
            } => {
                if ir.nodes.contains_key(id) {
                    return Err(vec![Issue::node(
                        "node_exists",
                        "این شناسه قبلاً توی پروژه هست.",
                        *id,
                    )]);
                }
                check_name(name)?;
                check_transform(*pos, *rot)?;
                if !(VEHICLE_MODEL_MIN..=VEHICLE_MODEL_MAX).contains(model) {
                    return Err(vec![Issue::node(
                        "vehicle_model_out_of_range",
                        "مدل ماشین باید بین ۴۰۰ و ۶۱۱ باشه.",
                        *id,
                    )]);
                }
                if ir.vehicle_count() >= MAX_VEHICLES {
                    return Err(vec![Issue::new(
                        "too_many_vehicles",
                        format!("بیشتر از {} ماشین نمی‌شه گذاشت.", MAX_VEHICLES),
                    )]);
                }
                Ok(())
            }
            Command::PlaceSpawn {
                id,
                name,
                skin,
                pos,
                rot,
            } => {
                if ir.nodes.contains_key(id) {
                    return Err(vec![Issue::node(
                        "node_exists",
                        "این شناسه قبلاً توی پروژه هست.",
                        *id,
                    )]);
                }
                check_name(name)?;
                check_transform(*pos, Vec3::new(0.0, 0.0, *rot))?;
                if !(SKIN_MIN..=SKIN_MAX).contains(skin) {
                    return Err(vec![Issue::node(
                        "skin_out_of_range",
                        "شمارهٔ اسکین باید بین ۰ و ۳۱۱ باشه.",
                        *id,
                    )]);
                }
                if ir.spawn_count() >= MAX_CLASSES {
                    return Err(vec![Issue::new(
                        "too_many_classes",
                        format!("بیشتر از {} کلاس نمی‌شه ساخت.", MAX_CLASSES),
                    )]);
                }
                Ok(())
            }
            Command::RestoreNode { node } => {
                if ir.nodes.contains_key(&node.id) {
                    return Err(vec![Issue::node(
                        "node_exists",
                        "این شناسه قبلاً توی پروژه هست.",
                        node.id,
                    )]);
                }
                check_name(&node.name)?;
                check_transform(node.node.position(), node.node.rotation())?;
                let mut probe = ir.clone();
                probe.nodes.insert(node.id, node.clone());
                let issues = probe.validate();
                if !issues.is_empty() {
                    return Err(issues);
                }
                Ok(())
            }
            Command::RemoveNode { id } => {
                check_node_exists(ir, *id)?;
                Ok(())
            }
            Command::MoveNode { id, pos } => {
                let existing = check_node_exists(ir, *id)?;
                check_transform(*pos, existing.node.rotation())?;
                Ok(())
            }
            Command::RotateNode { id, rot } => {
                let existing = check_node_exists(ir, *id)?;
                check_transform(existing.node.position(), *rot)?;
                Ok(())
            }
            Command::RenameNode { id, name } => {
                check_node_exists(ir, *id)?;
                check_name(name)?;
                Ok(())
            }
            Command::SetTarget { .. } => Ok(()),
        }
    }

    /// apply: mutates IR and returns the inverse command. Caller must have
    /// checked `requires`; apply re-checks and returns Err without mutating.
    pub fn apply(&self, ir: &mut Ir) -> Result<Command, Vec<Issue>> {
        self.requires(ir)?;
        let inverse = match self {
            Command::PlaceObject {
                id,
                name,
                model,
                pos,
                rot,
            } => {
                ir.nodes.insert(
                    *id,
                    IrNode {
                        id: *id,
                        name: name.clone(),
                        node: Node::Object {
                            model: *model,
                            pos: *pos,
                            rot: *rot,
                        },
                    },
                );
                Command::RemoveNode { id: *id }
            }
            Command::PlaceVehicle {
                id,
                name,
                model,
                pos,
                rot,
                color1,
                color2,
            } => {
                ir.nodes.insert(
                    *id,
                    IrNode {
                        id: *id,
                        name: name.clone(),
                        node: Node::Vehicle {
                            model: *model,
                            pos: *pos,
                            rot: *rot,
                            color1: *color1,
                            color2: *color2,
                        },
                    },
                );
                Command::RemoveNode { id: *id }
            }
            Command::PlaceSpawn {
                id,
                name,
                skin,
                pos,
                rot,
            } => {
                ir.nodes.insert(
                    *id,
                    IrNode {
                        id: *id,
                        name: name.clone(),
                        node: Node::Spawn {
                            skin: *skin,
                            pos: *pos,
                            rot: *rot,
                        },
                    },
                );
                Command::RemoveNode { id: *id }
            }
            Command::RestoreNode { node } => {
                ir.nodes.insert(node.id, node.clone());
                Command::RemoveNode { id: node.id }
            }
            Command::RemoveNode { id } => {
                let removed = ir.nodes.remove(id).expect("checked above");
                Command::RestoreNode { node: removed }
            }
            Command::MoveNode { id, pos } => {
                let entry = ir.nodes.get_mut(id).expect("checked above");
                let old = entry.node.position();
                entry.node.set_position(*pos);
                Command::MoveNode { id: *id, pos: old }
            }
            Command::RotateNode { id, rot } => {
                let entry = ir.nodes.get_mut(id).expect("checked above");
                let old = entry.node.rotation();
                entry.node.set_rotation(*rot);
                Command::RotateNode { id: *id, rot: old }
            }
            Command::RenameNode { id, name } => {
                let entry = ir.nodes.get_mut(id).expect("checked above");
                let old = std::mem::replace(&mut entry.name, name.clone());
                Command::RenameNode { id: *id, name: old }
            }
            Command::SetTarget { target } => {
                let old = ir.project.target;
                ir.project.target = *target;
                Command::SetTarget { target: old }
            }
        };
        Ok(inverse)
    }

    pub fn affected(&self) -> Vec<Uuid> {
        match self {
            Command::PlaceObject { id, .. }
            | Command::PlaceVehicle { id, .. }
            | Command::PlaceSpawn { id, .. }
            | Command::RemoveNode { id }
            | Command::MoveNode { id, .. }
            | Command::RotateNode { id, .. }
            | Command::RenameNode { id, .. } => vec![*id],
            Command::RestoreNode { node } => vec![node.id],
            Command::SetTarget { .. } => vec![],
        }
    }

    pub fn label_fa(&self) -> String {
        match self {
            Command::PlaceObject { name, .. } => format!("گذاشتن آبجکت «{name}»"),
            Command::PlaceVehicle { name, .. } => format!("گذاشتن ماشین «{name}»"),
            Command::PlaceSpawn { name, .. } => format!("ساختن اسپاون «{name}»"),
            Command::RestoreNode { node } => format!("برگردوندن «{}»", node.name),
            Command::RemoveNode { .. } => "حذف آیتم".to_string(),
            Command::MoveNode { .. } => "جابه‌جایی آیتم".to_string(),
            Command::RotateNode { .. } => "چرخوندن آیتم".to_string(),
            Command::RenameNode { .. } => "تغییر اسم آیتم".to_string(),
            Command::SetTarget { target } => match target {
                Target::OpenMp => "هدف: open.mp".to_string(),
                Target::Classic => "هدف: SA-MP کلاسیک".to_string(),
            },
        }
    }
}
