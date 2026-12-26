//! Stage 68: AI multi-step plans, per-transaction diff preview, batch
//! undo/redo of a whole plan, confirmation inside plans and resume-after-stop
//! state. Everything still mutates only through the Command Bus.

use sanforge_core::ai::{
    create_plan, diff_preview, plan_redo, plan_undo, record_plan_tool_result, resolve_proposal,
    submit_transaction, AiSession, ApplyOutcome, PlanStatus, PlanStepStatus, ProposedChange,
};
use sanforge_core::{Command, CommandBus, Ir, Transaction, Vec3};
use serde_json::json;
use uuid::Uuid;

fn obj_tx(id: u128, name: &str) -> Transaction {
    Transaction::ai(
        format!("گذاشتن {name}"),
        vec![Command::PlaceObject {
            id: Uuid::from_u128(id),
            name: name.into(),
            model: 1225,
            pos: Vec3::new(1505.0, -1695.0, 15.0),
            rot: Vec3::new(0.0, 0.0, 0.0),
        }],
    )
}

fn veh_tx(id: u128, name: &str) -> Transaction {
    Transaction::ai(
        format!("گذاشتن {name}"),
        vec![Command::PlaceVehicle {
            id: Uuid::from_u128(id),
            name: name.into(),
            model: 411,
            pos: Vec3::new(1512.0, -1690.0, 15.0),
            rot: Vec3::new(0.0, 0.0, 0.0),
            color1: 3,
            color2: 3,
        }],
    )
}

fn tool_step(status: &str, tx_id: Option<Uuid>, proposal_id: Option<Uuid>) -> serde_json::Value {
    let mut v = json!({ "tool": "command.propose", "status": status });
    if let Some(id) = tx_id {
        v["tx_id"] = json!(id);
    }
    if let Some(id) = proposal_id {
        v["proposal_id"] = json!(id);
    }
    v
}

#[test]
fn stage68_plan_create_validation_and_checklist_states() {
    let mut session = AiSession::default();
    let err = create_plan(&mut session, "", vec![("کار".into(), "".into())]).unwrap_err();
    assert_eq!(err[0].code, "plan_title_empty");
    let err = create_plan(&mut session, "برنامه", vec![]).unwrap_err();
    assert_eq!(err[0].code, "plan_steps_count");
    let err = create_plan(
        &mut session,
        "برنامه",
        (0..13).map(|i| (format!("مرحله {i}"), "".into())).collect(),
    )
    .unwrap_err();
    assert_eq!(err[0].code, "plan_steps_count");
    let err = create_plan(
        &mut session,
        "برنامه",
        vec![("مرحله".into(), "".into()), ("  ".into(), "".into())],
    )
    .unwrap_err();
    assert_eq!(err[0].code, "plan_step_empty");

    let id = create_plan(
        &mut session,
        "ساخت گاراژ",
        vec![
            ("گذاشتن ستون".into(), "command.propose".into()),
            ("گذاشتن ماشین".into(), "command.propose".into()),
        ],
    )
    .unwrap();
    let plan = session.plan.as_ref().unwrap();
    assert_eq!(plan.id, id);
    assert_eq!(plan.title_fa, "ساخت گاراژ");
    assert_eq!(plan.status, PlanStatus::Active);
    assert_eq!(plan.steps[0].status, PlanStepStatus::Active);
    assert_eq!(plan.steps[1].status, PlanStepStatus::Pending);
    assert!(session.audit.iter().any(|a| a.tool == "plan.create"));
}

#[test]
fn stage68_diff_preview_is_real_before_after_and_never_mutates() {
    let mut bus = CommandBus::new(Ir::new("AI"));
    let add = obj_tx(0x6801, "ستون نگهبان");
    let diff = diff_preview(bus.ir(), &add);
    assert!(diff
        .iter()
        .any(|l| l.starts_with('+') && l.contains("ستون نگهبان")));
    assert!(
        bus.ir().nodes.is_empty(),
        "preview must not apply to the real bus"
    );

    let mut throwaway = AiSession::default();
    submit_transaction(&mut throwaway, &mut bus, add, false).unwrap();
    let id = Uuid::from_u128(0x6801);
    let mv = Transaction::ai(
        "جابه‌جایی ستون",
        vec![Command::MoveNode {
            id,
            pos: Vec3::new(1520.0, -1680.0, 18.0),
        }],
    );
    let move_diff = diff_preview(bus.ir(), &mv);
    assert!(move_diff
        .iter()
        .any(|l| l.contains("موقعیت") && l.contains("1505.0") && l.contains("1520.0")));
    assert_eq!(bus.ir().get(id).unwrap().node.position().x, 1505.0);

    let del = Transaction::ai("حذف ستون", vec![Command::RemoveNode { id }]);
    let del_diff = diff_preview(bus.ir(), &del);
    assert!(del_diff
        .iter()
        .any(|l| l.starts_with('−') && l.contains("ستون نگهبان")));
    assert_eq!(bus.ir().nodes.len(), 1);

    let bad = Transaction::ai(
        "آبجکت نامعتبر",
        vec![Command::PlaceObject {
            id: Uuid::from_u128(0x6802),
            name: "بیرون".into(),
            model: 1225,
            pos: Vec3::new(9999.0, 0.0, 0.0),
            rot: Vec3::new(0.0, 0.0, 0.0),
        }],
    );
    let bad_diff = diff_preview(bus.ir(), &bad);
    assert!(bad_diff[0].contains("نامعتبر"));
    assert!(bus.ir().nodes.is_empty() || bus.ir().nodes.len() == 1);
}

