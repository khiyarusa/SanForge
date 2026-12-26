//! Stage 70: open.mp parity deepening — newer natives (draw distance,
//! per-player weather), component-aware config/manifest, parity matrix,
//! validation and classic fallback warnings (never silent breakage).

use sanforge_core::codegen::{component_plan, generate, parity_matrix, ExportOptions};
use sanforge_core::systems::ServerOptions;
use sanforge_core::templates::apply_template;
use sanforge_core::{Command, CommandBus, Ir, Target, Transaction};
use serde_json::Value;

fn full_rp_bus() -> CommandBus {
    let mut bus = CommandBus::new(Ir::new("پاریتی open.mp"));
    let cmds = apply_template(bus.ir(), "full_rp").expect("full_rp template");
    bus.execute(Transaction::human("قالب کامل", cmds))
        .expect("full_rp applies");
    bus.execute(Transaction::human(
        "آبجکت نمونه",
        vec![Command::PlaceObject {
            id: uuid::Uuid::from_u128(0x7001),
            name: "ستون".into(),
            model: 1225,
            pos: sanforge_core::Vec3::new(1500.0, -1700.0, 15.0),
            rot: sanforge_core::Vec3::new(0.0, 0.0, 0.0),
        }],
    ))
    .expect("object placed");
    bus
}

fn set_options(bus: &mut CommandBus, options: ServerOptions) {
    bus.execute(Transaction::human(
        "تنظیمات سرور",
        vec![Command::SetServerOptions {
            options: options.clone(),
        }],
    ))
    .expect("valid server options");
}

#[test]
fn stage70_server_options_validation_command_and_undo() {
    let mut bus = CommandBus::new(Ir::new("سرور"));
    let old = bus.ir().systems.server.clone();
    let next = ServerOptions {
        max_players: 120,
        language: "fa".into(),
        per_player_weather: false,
        object_draw_distance: 420.0,
    };
    set_options(&mut bus, next.clone());
    assert_eq!(bus.ir().systems.server, next);
    bus.undo().unwrap();
    assert_eq!(bus.ir().systems.server, old);
    bus.redo().unwrap();
    assert_eq!(bus.ir().systems.server, next);

    let bad_cases = [
        (
            ServerOptions {
                max_players: 0,
                ..Default::default()
            },
            "server_max_players_invalid",
        ),
        (
            ServerOptions {
                max_players: 1001,
                ..Default::default()
            },
            "server_max_players_invalid",
        ),
        (
            ServerOptions {
                language: "bad lang!".into(),
                ..Default::default()
            },
            "server_language_invalid",
        ),
        (
            ServerOptions {
                object_draw_distance: 10.0,
                ..Default::default()
            },
            "server_object_draw_distance_invalid",
        ),
        (
            ServerOptions {
                object_draw_distance: 9999.0,
                ..Default::default()
            },
            "server_object_draw_distance_invalid",
        ),
    ];
    for (bad, code) in bad_cases {
        let before = bus.ir().systems.server.clone();
        let err = bus
            .execute(Transaction::human(
                "نامعتبر",
                vec![Command::SetServerOptions { options: bad }],
            ))
            .unwrap_err();
        assert!(
            err.iter()
                .any(|i| i.code == code && !i.message_fa.is_empty()),
            "expected {code}, got {err:?}"
        );
        assert_eq!(
            bus.ir().systems.server,
            before,
            "failed command must not mutate"
        );
    }
}

