//! Stage 36: world atmosphere, dynamic zones, races/checkpoints, teleports,
//! custom interiors and weather/time codegen.

use sanforge_core::codegen::{generate, ExportOptions};
use sanforge_core::systems::{AmbienceZone, RaceDef, WeatherCycle};
use sanforge_core::templates::apply_template;
use sanforge_core::{Command, CommandBus, Ir, Transaction, Vec3};

#[test]
fn atmosphere_and_minigames_templates_codegen_boot_surfaces() {
    let mut bus = CommandBus::new(Ir::new("جهان"));
    let cmds = apply_template(bus.ir(), "atmosphere_rp").unwrap();
    bus.execute(Transaction::human("آب‌وهوا", cmds)).unwrap();
    let cmds = apply_template(bus.ir(), "minigames_rp").unwrap();
    bus.execute(Transaction::human("مسابقه", cmds)).unwrap();
    assert!(bus.ir().validate().is_empty());
    assert!(!bus.ir().systems.weather_cycles.is_empty());
    assert!(!bus.ir().systems.ambience_zones.is_empty());
    assert!(!bus.ir().systems.races.is_empty());
    assert!(bus
        .ir()
        .nodes
        .values()
        .any(|n| matches!(n.node, sanforge_core::Node::RaceCheckpoint { .. })));
    let pkg = generate(bus.ir(), &ExportOptions::openmp()).unwrap();
    let pawn = pkg.file("gamemodes/sanforge.pwn").unwrap().content.clone();
    assert!(pawn.contains("SetWeather("));
    assert!(pkg.manifest["counts"]["weather_cycles"] == 1);
    assert!(pkg.manifest["counts"]["races"] == 1);
    assert!(pkg.manifest["features"]
        .as_array()
        .unwrap()
        .iter()
        .any(|f| f["id"] == "system.races"));
}

#[test]
fn atmosphere_validation_rules() {
    let mut bus = CommandBus::new(Ir::new("جهان"));
    let bad_weather = Command::WeatherCycleSet {
        cycle: WeatherCycle {
            id: uuid::Uuid::from_u128(1),
            name_fa: "خراب".into(),
            weathers: vec![],
            interval_s: 0,
            enabled: true,
        },
    };
    let err = bus
        .execute(Transaction::human("خراب", vec![bad_weather]))
        .unwrap_err();
    assert!(err.iter().any(|i| i.code == "weather_cycle_invalid"));
    let bad_amb = Command::AmbienceSet {
        zone: AmbienceZone {
            id: uuid::Uuid::from_u128(2),
            name_fa: "منطقه".into(),
            pos: Vec3::new(5000.0, 0.0, 0.0),
            radius: -1.0,
            weather: Some(1),
            time_hour: None,
            audio_url: String::new(),
            audio_volume: 2.0,
            enabled: true,
        },
    };
    let err = bus
        .execute(Transaction::human("بد", vec![bad_amb]))
        .unwrap_err();
    assert!(err.iter().any(|i| i.code == "coord_out_of_world"));
    assert!(err.iter().any(|i| i.code == "ambience_invalid"));
    let race = Command::RaceSet {
        race: RaceDef {
            id: uuid::Uuid::from_u128(3),
            name_fa: "مسابقه".into(),
            kind: "race".into(),
            checkpoint_ids: vec![uuid::Uuid::from_u128(999)],
            lobby_pos: Vec3::new(1500.0, -1700.0, 15.0),
            entry_fee: 0,
            reward: 500,
            min_players: 2,
            enabled: true,
        },
    };
    let err = bus
        .execute(Transaction::human("خراب", vec![race]))
        .unwrap_err();
    assert!(err.iter().any(|i| i.code == "race_checkpoint_missing"));
}