#[test]
fn stage68_plan_steps_confirm_delete_and_batch_undo_redo_whole_plan() {
    let mut bus = CommandBus::new(Ir::new("AI"));
    let old_id = Uuid::from_u128(0x6899);
    bus.execute(obj_tx(0x6899, "ستون قدیمی")).unwrap();
    let mut session = AiSession::default();
    create_plan(
        &mut session,
        "ساخت گاراژ",
        vec![
            ("گذاشتن ستون نگهبان".into(), "command.propose".into()),
            ("گذاشتن ماشین ایجنت".into(), "command.propose".into()),
            ("حذف ستون قدیمی".into(), "command.propose".into()),
        ],
    )
    .unwrap();

    // Step 1: additive live apply, diff preview shown on the step.
    let tx1 = obj_tx(0x6801, "ستون نگهبان");
    let diff = diff_preview(bus.ir(), &tx1);
    assert!(diff.iter().any(|l| l.contains("ستون نگهبان")));
    let out = submit_transaction(&mut session, &mut bus, tx1, false).unwrap();
    let ApplyOutcome::Applied { tx_id: tx1_id, .. } = out else {
        panic!("additive step applies live");
    };
    record_plan_tool_result(
        &mut session,
        "command.propose",
        &tool_step("applied", Some(tx1_id), None),
    );
    let plan = session.plan.as_ref().unwrap();
    assert_eq!(plan.steps[0].status, PlanStepStatus::Done);
    assert_eq!(plan.steps[1].status, PlanStepStatus::Active);

    // Step 2: additive vehicle.
    let out =
        submit_transaction(&mut session, &mut bus, veh_tx(0x6802, "ماشین ایجنت"), false).unwrap();
    let ApplyOutcome::Applied { tx_id: tx2_id, .. } = out else {
        panic!("vehicle step applies live");
    };
    record_plan_tool_result(
        &mut session,
        "command.propose",
        &tool_step("applied", Some(tx2_id), None),
    );
    assert_eq!(
        session.plan.as_ref().unwrap().steps[1].status,
        PlanStepStatus::Done
    );
    assert_eq!(
        session.plan.as_ref().unwrap().steps[2].status,
        PlanStepStatus::Active
    );

    // Step 3: delete inside a plan must still stop for confirmation with diff.
    let del = Transaction::ai("حذف ستون قدیمی", vec![Command::RemoveNode { id: old_id }]);
    let del_preview = diff_preview(bus.ir(), &del);
    assert!(del_preview.iter().any(|l| l.starts_with('−')));
    let out = submit_transaction(&mut session, &mut bus, del, false).unwrap();
    let ApplyOutcome::Proposed {
        proposal_id,
        preview_fa,
    } = out
    else {
        panic!("delete inside a plan must require explicit approval");
    };
    assert!(preview_fa.iter().any(|l| l.contains("حذف ستون قدیمی")));
    let stored: &ProposedChange = session
        .proposals
        .iter()
        .find(|p| p.id == proposal_id)
        .unwrap();
    assert!(stored.diff_fa.iter().any(|l| l.starts_with('−')));
    record_plan_tool_result(
        &mut session,
        "command.propose",
        &tool_step("proposed", None, Some(proposal_id)),
    );
    let plan = session.plan.as_ref().unwrap();
    assert_eq!(plan.steps[2].status, PlanStepStatus::WaitingApproval);
    assert_eq!(plan.status, PlanStatus::WaitingApproval);
    assert!(
        bus.ir().get(old_id).is_some(),
        "delete not applied before approval"
    );
    assert_eq!(bus.ir().nodes.len(), 3);

    // Approve the delete -> step done, plan completed, tx recorded in batch.
    let out = resolve_proposal(&mut session, &mut bus, proposal_id, true)
        .unwrap()
        .unwrap();
    let ApplyOutcome::Applied { tx_id: tx3_id, .. } = out else {
        panic!("approved delete applies");
    };
    let plan_id = {
        let plan = session.plan.as_ref().unwrap();
        assert_eq!(plan.steps[2].status, PlanStepStatus::Done);
        assert_eq!(plan.steps[2].tx_ids, vec![tx3_id]);
        assert_eq!(plan.status, PlanStatus::Completed);
        plan.id
    };
    assert!(bus.ir().get(old_id).is_none());
    assert_eq!(bus.ir().nodes.len(), 2);

    // Batch undo of the WHOLE plan restores the exact prior IR (old column back).
    let undone = plan_undo(&mut session, &mut bus, Some(plan_id)).unwrap();
    assert_eq!(undone.len(), 3);
    assert!(bus.ir().get(old_id).is_some());
    assert_eq!(bus.ir().nodes.len(), 1);
    assert!(session.plan.as_ref().unwrap().undone);
    assert!(session.audit.iter().any(|a| a.tool == "plan.undo"));
    let again = plan_undo(&mut session, &mut bus, Some(plan_id)).unwrap_err();
    assert_eq!(again[0].code, "plan_already_undone");

    // Batch redo of the whole plan re-applies all three transactions.
    let redone = plan_redo(&mut session, &mut bus, Some(plan_id)).unwrap();
    assert_eq!(redone.len(), 3);
    assert!(bus.ir().get(old_id).is_none());
    assert_eq!(bus.ir().nodes.len(), 2);
    assert!(!session.plan.as_ref().unwrap().undone);
    assert!(session.audit.iter().any(|a| a.tool == "plan.redo"));

    // Safety: if a non-plan transaction happened after the plan, batch undo
    // refuses untouched instead of silently skipping it.
    let extra = bus.execute(obj_tx(0x6803, "آبجکت بعد از برنامه")).unwrap();
    let err = plan_undo(&mut session, &mut bus, Some(plan_id)).unwrap_err();
    assert_eq!(err[0].code, "batch_not_top");
    assert!(bus.ir().get(extra.affected[0]).is_some());
    assert_eq!(bus.ir().nodes.len(), 3);
    bus.undo().unwrap();
    assert!(plan_undo(&mut session, &mut bus, Some(plan_id)).is_ok());
}

