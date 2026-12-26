#![allow(clippy::field_reassign_with_default)]
//! Stage 73: systems balance tools — numbers derive ONLY from IR, day economy
//! simulation curve, price sanity warnings (never auto-fixed).

use proptest::prelude::*;
use sanforge_core::balance::{balance_report, balance_warnings};
use sanforge_core::codegen::{generate, ExportOptions};
use sanforge_core::systems::{
    Business, EconomyConfig, Faction, FactionRank, House, ItemDef, Job, JobRank, PriceEntry,
    PriceTable, ServerOptions, Shop, ShopStock, Systems, VehicleSystemConfig, WorkPoint,
};
use sanforge_core::{validation, CommandBus, Ir, Vec3};
use uuid::Uuid;

fn shop_with(stock: Vec<ShopStock>, restock: u32) -> Shop {
    Shop {
        id: Uuid::from_u128(0x7301),
        name_fa: "سوپرمارکت".into(),
        enabled: true,
        restock_interval_s: restock,
        stock,
        ..Shop::default()
    }
}

#[test]
fn stage73_report_math_derives_only_from_ir() {
    let mut systems = Systems::default();
    systems.economy = EconomyConfig {
        enabled: true,
        starting_money: 1000,
        starting_bank: 500,
        paycheck_interval_s: 3600,
        tax_percent: 10.0,
        inflation_percent: 5.0,
        price_tables: vec![PriceTable {
            id: Uuid::from_u128(0x7300),
            name_fa: "جدول".into(),
            entries: vec![PriceEntry {
                key: "fuel".into(),
                label_fa: "بنزین".into(),
                price: 4,
            }],
        }],
        ..EconomyConfig::default()
    };
    systems.jobs.push(Job {
        id: Uuid::from_u128(0x7310),
        name_fa: "راننده".into(),
        enabled: true,
        ranks: vec![
            JobRank {
                level: 1,
                title_fa: "کارآموز".into(),
                paycheck: 100,
                skin: 0,
            },
            JobRank {
                level: 3,
                title_fa: "ارشد".into(),
                paycheck: 300,
                skin: 0,
            },
        ],
        work_points: vec![WorkPoint {
            label_fa: "نقطه".into(),
            pos: Vec3::new(1500.0, -1700.0, 15.0),
            radius: 4.0,
            vehicle_model: None,
        }],
        ..Job::default()
    });
    systems.jobs.push(Job {
        enabled: false,
        ..Job::default()
    });
    systems.factions.push(Faction {
        id: Uuid::from_u128(0x7320),
        name_fa: "پلیس".into(),
        enabled: true,
        ranks: vec![FactionRank {
            level: 1,
            title_fa: "افسر".into(),
            permissions: vec![],
            salary: 50,
        }],
        ..Faction::default()
    });
    systems.businesses.push(Business {
        id: Uuid::from_u128(0x7330),
        name_fa: "فروشگاه".into(),
        price: 4800,
        income_per_hour: 100,
        enabled: true,
        ..Business::default()
    });
    systems.houses.push(House {
        id: Uuid::from_u128(0x7340),
        name_fa: "خانه".into(),
        price: 10000,
        rent: 500,
        enabled: true,
        ..House::default()
    });
    systems.shops.push(shop_with(
        vec![ShopStock {
            item_id: None,
            name_fa: "آب".into(),
            price: 20,
            stock: 10,
            restock_amount: 5,
        }],
        3600,
    ));
    systems.vehicles = VehicleSystemConfig {
        enabled: true,
        fuel_enabled: true,
        fuel_capacity_l: 50.0,
        fuel_consumption_per_km: 0.1,
        repair_cost_per_hp: 50,
        impound_fee: 1500,
        ..VehicleSystemConfig::default()
    };

    let mut ir = Ir::new("توازن");
    ir.systems = systems;
    let rep = balance_report(&ir, 10);
    assert_eq!(rep.schema, "sanforge-balance-report/v1");
    assert_eq!(rep.players, 10);
    assert_eq!(rep.jobs.len(), 1, "disabled job excluded");
    let job = &rep.jobs[0];
    assert_eq!(job.entry_paycheck, 100);
    assert_eq!(job.top_paycheck, 300);
    assert_eq!(job.paychecks_per_day, 24.0);
    assert_eq!(job.income_per_day_entry, 2400.0);
    assert_eq!(job.income_per_day_top, 7200.0);
    assert_eq!(rep.totals.job_payroll_per_day, 24000.0);
    assert_eq!(rep.totals.per_player_income_per_day, 2400.0);
    assert_eq!(rep.totals.faction_payroll_per_day, 12000.0);
    assert_eq!(rep.businesses[0].income_per_day, 2400);
    assert_eq!(rep.businesses[0].payback_days, Some(2.0));
    assert_eq!(rep.houses[0].payback_days, Some(20.0));
    assert_eq!(rep.shops[0].stock_value, 200);
    assert_eq!(rep.shops[0].potential_sales_per_day, 2400.0);
    assert_eq!(rep.vehicle_costs.fuel_price, Some(4));
    assert_eq!(rep.vehicle_costs.cost_per_100km, Some(40.0));
    assert_eq!(rep.vehicle_costs.range_per_tank_km, Some(500.0));
    assert_eq!(rep.totals.gross_income_per_day, 29300.0);
    assert_eq!(rep.totals.tax_per_day, 2930.0);
    assert_eq!(rep.totals.net_per_day, 26370.0);
    assert_eq!(rep.totals.starting_money_after_inflation, 1050);
    assert_eq!(rep.totals.starting_bank_after_inflation, 525);

    // Day curve: 25 points, starts at 0, ends exactly at daily totals, monotonic.
    assert_eq!(rep.hourly_curve.len(), 25);
    assert_eq!(rep.hourly_curve[0].income, 0.0);
    assert_eq!(rep.hourly_curve[24].income, rep.totals.gross_income_per_day);
    assert_eq!(rep.hourly_curve[24].tax, rep.totals.tax_per_day);
    assert_eq!(rep.hourly_curve[24].net, rep.totals.net_per_day);
    for w in rep.hourly_curve.windows(2) {
        assert!(w[1].income >= w[0].income - 0.02, "curve must be monotonic");
        assert!(w[1].net >= w[0].net - 0.02);
    }
    // hour 1: one paycheck (100*10=1000) + 1/24 of other daily income (5300/24).
    let expect_h1 = 1000.0 + 5300.0 / 24.0;
    assert!((rep.hourly_curve[1].income - expect_h1).abs() < 0.05);

    // Scaling players only changes player-derived parts.
    let rep2 = balance_report(&ir, 20);
    assert_eq!(rep2.totals.job_payroll_per_day, 48000.0);
    assert_eq!(rep2.totals.per_player_income_per_day, 2400.0);
    assert_eq!(rep2.totals.gross_income_per_day, 24000.0 * 2.0 + 5300.0);
    // Deterministic.
    assert_eq!(rep, balance_report(&ir, 10));
    assert!(rep.sources_fa.len() >= 5);
}

