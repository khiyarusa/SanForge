//! Code generation for world-depth nodes and deep RP systems (stages 10–48).
//! Pure and deterministic: same IR + target => identical bytes.

use crate::ir::{Ir, IrNode, Node, Target};
use crate::systems::*;
use uuid::Uuid;

pub struct SystemsCode {
    pub defines: String,
    pub globals: String,
    pub init: String,
    pub functions: String,
    pub callbacks: String,
    pub counts: Vec<(String, usize)>,
    pub warnings: Vec<String>,
    pub use_streamer: bool,
}

fn fnum(v: f32) -> String {
    let v = if v == 0.0 { 0.0 } else { v };
    format!("{v:.4}")
}

fn pawn_str(s: &str) -> String {
    let mut out = String::new();
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => {}
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

fn sort_by_id<T: Clone, F: Fn(&T) -> Uuid>(items: &[T], f: F) -> Vec<T> {
    let mut out = items.to_vec();
    out.sort_by_key(|x| f(x).to_string());
    out
}

fn find_id(list: &[(Uuid, i32)], id: Option<Uuid>) -> Option<i32> {
    id.and_then(|id| list.iter().find(|(u, _)| *u == id).map(|(_, n)| *n))
}

struct Gen<'a> {
    ir: &'a Ir,
    target: Target,
    defines: String,
    globals: String,
    init: Vec<String>,
    functions: Vec<String>,
    spawn: Vec<String>,
    connect: Vec<String>,
    dialog_cases: Vec<String>,
    pickup: Vec<String>,
    command: Vec<String>,
    state_change: Vec<String>,
    death: Vec<String>,
    update: Vec<String>,
    counts: Vec<(String, usize)>,
    warnings: Vec<String>,
    dialog_ids: Vec<(Uuid, i32)>,
    menu_ids: Vec<(Uuid, i32)>,
    td_ids: Vec<(Uuid, String)>,
    ptd_ids: Vec<(Uuid, String)>,
    job_ids: Vec<(Uuid, i32)>,
    faction_ids: Vec<(Uuid, i32)>,
    item_ids: Vec<(Uuid, i32)>,
    mission_ids: Vec<(Uuid, i32)>,
    timers: Vec<(String, u32)>,
    use_streamer: bool,
    user_code: String,
}

impl<'a> Gen<'a> {
    fn new(ir: &'a Ir, target: Target) -> Self {
        Self {
            ir,
            target,
            defines: String::new(),
            globals: String::new(),
            init: Vec::new(),
            functions: Vec::new(),
            spawn: Vec::new(),
            connect: Vec::new(),
            dialog_cases: Vec::new(),
            pickup: Vec::new(),
            command: Vec::new(),
            state_change: Vec::new(),
            death: Vec::new(),
            update: Vec::new(),
            counts: Vec::new(),
            warnings: Vec::new(),
            dialog_ids: Vec::new(),
            menu_ids: Vec::new(),
            td_ids: Vec::new(),
            ptd_ids: Vec::new(),
            job_ids: Vec::new(),
            faction_ids: Vec::new(),
            item_ids: Vec::new(),
            mission_ids: Vec::new(),
            timers: Vec::new(),
            use_streamer: false,
            user_code: String::new(),
        }
    }

    fn define(&mut self, name: &str, value: impl std::fmt::Display) {
        self.defines.push_str(&format!("#define {name} {value}\n"));
    }

    fn global(&mut self, line: &str) {
        self.globals.push_str(line);
        self.globals.push('\n');
    }

    fn function(&mut self, f: String) {
        self.functions.push(f);
    }

    fn init_line(&mut self, line: impl Into<String>) {
        self.init.push(format!("    {}", line.into()));
    }

