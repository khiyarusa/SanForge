#![allow(clippy::type_complexity)]
//! Ready-made starter templates (stages 12, 27 and later packs). Templates are
//! pure functions over the IR: they return typed commands (always applied
//! through the Command Bus, undoable) with deterministic UUIDs.

use crate::command::Command;
use crate::ir::{Ir, Issue, Vec3};
use crate::systems::*;
use uuid::Uuid;

#[derive(Clone, Debug)]
pub struct TemplateDef {
    pub id: &'static str,
    pub name_fa: &'static str,
    pub category_fa: &'static str,
    pub description_fa: &'static str,
    pub steps_fa: &'static [&'static str],
}

pub fn catalog() -> Vec<TemplateDef> {
    vec![
        TemplateDef {
            id: "blank",
            name_fa: "پروژهٔ خالی",
            category_fa: "پایه",
            description_fa: "فقط نقشهٔ سن آندریاس و فضای خالی برای ساخت از صفر.",
            steps_fa: &["نقشه", "چیدمان", "خروجی"],
        },
        TemplateDef {
            id: "accounts_rp",
            name_fa: "حساب و کاراکتر",
            category_fa: "پایه",
            description_fa: "ثبت‌نام، ورود با رمز هش‌شده، چند کاراکتر، انتخاب محل تولد و سطح مدیر.",
            steps_fa: &["فعال‌سازی حساب", "دیالوگ ورود", "جدول SQLite/MySQL", "تست بوت"],
        },
        TemplateDef {
            id: "jobs_rp",
            name_fa: "پک شغل‌ها",
            category_fa: "شغل",
            description_fa: "شغل‌های آماده با رنک، حقوق، یونیفرم و نقطهٔ کار روی نقشه.",
            steps_fa: &["رنک‌ها", "حقوق", "نقطه‌های کار", "خودروی شیفت"],
        },
        TemplateDef {
            id: "factions_rp",
            name_fa: "پک دسته‌ها",
            category_fa: "دسته",
            description_fa: "پلیس، اورژانس، دولت و گنگ با مقر، رنک، خزانه و قلمرو.",
            steps_fa: &["نوع دسته", "رنک و مجوز", "مقر", "قلمرو"],
        },
        TemplateDef {
            id: "economy_rp",
            name_fa: "پک اقتصاد",
            category_fa: "اقتصاد",
            description_fa: "پول، بانک، عابربانک، چرخهٔ حقوق، مالیات و جلوگیری از دوباره‌زدن پول.",
            steps_fa: &["پول شروع", "بانک", "مالیات", "ضدتقلب"],
        },
        TemplateDef {
            id: "shops_rp",
            name_fa: "پک فروشگاه",
            category_fa: "اقتصاد",
            description_fa: "سوپرمارکت، اسلحه‌فروشی، رستوران و کسب‌وکار با موجودی و قیمت.",
            steps_fa: &["نوع فروشگاه", "کالا و قیمت", "موجودی", "کسب‌وکار"],
        },
        TemplateDef {
            id: "houses_rp",
            name_fa: "پک خانه",
            category_fa: "املاک",
            description_fa: "خانه با قیمت، اجاره، کلید، اینتریور و مبلمان قابل‌چیدمان.",
            steps_fa: &["خانه", "اینتریور", "اجاره", "مبلمان"],
        },
        TemplateDef {
            id: "vehicles_rp",
            name_fa: "پک ماشین‌ها",
            category_fa: "خودرو",
            description_fa: "سوخت، تعمیر، بیمه، تیونینگ، نمایشگاه و استخر ماشین دسته/شغل.",
            steps_fa: &["سوخت", "نمایشگاه", "بیمه", "پارکینگ"],
        },
        TemplateDef {
            id: "inventory_rp",
            name_fa: "پک کوله و آیتم",
            category_fa: "آیتم",
            description_fa: "آیتم‌های قابل استفاده با وزن، پشته، اثر و دیالوگ کوله‌پشتی.",
            steps_fa: &["آیتم", "وزن", "اثر", "کوله"],
        },
        TemplateDef {
            id: "police_rp",
            name_fa: "پک پلیس و زندان",
            category_fa: "پلیس",
            description_fa: "تعقیب ستاره‌ای، بازداشت، زندان، قرار وثیقه، جریمه و دیسپچ.",
            steps_fa: &["تعقیب", "بازداشت", "زندان", "وثیقه"],
        },
        TemplateDef {
            id: "missions_rp",
            name_fa: "پک مأموریت و رویداد",
            category_fa: "مأموریت",
            description_fa: "زنجیرهٔ مأموریت با مرحله، جایزه، تایمر و رویداد زمان‌بندی‌شده.",
            steps_fa: &["مرحله‌ها", "جایزه", "رویداد", "تایم‌لاین"],
        },
        TemplateDef {
            id: "logic_rp",
            name_fa: "پک قانون‌های فارسی",
            category_fa: "منطق",
            description_fa: "قانون‌های آماده با جملهٔ فارسی، شرط و عمل؛ همه روی یک IR.",
            steps_fa: &["جمله", "شرط", "عمل", "بلوک"],
        },
        TemplateDef {
            id: "minigames_rp",
            name_fa: "پک مسابقه و مینی‌گیم",
            category_fa: "رویداد",
            description_fa: "مسابقه، دریبی و شکار گنج با لابی، چک‌پوینت و جایزه.",
            steps_fa: &["مسیر", "لابی", "جایزه", "زمان‌بندی"],
        },
        TemplateDef {
            id: "atmosphere_rp",
            name_fa: "پک آب‌وهوا و صدا",
            category_fa: "جهان",
            description_fa: "چرخهٔ آب‌وهوا، زمان، حال‌وهوای منطقه و استریم صدای خود کاربر.",
            steps_fa: &["آب‌وهوا", "زمان", "صدا", "منطقه"],
        },
        TemplateDef {
            id: "mednews_gov_rp",
            name_fa: "پک درمان، خبر و دولت",
            category_fa: "دسته",
            description_fa: "بیمارستان، خبرگزاری و ادارهٔ دولت با نقطه‌های روی نقشه.",
            steps_fa: &["بیمارستان", "خبر", "دولت", "شغل‌ها"],
        },
        TemplateDef {
            id: "full_rp",
            name_fa: "سرور کامل RP",
            category_fa: "کامل",
            description_fa: "همهٔ پک‌ها با هم: حساب، شغل، دسته، اقتصاد، فروشگاه، خانه، ماشین، پلیس، مأموریت، منطق و آب‌وهوا.",
            steps_fa: &["حساب", "شغل و دسته", "اقتصاد و فروشگاه", "خانه و ماشین", "پلیس و مأموریت", "منطق", "تست بوت"],
        },
    ]
}

