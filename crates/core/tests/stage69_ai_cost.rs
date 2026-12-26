//! Stage 69: AI cost meter/cap warnings, full audit export with redaction,
//! provider profiles (user API) and vision QA feedback message.

use proptest::prelude::*;
use sanforge_core::ai::{
    build_provider_body, default_provider_profiles, remove_profile, select_profile,
    submit_transaction, upsert_profile, validate_profile, vision_qa_message, AiMessage, AiSession,
    AiSettings, AiUsage, ProviderProfile,
};
use sanforge_core::{CommandBus, Ir, Transaction, Vec3};
use uuid::Uuid;

#[test]
fn stage69_provider_profiles_defaults_validate_save_select_remove() {
    let mut settings = AiSettings::default();
    assert_eq!(settings.profiles.len(), 3);
    assert!(settings.profiles.iter().all(|p| p.builtin));
    // Old settings JSON without profiles still gets built-ins via serde default.
    let old = r#"{"provider":"openai-compatible","base_url":"https://api.openai.com/v1","model":"gpt-4o-mini","cost_cap_usd":0.5,"max_tool_rounds":6,"vision_enabled":true,"input_price_per_million":0.15,"output_price_per_million":0.6}"#;
    let parsed: AiSettings = serde_json::from_str(old).unwrap();
    assert_eq!(parsed.profiles.len(), 3);

    // Invalid profile rejected with Persian issue.
    let bad = ProviderProfile {
        id: "x".into(),
        name_fa: "".into(),
        base_url: "ftp://bad".into(),
        model: "".into(),
        ..ProviderProfile::default()
    };
    let issues = validate_profile(&bad);
    assert!(issues.iter().any(|i| i.code == "profile_url_invalid"));
    assert!(issues.iter().any(|i| i.code == "profile_name_empty"));
    assert!(upsert_profile(&mut settings, bad).is_err());

    // Save a user profile (deterministic id from name), select it, delete it.
    let user = ProviderProfile {
        id: "".into(),
        name_fa: "سرویس تست من".into(),
        provider: "my-provider".into(),
        base_url: "https://api.example.com/v1".into(),
        model: "my-model".into(),
        vision_enabled: false,
        input_price_per_million: 1.0,
        output_price_per_million: 2.0,
        builtin: false,
        note_fa: String::new(),
    };
    let id = upsert_profile(&mut settings, user).unwrap();
    assert!(id.starts_with("user-"));
    assert_eq!(settings.profiles.len(), 4);
    // Built-in cannot be overwritten or removed.
    let mut builtin_edit = settings.profiles[0].clone();
    builtin_edit.model = "hacked".into();
    let err = upsert_profile(&mut settings, builtin_edit).unwrap_err();
    assert_eq!(err[0].code, "profile_builtin_readonly");
    let builtin_id = settings.profiles[0].id.clone();
    let err = remove_profile(&mut settings, &builtin_id).unwrap_err();
    assert_eq!(err[0].code, "profile_builtin_readonly");

    select_profile(&mut settings, &id).unwrap();
    assert_eq!(settings.provider, "my-provider");
    assert_eq!(settings.base_url, "https://api.example.com/v1");
    assert_eq!(settings.model, "my-model");
    assert_eq!(settings.active_profile_id.as_deref(), Some(id.as_str()));
    assert!(!settings.vision_enabled);

    remove_profile(&mut settings, &id).unwrap();
    assert_eq!(settings.profiles.len(), 3);
    assert!(settings.active_profile_id.is_none());
    assert_eq!(
        regex_safe_select_unknown(&mut settings),
        "profile_not_found"
    );
    assert_eq!(default_provider_profiles().len(), 3);
}

fn regex_safe_select_unknown(settings: &mut AiSettings) -> String {
    select_profile(settings, "does-not-exist").unwrap_err()[0]
        .code
        .clone()
}

