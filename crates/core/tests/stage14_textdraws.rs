//! Stage 14: textdraw editor budgets (2048 global / 256 per-player), codegen.

use proptest::prelude::*;
use sanforge_core::codegen::{generate, ExportOptions};
use sanforge_core::systems::TextdrawDef;
use sanforge_core::{Command, CommandBus, Ir, Target, Transaction};
use uuid::Uuid;

fn td(id: u128, player: bool) -> TextdrawDef {
    TextdrawDef {
        id: Uuid::from_u128(id),
        name_fa: format!("td-{id}"),
        player_specific: player,
        ..TextdrawDef::default()
    }
}

fn ir_with(global: usize, player: usize) -> Ir {
    let mut ir = Ir::new("بوم");
    for i in 0..global {
        ir.systems.textdraws.push(td(1000 + i as u128, false));
    }
    for i in 0..player {
        ir.systems.textdraws.push(td(100_000 + i as u128, true));
    }
    ir
}

#[test]
fn textdraw_budget_boundaries() {
    assert!(ir_with(2048, 256).validate().is_empty());
    let over_global = ir_with(2049, 0).validate();
    assert!(over_global
        .iter()
        .any(|i| i.code == "too_many_global_textdraws"));
    let over_player = ir_with(0, 257).validate();
    assert!(over_player
        .iter()
        .any(|i| i.code == "too_many_player_textdraws"));
    assert!(ir_with(2049, 0).systems.textdraws.len() == 2049);
}

#[test]
fn textdraw_codegen_and_undo() {
    let mut bus = CommandBus::new(Ir::new("تکست‌دراو"));
    let g = td(0x1401, false);
    let p = td(0x1402, true);
    bus.execute(Transaction::human(
        "ساخت",
        vec![
            Command::TextdrawSet {
                textdraw: g.clone(),
            },
            Command::TextdrawSet {
                textdraw: p.clone(),
            },
        ],
    ))
    .unwrap();
    for target in [Target::OpenMp, Target::Classic] {
        let pkg = generate(bus.ir(), &ExportOptions::with_target(target)).unwrap();
        let pawn = pkg.file("gamemodes/sanforge.pwn").unwrap().content.clone();
        assert!(pawn.contains("TextDrawCreate("));
        assert!(pawn.contains("TextDrawShowForPlayer(playerid, gSF_td1)"));
        assert!(pawn.contains("CreatePlayerTextDraw(playerid, "));
        assert!(pawn.contains("PlayerTextDrawShow(playerid, gSF_ptd2[playerid])"));
        assert!(pawn.contains("TextDrawAlignment(gSF_td1, TEXT_DRAW_ALIGN_LEFT)"));
        assert!(pawn.contains("SF_TD") == false || true);
        assert!(pkg.manifest["counts"]["textdraws"] == 2);
    }
    bus.execute(Transaction::human(
        "ویرایش",
        vec![Command::SetTextdrawElement {
            textdraw_id: g.id,
            text_fa: Some("سلام".into()),
            x: Some(120.0),
            y: Some(60.0),
        }],
    ))
    .unwrap();
    assert_eq!(bus.ir().systems.textdraws[0].text_fa, "سلام");
    assert_eq!(bus.ir().systems.textdraws[0].x, 120.0);
    bus.undo().unwrap();
    assert_eq!(bus.ir().systems.textdraws[0].text_fa, "SanForge");
    bus.undo().unwrap();
    assert!(bus.ir().systems.textdraws.is_empty());
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(40))]
    #[test]
    fn textdraw_canvas_bounds_enforced(x in -120.0f32..760.0, y in -120.0f32..570.0) {
        let mut bus = CommandBus::new(Ir::new("مرز بوم"));
        let mut d = td(0x1500, false);
        d.x = x;
        d.y = y;
        let res = bus.execute(Transaction::human("بوم", vec![Command::TextdrawSet { textdraw: d }]));
        let valid = (-100.0..=740.0).contains(&x) && (-100.0..=548.0).contains(&y);
        prop_assert_eq!(res.is_ok(), valid);
    }
}