/// Deterministic UUID derived from namespace + key (stable across runs).
pub fn stable_id(namespace: &str, key: &str) -> Uuid {
    let mut h1: u128 = 0xcbf2_9ce4_8422_2325;
    let mut h2: u128 = 0x8422_2325_cbf2_9ce4;
    for b in namespace
        .bytes()
        .chain(std::iter::once(b':'))
        .chain(key.bytes())
    {
        h1 ^= b as u128;
        h1 = h1.wrapping_mul(0x100_0000_01b3);
        h2 = h2.rotate_left(5) ^ (b as u128);
        h2 = h2.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    }
    let mut raw = (h1 ^ (h2 << 64) ^ h2).to_le_bytes();
    raw[6] = (raw[6] & 0x0f) | 0x40;
    raw[8] = (raw[8] & 0x3f) | 0x80;
    Uuid::from_bytes(raw)
}

fn add_node(ir: &Ir, nodes: &mut Vec<crate::ir::IrNode>, entry: crate::ir::IrNode) {
    if !ir.nodes.contains_key(&entry.id) && !nodes.iter().any(|n| n.id == entry.id) {
        nodes.push(entry);
    }
}

fn accounts_into(ir: &Ir, sys: &mut Systems, nodes: &mut Vec<crate::ir::IrNode>) {
    sys.accounts.enabled = true;
    sys.accounts.require_login = true;
    sys.accounts.max_characters = sys.accounts.max_characters.max(3);
    sys.accounts.password_min_len = sys.accounts.password_min_len.max(8);
    sys.accounts.spawn_selection = true;
    sys.accounts.sql_parameterized = true;
    if !sys.admin.enabled {
        sys.admin.enabled = true;
    }
    let login_id = stable_id("dialog", "accounts_login");
    if !sys.dialogs.iter().any(|d| d.id == login_id) {
        sys.dialogs.push(DialogDef {
            id: login_id,
            name_fa: "ورود بازیکن".into(),
            kind: DialogKind::Input,
            title_fa: "ورود به حساب".into(),
            body_fa: "نام کاربری و رمزت رو بنویس؛ اگه حساب نداری ثبت‌نام کن.".into(),
            button_ok_fa: "ورود".into(),
            button_cancel_fa: "ثبت‌نام".into(),
            items: vec![],
            enabled: true,
        });
    }
    let spawn_id = stable_id("spawn", "accounts_starter");
    if !ir.nodes.contains_key(&spawn_id) {
        add_node(
            ir,
            nodes,
            crate::ir::IrNode {
                id: spawn_id,
                name: "اسپاون شروع".into(),
                node: crate::ir::Node::Spawn {
                    skin: 0,
                    pos: Vec3::new(1751.1, -2106.45, 13.55),
                    rot: 180.0,
                },
                layer: None,
            },
        );
    }
}

fn jobs_into(ir: &Ir, sys: &mut Systems, nodes: &mut Vec<crate::ir::IrNode>) {
    let presets: &[(&str, &str, i64, u16, Vec3, Option<u32>)] = &[
        (
            "taxi",
            "راننده تاکسی",
            700,
            61,
            Vec3::new(1740.0, -1860.0, 13.6),
            Some(420),
        ),
        (
            "mechanic",
            "مکانیک",
            900,
            50,
            Vec3::new(1160.0, -1360.0, 14.0),
            Some(525),
        ),
        (
            "trucker",
            "راننده کامیون",
            1100,
            253,
            Vec3::new(-40.0, -1130.0, 2.0),
            Some(403),
        ),
        (
            "farmer",
            "کشاورز",
            650,
            158,
            Vec3::new(-400.0, -1450.0, 26.0),
            Some(532),
        ),
        (
            "delivery",
            "پیک موتوری",
            550,
            0,
            Vec3::new(1620.0, -1200.0, 24.0),
            None,
        ),
        (
            "garbage",
            "مأمور زباله",
            600,
            0,
            Vec3::new(1360.0, -1650.0, 14.0),
            Some(408),
        ),
        (
            "miner",
            "معدن‌کار",
            1200,
            0,
            Vec3::new(-2100.0, -200.0, 10.0),
            Some(414),
        ),
        (
            "fisher",
            "ماهی‌گیر",
            800,
            0,
            Vec3::new(-2000.0, 1400.0, 5.0),
            Some(453),
        ),
    ];
    for (key, name, pay, skin, pos, vehicle) in presets {
        let id = stable_id("job", key);
        if sys.jobs.iter().any(|j| j.id == id) {
            continue;
        }
        sys.jobs.push(Job {
            id,
            name_fa: (*name).into(),
            enabled: true,
            ranks: vec![
                JobRank {
                    level: 1,
                    title_fa: "کارآموز".into(),
                    paycheck: *pay,
                    skin: *skin,
                },
                JobRank {
                    level: 2,
                    title_fa: "کارشناس".into(),
                    paycheck: pay * 3 / 2,
                    skin: *skin,
                },
            ],
            work_points: vec![WorkPoint {
                label_fa: format!("نقطهٔ کار {name}"),
                pos: *pos,
                radius: 4.0,
                vehicle_model: *vehicle,
            }],
            uniform_skin: Some(*skin),
            duty_vehicle: *vehicle,
            description_fa: format!("شغل {name} با شیفت، حقوق و نقطهٔ کار روی نقشه."),
        });
        let node_id = stable_id("job_point", key);
        add_node(
            ir,
            nodes,
            crate::ir::IrNode {
                id: node_id,
                name: format!("نقطهٔ {name}"),
                node: crate::ir::Node::TextLabel3D {
                    text: format!("نقطهٔ کار {name}"),
                    pos: Vec3::new(pos.x, pos.y, pos.z + 3.0),
                    color: 0xffe08aff,
                    distance: 40.0,
                },
                layer: None,
            },
        );
    }
}