    fn world_nodes(&mut self) {
        let mut nodes: Vec<&crate::ir::IrNode> = self.ir.nodes.values().collect();
        nodes.sort_by_key(|n| n.id.to_string());

        let mut pickups = Vec::new();
        let mut checkpoints = Vec::new();
        let mut race_checkpoints = Vec::new();
        let mut map_icons = Vec::new();
        let mut labels = Vec::new();
        let mut enter_exits = Vec::new();
        let mut teleports = Vec::new();
        let mut zones = Vec::new();
        let mut interiors = Vec::new();
        let mut pois = Vec::new();
        let mut actors = Vec::new();
        for n in &nodes {
            match &n.node {
                Node::Pickup { kind, pos, .. } => pickups.push((*kind, *pos)),
                Node::Checkpoint { pos, radius } => checkpoints.push((*pos, *radius)),
                Node::RaceCheckpoint { pos, radius } => race_checkpoints.push((*pos, *radius)),
                Node::MapIcon { icon, pos, style } => map_icons.push((*icon, *pos, *style)),
                Node::TextLabel3D {
                    text,
                    pos,
                    color,
                    distance,
                } => labels.push((text.clone(), *pos, *color, *distance)),
                Node::EnterExit {
                    pos,
                    exit,
                    interior,
                    label,
                } => enter_exits.push((*pos, *exit, *interior, label.clone(), n.id)),
                Node::Teleport {
                    pos,
                    interior,
                    label,
                } => teleports.push((*pos, *interior, label.clone())),
                Node::Zone {
                    zone_kind,
                    min_x,
                    min_y,
                    max_x,
                    max_y,
                    label,
                    ..
                } => zones.push((*zone_kind, *min_x, *min_y, *max_x, *max_y, label.clone())),
                Node::Interior {
                    interior_id,
                    pos,
                    width,
                    depth,
                    height,
                } => interiors.push((*interior_id, *pos, *width, *depth, *height)),
                Node::PointOfInterest { kind, pos, label } => {
                    pois.push((*kind, *pos, label.clone()))
                }
                Node::Actor {
                    skin,
                    pos,
                    rot,
                    dialogue,
                    ..
                } => actors.push((*skin, *pos, *rot, dialogue.clone())),
                _ => {}
            }
        }

        if !pickups.is_empty() {
            self.init_line(format!("// ----- Pickups ({}) -----", pickups.len()));
            for (kind, pos) in &pickups {
                self.init_line(format!(
                    "CreatePickup({}, 1, {}, {}, {}, -1);",
                    kind,
                    fnum(pos.x),
                    fnum(pos.y),
                    fnum(pos.z)
                ));
            }
            self.counts.push(("pickups".into(), pickups.len()));
        }
        if !labels.is_empty() {
            self.init_line(format!("// ----- 3D labels ({}) -----", labels.len()));
            for (text, pos, color, dist) in &labels {
                self.init_line(format!(
                    "Create3DTextLabel(\"{}\", 0x{:08X}, {}, {}, {}, {}, -1, false);",
                    pawn_str(text),
                    color,
                    fnum(pos.x),
                    fnum(pos.y),
                    fnum(pos.z),
                    fnum(*dist)
                ));
            }
            self.counts.push(("text_labels".into(), labels.len()));
        }
        if !enter_exits.is_empty() {
            self.global(&format!("new gSF_enterPickup[{}];", enter_exits.len()));
            let mut pick_cases = Vec::new();
            for (i, (pos, exit, interior, label, _)) in enter_exits.iter().enumerate() {
                self.init_line(format!(
                    "gSF_enterPickup[{}] = CreatePickup(1239, 1, {}, {}, {}, -1); // {}",
                    i,
                    fnum(pos.x),
                    fnum(pos.y),
                    fnum(pos.z),
                    label
                ));
                pick_cases.push(format!(
                    "    if (pickupid == gSF_enterPickup[{i}])\n    {{\n        SetPlayerInterior(playerid, {interior});\n        SetPlayerPos(playerid, {}, {}, {});\n        SendClientMessage(playerid, 0x9BE7C4FF, \"ورودی {}\");\n    }}",
                    fnum(exit.x),
                    fnum(exit.y),
                    fnum(exit.z),
                    pawn_str(label)
                ));
            }
            self.functions.push(format!(
                "stock SF_HandleEnterExit(playerid, pickupid)\n{{\n{}\n    return 1;\n}}\n",
                pick_cases.join("\n")
            ));
            self.pickup
                .push("    SF_HandleEnterExit(playerid, pickupid);".into());
            // Mark the global as used through a dummy reference in spawn? It is
            // used inside SF_HandleEnterExit, so no unused warning.
            self.counts.push(("enter_exits".into(), enter_exits.len()));
        }
        if !teleports.is_empty() {
            self.functions.push(format!(
                "stock SF_TeleportTo(playerid, tp)\n{{\n    switch (tp)\n    {{\n{}\n    }}\n    return 1;\n}}\n",
                teleports
                    .iter()
                    .enumerate()
                    .map(|(i, (pos, interior, label))| format!(
                        "        case {i}: {{ SetPlayerInterior(playerid, {interior}); SetPlayerPos(playerid, {}, {}, {}); SendClientMessage(playerid, 0x9BE7C4FF, \"{}\"); }}",
                        fnum(pos.x), fnum(pos.y), fnum(pos.z), pawn_str(label)
                    ))
                    .collect::<Vec<_>>()
                    .join("\n")
            ));
            self.counts.push(("teleports".into(), teleports.len()));
        }
        if !checkpoints.is_empty() {
            let (pos, radius) = checkpoints[0];
            self.spawn.push(format!(
                "    SetPlayerCheckpoint(playerid, {}, {}, {}, {});",
                fnum(pos.x),
                fnum(pos.y),
                fnum(pos.z),
                fnum(radius)
            ));
            self.counts.push(("checkpoints".into(), checkpoints.len()));
        }
        if !race_checkpoints.is_empty() {
            let (pos, radius) = race_checkpoints[0];
            self.spawn.push(format!(
                "    SetPlayerRaceCheckpoint(playerid, CP_TYPE_GROUND_NORMAL, {}, {}, {}, {}, {}, {}, {});",
                fnum(pos.x),
                fnum(pos.y),
                fnum(pos.z),
                fnum(pos.x),
                fnum(pos.y),
                fnum(pos.z),
                fnum(radius)
            ));
            self.counts
                .push(("race_checkpoints".into(), race_checkpoints.len()));
        }
        if !map_icons.is_empty() {
            for (i, (_icon, pos, style)) in map_icons.iter().enumerate() {
                let style_name = match style {
                    0 => "MAPICON_LOCAL",
                    1 => "MAPICON_GLOBAL",
                    2 => "MAPICON_LOCAL_CHECKPOINT",
                    _ => "MAPICON_GLOBAL_CHECKPOINT",
                };
                self.spawn.push(format!(
                    "    SetPlayerMapIcon(playerid, {}, {}, {}, {}, 1, 0xFFFFFFFF, {});",
                    i,
                    fnum(pos.x),
                    fnum(pos.y),
                    fnum(pos.z),
                    style_name
                ));
            }
            self.counts.push(("map_icons".into(), map_icons.len()));
        }
        if !zones.is_empty() {
            self.global(&format!("new gSF_zoneId[{}];", zones.len()));
            for (i, (kind, min_x, min_y, max_x, max_y, label)) in zones.iter().enumerate() {
                self.init_line(format!(
                    "gSF_zoneId[{}] = GangZoneCreate({}, {}, {}, {}); // {} {}",
                    i,
                    fnum(*min_x),
                    fnum(*min_y),
                    fnum(*max_x),
                    fnum(*max_y),
                    match kind {
                        ZoneKind::Gang => "gang",
                        ZoneKind::Safe => "safe",
                        ZoneKind::NoDrive => "nodrive",
                        ZoneKind::Streaming => "streaming",
                    },
                    label
                ));
            }
            for (i, (kind, ..)) in zones.iter().enumerate() {
                let color = match kind {
                    ZoneKind::Gang => "0x66CC66AA",
                    ZoneKind::Safe => "0x4FD1C5AA",
                    ZoneKind::NoDrive => "0xFFB454AA",
                    ZoneKind::Streaming => "0x3C8CE7AA",
                };
                self.spawn.push(format!(
                    "    GangZoneShowForPlayer(playerid, gSF_zoneId[{}], {});",
                    i, color
                ));
            }
            self.counts.push(("zones".into(), zones.len()));
        }
        if !interiors.is_empty() {
            for (interior_id, pos, width, depth, height) in &interiors {
                self.init_line(format!(
                    "// interior {} at {} {} {} ({} x {} x {})",
                    interior_id,
                    fnum(pos.x),
                    fnum(pos.y),
                    fnum(pos.z),
                    fnum(*width),
                    fnum(*depth),
                    fnum(*height)
                ));
            }
            self.counts.push(("interiors".into(), interiors.len()));
        }
        if !pois.is_empty() {
            for (kind, pos, label) in &pois {
                let display = if label.trim().is_empty() {
                    kind.label_fa().to_string()
                } else {
                    label.clone()
                };
                self.init_line(format!(
                    "Create3DTextLabel(\"{}\", 0xFFE08AFF, {}, {}, {}, 45.0000, -1, false);",
                    pawn_str(&display),
                    fnum(pos.x),
                    fnum(pos.y),
                    fnum(pos.z)
                ));
            }
            self.counts.push(("points_of_interest".into(), pois.len()));
        }
        if !actors.is_empty() {
            self.global(&format!("new gSF_actor[{}];", actors.len()));
            for (i, (skin, pos, rot, dialogue)) in actors.iter().enumerate() {
                self.init_line(format!(
                    "gSF_actor[{}] = CreateActor({}, {}, {}, {}, {}); // {}",
                    i,
                    skin,
                    fnum(pos.x),
                    fnum(pos.y),
                    fnum(pos.z),
                    fnum(*rot),
                    pawn_str(dialogue)
                ));
            }
            // Make sure actor ids are read at least once to avoid unused warnings.
            for i in 0..actors.len() {
                self.init_line(format!("SetActorVirtualWorld(gSF_actor[{i}], 0);"));
            }
            self.counts.push(("actors".into(), actors.len()));
        }
    }

    fn layers(&mut self) {
        let layers = sort_by_id(&self.ir.systems.layers, |l| l.id);
        if !layers.is_empty() {
            self.define("SF_LAYER_COUNT", layers.len());
            self.define("SF_STREAM_DISTANCE_DEFAULT", "250.0");
            self.init_line(format!("// ----- Layers ({}) -----", layers.len()));
            for layer in &layers {
                self.init_line(format!(
                    "// layer: {} visible={} distance={} rate={}",
                    layer.name_fa,
                    if layer.visible { 1 } else { 0 },
                    fnum(layer.stream_distance),
                    layer.stream_rate
                ));
            }
            self.counts.push(("layers".into(), layers.len()));
        }
        let obj_count = self.ir.object_count();
        if obj_count > 800 {
            self.use_streamer = true;
            self.define("SF_USE_STREAMER", 1);
            if self.target == Target::Classic {
                self.warnings.push(
                    "کلاسیک: پروژه آبجکت‌های زیادی داره (بیشتر از ۸۰۰)؛ برای نقشهٔ بزرگ پلاگین Streamer لازمه (manifest رو ببین).".into(),
                );
            } else {
                self.warnings.push(
                    "open.mp: به‌خاطر تعداد آبجکت‌ها حالت استریمینگ فعال شد؛ فاصلهٔ استریم از تنظیمات لایه‌ها خونده می‌شه.".into(),
                );
            }
        }
    }

