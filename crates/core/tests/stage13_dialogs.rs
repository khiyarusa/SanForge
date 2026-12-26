//! Stage 13: dialog/menu builder limits, dispatch codegen, undo.

use proptest::prelude::*;
use sanforge_core::codegen::{generate, ExportOptions};
use sanforge_core::systems::{DialogDef, DialogItem, DialogKind, MenuDef};
use sanforge_core::{Command, CommandBus, Ir, IrNode, Node, Target, Transaction, Vec3};
use uuid::Uuid;

fn sample_dialog(kind: DialogKind, items: Vec<DialogItem>, body: &str) -> DialogDef {
    DialogDef {
        id: Uuid::from_u128(0x1300),
        name_fa: "منوی اصلی".into(),
        kind,
        title_fa: "خوش اومدی".into(),
        body_fa: body.into(),
        button_ok_fa: "انتخاب".into(),
        button_cancel_fa: "بستن".into(),
        items,
        enabled: true,
    }
}

#[test]
fn dialog_and_menu_codegen_dispatch() {
    let mut bus = CommandBus::new(Ir::new("دیالوگ"));
    let dialog = sample_dialog(
        DialogKind::List,
        vec![
            DialogItem {
                text_fa: "برو به اسپاون".into(),
                action: "spawn".into(),
            },
            DialogItem {
                text_fa: "راهنما".into(),
                action: "message:راهنما".into(),
            },
        ],
        "",
    );
    let menu = MenuDef {
        id: Uuid::from_u128(0x1301),
        name_fa: "منوی بازیکن".into(),
        title_fa: "منوی بازیکن".into(),
        items: vec!["مشخصات".into(), "کوله".into(), "خروج".into()],
        enabled: true,
    };
    let spawn_id = Uuid::from_u128(0x1302);
    bus.execute(Transaction::human(
        "ساخت دیالوگ",
        vec![
            Command::DialogSet {
                dialog: dialog.clone(),
            },
            Command::MenuSet { menu },
            Command::CreateNode {
                entry: IrNode {
                    id: spawn_id,
                    name: "اسپاون".into(),
                    node: Node::Spawn {
                        skin: 0,
                        pos: Vec3::new(1751.0, -2106.0, 13.5),
                        rot: 180.0,
                    },
                    layer: None,
                },
            },
        ],
    ))
    .unwrap();
    for target in [Target::OpenMp, Target::Classic] {
        let pkg = generate(bus.ir(), &ExportOptions::with_target(target)).unwrap();
        let pawn = pkg.file("gamemodes/sanforge.pwn").unwrap().content.clone();
        assert!(pawn.contains(
            "public OnDialogResponse(playerid, dialogid, response, listitem, inputtext[])"
        ));
        assert!(pawn.contains("ShowPlayerDialog(playerid, 1000, DIALOG_STYLE_LIST"));
        assert!(pawn.contains("case 0: { SpawnPlayer(playerid); return 1; }"));
        assert!(pawn.contains("DIALOG_STYLE_LIST, \"منوی بازیکن\""));
        assert!(pawn.contains("مشخصات"));
        assert!(pkg.manifest["features"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f["id"] == "ui.dialogs"));
    }
    // SetDialogField + undo
    bus.execute(Transaction::human(
        "ویرایش عنوان",
        vec![Command::SetDialogField {
            dialog_id: dialog.id,
            title_fa: Some("عنوان تازه".into()),
            body_fa: None,
        }],
    ))
    .unwrap();
    assert_eq!(bus.ir().systems.dialogs[0].title_fa, "عنوان تازه");
    bus.undo().unwrap();
    assert_eq!(bus.ir().systems.dialogs[0].title_fa, "خوش اومدی");
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(40))]

    #[test]
    fn dialog_length_boundary_is_enforced(
        title in "[a-zA-Z0-9][a-zA-Z0-9 ]{0,39}",
        body_len in 0usize..4400,
        item_count in 0usize..6,
    ) {
        let mut bus = CommandBus::new(Ir::new("مرز دیالوگ"));
        let body: String = "x".repeat(body_len);
        let items: Vec<DialogItem> = (0..item_count)
            .map(|i| DialogItem { text_fa: format!("آیتم {i}"), action: "close".into() })
            .collect();
        let mut dialog = sample_dialog(DialogKind::List, items, &body);
        dialog.title_fa = title;
        let chars = dialog.title_fa.chars().count() + dialog.body_fa.chars().count()
            + dialog.items.iter().map(|i| i.text_fa.chars().count() + 1).sum::<usize>();
        let res = bus.execute(Transaction::human(
            "دیالوگ",
            vec![Command::DialogSet { dialog }],
        ));
        if chars > 4096 {
            prop_assert!(res.is_err(), "over limit must be rejected (chars={chars})");
            prop_assert!(bus.ir().systems.dialogs.is_empty());
        } else {
            prop_assert!(res.is_ok(), "within limit must be accepted (chars={chars})");
            prop_assert_eq!(bus.ir().systems.dialogs.len(), 1);
            bus.undo().unwrap();
            prop_assert!(bus.ir().systems.dialogs.is_empty());
        }
    }
}
