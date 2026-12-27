//! In-tool AI agent safety core (stages 28–31).
//!
//! The agent mutates the project only through the same typed Command Bus as a
//! human. Destructive/broad changes become pending proposals that require
//! explicit approval; every tool call is audited; the API key lives only in an
//! injected OS keyring backend and is never logged or serialized.

use crate::bus::{Actor, CommandBus, HistoryEntry, Transaction};
use crate::ir::{Ir, Issue};
use crate::systems::ExtensionRef;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::process::{Command as ProcCommand, Stdio};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

pub const ALLOWED_EXTENSION_CAPABILITIES: &[&str] = &[
    "command.propose",
    "template.apply",
    "scene.inspect",
    "catalog.search",
];

/// Denied plugin capabilities (sandbox never grants these — even when declared
/// and approved, plugins cannot read the GTA folder, keys, filesystem, shell or
/// network). Kept separate from the safe declarative capability whitelist.
pub const DENIED_EXTENSION_CAPABILITIES: &[&str] = &[
    "gta.read",
    "gta.write",
    "keyring.read",
    "keyring.write",
    "network.request",
    "fs.read",
    "fs.write",
    "shell.exec",
    "process.spawn",
    "http.request",
    "key.read",
];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ExtensionPermissionInfo {
    pub id: String,
    pub label_fa: String,
    pub label_en: String,
    pub description_fa: String,
    pub description_en: String,
    pub allowed: bool,
    pub approval_required: bool,
    pub risk: String,
}

/// Permission catalog shown in the Plugin Manager UI (stage 75). Every plugin
/// must declare its permissions in `capabilities`; safe ones require explicit
/// user approval, sensitive ones (GTA folder, keyring, network, shell, fs) are
/// always blocked by the sandbox.
type PermissionRow = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    bool,
    bool,
    &'static str,
);

pub fn extension_permission_catalog() -> Vec<ExtensionPermissionInfo> {
    let rows: &[PermissionRow] = &[
        (
            "command.propose",
            "اعمال دستور تایپ‌شده",
            "Apply typed commands",
            "فقط دستورهای تایپ‌شدهٔ SanForge روی پروژه اجرا می‌شه؛ حذف و تغییر گسترده ممنوعه.",
            "Only typed SanForge commands are applied to the project; deletes and broad edits are blocked.",
            true,
            true,
            "safe",
        ),
        (
            "template.apply",
            "اعمال قالب آماده",
            "Apply ready template",
            "قالب‌های آمادهٔ خود SanForge رو با تأیید تو روی پروژه اعمال می‌کنه.",
            "Applies SanForge's built-in templates to the project with your approval.",
            true,
            true,
            "safe",
        ),
        (
            "scene.inspect",
            "خواندن خلاصهٔ صحنه",
            "Inspect scene summary",
            "فقط خلاصهٔ صحنه و آمار پروژه رو می‌خونه؛ چیزی رو تغییر نمی‌ده.",
            "Reads only the scene summary and project stats; changes nothing.",
            true,
            true,
            "safe",
        ),
        (
            "catalog.search",
            "جست‌وجو در کاتالوگ",
            "Search catalog",
            "فقط توی کاتالوگ عمومی آبجکت/ماشین جست‌وجو می‌کنه.",
            "Searches only the public object/vehicle catalog.",
            true,
            true,
            "safe",
        ),
        (
            "gta.read",
            "خواندن پوشهٔ GTA",
            "Read GTA folder",
            "پلاگین‌ها هیچ‌وقت به پوشهٔ GTA دسترسی ندارند؛ این قابلیت مسدوده.",
            "Plugins never get access to the GTA folder; this capability is blocked.",
            false,
            true,
            "blocked",
        ),
        (
            "gta.write",
            "نوشتن در پوشهٔ GTA",
            "Write GTA folder",
            "پوشهٔ GTA همیشه فقط‌خواندنیه؛ نوشتن از طرف پلاگین مسدوده.",
            "The GTA folder is always read-only; plugin writes are blocked.",
            false,
            true,
            "blocked",
        ),
        (
            "keyring.read",
            "خواندن کلید API",
            "Read API key",
            "کلید API فقط در کی‌رینگ سیستم می‌مونه و هیچ پلاگینی بهش دسترسی نداره.",
            "API keys stay in the OS keyring only; no plugin can read them.",
            false,
            true,
            "blocked",
        ),
        (
            "keyring.write",
            "نوشتن کلید API",
            "Write API key",
            "پلاگین اجازهٔ تغییر کلید API رو نداره.",
            "Plugins cannot change API keys.",
            false,
            true,
            "blocked",
        ),
        (
            "network.request",
            "ارتباط شبکه",
            "Network request",
            "پلاگین‌ها به شبکه وصل نمی‌شن؛ نه دانلود نه ارسال.",
            "Plugins never touch the network; no downloads or uploads.",
            false,
            true,
            "blocked",
        ),
        (
            "fs.read",
            "خواندن فایل",
            "Read files",
            "خواندن آزاد فایل‌های سیستم برای پلاگین‌ها مسدوده.",
            "Free filesystem reads are blocked for plugins.",
            false,
            true,
            "blocked",
        ),
        (
            "fs.write",
            "نوشتن فایل",
            "Write files",
            "نوشتن فایل روی سیستم از طرف پلاگین مسدوده.",
            "Filesystem writes by plugins are blocked.",
            false,
            true,
            "blocked",
        ),
        (
            "shell.exec",
            "اجرای دستور سیستمی",
            "Run shell command",
            "اجرای کد یا دستور سیستمی داخل پلاگین ممنوعه.",
            "Running code or shell commands inside a plugin is forbidden.",
            false,
            true,
            "blocked",
        ),
        (
            "process.spawn",
            "اجرای پردازش",
            "Spawn process",
            "پلاگین نمی‌تونه پردازش جدیدی راه بندازه.",
            "Plugins cannot spawn processes.",
            false,
            true,
            "blocked",
        ),
        (
            "http.request",
            "درخواست HTTP",
            "HTTP request",
            "درخواست HTTP از طرف پلاگین مسدوده.",
            "HTTP requests by plugins are blocked.",
            false,
            true,
            "blocked",
        ),
        (
            "key.read",
            "خواندن کلید",
            "Read key",
            "دسترسی به کلیدها مسدوده.",
            "Key access is blocked.",
            false,
            true,
            "blocked",
        ),
    ];
    rows.iter()
        .map(
            |(id, lf, le, df, de, allowed, approval, risk)| ExtensionPermissionInfo {
                id: (*id).to_string(),
                label_fa: (*lf).to_string(),
                label_en: (*le).to_string(),
                description_fa: (*df).to_string(),
                description_en: (*de).to_string(),
                allowed: *allowed,
                approval_required: *approval,
                risk: (*risk).to_string(),
            },
        )
        .collect()
}

/// Permission rows for one plugin: declared capabilities plus allowed/risk.
pub fn extension_declared_permissions(ext: &ExtensionRef) -> Vec<Value> {
    let catalog = extension_permission_catalog();
    ext.capabilities
        .iter()
        .map(|cap| {
            if let Some(info) = catalog.iter().find(|p| &p.id == cap) {
                json!({
                    "id": info.id,
                    "label_fa": info.label_fa,
                    "label_en": info.label_en,
                    "description_fa": info.description_fa,
                    "description_en": info.description_en,
                    "allowed": info.allowed,
                    "approval_required": info.approval_required,
                    "risk": info.risk,
                    "declared": true,
                })
            } else {
                json!({
                    "id": cap,
                    "label_fa": cap,
                    "label_en": cap,
                    "description_fa": "قابلیت ناشناخته؛ سندباکس اجازه‌ش نمی‌ده.",
                    "description_en": "Unknown capability; the sandbox denies it.",
                    "allowed": false,
                    "approval_required": true,
                    "risk": "blocked",
                    "declared": true,
                })
            }
        })
        .collect()
}

pub const ALLOWED_TOOLS: &[&str] = &[
    "plan.create",
    "scene.view",
    "project.query",
    "command.propose",
    "code.read",
    "code.propose",
    "validate.run",
    "export.compile",
    "server.boot",
    "server.stop",
    "server.log",
    "export.test",
    "template.propose",
    "catalog.search",
];

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

// ---------------------------------------------------------------------------
// Key storage: OS keyring only (injected in tests via MemoryKeyStore)
// ---------------------------------------------------------------------------

pub trait KeyStore: Send + Sync {
    fn set(&self, provider: &str, key: &str) -> Result<(), String>;
    fn get(&self, provider: &str) -> Result<Option<String>, String>;
    fn delete(&self, provider: &str) -> Result<(), String>;
}

#[derive(Default)]
pub struct MemoryKeyStore {
    keys: Mutex<HashMap<String, String>>,
}

impl KeyStore for MemoryKeyStore {
    fn set(&self, provider: &str, key: &str) -> Result<(), String> {
        if key.trim().is_empty() {
            return Err("کلید API خالیه.".into());
        }
        self.keys
            .lock()
            .unwrap()
            .insert(provider.to_string(), key.to_string());
        Ok(())
    }
    fn get(&self, provider: &str) -> Result<Option<String>, String> {
        Ok(self.keys.lock().unwrap().get(provider).cloned())
    }
    fn delete(&self, provider: &str) -> Result<(), String> {
        self.keys.lock().unwrap().remove(provider);
        Ok(())
    }
}