fn factions_into(ir: &Ir, sys: &mut Systems, nodes: &mut Vec<crate::ir::IrNode>) {
    let presets: &[(&str, &str, FactionKind, Vec3, u32)] = &[
        (
            "police",
            "پلیس لس سانتوس",
            FactionKind::Police,
            Vec3::new(1555.0, -1675.0, 16.0),
            0x3c8ce7,
        ),
        (
            "medical",
            "اورژانس",
            FactionKind::Medical,
            Vec3::new(1175.0, -1325.0, 14.0),
            0x5fe3d8,
        ),
        (
            "government",
            "دولت",
            FactionKind::Government,
            Vec3::new(1470.0, -1750.0, 19.0),
            0xe8c789,
        ),
        (
            "gang",
            "گنگ خیابان",
            FactionKind::Gang,
            Vec3::new(1480.0, -1720.0, 13.0),
            0x66cc66,
        ),
        (
            "news",
            "خبرگزاری",
            FactionKind::News,
            Vec3::new(1430.0, -1600.0, 15.0),
            0xe58b5b,
        ),
    ];
    for (key, name, kind, hq, color) in presets {
        let id = stable_id("faction", key);
        if sys.factions.iter().any(|f| f.id == id) {
            continue;
        }
        let turf_id = stable_id("turf", key);
        let mut turfs = vec![];
        if *kind == FactionKind::Gang {
            add_node(
                ir,
                nodes,
                crate::ir::IrNode {
                    id: turf_id,
                    name: format!("قلمرو {name}"),
                    node: crate::ir::Node::Zone {
                        zone_kind: ZoneKind::Gang,
                        min_x: hq.x - 80.0,
                        min_y: hq.y - 60.0,
                        max_x: hq.x + 80.0,
                        max_y: hq.y + 60.0,
                        label: format!("قلمرو {name}"),
                        owner_faction: Some(id),
                    },
                    layer: None,
                },
            );
            turfs.push(turf_id);
        }
        sys.factions.push(Faction {
            id,
            name_fa: (*name).into(),
            kind: *kind,
            enabled: true,
            ranks: vec![
                FactionRank {
                    level: 1,
                    title_fa: "عضو".into(),
                    permissions: vec!["duty".into()],
                    salary: 400,
                },
                FactionRank {
                    level: 2,
                    title_fa: "سرگروه".into(),
                    permissions: vec!["duty".into(), "arrest".into()],
                    salary: 800,
                },
                FactionRank {
                    level: 3,
                    title_fa: "فرمانده".into(),
                    permissions: vec!["duty".into(), "arrest".into(), "manage".into()],
                    salary: 1400,
                },
            ],
            hq: *hq,
            vehicles: vec![FactionVehicle {
                model: 596,
                pos: Vec3::new(hq.x + 6.0, hq.y, hq.z),
                color1: 0,
                color2: 1,
            }],
            treasury: 50_000,
            turfs,
            description_fa: format!("دستهٔ {name} با مقر، رنک و ماشین."),
        });
        let marker_id = stable_id("faction_hq", key);
        add_node(
            ir,
            nodes,
            crate::ir::IrNode {
                id: marker_id,
                name: format!("مقر {name}"),
                node: crate::ir::Node::PointOfInterest {
                    kind: match kind {
                        FactionKind::Police => crate::systems::PointKind::Police,
                        FactionKind::Medical => crate::systems::PointKind::Hospital,
                        FactionKind::Government => crate::systems::PointKind::Government,
                        FactionKind::News => crate::systems::PointKind::News,
                        _ => crate::systems::PointKind::Garage,
                    },
                    pos: *hq,
                    label: format!("مقر {name}"),
                },
                layer: None,
            },
        );
        let _ = color;
    }
    let gang_id = stable_id("faction", "gang");
    if sys.factions.iter().any(|f| f.id == gang_id) {
        let turf = stable_id("turf", "gang");
        let war_id = stable_id("turf_war", "gang_vs_city");
        let turf_exists = ir.nodes.contains_key(&turf) || nodes.iter().any(|n| n.id == turf);
        if !sys.turf_wars.iter().any(|w| w.id == war_id) && turf_exists {
            sys.turf_wars.push(TurfWar {
                id: war_id,
                name_fa: "جنگ قلمرو خیابان".into(),
                attacker_faction: gang_id,
                defender_faction: Some(stable_id("faction", "government")),
                turf_node: turf,
                start_clock: "22:00".into(),
                duration_s: 900,
                reward: 15_000,
                enabled: true,
            });
        }
    }
}

