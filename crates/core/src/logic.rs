//! Stage 24–25: Persian sentence builder and block view over the single logic
//! IR (`Systems.rules`). Both views are pure projections: editing either
//! produces the same `LogicRule`, and the Command Bus stays the only mutation
//! path.

use crate::systems::*;
use uuid::Uuid;

fn trigger_fa(t: &RuleTrigger) -> String {
    match t {
        RuleTrigger::OnPlayerSpawn => "وقتی بازیکن اسپاون شد".into(),
        RuleTrigger::OnEnterVehicle => "وقتی بازیکن سوار ماشین شد".into(),
        RuleTrigger::OnCommand { command } => format!("وقتی بازیکن دستور /{command} را زد"),
        RuleTrigger::OnTimer { interval_s } => format!("هر {interval_s} ثانیه"),
        RuleTrigger::OnPickup { pickup_id } => format!("وقتی بازیکن پیکاپ {pickup_id} را برداشت"),
    }
}

fn cond_fa(c: &RuleCondition) -> String {
    match c {
        RuleCondition::Always => "همیشه".into(),
        RuleCondition::MoneyAtLeast { amount } => format!("پول بازیکن حداقل {amount} باشه"),
        RuleCondition::MoneyLessThan { amount } => format!("پول بازیکن کمتر از {amount} باشه"),
        RuleCondition::FactionIs { faction_id } => format!("بازیکن عضو دستهٔ {faction_id} باشه"),
        RuleCondition::JobIs { job_id } => format!("بازیکن شاغل در {job_id} باشه"),
    }
}

fn action_fa(a: &RuleAction) -> String {
    match a {
        RuleAction::GiveMoney { amount } => format!("{amount} پول بده"),
        RuleAction::TakeMoney { amount } => format!("{amount} پول کم کن"),
        RuleAction::SendMessage { text_fa } => format!("پیام «{text_fa}» بفرست"),
        RuleAction::SetHealth { health } => format!("جان بازیکن را {:.1} کن", health),
        RuleAction::GiveItem { item_id, count } => format!("{count} عدد از آیتم {item_id} بده"),
        RuleAction::Teleport { pos, interior } => format!(
            "بازیکن را به ({:.2}, {:.2}, {:.2}) با اینتریور {} ببر",
            pos.x, pos.y, pos.z, interior
        ),
        RuleAction::SetWanted { stars } => format!("{stars} ستارهٔ تعقیب بده"),
        RuleAction::OpenDialog { dialog_id } => format!("دیالوگ {dialog_id} را باز کن"),
        RuleAction::ShowTextdraw { textdraw_id } => {
            format!("تکست‌دراو {textdraw_id} را نشان بده")
        }
        RuleAction::SetWeather { weather } => format!("آب‌وهوا را {weather} کن"),
        RuleAction::SetTime { hour, minute } => format!("ساعت را {hour}:{minute} کن"),
        RuleAction::StartMission { mission_id } => format!("مأموریت {mission_id} را شروع کن"),
    }
}

/// Renders a rule as one human Persian sentence.
pub fn render_sentence(rule: &LogicRule) -> String {
    let conds = if rule.conditions.is_empty() {
        "همیشه".to_string()
    } else {
        rule.conditions
            .iter()
            .map(cond_fa)
            .collect::<Vec<_>>()
            .join(" | ")
    };
    let actions = rule
        .actions
        .iter()
        .map(action_fa)
        .collect::<Vec<_>>()
        .join(" | ");
    format!(
        "{}؛ شرط‌ها: {}؛ عمل‌ها: {}",
        trigger_fa(&rule.trigger),
        conds,
        actions
    )
}

fn parse_uuid(s: &str) -> Result<Uuid, String> {
    Uuid::parse_str(s.trim()).map_err(|_| format!("شناسهٔ نامعتبر: {s}"))
}

fn parse_f32(s: &str) -> Result<f32, String> {
    s.trim()
        .parse::<f32>()
        .map_err(|_| format!("عدد نامعتبر: {s}"))
}

fn parse_trigger(s: &str) -> Result<RuleTrigger, String> {
    let s = s.trim();
    if s == "وقتی بازیکن اسپاون شد" {
        return Ok(RuleTrigger::OnPlayerSpawn);
    }
    if s == "وقتی بازیکن سوار ماشین شد" {
        return Ok(RuleTrigger::OnEnterVehicle);
    }
    if let Some(rest) = s.strip_prefix("وقتی بازیکن دستور /") {
        if let Some(cmd) = rest.strip_suffix(" را زد") {
            return Ok(RuleTrigger::OnCommand {
                command: cmd.trim().to_string(),
            });
        }
    }
    if let Some(rest) = s.strip_prefix("هر ") {
        if let Some(val) = rest.strip_suffix(" ثانیه") {
            return Ok(RuleTrigger::OnTimer {
                interval_s: val.trim().parse().map_err(|_| "فاصلهٔ تایمر نامعتبر")?,
            });
        }
    }
    if let Some(rest) = s.strip_prefix("وقتی بازیکن پیکاپ ") {
        if let Some(id) = rest.strip_suffix(" را برداشت") {
            return Ok(RuleTrigger::OnPickup {
                pickup_id: parse_uuid(id)?,
            });
        }
    }
    Err(format!("جملهٔ شروع شناخته نشد: {s}"))
}