/// Real OS keyring backend: Linux `secret-tool` (libsecret), macOS `security`.
/// The key is passed via stdin/arguments only to the keyring tool, never logged.
#[derive(Default)]
pub struct SystemKeyStore;

fn keyring_tool_available(tool: &str) -> bool {
    ProcCommand::new("sh")
        .arg("-c")
        .arg(format!("command -v {tool} >/dev/null 2>&1"))
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

impl KeyStore for SystemKeyStore {
    fn set(&self, provider: &str, key: &str) -> Result<(), String> {
        if key.trim().is_empty() {
            return Err("کلید API خالیه.".into());
        }
        if cfg!(target_os = "macos") && keyring_tool_available("security") {
            let status = ProcCommand::new("security")
                .args([
                    "add-generic-password",
                    "-U",
                    "-a",
                    "sanforge",
                    "-s",
                    provider,
                    "-w",
                    key,
                ])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .map_err(|e| format!("ذخیره در کی‌چین سیستم نشد: {e}"))?;
            return if status.success() {
                Ok(())
            } else {
                Err("ذخیره در کی‌چین سیستم انجام نشد.".into())
            };
        }
        if keyring_tool_available("secret-tool") {
            let mut child = ProcCommand::new("secret-tool")
                .args([
                    "store",
                    "--label",
                    "SanForge AI key",
                    "service",
                    "sanforge",
                    "account",
                    provider,
                ])
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|e| format!("اجرای کی‌چین سیستم نشد: {e}"))?;
            if let Some(mut stdin) = child.stdin.take() {
                use std::io::Write;
                stdin
                    .write_all(key.as_bytes())
                    .map_err(|e| format!("نوشتن کلید در کی‌چین نشد: {e}"))?;
            }
            let status = child
                .wait()
                .map_err(|e| format!("انتظار برای کی‌چین نشد: {e}"))?;
            if status.success() {
                return Ok(());
            }
            return Err("کی‌چین سیستم کلید رو قبول نکرد.".into());
        }
        Err(
            "کی‌چین سیستم پیدا نشد (روی لینوکس secret-tool از libsecret نصب کن). کلید فقط توی کی‌چین سیستم نگه داشته می‌شه."
                .into(),
        )
    }

    fn get(&self, provider: &str) -> Result<Option<String>, String> {
        if cfg!(target_os = "macos") && keyring_tool_available("security") {
            let out = ProcCommand::new("security")
                .args([
                    "find-generic-password",
                    "-a",
                    "sanforge",
                    "-s",
                    provider,
                    "-w",
                ])
                .output()
                .map_err(|e| format!("خواندن از کی‌چین سیستم نشد: {e}"))?;
            if out.status.success() {
                let key = String::from_utf8_lossy(&out.stdout).trim().to_string();
                return Ok(if key.is_empty() { None } else { Some(key) });
            }
            return Ok(None);
        }
        if keyring_tool_available("secret-tool") {
            let out = ProcCommand::new("secret-tool")
                .args(["lookup", "service", "sanforge", "account", provider])
                .output()
                .map_err(|e| format!("خواندن از کی‌چین سیستم نشد: {e}"))?;
            if out.status.success() {
                let key = String::from_utf8_lossy(&out.stdout).trim().to_string();
                return Ok(if key.is_empty() { None } else { Some(key) });
            }
            return Ok(None);
        }
        Err("کی‌چین سیستم پیدا نشد.".into())
    }

    fn delete(&self, provider: &str) -> Result<(), String> {
        if cfg!(target_os = "macos") && keyring_tool_available("security") {
            let _ = ProcCommand::new("security")
                .args(["delete-generic-password", "-a", "sanforge", "-s", provider])
                .output();
            return Ok(());
        }
        if keyring_tool_available("secret-tool") {
            let _ = ProcCommand::new("secret-tool")
                .args(["clear", "service", "sanforge", "account", provider])
                .output();
            return Ok(());
        }
        Err("کی‌چین سیستم پیدا نشد.".into())
    }
}

/// Removes any accidental secret from strings before logging/returning.
pub fn redact_secret(text: &str, secret: &str) -> String {
    if secret.is_empty() {
        return text.to_string();
    }
    text.replace(secret, "***")
}

/// Extra scrub for audit export: the known secret plus common key-looking
/// tokens (`sk-…`, `ghp_…`, `AKIA…`, `Bearer …`) become `***`.
pub fn scrub_audit_text(text: &str, secret: Option<&str>) -> String {
    let mut out = secret
        .filter(|s| !s.is_empty())
        .map(|s| text.replace(s, "***"))
        .unwrap_or_else(|| text.to_string());
    if out.contains("Bearer ") {
        let mut rebuilt = String::new();
        for (idx, part) in out.split("Bearer ").enumerate() {
            if idx > 0 {
                rebuilt.push_str("Bearer ");
                let mut chars = part.char_indices();
                let mut end = part.len();
                for (i, c) in chars.by_ref() {
                    if c.is_whitespace() || c == '"' || c == '\\' || c == ',' {
                        end = i;
                        break;
                    }
                }
                rebuilt.push_str("***");
                rebuilt.push_str(&part[end..]);
            } else {
                rebuilt.push_str(part);
            }
        }
        out = rebuilt;
    }
    let mut rebuilt = String::new();
    for token in out.split_inclusive(|c: char| {
        c.is_whitespace() || c == '"' || c == ',' || c == '<' || c == '>'
    }) {
        let core = token.trim_end_matches(|c: char| {
            c.is_whitespace() || c == '"' || c == ',' || c == '<' || c == '>'
        });
        let prefix = core.get(..3).unwrap_or(core);
        let looks_key = prefix == "sk-" || prefix == "ghp" || prefix == "AKI";
        if looks_key && core.len() >= 8 {
            rebuilt.push_str("***");
            rebuilt.push_str(&token[core.len()..]);
        } else {
            rebuilt.push_str(token);
        }
    }
    rebuilt
}

/// Vision QA feedback loop message: fresh canvas screenshot + question.
pub fn vision_qa_message(screenshot: &str, question: &str) -> AiMessage {
    let mut msg = AiMessage::user(question);
    if !screenshot.trim().is_empty() {
        msg.images.push(screenshot.to_string());
    }
    msg
}

// ---------------------------------------------------------------------------
// Provider abstraction (OpenAI-compatible shape) + user provider profiles
// ---------------------------------------------------------------------------

/// User API provider profile (facts only, no secrets — keys stay in OS keyring
/// under the `provider` account name). Built-ins are editable starter points;
/// users can save their own endpoints/models/prices.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct ProviderProfile {
    pub id: String,
    pub name_fa: String,
    pub provider: String,
    pub base_url: String,
    pub model: String,
    pub vision_enabled: bool,
    pub input_price_per_million: f64,
    pub output_price_per_million: f64,
    #[serde(default)]
    pub builtin: bool,
    #[serde(default)]
    pub note_fa: String,
}

impl Default for ProviderProfile {
    fn default() -> Self {
        Self {
            id: String::new(),
            name_fa: String::new(),
            provider: "openai-compatible".into(),
            base_url: "https://api.openai.com/v1".into(),
            model: "gpt-4o-mini".into(),
            vision_enabled: true,
            input_price_per_million: 0.15,
            output_price_per_million: 0.60,
            builtin: false,
            note_fa: String::new(),
        }
    }
}