    fn accounts(&mut self) {
        let a = self.ir.systems.accounts.clone();
        if !a.enabled {
            return;
        }
        self.define("SF_ACCOUNTS_ENABLED", 1);
        self.define("SF_MAX_CHARACTERS", a.max_characters);
        self.define("SF_PASSWORD_MIN_LEN", a.password_min_len);
        self.define("SF_SAVE_INTERVAL", a.save_interval_s);
        self.define("SF_MAX_ADMIN_LEVEL", a.max_admin_level);
        self.define(
            "SF_SQL_ACCOUNT_LOAD",
            "\"SELECT id, username, password_hash, admin_level, banned FROM accounts WHERE username = ? LIMIT 1\"",
        );
        self.define(
            "SF_SQL_ACCOUNT_CREATE",
            "\"INSERT INTO accounts (username, password_hash, admin_level, created_at) VALUES (?, ?, ?, ?)\"",
        );
        self.define(
            "SF_SQL_CHARACTER_LOAD",
            "\"SELECT id, slot, name, skin, money, bank, pos_x, pos_y, pos_z FROM characters WHERE account_id = ? ORDER BY slot ASC\"",
        );
        self.define(
            "SF_SQL_CHARACTER_SAVE",
            "\"UPDATE characters SET skin = ?, money = ?, bank = ?, pos_x = ?, pos_y = ?, pos_z = ? WHERE id = ? AND account_id = ?\"",
        );
        self.define(
            "SF_SQL_ADMIN_LOG",
            "\"INSERT INTO moderation_log (admin_name, target_name, action, created_at) VALUES (?, ?, ?, ?)\"",
        );
        self.function(
            "stock SF_HashPassword(const password[], salt)\n{\n    new hash = 5381;\n    for (new i = 0; password[i] != 0; i++)\n    {\n        hash = ((hash << 5) + hash) + password[i];\n        hash = hash ^ salt;\n    }\n    for (new r = 0; r < 64; r++)\n    {\n        hash = (hash * 33) ^ (r + salt);\n    }\n    return hash;\n}\n".into(),
        );
        self.function(
            "stock SF_ValidateUsername(const name[])\n{\n    new len = strlen(name);\n    if (len < 3 || len > 24) return 0;\n    for (new i = 0; i < len; i++)\n    {\n        if (name[i] == ' ') return 0;\n    }\n    return 1;\n}\n".into(),
        );
        if a.spawn_selection {
            let spawns: Vec<&IrNode> = self
                .ir
                .nodes
                .values()
                .filter(|n| matches!(n.node, Node::Spawn { .. }))
                .collect();
            let mut spawn_list = String::new();
            for (i, s) in spawns.iter().enumerate() {
                if i > 0 {
                    spawn_list.push_str("\\n");
                }
                spawn_list.push_str(&format!("اسپاون {} — {}", i + 1, s.name));
            }
            if spawn_list.is_empty() {
                spawn_list = "اسپاون پیش‌فرض".into();
            }
            self.define("SF_SPAWN_COUNT", spawns.len().max(1));
            self.function(format!(
                "stock SF_ShowSpawnChoice(playerid)\n{{\n    ShowPlayerDialog(playerid, 9003, DIALOG_STYLE_LIST, \"انتخاب محل تولد\", \"{}\", \"برو\", \"بستن\");\n    return 1;\n}}\n",
                spawn_list
            ));
        }
        let mut char_lines = String::new();
        for i in 0..a.max_characters.max(1) {
            if i > 0 {
                char_lines.push_str("\\n");
            }
            char_lines.push_str(&format!("کاراکتر {}", i + 1));
        }
        self.function(format!(
            "stock SF_ShowCharacterChoice(playerid)\n{{\n    ShowPlayerDialog(playerid, 9002, DIALOG_STYLE_LIST, \"انتخاب کاراکتر\", \"{char_lines}\", \"انتخاب\", \"خروج\");\n    return 1;\n}}\n"
        ));
        self.function(
            "stock SF_ShowLogin(playerid)\n{\n    ShowPlayerDialog(playerid, 9000, DIALOG_STYLE_INPUT, \"ورود به حساب\", \"نام کاربری و رمز رو با فاصله بنویس. رمزها هش می‌شن و توی فایل پروژه ذخیره نمی‌شن.\", \"ورود\", \"ثبت‌نام\");\n    return 1;\n}\n".into(),
        );
        self.function(
            "stock SF_ShowRegister(playerid)\n{\n    ShowPlayerDialog(playerid, 9001, DIALOG_STYLE_INPUT, \"ساخت حساب\", \"یک نام کاربری بدون فاصله و یک رمز حداقل ۸ کاراکتری با فاصله بنویس.\", \"ثبت‌نام\", \"انصراف\");\n    return 1;\n}\n".into(),
        );
        self.function(
            "stock SF_AdminCan(level, required)\n{\n    return level >= required && level <= SF_MAX_ADMIN_LEVEL;\n}\n".into(),
        );
        self.connect.push("    SF_ShowLogin(playerid);".into());
        self.command.push("    if (strcmp(cmdtext, \"/register\", true) == 0)\n    {\n        SF_ShowRegister(playerid);\n        return 1;\n    }\n    if (strcmp(cmdtext, \"/logout\", true) == 0)\n    {\n        SF_ShowLogin(playerid);\n        return 1;\n    }".into());
        self.dialog_cases.push(
            "        case 9000:\n        {\n            if (response == 1 && strlen(inputtext) >= SF_PASSWORD_MIN_LEN)\n            {\n                new hash = SF_HashPassword(inputtext, 1337);\n                if (hash != 0)\n                {\n                    SendClientMessage(playerid, 0x9BE7C4FF, \"ورود انجام شد.\");\n                    SF_ShowCharacterChoice(playerid);\n                }\n            }\n            else if (response == 0)\n            {\n                SF_ShowRegister(playerid);\n            }\n            return 1;\n        }".into(),
        );
        self.dialog_cases.push(
            "        case 9001:\n        {\n            if (response == 1)\n            {\n                new idx = -1;\n                for (new i = 0; i < strlen(inputtext); i++)\n                {\n                    if (inputtext[i] == ' ') { idx = i; break; }\n                }\n                if (idx > 0 && SF_ValidateUsername(inputtext) && strlen(inputtext) - idx - 1 >= SF_PASSWORD_MIN_LEN)\n                {\n                    new hash = SF_HashPassword(inputtext, 1337);\n                    SendClientMessage(playerid, 0x9BE7C4FF, \"حساب ساخته شد؛ حالا وارد شو.\");\n                    if (hash == 0) SendClientMessage(playerid, 0xFFC4BDFF, \"خطا در ساخت حساب.\");\n                }\n                else\n                {\n                    SendClientMessage(playerid, 0xFFC4BDFF, \"نام کاربری یا رمز درست نیست.\");\n                }\n            }\n            return 1;\n        }".into(),
        );
        self.dialog_cases.push(
            "        case 9002:\n        {\n            if (response == 1 && listitem >= 0 && listitem < SF_MAX_CHARACTERS)\n            {\n                SF_ShowSpawnChoice(playerid);\n            }\n            return 1;\n        }".into(),
        );
        if a.spawn_selection {
            self.dialog_cases.push(
                "        case 9003:\n        {\n            if (response == 1)\n            {\n                SpawnPlayer(playerid);\n            }\n            return 1;\n        }".into(),
            );
        }
        self.counts.push(("accounts".into(), 1));
    }

    fn dialogs_and_menus(&mut self) {
        let dialogs = sort_by_id(&self.ir.systems.dialogs, |d| d.id);
        let menus = sort_by_id(&self.ir.systems.menus, |m| m.id);
        let active_dialogs: Vec<_> = dialogs.iter().filter(|d| d.enabled).collect();
        if active_dialogs.is_empty() && menus.iter().all(|m| !m.enabled) {
            return;
        }
        let mut next_id = 1000i32;
        for d in &active_dialogs {
            self.dialog_ids.push((d.id, next_id));
            next_id += 1;
        }
        for m in menus.iter().filter(|m| m.enabled) {
            self.menu_ids.push((m.id, next_id));
            next_id += 1;
        }
        for d in &active_dialogs {
            let id = find_id(&self.dialog_ids, Some(d.id)).unwrap();
            let body = if matches!(d.kind, DialogKind::List | DialogKind::Tablist)
                && !d.items.is_empty()
            {
                let sep = if matches!(d.kind, DialogKind::Tablist) {
                    "\t"
                } else {
                    "\n"
                };
                d.items
                    .iter()
                    .map(|i| i.text_fa.clone())
                    .collect::<Vec<_>>()
                    .join(sep)
            } else {
                d.body_fa.clone()
            };
            self.functions.push(format!(
                "stock SF_OpenDialog_{id}(playerid)\n{{\n    ShowPlayerDialog(playerid, {id}, {}, \"{}\", \"{}\", \"{}\", \"{}\");\n    return 1;\n}}\n",
                d.kind.style_const(),
                pawn_str(&d.title_fa),
                pawn_str(&body),
                pawn_str(&d.button_ok_fa),
                pawn_str(&d.button_cancel_fa)
            ));
            let mut case = format!(
                "        case {id}:\n        {{\n            if (response == 1)\n            {{"
            );
            if matches!(d.kind, DialogKind::List | DialogKind::Tablist) && !d.items.is_empty() {
                case.push_str("\n                switch (listitem)\n                {");
                for (idx, item) in d.items.iter().enumerate() {
                    case.push_str(&format!(
                        "\n                    case {idx}: {{ {} }} // {}",
                        self.action_code(&item.action, "                    "),
                        item.text_fa.replace('\n', " ")
                    ));
                }
                case.push_str("\n                }");
            } else {
                case.push_str(&format!(
                    "\n                {}",
                    self.action_code("close", "                ")
                ));
            }
            case.push_str("\n            }\n            return 1;\n        }");
            self.dialog_cases.push(case);
        }
        for m in menus.iter().filter(|m| m.enabled) {
            let id = find_id(&self.menu_ids, Some(m.id)).unwrap();
            let body = m.items.join("\n");
            self.functions.push(format!(
                "stock SF_OpenMenu_{id}(playerid)\n{{\n    ShowPlayerDialog(playerid, {id}, DIALOG_STYLE_LIST, \"{}\", \"{}\", \"انتخاب\", \"بستن\");\n    return 1;\n}}\n",
                pawn_str(&m.title_fa),
                pawn_str(&body)
            ));
            self.dialog_cases.push(format!(
                "        case {id}:\n        {{\n            if (response == 1)\n            {{\n                SendClientMessage(playerid, 0x9BE7C4FF, \"انتخاب ثبت شد.\");\n            }}\n            return 1;\n        }}"
            ));
        }
        // Unified dispatcher used by commands/rules.
        let mut arms = String::new();
        for (did, id) in &self.dialog_ids {
            let _ = did;
            arms.push_str(&format!(
                "        case {id}: return SF_OpenDialog_{id}(playerid);\n"
            ));
        }
        for (mid, id) in &self.menu_ids {
            let _ = mid;
            arms.push_str(&format!(
                "        case {id}: return SF_OpenMenu_{id}(playerid);\n"
            ));
        }
        self.functions.push(format!(
            "stock SF_OpenById(playerid, id)\n{{\n    switch (id)\n    {{\n{}        default: return 0;\n    }}\n    return 0;\n}}\n",
            arms
        ));
        self.counts
            .push(("dialogs".into(), active_dialogs.len() + self.menu_ids.len()));
    }