fn economy_into(ir: &Ir, sys: &mut Systems, nodes: &mut Vec<crate::ir::IrNode>) {
    sys.economy.enabled = true;
    sys.economy.starting_money = sys.economy.starting_money.max(5000);
    sys.economy.starting_bank = sys.economy.starting_bank.max(1000);
    sys.economy.anti_dupe_checks = true;
    if !sys
        .economy
        .price_tables
        .iter()
        .any(|t| t.id == stable_id("price_table", "main"))
    {
        sys.economy.price_tables.push(PriceTable {
            id: stable_id("price_table", "main"),
            name_fa: "جدول قیمت اصلی".into(),
            entries: vec![
                PriceEntry {
                    key: "food".into(),
                    label_fa: "غذا".into(),
                    price: 25,
                },
                PriceEntry {
                    key: "water".into(),
                    label_fa: "آب".into(),
                    price: 10,
                },
                PriceEntry {
                    key: "fuel".into(),
                    label_fa: "بنزین (لیتر)".into(),
                    price: 4,
                },
                PriceEntry {
                    key: "repair".into(),
                    label_fa: "تعمیر ماشین".into(),
                    price: 150,
                },
            ],
        });
    }
    for (key, kind, pos) in [
        ("bank_ls", PointKind::Bank, Vec3::new(1460.0, -1740.0, 14.0)),
        ("atm_ls", PointKind::Atm, Vec3::new(1520.0, -1690.0, 14.0)),
    ] {
        let id = stable_id("poi", key);
        add_node(
            ir,
            nodes,
            crate::ir::IrNode {
                id,
                name: kind.label_fa().into(),
                node: crate::ir::Node::PointOfInterest {
                    kind,
                    pos,
                    label: kind.label_fa().into(),
                },
                layer: None,
            },
        );
    }
}

fn shops_into(_ir: &Ir, sys: &mut Systems, _nodes: &mut Vec<crate::ir::IrNode>) {
    // A standard item catalogue so shops reference real items.
    let item_presets: &[(&str, &str, f32, i64, ItemEffect)] = &[
        (
            "water",
            "آب معدنی",
            0.5,
            10,
            ItemEffect::Food { hunger: 10 },
        ),
        ("burger", "برگر", 0.4, 25, ItemEffect::Heal { amount: 25 }),
        (
            "medkit",
            "جعبه کمک‌های اولیه",
            1.0,
            120,
            ItemEffect::Heal { amount: 75 },
        ),
        (
            "armor",
            "جلیقه ضدگلوله",
            3.0,
            350,
            ItemEffect::Armor { amount: 50 },
        ),
    ];
    for (key, name, weight, price, effect) in item_presets {
        let id = stable_id("item", key);
        if sys.items.iter().any(|i| i.id == id) {
            continue;
        }
        sys.items.push(ItemDef {
            id,
            name_fa: (*name).into(),
            category_fa: "مصرفی".into(),
            weight: *weight,
            max_stack: 10,
            usable: matches!(
                effect,
                ItemEffect::Heal { .. } | ItemEffect::Armor { .. } | ItemEffect::Food { .. }
            ),
            effect: effect.clone(),
            price: *price,
            description_fa: format!("{name} قابل خرید از فروشگاه."),
        });
    }
    let water = stable_id("item", "water");
    let burger = stable_id("item", "burger");
    let shop_id = stable_id("shop", "247_ls");
    if !sys.shops.iter().any(|s| s.id == shop_id) {
        sys.shops.push(Shop {
            id: shop_id,
            name_fa: "سوپرمارکت ۲۴ ساعته".into(),
            kind: ShopKind::TwentyFourSeven,
            pos: Vec3::new(1510.0, -1700.0, 14.0),
            interior: 0,
            enabled: true,
            stock: vec![
                ShopStock {
                    item_id: Some(water),
                    name_fa: "آب معدنی".into(),
                    price: 10,
                    stock: 50,
                    restock_amount: 20,
                },
                ShopStock {
                    item_id: Some(burger),
                    name_fa: "برگر".into(),
                    price: 25,
                    stock: 30,
                    restock_amount: 10,
                },
            ],
            owner_business: Some(stable_id("business", "247_ls")),
            restock_interval_s: 600,
            entrance_node: None,
        });
    }
    let business_id = stable_id("business", "247_ls");
    if !sys.businesses.iter().any(|b| b.id == business_id) {
        sys.businesses.push(Business {
            id: business_id,
            name_fa: "سوپرمارکت محله".into(),
            kind_fa: "سوپرمارکت".into(),
            pos: Vec3::new(1510.0, -1700.0, 14.0),
            price: 60_000,
            income_per_hour: 1_800,
            for_sale: true,
            owner: String::new(),
            enabled: true,
        });
    }
}

fn houses_into(ir: &Ir, sys: &mut Systems, nodes: &mut Vec<crate::ir::IrNode>) {
    let interior_id = stable_id("interior_node", "house_starter");
    add_node(
        ir,
        nodes,
        crate::ir::IrNode {
            id: interior_id,
            name: "اینتریور خانهٔ نمونه".into(),
            node: crate::ir::Node::Interior {
                interior_id: 3,
                pos: Vec3::new(250.0, 300.0, 10.0),
                width: 14.0,
                depth: 12.0,
                height: 4.0,
            },
            layer: None,
        },
    );
    let house_id = stable_id("house", "starter");
    if !sys.houses.iter().any(|h| h.id == house_id) {
        sys.houses.push(House {
            id: house_id,
            name_fa: "خانهٔ نمونهٔ لس سانتوس".into(),
            pos: Vec3::new(1490.0, -1730.0, 14.0),
            interior_id: 3,
            interior_node: Some(interior_id),
            price: 85_000,
            rent: 2_000,
            owner: String::new(),
            for_sale: true,
            locked: true,
            keys: vec![],
            furniture: vec![
                FurnitureItem {
                    name_fa: "مبل".into(),
                    model: 2315,
                    pos: Vec3::new(1.0, 1.0, 10.0),
                    rot: Vec3::new(0.0, 0.0, 0.0),
                },
                FurnitureItem {
                    name_fa: "تخت".into(),
                    model: 1796,
                    pos: Vec3::new(5.0, 3.0, 10.0),
                    rot: Vec3::new(0.0, 0.0, 90.0),
                },
            ],
            vehicle_models: vec![400],
            enabled: true,
        });
    }
}

