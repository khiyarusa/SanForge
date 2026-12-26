//! Stage 74: shareable project/template packs with provenance + license,
//! SHA-256 content hash ("signed-by-hash"), sandboxed import preview (never
//! executes code, never touches assets), IR version migration, and import via
//! the Command Bus (ReplaceProject is atomic and undoable).

use crate::canonical::canonical_value;
use crate::diff::{diff_ir, IrDiff};
use crate::ir::{Ir, Issue, IR_VERSION};
use crate::systems::Systems;
use crate::{Command, CommandBus, Transaction};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub const PACK_FORMAT: &str = "sanforge-pack/v1";
pub const PACK_HASH_ALG: &str = "sha256";
pub const PACK_MAX_BYTES: usize = 2 * 1024 * 1024;

// ---------------------------------------------------------------------------
// SHA-256 (original small implementation, no external crates)
// ---------------------------------------------------------------------------

const K256: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

pub fn sha256_hex(data: &[u8]) -> String {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in msg.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K256[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

// ---------------------------------------------------------------------------
// Pack format
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackMeta {
    /// "project" or "template"
    pub kind: String,
    pub title_fa: String,
    #[serde(default)]
    pub description_fa: String,
    /// Required provenance: license of the pack content (e.g. CC-BY-SA-4.0, MIT)
    pub license: String,
    /// Required provenance: source/author/URL where the content came from
    pub source: String,
    #[serde(default)]
    pub author_fa: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PackFile {
    pub format: String,
    pub hash_alg: String,
    pub content_hash: String,
    pub exported_by: String,
    pub payload: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PackPayload {
    kind: String,
    title_fa: String,
    #[serde(default)]
    description_fa: String,
    license: String,
    source: String,
    #[serde(default)]
    author_fa: String,
    ir_version: u32,
    ir: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct PackCounts {
    pub nodes: usize,
    pub objects: usize,
    pub vehicles: usize,
    pub spawns: usize,
    pub jobs: usize,
    pub factions: usize,
    pub shops: usize,
    pub businesses: usize,
    pub houses: usize,
    pub items: usize,
    pub missions: usize,
    pub dialogs: usize,
    pub textdraws: usize,
    pub rules: usize,
    pub layers: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PackPreview {
    pub valid: bool,
    pub schema: String,
    pub hash_ok: bool,
    pub expected_hash: String,
    pub actual_hash: String,
    pub kind: String,
    pub title_fa: String,
    pub description_fa: String,
    pub license: String,
    pub source: String,
    pub author_fa: String,
    pub ir_version_from: u32,
    pub ir_version_to: u32,
    pub migrated: bool,
    pub migration_notes_fa: Vec<String>,
    pub counts: PackCounts,
    #[serde(default)]
    pub current_counts: PackCounts,
    pub diff: serde_json::Value,
    pub validation_issues: Vec<Issue>,
    pub issues: Vec<Issue>,
    pub security_checks_fa: Vec<String>,
    pub preview_fa: Vec<String>,
    pub requires_confirmation: bool,
    #[serde(skip)]
    pub migrated_ir: Option<Ir>,
}

fn empty_counts() -> PackCounts {
    PackCounts {
        nodes: 0,
        objects: 0,
        vehicles: 0,
        spawns: 0,
        jobs: 0,
        factions: 0,
        shops: 0,
        businesses: 0,
        houses: 0,
        items: 0,
        missions: 0,
        dialogs: 0,
        textdraws: 0,
        rules: 0,
        layers: 0,
    }
}

fn count_ir(ir: &Ir) -> PackCounts {
    let s = &ir.systems;
    PackCounts {
        nodes: ir.nodes.len(),
        objects: ir.object_count(),
        vehicles: ir.vehicle_count(),
        spawns: ir.spawn_count(),
        jobs: s.jobs.len(),
        factions: s.factions.len(),
        shops: s.shops.len(),
        businesses: s.businesses.len(),
        houses: s.houses.len(),
        items: s.items.len(),
        missions: s.missions.len(),
        dialogs: s.dialogs.len() + s.menus.len(),
        textdraws: s.textdraws.len(),
        rules: s.rules.len(),
        layers: s.layers.len(),
    }
}

fn payload_hash(payload: &Value) -> String {
    let mut canonical = payload.clone();
    crate::canonical::normalize_value(&mut canonical);
    let bytes = serde_json::to_string(&canonical).unwrap_or_default();
    sha256_hex(bytes.as_bytes())
}

fn validate_meta(meta: &PackMeta) -> Vec<Issue> {
    let mut issues = Vec::new();
    if !matches!(meta.kind.as_str(), "project" | "template") {
        issues.push(Issue::new(
            "pack_kind_invalid",
            "نوع پک باید «پروژه» یا «قالب» باشه.",
        ));
    }
    if meta.title_fa.trim().is_empty() || meta.title_fa.chars().count() > 160 {
        issues.push(Issue::new(
            "pack_title_invalid",
            "عنوان پک نمی‌تونه خالی یا بیشتر از ۱۶۰ کاراکتر باشه.",
        ));
    }
    if meta.description_fa.chars().count() > 4000 {
        issues.push(Issue::new(
            "pack_description_too_long",
            "توضیح پک از ۴۰۰۰ کاراکتر بیشتره؛ کوتاه‌ترش کن.",
        ));
    }
    if meta.license.trim().is_empty() || meta.license.chars().count() > 120 {
        issues.push(Issue::new(
            "pack_license_required",
            "لایسنس محتوای پک الزامیه (مثلاً CC-BY-SA-4.0 یا MIT)؛ بدون لایسنس پک ساخته نمی‌شه.",
        ));
    }
    if meta.source.trim().is_empty() || meta.source.chars().count() > 400 {
        issues.push(Issue::new(
            "pack_source_required",
            "منبع یا نویسندهٔ محتوای پک الزامیه؛ بنویس از کجا/از کی اومده.",
        ));
    }
    if meta.author_fa.chars().count() > 120 {
        issues.push(Issue::new(
            "pack_author_too_long",
            "اسم سازندهٔ پک از ۱۲۰ کاراکتر بیشتره.",
        ));
    }
    issues
}

/// Exports the current IR as a shareable pack. Code fragments and extensions
/// are stripped (never shared/executed) and listed in the preview note.
pub fn export_pack(ir: &Ir, meta: PackMeta) -> Result<PackFile, Vec<Issue>> {
    let issues = validate_meta(&meta);
    if !issues.is_empty() {
        return Err(issues);
    }
    let mut clean = ir.clone();
    clean.systems.code_fragments.clear();
    clean.systems.extensions.clear();
    clean.systems.catalog_favorites.clear();
    clean.systems.catalog_recent.clear();
    let payload = json!({
        "kind": meta.kind,
        "title_fa": meta.title_fa.trim(),
        "description_fa": meta.description_fa,
        "license": meta.license.trim(),
        "source": meta.source.trim(),
        "author_fa": meta.author_fa.trim(),
        "ir_version": clean.version,
        "ir": clean,
    });
    let content_hash = payload_hash(&payload);
    Ok(PackFile {
        format: PACK_FORMAT.into(),
        hash_alg: PACK_HASH_ALG.into(),
        content_hash,
        exported_by: format!("SanForge {}", crate::SANFORGE_VERSION),
        payload,
    })
}

pub fn pack_pretty_json(pack: &PackFile) -> String {
    let mut s = serde_json::to_string_pretty(pack).unwrap_or_else(|_| "{}".into());
    s.push('\n');
    s
}

fn scan_unsafe_keys(value: &Value, path: &str, issues: &mut Vec<Issue>) {
    match value {
        Value::Object(map) => {
            for (k, v) in map {
                let lower = k.to_lowercase();
                if lower == "script"
                    || lower == "shell"
                    || lower == "exec"
                    || lower == "base64"
                    || lower.contains("asset_data")
                    || lower.contains("binary_data")
                    || lower == "__proto__"
                {
                    issues.push(Issue::new(
                        "pack_unsafe_field",
                        format!(
                            "فیلد غیرمجاز «{k}» توی پک پیدا شد ({path})؛ پک فقط دادهٔ IR قبول می‌کنه و کد/اسکریپت اجرا نمی‌شه."
                        ),
                    ));
                }
                if let Value::String(s) = v {
                    if s.starts_with("data:") {
                        issues.push(Issue::new(
                            "pack_asset_not_allowed",
                            format!(
                                "دادهٔ فایل/تصویر جاسازی‌شده (data:) توی پک مجاز نیست ({path}.{k})؛ فقط دادهٔ متنی IR."
                            ),
                        ));
                    }
                    let low = s.to_lowercase();
                    if low.ends_with(".dff")
                        || low.ends_with(".txd")
                        || low.ends_with(".img")
                        || low.ends_with(".col")
                        || low.ends_with(".wav")
                        || low.ends_with(".mp3")
                    {
                        issues.push(Issue::new(
                            "pack_asset_not_allowed",
                            format!(
                                "ارجاع به فایل دارایی بازی/باینری توی پک مجاز نیست ({path}.{k})."
                            ),
                        ));
                    }
                }
                scan_unsafe_keys(v, &format!("{path}.{k}"), issues);
            }
        }
        Value::Array(arr) => {
            for (i, v) in arr.iter().enumerate() {
                scan_unsafe_keys(v, &format!("{path}[{i}]"), issues);
            }
        }
        _ => {}
    }
}

fn migrate_payload(payload: &PackPayload) -> Result<(Ir, bool, Vec<String>), Vec<Issue>> {
    let mut notes = Vec::new();
    if payload.ir_version > IR_VERSION {
        return Err(vec![Issue::new(
            "pack_future_version",
            format!(
                "پک با نسخهٔ IR {}.{} ساخته شده ولی این برنامه تا نسخهٔ {} رو می‌خونه؛ برنامه رو به‌روز کن.",
                payload.ir_version, IR_VERSION, IR_VERSION
            ),
        )]);
    }
    let mut ir_val = payload.ir.clone();
    let mut migrated = false;
    let has_systems;
    {
        let Some(obj) = ir_val.as_object_mut() else {
            return Err(vec![Issue::new(
                "pack_payload_invalid",
                "دادهٔ IR داخل پک معتبر نیست (باید یک آبجکت JSON باشه).",
            )]);
        };
        has_systems = obj.contains_key("systems");
        if payload.ir_version < IR_VERSION {
            // v0 -> v1 migration: fill defaults without dropping known fields.
            if !obj.contains_key("version") {
                obj.insert("version".into(), json!(IR_VERSION));
                migrated = true;
            }
            if !obj.contains_key("project") {
                obj.insert("project".into(), json!(crate::ir::ProjectMeta::default()));
                migrated = true;
            }
            if !obj.contains_key("nodes") {
                obj.insert("nodes".into(), json!({}));
                migrated = true;
            }
            if !obj.contains_key("systems") {
                obj.insert("systems".into(), json!({}));
                migrated = true;
            }
            if let Some(v) = obj.get_mut("version") {
                if v.as_u64().unwrap_or(0) < IR_VERSION as u64 {
                    *v = json!(IR_VERSION);
                    migrated = true;
                }
            }
            notes.push(format!(
                "مهاجرت IR از نسخهٔ {} به {} انجام شد؛ فیلدهای موجود حفظ شدن و پیش‌فرض‌ها اضافه شدن.",
                payload.ir_version, IR_VERSION
            ));
        }
    }
    let mut ir: Ir = serde_json::from_value(ir_val).map_err(|e| {
        vec![Issue::new(
            "pack_payload_invalid",
            format!("ساختار IR داخل پک خوانده نشد: {e}"),
        )]
    })?;
    // Defensive: unknown systems fall back to defaults via serde(default).
    if ir.systems == Systems::default() && !has_systems {
        ir.systems = Systems::default();
    }
    if ir.version != IR_VERSION {
        ir.version = IR_VERSION;
        migrated = true;
    }
    Ok((ir, migrated, notes))
}

/// Sandboxed preview: verifies schema + SHA-256 hash, rejects code/assets/
/// unsafe fields, migrates old IR versions, validates IR and diffs against
/// the current project. NEVER mutates anything and NEVER executes code.
pub fn preview_pack(current: &Ir, pack: &PackFile) -> PackPreview {
    let mut issues = Vec::new();
    let payload_size = serde_json::to_string(&pack.payload)
        .map(|s| s.len())
        .unwrap_or(0);
    if payload_size > PACK_MAX_BYTES {
        issues.push(Issue::new(
            "pack_too_large",
            "حجم محتوای پک از ۲ مگابایت بیشتره؛ پک باید فقط دادهٔ IR سبک باشه.",
        ));
    }
    if pack.format != PACK_FORMAT {
        issues.push(Issue::new(
            "pack_format_invalid",
            "فرمت فایل پک با SanForge نمی‌خونه (باید sanforge-pack/v1 باشه).",
        ));
    }
    if pack.hash_alg != PACK_HASH_ALG {
        issues.push(Issue::new(
            "pack_hash_alg_invalid",
            "الگوریتم هش پک پشتیبانی نمی‌شه؛ فقط sha256 قابل قبوله.",
        ));
    }
    let actual_hash = payload_hash(&pack.payload);
    let expected_hash = pack.content_hash.trim().to_lowercase();
    let hash_ok = pack.hash_alg == PACK_HASH_ALG && actual_hash == expected_hash;
    if !hash_ok {
        issues.push(Issue::new(
            "pack_hash_mismatch",
            "هش پک با محتواش نمی‌خونه؛ ممکنه فایل دست‌کاری شده باشه. پک رو از منبع مطمئن دوباره بگیر.",
        ));
    }
    scan_unsafe_keys(&pack.payload, "payload", &mut issues);

    let parsed: Option<PackPayload> = serde_json::from_value(pack.payload.clone()).ok();
    let parsed_ok = parsed.is_some();
    let payload = match parsed {
        Some(p) => p,
        None => {
            issues.push(Issue::new(
                "pack_payload_invalid",
                "ساختار پک معتبر نیست؛ فیلدهای ناشناخته یا ناقص قبول نمی‌شن.",
            ));
            PackPayload {
                kind: String::new(),
                title_fa: String::new(),
                description_fa: String::new(),
                license: String::new(),
                source: String::new(),
                author_fa: String::new(),
                ir_version: 0,
                ir: json!({}),
            }
        }
    };
    // Metadata checks from payload (trusted only after hash verification).
    if parsed_ok {
        let meta_issues = validate_meta(&PackMeta {
            kind: payload.kind.clone(),
            title_fa: payload.title_fa.clone(),
            description_fa: payload.description_fa.clone(),
            license: payload.license.clone(),
            source: payload.source.clone(),
            author_fa: payload.author_fa.clone(),
        });
        issues.extend(meta_issues);
    }

    let mut migrated_ir: Option<Ir> = None;
    let mut migration_notes_fa = Vec::new();
    let mut migrated = false;
    if parsed_ok {
        match migrate_payload(&payload) {
            Ok((ir, mig, notes)) => {
                migrated = mig;
                migration_notes_fa = notes;
                if !ir.systems.code_fragments.is_empty() {
                    issues.push(Issue::new(
                        "pack_code_not_allowed",
                        "قطعه‌کد مستقیم توی پک وارداتی مجاز نیست؛ پک فقط دادهٔ صحنه و سیستم‌ها رو قبول می‌کنه.",
                    ));
                }
                if !ir.systems.extensions.is_empty() {
                    issues.push(Issue::new(
                        "pack_code_not_allowed",
                        "افزونه/قالب اجرایی توی پک وارداتی مجاز نیست؛ اول باید جدا و با تأیید نصب بشه.",
                    ));
                }
                let validation_issues = ir.validate();
                issues.extend(validation_issues);
                migrated_ir = Some(ir);
            }
            Err(e) => issues.extend(e),
        }
    }

    let counts = migrated_ir
        .as_ref()
        .map(count_ir)
        .unwrap_or_else(empty_counts);
    let current_counts = count_ir(current);
    let diff = if let Some(ir) = &migrated_ir {
        let d: IrDiff = diff_ir(current, ir);
        json!({
            "added": d.added.len(),
            "removed": d.removed.len(),
            "changed": d.changed.len(),
            "systems_changed": d.systems_changed,
            "meta_changed": d.meta_changed,
            "added_names": d.added.iter().take(8).map(|e| e.summary_fa.clone()).collect::<Vec<_>>(),
            "removed_names": d.removed.iter().take(8).map(|e| e.summary_fa.clone()).collect::<Vec<_>>(),
        })
    } else {
        json!({"added": 0, "removed": 0, "changed": 0, "systems_changed": false, "meta_changed": false})
    };

    let mut preview_fa = Vec::new();
    if parsed_ok {
        preview_fa.push(format!(
            "پک «{}» ({}) • لایسنس: {} • منبع: {}",
            payload.title_fa,
            if payload.kind == "template" {
                "قالب"
            } else {
                "پروژه"
            },
            payload.license,
            payload.source
        ));
        preview_fa.push(format!(
            "نسخهٔ IR پک: {} → {} {}",
            payload.ir_version,
            IR_VERSION,
            if migrated { "(مهاجرت شد)" } else { "" }
        ));
        preview_fa.push(format!(
            "محتوا: {} آیتم صحنه • {} شغل • {} فروشگاه • {} خانه • {} دیالوگ",
            counts.nodes, counts.jobs, counts.shops, counts.houses, counts.dialogs
        ));
        preview_fa.push(format!(
            "تفاوت با پروژهٔ فعلی: {} افزوده، {} حذف‌شده، {} تغییر‌کرده",
            diff["added"], diff["removed"], diff["changed"]
        ));
        preview_fa.push(
            "این پک جایگزین کل پروژه می‌شه (از Command Bus و قابل واگرد)؛ هیچ کد، اسکریپت یا فایل بازی اجرا/کپی نمی‌شه.".into(),
        );
    }
    let security_checks_fa = vec![
        "هش SHA-256 محتوا بررسی شد.".into(),
        "فایل/کد اجرایی و اسکریپت داخل پک مجاز نیست.".into(),
        "قطعه‌کد و افزونهٔ کاربر توی پک وارد نمی‌شن.".into(),
        "اعتبارسنجی کامل IR قبل از پیش‌نمایش اجرا شد.".into(),
        "ورود فقط بعد از تأیید صریح تو و از طریق Command Bus انجام می‌شه.".into(),
    ];
    let valid = issues.is_empty();
    let validation_issues = if let Some(ir) = &migrated_ir {
        if valid || issues.iter().all(|i| i.code != "pack_hash_mismatch") {
            ir.validate()
        } else {
            Vec::new()
        }
    } else {
        Vec::new()
    };
    PackPreview {
        valid,
        schema: "sanforge-pack-preview/v1".into(),
        hash_ok,
        expected_hash,
        actual_hash,
        kind: payload.kind,
        title_fa: payload.title_fa,
        description_fa: payload.description_fa,
        license: payload.license,
        source: payload.source,
        author_fa: payload.author_fa,
        ir_version_from: payload.ir_version,
        ir_version_to: IR_VERSION,
        migrated,
        migration_notes_fa,
        counts,
        current_counts,
        diff,
        validation_issues,
        issues,
        security_checks_fa,
        preview_fa,
        requires_confirmation: true,
        migrated_ir,
    }
}

/// Imports a pack through the Command Bus (ReplaceProject, atomic + undoable).
/// Requires explicit confirmation, re-verifies hash + validation every time.
pub fn import_pack(
    bus: &mut CommandBus,
    pack: &PackFile,
    confirm: bool,
) -> Result<crate::bus::ChangeSet, Vec<Issue>> {
    if !confirm {
        return Err(vec![Issue::new(
            "pack_needs_confirmation",
            "برای وارد کردن پک اول پیش‌نمایش رو ببین و تأیید صریح بزن؛ پروژهٔ فعلی جایگزین می‌شه (با Ctrl+Z برمی‌گرده).",
        )]);
    }
    let preview = preview_pack(bus.ir(), pack);
    if !preview.valid {
        let mut issues = preview.issues;
        if issues.is_empty() {
            issues.push(Issue::new("pack_invalid", "پک معتبر نیست."));
        }
        return Err(issues);
    }
    let Some(ir) = preview.migrated_ir else {
        return Err(vec![Issue::new(
            "pack_payload_invalid",
            "دادهٔ پک قابل استفاده نیست.",
        )]);
    };
    bus.execute(Transaction::human(
        format!("وارد کردن پک «{}»", preview.title_fa),
        vec![Command::ReplaceProject { ir: Box::new(ir) }],
    ))
}

/// Parses a PackFile from JSON text (bounded).
pub fn parse_pack(text: &str) -> Result<PackFile, Vec<Issue>> {
    if text.len() > PACK_MAX_BYTES * 2 {
        return Err(vec![Issue::new(
            "pack_too_large",
            "فایل پک بیش از حد بزرگه؛ فقط پک‌های JSON سبک IR قبول می‌شن.",
        )]);
    }
    serde_json::from_str::<PackFile>(text).map_err(|e| {
        vec![Issue::new(
            "pack_format_invalid",
            format!("فایل پک خوانده نشد؛ باید JSON با فرمت sanforge-pack/v1 باشه ({e})."),
        )]
    })
}

/// Convenience: canonical JSON of an IR (used by tests/UI checks).
pub fn canonical_ir_json(ir: &Ir) -> String {
    canonical_value(ir)
        .map(|v| serde_json::to_string(&v).unwrap_or_default())
        .unwrap_or_default()
}