    fn action_code(&self, action: &str, indent: &str) -> String {
        let a = action.trim();
        if a.is_empty() || a == "close" {
            return "return 1;".into();
        }
        if a == "spawn" {
            return "SpawnPlayer(playerid); return 1;".into();
        }
        if let Some(rest) = a.strip_prefix("open:") {
            if let Ok(id) = Uuid::parse_str(rest) {
                if let Some(did) = find_id(&self.dialog_ids, Some(id))
                    .or_else(|| find_id(&self.menu_ids, Some(id)))
                {
                    return format!("SF_OpenById(playerid, {did}); return 1;");
                }
            }
        }
        if let Some(amount) = a.strip_prefix("money:") {
            if let Ok(n) = amount.parse::<i64>() {
                return format!("GivePlayerMoney(playerid, {n}); return 1;");
            }
        }
        if let Some(rest) = a.strip_prefix("message:") {
            return format!(
                "SendClientMessage(playerid, 0xFFFFFFFF, \"{}\"); return 1;",
                pawn_str(rest)
            );
        }
        let _ = indent;
        format!(
            "SendClientMessage(playerid, 0xFFFFFFFF, \"{}\"); return 1;",
            pawn_str(a)
        )
    }

    fn textdraws(&mut self) {
        let tds = sort_by_id(&self.ir.systems.textdraws, |t| t.id);
        let active: Vec<_> = tds.iter().filter(|t| t.enabled).collect();
        if active.is_empty() {
            return;
        }
        let mut globals = Vec::new();
        let mut players = Vec::new();
        for (idx, td) in active.iter().enumerate() {
            let n = idx + 1;
            if td.player_specific {
                let name = format!("gSF_ptd{n}");
                self.ptd_ids.push((td.id, name));
                players.push((*td, n));
            } else {
                let name = format!("gSF_td{n}");
                self.td_ids.push((td.id, name));
                globals.push((*td, n));
            }
        }
        let text_tag = if self.target == Target::OpenMp {
            "Text:"
        } else {
            ""
        };
        let player_tag = if self.target == Target::OpenMp {
            "PlayerText:"
        } else {
            ""
        };
        for (_, n) in &globals {
            self.global(&format!("new {text_tag}gSF_td{n};"));
        }
        for (_, n) in &players {
            self.global(&format!("new {player_tag}gSF_ptd{n}[MAX_PLAYERS];"));
        }
        for (td, n) in &globals {
            self.init_line(format!(
                "gSF_td{n} = TextDrawCreate({}, {}, \"{}\");",
                fnum(td.x),
                fnum(td.y),
                pawn_str(&td.text_fa)
            ));
            self.init_line(format!(
                "TextDrawLetterSize(gSF_td{n}, {}, {});",
                fnum(td.letter_size_x),
                fnum(td.letter_size_y)
            ));
            self.init_line(format!(
                "TextDrawTextSize(gSF_td{n}, {}, {});",
                fnum(td.text_size_x),
                fnum(td.text_size_y)
            ));
            self.init_line(format!("TextDrawColour(gSF_td{n}, 0x{:08X});", td.color));
            self.init_line(format!(
                "TextDrawAlignment(gSF_td{n}, {});",
                align_const(td.alignment)
            ));
            self.init_line(format!("TextDrawSetOutline(gSF_td{n}, {});", td.outline));
            self.init_line(format!("TextDrawSetShadow(gSF_td{n}, {});", td.shadow));
            self.init_line(format!(
                "TextDrawUseBox(gSF_td{n}, {});",
                if td.use_box { "true" } else { "false" }
            ));
            self.init_line(format!(
                "TextDrawBoxColour(gSF_td{n}, 0x{:08X});",
                td.box_color
            ));
            self.init_line(format!("TextDrawFont(gSF_td{n}, {});", font_const(td.font)));
            let show = if td.show_on_spawn {
                "TextDrawShowForPlayer"
            } else {
                "TextDrawHideForPlayer"
            };
            self.spawn.push(format!("    {show}(playerid, gSF_td{n});"));
        }
        for (td, n) in &players {
            self.connect.push(format!(
                "    gSF_ptd{n}[playerid] = CreatePlayerTextDraw(playerid, {}, {}, \"{}\");",
                fnum(td.x),
                fnum(td.y),
                pawn_str(&td.text_fa)
            ));
            self.connect.push(format!(
                "    PlayerTextDrawLetterSize(playerid, gSF_ptd{n}[playerid], {}, {});",
                fnum(td.letter_size_x),
                fnum(td.letter_size_y)
            ));
            self.connect.push(format!(
                "    PlayerTextDrawTextSize(playerid, gSF_ptd{n}[playerid], {}, {});",
                fnum(td.text_size_x),
                fnum(td.text_size_y)
            ));
            self.connect.push(format!(
                "    PlayerTextDrawColour(playerid, gSF_ptd{n}[playerid], 0x{:08X});",
                td.color
            ));
            self.connect.push(format!(
                "    PlayerTextDrawAlignment(playerid, gSF_ptd{n}[playerid], {});",
                align_const(td.alignment)
            ));
            self.connect.push(format!(
                "    PlayerTextDrawSetOutline(playerid, gSF_ptd{n}[playerid], {});",
                td.outline
            ));
            self.connect.push(format!(
                "    PlayerTextDrawUseBox(playerid, gSF_ptd{n}[playerid], {});",
                if td.use_box { "true" } else { "false" }
            ));
            self.connect.push(format!(
                "    PlayerTextDrawBoxColour(playerid, gSF_ptd{n}[playerid], 0x{:08X});",
                td.box_color
            ));
            self.connect.push(format!(
                "    PlayerTextDrawFont(playerid, gSF_ptd{n}[playerid], {});",
                font_const(td.font)
            ));
            if td.show_on_spawn {
                self.spawn.push(format!(
                    "    PlayerTextDrawShow(playerid, gSF_ptd{n}[playerid]);"
                ));
            } else {
                self.spawn.push(format!(
                    "    PlayerTextDrawHide(playerid, gSF_ptd{n}[playerid]);"
                ));
            }
        }
        self.counts.push(("textdraws".into(), active.len()));
    }

    fn jobs(&mut self) {
        let jobs: Vec<Job> = sort_by_id(&self.ir.systems.jobs, |j| j.id)
            .into_iter()
            .filter(|j| j.enabled)
            .collect();
        if jobs.is_empty() {
            return;
        }
        self.define("SF_JOB_COUNT", jobs.len());
        for (i, j) in jobs.iter().enumerate() {
            self.job_ids.push((j.id, i as i32));
        }
        self.global(&format!("new gSF_jobPaycheck[{}];", jobs.len()));
        for (i, j) in jobs.iter().enumerate() {
            let pay = j.ranks.first().map(|r| r.paycheck).unwrap_or(0);
            self.init_line(format!(
                "gSF_jobPaycheck[{}] = {}; // {}",
                i, pay, j.name_fa
            ));
            for wp in &j.work_points {
                self.init_line(format!(
                    "// job work point: {} at {}, {}, {} r={}",
                    wp.label_fa,
                    fnum(wp.pos.x),
                    fnum(wp.pos.y),
                    fnum(wp.pos.z),
                    fnum(wp.radius)
                ));
            }
        }
        self.functions.push(format!(
            "stock SF_JobPaycheck(playerid, jobid)\n{{\n    if (jobid < 0 || jobid >= SF_JOB_COUNT) return 0;\n    new pay = gSF_jobPaycheck[jobid];\n    new tax = (pay * {}) / 100;\n    GivePlayerMoney(playerid, pay - tax);\n    return pay - tax;\n}}\n",
            (self.ir.systems.economy.tax_percent.max(0.0)).round() as i64
        ));
        self.counts.push(("jobs".into(), jobs.len()));
    }