fn vehicles_into(ir: &Ir, sys: &mut Systems, nodes: &mut Vec<crate::ir::IrNode>) {
    sys.vehicles.enabled = true;
    if !sys
        .vehicles
        .dealerships
        .iter()
        .any(|d| d.id == stable_id("dealership", "ls"))
    {
        sys.vehicles.dealerships.push(Dealership {
            id: stable_id("dealership", "ls"),
            name_fa: "نمایشگاه لس سانتوس".into(),
            pos: Vec3::new(1500.0, -1600.0, 14.0),
            models: vec![400, 411, 416, 420, 596],
            enabled: true,
        });
    }
    if let Some(job) = sys.jobs.first().map(|j| j.id) {
        if !sys
            .vehicles
            .pools
            .iter()
            .any(|p| p.id == stable_id("pool", "taxi"))
        {
            sys.vehicles.pools.push(VehiclePool {
                id: stable_id("pool", "taxi"),
                name_fa: "استخر ماشین تاکسی".into(),
                faction: None,
                job: Some(job),
                models: vec![420],
                pos: Vec3::new(1740.0, -1860.0, 13.6),
            });
        }
    }
    let garage_id = stable_id("poi", "garage_ls");
    add_node(
        ir,
        nodes,
        crate::ir::IrNode {
            id: garage_id,
            name: "گاراژ شهر".into(),
            node: crate::ir::Node::PointOfInterest {
                kind: PointKind::Garage,
                pos: Vec3::new(1180.0, -1350.0, 13.0),
                label: "گاراژ شهر".into(),
            },
            layer: None,
        },
    );
}

fn inventory_into(_ir: &Ir, sys: &mut Systems, _nodes: &mut Vec<crate::ir::IrNode>) {
    shops_into(_ir, sys, _nodes);
    sys.inventory.enabled = true;
    sys.inventory.max_slots = sys.inventory.max_slots.max(24);
    sys.inventory.max_weight = sys.inventory.max_weight.max(40.0);
    let item_presets: &[(&str, &str, f32, i64, ItemEffect)] = &[
        ("phone", "گوشی", 0.3, 300, ItemEffect::None),
        ("radio", "بی‌سیم", 0.8, 450, ItemEffect::None),
        ("lockpick", "قیچی سیم", 0.5, 200, ItemEffect::None),
    ];
    for (key, name, weight, price, effect) in item_presets {
        let id = stable_id("item", key);
        if sys.items.iter().any(|i| i.id == id) {
            continue;
        }
        sys.items.push(ItemDef {
            id,
            name_fa: (*name).into(),
            category_fa: "ابزار".into(),
            weight: *weight,
            max_stack: 5,
            usable: false,
            effect: effect.clone(),
            price: *price,
            description_fa: format!("{name} برای کوله‌پشتی."),
        });
    }
    let bag_dialog = stable_id("dialog", "inventory");
    if !sys.dialogs.iter().any(|d| d.id == bag_dialog) {
        sys.dialogs.push(DialogDef {
            id: bag_dialog,
            name_fa: "کوله‌پشتی".into(),
            kind: DialogKind::List,
            title_fa: "کوله‌پشتی".into(),
            body_fa: String::new(),
            button_ok_fa: "استفاده".into(),
            button_cancel_fa: "بستن".into(),
            items: vec![
                DialogItem {
                    text_fa: "آب معدنی".into(),
                    action: "close".into(),
                },
                DialogItem {
                    text_fa: "برگر".into(),
                    action: "close".into(),
                },
            ],
            enabled: true,
        });
    }
}

fn police_into(_ir: &Ir, sys: &mut Systems, _nodes: &mut Vec<crate::ir::IrNode>) {
    factions_into(_ir, sys, _nodes);
    sys.police.enabled = true;
    sys.police.police_faction = Some(stable_id("faction", "police"));
    sys.police.jail_pos = Vec3::new(260.0, 77.0, 1002.0);
    sys.police.jail_interior = 1;
    if sys.police.cells.is_empty() {
        sys.police.cells.push(JailCell {
            id: stable_id("cell", "ls_1"),
            name_fa: "سلول ۱".into(),
            pos: Vec3::new(260.0, 77.0, 1002.0),
            interior: 1,
        });
    }
}