#[test]
fn stage69_audit_export_contains_full_log_and_redacts_keys() {
    let mut session = AiSession::default();
    let _ = session.record_provider_usage(&AiUsage {
        prompt_tokens: 340,
        completion_tokens: 90,
        cost_usd: 0.000123,
    });
    assert_eq!(session.prompt_tokens, 340);
    assert_eq!(session.completion_tokens, 90);
    assert_eq!(session.provider_calls, 1);
    session.audit(
        "provider.chat",
        "پاسخ مدل با کلید test-key-secret-xyz",
        None,
        0.000123,
    );
    let fake_key_like = format!("{}{}", "sk-", "test-only-fake-token-0000");
    session.audit(
        "tool.weird",
        &format!("توکن {fake_key_like} و Authorization: Bearer abc.def-ghi"),
        None,
        0.0,
    );
    for i in 0..45 {
        session.audit("loop", &format!("رویداد {i}"), None, 0.0);
    }
    // 2 + 45 entries (audit log is not truncated in export, unlike the UI slice).
    let json = session.export_audit_json(Some("test-key-secret-xyz"));
    assert!(!json.contains("test-key-secret-xyz"));
    assert!(!json.contains(&fake_key_like));
    assert!(!json.contains("Bearer abc.def-ghi"));
    assert!(json.contains("***"));
    let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(parsed["schema"], "sanforge-ai-audit/v1");
    assert_eq!(parsed["audit"].as_array().unwrap().len(), 47);
    assert_eq!(parsed["usage"]["prompt_tokens"], 340);
    assert_eq!(parsed["usage"]["provider_calls"], 1);
    assert!(parsed["settings"].get("key").is_none());
    assert!(parsed["settings"].get("api_key").is_none());
    // No secret even if no explicit secret is passed (key-like scrub).
    let json_no_secret = session.export_audit_json(None);
    assert!(!json_no_secret.contains(&fake_key_like));

    let md = session.export_audit_markdown(Some("test-key-secret-xyz"));
    assert!(md.contains("# لاگ کامل کارهای ایجنت SanForge"));
    assert!(md.contains("رویداد 44"));
    assert!(md.contains("توکن ورودی: 340"));
    assert!(!md.contains("test-key-secret-xyz"));
    assert!(!md.contains(&fake_key_like));
}

#[test]
fn stage69_cap_warning_thresholds_and_vision_qa_body() {
    let mut session = AiSession::default();
    session.settings.cost_cap_usd = 1.0;
    assert!(session.cap_warning_fa().is_none());
    session.usage_usd = 0.79;
    assert!(session.cap_warning_fa().is_none());
    session.usage_usd = 0.8;
    let warn = session.cap_warning_fa().unwrap();
    assert!(warn.contains("80٪") || warn.contains("۸۰٪"));
    assert!(!session.stopped);
    session.usage_usd = 1.01;
    let over = session.cap_warning_fa().unwrap();
    assert!(over.contains("پر شد"));
    assert!((session.cap_percent() - 101.0).abs() < 0.01);

    let msg = vision_qa_message(
        "data:image/jpeg;base64,AAAA",
        "بازبینی تصویری صحنه: چیدمان درسته؟",
    );
    assert_eq!(msg.images.len(), 1);
    assert!(msg.content.contains("بازبینی تصویری"));
    let body = build_provider_body(&session.settings, &[msg], &[]);
    assert_eq!(body["messages"][0]["content"][1]["type"], "image_url");
    assert_eq!(
        body["messages"][0]["content"][1]["image_url"]["url"],
        "data:image/jpeg;base64,AAAA"
    );
    // Text-only fallback never fabricates an image part.
    let text = AiMessage::user("بازبینی متنی");
    let body2 = build_provider_body(&session.settings, &[text], &[]);
    assert!(body2["messages"][0]["content"].is_string());
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]
    #[test]
    fn stage69_cap_stop_property(cap_cents in 1u64..=500u64, costs in prop::collection::vec(0u64..=20u64, 1..24)) {
        let cap = cap_cents as f64 / 1000.0;
        let mut session = AiSession::default();
        session.settings.cost_cap_usd = cap;
        let mut usage = 0.0f64;
        let mut bus = CommandBus::new(Ir::new("AI"));
        let mut rejected_once_stopped = true;
        for (i, cost_cent) in costs.into_iter().enumerate() {
            let cost = cost_cent as f64 / 2000.0;
            if session.stopped {
                // Once stopped, every new submission is rejected, never applied.
                let tx = Transaction::ai(
                    "بعد از توقف",
                    vec![sanforge_core::Command::PlaceObject {
                        id: Uuid::from_u128(0x6900 + i as u128),
                        name: "آبجکت".into(),
                        model: 1225,
                        pos: Vec3::new(1490.0 + i as f32, -1680.0, 15.0),
                        rot: Vec3::new(0.0, 0.0, 0.0),
                    }],
                );
                if submit_transaction(&mut session, &mut bus, tx, false).is_ok() {
                    rejected_once_stopped = false;
                }
                continue;
            }
            let res = session.add_usage(cost);
            usage += cost;
            prop_assert!((session.usage_usd - usage).abs() < 1e-9);
            if usage > cap {
                prop_assert!(res.is_err());
                prop_assert!(session.stopped);
                prop_assert!(session.cap_warning_fa().is_some());
            } else {
                prop_assert!(res.is_ok());
                prop_assert!(!session.stopped);
            }
            if session.cap_percent() >= 80.0 {
                prop_assert!(session.cap_warning_fa().is_some());
            }
        }
        prop_assert!(rejected_once_stopped);
    }
}
