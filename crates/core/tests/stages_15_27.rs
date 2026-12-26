//! Stages 15–23 and 27: RP system authoring, validation, codegen and template
//! gallery guarantees (jobs, factions, economy, shops, houses, vehicles,
//! inventory, police, missions, full RP template).

use sanforge_core::codegen::{generate, ExportOptions};
use sanforge_core::systems::*;
use sanforge_core::templates::{apply_template, catalog, stable_id};
use sanforge_core::{
    canonical_json, Command, CommandBus, Ir, IrNode, Node, Target, Transaction, Vec3,
};
use uuid::Uuid;

fn apply(bus: &mut CommandBus, id: &str) {
    let cmds = apply_template(bus.ir(), id).unwrap();
    bus.execute(Transaction::human(format!("قالب {id}"), cmds))
        .unwrap();
}

#[test]
fn stage15_jobs_authoring_validation_and_codegen() {
    let mut bus = CommandBus::new(Ir::new("شغل‌ها"));
    apply(&mut bus, "jobs_rp");
    assert!(bus.ir().validate().is_empty());
    assert_eq!(bus.ir().systems.jobs.len(), 8);
    let pkg = generate(bus.ir(), &ExportOptions::openmp()).unwrap();
    let pawn = pkg.file("gamemodes/sanforge.pwn").unwrap().content.clone();
    assert!(pawn.contains("SF_JobPaycheck"));
    assert!(pkg.manifest["counts"]["jobs"] == 8);
    assert!(pkg.manifest["features"]
        .as_array()
        .unwrap()
        .iter()
        .any(|f| f["id"] == "system.jobs"));

    // Paycheck point validation: no work point -> rejected.
    let mut job = bus.ir().systems.jobs[0].clone();
    job.work_points.clear();
    let err = bus
        .execute(Transaction::human("بی‌نقطه", vec![Command::JobSet { job }]))
        .unwrap_err();
    assert!(err.iter().any(|i| i.code == "job_no_work_point"));
    // Negative paycheck rejected.
    let mut job2 = bus.ir().systems.jobs[0].clone();
    job2.ranks[0].paycheck = -10;
    let err = bus
        .execute(Transaction::human(
            "حقوق منفی",
            vec![Command::JobSet { job: job2 }],
        ))
        .unwrap_err();
    assert!(err.iter().any(|i| i.code == "job_paycheck_negative"));
    // SetPaycheck command + undo.
    let job_id = bus.ir().systems.jobs[0].id;
    let old = bus.ir().systems.jobs[0].ranks[0].paycheck;
    bus.execute(Transaction::human(
        "حقوق",
        vec![Command::SetPaycheck {
            job_id,
            rank_index: 0,
            paycheck: 1234,
        }],
    ))
    .unwrap();
    assert_eq!(bus.ir().systems.jobs[0].ranks[0].paycheck, 1234);
    bus.undo().unwrap();
    assert_eq!(bus.ir().systems.jobs[0].ranks[0].paycheck, old);
}

#[test]
fn stage16_factions_turf_cross_refs_and_boot() {
    let mut bus = CommandBus::new(Ir::new("دسته‌ها"));
    apply(&mut bus, "factions_rp");
    assert!(bus.ir().validate().is_empty());
    let gang = bus
        .ir()
        .systems
        .factions
        .iter()
        .find(|f| f.kind == FactionKind::Gang)
        .unwrap()
        .clone();
    assert!(!gang.turfs.is_empty());
    let turf = gang.turfs[0];
    assert!(matches!(
        bus.ir().nodes.get(&turf).map(|n| &n.node),
        Some(Node::Zone {
            zone_kind: ZoneKind::Gang,
            ..
        })
    ));
    let pkg = generate(bus.ir(), &ExportOptions::openmp()).unwrap();
    let pawn = pkg.file("gamemodes/sanforge.pwn").unwrap().content.clone();
    assert!(pawn.contains("GangZoneCreate("));
    assert!(pkg.manifest["counts"]["factions"] == 5);
    // Deleting a referenced turf is rejected atomically.
    let err = bus
        .execute(Transaction::human(
            "حذف قلمرو",
            vec![Command::RemoveNode { id: turf }],
        ))
        .unwrap_err();
    assert!(err
        .iter()
        .any(|i| i.code == "faction_turf_missing" || i.code == "faction_turf_missing"));
    assert!(bus.ir().nodes.contains_key(&turf));
    // Broken faction vehicle model rejected.
    let mut bad = gang.clone();
    bad.vehicles.push(FactionVehicle {
        model: 9999,
        pos: Vec3::new(0.0, 0.0, 0.0),
        color1: 0,
        color2: 1,
    });
    let err = bus
        .execute(Transaction::human(
            "ماشین بد",
            vec![Command::FactionSet { faction: bad }],
        ))
        .unwrap_err();
    assert!(err.iter().any(|i| i.code == "faction_vehicle_model"));
}