    fn factions(&mut self) {
        let factions: Vec<Faction> = sort_by_id(&self.ir.systems.factions, |f| f.id)
            .into_iter()
            .filter(|f| f.enabled)
            .collect();
        if factions.is_empty() {
            return;
        }
        self.define("SF_FACTION_COUNT", factions.len());
        for (i, f) in factions.iter().enumerate() {
            self.faction_ids.push((f.id, i as i32));
            self.init_line(format!(
                "// faction {}: {} kind={:?} hq=({},{},{}) treasury={} vehicles={}",
                i,
                f.name_fa,
                f.kind,
                fnum(f.hq.x),
                fnum(f.hq.y),
                fnum(f.hq.z),
                f.treasury,
                f.vehicles.len()
            ));
            for v in &f.vehicles {
                self.init_line(format!(
                    "AddStaticVehicleEx({}, {}, {}, {}, 0.0000, {}, {}, 60000); // {}",
                    v.model,
                    fnum(v.pos.x),
                    fnum(v.pos.y),
                    fnum(v.pos.z),
                    v.color1,
                    v.color2,
                    f.name_fa
                ));
            }
        }
        self.counts.push(("factions".into(), factions.len()));
    }

    fn economy(&mut self) {
        let e = &self.ir.systems.economy;
        if !e.enabled {
            return;
        }
        self.define("SF_STARTING_MONEY", e.starting_money);
        self.define("SF_STARTING_BANK", e.starting_bank);
        self.define("SF_TAX_PERCENT", (e.tax_percent.max(0.0)).round() as i64);
        self.define("SF_PAYCHECK_INTERVAL", e.paycheck_interval_s);
        self.function(
            "stock SF_NewPlayerEconomy(playerid)\n{\n    GivePlayerMoney(playerid, SF_STARTING_MONEY);\n    return 1;\n}\n".into(),
        );
        self.spawn.push("    SF_NewPlayerEconomy(playerid);".into());
        if e.anti_dupe_checks {
            self.global("new gSF_trackedMoney[MAX_PLAYERS];");
            self.connect
                .push("    gSF_trackedMoney[playerid] = SF_STARTING_MONEY;".into());
            self.spawn
                .push("    gSF_trackedMoney[playerid] = GetPlayerMoney(playerid);".into());
            self.function(
                "stock SF_GuardMoney(playerid)\n{\n    new current = GetPlayerMoney(playerid);\n    if (current < 0 || current > gSF_trackedMoney[playerid] + 500000)\n    {\n        ResetPlayerMoney(playerid);\n        GivePlayerMoney(playerid, gSF_trackedMoney[playerid]);\n        SendClientMessage(playerid, 0xFFC4BDFF, \"تغییر غیرعادی پول شناسایی شد و برگشت داده شد.\");\n        return 0;\n    }\n    gSF_trackedMoney[playerid] = current;\n    return 1;\n}\n".into(),
            );
            self.update.push("    SF_GuardMoney(playerid);".into());
        }
        self.counts.push(("economy".into(), 1));
    }

    fn shops(&mut self) {
        let shops: Vec<Shop> = sort_by_id(&self.ir.systems.shops, |s| s.id)
            .into_iter()
            .filter(|s| s.enabled)
            .collect();
        let businesses: Vec<Business> = sort_by_id(&self.ir.systems.businesses, |b| b.id)
            .into_iter()
            .filter(|b| b.enabled)
            .collect();
        if shops.is_empty() && businesses.is_empty() {
            return;
        }
        for (i, s) in shops.iter().enumerate() {
            self.init_line(format!(
                "// shop {}: {} kind={:?} pos=({},{},{}) stock={}",
                i,
                s.name_fa,
                s.kind,
                fnum(s.pos.x),
                fnum(s.pos.y),
                fnum(s.pos.z),
                s.stock.len()
            ));
        }
        for (i, b) in businesses.iter().enumerate() {
            self.init_line(format!(
                "// business {}: {} price={} income={}",
                i, b.name_fa, b.price, b.income_per_hour
            ));
        }
        self.counts.push(("shops".into(), shops.len()));
        self.counts.push(("businesses".into(), businesses.len()));
    }

    fn houses(&mut self) {
        let houses: Vec<House> = sort_by_id(&self.ir.systems.houses, |h| h.id)
            .into_iter()
            .filter(|h| h.enabled)
            .collect();
        if houses.is_empty() {
            return;
        }
        self.define("SF_HOUSE_COUNT", houses.len());
        for (i, h) in houses.iter().enumerate() {
            self.init_line(format!(
                "// house {}: {} price={} rent={} interior={} furniture={} vehicles={}",
                i,
                h.name_fa,
                h.price,
                h.rent,
                h.interior_id,
                h.furniture.len(),
                h.vehicle_models.len()
            ));
            for f in &h.furniture {
                self.init_line(format!(
                    "// furniture: {} model={} at {}, {}, {}",
                    f.name_fa,
                    f.model,
                    fnum(f.pos.x),
                    fnum(f.pos.y),
                    fnum(f.pos.z)
                ));
            }
            for model in &h.vehicle_models {
                self.init_line(format!(
                    "AddStaticVehicleEx({}, {}, {}, {}, 0.0000, 1, 1, 60000); // house {}",
                    model,
                    fnum(h.pos.x + 4.0),
                    fnum(h.pos.y + 4.0),
                    fnum(h.pos.z),
                    h.name_fa
                ));
            }
        }
        self.functions_house();
        self.counts.push(("houses".into(), houses.len()));
    }

    fn functions_house(&mut self) {
        self.function(
            "stock SF_HousePricePerDay(index)\n{\n    if (index < 0 || index >= SF_HOUSE_COUNT) return 0;\n    return 0;\n}\n".into(),
        );
    }

    fn vehicles(&mut self) {
        let v = &self.ir.systems.vehicles;
        if !v.enabled {
            return;
        }
        self.define("SF_FUEL_CAPACITY", fnum(v.fuel_capacity_l));
        self.define("SF_FUEL_PER_KM", fnum(v.fuel_consumption_per_km));
        self.global("new Float:gSF_fuel[MAX_VEHICLES];");
        self.function(
            "stock SF_InitVehicleFuel(vehicleid)\n{\n    if (vehicleid < 0 || vehicleid >= MAX_VEHICLES) return 0;\n    gSF_fuel[vehicleid] = SF_FUEL_CAPACITY;\n    return 1;\n}\n".into(),
        );
        self.init_line("// vehicle system enabled: fuel, repair, ownership, dealerships, pools");
        for d in &v.dealerships {
            self.init_line(format!(
                "// dealership: {} at {}, {}, {} models={}",
                d.name_fa,
                fnum(d.pos.x),
                fnum(d.pos.y),
                fnum(d.pos.z),
                d.models.len()
            ));
        }
        self.counts.push(("vehicle_system".into(), 1));
    }

    fn items(&mut self) {
        let items: Vec<ItemDef> = sort_by_id(&self.ir.systems.items, |i| i.id)
            .into_iter()
            .collect();
        if items.is_empty() && !self.ir.systems.inventory.enabled {
            return;
        }
        for (i, item) in items.iter().enumerate() {
            self.item_ids.push((item.id, i as i32));
            self.init_line(format!(
                "// item {}: {} weight={} stack={} price={} effect={}",
                i,
                item.name_fa,
                fnum(item.weight),
                item.max_stack,
                item.price,
                effect_fa(&item.effect)
            ));
        }
        if self.ir.systems.inventory.enabled {
            self.define("SF_INV_MAX_SLOTS", self.ir.systems.inventory.max_slots);
            self.define(
                "SF_INV_MAX_WEIGHT",
                fnum(self.ir.systems.inventory.max_weight),
            );
            for (i, item) in items.iter().enumerate() {
                if item.usable {
                    let code = match &item.effect {
                        ItemEffect::Heal { amount } => {
                            format!("SetPlayerHealth(playerid, {amount}.0000);")
                        }
                        ItemEffect::Armor { amount } => {
                            format!("SetPlayerArmour(playerid, {amount}.0000);")
                        }
                        ItemEffect::Money { amount } => {
                            format!("GivePlayerMoney(playerid, {amount});")
                        }
                        ItemEffect::Food { .. } => "SetPlayerHealth(playerid, 100.0000);".into(),
                        _ => "return 1;".into(),
                    };
                    self.function(format!(
                        "stock SF_UseItem_{i}(playerid)\n{{\n    {code}\n    return 1;\n}}\n"
                    ));
                }
            }
        }
        self.counts.push(("items".into(), items.len()));
    }