#[test]
fn stage73_balance_warnings_are_persian_validation_warnings_never_autofixed() {
    let mut systems = Systems::default();
    systems.economy = EconomyConfig {
        enabled: true,
        starting_money: 500,
        paycheck_interval_s: 3600,
        tax_percent: 40.0,
        inflation_percent: 25.0,
        ..EconomyConfig::default()
    };
    systems.jobs.push(Job {
        id: Uuid::from_u128(0x7401),
        name_fa: "شغل بدون دستمزد".into(),
        enabled: true,
        ranks: vec![JobRank {
            level: 1,
            title_fa: "کارآموز".into(),
            paycheck: 0,
            skin: 0,
        }],
        work_points: vec![WorkPoint {
            label_fa: "نقطه".into(),
            pos: Vec3::new(1500.0, -1700.0, 15.0),
            radius: 4.0,
            vehicle_model: None,
        }],
        ..Job::default()
    });
    systems.items.push(ItemDef {
        id: Uuid::from_u128(0x7402),
        name_fa: "آب".into(),
        price: 30,
        ..ItemDef::default()
    });
    systems.items.push(ItemDef {
        id: Uuid::from_u128(0x7406),
        name_fa: "نان".into(),
        price: 0,
        ..ItemDef::default()
    });
    systems.shops.push(shop_with(
        vec![
            ShopStock {
                item_id: Some(Uuid::from_u128(0x7402)),
                name_fa: "آب".into(),
                price: 20,
                stock: 5,
                restock_amount: 2,
            },
            ShopStock {
                item_id: Some(Uuid::from_u128(0x7406)),
                name_fa: "نان".into(),
                price: 0,
                stock: 0,
                restock_amount: 0,
            },
        ],
        0,
    ));
    systems.businesses.push(Business {
        id: Uuid::from_u128(0x7403),
        name_fa: "کسب‌وکار کند".into(),
        price: 100_000,
        income_per_hour: 10,
        enabled: true,
        ..Business::default()
    });
    systems.houses.push(House {
        id: Uuid::from_u128(0x7404),
        name_fa: "خانهٔ گران".into(),
        price: 100,
        rent: 500,
        enabled: true,
        ..House::default()
    });
    systems.factions.push(Faction {
        id: Uuid::from_u128(0x7405),
        name_fa: "دستهٔ بدهکار".into(),
        enabled: true,
        ranks: vec![FactionRank {
            level: 1,
            title_fa: "عضو".into(),
            permissions: vec![],
            salary: -5,
        }],
        ..Faction::default()
    });
    systems.vehicles = VehicleSystemConfig {
        enabled: true,
        fuel_enabled: true,
        fuel_capacity_l: 0.0,
        fuel_consumption_per_km: 0.0,
        ..VehicleSystemConfig::default()
    };
    let mut ir = Ir::new("هشدارها");
    ir.systems = systems;

    let warnings = balance_warnings(&ir);
    let codes: Vec<&str> = warnings.iter().map(|w| w.code.as_str()).collect();
    for expected in [
        "balance_tax_high",
        "balance_inflation_high",
        "balance_job_paycheck_nonpositive",
        "balance_item_price_nonpositive",
        "balance_shop_price_nonpositive",
        "balance_shop_restock_zero",
        "balance_shop_below_base_price",
        "balance_business_slow_payback",
        "balance_house_rent_exceeds_price",
        "balance_faction_salary_negative",
        "balance_fuel_price_missing",
        "balance_vehicle_consumption_invalid",
    ] {
        assert!(
            codes.contains(&expected),
            "missing warning {expected}: {codes:?}"
        );
    }
    assert!(warnings.iter().all(|w| !w.message_fa.trim().is_empty()));
    assert!(warnings.iter().all(|w| w.code.starts_with("balance_")));

    // Reported by the Issue Center as warnings, but never auto-fixed.
    let summary = validation::issue_summary(&ir);
    let issue_codes: Vec<String> = summary["issues"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|i| i["code"].as_str().map(str::to_string))
        .collect();
    assert!(issue_codes.iter().any(|c| c == "balance_tax_high"));
    assert!(summary["warnings"].as_u64().unwrap() >= warnings.len() as u64);
    for w in &warnings {
        assert!(
            validation::fix_commands(&ir, w).is_none(),
            "balance warning {} must never be auto-fixed",
            w.code
        );
    }
    assert!(!summary["fixable_codes"]
        .as_array()
        .unwrap()
        .iter()
        .any(|c| c.as_str().unwrap().starts_with("balance_")));

    // Balance warnings are warnings, not codegen blockers: export still generates.
    let mut ok_systems = Systems::default();
    ok_systems.economy = EconomyConfig {
        enabled: true,
        tax_percent: 40.0,
        starting_money: 5000,
        paycheck_interval_s: 3600,
        ..EconomyConfig::default()
    };
    let mut ok_ir = Ir::new("خروجی با هشدار توازن");
    ok_ir.systems = ok_systems;
    assert!(!ir.validate().iter().any(|i| i.code.starts_with("balance_")));
    let pkg =
        generate(&ok_ir, &ExportOptions::openmp()).expect("balance warning must not block export");
    assert!(!pkg.files.is_empty());
    // And full_rp report stays warning-code clean/consistent.
    let mut bus = CommandBus::new(Ir::new("کامل"));
    let cmds = sanforge_core::templates::apply_template(bus.ir(), "full_rp").unwrap();
    bus.execute(sanforge_core::Transaction::human("قالب", cmds))
        .unwrap();
    let rep = balance_report(bus.ir(), 10);
    assert!(rep.jobs.len() >= 8 && rep.totals.gross_income_per_day > 0.0);
    assert!(rep.hourly_curve.len() == 25);
    let _ = ServerOptions::default();
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn stage73_balance_report_property(
        players in 1u32..=50,
        interval in prop::sample::select(vec![60u32, 300, 600, 1800, 3600, 7200]),
        paycheck in 0i64..=1500,
        tax in 0.0f32..=60.0,
        inflation in -10.0f32..=40.0,
        biz_hour in 0i64..=3000,
        rent in 0i64..=2000,
    ) {
        let mut systems = Systems::default();
        systems.economy = EconomyConfig {
            enabled: true,
            starting_money: 5000,
            paycheck_interval_s: interval,
            tax_percent: tax,
            inflation_percent: inflation,
            price_tables: vec![PriceTable {
                id: Uuid::from_u128(0x7500),
                name_fa: "قیمت".into(),
                entries: vec![PriceEntry { key: "fuel".into(), label_fa: "بنزین".into(), price: 4 }],
            }],
            ..EconomyConfig::default()
        };
        systems.jobs.push(Job {
            id: Uuid::from_u128(0x7501),
            name_fa: "کار".into(),
            enabled: true,
            ranks: vec![JobRank { level: 1, title_fa: "پایه".into(), paycheck, skin: 0 }],
            ..Job::default()
        });
        systems.businesses.push(Business {
            id: Uuid::from_u128(0x7502),
            name_fa: "مغازه".into(),
            price: 20_000,
            income_per_hour: biz_hour,
            enabled: true,
            ..Business::default()
        });
        systems.houses.push(House {
            id: Uuid::from_u128(0x7503),
            name_fa: "خانه".into(),
            price: 50_000,
            rent,
            enabled: true,
            ..House::default()
        });
        systems.vehicles = VehicleSystemConfig {
            enabled: true,
            fuel_enabled: true,
            fuel_capacity_l: 45.0,
            fuel_consumption_per_km: 0.12,
            ..VehicleSystemConfig::default()
        };
        let mut ir = Ir::new("property");
        ir.systems = systems;
        let rep = balance_report(&ir, players);
        prop_assert_eq!(rep.schema.as_str(), "sanforge-balance-report/v1");
        prop_assert_eq!(rep.hourly_curve.len(), 25);
        prop_assert_eq!(rep.hourly_curve[0].income, 0.0);
        let end = &rep.hourly_curve[24];
        prop_assert!((end.income - rep.totals.gross_income_per_day).abs() < 0.05);
        prop_assert!((end.tax - rep.totals.tax_per_day).abs() < 0.05);
        prop_assert!((end.net - rep.totals.net_per_day).abs() < 0.05);
        for w in rep.hourly_curve.windows(2) {
            prop_assert!(w[1].income >= w[0].income - 0.02);
            prop_assert!(w[1].net >= w[0].net - 0.02);
        }
        let paychecks = 86400.0 / interval as f64;
        prop_assert!((rep.totals.paychecks_per_day - paychecks).abs() < 0.01);
        prop_assert!((rep.totals.job_payroll_per_day - paycheck as f64 * players as f64 * paychecks).abs() < 0.1);
        prop_assert_eq!(rep.totals.business_income_per_day, (biz_hour.max(0) * 24) as f64);
        prop_assert_eq!(rep.totals.house_rent_per_day, rent as f64);
        prop_assert_eq!(rep.totals.tax_per_day, ((rep.totals.gross_income_per_day * tax as f64 / 100.0) * 100.0).round() / 100.0);
        prop_assert!(rep.totals.net_per_day <= rep.totals.gross_income_per_day + 0.01);
        prop_assert!(rep.warnings.iter().all(|w| w.code.starts_with("balance_")));
        prop_assert_eq!(&rep, &balance_report(&ir, players));
    }
}
