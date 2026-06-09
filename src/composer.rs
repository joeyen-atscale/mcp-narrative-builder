//! Core composition logic: builds a NarrativeObject from JSON Value inputs.

use crate::model::*;
use serde_json::Value;
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

/// Build the timestamp in milliseconds since epoch.
fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Determine value format from measure name.
fn measure_format(name: &str) -> String {
    let lower = name.to_lowercase();
    if lower.contains("sales")
        || lower.contains("revenue")
        || lower.contains("amount")
        || lower.contains("cost")
        || lower.contains("price")
    {
        "currency".to_string()
    } else if lower.contains("rate")
        || lower.contains("pct")
        || lower.contains("percent")
    {
        "percent".to_string()
    } else {
        "number".to_string()
    }
}

/// Returns true when a dtype string is non-numeric (categorical).
/// Treat missing / null / unknown dtypes as categorical.
fn is_categorical(dtype: &str) -> bool {
    let lower = dtype.to_lowercase();
    !matches!(
        lower.as_str(),
        "int" | "integer" | "bigint" | "smallint"
            | "float" | "double" | "decimal" | "numeric"
            | "real" | "number" | "int64" | "float64"
            | "int32" | "float32"
    )
}

/// Extract `what_happened` from a DatasetSummary Value.
pub fn derive_what_happened(summary: &Value) -> WhatHappened {
    // row_count
    let row_count = summary
        .get("row_count")
        .and_then(Value::as_u64)
        .unwrap_or(0);

    // key_measures: numeric stats entries (have a "mean")
    let mut key_measures = Vec::new();
    if let Some(stats) = summary.get("stats").and_then(Value::as_object) {
        for (measure_name, stat_val) in stats {
            if let Some(mean) = stat_val.get("mean").and_then(Value::as_f64) {
                key_measures.push(KeyMeasure {
                    name: measure_name.clone(),
                    value: mean,
                    format: measure_format(measure_name),
                });
            }
        }
    }

    // notable_dimension_values: categorical columns where ≥35% of sample rows share one value
    let notable_dimension_values = derive_notable_dims(summary);

    WhatHappened {
        row_count,
        key_measures,
        notable_dimension_values,
    }
}

/// Identify notable dimension values from sample + columns.
fn derive_notable_dims(summary: &Value) -> Vec<NotableDimValue> {
    let mut result = Vec::new();

    // Build a set of categorical column names
    let columns = summary
        .get("columns")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();

    let categorical_cols: std::collections::HashSet<String> = columns
        .iter()
        .filter_map(|col| {
            let name = col.get("name").and_then(Value::as_str)?;
            let dtype = col.get("dtype").and_then(Value::as_str).unwrap_or("string");
            if is_categorical(dtype) {
                Some(name.to_string())
            } else {
                None
            }
        })
        .collect();

    if categorical_cols.is_empty() {
        return result;
    }

    let sample = summary
        .get("sample")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();

    if sample.is_empty() {
        return result;
    }

    let total_rows = sample.len() as f64;

    // Count occurrences per column per value
    let mut col_counts: HashMap<String, HashMap<String, usize>> = HashMap::new();

    for row in &sample {
        if let Some(obj) = row.as_object() {
            for (col, val) in obj {
                if !categorical_cols.contains(col.as_str()) {
                    continue;
                }
                let val_str = match val {
                    Value::String(s) => s.clone(),
                    Value::Null => "(null)".to_string(),
                    other => other.to_string(),
                };
                *col_counts
                    .entry(col.clone())
                    .or_default()
                    .entry(val_str)
                    .or_insert(0) += 1;
            }
        }
    }

    for (col, counts) in &col_counts {
        if let Some((top_val, &top_count)) = counts.iter().max_by_key(|(_, &c)| c) {
            let share = top_count as f64 / total_rows;
            if share >= 0.35 {
                result.push(NotableDimValue {
                    dimension: col.clone(),
                    top_value: top_val.clone(),
                    top_share: (share * 100.0).round() / 100.0,
                });
            }
        }
    }

    // Sort for deterministic output
    result.sort_by(|a, b| a.dimension.cmp(&b.dimension));
    result
}

/// Extract `what_is_surprising` from anomaly report Value.
pub fn derive_what_is_surprising(anomalies: &Value) -> Vec<SurprisingEntry> {
    let mut result = Vec::new();

    if let Some(arr) = anomalies.get("anomalies").and_then(Value::as_array) {
        for a in arr {
            let measure = a
                .get("measure")
                .and_then(Value::as_str)
                .unwrap_or("unknown")
                .to_string();
            let severity = a
                .get("severity")
                .and_then(Value::as_str)
                .unwrap_or("unknown")
                .to_string();
            let z_score = a.get("z_score").and_then(Value::as_f64);
            let description = if let Some(z) = z_score {
                format!(
                    "{:.1} standard deviation{} above prior average",
                    z.abs(),
                    if z.abs() == 1.0 { "" } else { "s" }
                )
            } else {
                format!("anomaly detected (severity: {severity})")
            };
            result.push(SurprisingEntry {
                measure,
                description,
                severity,
                source: "anomaly_detector".to_string(),
            });
        }
    }

    result
}

