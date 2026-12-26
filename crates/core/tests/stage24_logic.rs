//! Stage 24–25: Persian sentence builder and block view round-trip over one
//! logic IR. Sentence <-> LogicRule <-> Blocks stay semantically identical.

use proptest::prelude::*;
use sanforge_core::logic::{blocks_to_rule, parse_sentence, render_sentence, rule_to_blocks};
use sanforge_core::systems::*;
use uuid::Uuid;

fn rule(id: Uuid) -> LogicRule {
    LogicRule {
        id,
        name_fa: "قانون".into(),
        trigger: RuleTrigger::OnPlayerSpawn,
        conditions: vec![RuleCondition::Always],
        actions: vec![],
        enabled: true,
    }
}

#[test]
fn sentence_roundtrip_all_supported_actions() {
    let dialog = Uuid::from_u128(0x2401);
    let item = Uuid::from_u128(0x2402);
    let rules = vec![
        LogicRule {
            actions: vec![RuleAction::GiveMoney { amount: 250 }],
            ..rule(Uuid::from_u128(1))
        },
        LogicRule {
            trigger: RuleTrigger::OnCommand {
                command: "job".into(),
            },
            conditions: vec![RuleCondition::MoneyAtLeast { amount: 1000 }],
            actions: vec![
                RuleAction::SendMessage {
                    text_fa: "شیفت شروع شد".into(),
                },
                RuleAction::OpenDialog { dialog_id: dialog },
            ],
            ..rule(Uuid::from_u128(2))
        },
        LogicRule {
            trigger: RuleTrigger::OnTimer { interval_s: 60 },
            conditions: vec![RuleCondition::MoneyLessThan { amount: 50 }],
            actions: vec![RuleAction::GiveItem {
                item_id: item,
                count: 3,
            }],
            ..rule(Uuid::from_u128(3))
        },
        LogicRule {
            trigger: RuleTrigger::OnEnterVehicle,
            conditions: vec![RuleCondition::Always],
            actions: vec![
                RuleAction::SetWanted { stars: 3 },
                RuleAction::SetWeather { weather: 16 },
                RuleAction::SetTime {
                    hour: 21,
                    minute: 30,
                },
                RuleAction::SetHealth { health: 75.0 },
            ],
            ..rule(Uuid::from_u128(4))
        },
    ];
    for r in &rules {
        let sentence = render_sentence(r);
        let parsed = parse_sentence(&sentence, r.id, &r.name_fa, r.enabled).expect(&sentence);
        assert_eq!(parsed.id, r.id);
        assert_eq!(parsed.trigger, r.trigger, "sentence={sentence}");
        assert_eq!(parsed.conditions, r.conditions, "sentence={sentence}");
        assert_eq!(parsed.actions.len(), r.actions.len(), "sentence={sentence}");
        for (a, b) in parsed.actions.iter().zip(r.actions.iter()) {
            match (a, b) {
                (RuleAction::SetHealth { health: h1 }, RuleAction::SetHealth { health: h2 }) => {
                    assert!((h1 - h2).abs() < 0.01);
                }
                _ => assert_eq!(a, b, "sentence={sentence}"),
            }
        }
        let blocks = rule_to_blocks(r);
        let back = blocks_to_rule(&blocks, r).expect("blocks convert back");
        assert_eq!(back.trigger, r.trigger);
        assert_eq!(back.conditions, r.conditions);
        assert_eq!(back.actions.len(), r.actions.len());
    }
}

#[test]
fn sentence_and_blocks_share_single_ir_rule() {
    let id = Uuid::from_u128(0x2499);
    let original = LogicRule {
        id,
        name_fa: "خوش‌آمد".into(),
        trigger: RuleTrigger::OnPlayerSpawn,
        conditions: vec![RuleCondition::Always],
        actions: vec![RuleAction::SendMessage {
            text_fa: "خوش اومدی".into(),
        }],
        enabled: true,
    };
    let sentence = render_sentence(&original);
    assert!(sentence.contains("وقتی بازیکن اسپاون شد"));
    let from_sentence = parse_sentence(&sentence, id, &original.name_fa, true).unwrap();
    let from_blocks = blocks_to_rule(&rule_to_blocks(&from_sentence), &from_sentence).unwrap();
    assert_eq!(render_sentence(&from_blocks), sentence);
}

#[test]
fn parse_errors_are_persian_and_do_not_panic() {
    assert!(parse_sentence("جملهٔ نامفهوم", Uuid::nil(), "x", true).is_err());
    assert!(parse_sentence(
        "وقتی بازیکن اسپاون شد؛ شرط‌ها: شرط عجیب؛ عمل‌ها: x",
        Uuid::nil(),
        "x",
        true
    )
    .is_err());
    let bad_blocks = vec![LogicBlock {
        id: "bogus".into(),
        kind: "x".into(),
        label_fa: "x".into(),
        children: vec![],
    }];
    assert!(blocks_to_rule(&bad_blocks, &rule(Uuid::nil())).is_err());
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(40))]
    #[test]
    fn sentence_roundtrip_property(
        amount in -1000i64..5000,
        cmd in "[a-z]{1,8}",
        stars in 1u8..7,
        msg in "[آ-یa-zA-Z0-9 ]{1,20}",
    ) {
        let r = LogicRule {
            id: Uuid::from_u128(0x2400),
            name_fa: "قانون".into(),
            trigger: RuleTrigger::OnCommand { command: cmd },
            conditions: vec![RuleCondition::MoneyAtLeast { amount }],
            actions: vec![
                RuleAction::GiveMoney { amount },
                RuleAction::SendMessage { text_fa: msg },
                RuleAction::SetWanted { stars },
            ],
            enabled: true,
        };
        let s = render_sentence(&r);
        let p = parse_sentence(&s, r.id, &r.name_fa, r.enabled).map_err(TestCaseError::fail)?;
        prop_assert_eq!(p.trigger, r.trigger);
        prop_assert_eq!(p.conditions, r.conditions);
        prop_assert_eq!(p.actions, r.actions);
    }
}
