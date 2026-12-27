//! Stage 76 — security + fuzz corpus hardening.
//!
//! Runs the committed synthetic fuzz corpus (DFF / TXD / COL / IMG / IPL text
//! and binary / JSON / typed commands) through the real parsers under
//! `catch_unwind`, and scans real export packages for banned asset extensions
//! and secret-like tokens. No GTA data is included in the corpus.

use crate::codegen::{generate, ExportOptions};
use crate::col::parse_col_bounds;
use crate::ir::Ir;
use crate::pack::parse_pack;
use crate::realmap::{parse_binary_ipl, parse_img_directory, parse_ipl};
use crate::renderware::parse_dff;
use crate::txd::{decode_texture, parse_txd};
use crate::{from_canonical, Command, CommandBus, Transaction};
use serde::{Deserialize, Serialize};
use std::panic::{catch_unwind, AssertUnwindSafe};

pub const FUZZ_CORPUS_SCHEMA: &str = "sanforge-fuzz-corpus-report/v1";
pub const EXPORT_SCAN_SCHEMA: &str = "sanforge-export-security-scan/v1";

pub const BANNED_ASSET_EXTENSIONS: &[&str] = &[
    ".dff", ".txd", ".col", ".img", ".amx", ".wav", ".mp3", ".ogg", ".samp", ".ipl", ".ide",
];