fn missions_into(_ir: &Ir, sys: &mut Systems, _nodes: &mut Vec<crate::ir::IrNode>) {
    let mission_id = stable_id("mission", "starter");
    if !sys.missions.iter().any(|m| m.id == mission_id) {
        sys.missions.push(Mission {
            id: mission_id,
            name_fa: "اولین تحویل".into(),
            description_fa: "بسته رو از فروشگاه بردار و به گاراژ برسون.".into(),
            steps: vec![
                MissionStep {
                    id: stable_id("mission_step", "starter_pickup"),
                    title_fa: "برو به فروشگاه".into(),
                    kind: MissionStepKind::GoTo {
                        pos: Vec3::new(1510.0, -1700.0, 14.0),
                        radius: 4.0,
                    },
                    timer_s: Some(180),
                    reward_money: 100,
                    reward_item: None,
                },
                MissionStep {
                    id: stable_id("mission_step", "starter_deliver"),
                    title_fa: "بسته رو برسون".into(),
                    kind: MissionStepKind::Deliver {
                        pos: Vec3::new(1180.0, -1350.0, 13.0),
                    },
                    timer_s: None,
                    reward_money: 400,
                    reward_item: None,
                },
            ],
            reward_money: 500,
            required_faction: None,
            required_job: None,
            repeatable: true,
            enabled: true,
        });
    }
    let event_id = stable_id("event", "evening_race");
    if !sys.events.iter().any(|e| e.id == event_id) {
        sys.events.push(EventDef {
            id: event_id,
            name_fa: "مسابقهٔ شبانه".into(),
            kind: EventKind::Race,
            start_clock: "21:00".into(),
            interval_s: 7200,
            pos: Vec3::new(1500.0, -1650.0, 14.0),
            reward: 15_000,
            enabled: true,
        });
    }
}

fn logic_into(_ir: &Ir, sys: &mut Systems, _nodes: &mut Vec<crate::ir::IrNode>) {
    accounts_into(_ir, sys, _nodes);
    shops_into(_ir, sys, _nodes);
    let item_id = stable_id("item", "water");
    let dialog_id = stable_id("dialog", "logic_welcome");
    if !sys.dialogs.iter().any(|d| d.id == dialog_id) {
        sys.dialogs.push(DialogDef {
            id: dialog_id,
            name_fa: "خوش‌آمد".into(),
            kind: DialogKind::Message,
            title_fa: "به سرور خوش اومدی".into(),
            body_fa: "قانون‌ها رو توی چت بخون و از پلیس کمک بگیر.".into(),
            button_ok_fa: "فهمیدم".into(),
            button_cancel_fa: "".into(),
            items: vec![],
            enabled: true,
        });
    }
    let presets: Vec<(&str, &str, RuleTrigger, Vec<RuleCondition>, Vec<RuleAction>)> = vec![
        (
            "welcome",
            "خوش‌آمد و هدیهٔ شروع",
            RuleTrigger::OnPlayerSpawn,
            vec![RuleCondition::Always],
            vec![
                RuleAction::SendMessage {
                    text_fa: "خوش اومدی! اول قوانین رو بخون.".into(),
                },
                RuleAction::GiveMoney { amount: 250 },
            ],
        ),
        (
            "taxi_start",
            "شروع کار تاکسی با دستور",
            RuleTrigger::OnCommand {
                command: "taxi".into(),
            },
            vec![RuleCondition::MoneyAtLeast { amount: 0 }],
            vec![
                RuleAction::SendMessage {
                    text_fa: "شیفت تاکسی شروع شد.".into(),
                },
                RuleAction::GiveMoney { amount: 50 },
            ],
        ),
        (
            "water_use",
            "استفاده از آب",
            RuleTrigger::OnCommand {
                command: "drink".into(),
            },
            vec![RuleCondition::Always],
            vec![RuleAction::GiveItem { item_id, count: 1 }],
        ),
        (
            "open_welcome",
            "باز کردن دیالوگ خوش‌آمد",
            RuleTrigger::OnCommand {
                command: "welcome".into(),
            },
            vec![RuleCondition::Always],
            vec![RuleAction::OpenDialog { dialog_id }],
        ),
    ];
    for (key, name, trigger, conditions, actions) in presets {
        let id = stable_id("rule", key);
        if !sys.rules.iter().any(|r| r.id == id) {
            sys.rules.push(LogicRule {
                id,
                name_fa: name.into(),
                trigger,
                conditions,
                actions,
                enabled: true,
            });
        }
    }
}

fn atmosphere_into(_ir: &Ir, sys: &mut Systems, _nodes: &mut Vec<crate::ir::IrNode>) {
    let cycle_id = stable_id("weather_cycle", "main");
    if !sys.weather_cycles.iter().any(|w| w.id == cycle_id) {
        sys.weather_cycles.push(WeatherCycle {
            id: cycle_id,
            name_fa: "چرخهٔ آب‌وهوای روزانه".into(),
            weathers: vec![0, 1, 2, 16],
            interval_s: 900,
            enabled: true,
        });
    }
    let audio_id = stable_id("audio_stream", "example");
    if !sys.audio_streams.iter().any(|a| a.id == audio_id) {
        sys.audio_streams.push(AudioStream {
            id: audio_id,
            name_fa: "استریم صدای نمونه".into(),
            url: String::new(),
            pos: Vec3::new(1500.0, -1700.0, 14.0),
            radius: 80.0,
            volume: 0.5,
            enabled: false,
        });
    }
    let zone_id = stable_id("ambience", "ls_center");
    if !sys.ambience_zones.iter().any(|z| z.id == zone_id) {
        sys.ambience_zones.push(AmbienceZone {
            id: zone_id,
            name_fa: "حال‌وهوای مرکز شهر".into(),
            pos: Vec3::new(1500.0, -1700.0, 14.0),
            radius: 120.0,
            weather: Some(1),
            time_hour: Some(20),
            audio_url: String::new(),
            audio_volume: 0.5,
            enabled: true,
        });
    }
}