#[test]
fn stage17_economy_simulator_prices_and_anti_dupe_codegen() {
    let mut bus = CommandBus::new(Ir::new("اقتصاد"));
    apply(&mut bus, "economy_rp");
    apply(&mut bus, "jobs_rp");
    assert!(bus.ir().systems.economy.enabled);
    let sim = bus.ir().systems.economy.simulate(&bus.ir().systems, 10);
    assert_eq!(sim.players, 10);
    assert!(sim.salaries_per_hour > 0);
    assert_eq!(
        sim.tax_per_hour,
        ((sim.gross_income_per_hour as f64) * (bus.ir().systems.economy.tax_percent as f64 / 100.0))
            .round() as i64
    );
    assert_eq!(
        sim.net_per_hour,
        sim.gross_income_per_hour - sim.salaries_per_hour - sim.tax_per_hour
    );
    let pkg = generate(bus.ir(), &ExportOptions::openmp()).unwrap();
    let pawn = pkg.file("gamemodes/sanforge.pwn").unwrap().content.clone();
    assert!(pawn.contains("SF_GuardMoney"));
    assert!(pawn.contains("SF_NewPlayerEconomy"));
    assert!(pkg.manifest["counts"]["economy"] == 1);

    // Price table editing via SetPrice + undo.
    let table = bus.ir().systems.economy.price_tables[0].id;
    bus.execute(Transaction::human(
        "قیمت",
        vec![Command::SetPrice {
            table_id: table,
            key: "food".into(),
            label_fa: "غذا".into(),
            price: 99,
        }],
    ))
    .unwrap();
    assert!(bus.ir().systems.economy.price_tables[0]
        .entries
        .iter()
        .any(|e| e.key == "food" && e.price == 99));
    bus.undo().unwrap();
    assert!(bus.ir().systems.economy.price_tables[0]
        .entries
        .iter()
        .any(|e| e.key == "food" && e.price == 25));
    // Tax sanity rule.
    let mut bad = bus.ir().systems.economy.clone();
    bad.tax_percent = 150.0;
    let err = bus
        .execute(Transaction::human(
            "مالیات",
            vec![Command::SetEconomy { economy: bad }],
        ))
        .unwrap_err();
    assert!(err.iter().any(|i| i.code == "tax_out_of_range"));
}

#[test]
fn stage18_shops_business_buy_sell_and_validation() {
    let mut bus = CommandBus::new(Ir::new("فروشگاه"));
    apply(&mut bus, "shops_rp");
    assert!(bus.ir().validate().is_empty());
    let shop = bus.ir().systems.shops[0].clone();
    let business = bus.ir().systems.businesses[0].clone();
    assert_eq!(shop.owner_business, Some(business.id));
    // Business buy/sell flow via command.
    bus.execute(Transaction::human(
        "خرید کسب‌وکار",
        vec![Command::BusinessSet {
            business: Business {
                owner: "بازیکن".into(),
                for_sale: false,
                ..business.clone()
            },
        }],
    ))
    .unwrap();
    assert!(!bus.ir().systems.businesses[0].for_sale);
    assert_eq!(bus.ir().systems.businesses[0].owner, "بازیکن");
    bus.execute(Transaction::human(
        "فروش کسب‌وکار",
        vec![Command::BusinessSet {
            business: business.clone(),
        }],
    ))
    .unwrap();
    assert!(bus.ir().systems.businesses[0].for_sale);
    // Shop without stock rejected.
    let mut no_stock = shop.clone();
    no_stock.stock.clear();
    let err = bus
        .execute(Transaction::human(
            "بی‌موجودی",
            vec![Command::ShopSet { shop: no_stock }],
        ))
        .unwrap_err();
    assert!(err.iter().any(|i| i.code == "shop_no_stock"));
    // Deleting a referenced business rejected atomically.
    let err = bus
        .execute(Transaction::human(
            "حذف کسب‌وکار",
            vec![Command::BusinessDelete { id: business.id }],
        ))
        .unwrap_err();
    assert!(err.iter().any(|i| i.code == "shop_owner_missing"));
    let pkg = generate(bus.ir(), &ExportOptions::openmp()).unwrap();
    assert!(pkg.manifest["features"]
        .as_array()
        .unwrap()
        .iter()
        .any(|f| f["id"] == "system.shops"));
}