/// Extract `why_it_changed` from causal-paths report Value.
pub fn derive_why_it_changed(causal: &Value) -> Vec<CausalEntry> {
    let mut result = Vec::new();

    let evidence_type = causal
        .get("evidence_type")
        .and_then(Value::as_str)
        .unwrap_or("unknown")
        .to_string();

    if let Some(paths) = causal.get("causal_paths").and_then(Value::as_array) {
        // Sort by rank if present
        let mut paths_with_rank: Vec<(u64, &Value)> = paths
            .iter()
            .map(|p| {
                let rank = p.get("rank").and_then(Value::as_u64).unwrap_or(999);
                (rank, p)
            })
            .collect();
        paths_with_rank.sort_by_key(|(r, _)| *r);

        for (_, p) in paths_with_rank {
            let path: Vec<String> = p
                .get("path")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .map(|v| {
                            v.as_str()
                                .map(str::to_string)
                                .unwrap_or_else(|| v.to_string())
                        })
                        .collect()
                })
                .unwrap_or_default();

            let confidence = p
                .get("confidence")
                .and_then(Value::as_str)
                .unwrap_or("unknown")
                .to_string();

            let corroboration = p
                .get("corroboration")
                .and_then(Value::as_str)
                .unwrap_or("unknown")
                .to_string();

            result.push(CausalEntry {
                path,
                evidence_type: evidence_type.clone(),
                confidence,
                corroboration,
                source: "causal_tracer".to_string(),
            });
        }
    }

    result
}

/// Extract `what_to_look_at_next` from next-query proposals Value.
pub fn derive_what_to_look_at_next(proposals: &Value) -> Vec<NextQueryEntry> {
    let mut result = Vec::new();

    if let Some(arr) = proposals.get("proposals").and_then(Value::as_array) {
        let mut with_rank: Vec<(u64, &Value)> = arr
            .iter()
            .map(|p| {
                let rank = p.get("rank").and_then(Value::as_u64).unwrap_or(999);
                (rank, p)
            })
            .collect();
        with_rank.sort_by_key(|(r, _)| *r);

        for (rank, p) in with_rank {
            let strategy = p
                .get("strategy")
                .and_then(Value::as_str)
                .unwrap_or("unknown")
                .to_string();
            let rationale = p
                .get("rationale")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let mqo = p.get("mqo").cloned().unwrap_or(Value::Null);

            result.push(NextQueryEntry {
                rank,
                strategy,
                rationale,
                mqo,
                source: "next_query_proposer".to_string(),
            });
        }
    }

    result
}

/// Compose inputs into a NarrativeObject.
pub fn compose(
    summary: &Value,
    anomalies: Option<&Value>,
    causal: Option<&Value>,
    proposals: Option<&Value>,
    ctx: Option<&Value>,
) -> NarrativeObject {
    // Build context
    let title = ctx
        .and_then(|c| c.get("title"))
        .and_then(Value::as_str)
        .unwrap_or("Untitled Analysis")
        .to_string();
    let period = ctx
        .and_then(|c| c.get("period"))
        .and_then(Value::as_str)
        .map(str::to_string);
    let business_unit = ctx
        .and_then(|c| c.get("business_unit"))
        .and_then(Value::as_str)
        .map(str::to_string);

    let context = NarrativeContext {
        title,
        period,
        business_unit,
    };

    let what_happened = derive_what_happened(summary);
    let what_is_surprising = anomalies.map(derive_what_is_surprising).unwrap_or_default();
    let why_it_changed = causal.map(derive_why_it_changed).unwrap_or_default();
    let what_to_look_at_next = proposals.map(derive_what_to_look_at_next).unwrap_or_default();

    // Completeness
    let mut missing_inputs = Vec::new();
    if anomalies.is_none() {
        missing_inputs.push("anomalies".to_string());
    }
    if causal.is_none() {
        missing_inputs.push("causal_paths".to_string());
    }
    if proposals.is_none() {
        missing_inputs.push("next_queries".to_string());
    }

    let completeness = Completeness {
        has_anomalies: anomalies.is_some(),
        has_causal_paths: causal.is_some(),
        has_next_queries: proposals.is_some(),
        missing_inputs,
    };

    NarrativeObject {
        narrative_version: "1.0".to_string(),
        timestamp_ms: now_ms(),
        context,
        what_happened,
        what_is_surprising,
        why_it_changed,
        what_to_look_at_next,
        completeness,
    }
}
