//! Parameter helpers for parameterized brep-bench cases.
#![allow(dead_code)]

use std::collections::BTreeMap;

/// Read the parameter object `BREP_BENCH_PARAMS`, if present.
pub fn params() -> BTreeMap<String, f64> {
    let mut out = BTreeMap::new();
    let Some(text) = std::env::var_os("BREP_BENCH_PARAMS") else {
        return out;
    };
    let Ok(text) = text.into_string() else {
        return out;
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
        return out;
    };
    if let Some(obj) = value.as_object() {
        for (k, v) in obj {
            if let Some(x) = v.as_f64() {
                out.insert(k.clone(), x);
            }
        }
    }
    out
}

/// A named parameter with its public fallback.
pub fn param(name: &str, public: f64) -> f64 {
    params().get(name).copied().unwrap_or(public)
}