#[test]
fn stage19_houses_interiors_furniture_and_cross_refs() {
    let mut bus = CommandBus::new(Ir::new("خانه"));
    apply(&mut bus, "houses_rp");
    assert!(bus.ir().validate().is_empty());
    let house = bus.ir().systems.houses[0].clone();
    assert!(house.interior_node.is_some());
    assert!(house.furniture.len() >= 2);
    let pkg = generate(bus.ir(), &ExportOptions::openmp()).unwrap();
    assert!(pkg.manifest["counts"]["houses"] == 1);
    // Furniture editing via HouseSet + undo.
    let mut with_more = house.clone();
    with_more.furniture.push(FurnitureItem {
        name_fa: "میز".into(),
        model: 2315,
        pos: Vec3::new(3.0, 3.0, 10.0),
        rot: Vec3::new(0.0, 0.0, 0.0),
    });
    bus.execute(Transaction::human(
        "میز",
        vec![Command::HouseSet { house: with_more }],
    ))
    .unwrap();
    assert_eq!(
        bus.ir().systems.houses[0].furniture.len(),
        house.furniture.len() + 1
    );
    bus.undo().unwrap();
    assert_eq!(
        bus.ir().systems.houses[0].furniture.len(),
        house.furniture.len()
    );
    // Missing interior reference rejected.
    let interior_id = house.interior_node.unwrap();
    let err = bus
        .execute(Transaction::human(
            "حذف اینتریور",
            vec![Command::RemoveNode { id: interior_id }],
        ))
        .unwrap_err();
    assert!(err.iter().any(|i| i.code == "house_interior_missing"));
    // House validation rejects bad vehicle model.
    let mut bad = house.clone();
    bad.vehicle_models.push(123);
    let err = bus
        .execute(Transaction::human(
            "ماشین",
            vec![Command::HouseSet { house: bad }],
        ))
        .unwrap_err();
    assert!(err.iter().any(|i| i.code == "house_vehicle_model"));
}

#[test]
fn stage20_vehicles_system_and_2000_limit() {
    let mut bus = CommandBus::new(Ir::new("ماشین"));
    apply(&mut bus, "vehicles_rp");
    assert!(bus.ir().systems.vehicles.enabled);
    assert!(!bus.ir().systems.vehicles.dealerships.is_empty());
    let pkg = generate(bus.ir(), &ExportOptions::openmp()).unwrap();
    let pawn = pkg.file("gamemodes/sanforge.pwn").unwrap().content.clone();
    assert!(pawn.contains("SF_InitVehicleFuel"));
    assert!(pkg.manifest["counts"]["vehicle_system"] == 1);

    // 2000 vehicle limit: validation boundary + command guard.
    let mut ir = Ir::new("سقف ماشین");
    for i in 0..sanforge_core::ir::MAX_VEHICLES {
        let id = Uuid::from_u128(900_000 + i as u128);
        ir.nodes.insert(
            id,
            IrNode {
                id,
                name: "ماشین".into(),
                layer: None,
                node: Node::Vehicle {
                    model: 411,
                    pos: Vec3::new(0.0, 0.0, 0.0),
                    rot: Vec3::new(0.0, 0.0, 0.0),
                    color1: 1,
                    color2: 1,
                },
            },
        );
    }
    assert!(ir.validate().is_empty());
    let mut bus2 = CommandBus::new(ir);
    let err = bus2
        .execute(Transaction::human(
            "یکی بیشتر",
            vec![Command::PlaceVehicle {
                id: Uuid::from_u128(999_999),
                name: "اضافه".into(),
                model: 411,
                pos: Vec3::new(0.0, 0.0, 0.0),
                rot: Vec3::new(0.0, 0.0, 0.0),
                color1: 1,
                color2: 1,
            }],
        ))
        .unwrap_err();
    assert!(err.iter().any(|i| i.code == "too_many_vehicles"));
    assert_eq!(bus2.ir().vehicle_count(), 2000);
}