#[test]
fn stage68_rejected_plan_step_is_skipped_and_plan_finishes() {
    let mut bus = CommandBus::new(Ir::new("AI"));
    let old_id = Uuid::from_u128(0x6888);
    bus.execute(obj_tx(0x6888, "قدیمی")).unwrap();
    let mut session = AiSession::default();
    create_plan(
        &mut session,
        "پاکسازی",
        vec![("حذف قدیمی".into(), "command.propose".into())],
    )
    .unwrap();
    let del = Transaction::ai("حذف قدیمی", vec![Command::RemoveNode { id: old_id }]);
    let ApplyOutcome::Proposed { proposal_id, .. } =
        submit_transaction(&mut session, &mut bus, del, false).unwrap()
    else {
        panic!();
    };
    record_plan_tool_result(
        &mut session,
        "command.propose",
        &tool_step("proposed", None, Some(proposal_id)),
    );
    assert_eq!(
        session.plan.as_ref().unwrap().status,
        PlanStatus::WaitingApproval
    );
    assert!(resolve_proposal(&mut session, &mut bus, proposal_id, false)
        .unwrap()
        .is_none());
    let plan_id = {
        let plan = session.plan.as_ref().unwrap();
        assert_eq!(plan.status, PlanStatus::Completed);
        assert_eq!(plan.steps[0].status, PlanStepStatus::Skipped);
        assert!(plan.steps[0].tx_ids.is_empty());
        plan.id
    };
    assert!(
        bus.ir().get(old_id).is_some(),
        "rejected delete keeps the node"
    );
    // Nothing applied -> plan undo reports empty batch, not a silent no-op.
    let err = plan_undo(&mut session, &mut bus, Some(plan_id)).unwrap_err();
    assert_eq!(err[0].code, "batch_empty");
}

#[test]
fn stage68_plan_serde_contract_for_ui_state() {
    let mut session = AiSession::default();
    create_plan(
        &mut session,
        "برنامه",
        vec![("مرحله".into(), "command.propose".into())],
    )
    .unwrap();
    let state = serde_json::to_value(&session).unwrap();
    assert_eq!(state["plan"]["status"], "active");
    assert_eq!(state["plan"]["steps"][0]["status"], "active");
    let back: AiSession = serde_json::from_value(state).unwrap();
    assert_eq!(back.plan.unwrap().steps.len(), 1);
    // resume state is never serialized (kept out of API state).
    assert!(serde_json::to_value(AiSession::default())
        .unwrap()
        .get("resume")
        .is_none());
}
