//! Stage 37: validation depth and fix-it actions. Fix-it helpers generate
//! ordinary commands applied through the Command Bus (undoable), never direct
//! IR writes.

use crate::command::Command;
use crate::ir::{Ir, Issue, Node, Vec3};
use crate::systems::*;
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

fn det_id(prefix: u128, key: &str) -> Uuid {
    let mut h: u128 = prefix;
    for b in key.bytes() {
        h = h.wrapping_mul(131).wrapping_add(b as u128);
    }
    Uuid::from_u128(h.max(1))
}

/// Returns typed commands that fix a known issue, or None if no safe automatic
/// fix exists. The caller applies them atomically on the Command Bus.
pub fn fix_commands(ir: &Ir, issue: &Issue) -> Option<Vec<Command>> {
    match issue.code.as_str() {
        "empty_name" => issue.node.map(|id| {
            vec![Command::RenameNode {
                id,
                name: "آیتم بی‌نام".into(),
            }]
        }),
        "coord_not_finite" | "coord_out_of_world" | "coord_invalid" => issue.node.map(|id| {
            let z = ir.get(id).map(|n| n.node.position().z).unwrap_or(10.0);
            let safe_z = if z.is_finite() { z } else { 10.0 };
            vec![Command::MoveNode {
                id,
                pos: Vec3::new(0.0, 0.0, safe_z),
            }]
        }),
        "rot_not_finite" | "rot_invalid" => issue.node.map(|id| {
            vec![Command::RotateNode {
                id,
                rot: Vec3::new(0.0, 0.0, 0.0),
            }]
        }),
        "job_no_work_point" => ir
            .systems
            .jobs
            .iter()
            .find(|j| j.work_points.is_empty())
            .map(|job| {
                let mut fixed = job.clone();
                fixed.work_points.push(WorkPoint {
                    label_fa: format!("نقطهٔ کار {}", fixed.name_fa),
                    pos: Vec3::new(1500.0, -1700.0, 15.0),
                    radius: 4.0,
                    vehicle_model: None,
                });
                vec![Command::JobSet { job: fixed }]
            }),
        "job_paycheck_negative" | "job_paycheck_zero" => {
            let mut target = None;
            for job in &ir.systems.jobs {
                for (idx, rank) in job.ranks.iter().enumerate() {
                    if rank.paycheck <= 0 {
                        target = Some((job.id, idx as u8));
                        break;
                    }
                }
                if target.is_some() {
                    break;
                }
            }
            target.map(|(job_id, rank_index)| {
                vec![Command::SetPaycheck {
                    job_id,
                    rank_index,
                    paycheck: 500,
                }]
            })
        }
        "shop_no_stock" => ir
            .systems
            .shops
            .iter()
            .find(|s| s.stock.is_empty())
            .map(|shop| {
                let mut fixed = shop.clone();
                fixed.stock.push(ShopStock {
                    item_id: None,
                    name_fa: "کالای نمونه".into(),
                    price: 25,
                    stock: 10,
                    restock_amount: 5,
                });
                vec![Command::ShopSet { shop: fixed }]
            }),
        "business_price_negative" => ir
            .systems
            .businesses
            .iter()
            .find(|b| b.price < 0 || b.income_per_hour < 0)
            .map(|b| {
                let mut fixed = b.clone();
                fixed.price = fixed.price.max(0);
                fixed.income_per_hour = fixed.income_per_hour.max(0);
                vec![Command::BusinessSet { business: fixed }]
            }),
        "house_price_negative" => ir
            .systems
            .houses
            .iter()
            .find(|h| h.price < 0 || h.rent < 0)
            .map(|h| {
                let mut fixed = h.clone();
                fixed.price = fixed.price.max(0);
                fixed.rent = fixed.rent.max(0);
                vec![Command::HouseSet { house: fixed }]
            }),
        "item_weight_invalid" | "item_stack_zero" => ir
            .systems
            .items
            .iter()
            .find(|i| i.weight <= 0.0 || i.max_stack == 0)
            .map(|item| {
                let mut fixed = item.clone();
                if fixed.weight <= 0.0 {
                    fixed.weight = 1.0;
                }
                if fixed.max_stack == 0 {
                    fixed.max_stack = 1;
                }
                vec![Command::ItemSet { item: fixed }]
            }),
        "mission_steps_empty" => ir
            .systems
            .missions
            .iter()
            .find(|m| m.steps.is_empty())
            .map(|m| {
                let mut fixed = m.clone();
                fixed.steps.push(MissionStep {
                    id: det_id(0x3700, &m.name_fa),
                    title_fa: "مرحلهٔ اول".into(),
                    kind: MissionStepKind::GoTo {
                        pos: Vec3::new(1500.0, -1700.0, 15.0),
                        radius: 4.0,
                    },
                    timer_s: Some(180),
                    reward_money: 100,
                    reward_item: None,
                });
                vec![Command::MissionSet { mission: fixed }]
            }),
        "layer_stream_distance" | "layer_stream_rate" => ir
            .systems
            .layers
            .iter()
            .find(|l| l.stream_distance <= 0.0 || l.stream_rate == 0)
            .map(|layer| {
                let mut fixed = layer.clone();
                if fixed.stream_distance <= 0.0 {
                    fixed.stream_distance = 250.0;
                }
                if fixed.stream_rate == 0 {
                    fixed.stream_rate = 1000;
                }
                vec![Command::LayerSet { layer: fixed }]
            }),
        "faction_turf_missing" => {
            let mut changed = false;
            let mut cmds = Vec::new();
            for f in &ir.systems.factions {
                let mut fixed = f.clone();
                fixed.turfs.retain(|t| ir.nodes.contains_key(t));
                if fixed.turfs.len() != f.turfs.len() {
                    changed = true;
                    cmds.push(Command::FactionSet { faction: fixed });
                }
            }
            if changed {
                Some(cmds)
            } else {
                None
            }
        }
        "dialog_too_long" => ir
            .systems
            .dialogs
            .iter()
            .find(|d| dialog_chars(d) > crate::ir::MAX_DIALOG_CHARS)
            .map(|d| {
                let mut fixed = d.clone();
                let budget =
                    crate::ir::MAX_DIALOG_CHARS.saturating_sub(fixed.title_fa.chars().count() + 16);
                fixed.body_fa = fixed.body_fa.chars().take(budget).collect();
                fixed.items.clear();
                vec![Command::DialogSet { dialog: fixed }]
            }),
        "layer_in_use" => issue
            .node
            .map(|id| vec![Command::SetLayer { id, layer: None }]),
        "password_too_short" => {
            let mut a = ir.systems.accounts.clone();
            a.password_min_len = 8;
            Some(vec![Command::SetAccounts { accounts: a }])
        }
        _ => None,
    }
}