#[test]
fn stage21_inventory_items_effects_and_codegen() {
    let mut bus = CommandBus::new(Ir::new("کوله"));
    apply(&mut bus, "inventory_rp");
    assert!(bus.ir().validate().is_empty());
    let items = bus.ir().systems.items.clone();
    assert!(items.iter().any(|i| i.name_fa == "آب معدنی"));
    assert!(items.iter().any(|i| i.name_fa == "گوشی"));
    let pkg = generate(bus.ir(), &ExportOptions::openmp()).unwrap();
    let pawn = pkg.file("gamemodes/sanforge.pwn").unwrap().content.clone();
    assert!(pawn.contains("SF_UseItem_"));
    assert!(pkg.manifest["counts"]["items"].as_u64().unwrap() >= 4);
    assert!(pkg.manifest["counts"]["dialogs"].as_u64().unwrap() >= 1);
    // Invalid weight/stack.
    let mut bad = items[0].clone();
    bad.weight = 0.0;
    bad.max_stack = 0;
    let err = bus
        .execute(Transaction::human(
            "آیتم بد",
            vec![Command::ItemSet { item: bad }],
        ))
        .unwrap_err();
    assert!(err.iter().any(|i| i.code == "item_weight_invalid"));
    assert!(err.iter().any(|i| i.code == "item_stack_zero"));
    // Effect sentence persisted in item card data.
    let heal = items
        .iter()
        .find(|i| matches!(i.effect, ItemEffect::Heal { .. }))
        .unwrap();
    assert!(heal.usable);
}

#[test]
fn stage22_police_prison_and_faction_integration() {
    let mut bus = CommandBus::new(Ir::new("پلیس"));
    apply(&mut bus, "police_rp");
    assert!(bus.ir().validate().is_empty());
    assert!(bus.ir().systems.police.enabled);
    let fac = bus.ir().systems.police.police_faction.unwrap();
    let faction = bus
        .ir()
        .systems
        .factions
        .iter()
        .find(|f| f.id == fac)
        .unwrap();
    assert_eq!(faction.kind, FactionKind::Police);
    assert!(!bus.ir().systems.police.cells.is_empty());
    let pkg = generate(bus.ir(), &ExportOptions::openmp()).unwrap();
    let pawn = pkg.file("gamemodes/sanforge.pwn").unwrap().content.clone();
    assert!(pawn.contains("SF_ArrestPlayer"));
    assert!(pawn.contains("SetPlayerWantedLevel"));
    assert!(pkg.manifest["counts"]["police"] == 1);
    // Wanted stars sanity.
    let mut bad = bus.ir().systems.police.clone();
    bad.wanted_max_stars = 9;
    let err = bus
        .execute(Transaction::human(
            "ستاره",
            vec![Command::SetPolice { police: bad }],
        ))
        .unwrap_err();
    assert!(err.iter().any(|i| i.code == "wanted_stars_invalid"));
    // Missing faction reference.
    let mut bad2 = bus.ir().systems.police.clone();
    bad2.police_faction = Some(Uuid::new_v4());
    let err = bus
        .execute(Transaction::human(
            "دسته",
            vec![Command::SetPolice { police: bad2 }],
        ))
        .unwrap_err();
    assert!(err.iter().any(|i| i.code == "police_faction_missing"));
}

