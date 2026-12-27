//! Typed commands. Every mutation goes through these; each command has
//! `requires` (preconditions, no mutation on failure) and `apply` returns the
//! exact inverse command for Undo.

use crate::ir::{
    DatabaseKind, Ir, IrNode, Issue, Node, Target, Vec3, MAX_CLASSES, MAX_OBJECTS,
    MAX_OBJECT_MODEL, MAX_VEHICLES, SKIN_MAX, SKIN_MIN, VEHICLE_MODEL_MAX, VEHICLE_MODEL_MIN,
};
use crate::systems::*;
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

fn upsert<T: HasId + Clone>(list: &mut Vec<T>, item: T) {
    if let Some(existing) = list.iter_mut().find(|x| x.id() == item.id()) {
        *existing = item;
    } else {
        list.push(item);
    }
}

fn remove_by_id<T: HasId>(list: &mut Vec<T>, id: Uuid) -> Result<(), Vec<Issue>> {
    let before = list.len();
    list.retain(|x| x.id() != id);
    if list.len() == before {
        return Err(vec![Issue::new(
            "item_not_found",
            "این آیتم پیدا نشد؛ شاید قبلاً حذف شده.",
        )]);
    }
    Ok(())
}

trait HasId {
    fn id(&self) -> Uuid;
}

macro_rules! impl_has_id {
    ($($t:ty),* $(,)?) => { $(impl HasId for $t { fn id(&self) -> Uuid { self.id } })* };
}
impl_has_id!(
    Job,
    Faction,
    Business,
    Shop,
    House,
    ItemDef,
    Mission,
    EventDef,
    DialogDef,
    MenuDef,
    TextdrawDef,
    LogicRule,
    CodeFragment,
    TemplateInstance,
    ExtensionRef,
    WeatherCycle,
    AmbienceZone,
    Prefab,
    RaceDef,
    AudioStream,
    LayerDef,
    TurfWar,
);

fn finite_in_world(p: Vec3) -> bool {
    p.finite() && p.in_world_xy()
}