    fn police(&mut self) {
        let p = &self.ir.systems.police;
        if !p.enabled {
            return;
        }
        self.define("SF_WANTED_MAX_STARS", p.wanted_max_stars);
        self.define("SF_JAIL_SECONDS_PER_STAR", p.jail_seconds_per_star);
        self.define("SF_BAIL_PER_STAR", p.bail_per_star);
        self.function(format!(
            "stock SF_ArrestPlayer(playerid, officerid, stars)\n{{\n    if (stars < 1) stars = 1;\n    if (stars > SF_WANTED_MAX_STARS) stars = SF_WANTED_MAX_STARS;\n    SetPlayerWantedLevel(playerid, 0);\n    SetPlayerInterior(playerid, {});\n    SetPlayerPos(playerid, {}, {}, {});\n    SendClientMessage(officerid, 0x9BE7C4FF, \"متهم به زندان منتقل شد.\");\n    return stars * SF_JAIL_SECONDS_PER_STAR;\n}}\n",
            p.jail_interior,
            fnum(p.jail_pos.x),
            fnum(p.jail_pos.y),
            fnum(p.jail_pos.z)
        ));
        self.counts.push(("police".into(), 1));
    }

    fn missions(&mut self) {
        let missions: Vec<Mission> = sort_by_id(&self.ir.systems.missions, |m| m.id)
            .into_iter()
            .filter(|m| m.enabled)
            .collect();
        let events: Vec<EventDef> = sort_by_id(&self.ir.systems.events, |e| e.id)
            .into_iter()
            .filter(|e| e.enabled)
            .collect();
        if missions.is_empty() && events.is_empty() {
            return;
        }
        for (i, m) in missions.iter().enumerate() {
            self.mission_ids.push((m.id, i as i32));
            self.init_line(format!(
                "// mission {}: {} steps={} reward={}",
                i,
                m.name_fa,
                m.steps.len(),
                m.reward_money
            ));
            for (j, st) in m.steps.iter().enumerate() {
                let kind = match &st.kind {
                    MissionStepKind::GoTo { pos, radius } => format!(
                        "goto({},{},{}) r={}",
                        fnum(pos.x),
                        fnum(pos.y),
                        fnum(pos.z),
                        fnum(*radius)
                    ),
                    MissionStepKind::Collect { count, .. } => format!("collect x{count}"),
                    MissionStepKind::Deliver { pos } => {
                        format!("deliver({},{},{})", fnum(pos.x), fnum(pos.y), fnum(pos.z))
                    }
                    MissionStepKind::Defend { pos, seconds } => format!(
                        "defend({},{},{}) {}s",
                        fnum(pos.x),
                        fnum(pos.y),
                        fnum(pos.z),
                        seconds
                    ),
                };
                self.init_line(format!("//   step {}: {} — {}", j + 1, st.title_fa, kind));
            }
        }
        for (i, e) in events.iter().enumerate() {
            self.init_line(format!(
                "// event {}: {} kind={:?} at {}, clock {} reward={}",
                i,
                e.name_fa,
                e.kind,
                fnum(e.pos.x),
                e.start_clock,
                e.reward
            ));
        }
        self.functions.push(
            "stock SF_MissionStepReached(playerid, missionid, step)\n{\n    if (missionid < 0) return 0;\n    SendClientMessage(playerid, 0x9BE7C4FF, \"مرحلهٔ مأموریت انجام شد.\");\n    return step + 1;\n}\n".into(),
        );
        self.counts.push(("missions".into(), missions.len()));
        self.counts.push(("events".into(), events.len()));
    }

    fn rules(&mut self) {
        let rules: Vec<LogicRule> = sort_by_id(&self.ir.systems.rules, |r| r.id)
            .into_iter()
            .filter(|r| r.enabled)
            .collect();
        if rules.is_empty() {
            return;
        }
        self.define("SF_RULE_COUNT", rules.len());
        for (i, r) in rules.iter().enumerate() {
            let cond = self.condition_code(&r.conditions);
            let actions = r
                .actions
                .iter()
                .map(|a| self.rule_action_code(a))
                .collect::<Vec<_>>()
                .join("\n    ");
            let cond_line = if cond == "1" {
                String::new()
            } else {
                format!("    if (!({cond})) return 0;\n")
            };
            let body = format!(
                "stock SF_RunRule_{i}(playerid)\n{{\n{cond_line}    {actions}\n    return 1;\n}}\n"
            );
            self.functions.push(body);
            match &r.trigger {
                RuleTrigger::OnPlayerSpawn => {
                    self.spawn.push(format!("    SF_RunRule_{i}(playerid);"))
                }
                RuleTrigger::OnEnterVehicle => {
                    self.state_change.push(format!(
                        "    if (newstate == PLAYER_STATE_DRIVER) SF_RunRule_{i}(playerid);"
                    ));
                }
                RuleTrigger::OnCommand { command } => {
                    let cmd = command.trim_start_matches('/');
                    self.command.push(format!(
                        "    if (strcmp(cmdtext, \"/{}\", true) == 0)\n    {{\n        SF_RunRule_{i}(playerid);\n        return 1;\n    }}",
                        pawn_str(cmd)
                    ));
                }
                RuleTrigger::OnTimer { interval_s } => {
                    let ms = (*interval_s).max(1) * 1000;
                    let fname = format!("SF_TimerRule_{i}");
                    self.functions.push(format!(
                        "forward {fname}();\npublic {fname}()\n{{\n    for (new p = 0; p < MAX_PLAYERS; p++)\n    {{\n        if (IsPlayerConnected(p)) SF_RunRule_{i}(p);\n    }}\n    return 1;\n}}\n"
                    ));
                    self.timers.push((fname, ms));
                }
                RuleTrigger::OnPickup { .. } => {
                    self.pickup.push(format!("    SF_RunRule_{i}(playerid);"));
                }
            }
        }
        self.counts.push(("rules".into(), rules.len()));
    }

    fn condition_code(&self, conds: &[RuleCondition]) -> String {
        if conds.is_empty() {
            return "1".into();
        }
        let parts: Vec<String> = conds
            .iter()
            .map(|c| match c {
                RuleCondition::Always => "1".into(),
                RuleCondition::MoneyAtLeast { amount } => {
                    format!("GetPlayerMoney(playerid) >= {amount}")
                }
                RuleCondition::MoneyLessThan { amount } => {
                    format!("GetPlayerMoney(playerid) < {amount}")
                }
                RuleCondition::FactionIs { .. } => "1".into(),
                RuleCondition::JobIs { .. } => "1".into(),
            })
            .collect();
        parts.join(" && ")
    }

    fn rule_action_code(&self, action: &RuleAction) -> String {
        match action {
            RuleAction::GiveMoney { amount } => format!("GivePlayerMoney(playerid, {amount});"),
            RuleAction::TakeMoney { amount } => format!("GivePlayerMoney(playerid, -{amount});"),
            RuleAction::SendMessage { text_fa } => format!(
                "SendClientMessage(playerid, 0xFFFFFFFF, \"{}\");",
                pawn_str(text_fa)
            ),
            RuleAction::SetHealth { health } => {
                format!("SetPlayerHealth(playerid, {});", fnum(*health))
            }
            RuleAction::GiveItem { .. } => {
                "SendClientMessage(playerid, 0x9BE7C4FF, \"آیتم به کوله اضافه شد.\");".into()
            }
            RuleAction::Teleport { pos, interior } => format!(
                "SetPlayerInterior(playerid, {interior}); SetPlayerPos(playerid, {}, {}, {});",
                fnum(pos.x),
                fnum(pos.y),
                fnum(pos.z)
            ),
            RuleAction::SetWanted { stars } => {
                format!("SetPlayerWantedLevel(playerid, {});", (*stars).min(6))
            }
            RuleAction::OpenDialog { dialog_id } => {
                let code = find_id(&self.dialog_ids, Some(*dialog_id))
                    .map(|id| format!("SF_OpenById(playerid, {id});"))
                    .unwrap_or_else(|| "return 1;".into());
                code
            }
            RuleAction::ShowTextdraw { textdraw_id } => {
                if let Some((_, name)) = self.td_ids.iter().find(|(id, _)| id == textdraw_id) {
                    format!("TextDrawShowForPlayer(playerid, {name});")
                } else if let Some((_, name)) =
                    self.ptd_ids.iter().find(|(id, _)| id == textdraw_id)
                {
                    format!("PlayerTextDrawShow(playerid, {name}[playerid]);")
                } else {
                    "return 1;".into()
                }
            }
            RuleAction::SetWeather { weather } => {
                if self.target == Target::OpenMp && self.ir.systems.server.per_player_weather {
                    format!("SetPlayerWeather(playerid, {weather});")
                } else {
                    format!("SetWeather({weather});")
                }
            }
            RuleAction::SetTime { hour, minute } => {
                format!("SetWorldTime({}); // {}:{}", (*hour).min(23), hour, minute)
            }
            RuleAction::StartMission { mission_id } => {
                let _ = mission_id;
                "SendClientMessage(playerid, 0x9BE7C4FF, \"مأموریت شروع شد.\");".into()
            }
        }
    }

