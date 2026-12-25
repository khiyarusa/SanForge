//! The single Intermediate Representation (IR).
//!
//! Rules (docs/01): every node has a stable UUID; names are display-only;
//! coordinates are GTA world coordinates (X/Y in [-3000, 3000], rotation in
//! Euler degrees); `nodes` is a sorted map so canonical JSON is byte-stable.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use uuid::Uuid;

pub const IR_VERSION: u32 = 1;

/// World coordinate bounds locked in docs/03 and docs/04.
pub const WORLD_MIN: f32 = -3000.0;
pub const WORLD_MAX: f32 = 3000.0;

/// Limits locked in docs/04 and docs/07.
pub const MAX_OBJECTS: usize = 1000;
pub const MAX_VEHICLES: usize = 2000;
pub const MAX_CLASSES: usize = 320;

/// Object model IDs accepted before the catalog arrives in stage 02.
pub const MAX_OBJECT_MODEL: u32 = 19_999;
pub const VEHICLE_MODEL_MIN: u32 = 400;
pub const VEHICLE_MODEL_MAX: u32 = 611;
pub const SKIN_MIN: u16 = 0;
pub const SKIN_MAX: u16 = 311;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    pub fn finite(&self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }

    pub fn in_world_xy(&self) -> bool {
        (WORLD_MIN..=WORLD_MAX).contains(&self.x) && (WORLD_MIN..=WORLD_MAX).contains(&self.y)
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Target {
    /// Primary target (open.mp).
    OpenMp,
    /// SA-MP classic compatibility target.
    Classic,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DatabaseKind {
    Sqlite,
    Mysql,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ProjectMeta {
    pub name: String,
    pub target: Target,
    pub database: DatabaseKind,
}

impl Default for ProjectMeta {
    fn default() -> Self {
        Self {
            name: "پروژهٔ بدون نام".to_string(),
            target: Target::OpenMp,
            database: DatabaseKind::Sqlite,
        }
    }
}

/// Typed node payloads. New node types are additive; migrations bump IR_VERSION.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Node {
    Object {
        model: u32,
        pos: Vec3,
        rot: Vec3,
    },
    Vehicle {
        model: u32,
        pos: Vec3,
        rot: Vec3,
        color1: u8,
        color2: u8,
    },
    Spawn {
        skin: u16,
        pos: Vec3,
        rot: f32,
    },
}

impl Node {
    pub fn position(&self) -> Vec3 {
        match self {
            Node::Object { pos, .. } | Node::Vehicle { pos, .. } | Node::Spawn { pos, .. } => *pos,
        }
    }

    pub fn set_position(&mut self, p: Vec3) {
        match self {
            Node::Object { pos, .. } | Node::Vehicle { pos, .. } | Node::Spawn { pos, .. } => {
                *pos = p
            }
        }
    }

    pub fn rotation(&self) -> Vec3 {
        match self {
            Node::Object { rot, .. } | Node::Vehicle { rot, .. } => *rot,
            Node::Spawn { rot, .. } => Vec3::new(0.0, 0.0, *rot),
        }
    }

    pub fn set_rotation(&mut self, r: Vec3) {
        match self {
            Node::Object { rot, .. } | Node::Vehicle { rot, .. } => *rot = r,
            Node::Spawn { rot, .. } => *rot = r.z,
        }
    }

    pub fn kind_name(&self) -> &'static str {
        match self {
            Node::Object { .. } => "object",
            Node::Vehicle { .. } => "vehicle",
            Node::Spawn { .. } => "spawn",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct IrNode {
    pub id: Uuid,
    /// Display-only human name; references never use it.
    pub name: String,
    pub node: Node,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Ir {
    pub version: u32,
    pub project: ProjectMeta,
    /// Sorted by UUID => deterministic iteration and canonical JSON.
    pub nodes: BTreeMap<Uuid, IrNode>,
}

impl Default for Ir {
    fn default() -> Self {
        Self {
            version: IR_VERSION,
            project: ProjectMeta::default(),
            nodes: BTreeMap::new(),
        }
    }
}

impl Ir {
    pub fn new(project_name: impl Into<String>) -> Self {
        let mut ir = Self::default();
        ir.project.name = project_name.into();
        ir
    }

    pub fn object_count(&self) -> usize {
        self.nodes
            .values()
            .filter(|n| matches!(n.node, Node::Object { .. }))
            .count()
    }

    pub fn vehicle_count(&self) -> usize {
        self.nodes
            .values()
            .filter(|n| matches!(n.node, Node::Vehicle { .. }))
            .count()
    }

    pub fn spawn_count(&self) -> usize {
        self.nodes
            .values()
            .filter(|n| matches!(n.node, Node::Spawn { .. }))
            .count()
    }

    pub fn get(&self, id: Uuid) -> Option<&IrNode> {
        self.nodes.get(&id)
    }

    /// Referential integrity: node IDs are unique (guaranteed by map), ids
    /// inside entries match their keys, and all fields are valid.
    pub fn validate(&self) -> Vec<Issue> {
        let mut issues = Vec::new();
        if self.version != IR_VERSION {
            issues.push(Issue::new(
                "ir_version",
                format!(
                    "نسخهٔ پروژه ({}) با این نسخهٔ SanForge ({}) نمی‌خونه؛ پروژه رو دوباره باز کن.",
                    self.version, IR_VERSION
                ),
            ));
        }
        for (key, entry) in &self.nodes {
            if key != &entry.id {
                issues.push(Issue::node(
                    "node_id_mismatch",
                    "شناسهٔ داخلی این آیتم با کلیدش یکی نیست.",
                    *key,
                ));
            }
            if entry.name.trim().is_empty() {
                issues.push(Issue::node(
                    "empty_name",
                    "این آیتم اسم نداره؛ یک اسم کوتاه براش بذار.",
                    *key,
                ));
            }
            let pos = entry.node.position();
            if !pos.finite() {
                issues.push(Issue::node(
                    "coord_not_finite",
                    "مختصات این آیتم نامعتبره؛ عددهای X، Y و Z رو درست کن.",
                    *key,
                ));
            } else if !pos.in_world_xy() {
                issues.push(Issue::node(
                    "coord_out_of_world",
                    "این آیتم بیرون نقشه‌ست؛ X و Y باید بین ۳۰۰۰- و ۳۰۰۰ باشن.",
                    *key,
                ));
            }
            let rot = entry.node.rotation();
            if !rot.finite() {
                issues.push(Issue::node(
                    "rot_not_finite",
                    "زاویهٔ چرخش این آیتم نامعتبره؛ عددهای چرخش رو درست کن.",
                    *key,
                ));
            }
            match &entry.node {
                Node::Object { model, .. } => {
                    if *model > MAX_OBJECT_MODEL {
                        issues.push(Issue::node(
                            "object_model_out_of_range",
                            "آی‌دی این آبجکت توی فهرست آبجکت‌های SA-MP نیست.",
                            *key,
                        ));
                    }
                }
                Node::Vehicle { model, .. } => {
                    if !(VEHICLE_MODEL_MIN..=VEHICLE_MODEL_MAX).contains(model) {
                        issues.push(Issue::node(
                            "vehicle_model_out_of_range",
                            "مدل این ماشین باید بین ۴۰۰ و ۶۱۱ باشه.",
                            *key,
                        ));
                    }
                }
                Node::Spawn { skin, .. } => {
                    if !(SKIN_MIN..=SKIN_MAX).contains(skin) {
                        issues.push(Issue::node(
                            "skin_out_of_range",
                            "شمارهٔ اسکین باید بین ۰ و ۳۱۱ باشه.",
                            *key,
                        ));
                    }
                }
            }
        }
        if self.object_count() > MAX_OBJECTS {
            issues.push(Issue::new(
                "too_many_objects",
                format!(
                    "تعداد آبجکت‌ها از سقف {} تا بیشتر شده؛ چندتا رو کم کن یا از Streamer استفاده کن.",
                    MAX_OBJECTS
                ),
            ));
        }
        if self.vehicle_count() > MAX_VEHICLES {
            issues.push(Issue::new(
                "too_many_vehicles",
                format!("تعداد ماشین‌ها از سقف {} تا بیشتر شده.", MAX_VEHICLES),
            ));
        }
        if self.spawn_count() > MAX_CLASSES {
            issues.push(Issue::new(
                "too_many_classes",
                format!("تعداد کلاس‌ها از سقف {} تا بیشتر شده.", MAX_CLASSES),
            ));
        }
        issues
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Issue {
    pub code: String,
    /// Human Persian explanation with a fix hint.
    pub message_fa: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node: Option<Uuid>,
}

impl Issue {
    pub fn new(code: impl Into<String>, message_fa: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message_fa: message_fa.into(),
            node: None,
        }
    }

    pub fn node(code: impl Into<String>, message_fa: impl Into<String>, node: Uuid) -> Self {
        Self {
            code: code.into(),
            message_fa: message_fa.into(),
            node: Some(node),
        }
    }
}