pub const SECRET_SCAN_PATTERNS: &[&str] = &[
    "sk- (OpenAI-style, 16+ chars)",
    "ghp_/gho_/ghu_/ghs_/ghr_ (GitHub tokens, 20+ chars)",
    "github_pat_ (GitHub fine-grained token)",
    "AKIA (AWS access key)",
    "PRIVATE KEY block",
    "xoxb-/xoxp-/xoxa-/xoxr- (Slack token)",
    "AIza (Google API key)",
    "npm_ (npm token)",
    "Authorization: Bearer (20+ char token header)",
];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct FuzzCase {
    pub name: String,
    #[serde(default)]
    pub hex: Option<String>,
    #[serde(default)]
    pub text: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct CorpusDoc {
    pub format: String,
    pub target: String,
    pub label_fa: String,
    pub label_en: String,
    pub fixture: bool,
    pub license: String,
    pub note_fa: String,
    pub note_en: String,
    pub cases: Vec<FuzzCase>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ParserRow {
    pub id: String,
    pub label_fa: String,
    pub label_en: String,
    pub cases: usize,
    pub accepted: usize,
    pub rejected: usize,
    pub panics: usize,
    pub max_input_bytes: usize,
    pub fixture: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct FuzzCorpusReport {
    pub schema: String,
    pub ok: bool,
    pub fixture: bool,
    pub corpus_license: String,
    pub total_cases: usize,
    pub total_panics: usize,
    pub failures: Vec<String>,
    pub parsers: Vec<ParserRow>,
    pub note_fa: String,
    pub note_en: String,
}

const CORPUS: &[&str] = &[
    include_str!("../tests/fuzz_corpus/dff_cases.json"),
    include_str!("../tests/fuzz_corpus/txd_cases.json"),
    include_str!("../tests/fuzz_corpus/col_cases.json"),
    include_str!("../tests/fuzz_corpus/img_cases.json"),
    include_str!("../tests/fuzz_corpus/ipl_text_cases.json"),
    include_str!("../tests/fuzz_corpus/ipl_binary_cases.json"),
    include_str!("../tests/fuzz_corpus/json_cases.json"),
    include_str!("../tests/fuzz_corpus/command_cases.json"),
];

fn decode_hex(s: &str) -> Option<Vec<u8>> {
    let bytes = s.as_bytes();
    if bytes.len() % 2 != 0 {
        return None;
    }
    let mut out = Vec::with_capacity(bytes.len() / 2);
    let val = |c: u8| -> Option<u8> {
        match c {
            b'0'..=b'9' => Some(c - b'0'),
            b'a'..=b'f' => Some(c - b'a' + 10),
            b'A'..=b'F' => Some(c - b'A' + 10),
            _ => None,
        }
    };
    for pair in bytes.as_chunks::<2>().0 {
        out.push(val(pair[0])? * 16 + val(pair[1])?);
    }
    Some(out)
}

fn case_bytes(case: &FuzzCase) -> Vec<u8> {
    if let Some(hex) = &case.hex {
        decode_hex(hex).unwrap_or_default()
    } else {
        case.text.clone().unwrap_or_default().into_bytes()
    }
}

fn case_text(case: &FuzzCase) -> String {
    if let Some(text) = &case.text {
        text.clone()
    } else {
        String::from_utf8_lossy(&case_bytes(case)).into_owned()
    }
}

/// Runs one parser case, returning `(accepted, panicked)`.
fn run_case(target: &str, case: &FuzzCase) -> (bool, bool) {
    let bytes = case_bytes(case);
    let text = case_text(case);
    let res = catch_unwind(AssertUnwindSafe(|| -> bool {
        match target {
            "dff" => parse_dff(&bytes).is_ok(),
            "txd" => match parse_txd(&bytes) {
                Ok(dict) => {
                    for tex in &dict.textures {
                        let _ = decode_texture(tex);
                    }
                    true
                }
                Err(_) => false,
            },
            "col" => parse_col_bounds(&bytes).is_ok(),
            "img" => parse_img_directory(&bytes).is_ok(),
            "ipl_text" => {
                let _ = parse_ipl(&text);
                true
            }
            "ipl_binary" => parse_binary_ipl(&bytes).is_ok(),
            "json" => {
                let a = from_canonical(&text).is_ok();
                let b = parse_pack(&text).is_ok();
                a || b
            }
            "command" => match serde_json::from_str::<Command>(&text) {
                Ok(cmd) => {
                    let mut bus = CommandBus::new(Ir::new("فاز"));
                    let _ = bus.execute(Transaction::human("فاز", vec![cmd]));
                    true
                }
                Err(_) => false,
            },
            _ => false,
        }
    }));
    match res {
        Ok(accepted) => (accepted, false),
        Err(_) => (false, true),
    }
}

/// Executes the committed synthetic fuzz corpus through every parser.
pub fn fuzz_corpus_report() -> FuzzCorpusReport {
    let mut rows = Vec::new();
    let mut failures = Vec::new();
    let mut total_cases = 0usize;
    let mut total_panics = 0usize;
    let mut fixture = true;
    let mut license = "CC0-1.0".to_string();

    for doc_text in CORPUS {
        let doc: CorpusDoc = match serde_json::from_str(doc_text) {
            Ok(d) => d,
            Err(e) => {
                failures.push(format!("corpus JSON invalid: {e}"));
                continue;
            }
        };
        if !doc.fixture {
            failures.push(format!(
                "corpus {} is not labelled as synthetic fixture",
                doc.target
            ));
        }
        fixture &= doc.fixture;
        license = doc.license.clone();
        let mut accepted = 0usize;
        let mut rejected = 0usize;
        let mut panics = 0usize;
        let mut max_input_bytes = 0usize;
        for case in &doc.cases {
            let bytes_len = case_bytes(case).len();
            max_input_bytes = max_input_bytes.max(bytes_len);
            let (ok, panicked) = run_case(&doc.target, case);
            if panicked {
                panics += 1;
                failures.push(format!("panic in {} case {}", doc.target, case.name));
            }
            if ok {
                accepted += 1;
            } else {
                rejected += 1;
            }
        }
        total_cases += doc.cases.len();
        total_panics += panics;
        rows.push(ParserRow {
            id: doc.target.clone(),
            label_fa: doc.label_fa.clone(),
            label_en: doc.label_en.clone(),
            cases: doc.cases.len(),
            accepted,
            rejected,
            panics,
            max_input_bytes,
            fixture: doc.fixture,
        });
    }
    let ok = failures.is_empty() && total_panics == 0 && total_cases > 0 && rows.len() >= 8;
    FuzzCorpusReport {
        schema: FUZZ_CORPUS_SCHEMA.into(),
        ok,
        fixture,
        corpus_license: license,
        total_cases,
        total_panics,
        failures,
        parsers: rows,
        note_fa: "فازینگ فقط روی دادهٔ ساختگیِ تست اجرا می‌شه؛ هیچ فایل یا دارایی بازی داخل مخزن نیست."
            .into(),
        note_en: "Fuzzing runs only on synthetic fixtures; no game files or Rockstar assets are in the repo."
            .into(),
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ExportSecurityReport {
    pub schema: String,
    pub ok: bool,
    pub files_scanned: usize,
    pub targets: Vec<String>,
    pub issues: Vec<String>,
    pub checks_fa: Vec<String>,
    pub checks_en: Vec<String>,
    pub rules_fa: Vec<String>,
    pub rules_en: Vec<String>,
}

fn has_token(text: &str, prefix: &str, min_tail: usize, tail_ok: impl Fn(u8) -> bool) -> bool {
    let bytes = text.as_bytes();
    let p = prefix.as_bytes();
    if bytes.len() < p.len() + min_tail {
        return false;
    }
    let mut i = 0;
    while i + p.len() <= bytes.len() {
        if &bytes[i..i + p.len()] == p {
            let mut tail = 0usize;
            let mut j = i + p.len();
            while j < bytes.len() && tail_ok(bytes[j]) {
                tail += 1;
                j += 1;
            }
            if tail >= min_tail {
                return true;
            }
        }
        i += 1;
    }
    false
}

fn is_alnum_dash(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_' || c == b'-'
}

/// Finds secret-like markers without false-positive regex engines.
pub fn find_secret_markers(text: &str) -> Vec<&'static str> {
    let mut found = Vec::new();
    if has_token(text, "sk-", 16, is_alnum_dash) {
        found.push("openai_style_key");
    }
    for prefix in ["ghp_", "gho_", "ghu_", "ghs_", "ghr_"] {
        if has_token(text, prefix, 20, |c| c.is_ascii_alphanumeric()) {
            found.push("github_token");
            break;
        }
    }
    if has_token(text, "github_pat_", 20, is_alnum_dash) {
        found.push("github_fine_grained_token");
    }
    if has_token(text, "AKIA", 16, |c| {
        c.is_ascii_uppercase() || c.is_ascii_digit()
    }) {
        found.push("aws_access_key");
    }
    if text.contains("-----BEGIN ") && text.contains("PRIVATE KEY-----") {
        found.push("private_key_block");
    }
    for prefix in ["xoxb-", "xoxp-", "xoxa-", "xoxr-"] {
        if has_token(text, prefix, 10, is_alnum_dash) {
            found.push("slack_token");
            break;
        }
    }
    if has_token(text, "AIza", 20, is_alnum_dash) {
        found.push("google_api_key");
    }
    if has_token(text, "npm_", 20, |c| c.is_ascii_alphanumeric()) {
        found.push("npm_token");
    }
    if has_token(text, "Authorization: Bearer ", 20, is_alnum_dash)
        || has_token(text, "authorization: bearer ", 20, is_alnum_dash)
    {
        found.push("bearer_header");
    }
    found
}

/// Scans real generated export packages (open.mp primary + classic) for banned
/// asset extensions, secret-like tokens and placeholder configs.
pub fn export_security_scan(ir: &Ir) -> ExportSecurityReport {
    let mut issues = Vec::new();
    let mut files_scanned = 0usize;
    let mut targets = Vec::new();
    for opts in [ExportOptions::openmp(), ExportOptions::classic()] {
        let target_name = match opts.target {
            crate::Target::OpenMp => "openmp",
            crate::Target::Classic => "classic",
        };
        match generate(ir, &opts) {
            Ok(pkg) => {
                targets.push(target_name.to_string());
                for f in &pkg.files {
                    files_scanned += 1;
                    let lower = f.path.to_lowercase();
                    if BANNED_ASSET_EXTENSIONS
                        .iter()
                        .any(|ext| lower.ends_with(ext))
                    {
                        issues.push(format!("banned asset extension: {}", f.path));
                    }
                    for marker in find_secret_markers(&f.content) {
                        issues.push(format!("secret-like marker {marker} in {}", f.path));
                    }
                    let is_config = lower.contains("config") || lower.ends_with(".cfg");
                    let has_placeholder =
                        f.content.contains("CHANGE_ME") || f.content.contains("sf_dev_only");
                    if is_config && !has_placeholder {
                        issues.push(format!("config without placeholder credential: {}", f.path));
                    }
                }
            }
            Err(e) => {
                issues.push(format!("codegen {target_name} failed: {} issues", e.len()));
            }
        }
    }
    ExportSecurityReport {
        schema: EXPORT_SCAN_SCHEMA.into(),
        ok: issues.is_empty() && targets.len() == 2 && files_scanned > 0,
        files_scanned,
        targets,
        issues,
        checks_fa: vec![
            "هیچ پسوند دارایی راک‌استاری (.dff/.txd/.col/.img/...) توی خروجی نیست".into(),
            "هیچ کلید/توکن/کلید خصوصی شبیه‌سازی‌شده‌ای توی فایل‌های خروجی نیست".into(),
            "رمزهای config فقط جای‌نگهدار CHANGE_ME / sf_dev_only هستن".into(),
            "هر دو هدف open.mp (اصلی) و SA-MP کلاسیک اسکن شدن".into(),
        ],
        checks_en: vec![
            "No Rockstar asset extensions (.dff/.txd/.col/.img/...) in the export".into(),
            "No secret-like keys/tokens/private key blocks in exported files".into(),
            "Config credentials are CHANGE_ME / sf_dev_only placeholders only".into(),
            "Both open.mp (primary) and classic SA-MP targets were scanned".into(),
        ],
        rules_fa: SECRET_SCAN_PATTERNS.iter().map(|s| s.to_string()).collect(),
        rules_en: SECRET_SCAN_PATTERNS.iter().map(|s| s.to_string()).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corpus_report_runs_without_panics() {
        let r = fuzz_corpus_report();
        assert!(r.ok, "failures: {:?}", r.failures);
        assert!(r.fixture);
        assert_eq!(r.total_panics, 0);
        assert!(r.total_cases >= 60);
        assert_eq!(r.parsers.len(), 8);
    }
}
