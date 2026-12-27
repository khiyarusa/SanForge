//! Deep RP system models stored inside the single IR (stages 10–48).
//!
//! Every system is open, editable data. All mutations go through typed
//! commands on the Command Bus; validation runs before codegen.

use crate::ir::{
    Issue, Vec3, MAX_DIALOG_CHARS, MAX_GLOBAL_TEXTDRAWS, MAX_PLAYER_TEXTDRAWS, SKIN_MAX, SKIN_MIN,
    VEHICLE_MODEL_MAX, VEHICLE_MODEL_MIN,
};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use uuid::Uuid;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ZoneKind {
    Gang,
    Safe,
    NoDrive,
    Streaming,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PointKind {
    Bank,
    Atm,
    Police,
    Hospital,
    Garage,
    Tuning,
    Government,
    News,
}

impl PointKind {
    pub fn label_fa(self) -> &'static str {
        match self {
            PointKind::Bank => "بانک",
            PointKind::Atm => "عابربانک",
            PointKind::Police => "کلانتری",
            PointKind::Hospital => "بیمارستان",
            PointKind::Garage => "گاراژ",
            PointKind::Tuning => "کارگاه تیونینگ",
            PointKind::Government => "ساختمان دولتی",
            PointKind::News => "خبرگزاری",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct LayerDef {
    pub id: Uuid,
    pub name_fa: String,
    pub color: u32,
    pub visible: bool,
    pub locked: bool,
    pub stream_distance: f32,
    pub stream_rate: u32,
}

impl Default for LayerDef {
    fn default() -> Self {
        Self {
            id: Uuid::nil(),
            name_fa: "لایه".into(),
            color: 0x4fd1c5,
            visible: true,
            locked: false,
            stream_distance: 250.0,
            stream_rate: 1000,
        }
    }
}

// ---------------------------------------------------------------------------
// Accounts / admin
// ---------------------------------------------------------------------------

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct AccountConfig {
    pub enabled: bool,
    pub require_login: bool,
    pub max_characters: u8,
    pub password_min_len: u8,
    pub spawn_selection: bool,
    pub save_interval_s: u32,
    pub max_admin_level: u8,
    pub sql_parameterized: bool,
}

impl Default for AccountConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            require_login: true,
            max_characters: 3,
            password_min_len: 8,
            spawn_selection: true,
            save_interval_s: 300,
            max_admin_level: 5,
            sql_parameterized: true,
        }
    }
}

/// Stage 70: server/export options for open.mp-first, classic-compatible
/// component-aware config generation.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct ServerOptions {
    pub max_players: u16,
    /// open.mp `language` config value (empty = server default).
    pub language: String,
    /// open.mp-only per-player weather (`SetPlayerWeather`); classic falls back
    /// to global `SetWeather` with a clear warning.
    pub per_player_weather: bool,
    /// open.mp `CreateObject` draw distance; classic ignores it with a warning.
    pub object_draw_distance: f32,
}

impl Default for ServerOptions {
    fn default() -> Self {
        Self {
            max_players: 50,
            language: String::new(),
            per_player_weather: true,
            object_draw_distance: 300.0,
        }
    }
}

impl ServerOptions {
    pub fn validate(&self) -> Vec<Issue> {
        let mut issues = Vec::new();
        if self.max_players == 0 || self.max_players > 1000 {
            issues.push(Issue::new(
                "server_max_players_invalid",
                "تعداد بازیکن‌های سرور باید بین ۱ تا ۱۰۰۰ باشه.",
            ));
        }
        let lang = self.language.trim();
        if lang.len() > 32
            || !lang
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        {
            issues.push(Issue::new(
                "server_language_invalid",
                "زبان سرور باید خالی یا کد کوتاه انگلیسی مثل fa یا en باشه.",
            ));
        }
        if !self.object_draw_distance.is_finite()
            || !(50.0..=2000.0).contains(&self.object_draw_distance)
        {
            issues.push(Issue::new(
                "server_object_draw_distance_invalid",
                "فاصلهٔ نمایش آبجکت‌ها باید بین ۵۰ تا ۲۰۰۰ متر باشه.",
            ));
        }
        issues
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct AdminConfig {
    pub enabled: bool,
    pub default_level: u8,
    pub owner_level: u8,
    pub reports_enabled: bool,
    pub spectate_enabled: bool,
    pub freeze_enabled: bool,
    pub jail_enabled: bool,
    pub anti_cheat_money_delta: i64,
    pub anti_cheat_max_speed_kmh: f32,
    pub anti_cheat_weapon_check: bool,
    pub anti_cheat_teleport_distance: f32,
    pub warn_history_limit: u8,
}

impl Default for AdminConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            default_level: 0,
            owner_level: 5,
            reports_enabled: true,
            spectate_enabled: true,
            freeze_enabled: true,
            jail_enabled: true,
            anti_cheat_money_delta: 1_000_000,
            anti_cheat_max_speed_kmh: 420.0,
            anti_cheat_weapon_check: true,
            anti_cheat_teleport_distance: 900.0,
            warn_history_limit: 10,
        }
    }
}

// ---------------------------------------------------------------------------
// Jobs / factions
// ---------------------------------------------------------------------------

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct JobRank {
    pub level: u8,
    pub title_fa: String,
    pub paycheck: i64,
    pub skin: u16,
}