#[test]
fn stage70_openmp_codegen_modern_natives_and_component_config() {
    let mut bus = full_rp_bus();
    set_options(
        &mut bus,
        ServerOptions {
            max_players: 120,
            language: "fa".into(),
            per_player_weather: true,
            object_draw_distance: 420.0,
        },
    );
    let ir = bus.ir();
    let pkg = generate(ir, &ExportOptions::openmp()).expect("openmp generates");
    let pawn = &pkg
        .file("gamemodes/parity-open-mp.pwn")
        .or_else(|| pkg.files.iter().find(|f| f.path.ends_with(".pwn")))
        .expect("pwn file")
        .content;
    assert!(pawn.contains("#include <open.mp>"));
    assert!(
        pawn.contains("SetPlayerWeather(playerid,"),
        "open.mp per-player weather native emitted"
    );
    assert!(
        pawn.contains("(open.mp draw distance)"),
        "draw distance comment present"
    );
    assert!(
        pawn.contains(", 420.0000); //"),
        "CreateObject uses 8th drawDistance arg on open.mp"
    );

    let config: Value =
        serde_json::from_str(&pkg.file("config.json").expect("config.json").content).unwrap();
    assert_eq!(config["max_players"], 120);
    assert_eq!(config["language"], "fa");
    assert_eq!(
        config["network"]["allow_037_clients"],
        serde_json::json!(true)
    );
    assert!(config["network"]["stream_radius"].as_f64().unwrap() >= 100.0);
    assert!(config["network"]["stream_rate"].as_u64().unwrap() >= 250);
    assert!(config["game"]["time"].as_u64().unwrap() <= 23);
    assert!(config["game"]["weather"].is_number());
    assert!(config["game"]["use_zone_names"].is_boolean());
    assert!(config["pawn"]["main_scripts"][0]
        .as_str()
        .unwrap()
        .contains(' '));

    let comps = &pkg.manifest["components"]["openmp"];
    let required: Vec<&str> = comps["required"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    for needed in ["Pawn", "Classes", "Objects", "Dialogs", "Databases"] {
        assert!(
            required.contains(&needed),
            "missing open.mp component {needed}: {required:?}"
        );
    }
    assert!(pkg.manifest["components"]["classic"]["include"]
        .as_str()
        .unwrap()
        .contains("a_samp.inc"));
    assert_eq!(
        pkg.manifest["components"]["allow_037_clients"],
        serde_json::json!(true)
    );

    let features = pkg.features;
    let draw = features
        .iter()
        .find(|f| f.id == "openmp.object_draw_distance")
        .expect("draw distance feature row");
    assert_eq!(draw.openmp, "native");
    assert_eq!(draw.classic, "fallback");
    let weather = features
        .iter()
        .find(|f| f.id == "openmp.player_weather")
        .expect("player weather feature row");
    assert_eq!(weather.openmp, "native");
    assert_eq!(weather.classic, "fallback");
    assert!(features.iter().any(|f| f.id == "openmp.components_config"));
    // Determinism parity.
    let pkg2 = generate(ir, &ExportOptions::openmp()).unwrap();
    assert_eq!(
        pkg.files, pkg2.files,
        "open.mp codegen must stay deterministic"
    );
}

#[test]
fn stage70_classic_never_silently_broken_and_warns_fallbacks() {
    let mut bus = full_rp_bus();
    set_options(
        &mut bus,
        ServerOptions {
            max_players: 90,
            language: "fa".into(),
            per_player_weather: true,
            object_draw_distance: 420.0,
        },
    );
    let ir = bus.ir();
    let pkg = generate(ir, &ExportOptions::classic()).expect("classic generates");
    let pawn = &pkg
        .files
        .iter()
        .find(|f| f.path.ends_with(".pwn"))
        .unwrap()
        .content;
    assert!(pawn.contains("#include <a_samp>"));
    assert!(
        !pawn.contains("SetPlayerWeather"),
        "classic must not call open.mp-only native"
    );
    assert!(
        pawn.contains("SetWeather("),
        "classic falls back to global SetWeather"
    );
    assert!(!pawn.contains("(open.mp draw distance)"));
    assert!(pawn.contains("AddStaticVehicleEx("));

    let cfg = &pkg.file("server.cfg").expect("server.cfg").content;
    assert!(cfg.contains("maxplayers 90"));
    assert!(cfg.contains("gamemode0 "));

    let warnings: Vec<String> = pkg.manifest["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect();
    assert!(
        warnings.iter().any(|w| w.contains("فاصلهٔ نمایش آبجکت")),
        "missing draw distance warning: {warnings:?}"
    );
    assert!(
        warnings
            .iter()
            .any(|w| w.contains("آب‌وهوای هر بازیکن") || w.contains("SetPlayerWeather")),
        "missing weather warning: {warnings:?}"
    );
    assert!(
        !warnings.is_empty(),
        "classic export must never be silently degraded"
    );
    for f in &pkg.features {
        assert!(
            ["native", "fallback", "plugin", "disabled", "unsupported"]
                .contains(&f.classic.as_str()),
            "unknown classic status {} for {}",
            f.classic,
            f.id
        );
    }
    assert!(pkg
        .features
        .iter()
        .any(|f| f.id == "openmp.player_weather" && f.classic == "fallback"));
    assert!(pkg.manifest["components"]["classic"]["plugins"].is_array());
}

#[test]
fn stage70_parity_matrix_and_weather_off_mode() {
    let mut bus = full_rp_bus();
    let rows = parity_matrix(bus.ir());
    let ids: Vec<&str> = rows.iter().map(|r| r.id.as_str()).collect();
    for wanted in [
        "placement.object",
        "openmp.object_draw_distance",
        "openmp.player_weather",
        "openmp.components_config",
        "world.depth",
        "system.accounts",
    ] {
        assert!(ids.contains(&wanted), "parity matrix missing {wanted}");
    }
    assert!(rows.iter().all(|r| !r.note_fa.trim().is_empty()));
    let plan = component_plan(bus.ir());
    assert!(plan["openmp"]["required"].as_array().unwrap().len() >= 6);
    assert!(plan["openmp"]["bundled_in"]
        .as_str()
        .unwrap()
        .contains("open.mp"));

    // Turning per-player weather off removes the open.mp-only native and the
    // classic fallback warning (both targets use global SetWeather).
    set_options(
        &mut bus,
        ServerOptions {
            per_player_weather: false,
            ..Default::default()
        },
    );
    let ir = bus.ir();
    let openmp = generate(ir, &ExportOptions::openmp()).unwrap();
    let omp_pawn = &openmp
        .files
        .iter()
        .find(|f| f.path.ends_with(".pwn"))
        .unwrap()
        .content;
    assert!(!omp_pawn.contains("SetPlayerWeather("));
    let weather = openmp
        .features
        .iter()
        .find(|f| f.id == "openmp.player_weather")
        .unwrap();
    assert_eq!(weather.openmp, "disabled");
    assert_eq!(weather.classic, "native");
    let classic = generate(ir, &ExportOptions::classic()).unwrap();
    let warnings = classic.manifest["warnings"].as_array().unwrap();
    assert!(!warnings
        .iter()
        .any(|w| w.as_str().unwrap().contains("آب‌وهوای هر بازیکن")));
    assert_eq!(classic.target, Target::Classic);
}