/// Computes an atomic set of commands that fixes every auto-fixable issue.
/// Because the Command Bus only commits a valid IR, fix-it actions must be
/// applied together; the probe IR is mutated locally only to compute commands.
pub fn fix_all_commands(ir: &Ir) -> Vec<Command> {
    let mut probe = ir.clone();
    let mut commands = Vec::new();
    for _ in 0..64 {
        let issues = probe.validate();
        if issues.is_empty() {
            break;
        }
        let mut progress = false;
        for issue in &issues {
            let Some(cmds) = fix_commands(&probe, issue) else {
                continue;
            };
            for cmd in cmds {
                if cmd.apply(&mut probe).is_ok() {
                    commands.push(cmd);
                    progress = true;
                }
            }
        }
        if !progress {
            break;
        }
    }
    commands
}

pub fn fixable_codes() -> &'static [&'static str] {
    &[
        "empty_name",
        "coord_not_finite",
        "coord_out_of_world",
        "coord_invalid",
        "rot_not_finite",
        "rot_invalid",
        "job_no_work_point",
        "job_paycheck_negative",
        "job_paycheck_zero",
        "shop_no_stock",
        "business_price_negative",
        "house_price_negative",
        "item_weight_invalid",
        "item_stack_zero",
        "mission_steps_empty",
        "layer_stream_distance",
        "layer_stream_rate",
        "faction_turf_missing",
        "dialog_too_long",
        "layer_in_use",
        "password_too_short",
    ]
}

/// Summary for the issue center UI: grouped counts by category.
pub fn issue_summary(ir: &Ir) -> serde_json::Value {
    let mut issues = ir.validate();
    issues.extend(crate::balance::balance_warnings(ir));
    issues.sort_by(|a, b| a.code.cmp(&b.code).then(a.node.cmp(&b.node)));
    issues.dedup_by(|a, b| a.code == b.code && a.node == b.node);
    let count = |pred: fn(&str) -> bool| issues.iter().filter(|i| pred(&i.code)).count();
    serde_json::json!({
        "total": issues.len(),
        "errors": issues.iter().filter(|i| !is_warning_code(&i.code)).count(),
        "warnings": issues.iter().filter(|i| is_warning_code(&i.code)).count(),
        "by_area": {
            "scene": count(|c| c.starts_with("coord") || c.starts_with("rot") || c.contains("model") || c.starts_with("zone") || c.starts_with("interior") || c.starts_with("layer") || c.starts_with("pickup") || c.starts_with("checkpoint") || c.starts_with("text_label") || c.starts_with("map_icon")),
            "systems": count(|c| c.starts_with("job") || c.starts_with("faction") || c.starts_with("mission") || c.starts_with("police") || c.starts_with("shop") || c.starts_with("business") || c.starts_with("house") || c.starts_with("item") || c.starts_with("inventory") || c.starts_with("event") || c.starts_with("rule") || c.starts_with("race") || c.starts_with("ambience") || c.starts_with("weather") || c.starts_with("audio") || c.starts_with("prefab") || c.starts_with("extension") || c.starts_with("fragment")),
            "ui": count(|c| c.starts_with("dialog") || c.starts_with("textdraw") || c.starts_with("menu") || c.starts_with("ui_")),
            "economy": count(|c| c.starts_with("price") || c.starts_with("tax") || c.starts_with("inflation") || c.starts_with("paycheck") || c.starts_with("economy") || c.starts_with("shop_price") || c.starts_with("balance")),
            "database": count(|c| c.starts_with("sql") || c.starts_with("account") || c.starts_with("character") || c.starts_with("password")),
        },
        "fixable": issues.iter().filter(|i| fix_commands(ir, i).is_some()).count(),
        "issues": issues,
        "fixable_codes": fixable_codes(),
    })
}

fn is_warning_code(code: &str) -> bool {
    code.contains("spacing") || code == "fragment_symbol_conflict" || code.starts_with("balance_")
}

pub fn now_ts() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub fn count_nodes_of(ir: &Ir, pred: fn(&Node) -> bool) -> usize {
    ir.nodes.values().filter(|n| pred(&n.node)).count()
}