fn touch_pos(p: Vec3, label: &str) -> Result<(), Vec<Issue>> {
    if !finite_in_world(p) {
        return Err(vec![Issue::new(
            "coord_invalid",
            format!("مختصات «{label}» نامعتبر یا بیرون نقشه‌ست."),
        )]);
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
    /// Generic create for any IR node type (stage 10+).
    CreateNode {
        entry: IrNode,
    },
    /// Replaces an existing node payload verbatim (form edits).
    UpdateNode {
        entry: IrNode,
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
    SetLayer {
        id: Uuid,
        layer: Option<Uuid>,
    },
    SetTarget {
        target: Target,
    },
    SetDatabase {
        database: DatabaseKind,
    },
    /// Stage 70: open.mp-first server options (max players, language, draw
    /// distance, per-player weather). Inverse restores the previous options.
    SetServerOptions {
        options: ServerOptions,
    },
    SetProjectName {
        name: String,
    },
    // --- Deep systems (stages 10+) ---
    SetSystems {
        systems: Box<Systems>,
    },
    SetAccounts {
        accounts: AccountConfig,
    },
    SetAdmin {
        admin: AdminConfig,
    },
    LayerSet {
        layer: LayerDef,
    },
    LayerDelete {
        id: Uuid,
    },
    JobSet {
        job: Job,
    },
    JobDelete {
        id: Uuid,
    },
    FactionSet {
        faction: Faction,
    },
    FactionDelete {
        id: Uuid,
    },
    SetEconomy {
        economy: EconomyConfig,
    },
    ShopSet {
        shop: Shop,
    },
    ShopDelete {
        id: Uuid,
    },
    BusinessSet {
        business: Business,
    },
    BusinessDelete {
        id: Uuid,
    },
    HouseSet {
        house: House,
    },
    HouseDelete {
        id: Uuid,
    },
    SetVehicleSystem {
        vehicles: VehicleSystemConfig,
    },
    ItemSet {
        item: ItemDef,
    },
    ItemDelete {
        id: Uuid,
    },
    SetInventory {
        inventory: InventoryConfig,
    },
    SetPolice {
        police: PoliceConfig,
    },
    MissionSet {
        mission: Mission,
    },
    MissionDelete {
        id: Uuid,
    },
    EventSet {
        event: EventDef,
    },
    EventDelete {
        id: Uuid,
    },
    DialogSet {
        dialog: DialogDef,
    },
    DialogDelete {
        id: Uuid,
    },
    SetDialogField {
        dialog_id: Uuid,
        title_fa: Option<String>,
        body_fa: Option<String>,
    },
    MenuSet {
        menu: MenuDef,
    },
    MenuDelete {
        id: Uuid,
    },
    TextdrawSet {
        textdraw: TextdrawDef,
    },
    TextdrawDelete {
        id: Uuid,
    },
    SetTextdrawElement {
        textdraw_id: Uuid,
        text_fa: Option<String>,
        x: Option<f32>,
        y: Option<f32>,
    },
    RuleSet {
        rule: LogicRule,
    },
    RuleDelete {
        id: Uuid,
    },
    CodeFragmentSet {
        fragment: CodeFragment,
    },
    CodeFragmentDelete {
        id: Uuid,
    },
    WeatherCycleSet {
        cycle: WeatherCycle,
    },
    WeatherCycleDelete {
        id: Uuid,
    },
    AmbienceSet {
        zone: AmbienceZone,
    },
    AmbienceDelete {
        id: Uuid,
    },
    PrefabSet {
        prefab: Prefab,
    },
    PrefabDelete {
        id: Uuid,
    },
    RaceSet {
        race: RaceDef,
    },
    RaceDelete {
        id: Uuid,
    },
    TemplateSet {
        template: TemplateInstance,
    },
    TemplateDelete {
        id: Uuid,
    },
    ExtensionSet {
        extension: ExtensionRef,
    },
    ExtensionDelete {
        id: Uuid,
    },
    ExtensionEnable {
        id: Uuid,
        enabled: bool,
    },
    AudioStreamSet {
        stream: AudioStream,
    },
    AudioStreamDelete {
        id: Uuid,
    },
    SetPrice {
        table_id: Uuid,
        key: String,
        label_fa: String,
        price: i64,
    },
    SetPaycheck {
        job_id: Uuid,
        rank_index: u8,
        paycheck: i64,
    },
    AddMissionStep {
        mission_id: Uuid,
        step: MissionStep,
    },
    ReorderSteps {
        mission_id: Uuid,
        step_ids: Vec<Uuid>,
    },
    CatalogToggleFavorite {
        key: String,
    },
    CatalogAddRecent {
        key: String,
    },
    /// Replaces the whole project atomically (snapshot restore / import).
    ReplaceProject {
        ir: Box<Ir>,
    },
    TurfWarSet {
        war: TurfWar,
    },
    TurfWarDelete {
        id: Uuid,
    },
}

enum SystemEdit {
    NotSystem,
    Ok,
}

impl Command {
    fn apply_system_edit(&self, s: &mut Systems) -> SystemEdit {
        match self {
            Command::SetSystems { systems } => {
                *s = (**systems).clone();
            }
            Command::SetAccounts { accounts } => s.accounts = accounts.clone(),
            Command::SetAdmin { admin } => s.admin = admin.clone(),
            Command::SetServerOptions { options } => s.server = options.clone(),
            Command::LayerSet { layer } => {
                if let Some(existing) = s.layers.iter_mut().find(|l| l.id == layer.id) {
                    *existing = layer.clone();
                } else {
                    s.layers.push(layer.clone());
                }
            }
            Command::LayerDelete { id } => s.layers.retain(|l| l.id != *id),
            Command::JobSet { job } => upsert(&mut s.jobs, job.clone()),
            Command::JobDelete { id } => s.jobs.retain(|j| j.id != *id),
            Command::FactionSet { faction } => upsert(&mut s.factions, faction.clone()),
            Command::FactionDelete { id } => s.factions.retain(|f| f.id != *id),
            Command::SetEconomy { economy } => s.economy = economy.clone(),
            Command::ShopSet { shop } => upsert(&mut s.shops, shop.clone()),
            Command::ShopDelete { id } => s.shops.retain(|x| x.id != *id),
            Command::BusinessSet { business } => upsert(&mut s.businesses, business.clone()),
            Command::BusinessDelete { id } => s.businesses.retain(|x| x.id != *id),
            Command::HouseSet { house } => upsert(&mut s.houses, house.clone()),
            Command::HouseDelete { id } => s.houses.retain(|x| x.id != *id),
            Command::SetVehicleSystem { vehicles } => s.vehicles = vehicles.clone(),
            Command::ItemSet { item } => upsert(&mut s.items, item.clone()),
            Command::ItemDelete { id } => s.items.retain(|x| x.id != *id),
            Command::SetInventory { inventory } => s.inventory = inventory.clone(),
            Command::SetPolice { police } => s.police = police.clone(),
            Command::MissionSet { mission } => upsert(&mut s.missions, mission.clone()),
            Command::MissionDelete { id } => s.missions.retain(|x| x.id != *id),
            Command::EventSet { event } => upsert(&mut s.events, event.clone()),
            Command::EventDelete { id } => s.events.retain(|x| x.id != *id),
            Command::DialogSet { dialog } => upsert(&mut s.dialogs, dialog.clone()),
            Command::DialogDelete { id } => s.dialogs.retain(|x| x.id != *id),
            Command::SetDialogField {
                dialog_id,
                title_fa,
                body_fa,
            } => {
                if let Some(d) = s.dialogs.iter_mut().find(|d| d.id == *dialog_id) {
                    if let Some(t) = title_fa {
                        d.title_fa = t.clone();
                    }
                    if let Some(b) = body_fa {
                        d.body_fa = b.clone();
                    }
                }
            }
            Command::MenuSet { menu } => upsert(&mut s.menus, menu.clone()),
            Command::MenuDelete { id } => s.menus.retain(|x| x.id != *id),
            Command::TextdrawSet { textdraw } => upsert(&mut s.textdraws, textdraw.clone()),
            Command::TextdrawDelete { id } => s.textdraws.retain(|x| x.id != *id),
            Command::SetTextdrawElement {
                textdraw_id,
                text_fa,
                x,
                y,
            } => {
                if let Some(td) = s.textdraws.iter_mut().find(|t| t.id == *textdraw_id) {
                    if let Some(t) = text_fa {
                        td.text_fa = t.clone();
                    }
                    if let Some(v) = x {
                        td.x = *v;
                    }
                    if let Some(v) = y {
                        td.y = *v;
                    }
                }
            }
            Command::RuleSet { rule } => upsert(&mut s.rules, rule.clone()),
            Command::RuleDelete { id } => s.rules.retain(|x| x.id != *id),
            Command::CodeFragmentSet { fragment } => {
                upsert(&mut s.code_fragments, fragment.clone())
            }
            Command::CodeFragmentDelete { id } => s.code_fragments.retain(|x| x.id != *id),
            Command::WeatherCycleSet { cycle } => upsert(&mut s.weather_cycles, cycle.clone()),
            Command::WeatherCycleDelete { id } => s.weather_cycles.retain(|x| x.id != *id),
            Command::AmbienceSet { zone } => upsert(&mut s.ambience_zones, zone.clone()),
            Command::AmbienceDelete { id } => s.ambience_zones.retain(|x| x.id != *id),
            Command::PrefabSet { prefab } => upsert(&mut s.prefabs, prefab.clone()),
            Command::PrefabDelete { id } => s.prefabs.retain(|x| x.id != *id),
            Command::RaceSet { race } => upsert(&mut s.races, race.clone()),
            Command::RaceDelete { id } => s.races.retain(|x| x.id != *id),
            Command::TemplateSet { template } => upsert(&mut s.templates, template.clone()),
            Command::TemplateDelete { id } => s.templates.retain(|x| x.id != *id),
            Command::ExtensionSet { extension } => upsert(&mut s.extensions, extension.clone()),
            Command::ExtensionDelete { id } => s.extensions.retain(|x| x.id != *id),
            Command::ExtensionEnable { id, enabled } => {
                if let Some(ext) = s.extensions.iter_mut().find(|x| x.id == *id) {
                    ext.enabled = *enabled;
                }
            }
            Command::AudioStreamSet { stream } => upsert(&mut s.audio_streams, stream.clone()),
            Command::AudioStreamDelete { id } => s.audio_streams.retain(|x| x.id != *id),
            Command::TurfWarSet { war } => upsert(&mut s.turf_wars, war.clone()),
            Command::TurfWarDelete { id } => s.turf_wars.retain(|x| x.id != *id),
            Command::SetPrice {
                table_id,
                key,
                label_fa,
                price,
            } => {
                if let Some(table) = s
                    .economy
                    .price_tables
                    .iter_mut()
                    .find(|t| t.id == *table_id)
                {
                    if let Some(e) = table.entries.iter_mut().find(|e| e.key == *key) {
                        e.price = *price;
                        e.label_fa = label_fa.clone();
                    } else {
                        table.entries.push(PriceEntry {
                            key: key.clone(),
                            label_fa: label_fa.clone(),
                            price: *price,
                        });
                    }
                }
            }
            Command::SetPaycheck {
                job_id,
                rank_index,
                paycheck,
            } => {
                if let Some(job) = s.jobs.iter_mut().find(|j| j.id == *job_id) {
                    if let Some(rank) = job.ranks.get_mut(*rank_index as usize) {
                        rank.paycheck = *paycheck;
                    }
                }
            }
            Command::AddMissionStep { mission_id, step } => {
                if let Some(m) = s.missions.iter_mut().find(|m| m.id == *mission_id) {
                    m.steps.push(step.clone());
                }
            }
            Command::CatalogToggleFavorite { key } => {
                if let Some(pos) = s.catalog_favorites.iter().position(|k| k == key) {
                    s.catalog_favorites.remove(pos);
                } else {
                    s.catalog_favorites.push(key.clone());
                }
            }
            Command::CatalogAddRecent { key } => {
                s.catalog_recent.retain(|k| k != key);
                s.catalog_recent.insert(0, key.clone());
                s.catalog_recent.truncate(12);
            }
            Command::ReorderSteps {
                mission_id,
                step_ids,
            } => {
                if let Some(m) = s.missions.iter_mut().find(|m| m.id == *mission_id) {
                    let mut reordered = Vec::with_capacity(m.steps.len());
                    for id in step_ids {
                        if let Some(st) = m.steps.iter().find(|st| st.id == *id) {
                            reordered.push(st.clone());
                        }
                    }
                    for st in &m.steps {
                        if !reordered.iter().any(|r| r.id == st.id) {
                            reordered.push(st.clone());
                        }
                    }
                    m.steps = reordered;
                }
            }
            _ => return SystemEdit::NotSystem,
        }
        SystemEdit::Ok
    }

    /// Computes the candidate systems after this command, validates the whole
    /// IR with the candidate and returns it. No mutation.
    fn candidate_systems(&self, ir: &Ir) -> Result<Option<Systems>, Vec<Issue>> {
        let mut systems = ir.systems.clone();
        match self.apply_system_edit(&mut systems) {
            SystemEdit::NotSystem => return Ok(None),
            SystemEdit::Ok => {}
        }
        // Specific sanity checks for commands that may silently no-op.
        match self {
            Command::SetDialogField { dialog_id, .. } => {
                if !systems.dialogs.iter().any(|d| d.id == *dialog_id) {
                    return Err(vec![Issue::new(
                        "dialog_not_found",
                        "این دیالوگ پیدا نشد؛ شاید قبلاً حذف شده.",
                    )]);
                }
            }
            Command::SetTextdrawElement { textdraw_id, .. } => {
                if !systems.textdraws.iter().any(|t| t.id == *textdraw_id) {
                    return Err(vec![Issue::new(
                        "textdraw_not_found",
                        "این تکست‌دراو پیدا نشد؛ شاید قبلاً حذف شده.",
                    )]);
                }
            }
            Command::SetPrice { table_id, .. } => {
                if !systems
                    .economy
                    .price_tables
                    .iter()
                    .any(|t| t.id == *table_id)
                {
                    return Err(vec![Issue::new(
                        "price_table_not_found",
                        "جدول قیمت انتخاب‌شده پیدا نشد.",
                    )]);
                }
            }
            Command::SetPaycheck {
                job_id, rank_index, ..
            } => {
                let Some(job) = systems.jobs.iter().find(|j| j.id == *job_id) else {
                    return Err(vec![Issue::new(
                        "job_not_found",
                        "این شغل پیدا نشد؛ شاید قبلاً حذف شده.",
                    )]);
                };
                if (*rank_index as usize) >= job.ranks.len() {
                    return Err(vec![Issue::new("rank_not_found", "این رنک شغل پیدا نشد.")]);
                }
            }
            Command::ExtensionEnable { id, enabled } => {
                let Some(ext) = systems.extensions.iter().find(|e| e.id == *id) else {
                    return Err(vec![Issue::new(
                        "extension_not_found",
                        "این افزونه پیدا نشد؛ شاید قبلاً حذف شده.",
                    )]);
                };
                if *enabled && !ext.approved {
                    return Err(vec![Issue::new(
                        "extension_enable_unapproved",
                        "این افزونه هنوز تأیید نشده؛ اول قابلیت‌هاش رو تأیید کن.",
                    )]);
                }
            }
            Command::AddMissionStep { mission_id, .. }
            | Command::ReorderSteps { mission_id, .. }
                if !systems.missions.iter().any(|m| m.id == *mission_id) =>
            {
                return Err(vec![Issue::new(
                    "mission_not_found",
                    "این مأموریت پیدا نشد؛ شاید قبلاً حذف شده.",
                )]);
            }
            _ => {}
        }
        // Full IR validation runs once at the end of the transaction in
        // CommandBus::execute, so multi-command templates can create nodes and
        // cross-referencing systems together atomically.
        Ok(Some(systems))
    }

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
            Command::CreateNode { entry } => {
                if ir.nodes.contains_key(&entry.id) {
                    return Err(vec![Issue::node(
                        "node_exists",
                        "این شناسه قبلاً توی پروژه هست.",
                        entry.id,
                    )]);
                }
                check_name(&entry.name)?;
                check_transform(entry.node.position(), entry.node.rotation())?;
                Ok(())
            }
            Command::UpdateNode { entry } => {
                check_node_exists(ir, entry.id)?;
                check_name(&entry.name)?;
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
            Command::SetLayer { id, layer } => {
                check_node_exists(ir, *id)?;
                if let Some(lid) = layer {
                    if !ir.systems.layers.iter().any(|l| l.id == *lid) {
                        return Err(vec![Issue::node(
                            "layer_ref_missing",
                            "لایهٔ انتخاب‌شده پیدا نشد.",
                            *id,
                        )]);
                    }
                }
                Ok(())
            }
            Command::SetTarget { .. } | Command::SetDatabase { .. } => Ok(()),
            Command::SetProjectName { name } => check_name(name),
            Command::SetServerOptions { options } => {
                let issues = options.validate();
                if issues.is_empty() {
                    Ok(())
                } else {
                    Err(issues)
                }
            }
            Command::ReplaceProject { ir: next } => {
                if next.project.name.trim().is_empty() {
                    return Err(vec![Issue::new(
                        "empty_name",
                        "اسم پروژه نمی‌تونه خالی باشه.",
                    )]);
                }
                if next.version != crate::ir::IR_VERSION {
                    return Err(vec![Issue::new(
                        "ir_version",
                        "نسخهٔ پروژه واردشده با این نسخهٔ SanForge نمی‌خونه.",
                    )]);
                }
                Ok(())
            }
            Command::LayerDelete { id } => {
                if !ir.systems.layers.iter().any(|l| l.id == *id) {
                    return Err(vec![Issue::new(
                        "layer_not_found",
                        "این لایه پیدا نشد؛ شاید قبلاً حذف شده.",
                    )]);
                }
                if let Some(entry) = ir.nodes.values().find(|n| n.layer == Some(*id)) {
                    return Err(vec![Issue::node(
                        "layer_in_use",
                        "این لایه هنوز آیتم داره؛ اول آیتم‌هاش رو به لایهٔ دیگه بده یا حذفشون کن.",
                        entry.id,
                    )]);
                }
                Ok(())
            }
            _ => {
                if let Some(res) = self.candidate_systems(ir)? {
                    let _ = res;
                    return Ok(());
                }
                Ok(())
            }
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
                        layer: None,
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
                        layer: None,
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
                        layer: None,
                    },
                );
                Command::RemoveNode { id: *id }
            }
            Command::CreateNode { entry } => {
                ir.nodes.insert(entry.id, entry.clone());
                Command::RemoveNode { id: entry.id }
            }
            Command::UpdateNode { entry } => {
                let old = ir.nodes.insert(entry.id, entry.clone()).expect("checked");
                Command::RestoreNode { node: old }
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
            Command::SetLayer { id, layer } => {
                let entry = ir.nodes.get_mut(id).expect("checked above");
                let old = std::mem::replace(&mut entry.layer, *layer);
                Command::SetLayer {
                    id: *id,
                    layer: old,
                }
            }
            Command::SetTarget { target } => {
                let old = ir.project.target;
                ir.project.target = *target;
                Command::SetTarget { target: old }
            }
            Command::SetDatabase { database } => {
                let old = ir.project.database;
                ir.project.database = *database;
                Command::SetDatabase { database: old }
            }
            Command::SetProjectName { name } => {
                let old = std::mem::replace(&mut ir.project.name, name.clone());
                Command::SetProjectName { name: old }
            }
            Command::SetServerOptions { options } => {
                let old = std::mem::replace(&mut ir.systems.server, options.clone());
                Command::SetServerOptions { options: old }
            }
            Command::ReplaceProject { ir: next } => {
                let old = std::mem::replace(ir, (**next).clone());
                Command::ReplaceProject { ir: Box::new(old) }
            }
            _ => {
                let old = ir.systems.clone();
                let new_systems = self
                    .candidate_systems(ir)?
                    .expect("system command returns candidate");
                ir.systems = new_systems;
                Command::SetSystems {
                    systems: Box::new(old),
                }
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
            | Command::RenameNode { id, .. }
            | Command::SetLayer { id, .. } => vec![*id],
            Command::CreateNode { entry } => vec![entry.id],
            Command::UpdateNode { entry } => vec![entry.id],
            Command::RestoreNode { node } => vec![node.id],
            _ => vec![],
        }
    }

    pub fn label_fa(&self) -> String {
        match self {
            Command::PlaceObject { name, .. } => format!("گذاشتن آبجکت «{name}»"),
            Command::PlaceVehicle { name, .. } => format!("گذاشتن ماشین «{name}»"),
            Command::PlaceSpawn { name, .. } => format!("ساختن اسپاون «{name}»"),
            Command::CreateNode { entry } => format!("ساختن «{}»", entry.name),
            Command::UpdateNode { entry } => format!("ویرایش «{}»", entry.name),
            Command::RestoreNode { node } => format!("برگردوندن «{}»", node.name),
            Command::RemoveNode { .. } => "حذف آیتم".to_string(),
            Command::MoveNode { .. } => "جابه‌جایی آیتم".to_string(),
            Command::RotateNode { .. } => "چرخوندن آیتم".to_string(),
            Command::RenameNode { .. } => "تغییر اسم آیتم".to_string(),
            Command::SetLayer { .. } => "تغییر لایهٔ آیتم".to_string(),
            Command::SetTarget { target } => match target {
                Target::OpenMp => "هدف: open.mp".to_string(),
                Target::Classic => "هدف: SA-MP کلاسیک".to_string(),
            },
            Command::SetDatabase { database } => match database {
                DatabaseKind::Sqlite => "دیتابیس: SQLite".to_string(),
                DatabaseKind::Mysql => "دیتابیس: MySQL".to_string(),
            },
            Command::SetServerOptions { .. } => "تنظیمات سرور open.mp".to_string(),
            Command::SetProjectName { .. } => "تغییر اسم پروژه".to_string(),
            Command::SetSystems { .. } => "تغییر تنظیمات سیستم‌ها".to_string(),
            Command::SetAccounts { .. } => "تنظیمات حساب کاربری".to_string(),
            Command::SetAdmin { .. } => "تنظیمات مدیریت و ضدتقلب".to_string(),
            Command::LayerSet { layer } => format!("ذخیرهٔ لایهٔ «{}»", layer.name_fa),
            Command::LayerDelete { .. } => "حذف لایه".to_string(),
            Command::JobSet { job } => format!("ذخیرهٔ شغل «{}»", job.name_fa),
            Command::JobDelete { .. } => "حذف شغل".to_string(),
            Command::FactionSet { faction } => format!("ذخیرهٔ دستهٔ «{}»", faction.name_fa),
            Command::FactionDelete { .. } => "حذف دسته".to_string(),
            Command::SetEconomy { .. } => "تنظیمات اقتصاد".to_string(),
            Command::ShopSet { shop } => format!("ذخیرهٔ فروشگاه «{}»", shop.name_fa),
            Command::ShopDelete { .. } => "حذف فروشگاه".to_string(),
            Command::BusinessSet { business } => format!("ذخیرهٔ کسب‌وکار «{}»", business.name_fa),
            Command::BusinessDelete { .. } => "حذف کسب‌وکار".to_string(),
            Command::HouseSet { house } => format!("ذخیرهٔ خانهٔ «{}»", house.name_fa),
            Command::HouseDelete { .. } => "حذف خانه".to_string(),
            Command::SetVehicleSystem { .. } => "تنظیمات سیستم ماشین‌ها".to_string(),
            Command::ItemSet { item } => format!("ذخیرهٔ آیتم «{}»", item.name_fa),
            Command::ItemDelete { .. } => "حذف آیتم".to_string(),
            Command::SetInventory { .. } => "تنظیمات کوله‌پشتی".to_string(),
            Command::SetPolice { .. } => "تنظیمات پلیس و زندان".to_string(),
            Command::MissionSet { mission } => format!("ذخیرهٔ مأموریت «{}»", mission.name_fa),
            Command::MissionDelete { .. } => "حذف مأموریت".to_string(),
            Command::EventSet { event } => format!("ذخیرهٔ رویداد «{}»", event.name_fa),
            Command::EventDelete { .. } => "حذف رویداد".to_string(),
            Command::DialogSet { dialog } => format!("ذخیرهٔ دیالوگ «{}»", dialog.name_fa),
            Command::DialogDelete { .. } => "حذف دیالوگ".to_string(),
            Command::SetDialogField { .. } => "ویرایش دیالوگ".to_string(),
            Command::MenuSet { menu } => format!("ذخیرهٔ منوی «{}»", menu.name_fa),
            Command::MenuDelete { .. } => "حذف منو".to_string(),
            Command::TextdrawSet { textdraw } => format!("ذخیرهٔ تکست‌دراو «{}»", textdraw.name_fa),
            Command::TextdrawDelete { .. } => "حذف تکست‌دراو".to_string(),
            Command::SetTextdrawElement { .. } => "ویرایش تکست‌دراو".to_string(),
            Command::RuleSet { rule } => format!("ذخیرهٔ قانون «{}»", rule.name_fa),
            Command::RuleDelete { .. } => "حذف قانون".to_string(),
            Command::CodeFragmentSet { fragment } => {
                format!("ذخیرهٔ قطعهٔ کد «{}»", fragment.name_fa)
            }
            Command::CodeFragmentDelete { .. } => "حذف قطعهٔ کد".to_string(),
            Command::WeatherCycleSet { cycle } => format!("ذخیرهٔ چرخهٔ آب‌وهوا «{}»", cycle.name_fa),
            Command::WeatherCycleDelete { .. } => "حذف چرخهٔ آب‌وهوا".to_string(),
            Command::AmbienceSet { zone } => format!("ذخیرهٔ حال‌وهوای «{}»", zone.name_fa),
            Command::AmbienceDelete { .. } => "حذف حال‌وهوای منطقه".to_string(),
            Command::PrefabSet { prefab } => format!("ذخیرهٔ پریفب «{}»", prefab.name_fa),
            Command::PrefabDelete { .. } => "حذف پریفب".to_string(),
            Command::RaceSet { race } => format!("ذخیرهٔ مسابقهٔ «{}»", race.name_fa),
            Command::RaceDelete { .. } => "حذف مسابقه".to_string(),
            Command::TemplateSet { template } => format!("ذخیرهٔ قالب «{}»", template.name_fa),
            Command::TemplateDelete { .. } => "حذف قالب".to_string(),
            Command::ExtensionSet { extension } => format!("ذخیرهٔ افزونهٔ «{}»", extension.name_fa),
            Command::ExtensionDelete { .. } => "حذف افزونه".to_string(),
            Command::ExtensionEnable { enabled, .. } => {
                if *enabled {
                    "فعال‌سازی افزونه".to_string()
                } else {
                    "غیرفعال‌سازی افزونه".to_string()
                }
            }
            Command::AudioStreamSet { stream } => format!("ذخیرهٔ استریم «{}»", stream.name_fa),
            Command::AudioStreamDelete { .. } => "حذف استریم صدا".to_string(),
            Command::SetPrice { label_fa, .. } => format!("تغییر قیمت «{label_fa}»"),
            Command::SetPaycheck { .. } => "تغییر حقوق شغل".to_string(),
            Command::AddMissionStep { step, .. } => format!("افزودن مرحلهٔ «{}»", step.title_fa),
            Command::ReorderSteps { .. } => "جابه‌جایی مرحله‌های مأموریت".to_string(),
            Command::CatalogToggleFavorite { .. } => "علاقه‌مندی کاتالوگ".to_string(),
            Command::CatalogAddRecent { .. } => "ثبت اخیر کاتالوگ".to_string(),
            Command::ReplaceProject { .. } => "جایگزینی کل پروژه".to_string(),
            Command::TurfWarSet { war } => format!("ذخیرهٔ جنگ قلمرو «{}»", war.name_fa),
            Command::TurfWarDelete { .. } => "حذف جنگ قلمرو".to_string(),
        }
    }
}

#[allow(dead_code)]
fn _unused_helpers_keep_clippy_quiet() {
    let mut list: Vec<LayerDef> = vec![];
    let _ = remove_by_id(&mut list, Uuid::nil());
    let _ = touch_pos(Vec3::new(0.0, 0.0, 0.0), "تست");
}