pub fn default_provider_profiles() -> Vec<ProviderProfile> {
    vec![
        ProviderProfile {
            id: "builtin-openai".into(),
            name_fa: "OpenAI سازگار".into(),
            provider: "openai-compatible".into(),
            base_url: "https://api.openai.com/v1".into(),
            model: "gpt-4o-mini".into(),
            vision_enabled: true,
            input_price_per_million: 0.15,
            output_price_per_million: 0.60,
            builtin: true,
            note_fa: "پایهٔ OpenAI؛ مدل و قیمت‌ها رو می‌تونی عوض کنی.".into(),
        },
        ProviderProfile {
            id: "builtin-openrouter".into(),
            name_fa: "OpenRouter".into(),
            provider: "openrouter".into(),
            base_url: "https://openrouter.ai/api/v1".into(),
            model: "openai/gpt-4o-mini".into(),
            vision_enabled: true,
            input_price_per_million: 0.15,
            output_price_per_million: 0.60,
            builtin: true,
            note_fa: "آدرس سازگار OpenAI؛ کلید جدا توی کی‌چین برای openrouter.".into(),
        },
        ProviderProfile {
            id: "builtin-local".into(),
            name_fa: "مدل محلی (Ollama/سازگار)".into(),
            provider: "local".into(),
            base_url: "http://127.0.0.1:11434/v1".into(),
            model: "llama3.1".into(),
            vision_enabled: false,
            input_price_per_million: 0.0,
            output_price_per_million: 0.0,
            builtin: true,
            note_fa: "روی سیستم خودت؛ معمولاً کلید لازم نداره (یک مقدار موقت بذار).".into(),
        },
    ]
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct AiSettings {
    pub provider: String,
    pub base_url: String,
    pub model: String,
    pub cost_cap_usd: f64,
    pub max_tool_rounds: u8,
    pub vision_enabled: bool,
    pub input_price_per_million: f64,
    pub output_price_per_million: f64,
    #[serde(default = "default_provider_profiles")]
    pub profiles: Vec<ProviderProfile>,
    #[serde(default)]
    pub active_profile_id: Option<String>,
}

impl Default for AiSettings {
    fn default() -> Self {
        Self {
            provider: "openai-compatible".into(),
            base_url: "https://api.openai.com/v1".into(),
            model: "gpt-4o-mini".into(),
            cost_cap_usd: 0.50,
            max_tool_rounds: 6,
            vision_enabled: true,
            input_price_per_million: 0.15,
            output_price_per_million: 0.60,
            profiles: default_provider_profiles(),
            active_profile_id: None,
        }
    }
}

pub fn validate_profile(profile: &ProviderProfile) -> Vec<Issue> {
    let mut issues = Vec::new();
    if profile.id.trim().is_empty() {
        issues.push(Issue::new("profile_id_empty", "شناسهٔ پروفایل خالیه."));
    }
    if profile.name_fa.trim().is_empty() {
        issues.push(Issue::new(
            "profile_name_empty",
            "اسم پروفایل نمی‌تونه خالی باشه.",
        ));
    }
    if !(profile.base_url.starts_with("http://") || profile.base_url.starts_with("https://")) {
        issues.push(Issue::new(
            "profile_url_invalid",
            "آدرس سرویس باید با http:// یا https:// شروع بشه.",
        ));
    }
    if profile.model.trim().is_empty() {
        issues.push(Issue::new("profile_model_empty", "اسم مدل پروفایل خالیه."));
    }
    if profile.provider.trim().is_empty() {
        issues.push(Issue::new(
            "profile_provider_empty",
            "نام سرویس برای کلید کی‌چین خالیه.",
        ));
    }
    if !profile.input_price_per_million.is_finite()
        || !profile.output_price_per_million.is_finite()
        || profile.input_price_per_million < 0.0
        || profile.output_price_per_million < 0.0
    {
        issues.push(Issue::new(
            "profile_price_invalid",
            "قیمت توکن‌ها باید عدد نامنفی باشه.",
        ));
    }
    issues
}

/// Saves a user profile (same id updates; otherwise new deterministic id from
/// name). Never allows overwriting built-ins (built-ins stay read-only).
pub fn upsert_profile(
    settings: &mut AiSettings,
    mut profile: ProviderProfile,
) -> Result<String, Vec<Issue>> {
    if profile.builtin {
        profile.builtin = false;
    }
    if profile.id.trim().is_empty() {
        let mut h: u128 = 0x6900;
        for b in profile.name_fa.trim().bytes() {
            h = h.wrapping_mul(131).wrapping_add(b as u128);
        }
        profile.id = format!("user-{:x}", h.max(1));
    }
    let issues = validate_profile(&profile);
    if !issues.is_empty() {
        return Err(issues);
    }
    if settings
        .profiles
        .iter()
        .any(|p| p.id == profile.id && p.builtin)
    {
        return Err(vec![Issue::new(
            "profile_builtin_readonly",
            "پروفایل‌های پیش‌فرض قابل تغییر نیستن؛ با اسم تازه ذخیره کن.",
        )]);
    }
    if let Some(existing) = settings.profiles.iter_mut().find(|p| p.id == profile.id) {
        *existing = profile;
    } else {
        settings.profiles.push(profile);
    }
    let id = settings
        .profiles
        .last()
        .map(|p| p.id.clone())
        .unwrap_or_default();
    Ok(id)
}

pub fn remove_profile(settings: &mut AiSettings, id: &str) -> Result<(), Vec<Issue>> {
    let Some(pos) = settings.profiles.iter().position(|p| p.id == id) else {
        return Err(vec![Issue::new(
            "profile_not_found",
            "این پروفایل پیدا نشد.",
        )]);
    };
    if settings.profiles[pos].builtin {
        return Err(vec![Issue::new(
            "profile_builtin_readonly",
            "پروفایل پیش‌فرض قابل حذف نیست.",
        )]);
    }
    settings.profiles.remove(pos);
    if settings.active_profile_id.as_deref() == Some(id) {
        settings.active_profile_id = None;
    }
    Ok(())
}

/// Applies a profile's provider/base URL/model/prices/vision to settings.
pub fn select_profile(settings: &mut AiSettings, id: &str) -> Result<(), Vec<Issue>> {
    let Some(profile) = settings.profiles.iter().find(|p| p.id == id).cloned() else {
        return Err(vec![Issue::new(
            "profile_not_found",
            "این پروفایل پیدا نشد.",
        )]);
    };
    let issues = validate_profile(&profile);
    if !issues.is_empty() {
        return Err(issues);
    }
    settings.provider = profile.provider;
    settings.base_url = profile.base_url;
    settings.model = profile.model;
    settings.vision_enabled = profile.vision_enabled;
    settings.input_price_per_million = profile.input_price_per_million;
    settings.output_price_per_million = profile.output_price_per_million;
    settings.active_profile_id = Some(profile.id);
    Ok(())
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct AiMessage {
    pub role: String,
    pub content: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub images: Vec<String>,
}

impl AiMessage {
    pub fn user(content: impl Into<String>) -> Self {
        Self {
            role: "user".into(),
            content: content.into(),
            images: vec![],
        }
    }
    pub fn system(content: impl Into<String>) -> Self {
        Self {
            role: "system".into(),
            content: content.into(),
            images: vec![],
        }
    }
    pub fn assistant(content: impl Into<String>) -> Self {
        Self {
            role: "assistant".into(),
            content: content.into(),
            images: vec![],
        }
    }
    pub fn tool(content: impl Into<String>) -> Self {
        Self {
            role: "tool".into(),
            content: content.into(),
            images: vec![],
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct AiUsage {
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
    pub cost_usd: f64,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct AiToolCall {
    pub id: String,
    pub name: String,
    pub arguments: Value,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ProviderReply {
    pub text: String,
    pub tool_calls: Vec<AiToolCall>,
    pub usage: AiUsage,
}

pub fn estimate_cost(settings: &AiSettings, prompt_tokens: u64, completion_tokens: u64) -> f64 {
    (prompt_tokens as f64 / 1_000_000.0) * settings.input_price_per_million
        + (completion_tokens as f64 / 1_000_000.0) * settings.output_price_per_million
}

/// Builds the OpenAI-compatible request body (also used by tests).
pub fn build_provider_body(
    settings: &AiSettings,
    messages: &[AiMessage],
    tools: &[Value],
) -> Value {
    let msgs: Vec<Value> = messages
        .iter()
        .map(|m| {
            if !m.images.is_empty() && settings.vision_enabled {
                let mut content = vec![json!({"type": "text", "text": m.content})];
                for img in &m.images {
                    content.push(json!({"type": "image_url", "image_url": {"url": img}}));
                }
                json!({"role": m.role, "content": content})
            } else {
                json!({"role": m.role, "content": m.content})
            }
        })
        .collect();
    let mut body = json!({
        "model": settings.model,
        "messages": msgs,
        "stream": false,
    });
    if !tools.is_empty() {
        body["tools"] = Value::Array(tools.to_vec());
    }
    body
}

/// Calls an OpenAI-compatible chat completions endpoint through curl. The API
/// key is passed through stdin config (never argv, never logged).
pub fn call_provider(
    settings: &AiSettings,
    api_key: &str,
    messages: &[AiMessage],
    tools: &[Value],
) -> Result<ProviderReply, String> {
    if api_key.trim().is_empty() {
        return Err("کلید API تنظیم نشده؛ اول کلیدت رو توی کی‌چین سیستم ذخیره کن.".into());
    }
    let body = build_provider_body(settings, messages, tools);
    let body_str = serde_json::to_string(&body).map_err(|e| format!("ساخت درخواست نشد: {e}"))?;
    let url = format!(
        "{}/chat/completions",
        settings.base_url.trim_end_matches('/')
    );
    let esc = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
    let config = format!(
        "url = \"{}\"\nrequest = \"POST\"\nheader = \"Content-Type: application/json\"\nheader = \"Authorization: Bearer {}\"\ndata-raw = \"{}\"\nsilent\nshow-error\nmax-time = 90\n",
        esc(&url),
        esc(api_key),
        esc(&body_str)
    );
    let mut child = ProcCommand::new("curl")
        .args(["-sS", "--config", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("ارسال درخواست به سرویس AI ممکن نشد: {e}"))?;
    {
        use std::io::Write;
        if let Some(mut stdin) = child.stdin.take() {
            stdin
                .write_all(config.as_bytes())
                .map_err(|e| format!("ارسال درخواست به سرویس AI ممکن نشد: {e}"))?;
        }
    }
    let out = child
        .wait_with_output()
        .map_err(|e| format!("پاسخ سرویس AI خونده نشد: {e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    if !out.status.success() {
        let msg = redact_secret(
            &format!(
                "سرویس AI خطا داد: {}",
                stderr.trim().chars().take(300).collect::<String>()
            ),
            api_key,
        );
        return Err(msg);
    }
    parse_provider_response(&stdout, settings)
}

/// Parses both OpenAI tool_calls and our simple JSON fallback shape.
pub fn parse_provider_response(raw: &str, settings: &AiSettings) -> Result<ProviderReply, String> {
    let value: Value =
        serde_json::from_str(raw).map_err(|e| format!("پاسخ سرویس AI معتبر نبود: {e}"))?;
    if let Some(err) = value.get("error") {
        let msg = err
            .get("message")
            .and_then(|m| m.as_str())
            .unwrap_or("خطای نامشخص از سرویس AI");
        return Err(format!("سرویس AI خطا داد: {msg}"));
    }
    let choice = value
        .get("choices")
        .and_then(|c| c.get(0))
        .ok_or("پاسخ سرویس AI گزینه‌ای نداشت.")?;
    let message = choice.get("message").cloned().unwrap_or_else(|| json!({}));
    let text = message
        .get("content")
        .and_then(|c| c.as_str())
        .unwrap_or("")
        .to_string();
    let mut tool_calls = Vec::new();
    if let Some(calls) = message.get("tool_calls").and_then(|v| v.as_array()) {
        for call in calls {
            let id = call
                .get("id")
                .and_then(|v| v.as_str())
                .unwrap_or("call")
                .to_string();
            let name = call
                .get("function")
                .and_then(|f| f.get("name"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let raw_args = call
                .get("function")
                .and_then(|f| f.get("arguments"))
                .and_then(|v| v.as_str())
                .unwrap_or("{}");
            let arguments = serde_json::from_str::<Value>(raw_args).unwrap_or_else(|_| json!({}));
            tool_calls.push(AiToolCall {
                id,
                name,
                arguments,
            });
        }
    }
    let usage_val = value.get("usage").cloned().unwrap_or_else(|| json!({}));
    let prompt_tokens = usage_val
        .get("prompt_tokens")
        .and_then(|v| v.as_u64())
        .unwrap_or_else(|| (raw.len() as u64 / 4).max(1));
    let completion_tokens = usage_val
        .get("completion_tokens")
        .and_then(|v| v.as_u64())
        .unwrap_or_else(|| (text.len() as u64 / 4).max(1));
    let usage = AiUsage {
        prompt_tokens,
        completion_tokens,
        cost_usd: estimate_cost(settings, prompt_tokens, completion_tokens),
    };
    Ok(ProviderReply {
        text,
        tool_calls,
        usage,
    })
}

// ---------------------------------------------------------------------------
// Session: proposals, destructive previews, audit, cost cap, stop
// ---------------------------------------------------------------------------

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ProposalStatus {
    Pending,
    Approved,
    Rejected,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ProposedChange {
    pub id: Uuid,
    pub label_fa: String,
    pub transaction: Transaction,
    pub preview_fa: Vec<String>,
    #[serde(default)]
    pub diff_fa: Vec<String>,
    pub destructive: bool,
    pub status: ProposalStatus,
    pub ts_ms: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct AuditEntry {
    pub ts_ms: u64,
    pub actor: String,
    pub tool: String,
    pub summary_fa: String,
    pub tx_id: Option<Uuid>,
    pub cost_usd: f64,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum ApplyOutcome {
    Applied {
        tx_id: Uuid,
        affected: Vec<Uuid>,
        label_fa: String,
    },
    Proposed {
        proposal_id: Uuid,
        preview_fa: Vec<String>,
    },
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum PlanStepStatus {
    Pending,
    Active,
    WaitingApproval,
    Done,
    Skipped,
    Failed,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct PlanStep {
    pub id: Uuid,
    pub label_fa: String,
    #[serde(default)]
    pub tool: String,
    pub status: PlanStepStatus,
    #[serde(default)]
    pub tx_ids: Vec<Uuid>,
    #[serde(default)]
    pub proposal_id: Option<Uuid>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum PlanStatus {
    Active,
    WaitingApproval,
    Completed,
    Stopped,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct AiPlan {
    pub id: Uuid,
    pub title_fa: String,
    pub steps: Vec<PlanStep>,
    pub status: PlanStatus,
    pub created_ts_ms: u64,
    #[serde(default)]
    pub undone: bool,
}

/// Stage 68: stored continuation when the user stops the agent mid-task.
/// Kept out of serialized API state (`resumable` boolean is exposed instead).
#[derive(Clone, Debug)]
pub struct ResumeState {
    pub messages: Vec<AiMessage>,
    pub rounds_left: u32,
    pub plan_id: Option<Uuid>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct AiSession {
    pub settings: AiSettings,
    pub usage_usd: f64,
    pub stopped: bool,
    pub proposals: Vec<ProposedChange>,
    pub audit: Vec<AuditEntry>,
    pub last_boot_fa: Option<String>,
    #[serde(default)]
    pub last_boot_log: Vec<String>,
    #[serde(default)]
    pub plan: Option<AiPlan>,
    #[serde(default)]
    pub prompt_tokens: u64,
    #[serde(default)]
    pub completion_tokens: u64,
    #[serde(default)]
    pub provider_calls: u32,
    #[serde(skip)]
    pub resume: Option<ResumeState>,
}

impl Default for AiSession {
    fn default() -> Self {
        Self {
            settings: AiSettings::default(),
            usage_usd: 0.0,
            stopped: false,
            proposals: Vec::new(),
            audit: Vec::new(),
            last_boot_fa: None,
            last_boot_log: Vec::new(),
            plan: None,
            prompt_tokens: 0,
            completion_tokens: 0,
            provider_calls: 0,
            resume: None,
        }
    }
}

impl AiSession {
    pub fn add_usage(&mut self, cost_usd: f64) -> Result<(), String> {
        self.usage_usd += cost_usd.max(0.0);
        if self.usage_usd > self.settings.cost_cap_usd {
            self.stopped = true;
            return Err(format!(
                "سقف هزینهٔ این سشن ({:.2} دلار) پر شد و ایجنت متوقف شد.",
                self.settings.cost_cap_usd
            ));
        }
        Ok(())
    }

    /// Stage 69: records real token usage + cost for a provider call.
    pub fn record_provider_usage(&mut self, usage: &AiUsage) -> Result<(), String> {
        self.prompt_tokens = self.prompt_tokens.saturating_add(usage.prompt_tokens);
        self.completion_tokens = self
            .completion_tokens
            .saturating_add(usage.completion_tokens);
        self.provider_calls = self.provider_calls.saturating_add(1);
        self.add_usage(usage.cost_usd)
    }

    /// Percentage of the per-session cost cap used (0..=100+).
    pub fn cap_percent(&self) -> f64 {
        if self.settings.cost_cap_usd <= 0.0 {
            return 0.0;
        }
        (self.usage_usd / self.settings.cost_cap_usd) * 100.0
    }

    /// Human Persian cap warning when ≥80% used, or hard message when over.
    pub fn cap_warning_fa(&self) -> Option<String> {
        let pct = self.cap_percent();
        if self.usage_usd > self.settings.cost_cap_usd {
            Some(format!(
                "سقف هزینهٔ این سشن ({:.2} دلار) پر شد و ایجنت متوقف شد.",
                self.settings.cost_cap_usd
            ))
        } else if pct >= 80.0 {
            Some(format!(
                "هشدار: {:.0}٪ سقف هزینهٔ این سشن استفاده شده؛ حواست به مصرف باشه.",
                pct.min(100.0)
            ))
        } else {
            None
        }
    }

    /// Full audit log export (JSON) with secret/key-like tokens redacted.
    pub fn export_audit_json(&self, secret: Option<&str>) -> String {
        let value = json!({
            "schema": "sanforge-ai-audit/v1",
            "exported_at_ms": now_ms(),
            "version": crate::SANFORGE_VERSION,
            "note_fa": "این گزارش کامل کارهای ایجنت روی همین سشن است؛ کلید API هیچ‌وقت داخلش نیست و متن‌ها از کلید پاک‌سازی می‌شن.",
            "usage": {
                "usage_usd": self.usage_usd,
                "cost_cap_usd": self.settings.cost_cap_usd,
                "cap_percent": (self.cap_percent() * 100.0).round() / 100.0,
                "prompt_tokens": self.prompt_tokens,
                "completion_tokens": self.completion_tokens,
                "provider_calls": self.provider_calls,
                "stopped": self.stopped,
            },
            "settings": {
                "provider": self.settings.provider,
                "base_url": self.settings.base_url,
                "model": self.settings.model,
                "cost_cap_usd": self.settings.cost_cap_usd,
                "max_tool_rounds": self.settings.max_tool_rounds,
                "vision_enabled": self.settings.vision_enabled,
                "input_price_per_million": self.settings.input_price_per_million,
                "output_price_per_million": self.settings.output_price_per_million,
                "active_profile_id": self.settings.active_profile_id,
                "profiles": self.settings.profiles.iter().map(|p| json!({
                    "id": p.id, "name_fa": p.name_fa, "provider": p.provider,
                    "base_url": p.base_url, "model": p.model, "builtin": p.builtin,
                })).collect::<Vec<_>>(),
            },
            "plan": self.plan,
            "pending_proposals": self.pending().iter().map(|p| json!({
                "id": p.id, "label_fa": p.label_fa, "destructive": p.destructive,
                "preview_fa": p.preview_fa, "diff_fa": p.diff_fa,
            })).collect::<Vec<_>>(),
            "audit": self.audit,
        });
        let raw = serde_json::to_string_pretty(&value).unwrap_or_else(|_| "{}".into());
        scrub_audit_text(&raw, secret)
    }

    /// Full audit log export (Markdown) with redaction applied.
    pub fn export_audit_markdown(&self, secret: Option<&str>) -> String {
        let mut out = String::new();
        out.push_str("# لاگ کامل کارهای ایجنت SanForge\n\n");
        out.push_str(&format!(
            "- مصرف: ${:.4} از سقف ${:.2} ({}٪)\n- توکن ورودی: {}\n- توکن خروجی: {}\n- درخواست‌های سرویس: {}\n- وضعیت: {}\n\n",
            self.usage_usd,
            self.settings.cost_cap_usd,
            self.cap_percent().round(),
            self.prompt_tokens,
            self.completion_tokens,
            self.provider_calls,
            if self.stopped { "متوقف" } else { "آماده" },
        ));
        if let Some(plan) = &self.plan {
            out.push_str(&format!(
                "## برنامهٔ «{}» — {:?}\n",
                plan.title_fa, plan.status
            ));
            for s in &plan.steps {
                out.push_str(&format!("- [{:?}] {} ({})\n", s.status, s.label_fa, s.tool));
            }
            out.push('\n');
        }
        out.push_str("## رویدادها\n\n");
        for a in &self.audit {
            out.push_str(&format!(
                "- `{}` — {} `{}` — {} (${:.4})\n",
                a.ts_ms, a.tool, a.actor, a.summary_fa, a.cost_usd
            ));
        }
        out.push_str("\n> کلید API هیچ‌وقت در این گزارش ذخیره نمی‌شه؛ متن‌ها از کلید پاک‌سازی شدن.\n");
        scrub_audit_text(&out, secret)
    }

    pub fn audit(&mut self, tool: &str, summary_fa: &str, tx_id: Option<Uuid>, cost_usd: f64) {
        self.audit.push(AuditEntry {
            ts_ms: now_ms(),
            actor: "ai".into(),
            tool: tool.to_string(),
            summary_fa: summary_fa.to_string(),
            tx_id,
            cost_usd,
        });
    }

    pub fn pending(&self) -> Vec<&ProposedChange> {
        self.proposals
            .iter()
            .filter(|p| p.status == ProposalStatus::Pending)
            .collect()
    }
}

/// True when a transaction deletes, overwrites user code, or is broad.
pub fn is_destructive(tx: &Transaction, ir: &Ir) -> bool {
    if tx.commands.len() > 8 {
        return true;
    }
    let mut affected_existing = 0usize;
    for cmd in &tx.commands {
        let name = serde_json::to_value(cmd)
            .ok()
            .and_then(|v| v.get("type").and_then(|t| t.as_str()).map(str::to_string))
            .unwrap_or_default();
        if name.contains("delete")
            || name == "remove_node"
            || name == "restore_node"
            || name == "replace_project"
        {
            return true;
        }
        if name == "code_fragment_set" {
            if let Some(id) = serde_json::to_value(cmd).ok().and_then(|v| {
                v.pointer("/fragment/id")
                    .and_then(|x| x.as_str())
                    .and_then(|s| Uuid::parse_str(s).ok())
            }) {
                if ir
                    .systems
                    .code_fragments
                    .iter()
                    .any(|f| f.id == id && !f.code.trim().is_empty())
                {
                    return true;
                }
            }
        }
        for id in cmd.affected() {
            if ir.nodes.contains_key(&id) {
                affected_existing += 1;
            }
        }
    }
    affected_existing > 5
}

pub fn preview_transaction(ir: &Ir, tx: &Transaction) -> Vec<String> {
    let mut lines = vec![format!("تراکنش: {}", tx.label_fa)];
    let mut affected = Vec::new();
    for cmd in &tx.commands {
        lines.push(format!("• {}", cmd.label_fa()));
        affected.extend(cmd.affected());
    }
    affected.sort();
    affected.dedup();
    for id in affected {
        if let Some(node) = ir.get(id) {
            lines.push(format!("  - «{}» ({})", node.name, node.node.kind_name()));
        }
    }
    lines
}

/// Stage 68: per-transaction diff preview (before -> after) computed by
/// simulating the transaction on a clone of the IR through the Command Bus.
/// Never mutates the real project/bus.
pub fn diff_preview(ir: &Ir, tx: &Transaction) -> Vec<String> {
    let mut lines = Vec::new();
    let mut tmp = CommandBus::new(ir.clone());
    match tmp.execute(tx.clone()) {
        Ok(_) => {
            let after = tmp.ir();
            let d = crate::diff::diff_ir(ir, after);
            for e in &d.added {
                if let Some(n) = Uuid::parse_str(&e.id).ok().and_then(|id| after.get(id)) {
                    let p = n.node.position();
                    lines.push(format!(
                        "+ افزوده شد: «{}» ({}) @ ({:.1}، {:.1}، {:.1})",
                        n.name, e.kind, p.x, p.y, p.z
                    ));
                } else {
                    lines.push(format!("+ {}", e.summary_fa));
                }
            }
            for e in &d.removed {
                lines.push(format!("− {}", e.summary_fa));
            }
            for e in &d.changed {
                let parsed = Uuid::parse_str(&e.id).ok();
                let old = parsed.and_then(|id| ir.get(id));
                let new = parsed.and_then(|id| after.get(id));
                match (old, new) {
                    (Some(o), Some(n)) => {
                        if o.name != n.name {
                            lines.push(format!("~ نام: «{}» → «{}»", o.name, n.name));
                        }
                        let op = o.node.position();
                        let np = n.node.position();
                        if op != np {
                            lines.push(format!(
                                "~ «{}»: موقعیت ({:.1}، {:.1}، {:.1}) → ({:.1}، {:.1}، {:.1})",
                                n.name, op.x, op.y, op.z, np.x, np.y, np.z
                            ));
                        }
                        if o.node.rotation() != n.node.rotation() {
                            lines.push(format!("~ «{}»: چرخش عوض شد", n.name));
                        }
                        if o.name == n.name && op == np && o.node.rotation() == n.node.rotation() {
                            lines.push(format!("~ {}", e.summary_fa));
                        }
                    }
                    _ => lines.push(format!("~ {}", e.summary_fa)),
                }
            }
            if d.systems_changed {
                lines.push("~ بخش‌های سیستم‌ها (شغل/فروشگاه/دیالوگ/…) تغییر کرد".into());
            }
            if d.meta_changed {
                lines.push("~ اطلاعات پروژه (اسم/هدف/دیتابیس) تغییر کرد".into());
            }
            if lines.is_empty() {
                lines.push(format!("بدون تغییر محسوس: {}", tx.label_fa));
            }
        }
        Err(issues) => {
            lines.push(format!(
                "— تراکنش نامعتبر: {}",
                issues
                    .first()
                    .map(|i| i.message_fa.clone())
                    .unwrap_or_else(|| "دستورها معتبر نیستن.".into())
            ));
            for cmd in &tx.commands {
                lines.push(format!("• {}", cmd.label_fa()));
            }
        }
    }
    lines
}

/// Stage 68: starts a visible plan checklist before the agent acts.
pub fn create_plan(
    session: &mut AiSession,
    title_fa: &str,
    steps: Vec<(String, String)>,
) -> Result<Uuid, Vec<Issue>> {
    let title = title_fa.trim();
    if title.is_empty() {
        return Err(vec![Issue::new(
            "plan_title_empty",
            "عنوان برنامه خالیه؛ یک عنوان کوتاه فارسی بذار.",
        )]);
    }
    if steps.is_empty() || steps.len() > 12 {
        return Err(vec![Issue::new(
            "plan_steps_count",
            "برنامه باید بین ۱ تا ۱۲ مرحله داشته باشه.",
        )]);
    }
    let mut out_steps = Vec::with_capacity(steps.len());
    for (idx, (label, tool)) in steps.into_iter().enumerate() {
        let label = label.trim();
        if label.is_empty() {
            return Err(vec![Issue::new(
                "plan_step_empty",
                format!("عنوان مرحلهٔ {} خالیه.", idx + 1),
            )]);
        }
        out_steps.push(PlanStep {
            id: Uuid::new_v4(),
            label_fa: label.chars().take(200).collect(),
            tool,
            status: if idx == 0 {
                PlanStepStatus::Active
            } else {
                PlanStepStatus::Pending
            },
            tx_ids: Vec::new(),
            proposal_id: None,
        });
    }
    let id = Uuid::new_v4();
    session.plan = Some(AiPlan {
        id,
        title_fa: title.chars().take(160).collect(),
        steps: out_steps,
        status: PlanStatus::Active,
        created_ts_ms: now_ms(),
        undone: false,
    });
    session.audit("plan.create", &format!("برنامهٔ «{title}»"), None, 0.0);
    Ok(id)
}

fn refresh_plan_status(plan: &mut AiPlan) {
    if plan
        .steps
        .iter()
        .any(|s| s.status == PlanStepStatus::WaitingApproval)
    {
        plan.status = PlanStatus::WaitingApproval;
        return;
    }
    let has_open = plan
        .steps
        .iter()
        .any(|s| matches!(s.status, PlanStepStatus::Pending | PlanStepStatus::Active));
    if has_open {
        plan.status = PlanStatus::Active;
        if let Some(next) = plan
            .steps
            .iter_mut()
            .find(|s| s.status == PlanStepStatus::Pending)
        {
            next.status = PlanStepStatus::Active;
        }
    } else {
        plan.status = PlanStatus::Completed;
    }
}

/// Stage 68: advances the current plan step from a real tool result.
pub fn record_plan_tool_result(session: &mut AiSession, tool: &str, step: &Value) {
    if tool == "plan.create" {
        return;
    }
    let Some(plan) = session.plan.as_mut() else {
        return;
    };
    let status = step.get("status").and_then(|v| v.as_str()).unwrap_or("ok");
    let tx_id = step
        .get("tx_id")
        .and_then(|v| v.as_str())
        .and_then(|s| Uuid::parse_str(s).ok());
    let proposal_id = step
        .get("proposal_id")
        .and_then(|v| v.as_str())
        .and_then(|s| Uuid::parse_str(s).ok());
    let pick = plan
        .steps
        .iter()
        .position(|s| {
            matches!(s.status, PlanStepStatus::Active | PlanStepStatus::Pending)
                && (s.tool == tool || s.tool.is_empty())
        })
        .or_else(|| {
            plan.steps
                .iter()
                .position(|s| matches!(s.status, PlanStepStatus::Active | PlanStepStatus::Pending))
        });
    if let Some(idx) = pick {
        let s = &mut plan.steps[idx];
        if status == "proposed" || status == "waiting_approval" {
            s.status = PlanStepStatus::WaitingApproval;
            s.proposal_id = proposal_id;
        } else if status == "error" || status == "denied" {
            s.status = PlanStepStatus::Failed;
        } else {
            s.status = PlanStepStatus::Done;
            if let Some(id) = tx_id {
                if !s.tx_ids.contains(&id) {
                    s.tx_ids.push(id);
                }
            }
        }
    }
    refresh_plan_status(plan);
}

fn mark_plan_proposal(
    session: &mut AiSession,
    proposal_id: Uuid,
    approved: bool,
    tx_id: Option<Uuid>,
) {
    let Some(plan) = session.plan.as_mut() else {
        return;
    };
    for s in &mut plan.steps {
        if s.proposal_id == Some(proposal_id) {
            if approved {
                s.status = PlanStepStatus::Done;
                if let Some(id) = tx_id {
                    if !s.tx_ids.contains(&id) {
                        s.tx_ids.push(id);
                    }
                }
            } else {
                s.status = PlanStepStatus::Skipped;
            }
        }
    }
    refresh_plan_status(plan);
}

/// Stage 68: batch undo of every applied transaction belonging to a plan.
pub fn plan_undo(
    session: &mut AiSession,
    bus: &mut CommandBus,
    plan_id: Option<Uuid>,
) -> Result<Vec<crate::bus::ChangeSet>, Vec<Issue>> {
    let Some(plan) = session.plan.as_ref() else {
        return Err(vec![Issue::new(
            "plan_missing",
            "برنامه‌ای برای واگرد ثبت نشده.",
        )]);
    };
    if let Some(id) = plan_id {
        if plan.id != id {
            return Err(vec![Issue::new("plan_not_found", "این برنامه پیدا نشد.")]);
        }
    }
    if plan.undone {
        return Err(vec![Issue::new(
            "plan_already_undone",
            "این برنامه همین الان واگرد شده؛ دکمهٔ «از نو کل برنامه» رو بزن.",
        )]);
    }
    let ids: Vec<Uuid> = plan
        .steps
        .iter()
        .flat_map(|s| s.tx_ids.iter().copied())
        .collect();
    let undone = bus.undo_ids(&ids)?;
    if let Some(p) = session.plan.as_mut() {
        p.undone = true;
    }
    session.audit(
        "plan.undo",
        &format!("واگرد کل برنامه ({} تراکنش)", undone.len()),
        None,
        0.0,
    );
    Ok(undone)
}

/// Stage 68: batch redo of a plan after `plan_undo`.
pub fn plan_redo(
    session: &mut AiSession,
    bus: &mut CommandBus,
    plan_id: Option<Uuid>,
) -> Result<Vec<crate::bus::ChangeSet>, Vec<Issue>> {
    let Some(plan) = session.plan.as_ref() else {
        return Err(vec![Issue::new(
            "plan_missing",
            "برنامه‌ای برای از نو ساختن ثبت نشده.",
        )]);
    };
    if let Some(id) = plan_id {
        if plan.id != id {
            return Err(vec![Issue::new("plan_not_found", "این برنامه پیدا نشد.")]);
        }
    }
    if !plan.undone {
        return Err(vec![Issue::new(
            "plan_not_undone",
            "اول کل برنامه رو واگرد کن تا بعد بشه از نو ساخت.",
        )]);
    }
    let count = plan.steps.iter().map(|s| s.tx_ids.len()).sum::<usize>();
    let redone = bus.redo_count(count)?;
    if let Some(p) = session.plan.as_mut() {
        p.undone = false;
    }
    session.audit(
        "plan.redo",
        &format!("از نو ساختن کل برنامه ({} تراکنش)", redone.len()),
        None,
        0.0,
    );
    Ok(redone)
}

/// Applies a transaction or queues it for explicit confirmation if destructive.
/// Mutations always go through the Command Bus; AI history is marked `ai`.
pub fn submit_transaction(
    session: &mut AiSession,
    bus: &mut CommandBus,
    mut tx: Transaction,
    skip_confirmation: bool,
) -> Result<ApplyOutcome, Vec<Issue>> {
    if session.stopped {
        return Err(vec![Issue::new(
            "ai_stopped",
            "ایجنت متوقف شده؛ برای ادامه اول دکمهٔ ادامه/ارسال رو بزن.",
        )]);
    }
    tx.actor = Actor::Ai;
    let diff_fa = diff_preview(bus.ir(), &tx);
    let destructive = is_destructive(&tx, bus.ir());
    if destructive && !skip_confirmation {
        let preview_fa = preview_transaction(bus.ir(), &tx);
        let id = Uuid::new_v4();
        session.proposals.push(ProposedChange {
            id,
            label_fa: tx.label_fa.clone(),
            transaction: tx,
            preview_fa: preview_fa.clone(),
            diff_fa,
            destructive: true,
            status: ProposalStatus::Pending,
            ts_ms: now_ms(),
        });
        session.audit(
            "command.propose",
            "پیشنهاد تغییر مخرب/گسترده برای تأیید",
            None,
            0.0,
        );
        return Ok(ApplyOutcome::Proposed {
            proposal_id: id,
            preview_fa,
        });
    }
    let label = tx.label_fa.clone();
    match bus.execute(tx) {
        Ok(changes) => {
            session.audit("command.propose", &label, Some(changes.tx_id), 0.0);
            Ok(ApplyOutcome::Applied {
                tx_id: changes.tx_id,
                affected: changes.affected,
                label_fa: changes.label_fa,
            })
        }
        Err(issues) => Err(issues),
    }
}

/// Approves (and executes) or rejects a pending proposal.
pub fn resolve_proposal(
    session: &mut AiSession,
    bus: &mut CommandBus,
    proposal_id: Uuid,
    approve: bool,
) -> Result<Option<ApplyOutcome>, Vec<Issue>> {
    let Some(pos) = session
        .proposals
        .iter()
        .position(|p| p.id == proposal_id && p.status == ProposalStatus::Pending)
    else {
        return Err(vec![Issue::new(
            "proposal_not_found",
            "این پیشنهاد پیدا نشد یا قبلاً تصمیم‌گیری شده.",
        )]);
    };
    if !approve {
        session.proposals[pos].status = ProposalStatus::Rejected;
        let label = session.proposals[pos].label_fa.clone();
        mark_plan_proposal(session, proposal_id, false, None);
        session.audit(
            "command.approve",
            &format!("رد پیشنهاد «{label}»"),
            None,
            0.0,
        );
        return Ok(None);
    }
    let mut tx = session.proposals[pos].transaction.clone();
    tx.actor = Actor::Ai;
    let label = session.proposals[pos].label_fa.clone();
    match bus.execute(tx) {
        Ok(changes) => {
            session.proposals[pos].status = ProposalStatus::Approved;
            mark_plan_proposal(session, proposal_id, true, Some(changes.tx_id));
            session.audit(
                "command.approve",
                &format!("تأیید و اجرای «{label}»"),
                Some(changes.tx_id),
                0.0,
            );
            Ok(Some(ApplyOutcome::Applied {
                tx_id: changes.tx_id,
                affected: changes.affected,
                label_fa: changes.label_fa,
            }))
        }
        Err(issues) => Err(issues),
    }
}

/// Compact project summary for scoped context (never dumps the whole disk).
pub fn scoped_context_summary(ir: &Ir, selection: Option<&str>) -> String {
    let mut nodes: Vec<&crate::ir::IrNode> = ir.nodes.values().collect();
    nodes.sort_by_key(|n| n.id.to_string());
    let mut lines = vec![format!("پروژه: {}", ir.project.name)];
    lines.push(format!(
        "هدف: {:?} • دیتابیس: {:?}",
        ir.project.target, ir.project.database
    ));
    lines.push(format!(
        "آیتم‌ها: {} (آبجکت {}، ماشین {}، اسپاون {}، بقیه {})",
        ir.nodes.len(),
        ir.object_count(),
        ir.vehicle_count(),
        ir.spawn_count(),
        ir.nodes
            .len()
            .saturating_sub(ir.object_count() + ir.vehicle_count() + ir.spawn_count())
    ));
    let s = &ir.systems;
    lines.push(format!(
        "سیستم‌ها: شغل {} • دسته {} • فروشگاه {} • خانه {} • آیتم {} • مأموریت {} • دیالوگ {} • تکست‌دراو {} • قانون {} • قالب {}",
        s.jobs.len(), s.factions.len(), s.shops.len(), s.houses.len(), s.items.len(),
        s.missions.len(), s.dialogs.len(), s.textdraws.len(), s.rules.len(), s.templates.len()
    ));
    if let Some(sel) = selection {
        lines.push(format!("انتخاب فعلی: {sel}"));
    }
    if let Some(n) = nodes.first() {
        lines.push(format!(
            "نمونهٔ آیتم‌ها: {}، {}، …",
            n.name,
            nodes.get(1).map(|x| x.name.as_str()).unwrap_or("—")
        ));
    }
    lines.join("\n")
}

/// Simple project query over nodes/systems (tool `project.query`).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct QueryHit {
    pub kind: String,
    pub id: String,
    pub name: String,
}

pub fn project_query(ir: &Ir, query: &str) -> Vec<QueryHit> {
    let q = query.trim().to_lowercase();
    let mut out = Vec::new();
    for n in ir.nodes.values() {
        if q.is_empty()
            || n.name.to_lowercase().contains(&q)
            || n.node.kind_name().contains(&q)
            || n.id.to_string().starts_with(&q)
        {
            out.push(QueryHit {
                kind: n.node.kind_name().into(),
                id: n.id.to_string(),
                name: n.name.clone(),
            });
        }
    }
    for d in &ir.systems.dialogs {
        if q.is_empty() || d.name_fa.to_lowercase().contains(&q) {
            out.push(QueryHit {
                kind: "dialog".into(),
                id: d.id.to_string(),
                name: d.name_fa.clone(),
            });
        }
    }
    for j in &ir.systems.jobs {
        if q.is_empty() || j.name_fa.to_lowercase().contains(&q) {
            out.push(QueryHit {
                kind: "job".into(),
                id: j.id.to_string(),
                name: j.name_fa.clone(),
            });
        }
    }
    for f in &ir.systems.factions {
        if q.is_empty() || f.name_fa.to_lowercase().contains(&q) {
            out.push(QueryHit {
                kind: "faction".into(),
                id: f.id.to_string(),
                name: f.name_fa.clone(),
            });
        }
    }
    out.truncate(30);
    out
}

/// Tool definition list advertised to the model.
pub fn tool_definitions() -> Vec<Value> {
    ALLOWED_TOOLS
        .iter()
        .map(|name| {
            json!({
                "type": "function",
                "function": {
                    "name": name,
                    "description": format!("SanForge typed tool: {name}"),
                    "parameters": {"type": "object", "additionalProperties": true}
                }
            })
        })
        .collect()
}

/// Validates an extension manifest and its declarative command blueprint.
pub fn validate_extension(ext: &ExtensionRef) -> Vec<Issue> {
    let mut issues = Vec::new();
    if ext.extension_id.trim().is_empty() {
        issues.push(Issue::new("extension_id_empty", "شناسهٔ افزونه خالیه."));
    } else if ext.extension_id.len() > 64
        || !ext
            .extension_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        issues.push(Issue::new(
            "extension_id_invalid",
            "شناسهٔ افزونه فقط حروف انگلیسی، عدد، خط تیره و زیرخط تا ۶۴ کاراکتر قبول می‌کنه.",
        ));
    }
    if ext.name_fa.trim().is_empty() {
        issues.push(Issue::new(
            "extension_name_empty",
            "اسم افزونه نمی‌تونه خالی باشه.",
        ));
    }
    if ext.capabilities.is_empty() {
        issues.push(Issue::new(
            "extension_permission_missing",
            "افزونه باید حداقل یک قابلیت اعلام‌شده داشته باشه تا تأییدش ممکن باشه.",
        ));
    }
    if ext.enabled && !ext.approved {
        issues.push(Issue::new(
            "extension_enable_unapproved",
            "افزونه قبل از تأیید کاربر فعال شده؛ اول قابلیت‌هاش رو تأیید کن.",
        ));
    }
    if ext.source_json.len() > 32_768 {
        issues.push(Issue::new(
            "extension_too_large",
            "حجم افزونه از ۳۲ کیلوبایت بیشتره؛ کوچک‌ترش کن.",
        ));
    }
    for cap in &ext.capabilities {
        if !ALLOWED_EXTENSION_CAPABILITIES.contains(&cap.as_str()) {
            issues.push(Issue::new(
                "extension_capability_denied",
                format!("افزونه قابلیت «{cap}» رو درخواست کرده که مجاز نیست."),
            ));
        }
    }
    match serde_json::from_str::<Value>(&ext.source_json) {
        Err(_) => issues.push(Issue::new(
            "extension_source_invalid",
            "منبع افزونه باید JSON معتبر و فقط دستورهای تایپ‌شده باشه؛ کد اجرایی قبول نیست.",
        )),
        Ok(v) => {
            let Some(cmds) = v.get("commands").and_then(|c| c.as_array()) else {
                issues.push(Issue::new(
                    "extension_commands_missing",
                    "افزونه باید لیست commands داشته باشه.",
                ));
                return issues;
            };
            if cmds.len() > 32 {
                issues.push(Issue::new(
                    "extension_too_many_commands",
                    "افزونه بیش از ۳۲ دستور داره.",
                ));
            }
            for cmd in cmds {
                if let Ok(c) = serde_json::from_value::<crate::command::Command>(cmd.clone()) {
                    if is_destructive(&Transaction::human("ext", vec![c.clone()]), &Ir::default()) {
                        issues.push(Issue::new(
                            "extension_destructive_denied",
                            "افزونه نمی‌تونه دستور حذف یا تغییر گسترده اجرا کنه.",
                        ));
                    }
                } else {
                    issues.push(Issue::new(
                        "extension_command_invalid",
                        "دستور داخل افزونه با دستورهای SanForge نمی‌خونه.",
                    ));
                }
            }
        }
    }
    issues
}

/// Returns the typed commands from a validated extension blueprint.
pub fn extension_commands(ext: &ExtensionRef) -> Result<Vec<crate::command::Command>, Vec<Issue>> {
    let issues = validate_extension(ext);
    if !issues.is_empty() {
        return Err(issues);
    }
    if !ext
        .capabilities
        .iter()
        .any(|c| c == "command.propose" || c == "template.apply")
    {
        return Err(vec![Issue::new(
            "extension_capability_missing",
            "افزونه برای اعمال دستور باید قابلیت command.propose یا template.apply داشته باشه.",
        )]);
    }
    let v: Value = serde_json::from_str(&ext.source_json).map_err(|_| {
        vec![Issue::new(
            "extension_source_invalid",
            "منبع افزونه معتبر نیست.",
        )]
    })?;
    let cmds = v
        .get("commands")
        .and_then(|c| c.as_array())
        .cloned()
        .unwrap_or_default();
    cmds.into_iter()
        .map(|c| {
            serde_json::from_value::<crate::command::Command>(c).map_err(|_| {
                vec![Issue::new(
                    "extension_command_invalid",
                    "دستور افزونه نامعتبره.",
                )]
            })
        })
        .collect()
}

/// Prepares an installed (approved, but not yet enabled) extension record.
/// Used after the user clicks the explicit approval button in the Plugin
/// Manager; never mutates the project by itself.
pub fn approved_install_record(ext: &ExtensionRef) -> Result<ExtensionRef, Vec<Issue>> {
    let issues = validate_extension(ext);
    if !issues.is_empty() {
        return Err(issues);
    }
    let mut installed = ext.clone();
    installed.approved = true;
    installed.enabled = false;
    Ok(installed)
}

/// Builds the Command-Bus transaction that applies an installed, approved and
/// enabled plugin's declarative blueprint. Only typed non-destructive commands
/// are allowed; every command is validated by the bus and undoable.
pub fn extension_blueprint_transaction(ext: &ExtensionRef) -> Result<Transaction, Vec<Issue>> {
    let issues = validate_extension(ext);
    if !issues.is_empty() {
        return Err(issues);
    }
    if !ext.approved {
        return Err(vec![Issue::new(
            "extension_not_approved",
            "این افزونه هنوز تأیید نشده؛ اول قابلیت‌هاش رو تأیید کن.",
        )]);
    }
    if !ext.enabled {
        return Err(vec![Issue::new(
            "extension_disabled",
            "این افزونه غیرفعاله؛ اول فعالش کن.",
        )]);
    }
    let cmds = extension_commands(ext)?;
    if cmds.is_empty() {
        return Err(vec![Issue::new(
            "extension_commands_empty",
            "افزونه هیچ دستوری برای اعمال نداره.",
        )]);
    }
    Ok(Transaction::human(
        format!("اعمال افزونهٔ «{}»", ext.name_fa),
        cmds,
    ))
}

/// Queues an extension install proposal after sandbox manifest checks. The
/// extension is only installed when the user explicitly approves it; after
/// approval it is installed disabled until the user enables it explicitly.
pub fn propose_extension(session: &mut AiSession, ext: &ExtensionRef) -> Result<Uuid, Vec<Issue>> {
    let issues = validate_extension(ext);
    if !issues.is_empty() {
        return Err(issues);
    }
    let mut installed = ext.clone();
    installed.approved = true;
    installed.enabled = false;
    let tx = Transaction::ai(
        format!("نصب افزونهٔ «{}»", ext.name_fa),
        vec![crate::command::Command::ExtensionSet {
            extension: installed,
        }],
    );
    let id = Uuid::new_v4();
    let preview_fa = vec![
        format!("افزونه: {} ({})", ext.name_fa, ext.extension_id),
        format!("قابلیت‌ها: {}", ext.capabilities.join("، ")),
        "نصب فقط بعد از تأیید صریح تو انجام می‌شه و با یک کلیک قابل حذفه.".into(),
    ];
    session.proposals.push(ProposedChange {
        id,
        label_fa: tx.label_fa.clone(),
        transaction: tx,
        preview_fa: preview_fa.clone(),
        diff_fa: preview_fa,
        destructive: true,
        status: ProposalStatus::Pending,
        ts_ms: now_ms(),
    });
    session.audit("template.propose", "پیشنهاد نصب افزونه/قالب", None, 0.0);
    Ok(id)
}

/// Count of AI transactions marked in history.
pub fn ai_history_count(log: &[HistoryEntry]) -> usize {
    log.iter().filter(|e| e.actor == Actor::Ai).count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::Command;
    use crate::ir::{Ir, Vec3};
    use std::io::{Read, Write};
    use std::net::TcpListener;

    fn add_object_tx() -> Transaction {
        Transaction::ai(
            "گذاشتن آبجکت",
            vec![Command::PlaceObject {
                id: Uuid::from_u128(0x2801),
                name: "ستون".into(),
                model: 1225,
                pos: Vec3::new(100.0, 200.0, 10.0),
                rot: Vec3::new(0.0, 0.0, 0.0),
            }],
        )
    }

    #[test]
    fn memory_key_store_and_redaction_never_leak() {
        let store = MemoryKeyStore::default();
        store.set("openai", "dummy-secret-123").unwrap();
        assert_eq!(
            store.get("openai").unwrap().as_deref(),
            Some("dummy-secret-123")
        );
        store.delete("openai").unwrap();
        assert_eq!(store.get("openai").unwrap(), None);
        let msg = redact_secret("error with dummy-secret-123 inside", "dummy-secret-123");
        assert!(!msg.contains("dummy-secret-123"));
        assert!(msg.contains("***"));
    }

    #[test]
    fn additive_tx_applies_live_and_is_marked_ai() {
        let mut bus = CommandBus::new(Ir::new("AI"));
        let mut session = AiSession::default();
        let out = submit_transaction(&mut session, &mut bus, add_object_tx(), false).unwrap();
        assert!(matches!(out, ApplyOutcome::Applied { .. }));
        assert_eq!(bus.ir().nodes.len(), 1);
        assert_eq!(ai_history_count(bus.log()), 1);
        assert_eq!(session.audit.len(), 1);
        assert_eq!(session.audit[0].tool, "command.propose");
    }

    #[test]
    fn destructive_delete_requires_approval_preview_and_undo() {
        let mut bus = CommandBus::new(Ir::new("AI"));
        let mut session = AiSession::default();
        submit_transaction(&mut session, &mut bus, add_object_tx(), false).unwrap();
        let id = Uuid::from_u128(0x2801);
        let del = Transaction::ai("حذف ستون", vec![Command::RemoveNode { id }]);
        assert!(is_destructive(&del, bus.ir()));
        let out = submit_transaction(&mut session, &mut bus, del, false).unwrap();
        let ApplyOutcome::Proposed {
            proposal_id,
            preview_fa,
        } = out
        else {
            panic!("delete must be proposed");
        };
        assert!(preview_fa.iter().any(|l| l.contains("حذف")));
        assert_eq!(bus.ir().nodes.len(), 1, "must not mutate before approval");
        // Reject keeps the node.
        assert!(resolve_proposal(&mut session, &mut bus, proposal_id, false)
            .unwrap()
            .is_none());
        assert_eq!(bus.ir().nodes.len(), 1);
        // Propose again and approve -> applies through the bus; undo restores.
        let out = submit_transaction(
            &mut session,
            &mut bus,
            Transaction::ai("حذف ستون", vec![Command::RemoveNode { id }]),
            false,
        )
        .unwrap();
        let ApplyOutcome::Proposed { proposal_id, .. } = out else {
            panic!()
        };
        let res = resolve_proposal(&mut session, &mut bus, proposal_id, true)
            .unwrap()
            .unwrap();
        assert!(matches!(res, ApplyOutcome::Applied { .. }));
        assert!(bus.ir().nodes.is_empty());
        assert_eq!(ai_history_count(bus.log()), 2);
        bus.undo().unwrap();
        assert_eq!(bus.ir().nodes.len(), 1);
    }

    #[test]
    fn broad_change_and_code_overwrite_require_approval() {
        let mut ir = Ir::new("AI");
        for i in 0..6 {
            let id = Uuid::from_u128(0x2900 + i);
            ir.nodes.insert(
                id,
                crate::ir::IrNode {
                    id,
                    name: format!("o{i}"),
                    layer: None,
                    node: crate::ir::Node::Object {
                        model: 1225,
                        pos: Vec3::new(i as f32, 0.0, 0.0),
                        rot: Vec3::new(0.0, 0.0, 0.0),
                    },
                },
            );
        }
        let cmds: Vec<Command> = (0..6)
            .map(|i| Command::MoveNode {
                id: Uuid::from_u128(0x2900 + i),
                pos: Vec3::new(0.0, 10.0, 0.0),
            })
            .collect();
        let tx = Transaction::ai("جابه‌جایی گروهی", cmds);
        assert!(is_destructive(&tx, &ir));
        let mut bus = CommandBus::new(ir);
        let mut session = AiSession::default();
        let out = submit_transaction(&mut session, &mut bus, tx, false).unwrap();
        assert!(matches!(out, ApplyOutcome::Proposed { .. }));
        assert_eq!(
            bus.ir()
                .get(Uuid::from_u128(0x2900))
                .unwrap()
                .node
                .position()
                .y,
            0.0
        );
    }

    #[test]
    fn cost_cap_and_stop_are_enforced() {
        let mut session = AiSession::default();
        session.settings.cost_cap_usd = 0.01;
        session.add_usage(0.004).unwrap();
        let err = session.add_usage(0.02).unwrap_err();
        assert!(err.contains("سقف هزینه"));
        assert!(session.stopped);
        let mut bus = CommandBus::new(Ir::new("AI"));
        assert!(
            matches!(submit_transaction(&mut session, &mut bus, add_object_tx(), false), Err(e) if e[0].code == "ai_stopped")
        );
    }

    #[test]
    fn provider_body_supports_vision_and_parse_tool_calls() {
        let settings = AiSettings::default();
        let mut msg = AiMessage::user("این صحنه رو ببین");
        msg.images.push("data:image/png;base64,AAAA".into());
        let body = build_provider_body(&settings, &[msg], &tool_definitions());
        assert_eq!(body["messages"][0]["content"][1]["type"], "image_url");
        let raw = r#"{"choices":[{"message":{"content":"باشه","tool_calls":[{"id":"c1","type":"function","function":{"name":"validate.run","arguments":"{\"x\":1}"}}]}}],"usage":{"prompt_tokens":100,"completion_tokens":20}}"#;
        let reply = parse_provider_response(raw, &settings).unwrap();
        assert_eq!(reply.text, "باشه");
        assert_eq!(reply.tool_calls[0].name, "validate.run");
        assert_eq!(reply.tool_calls[0].arguments["x"], 1);
        assert!(reply.usage.cost_usd > 0.0);
    }

    #[test]
    fn provider_curl_call_against_mock_server_without_key_in_argv() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buf = [0u8; 8192];
            let n = stream.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]);
            assert!(req.contains("POST /v1/chat/completions"));
            let body = r#"{"choices":[{"message":{"content":"سلام از مدل آزمایشی"}}],"usage":{"prompt_tokens":10,"completion_tokens":5}}"#;
            let resp = format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", body.len(), body);
            stream.write_all(resp.as_bytes()).unwrap();
        });
        let settings = AiSettings {
            base_url: format!("http://{addr}/v1"),
            ..AiSettings::default()
        };
        let reply = call_provider(
            &settings,
            "test-key-not-real",
            &[AiMessage::user("سلام")],
            &[],
        )
        .unwrap();
        assert!(reply.text.contains("سلام"));
        handle.join().unwrap();
    }

    #[test]
    fn extension_sandbox_manifest_and_capability_rules() {
        let mut ext = ExtensionRef {
            id: Uuid::from_u128(1),
            extension_id: "rent_pack".into(),
            name_fa: "پک اجاره".into(),
            kind: "template".into(),
            capabilities: vec!["command.propose".into()],
            approved: true,
            enabled: true,
            source_json: r#"{"commands":[{"type":"job_set","job":{"id":"00000000-0000-4000-8000-000000000001","name_fa":"راننده","enabled":true,"ranks":[{"level":1,"title_fa":"کارآموز","paycheck":500,"skin":0}],"work_points":[{"label_fa":"نقطه","pos":{"x":1500.0,"y":-1700.0,"z":15.0},"radius":3.0,"vehicle_model":null}],"uniform_skin":null,"duty_vehicle":null,"description_fa":""}}]}"#.into(),
        };
        assert!(validate_extension(&ext).is_empty());
        let cmds = extension_commands(&ext).unwrap();
        assert_eq!(cmds.len(), 1);
        // Forbidden capabilities: filesystem/key/http.
        for cap in ["fs.read", "key.read", "http.request", "shell"] {
            ext.capabilities = vec![cap.into()];
            assert!(validate_extension(&ext)
                .iter()
                .any(|i| i.code == "extension_capability_denied"));
        }
        // Executable/script payloads rejected.
        ext.capabilities = vec!["command.propose".into()];
        ext.source_json = "<script>alert(1)</script>".into();
        assert!(validate_extension(&ext)
            .iter()
            .any(|i| i.code == "extension_source_invalid"));
        // Destructive command blueprint rejected.
        ext.source_json =
            r#"{"commands":[{"type":"layer_delete","id":"00000000-0000-4000-8000-000000000001"}]}"#
                .into();
        assert!(validate_extension(&ext)
            .iter()
            .any(|i| i.code == "extension_destructive_denied"));
        // Declarative override of approved false doesn't affect sandbox rules.
        ext.source_json = r#"{"commands":[]}"#.into();
        ext.capabilities = vec![];
        assert!(extension_commands(&ext).is_err());
    }
}