#[test]
fn stage23_missions_events_timeline_and_reorder() {
    let mut bus = CommandBus::new(Ir::new("مأموریت"));
    apply(&mut bus, "missions_rp");
    assert!(bus.ir().validate().is_empty());
    let mission = bus.ir().systems.missions[0].clone();
    assert!(mission.steps.len() >= 2);
    let pkg = generate(bus.ir(), &ExportOptions::openmp()).unwrap();
    let pawn = pkg.file("gamemodes/sanforge.pwn").unwrap().content.clone();
    assert!(pawn.contains("SF_MissionStepReached"));
    assert!(pkg.manifest["counts"]["missions"] == 1);
    assert!(pkg.manifest["counts"]["events"] == 1);

    let after = MissionStep {
        id: Uuid::from_u128(0x2311),
        title_fa: "مرحلهٔ سوم".into(),
        kind: MissionStepKind::GoTo {
            pos: Vec3::new(1600.0, -1700.0, 14.0),
            radius: 4.0,
        },
        timer_s: Some(60),
        reward_money: 100,
        reward_item: None,
    };
    bus.execute(Transaction::human(
        "مرحله",
        vec![Command::AddMissionStep {
            mission_id: mission.id,
            step: after.clone(),
        }],
    ))
    .unwrap();
    assert_eq!(
        bus.ir().systems.missions[0].steps.len(),
        mission.steps.len() + 1
    );
    let reordered = vec![after.id, mission.steps[1].id, mission.steps[0].id];
    bus.execute(Transaction::human(
        "ترتیب",
        vec![Command::ReorderSteps {
            mission_id: mission.id,
            step_ids: reordered.clone(),
        }],
    ))
    .unwrap();
    let ids: Vec<Uuid> = bus.ir().systems.missions[0]
        .steps
        .iter()
        .map(|s| s.id)
        .collect();
    assert_eq!(ids, reordered);
    bus.undo().unwrap();
    assert_eq!(
        bus.ir().systems.missions[0].steps.len(),
        mission.steps.len() + 1
    );
    bus.undo().unwrap();
    assert_eq!(
        bus.ir().systems.missions[0].steps.len(),
        mission.steps.len()
    );
    // Mission with no steps rejected.
    let mut empty = mission.clone();
    empty.steps.clear();
    let err = bus
        .execute(Transaction::human(
            "خالی",
            vec![Command::MissionSet { mission: empty }],
        ))
        .unwrap_err();
    assert!(err.iter().any(|i| i.code == "mission_steps_empty"));
    assert_eq!(stable_id("job", "taxi"), stable_id("job", "taxi"));
    assert_ne!(stable_id("job", "taxi"), stable_id("job", "mechanic"));
}

#[test]
fn stage27_template_gallery_all_apply_validate_and_codegen() {
    for t in catalog() {
        let mut bus = CommandBus::new(Ir::new(format!("قالب {}", t.name_fa)));
        if t.id != "blank" {
            apply(&mut bus, t.id);
        }
        let issues = bus.ir().validate();
        assert!(issues.is_empty(), "template {} invalid: {issues:?}", t.id);
        for target in [Target::OpenMp, Target::Classic] {
            let pkg = generate(bus.ir(), &ExportOptions::with_target(target));
            assert!(
                pkg.is_ok(),
                "template {} codegen {:?} failed: {:?}",
                t.id,
                target,
                pkg.err()
            );
        }
        let before = canonical_json(bus.ir()).unwrap();
        if t.id != "blank" {
            let again = apply_template(bus.ir(), t.id).unwrap();
            bus.execute(Transaction::human("دوباره", again)).unwrap();
            assert_eq!(
                canonical_json(bus.ir()).unwrap(),
                before,
                "template {} not idempotent",
                t.id
            );
        }
    }
    // Full RP template fixture matches fresh application.
    let mut bus = CommandBus::new(Ir::new("Golden RP"));
    apply(&mut bus, "full_rp");
    let fixture = sanforge_core::from_canonical(include_str!("fixtures/full_rp.json")).unwrap();
    assert_eq!(
        canonical_json(bus.ir()).unwrap(),
        canonical_json(&fixture).unwrap()
    );
    let pkg = generate(bus.ir(), &ExportOptions::openmp()).unwrap();
    let pawn = pkg.file("gamemodes/golden-rp.pwn").unwrap().content.clone();
    for needle in [
        "SF_HashPassword",
        "SF_JobPaycheck",
        "SF_GuardMoney",
        "SF_ArrestPlayer",
        "SF_MissionStepReached",
        "SF_RunRule_",
        "ShowPlayerDialog",
        "GangZoneCreate",
    ] {
        assert!(pawn.contains(needle), "full RP missing {needle}");
    }
    assert!(pkg
        .file("database/schema.sql")
        .unwrap()
        .content
        .contains("CREATE TABLE"));
}
