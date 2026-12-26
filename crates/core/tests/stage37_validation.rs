//! Stage 37: validation depth, Persian issues, fix-it actions, soundness.

use proptest::prelude::*;
use sanforge_core::systems::*;
use sanforge_core::validation::{fix_commands, issue_summary};
use sanforge_core::{Command, CommandBus, Ir, IrNode, Node, Transaction, Vec3};

fn ir_with_broken_accounts() -> Ir {
    let mut ir = Ir::new("خراب");
    ir.systems.accounts.enabled = true;
    ir.systems.accounts.password_min_len = 2;
    let id = uuid::Uuid::from_u128(1);
    ir.nodes.insert(
        id,
        IrNode {
            id,
            name: " ".into(),
            layer: None,
            node: Node::Object {
                model: 1225,
                pos: Vec3::new(5000.0, 0.0, 0.0),
                rot: Vec3::new(0.0, 0.0, 0.0),
            },
        },
    );
    ir
}

#[test]
fn issue_summary_and_fix_it_actions_restore_validity() {
    let mut bus = CommandBus::new(ir_with_broken_accounts());
    let issues = bus.ir().validate();
    assert!(!issues.is_empty());
    assert!(issues.iter().all(|i| !i.message_fa.trim().is_empty()));
    let summary = issue_summary(bus.ir());
    assert!(summary["total"].as_u64().unwrap() >= 3);
    assert!(summary["fixable"].as_u64().unwrap() >= 1);
    // Fix-it actions apply atomically through the Command Bus (undoable).
    let cmds = sanforge_core::validation::fix_all_commands(bus.ir());
    assert!(!cmds.is_empty());
    bus.execute(Transaction::human("اصلاح همه", cmds)).unwrap();
    let remaining = bus.ir().validate();
    assert!(remaining.is_empty(), "remaining issues: {remaining:?}");
    // Undo can never restore an invalid project state: the bus keeps the IR
    // valid and rejects the reverse transaction atomically.
    assert!(bus.undo().is_err());
    assert!(bus.ir().validate().is_empty());
}

#[test]
fn known_bad_codes_have_persian_fix_actions() {
    type Case = (Box<dyn Fn(&mut Ir)>, &'static str);
    let cases: Vec<Case> = vec![
        (
            Box::new(|ir| {
                ir.systems.accounts.enabled = true;
                ir.systems.accounts.password_min_len = 2;
            }),
            "password_too_short",
        ),
        (
            Box::new(|ir| {
                ir.systems.jobs.push(Job {
                    id: uuid::Uuid::from_u128(10),
                    name_fa: "شغل".into(),
                    work_points: vec![],
                    ..Job::default()
                });
            }),
            "job_no_work_point",
        ),
        (
            Box::new(|ir| {
                ir.systems.shops.push(Shop {
                    id: uuid::Uuid::from_u128(11),
                    name_fa: "فروشگاه".into(),
                    stock: vec![],
                    ..Shop::default()
                });
            }),
            "shop_no_stock",
        ),
        (
            Box::new(|ir| {
                ir.systems.missions.push(Mission {
                    id: uuid::Uuid::from_u128(12),
                    name_fa: "مأموریت".into(),
                    steps: vec![],
                    ..Mission::default()
                });
            }),
            "mission_steps_empty",
        ),
    ];
    for (mutate, code) in cases {
        let mut ir = Ir::new("تست");
        mutate(&mut ir);
        let issues = ir.validate();
        let issue = issues
            .iter()
            .find(|i| i.code == code)
            .unwrap_or_else(|| panic!("missing {code}: {issues:?}"));
        assert!(fix_commands(&ir, issue).is_some(), "no fix for {code}");
        let mut bus = CommandBus::new(ir);
        let cmds = sanforge_core::validation::fix_all_commands(bus.ir());
        assert!(!cmds.is_empty());
        bus.execute(Transaction::human("اصلاح", cmds)).unwrap();
        let after = bus.ir().validate();
        assert!(
            after.is_empty(),
            "{code} still present after fix: {after:?}"
        );
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(50))]
    #[test]
    fn random_mutations_produce_persian_issue_messages(x in -5000.0f32..5000.0, radius in -10.0f32..10.0) {
        let mut bus = CommandBus::new(Ir::new("تصادفی"));
        let id = uuid::Uuid::from_u128(77);
        let _ = bus.execute(Transaction::human("اسپاون", vec![Command::PlaceSpawn {
            id, name: "تست".into(), skin: 0, pos: Vec3::new(x, 0.0, 10.0), rot: 0.0,
        }]));
        let _ = bus.execute(Transaction::human("چک", vec![Command::CreateNode {
            entry: IrNode {
                id: uuid::Uuid::from_u128(78), name: "چک".into(), layer: None,
                node: Node::Checkpoint { pos: Vec3::new(0.0, 0.0, 10.0), radius },
            },
        }]));
        for issue in bus.ir().validate() {
            prop_assert!(!issue.message_fa.trim().is_empty());
            let has_fa = issue.message_fa.chars().any(|c| (0x0600..=0x06FF).contains(&(c as u32)));
            prop_assert!(has_fa);
        }
        // Invalid checkpoint radius is always rejected by validation/commands.
        if !(0.5..=500.0).contains(&radius) {
            prop_assert!(!bus.ir().nodes.contains_key(&uuid::Uuid::from_u128(78)));
        }
    }
}
