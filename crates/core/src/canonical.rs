//! Canonical JSON: sorted keys (BTreeMap), normalized finite floats rounded to
//! 4 decimals, no insignificant whitespace. Round-trips byte-identically.

use crate::ir::Ir;
use serde_json::{Number, Value};

fn normalize(value: &mut Value) {
    match value {
        Value::Number(n) => {
            if n.is_f64() {
                if let Some(f) = n.as_f64() {
                    let rounded = (f * 10_000.0).round() / 10_000.0;
                    let rounded = if rounded == 0.0 { 0.0 } else { rounded };
                    if let Some(num) = Number::from_f64(rounded) {
                        *n = num;
                    }
                }
            }
        }
        Value::Array(items) => {
            for item in items {
                normalize(item);
            }
        }
        Value::Object(map) => {
            for (_, v) in map.iter_mut() {
                normalize(v);
            }
        }
        _ => {}
    }
}

fn integerize(value: &mut Value) {
    match value {
        Value::Number(n) => {
            if n.is_f64() {
                if let Some(f) = n.as_f64() {
                    if f.fract() == 0.0 && f.abs() <= 9_007_199_254_740_992.0 {
                        *n = Number::from(f as i64);
                    }
                }
            }
        }
        Value::Array(items) => {
            for item in items {
                integerize(item);
            }
        }
        Value::Object(map) => {
            for (_, v) in map.iter_mut() {
                integerize(v);
            }
        }
        _ => {}
    }
}

/// Stage 74: canonicalizes arbitrary JSON payloads (normalized floats + whole
/// numbers as integers so JS JSON round-trips hash identically) for pack hashing.
pub fn normalize_value(value: &mut Value) {
    normalize(value);
    integerize(value);
}

pub fn canonical_value(ir: &Ir) -> Result<Value, serde_json::Error> {
    let mut v = serde_json::to_value(ir)?;
    normalize(&mut v);
    Ok(v)
}

pub fn canonical_json(ir: &Ir) -> Result<String, serde_json::Error> {
    serde_json::to_string(&canonical_value(ir)?)
}

pub fn canonical_pretty(ir: &Ir) -> Result<String, serde_json::Error> {
    let mut s = serde_json::to_string_pretty(&canonical_value(ir)?)?;
    s.push('\n');
    Ok(s)
}

pub fn from_canonical(json: &str) -> Result<Ir, String> {
    serde_json::from_str::<Ir>(json).map_err(|e| format!("پروژه خوانده نشد: {e}"))
}