fn minigames_into(ir: &Ir, sys: &mut Systems, nodes: &mut Vec<crate::ir::IrNode>) {
    let race_id = stable_id("race", "ls_loop");
    let cp1 = stable_id("race_cp", "ls_loop_1");
    let cp2 = stable_id("race_cp", "ls_loop_2");
    add_node(
        ir,
        nodes,
        crate::ir::IrNode {
            id: cp1,
            name: "چک‌پوینت مسابقه ۱".into(),
            node: crate::ir::Node::RaceCheckpoint {
                pos: Vec3::new(1600.0, -1650.0, 14.0),
                radius: 6.0,
            },
            layer: None,
        },
    );
    add_node(
        ir,
        nodes,
        crate::ir::IrNode {
            id: cp2,
            name: "چک‌پوینت مسابقه ۲".into(),
            node: crate::ir::Node::RaceCheckpoint {
                pos: Vec3::new(1700.0, -1750.0, 14.0),
                radius: 6.0,
            },
            layer: None,
        },
    );
    for (key, name, kind, clock, reward) in [
        (
            "derby_evening",
            "دریبی شبانه",
            EventKind::Derby,
            "20:30",
            8_000,
        ),
        (
            "treasure_hunt",
            "شکار گنج",
            EventKind::TreasureHunt,
            "18:00",
            6_000,
        ),
    ] {
        let eid = stable_id("event", key);
        if !sys.events.iter().any(|e| e.id == eid) {
            sys.events.push(EventDef {
                id: eid,
                name_fa: name.into(),
                kind,
                start_clock: clock.into(),
                interval_s: 10_800,
                pos: Vec3::new(1500.0, -1680.0, 14.0),
                reward,
                enabled: true,
            });
        }
    }
    if !sys.races.iter().any(|r| r.id == race_id) {
        sys.races.push(RaceDef {
            id: race_id,
            name_fa: "حلقهٔ دور لس سانتوس".into(),
            kind: "race".into(),
            checkpoint_ids: vec![cp1, cp2],
            lobby_pos: Vec3::new(1480.0, -1620.0, 14.0),
            entry_fee: 500,
            reward: 10_000,
            min_players: 2,
            enabled: true,
        });
    }
}

fn mednews_gov_into(ir: &Ir, sys: &mut Systems, nodes: &mut Vec<crate::ir::IrNode>) {
    factions_into(ir, sys, nodes);
    for (key, name, kind, pos, label) in [
        (
            "hospital_poi",
            "بیمارستان مرکزی",
            PointKind::Hospital,
            Vec3::new(1175.0, -1325.0, 14.0),
            "بیمارستان",
        ),
        (
            "news_poi",
            "خبرگزاری شهر",
            PointKind::News,
            Vec3::new(1430.0, -1600.0, 15.0),
            "خبرگزاری",
        ),
        (
            "gov_poi",
            "ساختمان دولت",
            PointKind::Government,
            Vec3::new(1470.0, -1750.0, 19.0),
            "دولت",
        ),
    ] {
        add_node(
            ir,
            nodes,
            crate::ir::IrNode {
                id: stable_id("poi", key),
                name: name.into(),
                node: crate::ir::Node::PointOfInterest {
                    kind,
                    pos,
                    label: label.into(),
                },
                layer: None,
            },
        );
    }
    for (key, name, skin, pos, rot, dialogue, scenario) in [
        (
            "npc_doctor",
            "دکتر کشیک",
            274,
            Vec3::new(1178.0, -1322.0, 14.0),
            180.0,
            "سلام! اگر زخمی شدی اینجا درمانت می‌کنیم.",
            "medic",
        ),
        (
            "npc_news",
            "خبرنگار میدانی",
            147,
            Vec3::new(1432.0, -1598.0, 15.0),
            90.0,
            "خبر داغ داری؟ به خبرگزاری بگو.",
            "reporter",
        ),
    ] {
        add_node(
            ir,
            nodes,
            crate::ir::IrNode {
                id: stable_id("actor", key),
                name: name.into(),
                node: crate::ir::Node::Actor {
                    skin,
                    pos,
                    rot,
                    dialogue: dialogue.into(),
                    scenario: scenario.into(),
                },
                layer: None,
            },
        );
    }
    for (key, name, category, items) in [
        (
            "bench_set",
            "ست نیمکت پارک",
            "شهری",
            vec![
                PrefabItem {
                    model: 1256,
                    pos: Vec3::new(0.0, 0.0, 0.0),
                    rot: Vec3::new(0.0, 0.0, 0.0),
                    name_fa: "نیمکت".into(),
                },
                PrefabItem {
                    model: 1256,
                    pos: Vec3::new(4.0, 0.0, 0.0),
                    rot: Vec3::new(0.0, 0.0, 0.0),
                    name_fa: "نیمکت".into(),
                },
                PrefabItem {
                    model: 1238,
                    pos: Vec3::new(2.0, 2.0, 0.0),
                    rot: Vec3::new(0.0, 0.0, 0.0),
                    name_fa: "سطل زباله".into(),
                },
            ],
        ),
        (
            "shelter",
            "پناهگاه چک‌پوینت",
            "رویداد",
            vec![
                PrefabItem {
                    model: 19473,
                    pos: Vec3::new(0.0, 0.0, 0.0),
                    rot: Vec3::new(0.0, 0.0, 0.0),
                    name_fa: "ستون".into(),
                },
                PrefabItem {
                    model: 19473,
                    pos: Vec3::new(4.0, 0.0, 0.0),
                    rot: Vec3::new(0.0, 0.0, 0.0),
                    name_fa: "ستون".into(),
                },
            ],
        ),
    ] {
        let pid = stable_id("prefab", key);
        if !sys.prefabs.iter().any(|p| p.id == pid) {
            sys.prefabs.push(Prefab {
                id: pid,
                name_fa: name.into(),
                category_fa: category.into(),
                items,
                built_in: true,
            });
        }
    }
    for (key, name, skin, pos, vehicle) in [
        (
            "doctor",
            "پزشک",
            274,
            Vec3::new(1175.0, -1325.0, 14.0),
            Some(416),
        ),
        (
            "journalist",
            "خبرنگار",
            147,
            Vec3::new(1430.0, -1600.0, 15.0),
            Some(582),
        ),
        (
            "civil_servant",
            "کارمند دولت",
            57,
            Vec3::new(1470.0, -1750.0, 19.0),
            Some(405),
        ),
    ] {
        let id = stable_id("job", key);
        if sys.jobs.iter().any(|j| j.id == id) {
            continue;
        }
        sys.jobs.push(Job {
            id,
            name_fa: name.into(),
            enabled: true,
            ranks: vec![JobRank {
                level: 1,
                title_fa: "کارآموز".into(),
                paycheck: 900,
                skin,
            }],
            work_points: vec![WorkPoint {
                label_fa: format!("نقطهٔ کار {name}"),
                pos,
                radius: 4.0,
                vehicle_model: vehicle,
            }],
            uniform_skin: Some(skin),
            duty_vehicle: vehicle,
            description_fa: format!("شغل {name}."),
        });
    }
}