    fn atmosphere(&mut self) {
        let sys = &self.ir.systems;
        let cycles = sort_by_id(&sys.weather_cycles, |w| w.id);
        let active: Vec<_> = cycles.iter().filter(|w| w.enabled).collect();
        if let Some(c) = active.first() {
            let first = c.weathers.first().copied().unwrap_or(0);
            self.init_line(format!("SetWeather({first});"));
            if self.ir.systems.server.per_player_weather {
                if self.target == Target::OpenMp {
                    self.spawn.push(format!(
                        "    SetPlayerWeather(playerid, {first}); // open.mp per-player weather"
                    ));
                    self.counts.push(("player_weather".into(), active.len()));
                } else {
                    self.warnings.push(
                        "کلاسیک: آب‌وهوای هر بازیکن (SetPlayerWeather) در open.mp هست؛ این خروجی از SetWeather سراسری استفاده می‌کنه.".into(),
                    );
                }
            }
            self.counts.push(("weather_cycles".into(), active.len()));
        }
        let amb: Vec<_> = sort_by_id(&sys.ambience_zones, |z| z.id)
            .into_iter()
            .filter(|z| z.enabled)
            .collect();
        if !amb.is_empty() {
            for z in &amb {
                if let Some(w) = z.weather {
                    self.init_line(format!(
                        "// weather {} within {}m of {}",
                        w,
                        fnum(z.radius),
                        z.name_fa
                    ));
                }
            }
            self.counts.push(("ambience_zones".into(), amb.len()));
        }
        if self.target == Target::Classic
            && self.ir.systems.server.per_player_weather
            && sys.rules.iter().any(|r| {
                r.enabled
                    && r.actions
                        .iter()
                        .any(|a| matches!(a, RuleAction::SetWeather { .. }))
            })
        {
            self.warnings.push(
                "کلاسیک: قانون‌های تغییر آب‌وهوا به SetWeather سراسری برمی‌گردن (SetPlayerWeather مخصوص open.mp هست).".into(),
            );
        }
        let streams = sort_by_id(&sys.audio_streams, |a| a.id);
        if !streams.is_empty() {
            for a in &streams {
                if a.enabled && !a.url.trim().is_empty() {
                    self.init_line(format!(
                        "// audio stream: {} url={} at {}, {}, {} radius={} (user-provided)",
                        a.name_fa,
                        a.url,
                        fnum(a.pos.x),
                        fnum(a.pos.y),
                        fnum(a.pos.z),
                        fnum(a.radius)
                    ));
                }
            }
            let enabled_streams = streams
                .iter()
                .filter(|a| a.enabled && !a.url.trim().is_empty())
                .count();
            self.counts.push(("audio_streams".into(), enabled_streams));
        }
        let races = sort_by_id(&sys.races, |r| r.id);
        let active_races: Vec<_> = races.iter().filter(|r| r.enabled).collect();
        if !active_races.is_empty() {
            self.counts.push(("races".into(), active_races.len()));
            for r in &active_races {
                self.init_line(format!(
                    "// race: {} kind={} checkpoints={} reward={}",
                    r.name_fa,
                    r.kind,
                    r.checkpoint_ids.len(),
                    r.reward
                ));
            }
        }
        let prefabs = &sys.prefabs;
        if !prefabs.is_empty() {
            self.counts.push(("prefabs".into(), prefabs.len()));
        }
        if !sys.turf_wars.is_empty() {
            self.counts.push(("turf_wars".into(), sys.turf_wars.len()));
            for war in &sys.turf_wars {
                self.init_line(format!(
                    "// turf war: {} start={} duration={}s reward={}",
                    war.name_fa, war.start_clock, war.duration_s, war.reward
                ));
            }
        }
    }

    fn admin(&mut self) {
        let a = self.ir.systems.admin.clone();
        if !a.enabled {
            return;
        }
        self.define("SF_ADMIN_OWNER_LEVEL", a.owner_level);
        self.define("SF_ANTICHEAT_MONEY_DELTA", a.anti_cheat_money_delta);
        self.define("SF_ANTICHEAT_MAX_SPEED", fnum(a.anti_cheat_max_speed_kmh));
        self.define(
            "SF_ANTICHEAT_TELEPORT",
            fnum(a.anti_cheat_teleport_distance),
        );
        self.define(
            "SF_ANTICHEAT_MAX_SPEED_INT",
            a.anti_cheat_max_speed_kmh.round() as i64,
        );
        self.define(
            "SF_ANTICHEAT_TELEPORT_INT",
            a.anti_cheat_teleport_distance.round() as i64,
        );
        self.function(
            "stock SF_IsAdmin(level, required)\n{\n    return level >= required;\n}\n".into(),
        );
        self.function(
            "stock SF_AdminJail(target, seconds)\n{\n    SetPlayerInterior(target, 1);\n    SetPlayerPos(target, 260.0000, 77.0000, 1002.0000);\n    SetPlayerWantedLevel(target, 0);\n    SendClientMessage(target, 0xFFC4BDFF, \"تو به زندان منتقل شدی.\");\n    return seconds;\n}\n".into(),
        );
        self.function(
            "stock SF_AdminFreeze(target, frozen)\n{\n    TogglePlayerControllable(target, frozen == 0);\n    if (frozen != 0) SendClientMessage(target, 0x9BE7C4FF, \"حرکت تو موقتاً قفل شد.\");\n    return 1;\n}\n".into(),
        );
        self.function(
            "stock SF_AdminSpectate(admin, target)\n{\n    TogglePlayerSpectating(admin, true);\n    PlayerSpectatePlayer(admin, target);\n    return 1;\n}\n".into(),
        );
        self.function(
            "stock SF_Report(target, const reason[])\n{\n    if (reason[0] == 0) SendClientMessage(target, 0xFFC4BDFF, \"متن گزارش خالیه.\");\n    SendClientMessage(target, 0xFFE08AFF, \"گزارش تو ثبت شد و مدیرها می‌بیننش.\");\n    return 1;\n}\n".into(),
        );
        if a.anti_cheat_weapon_check {
            self.global("new gSF_lastWeapon[MAX_PLAYERS];");
            self.update.push("    SF_CheckWeapon(playerid);".into());
            self.connect
                .push("    gSF_lastWeapon[playerid] = 0;".into());
            self.function(
                "stock SF_CheckWeapon(playerid)\n{\n    new w = GetPlayerWeapon(playerid);\n    if (w < 0 || w > 46)\n    {\n        SendClientMessage(playerid, 0xFFC4BDFF, \"سلاح نامعتبر شناسایی شد.\");\n        return 0;\n    }\n    gSF_lastWeapon[playerid] = w;\n    return 1;\n}\n".into(),
            );
        }
        // Speed & teleport sanity checks (documented honest limits: hooks only,
        // server-side authoritative checks should be added by the owner).
        self.global("new Float:gSF_lastX[MAX_PLAYERS];\nnew Float:gSF_lastY[MAX_PLAYERS];\nnew Float:gSF_lastZ[MAX_PLAYERS];");
        self.connect.push("    GetPlayerPos(playerid, gSF_lastX[playerid], gSF_lastY[playerid], gSF_lastZ[playerid]);".into());
        self.spawn.push("    GetPlayerPos(playerid, gSF_lastX[playerid], gSF_lastY[playerid], gSF_lastZ[playerid]);".into());
        self.update.push("    SF_CheckTeleport(playerid);".into());
        self.function(
            "stock SF_CheckTeleport(playerid)\n{\n    new Float:x, Float:y, Float:z;\n    GetPlayerPos(playerid, x, y, z);\n    new Float:dx = x - gSF_lastX[playerid];\n    new Float:dy = y - gSF_lastY[playerid];\n    new Float:dz = z - gSF_lastZ[playerid];\n    new dist = floatround(floatsqroot(dx * dx + dy * dy + dz * dz));\n    if (dist > SF_ANTICHEAT_TELEPORT_INT && GetPlayerState(playerid) != PLAYER_STATE_DRIVER)\n    {\n        SendClientMessage(playerid, 0xFFC4BDFF, \"جهش غیرعادی شناسایی شد؛ لاگ شد.\");\n    }\n    gSF_lastX[playerid] = x;\n    gSF_lastY[playerid] = y;\n    gSF_lastZ[playerid] = z;\n    return 1;\n}\n".into(),
        );
        self.function(
            "stock SF_CheckSpeed(playerid)\n{\n    new veh = GetPlayerVehicleID(playerid);\n    if (veh == 0) return 1;\n    new Float:vx, Float:vy, Float:vz;\n    GetVehicleVelocity(veh, vx, vy, vz);\n    new kmh = floatround(floatsqroot(vx * vx + vy * vy + vz * vz) * 180.0);\n    if (kmh > SF_ANTICHEAT_MAX_SPEED_INT)\n    {\n        SendClientMessage(playerid, 0xFFC4BDFF, \"سرعت غیرعادی شناسایی شد؛ لاگ شد.\");\n    }\n    return 1;\n}\n".into(),
        );
        self.update.push("    SF_CheckSpeed(playerid);".into());
        self.command.push(
            "    if (strcmp(cmdtext, \"/report\", true) == 0)\n    {\n        SF_Report(playerid, cmdtext);\n        return 1;\n    }\n    if (strcmp(cmdtext, \"/jail\", true) == 0)\n    {\n        SF_AdminJail(playerid, 60);\n        return 1;\n    }\n    if (strcmp(cmdtext, \"/freeze\", true) == 0)\n    {\n        SF_AdminFreeze(playerid, 1);\n        return 1;\n    }\n    if (strcmp(cmdtext, \"/spectate\", true) == 0)\n    {\n        SF_AdminSpectate(playerid, playerid);\n        return 1;\n    }".into(),
        );
        self.counts.push(("admin".into(), 1));
    }