fn parse_cond(s: &str) -> Result<RuleCondition, String> {
    let s = s.trim();
    if s == "همیشه" {
        return Ok(RuleCondition::Always);
    }
    if let Some(rest) = s.strip_prefix("پول بازیکن حداقل ") {
        if let Some(v) = rest.strip_suffix(" باشه") {
            return Ok(RuleCondition::MoneyAtLeast {
                amount: v.trim().parse().map_err(|_| "مبلغ نامعتبر")?,
            });
        }
    }
    if let Some(rest) = s.strip_prefix("پول بازیکن کمتر از ") {
        if let Some(v) = rest.strip_suffix(" باشه") {
            return Ok(RuleCondition::MoneyLessThan {
                amount: v.trim().parse().map_err(|_| "مبلغ نامعتبر")?,
            });
        }
    }
    if let Some(rest) = s.strip_prefix("بازیکن عضو دستهٔ ") {
        if let Some(v) = rest.strip_suffix(" باشه") {
            return Ok(RuleCondition::FactionIs {
                faction_id: parse_uuid(v)?,
            });
        }
    }
    if let Some(rest) = s.strip_prefix("بازیکن شاغل در ") {
        if let Some(v) = rest.strip_suffix(" باشه") {
            return Ok(RuleCondition::JobIs {
                job_id: parse_uuid(v)?,
            });
        }
    }
    Err(format!("شرط شناخته نشد: {s}"))
}

fn parse_action(s: &str) -> Result<RuleAction, String> {
    let s = s.trim();
    if let Some(v) = s.strip_suffix(" پول بده") {
        return Ok(RuleAction::GiveMoney {
            amount: v.trim().parse().map_err(|_| "مبلغ نامعتبر")?,
        });
    }
    if let Some(v) = s.strip_suffix(" پول کم کن") {
        return Ok(RuleAction::TakeMoney {
            amount: v.trim().parse().map_err(|_| "مبلغ نامعتبر")?,
        });
    }
    if let Some(rest) = s.strip_prefix("پیام «") {
        if let Some(text) = rest.strip_suffix("» بفرست") {
            return Ok(RuleAction::SendMessage {
                text_fa: text.to_string(),
            });
        }
    }
    if let Some(rest) = s.strip_prefix("جان بازیکن را ") {
        if let Some(v) = rest.strip_suffix(" کن") {
            return Ok(RuleAction::SetHealth {
                health: parse_f32(v)?,
            });
        }
    }
    if let Some(rest) = s.strip_prefix("دیالوگ ") {
        if let Some(v) = rest.strip_suffix(" را باز کن") {
            return Ok(RuleAction::OpenDialog {
                dialog_id: parse_uuid(v)?,
            });
        }
    }
    if let Some(rest) = s.strip_prefix("تکست‌دراو ") {
        if let Some(v) = rest.strip_suffix(" را نشان بده") {
            return Ok(RuleAction::ShowTextdraw {
                textdraw_id: parse_uuid(v)?,
            });
        }
    }
    if let Some(rest) = s.strip_prefix("آب‌وهوا را ") {
        if let Some(v) = rest.strip_suffix(" کن") {
            return Ok(RuleAction::SetWeather {
                weather: v.trim().parse().map_err(|_| "کد آب‌وهوا نامعتبر")?,
            });
        }
    }
    if let Some(rest) = s.strip_prefix("ساعت را ") {
        if let Some(v) = rest.strip_suffix(" کن") {
            let (h, m) = v.split_once(':').ok_or("ساعت نامعتبر")?;
            return Ok(RuleAction::SetTime {
                hour: h.trim().parse().map_err(|_| "ساعت نامعتبر")?,
                minute: m.trim().parse().map_err(|_| "دقیقه نامعتبر")?,
            });
        }
    }
    if let Some(rest) = s.strip_prefix("مأموریت ") {
        if let Some(v) = rest.strip_suffix(" را شروع کن") {
            return Ok(RuleAction::StartMission {
                mission_id: parse_uuid(v)?,
            });
        }
    }
    if let Some(rest) = s.strip_prefix("بازیکن را به (") {
        if let Some((coords, tail)) = rest.split_once(") با اینتریور ") {
            let tail = tail.strip_suffix(" ببر").ok_or("جملهٔ تلپورت نامعتبر")?;
            let parts: Vec<&str> = coords.split(',').collect();
            if parts.len() != 3 {
                return Err("مختصات تلپورت نامعتبر".into());
            }
            return Ok(RuleAction::Teleport {
                pos: crate::ir::Vec3::new(
                    parse_f32(parts[0])?,
                    parse_f32(parts[1])?,
                    parse_f32(parts[2])?,
                ),
                interior: tail.trim().parse().map_err(|_| "اینتریور نامعتبر")?,
            });
        }
    }
    if let Some((count_part, rest)) = s.split_once(" عدد از آیتم ") {
        if let Some((item_part, _)) = rest.split_once(" بده") {
            let count = count_part
                .trim()
                .parse::<u32>()
                .map_err(|_| "تعداد آیتم نامعتبر")?;
            return Ok(RuleAction::GiveItem {
                item_id: parse_uuid(item_part)?,
                count,
            });
        }
    }
    if let Some(v) = s.strip_suffix(" ستارهٔ تعقیب بده") {
        return Ok(RuleAction::SetWanted {
            stars: v.trim().parse().map_err(|_| "ستاره نامعتبر")?,
        });
    }
    Err(format!("عمل شناخته نشد: {s}"))
}