/// Builds the commands that apply a template onto an existing IR (additive,
/// deterministic, undoable). Unknown IDs return a Persian issue.
pub fn apply_template(ir: &Ir, template_id: &str) -> Result<Vec<Command>, Vec<Issue>> {
    if !catalog().iter().any(|t| t.id == template_id) {
        return Err(vec![Issue::new(
            "template_not_found",
            "این قالب پیدا نشد؛ از گالری یک قالب موجود انتخاب کن.",
        )]);
    }
    if template_id == "blank" {
        return Ok(vec![]);
    }
    let mut sys = ir.systems.clone();
    let mut nodes: Vec<crate::ir::IrNode> = Vec::new();
    let run = |key: &str, sys: &mut Systems, nodes: &mut Vec<crate::ir::IrNode>| match key {
        "accounts" => accounts_into(ir, sys, nodes),
        "jobs" => jobs_into(ir, sys, nodes),
        "factions" => factions_into(ir, sys, nodes),
        "economy" => economy_into(ir, sys, nodes),
        "shops" => shops_into(ir, sys, nodes),
        "houses" => houses_into(ir, sys, nodes),
        "vehicles" => vehicles_into(ir, sys, nodes),
        "inventory" => inventory_into(ir, sys, nodes),
        "police" => police_into(ir, sys, nodes),
        "missions" => missions_into(ir, sys, nodes),
        "logic" => logic_into(ir, sys, nodes),
        "atmosphere" => atmosphere_into(ir, sys, nodes),
        "minigames" => minigames_into(ir, sys, nodes),
        "mednews_gov" => mednews_gov_into(ir, sys, nodes),
        _ => {}
    };
    match template_id {
        "accounts_rp" => run("accounts", &mut sys, &mut nodes),
        "jobs_rp" => run("jobs", &mut sys, &mut nodes),
        "factions_rp" => run("factions", &mut sys, &mut nodes),
        "economy_rp" => {
            run("economy", &mut sys, &mut nodes);
        }
        "shops_rp" => run("shops", &mut sys, &mut nodes),
        "houses_rp" => run("houses", &mut sys, &mut nodes),
        "vehicles_rp" => {
            run("jobs", &mut sys, &mut nodes);
            run("vehicles", &mut sys, &mut nodes);
        }
        "inventory_rp" => run("inventory", &mut sys, &mut nodes),
        "police_rp" => run("police", &mut sys, &mut nodes),
        "missions_rp" => run("missions", &mut sys, &mut nodes),
        "logic_rp" => run("logic", &mut sys, &mut nodes),
        "minigames_rp" => run("minigames", &mut sys, &mut nodes),
        "atmosphere_rp" => run("atmosphere", &mut sys, &mut nodes),
        "mednews_gov_rp" => run("mednews_gov", &mut sys, &mut nodes),
        "full_rp" => {
            run("accounts", &mut sys, &mut nodes);
            run("jobs", &mut sys, &mut nodes);
            run("factions", &mut sys, &mut nodes);
            run("economy", &mut sys, &mut nodes);
            run("shops", &mut sys, &mut nodes);
            run("houses", &mut sys, &mut nodes);
            run("vehicles", &mut sys, &mut nodes);
            run("inventory", &mut sys, &mut nodes);
            run("police", &mut sys, &mut nodes);
            run("missions", &mut sys, &mut nodes);
            run("logic", &mut sys, &mut nodes);
            run("atmosphere", &mut sys, &mut nodes);
            run("minigames", &mut sys, &mut nodes);
            run("mednews_gov", &mut sys, &mut nodes);
        }
        _ => {}
    }
    let mut commands = vec![Command::SetSystems {
        systems: Box::new(sys),
    }];
    for entry in nodes {
        commands.push(Command::CreateNode { entry });
    }
    let tpl_id = stable_id("template_instance", template_id);
    if !ir.systems.templates.iter().any(|t| t.id == tpl_id) {
        // Add the template marker via a second SetSystems inside the same tx
        // would lose earlier changes, so include it in the final SetSystems.
        // Rebuild final systems to include marker while keeping changes.
        if let Some(Command::SetSystems { systems }) = commands.first_mut() {
            systems.templates.push(TemplateInstance {
                id: tpl_id,
                template_id: template_id.to_string(),
                name_fa: catalog()
                    .iter()
                    .find(|t| t.id == template_id)
                    .map(|t| t.name_fa.to_string())
                    .unwrap_or_else(|| template_id.to_string()),
                enabled: true,
            });
        }
    }
    Ok(commands)
}