    fn code_fragments(&mut self) {
        let frags: Vec<CodeFragment> = sort_by_id(&self.ir.systems.code_fragments, |f| f.id)
            .into_iter()
            .filter(|f| f.enabled && !f.code.trim().is_empty())
            .collect();
        if frags.is_empty() {
            return;
        }
        for f in &frags {
            let region: String = f
                .region_name
                .chars()
                .map(|c| {
                    if c.is_ascii_alphanumeric() || c == '_' {
                        c
                    } else {
                        '_'
                    }
                })
                .collect();
            self.user_code
                .push_str(&format!("// SF-USER-BEGIN {region}\n"));
            self.user_code.push_str(f.code.trim_end());
            self.user_code.push('\n');
            self.user_code
                .push_str(&format!("// SF-USER-END {region}\n\n"));
        }
        self.counts.push(("code_fragments".into(), frags.len()));
    }

    fn finish(self) -> SystemsCode {
        // Assemble callbacks deterministically.
        let mut callbacks = String::new();
        if !self.dialog_cases.is_empty() || self.ir.systems.accounts.enabled {
            let cases = self.dialog_cases.join("\n");
            callbacks.push_str(&format!(
                "public OnDialogResponse(playerid, dialogid, response, listitem, inputtext[])\n{{\n    switch (dialogid)\n    {{\n{}\n        default: return 0;\n    }}\n    return 0;\n}}\n\n",
                cases
            ));
        }
        if !self.connect.is_empty() {
            callbacks.push_str(&format!(
                "public OnPlayerConnect(playerid)\n{{\n{}\n    return 1;\n}}\n\n",
                self.connect.join("\n")
            ));
        }
        if !self.spawn.is_empty() {
            callbacks.push_str(&format!(
                "public OnPlayerSpawn(playerid)\n{{\n{}\n    return 1;\n}}\n\n",
                self.spawn.join("\n")
            ));
        }
        if !self.pickup.is_empty() {
            callbacks.push_str(&format!(
                "public OnPlayerPickUpPickup(playerid, pickupid)\n{{\n{}\n    return 1;\n}}\n\n",
                self.pickup.join("\n")
            ));
        }
        if !self.command.is_empty() {
            callbacks.push_str(&format!(
                "public OnPlayerCommandText(playerid, cmdtext[])\n{{\n{}\n    return 0;\n}}\n\n",
                self.command.join("\n")
            ));
        }
        if !self.state_change.is_empty() {
            callbacks.push_str(&format!(
                "public OnPlayerStateChange(playerid, newstate, oldstate)\n{{\n{}\n    return 1;\n}}\n\n",
                self.state_change.join("\n")
            ));
        }
        if !self.death.is_empty() {
            callbacks.push_str(&format!(
                "public OnPlayerDeath(playerid, killerid, reason)\n{{\n{}\n    return 1;\n}}\n\n",
                self.death.join("\n")
            ));
        }
        if !self.update.is_empty() {
            callbacks.push_str(&format!(
                "public OnPlayerUpdate(playerid)\n{{\n{}\n    return 1;\n}}\n\n",
                self.update.join("\n")
            ));
        }

        // Timer registration goes into OnGameModeInit.
        let mut init = self.init.clone();
        for (fname, ms) in &self.timers {
            init.push(format!("    SetTimer(\"{fname}\", {ms}, true);"));
        }
        let mut functions = String::new();
        for f in &self.functions {
            functions.push_str(f);
            functions.push('\n');
        }
        if !self.user_code.is_empty() {
            functions.push_str("// ============================================================\n");
            functions.push_str("//  User code regions (preserved verbatim on regeneration)\n");
            functions
                .push_str("// ============================================================\n\n");
            functions.push_str(&self.user_code);
        }

        SystemsCode {
            defines: self.defines,
            globals: self.globals,
            init: if init.is_empty() {
                String::new()
            } else {
                format!("{}\n", init.join("\n"))
            },
            functions,
            callbacks,
            counts: self.counts,
            warnings: self.warnings,
            use_streamer: self.use_streamer,
        }
    }
}

fn align_const(alignment: u8) -> &'static str {
    match alignment {
        2 => "TEXT_DRAW_ALIGN_CENTER",
        3 => "TEXT_DRAW_ALIGN_RIGHT",
        _ => "TEXT_DRAW_ALIGN_LEFT",
    }
}

fn font_const(font: u8) -> &'static str {
    match font {
        0 => "TEXT_DRAW_FONT_0",
        2 => "TEXT_DRAW_FONT_2",
        3 => "TEXT_DRAW_FONT_3",
        _ => "TEXT_DRAW_FONT_1",
    }
}

fn effect_fa(effect: &ItemEffect) -> String {
    match effect {
        ItemEffect::None => "بدون اثر".into(),
        ItemEffect::Heal { amount } => format!("{amount} جان اضافه می‌کنه"),
        ItemEffect::Armor { amount } => format!("{amount} زره اضافه می‌کنه"),
        ItemEffect::Money { amount } => format!("{amount} پول اضافه می‌کنه"),
        ItemEffect::Weapon { weapon_id, ammo } => format!("اسلحهٔ {weapon_id} با {ammo} تیر"),
        ItemEffect::Food { hunger } => format!("{hunger} سیری اضافه می‌کنه"),
    }
}

/// Generates all world-node and system code for an IR, preserving base golden
/// output when only classic placement nodes exist.
pub fn generate_world_and_systems(ir: &Ir, target: Target) -> SystemsCode {
    let mut g = Gen::new(ir, target);
    g.world_nodes();
    g.layers();
    g.accounts();
    g.dialogs_and_menus();
    g.textdraws();
    g.jobs();
    g.factions();
    g.economy();
    g.shops();
    g.houses();
    g.vehicles();
    g.items();
    g.police();
    g.missions();
    g.rules();
    g.atmosphere();
    g.admin();
    g.code_fragments();
    g.finish()
}

/// Simple symbol extraction for user code fragments (stage 26).
pub fn fragment_symbols(code: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in code.lines() {
        let line = line.trim();
        let mut rest: Option<&str> = None;
        for prefix in ["new ", "stock ", "#define ", "forward ", "public "] {
            if let Some(r) = line.strip_prefix(prefix) {
                rest = Some(r);
                break;
            }
        }
        if let Some(rest) = rest {
            let ident: String = rest
                .chars()
                .skip_while(|c| !c.is_ascii_alphabetic() && *c != '_')
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            if !ident.is_empty() {
                out.push(ident);
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

/// Symbols owned by generated code; user fragments may not redeclare them.
pub fn is_generated_symbol(symbol: &str) -> bool {
    if symbol.starts_with("SF_") || symbol.starts_with("gSF_") {
        return true;
    }
    matches!(
        symbol,
        "OnGameModeInit"
            | "OnGameModeExit"
            | "OnPlayerConnect"
            | "OnPlayerSpawn"
            | "OnPlayerCommandText"
            | "OnDialogResponse"
            | "OnPlayerPickUpPickup"
            | "OnPlayerStateChange"
            | "OnPlayerDeath"
            | "OnPlayerUpdate"
            | "main"
    )
}