/// Parses the human Persian sentence back into a `LogicRule`.
pub fn parse_sentence(
    sentence: &str,
    id: Uuid,
    name_fa: &str,
    enabled: bool,
) -> Result<LogicRule, String> {
    let parts: Vec<&str> = sentence.split('؛').collect();
    if parts.len() != 3 {
        return Err("جمله باید سه بخش داشته باشه: شروع؛ شرط‌ها؛ عمل‌ها".into());
    }
    let trigger = parse_trigger(parts[0])?;
    let cond_str = parts[1]
        .trim()
        .strip_prefix("شرط‌ها:")
        .or_else(|| parts[1].trim().strip_prefix("شرط‌ها :"))
        .ok_or("بخش شرط‌ها پیدا نشد")?
        .trim();
    let conditions: Vec<RuleCondition> = if cond_str.is_empty() {
        vec![RuleCondition::Always]
    } else {
        cond_str
            .split('|')
            .map(parse_cond)
            .collect::<Result<Vec<_>, _>>()?
    };
    let act_str = parts[2]
        .trim()
        .strip_prefix("عمل‌ها:")
        .or_else(|| parts[2].trim().strip_prefix("عمل‌ها :"))
        .ok_or("بخش عمل‌ها پیدا نشد")?
        .trim();
    let actions: Vec<RuleAction> = if act_str.is_empty() {
        vec![]
    } else {
        act_str
            .split('|')
            .map(parse_action)
            .collect::<Result<Vec<_>, _>>()?
    };
    Ok(LogicRule {
        id,
        name_fa: name_fa.to_string(),
        trigger,
        conditions,
        actions,
        enabled,
    })
}

/// Block view over the same rule IR (stage 25): trigger as root, conditions
/// as guard blocks, actions as statement blocks. Each block id encodes the
/// typed payload so the reverse conversion is lossless.
pub fn rule_to_blocks(rule: &LogicRule) -> Vec<LogicBlock> {
    let mut children = Vec::new();
    for c in &rule.conditions {
        children.push(LogicBlock {
            id: format!("cond:{}", serde_json::to_string(c).unwrap_or_default()),
            kind: "condition".into(),
            label_fa: cond_fa(c),
            children: vec![],
        });
    }
    for a in &rule.actions {
        children.push(LogicBlock {
            id: format!("act:{}", serde_json::to_string(a).unwrap_or_default()),
            kind: "action".into(),
            label_fa: action_fa(a),
            children: vec![],
        });
    }
    vec![LogicBlock {
        id: format!(
            "trigger:{}",
            serde_json::to_string(&rule.trigger).unwrap_or_default()
        ),
        kind: "trigger".into(),
        label_fa: trigger_fa(&rule.trigger),
        children,
    }]
}

/// Rebuilds a rule from the block view (structured block editing path).
pub fn blocks_to_rule(blocks: &[LogicBlock], base: &LogicRule) -> Result<LogicRule, String> {
    let root = blocks.first().ok_or("بلوک شروع خالی است")?;
    let trigger = parse_trigger_debug(&root.id)?;
    let mut conditions = Vec::new();
    let mut actions = Vec::new();
    for child in &root.children {
        if child.id.starts_with("cond:") {
            conditions.push(parse_cond_debug(&child.id)?);
        } else if child.id.starts_with("act:") {
            actions.push(parse_action_debug(&child.id)?);
        }
    }
    if conditions.is_empty() {
        conditions.push(RuleCondition::Always);
    }
    Ok(LogicRule {
        id: base.id,
        name_fa: base.name_fa.clone(),
        trigger,
        conditions,
        actions,
        enabled: base.enabled,
    })
}

fn parse_trigger_debug(id: &str) -> Result<RuleTrigger, String> {
    let raw = id.strip_prefix("trigger:").ok_or("بلوک شروع نامعتبر")?;
    serde_json::from_str::<RuleTrigger>(raw).map_err(|_| "بلوک شروع ناشناخته".into())
}

fn parse_cond_debug(id: &str) -> Result<RuleCondition, String> {
    let raw = id.strip_prefix("cond:").ok_or("بلوک شرط نامعتبر")?;
    serde_json::from_str::<RuleCondition>(raw).map_err(|_| "بلوک شرط ناشناخته".into())
}

fn parse_action_debug(id: &str) -> Result<RuleAction, String> {
    let raw = id.strip_prefix("act:").ok_or("بلوک عمل نامعتبر")?;
    serde_json::from_str::<RuleAction>(raw).map_err(|_| "بلوک عمل ناشناخته".into())
}