impl Default for JobRank {
    fn default() -> Self {
        Self {
            level: 1,
            title_fa: "کارآموز".into(),
            paycheck: 500,
            skin: 0,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct WorkPoint {
    pub label_fa: String,
    pub pos: Vec3,
    pub radius: f32,
    pub vehicle_model: Option<u32>,
}

impl Default for WorkPoint {
    fn default() -> Self {
        Self {
            label_fa: "نقطهٔ کار".into(),
            pos: Vec3::new(0.0, 0.0, 0.0),
            radius: 3.0,
            vehicle_model: None,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Job {
    pub id: Uuid,
    pub name_fa: String,
    pub enabled: bool,
    pub ranks: Vec<JobRank>,
    pub work_points: Vec<WorkPoint>,
    pub uniform_skin: Option<u16>,
    pub duty_vehicle: Option<u32>,
    pub description_fa: String,
}

impl Default for Job {
    fn default() -> Self {
        Self {
            id: Uuid::nil(),
            name_fa: "شغل".into(),
            enabled: true,
            ranks: vec![JobRank::default()],
            work_points: vec![],
            uniform_skin: None,
            duty_vehicle: None,
            description_fa: String::new(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FactionKind {
    Police,
    Medical,
    Government,
    Gang,
    Mafia,
    News,
    Mechanic,
    Other,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct FactionRank {
    pub level: u8,
    pub title_fa: String,
    pub permissions: Vec<String>,
    pub salary: i64,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct FactionVehicle {
    pub model: u32,
    pub pos: Vec3,
    pub color1: u8,
    pub color2: u8,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Faction {
    pub id: Uuid,
    pub name_fa: String,
    pub kind: FactionKind,
    pub enabled: bool,
    pub ranks: Vec<FactionRank>,
    pub hq: Vec3,
    pub vehicles: Vec<FactionVehicle>,
    pub treasury: i64,
    pub turfs: Vec<Uuid>,
    pub description_fa: String,
}

impl Default for Faction {
    fn default() -> Self {
        Self {
            id: Uuid::nil(),
            name_fa: "دسته".into(),
            kind: FactionKind::Other,
            enabled: true,
            ranks: vec![FactionRank {
                level: 1,
                title_fa: "عضو".into(),
                permissions: vec!["basic".into()],
                salary: 300,
            }],
            hq: Vec3::new(0.0, 0.0, 0.0),
            vehicles: vec![],
            treasury: 0,
            turfs: vec![],
            description_fa: String::new(),
        }
    }
}

// ---------------------------------------------------------------------------
// Economy / shops / businesses
// ---------------------------------------------------------------------------

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct PriceEntry {
    pub key: String,
    pub label_fa: String,
    pub price: i64,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct PriceTable {
    pub id: Uuid,
    pub name_fa: String,
    pub entries: Vec<PriceEntry>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct EconomyConfig {
    pub enabled: bool,
    pub starting_money: i64,
    pub starting_bank: i64,
    pub paycheck_interval_s: u32,
    pub tax_percent: f32,
    pub inflation_percent: f32,
    pub atm_enabled: bool,
    pub bank_interest_bps: u32,
    pub anti_dupe_checks: bool,
    pub price_tables: Vec<PriceTable>,
}

impl Default for EconomyConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            starting_money: 5_000,
            starting_bank: 0,
            paycheck_interval_s: 3600,
            tax_percent: 5.0,
            inflation_percent: 0.0,
            atm_enabled: true,
            bank_interest_bps: 25,
            anti_dupe_checks: true,
            price_tables: vec![],
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ShopKind {
    TwentyFourSeven,
    GunShop,
    Clothes,
    Food,
    Dealership,
    Tuning,
}

impl ShopKind {
    pub fn label_fa(self) -> &'static str {
        match self {
            ShopKind::TwentyFourSeven => "سوپرمارکت",
            ShopKind::GunShop => "اسلحه‌فروشی",
            ShopKind::Clothes => "لباس‌فروشی",
            ShopKind::Food => "رستوران",
            ShopKind::Dealership => "نمایشگاه ماشین",
            ShopKind::Tuning => "کارگاه تیونینگ",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct ShopStock {
    pub item_id: Option<Uuid>,
    pub name_fa: String,
    pub price: i64,
    pub stock: u32,
    pub restock_amount: u32,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Shop {
    pub id: Uuid,
    pub name_fa: String,
    pub kind: ShopKind,
    pub pos: Vec3,
    pub interior: u16,
    pub enabled: bool,
    pub stock: Vec<ShopStock>,
    pub owner_business: Option<Uuid>,
    pub restock_interval_s: u32,
    pub entrance_node: Option<Uuid>,
}

impl Default for Shop {
    fn default() -> Self {
        Self {
            id: Uuid::nil(),
            name_fa: "فروشگاه".into(),
            kind: ShopKind::TwentyFourSeven,
            pos: Vec3::new(0.0, 0.0, 0.0),
            interior: 0,
            enabled: true,
            stock: vec![],
            owner_business: None,
            restock_interval_s: 600,
            entrance_node: None,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Business {
    pub id: Uuid,
    pub name_fa: String,
    pub kind_fa: String,
    pub pos: Vec3,
    pub price: i64,
    pub income_per_hour: i64,
    pub for_sale: bool,
    pub owner: String,
    pub enabled: bool,
}

impl Default for Business {
    fn default() -> Self {
        Self {
            id: Uuid::nil(),
            name_fa: "کسب‌وکار".into(),
            kind_fa: "فروشگاه".into(),
            pos: Vec3::new(0.0, 0.0, 0.0),
            price: 50_000,
            income_per_hour: 1_500,
            for_sale: true,
            owner: String::new(),
            enabled: true,
        }
    }
}

// ---------------------------------------------------------------------------
// Houses / vehicles / inventory
// ---------------------------------------------------------------------------

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct FurnitureItem {
    pub name_fa: String,
    pub model: u32,
    pub pos: Vec3,
    pub rot: Vec3,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct House {
    pub id: Uuid,
    pub name_fa: String,
    pub pos: Vec3,
    pub interior_id: u16,
    pub interior_node: Option<Uuid>,
    pub price: i64,
    pub rent: i64,
    pub owner: String,
    pub for_sale: bool,
    pub locked: bool,
    pub keys: Vec<String>,
    pub furniture: Vec<FurnitureItem>,
    pub vehicle_models: Vec<u32>,
    pub enabled: bool,
}

impl Default for House {
    fn default() -> Self {
        Self {
            id: Uuid::nil(),
            name_fa: "خانه".into(),
            pos: Vec3::new(0.0, 0.0, 0.0),
            interior_id: 0,
            interior_node: None,
            price: 100_000,
            rent: 2_500,
            owner: String::new(),
            for_sale: true,
            locked: true,
            keys: vec![],
            furniture: vec![],
            vehicle_models: vec![],
            enabled: true,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Dealership {
    pub id: Uuid,
    pub name_fa: String,
    pub pos: Vec3,
    pub models: Vec<u32>,
    pub enabled: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct VehiclePool {
    pub id: Uuid,
    pub name_fa: String,
    pub faction: Option<Uuid>,
    pub job: Option<Uuid>,
    pub models: Vec<u32>,
    pub pos: Vec3,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct VehicleSystemConfig {
    pub enabled: bool,
    pub fuel_enabled: bool,
    pub fuel_capacity_l: f32,
    pub fuel_consumption_per_km: f32,
    pub repair_cost_per_hp: i64,
    pub tuning_enabled: bool,
    pub insurance_enabled: bool,
    pub insurance_rate_percent: f32,
    pub impound_fee: i64,
    pub ownership_enabled: bool,
    pub dealerships: Vec<Dealership>,
    pub pools: Vec<VehiclePool>,
}

impl Default for VehicleSystemConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            fuel_enabled: true,
            fuel_capacity_l: 50.0,
            fuel_consumption_per_km: 0.12,
            repair_cost_per_hp: 50,
            tuning_enabled: true,
            insurance_enabled: true,
            insurance_rate_percent: 4.0,
            impound_fee: 1_500,
            ownership_enabled: true,
            dealerships: vec![],
            pools: vec![],
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ItemEffect {
    #[default]
    None,
    Heal {
        amount: u16,
    },
    Armor {
        amount: u16,
    },
    Money {
        amount: i64,
    },
    Weapon {
        weapon_id: u32,
        ammo: u16,
    },
    Food {
        hunger: u16,
    },
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct ItemDef {
    pub id: Uuid,
    pub name_fa: String,
    pub category_fa: String,
    pub weight: f32,
    pub max_stack: u32,
    pub usable: bool,
    pub effect: ItemEffect,
    pub price: i64,
    pub description_fa: String,
}

impl Default for ItemDef {
    fn default() -> Self {
        Self {
            id: Uuid::nil(),
            name_fa: "آیتم".into(),
            category_fa: "عمومی".into(),
            weight: 1.0,
            max_stack: 10,
            usable: false,
            effect: ItemEffect::None,
            price: 100,
            description_fa: String::new(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct InventoryConfig {
    pub enabled: bool,
    pub max_slots: u16,
    pub max_weight: f32,
    pub drop_pickups: bool,
    pub trade_enabled: bool,
    pub backpack_upgrades: Vec<u16>,
}

impl Default for InventoryConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            max_slots: 24,
            max_weight: 40.0,
            drop_pickups: true,
            trade_enabled: true,
            backpack_upgrades: vec![12, 24, 40],
        }
    }
}

// ---------------------------------------------------------------------------
// Police / missions / events
// ---------------------------------------------------------------------------

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct JailCell {
    pub id: Uuid,
    pub name_fa: String,
    pub pos: Vec3,
    pub interior: u16,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct PoliceConfig {
    pub enabled: bool,
    pub wanted_max_stars: u8,
    pub jail_pos: Vec3,
    pub jail_interior: u16,
    pub jail_seconds_per_star: u32,
    pub bail_per_star: i64,
    pub fine_per_star: i64,
    pub dispatch_enabled: bool,
    pub roadblocks_enabled: bool,
    pub spike_strips_enabled: bool,
    pub police_faction: Option<Uuid>,
    pub cells: Vec<JailCell>,
}

impl Default for PoliceConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            wanted_max_stars: 6,
            jail_pos: Vec3::new(0.0, 0.0, 0.0),
            jail_interior: 0,
            jail_seconds_per_star: 60,
            bail_per_star: 1_000,
            fine_per_star: 500,
            dispatch_enabled: true,
            roadblocks_enabled: true,
            spike_strips_enabled: true,
            police_faction: None,
            cells: vec![],
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum MissionStepKind {
    GoTo { pos: Vec3, radius: f32 },
    Collect { item_id: Option<Uuid>, count: u32 },
    Deliver { pos: Vec3 },
    Defend { pos: Vec3, seconds: u32 },
}

impl Default for MissionStepKind {
    fn default() -> Self {
        MissionStepKind::GoTo {
            pos: Vec3::new(0.0, 0.0, 0.0),
            radius: 4.0,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct MissionStep {
    pub id: Uuid,
    pub title_fa: String,
    pub kind: MissionStepKind,
    pub timer_s: Option<u32>,
    pub reward_money: i64,
    pub reward_item: Option<Uuid>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Mission {
    pub id: Uuid,
    pub name_fa: String,
    pub description_fa: String,
    pub steps: Vec<MissionStep>,
    pub reward_money: i64,
    pub required_faction: Option<Uuid>,
    pub required_job: Option<Uuid>,
    pub repeatable: bool,
    pub enabled: bool,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EventKind {
    Race,
    Derby,
    TreasureHunt,
    GangWar,
    Custom,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct EventDef {
    pub id: Uuid,
    pub name_fa: String,
    pub kind: EventKind,
    pub start_clock: String,
    pub interval_s: u32,
    pub pos: Vec3,
    pub reward: i64,
    pub enabled: bool,
}

impl Default for EventDef {
    fn default() -> Self {
        Self {
            id: Uuid::nil(),
            name_fa: "رویداد".into(),
            kind: EventKind::Custom,
            start_clock: "20:00".into(),
            interval_s: 3600,
            pos: Vec3::new(0.0, 0.0, 0.0),
            reward: 10_000,
            enabled: true,
        }
    }
}

// ---------------------------------------------------------------------------
// Dialogs / menus / textdraws
// ---------------------------------------------------------------------------

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DialogKind {
    List,
    Input,
    Message,
    Tablist,
}

impl DialogKind {
    pub fn style_const(self) -> &'static str {
        match self {
            DialogKind::List => "DIALOG_STYLE_LIST",
            DialogKind::Input => "DIALOG_STYLE_INPUT",
            DialogKind::Message => "DIALOG_STYLE_MSGBOX",
            DialogKind::Tablist => "DIALOG_STYLE_TABLIST",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct DialogItem {
    pub text_fa: String,
    pub action: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct DialogDef {
    pub id: Uuid,
    pub name_fa: String,
    pub kind: DialogKind,
    pub title_fa: String,
    pub body_fa: String,
    pub button_ok_fa: String,
    pub button_cancel_fa: String,
    pub items: Vec<DialogItem>,
    pub enabled: bool,
}

impl Default for DialogDef {
    fn default() -> Self {
        Self {
            id: Uuid::nil(),
            name_fa: "دیالوگ".into(),
            kind: DialogKind::Message,
            title_fa: "پیام".into(),
            body_fa: String::new(),
            button_ok_fa: "باشه".into(),
            button_cancel_fa: "بستن".into(),
            items: vec![],
            enabled: true,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct MenuDef {
    pub id: Uuid,
    pub name_fa: String,
    pub title_fa: String,
    pub items: Vec<String>,
    pub enabled: bool,
}

impl Default for MenuDef {
    fn default() -> Self {
        Self {
            id: Uuid::nil(),
            name_fa: "منو".into(),
            title_fa: "منو".into(),
            items: vec![],
            enabled: true,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct TextdrawDef {
    pub id: Uuid,
    pub name_fa: String,
    pub text_fa: String,
    pub x: f32,
    pub y: f32,
    pub letter_size_x: f32,
    pub letter_size_y: f32,
    pub text_size_x: f32,
    pub text_size_y: f32,
    pub color: u32,
    pub alignment: u8,
    pub use_box: bool,
    pub box_color: u32,
    pub box_size_x: f32,
    pub box_size_y: f32,
    pub font: u8,
    pub outline: u8,
    pub shadow: u8,
    pub player_specific: bool,
    pub show_on_spawn: bool,
    pub enabled: bool,
}

impl Default for TextdrawDef {
    fn default() -> Self {
        Self {
            id: Uuid::nil(),
            name_fa: "تکست‌دراو".into(),
            text_fa: "SanForge".into(),
            x: 20.0,
            y: 20.0,
            letter_size_x: 0.35,
            letter_size_y: 1.2,
            text_size_x: 200.0,
            text_size_y: 40.0,
            color: 0xffffffff,
            alignment: 1,
            use_box: true,
            box_color: 0x000000aa,
            box_size_x: 240.0,
            box_size_y: 48.0,
            font: 1,
            outline: 1,
            shadow: 0,
            player_specific: false,
            show_on_spawn: true,
            enabled: true,
        }
    }
}

// ---------------------------------------------------------------------------
// Logic rules / code fragments / layers / atmosphere / prefabs / misc
// ---------------------------------------------------------------------------

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RuleTrigger {
    #[default]
    OnPlayerSpawn,
    OnEnterVehicle,
    OnCommand {
        command: String,
    },
    OnTimer {
        interval_s: u32,
    },
    OnPickup {
        pickup_id: Uuid,
    },
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RuleCondition {
    MoneyAtLeast { amount: i64 },
    MoneyLessThan { amount: i64 },
    FactionIs { faction_id: Uuid },
    JobIs { job_id: Uuid },
    Always,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RuleAction {
    GiveMoney { amount: i64 },
    TakeMoney { amount: i64 },
    SendMessage { text_fa: String },
    SetHealth { health: f32 },
    GiveItem { item_id: Uuid, count: u32 },
    Teleport { pos: Vec3, interior: u16 },
    SetWanted { stars: u8 },
    OpenDialog { dialog_id: Uuid },
    ShowTextdraw { textdraw_id: Uuid },
    SetWeather { weather: u8 },
    SetTime { hour: u8, minute: u8 },
    StartMission { mission_id: Uuid },
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct LogicRule {
    pub id: Uuid,
    pub name_fa: String,
    pub trigger: RuleTrigger,
    pub conditions: Vec<RuleCondition>,
    pub actions: Vec<RuleAction>,
    pub enabled: bool,
}

impl Default for LogicRule {
    fn default() -> Self {
        Self {
            id: Uuid::nil(),
            name_fa: "قانون".into(),
            trigger: RuleTrigger::OnPlayerSpawn,
            conditions: vec![RuleCondition::Always],
            actions: vec![],
            enabled: true,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct LogicBlock {
    pub id: String,
    pub kind: String,
    pub label_fa: String,
    pub children: Vec<LogicBlock>,
}

impl Default for LogicBlock {
    fn default() -> Self {
        Self {
            id: String::new(),
            kind: "block".into(),
            label_fa: String::new(),
            children: vec![],
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct CodeFragment {
    pub id: Uuid,
    pub name_fa: String,
    pub region_name: String,
    pub code: String,
    pub enabled: bool,
}

impl Default for CodeFragment {
    fn default() -> Self {
        Self {
            id: Uuid::nil(),
            name_fa: "قطعهٔ کد".into(),
            region_name: "user_region".into(),
            code: String::new(),
            enabled: true,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct TemplateInstance {
    pub id: Uuid,
    pub template_id: String,
    pub name_fa: String,
    pub enabled: bool,
}

impl Default for TemplateInstance {
    fn default() -> Self {
        Self {
            id: Uuid::nil(),
            template_id: "blank".into(),
            name_fa: "قالب".into(),
            enabled: true,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct ExtensionRef {
    pub id: Uuid,
    pub extension_id: String,
    pub name_fa: String,
    pub kind: String,
    pub capabilities: Vec<String>,
    pub approved: bool,
    pub enabled: bool,
    pub source_json: String,
}

impl Default for ExtensionRef {
    fn default() -> Self {
        Self {
            id: Uuid::nil(),
            extension_id: "ext".into(),
            name_fa: "افزونه".into(),
            kind: "template".into(),
            capabilities: vec!["command.propose".into()],
            approved: false,
            enabled: false,
            source_json: "{}".into(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct WeatherCycle {
    pub id: Uuid,
    pub name_fa: String,
    pub weathers: Vec<u8>,
    pub interval_s: u32,
    pub enabled: bool,
}

impl Default for WeatherCycle {
    fn default() -> Self {
        Self {
            id: Uuid::nil(),
            name_fa: "چرخهٔ آب‌وهوا".into(),
            weathers: vec![0, 1, 2],
            interval_s: 600,
            enabled: true,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct AmbienceZone {
    pub id: Uuid,
    pub name_fa: String,
    pub pos: Vec3,
    pub radius: f32,
    pub weather: Option<u8>,
    pub time_hour: Option<u8>,
    pub audio_url: String,
    pub audio_volume: f32,
    pub enabled: bool,
}

impl Default for AmbienceZone {
    fn default() -> Self {
        Self {
            id: Uuid::nil(),
            name_fa: "حال‌وهوای منطقه".into(),
            pos: Vec3::new(0.0, 0.0, 0.0),
            radius: 80.0,
            weather: None,
            time_hour: None,
            audio_url: String::new(),
            audio_volume: 0.6,
            enabled: true,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct PrefabItem {
    pub model: u32,
    pub pos: Vec3,
    pub rot: Vec3,
    pub name_fa: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Prefab {
    pub id: Uuid,
    pub name_fa: String,
    pub category_fa: String,
    pub items: Vec<PrefabItem>,
    pub built_in: bool,
}

impl Default for Prefab {
    fn default() -> Self {
        Self {
            id: Uuid::nil(),
            name_fa: "پریفب".into(),
            category_fa: "عمومی".into(),
            items: vec![],
            built_in: false,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct RaceDef {
    pub id: Uuid,
    pub name_fa: String,
    pub kind: String,
    pub checkpoint_ids: Vec<Uuid>,
    pub lobby_pos: Vec3,
    pub entry_fee: i64,
    pub reward: i64,
    pub min_players: u8,
    pub enabled: bool,
}

impl Default for RaceDef {
    fn default() -> Self {
        Self {
            id: Uuid::nil(),
            name_fa: "مسابقه".into(),
            kind: "race".into(),
            checkpoint_ids: vec![],
            lobby_pos: Vec3::new(0.0, 0.0, 0.0),
            entry_fee: 0,
            reward: 5_000,
            min_players: 2,
            enabled: true,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct AudioStream {
    pub id: Uuid,
    pub name_fa: String,
    pub url: String,
    pub pos: Vec3,
    pub radius: f32,
    pub volume: f32,
    pub enabled: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct TurfWar {
    pub id: Uuid,
    pub name_fa: String,
    pub attacker_faction: Uuid,
    pub defender_faction: Option<Uuid>,
    pub turf_node: Uuid,
    pub start_clock: String,
    pub duration_s: u32,
    pub reward: i64,
    pub enabled: bool,
}

impl Default for TurfWar {
    fn default() -> Self {
        Self {
            id: Uuid::nil(),
            name_fa: "جنگ قلمرو".into(),
            attacker_faction: Uuid::nil(),
            defender_faction: None,
            turf_node: Uuid::nil(),
            start_clock: "22:00".into(),
            duration_s: 900,
            reward: 5_000,
            enabled: true,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Systems {
    pub server: ServerOptions,
    pub accounts: AccountConfig,
    pub admin: AdminConfig,
    pub jobs: Vec<Job>,
    pub factions: Vec<Faction>,
    pub economy: EconomyConfig,
    pub shops: Vec<Shop>,
    pub businesses: Vec<Business>,
    pub houses: Vec<House>,
    pub vehicles: VehicleSystemConfig,
    pub items: Vec<ItemDef>,
    pub inventory: InventoryConfig,
    pub police: PoliceConfig,
    pub missions: Vec<Mission>,
    pub events: Vec<EventDef>,
    pub dialogs: Vec<DialogDef>,
    pub menus: Vec<MenuDef>,
    pub textdraws: Vec<TextdrawDef>,
    pub rules: Vec<LogicRule>,
    pub code_fragments: Vec<CodeFragment>,
    pub layers: Vec<LayerDef>,
    pub weather_cycles: Vec<WeatherCycle>,
    pub ambience_zones: Vec<AmbienceZone>,
    pub prefabs: Vec<Prefab>,
    pub races: Vec<RaceDef>,
    pub templates: Vec<TemplateInstance>,
    pub extensions: Vec<ExtensionRef>,
    pub audio_streams: Vec<AudioStream>,
    /// Stage 11: catalog favorites and recent placements (keys are "kind:id").
    pub catalog_favorites: Vec<String>,
    pub catalog_recent: Vec<String>,
    pub turf_wars: Vec<TurfWar>,
}

fn in_world(p: Vec3) -> bool {
    p.finite() && p.in_world_xy()
}

fn check_uuid_unique(seen: &mut HashSet<Uuid>, id: Uuid, kind: &str, issues: &mut Vec<Issue>) {
    if !seen.insert(id) {
        issues.push(Issue::new(
            "duplicate_id",
            format!("شناسهٔ تکراری توی {kind} هست؛ هر آیتم باید شناسهٔ یکتا داشته باشه."),
        ));
    }
}

fn check_pos(p: Vec3, label: &str, issues: &mut Vec<Issue>) {
    if !in_world(p) {
        issues.push(Issue::new(
            "coord_out_of_world",
            format!("مختصات «{label}» نامعتبر یا بیرون نقشه‌ست."),
        ));
    }
}

fn clean_region(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

impl Systems {
    /// Validates every deep system and cross-reference. Returns Persian issues.
    pub fn validate(&self, ir: &crate::ir::Ir) -> Vec<Issue> {
        let mut issues = Vec::new();
        let mut seen: HashSet<Uuid> = HashSet::new();
        issues.extend(self.server.validate());

        // Layers
        for layer in &self.layers {
            check_uuid_unique(&mut seen, layer.id, "لایه‌ها", &mut issues);
            if layer.name_fa.trim().is_empty() {
                issues.push(Issue::new(
                    "layer_name_empty",
                    "اسم لایه خالیه؛ یک اسم کوتاه براش بذار.",
                ));
            }
            if !layer.stream_distance.is_finite() || layer.stream_distance <= 0.0 {
                issues.push(Issue::new(
                    "layer_stream_distance",
                    "فاصلهٔ استریم لایه باید عدد مثبت باشه.",
                ));
            }
            if layer.stream_rate == 0 {
                issues.push(Issue::new(
                    "layer_stream_rate",
                    "نرخ استریم لایه باید حداقل ۱ باشه.",
                ));
            }
        }
        let layer_ids: HashSet<Uuid> = self.layers.iter().map(|l| l.id).collect();
        for (id, entry) in &ir.nodes {
            if let Some(lid) = entry.layer {
                if !layer_ids.contains(&lid) {
                    issues.push(Issue::node(
                        "layer_ref_missing",
                        "لایهٔ این آیتم پیدا نشد؛ یا لایه رو برگردون یا آیتم رو به لایهٔ دیگه بده.",
                        *id,
                    ));
                }
            }
        }

        // Accounts
        if self.accounts.enabled {
            if self.accounts.password_min_len < 6 {
                issues.push(Issue::new(
                    "password_too_short",
                    "حداقل طول رمز عبور نباید کمتر از ۶ باشه.",
                ));
            }
            if self.accounts.max_characters == 0 {
                issues.push(Issue::new(
                    "no_character_slots",
                    "تعداد اسلات کاراکتر صفره؛ حداقل یکی لازمه.",
                ));
            }
            if !self.accounts.sql_parameterized {
                issues.push(Issue::new(
                    "sql_not_parameterized",
                    "کوئری‌های اکانت باید پارامتری باشن تا جلوی تزریق SQL گرفته بشه.",
                ));
            }
        }
        if self.admin.enabled {
            if self.admin.owner_level == 0 || self.admin.owner_level < self.admin.default_level {
                issues.push(Issue::new(
                    "admin_levels_invalid",
                    "سطح مدیر اصلی باید بزرگ‌تر از سطح پیش‌فرض و بیشتر از صفر باشه.",
                ));
            }
            if !self.admin.anti_cheat_max_speed_kmh.is_finite()
                || self.admin.anti_cheat_max_speed_kmh < 50.0
            {
                issues.push(Issue::new(
                    "anticheat_speed_invalid",
                    "سقف سرعت ضدتقلب خیلی کمه؛ حداقل ۵۰ کیلومتر بر ساعت بذار.",
                ));
            }
        }

        // Jobs
        let mut job_ids = HashSet::new();
        for job in &self.jobs {
            check_uuid_unique(&mut seen, job.id, "شغل‌ها", &mut issues);
            job_ids.insert(job.id);
            if job.name_fa.trim().is_empty() {
                issues.push(Issue::new(
                    "job_name_empty",
                    "اسم شغل خالیه؛ یک اسم واضح براش بذار.",
                ));
            }
            if job.ranks.is_empty() {
                issues.push(Issue::new(
                    "job_ranks_empty",
                    format!(
                        "شغل «{}» هیچ رنکی نداره؛ حداقل یک رنک با حقوق تعریف کن.",
                        job.name_fa
                    ),
                ));
            }
            for (i, rank) in job.ranks.iter().enumerate() {
                if rank.paycheck < 0 {
                    issues.push(Issue::new(
                        "job_paycheck_negative",
                        format!("حقوق رنک {} شغل «{}» منفی شده.", i + 1, job.name_fa),
                    ));
                }
                if i == 0 && rank.paycheck == 0 {
                    issues.push(Issue::new(
                        "job_paycheck_zero",
                        format!(
                            "شغل «{}» حقوق صفر داره؛ یک مبلغ مثبت براش بذار.",
                            job.name_fa
                        ),
                    ));
                }
                if !(SKIN_MIN..=SKIN_MAX).contains(&rank.skin) {
                    issues.push(Issue::new(
                        "job_skin_range",
                        format!(
                            "اسکین رنک {} شغل «{}» خارج محدودهٔ ۰ تا ۳۱۱ هست.",
                            i + 1,
                            job.name_fa
                        ),
                    ));
                }
            }
            if job.work_points.is_empty() {
                issues.push(Issue::new(
                    "job_no_work_point",
                    format!(
                        "شغل «{}» نقطهٔ کار نداره؛ روی نقشه حداقل یک نقطه براش بذار.",
                        job.name_fa
                    ),
                ));
            }
            for wp in &job.work_points {
                check_pos(wp.pos, &wp.label_fa, &mut issues);
                if !wp.radius.is_finite() || wp.radius <= 0.0 {
                    issues.push(Issue::new(
                        "job_work_radius",
                        format!("شعاع نقطهٔ کار «{}» باید مثبت باشه.", wp.label_fa),
                    ));
                }
                if let Some(model) = wp.vehicle_model {
                    if !(VEHICLE_MODEL_MIN..=VEHICLE_MODEL_MAX).contains(&model) {
                        issues.push(Issue::new(
                            "job_vehicle_model",
                            format!("مدل ماشین شغل «{}» باید بین ۴۰۰ و ۶۱۱ باشه.", job.name_fa),
                        ));
                    }
                }
            }
        }

        // Factions
        let mut faction_ids = HashSet::new();
        for f in &self.factions {
            check_uuid_unique(&mut seen, f.id, "دسته‌ها", &mut issues);
            faction_ids.insert(f.id);
            check_pos(f.hq, &f.name_fa, &mut issues);
            if f.name_fa.trim().is_empty() {
                issues.push(Issue::new(
                    "faction_name_empty",
                    "اسم دسته خالیه؛ یک اسم براش بذار.",
                ));
            }
            if f.ranks.is_empty() {
                issues.push(Issue::new(
                    "faction_ranks_empty",
                    format!("دستهٔ «{}» رنک نداره؛ حداقل یک رنک تعریف کن.", f.name_fa),
                ));
            }
            if f.treasury < 0 {
                issues.push(Issue::new(
                    "faction_treasury_negative",
                    format!("موجودی خزانهٔ «{}» منفی شده.", f.name_fa),
                ));
            }
            for v in &f.vehicles {
                if !(VEHICLE_MODEL_MIN..=VEHICLE_MODEL_MAX).contains(&v.model) {
                    issues.push(Issue::new(
                        "faction_vehicle_model",
                        format!("مدل ماشین دستهٔ «{}» باید بین ۴۰۰ و ۶۱۱ باشه.", f.name_fa),
                    ));
                }
            }
            for turf in &f.turfs {
                if !ir.nodes.contains_key(turf) {
                    issues.push(Issue::new(
                        "faction_turf_missing",
                        format!(
                            "ناحیهٔ تحت مالکیت دستهٔ «{}» پیدا نشد؛ ترتیب ناحیه‌ها رو درست کن.",
                            f.name_fa
                        ),
                    ));
                }
            }
        }
        for f in &self.factions {
            for turf in &f.turfs {
                let Some(entry) = ir.nodes.get(turf) else {
                    continue;
                };
                if let crate::ir::Node::Zone {
                    zone_kind,
                    owner_faction,
                    ..
                } = &entry.node
                {
                    if *zone_kind != ZoneKind::Gang {
                        issues.push(Issue::node(
                            "turf_not_gang_zone",
                            "ناحیه‌ای که به‌عنوان قلمرو دسته ثبت شده باید از نوع ناحیهٔ گنگ باشه.",
                            *turf,
                        ));
                    }
                    if let Some(owner) = owner_faction {
                        if !faction_ids.contains(owner) {
                            issues.push(Issue::node(
                                "turf_owner_missing",
                                "دستهٔ مالک این ناحیه پیدا نشد.",
                                *turf,
                            ));
                        }
                    }
                } else {
                    issues.push(Issue::node(
                        "turf_not_zone",
                        "قلمرو دسته باید یک ناحیه روی نقشه باشه.",
                        *turf,
                    ));
                }
            }
        }

        // Economy
        if self.economy.enabled {
            if self.economy.starting_money < 0 || self.economy.starting_bank < 0 {
                issues.push(Issue::new(
                    "economy_starting_negative",
                    "پول یا موجودی بانک شروع نمی‌تونه منفی باشه.",
                ));
            }
            if !(0.0..=100.0).contains(&self.economy.tax_percent) {
                issues.push(Issue::new(
                    "tax_out_of_range",
                    "درصد مالیات باید بین ۰ و ۱۰۰ باشه.",
                ));
            }
            if !self.economy.inflation_percent.is_finite()
                || !(-50.0..=100.0).contains(&self.economy.inflation_percent)
            {
                issues.push(Issue::new(
                    "inflation_out_of_range",
                    "درصد تورم باید بین ۵۰- و ۱۰۰ باشه.",
                ));
            }
            if self.economy.paycheck_interval_s == 0 {
                issues.push(Issue::new(
                    "paycheck_interval_zero",
                    "فاصلهٔ پرداخت حقوق باید حداقل یک ثانیه باشه.",
                ));
            }
            for table in &self.economy.price_tables {
                for entry in &table.entries {
                    if entry.price < 0 {
                        issues.push(Issue::new(
                            "price_negative",
                            format!(
                                "قیمت «{}» منفی شده؛ قیمت‌ها باید صفر یا بیشتر باشن.",
                                entry.label_fa
                            ),
                        ));
                    }
                }
            }
        }

        // Shops / businesses
        let mut business_ids = HashSet::new();
        for b in &self.businesses {
            check_uuid_unique(&mut seen, b.id, "کسب‌وکارها", &mut issues);
            business_ids.insert(b.id);
            check_pos(b.pos, &b.name_fa, &mut issues);
            if b.price < 0 || b.income_per_hour < 0 {
                issues.push(Issue::new(
                    "business_price_negative",
                    format!("قیمت یا درآمد «{}» منفی شده.", b.name_fa),
                ));
            }
        }
        for shop in &self.shops {
            check_uuid_unique(&mut seen, shop.id, "فروشگاه‌ها", &mut issues);
            check_pos(shop.pos, &shop.name_fa, &mut issues);
            if shop.stock.is_empty() {
                issues.push(Issue::new(
                    "shop_no_stock",
                    format!(
                        "فروشگاه «{}» موجودی نداره؛ حداقل یک کالا با قیمت و تعداد اضافه کن.",
                        shop.name_fa
                    ),
                ));
            }
            for s in &shop.stock {
                if s.price < 0 {
                    issues.push(Issue::new(
                        "shop_price_negative",
                        format!(
                            "قیمت «{}» توی فروشگاه «{}» منفی شده.",
                            s.name_fa, shop.name_fa
                        ),
                    ));
                }
            }
            if let Some(bid) = shop.owner_business {
                if !business_ids.contains(&bid) {
                    issues.push(Issue::new(
                        "shop_owner_missing",
                        format!("کسب‌وکار مالک فروشگاه «{}» پیدا نشد.", shop.name_fa),
                    ));
                }
            }
            if let Some(eid) = shop.entrance_node {
                if !ir.nodes.contains_key(&eid) {
                    issues.push(Issue::new(
                        "shop_entrance_missing",
                        format!("ورودی فروشگاه «{}» پیدا نشد.", shop.name_fa),
                    ));
                }
            }
        }

        // Houses
        for h in &self.houses {
            check_uuid_unique(&mut seen, h.id, "خانه‌ها", &mut issues);
            check_pos(h.pos, &h.name_fa, &mut issues);
            if h.price < 0 || h.rent < 0 {
                issues.push(Issue::new(
                    "house_price_negative",
                    format!("قیمت یا اجارهٔ «{}» منفی شده.", h.name_fa),
                ));
            }
            if let Some(nid) = h.interior_node {
                if !ir.nodes.contains_key(&nid) {
                    issues.push(Issue::new(
                        "house_interior_missing",
                        format!("اینتریور خانهٔ «{}» پیدا نشد.", h.name_fa),
                    ));
                }
            }
            for f in &h.furniture {
                if f.name_fa.trim().is_empty() {
                    issues.push(Issue::new(
                        "furniture_name_empty",
                        format!("یک وسیلهٔ داخل خانهٔ «{}» اسم نداره.", h.name_fa),
                    ));
                }
                check_pos(f.pos, &h.name_fa, &mut issues);
            }
            for model in &h.vehicle_models {
                if !(VEHICLE_MODEL_MIN..=VEHICLE_MODEL_MAX).contains(model) {
                    issues.push(Issue::new(
                        "house_vehicle_model",
                        format!("مدل ماشین خانهٔ «{}» باید بین ۴۰۰ و ۶۱۱ باشه.", h.name_fa),
                    ));
                }
            }
        }

        // Vehicles system
        let vs = &self.vehicles;
        if vs.enabled {
            if vs.fuel_capacity_l <= 0.0 || vs.fuel_consumption_per_km <= 0.0 {
                issues.push(Issue::new(
                    "vehicle_fuel_invalid",
                    "ظرفیت باک و مصرف سوخت باید مثبت باشن.",
                ));
            }
            for d in &vs.dealerships {
                check_pos(d.pos, &d.name_fa, &mut issues);
                for m in &d.models {
                    if !(VEHICLE_MODEL_MIN..=VEHICLE_MODEL_MAX).contains(m) {
                        issues.push(Issue::new(
                            "dealership_model",
                            format!(
                                "مدل ماشین نمایشگاه «{}» باید بین ۴۰۰ و ۶۱۱ باشه.",
                                d.name_fa
                            ),
                        ));
                    }
                }
            }
            for p in &vs.pools {
                check_pos(p.pos, &p.name_fa, &mut issues);
                for m in &p.models {
                    if !(VEHICLE_MODEL_MIN..=VEHICLE_MODEL_MAX).contains(m) {
                        issues.push(Issue::new(
                            "pool_model",
                            format!("مدل ماشین استخر «{}» باید بین ۴۰۰ و ۶۱۱ باشه.", p.name_fa),
                        ));
                    }
                }
                if let Some(fid) = p.faction {
                    if !faction_ids.contains(&fid) {
                        issues.push(Issue::new(
                            "pool_faction_missing",
                            format!("دستهٔ استخر ماشین «{}» پیدا نشد.", p.name_fa),
                        ));
                    }
                }
                if let Some(jid) = p.job {
                    if !job_ids.contains(&jid) {
                        issues.push(Issue::new(
                            "pool_job_missing",
                            format!("شغل استخر ماشین «{}» پیدا نشد.", p.name_fa),
                        ));
                    }
                }
            }
        }

        // Items / inventory
        let mut item_ids = HashSet::new();
        for item in &self.items {
            check_uuid_unique(&mut seen, item.id, "آیتم‌ها", &mut issues);
            item_ids.insert(item.id);
            if item.name_fa.trim().is_empty() {
                issues.push(Issue::new(
                    "item_name_empty",
                    "اسم آیتم خالیه؛ یک اسم براش بذار.",
                ));
            }
            if item.weight <= 0.0 || !item.weight.is_finite() {
                issues.push(Issue::new(
                    "item_weight_invalid",
                    format!("وزن آیتم «{}» باید عدد مثبت باشه.", item.name_fa),
                ));
            }
            if item.max_stack == 0 {
                issues.push(Issue::new(
                    "item_stack_zero",
                    format!("حداکثر تعداد آیتم «{}» باید حداقل ۱ باشه.", item.name_fa),
                ));
            }
        }
        if self.inventory.enabled
            && (self.inventory.max_slots == 0 || self.inventory.max_weight <= 0.0)
        {
            issues.push(Issue::new(
                "inventory_limits_invalid",
                "تعداد جایگاه و سقف وزن کوله باید بیشتر از صفر باشن.",
            ));
        }
        for shop in &self.shops {
            for s in &shop.stock {
                if let Some(iid) = s.item_id {
                    if !item_ids.contains(&iid) {
                        issues.push(Issue::new(
                            "stock_item_missing",
                            format!(
                                "آیتم «{}» توی فروشگاه «{}» پیدا نشد.",
                                s.name_fa, shop.name_fa
                            ),
                        ));
                    }
                }
            }
        }

        // Police
        let p = &self.police;
        if p.enabled {
            if p.wanted_max_stars == 0 || p.wanted_max_stars > 6 {
                issues.push(Issue::new(
                    "wanted_stars_invalid",
                    "تعداد ستارهٔ تعقیب باید بین ۱ و ۶ باشه.",
                ));
            }
            check_pos(p.jail_pos, "زندان", &mut issues);
            if let Some(fid) = p.police_faction {
                if !faction_ids.contains(&fid) {
                    issues.push(Issue::new(
                        "police_faction_missing",
                        "دستهٔ پلیس انتخاب‌شده پیدا نشد.",
                    ));
                }
            }
            for cell in &p.cells {
                check_pos(cell.pos, &cell.name_fa, &mut issues);
            }
        }

        // Missions / events
        for m in &self.missions {
            check_uuid_unique(&mut seen, m.id, "مأموریت‌ها", &mut issues);
            if m.name_fa.trim().is_empty() {
                issues.push(Issue::new("mission_name_empty", "اسم مأموریت خالیه."));
            }
            if m.steps.is_empty() {
                issues.push(Issue::new(
                    "mission_steps_empty",
                    format!(
                        "مأموریت «{}» مرحله نداره؛ حداقل یک مرحله اضافه کن.",
                        m.name_fa
                    ),
                ));
            }
            for step in &m.steps {
                if step.title_fa.trim().is_empty() {
                    issues.push(Issue::new(
                        "mission_step_title_empty",
                        format!("یک مرحله از مأموریت «{}» عنوان نداره.", m.name_fa),
                    ));
                }
                if let MissionStepKind::GoTo { pos, .. }
                | MissionStepKind::Deliver { pos }
                | MissionStepKind::Defend { pos, .. } = &step.kind
                {
                    check_pos(*pos, &step.title_fa, &mut issues);
                }
                if let MissionStepKind::Collect {
                    item_id: Some(iid), ..
                } = &step.kind
                {
                    if !item_ids.contains(iid) {
                        issues.push(Issue::new(
                            "mission_item_missing",
                            format!("آیتم مرحلهٔ «{}» پیدا نشد.", step.title_fa),
                        ));
                    }
                }
            }
            if let Some(jid) = m.required_job {
                if !job_ids.contains(&jid) {
                    issues.push(Issue::new(
                        "mission_job_missing",
                        format!("شغل لازم برای مأموریت «{}» پیدا نشد.", m.name_fa),
                    ));
                }
            }
            if let Some(fid) = m.required_faction {
                if !faction_ids.contains(&fid) {
                    issues.push(Issue::new(
                        "mission_faction_missing",
                        format!("دستهٔ لازم برای مأموریت «{}» پیدا نشد.", m.name_fa),
                    ));
                }
            }
        }
        for e in &self.events {
            check_uuid_unique(&mut seen, e.id, "رویدادها", &mut issues);
            check_pos(e.pos, &e.name_fa, &mut issues);
            if e.reward < 0 {
                issues.push(Issue::new(
                    "event_reward_negative",
                    format!("جایزهٔ رویداد «{}» منفی شده.", e.name_fa),
                ));
            }
        }

        // Dialogs / menus / textdraws
        let mut dialog_ids = HashSet::new();
        for d in &self.dialogs {
            check_uuid_unique(&mut seen, d.id, "دیالوگ‌ها", &mut issues);
            dialog_ids.insert(d.id);
            let chars = dialog_chars(d);
            if chars > MAX_DIALOG_CHARS {
                issues.push(Issue::new(
                    "dialog_too_long",
                    format!(
                        "متن دیالوگ «{}» {} کاراکتره؛ سقف SA-MP {} کاراکتره. کوتاه‌ترش کن.",
                        d.name_fa, chars, MAX_DIALOG_CHARS
                    ),
                ));
            }
            if d.title_fa.trim().is_empty() {
                issues.push(Issue::new(
                    "dialog_title_empty",
                    format!("عنوان دیالوگ «{}» خالیه.", d.name_fa),
                ));
            }
        }
        for m in &self.menus {
            check_uuid_unique(&mut seen, m.id, "منوها", &mut issues);
        }
        let mut global_td = 0usize;
        let mut player_td = 0usize;
        for td in &self.textdraws {
            check_uuid_unique(&mut seen, td.id, "تکست‌دراوها", &mut issues);
            if !td.x.is_finite()
                || !td.y.is_finite()
                || td.x < -100.0
                || td.x > 740.0
                || td.y < -100.0
                || td.y > 548.0
            {
                issues.push(Issue::new(
                    "textdraw_position",
                    format!("موقعیت تکست‌دراو «{}» خارج بوم ۶۴۰×۴۴۸ هست.", td.name_fa),
                ));
            }
            if td.box_size_x < 0.0 || td.box_size_y < 0.0 {
                issues.push(Issue::new(
                    "textdraw_box_size",
                    format!("اندازهٔ کادر تکست‌دراو «{}» نمی‌تونه منفی باشه.", td.name_fa),
                ));
            }
            if td.text_fa.len() > 1024 {
                issues.push(Issue::new(
                    "textdraw_text_long",
                    format!(
                        "متن تکست‌دراو «{}» خیلی بلنده (بیشتر از ۱۰۲۴ کاراکتر).",
                        td.name_fa
                    ),
                ));
            }
            if td.enabled {
                if td.player_specific {
                    player_td += 1;
                } else {
                    global_td += 1;
                }
            }
        }
        if global_td > MAX_GLOBAL_TEXTDRAWS {
            issues.push(Issue::new(
                "too_many_global_textdraws",
                format!(
                    "تعداد تکست‌دراوهای سراسری از سقف {} بیشتر شده.",
                    MAX_GLOBAL_TEXTDRAWS
                ),
            ));
        }
        if player_td > MAX_PLAYER_TEXTDRAWS {
            issues.push(Issue::new(
                "too_many_player_textdraws",
                format!(
                    "تعداد تکست‌دراوهای هر بازیکن از سقف {} بیشتر شده.",
                    MAX_PLAYER_TEXTDRAWS
                ),
            ));
        }

        // Rules / code fragments
        for r in &self.rules {
            check_uuid_unique(&mut seen, r.id, "قانون‌ها", &mut issues);
            if r.name_fa.trim().is_empty() {
                issues.push(Issue::new("rule_name_empty", "اسم قانون خالیه."));
            }
            for action in &r.actions {
                match action {
                    RuleAction::GiveItem { item_id, .. } if !item_ids.contains(item_id) => {
                        issues.push(Issue::new(
                            "rule_item_missing",
                            format!("آیتم استفاده‌شده در قانون «{}» پیدا نشد.", r.name_fa),
                        ));
                    }
                    RuleAction::OpenDialog { dialog_id } if !dialog_ids.contains(dialog_id) => {
                        issues.push(Issue::new(
                            "rule_dialog_missing",
                            format!("دیالوگ استفاده‌شده در قانون «{}» پیدا نشد.", r.name_fa),
                        ));
                    }
                    _ => {}
                }
            }
        }
        for cf in &self.code_fragments {
            check_uuid_unique(&mut seen, cf.id, "قطعه‌های کد", &mut issues);
            if clean_region(&cf.region_name).trim_matches('_').is_empty() {
                issues.push(Issue::new(
                    "fragment_region_empty",
                    "نام ناحیهٔ کد خالیه؛ یک اسم انگلیسی بذار.",
                ));
            }
            if cf.enabled {
                for symbol in crate::codegen::fragment_symbols(&cf.code) {
                    if crate::codegen::is_generated_symbol(&symbol) {
                        issues.push(Issue::new(
                            "fragment_symbol_conflict",
                            format!(
                                "قطعهٔ کد «{}» سمبل «{}» رو دوباره تعریف می‌کنه که با کد تولیدی تداخل داره.",
                                cf.name_fa, symbol
                            ),
                        ));
                    }
                }
            }
        }

        // Atmosphere / prefabs / races / extensions / audio
        for w in &self.weather_cycles {
            if w.weathers.is_empty() || w.interval_s == 0 {
                issues.push(Issue::new(
                    "weather_cycle_invalid",
                    format!(
                        "چرخهٔ آب‌وهوای «{}» باید حداقل یک آب‌وهوا و فاصلهٔ مثبت داشته باشه.",
                        w.name_fa
                    ),
                ));
            }
        }
        for z in &self.ambience_zones {
            if !z.enabled {
                continue;
            }
            check_pos(z.pos, &z.name_fa, &mut issues);
            if z.radius <= 0.0 || z.audio_volume < 0.0 || z.audio_volume > 1.0 {
                issues.push(Issue::new(
                    "ambience_invalid",
                    format!("شعاع یا صدای منطقهٔ «{}» نامعتبره.", z.name_fa),
                ));
            }
        }
        for a in &self.audio_streams {
            if !a.enabled {
                continue;
            }
            check_pos(a.pos, &a.name_fa, &mut issues);
            if a.url.trim().is_empty() {
                issues.push(Issue::new(
                    "audio_url_empty",
                    format!(
                        "آدرس استریم «{}» خالیه؛ فقط لینک یا فایل خودت رو بذار.",
                        a.name_fa
                    ),
                ));
            }
            if a.radius <= 0.0 || a.volume < 0.0 || a.volume > 1.0 {
                issues.push(Issue::new(
                    "audio_volume_invalid",
                    format!("شعاع یا صدای استریم «{}» نامعتبره.", a.name_fa),
                ));
            }
        }
        for p in &self.prefabs {
            check_uuid_unique(&mut seen, p.id, "پریفب‌ها", &mut issues);
            if p.items.is_empty() {
                issues.push(Issue::new(
                    "prefab_empty",
                    format!("پریفب «{}» هیچ آیتمی نداره.", p.name_fa),
                ));
            }
        }
        for r in &self.races {
            check_uuid_unique(&mut seen, r.id, "مسابقه‌ها", &mut issues);
            check_pos(r.lobby_pos, &r.name_fa, &mut issues);
            for cp in &r.checkpoint_ids {
                if !ir.nodes.contains_key(cp) {
                    issues.push(Issue::new(
                        "race_checkpoint_missing",
                        format!("چک‌پوینت مسابقهٔ «{}» پیدا نشد.", r.name_fa),
                    ));
                }
            }
        }
        for w in &self.turf_wars {
            check_uuid_unique(&mut seen, w.id, "جنگ‌های قلمرو", &mut issues);
            if !faction_ids.contains(&w.attacker_faction) {
                issues.push(Issue::new(
                    "turf_war_attacker_missing",
                    format!("دستهٔ مهاجم جنگ «{}» پیدا نشد.", w.name_fa),
                ));
            }
            if let Some(def) = w.defender_faction {
                if !faction_ids.contains(&def) {
                    issues.push(Issue::new(
                        "turf_war_defender_missing",
                        format!("دستهٔ مدافع جنگ «{}» پیدا نشد.", w.name_fa),
                    ));
                }
            }
            if !ir.nodes.contains_key(&w.turf_node) {
                issues.push(Issue::new(
                    "turf_war_zone_missing",
                    format!("قلمرو جنگ «{}» پیدا نشد.", w.name_fa),
                ));
            }
            if w.duration_s == 0 || w.reward < 0 {
                issues.push(Issue::new(
                    "turf_war_values_invalid",
                    format!("مدت یا جایزهٔ جنگ «{}» نامعتبره.", w.name_fa),
                ));
            }
        }
        // Extension sandbox safety check
        let allowed_caps = [
            "command.propose",
            "template.apply",
            "scene.inspect",
            "catalog.search",
        ];
        for ext in &self.extensions {
            for cap in &ext.capabilities {
                if !allowed_caps.contains(&cap.as_str()) {
                    issues.push(Issue::new(
                        "extension_capability_denied",
                        format!(
                            "افزونهٔ «{}» قابلیت «{}» رو درخواست کرده که مجاز نیست.",
                            ext.name_fa, cap
                        ),
                    ));
                }
            }
            if ext.enabled && !ext.approved {
                issues.push(Issue::new(
                    "extension_enable_unapproved",
                    format!(
                        "افزونهٔ «{}» بدون تأیید کاربر فعال شده؛ اول تأییدش کن.",
                        ext.name_fa
                    ),
                ));
            }
        }

        // Validate node payload-specific rules that need systems.
        for (id, entry) in &ir.nodes {
            if let crate::ir::Node::Zone {
                owner_faction: Some(fid),
                ..
            } = &entry.node
            {
                if !faction_ids.contains(fid) {
                    issues.push(Issue::node(
                        "zone_owner_missing",
                        "دستهٔ مالک این ناحیه پیدا نشد.",
                        *id,
                    ));
                }
            }
        }
        issues.sort_by(|a, b| a.code.cmp(&b.code).then(a.node.cmp(&b.node)));
        issues.dedup_by(|a, b| a.code == b.code && a.node == b.node);
        issues
    }
}

/// Number of characters a dialog can carry (body + items/list lines).
pub fn dialog_chars(d: &DialogDef) -> usize {
    let mut total = d.title_fa.chars().count() + d.body_fa.chars().count();
    for item in &d.items {
        total += item.text_fa.chars().count() + 1;
    }
    total
}

/// Economy simulator result (pure projection, no mutation).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct EconomySimulation {
    pub players: u32,
    pub gross_income_per_hour: i64,
    pub shops_profit_per_hour: i64,
    pub salaries_per_hour: i64,
    pub tax_per_hour: i64,
    pub net_per_hour: i64,
    pub starting_money_after_inflation: i64,
    pub warnings_fa: Vec<String>,
}

impl EconomyConfig {
    /// Projects income and outflow for a given player count.
    pub fn simulate(&self, systems: &Systems, players: u32) -> EconomySimulation {
        let players = players.max(1);
        let salary_sum: i64 = systems
            .jobs
            .iter()
            .filter(|j| j.enabled)
            .filter_map(|j| j.ranks.first().map(|r| r.paycheck))
            .sum();
        let salaries_per_hour = salary_sum * players as i64;
        let shops_profit_per_hour = systems
            .shops
            .iter()
            .filter(|s| s.enabled)
            .flat_map(|s| s.stock.iter())
            .map(|s| s.price.max(0) * 2)
            .sum::<i64>();
        let gross = salaries_per_hour + shops_profit_per_hour;
        let tax_per_hour = ((gross as f64) * (self.tax_percent as f64 / 100.0)).round() as i64;
        let inflation = 1.0 + self.inflation_percent as f64 / 100.0;
        let starting_money_after_inflation =
            ((self.starting_money as f64) * inflation.max(0.0)).round() as i64;
        let mut warnings_fa = Vec::new();
        if self.tax_percent > 30.0 {
            warnings_fa.push("مالیات بالای ۳۰ درصده؛ شاید بازیکن‌ها نتونن رشد کنن.".into());
        }
        if salary_sum > 5_000 && systems.shops.is_empty() {
            warnings_fa.push("حقوق‌ها زیادن ولی فروشگاهی برای خرج کردن پول نیست.".into());
        }
        if self.inflation_percent.abs() > 20.0 {
            warnings_fa.push("تورم بالای ۲۰ درصده؛ قیمت‌ها رو بازبینی کن.".into());
        }
        EconomySimulation {
            players,
            gross_income_per_hour: gross,
            shops_profit_per_hour,
            salaries_per_hour,
            tax_per_hour,
            net_per_hour: gross - salaries_per_hour - tax_per_hour,
            starting_money_after_inflation,
            warnings_fa,
        }
    }
}
